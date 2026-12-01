//! CR19 U2 (`plans/CR19_shutter_always_fires_and_number_conditions.md`; `master_plan_corrections.md` §5
//! FH4, NR5, NR6, AX1; book 10J LV-D25): rows CR19·C4–C6 through `TestPhone` over a TestApp with the
//! direct camera connected (the fake helper: its recorded stdin, injected helper lines).
//!
//! Fixture (`cr15_shutter_first.rs`'s U1): T3 with shooting order B, A, C; A and C hold photos; the
//! current shot is B, so the next not taken after B (bound) is Free, never B itself.
use futures_util::StreamExt;
use psm_core::{
    domain::camera::{CameraStatus, Exposure},
    events::AppEvent,
    ports::clock::Clock,
    services::{
        camera::CameraService,
        current_shot::Current,
        template_placement::{self, HandAction, MoveTarget},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::camera::sidecar::protocol::SidecarEvent;
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

const READY: &str = r#"{"timestamp":"2026-11-06T10:00:00.000Z","source":"sdk","event":"connection.ready","transport":"usb","model":"ILCE-7RM5","store_destination":"verified","store_value":"0x0003"}
"#;

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

// ---------------------------------------------------------------- HTTP

struct Resp {
    status: u16,
    body: Vec<u8>,
}
impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|_| panic!("not JSON: {}", String::from_utf8_lossy(&self.body)))
    }
}
async fn post_async(url: String, bearer: String, body: Value) -> Resp {
    let response = reqwest::Client::new()
        .post(&url)
        .bearer_auth(bearer)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    let body = response.bytes().await.unwrap().to_vec();
    Resp { status, body }
}
fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}

// ---------------------------------------------------------------- fixture

fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn set(a: &TestApp, s: i64, target: Current) {
    a.app
        .camera_runtime
        .current_shots()
        .set(a.store(), a.events.as_ref(), s, target, a.clock.now_ms())
        .unwrap();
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
/// `cr15_shutter_first.rs`'s U1: the session and [A, B, C] (shooting order B, A, C; A and C taken).
fn build_u1(a: &TestApp) -> (i64, [i64; 3]) {
    let t = templates(a).create("Chair").unwrap();
    let t = (0..3).fold(t, |t, _| templates(a).container_add(t.id, None).unwrap());
    let [ca, cb, cc] = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    templates(a)
        .shooting_order_set(t.id, &[cb, ca, cc])
        .unwrap();
    let s = a
        .items()
        .create_local("CR19-S", "CR19-S", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    set(a, s, Current::Shot(ca));
    arrive(a, s, 100);
    set(a, s, Current::Shot(cc));
    arrive(a, s, 101);
    for i in 0..3 {
        set(a, s, Current::Free);
        arrive(a, s, 110 + i);
    }
    for i in 0..3 {
        set(a, s, Current::Free);
        let e = arrive(a, s, 120 + i);
        template_placement::move_to(
            &HandAction {
                store: a.store(),
                clock: a.clock.as_ref(),
                events: a.events.as_ref(),
                history: a.app.history.as_ref(),
                shots: a.app.camera_runtime.current_shots(),
            },
            e,
            MoveTarget::ExtraEnd,
        )
        .unwrap();
    }
    (s, [ca, cb, cc])
}

struct F {
    a: TestApp,
    phone: TestPhone,
    token: String,
    s: i64,
    /// A, B, C
    ids: [i64; 3],
}

impl F {
    /// U1 on a connected camera, the current shot B, a paired phone.
    fn new() -> Self {
        let a = TestApp::with_camera_script(READY).unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while !a
            .camera_status()
            .is_ok_and(|s| matches!(s, CameraStatus::Connected { .. }))
        {
            assert!(Instant::now() < end, "camera did not connect");
            a.tick(0).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
        let (s, ids) = build_u1(&a);
        a.clock.advance(310_000);
        set(&a, s, Current::Shot(ids[1]));
        let phone = TestPhone::start(&a);
        let token = phone.pair(&a);
        Self {
            a,
            phone,
            token,
            s,
            ids,
        }
    }
    fn post(&self, path: &str, body: Value) -> Resp {
        block(post_async(self.phone.url(path), self.token.clone(), body))
    }
    /// `POST /capture` with `body`; its `capture_id`.
    fn capture(&self, body: Value) -> String {
        let r = self.post("/api/phone/v1/capture", body);
        assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
        r.json()["capture_id"]
            .as_str()
            .expect("capture_id")
            .to_owned()
    }
    /// A phone capture naming container `c`.
    fn capture_naming(&self, c: i64) -> String {
        self.capture(json!({"session_id": self.s, "shot": {"container_id": c}}))
    }
    /// The helper's `capture id=…` lines without the protocol's `cmd_id`.
    fn captures(&self) -> Vec<String> {
        self.a
            .fake_sidecar_recording()
            .stdin
            .into_iter()
            .map(|(_, line)| line)
            .filter(|line| line.starts_with("capture id="))
            .map(|line| line.split(" cmd_id=").next().unwrap_or_default().to_owned())
            .collect()
    }
    /// The helper's line for capture `id` (waits up to 5 s).
    fn capture_line(&self, id: &str) -> String {
        let head = format!("capture id={id} ");
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(line) = self.captures().into_iter().find(|l| l.starts_with(&head)) {
                return line;
            }
            assert!(Instant::now() < end, "no {head}");
            thread::sleep(Duration::from_millis(10));
        }
    }
    /// Injects a helper line and returns once the runtime applied it (`seen` matches it).
    fn inject_applied(&self, event: &str, fields: Value, seen: impl Fn(&SidecarEvent) -> bool) {
        let before = self
            .a
            .camera_runtime()
            .sidecar_events()
            .iter()
            .filter(|e| seen(&e.event))
            .count();
        self.a.inject(event, fields).unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while self
            .a
            .camera_runtime()
            .sidecar_events()
            .iter()
            .filter(|e| seen(&e.event))
            .count()
            == before
        {
            assert!(Instant::now() < end, "{event} did not arrive");
            self.a.tick(0).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
        // A tick on another thread that read it has applied it once this one (serialised) returns.
        self.a.tick(0).unwrap();
    }
    /// `POST /focus` at the centre; its `focus_id`.
    fn focus_request(&self) -> String {
        let r = self.post(
            "/api/phone/v1/focus",
            json!({"session_id": self.s, "x": 0.5, "y": 0.5}),
        );
        assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
        r.json()["focus_id"].as_str().expect("focus_id").to_owned()
    }
    /// The helper's `focus.result focused` for `id`.
    fn focused(&self, id: &str) {
        self.inject_applied(
            "focus.result",
            json!({"cmd_id": id, "x": 320, "y": 240, "af": "focused", "point_set": true, "total_ms": 5}),
            |e| matches!(e, SidecarEvent::FocusResult { cmd_id, .. } if cmd_id == id),
        );
    }
    /// The helper's `focus.hold` for `id` (`fields` beside `cmd_id`).
    fn hold(&self, id: &str, mut fields: Value) {
        fields["cmd_id"] = json!(id);
        self.inject_applied(
            "focus.hold",
            fields,
            |e| matches!(e, SidecarEvent::FocusHold { cmd_id, .. } if cmd_id == id),
        );
    }
    /// C4(a)'s first three steps: `POST /focus`, `focus.result focused`, `focus.hold started`.
    fn tap_and_hold(&self) -> String {
        let id = self.focus_request();
        self.focused(&id);
        self.hold(&id, json!({"state": "started"}));
        id
    }
    /// The exposure rows of capture `id`.
    fn rows(&self, id: &str) -> Vec<Exposure> {
        self.a
            .ledger()
            .exposures(None)
            .unwrap()
            .into_iter()
            .filter(|e| e.capture_id.as_deref() == Some(id))
            .collect()
    }
    /// The helper's `capture.exposed` for `id` (`association` as given); returns once `n` rows of
    /// that capture exist.
    fn exposed(&self, id: &str, association: &str, n: usize) -> Vec<Exposure> {
        self.a
            .inject(
                "capture.exposed",
                json!({"capture_id": id, "success": true, "transport": "wifi", "association": association}),
            )
            .unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let rows = self.rows(id);
            if rows.len() >= n {
                return rows;
            }
            assert!(Instant::now() < end, "exposure {n} of {id} was not bound");
            self.a.tick(0).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    }
    fn current(&self) -> Option<Current> {
        self.a
            .app
            .camera_runtime
            .current_shots()
            .current(self.a.store(), self.s, self.a.clock.now_ms())
            .unwrap()
    }
    fn not_taken(&self) -> Vec<String> {
        self.a
            .events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter_map(|e| match e {
                AppEvent::CaptureNotTaken { capture_id } => Some(capture_id.clone()),
                _ => None,
            })
            .collect()
    }
}

// ---------------------------------------------------------------- log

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
struct Log(Arc<Mutex<Vec<u8>>>);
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
    /// The lines that contain `<name> `, from `name` on.
    fn lines(&self, name: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        let needle = format!("{name} ");
        text.lines()
            .filter_map(|l| l.find(&needle).map(|i| l[i..].to_owned()))
            .collect()
    }
    /// The app's `name` lines for capture `id` (`capture=<id>`; not the helper's `camera.event`).
    fn of(&self, name: &str, id: &str) -> Vec<String> {
        let field = format!(" capture={id}");
        self.lines(name)
            .into_iter()
            .filter(|l| l.contains(&field))
            .collect()
    }
}

// ---------------------------------------------------------------- CR19·C4: the held focus decides `af`

#[test]
fn cr19_c4a_the_held_focus_fires_without_focusing_once() {
    in_own_process(
        module_path!(),
        "cr19_c4a_the_held_focus_fires_without_focusing_once",
        || {
            let log = Log::capture();
            let f = F::new();
            f.tap_and_hold();
            f.a.clock.advance(9_999);
            let first = f.capture(json!({"session_id": f.s}));
            assert_eq!(f.capture_line(&first), format!("capture id={first} af=0"));
            assert_eq!(
                log.of("capture.request", &first),
                vec![format!(
                    "capture.request capture={first} af=0 focus_age_ms=9999"
                )]
            );
            let second = f.capture(json!({"session_id": f.s}));
            assert_eq!(f.capture_line(&second), format!("capture id={second} af=1"));
        },
    );
}

#[test]
fn cr19_c4b_a_success_without_a_hold_focuses() {
    in_own_process(
        module_path!(),
        "cr19_c4b_a_success_without_a_hold_focuses",
        || {
            let log = Log::capture();
            let f = F::new();
            let focus = f.focus_request();
            f.focused(&focus);
            let id = f.capture(json!({"session_id": f.s}));
            assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
            assert_eq!(
                log.of("capture.request", &id),
                vec![format!("capture.request capture={id} af=1 focus_age_ms=-")]
            );
        },
    );
}

#[test]
fn cr19_c4c_an_ended_hold_focuses() {
    let f = F::new();
    let focus = f.tap_and_hold();
    f.hold(&focus, json!({"state": "ended", "reason": "timeout"}));
    let id = f.capture(json!({"session_id": f.s}));
    assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
}

#[test]
fn cr19_c4d_the_macs_take_photo_follows_the_hold() {
    let f = F::new();
    f.tap_and_hold();
    let id = CameraService::new(f.a.app.camera.as_ref(), f.a.app.health.as_ref())
        .capture()
        .unwrap()
        .0;
    assert_eq!(f.capture_line(&id), format!("capture id={id} af=0"));
}

#[test]
fn cr19_c4e_a_stopped_live_view_forgets_the_hold() {
    let f = F::new();
    f.tap_and_hold();
    f.inject_applied(
        "liveview.stopped",
        json!({"epoch": 1, "reason": "session_closed", "frames": 0, "repeats": 0, "errors": 0}),
        |e| matches!(e, SidecarEvent::LiveviewStopped { .. }),
    );
    let id = f.capture(json!({"session_id": f.s}));
    assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
}

// ---------------------------------------------------------------- CR19·C5: not taken, and the retry

async fn connect(phone: &TestPhone, token: &str) -> Ws {
    let (ws, _) = connect_async(phone.ws_url(&format!("/api/phone/v1/ws?pair={token}")))
        .await
        .unwrap();
    ws
}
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

#[test]
fn cr19_c5a_not_taken_reaches_the_phone_and_the_mac_and_moves_nothing() {
    in_own_process(
        module_path!(),
        "cr19_c5a_not_taken_reaches_the_phone_and_the_mac_and_moves_nothing",
        || {
            let log = Log::capture();
            let f = F::new();
            let cb = f.ids[1];
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap();
            let mut ws = rt.block_on(connect(&f.phone, &f.token));
            rt.block_on(texts(&mut ws, Duration::from_millis(200)));
            assert_eq!(f.current(), Some(Current::Shot(cb)));
            let id = f.capture_naming(cb);
            f.capture_line(&id);
            f.inject_applied(
                "capture.not_exposed",
                json!({"capture_id": id, "retried": true, "waited_ms": 1500}),
                |e| matches!(e, SidecarEvent::CaptureNotExposed { .. }),
            );
            let failed = |m: &Value| {
                m["type"] == "capture" && m["capture_id"] == json!(id) && m["state"] == "failed"
            };
            let mut read = Vec::new();
            let end = Instant::now() + Duration::from_secs(10);
            while !read.iter().any(failed) {
                assert!(Instant::now() < end, "no failed capture message: {read:?}");
                f.a.tick(0).unwrap();
                read.extend(rt.block_on(texts(&mut ws, Duration::from_millis(30))));
            }
            assert_eq!(f.not_taken(), vec![id.clone()]);
            assert_eq!(
                log.of("capture.not_taken", &id),
                vec![format!("capture.not_taken capture={id} retried=1")]
            );
            assert_eq!(f.current(), Some(Current::Shot(cb)));
            assert!(f.rows(&id).is_empty());
        },
    );
}

#[test]
fn cr19_c5b_the_retry_that_worked_takes_one_shot() {
    in_own_process(
        module_path!(),
        "cr19_c5b_the_retry_that_worked_takes_one_shot",
        || {
            let log = Log::capture();
            let f = F::new();
            let cb = f.ids[1];
            let id = f.capture_naming(cb);
            f.capture_line(&id);
            f.inject_applied(
                "capture.retry_af",
                json!({"capture_id": id, "skipped": false, "waited_ms": 1500}),
                |e| matches!(e, SidecarEvent::CaptureRetryAf { .. }),
            );
            let rows = f.exposed(&id, "latest_release_provisional", 1);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].shot.unwrap().container_id, Some(cb));
            let head = format!("capture id={id} ");
            assert_eq!(
                f.captures().iter().filter(|l| l.starts_with(&head)).count(),
                1
            );
            // The next not taken after B (A and C hold photos): none, so Free.
            assert_eq!(f.current(), Some(Current::Free));
            assert_eq!(
                log.of("capture.retry_af", &id),
                vec![format!("capture.retry_af capture={id} skipped=0")]
            );
        },
    );
}

// ---------------------------------------------------------------- CR19·C6: a second exposure of one capture

#[test]
fn cr19_c6a_a_second_exposure_keeps_the_named_shot() {
    in_own_process(
        module_path!(),
        "cr19_c6a_a_second_exposure_keeps_the_named_shot",
        || {
            let log = Log::capture();
            let f = F::new();
            let cc = f.ids[2];
            let id = f.capture_naming(cc);
            f.capture_line(&id);
            f.exposed(&id, "latest_release_provisional", 1);
            let after_first = f.current();
            let rows = f.exposed(&id, "retry_second", 2);
            assert_eq!(rows.len(), 2);
            assert!(
                rows.iter()
                    .all(|r| r.shot.unwrap().container_id == Some(cc)),
                "{rows:?}"
            );
            assert_eq!(f.current(), after_first);
            let second = rows.iter().map(|r| r.id).max().unwrap();
            assert_eq!(
                log.of("current_shot.repeat", &id),
                vec![format!(
                    "current_shot.repeat capture={id} exposure={second} container={cc}"
                )]
            );
        },
    );
}

#[test]
fn cr19_c6b_the_macs_capture_exposed_twice_moves_on_once() {
    let f = F::new();
    let cb = f.ids[1];
    let id = CameraService::new(f.a.app.camera.as_ref(), f.a.app.health.as_ref())
        .capture()
        .unwrap()
        .0;
    f.capture_line(&id);
    f.exposed(&id, "latest_release_provisional", 1);
    let rows = f.exposed(&id, "latest_release_provisional", 2);
    assert!(
        rows.iter()
            .all(|r| r.shot.unwrap().container_id == Some(cb)),
        "{rows:?}"
    );
    assert_eq!(f.current(), Some(Current::Free));
}

#[test]
fn cr19_c6c_the_memory_ends_after_a_minute() {
    let f = F::new();
    let [_, cb, cc] = f.ids;
    let id = f.capture_naming(cc);
    f.capture_line(&id);
    f.exposed(&id, "latest_release_provisional", 1);
    // After the first (bound to C), the current shot is B (the next not taken after C).
    assert_eq!(f.current(), Some(Current::Shot(cb)));
    f.a.clock.advance(60_001);
    let rows = f.exposed(&id, "retry_second", 2);
    let second = rows.iter().max_by_key(|r| r.id).unwrap();
    assert_eq!(second.shot.unwrap().container_id, Some(cb));
    assert_eq!(f.current(), Some(Current::Free));
}
