//! ID2·U2: the `illustrator` slot and the drawings field key, saved through the App.
use psm_infra::settings_file::Settings;
use psm_testkit::TestApp;
use serde_json::json;
use std::sync::Arc;

fn research_handle(a: &TestApp) -> *const () {
    Arc::as_ptr(a.app.handles().research.as_ref().expect("research engine")) as *const ()
}

#[test]
fn id2_c7c_illustrator_slot_is_patched_field_by_field_without_a_rebuild() {
    let mut a = TestApp::with_research().unwrap();
    let before = research_handle(&a);
    a.settings_set(&json!({"illustrator": {"auto": false}}))
        .unwrap();
    a.settings_set(&json!({"illustrator": {"needs_approval": false}}))
        .unwrap();
    assert_eq!(
        Settings::open(&a.app.paths).unwrap().illustrator,
        Some(json!({"auto": false, "needs_approval": false, "defaults_version": 2}))
    );
    assert_eq!(research_handle(&a), before, "the App was rebuilt");
}

fn integration(drawings_key: &str) -> serde_json::Value {
    json!({"integration": {
        "kind": "shopify", "shop_domain": "x.myshopify.com", "api_version": "2026-10",
        "client_id": "key", "client_secret": "secret-value",
        "condition_photos_key": "custom.damage_report", "dimension_illustrations_key": drawings_key
    }})
}

#[test]
fn id2_c7d_drawings_key_is_stored_and_refused_when_equal_to_condition_photos() {
    let mut a = TestApp::new().unwrap();
    a.settings_set(&integration("custom.test_illustration_drawings"))
        .unwrap();
    let read = a.app.settings_get().unwrap();
    assert_eq!(
        read["integration"]["dimension_illustrations_key"],
        json!("custom.test_illustration_drawings")
    );
    let error = a
        .settings_set(&integration("custom.damage_report"))
        .unwrap_err();
    assert!(
        matches!(error, psm_core::Error::InvalidValue(_)),
        "{error:?}"
    );
    assert!(
        error.to_string().contains("dimension_illustrations_key"),
        "{error}"
    );
    assert_eq!(
        Settings::open(&a.app.paths).unwrap().integration.unwrap()["dimension_illustrations_key"],
        json!("custom.test_illustration_drawings")
    );
}
