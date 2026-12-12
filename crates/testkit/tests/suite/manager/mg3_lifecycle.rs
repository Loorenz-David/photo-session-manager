//! MG3·U4 (`plans/MG3_activity_tracker.md`): launch and quit (09D §6.5, MC-MG11 §10), the phone's
//! hooks (D6, MC-MG8 §1), a camera photo as an activity signal (MC-MG9 §1 (c)), Manager off
//! changing nothing else (M-MG5). Rows MG3·C19, C20(a)(b), C23, C24(a).
//! (C20(c) is a unit test of `quit.rs`; C24(b) and C25(a) go through the desktop's
//! command layer, `commands/work.rs`; C21, C22, C25(b) are window tests.)
use super::mg3_answers::{refusal, stopped_in_manager, tracking_a};
use super::mg3_inputs::{
    activity_calls, capture_into, configure, configured, publish, report, session, task,
};
use super::mg3_sender::{ROUTE_A, launched, sent, sent_since, set, shape};
use psm_core::domain::{session::PublishStep, work::Desired};
use psm_integrations::work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, FakeManager, MANAGER_KEY, WORKER_A},
    phone::TestPhone,
};
use serde_json::{Value as Json, json};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

// ---- C19: the launch reconciliation ----

/// Re-derived by MGCb (book 09D §6.5, E36): the relaunch is this Mac's own leftover, so the launch
/// `set` takes it back (`takeOver: true`) and is applied.
#[test]
fn mg3_c19a_launch_reads_then_takes_back_its_own_leftover() {
    let (mut a, _s7) = tracking_a();
    let before = sent(&a)[0].body["instanceId"].as_str().unwrap().to_owned();
    assert!(
        a.fake_manager().activity(WORKER_A)["current"].is_object(),
        "the previous instance left a current"
    );
    let from = activity_calls(&a).len();
    a.kill_and_restart().unwrap();
    a.tick(5_000).unwrap();
    let calls: Vec<_> = activity_calls(&a).into_iter().skip(from).collect();
    let methods: Vec<(&str, &str, Option<&str>)> = calls
        .iter()
        .map(|c| {
            (
                c.method.as_str(),
                c.path.as_str(),
                c.activity_header.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        methods,
        vec![
            ("GET", ROUTE_A, Some("user")),
            ("PUT", ROUTE_A, Some("user")),
        ]
    );
    let body = calls[1].body.clone().unwrap();
    assert_eq!(body["intent"], json!("set"));
    assert_eq!(body["activity"], Json::Null);
    assert_eq!(body["takeOver"], json!(true));
    assert_eq!(body["sequence"], json!(1));
    let now = body["instanceId"].as_str().unwrap();
    assert!(now.starts_with("psm-") && now != before, "a new instanceId");
    assert_eq!(
        a.fake_manager().activity(WORKER_A)["ownerInstanceId"],
        json!(now)
    );
}

#[test]
fn mg3_c19b_launch_never_wakes() {
    let a = configured();
    a.fake_manager().script(
        ROUTE_A,
        vec![FakeAnswer::Reply(
            503,
            json!({"detail": "Service Unavailable"}),
        )],
    );
    a.tick(5_000).unwrap();
    for _ in 0..30 {
        a.tick(1_000).unwrap();
    }
    let calls = activity_calls(&a);
    assert_eq!(calls.len(), 1, "the launch GET only: {calls:?}");
    assert_eq!(calls[0].method, "GET");
    assert!(sent(&a).is_empty(), "no set at launch");
    let (s7, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent(&a)),
        vec![set(true, "photography_task", Some("PSMT-01"))],
        "the first photographer-caused set"
    );
    let woke = a
        .fake_manager()
        .calls()
        .into_iter()
        .filter(|c| c.host == "wake.test")
        .count();
    assert_eq!(woke, 0, "no call to the wake server");
}

#[test]
fn mg3_c19c_another_mac_owns_it() {
    let a = configured();
    let held = json!({"ok": true, "data": {"activity": a.fake_manager().activity(WORKER_A)}});
    a.fake_manager().script(
        ROUTE_A,
        vec![
            FakeAnswer::Reply(200, held),
            refusal(409, "INSTANCE_SUPERSEDED"),
        ],
    );
    a.tick(5_000).unwrap();
    assert_eq!(shape(&sent(&a)), vec![set(false, "null", None)]);
    assert_eq!(
        a.app.work.state(),
        psm_core::domain::work::TrackerState::Superseded
    );
    for _ in 0..300 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(sent(&a).len(), 1, "no retry");
}

// ---- C20: the quit ----

#[test]
fn mg3_c20a_quit_says_nothing() {
    let (a, _s7) = tracking_a();
    let from = activity_calls(&a).len();
    assert!(a.app.work.quit(2_000), "answered in time");
    let calls: Vec<_> = activity_calls(&a).into_iter().skip(from).collect();
    assert_eq!(calls.len(), 1, "one set: {calls:?}");
    assert_eq!(calls[0].method, "PUT");
    assert_eq!(calls[0].activity_header.as_deref(), Some("user"));
    let body = calls[0].body.clone().unwrap();
    assert_eq!(body["intent"], json!("set"));
    assert_eq!(body["activity"], Json::Null);
    assert_eq!(body["takeOver"], json!(false));
}

/// Holds every activity `PUT` after [`Blocker::arm`] until [`Blocker::release`], then lets the
/// fake answer it.
struct Blocker {
    fake: Arc<FakeManager>,
    state: Mutex<(bool, bool)>,
    changed: Condvar,
    puts: Mutex<usize>,
}

impl Blocker {
    fn arm(&self) {
        self.state.lock().unwrap().0 = true;
    }
    fn release(&self) {
        self.state.lock().unwrap().1 = true;
        self.changed.notify_all();
    }
    fn puts(&self) -> usize {
        *self.puts.lock().unwrap()
    }
}

impl ManagerHttp for Blocker {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        if req.method == "PUT" && req.url.ends_with("/activity") {
            *self.puts.lock().unwrap() += 1;
            let mut s = self.state.lock().unwrap();
            while s.0 && !s.1 {
                s = self.changed.wait(s).unwrap();
            }
        }
        self.fake.send(req)
    }
}

#[test]
fn mg3_c20b_quit_is_bounded_and_quiet() {
    // Applied Task, the quit `set` blocks.
    let mut a = TestApp::with_manager().unwrap();
    let blocker = Arc::new(Blocker {
        fake: a.manager.clone().unwrap(),
        state: Mutex::new((false, false)),
        changed: Condvar::new(),
        puts: Mutex::new(0),
    });
    psm_integrations::work::with_test_manager(&a.app.paths, blocker.clone());
    a.kill_and_restart().unwrap();
    configure(&a);
    a.tick(5_000).unwrap();
    let (s7, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    assert_eq!(blocker.puts(), 2, "the launch set and the task set");
    blocker.arm();
    let started = Instant::now();
    let answered = a.app.work.quit(2_000);
    let took = started.elapsed();
    assert!(!answered, "the blocked set is not answered");
    assert!(
        took < Duration::from_millis(2_100),
        "the quit returned after {took:?}"
    );
    blocker.release();
    for _ in 0..120 {
        a.tick(1_000).unwrap();
    }
    assert_eq!(blocker.puts(), 3, "the quit set once, never retried");

    // Applied null: nothing to say.
    let a = launched();
    let from = activity_calls(&a).len();
    assert!(!a.app.work.quit(2_000));
    assert_eq!(activity_calls(&a).len(), from, "applied null sends nothing");

    // A latch holds: nothing to say.
    let (a, _) = stopped_in_manager();
    let from = activity_calls(&a).len();
    assert!(!a.app.work.quit(2_000));
    assert_eq!(activity_calls(&a).len(), from, "a latch sends nothing");
}

// ---- C23: the phone's hooks and a camera photo ----

fn phone_send(phone: &TestPhone, method: &str, path: &str, token: &str) -> u16 {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let client = reqwest::Client::new();
            let req = match method {
                "POST" => client.post(phone.url(path)),
                _ => client.get(phone.url(path)),
            };
            req.bearer_auth(token)
                .send()
                .await
                .unwrap()
                .status()
                .as_u16()
        })
}

#[test]
fn mg3_c23a_phone_hooks() {
    let a = configured();
    let (s7, _) = session(&a, "PSMT-01", None);
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    assert_eq!(a.app.work.desired(), Desired::Nothing, "idle at launch");
    let status = phone_send(
        &phone,
        "POST",
        &format!("/api/phone/v1/sessions/{s7}/open"),
        &token,
    );
    assert_eq!(status, 200);
    // Tracked S7 and the activity signal refreshed: D names S7.
    assert_eq!(a.app.work.desired(), task(s7, "PSMT-01"));
    // Idle again by the timer (10 minutes), then a read refreshes nothing.
    a.tick(10 * 60_000).unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing);
    let status = phone_send(&phone, "GET", "/api/phone/v1/session", &token);
    assert_eq!(status, 200);
    assert_eq!(
        a.app.work.desired(),
        Desired::Nothing,
        "a read is no signal"
    );
}

#[test]
fn mg3_c23b_a_camera_photo_ends_idle() {
    let a = launched();
    let (s7, _) = session(&a, "PSMT-01", None);
    report(&a, Some(s7));
    a.tick(1_000).unwrap();
    let from = sent(&a).len();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "idle");
    let folder = a
        .store()
        .item(a.store().session(s7).unwrap().session.item_id.unwrap())
        .unwrap()
        .folder_key;
    capture_into(&a, &folder, "DSC00001.ARW");
    a.tick(1_000).unwrap();
    assert_eq!(
        shape(&sent_since(&a, from)),
        vec![set(true, "photography_task", Some("PSMT-01"))]
    );
}

// ---- C24(a): Manager off changes nothing else ----

/// Answers every Manager call the same way (`None`: no network).
struct Fixed(Option<(u16, Json)>);

impl ManagerHttp for Fixed {
    fn send(&self, _req: HttpCall) -> Result<HttpReply, NetError> {
        match &self.0 {
            Some((status, body)) => Ok(HttpReply {
                status: *status,
                body: body.to_string().into_bytes(),
            }),
            None => Err(NetError::Connect),
        }
    }
}

/// The outcome of the photography steps: S7's photo files, the search hits, the publish step.
type Outcome = (Vec<String>, Vec<String>, Option<PublishStep>);

/// Publishes S7, captures a photo into S7, searches "PSMT" (input and ticks between). The publish
/// goes first: the helper renders only its own Main photo.
fn photography(a: &TestApp) -> Outcome {
    let (s7, item) = session(a, "PSMT-01", None);
    session(a, "PSMT-02", None);
    a.app.work.input().unwrap();
    report(a, Some(s7));
    a.tick(1_000).unwrap();
    publish(a, s7);
    let step = a.store().latest_publish(s7).unwrap().map(|l| l.step);
    let folder = a.store().item(item).unwrap().folder_key;
    capture_into(a, &folder, "DSC00001.ARW");
    let mut photos: Vec<String> = super::mg3_inputs::db(a)
        .prepare("SELECT raw_path FROM photos WHERE session_id=?1")
        .unwrap()
        .query_map([s7], |r| r.get::<_, String>(0))
        .unwrap()
        .map(|p| {
            std::path::Path::new(&p.unwrap())
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        // The publish helper's file name carries the clock (`<folder>_M<ms>.ARW`).
        .map(|name| match name.split_once("_M") {
            Some((folder, _)) => format!("{folder}_M<ms>.ARW"),
            None => name,
        })
        .collect();
    photos.sort();
    let hits: Vec<String> =
        psm_integrations::session_actions::search_items(&a.app.handles(), "PSMT")
            .unwrap()
            .into_iter()
            .map(|h| h.sku)
            .collect();
    (photos, hits, step)
}

#[test]
fn mg3_c24a_manager_off_changes_nothing_else() {
    let baseline = photography(&TestApp::with_fake_shop().unwrap());
    assert_eq!(baseline.2, Some(PublishStep::Done));

    // No key (configured, then the key cleared).
    let a = configured();
    a.app.work.key_clear().unwrap();
    assert_eq!(photography(&a), baseline, "no key");

    // Every call refused with 401 (a key Manager does not accept).
    let a = configured();
    a.app.work.key_set(&format!("{MANAGER_KEY}-wrong")).unwrap();
    assert_eq!(photography(&a), baseline, "401");

    // The routes are not deployed; no network.
    for (label, answer) in [
        ("404", Some((404, json!({"detail": "Not Found"})))),
        ("no network", None),
    ] {
        let mut a = TestApp::with_manager().unwrap();
        psm_integrations::work::with_test_manager(&a.app.paths, Arc::new(Fixed(answer)));
        a.kill_and_restart().unwrap();
        configure(&a);
        a.tick(5_000).unwrap();
        assert_eq!(photography(&a), baseline, "{label}");
    }
}
