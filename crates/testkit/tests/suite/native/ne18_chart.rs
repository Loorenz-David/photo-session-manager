//! NE18 — Calibrate from chart at the develop service, over `TestApp` and the fake engine (book
//! `10M` MC-ND16 §A, MC-ND9 §3; PC-9). The arithmetic rows (C1–C4) are `mechanisms/chart.rs`'s
//! unit tests; these are C5–C7.
use psm_core::{
    Error,
    domain::develop::{
        Calibration, CameraBaseline, ChartResult, Layer, LayerName, PinState, RecipeLayers,
        RenderPurpose,
    },
    mechanisms::develop::merge,
    ports::{clock::Clock, develop::DevelopStore},
    services::{develop::DevelopService, looks::LooksService},
};
use psm_testkit::{
    TestApp,
    fake_develop::{FakeDevelopEngine, SyntheticScene},
};
use rusqlite::Connection;
use serde_json::{Value, json};

const CAMERA: &str = "FAKE|SCENE-1";
/// C5(a)'s distortion (projection L9): non-negative, rows summing to 1.
const DISTORTION: [[f64; 3]; 3] = [[0.8, 0.15, 0.05], [0.1, 0.8, 0.1], [0.05, 0.15, 0.8]];
/// The outer corners of the chart's 24-patch area as the person places them (patch 1, 6, 24, 19),
/// a little off square as a hand-held chart is.
const CORNERS: [[f64; 2]; 4] = [[0.12, 0.14], [0.9, 0.18], [0.88, 0.86], [0.1, 0.82]];

fn app() -> TestApp {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    a
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Chair", None)
        .unwrap()
        .1
        .session
        .id
}
fn photo(a: &TestApp, session_id: i64, name: &str, scene: &SyntheticScene) -> i64 {
    let raw = scene.write(&a.dir.path().join("manual"), name).unwrap();
    a.store()
        .photo_insert_or_get(psm_core::domain::photo::NewPhoto {
            session_id,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(psm_core::mechanisms::hash::sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: psm_core::domain::photo::PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap()
        .id
}
fn chart_scene() -> SyntheticScene {
    SyntheticScene::chart(600, 400, CORNERS, DISTORTION, 0.1)
}
fn baselines(a: &TestApp) -> i64 {
    db(a)
        .query_row("SELECT COUNT(*) FROM camera_baselines", [], |r| r.get(0))
        .unwrap()
}
fn measure(a: &TestApp, photo_id: i64, corners: [[f64; 2]; 4]) -> psm_core::Result<ChartResult> {
    a.app
        .develop_service
        .chart_measure(photo_id, corners, "2014", a.app.develop.as_ref())
}
fn engine(a: &TestApp) -> &FakeDevelopEngine {
    a.fake_engine.as_ref()
}
fn layer(pairs: &[(&str, Value)]) -> Layer {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect()
}
/// A baseline the camera already has (a non-identity matrix).
fn earlier_baseline(a: &TestApp) {
    a.app
        .develop_service
        .put_baseline(&CameraBaseline {
            camera_key: CAMERA.into(),
            rev: 0,
            calibration: Calibration {
                matrix: [[1.2, -0.1, -0.1], [0.0, 1.0, 0.0], [-0.2, 0.0, 1.2]],
                lut_digest: None,
            },
            tone_curve: vec![],
            chart_edition: "2014".into(),
            delta_e_mean: Some(3.0),
            delta_e_max: Some(6.0),
            created_at: None,
        })
        .unwrap();
}

/// C5(a)'s fixture (projection L10): the camera has a baseline; the chart photo follows a look
/// with exposure +0.31 EV and a set temperature, and holds a photo override of its own.
fn chart_photo_with_look(a: &TestApp) -> i64 {
    let s = session(a, "NE18A");
    earlier_baseline(a);
    let look = LooksService::new(a.app.store.as_ref())
        .create(
            "Warm",
            &RecipeLayers {
                global: layer(&[("exposure", json!(31)), ("temperature", json!(6500))]),
                ..RecipeLayers::default()
            },
            None,
            a.clock.now_ms(),
        )
        .unwrap();
    let id = photo(a, s, "chart", &chart_scene());
    a.app.develop_service.set_look(id, Some(look.id)).unwrap();
    a.app
        .develop_service
        .adjust(
            id,
            LayerName::Global,
            &layer(&[("contrast", json!(15))]),
            None,
        )
        .unwrap();
    // The photo's own recipe carries all of it (so the chart develop must leave it out).
    let own: Value = serde_json::from_str(
        &a.app
            .develop_service
            .get(id)
            .unwrap()
            .resolved_json
            .unwrap(),
    )
    .unwrap();
    assert_eq!(own["develop"]["exposure"], json!(31));
    assert_eq!(own["develop"]["temperature"], json!(6500));
    assert!(own["baseline"].is_object());
    id
}

#[test]
fn ne18_c5a_measure_develops_neutral_linear_and_stores_nothing() {
    let a = app();
    let id = chart_photo_with_look(&a);
    let before = engine(&a).started().len();
    let result = measure(&a, id, CORNERS).unwrap();
    let started = engine(&a).started();
    assert_eq!(started.len(), before + 1);
    let request = started.last().unwrap();
    let defaults = merge(&Layer::new(), &Layer::new(), &Layer::new(), false);
    let tonal_defaults = merge(&Layer::new(), &Layer::new(), &Layer::new(), true);
    assert_eq!(request.purpose, RenderPurpose::Preview);
    assert_eq!(request.recipe.develop["exposure"], json!(0));
    assert!(request.recipe.develop["temperature"].is_null());
    assert!(request.recipe.develop["tint"].is_null());
    assert_eq!(request.recipe.develop, defaults);
    assert_eq!(request.recipe.subject, tonal_defaults);
    assert_eq!(request.recipe.background, tonal_defaults);
    assert_eq!(request.recipe.baseline, None);
    assert_eq!(request.recipe.matched, None);
    assert!(request.recipe.lens_correction);
    assert_eq!(result.camera_key, CAMERA);
    assert_eq!(result.per_patch.len(), 24);
    assert!(result.mean <= 0.5, "mean ΔE2000 {}", result.mean);
    assert_eq!(baselines(&a), 1);
}

#[test]
fn ne18_c5c_crossing_corners_are_refused_before_any_develop() {
    let a = app();
    let id = chart_photo_with_look(&a);
    let before = engine(&a).started().len();
    let crossed = [CORNERS[0], CORNERS[2], CORNERS[1], CORNERS[3]];
    let error = measure(&a, id, crossed).unwrap_err();
    assert!(matches!(error, Error::PerspectiveInvalid), "{error:?}");
    assert_eq!(error.code(), "perspective_invalid");
    assert_eq!(engine(&a).started().len(), before);
    assert_eq!(baselines(&a), 1);
}

#[test]
fn ne18_c5b_confirm_writes_one_revision_and_refuses_unknown_or_used_tokens() {
    let a = app();
    let id = chart_photo_with_look(&a);
    let result = measure(&a, id, CORNERS).unwrap();
    let service = &a.app.develop_service;
    let unknown = service.chart_confirm("not-a-token").unwrap_err();
    assert_eq!(unknown.code(), "invalid_data");
    assert_eq!(baselines(&a), 1);
    let saved = service.chart_confirm(&result.token).unwrap();
    assert_eq!(baselines(&a), 2);
    let stored = a.app.store.baseline(CAMERA, None).unwrap().unwrap();
    assert_eq!(stored, saved);
    assert_eq!(stored.rev, 2);
    assert_eq!(stored.chart_edition, "2014");
    assert_eq!(stored.delta_e_mean, Some(result.mean));
    assert_eq!(stored.delta_e_max, Some(result.max));
    // The matrix undoes the chart's distortion (M · D ≈ I) with rows summing to 1.
    let m = stored.calibration.matrix;
    for (i, row) in m.iter().enumerate() {
        assert!((row.iter().sum::<f64>() - 1.0).abs() <= 1e-9, "{row:?}");
        for j in 0..3 {
            let product: f64 = row.iter().zip(DISTORTION).map(|(m, d)| m * d[j]).sum();
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!(
                (product - expected).abs() <= 0.03,
                "M·D[{i}][{j}] = {product}"
            );
        }
    }
    let reused = service.chart_confirm(&result.token).unwrap_err();
    assert_eq!(reused.code(), "invalid_data");
    assert_eq!(baselines(&a), 2);
}

#[test]
fn ne18_c6a_confirmed_baseline_reaches_following_and_look_pinned_of_that_camera_only() {
    let a = app();
    let s = session(&a, "NE18P");
    let chart = photo(&a, s, "chart", &chart_scene());
    let same = SyntheticScene::new(600, 400);
    let mut other = SyntheticScene::new(600, 400);
    other.make = Some("OTHER".into());
    other.model = Some("CAM-2".into());
    let following = photo(&a, s, "following", &same);
    let look_pinned = photo(&a, s, "look_pinned", &same);
    let pinned = photo(&a, s, "pinned", &same);
    let elsewhere = photo(&a, s, "elsewhere", &other);
    let service = &a.app.develop_service;
    for id in [following, look_pinned, pinned, elsewhere] {
        service.resolve(id).unwrap();
    }
    service
        .adjust(
            look_pinned,
            LayerName::Global,
            &layer(&[("contrast", json!(5))]),
            None,
        )
        .unwrap();
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, pinned))
        .unwrap();
    let before = [following, look_pinned, pinned, elsewhere].map(|id| service.get(id).unwrap());
    assert_eq!(
        before.each_ref().map(|row| row.pin_state),
        [
            PinState::Following,
            PinState::LookPinned,
            PinState::Pinned,
            PinState::Following
        ]
    );
    let result = measure(&a, chart, CORNERS).unwrap();
    let saved = service.chart_confirm(&result.token).unwrap();
    let after = [following, look_pinned, pinned, elsewhere].map(|id| service.get(id).unwrap());
    let recipe = |row: &psm_core::domain::develop::PhotoDevelop| -> Value {
        serde_json::from_str(row.resolved_json.as_deref().unwrap()).unwrap()
    };
    for i in [0, 1] {
        assert_ne!(after[i].resolved_hash, before[i].resolved_hash, "{i}");
        assert_eq!(after[i].baseline_rev, Some(saved.rev), "{i}");
        assert_eq!(
            recipe(&after[i])["baseline"]["matrix"],
            json!(saved.calibration.matrix),
            "{i}"
        );
    }
    assert_eq!(after[2].resolved_hash, before[2].resolved_hash);
    assert_eq!(after[2].resolved_json, before[2].resolved_json);
    assert_eq!(after[3].resolved_hash, before[3].resolved_hash);
    assert!(recipe(&after[3])["baseline"].is_null());
}

#[test]
fn ne18_c7a_confirmed_chart_passes_readiness_with_its_own_figures() {
    let a = app();
    let s = session(&a, "NE18R");
    let chart = photo(&a, s, "chart", &chart_scene());
    let result = measure(&a, chart, CORNERS).unwrap();
    a.app.develop_service.chart_confirm(&result.token).unwrap();
    let nd2 = a.app.readiness.get().unwrap().nd2;
    assert_eq!(nd2.camera_key.as_deref(), Some(CAMERA));
    assert_eq!(nd2.delta_e_mean, Some(result.mean));
    assert_eq!(nd2.delta_e_max, Some(result.max));
    assert!(nd2.passed);
}
