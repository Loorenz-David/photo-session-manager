//! NE2 (book `10M` MC-ND15, MC-ND11, MC-ND10 §1, MC-ND12 §2; `10K` NS1): the engine lane, the
//! render and analysis keys and the engine identity, on `TestApp` with the fake engine.
use psm_core::{
    domain::{
        develop::{
            LanePurpose as Lane, LaneRequest, RecipeLayers, RenderPurpose as Render, RenderSpec,
        },
        studio::{CleanupStatus, ContactShadow, Decisions, Region},
    },
    mechanisms::{
        develop::{analysis_key, engine_identity_canonical, hash12, resolve, spec_render_key},
        engine_lane::{ENGINE_MEMORY_BUDGET, admits, estimate_peak_bytes},
    },
    ports::{
        develop::{DevelopLane, DevelopStore},
        store::Store,
    },
};
use psm_infra::media_store::DerivedFiles;
use psm_integrations::develop::MACOS_UPDATED;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

/// A small scene file in the app's own temp directory.
fn scene(app: &TestApp) -> PathBuf {
    SyntheticScene::new(64, 48)
        .write(app.dir.path(), "scene")
        .unwrap()
}

/// A render spec whose recipe is told apart by its exposure (the tag the assertions read).
fn spec(raw: &Path, exposure: i64, purpose: Render) -> RenderSpec {
    let mut photo = RecipeLayers::default();
    photo.global.insert("exposure".into(), json!(exposure));
    RenderSpec {
        raw: raw.to_path_buf(),
        recipe: resolve(
            "FAKE SCENE-1",
            None,
            [&RecipeLayers::default(), &RecipeLayers::default(), &photo],
            None,
            engine_identity_canonical(1, "fake-1", "fake-1", "25F84"),
            "analysis-key".into(),
        ),
        studio_cleanup: "off".into(),
        purpose,
    }
}

/// SC4 (projection L7): a cleaned render reads the photo's decision file and is refused unless
/// the file's SHA-256 is the spec's `studio_cleanup`. Plants, for `photo`, decisions that write
/// no pixel and answers their hash (the clean-up ref a spec carries).
fn plant_decisions(app: &TestApp, photo: i64, raw: &Path) -> String {
    let key = "d".repeat(64);
    let decisions = Decisions {
        decision_key: key.clone(),
        analysis_size: [64, 48],
        full_size: [64, 48],
        mask_untrusted: false,
        regions: Vec::new(),
        wide_plate: None,
        feet: Vec::new(),
        shift: Vec::new(),
        strip_method: None,
        contact_shadow: ContactShadow::default(),
        piece: Region::default(),
        band: Region::default(),
        zone: Region::default(),
        background_zone: Region::default(),
        set_region: None,
        evening: false,
        reference_white: [0.9; 3],
        shadow_hash: String::new(),
        surface: [0.9, 0.0, 0.0, 0.0, 0.0, 0.0],
        status: CleanupStatus::NoneFound,
        reasons: Vec::new(),
    };
    let bytes = serde_json::to_vec(&decisions).unwrap();
    DerivedFiles(app.app.paths.clone())
        .write_decisions(&raw.to_string_lossy(), hash12(&key), &bytes)
        .unwrap();
    rusqlite::Connection::open(app.app.paths.db())
        .unwrap()
        .execute(
            "INSERT INTO photo_cleanup(photo_id, enabled, decision_key) VALUES (?1, 1, ?2)",
            rusqlite::params![photo, key],
        )
        .unwrap();
    psm_integrations::studio::sha256_hex(&bytes)
}

type Results = Arc<Mutex<Vec<(i64, Result<(), String>)>>>;

/// Queues a request whose completion records `(tag, ok or error code)`.
fn queue(app: &TestApp, photo: i64, lane: Lane, spec: RenderSpec, results: &Results) {
    let tag = spec.recipe.develop["exposure"].as_i64().unwrap();
    let got = results.clone();
    app.app.develop.request(LaneRequest::new(
        photo,
        lane,
        spec,
        Box::new(move |result| {
            got.lock()
                .unwrap()
                .push((tag, result.map(|_| ()).map_err(|e| e.code().to_owned())))
        }),
    ));
}

/// The exposure tags of the renders the engine served, in order.
fn served(app: &TestApp) -> Vec<i64> {
    app.fake_engine
        .calls()
        .iter()
        .map(|(develop, _)| develop.recipe.develop["exposure"].as_i64().unwrap())
        .collect()
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn job_rows(app: &TestApp) -> i64 {
    rusqlite::Connection::open(app.app.paths.db())
        .unwrap()
        .query_row("SELECT COUNT(*) FROM jobs", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn ne2_c1a_purposes_served_in_strict_order() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    // Queued in reverse priority order before the first pump; the tag is the expected place.
    for (photo, lane) in [
        (6, Lane::Background),
        (5, Lane::Output),
        (4, Lane::StudioCleanup),
        (3, Lane::ArrivalDevelop),
        (2, Lane::VisiblePreview),
        (1, Lane::Interactive),
    ] {
        let purpose = if lane == Lane::Output {
            Render::Output
        } else {
            Render::Preview
        };
        queue(&app, photo, lane, spec(&raw, photo, purpose), &results);
    }
    app.develop.drain().unwrap();
    assert_eq!(served(&app), [1, 2, 3, 4, 5, 6]);
}

#[test]
fn ne2_c1b_visible_previews_in_display_order() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    // Photos 30, 10, 20 are shown 3rd, 1st and 2nd.
    for (photo, index) in [(30, 2), (10, 0), (20, 1)] {
        let got = results.clone();
        app.app.develop.request(
            LaneRequest::new(
                photo,
                Lane::VisiblePreview,
                spec(&raw, photo, Render::Preview),
                Box::new(move |_| got.lock().unwrap().push((photo, Ok(())))),
            )
            .at_display_index(index),
        );
    }
    app.develop.drain().unwrap();
    assert_eq!(served(&app), [10, 20, 30]);
}

#[test]
fn ne2_c1c_outputs_first_in_first_out() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    for (photo, tag) in [(7, 1), (5, 2), (9, 3)] {
        queue(
            &app,
            photo,
            Lane::Output,
            spec(&raw, tag, Render::Output),
            &results,
        );
    }
    app.develop.drain().unwrap();
    assert_eq!(served(&app), [1, 2, 3]);
}

#[test]
fn ne2_c2a_interactive_latest_wins() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    for tag in [1, 2, 3] {
        queue(
            &app,
            1,
            Lane::Interactive,
            spec(&raw, tag, Render::Preview),
            &results,
        );
    }
    app.develop.drain().unwrap();
    assert_eq!(served(&app), [3]);
    assert_eq!(*results.lock().unwrap(), [(3, Ok(()))]);
}

#[test]
fn ne2_c2b_interactive_for_two_photos_both_served() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    queue(
        &app,
        1,
        Lane::Interactive,
        spec(&raw, 1, Render::Preview),
        &results,
    );
    queue(
        &app,
        2,
        Lane::Interactive,
        spec(&raw, 2, Render::Preview),
        &results,
    );
    app.develop.drain().unwrap();
    assert_eq!(served(&app), [1, 2]);
    assert_eq!(*results.lock().unwrap(), [(1, Ok(())), (2, Ok(()))]);
}

#[test]
fn ne2_c2c_superseded_preview_result_discarded() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    app.fake_engine.hold();
    app.app.develop.start_lane();
    queue(
        &app,
        1,
        Lane::VisiblePreview,
        spec(&raw, 1, Render::Preview),
        &results,
    );
    wait_until("k1 in flight", || app.fake_engine.started().len() == 1);
    queue(
        &app,
        1,
        Lane::VisiblePreview,
        spec(&raw, 2, Render::Preview),
        &results,
    );
    app.fake_engine.release();
    wait_until("k2 delivered", || !results.lock().unwrap().is_empty());
    // The lane is serial: k1 finished before k2 began, and its result never reached anyone.
    assert_eq!(served(&app), [1, 2]);
    assert_eq!(*results.lock().unwrap(), [(2, Ok(()))]);
}

#[test]
fn ne2_c3a_durable_rows_never_dropped_and_read_state_when_they_start() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    // NE4 (projection L8): the lane's rows alone, over the stand-in handler.
    app.develop.use_stand_in();
    app.develop.set_spec(1, spec(&raw, 1, Render::Preview));
    let rows: Vec<i64> = (1..=2)
        .map(|generation| {
            app.app
                .store
                .enqueue_develop_job("develop_native", 1, Lane::ArrivalDevelop, generation, 0)
                .unwrap()
        })
        .collect();
    assert!(app.develop.pump().unwrap());
    // The photo's state changes after both rows were queued (and claimed).
    app.develop.set_spec(1, spec(&raw, 2, Render::Preview));
    app.develop.drain().unwrap();
    assert_eq!(served(&app), [1, 2]);
    for id in rows {
        assert_eq!(app.app.store.job(id).unwrap().status, "done");
    }
    assert_eq!(app.develop.delivered().len(), 2);
}

#[test]
fn ne2_c3b_queued_row_runs_once_after_a_kill() {
    let mut app = TestApp::new().unwrap();
    let raw = scene(&app);
    app.develop.use_stand_in();
    app.develop.set_spec(1, spec(&raw, 7, Render::Preview));
    let id = app
        .app
        .store
        .enqueue_develop_job("develop_native", 1, Lane::ArrivalDevelop, 1, 0)
        .unwrap();
    app.kill_and_restart().unwrap();
    app.tick(0).unwrap();
    app.tick(0).unwrap();
    assert_eq!(app.app.store.job(id).unwrap().status, "done");
    assert_eq!(served(&app), [7]);
}

#[test]
fn ne2_c4a_one_full_resolution_render_in_flight() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let (entered_tx, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    app.app.develop.start_lane();
    app.app.develop.request(LaneRequest::new(
        1,
        Lane::Output,
        spec(&raw, 1, Render::Output),
        Box::new(move |result| {
            result.unwrap();
            entered_tx.send(()).unwrap();
            released.recv().unwrap();
        }),
    ));
    app.app.develop.request(LaneRequest::new(
        2,
        Lane::Output,
        spec(&raw, 2, Render::Output),
        Box::new(|result| {
            result.unwrap();
        }),
    ));
    entered.recv_timeout(Duration::from_secs(10)).unwrap();
    thread::sleep(Duration::from_millis(100));
    // The first output's completion has not returned: the second has not reached `develop`.
    assert_eq!(app.fake_engine.started().len(), 1);
    release.send(()).unwrap();
    wait_until("the second output", || app.fake_engine.calls().len() == 2);
    assert_eq!(served(&app), [1, 2]);
}

#[test]
fn ne2_c4b_memory_admission() {
    let output = estimate_peak_bytes(9504, 6336);
    let preview = estimate_peak_bytes(2560, 1707);
    assert!(output < ENGINE_MEMORY_BUDGET);
    // At least the engine's own render plus one 16-bit RGBA copy (8 bytes a pixel).
    assert!(output > 9504 * 6336 * 8);
    assert!(!admits(output, output));
    assert!(admits(output, preview));
}

#[test]
fn ne2_c5a_equal_render_inputs_equal_keys_and_requests() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    let (a, b) = (spec(&raw, 1, Render::Output), spec(&raw, 1, Render::Output));
    assert_eq!(spec_render_key(&a).unwrap(), spec_render_key(&b).unwrap());
    queue(&app, 1, Lane::Output, a, &results);
    queue(&app, 1, Lane::Output, b, &results);
    app.develop.drain().unwrap();
    let calls = app.fake_engine.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], calls[1]);
}

#[test]
fn ne2_c5b_each_render_input_changes_key_and_request() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    let base = spec(&raw, 1, Render::Preview);
    let recipe = spec(&raw, 2, Render::Preview);
    let mut cleaned = base.clone();
    cleaned.studio_cleanup = plant_decisions(&app, 2, &raw);
    let mut output = base.clone();
    output.purpose = Render::Output;
    let specs = [base, recipe, cleaned, output];
    let keys: Vec<String> = specs.iter().map(|s| spec_render_key(s).unwrap()).collect();
    for (photo, spec) in specs.into_iter().enumerate() {
        queue(&app, photo as i64, Lane::Output, spec, &results);
    }
    app.develop.drain().unwrap();
    let calls = app.fake_engine.calls();
    assert_eq!(calls.len(), 4);
    for i in 0..4 {
        for j in i + 1..4 {
            assert_ne!(keys[i], keys[j], "keys {i} and {j}");
            assert_ne!(calls[i], calls[j], "requests {i} and {j}");
        }
    }
}

#[test]
fn ne2_c6a_os_build_leaves_analysis_key_unchanged() {
    let before = engine_identity_canonical(1, "8", "vision-x@1", "25F84");
    let after = engine_identity_canonical(1, "8", "vision-x@1", "26A12");
    assert_eq!(
        analysis_key("rawhash", &before, [2560, 1707]),
        analysis_key("rawhash", &after, [2560, 1707])
    );
}

#[test]
fn ne2_c6b_each_analysis_input_changes_key() {
    let identity = engine_identity_canonical(1, "8", "vision-x@1", "25F84");
    let base = analysis_key("rawhash", &identity, [2560, 1707]);
    let changed = [
        analysis_key("otherhash", &identity, [2560, 1707]),
        analysis_key(
            "rawhash",
            &engine_identity_canonical(2, "8", "vision-x@1", "25F84"),
            [2560, 1707],
        ),
        analysis_key(
            "rawhash",
            &engine_identity_canonical(1, "7", "vision-x@1", "25F84"),
            [2560, 1707],
        ),
        analysis_key("rawhash", &identity, [2048, 1365]),
        analysis_key(
            "rawhash",
            &engine_identity_canonical(1, "8", "vision-x@2", "25F84"),
            [2560, 1707],
        ),
    ];
    for (i, key) in changed.iter().enumerate() {
        assert_ne!(key, &base, "change {i}");
    }
}

#[test]
fn ne2_c7a_engine_identity_canonical_form() {
    assert_eq!(
        engine_identity_canonical(1, "8", "vision-x@1", "25F84").to_string(),
        r#"{"adapter":1,"os_build":"25F84","raw_decoder":"8","vision":"vision-x@1"}"#
    );
}

#[test]
fn ne2_c7b_changed_os_build_tells_health_and_does_nothing_else() {
    let mut app = TestApp::new().unwrap();
    let rows = job_rows(&app);
    app.fake_engine.set_os_build("26A12");
    app.restart_with_startup().unwrap();
    let report = app.app.health.report("", false, false);
    let item = report
        .items
        .iter()
        .find(|item| item.code == "macos_update")
        .expect("a macos_update entry");
    assert_eq!(
        item.detail,
        "macOS was updated. Published photos are unchanged on the shop; a photo you re-frame or re-develop may differ slightly."
    );
    assert!(!item.ok);
    assert_eq!(item.detail, MACOS_UPDATED);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(job_rows(&app), rows);
    assert!(app.fake_engine.started().is_empty());
    assert!(app.fake_engine.calls().is_empty());
}

#[test]
fn ne2_c7c_first_start_and_same_build_say_nothing() {
    let mut app = TestApp::new().unwrap();
    assert!(
        !app.app
            .health
            .report("", false, false)
            .items
            .iter()
            .any(|item| item.code == "macos_update")
    );
    assert_eq!(
        app.app.store.engine_os_build().unwrap().as_deref(),
        Some("25F84")
    );
    app.restart_with_startup().unwrap();
    assert!(
        !app.app
            .health
            .report("", false, false)
            .items
            .iter()
            .any(|item| item.code == "macos_update")
    );
}

#[test]
fn ne2_c8a_lane_starts_without_waiting_for_warm_up() {
    let app = TestApp::new().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    app.fake_engine.hold_warm_up();
    // Warm-up is held until released, so returning at all means start_lane did not wait.
    app.app.develop.start_lane();
    queue(
        &app,
        1,
        Lane::VisiblePreview,
        spec(&raw, 1, Render::Preview),
        &results,
    );
    thread::sleep(Duration::from_millis(150));
    assert!(app.fake_engine.started().is_empty());
    assert!(results.lock().unwrap().is_empty());
    app.fake_engine.release_warm_up();
    wait_until("the request", || !results.lock().unwrap().is_empty());
    assert_eq!(*results.lock().unwrap(), [(1, Ok(()))]);
    assert_eq!(app.fake_engine.warm_ups(), 1);
}

#[test]
fn ne2_c8b_no_engine_fails_the_request_and_the_lane_goes_on() {
    let mut app = TestApp::without_engine().unwrap();
    let raw = scene(&app);
    let results = Results::default();
    let engine_entry = |app: &TestApp| {
        app.app
            .health
            .report("", false, false)
            .items
            .into_iter()
            .find(|item| item.code == "engine")
    };
    let entry = engine_entry(&app).expect("a Health engine entry");
    assert_eq!(entry.detail, "This Mac cannot develop photos");
    assert!(!entry.ok);
    queue(
        &app,
        1,
        Lane::VisiblePreview,
        spec(&raw, 1, Render::Preview),
        &results,
    );
    app.develop.drain().unwrap();
    assert_eq!(
        *results.lock().unwrap(),
        [(1, Err("engine_unavailable".to_owned()))]
    );
    app.bind_fake_engine().unwrap();
    assert!(engine_entry(&app).is_none());
    queue(
        &app,
        2,
        Lane::VisiblePreview,
        spec(&raw, 2, Render::Preview),
        &results,
    );
    app.develop.drain().unwrap();
    assert_eq!(
        *results.lock().unwrap(),
        [(1, Err("engine_unavailable".to_owned())), (2, Ok(()))]
    );
    assert_eq!(served(&app), [2]);
}
