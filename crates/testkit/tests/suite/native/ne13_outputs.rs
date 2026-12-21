//! NE13 (book `10M` MC-ND10 §1–§3, MC-ND9 §5–§7, MC-ND11 §2, MC-ND12 §5, MC-ND14 §3; `10K` NS5,
//! NS6; `10D` MC-28; `07B` MC-21; `10F` rule 3): native outputs. Every output of a natively
//! developed photo is rendered from its RAW through the engine lane at purpose `output`, framed
//! and encoded by the MC-28 renderer, cached under its output render key; no master; export and
//! publish of a native session never call the editing provider; a published native photo is
//! replaced exactly when a person changed it; derived files are cleared by the budget before
//! masters, a pinned photo's mask kept. One behaviour test per criterion row, on `TestApp` with
//! the fake engine, the fake Capture One and the fake shop.
use psm_core::{
    domain::{
        composition::{
            CompositionKind, CompositionValues, Flip, Orientation, OutputSlot, Rect, Shape,
        },
        develop::{
            Calibration, CameraBaseline, Finished, FinishedPixels, Layer, LayerName, LookId,
            PhotoDevelop, PinState, RecipeLayers, RenderPurpose,
        },
        output::OutputFormat,
        photo::{Classification as C, Photo},
        session::PublishStep,
    },
    events::{AppEvent, ExportState},
    mechanisms::{
        canon::canon,
        develop::{hash12, render_key},
        hash::sha256_file,
    },
    ports::{clock::Clock, commerce::CommerceAdapter, develop::DevelopEngine, images::uid12},
    services::{develop::DevelopService, looks::LooksService, storage::Cleared},
};
use psm_infra::imaging::{metadata, render};
use psm_testkit::{
    ConfirmAsShown, TestApp,
    fake_develop::{SCENE_DATE_TIME, SyntheticScene},
    fixtures::synthetic_master::{Meta, Pattern, SyntheticMaster},
};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

// ---------------------------------------------------------------------------------------------
// helpers

const RED: [u8; 3] = [230, 20, 20];
const BLUE: [u8; 3] = [20, 20, 230];
/// The output format of these tests: smaller than every scene, so each output is resized.
const FORMAT: OutputFormat = OutputFormat {
    long_edge: 300,
    quality: 90,
};

/// A shop app (P62's: fake document, fake shop, the condition field) whose new sessions are
/// native, with no shadow previews and the small output format.
fn native_app() -> TestApp {
    let mut a = crate::p62_retention_after_publish::shop_app();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    a.app.export.set_format(FORMAT);
    a
}

fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "Sideboard", None)
        .unwrap()
        .1
        .session
        .id
}

fn photo_of(a: &TestApp, raw: &str) -> Photo {
    let id: i64 = db(a)
        .query_row(
            "SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1",
            [raw],
            |r| r.get(0),
        )
        .unwrap();
    a.store().photo(id).unwrap()
}

/// `scene` arrives in the session folder `sku` (watcher), is developed natively and sorted Main.
fn shoot_scene(a: &TestApp, sku: &str, name: &str, scene: &SyntheticScene) -> Photo {
    let path = scene.write(&a.capture_root().join(sku), name).unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    let photo = photo_of(a, &raw);
    a.review().classify(photo.id, C::Main).unwrap();
    a.store().photo(photo.id).unwrap()
}

/// A 600 × 400 scene with a red field, its fields shifted by `n` so each RAW differs.
fn shoot(a: &TestApp, sku: &str, name: &str, n: u32) -> Photo {
    let scene = SyntheticScene::new(600, 400).with_field(40 + 10 * n, 60, 200, 150, RED);
    shoot_scene(a, sku, name, &scene)
}

fn row(a: &TestApp, id: i64) -> PhotoDevelop {
    a.app.develop_service.get(id).unwrap()
}

fn seq(a: &TestApp, session: i64) -> i64 {
    a.store().session(session).unwrap().session.change_seq
}

fn exposure(value: i64) -> Layer {
    let mut changes = Layer::new();
    changes.insert("exposure".into(), json!(value));
    changes
}

fn adjust(a: &TestApp, id: i64, value: i64) {
    a.app
        .develop_service
        .adjust(id, LayerName::Global, &exposure(value), None)
        .unwrap();
}

fn layer(control: &str, value: i64) -> RecipeLayers {
    let mut layers = RecipeLayers::default();
    layers.global.insert(control.into(), json!(value));
    layers
}

fn render_output_jobs(a: &TestApp, statuses: &str) -> i64 {
    db(a)
        .query_row(
            &format!(
                "SELECT COUNT(*) FROM jobs WHERE kind='render_output' AND status IN ({statuses})"
            ),
            [],
            |r| r.get(0),
        )
        .unwrap()
}

/// `tick(0)` until no `render_output` row is queued or running.
fn drain_outputs(a: &TestApp) {
    for _ in 0..20 {
        a.tick(0).unwrap();
        if render_output_jobs(a, "'queued','running'") == 0 {
            return;
        }
    }
    panic!("render_output rows did not drain");
}

fn export_states(a: &TestApp) -> Vec<(ExportState, Option<String>)> {
    a.events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            AppEvent::ExportProgress { state, reason, .. } => Some((*state, reason.clone())),
            _ => None,
        })
        .collect()
}

/// A local export of the session, run to its end; it must end `done`.
fn export(a: &TestApp, s: i64) {
    a.app.export.run(s).unwrap();
    drain_outputs(a);
    assert_eq!(
        export_states(a).last().cloned(),
        Some((ExportState::Done, None))
    );
}

fn exported(a: &TestApp, sku: &str, name: &str) -> PathBuf {
    a.export_root().join(sku).join(name)
}

fn manifest(a: &TestApp, sku: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(exported(a, sku, "manifest.json")).unwrap()).unwrap()
}

/// The `.jpg` file names in the RAW's output cache, sorted.
fn outputs(a: &TestApp, raw: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(a.outputs_dir(raw))
        .map(|entries| {
            entries
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".jpg"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// MC-ND10 §1–§2 (projection L10): the output name the photo's current state must have.
fn expected_output(a: &TestApp, photo: &Photo, slot: &str) -> String {
    let r = row(a, photo.id);
    let key = render_key(
        r.resolved_hash.as_deref().unwrap(),
        "off",
        RenderPurpose::Output,
    );
    let revision = a.composition(photo.id).unwrap().revision;
    format!(
        "{}-{slot}-h{}-r{revision}-{}.jpg",
        uid12(&photo.uid),
        hash12(&key),
        FORMAT.format_key()
    )
}

fn output_calls(a: &TestApp) -> usize {
    a.fake_engine
        .calls()
        .iter()
        .filter(|(develop, _)| develop.purpose == RenderPurpose::Output)
        .count()
}

/// A square frame of the left half (300 × 300 of a 600 × 400 frame).
fn left_square() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.0,
            y: 0.125,
            w: 0.5,
            h: 0.75,
        },
    }
}

fn exif_of(path: &Path) -> exif::Exif {
    exif::Reader::new()
        .read_from_container(&mut std::io::BufReader::new(fs::File::open(path).unwrap()))
        .unwrap()
}

fn ascii(exif: &exif::Exif, tag: exif::Tag) -> Option<Vec<u8>> {
    match &exif.get_field(tag, exif::In::PRIMARY)?.value {
        exif::Value::Ascii(parts) => parts.first().cloned(),
        _ => None,
    }
}

fn confirm(a: &TestApp, s: i64) {
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(&[s], "Publish images")
        .unwrap();
}

fn drain_publish(a: &TestApp) {
    for _ in 0..12 {
        a.tick(1100).unwrap();
    }
}

fn latest_item(a: &TestApp, s: i64) -> psm_core::domain::publish::PublishItem {
    let id: i64 = db(a)
        .query_row(
            "SELECT id FROM publish_items WHERE session_id=?1 ORDER BY id DESC LIMIT 1",
            [s],
            |r| r.get(0),
        )
        .unwrap();
    a.store().publish_item(id).unwrap()
}

/// Confirms a publish of the session and runs it to `done`.
fn publish(a: &TestApp, s: i64) {
    confirm(a, s);
    drain_publish(a);
    let item = latest_item(a, s);
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
}

fn staged(a: &TestApp) -> Vec<String> {
    a.fake_shop().staged_filenames()
}

/// The shop's upload name of the photo's single output (`<sku>-<uid12><suffix>.jpg`).
fn upload_name(sku: &str, photo: &Photo, suffix: &str) -> String {
    format!("{sku}-{}{suffix}.jpg", uid12(&photo.uid))
}

fn item_id(a: &TestApp, s: i64) -> i64 {
    a.store().session(s).unwrap().session.item_id.unwrap()
}

fn link_revision(a: &TestApp, s: i64, photo: &Photo) -> i64 {
    a.store()
        .photo_link(photo.id, item_id(a, s), "gallery", OutputSlot::Single)
        .unwrap()
        .unwrap()
        .revision
}

fn product_media(a: &TestApp) -> usize {
    let product = a.fake_shop().state.lock().unwrap().products[0]
        .external_id
        .clone();
    a.fake_shop().item_get(&product).unwrap().media.len()
}

/// `(adjusted_gen, retouch_gen)` of the RAW's `raw_state` row, `None` without one.
fn raw_state(a: &TestApp, raw: &str) -> Option<(i64, i64)> {
    db(a)
        .query_row(
            "SELECT adjusted_gen,retouch_gen FROM raw_state WHERE raw_path=?1",
            [raw],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .unwrap()
}

/// Three native photos of `K`, published once (Done); photos 1 and 3 adjusted once before.
fn published_three(a: &TestApp) -> (i64, [Photo; 3]) {
    let s = session(a, "K");
    let photos = [
        shoot(a, "K", "A", 0),
        shoot(a, "K", "B", 1),
        shoot(a, "K", "C", 2),
    ];
    adjust(a, photos[0].id, 20);
    adjust(a, photos[2].id, -20);
    a.tick(1000).unwrap();
    publish(a, s);
    for photo in &photos {
        assert_eq!(row(a, photo.id).pin_state, PinState::Pinned);
    }
    (s, photos)
}

// ---------------------------------------------------------------------------------------------
// NE13·C1 — the output of a native photo (MC-ND10 §2–§3, 10K NS5)

#[test]
fn ne13_c1a_one_output_from_the_raw_no_master() {
    let a = native_app();
    let s = session(&a, "K");
    let photo = shoot(&a, "K", "A", 0);
    let calls_before = output_calls(&a);
    export(&a, s);
    // One output, named by the photo row's uid12, its slot, its output render key, the
    // composition revision and the format key.
    assert_eq!(
        outputs(&a, &photo.raw_path),
        vec![expected_output(&a, &photo, "single")]
    );
    let file = exported(&a, "K", "K_01_main.jpg");
    let image = a.decode(&file).unwrap();
    assert_eq!(image.width().max(image.height()), FORMAT.long_edge);
    assert!(!a.masters_dir(&photo.raw_path).exists());
    // The engine developed the RAW for an output: purpose `output` (the fake's full size).
    let calls = a.fake_engine.calls();
    let outputs_made: Vec<_> = calls
        .iter()
        .filter(|(develop, _)| develop.purpose == RenderPurpose::Output)
        .collect();
    assert_eq!(outputs_made.len(), calls_before + 1);
    let (develop, finish) = outputs_made.last().unwrap();
    assert_eq!(develop.raw, PathBuf::from(&photo.raw_path));
    assert_eq!(finish.purpose, RenderPurpose::Output);
    // MC-ND11 §2 (projection L7): the engine identity is recorded with the output.
    assert_eq!(
        manifest(&a, "K")["outputs"]["K_01_main.jpg"]["engine"],
        a.fake_engine.identity().unwrap()
    );
}

#[test]
fn ne13_c1b_the_framing_is_applied_to_the_developed_pixels() {
    let a = native_app();
    let s = session(&a, "K");
    let photo = shoot_scene(
        &a,
        "K",
        "A",
        &SyntheticScene::two_fields(600, 400, RED, BLUE),
    );
    a.app.compositions.set(photo.id, left_square()).unwrap();
    export(&a, s);
    let image = a.decode(&exported(&a, "K", "K_01_main.jpg")).unwrap();
    assert_eq!((image.width(), image.height()), (300, 300));
    for pixel in image.pixels() {
        let [r, g, b] = pixel.0;
        // Red throughout: no blue field and no red-blue edge (the fake's look and the JPEG
        // leave a little green and blue in the red).
        assert!(r >= 200 && g <= 80 && b <= 80, "{:?}", pixel.0);
    }
}

#[test]
fn ne13_c1c_the_raws_metadata_through_the_allowlist() {
    let a = native_app();
    let s = session(&a, "K");
    shoot(&a, "K", "A", 0);
    export(&a, s);
    let out = exif_of(&exported(&a, "K", "K_01_main.jpg"));
    assert_eq!(ascii(&out, exif::Tag::Make), Some(b"FAKE".to_vec()));
    assert_eq!(ascii(&out, exif::Tag::Model), Some(b"SCENE-1".to_vec()));
    assert_eq!(
        ascii(&out, exif::Tag::DateTimeOriginal),
        Some(SCENE_DATE_TIME.as_bytes().to_vec())
    );
    assert!(
        out.get_field(exif::Tag::LensModel, exif::In::PRIMARY)
            .is_none()
    );
    assert_eq!(
        out.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
            .and_then(|f| f.value.get_uint(0)),
        Some(1)
    );
    // P29 C5(a)'s allowlist, exactly.
    let allowed = [
        exif::Tag::Make,
        exif::Tag::Model,
        exif::Tag::DateTimeOriginal,
        exif::Tag::Copyright,
        exif::Tag::Orientation,
        exif::Tag::ExifVersion,
        exif::Tag::ColorSpace,
        exif::Tag::PixelXDimension,
        exif::Tag::PixelYDimension,
        exif::Tag::ResolutionUnit,
        exif::Tag::XResolution,
        exif::Tag::YResolution,
        exif::Tag::YCbCrPositioning,
        exif::Tag::ExifIFDPointer,
    ];
    for field in out.fields() {
        assert!(
            field.tag.context() != exif::Context::Gps,
            "GPS field {}",
            field.tag
        );
        assert!(allowed.contains(&field.tag), "tag {}", field.tag);
    }
}

// ---------------------------------------------------------------------------------------------
// NE13·C2 — one renderer for a master file and pixels in memory (MC-ND10 §3)

#[test]
fn ne13_c2a_render_frame_equals_render_output_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    let master = SyntheticMaster {
        meta: Meta {
            make: Some("Sony".into()),
            model: Some("ILCE-7RM5".into()),
            date_time_original: Some("2026:12:21 09:00:00".into()),
            copyright: None,
            orientation: Some(1),
            gps: true,
        },
        ..SyntheticMaster::with(
            600,
            400,
            Pattern::Marks {
                cols: vec![10, 200, 401],
                rows: vec![33, 250],
                ink: [0x1000, 0x8000, 0xF000],
                paper: [0xC000, 0xA000, 0x4000],
            },
        )
    };
    let path = dir.path().join("master.tif");
    fs::write(&path, master.bytes()).unwrap();
    let values = CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Original,
        orientation: Orientation::Named,
        quarter_turns: 1,
        flip: Flip::Horizontal,
        straighten: 2.5,
        rect: Rect {
            x: 0.1,
            y: 0.1,
            w: 0.8,
            h: 0.8,
        },
    };
    let format = OutputFormat {
        long_edge: 200,
        quality: 90,
    };
    let from_file = dir.path().join("from-file.jpg");
    render::render_output(&path, &values, OutputSlot::Single, &format, &from_file).unwrap();
    // The same samples in memory, as the engine hands them over: sRGB RGBA16.
    let decoded = image::open(&path).unwrap().into_rgb16();
    let (width, height) = decoded.dimensions();
    let samples: Vec<u16> = decoded
        .into_raw()
        .chunks(3)
        .flat_map(|p| [p[0], p[1], p[2], u16::MAX])
        .collect();
    let in_memory = dir.path().join("in-memory.jpg");
    render::render_frame(
        Finished {
            width,
            height,
            pixels: FinishedPixels::Rgba16(samples),
        },
        &values,
        OutputSlot::Single,
        &format,
        &metadata::read_master(&path),
        &in_memory,
    )
    .unwrap();
    assert_eq!(fs::read(&from_file).unwrap(), fs::read(&in_memory).unwrap());
}

// ---------------------------------------------------------------------------------------------
// NE13·C3 — one file per row and state (MC-ND10 invariant, M-ND10)

#[test]
fn ne13_c3a_two_rows_on_one_raw_output_their_own_files() {
    let a = native_app();
    let first = session(&a, "K1");
    let second = session(&a, "K2");
    let original = shoot(&a, "K1", "A", 0);
    a.review().copy_photos(&[original.id], second).unwrap();
    a.tick(1000).unwrap();
    let copy = a
        .store()
        .photos_in_session(second)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == original.raw_path)
        .unwrap();
    a.review().classify(copy.id, C::Main).unwrap();
    adjust(&a, original.id, 60);
    adjust(&a, copy.id, -60);
    a.tick(1000).unwrap();
    export(&a, first);
    export(&a, second);
    let mut expected = vec![
        expected_output(&a, &original, "single"),
        expected_output(&a, &copy, "single"),
    ];
    expected.sort();
    assert_eq!(outputs(&a, &original.raw_path), expected);
    assert_ne!(uid12(&original.uid), uid12(&copy.uid));
    let dir = a.outputs_dir(&original.raw_path);
    let pixels = |photo: &Photo| {
        a.decode(&dir.join(expected_output(&a, photo, "single")))
            .unwrap()
            .into_raw()
    };
    assert_ne!(pixels(&original), pixels(&copy));
}

#[test]
fn ne13_c3b_each_change_gives_a_new_file_name() {
    let a = native_app();
    let s = session(&a, "K");
    let photo = shoot(&a, "K", "A", 0);
    export(&a, s);
    let mut previous = expected_output(&a, &photo, "single");
    let changes: [(&str, &dyn Fn()); 3] = [
        ("resolved hash", &|| adjust(&a, photo.id, 50)),
        ("composition revision", &|| {
            a.app.compositions.set(photo.id, left_square()).unwrap();
        }),
        ("output format", &|| {
            a.app.export.set_format(OutputFormat {
                long_edge: 300,
                quality: 80,
            })
        }),
    ];
    for (what, change) in changes {
        change();
        a.tick(1000).unwrap();
        export(&a, s);
        let format_key = a.app.export.format().format_key();
        let current =
            expected_output(&a, &photo, "single").replace(&FORMAT.format_key(), &format_key);
        assert_ne!(current, previous, "{what}");
        let file = a.outputs_dir(&photo.raw_path).join(&current);
        assert!(file.is_file(), "{what}: {current}");
        assert_eq!(
            sha256_file(&exported(&a, "K", "K_01_main.jpg")).unwrap(),
            sha256_file(&file).unwrap(),
            "{what}"
        );
        assert!(
            !a.outputs_dir(&photo.raw_path).join(&previous).exists(),
            "{what}: the previous output is not kept for the new export"
        );
        previous = current;
    }
}

/// The fake scene's camera.
const CAMERA: &str = "FAKE|SCENE-1";

fn baseline(scale: f64) -> CameraBaseline {
    CameraBaseline {
        camera_key: CAMERA.into(),
        rev: 0,
        calibration: Calibration {
            matrix: [[scale, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            lut_digest: None,
        },
        tone_curve: Vec::new(),
        chart_edition: "test".into(),
        delta_e_mean: None,
        delta_e_max: None,
        created_at: None,
    }
}

fn look(a: &TestApp, name: &str, value: i64) -> LookId {
    LooksService::new(a.app.store.as_ref())
        .create(name, &layer("contrast", value), None, a.clock.now_ms())
        .unwrap()
        .id
}

fn pin(a: &TestApp, id: i64) {
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, id))
        .unwrap();
}

#[test]
fn ne13_c3c_a_pinned_photos_output_is_unchanged_by_changes_elsewhere() {
    let a = native_app();
    let s = session(&a, "K");
    let pinned = shoot(&a, "K", "A", 0);
    let other = shoot(&a, "K", "B", 1);
    let id = look(&a, "Studio", 10);
    a.app.develop_service.set_look(pinned.id, Some(id)).unwrap();
    a.app.develop_service.set_look(other.id, Some(id)).unwrap();
    pin(&a, pinned.id);
    assert_eq!(row(&a, pinned.id).pin_state, PinState::Pinned);
    a.tick(1000).unwrap();
    export(&a, s);
    let name = expected_output(&a, &pinned, "single");
    let file = a.outputs_dir(&pinned.raw_path).join(&name);
    let bytes = fs::read(&file).unwrap();
    // A new look revision, a new baseline, a new session layer, another photo adjusted.
    a.app
        .develop_service
        .save_look(id, &layer("contrast", 40), None)
        .unwrap();
    a.app.develop_service.put_baseline(&baseline(1.2)).unwrap();
    a.app
        .develop_service
        .set_session_layer(s, &layer("contrast", -30))
        .unwrap();
    adjust(&a, other.id, 70);
    a.tick(1000).unwrap();
    export(&a, s);
    assert_eq!(outputs(&a, &pinned.raw_path), vec![name.clone()]);
    assert_eq!(fs::read(&file).unwrap(), bytes);
    assert_eq!(fs::read(exported(&a, "K", "K_01_main.jpg")).unwrap(), bytes);
}

// ---------------------------------------------------------------------------------------------
// NE13·C4 — 07B for native photos (MC-ND9 §5, M-ND9)

#[test]
fn ne13_c4a_a_persons_change_replaces_exactly_that_photo() {
    let a = native_app();
    let (s, [p1, p2, p3]) = published_three(&a);
    assert_eq!(product_media(&a), 3);
    let first_upload = a
        .fake_shop()
        .uploaded_sha(&upload_name("K", &p2, ""))
        .unwrap();
    let revisions = [&p1, &p3].map(|p| link_revision(&a, s, p));
    let staged_before = staged(&a).len();
    adjust(&a, p2.id, 40);
    assert!(a.store().session(s).unwrap().dirty);
    a.tick(1000).unwrap();
    publish(&a, s);
    assert_eq!(
        staged(&a)[staged_before..].to_vec(),
        vec![upload_name("K", &p2, "-r1")]
    );
    let current = a
        .outputs_dir(&p2.raw_path)
        .join(expected_output(&a, &p2, "single"));
    let second_upload = a
        .fake_shop()
        .uploaded_sha(&upload_name("K", &p2, "-r1"))
        .unwrap();
    assert_eq!(second_upload, sha256_file(&current).unwrap());
    assert_ne!(second_upload, first_upload);
    assert_eq!(link_revision(&a, s, &p2), 1);
    assert_eq!([&p1, &p3].map(|p| link_revision(&a, s, p)), revisions);
    assert_eq!(product_media(&a), 3);
}

#[test]
fn ne13_c4b_a_new_look_revision_dirties_nothing_on_pinned_photos() {
    let mut a = native_app();
    let id = look(&a, "Studio", 10);
    a.settings_set(&json!({"development": {"main_look": id}}))
        .unwrap();
    let (s, photos) = published_three(&a);
    for photo in &photos {
        assert_eq!(row(&a, photo.id).look_id, Some(id));
    }
    let before = seq(&a, s);
    let revisions = photos.each_ref().map(|p| link_revision(&a, s, p));
    let staged_before = staged(&a).len();
    a.app
        .develop_service
        .save_look(id, &layer("contrast", 50), None)
        .unwrap();
    a.tick(1000).unwrap();
    assert_eq!(seq(&a, s), before);
    publish(&a, s);
    assert_eq!(staged(&a).len(), staged_before);
    assert_eq!(
        photos.each_ref().map(|p| link_revision(&a, s, p)),
        revisions
    );
}

#[test]
fn ne13_c4c_a_change_on_a_copy_leaves_the_published_session_alone() {
    let a = native_app();
    let (s, photos) = published_three(&a);
    let elsewhere = session(&a, "L");
    let raw = photos[1].raw_path.clone();
    let state_before = raw_state(&a, &raw);
    let before = seq(&a, s);
    let revisions = photos.each_ref().map(|p| link_revision(&a, s, p));
    let staged_before = staged(&a).len();
    a.review().copy_photos(&[photos[1].id], elsewhere).unwrap();
    a.tick(1000).unwrap();
    let copy = a
        .store()
        .photos_in_session(elsewhere)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == raw)
        .unwrap();
    let copy_gen = row(&a, copy.id).adjusted_gen;
    adjust(&a, copy.id, 45);
    a.tick(1000).unwrap();
    assert!(row(&a, copy.id).adjusted_gen > copy_gen);
    assert_eq!(raw_state(&a, &raw), state_before);
    assert_eq!(seq(&a, s), before);
    assert!(!a.store().session(s).unwrap().dirty);
    publish(&a, s);
    assert_eq!(staged(&a).len(), staged_before);
    assert_eq!(
        photos.each_ref().map(|p| link_revision(&a, s, p)),
        revisions
    );
}

// ---------------------------------------------------------------------------------------------
// NE13·C5 — a stale output is never exported (MC-ND10 §3, 10D MC-28); export does not pin

#[test]
fn ne13_c5a_a_stale_output_is_rendered_again_never_copied() {
    let a = native_app();
    let s = session(&a, "K");
    let photo = shoot(&a, "K", "A", 0);
    export(&a, s);
    let old = a
        .outputs_dir(&photo.raw_path)
        .join(expected_output(&a, &photo, "single"));
    let old_sha = sha256_file(&old).unwrap();
    let rendered = output_calls(&a);
    adjust(&a, photo.id, -70);
    a.tick(1000).unwrap();
    export(&a, s);
    assert_eq!(output_calls(&a), rendered + 1);
    let new = a
        .outputs_dir(&photo.raw_path)
        .join(expected_output(&a, &photo, "single"));
    assert_ne!(new, old);
    let exported_sha = sha256_file(&exported(&a, "K", "K_01_main.jpg")).unwrap();
    assert_eq!(exported_sha, sha256_file(&new).unwrap());
    assert_ne!(exported_sha, old_sha);
}

#[test]
fn ne13_c5b_export_does_not_pin() {
    let a = native_app();
    let s = session(&a, "K");
    let photos = [shoot(&a, "K", "A", 0), shoot(&a, "K", "B", 1)];
    for photo in &photos {
        assert_eq!(row(&a, photo.id).pin_state, PinState::Following);
    }
    export(&a, s);
    for photo in &photos {
        assert_eq!(row(&a, photo.id).pin_state, PinState::Following);
    }
}

// ---------------------------------------------------------------------------------------------
// NE13·C6 — the same state renders once (MC-ND10 §1, M-ND11)

#[test]
fn ne13_c6a_a_second_export_of_the_same_state_renders_nothing() {
    let a = native_app();
    let s = session(&a, "K");
    shoot(&a, "K", "A", 0);
    shoot(&a, "K", "B", 1);
    export(&a, s);
    for _ in 0..3 {
        a.tick(1000).unwrap();
    }
    let names = ["K_01_main.jpg", "K_02_main.jpg"];
    let first = names.map(|n| fs::read(exported(&a, "K", n)).unwrap());
    let started = a.fake_engine.started().len();
    let jobs = render_output_jobs(&a, "'queued','running','done','failed'");
    export(&a, s);
    assert_eq!(a.fake_engine.started().len(), started);
    assert_eq!(
        render_output_jobs(&a, "'queued','running','done','failed'"),
        jobs
    );
    assert_eq!(
        names.map(|n| fs::read(exported(&a, "K", n)).unwrap()),
        first
    );
}

// ---------------------------------------------------------------------------------------------
// NE13·C7 — a native session end to end without the editing provider (MC-ND14, M-ND7)

#[test]
fn ne13_c7a_shoot_export_and_publish_with_capture_one_failing_every_call() {
    let a = native_app();
    let s = session(&a, "K");
    a.sessions().activate(s).unwrap();
    a.fake.state.lock().unwrap().ops.clear();
    a.fake.state.lock().unwrap().fail_all = true;
    let mut photos = Vec::new();
    for name in ["A", "B", "C"] {
        let path = SyntheticScene::new(600, 400)
            .with_field(50, 50, 200, 100, RED)
            .write(&a.capture_root().join("K"), name)
            .unwrap();
        a.app.arrival.import(&path).unwrap();
        a.tick(1000).unwrap();
        let photo = photo_of(&a, &canon(&path).unwrap());
        // The native preview is there.
        let preview = row(&a, photo.id).preview_path.expect("a native preview");
        assert!(Path::new(&preview).is_file());
        a.review().classify(photo.id, C::Main).unwrap();
        photos.push(photo);
    }
    export(&a, s);
    for n in 1..=3 {
        assert!(exported(&a, "K", &format!("K_0{n}_main.jpg")).is_file());
    }
    let preview = a.app.publish.as_ref().unwrap().preview(&[s]).unwrap();
    assert_eq!(preview.items[0].main.len(), 3);
    publish(&a, s);
    assert_eq!(product_media(&a), 3);
    assert_eq!(a.fake.state.lock().unwrap().ops, Vec::<String>::new());
}

// ---------------------------------------------------------------------------------------------
// NE13·C8 — derived files under the storage budget (MC-ND12 §5, 10F rule 3)

fn disk_free(a: &TestApp, bytes: u64) {
    a.app.disk_space().set(Arc::new(move |_: &Path| {
        Ok(psm_infra::disk::FreeSpace {
            available_bytes: bytes,
            disk: "the test disk".into(),
        })
    }));
}

fn clear_all(a: &TestApp) -> Vec<Cleared> {
    let mut all = Vec::new();
    for _ in 0..10 {
        a.clock.advance(3_000);
        let outcome = a.app.storage.tick().unwrap();
        assert_eq!(outcome.paused, None);
        all.extend(outcome.cleared);
    }
    all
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

#[test]
fn ne13_c8a_derived_files_go_before_masters_a_pinned_mask_stays() {
    let a = native_app();
    session(&a, "K");
    let unpinned = shoot(&a, "K", "A", 0);
    let pinned = shoot(&a, "K", "B", 1);
    pin(&a, pinned.id);
    let derived = |photo: &Photo| {
        let key = psm_core::mechanisms::arrival::path_key(&photo.raw_path);
        files_under(&a.app.paths.root.join("derived").join(&key[..2]).join(&key))
    };
    let unpinned_files = derived(&unpinned);
    let pinned_files = derived(&pinned);
    assert!(!unpinned_files.is_empty() && !pinned_files.is_empty());
    let pinned_key = row(&a, pinned.id).analysis_key.unwrap();
    assert!(
        pinned_files
            .iter()
            .any(|p| p.to_string_lossy().contains(hash12(&pinned_key)))
    );
    // A Capture One photo's master in the master cache.
    let master = a.masters_dir("/elsewhere/C1.ARW").join("master-1.tif");
    fs::create_dir_all(master.parent().unwrap()).unwrap();
    fs::write(&master, vec![7u8; 1_000]).unwrap();
    // Far below the minimum: every candidate goes, in the budget's order.
    disk_free(&a, 1_000);
    let cleared = clear_all(&a);
    let order: Vec<(String, PathBuf)> = cleared
        .iter()
        .map(|c| (c.rule.clone(), c.path.clone()))
        .collect();
    let mut expected: Vec<(String, PathBuf)> = unpinned_files
        .iter()
        .map(|p| ("budget_derived".to_string(), p.clone()))
        .collect();
    expected.push(("budget_master".to_string(), master.clone()));
    assert_eq!(order, expected);
    for file in &pinned_files {
        assert!(file.is_file(), "{}", file.display());
    }
    assert!(derived(&unpinned).is_empty());
}
