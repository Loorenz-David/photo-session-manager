//! NE6 (book `10M` MC-ND9 §1–§4, §6; R-N1…R-N4, R-N13; `10K` ND13, ND15): which photo follows
//! which change. The look stamped when a photo is placed, the pin-state table, what a new
//! revision reaches, the counters per photo and the undo step. One behaviour test per criterion
//! row, on `TestApp` with the fake engine; the pin table's unit half is in
//! `crates/core/src/mechanisms/develop.rs`.
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        develop::{
            Calibration, CameraBaseline, DevelopSource, Layer, LayerName, LookId, PhotoDevelop,
            PinState, RecipeLayers,
        },
        photo::{Classification as C, NewPhoto, Photo, PhotoSource},
        property_rule::TestKind,
        session::PublishStep,
        template::{FramePosition, Presets, Template},
    },
    mechanisms::{
        develop::{analysis_key, camera_key, canonical_bytes, resolve},
        hash::sha256_file,
    },
    ports::{clock::Clock, develop::DevelopEngine, develop::DevelopStore},
    services::{
        develop::DevelopService,
        looks::LooksService,
        template_placement::{HandAction, back_to_template, drop_on_container},
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{
    ConfirmAsShown, TestApp, fake_develop::SyntheticScene, fixtures::synthetic_jpeg::SyntheticJpeg,
};
use rusqlite::Connection;
use serde_json::json;
use std::{collections::BTreeMap, fs, path::PathBuf};

// ---------------------------------------------------------------------------------------------
// helpers

fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}

fn layer(control: &str, value: i64) -> RecipeLayers {
    let mut layers = RecipeLayers::default();
    layers.global.insert(control.into(), json!(value));
    layers
}

fn exposure(value: i64) -> Layer {
    let mut changes = Layer::new();
    changes.insert("exposure".into(), json!(value));
    changes
}

fn now(a: &TestApp) -> i64 {
    a.clock.now_ms()
}

/// A look named `name` whose first revision holds `contrast = value`.
fn look(a: &TestApp, name: &str, value: i64) -> LookId {
    LooksService::new(a.app.store.as_ref())
        .create(name, &layer("contrast", value), None, now(a))
        .unwrap()
        .id
}

/// The fake scene's camera (`SyntheticScene`'s trailer: FAKE / SCENE-1).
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

fn set_looks(a: &mut TestApp, main: Option<LookId>, condition: Option<LookId>) {
    a.settings_set(&json!({"development": {"main_look": main, "condition_look": condition}}))
        .unwrap();
}

fn row(a: &TestApp, id: i64) -> PhotoDevelop {
    a.app.develop_service.get(id).unwrap()
}

fn seq(a: &TestApp, session: i64) -> i64 {
    a.store().session(session).unwrap().session.change_seq
}

fn set_native(a: &TestApp, id: i64) {
    db(a)
        .execute(
            "UPDATE photo_develop SET source='native' WHERE photo_id=?1",
            [id],
        )
        .unwrap();
}

fn item_session(a: &TestApp, sku: &str, kind: &str) -> i64 {
    a.items()
        .create_local(sku, &format!("{sku} title"), kind, None)
        .unwrap()
        .1
        .session
        .id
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

/// A synthetic-scene RAW (with its hash) in the session's capture folder, known to the fake
/// Capture One with a rendered first preview, classified `class` (as P62's publish photos).
fn scene_photo(a: &TestApp, session: i64, name: &str, class: C) -> Photo {
    let dir = a.capture_root().join(format!("s{session}"));
    fs::create_dir_all(&dir).unwrap();
    let raw = SyntheticScene::new(600, 400)
        .with_field(50, 50, 200, 100, [200, 40, 40])
        .write(&dir, name)
        .unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: session,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(now(a)),
            source: PhotoSource::Capture,
            created_at: now(a),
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

/// A resolved photo of `session` (Main).
fn resolved(a: &TestApp, session: i64, name: &str) -> Photo {
    let photo = scene_photo(a, session, name, C::Main);
    a.app.develop_service.resolve(photo.id).unwrap();
    photo
}

/// MC-ND9 §2 confirmation on one photo (the cell `PublishService::confirm` runs per photo).
fn pin(a: &TestApp, id: i64) {
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, id))
        .unwrap();
}

/// Three photos on look `l` in one session: following, look_pinned (by hand), pinned (by hand).
fn three(a: &TestApp, session: i64) -> [i64; 3] {
    let following = resolved(a, session, "F").id;
    let look_pinned = resolved(a, session, "L").id;
    let pinned = resolved(a, session, "P").id;
    for id in [look_pinned, pinned] {
        a.app
            .develop_service
            .write_photo_layer(id, LayerName::Global, &exposure(10))
            .unwrap();
    }
    pin(a, pinned);
    assert_eq!(
        [following, look_pinned, pinned].map(|id| row(a, id).pin_state),
        [PinState::Following, PinState::LookPinned, PinState::Pinned]
    );
    [following, look_pinned, pinned]
}

fn undo_len(a: &TestApp, session: i64) -> usize {
    a.app
        .history
        .store()
        .lock()
        .unwrap()
        .get(&session)
        .map_or(0, |list| list.undo.len())
}

fn current_engine(a: &TestApp) -> String {
    serde_json::to_string(&a.fake_engine.identity().unwrap()).unwrap()
}

// Templates (C1).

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

/// "Chair" with `n` containers (shooting order = final order); the template.
fn chair(a: &TestApp, n: usize) -> Template {
    let t = templates(a).create("Chair").unwrap();
    for _ in 0..n {
        templates(a).container_add(t.id, None).unwrap();
    }
    templates(a).get("Chair").unwrap().unwrap()
}

/// A new Chair item, its session active.
fn chair_session(a: &TestApp, sku: &str) -> (i64, i64) {
    let (item, opened) = a.items().create_local(sku, sku, "Chair", None).unwrap();
    a.sessions().activate(opened.session.id).unwrap();
    (item.id, opened.session.id)
}

fn arrive(a: &TestApp, session: i64, n: u32) -> Photo {
    let path = a.arrival_photo(session, &format!("DSC{n:05}.ARW")).unwrap();
    a.store()
        .photos_in_session(session)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
}

fn look_of(a: &TestApp, id: i64) -> Option<LookId> {
    a.app.store.photo_develop(id).unwrap().unwrap().look_id
}

fn place(a: &TestApp, id: i64) -> (C, Option<i64>) {
    let p = a.store().photo(id).unwrap();
    let r = a.store().photo_place_row(id).unwrap();
    (p.classification, r.and_then(|r| r.slot))
}

fn hand(a: &TestApp) -> HandAction<'_> {
    HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    }
}

// ---------------------------------------------------------------------------------------------
// NE6·C1 — the look stamped when a photo is placed (MC-ND9 §1)

#[test]
fn ne6_c1a_shot_names_look_a() {
    let mut a = TestApp::with_camera().unwrap();
    let (look_a, look_b) = (look(&a, "A", 10), look(&a, "B", 20));
    set_looks(&mut a, Some(look_b), None);
    let t = chair(&a, 1);
    templates(&a)
        .container_look_set(t.containers[0].id, Some(look_a))
        .unwrap();
    let (_, s) = chair_session(&a, "C1A");
    let photo = arrive(&a, s, 1);
    assert_eq!(place(&a, photo.id), (C::Main, Some(1)));
    assert_eq!(look_of(&a, photo.id), Some(look_a));
}

#[test]
fn ne6_c1b_shot_names_no_look_main_look() {
    let mut a = TestApp::with_camera().unwrap();
    let look_b = look(&a, "B", 20);
    set_looks(&mut a, Some(look_b), None);
    chair(&a, 1);
    let (_, s) = chair_session(&a, "C1B");
    let photo = arrive(&a, s, 1);
    assert_eq!(place(&a, photo.id), (C::Main, Some(1)));
    assert_eq!(look_of(&a, photo.id), Some(look_b));
}

#[test]
fn ne6_c1c_rule_change_look_wins() {
    let mut a = TestApp::with_camera().unwrap();
    let (look_a, look_b, look_c) = (look(&a, "A", 10), look(&a, "B", 20), look(&a, "C", 30));
    set_looks(&mut a, Some(look_b), None);
    a.attributes(Some("shopify"))
        .import_definitions(
            "shopify",
            vec![Definition {
                integration: "shopify".into(),
                key: "custom.quantity".into(),
                label: "Quantity".into(),
                core_type: CoreType::Integer,
                choices: Vec::new(),
                validations: json!({}),
                group: AttributeGroup::Details,
                description: None,
                writable: true,
            }],
        )
        .unwrap();
    let t = chair(&a, 1);
    let front = t.containers[0].id;
    templates(&a)
        .container_look_set(front, Some(look_a))
        .unwrap();
    let rule = rules(&a).rule_add(t.id).unwrap().last().unwrap().id;
    rules(&a)
        .rule_conditions_set(
            rule,
            vec![ConditionInput {
                key: "custom.quantity".into(),
                test: TestKind::Between,
                values: vec!["7".into(), "12".into()],
                unit: None,
            }],
        )
        .unwrap();
    rules(&a)
        .rule_shot_look_set(rule, front, Some(Some(look_c)))
        .unwrap();
    let (item, s) = chair_session(&a, "C1C");
    a.attributes(Some("shopify"))
        .set_value(item, "custom.quantity", json!(8), Provenance::Human)
        .unwrap();
    let photo = arrive(&a, s, 1);
    assert_eq!(place(&a, photo.id), (C::Main, Some(1)));
    assert_eq!(look_of(&a, photo.id), Some(look_c));
}

#[test]
fn ne6_c1d_condition_by_rule_4_gets_condition_look() {
    let mut a = TestApp::with_camera().unwrap();
    let (look_b, look_d) = (look(&a, "B", 20), look(&a, "D", 40));
    set_looks(&mut a, Some(look_b), Some(look_d));
    chair(&a, 1);
    let (_, s) = chair_session(&a, "C1D");
    arrive(&a, s, 1);
    let extra = arrive(&a, s, 2);
    assert_eq!(place(&a, extra.id), (C::Condition, None));
    assert_eq!(look_of(&a, extra.id), Some(look_d));
}

#[test]
fn ne6_c1e_shot_look_change_reaches_later_arrivals_only() {
    let a = TestApp::with_camera().unwrap();
    let (look_a, look_c) = (look(&a, "A", 10), look(&a, "C", 30));
    let t = chair(&a, 1);
    let front = t.containers[0].id;
    templates(&a)
        .container_look_set(front, Some(look_a))
        .unwrap();
    let (_, s) = chair_session(&a, "C1E");
    let first = arrive(&a, s, 1);
    templates(&a)
        .container_look_set(front, Some(look_c))
        .unwrap();
    // A bad shot: denying it leaves the container empty; the next shot is Condition and the one
    // after it fills the container (10J MC-LV3, as T4·C2(b)).
    a.review().delete(first.id).unwrap();
    let between = arrive(&a, s, 2);
    assert_eq!(place(&a, between.id).0, C::Condition);
    let second = arrive(&a, s, 3);
    assert_eq!(place(&a, second.id), (C::Main, Some(1)));
    assert_eq!(
        (look_of(&a, first.id), look_of(&a, second.id)),
        (Some(look_a), Some(look_c))
    );
}

#[test]
fn ne6_c1f_reclassify_keeps_look_back_to_template_restamps_in_its_step() {
    let a = TestApp::with_camera().unwrap();
    let (look_a, look_c) = (look(&a, "A", 10), look(&a, "C", 30));
    let t = chair(&a, 2);
    let front = t.containers[0].id;
    templates(&a)
        .container_look_set(front, Some(look_a))
        .unwrap();
    let (_, s) = chair_session(&a, "C1F");
    let photo = arrive(&a, s, 1);
    let other = arrive(&a, s, 2);
    assert_eq!(look_of(&a, photo.id), Some(look_a));
    a.review().classify(photo.id, C::Condition).unwrap();
    assert_eq!(look_of(&a, photo.id), Some(look_a));
    a.review().classify(photo.id, C::Main).unwrap();
    assert_eq!(look_of(&a, photo.id), Some(look_a));
    // Placed by hand away from its container (dropped on container 2, a swap): it differs.
    drop_on_container(&hand(&a), photo.id, 2).unwrap();
    let before = (place(&a, photo.id), place(&a, other.id));
    assert_ne!(before.0, (C::Main, Some(1)));
    templates(&a)
        .container_look_set(front, Some(look_c))
        .unwrap();
    back_to_template(&hand(&a), s).unwrap();
    assert_eq!(place(&a, photo.id), (C::Main, Some(1)));
    assert_eq!(look_of(&a, photo.id), Some(look_c));
    assert_eq!(look_of(&a, other.id), None);
    assert_eq!(
        a.history().state(s).undo.as_deref(),
        Some("Back to template")
    );
    a.history().undo(s).unwrap();
    assert_eq!(
        (
            (place(&a, photo.id), place(&a, other.id)),
            look_of(&a, photo.id)
        ),
        (before, Some(look_a))
    );
}

#[test]
fn ne6_c1g_untemplated_arrival_gets_main_look() {
    let mut a = TestApp::with_fake_document().unwrap();
    let look_b = look(&a, "B", 20);
    set_looks(&mut a, Some(look_b), None);
    let s = item_session(&a, "K1", "object");
    let path = SyntheticScene::new(600, 400)
        .write(&a.capture_root().join("K1"), "A")
        .unwrap();
    let raw = psm_core::mechanisms::canon::canon(&path).unwrap();
    a.fake.add_image(&raw, &["A"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    let photo = a.store().photos_in_session(s).unwrap().pop().unwrap();
    assert_eq!(look_of(&a, photo.id), Some(look_b));
}

// ---------------------------------------------------------------------------------------------
// NE6·C2 — MC-ND9 §2's table, one test per cell (projection L13, L14)

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rev {
    /// The newest revision of the layer.
    Current,
    /// The value the row had before the event.
    Unchanged,
}

#[derive(Clone, Copy, Debug)]
enum Event {
    Writes,
    BackToLook,
    Confirmation,
    Redevelop,
}

struct Cell {
    state: PinState,
    by_hand: bool,
    /// The exposure the photo layer holds after the event (`None`: the layer is empty).
    overrides: Option<i64>,
    /// baseline, look, session, engine
    revs: [Rev; 4],
    /// `adjusted_gen`, `retouch_gen` and the session's `change_seq` each moved by one.
    counted: bool,
}

/// The fixture (projection L13): a native photo on look L in `from`, then newer revisions of
/// every layer (saved through `DevelopService`, so what the state follows follows them), then
/// a new macOS build; then `event`.
fn cell(from: PinState, event: Event, want: Cell) {
    let mut a = TestApp::with_fake_document().unwrap();
    let l = look(&a, "L", 10);
    set_looks(&mut a, Some(l), None);
    LooksService::new(a.app.store.as_ref())
        .put_baseline(&baseline(1.0), now(&a))
        .unwrap();
    let s = item_session(&a, "K1", "object");
    LooksService::new(a.app.store.as_ref())
        .set_session_layer(s, &layer("saturation", 5), now(&a))
        .unwrap();
    let photo = resolved(&a, s, "A");
    set_native(&a, photo.id);
    let develop = &a.app.develop_service;
    if from != PinState::Following {
        develop
            .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
            .unwrap();
    }
    if from == PinState::Pinned {
        pin(&a, photo.id);
    }
    develop.save_look(l, &layer("contrast", 11), None).unwrap();
    develop.put_baseline(&baseline(1.1)).unwrap();
    develop
        .set_session_layer(s, &layer("saturation", 6))
        .unwrap();
    a.fake_engine.set_os_build("26B1");
    let before = row(&a, photo.id);
    assert_eq!(before.pin_state, from);
    let seq_before = seq(&a, s);
    match event {
        Event::Writes => {
            develop
                .write_photo_layer(photo.id, LayerName::Global, &exposure(20))
                .unwrap();
        }
        Event::BackToLook => {
            develop.back_to_look(photo.id).unwrap();
        }
        Event::Confirmation => pin(&a, photo.id),
        Event::Redevelop => {
            develop.redevelop_one(photo.id).unwrap();
        }
    }
    let after = row(&a, photo.id);
    assert_eq!(after.pin_state, want.state, "state");
    assert_eq!(after.by_hand, want.by_hand, "by_hand");
    assert_eq!(
        after.overrides,
        want.overrides
            .map_or_else(RecipeLayers::default, |v| layer("exposure", v)),
        "overrides"
    );
    let [baseline_rev, look_rev, session_rev, engine] = want.revs;
    let pick = |rev: Rev, current: Option<i64>, before: Option<i64>| match rev {
        Rev::Current => current,
        Rev::Unchanged => before,
    };
    assert_eq!(
        after.baseline_rev,
        pick(baseline_rev, Some(2), before.baseline_rev),
        "baseline_rev"
    );
    assert_eq!(
        after.look_rev,
        pick(look_rev, Some(2), before.look_rev),
        "look_rev"
    );
    assert_eq!(
        after.session_rev,
        pick(session_rev, Some(2), before.session_rev),
        "session_rev"
    );
    let engine_want = match engine {
        Rev::Current => Some(current_engine(&a)),
        Rev::Unchanged => before.engine.clone(),
    };
    assert_eq!(after.engine, engine_want, "engine");
    let moved = i64::from(want.counted);
    assert_eq!(
        (
            after.adjusted_gen - before.adjusted_gen,
            after.retouch_gen - before.retouch_gen,
            seq(&a, s) - seq_before
        ),
        (moved, moved, moved),
        "adjusted_gen, retouch_gen, change_seq"
    );
}

use PinState::{Following, LookPinned, Pinned};
use Rev::{Current as Cur, Unchanged as Unc};

#[test]
fn ne6_c2_following_person_writes() {
    cell(
        Following,
        Event::Writes,
        Cell {
            state: LookPinned,
            by_hand: true,
            overrides: Some(20),
            revs: [Cur, Cur, Cur, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_look_pinned_person_writes() {
    cell(
        LookPinned,
        Event::Writes,
        Cell {
            state: LookPinned,
            by_hand: true,
            overrides: Some(20),
            revs: [Cur, Unc, Cur, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_pinned_person_writes() {
    cell(
        Pinned,
        Event::Writes,
        Cell {
            state: Pinned,
            by_hand: true,
            overrides: Some(20),
            revs: [Unc, Unc, Unc, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_following_back_to_look() {
    cell(
        Following,
        Event::BackToLook,
        Cell {
            state: Following,
            by_hand: false,
            overrides: None,
            revs: [Unc, Unc, Unc, Unc],
            counted: false,
        },
    );
}

#[test]
fn ne6_c2_look_pinned_back_to_look() {
    cell(
        LookPinned,
        Event::BackToLook,
        Cell {
            state: Following,
            by_hand: false,
            overrides: None,
            revs: [Cur, Cur, Cur, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_pinned_back_to_look() {
    cell(
        Pinned,
        Event::BackToLook,
        Cell {
            state: Pinned,
            by_hand: false,
            overrides: None,
            revs: [Unc, Unc, Unc, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_following_confirmation() {
    cell(
        Following,
        Event::Confirmation,
        Cell {
            state: Pinned,
            by_hand: false,
            overrides: None,
            revs: [Cur, Cur, Cur, Unc],
            counted: false,
        },
    );
}

#[test]
fn ne6_c2_look_pinned_confirmation() {
    cell(
        LookPinned,
        Event::Confirmation,
        Cell {
            state: Pinned,
            by_hand: true,
            overrides: Some(10),
            revs: [Cur, Unc, Cur, Unc],
            counted: false,
        },
    );
}

#[test]
fn ne6_c2_pinned_confirmation() {
    cell(
        Pinned,
        Event::Confirmation,
        Cell {
            state: Pinned,
            by_hand: true,
            overrides: Some(10),
            revs: [Unc, Unc, Unc, Unc],
            counted: false,
        },
    );
}

#[test]
fn ne6_c2_following_redevelop() {
    cell(
        Following,
        Event::Redevelop,
        Cell {
            state: Following,
            by_hand: false,
            overrides: None,
            revs: [Cur, Cur, Cur, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_look_pinned_redevelop() {
    cell(
        LookPinned,
        Event::Redevelop,
        Cell {
            state: LookPinned,
            by_hand: true,
            overrides: Some(10),
            revs: [Cur, Cur, Cur, Cur],
            counted: true,
        },
    );
}

#[test]
fn ne6_c2_pinned_redevelop() {
    cell(
        Pinned,
        Event::Redevelop,
        Cell {
            state: Pinned,
            by_hand: true,
            overrides: Some(10),
            revs: [Cur, Cur, Cur, Cur],
            counted: true,
        },
    );
}

// ---------------------------------------------------------------------------------------------
// NE6·C3 — what reaches whom (MC-ND9 §3, §6)

/// Three photos on look L (following, look_pinned, pinned) in a session with a layer, on a
/// camera with a baseline.
fn reach_fixture() -> (TestApp, i64, LookId, [i64; 3]) {
    let mut a = TestApp::with_fake_document().unwrap();
    let l = look(&a, "L", 10);
    set_looks(&mut a, Some(l), None);
    LooksService::new(a.app.store.as_ref())
        .put_baseline(&baseline(1.0), now(&a))
        .unwrap();
    let s = item_session(&a, "K1", "object");
    LooksService::new(a.app.store.as_ref())
        .set_session_layer(s, &layer("saturation", 5), now(&a))
        .unwrap();
    let ids = three(&a, s);
    (a, s, l, ids)
}

#[test]
fn ne6_c3a_look_revision_reaches_following_only() {
    let (a, _, l, ids) = reach_fixture();
    let before = ids.map(|id| row(&a, id).resolved_hash);
    a.app
        .develop_service
        .save_look(l, &layer("contrast", 40), None)
        .unwrap();
    let after = ids.map(|id| row(&a, id).resolved_hash);
    assert_eq!(
        [0, 1, 2].map(|i| before[i] != after[i]),
        [true, false, false]
    );
}

#[test]
fn ne6_c3b_baseline_and_session_revisions_reach_following_and_look_pinned() {
    let (a, s, _, ids) = reach_fixture();
    let pinned_json = row(&a, ids[2]).resolved_json;
    for change in 0..2 {
        let before = ids.map(|id| row(&a, id));
        let rev = if change == 0 {
            a.app
                .develop_service
                .put_baseline(&baseline(1.2))
                .unwrap()
                .rev
        } else {
            a.app
                .develop_service
                .set_session_layer(s, &layer("saturation", 30))
                .unwrap()
                .rev
        };
        for id in &ids[..2] {
            let (old, new) = (
                before.iter().find(|r| r.photo_id == *id).unwrap(),
                row(&a, *id),
            );
            assert_ne!(new.resolved_hash, old.resolved_hash, "photo {id}");
            let stored = if change == 0 {
                new.baseline_rev
            } else {
                new.session_rev
            };
            assert_eq!(stored, Some(rev), "photo {id}");
        }
        assert_eq!(row(&a, ids[2]).resolved_json, pinned_json);
    }
}

#[test]
fn ne6_c3c_engine_identity_change_moves_nothing() {
    let (mut a, s, _, ids) = reach_fixture();
    // The lane is drained and every preview is present first (projection L20).
    for _ in 0..4 {
        a.tick(1000).unwrap();
    }
    for id in ids {
        let r = row(&a, id);
        assert!(PathBuf::from(r.preview_path.unwrap()).is_file());
    }
    let snapshot = |a: &TestApp| {
        let conn = db(a);
        let jobs: Vec<(i64, String, String, String)> = conn
            // The native lane's rows: a restart alone (same engine) starts Capture One's
            // master preparation (`render_master`), which is not the engine's.
            .prepare(
                "SELECT id,kind,target,status FROM jobs \
                 WHERE kind IN ('develop_native','analyse_native','studio_cleanup') ORDER BY id",
            )
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let files: BTreeMap<String, u64> = fs::read_dir(a.app.paths.root.join("previews"))
            .unwrap()
            .flat_map(|d| fs::read_dir(d.unwrap().path()).unwrap())
            .flat_map(|d| fs::read_dir(d.unwrap().path()).unwrap())
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name().to_string_lossy().into_owned(),
                    e.metadata().unwrap().len(),
                )
            })
            .collect();
        (
            ids.map(|id| {
                let r = row(a, id);
                (
                    r.resolved_hash,
                    r.render_key,
                    r.adjusted_gen,
                    r.rendered_gen,
                    r.retouch_gen,
                )
            }),
            seq(a, s),
            jobs,
            files,
        )
    };
    let before = snapshot(&a);
    a.fake_engine.set_os_build("26C1");
    a.restart_with_startup().unwrap();
    a.tick(1000).unwrap();
    assert_eq!(snapshot(&a), before);
}

// ---------------------------------------------------------------------------------------------
// NE6·C4 — the counters (MC-ND9 §4, PC-2)

/// A photo published to the fake shop, its session clean, its link ready (P62's flow).
fn published_photo(a: &TestApp) -> (i64, Photo) {
    let s = item_session(a, "SKU-1", "Sideboard");
    let photo = resolved(a, s, "M0");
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
    assert_eq!(
        a.store().latest_publish(s).unwrap().map(|l| l.step),
        Some(PublishStep::Done)
    );
    (s, photo)
}

#[test]
fn ne6_c4a_person_write_on_published_native_photo_dirties_its_session() {
    let a = crate::p62_retention_after_publish::shop_app();
    let (s, photo) = published_photo(&a);
    assert_eq!(row(&a, photo.id).pin_state, PinState::Pinned);
    set_native(&a, photo.id);
    let (before, seq_before) = (row(&a, photo.id), seq(&a, s));
    assert!(!a.store().session(s).unwrap().dirty);
    a.app
        .develop_service
        .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
        .unwrap();
    let after = row(&a, photo.id);
    assert_eq!(
        (
            after.adjusted_gen - before.adjusted_gen,
            after.retouch_gen - before.retouch_gen,
            seq(&a, s) - seq_before
        ),
        (1, 1, 1)
    );
    assert!(a.store().session(s).unwrap().dirty);
}

#[test]
fn ne6_c4b_same_value_again_moves_nothing_records_no_step() {
    let a = TestApp::with_fake_document().unwrap();
    let s = item_session(&a, "K1", "object");
    let photo = resolved(&a, s, "A");
    set_native(&a, photo.id);
    let develop = &a.app.develop_service;
    develop
        .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
        .unwrap();
    let (before, seq_before, steps) = (row(&a, photo.id), seq(&a, s), undo_len(&a, s));
    develop
        .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
        .unwrap();
    let after = row(&a, photo.id);
    assert_eq!(
        (after.adjusted_gen, after.retouch_gen, seq(&a, s)),
        (before.adjusted_gen, before.retouch_gen, seq_before)
    );
    assert_eq!(undo_len(&a, s), steps);
}

#[test]
fn ne6_c4c_look_revision_on_native_following_photo_moves_adjusted_only() {
    let mut a = TestApp::with_fake_document().unwrap();
    let l = look(&a, "L", 10);
    set_looks(&mut a, Some(l), None);
    let s = item_session(&a, "K1", "object");
    let photo = resolved(&a, s, "A");
    set_native(&a, photo.id);
    let (before, seq_before) = (row(&a, photo.id), seq(&a, s));
    a.app
        .develop_service
        .save_look(l, &layer("contrast", 50), None)
        .unwrap();
    let after = row(&a, photo.id);
    assert_eq!(
        (
            after.adjusted_gen - before.adjusted_gen,
            after.retouch_gen - before.retouch_gen,
            seq(&a, s) - seq_before
        ),
        (1, 0, 0)
    );
}

#[test]
fn ne6_c4d_shadow_recipe_write_moves_adjusted_only() {
    let a = TestApp::with_fake_document().unwrap();
    let s = item_session(&a, "K1", "object");
    let photo = resolved(&a, s, "A");
    assert_eq!(row(&a, photo.id).source, DevelopSource::CaptureOne);
    let raw_state = |a: &TestApp| -> (i64, i64, i64) {
        db(a)
            .query_row(
                "SELECT adjusted_gen,rendered_gen,retouch_gen FROM raw_state WHERE raw_path=?1",
                [&photo.raw_path],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap()
    };
    let (before, seq_before, raw_before) = (row(&a, photo.id), seq(&a, s), raw_state(&a));
    a.app
        .develop_service
        .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
        .unwrap();
    let after = row(&a, photo.id);
    assert_eq!(
        (
            after.adjusted_gen - before.adjusted_gen,
            after.retouch_gen - before.retouch_gen,
            seq(&a, s) - seq_before
        ),
        (1, 0, 0)
    );
    assert_eq!(raw_state(&a), raw_before);
}

#[test]
fn ne6_c4e_write_on_one_copy_dirties_only_its_session() {
    let a = TestApp::with_fake_document().unwrap();
    let s1 = item_session(&a, "K1", "object");
    let s2 = item_session(&a, "K2", "object");
    let original = resolved(&a, s1, "A");
    a.review().copy_photos(&[original.id], s2).unwrap();
    let copy = a.store().photos_in_session(s2).unwrap().pop().unwrap();
    a.app.develop_service.resolve(copy.id).unwrap();
    set_native(&a, original.id);
    set_native(&a, copy.id);
    let (other, seq1, seq2) = (row(&a, original.id), seq(&a, s1), seq(&a, s2));
    a.app
        .develop_service
        .write_photo_layer(copy.id, LayerName::Global, &exposure(10))
        .unwrap();
    assert_eq!((seq(&a, s1), seq(&a, s2)), (seq1, seq2 + 1));
    let still = row(&a, original.id);
    assert_eq!(
        (
            still.resolved_hash,
            still.adjusted_gen,
            still.rendered_gen,
            still.retouch_gen
        ),
        (
            other.resolved_hash,
            other.adjusted_gen,
            other.rendered_gen,
            other.retouch_gen
        )
    );
}

// ---------------------------------------------------------------------------------------------
// NE6·C5 — publish pins, export does not, a pinned photo re-resolves on its pins

#[test]
fn ne6_c5a_confirmation_pins_the_frozen_lists_only() {
    let mut a = crate::p62_retention_after_publish::shop_app();
    let l = look(&a, "L", 10);
    set_looks(&mut a, Some(l), None);
    let s = item_session(&a, "SKU-1", "Sideboard");
    let main = resolved(&a, s, "M");
    let condition = scene_photo(&a, s, "C", C::Condition);
    a.app.develop_service.resolve(condition.id).unwrap();
    a.app
        .develop_service
        .write_photo_layer(condition.id, LayerName::Global, &exposure(10))
        .unwrap();
    let denied = resolved(&a, s, "D");
    a.review().delete(denied.id).unwrap();
    // The look moves on: the look-pinned photo keeps its revision, the following one follows.
    a.app
        .develop_service
        .save_look(l, &layer("contrast", 12), None)
        .unwrap();
    let before = [main.id, condition.id, denied.id].map(|id| row(&a, id));
    assert_eq!(
        before.each_ref().map(|r| r.pin_state),
        [Following, LookPinned, Following]
    );
    assert_eq!((before[0].look_rev, before[1].look_rev), (Some(2), Some(1)));
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(&[s], "Publish images")
        .unwrap();
    let after = [main.id, condition.id, denied.id].map(|id| row(&a, id));
    assert_eq!(
        after.each_ref().map(|r| r.pin_state),
        [Pinned, Pinned, Following]
    );
    // Following: every pin = current (its stored resolve's, which follow); look-pinned: baseline
    // and session current, the look's pinned revision kept.
    assert_eq!(after[0].pins(), before[0].pins());
    assert_eq!(after[0].look_rev, Some(2));
    assert_eq!(after[1].pins(), before[1].pins());
    assert_eq!(after[1].look_rev, Some(1));
    assert_eq!(after[2].state(), before[2].state());
}

#[test]
fn ne6_c5b_export_does_not_pin() {
    let a = TestApp::with_fake_document().unwrap();
    let s = item_session(&a, "K", "Sideboard");
    let photos = [resolved(&a, s, "a"), resolved(&a, s, "b")];
    a.app.export.run(s).unwrap();
    a.complete_all_renders().unwrap();
    a.tick(0).unwrap();
    assert!(fs::read_dir(a.export_root().join("K")).unwrap().count() > 0);
    for photo in &photos {
        assert_eq!(row(&a, photo.id).pin_state, PinState::Following);
    }
}

#[test]
fn ne6_c5c_pinned_photo_re_resolves_on_its_pins() {
    let mut a = TestApp::with_fake_document().unwrap();
    let l = look(&a, "L", 10);
    set_looks(&mut a, Some(l), None);
    LooksService::new(a.app.store.as_ref())
        .put_baseline(&baseline(1.0), now(&a))
        .unwrap();
    let s = item_session(&a, "K1", "object");
    LooksService::new(a.app.store.as_ref())
        .set_session_layer(s, &layer("saturation", 5), now(&a))
        .unwrap();
    let photo = resolved(&a, s, "A");
    pin(&a, photo.id);
    let pins = row(&a, photo.id).pins();
    let develop = &a.app.develop_service;
    develop.save_look(l, &layer("contrast", 20), None).unwrap();
    develop.put_baseline(&baseline(1.3)).unwrap();
    develop
        .set_session_layer(s, &layer("saturation", 25))
        .unwrap();
    develop
        .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
        .unwrap();
    let after = row(&a, photo.id);
    assert_eq!(after.pins(), pins);
    let looks = LooksService::new(a.app.store.as_ref());
    let pinned_look = looks.read(l, pins.look_rev).unwrap().unwrap();
    let pinned_baseline = looks.baseline(CAMERA, pins.baseline_rev).unwrap();
    let pinned_session = looks.session_layer(s, pins.session_rev).unwrap().unwrap();
    let info = after.raw_info.clone().unwrap();
    let identity = a.fake_engine.identity().unwrap();
    let (w, h) = info.preview_size();
    let expected = resolve(
        &camera_key(info.make.as_deref(), info.model.as_deref()),
        pinned_baseline.as_ref(),
        [
            &pinned_look.revision.layers,
            &pinned_session.overrides,
            &layer("exposure", 10),
        ],
        pinned_look.revision.matched.clone(),
        identity.clone(),
        analysis_key(photo.raw_hash.as_deref().unwrap(), &identity, [w, h]),
    );
    assert_eq!(
        after.resolved_json.as_deref().map(str::as_bytes),
        Some(canonical_bytes(&expected).unwrap().as_slice())
    );
    develop.save_look(l, &layer("contrast", 30), None).unwrap();
    assert_eq!(row(&a, photo.id).resolved_hash, after.resolved_hash);
}

// ---------------------------------------------------------------------------------------------
// NE6·C6 — undo and redo (MC-ND9 §2, 05A MC-30)

#[test]
fn ne6_c6a_undo_redo_of_a_photo_layer_write() {
    let a = TestApp::with_fake_document().unwrap();
    let s = item_session(&a, "K1", "object");
    let photo = resolved(&a, s, "A");
    set_native(&a, photo.id);
    let (before, steps) = (row(&a, photo.id), undo_len(&a, s));
    a.app
        .develop_service
        .write_photo_layer(photo.id, LayerName::Global, &exposure(10))
        .unwrap();
    let written = row(&a, photo.id);
    assert_eq!(undo_len(&a, s), steps + 1);
    let (seq_written, counters) = (seq(&a, s), |r: &PhotoDevelop| {
        (r.adjusted_gen, r.retouch_gen)
    });
    a.history().undo(s).unwrap();
    let undone = row(&a, photo.id);
    assert_eq!(undone.state(), before.state());
    assert_eq!(undone.resolved_hash, before.resolved_hash);
    assert_eq!(
        (counters(&undone), seq(&a, s)),
        (
            (written.adjusted_gen + 1, written.retouch_gen + 1),
            seq_written + 1
        )
    );
    assert_eq!(undo_len(&a, s), steps);
    assert_eq!(a.history().state(s).redo.as_deref(), Some("Adjust"));
    a.history().redo(s).unwrap();
    let redone = row(&a, photo.id);
    assert_eq!(redone.state(), written.state());
    assert_eq!(
        (counters(&redone), seq(&a, s)),
        (
            (undone.adjusted_gen + 1, undone.retouch_gen + 1),
            seq_written + 2
        )
    );
    assert_eq!(undo_len(&a, s), steps + 1);
}

#[test]
fn ne6_c6b_undo_of_look_picker_on_pinned_photo() {
    let mut a = TestApp::with_fake_document().unwrap();
    let (l, m) = (look(&a, "L", 10), look(&a, "M", 30));
    set_looks(&mut a, Some(l), None);
    let s = item_session(&a, "K1", "object");
    let photo = resolved(&a, s, "A");
    pin(&a, photo.id);
    let before = row(&a, photo.id);
    a.app.develop_service.set_look(photo.id, Some(m)).unwrap();
    let picked = row(&a, photo.id);
    assert_eq!((picked.look_id, picked.look_rev), (Some(m), Some(1)));
    assert_eq!(picked.pin_state, PinState::Pinned);
    a.history().undo(s).unwrap();
    let undone = row(&a, photo.id);
    assert_eq!(
        (undone.look_id, undone.pins(), undone.pin_state),
        (before.look_id, before.pins(), PinState::Pinned)
    );
}

// ---------------------------------------------------------------------------------------------
// NE6·C7 — copy to another session (MC-ND9 §2)

#[test]
fn ne6_c7a_copies_follow_or_keep_the_look_revision_never_pinned() {
    let mut a = TestApp::with_fake_document().unwrap();
    let l = look(&a, "L", 10);
    set_looks(&mut a, Some(l), None);
    LooksService::new(a.app.store.as_ref())
        .put_baseline(&baseline(1.0), now(&a))
        .unwrap();
    let s1 = item_session(&a, "K1", "object");
    let s2 = item_session(&a, "K2", "object");
    LooksService::new(a.app.store.as_ref())
        .set_session_layer(s1, &layer("saturation", 5), now(&a))
        .unwrap();
    let [following, look_pinned, pinned_by_hand] = three(&a, s1);
    let pinned = resolved(&a, s1, "Q").id;
    pin(&a, pinned);
    let develop = &a.app.develop_service;
    develop.save_look(l, &layer("contrast", 22), None).unwrap();
    develop.put_baseline(&baseline(1.4)).unwrap();
    let sources = [following, look_pinned, pinned_by_hand, pinned];
    let originals = sources.map(|id| row(&a, id));
    a.review().copy_photos(&sources, s2).unwrap();
    a.tick(1000).unwrap();
    let copies: Vec<PhotoDevelop> = sources
        .iter()
        .map(|id| {
            let raw = a.store().photo(*id).unwrap().raw_path;
            let copy = a
                .store()
                .photos_in_session(s2)
                .unwrap()
                .into_iter()
                .find(|p| p.raw_path == raw)
                .unwrap();
            row(&a, copy.id)
        })
        .collect();
    assert_eq!(
        copies.iter().map(|c| c.pin_state).collect::<Vec<_>>(),
        [Following, LookPinned, LookPinned, Following]
    );
    for (copy, original) in copies.iter().zip(&originals) {
        assert_eq!(
            (&copy.overrides, copy.look_id, copy.by_hand),
            (&original.overrides, original.look_id, original.by_hand)
        );
        // A copy never carries the original's pins (projection L18): its session is another
        // one, and a pinned original's baseline pin is older than the newest baseline.
        assert_ne!(copy.session_rev, original.session_rev);
        if original.pin_state == Pinned {
            assert_ne!(copy.baseline_rev, original.baseline_rev);
        }
    }
    assert_eq!(copies[1].look_rev, originals[1].look_rev);
    assert_eq!(copies[2].look_rev, originals[2].look_rev);
}

// Projection L7 (no criterion row of its own; it guards C1(a)–(e)'s look): a preset edit keeps
// the shot's look.
#[test]
fn ne6_l7_preset_edit_keeps_the_shots_look() {
    let a = TestApp::with_camera().unwrap();
    let look_a = look(&a, "A", 10);
    let t = chair(&a, 1);
    let front = t.containers[0].id;
    templates(&a)
        .container_look_set(front, Some(look_a))
        .unwrap();
    let t = templates(&a)
        .container_presets_set(
            front,
            Presets {
                split: false,
                shape: None,
                zoom: 20,
                frame_position: FramePosition::CENTRE,
                look: None,
                cleanup: None,
            },
        )
        .unwrap();
    assert_eq!(t.containers[0].presets.look, Some(look_a));
}
