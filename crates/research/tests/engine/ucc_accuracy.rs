//! UCc·U2 (master plan uc illustrator §6 PM, MV, CS; book `08D` §28.1–§28.4): the run uses the
//! engine's accuracy steps, through the research engine harness. Rows UCc·C8–C13.
//!
//! - C8: the extensions table of `cr34_parts.rs` (`sideboard_front`, Width a decimal extent line
//!   at the bottom, Extensions a parts line `extension` along the top); the spots fake answers
//!   with the side as the model writes it ("top, left to right").
//! - C9: the chair Front (`dchairA_main`): Width (a decimal field, 45 cm) by extent at the bottom
//!   gives the horizontal scale; Seat depth (decimal, 20 cm) is a straight `spots` line between
//!   two named ends along the top.
//! - C10–C12: `sideboard_front` drawings built by the test at run time (fixtures never edited).
//! - C13: the Views assistant's setup call (`va4a_setup_call.rs` fixture).

use image::{Rgb, RgbImage};
use psm_core::domain::{
    attribute::CoreType,
    dimension_guide::GuideLineSpec,
    illustration::{CheckOutcome, IllustrationState},
};
use psm_research::{
    domain::{RunState, Stage},
    fakes,
    illustrate::{
        clear::{SILHOUETTE_BORDER_SHARE, clear_white, crop_to_silhouette},
        cutout::FakeCutout,
        mask::Mask,
    },
    illustrator::{RunKind, files::IllustrationFiles, place, run::style_box, trigger::job_of},
};
use serde_json::{Value as Json, json};

use crate::cr34_lengths::{decimal, dimension_of, guides, put_json, with_definitions};
use crate::cr34_parts::{DRAWING, MX, line_of, logged, tables_undrawn};
use crate::id2_runs::{Ill, TYPE, W, answered, drawing, ill, png, sha, silhouette};

// ---- helpers ---------------------------------------------------------------------------------

/// The drawing the run delivers for the recorded drawing `name` given through `Ill::style`: the
/// style answer (`fakes::drawing_of_crop`) cropped to its silhouette with the border (CS.3).
fn delivered(name: &str) -> RgbImage {
    let answered = fakes::drawing_of_crop(&drawing(name));
    let rgb = image::load_from_memory(&answered).unwrap().to_rgb8();
    crop_to_silhouette(&rgb, SILHOUETTE_BORDER_SHARE)
}

fn mask_of(rgb: &RgbImage) -> Mask {
    clear_white(rgb).silhouette
}

fn geometry(s: &Ill, view: i64) -> Json {
    serde_json::from_str(&s.view(view).geometry).unwrap()
}

fn spots_inputs(s: &Ill) -> Vec<String> {
    s.h.model
        .requests()
        .into_iter()
        .filter(|c| c.stage == Some(Stage::Spots))
        .map(|c| c.input.as_str().unwrap().to_owned())
        .collect()
}

fn at(v: &Json) -> (f64, f64) {
    (v[0].as_f64().unwrap(), v[1].as_f64().unwrap())
}

fn all_calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}

fn measured_lines(log: &str) -> Vec<&str> {
    log.lines()
        .filter(|l| l.contains("illustrator.measured"))
        .collect()
}

// ---- C8: parts matched, told how many, one span split ----------------------------------------

/// The first silhouette row of column `x` (normalised in and out).
fn top_at(mask: &Mask, x: f64) -> f64 {
    let px = (x * f64::from(mask.width)).round() as u32;
    let y = (0..mask.height)
        .find(|y| mask.get(px, *y))
        .expect("a solid pixel in the column");
    f64::from(y) / f64::from(mask.height)
}

fn part(mask: &Mask, start: f64, end: f64) -> Json {
    json!({"start_x": start, "start_y": top_at(mask, start),
           "end_x": end, "end_y": top_at(mask, end)})
}

/// The model's answer, naming the side as it writes it.
fn parts_answer(found: Vec<Json>) -> Json {
    json!({"points": [], "parts": [
        {"name": "extension", "side": "top, left to right", "found": found}
    ]})
}

/// The extensions table with entries 42 and 50 cm, drawn with `found` as the spots answer.
fn extensions(found: Vec<Json>) -> Ill {
    let s = tables_undrawn(json!(["42", "50"]), false, None);
    s.h.model.reply(Stage::Spots, "spots", parts_answer(found));
    s.styled(1, DRAWING);
    s.draw();
    s
}

#[test]
fn ucc_c8a_parts_answered_by_the_sides_first_word_are_placed() {
    let mask = mask_of(&delivered(DRAWING));
    let b = mask.bbox().unwrap();
    let x0 = f64::from(b.x0) / f64::from(mask.width) + 0.02;
    let x1 = f64::from(b.x1) / f64::from(mask.width) - 0.02;
    let mid = (x0 + x1) / 2.0;
    let s = extensions(vec![
        part(&mask, x0, mid - 0.005),
        part(&mask, mid + 0.005, x1),
    ]);
    let entry = &geometry(&s, s.front)[line_of(&s, MX).to_string()];
    let parts = entry["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 2, "{entry}");
    for p in parts {
        assert_eq!(p["origin"], "model", "{entry}");
    }
    assert_ne!(s.view(s.front).state, IllustrationState::NeedsPoints);
}

#[test]
fn ucc_c8b_the_spots_question_tells_how_many() {
    let mask = mask_of(&delivered(DRAWING));
    let s = extensions(vec![part(&mask, 0.2, 0.45), part(&mask, 0.55, 0.8)]);
    let inputs = spots_inputs(&s);
    assert_eq!(inputs.len(), 1, "one spots call");
    assert!(
        inputs[0].ends_with("Parts: extension — along the top, left to right — 2 expected"),
        "{}",
        inputs[0]
    );
}

#[test]
fn ucc_c8c_one_span_is_split_by_the_entries_lengths() {
    let mask = mask_of(&delivered(DRAWING));
    let s = extensions(vec![part(&mask, 0.20, 0.80)]);
    let view =
        s.h.service
            .illustration_points_get(s.view(s.front).id)
            .unwrap();
    let w = f64::from(view.width);
    let entry = &geometry(&s, s.front)[line_of(&s, MX).to_string()];
    let parts = entry["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 2, "{entry}");
    let split = (0.20 + 0.60 * 42.0 / 92.0) * w;
    let near = |got: f64, want: f64| (got - want).abs() <= 1.0;
    assert!(near(at(&parts[0]["a"]).0, 0.20 * w), "{entry}");
    assert!(near(at(&parts[0]["b"]).0, split), "{entry}");
    assert!(near(at(&parts[1]["a"]).0, split), "{entry}");
    assert!(near(at(&parts[1]["b"]).0, 0.80 * w), "{entry}");
    for p in parts {
        assert_eq!(p["origin"], "model", "{entry}");
    }
    assert_ne!(s.view(s.front).state, IllustrationState::NeedsPoints);
}

// ---- C9: measured values correct and complete model points -----------------------------------

const MW: &str = "measurements.width";
const SD: &str = "measurements.seat_depth";
const FRONT_EDGE: &str = "front edge of the seat";
const BACKREST: &str = "where the seat meets the backrest";
const CHAIR: &str = "dchairA_main";

/// The chair Front: Width 45 cm (decimal) by extent at the bottom, Seat depth 20 cm (decimal) a
/// straight spots line along the top between its two named ends. Not drawn.
fn chair() -> Ill {
    let s = ill();
    with_definitions(
        &s,
        vec![
            decimal(MW, "Width", CoreType::Decimal),
            decimal(SD, "Seat depth", CoreType::Decimal),
        ],
    );
    let g = guides(&s);
    g.dimension_field(dimension_of(&s, W), MW).unwrap();
    g.dimension_add(TYPE, SD).unwrap();
    g.line_add(s.front, dimension_of(&s, SD)).unwrap();
    let spec: GuideLineSpec = serde_json::from_value(json!({
        "rule": "spots", "a": {"spot": FRONT_EDGE}, "b": {"spot": BACKREST},
        "side": "top", "direction": "straight"
    }))
    .unwrap();
    g.line_set(s.front, dimension_of(&s, SD), spec).unwrap();
    put_json(&s, MW, json!("45"));
    put_json(&s, SD, json!("20"));
    s
}

/// Two points of one silhouette row of the delivered chair, `left` and `right` of the bbox
/// centre by those shares of `length` px (normalised), the row the first from the middle down
/// where both are on the piece.
fn seat_row(length: f64, left: f64, right: f64) -> ((f64, f64), (f64, f64)) {
    let mask = mask_of(&delivered(CHAIR));
    let b = mask.bbox().unwrap();
    let cx = f64::from(b.x0 + b.x1) / 2.0;
    let (xa, xb) = (cx - left * length, cx + right * length);
    let y = ((b.y0 + b.y1) / 2..=b.y1)
        .find(|y| {
            mask.get(xa.round() as u32, *y)
                && mask.get(xb.round() as u32, *y)
                && mask.get((xa.round() as u32) + 1, *y)
                && mask.get((xb.round() as u32) - 1, *y)
        })
        .expect("a seat row");
    let (w, h) = (f64::from(mask.width), f64::from(mask.height));
    ((xa / w, f64::from(y) / h), (xb / w, f64::from(y) / h))
}

/// The scale the delivered chair's Width extent gives (px per cm), before the run.
fn chair_scale() -> f64 {
    let b = mask_of(&delivered(CHAIR)).bbox().unwrap();
    f64::from(b.x1 - b.x0) / 45.0
}

fn spot(name: &str, p: Option<(f64, f64)>) -> Json {
    match p {
        Some((x, y)) => json!({"name": name, "found": true, "x": x, "y": y}),
        None => json!({"name": name, "found": false, "x": 0, "y": 0}),
    }
}

/// The run's stored scale: the Width line's length ÷ 45.
fn stored_scale(s: &Ill) -> f64 {
    let width = &geometry(s, s.front)[line_of(s, MW).to_string()];
    assert_eq!(width["origin"], "rule", "{width}");
    let (a, b) = (at(&width["a"]), at(&width["b"]));
    (b.0 - a.0).hypot(b.1 - a.1) / 45.0
}

/// The chair drawn with the seat depth answer `a`, `b`; the run's log.
fn chair_drawn(s: &Ill, a: Option<(f64, f64)>, b: Option<(f64, f64)>) -> String {
    s.h.model.reply(
        Stage::Spots,
        "spots",
        json!({"points": [spot(FRONT_EDGE, a), spot(BACKREST, b)]}),
    );
    s.styled(1, CHAIR);
    logged(|| s.draw())
}

#[test]
fn ucc_c9a_a_seat_depth_20_percent_long_is_corrected() {
    let s = chair();
    let (a, b) = seat_row(1.2 * 20.0 * chair_scale(), 0.6, 0.4);
    let log = chair_drawn(&s, Some(a), Some(b));
    let scale = stored_scale(&s);
    let seat = line_of(&s, SD);
    let line = &geometry(&s, s.front)[seat.to_string()];
    assert_eq!(line["origin"], "model", "{line}");
    let view =
        s.h.service
            .illustration_points_get(s.view(s.front).id)
            .unwrap();
    let (w, h) = (f64::from(view.width), f64::from(view.height));
    let (ga, gb) = (at(&line["a"]), at(&line["b"]));
    // End a is the farther from the piece's centre: kept; b moved to 20 cm × the scale.
    assert!(
        (ga.0 - a.0 * w).abs() < 0.5 && (ga.1 - a.1 * h).abs() < 0.5,
        "{line}"
    );
    let length = (gb.0 - ga.0).hypot(gb.1 - ga.1);
    assert!(
        (length - 20.0 * scale).abs() <= 1.0,
        "{length} vs {}",
        20.0 * scale
    );
    assert!(gb.0 > ga.0 && (gb.1 - ga.1).abs() < 0.5, "{line}");
    let measured = measured_lines(&log);
    assert_eq!(measured.len(), 1, "{log}");
    assert!(
        measured[0].contains(&format!("line={seat} kind=corrected")),
        "{}",
        measured[0]
    );
}

#[test]
fn ucc_c9b_a_seat_depth_with_one_end_found_is_completed() {
    let s = chair();
    let (a, _) = seat_row(20.0 * chair_scale(), 0.5, 0.5);
    let log = chair_drawn(&s, Some(a), None);
    let scale = stored_scale(&s);
    let seat = line_of(&s, SD);
    let line = &geometry(&s, s.front)[seat.to_string()];
    assert_eq!(line["origin"], "model", "{line}");
    let (ga, gb) = (at(&line["a"]), at(&line["b"]));
    assert!((gb.0 - ga.0 - 20.0 * scale).abs() <= 1.0, "{line}");
    assert!((gb.1 - ga.1).abs() < 1e-9, "{line}");
    assert_ne!(s.view(s.front).state, IllustrationState::NeedsPoints);
    let measured = measured_lines(&log);
    assert_eq!(measured.len(), 1, "{log}");
    assert!(
        measured[0].contains(&format!("line={seat} kind=completed")),
        "{}",
        measured[0]
    );
}

#[test]
fn ucc_c9c_human_points_win_over_the_measured_value() {
    let s = chair();
    let (a, b) = seat_row(1.2 * 20.0 * chair_scale(), 0.6, 0.4);
    chair_drawn(&s, Some(a), Some(b));
    let seat = line_of(&s, SD);
    let row = s.view(s.front);
    s.h.service
        .illustration_points_set(row.id, seat, None, (0.3, 0.5), (0.6, 0.5))
        .unwrap();
    let human = s.view(s.front).human_points;
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    s.h.model.reply(
        Stage::Spots,
        "spots",
        json!({"points": [spot(FRONT_EDGE, Some(a)), spot(BACKREST, Some(b))]}),
    );
    let log = logged(|| s.h.tick(0));
    let runs = s.runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(job_of(&runs[1]).unwrap().kind, RunKind::Place);
    assert_eq!(runs[1].state, RunState::Finished);
    let after = s.view(s.front);
    assert_eq!(after.human_points, human, "the human points are kept");
    let view = s.h.service.illustration_points_get(after.id).unwrap();
    let (w, h) = (f64::from(view.width), f64::from(view.height));
    let line = &geometry(&s, s.front)[seat.to_string()];
    assert_eq!(line["origin"], "human", "{line}");
    let (ga, gb) = (at(&line["a"]), at(&line["b"]));
    assert!(
        (ga.0 - 0.3 * w).abs() < 1e-6 && (ga.1 - 0.5 * h).abs() < 1e-6,
        "{line}"
    );
    assert!(
        (gb.0 - 0.6 * w).abs() < 1e-6 && (gb.1 - 0.5 * h).abs() < 1e-6,
        "{line}"
    );
    assert!(measured_lines(&log).is_empty(), "{log}");
}

// ---- C10: the delivered drawing is cropped to its silhouette ---------------------------------

/// The recorded drawing's piece on a white canvas twice its size, placed off-centre (an eighth
/// of the piece from the top left).
fn off_centre() -> RgbImage {
    let rgb = image::load_from_memory(&drawing("sideboard_front"))
        .unwrap()
        .to_rgb8();
    let b = silhouette("sideboard_front").bbox().unwrap();
    let (pw, ph) = (b.width(), b.height());
    let mut canvas = RgbImage::from_pixel(pw * 2, ph * 2, Rgb([255, 255, 255]));
    let (ox, oy) = (pw / 8, ph / 8);
    for y in 0..ph {
        for x in 0..pw {
            canvas.put_pixel(ox + x, oy + y, *rgb.get_pixel(b.x0 + x, b.y0 + y));
        }
    }
    canvas
}

#[test]
fn ucc_c10a_the_drawing_is_cropped_and_centred() {
    let s = ill();
    let answer = off_centre();
    let before = mask_of(&answer).stats().unwrap();
    assert!(before.offset.0 < -0.1, "the answer's piece is off-centre");
    s.cut("sideboard_front");
    s.style_exact(png(&answer));
    s.check("check:1", "sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    let d = s.drawing_of(photo);
    let files = IllustrationFiles::new(&s.h.app.app.paths.root);
    let stored = image::open(files.png_path(&d.drawing_sha))
        .unwrap()
        .to_rgb8();
    let b = before.bbox;
    let border = (SILHOUETTE_BORDER_SHARE * f64::from(b.width().max(b.height()))).round() as u32;
    assert_eq!(
        stored.dimensions(),
        (b.width() + 2 * border, b.height() + 2 * border)
    );
    let after = mask_of(&stored).stats().unwrap();
    assert!(
        after.offset.0.abs() <= 0.005 && after.offset.1.abs() <= 0.005,
        "{:?}",
        after.offset
    );
    let view =
        s.h.service
            .illustration_points_get(s.view(s.front).id)
            .unwrap();
    assert_eq!((view.width, view.height), stored.dimensions());
}

#[test]
fn ucc_c10b_a_drawing_delivered_before_keeps_its_canvas() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    let d = s.drawing_of(photo);
    // A drawing as delivered before UCc: the whole uncropped canvas.
    let files = IllustrationFiles::new(&s.h.app.app.paths.root);
    let old = files.put_png(&drawing("sideboard_front")).unwrap();
    assert_eq!(old, sha(&drawing("sideboard_front")));
    s.h.query(|c| {
        c.execute(
            "UPDATE illustration_drawings SET drawing_sha=?1 WHERE id=?2",
            rusqlite::params![old, d.id],
        )
        .unwrap()
    });
    let webp = s.view(s.front).webp_sha;
    s.h.put(&psm_core::domain::attribute::Value {
        item_id: s.h.item_id,
        key: W.into(),
        value: json!({"value": "50", "unit": "CENTIMETERS"}).to_string(),
        valid: true,
        provenance: psm_core::domain::attribute::Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_000);
    assert_ne!(
        s.view(s.front).webp_sha,
        webp,
        "the value change recomposed"
    );
    assert_eq!(s.runs().len(), 1, "no run");
    let after = s.drawing_of(photo);
    assert_eq!((after.id, after.drawing_sha.as_str()), (d.id, old.as_str()));
    assert_eq!(
        std::fs::read(files.png_path(&old)).unwrap(),
        drawing("sideboard_front")
    );
}

// ---- C11: no piece found, no call ------------------------------------------------------------

#[test]
fn ucc_c11_a_failed_cutout_stops_the_run_before_any_call() {
    let s = ill();
    s.h.ill.cutout.set(FakeCutout::failing("no piece"));
    s.style(drawing("sideboard_front"));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(all_calls(&s), 0, "no gateway call");
    assert_eq!(run.state, RunState::Failed);
    assert_eq!(
        run.error.as_deref(),
        Some("Could not find the piece in the photo")
    );
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::Failed);
    assert_eq!(
        front.reason.as_deref(),
        Some("Could not find the piece in the photo")
    );
    assert_eq!(s.drawing_count(), 0);
}

// ---- C12: the position and fill backstop -----------------------------------------------------

/// UCo re-derivation (master_plan_uc_1217 §8): `rgb`'s content scaled to 70 % on each axis on a
/// white canvas of its size, its left top at (0.27·W, 0.15·H): 12 % of the canvas right of centre,
/// unclipped (a clipped piece keeps its box fill under CP.2, so the old 15 % shift could pass).
fn shifted(rgb: &RgbImage) -> RgbImage {
    let (w, h) = rgb.dimensions();
    let (sw, sh) = (
        (0.7 * f64::from(w)).round() as u32,
        (0.7 * f64::from(h)).round() as u32,
    );
    let small = image::imageops::resize(rgb, sw, sh, image::imageops::FilterType::Nearest);
    let (dx, dy) = (
        (0.27 * f64::from(w)).round() as u32,
        (0.15 * f64::from(h)).round() as u32,
    );
    RgbImage::from_fn(w, h, |x, y| {
        if x >= dx && y >= dy && x - dx < sw && y - dy < sh {
            *small.get_pixel(x - dx, y - dy)
        } else {
            Rgb([255, 255, 255])
        }
    })
}

#[test]
fn ucc_c12a_a_shifted_drawing_is_stopped_by_the_backstop() {
    let s = ill();
    // The style crop of the recorded drawing (as `fakes::drawing_of_crop`), its content scaled
    // and moved right of centre (UCo §8).
    let recorded = image::load_from_memory(&drawing("sideboard_front"))
        .unwrap()
        .to_rgb8();
    let b = style_box(&silhouette("sideboard_front"));
    let crop = image::imageops::crop_imm(&recorded, b.x0, b.y0, b.width(), b.height()).to_image();
    let answer = shifted(&crop);
    s.cut("sideboard_front");
    s.style_exact(png(&answer));
    s.check("check:1", "sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(s.calls(run.id), vec![answered("style", "style:1")]);
    let d = s.drawing_of(photo);
    assert_eq!(d.check, CheckOutcome::Backstop);
    assert_eq!(d.reason.as_deref(), Some(place::PLACEMENT_REASON));
    assert_eq!(
        place::PLACEMENT_REASON,
        "The drawing's position or size differs from the photo"
    );
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsCheck);
}

#[test]
fn ucc_c12b_the_unshifted_drawing_is_checked() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(
        s.calls(run.id),
        vec![answered("style", "style:1"), answered("check", "check:1")]
    );
    assert_eq!(s.drawing_of(photo).check, CheckOutcome::Passed);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}

// ---- C13: the setup words --------------------------------------------------------------------

#[test]
fn ucc_c13_the_setup_call_gets_the_three_sentences() {
    let (s, id) = crate::va4a_setup_call::fixture();
    crate::va4a_setup_call::run(&s, id, crate::va4a_setup_call::answer());
    let requests = s.h.model.requests();
    assert_eq!(requests.len(), 1);
    let instructions = &requests[0].instructions;
    for sentence in [
        "For a chair's or a seat's overall width, propose the extent rule (outermost left to outermost right of the silhouette).",
        "For a seat depth, name both ends: \"front edge of the seat\" and \"where the seat meets the backrest\".",
        "For repeated parts, name the parts themselves (for an extending table \"leaf\"), never the field.",
    ] {
        assert!(instructions.contains(sentence), "{instructions}");
    }
}
