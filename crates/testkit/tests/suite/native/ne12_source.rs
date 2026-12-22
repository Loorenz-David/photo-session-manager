//! NE12 (book `10M` MC-ND14 §1–§5, MC-ND13 §1 and §7, MC-ND9 §4, MC-ND15; master plan §4.3):
//! the development source per session and per photo. A new session takes `development.source`;
//! a photo takes its session's (Unassigned: the setting's); a native photo is developed by the
//! engine and never touches Capture One; switching a session or a photo carries the framing by
//! MC-ND13 §7's source rows. One behaviour test per criterion row, on `TestApp` with the fake
//! engine and the fake Capture One; the source-switch table's unit half is in
//! `crates/core/src/mechanisms/composition.rs`.
use psm_core::{
    domain::{
        composition::{
            CompositionKind, CompositionState, CompositionValues, EditorGeometry, Fingerprint,
            Flip, Frame, FrameSource, Orientation, Origin, Rect, ReviewReason, Shape,
        },
        develop::{DevelopSource, PhotoDevelop, PinState},
        photo::{Classification as C, NewPhoto, Photo, PhotoSource},
        template::{FramePosition, Presets},
    },
    events::{AppEvent, ExportState},
    mechanisms::{canon::canon, composition::default_rect, hash::sha256_file},
    ports::{clock::Clock, develop::DevelopStore},
    services::{
        develop::DevelopService, template_placement::arrival_framing, templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{
    ConfirmAsShown, TestApp, fake_develop::SyntheticScene, fixtures::synthetic_jpeg::SyntheticJpeg,
};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

// ---------------------------------------------------------------------------------------------
// helpers

fn app() -> TestApp {
    TestApp::with_fake_document().unwrap()
}

fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

fn set_source(a: &mut TestApp, source: &str) {
    a.settings_set(&json!({"development": {"source": source}}))
        .unwrap();
}

/// A local item and its session (folder `<sku>` under the capture root).
fn session(a: &TestApp, sku: &str) -> i64 {
    session_of_kind(a, sku, "object")
}

fn session_of_kind(a: &TestApp, sku: &str, kind: &str) -> i64 {
    a.items()
        .create_local(sku, sku, kind, None)
        .unwrap()
        .1
        .session
        .id
}

fn session_source(a: &TestApp, session_id: i64) -> DevelopSource {
    a.app.store.session_source(session_id).unwrap()
}

fn row(a: &TestApp, photo_id: i64) -> PhotoDevelop {
    a.app.develop_service.get(photo_id).unwrap()
}

/// A synthetic RAW of `w × h` in the session's capture folder, known to the fake Capture One as
/// variant `<name>`, reported by the watcher; one `tick` serves what follows.
fn shoot_sized(a: &TestApp, sku: &str, name: &str, w: u32, h: u32) -> Photo {
    let path = SyntheticScene::new(w, h)
        .with_field(w / 10, h / 10, w / 3, h / 4, [200, 40, 40])
        .write(&a.capture_root().join(sku), name)
        .unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    photo_of(a, &raw)
}

fn shoot(a: &TestApp, sku: &str, name: &str) -> Photo {
    shoot_sized(a, sku, name, 1000, 800)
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

/// `(target, status, payload)` of every `develop_native` row, in order.
fn develop_jobs(a: &TestApp) -> Vec<(String, String, Value)> {
    let conn = db(a);
    let mut stmt = conn
        .prepare("SELECT target,status,payload FROM jobs WHERE kind='develop_native' ORDER BY id")
        .unwrap();
    stmt.query_map([], |r| {
        Ok((
            r.get(0)?,
            r.get(1)?,
            serde_json::from_str(&r.get::<_, String>(2)?).unwrap(),
        ))
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

fn develop_jobs_for(a: &TestApp, photo_id: i64) -> Vec<(String, String, Value)> {
    develop_jobs(a)
        .into_iter()
        .filter(|(target, _, _)| *target == photo_id.to_string())
        .collect()
}

fn last_issued(a: &TestApp) -> String {
    a.fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .unwrap()
        .0
        .clone()
}

fn clear_ops(a: &TestApp) {
    a.fake.state.lock().unwrap().ops.clear();
}

fn ops(a: &TestApp) -> Vec<String> {
    a.fake.state.lock().unwrap().ops.clone()
}

fn raw_state(a: &TestApp, raw: &str) -> (i64, i64) {
    db(a)
        .query_row(
            "SELECT adjusted_gen,retouch_gen FROM raw_state WHERE raw_path=?1",
            [raw],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

fn job_count(a: &TestApp) -> i64 {
    db(a)
        .query_row("SELECT COUNT(*) FROM jobs", [], |r| r.get(0))
        .unwrap()
}

fn seq(a: &TestApp, session_id: i64) -> i64 {
    a.store().session(session_id).unwrap().session.change_seq
}

/// Capture One's frame for the photo's RAW, as a preview of `frame` with `geometry` reports it.
fn capture_one_frame(a: &TestApp, photo: &Photo, frame: (i64, i64), geometry: EditorGeometry) {
    a.store()
        .adopt_frame(
            &photo.raw_path,
            Fingerprint {
                frame: Frame {
                    w: frame.0,
                    h: frame.1,
                },
                source: FrameSource::Preview,
                geometry,
                native: None,
            },
        )
        .unwrap();
}

fn rotated(rotation: f64) -> EditorGeometry {
    EditorGeometry {
        rotation,
        ..EditorGeometry::default()
    }
}

/// The photographer frames the photo: `original`, the centre 80 % (origin `user`).
fn frame_by_hand(a: &TestApp, photo_id: i64) {
    a.app
        .compositions
        .set(
            photo_id,
            CompositionValues {
                kind: CompositionKind::Normal,
                shape: Shape::Original,
                orientation: Orientation::Named,
                quarter_turns: 0,
                flip: Flip::None,
                straighten: 0.0,
                rect: Rect {
                    x: 0.1,
                    y: 0.1,
                    w: 0.8,
                    h: 0.8,
                },
            },
        )
        .unwrap();
}

fn frame_source(a: &TestApp, photo_id: i64) -> Option<FrameSource> {
    a.composition(photo_id)
        .unwrap()
        .fingerprint
        .map(|f| f.source)
}

/// The photo's read model, its composition and its develop row's paths, for "untouched" checks.
fn snapshot(a: &TestApp, photo_id: i64) -> (Photo, String, Option<String>, Option<String>) {
    let composition = format!("{:?}", a.composition(photo_id).unwrap());
    let r = row(a, photo_id);
    (
        a.store().photo(photo_id).unwrap(),
        composition,
        r.preview_path,
        r.thumbnail_path,
    )
}

// ---------------------------------------------------------------------------------------------
// NE12·C1 — stamping (MC-ND14 §1)

#[test]
fn ne12_c1a_a_new_session_takes_the_setting_through_both_paths() {
    let mut a = TestApp::with_fake_shop().unwrap();
    let by_item = |a: &TestApp, sku: &str| session(a, sku);
    let by_session_service = |a: &TestApp, sku: &str| {
        let product = a.fake_shop().add_product(sku, "Oak", None);
        let item = a
            .items()
            .with_commerce(Some(a.fake_shop()))
            .adopt(&product)
            .unwrap();
        a.sessions().create(item.id).unwrap().session.id
    };
    set_source(&mut a, "native");
    let native = [by_item(&a, "K1"), by_session_service(&a, "S1")];
    set_source(&mut a, "capture_one");
    let capture_one = [by_item(&a, "K2"), by_session_service(&a, "S2")];
    // The key missing from settings.json (after `native` was saved): native. N18 (owner
    // 2026-12-21, NE20 plan A1 (b)) superseded this case's earlier outcome (missing → Capture One).
    set_source(&mut a, "native");
    let file = a.app.paths.root.join("settings.json");
    let mut settings: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    settings["development"]
        .as_object_mut()
        .unwrap()
        .remove("source")
        .expect("the saved key");
    fs::write(&file, settings.to_string()).unwrap();
    a.kill_and_restart().unwrap();
    let missing = [by_item(&a, "K0"), by_session_service(&a, "S0")];
    assert_eq!(
        native.map(|s| session_source(&a, s)),
        [DevelopSource::Native; 2]
    );
    assert_eq!(
        capture_one.map(|s| session_source(&a, s)),
        [DevelopSource::CaptureOne; 2]
    );
    assert_eq!(
        missing.map(|s| session_source(&a, s)),
        [DevelopSource::Native; 2]
    );
}

#[test]
fn ne12_c1b_an_arrival_takes_its_sessions_source_not_the_setting() {
    let mut a = app();
    set_source(&mut a, "native");
    session(&a, "K1");
    set_source(&mut a, "capture_one");
    let photo = shoot(&a, "K1", "A");
    assert_eq!(row(&a, photo.id).source, DevelopSource::Native);
}

#[test]
fn ne12_c1c_unassigned_arrivals_take_the_setting_at_arrival() {
    let mut a = app();
    let arrive = |a: &TestApp, name: &str| {
        let dir = a.dir.path().join("incoming");
        let path = SyntheticScene::new(800, 600).write(&dir, name).unwrap();
        a.app.arrival.import(&path).unwrap();
        a.tick(1000).unwrap();
        photo_of(a, &canon(&path).unwrap())
    };
    set_source(&mut a, "native");
    let first = arrive(&a, "U1");
    set_source(&mut a, "capture_one");
    let second = arrive(&a, "U2");
    assert_eq!((first.session_id, second.session_id), (1, 1));
    assert_eq!(
        [row(&a, first.id).source, row(&a, second.id).source],
        [DevelopSource::Native, DevelopSource::CaptureOne]
    );
}

#[test]
fn ne12_c1d_a_moved_or_copied_photo_keeps_its_source() {
    let mut a = app();
    let capture_one = session(&a, "C1");
    set_source(&mut a, "native");
    let native = session(&a, "N1");
    let moving = shoot(&a, "N1", "M");
    let copied = shoot(&a, "N1", "K");
    let theirs = shoot(&a, "C1", "T");
    assert_eq!(row(&a, theirs.id).source, DevelopSource::CaptureOne);
    // A native photo moved into, and copied into, a Capture One session.
    a.review().move_photos(&[moving.id], capture_one).unwrap();
    a.review().copy_photos(&[copied.id], capture_one).unwrap();
    // A Capture One photo copied into a native session.
    a.review().copy_photos(&[theirs.id], native).unwrap();
    a.tick(1000).unwrap();
    let in_session = |s: i64, raw: &str| {
        a.store()
            .photos_in_session(s)
            .unwrap()
            .into_iter()
            .find(|p| p.raw_path == raw)
            .unwrap()
    };
    let copy = in_session(capture_one, &copied.raw_path);
    let reverse = in_session(native, &theirs.raw_path);
    assert_ne!(copy.id, copied.id);
    assert_eq!(
        [
            row(&a, moving.id).source,
            row(&a, copy.id).source,
            row(&a, reverse.id).source
        ],
        [
            DevelopSource::Native,
            DevelopSource::Native,
            DevelopSource::CaptureOne
        ]
    );
    // The native copy has its own native preview, queued at `arrival_develop`.
    let copy_row = row(&a, copy.id);
    let preview = copy_row
        .preview_path
        .clone()
        .expect("the copy's own preview");
    assert!(Path::new(&preview).is_file());
    assert_ne!(Some(preview.clone()), row(&a, copied.id).preview_path);
    assert_eq!(
        a.store().photo(copy.id).unwrap().adjusted_preview_path,
        Some(preview)
    );
    let jobs = develop_jobs_for(&a, copy.id);
    assert!(!jobs.is_empty());
    assert_eq!(jobs[0].2["lane_purpose"], "arrival_develop");
}

// ---------------------------------------------------------------------------------------------
// NE12·C2 — a native photo never calls the provider (MC-ND14 §3)

/// Provider work about `raw` (its path, file name or variant), or development work at all.
fn capture_one_work(ops: &[String], raw: &str, variant: &str) -> Vec<String> {
    let name = Path::new(raw).file_name().unwrap().to_string_lossy();
    ops.iter()
        .filter(|op| {
            op.contains(raw)
                || op.contains(name.as_ref())
                || op.split(':').any(|part| part == variant)
                || [
                    "process:",
                    "process_started:",
                    "apply_style:",
                    "set_color_tag:",
                    "sync_folder:",
                    "set_current_collection:",
                ]
                .iter()
                .any(|prefix| op.starts_with(prefix))
        })
        .cloned()
        .collect()
}

/// An import arrival of RAW `name` in folder `sku` (known to the fake Capture One as variant
/// `name`), served by one `tick`; its RAW path.
fn import_arrival(a: &TestApp, sku: &str, name: &str) -> String {
    let path = SyntheticScene::new(1000, 800)
        .write(&a.capture_root().join(sku), name)
        .unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &[name], true);
    a.app.arrival.import(&path).unwrap();
    a.tick(1000).unwrap();
    raw
}

/// The provider work (L5's scope) of an import arrival of `name` classified Main, with the fake
/// Capture One running and answering: recorded from after the session is selected (session
/// selection's capture-folder routing is tethering, NE20).
fn provider_work_of_an_arrival(a: &TestApp, session_id: i64, sku: &str, name: &str) -> Vec<String> {
    a.sessions().activate(session_id).unwrap();
    clear_ops(a);
    let raw = import_arrival(a, sku, name);
    let photo = photo_of(a, &raw);
    a.review().classify(photo.id, C::Main).unwrap();
    for _ in 0..5 {
        a.tick(15_000).unwrap();
    }
    capture_one_work(&ops(a), &raw, name)
}

#[test]
fn ne12_c2a_a_native_arrival_is_developed_without_capture_one() {
    let mut a = app();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    let s = session(&a, "N1");
    // The provider runs and answers: a native arrival, sorted Main, still calls it for nothing
    // (no follow, no preview, no colour tag). Capture One-sourced, the same input records
    // `sync_folder:…`, `find_image:…` and `process:B:PSM Preview` here.
    assert_eq!(
        provider_work_of_an_arrival(&a, s, "N1", "B"),
        Vec::<String>::new()
    );
    // Capture One absent (`fail_all`): the native arrival completes with its native preview.
    a.fake.state.lock().unwrap().fail_all = true;
    let raw = import_arrival(&a, "N1", "A");
    let photo = photo_of(&a, &raw);
    let r = row(&a, photo.id);
    assert_eq!(r.source, DevelopSource::Native);
    let preview = r.preview_path.clone().expect("a native preview");
    assert!(Path::new(&preview).is_file());
    let shown = a.store().photo(photo.id).unwrap();
    assert_eq!(shown.adjusted_preview_path, Some(preview));
    assert_eq!(shown.thumbnail_path, r.thumbnail_path);
    let jobs = develop_jobs_for(&a, photo.id);
    assert!(!jobs.is_empty());
    assert!(
        jobs.iter()
            .all(|(_, _, payload)| payload["lane_purpose"] == "arrival_develop")
    );
    assert_eq!(
        a.app
            .develop_service
            .view(photo.id)
            .unwrap()
            .capture_one_preview,
        None
    );
}

#[test]
fn ne12_c2b_capture_ones_hook_for_a_native_raw_is_ignored() {
    let mut a = app();
    set_source(&mut a, "native");
    let s = session(&a, "N1");
    let photo = shoot(&a, "N1", "A");
    assert_eq!(row(&a, photo.id).source, DevelopSource::Native);
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    let before = (raw_state(&a, &photo.raw_path), job_count(&a), seq(&a, s));
    a.clock.advance(31_000);
    a.deliver_hook(
        &json!({"hook": "variant_adjusted", "variant_id": "A", "raw": photo.raw_path}).to_string(),
    )
    .unwrap();
    assert_eq!(
        (raw_state(&a, &photo.raw_path), job_count(&a), seq(&a, s)),
        before
    );
}

#[test]
fn ne12_c2c_a_capture_one_copys_preview_leaves_the_native_photo_alone() {
    let mut a = app();
    let theirs = session(&a, "C1");
    set_source(&mut a, "native");
    let ours = session(&a, "N1");
    // The Capture One photo arrives; its preview is not rendered yet.
    let original = shoot(&a, "C1", "A");
    assert_eq!(row(&a, original.id).source, DevelopSource::CaptureOne);
    // A copy of it in the native session, developed natively.
    a.review().copy_photos(&[original.id], ours).unwrap();
    let copy = a
        .store()
        .photos_in_session(ours)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == original.raw_path)
        .unwrap();
    a.app.develop_service.develop_natively(&[copy.id]).unwrap();
    a.tick(1000).unwrap();
    assert_eq!(row(&a, copy.id).source, DevelopSource::Native);
    let before = snapshot(&a, copy.id);
    assert!(before.0.adjusted_preview_path.is_some());
    // Capture One's preview of the RAW completes for the Capture One photo.
    a.complete_all_renders().unwrap();
    a.tick(0).unwrap();
    let rendered = a.store().photo(original.id).unwrap();
    assert!(rendered.adjusted_preview_path.is_some());
    assert_ne!(
        rendered.adjusted_preview_path,
        before.0.adjusted_preview_path
    );
    assert_eq!(theirs, rendered.session_id);
    assert_eq!(snapshot(&a, copy.id), before);
}

// ---------------------------------------------------------------------------------------------
// NE12·C3 — the native frame (MC-ND13 §1, 10G §4)

#[test]
fn ne12_c3a_a_native_arrival_on_a_template_shot_is_framed_on_the_native_frame() {
    let mut a = app();
    let presets = Presets {
        split: false,
        shape: None,
        zoom: 20,
        frame_position: FramePosition::CENTRE,
        look: None,
        cleanup: None,
    };
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create("Chair").unwrap();
    let t = templates.container_add(t.id, None).unwrap();
    templates
        .container_presets_set(t.containers[0].id, presets.clone())
        .unwrap();
    set_source(&mut a, "native");
    session_of_kind(&a, "N1", "Chair");
    let photo = shoot_sized(&a, "N1", "A", 3000, 2000);
    let c = a.composition(photo.id).unwrap();
    let fingerprint = c.fingerprint.clone().expect("framed");
    assert_eq!(fingerprint.frame, Frame { w: 3000, h: 2000 });
    assert_eq!(fingerprint.source, FrameSource::Native);
    assert_eq!(c.state, CompositionState::Ok);
    let expected = arrival_framing(
        Some(&presets),
        a.app.compositions.default_shape,
        Frame { w: 3000, h: 2000 },
    )
    .0
    .rect;
    assert_eq!(c.rect, Some(expected));
}

// ---------------------------------------------------------------------------------------------
// NE12·C4 — switching a session (MC-ND14 §2, MC-ND13 §7)

#[test]
fn ne12_c4a_switching_to_native_carries_or_flags_each_framing_by_the_table() {
    let a = app();
    let s = session(&a, "K1");
    let native_frame = Frame { w: 1500, h: 1000 };
    // (1a) default origin, defaults, equal frame; (1b) default origin, rotation 1.5°.
    let carried_default = shoot_sized(&a, "K1", "D1", 1500, 1000);
    capture_one_frame(
        &a,
        &carried_default,
        (1500, 1000),
        EditorGeometry::default(),
    );
    let remade_default = shoot_sized(&a, "K1", "D2", 1500, 1000);
    capture_one_frame(&a, &remade_default, (1000, 1000), rotated(1.5));
    // (2) user origin, defaults, equal frame; (3) user, rotation 1.5°; (4) user, other aspect.
    let carried_user = shoot_sized(&a, "K1", "U2", 1500, 1000);
    capture_one_frame(&a, &carried_user, (1500, 1000), EditorGeometry::default());
    let rotated_user = shoot_sized(&a, "K1", "U3", 1500, 1000);
    capture_one_frame(&a, &rotated_user, (1500, 1000), rotated(1.5));
    let other_size = shoot_sized(&a, "K1", "U4", 1500, 1000);
    capture_one_frame(&a, &other_size, (1000, 1000), EditorGeometry::default());
    for photo in [&carried_user, &rotated_user, &other_size] {
        frame_by_hand(&a, photo.id);
    }
    let all = [
        &carried_default,
        &remade_default,
        &carried_user,
        &rotated_user,
        &other_size,
    ];
    let before: Vec<_> = all.iter().map(|p| a.composition(p.id).unwrap()).collect();
    assert_eq!(
        before.iter().map(|c| c.origin).collect::<Vec<_>>(),
        [
            Origin::Default,
            Origin::Default,
            Origin::User,
            Origin::User,
            Origin::User
        ]
    );
    a.app
        .develop_service
        .set_session_source(s, DevelopSource::Native)
        .unwrap();
    a.tick(1000).unwrap();
    let after: Vec<_> = all.iter().map(|p| a.composition(p.id).unwrap()).collect();
    for (photo, c) in all.iter().zip(&after) {
        assert_eq!(row(&a, photo.id).source, DevelopSource::Native);
        let fingerprint = c.fingerprint.as_ref().unwrap();
        assert_eq!(
            (fingerprint.source, fingerprint.frame),
            (FrameSource::Native, native_frame)
        );
    }
    // (1a) carried: rect unchanged, ok.
    assert_eq!(
        (after[0].rect, after[0].state),
        (before[0].rect, CompositionState::Ok)
    );
    // (1b) default re-made on the native frame, ok.
    let remade = default_rect(
        after[1].kind,
        after[1].shape,
        after[1].orientation,
        native_frame,
    );
    assert_eq!(
        (after[1].rect, after[1].state),
        (Some(remade), CompositionState::Ok)
    );
    // (2) carried over, state unchanged.
    assert_eq!(
        (after[2].rect, after[2].state, after[2].review_reason),
        (before[2].rect, before[2].state, None)
    );
    // (3) and (4) need review (geometry), the rect kept.
    for c in [&after[3], &after[4]] {
        assert_eq!(c.state, CompositionState::NeedsReview);
        assert_eq!(c.review_reason, Some(ReviewReason::Geometry));
    }
    assert_eq!(
        (after[3].rect, after[4].rect),
        (before[3].rect, before[4].rect)
    );
    assert_eq!(session_source(&a, s), DevelopSource::Native);
}

/// A RAW of the session (hash known), with Capture One's rendered first preview (as NE6's).
fn rendered_photo(a: &TestApp, session_id: i64, name: &str, class: C) -> Photo {
    let dir = a.capture_root().join(format!("s{session_id}"));
    fs::create_dir_all(&dir).unwrap();
    let raw = SyntheticScene::new(600, 400)
        .with_field(50, 50, 200, 100, [200, 40, 40])
        .write(&dir, name)
        .unwrap();
    let now = a.clock.now_ms();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(now),
            source: PhotoSource::Capture,
            created_at: now,
        })
        .unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.app.previews.request_initial(&photo.raw_path).unwrap();
    a.complete_render_with(
        &last_issued(a),
        &SyntheticJpeg::rgb(600, 400, [200, 100, 50]),
    )
    .unwrap();
    a.review().classify(photo.id, class).unwrap();
    a.store().photo(photo.id).unwrap()
}

fn pin(a: &TestApp, photo_id: i64) {
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, photo_id))
        .unwrap();
}

#[test]
fn ne12_c4b_switching_leaves_pinned_photos_on_capture_one() {
    let a = app();
    let s = session(&a, "K1");
    let pinned = rendered_photo(&a, s, "P", C::Main);
    let first = rendered_photo(&a, s, "F", C::Main);
    let second = rendered_photo(&a, s, "G", C::Main);
    a.app.develop_service.resolve(pinned.id).unwrap();
    pin(&a, pinned.id);
    assert_eq!(row(&a, pinned.id).pin_state, PinState::Pinned);
    a.tick(1000).unwrap();
    let pinned_before = (
        snapshot(&a, pinned.id),
        a.store().photo(pinned.id).unwrap().raw_hash,
        fs::read_dir(a.outputs_dir(&pinned.raw_path))
            .map(|d| d.count())
            .unwrap_or(0),
    );
    let jobs_before = [first.id, second.id].map(|id| develop_jobs_for(&a, id).len());
    let switched = a
        .app
        .develop_service
        .set_session_source(s, DevelopSource::Native)
        .unwrap();
    assert_eq!(switched, vec![first.id, second.id]);
    for (id, before) in [first.id, second.id].into_iter().zip(jobs_before) {
        assert_eq!(row(&a, id).source, DevelopSource::Native);
        let jobs = develop_jobs_for(&a, id);
        assert_eq!(jobs.len(), before + 1);
        assert_eq!(jobs.last().unwrap().2["lane_purpose"], "background");
    }
    assert_eq!(row(&a, pinned.id).source, DevelopSource::CaptureOne);
    a.tick(1000).unwrap();
    let pinned_after = (
        snapshot(&a, pinned.id),
        a.store().photo(pinned.id).unwrap().raw_hash,
        fs::read_dir(a.outputs_dir(&pinned.raw_path))
            .map(|d| d.count())
            .unwrap_or(0),
    );
    assert_eq!(pinned_after, pinned_before);
}

#[test]
fn ne12_c4c_switching_back_follows_capture_one_and_carries_an_equal_frame() {
    let mut a = app();
    set_source(&mut a, "native");
    let s = session(&a, "N1");
    let photo = shoot_sized(&a, "N1", "A", 1500, 1000);
    assert_eq!(frame_source(&a, photo.id), Some(FrameSource::Native));
    frame_by_hand(&a, photo.id);
    let native_preview = row(&a, photo.id).preview_path.unwrap();
    assert_eq!(
        a.store().photo(photo.id).unwrap().adjusted_preview_path,
        Some(native_preview.clone())
    );
    let before = a.composition(photo.id).unwrap();
    a.app
        .develop_service
        .set_session_source(s, DevelopSource::CaptureOne)
        .unwrap();
    assert_eq!(row(&a, photo.id).source, DevelopSource::CaptureOne);
    a.tick(1000).unwrap();
    // Capture One renders the photo's preview at the native frame's size, geometry at defaults.
    a.complete_render_with(
        &last_issued(&a),
        &SyntheticJpeg::rgb(1500, 1000, [200, 100, 50]),
    )
    .unwrap();
    a.tick(0).unwrap();
    let shown = a.store().photo(photo.id).unwrap();
    let theirs = shown
        .adjusted_preview_path
        .clone()
        .expect("Capture One's preview");
    assert_ne!(theirs, native_preview);
    assert_eq!(
        a.app
            .develop_service
            .view(photo.id)
            .unwrap()
            .capture_one_preview,
        Some(theirs)
    );
    let after = a.composition(photo.id).unwrap();
    assert_eq!(frame_source(&a, photo.id), Some(FrameSource::Preview));
    assert_eq!(
        (after.rect, after.state, after.origin),
        (before.rect, before.state, Origin::User)
    );
}

// ---------------------------------------------------------------------------------------------
// NE12·C5 — Develop natively (MC-ND14 §2, MC-ND9 §4)

/// A photo published to the fake shop, its session clean, its link ready (P62's flow).
fn published_photo(a: &TestApp) -> (i64, Photo) {
    let s = session_of_kind(a, "SKU-1", "Sideboard");
    let photo = rendered_photo(a, s, "M0", C::Main);
    a.app.develop_service.resolve(photo.id).unwrap();
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(&[s], "Publish images")
        .unwrap();
    for _ in 0..12 {
        a.tick(1100).unwrap();
        a.complete_all_renders().unwrap();
    }
    (s, photo)
}

#[test]
fn ne12_c5a_develop_natively_on_a_pinned_photo_is_a_persons_change() {
    let a = crate::p62_retention_after_publish::shop_app();
    let (s, photo) = published_photo(&a);
    let before = row(&a, photo.id);
    assert_eq!(
        (before.pin_state, before.source),
        (PinState::Pinned, DevelopSource::CaptureOne)
    );
    assert!(!a.store().session(s).unwrap().dirty);
    db(&a)
        .execute(
            "UPDATE raw_state SET retouch_gen=2 WHERE raw_path=?1",
            [&photo.raw_path],
        )
        .unwrap();
    let seq_before = seq(&a, s);
    let views = a.app.develop_service.develop_natively(&[photo.id]).unwrap();
    assert_eq!(views.len(), 1);
    let after = row(&a, photo.id);
    assert_eq!(after.source, DevelopSource::Native);
    assert_eq!(after.retouch_gen, 3);
    assert_eq!(seq(&a, s), seq_before + 1);
    assert!(a.store().session(s).unwrap().dirty);
    assert_eq!(after.pin_state, PinState::Pinned);
    assert_eq!(
        (after.baseline_rev, after.look_rev, after.session_rev),
        (before.baseline_rev, before.look_rev, before.session_rev)
    );
    assert!(after.resolved_json.is_some());
    assert_eq!(
        develop_jobs_for(&a, photo.id).last().unwrap().2["lane_purpose"],
        "background"
    );
}

// ---------------------------------------------------------------------------------------------
// NE12·C6 — Capture One absent for a Capture One photo (MC-ND14 §4)

fn export_events(a: &TestApp) -> Vec<(ExportState, Option<String>)> {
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

#[test]
fn ne12_c6a_an_export_without_capture_one_fails_with_capture_one_needed() {
    let a = app();
    let s = session(&a, "K1");
    let photo = rendered_photo(&a, s, "A", C::Main);
    a.fake.state.lock().unwrap().fail_all = true;
    let run = a.app.export.run(s).unwrap();
    for _ in 0..80 {
        a.tick(15_000).unwrap();
        if export_events(&a).last().map(|e| e.0) == Some(ExportState::Failed) {
            break;
        }
    }
    let last = export_events(&a).last().cloned();
    assert_eq!(
        last,
        Some((ExportState::Failed, Some("capture_one_needed".into())))
    );
    let recorded: Option<String> = db(&a)
        .query_row("SELECT error FROM jobs WHERE id=?1", [run.0], |r| r.get(0))
        .unwrap();
    assert_eq!(recorded.as_deref(), Some("capture_one_needed"));
    assert!(develop_jobs_for(&a, photo.id).is_empty());
    assert_eq!(row(&a, photo.id).source, DevelopSource::CaptureOne);
}

// ---------------------------------------------------------------------------------------------
// NE12·C7 — Health (MC-ND14 §5)

fn shows_capture_one(a: &TestApp) -> bool {
    a.app
        .health_check()
        .unwrap()
        .items
        .iter()
        .any(|item| item.code == "recipes")
}

#[test]
fn ne12_c7a_health_shows_capture_one_only_while_a_photo_needs_it() {
    let mut a = app();
    assert!(shows_capture_one(&a));
    session(&a, "C1");
    set_source(&mut a, "native");
    session(&a, "N1");
    let ours = shoot(&a, "N1", "A");
    assert_eq!(row(&a, ours.id).source, DevelopSource::Native);
    assert!(!shows_capture_one(&a));
    let theirs = shoot(&a, "C1", "B");
    assert_eq!(row(&a, theirs.id).source, DevelopSource::CaptureOne);
    assert!(shows_capture_one(&a));
}

// ---------------------------------------------------------------------------------------------
// NE12·C8 — the Capture One configuration as it was (10K ND12). NE20 (plan A1, N18): a fresh
// install now reads `native` (NE20·C-DEF); `TestApp`'s constructors write `capture_one`, so this
// row still runs the configuration it was written for.

#[test]
fn ne12_c8a_default_arrival_shows_capture_ones_preview_and_develops_in_the_background() {
    let a = app();
    session(&a, "K1");
    let photo = shoot(&a, "K1", "A");
    a.complete_all_renders().unwrap();
    a.tick(0).unwrap();
    let r = row(&a, photo.id);
    assert_eq!(r.source, DevelopSource::CaptureOne);
    let shown = a.store().photo(photo.id).unwrap();
    let theirs = shown.adjusted_preview_path.expect("Capture One's preview");
    assert_ne!(Some(theirs.clone()), r.preview_path);
    let name = PathBuf::from(&theirs)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(!name.starts_with("native-"), "{name}");
    let jobs = develop_jobs(&a);
    assert!(!jobs.is_empty());
    assert!(
        jobs.iter()
            .all(|(_, _, payload)| payload["lane_purpose"] == "background")
    );
}
