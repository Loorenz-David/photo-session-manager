//! MG4·U1 (`plans/MG4_wake_flow.md`): the wake flow (09D §6.7, MC-MG15, wake §3.5) on
//! `TestApp::with_manager()` over the fake Manager, whose wake routes answer only from their
//! scripts: one flow, status checks at `retry_after_seconds`, `SLEEPING`, `FAILED` and Try again,
//! 429 and a failing wake service, 15 minutes, a refused wake address, an unknown body, no key to
//! the wake address. Rows MG4·C1–C6. The helpers here are shared by `mg4_joiners`.
use super::mg3_inputs::{report, session};
use super::mg3_sender::{ROUTE_A, launched, sent, sent_since};
use psm_core::domain::work::{TrackerState, WakePhase, WorkKind};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, FakeCall},
};
use serde_json::{Value as Json, json};
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

pub(crate) const WAKE_ROUTE: &str = "/system/wake";
pub(crate) const STATUS_ROUTE: &str = "/system/status";

/// A wake-service body (wake §3.4).
fn status(state: &str, phase: Option<&str>, retry: u32) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"version": 1, "state": state, "phase": phase, "retry_after_seconds": retry,
            "estimated_remaining_seconds": null}),
    )
}

pub(crate) fn starting(retry: u32) -> FakeAnswer {
    status("STARTING", None, retry)
}

pub(crate) fn ready() -> FakeAnswer {
    status("READY", None, 3)
}

pub(crate) fn failed(needs_operator: bool) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"version": 1, "state": "FAILED", "phase": null, "retry_after_seconds": 3,
            "message_code": "app_start_failed", "needs_operator": needs_operator}),
    )
}

pub(crate) fn asleep() -> FakeAnswer {
    FakeAnswer::Raw(502, b"<html>Bad Gateway</html>".to_vec())
}

/// One call as a word: `set`, `heartbeat`, `get` (the activity), `wake`, `status`, `workers`,
/// `reasons`.
pub(crate) fn label(call: &FakeCall) -> String {
    match call.path.as_str() {
        WAKE_ROUTE => "wake".into(),
        STATUS_ROUTE => "status".into(),
        "/api/v1/photography/workers" => "workers".into(),
        "/api/v1/photography/pause-reasons" => "reasons".into(),
        path if path.ends_with("/activity") && call.method == "GET" => "get".into(),
        path if path.ends_with("/activity") => call
            .body
            .as_ref()
            .and_then(|b| b["intent"].as_str())
            .unwrap_or("?")
            .into(),
        other => other.into(),
    }
}

/// Ticks once with `first_ms`, then 1 s at a time until `seconds`; every call made, labelled,
/// with the second (from the first tick) it was made at.
pub(crate) fn timeline(a: &TestApp, first_ms: i64, seconds: i64) -> Vec<(i64, String)> {
    timeline_with(a, first_ms, seconds, false)
}

/// [`timeline`] with the photographer at work (an input before every tick: never idle).
pub(crate) fn busy_timeline(a: &TestApp, first_ms: i64, seconds: i64) -> Vec<(i64, String)> {
    timeline_with(a, first_ms, seconds, true)
}

fn timeline_with(a: &TestApp, first_ms: i64, seconds: i64, input: bool) -> Vec<(i64, String)> {
    let mut seen = a.fake_manager().calls().len();
    let mut out = vec![];
    for s in 0..=seconds {
        if input {
            a.app.work.input().unwrap();
        }
        a.tick(if s == 0 { first_ms } else { 1_000 }).unwrap();
        let calls = a.fake_manager().calls();
        out.extend(calls[seen..].iter().map(|c| (s, label(c))));
        seen = calls.len();
    }
    out
}

/// The calls to the wake service.
pub(crate) fn wake_calls(a: &TestApp) -> Vec<FakeCall> {
    a.fake_manager()
        .calls()
        .into_iter()
        .filter(|c| c.path.starts_with("/system/"))
        .collect()
}

/// MG4·C6(c) (MC-MG16): every wake-service call went to the wake address without the key or the
/// activity header.
pub(crate) fn assert_wake_calls_clean(a: &TestApp) {
    for call in wake_calls(a) {
        assert_eq!(
            (
                call.host.as_str(),
                call.key_sent,
                call.activity_header.as_deref()
            ),
            ("wake.test", false, None),
            "{call:?}"
        );
    }
}

pub(crate) fn state(a: &TestApp) -> TrackerState {
    a.app.work.view().unwrap().state
}

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs `f` with the log lines it writes on this thread collected.
pub(crate) fn logged(f: impl FnOnce()) -> String {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
}

/// A launched app tracking nothing, with PSMT-01's session on screen and input: the next tick
/// sends its `set`. Returns the session.
pub(crate) fn on_screen(a: &TestApp, sku: &str) -> i64 {
    let (s, _) = session(a, sku, None);
    a.app.work.input().unwrap();
    report(a, Some(s));
    s
}

fn bodies(a: &TestApp, from: usize) -> Vec<Json> {
    sent_since(a, from).into_iter().map(|s| s.body).collect()
}

#[test]
fn mg4_c1a_one_flow_then_the_same_set() {
    let a = launched();
    let from = sent(&a).len();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, vec![starting(3), starting(3), ready()]);
    let calls = timeline(&a, 0, 12);
    assert_eq!(
        calls,
        [
            (0, "set"),
            (0, "wake"),
            (3, "status"),
            (6, "status"),
            (9, "status"),
            (9, "set")
        ]
        .map(|(s, l)| (s, l.to_owned()))
    );
    let sets = bodies(&a, from);
    assert_eq!(sets.len(), 2);
    assert_eq!(sets[0], sets[1], "the same bytes, the same sequence");
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1);
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c1b_the_phases_shown() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    let phases = [
        Some("DATABASE"),
        Some("SERVER"),
        Some("APPLICATION"),
        Some("HEALTH_CHECK"),
        None,
    ];
    let mut script: Vec<FakeAnswer> = phases.iter().map(|p| status("STARTING", *p, 3)).collect();
    script.push(ready());
    a.fake_manager().script(STATUS_ROUTE, script);
    a.tick(0).unwrap();
    let mut shown = vec![];
    for _ in 0..phases.len() {
        for _ in 0..3 {
            a.tick(1_000).unwrap();
        }
        shown.push(state(&a));
    }
    let waking = |phase| TrackerState::Waking { phase };
    assert_eq!(
        shown,
        vec![
            waking(Some(WakePhase::Database)),
            waking(Some(WakePhase::Server)),
            waking(Some(WakePhase::Application)),
            waking(Some(WakePhase::HealthCheck)),
            waking(None),
        ]
    );
    for _ in 0..3 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        state(&a),
        TrackerState::Tracking {
            sku: "PSMT-01".into(),
            kind: WorkKind::Task,
            note: None
        }
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c2a_sleeping_then_starting() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager()
        .script(WAKE_ROUTE, vec![status("SLEEPING", None, 3), starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let calls: Vec<String> = timeline(&a, 0, 10).into_iter().map(|(_, l)| l).collect();
    assert_eq!(calls, ["set", "wake", "wake", "status", "set"]);
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c2b_asleep_again_mid_flow() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager()
        .script(WAKE_ROUTE, vec![starting(3), starting(3)]);
    a.fake_manager().script(
        STATUS_ROUTE,
        vec![starting(3), status("SLEEPING", None, 3), ready()],
    );
    let mut calls = vec![];
    let logs = logged(|| calls = timeline(&a, 0, 20));
    let labels: Vec<&str> = calls.iter().map(|(_, l)| l.as_str()).collect();
    assert_eq!(
        labels,
        ["set", "wake", "status", "status", "wake", "status", "set"]
    );
    assert_eq!(logs.matches("work.wake start").count(), 1, "{logs}");
    assert_wake_calls_clean(&a);
}

/// A launched app whose `set` naming `sku` waits in a flow that ends `FAILED`.
fn failed_flow(a: &TestApp, sku: &str, needs_operator: bool) {
    on_screen(a, sku);
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, vec![failed(needs_operator)]);
    timeline(a, 0, 5);
}

#[test]
fn mg4_c3a_failed_with_an_operator() {
    let a = launched();
    // PSMT-01 applied (its heartbeats are due later); then PSMT-02's `set` waits and fails.
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    let (s2, _) = session(&a, "PSMT-02", None);
    report(&a, Some(s2));
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![failed(true)]);
    let calls: Vec<String> = timeline(&a, 1_000, 10)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    assert_eq!(calls, ["set", "wake", "status"]);
    assert_eq!(
        state(&a),
        TrackerState::WakeFailed {
            needs_operator: true
        }
    );
    let before = a.fake_manager().calls().len();
    for s in 1..=30 * 60 {
        if s % 60 == 0 {
            a.app.work.input().unwrap();
        }
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        a.fake_manager().calls().len(),
        before,
        "30 minutes, no call"
    );
    assert_eq!(
        state(&a),
        TrackerState::WakeFailed {
            needs_operator: true
        }
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c3b_only_try_again() {
    let a = launched();
    let from = sent(&a).len();
    failed_flow(&a, "PSMT-01", false);
    let (s2, _) = session(&a, "PSMT-02", None);
    let before = a.fake_manager().calls().len();
    report(&a, Some(s2));
    timeline(&a, 1_000, 30);
    assert_eq!(
        a.fake_manager().calls().len(),
        before,
        "target(B): no call (barred until Try again)"
    );
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    a.app.work.wake_retry().unwrap();
    let calls: Vec<String> = timeline(&a, 1_000, 5).into_iter().map(|(_, l)| l).collect();
    assert_eq!(calls, ["wake", "status", "set"]);
    let sets = sent_since(&a, from);
    let last = sets.last().unwrap();
    assert_eq!(
        (last.sku.as_deref(), last.take_over),
        (Some("PSMT-02"), true)
    );
    assert!(
        last.sequence > sets[0].sequence,
        "B's own set waited in the flow"
    );
    assert_eq!(
        state(&a),
        TrackerState::Tracking {
            sku: "PSMT-02".into(),
            kind: WorkKind::Task,
            note: None
        }
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c4a_429_on_status() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(
        STATUS_ROUTE,
        vec![
            FakeAnswer::Reply(429, json!({"error": "rate_limited"})),
            starting(3),
            ready(),
        ],
    );
    assert_eq!(
        timeline(&a, 0, 15),
        [
            (0, "set"),
            (0, "wake"),
            (3, "status"),
            (8, "status"),
            (11, "status"),
            (11, "set")
        ]
        .map(|(s, l)| (s, l.to_owned()))
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c4b_the_wake_service_fails() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager()
        .script(WAKE_ROUTE, vec![FakeAnswer::Hang, starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    assert_eq!(
        timeline(&a, 0, 12),
        [
            (0, "set"),
            (0, "wake"),
            (5, "wake"),
            (8, "status"),
            (8, "set")
        ]
        .map(|(s, l)| (s, l.to_owned()))
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c5a_fifteen_minutes() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, (0..400).map(|_| starting(3)).collect());
    let calls = busy_timeline(&a, 0, 15 * 60 - 1);
    assert_eq!(state(&a), TrackerState::Waking { phase: None });
    let last = calls.iter().rev().find(|(_, l)| l == "status").unwrap().0;
    assert_eq!(last, 897, "the last check before the 15 minutes");
    a.app.work.input().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(state(&a), TrackerState::WakeTooLong, "at 15 min");
    let before = wake_calls(&a).len();
    busy_timeline(&a, 1_000, 120);
    assert_eq!(wake_calls(&a).len(), before, "no status call after");
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c5b_after_too_long() {
    let a = launched();
    // PSMT-01 applied (heartbeats due later), PSMT-02's `set` waits in a flow that gives up.
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    let (s2, _) = session(&a, "PSMT-02", None);
    report(&a, Some(s2));
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, (0..400).map(|_| starting(3)).collect());
    for _ in 0..15 * 60 + 2 {
        a.app.work.input().unwrap();
        a.tick(1_000).unwrap();
    }
    assert_eq!(state(&a), TrackerState::WakeTooLong);
    let before = a.fake_manager().calls().len();
    for _ in 0..3 * 60 {
        a.app.work.input().unwrap();
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        a.fake_manager().calls().len(),
        before,
        "retries and heartbeats due: no call"
    );
    let from = sent(&a).len();
    let (s3, _) = session(&a, "PSMT-03", None);
    report(&a, Some(s3));
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    let calls: Vec<String> = timeline(&a, 1_000, 2).into_iter().map(|(_, l)| l).collect();
    assert_eq!(
        calls,
        ["set", "wake"],
        "the photographer's set starts a new flow"
    );
    let set = &sent_since(&a, from)[0];
    assert_eq!((set.sku.as_deref(), set.take_over), (Some("PSMT-03"), true));
    assert_eq!(state(&a), TrackerState::Waking { phase: None });
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c6a_a_refused_wake_address() {
    for code in [403, 404] {
        let a = launched();
        on_screen(&a, "PSMT-01");
        a.fake_manager().script(ROUTE_A, vec![asleep()]);
        a.fake_manager().script(
            WAKE_ROUTE,
            vec![FakeAnswer::Reply(code, json!({"detail": "Forbidden"}))],
        );
        let calls: Vec<String> = timeline(&a, 0, 20).into_iter().map(|(_, l)| l).collect();
        assert_eq!(calls, ["set", "wake"], "{code}: the flow ends");
        assert_eq!(state(&a), TrackerState::WakeRefused);
        let status = a.app.work.settings().unwrap().status;
        assert!(status.wake_refused, "{code}");
        assert_eq!(
            status.detail,
            Some(format!("The wake address was refused ({code})"))
        );
        assert_wake_calls_clean(&a);
    }
}

#[test]
fn mg4_c6b_an_unknown_version_or_state() {
    for body in [
        json!({"version": 2, "state": "READY"}),
        json!({"version": 1, "state": "DOZING"}),
    ] {
        let a = launched();
        on_screen(&a, "PSMT-01");
        a.fake_manager().script(ROUTE_A, vec![asleep()]);
        a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
        a.fake_manager()
            .script(STATUS_ROUTE, vec![FakeAnswer::Reply(200, body.clone())]);
        let calls: Vec<String> = timeline(&a, 0, 20).into_iter().map(|(_, l)| l).collect();
        assert_eq!(calls, ["set", "wake", "status"], "{body}: the flow ends");
        assert_eq!(state(&a), TrackerState::Unavailable, "{body}");
        assert_wake_calls_clean(&a);
    }
}

#[test]
fn mg4_c6c_the_key_never_goes_to_the_wake_address() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager()
        .script(WAKE_ROUTE, vec![status("SLEEPING", None, 3), starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, vec![starting(3), ready()]);
    timeline(&a, 0, 10);
    let calls = wake_calls(&a);
    assert_eq!(
        calls
            .iter()
            .map(|c| (c.method.as_str(), c.path.as_str()))
            .collect::<Vec<_>>(),
        [
            ("POST", WAKE_ROUTE),
            ("POST", WAKE_ROUTE),
            ("GET", STATUS_ROUTE),
            ("GET", STATUS_ROUTE)
        ]
    );
    assert_wake_calls_clean(&a);
    assert!(
        a.fake_manager()
            .calls()
            .iter()
            .filter(|c| !c.path.starts_with("/system/"))
            .all(|c| c.key_sent && c.host == "manager.test"),
        "the key goes only to the server address"
    );
}

#[test]
fn mg4_c6d_try_again_without_a_failed_wake() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    let before = a.fake_manager().calls().len();
    a.app.work.wake_retry().unwrap();
    for _ in 0..10 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(a.fake_manager().calls().len(), before, "nothing to retry");
    assert!(wake_calls(&a).is_empty());
}
