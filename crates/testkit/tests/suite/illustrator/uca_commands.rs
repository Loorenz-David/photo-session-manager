//! UCa·C5 (book 08D §27.4; master plan uc_illustrator §6 RT): a refused Draw, Redraw, Send back,
//! Tap the piece or Use other attempt answers `illustration_busy` with `drawing` or `waiting`.
//! The fixture is ID2's (`id2_commands::ill`, a Dining chairs item with Front and Side views).

use std::sync::{Arc, Mutex};

use psm_core::Error;

use crate::illustrator::id2_commands::{Ill, ill};

#[derive(Clone, Default)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs `f` with the log lines it writes on this thread collected.
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let output = LogBytes::default();
    let buffer = output.0.clone();
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let out = tracing::subscriber::with_default(subscriber, f);
    (
        out,
        String::from_utf8(buffer.lock().unwrap().clone()).unwrap(),
    )
}

fn db(s: &Ill) -> rusqlite::Connection {
    rusqlite::Connection::open(s.a.app.paths.db()).unwrap()
}

/// (open illustrate runs of the session, all illustrate runs of the session).
fn runs(s: &Ill) -> (i64, i64) {
    db(s)
        .query_row(
            "SELECT SUM(state IN ('queued','running')), COUNT(*) FROM research_runs \
             WHERE session_id=?1 AND trigger='illustrate'",
            [s.session],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

fn is_busy(error: &Error, state: &str) -> bool {
    matches!(error, Error::IllustrationBusy { state: s } if s == state)
}

/// The Front drawing delivered, then Redraw queued for its photo; returns the illustration id.
fn front_redrawing(s: &Ill) -> i64 {
    s.front_delivered();
    let id = s.api().list(s.session).unwrap().cards[0]
        .illustration_id
        .unwrap();
    s.api().redraw(id).unwrap();
    id
}

/// The queued run starts (inserted running, as `id2_after` does for its running runs).
fn start_latest(s: &Ill) {
    db(s)
        .execute(
            "UPDATE research_runs SET state='running' WHERE id=(SELECT MAX(id) FROM research_runs \
             WHERE session_id=?1 AND trigger='illustrate')",
            [s.session],
        )
        .unwrap();
}

#[test]
fn uca_c5a_queued_draw_refuses_a_second_draw() {
    let s = ill();
    s.shoot(1, "sideboard_front");
    s.api().draw(s.session, s.front).unwrap();
    let (refused, log) = logged(|| s.api().draw(s.session, s.front));
    let error = refused.unwrap_err();
    assert!(is_busy(&error, "waiting"), "{error:?}");
    assert_eq!(error.code_and_data().0, "illustration_busy");
    assert_eq!(
        error.code_and_data().1.get("state").map(String::as_str),
        Some("waiting")
    );
    assert_eq!(runs(&s), (1, 1), "still exactly one open run");
    assert_eq!(log.matches("illustrator.queue_refused").count(), 1, "{log}");
}

#[test]
fn uca_c5b_running_draw_refuses_redraw_send_back_and_tap() {
    let s = ill();
    let id = front_redrawing(&s);
    start_latest(&s);
    assert_eq!(runs(&s), (1, 2));
    let redraw = s.api().redraw(id).unwrap_err();
    let send_back = s
        .api()
        .send_back(id, "the left leg is missing")
        .unwrap_err();
    let tap = s.api().tap_piece(id, 0.5, 0.5, None).unwrap_err();
    for error in [&redraw, &send_back, &tap] {
        assert!(is_busy(error, "drawing"), "{error:?}");
    }
    assert_eq!(runs(&s), (1, 2), "no run added");
    let taps: i64 = db(&s)
        .query_row("SELECT COUNT(*) FROM illustration_taps", [], |r| r.get(0))
        .unwrap();
    assert_eq!(taps, 1, "Tap's tap is stored (TP2)");
}

#[test]
fn uca_c5c_use_other_does_not_swap_a_busy_drawing() {
    let s = ill();
    s.front_delivered();
    let id = s.api().list(s.session).unwrap().cards[0]
        .illustration_id
        .unwrap();
    s.api().approve(id).unwrap();
    let conn = db(&s);
    conn.execute(
        "UPDATE illustration_drawings SET other_sha='0000other' \
         WHERE id=(SELECT drawing_id FROM illustrations WHERE id=?1)",
        [id],
    )
    .unwrap();
    let drawing = |conn: &rusqlite::Connection| -> (String, String, bool) {
        conn.query_row(
            "SELECT d.drawing_sha, d.other_sha, i.approved FROM illustrations i \
             JOIN illustration_drawings d ON d.id=i.drawing_id WHERE i.id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
    };
    let before = drawing(&conn);
    assert!(before.2, "approved before");
    // A run for the drawing's photo is queued (Draw on the view: a styled drawing → place).
    s.api().draw(s.session, s.front).unwrap();
    let error = s.api().use_other(id).unwrap_err();
    assert!(is_busy(&error, "waiting"), "{error:?}");
    assert_eq!(drawing(&conn), before, "no swap, approval unchanged");
}
