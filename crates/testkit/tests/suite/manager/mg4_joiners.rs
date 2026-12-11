//! MG4·U2 (`plans/MG4_wake_flow.md`): who joins the wake flow and what happens to them (MC-MG15
//! §1–§4, WJ.4, WJ.5): the re-send after `READY`, one flow for many, a newer `set` replacing a
//! waiting one, `stale_ignored`, leaving, closing Test connection's page, switching off, the
//! heartbeat's rhythm, the calls that never wake, Test connection waking, the headers of a day
//! and the quiet hour (wake §5). Rows MG4·C7–C13.
use super::mg3_inputs::{configured, report, session};
use super::mg3_sender::{ROUTE_A, launched, sent, sent_since};
use super::mg4_wake::{
    STATUS_ROUTE, WAKE_ROUTE, asleep, assert_wake_calls_clean, busy_timeline, failed, label,
    logged, on_screen, ready, starting, state, timeline, wake_calls,
};
use psm_core::{
    domain::work::{TrackerState, WorkKind},
    services::work::{Connection, TestResult, WorkSettingsPatch},
};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, MANAGER_KEY, SERVER, WAKE, WORKER_A},
};
use serde_json::{Value as Json, json};

const WORKERS: &str = "/api/v1/photography/workers";
const REASONS: &str = "/api/v1/photography/pause-reasons";

fn labels(calls: &[(i64, String)]) -> Vec<&str> {
    calls.iter().map(|(_, l)| l.as_str()).collect()
}

fn at(calls: &[(i64, String)], what: &str) -> Vec<i64> {
    calls
        .iter()
        .filter(|(_, l)| l == what)
        .map(|(s, _)| *s)
        .collect()
}

/// This launch's `instanceId` (from its launch `set`).
fn instance(a: &TestApp) -> String {
    sent(a)[0].body["instanceId"].as_str().unwrap().to_owned()
}

/// A 200 activity answer owned by `owner`.
fn answer(applied: &str, owner: &str, current: Json) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"applied": applied, "activity": {
            "workerId": WORKER_A, "ownerInstanceId": owner, "lastSequence": null,
            "current": current, "lastHeartbeatAt": null, "heartbeatExpiresAt": null,
            "ended": null,
        }}}),
    )
}

fn heartbeats(a: &TestApp) -> usize {
    sent(a).iter().filter(|s| s.intent == "heartbeat").count()
}

fn tracking(sku: &str) -> TrackerState {
    TrackerState::Tracking {
        sku: sku.into(),
        kind: WorkKind::Task,
        note: None,
    }
}

#[test]
fn mg4_c7a_after_ready_one_502() {
    let a = launched();
    let from = sent(&a).len();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep(), asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let calls = timeline(&a, 0, 10);
    assert_eq!(at(&calls, "set"), [0, 3, 6], "re-sent 3 s after the 502");
    let sets = sent_since(&a, from);
    assert!(
        sets.iter().all(|s| s.body == sets[0].body),
        "the same bytes"
    );
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1);
    assert_eq!(state(&a), tracking("PSMT-01"));
}

#[test]
fn mg4_c7b_after_ready_still_502() {
    let a = launched();
    let from = sent(&a).len();
    on_screen(&a, "PSMT-01");
    // The first `set`, the 4 re-sends after `READY`, then two retries of MC-MG11 §6.
    a.fake_manager()
        .script(ROUTE_A, (0..7).map(|_| asleep()).collect());
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let calls = busy_timeline(&a, 0, 30);
    assert_eq!(
        at(&calls, "set"),
        [0, 3, 6, 9, 12, 13, 15, 19],
        "READY at 3: re-sent, then 3 more 3 s apart; then 1 s, 2 s, 4 s"
    );
    let sets = sent_since(&a, from);
    assert!(
        sets.iter().all(|s| s.body == sets[0].body),
        "the same bytes"
    );
    assert_eq!(
        a.fake_manager().calls_to(WAKE_ROUTE).len(),
        1,
        "no new wake"
    );
    assert_eq!(state(&a), tracking("PSMT-01"));
}

#[test]
fn mg4_c8a_one_flow_for_many() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    for _ in 0..59 {
        a.app.work.input().unwrap();
        a.tick(1_000).unwrap();
    }
    let failed_heartbeats = heartbeats(&a);
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(
        WORKERS,
        vec![FakeAnswer::Raw(503, b"<html>asleep</html>".to_vec())],
    );
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    a.app.work.input().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(
        heartbeats(&a),
        failed_heartbeats + 1,
        "the heartbeat at 60 s, answered 503"
    );
    let test = a.app.work.test().unwrap();
    assert_eq!(test.result, TestResult::Waking, "returned at once");
    let hb = sent(&a).last().cloned().unwrap();
    let calls = busy_timeline(&a, 1_000, 62);
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1, "one flow");
    let after: Vec<&(i64, String)> = calls.iter().filter(|(s, _)| *s >= 2).collect();
    assert_eq!(
        after
            .iter()
            .filter(|(_, l)| l == "workers")
            .map(|(s, _)| *s)
            .collect::<Vec<_>>(),
        [2],
        "the Test call once, after READY"
    );
    assert_eq!(
        after
            .iter()
            .filter(|(_, l)| l == "heartbeat")
            .map(|(s, _)| *s)
            .collect::<Vec<_>>(),
        [59],
        "one heartbeat after READY, on its rhythm (60 s after the failed one)"
    );
    let next = sent(&a).last().cloned().unwrap();
    assert_eq!(next.body["activity"], hb.body["activity"]);
    assert_eq!(
        a.app.work.settings().unwrap().status.connection,
        Connection::Connected
    );
}

#[test]
fn mg4_c8b_a_newer_set_replaces_the_waiting_one() {
    let a = launched();
    let from = sent(&a).len();
    on_screen(&a, "PSMT-01");
    let (s2, _) = session(&a, "PSMT-02", None);
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, vec![starting(3), ready()]);
    a.tick(0).unwrap();
    report(&a, Some(s2));
    busy_timeline(&a, 1_000, 10);
    let sets = sent_since(&a, from);
    assert_eq!(sets.len(), 2, "{sets:?}");
    assert_eq!(sets[0].sku.as_deref(), Some("PSMT-01"));
    assert_eq!(
        (sets[1].sku.as_deref(), sets[1].sequence, sets[1].take_over),
        (Some("PSMT-02"), sets[0].sequence + 1, true),
        "only B's set after READY, a new sequence"
    );
    assert_eq!(state(&a), tracking("PSMT-02"));
}

#[test]
fn mg4_c8c_stale_ignored_after_ready() {
    let a = launched();
    let owner = instance(&a);
    let s1 = on_screen(&a, "PSMT-01");
    let current = json!({"kind": "photography_task", "itemId": "itm_1",
        "item": {"sku": "PSMT-01"}, "photographyRef": null, "pauseReasonId": null,
        "since": "2026-12-11T09:00:00.000Z", "sessionRef": s1.to_string()});
    a.fake_manager().script(
        ROUTE_A,
        vec![asleep(), answer("stale_ignored", &owner, current)],
    );
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let calls = busy_timeline(&a, 0, 50);
    assert_eq!(at(&calls, "set"), [0, 3], "success: no further set");
    assert_eq!(state(&a), tracking("PSMT-01"));
}

#[test]
fn mg4_c9a_leaving_the_session_ends_the_flow() {
    let a = launched();
    let from = sent(&a).len();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, (0..30).map(|_| starting(3)).collect());
    let mut calls = vec![];
    let logs = logged(|| {
        a.tick(0).unwrap();
        report(&a, None);
        calls = busy_timeline(&a, 1_000, 90);
    });
    assert!(logs.contains("work.wake end outcome=nobody"), "{logs}");
    assert!(
        calls.is_empty(),
        "no set nothing, no status call: {calls:?}"
    );
    assert_eq!(sent_since(&a, from).len(), 1, "A's set only");
    assert_eq!(state(&a), TrackerState::Idle, "applied = null");
}

#[test]
fn mg4_c9b_test_connections_page_closes() {
    let a = launched();
    a.fake_manager().script(WORKERS, vec![FakeAnswer::Hang]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    assert_eq!(a.app.work.test().unwrap().result, TestResult::Waking);
    let mut calls = vec![];
    let logs = logged(|| {
        a.tick(0).unwrap();
        a.app.work.test_stop().unwrap();
        calls = timeline(&a, 1_000, 30);
    });
    assert!(logs.contains("work.wake end outcome=nobody"), "{logs}");
    assert!(calls.is_empty(), "{calls:?}");
    assert_eq!(wake_calls(&a).len(), 1, "the first wake only");
}

#[test]
fn mg4_c9c_switching_off_ends_it() {
    let a = launched();
    let from = sent(&a).len();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, (0..30).map(|_| starting(3)).collect());
    let mut calls = vec![];
    let logs = logged(|| {
        a.tick(0).unwrap();
        a.app
            .work
            .save(WorkSettingsPatch {
                enabled: Some(false),
                ..Default::default()
            })
            .unwrap();
        calls = timeline(&a, 1_000, 30);
    });
    assert!(logs.contains("work.wake end outcome=nobody"), "{logs}");
    assert_eq!(logs.matches("work.wake start").count(), 1);
    assert!(
        calls.is_empty(),
        "the switch-off set nothing does not join: {calls:?}"
    );
    assert_eq!(sent_since(&a, from).len(), 1);
}

#[test]
fn mg4_c10a_a_heartbeat_waits_without_being_re_sent() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let mut calls = busy_timeline(&a, 0, 59);
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    calls.extend(
        busy_timeline(&a, 1_000, 65)
            .into_iter()
            .map(|(s, l)| (s + 60, l)),
    );
    assert_eq!(at(&calls, "heartbeat"), [60, 120]);
    assert_eq!(at(&calls, "status"), [63], "READY at 63: no heartbeat then");
}

#[test]
fn mg4_c10b_no_heartbeat_while_a_flow_runs() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    let (s2, _) = session(&a, "PSMT-02", None);
    report(&a, Some(s2));
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, (0..100).map(|_| starting(3)).collect());
    let before = heartbeats(&a);
    let calls = busy_timeline(&a, 1_000, 180);
    assert_eq!(labels(&calls)[..2], ["set", "wake"]);
    assert_eq!(heartbeats(&a), before, "zero heartbeats during the flow");
    assert!(matches!(state(&a), TrackerState::Waking { .. }));
}

/// No call reached the wake address.
fn never_woke(a: &TestApp) {
    for _ in 0..30 {
        a.tick(1_000).unwrap();
    }
    assert!(
        a.fake_manager()
            .calls()
            .iter()
            .all(|c| c.host != "wake.test"),
        "{:?}",
        a.fake_manager().calls()
    );
}

#[test]
fn mg4_c11a_non_joiners_never_wake() {
    let asleep_503 = || FakeAnswer::Reply(503, json!({"detail": "Service Unavailable"}));
    // The launch `GET`.
    let a = configured();
    a.fake_manager().script(ROUTE_A, vec![asleep_503()]);
    a.tick(5_000).unwrap();
    assert_eq!(a.fake_manager().calls_to(ROUTE_A).len(), 1);
    never_woke(&a);
    // The launch `set`.
    let a = configured();
    let read = json!({"ok": true, "data": {"activity": a.fake_manager().activity(WORKER_A)}});
    a.fake_manager()
        .script(ROUTE_A, vec![FakeAnswer::Reply(200, read), asleep_503()]);
    a.tick(5_000).unwrap();
    assert_eq!(sent(&a).len(), 1, "the launch set, answered 503");
    never_woke(&a);
    // The quit `set`.
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    a.fake_manager().script(ROUTE_A, vec![asleep_503()]);
    a.app.work.quit(2_000);
    assert_eq!(sent(&a).last().unwrap().kind, "null", "the quit set");
    never_woke(&a);
    // Settings' two lists.
    let a = launched();
    a.fake_manager().script(WORKERS, vec![asleep_503()]);
    a.fake_manager().script(REASONS, vec![asleep_503()]);
    assert!(a.app.work.workers().is_err());
    assert!(a.app.work.pause_reasons(WORKER_A).is_err());
    never_woke(&a);
}

#[test]
fn mg4_c11b_non_asleep_answers_never_wake() {
    for answer in [
        FakeAnswer::Reply(401, json!({"ok": false, "error": "Unauthorized."})),
        FakeAnswer::Reply(404, json!({"detail": "Not Found"})),
        FakeAnswer::Reply(
            409,
            json!({"ok": false, "error": "INSTANCE_SUPERSEDED: another instance"}),
        ),
        FakeAnswer::Reply(
            422,
            json!({"ok": false, "error": "INVALID_REQUEST: bad field"}),
        ),
    ] {
        let a = launched();
        let from = sent(&a).len();
        on_screen(&a, "PSMT-01");
        a.fake_manager().script(ROUTE_A, vec![answer]);
        a.tick(0).unwrap();
        assert_eq!(sent_since(&a, from).len(), 1);
        never_woke(&a);
    }
}

/// `with_manager()` with the key and the fake's addresses saved (tracking off).
fn keyed() -> TestApp {
    let a = TestApp::with_manager().unwrap();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            server: Some(SERVER.into()),
            wake_server: Some(WAKE.into()),
            ..Default::default()
        })
        .unwrap();
    a
}

#[test]
fn mg4_c12a_test_connection_wakes() {
    let a = keyed();
    a.fake_manager().script(WORKERS, vec![FakeAnswer::Hang]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let test = a.app.work.test().unwrap();
    assert_eq!((test.result, test.detail), (TestResult::Waking, None));
    assert_eq!(
        a.app.work.settings().unwrap().status.connection,
        Connection::Waking
    );
    let calls = timeline(&a, 0, 5);
    assert_eq!(labels(&calls), ["wake", "status", "workers"]);
    assert_eq!(
        a.app.work.settings().unwrap().status.connection,
        Connection::Connected
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c12b_barred_after_failed() {
    let a = keyed();
    a.fake_manager().script(WORKERS, vec![FakeAnswer::Hang]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![failed(false)]);
    assert_eq!(a.app.work.test().unwrap().result, TestResult::Waking);
    timeline(&a, 0, 5);
    let woke = wake_calls(&a).len();
    a.fake_manager().script(
        WORKERS,
        vec![FakeAnswer::Raw(503, b"<html>asleep</html>".to_vec())],
    );
    let test = a.app.work.test().unwrap();
    assert_eq!(
        (test.result, test.detail.as_deref()),
        (TestResult::Network, Some("Manager couldn't start"))
    );
    timeline(&a, 1_000, 20);
    assert_eq!(wake_calls(&a).len(), woke, "no new flow");
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.app.work.wake_retry().unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(wake_calls(&a).len(), woke + 1, "Try again wakes");
}

#[test]
fn mg4_c13a_headers_over_a_session() {
    let a = launched();
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    let (s2, _) = session(&a, "PSMT-02", None);
    report(&a, Some(s2));
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    busy_timeline(&a, 1_000, 70);
    report(&a, None);
    a.tick(1_000).unwrap();
    a.app.work.test().unwrap();
    a.app.work.workers().unwrap();
    a.app.work.pause_reasons(WORKER_A).unwrap();
    let calls = a.fake_manager().calls();
    let words: Vec<String> = calls.iter().map(label).collect();
    for needed in [
        "get",
        "set",
        "heartbeat",
        "wake",
        "status",
        "workers",
        "reasons",
    ] {
        assert!(words.iter().any(|w| w == needed), "{needed} in the day");
    }
    let headers: Vec<(String, Option<&str>)> = calls
        .iter()
        .map(|c| (label(c), c.activity_header.as_deref()))
        .collect();
    for (word, header) in &headers {
        let expected = match word.as_str() {
            "get" | "set" | "heartbeat" | "reasons" => Some("user"),
            "wake" | "status" => None,
            _ => continue,
        };
        assert_eq!(*header, expected, "{word}");
    }
    let workers: Vec<Option<&str>> = headers
        .iter()
        .filter(|(w, _)| w == "workers")
        .map(|(_, h)| *h)
        .collect();
    assert_eq!(
        workers,
        [Some("background"), Some("user")],
        "Test connection, then the list"
    );
    assert_wake_calls_clean(&a);
}

#[test]
fn mg4_c13b_the_quiet_hour() {
    let a = launched();
    let owner = instance(&a);
    on_screen(&a, "PSMT-01");
    a.tick(0).unwrap();
    a.fake_manager()
        .script(ROUTE_A, vec![answer("paused", &owner, Json::Null)]);
    report(&a, None);
    a.tick(1_000).unwrap();
    assert_eq!(sent(&a).last().unwrap().kind, "null", "the set nothing");
    let before = a.fake_manager().calls().len();
    for _ in 0..60 * 60 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        a.fake_manager().calls().len(),
        before,
        "zero calls in an hour"
    );
}
