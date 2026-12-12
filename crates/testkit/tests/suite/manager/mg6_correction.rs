//! MG6·U3 (`plans/MG6_manager_search.md`): "Time on this item was wrong…" on
//! `TestApp::with_manager()` over the fake Manager (book 09D §8, MC-MG13 §2, §4, MC-MG15, D10):
//! when it is offered, the call, its answers, a 5xx retried while the dialog waits, closing the
//! dialog, a correction that wakes Manager. Rows MG6·C11–C14.
use super::mg3_answers::refusal;
use super::mg3_inputs::session;
use super::mg3_sender::launched;
use super::mg4_wake::{STATUS_ROUTE, WAKE_ROUTE, asleep, logged, ready, starting};
use psm_core::{
    events::AppEvent,
    ports::store::Store,
    services::work::{CorrectionState, WorkSettingsPatch},
};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, FakeCall},
};
use serde_json::json;

const MARK: &str = "/api/v1/photography/items/mark-time-inaccurate";

/// S7: a session whose item `PSMT-01` (barcode `PSMA-01`, linked to `itm_1`) has the stored
/// reference `tsp_1`. Returns (session, item).
fn s7(a: &TestApp) -> (i64, i64) {
    let (s, item) = session(a, "PSMT-01", Some("PSMA-01"));
    a.items().link(item, "manager", "itm_1", None).unwrap();
    a.app.store.set_work_ref(item, "tsp_1", 1).unwrap();
    (s, item)
}

fn answered(result: &str, work_ref: &str) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"result": result, "itemId": "itm_1", "photographyRef": work_ref}}),
    )
}

fn marks(a: &TestApp) -> Vec<FakeCall> {
    a.fake_manager().calls_to(MARK)
}

fn changed(a: &TestApp) -> usize {
    a.events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|e| matches!(e, AppEvent::WorkChanged))
        .count()
}

#[test]
fn mg6_c11a_when_it_is_offered() {
    let a = launched();
    let (s, _) = s7(&a);
    let (other, _) = session(&a, "PSMT-02", None);
    assert!(a.app.work.work_item(s).unwrap().correctable);
    assert!(
        !a.app.work.work_item(other).unwrap().correctable,
        "no stored reference"
    );
    a.app
        .work
        .save(WorkSettingsPatch {
            enabled: Some(false),
            ..Default::default()
        })
        .unwrap();
    assert!(
        !a.app.work.work_item(s).unwrap().correctable,
        "the switch off"
    );
}

#[test]
fn mg6_c12a_the_call() {
    let a = launched();
    let (s, _) = s7(&a);
    a.fake_manager()
        .script(MARK, vec![answered("marked", "tsp_1")]);
    a.app.work.correct(s).unwrap();
    let calls = marks(&a);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].method, "POST");
    assert_eq!(calls[0].activity_header.as_deref(), Some("user"));
    assert!(calls[0].key_sent);
    assert_eq!(
        calls[0].body,
        Some(json!({
            "workerId": "wrk-a",
            "item": {"itemId": "itm_1", "articleNumber": "PSMA-01", "sku": "PSMT-01"},
            "photographyRef": "tsp_1",
        }))
    );
}

#[test]
fn mg6_c12b_done() {
    let a = launched();
    let (s, item) = s7(&a);
    a.fake_manager().script(
        MARK,
        vec![
            answered("marked", "tsp_1"),
            answered("already_marked", "tsp_2"),
        ],
    );
    assert_eq!(a.app.work.correct(s).unwrap(), CorrectionState::Done);
    assert_eq!(a.app.work.correct(s).unwrap(), CorrectionState::Done);
    assert_eq!(
        a.app
            .store
            .work_item(item)
            .unwrap()
            .unwrap()
            .work_ref
            .as_deref(),
        Some("tsp_2"),
        "the stored reference after the second"
    );
}

#[test]
fn mg6_c12c_no_time() {
    let a = launched();
    let (s, _) = s7(&a);
    a.fake_manager().script(
        MARK,
        vec![
            refusal(409, "NO_RECORDED_TIME"),
            refusal(409, "NO_PHOTOGRAPHY_TASK"),
        ],
    );
    assert_eq!(a.app.work.correct(s).unwrap(), CorrectionState::NoTime);
    assert_eq!(a.app.work.correct(s).unwrap(), CorrectionState::NoTime);
}

#[test]
fn mg6_c12d_other_answers() {
    for (status, code) in [(422, "INVALID_REQUEST"), (409, "PHOTOGRAPHY_REF_MISMATCH")] {
        let a = launched();
        let (s, _) = s7(&a);
        a.fake_manager().script(MARK, vec![refusal(status, code)]);
        let mut state = None;
        let log = logged(|| state = Some(a.app.work.correct(s).unwrap()));
        assert_eq!(state, Some(CorrectionState::Failed), "{code}");
        assert!(log.contains("work.correction refused="), "logged: {log}");
        for _ in 0..40 {
            a.tick(1_000).unwrap();
        }
        assert_eq!(marks(&a).len(), 1, "no retry after {code}");
    }
}

/// Ticks 1 s at a time for `seconds`; the seconds at which the correction was sent.
fn sent_at(a: &TestApp, seconds: i64) -> Vec<i64> {
    let mut at = vec![];
    for s in 1..=seconds {
        let before = marks(a).len();
        a.tick(1_000).unwrap();
        if marks(a).len() > before {
            at.push(s);
        }
    }
    at
}

#[test]
fn mg6_c13a_a_5xx_is_retried_while_the_dialog_waits() {
    let a = launched();
    let (s, _) = s7(&a);
    let server = || FakeAnswer::Reply(500, json!({"detail": "Internal Server Error"}));
    a.fake_manager()
        .script(MARK, vec![server(), server(), answered("marked", "tsp_1")]);
    assert_eq!(a.app.work.correct(s).unwrap(), CorrectionState::Idle);
    assert_eq!(sent_at(&a, 6), [1, 3], "+1 s, then +2 s");
    let calls = marks(&a);
    assert_eq!(calls.len(), 3);
    assert!(
        calls.iter().all(|c| c.body == calls[0].body),
        "the same bytes"
    );
    assert_eq!(a.app.work.correction_get(s).unwrap(), CorrectionState::Done);
}

#[test]
fn mg6_c13b_the_dialog_closes() {
    let a = launched();
    let (s, _) = s7(&a);
    a.fake_manager().script(
        MARK,
        vec![FakeAnswer::Reply(
            500,
            json!({"detail": "Internal Server Error"}),
        )],
    );
    a.app.work.correct(s).unwrap();
    a.app.work.correction_stop(s).unwrap();
    assert!(sent_at(&a, 40).is_empty(), "no further call");
    assert_eq!(marks(&a).len(), 1);
}

#[test]
fn mg6_c14a_a_correction_wakes_manager() {
    let a = launched();
    let (s, _) = s7(&a);
    a.fake_manager()
        .script(MARK, vec![asleep(), answered("marked", "tsp_1")]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    assert_eq!(
        a.app.work.correct(s).unwrap(),
        CorrectionState::Waking { phase: None }
    );
    a.tick(0).unwrap();
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1);
    let before = changed(&a);
    a.tick(3_000).unwrap();
    let calls = marks(&a);
    assert_eq!(calls.len(), 2, "the same request once after READY");
    assert_eq!(calls[1].body, calls[0].body, "the same bytes");
    assert_eq!(a.app.work.correction_get(s).unwrap(), CorrectionState::Done);
    assert_eq!(changed(&a), before + 1, "one work_changed");
}

#[test]
fn mg6_c14b_it_stops_waiting_when_closed() {
    let a = launched();
    let (s, _) = s7(&a);
    a.fake_manager().script(MARK, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    assert!(matches!(
        a.app.work.correct(s).unwrap(),
        CorrectionState::Waking { .. }
    ));
    a.tick(0).unwrap();
    a.app.work.correction_stop(s).unwrap();
    let log = logged(|| {
        a.tick(3_000).unwrap();
    });
    assert!(log.contains("work.wake end outcome=nobody"), "{log}");
    assert!(a.fake_manager().calls_to(STATUS_ROUTE).is_empty());
    assert_eq!(marks(&a).len(), 1);
}
