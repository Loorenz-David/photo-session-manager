//! ID4·U1: the dimension drawings field (PB.2), the WebP upload path (PB.4) and the storage of
//! the frozen list (§4.4). One test per criterion row of `plans/ID4_publish.md` (U1); the
//! mechanism rows C3(c)(d) are unit tests in `upload_name.rs`, C1(d) and C4(b) are Vitest.

use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        publish::{DefinitionLink, UploadFormat},
    },
    mechanisms::upload_name::illustration_stem,
    ports::commerce::CommerceAdapter,
    services::{
        attributes::AttributesService,
        health::{DrawingsFieldStatus, dimension_drawings_field_status},
    },
};
use psm_infra::sqlite::store::SqliteStore;
use psm_integrations::commerce::shopify::{
    PollConfig, ShopifyAdapter, ShopifyConfig, transport::HttpReply,
};
use psm_testkit::{
    TestApp, clock::ManualClock, fake_transport::FakeTransport, fixtures::shopify::fixture,
};
use serde_json::{Value as Json, json};
use std::sync::Arc;

const DRAWINGS: &str = "custom.test_illustration_drawings";
const TOKEN_URL: &str = "https://example.myshopify.com/admin/oauth/access_token";

// ---------- adapter over FakeTransport (C1(a)(b), C3(a)) ----------

fn adapter(drawings_key: &str) -> (Arc<FakeTransport>, ShopifyAdapter) {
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
    )
    .with_dimension_illustrations_key(drawings_key);
    (fake, adapter)
}

fn node(key: &str, type_name: &str) -> Json {
    let (namespace, key) = key.split_once('.').unwrap();
    json!({
        "id": format!("gid://shopify/MetafieldDefinition/{key}"),
        "namespace": namespace,
        "key": key,
        "name": key,
        "description": null,
        "type": { "name": type_name },
        "validations": [],
        "access": { "admin": "PUBLIC_READ_WRITE" },
    })
}

fn schema(nodes: Vec<Json>) -> Vec<(Definition, DefinitionLink)> {
    let (fake, adapter) = adapter(DRAWINGS);
    fake.on_graphql(
        "Definitions",
        None,
        vec![HttpReply::new(
            200,
            json!({ "data": { "metafieldDefinitions": {
                "pageInfo": { "hasNextPage": false, "endCursor": null },
                "nodes": nodes,
            } } }),
        )],
    );
    adapter.attributes_schema().unwrap()
}

fn find<'a>(schema: &'a [(Definition, DefinitionLink)], key: &str) -> &'a Definition {
    &schema
        .iter()
        .find(|(d, _)| d.key == key)
        .unwrap_or_else(|| panic!("{key} in the schema"))
        .0
}

#[test]
fn id4_c1a_drawings_key_maps_to_a_media_list_in_dimensions() {
    let schema = schema(vec![
        node(DRAWINGS, "list.file_reference"),
        node("custom.damage_report", "list.file_reference"),
        node("custom.other_files", "list.file_reference"),
    ]);
    let drawings = find(&schema, DRAWINGS);
    assert_eq!(drawings.core_type, CoreType::MediaList);
    assert_eq!(drawings.group, AttributeGroup::Dimensions);
    assert!(drawings.writable);
    let damage = find(&schema, "custom.damage_report");
    assert_eq!(damage.core_type, CoreType::MediaList);
    assert_eq!(damage.group, AttributeGroup::Condition);
    assert!(damage.writable);
    let other = find(&schema, "custom.other_files");
    assert_eq!(other.core_type, CoreType::Reference);
    assert!(!other.writable);
}

#[test]
fn id4_c1b_drawings_key_of_another_type_is_mapped_as_that_type() {
    let schema = schema(vec![node(DRAWINGS, "single_line_text_field")]);
    let drawings = find(&schema, DRAWINGS);
    assert_eq!(drawings.core_type, CoreType::Text);
    assert_eq!(drawings.group, AttributeGroup::Details);
}

#[test]
fn id4_c1c_dimensions_group_parses() {
    assert_eq!(
        AttributeGroup::parse("dimensions"),
        Some(AttributeGroup::Dimensions)
    );
    assert_eq!(AttributeGroup::Dimensions.as_str(), "dimensions");
    // The form's steps stay three.
    assert!(!AttributeGroup::ALL.contains(&AttributeGroup::Dimensions));
}

#[test]
fn id4_c3a_webp_staged_upload_request() {
    let (fake, adapter) = adapter(DRAWINGS);
    let app = TestApp::new().unwrap();
    let run = app.confirmed_run().unwrap();
    fake.replay_any(&fixture("sv2_staged"));
    let stem = illustration_stem("VF-2310", 0, "abcdef0123456789aabbccddeeff");
    let targets = adapter
        .staged_uploads_create_as(&run, &[(stem.clone(), 4242)], UploadFormat::Webp)
        .unwrap();
    let sent = fake.graphql("StagedUploadsCreate");
    assert_eq!(sent.len(), 1);
    let input = &sent[0].1["input"][0];
    assert_eq!(input["mimeType"], json!("image/webp"));
    assert_eq!(input["filename"], json!(format!("{stem}.webp")));
    assert_eq!(input["resource"], json!("IMAGE"));
    assert_eq!(input["fileSize"], json!("4242"));
    assert_eq!(targets[0].filename, "VF-2310-dim-01-abcdef012345.webp");
}

// ---------- health and the field status (App, fake shop: C2, C4(a)) ----------

fn definition(
    key: &str,
    core_type: CoreType,
    group: AttributeGroup,
) -> (Definition, DefinitionLink) {
    (
        Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: key.into(),
            core_type,
            choices: vec![],
            validations: json!({}),
            group,
            description: None,
            writable: true,
        },
        DefinitionLink {
            platform_type: if core_type == CoreType::MediaList {
                "list.file_reference".into()
            } else {
                "single_line_text_field".into()
            },
            platform_meta: json!({}),
        },
    )
}

/// A fake-shop app whose shop defines the damage report and, if given, the drawings key as
/// `core_type`; the drawings key configured as `key`.
fn shop_app(key: &str, drawings: Option<CoreType>) -> TestApp {
    let a = TestApp::with_fake_shop().unwrap();
    a.fake_shop().set_drawings_key(key);
    set_drawings_definition(&a, drawings);
    a
}

fn set_drawings_definition(a: &TestApp, drawings: Option<CoreType>) {
    let mut definitions = vec![definition(
        "custom.damage_report",
        CoreType::MediaList,
        AttributeGroup::Condition,
    )];
    if let Some(core_type) = drawings {
        let group = if core_type == CoreType::MediaList {
            AttributeGroup::Dimensions
        } else {
            AttributeGroup::Details
        };
        definitions.push(definition(DRAWINGS, core_type, group));
    }
    a.fake_shop().state.lock().unwrap().definitions = definitions;
}

fn drawings_items(a: &TestApp) -> Vec<(String, bool, String)> {
    a.app
        .health_check()
        .unwrap()
        .items
        .into_iter()
        .filter(|item| item.code.starts_with("dimension_drawings_field"))
        .map(|item| (item.code, item.ok, item.detail))
        .collect()
}

#[test]
fn id4_c2a_health_reports_a_missing_drawings_field() {
    let a = shop_app(DRAWINGS, None);
    assert_eq!(
        drawings_items(&a),
        [(
            "dimension_drawings_field_missing".to_owned(),
            false,
            format!("Dimension drawings field {DRAWINGS} not found in the shop")
        )]
    );
}

#[test]
fn id4_c2b_health_reports_a_drawings_field_that_is_not_a_file_list() {
    let a = shop_app(DRAWINGS, Some(CoreType::Text));
    assert_eq!(
        drawings_items(&a),
        [(
            "dimension_drawings_field_not_file_list".to_owned(),
            false,
            format!("Dimension drawings field {DRAWINGS} is not a file list")
        )]
    );
}

#[test]
fn id4_c2c_health_clears_the_message_once_fixed_and_says_nothing_without_a_key() {
    let a = shop_app(DRAWINGS, None);
    assert_eq!(drawings_items(&a).len(), 1);
    // Fixed in the shop: the health check refreshes the schema and the message goes.
    set_drawings_definition(&a, Some(CoreType::MediaList));
    assert_eq!(drawings_items(&a), []);
    // Broken again, then the key emptied: no drawings message at all.
    set_drawings_definition(&a, Some(CoreType::Text));
    assert_eq!(drawings_items(&a).len(), 1);
    a.fake_shop().set_drawings_key("");
    assert_eq!(drawings_items(&a), []);
}

fn field_status(key: &str, drawings: Option<CoreType>) -> DrawingsFieldStatus {
    let a = shop_app(key, drawings);
    AttributesService::new(a.store(), a.clock.as_ref(), Some("shopify"))
        .refresh_schema(a.fake_shop())
        .unwrap();
    dimension_drawings_field_status(a.app.store.as_ref(), a.app.commerce.as_deref()).unwrap()
}

#[test]
fn id4_c4a_field_status_for_settings() {
    assert_eq!(
        field_status("", Some(CoreType::MediaList)),
        DrawingsFieldStatus::Unset
    );
    assert_eq!(
        field_status(DRAWINGS, Some(CoreType::MediaList)),
        DrawingsFieldStatus::Found
    );
    assert_eq!(field_status(DRAWINGS, None), DrawingsFieldStatus::Missing);
    assert_eq!(
        field_status(DRAWINGS, Some(CoreType::Text)),
        DrawingsFieldStatus::NotFileList
    );
    // Without an integration there is nothing to report.
    let local = TestApp::new().unwrap();
    assert_eq!(
        dimension_drawings_field_status(local.app.store.as_ref(), local.app.commerce.as_deref())
            .unwrap(),
        DrawingsFieldStatus::Unset
    );
}

// ---------- storage (C5(b)) ----------

fn columns(conn: &rusqlite::Connection, table: &str) -> Vec<String> {
    conn.prepare(&format!("PRAGMA table_info({table})"))
        .unwrap()
        .query_map([], |r| r.get(1))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn id4_c5b_links_table_and_frozen_column_survive_a_second_open() {
    let a = TestApp::new().unwrap();
    let paths = a.app.paths.clone();
    let TestApp { dir: _dir, app, .. } = a;
    drop(app);
    for _ in 0..2 {
        let store = SqliteStore::open(&paths).unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(paths.db()).unwrap();
        assert_eq!(
            columns(&conn, "illustration_links"),
            [
                "illustration_id",
                "integration",
                "item_id",
                "role",
                "webp_sha",
                "external_id",
                "upload_state",
                "updated_at"
            ]
        );
        assert!(
            columns(&conn, "publish_items")
                .iter()
                .any(|c| c == "frozen_illustrations")
        );
    }
}
