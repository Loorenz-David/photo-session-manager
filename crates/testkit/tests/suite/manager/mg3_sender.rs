//! MG3·U2 (`plans/MG3_activity_tracker.md`): the activity sender (MC-MG11 §2–§7) on
//! `TestApp::with_manager()` over the fake Manager: one request in flight, sequences, coalescing
//! without a timer, `takeOver` from the folded causes, retries of the stored request, the 60 s
//! takeover window, heartbeats. Rows MG3·C6–C11. "In flight" is a [`Gate`] in front of the fake
//! that holds one activity call while the test acts (the lane's tick runs on its own thread).
use super::mg3_inputs::{MINUTE, activity_calls, configure, publish, report, session};
use crate::h3_bring_back::adopted;
use psm_core::services::{requests::RequestOrigin, work::WorkSettingsPatch};
use psm_integrations::work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, FakeManager, WORKER_A},
};
use serde_json::{Value as Json, json};
use std::sync::{Arc, Condvar, Mutex};

pub(crate) const ROUTE_A: &str = "/api/v1/photography/workers/wrk-a/activity";

/// One activity request as the fake received it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sent {
    pub worker: String,
    pub intent: String,
    pub take_over: bool,
    pub sequence: u64,
    /// `null`, `photography_task` or `non_task`.
    pub kind: String,
    pub sku: Option<String>,
    pub body: Json,
}

pub(crate) fn sent(a: &TestApp) -> Vec<Sent> {
    activity_calls(a)
        .into_iter()
        .filter(|c| c.method == "PUT")
        .map(|c| {
            let body = c.body.clone().unwrap_or(Json::Null);
            let activity = body.get("activity").cloned().unwrap_or(Json::Null);
            Sent {
                worker: c.path.split('/').nth(5).unwrap_or_default().to_owned(),
                intent: body["intent"].as_str().unwrap_or_default().to_owned(),
                take_over: body["takeOver"].as_bool().unwrap_or(false),
                sequence: body["sequence"].as_u64().unwrap_or(0),
                kind: activity
                    .get("kind")
                    .and_then(Json::as_str)
                    .unwrap_or("null")
                    .to_owned(),
                sku: activity
                    .pointer("/item/sku")
                    .and_then(Json::as_str)
                    .map(str::to_owned),
                body,
            }
        })
        .collect()
}

/// The requests sent after the first `from`.
pub(crate) fn sent_since(a: &TestApp, from: usize) -> Vec<Sent> {
    sent(a).into_iter().skip(from).collect()
}

/// (intent, takeOver, kind, sku) of each request.
pub(crate) fn shape(sent: &[Sent]) -> Vec<(String, bool, String, Option<String>)> {
    sent.iter()
        .map(|s| (s.intent.clone(), s.take_over, s.kind.clone(), s.sku.clone()))
        .collect()
}

pub(crate) fn set(
    take_over: bool,
    kind: &str,
    sku: Option<&str>,
) -> (String, bool, String, Option<String>) {
    ("set".into(), take_over, kind.into(), sku.map(str::to_owned))
}

pub(crate) fn heartbeat(kind: &str, sku: Option<&str>) -> (String, bool, String, Option<String>) {
    (
        "heartbeat".into(),
        false,
        kind.into(),
        sku.map(str::to_owned),
    )
}

/// Holds the next activity `PUT` until released (the request is "in flight"), then lets the
/// fake answer it.
pub(crate) struct Gate {
    fake: Arc<FakeManager>,
    state: Mutex<GateState>,
    changed: Condvar,
}

#[derive(Default)]
struct GateState {
    armed: bool,
    holding: bool,
    open: bool,
    entered: usize,
}

impl Gate {
    fn lock(&self) -> std::sync::MutexGuard<'_, GateState> {
        self.state.lock().unwrap()
    }
    /// Activity `PUT`s that reached the gate so far.
    pub(crate) fn entered(&self) -> usize {
        self.lock().entered
    }
    /// Runs one lane tick on its own thread with its activity call held while `during` runs.
    pub(crate) fn in_flight(&self, a: &TestApp, during: impl FnOnce()) {
        self.lock().armed = true;
        let work = a.app.work.clone();
        let lane = std::thread::spawn(move || work.tick());
        {
            // The tick must send (a tick with nothing to send fails the test, never hangs).
            let mut s = self.lock();
            while !s.holding {
                assert!(!lane.is_finished(), "the tick sent no activity request");
                s = self
                    .changed
                    .wait_timeout(s, std::time::Duration::from_millis(50))
                    .unwrap()
                    .0;
            }
        }
        during();
        {
            let mut s = self.lock();
            s.open = true;
            self.changed.notify_all();
        }
        lane.join().unwrap().unwrap();
    }
}

impl ManagerHttp for Gate {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        if req.method == "PUT" && req.url.ends_with("/activity") {
            let mut s = self.lock();
            s.entered += 1;
            if s.armed {
                s.armed = false;
                s.holding = true;
                self.changed.notify_all();
                while !s.open {
                    s = self.changed.wait(s).unwrap();
                }
                s.open = false;
                s.holding = false;
            }
        }
        self.fake.send(req)
    }
}

/// A configured app whose launch reconciliation is done (09D §6.5: a `GET` and a `set` nothing).
pub(crate) fn launched() -> TestApp {
    let a = TestApp::with_manager().unwrap();
    configure(&a);
    a.tick(5_000).unwrap();
    assert_eq!(
        shape(&sent(&a)),
        vec![set(false, "null", None)],
        "the launch set"
    );
    a
}

/// [`launched`] behind a [`Gate`].
pub(crate) fn gated() -> (TestApp, Arc<Gate>) {
    let mut a = TestApp::with_manager().unwrap();
    let gate = Arc::new(Gate {
        fake: a.manager.clone().unwrap(),
        state: Mutex::new(GateState::default()),
        changed: Condvar::new(),
    });
    psm_integrations::work::with_test_manager(&a.app.paths, gate.clone());
    a.kill_and_restart().unwrap();
    configure(&a);
    a.tick(5_000).unwrap();
    assert_eq!(
        shape(&sent(&a)),
        vec![set(false, "null", None)],
        "the launch set"
    );
    (a, gate)
}

fn server_error() -> FakeAnswer {
    FakeAnswer::Reply(500, json!({"detail": "Internal Server Error"}))
}

/// Ticks 1 s at a time for `seconds`; the seconds (from the start) at which requests left.
fn ticks_with_calls(a: &TestApp, seconds: i64) -> Vec<i64> {
    let mut at = vec![];
    for s in 1..=seconds {
        let before = sent(a).len();
        a.tick(1_000).unwrap();
        if sent(a).len() > before {
            at.push(s);
        }
    }
    at
}

#[test]
fn mg3_c6a_the_scripted_day() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    let from = sent(&a).len();
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    report(&a, Some(sb));
    a.tick(1_000).unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    publish(&a, sa);
    a.tick(1_000).unwrap();
    for s in 1..=180 {
        if s % 30 == 0 {
            a.app.work.input().unwrap();
        }
        a.tick(1_000).unwrap();
    }
    report(&a, None);
    a.tick(1_000).unwrap();
    assert!(
        !a.app.work.quit(2_000),
        "nothing applied: the quit sends nothing"
    );
    let day = sent_since(&a, from);
    assert_eq!(
        shape(&day),
        vec![
            set(true, "photography_task", Some("PSMT-01")),
            set(true, "photography_task", Some("PSMT-02")),
            set(true, "photography_task", Some("PSMT-01")),
            set(false, "non_task", Some("PSMT-01")),
            heartbeat("non_task", Some("PSMT-01")),
            heartbeat("non_task", Some("PSMT-01")),
            heartbeat("non_task", Some("PSMT-01")),
            set(true, "null", None),
        ]
    );
    let sequences: Vec<u64> = sent(&a).iter().map(|s| s.sequence).collect();
    assert_eq!(sequences, (1..=sequences.len() as u64).collect::<Vec<_>>());
}

#[test]
fn mg3_c6b_one_request_in_flight() {
    let (a, gate) = gated();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    // MG4 (declared in its handoff): a 500, not a time-out; an asleep answer now makes A wait in
    // the wake flow and B wait in its place (MG4·C8(b)), which is not this row's subject.
    a.fake_manager().script(ROUTE_A, vec![server_error()]);
    let from = gate.entered();
    gate.in_flight(&a, || {
        report(&a, Some(sb));
        for _ in 0..15 {
            a.tick(1_000).unwrap();
        }
        assert_eq!(gate.entered(), from + 1, "only A's call has left");
    });
    a.tick(1_000).unwrap();
    assert_eq!(gate.entered(), from + 2);
    let last = sent(&a).last().cloned().unwrap();
    assert_eq!(last.sku.as_deref(), Some("PSMT-02"));
}

#[test]
fn mg3_c7a_a_then_b_then_a_ends_with_one_set_naming_a() {
    let (a, gate) = gated();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    report(&a, Some(sb));
    let from = sent(&a).len();
    gate.in_flight(&a, || report(&a, Some(sa)));
    for _ in 0..5 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![
            set(true, "photography_task", Some("PSMT-02")),
            set(true, "photography_task", Some("PSMT-01")),
        ]
    );
}

#[test]
fn mg3_c7b_several_changes_end_in_one_set_naming_the_latest() {
    let (a, gate) = gated();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    let (sc, _) = session(&a, "PSMT-03", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    let from = sent(&a).len();
    gate.in_flight(&a, || {
        report(&a, Some(sb));
        report(&a, Some(sc));
    });
    for _ in 0..5 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![
            set(true, "photography_task", Some("PSMT-01")),
            set(true, "photography_task", Some("PSMT-03")),
        ]
    );
}

#[test]
fn mg3_c7c_back_to_the_value_in_flight_sends_nothing_more() {
    let (a, gate) = gated();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    report(&a, Some(sb));
    let from = sent(&a).len();
    gate.in_flight(&a, || {
        report(&a, Some(sa));
        report(&a, Some(sb));
    });
    for _ in 0..5 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![set(true, "photography_task", Some("PSMT-02"))]
    );
}

#[test]
fn mg3_c8a_photographer_actions_take_over() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    let last = |a: &TestApp| shape(&sent(a)).last().cloned().unwrap();
    a.app.work.input().unwrap();
    // The window's target.
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    assert_eq!(
        last(&a),
        set(true, "photography_task", Some("PSMT-01")),
        "window"
    );
    // A phone open.
    psm_integrations::session_actions::open(&a.app.handles(), RequestOrigin::Phone(1), None, sb)
        .unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(
        last(&a),
        set(true, "photography_task", Some("PSMT-02")),
        "phone"
    );
    // Leaving idle (going idle is the automatic `set` nothing).
    a.app.work.idle_now().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(last(&a), set(false, "null", None), "going idle");
    a.app.work.input().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(
        last(&a),
        set(true, "photography_task", Some("PSMT-02")),
        "leaving idle"
    );
    // Deleting the tracked session.
    a.app.storage.delete_session(sb, "test").unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(last(&a), set(true, "null", None), "deleted");
    // Switching tracking off.
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    assert_eq!(last(&a), set(true, "photography_task", Some("PSMT-01")));
    a.app
        .work
        .save(WorkSettingsPatch {
            enabled: Some(false),
            ..Default::default()
        })
        .unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(last(&a), set(true, "null", None), "switched off");
}

#[test]
fn mg3_c8b_automatic_causes_do_not_take_over() {
    // The launch `set` (checked by `launched`).
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    let last = |a: &TestApp| shape(&sent(a)).last().cloned().unwrap();
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    // A publish commit.
    publish(&a, sa);
    a.tick(1_000).unwrap();
    assert_eq!(
        last(&a),
        set(false, "non_task", Some("PSMT-01")),
        "published"
    );
    // Going idle.
    a.app.work.idle_now().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(last(&a), set(false, "null", None), "going idle");
    // A save of `idle_minutes` (the 10 minutes made 1 while two minutes went by).
    a.app.work.input().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(last(&a), set(true, "non_task", Some("PSMT-01")));
    a.clock.advance(2 * MINUTE);
    a.app
        .work
        .save(WorkSettingsPatch {
            idle_minutes: Some(1),
            ..Default::default()
        })
        .unwrap();
    a.tick(0).unwrap();
    assert_eq!(last(&a), set(false, "null", None), "idle_minutes saved");
    // A first-read result.
    let b = launched();
    let r = adopted(&b, "PSMT-03", &["g1", "g2"], &[]);
    b.app.work.input().unwrap();
    report(&b, Some(r.session));
    b.tick(1_000).unwrap();
    assert_eq!(
        last(&b),
        set(false, "null", None),
        "launch only: the read is held"
    );
    let from = sent(&b).len();
    b.remote().ensure_record(r.session).unwrap();
    b.tick(0).unwrap();
    assert_eq!(
        shape(&sent_since(&b, from)),
        vec![set(false, "non_task", Some("PSMT-03"))],
        "first read"
    );
}

#[test]
fn mg3_c8c_causes_fold_into_the_next_set() {
    let (a, gate) = gated();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    a.clock.advance(60_000);
    let from = sent(&a).len();
    // A heartbeat in flight; meanwhile a publish commit (its ticks find the lane busy: D is
    // recomputed, nothing leaves) and the window's target B.
    gate.in_flight(&a, || {
        publish(&a, sa);
        assert_eq!(gate.entered(), 3, "launch, A, the heartbeat");
        report(&a, Some(sb));
    });
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![
            heartbeat("photography_task", Some("PSMT-01")),
            set(true, "photography_task", Some("PSMT-02")),
        ]
    );
}

#[test]
fn mg3_c9a_a_retry_resends_the_same_request() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.fake_manager().script(ROUTE_A, vec![server_error()]);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    let from = sent(&a).len();
    a.tick(0).unwrap();
    a.tick(500).unwrap();
    assert_eq!(sent_since(&a, from).len(), 1, "not before 1 s");
    a.tick(500).unwrap();
    let calls = sent_since(&a, from);
    assert_eq!(calls.len(), 2, "sent 1 s after the answer");
    assert_eq!(calls[0].body, calls[1].body);
    a.tick(5_000).unwrap();
    assert_eq!(sent_since(&a, from).len(), 2);
}

#[test]
fn mg3_c9b_the_retry_schedule() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    // Going idle: a `set` nothing with `takeOver: false` (no takeover window).
    a.fake_manager().script(ROUTE_A, vec![server_error(); 6]);
    a.app.work.idle_now().unwrap();
    let from = sent(&a).len();
    a.tick(0).unwrap();
    let at = ticks_with_calls(&a, 70);
    assert_eq!(at, vec![1, 3, 7, 15, 31, 61]);
    let calls = sent_since(&a, from);
    assert_eq!(calls.len(), 7);
    assert!(
        calls
            .iter()
            .all(|c| c.body == calls[0].body && !c.take_over)
    );
}

#[test]
fn mg3_c9c_a_newer_set_drops_the_retry() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.fake_manager().script(ROUTE_A, vec![server_error()]);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    let from = sent(&a).len();
    a.tick(0).unwrap();
    report(&a, Some(sb));
    for _ in 0..40 {
        a.tick(1_000).unwrap();
    }
    let calls = sent_since(&a, from);
    assert_eq!(
        shape(&calls),
        vec![
            set(true, "photography_task", Some("PSMT-01")),
            set(true, "photography_task", Some("PSMT-02")),
        ]
    );
    assert_eq!(calls[1].sequence, calls[0].sequence + 1);
}

#[test]
fn mg3_c9d_asleep_starts_the_wake_flow() {
    // Re-derived by MG4 (`plans/MG4_wake_flow.md`, MG4·C1): the same input; asleep now waits in
    // the wake flow instead of being retried.
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.fake_manager()
        .script(ROUTE_A, vec![FakeAnswer::Reply(503, json!({}))]);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    let from = sent(&a).len();
    a.tick(0).unwrap();
    a.tick(1_000).unwrap();
    let calls = sent_since(&a, from);
    assert_eq!(calls.len(), 1, "the set waits in the flow: not sent again");
    let wake: Vec<String> = a
        .fake_manager()
        .calls()
        .into_iter()
        .filter(|c| c.path.starts_with("/system/"))
        .map(|c| format!("{} {}", c.method, c.path))
        .collect();
    assert_eq!(wake, ["POST /system/wake"], "one wake flow");
}

#[test]
fn mg3_c10a_the_takeover_window() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.fake_manager().script(ROUTE_A, vec![server_error(); 6]);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    let from = sent(&a).len();
    a.tick(0).unwrap();
    let at = ticks_with_calls(&a, 65);
    assert_eq!(at, vec![1, 3, 7, 15, 31, 60]);
    let calls = sent_since(&a, from);
    assert!(
        calls[..6]
            .iter()
            .all(|c| c.body == calls[0].body && c.take_over),
        "the retries carry takeOver: true"
    );
    let replacement = &calls[6];
    assert_eq!(replacement.sequence, calls[0].sequence + 1);
    assert!(!replacement.take_over);
    assert_eq!(replacement.body["activity"], calls[0].body["activity"]);
}

#[test]
fn mg3_c11a_the_heartbeat_rhythm() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    let from = sent(&a).len();
    a.tick(0).unwrap();
    let at = ticks_with_calls(&a, 60);
    assert_eq!(at, vec![60]);
    let calls = sent_since(&a, from);
    assert_eq!(
        shape(&calls),
        vec![
            set(true, "photography_task", Some("PSMT-01")),
            heartbeat("photography_task", Some("PSMT-01")),
        ]
    );
    assert_eq!(calls[1].sequence, calls[0].sequence + 1);
    assert_eq!(calls[1].body["activity"], calls[0].body["activity"]);
}

#[test]
fn mg3_c11b_a_failed_heartbeat_is_dropped() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(0).unwrap();
    a.fake_manager().script(ROUTE_A, vec![server_error()]);
    let from = sent(&a).len();
    let at = ticks_with_calls(&a, 125);
    assert_eq!(at, vec![60, 120]);
    let calls = sent_since(&a, from);
    assert_eq!(
        shape(&calls),
        vec![
            heartbeat("photography_task", Some("PSMT-01")),
            heartbeat("photography_task", Some("PSMT-01")),
        ]
    );
    assert_eq!(calls[1].sequence, calls[0].sequence + 1);
}

#[test]
fn mg3_c11c_no_heartbeat_without_an_applied_activity() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(0).unwrap();
    report(&a, None);
    a.tick(0).unwrap();
    assert_eq!(
        a.fake_manager().activity(WORKER_A)["current"],
        Json::Null,
        "paused"
    );
    let from = sent(&a).len();
    for s in 1..=300 {
        if s % 30 == 0 {
            a.app.work.input().unwrap();
        }
        a.tick(1_000).unwrap();
    }
    assert_eq!(sent_since(&a, from), vec![]);
}

#[test]
fn mg3_c11d_a_heartbeat_can_lead_to_a_recovery_set() {
    // A `current` changed in Manager without `ended`; then `ended` with `ended: null` (P3).
    for (case, sku) in [("another item", Some("PSMT-02")), ("ended null", None)] {
        let a = launched();
        let (sa, _) = session(&a, "PSMT-01", None);
        a.app.work.input().unwrap();
        report(&a, Some(sa));
        a.tick(0).unwrap();
        a.fake_manager().set_current(WORKER_A, sku);
        let from = sent(&a).len();
        a.tick(60_000).unwrap();
        a.tick(1_000).unwrap();
        assert_eq!(
            shape(&sent_since(&a, from)),
            vec![
                heartbeat("photography_task", Some("PSMT-01")),
                set(false, "photography_task", Some("PSMT-01")),
            ],
            "{case}"
        );
    }
    // With D nothing, no `set`.
    let (a, gate) = gated();
    let (sa, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(0).unwrap();
    a.clock.advance(60_000);
    let from = sent(&a).len();
    gate.in_flight(&a, || {
        a.fake_manager().set_current(WORKER_A, None);
        report(&a, None);
    });
    for _ in 0..5 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![heartbeat("photography_task", Some("PSMT-01"))],
        "D nothing"
    );
}
