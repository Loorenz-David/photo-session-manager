//! UCi (book 08A §7B, 08C §7A.5; contracts WR, TR of `master_plan_uc_review.md` §5; D-R12–D-R14):
//! the trusted-keys settings (rows UCi·C2(a–d)), the research counts with the one predicate
//! (UCi·C3) and each field's record (UCi·C4). Runs on the research harness.

use psm_core::domain::attribute::{AiConfidence, AttributeGroup, CoreType};
use psm_research::{
    api::ResearchApi,
    domain::RunState,
    trust::TrustRecord,
    writer::{api::WriterApi, config::WriterSettings},
};
use serde_json::json;

use crate::{
    harness::{DESIGNER, Harness, WIDTH, WOODS, save_research, test_settings},
    w1_note::{add_definitions, definition, layout},
};

const COUNTRY: &str = "uci.country";
const WOOD: &str = "uci.wood";
const ERA: &str = "uci.era";

#[test]
fn uci_c2a_nothing_is_trusted_by_default() {
    let h = Harness::new();
    assert!(h.research_settings().unwrap().get("trusted_keys").is_none());
    assert_eq!(h.service.settings().trusted_keys, Vec::<String>::new());
    assert_eq!(
        h.service.writer_settings().trusted_keys,
        Vec::<String>::new()
    );
}

#[test]
fn uci_c2b_research_trusted_keys_are_saved_and_read_back() {
    let h = Harness::new();
    let patch = json!({"trusted_keys": ["country", "wood"]});
    // As a settings save does: the engine validates, then the slot is written.
    h.service.validate_settings(&patch).unwrap();
    h.patch_settings(patch);
    assert_eq!(
        h.service.settings().trusted_keys,
        vec!["country".to_owned(), "wood".to_owned()]
    );
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(h.app.app.paths.settings()).unwrap())
            .unwrap();
    assert_eq!(file["research"]["trusted_keys"], json!(["country", "wood"]));
}

#[test]
fn uci_c2c_writer_trusted_keys_must_be_writer_texts() {
    let h = Harness::new();
    let engine: &dyn WriterApi = h.service.as_ref();
    let refused = engine
        .settings_validate(&json!({"trusted_keys": ["product.title", "country"]}))
        .unwrap_err()
        .to_string();
    assert!(refused.contains("country"), "{refused}");
    let accepted = json!({"trusted_keys": ["product.title", "product.description"]});
    engine.settings_validate(&accepted).unwrap();
    h.set_writer_settings(accepted);
    assert_eq!(
        h.service.writer_settings().trusted_keys,
        vec!["product.title".to_owned(), "product.description".to_owned()]
    );
}

#[test]
fn uci_c2d_writer_trust_travels_with_export_and_import() {
    let h = Harness::new();
    h.set_writer_settings(json!({"trusted_keys": ["product.title"]}));
    let file = h.service.writer_settings().export_value();
    let fresh = Harness::new();
    let imported = WriterSettings::import_value(&file).unwrap();
    fresh.set_writer_settings(serde_json::to_value(&imported).unwrap());
    assert_eq!(
        fresh.service.writer_settings().trusted_keys,
        vec!["product.title".to_owned()]
    );
}

/// A Chair whose Details layout also holds `country`, `wood` and `era` (text fields research
/// fills), with a finished run and three suggestions: `country` low, `wood` medium, `era` high.
fn three_suggestions() -> Harness {
    let h = Harness::chair();
    add_definitions(
        &h,
        [COUNTRY, WOOD, ERA]
            .map(|k| definition(k, k, CoreType::Text, AttributeGroup::Details))
            .to_vec(),
    );
    layout(
        &h,
        "Chair",
        AttributeGroup::Details,
        &[DESIGNER, WOODS, WIDTH, COUNTRY, WOOD, ERA],
    );
    let mut settings = test_settings();
    settings["fill_keys"] = json!([DESIGNER, WOODS, WIDTH, COUNTRY, WOOD, ERA]);
    save_research(&h.app.app.paths, settings);
    h.insert_run(RunState::Finished, None, None);
    h.suggest_with(COUNTRY, json!("Denmark"), AiConfidence::Low, None, &[]);
    h.suggest_with(WOOD, json!("Teak"), AiConfidence::Medium, None, &[]);
    h.suggest_with(ERA, json!("1960s"), AiConfidence::High, None, &[]);
    h
}

fn trust(h: &Harness, keys: &[&str]) {
    h.patch_settings(json!({"trusted_keys": keys}));
}

fn counts(h: &Harness) -> (usize, String) {
    let api: &dyn ResearchApi = h.service.as_ref();
    let overview = api.overview(Some(h.session_id)).unwrap();
    assert_eq!(overview.len(), 1);
    (
        api.status(h.session_id).unwrap().to_review,
        overview[0].state.clone(),
    )
}

#[test]
fn uci_c3a_trusted_rows_are_not_counted_to_review() {
    let h = three_suggestions();
    trust(&h, &[COUNTRY, WOOD]);
    assert_eq!(counts(&h), (1, "to_review".to_owned()));
}

#[test]
fn uci_c3b_all_trusted_leaves_nothing_to_review() {
    let h = three_suggestions();
    trust(&h, &[COUNTRY, WOOD, ERA]);
    let (to_review, state) = counts(&h);
    assert_eq!(to_review, 0);
    assert_ne!(state, "to_review");
}

#[test]
fn uci_c3c_turning_trust_off_lists_them_again() {
    let h = three_suggestions();
    trust(&h, &[COUNTRY, WOOD, ERA]);
    assert_eq!(counts(&h).0, 0);
    trust(&h, &[]);
    assert_eq!(counts(&h), (3, "to_review".to_owned()));
}

/// One `research_feedback` row of `key` on `item_id` with `action` at `at`.
fn check(h: &Harness, item_id: i64, key: &str, action: &str, at: i64) {
    h.query(|conn| {
        conn.execute(
            "INSERT INTO research_feedback (item_id, key, suggested_value, confidence, \
             final_value, action, at) VALUES (?1, ?2, '\"Denmark\"', 'low', NULL, ?3, ?4)",
            rusqlite::params![item_id, key, action, at],
        )
        .unwrap()
    });
}

fn record(key: &str, accepted_unchanged: u32, checked: u32) -> TrustRecord {
    TrustRecord {
        key: key.into(),
        accepted_unchanged,
        checked,
    }
}

#[test]
fn uci_c4a_the_record_counts_checks_and_not_trusted_acceptances() {
    let h = Harness::new();
    let actions = [
        ["accepted"; 6].as_slice(),
        &["edited"; 2],
        &["cleared"],
        &["kept_previous"],
        &["trusted"; 3],
    ]
    .concat();
    for (i, action) in actions.iter().enumerate() {
        check(&h, (i % 3) as i64 + 1, "country", action, i as i64 + 1);
    }
    assert_eq!(
        h.service.trust_records(&["country".to_owned()]).unwrap(),
        vec![record("country", 6, 10)]
    );
}

#[test]
fn uci_c4b_the_record_reads_the_latest_100_checks() {
    let h = Harness::new();
    for at in 1..=20 {
        check(&h, 1, "country", "accepted", at);
    }
    for at in 21..=120 {
        check(&h, 1, "country", "edited", at);
    }
    assert_eq!(
        h.service.trust_records(&["country".to_owned()]).unwrap(),
        vec![record("country", 0, 100)]
    );
}

#[test]
fn uci_c4c_a_field_never_checked_has_an_empty_record() {
    let h = Harness::new();
    assert_eq!(
        h.service.trust_records(&["wood".to_owned()]).unwrap(),
        vec![record("wood", 0, 0)]
    );
}
