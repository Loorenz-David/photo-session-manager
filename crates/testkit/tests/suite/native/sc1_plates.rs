//! SC1 (`plans/SC1_sets_and_plates.md`; book `10M` MC-SR7, `10L` SR17, M-SR8; amended N14 and
//! Amendments v2 L1–L19): the studio's sets, Retake wide plate (the arm), the plate exposure that
//! never becomes a photo, the plate's copy and the set's current wide plate. Rows C1(c)–C7; C1(a),
//! C1(b) through Tauri's IPC are in `apps/desktop/src-tauri/src/ne_tests.rs` (`mod sc1`).
//!
//! Fixtures are synthetic: the "RAW" files are a few bytes written at run time (no engine needed,
//! L8); the direct camera is the fake helper (`TestApp::with_camera`), the tether the fake Capture
//! One document (`TestApp::with_fake_document`).
use psm_core::{
    domain::{
        camera::{CaptureId, ExposureInitiator, ExposureKind, ExposureObserved},
        composition::Shape,
        develop::DevelopSource,
        studio::{ArmEnd, WidePlateState},
        template::Template,
    },
    mechanisms::{
        hash::sha256_file,
        studio_cleanup::{ArmState, PLATE_ARM_MS, arm_state},
    },
    ports::{camera::CaptureSink, clock::Clock, studio::StudioStore},
    services::{
        current_shot::Current,
        phone_view::{PhoneSession, phone_view},
        studio::StudioService,
        template_placement,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, phone::TestPhone};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

// ---------------------------------------------------------------- helpers

fn studio(a: &TestApp) -> StudioService {
    psm_integrations::studio::service_of_app(&a.app)
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
fn count(a: &TestApp, sql: &str) -> i64 {
    db(a).query_row(sql, [], |r| r.get(0)).unwrap()
}
fn photos(a: &TestApp) -> i64 {
    count(a, "SELECT COUNT(*) FROM photos")
}
fn plate_count(a: &TestApp) -> i64 {
    count(a, "SELECT COUNT(*) FROM plates")
}
fn source_count(a: &TestApp) -> i64 {
    count(a, "SELECT COUNT(*) FROM plate_sources")
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Chair", None)
        .unwrap()
        .1
        .session
        .id
}
/// The direct camera with an untemplated session S active.
fn untemplated() -> (TestApp, i64) {
    let a = TestApp::with_camera().unwrap();
    let s = session(&a, "SC1-S");
    a.sessions().activate(s).unwrap();
    (a, s)
}
/// The camera reports a shutter at the clock's now.
fn expose(a: &TestApp, n: u32) -> i64 {
    a.ledger()
        .exposure_observed(ExposureObserved {
            capture_id: Some(CaptureId(format!("sc1-{n}"))),
            at: a.clock.now_ms(),
            initiated: ExposureInitiator::App,
            provisional: false,
            requested_at: None,
        })
        .unwrap()
}
fn name(n: u32) -> String {
    format!("DSC{n:05}.ARW")
}
/// The shutter's file filed by the ledger (no arrival event yet).
fn file(a: &TestApp, n: u32) -> String {
    a.file_photo(&name(n)).unwrap()
}
/// The watcher sees the filed file (then a tick).
fn take(a: &TestApp, path: &str) {
    a.take_in_photo(path).unwrap();
}
/// Capture One's capture-done hook names the file.
fn hook(a: &TestApp, path: &str) {
    a.deliver_hook(&json!({"hook": "capture_done", "argv": [path]}).to_string())
        .unwrap();
}
fn kind(a: &TestApp, exposure: i64) -> Option<ExposureKind> {
    a.store().exposure(exposure).unwrap().unwrap().kind
}
fn outcome(a: &TestApp, final_path: &str) -> String {
    db(a)
        .query_row(
            "SELECT outcome FROM camera_deliveries WHERE final_path=?1 ORDER BY id DESC LIMIT 1",
            [final_path],
            |r| r.get(0),
        )
        .unwrap()
}
/// Every arm's `ended_by`, in id order.
fn arm_ends(a: &TestApp) -> Vec<Option<String>> {
    let conn = db(a);
    let mut statement = conn
        .prepare("SELECT ended_by FROM plate_arms ORDER BY id")
        .unwrap();
    statement
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
struct PlateRow {
    id: i64,
    set_id: i64,
    shot_key: Option<String>,
    kind: String,
    file: String,
    raw_hash: String,
    captured_at: i64,
    superseded_by: Option<i64>,
}
fn plate_rows(a: &TestApp) -> Vec<PlateRow> {
    let conn = db(a);
    let mut statement = conn
        .prepare(
            "SELECT id,set_id,shot_key,kind,file,raw_hash,captured_at,superseded_by FROM plates ORDER BY id",
        )
        .unwrap();
    statement
        .query_map([], |r| {
            Ok(PlateRow {
                id: r.get(0)?,
                set_id: r.get(1)?,
                shot_key: r.get(2)?,
                kind: r.get(3)?,
                file: r.get(4)?,
                raw_hash: r.get(5)?,
                captured_at: r.get(6)?,
                superseded_by: r.get(7)?,
            })
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
fn sha(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One armed exposure and its file, taken in by the watcher: (exposure id, the RAW's path).
fn plate_by_watcher(a: &TestApp, s: i64, n: u32) -> (i64, String) {
    studio(a).arm(s).unwrap();
    let exposure = expose(a, n);
    let path = file(a, n);
    take(a, &path);
    (exposure, path)
}

// ---------------------------------------------------------------- C1(c): the arm's end

#[test]
fn sc1_c1c_the_arm_holds_until_ten_minutes() {
    let (a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    let arm = a.app.store.plate_arm_open().unwrap().unwrap();
    a.clock.advance(PLATE_ARM_MS - 1_000);
    assert_eq!(arm_state(&arm, a.clock.now_ms(), Some(s)), ArmState::Armed);
    assert!(studio(&a).get().unwrap().armed);
    a.clock.advance(1_000);
    assert_eq!(
        arm_state(&arm, a.clock.now_ms(), Some(s)),
        ArmState::Ended(ArmEnd::Expired)
    );
    let view = studio(&a).get().unwrap();
    assert!(!view.armed);
    assert_eq!(view.armed_session_id, None);
}

#[test]
fn sc1_c1c_cancel_ends_the_arm() {
    let (a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    let view = studio(&a).cancel().unwrap();
    assert!(!view.armed);
    assert_eq!(arm_ends(&a), vec![Some("cancel".to_owned())]);
    let arm = a.app.store.plate_arm_open().unwrap();
    assert_eq!(arm, None);
}

#[test]
fn sc1_c1c_another_active_session_ends_the_arm() {
    let (a, s) = untemplated();
    let other = session(&a, "SC1-OTHER");
    studio(&a).arm(s).unwrap();
    let arm = a.app.store.plate_arm_open().unwrap().unwrap();
    assert_eq!(
        arm_state(&arm, a.clock.now_ms(), Some(other)),
        ArmState::Ended(ArmEnd::Session)
    );
    a.sessions().activate(other).unwrap();
    assert!(!studio(&a).get().unwrap().armed);
    assert_eq!(arm_ends(&a), vec![Some("session".to_owned())]);
}

#[test]
fn sc1_c1c_back_to_the_first_session_the_next_exposure_is_a_photo() {
    let (a, s) = untemplated();
    let other = session(&a, "SC1-OTHER");
    studio(&a).arm(s).unwrap();
    a.sessions().activate(other).unwrap();
    a.sessions().activate(s).unwrap();
    assert!(!studio(&a).get().unwrap().armed);
    let exposure = expose(&a, 1);
    let path = file(&a, 1);
    take(&a, &path);
    assert_eq!(kind(&a, exposure), None);
    assert_eq!((photos(&a), plate_count(&a)), (1, 0));
    assert_eq!(outcome(&a, &path), "photo");
}

// ---------------------------------------------------------------- C2: which exposure, arrival

#[test]
fn sc1_c2a_the_armed_exposure_becomes_the_wide_plate_and_no_photo() {
    let (a, s) = untemplated();
    let (exposure, path) = plate_by_watcher(&a, s, 1);
    assert_eq!(kind(&a, exposure), Some(ExposureKind::Plate));
    let rows = plate_rows(&a);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, "wide");
    assert_eq!(rows[0].shot_key, None);
    assert_eq!(source_count(&a), 1);
    let source: (String, String, i64) = db(&a)
        .query_row(
            "SELECT path,raw_hash,plate_id FROM plate_sources",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(source, (path.clone(), sha(name(1).as_bytes()), rows[0].id));
    assert_eq!(photos(&a), 0);
    assert_eq!(outcome(&a, &path), "plate");
    assert_eq!(arm_ends(&a), vec![Some("exposure".to_owned())]);
    assert!(!studio(&a).get().unwrap().armed);
}

/// After a plate arrived: a later scan and a repeated hook add nothing.
fn nothing_more(a: &TestApp, path: &str) {
    a.scan().unwrap();
    hook(a, path);
    a.watcher_event(Path::new(path)).unwrap();
    a.tick(1_000).unwrap();
    assert_eq!((plate_count(a), source_count(a), photos(a)), (1, 1, 0));
}

#[test]
fn sc1_c2b_i_hook_first() {
    let (a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    expose(&a, 1);
    let path = file(&a, 1);
    hook(&a, &path);
    assert_eq!((plate_count(&a), photos(&a)), (1, 0));
    take(&a, &path);
    nothing_more(&a, &path);
}

#[test]
fn sc1_c2b_ii_watcher_first() {
    let (a, s) = untemplated();
    let (_, path) = plate_by_watcher(&a, s, 1);
    assert_eq!((plate_count(&a), photos(&a)), (1, 0));
    hook(&a, &path);
    nothing_more(&a, &path);
}

#[test]
fn sc1_c2b_iii_only_the_startup_scan_after_a_kill() {
    let (mut a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    expose(&a, 1);
    let path = file(&a, 1);
    assert_eq!(plate_count(&a), 0);
    a.restart_with_startup().unwrap();
    assert_eq!((plate_count(&a), source_count(&a), photos(&a)), (1, 1, 0));
    nothing_more(&a, &path);
}

/// A templated session (template "Chair", `shots` containers in creation order) active on the
/// direct camera: (app, session, containers).
fn templated(shots: usize) -> (TestApp, i64, Vec<i64>) {
    let a = TestApp::with_camera().unwrap();
    let templates = || {
        TemplatesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            a.app.paths.root.join("templates"),
        )
    };
    let t = templates().create("Chair").unwrap();
    let t = (0..shots).fold(t, |t: Template, _| {
        templates().container_add(t.id, None).unwrap()
    });
    let ids: Vec<i64> = t.containers.iter().map(|c| c.id).collect();
    let s = session(&a, "SC1-T");
    a.sessions().activate(s).unwrap();
    (a, s, ids)
}
fn next_shot(a: &TestApp, s: i64) -> Option<i64> {
    template_placement::session_view_with_current(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        a.clock.now_ms(),
        s,
    )
    .unwrap()
    .next_shot
}
fn current(a: &TestApp, s: i64) -> Option<Current> {
    a.app
        .camera_runtime
        .current_shots()
        .current(a.store(), s, a.clock.now_ms())
        .unwrap()
}

#[test]
fn sc1_c2b_iv_the_file_before_its_exposure_report() {
    let (a, s, ids) = templated(2);
    let (next, now) = (next_shot(&a, s), current(&a, s));
    assert_eq!(now, Some(Current::Shot(ids[0])));
    studio(&a).arm(s).unwrap();
    let path = file(&a, 1);
    assert_eq!(outcome(&a, &path), "plate");
    // The camera's report comes 12 s after the file (LR1's late match).
    a.clock.advance(12_000);
    let exposure = expose(&a, 1);
    assert_eq!(kind(&a, exposure), Some(ExposureKind::Plate));
    take(&a, &path);
    assert_eq!((plate_count(&a), source_count(&a), photos(&a)), (1, 1, 0));
    assert_eq!((next_shot(&a, s), current(&a, s)), (next, now));
    nothing_more(&a, &path);
}

fn tether_root(a: &TestApp) -> PathBuf {
    a.dir.path().join("Capture One Session").join("Capture")
}
fn tether_file(a: &TestApp, relative: &str, bytes: &[u8]) -> PathBuf {
    let path = tether_root(a).join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn sc1_c2c_the_tether_takes_the_first_raw_stable_after_arming() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "SC1-TETHER");
    a.sessions().activate(s).unwrap();
    // RAW 1 is seen before arming; it becomes stable on the tick after.
    let first = tether_file(&a, "K1/first.ARW", b"raw one");
    a.watcher_event(&first).unwrap();
    studio(&a).arm(s).unwrap();
    a.tick(1_000).unwrap();
    assert_eq!((plate_count(&a), photos(&a)), (1, 0));
    let second = tether_file(&a, "K1/second.ARW", b"raw two");
    a.watcher_event(&second).unwrap();
    a.tick(1_000).unwrap();
    assert_eq!((plate_count(&a), photos(&a)), (1, 1));
    let source: String = db(&a)
        .query_row("SELECT path FROM plate_sources", [], |r| r.get(0))
        .unwrap();
    assert_eq!(PathBuf::from(source), fs::canonicalize(&first).unwrap());
    let photo: String = db(&a)
        .query_row("SELECT raw_path FROM photos", [], |r| r.get(0))
        .unwrap();
    assert_eq!(PathBuf::from(photo), fs::canonicalize(&second).unwrap());
}

// ---------------------------------------------------------------- C3: not a shot

fn phone(a: &TestApp, s: i64) -> PhoneSession {
    phone_view(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        Shape::Square,
        Some(s),
        a.clock.now_ms(),
    )
    .unwrap()
    .session
    .unwrap()
}
/// What the shot count shows: (next shot, current shot, the view's photos, its incoming
/// exposures, the phone's incoming and each shot's incoming flag).
fn shot_state(a: &TestApp, s: i64) -> Value {
    let view = template_placement::session_view_with_current(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        a.clock.now_ms(),
        s,
    )
    .unwrap();
    let phone = phone(a, s);
    json!({
        "next": view.next_shot,
        "current": format!("{:?}", current(a, s)),
        "photos": view.photos.len(),
        "incoming": view.incoming.iter().map(|i| i.exposure_id).collect::<Vec<_>>(),
        "phone_incoming": serde_json::to_value(phone.incoming).unwrap(),
        "phone_shots": phone.shots.iter().map(|shot| shot.incoming).collect::<Vec<_>>(),
    })
}

#[test]
fn sc1_c3a_the_plate_is_not_a_shot() {
    let (a, s, ids) = templated(4);
    // Shot 1 taken: the session is at shot 2 of 4.
    expose(&a, 1);
    take(&a, &file(&a, 1));
    assert_eq!(current(&a, s), Some(Current::Shot(ids[1])));
    let before = shot_state(&a, s);
    studio(&a).arm(s).unwrap();
    let plate = expose(&a, 2);
    // On its way, the plate exposure is no incoming shot.
    assert_eq!(shot_state(&a, s), before);
    take(&a, &file(&a, 2));
    assert_eq!(kind(&a, plate), Some(ExposureKind::Plate));
    assert_eq!(shot_state(&a, s), before);
    // The next ordinary exposure lands on shot 2.
    expose(&a, 3);
    let path = file(&a, 3);
    take(&a, &path);
    let photo = a
        .store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap();
    // Slot 2: the second container's place (containers keep their creation order).
    let slot = a.store().photo_place_row(photo.id).unwrap().unwrap().slot;
    assert_eq!(slot, Some(2));
    assert_eq!(a.store().photos_in_session(s).unwrap().len(), 2);
}

#[test]
fn sc1_c3a_untemplated_the_plate_is_not_incoming() {
    let (a, s) = untemplated();
    let before = phone(&a, s).incoming;
    studio(&a).arm(s).unwrap();
    expose(&a, 1);
    assert_eq!(phone(&a, s).incoming, before);
    let view = template_placement::session_view_with_current(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        a.clock.now_ms(),
        s,
    )
    .unwrap();
    assert!(view.incoming.is_empty());
    // An ordinary exposure is.
    expose(&a, 2);
    assert_eq!(phone(&a, s).incoming.extras, before.extras + 1);
}

// ---------------------------------------------------------------- C4: the plate's file

#[test]
fn sc1_c4a_the_copy_holds_the_raws_bytes_and_the_raw_stays() {
    let (a, s) = untemplated();
    let (_, path) = plate_by_watcher(&a, s, 1);
    let row = plate_rows(&a).remove(0);
    assert_eq!(row.file, format!("plates/{}/{}.arw", row.set_id, row.id));
    let copy = a.app.paths.root.join(&row.file);
    let raw = sha(name(1).as_bytes());
    assert_eq!(sha256_file(&copy).unwrap(), raw);
    assert_eq!(row.raw_hash, raw);
    assert_eq!(fs::read(&path).unwrap(), name(1).as_bytes());
}

#[test]
fn sc1_c4b_a_copy_interrupted_by_a_kill_is_made_once() {
    let (mut a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    expose(&a, 1);
    let path = file(&a, 1);
    // The hook accepts it without a tick: the plate's row and its job, no copy yet.
    hook(&a, &path);
    let row = plate_rows(&a).remove(0);
    let copy = a.app.paths.root.join(&row.file);
    assert!(!copy.exists());
    a.kill_and_restart().unwrap();
    a.tick(1_000).unwrap();
    a.tick(1_000).unwrap();
    assert_eq!(sha256_file(&copy).unwrap(), sha(name(1).as_bytes()));
    let folder: Vec<_> = fs::read_dir(copy.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(folder, vec![copy.file_name().unwrap().to_owned()]);
    assert_eq!((plate_count(&a), photos(&a)), (1, 0));
    assert_eq!(fs::read(&path).unwrap(), name(1).as_bytes());
}

// ---------------------------------------------------------------- C5: the current wide plate

#[test]
fn sc1_c5a_the_newest_wide_plate_is_the_sets_and_the_older_is_superseded() {
    let (a, s) = untemplated();
    plate_by_watcher(&a, s, 1);
    a.clock.advance(60_000);
    let second_at = a.clock.now_ms();
    plate_by_watcher(&a, s, 2);
    let rows = plate_rows(&a);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].set_id, rows[1].set_id);
    assert_eq!(rows[0].superseded_by, Some(rows[1].id));
    assert_eq!(rows[1].superseded_by, None);
    assert_eq!(rows[1].captured_at, second_at);
    let view = studio(&a).get().unwrap();
    assert_eq!(view.set.id, rows[0].set_id);
    assert_eq!(view.wide_plate.state, WidePlateState::Present);
    assert_eq!(view.wide_plate.plate_id, Some(rows[1].id));
    assert_eq!(view.wide_plate.taken_at, Some(second_at));
    // L15: a second set and its plate, written by the test; activated by the command's service.
    let conn = db(&a);
    conn.execute(
        "INSERT INTO studio_sets(name,active,rev,created_at) VALUES ('Table',0,1,0)",
        [],
    )
    .unwrap();
    let set2 = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO plates(set_id,kind,file,raw_hash,captured_at) VALUES (?1,'wide','plates/x.arw','00',5)",
        params![set2],
    )
    .unwrap();
    let plate2 = conn.last_insert_rowid();
    let view = studio(&a).set_active(set2).unwrap();
    assert_eq!(view.set.id, set2);
    assert_eq!(view.wide_plate.plate_id, Some(plate2));
    assert_eq!(view.wide_plate.taken_at, Some(5));
    // Set 1's plates are untouched by set 2's.
    assert_eq!(plate_rows(&a)[1].superseded_by, None);
}

#[test]
fn sc1_c5b_the_app_writes_only_wide_plates_and_shot_is_reserved() {
    let (a, s) = untemplated();
    plate_by_watcher(&a, s, 1);
    plate_by_watcher(&a, s, 2);
    let rows = plate_rows(&a);
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| r.kind == "wide" && r.shot_key.is_none())
    );
    db(&a)
        .execute(
            "INSERT INTO plates(set_id,shot_key,kind,file,raw_hash,captured_at) VALUES (?1,'k','shot','plates/y.arw','00',1)",
            params![rows[0].set_id],
        )
        .unwrap();
    let refused = db(&a).execute(
        "INSERT INTO plates(set_id,kind,file,raw_hash,captured_at) VALUES (?1,'other','plates/z.arw','00',1)",
        params![rows[0].set_id],
    );
    assert!(refused.is_err());
}

/// `camera_deliveries` as migration 006 made it (its `outcome` CHECK without `plate`).
const DELIVERIES_006: &str = "CREATE TABLE camera_deliveries (
    id INTEGER PRIMARY KEY,
    exposure_id INTEGER,
    camera_filename TEXT NOT NULL,
    file_key TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    size INTEGER NOT NULL,
    via TEXT NOT NULL CHECK (via IN ('cable', 'wireless')),
    completed_at INTEGER NOT NULL,
    association TEXT NOT NULL CHECK (association IN ('filename', 'stem', 'fifo', 'none')),
    outcome TEXT NOT NULL CHECK (outcome IN ('photo', 'duplicate', 'renamed_photo')),
    session_id INTEGER,
    written_path TEXT NOT NULL,
    final_path TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('pending', 'done')),
    created_at INTEGER NOT NULL
)";
const INDEXES: [&str; 6] = [
    "camera_deliveries_file_key",
    "camera_deliveries_final_path",
    "camera_deliveries_written_path",
    "camera_deliveries_exposure",
    "camera_deliveries_session",
    "camera_deliveries_state_completed",
];
fn deliveries_dump(conn: &Connection) -> Vec<Vec<Value>> {
    let mut statement = conn
        .prepare("SELECT id,exposure_id,camera_filename,file_key,sha256,size,via,completed_at,association,outcome,session_id,written_path,final_path,state,created_at FROM camera_deliveries ORDER BY id")
        .unwrap();
    statement
        .query_map([], |r| {
            Ok((0..15)
                .map(|i| match r.get_ref(i).unwrap() {
                    rusqlite::types::ValueRef::Null => Value::Null,
                    rusqlite::types::ValueRef::Integer(n) => json!(n),
                    rusqlite::types::ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                    other => panic!("{other:?}"),
                })
                .collect())
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
fn schema(conn: &Connection) -> Vec<(String, Option<String>)> {
    let mut statement = conn
        .prepare(
            "SELECT name,sql FROM sqlite_master WHERE tbl_name='camera_deliveries' ORDER BY name",
        )
        .unwrap();
    statement
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn sc1_c5c_the_outcome_check_is_widened_keeping_rows_and_indexes() {
    let mut a = TestApp::with_camera().unwrap();
    {
        // The table back at the 006 shape (its indexes as the migrations made them), with a row
        // of each outcome.
        let conn = db(&a);
        let indexes: Vec<String> = {
            let mut statement = conn
                .prepare("SELECT sql FROM sqlite_master WHERE type='index' AND tbl_name='camera_deliveries' AND sql IS NOT NULL")
                .unwrap();
            statement
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect()
        };
        assert_eq!(indexes.len(), 6);
        conn.execute_batch("DROP TABLE camera_deliveries").unwrap();
        conn.execute_batch(DELIVERIES_006).unwrap();
        for sql in &indexes {
            conn.execute_batch(sql).unwrap();
        }
        for (i, outcome) in ["photo", "duplicate", "renamed_photo"].iter().enumerate() {
            conn.execute(
                "INSERT INTO camera_deliveries(exposure_id,camera_filename,file_key,sha256,size,via,completed_at,association,outcome,session_id,written_path,final_path,state,created_at) VALUES (?1,?2,?3,'ab',?4,'wireless',?5,'fifo',?6,?7,?8,?9,'done',?10)",
                params![
                    if i == 1 { None } else { Some(i as i64 + 10) },
                    format!("DSC{i}.ARW"),
                    format!("key{i}"),
                    100 + i as i64,
                    1_000 + i as i64,
                    outcome,
                    if i == 2 { None } else { Some(2_i64) },
                    format!("/w/{i}"),
                    format!("/f/{i}"),
                    2_000 + i as i64,
                ],
            )
            .unwrap();
        }
        let refused = conn.execute(
            "INSERT INTO camera_deliveries(camera_filename,file_key,sha256,size,via,completed_at,association,outcome,written_path,final_path,state,created_at) VALUES ('x','k','ab',1,'cable',1,'none','plate','/w','/f','done',1)",
            [],
        );
        assert!(refused.is_err(), "the 006 shape refuses `plate`");
    }
    let rows = deliveries_dump(&db(&a));
    a.kill_and_restart().unwrap();
    let conn = db(&a);
    assert_eq!(deliveries_dump(&conn), rows);
    let after = schema(&conn);
    let names: Vec<&str> = after
        .iter()
        .filter(|(_, sql)| sql.is_some())
        .map(|(name, _)| name.as_str())
        .collect();
    for index in INDEXES {
        assert!(names.contains(&index), "{index} in {names:?}");
    }
    conn.execute(
        "INSERT INTO camera_deliveries(camera_filename,file_key,sha256,size,via,completed_at,association,outcome,written_path,final_path,state,created_at) VALUES ('x','k','ab',1,'cable',1,'none','plate','/w','/f','done',1)",
        [],
    )
    .unwrap();
    drop(conn);
    a.kill_and_restart().unwrap();
    assert_eq!(schema(&db(&a)), after);
}

// ---------------------------------------------------------------- C6: an ended arm takes nothing

#[test]
fn sc1_c6a_after_ten_minutes_the_exposure_is_a_photo() {
    let (a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    a.clock.advance(PLATE_ARM_MS);
    let exposure = expose(&a, 1);
    let path = file(&a, 1);
    take(&a, &path);
    assert_eq!(kind(&a, exposure), None);
    assert_eq!((photos(&a), plate_count(&a)), (1, 0));
    assert_eq!(outcome(&a, &path), "photo");
}

#[test]
fn sc1_c6b_after_cancel_the_exposure_is_a_photo() {
    let (a, s) = untemplated();
    studio(&a).arm(s).unwrap();
    studio(&a).cancel().unwrap();
    let exposure = expose(&a, 1);
    let path = file(&a, 1);
    take(&a, &path);
    assert_eq!(kind(&a, exposure), None);
    assert_eq!((photos(&a), plate_count(&a)), (1, 0));
}

// ---------------------------------------------------------------- C7: the phone

struct Resp {
    status: u16,
    body: Value,
}
fn send(method: &str, url: &str, bearer: Option<&str>, body: Option<Value>) -> Resp {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let client = reqwest::Client::new();
            let mut request = match method {
                "POST" => client.post(url),
                _ => client.get(url),
            };
            if let Some(token) = bearer {
                request = request.bearer_auth(token);
            }
            if let Some(body) = body {
                request = request.json(&body);
            }
            let response = request.send().await.unwrap();
            let status = response.status().as_u16();
            let bytes = response.bytes().await.unwrap();
            Resp {
                status,
                body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            }
        })
}

#[test]
fn sc1_c7a_the_phone_arms_the_same_wide_plate() {
    let (a, s) = untemplated();
    // SC10 (C4(b)): the feed carries the wide plate only for a native session.
    a.app
        .develop_service
        .set_session_source(s, DevelopSource::Native)
        .unwrap();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let url = |path: &str| phone.url(&format!("/api/phone/v1{path}"));
    let feed = send("GET", &url("/session"), Some(&token), None);
    assert_eq!(feed.status, 200);
    assert_eq!(
        feed.body["session"]["wide_plate"],
        json!({"state": "missing", "taken_at": null, "armed": false})
    );
    let refused = send(
        "POST",
        &url("/plates/arm"),
        None,
        Some(json!({"session_id": s})),
    );
    assert_eq!(refused.status, 401);
    assert_eq!(a.app.store.plate_arm_open().unwrap(), None);
    let armed = send(
        "POST",
        &url("/plates/arm"),
        Some(&token),
        Some(json!({"session_id": s})),
    );
    assert_eq!(armed.status, 200, "{}", armed.body);
    let arm = a.app.store.plate_arm_open().unwrap().unwrap();
    assert_eq!(arm.session_id, s);
    let view = studio(&a).get().unwrap();
    assert_eq!((view.armed, view.armed_session_id), (true, Some(s)));
    assert_eq!(view.set.id, arm.set_id);
    let feed = send("GET", &url("/session"), Some(&token), None);
    assert_eq!(feed.body["session"]["wide_plate"]["armed"], json!(true));
    let hello = send("GET", &url("/hello"), Some(&token), None);
    let features = hello.body["features"].as_array().unwrap();
    assert_eq!(features.last(), Some(&json!("plates")));
    let cancelled = send("POST", &url("/plates/cancel"), Some(&token), None);
    assert_eq!(cancelled.status, 200, "{}", cancelled.body);
    assert_eq!(a.app.store.plate_arm_open().unwrap(), None);
    let feed = send("GET", &url("/session"), Some(&token), None);
    assert_eq!(feed.body["session"]["wide_plate"]["armed"], json!(false));
}

// ---------------------------------------------------------------- SC10 C4(b): native only

/// SC10·C4(b) (`plans/SC10_plates_on_phone.md`, orchestrator note): the phone's feed carries
/// `wide_plate` only for a session that develops natively; a Capture One session's has no
/// `wide_plate` key at all (the phone then shows no wide-plate row).
#[test]
fn sc10_c4b_the_feed_carries_the_wide_plate_only_for_a_native_session() {
    let (a, s) = untemplated();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let url = phone.url("/api/phone/v1/session");
    let feed = send("GET", &url, Some(&token), None);
    assert_eq!(feed.status, 200);
    assert_eq!(feed.body["session"]["id"], json!(s));
    let session = feed.body["session"].as_object().unwrap();
    assert!(
        !session.contains_key("wide_plate"),
        "a Capture One session's feed has no wide_plate: {}",
        feed.body
    );
    a.app
        .develop_service
        .set_session_source(s, DevelopSource::Native)
        .unwrap();
    let feed = send("GET", &url, Some(&token), None);
    assert_eq!(feed.status, 200);
    assert_eq!(feed.body["session"]["id"], json!(s));
    assert_eq!(
        feed.body["session"]["wide_plate"],
        json!({"state": "missing", "taken_at": null, "armed": false})
    );
}
