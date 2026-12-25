mod ds11_steps;
mod ds12_sequence;
mod mt1_run;
mod mt1_settings;
mod mt1_tape;
mod mt1_writes;
mod mt3_phone;
mod mt5_reekon;
mod mtc1_corrections;
mod mtc2_start_over;
mod ucf_drawings;
mod ucf_opens;
mod ucg_attend;
mod ucg_runtime;

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        property_rule::TestKind,
    },
    services::{
        dimension_guide::DimensionGuideService,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, tape::TestTape};
use serde_json::{Value as Json, json};

pub(super) fn definition(key: &str, label: &str, core_type: CoreType) -> Definition {
    Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: if key == "shape" {
            vec!["rectangular".into(), "round".into()]
        } else {
            vec![]
        },
        validations: if core_type == CoreType::Dimension {
            json!({"units":["cm"],"unit_lengths_dmm":{"cm":100}})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}

/// The plan's fixture: item type `table`, its form fields, and a guide Width, Depth, Height,
/// Extensions (field `extension_lengths`, guide label "Extensions"), in that order. No count
/// field yet (`counted` adds it), no template rule (`round_rule` adds one).
pub(super) fn table() -> (TestApp, TestTape, i64, i64) {
    table_in(TestApp::new().unwrap())
}

/// [`table`] on a given app (for example one with the fake shop).
pub(super) fn table_in(a: TestApp) -> (TestApp, TestTape, i64, i64) {
    let defs = [
        ("width", "Width", CoreType::Decimal),
        ("depth", "Depth", CoreType::Decimal),
        ("height", "Height", CoreType::Decimal),
        (
            "extension_lengths",
            "Extension lengths",
            CoreType::DecimalList,
        ),
        ("extensions", "Extension count", CoreType::Integer),
        ("legacy_size", "Legacy size", CoreType::Dimension),
        ("material", "Material", CoreType::Text),
        ("shape", "Shape", CoreType::Choice),
    ]
    .into_iter()
    .map(|(key, label, core_type)| definition(key, label, core_type))
    .collect::<Vec<_>>();
    a.attributes(Some("shopify"))
        .import_definitions("shopify", defs)
        .unwrap();
    let guide = DimensionGuideService::new(a.store());
    for key in ["width", "depth", "height", "extension_lengths"] {
        guide.dimension_add("table", key).unwrap();
    }
    let list = guide.get("table").unwrap().dimensions[3].clone();
    guide
        .dimension_update(list.id, Some("Extensions".into()), None, list.required)
        .unwrap();
    let (item, session) = a
        .items()
        .create_local("T-1", "Table", "table", None)
        .unwrap();
    a.store()
        .set_active_session_id(Some(session.session.id))
        .unwrap();
    let t = TestTape::start(&a);
    (a, t, session.session.id, item.id)
}

/// The list dimension's id (guide position 3).
pub(super) fn list_id(a: &TestApp) -> i64 {
    DimensionGuideService::new(a.store())
        .get("table")
        .unwrap()
        .dimensions[3]
        .id
}

/// Gives the list dimension its count field `extensions` (MC-MT9).
pub(super) fn counted(a: &TestApp) {
    DimensionGuideService::new(a.store())
        .dimension_count_field(list_id(a), Some("extensions"), Some("shopify"))
        .unwrap();
}

/// A template for `table` with one rule (a set) whose conditions are `shape` any of `round`,
/// then `material` any of `oak`; returns the set's id.
pub(super) fn round_rule(a: &TestApp) -> i64 {
    let dir = a.app.paths.root.join("templates");
    let templates = TemplatesService::new(a.store(), a.clock.as_ref(), &ImageOpsImpl, dir.clone());
    let template = templates.create("table").unwrap();
    let template = templates.container_add(template.id, None).unwrap();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        dir,
        Some("shopify"),
    );
    let set = rules.rule_add(template.id).unwrap()[0].id;
    rules
        .rule_conditions_set(
            set,
            vec![
                ConditionInput {
                    key: "shape".into(),
                    test: TestKind::AnyOf,
                    values: vec!["round".into()],
                    unit: None,
                },
                ConditionInput {
                    key: "material".into(),
                    test: TestKind::AnyOf,
                    values: vec!["oak".into()],
                    unit: None,
                },
            ],
        )
        .unwrap();
    set
}

/// Writes a value as the Mac form would (provenance human).
pub(super) fn put(a: &TestApp, item: i64, key: &str, value: Json) {
    a.attributes(Some("shopify"))
        .set_value(item, key, value, Provenance::Human)
        .unwrap();
}

/// The stored JSON of a live value of `key`, if any.
pub(super) fn stored(a: &TestApp, item: i64, key: &str) -> Option<Json> {
    a.attributes(Some("shopify"))
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == key && v.is_live())
        .and_then(|v| v.json())
}
