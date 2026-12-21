//! CR32·U2 (DB2, DB3; book 11 "The app's database stays fast as it grows" rules 2 and 3): finished
//! and failed jobs and old hook-log rows are cleared after two weeks in small batches, keeping
//! what is still needed; a hash is asked of the result; a render retry reuses its row.
use psm_core::{
    domain::photo::{Classification, NewPhoto, PhotoSource},
    ports::store::Store,
};
use psm_infra::{
    paths::AppPaths,
    sqlite::{
        store::{CLEAR_AFTER_MS, Cleared, SqliteStore},
        timing,
    },
};
use rusqlite::{Connection, params};
use std::cell::Cell;

const N: i64 = 2_000_000_000_000;
const OLD: i64 = N - CLEAR_AFTER_MS - 1;
const EDGE: i64 = N - CLEAR_AFTER_MS;

struct Db {
    dir: tempfile::TempDir,
    store: SqliteStore,
    conn: Connection,
}

fn db() -> Db {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_dir(dir.path());
    let store = SqliteStore::open(&paths).unwrap();
    let conn = Connection::open(paths.db()).unwrap();
    Db { dir, store, conn }
}

impl Db {
    fn job(&self, kind: &str, target: &str, status: &str, updated_at: i64) -> i64 {
        self.conn
            .execute(
                "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) \
                 VALUES (?1,?2,'{}',?3,1,?4,?4,?4)",
                params![kind, target, status, updated_at],
            )
            .unwrap();
        self.conn.last_insert_rowid()
    }
    fn exists(&self, id: i64) -> bool {
        self.conn
            .query_row("SELECT EXISTS(SELECT 1 FROM jobs WHERE id=?1)", [id], |r| {
                r.get(0)
            })
            .unwrap()
    }
    /// Session `id` (its own item); `published` = (published_at, change_seq, published_seq).
    fn session(&self, id: i64, published: Option<(i64, i64, i64)>) {
        self.conn
            .execute(
                "INSERT INTO items(id,sku,folder_key,folder_key_ci,item_type,title,origin,created_at,updated_at) \
                 VALUES (?1,'K'||?1,'K'||?1,'k'||?1,'Chair','Oak','local',1,1)",
                [id],
            )
            .unwrap();
        let (at, change, seq) = match published {
            Some((at, change, seq)) => (Some(at), change, seq),
            None => (None, 3, 0),
        };
        self.conn
            .execute(
                "INSERT INTO sessions(id,item_id,published_at,change_seq,published_seq,last_activity_at,created_at) \
                 VALUES (?1,?1,?2,?3,?4,1,1)",
                params![id, at, change, seq],
            )
            .unwrap();
    }
    fn photo(&self, session: i64, raw: &str) {
        self.conn
            .execute(
                "INSERT INTO photos(uid,session_id,raw_path,source,created_at) VALUES (?1,?2,?3,'capture',1)",
                params![format!("u-{session}-{raw}"), session, raw],
            )
            .unwrap();
    }
    fn clear(&self) -> Cleared {
        self.store.clear_finished(N, || true).unwrap()
    }
    fn count(&self, sql: &str) -> i64 {
        self.conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }
}

// ---------------------------------------------------------------------------------------------
// CR32·C6 what is removable

#[test]
fn cr32_c6a_old_and_done_is_removed() {
    let d = db();
    let j = d.job("mirror_tag", "/Capture/K/A.ARW", "done", OLD);
    d.clear();
    assert!(!d.exists(j));
}

#[test]
fn cr32_c6b_old_and_failed_is_removed() {
    let d = db();
    let j = d.job("render_preview", "/Capture/K/A.ARW", "failed", OLD);
    d.clear();
    assert!(!d.exists(j));
}

#[test]
fn cr32_c6c_two_weeks_old_exactly_is_kept() {
    let d = db();
    let j = d.job("mirror_tag", "/Capture/K/A.ARW", "done", EDGE);
    d.clear();
    assert!(d.exists(j));
}

#[test]
fn cr32_c6d_a_waiting_job_is_never_removed() {
    let d = db();
    let j = d.job("mirror_tag", "/Capture/K/A.ARW", "queued", OLD);
    d.clear();
    assert!(d.exists(j));
}

#[test]
fn cr32_c6e_a_running_job_is_never_removed() {
    let d = db();
    let j = d.job("mirror_tag", "/Capture/K/A.ARW", "running", OLD);
    d.clear();
    assert!(d.exists(j));
}

#[test]
fn cr32_c6f_the_hook_log_is_cleared_after_two_weeks() {
    let d = db();
    for at in [OLD, EDGE] {
        d.conn
            .execute(
                "INSERT INTO capture_events(source,hook,payload,received_at) VALUES ('hook','x','{}',?1)",
                [at],
            )
            .unwrap();
    }
    let cleared = d.clear();
    assert_eq!(cleared.capture_events, 1);
    let left: Vec<i64> = d
        .conn
        .prepare("SELECT received_at FROM capture_events")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(left, vec![EDGE]);
}

// ---------------------------------------------------------------------------------------------
// CR32·C7 the keep rules

/// S never published; T published and unchanged since; U published and changed since.
fn sessions(d: &Db) {
    d.session(10, None);
    d.session(11, Some((5, 4, 4)));
    d.session(12, Some((5, 6, 4)));
}

#[test]
fn cr32_c7a_the_export_of_an_open_session_is_kept() {
    let d = db();
    sessions(&d);
    let j = d.job("render_export", "session:10", "done", OLD);
    d.clear();
    assert!(d.exists(j));
}

#[test]
fn cr32_c7b_the_export_of_a_settled_session_is_removed() {
    let d = db();
    sessions(&d);
    let j = d.job("render_export", "session:11", "done", OLD);
    d.clear();
    assert!(!d.exists(j));
}

#[test]
fn cr32_c7c_an_export_a_publish_still_names_is_kept() {
    let d = db();
    sessions(&d);
    let j = d.job("render_export", "session:11", "done", OLD);
    d.conn
        .execute(
            "INSERT INTO settings(key,value) VALUES ('publish_export:7',?1)",
            [j.to_string()],
        )
        .unwrap();
    d.clear();
    assert!(d.exists(j));
}

fn publish_item(d: &Db, id: i64, step: &str) {
    d.conn
        .execute(
            "INSERT OR IGNORE INTO publish_runs(id,integration,created_at) VALUES (1,'shopify',1)",
            [],
        )
        .unwrap();
    d.conn
        .execute(
            "INSERT INTO publish_items(id,run_id,session_id,create_item,step) VALUES (?1,1,10,0,?2)",
            params![id, step],
        )
        .unwrap();
}

#[test]
fn cr32_c7d_a_step_of_an_unfinished_publish_is_kept() {
    let d = db();
    sessions(&d);
    publish_item(&d, 7, "failed");
    let j = d.job("publish_step", "7", "done", OLD);
    d.clear();
    assert!(d.exists(j));
}

#[test]
fn cr32_c7e_a_step_of_a_finished_publish_is_removed() {
    let d = db();
    sessions(&d);
    publish_item(&d, 8, "done");
    let j = d.job("publish_step", "8", "done", OLD);
    d.clear();
    assert!(!d.exists(j));
}

#[test]
fn cr32_c7f_the_last_job_of_a_photo_is_kept() {
    let d = db();
    sessions(&d);
    d.photo(10, "/Capture/K10/F.ARW");
    let f1 = d.job("render_preview", "/Capture/K10/F.ARW", "failed", OLD);
    let f2 = d.job("render_preview", "/Capture/K10/F.ARW", "failed", OLD);
    assert!(f1 < f2);
    d.clear();
    assert_eq!((d.exists(f1), d.exists(f2)), (false, true));
}

#[test]
fn cr32_c7g_the_last_job_of_a_settled_photo_is_removed() {
    let d = db();
    sessions(&d);
    d.photo(11, "/Capture/K11/G.ARW");
    let g = d.job("render_preview", "/Capture/K11/G.ARW", "failed", OLD);
    d.clear();
    assert!(!d.exists(g));
}

#[test]
fn cr32_c7h_a_photo_changed_after_publishing_keeps_its_last_job() {
    let d = db();
    sessions(&d);
    d.photo(12, "/Capture/K12/H.ARW");
    let h = d.job("render_preview", "/Capture/K12/H.ARW", "failed", OLD);
    d.clear();
    assert!(d.exists(h));
}

// ---------------------------------------------------------------------------------------------
// CR32·C8 small batches

fn removable(d: &Db, n: usize) {
    d.conn.execute_batch("BEGIN").unwrap();
    for i in 0..n {
        d.job("mirror_tag", &format!("/Capture/K/{i}.ARW"), "done", OLD);
    }
    d.conn.execute_batch("COMMIT").unwrap();
}

#[test]
fn cr32_c8a_the_clearing_takes_the_connection_in_small_batches() {
    let d = db();
    removable(&d, 1_200);
    let (cleared, tally) = timing::measured(|| d.store.clear_finished(N, || true).unwrap());
    assert_eq!(cleared.jobs, 1_200);
    assert!(tally.locks >= 3, "{tally:?}");
}

#[test]
fn cr32_c8b_the_clearing_stops_between_batches() {
    let d = db();
    removable(&d, 1_200);
    let asked = Cell::new(0);
    let cleared = d
        .store
        .clear_finished(N, || {
            asked.set(asked.get() + 1);
            asked.get() == 1
        })
        .unwrap();
    assert_eq!(cleared.jobs, 500);
    assert_eq!(d.count("SELECT COUNT(*) FROM jobs"), 700);
}

// ---------------------------------------------------------------------------------------------
// CR32·C9 the hash question reads the result

fn arrive(d: &Db, session: i64) -> String {
    let file = d.dir.path().join("F.ARW");
    std::fs::write(&file, b"raw").unwrap();
    // SC1: `arrival_insert` also takes the plate's hash (none here) and says what it wrote.
    let psm_core::ports::store::ArrivalInserted::Photo { photo, inserted } = d
        .store
        .arrival_insert(
            NewPhoto {
                session_id: session,
                raw_path: file.to_string_lossy().into_owned(),
                raw_hash: None,
                captured_at: Some(1),
                source: PhotoSource::Import,
                created_at: N - 10,
            },
            "F",
            Classification::Unreviewed,
            false,
            None,
        )
        .unwrap()
    else {
        panic!("a photo");
    };
    assert!(inserted);
    photo.raw_path
}

fn hash_jobs(d: &Db, raw: &str) -> i64 {
    d.conn
        .query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind='hash' AND target=?1",
            [raw],
            |r| r.get(0),
        )
        .unwrap()
}

#[test]
fn cr32_c9a_a_hashed_file_needs_no_hash_job_after_its_history_is_cleared() {
    let d = db();
    d.session(20, None);
    d.session(21, None);
    let raw = arrive(&d, 20);
    // The hash job runs: the photo gets its hash, the job ends done (two weeks ago and more).
    d.store.set_raw_hash(&raw, "abc").unwrap();
    d.conn
        .execute(
            "UPDATE jobs SET status='done',updated_at=?2 WHERE kind='hash' AND target=?1",
            params![raw, OLD],
        )
        .unwrap();
    // Session A is published and unchanged since, so nothing keeps the old hash job.
    d.conn
        .execute(
            "UPDATE sessions SET published_at=1,published_seq=change_seq WHERE id=20",
            [],
        )
        .unwrap();
    d.clear();
    assert_eq!(hash_jobs(&d, &raw), 0);
    arrive(&d, 21);
    assert_eq!(hash_jobs(&d, &raw), 0);
}

#[test]
fn cr32_c9b_a_waiting_hash_is_not_queued_twice() {
    let d = db();
    d.session(20, None);
    d.session(21, None);
    let raw = arrive(&d, 20);
    assert_eq!(hash_jobs(&d, &raw), 1);
    arrive(&d, 21);
    assert_eq!(hash_jobs(&d, &raw), 1);
}

// ---------------------------------------------------------------------------------------------
// CR32·C10 a retry reuses its row

const F: &str = "/Capture/K/F.ARW";

fn previews(d: &Db) -> i64 {
    d.conn
        .query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind='render_preview' AND target=?1",
            [F],
            |r| r.get(0),
        )
        .unwrap()
}

fn row(d: &Db, id: i64) -> (String, Option<String>, i64) {
    d.conn
        .query_row(
            "SELECT status,error,updated_at FROM jobs WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
}

#[test]
fn cr32_c10a_a_finished_row_is_reused() {
    let d = db();
    let r = d.job("render_preview", F, "failed", OLD);
    d.conn
        .execute("UPDATE jobs SET error='timeout' WHERE id=?1", [r])
        .unwrap();
    let id = d.store.new_render_job(F, N).unwrap();
    assert_eq!(id, r);
    assert_eq!(row(&d, r), ("running".into(), None, N));
    assert_eq!(previews(&d), 1);
}

#[test]
fn cr32_c10b_a_held_row_is_never_reused() {
    let d = db();
    let held = d.job("render_preview", F, "running", OLD);
    let before = row(&d, held);
    let id = d.store.new_render_job(F, N).unwrap();
    assert_ne!(id, held);
    assert_eq!(row(&d, held), before);
    assert_eq!(previews(&d), 2);
}

#[test]
fn cr32_c10c_a_waiting_row_is_never_reused() {
    let d = db();
    let order = d.job("render_preview", F, "queued", OLD);
    let before = row(&d, order);
    let id = d.store.new_render_job(F, N).unwrap();
    assert_ne!(id, order);
    assert_eq!(row(&d, order), before);
}

/// As `p06_live_previews` drives the previews service: a render that never comes back.
#[test]
fn cr32_c10d_five_failed_rounds_add_no_rows() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let a = psm_testkit::TestApp::with_fake_document().unwrap();
    a.clock.advance(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64,
    );
    let s = a
        .items()
        .create_local("S1", "S1", "object", None)
        .unwrap()
        .1
        .session
        .id;
    std::fs::create_dir_all(a.dir.path()).unwrap();
    let p = a.add_photo(s, "X.ARW").unwrap();
    a.store().upsert_raw_state(&p.raw_path, None).unwrap();
    a.fake
        .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
    let db = Connection::open(a.app.paths.db()).unwrap();
    let count = || -> i64 {
        db.query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind='render_preview' AND target=?1",
            [&p.raw_path],
            |r| r.get(0),
        )
        .unwrap()
    };
    // The first round: issued, re-issued once, timed out.
    a.app.previews.request_initial(&p.raw_path).unwrap();
    a.tick(60_000).unwrap();
    a.tick(60_000).unwrap();
    let renders = || {
        a.fake
            .state
            .lock()
            .unwrap()
            .ops
            .iter()
            .filter(|op| op.starts_with("process:"))
            .count()
    };
    let after_first = count();
    let issued_first = renders();
    for _ in 0..4 {
        a.deliver_hook(
            &serde_json::json!({"hook":"variant_adjusted","variant_id":"v1","raw":p.raw_path})
                .to_string(),
        )
        .unwrap();
        a.tick(15_000).unwrap();
        a.tick(60_000).unwrap();
        a.tick(60_000).unwrap();
    }
    // Four more rounds were rendered (each issued and re-issued once) and none added a row.
    assert_eq!(renders(), issued_first + 8);
    assert_eq!(count(), after_first);
    let newest: (String, String) = db
        .query_row(
            "SELECT status,error FROM jobs WHERE kind='render_preview' AND target=?1 ORDER BY id DESC LIMIT 1",
            [&p.raw_path],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(newest, ("failed".into(), "timeout".into()));
}
