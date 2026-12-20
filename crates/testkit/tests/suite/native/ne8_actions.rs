//! NE8 (book `10K` §What the photographer gets 2, §Design 2; `10M` MC-ND9 §2–§4; 05A MC-30): the
//! Look section's actions. Each command of `commands/develop.rs` is one call into
//! `DevelopService` (`back_to_look_many`, `set_look_many`, `copy_develop`, `save_as_look`,
//! `adjust`, `set_session_layer_changes`); these rows run that call on `TestApp` with the fake
//! engine and read the answer, the stored rows and the undo history. The IPC rows (C1, C5, C8(b))
//! are in `apps/desktop/src-tauri/src/ne_tests.rs`.
use psm_core::{
    domain::{
        develop::{
            DevelopView, Layer, LayerName, LookId, LookOrigin, PhotoDevelop, PinState, RecipeLayers,
        },
        photo::{NewPhoto, PhotoSource},
    },
    mechanisms::hash::sha256_file,
    ports::{clock::Clock, develop::DevelopStore},
    services::{develop::DevelopService, looks::LooksService, templates::TemplatesService},
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use rusqlite::Connection;
use serde_json::json;
use std::path::Path;

// ---------------------------------------------------------------------------------------------
// helpers

fn session(a: &TestApp, sku: &str) -> i64 {
    a.items()
        .create_local(sku, sku, "object", None)
        .unwrap()
        .1
        .session
        .id
}

fn set_native(a: &TestApp, id: i64) {
    Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE photo_develop SET source='native' WHERE photo_id=?1",
            [id],
        )
        .unwrap();
}

/// A native photo of a synthetic scene in `session`, resolved (`following`, no look).
fn photo(a: &TestApp, session: i64, name: &str) -> i64 {
    let raw = SyntheticScene::new(64, 48)
        .with_field(8, 8, 20, 20, [200, 40, 40])
        .write(&a.capture_root().join(format!("ne8-{session}")), name)
        .unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: session,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: None,
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    set_native(a, photo.id);
    a.app.develop_service.resolve(photo.id).unwrap();
    photo.id
}

fn changes(pairs: &[(&str, i64)]) -> Layer {
    pairs
        .iter()
        .map(|(id, value)| (id.to_string(), json!(value)))
        .collect()
}

/// A look named `name` whose first revision holds `contrast = value`.
fn look(a: &TestApp, name: &str, contrast: i64) -> LookId {
    let layers = RecipeLayers {
        global: changes(&[("contrast", contrast)]),
        ..Default::default()
    };
    LooksService::new(a.app.store.as_ref())
        .create(name, &layers, None, a.clock.now_ms())
        .unwrap()
        .id
}

fn row(a: &TestApp, id: i64) -> PhotoDevelop {
    a.app.develop_service.get(id).unwrap()
}

fn seq(a: &TestApp, session: i64) -> i64 {
    a.store().session(session).unwrap().session.change_seq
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

fn pin(a: &TestApp, id: i64) {
    a.store()
        .transaction(&mut |tx| DevelopService::pin_for_confirmation(tx, id))
        .unwrap();
}

fn adjust(a: &TestApp, id: i64, layer: LayerName, pairs: &[(&str, i64)], gesture: Option<&str>) {
    a.app
        .develop_service
        .adjust(id, layer, &changes(pairs), gesture.map(String::from))
        .unwrap();
}

fn held_by_photo(view: &DevelopView) -> Vec<String> {
    [
        &view.controls.global,
        &view.controls.subject,
        &view.controls.background,
    ]
    .into_iter()
    .flat_map(|layer| {
        layer
            .iter()
            .filter(|(_, v)| v.held_by_photo)
            .map(|(id, _)| id.clone())
    })
    .collect()
}

// ---------------------------------------------------------------------------------------------
// NE8·C2 — Back to look and the look picker

#[test]
fn ne8_c2a_back_to_look_drops_the_photos_own_values_in_one_step() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C2A");
    let p = photo(&a, s, "a");
    adjust(&a, p, LayerName::Global, &[("exposure", 10)], None);
    adjust(&a, p, LayerName::Global, &[("contrast", 20)], None);
    assert_eq!(row(&a, p).pin_state, PinState::LookPinned);
    let steps = undo_len(&a, s);
    let views = a.app.develop_service.back_to_look_many(&[p]).unwrap();
    assert_eq!(views.len(), 1);
    let view = &views[0];
    assert!(!view.controls.global.is_empty());
    assert_eq!(held_by_photo(view), Vec::<String>::new());
    assert!(!view.by_hand);
    assert_eq!(view.pin_state, PinState::Following);
    assert_eq!(undo_len(&a, s), steps + 1);
    assert_eq!(a.history().state(s).undo.as_deref(), Some("Back to look"));
}

#[test]
fn ne8_c2b_a_picked_look_replaces_the_template_shots_look() {
    let mut a = TestApp::with_camera().unwrap();
    let (look_a, look_b) = (look(&a, "A", 10), look(&a, "B", 20));
    a.settings_set(&json!({"development": {"main_look": null, "condition_look": null}}))
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let template = templates.create("Chair").unwrap();
    templates.container_add(template.id, None).unwrap();
    let front = templates.get("Chair").unwrap().unwrap().containers[0].id;
    templates.container_look_set(front, Some(look_a)).unwrap();
    let (_, opened) = a.items().create_local("C2B", "C2B", "Chair", None).unwrap();
    let s = opened.session.id;
    a.sessions().activate(s).unwrap();
    let path = a.arrival_photo(s, "DSC00001.ARW").unwrap();
    let p = a
        .store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
        .id;
    // The arrived file becomes a scene the fake engine can develop (same path, its hash).
    let raw = Path::new(&path);
    SyntheticScene::new(64, 48)
        .write(
            raw.parent().unwrap(),
            &raw.file_stem().unwrap().to_string_lossy(),
        )
        .unwrap();
    Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE photos SET raw_hash=?1 WHERE id=?2",
            rusqlite::params![sha256_file(raw).unwrap(), p],
        )
        .unwrap();
    let stamped = a.app.develop_service.view(p).unwrap().look.unwrap();
    assert_eq!(
        (stamped.id, stamped.origin),
        (look_a, LookOrigin::TemplateShot)
    );
    let from = row(&a, p);
    assert_eq!(from.pin_state, PinState::Following);

    let views = a
        .app
        .develop_service
        .set_look_many(&[p], Some(look_b))
        .unwrap();
    let picked = views[0].look.clone().unwrap();
    assert_eq!((picked.id, picked.origin), (look_b, LookOrigin::Picked));
    let after = row(&a, p);
    assert_eq!(after.look_id, Some(look_b));
    // MC-ND9 §2 "person writes the photo layer" from `following`: `look_pinned`, by hand, the
    // picked look's current revision.
    assert_eq!(
        (after.pin_state, after.by_hand, after.look_rev),
        (PinState::LookPinned, true, Some(1))
    );
    assert_eq!(views[0].pin_state, PinState::LookPinned);
    assert!(views[0].by_hand);
}

// ---------------------------------------------------------------------------------------------
// NE8·C3 — Copy to selected

#[test]
fn ne8_c3a_copy_to_two_photos_is_one_step_and_one_undo_restores_both() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C3A");
    let (one, two, three) = (photo(&a, s, "a"), photo(&a, s, "b"), photo(&a, s, "c"));
    let look_a = look(&a, "A", 20);
    a.app.develop_service.set_look(one, Some(look_a)).unwrap();
    adjust(&a, one, LayerName::Global, &[("exposure", 10)], None);
    adjust(&a, one, LayerName::Subject, &[("contrast", 5)], None);
    let source = row(&a, one);
    let targets_before = [row(&a, two).state(), row(&a, three).state()];
    let steps = undo_len(&a, s);

    let views = a
        .app
        .develop_service
        .copy_develop(one, &[two, three])
        .unwrap();
    assert_eq!(
        views.iter().map(|v| v.photo_id).collect::<Vec<_>>(),
        vec![two, three]
    );
    let expected = RecipeLayers {
        global: changes(&[("exposure", 10)]),
        subject: changes(&[("contrast", 5)]),
        ..Default::default()
    };
    for id in [two, three] {
        let target = row(&a, id);
        assert_eq!(
            (&target.overrides, target.look_id, target.by_hand),
            (&expected, Some(look_a), true)
        );
    }
    assert!(views.iter().all(|v| v.by_hand));
    assert_eq!(row(&a, one).state(), source.state());
    assert_eq!(undo_len(&a, s), steps + 1);
    assert_eq!(
        a.history().state(s).undo.as_deref(),
        Some("Copy adjustments")
    );

    a.history().undo(s).unwrap();
    assert_eq!(
        [row(&a, two).state(), row(&a, three).state()],
        targets_before
    );
    assert_eq!(row(&a, one).state(), source.state());
}

#[test]
fn ne8_c3b_copy_onto_a_pinned_photo_keeps_it_pinned_on_its_pins_and_dirties_its_session() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C3B");
    let other = session(&a, "NE8C3B-2");
    let source = photo(&a, s, "a");
    let target = photo(&a, other, "b");
    pin(&a, target);
    adjust(&a, source, LayerName::Global, &[("exposure", 10)], None);
    let before = row(&a, target);
    assert_eq!(before.pin_state, PinState::Pinned);
    let dirty_before = seq(&a, other);

    a.app
        .develop_service
        .copy_develop(source, &[target])
        .unwrap();
    let after = row(&a, target);
    assert_eq!(after.pin_state, PinState::Pinned);
    assert_eq!(after.overrides.global, changes(&[("exposure", 10)]));
    assert_eq!(after.pins(), before.pins());
    assert_ne!(after.resolved_hash, before.resolved_hash);
    assert_eq!(seq(&a, other), dirty_before + 1);
}

// ---------------------------------------------------------------------------------------------
// NE8·C4 — Save as look

#[test]
fn ne8_c4a_save_as_look_moves_the_photos_values_into_a_new_look() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C4A");
    let p = photo(&a, s, "a");
    let look_a = look(&a, "A", 20);
    a.app.develop_service.set_look(p, Some(look_a)).unwrap();
    adjust(&a, p, LayerName::Global, &[("exposure", 10)], None);
    let hash = row(&a, p).resolved_hash;

    let view = a.app.develop_service.save_as_look(p, "Oak").unwrap();
    let oak = view.look.clone().unwrap().id;
    assert_ne!(oak, look_a);
    let saved = a.app.store.look(oak, None).unwrap().unwrap();
    assert_eq!(saved.name, "Oak");
    assert_eq!(saved.revision.rev, 1);
    assert_eq!(
        saved.revision.layers,
        RecipeLayers {
            global: changes(&[("contrast", 20), ("exposure", 10)]),
            ..Default::default()
        }
    );
    let after = row(&a, p);
    assert_eq!(after.look_id, Some(oak));
    assert_eq!(after.overrides, RecipeLayers::default());
    assert_eq!(after.resolved_hash, hash);
}

// ---------------------------------------------------------------------------------------------
// NE8·C6 — a slider drag is one undo step

#[test]
fn ne8_c6a_five_writes_of_one_gesture_are_one_step() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C6A");
    let p = photo(&a, s, "a");
    let before = row(&a, p).state();
    let steps = undo_len(&a, s);
    for value in [5, 10, 15, 20, 25] {
        adjust(
            &a,
            p,
            LayerName::Global,
            &[("exposure", value)],
            Some("drag-1"),
        );
    }
    assert_eq!(undo_len(&a, s), steps + 1);
    a.history().undo(s).unwrap();
    assert_eq!(row(&a, p).state(), before);
}

#[test]
fn ne8_c6b_two_gestures_are_two_steps_and_undo_takes_back_the_second() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C6B");
    let p = photo(&a, s, "a");
    adjust(
        &a,
        p,
        LayerName::Global,
        &[("exposure", 10)],
        Some("drag-1"),
    );
    let after_first = row(&a, p).state();
    adjust(
        &a,
        p,
        LayerName::Global,
        &[("exposure", 20)],
        Some("drag-2"),
    );
    a.history().undo(s).unwrap();
    assert_eq!(row(&a, p).state(), after_first);
}

// ---------------------------------------------------------------------------------------------
// NE8·C7 — the session layer

#[test]
fn ne8_c7a_a_session_trim_reaches_following_and_look_pinned_not_pinned_and_dirties_nothing() {
    let a = TestApp::with_fake_document().unwrap();
    let s = session(&a, "NE8C7A");
    let (following, look_pinned, pinned) =
        (photo(&a, s, "f"), photo(&a, s, "l"), photo(&a, s, "p"));
    for id in [look_pinned, pinned] {
        adjust(&a, id, LayerName::Global, &[("contrast", 5)], None);
    }
    pin(&a, pinned);
    assert_eq!(
        [following, look_pinned, pinned].map(|id| row(&a, id).pin_state),
        [PinState::Following, PinState::LookPinned, PinState::Pinned]
    );
    let before = [following, look_pinned, pinned].map(|id| row(&a, id));
    let dirty = seq(&a, s);

    let trim = RecipeLayers {
        global: changes(&[("exposure", 30)]),
        ..Default::default()
    };
    a.app
        .develop_service
        .set_session_layer_changes(s, &trim)
        .unwrap();
    let layer = LooksService::new(a.app.store.as_ref())
        .session_layer(s, None)
        .unwrap()
        .unwrap();
    assert_eq!((layer.rev, layer.overrides), (1, trim));
    let after = [following, look_pinned, pinned].map(|id| row(&a, id));
    for i in 0..2 {
        assert_ne!(after[i].resolved_hash, before[i].resolved_hash);
        assert_eq!(after[i].session_rev, Some(1));
    }
    assert_eq!(after[2].state(), before[2].state());
    assert_eq!(seq(&a, s), dirty);
}
