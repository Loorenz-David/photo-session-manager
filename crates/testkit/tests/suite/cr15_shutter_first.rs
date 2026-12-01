//! CR15 (`plans/CR15_shutter_first.md`; `master_plan_corrections.md` §5 SF, SA; book 10J LV-D24):
//! U2 rows CR15·C3–C7 (the shutter lane on the Mac) and U3 rows CR15·C8–C10 (one view per revision,
//! its cost), through `TestPhone` over a TestApp with the direct camera connected (the fake helper:
//! its recorded stdin, injected `focus.result` / `capture.exposed`).
//!
//! Fixture U1 (as `cr13_prediction_cases.rs`): T3 (A final 1 shoot 2, B final 2 shoot 1, C final 3
//! shoot 3); templated session S active; P in A, Q in C; Condition K1–K3; extras E1–E3; then the
//! clock past `FIFO_WINDOW_MS` and `LATE_REPORT_MS` of the fixture's files; the current shot is B.
use psm_core::{
    domain::camera::CameraStatus,
    ports::{camera::CaptureSink, clock::Clock},
    services::{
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

const READY: &str = r#"{"timestamp":"2026-11-06T10:00:00.000Z","source":"sdk","event":"connection.ready","transport":"usb","model":"ILCE-7RM5","store_destination":"verified","store_value":"0x0003"}
"#;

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
async fn send_async(
    method: &str,
    url: String,
    bearer: String,
    request: Option<&str>,
    body: Option<Value>,
) -> Resp {
    let client = reqwest::Client::new();
    let mut r = match method {
        "POST" => client.post(&url),
        _ => client.get(&url),
    }
    .bearer_auth(bearer);
    if let Some(id) = request {
        r = r.header("X-PSM-Request", id);
    }
    if let Some(body) = body {
        r = r.json(&body);
    }
    let response = r.send().await.unwrap();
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
fn activate(a: &TestApp, sku: &str, kind: &str) -> i64 {
    let s = a
        .items()
        .create_local(sku, sku, kind, None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    s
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

/// Fixture U1 on `a` (`cr13_prediction_cases.rs`'s `build_u1`): the session and [A, B, C].
fn build_u1(a: &TestApp) -> (i64, [i64; 3]) {
    let t = templates(a).create("Chair").unwrap();
    let t = (0..3).fold(t, |t, _| templates(a).container_add(t.id, None).unwrap());
    let [ca, cb, cc] = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    templates(a)
        .shooting_order_set(t.id, &[cb, ca, cc])
        .unwrap();
    let s = activate(a, "LV8-S", "Chair");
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

/// The direct camera, connected (the helper's `connection.ready`, as `capture_case`).
fn connected() -> TestApp {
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
    a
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
        let a = connected();
        let (s, ids) = build_u1(&a);
        // Past FIFO_WINDOW_MS and LATE_REPORT_MS from the fixture's files (as `capture_case`).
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
    fn post(&self, path: &str, request: Option<&str>, body: Value) -> Resp {
        block(send_async(
            "POST",
            self.phone.url(path),
            self.token.clone(),
            request,
            Some(body),
        ))
    }
    fn get(&self, path: &str) -> Resp {
        block(send_async(
            "GET",
            self.phone.url(path),
            self.token.clone(),
            None,
            None,
        ))
    }
    /// `POST /capture` with `body`; its `capture_id`.
    fn capture(&self, request: Option<&str>, body: Value) -> String {
        let r = self.post("/api/phone/v1/capture", request, body);
        assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
        r.json()["capture_id"]
            .as_str()
            .expect("capture_id")
            .to_owned()
    }
    /// The helper's `capture id=… af=…` lines.
    fn captures(&self) -> Vec<String> {
        self.a
            .fake_sidecar_recording()
            .stdin
            .into_iter()
            .map(|(_, line)| line)
            .filter(|line| line.starts_with("capture id="))
            .collect()
    }
    /// The helper's line for capture `id` without the protocol's `cmd_id` (waits up to 5 s).
    fn capture_line(&self, id: &str) -> String {
        let head = format!("capture id={id} ");
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(line) = self.captures().into_iter().find(|l| l.starts_with(&head)) {
                return line.split(" cmd_id=").next().unwrap_or_default().to_owned();
            }
            assert!(
                Instant::now() < end,
                "no {head} in {:?}",
                self.a.fake_sidecar_recording().stdin
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
    /// `POST /focus` at the centre; its `focus_id`.
    fn focus_request(&self) -> String {
        let r = self.post(
            "/api/phone/v1/focus",
            None,
            json!({"session_id": self.s, "x": 0.5, "y": 0.5}),
        );
        assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
        r.json()["focus_id"].as_str().expect("focus_id").to_owned()
    }
    /// A focus requested through `POST /focus`, then the helper's `focus.result` for it with `af`
    /// (`focused` | `not_focused`), applied by the runtime before this returns. CR19: after a
    /// `focused` result the helper also reports `focus.hold started` (its real order, FH1).
    fn focus(&self, af: &str) {
        let id = self.focus_request();
        self.a
            .inject(
                "focus.result",
                json!({"cmd_id": id, "x": 320, "y": 240, "af": af, "point_set": true, "total_ms": 5}),
            )
            .unwrap();
        let held = af == "focused";
        if held {
            self.a
                .inject("focus.hold", json!({"state": "started", "cmd_id": id}))
                .unwrap();
        }
        let end = Instant::now() + Duration::from_secs(5);
        while !self.a.camera_runtime().sidecar_events().iter().any(|e| {
            if held {
                matches!(&e.event, SidecarEvent::FocusHold { cmd_id, .. } if *cmd_id == id)
            } else {
                matches!(&e.event, SidecarEvent::FocusResult { cmd_id, .. } if *cmd_id == id)
            }
        }) {
            assert!(Instant::now() < end, "the focus result did not arrive");
            self.a.tick(0).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
        // A tick on another thread that read it has applied it once this one (serialised) returns.
        self.a.tick(0).unwrap();
    }
    /// The helper's `capture.exposed` for `id`; returns once the exposure row exists.
    fn exposed(&self, id: &str) -> psm_core::domain::camera::Exposure {
        self.a
            .inject(
                "capture.exposed",
                json!({"capture_id": id, "success": true, "transport": "wifi", "association": "pending"}),
            )
            .unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(e) = self
                .a
                .ledger()
                .exposures(None)
                .unwrap()
                .into_iter()
                .find(|e| e.capture_id.as_deref() == Some(id))
            {
                return e;
            }
            assert!(Instant::now() < end, "the exposure of {id} was not bound");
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
}

// ---------------------------------------------------------------- log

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
    /// The lines that contain `<name> `, from `name` on.
    fn lines(&self, name: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        let needle = format!("{name} ");
        text.lines()
            .filter_map(|l| l.find(&needle).map(|i| l[i..].to_owned()))
            .collect()
    }
}

// ---------------------------------------------------------------- CR15·C3: the capture lane

#[test]
fn cr15_c3a_capture_answers_while_the_turn_is_held() {
    let f = F::new();
    let turn = f.phone.server.hold_turn(&f.token);
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let current = rt.spawn(send_async(
        "POST",
        f.phone.url("/api/phone/v1/current"),
        f.token.clone(),
        Some("c-2"),
        Some(json!({"session_id": f.s, "container_id": null})),
    ));
    let capture = send_async(
        "POST",
        f.phone.url("/api/phone/v1/capture"),
        f.token.clone(),
        Some("c-1"),
        Some(json!({"session_id": f.s})),
    );
    let captured = rt
        .block_on(async { tokio::time::timeout(Duration::from_secs(5), capture).await })
        .expect("the capture answered while the turn was held");
    assert_eq!(captured.status, 200);
    let id = captured.json()["capture_id"].as_str().unwrap().to_owned();
    assert!(
        f.capture_line(&id)
            .starts_with(&format!("capture id={id} af="))
    );
    assert!(
        !current.is_finished(),
        "/current answered while the turn was held"
    );
    drop(turn);
    let current = rt
        .block_on(async { tokio::time::timeout(Duration::from_secs(5), current).await })
        .expect("/current answered after the turn was released")
        .unwrap();
    assert_eq!(current.status, 200);
}

#[test]
fn cr15_c3b_a_repeated_capture_fires_once() {
    let f = F::new();
    let body = json!({"session_id": f.s});
    let first = f.capture(Some("c-1"), body.clone());
    let again = f.capture(Some("c-1"), body.clone());
    assert_eq!(again, first);
    // A later capture's line shows the helper has read everything sent before it.
    let later = f.capture(Some("c-3"), body);
    f.capture_line(&later);
    let lines = f.captures();
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.starts_with(&format!("capture id={first} ")))
            .count(),
        1,
        "{lines:?}"
    );
    assert_eq!(lines.len(), 2, "{lines:?}");
}

#[test]
fn cr15_c3c_the_capture_answer_is_its_id_and_rev() {
    let f = F::new();
    let r = f.post("/api/phone/v1/capture", None, json!({"session_id": f.s}));
    assert_eq!(r.status, 200);
    let v = r.json();
    let mut keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, vec!["capture_id", "rev"], "{v}");
    // Nothing changed since: the revision a read gives now is the one the answer carried.
    let read = f.get("/api/phone/v1/session").json();
    assert_eq!(v["rev"], read["rev"], "{v} {read}");
}

// ---------------------------------------------------------------- CR15·C4: the named shot

#[test]
fn cr15_c4a_the_exposure_binds_to_the_named_shot() {
    let f = F::new();
    let [_, cb, cc] = f.ids;
    assert_eq!(f.current(), Some(Current::Shot(cb)));
    let id = f.capture(
        None,
        json!({"session_id": f.s, "shot": {"container_id": cc}}),
    );
    let e = f.exposed(&id);
    assert_eq!(e.shot.unwrap().container_id, Some(cc));
    // CS5's advance from C: B is the next not taken after C (A and C are taken).
    assert_eq!(f.current(), Some(Current::Shot(cb)));
}

#[test]
fn cr15_c4b_free_named_binds_to_none() {
    let f = F::new();
    let cb = f.ids[1];
    let id = f.capture(
        None,
        json!({"session_id": f.s, "shot": {"container_id": null}}),
    );
    let e = f.exposed(&id);
    assert_eq!(e.shot.unwrap().container_id, None);
    assert_eq!(f.current(), Some(Current::Shot(cb)));
}

#[test]
fn cr15_c4c_no_shot_binds_to_the_current_shot() {
    let f = F::new();
    let cb = f.ids[1];
    let id = f.capture(None, json!({"session_id": f.s}));
    let e = f.exposed(&id);
    assert_eq!(e.shot.unwrap().container_id, Some(cb));
}

#[test]
fn cr15_c4d_a_named_shot_not_in_the_template_binds_to_none() {
    let f = F::new();
    let other = templates(&f.a).create("Table").unwrap();
    let other = templates(&f.a).container_add(other.id, None).unwrap();
    let foreign = other.containers[0].id;
    assert!(!f.ids.contains(&foreign));
    let id = f.capture(
        None,
        json!({"session_id": f.s, "shot": {"container_id": foreign}}),
    );
    let e = f.exposed(&id);
    assert_eq!(e.shot.unwrap().container_id, None);
}

// ---------------------------------------------------------------- CR15·C5, C6: no second focus

#[test]
fn cr15_c5a_no_second_focus_within_ten_seconds() {
    in_own_process(
        module_path!(),
        "cr15_c5a_no_second_focus_within_ten_seconds",
        || {
            let log = Log::capture();
            let f = F::new();
            f.focus("focused");
            f.a.clock.advance(9_999);
            let id = f.capture(None, json!({"session_id": f.s}));
            assert_eq!(f.capture_line(&id), format!("capture id={id} af=0"));
            let lines: Vec<String> = log
                .lines("capture.request")
                .into_iter()
                .filter(|l| l.contains(&id))
                .collect();
            assert_eq!(
                lines,
                vec![format!(
                    "capture.request capture={id} af=0 focus_age_ms=9999"
                )]
            );
        },
    );
}

#[test]
fn cr15_c5b_a_focus_older_than_ten_seconds_focuses_again() {
    in_own_process(
        module_path!(),
        "cr15_c5b_a_focus_older_than_ten_seconds_focuses_again",
        || {
            let log = Log::capture();
            let f = F::new();
            f.focus("focused");
            f.a.clock.advance(10_001);
            let id = f.capture(None, json!({"session_id": f.s}));
            assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
            let lines: Vec<String> = log
                .lines("capture.request")
                .into_iter()
                .filter(|l| l.contains(&id))
                .collect();
            assert_eq!(
                lines,
                vec![format!(
                    "capture.request capture={id} af=1 focus_age_ms=10001"
                )]
            );
        },
    );
}

#[test]
fn cr15_c5c_a_focus_not_found_focuses_again() {
    in_own_process(
        module_path!(),
        "cr15_c5c_a_focus_not_found_focuses_again",
        || {
            let log = Log::capture();
            let f = F::new();
            f.focus("not_focused");
            f.a.clock.advance(1_000);
            let id = f.capture(None, json!({"session_id": f.s}));
            assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
            let lines: Vec<String> = log
                .lines("capture.request")
                .into_iter()
                .filter(|l| l.contains(&id))
                .collect();
            assert_eq!(
                lines,
                vec![format!("capture.request capture={id} af=1 focus_age_ms=-")]
            );
        },
    );
}

#[test]
fn cr15_c5d_a_newer_focus_on_its_way_focuses_again() {
    let f = F::new();
    f.focus("focused");
    f.focus_request();
    let id = f.capture(None, json!({"session_id": f.s}));
    assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
}

#[test]
fn cr15_c5e_a_cleared_focus_focuses_again() {
    let f = F::new();
    f.focus("focused");
    let r = f.post(
        "/api/phone/v1/focus/clear",
        None,
        json!({"session_id": f.s}),
    );
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let id = f.capture(None, json!({"session_id": f.s}));
    assert_eq!(f.capture_line(&id), format!("capture id={id} af=1"));
}

#[test]
fn cr15_c6a_the_macs_own_shutter_skips_the_second_focus() {
    let f = F::new();
    f.focus("focused");
    let id = psm_core::services::camera::CameraService::new(
        f.a.app.camera.as_ref(),
        f.a.app.health.as_ref(),
    )
    .capture()
    .unwrap()
    .0;
    assert_eq!(f.capture_line(&id), format!("capture id={id} af=0"));
}

// ---------------------------------------------------------------- CR15·C7: the tap time

#[test]
fn cr15_c7a_the_tap_time_is_logged() {
    in_own_process(module_path!(), "cr15_c7a_the_tap_time_is_logged", || {
        let log = Log::capture();
        let f = F::new();
        // The handler starts at the App's clock `now`; the phone tapped 300 ms before.
        let now = f.a.clock.now_ms();
        let id = f.capture(
            Some("c-9"),
            json!({"session_id": f.s, "tapped_at": now - 300, "wait_ms": 12}),
        );
        assert_eq!(
            log.lines("capture.tap"),
            vec![format!(
                "capture.tap capture={id} request=c-9 tap_to_mac_ms=300 phone_wait_ms=12"
            )]
        );
    });
}

#[test]
fn cr15_c7b_no_offset_on_the_phone() {
    in_own_process(module_path!(), "cr15_c7b_no_offset_on_the_phone", || {
        let log = Log::capture();
        let f = F::new();
        let id = f.capture(
            None,
            json!({"session_id": f.s, "tapped_at": null, "wait_ms": 12}),
        );
        assert_eq!(
            log.lines("capture.tap"),
            vec![format!(
                "capture.tap capture={id} request=- tap_to_mac_ms=- phone_wait_ms=12"
            )]
        );
    });
}

// ---------------------------------------------------------------- CR15·C8–C10: one view per revision

impl F {
    /// U1 with the current shot B and a paired phone, no camera connection (the views only).
    fn plain() -> Self {
        let a = TestApp::with_camera().unwrap();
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
    /// `GET /session`'s body (200).
    fn read(&self) -> Value {
        let r = self.get("/api/phone/v1/session");
        assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
        r.json()
    }
}

/// The `view=` of each `phone.request` line of `route`, in order.
fn views(log: &Log, route: &str) -> Vec<String> {
    let needle = format!("route={route} ");
    log.lines("phone.request")
        .into_iter()
        .filter(|l| l.contains(&needle))
        .map(|l| {
            let (_, view) = l
                .rsplit_once(" view=")
                .unwrap_or_else(|| panic!("no view= in {l}"));
            view.to_owned()
        })
        .collect()
}
const SESSION: &str = "/api/phone/v1/session";

#[test]
fn cr15_c8a_a_read_with_nothing_changed_reuses_the_view() {
    in_own_process(
        module_path!(),
        "cr15_c8a_a_read_with_nothing_changed_reuses_the_view",
        || {
            let log = Log::capture();
            let f = F::plain();
            let first = f.read();
            let second = f.read();
            assert_eq!(first, second);
            assert_eq!(views(&log, SESSION), vec!["built", "cached"]);
            assert_eq!(
                log.lines("phone.view").len(),
                1,
                "{:?}",
                log.lines("phone.view")
            );
        },
    );
}

#[test]
fn cr15_c8b_an_actions_view_is_reused_by_the_read() {
    in_own_process(
        module_path!(),
        "cr15_c8b_an_actions_view_is_reused_by_the_read",
        || {
            let log = Log::capture();
            let f = F::plain();
            let r = f.post(
                "/api/phone/v1/current",
                None,
                json!({"session_id": f.s, "container_id": null}),
            );
            assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
            let answer = r.json();
            let read = f.read();
            assert_eq!(read["rev"], answer["rev"]);
            assert_eq!(read["session"], answer["session"]);
            assert_eq!(views(&log, "/api/phone/v1/current"), vec!["built"]);
            assert_eq!(views(&log, SESSION), vec!["cached"]);
        },
    );
}

#[test]
fn cr15_c8c_a_change_builds_the_view_again() {
    in_own_process(
        module_path!(),
        "cr15_c8c_a_change_builds_the_view_again",
        || {
            let log = Log::capture();
            let f = F::plain();
            let before = f.read();
            assert_eq!(
                before["session"]["current"],
                json!({"kind": "shot", "container_id": f.ids[1]})
            );
            // A change the Mac announces through the App's events (SessionChanged → a new revision).
            f.a.app
                .camera_runtime
                .current_shots()
                .set(
                    f.a.store(),
                    f.a.app.events.as_ref(),
                    f.s,
                    Current::Free,
                    f.a.clock.now_ms(),
                )
                .unwrap();
            let after = f.read();
            assert!(after["rev"].as_u64() > before["rev"].as_u64(), "{after}");
            assert_eq!(after["session"]["current"], json!({"kind": "free"}));
            assert_eq!(views(&log, SESSION), vec!["built", "built"]);
        },
    );
}

#[test]
fn cr15_c8d_a_shot_on_its_way_ends_the_view_at_its_window() {
    in_own_process(
        module_path!(),
        "cr15_c8d_a_shot_on_its_way_ends_the_view_at_its_window",
        || {
            let log = Log::capture();
            let f = F::plain();
            let cb = f.ids[1];
            f.a.ledger()
                .exposure_observed(psm_core::domain::camera::ExposureObserved {
                    capture_id: Some(psm_core::domain::camera::CaptureId("cr15-c8d".into())),
                    at: f.a.clock.now_ms(),
                    initiated: psm_core::domain::camera::ExposureInitiator::Camera,
                    provisional: false,
                    requested_at: None,
                })
                .unwrap();
            let shot = |v: &Value| {
                v["session"]["shots"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|s| s["container_id"] == json!(cb))
                    .unwrap()
                    .clone()
            };
            // 0.5 s before the exposure's window ends (well inside VIEW_CACHE_MS of the build).
            f.a.clock
                .advance(psm_core::domain::camera::FIFO_WINDOW_MS - 500);
            let on_way = f.read();
            assert_eq!(shot(&on_way)["incoming"], json!(true));
            assert_eq!(f.read(), on_way);
            f.a.clock.advance(501);
            let ended = f.read();
            assert_eq!(ended["rev"], on_way["rev"]);
            assert_eq!(shot(&ended)["incoming"], json!(false));
            assert_eq!(views(&log, SESSION), vec!["built", "cached", "built"]);
        },
    );
}

#[test]
fn cr15_c8e_a_view_is_reused_for_at_most_two_seconds() {
    in_own_process(
        module_path!(),
        "cr15_c8e_a_view_is_reused_for_at_most_two_seconds",
        || {
            use psm_integrations::phone::view_cache::VIEW_CACHE_MS;
            let log = Log::capture();
            let f = F::plain();
            f.read();
            f.a.clock.advance(VIEW_CACHE_MS - 1);
            f.read();
            f.a.clock.advance(2);
            f.read();
            assert_eq!(views(&log, SESSION), vec!["built", "cached", "built"]);
        },
    );
}

#[test]
fn cr15_c9a_each_build_logs_its_cost() {
    in_own_process(module_path!(), "cr15_c9a_each_build_logs_its_cost", || {
        let log = Log::capture();
        let f = F::plain();
        let read = f.read();
        let lines = log.lines("phone.view");
        assert_eq!(lines.len(), 1, "{lines:?}");
        let fields: Vec<(&str, &str)> = lines[0]
            .trim_start_matches("phone.view ")
            .split_whitespace()
            .map(|pair| pair.split_once('=').expect("key=value"))
            .collect();
        let keys: Vec<&str> = fields.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            keys,
            vec![
                "session",
                "rev",
                "ms",
                "current_ms",
                "build_ms",
                "files_ms",
                "photos"
            ]
        );
        assert_eq!(fields[0].1, f.s.to_string());
        assert_eq!(fields[1].1, read["rev"].to_string());
        for (key, value) in &fields[2..6] {
            assert!(
                value.parse::<f64>().is_ok_and(|n| n >= 0.0),
                "{key}={value}"
            );
        }
        // P, Q, E1–E3 (Main) and K1–K3 (Condition).
        assert_eq!(fields[6].1, "8");
    });
}

#[test]
fn cr15_c10a_the_capture_builds_no_view() {
    in_own_process(
        module_path!(),
        "cr15_c10a_the_capture_builds_no_view",
        || {
            let log = Log::capture();
            let f = F::new();
            f.capture(None, json!({"session_id": f.s}));
            assert_eq!(views(&log, "/api/phone/v1/capture"), vec!["-"]);
            assert!(
                log.lines("phone.view").is_empty(),
                "{:?}",
                log.lines("phone.view")
            );
        },
    );
}
