//! MG7·U3 (`plans/MG7_completion_outbox.md`): the outbox when Manager sleeps and over the
//! app's life (book 09D §7; MC-MG12 §6, §7, §9; master plan §5 ST.3, TK.2, WJ.3; D9) on
//! `TestApp::with_manager()`: an asleep answer at night waits for Stockholm's always-awake hours
//! (`chrono-tz`, set by moving `ManualClock` to UTC instants) or Manager's next answer or a wake's
//! `READY`; inside the hours the backoff; no key idles; restarts and network losses; retention;
//! deleting a session keeps what is owed; the Health item; the outbox lane. Rows MG7·C14–C20.
use super::mg3_inputs::{db, report};
use super::mg3_sender::ROUTE_A;
use super::mg4_wake::{STATUS_ROUTE, WAKE_ROUTE, asleep, ready, starting, wake_calls};
use super::mg7_row::rows;
use super::mg7_sender::{
    COMPLETE, INSIDE, NewRow, SECOND, app, at, completed, completions, insert, outbox,
    outbox_calls, row, row_for,
};
use psm_core::{
    ports::{clock::Clock, store::Store},
    services::work::{WorkSettingsPatch, outbox::HEALTH_HELD},
};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, MANAGER_KEY},
};
use serde_json::json;
use std::time::{Duration, Instant};

const DAY: i64 = 86_400_000;

fn gateway_timeout() -> FakeAnswer {
    FakeAnswer::Raw(504, b"<html>Gateway Time-out</html>".to_vec())
}

/// The epoch ms of `rfc3339`.
fn ms(rfc3339: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(rfc3339)
        .unwrap()
        .timestamp_millis()
}

/// The activity lane's turn (the launch reconciliation on its first turn).
fn activity(a: &TestApp) {
    a.app.work.tick().unwrap();
}

/// A configured app at `when` (UTC), launched (its reconciliation answered), with one pending
/// row of `PSMT-01` whose completion is answered asleep (504) at that instant.
fn asleep_at(when: &str) -> (TestApp, i64) {
    let a = app();
    at(&a, when);
    activity(&a);
    let id = insert(&a, row_for(&a, "PSMT-01"));
    a.fake_manager().script(COMPLETE, vec![gateway_timeout()]);
    outbox(&a);
    assert_eq!(outbox_calls(&a), ["status PSMT-01", "complete PSMT-01"]);
    (a, id)
}

// ---------------------------------------------------------------------------------------------
// MG7·C14 asleep: the morning, another answer, a wake's READY; inside the hours the backoff

#[test]
fn mg7_c14a_asleep_at_night_waits_for_the_morning() {
    // Tue 2026-12-15 22:00 UTC = 23:00 in Stockholm.
    let (a, id) = asleep_at("2026-12-15T22:00:00Z");
    let calls = a.fake_manager().calls().len();
    let morning = ms("2026-12-16T06:00:00Z");
    while a.clock.now_ms() < morning - SECOND {
        a.clock.advance(SECOND);
        outbox(&a);
    }
    assert_eq!(a.clock.now_ms(), ms("2026-12-16T05:59:59Z"));
    assert_eq!(a.fake_manager().calls().len(), calls, "no call all night");
    a.clock.advance(SECOND);
    outbox(&a);
    assert_eq!(
        outbox_calls(&a)[2..],
        ["status PSMT-01", "complete PSMT-01"],
        "07:00 in Stockholm: attempted"
    );
    assert_eq!(row(&a, id).state, "final");
}

#[test]
fn mg7_c14b_another_answer_releases_it() {
    let (a, id) = asleep_at("2026-12-15T22:00:00Z");
    let (s, _) = super::mg3_inputs::session(&a, "PSMT-02", None);
    at(&a, "2026-12-15T22:29:59Z");
    outbox(&a);
    assert_eq!(outbox_calls(&a).len(), 2, "still waiting");
    // 23:30 in Stockholm: an activity `set` answered 200.
    at(&a, "2026-12-15T22:30:00Z");
    let sets = a.fake_manager().calls_to(ROUTE_A).len();
    a.app.work.input().unwrap();
    report(&a, Some(s));
    activity(&a);
    assert_eq!(
        a.fake_manager().calls_to(ROUTE_A).len(),
        sets + 1,
        "the set"
    );
    outbox(&a);
    assert_eq!(
        outbox_calls(&a)[2..],
        ["status PSMT-01", "complete PSMT-01"]
    );
    assert_eq!(row(&a, id).state, "final");
}

#[test]
fn mg7_c14c_a_wakes_ready_releases_it() {
    let (a, id) = asleep_at("2026-12-15T22:00:00Z");
    let (s, _) = super::mg3_inputs::session(&a, "PSMT-02", None);
    at(&a, "2026-12-15T22:30:00Z");
    // The photographer's `set` finds Manager asleep (and so does each re-send after READY).
    a.fake_manager()
        .script(ROUTE_A, (0..6).map(|_| asleep()).collect());
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    a.app.work.input().unwrap();
    report(&a, Some(s));
    activity(&a);
    assert_eq!(wake_calls(&a).len(), 1, "the set started a wake");
    outbox(&a);
    assert_eq!(
        outbox_calls(&a).len(),
        2,
        "still waiting while Manager starts"
    );
    a.clock.advance(3 * SECOND);
    activity(&a);
    assert_eq!(wake_calls(&a).len(), 2, "READY");
    outbox(&a);
    assert_eq!(
        outbox_calls(&a)[2..],
        ["status PSMT-01", "complete PSMT-01"],
        "attempted after READY"
    );
    assert_eq!(row(&a, id).state, "final");
    assert_eq!(wake_calls(&a).len(), 2, "the outbox never joined");
}

#[test]
fn mg7_c14d_asleep_inside_the_hours() {
    // Wed 13:00 UTC = 14:00 in Stockholm.
    let a = app();
    at(&a, INSIDE);
    let id = insert(&a, row_for(&a, "PSMT-01"));
    a.fake_manager().script(
        COMPLETE,
        vec![FakeAnswer::Raw(503, b"<html>busy</html>".to_vec())],
    );
    outbox(&a);
    let r = row(&a, id);
    assert_eq!(r.next_at, a.clock.now_ms() + SECOND, "the backoff");
    assert_eq!(r.attempts, 1);
}

// ---------------------------------------------------------------------------------------------
// MG7·C15 weekends and summer time

#[test]
fn mg7_c15a_weekend_and_summer_time() {
    // Sat 2027-03-27 22:30 UTC = 23:30 CET; the clocks go forward that night.
    let (a, id) = asleep_at("2027-03-27T22:30:00Z");
    let next = ms("2027-03-28T08:00:00Z");
    assert_eq!(row(&a, id).next_at, next, "Sunday 10:00 CEST");
    at(&a, "2027-03-28T07:59:59Z");
    outbox(&a);
    assert_eq!(outbox_calls(&a).len(), 2, "not before");
    a.clock.advance(SECOND);
    outbox(&a);
    assert_eq!(
        outbox_calls(&a)[2..],
        ["status PSMT-01", "complete PSMT-01"]
    );
}

// ---------------------------------------------------------------------------------------------
// MG7·C16 no key: idle

#[test]
fn mg7_c16a_no_key_idle() {
    let a = app();
    at(&a, INSIDE);
    let first = insert(&a, row_for(&a, "PSMT-01"));
    let second = insert(&a, row_for(&a, "PSMT-02"));
    a.app.work.key_clear().unwrap();
    for _ in 0..5 {
        a.clock.advance(SECOND);
        outbox(&a);
    }
    assert_eq!(outbox_calls(&a), Vec::<String>::new(), "no call");
    assert_eq!(row(&a, first).state, "pending");
    assert_eq!(row(&a, second).state, "pending");
    a.app.work.key_set(MANAGER_KEY).unwrap();
    outbox(&a);
    assert_eq!(outbox_calls(&a), ["status PSMT-01", "complete PSMT-01"]);
    assert_eq!(row(&a, first).state, "final");
}

// ---------------------------------------------------------------------------------------------
// MG7·C17 across a crash and a network loss

#[test]
fn mg7_c17a_across_a_crash() {
    let mut a = app();
    at(&a, INSIDE);
    let id = insert(&a, row_for(&a, "PSMT-01"));
    a.fake_manager().script(COMPLETE, vec![FakeAnswer::Hang]);
    outbox(&a);
    let first = completions(&a)[0].body.clone().unwrap();
    assert_eq!(row(&a, id).state, "pending");
    a.kill_and_restart().unwrap();
    a.clock.advance(SECOND);
    outbox(&a);
    let sent = completions(&a);
    assert_eq!(sent.len(), 2);
    let second = sent[1].body.clone().unwrap();
    assert_ne!(
        second["instanceId"], first["instanceId"],
        "the new launch's"
    );
    assert!(second["instanceId"].as_str().unwrap().starts_with("psm-"));
    assert_eq!(row(&a, id).state, "final");
}

#[test]
fn mg7_c17b_across_a_network_loss() {
    let a = app();
    at(&a, INSIDE);
    let start = a.clock.now_ms();
    let id = insert(&a, row_for(&a, "PSMT-01"));
    a.fake_manager().script(
        COMPLETE,
        vec![FakeAnswer::Refuse, FakeAnswer::Refuse, FakeAnswer::Refuse],
    );
    let mut attempts = vec![];
    for _ in 0..=10 {
        let before = completions(&a).len();
        outbox(&a);
        if completions(&a).len() > before {
            attempts.push((a.clock.now_ms() - start) / SECOND);
        }
        a.clock.advance(SECOND);
    }
    assert_eq!(attempts, [0, 1, 3, 7], "at the backoff");
    let r = row(&a, id);
    assert_eq!(r.state, "final");
    assert_eq!(r.result.as_deref(), Some("completed"));
}

// ---------------------------------------------------------------------------------------------
// MG7·C18 retention

#[test]
fn mg7_c18a_retention() {
    let mut a = app();
    at(&a, INSIDE);
    let now = a.clock.now_ms();
    let old_final = insert(
        &a,
        NewRow {
            state: "final",
            final_at: Some(now - 31 * DAY),
            created_at: now - 32 * DAY,
            ..row_for(&a, "PSMT-01")
        },
    );
    let recent_final = insert(
        &a,
        NewRow {
            state: "final",
            final_at: Some(now - 29 * DAY),
            created_at: now - 30 * DAY,
            ..row_for(&a, "PSMT-02")
        },
    );
    let pending = insert(
        &a,
        NewRow {
            created_at: now - 40 * DAY,
            next_at: now + DAY,
            ..row_for(&a, "PSMT-03")
        },
    );
    let held = insert(
        &a,
        NewRow {
            state: "held",
            held_reason: Some("key_refused"),
            created_at: now - 40 * DAY,
            ..row_for(&a, "PSMT-04")
        },
    );
    // At launch.
    a.kill_and_restart().unwrap();
    outbox(&a);
    let ids: Vec<i64> = rows(&a).iter().map(|r| r.id).collect();
    assert_eq!(ids, [recent_final, pending, held]);
    assert!(!ids.contains(&old_final));
}

#[test]
fn mg7_c18b_pruned_after_a_delivery() {
    let a = app();
    at(&a, INSIDE);
    // The launch's clean-up ran (nothing to clean then).
    outbox(&a);
    let now = a.clock.now_ms();
    let old = insert(
        &a,
        NewRow {
            state: "final",
            final_at: Some(now - 31 * DAY),
            ..row_for(&a, "PSMT-01")
        },
    );
    let id = insert(&a, row_for(&a, "PSMT-02"));
    assert!(rows(&a).iter().any(|r| r.id == old));
    outbox(&a);
    assert_eq!(row(&a, id).state, "final");
    assert!(
        !rows(&a).iter().any(|r| r.id == old),
        "deleted after the delivery"
    );
}

// ---------------------------------------------------------------------------------------------
// MG7·C19 deleting a session keeps what is owed

/// `a17`'s schema-wide check: every column named `session_id` / `item_id`, in every table,
/// holding `session` / `item`.
fn traces(a: &TestApp, session: i64, item: i64) -> Vec<String> {
    let conn = db(a);
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut out = vec![];
    for table in tables {
        let columns: Vec<String> = conn
            .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        for column in columns {
            let id = match (table.as_str(), column.as_str()) {
                ("sessions", "id") | (_, "session_id") => session,
                ("items", "id") | (_, "item_id") => item,
                _ => continue,
            };
            let n: i64 = conn
                .query_row(
                    &format!("SELECT COUNT(*) FROM {table} WHERE {column}=?1"),
                    [id],
                    |r| r.get(0),
                )
                .unwrap();
            if n > 0 {
                out.push(format!("{table}.{column}: {n}"));
            }
        }
    }
    out
}

#[test]
fn mg7_c19ab_deleting_a_session_keeps_what_is_owed() {
    let a = app();
    at(&a, INSIDE);
    let base = row_for(&a, "PSMT-01");
    let (s7, item) = (base.session.unwrap(), base.item.unwrap());
    a.app
        .store
        .record_task_work(item, a.clock.now_ms(), Some("tsp_1"))
        .unwrap();
    let now = a.clock.now_ms();
    let same = |state: &'static str, reason: Option<&'static str>, final_at: Option<i64>| NewRow {
        session: Some(s7),
        item: Some(item),
        session_ref: s7.to_string(),
        worker: base.worker.clone(),
        item_ref: json!({"sku": "PSMT-01"}),
        work_ref: Some("tsp_1".into()),
        untracked: false,
        state,
        held_reason: reason,
        next_at: now,
        final_at,
        created_at: now,
    };
    let pending = insert(&a, same("pending", None, None));
    let held = insert(&a, same("held", Some("key_refused"), None));
    let done = insert(&a, same("final", None, Some(a.clock.now_ms())));
    let others: Vec<i64> = rows(&a)
        .iter()
        .map(|r| r.id)
        .filter(|id| ![pending, held, done].contains(id))
        .collect();
    assert!(others.is_empty());
    a.app.storage.delete_session(s7, "test").unwrap();
    // C19(a): pending and held kept, detached; the final row and the work_items row gone.
    let kept = rows(&a);
    assert_eq!(
        kept.iter().map(|r| r.id).collect::<Vec<_>>(),
        [pending, held]
    );
    for r in &kept {
        assert_eq!((r.session_id, r.item_id), (None, None));
        assert_eq!(r.session_ref, s7.to_string(), "the reference kept");
        assert_eq!(r.item_ref, json!({"sku": "PSMT-01"}));
    }
    assert_eq!(traces(&a, s7, item), Vec::<String>::new());
    // C19(b): the detached pending row is still delivered; its answer's reference is stored
    // nowhere (no item).
    a.fake_manager()
        .script(COMPLETE, vec![completed("completed", "tsp_7")]);
    outbox(&a);
    assert_eq!(row(&a, pending).state, "final");
    let work_items: i64 = db(&a)
        .query_row("SELECT COUNT(*) FROM work_items", [], |r| r.get(0))
        .unwrap();
    assert_eq!(work_items, 0, "no work_items write");
}

// ---------------------------------------------------------------------------------------------
// MG7·C20 Health and the lane

fn health_detail(a: &TestApp) -> Option<(bool, String)> {
    a.app
        .health
        .report("", true, true)
        .items
        .into_iter()
        .find(|i| i.code == HEALTH_HELD)
        .map(|i| (i.ok, i.detail))
}

#[test]
fn mg7_c20ab_health() {
    let a = app();
    at(&a, INSIDE);
    let refused = || FakeAnswer::Reply(401, json!({"ok": false, "error": "Unauthorized."}));
    insert(&a, row_for(&a, "PSMT-01"));
    insert(&a, row_for(&a, "PSMT-02"));
    a.fake_manager()
        .script(COMPLETE, vec![refused(), refused()]);
    outbox(&a);
    outbox(&a);
    // C20(a): two held rows.
    assert_eq!(
        health_detail(&a),
        Some((
            false,
            "2 completion(s) to Manager waiting · Settings → Manager".to_owned()
        ))
    );
    // C20(b): released by a save, then delivered.
    a.app
        .work
        .save(WorkSettingsPatch {
            idle_minutes: Some(11),
            ..Default::default()
        })
        .unwrap();
    outbox(&a);
    outbox(&a);
    assert!(rows(&a).iter().all(|r| r.state == "final"));
    assert_eq!(health_detail(&a), None, "the Health item gone");
}

#[test]
fn mg7_c20c_the_lane() {
    // With `TestApp` (no startup work) nothing delivers but `TestApp::tick`.
    let a = app();
    let id = insert(&a, row_for(&a, "PSMT-01"));
    std::thread::sleep(Duration::from_millis(1_500));
    assert_eq!(row(&a, id).state, "pending", "no thread");
    // With the startup work the outbox lane delivers on its own.
    let mut a = a;
    a.restart_with_startup().unwrap();
    let started = Instant::now();
    while row(&a, id).state != "final" && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(row(&a, id).state, "final", "delivered by the lane");
    // A second row is picked up a turn later (it ticks every second).
    let next = insert(&a, row_for(&a, "PSMT-02"));
    let started = Instant::now();
    while row(&a, next).state != "final" && started.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(row(&a, next).state, "final");
    // Joined in `shutdown` within the bound.
    let started = Instant::now();
    a.app.shutdown();
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "{:?}",
        started.elapsed()
    );
}
