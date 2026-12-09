//! CR33·U1: published sessions are not drawn on their own (`master_plan_corrections.md` §5 PD1–PD3;
//! book `08D` §18 rules 1–2), through the research engine harness: the start-up scan, the quiet
//! timer and the skip line; a person's Draw and Send back; the drawing's own session-change kinds.

use std::sync::{Arc, Mutex};

use psm_core::{
    domain::{
        attribute::{Provenance, Value},
        illustration::IllustrationState,
        session::PublishedChanges,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::RunState,
    illustrator::{RunKind, trigger::job_of},
    store::{self as rstore, RunRow},
};
use rusqlite::params;
use serde_json::json;

use crate::id2_runs::{Ill, TYPE, W, ill, tampered};

// ---- helpers ---------------------------------------------------------------------------------

/// The session is published: the two columns a publish's completion writes.
fn publish(s: &Ill) {
    let (session, now) = (s.h.session_id, s.h.now());
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2, published_seq=change_seq WHERE id=?1",
            params![session, now],
        )
        .unwrap()
    });
}

/// Every `illustrate` run of the item, in any state.
fn item_runs(s: &Ill) -> Vec<RunRow> {
    let item = s.h.item_id;
    s.h.query(|c| rstore::illustrate_runs_of_item(c, item).unwrap())
}

fn changes(s: &Ill) -> Option<PublishedChanges> {
    s.h.app.store().session(s.h.session_id).unwrap().changes
}

fn put_width(s: &Ill, cm: &str) {
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: W.into(),
        value: json!({"value": cm, "unit": "CENTIMETERS"}).to_string(),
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

/// Width 45 → 50 cm (`put` + `session_changed`) and one runner turn after the quiet time.
fn width_to_50(s: &Ill) {
    put_width(s, "50");
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(1_100);
}

fn all_calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}

/// `(seq, kind)` of every `session_changes` row of the session, oldest first.
fn change_rows(s: &Ill) -> Vec<(i64, String)> {
    let session = s.h.session_id;
    s.h.query(|c| {
        let mut stmt = c
            .prepare("SELECT seq, kind FROM session_changes WHERE session_id=?1 ORDER BY seq, id")
            .unwrap();
        stmt.query_map([session], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    })
}

fn published_seq(s: &Ill) -> i64 {
    s.h.app
        .store()
        .session(s.h.session_id)
        .unwrap()
        .session
        .published_seq
}

fn change_seq(s: &Ill) -> i64 {
    s.h.app
        .store()
        .session(s.h.session_id)
        .unwrap()
        .session
        .change_seq
}

/// Runner turns until every `illustrate` run of the item has ended (bounded).
fn until_runs_end(s: &Ill) {
    for _ in 0..20 {
        if item_runs(s)
            .iter()
            .all(|r| !matches!(r.state, RunState::Queued | RunState::Running))
        {
            return;
        }
        s.h.tick(100);
    }
    panic!("the illustrate runs did not end: {:?}", item_runs(s));
}

/// Front's photo shot with its adjusted preview and the styled fakes set (as `styled`), never
/// drawn; when `published`, the session is published; then a relaunch with no tick before it.
fn shot_then_relaunched(published: bool) -> (Ill, i64) {
    let mut s = ill();
    let photo = s.styled(1, "sideboard_front");
    if published {
        publish(&s);
    }
    s.h.relaunch();
    (s, photo)
}

/// Front drawn from `sideboard_front` while unpublished, to check.
fn front_delivered() -> (Ill, i64) {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    (s, photo)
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

/// The log text written on this thread while `f` runs (as `id2_after`'s `logged`).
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

// ---- C1: the start-up scan -------------------------------------------------------------------

#[test]
fn cr33_c1a_startup_scan_skips_a_published_session() {
    let (s, _) = shot_then_relaunched(true);
    for _ in 0..3 {
        s.h.tick(1_100);
    }
    assert!(item_runs(&s).is_empty(), "no illustrate run");
    assert!(
        s.illustrations().iter().all(|i| i.view_id != s.front),
        "no illustration row for Front"
    );
}

#[test]
fn cr33_c1b_startup_scan_still_draws_an_unpublished_session() {
    let (s, photo) = shot_then_relaunched(false);
    for _ in 0..3 {
        s.h.tick(1_100);
    }
    let runs = item_runs(&s);
    assert_eq!(runs.len(), 1, "exactly one illustrate run: {runs:?}");
    let job = job_of(&runs[0]).unwrap();
    assert_eq!((job.kind, job.photo_id), (RunKind::Draw, photo));
}

// ---- C2: the quiet timer and the skip line ---------------------------------------------------

#[test]
fn cr33_c2a_quiet_timer_started_before_the_publish_never_fires() {
    let s = ill();
    s.styled(1, "sideboard_front");
    s.h.tick(500);
    assert!(item_runs(&s).is_empty(), "nothing queued at 0.5 s");
    publish(&s);
    s.h.tick(600);
    s.h.tick(5_000);
    assert!(item_runs(&s).is_empty(), "no illustrate run");
}

#[test]
fn cr33_c2c_skip_logged_once_per_session_per_app_run() {
    let (s, _) = shot_then_relaunched(true);
    let session = s.h.session_id;
    let log = logged(|| {
        s.h.tick(1_100);
        s.h.tick(1_100);
        s.h.service.illustrator_noted(session);
        s.h.tick(1_100);
        s.h.tick(1_100);
    });
    let line = format!("illustrator.skipped session={session} reason=published");
    assert_eq!(
        log.lines().filter(|l| l.contains(&line)).count(),
        1,
        "{log}"
    );
}

// ---- C3: a person's actions still run ---------------------------------------------------------

#[test]
fn cr33_c3a_draw_on_a_published_session_runs_and_names_the_drawing() {
    let (s, photo) = shot_then_relaunched(true);
    for _ in 0..3 {
        s.h.tick(1_100);
    }
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    until_runs_end(&s);
    let runs = item_runs(&s);
    assert_eq!(runs.len(), 1, "{runs:?}");
    let job = job_of(&runs[0]).unwrap();
    assert_eq!((job.kind, job.photo_id), (RunKind::Draw, photo));
    assert_eq!(runs[0].state, RunState::Finished);
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::ToCheck);
    assert!(front.webp_sha.is_some());
    assert_eq!(
        changes(&s),
        Some(PublishedChanges {
            new_photos: 0,
            editor_edits: 0,
            new_drawings: 1,
            drawings_redrawn: false,
            app_edits: false,
            unrecorded: false,
        })
    );
}

#[test]
fn cr33_c3b_send_back_still_runs_on_a_published_session() {
    let (s, _) = front_delivered();
    publish(&s);
    s.style(tampered());
    let before = s.view(s.front);
    s.h.service
        .illustration_send_back(before.id, "the left armrest is missing")
        .unwrap();
    until_runs_end(&s);
    let runs = item_runs(&s);
    assert_eq!(runs.len(), 2, "{runs:?}");
    let last = runs.iter().max_by_key(|r| r.id).unwrap();
    assert_eq!(job_of(last).unwrap().kind, RunKind::Correct);
    assert_eq!(last.state, RunState::Finished);
    assert_ne!(
        s.view(s.front).webp_sha,
        before.webp_sha,
        "Front's WebP changed"
    );
    let changes = changes(&s).expect("changed after publishing");
    assert_eq!(changes.new_drawings, 1, "{changes:?}");
    assert!(!changes.app_edits, "{changes:?}");
}

// ---- C4: the drawing's own kinds ---------------------------------------------------------------

#[test]
fn cr33_c4a_value_redraw_on_a_published_session_is_drawing_redrawn() {
    let (s, _) = front_delivered();
    publish(&s);
    let runs = item_runs(&s).len();
    let calls = all_calls(&s);
    let before = s.view(s.front).webp_sha;
    width_to_50(&s);
    assert_eq!(item_runs(&s).len(), runs, "no new illustrate run");
    assert_eq!(all_calls(&s), calls, "no new style or check call");
    assert_ne!(s.view(s.front).webp_sha, before, "Front's WebP changed");
    let seq = published_seq(&s);
    let past: Vec<String> = change_rows(&s)
        .into_iter()
        .filter(|(q, _)| *q > seq)
        .map(|(_, k)| k)
        .collect();
    assert_eq!(past, ["drawing_redrawn"]);
    assert_eq!(
        changes(&s),
        Some(PublishedChanges {
            new_photos: 0,
            editor_edits: 0,
            new_drawings: 0,
            drawings_redrawn: true,
            app_edits: false,
            unrecorded: false,
        })
    );
}

#[test]
fn cr33_c4b_place_points_on_a_published_drawing_is_a_redraw() {
    let (s, _) = front_delivered();
    publish(&s);
    let guide = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    let width = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == W)
        .unwrap()
        .id;
    let line = guide
        .lines
        .iter()
        .find(|l| l.view_id == s.front && l.dimension_id == width)
        .unwrap()
        .id;
    let front = s.view(s.front).id;
    s.h.service
        .illustration_points_set(front, line, None, (0.2, 0.9), (0.8, 0.9))
        .unwrap();
    let changes = changes(&s).expect("changed after publishing");
    assert!(changes.drawings_redrawn, "{changes:?}");
    assert_eq!(changes.new_drawings, 0, "{changes:?}");
    assert!(!changes.app_edits, "{changes:?}");
}

#[test]
fn cr33_c4c_an_older_app_row_keeps_saying_so() {
    let (s, _) = front_delivered();
    publish(&s);
    let (session, now) = (s.h.session_id, s.h.now());
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET change_seq=change_seq+1 WHERE id=?1",
            [session],
        )
        .unwrap();
        c.execute(
            "INSERT INTO session_changes(session_id,seq,kind,raw_path,at) \
             SELECT id,change_seq,'app',NULL,?2 FROM sessions WHERE id=?1",
            params![session, now],
        )
        .unwrap()
    });
    width_to_50(&s);
    let changes = changes(&s).expect("changed after publishing");
    assert!(changes.app_edits, "{changes:?}");
    assert!(changes.drawings_redrawn, "{changes:?}");
    assert!(
        change_rows(&s).iter().any(|(_, k)| k == "app"),
        "the app row is still there"
    );
}

#[test]
fn cr33_c4d_an_unpublished_session_records_nothing() {
    let s = ill();
    s.styled(1, "sideboard_front");
    // The photo's arrival and drop on its shot are recorded before any drawing (A10).
    let rows = change_rows(&s);
    let seq = change_seq(&s);
    s.draw();
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    width_to_50(&s);
    assert_eq!(
        change_rows(&s),
        rows,
        "no session_changes row from the drawing or its redraw"
    );
    assert!(
        !change_rows(&s)
            .iter()
            .any(|(_, k)| k == "drawing" || k == "drawing_redrawn")
    );
    assert_eq!(change_seq(&s), seq, "change_seq as before the delivery");
    assert_eq!(changes(&s), None);
}
