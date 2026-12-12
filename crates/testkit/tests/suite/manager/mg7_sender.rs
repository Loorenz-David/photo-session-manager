//! MG7·U2 (`plans/MG7_completion_outbox.md`): the outbox sender (book 09D §7; MC-MG12 §4–§8,
//! MC-MG13 §3) on `TestApp::with_manager()` over the fake Manager: id order one row at a time,
//! held rows never blocking, the status read that decides `markTimeInaccurate` and the reference,
//! the answers (final, held, the reference mismatch resent once), the release by a save, the
//! backoff, the headers and fields, never a wake. Rows MG7·C7–C13. The rows are written straight
//! into the database as the publish commit writes them (MG7·U1 proves that commit); the outbox
//! lane is ticked directly (`WorkService::outbox_tick`, master plan §5 TK.2), the activity lane
//! only where a row says so. The helpers here are shared by `mg7_hours.rs`.
use super::mg3_answers::refusal;
use super::mg3_inputs::{configure, db, session};
use super::mg3_sender::sent;
use super::mg4_wake::wake_calls;
use super::mg7_row::{Row, rows};
use psm_core::{
    ports::clock::Clock,
    services::work::{HeldRow, WorkSettingsPatch},
};
use psm_integrations::work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, FakeCall, FakeManager, WORKER_A, WORKER_B},
};
use serde_json::{Value as Json, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

pub(crate) const STATUS: &str = "/api/v1/photography/items/status";
pub(crate) const COMPLETE: &str = "/api/v1/photography/items/complete";
pub(crate) const SECOND: i64 = 1_000;

/// A row as the publish commit writes it (`pending`, due now), for an item of its own.
pub(crate) struct NewRow {
    pub session: Option<i64>,
    pub item: Option<i64>,
    pub session_ref: String,
    pub worker: String,
    pub item_ref: Json,
    pub work_ref: Option<String>,
    pub untracked: bool,
    pub state: &'static str,
    pub held_reason: Option<&'static str>,
    pub next_at: i64,
    pub final_at: Option<i64>,
    pub created_at: i64,
}

/// A pending row, due now, for a new session of item `sku` (no barcode, no supplier link).
pub(crate) fn row_for(a: &TestApp, sku: &str) -> NewRow {
    let (s, item) = session(a, sku, None);
    let now = a.clock.now_ms();
    NewRow {
        session: Some(s),
        item: Some(item),
        session_ref: s.to_string(),
        worker: WORKER_A.into(),
        item_ref: json!({"sku": sku}),
        work_ref: None,
        untracked: true,
        state: "pending",
        held_reason: None,
        next_at: now,
        final_at: None,
        created_at: now,
    }
}

/// Stores `row`; its id.
pub(crate) fn insert(a: &TestApp, row: NewRow) -> i64 {
    let conn = db(a);
    conn.execute(
        "INSERT INTO work_completions(session_id, item_id, session_ref, worker_id, item_ref, \
         work_ref, untracked, state, attempts, next_at, held_reason, result, final_at, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9, ?10, NULL, ?11, ?12)",
        rusqlite::params![
            row.session,
            row.item,
            row.session_ref,
            row.worker,
            row.item_ref.to_string(),
            row.work_ref,
            row.untracked,
            row.state,
            row.next_at,
            row.held_reason,
            row.final_at,
            row.created_at
        ],
    )
    .unwrap();
    conn.last_insert_rowid()
}

/// The row `id`.
pub(crate) fn row(a: &TestApp, id: i64) -> Row {
    rows(a).into_iter().find(|r| r.id == id).expect("the row")
}

/// `TestApp::with_manager()`, configured, its outbox lane ticked only by the test.
pub(crate) fn app() -> TestApp {
    let a = TestApp::with_manager().unwrap();
    configure(&a);
    a.pause_outbox();
    a
}

/// One turn of the outbox lane.
pub(crate) fn outbox(a: &TestApp) {
    a.app.work.outbox_tick().unwrap();
}

/// The clock moved forward to `rfc3339` (UTC).
pub(crate) fn at(a: &TestApp, rfc3339: &str) {
    let target = chrono::DateTime::parse_from_rfc3339(rfc3339)
        .unwrap()
        .timestamp_millis();
    let now = a.clock.now_ms();
    assert!(target >= now, "the clock only moves forward");
    a.clock.advance(target - now);
}

/// Wed 2026-12-16 13:00 UTC (14:00 in Stockholm): inside Manager's always-awake hours.
pub(crate) const INSIDE: &str = "2026-12-16T13:00:00Z";

/// The status reads and completions the fake received: `status <sku>` / `complete <sku>`.
pub(crate) fn outbox_calls(a: &TestApp) -> Vec<String> {
    a.fake_manager()
        .calls()
        .into_iter()
        .filter_map(|c| {
            let word = match c.path.as_str() {
                STATUS => "status",
                COMPLETE => "complete",
                _ => return None,
            };
            let sku = match word {
                "status" => c
                    .query
                    .as_deref()
                    .and_then(|q| q.split('&').find_map(|p| p.strip_prefix("sku=")))
                    .unwrap_or_default()
                    .to_owned(),
                _ => c
                    .body
                    .as_ref()
                    .and_then(|b| b.pointer("/item/sku"))
                    .and_then(Json::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            };
            Some(format!("{word} {sku}"))
        })
        .collect()
}

/// The completions the fake received.
pub(crate) fn completions(a: &TestApp) -> Vec<FakeCall> {
    a.fake_manager().calls_to(COMPLETE)
}

/// A 200 status answer.
pub(crate) fn status(status: &str, step_state: Option<&str>, work_ref: Option<&str>) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"itemId": "itm_1", "photography": {
            "status": status, "stepState": step_state, "photographyRef": work_ref,
            "completedBefore": false, "taskState": "working"}}}),
    )
}

/// A 200 completion answer.
pub(crate) fn completed(result: &str, work_ref: &str) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"result": result, "itemId": "itm_1",
            "photographyRef": work_ref, "timeMarkedInaccurate": false,
            "task": {"state": "ready"}}}),
    )
}

pub(crate) fn server_error() -> FakeAnswer {
    FakeAnswer::Reply(500, json!({"detail": "Internal Server Error"}))
}

fn work_ref_of_item(a: &TestApp, item: i64) -> Option<String> {
    db(a)
        .query_row(
            "SELECT work_ref FROM work_items WHERE item_id=?1",
            [item],
            |r| r.get(0),
        )
        .ok()
        .flatten()
}

// ---------------------------------------------------------------------------------------------
// MG7·C7 id order, one at a time; held rows never block

/// In front of the fake: each call takes 30 ms and the most calls in flight at once is kept.
struct Overlap {
    fake: Arc<FakeManager>,
    now: AtomicUsize,
    most: AtomicUsize,
}

impl ManagerHttp for Overlap {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        let n = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.most.fetch_max(n, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(30));
        let reply = self.fake.send(req);
        self.now.fetch_sub(1, Ordering::SeqCst);
        reply
    }
}

#[test]
fn mg7_c7a_id_order_one_at_a_time() {
    let mut a = TestApp::with_manager().unwrap();
    let overlap = Arc::new(Overlap {
        fake: a.manager.clone().unwrap(),
        now: AtomicUsize::new(0),
        most: AtomicUsize::new(0),
    });
    psm_integrations::work::with_test_manager(&a.app.paths, overlap.clone());
    a.kill_and_restart().unwrap();
    configure(&a);
    a.pause_outbox();
    let ids: Vec<i64> = ["PSMT-01", "PSMT-02", "PSMT-05"]
        .iter()
        .map(|sku| {
            let r = row_for(&a, sku);
            insert(&a, r)
        })
        .collect();
    // One row per turn, in id order.
    outbox(&a);
    assert_eq!(outbox_calls(&a), ["status PSMT-01", "complete PSMT-01"]);
    // The other two from three threads turning the lane at once.
    let work = a.app.work.clone();
    std::thread::scope(|scope| {
        for _ in 0..3 {
            let work = work.clone();
            scope.spawn(move || {
                for _ in 0..60 {
                    work.outbox_tick().unwrap();
                    std::thread::sleep(Duration::from_millis(5));
                }
            });
        }
    });
    assert_eq!(
        outbox_calls(&a),
        [
            "status PSMT-01",
            "complete PSMT-01",
            "status PSMT-02",
            "complete PSMT-02",
            "status PSMT-05",
            "complete PSMT-05",
        ]
    );
    assert_eq!(
        overlap.most.load(Ordering::SeqCst),
        1,
        "never two in flight"
    );
    for id in ids {
        assert_eq!(row(&a, id).state, "final");
    }
}

#[test]
fn mg7_c7b_held_rows_never_block() {
    let a = app();
    let held = insert(
        &a,
        NewRow {
            state: "held",
            held_reason: Some("key_refused"),
            ..row_for(&a, "PSMT-01")
        },
    );
    let pending = insert(&a, row_for(&a, "PSMT-02"));
    let before = row(&a, held);
    outbox(&a);
    assert_eq!(outbox_calls(&a), ["status PSMT-02", "complete PSMT-02"]);
    assert_eq!(row(&a, pending).state, "final");
    assert_eq!(row(&a, held), before, "untouched");
}

// ---------------------------------------------------------------------------------------------
// MG7·C8 the mark, decided by the status read

/// The first completion's `markTimeInaccurate` and `photographyRef` for a row of `PSMT-01`
/// (`untracked`, stored `work_ref`) whose status read answers `answer`.
fn delivered(
    untracked: bool,
    work_ref: Option<&str>,
    answer: FakeAnswer,
) -> (bool, Option<String>) {
    let a = app();
    insert(
        &a,
        NewRow {
            untracked,
            work_ref: work_ref.map(str::to_owned),
            ..row_for(&a, "PSMT-01")
        },
    );
    a.fake_manager().script(STATUS, vec![answer]);
    a.fake_manager()
        .script(COMPLETE, vec![completed("completed", "tsp_9")]);
    outbox(&a);
    let body = completions(&a)[0].body.clone().unwrap();
    (
        body["markTimeInaccurate"].as_bool().unwrap(),
        body.get("photographyRef")
            .and_then(Json::as_str)
            .map(str::to_owned),
    )
}

#[test]
fn mg7_c8a_the_mark_on_a_never_worked_step() {
    assert_eq!(
        delivered(true, None, status("open", Some("pending"), Some("tsp_9"))),
        (true, Some("tsp_9".into()))
    );
}

#[test]
fn mg7_c8b_worked_steps_are_never_marked() {
    for state in ["working", "paused"] {
        assert!(
            !delivered(true, None, status("open", Some(state), Some("tsp_9"))).0,
            "{state}"
        );
    }
}

#[test]
fn mg7_c8c_tracked_here() {
    assert_eq!(
        delivered(
            false,
            Some("tsp_1"),
            status("open", Some("pending"), Some("tsp_9"))
        ),
        (false, Some("tsp_9".into()))
    );
}

#[test]
fn mg7_c8d_not_open() {
    assert_eq!(
        delivered(true, Some("tsp_1"), status("addable", None, None)),
        (false, Some("tsp_1".into())),
        "addable: the row's reference"
    );
    assert_eq!(
        delivered(true, None, status("unavailable", None, None)),
        (false, None),
        "unavailable: no reference"
    );
}

#[test]
fn mg7_c8e_the_status_read_fails() {
    for (answer, what) in [
        (server_error(), "500"),
        (FakeAnswer::Raw(503, b"<html>busy</html>".to_vec()), "503"),
    ] {
        let a = app();
        at(&a, INSIDE);
        let id = insert(&a, row_for(&a, "PSMT-01"));
        a.fake_manager().script(STATUS, vec![answer]);
        outbox(&a);
        let now = a.clock.now_ms();
        assert_eq!(completions(&a), vec![], "{what}: no completion");
        let r = row(&a, id);
        assert_eq!(r.state, "pending", "{what}");
        assert_eq!(r.attempts, 1, "{what}");
        assert_eq!(r.next_at, now + SECOND, "{what}: as a failed delivery");
    }
}

// ---------------------------------------------------------------------------------------------
// MG7·C9 final answers

#[test]
fn mg7_c9a_final_success() {
    for result in ["completed", "already_completed"] {
        let a = app();
        let r = row_for(&a, "PSMT-01");
        let item = r.item.unwrap();
        let id = insert(&a, r);
        a.fake_manager()
            .script(COMPLETE, vec![completed(result, "tsp_9")]);
        outbox(&a);
        let r = row(&a, id);
        assert_eq!(r.state, "final", "{result}");
        assert_eq!(r.result.as_deref(), Some(result));
        assert_eq!(r.final_at, Some(a.clock.now_ms()));
        assert_eq!(work_ref_of_item(&a, item).as_deref(), Some("tsp_9"));
    }
}

#[test]
fn mg7_c9b_final_nothing_to_complete() {
    for (status_code, code, result) in [
        (409, "NO_PHOTOGRAPHY_TASK", "no_task"),
        (409, "STEP_NOT_OPEN", "step_not_open"),
        (404, "ITEM_NOT_FOUND", "item_unknown"),
    ] {
        let a = app();
        let id = insert(&a, row_for(&a, "PSMT-01"));
        a.fake_manager()
            .script(COMPLETE, vec![refusal(status_code, code)]);
        outbox(&a);
        let r = row(&a, id);
        assert_eq!(r.state, "final", "{code}");
        assert_eq!(r.result.as_deref(), Some(result), "{code}");
        assert_eq!(r.final_at, Some(a.clock.now_ms()));
    }
}

// ---------------------------------------------------------------------------------------------
// MG7·C10 the reference mismatch, resent once

#[test]
fn mg7_c10a_reference_mismatch() {
    let a = app();
    let id = insert(
        &a,
        NewRow {
            work_ref: Some("tsp_1".into()),
            untracked: false,
            ..row_for(&a, "PSMT-01")
        },
    );
    a.fake_manager()
        .script(STATUS, vec![status("addable", None, None)]);
    a.fake_manager().script(
        COMPLETE,
        vec![
            refusal(409, "PHOTOGRAPHY_REF_MISMATCH"),
            completed("completed", "tsp_9"),
        ],
    );
    outbox(&a);
    let sent = completions(&a);
    assert_eq!(sent.len(), 2, "the second sent at once");
    assert_eq!(
        sent[0].body.as_ref().unwrap()["photographyRef"],
        json!("tsp_1")
    );
    assert!(
        sent[1]
            .body
            .as_ref()
            .unwrap()
            .get("photographyRef")
            .is_none(),
        "without photographyRef"
    );
    let r = row(&a, id);
    assert_eq!(r.state, "final");
    assert_eq!(r.result.as_deref(), Some("completed"));
    assert_eq!(r.work_ref, None);
}

#[test]
fn mg7_c10b_mismatch_again() {
    let a = app();
    let id = insert(
        &a,
        NewRow {
            work_ref: Some("tsp_1".into()),
            ..row_for(&a, "PSMT-01")
        },
    );
    a.fake_manager()
        .script(STATUS, vec![status("addable", None, None)]);
    a.fake_manager().script(
        COMPLETE,
        vec![
            refusal(409, "PHOTOGRAPHY_REF_MISMATCH"),
            refusal(409, "PHOTOGRAPHY_REF_MISMATCH"),
        ],
    );
    outbox(&a);
    assert_eq!(completions(&a).len(), 2, "resent once, not twice");
    let r = row(&a, id);
    assert_eq!(r.state, "held");
    assert_eq!(r.held_reason.as_deref(), Some("invalid_request"));
}

// ---------------------------------------------------------------------------------------------
// MG7·C11 held answers, released by a save

fn not_found() -> FakeAnswer {
    FakeAnswer::Reply(404, json!({"detail": "Not Found"}))
}

#[test]
fn mg7_c11a_held_answers() {
    let a = app();
    let cases = [
        (
            FakeAnswer::Reply(401, json!({"ok": false, "error": "Unauthorized."})),
            "key_refused",
        ),
        (
            refusal(422, "WORKER_NOT_PHOTOGRAPHER"),
            "worker_not_allowed",
        ),
        (refusal(422, "INVALID_REQUEST"), "invalid_request"),
        (refusal(404, "WORKER_NOT_FOUND"), "worker_unknown"),
        (refusal(409, "ITEM_REF_CONFLICT"), "item_unclear"),
        (refusal(409, "ITEM_AMBIGUOUS"), "item_unclear"),
        (not_found(), "not_deployed"),
    ];
    let mut expected = vec![];
    for (i, (answer, reason)) in cases.into_iter().enumerate() {
        let sku = format!("PSMT-H{i}");
        let id = insert(&a, row_for(&a, &sku));
        a.fake_manager()
            .script(STATUS, vec![status("open", Some("working"), Some("tsp_9"))]);
        a.fake_manager().script(COMPLETE, vec![answer]);
        outbox(&a);
        let r = row(&a, id);
        assert_eq!(r.state, "held", "{reason}");
        assert_eq!(r.held_reason.as_deref(), Some(reason));
        expected.push(HeldRow {
            sku,
            reason: reason.into(),
        });
    }
    assert_eq!(a.app.work.settings().unwrap().held, expected);
}

fn two_held(a: &TestApp) -> (i64, i64) {
    let first = insert(
        a,
        NewRow {
            state: "held",
            held_reason: Some("key_refused"),
            next_at: 0,
            ..row_for(a, "PSMT-01")
        },
    );
    let second = insert(
        a,
        NewRow {
            state: "held",
            held_reason: Some("worker_unknown"),
            next_at: 0,
            ..row_for(a, "PSMT-02")
        },
    );
    (first, second)
}

#[test]
fn mg7_c11b_a_save_releases_them() {
    let a = app();
    at(&a, INSIDE);
    let (first, second) = two_held(&a);
    a.app
        .work
        .save(WorkSettingsPatch {
            idle_minutes: Some(12),
            ..Default::default()
        })
        .unwrap();
    let saved = a.clock.now_ms();
    for id in [first, second] {
        let r = row(&a, id);
        assert_eq!((r.state.as_str(), r.next_at), ("pending", saved));
        assert_eq!(r.held_reason, None);
    }
    let after_first = rows(&a);
    a.clock.advance(SECOND);
    a.app
        .work
        .save(WorkSettingsPatch {
            idle_minutes: Some(12),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(rows(&a), after_first, "each row released once per save");
    assert_eq!(a.app.work.settings().unwrap().held, vec![]);
}

#[test]
fn mg7_c11c_the_photographer_picker_releases_too() {
    let a = app();
    let (first, second) = two_held(&a);
    a.app.work.photographer(Some(WORKER_B.into())).unwrap();
    assert_eq!(row(&a, first).state, "pending");
    assert_eq!(row(&a, second).state, "pending");
}

// ---------------------------------------------------------------------------------------------
// MG7·C12 the backoff

/// Delivers the head row each time it is due, `answers` times answered 500; the waits after each
/// answer (next_at − answer time), and the calls made while it was not due.
fn backoff(a: &TestApp, id: i64, answers: usize) -> (Vec<i64>, usize) {
    a.fake_manager()
        .script(COMPLETE, (0..answers).map(|_| server_error()).collect());
    let mut waits = vec![];
    let mut early = 0;
    for _ in 0..answers {
        let due = row(a, id).next_at;
        let now = a.clock.now_ms();
        if due > now {
            // Not due yet: nothing leaves (later rows wait behind it).
            a.clock.advance(due - now - 1);
            let before = a.fake_manager().calls().len();
            outbox(a);
            early += a.fake_manager().calls().len() - before;
            a.clock.advance(1);
        }
        outbox(a);
        waits.push(row(a, id).next_at - a.clock.now_ms());
    }
    (waits, early)
}

#[test]
fn mg7_c12a_backoff() {
    let a = app();
    let id = insert(&a, row_for(&a, "PSMT-01"));
    let (waits, early) = backoff(&a, id, 5);
    assert_eq!(waits, [1, 2, 4, 8, 16].map(|s| s * SECOND));
    assert_eq!(early, 0);
    assert_eq!(row(&a, id).attempts, 5);
}

#[test]
fn mg7_c12b_capped_and_later_rows_wait() {
    let a = app();
    let id = insert(&a, row_for(&a, "PSMT-01"));
    insert(&a, row_for(&a, "PSMT-02"));
    let (waits, early) = backoff(&a, id, 12);
    // 1 s doubling (MC-MG12 §5): the 10th wait is 512 s, then the 10 minutes' cap.
    assert_eq!(waits[9], 512 * SECOND);
    assert_eq!(waits[10], 600 * SECOND);
    assert_eq!(waits[11], 600 * SECOND);
    assert_eq!(early, 0);
    assert!(
        outbox_calls(&a).iter().all(|c| c.ends_with("PSMT-01")),
        "row 2 not attempted while row 1 is pending"
    );
}

// ---------------------------------------------------------------------------------------------
// MG7·C13 headers and fields; never a wake

#[test]
fn mg7_c13a_headers_and_fields() {
    let a = app();
    // The launch reconciliation names this launch's instance.
    a.tick(5_000).unwrap();
    let instance = sent(&a)[0].body["instanceId"].as_str().unwrap().to_owned();
    insert(
        &a,
        NewRow {
            worker: WORKER_B.into(),
            session_ref: "42".into(),
            ..row_for(&a, "PSMT-01")
        },
    );
    outbox(&a);
    let calls: Vec<FakeCall> = a
        .fake_manager()
        .calls()
        .into_iter()
        .filter(|c| c.path == STATUS || c.path == COMPLETE)
        .collect();
    assert_eq!(calls.len(), 2);
    for call in &calls {
        assert_eq!(
            call.activity_header.as_deref(),
            Some("background"),
            "{}",
            call.path
        );
        assert!(call.key_sent, "{}", call.path);
    }
    let body = calls[1].body.clone().unwrap();
    assert_eq!(body["workerId"], json!(WORKER_B), "the row's");
    assert_eq!(body["instanceId"], json!(instance), "this launch's");
    assert_eq!(body["sessionRef"], json!("42"), "the row's");
}

#[test]
fn mg7_c13b_never_a_wake() {
    let a = app();
    at(&a, INSIDE);
    insert(&a, row_for(&a, "PSMT-01"));
    a.fake_manager().script(
        STATUS,
        vec![FakeAnswer::Raw(502, b"<html>Bad Gateway</html>".to_vec())],
    );
    a.fake_manager().script(
        COMPLETE,
        vec![FakeAnswer::Raw(
            504,
            b"<html>Gateway Time-out</html>".to_vec(),
        )],
    );
    outbox(&a);
    a.clock.advance(10 * SECOND);
    outbox(&a);
    assert_eq!(
        outbox_calls(&a),
        ["status PSMT-01", "status PSMT-01", "complete PSMT-01"]
    );
    // The activity lane runs its wake turns too: no flow was started or joined.
    for _ in 0..20 {
        a.tick(SECOND).unwrap();
    }
    assert_eq!(wake_calls(&a), vec![]);
}
