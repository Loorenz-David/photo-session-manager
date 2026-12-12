//! MG6·U4 (`plans/MG6_manager_search.md`, master plan §11): the phone's Manager search on
//! `TestApp::with_manager()` over the fake Manager and the fake shop, through HTTP requests to
//! `TestPhone` with a paired token (book 09D §5, MC-MG14 §2–§4, MC-MG15, E35): the same search as
//! the Mac with its fold, the length rule and off, no URL, the images as data, a start from a
//! supplier hit (unfolded, onto a Mac row, onto a shop row), 05B's refusals, one pick for both
//! sides, waking, a phone search waiting only while asked, the phone's start taking over.
//! Rows MG6·C15–C19.
use super::mg3_inputs::{db, session};
use super::mg3_sender::{launched, sent, set, shape};
use super::mg4_wake::{STATUS_ROUTE, WAKE_ROUTE, asleep, logged, ready, starting};
use super::mg6_pick::{files, jpeg, pick, supplier_link, unbase64, with_images};
use super::mg6_search::{SEARCH, hit, keyed, page, searches};
use psm_core::{
    domain::item::{Item, ItemOrigin},
    ports::store::Store,
};
use psm_integrations::session_actions;
use psm_testkit::{TestApp, fake_manager::FakeAnswer, phone::TestPhone};
use serde_json::{Value as Json, json};
use std::time::{Duration, Instant};

const MANAGER: &str = "/api/phone/v1/items/search/manager";
const START: &str = "/api/phone/v1/sessions/start";

struct Phone {
    phone: TestPhone,
    token: String,
}

impl Phone {
    fn new(a: &TestApp) -> Self {
        let phone = TestPhone::start(a);
        let token = phone.pair(a);
        Self { phone, token }
    }
    fn send(&self, method: &str, path: &str, body: Option<Json>) -> (u16, Json) {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let client = reqwest::Client::new();
                let mut req = match method {
                    "POST" => client.post(self.phone.url(path)),
                    _ => client.get(self.phone.url(path)),
                }
                .bearer_auth(&self.token);
                if let Some(body) = body {
                    req = req.json(&body);
                }
                let response = req.send().await.unwrap();
                let status = response.status().as_u16();
                let text = response.text().await.unwrap();
                let json = serde_json::from_str(&text)
                    .unwrap_or_else(|_| panic!("not JSON ({status}): {text}"));
                (status, json)
            })
    }
    fn search(&self, q: &str) -> Json {
        let (status, body) = self.send("GET", &format!("{MANAGER}?q={q}"), None);
        assert_eq!(status, 200, "{body}");
        body
    }
    fn image(&self, q: &str, supplier_id: &str, which: &str) -> Json {
        let (status, body) = self.send(
            "GET",
            &format!("{MANAGER}/image?q={q}&supplier_id={supplier_id}&which={which}"),
            None,
        );
        assert_eq!(status, 200, "{body}");
        body
    }
    fn start(&self, from: Json) -> (u16, Json) {
        self.send(
            "POST",
            START,
            Some(json!({"from": from, "open_when_no_fields": true})),
        )
    }
}

/// Manager's answer to `PSMT`: `PSMT-01` then `PSMT-03`.
fn two_hits() -> FakeAnswer {
    page(
        vec![
            hit("itm_1", Some("PSMT-01"), Some("PSMA-01"), Some("Armchair")),
            hit("itm_3", Some("PSMT-03"), Some("PSMA-03"), None),
        ],
        false,
    )
}

/// An item on this Mac without a session (a shop product adopted; a local item is created with
/// its session).
fn bare_item(a: &TestApp, sku: &str) -> i64 {
    let product = a.fake_shop().add_product(sku, &format!("{sku} shop"), None);
    let item = session_actions::adopt(&a.app.handles(), &product).unwrap();
    assert_eq!(a.store().session_for_item(item.id).unwrap(), None);
    item.id
}

fn count(a: &TestApp, sql: &str) -> i64 {
    db(a).query_row(sql, [], |r| r.get(0)).unwrap()
}

fn supplier_from(folded: Json, sku: &str, barcode: &str, supplier_id: &str) -> Json {
    json!({"kind": "supplier", "supplier_id": supplier_id, "folded": folded, "sku": sku,
        "title": "", "item_type": "Chair", "barcode": barcode})
}

fn item_by_sku(a: &TestApp, sku: &str) -> Item {
    let id: i64 = db(a)
        .query_row("SELECT id FROM items WHERE sku = ?1", [sku], |r| r.get(0))
        .unwrap();
    a.app.store.item(id).unwrap()
}

#[test]
fn mg6_c15a_same_search_as_the_mac() {
    let a = keyed();
    let mac = bare_item(&a, "PSMT-01");
    a.fake_manager().script(SEARCH, vec![two_hits()]);
    let phone = Phone::new(&a);
    let body = phone.search("PSMT");
    assert_eq!(body["state"], "hits");
    assert_eq!(body["truncated"], false);
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["kind"], "manager");
    assert_eq!(items[0]["supplier_id"], "itm_1");
    assert_eq!(items[0]["sku"], "PSMT-01");
    assert_eq!(items[0]["barcode"], "PSMA-01");
    assert_eq!(items[0]["category"], "Armchair");
    assert_eq!(items[0]["upholstery"], Json::Null);
    assert_eq!(items[0]["folded"], json!({"kind": "item", "item_id": mac}));
    assert_eq!(items[1]["supplier_id"], "itm_3");
    assert_eq!(items[1]["sku"], "PSMT-03");
    assert_eq!(items[1]["folded"], Json::Null);
    let calls = searches(&a);
    assert_eq!(calls.len(), 1, "exactly one Manager search");
    assert_eq!(calls[0].activity_header.as_deref(), Some("user"));
}

#[test]
fn mg6_c15b_under_three_characters_and_off() {
    let a = keyed();
    let phone = Phone::new(&a);
    let body = phone.search("PS");
    assert_eq!(body["state"], "hits");
    assert_eq!(body["items"], json!([]));
    assert!(searches(&a).is_empty(), "no call under 3 characters");
    // No key: off, no call.
    let b = TestApp::with_manager().unwrap();
    let phone = Phone::new(&b);
    let body = phone.search("PSMT");
    assert_eq!(body["state"], "off");
    assert_eq!(body["items"], json!([]));
    assert!(b.fake_manager().calls().is_empty(), "no call");
}

#[test]
fn mg6_c15c_no_url_ever() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    let phone = Phone::new(&a);
    let body = phone.search("PSMT");
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        body["items"][0]["upholstery"],
        json!({"name": "Velvet Moss", "code": "VM-22"})
    );
    let text = body.to_string();
    assert!(!text.contains("http"), "{text}");
}

#[test]
fn mg6_c16a_image_as_data() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    a.fake_manager()
        .script("/a1.jpg", vec![FakeAnswer::Raw(200, jpeg())]);
    let phone = Phone::new(&a);
    let _ = phone.search("PSMT");
    let before = files(a.dir.path());
    let body = phone.image("PSMT", "itm_1", "preview");
    let data = body["data_url"].as_str().expect("an image");
    let b64 = data
        .strip_prefix("data:image/jpeg;base64,")
        .expect("a JPEG data URL");
    assert_eq!(unbase64(b64), jpeg(), "exactly the fake's bytes");
    let after = files(a.dir.path());
    let new: Vec<_> = after.iter().filter(|f| !before.contains(f)).collect();
    assert!(new.is_empty(), "no new file in the data folder: {new:?}");
    let marker = b"mg6-preview-bytes-8f3a1c";
    for file in &after {
        let bytes = std::fs::read(file).unwrap_or_default();
        assert!(
            !bytes.windows(marker.len()).any(|w| w == marker),
            "the preview's bytes in {file:?}"
        );
    }
}

#[test]
fn mg6_c16b_a_query_no_longer_kept() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![with_images()]);
    a.fake_manager()
        .script("/a1.jpg", vec![FakeAnswer::Raw(200, jpeg())]);
    let phone = Phone::new(&a);
    let _ = phone.search("PSMT");
    let body = phone.image("OTHER", "itm_1", "preview");
    assert_eq!(body, json!({"data_url": null}));
    assert!(
        a.fake_manager().calls_to("/a1.jpg").is_empty(),
        "no image call"
    );
}

#[test]
fn mg6_c17a_start_from_an_unfolded_hit() {
    let a = keyed();
    let phone = Phone::new(&a);
    let (status, body) = phone.start(supplier_from(Json::Null, "PSMT-03", "PSMA-03", "itm_3"));
    assert_eq!(status, 200, "{body}");
    let item = item_by_sku(&a, "PSMT-03");
    assert_eq!(item.barcode.as_deref(), Some("PSMA-03"));
    assert_eq!(item.item_type, "Chair");
    assert_eq!(item.origin, ItemOrigin::Local);
    assert_eq!(supplier_link(&a, item.id).as_deref(), Some("itm_3"));
    let session = a
        .store()
        .session_for_item(item.id)
        .unwrap()
        .expect("a session");
    assert_eq!(body["session_id"], session);
    assert_eq!(body["opened"], true, "no set field: opened");
    assert_eq!(body["fields"], json!([]));
}

#[test]
fn mg6_c17b_start_from_a_folded_mac_row() {
    let a = keyed();
    let mac = bare_item(&a, "PSMT-01");
    let phone = Phone::new(&a);
    let (status, body) = phone.start(supplier_from(
        json!({"kind": "item", "item_id": mac}),
        "PSMT-01",
        "PSMA-01",
        "itm_1",
    ));
    assert_eq!(status, 200, "{body}");
    assert_eq!(supplier_link(&a, mac).as_deref(), Some("itm_1"));
    assert_eq!(
        a.app.store.item(mac).unwrap().barcode.as_deref(),
        Some("PSMA-01")
    );
    assert_eq!(
        a.store().session_for_item(mac).unwrap(),
        body["session_id"].as_i64()
    );
    assert_eq!(count(&a, "SELECT COUNT(*) FROM items"), 1, "no new item");
}

#[test]
fn mg6_c17c_start_from_a_folded_shop_row() {
    let a = keyed();
    let product = a.fake_shop().add_product("PSMT-02", "PSMT-02 shop", None);
    let phone = Phone::new(&a);
    let (status, body) = phone.start(supplier_from(
        json!({"kind": "shop", "external_id": product}),
        "PSMT-02",
        "PSMA-02",
        "itm_2",
    ));
    assert_eq!(status, 200, "{body}");
    let item = item_by_sku(&a, "PSMT-02");
    assert_eq!(item.origin, ItemOrigin::Linked, "adopted");
    assert_eq!(
        a.app
            .store
            .item_link(item.id, "shopify")
            .unwrap()
            .map(|l| l.external_id),
        Some(product)
    );
    assert_eq!(supplier_link(&a, item.id).as_deref(), Some("itm_2"));
    assert_eq!(item.barcode.as_deref(), Some("PSMA-02"));
    assert_eq!(
        a.store().session_for_item(item.id).unwrap(),
        body["session_id"].as_i64()
    );
}

#[test]
fn mg6_c18a_refusals_as_today() {
    let a = keyed();
    session(&a, "PSMT-03", None);
    a.fake_shop().add_product("PSMT-04", "PSMT-04 shop", None);
    let phone = Phone::new(&a);
    let items = count(&a, "SELECT COUNT(*) FROM items");
    let sessions = count(&a, "SELECT COUNT(*) FROM sessions");
    for (sku, code) in [("PSMT-03", "sku_collision"), ("PSMT-04", "sku_in_shop")] {
        let new =
            phone.start(json!({"kind": "new", "sku": sku, "title": "", "item_type": "Chair"}));
        let supplier = phone.start(supplier_from(Json::Null, sku, "PSMA-03", "itm_3"));
        assert_eq!(new.0, 409, "{}", new.1);
        assert_eq!(supplier.0, 409, "{}", supplier.1);
        // The phone's wire answers both 05B refusals with the code `sku_collision`; the message
        // names which (`wire.rs`).
        assert_eq!(supplier.1["error"]["code"], "sku_collision");
        assert!(
            supplier.1["error"].to_string().contains(code),
            "{}",
            supplier.1
        );
        assert_eq!(supplier.1, new.1, "answered as StartFrom::New for {sku}");
    }
    assert_eq!(
        count(&a, "SELECT COUNT(*) FROM items"),
        items,
        "nothing created"
    );
    assert_eq!(count(&a, "SELECT COUNT(*) FROM sessions"), sessions);
    assert_eq!(
        count(
            &a,
            "SELECT COUNT(*) FROM item_links WHERE integration='manager'"
        ),
        0,
        "no link"
    );
}

/// The item's row and its links as data, without the id and the times.
fn row(a: &TestApp, item: &Item) -> (Json, Vec<(String, String)>) {
    let mut value = serde_json::to_value(item).unwrap();
    let object = value.as_object_mut().unwrap();
    for key in ["id", "created_at", "updated_at"] {
        object.remove(key);
    }
    let mut links: Vec<(String, String)> = db(a)
        .prepare("SELECT integration, external_id FROM item_links WHERE item_id = ?1")
        .unwrap()
        .query_map([item.id], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    links.sort();
    (value, links)
}

#[test]
fn mg6_c18b_one_pick_for_both_sides() {
    // The Mac's `item_pick_supplier` body.
    let mac = keyed();
    let picked = pick(&mac, "itm_3", None, "PSMT-03", Some("PSMA-03")).unwrap();
    // The phone's start with the same input.
    let a = keyed();
    let phone = Phone::new(&a);
    let (status, body) = phone.start(json!({"kind": "supplier", "supplier_id": "itm_3",
        "folded": null, "sku": "PSMT-03", "title": "PSMT-03 from Manager",
        "item_type": "Chair", "barcode": "PSMA-03"}));
    assert_eq!(status, 200, "{body}");
    let started = item_by_sku(&a, "PSMT-03");
    assert_eq!(row(&a, &started), row(&mac, &picked), "field by field");
}

#[test]
fn mg6_c19a_waking() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![asleep(), two_hits()]);
    a.fake_manager().script(
        WAKE_ROUTE,
        vec![FakeAnswer::Reply(
            200,
            json!({"version": 1, "state": "STARTING", "phase": "SERVER",
                "retry_after_seconds": 3, "estimated_remaining_seconds": null}),
        )],
    );
    a.fake_manager().script(STATUS_ROUTE, vec![ready()]);
    let phone = Phone::new(&a);
    let started = Instant::now();
    let body = phone.search("PSMT");
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "without waiting"
    );
    assert_eq!(body["state"], "waking");
    assert_eq!(body["items"], json!([]));
    a.tick(0).unwrap();
    assert_eq!(phone.search("PSMT")["phase"], "server", "the flow's phase");
    assert_eq!(searches(&a).len(), 1, "a waiting ask sends nothing");
    a.tick(3_000).unwrap();
    assert_eq!(
        a.fake_manager().calls_to(WAKE_ROUTE).len(),
        1,
        "one wake flow"
    );
    let body = phone.search("PSMT");
    assert_eq!(body["state"], "hits");
    assert_eq!(body["items"].as_array().unwrap().len(), 2);
}

#[test]
fn mg6_c19b_a_phone_search_waits_only_while_asked() {
    let a = keyed();
    a.fake_manager().script(SEARCH, vec![asleep()]);
    a.fake_manager().script(WAKE_ROUTE, vec![starting(3)]);
    a.fake_manager()
        .script(STATUS_ROUTE, (0..10).map(|_| starting(3)).collect());
    let phone = Phone::new(&a);
    assert_eq!(phone.search("PSMT")["state"], "waking");
    a.tick(0).unwrap();
    a.tick(3_000).unwrap();
    a.tick(3_000).unwrap();
    let log = logged(|| {
        a.tick(3_000).unwrap();
    });
    assert!(!log.contains("work.wake end"), "still asked 9 s ago: {log}");
    let polled = a.fake_manager().calls_to(STATUS_ROUTE).len();
    assert!(polled >= 1, "the flow goes on");
    let log = logged(|| {
        a.tick(3_000).unwrap();
    });
    assert!(log.contains("work.wake end outcome=nobody"), "{log}");
    a.tick(3_000).unwrap();
    a.tick(3_000).unwrap();
    let after = a.fake_manager().calls_to(STATUS_ROUTE).len();
    assert!(after <= polled + 1, "the flow stopped: {polled} → {after}");
    assert_eq!(searches(&a).len(), 1, "nothing re-sent");
}

#[test]
fn mg6_c19c_the_phones_start_takes_over() {
    let a = launched();
    let before = sent(&a).len();
    let phone = Phone::new(&a);
    let (status, body) = phone.start(supplier_from(Json::Null, "PSMT-03", "PSMA-03", "itm_3"));
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["opened"], true);
    a.tick(1_000).unwrap();
    let new = shape(&sent(&a)[before..]);
    assert_eq!(
        new,
        vec![set(true, "photography_task", Some("PSMT-03"))],
        "one set with takeOver"
    );
}
