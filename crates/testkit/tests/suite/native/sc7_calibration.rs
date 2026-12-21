//! SC7 (`plans/SC7_studio_calibration.md`; book `10L` MC-SR5, SRS3, SR6, SR17; `10M` MC-SR9 §1,
//! MC-SR10 §5, MC-SR11 §3, §6; amended N14): the studio's three calibrations on `TestApp` with the
//! fake engine and the fake analysis. C1(a), C2(a) and C3(a)'s pixel rows are unit tests of
//! `imaging::studio::calibrate`; the command rows call `psm_integrations::studio`'s
//! `roller_kind_calibrate`, `contact_shadow_calibrate` and `reference_white_measure`, each the
//! whole body of its Tauri command. C5 (the orchestrator's trace-logging row) captures the log
//! of each command with P70's thread-scoped capture.
//!
//! Scenes are 1280 × 800 (analysis 2560 × 1600: each scene pixel is a 2 × 2 block) unless said;
//! the fake Subject mask is every pixel that is not the floor.
use psm_core::{
    Error,
    domain::{
        develop::{AnalysisRendition, LinearFrame, LinearPixels, Mask},
        studio::{
            CheckReason, CleanupStatus, ContactShadow, LocationParams, PhotoCleanup, Region,
            RollerKind, RollerKindDraft, RollerParams,
        },
    },
    events::AppEvent,
    mechanisms::{
        canon::canon,
        develop::{engine_requests, hash12, render_key},
        studio_cleanup::{accepted, contact_points, mask_untrusted},
    },
    ports::{clock::Clock, develop::Analysis, store::Store, studio::StudioStore},
    services::studio::{SHOOT_ROLLER_ALONE, StudioService, THREE_PHOTOS, WIDE_PLATE_FIRST},
};
use psm_infra::media_store::DerivedFiles;
use psm_testkit::{
    TestApp,
    fake_develop::{FakeAnalysis, SyntheticScene},
};
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

// ---------------------------------------------------------------- scenes

const RED: [u8; 3] = [250, 20, 20];
/// HSV hue 280°, saturation 0.70.
const VIOLET: [u8; 3] = [137, 54, 179];
/// SC3's rollers in scene pixels `(x0, y0, x1, y1)`, ends exclusive: 40 × 24 under each leg.
const ROLLERS: [(u32, u32, u32, u32); 2] = [(412, 640, 452, 664), (828, 640, 868, 664)];

/// SC3's table: top 400…880 × 300…560, legs 24 px wide ending on violet rollers at y 640, or
/// reaching the floor (y 664) without rollers.
fn table(rollers: bool) -> SyntheticScene {
    let leg_end = if rollers { 640 } else { 664 };
    let mut scene = SyntheticScene::new(1280, 800)
        .with_field(400, 300, 480, 260, RED)
        .with_field(420, 560, 24, leg_end - 560, RED)
        .with_field(836, 560, 24, leg_end - 560, RED);
    if rollers {
        for (x0, y0, x1, y1) in ROLLERS {
            scene = scene.with_field(x0, y0, x1 - x0, y1 - y0, VIOLET);
        }
    }
    scene
}

/// One violet roller (40 × 24, SC3's size) alone on the floor at `x`.
fn roller_alone(x: u32) -> SyntheticScene {
    SyntheticScene::new(1280, 800).with_field(x, 600, 40, 24, VIOLET)
}

// ---------------------------------------------------------------- the app

fn app() -> TestApp {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    a
}

/// A shop app (P62's) whose new sessions are native.
fn shop_app() -> TestApp {
    let mut a = crate::p62_retention_after_publish::shop_app();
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

fn db(a: &TestApp) -> rusqlite::Connection {
    rusqlite::Connection::open(a.app.paths.db()).unwrap()
}

/// `scene` arrives in the session folder `sku` and is developed natively; its id and RAW.
fn shoot(a: &TestApp, sku: &str, name: &str, scene: &SyntheticScene) -> (i64, String) {
    let path = scene.write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    a.tick(0).unwrap();
    let id = db(a)
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [&raw], |r| {
            r.get(0)
        })
        .unwrap();
    (id, raw)
}

/// Retake wide plate: the active session is armed and `scene` arrives as the set's wide plate.
fn plate(a: &TestApp, sku: &str, name: &str, scene: &SyntheticScene) -> i64 {
    let s = a.app.store.active_session_id().unwrap().unwrap();
    studio(a).arm(s).unwrap();
    let path = scene.write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    a.tick(0).unwrap();
    studio(a).get().unwrap().wide_plate.plate_id.unwrap()
}

/// A roller kind of the active set listing colour, shape and location (radius 30 px), with no
/// colour or shape parameters yet: calibration gives them.
fn uncalibrated_kind(a: &TestApp) -> i64 {
    let view = studio(a)
        .roller_kind_create(RollerKindDraft {
            name: "Violet roller".into(),
            height_mm: 60.0,
            finders: vec!["colour".into(), "shape".into(), "location".into()],
            params: RollerParams {
                location: Some(LocationParams { radius_px: 30.0 }),
                ..RollerParams::default()
            },
            threshold: None,
        })
        .unwrap();
    view.roller_kinds.last().unwrap().id
}

fn kind(a: &TestApp, id: i64) -> RollerKind {
    a.app.store.roller_kind(id).unwrap().unwrap()
}

fn row(a: &TestApp, id: i64) -> PhotoCleanup {
    a.app.store.photo_cleanup(id).unwrap().unwrap()
}

fn events_since(a: &TestApp, from: usize) -> Vec<AppEvent> {
    a.events.0.lock().unwrap()[from..].to_vec()
}

fn event_count(a: &TestApp) -> usize {
    a.events.0.lock().unwrap().len()
}

fn ticks(a: &TestApp) {
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
}

// ---------------------------------------------------------------- log capture

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs `f` with the log lines it writes collected (P70's thread-scoped capture).
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    (value, text)
}

/// The log's lines holding `event` followed by a space.
fn lines<'t>(log: &'t str, event: &str) -> Vec<&'t str> {
    let needle = format!("{event} ");
    log.lines().filter(|l| l.contains(&needle)).collect()
}

/// The value of `key=` in a log line.
fn field<'t>(line: &'t str, key: &str) -> &'t str {
    let prefix = format!("{key}=");
    line.split_whitespace()
        .find_map(|token| token.strip_prefix(prefix.as_str()))
        .unwrap_or_else(|| panic!("no {key}= in {line}"))
}

fn refused_value(result: psm_core::Result<psm_core::domain::studio::StudioView>) -> String {
    match result {
        Err(Error::InvalidValue(sentence)) => sentence,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

// ---------------------------------------------------------------- C1: Calibrate roller

/// The bounding box `(x0, x1, y0, y1)` of an outline.
fn outline_box(outline: &[[f64; 2]]) -> (f64, f64, f64, f64) {
    let fold =
        |i: usize, f: fn(f64, f64) -> f64, start: f64| outline.iter().map(|p| p[i]).fold(start, f);
    (
        fold(0, f64::min, f64::MAX),
        fold(0, f64::max, f64::MIN),
        fold(1, f64::min, f64::MAX),
        fold(1, f64::max, f64::MIN),
    )
}

fn band_holds(from: f64, to: f64, hue: f64) -> bool {
    if from <= to {
        (from..=to).contains(&hue)
    } else {
        hue >= from || hue <= to
    }
}

/// SC7·C1(b) (10L MC-SR5) and C5: `roller_kind_calibrate` on a native photo of a violet roller
/// alone → the kind's params hold a band around 280° and the roller's outline (80 × 48 at
/// analysis size, its base at 0); `rev` + 1; `height_mm` unchanged; `studio_changed`. The
/// `calibration.roller` line logs the stored band, least saturation and height.
#[test]
fn sc7_c1b_roller_kind_calibrate_saves_the_band_and_outline() {
    let a = app();
    let id = uncalibrated_kind(&a);
    session(&a, "SC7-R");
    let (photo, _) = shoot(&a, "SC7-R", "ROLLER", &roller_alone(600));
    let before = kind(&a, id);
    let events = event_count(&a);

    let (view, log) =
        logged(|| psm_integrations::studio::roller_kind_calibrate(&a.app, id, photo).unwrap());
    let after = kind(&a, id);
    assert_eq!(view.roller_kinds.iter().find(|k| k.id == id), Some(&after));
    assert_eq!(after.rev, before.rev + 1);
    assert_eq!(after.height_mm, 60.0);
    assert_eq!(after.finders, before.finders);
    assert_eq!(after.params.location, before.params.location);
    let colour = after.params.colour.clone().expect("a band");
    assert!(
        band_holds(colour.hue_from, colour.hue_to, 280.0),
        "{colour:?}"
    );
    assert!((colour.hue_to - colour.hue_from).rem_euclid(360.0) <= 20.0);
    let outline = after.params.shape.clone().expect("an outline").outline;
    assert_eq!(outline_box(&outline), (-40.0, 40.0, -48.0, 0.0));
    assert!(
        events_since(&a, events)
            .iter()
            .any(|e| matches!(e, AppEvent::StudioChanged))
    );

    let roller = lines(&log, "calibration.roller");
    assert_eq!(roller.len(), 1, "{log}");
    let line = roller[0];
    assert_eq!(field(line, "kind"), id.to_string());
    assert_eq!(field(line, "rev"), after.rev.to_string());
    assert_eq!(field(line, "photo"), photo.to_string());
    assert_eq!(
        field(line, "band"),
        format!("{:.2}..{:.2}", colour.hue_from, colour.hue_to)
    );
    assert_eq!(
        field(line, "min_sat"),
        format!("{:.3}", colour.min_saturation)
    );
    assert_eq!(field(line, "height_px"), "48");
    assert_eq!(field(line, "mask_px"), (80 * 48).to_string());
    assert_eq!(field(line, "outline_points"), outline.len().to_string());
    assert!(lines(&log, "calibration.refused").is_empty());
}

/// SC7·C1(c) (10L MC-SR5) and C5: a photo whose mask is empty (the bare floor), and one whose
/// roller touches the frame's left edge → each refused with "Shoot the roller alone, fully in the
/// frame"; the kind is unchanged; each writes `calibration.refused` and no `calibration.roller`.
#[test]
fn sc7_c1c_an_empty_or_cut_roller_is_refused() {
    let a = app();
    let id = uncalibrated_kind(&a);
    session(&a, "SC7-X");
    let (empty, _) = shoot(&a, "SC7-X", "EMPTY", &SyntheticScene::new(1280, 800));
    let (cut, _) = shoot(&a, "SC7-X", "CUT", &roller_alone(0));
    let before = kind(&a, id);

    for (photo, detail) in [(empty, "mask_px=0"), (cut, "touches_edge=left")] {
        let (result, log) =
            logged(|| psm_integrations::studio::roller_kind_calibrate(&a.app, id, photo));
        assert_eq!(refused_value(result), SHOOT_ROLLER_ALONE);
        assert_eq!(kind(&a, id), before, "photo {photo}: the kind is unchanged");
        let refused = lines(&log, "calibration.refused");
        assert_eq!(refused.len(), 1, "{log}");
        assert_eq!(field(refused[0], "what"), "roller");
        assert_eq!(field(refused[0], "photo"), photo.to_string());
        assert!(refused[0].contains(detail), "{}", refused[0]);
        assert!(lines(&log, "calibration.roller").is_empty(), "{log}");
    }
}

/// SC7·C1(d) (MC-SR9 §1, 10L SR8): the kind calibrated from the roller alone, used on SC3·C4(a)'s
/// scene (a red table on two violet rollers) → both rollers are found (IoU ≥ 0.8 with each) and
/// accepted by the kind's own threshold and location gate.
#[test]
fn sc7_c1d_the_calibrated_kind_finds_both_rollers() {
    let a = app();
    let id = uncalibrated_kind(&a);
    session(&a, "SC7-D");
    let (photo, _) = shoot(&a, "SC7-D", "ROLLER", &roller_alone(600));
    psm_integrations::studio::roller_kind_calibrate(&a.app, id, photo).unwrap();
    let k = kind(&a, id);

    let dir = tempfile::tempdir().unwrap();
    let raw = table(true).write(dir.path(), "SC3").unwrap();
    let analysis = FakeAnalysis::default();
    let image: AnalysisRendition = analysis.rendition(&raw).unwrap();
    let mask: Mask = analysis.subject_mask(&image).unwrap();
    let contacts = contact_points(&mask);
    let untrusted = mask_untrusted(&mask, &Default::default());
    let found = psm_integrations::studio::candidates(&image, &mask, &k);
    let taken: Vec<_> = found
        .iter()
        .filter(|c| accepted(c, &k, &contacts, untrusted))
        .collect();
    assert_eq!(taken.len(), 2, "{found:?}");
    for (x0, y0, x1, y1) in ROLLERS {
        let r = Region::rect(2560, 1600, x0 * 2, y0 * 2, x1 * 2, y1 * 2);
        let best = taken.iter().map(|c| c.region.iou(&r)).fold(0.0, f64::max);
        assert!(best >= 0.8, "IoU {best}");
    }
}

// ---------------------------------------------------------------- C2: Calibrate contact shadow

/// SC7·C2(b) (10L MC-SR5) and C5: two photos → refused "Choose at least three photos of pieces
/// without rollers" (no revision, `calibration.refused`, no `calibration.shadow`); three photos →
/// the set's first `studio_calibration` revision, whose radius and density the
/// `calibration.shadow` line logs.
#[test]
fn sc7_c2b_three_photos_make_a_calibration_revision() {
    let a = app();
    session(&a, "SC7-S");
    let ids: Vec<i64> = ["ONE", "TWO", "THREE"]
        .iter()
        .map(|name| shoot(&a, "SC7-S", name, &table(false)).0)
        .collect();
    let set = studio(&a).active_set().unwrap();

    let (result, log) =
        logged(|| psm_integrations::studio::contact_shadow_calibrate(&a.app, &ids[..2]));
    assert_eq!(refused_value(result), THREE_PHOTOS);
    assert_eq!(a.app.store.studio_calibration(set.id, None).unwrap(), None);
    let refused = lines(&log, "calibration.refused");
    assert_eq!(refused.len(), 1, "{log}");
    assert_eq!(field(refused[0], "what"), "shadow");
    assert_eq!(field(refused[0], "photos"), "2");
    assert!(lines(&log, "calibration.shadow").is_empty());

    let (_, log) =
        logged(|| psm_integrations::studio::contact_shadow_calibrate(&a.app, &ids).unwrap());
    let saved = a
        .app
        .store
        .studio_calibration(set.id, None)
        .unwrap()
        .expect("a revision");
    assert_eq!(saved.rev, 1);
    let shadow = lines(&log, "calibration.shadow");
    assert_eq!(shadow.len(), 1, "{log}");
    let line = shadow[0];
    assert_eq!(field(line, "rev"), "1");
    assert_eq!(
        field(line, "photos"),
        format!("[{},{},{}]", ids[0], ids[1], ids[2])
    );
    assert_eq!(
        field(line, "radius_px"),
        format!("{:.3}", saved.contact_shadow.radius_px)
    );
    assert_eq!(
        field(line, "density"),
        format!("{:.4}", saved.contact_shadow.density)
    );
    let fit = saved.contact_shadow.fit.expect("the fit");
    assert_eq!(field(line, "contacts"), fit.contacts.to_string());
    assert_eq!(fit.per_photo_rms.len(), 3);
}

// ---------------------------------------------------------------- C3: Reference white

/// `sRGB` byte of a linear value.
fn srgb_byte(linear: f64) -> u8 {
    let e = if linear <= 0.0031308 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (e * 255.0).round() as u8
}

/// A 320 × 200 wide plate: a dark room around a white set (40…280 × 60…190) of linear
/// `white`, painted in 8 × 8 tiles each off by −2…2 levels per channel (equally often).
fn white_plate(white: [f64; 3]) -> SyntheticScene {
    let mut scene = SyntheticScene::new(320, 200);
    scene.background = [40, 40, 40];
    let mut n = 0u32;
    for y in (60..190).step_by(8) {
        for x in (40..280).step_by(8) {
            let colour: [u8; 3] = std::array::from_fn(|c| {
                let offset = ((n + c as u32 * 2) % 5) as i32 - 2;
                (i32::from(srgb_byte(white[c])) + offset) as u8
            });
            scene = scene.with_field(x, y, 8, 8, colour);
            n += 1;
        }
    }
    scene
}

/// SC7·C3(a) (10L MC-SR5) and C5: a wide plate whose set region (its outline, drawn inside the
/// white set) is linear (0.82, 0.80, 0.78) with noise → `reference_white_measure` stores it within
/// 1 % per channel; the set's revision + 1; the `calibration.white` line logs the stored white,
/// the revision and the plate.
#[test]
fn sc7_c3a_the_white_is_measured_on_the_wide_plate() {
    let a = app();
    session(&a, "SC7-W");
    let target = [0.82, 0.80, 0.78];
    let plate_id = plate(&a, "SC7-W", "PLATE", &white_plate(target));
    studio(&a)
        .set_outline(vec![[0.15, 0.35], [0.85, 0.35], [0.85, 0.9], [0.15, 0.9]])
        .unwrap();
    let before = studio(&a).active_set().unwrap();

    let (view, log) = logged(|| psm_integrations::studio::reference_white_measure(&a.app).unwrap());
    let white = view.set.reference_white;
    for c in 0..3 {
        assert!(
            (white[c] / target[c] - 1.0).abs() <= 0.01,
            "channel {c}: {white:?}"
        );
    }
    assert_eq!(view.set.rev, before.rev + 1);
    assert_eq!(studio(&a).active_set().unwrap().reference_white, white);

    let measured = lines(&log, "calibration.white");
    assert_eq!(measured.len(), 1, "{log}");
    let line = measured[0];
    assert_eq!(field(line, "set"), before.id.to_string());
    assert_eq!(field(line, "rev"), view.set.rev.to_string());
    assert_eq!(field(line, "plate"), plate_id.to_string());
    assert_eq!(
        field(line, "rgb"),
        format!("{:.4},{:.4},{:.4}", white[0], white[1], white[2])
    );

    // The typed white writes the same line with `plate=typed`.
    let (_, log) = logged(|| studio(&a).set_reference_white([0.9, 0.9, 0.9]).unwrap());
    let typed = lines(&log, "calibration.white");
    assert_eq!(typed.len(), 1, "{log}");
    assert_eq!(field(typed[0], "plate"), "typed");
    assert_eq!(field(typed[0], "rgb"), "0.9000,0.9000,0.9000");
}

/// SC7·C3(b) (10L MC-SR5, N14, SR17) and C5: a set without a wide plate → refused "Take the
/// wide plate first, or set the white by hand"; `reference_white` and the set's revision are
/// unchanged; `calibration.refused` and no `calibration.white`.
#[test]
fn sc7_c3b_without_a_wide_plate_the_white_is_refused() {
    let a = app();
    let before = studio(&a).active_set().unwrap();
    let (result, log) = logged(|| psm_integrations::studio::reference_white_measure(&a.app));
    assert_eq!(refused_value(result), WIDE_PLATE_FIRST);
    let after = studio(&a).active_set().unwrap();
    assert_eq!(after.reference_white, before.reference_white);
    assert_eq!(after.rev, before.rev);
    let refused = lines(&log, "calibration.refused");
    assert_eq!(refused.len(), 1, "{log}");
    assert_eq!(field(refused[0], "what"), "white");
    assert_eq!(field(refused[0], "set"), before.id.to_string());
    assert!(lines(&log, "calibration.white").is_empty());
}

// ---------------------------------------------------------------- C4: revisions reach following photos

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                out.extend(files_under(&path));
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn decision_file(a: &TestApp, raw: &str, key: &str) -> PathBuf {
    DerivedFiles(a.app.paths.clone()).decisions_path(raw, hash12(key))
}

/// Confirms a publish of `s` as shown and runs it to `done`.
fn publish(a: &TestApp, s: i64) {
    a.confirm_as_shown(&[s], "Publish images").unwrap();
    for _ in 0..12 {
        a.tick(1100).unwrap();
    }
}

/// The output file of the photo's current state (its name carries the output render key).
fn current_output(a: &TestApp, id: i64) -> PathBuf {
    let raw = a.store().photo(id).unwrap().raw_path;
    let key = a.app.develop_service.output_start(id).unwrap().render_key;
    let found: Vec<PathBuf> = files_under(&a.outputs_dir(&raw))
        .into_iter()
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.ends_with(".jpg") && name.contains(hash12(&key))
        })
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

/// The pinned photo as C4(a) compares it: its row's key and hash, its decision file's bytes and
/// its output file's name and bytes.
fn pinned_state(
    a: &TestApp,
    id: i64,
) -> (Option<String>, Option<String>, Vec<u8>, PathBuf, Vec<u8>) {
    let r = row(a, id);
    let raw = a.store().photo(id).unwrap().raw_path;
    let file = fs::read(decision_file(a, &raw, r.decision_key.as_deref().unwrap())).unwrap();
    let output = current_output(a, id);
    let bytes = fs::read(&output).unwrap();
    (r.decision_key, r.result_hash, file, output, bytes)
}

/// The following photo was cleaned again: a new decision key, its decision file on disk, and its
/// stored preview render key made from the new result.
fn recleaned(a: &TestApp, id: i64, raw: &str, before: &Option<String>, what: &str) {
    let now = row(a, id);
    assert_ne!(&now.decision_key, before, "{what}: the key changes");
    let key = now.decision_key.clone().expect("decided");
    assert!(decision_file(a, raw, &key).is_file(), "{what}");
    let resolved = a
        .app
        .develop_service
        .get(id)
        .unwrap()
        .resolved_hash
        .unwrap();
    let hash = now.result_hash.clone().unwrap();
    assert_eq!(
        a.app.develop_service.get(id).unwrap().render_key,
        Some(render_key(
            &resolved,
            &hash,
            psm_core::domain::develop::RenderPurpose::Preview
        )),
        "{what}: the preview follows the new result"
    );
}

/// SC7·C4(a) (10L MC-SR5 "published ones keep theirs", `10M` MC-SR11 §3, §6): a published
/// (pinned) roller photo and a following one; then a roller kind calibrated, the contact shadow
/// calibrated, the white measured on the wide plate → after each, once ticked, the following
/// photo's decision key changes and it is cleaned again; the pinned photo's key, decision file
/// and output (name and bytes) never change.
#[test]
fn sc7_c4a_each_calibration_recleans_following_photos_only() {
    let a = shop_app();
    let k = uncalibrated_kind(&a);
    // A typed band so the photos find their rollers before the calibration.
    let mut typed = kind(&a, k);
    typed.params.colour = Some(psm_core::domain::studio::ColourParams {
        hue_from: 270.0,
        hue_to: 290.0,
        min_saturation: 0.3,
    });
    studio(&a)
        .roller_kind_save(
            k,
            RollerKindDraft {
                name: typed.name.clone(),
                height_mm: typed.height_mm,
                finders: typed.finders.clone(),
                params: typed.params.clone(),
                threshold: None,
            },
        )
        .unwrap();
    let published = session(&a, "SC7P");
    let (pinned, _) = shoot(&a, "SC7P", "PHOTO", &table(true));
    publish(&a, published);
    assert!(row(&a, pinned).pinned);
    let pinned_before = pinned_state(&a, pinned);

    session(&a, "SC7F");
    let (following, raw) = shoot(&a, "SC7F", "PHOTO", &table(true));
    let (roller, _) = shoot(&a, "SC7F", "ROLLER", &roller_alone(600));
    let free: Vec<i64> = ["FREE1", "FREE2", "FREE3"]
        .iter()
        .map(|name| shoot(&a, "SC7F", name, &table(false)).0)
        .collect();
    // The calibration shots are not what this row watches: their clean-up is switched off so
    // only `following` is cleaned again after each calibration.
    for &id in free.iter().chain([&roller]) {
        studio(&a).set_enabled(id, false).unwrap();
    }
    plate(&a, "SC7F", "PLATE", &white_plate([0.85, 0.85, 0.85]));
    ticks(&a);
    // Decided (the small plate does not register to the photo, so its status may be `check`
    // with "set outline unknown"; it is cleaned all the same).
    assert!(row(&a, following).decision_key.is_some());

    let before = row(&a, following).decision_key;
    psm_integrations::studio::roller_kind_calibrate(&a.app, k, roller).unwrap();
    ticks(&a);
    recleaned(&a, following, &raw, &before, "roller kind");
    assert_eq!(pinned_state(&a, pinned), pinned_before, "roller kind");

    let before = row(&a, following).decision_key;
    psm_integrations::studio::contact_shadow_calibrate(&a.app, &free).unwrap();
    ticks(&a);
    recleaned(&a, following, &raw, &before, "contact shadow");
    assert_eq!(row(&a, following).calibration_rev, Some(1));
    assert_eq!(pinned_state(&a, pinned), pinned_before, "contact shadow");
    assert_eq!(row(&a, pinned).calibration_rev, None);

    let before = row(&a, following).decision_key;
    psm_integrations::studio::reference_white_measure(&a.app).unwrap();
    ticks(&a);
    recleaned(&a, following, &raw, &before, "reference white");
    assert_eq!(pinned_state(&a, pinned), pinned_before, "reference white");
}

/// The photo's cleaned full-resolution linear frame now (its decision file applied to the
/// engine's develop, as an output render does) and whether the audit passed.
fn cleaned_frame(a: &TestApp, id: i64) -> (LinearFrame, bool) {
    let spec = a.app.develop_service.output_start(id).unwrap().spec;
    let analysis = a.app.develop.analysis();
    let render = psm_integrations::studio::cleanup_render(
        &a.app.store,
        &a.app.paths,
        analysis.as_ref(),
        id,
        &spec,
    )
    .unwrap()
    .expect("the photo is cleaned");
    let (develop, _) = engine_requests(&spec);
    let mut frame = a.app.develop.engine().develop(&develop).unwrap();
    let passed = psm_integrations::studio::apply_and_audit(
        id,
        &mut frame,
        &render.decisions,
        &a.app.develop.studio_methods(),
        &render.image,
        &render.subject,
        psm_integrations::studio::seed_of(&spec.studio_cleanup),
        render.max_texture,
        &render.shadow,
    )
    .unwrap();
    (frame, passed)
}

/// The linear RGB of a frame pixel (the fake engine's frames are `Rgba16Unorm`).
fn linear_at(frame: &LinearFrame, x: u32, y: u32) -> [f64; 3] {
    let at = ((y * frame.width + x) * 4) as usize;
    let LinearPixels::Rgba16Unorm(words) = &frame.pixels else {
        panic!("the fake engine develops Rgba16Unorm frames");
    };
    std::array::from_fn(|c| f64::from(words[at + c]) / 65535.0)
}

/// SC7·C4(b) (MC-SR10 §5, 10L SR6): a cleaned roller photo, then a contact-shadow calibration
/// with density 0.3 and radius 12 analysis px stored (the set's following photos queued, as the
/// calibration command does) → after the re-clean, the floor just under each foot's contact point
/// (one full-resolution row below it) is darker than before the calibration by the factor
/// 0.7 ± 0.02 in linear light, and the audit passes (status `applied`, no `outside_zone`).
#[test]
fn sc7_c4b_the_calibrated_contact_shadow_darkens_the_floor_at_each_foot() {
    let a = app();
    let k = uncalibrated_kind(&a);
    session(&a, "SC7-C");
    let (roller, _) = shoot(&a, "SC7-C", "ROLLER", &roller_alone(600));
    psm_integrations::studio::roller_kind_calibrate(&a.app, k, roller).unwrap();
    let (id, _) = shoot(&a, "SC7-C", "PHOTO", &table(true));
    ticks(&a);
    assert_eq!(row(&a, id).status, Some(CleanupStatus::Applied));
    let (before, passed) = cleaned_frame(&a, id);
    assert!(passed);
    let decided = row(&a, id).decision_key;

    let set = studio(&a).active_set().unwrap();
    a.app
        .store
        .studio_calibration_add(
            set.id,
            &ContactShadow {
                density: 0.3,
                radius_px: 12.0,
                ..ContactShadow::default()
            },
        )
        .unwrap();
    a.app
        .store
        .queue_following_cleanup(set.id, "set_changed", false, a.clock.now_ms())
        .unwrap();
    ticks(&a);
    let now = row(&a, id);
    assert_ne!(now.decision_key, decided);
    assert_eq!(now.status, Some(CleanupStatus::Applied));
    assert!(!now.reasons.contains(&CheckReason::OutsideZone));
    let (after, passed) = cleaned_frame(&a, id);
    assert!(passed, "the audit passes");

    for (x0, _, x1, y1) in ROLLERS {
        // The foot point (analysis) is the roller's base row at its mean column; in the 1280 ×
        // 800 frame that is (x0 + x1 − 1) / 2 + ¼, y1 − ½: the pixel below it is on the floor.
        let x = (x0 + x1 - 1) / 2;
        let ratio: Vec<f64> = (0..3)
            .map(|c| linear_at(&after, x, y1)[c] / linear_at(&before, x, y1)[c])
            .collect();
        for r in &ratio {
            assert!((r - 0.7).abs() <= 0.02, "foot at {x}: {ratio:?}");
        }
    }
}
