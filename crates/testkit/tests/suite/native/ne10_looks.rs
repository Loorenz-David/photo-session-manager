//! NE10 (book `10K` §Design 4, MC-ND7; `10M` MC-ND17, MC-ND8 §1): Match to reference and the
//! look's `matched` across a relaunch, on `TestApp` with the fake engine. `look_match` is the
//! service call the Tauri command makes after `psm_infra::imaging::read_approved` decodes the
//! chosen file; these rows make the same two calls. The fit's own rows (C4) are unit tests in
//! `crates/core/src/mechanisms/match_look.rs`; the IPC rows (C1–C3, C7) are in
//! `apps/desktop/src-tauri/src/ne_tests.rs`.
use psm_core::{
    domain::{
        develop::{LanePurpose, Layer, LayerName, LookId, RecipeLayers},
        photo::{NewPhoto, PhotoSource},
    },
    mechanisms::{
        develop::spec_render_key,
        hash::sha256_file,
        match_look::{Matched, RgbImage, apply_matched, resize, rgb_of},
    },
    ports::{
        clock::Clock,
        develop::{DevelopLane, DevelopStore, MatchFit},
    },
    services::{develop::ShadowStart, looks::LooksService, looks::MatchedState},
};
use psm_infra::imaging::read_approved;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------------------------
// helpers

/// A known ten-term transform per channel, near the identity (channel-major).
fn known() -> Matched {
    let rows: [[f64; 10]; 3] = [
        [0.02, 0.9, 0.05, -0.03, 0.04, -0.02, 0.01, 0.03, -0.01, 0.02],
        [
            -0.01, 0.04, 0.85, 0.06, -0.03, 0.05, -0.02, 0.01, 0.02, -0.04,
        ],
        [
            0.03, -0.02, 0.07, 0.88, 0.01, -0.03, 0.04, -0.02, 0.03, 0.01,
        ],
    ];
    let mut m = [0.0; 30];
    for (c, row) in rows.iter().enumerate() {
        m[c * 10..(c + 1) * 10].copy_from_slice(row);
    }
    Matched(m)
}

/// A 480 × 360 scene of 12 × 9 fields of 40 px, each its own colour, so a fit has many colours.
fn scene() -> SyntheticScene {
    let mut scene = SyntheticScene::new(480, 360);
    for j in 0..9u32 {
        for i in 0..12u32 {
            let colour = [
                (30 + (i * 53 + j * 11) % 190) as u8,
                (30 + (j * 71 + i * 13) % 190) as u8,
                (30 + (i * j * 37 + i * 7 + j * 29) % 190) as u8,
            ];
            scene = scene.with_field(i * 40, j * 40, 40, 40, colour);
        }
    }
    scene
}

/// A resolved photo of [`scene`] in a new session.
fn photo(a: &TestApp, name: &str) -> i64 {
    let session = a
        .items()
        .create_local(name, name, "object", None)
        .unwrap()
        .1
        .session
        .id;
    let raw = scene()
        .write(&a.capture_root().join(format!("ne10-{name}")), name)
        .unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: session,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: None,
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.app.develop_service.resolve(photo.id).unwrap();
    photo.id
}

fn contrast(value: i64) -> RecipeLayers {
    RecipeLayers {
        global: [("contrast".to_string(), json!(value))].into(),
        ..Default::default()
    }
}

/// A look holding `contrast = 20` and an earlier `matched` (so `X` without it is visible), its
/// reference photo set.
fn look_with_reference(a: &TestApp) -> (LookId, i64) {
    let reference = photo(a, "REF");
    let earlier = [0.5; 30];
    let id = LooksService::new(a.app.store.as_ref())
        .create("Studio", &contrast(20), Some(&earlier), a.clock.now_ms())
        .unwrap()
        .id;
    a.app
        .develop_service
        .look_set_reference(id, Some(reference))
        .unwrap();
    (id, reference)
}

/// The fake engine's rendering of `X` (the look's newest revision without `matched`).
fn x_of(a: &TestApp, look: LookId) -> RgbImage {
    let (photo, spec) = a.app.develop_service.look_match_spec(look).unwrap();
    let lane: &dyn DevelopLane = a.app.develop.as_ref();
    rgb_of(
        &lane
            .render_now(photo, LanePurpose::VisiblePreview, spec)
            .unwrap(),
    )
    .unwrap()
}

/// Writes `image` (0…1) as an 8-bit PNG.
fn write_png(image: &RgbImage, path: &Path) {
    let bytes: Vec<u8> = image
        .pixels
        .iter()
        .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect();
    image::RgbImage::from_raw(image.width, image.height, bytes)
        .unwrap()
        .save(path)
        .unwrap();
}

/// `Y`: the fake engine's rendering of the reference through [`known`], at 640 × 480.
fn approved(a: &TestApp, look: LookId) -> PathBuf {
    let x = x_of(a, look);
    let m = known();
    let mapped = RgbImage {
        pixels: x
            .pixels
            .chunks(3)
            .flat_map(|p| apply_matched([p[0], p[1], p[2]], &m))
            .collect(),
        ..x
    };
    let path = a.capture_root().join("approved.png");
    write_png(&resize(&mapped, 640, 480).unwrap(), &path);
    path
}

fn newest(a: &TestApp, look: LookId) -> psm_core::domain::develop::Look {
    a.app.store.look(look, None).unwrap().unwrap()
}

fn listed(a: &TestApp, look: LookId) -> psm_core::services::looks::LookView {
    a.app
        .develop_service
        .looks_list()
        .unwrap()
        .into_iter()
        .find(|v| v.look.id == look)
        .unwrap()
}

// ---------------------------------------------------------------------------------------------
// NE10·C5 — Match to reference (MC-ND17 §1–§2, §4)

#[test]
fn ne10_c5a_a_picture_ten_percent_wider_is_not_of_the_same_photo() {
    let a = TestApp::with_fake_document().unwrap();
    let (look, _) = look_with_reference(&a);
    let before = newest(&a, look);
    // The reference renders 4:3 (2560 × 1920); this picture is 10 % wider in proportion.
    let wide = RgbImage {
        width: 704,
        height: 480,
        pixels: vec![0.5; 704 * 480 * 3],
    };
    let path = a.capture_root().join("wide.png");
    write_png(&wide, &path);
    let error = a
        .app
        .develop_service
        .look_match(look, a.app.develop.as_ref(), &read_approved(&path).unwrap())
        .unwrap_err();
    assert_eq!(error.code(), "not_same_photo");
    assert_eq!(error.to_string(), "This picture is not of the same photo");
    assert_eq!(newest(&a, look), before);
}

#[test]
fn ne10_c5b_matched_is_fitted_from_the_approved_picture_and_x_has_no_matched() {
    let a = TestApp::with_fake_document().unwrap();
    let (look, reference) = look_with_reference(&a);
    let fitted_on = newest(&a, look).revision.rev;
    let path = approved(&a, look);
    let view = a
        .app
        .develop_service
        .look_match(look, a.app.develop.as_ref(), &read_approved(&path).unwrap())
        .unwrap();
    // The fake engine's last request is `X`: the look's layers, without `matched`.
    let (_, x_request) = a.fake_engine.calls().last().cloned().unwrap();
    assert_eq!(x_request.recipe.matched, None);
    assert_eq!(x_request.recipe.develop["contrast"], json!(20));
    let stored = newest(&a, look);
    assert_eq!(stored.revision.rev, fitted_on + 1);
    assert_eq!(stored.revision.layers, contrast(20));
    let matched = stored.revision.matched.clone().unwrap();
    assert_eq!(matched.len(), 30);
    assert_eq!(view.matched, MatchedState::Fitted);
    assert_eq!(
        a.app.store.look_fit(look, stored.revision.rev).unwrap(),
        Some(MatchFit {
            fitted_on_look_rev: fitted_on,
            raw_hash: a.store().photo(reference).unwrap().raw_hash.unwrap(),
            approved_sha256: sha256_file(&path).unwrap(),
        })
    );
    // The fit reproduces the known transform on the scene's colours (8-bit `Y`).
    let fitted = Matched::from_slice(&matched).unwrap();
    for p in [[0.2, 0.4, 0.6], [0.5, 0.5, 0.5], [0.7, 0.3, 0.2]] {
        let (got, want) = (apply_matched(p, &fitted), apply_matched(p, &known()));
        for c in 0..3 {
            assert!(
                (got[c] - want[c]).abs() < 0.02,
                "{p:?}: {got:?} vs {want:?}"
            );
        }
    }
}

#[test]
fn ne10_c5c_a_later_save_keeps_matched_and_reads_fitted_on_an_earlier_version() {
    let a = TestApp::with_fake_document().unwrap();
    let (look, _) = look_with_reference(&a);
    let path = approved(&a, look);
    a.app
        .develop_service
        .look_match(look, a.app.develop.as_ref(), &read_approved(&path).unwrap())
        .unwrap();
    let matched = newest(&a, look).revision.matched;
    let changes: Layer = [("contrast".to_string(), json!(35))].into();
    a.app
        .develop_service
        .look_save_changes(look, LayerName::Global, &changes)
        .unwrap();
    let view = listed(&a, look);
    assert_eq!(view.look.revision.matched, matched);
    assert_eq!(view.look.revision.layers, contrast(35));
    assert_eq!(view.matched, MatchedState::FittedOnEarlierVersion);
}

// ---------------------------------------------------------------------------------------------
// NE10·C6 — the same `matched` before and after a relaunch (MC-ND17 invariant, M-ND17)

/// One render of the photo's current recipe through the lane; the engine's request and the key.
fn render(a: &TestApp, photo: i64) -> (psm_core::domain::develop::FinishRequest, String) {
    let ShadowStart::Render { spec, .. } = a.app.develop_service.shadow_start(photo).unwrap()
    else {
        panic!("nothing to render");
    };
    let key = spec_render_key(&spec).unwrap();
    let lane: &dyn DevelopLane = a.app.develop.as_ref();
    lane.render_now(photo, LanePurpose::Background, *spec)
        .unwrap();
    (a.fake_engine.calls().last().unwrap().1.clone(), key)
}

#[test]
fn ne10_c6a_a_look_with_matched_renders_the_same_request_after_a_relaunch() {
    let mut a = TestApp::with_fake_document().unwrap();
    // Numbers whose shortest form is long, so a lossy store would show.
    let matched: Vec<f64> = (0..30).map(|k| 0.1 + f64::from(k) / 7.0 / 3.0).collect();
    let look = LooksService::new(a.app.store.as_ref())
        .create("Matched", &contrast(10), Some(&matched), a.clock.now_ms())
        .unwrap()
        .id;
    let id = photo(&a, "C6");
    a.app.develop_service.set_look(id, Some(look)).unwrap();
    let (before, key_before) = render(&a, id);
    // The engine is asked with the look's numbers (as stored: serde_json reads a shortest form
    // back within one unit in the last place, the same on every read).
    let asked = before.recipe.matched.clone().unwrap();
    assert_eq!(asked.len(), 30);
    for (got, want) in asked.iter().zip(&matched) {
        assert!((got - want).abs() <= 1e-15 * want.abs().max(1.0));
    }
    a.kill_and_restart().unwrap();
    let (after, key_after) = render(&a, id);
    assert_eq!(after, before);
    assert_eq!(key_after, key_before);
}
