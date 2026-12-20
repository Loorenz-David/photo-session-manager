//! NE4 (book `10K` migration step 1; `10M` MC-ND10 §1, §2, §4, MC-ND9 §4, MC-ND15 §3; master plan
//! PC-1, PC-2): every photo has a develop row, and a native preview with its thumbnail is made
//! in the background beside Capture One's, named by the photo row and its render key. Capture
//! One's preview, master and outputs are untouched. On `TestApp` with the fake engine.
use psm_core::{
    Error,
    domain::{
        develop::{DevelopSource, PhotoDevelop, PinState, RecipeLayers},
        photo::{Classification, NewPhoto, Photo, PhotoSource},
    },
    events::AppEvent,
    mechanisms::{arrival::path_key, canon::canon, hash::sha256_file},
    ports::{clock::Clock, develop::DevelopStore, images::uid12},
    services::looks::LooksService,
};
use psm_integrations::PreparedSettings;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

fn app() -> TestApp {
    TestApp::with_fake_document().unwrap()
}

fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "object", None)
        .unwrap()
        .1
        .session
        .id
}

/// A 1000 × 800 synthetic RAW: grey with a red field.
fn scene() -> SyntheticScene {
    SyntheticScene::new(1000, 800).with_field(100, 100, 300, 200, [200, 40, 40])
}

/// Writes the scene into the session's capture folder (known to the fake Capture One as variant
/// `<name>`) and lets the watcher report it; nothing is accepted yet.
fn place(a: &TestApp, sku: &str, name: &str) -> PathBuf {
    let path = scene().write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    path
}

/// The scene arrives in the session's capture folder and one `tick` serves what follows.
fn shoot(a: &TestApp, sku: &str, name: &str) -> Photo {
    let path = place(a, sku, name);
    a.tick(1000).unwrap();
    photo_of(a, &path)
}

fn photo_of(a: &TestApp, path: &Path) -> Photo {
    let id: i64 = db(a)
        .query_row(
            "SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1",
            [canon(path).unwrap()],
            |r| r.get(0),
        )
        .unwrap();
    a.store().photo(id).unwrap()
}

fn row(a: &TestApp, photo_id: i64) -> PhotoDevelop {
    a.app.develop_service.get(photo_id).unwrap()
}

fn previews_dir(a: &TestApp, raw: &str) -> PathBuf {
    let key = path_key(raw);
    a.app.paths.root.join("previews").join(&key[..2]).join(key)
}

/// The `native-*` files beside the photo's Capture One previews, sorted.
fn native_files(a: &TestApp, raw: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(previews_dir(a, raw)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("native-"))
        .collect();
    names.sort();
    names
}

/// `[preview, thumbnail]` names the row's render key gives the photo (MC-ND10 §2).
fn expected_names(photo: &Photo, row: &PhotoDevelop) -> [String; 2] {
    let render12 = &row.render_key.as_deref().unwrap()[..12];
    let uid = uid12(&photo.uid);
    [
        format!("native-{uid}-{render12}.jpg"),
        format!("native-{uid}-{render12}-thumb.jpg"),
    ]
}

/// `(target, status, attempts, payload)` of every `develop_native` row, in order.
fn develop_jobs(a: &TestApp) -> Vec<(String, String, i64, Value)> {
    let conn = db(a);
    let mut stmt = conn
        .prepare("SELECT target,status,attempts,payload FROM jobs WHERE kind='develop_native' ORDER BY id")
        .unwrap();
    stmt.query_map([], |r| {
        Ok((
            r.get(0)?,
            r.get(1)?,
            r.get(2)?,
            serde_json::from_str(&r.get::<_, String>(3)?).unwrap(),
        ))
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

fn develop_changed(a: &TestApp, id: i64) -> usize {
    a.events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|e| matches!(e, AppEvent::DevelopChanged { photo_id } if *photo_id == id))
        .count()
}

fn exposure(value: i64) -> RecipeLayers {
    let mut layers = RecipeLayers::default();
    layers.global.insert("exposure".into(), json!(value));
    layers
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

/// Capture One renders the waiting previews; the app takes them in.
fn capture_one_previews(a: &TestApp) {
    a.complete_all_renders().unwrap();
    a.tick(0).unwrap();
}

/// A path of `a` with its own root and the RAW's path key replaced, so two apps compare.
fn relative(a: &TestApp, raw: &str, text: &str) -> String {
    let root = a.dir.path().to_string_lossy().into_owned();
    let real = fs::canonicalize(a.dir.path())
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let key = path_key(raw);
    text.replace(&real, "<root>")
        .replace(&root, "<root>")
        .replace(&format!("{}/{key}", &key[..2]), "<pk2>/<pk>")
        .replace(&key, "<pk>")
}

#[test]
fn ne4_c1a_arrival_writes_the_row_in_its_transaction() {
    let a = app();
    session(&a, "K1");
    // A failed arrival leaves neither row.
    db(&a)
        .execute_batch(
            "CREATE TRIGGER ne4_refuse BEFORE INSERT ON photo_develop BEGIN SELECT RAISE(ABORT,'refused'); END;",
        )
        .unwrap();
    let refused = place(&a, "K1", "A");
    a.clock.advance(1000);
    assert!(a.app.arrival.tick().is_err());
    let photos: i64 = db(&a)
        .query_row(
            "SELECT COUNT(*) FROM photos WHERE raw_path=?1",
            [canon(&refused).unwrap()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(photos, 0);
    let rows: i64 = db(&a)
        .query_row("SELECT COUNT(*) FROM photo_develop", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 0);
    // Without the fault: one row, Capture One's, following, not by hand.
    db(&a).execute_batch("DROP TRIGGER ne4_refuse;").unwrap();
    let photo = shoot(&a, "K1", "B");
    let stored: Vec<(i64, String, String, i64)> = db(&a)
        .prepare("SELECT photo_id,source,pin_state,by_hand FROM photo_develop")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        stored,
        [(photo.id, "capture_one".into(), "following".into(), 0)]
    );
}

#[test]
fn ne4_c1b_older_photos_get_their_row_on_first_read() {
    let a = app();
    let s = session(&a, "K1");
    let published = a.add_photo(s, "P.ARW").unwrap();
    let other = a.add_photo(s, "Q.ARW").unwrap();
    let conn = db(&a);
    // Photos made before NE4: no develop row.
    conn.execute("DELETE FROM photo_develop", []).unwrap();
    conn.execute(
        "INSERT INTO publish_runs(integration,created_at,confirmed_at,confirmed_summary) VALUES ('shopify',1,1,'run')",
        [],
    )
    .unwrap();
    let run = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO publish_items(run_id,session_id,create_item,step,frozen_main,frozen_condition) VALUES (?1,?2,1,'done',?3,'[]')",
        rusqlite::params![run, s, format!("[{}]", published.id)],
    )
    .unwrap();
    let first = row(&a, published.id);
    let second = row(&a, other.id);
    assert_eq!(
        (first.pin_state, first.source),
        (PinState::Pinned, DevelopSource::CaptureOne)
    );
    assert_eq!(
        (second.pin_state, second.source),
        (PinState::Following, DevelopSource::CaptureOne)
    );
}

#[test]
fn ne4_c2a_native_preview_and_thumbnail_named_by_row_and_render_key() {
    let a = app();
    session(&a, "K1");
    let photo = shoot(&a, "K1", "A");
    let r = row(&a, photo.id);
    let [preview, thumbnail] = expected_names(&photo, &r);
    let dir = previews_dir(&a, &photo.raw_path);
    let mut expected = vec![preview.clone(), thumbnail.clone()];
    expected.sort();
    assert_eq!(native_files(&a, &photo.raw_path), expected);
    assert_eq!(
        r.preview_path.as_deref(),
        Some(dir.join(&preview).to_string_lossy().as_ref())
    );
    assert_eq!(
        r.thumbnail_path.as_deref(),
        Some(dir.join(&thumbnail).to_string_lossy().as_ref())
    );
    assert_eq!(r.adjusted_gen, 1);
    assert_eq!(r.rendered_gen, r.adjusted_gen);
    assert_eq!(develop_changed(&a, photo.id), 1);
    let jobs = develop_jobs(&a);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].0, photo.id.to_string());
    assert_eq!(jobs[0].1, "done");
    assert_eq!(jobs[0].3["lane_purpose"], "background");
}

#[test]
fn ne4_c2b_switch_off_no_file_no_job_no_engine_call() {
    let mut a = app();
    a.settings_set(&json!({"development": {"shadow_previews": false}}))
        .unwrap();
    session(&a, "K1");
    let photo = shoot(&a, "K1", "A");
    a.tick(1000).unwrap();
    assert!(native_files(&a, &photo.raw_path).is_empty());
    assert!(develop_jobs(&a).is_empty());
    assert!(a.fake_engine.started().is_empty());
    assert!(a.fake_engine.calls().is_empty());
    assert!(a.app.store.photo_develop(photo.id).unwrap().is_some());
}

/// What a Capture One arrival leaves behind, comparable between two apps (NE4·C2(c)).
#[derive(Debug, PartialEq)]
struct CaptureOneTrace {
    ops: Vec<String>,
    adjusted_preview_path: Option<String>,
    raw_state: (i64, i64, i64),
    jobs: Vec<(String, String, i64, String, String)>,
}

fn capture_one_trace(a: &TestApp, photo: &Photo) -> CaptureOneTrace {
    let raw = &photo.raw_path;
    let conn = db(a);
    let raw_state = conn
        .query_row(
            "SELECT adjusted_gen,rendered_gen,retouch_gen FROM raw_state WHERE raw_path=?1",
            [raw],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    let jobs = conn
        .prepare("SELECT kind,status,attempts,payload,target FROM jobs WHERE kind NOT IN ('develop_native','analyse_native') ORDER BY id")
        .unwrap()
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .map(|(kind, status, attempts, payload, target)| {
            (
                kind,
                status,
                attempts,
                relative(a, raw, &payload),
                relative(a, raw, &target),
            )
        })
        .collect();
    CaptureOneTrace {
        ops: a
            .fake
            .state
            .lock()
            .unwrap()
            .ops
            .iter()
            .map(|op| relative(a, raw, op))
            .collect(),
        adjusted_preview_path: a
            .store()
            .photo(photo.id)
            .unwrap()
            .adjusted_preview_path
            .map(|path| relative(a, raw, &path)),
        raw_state,
        jobs,
    }
}

#[test]
fn ne4_c2c_capture_one_work_identical_with_shadow_previews_on_and_off() {
    let traces: Vec<CaptureOneTrace> = [true, false]
        .into_iter()
        .map(|on| {
            let mut a = app();
            a.settings_set(&json!({"development": {"shadow_previews": on}}))
                .unwrap();
            session(&a, "K1");
            let photo = shoot(&a, "K1", "A");
            capture_one_previews(&a);
            assert_eq!(
                native_files(&a, &photo.raw_path).len(),
                if on { 2 } else { 0 }
            );
            capture_one_trace(&a, &photo)
        })
        .collect();
    assert!(traces[0].adjusted_preview_path.is_some());
    assert!(!traces[0].ops.is_empty());
    assert_eq!(traces[0], traces[1]);
}

#[test]
fn ne4_c3a_two_rows_on_one_raw_have_their_own_files() {
    let a = app();
    session(&a, "K1");
    let target = session(&a, "K2");
    let original = shoot(&a, "K1", "A");
    a.review().copy_photos(&[original.id], target).unwrap();
    let copy_id: i64 = db(&a)
        .query_row("SELECT id FROM photos WHERE session_id=?1", [target], |r| {
            r.get(0)
        })
        .unwrap();
    LooksService::new(a.app.store.as_ref())
        .set_session_layer(target, &exposure(50), a.clock.now_ms())
        .unwrap();
    a.app.develop_service.resolve(original.id).unwrap();
    a.app.develop_service.resolve(copy_id).unwrap();
    a.tick(0).unwrap();
    let copy = a.store().photo(copy_id).unwrap();
    let (first, second) = (row(&a, original.id), row(&a, copy_id));
    let first_names = expected_names(&original, &first);
    let second_names = expected_names(&copy, &second);
    assert_ne!(first.preview_path, second.preview_path);
    assert_ne!(first.render_key, second.render_key);
    assert!(first_names[0].starts_with(&format!("native-{}-", uid12(&original.uid))));
    assert!(second_names[0].starts_with(&format!("native-{}-", uid12(&copy.uid))));
    assert!(
        first
            .preview_path
            .as_deref()
            .unwrap()
            .ends_with(&first_names[0])
    );
    assert!(
        second
            .preview_path
            .as_deref()
            .unwrap()
            .ends_with(&second_names[0])
    );
    for path in [&first.preview_path, &second.preview_path] {
        assert!(Path::new(path.as_deref().unwrap()).is_file());
    }
}

#[test]
fn ne4_c4a_session_layer_change_renders_a_new_file_old_gone_after_commit() {
    let a = app();
    let s = session(&a, "K1");
    let photo = shoot(&a, "K1", "A");
    let old = row(&a, photo.id);
    let old_preview = old.preview_path.clone().unwrap();
    LooksService::new(a.app.store.as_ref())
        .set_session_layer(s, &exposure(30), a.clock.now_ms())
        .unwrap();
    a.fake_engine.hold();
    a.app.develop.start_lane();
    let resolved = a.app.develop_service.resolve(photo.id).unwrap();
    assert_eq!(resolved.adjusted_gen, 2);
    wait_until("the new render in flight", || {
        a.fake_engine.started().len() == 2
    });
    // While the render is held: the old file and its path stand.
    assert!(Path::new(&old_preview).is_file());
    assert_eq!(row(&a, photo.id).preview_path, Some(old_preview.clone()));
    a.fake_engine.release();
    wait_until("the new preview committed", || {
        row(&a, photo.id).preview_path.as_deref() != Some(old_preview.as_str())
    });
    let new = row(&a, photo.id);
    let [preview, _] = expected_names(&photo, &new);
    assert!(new.preview_path.as_deref().unwrap().ends_with(&preview));
    assert!(Path::new(new.preview_path.as_deref().unwrap()).is_file());
    assert_ne!(
        &new.render_key.as_deref().unwrap()[..12],
        &old.render_key.as_deref().unwrap()[..12]
    );
    assert!(!Path::new(&old_preview).exists());
    assert!(!Path::new(old.thumbnail_path.as_deref().unwrap()).exists());
    assert_eq!(new.adjusted_gen, 2);
    assert_eq!(new.rendered_gen, 2);
}

#[test]
fn ne4_c4b_resolve_with_nothing_changed_moves_nothing() {
    let a = app();
    session(&a, "K1");
    let photo = shoot(&a, "K1", "A");
    let before = row(&a, photo.id);
    let (calls, jobs) = (a.fake_engine.calls().len(), develop_jobs(&a).len());
    let after = a.app.develop_service.resolve(photo.id).unwrap();
    a.tick(0).unwrap();
    assert_eq!(after.resolved_hash, before.resolved_hash);
    assert_eq!(after.render_key, before.render_key);
    assert_eq!(after.adjusted_gen, before.adjusted_gen);
    assert_eq!(develop_jobs(&a).len(), jobs);
    assert_eq!(a.fake_engine.calls().len(), calls);
}

/// A scene RAW with its hash, known to the fake Capture One, classified main (as P09's photos).
fn export_photo(a: &TestApp, session_id: i64, name: &str) -> Photo {
    let raw = scene()
        .write(&a.dir.path().join("Capture/raws"), name)
        .unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.review().classify(photo.id, Classification::Main).unwrap();
    photo
}

/// Exported file name → bytes.
fn exported(a: &TestApp) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(a.export_root().join("K"))
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&path).unwrap(),
            )
        })
        .collect()
}

#[test]
fn ne4_c5a_export_byte_equal_with_and_without_shadow_previews() {
    let exports: Vec<BTreeMap<String, Vec<u8>>> = [true, false]
        .into_iter()
        .map(|on| {
            let mut a = app();
            a.settings_set(&json!({"development": {"shadow_previews": on}}))
                .unwrap();
            let s = a
                .items()
                .create_local("K", "Oak", "Sideboard", None)
                .unwrap()
                .1
                .session
                .id;
            let photos = [export_photo(&a, s, "a"), export_photo(&a, s, "b")];
            for photo in &photos {
                a.app.develop_service.resolve(photo.id).unwrap();
            }
            a.tick(0).unwrap();
            for photo in &photos {
                assert_eq!(
                    native_files(&a, &photo.raw_path).len(),
                    if on { 2 } else { 0 }
                );
            }
            a.app.export.run(s).unwrap();
            a.complete_all_renders().unwrap();
            a.tick(0).unwrap();
            exported(&a)
        })
        .collect();
    assert!(exports[0].keys().any(|name| name.ends_with(".jpg")));
    assert_eq!(exports[0], exports[1]);
}

#[test]
fn ne4_c6a_queued_row_runs_once_after_a_kill() {
    let mut a = app();
    session(&a, "K1");
    let path = place(&a, "K1", "A");
    a.clock.advance(1000);
    a.app.arrival.tick().unwrap();
    let photo = photo_of(&a, &path);
    assert_eq!(develop_jobs(&a).len(), 1);
    assert_eq!(develop_jobs(&a)[0].1, "queued");
    a.kill_and_restart().unwrap();
    a.tick(0).unwrap();
    a.tick(0).unwrap();
    assert_eq!(a.fake_engine.calls().len(), 1);
    let jobs = develop_jobs(&a);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].1, "done");
    let previews: Vec<String> = native_files(&a, &photo.raw_path)
        .into_iter()
        .filter(|name| !name.ends_with("-thumb.jpg"))
        .collect();
    assert_eq!(
        previews,
        [expected_names(&photo, &row(&a, photo.id))[0].clone()]
    );
}

#[test]
fn ne4_c6b_engine_failure_retried_capture_one_flow_unaffected() {
    let traces: Vec<(Option<String>, i64)> = [true, false]
        .into_iter()
        .map(|on| {
            let mut a = app();
            a.settings_set(&json!({"development": {"shadow_previews": on}}))
                .unwrap();
            session(&a, "K1");
            a.fake_engine
                .fail_next(Error::InvalidData("the engine failed once".into()));
            let photo = shoot(&a, "K1", "A");
            if on {
                assert!(native_files(&a, &photo.raw_path).is_empty());
                let jobs = develop_jobs(&a);
                assert_eq!((jobs[0].1.as_str(), jobs[0].2), ("queued", 1));
            }
            capture_one_previews(&a);
            let trace = capture_one_trace(&a, &photo);
            a.tick(1000).unwrap();
            if on {
                assert_eq!(native_files(&a, &photo.raw_path).len(), 2);
                assert_eq!(develop_jobs(&a)[0].1, "done");
            }
            (trace.adjusted_preview_path, trace.raw_state.1)
        })
        .collect();
    assert!(traces[0].0.is_some());
    assert_eq!(traces[0], traces[1]);
}

#[test]
fn ne4_c7a_missing_native_preview_queued_again_at_start() {
    let mut a = app();
    session(&a, "K1");
    let photo = shoot(&a, "K1", "A");
    let before = row(&a, photo.id);
    let preview = before.preview_path.clone().unwrap();
    fs::remove_file(&preview).unwrap();
    a.restart_with_startup().unwrap();
    wait_until("the preview made again", || Path::new(&preview).is_file());
    wait_until("the row done", || {
        develop_jobs(&a).iter().all(|job| job.1 == "done")
    });
    let jobs = develop_jobs(&a);
    assert_eq!(jobs.len(), 2);
    assert_eq!(row(&a, photo.id).preview_path, Some(preview));
}

#[test]
fn ne4_c8a_switch_saved_without_rebuild_stops_new_jobs() {
    let mut a = app();
    let prepared = a
        .app
        .settings_set_context()
        .prepare(&json!({"development": {"shadow_previews": false}}))
        .unwrap();
    assert!(matches!(prepared, PreparedSettings::Simple(_)));
    a.app.apply_settings(prepared).unwrap();
    session(&a, "K1");
    shoot(&a, "K1", "A");
    assert!(develop_jobs(&a).is_empty());
}
