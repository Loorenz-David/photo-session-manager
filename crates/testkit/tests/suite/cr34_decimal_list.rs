//! CR34·U1 — the `decimal_list` core type (book `08D` §19 rule 3; `master_plan_corrections.md` §5 LC1,
//! LC2): rows CR34·C3(a)–(b), C5(f), C6(a)–(c); CR34·U5 adds C25(a). The shop's shapes are the ones the
//! orchestrator read on 2026-12-09 (plan "How to work this plan", rule 17): `measurements.extensions`
//! is `list.number_decimal` with `[{"name":"min","value":"0.0"}]` and `PUBLIC_READ_WRITE`.
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Form, FormField, Provenance},
        property_rule::TestKind,
        template::TemplateView,
    },
    ports::clock::Clock,
    services::{
        template_placement,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::commerce::shopify::{PollConfig, ShopifyAdapter, ShopifyConfig};
use psm_testkit::{
    TestApp, clock::ManualClock, fake_transport::FakeTransport, fixtures::shopify::fixture,
};
use serde_json::{Value as Json, json};
use std::sync::Arc;

const SHOP: &str = "shopify";
const EXTENSIONS: &str = "measurements.extensions";
const WIDTH: &str = "measurements.width";
const TOKEN_URL: &str = "https://example.myshopify.com/admin/oauth/access_token";

/// The extensions definition as the shop returns it (rule 17).
fn extensions_node() -> Json {
    json!({
        "access": {"admin": "PUBLIC_READ_WRITE"},
        "description": null,
        "id": "gid://shopify/MetafieldDefinition/900000000001",
        "key": "extensions",
        "name": "Extensions",
        "namespace": "measurements",
        "type": {"name": "list.number_decimal"},
        "validations": [{"name": "min", "value": "0.0"}]
    })
}

/// The width definition as the shop returns it (rule 17).
fn width_node() -> Json {
    json!({
        "access": {"admin": "PUBLIC_READ_WRITE"},
        "description": null,
        "id": "gid://shopify/MetafieldDefinition/900000000002",
        "key": "width",
        "name": "Width",
        "namespace": "measurements",
        "type": {"name": "number_decimal"},
        "validations": [{"name": "min", "value": "0.0"}]
    })
}

/// A `TestApp` whose shop schema was refreshed through the real adapter over fake HTTP: the
/// captured definitions pages, the first one holding the extensions and width definitions too.
fn refreshed() -> (TestApp, Vec<Definition>) {
    let a = TestApp::new().unwrap();
    let fake = Arc::new(FakeTransport::new());
    let mut token = fixture("sv0_token").reply();
    token.body["access_token"] = json!("T1-psm-access-token");
    fake.on_form_always(TOKEN_URL, token);
    let adapter = ShopifyAdapter::new(
        ShopifyConfig {
            shop_domain: "example.myshopify.com".into(),
            api_version: "2026-10".into(),
            client_id: "psm-test-client-id".into(),
            client_secret: "SECRET-XYZ".into(),
            condition_photos_key: "custom.damage_report".into(),
        },
        fake.clone(),
        Arc::new(ManualClock::new(1_000_000)),
        PollConfig {
            interval_ms: 0,
            attempts: 5,
            retries: 3,
            retry_wait_ms: 0,
        },
    );
    let mut first = fixture("sv1_definitions_p1");
    let nodes = first.body["data"]["metafieldDefinitions"]["nodes"]
        .as_array_mut()
        .unwrap();
    nodes.push(extensions_node());
    nodes.push(width_node());
    fake.replay(&first);
    fake.replay(&fixture("sv1_definitions_p2"));
    a.attributes(Some(SHOP)).refresh_schema(&adapter).unwrap();
    let stored = a.attributes(Some(SHOP)).definitions(Some(SHOP)).unwrap();
    (a, stored)
}

fn stored<'a>(definitions: &'a [Definition], key: &str) -> &'a Definition {
    definitions
        .iter()
        .find(|d| d.key == key)
        .unwrap_or_else(|| panic!("no stored definition {key}"))
}

#[test]
fn cr34_c3a_the_refresh_stores_the_list_as_an_editable_decimal_list() {
    let (_a, definitions) = refreshed();
    let d = stored(&definitions, EXTENSIONS);
    assert_eq!(
        (d.core_type, d.writable, &d.validations, d.group),
        (
            CoreType::DecimalList,
            true,
            &json!({"min": "0"}),
            AttributeGroup::Details
        )
    );
}

#[test]
fn cr34_c3b_a_single_decimal_keeps_no_validations() {
    let (_a, definitions) = refreshed();
    let d = stored(&definitions, WIDTH);
    assert_eq!(
        (d.core_type, d.writable, &d.validations),
        (CoreType::Decimal, true, &json!({}))
    );
}

// ---------------------------------------------------------------------------------------------
// C5(f), C6: the list at the services

fn def(key: &str, label: &str, kind: CoreType, validations: Json) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type: kind,
        choices: vec![],
        validations,
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}

/// A `TestApp` (with the camera, for the session's template view) with the shop's width and
/// extensions definitions.
fn app() -> TestApp {
    let a = TestApp::with_camera().unwrap();
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![
                def(WIDTH, "Width", CoreType::Decimal, json!({})),
                def(
                    EXTENSIONS,
                    "Extensions",
                    CoreType::DecimalList,
                    json!({"min": "0"}),
                ),
            ],
        )
        .unwrap();
    a
}

fn item(a: &TestApp, sku: &str) -> (i64, i64) {
    let (item, opened) = a.items().create_local(sku, sku, "Tables", None).unwrap();
    (item.id, opened.session.id)
}

fn set(a: &TestApp, item: i64, value: Json) {
    a.attributes(Some(SHOP))
        .set_value(item, EXTENSIONS, value, Provenance::Human)
        .unwrap();
}

fn field<'a>(form: &'a Form, key: &str) -> &'a FormField {
    form.groups
        .iter()
        .flat_map(|g| g.fields.iter())
        .find(|f| f.definition.key == key)
        .unwrap_or_else(|| panic!("no form field {key}"))
}

fn stored_value(a: &TestApp, item: i64) -> (String, bool) {
    let form = a.attributes(Some(SHOP)).form_get(item).unwrap();
    let v = field(&form, EXTENSIONS)
        .value
        .clone()
        .expect("a stored extensions value");
    (v.value, v.valid)
}

#[test]
fn cr34_c6a_a_list_is_stored_canonical_and_valid() {
    let a = app();
    let (i, _) = item(&a, "C6A");
    set(&a, i, json!(["42", "42", "50"]));
    assert_eq!(
        stored_value(&a, i),
        (r#"["42","42","50"]"#.to_owned(), true)
    );
}

#[test]
fn cr34_c6b_an_entry_below_the_minimum_is_stored_verbatim_invalid() {
    let a = app();
    let (i, _) = item(&a, "C6B");
    set(&a, i, json!(["-5"]));
    assert_eq!(stored_value(&a, i), (r#"["-5"]"#.to_owned(), false));
}

#[test]
fn cr34_c6c_a_list_takes_no_default_and_no_saved_value() {
    let a = app();
    let refused = a
        .attributes(Some(SHOP))
        .saved_value_add("Tables", EXTENSIONS, json!(["50"]));
    assert!(
        matches!(refused, Err(Error::InvalidValue(_))),
        "{refused:?}"
    );
    let (i, _) = item(&a, "C6C");
    let form = a.attributes(Some(SHOP)).form_get(i).unwrap();
    let f = field(&form, EXTENSIONS);
    assert_eq!((&f.default, f.saved.len()), (&None, 0));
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
fn cr34_c5f_a_set_on_a_list_applies_while_any_entry_passes() {
    let a = app();
    let s = templates(&a);
    let t = s.create("Tables").unwrap();
    s.container_add(t.id, None).unwrap();
    let set_id = rules(&a).rule_add(t.id).unwrap().last().unwrap().id;
    let saved = rules(&a).rule_conditions_set(
        set_id,
        vec![ConditionInput {
            key: EXTENSIONS.into(),
            test: TestKind::GreaterThan,
            values: vec!["45".into()],
            unit: None,
        }],
    );
    assert!(saved.is_ok(), "{saved:?}");
    let (i, session) = item(&a, "C5F");
    set(&a, i, json!(["42", "50"]));
    assert_eq!(view(&a, session).rule_id, Some(set_id));
    set(&a, i, json!(["42"]));
    assert_eq!(view(&a, session).rule_id, None);
}

#[test]
fn cr34_c25a_the_phone_sees_the_list_field_with_its_entries() {
    let a = app();
    let s = templates(&a);
    let t = s.create("Tables").unwrap();
    s.container_add(t.id, None).unwrap();
    let set_id = rules(&a).rule_add(t.id).unwrap().last().unwrap().id;
    rules(&a)
        .rule_conditions_set(
            set_id,
            vec![ConditionInput {
                key: EXTENSIONS.into(),
                test: TestKind::GreaterThan,
                values: vec!["45".into()],
                unit: None,
            }],
        )
        .unwrap();
    let (i, session) = item(&a, "C25A");
    set(&a, i, json!(["42", "50"]));
    let mut h = a.app.handles();
    h.settings.integration = Some(json!({"kind": SHOP}));
    let fields = psm_integrations::session_actions::fields(&h, session).unwrap();
    let f = fields
        .fields
        .iter()
        .find(|f| f.key == EXTENSIONS)
        .expect("the extensions field on the phone");
    assert_eq!(
        (f.kind.as_str(), &f.value, f.unit.as_deref()),
        ("decimal_list", &Some(json!(["42", "50"])), None)
    );
}
