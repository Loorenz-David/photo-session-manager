//! SC3 (`plans/SC3_finders_and_methods.md`; book `10M` MC-SR9, `10L` SR8, SR11, SR17, SR18,
//! §Domain model; M-SR10; amended N14, N16): the finders on synthetic scenes, the untrusted-mask
//! close-up (orchestrator note, N16), Mark roller and the shot clean-up preset. Rows C1(a) and
//! C6(a) through Tauri's IPC are in `apps/desktop/src-tauri/src/ne_tests.rs` (`mod sc3`); C2, C3,
//! C5 (m1/m2) are unit tests of `mechanisms::studio_cleanup`; C5 (surround), C6(b), C6(c) unit
//! tests of `imaging::studio::methods`.
//!
//! Scenes are 1280 × 800, so the fake analysis rendition is 2560 × 1600 and every scene pixel is
//! a 2 × 2 block of analysis pixels; the fake Subject mask is every pixel that is not the floor.
use psm_core::{
    Error,
    domain::{
        develop::{AnalysisRendition, Mask},
        studio::{
            CleanupPreset, ColourParams, LocationParams, Margins, MarkBox, MaskTrust, Region,
            RemovableRole, RollerKind, RollerKindDraft, RollerParams, ShapeParams, StudioCandidate,
        },
        template::{FramePosition, Presets},
    },
    mechanisms::{
        canon::canon,
        studio_cleanup::{accepted, contact_points, location_gate, mask_untrusted},
    },
    ports::{
        develop::Analysis,
        studio::{StudioFinder, StudioStore},
    },
    services::{
        studio::StudioService,
        template_rules::{ShotChangeInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::{
    ImageOpsImpl,
    studio::finders::{ColourFinder, ShapeFinder},
};
use psm_testkit::{
    TestApp,
    fake_develop::{FakeAnalysis, SyntheticScene},
};

// ---------------------------------------------------------------- scenes

const RED: [u8; 3] = [250, 20, 20];
/// HSV hue 280°, saturation 0.70.
const VIOLET: [u8; 3] = [137, 54, 179];
const GREY_ROLLER: [u8; 3] = [70, 70, 70];
/// The two rollers in scene pixels `(x0, y0, x1, y1)`, ends exclusive: 40 × 24 under each leg.
const ROLLERS: [(u32, u32, u32, u32); 2] = [(412, 640, 452, 664), (828, 640, 868, 664)];

/// A table: its top 400…880 × 300…560 and two legs 24 px wide; the legs end at y 640 on
/// `rollers` of that colour, or reach the floor (y 664) without rollers.
fn table(rollers: Option<[u8; 3]>) -> SyntheticScene {
    let leg_end = if rollers.is_some() { 640 } else { 664 };
    let mut scene = SyntheticScene::new(1280, 800)
        .with_field(400, 300, 480, 260, RED)
        .with_field(420, 560, 24, leg_end - 560, RED)
        .with_field(836, 560, 24, leg_end - 560, RED);
    if let Some(colour) = rollers {
        for (x0, y0, x1, y1) in ROLLERS {
            scene = scene.with_field(x0, y0, x1 - x0, y1 - y0, colour);
        }
    }
    scene
}

/// The scene's analysis rendition and Subject mask through the fake analysis.
fn analyse(scene: &SyntheticScene) -> (AnalysisRendition, Mask) {
    let dir = tempfile::tempdir().unwrap();
    let raw = scene.write(dir.path(), "SC3").unwrap();
    let analysis = FakeAnalysis::default();
    let image = analysis.rendition(&raw).unwrap();
    let mask = analysis.subject_mask(&image).unwrap();
    assert_eq!((image.width, image.height), (2560, 1600));
    (image, mask)
}

/// A scene rectangle at analysis size.
fn drawn(r: (u32, u32, u32, u32)) -> Region {
    Region::rect(2560, 1600, r.0 * 2, r.1 * 2, r.2 * 2, r.3 * 2)
}

fn kind(finders: &[&str], params: RollerParams) -> RollerKind {
    RollerKind {
        id: 7,
        set_id: 1,
        name: "Violet roller".into(),
        role: RemovableRole::Roller,
        height_mm: 60.0,
        finders: finders.iter().map(|f| (*f).to_owned()).collect(),
        params,
        threshold: 0.8,
        rev: 1,
    }
}
fn violet_kind() -> RollerKind {
    kind(
        &["colour", "location"],
        RollerParams {
            colour: Some(ColourParams {
                hue_from: 270.0,
                hue_to: 290.0,
                min_saturation: 0.3,
            }),
            location: Some(LocationParams { radius_px: 30.0 }),
            ..RollerParams::default()
        },
    )
}
/// The rollers' outline at analysis size: 80 × 48 above the bottom-centre.
fn shape_kind() -> RollerKind {
    kind(
        &["shape"],
        RollerParams {
            shape: Some(ShapeParams {
                outline: vec![[-40.0, 0.0], [40.0, 0.0], [40.0, -48.0], [-40.0, -48.0]],
            }),
            ..RollerParams::default()
        },
    )
}

/// The candidate whose region best overlaps `r`, and that IoU.
fn best(found: &[StudioCandidate], r: &Region) -> (f64, StudioCandidate) {
    found
        .iter()
        .map(|c| (c.region.iou(r), c.clone()))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("a candidate")
}

// ---------------------------------------------------------------- C4: finders

/// SC3·C4(a): a piece on two violet rollers (hue 280°) under its feet, the kind's band 270°…290°
/// → two candidates covering the rollers (IoU ≥ 0.8), confidence ≥ 0.8, foot points at their
/// bases.
#[test]
fn sc3_c4a_colour_finder_finds_two_violet_rollers() {
    let (image, mask) = analyse(&table(Some(VIOLET)));
    let found = ColourFinder.find(&image, &mask, &violet_kind());
    assert_eq!(
        found.len(),
        2,
        "{:?}",
        found.iter().map(|c| c.foot_point).collect::<Vec<_>>()
    );
    for roller in ROLLERS {
        let r = drawn(roller);
        let (iou, c) = best(&found, &r);
        assert!(iou >= 0.8, "IoU {iou}");
        assert!(c.confidence >= 0.8, "confidence {}", c.confidence);
        assert_eq!(c.finders, vec!["colour"]);
        let (x0, _, x1, y1) = r.bounds().unwrap();
        assert_eq!(
            c.foot_point[1],
            f64::from(y1 - 1),
            "foot on the roller's base"
        );
        assert!(
            (f64::from(x0)..f64::from(x1)).contains(&c.foot_point[0]),
            "foot x {} under the roller {x0}…{x1}",
            c.foot_point[0]
        );
    }
}

/// SC3·C4(b): the same piece without rollers → no candidate; a piece with a violet cushion on
/// top and no rollers → any candidate fails the location gate (the kind lists `location`), so
/// nothing is accepted.
#[test]
fn sc3_c4b_no_rollers_and_a_violet_cushion_give_nothing_accepted() {
    let k = violet_kind();
    let (image, mask) = analyse(&table(None));
    assert!(ColourFinder.find(&image, &mask, &k).is_empty());

    let cushion = table(None).with_field(450, 270, 380, 30, VIOLET);
    let (image, mask) = analyse(&cushion);
    let contacts = contact_points(&mask);
    assert_eq!(contacts.len(), 2, "the two feet: {contacts:?}");
    let found = ColourFinder.find(&image, &mask, &k);
    assert!(
        found
            .iter()
            .all(|c| !location_gate(c.foot_point, &k, &contacts)),
        "{:?}",
        found.iter().map(|c| c.foot_point).collect::<Vec<_>>()
    );
    assert!(found.iter().all(|c| !accepted(
        c,
        &k,
        &contacts,
        mask_untrusted(&mask, &MaskTrust::default())
    )));
}

/// SC3·C4(c): grey rollers of the kind's outline under the feet → two candidates ≥ 0.8; none →
/// no candidate.
#[test]
fn sc3_c4c_shape_finder_matches_the_outline_under_each_foot() {
    let k = shape_kind();
    let (image, mask) = analyse(&table(Some(GREY_ROLLER)));
    let found = ShapeFinder.find(&image, &mask, &k);
    assert_eq!(found.len(), 2, "{found:?}");
    for roller in ROLLERS {
        let (iou, c) = best(&found, &drawn(roller));
        assert!(iou >= 0.8, "IoU {iou}");
        assert!(c.confidence >= 0.8, "confidence {}", c.confidence);
        assert_eq!(c.finders, vec!["shape"]);
    }
    let (image, mask) = analyse(&table(None));
    assert!(ShapeFinder.find(&image, &mask, &k).is_empty());
}

/// SC3·C4(d) (orchestrator note N16, MC-SR9 §8): a close-up whose Subject mask touches two (here
/// three) sides of the frame → `mask_untrusted`; a violet roller far from the only contact point
/// is still accepted, because the location gate is skipped (it would refuse it).
#[test]
fn sc3_c4d_an_untrusted_mask_still_accepts_a_violet_roller() {
    let close_up = SyntheticScene::new(1280, 800)
        .with_field(0, 200, 1280, 600, RED)
        .with_field(100, 600, 40, 24, VIOLET);
    let (image, mask) = analyse(&close_up);
    assert!(mask_untrusted(&mask, &MaskTrust::default()));
    let k = violet_kind();
    let contacts = contact_points(&mask);
    let found = ColourFinder.find(&image, &mask, &k);
    let (iou, roller) = best(&found, &drawn((100, 600, 140, 624)));
    assert!(iou >= 0.8, "IoU {iou}");
    assert!(accepted(&roller, &k, &contacts, true));
    assert!(
        !accepted(&roller, &k, &contacts, false),
        "the gate alone refuses it"
    );
}

// ---------------------------------------------------------------- C7: Mark roller

fn studio(a: &TestApp) -> StudioService {
    psm_integrations::studio::service_of_app(&a.app)
}

/// Two photos of one session; their ids.
fn two_photos() -> (TestApp, i64, i64) {
    let a = TestApp::with_fake_document().unwrap();
    let s = a
        .items()
        .create_local("SC3-S", "SC3-S", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    let mut ids = Vec::new();
    for name in ["ONE", "TWO"] {
        let path = SyntheticScene::new(64, 40)
            .write(&a.capture_root().join("SC3-S"), name)
            .unwrap();
        let raw = canon(&path).unwrap();
        a.fake.add_image(&raw, &[name], true);
        a.watcher_event(&path).unwrap();
        a.tick(1000).unwrap();
        ids.push(
            rusqlite::Connection::open(a.app.paths.db())
                .unwrap()
                .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap(),
        );
    }
    (a, ids[0], ids[1])
}

fn stored_marks(a: &TestApp, photo_id: i64) -> Option<String> {
    use rusqlite::OptionalExtension;
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT marks FROM photo_cleanup WHERE photo_id=?1",
            [photo_id],
            |r| r.get(0),
        )
        .optional()
        .unwrap()
}

/// SC3·C7(a): a box on photo 1 → photo 1's `photo_cleanup.marks` holds it; photo 2 has none;
/// unmark removes it.
#[test]
fn sc3_c7a_mark_roller_marks_one_photo_only() {
    let (a, one, two) = two_photos();
    let view = studio(&a)
        .roller_kind_create(RollerKindDraft {
            name: "Violet roller".into(),
            height_mm: 60.0,
            finders: vec!["colour".into()],
            params: RollerParams::default(),
            threshold: None,
        })
        .unwrap();
    let kind_id = view.roller_kinds[0].id;
    let b = MarkBox {
        x: 0.25,
        y: 0.5,
        w: 0.125,
        h: 0.25,
    };
    let marks = studio(&a).mark_roller(one, kind_id, b).unwrap();
    assert_eq!(marks.len(), 1);
    assert_eq!((marks[0].kind_id, marks[0].bounds), (kind_id, b));
    let stored: serde_json::Value =
        serde_json::from_str(&stored_marks(&a, one).expect("photo 1's row")).unwrap();
    assert_eq!(
        stored,
        serde_json::json!([{"kind_id": kind_id, "bounds": {"x": 0.25, "y": 0.5, "w": 0.125, "h": 0.25}}])
    );
    assert_eq!(stored_marks(&a, two), None);
    assert!(a.app.store.cleanup_marks(two).unwrap().is_empty());

    assert!(studio(&a).unmark(one, 0).unwrap().is_empty());
    assert_eq!(stored_marks(&a, one).as_deref(), Some("[]"));
}

// ---------------------------------------------------------------- C8: the shot clean-up preset

fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn rules(a: &TestApp) -> TemplateRulesService<'_> {
    TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    )
}
/// A "Table" template with two shots; their ids and the template's.
fn template(a: &TestApp) -> (i64, i64, i64) {
    let s = templates(a);
    let t = s.create("Table").unwrap();
    s.container_add(t.id, None).unwrap();
    let t = s.container_add(t.id, None).unwrap();
    (t.id, t.containers[0].id, t.containers[1].id)
}
fn preset() -> CleanupPreset {
    CleanupPreset {
        rollers: false,
        set_extension: true,
        margins: Some(Margins {
            left: Some(0.2),
            ..Margins::default()
        }),
    }
}

/// SC3·C8(a): a shot's preset `{rollers: false, set_extension: true, margins: {left: 0.2}}` is
/// stored and read back equal; a set's change of that shot with clean-up "unchanged" leaves the
/// shot's preset; a shot never edited reads all on, no margins.
#[test]
fn sc3_c8a_shot_cleanup_preset_round_trips_and_follows() {
    let a = TestApp::with_camera().unwrap();
    let (template_id, first, second) = template(&a);
    templates(&a)
        .container_cleanup_set(first, Some(preset()))
        .unwrap();
    let t = templates(&a).get("Table").unwrap().unwrap();
    let shot = |id: i64| t.containers.iter().find(|c| c.id == id).unwrap().clone();
    assert_eq!(shot(first).presets.cleanup, Some(preset()));
    assert_eq!(
        serde_json::to_value(&shot(first).presets.cleanup).unwrap(),
        serde_json::json!({"rollers": false, "set_extension": true, "margins": {"left": 0.2}})
    );
    assert_eq!(shot(second).presets.cleanup, None);
    assert_eq!(
        CleanupPreset::effective(shot(second).presets.cleanup.as_ref()),
        CleanupPreset {
            rollers: true,
            set_extension: true,
            margins: None
        }
    );

    let rule = rules(&a).rule_add(template_id).unwrap()[0].id;
    let zoomed = Presets {
        zoom: 40,
        frame_position: FramePosition::CENTRE,
        ..shot(first).presets
    };
    let views = rules(&a)
        .rule_shot_set(
            rule,
            first,
            ShotChangeInput {
                left_out: false,
                presets: zoomed,
            },
        )
        .unwrap();
    let in_rule = views[0]
        .shots
        .iter()
        .find(|s| s.container.id == first)
        .unwrap();
    assert_eq!(in_rule.container.presets.zoom, 40, "the change is stored");
    assert_eq!(in_rule.container.presets.cleanup, Some(preset()));
}

/// SC3·C8(b): margins 0.6 → refused (`invalid_data`): margins are at most 0.5.
#[test]
fn sc3_c8b_a_margin_above_half_is_refused() {
    let a = TestApp::with_camera().unwrap();
    let (_, first, _) = template(&a);
    let wide = CleanupPreset {
        margins: Some(Margins {
            left: Some(0.6),
            ..Margins::default()
        }),
        ..preset()
    };
    let refused = templates(&a).container_cleanup_set(first, Some(wide));
    assert!(matches!(refused, Err(Error::InvalidData(_))), "{refused:?}");
    assert_eq!(refused.unwrap_err().code(), "invalid_data");
    let t = templates(&a).get("Table").unwrap().unwrap();
    assert_eq!(t.containers[0].presets.cleanup, None, "nothing stored");
}
