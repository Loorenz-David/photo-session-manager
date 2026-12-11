//! CR34 follow-up (owner 2026-12-09, work Mac): a table whose `measurements.extensions` is set in the
//! shop showed an empty Extensions field in the app. `apply_remote` skipped every field that "takes no
//! default", and CR34 put `decimal_list` in that set (no template defaults, LC1), so the shop's list was
//! never read into the form. Book `08D` §19 rule 3 ("read back the same") and P67 (the form shows the
//! linked product's values). Boundary: `read_integration_values` and the form it produces.

use psm_core::{
    domain::attribute::{AttributeGroup, CoreType, Definition, Form, Provenance},
    services::attributes::{AttributesService, RemoteRead},
};
use psm_testkit::{
    TestApp,
    fixtures::definitions::{INTEGRATION, shop_definitions},
};
use serde_json::{Value as Json, json};

const EXTENSIONS: &str = "measurements.extensions";

fn extensions() -> Definition {
    Definition {
        integration: INTEGRATION.into(),
        key: EXTENSIONS.into(),
        label: "Extensions".into(),
        core_type: CoreType::DecimalList,
        choices: Vec::new(),
        validations: json!({"min": "0"}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}

fn service(a: &TestApp) -> AttributesService<'_> {
    AttributesService::new(a.store(), a.clock.as_ref(), Some(INTEGRATION))
}

fn shown(form: &Form, key: &str) -> Option<(Json, Provenance)> {
    form.groups
        .iter()
        .flat_map(|g| g.fields.iter())
        .find(|f| f.definition.key == key)
        .unwrap_or_else(|| panic!("{key} not in the form"))
        .value
        .as_ref()
        .map(|v| (v.json().unwrap(), v.provenance))
}

#[test]
fn cr34_f1_the_shops_extensions_list_is_read_into_the_form() {
    let a = TestApp::with_fake_shop().unwrap();
    let mut definitions = shop_definitions();
    definitions.push(extensions());
    service(&a)
        .import_definitions(INTEGRATION, definitions)
        .unwrap();
    // The shop's shape after the adapter's read (`from_platform_string`): decimal strings, trailing `.0`.
    let id = a
        .fake_shop()
        .add_product("T9-091226", "Oak dining table", None);
    a.fake_shop().state.lock().unwrap().values.insert(
        id.clone(),
        [(EXTENSIONS.to_owned(), json!(["50.0", "45.5"]))].into(),
    );
    let item_id = a
        .items()
        .with_commerce(Some(a.fake_shop()))
        .adopt(&id)
        .unwrap()
        .id;

    let read = service(&a)
        .read_integration_values(Some(a.fake_shop()), item_id)
        .unwrap();
    assert_eq!(read, RemoteRead::Read);
    let form = service(&a).form_get(item_id).unwrap();
    assert_eq!(
        shown(&form, EXTENSIONS),
        Some((json!(["50", "45.5"]), Provenance::Integration))
    );
}
