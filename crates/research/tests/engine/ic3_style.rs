use psm_illustrate::ports::{E9_STYLE_INSTRUCTION, LEGACY_STYLE_INSTRUCTION, STYLE_INSTRUCTION};
use psm_research::illustrator::config::{IllustratorSettings, migrate_patch};
use serde_json::json;

#[test]
fn ic3_c2b_e9_text_follows_quality_stays() {
    let settings = IllustratorSettings::from_slot(Some(&json!({
        "defaults_version": 2,
        "style": {"instruction": format!("{E9_STYLE_INSTRUCTION}\n"), "examples": ["a1"]},
        "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}
    })));
    assert_eq!(settings.style.instruction, STYLE_INSTRUCTION);
    assert_eq!(settings.style.examples, ["a1"]);
    assert_eq!(settings.models.style.quality, "medium");
}

#[test]
fn ic3_c2c_own_text_and_version_3_stay_legacy_moves() {
    let own = IllustratorSettings::from_slot(Some(&json!({
        "defaults_version": 2,
        "style": {"instruction": "My own words"}
    })));
    assert_eq!(own.style.instruction, "My own words");
    let current = IllustratorSettings::from_slot(Some(&json!({
        "defaults_version": 3,
        "style": {"instruction": E9_STYLE_INSTRUCTION}
    })));
    assert_eq!(current.style.instruction, E9_STYLE_INSTRUCTION);
    let legacy = IllustratorSettings::from_slot(Some(&json!({
        "style": {"instruction": LEGACY_STYLE_INSTRUCTION},
        "models": {"style": {"quality": "medium"}}
    })));
    assert_eq!(legacy.style.instruction, STYLE_INSTRUCTION);
    assert_eq!(legacy.models.style.quality, "low");
}

#[test]
fn ic3_migrate_patch_version_2_slot() {
    let stored = json!({
        "defaults_version": 2,
        "style": {"instruction": E9_STYLE_INSTRUCTION, "examples": ["a1"]},
        "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}
    });
    let migrated = migrate_patch(Some(&stored), &json!({"max_corrections": 3}));
    assert_eq!(
        migrated,
        json!({
            "max_corrections": 3,
            "defaults_version": 3,
            "style": {"instruction": STYLE_INSTRUCTION, "examples": ["a1"]},
            "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}
        })
    );
    let current = json!({"defaults_version": 3, "style": {"instruction": E9_STYLE_INSTRUCTION}});
    let patch = json!({"max_corrections": 3});
    assert_eq!(migrate_patch(Some(&current), &patch), patch);
}
