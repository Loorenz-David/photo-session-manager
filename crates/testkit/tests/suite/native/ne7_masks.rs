//! NE7: the analysis key owns one stored mask, and the lane passes that file to each render.
use psm_core::{
    domain::{
        develop::{LanePurpose, RecipeLayers, RenderPurpose, RenderSpec},
        photo::Photo,
    },
    mechanisms::{arrival::path_key, canon::canon},
    ports::{clock::Clock, develop::DevelopLane},
    services::looks::LooksService,
};
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use rusqlite::Connection;
use serde_json::json;
use std::{fs, path::PathBuf};

fn app() -> TestApp {
    TestApp::with_fake_document().unwrap()
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
fn look(a: &TestApp) -> i64 {
    let mut layers = RecipeLayers::default();
    layers.subject.insert("saturation".into(), json!(-100));
    LooksService::new(a.app.store.as_ref())
        .create("mask look", &layers, None, a.clock.now_ms())
        .unwrap()
        .id
}
fn photo(a: &mut TestApp, masked: bool) -> Photo {
    if masked {
        let id = look(a);
        a.settings_set(&json!({"development":{"main_look":id}}))
            .unwrap();
    }
    a.items()
        .create_local("NE7-MASK", "Mask", "object", None)
        .unwrap();
    let raw = SyntheticScene::new(80, 40)
        .with_field(10, 8, 40, 20, [200, 40, 40])
        .write(&a.capture_root().join("NE7-MASK"), "mask")
        .unwrap();
    let path = canon(&raw).unwrap();
    a.fake.add_image(&path, &["mask"], true);
    a.watcher_event(&raw).unwrap();
    a.tick(1000).unwrap();
    let id: i64 = db(a)
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [path], |r| {
            r.get(0)
        })
        .unwrap();
    a.store().photo(id).unwrap()
}
fn mask_path(a: &TestApp, p: &Photo, key: &str) -> PathBuf {
    let pk = path_key(&p.raw_path);
    a.app
        .paths
        .root
        .join("derived")
        .join(&pk[..2])
        .join(&pk)
        .join(format!("mask-subject-{}.png", &key[..12]))
}

#[test]
fn ne7_c5a_arrival_writes_one_sized_mask_named_by_analysis_key() {
    let mut a = app();
    let p = photo(&mut a, true);
    a.develop.drain().unwrap();
    let row = a.app.develop_service.get(p.id).unwrap();
    let key = row.analysis_key.unwrap();
    let path = mask_path(&a, &p, &key);
    assert!(path.is_file());
    let image = image::open(&path).unwrap().into_luma8();
    assert_eq!((image.width(), image.height()), (2560, 1280));
    assert_eq!(a.fake_analysis.calls(), 1);
    assert_eq!(
        fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter(|e| e
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("mask-subject-"))
            .count(),
        1
    );
}

#[test]
fn ne7_c5b_tonal_and_look_changes_keep_mask_bytes_and_key() {
    let mut a = app();
    let p = photo(&mut a, true);
    a.develop.drain().unwrap();
    let first = a.app.develop_service.get(p.id).unwrap();
    let key = first.analysis_key.unwrap();
    let path = mask_path(&a, &p, &key);
    let bytes = fs::read(&path).unwrap();
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let mut session = RecipeLayers::default();
    session.global.insert("exposure".into(), json!(20));
    a.app
        .develop_service
        .set_session_layer(p.session_id, &session)
        .unwrap();
    let id = first.look_id.unwrap();
    let mut layers = RecipeLayers::default();
    layers.subject.insert("saturation".into(), json!(-50));
    a.app.develop_service.save_look(id, &layers, None).unwrap();
    a.develop.drain().unwrap();
    assert_eq!(
        a.app
            .develop_service
            .get(p.id)
            .unwrap()
            .analysis_key
            .as_deref(),
        Some(key.as_str())
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
    assert_eq!(a.fake_analysis.calls(), 1);
}

#[test]
fn ne7_c5c_preview_and_output_use_identical_stored_mask() {
    let mut a = app();
    let p = photo(&mut a, true);
    a.develop.drain().unwrap();
    let row = a.app.develop_service.get(p.id).unwrap();
    let key = row.analysis_key.unwrap();
    let stored = image::open(mask_path(&a, &p, &key))
        .unwrap()
        .into_luma8()
        .into_raw();
    let json = row.resolved_json.unwrap();
    let recipe = serde_json::from_str(&json).unwrap();
    a.app
        .develop
        .render_now(
            p.id,
            LanePurpose::Output,
            RenderSpec {
                raw: p.raw_path.clone().into(),
                recipe,
                studio_cleanup: "off".into(),
                purpose: RenderPurpose::Output,
            },
        )
        .unwrap();
    let calls = a.fake_engine.calls();
    let preview = &calls[calls.len() - 2].1.mask;
    let output = &calls[calls.len() - 1].1.mask;
    assert_eq!(preview.as_ref().unwrap().analysis_key, key);
    assert_eq!(output.as_ref().unwrap().analysis_key, key);
    assert_eq!(preview.as_ref().unwrap().mask.pixels, stored);
    assert_eq!(output.as_ref().unwrap().mask.pixels, stored);
}

#[test]
fn ne7_c6a_analysis_job_precedes_masked_render() {
    let mut a = app();
    let p = photo(&mut a, true);
    a.develop.drain().unwrap();
    let jobs:Vec<(String,String)>=db(&a).prepare("SELECT kind,status FROM jobs WHERE target=?1 AND kind IN ('analyse_native','develop_native') ORDER BY id").unwrap()
        .query_map([p.id.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(
        jobs,
        vec![
            ("analyse_native".into(), "done".into()),
            ("develop_native".into(), "done".into())
        ]
    );
    assert_eq!(a.fake_analysis.calls(), 1);
    assert!(a.fake_engine.calls().last().unwrap().1.mask.is_some());
}

#[test]
fn ne7_c6b_unmasked_render_does_not_depend_on_analysis() {
    let mut a = app();
    let p = photo(&mut a, false);
    a.fake_analysis.fail_all();
    a.develop.drain().unwrap();
    assert_eq!(a.fake_engine.calls().last().unwrap().1.mask, None);
    assert_eq!(
        a.fake_engine.calls().last().unwrap().1.purpose,
        RenderPurpose::Preview
    );
    assert!(
        a.app
            .develop_service
            .get(p.id)
            .unwrap()
            .preview_path
            .is_some()
    );
}

#[test]
fn ne7_c7a_missing_pinned_mask_rebuilt_on_start_and_reported() {
    let mut a = app();
    let p = photo(&mut a, true);
    a.develop.drain().unwrap();
    let key = a
        .app
        .develop_service
        .get(p.id)
        .unwrap()
        .analysis_key
        .unwrap();
    let path = mask_path(&a, &p, &key);
    fs::remove_file(&path).unwrap();
    db(&a)
        .execute(
            "UPDATE photo_develop SET pin_state='pinned' WHERE photo_id=?1",
            [p.id],
        )
        .unwrap();
    a.restart_with_startup().unwrap();
    assert!(path.is_file());
    let report = a.app.health.report("test", true, true);
    assert!(
        report
            .items
            .iter()
            .any(|i| i.code == "derived" && i.ok && i.detail == "1 file rebuilt")
    );
}
