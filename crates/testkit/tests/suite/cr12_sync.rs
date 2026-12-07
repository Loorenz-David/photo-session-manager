//! CR12·U1 (`plans/CR12_fewer_trips_and_fixes.md`; `master_plan_corrections.md` §5 SY1, SY2,
//! SY4–SY6): rows CR12·C1–C6, HTTP requests and a WebSocket to `TestPhone` over a TestApp.
//! Fixture (as `lv2_phone_http.rs`'s): template Chair with A (final 1, shoot 2, an example), B
//! (final 2, shoot 1) and C (final 3, shoot 3); session S active with no photo; a paired phone.
use futures_util::StreamExt;
use psm_core::{
    domain::{
        composition::{CompositionKind, CompositionValues, Flip, Orientation, Rect, Shape},
        photo::{Classification, Photo},
    },
    ports::clock::Clock,
    services::{current_shot::Current, templates::TemplatesService},
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::phone::pairing::PhonePairings;
use psm_testkit::{
    TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, isolation::in_own_process, phone::TestPhone,
};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

const READY: &str = r#"{"timestamp":"2026-11-06T10:00:00.000Z","source":"sdk","event":"connection.ready","transport":"usb","model":"ILCE-7RM5","store_destination":"verified","store_value":"0x0003"}
"#;

// ---------------------------------------------------------------- HTTP

struct Resp {
    status: u16,
    headers: reqwest::header::HeaderMap,
    body: Vec<u8>,
}
impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|_| panic!("not JSON: {}", String::from_utf8_lossy(&self.body)))
    }
    fn header(&self, name: &str) -> String {
        self.headers
            .get(name)
            .map(|v| v.to_str().unwrap().to_owned())
            .unwrap_or_default()
    }
}
async fn send_async(
    method: &str,
    url: &str,
    bearer: Option<&str>,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Resp {
    let client = reqwest::Client::new();
    let mut request = match method {
        "POST" => client.post(url),
        _ => client.get(url),
    };
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let body = response.bytes().await.unwrap().to_vec();
    Resp {
        status,
        headers,
        body,
    }
}
fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}
fn send(method: &str, url: &str, bearer: Option<&str>, body: Option<Value>) -> Resp {
    block(send_async(method, url, bearer, &[], body))
}
/// `send` with request headers; the answer's headers are in the result.
fn head(url: &str, headers: &[(&str, &str)]) -> Resp {
    block(send_async("GET", url, None, headers, None))
}

// ---------------------------------------------------------------- socket

async fn connect(phone: &TestPhone, token: &str) -> Ws {
    let (ws, _) = connect_async(phone.ws_url(&format!("/api/phone/v1/ws?pair={token}")))
        .await
        .unwrap();
    ws
}
/// The text messages that arrive within `quiet` of each other.
async fn texts(ws: &mut Ws, quiet: Duration) -> Vec<Value> {
    let mut out = Vec::new();
    loop {
        match tokio::time::timeout(quiet, ws.next()).await {
            Ok(Some(Ok(Message::Text(t)))) => out.push(serde_json::from_str(t.as_str()).unwrap()),
            Ok(Some(Ok(_))) => {}
            _ => return out,
        }
    }
}
/// Reads until a text message passes `pred` (all messages read are returned, in order); panics
/// after 5 s.
async fn until(ws: &mut Ws, pred: impl Fn(&Value) -> bool) -> Vec<Value> {
    let end = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut out = Vec::new();
    loop {
        match tokio::time::timeout_at(end, ws.next()).await {
            Ok(Some(Ok(Message::Text(t)))) => {
                let value: Value = serde_json::from_str(t.as_str()).unwrap();
                let done = pred(&value);
                out.push(value);
                if done {
                    return out;
                }
            }
            Ok(Some(Ok(_))) => {}
            _ => panic!("no such message; read {out:?}"),
        }
    }
}
fn session_revs(messages: &[Value]) -> Vec<u64> {
    messages
        .iter()
        .filter(|m| m["type"] == "session")
        .map(|m| m["rev"].as_u64().unwrap())
        .collect()
}

// ---------------------------------------------------------------- fixture

struct Fx {
    a: TestApp,
    phone: TestPhone,
    token: String,
    s: i64,
    /// A, B, C
    ids: [i64; 3],
}
impl Fx {
    fn url(&self, path: &str) -> String {
        self.phone.url(path)
    }
    fn get(&self, path: &str) -> Resp {
        send("GET", &self.url(path), Some(&self.token), None)
    }
    fn post(&self, path: &str, body: Value) -> Resp {
        send("POST", &self.url(path), Some(&self.token), Some(body))
    }
    /// A photo arrived in `container` (made current first), held no longer.
    fn fill(&self, container: i64, n: u32) -> i64 {
        self.a
            .app
            .camera_runtime
            .current_shots()
            .set(
                self.a.store(),
                self.a.events.as_ref(),
                self.s,
                Current::Shot(container),
                self.a.clock.now_ms(),
            )
            .unwrap();
        let id = arrive(&self.a, self.s, n);
        self.a.clock.advance(301_000);
        id
    }
    fn shot<'v>(&self, view: &'v Value, container: i64) -> &'v Value {
        view["shots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["container_id"] == container)
            .unwrap()
    }
}
fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn example(a: &TestApp, name: &str, rgb: [u8; 3]) -> std::path::PathBuf {
    let path = a.app.paths.root.join(name);
    image::RgbImage::from_pixel(300, 200, image::Rgb(rgb))
        .save(&path)
        .unwrap();
    path
}
fn arrive(a: &TestApp, s: i64, n: u32) -> i64 {
    let path = a.arrival_photo(s, &format!("DSC{n:05}.ARW")).unwrap();
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
        .id
}
fn fixture_with(a: TestApp) -> Fx {
    let t = templates(&a).create("Chair").unwrap();
    let ex = example(&a, "example-a.jpg", [120, 90, 50]);
    let t = templates(&a).container_add(t.id, Some(&ex)).unwrap();
    let t = templates(&a).container_add(t.id, None).unwrap();
    let t = templates(&a).container_add(t.id, None).unwrap();
    let ids = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    templates(&a)
        .shooting_order_set(t.id, &[ids[1], ids[0], ids[2]])
        .unwrap();
    let s = a
        .items()
        .create_local("CR12-SYNC", "Oak Lounge Chair", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    Fx {
        a,
        phone,
        token,
        s,
        ids,
    }
}
fn fixture() -> Fx {
    fixture_with(TestApp::with_camera().unwrap())
}

// ---- CR12·C1: the session revision ----

#[test]
fn cr12_c1a_session_and_messages_carry_a_growing_revision() {
    let f = fixture();
    let [_, cb, _] = f.ids;
    let r0 = f.get("/api/phone/v1/session").json();
    assert_eq!(r0["session"]["id"], f.s);
    let rev0 = r0["rev"].as_u64().expect("integer rev");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let mut ws = rt.block_on(connect(&f.phone, &f.token));
    rt.block_on(texts(&mut ws, Duration::from_millis(200)));
    // B is the current shot (the first to shoot); choosing it again is announced all the same.
    let r = f.post(
        "/api/phone/v1/current",
        json!({"session_id": f.s, "container_id": cb}),
    );
    assert_eq!(r.status, 200);
    let m = rt.block_on(until(&mut ws, |v| v["type"] == "session"));
    let m_rev = m.last().unwrap()["rev"].as_u64().unwrap();
    assert!(m_rev > rev0, "message rev {m_rev} after GET rev {rev0}");
    let r1 = f.get("/api/phone/v1/session").json();
    assert!(r1["rev"].as_u64().unwrap() >= m_rev, "{r1}");
}

#[test]
fn cr12_c1b_the_revision_starts_at_the_clock_times_1000() {
    let a = TestApp::with_camera().unwrap();
    let t = a.clock.now_ms();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let r = send(
        "GET",
        &phone.url("/api/phone/v1/session"),
        Some(&token),
        None,
    );
    let rev = r.json()["rev"].as_u64().unwrap();
    assert!(rev >= (t as u64) * 1000, "rev {rev} < {t} × 1000");
}

#[test]
fn cr12_c1c_no_session_has_a_null_session_and_a_revision() {
    let f = fixture();
    f.a.sessions().deactivate().unwrap();
    let v = f.get("/api/phone/v1/session").json();
    assert!(v["session"].is_null(), "{v}");
    assert!(v["rev"].is_u64(), "{v}");
}

// ---- CR12·C2: the action answers carry the new session ----

#[test]
fn cr12_c2a_current_answers_with_the_session_and_the_revision() {
    let f = fixture();
    let [ca, cb, _] = f.ids;
    // The current shot is B (shoot 1, empty); A first, so choosing B is a change.
    f.post(
        "/api/phone/v1/current",
        json!({"session_id": f.s, "container_id": ca}),
    );
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let mut ws = rt.block_on(connect(&f.phone, &f.token));
    rt.block_on(texts(&mut ws, Duration::from_millis(200)));
    let r = f.post(
        "/api/phone/v1/current",
        json!({"session_id": f.s, "container_id": cb}),
    );
    assert_eq!(r.status, 200);
    let v = r.json();
    assert_eq!(v["ok"], true);
    assert_eq!(
        v["session"]["current"],
        json!({"kind": "shot", "container_id": cb})
    );
    let m = rt.block_on(until(&mut ws, |v| v["type"] == "session"));
    let m_rev = *session_revs(&m).last().unwrap();
    assert!(
        v["rev"].as_u64().unwrap() >= m_rev,
        "{} < {m_rev}",
        v["rev"]
    );
}

#[test]
fn cr12_c2b_retake_answers_with_the_session() {
    let f = fixture();
    let [ca, _, _] = f.ids;
    f.fill(ca, 101);
    let r = f.post(
        "/api/phone/v1/retake",
        json!({"session_id": f.s, "container_id": ca}),
    );
    assert_eq!(r.status, 200);
    let v = r.json();
    assert_eq!(v["ok"], true);
    assert!(v["rev"].is_u64(), "{v}");
    assert!(f.shot(&v["session"], ca)["photo"].is_null(), "{v}");
    assert_eq!(
        v["session"]["current"],
        json!({"kind": "shot", "container_id": ca})
    );
}

#[test]
fn cr12_c2c_move_answers_with_the_session() {
    let f = fixture();
    let [ca, cb, _] = f.ids;
    let p = f.fill(ca, 101);
    let r = f.post(
        &format!("/api/phone/v1/photos/{p}/move"),
        json!({"session_id": f.s, "target": {"kind": "container", "container_id": cb}}),
    );
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let v = r.json();
    assert_eq!(f.shot(&v["session"], cb)["photo"]["photo_id"], p);
    assert!(f.shot(&v["session"], ca)["photo"].is_null(), "{v}");
}

#[test]
fn cr12_c2d_classify_answers_with_the_session() {
    let f = fixture();
    let [ca, _, _] = f.ids;
    let p = f.fill(ca, 101);
    let r = f.post(
        &format!("/api/phone/v1/photos/{p}/classify"),
        json!({"session_id": f.s, "to": "condition"}),
    );
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let v = r.json();
    let condition = v["session"]["condition"].as_array().unwrap();
    assert_eq!(condition.last().unwrap()["photo_id"], p);
    assert!(f.shot(&v["session"], ca)["photo"].is_null(), "{v}");
}

#[test]
fn cr12_c2e_delete_answers_with_the_session() {
    let f = fixture();
    let [ca, _, _] = f.ids;
    let p = f.fill(ca, 101);
    assert_eq!(
        f.post(
            &format!("/api/phone/v1/photos/{p}/classify"),
            json!({"session_id": f.s, "to": "condition"}),
        )
        .status,
        200
    );
    let r = f.post(
        &format!("/api/phone/v1/photos/{p}/delete"),
        json!({"session_id": f.s}),
    );
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let v = r.json();
    assert_eq!(v["ok"], true);
    assert!(
        !v["session"]["condition"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["photo_id"] == p),
        "{v}"
    );
}

// ---- CR12·C3: composition, capture, refusals ----

/// `lv10_phone_composition.rs`'s fixture: S1 active, photo P Main with a 2560 × 1707 adjusted
/// preview (the composition's frame).
fn composition_fixture() -> (TestApp, TestPhone, String, i64, Photo) {
    let a = TestApp::with_fake_document().unwrap();
    let s = a
        .items()
        .create_local("S1", "S1", "object", None)
        .unwrap()
        .1
        .session
        .id;
    let photo = a.add_photo(s, "a.ARW").unwrap();
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.app.previews.request_initial(&photo.raw_path).unwrap();
    let job = a
        .fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .unwrap()
        .0
        .clone();
    a.complete_render_with(&job, &SyntheticJpeg::rgb(2560, 1707, [200, 100, 50]))
        .unwrap();
    a.review().classify(photo.id, Classification::Main).unwrap();
    a.sessions().activate(s).unwrap();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    (a, phone, token, s, photo)
}
fn saved_values() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Square,
        orientation: Orientation::Turned,
        quarter_turns: 1,
        flip: Flip::Horizontal,
        straighten: 2.5,
        rect: Rect {
            x: 0.1,
            y: 0.3,
            w: 0.8,
            h: 1365.6 / 2560.0,
        },
    }
}

#[test]
fn cr12_c3a_a_composition_save_answers_with_the_session() {
    let (_a, phone, token, s, p) = composition_fixture();
    let r = send(
        "POST",
        &phone.url(&format!("/api/phone/v1/photos/{}/composition", p.id)),
        Some(&token),
        Some(json!({"session_id": s, "revision": 0, "values": saved_values()})),
    );
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let v = r.json();
    assert_eq!(v["revision"], 1);
    assert!(v["rev"].is_u64(), "{v}");
    let image = v["session"]["extras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["photo_id"] == p.id)
        .unwrap()
        .clone();
    assert_eq!(
        image["composition"]["rect"],
        serde_json::to_value(saved_values().rect).unwrap()
    );
}

#[test]
fn cr12_c3b_a_composition_reset_answers_with_the_session() {
    let (_a, phone, token, s, p) = composition_fixture();
    let save = send(
        "POST",
        &phone.url(&format!("/api/phone/v1/photos/{}/composition", p.id)),
        Some(&token),
        Some(json!({"session_id": s, "revision": 0, "values": saved_values()})),
    );
    assert_eq!(save.status, 200);
    let r = send(
        "POST",
        &phone.url(&format!("/api/phone/v1/photos/{}/composition/reset", p.id)),
        Some(&token),
        Some(json!({"session_id": s, "revision": 1})),
    );
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let v = r.json();
    assert_eq!(v["revision"], 2);
    assert!(v["session"].is_object(), "{v}");
}

#[test]
fn cr12_c3c_capture_answers_with_its_rev_and_its_message_counts_the_binding() {
    let f = fixture_with(TestApp::with_camera_script(READY).unwrap());
    let end = Instant::now() + Duration::from_secs(5);
    while !f
        .a
        .camera_status()
        .is_ok_and(|s| matches!(s, psm_core::domain::camera::CameraStatus::Connected { .. }))
    {
        assert!(Instant::now() < end, "camera did not connect");
        f.a.tick(0).unwrap();
        thread::sleep(Duration::from_millis(10));
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let mut ws = rt.block_on(connect(&f.phone, &f.token));
    rt.block_on(texts(&mut ws, Duration::from_millis(200)));
    let r = f.post("/api/phone/v1/capture", json!({"session_id": f.s}));
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let v = r.json();
    let id = v["capture_id"].as_str().expect("capture_id").to_owned();
    assert!(v["rev"].is_u64(), "{v}");
    // CR15 SF2: the capture's answer builds no session view.
    assert!(v.get("session").is_none(), "{v}");
    f.a.inject(
        "capture.exposed",
        json!({"capture_id": id, "success": true, "transport": "wifi", "association": "pending"}),
    )
    .unwrap();
    let exposed = |m: &Value| m["type"] == "capture" && m["state"] == "exposed";
    let mut read = Vec::new();
    let end = Instant::now() + Duration::from_secs(10);
    while !read.iter().any(exposed) {
        assert!(Instant::now() < end, "no capture message: {read:?}");
        f.a.tick(0).unwrap();
        read.extend(rt.block_on(texts(&mut ws, Duration::from_millis(30))));
    }
    let at = read.iter().position(exposed).unwrap();
    let capture = read[at].clone();
    let binding = session_revs(&read[..at]);
    assert!(!binding.is_empty(), "no session message before {capture}");
    assert!(
        capture["rev"].as_u64().unwrap() >= *binding.last().unwrap(),
        "{capture} before the binding's {binding:?}"
    );
}

#[test]
fn cr12_c3d_a_refusal_keeps_the_error_body() {
    let f = fixture();
    let [ca, _, _] = f.ids;
    f.fill(ca, 101);
    let r = f.post(
        "/api/phone/v1/current",
        json!({"session_id": f.s, "container_id": ca}),
    );
    assert_eq!(r.status, 409);
    let v = r.json();
    let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    assert_eq!(keys, vec!["error"]);
    let mut error: Vec<&String> = v["error"].as_object().unwrap().keys().collect();
    error.sort();
    assert_eq!(error, vec!["code", "message"]);
    assert_eq!(v["error"]["code"], "shot_filled");
}

// ---- CR12·C4: cache headers ----

#[test]
fn cr12_c4a_hashed_assets_are_immutable() {
    let f = fixture();
    let r = head(&f.url("/assets/app.js"), &[]);
    assert_eq!(r.status, 200);
    assert_eq!(
        r.header("cache-control"),
        "public, max-age=31536000, immutable"
    );
}

#[test]
fn cr12_c4b_the_page_is_revalidated_by_its_etag() {
    let f = fixture();
    let page = f.phone.web_root().join("phone.html");
    let meta = page.metadata().unwrap();
    let modified = meta
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let first = head(&f.url("/phone/"), &[]);
    assert_eq!(first.status, 200);
    assert_eq!(first.header("cache-control"), "no-cache");
    let tag = first.header("etag");
    assert_eq!(tag, format!("\"{}-{modified}\"", meta.len()));
    let second = head(&f.url("/phone/"), &[("if-none-match", tag.as_str())]);
    assert_eq!(second.status, 304);
    assert!(second.body.is_empty());
    let third = head(&f.url("/phone/"), &[("if-none-match", "\"1-2\"")]);
    assert_eq!(third.status, 200);
}

#[test]
fn cr12_c4c_a_preview_is_kept_only_under_its_current_version() {
    let f = fixture();
    let [ca, _, _] = f.ids;
    let p = f.fill(ca, 101);
    let preview = f.phone.dir.path().join("preview-a.jpg");
    std::fs::write(&preview, b"preview bytes of A").unwrap();
    rusqlite::Connection::open(f.a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE photos SET adjusted_preview_path=?1 WHERE id=?2",
            rusqlite::params![preview.to_string_lossy(), p],
        )
        .unwrap();
    let view = f.get("/api/phone/v1/session").json();
    let v = f.shot(&view["session"], ca)["photo"]["preview"]
        .as_str()
        .unwrap()
        .to_owned();
    let url = |q: &str| {
        f.url(&format!(
            "/api/phone/v1/photos/{p}/preview?pair={}{q}",
            f.token
        ))
    };
    let current = head(&url(&format!("&v={v}")), &[]);
    let none = head(&url(""), &[]);
    let stale = head(&url("&v=stale"), &[]);
    assert_eq!(
        [
            (current.status, current.header("cache-control")),
            (none.status, none.header("cache-control")),
            (stale.status, stale.header("cache-control")),
        ],
        [
            (200, "private, max-age=31536000, immutable".to_owned()),
            (200, "no-store".to_owned()),
            (200, "no-store".to_owned()),
        ]
    );
}

#[test]
fn cr12_c4d_an_example_carries_its_version() {
    let f = fixture();
    let [ca, cb, _] = f.ids;
    let view = f.get("/api/phone/v1/session").json();
    let version = f.shot(&view["session"], ca)["example_version"]
        .as_str()
        .expect("A's example_version")
        .to_owned();
    assert!(f.shot(&view["session"], cb)["example_version"].is_null());
    let r = head(
        &f.url(&format!(
            "/api/phone/v1/containers/{ca}/example?pair={}&v={version}",
            f.token
        )),
        &[],
    );
    assert_eq!(r.status, 200);
    assert_eq!(
        r.header("cache-control"),
        "private, max-age=31536000, immutable"
    );
    let other = example(&f.a, "example-a2.jpg", [10, 200, 30]);
    templates(&f.a).container_example_set(ca, &other).unwrap();
    // CR15 SA3 (c): a template edit announces no `session` message; a read shows it once the
    // reused view's age bound has passed.
    f.a.clock
        .advance(psm_integrations::phone::view_cache::VIEW_CACHE_MS + 1);
    let after = f.get("/api/phone/v1/session").json();
    let replaced = f.shot(&after["session"], ca)["example_version"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(replaced, version);
}

#[test]
fn cr12_c4e_icon_manifest_and_errors() {
    let f = fixture();
    let icon = f.phone.web_root().join("phone/icon.png");
    std::fs::create_dir_all(icon.parent().unwrap()).unwrap();
    std::fs::write(&icon, b"png").unwrap();
    let icon = head(&f.url("/phone/icon.png"), &[]);
    let manifest = head(
        &f.url(&format!("/phone/manifest.webmanifest?pair={}", f.token)),
        &[],
    );
    // A photo of another session: 404.
    let [ca, _, _] = f.ids;
    let p = f.fill(ca, 101);
    let other =
        f.a.items()
            .create_local("CR12-OTHER", "Other", "Chair", None)
            .unwrap()
            .1
            .session
            .id;
    f.a.sessions().activate(other).unwrap();
    let error = head(
        &f.url(&format!(
            "/api/phone/v1/photos/{p}/preview?pair={}",
            f.token
        )),
        &[],
    );
    assert_eq!(
        [
            (icon.status, icon.header("cache-control")),
            (manifest.status, manifest.header("cache-control")),
            (error.status, error.header("cache-control")),
        ],
        [
            (200, "public, max-age=86400".to_owned()),
            (200, "no-store".to_owned()),
            (404, "no-store".to_owned()),
        ]
    );
}

// ---- CR12·C5: a picture request writes the pairing at most once a minute ----

fn last_seen(f: &Fx) -> Option<i64> {
    PhonePairings::new(f.a.store(), f.a.clock.as_ref())
        .list()
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
        .last_seen_at
}
fn preview_request(f: &Fx, p: i64) {
    let r = send(
        "GET",
        &f.url(&format!("/api/phone/v1/photos/{p}/preview")),
        Some(&f.token),
        None,
    );
    assert!(r.status == 200 || r.status == 404, "{}", r.status);
}
/// A photo in A and the clock moved on, so the first request below writes `last_seen_at`.
fn seen_fixture() -> (Fx, i64, i64) {
    let f = fixture();
    let [ca, _, _] = f.ids;
    let p = f.fill(ca, 101);
    f.a.clock.advance(120_000);
    let t = f.a.clock.now_ms();
    (f, p, t)
}

#[test]
fn cr12_c5a_picture_requests_within_a_minute_write_nothing() {
    let (f, p, t) = seen_fixture();
    let mut seen = Vec::new();
    for offset in [0, 10_000, 50_000] {
        f.a.clock.advance(t + offset - f.a.clock.now_ms());
        preview_request(&f, p);
        seen.push(last_seen(&f));
    }
    assert_eq!(seen, vec![Some(t), Some(t), Some(t)]);
}

#[test]
fn cr12_c5b_a_request_a_minute_later_writes_again() {
    let (f, p, t) = seen_fixture();
    preview_request(&f, p);
    assert_eq!(last_seen(&f), Some(t));
    f.a.clock.advance(61_000);
    preview_request(&f, p);
    assert_eq!(last_seen(&f), Some(t + 61_000));
}

// ---- CR12·C6: every phone.request line has its time ----

#[derive(Clone)]
struct Log(Arc<Mutex<Vec<u8>>>);
struct LogWriter(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Log {
    fn capture() -> Self {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let target = buf.clone();
        tracing_subscriber::fmt()
            .with_writer(move || LogWriter(target.clone()))
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .try_init()
            .unwrap();
        Self(buf)
    }
    fn lines(&self, name: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        let needle = format!("{name} ");
        text.lines()
            .filter_map(|l| l.find(&needle).map(|i| l[i..].to_owned()))
            .collect()
    }
}

#[test]
fn cr12_c6a_every_phone_request_line_has_its_time() {
    in_own_process(
        module_path!(),
        "cr12_c6a_every_phone_request_line_has_its_time",
        || {
            let log = Log::capture();
            let f = fixture();
            let [ca, _, _] = f.ids;
            let p = f.fill(ca, 101);
            assert_eq!(f.get("/api/phone/v1/session").status, 200);
            preview_request(&f, p);
            let refused = f.post(
                "/api/phone/v1/current",
                json!({"session_id": f.s, "container_id": ca}),
            );
            assert_eq!(refused.status, 409);
            let lines = log.lines("phone.request");
            let routes = [
                "route=/api/phone/v1/session status=200",
                "route=/api/phone/v1/photos/{id}/preview status=",
                "route=/api/phone/v1/current status=409",
            ];
            for route in routes {
                let line = lines
                    .iter()
                    .find(|l| l.contains(route))
                    .unwrap_or_else(|| panic!("no {route} in {lines:?}"));
                let ms = line
                    .split_whitespace()
                    .find_map(|pair| pair.strip_prefix("ms="))
                    .unwrap_or_else(|| panic!("no ms= in {line}"));
                assert!(
                    !ms.is_empty() && ms.chars().all(|c| c.is_ascii_digit()),
                    "{line}"
                );
            }
        },
    );
}
