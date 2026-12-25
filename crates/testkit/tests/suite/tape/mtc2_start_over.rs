//! MTC2·C6 (`plans/MTC2_mac_corrections.md` U1; book 10I §Corrections 8): Start over clears every
//! dimension of the run's guide and its kept count answers as one history step, moves the run to
//! the first step, and is refused with nothing to clear (Mac command path and the phone route).
use super::{put, stored, table};
use psm_core::{
    domain::measuring::{PhaseName, Position, View},
    ports::activity::{ActivitySignal, ActivitySource},
};
use psm_testkit::{TestApp, phone::TestPhone, tape::TestTape};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Signals(Mutex<Vec<ActivitySource>>);
impl ActivitySignal for Signals {
    fn signal(&self, source: ActivitySource) {
        self.0.lock().unwrap().push(source);
    }
}

fn open(t: &TestTape, session: i64) -> u64 {
    t.runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id
}

fn undo_label(a: &TestApp, session: i64) -> Option<String> {
    a.history().state(session).undo
}

#[test]
fn mtc2_c6a_start_over_clears_every_dimension_as_one_step() {
    let (a, t, session, item) = table();
    // A property (not a dimension): must survive.
    put(&a, item, "material", json!("oak"));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    // A single field: Width 78.
    t.runtime.type_value(id, "width", None, "78").unwrap();
    // The list without a count field: the run asks and keeps the answer (2), then 16 and 25.
    let asking = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(asking.phase, Some(PhaseName::AskingCount));
    t.runtime.answer_count(id, "extension_lengths", 2).unwrap();
    t.runtime
        .type_value(id, "extension_lengths", Some(1), "16")
        .unwrap();
    t.runtime
        .type_value(id, "extension_lengths", Some(2), "25")
        .unwrap();
    // The run elsewhere than the first step.
    t.runtime.choose(id, "height", None).unwrap();
    assert_eq!(stored(&a, item, "width"), Some(json!("78")));
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["16", "25"]))
    );
    let undo_before = undo_label(&a, session);

    let signals = Arc::new(Signals::default());
    a.app.handles().history.set_activity(signals.clone());
    let run = t.runtime.start_over(id).unwrap().run.unwrap();

    // Every dimension field empty, the property untouched.
    for key in ["width", "depth", "height", "extension_lengths"] {
        assert_eq!(stored(&a, item, key), None, "{key} cleared");
    }
    assert_eq!(stored(&a, item, "material"), Some(json!("oak")));
    assert!(run.steps.iter().all(|s| s.value.is_none() && !s.measured));
    // The run on the first step, and no kept count answer: the list asks again.
    assert_eq!(
        run.position,
        Some(Position {
            key: "width".into(),
            entry: None
        })
    );
    assert_eq!(run.steps[3].count, None);
    let again = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(again.phase, Some(PhaseName::AskingCount));
    // One history step, an edit for the activity signal.
    assert_eq!(undo_label(&a, session).as_deref(), Some("Start over"));
    assert_eq!(
        *signals.0.lock().unwrap(),
        vec![ActivitySource::Edit {
            session_id: session
        }]
    );
    // One undo puts every value back.
    a.history().undo(session).unwrap();
    assert_eq!(stored(&a, item, "width"), Some(json!("78")));
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["16", "25"]))
    );
    assert_eq!(stored(&a, item, "material"), Some(json!("oak")));
    assert_eq!(undo_label(&a, session), undo_before);
}

#[test]
fn mtc2_c6b_nothing_measured_is_refused_and_nothing_recorded() {
    let (a, t, session, item) = table();
    put(&a, item, "material", json!("oak"));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let before = t.runtime.snapshot();
    let undo_before = undo_label(&a, session);
    let error = t.runtime.start_over(id).unwrap_err();
    assert_eq!(error.code(), "invalid_value");
    assert_eq!(t.runtime.snapshot(), before);
    assert_eq!(undo_label(&a, session), undo_before);
    assert_eq!(stored(&a, item, "material"), Some(json!("oak")));
}

/// The phone route (`POST /api/phone/v1/measuring/start_over`) with a request id.
fn post(phone: &TestPhone, token: &str, path: &str, body: Value, id: Option<&str>) -> (u16, Value) {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                rt.block_on(async {
                    let mut req = reqwest::Client::new()
                        .post(phone.url(path))
                        .bearer_auth(token)
                        .json(&body);
                    if let Some(id) = id {
                        req = req.header("X-PSM-Request", id);
                    }
                    let resp = req.send().await.unwrap();
                    let status = resp.status().as_u16();
                    let bytes = resp.bytes().await.unwrap();
                    (
                        status,
                        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
                    )
                })
            })
            .join()
            .unwrap()
    })
}

#[test]
fn mtc2_c6b_phone_route_refuses_nothing_and_applies_a_request_id_once() {
    let (a, t, session, item) = table();
    let phone = TestPhone::start(&a);
    phone.server.set_measuring(t.runtime.clone());
    let token = phone.pair(&a);
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let path = "/api/phone/v1/measuring/start_over";

    // Nothing measured: refused, nothing recorded.
    let undo_before = undo_label(&a, session);
    let (status, answer) = post(&phone, &token, path, json!({"run_id": id}), None);
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (400, Some("invalid_value"))
    );
    assert_eq!(undo_label(&a, session), undo_before);

    // Measured: the same request id twice is applied once (one history step).
    t.runtime.type_value(id, "width", None, "78").unwrap();
    t.runtime.type_value(id, "depth", None, "40").unwrap();
    let first = post(
        &phone,
        &token,
        path,
        json!({"run_id": id}),
        Some("mtc2-start-over"),
    );
    assert_eq!(first.0, 200, "{}", first.1);
    assert_eq!(
        first.1["measuring"]["run"]["position"],
        json!({"key": "width", "entry": null})
    );
    let second = post(
        &phone,
        &token,
        path,
        json!({"run_id": id}),
        Some("mtc2-start-over"),
    );
    assert_eq!(first, second);
    assert_eq!(stored(&a, item, "width"), None);
    assert_eq!(undo_label(&a, session).as_deref(), Some("Start over"));
    a.history().undo(session).unwrap();
    assert_eq!(stored(&a, item, "width"), Some(json!("78")));
    assert_eq!(stored(&a, item, "depth"), Some(json!("40")));
    assert_eq!(undo_label(&a, session).as_deref(), Some("Type Depth"));
}
