use psm_core::{Error, domain::attribute::Provenance};
use psm_testkit::{
    TestApp,
    fixtures::definitions::{INTEGRATION, shop_definitions},
};
use serde_json::json;

fn setup() -> (TestApp, i64, i64) {
    let app = TestApp::new().unwrap();
    app.attributes(Some(INTEGRATION))
        .import_definitions(INTEGRATION, shop_definitions())
        .unwrap();
    let (item, session) = app
        .items()
        .create_local("CR2-1", "Chair", "Chair", None)
        .unwrap();
    (app, item.id, session.session.id)
}
const KEY: &str = "shopify--discovery--product_search_boost.queries";
#[test]
fn cr2_c8a_keep_link_adds_to_stored_list_as_human() {
    let (app, item, _) = setup();
    let attrs = app.attributes(Some(INTEGRATION));
    attrs
        .set_value(item, KEY, json!(["https://b.se/q"]), Provenance::Human)
        .unwrap();
    let result = attrs.keep_link(item, KEY, "https://a.se/p").unwrap();
    assert_eq!(result.previous.as_deref(), Some(r#"["https://b.se/q"]"#));
    assert_eq!(
        result.outcome,
        Some(psm_core::mechanisms::source_link::Outcome::Added)
    );
    let row = attrs
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == KEY)
        .unwrap();
    assert_eq!(row.value, r#"["https://b.se/q","https://a.se/p"]"#);
    assert_eq!(row.provenance, Provenance::Human);
}
#[test]
fn cr2_c8b_one_undo_restores_prior_list() {
    let (app, item, session) = setup();
    psm_core::services::attributes::AttributesService::new(
        app.app.store.as_ref(),
        app.clock.as_ref(),
        Some(INTEGRATION),
    )
    .set_value(item, KEY, json!(["https://b.se/q"]), Provenance::Human)
    .unwrap();
    let attrs = app.attributes(Some(INTEGRATION));
    attrs.keep_link(item, KEY, "https://a.se/p").unwrap();
    app.history().undo(session).unwrap();
    let row = attrs
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == KEY)
        .unwrap();
    assert_eq!(row.value, r#"["https://b.se/q"]"#);
    assert!(app.history().undo(session).is_err());
    let row = attrs
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == KEY)
        .unwrap();
    assert_eq!(row.value, r#"["https://b.se/q"]"#);
}
#[test]
fn cr2_c8c_unavailable_keys_never_write() {
    let (app, item, _) = setup();
    let mut definitions = shop_definitions();
    definitions
        .iter_mut()
        .find(|d| d.key == "custom.link")
        .unwrap()
        .writable = false;
    app.attributes(Some(INTEGRATION))
        .import_definitions(INTEGRATION, definitions)
        .unwrap();
    let attrs = app.attributes(Some(INTEGRATION));
    for key in ["", "missing", "custom.country", "custom.link"] {
        assert!(matches!(
            attrs.keep_link(item, key, "https://a.se/p"),
            Err(Error::SourceLinkUnavailable)
        ));
    }
    assert!(attrs.values(item).unwrap().is_empty());
}
