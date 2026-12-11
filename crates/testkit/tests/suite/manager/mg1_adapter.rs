//! MG1·U2 (`plans/MG1_connection.md`): the Manager adapter over the fake Manager (master plan
//! §5 AD.1–AD.5), Stockholm's hours. Rows MG1·C5–C10.
use psm_core::{
    domain::work::*,
    ports::{
        secrets::SecretStore,
        work::{ItemSupplier, WorkTracker},
    },
};
use psm_integrations::work::manager::{ManagerAdapter, address::checked_server};
use psm_testkit::{
    fake_manager::{FakeAnswer, FakeManager, MANAGER_KEY, REASON, SERVER, WAKE, WORKER_A},
    fake_secrets::FakeSecrets,
};
use serde_json::json;
use std::sync::Arc;

const WORKERS: &str = "/api/v1/photography/workers";
const ACTIVITY: &str = "/api/v1/photography/workers/wrk-a/activity";

fn settings() -> WorkSettings {
    WorkSettings {
        enabled: true,
        server: SERVER.into(),
        wake_server: WAKE.into(),
        photographers: vec![],
        current: Some(WORKER_A.into()),
        pause_reason: Some(PauseReasonChoice {
            id: REASON.into(),
            name: "Product photos".into(),
        }),
        idle_minutes: 10,
    }
}

fn rig() -> (ManagerAdapter, Arc<FakeManager>) {
    let fake = Arc::new(FakeManager::default());
    let secrets = Arc::new(FakeSecrets::default());
    secrets.set(KEY_ACCOUNT, MANAGER_KEY).unwrap();
    let adapter = ManagerAdapter::new(fake.clone(), secrets, Arc::new(settings));
    (adapter, fake)
}

fn ms(rfc3339: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(rfc3339)
        .unwrap()
        .timestamp_millis()
}

fn task_request() -> ActivityRequest {
    ActivityRequest {
        instance_id: "psm-test-instance".into(),
        sequence: 3,
        intent: Intent::Set,
        take_over: true,
        session_ref: Some("42".into()),
        observed_at_ms: ms("2026-12-11T09:15:02Z"),
        activity: Some(Activity {
            kind: WorkKind::Task,
            item: Some(ItemRef {
                supplier_id: Some("itm_1".into()),
                barcode: Some("PSMA-01".into()),
                sku: Some("PSMT-01".into()),
            }),
            description: None,
        }),
        worker_id: WORKER_A.into(),
    }
}

#[test]
fn mg1_c5a_a_200_envelope_answers_its_data() {
    let (adapter, fake) = rig();
    fake.script(
        WORKERS,
        vec![FakeAnswer::Reply(
            200,
            json!({"ok":true,"data":{"workers":[{"workerId":"wrk-a","username":"photographer-a"}]},"warnings":[]}),
        )],
    );
    assert_eq!(
        adapter.workers(CallKind::User),
        Ok(vec![Photographer {
            worker_id: "wrk-a".into(),
            username: "photographer-a".into()
        }])
    );
}

#[test]
fn mg1_c5b_401_is_refused_and_bare_404_is_not_deployed() {
    let (adapter, fake) = rig();
    fake.script(
        WORKERS,
        vec![
            FakeAnswer::Reply(401, json!({"ok": false, "error": "Unauthorized."})),
            FakeAnswer::Reply(404, json!({"detail": "Not Found"})),
        ],
    );
    assert_eq!(adapter.workers(CallKind::User), Err(WorkError::Refused));
    assert_eq!(adapter.workers(CallKind::User), Err(WorkError::NotDeployed));
}

#[test]
fn mg1_c5c_every_refusal_code_maps_with_its_status() {
    use Refusal::*;
    let (adapter, fake) = rig();
    let cases = [
        ("WORKER_NOT_FOUND", 404, WorkerUnknown),
        ("WORKER_NOT_PHOTOGRAPHER", 422, WorkerNotAllowed),
        ("PAUSE_REASON_INVALID", 422, ReasonInvalid),
        ("ITEM_NOT_FOUND", 404, ItemUnknown),
        ("ITEM_REF_CONFLICT", 409, ItemUnclear),
        ("ITEM_AMBIGUOUS", 409, ItemUnclear),
        ("NO_PHOTOGRAPHY_TASK", 409, NoTask),
        ("INSTANCE_SUPERSEDED", 409, Superseded),
        ("PHOTOGRAPHY_REF_MISMATCH", 409, RefMismatch),
        ("STEP_NOT_OPEN", 409, StepNotOpen),
        ("NO_RECORDED_TIME", 409, NoRecordedTime),
        ("INVALID_REQUEST", 422, InvalidRequest),
        ("FOO_BAR", 409, Other("FOO_BAR".into())),
    ];
    for (code, status, expected) in cases {
        fake.script(
            ACTIVITY,
            vec![FakeAnswer::Reply(
                status,
                json!({"ok": false, "error": format!("{code}: x")}),
            )],
        );
        assert_eq!(
            adapter.put_activity(&task_request(), CallKind::User),
            Err(WorkError::Rejected {
                status,
                refusal: expected
            }),
            "{code}"
        );
    }
    assert_eq!(fake.calls_to(ACTIVITY).len(), 13, "one call each");
}

#[test]
fn mg1_c5d_a_validation_422_without_envelope_is_invalid_request() {
    let (adapter, fake) = rig();
    fake.script(
        WORKERS,
        vec![FakeAnswer::Reply(
            422,
            json!({"detail":[{"loc":["body","sequence"],"msg":"x"}]}),
        )],
    );
    assert_eq!(
        adapter.workers(CallKind::User),
        Err(WorkError::Rejected {
            status: 422,
            refusal: Refusal::InvalidRequest
        })
    );
}

#[test]
fn mg1_c5e_asleep_and_other_failures() {
    let (adapter, fake) = rig();
    fake.script(
        WORKERS,
        vec![
            FakeAnswer::Raw(502, b"<html><body>Bad gateway</body></html>".to_vec()),
            FakeAnswer::Raw(503, vec![]),
            FakeAnswer::Raw(504, b"<html>timeout</html>".to_vec()),
            FakeAnswer::Hang,
            FakeAnswer::Refuse,
            FakeAnswer::Reply(500, json!({"ok": false, "error": "x"})),
            FakeAnswer::Raw(302, vec![]),
            FakeAnswer::Raw(200, b"not json".to_vec()),
        ],
    );
    for _ in 0..5 {
        assert_eq!(adapter.workers(CallKind::User), Err(WorkError::Asleep));
    }
    assert_eq!(adapter.workers(CallKind::User), Err(WorkError::Server(500)));
    assert_eq!(
        adapter.workers(CallKind::User),
        Err(WorkError::BadReply("redirect".into()))
    );
    assert!(matches!(
        adapter.workers(CallKind::User),
        Err(WorkError::BadReply(reason)) if reason != "redirect"
    ));
}

#[test]
fn mg1_c6a_every_api_call_names_its_activity_and_sends_the_key_to_the_server() {
    let (adapter, fake) = rig();
    let item = ItemRef {
        supplier_id: Some("itm_1".into()),
        barcode: None,
        sku: None,
    };
    let _ = adapter.workers(CallKind::User);
    let _ = adapter.pause_reasons(WORKER_A, CallKind::User);
    let _ = adapter.item_status(&item, CallKind::User);
    let _ = adapter.put_activity(&task_request(), CallKind::User);
    let _ = adapter.read_activity(WORKER_A, CallKind::User);
    let _ = adapter.complete(&CompletionRequest {
        worker_id: WORKER_A.into(),
        item: item.clone(),
        work_ref: None,
        mark_inaccurate: false,
        instance_id: "psm-test-instance".into(),
        session_ref: "42".into(),
    });
    let _ = adapter.mark_inaccurate(
        &MarkRequest {
            worker_id: WORKER_A.into(),
            item,
            work_ref: None,
        },
        CallKind::User,
    );
    let _ = adapter.search("PSMT");
    let calls = fake.calls();
    assert_eq!(
        calls
            .iter()
            .map(|c| c.activity_header.as_deref())
            .collect::<Vec<_>>(),
        [
            Some("user"),
            Some("user"),
            Some("user"),
            Some("user"),
            Some("user"),
            Some("background"),
            Some("user"),
            Some("user")
        ]
    );
    assert!(
        calls.iter().all(|c| c.key_sent && c.host == "manager.test"),
        "{calls:?}"
    );
}

#[test]
fn mg1_c6b_wake_calls_carry_no_key_and_no_activity_header() {
    let (adapter, fake) = rig();
    fake.script(
        "/system/wake",
        vec![FakeAnswer::Reply(
            202,
            json!({"version":1,"state":"STARTING","phase":null,"retry_after_seconds":3,"estimated_remaining_seconds":95}),
        )],
    );
    fake.script(
        "/system/status",
        vec![FakeAnswer::Reply(200, json!({"version":1,"state":"READY"}))],
    );
    assert_eq!(
        adapter.wake(),
        Ok(WakeStatus::Starting {
            phase: None,
            retry_after_s: 3
        })
    );
    assert_eq!(adapter.wake_status(), Ok(WakeStatus::Ready));
    let calls = fake.calls();
    assert_eq!(
        calls
            .iter()
            .map(|c| (
                c.method.as_str(),
                c.host.as_str(),
                c.path.as_str(),
                c.key_sent,
                c.activity_header.as_deref()
            ))
            .collect::<Vec<_>>(),
        [
            ("POST", "wake.test", "/system/wake", false, None),
            ("GET", "wake.test", "/system/status", false, None)
        ]
    );
}

#[test]
fn mg1_c6c_a_redirect_is_bad_reply_and_nothing_else_is_called() {
    let (adapter, fake) = rig();
    // The fake's answers carry no headers: the 307's `Location` is not followed by the adapter
    // whatever it says; the real client's policy is proven in `transport.rs`.
    fake.script(
        WORKERS,
        vec![FakeAnswer::Raw(
            307,
            b"Location: https://elsewhere.test/api/v1/photography/workers".to_vec(),
        )],
    );
    assert_eq!(
        adapter.workers(CallKind::User),
        Err(WorkError::BadReply("redirect".into()))
    );
    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].host, "manager.test");
}

#[test]
fn mg1_c7a_the_task_body() {
    let (adapter, fake) = rig();
    adapter
        .put_activity(&task_request(), CallKind::User)
        .unwrap();
    let call = &fake.calls()[0];
    assert_eq!(
        (call.method.as_str(), call.path.as_str()),
        ("PUT", "/api/v1/photography/workers/wrk-a/activity")
    );
    assert_eq!(
        call.body,
        Some(json!({
            "instanceId": "psm-test-instance",
            "sequence": 3,
            "intent": "set",
            "takeOver": true,
            "sessionRef": "42",
            "observedAt": "2026-12-11T09:15:02.000Z",
            "activity": {"kind": "photography_task", "item": {"itemId": "itm_1", "articleNumber": "PSMA-01", "sku": "PSMT-01"}}
        }))
    );
}

#[test]
fn mg1_c7b_published_unlinked_and_nothing() {
    let (adapter, fake) = rig();
    let mut request = task_request();
    request.sequence = 4;
    request.activity = Some(Activity {
        kind: WorkKind::Published,
        item: Some(ItemRef {
            supplier_id: None,
            barcode: None,
            sku: Some("PSMT-04".into()),
        }),
        description: None,
    });
    adapter.put_activity(&request, CallKind::User).unwrap();
    request.sequence = 5;
    request.activity = Some(Activity {
        kind: WorkKind::Published,
        item: None,
        description: Some("photographing PSMA-02".into()),
    });
    adapter.put_activity(&request, CallKind::User).unwrap();
    request.sequence = 6;
    request.intent = Intent::Heartbeat;
    request.take_over = false;
    request.activity = None;
    adapter.put_activity(&request, CallKind::User).unwrap();
    let bodies: Vec<_> = fake.calls().into_iter().map(|c| c.body.unwrap()).collect();
    assert_eq!(
        bodies[0]["activity"],
        json!({"kind":"non_task","item":{"sku":"PSMT-04"},"pauseReasonId":"rsn-photos"})
    );
    assert_eq!(
        bodies[1]["activity"],
        json!({"kind":"non_task","pauseReasonId":"rsn-photos","description":"photographing PSMA-02"})
    );
    assert_eq!(bodies[2]["intent"], json!("heartbeat"));
    assert_eq!(bodies[2]["activity"], json!(null));
    assert!(bodies[2].as_object().unwrap().contains_key("activity"));
}

#[test]
fn mg1_c8a_the_status_body() {
    let (adapter, fake) = rig();
    fake.script(
        "/system/status",
        vec![
            FakeAnswer::Reply(
                200,
                json!({"version":1,"state":"STARTING","phase":"DATABASE","retry_after_seconds":3,"estimated_remaining_seconds":40,"message_code":"x"}),
            ),
            FakeAnswer::Reply(200, json!({"version":1,"state":"READY"})),
            FakeAnswer::Reply(200, json!({"version":1,"state":"SLEEPING"})),
            FakeAnswer::Reply(
                200,
                json!({"version":1,"state":"FAILED","needs_operator":true,"message_code":"app_start_failed"}),
            ),
        ],
    );
    assert_eq!(
        adapter.wake_status(),
        Ok(WakeStatus::Starting {
            phase: Some(WakePhase::Database),
            retry_after_s: 3
        })
    );
    assert_eq!(adapter.wake_status(), Ok(WakeStatus::Ready));
    assert_eq!(adapter.wake_status(), Ok(WakeStatus::Sleeping));
    assert_eq!(
        adapter.wake_status(),
        Ok(WakeStatus::Failed {
            needs_operator: true
        })
    );
}

#[test]
fn mg1_c8b_unknown_bodies_and_wake_service_errors() {
    let (adapter, fake) = rig();
    fake.script(
        "/system/status",
        vec![
            FakeAnswer::Reply(200, json!({"version":2,"state":"READY"})),
            FakeAnswer::Reply(200, json!({"version":1,"state":"DOZING"})),
            FakeAnswer::Reply(429, json!({})),
            FakeAnswer::Reply(503, json!({"error":"unavailable"})),
            FakeAnswer::Hang,
            FakeAnswer::Reply(403, json!({})),
            FakeAnswer::Reply(404, json!({})),
        ],
    );
    assert_eq!(adapter.wake_status(), Ok(WakeStatus::Unknown));
    assert_eq!(adapter.wake_status(), Ok(WakeStatus::Unknown));
    for _ in 0..3 {
        assert_eq!(adapter.wake_status(), Err(WakeError::RateLimited));
    }
    assert_eq!(adapter.wake_status(), Err(WakeError::Refused(403)));
    assert_eq!(adapter.wake_status(), Err(WakeError::Refused(404)));
}

#[test]
fn mg1_c9a_accepted_addresses() {
    for (input, stored) in [
        (
            "https://api-manager.beyoworkaroundtheclock.com/",
            "https://api-manager.beyoworkaroundtheclock.com",
        ),
        ("http://127.0.0.1:8765", "http://127.0.0.1:8765"),
        ("http://localhost:8765", "http://localhost:8765"),
        ("http://[::1]:8765", "http://[::1]:8765"),
    ] {
        assert_eq!(checked_server(input).as_deref(), Some(stored), "{input}");
    }
}

#[test]
fn mg1_c9b_refused_addresses() {
    for input in [
        "http://manager.example.com",
        "https://x.test/api/v1",
        "https://u:p@x.test",
        "ftp://x.test",
        "https://x.test?q=1",
    ] {
        assert_eq!(checked_server(input), None, "{input}");
    }
}

#[test]
fn mg1_c10a_inside_and_outside_the_hours_in_winter() {
    let (adapter, _) = rig();
    let before_monday = adapter.awake_hours(ms("2026-12-14T05:59:00Z"));
    assert_eq!(
        (before_monday.inside, before_monday.next_start_ms),
        (false, ms("2026-12-14T06:00:00Z"))
    );
    assert!(adapter.awake_hours(ms("2026-12-14T06:00:00Z")).inside);
    let friday_evening = adapter.awake_hours(ms("2026-12-18T19:00:00Z"));
    assert_eq!(
        (friday_evening.inside, friday_evening.next_start_ms),
        (false, ms("2026-12-19T09:00:00Z"))
    );
    let saturday_morning = adapter.awake_hours(ms("2026-12-19T08:59:00Z"));
    assert_eq!(
        (saturday_morning.inside, saturday_morning.next_start_ms),
        (false, ms("2026-12-19T09:00:00Z"))
    );
}

#[test]
fn mg1_c10b_daylight_saving_days() {
    let (adapter, _) = rig();
    assert_eq!(
        adapter
            .awake_hours(ms("2027-03-28T03:00:00Z"))
            .next_start_ms,
        ms("2027-03-28T08:00:00Z")
    );
    assert_eq!(
        adapter
            .awake_hours(ms("2026-10-25T03:00:00Z"))
            .next_start_ms,
        ms("2026-10-25T09:00:00Z")
    );
}

#[test]
fn mg1_c10c_the_macs_zone_does_not_matter() {
    let (adapter, _) = rig();
    let previous = std::env::var_os("TZ");
    // SAFETY: the variable is restored before the assertion; no other row reads it.
    unsafe { std::env::set_var("TZ", "America/New_York") };
    let answer = adapter.awake_hours(ms("2026-12-14T05:59:00Z"));
    match previous {
        // SAFETY: as above.
        Some(value) => unsafe { std::env::set_var("TZ", value) },
        // SAFETY: as above.
        None => unsafe { std::env::remove_var("TZ") },
    }
    assert_eq!(
        (answer.inside, answer.next_start_ms),
        (false, ms("2026-12-14T06:00:00Z"))
    );
}
