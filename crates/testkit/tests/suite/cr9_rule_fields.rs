//! CR9·U1 — the properties a type's rules use (`master_plan_corrections.md` §5 RE2; book 10G §11
//! rule 4): row CR9·C1(a). Fixtures as CR8's `shop`, `table`, `rules`.
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        property_rule::TestKind,
        template::Template,
    },
    services::{
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use serde_json::json;

const SHOP: &str = "shopify";

fn app() -> TestApp {
    TestApp::with_camera().unwrap()
}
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
        Some(SHOP),
    )
}
fn def(key: &str, label: &str, kind: CoreType, choices: &[&str]) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type: kind,
        choices: choices.iter().map(|c| (*c).to_owned()).collect(),
        validations: if kind == CoreType::Dimension {
            json!({"units": ["CENTIMETERS", "MILLIMETERS"], "unit_names": {"cm": "CENTIMETERS", "mm": "MILLIMETERS"}})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}
fn shop(a: &TestApp) {
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![
                def("custom.extensions", "Extensions", CoreType::Integer, &[]),
                def(
                    "custom.table_shape",
                    "Shape",
                    CoreType::Choice,
                    &["Round", "Square", "Oval"],
                ),
                def("custom.quantity", "Quantity", CoreType::Integer, &[]),
                def("custom.width", "Width", CoreType::Dimension, &[]),
                def("custom.folding", "Folding", CoreType::Boolean, &[]),
                def("custom.notes", "Notes", CoreType::Textarea, &[]),
            ],
        )
        .unwrap();
}
/// "Table" with three shots.
fn table(a: &TestApp) -> Template {
    let s = templates(a);
    let t = s.create("Table").unwrap();
    for _ in 0..3 {
        s.container_add(t.id, None).unwrap();
    }
    s.get("Table").unwrap().unwrap()
}
fn cond(key: &str, test: TestKind, values: &[&str]) -> ConditionInput {
    ConditionInput {
        key: format!("custom.{key}"),
        test,
        values: values.iter().map(|v| (*v).to_owned()).collect(),
        unit: None,
    }
}

#[test]
fn cr9_c1a_rule_keys_distinct_in_rule_then_condition_order() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let s = rules(&a);
    let r1 = s.rule_add(t.id).unwrap().last().unwrap().id;
    s.rule_conditions_set(
        r1,
        vec![
            cond("extensions", TestKind::Is, &["2"]),
            cond("table_shape", TestKind::AnyOf, &["Round"]),
        ],
    )
    .unwrap();
    let r2 = s.rule_add(t.id).unwrap().last().unwrap().id;
    s.rule_conditions_set(
        r2,
        vec![
            cond("quantity", TestKind::Between, &["7", "12"]),
            cond("extensions", TestKind::Is, &["1"]),
        ],
    )
    .unwrap();

    let expected = vec![
        "custom.extensions".to_owned(),
        "custom.table_shape".to_owned(),
        "custom.quantity".to_owned(),
    ];
    assert_eq!(s.rule_keys("Table").unwrap(), expected);
    assert_eq!(s.rule_keys("table ").unwrap(), expected);
    assert_eq!(s.rule_keys("Chair").unwrap(), Vec::<String>::new());
}
