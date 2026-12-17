//! UCo (book `08D` §31; master_plan_uc_1217 §6 CP): the check unit on the X-legged table of
//! 17 December (T7, evidence usage_2026-12-17 §5), flagged drawings re-evaluated only at their
//! next check (C4–C5), and a flagged drawing with a missing line (C6).

use image::{Rgb, RgbImage};
use psm_core::{
    domain::illustration::{CheckOutcome, IllustrationState},
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::Stage,
    illustrate::{backstop::IOU_MIN, cutout::FakeCutout, mask::Mask},
    illustrator::{RunKind, api::IllustrationCard, place, trigger::job_of},
};
use serde_json::json;

use crate::cr34_parts::logged;
use crate::id2_runs::{Ill, TYPE, answered, drawing, ill, png, run_photo, seat_answer, tweaked};

/// The plan's X-table shape (`uco_fill.rs`'s fixture): inside the box (x0, y0, w, h) the top
/// `top` rows and the two crossed legs `leg` wide; the triangle between the top and the crossing
/// is enclosed and open.
fn in_x_table(x: u32, y: u32, (x0, y0, w, h): (u32, u32, u32, u32), top: u32, leg: u32) -> bool {
    if x < x0 || x >= x0 + w || y < y0 || y >= y0 + h {
        return false;
    }
    if y < y0 + top {
        return true;
    }
    let near = |(ax, ay): (f64, f64), (bx, by): (f64, f64)| {
        let (dx, dy) = (bx - ax, by - ay);
        let (fx, fy) = (f64::from(x), f64::from(y));
        (dy * (fx - ax) - dx * (fy - ay)).abs() / (dx * dx + dy * dy).sqrt() <= f64::from(leg) / 2.0
    };
    let (l, r) = (f64::from(x0), f64::from(x0 + w - 1));
    let (t, b) = (f64::from(y0 + top), f64::from(y0 + h - 1));
    near((l, t), (r, b)) || near((r, t), (l, b))
}

fn x_table(cw: u32, ch: u32, b: (u32, u32, u32, u32), top: u32, leg: u32) -> Mask {
    let mut mask = Mask::new(cw, ch);
    for y in 0..ch {
        for x in 0..cw {
            mask.set(x, y, in_x_table(x, y, b, top, leg));
        }
    }
    mask
}

const INK: Rgb<u8> = Rgb([60, 52, 48]);
const WHITE: Rgb<u8> = Rgb([255, 255, 255]);

/// T7's cut-out: the table in a 1600 × 1000 photo, its triangle open (a hole of the mask).
fn t7_cutout() -> FakeCutout {
    FakeCutout::new(x_table(1600, 1000, (184, 172, 1232, 656), 40, 32))
}

/// A right drawing of T7 as the style call answers it: 768 × 512, legs a little thicker.
fn t7_drawing() -> Vec<u8> {
    png(&RgbImage::from_fn(768, 512, |x, y| {
        if in_x_table(x, y, (20, 58, 728, 396), 22, 26) {
            INK
        } else {
            WHITE
        }
    }))
}

/// C1(e)'s solid panel at C4's scale: the open spaces drawn filled in.
fn t7_panel() -> Vec<u8> {
    png(&RgbImage::from_fn(768, 512, |x, y| {
        if (20..=747).contains(&x) && (58..=453).contains(&y) {
            INK
        } else {
            WHITE
        }
    }))
}

fn backstop_lines(log: &str, outcome: &str) -> usize {
    log.lines()
        .filter(|l| l.contains(&format!("stage=backstop outcome={outcome}")))
        .count()
}

#[test]
fn uco_c4a_the_t7_table_passes_the_backstops_and_is_checked() {
    let s = ill();
    s.h.ill.cutout.set(t7_cutout());
    s.style_exact(t7_drawing());
    s.check("check:1", "sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![answered("style", "style:1"), answered("check", "check:1")]
    );
    let d = s.drawing_of(photo);
    assert_eq!(d.check, CheckOutcome::Passed);
    let iou = d.iou.expect("the IoU-by-box ran");
    assert!(iou >= IOU_MIN, "iou {iou}");
    assert_ne!(s.view(s.front).state, IllustrationState::NeedsCheck);
}

#[test]
fn uco_c4b_one_backstop_ok_line() {
    let s = ill();
    s.h.ill.cutout.set(t7_cutout());
    s.style_exact(t7_drawing());
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    let log = logged(|| s.draw());
    let run = s.run();
    let ok: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("stage=backstop outcome=ok"))
        .collect();
    assert_eq!(ok.len(), 1, "{log}");
    assert!(
        ok[0].contains(&format!(
            "illustrator.stage run={} stage=backstop outcome=ok",
            run.id
        )),
        "{log}"
    );
    for outcome in ["fill", "position", "differs"] {
        assert_eq!(backstop_lines(&log, outcome), 0, "{log}");
    }
}

/// C5(a)'s state: the T7 photo drawn as a solid panel, stopped by the size check, as the 12-17
/// drawings were.
fn flagged() -> (Ill, i64) {
    let s = ill();
    s.h.ill.cutout.set(t7_cutout());
    s.style_exact(t7_panel());
    s.check("check:1", "sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsCheck);
    assert_eq!(front.reason.as_deref(), Some(place::PLACEMENT_REASON));
    assert_eq!(s.drawing_of(photo).check, CheckOutcome::Backstop);
    (s, photo)
}

fn left_needs_check(s: &Ill) {
    let front = s.view(s.front);
    assert!(
        matches!(
            front.state,
            IllustrationState::ToCheck | IllustrationState::NeedsPoints
        ),
        "{:?}",
        front.state
    );
    assert_ne!(front.reason.as_deref(), Some(place::PLACEMENT_REASON));
}

#[test]
fn uco_c5a_a_flagged_drawing_is_not_redrawn_by_itself() {
    let (s, _) = flagged();
    let before = s.view(s.front);
    for _ in 0..3 {
        s.h.service.illustrator_noted(s.h.session_id);
        s.h.tick(1_100);
    }
    assert_eq!(s.runs().len(), 1, "no new run");
    let after = s.view(s.front);
    assert_eq!(
        (after.state, after.reason, after.drawing_id),
        (before.state, before.reason, before.drawing_id)
    );
}

#[test]
fn uco_c5b_redraw_re_evaluates_the_warning() {
    let (s, _) = flagged();
    s.style_exact(t7_drawing());
    let id = s.view(s.front).id;
    s.h.service.illustration_redraw(id).unwrap();
    s.h.tick(0);
    let runs = s.runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(job_of(&runs[1]).unwrap().kind, RunKind::Draw);
    assert_eq!(
        s.calls(runs[1].id),
        vec![answered("style", "style:1"), answered("check", "check:1")]
    );
    left_needs_check(&s);
}

#[test]
fn uco_c5c_send_back_re_evaluates_the_warning() {
    let (s, _) = flagged();
    s.style_exact(t7_drawing());
    let id = s.view(s.front).id;
    let log = logged(|| {
        s.h.service
            .illustration_send_back(id, "the legs are thinner")
            .unwrap();
        s.h.tick(0);
    });
    let runs = s.runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(job_of(&runs[1]).unwrap().kind, RunKind::Correct);
    assert_eq!(
        s.calls(runs[1].id),
        vec![answered("style", "style:1"), answered("check", "check:1")]
    );
    // Both backstops ran and passed (one `ok` line after the IoU), then the check call.
    assert_eq!(backstop_lines(&log, "ok"), 1, "{log}");
    assert_eq!(backstop_lines(&log, "fill"), 0, "{log}");
    assert_eq!(
        s.drawing_of(run_photo(&runs[1])).check,
        CheckOutcome::Passed
    );
    left_needs_check(&s);
}

// ---- C6: a flagged drawing with a missing line -----------------------------------------------

/// C6(a)'s state: the Side shot (`dchairA_side`, the seat line by `spots`) drawn twice with a
/// shape difference found each time, and the seat spot not found.
fn side_flagged_with_a_missing_line() -> (Ill, i64) {
    let s = ill();
    let finding = json!({"faithful": false, "missing_parts": [], "extra_parts": [],
                         "shape_differences": ["The backrest is drawn taller than in the photo."]});
    s.h.model.reply(Stage::Check, "check:1", finding.clone());
    s.h.model.reply(Stage::Check, "check:2", finding);
    s.h.model.reply(Stage::Spots, "spots", seat_answer(false));
    s.cut("dchairA_side");
    let first = drawing("dchairA_side");
    s.style_for("style:1", first.clone());
    s.style_for("style:2", tweaked(&first));
    let photo = s.shoot(2, "dchairA_side");
    s.draw();
    (s, photo)
}

fn side_card(s: &Ill) -> IllustrationCard {
    s.h.service
        .illustrations_list(s.h.session_id)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == s.side)
        .expect("Side's card")
}

/// The name the card gives the seat line: its field's label (`id2_runs::definitions`).
const SEAT_LINE: &str = "Seat height";

#[test]
fn uco_c6a_a_flagged_card_lists_its_missing_line() {
    let (s, photo) = side_flagged_with_a_missing_line();
    let d = s.drawing_of(photo);
    assert_eq!(d.check, CheckOutcome::Findings);
    let card = side_card(&s);
    assert_eq!(card.state, "needs_check");
    assert!(card.reason.is_some());
    assert_eq!(card.reason, d.reason);
    assert_eq!(card.unplaced, vec![SEAT_LINE.to_owned()]);
}

#[test]
fn uco_c6b_approving_with_the_line_missing_is_possible() {
    let (s, _) = side_flagged_with_a_missing_line();
    let before = side_card(&s);
    s.h.service
        .illustration_approve(before.illustration_id.unwrap())
        .unwrap();
    let after = side_card(&s);
    assert!(after.approved);
    assert_eq!(after.unplaced, before.unplaced);
}

#[test]
fn uco_c6c_placing_the_points_keeps_the_warning_and_empties_the_list() {
    let (s, _) = side_flagged_with_a_missing_line();
    let before = side_card(&s);
    let guide = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    let id = before.illustration_id.unwrap();
    // Side's one line is the seat line, the one listed.
    assert_eq!(before.unplaced, vec![SEAT_LINE.to_owned()]);
    let missing: Vec<i64> = guide
        .lines
        .iter()
        .filter(|l| l.view_id == s.side)
        .map(|l| l.id)
        .collect();
    assert_eq!(missing.len(), before.unplaced.len());
    for line in missing {
        s.h.service
            .illustration_points_set(id, line, None, (0.8, 0.5), (0.8, 0.95))
            .unwrap();
    }
    let after = side_card(&s);
    assert_eq!(after.state, "needs_check");
    assert_eq!(after.reason, before.reason);
    assert_eq!(after.unplaced, Vec::<String>::new());
}
