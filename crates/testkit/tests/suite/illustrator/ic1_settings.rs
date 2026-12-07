use psm_infra::settings_file::Settings;
use psm_research::illustrate::ports::{
    E9_STYLE_INSTRUCTION, LEGACY_STYLE_INSTRUCTION, STYLE_INSTRUCTION,
};
use psm_research::illustrator::config::IllustratorSettings;
use psm_testkit::TestApp;
use serde_json::json;

#[test]
fn ic1_c5c_save_migrates_existing_defaults() {
    let mut a = TestApp::with_research().unwrap();
    // Seed a pre-E9 slot through the settings file.
    let mut disk = Settings::open(&a.app.paths).unwrap();
    disk.illustrator = Some(
        json!({"style":{"instruction":LEGACY_STYLE_INSTRUCTION},"models":{"style":{"model":"gpt-image-2","quality":"medium"}}}),
    );
    Settings::set(&a.app.paths, &disk).unwrap();
    a.settings_set(&json!({"illustrator":{"max_corrections":3}}))
        .unwrap();
    let slot = Settings::open(&a.app.paths).unwrap().illustrator.unwrap();
    assert_eq!(slot["defaults_version"], 3);
    assert_eq!(slot["max_corrections"], 3);
    assert_eq!(slot["style"]["instruction"], STYLE_INSTRUCTION);
    assert_eq!(slot["models"]["style"]["quality"], "low");
    let read = IllustratorSettings::from_slot(Some(&slot));
    assert_eq!(read.style.instruction, STYLE_INSTRUCTION);
    assert_eq!(read.models.style.quality, "low");
}
#[test]
fn ic1_c5d_explicit_medium_after_migration_stays() {
    let mut a = TestApp::with_research().unwrap();
    a.settings_set(&json!({"illustrator":{"max_corrections":3}}))
        .unwrap();
    a.settings_set(
        &json!({"illustrator":{"models":{"style":{"model":"gpt-image-2","quality":"medium"}}}}),
    )
    .unwrap();
    let slot = Settings::open(&a.app.paths).unwrap().illustrator.unwrap();
    assert_eq!(
        IllustratorSettings::from_slot(Some(&slot))
            .models
            .style
            .quality,
        "medium"
    );
}
#[test]
fn ic1_c5e_reset_reads_new_style() {
    let mut a = TestApp::with_research().unwrap();
    a.settings_set(&json!({"illustrator":{"style":{"instruction":"Edited","examples":["a1"]}}}))
        .unwrap();
    a.settings_set(&json!({"illustrator":{"style":{"examples":[]}}}))
        .unwrap();
    let slot = Settings::open(&a.app.paths).unwrap().illustrator.unwrap();
    assert_eq!(
        IllustratorSettings::from_slot(Some(&slot))
            .style
            .instruction,
        STYLE_INSTRUCTION
    );
}
#[test]
fn ic3_c2d_save_moves_e9_text_keeps_medium() {
    let mut a = TestApp::with_research().unwrap();
    let mut disk = Settings::open(&a.app.paths).unwrap();
    disk.illustrator = Some(json!({
        "defaults_version": 2,
        "style": {"instruction": E9_STYLE_INSTRUCTION},
        "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}
    }));
    Settings::set(&a.app.paths, &disk).unwrap();
    a.settings_set(&json!({"illustrator":{"max_corrections":3}}))
        .unwrap();
    let slot = Settings::open(&a.app.paths).unwrap().illustrator.unwrap();
    assert_eq!(slot["defaults_version"], 3);
    assert_eq!(slot["max_corrections"], 3);
    assert!(!slot.to_string().contains(E9_STYLE_INSTRUCTION));
    assert_eq!(slot["models"]["style"]["quality"], "medium");
    let read = IllustratorSettings::from_slot(Some(&slot));
    assert_eq!(read.style.instruction, STYLE_INSTRUCTION);
    assert_eq!(read.models.style.quality, "medium");
}
