//! UCe·U1 through the wired App (book `08D` §28.5; master plan uc illustrator §4.4, §4.5, §6 FR):
//! the frame commands' engine calls (C2), the measuring page's read (C4(e)), a published session's
//! framed drawing published again (C6), the `framing` column (C7). C2(c) (`research_unavailable`)
//! is the desktop crate's command test (`id2_c29c_…`, the frame commands added to its list).

use image::GenericImageView;
use psm_core::{events::AppEvent, services::dimension_guide::DimensionGuideService};
use psm_research::illustrate::frame::{DrawingFrame, framed_size, map_point};
use psm_testkit::TestApp;
use serde_json::{Value as Json, json};

use super::id2_commands::{Ill, ill};
use super::id4_publish::setup;

#[derive(Clone, Default)]
struct LogBytes(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn logged(f: impl FnOnce()) -> String {
    let output = LogBytes::default();
    let buffer = output.0.clone();
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
}

/// A framing as the window sends it (`CompositionValues`).
fn framing(kind: &str, turns: u8, rect: (f64, f64, f64, f64)) -> Json {
    json!({"kind": kind, "shape": "free", "orientation": "named", "quarter_turns": turns,
           "flip": "none", "straighten": 0.0,
           "rect": {"x": rect.0, "y": rect.1, "w": rect.2, "h": rect.3}})
}

/// L4: the export shape `as_drawn`, so a WebP keeps the drawing's orientation.
fn as_drawn(a: &TestApp) {
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    let mut slot = settings.illustrator.clone().unwrap_or_else(|| json!({}));
    slot["export"] = json!({"shape": "as_drawn"});
    settings.illustrator = Some(slot);
    psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
}

fn db(a: &TestApp) -> rusqlite::Connection {
    rusqlite::Connection::open(a.app.paths.db()).unwrap()
}

fn row_of(a: &TestApp, session: i64, view: i64) -> (Option<String>, String, String, bool) {
    db(a)
        .query_row(
            "SELECT framing, webp_sha, state, approved FROM illustrations \
             WHERE session_id=?1 AND view_id=?2",
            [session, view],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, i64>(3)? == 1)),
        )
        .unwrap()
}

/// The delivered sheet: DS7 re-derivation (MC-DI13), always a 1600 × 1600 PNG, so the framing's
/// turn is read from the framed drawing (`shown_size`), not from the file's shape.
fn webp_size(a: &TestApp, sha: &str) -> (u32, u32) {
    let path = a
        .app
        .paths
        .root
        .join("illustrations")
        .join(&sha[..2])
        .join(format!("{sha}.png"));
    image::load_from_memory(&std::fs::read(path).unwrap())
        .unwrap()
        .dimensions()
}

/// The size of the drawing with its framing applied.
fn shown_size(api: &dyn psm_research::illustrator::api::IllustratorApi, id: i64) -> (u32, u32) {
    let shown = api.points_get(id).unwrap();
    (shown.width, shown.height)
}

fn calls(a: &TestApp) -> i64 {
    db(a)
        .query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
        .unwrap()
}

fn changed_events(a: &TestApp, session: i64) -> usize {
    a.events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|e| matches!(e, AppEvent::IllustrationsChanged { session_id } if *session_id == session))
        .count()
}

/// The Front of `id2_commands::ill` drawn (as drawn) and approved: its illustration id.
fn front_approved(s: &Ill) -> i64 {
    as_drawn(&s.a);
    s.front_delivered();
    let id = s.api().list(s.session).unwrap().cards[0]
        .illustration_id
        .unwrap();
    s.api().approve(id).unwrap();
    id
}

// ---- C2: the frame commands ------------------------------------------------------------------

#[test]
fn uce_c2a_frame_set_recomposes_once_without_a_call() {
    let s = ill();
    let id = front_approved(&s);
    let (_, before_sha, state, approved) = row_of(&s.a, s.session, s.front);
    assert_eq!((state.as_str(), approved), ("to_check", true));
    assert_eq!(webp_size(&s.a, &before_sha), (1600, 1600));
    let before = shown_size(s.api().as_ref(), id);
    assert!(
        before.0 > before.1,
        "the precondition: landscape {before:?}"
    );
    let value = framing("normal", 1, (0.0, 0.1, 1.0, 0.8));
    let (gateway, events) = (calls(&s.a), changed_events(&s.a, s.session));
    let log = logged(|| s.api().frame_set(id, &value.to_string()).unwrap());
    let (stored, sha, state, approved) = row_of(&s.a, s.session, s.front);
    let stored: Json = serde_json::from_str(&stored.expect("the framing stored")).unwrap();
    assert_eq!(stored, value, "stored as given (parsed)");
    assert_ne!(sha, before_sha, "a new WebP");
    assert_eq!(webp_size(&s.a, &sha), (1600, 1600));
    let after = shown_size(s.api().as_ref(), id);
    assert!(
        after.1 > after.0,
        "portrait after a quarter turn: {after:?}"
    );
    assert_eq!((state.as_str(), approved), ("to_check", true));
    assert_eq!(calls(&s.a), gateway, "no gateway call");
    assert_eq!(changed_events(&s.a, s.session), events + 1);
    let framed: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("illustrator.framed"))
        .collect();
    assert_eq!(framed.len(), 1, "{log}");
    assert!(
        framed[0].contains(&format!("illustrator.framed illustration={id} calls=0")),
        "{log}"
    );
}

#[test]
fn uce_c2b_invalid_framings_and_unknown_ids_are_refused() {
    let s = ill();
    let id = front_approved(&s);
    let before = row_of(&s.a, s.session, s.front);
    for value in [
        framing("normal", 0, (0.0, 0.0, 0.01, 1.0)),
        framing("split", 0, (0.0, 0.25, 1.0, 0.5)),
    ] {
        let error = s.api().frame_set(id, &value.to_string()).unwrap_err();
        assert_eq!(error.code(), "invalid_value", "{value}: {error}");
        assert_eq!(row_of(&s.a, s.session, s.front), before, "nothing stored");
    }
    let unknown = 999_999;
    let error = s
        .api()
        .frame_set(
            unknown,
            &framing("normal", 0, (0.0, 0.0, 1.0, 1.0)).to_string(),
        )
        .unwrap_err();
    assert_eq!(error.code(), "not_found", "{error}");
    assert_eq!(
        s.api().approve(unknown).unwrap_err().code(),
        "not_found",
        "as the other illustration commands"
    );
}

// ---- C4(e): the measuring page reads the framed drawing --------------------------------------

#[test]
fn uce_c4e_measuring_drawings_are_framed() {
    let s = ill();
    let id = front_approved(&s);
    let rect = (0.1, 0.0, 0.8, 1.0);
    s.api()
        .frame_set(id, &framing("normal", 1, rect).to_string())
        .unwrap();
    let f = DrawingFrame {
        quarter_turns: 1,
        flip_horizontal: false,
        straighten: 0.0,
        rect,
    };
    let sha: String = db(&s.a)
        .query_row(
            "SELECT d.drawing_sha FROM illustrations i JOIN illustration_drawings d \
             ON d.id=i.drawing_id WHERE i.id=?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    let png = psm_research::illustrator::files::IllustrationFiles::new(&s.a.app.paths.root)
        .png_path(&sha);
    let size = image::image_dimensions(png).unwrap();
    let read = s.a.app.handles().measuring_drawings(s.session).unwrap();
    let front = read.views.iter().find(|v| v.view_id == s.front).unwrap();
    let file = front.drawing.as_ref().expect("the item's own drawing");
    assert_eq!((file.width, file.height), framed_size(&f, size));
    assert_eq!(
        image::image_dimensions(&file.path).unwrap(),
        (file.width, file.height)
    );
    let geometry: Json = serde_json::from_str(
        &db(&s.a)
            .query_row(
                "SELECT geometry FROM illustrations WHERE id=?1",
                [id],
                |r| r.get::<_, String>(0),
            )
            .unwrap(),
    )
    .unwrap();
    let guide = DimensionGuideService::new(s.a.store())
        .get("Dining chairs")
        .unwrap();
    let mut checked = 0;
    for line in front.lines.iter().filter(|l| l.a.is_some()) {
        let stored = &geometry[line.line_id.to_string()]["a"];
        let p = (stored[0].as_f64().unwrap(), stored[1].as_f64().unwrap());
        let want = map_point(&f, size, (p.0 / f64::from(size.0), p.1 / f64::from(size.1))).unwrap();
        let got = line.a.as_ref().unwrap();
        assert!(
            (got.x - want.0).abs() <= 1e-6 && (got.y - want.1).abs() <= 1e-6,
            "{:?} vs {want:?}",
            (got.x, got.y)
        );
        checked += 1;
    }
    assert_eq!(
        checked,
        guide.lines.iter().filter(|l| l.view_id == s.front).count(),
        "every Front line is placed and checked"
    );
}

// ---- C6: a published session's drawing framed ------------------------------------------------

#[test]
fn uce_c6_published_framing_is_a_redraw_and_publishes_the_framed_webp() {
    let p = setup(&["Front"], false);
    as_drawn(&p.a);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    let first = p.publish();
    assert_eq!(
        first.step,
        psm_core::domain::session::PublishStep::Done,
        "{:?}",
        first.error
    );
    let unframed = p.webp_sha(0);
    p.api()
        .frame_set(
            p.id(0),
            &framing("normal", 1, (0.0, 0.0, 1.0, 1.0)).to_string(),
        )
        .unwrap();
    let changes =
        p.a.store()
            .session(p.session)
            .unwrap()
            .changes
            .expect("changed after publishing");
    assert!(changes.drawings_redrawn, "{changes:?}");
    assert_eq!(changes.new_drawings, 0, "{changes:?}");
    let framed = p.webp_sha(0);
    assert_ne!(framed, unframed, "a new sheet");
    assert_eq!(webp_size(&p.a, &framed), (1600, 1600));
    let (w, h) = shown_size(p.api().as_ref(), p.id(0));
    assert!(h > w, "the framed drawing: {w}×{h}");
    let again = p.publish();
    assert_eq!(
        again.step,
        psm_core::domain::session::PublishStep::Done,
        "{:?}",
        again.error
    );
    assert_eq!(
        p.webp_staged().last().map(String::as_str),
        Some(format!("VF-2310-dim-01-{}.png", &framed[..12]).as_str()),
        "the publish file is the framed sheet"
    );
}

// ---- C7: the `framing` column ----------------------------------------------------------------

#[test]
fn uce_c7_framing_column_in_fresh_and_older_databases() {
    let has_framing = |conn: &rusqlite::Connection| {
        conn.prepare("SELECT name FROM pragma_table_info('illustrations')")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .any(|c| c.unwrap() == "framing")
    };
    let fresh = TestApp::new().unwrap();
    assert!(has_framing(&db(&fresh)));

    let older = TestApp::new().unwrap();
    {
        let conn = db(&older);
        conn.execute_batch(
            "ALTER TABLE illustrations DROP COLUMN framing;
             INSERT INTO illustrations(session_id,item_id,view_id,state,changed_at) \
             VALUES (1,1,1,'failed',0);",
        )
        .unwrap();
        assert!(
            !has_framing(&conn),
            "the precondition: a database from before UCe"
        );
    }
    drop(psm_infra::sqlite::store::SqliteStore::open(&older.app.paths).unwrap());
    let conn = db(&older);
    assert!(has_framing(&conn));
    let framing: Vec<Option<String>> = conn
        .prepare("SELECT framing FROM illustrations")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(framing, vec![None]);
}
