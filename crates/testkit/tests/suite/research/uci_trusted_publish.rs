//! UCi·U2 (rows UCi·C7–C10; book 08A §7B.3–§7B.5, 08B MC-A10 amended, HA1; contract PT of
//! `master_plan_uc_review.md` §5): publishing trusted suggestions to the fake shop, Accept all
//! with the settings' trust, the trusted title accepted at the confirmation, and later research
//! writes over trusted rows. Trust is set by writing the app's `settings.json`.

use std::fs;

use psm_core::{
    Error,
    domain::{
        attribute::{AiConfidence, AiPrior, AiStatus, Provenance, Value},
        photo::{Classification as C, NewPhoto, PhotoSource},
        publish::{PublishItem, ShownSuggestions},
        research::{Feedback, FeedbackAction},
        session::PublishStep,
    },
    mechanisms::{hash::sha256_file, review::waits_for_review},
    ports::trust::TrustSource,
    services::attributes::{AttributesService, builtin_definitions},
};
use psm_integrations::trust::SettingsTrust;
use psm_research::writes::WriteOutcome;
use psm_testkit::{RESEARCH_INTEGRATION, TestApp};
use serde_json::{Value as Json, json};

const NOW_MS: i64 = 1_765_900_000_000;
const TITLE: &str = "product.title";

fn shop_app(keys: &[&str]) -> TestApp {
    let a = TestApp::with_fake_shop().unwrap();
    a.clock.advance(NOW_MS);
    a.research_fields(keys).unwrap();
    a
}
/// Writes the trust into the app's `settings.json`: `research` trusts `research` (each also a
/// field research fills), `writer` trusts `writer`.
fn trust(a: &TestApp, research: &[&str], writer: &[&str]) {
    let paths = &a.app.paths;
    let mut file = psm_infra::settings_file::Settings::open(paths).unwrap();
    let mut slot = file.research.clone().unwrap_or_else(|| json!({}));
    slot["fill_keys"] = json!(["country", "wood", "era"]);
    slot["trusted_keys"] = json!(research);
    file.research = Some(slot);
    let mut writer_slot = file.writer.clone().unwrap_or_else(|| json!({}));
    writer_slot["trusted_keys"] = json!(writer);
    file.writer = Some(writer_slot);
    psm_infra::settings_file::Settings::set(paths, &file).unwrap();
}
/// A new item titled `title` with one session and one main photo: `(session, item)`.
fn session(a: &TestApp, sku: &str, title: &str) -> (i64, i64) {
    let (item, session) = a.items().create_local(sku, title, "Stool", None).unwrap();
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
    (s, item.id)
}
fn text(s: &str) -> String {
    Json::String(s.into()).to_string()
}
fn suggest(a: &TestApp, item: i64, key: &str, value: &str, confidence: AiConfidence) {
    assert!(matches!(
        a.research_suggest(item, key, value, confidence).unwrap(),
        WriteOutcome::Written(_)
    ));
}
/// A writer title suggestion as the writer stores it, with `prior` (the item's title it would
/// replace) when given.
fn title_suggestion(
    a: &TestApp,
    item: i64,
    value: &str,
    confidence: AiConfidence,
    prior: Option<&str>,
) {
    a.store()
        .transaction(&mut |tx| {
            tx.put_attribute_value(&Value {
                item_id: item,
                key: TITLE.into(),
                value: text(value),
                valid: true,
                provenance: Provenance::Ai,
                ai_confidence: Some(confidence),
                ai_status: Some(AiStatus::Suggested),
                ai_reason: Some("From the fields.".into()),
                ai_sources: Some(Vec::new()),
                ai_prior: prior.map(|p| AiPrior {
                    value: text(p),
                    valid: true,
                    provenance: Provenance::Human,
                    review: None,
                }),
                ai_evidence: None,
                updated_at: NOW_MS,
            })
        })
        .unwrap();
}
fn row(a: &TestApp, item: i64, key: &str) -> Value {
    let mut out = None;
    a.store()
        .transaction(&mut |tx| {
            out = tx
                .attribute_values(item)?
                .into_iter()
                .find(|v| v.key == key);
            Ok(())
        })
        .unwrap();
    out.unwrap()
}
fn feedback(a: &TestApp, item: i64, key: &str) -> Vec<Feedback> {
    let mut out = Vec::new();
    a.store()
        .transaction(&mut |tx| {
            out = tx.feedback_by_key(item, key)?;
            Ok(())
        })
        .unwrap();
    out
}
fn attrs(a: &TestApp) -> AttributesService<'_> {
    a.attributes(Some(RESEARCH_INTEGRATION))
}
fn drain(a: &TestApp) {
    for _ in 0..15 {
        a.tick(1_100).unwrap();
        a.complete_all_renders().unwrap();
    }
}
fn latest(a: &TestApp, s: i64) -> PublishItem {
    a.store()
        .publish_item(a.store().latest_publish(s).unwrap().unwrap().item_id)
        .unwrap()
}
fn sent_value(a: &TestApp, key: &str) -> Option<Json> {
    a.fake_shop()
        .state
        .lock()
        .unwrap()
        .attribute_writes
        .iter()
        .flatten()
        .rev()
        .find(|w| w.key == key)
        .map(|w| w.value.clone())
}
fn shop_title(a: &TestApp, sku: &str) -> String {
    a.fake_shop()
        .state
        .lock()
        .unwrap()
        .products
        .iter()
        .find(|p| p.sku.as_deref() == Some(sku))
        .unwrap()
        .title
        .clone()
}
fn undo_depth(a: &TestApp, s: i64) -> usize {
    let store = a.app.history.store();
    let all = store.lock().unwrap();
    all.get(&s).map_or(0, |l| l.undo.len())
}

#[test]
fn uci_c7a_a_trusted_low_value_is_published() {
    let a = shop_app(&["country"]);
    let (s, item) = session(&a, "UCI-C7A", "Oak stool");
    suggest(&a, item, "country", "Denmark", AiConfidence::Low);
    trust(&a, &["country"], &[]);
    let preview = a.app.publish.as_ref().unwrap().preview(&[s]).unwrap();
    assert_eq!(preview.items[0].n_withheld, 0);
    a.confirm_as_shown(&[s], "Publish").unwrap();
    drain(&a);
    assert_eq!(latest(&a, s).step, PublishStep::Done);
    assert_eq!(sent_value(&a, "country"), Some(json!("Denmark")));
}

#[test]
fn uci_c7b_trust_changed_after_the_preview_refuses_the_confirmation() {
    let a = shop_app(&["country"]);
    let (s, item) = session(&a, "UCI-C7B", "Oak stool");
    suggest(&a, item, "country", "Denmark", AiConfidence::Low);
    trust(&a, &["country"], &[]);
    let publish = a.app.publish.clone().unwrap();
    let preview = publish.preview(&[s]).unwrap();
    let shown = ShownSuggestions {
        session_id: s,
        n_withheld: preview.items[0].n_withheld,
        conflict_keys: Vec::new(),
    };
    assert_eq!(shown.n_withheld, 0);
    trust(&a, &[], &[]);
    assert!(matches!(
        publish.confirm(&[s], "Publish", &[shown]),
        Err(Error::SuggestionsChanged)
    ));
    assert!(a.store().latest_publish(s).unwrap().is_none());
    drain(&a);
    assert!(a.fake_shop().state.lock().unwrap().mutations.is_empty());
}

/// C8's rows: `country` (medium), `wood` (medium), `era` (low); `country` trusted.
fn accept_all_rows() -> (TestApp, i64) {
    let a = shop_app(&["country", "wood", "era"]);
    let (_, item) = session(&a, "UCI-C8", "Oak stool");
    suggest(&a, item, "country", "Denmark", AiConfidence::Medium);
    suggest(&a, item, "wood", "Teak", AiConfidence::Medium);
    suggest(&a, item, "era", "1960s", AiConfidence::Low);
    trust(&a, &["country"], &[]);
    (a, item)
}

#[test]
fn uci_c8a_accept_all_with_the_settings_trust_leaves_trusted_rows_alone() {
    let (a, item) = accept_all_rows();
    // What the `attribute_ai_accept_all` command passes: the trust read from settings.json.
    let trusted = SettingsTrust {
        paths: a.app.paths.clone(),
    }
    .trusted();
    assert_eq!(attrs(&a).accept_all_with(item, &trusted).unwrap(), 1);
    assert_eq!(row(&a, item, "wood").ai_status, Some(AiStatus::Accepted));
    assert_eq!(
        row(&a, item, "country").ai_status,
        Some(AiStatus::Suggested)
    );
    assert_eq!(row(&a, item, "era").ai_status, Some(AiStatus::Suggested));
}

#[test]
fn uci_c8b_accept_all_without_trust_is_unchanged() {
    let (a, item) = accept_all_rows();
    assert_eq!(attrs(&a).accept_all(item).unwrap(), 2);
    assert_eq!(row(&a, item, "country").ai_status, Some(AiStatus::Accepted));
    assert_eq!(row(&a, item, "wood").ai_status, Some(AiStatus::Accepted));
    assert_eq!(row(&a, item, "era").ai_status, Some(AiStatus::Suggested));
}

#[test]
fn uci_c9a_a_trusted_title_is_accepted_at_the_confirmation() {
    let a = shop_app(&[]);
    let (s, item) = session(&a, "UCI-C9A", "");
    title_suggestion(&a, item, "Teak stool", AiConfidence::Medium, None);
    trust(&a, &[], &[TITLE]);
    let depth = undo_depth(&a, s);
    a.confirm_as_shown(&[s], "Publish").unwrap();
    let title = row(&a, item, TITLE);
    assert_eq!(title.ai_status, Some(AiStatus::Accepted));
    assert_eq!(title.ai_prior, None);
    let rows = feedback(&a, item, TITLE);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].action, FeedbackAction::Trusted);
    assert_eq!(undo_depth(&a, s), depth);
    assert_eq!(a.store().item(item).unwrap().title, "Teak stool");
    drain(&a);
    assert_eq!(latest(&a, s).step, PublishStep::Done);
    assert_eq!(shop_title(&a, "UCI-C9A"), "Teak stool");
}

#[test]
fn uci_c9b_an_untrusted_title_stays_a_suggestion() {
    let a = shop_app(&[]);
    let (s, item) = session(&a, "UCI-C9B", "Oak stool");
    title_suggestion(&a, item, "Teak stool", AiConfidence::Medium, None);
    trust(&a, &[], &[]);
    a.confirm_as_shown(&[s], "Publish").unwrap();
    assert_eq!(row(&a, item, TITLE).ai_status, Some(AiStatus::Suggested));
    assert!(feedback(&a, item, TITLE).is_empty());
    drain(&a);
    assert_eq!(latest(&a, s).step, PublishStep::Done);
    assert_eq!(a.store().item(item).unwrap().title, "Oak stool");
    assert_eq!(shop_title(&a, "UCI-C9B"), "Oak stool");
}

#[test]
fn uci_c9c_a_trusted_title_with_a_check_note_stays_a_suggestion() {
    let a = shop_app(&[]);
    let (s, item) = session(&a, "UCI-C9C", "Oak stool");
    title_suggestion(&a, item, "Teak stool", AiConfidence::Low, None);
    trust(&a, &[], &[TITLE]);
    a.confirm_as_shown(&[s], "Publish").unwrap();
    assert_eq!(row(&a, item, TITLE).ai_status, Some(AiStatus::Suggested));
    assert!(
        feedback(&a, item, TITLE)
            .iter()
            .all(|f| f.action != FeedbackAction::Trusted)
    );
    assert_eq!(a.store().item(item).unwrap().title, "Oak stool");
}

#[test]
fn uci_c9d_a_trusted_title_conflict_stays_a_suggestion_and_waits() {
    let a = shop_app(&[]);
    let (s, item) = session(&a, "UCI-C9D", "Oak stool");
    title_suggestion(
        &a,
        item,
        "Teak stool",
        AiConfidence::High,
        Some("Oak stool"),
    );
    trust(&a, &[], &[TITLE]);
    a.confirm_as_shown(&[s], "Publish").unwrap();
    let title = row(&a, item, TITLE);
    assert_eq!(title.ai_status, Some(AiStatus::Suggested));
    assert!(feedback(&a, item, TITLE).is_empty());
    assert_eq!(a.store().item(item).unwrap().title, "Oak stool");
    // 08A §7B.4: the conflict is still listed for review, trusted or not.
    let definition = builtin_definitions()
        .into_iter()
        .find(|d| d.key == TITLE)
        .unwrap();
    let trusted = SettingsTrust {
        paths: a.app.paths.clone(),
    }
    .trusted();
    assert!(trusted.writer.contains(TITLE));
    assert!(waits_for_review(&title, Some(&definition), &trusted));
}

#[test]
fn uci_c10a_a_later_run_still_replaces_a_trusted_suggestion() {
    let a = shop_app(&["country"]);
    let (_, item) = session(&a, "UCI-C10A", "Oak stool");
    suggest(&a, item, "country", "Denmark", AiConfidence::Low);
    trust(&a, &["country"], &[]);
    suggest(&a, item, "country", "Sweden", AiConfidence::Low);
    let r = row(&a, item, "country");
    assert_eq!(r.value, text("Sweden"));
    assert_eq!(r.ai_status, Some(AiStatus::Suggested));
}

#[test]
fn uci_c10b_an_accepted_trusted_value_is_never_overwritten() {
    let a = shop_app(&["country"]);
    let (_, item) = session(&a, "UCI-C10B", "Oak stool");
    suggest(&a, item, "country", "Denmark", AiConfidence::Low);
    attrs(&a).accept(item, "country").unwrap();
    trust(&a, &["country"], &[]);
    let outcome = a
        .research_suggest(item, "country", "Sweden", AiConfidence::Low)
        .unwrap();
    assert!(!matches!(outcome, WriteOutcome::Written(_)), "{outcome:?}");
    let r = row(&a, item, "country");
    assert_eq!(r.value, text("Denmark"));
    assert_eq!(r.ai_status, Some(AiStatus::Accepted));
}
