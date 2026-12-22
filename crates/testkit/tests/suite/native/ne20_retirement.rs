//! NE20 (book `10K` §Migration step 5, M-ND7; `10M` MC-ND14 §1, §3, §5, §6; master plan PC-8):
//! Capture One leaves the default path. One behaviour test per criterion row, on `TestApp`:
//! `TestApp::without_editing()` is a fresh native install with Capture One absent (the scripting
//! fake fails every call and records it; no Capture One document folder; the direct camera; the
//! fake shop), and the legacy constructors run Capture One as the source (plan A1). Outcomes: the
//! provider's recorded operations, stored rows, files on disk, the Health report, the settings
//! file and `settings_set`'s answers. `editing_needed`'s unit rows and `capture_roots`' list are
//! unit tests in `crates/core/src/services/{develop.rs, arrival.rs}`.
use crate::h3_bring_back::register_pictures;
use crate::p62_retention_after_publish::clear_all;
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        composition::{CompositionKind, CompositionValues, Flip, Orientation, Rect, Shape},
        develop::DevelopSource,
        photo::{Classification as C, Photo},
        publish::DefinitionLink,
        session::PublishStep,
    },
    error::{CAPTURE_ROOT_IN_DATA, CAPTURE_ROOT_NOT_WRITABLE},
    mechanisms::{canon::canon, hash::sha256_file},
    ports::{camera::CaptureSink, clock::Clock, commerce::CommerceAdapter},
    services::{
        attributes::AttributesService, develop::DevelopService, health::is_capture_one_code,
    },
};
use psm_testkit::{ConfirmAsShown, TestApp, fake_develop::SyntheticScene};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

const NOW_MS: i64 = 1_762_250_400_000; // 2025-11-04T10:00:00Z
const DAY: i64 = 86_400_000;
const RED: [u8; 3] = [230, 20, 20];

// ---------------------------------------------------------------------------------------------
// helpers

/// The fresh native install of plan A10, with the shop's condition-photos field known.
fn native_install() -> TestApp {
    let a = TestApp::without_editing().unwrap();
    a.clock.advance(NOW_MS);
    condition_field(&a);
    a
}

/// The shop's condition-photos field (`custom.damage_report`, a file list), as P62's fixture.
fn condition_field(a: &TestApp) {
    let def = Definition {
        integration: "shopify".into(),
        key: "custom.damage_report".into(),
        label: "Damage report".into(),
        core_type: CoreType::MediaList,
        choices: Vec::new(),
        validations: json!({}),
        group: AttributeGroup::Condition,
        description: None,
        writable: true,
    };
    a.fake_shop().state.lock().unwrap().definitions = vec![(
        def,
        DefinitionLink {
            platform_type: "list.file_reference".into(),
            platform_meta: json!({}),
        },
    )];
    AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
        .refresh_schema(a.fake_shop())
        .unwrap();
}

fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

fn ops(a: &TestApp) -> Vec<String> {
    a.fake.state.lock().unwrap().ops.clone()
}

fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Sideboard", None)
        .unwrap()
        .1
        .session
        .id
}

fn folder_key(a: &TestApp, s: i64) -> String {
    let item = a.store().session(s).unwrap().session.item_id.unwrap();
    a.store().item(item).unwrap().folder_key
}

fn photo_of(a: &TestApp, raw: &str) -> Option<Photo> {
    let id: Option<i64> = db(a)
        .query_row(
            "SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1",
            [raw],
            |r| r.get(0),
        )
        .ok();
    id.map(|id| a.store().photo(id).unwrap())
}

fn scene(n: u32) -> SyntheticScene {
    SyntheticScene::new(600, 400).with_field(40 + 20 * n, 50, 200, 100, RED)
}

/// A camera delivery through the direct camera's ledger: the RAW is staged under the capture
/// root's `.incoming` and filed by the ledger; returns its final path (not taken in yet).
fn file_delivery(a: &TestApp, name: &str, n: u32) -> String {
    let incoming = a.capture_root().join(".incoming");
    fs::create_dir_all(&incoming).unwrap();
    let staged = scene(n)
        .write(&incoming, &format!("{name}-staged"))
        .unwrap();
    let size = fs::metadata(&staged).unwrap().len();
    a.ledger()
        .delivery(psm_core::domain::camera::Delivery {
            camera_filename: format!("{name}.ARW"),
            written_path: staged.clone(),
            sha256: sha256_file(&staged).unwrap(),
            size,
            via: psm_core::domain::camera::Link::Wireless,
            completed_at: a.clock.now_ms(),
        })
        .unwrap();
    a.ledger()
        .deliveries()
        .unwrap()
        .last()
        .expect("delivery recorded")
        .final_path
        .clone()
}

/// `tick` until `done` (the app's own threads run beside the test with `without_editing`).
fn until(a: &TestApp, what: &str, done: impl Fn(&TestApp) -> bool) {
    for _ in 0..600 {
        if done(a) {
            return;
        }
        a.tick(250).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("timed out waiting for {what}");
}

/// A camera arrival taken into the photo list, with its native preview made.
fn shoot(a: &TestApp, name: &str, n: u32) -> Photo {
    let path = file_delivery(a, name, n);
    a.app.arrival.watcher_event(Path::new(&path)).unwrap();
    until(a, "the photo row", |a| photo_of(a, &path).is_some());
    let photo = photo_of(a, &path).unwrap();
    until(a, "the native preview", |a| {
        a.app
            .develop_service
            .get(photo.id)
            .unwrap()
            .preview_path
            .is_some_and(|p| Path::new(&p).is_file())
    });
    photo
}

fn left_square() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.0,
            y: 0.125,
            w: 0.5,
            h: 0.75,
        },
    }
}

fn product_media(a: &TestApp) -> usize {
    let product = a.fake_shop().state.lock().unwrap().products[0]
        .external_id
        .clone();
    a.fake_shop().item_get(&product).unwrap().media.len()
}

fn publish(a: &TestApp, s: i64) {
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(&[s], "Publish images")
        .unwrap();
    until(a, "the publish", |a| {
        a.store().latest_publish(s).unwrap().map(|l| l.step) == Some(PublishStep::Done)
    });
}

/// A Capture One-sourced photo of an older session, pinned (a confirmed publish holds it).
fn pinned_capture_one_photo(a: &TestApp, sku: &str) -> Photo {
    let s = session(a, sku);
    a.store()
        .transaction(&mut |tx| tx.set_session_development_source(s, DevelopSource::CaptureOne))
        .unwrap();
    let photo = a.add_photo(s, &format!("{sku}.ARW")).unwrap();
    assert_eq!(
        a.app.develop_service.get(photo.id).unwrap().source,
        DevelopSource::CaptureOne
    );
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, photo.id))
        .unwrap();
    photo
}

fn mirror_jobs(a: &TestApp) -> Vec<(String, i64)> {
    let conn = db(a);
    let mut stmt = conn
        .prepare("SELECT status, attempts FROM jobs WHERE kind='mirror_tag' ORDER BY id")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// M-ND7's run (plan C2(a), A5, A8): app start, a native session created and selected, three
/// camera arrivals, classified, one framed, exported, published to the fake shop, cleared and
/// brought back; beside it a pinned Capture One photo whose review changes; Health read twice.
fn m_nd7_run() -> (TestApp, i64) {
    let a = native_install();
    // App start: the open-time start-up work ran on its own thread; the same gate again.
    a.app.startup().unwrap();
    a.app.health_check().unwrap();
    let old = pinned_capture_one_photo(&a, "OLD");
    let s = session(&a, "K");
    a.sessions().activate(s).unwrap();
    let photos: Vec<Photo> = ["A", "B", "C"]
        .iter()
        .enumerate()
        .map(|(n, name)| shoot(&a, name, n as u32))
        .collect();
    a.review().classify(photos[2].id, C::Condition).unwrap();
    a.review().classify(photos[2].id, C::Main).unwrap();
    a.review().classify(old.id, C::Condition).unwrap();
    a.app.compositions.set(photos[0].id, left_square()).unwrap();
    a.app.export.run(s).unwrap();
    until(&a, "the export", |a| {
        a.export_root()
            .join(folder_key(a, s))
            .join(format!("{}_03_main.jpg", folder_key(a, s)))
            .is_file()
    });
    publish(&a, s);
    assert_eq!(product_media(&a), 3);
    // A bring back of the native item (plan A5): published, cleared, brought back.
    a.clock.advance(4 * DAY + 60_000);
    clear_all(&a);
    let item = a.store().session(s).unwrap().session.item_id.unwrap();
    assert!(a.store().item_retention(item).unwrap().cleared_at.is_some());
    register_pictures(&a, item);
    a.remote().bring_back(s).unwrap();
    until(&a, "the colour-tag jobs", |a| {
        mirror_jobs(a).iter().all(|(status, _)| status == "done")
    });
    a.app.health_check().unwrap();
    (a, s)
}

// ---------------------------------------------------------------------------------------------
// NE20·C1 row 4 at the store's reading (the unit rows are in `services/develop.rs`)

#[test]
fn ne20_c1d_only_pinned_capture_one_photos_keep_capture_one_out() {
    let a = native_install();
    let old = pinned_capture_one_photo(&a, "OLD");
    assert!(!a.app.develop_service.editing_needed());
    // The same photo unpinned again (following) brings Capture One back into the path.
    a.store()
        .transaction(&mut |tx| {
            let mut state = tx.photo_develop(old.id)?.unwrap().state();
            state.pin_state = psm_core::domain::develop::PinState::Following;
            tx.restore_photo_develop(old.id, &state)
        })
        .unwrap();
    assert!(a.app.develop_service.editing_needed());
}

// ---------------------------------------------------------------------------------------------
// NE20·C2 — M-ND7: a native studio from app start without the editing provider

#[test]
fn ne20_c2a_every_step_completes_and_the_provider_is_never_called_from_app_start() {
    let (a, s) = m_nd7_run();
    assert!(!a.app.editing_needed);
    assert_eq!(product_media(&a), 3);
    assert_eq!(
        a.store().latest_publish(s).unwrap().map(|l| l.step),
        Some(PublishStep::Done)
    );
    assert!(!a.store().photos_in_session(s).unwrap().is_empty());
    // The pinned Capture One photo's colour tag: done, not retried, no provider call.
    let jobs = mirror_jobs(&a);
    assert!(!jobs.is_empty());
    assert!(
        jobs.iter()
            .all(|(status, attempts)| status == "done" && *attempts <= 1)
    );
    assert_eq!(ops(&a), Vec::<String>::new());
}

#[test]
fn ne20_c2b_health_has_no_capture_one_entry() {
    let (a, _) = m_nd7_run();
    let report = a.app.health_check().unwrap();
    let capture_one: Vec<&str> = report
        .items
        .iter()
        .filter(|item| is_capture_one_code(&item.code))
        .map(|item| item.code.as_str())
        .collect();
    assert_eq!(capture_one, Vec::<&str>::new());
}

// ---------------------------------------------------------------------------------------------
// NE20·C-DEF — a fresh install reads native (N18)

#[test]
fn ne20_cdef_a_fresh_install_is_native_and_never_calls_the_provider() {
    let a = native_install();
    let file: Value =
        serde_json::from_str(&fs::read_to_string(a.app.paths.settings()).unwrap()).unwrap();
    assert!(file.get("development").is_none());
    assert_eq!(
        a.app.settings_get().unwrap()["development"]["source"],
        "native"
    );
    let s = session(&a, "K");
    a.sessions().activate(s).unwrap();
    let photo = shoot(&a, "A", 0);
    assert_eq!(
        a.app.develop_service.get(photo.id).unwrap().source,
        DevelopSource::Native
    );
    publish(&a, s);
    assert_eq!(product_media(&a), 1);
    assert_eq!(ops(&a), Vec::<String>::new());
}

// ---------------------------------------------------------------------------------------------
// NE20·C3 — capture roots as a list (MC-ND14 §6)

/// A folder outside the app's data directory (a `TestApp`'s data directory is its whole temp
/// folder), kept while the returned guard lives.
fn outside() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn ne20_c3a_a_native_sessions_folder_and_delivery_go_under_the_app_owned_root() {
    let mut a = native_install();
    let elsewhere = outside();
    let root = elsewhere.path().join("Capture");
    fs::create_dir_all(&root).unwrap();
    a.settings_set(&json!({"capture": {"root": root.to_string_lossy()}}))
        .unwrap();
    a.kill_and_restart().unwrap();
    let root = fs::canonicalize(&root).unwrap();
    let s = session(&a, "K");
    a.sessions().activate(s).unwrap();
    let folder = root.join(folder_key(&a, s));
    assert!(!folder.exists());
    let path = file_delivery(&a, "A", 0);
    assert!(folder.is_dir());
    assert_eq!(Path::new(&path).parent(), Some(folder.as_path()));
    a.take_in_photo(&path).unwrap();
    let photo = photo_of(&a, &path).expect("the photo row");
    assert_eq!(photo.session_id, s);
    assert_eq!(photo.raw_path, canon(Path::new(&path)).unwrap());
    assert!(Path::new(&photo.raw_path).starts_with(&root));
    assert_eq!(ops(&a), Vec::<String>::new());
}

/// Plan A6's fixture: a Capture One install (its root is the document's `Capture` folder, the
/// adapter's formula), one successful inspection, an older session `OLD` with one RAW there, then
/// native with the app-owned root `App Capture` (in `elsewhere`, a distinct path). Returns the old
/// photo, the two roots (canonical) and the RAW's hash; Capture One still records.
fn older_capture_one_session(
    a: &mut TestApp,
    elsewhere: &Path,
    pinned: bool,
) -> (Photo, PathBuf, PathBuf, String) {
    let c1_root = a.capture_root();
    a.app.startup().unwrap();
    let s = session(a, "OLD");
    let raw = scene(0)
        .write(&c1_root.join(folder_key(a, s)), "OLD_1")
        .unwrap();
    let hash = sha256_file(&raw).unwrap();
    a.watcher_event(&raw).unwrap();
    a.tick(1000).unwrap();
    let photo = photo_of(a, &canon(&raw).unwrap()).expect("the old photo");
    assert_eq!(photo.session_id, s);
    assert_eq!(
        a.app.develop_service.get(photo.id).unwrap().source,
        DevelopSource::CaptureOne
    );
    if pinned {
        a.store()
            .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, photo.id))
            .unwrap();
    }
    let app_root = elsewhere.join("App Capture");
    fs::create_dir_all(&app_root).unwrap();
    a.settings_set(&json!({
        "development": {"source": "native"},
        "capture": {"root": app_root.to_string_lossy()},
    }))
    .unwrap();
    (
        photo,
        fs::canonicalize(app_root).unwrap(),
        fs::canonicalize(c1_root).unwrap(),
        hash,
    )
}

#[test]
fn ne20_c3b_the_capture_one_root_stays_listed_and_scanned_without_the_provider() {
    let mut a = TestApp::with_fake_document().unwrap();
    let elsewhere = outside();
    let (old, app_root, c1_root, hash) = older_capture_one_session(&mut a, elsewhere.path(), true);
    a.fake.state.lock().unwrap().fail_all = true;
    a.kill_and_restart().unwrap();
    a.fake.state.lock().unwrap().ops.clear();
    assert!(!a.app.editing_needed);
    assert_eq!(
        a.app.arrival.capture_roots().unwrap(),
        vec![app_root, c1_root]
    );
    let count = |a: &TestApp| {
        db(a)
            .query_row("SELECT COUNT(*) FROM photos", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    let before = count(&a);
    a.app.arrival.scan().unwrap();
    a.tick(1000).unwrap();
    assert_eq!(count(&a), before);
    let view = a.sessions().view(old.session_id).unwrap();
    assert!(view.photos.iter().any(|p| p.id == old.id));
    let still = a.store().photo(old.id).unwrap();
    assert_eq!(still.raw_path, old.raw_path);
    assert_eq!(sha256_file(Path::new(&old.raw_path)).unwrap(), hash);
    assert_eq!(ops(&a), Vec::<String>::new());
}

#[test]
fn ne20_c3c_once_every_item_there_is_cleared_only_the_app_owned_root_is_listed() {
    let mut a = TestApp::with_fake_document().unwrap();
    let elsewhere = outside();
    let (old, app_root, _, _) = older_capture_one_session(&mut a, elsewhere.path(), true);
    let item = a
        .store()
        .session(old.session_id)
        .unwrap()
        .session
        .item_id
        .unwrap();
    db(&a)
        .execute(
            "INSERT INTO item_retention(item_id, keep_files, cleared_at) VALUES (?1, 0, ?2)",
            rusqlite::params![item, a.clock.now_ms()],
        )
        .unwrap();
    a.fake.state.lock().unwrap().fail_all = true;
    a.kill_and_restart().unwrap();
    assert_eq!(a.app.arrival.capture_roots().unwrap(), vec![app_root]);
}

#[test]
fn ne20_c3d_a_raw_dropped_into_the_capture_one_root_arrives_in_its_session_as_capture_one() {
    let mut a = TestApp::with_fake_document().unwrap();
    let elsewhere = outside();
    let (old, _, c1_root, _) = older_capture_one_session(&mut a, elsewhere.path(), true);
    a.kill_and_restart().unwrap();
    a.fake.state.lock().unwrap().ops.clear();
    let folder = c1_root.join(folder_key(&a, old.session_id));
    let raw = scene(1).write(&folder, "OLD_2").unwrap();
    a.watcher_event(&raw).unwrap();
    a.tick(1000).unwrap();
    let photo = photo_of(&a, &canon(&raw).unwrap()).expect("the new photo");
    assert_eq!(photo.session_id, old.session_id);
    assert_eq!(
        a.app.develop_service.get(photo.id).unwrap().source,
        DevelopSource::CaptureOne
    );
    // Capture One is needed again from now on, but its start-up waits for the next launch
    // (plan A12): no start-up call is recorded, not even by a Health read. (This fixture's camera
    // tethers through Capture One, so its status still reads the document: the camera family,
    // the plan's Tethering note; the start-up's ensure begins with `editor_info`.)
    assert!(a.app.develop_service.editing_needed());
    a.app.health_check().unwrap();
    let startup = [
        "editor_info",
        "launch",
        "set_captures:",
        "set_hook:",
        "get_hook:",
        "ensure_recipe:",
        "front:",
    ];
    let recorded = ops(&a);
    assert!(
        !recorded
            .iter()
            .any(|op| startup.iter().any(|s| op.starts_with(s))),
        "{recorded:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// NE20·C4 — no colour tag for a native photo (MC-ND14 §3)

#[test]
fn ne20_c4a_classifying_a_native_photo_calls_no_colour_tag() {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    let s = session(&a, "N");
    let raw = scene(0)
        .write(&a.capture_root().join(folder_key(&a, s)), "N_1")
        .unwrap();
    a.watcher_event(&raw).unwrap();
    a.tick(1000).unwrap();
    let photo = photo_of(&a, &canon(&raw).unwrap()).unwrap();
    assert!(a.app.develop_service.is_native(photo.id));
    a.fake.state.lock().unwrap().ops.clear();
    a.review().classify(photo.id, C::Condition).unwrap();
    for _ in 0..5 {
        a.tick(1100).unwrap();
    }
    let recorded = ops(&a);
    assert!(
        !recorded.iter().any(|op| op.contains("color_tag")),
        "{recorded:?}"
    );
    assert_eq!(mirror_jobs(&a), Vec::new());
}

// ---------------------------------------------------------------------------------------------
// NE20·C5 — Capture One as before while a photo needs it (MC-ND14 §4–§5)

#[test]
fn ne20_c5b_an_unpinned_capture_one_photo_keeps_the_editing_start_up_and_its_renders() {
    let mut a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "K");
    let raw = scene(0)
        .write(&a.capture_root().join(folder_key(&a, s)), "K_1")
        .unwrap();
    a.fake.add_image(&canon(&raw).unwrap(), &["K_1"], true);
    a.watcher_event(&raw).unwrap();
    a.tick(1000).unwrap();
    let photo = photo_of(&a, &canon(&raw).unwrap()).unwrap();
    a.settings_set(&json!({"development": {"source": "native"}}))
        .unwrap();
    a.fake.state.lock().unwrap().ops.clear();
    a.fake.state.lock().unwrap().issued.clear();
    a.restart_with_startup().unwrap();
    assert!(a.app.editing_needed);
    until(&a, "the editing start-up", |a| {
        ops(a).iter().any(|op| op == "document_info")
    });
    a.app.previews.request_initial(&photo.raw_path).unwrap();
    until(&a, "the render", |a| {
        !a.fake.state.lock().unwrap().issued.is_empty()
    });
    let report = a.app.health.report("", true, false);
    assert!(
        report
            .items
            .iter()
            .any(|item| is_capture_one_code(&item.code))
    );
}

// ---------------------------------------------------------------------------------------------
// NE20·C6(b) — the capture folder at `settings_set` (PC-8, plan A11)

#[test]
fn ne20_c6b_the_capture_folder_refused_inside_the_data_directory_or_unwritable() {
    let mut a = TestApp::new().unwrap();
    let saved_root = |a: &TestApp| -> Option<String> {
        let file: Value =
            serde_json::from_str(&fs::read_to_string(a.app.paths.settings()).unwrap()).unwrap();
        file.pointer("/capture/root")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let inside = a.app.paths.root.join("Capture");
    fs::create_dir_all(&inside).unwrap();
    let error = a
        .settings_set(&json!({"capture": {"root": inside.to_string_lossy()}}))
        .unwrap_err();
    assert_eq!(error.code(), "capture_root_refused");
    assert_eq!(error.to_string(), CAPTURE_ROOT_IN_DATA);
    assert_eq!(saved_root(&a), None);
    let elsewhere = outside();
    let locked = elsewhere.path().join("Locked");
    fs::create_dir_all(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let error = a
        .settings_set(&json!({"capture": {"root": locked.to_string_lossy()}}))
        .unwrap_err();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(error.code(), "capture_root_refused");
    assert_eq!(error.to_string(), CAPTURE_ROOT_NOT_WRITABLE);
    assert_eq!(saved_root(&a), None);
    let fine = elsewhere.path().join("Shots");
    fs::create_dir_all(&fine).unwrap();
    let shown = a
        .settings_set(&json!({"capture": {"root": fine.to_string_lossy()}}))
        .unwrap();
    assert_eq!(saved_root(&a).as_deref(), Some(fine.to_str().unwrap()));
    assert_eq!(
        shown["effective_capture_root"],
        fine.to_string_lossy().as_ref()
    );
    assert_eq!(fs::read_dir(&fine).unwrap().count(), 0);
}

// ---------------------------------------------------------------------------------------------
// NE20·C7 — an interrupted arrival completes after a restart, without the provider (H4)

#[test]
fn ne20_c7a_a_filed_delivery_is_taken_in_by_the_startup_scan_after_a_restart() {
    let mut a = native_install();
    // The fixture's own restart stops the app's threads, so the delivery stays not taken in.
    a.kill_and_restart().unwrap();
    let s = session(&a, "K");
    a.sessions().activate(s).unwrap();
    let path = file_delivery(&a, "A", 0);
    assert!(photo_of(&a, &path).is_none());
    a.kill_and_restart().unwrap();
    a.tick(1000).unwrap();
    let photo = photo_of(&a, &path).expect("taken in at the restart");
    assert_eq!(photo.session_id, s);
    assert_eq!(ops(&a), Vec::<String>::new());
}
