//! CR32·U3 (DB4, DB5; book 11 "The app's database stays fast as it grows" rules 2, 4 and 5): the
//! housekeeping thread waits for the kept views, then clears once a day and ends with the App;
//! writes use `synchronous=NORMAL`; a slow job claim is logged.
use std::{
    io::Write,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use psm_infra::{
    paths::AppPaths,
    sqlite::{
        store::{CLEAR_AFTER_MS, SqliteStore},
        timing,
    },
};
use psm_integrations::housekeeping::{self, HOUSEKEEPING_EVERY_MS};
use psm_testkit::{clock::ManualClock, isolation::in_own_process};
use rusqlite::{Connection, params};

#[derive(Clone)]
struct Writer(Arc<Mutex<Vec<u8>>>);
impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn global_log() -> Arc<Mutex<Vec<u8>>> {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let out = Writer(bytes.clone());
    tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .try_init()
        .unwrap();
    bytes
}
fn lines(log: &Arc<Mutex<Vec<u8>>>, needle: &str) -> Vec<String> {
    String::from_utf8(log.lock().unwrap().clone())
        .unwrap()
        .lines()
        .filter(|line| line.contains(needle))
        .map(str::to_owned)
        .collect()
}
fn within(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if done() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    done()
}
fn number(line: &str, name: &str) -> u64 {
    line.split_whitespace()
        .find_map(|part| part.strip_prefix(name).and_then(|v| v.parse().ok()))
        .unwrap_or_else(|| panic!("{name} in {line}"))
}

const N: i64 = 2_000_000_000_000;

fn store() -> (tempfile::TempDir, Arc<SqliteStore>, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_dir(dir.path());
    let store = Arc::new(SqliteStore::open(&paths).unwrap());
    let conn = Connection::open(paths.db()).unwrap();
    (dir, store, conn)
}

// ---------------------------------------------------------------------------------------------
// CR32·C11 the housekeeping thread

struct Running {
    log: Arc<Mutex<Vec<u8>>>,
    clock: Arc<ManualClock>,
    ready: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    handle: thread::JoinHandle<()>,
    conn: Connection,
    _dir: tempfile::TempDir,
}

/// A store with 12 photos and 30 jobs, 20 of them removable; the thread started with `ready`
/// false.
fn running() -> Running {
    let log = global_log();
    let (dir, store, conn) = store();
    conn.execute_batch(
        "INSERT INTO items(id,sku,folder_key,folder_key_ci,item_type,title,origin,created_at,updated_at) \
           VALUES (2,'K2','K2','k2','Chair','Oak','local',1,1);
         INSERT INTO sessions(id,item_id,last_activity_at,created_at) VALUES (2,2,1,1);",
    )
    .unwrap();
    for i in 0..12 {
        conn.execute(
            "INSERT INTO photos(uid,session_id,raw_path,source,created_at) VALUES (?1,2,?2,'capture',1)",
            params![format!("u{i}"), format!("/Capture/K2/P{i}.ARW")],
        )
        .unwrap();
    }
    for i in 0..30 {
        let (status, at) = if i < 20 {
            ("done", N - CLEAR_AFTER_MS - 1)
        } else {
            ("queued", N)
        };
        conn.execute(
            "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) \
             VALUES ('mirror_tag',?1,'{}',?2,0,?3,?3,?3)",
            params![format!("/Capture/Other/J{i}.ARW"), status, at],
        )
        .unwrap();
    }
    let clock = Arc::new(ManualClock::new(N));
    let ready = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let flag = ready.clone();
    let handle = housekeeping::start(
        store,
        clock.clone(),
        stop.clone(),
        Box::new(move || flag.load(Ordering::SeqCst)),
    )
    .unwrap();
    Running {
        log,
        clock,
        ready,
        stop,
        handle,
        conn,
        _dir: dir,
    }
}

/// C11 (a): nothing while the kept views are not ready; then the size line and the clearing.
fn first_pass(r: &Running) {
    thread::sleep(Duration::from_secs(1));
    assert!(lines(&r.log, "db.size").is_empty());
    r.ready.store(true, Ordering::SeqCst);
    assert!(within(Duration::from_secs(2), || !lines(
        &r.log,
        "db.cleared"
    )
    .is_empty()));
    let all = lines(&r.log, "db.");
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all[0].contains("db.size jobs=30 photos=12"), "{all:?}");
    assert!(
        all[1].contains("db.cleared jobs=20 capture_events=0 ms="),
        "{all:?}"
    );
    number(&all[1], "ms=");
}

#[test]
fn cr32_c11a_the_first_pass_waits_for_the_kept_views() {
    in_own_process(
        module_path!(),
        "cr32_c11a_the_first_pass_waits_for_the_kept_views",
        || {
            let r = running();
            first_pass(&r);
            let left: i64 = r
                .conn
                .query_row("SELECT COUNT(*) FROM jobs", [], |row| row.get(0))
                .unwrap();
            assert_eq!(left, 10);
            r.stop.store(true, Ordering::SeqCst);
            r.handle.join().unwrap();
        },
    );
}

#[test]
fn cr32_c11b_then_once_a_day() {
    in_own_process(module_path!(), "cr32_c11b_then_once_a_day", || {
        let r = running();
        first_pass(&r);
        r.clock.advance(HOUSEKEEPING_EVERY_MS - 1);
        thread::sleep(Duration::from_secs(1));
        assert_eq!(lines(&r.log, "db.cleared").len(), 1);
        r.clock.advance(1);
        assert!(within(Duration::from_secs(2), || lines(
            &r.log,
            "db.cleared"
        )
        .len()
            == 2));
        r.stop.store(true, Ordering::SeqCst);
        r.handle.join().unwrap();
    });
}

#[test]
fn cr32_c11c_the_thread_ends_with_the_app() {
    in_own_process(
        module_path!(),
        "cr32_c11c_the_thread_ends_with_the_app",
        || {
            let r = running();
            thread::sleep(Duration::from_millis(300));
            let (done, joined) = mpsc::channel();
            let handle = r.handle;
            r.stop.store(true, Ordering::SeqCst);
            thread::spawn(move || {
                handle.join().unwrap();
                done.send(()).unwrap();
            });
            assert!(joined.recv_timeout(Duration::from_secs(1)).is_ok());
        },
    );
}

// ---------------------------------------------------------------------------------------------
// CR32·C12 WAL's usual setting

#[test]
fn cr32_c12a_writes_use_synchronous_normal() {
    let (_dir, store, _conn) = store();
    assert_eq!(store.synchronous().unwrap(), 1);
}

// ---------------------------------------------------------------------------------------------
// CR32·C13 a slow claim is logged

fn works(store: &SqliteStore, ms: u64) {
    store
        .research_transaction(|_| {
            thread::sleep(Duration::from_millis(ms));
            Ok(())
        })
        .unwrap();
}

#[test]
fn cr32_c13a_a_slow_claim_is_logged() {
    in_own_process(module_path!(), "cr32_c13a_a_slow_claim_is_logged", || {
        let log = global_log();
        let (_dir, store, _conn) = store();
        timing::scope_slow("job_claim", timing::JOB_CLAIM_SLOW_MS, || works(&store, 6));
        let slow = lines(&log, "store.slow");
        assert_eq!(slow.len(), 1, "{slow:?}");
        assert!(slow[0].contains("scope=job_claim"), "{slow:?}");
        assert!(number(&slow[0], "work_ms=") >= 5, "{slow:?}");
    });
}

#[test]
fn cr32_c13b_a_quick_claim_is_not() {
    in_own_process(module_path!(), "cr32_c13b_a_quick_claim_is_not", || {
        let log = global_log();
        let (_dir, store, _conn) = store();
        timing::scope_slow("job_claim", timing::JOB_CLAIM_SLOW_MS, || works(&store, 0));
        assert!(lines(&log, "store.slow").is_empty());
    });
}

#[test]
fn cr32_c13c_waiting_is_not_working() {
    in_own_process(module_path!(), "cr32_c13c_waiting_is_not_working", || {
        let log = global_log();
        let (_dir, store, _conn) = store();
        let store = store.as_ref();
        thread::scope(|scope| {
            let (held, wait) = mpsc::channel();
            let holder = scope.spawn(move || {
                store
                    .research_transaction(|_| {
                        held.send(()).unwrap();
                        thread::sleep(Duration::from_millis(20));
                        Ok(())
                    })
                    .unwrap();
            });
            wait.recv().unwrap();
            let started = Instant::now();
            timing::scope_slow("job_claim", timing::JOB_CLAIM_SLOW_MS, || works(store, 0));
            assert!(started.elapsed() >= Duration::from_millis(6));
            holder.join().unwrap();
        });
        assert!(lines(&log, "store.slow").is_empty());
    });
}

#[test]
fn cr32_c13d_outside_the_claim_the_threshold_is_unchanged() {
    in_own_process(
        module_path!(),
        "cr32_c13d_outside_the_claim_the_threshold_is_unchanged",
        || {
            let log = global_log();
            let (_dir, store, _conn) = store();
            works(&store, 6);
            assert!(lines(&log, "store.slow").is_empty());
        },
    );
}
