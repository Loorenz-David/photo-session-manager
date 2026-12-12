//! MGCb U1: the persisted launch identity and the precise takeover boundary.
use super::mg3_answers::{refusal, tracking_a};
use super::mg3_inputs::{activity_calls, configure, configured, db, report};
use super::mg3_sender::{ROUTE_A, sent};
use psm_core::domain::work::{TrackerState, WorkKind};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, WORKER_A},
};
use serde_json::{Value as Json, json};

fn launch_put(a: &TestApp, from: usize) -> Json {
    activity_calls(a)
        .into_iter()
        .skip(from)
        .find(|c| c.method == "PUT")
        .and_then(|c| c.body)
        .expect("launch PUT")
}
fn row(a: &TestApp) -> Vec<String> {
    let conn = db(a);
    let mut stmt = conn
        .prepare("SELECT instance_id FROM work_instance ORDER BY id")
        .unwrap();
    stmt.query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
fn current(owner: &str) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"activity": {
            "workerId": WORKER_A, "ownerInstanceId": owner, "lastSequence": null,
            "current": {"kind": "photography_task", "itemId": "itm_1", "item": {"sku": "PSMT-01"},
                "photographyRef": null, "pauseReasonId": null, "since": "2026-12-11T09:00:00.000Z",
                "sessionRef": "7"},
            "lastHeartbeatAt": null, "heartbeatExpiresAt": null, "ended": null
        }}}),
    )
}

#[test]
fn mgcb_c1a_launch_records_the_sent_instance() {
    let a = configured();
    a.tick(5_000).unwrap();
    assert_eq!(
        row(&a),
        vec![sent(&a)[0].body["instanceId"].as_str().unwrap()]
    );
}

#[test]
fn mgcb_c1b_restart_replaces_the_one_row() {
    let mut a = configured();
    a.tick(5_000).unwrap();
    let old = row(&a);
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    let new = row(&a);
    assert_eq!(new.len(), 1);
    assert_ne!(new, old);
    assert_eq!(new[0], sent(&a).last().unwrap().body["instanceId"]);
}

#[test]
fn mgcb_c1c_off_restart_does_not_replace_the_row() {
    let mut a = configured();
    a.tick(5_000).unwrap();
    let old = row(&a);
    a.app
        .work
        .save(psm_core::services::work::WorkSettingsPatch {
            enabled: Some(false),
            ..Default::default()
        })
        .unwrap();
    a.kill_and_restart().unwrap();
    let from = activity_calls(&a).len();
    a.tick(10_000).unwrap();
    assert_eq!(row(&a), old);
    assert_eq!(activity_calls(&a).len(), from);
}

#[test]
fn mgcb_c2a_own_leftover_is_taken_back() {
    let (mut a, _) = tracking_a();
    let old = row(&a)[0].clone();
    let from = activity_calls(&a).len();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    let calls: Vec<_> = activity_calls(&a).into_iter().skip(from).collect();
    assert_eq!(
        calls
            .iter()
            .map(|c| (c.method.as_str(), c.activity_header.as_deref()))
            .collect::<Vec<_>>(),
        vec![("GET", Some("user")), ("PUT", Some("user"))]
    );
    let put = calls[1].body.as_ref().unwrap();
    assert_eq!(
        (
            put["intent"].as_str(),
            &put["activity"],
            &put["takeOver"],
            &put["sequence"]
        ),
        (Some("set"), &Json::Null, &json!(true), &json!(1))
    );
    let new = put["instanceId"].as_str().unwrap();
    assert_ne!(new, old);
    // Answered 200: the fake applied it (a refused `set` changes neither the owner nor the sequence).
    let after = a.fake_manager().activity(WORKER_A);
    assert_eq!(
        (&after["ownerInstanceId"], &after["lastSequence"]),
        (&json!(new), &json!(1))
    );
    assert_ne!(a.app.work.state(), TrackerState::Superseded);
}

#[test]
fn mgcb_c2b_another_mac_is_not_claimed() {
    let mut a = configured();
    a.tick(5_000).unwrap();
    a.kill_and_restart().unwrap();
    a.fake_manager().script(
        ROUTE_A,
        vec![current("psm-another"), refusal(409, "INSTANCE_SUPERSEDED")],
    );
    let from = activity_calls(&a).len();
    a.tick(5_000).unwrap();
    assert_eq!(launch_put(&a, from)["takeOver"], false);
    assert_eq!(a.app.work.state(), TrackerState::Superseded);
    let n = activity_calls(&a).len();
    a.tick(300_000).unwrap();
    assert_eq!(activity_calls(&a).len(), n);
}

#[test]
fn mgcb_c2c_own_idle_instance_does_not_need_takeover() {
    let (mut a, _) = tracking_a();
    report(&a, None);
    a.tick(0).unwrap();
    assert!(a.fake_manager().activity(WORKER_A)["current"].is_null());
    let from = activity_calls(&a).len();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    let put = launch_put(&a, from);
    assert_eq!(put["takeOver"], false);
    // Answered 200: nothing ran, so the fake applied it and the new instance owns the activity.
    let after = a.fake_manager().activity(WORKER_A);
    assert_eq!(
        (&after["ownerInstanceId"], &after["lastSequence"]),
        (&put["instanceId"], &put["sequence"])
    );
    assert_ne!(a.app.work.state(), TrackerState::Superseded);
}

#[test]
fn mgcb_c2d_no_previous_instance_fails_closed() {
    let a = configured();
    a.fake_manager().script(
        ROUTE_A,
        vec![current("psm-old"), refusal(409, "INSTANCE_SUPERSEDED")],
    );
    a.tick(5_000).unwrap();
    assert_eq!(sent(&a)[0].body["takeOver"], false);
    assert_eq!(a.app.work.state(), TrackerState::Superseded);
}

#[test]
fn mgcb_c2e_two_launches_ago_is_not_claimed() {
    let (mut a, _) = tracking_a();
    let i1 = row(&a)[0].clone();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    a.kill_and_restart().unwrap();
    a.fake_manager().script(
        ROUTE_A,
        vec![current(&i1), refusal(409, "INSTANCE_SUPERSEDED")],
    );
    let from = activity_calls(&a).len();
    a.tick(5_000).unwrap();
    assert_eq!(launch_put(&a, from)["takeOver"], false);
}

#[test]
fn mgcb_c2f_failed_read_still_swaps_but_never_wakes() {
    let (mut a, _) = tracking_a();
    let old = row(&a);
    a.kill_and_restart().unwrap();
    a.fake_manager().script(
        ROUTE_A,
        vec![FakeAnswer::Reply(503, json!({"detail": "unavailable"}))],
    );
    let from = a.fake_manager().calls().len();
    a.tick(5_000).unwrap();
    a.tick(30_000).unwrap();
    let calls = a.fake_manager().calls();
    assert_eq!(
        calls[from..]
            .iter()
            .map(|c| c.method.as_str())
            .collect::<Vec<_>>(),
        vec!["GET"]
    );
    assert_ne!(row(&a), old);
}

#[test]
fn mgcb_c3a_shooting_resumes_without_track_here() {
    let (mut a, s7) = tracking_a();
    let from = sent(&a).len();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    let puts = sent(&a);
    assert_eq!(
        puts.len(),
        from + 2,
        "the launch set, then the session's set"
    );
    assert_eq!(puts[from].kind, "null");
    assert_eq!(
        (
            puts[from + 1].kind.as_str(),
            puts[from + 1].sku.as_deref(),
            puts[from + 1].take_over
        ),
        ("photography_task", Some("PSMT-01"), true)
    );
    let i2 = puts[from].body["instanceId"].clone();
    assert_eq!(puts[from + 1].body["instanceId"], i2);
    // Answered 200 (no 409 since the restart): the fake holds PSMT-01 from I2 at that sequence.
    let after = a.fake_manager().activity(WORKER_A);
    assert_eq!(
        (
            &after["ownerInstanceId"],
            &after["lastSequence"],
            &after["current"]["item"]["sku"]
        ),
        (&i2, &puts[from + 1].body["sequence"], &json!("PSMT-01"))
    );
    assert_eq!(
        a.app.work.state(),
        TrackerState::Tracking {
            sku: "PSMT-01".into(),
            kind: WorkKind::Task,
            note: None
        }
    );
}

#[test]
fn mgcb_c3b_heartbeat_follows_the_new_instance() {
    let (mut a, s7) = tracking_a();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    let owner = row(&a)[0].clone();
    let from = sent(&a).len();
    a.tick(60_000).unwrap();
    let later = sent(&a);
    assert_eq!(later[from].intent, "heartbeat");
    assert_eq!(later[from].body["instanceId"], owner);
    assert_eq!(later.len(), from + 1);
    // Answered 200: only the owner's accepted heartbeat moves the fake's sequence.
    assert_eq!(
        a.fake_manager().activity(WORKER_A)["lastSequence"],
        later[from].body["sequence"]
    );
    assert!(matches!(a.app.work.state(), TrackerState::Tracking { .. }));
}

#[test]
fn mgcb_c4a_shared_manager_never_claims_other_mac() {
    let (a, _) = tracking_a();
    let owner = row(&a)[0].clone();
    let mut b = TestApp::with_shared_manager(a.manager.clone().unwrap()).unwrap();
    configure(&b);
    b.tick(5_000).unwrap();
    b.kill_and_restart().unwrap();
    let from = sent(&b).len();
    b.tick(5_000).unwrap();
    assert_eq!(sent(&b)[from].body["takeOver"], false);
    assert_eq!(b.app.work.state(), TrackerState::Superseded);
    assert_eq!(
        a.fake_manager().activity(WORKER_A)["ownerInstanceId"],
        owner
    );
    let before = sent(&a).len();
    a.tick(60_000).unwrap();
    let beat = sent(&a)
        .into_iter()
        .skip(before)
        .find(|s| s.intent == "heartbeat")
        .expect("A's next heartbeat");
    // Answered 200: the owner's heartbeat is applied (its sequence recorded), A keeps tracking.
    let after = a.fake_manager().activity(WORKER_A);
    assert_eq!(
        (&after["ownerInstanceId"], &after["lastSequence"]),
        (&json!(owner), &beat.body["sequence"])
    );
    assert!(matches!(a.app.work.state(), TrackerState::Tracking { .. }));
}

#[test]
fn mgcb_c4b_second_mac_restart_still_does_not_claim_first_mac() {
    let (a, _) = tracking_a();
    let mut b = TestApp::with_shared_manager(a.manager.clone().unwrap()).unwrap();
    configure(&b);
    b.tick(5_000).unwrap();
    b.kill_and_restart().unwrap();
    b.tick(5_000).unwrap();
    drop(a);
    b.kill_and_restart().unwrap();
    let from = sent(&b).len();
    b.tick(5_000).unwrap();
    assert_eq!(sent(&b)[from].body["takeOver"], false);
}
