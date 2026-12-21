//! Book `10L`'s studio clean-up in code (`studio_cleanup`; master plan §3 "Two words": never the
//! storage clearing of `mechanisms/cleanup.rs`). SC1: MC-SR7 §1 (`arm_state`) and §5
//! (`current_plate`); SC2: MC-SR8 §2 (`registration_outcome`); SC3: MC-SR9 §2–§6, §8
//! (`merge_candidates`, `location_gate`, `accepted`, `choose_method`, `mask_untrusted`); SC4:
//! MC-SR10 §1, §3, §4 (`decision_key`, `zone`, `gap_per_foot`, `column_shift`); SC6: MC-SR11 §1
//! (`applies_to`), MC-SR12 §1–§2 (`status_of`, `similar_colour`).

/// MC-SR11 §5: a photo's choice wins, then its confirmed value, then the current set switch.
pub fn effective_evening(
    override_value: Option<bool>,
    pinned: Option<bool>,
    set_switch: bool,
) -> bool {
    override_value.or(pinned).unwrap_or(set_switch)
}
use crate::domain::develop::{AnalysisRendition, DevelopSource, Mask};
use crate::domain::photo::Classification;
use crate::domain::studio::{
    ArmEnd, CheckReason, CleanupMark, CleanupPreset, CleanupStatus, FINDER_LOCATION, FINDER_MARK,
    Foot, MaskTrust, Plate, PlateArm, PlateId, PlateKind, Region, RegistrationOutcome,
    RegistrationThresholds, RemovableRole, RollerKind, StudioCandidate,
};
use crate::ports::studio::{MethodContext, StudioMethod};
use serde::Serialize;
use std::collections::BTreeMap;

// ---- SC4 (book `10M` MC-SR10 §1, §3, §4; projection L3, L8–L10)

/// MC-SR10 §1 (with SC4 projection L3): every member of a photo's decision key. Kept as one value
/// so a member can never be left out of the hash; the canonical JSON of this value is hashed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DecisionKeyInputs {
    /// The photo's `analysis_key` (MC-ND12 §2).
    pub analysis_key: String,
    /// The per-shot plate and its analysis key: always `None` in the first build (N14).
    pub plate_id: Option<PlateId>,
    pub plate_analysis_key: Option<String>,
    pub wide_plate_id: Option<PlateId>,
    /// The set's roller kinds as `(id, rev)`, by id (a kind added or removed changes the key).
    pub roller_kinds: Vec<(i64, i64)>,
    pub calibration_rev: Option<i64>,
    /// The set's revision (outline, reference white, method order).
    pub set_rev: i64,
    /// `(finder id, version)` of the build's finders.
    pub finders: Vec<(String, u32)>,
    /// `(method name, version)` of the build's methods.
    pub methods: Vec<(String, u32)>,
    pub registration: RegistrationThresholds,
    /// `studio.surround.max_texture`.
    pub max_texture: f64,
    /// `studio.mask.*` (projection L3).
    pub mask_trust: MaskTrust,
    pub marks: Vec<CleanupMark>,
    /// The effective evening (MC-SR11 §5; off until SC5).
    pub evening: bool,
    /// The shot's `CleanupPreset` (absent = `CleanupPreset::default()`).
    pub preset: CleanupPreset,
}

/// MC-SR10 §1: `decision_key` = SHA-256 (lowercase hex) of the canonical JSON of every member.
/// A look change touches none of them, so it never changes the key.
pub fn decision_key(inputs: &DecisionKeyInputs) -> String {
    let value = serde_json::to_value(inputs).expect("decision key members serialize");
    crate::mechanisms::develop::canonical_sha256(value)
}

/// MC-SR10 §1, 10L SRS3 (projection L8, L10): the foot of an accepted region — the region's pixel
/// count in the foot point's column, in analysis pixels (the roller is its own ruler). Only a
/// `roller` has a foot: a set mark has no gap, so it gives none (no shift, no contact point).
pub fn gap_per_foot(role: RemovableRole, region: &Region, foot_point: [f64; 2]) -> Option<Foot> {
    if !role.shifts_and_shadows() || !foot_point[0].is_finite() || foot_point[0] < 0.0 {
        return None;
    }
    let column = foot_point[0].floor() as u32;
    let gap = region
        .runs
        .iter()
        .filter(|r| r[1] <= column && column < r[2])
        .count() as u32;
    (gap > 0).then_some(Foot {
        x: foot_point[0],
        y: foot_point[1],
        gap,
    })
}

/// MC-SR10 §4 (projection L10): `s(c)` for each column `0..width` of a full-resolution frame from
/// the feet `[column, gap]` (full-resolution pixels): the gap interpolated linearly between the
/// feet, the nearest foot's gap beyond the outer feet, rounded half away from zero to a whole
/// pixel. No feet → `s ≡ 0`.
pub fn column_shift(feet: &[[f64; 2]], width: u32) -> Vec<u32> {
    let mut feet: Vec<[f64; 2]> = feet
        .iter()
        .copied()
        .filter(|f| f[0].is_finite() && f[1].is_finite())
        .collect();
    feet.sort_by(|a, b| a[0].total_cmp(&b[0]));
    (0..width)
        .map(|c| {
            let c = f64::from(c);
            let gap = match (feet.first(), feet.last()) {
                (None, _) | (_, None) => 0.0,
                (Some(first), _) if c <= first[0] => first[1],
                (_, Some(last)) if c >= last[0] => last[1],
                _ => {
                    let i = feet.partition_point(|f| f[0] <= c) - 1;
                    let (a, b) = (feet[i], feet[i + 1]);
                    if b[0] == a[0] {
                        a[1]
                    } else {
                        a[1] + (c - a[0]) / (b[0] - a[0]) * (b[1] - a[1])
                    }
                }
            };
            gap.round().max(0.0) as u32
        })
        .collect()
}

/// MC-SR10 §3: 1 % of the long edge, rounded up (projection L9: 26 at 2560).
pub fn zone_margin(width: u32, height: u32) -> u32 {
    (f64::from(width.max(height)) * 0.01).ceil() as u32
}

/// The band under the piece (MC-SR10 §3): from the piece's lowest Subject row down by the largest
/// gap + 1 %, across the feet's span (columns `x0 ..= x1`), at analysis size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneBand {
    pub lowest_row: u32,
    pub largest_gap: u32,
    pub x0: u32,
    pub x1: u32,
}

/// Collects per-row spans `[a, b)` into a region of `width` × `height` (spans merged, clipped).
fn region_of_spans(width: u32, height: u32, rows: BTreeMap<u32, Vec<(u32, u32)>>) -> Region {
    let mut runs = Vec::new();
    for (y, mut spans) in rows {
        if y >= height {
            continue;
        }
        spans.sort_unstable();
        let mut current: Option<(u32, u32)> = None;
        for (a, b) in spans {
            let b = b.min(width);
            if a >= b {
                continue;
            }
            current = match current {
                Some((c0, c1)) if a <= c1 => Some((c0, c1.max(b))),
                Some((c0, c1)) => {
                    runs.push([y, c0, c1]);
                    Some((a, b))
                }
                None => Some((a, b)),
            };
        }
        if let Some((c0, c1)) = current {
            runs.push([y, c0, c1]);
        }
    }
    Region {
        width,
        height,
        runs,
    }
}

/// MC-SR10 §3 (projection L1, L9): the zone at analysis size `width` × `height` = the accepted
/// regions dilated by 1 % of the long edge (square, rounded up) ∪ the band under the piece (rows
/// `lowest ..= lowest + largest gap + 1 %`, columns `x0 ..= x1`). `band` is `None` when the piece
/// is not shifted for want of feet or with an untrusted mask (then the zone is the dilated regions
/// only). Evening, set extension and the outside of the frame join in later phases.
pub fn zone(width: u32, height: u32, regions: &[Region], band: Option<ZoneBand>) -> Region {
    let m = zone_margin(width, height);
    let mut rows: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for region in regions {
        for run in &region.runs {
            let (y0, y1) = (run[0].saturating_sub(m), (run[0] + m).min(height - 1));
            let span = (run[1].saturating_sub(m), (run[2] + m).min(width));
            for y in y0..=y1 {
                rows.entry(y).or_default().push(span);
            }
        }
    }
    if let Some(b) = band {
        let last = (b.lowest_row + b.largest_gap + m).min(height.saturating_sub(1));
        for y in b.lowest_row..=last {
            rows.entry(y)
                .or_default()
                .push((b.x0, (b.x1 + 1).min(width)));
        }
    }
    region_of_spans(width, height, rows)
}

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

// ---- SC6 (book `10M` MC-SR11 §1, MC-SR12 §1–§2; projection L12, L13, L15)

/// MC-SR11 §1 (SC6 projection L15): which parts of clean-up run for a photo. `applies` = the
/// photo gets clean-up at all (its render key's `cleanup` is the decisions' result, else
/// `"off"`); `rollers` and `set_extension` = the shot preset's parts on top of it. Evening is the
/// set's switch, not a preset part, so it follows `applies` alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts {
    pub applies: bool,
    pub rollers: bool,
    pub set_extension: bool,
}

/// MC-SR11 §1: clean-up applies exactly when the photo is native, its classification is `main`
/// or `unreviewed` (changelog 44: unreviewed photos publish as main photos), its
/// `photo_cleanup.enabled` is true; each part then also needs the shot preset's part. Condition
/// and Deleted photos never get clean-up.
pub fn applies_to(
    source: DevelopSource,
    classification: Classification,
    enabled: bool,
    preset: &CleanupPreset,
) -> Parts {
    let applies = source == DevelopSource::Native
        && matches!(
            classification,
            Classification::Main | Classification::Unreviewed
        )
        && enabled;
    Parts {
        applies,
        rollers: applies && preset.rollers,
        set_extension: applies && preset.set_extension,
    }
}

/// MC-SR13 §1: a named margin is limited by the registered plate's reach, with a
/// 15% continuation available even when no plate registers. Perspective has no
/// outside area.
pub fn allowance(
    applies: bool,
    margins: Option<&crate::domain::studio::Margins>,
    has_perspective: bool,
    coverage: crate::domain::composition::Allowance,
) -> crate::domain::composition::Allowance {
    use crate::domain::composition::Allowance;
    if !applies || has_perspective {
        return Allowance::default();
    }
    let Some(margins) = margins else {
        return Allowance::default();
    };
    let side = |margin: Option<f64>, cover: f64| margin.unwrap_or(0.0).min(cover.max(0.15));
    Allowance {
        left: side(margins.left, coverage.left),
        right: side(margins.right, coverage.right),
        top: side(margins.top, coverage.top),
        bottom: side(margins.bottom, coverage.bottom),
    }
}

/// Conservative amount of the photo frame covered by a registered wide plate on every side.
/// A side is covered only when the projected plate spans both ends of that edge.
pub fn registration_coverage(
    registration: &crate::domain::studio::PlateRegistration,
) -> crate::domain::composition::Allowance {
    use crate::domain::{composition::Allowance, studio::RegistrationOutcome};
    let (RegistrationOutcome::Registered { h, .. }, Some(ext)) =
        (&registration.outcome, registration.extents)
    else {
        return Allowance::default();
    };
    let project = |x: f64, y: f64| {
        let d = h[2][0] * x + h[2][1] * y + h[2][2];
        (d.is_finite() && d.abs() > 1e-12).then_some((
            (h[0][0] * x + h[0][1] * y + h[0][2]) / d,
            (h[1][0] * x + h[1][1] * y + h[1][2]) / d,
        ))
    };
    let Some(points) = [
        project(0.0, 0.0),
        project(f64::from(ext.plate_w), 0.0),
        project(f64::from(ext.plate_w), f64::from(ext.plate_h)),
        project(0.0, f64::from(ext.plate_h)),
    ]
    .into_iter()
    .collect::<Option<Vec<_>>>() else {
        return Allowance::default();
    };
    let cuts = |axis: usize, at: f64| -> Option<(f64, f64)> {
        let mut values = Vec::new();
        for i in 0..4 {
            let a = points[i];
            let b = points[(i + 1) % 4];
            let (u, v) = if axis == 0 { (a.1, b.1) } else { (a.0, b.0) };
            if (u <= at && at <= v) || (v <= at && at <= u) {
                if (v - u).abs() < 1e-12 {
                    values.extend([
                        if axis == 0 { a.0 } else { a.1 },
                        if axis == 0 { b.0 } else { b.1 },
                    ]);
                } else {
                    let t = (at - u) / (v - u);
                    values.push(if axis == 0 {
                        a.0 + t * (b.0 - a.0)
                    } else {
                        a.1 + t * (b.1 - a.1)
                    });
                }
            }
        }
        (!values.is_empty()).then(|| {
            (
                values.iter().copied().fold(f64::INFINITY, f64::min),
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            )
        })
    };
    let (w, height) = (f64::from(ext.photo_w), f64::from(ext.photo_h));
    if w <= 0.0 || height <= 0.0 {
        return Allowance::default();
    }
    let horizontal = cuts(0, 0.0).zip(cuts(0, height));
    let vertical = cuts(1, 0.0).zip(cuts(1, w));
    Allowance {
        left: horizontal.map_or(0.0, |(a, b)| (-a.0).min(-b.0).max(0.0) / w),
        right: horizontal.map_or(0.0, |(a, b)| (a.1 - w).min(b.1 - w).max(0.0) / w),
        top: vertical.map_or(0.0, |(a, b)| (-a.0).min(-b.0).max(0.0) / height),
        bottom: vertical.map_or(0.0, |(a, b)| {
            (a.1 - height).min(b.1 - height).max(0.0) / height
        }),
    }
}

#[cfg(test)]
mod sc11_allowance_tests {
    use super::allowance;
    use crate::domain::{composition::Allowance, studio::Margins};

    fn margins(left: Option<f64>) -> Margins {
        Margins {
            left,
            ..Margins::default()
        }
    }
    fn cover(left: f64) -> Allowance {
        Allowance {
            left,
            ..Allowance::default()
        }
    }
    #[test]
    fn sc11_c1a_plate_reaches_past_margin() {
        assert_eq!(
            allowance(true, Some(&margins(Some(0.3))), false, cover(0.4)).left,
            0.3
        );
    }
    #[test]
    fn sc11_c1b_short_plate_uses_continuation() {
        assert_eq!(
            allowance(true, Some(&margins(Some(0.3))), false, cover(0.05)).left,
            0.15
        );
    }
    #[test]
    fn sc11_c1c_no_registration_uses_continuation() {
        assert_eq!(
            allowance(true, Some(&margins(Some(0.3))), false, cover(0.0)).left,
            0.15
        );
    }
    #[test]
    fn sc11_c1d_margin_caps_plate() {
        assert_eq!(
            allowance(true, Some(&margins(Some(0.1))), false, cover(0.4)).left,
            0.1
        );
    }
    #[test]
    fn sc11_c1e_cleanup_off() {
        assert_eq!(
            allowance(false, Some(&margins(Some(0.3))), false, cover(0.4)).left,
            0.0
        );
    }
    #[test]
    fn sc11_c1f_perspective() {
        assert_eq!(
            allowance(true, Some(&margins(Some(0.3))), true, cover(0.4)).left,
            0.0
        );
    }
    #[test]
    fn sc11_c1g_unnamed_side() {
        assert_eq!(
            allowance(true, Some(&margins(None)), false, cover(0.4)).left,
            0.0
        );
    }
}

/// What a decision run did, as MC-SR12 §1 reads it: whether a region was rebuilt, the piece
/// shifted, the background evened or the set extended, and the reasons it recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupResults {
    pub rebuilt: bool,
    pub shifted: bool,
    pub evened: bool,
    pub extended: bool,
    pub reasons: Vec<CheckReason>,
}

/// MC-SR12 §1, first match: `check` when any reason is recorded; `applied` when a region was
/// rebuilt, the piece shifted, the background evened or the set extended; else `none_found`. The
/// reasons come back in their stored order (`CheckReason`'s order), each once.
pub fn status_of(results: &CleanupResults) -> (CleanupStatus, Vec<CheckReason>) {
    let mut reasons = results.reasons.clone();
    reasons.sort();
    reasons.dedup();
    let status = if !reasons.is_empty() {
        CleanupStatus::Check
    } else if results.rebuilt || results.shifted || results.evened || results.extended {
        CleanupStatus::Applied
    } else {
        CleanupStatus::NoneFound
    };
    (status, reasons)
}

/// MC-SR12 §2 (`similar_colour`): the largest circular hue difference, in degrees, at which a
/// piece part counts as the roller's colour.
pub const SIMILAR_HUE_DEG: f64 = 15.0;
/// MC-SR12 §2: the least saturation both the roller and the piece part need.
pub const SIMILAR_MIN_SATURATION: f64 = 0.2;
/// MC-SR12 §2: how near a piece part must be, as a share of the long edge.
pub const SIMILAR_NEAR: f64 = 0.01;

/// HSV hue (degrees) and saturation (0…1) of an 8-bit sRGB pixel (the colour finder's HSV).
fn hsv_hue_saturation(p: &[u8]) -> (f64, f64) {
    let [r, g, b] = [p[0], p[1], p[2]].map(f64::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    if max <= 0.0 || max == min {
        return (0.0, 0.0);
    }
    let d = max - min;
    let hue = if max == r {
        60.0 * ((g - b) / d)
    } else if max == g {
        60.0 * ((b - r) / d) + 120.0
    } else {
        60.0 * ((r - g) / d) + 240.0
    };
    (hue.rem_euclid(360.0), d / max)
}

/// The circular mean hue (degrees) and the mean saturation of `pixels` (indexes into `image`);
/// `None` for no pixel.
fn mean_colour(
    image: &AnalysisRendition,
    pixels: impl Iterator<Item = usize>,
) -> Option<(f64, f64)> {
    let (mut sx, mut sy, mut ss, mut n) = (0.0, 0.0, 0.0, 0usize);
    for i in pixels {
        let Some(p) = image.pixels.get(i * 4..i * 4 + 3) else {
            continue;
        };
        let (hue, saturation) = hsv_hue_saturation(p);
        sx += hue.to_radians().cos();
        sy += hue.to_radians().sin();
        ss += saturation;
        n += 1;
    }
    (n > 0).then(|| (sy.atan2(sx).to_degrees().rem_euclid(360.0), ss / n as f64))
}

/// MC-SR12 §2 with SC6 projection L12: an accepted roller `region` is near a piece part of
/// similar colour. The roller's colour is the circular mean hue and the mean saturation of its
/// pixels on the analysis rendition; the piece part is the pixels of `piece` (the Subject mask
/// minus the roller regions) within 1 % of the long edge of the region (Chebyshev distance),
/// taken as one part with its circular mean hue and mean saturation. A reason when both
/// saturations are at least 0.2 and the circular hue difference is at most 15°.
pub fn similar_colour(image: &AnalysisRendition, region: &Region, piece: &Region) -> bool {
    let (w, h) = (image.width, image.height);
    if w == 0 || h == 0 || region.width != w || region.height != h || piece.width != w {
        return false;
    }
    let Some((x0, y0, x1, y1)) = region.bounds() else {
        return false;
    };
    let near = (f64::from(w.max(h)) * SIMILAR_NEAR).ceil() as u32;
    let roller = region
        .runs
        .iter()
        .flat_map(|run| (run[1]..run[2].min(w)).map(move |x| (run[0] * w + x) as usize));
    let Some((roller_hue, roller_saturation)) = mean_colour(image, roller) else {
        return false;
    };
    // The window around the region where a near piece pixel can be.
    let (wx0, wy0) = (x0.saturating_sub(near), y0.saturating_sub(near));
    let (wx1, wy1) = ((x1 + near).min(w), (y1 + near).min(h));
    let (ww, wh) = ((wx1 - wx0) as usize, (wy1 - wy0) as usize);
    // The region dilated by `near` (Chebyshev): rows, then columns, of a running maximum.
    let mut inside = vec![false; ww * wh];
    for run in &region.runs {
        if run[0] < wy0 || run[0] >= wy1 {
            continue;
        }
        for x in run[1].max(wx0)..run[2].min(wx1) {
            inside[(run[0] - wy0) as usize * ww + (x - wx0) as usize] = true;
        }
    }
    let n = near as usize;
    let mut rows = vec![false; ww * wh];
    for y in 0..wh {
        for x in 0..ww {
            let from = x.saturating_sub(n);
            let to = (x + n + 1).min(ww);
            rows[y * ww + x] = (from..to).any(|i| inside[y * ww + i]);
        }
    }
    let mut dilated = vec![false; ww * wh];
    for y in 0..wh {
        for x in 0..ww {
            let from = y.saturating_sub(n);
            let to = (y + n + 1).min(wh);
            dilated[y * ww + x] = (from..to).any(|j| rows[j * ww + x]);
        }
    }
    let part = (0..wh)
        .flat_map(|y| (0..ww).map(move |x| (x, y)))
        .filter_map(|(x, y)| {
            let (px, py) = (x as u32 + wx0, y as u32 + wy0);
            (dilated[y * ww + x] && piece.contains(px, py) && !region.contains(px, py))
                .then_some((py * w + px) as usize)
        });
    let Some((part_hue, part_saturation)) = mean_colour(image, part) else {
        return false;
    };
    let d = (roller_hue - part_hue).rem_euclid(360.0);
    roller_saturation >= SIMILAR_MIN_SATURATION
        && part_saturation >= SIMILAR_MIN_SATURATION
        && d.min(360.0 - d) <= SIMILAR_HUE_DEG
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::develop::{AnalysisRendition, LinearFrame};
    use crate::domain::studio::{LocationParams, MarkBox, RemovableRole, RollerParams};

    // ---- SC4 (MC-SR10 §1, §3, §4; MC-SR9 §7)

    fn key_inputs() -> DecisionKeyInputs {
        DecisionKeyInputs {
            analysis_key: "a".repeat(64),
            plate_id: None,
            plate_analysis_key: None,
            wide_plate_id: Some(3),
            roller_kinds: vec![(1, 1), (2, 4)],
            calibration_rev: None,
            set_rev: 2,
            finders: vec![("colour".into(), 1), ("shape".into(), 1)],
            methods: vec![("surround".into(), 1)],
            registration: RegistrationThresholds::default(),
            max_texture: 0.015,
            mask_trust: MaskTrust::default(),
            marks: Vec::new(),
            evening: false,
            preset: CleanupPreset::default(),
        }
    }

    /// SC4·C1(a) (with projection L3): each of the 16 members changed in turn gives a key
    /// different from the base and from each other.
    #[test]
    fn mc_sr10_decision_key_changes_with_each_member() {
        type Change = fn(&mut DecisionKeyInputs);
        let changes: [(&str, Change); 16] = [
            ("analysis key", |i| i.analysis_key = "b".repeat(64)),
            ("plate id", |i| i.plate_id = Some(9)),
            ("plate analysis key", |i| {
                i.plate_analysis_key = Some("c".repeat(64))
            }),
            ("wide plate id", |i| i.wide_plate_id = Some(4)),
            ("a roller kind's revision", |i| i.roller_kinds[1].1 = 5),
            ("calibration revision", |i| i.calibration_rev = Some(1)),
            ("set revision", |i| i.set_rev = 3),
            ("a finder version", |i| i.finders[0].1 = 2),
            ("a method version", |i| i.methods[0].1 = 2),
            ("a registration threshold", |i| {
                i.registration.max_rms_px = 0.5
            }),
            ("the texture threshold", |i| i.max_texture = 0.02),
            ("a mark", |i| {
                i.marks.push(CleanupMark {
                    kind_id: 1,
                    bounds: crate::domain::studio::MarkBox {
                        x: 0.1,
                        y: 0.2,
                        w: 0.1,
                        h: 0.1,
                    },
                })
            }),
            ("effective evening", |i| i.evening = true),
            ("the shot's preset", |i| i.preset.rollers = false),
            ("a mask-trust threshold", |i| {
                i.mask_trust.untrusted_sides = 3
            }),
            ("a roller kind added", |i| i.roller_kinds.push((3, 1))),
        ];
        let base = decision_key(&key_inputs());
        assert_eq!(base.len(), 64);
        assert_eq!(base, decision_key(&key_inputs()), "a pure function");
        let mut keys = std::collections::BTreeMap::new();
        keys.insert(base.clone(), "base");
        for (name, change) in changes {
            let mut inputs = key_inputs();
            change(&mut inputs);
            let key = decision_key(&inputs);
            assert_ne!(key, base, "{name}");
            if let Some(other) = keys.insert(key, name) {
                panic!("{name} gives the key of {other}");
            }
        }
        assert_eq!(keys.len(), 17);
    }

    /// SC4·C3(a): feet at columns 100 and 300 with gaps 20 and 30 px → s(100) = 20, s(200) =
    /// 25, s(300) = 30, s(50) = 20, s(400) = 30; whole numbers (full-resolution units).
    #[test]
    fn mc_sr10_column_shift_interpolates_between_the_feet() {
        let s = column_shift(&[[300.0, 30.0], [100.0, 20.0]], 500);
        assert_eq!(s.len(), 500);
        assert_eq!(
            (s[100], s[200], s[300], s[50], s[400]),
            (20, 25, 30, 20, 30)
        );
        // Rounded half away from zero: 20 + 10 · 50/200 = 22.5 → 23 at column 150.
        assert_eq!(s[150], 23);
        assert!(s[..100].iter().all(|&v| v == 20));
        assert!(s[300..].iter().all(|&v| v == 30));
    }

    /// SC4·C3(c) (projection L8): a removable kind whose role is not `roller` (the reserved
    /// `SetMark`) gives no foot, so `column_shift` gives s ≡ 0 and there is no contact point;
    /// the same region as a roller gives its height.
    #[test]
    fn mc_sr9_a_set_mark_gives_no_foot_so_no_shift_and_no_contact_point() {
        let region = Region::rect(400, 300, 100, 200, 140, 230);
        let foot = region.foot_point().unwrap();
        assert_eq!(gap_per_foot(RemovableRole::SetMark, &region, foot), None);
        let feet: Vec<[f64; 2]> = [RemovableRole::SetMark]
            .into_iter()
            .filter_map(|role| gap_per_foot(role, &region, foot))
            .map(|f| [f.x, f64::from(f.gap)])
            .collect();
        assert!(feet.is_empty(), "no contact point");
        assert!(column_shift(&feet, 400).iter().all(|&s| s == 0));
        assert_eq!(
            gap_per_foot(RemovableRole::Roller, &region, foot),
            Some(Foot {
                x: 119.5,
                y: 229.0,
                gap: 30
            })
        );
    }

    /// SC4·C6(a) (projection L9): a 2560-wide analysis frame, two roller regions with foot
    /// points at x 800 and x 1700, the piece's lowest row 1500, largest gap 30 px → the zone is
    /// the regions dilated by 26 px (square) ∪ rows 1500 ..= 1556 over columns 800 ..= 1700, and
    /// nothing else.
    #[test]
    fn mc_sr10_zone_is_the_dilated_regions_and_the_band() {
        let (w, h) = (2560, 1707);
        let a = Region::rect(w, h, 780, 1501, 821, 1531);
        let b = Region::rect(w, h, 1680, 1501, 1721, 1531);
        assert_eq!(a.foot_point().unwrap(), [800.0, 1530.0]);
        assert_eq!(b.foot_point().unwrap(), [1700.0, 1530.0]);
        assert_eq!(zone_margin(w, h), 26);
        let z = zone(
            w,
            h,
            &[a.clone(), b.clone()],
            Some(ZoneBand {
                lowest_row: 1500,
                largest_gap: 30,
                x0: 800,
                x1: 1700,
            }),
        );
        let near = |r: &Region, x: u32, y: u32| {
            let (x0, y0, x1, y1) = r.bounds().unwrap();
            x + 26 >= x0 && x < x1 + 26 && y + 26 >= y0 && y < y1 + 26
        };
        let expected = |x: u32, y: u32| {
            near(&a, x, y)
                || near(&b, x, y)
                || ((1500..=1556).contains(&y) && (800..=1700).contains(&x))
        };
        let (zx0, zy0, zx1, zy1) = z.bounds().unwrap();
        assert!(zx0 >= 700 && zx1 <= 1800 && zy0 >= 1400 && zy1 <= 1650);
        let mut count = 0;
        for y in 1400..1650 {
            for x in 700..1800 {
                assert_eq!(z.contains(x, y), expected(x, y), "({x}, {y})");
                count += u64::from(expected(x, y));
            }
        }
        assert_eq!(z.area(), count);
        // Untrusted mask (projection L1): the dilated regions only.
        let regions_only = zone(w, h, &[a, b], None);
        assert!(!regions_only.contains(1200, 1520));
        assert!(regions_only.contains(800, 1556) && !regions_only.contains(800, 1557));
    }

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

    // ---- SC6·C1 (MC-SR11 §1, M-SR12; projection L15): the 32 rows of source × classification ×
    // enabled × preset rollers. In each row the preset's `set_extension` is the opposite of
    // `rollers`; P = native ∧ (unreviewed ∨ main) ∧ enabled; outcome `applies = P`,
    // `rollers = P ∧ r`, `set_extension = P ∧ ¬r`.

    macro_rules! c1_rows {
        ($($name:ident: $source:ident, $class:ident, $enabled:expr, $rollers:expr => $p:expr;)*) => {$(
            #[test]
            fn $name() {
                let preset = CleanupPreset {
                    rollers: $rollers,
                    set_extension: !$rollers,
                    margins: None,
                };
                assert_eq!(
                    applies_to(DevelopSource::$source, Classification::$class, $enabled, &preset),
                    Parts {
                        applies: $p,
                        rollers: $p && $rollers,
                        set_extension: $p && !$rollers,
                    }
                );
            }
        )*};
    }

    c1_rows! {
        sc6_c1_native_unreviewed_enabled_rollers_on: Native, Unreviewed, true, true => true;
        sc6_c1_native_unreviewed_enabled_rollers_off: Native, Unreviewed, true, false => true;
        sc6_c1_native_unreviewed_disabled_rollers_on: Native, Unreviewed, false, true => false;
        sc6_c1_native_unreviewed_disabled_rollers_off: Native, Unreviewed, false, false => false;
        sc6_c1_native_main_enabled_rollers_on: Native, Main, true, true => true;
        sc6_c1_native_main_enabled_rollers_off: Native, Main, true, false => true;
        sc6_c1_native_main_disabled_rollers_on: Native, Main, false, true => false;
        sc6_c1_native_main_disabled_rollers_off: Native, Main, false, false => false;
        sc6_c1_native_condition_enabled_rollers_on: Native, Condition, true, true => false;
        sc6_c1_native_condition_enabled_rollers_off: Native, Condition, true, false => false;
        sc6_c1_native_condition_disabled_rollers_on: Native, Condition, false, true => false;
        sc6_c1_native_condition_disabled_rollers_off: Native, Condition, false, false => false;
        sc6_c1_native_deleted_enabled_rollers_on: Native, Deleted, true, true => false;
        sc6_c1_native_deleted_enabled_rollers_off: Native, Deleted, true, false => false;
        sc6_c1_native_deleted_disabled_rollers_on: Native, Deleted, false, true => false;
        sc6_c1_native_deleted_disabled_rollers_off: Native, Deleted, false, false => false;
        sc6_c1_capture_one_unreviewed_enabled_rollers_on: CaptureOne, Unreviewed, true, true => false;
        sc6_c1_capture_one_unreviewed_enabled_rollers_off: CaptureOne, Unreviewed, true, false => false;
        sc6_c1_capture_one_unreviewed_disabled_rollers_on: CaptureOne, Unreviewed, false, true => false;
        sc6_c1_capture_one_unreviewed_disabled_rollers_off: CaptureOne, Unreviewed, false, false => false;
        sc6_c1_capture_one_main_enabled_rollers_on: CaptureOne, Main, true, true => false;
        sc6_c1_capture_one_main_enabled_rollers_off: CaptureOne, Main, true, false => false;
        sc6_c1_capture_one_main_disabled_rollers_on: CaptureOne, Main, false, true => false;
        sc6_c1_capture_one_main_disabled_rollers_off: CaptureOne, Main, false, false => false;
        sc6_c1_capture_one_condition_enabled_rollers_on: CaptureOne, Condition, true, true => false;
        sc6_c1_capture_one_condition_enabled_rollers_off: CaptureOne, Condition, true, false => false;
        sc6_c1_capture_one_condition_disabled_rollers_on: CaptureOne, Condition, false, true => false;
        sc6_c1_capture_one_condition_disabled_rollers_off: CaptureOne, Condition, false, false => false;
        sc6_c1_capture_one_deleted_enabled_rollers_on: CaptureOne, Deleted, true, true => false;
        sc6_c1_capture_one_deleted_enabled_rollers_off: CaptureOne, Deleted, true, false => false;
        sc6_c1_capture_one_deleted_disabled_rollers_on: CaptureOne, Deleted, false, true => false;
        sc6_c1_capture_one_deleted_disabled_rollers_off: CaptureOne, Deleted, false, false => false;
    }

    // ---- SC6·C6 (MC-SR12 §1, M-SR13; projection L13): one `status_of` test per row.

    fn status(results: CleanupResults) -> (CleanupStatus, Vec<CheckReason>) {
        status_of(&results)
    }

    #[test]
    fn sc6_c6_nothing_found_nothing_evened_is_none_found() {
        assert_eq!(
            status(CleanupResults::default()),
            (CleanupStatus::NoneFound, vec![])
        );
    }

    #[test]
    fn sc6_c6_a_region_rebuilt_is_applied() {
        assert_eq!(
            status(CleanupResults {
                rebuilt: true,
                ..CleanupResults::default()
            }),
            (CleanupStatus::Applied, vec![])
        );
    }

    #[test]
    fn sc6_c6_evened_only_is_applied() {
        assert_eq!(
            status(CleanupResults {
                evened: true,
                ..CleanupResults::default()
            }),
            (CleanupStatus::Applied, vec![])
        );
    }

    #[test]
    fn sc6_c6_rebuilt_with_similar_colour_is_check() {
        assert_eq!(
            status(CleanupResults {
                rebuilt: true,
                reasons: vec![CheckReason::SimilarColour],
                ..CleanupResults::default()
            }),
            (CleanupStatus::Check, vec![CheckReason::SimilarColour])
        );
    }

    #[test]
    fn sc6_c6_no_method_only_is_check() {
        assert_eq!(
            status(CleanupResults {
                reasons: vec![CheckReason::NoMethod],
                ..CleanupResults::default()
            }),
            (CleanupStatus::Check, vec![CheckReason::NoMethod])
        );
    }

    #[test]
    fn sc6_c6_no_method_and_set_region_unknown_is_check_with_both() {
        assert_eq!(
            status(CleanupResults {
                reasons: vec![CheckReason::SetRegionUnknown, CheckReason::NoMethod],
                ..CleanupResults::default()
            }),
            (
                CleanupStatus::Check,
                vec![CheckReason::NoMethod, CheckReason::SetRegionUnknown]
            )
        );
    }

    #[test]
    fn sc6_c6_rebuilt_with_mask_untrusted_is_check() {
        assert_eq!(
            status(CleanupResults {
                rebuilt: true,
                reasons: vec![CheckReason::MaskUntrusted],
                ..CleanupResults::default()
            }),
            (CleanupStatus::Check, vec![CheckReason::MaskUntrusted])
        );
    }

    // ---- SC6·C6(g) (MC-SR12 §2, projection L12): `similar_colour`'s four cases on a 200 × 100
    // rendition (long edge 200: "near" is 2 px). The violet roller (hue 280°, saturation 0.6) is
    // 90…110 × 60…80; the piece part sits on it, or 2 % of the long edge (4 px) above it.

    /// An 8-bit sRGB pixel of HSV `hue`, `saturation` at value 1.
    fn hsv(hue: f64, saturation: f64) -> [u8; 3] {
        let c = saturation;
        let h = hue / 60.0;
        let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = 1.0 - c;
        [r, g, b].map(|v| ((v + m) * 255.0).round() as u8)
    }

    /// The rendition, the roller region and the piece region of one case.
    fn similar_case(hue: f64, saturation: f64, gap: u32) -> (AnalysisRendition, Region, Region) {
        let (w, h) = (200u32, 100u32);
        let roller = Region::rect(w, h, 90, 60, 110, 80);
        let piece = Region::rect(w, h, 60, 20, 140, 60 - gap);
        let mut pixels = vec![128u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let colour = if roller.contains(x, y) {
                    Some(hsv(280.0, 0.6))
                } else if piece.contains(x, y) {
                    Some(hsv(hue, saturation))
                } else {
                    None
                };
                if let Some(c) = colour {
                    let i = ((y * w + x) * 4) as usize;
                    pixels[i..i + 3].copy_from_slice(&c);
                }
            }
        }
        (
            AnalysisRendition {
                width: w,
                height: h,
                pixels,
            },
            roller,
            piece,
        )
    }

    #[test]
    fn sc6_c6g_touching_part_of_hue_290_is_similar() {
        let (image, roller, piece) = similar_case(290.0, 0.5, 0);
        assert!(similar_colour(&image, &roller, &piece));
    }

    #[test]
    fn sc6_c6g_touching_part_of_hue_300_is_not_similar() {
        let (image, roller, piece) = similar_case(300.0, 0.5, 0);
        assert!(!similar_colour(&image, &roller, &piece));
    }

    #[test]
    fn sc6_c6g_part_of_saturation_0_1_is_not_similar() {
        let (image, roller, piece) = similar_case(290.0, 0.1, 0);
        assert!(!similar_colour(&image, &roller, &piece));
    }

    #[test]
    fn sc6_c6g_part_two_percent_of_the_long_edge_away_is_not_similar() {
        let (image, roller, piece) = similar_case(290.0, 0.5, 4);
        assert!(!similar_colour(&image, &roller, &piece));
    }
}
