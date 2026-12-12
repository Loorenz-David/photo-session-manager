//! MG3·U3 (`plans/MG3_activity_tracker.md`): every answer of 09D §6.4 with its next call (or
//! none) and what the indicator shows; the latches (MC-MG11 §8), the fallbacks (§1), Off answers,
//! accepted task work (MC-MG13 §1–§2), the photographer change pair (§9) and switching off (§1).
//! Rows MG3·C12–C18.
use super::mg3_inputs::{MINUTE, db, publish, report, session};
use super::mg3_sender::{ROUTE_A, heartbeat, launched, sent, sent_since, set, shape};
use psm_core::{
    domain::work::{OffReason, TrackNote, TrackerState, WorkKind},
    services::{items::ItemsService, work::WorkSettingsPatch},
};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, WORKER_A, WORKER_B},
};
use serde_json::{Value as Json, json};
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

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
fn logged(f: impl FnOnce()) -> String {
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

/// This launch's `instanceId` (from its launch `set`).
fn instance(a: &TestApp) -> String {
    sent(a)[0].body["instanceId"].as_str().unwrap().to_owned()
}

/// A 200 activity answer.
fn reply(applied: &str, owner: &str, current: Json, ended: Json) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"applied": applied, "activity": {
            "workerId": WORKER_A, "ownerInstanceId": owner, "lastSequence": null,
            "current": current, "lastHeartbeatAt": null, "heartbeatExpiresAt": null,
            "ended": ended,
        }}}),
    )
}

fn current(kind: &str, session_ref: &str, work_ref: Option<&str>) -> Json {
    json!({"kind": kind, "itemId": "itm_1", "item": {"sku": "PSMT-01"},
        "photographyRef": work_ref, "pauseReasonId": null, "since": "2026-12-11T09:00:00.000Z",
        "sessionRef": session_ref})
}

pub(crate) fn refusal(status: u16, code: &str) -> FakeAnswer {
    FakeAnswer::Reply(
        status,
        json!({"ok": false, "error": format!("{code}: refused")}),
    )
}

fn tracking(sku: &str, kind: WorkKind, note: Option<TrackNote>) -> TrackerState {
    TrackerState::Tracking {
        sku: sku.into(),
        kind,
        note,
    }
}

/// A launched app tracking Task `PSMT-01` (applied): (app, session).
pub(crate) fn tracking_a() -> (TestApp, i64) {
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(0).unwrap();
    assert_eq!(
        a.app.work.state(),
        tracking("PSMT-01", WorkKind::Task, None)
    );
    (a, s7)
}

fn work_item_row(a: &TestApp, item: i64) -> Option<(Option<i64>, Option<i64>, Option<String>)> {
    db(a)
        .query_row(
            "SELECT task_first_at, task_last_at, work_ref FROM work_items WHERE item_id=?1",
            [item],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok()
}

/// Ticks `minutes` minutes, 1 s at a time, with an input every 30 s.
fn busy(a: &TestApp, minutes: i64) {
    for s in 1..=minutes * 60 {
        if s % 30 == 0 {
            a.app.work.input().unwrap();
        }
        a.tick(1_000).unwrap();
    }
}

#[test]
fn mg3_c12a_tracking_is_shown() {
    let (a, s7) = tracking_a();
    publish(&a, s7);
    a.tick(1_000).unwrap();
    assert_eq!(
        a.app.work.state(),
        tracking("PSMT-01", WorkKind::Published, None)
    );
}

#[test]
fn mg3_c12b_stale_ignored_reconciles() {
    // `current` equal to D: no further call.
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    let me = instance(&a);
    a.fake_manager().script(
        ROUTE_A,
        vec![reply(
            "stale_ignored",
            &me,
            current("photography_task", &s7.to_string(), None),
            Json::Null,
        )],
    );
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    let from = sent(&a).len();
    for _ in 0..5 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![set(true, "photography_task", Some("PSMT-01"))]
    );
    // `current` naming another item: one `set` naming D.
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    let me = instance(&a);
    a.fake_manager().script(
        ROUTE_A,
        vec![reply(
            "stale_ignored",
            &me,
            current("photography_task", "999", None),
            Json::Null,
        )],
    );
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    let from = sent(&a).len();
    for _ in 0..5 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![
            set(true, "photography_task", Some("PSMT-01")),
            set(false, "photography_task", Some("PSMT-01")),
        ]
    );
}

#[test]
fn mg3_c13a_connection_lost_resumes() {
    let (a, _) = tracking_a();
    a.fake_manager().end(WORKER_A, "connection_lost");
    let from = sent(&a).len();
    a.tick(60_000).unwrap();
    assert_eq!(a.app.work.state(), TrackerState::Resumed);
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![
            heartbeat("photography_task", Some("PSMT-01")),
            set(false, "photography_task", Some("PSMT-01")),
        ]
    );
    assert_eq!(
        a.app.work.state(),
        tracking("PSMT-01", WorkKind::Task, None)
    );
}

/// Tracking Task `PSMT-01`, then stopped in Manager (`ended` · `changed_in_manager`).
pub(crate) fn stopped_in_manager() -> (TestApp, i64) {
    let (a, s7) = tracking_a();
    a.fake_manager().end(WORKER_A, "changed_in_manager");
    a.tick(60_000).unwrap();
    assert_eq!(a.app.work.state(), TrackerState::StoppedInManager);
    (a, s7)
}

#[test]
fn mg3_c13b_changed_in_manager_holds() {
    let (a, s7) = stopped_in_manager();
    let from = sent(&a).len();
    // 10 minutes of work, an idle pause and its end, a publish commit.
    for _ in 0..10 {
        a.app.work.input().unwrap();
        a.tick(MINUTE).unwrap();
    }
    a.app.work.idle_now().unwrap();
    a.tick(1_000).unwrap();
    a.app.work.input().unwrap();
    a.tick(1_000).unwrap();
    publish(&a, s7);
    a.tick(1_000).unwrap();
    assert_eq!(
        sent_since(&a, from),
        vec![],
        "nothing leaves under the latch"
    );
    assert_eq!(a.app.work.state(), TrackerState::StoppedInManager);
}

#[test]
fn mg3_c13c_continue_clears_it() {
    let (a, _) = stopped_in_manager();
    let from = sent(&a).len();
    a.app.work.continue_here().unwrap();
    a.tick(0).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![set(true, "photography_task", Some("PSMT-01"))]
    );
    assert_eq!(
        a.app.work.state(),
        tracking("PSMT-01", WorkKind::Task, None)
    );
}

#[test]
fn mg3_c13d_completed_elsewhere_switches_to_published_item_work() {
    let a = launched();
    let (s7, item) = session(&a, "PSMT-01", Some("PSMA-01"));
    a.items().link(item, "manager", "itm_1", None).unwrap();
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(0).unwrap();
    a.fake_manager().end(WORKER_A, "completed");
    let from = sent(&a).len();
    a.tick(60_000).unwrap();
    a.tick(1_000).unwrap();
    let calls = sent_since(&a, from);
    assert_eq!(
        shape(&calls),
        vec![
            heartbeat("photography_task", Some("PSMT-01")),
            set(false, "non_task", Some("PSMT-01")),
        ]
    );
    assert_eq!(
        calls[1].body["activity"]["item"],
        json!({"itemId": "itm_1", "articleNumber": "PSMA-01", "sku": "PSMT-01"})
    );
}

#[test]
fn mg3_c14a_superseded_holds() {
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    a.fake_manager()
        .script(ROUTE_A, vec![refusal(409, "INSTANCE_SUPERSEDED")]);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(0).unwrap();
    assert_eq!(a.app.work.state(), TrackerState::Superseded);
    let from = sent(&a).len();
    busy(&a, 5);
    assert_eq!(sent_since(&a, from), vec![]);
}

#[test]
fn mg3_c14b_what_clears_superseded() {
    type Case = (&'static str, fn(&TestApp, i64), bool);
    let cases: [Case; 4] = [
        (
            "track here",
            |a, _| a.app.work.continue_here().unwrap(),
            true,
        ),
        ("target B", |a, b| report(a, Some(b)), true),
        (
            "photographer",
            |a, _| {
                a.app.work.photographer(Some(WORKER_B.into())).unwrap();
            },
            true,
        ),
        (
            "leaving idle",
            |a, _| {
                a.app.work.idle_now().unwrap();
                a.tick(1_000).unwrap();
                a.app.work.input().unwrap();
            },
            false,
        ),
    ];
    for (case, act, clears) in cases {
        let a = launched();
        let (s7, _) = session(&a, "PSMT-01", None);
        let (s8, _) = session(&a, "PSMT-02", None);
        a.fake_manager()
            .script(ROUTE_A, vec![refusal(409, "INSTANCE_SUPERSEDED")]);
        a.app.work.input().unwrap();
        report(&a, Some(s7));
        a.tick(0).unwrap();
        assert_eq!(a.app.work.state(), TrackerState::Superseded, "{case}");
        let from = sent(&a).len();
        act(&a, s8);
        for _ in 0..3 {
            a.tick(1_000).unwrap();
        }
        let calls = sent_since(&a, from);
        if clears {
            assert_eq!(calls.len(), 1, "{case}");
            assert!(calls[0].take_over && calls[0].intent == "set", "{case}");
        } else {
            assert_eq!(calls, vec![], "{case}");
        }
    }
}

#[test]
fn mg3_c15a_no_task_falls_back_to_published_item_work() {
    // PSMT-04 has no Photography task in the fake (409); PSMT-01 answered 404 ITEM_NOT_FOUND.
    for (sku, barcode, link, scripted) in [
        ("PSMT-04", "PSMA-04", "itm_4", None),
        (
            "PSMT-01",
            "PSMA-01",
            "itm_1",
            Some(refusal(404, "ITEM_NOT_FOUND")),
        ),
    ] {
        let a = launched();
        let (s, item) = session(&a, sku, Some(barcode));
        a.items().link(item, "manager", link, None).unwrap();
        if let Some(answer) = scripted {
            a.fake_manager().script(ROUTE_A, vec![answer]);
        }
        a.app.work.input().unwrap();
        report(&a, Some(s));
        let from = sent(&a).len();
        a.tick(0).unwrap();
        a.tick(1_000).unwrap();
        let calls = sent_since(&a, from);
        assert_eq!(
            shape(&calls),
            vec![
                set(true, "photography_task", Some(sku)),
                set(true, "non_task", Some(sku)),
            ],
            "{sku}"
        );
        assert_eq!(calls[1].sequence, calls[0].sequence + 1);
        assert_eq!(
            calls[1].body["activity"],
            json!({"kind": "non_task", "pauseReasonId": "rsn-photos",
                "item": {"itemId": link, "articleNumber": barcode, "sku": sku}})
        );
        assert_eq!(
            a.app.work.state(),
            tracking(sku, WorkKind::Published, Some(TrackNote::NoTask)),
            "{sku}"
        );
    }
}

#[test]
fn mg3_c15b_cannot_tell_which_item() {
    for code in ["ITEM_REF_CONFLICT", "ITEM_AMBIGUOUS"] {
        let a = launched();
        let (s, item) = session(&a, "PSMT-02", Some("PSMA-02"));
        a.fake_manager().script(ROUTE_A, vec![refusal(409, code)]);
        a.app.work.input().unwrap();
        report(&a, Some(s));
        let from = sent(&a).len();
        let log = logged(|| {
            a.tick(0).unwrap();
            a.tick(1_000).unwrap();
        });
        let calls = sent_since(&a, from);
        assert_eq!(calls.len(), 2, "{code}");
        assert!(calls[1].take_over, "{code}");
        assert_eq!(
            calls[1].body["activity"],
            json!({"kind": "non_task", "pauseReasonId": "rsn-photos",
                "description": "photographing PSMA-02"}),
            "{code}"
        );
        assert_eq!(
            a.app.work.state(),
            tracking("PSMT-02", WorkKind::Published, Some(TrackNote::CannotTell)),
            "{code}"
        );
        assert!(
            log.contains(&format!("work.item_unclear item_id={item}")),
            "{code}: {log}"
        );
    }
}

#[test]
fn mg3_c15c_the_fallback_is_forgotten() {
    // A SKU edit changes the item reference.
    let a = launched();
    let (s, item) = session(&a, "PSMT-04", None);
    a.app.work.input().unwrap();
    report(&a, Some(s));
    a.tick(0).unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent(&a)).last().cloned(),
        Some(set(true, "non_task", Some("PSMT-04")))
    );
    ItemsService::new(a.store(), a.clock.as_ref())
        .update_identity(item, Some("PSMT-44"), None)
        .unwrap();
    let from = sent(&a).len();
    a.tick(0).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![set(false, "photography_task", Some("PSMT-44"))],
        "SKU edit"
    );
    // A restart.
    let mut a = launched();
    let (s, _) = session(&a, "PSMT-04", None);
    a.app.work.input().unwrap();
    report(&a, Some(s));
    a.tick(0).unwrap();
    a.tick(1_000).unwrap();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    a.app.work.input().unwrap();
    report(&a, Some(s));
    let from = sent(&a).len();
    a.tick(0).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from))[0],
        set(true, "photography_task", Some("PSMT-04")),
        "restart"
    );
}

#[test]
fn mg3_c16a_a_refused_key_turns_tracking_off_until_a_save() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.fake_manager().script(
        ROUTE_A,
        vec![FakeAnswer::Reply(
            401,
            json!({"ok": false, "error": "Unauthorized."}),
        )],
    );
    a.app.work.input().unwrap();
    let from = sent(&a).len();
    let log = logged(|| {
        report(&a, Some(sa));
        a.tick(0).unwrap();
        for target in [sb, sa, sb] {
            report(&a, Some(target));
            a.tick(1_000).unwrap();
        }
    });
    assert_eq!(a.app.work.state(), TrackerState::Off(OffReason::KeyRefused));
    assert_eq!(sent_since(&a, from).len(), 1, "no call after the refusal");
    assert_eq!(
        log.matches("work.off reason=key_refused").count(),
        1,
        "{log}"
    );
    a.app
        .work
        .save(WorkSettingsPatch {
            idle_minutes: Some(10),
            ..Default::default()
        })
        .unwrap();
    report(&a, Some(sa));
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from + 1)),
        vec![set(true, "photography_task", Some("PSMT-01"))]
    );
}

#[test]
fn mg3_c16b_worker_and_request_refusals() {
    for (status, code, reason) in [
        (404, "WORKER_NOT_FOUND", OffReason::WorkerRefused),
        (422, "WORKER_NOT_PHOTOGRAPHER", OffReason::WorkerRefused),
        (422, "PAUSE_REASON_INVALID", OffReason::ReasonRefused),
        (422, "INVALID_REQUEST", OffReason::InvalidRequest),
    ] {
        let a = launched();
        let (s7, _) = session(&a, "PSMT-01", None);
        a.fake_manager()
            .script(ROUTE_A, vec![refusal(status, code)]);
        a.app.work.input().unwrap();
        report(&a, Some(s7));
        let log = logged(|| {
            a.tick(0).unwrap();
        });
        assert_eq!(a.app.work.state(), TrackerState::Off(reason), "{code}");
        if reason == OffReason::InvalidRequest {
            let line = log
                .lines()
                .find(|l| l.contains("work.request_shape"))
                .unwrap_or_else(|| panic!("{log}"));
            assert!(
                !line.contains("PSMT-01") && !line.contains(WORKER_A),
                "{line}"
            );
            assert!(
                line.contains("sequence") && line.contains("activity"),
                "{line}"
            );
        }
    }
}

#[test]
fn mg3_c16c_not_deployed_waits_for_the_next_change() {
    let a = launched();
    let (sa, _) = session(&a, "PSMT-01", None);
    let (sb, _) = session(&a, "PSMT-02", None);
    a.fake_manager().script(
        ROUTE_A,
        vec![FakeAnswer::Reply(404, json!({"detail": "Not Found"}))],
    );
    a.app.work.input().unwrap();
    report(&a, Some(sa));
    a.tick(0).unwrap();
    assert_eq!(a.app.work.state(), TrackerState::NotReady);
    let from = sent(&a).len();
    busy(&a, 5);
    assert_eq!(sent_since(&a, from), vec![], "no call during the 5 minutes");
    report(&a, Some(sb));
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![set(true, "photography_task", Some("PSMT-02"))]
    );
}

#[test]
fn mg3_c17a_accepted_task_work_is_recorded() {
    let mut a = launched();
    let (s7, item) = session(&a, "PSMT-01", None);
    let me = instance(&a);
    let accepted = |applied: &str| {
        reply(
            applied,
            &me,
            current("photography_task", &s7.to_string(), Some("tsp_1")),
            Json::Null,
        )
    };
    a.fake_manager()
        .script(ROUTE_A, vec![accepted("started"), accepted("unchanged")]);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    let first = {
        a.tick(0).unwrap();
        psm_core::ports::clock::Clock::now_ms(a.clock.as_ref())
    };
    a.tick(60_000).unwrap();
    let last = psm_core::ports::clock::Clock::now_ms(a.clock.as_ref());
    assert_eq!(
        shape(&sent(&a))[1..],
        [
            set(true, "photography_task", Some("PSMT-01")),
            heartbeat("photography_task", Some("PSMT-01")),
        ]
    );
    let row = Some((Some(first), Some(last), Some("tsp_1".to_owned())));
    assert_eq!(work_item_row(&a, item), row);
    a.kill_and_restart().unwrap();
    assert_eq!(work_item_row(&a, item), row, "survives a restart");
}

#[test]
fn mg3_c17b_what_records_nothing() {
    type Case = (&'static str, fn(&str, i64) -> FakeAnswer);
    let cases: [Case; 4] = [
        ("another instance", |_, s| {
            reply(
                "started",
                "psm-another",
                current("photography_task", &s.to_string(), Some("tsp_1")),
                Json::Null,
            )
        }),
        ("another session", |me, _| {
            reply(
                "started",
                me,
                current("photography_task", "9", Some("tsp_1")),
                Json::Null,
            )
        }),
        ("published-item work", |me, s| {
            reply(
                "started",
                me,
                current("non_task", &s.to_string(), None),
                Json::Null,
            )
        }),
        ("a 409", |_, _| refusal(409, "NO_PHOTOGRAPHY_TASK")),
    ];
    for (case, answer) in cases {
        let a = launched();
        let (s7, item) = session(&a, "PSMT-01", None);
        let me = instance(&a);
        a.fake_manager().script(ROUTE_A, vec![answer(&me, s7)]);
        a.app.work.input().unwrap();
        report(&a, Some(s7));
        a.tick(0).unwrap();
        assert_eq!(work_item_row(&a, item), None, "{case}");
    }
}

#[test]
fn mg3_c18a_the_photographer_change_pair() {
    let (a, _) = tracking_a();
    let from = sent(&a).len();
    a.app.work.photographer(Some(WORKER_B.into())).unwrap();
    a.tick(0).unwrap();
    a.tick(1_000).unwrap();
    a.tick(60_000).unwrap();
    a.tick(60_000).unwrap();
    let calls = sent_since(&a, from);
    type Shape = (String, bool, String, Option<String>);
    let who: Vec<(&str, Shape)> = calls
        .iter()
        .zip(shape(&calls))
        .map(|(c, s)| (c.worker.as_str(), s))
        .collect();
    assert_eq!(
        who,
        vec![
            (WORKER_A, set(true, "null", None)),
            (WORKER_B, set(true, "photography_task", Some("PSMT-01"))),
            (WORKER_B, heartbeat("photography_task", Some("PSMT-01"))),
            (WORKER_B, heartbeat("photography_task", Some("PSMT-01"))),
        ]
    );
}

#[test]
fn mg3_c18b_nothing_reported_before() {
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    // Idle since the launch: nothing was ever reported for wrk-a.
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    let from = sent(&a).len();
    a.app.work.photographer(Some(WORKER_B.into())).unwrap();
    a.tick(0).unwrap();
    a.app.work.input().unwrap();
    a.tick(1_000).unwrap();
    let calls = sent_since(&a, from);
    assert!(!calls.is_empty());
    assert!(calls.iter().all(|c| c.worker == WORKER_B), "{calls:?}");
}

#[test]
fn mg3_c18c_switching_off() {
    let (a, _) = tracking_a();
    let from = sent(&a).len();
    a.app
        .work
        .save(WorkSettingsPatch {
            enabled: Some(false),
            ..Default::default()
        })
        .unwrap();
    busy(&a, 5);
    let calls = sent_since(&a, from);
    assert_eq!(shape(&calls), vec![set(true, "null", None)]);
    assert_eq!(calls[0].worker, WORKER_A);
}
