//! CR18 — installing a new version just works (book 11 "Updating to a new version", D29).
//! U1: quitting always finishes (QT1–QT5).

use psm_infra::paths::AppPaths;
use psm_integrations::{
    camera::sidecar::SidecarTimings,
    quit::{self, QuitBounds, QuitStep},
};
use psm_testkit::{TestApp, phone::TestPhone};
use serde_json::json;
use std::{
    io::Write,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

fn alive(pid: u32) -> bool {
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

fn wait_until(limit: Duration, pred: impl Fn() -> bool) -> bool {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if pred() {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    pred()
}

/// A recording `end_process`: counts its calls (it never ends the test process).
fn recorder() -> (Arc<AtomicUsize>, impl FnOnce() + Send + 'static) {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    (calls, move || {
        seen.fetch_add(1, Ordering::SeqCst);
    })
}

fn flag_step(name: &'static str, wait: Duration, flag: Arc<AtomicBool>) -> QuitStep {
    QuitStep {
        name,
        run: Box::new(move || {
            thread::sleep(wait);
            flag.store(true, Ordering::SeqCst);
        }),
    }
}

// ---- a test body in a child process whose end (status, signal) the parent reads ----

/// Set (to the test's full name) in the child that runs one test body; the value of
/// [`CHILD_DIR`] is the parent's temporary folder.
const CHILD: &str = "PSM_CR18_CHILD_TEST";
const CHILD_DIR: &str = "PSM_CR18_CHILD_DIR";

fn test_name(name: &str) -> String {
    let module = module_path!().split_once("::").map_or("", |(_, rest)| rest);
    format!("{module}::{name}")
}

/// In the child: `Some(the parent's folder)`. In the parent: `None`.
fn child_dir(name: &str) -> Option<PathBuf> {
    std::env::var(CHILD)
        .ok()
        .filter(|value| *value == test_name(name))
        .map(|_| PathBuf::from(std::env::var(CHILD_DIR).expect("child folder")))
}

/// Starts this test binary running only `name`, as a child whose own end the parent observes.
fn start_child(name: &str, dir: &Path) -> Child {
    let test = test_name(name);
    Command::new(std::env::current_exe().expect("test binary path"))
        .args([test.as_str(), "--exact", "--test-threads=1", "--nocapture"])
        .env(CHILD, &test)
        .env(CHILD_DIR, dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the child test process")
}

/// Waits for the child at most `limit`; `None` (and the child killed) when it did not end.
fn wait_child(child: &mut Child, limit: Duration) -> Option<std::process::ExitStatus> {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if let Some(status) = child.try_wait().expect("child status") {
            return Some(status);
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

fn log_text(root: &Path) -> String {
    std::fs::read_dir(root.join("logs"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().starts_with("psm."))
                .map(|entry| std::fs::read_to_string(entry.path()).unwrap_or_default())
                .collect::<String>()
        })
        .unwrap_or_default()
}

#[derive(Clone)]
struct LogWriter(Arc<Mutex<Vec<u8>>>);
impl Write for LogWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// ---- U1 ----

#[test]
fn cr18_c1a_quit_with_fast_steps_is_clean() {
    let a = Arc::new(AtomicBool::new(false));
    let b = Arc::new(AtomicBool::new(false));
    let (calls, end) = recorder();
    let report = quit::run(
        vec![
            flag_step("a", Duration::from_millis(50), a.clone()),
            flag_step("b", Duration::from_millis(50), b.clone()),
        ],
        QuitBounds {
            clean: Duration::from_secs(1),
            hard: Duration::from_secs(30),
        },
        end,
    );
    assert!(report.clean);
    assert!(report.left.is_empty());
    assert!(report.elapsed_ms < 1000, "{report:?}");
    assert!(a.load(Ordering::SeqCst) && b.load(Ordering::SeqCst));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn cr18_c1b_a_stuck_step_is_left_at_the_clean_bound() {
    let stuck_done = Arc::new(AtomicBool::new(false));
    let fast = Arc::new(AtomicBool::new(false));
    let (_calls, end) = recorder();
    let started = Instant::now();
    let report = quit::run(
        vec![
            QuitStep {
                name: "stuck",
                run: Box::new({
                    let stuck_done = stuck_done.clone();
                    move || {
                        // Like a retry wait: a loop of sleeps for 30 s.
                        for _ in 0..300 {
                            thread::sleep(Duration::from_millis(100));
                        }
                        stuck_done.store(true, Ordering::SeqCst);
                    }
                }),
            },
            flag_step("fast", Duration::from_millis(50), fast.clone()),
        ],
        QuitBounds {
            clean: Duration::from_millis(500),
            hard: Duration::from_secs(30),
        },
        end,
    );
    let took = started.elapsed();
    assert!(
        took >= Duration::from_millis(500) && took < Duration::from_millis(800),
        "{took:?}"
    );
    assert!(!report.clean);
    assert_eq!(report.left, vec!["stuck"]);
    assert!(fast.load(Ordering::SeqCst));
    assert!(!stuck_done.load(Ordering::SeqCst));
}

#[test]
fn cr18_c2a_the_process_ends_at_the_hard_bound_with_the_line_flushed() {
    const NAME: &str = "cr18_c2a_the_process_ends_at_the_hard_bound_with_the_line_flushed";
    if let Some(root) = child_dir(NAME) {
        let paths = AppPaths::for_dir(&root);
        paths.create().unwrap();
        let _guard = psm_infra::logging::init(&paths).expect("log file");
        quit::run(
            vec![QuitStep {
                name: "never",
                run: Box::new(|| {
                    loop {
                        thread::park();
                    }
                }),
            }],
            QuitBounds {
                clean: Duration::from_millis(200),
                hard: Duration::from_secs(1),
            },
            || quit::end_process(),
        );
        loop {
            thread::park();
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let mut child = start_child(NAME, tmp.path());
    let status = wait_child(&mut child, Duration::from_secs(1) + Duration::from_secs(3));
    let status =
        status.unwrap_or_else(|| panic!("the child did not end ({:?})", started.elapsed()));
    assert_eq!(status.code(), Some(0), "{status:?}");
    let log = log_text(tmp.path());
    assert!(log.contains("app.quit forced after_ms="), "{log}");
}

#[test]
fn cr18_c3a_the_app_steps_end_the_helper_and_the_phone_server() {
    let a = TestApp::with_camera_behaviour(json!({"ignore_quit": true})).unwrap();
    a.camera_runtime().set_sidecar_timings(SidecarTimings {
        quit_grace: Duration::from_millis(500),
    });
    assert!(wait_until(Duration::from_secs(5), || {
        a.tick(0).unwrap();
        !a.fake_sidecar_recording().pids.is_empty()
    }));
    let helper = a.fake_sidecar_recording().pids[0];
    let TestPhone { server, dir: _web } = TestPhone::start(&a);
    let addr = server.local_addr().expect("listening");
    let handles = a.app.handles();
    let (calls, end) = recorder();
    let report = quit::run(
        quit::app_steps(move || Some(handles), Some(Arc::new(server))),
        QuitBounds {
            clean: Duration::from_secs(2),
            hard: Duration::from_secs(30),
        },
        end,
    );
    assert!(report.clean, "{report:?}");
    assert!(report.left.is_empty());
    assert!(!alive(helper));
    assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn cr18_c3b_a_helper_still_running_at_the_bound_is_left_and_logged() {
    psm_testkit::isolation::in_own_process(
        module_path!(),
        "cr18_c3b_a_helper_still_running_at_the_bound_is_left_and_logged",
        || {
            let log = Arc::new(Mutex::new(Vec::new()));
            let target = log.clone();
            tracing_subscriber::fmt()
                .with_writer(move || LogWriter(target.clone()))
                .with_max_level(tracing::Level::INFO)
                .try_init()
                .unwrap();
            let a = TestApp::with_camera_behaviour(json!({"ignore_quit": true})).unwrap();
            a.camera_runtime().set_sidecar_timings(SidecarTimings {
                quit_grace: Duration::from_secs(10),
            });
            assert!(wait_until(Duration::from_secs(5), || {
                a.tick(0).unwrap();
                !a.fake_sidecar_recording().pids.is_empty()
            }));
            let helper = a.fake_sidecar_recording().pids[0];
            let TestPhone { server, dir: _web } = TestPhone::start(&a);
            let handles = a.app.handles();
            let (_calls, end) = recorder();
            let started = Instant::now();
            let report = quit::run(
                quit::app_steps(move || Some(handles), Some(Arc::new(server))),
                QuitBounds {
                    clean: Duration::from_secs(1),
                    hard: Duration::from_secs(30),
                },
                end,
            );
            assert!(started.elapsed() < Duration::from_millis(1500));
            assert!(!report.clean);
            assert_eq!(report.left, vec!["camera"]);
            let lines = String::from_utf8(log.lock().unwrap().clone()).unwrap();
            assert!(
                lines.contains(&format!(
                    "app.quit clean=false ms={} left=camera",
                    report.elapsed_ms
                )),
                "{lines}"
            );
            // The helper this test started ends with it (the quit's camera step is still waiting).
            unsafe { libc::kill(helper as i32, libc::SIGKILL) };
        },
    );
}

#[test]
fn cr18_c4a_a_terminate_signal_quits_through_the_given_path() {
    const NAME: &str = "cr18_c4a_a_terminate_signal_quits_through_the_given_path";
    if let Some(root) = child_dir(NAME) {
        let marker = root.join("quit.marker");
        quit::on_terminate(move || {
            std::fs::write(&marker, b"quit").unwrap();
            std::process::exit(0);
        });
        unsafe { libc::raise(libc::SIGTERM) };
        thread::sleep(Duration::from_secs(5));
        panic!("the terminate signal did not quit");
    }
    let tmp = tempfile::tempdir().unwrap();
    let mut child = start_child(NAME, tmp.path());
    let status = wait_child(&mut child, Duration::from_secs(10)).expect("the child ended");
    assert_eq!(status.code(), Some(0), "{status:?}");
    assert!(tmp.path().join("quit.marker").exists());
}

// ---- U2: leftovers ended at start (LO1–LO3) ----

/// A process the test starts, by `program` with its first argument `arg0` (the path `ps` shows), its
/// stdin held open; a thread reaps it, so an ended one does not stay a zombie (production's leftovers
/// are never the app's children).
struct Started {
    pid: u32,
    _stdin: std::process::ChildStdin,
}
fn start_reaped(program: &Path, arg0: &Path, args: &[&str]) -> Started {
    use std::os::unix::process::CommandExt;
    let mut child = Command::new(program)
        .arg0(arg0)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start a test process");
    let stdin = child.stdin.take().expect("stdin");
    let pid = child.id();
    thread::spawn(move || {
        let _ = child.wait();
    });
    Started { pid, _stdin: stdin }
}
/// The fake helper started by the path `at` (a link to the shared fake), once it has started.
fn start_fake_at(fake: &Path, at: &Path) -> Started {
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    if !at.exists() {
        std::os::unix::fs::symlink(fake, at).unwrap();
    }
    let started = start_reaped(at, at, &[]);
    let pids = at.parent().unwrap().join("rec/pids");
    assert!(
        wait_until(Duration::from_secs(10), || {
            std::fs::read_to_string(&pids)
                .unwrap_or_default()
                .lines()
                .any(|line| line.trim() == started.pid.to_string())
        }),
        "the fake at {} did not start",
        at.display()
    );
    started
}
fn end_test_process(pid: u32) {
    unsafe { libc::kill(pid as i32, libc::SIGKILL) };
}
fn capture_log() -> Arc<Mutex<Vec<u8>>> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let target = log.clone();
    tracing_subscriber::fmt()
        .with_writer(move || LogWriter(target.clone()))
        .with_max_level(tracing::Level::INFO)
        .try_init()
        .unwrap();
    log
}
fn log_lines(log: &Arc<Mutex<Vec<u8>>>) -> Vec<String> {
    String::from_utf8_lossy(&log.lock().unwrap())
        .lines()
        .filter(|line| line.contains("camera.leftover"))
        .map(str::to_owned)
        .collect()
}
/// A camera app with no helper running: its first runtime's helper (started when the App opens) is
/// shut down, so the next run's start is the step under test.
fn app_with_no_helper(behaviour: serde_json::Value) -> (TestApp, u32) {
    let a = TestApp::with_camera_behaviour(behaviour).unwrap();
    assert!(wait_until(Duration::from_secs(10), || {
        !a.fake_sidecar_recording().pids.is_empty()
    }));
    let first = a.fake_sidecar_recording().pids[0];
    a.camera_runtime().shutdown();
    assert!(wait_until(Duration::from_secs(3), || !alive(first)));
    (a, first)
}
/// The step that starts the app's helper: the next run of the app on the same data folder (a new
/// camera runtime, whose first spawn happens as the App opens). Returns the new helper's pid.
fn start_apps_helper(a: &mut TestApp, not: &[u32]) -> u32 {
    a.kill_and_restart().unwrap();
    let other = || {
        a.fake_sidecar_recording()
            .pids
            .into_iter()
            .find(|pid| !not.contains(pid))
    };
    assert!(wait_until(Duration::from_secs(10), || other().is_some()));
    other().expect("the app's helper")
}
fn helper_link(a: &TestApp) -> (PathBuf, PathBuf) {
    let link = a.app.paths.root.join("camera/sony/test/camera-sidecar");
    let fake = std::fs::read_link(&link).expect("the per-test link");
    (link, fake)
}

#[test]
fn cr18_c6a_helpers_of_an_earlier_run_are_ended_before_the_first_start() {
    psm_testkit::isolation::in_own_process(
        module_path!(),
        "cr18_c6a_helpers_of_an_earlier_run_are_ended_before_the_first_start",
        || {
            let log = capture_log();
            let (mut a, first) = app_with_no_helper(json!({}));
            let (link, fake) = helper_link(&a);
            let current = start_fake_at(&fake, &link);
            let old = start_fake_at(
                &fake,
                &a.app.paths.root.join("camera/sony/.old-1/camera-sidecar"),
            );
            let helper = start_apps_helper(&mut a, &[first, current.pid, old.pid]);
            assert!(wait_until(Duration::from_secs(1), || !alive(current.pid)
                && !alive(old.pid)));
            assert!(alive(helper));
            let mut lines = log_lines(&log);
            lines.sort();
            let mut expected = vec![
                format!("camera.leftover ended pid={} signal=term", current.pid),
                format!("camera.leftover ended pid={} signal=term", old.pid),
            ];
            expected.sort();
            assert_eq!(lines.len(), 2, "{lines:?}");
            for (line, want) in lines.iter().zip(&expected) {
                assert!(line.ends_with(want.as_str()), "{line} / {want}");
            }
        },
    );
}

#[test]
fn cr18_c6b_a_leftover_that_ignores_the_ask_is_killed() {
    psm_testkit::isolation::in_own_process(
        module_path!(),
        "cr18_c6b_a_leftover_that_ignores_the_ask_is_killed",
        || {
            let log = capture_log();
            let (mut a, first) = app_with_no_helper(json!({"ignore_term": true}));
            let (link, fake) = helper_link(&a);
            let leftover = start_fake_at(&fake, &link);
            let started = Instant::now();
            start_apps_helper(&mut a, &[first, leftover.pid]);
            assert!(wait_until(Duration::from_secs(3), || !alive(leftover.pid)));
            assert!(started.elapsed() < Duration::from_secs(3) + Duration::from_millis(100));
            let lines = log_lines(&log);
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(
                lines[0].ends_with(&format!(
                    "camera.leftover ended pid={} signal=kill",
                    leftover.pid
                )),
                "{lines:?}"
            );
        },
    );
}

#[test]
fn cr18_c6c_no_other_process_is_ever_ended() {
    psm_testkit::isolation::in_own_process(
        module_path!(),
        "cr18_c6c_no_other_process_is_ever_ended",
        || {
            let log = capture_log();
            let (mut a, first) = app_with_no_helper(json!({}));
            let (_link, fake) = helper_link(&a);
            let root = a.app.paths.root.clone();
            let sibling = PathBuf::from(format!("{}-other", root.display()));
            let other = start_fake_at(&fake, &sibling.join("camera/sony/test/camera-sidecar"));
            let tool = start_reaped(
                Path::new("/bin/sleep"),
                &root.join("camera/sony/test/camera-sidecar-tool"),
                &["30"],
            );
            let helper = start_apps_helper(&mut a, &[first, other.pid, tool.pid]);
            assert!(alive(helper));
            thread::sleep(Duration::from_millis(200));
            assert!(alive(other.pid) && alive(tool.pid));
            let lines = log_lines(&log);
            assert!(
                !lines
                    .iter()
                    .any(|line| line.contains(&format!("pid={}", other.pid))
                        || line.contains(&format!("pid={}", tool.pid))),
                "{lines:?}"
            );
            end_test_process(other.pid);
            end_test_process(tool.pid);
            let _ = std::fs::remove_dir_all(&sibling);
        },
    );
}
