//! CR21·U1 — the Mac's commands on the standard (`plans/CR21_instant_standard.md`;
//! `master_plan_corrections.md` §5 IA3, IA4, IA7, IA9; book 11 "Instant actions, one standard"):
//! rows CR21·C1–C3, C5–C7 through the seam the Tauri commands call (`psm_integrations::instant`)
//! and the phone's routes (`TestPhone`).
//!
//! Fixture: template Chair with shots Front, Back, Side (Front and Back filled, Side empty); one
//! extra, one Condition photo, one unreviewed photo; the session active, Side the current shot.
use std::{
    fs,
    sync::{Arc, Mutex},
    time::Duration,
};

use futures_util::StreamExt;
use psm_core::{
    domain::photo::{Classification as C, NewPhoto, PhotoSource},
    mechanisms::hash::sha256_file,
    ports::clock::Clock,
    services::{
        current_shot::Current,
        template_placement::{self, HandAction, MoveTarget},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::{AppHandles, instant};
use psm_testkit::{
    TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, isolation::in_own_process, phone::TestPhone,
};
use serde_json::{Value, json};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

// ---- fixture ----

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
fn hand(a: &TestApp) -> HandAction<'_> {
    HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    }
}

struct Fx {
    a: TestApp,
    s: i64,
    /// Front, Back, Side (container ids).
    shots: [i64; 3],
    /// Their final numbers.
    finals: [i64; 3],
    /// Their shooting numbers.
    shoots: [i64; 3],
    front_photo: i64,
    back_photo: i64,
    extra: i64,
    condition: i64,
    unreviewed: i64,
}
impl Fx {
    fn h(&self) -> AppHandles {
        self.a.app.handles()
    }
    fn class_of(&self, photo: i64) -> C {
        self.a.store().photo(photo).unwrap().classification
    }
    fn position_of(&self, photo: i64) -> Option<i64> {
        self.a.store().photo(photo).unwrap().position
    }
    fn steps(&self) -> usize {
        self.a
            .app
            .history
            .store()
            .lock()
            .unwrap()
            .get(&self.s)
            .map_or(0, |l| l.undo.len())
    }
    fn undo_label(&self) -> Option<String> {
        self.a.app.history.state(self.s).undo
    }
    /// The photo in a shot (by its final number), from the template view the Mac reads.
    fn in_shot(&self, final_no: i64) -> Option<i64> {
        let (view, _) = instant::template_view(&self.h(), self.s).unwrap();
        view.photos
            .iter()
            .find(|p| p.slot == Some(final_no) && self.class_of(p.photo_id) == C::Main)
            .map(|p| p.photo_id)
    }
    fn next_shot(&self) -> Option<i64> {
        instant::template_view(&self.h(), self.s)
            .unwrap()
            .0
            .next_shot
    }
    /// The arrangement: each photo's classification and position, and the shots' photos.
    fn arrangement(&self) -> Value {
        let (view, _) = instant::session_view(&self.h(), self.s).unwrap();
        let photos: Vec<Value> = view
            .photos
            .iter()
            .map(|p| json!([p.id, p.classification, p.position]))
            .collect();
        json!({
            "photos": photos,
            "shots": self.finals.map(|f| self.in_shot(f)),
            "next_shot": self.next_shot(),
        })
    }
    fn queued_mirror_tags(&self) -> Vec<i64> {
        let db = rusqlite::Connection::open(self.a.app.paths.db()).unwrap();
        let mut stmt = db
            .prepare("SELECT payload FROM jobs WHERE kind='mirror_tag' AND status='queued'")
            .unwrap();
        stmt.query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|p| {
                serde_json::from_str::<Value>(&p.unwrap()).unwrap()["photo_id"]
                    .as_i64()
                    .unwrap()
            })
            .collect()
    }
    fn clear_mirror_tags(&self) {
        rusqlite::Connection::open(self.a.app.paths.db())
            .unwrap()
            .execute("DELETE FROM jobs WHERE kind='mirror_tag'", [])
            .unwrap();
    }
}

fn fixture() -> Fx {
    let a = TestApp::with_camera().unwrap();
    let t = templates(&a).create("Chair").unwrap();
    let t = (0..3).fold(t, |t, _| templates(&a).container_add(t.id, None).unwrap());
    let shots = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    let finals = [
        t.containers[0].final_no,
        t.containers[1].final_no,
        t.containers[2].final_no,
    ];
    let shoots = [
        t.containers[0].shoot_no,
        t.containers[1].shoot_no,
        t.containers[2].shoot_no,
    ];
    let s = a
        .items()
        .create_local("CR21-S", "CR21-S", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    set(&a, s, Current::Shot(shots[0]));
    let front_photo = arrive(&a, s, 100);
    set(&a, s, Current::Shot(shots[1]));
    let back_photo = arrive(&a, s, 101);
    set(&a, s, Current::Free);
    let extra = arrive(&a, s, 102);
    template_placement::move_to(&hand(&a), extra, MoveTarget::ExtraEnd).unwrap();
    set(&a, s, Current::Free);
    let condition = arrive(&a, s, 103);
    let unreviewed = a.add_photo(s, "CR21-U.ARW").unwrap().id;
    set(&a, s, Current::Shot(shots[2]));
    let f = Fx {
        a,
        s,
        shots,
        finals,
        shoots,
        front_photo,
        back_photo,
        extra,
        condition,
        unreviewed,
    };
    assert_eq!(f.class_of(f.front_photo), C::Main);
    assert_eq!(f.class_of(f.back_photo), C::Main);
    assert_eq!(f.class_of(f.extra), C::Main);
    assert_eq!(f.class_of(f.condition), C::Condition);
    assert_eq!(f.class_of(f.unreviewed), C::Unreviewed);
    assert_eq!(f.in_shot(finals[0]), Some(front_photo));
    assert_eq!(f.in_shot(finals[1]), Some(back_photo));
    assert_eq!(f.in_shot(finals[2]), None);
    f
}

// ---- the phone ----

fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}
/// One phone request; `request` is the `X-PSM-Request` value, if any.
fn send(url: &str, token: &str, body: Option<Value>, request: Option<&str>) -> (u16, Value) {
    block(async {
        let client = reqwest::Client::new();
        let mut req = match body {
            Some(_) => client.post(url),
            None => client.get(url),
        }
        .bearer_auth(token);
        if let Some(id) = request {
            req = req.header("X-PSM-Request", id);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let response = req.send().await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.bytes().await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    })
}
fn phone_classify(
    f: &Fx,
    phone: &TestPhone,
    token: &str,
    photo: i64,
    to: &str,
    request: Option<&str>,
) -> (u16, Value) {
    send(
        &phone.url(&format!("/api/phone/v1/photos/{photo}/classify")),
        token,
        Some(json!({"session_id": f.s, "to": to})),
        request,
    )
}
async fn connect(phone: &TestPhone, token: &str) -> Ws {
    let (ws, _) = connect_async(phone.ws_url(&format!("/api/phone/v1/ws?pair={token}")))
        .await
        .unwrap();
    ws
}
/// Reads the socket until a text message passes `pred` (all read are returned); panics after 5 s.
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
/// Reads (and drops) every text message that arrives within `quiet` of each other.
async fn drain(ws: &mut Ws, quiet: Duration) {
    while let Ok(Some(Ok(_))) = tokio::time::timeout(quiet, ws.next()).await {}
}

// ---- the log ----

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
    /// The `action.done` lines, from `action.done` on.
    fn done(&self) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        text.lines()
            .filter_map(|l| l.find("action.done ").map(|i| l[i..].to_owned()))
            .collect()
    }
}
/// `line` is `<prefix><integer><suffix>`.
fn matches_ms(line: &str, prefix: &str, suffix: &str) -> bool {
    line.strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .is_some_and(|ms| !ms.is_empty() && ms.bytes().all(|b| b.is_ascii_digit()))
}

// ---- CR21·C1: each action once (IA3) ----

#[test]
fn cr21_c1a_a_repeated_classify_acts_once() {
    let f = fixture();
    let steps = f.steps();
    let first = instant::classify(&f.h(), Some("m1-1".into()), f.condition, C::Main).unwrap();
    let second = instant::classify(&f.h(), Some("m1-1".into()), f.condition, C::Main).unwrap();
    assert_eq!(f.class_of(f.condition), C::Main);
    assert_eq!(f.steps(), steps + 1, "one history step");
    assert!(!first.repeat);
    assert!(second.repeat);
    assert_eq!(
        serde_json::to_value(&second.value).unwrap(),
        serde_json::to_value(&first.value).unwrap()
    );
    assert!(second.rev.unwrap() >= first.rev.unwrap());
}

#[test]
fn cr21_c1b_a_repeated_delete_denies_once() {
    let f = fixture();
    let steps = f.steps();
    let first = instant::delete(&f.h(), Some("m1-2".into()), f.extra).unwrap();
    let denied = f.a.store().photo_denial(f.extra).unwrap().unwrap();
    f.a.clock.advance(1_000);
    let second = instant::delete(&f.h(), Some("m1-2".into()), f.extra).unwrap();
    assert_eq!(f.class_of(f.extra), C::Deleted);
    assert_eq!(f.a.store().photo_denial(f.extra).unwrap().unwrap(), denied);
    assert_eq!(f.steps(), steps + 1, "one history step");
    assert!(second.repeat);
    assert_eq!(
        serde_json::to_value(&second.value).unwrap(),
        serde_json::to_value(&first.value).unwrap()
    );
}

#[test]
fn cr21_c1c_a_refusal_is_remembered() {
    let f = fixture();
    instant::delete(&f.h(), None, f.extra).unwrap();
    f.a.store()
        .mark_denial_files_deleted(f.extra, f.a.clock.now_ms())
        .unwrap();
    let steps = f.steps();
    let first = instant::classify(&f.h(), Some("m1-3".into()), f.extra, C::Main).unwrap_err();
    let second = instant::classify(&f.h(), Some("m1-3".into()), f.extra, C::Main).unwrap_err();
    assert_eq!(first.code, "invalid_value");
    assert!(
        first
            .message
            .contains("the denied photo's file was deleted"),
        "{}",
        first.message
    );
    assert_eq!(second, first);
    assert_eq!(f.class_of(f.extra), C::Deleted);
    assert_eq!(f.steps(), steps);
}

#[test]
fn cr21_c1d_an_id_of_the_wrong_form_is_refused() {
    let f = fixture();
    let steps = f.steps();
    let refusal =
        instant::classify(&f.h(), Some("bad id!".into()), f.condition, C::Main).unwrap_err();
    assert_eq!(refusal.code, "invalid_value");
    assert_eq!(f.class_of(f.condition), C::Condition);
    assert_eq!(f.steps(), steps);
}

#[test]
fn cr21_c1e_the_phone_and_the_mac_never_share_an_id() {
    let f = fixture();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let steps = f.steps();
    let (status, _) = phone_classify(&f, &phone, &token, f.condition, "main", Some("x-1"));
    assert_eq!(status, 200);
    let mac = instant::classify(&f.h(), Some("x-1".into()), f.extra, C::Condition).unwrap();
    assert!(!mac.repeat);
    assert_eq!(f.class_of(f.condition), C::Main);
    assert_eq!(f.class_of(f.extra), C::Condition);
    assert_eq!(f.steps(), steps + 2, "both acted");
    // The phone's id stays the phone's: its repeat answers its own outcome and does nothing.
    let (status, body) = phone_classify(&f, &phone, &token, f.condition, "main", Some("x-1"));
    assert_eq!(status, 200);
    assert_eq!(body["ok"], true);
    assert_eq!(f.steps(), steps + 2);
}

// ---- CR21·C2: one revision counter (IA4) ----

#[test]
fn cr21_c2a_a_view_read_after_an_answer_holds_it() {
    let f = fixture();
    let answer =
        instant::classify(&f.h(), Some("m2-1".into()), f.back_photo, C::Condition).unwrap();
    let r = answer.rev.unwrap();
    let (view, rev) = instant::session_view(&f.h(), f.s).unwrap();
    assert!(rev >= r, "view rev {rev} < answer rev {r}");
    let photo = view.photos.iter().find(|p| p.id == f.back_photo).unwrap();
    assert_eq!(photo.classification, C::Condition);
}

#[test]
fn cr21_c2b_one_counter_across_sessions() {
    let f = fixture();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let mut ws = rt.block_on(connect(&phone, &token));
    rt.block_on(drain(&mut ws, Duration::from_millis(200)));
    let r_a = instant::classify(&f.h(), None, f.condition, C::Main)
        .unwrap()
        .rev
        .unwrap();
    let b =
        f.a.items()
            .create_local("CR21-B", "CR21-B", "Table", None)
            .unwrap()
            .1
            .session
            .id;
    let photo_b = f.a.add_photo(b, "CR21-B.ARW").unwrap().id;
    let r_b = instant::classify(&f.h(), None, photo_b, C::Main)
        .unwrap()
        .rev
        .unwrap();
    assert!(r_b > r_a, "rB {r_b} ≤ rA {r_a}");
    rt.block_on(drain(&mut ws, Duration::from_millis(200)));
    f.a.sessions().activate(b).unwrap();
    let messages = rt.block_on(until(&mut ws, |m| {
        m["type"] == "session" && m["session_id"] == b
    }));
    let rev = messages.last().unwrap()["rev"].as_u64().unwrap();
    assert!(rev > r_b, "message rev {rev} ≤ rB {r_b}");
}

#[test]
fn cr21_c2c_the_phone_and_the_mac_read_one_counter() {
    let f = fixture();
    instant::classify(&f.h(), None, f.back_photo, C::Condition).unwrap();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let (status, body) = send(&phone.url("/api/phone/v1/session"), &token, None, None);
    assert_eq!(status, 200);
    let (_, rev) = instant::session_view(&f.h(), f.s).unwrap();
    assert_eq!(body["rev"].as_u64(), Some(rev));
}

// ---- CR21·C3: one classify rule (IA7) ----

#[test]
fn cr21_c3a_a_shot_photo_to_condition_on_the_mac() {
    let f = fixture();
    instant::classify(&f.h(), None, f.back_photo, C::Condition).unwrap();
    assert_eq!(f.class_of(f.back_photo), C::Condition);
    assert_eq!(f.position_of(f.back_photo), Some(2), "Condition's end");
    assert_eq!(f.in_shot(f.finals[1]), None, "Back empty");
    assert_eq!(f.next_shot(), Some(f.shoots[1]), "Back is the current shot");
    assert_eq!(f.undo_label().as_deref(), Some("Condition 02"));
}

#[test]
fn cr21_c3b_the_same_through_the_phone_route() {
    let mac = fixture();
    instant::classify(&mac.h(), None, mac.back_photo, C::Condition).unwrap();
    let f = fixture();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let (status, body) = phone_classify(&f, &phone, &token, f.back_photo, "condition", None);
    assert_eq!(status, 200, "{body}");
    assert_eq!(f.class_of(f.back_photo), C::Condition);
    assert_eq!(f.position_of(f.back_photo), Some(2));
    assert_eq!(f.in_shot(f.finals[1]), None);
    assert_eq!(f.next_shot(), Some(f.shoots[1]));
    assert_eq!(f.arrangement(), mac.arrangement());
    assert_eq!(f.undo_label(), mac.undo_label());
    assert_eq!(f.undo_label().as_deref(), Some("Condition 02"));
}

#[test]
fn cr21_c3c_the_phone_classifies_an_unreviewed_photo() {
    let f = fixture();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let (status, body) = phone_classify(&f, &phone, &token, f.unreviewed, "main", None);
    assert_eq!(status, 200, "{body}");
    assert_eq!(f.class_of(f.unreviewed), C::Main);
    // Front, Back, the extra, then the photo: Main's end, in no shot.
    assert_eq!(f.position_of(f.unreviewed), Some(4));
    assert!(f.finals.iter().all(|n| f.in_shot(*n) != Some(f.unreviewed)));
}

#[test]
fn cr21_c3d_one_mirror_tag_per_classify() {
    let mac = fixture();
    mac.clear_mirror_tags();
    instant::classify(&mac.h(), None, mac.back_photo, C::Condition).unwrap();
    assert_eq!(mac.queued_mirror_tags(), vec![mac.back_photo]);
    assert_eq!(mac.class_of(mac.back_photo), C::Condition, "blue");
    let f = fixture();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    f.clear_mirror_tags();
    let (status, _) = phone_classify(&f, &phone, &token, f.back_photo, "condition", None);
    assert_eq!(status, 200);
    assert_eq!(f.queued_mirror_tags(), vec![f.back_photo]);
    assert_eq!(f.class_of(f.back_photo), C::Condition, "blue");
}

// ---- CR21·C5: "Arranged — next" answers without a next session ----

/// A session with one Main photo and its adjusted preview (as `r11_arranged.rs`'s `ready`).
fn ready(a: &TestApp, sku: &str) -> i64 {
    let s = a
        .items()
        .create_local(sku, "Oak chair", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    let dir = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{sku}.ARW"));
    fs::write(&raw, sku).unwrap();
    let p = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: s,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.fake
        .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
    a.review().classify(p.id, C::Main).unwrap();
    a.store().adjusted_event(&p.raw_path, false).unwrap();
    let generation = a.store().adjusted_gen(&p.raw_path).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{}-{generation}.jpg", p.id));
    fs::write(&path, SyntheticJpeg::rgb(1600, 1200, [180, 80, 40])).unwrap();
    a.store()
        .complete_preview(&p.raw_path, generation, path.to_str().unwrap(), None, None)
        .unwrap();
    s
}

#[test]
fn cr21_c5a_arranged_queues_research_and_answers_its_revision() {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(1_762_900_000_000);
    let s = ready(&a, "CR21-A");
    let h = a.app.handles();
    let answer = instant::arrange(&h, Some("m5-1".into()), s).unwrap();
    assert!(a.sessions().get(s).unwrap().session.arranged_at.is_some());
    assert_eq!(
        serde_json::to_value(&answer.value).unwrap(),
        json!({"research_queued": true})
    );
    assert_eq!(answer.rev, Some(h.revisions().of(s)));
}

#[test]
fn cr21_c5b_arranged_without_research() {
    let a = TestApp::new().unwrap();
    let s = ready(&a, "CR21-B");
    let h = a.app.handles();
    let answer = instant::arrange(&h, None, s).unwrap();
    assert!(a.sessions().get(s).unwrap().session.arranged_at.is_some());
    assert_eq!(
        serde_json::to_value(&answer.value).unwrap(),
        json!({"research_queued": false})
    );
    assert_eq!(answer.rev, Some(h.revisions().of(s)));
}

#[test]
fn cr21_c5c_an_unknown_session_is_not_found() {
    in_own_process(
        module_path!(),
        "cr21_c5c_an_unknown_session_is_not_found",
        || {
            let log = Log::capture();
            let a = TestApp::new().unwrap();
            let s = ready(&a, "CR21-C");
            let h = a.app.handles();
            let refusal = instant::arrange(&h, Some("m5-3".into()), 999_999).unwrap_err();
            assert_eq!(refusal.code, "not_found");
            assert!(a.sessions().get(s).unwrap().session.arranged_at.is_none());
            let lines = log.done();
            assert!(
                lines.iter().any(|l| matches_ms(
                    l,
                    "action.done kind=session_arrange_next subject=session:999999 request=m5-3 ms=",
                    " outcome=refused:not_found"
                )),
                "{lines:?}"
            );
        },
    );
}

// ---- CR21·C6: every announced change takes a revision ----

#[test]
fn cr21_c6a_an_arrival_takes_a_revision_the_phone_hears() {
    let f = fixture();
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let mut ws = rt.block_on(connect(&phone, &token));
    rt.block_on(drain(&mut ws, Duration::from_millis(200)));
    let before = f.h().revisions().of(f.s);
    set(&f.a, f.s, Current::Shot(f.shots[2]));
    arrive(&f.a, f.s, 200);
    let after = f.h().revisions().of(f.s);
    assert!(after > before, "{after} ≤ {before}");
    rt.block_on(until(&mut ws, |m| {
        m["type"] == "session" && m["rev"].as_u64() == Some(after)
    }));
}

// ---- CR21·C7: the log (IA9) ----

#[test]
fn cr21_c7a_each_classify_logs_its_time() {
    in_own_process(
        module_path!(),
        "cr21_c7a_each_classify_logs_its_time",
        || {
            let log = Log::capture();
            let f = fixture();
            instant::classify(&f.h(), Some("m1-1".into()), f.condition, C::Main).unwrap();
            instant::classify(&f.h(), Some("m1-1".into()), f.condition, C::Main).unwrap();
            let prefix = format!(
                "action.done kind=photos_classify subject=session:{} request=m1-1 ms=",
                f.s
            );
            let lines = log.done();
            assert_eq!(lines.len(), 2, "{lines:?}");
            assert!(matches_ms(&lines[0], &prefix, " outcome=ok"), "{lines:?}");
            assert!(
                matches_ms(&lines[1], &prefix, " outcome=ok repeat=true"),
                "{lines:?}"
            );
        },
    );
}

#[test]
fn cr21_c7b_a_refusal_logs_its_code() {
    in_own_process(module_path!(), "cr21_c7b_a_refusal_logs_its_code", || {
        let log = Log::capture();
        let f = fixture();
        instant::delete(&f.h(), None, f.extra).unwrap();
        f.a.store()
            .mark_denial_files_deleted(f.extra, f.a.clock.now_ms())
            .unwrap();
        instant::classify(&f.h(), Some("m1-3".into()), f.extra, C::Main).unwrap_err();
        let prefix = format!(
            "action.done kind=photos_classify subject=session:{} request=m1-3 ms=",
            f.s
        );
        let lines = log.done();
        assert!(
            lines
                .iter()
                .any(|l| matches_ms(l, &prefix, " outcome=refused:invalid_value")),
            "{lines:?}"
        );
    });
}
