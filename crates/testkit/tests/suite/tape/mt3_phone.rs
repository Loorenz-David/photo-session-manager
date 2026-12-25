use super::{counted, stored, table};
use futures_util::StreamExt;
use psm_core::domain::{measuring::View, tape::TapeStatus};
use psm_testkit::{TestApp, phone::TestPhone, tape::TestTape};
use serde_json::{Value, json};
use std::time::Duration;

struct Fixture {
    a: TestApp,
    t: TestTape,
    phone: TestPhone,
    token: String,
    pairing: i64,
    session: i64,
    item: i64,
}
impl Fixture {
    fn new() -> Self {
        let (a, t, session, item) = table();
        let phone = TestPhone::start(&a);
        phone.server.set_measuring(t.runtime.clone());
        let token = phone.pair(&a);
        let pairing =
            send(&phone, "GET", "/api/phone/v1/hello", &token, None, None).1["pairing"]["id"]
                .as_i64()
                .unwrap();
        Self {
            a,
            t,
            phone,
            token,
            pairing,
            session,
            item,
        }
    }
    fn get(&self, path: &str) -> (u16, Value) {
        send(&self.phone, "GET", path, &self.token, None, None)
    }
    fn post(&self, path: &str, body: Value, id: Option<&str>) -> (u16, Value) {
        send(&self.phone, "POST", path, &self.token, Some(body), id)
    }
    fn open(&self) -> Value {
        let (s, v) = self.post(
            "/api/phone/v1/measuring/open",
            json!({"session_id":self.session}),
            None,
        );
        assert_eq!(s, 200, "{v}");
        v["measuring"].clone()
    }
    fn run_id(&self) -> u64 {
        self.t.runtime.snapshot().run.unwrap().run_id
    }
}
fn send(
    phone: &TestPhone,
    method: &str,
    path: &str,
    token: &str,
    body: Option<Value>,
    id: Option<&str>,
) -> (u16, Value) {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                rt.block_on(async {
                    let client = reqwest::Client::new();
                    let mut req = if method == "POST" {
                        client.post(phone.url(path))
                    } else {
                        client.get(phone.url(path))
                    }
                    .bearer_auth(token);
                    if let Some(b) = body {
                        req = req.json(&b);
                    }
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
fn mt3_c1a_get_run_matches_mac_snapshot() {
    let f = Fixture::new();
    f.t.runtime.open(View::Mac, f.session).unwrap();
    let (s, v) = f.get("/api/phone/v1/measuring");
    assert_eq!(s, 200);
    assert_eq!(v, json!(f.t.runtime.snapshot()));
}
#[test]
fn mt3_c1b_get_without_token_is_unauthorized() {
    let f = Fixture::new();
    let (s, v) = send(&f.phone, "GET", "/api/phone/v1/measuring", "", None, None);
    assert_eq!(
        (s, v["error"]["code"].as_str()),
        (401, Some("pairing_unknown"))
    );
}
#[test]
fn mt3_c1c_tape_get_whole_state() {
    let mut f = Fixture::new();
    f.t.fake.status(TapeStatus::Connected);
    f.t.fake.battery(82);
    f.t.pump();
    let (s, v) = f.get("/api/phone/v1/tape");
    assert_eq!(s, 200);
    assert_eq!(v, json!(f.t.runtime.tape_state()));
    assert_eq!(v["battery"], 82);
}
#[test]
fn mt3_c2a_phone_joins_mac_run() {
    let f = Fixture::new();
    let mac = f.t.runtime.open(View::Mac, f.session).unwrap();
    let v = f.open();
    assert_eq!(v["run"]["run_id"], json!(mac.run.unwrap().run_id));
    assert_eq!(v["run"]["views"], json!({"mac":true,"phones":[f.pairing]}));
}
#[test]
fn mt3_c2b_leave_then_mac_close() {
    let f = Fixture::new();
    f.t.runtime.open(View::Mac, f.session).unwrap();
    f.open();
    let (s, v) = f.post(
        "/api/phone/v1/measuring/leave",
        json!({"run_id":f.run_id()}),
        None,
    );
    assert_eq!(s, 200);
    assert_eq!(v["measuring"]["run"]["views"]["phones"], json!([]));
    assert!(v["measuring"]["run"].is_object());
    let end = f.t.runtime.leave(View::Mac, f.run_id()).unwrap();
    assert_eq!(
        end.closed.unwrap().why,
        psm_core::domain::measuring::CloseReason::ViewsLeft
    );
}
#[test]
fn mt3_c2c_open_refuses_wrong_or_empty_session() {
    let f = Fixture::new();
    let (s, v) = f.post(
        "/api/phone/v1/measuring/open",
        json!({"session_id":f.session+1}),
        None,
    );
    assert_eq!(
        (s, v["error"]["code"].as_str()),
        (409, Some("session_changed"))
    );
    assert!(f.t.runtime.snapshot().run.is_none());
    f.a.store().set_active_session_id(Some(1)).unwrap();
    let (s, v) = f.post(
        "/api/phone/v1/measuring/open",
        json!({"session_id":1}),
        None,
    );
    assert_eq!(
        (s, v["error"]["code"].as_str()),
        (409, Some("nothing_to_measure"))
    );
    assert!(f.t.runtime.snapshot().run.is_none());
}
#[test]
fn mt3_c3c_socket_hello_lists_measuring_last() {
    let f = Fixture::new();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let (mut ws, _) = tokio_tungstenite::connect_async(
            f.phone
                .ws_url(&format!("/api/phone/v1/ws?pair={}", f.token)),
        )
        .await
        .unwrap();
        let first = ws.next().await.unwrap().unwrap().into_text().unwrap();
        let v: Value = serde_json::from_str(&first).unwrap();
        assert_eq!(v["type"], "hello");
        // SC1 appended `plates` after `measuring`, DS12 `session_sequence` after it (the list only
        // grows at its end).
        let features = v["features"].as_array().unwrap();
        assert_eq!(
            &features[features.len() - 3..],
            &[
                json!("measuring"),
                json!("plates"),
                json!("session_sequence")
            ]
        );
    });
}
async fn next_type(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    kind: &str,
) -> Value {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let Some(Ok(tokio_tungstenite::tungstenite::Message::Text(text))) = ws.next().await {
                let v: Value = serde_json::from_str(&text).unwrap();
                if v["type"] == kind {
                    return v;
                }
            }
        }
    })
    .await
    .expect("socket event")
}
#[test]
fn mt3_c3a_press_broadcasts_same_snapshot() {
    let mut f = Fixture::new();
    f.t.runtime.open(View::Mac, f.session).unwrap();
    f.t.runtime.continue_to_dimensions(f.run_id()).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let mut ws = socket(&f).await;
        settled(&f, true).await;
        f.t.press(1, 1_000_000);
        let mut event = next_type(&mut ws, "measuring").await;
        event.as_object_mut().unwrap().remove("type");
        assert_eq!(event, json!(f.t.runtime.snapshot()));
    });
}
#[test]
fn mt3_c3b_status_broadcasts_tape_state() {
    let mut f = Fixture::new();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let mut ws = socket(&f).await;
        settled(&f, true).await;
        f.t.fake.status(TapeStatus::Reconnecting);
        f.t.pump();
        let event = next_type(&mut ws, "tape").await;
        assert_eq!(event["status"], "reconnecting");
        assert_eq!(event["text"], "Reconnecting…");
    });
}
#[test]
fn mt3_c4a_get_after_missed_socket_changes() {
    let mut f = Fixture::new();
    f.t.runtime.open(View::Mac, f.session).unwrap();
    f.t.runtime.continue_to_dimensions(f.run_id()).unwrap();
    f.t.press(1, 1_000_000);
    f.a.clock.advance(500);
    f.t.wake();
    f.t.runtime.choose(f.run_id(), "depth", None).unwrap();
    f.t.runtime
        .type_value(f.run_id(), "depth", None, "45,5")
        .unwrap();
    let (s, v) = f.get("/api/phone/v1/measuring");
    assert_eq!(s, 200);
    assert_eq!(v, json!(f.t.runtime.snapshot()));
    assert_eq!(stored(&f.a, f.item, "depth"), Some(json!("45.5")));
}

async fn socket(
    f: &Fixture,
) -> tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>> {
    tokio_tungstenite::connect_async(
        f.phone
            .ws_url(&format!("/api/phone/v1/ws?pair={}", f.token)),
    )
    .await
    .unwrap()
    .0
}
async fn settled(f: &Fixture, connected: bool) {
    for _ in 0..100 {
        if f.phone.server.connected_pairings().contains(&f.pairing) == connected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("socket state did not settle");
}
#[test]
fn mt3_c5a_last_phone_socket_has_exact_grace() {
    let mut f = Fixture::new();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let ws = socket(&f).await;
        settled(&f, true).await;
        f.open();
        drop(ws);
        settled(&f, false).await;
        f.a.clock.advance(59_999);
        f.t.wake();
        assert!(f.t.runtime.snapshot().run.is_some());
        f.a.clock.advance(1);
        f.t.wake();
        assert_eq!(
            f.t.runtime.snapshot().closed.unwrap().why,
            psm_core::domain::measuring::CloseReason::ViewsLeft
        );
    });
}
#[test]
fn mt3_c5b_reopen_same_pairing_cancels_grace() {
    let mut f = Fixture::new();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let ws = socket(&f).await;
        settled(&f, true).await;
        f.open();
        drop(ws);
        settled(&f, false).await;
        f.a.clock.advance(30_000);
        let _ws = socket(&f).await;
        settled(&f, true).await;
        f.a.clock.advance(60_000);
        f.t.wake();
        assert_eq!(
            f.t.runtime.snapshot().run.unwrap().views.phones,
            vec![f.pairing]
        );
    });
}
#[test]
fn mt3_c5c_mac_keeps_run_after_phone_grace() {
    let mut f = Fixture::new();
    f.t.runtime.open(View::Mac, f.session).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let ws = socket(&f).await;
        settled(&f, true).await;
        f.open();
        drop(ws);
        settled(&f, false).await;
        let before =
            f.a.events
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| matches!(e, psm_core::events::AppEvent::MeasuringChanged { .. }))
                .count();
        f.a.clock.advance(60_000);
        f.t.wake();
        let run = f.t.runtime.snapshot().run.unwrap();
        assert!(run.views.mac);
        assert!(run.views.phones.is_empty());
        let after =
            f.a.events
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| matches!(e, psm_core::events::AppEvent::MeasuringChanged { .. }))
                .count();
        assert_eq!(after, before + 1);
    });
}
#[test]
fn mt3_c5d_revoked_pairing_detaches_after_grace() {
    let mut f = Fixture::new();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let _ws = socket(&f).await;
        settled(&f, true).await;
        f.open();
        f.phone.server.close_pairing(f.pairing);
        settled(&f, false).await;
        f.a.clock.advance(60_000);
        f.t.wake();
        assert_eq!(
            f.t.runtime.snapshot().closed.unwrap().why,
            psm_core::domain::measuring::CloseReason::ViewsLeft
        );
    });
}

#[test]
fn mt3_c6a_phone_actions_write_through_mac_run() {
    let f = Fixture::new();
    counted(&f.a);
    f.open();
    let id = f.run_id();
    let post = |path: &str, b: Value| {
        let (s, v) = f.post(path, b, None);
        assert_eq!(s, 200, "{path}: {v}");
        assert!(v["measuring"].is_object());
        v
    };
    post("/api/phone/v1/measuring/continue", json!({"run_id":id}));
    post(
        "/api/phone/v1/measuring/choose",
        json!({"run_id":id,"key": "height"}),
    );
    post(
        "/api/phone/v1/measuring/type",
        json!({"run_id":id,"key": "depth","text":"45,5"}),
    );
    assert_eq!(stored(&f.a, f.item, "depth"), Some(json!("45.5")));
    post(
        "/api/phone/v1/measuring/choose",
        json!({"run_id":id,"key": "extension_lengths"}),
    );
    post(
        "/api/phone/v1/measuring/count",
        json!({"run_id":id,"key": "extension_lengths","count":2}),
    );
    post("/api/phone/v1/measuring/back", json!({"run_id":id}));
    let end = post("/api/phone/v1/measuring/done", json!({"run_id":id}));
    assert_eq!(end["measuring"]["closed"]["why"], "done");
    assert_eq!(
        f.a.history().state(f.session).undo.as_deref(),
        Some("Set Extension count")
    );
}
#[test]
fn mt3_c6b_bad_number_is_refused_without_write() {
    let f = Fixture::new();
    f.open();
    let id = f.run_id();
    f.post(
        "/api/phone/v1/measuring/continue",
        json!({"run_id":id}),
        None,
    );
    let before = f.t.runtime.snapshot();
    let (s, v) = f.post(
        "/api/phone/v1/measuring/type",
        json!({"run_id":id,"key": "depth","text":"abc"}),
        None,
    );
    assert_eq!(
        (s, v["error"]["code"].as_str()),
        (400, Some("invalid_number"))
    );
    assert_eq!(f.t.runtime.snapshot(), before);
    assert_eq!(stored(&f.a, f.item, "depth"), None);
}
#[test]
fn mt3_c6c_old_run_is_refused_without_change() {
    let f = Fixture::new();
    f.open();
    let old = f.run_id();
    f.t.runtime.done(old).unwrap();
    f.open();
    let before = f.t.runtime.snapshot();
    let (s, v) = f.post(
        "/api/phone/v1/measuring/type",
        json!({"run_id":old,"key": "depth","text":"88"}),
        None,
    );
    assert_eq!((s, v["error"]["code"].as_str()), (409, Some("run_changed")));
    assert_eq!(f.t.runtime.snapshot(), before);
    assert_eq!(stored(&f.a, f.item, "depth"), None);
}
#[test]
fn mt3_c6d_request_id_applies_type_once() {
    let f = Fixture::new();
    f.open();
    let id = f.run_id();
    f.post(
        "/api/phone/v1/measuring/continue",
        json!({"run_id":id}),
        None,
    );
    let body = json!({"run_id":id,"key": "depth","text":"88"});
    let first = f.post(
        "/api/phone/v1/measuring/type",
        body.clone(),
        Some("mt3-duplicate"),
    );
    let second = f.post("/api/phone/v1/measuring/type", body, Some("mt3-duplicate"));
    assert_eq!(first, second);
    assert_eq!(stored(&f.a, f.item, "depth"), Some(json!("88")));
    assert_eq!(
        f.a.history().state(f.session).undo.as_deref(),
        Some("Type Depth")
    );
}
#[test]
fn mt3_c7a_properties_equal_mac_read() {
    let f = Fixture::new();
    counted(&f.a);
    let (s, v) = f.get(&format!(
        "/api/phone/v1/measuring/properties?session_id={}",
        f.session
    ));
    assert_eq!(s, 200);
    assert_eq!(v, json!(f.t.runtime.properties(f.session).unwrap()));
}
#[test]
fn mt3_c7b_field_rejects_non_property_and_item_type_sets() {
    let f = Fixture::new();
    counted(&f.a);
    f.open();
    let id = f.run_id();
    let (s, v) = f.post(
        "/api/phone/v1/measuring/field",
        json!({"run_id":id,"key":"extensions","value":2}),
        None,
    );
    assert_eq!(s, 200, "{v}");
    assert!(v["properties"].is_object());
    assert_eq!(stored(&f.a, f.item, "extensions"), Some(json!(2)));
    assert_eq!(
        f.a.history().state(f.session).undo.as_deref(),
        Some("Edit Extension count")
    );
    let (s, v) = f.post(
        "/api/phone/v1/measuring/field",
        json!({"run_id":id,"key":"price","value":2}),
        None,
    );
    assert_eq!(
        (s, v["error"]["code"].as_str()),
        (400, Some("invalid_value"))
    );
    let (s, v) = f.post(
        "/api/phone/v1/measuring/item_type",
        json!({"run_id":id,"item_type":"table"}),
        None,
    );
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["properties"]["item_type"], "table");
    let (_, untyped) =
        f.a.items()
            .create_local("T-UNTYPED", "Untyped", "", None)
            .unwrap();
    f.a.store()
        .set_active_session_id(Some(untyped.session.id))
        .unwrap();
    let (s, opened) = f.post(
        "/api/phone/v1/measuring/open",
        json!({"session_id": untyped.session.id}),
        None,
    );
    assert_eq!(s, 200, "{opened}");
    let next = opened["measuring"]["run"]["run_id"].as_u64().unwrap();
    let (s, typed) = f.post(
        "/api/phone/v1/measuring/item_type",
        json!({"run_id":next,"item_type":"table"}),
        None,
    );
    assert_eq!(s, 200, "{typed}");
    assert_eq!(typed["properties"]["item_type"], "table");
}
#[test]
fn mt3_c7c_reconnect_calls_tape_port() {
    let f = Fixture::new();
    let (s, v) = f.post("/api/phone/v1/tape/reconnect", json!({}), None);
    assert_eq!((s, v), (200, json!({})));
    assert_eq!(
        f.t.fake.calls().last(),
        Some(&psm_testkit::fake_tape::TapeCall::Reconnect)
    );
}
