//! CR24·U1 — starting a session on the shared actions (`master_plan_corrections.md` §5 SX8–SX10,
//! §4.22; book 10J LV-D26 (1), (4), (5)): rows CR24·C1–C6, HTTP requests to `TestPhone` (a paired
//! token, `X-PSM-Request` ids), the store, the history, the collecting event sink and the log.
//!
//! Fixture (CR17's shop values): a fake shop with the field `EXT` "Extensions" (an integer);
//! product P (`T-100` "Oak table", barcode `7350000000017`, type "Tables", `EXT` = 2, not linked);
//! the Tables template with the set "Extensions is 2"; product Q (`T-200` "Side lamp", type
//! "Lamps", no rules) adopted with no session; a local item L (`PSM-0500`, with its session); the
//! settings' SKU prefix `PSM` and the shop as the integration; a paired phone; no active session.
//! Tests that switch the active session or read the log run in their own process (A10, P70).
//!
//! DS14·C7 (book 10I MC-MT15): `sessions/start` answers the sequence's page and run (the older
//! page's `open_when_no_fields` and its answer went): [`measured`] adds a Dimension guide (Width)
//! to "Tables" and binds a measuring runtime to the phone's server.
use std::sync::{Arc, Mutex};

use psm_core::services::dimension_guide::DimensionGuideService;
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance, Value},
        property_rule::TestKind,
    },
    events::AppEvent,
    services::{
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::item_pick;
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone, tape::TestTape};
use serde_json::{Value as Json, json};

const SHOP: &str = "shopify";
const EXT: &str = "custom.extensions";
const BARCODE: &str = "7350000000017";

struct Resp {
    status: u16,
    content_type: String,
    cache: String,
    body: Vec<u8>,
}
impl Resp {
    fn json(&self) -> Json {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|_| panic!("not JSON: {}", String::from_utf8_lossy(&self.body)))
    }
    fn code(&self) -> String {
        self.json()["error"]["code"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }
}

fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}

/// One request; `request` is the `X-PSM-Request` value, if any.
fn send(method: &str, url: &str, bearer: &str, body: Option<Json>, request: Option<&str>) -> Resp {
    block(async {
        let client = reqwest::Client::new();
        let mut req = match method {
            "POST" => client.post(url),
            _ => client.get(url),
        }
        .bearer_auth(bearer);
        if let Some(id) = request {
            req = req.header("X-PSM-Request", id);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let response = req.send().await.unwrap();
        let status = response.status().as_u16();
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .map(|v| v.to_str().unwrap().to_owned())
                .unwrap_or_default()
        };
        let content_type = header("content-type");
        let cache = header("cache-control");
        let body = response.bytes().await.unwrap().to_vec();
        Resp {
            status,
            content_type,
            cache,
            body,
        }
    })
}

struct Fx {
    a: TestApp,
    phone: TestPhone,
    token: String,
    /// P's external id.
    p: String,
    /// Q's item id.
    q: i64,
    /// L's session.
    l_session: i64,
}
impl Fx {
    fn get(&self, path: &str) -> Resp {
        send("GET", &self.phone.url(path), &self.token, None, None)
    }
    fn post(&self, path: &str, body: Json, request: Option<&str>) -> Resp {
        send(
            "POST",
            &self.phone.url(path),
            &self.token,
            Some(body),
            request,
        )
    }
    fn active(&self) -> Option<i64> {
        self.a.store().active_session_id().unwrap()
    }
    fn phone_events(&self) -> Vec<Option<i64>> {
        self.a
            .events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter_map(|e| match e {
                AppEvent::PhoneOpenedSession { session_id } => Some(*session_id),
                _ => None,
            })
            .collect()
    }
    /// The items' SKUs and the number of sessions, in the store.
    fn counts(&self) -> (Vec<String>, usize) {
        let items = all_items(&self.a);
        let sessions = items
            .iter()
            .filter(|i| self.a.store().session_for_item(i.id).unwrap().is_some())
            .count();
        (items.into_iter().map(|i| i.sku).collect(), sessions)
    }
    /// The item linked to P (after a start from the shop).
    fn p_item(&self) -> i64 {
        all_items(&self.a)
            .into_iter()
            .find(|i| i.sku == "T-100")
            .expect("P linked")
            .id
    }
    fn p_session(&self) -> i64 {
        self.a
            .store()
            .session_for_item(self.p_item())
            .unwrap()
            .unwrap()
    }
}

/// The app's handles as the Mac's settings give them with a shop configured and the prefix `PSM`.
fn handles(a: &TestApp) -> psm_integrations::AppHandles {
    let mut h = a.app.handles();
    h.settings.integration = Some(json!({"kind": SHOP}));
    h.settings.sku_prefix = Some("PSM".into());
    h
}

fn ext_definition(a: &TestApp) {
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
}

/// A shop product with a type (and `EXT` when given); its external id.
fn product(
    a: &TestApp,
    sku: &str,
    title: &str,
    barcode: Option<&str>,
    item_type: &str,
    ext: Option<i64>,
) -> String {
    let id = a.fake_shop().add_product(sku, title, barcode);
    let mut shop = a.fake_shop().state.lock().unwrap();
    shop.products
        .iter_mut()
        .find(|p| p.external_id == id)
        .unwrap()
        .item_type = Some(item_type.into());
    shop.values.insert(
        id.clone(),
        ext.map(|n| vec![(EXT.to_owned(), json!(n))])
            .unwrap_or_default(),
    );
    id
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

/// DS14·C7: the guide of "Tables" (Width, a decimal of the shop, never measured).
const WIDTH: &str = "custom.width";

/// [`fixture`] with "Tables" measured by a guide (Width) and a measuring runtime on the phone's
/// server; the tape is kept alive with the fixture.
fn measured() -> (Fx, TestTape) {
    let f = fixture();
    f.a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![Definition {
                integration: SHOP.into(),
                key: WIDTH.into(),
                label: "Width".into(),
                core_type: CoreType::Decimal,
                choices: vec![],
                validations: json!({}),
                group: AttributeGroup::Details,
                description: None,
                writable: true,
            }],
        )
        .unwrap();
    DimensionGuideService::new(f.a.store())
        .dimension_add("Tables", WIDTH)
        .unwrap();
    let t = TestTape::start(&f.a);
    f.phone.server.set_measuring(t.runtime.clone());
    (f, t)
}

fn fixture() -> Fx {
    let a = TestApp::with_fake_shop().unwrap();
    ext_definition(&a);
    let p = product(&a, "T-100", "Oak table", Some(BARCODE), "Tables", Some(2));
    tables_with_set(&a);
    let q_product = product(&a, "T-200", "Side lamp", None, "Lamps", None);
    let q = item_pick::adopt(&handles(&a), &q_product).unwrap().id;
    let l_session = a
        .items()
        .create_local("PSM-0500", "Walnut desk", "Tables", None)
        .unwrap()
        .1
        .session
        .id;
    a.store().set_active_session_id(None).unwrap();
    a.events.0.lock().unwrap().clear();
    let phone = TestPhone::start_following(&a, Arc::new(Mutex::new(handles(&a))));
    let token = phone.pair(&a);
    Fx {
        a,
        phone,
        token,
        p,
        q,
        l_session,
    }
}

fn all_items(a: &TestApp) -> Vec<psm_core::domain::item::Item> {
    let mut out = Vec::new();
    a.store()
        .transaction(&mut |tx| {
            out = tx.items()?;
            Ok(())
        })
        .unwrap();
    out
}

fn values(a: &TestApp, item: i64) -> Vec<Value> {
    let mut out = Vec::new();
    a.store()
        .transaction(&mut |tx| {
            out = tx.attribute_values(item)?;
            Ok(())
        })
        .unwrap();
    out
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

fn steps(a: &TestApp, s: i64) -> usize {
    a.app
        .history
        .store()
        .lock()
        .unwrap()
        .get(&s)
        .map_or(0, |l| l.undo.len())
}

/// The start of C2(a): P from the shop.
fn start_p(f: &Fx, request: &str) -> Resp {
    f.post(
        "/api/phone/v1/sessions/start",
        json!({"from": {"kind": "shop", "external_id": f.p}}),
        Some(request),
    )
}

fn ext_field(value: Json) -> Json {
    json!({"key": EXT, "label": "Extensions", "kind": "integer", "choices": [], "unit": null,
        "value": value})
}

// ---- the log (SX7) ----

#[derive(Clone)]
struct LogWriter(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for LogWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
struct Log(Arc<Mutex<Vec<u8>>>);
impl Log {
    fn capture() -> Self {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let target = buf.clone();
        tracing_subscriber::fmt()
            .with_writer(move || LogWriter(target.clone()))
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .try_init()
            .unwrap();
        Self(buf)
    }
    fn done(&self) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        text.lines()
            .filter(|l| l.contains("subject=sessions"))
            .filter_map(|l| l.find("action.done ").map(|i| l[i..].to_owned()))
            .collect()
    }
}
/// `line` is `<prefix><integer><suffix>`.
fn matches_ms(line: &str, prefix: &str, suffix: &str) -> bool {
    line.strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .is_some_and(|ms| !ms.is_empty() && ms.bytes().all(|b| b.is_ascii_digit()))
}

// ---- CR24·C1: the item searches (SX8) ----

#[test]
fn cr24_c1a_a_mac_item_without_a_session_is_found() {
    let f = fixture();
    let r = f.get("/api/phone/v1/items/search?q=T-200");
    assert_eq!(r.status, 200);
    assert_eq!(
        r.json(),
        json!({"items": [{"kind": "item", "item_id": f.q, "sku": "T-200", "title": "Side lamp",
            "item_type": "Lamps", "barcode": null}]})
    );
}

#[test]
fn cr24_c1b_an_item_with_a_session_is_not_an_item_hit() {
    let f = fixture();
    let r = f.get("/api/phone/v1/items/search?q=PSM-0500");
    assert_eq!(r.status, 200);
    assert_eq!(r.json(), json!({"items": []}));
    let rows = f.get("/api/phone/v1/sessions/search?q=PSM-0500").json();
    assert_eq!(rows["rows"][0]["id"], json!(f.l_session));
}

#[test]
fn cr24_c1c_a_shop_product_is_found_by_its_barcode() {
    let f = fixture();
    let r = f.get(&format!("/api/phone/v1/items/search/shop?q={BARCODE}"));
    assert_eq!(r.status, 200);
    assert_eq!(
        r.json(),
        json!({"items": [{"kind": "shop", "external_id": f.p, "sku": "T-100", "title": "Oak table",
            "item_type": "Tables", "barcode": BARCODE}]})
    );
}

// ---- CR24·C2: start (SX9) ----

/// DS14 re-derivation (10I MC-MT15: the phone's "Start shooting" step is replaced by the
/// sequence): the start no longer stops at the set fields; P's set field holds the shop's 2, so
/// nothing is asked and its session opens (`page` `session`, no run: no guide, no runtime).
#[test]
fn cr24_c2a_a_shop_product_with_its_set_field_filled_opens() {
    let f = fixture();
    let r = start_p(&f, "p-1");
    assert_eq!(r.status, 200, "{}", r.json());
    let body = r.json();
    assert_eq!(body["opened"], Json::Null, "the older answer went");
    assert_eq!(body["fields"], Json::Null);
    assert_eq!(body["page"], json!("session"));
    assert_eq!(body["measuring"], Json::Null);
    let item = f.p_item();
    assert_eq!(
        f.a.store()
            .item_link(item, SHOP)
            .unwrap()
            .unwrap()
            .external_id,
        f.p
    );
    assert_eq!(body["session_id"], json!(f.p_session()));
    assert_eq!(f.active(), Some(f.p_session()));
    assert_eq!(f.phone_events(), vec![Some(f.p_session())]);
}

#[test]
fn cr24_c2b_a_mac_item_without_fields_opens_at_once() {
    in_own_process(
        module_path!(),
        "cr24_c2b_a_mac_item_without_fields_opens_at_once",
        || {
            let f = fixture();
            let r = f.post(
                "/api/phone/v1/sessions/start",
                json!({"from": {"kind": "item", "item_id": f.q}}),
                Some("p-2"),
            );
            assert_eq!(r.status, 200, "{}", r.json());
            let q_session = f.a.store().session_for_item(f.q).unwrap().unwrap();
            assert_eq!(r.json()["page"], json!("session"));
            assert_eq!(f.active(), Some(q_session));
            assert_eq!(r.json()["session"]["id"], json!(q_session));
            assert_eq!(f.phone_events(), vec![Some(q_session)]);
        },
    );
}

#[test]
fn cr24_c2c_a_new_item_sent_twice_is_made_once() {
    in_own_process(
        module_path!(),
        "cr24_c2c_a_new_item_sent_twice_is_made_once",
        || {
            let f = fixture();
            let body = json!({"from": {"kind": "new", "sku": "PSM-0501", "title": "",
                "item_type": "Lamps"}});
            let first = f.post("/api/phone/v1/sessions/start", body.clone(), Some("p-9"));
            let second = f.post("/api/phone/v1/sessions/start", body, Some("p-9"));
            for r in [&first, &second] {
                assert_eq!(r.status, 200, "{}", r.json());
                assert_eq!(r.json()["page"], json!("session"));
            }
            let made: Vec<_> = all_items(&f.a)
                .into_iter()
                .filter(|i| i.sku == "PSM-0501")
                .collect();
            assert_eq!(made.len(), 1);
            assert_eq!(
                (made[0].title.as_str(), made[0].item_type.as_str()),
                ("PSM-0501", "Lamps")
            );
            let session = f.a.store().session_for_item(made[0].id).unwrap();
            assert!(session.is_some());
            assert_eq!(first.json()["session_id"], json!(session.unwrap()));
        },
    );
}

#[test]
fn cr24_c2d_a_taken_sku_is_a_collision_and_nothing_is_made() {
    let f = fixture();
    let before = f.counts();
    let r = f.post(
        "/api/phone/v1/sessions/start",
        json!({"from": {"kind": "new", "sku": "PSM-0500", "title": "", "item_type": "Lamps"}}),
        Some("p-3"),
    );
    assert_eq!(r.status, 409);
    assert_eq!(r.code(), "sku_collision");
    assert_eq!(f.counts(), before);
}

// ---- DS14·C7: the start answers the sequence's page and run (10I MC-MT15) ----

/// The phone's start for P (a shop product of type "Tables", Width never measured).
#[test]
fn ds14_c7a_a_start_for_an_item_answers_its_page_and_run() {
    let (f, _t) = measured();
    let r = start_p(&f, "p-7");
    assert_eq!(r.status, 200, "{}", r.json());
    let body = r.json();
    let session = f.p_session();
    assert_eq!(body["session_id"], json!(session));
    assert_eq!(body["page"], json!("dimensions"));
    let run = &body["measuring"]["run"];
    assert_eq!(run["session_id"], json!(session));
    assert_eq!(run["page"], json!("dimensions"));
    assert_eq!(run["origin"], json!("new_session"));
    assert_eq!(run["views"]["phones"].as_array().unwrap().len(), 1, "{run}");
    assert_eq!(f.active(), Some(session));
}

/// L already has its session: the start opens that one, and makes no second.
#[test]
fn ds14_c7b_a_start_for_an_existing_sessions_item_opens_that_session() {
    let (f, _t) = measured();
    let l_item =
        f.a.store()
            .session(f.l_session)
            .unwrap()
            .session
            .item_id
            .unwrap();
    let before = f.counts();
    let r = f.post(
        "/api/phone/v1/sessions/start",
        json!({"from": {"kind": "item", "item_id": l_item}}),
        Some("p-8"),
    );
    assert_eq!(r.status, 200, "{}", r.json());
    let body = r.json();
    assert_eq!(body["session_id"], json!(f.l_session));
    assert_eq!(f.counts(), before, "no second session");
    assert_eq!(body["page"], json!("dimensions"));
    assert_eq!(body["measuring"]["run"]["session_id"], json!(f.l_session));
    assert_eq!(f.active(), Some(f.l_session));
}

/// A remote item's session is refused as today: nothing opens, no run.
#[test]
fn ds14_c7c_a_start_for_a_remote_item_is_refused_as_today() {
    let (f, t) = measured();
    let remote = crate::h3_bring_back::adopted(&f.a, "PSM-REMOTE", &["r-m1"], &[]).session;
    f.a.remote().ensure_record(remote).unwrap();
    let item =
        f.a.store()
            .session(remote)
            .unwrap()
            .session
            .item_id
            .unwrap();
    f.a.events.0.lock().unwrap().clear();
    let r = f.post(
        "/api/phone/v1/sessions/start",
        json!({"from": {"kind": "item", "item_id": item}}),
        Some("p-9"),
    );
    assert_eq!((r.status, r.code().as_str()), (409, "remote_item"));
    assert_eq!(f.active(), None);
    assert!(f.phone_events().is_empty());
    assert!(t.runtime.snapshot().run.is_none());
}

// ---- CR24·C3: the set fields (SX10) ----

/// DS14 re-derivation: the start's answer no longer carries the fields (the step that showed them
/// went); the session's fields read as the older answer gave them.
#[test]
fn cr24_c3a_the_fields_read_after_the_start() {
    let f = fixture();
    start_p(&f, "p-1");
    let r = f.get(&format!("/api/phone/v1/sessions/{}/fields", f.p_session()));
    assert_eq!(r.status, 200);
    assert_eq!(
        r.json(),
        json!({"fields": [ext_field(json!(2))], "set_in_use": "Extensions is 2"})
    );
}

#[test]
fn cr24_c3b_a_field_written_twice_with_one_id_is_written_once() {
    let f = fixture();
    start_p(&f, "p-1");
    let (item, session) = (f.p_item(), f.p_session());
    let steps_before = steps(&f.a, session);
    let path = format!("/api/phone/v1/sessions/{session}/fields/{EXT}");
    let first = f.post(&path, json!({"value": 3}), Some("p-4"));
    let second = f.post(&path, json!({"value": 3}), Some("p-4"));
    for r in [&first, &second] {
        assert_eq!(r.status, 200, "{}", r.json());
        assert_eq!(r.json()["field"]["value"], json!(3));
        assert_eq!(r.json()["set_in_use"], Json::Null);
    }
    let ext = row(&f.a, item, EXT).unwrap();
    assert_eq!(
        (ext.json(), ext.provenance),
        (Some(json!(3)), Provenance::Human)
    );
    assert_eq!(steps(&f.a, session), steps_before + 1);
}

#[test]
fn cr24_c3c_a_null_value_clears_the_field() {
    let f = fixture();
    start_p(&f, "p-1");
    let (item, session) = (f.p_item(), f.p_session());
    let path = format!("/api/phone/v1/sessions/{session}/fields/{EXT}");
    f.post(&path, json!({"value": 3}), Some("p-4"));
    let r = f.post(&path, json!({"value": null}), Some("p-5"));
    assert_eq!(r.status, 200, "{}", r.json());
    assert_eq!(r.json()["field"]["value"], Json::Null);
    assert!(!row(&f.a, item, EXT).unwrap().is_live());
}

#[test]
fn cr24_c3d_a_key_that_is_not_a_set_field_is_refused() {
    let f = fixture();
    start_p(&f, "p-1");
    let (item, session) = (f.p_item(), f.p_session());
    let title_before = f.a.store().item(item).unwrap().title;
    let rows_before = values(&f.a, item);
    let r = f.post(
        &format!("/api/phone/v1/sessions/{session}/fields/title"),
        json!({"value": "Changed"}),
        Some("p-6"),
    );
    assert_eq!(r.status, 400);
    assert_eq!(r.code(), "invalid_value");
    assert_eq!(f.a.store().item(item).unwrap().title, title_before);
    assert_eq!(values(&f.a, item), rows_before);
}

// ---- CR24·C4: New item (SX8, MC-22) ----

#[test]
fn cr24_c4a_new_item_offers_the_next_sku_and_the_shops_types() {
    let f = fixture();
    let r = f.get("/api/phone/v1/items/new");
    assert_eq!(r.status, 200);
    assert_eq!(
        r.json(),
        json!({"sku": "PSM-0501", "types": ["Lamps", "Tables"], "types_failed": false})
    );
}

#[test]
fn cr24_c4b_without_a_shop_the_types_failed() {
    let a = TestApp::new().unwrap();
    let mut h = a.app.handles();
    h.settings.sku_prefix = Some("PSM".into());
    let phone = TestPhone::start_following(&a, Arc::new(Mutex::new(h)));
    let token = phone.pair(&a);
    let r = send(
        "GET",
        &phone.url("/api/phone/v1/items/new"),
        &token,
        None,
        None,
    );
    assert_eq!(r.status, 200);
    let body = r.json();
    assert_eq!(
        (body["types"].clone(), body["types_failed"].clone()),
        (json!([]), json!(true))
    );
}

// ---- CR24·C5: hello and the decoder's file (PS1, PS11) ----

#[test]
fn cr24_c5a_hello_offers_start_session() {
    let f = fixture();
    let r = f.get("/api/phone/v1/hello");
    assert_eq!(r.status, 200);
    assert_eq!(
        r.json()["features"],
        json!([
            "live",
            "capture",
            "focus",
            "current_shot",
            "move",
            "sessions",
            "start_session",
            "measuring",
            // SC1: the wide plate.
            "plates",
            // DS12: New session's sequence (appended last).
            "session_sequence"
        ])
    );
}

#[test]
fn cr24_c5b_a_wasm_asset_is_served_as_application_wasm() {
    let f = fixture();
    std::fs::write(
        f.phone.web_root().join("assets/zx.wasm"),
        b"\0asm\x01\0\0\0",
    )
    .unwrap();
    let r = f.get("/assets/zx.wasm");
    assert_eq!(r.status, 200);
    assert_eq!(r.content_type, "application/wasm");
    assert_eq!(r.cache, "public, max-age=31536000, immutable");
}

// ---- CR24·C6: the log (SX7) ----

#[test]
fn cr24_c6a_start_logs_one_action_line() {
    in_own_process(
        module_path!(),
        "cr24_c6a_start_logs_one_action_line",
        || {
            let log = Log::capture();
            let f = fixture();
            assert_eq!(start_p(&f, "p-1").status, 200);
            let done = log.done();
            assert_eq!(done.len(), 1, "{done:?}");
            assert!(
                matches_ms(
                    &done[0],
                    "action.done kind=session_start subject=sessions request=p-1 ms=",
                    " outcome=ok by=phone"
                ),
                "{}",
                done[0]
            );
        },
    );
}

#[test]
fn cr24_c6b_a_field_write_logs_one_action_line() {
    in_own_process(
        module_path!(),
        "cr24_c6b_a_field_write_logs_one_action_line",
        || {
            let log = Log::capture();
            let f = fixture();
            start_p(&f, "p-1");
            let path = format!("/api/phone/v1/sessions/{}/fields/{EXT}", f.p_session());
            assert_eq!(f.post(&path, json!({"value": 3}), Some("p-4")).status, 200);
            let done: Vec<String> = log
                .done()
                .into_iter()
                .filter(|l| l.contains("kind=session_field_set"))
                .collect();
            assert_eq!(done.len(), 1, "{done:?}");
            assert!(
                matches_ms(
                    &done[0],
                    "action.done kind=session_field_set subject=sessions request=p-4 ms=",
                    " outcome=ok by=phone"
                ),
                "{}",
                done[0]
            );
        },
    );
}
