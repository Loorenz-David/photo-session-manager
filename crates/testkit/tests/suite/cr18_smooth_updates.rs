//! CR18 — installing a new version just works (book 11 "Updating to a new version", D29).
//! U1: quitting always finishes (QT1–QT5). U2: the helper ends with the app; leftovers ended at start
//! (LO1–LO3). U3: the installer and the release command (IN1–IN8, RS1–RS4).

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

// ---- U3: the installer (IN1–IN8) and the release command (RS1–RS4) ----

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn unique() -> String {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).unwrap();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn write_exec(path: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}
/// A fake `Session Manager.app` in `folder`: its Info.plist (bundle id, version) and its executable.
fn fake_app(folder: &Path, id: &str, version: &str) -> PathBuf {
    let app = folder.join("Session Manager.app");
    std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    std::fs::write(
        app.join("Contents/Info.plist"),
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>CFBundleIdentifier</key><string>{id}</string><key>CFBundleShortVersionString</key><string>{version}</string></dict></plist>\n"
        ),
    )
    .unwrap();
    write_exec(
        &app.join("Contents/MacOS/psm-desktop"),
        &format!("#!/bin/sh\necho {version}\n"),
    );
    app
}
fn version_of(app: &Path) -> String {
    let text = std::fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
    let start = text
        .find("<key>CFBundleShortVersionString</key><string>")
        .unwrap()
        + "<key>CFBundleShortVersionString</key><string>".len();
    text[start..start + text[start..].find('<').unwrap()].to_owned()
}
fn quarantined(path: &Path) -> bool {
    Command::new("/usr/bin/xattr")
        .args(["-p", "com.apple.quarantine"])
        .arg(path)
        .output()
        .unwrap()
        .status
        .success()
}
/// Every file under `dir` (relative path → bytes), hidden ones included.
fn snapshot(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(base).unwrap().to_path_buf();
            if path.is_dir() {
                out.insert(rel.join(""), Vec::new());
                walk(base, &path, out);
            } else {
                out.insert(rel, std::fs::read(&path).unwrap_or_default());
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// C7's fixture: a temporary root with `Applications/`, a data folder, a unique bundle id, an opener that
/// records its argument, a quit wait of 1 s, the old app installed, and the new app beside a copy of the
/// installer, both bundle and executable carrying the download mark.
struct Install {
    root: tempfile::TempDir,
    id: String,
}
impl Install {
    fn new(new_id: Option<&str>) -> Self {
        let root = tempfile::tempdir().unwrap();
        let id = format!("com.example.psm-test-{}", unique());
        let fx = Self { root, id };
        std::fs::create_dir_all(fx.apps()).unwrap();
        std::fs::create_dir_all(fx.data()).unwrap();
        fake_app(&fx.apps(), &fx.id, "old");
        let zip = fx.root.path().join("unpacked");
        std::fs::create_dir_all(&zip).unwrap();
        let new = fake_app(&zip, new_id.unwrap_or(&fx.id), "new");
        for path in [new.clone(), new.join("Contents/MacOS/psm-desktop")] {
            assert!(
                Command::new("/usr/bin/xattr")
                    .args(["-w", "com.apple.quarantine", "0081;00000000;Test;"])
                    .arg(&path)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        std::fs::copy(
            repo_root().join("tools/release/install_session_manager.command"),
            zip.join("Install Session Manager.command"),
        )
        .unwrap();
        write_exec(
            &fx.root.path().join("opener.sh"),
            &format!(
                "#!/bin/sh\necho \"$1\" >> '{}'\n",
                fx.root.path().join("opened.txt").display()
            ),
        );
        fx
    }
    fn apps(&self) -> PathBuf {
        self.root.path().join("Applications")
    }
    fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }
    fn installed(&self) -> PathBuf {
        self.apps().join("Session Manager.app")
    }
    fn new_app(&self) -> PathBuf {
        self.root.path().join("unpacked/Session Manager.app")
    }
    fn asked(&self) -> PathBuf {
        self.root.path().join("asked.txt")
    }
    /// The installer run with `zsh <copy>`: (exit code, output, how long it took).
    fn run(&self) -> (Option<i32>, String, Duration) {
        let started = Instant::now();
        let output = Command::new("/bin/zsh")
            .arg(
                self.root
                    .path()
                    .join("unpacked/Install Session Manager.command"),
            )
            .env("PSM_INSTALL_APPS_DIR", self.apps())
            .env("PSM_INSTALL_DATA_DIR", self.data())
            .env("PSM_INSTALL_BUNDLE_ID", &self.id)
            .env("PSM_INSTALL_OPEN_CMD", self.root.path().join("opener.sh"))
            .env("PSM_INSTALL_QUIT_WAIT_S", "1")
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        (output.status.code(), text, started.elapsed())
    }
    /// A running app: `/bin/zsh` started as `<Applications>/Session Manager.app/Contents/MacOS/psm-desktop`;
    /// `on_term` is its TERM trap.
    fn running_app(&self, on_term: &str) -> Started {
        let started = start_reaped(
            Path::new("/bin/zsh"),
            &self.installed().join("Contents/MacOS/psm-desktop"),
            &[
                "-c",
                &format!("trap {on_term} TERM; while true; do sleep 0.05; done"),
            ],
        );
        thread::sleep(Duration::from_millis(200));
        started
    }
    /// The installed app is the new one, nothing else is left in Applications, the download mark is gone and
    /// the opener got the installed path once.
    fn assert_installed_new(&self, out: &str) {
        assert_eq!(version_of(&self.installed()), "new", "{out}");
        let names: Vec<String> = std::fs::read_dir(self.apps())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["Session Manager.app".to_owned()], "{out}");
        assert!(!quarantined(&self.installed()));
        assert!(!quarantined(
            &self.installed().join("Contents/MacOS/psm-desktop")
        ));
        let opened = std::fs::read_to_string(self.root.path().join("opened.txt")).unwrap();
        assert_eq!(opened, format!("{}\n", self.installed().display()));
        assert!(out.contains("The new version is in Applications."), "{out}");
        assert!(out.contains("Opening Session Manager."), "{out}");
    }
}

#[test]
fn cr18_c7a_the_installer_puts_the_new_app_in_place_and_opens_it() {
    let fx = Install::new(None);
    let (code, out, _) = fx.run();
    assert_eq!(code, Some(0), "{out}");
    fx.assert_installed_new(&out);
    assert!(!out.contains("asking it to quit"), "{out}");
}

#[test]
fn cr18_c7b_a_running_app_is_asked_to_quit_first() {
    let fx = Install::new(None);
    let app = fx.running_app(&format!(
        "'echo asked > \"{}\"; exit 0'",
        fx.asked().display()
    ));
    let (code, out, _) = fx.run();
    assert_eq!(code, Some(0), "{out}");
    assert!(fx.asked().exists(), "{out}");
    assert!(wait_until(Duration::from_secs(2), || !alive(app.pid)));
    fx.assert_installed_new(&out);
    assert!(
        out.contains("Session Manager is open; asking it to quit…"),
        "{out}"
    );
    assert!(out.contains("Session Manager quit."), "{out}");
}

#[test]
fn cr18_c7c_an_app_that_does_not_quit_is_ended() {
    let fx = Install::new(None);
    let app = fx.running_app("''");
    let (code, out, took) = fx.run();
    assert_eq!(code, Some(0), "{out}");
    assert!(
        took < Duration::from_secs(1) + Duration::from_secs(5),
        "{took:?}"
    );
    assert!(wait_until(Duration::from_secs(2), || !alive(app.pid)));
    fx.assert_installed_new(&out);
    assert!(
        out.contains("Session Manager did not quit in time (1 s), so it was ended."),
        "{out}"
    );
}

#[test]
fn cr18_c7d_the_old_app_stays_until_the_new_one_is_complete() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Install::new(None);
    let locked = fx.new_app().join("Contents/Resources/locked.bin");
    std::fs::create_dir_all(locked.parent().unwrap()).unwrap();
    std::fs::write(&locked, b"secret resource").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let before = snapshot(&fx.apps());
    let app = fx.running_app(&format!(
        "'echo asked > \"{}\"; exit 0'",
        fx.asked().display()
    ));
    let (code, out, _) = fx.run();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_ne!(code, Some(0), "{out}");
    assert_eq!(snapshot(&fx.apps()), before, "{out}");
    assert_eq!(version_of(&fx.installed()), "old");
    assert!(!fx.asked().exists(), "{out}");
    assert!(alive(app.pid));
    assert!(out.trim_end().ends_with("Nothing was changed."), "{out}");
    end_test_process(app.pid);
}

#[test]
fn cr18_c7e_not_our_app_changes_nothing() {
    let fx = Install::new(Some("com.example.other"));
    let before = snapshot(&fx.apps());
    let (code, out, _) = fx.run();
    assert_ne!(code, Some(0), "{out}");
    assert_eq!(snapshot(&fx.apps()), before);
    assert!(
        out.contains("The app next to this installer is not Session Manager. Nothing was changed."),
        "{out}"
    );
}

#[test]
fn cr18_c7f_our_helper_is_ended_and_nothing_else() {
    let fx = Install::new(None);
    let ours = start_reaped(
        Path::new("/bin/sleep"),
        &fx.data().join("camera/sony/test/camera-sidecar"),
        &["30"],
    );
    let sibling = start_reaped(
        Path::new("/bin/sleep"),
        &PathBuf::from(format!("{}-other", fx.data().display()))
            .join("camera/sony/test/camera-sidecar"),
        &["30"],
    );
    let elsewhere = start_reaped(
        Path::new("/bin/sleep"),
        &fx.root
            .path()
            .join("Other Apps/Session Manager.app/Contents/MacOS/psm-desktop"),
        &["30"],
    );
    let (code, out, _) = fx.run();
    assert_eq!(code, Some(0), "{out}");
    assert!(wait_until(Duration::from_secs(2), || !alive(ours.pid)));
    assert!(alive(sibling.pid) && alive(elsewhere.pid));
    fx.assert_installed_new(&out);
    assert!(
        out.contains("Ended a camera helper left from an earlier run."),
        "{out}"
    );
    end_test_process(sibling.pid);
    end_test_process(elsewhere.pid);
}

/// `bash tools/release/release.sh <args>` with an absent identity: (exit code, output).
fn release(args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new("/bin/bash")
        .arg(repo_root().join("tools/release/release.sh"))
        .args(args)
        .env(
            "PSM_SIGNING_IDENTITY",
            format!("psm-test-absent-{}", unique()),
        )
        .output()
        .unwrap();
    (
        output.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

#[test]
fn cr18_c8a_a_dry_run_prints_the_five_steps_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let sdk = tmp.path().join("sdk");
    std::fs::create_dir_all(&sdk).unwrap();
    let out_zip = tmp.path().join("out.zip");
    let (code, out) = release(&[
        "--sdk",
        sdk.to_str().unwrap(),
        "--out",
        out_zip.to_str().unwrap(),
        "--dry-run",
    ]);
    assert_eq!(code, Some(0), "{out}");
    let steps: Vec<&str> = out.lines().filter(|l| l.starts_with("step ")).collect();
    let numbers: Vec<&str> = steps
        .iter()
        .map(|l| l.split_whitespace().nth(1).unwrap())
        .collect();
    assert_eq!(numbers, vec!["1/5", "2/5", "3/5", "4/5", "5/5"], "{out}");
    assert!(
        steps[0].contains(&format!("tools/sidecar/build.sh --sdk {}", sdk.display())),
        "{out}"
    );
    assert!(steps[4].contains(&out_zip.display().to_string()), "{out}");
    assert!(!out_zip.exists());
}

#[test]
fn cr18_c8b_a_missing_sdk_folder_stops() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("missing");
    let out_zip = tmp.path().join("out.zip");
    let (code, out) = release(&[
        "--sdk",
        missing.to_str().unwrap(),
        "--out",
        out_zip.to_str().unwrap(),
        "--dry-run",
    ]);
    assert_ne!(code, Some(0), "{out}");
    assert!(
        out.contains(&format!("SDK folder not found: {}", missing.display())),
        "{out}"
    );
    assert!(!out_zip.exists());
}

#[test]
fn cr18_c8c_without_the_identity_the_build_is_ad_hoc_with_a_warning() {
    let tmp = tempfile::tempdir().unwrap();
    let sdk = tmp.path().join("sdk");
    std::fs::create_dir_all(&sdk).unwrap();
    let (code, out) = release(&[
        "--sdk",
        sdk.to_str().unwrap(),
        "--out",
        tmp.path().join("out.zip").to_str().unwrap(),
        "--dry-run",
    ]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("Warning: no local signing identity")),
        "{out}"
    );
    let step2 = out.lines().find(|l| l.starts_with("step 2/5")).unwrap();
    assert!(step2.contains("signing: ad hoc"), "{step2}");
}

#[test]
fn cr18_c8d_package_packs_the_app_and_the_installer() {
    let tmp = tempfile::tempdir().unwrap();
    let app = fake_app(
        &tmp.path().join("built"),
        "com.loorenz.sessionmanager",
        "new",
    );
    let zip = tmp.path().join("p.zip");
    let (code, out) = release(&[
        "--package",
        app.to_str().unwrap(),
        "--out",
        zip.to_str().unwrap(),
    ]);
    assert_eq!(code, Some(0), "{out}");
    let listing = Command::new("/usr/bin/zipinfo")
        .arg("-1")
        .arg(&zip)
        .output()
        .unwrap();
    let mut top: Vec<String> = String::from_utf8_lossy(&listing.stdout)
        .lines()
        .map(|entry| match entry.split_once('/') {
            Some((first, _)) => format!("{first}/"),
            None => entry.to_owned(),
        })
        .collect();
    top.sort();
    top.dedup();
    assert_eq!(
        top,
        vec![
            "Install Session Manager.command".to_owned(),
            "Session Manager.app/".to_owned()
        ]
    );
    let unpacked = tmp.path().join("unpacked");
    assert!(
        Command::new("/usr/bin/ditto")
            .args(["-x", "-k"])
            .arg(&zip)
            .arg(&unpacked)
            .status()
            .unwrap()
            .success()
    );
    let command = unpacked.join("Install Session Manager.command");
    use std::os::unix::fs::PermissionsExt;
    assert_ne!(
        std::fs::metadata(&command).unwrap().permissions().mode() & 0o111,
        0
    );
    assert_eq!(
        std::fs::read(&command).unwrap(),
        std::fs::read(repo_root().join("tools/release/install_session_manager.command")).unwrap()
    );
}
