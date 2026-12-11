//! CR32·U1 (DB1 (a)–(c)): the job claim's two forms answer as before, and a database opens with
//! the 023 migration and the ensure steps' indexes (book 11 "The app's database stays fast as it
//! grows" rule 1).
use psm_core::ports::store::Store;
use psm_infra::{paths::AppPaths, sqlite::store::SqliteStore};
use rusqlite::Connection;

/// §4.27's 023 indexes.
const INDEXES_023: &[&str] = &[
    "jobs_due",
    "jobs_kind_due",
    "jobs_target",
    "photos_raw_path",
    "sessions_item",
    "publish_items_session",
    "publish_items_step",
    "photo_links_item",
    "notifications_session",
    "attribute_values_key",
    "camera_exposures_session",
    "camera_deliveries_exposure",
];

/// §4.27's ensure-step indexes.
const ENSURE_INDEXES: &[&str] = &[
    "research_runs_session",
    "research_runs_state",
    "research_runs_item",
    "writer_findings_session",
    "illustrations_view",
    "illustrations_webp",
    "illustration_drawings_session",
    "illustration_drawings_sha",
    "research_feedback_step",
];

fn index_count(conn: &Connection, name: &str) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name=?1",
        [name],
        |r| r.get(0),
    )
    .unwrap()
}

// ---------------------------------------------------------------------------------------------
// CR32·C4 the claim answers as before

/// J1–J6 of C4 (a), inserted by SQL; their ids.
fn claim_seed() -> (tempfile::TempDir, SqliteStore, [i64; 6]) {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_dir(dir.path());
    let store = SqliteStore::open(&paths).unwrap();
    let conn = Connection::open(paths.db()).unwrap();
    let rows = [
        ("render_preview", "queued", 100),
        ("hash", "queued", 100),
        ("mirror_tag", "queued", 50),
        ("publish_step", "queued", 60),
        ("render_output", "queued", 200),
        ("original_preview", "failed", 10),
    ];
    let mut ids = [0; 6];
    for (i, (kind, status, next)) in rows.iter().enumerate() {
        conn.execute(
            "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) \
             VALUES (?1,?2,'{}',?3,0,?4,1,1)",
            rusqlite::params![kind, format!("/Capture/K/J{}.ARW", i + 1), status, next],
        )
        .unwrap();
        ids[i] = conn.last_insert_rowid();
    }
    (dir, store, ids)
}

fn claim_all(store: &SqliteStore, now: i64, only: Option<&str>, excluded: &[&str]) -> Vec<i64> {
    let mut out = Vec::new();
    while let Some(job) = store.job_due(now, only, excluded).unwrap() {
        assert_eq!(job.status, "running", "{job:?}");
        out.push(job.id);
        assert!(out.len() <= 6, "{out:?}");
    }
    out
}

#[test]
fn cr32_c4a_claim_order_unchanged() {
    let (_dir, store, [j1, j2, j3, j4, _j5, _j6]) = claim_seed();
    assert_eq!(claim_all(&store, 150, None, &[]), vec![j3, j4, j1, j2]);
    assert_eq!(store.job_due(150, None, &[]).unwrap(), None);
}

#[test]
fn cr32_c4b_one_kind() {
    let (_dir, store, [_j1, _j2, _j3, j4, _j5, _j6]) = claim_seed();
    let first = store
        .job_due(150, Some("publish_step"), &[])
        .unwrap()
        .unwrap();
    assert_eq!((first.id, first.status.as_str()), (j4, "running"));
    assert_eq!(store.job_due(150, Some("publish_step"), &[]).unwrap(), None);
}

#[test]
fn cr32_c4c_kinds_left_out() {
    let (_dir, store, [j1, j2, _j3, _j4, _j5, _j6]) = claim_seed();
    assert_eq!(
        claim_all(&store, 150, None, &["mirror_tag", "publish_step"]),
        vec![j1, j2]
    );
}

#[test]
fn cr32_c4d_due_later() {
    let (_dir, store, [_j1, _j2, _j3, _j4, j5, _j6]) = claim_seed();
    claim_all(&store, 150, None, &[]);
    let later = store.job_due(200, None, &[]).unwrap().unwrap();
    assert_eq!((later.id, later.status.as_str()), (j5, "running"));
}

// ---------------------------------------------------------------------------------------------
// CR32·C5 the indexes reach every database

/// A database at 022 (the CR31 build's numbered migrations), with `extra` SQL run after.
fn database_at_022(extra: &str) -> (tempfile::TempDir, AppPaths) {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_dir(dir.path());
    paths.create().unwrap();
    let mut conn = Connection::open(paths.db()).unwrap();
    rusqlite_migration::Migrations::new(SqliteStore::migrations().into_iter().take(22).collect())
        .to_version(&mut conn, 22)
        .unwrap();
    conn.execute_batch(extra).unwrap();
    (dir, paths)
}

#[test]
fn cr32_c5a_an_older_database_gains_the_023_indexes_and_keeps_its_rows() {
    let (_dir, paths) = database_at_022(
        "INSERT INTO items(id,sku,folder_key,folder_key_ci,item_type,title,origin,created_at,updated_at) \
           VALUES (7,'K7','K7','k7','Chair','Oak','local',1,1);
         INSERT INTO sessions(id,item_id,last_activity_at,created_at) VALUES (5,7,1,1);
         INSERT INTO photos(id,uid,session_id,raw_path,source,created_at) \
           VALUES (11,'u11',5,'/Capture/K7/A.ARW','capture',1);
         INSERT INTO jobs(id,kind,target,payload,status,attempts,next_attempt_at,created_at,updated_at) VALUES
           (21,'hash','/Capture/K7/A.ARW','{}','queued',0,100,1,1),
           (22,'render_preview','/Capture/K7/A.ARW','{}','running',1,200,1,2),
           (23,'mirror_tag','/Capture/K7/A.ARW','{}','done',1,300,1,3);",
    );
    let store = SqliteStore::open(&paths).unwrap();
    assert_eq!(store.migration_version().unwrap(), 23);
    drop(store);
    let conn = Connection::open(paths.db()).unwrap();
    for name in INDEXES_023 {
        assert_eq!(index_count(&conn, name), 1, "{name}");
    }
    let raw: String = conn
        .query_row("SELECT raw_path FROM photos WHERE id=11", [], |r| r.get(0))
        .unwrap();
    assert_eq!(raw, "/Capture/K7/A.ARW");
    let jobs: Vec<(i64, String, String, Option<i64>)> = conn
        .prepare("SELECT id,status,target,next_attempt_at FROM jobs ORDER BY id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let path = "/Capture/K7/A.ARW".to_string();
    assert_eq!(
        jobs,
        vec![
            (21, "queued".into(), path.clone(), Some(100)),
            (22, "running".into(), path.clone(), Some(200)),
            (23, "done".into(), path, Some(300)),
        ]
    );
}

#[test]
fn cr32_c5b_the_moved_camera_indexes_open_unchanged() {
    let (_dir, paths) = database_at_022(
        "CREATE INDEX IF NOT EXISTS camera_exposures_session ON camera_exposures(session_id, exposed_at);
         CREATE INDEX IF NOT EXISTS camera_deliveries_exposure ON camera_deliveries(exposure_id);",
    );
    let store = SqliteStore::open(&paths).unwrap();
    assert_eq!(store.migration_version().unwrap(), 23);
    drop(store);
    let conn = Connection::open(paths.db()).unwrap();
    assert_eq!(index_count(&conn, "camera_exposures_session"), 1);
    assert_eq!(index_count(&conn, "camera_deliveries_exposure"), 1);
}

#[test]
fn cr32_c5c_the_ensure_steps_add_their_indexes_to_existing_tables() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::for_dir(dir.path());
    {
        let store = SqliteStore::open(&paths).unwrap();
        psm_research::schema::ensure(&store).unwrap();
    }
    {
        // The tables as an earlier build made them: no CR32 ensure-step index.
        let conn = Connection::open(paths.db()).unwrap();
        for name in ENSURE_INDEXES {
            conn.execute_batch(&format!("DROP INDEX {name}")).unwrap();
            assert_eq!(index_count(&conn, name), 0, "{name}");
        }
    }
    let store = SqliteStore::open(&paths).unwrap();
    psm_research::schema::ensure(&store).unwrap();
    drop(store);
    let conn = Connection::open(paths.db()).unwrap();
    for name in ENSURE_INDEXES {
        assert_eq!(index_count(&conn, name), 1, "{name}");
    }
}
