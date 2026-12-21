//! CR11·U1 — all fields and "is any of" for every kind (book 10G §12 rule 5; `master_plan_corrections.md`
//! §5 PR1–PR4, PR6 amended v7, RE1 amended v7): rows CR11·C5–C7. Fixtures copy
//! `cr10_set_orders.rs`: `table` (A "Front", B "Side" Square zoom 30, C "Detail"), `r2` (the set
//! "Extensions is 2"); `shop` imports CR8's six definitions plus `custom.photos` "Photos" (a photo
//! list).
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        composition::Shape,
        property_rule::{ConditionState, TestKind},
        template::{FramePosition, Presets, RuleView, Template, TemplateView},
    },
    ports::clock::Clock,
    services::{
        template_placement,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use serde_json::{Value, json};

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
/// CR8's six definitions plus `custom.photos` (a photo list).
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
                def("custom.photos", "Photos", CoreType::MediaList, &[]),
            ],
        )
        .unwrap();
}
fn presets(split: bool, shape: Option<Shape>, zoom: u8) -> Presets {
    Presets {
        split,
        shape,
        zoom,
        frame_position: FramePosition::CENTRE,
        look: None,
        cleanup: None,
    }
}
fn table(a: &TestApp) -> Template {
    let s = templates(a);
    let t = s.create("Table").unwrap();
    for _ in 0..3 {
        s.container_add(t.id, None).unwrap();
    }
    let t = s.get("Table").unwrap().unwrap();
    for (c, name) in t.containers.iter().zip(["Front", "Side", "Detail"]) {
        s.container_label_set(c.id, name, "").unwrap();
    }
    s.container_presets_set(t.containers[1].id, presets(false, Some(Shape::Square), 30))
        .unwrap()
}
/// A condition on the full definition key `key`.
fn on(key: &str, test: TestKind, values: &[&str], unit: Option<&str>) -> ConditionInput {
    ConditionInput {
        key: key.into(),
        test,
        values: values.iter().map(|v| (*v).to_owned()).collect(),
        unit: unit.map(str::to_owned),
    }
}
fn cond(key: &str, test: TestKind, values: &[&str], unit: Option<&str>) -> ConditionInput {
    on(&format!("custom.{key}"), test, values, unit)
}
/// A set on `t` with `conditions` and nothing else; its id.
fn rule(a: &TestApp, t: &Template, conditions: Vec<ConditionInput>) -> i64 {
    let r = rules(a).rule_add(t.id).unwrap().last().unwrap().id;
    rules(a).rule_conditions_set(r, conditions).unwrap();
    r
}
/// The set "Extensions is 2".
fn r2(a: &TestApp, t: &Template) -> i64 {
    rule(a, t, vec![cond("extensions", TestKind::Is, &["2"], None)])
}
fn set_view(views: Vec<RuleView>, r: i64) -> RuleView {
    views.into_iter().find(|v| v.id == r).unwrap()
}
/// A new item titled `title` of type Table and its active session: (item, session).
fn session(a: &TestApp, sku: &str, title: &str) -> (i64, i64) {
    let (item, opened) = a.items().create_local(sku, title, "Table", None).unwrap();
    a.sessions().activate(opened.session.id).unwrap();
    (item.id, opened.session.id)
}
fn value(a: &TestApp, item: i64, key: &str, json: Value) {
    a.attributes(Some(SHOP))
        .set_value(item, key, json, Provenance::Human)
        .unwrap();
}
fn view(a: &TestApp, s: i64) -> TemplateView {
    template_placement::session_view_with_current(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        a.clock.now_ms(),
        s,
    )
    .unwrap()
}

#[test]
fn cr11_c5a_the_title_chooses_a_set_from_the_item_itself() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let r = rule(
        &a,
        &t,
        vec![on("product.title", TestKind::AnyOf, &["Oak table"], None)],
    );
    assert_eq!(
        set_view(rules(&a).rules(t.id).unwrap(), r).display_name,
        "Title is Oak table"
    );
    let (_, oak) = session(&a, "T-1", "oak  table");
    assert_eq!(
        view(&a, oak).rule_name.as_deref(),
        Some("Title is Oak table")
    );
    let (_, pine) = session(&a, "T-2", "Pine table");
    assert_eq!(view(&a, pine).rule_name, None);
}

#[test]
fn cr11_c5b_built_in_rows_choose_a_set() {
    let a = app();
    shop(&a);
    let t = table(&a);
    rule(
        &a,
        &t,
        vec![on("product.tags", TestKind::AnyOf, &["Vintage"], None)],
    );
    rule(
        &a,
        &t,
        vec![on("local.restoration", TestKind::AnyOf, &["Oiled"], None)],
    );
    let (item_a, session_a) = session(&a, "A-1", "Chair A");
    value(&a, item_a, "product.tags", json!(["vintage"]));
    let (item_b, session_b) = session(&a, "B-1", "Chair B");
    value(&a, item_b, "local.restoration", json!(["Oiled"]));
    assert_eq!(
        view(&a, session_a).rule_name.as_deref(),
        Some("Tags is Vintage")
    );
    assert_eq!(
        view(&a, session_b).rule_name.as_deref(),
        Some("Restoration done is Oiled")
    );
}

#[test]
fn cr11_c5c_a_long_text_shop_field_chooses_a_set() {
    let a = app();
    shop(&a);
    let t = table(&a);
    rule(
        &a,
        &t,
        vec![cond("notes", TestKind::AnyOf, &["chipped"], None)],
    );
    let (item, s) = session(&a, "N-1", "Notes table");
    value(&a, item, "custom.notes", json!("Chipped"));
    assert_eq!(view(&a, s).rule_name.as_deref(), Some("Notes is chipped"));
}

#[test]
fn cr11_c6a_rule_fields_are_every_form_field_but_photo_lists() {
    let a = app();
    shop(&a);
    let keys: Vec<String> = rules(&a)
        .rule_fields("Table")
        .unwrap()
        .into_iter()
        .map(|d| d.key)
        .collect();
    assert_eq!(
        keys,
        vec![
            "product.title",
            "product.description",
            "product.tags",
            "product.seo_title",
            "product.seo_description",
            "custom.extensions",
            "custom.table_shape",
            "custom.quantity",
            "custom.width",
            "custom.folding",
            "custom.notes",
            "local.restoration",
            // UCh: "Notes for the publisher" is a form field too (re-derived).
            "local.writer_note",
        ]
    );
}

#[test]
fn cr11_c7a_a_made_up_choice_value_is_stored() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let r = r2(&a, &t);
    let views = rules(&a)
        .rule_conditions_set(
            r,
            vec![cond(
                "table_shape",
                TestKind::AnyOf,
                &["Round", "Hexagon"],
                None,
            )],
        )
        .unwrap();
    let view = set_view(views, r);
    let shape = &view.conditions[0];
    assert_eq!(shape.condition.values, vec!["Round", "Hexagon"]);
    assert_eq!(shape.stale_values, vec!["Hexagon"]);
    assert_eq!(shape.state, ConditionState::Ready);
}

#[test]
fn cr11_c7b_a_comma_is_the_decimal_sign() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let r = r2(&a, &t);
    let views = rules(&a)
        .rule_conditions_set(
            r,
            vec![cond(
                "width",
                TestKind::AtLeast,
                &["120,5"],
                Some("CENTIMETERS"),
            )],
        )
        .unwrap();
    assert_eq!(
        set_view(views, r).conditions[0].condition.values,
        vec!["120.5"]
    );
    let views = rules(&a)
        .rule_conditions_set(
            r,
            vec![cond("extensions", TestKind::AnyOf, &["1", "2,0"], None)],
        )
        .unwrap();
    assert_eq!(
        set_view(views, r).conditions[0].condition.values,
        vec!["1", "2"]
    );
}

#[test]
fn cr11_c7c_what_is_still_refused() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let r = r2(&a, &t);
    let before = rules(&a).rules(t.id).unwrap();
    let cases = [
        (
            cond("extensions", TestKind::Is, &["two"], None),
            "not a number",
        ),
        (
            cond("folding", TestKind::AnyOf, &["maybe"], None),
            "not yes or no",
        ),
        (
            cond("photos", TestKind::AnyOf, &["x"], None),
            "not a property of Table",
        ),
        // CR19 NC2, NC3 (declared change): a choice now takes `is` (compared as a number), so a
        // non-number is refused as one; a test a choice still does not take is refused as before.
        (
            cond("table_shape", TestKind::Is, &["Round"], None),
            "not a number",
        ),
        (
            cond("table_shape", TestKind::Yes, &[], None),
            "the condition does not fit the property",
        ),
        (
            cond("width", TestKind::AtLeast, &["120"], Some("FEET")),
            "not one of the property's units",
        ),
    ];
    for (input, message) in cases {
        match rules(&a).rule_conditions_set(r, vec![input]) {
            Err(Error::InvalidValue(got)) => assert_eq!(got, message),
            other => panic!("{message}: {other:?}"),
        }
        assert_eq!(rules(&a).rules(t.id).unwrap(), before, "{message}");
    }
}

#[test]
fn cr11_c7d_typed_texts_are_trimmed_and_deduplicated() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let r = r2(&a, &t);
    let views = rules(&a)
        .rule_conditions_set(
            r,
            vec![cond(
                "notes",
                TestKind::AnyOf,
                &[" Chipped ", "chipped", ""],
                None,
            )],
        )
        .unwrap();
    assert_eq!(
        set_view(views, r).conditions[0].condition.values,
        vec!["Chipped"]
    );
}
