//! SC2: the wide plate and a native photo are registered on their analysis renditions.
use psm_core::{
    domain::develop::{AnalysisRendition, Mask},
    ports::studio::FeatureSource,
};
use psm_core::{
    domain::studio::RegistrationOutcome, mechanisms::canon::canon, services::studio::StudioService,
};
use psm_infra::imaging::studio::features::LooseFeatures;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;

fn studio(a: &TestApp) -> StudioService {
    psm_integrations::studio::service_of_app(&a.app)
}
fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "object", None)
        .unwrap()
        .1
        .session
        .id
}
fn add(a: &TestApp, sku: &str, name: &str, scene: &SyntheticScene) -> String {
    let path = scene.write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    raw
}
fn pair_scenes(plate: SyntheticScene, photo: SyntheticScene) -> (TestApp, i64, i64) {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development":{"source":"native"}}))
        .unwrap();
    let s = session(&a, "SC2-S");
    a.sessions().activate(s).unwrap();
    studio(&a).arm(s).unwrap();
    add(&a, "SC2-S", "PLATE", &plate);
    let plate_id = studio(&a).get().unwrap().wide_plate.plate_id.unwrap();
    let raw = add(&a, "SC2-S", "PHOTO", &photo);
    let photo_id: i64 = rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
            r.get(0)
        })
        .unwrap();
    (a, photo_id, plate_id)
}
fn pair(seed: u64) -> (TestApp, i64, i64) {
    let plate = SyntheticScene::textured_floor(2560, 1600, seed);
    let angle = 2.0_f64.to_radians();
    let (c, sn) = (angle.cos(), angle.sin());
    let h = [[c, -sn, 76.8], [sn, c, 48.0], [0.0, 0.0, 1.0]];
    let photo = plate.clone().with_piece(1000, 400, 500, 700).warped_by(h);
    pair_scenes(plate, photo)
}

#[test]
fn sc2_c1a_known_warp_registers() {
    let (a, photo, plate) = pair(5);
    let row = studio(&a).registration(photo, plate).unwrap().unwrap();
    assert!(
        matches!(row.outcome, RegistrationOutcome::Registered { .. }),
        "{row:?}"
    );
    if let RegistrationOutcome::Registered { h, rms } = row.outcome {
        assert!(rms <= 0.5, "rms {rms}");
        let angle = 2.0_f64.to_radians();
        for p in [[0.0, 0.0], [2559.0, 0.0], [2559.0, 1599.0], [0.0, 1599.0]] {
            let d = h[2][0] * p[0] + h[2][1] * p[1] + h[2][2];
            let actual = [
                (h[0][0] * p[0] + h[0][1] * p[1] + h[0][2]) / d,
                (h[1][0] * p[0] + h[1][1] * p[1] + h[1][2]) / d,
            ];
            let expected = [
                angle.cos() * p[0] - angle.sin() * p[1] + 76.8,
                angle.sin() * p[0] + angle.cos() * p[1] + 48.0,
            ];
            assert!(
                (actual[0] - expected[0]).hypot(actual[1] - expected[1]) < 1.0,
                "{actual:?} {expected:?}"
            );
        }
    }
}

#[test]
fn sc2_c1b_a_different_floor_is_stale() {
    let (a, photo, plate) = pair_scenes(
        SyntheticScene::textured_floor(640, 400, 5),
        SyntheticScene::textured_floor(640, 400, 91).with_piece(200, 100, 150, 170),
    );
    assert_eq!(
        studio(&a)
            .registration(photo, plate)
            .unwrap()
            .unwrap()
            .outcome,
        RegistrationOutcome::Stale
    );
}

#[test]
fn sc2_c1c_a_white_field_is_unregistrable() {
    let (a, photo, plate) =
        pair_scenes(SyntheticScene::new(640, 400), SyntheticScene::new(640, 400));
    assert_eq!(
        studio(&a)
            .registration(photo, plate)
            .unwrap()
            .unwrap()
            .outcome,
        RegistrationOutcome::Unregistrable
    );
}

#[test]
fn sc2_c3a_equal_analysis_keys_give_identical_alignment() {
    let (a, photo, plate) = pair(5);
    let first = studio(&a).registration(photo, plate).unwrap().unwrap();
    let (b, photo, plate) = pair(5);
    let second = studio(&b).registration(photo, plate).unwrap().unwrap();
    assert_eq!(
        serde_json::to_string(&first.outcome).unwrap(),
        serde_json::to_string(&second.outcome).unwrap()
    );
    assert_eq!(first.inliers, second.inliers);
}

#[test]
fn sc2_c3b_features_inside_the_dilated_subject_are_excluded() {
    let (w, h) = (768u32, 768u32);
    let mut pixels = vec![128u8; w as usize * h as usize * 4];
    let mut mask = vec![0u8; w as usize * h as usize];
    for y in 80..688u32 {
        for x in 80..688u32 {
            let tile = ((x / 16) * 31 + (y / 16) * 17) as u8;
            let at = (y * w + x) as usize;
            pixels[at * 4..at * 4 + 4].copy_from_slice(&[
                tile,
                tile.wrapping_mul(3),
                tile.wrapping_mul(7),
                255,
            ]);
            mask[at] = 255;
        }
    }
    let image = AnalysisRendition {
        width: w,
        height: h,
        pixels,
    };
    let empty = Mask {
        width: w,
        height: h,
        pixels: vec![0; (w * h) as usize],
    };
    let masked = Mask {
        width: w,
        height: h,
        pixels: mask,
    };
    assert!(LooseFeatures.find(&image, &empty).len() >= 40);
    assert!(LooseFeatures.find(&image, &masked).len() < 40);
}

#[test]
fn sc2_c4a_threshold_change_replaces_the_row_and_key() {
    let (mut a, photo, plate) = pair(5);
    let before = studio(&a).registration(photo, plate).unwrap().unwrap();
    assert!(matches!(before.outcome,RegistrationOutcome::Registered{rms,..} if rms>0.1));
    a.settings_set(&json!({"studio":{"registration":{"max_rms_px":0.1}}}))
        .unwrap();
    a.tick(0).unwrap();
    let after = studio(&a).registration(photo, plate).unwrap().unwrap();
    assert_eq!(after.outcome, RegistrationOutcome::Stale);
    assert_ne!(before.key, after.key);
}

#[test]
fn sc2_c5a_only_a_set_with_a_plate_gets_a_registration_row() {
    let (a, photo, plate) =
        pair_scenes(SyntheticScene::new(640, 400), SyntheticScene::new(640, 400));
    let count: i64 = rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM plate_registrations WHERE photo_id=?1 AND plate_id=?2",
            [photo, plate],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
    let mut b = TestApp::with_fake_document().unwrap();
    b.settings_set(&json!({"development":{"source":"native"}}))
        .unwrap();
    session(&b, "NO-PLATE");
    add(&b, "NO-PLATE", "PHOTO", &SyntheticScene::new(640, 400));
    let count: i64 = rusqlite::Connection::open(b.app.paths.db())
        .unwrap()
        .query_row("SELECT COUNT(*) FROM plate_registrations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn sc2_c5b_failed_registration_does_not_change_the_wide_plate_state() {
    for (plate, photo, expected) in [
        (
            SyntheticScene::textured_floor(640, 400, 5),
            SyntheticScene::textured_floor(640, 400, 91),
            RegistrationOutcome::Stale,
        ),
        (
            SyntheticScene::new(640, 400),
            SyntheticScene::new(640, 400),
            RegistrationOutcome::Unregistrable,
        ),
    ] {
        let (a, id, plate_id) = pair_scenes(plate, photo);
        assert_eq!(
            studio(&a)
                .registration(id, plate_id)
                .unwrap()
                .unwrap()
                .outcome,
            expected
        );
        let view = studio(&a).get().unwrap();
        assert_eq!(view.wide_plate.plate_id, Some(plate_id));
        assert!(view.wide_plate.taken_at.is_some());
    }
}

#[test]
fn sc2_c7a_new_plate_registers_following_photos_only() {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development":{"source":"native"}}))
        .unwrap();
    let s = session(&a, "SC2-S");
    a.sessions().activate(s).unwrap();
    studio(&a).arm(s).unwrap();
    add(&a, "SC2-S", "PLATE1", &SyntheticScene::new(640, 400));
    let old_plate = studio(&a).get().unwrap().wide_plate.plate_id.unwrap();
    let mut ids = Vec::new();
    for i in 0..3 {
        let raw = add(
            &a,
            "SC2-S",
            &format!("PHOTO{i}"),
            &SyntheticScene::new(640, 400),
        );
        let id: i64 = rusqlite::Connection::open(a.app.paths.db())
            .unwrap()
            .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
                r.get(0)
            })
            .unwrap();
        ids.push(id);
    }
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE photo_develop SET pin_state='pinned' WHERE photo_id=?1",
            [ids[2]],
        )
        .unwrap();
    // SC6 (projection L4): "following" is `photo_cleanup.pinned = 0`; a confirmed photo has both.
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE photo_cleanup SET pinned=1 WHERE photo_id=?1",
            [ids[2]],
        )
        .unwrap();
    let pinned_before = studio(&a).registration(ids[2], old_plate).unwrap();
    studio(&a).arm(s).unwrap();
    add(&a, "SC2-S", "PLATE2", &SyntheticScene::new(640, 400));
    let plate = studio(&a).get().unwrap().wide_plate.plate_id.unwrap();
    a.tick(0).unwrap();
    for id in &ids[..2] {
        assert!(studio(&a).registration(*id, plate).unwrap().is_some());
    }
    assert!(studio(&a).registration(ids[2], plate).unwrap().is_none());
    assert_eq!(
        studio(&a).registration(ids[2], old_plate).unwrap(),
        pinned_before
    );
}
