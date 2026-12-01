//! CR13·U1 — request ids on the Mac (`master_plan_corrections.md` §5 RQ1–RQ5; book 10J LV-D23 (1)
//! "each with its own id so a resend after a Wi-Fi hiccup happens once"): rows CR13·C1–C3, HTTP
//! requests to `TestPhone` with a paired token and an `X-PSM-Request` header, then the store, the
//! phone's session view, the history and the log.
//!
//! Fixture U1 (as `lv8_phone_sort.rs`): T3 (A final 1 shoot 2, B final 2 shoot 1, C final 3
//! shoot 3); templated session S active; P in A, Q in C; Condition K1, K2, K3; extras E1, E2, E3;
//! the current shot is B.
use std::sync::{Arc, Mutex};

use psm_core::{
    domain::photo::Classification as C,
    ports::clock::Clock,
    services::{
        current_shot::Current,
        template_placement::{self, HandAction, MoveTarget},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone};
use serde_json::{Value, json};

struct Resp {
    status: u16,
    body: Value,
}
impl Resp {
    fn code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or_default()
    }
}

/// One request; `request` is the `X-PSM-Request` value, if any.
fn send(method: &str, url: &str, bearer: &str, body: Option<Value>, request: Option<&str>) -> Resp {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let client = reqwest::Client::new();
        let mut req = match method {
            "POST" => client.post(url),
            _ => client.get(url),
        }
        .bearer_auth(bearer);
        if let Some(id) = request {
            req = req.header("X-PSM-Request", id);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let response = req.send().await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.bytes().await.unwrap();
        Resp {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    })
}

struct Fx {
    a: TestApp,
    phone: TestPhone,
    token: String,
    /// The active session.
    s: i64,
}
impl Fx {
    fn start(a: TestApp, s: i64) -> Self {
        a.events.0.lock().unwrap().clear();
        let phone = TestPhone::start(&a);
        let token = phone.pair(&a);
        Self { a, phone, token, s }
    }
    fn post_as(&self, token: &str, path: &str, body: Value, request: Option<&str>) -> Resp {
        send("POST", &self.phone.url(path), token, Some(body), request)
    }
    fn post(&self, path: &str, body: Value, request: Option<&str>) -> Resp {
        self.post_as(&self.token, path, body, request)
    }
    fn retake(&self, container: i64, request: Option<&str>) -> Resp {
        self.post(
            "/api/phone/v1/retake",
            json!({"session_id": self.s, "container_id": container}),
            request,
        )
    }
    fn choose(&self, container: Option<i64>, request: Option<&str>) -> Resp {
        self.post(
            "/api/phone/v1/current",
            json!({"session_id": self.s, "container_id": container}),
            request,
        )
    }
    /// `current` of the phone's session view.
    fn current(&self) -> Value {
        let r = send(
            "GET",
            &self.phone.url("/api/phone/v1/session"),
            &self.token,
            None,
            None,
        );
        assert_eq!(r.status, 200);
        r.body["session"]["current"].clone()
    }
    fn class_of(&self, photo: i64) -> C {
        self.a.store().photo(photo).unwrap().classification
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

/// The ids fixture U1 made.
struct U1 {
    /// A, B, C
    containers: [i64; 3],
    p: i64,
}

/// Fixture U1 built on `a` (T3, session S active and filled).
fn build_u1(a: &TestApp) -> (i64, U1) {
    let t = templates(a).create("Chair").unwrap();
    let t = (0..3).fold(t, |t, _| templates(a).container_add(t.id, None).unwrap());
    let [ca, cb, cc] = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    templates(a)
        .shooting_order_set(t.id, &[cb, ca, cc])
        .unwrap();
    let s = activate(a, "CR13-S", "Chair");
    set(a, s, Current::Shot(ca));
    let p = arrive(a, s, 100);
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
    (
        s,
        U1 {
            containers: [ca, cb, cc],
            p,
        },
    )
}

/// Fixture U1 with the phone paired; P is in A and the current shot is B.
fn u1() -> (Fx, U1) {
    let a = TestApp::with_camera().unwrap();
    let (s, ids) = build_u1(&a);
    let f = Fx::start(a, s);
    assert_eq!(f.class_of(ids.p), C::Main);
    assert_eq!(
        f.current(),
        json!({"kind": "shot", "container_id": ids.containers[1]})
    );
    (f, ids)
}

/// The shot of `container` in an answer's `session`.
fn shot_in(session: &Value, container: i64) -> Value {
    session["shots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["container_id"] == json!(container))
        .cloned()
        .unwrap()
}

/// Row (a)'s steps: `POST /retake {A}` with `r1` twice; both 200 `ok`.
fn retake_twice(f: &Fx, ids: &U1) -> (Resp, Resp) {
    let [ca, _, _] = ids.containers;
    let first = f.retake(ca, Some("r1"));
    let second = f.retake(ca, Some("r1"));
    assert_eq!((first.status, &first.body["ok"]), (200, &json!(true)));
    assert_eq!((second.status, &second.body["ok"]), (200, &json!(true)));
    (first, second)
}

// ---- CR13·C1: an id is acted on once while remembered ----

#[test]
fn cr13_c1a_a_resent_retake_is_done_once() {
    let (f, ids) = u1();
    let [ca, _, _] = ids.containers;
    let (_, second) = retake_twice(&f, &ids);
    assert_eq!(f.class_of(ids.p), C::Deleted);
    assert_eq!(shot_in(&second.body["session"], ca)["photo"], Value::Null);
    // Exactly one "Retake shot 1" step: one undo takes it back and the step before it is not
    // another retake.
    assert_eq!(
        f.a.history().state(f.s).undo.as_deref(),
        Some("Retake shot 1")
    );
    assert_eq!(f.a.history().undo(f.s).unwrap().label, "Retake shot 1");
    assert_eq!(f.class_of(ids.p), C::Main);
    assert_ne!(
        f.a.history().state(f.s).undo.as_deref(),
        Some("Retake shot 1")
    );
}

#[test]
fn cr13_c1b_a_repeated_refusal_answers_the_first_outcome() {
    let (f, ids) = u1();
    let [ca, _, _] = ids.containers;
    let first = f.choose(Some(ca), Some("r2"));
    assert_eq!((first.status, first.code()), (409, "shot_filled"));
    let emptied = f.retake(ca, None);
    assert_eq!(emptied.status, 200);
    // Retake made A current; move away so "the current shot is not A" says the repeat did nothing.
    assert_eq!(f.choose(None, None).status, 200);
    let again = f.choose(Some(ca), Some("r2"));
    assert_eq!((again.status, again.code()), (409, "shot_filled"));
    assert_eq!(f.current(), json!({"kind": "free"}));
}

#[test]
fn cr13_c1c_another_pairing_has_its_own_ids() {
    let (f, ids) = u1();
    let [_, cb, _] = ids.containers;
    retake_twice(&f, &ids);
    let other = f.phone.pair(&f.a);
    let r = f.post_as(
        &other,
        "/api/phone/v1/current",
        json!({"session_id": f.s, "container_id": cb}),
        Some("r1"),
    );
    assert_eq!(r.status, 200);
    assert_eq!(
        r.body["session"]["current"],
        json!({"kind": "shot", "container_id": cb})
    );
}

#[test]
fn cr13_c1d_an_id_is_forgotten_after_ten_minutes() {
    let (f, ids) = u1();
    let [ca, _, _] = ids.containers;
    retake_twice(&f, &ids);
    f.a.clock.advance(600_001);
    let r = f.retake(ca, Some("r1"));
    assert_eq!((r.status, r.code()), (409, "not_in_template"));
}

#[test]
fn cr13_c1e_only_the_last_64_ids_are_kept() {
    let (f, ids) = u1();
    let [ca, _, _] = ids.containers;
    retake_twice(&f, &ids);
    for n in 1..=64 {
        let r = f.choose(None, Some(&format!("n{n}")));
        assert_eq!(r.status, 200, "n{n}");
    }
    let r = f.retake(ca, Some("r1"));
    assert_eq!((r.status, r.code()), (409, "not_in_template"));
}

#[test]
fn cr13_c1f_a_bad_id_is_refused_and_nothing_is_done() {
    let (f, ids) = u1();
    let [_, cb, _] = ids.containers;
    // B is current in the fixture: move to Free first so a B acted on would show.
    assert_eq!(f.choose(None, None).status, 200);
    let r = f.choose(Some(cb), Some("bad id!"));
    assert_eq!((r.status, r.code()), (400, "invalid_value"));
    assert_eq!(f.current(), json!({"kind": "free"}));
}

// ---- CR13·C2: hello names the server's start ----

#[test]
fn cr13_c2a_hello_names_the_servers_start() {
    let (f, _) = u1();
    let hello = |phone: &TestPhone, token: &str| {
        let r = send("GET", &phone.url("/api/phone/v1/hello"), token, None, None);
        assert_eq!(r.status, 200);
        r.body["boot"].as_str().unwrap().to_owned()
    };
    let first = hello(&f.phone, &f.token);
    let second = hello(&f.phone, &f.token);
    assert_eq!(first.len(), 16, "{first}");
    assert!(
        first
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "{first}"
    );
    assert_eq!(second, first);
    let other = TestPhone::start(&f.a);
    let token = other.pair(&f.a);
    assert_ne!(hello(&other, &token), first);
}

// ---- CR13·C3: the log names the id and the repeat ----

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

#[test]
fn cr13_c3a_the_log_names_the_request_and_the_repeat() {
    in_own_process(
        module_path!(),
        "cr13_c3a_the_log_names_the_request_and_the_repeat",
        || {
            let buf = Arc::new(Mutex::new(Vec::new()));
            let target = buf.clone();
            tracing_subscriber::fmt()
                .with_writer(move || LogWriter(target.clone()))
                .with_max_level(tracing::Level::INFO)
                .with_ansi(false)
                .try_init()
                .unwrap();
            let (f, ids) = u1();
            let [_, cb, _] = ids.containers;
            assert_eq!(f.choose(Some(cb), Some("r3")).status, 200);
            assert_eq!(f.choose(Some(cb), Some("r3")).status, 200);
            assert_eq!(f.choose(Some(cb), None).status, 200);
            let text = String::from_utf8_lossy(&buf.lock().unwrap()).into_owned();
            let lines: Vec<&str> = text
                .lines()
                .filter(|l| l.contains("phone.request route=/api/phone/v1/current "))
                .collect();
            assert_eq!(lines.len(), 3, "{lines:?}");
            let tail = |line: &str| {
                let i = line.find(" request=").unwrap_or_else(|| panic!("{line}"));
                // CR15 SA2 adds ` view=` after `repeat=`.
                let end = line.find(" view=").unwrap_or(line.len());
                line[i + 1..end].to_owned()
            };
            assert!(lines[0].contains("status=200"), "{}", lines[0]);
            assert_eq!(tail(lines[0]), "request=r3 repeat=false");
            assert_eq!(tail(lines[1]), "request=r3 repeat=true");
            assert_eq!(tail(lines[2]), "request=- repeat=false");
        },
    );
}
