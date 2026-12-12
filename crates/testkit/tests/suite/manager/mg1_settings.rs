//! MG1·U3 (`plans/MG1_connection.md`): Settings → Manager's backend over the fake Manager:
//! settings and defaults, the key's custody, Test connection, the lists, the photographer choice,
//! and Manager off leaving the app alone. Rows MG1·C11–C15.
use psm_core::{
    Error,
    domain::work::{KEY_ACCOUNT, PauseReasonChoice, Photographer},
    ports::secrets::SecretStore,
    services::work::{Connection, TestResult, WorkSettingsPatch},
};
use psm_testkit::{
    TestApp,
    fake_manager::{
        FakeAnswer, MANAGER_KEY, REASON, REASON_NAME, SERVER, WAKE, WORKER_A, WORKER_A_NAME,
        WORKER_B, WORKER_B_NAME,
    },
};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

const WORKERS: &str = "/api/v1/photography/workers";

fn app() -> TestApp {
    TestApp::with_manager().unwrap()
}

fn photographer(id: &str, name: &str) -> Photographer {
    Photographer {
        worker_id: id.into(),
        username: name.into(),
    }
}

fn both() -> Vec<Photographer> {
    vec![
        photographer(WORKER_A, WORKER_A_NAME),
        photographer(WORKER_B, WORKER_B_NAME),
    ]
}

fn reason() -> PauseReasonChoice {
    PauseReasonChoice {
        id: REASON.into(),
        name: REASON_NAME.into(),
    }
}

fn slot(a: &TestApp) -> Option<serde_json::Value> {
    psm_infra::settings_file::Settings::open(&a.app.paths)
        .unwrap()
        .work_tracker
}

fn refusal(result: psm_core::Result<impl std::fmt::Debug>) -> String {
    match result {
        Err(Error::InvalidValue(text)) => text,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Every log line `f` writes on this thread, unredacted (so a key that reached a log at all
/// shows).
fn capture_log(f: impl FnOnce()) -> String {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
}

#[test]
fn mg1_c11a_defaults_without_a_slot() {
    let a = app();
    let s = a.app.work.settings().unwrap();
    assert!(!s.enabled);
    assert_eq!(s.server, "https://api-manager.beyoworkaroundtheclock.com");
    assert_eq!(s.wake_server, "https://manager.beyoworkaroundtheclock.com");
    assert_eq!(s.photographers, vec![]);
    assert_eq!(s.current, None);
    assert_eq!(s.pause_reason, None);
    assert_eq!(s.idle_minutes, 10);
    assert!(!s.key_stored);
    assert_eq!(s.status.connection, Connection::NotConnected);
    assert_eq!(slot(&a), None, "reading writes nothing");
}

#[test]
fn mg1_c11b_a_save_round_trips_across_a_restart() {
    let mut a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            server: Some(SERVER.into()),
            wake_server: Some(WAKE.into()),
            photographers: Some(vec![photographer(WORKER_A, WORKER_A_NAME)]),
            pause_reason: Some(Some(reason())),
            idle_minutes: Some(25),
            ..Default::default()
        })
        .unwrap();
    a.kill_and_restart().unwrap();
    let s = a.app.work.settings().unwrap();
    assert_eq!(
        (
            s.server.as_str(),
            s.wake_server.as_str(),
            s.photographers.clone(),
            s.pause_reason.clone(),
            s.idle_minutes
        ),
        (
            SERVER,
            WAKE,
            vec![photographer(WORKER_A, WORKER_A_NAME)],
            Some(reason()),
            25
        )
    );
    assert_eq!(
        slot(&a).unwrap(),
        json!({
            "enabled": false,
            "server": SERVER,
            "wake_server": WAKE,
            "photographers": [{"worker_id": WORKER_A, "username": WORKER_A_NAME}],
            "current": WORKER_A,
            "pause_reason": {"id": REASON, "name": REASON_NAME},
            "idle_minutes": 25
        })
    );
    let file = std::fs::read_to_string(a.app.paths.settings()).unwrap();
    for secret in [MANAGER_KEY, "u name", "p/w", "ftp-pw-unique-1"] {
        assert!(!file.contains(secret), "settings.json holds a secret");
    }
}

#[test]
fn mg1_c11c_refusals_save_nothing() {
    let a = app();
    for minutes in [0, 121] {
        assert_eq!(
            refusal(a.app.work.save(WorkSettingsPatch {
                idle_minutes: Some(minutes),
                ..Default::default()
            })),
            "Idle pause after must be 1 to 120 minutes"
        );
    }
    assert_eq!(
        refusal(a.app.work.save(WorkSettingsPatch {
            server: Some("http://manager.example.com".into()),
            ..Default::default()
        })),
        "Use an https address (http only for this Mac)"
    );
    assert_eq!(slot(&a), None);
}

#[test]
fn mg1_c12a_the_key_is_kept_in_the_keychain_only() {
    let a = app();
    let mut views = vec![];
    let log = capture_log(|| {
        views.push(a.app.work.key_set(MANAGER_KEY).unwrap());
        views.push(a.app.work.settings().unwrap());
        assert_eq!(a.app.work.test().unwrap().result, TestResult::Connected);
    });
    assert_eq!(
        a.secrets.get(KEY_ACCOUNT).unwrap().as_deref(),
        Some(MANAGER_KEY)
    );
    assert!(views.iter().all(|v| v.key_stored));
    for view in &views {
        assert!(!serde_json::to_string(view).unwrap().contains(MANAGER_KEY));
    }
    assert!(log.contains("work.key set"), "the log was captured: {log}");
    assert!(!log.contains(MANAGER_KEY), "the key reached a log line");
    let events = serde_json::to_string(&*a.events.0.lock().unwrap()).unwrap();
    assert!(events.contains("work_changed"));
    assert!(!events.contains(MANAGER_KEY), "the key reached an event");
}

#[test]
fn mg1_c12b_removing_the_key_switches_tracking_off() {
    let a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(both()),
            current: Some(Some(WORKER_A.into())),
            pause_reason: Some(Some(reason())),
            enabled: Some(true),
            ..Default::default()
        })
        .unwrap();
    let s = a.app.work.key_clear().unwrap();
    assert_eq!(a.secrets.get(KEY_ACCOUNT).unwrap(), None);
    assert!(!s.key_stored);
    assert_eq!(s.status.connection, Connection::NotConnected);
    assert!(!s.enabled);
    assert_eq!(slot(&a).unwrap()["enabled"], json!(false));
}

#[test]
fn mg1_c13a_test_connection_connected_in_the_background() {
    let a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    let test = a.app.work.test().unwrap();
    assert_eq!((test.result, test.detail), (TestResult::Connected, None));
    assert_eq!(
        a.app.work.settings().unwrap().status.connection,
        Connection::Connected
    );
    let calls = a.fake_manager().calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (calls[0].path.as_str(), calls[0].activity_header.as_deref()),
        (WORKERS, Some("background"))
    );
}

#[test]
fn mg1_c13b_key_refused_and_not_ready() {
    let a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.fake_manager().script(
        WORKERS,
        vec![
            FakeAnswer::Reply(401, json!({"ok": false, "error": "Unauthorized."})),
            FakeAnswer::Reply(404, json!({"detail": "Not Found"})),
        ],
    );
    assert_eq!(a.app.work.test().unwrap().result, TestResult::KeyRefused);
    assert_eq!(
        a.app.work.settings().unwrap().status.connection,
        Connection::KeyRefused
    );
    assert_eq!(a.app.work.test().unwrap().result, TestResult::NotReady);
    assert_eq!(
        a.app.work.settings().unwrap().status.connection,
        Connection::NotReady
    );
}

#[test]
fn mg1_c13c_no_answer_starts_a_wake() {
    // Re-derived by MG4 (`plans/MG4_wake_flow.md`): the same input; Test connection now answers
    // `waking` at once and waits in the wake flow, whose first call the lane makes.
    for failure in [FakeAnswer::Hang, FakeAnswer::Refuse] {
        let a = app();
        a.app.work.key_set(MANAGER_KEY).unwrap();
        a.fake_manager().script(WORKERS, vec![failure]);
        let test = a.app.work.test().unwrap();
        assert_eq!(
            (test.result, test.detail.as_deref()),
            (TestResult::Waking, None)
        );
        assert_eq!(
            a.app.work.settings().unwrap().status.connection,
            Connection::Waking
        );
        assert_eq!(a.fake_manager().calls().len(), 1);
        a.tick(0).unwrap();
        let calls = a.fake_manager().calls();
        assert_eq!(
            calls
                .iter()
                .map(|c| (c.method.as_str(), c.path.as_str(), c.key_sent))
                .collect::<Vec<_>>(),
            [("GET", WORKERS, true), ("POST", "/system/wake", false)]
        );
    }
}

#[test]
fn mg1_c14a_the_worker_list() {
    let a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    assert_eq!(a.app.work.workers().unwrap(), both());
    let calls = a.fake_manager().calls();
    assert_eq!(
        calls
            .iter()
            .map(|c| (
                c.method.as_str(),
                c.path.as_str(),
                c.activity_header.as_deref()
            ))
            .collect::<Vec<_>>(),
        [("GET", WORKERS, Some("user"))]
    );
}

#[test]
fn mg1_c14b_the_reason_list() {
    let a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    assert_eq!(a.app.work.pause_reasons(WORKER_A).unwrap(), vec![reason()]);
    let calls = a.fake_manager().calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (
            calls[0].path.as_str(),
            calls[0].query.as_deref(),
            calls[0].activity_header.as_deref()
        ),
        (
            "/api/v1/photography/pause-reasons",
            Some("workerId=wrk-a"),
            Some("user")
        )
    );
}

#[test]
fn mg1_c14c_lists_never_wake_and_need_a_key() {
    let a = app();
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.fake_manager().script(
        WORKERS,
        vec![FakeAnswer::Raw(503, b"<html>asleep</html>".to_vec())],
    );
    assert_eq!(
        refusal(a.app.work.workers()),
        "Manager is asleep · Test connection wakes it"
    );
    assert_eq!(a.fake_manager().calls().len(), 1, "no wake call");
    a.app.work.key_clear().unwrap();
    assert_eq!(refusal(a.app.work.workers()), "Not connected");
    assert_eq!(refusal(a.app.work.pause_reasons(WORKER_A)), "Not connected");
    assert_eq!(a.fake_manager().calls().len(), 1, "no call without a key");
}

#[test]
fn mg1_c15a_choosing_who_is_shooting() {
    let a = app();
    a.app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(both()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        a.app
            .work
            .photographer(Some(WORKER_B.into()))
            .unwrap()
            .current
            .as_deref(),
        Some(WORKER_B)
    );
    assert_eq!(
        refusal(a.app.work.photographer(Some("wrk-x".into()))),
        "Unknown photographer"
    );
    assert_eq!(
        a.app.work.settings().unwrap().current.as_deref(),
        Some(WORKER_B)
    );
    assert_eq!(a.app.work.photographer(None).unwrap().current, None);
}

#[test]
fn mg1_c15b_the_switch_needs_a_key_a_photographer_and_a_reason() {
    let a = app();
    let on = || WorkSettingsPatch {
        enabled: Some(true),
        ..Default::default()
    };
    let needs = "Needs a key, a photographer and a pause reason";
    assert_eq!(refusal(a.app.work.save(on())), needs);
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            photographers: Some(both()),
            current: Some(Some(WORKER_A.into())),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(refusal(a.app.work.save(on())), needs);
    assert!(!a.app.work.settings().unwrap().enabled);
    a.app
        .work
        .save(WorkSettingsPatch {
            pause_reason: Some(Some(reason())),
            ..Default::default()
        })
        .unwrap();
    assert!(a.app.work.save(on()).unwrap().enabled);
    assert_eq!(slot(&a).unwrap()["enabled"], json!(true));
}

/// What a photo arriving and a search do (A10's arrival: a filed RAW seen by the watcher).
fn photography(a: &TestApp) -> (Vec<(String, String)>, Vec<String>) {
    let session = a
        .items()
        .create_local("PSMT-01", "Chair", "object", None)
        .unwrap()
        .1
        .session
        .id;
    let file: PathBuf = a
        .dir
        .path()
        .join("Capture One Session/Capture/PSMT-01/DSC00001.ARW");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"raw bytes").unwrap();
    a.watcher_event(&file).unwrap();
    a.tick(1_000).unwrap();
    let db = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    let mut statement = db
        .prepare("SELECT session_id, classification FROM photos ORDER BY id")
        .unwrap();
    let photos = statement
        .query_map([], |r| {
            Ok((
                (r.get::<_, i64>(0)? == session).to_string(),
                r.get::<_, String>(1)?,
            ))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let hits = psm_integrations::session_actions::search_items(&a.app.handles(), "PSMT")
        .unwrap()
        .into_iter()
        .map(|h| format!("{} {} {}", h.kind, h.sku, h.title))
        .collect();
    (photos, hits)
}

#[test]
fn mg1_c15c_manager_off_leaves_the_app_alone() {
    let with_manager = app();
    let without = TestApp::with_fake_shop().unwrap();
    let outcome = photography(&with_manager);
    assert_eq!(outcome.0.len(), 1, "the photo arrived: {outcome:?}");
    assert_eq!(outcome, photography(&without));
    assert_eq!(with_manager.fake_manager().calls(), vec![]);
}
