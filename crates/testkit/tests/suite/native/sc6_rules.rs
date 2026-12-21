//! SC6 (`plans/SC6_cleaning_rules_and_check.md`, Amendments v2; book `10M` MC-SR11, MC-SR12,
//! MC-SR7 §6, MC-ND9 §2/§4/§6; `10L` SR7, SR10, SR12, SR14, SRS7): which photos are cleaned,
//! jobs at arrival and on change, the stamped set, pinning with the recipe, the person's
//! clean-up actions as retouch, Check clean-up and the publish line. Behaviour tests on
//! `TestApp` with the fake engine, the fake analysis and (where a publish is needed) the fake
//! shop. C1, C6 and C6(g)'s unit cases are unit tests of `mechanisms::studio_cleanup`.
//!
//! Scenes are SC4's 1280 × 800 table on violet rollers; the fake Subject mask is every pixel
//! that is not the floor.
use psm_core::{
    domain::{
        develop::{FinishedPixels, LanePurpose, PhotoDevelop, PinState, RenderPurpose},
        photo::Classification as C,
        session::PublishStep,
        studio::{
            CheckReason, CleanupStatus, ColourParams, LocationParams, MarkBox, PhotoCleanup,
            RollerKindDraft, RollerParams,
        },
    },
    mechanisms::{
        canon::canon,
        develop::{hash12, render_key},
        hash::sha256_file,
    },
    ports::{clock::Clock, develop::DevelopLane, images::uid12, store::Store, studio::StudioStore},
    services::{develop::ShadowStart, studio::StudioService},
};
use psm_infra::media_store::DerivedFiles;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

// ---------------------------------------------------------------- scenes and kinds

const RED: [u8; 3] = [250, 20, 20];
/// HSV hue 280°, saturation 0.70.
const VIOLET: [u8; 3] = [137, 54, 179];
/// HSV hue 280°, saturation 0.60 (C6(g)).
const VIOLET_60: [u8; 3] = [143, 72, 179];
/// HSV hue 290°, saturation 0.50 (C6(g): a piece part of the roller's colour).
const PLUM: [u8; 3] = [164, 90, 179];
/// The two rollers in scene pixels `(x0, y0, x1, y1)`, ends exclusive: 40 × 24 under each leg.
const ROLLERS: [(u32, u32, u32, u32); 2] = [(412, 640, 452, 664), (828, 640, 868, 664)];

/// SC3's table in `piece` colour: top 400…880 × 300…560, legs 24 px wide ending on the rollers.
fn table_in(base: SyntheticScene, piece: [u8; 3], rollers: Option<[u8; 3]>) -> SyntheticScene {
    let leg_end = if rollers.is_some() { 640 } else { 664 };
    let mut scene = base
        .with_field(400, 300, 480, 260, piece)
        .with_field(420, 560, 24, leg_end - 560, piece)
        .with_field(836, 560, 24, leg_end - 560, piece);
    if let Some(colour) = rollers {
        for (x0, y0, x1, y1) in ROLLERS {
            scene = scene.with_field(x0, y0, x1 - x0, y1 - y0, colour);
        }
    }
    scene
}
fn roller_table() -> SyntheticScene {
    table_in(SyntheticScene::new(1280, 800), RED, Some(VIOLET))
}

fn kind_draft(name: &str, hue_from: f64, hue_to: f64, radius: f64) -> RollerKindDraft {
    RollerKindDraft {
        name: name.into(),
        height_mm: 60.0,
        finders: vec!["colour".into(), "location".into()],
        params: RollerParams {
            colour: Some(ColourParams {
                hue_from,
                hue_to,
                min_saturation: 0.3,
            }),
            location: Some(LocationParams { radius_px: radius }),
            ..RollerParams::default()
        },
        threshold: None,
    }
}

/// A roller kind of the active set finding hue 270…290° by colour, gated by location.
fn add_kind(a: &TestApp) -> i64 {
    let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
    a.app
        .store
        .roller_kind_insert(set.id, &kind_draft("Violet roller", 270.0, 290.0, 30.0))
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

/// A "Table" template with one container (the default clean-up preset).
fn one_shot_template(a: &TestApp) {
    use psm_core::services::templates::TemplatesService;
    use psm_infra::imaging::ImageOpsImpl;
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let template = templates.create("Table").unwrap();
    templates.container_add(template.id, None).unwrap();
}

fn photo_id(a: &TestApp, raw: &str) -> i64 {
    db(a)
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
            r.get(0)
        })
        .unwrap()
}

/// `scene` arrives in the session folder `sku` and is developed natively; its id and RAW.
fn shoot(a: &TestApp, sku: &str, name: &str, scene: &SyntheticScene) -> (i64, String) {
    let path = scene.write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    a.tick(0).unwrap();
    (photo_id(a, &raw), raw)
}

/// Retake wide plate: the active session is armed and `scene` arrives as the plate.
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

fn db(a: &TestApp) -> rusqlite::Connection {
    rusqlite::Connection::open(a.app.paths.db()).unwrap()
}

fn row(a: &TestApp, id: i64) -> PhotoCleanup {
    a.app.store.photo_cleanup(id).unwrap().unwrap()
}

fn develop_row(a: &TestApp, id: i64) -> PhotoDevelop {
    a.app.develop_service.get(id).unwrap()
}

fn class(a: &TestApp, id: i64) -> C {
    a.store().photo(id).unwrap().classification
}

/// The photo's `studio_cleanup` job rows.
fn cleanup_jobs(a: &TestApp, id: i64) -> i64 {
    db(a)
        .query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind='studio_cleanup' AND target=?1",
            [id.to_string()],
            |r| r.get(0),
        )
        .unwrap()
}

fn queued_cleanup_jobs(a: &TestApp, id: i64) -> i64 {
    db(a)
        .query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind='studio_cleanup' AND target=?1 AND status='queued'",
            [id.to_string()],
            |r| r.get(0),
        )
        .unwrap()
}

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

/// The RAW's decision files (`derived/…/cleanup-<key12>.json`).
fn decision_files(a: &TestApp, raw: &str) -> Vec<PathBuf> {
    let key = psm_core::mechanisms::arrival::path_key(raw);
    files_under(&a.app.paths.root.join("derived").join(&key[..2]).join(&key))
        .into_iter()
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.starts_with("cleanup-") && name.ends_with(".json")
        })
        .collect()
}

fn decision_file(a: &TestApp, raw: &str, key: &str) -> PathBuf {
    DerivedFiles(a.app.paths.clone()).decisions_path(raw, hash12(key))
}

/// The stored preview render key the photo would have with `cleanup`.
fn preview_key(a: &TestApp, id: i64, cleanup: &str) -> String {
    let resolved = develop_row(a, id).resolved_hash.unwrap();
    render_key(&resolved, cleanup, RenderPurpose::Preview)
}

/// An output render now: its render key and 16-bit pixels.
fn output(a: &TestApp, id: i64) -> (String, Vec<u16>) {
    let start = a.app.develop_service.output_start(id).unwrap();
    let finished = a
        .develop
        .runtime
        .render_now(id, LanePurpose::Output, start.spec)
        .unwrap();
    let FinishedPixels::Rgba16(pixels) = finished.pixels else {
        panic!("an output is 16-bit");
    };
    (start.render_key, pixels)
}

/// A preview render now (the `develop_native` row's spec): its studio clean-up and 8-bit pixels.
fn preview(a: &TestApp, id: i64) -> (String, Vec<u8>) {
    let ShadowStart::Render { spec, .. } = a.app.develop_service.shadow_start(id).unwrap() else {
        panic!("a native photo renders");
    };
    let cleanup = spec.studio_cleanup.clone();
    let finished = a
        .develop
        .runtime
        .render_now(id, LanePurpose::Background, *spec)
        .unwrap();
    let FinishedPixels::Rgba8(pixels) = finished.pixels else {
        panic!("a preview is 8-bit");
    };
    (cleanup, pixels)
}

/// L17: the 10K rendering — the photo's current preview spec with `studio_cleanup = "off"`.
fn preview_10k(a: &TestApp, id: i64) -> Vec<u8> {
    let ShadowStart::Render { mut spec, .. } = a.app.develop_service.shadow_start(id).unwrap()
    else {
        panic!("a native photo renders");
    };
    spec.studio_cleanup = "off".into();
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

/// L17: the 10K output — the photo's current output spec with `studio_cleanup = "off"`.
fn output_10k(a: &TestApp, id: i64) -> Vec<u16> {
    let mut start = a.app.develop_service.output_start(id).unwrap();
    start.spec.studio_cleanup = "off".into();
    let finished = a
        .develop
        .runtime
        .render_now(id, LanePurpose::Output, start.spec)
        .unwrap();
    let FinishedPixels::Rgba16(pixels) = finished.pixels else {
        panic!("an output is 16-bit");
    };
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

/// Whether the output pixel at the first roller's centre is still roller-coloured.
fn roller_visible(pixels: &[u16]) -> bool {
    let (x, y) = (432u32, 652u32);
    let at = ((y * 1280 + x) * 4) as usize;
    let (h, s) = hsv([0, 1, 2].map(|c| f64::from(pixels[at + c])));
    s >= 0.3 && (h - 280.0).abs() <= 10.0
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

fn lines_of<'t>(log: &'t str, event: &str, id: i64) -> Vec<&'t str> {
    let needle = format!("{event} photo={id} ");
    log.lines().filter(|l| l.contains(&needle)).collect()
}

// ---------------------------------------------------------------- C2

/// SC6·C2(a) (MC-SR11 §1, §3; L3): two roller photos arrive in a templated native session —
/// the first is placed as the main shot, the second (beyond the one container) as Condition.
/// The first has a `studio_cleanup` job, a decision file and a cleaned preview; the second has
/// no job, no decision file and its preview is the 10K rendering (`"off"`, byte-identical).
#[test]
fn sc6_c2a_a_main_shot_is_cleaned_a_condition_shot_is_not() {
    let a = app();
    one_shot_template(&a);
    add_kind(&a);
    session(&a, "SC6-A");
    let (main, main_raw) = shoot(&a, "SC6-A", "MAIN", &roller_table());
    let (extra, extra_raw) = shoot(&a, "SC6-A", "EXTRA", &roller_table());
    assert_eq!((class(&a, main), class(&a, extra)), (C::Main, C::Condition));

    assert!(cleanup_jobs(&a, main) >= 1);
    let cleaned = row(&a, main);
    assert_eq!(cleaned.status, Some(CleanupStatus::Applied));
    let key = cleaned.decision_key.clone().unwrap();
    assert!(decision_file(&a, &main_raw, &key).is_file());
    let hash = cleaned.result_hash.clone().unwrap();
    assert_eq!(
        develop_row(&a, main).render_key,
        Some(preview_key(&a, main, &hash))
    );
    let (cleanup, pixels) = preview(&a, main);
    assert_eq!(cleanup, hash);
    assert_ne!(pixels, preview_10k(&a, main), "the preview is cleaned");

    assert_eq!(cleanup_jobs(&a, extra), 0);
    assert!(decision_files(&a, &extra_raw).is_empty());
    assert_eq!(row(&a, extra).decision_key, None);
    assert_eq!(
        develop_row(&a, extra).render_key,
        Some(preview_key(&a, extra, "off"))
    );
    let (cleanup, pixels) = preview(&a, extra);
    assert_eq!(cleanup, "off");
    assert_eq!(pixels, preview_10k(&a, extra));
}

/// A cleaned photo in a session without a template (the default preset, L16), classified Main.
fn cleaned_main(a: &TestApp, sku: &str) -> (i64, String) {
    add_kind(a);
    session(a, sku);
    let (id, raw) = shoot(a, sku, "PHOTO", &roller_table());
    a.review().classify(id, C::Main).unwrap();
    a.tick(0).unwrap();
    assert_eq!(row(a, id).status, Some(CleanupStatus::Applied));
    (id, raw)
}

/// SC6·C2(b) (MC-SR11 §2, M-SR12; L2, L16): a cleaned Main photo → Condition → Main through
/// `classify`. As Condition the render key's `cleanup` is `"off"` and the preview and output are
/// the 10K rendering byte for byte; back as Main its decision key, result hash and decision file
/// (bytes, modification time) are unchanged, no analysis ran again, and the stored render key is
/// the first cleaned one.
#[test]
fn sc6_c2b_condition_and_back_reuses_the_cached_decisions() {
    let a = app();
    let (id, raw) = cleaned_main(&a, "SC6-B");
    let first = row(&a, id);
    let key = first.decision_key.clone().unwrap();
    let file = decision_file(&a, &raw, &key);
    let bytes = fs::read(&file).unwrap();
    let modified = fs::metadata(&file).unwrap().modified().unwrap();
    let cleaned_key = develop_row(&a, id).render_key.clone();
    let calls = a.fake_analysis.calls();

    a.review().classify(id, C::Condition).unwrap();
    a.tick(0).unwrap();
    assert_eq!(
        develop_row(&a, id).render_key,
        Some(preview_key(&a, id, "off"))
    );
    let (cleanup, pixels) = preview(&a, id);
    assert_eq!(cleanup, "off");
    assert_eq!(pixels, preview_10k(&a, id));
    let (output_key, words) = output(&a, id);
    let resolved = develop_row(&a, id).resolved_hash.unwrap();
    assert_eq!(
        output_key,
        render_key(&resolved, "off", RenderPurpose::Output)
    );
    assert_eq!(words, output_10k(&a, id));
    assert!(roller_visible(&words));

    a.review().classify(id, C::Main).unwrap();
    a.tick(0).unwrap();
    let back = row(&a, id);
    assert_eq!(back.decision_key, first.decision_key);
    assert_eq!(back.result_hash, first.result_hash);
    assert_eq!(fs::read(&file).unwrap(), bytes);
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), modified);
    assert_eq!(a.fake_analysis.calls(), calls, "no finder run");
    assert_eq!(develop_row(&a, id).render_key, cleaned_key);
}

/// SC6·C2(c) (MC-SR11 §2): a photo that arrived as Condition, reclassified to Main → a
/// `studio_cleanup` job is queued; after `tick` it is cleaned.
#[test]
fn sc6_c2c_a_condition_arrival_reclassified_to_main_is_cleaned() {
    let a = app();
    one_shot_template(&a);
    add_kind(&a);
    session(&a, "SC6-C");
    let (first, _) = shoot(&a, "SC6-C", "MAIN", &roller_table());
    let (id, raw) = shoot(&a, "SC6-C", "EXTRA", &roller_table());
    assert_eq!(class(&a, id), C::Condition);
    assert_eq!(cleanup_jobs(&a, id), 0);
    // The main shot's place is taken: the photo becomes Main by hand after it is freed.
    a.review().classify(first, C::Condition).unwrap();
    a.review().classify(id, C::Main).unwrap();
    assert_eq!(class(&a, id), C::Main);
    assert_eq!(queued_cleanup_jobs(&a, id), 1);
    a.tick(0).unwrap();
    let cleaned = row(&a, id);
    assert_eq!(cleaned.status, Some(CleanupStatus::Applied));
    assert!(decision_file(&a, &raw, cleaned.decision_key.as_deref().unwrap()).is_file());
    assert_eq!(
        develop_row(&a, id).render_key,
        Some(preview_key(&a, id, cleaned.result_hash.as_deref().unwrap()))
    );
}

/// SC6·C2(d) (10L §What the photographer gets 4, M-SR5; L7): `cleanup_set_enabled(photo, false)`
/// on a cleaned following photo → its preview and output are the 10K rendering byte for byte;
/// the action left it `look_pinned` by hand; one undo cleans it again.
#[test]
fn sc6_c2d_switching_clean_up_off_renders_the_10k_bytes() {
    let a = app();
    let (id, _) = cleaned_main(&a, "SC6-D");
    let cleaned_key = develop_row(&a, id).render_key.clone();
    assert_eq!(develop_row(&a, id).pin_state, PinState::Following);
    let view = studio(&a).set_enabled(id, false).unwrap();
    assert!(!view.enabled);
    a.tick(0).unwrap();
    let after = develop_row(&a, id);
    assert_eq!(
        (after.pin_state, after.by_hand),
        (PinState::LookPinned, true)
    );
    assert_eq!(after.render_key, Some(preview_key(&a, id, "off")));
    let (cleanup, pixels) = preview(&a, id);
    assert_eq!(cleanup, "off");
    assert_eq!(pixels, preview_10k(&a, id));
    let (_, words) = output(&a, id);
    assert_eq!(words, output_10k(&a, id));
    assert!(roller_visible(&words));

    let s = a.store().photo(id).unwrap().session_id;
    a.history().undo(s).unwrap();
    a.tick(0).unwrap();
    assert!(row(&a, id).enabled);
    assert_eq!(develop_row(&a, id).render_key, cleaned_key);
}

/// Confirms a publish of `s` as shown with `summary` and runs it to `done`.
fn publish(a: &TestApp, s: i64, summary: &str) {
    a.confirm_as_shown(&[s], summary).unwrap();
    for _ in 0..12 {
        a.tick(1100).unwrap();
    }
    let id: i64 = db(a)
        .query_row(
            "SELECT id FROM publish_items WHERE session_id=?1 ORDER BY id DESC LIMIT 1",
            [s],
            |r| r.get(0),
        )
        .unwrap();
    let item = a.store().publish_item(id).unwrap();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
}

/// The shop's upload name of the photo's single output (`<sku>-<uid12><suffix>.jpg`).
fn upload_name(a: &TestApp, sku: &str, id: i64, suffix: &str) -> String {
    format!(
        "{sku}-{}{suffix}.jpg",
        uid12(&a.store().photo(id).unwrap().uid)
    )
}

/// The output file of the photo's current state (its name carries the output render key).
fn current_output(a: &TestApp, id: i64) -> PathBuf {
    let raw = a.store().photo(id).unwrap().raw_path;
    let key = a.app.develop_service.output_start(id).unwrap().render_key;
    let dir = a.outputs_dir(&raw);
    let found: Vec<PathBuf> = files_under(&dir)
        .into_iter()
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.ends_with(".jpg") && name.contains(hash12(&key))
        })
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

/// SC6·C2(e) (MC-SR11 §1, M-SR12, changelog 44): an unreviewed cleaned photo in the frozen main
/// list → the uploaded image is the cleaned one.
#[test]
fn sc6_c2e_an_unreviewed_photo_is_published_cleaned() {
    let a = shop_app();
    add_kind(&a);
    let s = session(&a, "SC6E");
    let (id, _) = shoot(&a, "SC6E", "PHOTO", &roller_table());
    if class(&a, id) != C::Unreviewed {
        a.review().classify(id, C::Unreviewed).unwrap();
        a.tick(0).unwrap();
    }
    assert_eq!(class(&a, id), C::Unreviewed);
    let cleaned = row(&a, id);
    assert_eq!(cleaned.status, Some(CleanupStatus::Applied));
    publish(&a, s, "Publish images");
    let file = current_output(&a, id);
    let resolved = develop_row(&a, id).resolved_hash.unwrap();
    let cleaned_key = render_key(
        &resolved,
        cleaned.result_hash.as_deref().unwrap(),
        RenderPurpose::Output,
    );
    assert!(
        file.to_string_lossy().contains(hash12(&cleaned_key)),
        "{}",
        file.display()
    );
    assert_eq!(
        a.fake_shop()
            .uploaded_sha(&upload_name(&a, "SC6E", id, ""))
            .unwrap(),
        sha256_file(&file).unwrap()
    );
}

/// SC6·C2(f) (L14, owner 2026-12-21 trace logging): a native roller photo's arrival writes
/// `cleanup.started … cause=arrival`, an accepted `cleanup.candidate`, a `cleanup.method` and
/// `cleanup.done status=applied` for that photo id.
#[test]
fn sc6_c2f_an_arrival_is_traced_in_the_log() {
    let a = app();
    add_kind(&a);
    session(&a, "SC6-F");
    let ((id, _), log) = logged(|| shoot(&a, "SC6-F", "PHOTO", &roller_table()));
    let started = lines_of(&log, "cleanup.started", id);
    assert_eq!(started.len(), 1, "{log}");
    assert!(started[0].contains("cause=arrival"), "{}", started[0]);
    assert!(started[0].contains("key="), "{}", started[0]);
    let candidates = lines_of(&log, "cleanup.candidate", id);
    assert!(
        candidates.iter().any(|l| l.contains("verdict=accepted")),
        "{log}"
    );
    assert!(!lines_of(&log, "cleanup.method", id).is_empty(), "{log}");
    let done = lines_of(&log, "cleanup.done", id);
    assert_eq!(done.len(), 1, "{log}");
    assert!(done[0].contains("status=applied"), "{}", done[0]);
    assert!(done[0].contains("reasons=[]"), "{}", done[0]);
    assert!(
        !log.contains("/Users/"),
        "no file paths in the clean-up lines"
    );
}

/// SC6·C2(g) (L14): a photo placed as Condition writes `cleanup.skipped … why=condition` and no
/// `cleanup.done`.
#[test]
fn sc6_c2g_a_condition_photo_is_logged_as_skipped() {
    let a = app();
    one_shot_template(&a);
    add_kind(&a);
    session(&a, "SC6-G");
    shoot(&a, "SC6-G", "MAIN", &roller_table());
    let ((id, _), log) = logged(|| shoot(&a, "SC6-G", "EXTRA", &roller_table()));
    assert_eq!(class(&a, id), C::Condition);
    let skipped = lines_of(&log, "cleanup.skipped", id);
    assert!(skipped.iter().any(|l| l.contains("why=condition")), "{log}");
    assert!(lines_of(&log, "cleanup.done", id).is_empty(), "{log}");
}

/// SC6·C2(h) (L14): a roller-coloured patch on a table leg (in the finder's lower band), far
/// from every contact point, is a candidate the location gate rejects: it is logged
/// `verdict=rejected` with a reason.
#[test]
fn sc6_c2h_a_rejected_candidate_is_logged_with_its_reason() {
    let a = app();
    add_kind(&a);
    session(&a, "SC6-H");
    let scene = roller_table().with_field(420, 580, 24, 20, VIOLET);
    let ((id, _), log) = logged(|| shoot(&a, "SC6-H", "PHOTO", &scene));
    let rejected: Vec<_> = lines_of(&log, "cleanup.candidate", id)
        .into_iter()
        .filter(|l| l.contains("verdict=rejected"))
        .collect();
    assert!(!rejected.is_empty(), "{log}");
    assert!(
        rejected.iter().all(|l| l.contains("why=location")),
        "{rejected:?}"
    );
    assert_eq!(row(&a, id).found.len(), 2, "the rollers are still accepted");
}

/// SC6·C2(i) (L2): undo of a Classify to Condition restores the cleaned render key.
#[test]
fn sc6_c2i_undo_of_a_classify_to_condition_restores_the_cleaned_key() {
    let a = app();
    let (id, _) = cleaned_main(&a, "SC6-I");
    let cleaned_key = develop_row(&a, id).render_key.clone();
    a.review().classify(id, C::Condition).unwrap();
    a.tick(0).unwrap();
    assert_eq!(
        develop_row(&a, id).render_key,
        Some(preview_key(&a, id, "off"))
    );
    let s = a.store().photo(id).unwrap().session_id;
    a.history().undo(s).unwrap();
    a.tick(0).unwrap();
    assert_eq!(class(&a, id), C::Main);
    assert_eq!(develop_row(&a, id).render_key, cleaned_key);
}

// ---------------------------------------------------------------- C3

/// SC6·C3(a) (MC-SR11 §4, L5): a photo stamped with set 1; set 2 made active and a new wide
/// plate taken in it → the photo's `set_id` stays 1 and its decision key is unchanged.
#[test]
fn sc6_c3a_the_stamped_set_stays_when_the_active_set_changes() {
    let a = app();
    add_kind(&a);
    session(&a, "SC6-3A");
    let first = studio(&a).active_set().unwrap();
    let (id, _) = shoot(&a, "SC6-3A", "PHOTO", &roller_table());
    let before = row(&a, id);
    assert_eq!(before.set_id, Some(first.id));
    assert!(before.decision_key.is_some());
    db(&a)
        .execute(
            "INSERT INTO studio_sets(name,active,rev,created_at) VALUES ('Second',0,1,?1)",
            [a.clock.now_ms()],
        )
        .unwrap();
    let second = studio(&a)
        .get()
        .unwrap()
        .sets
        .into_iter()
        .find(|s| s.name == "Second")
        .unwrap();
    studio(&a).set_active(second.id).unwrap();
    plate(&a, "SC6-3A", "PLATE", &SyntheticScene::new(1280, 800));
    assert_eq!(studio(&a).active_set().unwrap().id, second.id);
    a.tick(0).unwrap();
    let after = row(&a, id);
    assert_eq!(after.set_id, Some(first.id));
    assert_eq!(after.decision_key, before.decision_key);
    assert_eq!(after.wide_plate_id, None);
}

/// SC6·C3(b) (MC-SR11 §3, §6, M-SR12, 10L SRS7; L4): a new wide plate for the set → the two
/// following photos (one of them `look_pinned`, unpublished) get new decisions; the published
/// photo's decision key, file and output (name and bytes) are unchanged.
#[test]
fn sc6_c3b_a_new_plate_reaches_following_photos_only() {
    let a = shop_app();
    add_kind(&a);
    let published = session(&a, "SC6P");
    let (pinned, pinned_raw) = shoot(&a, "SC6P", "PHOTO", &roller_table());
    publish(&a, published, "Publish images");
    assert!(row(&a, pinned).pinned);
    let pinned_before = row(&a, pinned);
    let pinned_output = current_output(&a, pinned);
    let pinned_bytes = fs::read(&pinned_output).unwrap();

    session(&a, "SC6F");
    let (one, _) = shoot(&a, "SC6F", "ONE", &roller_table());
    let (two, _) = shoot(&a, "SC6F", "TWO", &roller_table());
    // A person's change makes the second `look_pinned`; it is still following for clean-up.
    let changes: psm_core::domain::develop::Layer = [("exposure".into(), json!(20))].into();
    a.app
        .develop_service
        .adjust(
            two,
            psm_core::domain::develop::LayerName::Global,
            &changes,
            None,
        )
        .unwrap();
    assert_eq!(develop_row(&a, two).pin_state, PinState::LookPinned);
    let keys = [one, two].map(|id| row(&a, id).decision_key);

    let plate_id = plate(&a, "SC6F", "PLATE", &SyntheticScene::new(1280, 800));
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    for (id, key) in [one, two].into_iter().zip(keys) {
        let now = row(&a, id);
        assert_ne!(now.decision_key, key, "photo {id} decided again");
        assert_eq!(now.wide_plate_id, Some(plate_id));
    }
    let pinned_after = row(&a, pinned);
    assert_eq!(pinned_after.decision_key, pinned_before.decision_key);
    assert_eq!(pinned_after.result_hash, pinned_before.result_hash);
    assert_eq!(pinned_after.wide_plate_id, None);
    assert!(
        decision_file(
            &a,
            &pinned_raw,
            pinned_before.decision_key.as_deref().unwrap()
        )
        .is_file()
    );
    assert_eq!(current_output(&a, pinned), pinned_output);
    assert_eq!(fs::read(&pinned_output).unwrap(), pinned_bytes);
}

// ---------------------------------------------------------------- C4

/// SC6·C4(a) (MC-SR11 §5–§6, 10L SR14): `studio_set_even_background(true)` with three photos:
/// following without override, following with override `false`, and one pinned at confirmation
/// while the switch was off → only the first one's decision key changes and it is re-cleaned
/// (evened); the pinned photo stays un-evened.
#[test]
fn sc6_c4a_the_evening_switch_reaches_following_photos_without_override() {
    let a = shop_app();
    add_kind(&a);
    let published = session(&a, "SC6Q");
    let (pinned, _) = shoot(&a, "SC6Q", "PHOTO", &roller_table());
    publish(&a, published, "Publish images");
    assert_eq!(row(&a, pinned).pinned_evening, Some(false));

    session(&a, "SC6R");
    let (plain, _) = shoot(&a, "SC6R", "PLAIN", &roller_table());
    let (kept, _) = shoot(&a, "SC6R", "KEPT", &roller_table());
    studio(&a).cleanup_set_evening(kept, Some(false)).unwrap();
    a.tick(0).unwrap();
    let before = [plain, kept, pinned].map(|id| row(&a, id).decision_key);

    studio(&a).set_even_background(true).unwrap();
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    let after = [plain, kept, pinned].map(|id| row(&a, id).decision_key);
    assert_ne!(after[0], before[0]);
    assert_eq!(after[1], before[1]);
    assert_eq!(after[2], before[2]);
    assert!(studio(&a).cleanup_get(plain).unwrap().evening);
    assert_eq!(
        develop_row(&a, plain).render_key,
        Some(preview_key(
            &a,
            plain,
            row(&a, plain).result_hash.as_deref().unwrap()
        ))
    );
    assert!(!studio(&a).cleanup_get(kept).unwrap().evening);
    assert!(!studio(&a).cleanup_get(pinned).unwrap().evening);
}

// ---------------------------------------------------------------- C5

/// The pinned photo's clean-up as C5(a) compares it, with its output file and bytes.
fn pinned_state(a: &TestApp, id: i64) -> (PhotoCleanup, bool, PathBuf, Vec<u8>, Vec<u8>) {
    let r = row(a, id);
    let raw = a.store().photo(id).unwrap().raw_path;
    let file = fs::read(decision_file(a, &raw, r.decision_key.as_deref().unwrap())).unwrap();
    let evening = studio(a).cleanup_get(id).unwrap().evening;
    let output = current_output(a, id);
    let bytes = fs::read(&output).unwrap();
    (r, evening, output, bytes, file)
}

/// SC6·C5(a) (MC-SR11 §6, M-SR12; L9): after confirmation a roller kind saved, the outline
/// edited and the evening switch turned → the pinned photo's decision key, decision file, plate
/// ids, effective evening and output file (name and bytes) are unchanged.
#[test]
fn sc6_c5a_studio_changes_never_reach_a_pinned_photo() {
    let a = shop_app();
    let kind = add_kind(&a);
    let s = session(&a, "SC6S");
    plate(&a, "SC6S", "PLATE", &SyntheticScene::new(1280, 800));
    let (id, _) = shoot(&a, "SC6S", "PHOTO", &roller_table());
    publish(&a, s, "Publish images");
    let (before, evening, output, bytes, file) = pinned_state(&a, id);
    assert!(before.pinned);

    studio(&a)
        .roller_kind_save(kind, kind_draft("Violet roller", 268.0, 292.0, 40.0))
        .unwrap();
    studio(&a)
        .set_outline(vec![[0.0, 0.5], [1.0, 0.5], [1.0, 1.0], [0.0, 1.0]])
        .unwrap();
    studio(&a).set_even_background(true).unwrap();
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    let (after, evening_after, output_after, bytes_after, file_after) = pinned_state(&a, id);
    assert_eq!(after.decision_key, before.decision_key);
    assert_eq!(after.result_hash, before.result_hash);
    assert_eq!(file_after, file);
    assert_eq!(
        (after.plate_id, after.wide_plate_id),
        (before.plate_id, before.wide_plate_id)
    );
    assert_eq!(evening_after, evening);
    assert_eq!(output_after, output);
    assert_eq!(bytes_after, bytes);
}

/// SC6·C5(b) (MC-SR11 §6, MC-ND9 §4; L6, L7): `cleanup_mark_roller` on a published photo → its
/// `retouch_gen` is the published one + 1 and its session dirty; the next publish replaces
/// exactly that photo. One undo restores its marks and its pre-mark render key (the cached
/// decision file reused), `retouch_gen` = published + 2, and the next publish uploads bytes equal
/// to the pre-mark output.
#[test]
fn sc6_c5b_a_mark_on_a_published_photo_is_a_retouch() {
    let a = shop_app();
    let kind = add_kind(&a);
    let s = session(&a, "SC6M");
    let (id, _) = shoot(&a, "SC6M", "ONE", &roller_table());
    let (other, _) = shoot(&a, "SC6M", "TWO", &roller_table());
    publish(&a, s, "Publish images");
    let first_upload = a
        .fake_shop()
        .uploaded_sha(&upload_name(&a, "SC6M", id, ""))
        .unwrap();
    let published_gen = develop_row(&a, id).retouch_gen;
    let pre_mark_key = develop_row(&a, id).render_key.clone();
    let marks_before = row(&a, id).marks;
    let staged_before = a.fake_shop().staged_filenames().len();

    let mark = MarkBox {
        x: 0.05,
        y: 0.05,
        w: 0.05,
        h: 0.05,
    };
    studio(&a).mark_roller(id, kind, mark).unwrap();
    assert_eq!(develop_row(&a, id).retouch_gen, published_gen + 1);
    assert!(a.store().session(s).unwrap().dirty);
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    assert_ne!(develop_row(&a, id).render_key, pre_mark_key);
    let summary = a
        .app
        .publish
        .as_ref()
        .unwrap()
        .preview(&[s])
        .unwrap()
        .summary;
    publish(&a, s, &summary);
    assert_eq!(
        a.fake_shop().staged_filenames()[staged_before..].to_vec(),
        vec![upload_name(&a, "SC6M", id, "-r1")]
    );
    let _ = other;

    a.history().undo(s).unwrap();
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    assert_eq!(row(&a, id).marks, marks_before);
    assert_eq!(develop_row(&a, id).render_key, pre_mark_key);
    assert_eq!(develop_row(&a, id).retouch_gen, published_gen + 2);
    publish(&a, s, "Publish images");
    assert_eq!(
        a.fake_shop()
            .uploaded_sha(&upload_name(&a, "SC6M", id, "-r2"))
            .unwrap(),
        first_upload
    );
}

/// SC6·C5(c) (MC-SR11 §6): an automatic re-clean of a following photo in a session with a ready
/// link for another photo (a new wide plate) moves no `retouch_gen` or `change_seq`.
#[test]
fn sc6_c5c_an_automatic_reclean_is_never_a_retouch() {
    let a = shop_app();
    add_kind(&a);
    let s = session(&a, "SC6N");
    let (linked, _) = shoot(&a, "SC6N", "ONE", &roller_table());
    publish(&a, s, "Publish images");
    assert!(row(&a, linked).pinned);
    let (id, _) = shoot(&a, "SC6N", "TWO", &roller_table());
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    let key = row(&a, id).decision_key;
    let gens = [linked, id].map(|p| develop_row(&a, p).retouch_gen);
    let seq = a.store().session(s).unwrap().session.change_seq;

    plate(&a, "SC6N", "PLATE", &SyntheticScene::new(1280, 800));
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    assert_ne!(
        row(&a, id).decision_key,
        key,
        "the following photo decided again"
    );
    assert_eq!([linked, id].map(|p| develop_row(&a, p).retouch_gen), gens);
    assert_eq!(a.store().session(s).unwrap().session.change_seq, seq);
}

/// SC6·C5(d) (L8): a pinned photo, a roller kind then changed (a green band), a new plate and the
/// evening switch on; then `cleanup_mark_roller` → the new decisions use the pinned plate id and
/// pinned evening, and the kind's new band (the violet rollers are no longer found; the mark is).
#[test]
fn sc6_c5d_a_person_redecides_a_pinned_photo_on_its_pinned_plate() {
    let a = shop_app();
    let kind = add_kind(&a);
    let s = session(&a, "SC6O");
    let first_plate = plate(&a, "SC6O", "PLATE1", &SyntheticScene::new(1280, 800));
    let (id, _) = shoot(&a, "SC6O", "PHOTO", &roller_table());
    publish(&a, s, "Publish images");
    let before = row(&a, id);
    assert_eq!(before.wide_plate_id, Some(first_plate));
    assert_eq!(before.found.len(), 2);

    studio(&a)
        .roller_kind_save(kind, kind_draft("Green roller", 122.0, 142.0, 30.0))
        .unwrap();
    let second_plate = plate(&a, "SC6O", "PLATE2", &SyntheticScene::new(1280, 800));
    assert_ne!(second_plate, first_plate);
    studio(&a).set_even_background(true).unwrap();
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    assert_eq!(row(&a, id).decision_key, before.decision_key);

    let mark = MarkBox {
        x: 412.0 / 1280.0,
        y: 640.0 / 800.0,
        w: 40.0 / 1280.0,
        h: 24.0 / 800.0,
    };
    studio(&a).mark_roller(id, kind, mark).unwrap();
    for _ in 0..3 {
        a.tick(0).unwrap();
    }
    let after = row(&a, id);
    assert_ne!(after.decision_key, before.decision_key);
    assert_eq!(after.wide_plate_id, Some(first_plate));
    assert!(!studio(&a).cleanup_get(id).unwrap().evening);
    assert_eq!(after.found.len(), 1, "{:?}", after.found);
    assert_eq!(after.found[0].finders, vec!["mark".to_owned()]);
}

// ---------------------------------------------------------------- C6

/// SC6·C6(g) job half (MC-SR12 §2, L12): violet rollers (hue 280°, saturation 0.6) 4 px under
/// table legs of hue 290°, saturation 0.5 (within 1 % of the long edge; the floor between them
/// keeps the finder from growing the roller into the leg) → the job records `similar_colour`.
#[test]
fn sc6_c6g_the_job_records_similar_colour() {
    let a = app();
    let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
    a.app
        .store
        .roller_kind_insert(set.id, &kind_draft("Violet roller", 274.0, 286.0, 30.0))
        .unwrap();
    session(&a, "SC6-6G");
    let mut scene = SyntheticScene::new(1280, 800)
        .with_field(400, 300, 480, 260, PLUM)
        .with_field(420, 560, 24, 76, PLUM)
        .with_field(836, 560, 24, 76, PLUM);
    for (x0, y0, x1, y1) in ROLLERS {
        scene = scene.with_field(x0, y0, x1 - x0, y1 - y0, VIOLET_60);
    }
    let (id, _) = shoot(&a, "SC6-6G", "PHOTO", &scene);
    let cleaned = row(&a, id);
    assert_eq!(cleaned.found.len(), 2, "{:?}", cleaned.found);
    assert_eq!(cleaned.status, Some(CleanupStatus::Check));
    assert_eq!(cleaned.reasons, vec![CheckReason::SimilarColour]);
}

fn textured_table() -> SyntheticScene {
    table_in(
        SyntheticScene::textured_floor(1280, 800, 11),
        RED,
        Some(VIOLET),
    )
}

/// SC6·C6(h) (MC-SR12 §2, MC-SR8 §3, 10L SR17): the job's reasons — a roller on a textured floor
/// (surround unavailable, no wide plate) → [no_method]; a wide plate that does not register the
/// photo with the shot's set extension on → [set_region_unknown]; both at once →
/// [no_method, set_region_unknown]. `camera_moved` is recorded in none of them.
#[test]
fn sc6_c6h_each_first_build_reason_is_recorded_alone_and_together() {
    // A wider gate: the rollers' feet sit below the legs' contact points on the textured floor.
    let wide_kind = |a: &TestApp| {
        let set = a.app.store.studio_active_set(a.clock.now_ms()).unwrap();
        a.app
            .store
            .roller_kind_insert(set.id, &kind_draft("Violet roller", 270.0, 290.0, 60.0))
            .unwrap();
    };
    // [no_method]: no wide plate.
    let a = app();
    wide_kind(&a);
    session(&a, "SC6-H1");
    let (id, _) = shoot(&a, "SC6-H1", "PHOTO", &textured_table());
    assert_eq!(row(&a, id).reasons, vec![CheckReason::NoMethod]);

    // [set_region_unknown]: a featureless wide plate the photo cannot register to.
    let a = app();
    session(&a, "SC6-H2");
    plate(
        &a,
        "SC6-H2",
        "PLATE",
        &SyntheticScene::lit_floor(1280, 800, 0.9, 0.9, None, false),
    );
    let photo =
        SyntheticScene::lit_floor(1280, 800, 0.9, 0.9, None, false).with_piece(440, 220, 360, 360);
    let (id, _) = shoot(&a, "SC6-H2", "PHOTO", &photo);
    let r = row(&a, id);
    assert_eq!(r.reasons, vec![CheckReason::SetRegionUnknown]);
    assert_eq!(r.status, Some(CleanupStatus::Check));

    // Both at once.
    let a = app();
    wide_kind(&a);
    session(&a, "SC6-H3");
    plate(
        &a,
        "SC6-H3",
        "PLATE",
        &SyntheticScene::lit_floor(1280, 800, 0.9, 0.9, None, false),
    );
    let (id, _) = shoot(&a, "SC6-H3", "PHOTO", &textured_table());
    let r = row(&a, id);
    assert_eq!(
        r.reasons,
        vec![CheckReason::NoMethod, CheckReason::SetRegionUnknown]
    );
    assert!(!r.reasons.contains(&CheckReason::CameraMoved));
}

/// SC6·C6(i) (L13, MC-SR9 §8, N16): the arrival job on a close-up whose mask is untrusted → the
/// roller rebuilt (`surround`), no shift, status `check` [mask_untrusted].
#[test]
fn sc6_c6i_an_untrusted_mask_is_check_clean_up() {
    let a = app();
    add_kind(&a);
    session(&a, "SC6-6I");
    let scene = SyntheticScene::new(1280, 800)
        .with_field(0, 100, 1280, 400, RED)
        .with_field(600, 500, 40, 24, VIOLET);
    let (id, raw) = shoot(&a, "SC6-6I", "PHOTO", &scene);
    let r = row(&a, id);
    assert_eq!(r.status, Some(CleanupStatus::Check));
    assert_eq!(r.reasons, vec![CheckReason::MaskUntrusted]);
    assert_eq!(r.methods, vec![Some("surround@1".to_owned())]);
    let bytes = fs::read(decision_file(&a, &raw, r.decision_key.as_deref().unwrap())).unwrap();
    let decisions: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(decisions["shift"], json!([]));
    assert_eq!(decisions["mask_untrusted"], json!(true));
}

// ---------------------------------------------------------------- C7

/// SC6·C7(a) (MC-SR12 §3, M-SR13, 10L SR10; L18): a session with one `check` photo (reasons
/// `set_region_unknown`, `similar_colour`, in that stored order) and two clean ones → the preview
/// names it with both reasons; `confirm` succeeds; the photo is uploaded as shown; the run's
/// frozen confirmation text contains the line.
#[test]
fn sc6_c7a_the_publish_names_the_check_photo_and_never_blocks() {
    let a = shop_app();
    add_kind(&a);
    let s = session(&a, "SC6C");
    let (check, check_raw) = shoot(&a, "SC6C", "CHECK", &roller_table());
    let (one, _) = shoot(&a, "SC6C", "ONE", &roller_table());
    let (two, _) = shoot(&a, "SC6C", "TWO", &roller_table());
    // The fixture: the first photo's decided row carries the two reasons (status `check`).
    db(&a)
        .execute(
            "UPDATE photo_cleanup SET status='check',reasons='[\"set_region_unknown\",\"similar_colour\"]' WHERE photo_id=?1",
            [check],
        )
        .unwrap();
    let preview = a.app.publish.as_ref().unwrap().preview(&[s]).unwrap();
    let file = Path::new(&check_raw)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        preview.items[0].cleanup_check,
        vec![(
            check,
            file.clone(),
            vec![CheckReason::SetRegionUnknown, CheckReason::SimilarColour]
        )]
    );
    let line = format!(
        "Check clean-up: {file} (set outline unknown; roller near a part of similar colour)"
    );
    assert!(preview.summary.contains(&line), "{}", preview.summary);
    assert!(preview.summary.ends_with(&line), "the line is last");

    publish(&a, s, &preview.summary);
    let frozen: String = db(&a)
        .query_row(
            "SELECT confirmed_summary FROM publish_runs ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(frozen.contains(&line), "{frozen}");
    for id in [check, one, two] {
        assert_eq!(
            a.fake_shop()
                .uploaded_sha(&upload_name(&a, "SC6C", id, ""))
                .unwrap(),
            sha256_file(&current_output(&a, id)).unwrap(),
            "photo {id} uploaded as shown"
        );
    }
}

// ---------------------------------------------------------------- C8

fn disk_free(a: &TestApp, bytes: u64) {
    a.app.disk_space().set(Arc::new(move |_: &Path| {
        Ok(psm_infra::disk::FreeSpace {
            available_bytes: bytes,
            disk: "the test disk".into(),
        })
    }));
}

/// SC6·C8(a) (MC-SR7 §6; L10, L11): under a low budget, a superseded plate still referenced by a
/// pinned photo's `photo_cleanup` and a superseded plate nothing references both stay (plates are
/// a kept kind; no plate file is ever a candidate), and the pinned photo's decision file stays.
#[test]
fn sc6_c8a_plates_and_pinned_decision_files_are_never_cleared() {
    let a = app();
    add_kind(&a);
    session(&a, "SC6-8A");
    let referenced = plate(&a, "SC6-8A", "PLATE1", &SyntheticScene::new(1280, 800));
    let (id, raw) = shoot(&a, "SC6-8A", "PHOTO", &roller_table());
    a.store()
        .transaction(&mut |tx| {
            psm_core::services::develop::DevelopService::pin_for_confirmation(tx, id)
        })
        .unwrap();
    let pinned = row(&a, id);
    assert!(pinned.pinned);
    assert_eq!(pinned.wide_plate_id, Some(referenced));
    let decisions = decision_file(&a, &raw, pinned.decision_key.as_deref().unwrap());
    assert!(decisions.is_file());
    let unreferenced = plate(&a, "SC6-8A", "PLATE2", &SyntheticScene::new(1280, 800));
    let current = plate(&a, "SC6-8A", "PLATE3", &SyntheticScene::new(1280, 800));
    assert!(current != unreferenced && unreferenced != referenced);
    let set = studio(&a).active_set().unwrap();
    let plates = a.app.store.plates(set.id).unwrap();
    let path = |plate_id: i64| {
        let p = plates.iter().find(|p| p.id == plate_id).unwrap();
        psm_infra::media_store::PlateFiles(a.app.paths.clone()).path(&p.file)
    };
    let kept = [path(referenced), path(unreferenced)];
    for file in &kept {
        assert!(file.is_file(), "{}", file.display());
    }

    disk_free(&a, 1_000);
    let mut cleared = Vec::new();
    for _ in 0..10 {
        a.clock.advance(3_000);
        cleared.extend(a.app.storage.tick().unwrap().cleared);
    }
    for file in &kept {
        assert!(file.is_file(), "{}", file.display());
    }
    let plates_dir = a.app.paths.root.join("plates");
    assert!(
        cleared.iter().all(|c| !c.path.starts_with(&plates_dir)),
        "{cleared:?}"
    );
    assert!(decisions.is_file(), "the pinned decision file stays");
}

/// SC6·C8(b) (M-SR7, PC-9; L21): three clean-up decision runs of 800, 900 and 2 500 ms →
/// `cleanup_p95_ms` = 2500; a job that ran a decision records its measure.
#[test]
fn sc6_c8b_readiness_reports_the_clean_up_p95() {
    let a = app();
    assert_eq!(a.app.readiness.get().unwrap().cleanup_p95_ms, None);
    add_kind(&a);
    session(&a, "SC6-8B");
    shoot(&a, "SC6-8B", "PHOTO", &roller_table());
    assert!(a.app.readiness.get().unwrap().cleanup_p95_ms.is_some());

    let a = app();
    for ms in [800, 900, 2500] {
        a.app.readiness.record("studio_cleanup", ms).unwrap();
    }
    let readiness = a.app.readiness.get().unwrap();
    assert_eq!(readiness.cleanup_p95_ms, Some(2500));
    assert!(!readiness.ready, "reported, not part of ready");
}
