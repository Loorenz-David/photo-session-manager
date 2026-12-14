use psm_core::ports::clock::Clock;
use psm_testkit::TestApp;

pub(super) const DAY_MS: i64 = 1_797_249_600_000;
pub(super) const NEXT_DAY_MS: i64 = 1_797_336_000_000;

fn at_day(a: &TestApp, ms: i64) {
    a.clock.advance(ms - a.clock.now_ms());
}
fn local(a: &TestApp, sku: &str) {
    a.items().create_local(sku, sku, "Chair", None).unwrap();
}
fn propose(a: &TestApp, name: &str, fallback: Option<&str>) -> Option<String> {
    a.items()
        .with_commerce(Some(a.fake_shop()))
        .propose_sku(name, fallback, &|_| None)
        .unwrap()
}
fn populated() -> TestApp {
    let a = TestApp::with_fake_shop().unwrap();
    at_day(&a, DAY_MS);
    for sku in [
        "Ch1-141226",
        "CH4-141226",
        "ch2141226",
        "Chd9-141226",
        "Ch7-131226",
        "Sd5-141226",
    ] {
        local(&a, sku);
    }
    a
}

#[test]
fn mgcc_c4a_first_house_sku() {
    let a = TestApp::with_fake_shop().unwrap();
    at_day(&a, DAY_MS);
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch1-141226")
    );
}
#[test]
fn mgcc_c4b_local_max_and_prefix_boundary() {
    let a = populated();
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch5-141226")
    );
    assert_eq!(
        propose(&a, "Sideboards", None).as_deref(),
        Some("Sd6-141226")
    );
    assert_eq!(
        propose(&a, "Side Tables", None).as_deref(),
        Some("Sdt1-141226")
    );
}
#[test]
fn mgcc_c4c_next_day() {
    let a = populated();
    at_day(&a, NEXT_DAY_MS);
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch1-151226")
    );
}
#[test]
fn mgcc_c4d_type_case_and_space() {
    let a = populated();
    assert_eq!(
        propose(&a, "  dining chairs ", None).as_deref(),
        Some("Ch5-141226")
    );
}
#[test]
fn mgcc_c5a_legacy_for_unknown_type() {
    let a = populated();
    local(&a, "VF-0420");
    assert_eq!(propose(&a, "Chair", Some("VF")).as_deref(), Some("VF-0421"));
}
#[test]
fn mgcc_c5b_legacy_for_no_type() {
    let a = populated();
    local(&a, "VF-0420");
    assert_eq!(propose(&a, "", Some("VF")).as_deref(), Some("VF-0421"));
}
#[test]
fn mgcc_c5c_no_prefix_gives_none() {
    let a = populated();
    for (name, prefix) in [("Chair", None), ("Chair", Some("")), ("", None)] {
        assert_eq!(propose(&a, name, prefix), None);
    }
}
#[test]
fn mgcc_c5d_house_wins() {
    let a = TestApp::with_fake_shop().unwrap();
    at_day(&a, DAY_MS);
    local(&a, "VF-0420");
    assert_eq!(
        propose(&a, "Dining Chairs", Some("VF")).as_deref(),
        Some("Ch1-141226")
    );
}
#[test]
fn mgcc_c6a_shop_skips_held() {
    let a = populated();
    for sku in ["Ch5-141226", "Ch6-141226"] {
        a.fake_shop().add_product(sku, sku, None);
    }
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch7-141226")
    );
}
#[test]
fn mgcc_c6b_later_held_is_not_a_new_max() {
    let a = populated();
    a.fake_shop().add_product("Ch6-141226", "held", None);
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch5-141226")
    );
}
#[test]
fn mgcc_c6c_shop_failure_uses_first_candidate() {
    let a = populated();
    a.fake_shop().add_product("Ch5-141226", "held", None);
    let before = a.fake_shop().state.lock().unwrap().reads.len();
    a.fake_shop().state.lock().unwrap().unreachable = true;
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch5-141226")
    );
    assert_eq!(a.fake_shop().state.lock().unwrap().reads.len() - before, 1);
}
#[test]
fn mgcc_c6d_fifty_held_falls_back() {
    let a = TestApp::with_fake_shop().unwrap();
    at_day(&a, DAY_MS);
    for n in 1..=50 {
        let sku = format!("Ch{n}-141226");
        a.fake_shop().add_product(&sku, &sku, None);
    }
    let before = a.fake_shop().state.lock().unwrap().reads.len();
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch1-141226")
    );
    assert_eq!(a.fake_shop().state.lock().unwrap().reads.len() - before, 50);
}
#[test]
fn mgcc_c6e_shop_lookup_is_exact() {
    let a = TestApp::with_fake_shop().unwrap();
    at_day(&a, DAY_MS);
    for sku in ["ch1-141226", "Ch1-1412260"] {
        a.fake_shop().add_product(sku, sku, None);
    }
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch1-141226")
    );
}
#[test]
fn mgcc_c6f_no_shop() {
    let a = populated();
    assert_eq!(
        a.items()
            .propose_sku("Dining Chairs", None, &|_| None)
            .unwrap()
            .as_deref(),
        Some("Ch5-141226")
    );
}
#[test]
fn mgcc_c6g_create_checks_shop() {
    let a = populated();
    a.fake_shop().add_product("Ch5-141226", "held", None);
    let result = a.items().with_commerce(Some(a.fake_shop())).create_local(
        "Ch5-141226",
        "new",
        "Dining Chairs",
        None,
    );
    assert!(matches!(result, Err(psm_core::Error::SkuInShop { sku }) if sku == "Ch5-141226"));
    assert!(a.items().search_local("Ch5-141226").unwrap().is_empty());
}
#[test]
fn mgcc_c6h_proposal_does_not_reserve() {
    let a = TestApp::with_fake_shop().unwrap();
    at_day(&a, DAY_MS);
    assert_eq!(
        propose(&a, "Dining Chairs", None),
        propose(&a, "Dining Chairs", None)
    );
    assert_eq!(
        propose(&a, "Dining Chairs", None).as_deref(),
        Some("Ch1-141226")
    );
}
