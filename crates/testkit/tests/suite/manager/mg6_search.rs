//! MG6·U1 (`plans/MG6_manager_search.md`): the item supplier's search on `TestApp::with_manager()`
//! over the fake Manager (book 09D §5, MC-MG14 §4, MC-MG15): the length rule, the answer, a search
//! that wakes Manager and its kept answer, the query moving on, the dialog closing, off and
//! unavailable, the other searches unaffected, the type proposal, only the reference crossing into
//! the tracker. Rows MG6·C1–C5 (C5(a)'s rule is also a unit test of `mechanisms::work`; C5(b) uses
//! U2's pick).
use super::mg3_inputs::{configured, report, session};
use super::mg3_sender::{ROUTE_A, launched, sent};
use super::mg4_wake::{STATUS_ROUTE, WAKE_ROUTE, asleep, failed, logged, ready, starting};
use psm_core::{
    domain::work::{Desired, OffReason},
    events::AppEvent,
    services::work::{SupplierHitView, SupplierSearch, UpholsteryView, WorkSettingsPatch},
};
use psm_integrations::{
    session_actions,
    work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError},
};
use psm_testkit::{
    TestApp,
    fake_manager::{FakeAnswer, FakeCall, FakeManager, MANAGER_KEY, SERVER, WAKE},
};
use serde_json::{Value as Json, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub(crate) const SEARCH: &str = "/api/v1/session-manager/items/search";

/// A key stored and the fake's addresses; tracking not configured (nothing else is sent).
pub(crate) fn key_only(a: &TestApp) {
    a.app.work.key_set(MANAGER_KEY).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            server: Some(SERVER.into()),
            wake_server: Some(WAKE.into()),
            ..Default::default()
        })
        .unwrap();
}

pub(crate) fn keyed() -> TestApp {
    let a = TestApp::with_manager().unwrap();
    key_only(&a);
    a
}

/// `items_search_supplier`'s body.
pub(crate) fn ask(a: &TestApp, query: &str) -> SupplierSearch {
    session_actions::search_supplier(&a.app.handles(), query).unwrap()
}

pub(crate) fn searches(a: &TestApp) -> Vec<FakeCall> {
    a.fake_manager().calls_to(SEARCH)
}

/// The `q` of each search call, in order.
pub(crate) fn queries(a: &TestApp) -> Vec<String> {
    searches(a)
        .iter()
        .map(|c| c.query.clone().unwrap_or_default())
        .collect()
}

pub(crate) fn ready_events(a: &TestApp) -> Vec<String> {
    a.events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            AppEvent::WorkSearchReady { query } => Some(query.clone()),
            _ => None,
        })
        .collect()
}

/// A contract §5.1 hit.
pub(crate) fn hit(
    id: &str,
    sku: Option<&str>,
    article: Option<&str>,
    category: Option<&str>,
) -> Json {
    json!({
        "itemId": id, "sku": sku, "articleNumber": article,
        "itemType": category.map(|c| json!({"id": "cat-x", "name": c, "majorCategory": "seat"})),
        "upholstery": null, "canHaveUpholstery": false, "previewImage": null,
        "match": {"field": "sku", "kind": "prefix"},
    })
}

pub(crate) fn page(items: Vec<Json>, truncated: bool) -> FakeAnswer {
    FakeAnswer::Reply(
        200,
        json!({"ok": true, "data": {"items": items, "truncated": truncated}, "warnings": []}),
    )
}

fn hits(answer: SupplierSearch) -> Vec<SupplierHitView> {
    match answer {
        SupplierSearch::Hits { hits, .. } => hits,
        other => panic!("not hits: {other:?}"),
    }
}

fn view(id: &str, sku: &str, article: &str, category: Option<&str>) -> SupplierHitView {
    SupplierHitView {
        supplier_id: id.into(),
        sku: Some(sku.into()),
        barcode: Some(article.into()),
        category: category.map(Into::into),
        upholstery: None,
        has_preview: false,
        has_swatch: false,
        proposed_type: None,
    }
}

#[test]
fn mg6_c1a_from_three_characters() {
    let a = keyed();
    assert_eq!(
        ask(&a, "PS"),
        SupplierSearch::Hits {
            hits: vec![],
            truncated: false
        }
    );
    assert!(searches(&a).is_empty(), "no call under 3 characters");
    let _ = ask(&a, "  PSM ");
    let calls = searches(&a);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].method, "GET");
    assert_eq!(calls[0].query.as_deref(), Some("q=PSM"));
    assert_eq!(calls[0].activity_header.as_deref(), Some("user"));
    assert!(calls[0].key_sent);
    let long = "P".repeat(129);
    assert_eq!(
        ask(&a, &long),
        SupplierSearch::Hits {
            hits: vec![],
            truncated: false
        }
    );
    assert_eq!(searches(&a).len(), 1, "no call above 128 characters");
}

#[test]
fn mg6_c2a_the_answer() {
    let a = keyed();
    let answer = ask(&a, "PSMT");
    let got = hits(answer.clone());
    let mut first = view("itm_1", "PSMT-01", "PSMA-01", Some("Armchair"));
    first.upholstery = Some(UpholsteryView {
        name: "Velvet Moss".into(),
        code: Some("VM-22".into()),
    });
    assert_eq!(
        got,
        vec![
            first,
            view("itm_2", "PSMT-02", "PSMA-02", Some("Sideboard")),
            view("itm_3", "PSMT-03", "PSMA-03", None),
            view("itm_4", "PSMT-04", "PSMA-04", None),
            view("itm_5", "PSMT-05", "PSMA-05", None),
        ],
        "the fake's order, its fields"
    );
    assert!(matches!(
        answer,
        SupplierSearch::Hits {
            truncated: false,
            ..
        }
    ));
    // A hit with a preview and a swatch says so; no address of either reaches the window.
    let b = keyed();
    let mut with_images = hit("itm_9", Some("PSMT-09"), Some("PSMA-09"), None);
    with_images["previewImage"] =
        json!({"url": "https://img.test/a9.jpg", "width": 800, "height": 600});
    with_images["upholstery"] = json!({"name": "Linen", "code": null, "imageUrl": "https://img.test/s9.jpg", "source": "internal"});
    b.fake_manager()
        .script(SEARCH, vec![page(vec![with_images], false)]);
    let got = hits(ask(&b, "PSMT"));
    assert_eq!(
        (got[0].has_preview, got[0].has_swatch),
        (true, true),
        "{got:?}"
    );
    let shown = serde_json::to_string(&got).unwrap();
    assert!(!shown.contains("http"), "{shown}");
}

#[test]
fn mg6_c2b_truncated_and_empty() {
    let a = keyed();
    let ten: Vec<Json> = (0..10)
        .map(|n| {
            hit(
                &format!("itm_t{n}"),
                Some(&format!("PSMT-1{n}")),
                None,
                None,
            )
        })
        .collect();
    a.fake_manager()
        .script(SEARCH, vec![page(ten, true), page(vec![], false)]);
    match ask(&a, "PSMT") {
        SupplierSearch::Hits { hits, truncated } => {
            assert_eq!(hits.len(), 10);
            assert!(truncated);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        ask(&a, "PSMT-9"),
        SupplierSearch::Hits {
            hits: vec![],
            truncated: false
        }
    );
}

#[test]
fn mg6_c3a_a_search_wakes_manager() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    assert_eq!(
        ask(&a, "PSMT"),
        SupplierSearch::Waking { phase: None },
        "answered at once"
    );
    assert_eq!(searches(&a).len(), 1);
    a.tick(0).unwrap();
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1);
    assert!(ready_events(&a).is_empty());
    a.tick(3_000).unwrap();
    assert_eq!(
        queries(&a),
        ["q=PSMT", "q=PSMT"],
        "the same search sent again"
    );
    assert_eq!(ready_events(&a), ["PSMT"], "one event");
    let got = hits(ask(&a, "PSMT"));
    assert_eq!(got.len(), 5);
    assert_eq!(searches(&a).len(), 2, "the kept answer: no new call");
}

#[test]
fn mg6_c3b_a_search_and_a_heartbeat_share_one_flow() {
    let a = launched();
    let (s, _) = session(&a, "PSMT-01", None);
    a.app.work.input().unwrap();
    report(&a, Some(s));
    a.tick(1_000).unwrap();
    let before = sent(&a).len();
    a.fake_manager().script(ROUTE_A, vec![asleep()]);
    a.fake_manager().script(SEARCH, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    // The heartbeat falls due and finds Manager asleep: the flow starts.
    a.app.work.input().unwrap();
    a.tick(60_000).unwrap();
    let after_heartbeat = sent(&a);
    assert_eq!(after_heartbeat.len(), before + 1);
    assert_eq!(after_heartbeat.last().unwrap().intent, "heartbeat");
    // The search finds it asleep too and joins.
    assert!(matches!(ask(&a, "PSMT"), SupplierSearch::Waking { .. }));
    a.tick(3_000).unwrap();
    assert_eq!(
        a.fake_manager().calls_to(WAKE_ROUTE).len(),
        1,
        "one POST /system/wake"
    );
    assert_eq!(queries(&a), ["q=PSMT", "q=PSMT"], "the search re-sent");
    assert_eq!(ready_events(&a), ["PSMT"]);
    // The heartbeat goes on its rhythm after `READY` (MC-MG15 §2).
    for _ in 0..60 {
        a.app.work.input().unwrap();
        a.tick(1_000).unwrap();
    }
    let later: Vec<_> = sent(&a).into_iter().skip(before + 1).collect();
    assert!(
        later.iter().any(|s| s.intent == "heartbeat"),
        "a heartbeat after READY: {later:?}"
    );
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1);
}

#[test]
fn mg6_c3c_the_query_moved_on() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![asleep(), asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    assert!(matches!(ask(&a, "PSMT"), SupplierSearch::Waking { .. }));
    a.tick(0).unwrap();
    assert!(matches!(ask(&a, "PSMT-0"), SupplierSearch::Waking { .. }));
    a.tick(3_000).unwrap();
    assert_eq!(
        queries(&a),
        ["q=PSMT", "q=PSMT-0", "q=PSMT-0"],
        "only PSMT-0 is sent after READY"
    );
    assert_eq!(ready_events(&a), ["PSMT-0"], "one event, for PSMT-0");
    assert_eq!(a.fake_manager().calls_to(WAKE_ROUTE).len(), 1);
}

#[test]
fn mg6_c3d_the_dialog_closed() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    assert!(matches!(ask(&a, "PSMT"), SupplierSearch::Waking { .. }));
    a.tick(0).unwrap();
    a.app.work.search_stop().unwrap();
    let log = logged(|| {
        a.tick(3_000).unwrap();
    });
    assert!(log.contains("work.wake end outcome=nobody"), "{log}");
    assert!(
        a.fake_manager().calls_to(STATUS_ROUTE).is_empty(),
        "the flow ended before its status check"
    );
    assert_eq!(searches(&a).len(), 1, "nothing re-sent");
    assert!(ready_events(&a).is_empty());
    // The kept answer is gone: asking again calls Manager again.
    let _ = ask(&a, "PSMT");
    assert_eq!(searches(&a).len(), 2);
}

#[test]
fn mg6_c4a_not_configured() {
    let a = TestApp::with_manager().unwrap();
    assert_eq!(ask(&a, "PSMT"), SupplierSearch::Off);
    assert!(a.fake_manager().calls().is_empty(), "no call");
}

#[test]
fn mg6_c4b_unavailable() {
    // 401: unavailable, and tracking turns Off (KeyRefused).
    let a = configured();
    a.fake_manager().script(
        SEARCH,
        vec![FakeAnswer::Reply(
            401,
            json!({"ok": false, "error": "Unauthorized."}),
        )],
    );
    assert_eq!(ask(&a, "PSMT"), SupplierSearch::Unavailable);
    assert_eq!(a.app.work.desired(), Desired::Off(OffReason::KeyRefused));
    // 404 `Not Found`, 500.
    for answer in [
        FakeAnswer::Reply(404, json!({"detail": "Not Found"})),
        FakeAnswer::Reply(500, json!({"detail": "Internal Server Error"})),
    ] {
        let b = keyed();
        b.fake_manager().script(SEARCH, vec![answer.clone()]);
        assert_eq!(ask(&b, "PSMT"), SupplierSearch::Unavailable, "{answer:?}");
    }
    // A wake that ended FAILED bars the next one (MG4·C3(a)).
    let c = keyed();
    c.fake_manager().script(SEARCH, vec![asleep(), asleep()]);
    c.fake_manager().script(WAKE_ROUTE, vec![failed(false)]);
    assert!(matches!(ask(&c, "PSMT"), SupplierSearch::Waking { .. }));
    c.tick(0).unwrap();
    assert_eq!(ready_events(&c), ["PSMT"], "the waiting search is told");
    assert_eq!(ask(&c, "PSMT"), SupplierSearch::Unavailable);
    assert_eq!(ask(&c, "PSMT-0"), SupplierSearch::Unavailable);
    c.tick(10_000).unwrap();
    assert_eq!(
        c.fake_manager().calls_to(WAKE_ROUTE).len(),
        1,
        "no new wake"
    );
}

/// The fake Manager whose search route takes 2 s.
struct SlowSearch(Arc<FakeManager>);

impl ManagerHttp for SlowSearch {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        if req.url.contains("/session-manager/items/search") {
            std::thread::sleep(Duration::from_secs(2));
        }
        self.0.send(req)
    }
}

#[test]
fn mg6_c4c_the_other_searches_are_unaffected() {
    let mut a = TestApp::with_manager().unwrap();
    psm_integrations::work::with_test_manager(
        &a.app.paths,
        Arc::new(SlowSearch(a.manager.clone().unwrap())),
    );
    a.kill_and_restart().unwrap();
    key_only(&a);
    session(&a, "PSMT-01", None);
    a.fake_shop().add_product("PSMT-02", "PSMT-02 shop", None);
    let h = a.app.handles();
    let mac = session_actions::search_items(&h, "PSMT").unwrap();
    let shop = session_actions::search_shop(&h, "PSMT").unwrap();
    assert_eq!(mac.len(), 1);
    assert_eq!(shop.len(), 1);
    let supplier = {
        let h = h.clone();
        std::thread::spawn(move || session_actions::search_supplier(&h, "PSMT"))
    };
    std::thread::sleep(Duration::from_millis(100));
    let started = Instant::now();
    let mac_now = session_actions::search_items(&h, "PSMT").unwrap();
    let mac_took = started.elapsed();
    let started = Instant::now();
    let shop_now = session_actions::search_shop(&h, "PSMT").unwrap();
    let shop_took = started.elapsed();
    assert!(!supplier.is_finished(), "the supplier search still hangs");
    assert_eq!(mac_now, mac, "the Mac's answer as without Manager");
    assert_eq!(shop_now, shop, "the shop's answer as without Manager");
    assert!(mac_took < Duration::from_millis(200), "{mac_took:?}");
    assert!(shop_took < Duration::from_millis(200), "{shop_took:?}");
    assert_eq!(hits(supplier.join().unwrap().unwrap()).len(), 5);
}

#[test]
fn mg6_c4d_works_with_tracking_off() {
    let a = configured();
    a.app
        .work
        .save(WorkSettingsPatch {
            enabled: Some(false),
            ..Default::default()
        })
        .unwrap();
    assert!(!a.app.work.settings().unwrap().enabled);
    assert_eq!(hits(ask(&a, "PSMT")).len(), 5);
    assert_eq!(searches(&a).len(), 1, "the search is sent");
}

#[test]
fn mg6_c5a_the_type_proposed() {
    let a = keyed();
    a.fake_manager().script(
        SEARCH,
        vec![page(
            vec![
                hit(
                    "itm_1",
                    Some("PSMT-01"),
                    Some("PSMA-01"),
                    Some(" armchair "),
                ),
                hit(
                    "itm_2",
                    Some("PSMT-02"),
                    Some("PSMA-02"),
                    Some("Dining table"),
                ),
                hit("itm_3", Some("PSMT-03"), Some("PSMA-03"), None),
            ],
            false,
        )],
    );
    let types = || vec!["Armchair".to_owned(), "Sofa".to_owned()];
    let got = hits(a.app.work.search("PSMT", &types).unwrap());
    assert_eq!(
        got.iter()
            .map(|h| h.proposed_type.as_deref())
            .collect::<Vec<_>>(),
        [Some("Armchair"), None, None]
    );
}

#[test]
fn mg6_c5b_only_the_reference_crosses() {
    use super::mg6_pick::{pick, with_images};
    let a = launched();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    let _ = ask(&a, "PSMT");
    let item = pick(&a, "itm_1", None, "PSMT-01", Some("PSMA-01")).unwrap();
    let session = a.app.store.session_for_item(item.id).unwrap().unwrap();
    let before = sent(&a).len();
    a.app.work.input().unwrap();
    report(&a, Some(session));
    a.tick(1_000).unwrap();
    let sets = sent(&a);
    assert_eq!(sets.len(), before + 1);
    assert_eq!(
        sets.last().unwrap().body["activity"]["item"],
        json!({"itemId": "itm_1", "articleNumber": "PSMA-01", "sku": "PSMT-01"}),
        "only the item reference"
    );
    // Nothing else of the hit is stored: the item has its link and barcode, no upholstery,
    // category or image address (the database and every file of the data folder).
    let mut stored = vec![];
    for entry in walk(&a.app.paths.root) {
        stored.extend(std::fs::read(entry).unwrap_or_default());
    }
    for word in ["Velvet Moss", "VM-22", "img.test"] {
        assert!(
            !stored.windows(word.len()).any(|w| w == word.as_bytes()),
            "{word} stored"
        );
    }
    use psm_core::ports::store::Store;
    let stored_item = a.app.store.item(item.id).unwrap();
    assert_eq!(
        (stored_item.item_type.as_str(), stored_item.title.as_str()),
        ("Chair", "PSMT-01 from Manager"),
        "the photographer's confirmed fields, not the hit's category"
    );
}

fn walk(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = vec![];
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk(&path));
        } else {
            out.push(path);
        }
    }
    out
}
