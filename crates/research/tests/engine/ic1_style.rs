use psm_illustrate::ports::{STYLE_INSTRUCTION, style_prompt};
use psm_research::illustrator::config::{IllustratorSettings, migrate_patch};
use serde_json::json;

#[test]
fn ic1_c4b_defaults_are_low_and_house_style() {
    let settings = IllustratorSettings::default();
    assert_eq!(settings.models.style.quality, "low");
    assert_eq!(settings.style.instruction, STYLE_INSTRUCTION);
    assert_eq!(settings.models.style.model, "gpt-image-2");
    assert_eq!(settings.models.check.effort, "low");
}
#[test]
fn ic1_c4c_default_reaches_style_call() {
    let s = crate::id2_runs::ill();
    s.styled(1, "sideboard_front");
    s.draw();
    let requests = s.h.ill.image.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].input["quality"], "low");
    assert_eq!(
        requests[0].input["prompt"],
        style_prompt(STYLE_INSTRUCTION, None)
    );
}
#[test]
fn ic1_c5a_legacy_values_migrate_on_read() {
    let old = psm_illustrate::ports::LEGACY_STYLE_INSTRUCTION;
    let settings = IllustratorSettings::from_slot(Some(
        &json!({"style":{"instruction":format!("{old}\n"),"examples":["a1"]},
        "models":{"style":{"model":"gpt-image-2","quality":"medium"},"check":{"model":"gpt-6.1-terra","effort":"medium"}}}),
    ));
    assert_eq!(settings.style.instruction, STYLE_INSTRUCTION);
    assert_eq!(settings.style.examples, ["a1"]);
    assert_eq!(settings.models.style.quality, "low");
    assert_eq!(settings.models.check.effort, "medium");
}
#[test]
fn ic1_c5b_custom_and_versioned_values_stay() {
    let old = psm_illustrate::ports::LEGACY_STYLE_INSTRUCTION;
    let custom = IllustratorSettings::from_slot(Some(
        &json!({"style":{"instruction":"My own words"},"models":{"style":{"quality":"high"}}}),
    ));
    assert_eq!(custom.style.instruction, "My own words");
    assert_eq!(custom.models.style.quality, "high");
    let versioned = IllustratorSettings::from_slot(Some(
        &json!({"defaults_version":2,"style":{"instruction":old},"models":{"style":{"quality":"medium"}}}),
    ));
    assert_eq!(versioned.style.instruction, old);
    assert_eq!(versioned.models.style.quality, "medium");
}
#[test]
fn migrate_patch_preserves_old_fields_then_respects_new_choice() {
    let stored = json!({"style":{"instruction":psm_illustrate::ports::LEGACY_STYLE_INSTRUCTION},"models":{"style":{"quality":"medium"}}});
    let migrated = migrate_patch(Some(&stored), &json!({"max_corrections":3}));
    assert_eq!(migrated["style"]["instruction"], STYLE_INSTRUCTION);
    assert_eq!(migrated["models"]["style"]["quality"], "low");
    assert_eq!(migrated["defaults_version"], 2);
    let chosen = migrate_patch(
        Some(&stored),
        &json!({"models":{"style":{"quality":"medium"}}}),
    );
    assert_eq!(chosen["models"]["style"]["quality"], "medium");
}
