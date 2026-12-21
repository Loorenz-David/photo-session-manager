//! SC5: the stored shadow ratio, remembered evening, the wide plate's set outline and the
//! audited extension. All scenes are synthetic and all renders use TestApp's real lane.
use psm_core::{
    domain::{
        develop::{FinishedPixels, LanePurpose, Layer, LayerName},
        studio::{CheckReason, CleanupPreset, CleanupStatus, RegistrationOutcome},
    },
    mechanisms::{canon::canon, develop::hash12, studio_cleanup::effective_evening},
    ports::{clock::Clock, develop::DevelopLane, store::Store, studio::StudioStore},
};
use psm_infra::media_store::DerivedFiles;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;

fn app() -> TestApp {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development":{"source":"native","shadow_previews":false}}))
        .unwrap();
    a
}
fn studio(a: &TestApp) -> psm_core::services::studio::StudioService {
    psm_integrations::studio::service_of_app(&a.app)
}
fn session(a: &TestApp, sku: &str) -> i64 {
    let s = a
        .items()
        .create_local(sku, sku, "Table", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    s
}
fn shoot(a: &TestApp, sku: &str, name: &str, scene: &SyntheticScene) -> (i64, String) {
    let path = scene.write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    let id = rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [&raw], |r| {
            r.get(0)
        })
        .unwrap();
    (id, raw)
}
fn plate(a: &TestApp, sku: &str, scene: &SyntheticScene) {
    let s = a.app.store.active_session_id().unwrap().unwrap();
    studio(a).arm(s).unwrap();
    let path = scene.write(&a.capture_root().join(sku), "PLATE").unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &["PLATE"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    assert!(studio(a).get().unwrap().wide_plate.plate_id.is_some());
}
fn enable(a: &TestApp, id: i64) {
    let set = studio(a).active_set().unwrap();
    a.app
        .store
        .cleanup_enable(id, set.id, true, a.clock.now_ms())
        .unwrap();
    a.tick(0).unwrap();
}
fn output(a: &TestApp, id: i64) -> (String, Vec<u16>) {
    let start = a.app.develop_service.output_start(id).unwrap();
    let key = start.render_key.clone();
    let finished = a
        .develop
        .runtime
        .render_now(id, LanePurpose::Output, start.spec)
        .unwrap();
    let FinishedPixels::Rgba16(words) = finished.pixels else {
        panic!("output is 16-bit");
    };
    (key, words)
}
fn pixel(words: &[u16], w: u32, x: u32, y: u32) -> [f64; 3] {
    let i = ((y * w + x) * 4) as usize;
    [0, 1, 2].map(|c| {
        let s = f64::from(words[i + c]) / 65535.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    })
}
fn y(words: &[u16], w: u32, x: u32, yy: u32) -> f64 {
    let p = pixel(words, w, x, yy);
    0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
}
/// The fake engine adds every integer control outside its colour set to the output as an offset
/// (16/65535 per step); the default sharpening radius (100) would lift a measured white by 0.024.
/// The radius at its minimum (10) keeps that offset at 0.0024 for the exact-white checks.
fn minimum_sharpening(a: &TestApp, id: i64) {
    let radius: Layer = [("sharpening_radius".into(), json!(10))].into();
    a.app
        .develop_service
        .adjust(id, LayerName::Global, &radius, None)
        .unwrap();
    a.tick(0).unwrap();
}
fn floor_scene() -> SyntheticScene {
    SyntheticScene::lit_floor(640, 400, 0.9, 0.6, Some((80, 280, 60, 35, 0.7)), false)
        .with_piece(220, 110, 180, 180)
}

/// SC5·C1(b): the same floor yields the exact same 16-bit S words with or without a wide plate
/// that registers. The floor carries feature squares (so the plate registers) but no stand or
/// wall, and the set's outline is the whole frame (a person's outline), so the carried region
/// covers the photo's whole floor and the fit's domain (L15) is the same in both sets.
#[test]
fn sc5_c1b_shadow_words_do_not_depend_on_wide_plate() {
    let floor =
        |shadow| SyntheticScene::lit_floor(640, 400, 0.9, 0.7, shadow, true).with_features();
    let scene = floor(Some((80, 280, 60, 35, 0.6))).with_piece(220, 110, 180, 180);
    let a = app();
    session(&a, "SC5-S0");
    let (id, raw) = shoot(&a, "SC5-S0", "PHOTO", &scene);
    enable(&a, id);
    let row = a.app.store.photo_cleanup(id).unwrap().unwrap();
    let none = DerivedFiles(a.app.paths.clone())
        .read_shadow(&raw, hash12(row.decision_key.as_deref().unwrap()))
        .unwrap()
        .unwrap()
        .0;
    let b = app();
    session(&b, "SC5-S1");
    plate(&b, "SC5-S1", &floor(None));
    studio(&b)
        .set_outline(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]])
        .unwrap();
    let (id, raw) = shoot(&b, "SC5-S1", "PHOTO", &scene);
    enable(&b, id);
    let wide = studio(&b).get().unwrap().wide_plate.plate_id.unwrap();
    let registration = studio(&b).registration(id, wide).unwrap().unwrap();
    assert!(
        matches!(registration.outcome, RegistrationOutcome::Registered { .. }),
        "{registration:?}"
    );
    let row = b.app.store.photo_cleanup(id).unwrap().unwrap();
    let key12 = hash12(row.decision_key.as_deref().unwrap());
    let files = DerivedFiles(b.app.paths.clone());
    let decided: psm_core::domain::studio::Decisions =
        serde_json::from_slice(&files.read_decisions(&raw, key12).unwrap().unwrap()).unwrap();
    let carried = decided.set_region.expect("the outline was carried");
    let covered: u32 = carried.runs.iter().map(|run| run[2] - run[1]).sum();
    assert_eq!(
        covered,
        carried.width * carried.height,
        "the outline covers the photo"
    );
    let with = files.read_shadow(&raw, key12).unwrap().unwrap().0;
    assert_eq!(none, with);
}

/// SC5·C2(a): flat-field division keeps the cast shadow and follows exposure.
#[test]
fn sc5_c2a_evened_floor_and_shadow_follow_exposure() {
    let a = app();
    session(&a, "SC5-EVEN");
    studio(&a).set_even_background(true).unwrap();
    let (id, _) = shoot(&a, "SC5-EVEN", "PHOTO", &floor_scene());
    enable(&a, id);
    minimum_sharpening(&a, id);
    let (_, pixels) = output(&a, id);
    let decision = a
        .app
        .store
        .photo_cleanup(id)
        .unwrap()
        .unwrap()
        .decision_key
        .unwrap();
    let raw = a.app.store.photo(id).unwrap().raw_path;
    let bytes = DerivedFiles(a.app.paths.clone())
        .read_decisions(&raw, hash12(&decision))
        .unwrap()
        .unwrap();
    let decided: psm_core::domain::studio::Decisions = serde_json::from_slice(&bytes).unwrap();
    let levels = [
        y(&pixels, 640, 20, 350),
        y(&pixels, 640, 180, 350),
        y(&pixels, 640, 540, 350),
    ];
    let spread = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - levels.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(spread <= 0.018, "{levels:?}");
    assert!(
        (y(&pixels, 640, 110, 300) - 0.63).abs() <= 0.027,
        "shadow {}, levels {levels:?}, surface {:?}",
        y(&pixels, 640, 110, 300),
        decided.surface
    );
    assert_eq!(
        studio(&a).cleanup_get(id).unwrap().status,
        Some(CleanupStatus::Applied)
    );
    // A lower-light copy leaves headroom in the 16-bit encoded output for the EV check.
    let b = app();
    session(&b, "SC5-EV");
    studio(&b).set_reference_white([0.4; 3]).unwrap();
    studio(&b).set_even_background(true).unwrap();
    let darker =
        SyntheticScene::lit_floor(640, 400, 0.3, 0.2, None, false).with_piece(220, 110, 180, 180);
    let (other, _) = shoot(&b, "SC5-EV", "PHOTO", &darker);
    enable(&b, other);
    minimum_sharpening(&b, other);
    let (_, base) = output(&b, other);
    let before = y(&base, 640, 20, 350);
    let changes: Layer = [("exposure".into(), json!(100))].into();
    b.app
        .develop_service
        .adjust(
            other,
            LayerName::Global,
            &changes,
            Some("sc5-exposure".into()),
        )
        .unwrap();
    let (_, later) = output(&b, other);
    assert!((y(&later, 640, 20, 350) / before - 2.0).abs() < 0.06);
}

/// SC5·C2(a), L30 (N17): rollers removed on a floor darker than the reference white (linear
/// 0.7); with the set's Even background on, the rebuilt roller regions are evened with the open
/// floor (linear Y within 3 % of it), and the clean-up applies.
#[test]
fn sc5_c2a_rebuilt_rollers_are_evened_with_the_floor() {
    use psm_core::domain::studio::{ColourParams, LocationParams, RollerKindDraft, RollerParams};
    const RED: [u8; 3] = [250, 20, 20];
    const VIOLET: [u8; 3] = [137, 54, 179];
    // SC4's table and rollers: top 400…880 × 300…560, legs to y 640, rollers 640…664.
    let rollers = [(412u32, 452u32), (828, 868)];
    let mut scene = SyntheticScene::lit_floor(1280, 800, 0.7, 0.7, None, false)
        .with_field(400, 300, 480, 260, RED)
        .with_field(420, 560, 24, 80, RED)
        .with_field(836, 560, 24, 80, RED);
    for (x0, x1) in rollers {
        scene = scene.with_field(x0, 640, x1 - x0, 24, VIOLET);
    }
    let a = app();
    let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
    a.app
        .store
        .roller_kind_insert(
            set.id,
            &RollerKindDraft {
                name: "Violet roller".into(),
                height_mm: 60.0,
                finders: vec!["colour".into(), "location".into()],
                params: RollerParams {
                    colour: Some(ColourParams {
                        hue_from: 270.0,
                        hue_to: 290.0,
                        min_saturation: 0.3,
                    }),
                    location: Some(LocationParams { radius_px: 60.0 }),
                    ..RollerParams::default()
                },
                threshold: None,
            },
        )
        .unwrap();
    session(&a, "SC5-ROLL");
    studio(&a).set_even_background(true).unwrap();
    let (id, _) = shoot(&a, "SC5-ROLL", "PHOTO", &scene);
    enable(&a, id);
    let view = studio(&a).cleanup_get(id).unwrap();
    assert_eq!(view.status, Some(CleanupStatus::Applied), "{view:?}");
    minimum_sharpening(&a, id);
    let (_, pixels) = output(&a, id);
    let w = 1280;
    let mut open = 0.0;
    for yy in 640..664 {
        for x in 1000..1100 {
            open += y(&pixels, w, x, yy);
        }
    }
    let open = open / (24.0 * 100.0);
    assert!((open - 0.9).abs() <= 0.027, "open floor {open}");
    // The roller regions on the outer side of each leg (the legs now reach down to y 664; the
    // floor between the feet is the shift's strip, rebuilt from the analysis rendition).
    for (x0, x1) in [
        (rollers[0].0, rollers[0].0 + 6),
        (rollers[1].1 - 6, rollers[1].1),
    ] {
        for yy in 640..664 {
            for x in x0..x1 {
                let v = y(&pixels, w, x, yy);
                assert!(
                    (v - open).abs() <= 0.03 * open,
                    "roller region {x},{yy}: {v} vs open floor {open}"
                );
            }
        }
    }
}

/// SC5·C2(b): no roller, switch off, no plate: the same bytes as clean-up off.
#[test]
fn sc5_c2b_switch_off_keeps_the_10k_bytes() {
    let a = app();
    session(&a, "SC5-OFF");
    let (id, _) = shoot(&a, "SC5-OFF", "PHOTO", &floor_scene());
    enable(&a, id);
    let (_, on) = output(&a, id);
    let set = studio(&a).active_set().unwrap();
    a.app
        .store
        .cleanup_enable(id, set.id, false, a.clock.now_ms())
        .unwrap();
    a.app.develop_service.resolve(id).unwrap();
    let (_, off) = output(&a, id);
    assert_eq!(on, off);
}

/// SC5·C2(c): evening never changes a piece pixel.
#[test]
fn sc5_c2c_piece_pixels_remain_exact() {
    let a = app();
    session(&a, "SC5-PIECE");
    let (id, _) = shoot(&a, "SC5-PIECE", "PHOTO", &floor_scene());
    enable(&a, id);
    let (_, off) = output(&a, id);
    studio(&a).cleanup_set_evening(id, Some(true)).unwrap();
    a.tick(0).unwrap();
    let (_, on) = output(&a, id);
    for yy in 110..290 {
        for x in 220..400 {
            let i = ((yy * 640 + x) * 4) as usize;
            assert_eq!(&on[i..i + 4], &off[i..i + 4], "piece pixel {x},{yy}");
        }
    }
}

fn evening_case(name: &str, switch: bool, over: Option<bool>, expected: bool) {
    let a = app();
    session(&a, name);
    studio(&a).set_even_background(switch).unwrap();
    let (id, _) = shoot(&a, name, "PHOTO", &floor_scene());
    enable(&a, id);
    if let Some(value) = over {
        studio(&a).cleanup_set_evening(id, Some(value)).unwrap();
    }
    assert_eq!(effective_evening(over, None, switch), expected);
    assert_eq!(studio(&a).cleanup_get(id).unwrap().evening, expected);
}
#[test]
fn sc5_c3a_switch_off_no_override() {
    evening_case("SC5-C3A", false, None, false)
}
#[test]
fn sc5_c3b_switch_on_no_override() {
    evening_case("SC5-C3B", true, None, true)
}
#[test]
fn sc5_c3c_false_override() {
    evening_case("SC5-C3C", true, Some(false), false)
}
#[test]
fn sc5_c3d_true_override() {
    evening_case("SC5-C3D", false, Some(true), true)
}
#[test]
fn sc5_c3e_clearing_override_follows_switch() {
    let a = app();
    session(&a, "SC5-C3E");
    studio(&a).set_even_background(true).unwrap();
    let (id, _) = shoot(&a, "SC5-C3E", "PHOTO", &floor_scene());
    enable(&a, id);
    studio(&a).cleanup_set_evening(id, Some(false)).unwrap();
    let view = studio(&a).cleanup_set_evening(id, None).unwrap();
    assert!(effective_evening(None, None, true));
    assert_eq!((view.even_override, view.evening), (None, true));
}

/// SC5·C3(f): the set switch survives a rebuild of the app over the same store.
#[test]
fn sc5_c3f_switch_survives_restart() {
    let a = app();
    studio(&a).set_even_background(true).unwrap();
    let b = std::sync::Arc::new(psm_infra::sqlite::store::SqliteStore::open(&a.app.paths).unwrap());
    let restarted = psm_core::services::studio::StudioService::new(
        b.clone(),
        b,
        a.app.events.clone(),
        a.clock.clone(),
    );
    assert!(restarted.get().unwrap().set.even_background);
}

/// SC5·C4(b): a hand outline replaces the automatic one, moves the set revision and announces it.
#[test]
fn sc5_c4b_person_outline_replaces_automatic() {
    let a = app();
    session(&a, "SC5-OUTLINE");
    plate(
        &a,
        "SC5-OUTLINE",
        &SyntheticScene::set_with_surroundings(640, 400, false),
    );
    let before = studio(&a).active_set().unwrap();
    assert!(before.set_region.is_some());
    let points = vec![[0.1, 0.2], [0.8, 0.2], [0.8, 0.9], [0.1, 0.9]];
    let old_events = a.events.0.lock().unwrap().len();
    let after = studio(&a).set_outline(points.clone()).unwrap();
    assert_eq!(after.set.set_region, Some(points));
    assert_eq!(after.set.rev, before.rev + 1);
    assert!(
        a.events.0.lock().unwrap()[old_events..]
            .iter()
            .any(|e| matches!(e, psm_core::events::AppEvent::StudioChanged))
    );
}

/// SC5·C4(b), L27: reference white is validated and persisted as a set revision.
#[test]
fn sc5_c4b_reference_white_is_a_validated_set_revision() {
    let a = app();
    let before = studio(&a).active_set().unwrap();
    let bad = studio(&a).set_reference_white([0.0, 0.9, 0.9]);
    assert!(matches!(bad, Err(psm_core::Error::InvalidData(_))));
    let value = [0.8, 0.85, 0.9];
    let after = studio(&a).set_reference_white(value).unwrap();
    assert_eq!(after.set.reference_white, value);
    assert_eq!(after.set.rev, before.rev + 1);
}

fn registered_pair(name: &str) -> (TestApp, i64) {
    registered_on(
        name,
        SyntheticScene::lit_floor(640, 400, 0.9, 0.9, None, true),
        false,
    )
}

/// C5(a)'s set with surroundings on `floor`, the set's Even background at `even`.
fn registered_on(name: &str, floor: SyntheticScene, even: bool) -> (TestApp, i64) {
    let a = app();
    session(&a, name);
    if even {
        studio(&a).set_even_background(true).unwrap();
    }
    plate(&a, name, &floor.clone().with_surroundings(false));
    let (id, _) = shoot(&a, name, "PHOTO", &floor.with_surroundings(true));
    enable(&a, id);
    let wide = studio(&a).get().unwrap().wide_plate.plate_id.unwrap();
    let registration = studio(&a).registration(id, wide).unwrap().unwrap();
    assert!(
        matches!(registration.outcome, RegistrationOutcome::Registered { .. }),
        "{registration:?}"
    );
    (a, id)
}

/// SC5·C5(a): the stand and grey wall are replaced by the set, while the piece remains exact.
#[test]
fn sc5_c5a_set_continues_over_stand_and_wall() {
    let (a, id) = registered_pair("SC5-EXTEND");
    let (_, clean) = output(&a, id);
    let row = studio(&a).cleanup_get(id).unwrap();
    assert_eq!(row.status, Some(CleanupStatus::Applied));
    assert!(!row.reasons.contains(&CheckReason::OutsideZone));
    let set = studio(&a).active_set().unwrap();
    a.app
        .store
        .cleanup_enable(id, set.id, false, a.clock.now_ms())
        .unwrap();
    a.app.develop_service.resolve(id).unwrap();
    let (_, plain) = output(&a, id);
    let mean = |words: &[u16], xs: std::ops::Range<u32>| {
        let mut sum = 0.0;
        let mut n = 0.0;
        for yy in 300..360 {
            for x in xs.clone() {
                sum += y(words, 640, x, yy);
                n += 1.0;
            }
        }
        sum / n
    };
    for (off, adjacent) in [(0..30, 30..43), (460..640, 447..460)] {
        assert!(
            mean(&plain, off.clone()) < 0.4,
            "the off-set fixture is visible"
        );
        let a = mean(&clean, adjacent);
        let b = mean(&clean, off);
        assert!((a - b).abs() <= 0.03 * a, "replaced {b}, adjacent {a}");
    }
    for yy in 0..400 {
        for x in (0..30).chain(460..640) {
            let rgb = pixel(&clean, 640, x, yy);
            assert!(
                rgb.iter().all(|v| *v > 0.5),
                "off-set colour at {x},{yy}: {rgb:?}"
            );
            assert!(
                (rgb[0] - rgb[2]).abs() < 0.03,
                "wall colour remained at {x},{yy}: {rgb:?}"
            );
        }
    }
    for yy in 135..265 {
        for x in 220..420 {
            let i = ((yy * 640 + x) * 4) as usize;
            assert_eq!(&clean[i..i + 4], &plain[i..i + 4], "piece pixel {x},{yy}");
        }
    }
}

/// SC5·C5(a) with Even background on (review r1 F1): on a floor falling from 0.9 to 0.6 the
/// replaced area continues the evened set's level, not the floor's fall-off.
#[test]
fn sc5_c5a_evened_set_continues_without_the_fall_off() {
    let (a, id) = registered_on(
        "SC5-EXTEND-EVEN",
        SyntheticScene::lit_floor(640, 400, 0.9, 0.6, None, true),
        true,
    );
    let (_, clean) = output(&a, id);
    let row = studio(&a).cleanup_get(id).unwrap();
    assert!(row.evening);
    assert_eq!(row.status, Some(CleanupStatus::Applied));
    let mean = |xs: std::ops::Range<u32>| {
        let mut sum = 0.0;
        let mut n = 0.0;
        for yy in 300..360 {
            for x in xs.clone() {
                sum += y(&clean, 640, x, yy);
                n += 1.0;
            }
        }
        sum / n
    };
    let adjacent = mean(447..460);
    for replaced in [460..640, 610..640] {
        let b = mean(replaced.clone());
        assert!(
            (adjacent - b).abs() <= 0.03 * adjacent,
            "replaced {replaced:?} {b}, adjacent evened set {adjacent}"
        );
    }
}

fn no_extension_preset(a: &TestApp) {
    use psm_core::services::templates::TemplatesService;
    use psm_infra::imaging::ImageOpsImpl;
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create("Table").unwrap();
    let t = templates.container_add(t.id, None).unwrap();
    templates
        .container_cleanup_set(
            t.containers[0].id,
            Some(CleanupPreset {
                rollers: true,
                set_extension: false,
                margins: None,
            }),
        )
        .unwrap();
}

/// SC5·C5(b): a shot whose preset disables set extension keeps the off-set pixels.
#[test]
fn sc5_c5b_shot_preset_disables_extension() {
    let a = app();
    no_extension_preset(&a);
    session(&a, "SC5-NOEXT");
    plate(
        &a,
        "SC5-NOEXT",
        &SyntheticScene::set_with_surroundings(640, 400, false),
    );
    let (id, _) = shoot(
        &a,
        "SC5-NOEXT",
        "PHOTO",
        &SyntheticScene::set_with_surroundings(640, 400, true),
    );
    assert!(
        a.app
            .store
            .photo_place_row(id)
            .unwrap()
            .and_then(|r| r.slot)
            .is_some()
    );
    enable(&a, id);
    let (_, clean) = output(&a, id);
    assert!(y(&clean, 640, 12, 330) < 0.4);
    assert!(y(&clean, 640, 600, 330) < 0.4);
    let set = studio(&a).active_set().unwrap();
    a.app
        .store
        .cleanup_enable(id, set.id, false, a.clock.now_ms())
        .unwrap();
    a.app.develop_service.resolve(id).unwrap();
    let (_, off) = output(&a, id);
    assert_eq!(clean, off);
}

/// SC5·C5(c): equal render keys make equal pixels; exposure moves only the render key.
#[test]
fn sc5_c5c_seed_follows_render_key_without_redeciding() {
    let (a, id) = registered_pair("SC5-SEED");
    let decision = a
        .app
        .store
        .photo_cleanup(id)
        .unwrap()
        .unwrap()
        .decision_key
        .unwrap();
    let (first_key, first) = output(&a, id);
    let (second_key, second) = output(&a, id);
    assert_eq!(first_key, second_key);
    assert_eq!(first, second);
    let changes: Layer = [("exposure".into(), json!(50))].into();
    a.app
        .develop_service
        .adjust(id, LayerName::Global, &changes, Some("sc5-key".into()))
        .unwrap();
    let (third_key, _) = output(&a, id);
    assert_ne!(third_key, first_key);
    assert_eq!(
        a.app
            .store
            .photo_cleanup(id)
            .unwrap()
            .unwrap()
            .decision_key
            .as_deref(),
        Some(decision.as_str())
    );
}

/// SC5·C6(a): a wide plate with no registerable features produces Check clean-up.
#[test]
fn sc5_c6a_unregistered_outline_is_check() {
    let a = app();
    session(&a, "SC5-UNKNOWN");
    plate(
        &a,
        "SC5-UNKNOWN",
        &SyntheticScene::lit_floor(640, 400, 0.9, 0.9, None, false),
    );
    let (id, _) = shoot(
        &a,
        "SC5-UNKNOWN",
        "PHOTO",
        &SyntheticScene::lit_floor(640, 400, 0.9, 0.9, None, false).with_piece(220, 110, 180, 180),
    );
    enable(&a, id);
    let view = studio(&a).cleanup_get(id).unwrap();
    assert_eq!(view.status, Some(CleanupStatus::Check));
    assert!(view.reasons.contains(&CheckReason::SetRegionUnknown));
}

/// SC5·C6(b): without a wide plate there is no extension reason.
#[test]
fn sc5_c6b_no_plate_has_no_set_region_reason() {
    let a = app();
    session(&a, "SC5-NOPLATE");
    let (id, _) = shoot(&a, "SC5-NOPLATE", "PHOTO", &floor_scene());
    enable(&a, id);
    let view = studio(&a).cleanup_get(id).unwrap();
    assert!(!view.reasons.contains(&CheckReason::SetRegionUnknown));
}

/// SC5·C7(a): a planted write in the Subject's protected 0.5% ring fails the audit.
#[test]
fn sc5_c7a_dilation_band_is_outside_the_audit_zone() {
    use psm_core::domain::{
        develop::{LinearFrame, LinearPixels},
        studio::Region,
    };
    use psm_infra::imaging::studio::{
        audit::{AuditFailure, audit},
        pixels::FramePlan,
    };
    let w = 100;
    let h = 100;
    let source = LinearFrame {
        width: w,
        height: h,
        pixels: LinearPixels::Rgba16Unorm(vec![32768; w as usize * h as usize * 4]),
        white_balance: (0, 0),
    };
    let mut cleaned = source.clone();
    let background = Region::from_fn(w, h, |x, y| {
        !(44..56).contains(&x) || !(44..56).contains(&y)
    });
    let plan = FramePlan::new(
        w,
        h,
        [w, h],
        &Region::rect(w, h, 45, 45, 55, 55),
        &Region::default(),
        &Region::default(),
        Vec::new(),
    )
    .with_background_zone(&background);
    if let LinearPixels::Rgba16Unorm(words) = &mut cleaned.pixels {
        words[((50 * w + 44) * 4) as usize] = 30000;
    }
    assert_eq!(
        audit(&cleaned, &source, &plan),
        Err(AuditFailure::OutsideZone { x: 44, y: 50 })
    );
}
