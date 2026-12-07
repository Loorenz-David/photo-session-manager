//! ID2·U4: after the run (master plan illustrator §5 DI5.6–DI5.8, IS2–IS5, KG.1–KG.2, DI1.3,
//! DI1.5): value redraws, the source change, the card actions, corrections, keep as guide and
//! the render, through the research engine harness.

use std::sync::{Arc, Mutex};

use psm_core::{
    Error,
    domain::{
        attribute::{AiStatus, Provenance, Value},
        illustration::IllustrationState,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::{RunState, Stage},
    illustrate::{
        cutout::FakeCutout,
        ports::{STYLE_INSTRUCTION, style_prompt},
    },
    illustrator::{RunKind, api::KeepResult, place, trigger::job_of},
    service::ResearchService,
};
use serde_json::{Value as Json, json};

use crate::id2_runs::{
    H, Ill, SEAT, TYPE, W, drawing, ill, png, prices, seat_answer, sha, silhouette, tampered,
};

fn svc(s: &Ill) -> &ResearchService {
    &s.h.service
}

fn put(s: &Ill, key: &str, value: &str, unit: &str) {
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: key.into(),
        value: json!({"value": value, "unit": unit}).to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
}

/// A value event of the session and one runner turn.
fn value_event(s: &Ill) {
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_000);
}

fn all_calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}

fn line_id(dimension_key: &str, view_id: i64) -> impl Fn(&Ill) -> i64 {
    let key = dimension_key.to_owned();
    move |s: &Ill| {
        let guide = DimensionGuideService::new(s.h.app.store())
            .get(TYPE)
            .unwrap();
        let dimension = guide
            .dimensions
            .iter()
            .find(|d| d.attribute_key == key)
            .unwrap()
            .id;
        guide
            .lines
            .iter()
            .find(|l| l.view_id == view_id && l.dimension_id == dimension)
            .unwrap()
            .id
    }
}

fn geometry(s: &Ill, view: i64) -> Json {
    serde_json::from_str(&s.view(view).geometry).unwrap()
}

fn snapshot(s: &Ill, view: i64) -> Json {
    serde_json::from_str(&s.view(view).values_snapshot).unwrap()
}

fn lengths() -> Json {
    json!({"CENTIMETERS": 100, "INCHES": 254})
}

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Lines {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The log text written on this thread while `f` runs.
fn logged(f: impl FnOnce()) -> String {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(lines.0.lock().unwrap().clone()).unwrap()
}

/// Front drawn from `sideboard_front` and to check.
fn front_delivered() -> (Ill, i64) {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    (s, photo)
}

/// Side drawn from `dchairA_side` with the seat spot answered (`found`).
fn side_delivered(found: bool) -> Ill {
    let s = ill();
    s.h.model.reply(Stage::Spots, "spots", seat_answer(found));
    s.styled(2, "dchairA_side");
    s.draw();
    s
}

// ---- C21: values -----------------------------------------------------------------------------

#[test]
fn id2_c21a_value_change_redraws_without_a_call_and_keeps_approval() {
    let (s, _) = front_delivered();
    let front = s.view(s.front).id;
    svc(&s).illustration_approve(front).unwrap();
    let before = s.view(s.front);
    let calls = all_calls(&s);
    let events = s.changed_events();
    put(&s, W, "50", "CENTIMETERS");
    let log = logged(|| value_event(&s));
    let after = s.view(s.front);
    assert_ne!(after.webp_sha, before.webp_sha);
    assert!(s.webp_path(after.webp_sha.as_deref().unwrap()).is_file());
    let values = snapshot(&s, s.front);
    assert_eq!(values[W]["value"], "50");
    assert_eq!(
        place::label_for(Some(&values[W]), &lengths()),
        place::LineLabel::Label("50 cm".into())
    );
    assert_eq!(all_calls(&s), calls, "zero new calls");
    assert!(after.approved, "approval kept");
    assert_eq!(s.changed_events(), events + 1);
    assert!(
        log.lines().any(|l| l.contains(&format!(
            "illustrator.redrawn illustration={front} reason=values calls=0"
        ))),
        "{log}"
    );
}

#[test]
fn id2_c21b_cleared_or_missing_value_drops_the_line() {
    let (s, _) = front_delivered();
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: W.into(),
        value: json!({"value": "45", "unit": "CENTIMETERS"}).to_string(),
        valid: true,
        provenance: Provenance::Ai,
        ai_confidence: None,
        ai_status: Some(AiStatus::Cleared),
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
    value_event(&s);
    let values = snapshot(&s, s.front);
    assert!(values.get(W).is_none(), "the width line is not drawn");
    assert_eq!(values[H]["value"], "80", "the height line stays");
    let item = s.h.item_id;
    s.h.query(|c| {
        c.execute(
            "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
            rusqlite::params![item, W],
        )
        .unwrap()
    });
    value_event(&s);
    let values = snapshot(&s, s.front);
    assert!(values.get(W).is_none());
    assert_eq!(values[H]["value"], "80");
}

#[test]
fn id2_c21c_unknown_unit_draws_without_a_number() {
    let (s, _) = front_delivered();
    put(&s, H, "80", "FURLONGS");
    value_event(&s);
    let front = s.view(s.front);
    assert_eq!(front.reason.as_deref(), Some("unknown unit"));
    let values = snapshot(&s, s.front);
    assert_eq!(values[H]["unit"], "FURLONGS");
    assert_eq!(
        place::label_for(Some(&values[H]), &lengths()),
        place::LineLabel::UnknownUnit
    );
}

#[test]
fn id2_c21d_inches_in_centimetres() {
    let (s, _) = front_delivered();
    put(&s, W, "47.25", "INCHES");
    value_event(&s);
    let values = snapshot(&s, s.front);
    assert_eq!(
        place::label_for(Some(&values[W]), &lengths()),
        place::LineLabel::Label("120 cm".into())
    );
}

#[test]
fn id2_c21e_no_shown_value_changed_no_redraw() {
    let (s, _) = front_delivered();
    let before = s.view(s.front);
    let events = s.changed_events();
    put(&s, SEAT, "47", "CENTIMETERS");
    value_event(&s);
    value_event(&s);
    assert_eq!(s.view(s.front).webp_sha, before.webp_sha);
    assert_eq!(s.changed_events(), events);
}

// ---- C22: the source change ------------------------------------------------------------------

#[test]
fn id2_c22a_replaced_photo_out_of_date_then_drawn_again() {
    let (s, first) = front_delivered();
    let front = s.view(s.front).id;
    svc(&s).illustration_approve(front).unwrap();
    let width = line_id(W, s.front)(&s);
    svc(&s)
        .illustration_points_set(front, width, (0.1, 0.9), (0.9, 0.9))
        .unwrap();
    let old = s.view(s.front).webp_sha.unwrap();
    let second = s.shoot(1, "sideboard_front");
    assert_ne!(first, second);
    s.h.tick(100);
    let row = s.view(s.front);
    assert_eq!(row.state, IllustrationState::OutOfDate);
    assert!(!row.approved);
    assert_eq!(row.human_points, "{}");
    assert_eq!(
        row.webp_sha.as_deref(),
        Some(old.as_str()),
        "the old WebP is kept"
    );
    assert!(s.webp_path(&old).is_file());
    s.h.tick(1_000);
    let runs = s.runs();
    assert_eq!(runs.len(), 2);
    let job = job_of(&runs[1]).unwrap();
    assert_eq!((job.photo_id, job.kind), (second, RunKind::Draw));
    assert_eq!(s.view(s.front).source_photo_id, Some(second));
}

#[test]
fn id2_c22b_photo_moved_out_out_of_date_no_run() {
    let (s, photo) = front_delivered();
    s.h.app.review().delete(photo).unwrap();
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(100);
    s.h.tick(5_000);
    assert_eq!(s.view(s.front).state, IllustrationState::OutOfDate);
    assert_eq!(s.runs().len(), 1, "no run");
}

#[test]
fn id2_c22c_composition_change_changes_nothing() {
    let (s, photo) = front_delivered();
    let before = s.view(s.front);
    s.h.recompose(photo);
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(5_000);
    assert_eq!(s.view(s.front), before);
    assert_eq!(s.runs().len(), 1);
}

// ---- C23: approve, remove, draw, redraw, cancel ---------------------------------------------

#[test]
fn id2_c23a_approve_where_allowed() {
    // to_check
    let (s, _) = front_delivered();
    let front = s.view(s.front).id;
    assert!(matches!(
        svc(&s).illustration_unapprove(front),
        Err(Error::IllustrationActionRefused)
    ));
    svc(&s).illustration_approve(front).unwrap();
    assert!(s.view(s.front).approved);
    // out_of_date
    s.shoot(1, "sideboard_front");
    s.h.tick(100);
    assert_eq!(s.view(s.front).state, IllustrationState::OutOfDate);
    assert!(matches!(
        svc(&s).illustration_approve(front),
        Err(Error::IllustrationActionRefused)
    ));
    // needs_check (the backstop)
    let s = ill();
    s.h.ill
        .cutout
        .set(FakeCutout::new(silhouette("table_main")));
    s.style(drawing("dchairA_main"));
    s.shoot(1, "dchairA_main");
    s.draw();
    let row = s.view(s.front);
    assert_eq!(row.state, IllustrationState::NeedsCheck);
    svc(&s).illustration_approve(row.id).unwrap();
    assert!(s.view(s.front).approved);
    // needs_points
    let s = side_delivered(false);
    let row = s.view(s.side);
    assert_eq!(row.state, IllustrationState::NeedsPoints);
    assert!(matches!(
        svc(&s).illustration_approve(row.id),
        Err(Error::IllustrationActionRefused)
    ));
}

#[test]
fn id2_c23b_remove_then_draw_places_again() {
    let (s, _) = front_delivered();
    let row = s.view(s.front);
    let old = row.webp_sha.clone().unwrap();
    svc(&s).illustration_remove(row.id).unwrap();
    let removed = s.view(s.front);
    assert_eq!(removed.state, IllustrationState::Removed);
    assert_eq!(removed.webp_sha, None);
    assert!(!s.webp_path(&old).is_file(), "the WebP is dropped");
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(5_000);
    assert_eq!(s.runs().len(), 1, "a removed view is not drawn by itself");
    svc(&s).illustration_draw(s.h.session_id, s.front).unwrap();
    let runs = s.runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(job_of(&runs[1]).unwrap().kind, RunKind::Place);
    s.h.tick(0);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}

#[test]
fn id2_c23c_redraw_then_cancel_keeps_points_and_webp() {
    let s = side_delivered(true);
    let row = s.view(s.side);
    let seat = line_id(SEAT, s.side)(&s);
    svc(&s)
        .illustration_points_set(row.id, seat, (0.7, 0.41), (0.7, 0.92))
        .unwrap();
    let before = s.view(s.side);
    svc(&s).illustration_redraw(row.id).unwrap();
    let runs = s.runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[1].state, RunState::Queued);
    assert_eq!(job_of(&runs[1]).unwrap().kind, RunKind::Draw);
    svc(&s).illustration_cancel(row.id).unwrap();
    assert_eq!(s.runs()[1].state, RunState::Cancelled);
    s.h.tick(5_000);
    let after = s.view(s.side);
    assert_eq!(after.webp_sha, before.webp_sha, "the previous WebP stays");
    assert!(s.webp_path(after.webp_sha.as_deref().unwrap()).is_file());
    assert_eq!(after.human_points, before.human_points);
    assert!(matches!(
        svc(&s).illustration_cancel(row.id),
        Err(Error::IllustrationActionRefused)
    ));
}

// ---- C24: points -----------------------------------------------------------------------------

fn seat_line(s: &Ill) -> Json {
    let seat = line_id(SEAT, s.side)(s);
    geometry(s, s.side)[seat.to_string()].clone()
}

#[test]
fn id2_c24a_points_set_places_the_line() {
    let s = side_delivered(false);
    let row = s.view(s.side);
    assert_eq!(row.state, IllustrationState::NeedsPoints);
    let calls = all_calls(&s);
    let seat = line_id(SEAT, s.side)(&s);
    let log = logged(|| {
        svc(&s)
            .illustration_points_set(row.id, seat, (0.7, 0.41), (0.7, 0.92))
            .unwrap()
    });
    let after = s.view(s.side);
    assert_eq!(seat_line(&s)["origin"], "human");
    assert_eq!(after.state, IllustrationState::ToCheck);
    assert_ne!(after.webp_sha, row.webp_sha);
    assert_eq!(all_calls(&s), calls);
    assert!(
        log.contains(&format!(
            "illustrator.redrawn illustration={} reason=points calls=0",
            row.id
        )),
        "{log}"
    );
}

#[test]
fn id2_c24b_human_points_survive_values_redraw_and_correction() {
    let s = side_delivered(false);
    let id = s.view(s.side).id;
    let seat = line_id(SEAT, s.side)(&s);
    svc(&s)
        .illustration_points_set(id, seat, (0.7, 0.41), (0.7, 0.92))
        .unwrap();
    let ends = seat_line(&s);
    let same = |s: &Ill| {
        let now = seat_line(s);
        assert_eq!(now["origin"], "human");
        assert_eq!((&now["a"], &now["b"]), (&ends["a"], &ends["b"]));
    };
    put(&s, SEAT, "46", "CENTIMETERS");
    value_event(&s);
    assert_eq!(snapshot(&s, s.side)[SEAT]["value"], "46");
    same(&s);
    svc(&s).illustration_redraw(id).unwrap();
    s.h.tick(0);
    assert_eq!(s.runs()[1].state, RunState::Finished);
    same(&s);
    svc(&s)
        .illustration_send_back(id, "the backrest is too thin")
        .unwrap();
    s.h.tick(0);
    assert_eq!(s.runs()[2].state, RunState::Finished);
    same(&s);
}

#[test]
fn id2_c24c_points_reset_back_to_the_model() {
    let s = side_delivered(true);
    let id = s.view(s.side).id;
    let model = seat_line(&s);
    assert_eq!(model["origin"], "model");
    let seat = line_id(SEAT, s.side)(&s);
    svc(&s)
        .illustration_points_set(id, seat, (0.5, 0.3), (0.5, 0.9))
        .unwrap();
    assert_eq!(seat_line(&s)["origin"], "human");
    svc(&s).illustration_points_reset(id, seat).unwrap();
    let reset = seat_line(&s);
    assert_eq!(reset["origin"], "model");
    assert_eq!((&reset["a"], &reset["b"]), (&model["a"], &model["b"]));
}

// ---- C25: use other attempt ------------------------------------------------------------------

/// Another attempt that looks different: a small patch of the left front leg erased too.
fn erased(bytes: &[u8]) -> Vec<u8> {
    let mut rgb = image::load_from_memory(bytes).unwrap().to_rgb8();
    let (w, h) = (f64::from(rgb.width()), f64::from(rgb.height()));
    for y in (h * 0.62) as u32..(h * 0.70) as u32 {
        for x in (w * 0.20) as u32..(w * 0.24) as u32 {
            rgb.put_pixel(x, y, image::Rgb([255, 255, 255]));
        }
    }
    png(&rgb)
}

#[test]
fn id2_c25a_use_other_attempt_swaps_and_places() {
    let s = ill();
    let first = tampered();
    let second = erased(&first);
    s.cut("sideboard_front");
    s.style_for("style:1", first.clone());
    s.style_for("style:2", second.clone());
    s.check("check:1", "sideboard_front_TAMPERED");
    s.check("check:2", "sideboard_front_TAMPERED");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    let row = s.view(s.front);
    assert_eq!(row.state, IllustrationState::NeedsCheck);
    let calls = all_calls(&s);
    svc(&s).illustration_use_other(row.id).unwrap();
    let d = s.drawing_of(photo);
    assert_eq!(d.drawing_sha, sha(&first));
    assert_eq!(d.other_sha.as_deref(), Some(sha(&second).as_str()));
    let runs = s.runs();
    assert_eq!(job_of(&runs[1]).unwrap().kind, RunKind::Place);
    s.h.tick(0);
    assert_eq!(all_calls(&s), calls, "no spots call for Front");
    let after = s.view(s.front);
    assert_eq!(after.state, IllustrationState::NeedsCheck);
    assert_eq!(after.drawing_id, Some(d.id));
    assert_ne!(after.webp_sha, row.webp_sha, "the WebP shows attempt 1");
    assert_eq!(s.drawing_count(), 1);
}

#[test]
fn id2_c25b_no_other_attempt_refused() {
    let (s, _) = front_delivered();
    let id = s.view(s.front).id;
    assert!(matches!(
        svc(&s).illustration_use_other(id),
        Err(Error::IllustrationActionRefused)
    ));
}

// ---- C26: send back --------------------------------------------------------------------------

#[test]
fn id2_c26a_send_back_queues_a_correction() {
    let (s, _) = front_delivered();
    let row = s.view(s.front);
    svc(&s)
        .illustration_send_back(row.id, "the left armrest is missing")
        .unwrap();
    let runs = s.runs();
    let job = job_of(&runs[1]).unwrap();
    assert_eq!(job.kind, RunKind::Correct);
    assert_eq!(job.note.as_deref(), Some("the left armrest is missing"));
    s.h.tick(0);
    let requests = s.h.ill.image.requests();
    assert_eq!(
        requests[1].input["prompt"],
        style_prompt(STYLE_INSTRUCTION, Some("the left armrest is missing"))
    );
    let run = s.runs()[1].clone();
    let calls = s.h.calls(run.id);
    assert!(calls[0].request.contains("the left armrest is missing"));
    assert_eq!(
        s.view(s.front).values_snapshot,
        row.values_snapshot,
        "numbers unchanged"
    );
}

#[test]
fn id2_c26b_correction_limit_per_local_day() {
    let (s, _) = front_delivered();
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"quiet_seconds": 1, "prices": prices(), "max_corrections": 2}));
    let id = s.view(s.front).id;
    for note in ["one", "two"] {
        svc(&s).illustration_send_back(id, note).unwrap();
        s.h.tick(0);
    }
    assert!(matches!(
        svc(&s).illustration_send_back(id, "three"),
        Err(Error::CorrectionLimit)
    ));
    assert_eq!(s.runs().len(), 3, "two corrections");
    s.h.advance(86_400_000);
    svc(&s).illustration_send_back(id, "next day").unwrap();
    assert_eq!(s.runs().len(), 4);
}

#[test]
fn id2_c26c_blank_note_refused() {
    let (s, _) = front_delivered();
    let id = s.view(s.front).id;
    assert!(matches!(
        svc(&s).illustration_send_back(id, "   "),
        Err(Error::InvalidValue(_))
    ));
    assert_eq!(s.runs().len(), 1);
}

// ---- C27: keep as guide, render --------------------------------------------------------------

fn reference(s: &Ill) -> Option<(String, String, i64)> {
    let view = s.front;
    s.h.query(|c| {
        use rusqlite::OptionalExtension;
        c.query_row(
            "SELECT drawing_sha, geometry, kept_at FROM dimension_guide_references WHERE view_id=?1",
            [view],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .unwrap()
    })
}

fn guide_file(s: &Ill, sha: &str) -> std::path::PathBuf {
    s.h.app
        .app
        .paths
        .root
        .join("dimension_guide")
        .join(&sha[..2])
        .join(format!("{sha}.webp"))
}

#[test]
fn id2_c27a_keep_as_guide() {
    let (s, _) = front_delivered();
    let row = s.view(s.front);
    let kept = svc(&s).illustration_keep_as_guide(row.id, false).unwrap();
    let (sha, geometry, kept_at) = reference(&s).unwrap();
    assert_eq!(kept, KeepResult::Kept { kept_at });
    assert!(guide_file(&s, &sha).is_file());
    assert_eq!(geometry, row.geometry);
    assert!(!geometry.contains("cm"), "no label in the geometry");
    let guide = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    assert!(
        guide
            .references
            .iter()
            .any(|r| r.view_id == s.front && r.drawing_sha == sha)
    );
}

#[test]
fn id2_c27b_keep_again_asks_then_replaces() {
    let (s, _) = front_delivered();
    let id = s.view(s.front).id;
    svc(&s).illustration_keep_as_guide(id, false).unwrap();
    let first = reference(&s).unwrap();
    s.style(tampered());
    svc(&s).illustration_redraw(id).unwrap();
    s.h.tick(1_000);
    assert_eq!(s.runs()[1].state, RunState::Finished);
    assert_eq!(
        svc(&s).illustration_keep_as_guide(id, false).unwrap(),
        KeepResult::NeedsConfirm { kept_at: first.2 }
    );
    assert_eq!(reference(&s).unwrap(), first, "nothing changed");
    let kept = svc(&s).illustration_keep_as_guide(id, true).unwrap();
    let second = reference(&s).unwrap();
    assert_eq!(kept, KeepResult::Kept { kept_at: second.2 });
    assert_ne!(second.0, first.0, "a new drawing");
    assert!(second.2 > first.2, "a new kept_at");
}

#[test]
fn id2_c27c_render_highlight_without_numbers() {
    let (s, _) = front_delivered();
    let id = s.view(s.front).id;
    let width = line_id(W, s.front)(&s);
    let plain = svc(&s).illustration_render(id, Some(width), false).unwrap();
    let numbered = svc(&s).illustration_render(id, Some(width), true).unwrap();
    let near = |p: &image::Rgba<u8>, c: [u8; 3]| {
        p[3] > 0 && (0..3).all(|i| (i32::from(p[i]) - i32::from(c[i])).abs() <= 24)
    };
    let highlighted = |path: &std::path::Path| {
        image::open(path)
            .unwrap()
            .to_rgba8()
            .pixels()
            .filter(|p| near(p, [0xB2, 0x6B, 0x39]))
            .count()
    };
    let highlight = highlighted(&plain);
    assert!(
        highlight > 100,
        "the width line in the highlight colour ({highlight})"
    );
    // What must not appear: without a highlighted line no pixel has the highlight colour.
    let none = svc(&s).illustration_render(id, None, false).unwrap();
    assert_eq!(
        highlighted(&none),
        0,
        "no highlight colour when nothing is highlighted"
    );
    let ink = |path: &std::path::Path| {
        image::open(path)
            .unwrap()
            .to_rgba8()
            .pixels()
            .filter(|p| p[3] > 0 && p[0] < 80 && p[1] < 80 && p[2] < 80)
            .count()
    };
    assert!(
        ink(&numbered) > ink(&plain),
        "the numbered render has text, the plain one none"
    );
}
