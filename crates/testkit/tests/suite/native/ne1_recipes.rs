use psm_core::{
    domain::develop::{Calibration, CameraBaseline, ControlDefault, ControlKind, RecipeLayers},
    mechanisms::develop::{
        CONTROLS, camera_key, canonical_bytes, hash12, merge, resolve, resolved_hash,
    },
    services::looks::LooksService,
};
use psm_infra::{paths::AppPaths, sqlite::store::SqliteStore};
use psm_testkit::test_app::TestApp;
use rusqlite::Connection;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn layer(pairs: &[(&str, Value)]) -> psm_core::domain::develop::Layer {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}
fn layers(pairs: &[(&str, Value)]) -> RecipeLayers {
    RecipeLayers {
        global: layer(pairs),
        ..Default::default()
    }
}
fn recipe(
    look: &RecipeLayers,
    session: &RecipeLayers,
    photo: &RecipeLayers,
) -> psm_core::domain::develop::ResolvedRecipe {
    resolve(
        "SONY|ILCE-7RM5",
        None,
        [look, session, photo],
        None,
        json!({"version":1}),
        "analysis".into(),
    )
}
fn baseline(key: &str, value: f64) -> CameraBaseline {
    CameraBaseline {
        camera_key: key.into(),
        rev: 0,
        calibration: Calibration {
            matrix: [[value, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            lut_digest: None,
        },
        tone_curve: vec![],
        chart_edition: "2014".into(),
        delta_e_mean: None,
        delta_e_max: None,
        created_at: None,
    }
}
fn storage() -> (TestApp, SqliteStore) {
    let app = TestApp::new().unwrap();
    let store = SqliteStore::open(&AppPaths::for_dir(app.dir.path())).unwrap();
    (app, store)
}
fn db(app: &TestApp) -> Connection {
    Connection::open(AppPaths::for_dir(app.dir.path()).db()).unwrap()
}

#[test]
fn ne1_c1a_unheld_is_default() {
    let empty = layer(&[]);
    assert_eq!(merge(&empty, &empty, &empty, false)["contrast"], json!(0));
}
#[test]
fn ne1_c1b_look_value() {
    assert_eq!(
        merge(
            &layer(&[("exposure", json!(31))]),
            &layer(&[]),
            &layer(&[]),
            false
        )["exposure"],
        json!(31)
    );
}
#[test]
fn ne1_c1c_later_layers_win() {
    let look = layer(&[("exposure", json!(31))]);
    let session = layer(&[("exposure", json!(10))]);
    assert_eq!(
        merge(&look, &session, &layer(&[]), false)["exposure"],
        json!(10)
    );
    assert_eq!(
        merge(&look, &session, &layer(&[("exposure", json!(-5))]), false)["exposure"],
        json!(-5)
    );
}
#[test]
fn ne1_c1d_explicit_default_is_held() {
    assert_eq!(
        merge(
            &layer(&[("exposure", json!(31))]),
            &layer(&[]),
            &layer(&[("exposure", json!(0))]),
            false
        )["exposure"],
        json!(0)
    );
}
#[test]
fn ne1_c1e_curve_replaced_whole() {
    let look = json!([{"x":0,"y":0},{"x":200,"y":100},{"x":500,"y":500},{"x":1000,"y":1000}]);
    let photo = json!([{"x":0,"y":100},{"x":1000,"y":900}]);
    assert_eq!(
        merge(
            &layer(&[("curve_r", look)]),
            &layer(&[]),
            &layer(&[("curve_r", photo.clone())]),
            false
        )["curve_r"],
        photo
    );
}
#[test]
fn ne1_c2a_canonical_key_order_and_whitespace() {
    let a: Value = serde_json::from_str("{\"z\": 1, \"a\":{\"y\": 2,\"x\":3}}").unwrap();
    let b: Value = serde_json::from_str("{\"a\":{\"x\":3,\"y\":2},\"z\":1}").unwrap();
    let mut r1 = recipe(
        &RecipeLayers::default(),
        &RecipeLayers::default(),
        &RecipeLayers::default(),
    );
    let mut r2 = r1.clone();
    r1.engine = a;
    r2.engine = b;
    let left = canonical_bytes(&r1).unwrap();
    let right = canonical_bytes(&r2).unwrap();
    assert_eq!(left, right);
    assert!(!left.iter().any(|b| b" \n\t".contains(b)));
    let parsed: Value = serde_json::from_slice(&left).unwrap();
    // Value's map is byte-key ordered; a struct-order JSON emitter would fail here.
    assert_eq!(left, serde_json::to_vec(&parsed).unwrap());
}
#[test]
fn ne1_c2b_negative_zero_and_shortest_float() {
    let mut r = recipe(
        &RecipeLayers::default(),
        &RecipeLayers::default(),
        &RecipeLayers::default(),
    );
    r.baseline = Some(psm_core::domain::develop::ResolvedBaseline {
        matrix: [[-0.0, 0.1, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        lut_digest: None,
        tone_curve: vec![],
    });
    let bytes = String::from_utf8(canonical_bytes(&r).unwrap()).unwrap();
    assert!(bytes.contains("\"matrix\":[[0,0.1,0]"), "{bytes}");
    assert!(!bytes.contains("-0"));
}
#[test]
fn ne1_c2c_nonfinite_baseline_refused_without_row() {
    let (app, store) = storage();
    let svc = LooksService::new(&store);
    for v in [f64::NAN, f64::INFINITY] {
        assert_eq!(
            svc.put_baseline(&baseline("SONY|A", v), 1)
                .unwrap_err()
                .code(),
            "invalid_data"
        );
    }
    let count: i64 = db(&app)
        .query_row("SELECT count(*) FROM camera_baselines", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}
#[test]
fn ne1_c3a_equal_effective_values_equal_hash() {
    let a = recipe(
        &layers(&[("exposure", json!(20))]),
        &RecipeLayers::default(),
        &RecipeLayers::default(),
    );
    let b = recipe(
        &RecipeLayers::default(),
        &RecipeLayers::default(),
        &layers(&[("exposure", json!(20))]),
    );
    assert_eq!(resolved_hash(&a).unwrap(), resolved_hash(&b).unwrap());
}
#[test]
fn ne1_c3b_every_control_changes_hash_distinctly() {
    let empty = RecipeLayers::default();
    let base = resolved_hash(&recipe(&empty, &empty, &empty)).unwrap();
    let mut hashes = std::collections::HashSet::new();
    for spec in CONTROLS {
        let value = match spec.kind {
            ControlKind::Integer => json!(if let ControlDefault::Integer(default) = spec.default {
                if default < spec.max {
                    default + 1
                } else {
                    default - 1
                }
            } else {
                panic!("integer default missing for {}", spec.id)
            }),
            ControlKind::OptionalInteger => json!(if spec.id == "temperature" { 2001 } else { 1 }),
            ControlKind::Curve => json!([{"x":0,"y":1}]),
            ControlKind::Wheel => {
                json!({"shadows":[1,0,0],"midtones":[0,0,0],"highlights":[0,0,0]})
            }
            ControlKind::EditorRanges => json!([{"hue":1,"saturation":0,"lightness":0}]),
        };
        let hash = resolved_hash(&recipe(&empty, &empty, &layers(&[(spec.id, value)]))).unwrap();
        assert_ne!(hash, base, "{}", spec.id);
        assert!(hashes.insert(hash), "{}", spec.id);
    }
    assert_eq!(hashes.len(), CONTROLS.len());
}
#[test]
fn ne1_c3c_rename_does_not_change_hash_or_revision() {
    let (app, store) = storage();
    let svc = LooksService::new(&store);
    let look = svc
        .create("Old", &layers(&[("exposure", json!(20))]), None, 1)
        .unwrap();
    let before = resolved_hash(&recipe(
        &look.revision.layers,
        &RecipeLayers::default(),
        &RecipeLayers::default(),
    ))
    .unwrap();
    svc.rename(look.id, "New").unwrap();
    let after = svc.read(look.id, None).unwrap().unwrap();
    assert_eq!(after.name, "New");
    assert_eq!(after.revision.rev, 1);
    assert_eq!(
        resolved_hash(&recipe(
            &after.revision.layers,
            &RecipeLayers::default(),
            &RecipeLayers::default()
        ))
        .unwrap(),
        before
    );
    let count: i64 = db(&app)
        .query_row(
            "SELECT count(*) FROM look_revisions WHERE look_id=?1",
            [look.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}
#[test]
fn ne1_c3d_full_sha_and_hash12() {
    let r = recipe(
        &RecipeLayers::default(),
        &RecipeLayers::default(),
        &RecipeLayers::default(),
    );
    let expected: String = Sha256::digest(canonical_bytes(&r).unwrap())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let hash = resolved_hash(&r).unwrap();
    assert_eq!(hash, expected);
    assert_eq!(hash.len(), 64);
    assert!(
        hash.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    assert_eq!(hash12(&hash), &hash[..12]);
}
#[test]
fn ne1_c4a_out_of_range_save_is_atomic() {
    let (app, store) = storage();
    let svc = LooksService::new(&store);
    let look = svc
        .create("A", &layers(&[("exposure", json!(1))]), None, 1)
        .unwrap();
    assert_eq!(
        svc.save(look.id, &layers(&[("exposure", json!(501))]), None, 2)
            .unwrap_err()
            .code(),
        "control_out_of_range"
    );
    assert_eq!(
        svc.read(look.id, None)
            .unwrap()
            .unwrap()
            .revision
            .layers
            .global["exposure"],
        json!(1)
    );
    let count: i64 = db(&app)
        .query_row(
            "SELECT count(*) FROM look_revisions WHERE look_id=?1",
            [look.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}
#[test]
fn ne1_c4b_boundaries_stored_exactly() {
    let (_app, store) = storage();
    let svc = LooksService::new(&store);
    let look = svc.create("A", &RecipeLayers::default(), None, 1).unwrap();
    let high = svc
        .save(look.id, &layers(&[("exposure", json!(500))]), None, 2)
        .unwrap();
    let low = svc
        .save(look.id, &layers(&[("exposure", json!(-500))]), None, 3)
        .unwrap();
    assert_eq!(
        svc.read(look.id, Some(high.rev))
            .unwrap()
            .unwrap()
            .revision
            .layers
            .global["exposure"],
        json!(500)
    );
    assert_eq!(
        svc.read(look.id, Some(low.rev))
            .unwrap()
            .unwrap()
            .revision
            .layers
            .global["exposure"],
        json!(-500)
    );
}
#[test]
fn ne1_c4c_invalid_curves_store_nothing() {
    let (app, store) = storage();
    let svc = LooksService::new(&store);
    let look = svc.create("A", &RecipeLayers::default(), None, 1).unwrap();
    for curve in [
        json!([{"x":0,"y":0},{"x":100,"y":0},{"x":200,"y":0},{"x":300,"y":0},{"x":400,"y":0},{"x":500,"y":0}]),
        json!([{"x":0,"y":0},{"x":300,"y":0},{"x":300,"y":0}]),
    ] {
        assert_eq!(
            svc.save(look.id, &layers(&[("curve_r", curve)]), None, 2)
                .unwrap_err()
                .code(),
            "control_out_of_range"
        );
    }
    let count: i64 = db(&app)
        .query_row(
            "SELECT count(*) FROM look_revisions WHERE look_id=?1",
            [look.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}
#[test]
fn ne1_c5a_look_revisions_append_without_rewrite() {
    let (app, store) = storage();
    let svc = LooksService::new(&store);
    let look = svc
        .create("A", &layers(&[("contrast", json!(1))]), None, 1)
        .unwrap();
    let conn = db(&app);
    let before: String = conn
        .query_row(
            "SELECT global FROM look_revisions WHERE look_id=?1 AND rev=1",
            [look.id],
            |r| r.get(0),
        )
        .unwrap();
    let next = svc
        .save(look.id, &layers(&[("contrast", json!(2))]), None, 2)
        .unwrap();
    assert_eq!(next.rev, 2);
    let old: String = conn
        .query_row(
            "SELECT global FROM look_revisions WHERE look_id=?1 AND rev=1",
            [look.id],
            |r| r.get(0),
        )
        .unwrap();
    let newest: String = conn
        .query_row(
            "SELECT global FROM look_revisions WHERE look_id=?1 AND rev=2",
            [look.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(old, before);
    assert_eq!(
        serde_json::from_str::<Value>(&newest).unwrap()["contrast"],
        json!(2)
    );
}
#[test]
fn ne1_c5b_baseline_and_session_append() {
    let (app, store) = storage();
    let svc = LooksService::new(&store);
    let old = svc.put_baseline(&baseline("SONY|A", 1.0), 1).unwrap();
    let old_session = svc
        .set_session_layer(42, &layers(&[("contrast", json!(1))]), 1)
        .unwrap();
    let conn = db(&app);
    let first_matrix: String = conn
        .query_row(
            "SELECT calibration FROM camera_baselines WHERE camera_key='SONY|A' AND rev=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let first_overrides: String = conn
        .query_row(
            "SELECT overrides FROM session_develop WHERE session_id=42 AND rev=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(old.rev, 1);
    assert_eq!(old_session.rev, 1);
    assert_eq!(
        svc.put_baseline(&baseline("SONY|A", 2.0), 2).unwrap().rev,
        2
    );
    assert_eq!(
        svc.set_session_layer(42, &layers(&[("contrast", json!(2))]), 2)
            .unwrap()
            .rev,
        2
    );
    assert_eq!(
        conn.query_row(
            "SELECT calibration FROM camera_baselines WHERE camera_key='SONY|A' AND rev=1",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        first_matrix
    );
    assert_eq!(
        conn.query_row(
            "SELECT overrides FROM session_develop WHERE session_id=42 AND rev=1",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        first_overrides
    );
    assert_eq!(
        svc.baseline("SONY|A", None)
            .unwrap()
            .unwrap()
            .calibration
            .matrix[0][0],
        2.0
    );
    assert_eq!(
        svc.session_layer(42, None)
            .unwrap()
            .unwrap()
            .overrides
            .global["contrast"],
        json!(2)
    );
}
#[test]
fn ne1_c5c_revisions_survive_restart() {
    let (mut app, store) = storage();
    let svc = LooksService::new(&store);
    let look = svc
        .create("A", &layers(&[("contrast", json!(3))]), None, 1)
        .unwrap();
    svc.put_baseline(&baseline("SONY|A", 1.25), 1).unwrap();
    svc.set_session_layer(42, &layers(&[("exposure", json!(20))]), 1)
        .unwrap();
    drop(store);
    app.kill_and_restart().unwrap();
    let reopened = SqliteStore::open(&AppPaths::for_dir(app.dir.path())).unwrap();
    let svc = LooksService::new(&reopened);
    assert_eq!(
        svc.read(look.id, None)
            .unwrap()
            .unwrap()
            .revision
            .layers
            .global["contrast"],
        json!(3)
    );
    assert_eq!(
        svc.baseline("SONY|A", None)
            .unwrap()
            .unwrap()
            .calibration
            .matrix[0][0],
        1.25
    );
    assert_eq!(
        svc.session_layer(42, None)
            .unwrap()
            .unwrap()
            .overrides
            .global["exposure"],
        json!(20)
    );
}
#[test]
fn ne1_c6a_camera_key_trims_nul_and_space() {
    assert_eq!(
        camera_key(Some("SONY "), Some("ILCE-7RM5\0\0")),
        "SONY|ILCE-7RM5"
    );
}
#[test]
fn ne1_c6b_camera_key_collapses_spaces() {
    assert_eq!(
        camera_key(Some("Sony  Corp"), Some(" ilce  7rm5 ")),
        "SONY CORP|ILCE 7RM5"
    );
}
#[test]
fn ne1_c6c_camera_key_missing_parts() {
    assert_eq!(camera_key(None, Some("A")), "UNKNOWN");
    assert_eq!(camera_key(Some("Sony"), None), "UNKNOWN");
}
#[test]
fn ne1_c7a_other_camera_baseline_not_borrowed() {
    let (_app, store) = storage();
    let svc = LooksService::new(&store);
    svc.put_baseline(&baseline("SONY|ZV-E10", 1.0), 1).unwrap();
    let r = resolve(
        "SONY|ILCE-7RM5",
        svc.baseline("SONY|ZV-E10", None).unwrap().as_ref(),
        [
            &RecipeLayers::default(),
            &RecipeLayers::default(),
            &RecipeLayers::default(),
        ],
        None,
        json!({}),
        "a".into(),
    );
    assert!(r.baseline.is_none());
    assert_eq!(
        serde_json::from_slice::<Value>(&canonical_bytes(&r).unwrap()).unwrap()["baseline"],
        Value::Null
    );
}
#[test]
fn ne1_c7b_newest_matching_baseline() {
    let (_app, store) = storage();
    let svc = LooksService::new(&store);
    svc.put_baseline(&baseline("SONY|A", 1.0), 1).unwrap();
    svc.put_baseline(&baseline("SONY|A", 2.0), 2).unwrap();
    let current = svc.baseline("SONY|A", None).unwrap().unwrap();
    assert_eq!(current.rev, 2);
    let r = resolve(
        "SONY|A",
        Some(&current),
        [
            &RecipeLayers::default(),
            &RecipeLayers::default(),
            &RecipeLayers::default(),
        ],
        None,
        json!({}),
        "a".into(),
    );
    assert_eq!(r.baseline.unwrap().matrix[0][0], 2.0);
}
#[test]
fn ne1_c7c_unknown_never_matches_baseline() {
    let (_app, store) = storage();
    let svc = LooksService::new(&store);
    svc.put_baseline(&baseline("UNKNOWN", 9.0), 1).unwrap();
    let current = svc.baseline("UNKNOWN", None).unwrap().unwrap();
    let r = resolve(
        "UNKNOWN",
        Some(&current),
        [
            &RecipeLayers::default(),
            &RecipeLayers::default(),
            &RecipeLayers::default(),
        ],
        None,
        json!({}),
        "a".into(),
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&canonical_bytes(&r).unwrap()).unwrap()["baseline"],
        Value::Null
    );
}
