use image::GenericImageView;
use std::sync::{Arc, Mutex};
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for Lines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged(f: impl FnOnce()) -> String {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let sub = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(sub, f);
    let bytes = lines.0.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}
use crate::id2_runs::{Ill, TYPE, W, drawing, ill, png, prices};
use psm_core::{
    domain::{
        attribute::{Provenance, Value},
        illustration::IllustrationState,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{domain::RunState, illustrator::place};
use rusqlite::params;
use serde_json::json;

fn wide() -> Vec<u8> {
    let rgb = image::load_from_memory(&drawing("sideboard_front"))
        .unwrap()
        .to_rgb8();
    png(&image::imageops::crop_imm(&rgb, 0, 209, 1254, 836).to_image())
}
fn styled_wide(s: &Ill, n: i64) -> i64 {
    s.cut("sideboard_front");
    s.style(wide());
    s.check("check:1", "sideboard_front");
    s.shoot(n, "sideboard_front")
}
fn shape(s: &Ill, name: &str) {
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"quiet_seconds":1,"prices":prices(),"export":{"shape":name}}));
}
fn delivered(name: &str, published: bool) -> Ill {
    let s = ill();
    shape(&s, name);
    styled_wide(&s, 1);
    if published {
        publish(&s);
        s.h.service
            .illustration_draw(s.h.session_id, s.front)
            .unwrap();
    }
    s.draw();
    s
}
fn publish(s: &Ill) {
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2,published_seq=change_seq WHERE id=?1",
            params![s.h.session_id, s.h.now()],
        )
        .unwrap()
    });
}
fn stored(s: &Ill) -> String {
    s.h.query(|c| {
        place::stored_export_shape(c, s.h.session_id, s.front)
            .unwrap()
            .unwrap()
            .as_str()
            .to_string()
    })
}
fn size(s: &Ill) -> (u32, u32) {
    let row = s.view(s.front);
    image::load_from_memory(&std::fs::read(s.webp_path(row.webp_sha.as_deref().unwrap())).unwrap())
        .unwrap()
        .dimensions()
}
/// DS7 re-derivation (08D §32, MC-DI13): every delivered drawing is the sheet, whatever shape the
/// setting names (the setting itself goes with DS8).
const SHEET: (u32, u32) = (1600, 1600);
fn width_set(s: &Ill, cm: &str) {
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: W.into(),
        value: json!({"value":cm,"unit":"CENTIMETERS"}).to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
}
fn calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}
fn changes(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row(
            "SELECT COUNT(*) FROM session_changes WHERE session_id=?1",
            [s.h.session_id],
            |r| r.get(0),
        )
        .unwrap()
    })
}
#[test]
fn cr35_c4a_published_draw_uses_live_shape() {
    let s = delivered("4:5", true);
    assert!(s.runs().iter().all(|r| r.state == RunState::Finished));
    assert_eq!(size(&s), SHEET);
    assert_eq!(stored(&s), "4:5");
}
#[test]
fn cr35_c4d_as_drawn_reaches_app() {
    let s = delivered("as_drawn", false);
    assert_eq!(size(&s), SHEET);
    assert_eq!(stored(&s), "as_drawn");
}
#[test]
fn cr35_c4b_value_redraw_uses_live_shape() {
    let s = delivered("1:1", true);
    publish(&s);
    let before = calls(&s);
    let runs_before = s.runs().len();
    let old_changes = changes(&s);
    shape(&s, "3:2");
    width_set(&s, "50");
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(size(&s), SHEET);
    assert_eq!(stored(&s), "3:2");
    assert_eq!(calls(&s), before);
    assert_eq!(s.runs().len(), runs_before);
    assert_eq!(changes(&s), old_changes + 1);
    let published_seq =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .published_seq;
    let past: Vec<String> = s.h.query(|c| {
        c.prepare("SELECT kind FROM session_changes WHERE session_id=?1 AND seq>?2 ORDER BY seq")
            .unwrap()
            .query_map(params![s.h.session_id, published_seq], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    });
    assert_eq!(past, ["drawing_redrawn"]);
}
#[test]
fn cr35_c4c_points_use_live_shape() {
    let s = delivered("1:1", true);
    shape(&s, "3:4");
    let guide = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    let width = guide
        .lines
        .iter()
        .find(|l| {
            l.view_id == s.front
                && guide
                    .dimensions
                    .iter()
                    .any(|d| d.id == l.dimension_id && d.attribute_key == W)
        })
        .unwrap()
        .id;
    s.h.service
        .illustration_points_set(s.view(s.front).id, width, None, (0.2, 0.9), (0.8, 0.9))
        .unwrap();
    assert_eq!(size(&s), SHEET);
    assert_eq!(stored(&s), "3:4");
}
#[test]
fn cr35_c5a_reference_render_as_drawn() {
    let s = delivered("1:1", false);
    let row = s.view(s.front);
    s.h.service
        .illustration_keep_as_guide(row.id, true)
        .unwrap();
    let path = s.h.service.reference_render(s.front, None).unwrap();
    let img = image::open(path).unwrap();
    assert_eq!(size(&s), (1600, 1600));
    assert_eq!(img.width(), 1600);
    assert!(img.height() < 1600);
}
#[test]
fn cr35_c5b_highlight_render_as_drawn() {
    let s = delivered("1:1", false);
    let path =
        s.h.service
            .illustration_render(s.view(s.front).id, None, true)
            .unwrap();
    let img = image::open(path).unwrap();
    assert_eq!(img.width(), 1600);
    assert!(img.height() < 1600);
}
#[test]
fn cr35_c7a_unpublished_change_recomposes_nothing() {
    // DS7 re-derivation (MC-DI11): a drawing changes when its sheet key does; the shape is not in
    // it. The old outcome was one recomposition at the new shape.
    let s = delivered("1:1", false);
    let row = s.view(s.front);
    s.h.service.illustration_approve(row.id).unwrap();
    let before = calls(&s);
    let runs_before = s.runs().len();
    let before_changes = changes(&s);
    let before_seq =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .change_seq;
    shape(&s, "4:5");
    let log = logged(|| s.h.tick(1_100));
    assert_eq!(
        log.matches("illustrator.shape_changed shape=4:5").count(),
        1
    );
    assert!(!log.contains("illustrator.redrawn"), "{log}");
    assert_eq!(size(&s), SHEET);
    assert_eq!(s.view(s.front).webp_sha, row.webp_sha);
    assert!(s.view(s.front).approved);
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_eq!(calls(&s), before);
    assert_eq!(s.runs().len(), runs_before);
    assert_eq!(changes(&s), before_changes);
    assert_eq!(
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .change_seq,
        before_seq
    );
}
#[test]
fn cr35_c7b_no_recompose_across_restart() {
    // DS7 re-derivation (MC-DI11): never, where it was once.
    let mut s = delivered("1:1", false);
    let sha = s.view(s.front).webp_sha;
    shape(&s, "4:5");
    s.h.tick(1_100);
    let log = logged(|| {
        s.h.tick(1_100);
        s.h.tick(1_100);
        s.h.relaunch();
        s.h.tick(1_100);
    });
    assert_eq!(s.view(s.front).webp_sha, sha);
    assert!(!log.contains("illustrator.redrawn"));
    assert!(!log.contains("illustrator.shape_changed"));
}
#[test]
fn cr35_c7c_published_unchanged() {
    let s = delivered("1:1", true);
    publish(&s);
    let row = s.view(s.front);
    let old = changes(&s);
    shape(&s, "4:5");
    s.h.tick(1_100);
    s.h.tick(1_100);
    assert_eq!(s.view(s.front).webp_sha, row.webp_sha);
    assert_eq!(changes(&s), old);
    assert!(
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .changes
            .is_none()
    );
}
#[test]
fn cr35_c8a_missing_slot_changes_nothing() {
    // DS7 re-derivation (MC-DI11): no shape in the settings is no change of a sheet.
    let mut s = delivered("as_drawn", false);
    let sha = s.view(s.front).webp_sha;
    let calls_before = calls(&s);
    let runs_before = s.runs().len();
    *s.h.ill.settings.lock().unwrap() = Some(json!({"quiet_seconds":1,"prices":prices()}));
    s.h.relaunch();
    s.h.tick(1_100);
    assert_eq!(size(&s), SHEET);
    assert_eq!(s.view(s.front).webp_sha, sha);
    assert_eq!(calls(&s), calls_before);
    assert_eq!(s.runs().len(), runs_before);
}
#[test]
fn cr35_c9a_publish_under_way_waits() {
    let s = delivered("1:1", false);
    let old = s.view(s.front).webp_sha;
    s.h.query(|c|{c.execute("INSERT OR IGNORE INTO publish_runs(id,integration,created_at,confirmed_at) VALUES (1,'shopify',1,1)",[]).unwrap();c.execute("INSERT INTO publish_items(run_id,session_id,create_item,step) VALUES (1,?1,0,'upload')",[s.h.session_id]).unwrap();});
    // DS7 re-derivation (MC-DI11): a value is what waits; the shape changes no sheet.
    width_set(&s, "50");
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(s.view(s.front).webp_sha, old);
    s.h.query(|c| {
        c.execute(
            "UPDATE publish_items SET step='failed' WHERE session_id=?1",
            [s.h.session_id],
        )
        .unwrap()
    });
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_ne!(s.view(s.front).webp_sha, old);
    assert_eq!(size(&s), SHEET);
}

#[test]
fn cr35_c8b_out_of_date_not_reshaped() {
    let s = delivered("1:1", false);
    let old = s.view(s.front).webp_sha;
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"auto":false,"quiet_seconds":1,"prices":prices()}));
    let replacement = s.shoot(1, "sideboard_front");
    assert_ne!(s.view(s.front).source_photo_id, Some(replacement));
    s.h.tick(100);
    assert_eq!(s.view(s.front).state, IllustrationState::OutOfDate);
    shape(&s, "4:5");
    s.h.tick(1_100);
    assert_eq!(s.view(s.front).state, IllustrationState::OutOfDate);
    assert_eq!(s.view(s.front).webp_sha, old);
}
#[test]
fn cr35_c9b_unreadable_drawing_skipped_other_recomposed() {
    let s = ill();
    shape(&s, "1:1");
    styled_wide(&s, 1);
    s.draw();
    {
        // UCc re-derivation (CS.3): another drawing by a pixel inside the piece (a white corner
        // pixel is cropped away, which would give the side the front's very PNG).
        s.cut("sideboard_front");
        s.style(crate::id2_runs::tweaked(&wide()));
        s.check("check:1", "sideboard_front");
        s.shoot(2, "sideboard_front");
    }
    s.draw();
    let front = s.view(s.front);
    let side = s.view(s.side);
    assert!(side.webp_sha.is_some());
    let png = s
        .webp_path(&s.drawing_of(front.source_photo_id.unwrap()).drawing_sha)
        .with_extension("png");
    std::fs::remove_file(png).unwrap();
    // DS7 re-derivation (MC-DI11): the width, which sizes both views, asks for both sheets.
    width_set(&s, "50");
    s.h.service.illustrator_noted(s.h.session_id);
    let log = logged(|| s.h.tick(1_100));
    assert_eq!(s.view(s.front).webp_sha, front.webp_sha);
    let old_side = side;
    let side = s.view(s.side);
    assert_ne!(side.webp_sha, old_side.webp_sha);
    let img = image::load_from_memory(
        &std::fs::read(s.webp_path(side.webp_sha.as_deref().unwrap())).unwrap(),
    )
    .unwrap();
    assert_eq!(img.dimensions(), SHEET);
    assert_eq!(
        log.matches(&format!(
            "illustrator.reshape_skipped illustration={}",
            front.id
        ))
        .count(),
        1
    );
}
