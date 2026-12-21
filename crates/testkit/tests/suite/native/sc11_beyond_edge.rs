//! SC11 framing beyond the source edge, through the real services and fake native engine.
use psm_core::{
    Error,
    domain::{
        composition::{
            CompositionKind, CompositionState, Flip, Orientation, Rect, ReviewReason, Shape,
        },
        develop::{FinishedPixels, LanePurpose, LayerName},
        photo::Classification,
        studio::{
            CleanupPreset, Margins, PlateRegistration, RegistrationExtents, RegistrationOutcome,
        },
    },
    mechanisms::{canon::canon, develop::engine_requests},
    ports::{
        develop::{DevelopEngine, DevelopLane},
        store::Store,
        studio::StudioStore,
    },
    services::templates::TemplatesService,
};
use psm_infra::imaging::{ImageOpsImpl, metadata, render::render_frame_extended};
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;

fn setup(mut a: TestApp, margin: f64) -> (TestApp, i64, i64) {
    a.settings_set(&json!({"development":{"source":"native","shadow_previews":false}}))
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let template = templates.create("SC11 object").unwrap();
    let container = templates
        .container_add(template.id, None)
        .unwrap()
        .containers[0]
        .id;
    templates
        .container_cleanup_set(
            container,
            Some(CleanupPreset {
                rollers: true,
                set_extension: true,
                margins: Some(Margins {
                    left: Some(margin),
                    ..Margins::default()
                }),
            }),
        )
        .unwrap();
    let session = a
        .items()
        .create_local("SC11", "SC11", "SC11 object", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(session).unwrap();
    let scene = SyntheticScene::new(600, 400).with_field(0, 0, 600, 400, [210, 220, 230]);
    let path = scene
        .write(&a.capture_root().join("SC11"), "PHOTO")
        .unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &["PHOTO"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    a.tick(0).unwrap();
    let photo: i64 = rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [&raw], |r| {
            r.get(0)
        })
        .unwrap();
    (a, photo, container)
}
fn app(margin: f64) -> (TestApp, i64, i64) {
    setup(TestApp::with_fake_document().unwrap(), margin)
}

fn outside(a: &TestApp, photo: i64, left: f64) {
    let mut values = a.composition(photo).unwrap().values().unwrap();
    values.kind = CompositionKind::Normal;
    values.shape = Shape::Free;
    values.orientation = Orientation::Named;
    values.quarter_turns = 0;
    values.flip = Flip::None;
    values.straighten = 0.0;
    values.rect = Rect {
        x: left,
        y: 0.2,
        w: 0.5,
        h: 0.5,
    };
    a.app.compositions.set(photo, values).unwrap();
}

fn set_margin(a: &TestApp, container: i64, margin: f64) {
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    templates
        .container_cleanup_set(
            container,
            Some(CleanupPreset {
                rollers: true,
                set_extension: true,
                margins: Some(Margins {
                    left: Some(margin),
                    ..Margins::default()
                }),
            }),
        )
        .unwrap();
}

fn wide_plate(a: &TestApp, photo: i64) -> i64 {
    let studio = psm_integrations::studio::service_of_app(&a.app);
    let session = a.app.store.active_session_id().unwrap().unwrap();
    studio.arm(session).unwrap();
    let scene = SyntheticScene::new(780, 400).with_field(0, 0, 780, 400, [100, 150, 200]);
    let path = scene
        .write(&a.capture_root().join("SC11"), "PLATE")
        .unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &["PLATE"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    a.tick(0).unwrap();
    let id = studio.get().unwrap().wide_plate.plate_id.unwrap();
    a.app
        .store
        .put_registration(&PlateRegistration {
            photo_id: photo,
            plate_id: id,
            key: "sc11-wide".into(),
            outcome: RegistrationOutcome::Registered {
                h: [[1.0, 0.0, -180.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                rms: 0.0,
            },
            inliers: 100,
            matches: 100,
            at: 1,
            extents: Some(RegistrationExtents {
                plate_w: 780,
                plate_h: 400,
                photo_w: 600,
                photo_h: 400,
            }),
        })
        .unwrap();
    id
}

#[test]
fn sc11_c3b_without_a_plate_continuation_reaches_fifteen_percent_only() {
    let (a, photo, _) = app(0.3);
    assert_eq!(a.composition(photo).unwrap().allowance.left, 0.15);
    outside(&a, photo, -0.15);
    let start = a.app.develop_service.output_start(photo).unwrap();
    let finished = a
        .app
        .develop
        .render_now(photo, LanePurpose::Output, start.spec)
        .unwrap();
    assert_eq!((finished.width, finished.height), (690, 400));
    let FinishedPixels::Rgba16(pixels) = finished.pixels else {
        panic!("output depth")
    };
    let outside = &pixels[((80 * 690 + 2) * 4) as usize..][..3];
    assert!(
        outside.iter().all(|v| *v > 0),
        "continued floor: {outside:?}"
    );
    let mut denied = a.composition(photo).unwrap().values().unwrap();
    denied.rect.x = -0.16;
    assert!(a.app.compositions.set(photo, denied).is_err());
}

#[test]
fn sc11_c3a_registered_plate_fills_the_outside_and_preserves_the_original() {
    let (a, photo, _) = app(0.3);
    wide_plate(&a, photo);
    assert_eq!(a.composition(photo).unwrap().allowance.left, 0.3);
    outside(&a, photo, -0.2);
    let start = a.app.develop_service.output_start(photo).unwrap();
    let (develop, finish) = engine_requests(&start.spec);
    let clean_off = a
        .fake_engine
        .finish(a.fake_engine.develop(&develop).unwrap(), &finish)
        .unwrap();
    let finished = a
        .app
        .develop
        .render_now(photo, LanePurpose::Output, start.spec)
        .unwrap();
    assert_eq!((finished.width, finished.height), (780, 400));
    let FinishedPixels::Rgba16(ref pixels) = finished.pixels else {
        panic!("output depth")
    };
    let FinishedPixels::Rgba16(ref original) = clean_off.pixels else {
        panic!("output depth")
    };
    for y in 0..400usize {
        for x in 0..600usize {
            let i = (y * 780 + x + 180) * 4;
            let j = (y * 600 + x) * 4;
            assert_eq!(
                &pixels[i..i + 4],
                &original[j..j + 4],
                "original frame at ({x},{y})"
            );
        }
    }
    let inside = &pixels[((100 * 780 + 180 + 100) * 4) as usize..][..3];
    let outside = &pixels[((100 * 780 + 50) * 4) as usize..][..3];
    assert_ne!(inside, outside);
    assert!(
        outside[0] < inside[0],
        "plate floor {outside:?} vs photo floor {inside:?}"
    );
    let plate_floor = [
        pixels[((100 * 780 + 50) * 4) as usize],
        pixels[((100 * 780 + 50) * 4 + 1) as usize],
        pixels[((100 * 780 + 50) * 4 + 2) as usize],
    ];
    let composition = a.composition(photo).unwrap();
    let dest = a.app.paths.root.join("beyond.jpg");
    let output = render_frame_extended(
        finished,
        Some((composition.frame().unwrap(), composition.allowance)),
        &composition.values().unwrap(),
        psm_core::domain::composition::OutputSlot::Single,
        &psm_core::domain::output::OutputFormat {
            long_edge: 2048,
            quality: 90,
        },
        &metadata::read_master(std::path::Path::new(
            &a.store().photo(photo).unwrap().raw_path,
        )),
        &dest,
    )
    .unwrap();
    assert_eq!((output.width, output.height), (300, 200));
    let decoded = image::open(dest).unwrap().to_rgb8();
    let decoded_floor = decoded.get_pixel(10, 50).0;
    for (got, want) in decoded_floor.into_iter().zip(plate_floor) {
        assert!(
            (f64::from(got) - f64::from(want) / 257.0).abs() <= f64::from(want) / 257.0 * 0.03,
            "decoded={decoded_floor:?} plate={plate_floor:?}"
        );
    }
}

#[test]
fn sc11_c3d_wide_plate_develop_uses_the_photos_exposure_and_white_balance() {
    let (a, photo, _) = app(0.3);
    wide_plate(&a, photo);
    let mut changes = psm_core::domain::develop::Layer::new();
    changes.insert("exposure".into(), json!(50));
    changes.insert("temperature".into(), json!(4000));
    a.app
        .develop_service
        .adjust(photo, LayerName::Global, &changes, None)
        .unwrap();
    outside(&a, photo, -0.2);
    let start = a.app.develop_service.output_start(photo).unwrap();
    let before = a.fake_engine.started().len();
    a.app
        .develop
        .render_now(photo, LanePurpose::Output, start.spec)
        .unwrap();
    let requests = a.fake_engine.started();
    let pair = &requests[before..];
    assert_eq!(pair.len(), 2);
    assert_eq!(pair[0].recipe.develop["exposure"], json!(50));
    assert_eq!(pair[1].recipe.develop["exposure"], json!(50));
    assert_eq!(pair[0].recipe.develop["temperature"], json!(4000));
    assert_eq!(pair[1].recipe.develop["temperature"], json!(4000));
    assert_ne!(pair[0].raw, pair[1].raw);
}

#[test]
fn sc11_c4_reclassifying_an_extended_photo_keeps_the_rect_and_marks_frame_review() {
    let (a, photo, _) = app(0.3);
    outside(&a, photo, -0.15);
    let before = a.composition(photo).unwrap().rect;
    a.review()
        .classify(photo, Classification::Condition)
        .unwrap();
    let after = a.composition(photo).unwrap();
    assert_eq!(after.rect, before);
    assert_eq!(
        (after.state, after.review_reason),
        (CompositionState::NeedsReview, Some(ReviewReason::Frame))
    );
}

#[test]
fn sc11_c4f_reducing_margin_without_crossing_the_rect_keeps_it_ok() {
    let (a, photo, container) = app(0.3);
    outside(&a, photo, -0.1);
    set_margin(&a, container, 0.25);
    let after = a.composition(photo).unwrap();
    assert_eq!(after.allowance.left, 0.15);
    assert_eq!(after.state, CompositionState::Ok);
}

#[test]
fn sc11_c4_cleanup_switch_loses_allowance_without_clamping() {
    let (a, photo, _) = app(0.3);
    outside(&a, photo, -0.15);
    let before = a.composition(photo).unwrap().rect;
    psm_integrations::studio::service_of_app(&a.app)
        .set_enabled(photo, false)
        .unwrap();
    let after = a.composition(photo).unwrap();
    assert_eq!(after.rect, before);
    assert_eq!(
        (after.state, after.review_reason),
        (CompositionState::NeedsReview, Some(ReviewReason::Frame))
    );
}

#[test]
fn sc11_c4_shot_margin_cut_loses_allowance_without_clamping() {
    let (a, photo, container) = app(0.3);
    outside(&a, photo, -0.15);
    let before = a.composition(photo).unwrap().rect;
    set_margin(&a, container, 0.1);
    let after = a.composition(photo).unwrap();
    assert_eq!(after.rect, before);
    assert_eq!(
        (after.state, after.review_reason),
        (CompositionState::NeedsReview, Some(ReviewReason::Frame))
    );
}

#[test]
fn sc11_c4_perspective_loses_allowance_without_clamping() {
    let (a, photo, _) = app(0.3);
    outside(&a, photo, -0.15);
    let before = a.composition(photo).unwrap();
    a.app
        .compositions
        .set_perspective(
            photo,
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            1.0,
            before.revision,
        )
        .unwrap();
    let after = a.composition(photo).unwrap();
    assert_eq!(after.rect, before.rect);
    assert_eq!(
        (after.state, after.review_reason),
        (CompositionState::NeedsReview, Some(ReviewReason::Frame))
    );
}

#[test]
fn sc11_c4_new_wide_plate_without_registration_loses_only_the_extra_coverage() {
    let (a, photo, _) = app(0.3);
    wide_plate(&a, photo);
    outside(&a, photo, -0.2);
    let before = a.composition(photo).unwrap().rect;
    let studio = psm_integrations::studio::service_of_app(&a.app);
    studio
        .arm(a.app.store.active_session_id().unwrap().unwrap())
        .unwrap();
    let scene = SyntheticScene::new(700, 400).with_field(0, 0, 700, 400, [80, 90, 100]);
    let path = scene
        .write(&a.capture_root().join("SC11"), "PLATE2")
        .unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &["PLATE2"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    let after = a.composition(photo).unwrap();
    assert_eq!(after.allowance.left, 0.15);
    assert_eq!(after.rect, before);
    assert_eq!(
        (after.state, after.review_reason),
        (CompositionState::NeedsReview, Some(ReviewReason::Frame))
    );
}

#[test]
fn sc11_c5_export_and_publish_refuse_until_the_condition_photo_is_reframed_inside() {
    let (a, photo, _) = setup(crate::p62_retention_after_publish::shop_app(), 0.3);
    outside(&a, photo, -0.15);
    let session = a.store().photo(photo).unwrap().session_id;
    a.review()
        .classify(photo, Classification::Condition)
        .unwrap();
    let exported = a.app.export.run(session);
    assert!(
        matches!(exported, Err(Error::NeedsReview { photos }) if photos == vec!["Condition 01".to_string()])
    );
    let published = a.confirm_as_shown(&[session], "SC11 check");
    assert!(
        matches!(published, Err(Error::NeedsReview { photos }) if photos == vec!["Condition 01".to_string()])
    );
    let mut values = a.composition(photo).unwrap().values().unwrap();
    values.rect = Rect {
        x: 0.0,
        y: 0.2,
        w: 0.5,
        h: 0.5,
    };
    a.app.compositions.set(photo, values).unwrap();
    assert_eq!(a.composition(photo).unwrap().state, CompositionState::Ok);
    assert_eq!(a.composition(photo).unwrap().allowance.left, 0.0);
    a.app.export.run(session).unwrap();
    a.confirm_as_shown(&[session], "SC11 check").unwrap();
    let start = a.app.develop_service.output_start(photo).unwrap();
    let (develop, finish) = engine_requests(&start.spec);
    let expected = a
        .fake_engine
        .finish(a.fake_engine.develop(&develop).unwrap(), &finish)
        .unwrap();
    let finished = a
        .app
        .develop
        .render_now(photo, LanePurpose::Output, start.spec)
        .unwrap();
    assert_eq!((finished.width, finished.height), (600, 400));
    assert_eq!(finished.pixels, expected.pixels);
}

#[test]
fn sc11_c6a_phone_feed_carries_current_allowance() {
    use psm_core::{ports::clock::Clock, services::phone_view::phone_view};
    let (a, photo, _) = app(0.3);
    wide_plate(&a, photo);
    let session = a.store().photo(photo).unwrap().session_id;
    let feed = phone_view(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        Shape::Square,
        Some(session),
        a.clock.now_ms(),
    )
    .unwrap();
    let serialized = serde_json::to_value(feed).unwrap();
    assert_eq!(
        serialized["session"]["shots"][0]["photo"]["composition"]["allowance"],
        json!({"left": 0.3, "right": 0.0, "top": 0.0, "bottom": 0.0})
    );
}

#[test]
fn sc11_f1_a_framing_past_the_edge_survives_the_app_start_unchanged() {
    let (mut a, photo, _) = app(0.3);
    wide_plate(&a, photo);
    outside(&a, photo, -0.2);
    let before = a.composition(photo).unwrap();
    a.restart_with_startup().unwrap();
    let after = a.composition(photo).unwrap();
    assert_eq!(
        after.rect,
        Some(Rect {
            x: -0.2,
            y: 0.2,
            w: 0.5,
            h: 0.5
        })
    );
    assert_eq!(after.rect, before.rect);
    assert_eq!(
        (after.state, after.review_reason),
        (CompositionState::Ok, None)
    );
}

#[test]
fn sc11_f2_undo_restores_a_framing_past_the_edge() {
    let (a, photo, _) = app(0.3);
    wide_plate(&a, photo);
    outside(&a, photo, -0.2);
    outside(&a, photo, 0.1);
    let session = a.store().photo(photo).unwrap().session_id;
    a.history().undo(session).unwrap();
    let after = a.composition(photo).unwrap();
    assert_eq!(
        after.rect,
        Some(Rect {
            x: -0.2,
            y: 0.2,
            w: 0.5,
            h: 0.5
        })
    );
    assert_eq!(after.state, CompositionState::Ok);
}
