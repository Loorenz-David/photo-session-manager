use super::mg3_inputs::configure;
use super::mg4_wake::{STATUS_ROUTE, WAKE_ROUTE};
use super::mg6_phone::Phone;
use super::mg6_search::{SEARCH, ask, hit, keyed, page, searches};
use super::mgcc_house_sku::DAY_MS;
use psm_core::{
    domain::work::{OffReason, TrackerState},
    ports::clock::Clock,
    services::work::SupplierSearch,
};
use psm_integrations::session_actions;
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, SERVER},
    phone::TestPhone,
};
use serde_json::json;
use std::sync::{Arc, Mutex};

fn day(a: &TestApp) {
    a.clock.advance(DAY_MS - a.clock.now_ms());
}
fn next(a: &TestApp, kind: &str) -> Option<String> {
    session_actions::next_sku(&a.app.handles(), kind).unwrap()
}

#[test]
fn mgcc_c7a_exact_case_insensitive_sku() {
    let a = keyed();
    a.fake_manager().script(
        SEARCH,
        vec![page(vec![hit("x", Some("CH5-141226"), None, None)], false)],
    );
    assert_eq!(a.app.work.holds_sku("Ch5-141226"), Some(true));
    let calls = searches(&a);
    assert_eq!(calls.len(), 1);
    let c = &calls[0];
    assert_eq!(c.method, "GET");
    assert_eq!(
        c.host,
        reqwest::Url::parse(SERVER).unwrap().host_str().unwrap()
    );
    assert_eq!(c.path, SEARCH);
    assert_eq!(c.query.as_deref(), Some("sku=Ch5-141226"));
    assert_eq!(c.activity_header.as_deref(), Some("user"));
    assert!(c.key_sent);
}
#[test]
fn mgcc_c7b_prefix_and_article_do_not_hold() {
    let a = keyed();
    a.fake_manager().script(
        SEARCH,
        vec![page(
            vec![
                hit("x", Some("Ch5-1412261"), Some("A-1"), None),
                hit("y", None, Some("Ch5-141226"), None),
            ],
            false,
        )],
    );
    assert_eq!(a.app.work.holds_sku("Ch5-141226"), Some(false));
}
#[test]
fn mgcc_c7c_empty_page_is_free() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![page(vec![], false)]);
    assert_eq!(a.app.work.holds_sku("Ch5-141226"), Some(false));
}
#[test]
fn mgcc_c7d_dialog_keeps_its_answer() {
    let a = keyed();
    let first = ask(&a, "PSMT");
    assert!(matches!(first, SupplierSearch::Hits { .. }));
    assert_eq!(a.app.work.holds_sku("Ch1-141226"), Some(false));
    assert_eq!(ask(&a, "PSMT"), first);
    assert_eq!(searches(&a).len(), 2);
}
#[test]
fn mgcc_c8a_manager_skips_first() {
    let a = keyed();
    day(&a);
    a.fake_manager().script(
        SEARCH,
        vec![page(vec![hit("x", Some("ch1-141226"), None, None)], false)],
    );
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch2-141226"));
}
#[test]
fn mgcc_c8b_shop_then_manager_then_free() {
    let a = keyed();
    day(&a);
    a.fake_shop().add_product("Ch1-141226", "held", None);
    a.fake_manager().script(
        SEARCH,
        vec![
            page(vec![hit("x", Some("Ch2-141226"), None, None)], false),
            page(vec![], false),
        ],
    );
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch3-141226"));
    assert_eq!(searches(&a).len(), 2);
}
#[test]
fn mgcc_c8c_local_then_manager() {
    let a = keyed();
    day(&a);
    for sku in ["Ch1-141226", "Ch2-141226"] {
        a.items().create_local(sku, sku, "Chair", None).unwrap();
    }
    a.fake_manager().script(
        SEARCH,
        vec![page(vec![hit("x", Some("Ch3-141226"), None, None)], false)],
    );
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch4-141226"));
}
#[test]
fn mgcc_c9a_no_key_no_probe() {
    let a = TestApp::with_manager().unwrap();
    day(&a);
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch1-141226"));
    assert!(a.fake_manager().calls().is_empty());
}
fn failed_probe(answer: FakeAnswer) {
    let a = keyed();
    day(&a);
    a.fake_manager().script(SEARCH, vec![answer]);
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch1-141226"));
    a.tick(5_000).unwrap();
    assert_eq!(searches(&a).len(), 1);
    assert!(a.fake_manager().calls_to(WAKE_ROUTE).is_empty());
    assert!(a.fake_manager().calls_to(STATUS_ROUTE).is_empty());
    assert!(!matches!(a.app.work.state(), TrackerState::Waking { .. }));
}
#[test]
fn mgcc_c9b_asleep_does_not_wake() {
    failed_probe(FakeAnswer::Reply(503, json!({"error": "asleep"})));
}
#[test]
fn mgcc_c9c_timeout_does_not_wake() {
    failed_probe(FakeAnswer::Hang);
}
#[test]
fn mgcc_c9d_refused_connection_does_not_wake() {
    failed_probe(FakeAnswer::Refuse);
}
#[test]
fn mgcc_c9e_running_wake_skips_probe() {
    let a = keyed();
    day(&a);
    a.fake_manager().script(
        SEARCH,
        vec![FakeAnswer::Reply(503, json!({"error": "asleep"}))],
    );
    assert!(matches!(ask(&a, "PSMT"), SupplierSearch::Waking { .. }));
    let before = searches(&a).len();
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch1-141226"));
    assert_eq!(searches(&a).len(), before);
    assert!(matches!(ask(&a, "PSMT"), SupplierSearch::Waking { .. }));
}
#[test]
fn mgcc_c9f_refused_key_turns_tracking_off() {
    let a = TestApp::with_manager().unwrap();
    configure(&a);
    day(&a);
    a.fake_manager().script(
        SEARCH,
        vec![FakeAnswer::Reply(401, json!({"error": "KEY_REFUSED"}))],
    );
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch1-141226"));
    assert_eq!(a.app.work.state(), TrackerState::Off(OffReason::KeyRefused));
}
#[test]
fn mgcc_c9g_server_error_is_skipped() {
    let a = keyed();
    day(&a);
    a.fake_manager().script(
        SEARCH,
        vec![FakeAnswer::Reply(500, json!({"error": "failed"}))],
    );
    assert_eq!(next(&a, "Dining Chairs").as_deref(), Some("Ch1-141226"));
    assert_eq!(searches(&a).len(), 1);
}
#[test]
fn mgcc_c10a_shared_action_house_and_fallback() {
    let a = keyed();
    day(&a);
    assert_eq!(next(&a, "Sofas").as_deref(), Some("Sf1-141226"));
    a.items()
        .create_local("PSM-0500", "item", "Chair", None)
        .unwrap();
    let mut h = a.app.handles();
    h.settings.sku_prefix = Some("PSM".into());
    assert_eq!(
        session_actions::next_sku(&h, "").unwrap().as_deref(),
        Some("PSM-0501")
    );
}
#[test]
fn mgcc_c10b_phone_matches_shared_action() {
    let a = keyed();
    day(&a);
    let phone = Phone::new(&a);
    let (status, body) = phone.send(
        "GET",
        "/api/phone/v1/items/sku?item_type=Dining%20Chairs",
        None,
    );
    assert_eq!(status, 200);
    assert_eq!(body["sku"], json!(next(&a, "Dining Chairs")));
    assert_eq!(body, json!({"sku": "Ch1-141226"}));
}
#[test]
fn mgcc_c10c_phone_without_type_or_house_prefix() {
    let a = TestApp::with_manager().unwrap();
    day(&a);
    let phone = Phone::new(&a);
    let (status, body) = phone.send("GET", "/api/phone/v1/items/sku", None);
    assert_eq!(status, 200);
    assert_eq!(body, json!({"sku": null}));
    let mut h = a.app.handles();
    h.settings.sku_prefix = Some("PSM".into());
    a.items()
        .create_local("PSM-0500", "item", "Chair", None)
        .unwrap();
    let second = TestPhone::start_following(&a, Arc::new(Mutex::new(h)));
    let token = second.pair(&a);
    let (status, body) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let response = reqwest::Client::new()
                .get(second.url("/api/phone/v1/items/sku?item_type=Chair"))
                .bearer_auth(token)
                .send()
                .await
                .unwrap();
            (
                response.status().as_u16(),
                response.json::<serde_json::Value>().await.unwrap(),
            )
        });
    assert_eq!(status, 200);
    assert_eq!(body, json!({"sku": "PSM-0501"}));
}
