//! SC4 (`plans/SC4_decisions_and_audit.md`; book `10M` MC-SR10 §1–§6, MC-SR9 §8, MC-ND10 §1,
//! MC-ND11 §3; `10L` SRS2–SRS4, SR17; M-SR3, M-SR4, M-SR11; amended N14, N16): decisions are
//! made once by the `studio_cleanup` job and cached under their key; every render makes the
//! clean-up's pixels from them, inside the zone only; the audit drops a clean-up that wrote
//! outside it. Behaviour tests on `TestApp` with the fake engine and the fake analysis; C1(a),
//! C3(a), C3(c) and C6(a) are unit tests of `mechanisms::studio_cleanup`, C3(b), C4(a), C5(b)
//! and C5(a)'s unit part unit tests of `imaging::studio::{pixels, audit}`, C8(a) is in
//! `apps/desktop/src-tauri/src/ne_tests.rs` (`mod sc4`).
//!
//! Clean-up is switched on per photo through the store (SC4 interim rule, projection L4).
//! Scenes are 1280 × 800: the fake engine's preview and output are 1280 × 800, its analysis
//! rendition 2560 × 1600; the fake Subject mask is every pixel that is not the floor.
use psm_core::{
    domain::{
        develop::{
            FinishedPixels, LanePurpose, Layer, LayerName, LinearFrame, LinearPixels, PhotoDevelop,
            RenderPurpose,
        },
        studio::{
            CheckReason, CleanupPreset, CleanupStatus, ColourParams, LocationParams, PhotoCleanup,
            Region, RollerKindDraft, RollerParams,
        },
    },
    mechanisms::{
        canon::canon,
        develop::{hash12, render_key},
    },
    ports::{
        clock::Clock,
        develop::{DevelopLane, DevelopStore},
        studio::{MethodContext, StudioMethod, StudioStore},
    },
    services::{develop::ShadowStart, studio::StudioService},
};
use psm_infra::{imaging::studio::methods::SurroundMethod, media_store::DerivedFiles};
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;
use std::{path::PathBuf, sync::Arc};

// ---------------------------------------------------------------- scenes and kinds

const RED: [u8; 3] = [250, 20, 20];
/// HSV hue 280°, saturation 0.70.
const VIOLET: [u8; 3] = [137, 54, 179];
/// HSV hue 132°, saturation 0.70 (F6: far from red).
const GREEN: [u8; 3] = [54, 179, 80];
/// The two rollers in scene pixels `(x0, y0, x1, y1)`, ends exclusive: 40 × 24 under each leg.
const ROLLERS: [(u32, u32, u32, u32); 2] = [(412, 640, 452, 664), (828, 640, 868, 664)];

/// SC3's table: top 400…880 × 300…560, legs 24 px wide ending on `rollers` at y 640.
fn table(base: SyntheticScene, rollers: [Option<[u8; 3]>; 2]) -> SyntheticScene {
    let leg_end = if rollers[0].is_some() { 640 } else { 664 };
    let mut scene = base
        .with_field(400, 300, 480, 260, RED)
        .with_field(420, 560, 24, leg_end - 560, RED)
        .with_field(836, 560, 24, leg_end - 560, RED);
    for ((x0, y0, x1, y1), colour) in ROLLERS.into_iter().zip(rollers) {
        if let Some(colour) = colour {
            scene = scene.with_field(x0, y0, x1 - x0, y1 - y0, colour);
        }
    }
    scene
}
fn plain_table(rollers: [Option<[u8; 3]>; 2]) -> SyntheticScene {
    table(SyntheticScene::new(1280, 800), rollers)
}

/// A roller kind of the active set finding `hue` ± 10° by colour, gated by location.
fn add_kind(a: &TestApp, name: &str, hue: f64, radius: f64) -> i64 {
    let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
    a.app
        .store
        .roller_kind_insert(
            set.id,
            &RollerKindDraft {
                name: name.into(),
                height_mm: 60.0,
                finders: vec!["colour".into(), "location".into()],
                params: RollerParams {
                    colour: Some(ColourParams {
                        hue_from: hue - 10.0,
                        hue_to: hue + 10.0,
                        min_saturation: 0.3,
                    }),
                    location: Some(LocationParams { radius_px: radius }),
                    ..RollerParams::default()
                },
                threshold: None,
            },
        )
        .unwrap()
        .id
}

// ---------------------------------------------------------------- the app

fn app() -> TestApp {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    a
}

fn studio(a: &TestApp) -> StudioService {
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

/// `scene` arrives in the session folder `sku` and is developed natively; its id and RAW.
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

/// The SC4 interim switch (projection L4) through the store; on queues the photo's job, which
/// `tick` runs (decisions, the after-arrival audit, the re-resolve and the cleaned preview).
fn set_cleanup(a: &TestApp, id: i64, on: bool) {
    let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
    a.app
        .store
        .cleanup_enable(id, set.id, on, a.clock.now_ms())
        .unwrap();
    a.app.develop_service.resolve(id).unwrap();
    a.tick(0).unwrap();
}

/// A table photo with clean-up on, decided.
fn cleaned(a: &TestApp, sku: &str, scene: &SyntheticScene) -> (i64, String) {
    session(a, sku);
    let shot = shoot(a, sku, "PHOTO", scene);
    set_cleanup(a, shot.0, true);
    shot
}

fn row(a: &TestApp, id: i64) -> PhotoCleanup {
    a.app.store.photo_cleanup(id).unwrap().unwrap()
}

fn develop_row(a: &TestApp, id: i64) -> PhotoDevelop {
    a.app.develop_service.get(id).unwrap()
}

/// An output render now (the lane at purpose `output`, as `render_output` renders it): its
/// render key and 16-bit pixels.
fn output(a: &TestApp, id: i64) -> (String, Vec<u16>) {
    let start = a.app.develop_service.output_start(id).unwrap();
    let finished = a
        .develop
        .runtime
        .render_now(id, LanePurpose::Output, start.spec)
        .unwrap();
    assert_eq!((finished.width, finished.height), (1280, 800));
    let FinishedPixels::Rgba16(pixels) = finished.pixels else {
        panic!("an output is 16-bit");
    };
    (start.render_key, pixels)
}

/// A preview render now (the `develop_native` row's spec): its 8-bit pixels.
fn preview(a: &TestApp, id: i64) -> Vec<u8> {
    let ShadowStart::Render { spec, .. } = a.app.develop_service.shadow_start(id).unwrap() else {
        panic!("a native photo renders");
    };
    let finished = a
        .develop
        .runtime
        .render_now(id, LanePurpose::Background, *spec)
        .unwrap();
    let FinishedPixels::Rgba8(pixels) = finished.pixels else {
        panic!("a preview is 8-bit");
    };
    pixels
}

/// The same photo's output with clean-up off (projection L4: set off, then rendered), and the
/// switch back on.
fn output_off(a: &TestApp, id: i64) -> Vec<u16> {
    set_cleanup(a, id, false);
    let (key, pixels) = output(a, id);
    let resolved = develop_row(a, id).resolved_hash.unwrap();
    assert_eq!(key, render_key(&resolved, "off", RenderPurpose::Output));
    pixels
}

/// HSV hue (degrees) and saturation of an RGB triple.
fn hsv(rgb: [f64; 3]) -> (f64, f64) {
    let max = rgb.iter().cloned().fold(f64::MIN, f64::max);
    let min = rgb.iter().cloned().fold(f64::MAX, f64::min);
    let d = max - min;
    if max <= 0.0 || d <= 0.0 {
        return (0.0, 0.0);
    }
    let hue = if max == rgb[0] {
        60.0 * ((rgb[1] - rgb[2]) / d).rem_euclid(6.0)
    } else if max == rgb[1] {
        60.0 * ((rgb[2] - rgb[0]) / d + 2.0)
    } else {
        60.0 * ((rgb[0] - rgb[1]) / d + 4.0)
    };
    (hue, d / max)
}

/// F6: "roller colour" = inside the kind's hue window with its minimum saturation.
fn roller_coloured(pixels: &[u16], x: u32, y: u32, hue: f64) -> bool {
    let at = ((y * 1280 + x) * 4) as usize;
    let rgb = [0, 1, 2].map(|c| f64::from(pixels[at + c]));
    let (h, s) = hsv(rgb);
    s >= 0.3 && (h - hue).abs() <= 10.0
}

fn decision_file(a: &TestApp, raw: &str, key: &str) -> PathBuf {
    DerivedFiles(a.app.paths.clone()).decisions_path(raw, hash12(key))
}

fn diff_outside(a: &[u16], b: &[u16], inside: impl Fn(u32, u32) -> bool) -> Option<(u32, u32)> {
    for y in 0..800u32 {
        for x in 0..1280u32 {
            let at = ((y * 1280 + x) * 4) as usize;
            if !inside(x, y) && a[at..at + 4] != b[at..at + 4] {
                return Some((x, y));
            }
        }
    }
    None
}

// ---------------------------------------------------------------- C1(b)

/// SC4·C1(b) (L14): a cleaned photo, then `look_save` and an exposure change on it, its
/// `studio_cleanup` job queued again and run → `decision_key`, the decision file (name, bytes,
/// modification time) and the fake analysis's call count are unchanged; the cleaned preview
/// follows the exposure (the rebuilt floor brightens by the same factor as the floor beside it,
/// within 1 %).
#[test]
fn sc4_c1b_a_look_change_keeps_the_decisions_and_the_pixels_follow() {
    let a = app();
    add_kind(&a, "Violet roller", 280.0, 30.0);
    let (id, raw) = cleaned(&a, "SC4-C1", &plain_table([Some(VIOLET); 2]));
    let before = row(&a, id);
    assert_eq!(before.status, Some(CleanupStatus::Applied));
    let key = before.decision_key.clone().unwrap();
    let file = decision_file(&a, &raw, &key);
    let bytes = std::fs::read(&file).unwrap();
    let modified = std::fs::metadata(&file).unwrap().modified().unwrap();
    let calls = a.fake_analysis.calls();
    // The rebuilt floor: the left roller's columns beside the leg that lands there; the floor
    // beside it: a patch far from the zone.
    let mean = |pixels: &[u8], x0: u32, x1: u32, y0: u32, y1: u32| {
        let mut sum = 0.0;
        let mut n = 0.0;
        for y in y0..y1 {
            for x in x0..x1 {
                sum += f64::from(pixels[((y * 1280 + x) * 4) as usize]);
                n += 1.0;
            }
        }
        sum / n
    };
    let first = preview(&a, id);
    let (rebuilt0, floor0) = (
        mean(&first, 413, 418, 642, 662),
        mean(&first, 100, 200, 700, 760),
    );

    a.app.develop_service.save_as_look(id, "SC4 look").unwrap();
    let mut exposure = Layer::new();
    exposure.insert("exposure".into(), json!(50));
    a.app
        .develop_service
        .adjust(id, LayerName::Global, &exposure, None)
        .unwrap();
    a.app
        .store
        .enqueue_develop_job(
            "studio_cleanup",
            id,
            LanePurpose::StudioCleanup,
            0,
            a.clock.now_ms(),
        )
        .unwrap();
    a.tick(0).unwrap();

    let after = row(&a, id);
    assert_eq!(after.decision_key.as_deref(), Some(key.as_str()));
    assert_eq!(decision_file(&a, &raw, &key), file);
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert_eq!(
        std::fs::metadata(&file).unwrap().modified().unwrap(),
        modified
    );
    assert_eq!(a.fake_analysis.calls(), calls, "no analysis ran again");
    let second = preview(&a, id);
    let (rebuilt1, floor1) = (
        mean(&second, 413, 418, 642, 662),
        mean(&second, 100, 200, 700, 760),
    );
    assert!(
        floor1 > floor0 * 1.05,
        "the exposure brightens: {floor0} → {floor1}"
    );
    let (f_rebuilt, f_floor) = (rebuilt1 / rebuilt0, floor1 / floor0);
    assert!(
        (f_rebuilt - f_floor).abs() <= 0.01 * f_floor,
        "rebuilt × {f_rebuilt}, floor × {f_floor}"
    );
}

// ---------------------------------------------------------------- C2

/// SC4·C2(a): on a plain floor, one roller kind (two violet rollers) and two kinds (a violet
/// and a green roller) → in each output no pixel of a roller colour remains in the roller
/// regions; the audit passed (the render key carries the result hash); `status = applied`;
/// `methods` lists `surround@1` per region.
#[test]
fn sc4_c2a_rollers_are_removed_from_the_output() {
    for (sku, colours) in [
        ("SC4-ONE", [Some(VIOLET), Some(VIOLET)]),
        ("SC4-TWO", [Some(VIOLET), Some(GREEN)]),
    ] {
        let a = app();
        add_kind(&a, "Violet roller", 280.0, 30.0);
        if colours[1] == Some(GREEN) {
            add_kind(&a, "Green roller", 132.0, 30.0);
        }
        let (id, _) = cleaned(&a, sku, &plain_table(colours));
        let (key, pixels) = output(&a, id);
        let cleanup = row(&a, id);
        assert_eq!(cleanup.status, Some(CleanupStatus::Applied), "{sku}");
        assert!(cleanup.reasons.is_empty(), "{sku}: {:?}", cleanup.reasons);
        assert_eq!(
            cleanup.methods,
            vec![Some("surround@1".to_owned()); 2],
            "{sku}"
        );
        let resolved = develop_row(&a, id).resolved_hash.unwrap();
        let hash = cleanup.result_hash.clone().unwrap();
        assert_eq!(
            key,
            render_key(&resolved, &hash, RenderPurpose::Output),
            "{sku}: the audit passed, the clean-up stays"
        );
        for (roller, colour) in ROLLERS.iter().zip(colours) {
            let hue = if colour == Some(GREEN) { 132.0 } else { 280.0 };
            for y in roller.1..roller.3 {
                for x in roller.0..roller.2 {
                    assert!(
                        !roller_coloured(&pixels, x, y, hue),
                        "{sku}: roller colour left at ({x}, {y})"
                    );
                }
            }
        }
        // The piece moved down by the rollers' 24 px: each leg now reaches the floor line (the
        // rollers' base, y 663) and the table top's first rows are floor again.
        for leg in [431u32, 847] {
            let (h, s) =
                hsv([0, 1, 2].map(|c| f64::from(pixels[((663 * 1280 + leg) * 4 + c) as usize])));
            assert!(
                s > 0.5 && !(20.0..340.0).contains(&h),
                "{sku}: leg {leg} not on the floor line"
            );
        }
        let (_, s) =
            hsv([0, 1, 2].map(|c| f64::from(pixels[((305 * 1280 + 640) * 4 + c) as usize])));
        assert!(s < 0.1, "{sku}: the strip above the piece is floor");
        let off = output_off(&a, id);
        assert_ne!(off, pixels, "{sku}: the clean-up changed the output");
    }
}

/// SC4·C2(b) (PC-3): a scene with no roller → `status = none_found`; the output is
/// byte-identical to the same photo's output with clean-up off.
#[test]
fn sc4_c2b_nothing_found_renders_as_clean_up_off() {
    let a = app();
    add_kind(&a, "Violet roller", 280.0, 30.0);
    let (id, _) = cleaned(&a, "SC4-NONE", &plain_table([None, None]));
    let cleanup = row(&a, id);
    assert_eq!(cleanup.status, Some(CleanupStatus::NoneFound));
    assert!(cleanup.found.is_empty());
    let (_, pixels) = output(&a, id);
    assert_eq!(output_off(&a, id), pixels);
}

/// SC4·C2(c) (N14): violet rollers on a textured floor (the surround method unavailable) →
/// `status = check` with `no_method`; the piece is not shifted and the roller regions stay: the
/// output equals the clean-up-off output.
#[test]
fn sc4_c2c_a_textured_floor_gives_no_method() {
    let a = app();
    // The fake mask holds only the red piece on a textured floor: the rollers' feet are 24 px
    // (48 analysis px) below the legs' contact points, so the gate's radius is wider here.
    add_kind(&a, "Violet roller", 280.0, 60.0);
    let scene = table(
        SyntheticScene::textured_floor(1280, 800, 11),
        [Some(VIOLET); 2],
    );
    let (id, _) = cleaned(&a, "SC4-WOOD", &scene);
    let cleanup = row(&a, id);
    assert_eq!(cleanup.status, Some(CleanupStatus::Check));
    assert_eq!(cleanup.reasons, vec![CheckReason::NoMethod]);
    assert!(cleanup.found.len() >= 2, "{:?}", cleanup.found);
    assert!(cleanup.methods.iter().all(Option::is_none));
    let (_, pixels) = output(&a, id);
    assert_eq!(output_off(&a, id), pixels);
}

// ---------------------------------------------------------------- C3(d)

/// SC4·C3(d) (L1, L19; MC-SR9 §8, N16): a close-up on a plain floor whose Subject mask touches
/// two frame sides, one violet roller under it → `status = check`, `reasons = [mask_untrusted]`;
/// no roller colour remains in the roller region; every output pixel outside the roller region
/// dilated by 1 % equals the clean-up-off output (no shift, no contact shadow); the render key's
/// `cleanup` = `result_hash`. A Subject layer with exposure +1 leaves the output as it was
/// without the layer (the mask input is withheld).
#[test]
fn sc4_c3d_an_untrusted_mask_rebuilds_the_roller_only() {
    let a = app();
    add_kind(&a, "Violet roller", 280.0, 30.0);
    let scene = SyntheticScene::new(1280, 800)
        .with_field(0, 100, 1280, 400, RED)
        .with_field(600, 500, 40, 24, VIOLET);
    let (id, _) = cleaned(&a, "SC4-CLOSE", &scene);
    let cleanup = row(&a, id);
    assert_eq!(cleanup.status, Some(CleanupStatus::Check));
    assert_eq!(cleanup.reasons, vec![CheckReason::MaskUntrusted]);
    assert_eq!(cleanup.methods, vec![Some("surround@1".to_owned())]);
    let (key, pixels) = output(&a, id);
    let resolved = develop_row(&a, id).resolved_hash.unwrap();
    assert_eq!(
        key,
        render_key(
            &resolved,
            cleanup.result_hash.as_deref().unwrap(),
            RenderPurpose::Output
        )
    );
    for y in 500..524 {
        for x in 600..640 {
            assert!(!roller_coloured(&pixels, x, y, 280.0), "({x}, {y})");
        }
    }

    // 1 % of the long edge: 26 analysis px = 13 output px around the roller.
    let off = output_off(&a, id);
    let near = |x: u32, y: u32| (587..653).contains(&x) && (487..537).contains(&y);
    assert_eq!(diff_outside(&pixels, &off, near), None);
    assert_ne!(pixels, off, "the roller was rebuilt");

    // L19, with clean-up on again (the decision file is reused).
    set_cleanup(&a, id, true);
    let mut subject = Layer::new();
    subject.insert("exposure".into(), json!(100));
    a.app
        .develop_service
        .adjust(id, LayerName::Subject, &subject, None)
        .unwrap();
    a.tick(0).unwrap();
    let (layered_key, layered) = output(&a, id);
    assert_ne!(layered_key, key, "the layer changed the recipe");
    assert_eq!(layered, pixels, "Subject layers are not applied");
}

// ---------------------------------------------------------------- C5(a)

/// L12: a `surround` method that rebuilds its region and also writes one pixel outside it.
struct Leaky(u32);

impl StudioMethod for Leaky {
    fn name(&self) -> &'static str {
        "surround"
    }
    fn version(&self) -> u32 {
        self.0
    }
    fn available(&self, context: &MethodContext<'_>, region: &Region) -> bool {
        SurroundMethod.available(context, region)
    }
    fn rebuild(&self, frame: &mut LinearFrame, context: &MethodContext<'_>, region: &Region) {
        SurroundMethod.rebuild(frame, context, region);
        let at = ((5 * frame.width + 5) * 4) as usize;
        match &mut frame.pixels {
            LinearPixels::Rgba16Unorm(words) | LinearPixels::Rgba16Float(words) => {
                words[at] ^= 0x0100;
            }
        }
    }
}

/// SC4·C5(a) (L6, L12): a method that writes one pixel outside the zone → the after-arrival
/// audit fails; the photo is `check` with `outside_zone`; its preview and output equal the
/// clean-up-off render byte for byte; the render key's `cleanup` is `"off"`. The same at output
/// time (decided with the build's method, rendered with the leaky one): the output is the
/// uncleaned frame, the row becomes `check` + `outside_zone` and later renders use `"off"`.
#[test]
fn sc4_c5a_a_write_outside_the_zone_drops_the_clean_up() {
    // At the after-arrival run.
    let a = app();
    add_kind(&a, "Violet roller", 280.0, 30.0);
    a.develop
        .runtime
        .set_studio_methods(vec![Arc::new(Leaky(99))]);
    let (id, _) = cleaned(&a, "SC4-LEAK", &plain_table([Some(VIOLET); 2]));
    let cleanup = row(&a, id);
    assert_eq!(cleanup.status, Some(CleanupStatus::Check));
    assert_eq!(cleanup.reasons, vec![CheckReason::OutsideZone]);
    assert_eq!(cleanup.methods, vec![Some("surround@99".to_owned()); 2]);
    let stored = develop_row(&a, id);
    assert_eq!(
        stored.render_key.as_deref(),
        Some(
            render_key(
                stored.resolved_hash.as_deref().unwrap(),
                "off",
                RenderPurpose::Preview
            )
            .as_str()
        )
    );
    let (key, pixels) = output(&a, id);
    assert_eq!(
        key,
        render_key(
            stored.resolved_hash.as_deref().unwrap(),
            "off",
            RenderPurpose::Output
        )
    );
    let shown = preview(&a, id);
    let preview_file = std::fs::read(stored.preview_path.as_deref().unwrap()).unwrap();
    let off = output_off(&a, id);
    assert_eq!(pixels, off);
    assert_eq!(preview(&a, id), shown);
    assert_eq!(
        std::fs::read(develop_row(&a, id).preview_path.unwrap()).unwrap(),
        preview_file
    );

    // At output time.
    let b = app();
    add_kind(&b, "Violet roller", 280.0, 30.0);
    let (id, _) = cleaned(&b, "SC4-LATE", &plain_table([Some(VIOLET); 2]));
    assert_eq!(row(&b, id).status, Some(CleanupStatus::Applied));
    b.develop
        .runtime
        .set_studio_methods(vec![Arc::new(Leaky(1))]);
    let (cleaned_key, uncleaned) = output(&b, id);
    let dropped = row(&b, id);
    assert_eq!(dropped.status, Some(CleanupStatus::Check));
    assert_eq!(dropped.reasons, vec![CheckReason::OutsideZone]);
    let resolved = develop_row(&b, id).resolved_hash.unwrap();
    assert_eq!(
        cleaned_key,
        render_key(
            &resolved,
            dropped.result_hash.as_deref().unwrap(),
            RenderPurpose::Output
        ),
        "rendered from the cleaned spec"
    );
    assert_eq!(
        develop_row(&b, id).render_key.as_deref(),
        Some(render_key(&resolved, "off", RenderPurpose::Preview).as_str()),
        "the stored key's clean-up is off"
    );
    let (later_key, later) = output(&b, id);
    assert_eq!(
        later_key,
        render_key(&resolved, "off", RenderPurpose::Output)
    );
    assert_eq!(later, uncleaned);
    assert_eq!(output_off(&b, id), uncleaned);
}

// ---------------------------------------------------------------- C7

/// C2(a)'s scene in a set with a wide plate; the photo and the plate's RAW.
fn with_plate() -> (TestApp, i64, String, String) {
    let a = app();
    // SC5 projection L5: this SC4 roller fixture has no set extension, so its Applied outcome
    // continues to measure only the rebuilt roller and the piece shift.
    {
        use psm_core::services::templates::TemplatesService;
        use psm_infra::imaging::ImageOpsImpl;
        let templates = TemplatesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            a.app.paths.root.join("templates"),
        );
        let template = templates.create("Table").unwrap();
        let template = templates.container_add(template.id, None).unwrap();
        templates
            .container_cleanup_set(
                template.containers[0].id,
                Some(CleanupPreset {
                    rollers: true,
                    set_extension: false,
                    margins: None,
                }),
            )
            .unwrap();
    }
    add_kind(&a, "Violet roller", 280.0, 30.0);
    let s = session(&a, "SC4-PLATE");
    studio(&a).arm(s).unwrap();
    // The plate is diverted at arrival (no photo row).
    let path = SyntheticScene::new(1280, 800)
        .write(&a.capture_root().join("SC4-PLATE"), "PLATE")
        .unwrap();
    let plate_raw = canon(&path).unwrap();
    a.fake.add_image(&plate_raw, &["PLATE"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    assert!(studio(&a).get().unwrap().wide_plate.plate_id.is_some());
    let (id, raw) = shoot(&a, "SC4-PLATE", "PHOTO", &plain_table([Some(VIOLET); 2]));
    set_cleanup(&a, id, true);
    (a, id, raw, plate_raw)
}

/// SC4·C7(a) (N14, L16): the engine requests of one cleaned photo's preview and output render,
/// in a set with a wide plate → `status = applied`, and the fake engine receives no develop
/// request for any plate.
#[test]
fn sc4_c7a_no_plate_is_developed() {
    let (a, id, raw, plate_raw) = with_plate();
    let cleanup = row(&a, id);
    assert_eq!(cleanup.status, Some(CleanupStatus::Applied));
    let plate = studio(&a).get().unwrap().wide_plate.plate_id;
    assert_eq!(cleanup.wide_plate_id, plate);
    let before = a.fake_engine.started().len();
    preview(&a, id);
    output(&a, id);
    let started = a.fake_engine.started();
    assert_eq!(started.len(), before + 2);
    for request in &started {
        assert_ne!(
            request.raw.as_path(),
            std::path::Path::new(&plate_raw),
            "a plate was developed"
        );
    }
    assert!(
        started[before..]
            .iter()
            .all(|r| r.raw.as_path() == std::path::Path::new(&raw))
    );
}

/// SC4·C7(b) (L13): a preview and an output of one cleaned photo → across both renders the
/// fake analysis's call count, the `plate_registrations` row (`at`), the decision file (bytes,
/// modification time) and `photo_cleanup.updated_at` are unchanged, and both render keys carry
/// the same `result_hash`.
#[test]
fn sc4_c7b_renders_read_the_decisions_and_run_nothing() {
    let (a, id, raw, _) = with_plate();
    let cleanup = row(&a, id);
    let plate = studio(&a).get().unwrap().wide_plate.plate_id.unwrap();
    let registered = studio(&a).registration(id, plate).unwrap().unwrap().at;
    let file = decision_file(&a, &raw, cleanup.decision_key.as_deref().unwrap());
    let (bytes, modified) = (
        std::fs::read(&file).unwrap(),
        std::fs::metadata(&file).unwrap().modified().unwrap(),
    );
    let calls = a.fake_analysis.calls();

    preview(&a, id);
    let (output_key, _) = output(&a, id);

    assert_eq!(a.fake_analysis.calls(), calls);
    assert_eq!(
        studio(&a).registration(id, plate).unwrap().unwrap().at,
        registered
    );
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert_eq!(
        std::fs::metadata(&file).unwrap().modified().unwrap(),
        modified
    );
    let after = row(&a, id);
    assert_eq!(after.updated_at, cleanup.updated_at);
    let hash = after.result_hash.unwrap();
    let develop = develop_row(&a, id);
    let resolved = develop.resolved_hash.unwrap();
    assert_eq!(
        develop.render_key.unwrap(),
        render_key(&resolved, &hash, RenderPurpose::Preview)
    );
    assert_eq!(
        output_key,
        render_key(&resolved, &hash, RenderPurpose::Output)
    );
}
