//! UCh (rows UCh·C9, C11(a), C11(b); book 08C §7A.4; contract NC of `master_plan_uc_review.md`
//! §5): "Notes for the publisher" (`local.writer_note`). The field in the form of a new item
//! (`AttributesService` through `TestApp`), a publish with the fake shop, a research run and
//! `write` runs on the wired app with the research fakes, and the writer status's
//! `note_changed`.

use std::fs;

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        photo::{Classification as C, NewPhoto, PhotoSource},
        publish::DefinitionLink,
        session::PublishStep,
    },
    mechanisms::hash::sha256_file,
    services::attributes::AttributesService,
};
use psm_research::{
    domain::{RunState, RunTrigger, Stage},
    rules::write_table::never_written,
    stages::OBSERVE_UNIT,
    store::{self as rstore, RunRow},
    writer::{api::WriterApi, run::Origin},
};
use psm_testkit::{
    TestApp,
    fixtures::{
        definitions::{INTEGRATION, shop_definitions},
        synthetic_jpeg::SyntheticJpeg,
    },
    research_test_settings,
};
use serde_json::{Value as Json, json};

const NOW_MS: i64 = 1_763_590_000_000;
const NOTE: &str = "local.writer_note";
const MATERIAL: &str = "custom.material";

fn service(a: &TestApp) -> AttributesService<'_> {
    AttributesService::new(a.store(), a.clock.as_ref(), Some(INTEGRATION))
}

fn set_note(a: &TestApp, item: i64, note: &str) {
    service(a)
        .set_value(item, NOTE, json!(note), Provenance::Human)
        .unwrap();
}

// ---------------------------------------------------------------- C9(a): the field in the form

#[test]
fn uch_c9a_the_details_step_of_a_new_item_lists_notes_for_the_publisher() {
    let a = TestApp::with_fake_shop().unwrap();
    a.clock.advance(NOW_MS);
    service(&a)
        .import_definitions(INTEGRATION, shop_definitions())
        .unwrap();
    for item_type in ["Chair", "Table"] {
        let item = a
            .items()
            .create_local(&format!("UCH-C9A-{item_type}"), "", item_type, None)
            .unwrap()
            .0
            .id;
        let details = service(&a)
            .form_get(item)
            .unwrap()
            .groups
            .into_iter()
            .find(|g| g.group == AttributeGroup::Details)
            .expect("a Details step");
        let field = details
            .fields
            .iter()
            .find(|f| f.definition.key == NOTE)
            .unwrap_or_else(|| panic!("no {NOTE} on the Details step of a {item_type}"));
        assert_eq!(field.definition.label, "Notes for the publisher");
        assert_eq!(field.definition.core_type, CoreType::Textarea);
        assert_eq!(field.value, None);
    }
}

// ---------------------------------------------------------------- C9(b): never published

/// A local item with one session and one Main photo, linked to a fake product: `(session, item)`.
fn linked_session(a: &TestApp, sku: &str) -> (i64, i64) {
    let (item, session) = a.items().create_local(sku, "Oak", "Chair", None).unwrap();
    let s = session.session.id;
    let dir = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{sku}.ARW"));
    fs::write(&raw, format!("raw bytes of {sku}")).unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: s,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(NOW_MS),
            source: PhotoSource::Capture,
            created_at: NOW_MS,
        })
        .unwrap();
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.review().classify(photo.id, C::Main).unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    let id = a.fake_shop().add_product(sku, "Oak", None);
    a.items().link(item.id, "shopify", &id, None).unwrap();
    (s, item.id)
}

#[test]
fn uch_c9b_a_publish_never_sends_the_note() {
    let a = TestApp::with_fake_shop().unwrap();
    a.clock.advance(NOW_MS);
    // The fake shop's schema: one text metafield, linked (so a publish writes attributes).
    a.fake_shop().state.lock().unwrap().definitions = vec![(
        Definition {
            integration: INTEGRATION.into(),
            key: MATERIAL.into(),
            label: "Material".into(),
            core_type: CoreType::Text,
            choices: vec![],
            validations: json!({}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        },
        DefinitionLink {
            platform_type: "single_line_text_field".into(),
            platform_meta: json!({}),
        },
    )];
    service(&a).refresh_schema(a.fake_shop()).unwrap();
    let (s, item) = linked_session(&a, "UCH-C9B");
    set_note(&a, item, "Designed by Børge Mogensen");
    service(&a)
        .set_value(item, MATERIAL, json!("Teak"), Provenance::Human)
        .unwrap();
    a.confirm_as_shown(&[s], "Publish").unwrap();
    for _ in 0..15 {
        a.tick(1_100).unwrap();
        a.complete_all_renders().unwrap();
    }
    let p = a
        .store()
        .publish_item(a.store().latest_publish(s).unwrap().unwrap().item_id)
        .unwrap();
    assert_eq!(p.step, PublishStep::Done);
    let shop = a.fake_shop().state.lock().unwrap();
    let keys: Vec<String> = shop
        .attribute_writes
        .iter()
        .flatten()
        .map(|w| w.key.clone())
        .collect();
    assert_eq!(keys, [MATERIAL]);
    let everything = format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        shop.products, shop.values, shop.attribute_writes, shop.descriptions, shop.seo, shop.tags
    );
    assert!(!everything.contains(NOTE), "{everything}");
    assert!(!everything.contains("Mogensen"), "{everything}");
}

// ---------------------------------------------------------------- research and writer runs

/// The wired research app with the writer's default model priced for the fake provider, and
/// `local.writer_note` among the fields research is asked to fill.
fn research_app() -> TestApp {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(NOW_MS);
    let mut settings = research_test_settings();
    settings["fill_keys"]
        .as_array_mut()
        .unwrap()
        .push(json!(NOTE));
    settings["prices"].as_array_mut().unwrap().push(json!({
        "provider": psm_research::fakes::FakeModel::ID, "model": "gpt-6.1-sol",
        "unit": "input_token", "usd_per_million": "2", "fallback_call_usd": "0.001"
    }));
    a.set_research_settings(settings).unwrap();
    a
}

/// An item with one session and one Main photo with its adjusted preview: `(session, item)`.
fn research_session(a: &TestApp, sku: &str) -> (i64, i64) {
    let (item, session) = a.items().create_local(sku, "", "Chair", None).unwrap();
    let s = session.session.id;
    let dir = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{sku}.ARW"));
    fs::write(&raw, format!("raw bytes of {sku}")).unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: s,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(NOW_MS),
            source: PhotoSource::Capture,
            created_at: NOW_MS,
        })
        .unwrap();
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.review().classify(photo.id, C::Main).unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.store().adjusted_event(&photo.raw_path, false).unwrap();
    let generation = a.store().adjusted_gen(&photo.raw_path).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{}-g{generation}.jpg", photo.id));
    fs::write(&path, SyntheticJpeg::rgb(1600, 1200, [180, 90, 40])).unwrap();
    a.store()
        .complete_preview(
            &photo.raw_path,
            generation,
            path.to_str().unwrap(),
            None,
            None,
        )
        .unwrap();
    (s, item.id)
}

fn runs(a: &TestApp, s: i64) -> Vec<RunRow> {
    a.app
        .store
        .research_transaction(|tx| rstore::all_runs(tx.conn(), Some(s)))
        .unwrap()
}

fn note_row(a: &TestApp, item: i64) -> Option<psm_core::domain::attribute::Value> {
    service(a)
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == NOTE)
}

// ---------------------------------------------------------------- C9(c): never researched

#[test]
fn uch_c9c_research_never_writes_the_note() {
    let note = psm_core::services::attributes::builtin_definitions()
        .into_iter()
        .find(|d| d.key == NOTE)
        .expect("the built-in note definition");
    assert!(never_written(&note, Some(AttributeGroup::Details)));
    let a = research_app();
    let (s, item) = research_session(&a, "UCH-C9C");
    a.research_fakes().model.reply(
        Stage::Observe,
        OBSERVE_UNIT,
        json!({"reads": {NOTE: {"value": "Designed by Børge Mogensen", "sure": true}},
               "marking_photos": [], "note": []}),
    );
    assert!(a.app.research.as_ref().unwrap().arranged(s).unwrap());
    for _ in 0..3 {
        a.tick(1_100).unwrap();
    }
    let run = runs(&a, s)
        .into_iter()
        .rfind(|r| r.trigger != RunTrigger::Write)
        .expect("a research run");
    assert_eq!(run.state, RunState::Finished);
    assert!(note_row(&a, item).is_none());
    let steps = a
        .app
        .store
        .research_transaction(|tx| rstore::steps(tx.conn(), run.id))
        .unwrap();
    assert!(
        steps.iter().any(|s| s.stage == Stage::Decide.as_str()
            && s.field_keys.contains(&NOTE.to_owned())
            && s.detail.contains("Notes for the publisher: not researched")),
        "{steps:?}"
    );
}

// ---------------------------------------------------------------- C11: "Notes changed"

fn writer(a: &TestApp) -> std::sync::Arc<dyn WriterApi> {
    a.app
        .handles()
        .writer
        .expect("the wired app hands the writer")
}

/// One "Write texts" run whose scripted answer offers `texts` (twice: first try and retry).
fn write_run(a: &TestApp, s: i64, texts: Json) {
    let answer = json!({"texts": texts, "findings": [], "questions": []});
    let model = &a.research_fakes().model;
    model.reply(Stage::Write, "texts", answer.clone());
    model.reply(Stage::Write, "retry", answer);
    assert!(writer(a).request(s, Origin::WriteTexts).unwrap().queued);
    for _ in 0..3 {
        a.tick(1_100).unwrap();
    }
    let last = runs(a, s)
        .into_iter()
        .rfind(|r| r.trigger == RunTrigger::Write)
        .expect("a write run");
    assert_eq!(last.state, RunState::Finished, "{last:?}");
}

fn note_changed(a: &TestApp, s: i64) -> bool {
    writer(a).status(s).unwrap().note_changed
}

#[test]
fn uch_c11a_a_note_changed_after_the_texts_were_written_is_shown() {
    let a = research_app();
    let (s, item) = research_session(&a, "UCH-C11A");
    set_note(&a, item, "Model 6431");
    write_run(
        &a,
        s,
        json!({"title": {"text": "Danish Chair", "facts": [], "reason": "From the fields."}}),
    );
    assert!(!note_changed(&a, s));
    set_note(&a, item, "Model 6432");
    assert!(note_changed(&a, s));
    set_note(&a, item, "  Model 6431  ");
    assert!(!note_changed(&a, s));
}

#[test]
fn uch_c11b_no_written_texts_no_hint_and_nothing_rewrites_by_itself() {
    let a = research_app();
    let (s, item) = research_session(&a, "UCH-C11B");
    let before = runs(&a, s).len();
    set_note(&a, item, "Model 6431");
    for _ in 0..3 {
        a.tick(1_100).unwrap();
    }
    assert!(!note_changed(&a, s), "no write run yet");
    assert_eq!(runs(&a, s).len(), before, "a saved note queues no run");
    write_run(&a, s, json!({}));
    set_note(&a, item, "Model 6432");
    for _ in 0..3 {
        a.tick(1_100).unwrap();
    }
    assert!(!note_changed(&a, s), "the run wrote nothing");
    let writes = runs(&a, s)
        .into_iter()
        .filter(|r| r.trigger == RunTrigger::Write)
        .count();
    assert_eq!(writes, 1, "a changed note rewrites nothing by itself");
}
