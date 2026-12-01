//! CR17·U1–U2 — the shop's values at pick and their precedence, and barcode search
//! (`master_plan_corrections.md` §5 SH1–SH3, SH5, PR2 v9; book 09 amendment 2026-12-01): rows
//! CR17·C1–C3, C5. `EXT` is the shop field of CR8's tests ("Extensions", a number field); the
//! product `P` (SKU "T-100", barcode "7350000000017", type "Tables") holds `EXT` = 2. Boundaries:
//! `item_pick::{adopt, refresh}`, `read_integration_values`, the stored rows, the session's view
//! and the log lines.
use psm_core::{
    domain::{
        attribute::{
            AiConfidence, AiPrior, AiStatus, AttributeGroup, CoreType, Definition, Provenance,
            Value,
        },
        property_rule::TestKind,
    },
    services::{
        attributes::{AttributesService, RemoteRead},
        template_placement,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::item_pick;
use psm_testkit::TestApp;
use serde_json::json;
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

const SHOP: &str = "shopify";
const EXT: &str = "custom.extensions";
const SKU: &str = "T-100";
const BARCODE: &str = "7350000000017";

fn app() -> TestApp {
    let a = TestApp::with_fake_shop().unwrap();
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![Definition {
                integration: SHOP.into(),
                key: EXT.into(),
                label: "Extensions".into(),
                core_type: CoreType::Integer,
                choices: vec![],
                validations: json!({}),
                group: AttributeGroup::Details,
                description: None,
                writable: true,
            }],
        )
        .unwrap();
    a
}

fn service(a: &TestApp) -> AttributesService<'_> {
    AttributesService::new(a.store(), a.clock.as_ref(), Some(SHOP))
}

/// `P` in the fake shop with `EXT` = `ext` (`None`: the product leaves it empty).
fn product(a: &TestApp, ext: Option<i64>) -> String {
    let id = a.fake_shop().add_product(SKU, "Oak table", Some(BARCODE));
    let mut shop = a.fake_shop().state.lock().unwrap();
    shop.products
        .iter_mut()
        .find(|p| p.external_id == id)
        .unwrap()
        .item_type = Some("Tables".into());
    shop.values.insert(
        id.clone(),
        ext.map(|n| vec![(EXT.to_owned(), json!(n))])
            .unwrap_or_default(),
    );
    id
}

fn set_shop_ext(a: &TestApp, id: &str, n: i64) {
    a.fake_shop()
        .state
        .lock()
        .unwrap()
        .values
        .insert(id.into(), vec![(EXT.to_owned(), json!(n))]);
}

fn row(a: &TestApp, item: i64, key: &str) -> Option<Value> {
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
    out
}

fn put(a: &TestApp, value: &Value) {
    a.store()
        .transaction(&mut |tx| tx.put_attribute_value(value))
        .unwrap();
}

fn stored(item: i64, value: &str, provenance: Provenance) -> Value {
    Value {
        item_id: item,
        key: EXT.into(),
        value: value.into(),
        valid: true,
        provenance,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        ai_evidence: None,
        updated_at: 0,
    }
}

fn ai(item: i64, value: &str, status: AiStatus, prior: Option<(&str, Provenance)>) -> Value {
    Value {
        ai_confidence: Some(AiConfidence::Medium),
        ai_status: Some(status),
        ai_reason: Some("seen on a dealer's page".into()),
        ai_prior: prior.map(|(value, provenance)| AiPrior {
            value: value.into(),
            valid: true,
            provenance,
            review: None,
        }),
        ..stored(item, value, Provenance::Ai)
    }
}

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// Runs `f` with the log lines it writes collected (P70's thread-scoped capture).
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    (value, text)
}
fn lines<'t>(text: &'t str, needle: &str) -> Vec<&'t str> {
    text.lines().filter(|l| l.contains(needle)).collect()
}

/// The app's handles with the settings naming the connected shop, as the app's settings do
/// when a shop is configured (`with_fake_shop` writes no integration block).
fn handles(a: &TestApp) -> psm_integrations::AppHandles {
    let mut h = a.app.handles();
    h.settings.integration = Some(json!({"kind": SHOP}));
    h
}

/// An item already linked to `P` (adopted while the product's `EXT` was `ext`); its id.
fn picked(a: &TestApp, id: &str) -> i64 {
    item_pick::adopt(&handles(a), id).unwrap().id
}

/// An item linked to `P` with no shop read yet (the stored rows are what the test puts).
fn linked(a: &TestApp, id: &str) -> i64 {
    a.items()
        .with_commerce(Some(a.fake_shop()))
        .adopt(id)
        .unwrap()
        .id
}

/// SH2 for one stored row: the row after a read of `P` with `EXT` = 2.
fn after_read(stored_row: Option<fn(i64) -> Value>) -> Option<Value> {
    let a = app();
    let id = product(&a, Some(2));
    let item = linked(&a, &id);
    if let Some(make) = stored_row {
        put(&a, &make(item));
    }
    let read = service(&a)
        .read_integration_values(Some(a.fake_shop()), item)
        .unwrap();
    assert_eq!(read, RemoteRead::Read);
    row(&a, item, EXT)
}

/// The Tables template with one shot and the set "Extensions is 2" (CR8's rule fixture).
fn tables_with_set(a: &TestApp) {
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create("Tables").unwrap();
    templates.container_add(t.id, None).unwrap();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some(SHOP),
    );
    let r = rules.rule_add(t.id).unwrap().last().unwrap().id;
    rules
        .rule_conditions_set(
            r,
            vec![ConditionInput {
                key: EXT.into(),
                test: TestKind::Is,
                values: vec!["2".into()],
                unit: None,
            }],
        )
        .unwrap();
}

fn rule_name(a: &TestApp, session: i64) -> Option<String> {
    template_placement::session_view(a.store(), session)
        .unwrap()
        .rule_name
}

#[test]
fn cr17_c1a_a_pick_reads_the_products_values() {
    let a = app();
    let id = product(&a, Some(2));
    let (item, text) = logged(|| picked(&a, &id));
    let ext = row(&a, item, EXT).unwrap();
    assert_eq!(
        (ext.json(), ext.provenance),
        (Some(json!(2)), Provenance::Integration)
    );
    let read = lines(&text, "item.shop_read");
    assert_eq!(read.len(), 1, "{text}");
    assert!(
        read[0].contains("item.shop_read item=T-100 outcome=read ms="),
        "{text}"
    );
    assert!(a.fake_shop().mutation_ops().is_empty());
}

#[test]
fn cr17_c1b_a_failed_read_does_not_hold_the_pick() {
    let a = app();
    let id = product(&a, Some(2));
    a.fake_shop().fail_before_effect("product_values");
    let (picked, text) = logged(|| item_pick::adopt(&handles(&a), &id));
    let item = picked.expect("the pick fails with the read").id;
    assert_eq!(a.store().item(item).unwrap().sku, SKU);
    assert_eq!(
        a.store()
            .item_link(item, SHOP)
            .unwrap()
            .map(|l| l.external_id),
        Some(id)
    );
    assert_eq!(row(&a, item, EXT), None);
    let read = lines(&text, "item.shop_read");
    assert_eq!(read.len(), 1, "{text}");
    assert!(
        read[0].contains("item.shop_read item=T-100 outcome=failed ms="),
        "{text}"
    );
    assert!(read[0].contains("reason="), "{text}");
}

#[test]
fn cr17_c1c_an_item_already_linked_reads_the_value_again() {
    let a = app();
    let id = product(&a, None);
    let item = picked(&a, &id);
    assert_eq!(row(&a, item, EXT), None);
    set_shop_ext(&a, &id, 3);
    item_pick::refresh(&handles(&a), item).unwrap();
    let ext = row(&a, item, EXT).unwrap();
    assert_eq!(
        (ext.json(), ext.provenance),
        (Some(json!(3)), Provenance::Integration)
    );
}

#[test]
fn cr17_c1d_the_set_is_chosen_from_the_shops_value() {
    let a = app();
    tables_with_set(&a);
    let id = product(&a, Some(2));
    let item = picked(&a, &id);
    let session = a.sessions().create(item).unwrap().session.id;
    assert_eq!(rule_name(&a, session).as_deref(), Some("Extensions is 2"));
}

#[test]
fn cr17_c2a_no_row_takes_the_shops_value() {
    let ext = after_read(None).unwrap();
    assert_eq!(
        (ext.json(), ext.provenance, ext.ai_status),
        (Some(json!(2)), Provenance::Integration, None)
    );
}

#[test]
fn cr17_c2b_a_default_is_replaced() {
    let ext = after_read(Some(|item| stored(item, "1", Provenance::Default))).unwrap();
    assert_eq!(
        (ext.json(), ext.provenance),
        (Some(json!(2)), Provenance::Integration)
    );
}

#[test]
fn cr17_c2c_an_earlier_read_is_replaced() {
    let ext = after_read(Some(|item| stored(item, "1", Provenance::Integration))).unwrap();
    assert_eq!(
        (ext.json(), ext.provenance),
        (Some(json!(2)), Provenance::Integration)
    );
}

#[test]
fn cr17_c2d_the_persons_value_stays() {
    let ext = after_read(Some(|item| stored(item, "4", Provenance::Human))).unwrap();
    assert_eq!(ext, stored(ext.item_id, "4", Provenance::Human));
}

#[test]
fn cr17_c2e_a_cleared_row_stays() {
    let ext = after_read(Some(|item| ai(item, "4", AiStatus::Cleared, None))).unwrap();
    assert_eq!(ext, ai(ext.item_id, "4", AiStatus::Cleared, None));
}

#[test]
fn cr17_c2f_an_accepted_proposal_stays() {
    let ext = after_read(Some(|item| ai(item, "4", AiStatus::Accepted, None))).unwrap();
    assert_eq!(ext, ai(ext.item_id, "4", AiStatus::Accepted, None));
}

#[test]
fn cr17_c2g_an_open_proposal_takes_the_shops_value_as_its_before() {
    let ext = after_read(Some(|item| {
        ai(
            item,
            "4",
            AiStatus::Suggested,
            Some(("1", Provenance::Integration)),
        )
    }))
    .unwrap();
    assert_eq!(
        (ext.json(), ext.provenance, ext.ai_status),
        (Some(json!(4)), Provenance::Ai, Some(AiStatus::Suggested))
    );
    assert_eq!(
        ext.ai_prior,
        Some(AiPrior {
            value: "2".into(),
            valid: true,
            provenance: Provenance::Integration,
            review: None,
        })
    );
}

#[test]
fn cr17_c2h_an_open_proposal_over_the_persons_value_stays() {
    let ext = after_read(Some(|item| {
        ai(
            item,
            "4",
            AiStatus::Suggested,
            Some(("5", Provenance::Human)),
        )
    }))
    .unwrap();
    assert_eq!(
        ext,
        ai(
            ext.item_id,
            "4",
            AiStatus::Suggested,
            Some(("5", Provenance::Human))
        )
    );
}

#[test]
fn cr17_c3a_set_conditions_see_the_proposals_before() {
    let a = app();
    tables_with_set(&a);
    let id = product(&a, Some(2));
    let item = linked(&a, &id);
    put(
        &a,
        &ai(
            item,
            "4",
            AiStatus::Suggested,
            Some(("1", Provenance::Integration)),
        ),
    );
    service(&a)
        .read_integration_values(Some(a.fake_shop()), item)
        .unwrap();
    assert_eq!(row(&a, item, EXT).unwrap().ai_prior.unwrap().value, "2");
    let session = a.sessions().create(item).unwrap().session.id;
    assert_eq!(rule_name(&a, session).as_deref(), Some("Extensions is 2"));
    service(&a).accept(item, EXT).unwrap();
    assert_eq!(rule_name(&a, session), None);
}

#[test]
fn cr17_c5a_local_search_finds_an_item_by_its_barcode() {
    let a = app();
    let (with, _) = a
        .items()
        .create_local("T-101", "Oak table", "Tables", Some(BARCODE))
        .unwrap();
    let (without, _) = a
        .items()
        .create_local("T-102", "Pine table", "Tables", Some("4006381333931"))
        .unwrap();
    for query in [BARCODE, "73500"] {
        let ids: Vec<i64> = a
            .items()
            .search_local(query)
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect();
        assert_eq!(ids, vec![with.id], "{query}");
        assert!(!ids.contains(&without.id));
    }
}
