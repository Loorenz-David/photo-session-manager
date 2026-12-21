//! Book `10L`'s studio clean-up in code (`studio_cleanup`; master plan §3 "Two words": never the
//! storage clearing of `mechanisms/cleanup.rs`). SC1: MC-SR7 §1 (`arm_state`) and §5
//! (`current_plate`); SC2: MC-SR8 §2 (`registration_outcome`); SC3: MC-SR9 §2–§6, §8
//! (`merge_candidates`, `location_gate`, `accepted`, `choose_method`, `mask_untrusted`).
use crate::domain::develop::Mask;
use crate::domain::studio::{
    ArmEnd, CleanupMark, FINDER_LOCATION, FINDER_MARK, MaskTrust, Plate, PlateArm, PlateId,
    PlateKind, Region, RegistrationOutcome, RegistrationThresholds, RollerKind, StudioCandidate,
};
use crate::ports::studio::{MethodContext, StudioMethod};

/// MC-SR9 §2: candidates of one kind overlapping with at least this IoU become one.
pub const MERGE_IOU: f64 = 0.3;

/// MC-SR9 §2: candidates of one kind whose regions overlap with IoU ≥ 0.3 become one (union of the
/// regions, the highest confidence and its foot point, every finder listed once, in the order
/// met); merging repeats until no pair of one kind overlaps that much. The result is ordered by
/// foot point, x then y.
pub fn merge_candidates(candidates: Vec<StudioCandidate>) -> Vec<StudioCandidate> {
    let mut out: Vec<StudioCandidate> = Vec::new();
    for candidate in candidates {
        out.push(candidate);
        // Fold the newcomer into any earlier one it overlaps, repeatedly (a union can reach
        // further candidates).
        let mut i = out.len() - 1;
        loop {
            let partner = (0..out.len()).find(|&j| {
                j != i
                    && out[j].kind_id == out[i].kind_id
                    && out[j].region.iou(&out[i].region) >= MERGE_IOU
            });
            let Some(j) = partner else {
                break;
            };
            let (keep, gone) = (i.min(j), i.max(j));
            let other = out.remove(gone);
            let base = &mut out[keep];
            base.region = base.region.union(&other.region);
            if other.confidence > base.confidence {
                base.confidence = other.confidence;
                base.foot_point = other.foot_point;
            }
            for finder in other.finders {
                if !base.finders.contains(&finder) {
                    base.finders.push(finder);
                }
            }
            i = keep;
        }
    }
    out.sort_by(|a, b| {
        a.foot_point[0]
            .total_cmp(&b.foot_point[0])
            .then(a.foot_point[1].total_cmp(&b.foot_point[1]))
    });
    out
}

/// MC-SR9 §3: with `location` listed, a foot point passes when it lies within the kind's
/// `location.radius_px` of a contact point (a kind listing `location` without a radius passes
/// nothing); without `location`, every foot point passes.
pub fn location_gate(foot_point: [f64; 2], kind: &RollerKind, contacts: &[[f64; 2]]) -> bool {
    if !kind.lists(FINDER_LOCATION) {
        return true;
    }
    let Some(radius) = kind.params.location.as_ref().map(|l| l.radius_px) else {
        return false;
    };
    contacts
        .iter()
        .any(|c| (c[0] - foot_point[0]).hypot(c[1] - foot_point[1]) <= radius)
}

/// MC-SR9 §4, §5, §8: a candidate is accepted when it passes the gate and its confidence is at
/// least the kind's threshold. A mark (finder `mark`) skips the gate, as does every candidate of a
/// photo whose Subject mask is untrusted.
pub fn accepted(
    candidate: &StudioCandidate,
    kind: &RollerKind,
    contacts: &[[f64; 2]],
    mask_untrusted: bool,
) -> bool {
    let gate = mask_untrusted
        || candidate.finders.iter().any(|f| f == FINDER_MARK)
        || location_gate(candidate.foot_point, kind, contacts);
    gate && candidate.confidence >= kind.threshold
}

/// MC-SR9 §6: the first method of the set's `order` that this build provides and that is
/// available for `region`, as `name@version`; `None` = no method (the region stays, reason
/// `no_method`).
pub fn choose_method(
    order: &[String],
    methods: &[&dyn StudioMethod],
    context: &MethodContext<'_>,
    region: &Region,
) -> Option<String> {
    order.iter().find_map(|name| {
        methods
            .iter()
            .find(|m| m.name() == name)
            .filter(|m| m.available(context, region))
            .map(|m| format!("{}@{}", m.name(), m.version()))
    })
}

/// MC-SR9 §5: a mark as a candidate of its kind at analysis size `width` × `height`: the box's
/// pixels, confidence 1, finder `mark`.
pub fn mark_candidate(mark: &CleanupMark, width: u32, height: u32) -> StudioCandidate {
    let b = mark.bounds;
    let (w, h) = (f64::from(width), f64::from(height));
    let x0 = (b.x * w).floor().max(0.0) as u32;
    let y0 = (b.y * h).floor().max(0.0) as u32;
    let x1 = ((b.x + b.w) * w).ceil().max(f64::from(x0 + 1)) as u32;
    let y1 = ((b.y + b.h) * h).ceil().max(f64::from(y0 + 1)) as u32;
    let region = Region::rect(width, height, x0, y0, x1, y1);
    StudioCandidate {
        kind_id: mark.kind_id,
        foot_point: region
            .foot_point()
            .unwrap_or([f64::from(x0), f64::from(y0)]),
        region,
        confidence: 1.0,
        finders: vec![FINDER_MARK.to_owned()],
    }
}

/// One bottom segment of a Subject mask (MC-SR9 §3): the columns `x0 ≤ x < x1` of a stretch of
/// the mask's lower outline that sits lower than the stretches beside it, and its contact point
/// (its lowest row, at the mean column of the pixels there).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BottomSegment {
    pub x0: u32,
    pub x1: u32,
    pub contact: [f64; 2],
}

/// The mask's bottom segments, left to right. The lower outline is each column's lowest mask
/// row; it is cut into stretches wherever it jumps by more than 0.5 % of the long edge (at least
/// 2 px) or a column holds no mask; a stretch lower than each stretch it touches is a segment.
pub fn bottom_segments(mask: &Mask) -> Vec<BottomSegment> {
    let (w, h) = (mask.width as usize, mask.height as usize);
    if w == 0 || h == 0 || mask.pixels.len() != w * h {
        return Vec::new();
    }
    let jump = ((f64::from(mask.width.max(mask.height)) * 0.005).round() as i64).max(2);
    let bottom: Vec<Option<i64>> = (0..w)
        .map(|x| {
            (0..h)
                .rev()
                .find(|&y| mask.pixels[y * w + x] != 0)
                .map(|y| y as i64)
        })
        .collect();
    // Stretches: (x0, x1, lowest row).
    let mut stretches: Vec<(usize, usize, i64)> = Vec::new();
    let mut start: Option<(usize, i64)> = None;
    for x in 0..=w {
        let here = bottom.get(x).copied().flatten();
        let previous = if x > 0 { bottom[x - 1] } else { None };
        let cut = match (here, previous) {
            (Some(a), Some(b)) => (a - b).abs() > jump,
            _ => true,
        };
        if cut {
            if let Some((x0, low)) = start.take() {
                stretches.push((x0, x, low));
            }
            if let Some(y) = here {
                start = Some((x, y));
            }
        } else if let (Some(y), Some((x0, low))) = (here, start) {
            start = Some((x0, low.max(y)));
        }
    }
    let touching = |a: &(usize, usize, i64), b: &(usize, usize, i64)| a.1 == b.0 || b.1 == a.0;
    stretches
        .iter()
        .enumerate()
        .filter(|(i, s)| {
            stretches
                .iter()
                .enumerate()
                .filter(|(j, o)| j != i && touching(s, o))
                .all(|(_, o)| s.2 > o.2)
        })
        .map(|(_, &(x0, x1, low))| {
            let columns: Vec<usize> = (x0..x1).filter(|&x| bottom[x] == Some(low)).collect();
            let mean = columns.iter().sum::<usize>() as f64 / columns.len() as f64;
            BottomSegment {
                x0: x0 as u32,
                x1: x1 as u32,
                contact: [mean, low as f64],
            }
        })
        .collect()
}

/// MC-SR9 §3: the contact points (each bottom segment's lowest point).
pub fn contact_points(mask: &Mask) -> Vec<[f64; 2]> {
    bottom_segments(mask).iter().map(|s| s.contact).collect()
}

/// MC-SR9 §8 (owner N16): the Subject mask cannot stand for the piece when it touches at least
/// `trust.untrusted_sides` sides of the frame, or covers less than `trust.min_coverage` of it.
pub fn mask_untrusted(mask: &Mask, trust: &MaskTrust) -> bool {
    let (w, h) = (mask.width as usize, mask.height as usize);
    if w == 0 || h == 0 || mask.pixels.len() != w * h {
        return true;
    }
    let on = |x: usize, y: usize| mask.pixels[y * w + x] != 0;
    let sides = [
        (0..w).any(|x| on(x, 0)),
        (0..w).any(|x| on(x, h - 1)),
        (0..h).any(|y| on(0, y)),
        (0..h).any(|y| on(w - 1, y)),
    ]
    .iter()
    .filter(|&&touched| touched)
    .count() as u32;
    let coverage = mask.pixels.iter().filter(|&&p| p != 0).count() as f64 / (w * h) as f64;
    sides >= trust.untrusted_sides || coverage < trust.min_coverage
}

/// MC-SR8 §2: first matching rule wins. A homography is only published for a passing fit.
pub fn registration_outcome(
    features_a: usize,
    features_b: usize,
    matches: usize,
    inliers: usize,
    rms: f64,
    h: [[f64; 3]; 3],
    thresholds: &RegistrationThresholds,
) -> RegistrationOutcome {
    if features_a < thresholds.min_features || features_b < thresholds.min_features {
        RegistrationOutcome::Unregistrable
    } else if inliers < thresholds.min_inliers
        || matches == 0
        || (inliers as f64) / (matches as f64) < thresholds.min_inlier_ratio
        || !rms.is_finite()
        || rms > thresholds.max_rms_px
    {
        RegistrationOutcome::Stale
    } else {
        RegistrationOutcome::Registered { h, rms }
    }
}

/// MC-SR7 §1: an arm ends 10 minutes after it was written.
pub const PLATE_ARM_MS: i64 = 600_000;

/// An arm at a moment: still armed, or ended and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmState {
    Armed,
    Ended(ArmEnd),
}

/// MC-SR7 §1 at `now`, with `active_session` the session active then: an arm ends at the first of
/// "an exposure consumed it", "10 minutes passed", Cancel and "the active session changed". A
/// recorded end wins; otherwise 10 minutes (`now − armed_at ≥ PLATE_ARM_MS`), then a different
/// active session (the store also writes that end at the switch; this is the second guard).
pub fn arm_state(arm: &PlateArm, now: i64, active_session: Option<i64>) -> ArmState {
    if let Some(reason) = arm.ended_by {
        return ArmState::Ended(reason);
    }
    if now - arm.armed_at >= PLATE_ARM_MS {
        return ArmState::Ended(ArmEnd::Expired);
    }
    if active_session != Some(arm.session_id) {
        return ArmState::Ended(ArmEnd::Session);
    }
    ArmState::Armed
}

/// MC-SR7 §5 (N14): the set's current wide plate among `plates` (one set's rows): the newest
/// non-superseded row of kind `wide`, by capture time, then id.
pub fn current_plate(plates: &[Plate]) -> Option<PlateId> {
    plates
        .iter()
        .filter(|p| p.kind == PlateKind::Wide && p.superseded_by.is_none())
        .max_by_key(|p| (p.captured_at, p.id))
        .map(|p| p.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::develop::{AnalysisRendition, LinearFrame};
    use crate::domain::studio::{LocationParams, MarkBox, RemovableRole, RollerParams};

    // ---- SC3 (MC-SR9 §2–§6; M-SR10)

    fn candidate(
        kind_id: i64,
        region: Region,
        foot: [f64; 2],
        confidence: f64,
        finder: &str,
    ) -> StudioCandidate {
        StudioCandidate {
            kind_id,
            region,
            foot_point: foot,
            confidence,
            finders: vec![finder.to_owned()],
        }
    }
    fn rect(x0: u32, y0: u32, x1: u32, y1: u32) -> Region {
        Region::rect(100, 100, x0, y0, x1, y1)
    }
    fn kind(finders: &[&str], radius: Option<f64>) -> RollerKind {
        RollerKind {
            id: 1,
            set_id: 1,
            name: "Violet roller".into(),
            role: RemovableRole::Roller,
            height_mm: 60.0,
            finders: finders.iter().map(|f| (*f).to_owned()).collect(),
            params: RollerParams {
                location: radius.map(|radius_px| LocationParams { radius_px }),
                ..RollerParams::default()
            },
            threshold: 0.8,
            rev: 1,
        }
    }

    /// SC3·C2 row 1: two candidates of one kind with IoU 0.30 → one (the union, the higher
    /// confidence, both finders).
    #[test]
    fn mc_sr9_iou_030_of_one_kind_merges() {
        // 30 pixels inside a 10 × 10 square: IoU = 30 / 100.
        let a = rect(0, 0, 10, 10);
        let b = rect(0, 0, 10, 3);
        assert_eq!(a.iou(&b), 0.30);
        let merged = merge_candidates(vec![
            candidate(1, a.clone(), [5.0, 9.0], 0.7, "colour"),
            candidate(1, b.clone(), [9.0, 6.0], 0.9, "shape"),
        ]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].region, a.union(&b));
        assert_eq!(merged[0].confidence, 0.9);
        assert_eq!(merged[0].finders, vec!["colour", "shape"]);
    }

    /// SC3·C2 row 2: IoU 0.29 → two.
    #[test]
    fn mc_sr9_iou_029_of_one_kind_stays_two() {
        // 29 pixels inside a 10 × 10 square: IoU = 29 / 100.
        let a = rect(0, 0, 10, 10);
        let b = rect(0, 0, 10, 2).union(&rect(0, 2, 9, 3));
        assert_eq!(a.iou(&b), 0.29);
        let merged = merge_candidates(vec![
            candidate(1, a, [5.0, 9.0], 0.7, "colour"),
            candidate(1, b, [9.0, 6.0], 0.9, "shape"),
        ]);
        assert_eq!(merged.len(), 2);
    }

    /// SC3·C2 row 3: two of different kinds with IoU 0.9 → two.
    #[test]
    fn mc_sr9_different_kinds_never_merge() {
        let a = rect(0, 0, 10, 10);
        let b = rect(0, 0, 10, 9);
        assert!((a.iou(&b) - 0.9).abs() < 1e-12);
        let merged = merge_candidates(vec![
            candidate(1, a, [5.0, 9.0], 0.9, "colour"),
            candidate(2, b, [5.0, 8.0], 0.9, "colour"),
        ]);
        // Both stay, ordered by foot point: (5, 8) before (5, 9).
        assert_eq!(
            merged.iter().map(|c| c.kind_id).collect::<Vec<_>>(),
            vec![2, 1]
        );
    }

    /// SC3·C2 row 4: three results with foot points (5,9), (2,9), (2,3) → ordered (2,3), (2,9),
    /// (5,9).
    #[test]
    fn mc_sr9_results_are_ordered_by_foot_point_x_then_y() {
        let merged = merge_candidates(vec![
            candidate(1, rect(50, 0, 60, 10), [5.0, 9.0], 0.9, "colour"),
            candidate(1, rect(20, 50, 30, 60), [2.0, 9.0], 0.9, "colour"),
            candidate(1, rect(20, 0, 30, 10), [2.0, 3.0], 0.9, "colour"),
        ]);
        assert_eq!(
            merged.iter().map(|c| c.foot_point).collect::<Vec<_>>(),
            vec![[2.0, 3.0], [2.0, 9.0], [5.0, 9.0]]
        );
    }

    /// SC3·C3 rows 1–3: radius 30 — 29 px from a contact point passes, 31 px fails; a kind
    /// without `location` passes a foot point 500 px away.
    #[test]
    fn mc_sr9_location_gate_radius_and_absence() {
        let with = kind(&["colour", "location"], Some(30.0));
        let contacts = [[100.0, 200.0], [400.0, 200.0]];
        assert!(location_gate([129.0, 200.0], &with, &contacts));
        assert!(!location_gate([131.0, 200.0], &with, &contacts));
        let without = kind(&["colour"], None);
        assert!(location_gate([900.0, 200.0], &without, &contacts));
    }

    /// SC3·C3 rows 4–5: confidence 0.80 is accepted, 0.79 is not (the gate passing).
    #[test]
    fn mc_sr9_threshold_is_inclusive_at_080() {
        let k = kind(&["colour", "location"], Some(30.0));
        let contacts = [[5.0, 9.0]];
        let at = |c| candidate(1, rect(0, 0, 10, 10), [5.0, 9.0], c, "colour");
        assert!(accepted(&at(0.80), &k, &contacts, false));
        assert!(!accepted(&at(0.79), &k, &contacts, false));
    }

    /// SC3·C3 row 6: a mark far from any contact point is accepted (confidence 1, gate not
    /// applied) while a found candidate at the same place is not.
    #[test]
    fn mc_sr9_a_mark_skips_the_gate() {
        let k = kind(&["colour", "location"], Some(30.0));
        let contacts = [[10.0, 90.0]];
        let mark = mark_candidate(
            &CleanupMark {
                kind_id: 1,
                bounds: MarkBox {
                    x: 0.7,
                    y: 0.1,
                    w: 0.2,
                    h: 0.2,
                },
            },
            100,
            100,
        );
        assert_eq!(mark.confidence, 1.0);
        assert_eq!(mark.finders, vec!["mark"]);
        assert!(!location_gate(mark.foot_point, &k, &contacts));
        assert!(accepted(&mark, &k, &contacts, false));
        let found = StudioCandidate {
            finders: vec!["colour".into()],
            ..mark
        };
        assert!(!accepted(&found, &k, &contacts, false));
    }

    struct TestMethod(&'static str, bool);
    impl StudioMethod for TestMethod {
        fn name(&self) -> &'static str {
            self.0
        }
        fn version(&self) -> u32 {
            1
        }
        fn available(&self, _: &MethodContext<'_>, _: &Region) -> bool {
            self.1
        }
        fn rebuild(&self, _: &mut LinearFrame, _: &MethodContext<'_>, _: &Region) {}
    }
    fn choose(order: &[&str], methods: &[&dyn StudioMethod]) -> Option<String> {
        let analysis = AnalysisRendition {
            width: 1,
            height: 1,
            pixels: vec![0; 4],
        };
        let subject = Mask {
            width: 1,
            height: 1,
            pixels: vec![0],
        };
        let context = MethodContext {
            analysis: &analysis,
            subject: &subject,
            plate: None,
            seed: 0,
            max_texture: 0.015,
        };
        let order: Vec<String> = order.iter().map(|o| (*o).to_owned()).collect();
        choose_method(&order, methods, &context, &Region::default())
    }

    /// SC3·C5 row 3: order [m1, m2], m1 unavailable and m2 available → `m2@1`.
    #[test]
    fn mc_sr9_first_available_in_order_wins() {
        let (m1, m2) = (TestMethod("m1", false), TestMethod("m2", true));
        assert_eq!(choose(&["m1", "m2"], &[&m1, &m2]).as_deref(), Some("m2@1"));
    }

    /// SC3·C5 row 4: order [m1, m2], both available → `m1@1`.
    #[test]
    fn mc_sr9_order_decides_between_available_methods() {
        let (m1, m2) = (TestMethod("m1", true), TestMethod("m2", true));
        assert_eq!(choose(&["m1", "m2"], &[&m2, &m1]).as_deref(), Some("m1@1"));
    }

    fn outcome(a: usize, b: usize, m: usize, i: usize, r: f64) -> RegistrationOutcome {
        registration_outcome(
            a,
            b,
            m,
            i,
            r,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            &RegistrationThresholds::default(),
        )
    }
    #[test]
    fn mc_sr8_features_below_forty_are_unregistrable() {
        assert_eq!(
            outcome(39, 500, 80, 80, 0.0),
            RegistrationOutcome::Unregistrable
        );
    }
    #[test]
    fn mc_sr8_forty_features_with_thirty_nine_inliers_are_stale() {
        assert_eq!(outcome(40, 40, 40, 39, 0.0), RegistrationOutcome::Stale);
    }
    #[test]
    fn mc_sr8_ratio_below_half_is_stale() {
        assert_eq!(outcome(80, 80, 81, 40, 0.0), RegistrationOutcome::Stale);
    }
    #[test]
    fn mc_sr8_rms_above_one_is_stale() {
        assert_eq!(outcome(80, 80, 80, 40, 1.01), RegistrationOutcome::Stale);
    }
    #[test]
    fn mc_sr8_exact_thresholds_register() {
        assert!(matches!(
            outcome(80, 80, 80, 40, 1.0),
            RegistrationOutcome::Registered { rms: 1.0, .. }
        ));
    }

    fn arm(ended_by: Option<ArmEnd>) -> PlateArm {
        PlateArm {
            id: 1,
            set_id: 1,
            session_id: 7,
            armed_at: 1_000,
            ended_at: ended_by.map(|_| 2_000),
            ended_by,
        }
    }

    fn plate(id: PlateId, kind: PlateKind, captured_at: i64, superseded_by: Option<i64>) -> Plate {
        Plate {
            id,
            set_id: 1,
            shot_key: None,
            kind,
            file: format!("plates/1/{id}.arw"),
            raw_hash: "h".into(),
            camera_key: None,
            focal_mm: None,
            captured_at,
            superseded_by,
        }
    }

    /// SC1·C1(c): 9 min 59 s after arming → armed; 10 min → ended `expired`.
    #[test]
    fn mc_sr7_arm_expires_at_ten_minutes() {
        let a = arm(None);
        assert_eq!(arm_state(&a, 1_000 + 599_000, Some(7)), ArmState::Armed);
        assert_eq!(
            arm_state(&a, 1_000 + 600_000, Some(7)),
            ArmState::Ended(ArmEnd::Expired)
        );
    }

    /// SC1·C1(c): Cancel → ended `cancel`; another session active → ended `session`; an arm consumed
    /// by an exposure → ended `exposure` (a recorded end wins over the clock and the session).
    #[test]
    fn mc_sr7_arm_ends_by_cancel_session_and_exposure() {
        assert_eq!(
            arm_state(&arm(Some(ArmEnd::Cancel)), 1_500, Some(7)),
            ArmState::Ended(ArmEnd::Cancel)
        );
        assert_eq!(
            arm_state(&arm(None), 1_500, Some(8)),
            ArmState::Ended(ArmEnd::Session)
        );
        assert_eq!(
            arm_state(&arm(None), 1_500, None),
            ArmState::Ended(ArmEnd::Session)
        );
        assert_eq!(
            arm_state(&arm(Some(ArmEnd::Exposure)), 700_000, Some(8)),
            ArmState::Ended(ArmEnd::Exposure)
        );
    }

    /// SC1·C5(a): two wide plates, the second newer and the first superseded by it → the second.
    #[test]
    fn mc_sr7_current_plate_is_the_newest_non_superseded_wide() {
        let plates = [
            plate(1, PlateKind::Wide, 100, Some(2)),
            plate(2, PlateKind::Wide, 200, None),
        ];
        assert_eq!(current_plate(&plates), Some(2));
    }

    /// MC-SR7 §5: kind `shot` is never the wide plate; equal capture times → the higher id; none →
    /// `None`.
    #[test]
    fn mc_sr7_current_plate_ignores_shot_kind_and_breaks_ties_by_id() {
        let plates = [
            plate(3, PlateKind::Shot, 900, None),
            plate(4, PlateKind::Wide, 100, None),
            plate(5, PlateKind::Wide, 100, None),
        ];
        assert_eq!(current_plate(&plates), Some(5));
        assert_eq!(current_plate(&plates[..1]), None);
        assert_eq!(current_plate(&[]), None);
    }
}
