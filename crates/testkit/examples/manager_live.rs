//! MG9 — the live check (book 09D §14, §14.1, MC-MG13 §3; plan `MG9_live_check.md`).
//!
//! Our backend, with its real Manager adapter and `ReqwestManager`, drives the **local** Manager
//! that `tools/manager_local/run.sh up` started (never production): the scripted day and the
//! §14.1 scenarios. Capture One and the shop stay fakes (`TestApp::with_manager_transport`).
//! Between steps Manager's own records are read back with `run.sh read --json`.
//!
//! Run only by `tools/manager_local/run.sh live` (not part of `cargo test`):
//! `manager_live --server http://127.0.0.1:<port> --wake http://127.0.0.1:<wake>
//!  --state ~/.psm-local-manager/state.json --run tools/manager_local/run.sh`
//!
//! Prints one `PASS`/`FAIL` line per plan row. Never prints the key, a worker id or any other
//! Manager id. Every call passes the host guard: a call to any host but `127.0.0.1` aborts the
//! run before it is sent (row C6(b)).
use psm_core::{
    domain::{
        photo::{Classification, NewPhoto, PhotoSource},
        session::PublishStep,
        work::{PauseReasonChoice, TrackerState},
    },
    ports::clock::Clock,
    services::work::{Cause, CorrectionState, SupplierSearch, WorkSettingsPatch},
};
use psm_integrations::{
    session_actions::{self, SupplierPick},
    work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError, ReqwestManager},
};
use psm_testkit::{ConfirmAsShown, TestApp, fixtures::synthetic_jpeg::SyntheticJpeg};
use serde_json::{Value as Json, json};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

const PHOTOGRAPHER: &str = "psm-test";
const REASON_NAME: &str = "Product photos";
const LOOPBACK: &str = "127.0.0.1";

// ------------------------------------------------------------------ the host guard (C6(b))

/// One call that went through the guard.
#[derive(Clone)]
struct Call {
    method: String,
    /// The URL's path (it may hold a worker id: never printed).
    path: String,
    body: Option<Vec<u8>>,
    status: Option<u16>,
    reply: Json,
    /// The answer was discarded and the call reported as a timeout (C2(b)).
    dropped: bool,
}

impl Call {
    fn body(&self) -> Json {
        self.body
            .as_deref()
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or(Json::Null)
    }
    fn is_activity_put(&self) -> bool {
        self.method == "PUT" && self.path.ends_with("/activity")
    }
    fn is_completion(&self) -> bool {
        self.method == "POST" && self.path.ends_with("/photography/items/complete")
    }
    fn is_mark(&self) -> bool {
        self.method == "POST"
            && self
                .path
                .ends_with("/photography/items/mark-time-inaccurate")
    }
    /// `data.applied` of a 200, or the refusal code of an error answer.
    fn answer(&self) -> String {
        if let Some(applied) = self.reply.pointer("/data/applied").and_then(Json::as_str) {
            return applied.to_owned();
        }
        if let Some(result) = self.reply.pointer("/data/result").and_then(Json::as_str) {
            return result.to_owned();
        }
        match self.reply.get("error").and_then(Json::as_str) {
            Some(error) => error.split(':').next().unwrap_or("").trim().to_owned(),
            None => format!("status {:?}", self.status),
        }
    }
}

/// The real transport behind a guard: refuses (and ends the run on) any host but 127.0.0.1,
/// records every call, and can drop the answer of the next activity `set` (C2(b)).
struct Guard {
    inner: ReqwestManager,
    app_calls: Mutex<Vec<Call>>,
    direct_calls: Mutex<Vec<Call>>,
    drop_next_set: AtomicBool,
    total: AtomicUsize,
}

impl Guard {
    fn check_host(&self, url: &str) {
        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned));
        if host.as_deref() != Some(LOOPBACK) {
            println!(
                "  FAIL  MG9·C6(b) the host guard refused a call to {} — run aborted",
                host.unwrap_or_else(|| "an unparsable address".into())
            );
            println!("PSM_ABORTED");
            std::process::exit(3);
        }
        self.total.fetch_add(1, Ordering::SeqCst);
    }

    fn pass(&self, req: HttpCall, log: &Mutex<Vec<Call>>) -> Result<HttpReply, NetError> {
        self.check_host(&req.url);
        let path = reqwest::Url::parse(&req.url)
            .map(|u| u.path().to_owned())
            .unwrap_or_default();
        let is_set = req.method == "PUT"
            && path.ends_with("/activity")
            && req
                .body
                .as_deref()
                .and_then(|b| serde_json::from_slice::<Json>(b).ok())
                .is_some_and(|b| b["intent"] == "set");
        let drop = is_set && self.drop_next_set.swap(false, Ordering::SeqCst);
        let mut call = Call {
            method: req.method.clone(),
            path,
            body: req.body.clone(),
            status: None,
            reply: Json::Null,
            dropped: drop,
        };
        let reply = self.inner.send(req);
        if let Ok(r) = &reply {
            call.status = Some(r.status);
            call.reply = serde_json::from_slice(&r.body).unwrap_or(Json::Null);
        }
        log.lock().unwrap().push(call);
        if drop {
            // Sent and applied by Manager; the answer never reaches the app.
            return Err(NetError::Timeout);
        }
        reply
    }

    fn calls(&self) -> Vec<Call> {
        self.app_calls.lock().unwrap().clone()
    }
}

/// The app's side of the guard.
struct AppSide(Arc<Guard>);
impl ManagerHttp for AppSide {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        self.0.pass(req, &self.0.app_calls)
    }
}

// ------------------------------------------------------------------ the run's context

struct Live {
    guard: Arc<Guard>,
    server: String,
    wake: String,
    key: String,
    worker: String,
    reason_id: String,
    run: PathBuf,
    results: Mutex<Vec<(String, bool)>>,
}

impl Live {
    fn check(&self, row: &str, ok: bool, detail: impl std::fmt::Display) -> bool {
        if ok {
            println!("  PASS  {row}");
        } else {
            println!("  FAIL  {row}: {detail}");
        }
        self.results.lock().unwrap().push((row.to_owned(), ok));
        ok
    }

    /// A call of the run itself (not the app's) to the local Manager's API, with the key.
    fn api(&self, method: &str, path: &str) -> Json {
        let call = HttpCall {
            method: method.into(),
            url: format!("{}/api/v1/{path}", self.server),
            headers: vec![
                ("X-API-KEY".into(), self.key.clone()),
                ("X-Beyo-Activity".into(), "background".into()),
                ("Accept".into(), "application/json".into()),
            ],
            body: None,
            timeout_s: 15,
        };
        match self.guard.pass(call, &self.guard.direct_calls) {
            Ok(reply) => serde_json::from_slice(&reply.body).unwrap_or(Json::Null),
            Err(_) => Json::Null,
        }
    }

    /// Manager's current activity of the photographer (`GET …/activity`).
    fn activity(&self) -> Json {
        self.api(
            "GET",
            &format!("photography/workers/{}/activity", self.worker),
        )
        .pointer("/data/activity")
        .cloned()
        .unwrap_or(Json::Null)
    }

    /// Manager's current activity in words: `task <sku>`, `non_task <sku> with the reason`,
    /// `nothing` (no ids).
    fn current(&self) -> String {
        let activity = self.activity();
        let current = &activity["current"];
        if current.is_null() {
            return "nothing".into();
        }
        let sku = current
            .pointer("/item/sku")
            .and_then(Json::as_str)
            .unwrap_or("(no item)");
        match current["kind"].as_str() {
            Some("photography_task") => format!("task {sku}"),
            Some("non_task") => {
                let reason = if current["pauseReasonId"].as_str() == Some(&self.reason_id) {
                    "with the reason"
                } else {
                    "with another reason"
                };
                format!("non_task {sku} {reason}")
            }
            other => format!("{other:?}"),
        }
    }

    /// Manager's own records (`run.sh read --json`).
    fn read(&self, skus: &[&str]) -> Json {
        let output = std::process::Command::new(&self.run)
            .arg("read")
            .arg("--json")
            .args(skus)
            .output();
        let Ok(output) = output else {
            return Json::Null;
        };
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|l| l.strip_prefix("PSM_READ "))
            .and_then(|l| serde_json::from_str(l).ok())
            .unwrap_or(Json::Null)
    }

    fn pause_in_manager(&self, sku: &str) -> bool {
        std::process::Command::new(&self.run)
            .args(["pause", sku, PHOTOGRAPHER])
            .output()
            .is_ok_and(|o| o.status.success())
    }

    /// A configured app over the guarded real transport, its launch reconciliation done.
    fn app(&self) -> TestApp {
        let a = TestApp::with_manager_transport(Arc::new(AppSide(self.guard.clone())))
            .expect("the app opens");
        self.configure(&a);
        a.tick(5_000).expect("tick");
        a
    }

    /// Settings → Manager as the owner fills it in: addresses and key, then the photographer
    /// and the pause reason picked from Manager's own lists, then the switch on.
    fn configure(&self, a: &TestApp) {
        let work = &a.app.work;
        work.key_set(&self.key).expect("key");
        work.save(WorkSettingsPatch {
            server: Some(self.server.clone()),
            wake_server: Some(self.wake.clone()),
            ..Default::default()
        })
        .expect("addresses");
        let photographers = work.workers().expect("Manager's photographers");
        let me = photographers
            .iter()
            .find(|p| p.username == PHOTOGRAPHER)
            .expect("psm-test is listed")
            .clone();
        let reason: PauseReasonChoice = work
            .pause_reasons(&me.worker_id)
            .expect("pause reasons")
            .into_iter()
            .find(|r| r.name == REASON_NAME)
            .expect("the pause reason is offered");
        work.save(WorkSettingsPatch {
            photographers: Some(photographers),
            current: Some(Some(me.worker_id)),
            pause_reason: Some(Some(reason)),
            enabled: Some(true),
            ..Default::default()
        })
        .expect("photographer and reason");
    }
}

fn photography_steps(read: &Json, sku: &str) -> Vec<Json> {
    read.pointer(&format!("/items/{sku}/tasks"))
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .flat_map(|t| t["steps"].as_array().cloned().unwrap_or_default())
        .filter(|s| s["section"] == "Photography")
        .collect()
}

fn task_states(read: &Json, sku: &str) -> Vec<String> {
    read.pointer(&format!("/items/{sku}/tasks"))
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| t["state"].as_str().map(str::to_owned))
        .collect()
}

/// A step in words (no ids).
fn step_words(step: &Json) -> String {
    format!(
        "{} (records {}, {:.0} s, credited {}, marked {})",
        step["state"].as_str().unwrap_or("?"),
        step["working_records"],
        step["seconds"].as_f64().unwrap_or(0.0),
        step["credited"],
        step["marked"],
    )
}

/// The app's activity `PUT`s after the first `from` of all its calls: (intent, takeOver, kind,
/// sku, answer).
fn puts(calls: &[Call]) -> Vec<&Call> {
    calls.iter().filter(|c| c.is_activity_put()).collect()
}

fn put_words(call: &Call) -> String {
    let body = call.body();
    let activity = &body["activity"];
    format!(
        "{} takeOver={} {} {} → {}",
        body["intent"].as_str().unwrap_or("?"),
        body["takeOver"],
        activity["kind"].as_str().unwrap_or("nothing"),
        activity
            .pointer("/item/sku")
            .and_then(Json::as_str)
            .unwrap_or(""),
        call.answer()
    )
}

/// A local item and its session: (session id, item id).
fn session(a: &TestApp, sku: &str, barcode: Option<&str>) -> (i64, i64) {
    let (item, dto) = a
        .items()
        .create_local(sku, &format!("{sku} title"), "Chair", barcode)
        .expect("a local item");
    (dto.session.id, item.id)
}

/// The window reports `session` as its capture target, after an input.
fn open(a: &TestApp, session: Option<i64>) {
    a.app.work.input().expect("input");
    a.app.work.target(session, Cause::Window).expect("target");
}

/// Ticks one second at a time (an input every 30 s) for `seconds`.
fn keep_working(a: &TestApp, seconds: i64) {
    for s in 1..=seconds {
        if s % 30 == 0 {
            a.app.work.input().expect("input");
        }
        a.tick(1_000).expect("tick");
    }
}

/// Ticks one second at a time until `done` (at most `seconds`).
fn tick_until(a: &TestApp, seconds: i64, mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..seconds {
        if done() {
            return true;
        }
        a.tick(1_000).expect("tick");
    }
    done()
}

/// One photo, rendered, chosen as main, then published to the fake shop (as MG3's publish).
fn publish(a: &TestApp, session: i64) -> bool {
    let Ok(Some(item)) = a.store().session(session).map(|s| s.session.item_id) else {
        return false;
    };
    let Ok(folder) = a.store().item(item).map(|i| i.folder_key) else {
        return false;
    };
    let dir = a.capture_root().join(&folder);
    std::fs::create_dir_all(&dir).expect("capture folder");
    let raw = dir.join(format!("{folder}_M{}.ARW", a.clock.now_ms()));
    std::fs::write(&raw, format!("raw bytes {}", raw.display())).expect("raw");
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: session,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(psm_core::mechanisms::hash::sha256_file(&raw).expect("hash")),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .expect("photo");
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.store()
        .upsert_raw_state(&photo.raw_path, None)
        .expect("raw state");
    a.app
        .previews
        .request_initial(&photo.raw_path)
        .expect("preview");
    let issued = a
        .fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .expect("a render")
        .0
        .clone();
    a.complete_render_with(&issued, &SyntheticJpeg::rgb(600, 400, [200, 100, 50]))
        .expect("render");
    a.review()
        .classify(photo.id, Classification::Main)
        .expect("main");
    if a.app
        .publish
        .as_ref()
        .expect("publish")
        .confirm_as_shown(&[session], "Publish images")
        .is_err()
    {
        return false;
    }
    for _ in 0..12 {
        a.tick(1_100).expect("tick");
        a.complete_all_renders().expect("renders");
    }
    a.store()
        .latest_publish(session)
        .ok()
        .flatten()
        .map(|l| l.step)
        == Some(PublishStep::Done)
}

/// Ticks until the app's completion for `sku` got an answer; that call.
fn delivered(live: &Live, a: &TestApp, sku: &str, from: usize) -> Option<Call> {
    let find = || {
        live.guard
            .calls()
            .into_iter()
            .skip(from)
            .find(|c| c.is_completion() && c.body().pointer("/item/sku") == Some(&json!(sku)))
    };
    tick_until(a, 30, || find().is_some_and(|c| c.status.is_some()));
    find()
}

// ------------------------------------------------------------------ the run

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn loopback(address: &str) -> bool {
    reqwest::Url::parse(address)
        .ok()
        .and_then(|u| u.host_str().map(|h| h == LOOPBACK))
        .unwrap_or(false)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(server), Some(wake), Some(state), Some(run)) = (
        arg(&args, "--server"),
        arg(&args, "--wake"),
        arg(&args, "--state"),
        arg(&args, "--run"),
    ) else {
        eprintln!(
            "usage: manager_live --server <url> --wake <url> --state <state.json> --run <run.sh>"
        );
        std::process::exit(2);
    };
    // The run never starts against anything but this Mac (09D §14, card 9).
    if !loopback(&server) || !loopback(&wake) {
        eprintln!("Refusing to run: both addresses must be http://127.0.0.1:<port>.");
        std::process::exit(2);
    }
    let state: Json = std::fs::read_to_string(&state)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| {
            eprintln!("No launcher state file (is `run.sh up` running?).");
            std::process::exit(2);
        });
    let text = |p: &str| {
        state
            .pointer(p)
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned()
    };
    let live = Live {
        guard: Arc::new(Guard {
            inner: ReqwestManager::new().expect("transport"),
            app_calls: Mutex::new(vec![]),
            direct_calls: Mutex::new(vec![]),
            drop_next_set: AtomicBool::new(false),
            total: AtomicUsize::new(0),
        }),
        server: server.trim_end_matches('/').to_owned(),
        wake: wake.trim_end_matches('/').to_owned(),
        key: text("/key"),
        worker: text(&format!("/workers/{PHOTOGRAPHER}")),
        reason_id: text("/reason_id"),
        run: PathBuf::from(run),
        results: Mutex::new(vec![]),
    };
    if live.key.is_empty() || live.worker.is_empty() || live.reason_id.is_empty() {
        eprintln!("The launcher state file lacks the key, the photographer or the reason.");
        std::process::exit(2);
    }
    let started = std::time::Instant::now();
    scenarios(&live);
    let total = live.guard.total.load(Ordering::SeqCst);
    live.check(
        "MG9·C6(b) the host guard: every call went to 127.0.0.1",
        true,
        "",
    );
    println!(
        "  ({total} calls through the host guard, 0 elsewhere; {:.0} s)",
        started.elapsed().as_secs_f64()
    );
    let results = live.results.lock().unwrap();
    let failed = results.iter().filter(|(_, ok)| !ok).count();
    println!("PSM_ROWS {} {failed}", results.len() - failed);
}

fn scenarios(live: &Live) {
    // ---- C2(a): a new instance per launch.
    println!("- MG9·C2(a) a new instance per launch");
    let mut a = live.app();
    let first = puts(&live.guard.calls()).first().map(|c| (*c).clone());
    let owner_1 = live.activity()["ownerInstanceId"]
        .as_str()
        .map(str::to_owned);
    let from = live.guard.calls().len();
    a.kill_and_restart().expect("restart");
    a.tick(5_000).expect("tick");
    let calls = live.guard.calls();
    let second = puts(&calls[from..]).first().map(|c| (*c).clone());
    let owner_2 = live.activity()["ownerInstanceId"]
        .as_str()
        .map(str::to_owned);
    let launch_ok = |c: &Option<Call>| {
        c.as_ref().is_some_and(|c| {
            c.body()["sequence"] == 1 && c.body()["intent"] == "set" && c.status == Some(200)
        })
    };
    live.check(
        "MG9·C2(a) each launch's first `set` has sequence 1 and is accepted",
        launch_ok(&first) && launch_ok(&second),
        format!(
            "{:?} / {:?}",
            first.as_ref().map(put_words),
            second.as_ref().map(put_words)
        ),
    );
    let sent_1 = first.as_ref().map(|c| c.body()["instanceId"].clone());
    let sent_2 = second.as_ref().map(|c| c.body()["instanceId"].clone());
    live.check(
        "MG9·C2(a) two different instanceIds own the activity in Manager, one per launch",
        owner_1.is_some()
            && owner_2.is_some()
            && owner_1 != owner_2
            && sent_1.as_ref().and_then(|v| v.as_str()) == owner_1.as_deref()
            && sent_2.as_ref().and_then(|v| v.as_str()) == owner_2.as_deref(),
        "owners not two distinct launches",
    );

    // ---- C5(b): search and pick.
    println!("- MG9·C5(b) search and pick");
    let found = session_actions::search_supplier(&a.app.handles(), "PSMT").expect("search");
    let hits = match found {
        SupplierSearch::Hits { hits, .. } => hits,
        other => {
            live.check(
                "MG9·C5(b) search PSMT → 5 hits",
                false,
                format!("{other:?}"),
            );
            vec![]
        }
    };
    let skus: Vec<String> = hits.iter().filter_map(|h| h.sku.clone()).collect();
    if !hits.is_empty() {
        live.check(
            "MG9·C5(b) search PSMT → 5 hits",
            skus == ["PSMT-01", "PSMT-02", "PSMT-03", "PSMT-04", "PSMT-05"]
                || (skus.len() == 5 && skus.iter().all(|s| s.starts_with("PSMT-0"))),
            format!("{skus:?}"),
        );
    }
    let hit = hits
        .iter()
        .find(|h| h.sku.as_deref() == Some("PSMT-01"))
        .cloned();
    let Some(hit) = hit else {
        live.check("MG9·C5(b) PSMT-01 is among the hits", false, "missing");
        return;
    };
    let picked = session_actions::pick_supplier(
        &a.app.handles(),
        &SupplierPick {
            supplier_id: hit.supplier_id.clone(),
            folded: None,
            sku: "PSMT-01".into(),
            title: "PSMT-01 from Manager".into(),
            item_type: "Chair".into(),
            barcode: hit.barcode.clone(),
        },
    )
    .expect("pick");
    let link = a
        .store()
        .item_link(picked.id, "manager")
        .ok()
        .flatten()
        .map(|l| l.external_id);
    let status_id = live
        .api("GET", "photography/items/status?sku=PSMT-01")
        .pointer("/data/itemId")
        .and_then(Json::as_str)
        .map(str::to_owned);
    live.check(
        "MG9·C5(b) picking PSMT-01 links Manager's itemId and sets barcode PSMA-01",
        link.is_some()
            && link.as_deref() == Some(hit.supplier_id.as_str())
            && (status_id.is_none() || status_id == link)
            && picked.barcode.as_deref() == Some("PSMA-01")
            && picked.sku == "PSMT-01",
        format!(
            "link matches: {}, barcode {:?}",
            link.as_deref() == Some(hit.supplier_id.as_str()),
            picked.barcode
        ),
    );
    let s1 = a
        .store()
        .session_for_item(picked.id)
        .ok()
        .flatten()
        .unwrap_or_else(|| {
            session_actions::create_session(&a.app.handles(), picked.id)
                .map(|d| d.session.id)
                .expect("a session for PSMT-01")
        });

    // MGCb·C5: the local Manager keeps the previous instance's real running activity.
    open(&a, Some(s1));
    a.tick(1_000).expect("tracking before crash");
    let old_instance = live.activity()["ownerInstanceId"]
        .as_str()
        .map(str::to_owned);
    let from = live.guard.calls().len();
    a.kill_and_restart().expect("crash and restart");
    a.tick(5_000).expect("launch reconciliation");
    let calls = live.guard.calls();
    let launch = puts(&calls[from..]).first().map(|c| (*c).clone());
    let new_owner = live.activity()["ownerInstanceId"]
        .as_str()
        .map(str::to_owned);
    live.check(
        "MGCb·C5(a) after a crash the launch set takes back this Mac's own activity (takeOver true, applied, owner the new instance)",
        launch.as_ref().is_some_and(|c| c.body()["takeOver"] == true
            && c.status == Some(200)
            && c.body()["instanceId"].as_str() == new_owner.as_deref())
            && old_instance.is_some() && old_instance != new_owner,
        format!("{:?}; owner changed: {}", launch.as_ref().map(put_words), old_instance != new_owner),
    );
    open(&a, Some(s1));
    a.tick(1_000).expect("track again");
    let calls = live.guard.calls();
    let read = live.read(&["PSMT-01"]);
    live.check(
        "MGCb·C5(b) after the relaunch PSMT-01 is booked without Track here",
        !calls[from..]
            .iter()
            .any(|c| c.answer() == "INSTANCE_SUPERSEDED")
            && photography_steps(&read, "PSMT-01")
                .iter()
                .any(|s| s["state"] == "working"),
        format!(
            "{:?}; steps {:?}",
            puts(&calls[from..])
                .iter()
                .map(|c| put_words(c))
                .collect::<Vec<_>>(),
            photography_steps(&read, "PSMT-01")
                .iter()
                .map(step_words)
                .collect::<Vec<_>>()
        ),
    );

    // ---- C3(c): stopped in Manager.
    println!("- MG9·C3(c) stopped in Manager");
    open(&a, Some(s1));
    a.tick(1_000).expect("tick");
    let tracking = live.current() == "task PSMT-01";
    let paused = live.pause_in_manager("PSMT-01");
    let from = live.guard.calls().len();
    let ended = tick_until(&a, 70, || {
        puts(&live.guard.calls()[from..])
            .iter()
            .any(|c| c.body()["intent"] == "heartbeat")
    });
    let calls = live.guard.calls();
    let beat = puts(&calls[from..]).first().map(|c| (*c).clone());
    let changed = beat.as_ref().is_some_and(|c| {
        c.answer() == "ended"
            && c.reply.pointer("/data/activity/ended/reason") == Some(&json!("changed_in_manager"))
    });
    live.check(
        "MG9·C3(c) after a pause in Manager the next heartbeat is answered ended · changed_in_manager",
        tracking && paused && ended && changed,
        format!(
            "tracking {tracking}, paused {paused}, {:?}",
            beat.as_ref().map(put_words)
        ),
    );
    let latched = Some(a.app.work.state()) == Some(TrackerState::StoppedInManager);
    let from = live.guard.calls().len();
    keep_working(&a, 180);
    let quiet = puts(&live.guard.calls()[from..]).is_empty();
    live.check(
        "MG9·C3(c) no `set` from us for 3 heartbeats' worth of time with input",
        latched && quiet,
        format!(
            "state {:?}, sent {:?}",
            Some(a.app.work.state()),
            puts(&live.guard.calls()[from..])
                .iter()
                .map(|c| put_words(c))
                .collect::<Vec<_>>()
        ),
    );
    let from = live.guard.calls().len();
    a.app.work.continue_here().expect("continue");
    a.tick(1_000).expect("tick");
    let calls = live.guard.calls();
    let resumed = puts(&calls[from..]).first().map(|c| (*c).clone());
    live.check(
        "MG9·C3(c) after Continue a `set` (takeOver true) is applied",
        resumed.as_ref().is_some_and(|c| {
            c.body()["intent"] == "set"
                && c.body()["takeOver"] == true
                && c.status == Some(200)
                && matches!(c.answer().as_str(), "resumed" | "started" | "switched")
        }) && live.current() == "task PSMT-01",
        format!("{:?}", resumed.as_ref().map(put_words)),
    );
    open(&a, None);
    a.tick(1_000).expect("tick");

    // ---- C1: the scripted day.
    println!("- MG9·C1 the scripted day");
    let (s2, _) = session(&a, "PSMT-02", None);
    let mut seen = vec![];
    let real_pause = || std::thread::sleep(Duration::from_millis(1_500));
    open(&a, Some(s1));
    a.tick(1_000).expect("tick");
    seen.push(live.current());
    real_pause();
    open(&a, Some(s2));
    a.tick(1_000).expect("tick");
    seen.push(live.current());
    real_pause();
    open(&a, Some(s1));
    a.tick(1_000).expect("tick");
    seen.push(live.current());
    real_pause();
    let from = live.guard.calls().len();
    let published = publish(&a, s1);
    let completion = delivered(live, &a, "PSMT-01", from);
    seen.push(live.current());
    let from_beats = live.guard.calls().len();
    keep_working(&a, 125);
    let beats: Vec<Call> = puts(&live.guard.calls()[from_beats..])
        .into_iter()
        .filter(|c| c.body()["intent"] == "heartbeat")
        .cloned()
        .collect();
    seen.push(live.current());
    open(&a, None);
    a.tick(1_000).expect("tick");
    seen.push(live.current());
    let quit_sent = a.app.work.quit(2_000);
    seen.push(live.current());
    let expected = [
        "task PSMT-01",
        "task PSMT-02",
        "task PSMT-01",
        "non_task PSMT-01 with the reason",
        "non_task PSMT-01 with the reason",
        "nothing",
        "nothing",
    ];
    live.check(
        "MG9·C1(a) after each step Manager's current activity is: task 01, task 02, task 01, non_task 01 (reason), non_task 01, nothing, nothing",
        seen == expected,
        format!("{seen:?}"),
    );
    live.check(
        "MG9·C1(a) publish 01 succeeded and the outbox delivered its completion (completed)",
        published
            && completion
                .as_ref()
                .is_some_and(|c| c.status == Some(200) && c.answer() == "completed"),
        format!(
            "published {published}, completion {:?}",
            completion.as_ref().map(|c| c.answer())
        ),
    );
    live.check(
        "MG9·C1(a) keep working: 2 heartbeats, both accepted (unchanged); the quit sent nothing",
        beats.len() == 2
            && beats
                .iter()
                .all(|c| c.status == Some(200) && c.answer() == "unchanged")
            && !quit_sent,
        format!(
            "{:?}, quit sent {quit_sent}",
            beats.iter().map(put_words).collect::<Vec<_>>()
        ),
    );
    let read = live.read(&["PSMT-01", "PSMT-02"]);
    let one = photography_steps(&read, "PSMT-01");
    let two = photography_steps(&read, "PSMT-02");
    live.check(
        "MG9·C1(b) PSMT-01: Photography step done, working records for psm-test with time > 0, task ready",
        one.len() == 1
            && one[0]["state"] == "completed"
            && one[0]["working_records"].as_u64().unwrap_or(0) > 0
            && one[0]["seconds"].as_f64().unwrap_or(0.0) > 0.0
            && one[0]["credited"] == json!([PHOTOGRAPHER])
            && task_states(&read, "PSMT-01") == ["ready"],
        format!(
            "{:?}, task {:?}",
            one.iter().map(step_words).collect::<Vec<_>>(),
            task_states(&read, "PSMT-01")
        ),
    );
    live.check(
        "MG9·C1(b) PSMT-02: a Photography step added and started, paused at the switch",
        two.len() == 1
            && two[0]["state"] == "paused"
            && two[0]["working_records"].as_u64().unwrap_or(0) >= 1
            && two[0]["credited"] == json!([PHOTOGRAPHER]),
        format!(
            "{:?}, task {:?}",
            two.iter().map(step_words).collect::<Vec<_>>(),
            task_states(&read, "PSMT-02")
        ),
    );
    // The next launch.
    a.kill_and_restart().expect("restart");
    a.tick(5_000).expect("tick");

    // ---- C2(b): a retried `set` is harmless.
    println!("- MG9·C2(b) a retried set is harmless");
    let (s3, _) = session(&a, "PSMT-03", None);
    let from = live.guard.calls().len();
    live.guard.drop_next_set.store(true, Ordering::SeqCst);
    open(&a, Some(s3));
    tick_until(&a, 40, || {
        puts(&live.guard.calls()[from..])
            .iter()
            .any(|c| !c.dropped && c.status.is_some())
    });
    let calls = live.guard.calls();
    let sets: Vec<&Call> = puts(&calls[from..]);
    let dropped = sets.iter().find(|c| c.dropped);
    let retry = sets.iter().find(|c| !c.dropped);
    let same_bytes = matches!((dropped, retry), (Some(d), Some(r)) if d.body == r.body);
    let read = live.read(&["PSMT-03"]);
    let three = photography_steps(&read, "PSMT-03");
    live.check(
        "MG9·C2(b) the retry carries the same bytes and Manager answers unchanged or stale_ignored",
        same_bytes
            && retry.is_some_and(|r| {
                r.status == Some(200)
                    && matches!(r.answer().as_str(), "unchanged" | "stale_ignored")
            }),
        format!(
            "same bytes {same_bytes}, first {:?}, retry {:?}",
            dropped.map(|c| put_words(c)),
            retry.map(|c| put_words(c))
        ),
    );
    live.check(
        "MG9·C2(b) exactly one working record started for that change",
        three.len() == 1 && three[0]["working_records"] == 1 && three[0]["state"] == "working",
        format!("{:?}", three.iter().map(step_words).collect::<Vec<_>>()),
    );
    // Left: the step is paused (C4(b)'s start).
    open(&a, None);
    a.tick(1_000).expect("tick");

    // ---- C3(a): no task, unknown item.
    println!("- MG9·C3(a) no task, unknown item");
    for (sku, status, code) in [
        ("PSMT-04", 409, "NO_PHOTOGRAPHY_TASK"),
        ("PSMT-99", 404, "ITEM_NOT_FOUND"),
    ] {
        let (s, _) = session(&a, sku, None);
        let from = live.guard.calls().len();
        open(&a, Some(s));
        tick_until(&a, 5, || {
            puts(&live.guard.calls()[from..])
                .iter()
                .any(|c| c.body().pointer("/activity/kind") == Some(&json!("non_task")))
        });
        let calls = live.guard.calls();
        let sent = puts(&calls[from..]);
        let refused = sent.first().is_some_and(|c| {
            c.body().pointer("/activity/kind") == Some(&json!("photography_task"))
                && c.status == Some(status)
                && c.answer() == code
        });
        let fallback = sent.get(1).is_some_and(|c| {
            c.body()["intent"] == "set"
                && c.body().pointer("/activity/kind") == Some(&json!("non_task"))
                && c.body().pointer("/activity/item/sku") == Some(&json!(sku))
                && c.status == Some(200)
        });
        let current = live.activity();
        let non_task = current.pointer("/current/kind") == Some(&json!("non_task"))
            && current
                .pointer("/current/pauseReasonId")
                .and_then(Json::as_str)
                == Some(live.reason_id.as_str());
        live.check(
            &format!(
                "MG9·C3(a) {sku}: task work → {status} {code}; our next set is non_task, Manager's current non-task with the reason"
            ),
            refused && fallback && non_task,
            format!(
                "{:?}, current {}",
                sent.iter().map(|c| put_words(c)).collect::<Vec<_>>(),
                live.current()
            ),
        );
    }

    // ---- C3(d): another Mac.
    println!("- MG9·C3(d) another Mac");
    let b = live.app();
    let (s2b, _) = session(&b, "PSMT-02", None);
    open(&b, Some(s2b));
    b.tick(1_000).expect("tick");
    let b_owns = live.current() == "task PSMT-02";
    let from = live.guard.calls().len();
    tick_until(&a, 65, || {
        puts(&live.guard.calls()[from..])
            .iter()
            .any(|c| c.body()["intent"] == "heartbeat")
    });
    let calls = live.guard.calls();
    let a_beat = puts(&calls[from..])
        .into_iter()
        .find(|c| c.body()["intent"] == "heartbeat")
        .cloned();
    let superseded = a_beat
        .as_ref()
        .is_some_and(|c| c.status == Some(409) && c.answer() == "INSTANCE_SUPERSEDED");
    let state = Some(a.app.work.state());
    live.check(
        "MG9·C3(d) the first instance's next heartbeat gets 409 INSTANCE_SUPERSEDED; its state Superseded",
        b_owns && superseded && state == Some(TrackerState::Superseded),
        format!(
            "second owns {b_owns}, {:?}, state {state:?}",
            a_beat.as_ref().map(put_words)
        ),
    );
    let from = live.guard.calls().len();
    a.app.work.continue_here().expect("track here");
    a.tick(1_000).expect("tick");
    let calls = live.guard.calls();
    let took = puts(&calls[from..]).first().map(|c| (*c).clone());
    let owner = live.activity()["ownerInstanceId"].clone();
    live.check(
        "MG9·C3(d) Track here takes it back (set takeOver true, applied; this instance owns it)",
        took.as_ref().is_some_and(|c| {
            c.body()["takeOver"] == true && c.status == Some(200) && c.body()["instanceId"] == owner
        }),
        format!("{:?}", took.as_ref().map(put_words)),
    );
    open(&a, None);
    a.tick(1_000).expect("tick");

    // ---- C3(b): can't tell which item (a third instance).
    println!("- MG9·C3(b) can't tell which item");
    {
        let c = live.app();
        let (s, _) = session(&c, "PSMT-01", Some("PSMA-02"));
        let from = live.guard.calls().len();
        open(&c, Some(s));
        tick_until(&c, 5, || {
            puts(&live.guard.calls()[from..])
                .iter()
                .any(|c| c.body().pointer("/activity/kind") == Some(&json!("non_task")))
        });
        let calls = live.guard.calls();
        let sent = puts(&calls[from..]);
        let conflict = sent
            .first()
            .is_some_and(|c| c.status == Some(409) && c.answer() == "ITEM_REF_CONFLICT");
        let fallback = sent.get(1).is_some_and(|c| {
            let body = c.body();
            body.pointer("/activity/kind") == Some(&json!("non_task"))
                && body.pointer("/activity/item").is_none()
                && body.pointer("/activity/description") == Some(&json!("photographing PSMA-02"))
                && c.status == Some(200)
        });
        live.check(
            "MG9·C3(b) PSMT-01 with PSMA-02 → 409 ITEM_REF_CONFLICT; our non_task without item, `photographing PSMA-02`, accepted",
            conflict && fallback,
            format!("{:?}", sent.iter().map(|c| put_words(c)).collect::<Vec<_>>()),
        );
        open(&c, None);
        c.tick(1_000).expect("tick");
    }

    // ---- C5(a) first part: PSMT-05's correction before its publish.
    println!("- MG9·C5(a) correction");
    let (s5, item5) = session(&a, "PSMT-05", None);
    // Assumption (handoff): the stored reference as an `open` status read gives it (MC-MG13 §2);
    // the app itself stores one only from accepted task work, a completion or a correction.
    let status = live.api("GET", "photography/items/status?sku=PSMT-05");
    if let Some(work_ref) = status
        .pointer("/data/photography/photographyRef")
        .and_then(Json::as_str)
    {
        a.store()
            .set_work_ref(item5, work_ref, a.clock.now_ms())
            .expect("stored reference");
    }
    let from = live.guard.calls().len();
    let corrected = a.app.work.correct(s5).ok();
    let mark = live.guard.calls()[from..]
        .iter()
        .find(|c| c.is_mark())
        .cloned();
    live.check(
        "MG9·C5(a) PSMT-05 before its publish → NO_RECORDED_TIME (no_time)",
        corrected == Some(CorrectionState::NoTime)
            && mark
                .as_ref()
                .is_some_and(|c| c.answer() == "NO_RECORDED_TIME"),
        format!(
            "{corrected:?}, answer {:?}",
            mark.as_ref().map(|c| c.answer())
        ),
    );
    a.app.work.correction_stop(s5).ok();

    // ---- C4(a): the mark on a never-worked step.
    println!("- MG9·C4 the completion mark");
    let from = live.guard.calls().len();
    let published = publish(&a, s5);
    let completion = delivered(live, &a, "PSMT-05", from);
    let read = live.read(&["PSMT-05"]);
    let five = photography_steps(&read, "PSMT-05");
    live.check(
        "MG9·C4(a) PSMT-05 published from an instance that never tracked it: markTimeInaccurate true; step done and marked",
        published
            && completion.as_ref().is_some_and(|c| {
                c.body()["markTimeInaccurate"] == true && c.answer() == "completed"
            })
            && five.len() == 1
            && five[0]["state"] == "completed"
            && five[0]["marked"] == true,
        format!(
            "published {published}, sent mark {:?} → {:?}; {:?}",
            completion.as_ref().map(|c| c.body()["markTimeInaccurate"].clone()),
            completion.as_ref().map(|c| c.answer()),
            five.iter().map(step_words).collect::<Vec<_>>()
        ),
    );

    // ---- C4(b): a worked (paused) step is not marked.
    let (s3b, _) = session(&b, "PSMT-03", None);
    let from = live.guard.calls().len();
    let published = publish(&b, s3b);
    let completion = delivered(live, &b, "PSMT-03", from);
    let read = live.read(&["PSMT-03"]);
    let three = photography_steps(&read, "PSMT-03");
    live.check(
        "MG9·C4(b) PSMT-03 (paused) published from the second instance: markTimeInaccurate false; step done, not marked",
        published
            && completion.as_ref().is_some_and(|c| {
                c.body()["markTimeInaccurate"] == false && c.answer() == "completed"
            })
            && three.len() == 1
            && three[0]["state"] == "completed"
            && three[0]["marked"] == false,
        format!(
            "published {published}, sent mark {:?} → {:?}; {:?}",
            completion.as_ref().map(|c| c.body()["markTimeInaccurate"].clone()),
            completion.as_ref().map(|c| c.answer()),
            three.iter().map(step_words).collect::<Vec<_>>()
        ),
    );

    // ---- C4(c): a republish marks nothing earlier.
    let (s1b, _) = session(&b, "PSMT-01", None);
    let from = live.guard.calls().len();
    let published = publish(&b, s1b);
    let completion = delivered(live, &b, "PSMT-01", from);
    let read = live.read(&["PSMT-01"]);
    let one = photography_steps(&read, "PSMT-01");
    live.check(
        "MG9·C4(c) republish PSMT-01 from the second instance → already_completed; still not marked",
        published
            && completion.as_ref().is_some_and(|c| {
                c.body()["markTimeInaccurate"] == false && c.answer() == "already_completed"
            })
            && one.len() == 1
            && one[0]["marked"] == false,
        format!(
            "published {published}, sent mark {:?} → {:?}; {:?}",
            completion.as_ref().map(|c| c.body()["markTimeInaccurate"].clone()),
            completion.as_ref().map(|c| c.answer()),
            one.iter().map(step_words).collect::<Vec<_>>()
        ),
    );

    // ---- C5(a) second part: PSMT-01 corrected twice.
    let mut answers = vec![];
    for _ in 0..2 {
        let from = live.guard.calls().len();
        let state = a.app.work.correct(s1).ok();
        let answer = live.guard.calls()[from..]
            .iter()
            .find(|c| c.is_mark())
            .map(|c| c.answer());
        answers.push((state, answer));
        a.app.work.correction_stop(s1).ok();
    }
    live.check(
        "MG9·C5(a) PSMT-01 corrected twice → marked, then already_marked",
        answers
            == [
                (Some(CorrectionState::Done), Some("marked".to_owned())),
                (
                    Some(CorrectionState::Done),
                    Some("already_marked".to_owned()),
                ),
            ],
        format!("{answers:?}"),
    );

    // MGCc: the exact SKU probe uses Manager's sku= lookup, including case folding.
    let first = a.app.work.holds_sku("PSMT-01");
    let folded = a.app.work.holds_sku("psmt-01");
    let prefix = a.app.work.holds_sku("PSMT-0");
    live.check(
        "MGCc·C11(a) Manager's sku lookup holds PSMT-01 in any case and not the prefix PSMT-0",
        first == Some(true) && folded == Some(true) && prefix == Some(false),
        format!("{first:?}, {folded:?}, {prefix:?}"),
    );

    // Both apps quit.
    a.app.work.quit(2_000);
    b.app.work.quit(2_000);
}
