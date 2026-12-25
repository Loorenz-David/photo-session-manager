//! CR23·U1 — one set of session actions (`master_plan_corrections.md` §5 SX1–SX7, §4.22; book 10J
//! LV-D26 (1)–(8)): rows CR23·C1–C7, HTTP requests to `TestPhone` (a paired token, `X-PSM-Request`
//! ids), the shared `session_actions` functions the Mac's commands call, the collecting event sink,
//! the store and the log.
//!
//! Fixture: a TestApp whose camera does not shoot through Capture One (the fake camera helper) and
//! a fake shop; sessions A (`PSM-4412` "Armchair", open, active; Main photo 1 with an adjusted
//! preview and no thumbnail), B (`PSM-4413` "Oak table", published) and C (`PSM-4414` "Stool",
//! item barcode `7350012345678`, open; Main photo 1 with a thumbnail file); a paired phone.
//! Tests that switch the active session run in their own process (the switch order is one per
//! process, A10), as do the tests that read the log.
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use futures_util::StreamExt;
use psm_core::{
    domain::{photo::Classification, session::ListFilter},
    events::AppEvent,
    services::requests::RequestOrigin,
};
use psm_integrations::{instant, session_actions};
use psm_testkit::{TestApp, isolation::in_own_process, phone::TestPhone};
use serde_json::{Value, json};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

const BARCODE: &str = "7350012345678";
const THUMB: &[u8] = b"cr23 thumbnail bytes";
const PREVIEW: &[u8] = b"cr23 full adjusted preview bytes";

struct Resp {
    status: u16,
    cache: String,
    body: Vec<u8>,
}
impl Resp {
    fn json(&self) -> Value {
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
fn send(method: &str, url: &str, bearer: &str, body: Option<Value>, request: Option<&str>) -> Resp {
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
        let cache = response
            .headers()
            .get("cache-control")
            .map(|v| v.to_str().unwrap().to_owned())
            .unwrap_or_default();
        let body = response.bytes().await.unwrap().to_vec();
        Resp {
            status,
            cache,
            body,
        }
    })
}

struct Fx {
    a: TestApp,
    phone: TestPhone,
    token: String,
    sa: i64,
    sb: i64,
    sc: i64,
}
impl Fx {
    fn get(&self, path: &str) -> Resp {
        send("GET", &self.phone.url(path), &self.token, None, None)
    }
    fn post(&self, path: &str, body: Option<Value>, request: Option<&str>) -> Resp {
        send("POST", &self.phone.url(path), &self.token, body, request)
    }
    fn active(&self) -> Option<i64> {
        self.a.store().active_session_id().unwrap()
    }
    /// The `PhoneOpenedSession` events the sink collected, in order.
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
    fn handles(&self) -> psm_integrations::AppHandles {
        self.a.app.handles()
    }
}

fn session(a: &TestApp, sku: &str, title: &str, barcode: Option<&str>) -> i64 {
    let id = a
        .items()
        .create_local(sku, title, "Chair", barcode)
        .unwrap()
        .1
        .session
        .id;
    a.clock.advance(1_000);
    id
}

/// A photo of `s` made Main 1 with the given thumbnail and adjusted preview files (written).
fn main_photo(a: &TestApp, s: i64, raw: &str, thumb: Option<&[u8]>, adjusted: Option<&[u8]>) {
    let photo = a.add_photo(s, raw).unwrap();
    let write = |name: &str, bytes: Option<&[u8]>| {
        bytes.map(|bytes| {
            let path = a.dir.path().join(format!("{raw}-{name}.jpg"));
            std::fs::write(&path, bytes).unwrap();
            path.to_string_lossy().into_owned()
        })
    };
    let thumb = write("thumb", thumb);
    let adjusted = write("adjusted", adjusted);
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE photos SET classification='main', position=1, thumbnail_path=?1, \
             adjusted_preview_path=?2 WHERE id=?3",
            rusqlite::params![thumb, adjusted, photo.id],
        )
        .unwrap();
}

fn fixture() -> Fx {
    let a = TestApp::with_camera_and_shop().unwrap();
    let sa = session(&a, "PSM-4412", "Armchair", None);
    let sb = session(&a, "PSM-4413", "Oak table", None);
    let sc = session(&a, "PSM-4414", "Stool", Some(BARCODE));
    a.mark_published(sb).unwrap();
    main_photo(&a, sa, "DSC04412.ARW", None, Some(PREVIEW));
    main_photo(&a, sc, "DSC04414.ARW", Some(THUMB), None);
    a.store().set_active_session_id(Some(sa)).unwrap();
    a.events.0.lock().unwrap().clear();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    Fx {
        a,
        phone,
        token,
        sa,
        sb,
        sc,
    }
}

fn ids(rows: &Value) -> Vec<i64> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_i64().unwrap())
        .collect()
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
    /// The `action.done … subject=sessions …` lines, from `action.done` on.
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

// ---- CR23·C1: search sessions (SX2) ----

#[test]
fn cr23_c1a_search_by_sku_finds_the_session_row() {
    let f = fixture();
    let r = f.get("/api/phone/v1/sessions/search?q=4412");
    assert_eq!(r.status, 200);
    assert_eq!(
        r.json(),
        json!({"rows": [{
            "id": f.sa,
            "sku": "PSM-4412",
            "title": "Armchair",
            "item_type": "Chair",
            "photos": 1,
            "published": false,
            "arranged": false,
            "cover": null,
        }]})
    );
}

#[test]
fn cr23_c1b_search_by_title_finds_a_published_session() {
    let f = fixture();
    let r = f.get("/api/phone/v1/sessions/search?q=oak");
    assert_eq!(r.status, 200);
    let rows = &r.json()["rows"];
    assert_eq!(ids(rows), vec![f.sb]);
    assert_eq!(rows[0]["published"], json!(true));
}

#[test]
fn cr23_c1c_search_by_the_items_barcode() {
    let f = fixture();
    let r = f.get(&format!("/api/phone/v1/sessions/search?q={BARCODE}"));
    assert_eq!(r.status, 200);
    assert_eq!(ids(&r.json()["rows"]), vec![f.sc]);
}

#[test]
fn cr23_c1d_the_macs_sessions_page_finds_by_barcode() {
    let f = fixture();
    let page = session_actions::session_page(
        &f.handles(),
        ListFilter::Open,
        Some(BARCODE.into()),
        None,
        None,
        1,
    )
    .unwrap();
    assert_eq!(page.groups.len(), 1);
    let rows: Vec<i64> = page.groups[0].rows.iter().map(|r| r.id).collect();
    assert_eq!(rows, vec![f.sc]);
}

// ---- CR23·C2: the open sessions and covers (SX3, SX4) ----

#[test]
fn cr23_c2a_open_sessions_newest_first_in_pages_of_25() {
    let a = TestApp::with_camera_and_shop().unwrap();
    let b = session(&a, "PSM-4413", "Oak table", None);
    a.mark_published(b).unwrap();
    let open: Vec<i64> = (0..27)
        .map(|n| session(&a, &format!("PSM-5{n:03}"), &format!("Open {n}"), None))
        .collect();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let r = send(
        "GET",
        &phone.url("/api/phone/v1/sessions?page=1"),
        &token,
        None,
        None,
    );
    assert_eq!(r.status, 200);
    let body = r.json();
    let newest_first: Vec<i64> = open.iter().rev().take(25).copied().collect();
    assert_eq!(ids(&body["rows"]), newest_first);
    assert!(!ids(&body["rows"]).contains(&b));
    assert_eq!(
        (body["page"].clone(), body["pages"].clone()),
        (json!(1), json!(2))
    );
}

#[test]
fn cr23_c2b_the_cover_is_the_thumbnail_with_the_cache_rule() {
    let f = fixture();
    let rows = f.get("/api/phone/v1/sessions/search?q=4414").json()["rows"].clone();
    let v = rows[0]["cover"]
        .as_str()
        .expect("C has a cover token")
        .to_owned();
    let path = format!("/api/phone/v1/sessions/{}/cover", f.sc);
    let versioned = f.get(&format!("{path}?v={v}"));
    assert_eq!(versioned.status, 200);
    assert_eq!(versioned.body, THUMB);
    assert_eq!(versioned.cache, "private, max-age=31536000, immutable");
    let plain = f.get(&path);
    assert_eq!(plain.status, 200);
    assert_eq!(plain.body, THUMB);
    assert_eq!(plain.cache, "no-store");
}

#[test]
fn cr23_c2c_no_thumbnail_no_cover_never_the_preview() {
    let f = fixture();
    let rows = f.get("/api/phone/v1/sessions/search?q=4412").json()["rows"].clone();
    assert_eq!(rows[0]["cover"], Value::Null);
    let r = f.get(&format!("/api/phone/v1/sessions/{}/cover", f.sa));
    assert_eq!(r.status, 404);
    assert_ne!(r.body, PREVIEW);
}

// ---- CR23·C3: open (SX5) ----

#[test]
fn cr23_c3a_open_twice_with_one_id_opens_once() {
    in_own_process(
        module_path!(),
        "cr23_c3a_open_twice_with_one_id_opens_once",
        || {
            let log = Log::capture();
            let f = fixture();
            let path = format!("/api/phone/v1/sessions/{}/open", f.sc);
            let first = f.post(&path, None, Some("p-1"));
            let second = f.post(&path, None, Some("p-1"));
            assert_eq!(f.active(), Some(f.sc));
            for r in [&first, &second] {
                assert_eq!(r.status, 200);
                assert_eq!(r.json()["session"]["id"], json!(f.sc));
                assert!(r.json()["rev"].is_u64(), "{}", r.json());
            }
            let done = log.done();
            assert_eq!(done.len(), 2, "{done:?}");
            assert!(
                matches_ms(
                    &done[1],
                    "action.done kind=session_open subject=sessions request=p-1 ms=",
                    " outcome=ok repeat=true by=phone"
                ),
                "{}",
                done[1]
            );
            assert_eq!(f.phone_events(), vec![Some(f.sc)]);
        },
    );
}

#[test]
fn cr23_c3b_a_remote_items_session_is_not_opened() {
    let f = fixture();
    let remote = crate::h3_bring_back::adopted(&f.a, "PSM-REMOTE", &["r-m1"], &[]).session;
    f.a.remote().ensure_record(remote).unwrap();
    let r = f.post(
        &format!("/api/phone/v1/sessions/{remote}/open"),
        None,
        Some("p-2"),
    );
    assert_eq!((r.status, r.code().as_str()), (409, "remote_item"));
    assert_eq!(f.active(), Some(f.sa));
    assert!(f.phone_events().is_empty());
}

#[test]
fn cr23_c3c_an_unknown_session_is_not_found() {
    let f = fixture();
    let r = f.post("/api/phone/v1/sessions/999999/open", None, Some("p-3"));
    assert_eq!((r.status, r.code().as_str()), (404, "not_found"));
    assert_eq!(f.active(), Some(f.sa));
}

// ---- CR23·C4: leave and finish (SX6) ----

#[test]
fn cr23_c4a_leave_the_active_session() {
    in_own_process(module_path!(), "cr23_c4a_leave_the_active_session", || {
        let f = fixture();
        let r = f.post(
            "/api/phone/v1/session/leave",
            Some(json!({"session_id": f.sa})),
            Some("l-1"),
        );
        assert_eq!(r.status, 200);
        assert_eq!(r.json()["session"], Value::Null);
        assert_eq!(f.active(), None);
        assert_eq!(f.phone_events(), vec![None]);
    });
}

#[test]
fn cr23_c4b_leave_of_another_session_is_refused() {
    let f = fixture();
    let r = f.post(
        "/api/phone/v1/session/leave",
        Some(json!({"session_id": f.sc})),
        Some("l-2"),
    );
    assert_eq!((r.status, r.code().as_str()), (409, "session_changed"));
    assert_eq!(f.active(), Some(f.sa));
    assert!(f.phone_events().is_empty());
}

#[test]
fn cr23_c4c_finish_arranges_then_leaves() {
    in_own_process(
        module_path!(),
        "cr23_c4c_finish_arranges_then_leaves",
        || {
            let f = fixture();
            let r = f.post(
                "/api/phone/v1/session/finish",
                Some(json!({"session_id": f.sa})),
                Some("f-1"),
            );
            assert_eq!(r.status, 200);
            assert_eq!(r.json()["research_queued"], json!(false));
            assert!(
                f.a.store()
                    .session(f.sa)
                    .unwrap()
                    .session
                    .arranged_at
                    .is_some()
            );
            assert_eq!(f.active(), None);
            assert_eq!(f.phone_events(), vec![None]);
        },
    );
}

#[test]
fn cr23_c4d_finish_of_another_session_is_refused() {
    let f = fixture();
    let r = f.post(
        "/api/phone/v1/session/finish",
        Some(json!({"session_id": f.sc})),
        Some("f-2"),
    );
    assert_eq!((r.status, r.code().as_str()), (409, "session_changed"));
    assert!(
        f.a.store()
            .session(f.sc)
            .unwrap()
            .session
            .arranged_at
            .is_none()
    );
    assert_eq!(f.active(), Some(f.sa));
}

// ---- CR23·C5: the Mac's commands on the same actions (SX5, SX6, MF3) ----

#[test]
fn cr23_c5a_the_macs_open_tells_no_phone_event() {
    in_own_process(
        module_path!(),
        "cr23_c5a_the_macs_open_tells_no_phone_event",
        || {
            let f = fixture();
            session_actions::open(&f.handles(), RequestOrigin::Mac, None, f.sc).unwrap();
            assert_eq!(f.active(), Some(f.sc));
            assert!(f.phone_events().is_empty());
        },
    );
}

#[test]
fn cr23_c5b_the_macs_leave_tells_no_phone_event() {
    in_own_process(
        module_path!(),
        "cr23_c5b_the_macs_leave_tells_no_phone_event",
        || {
            let f = fixture();
            f.a.store().set_active_session_id(Some(f.sc)).unwrap();
            session_actions::leave(&f.handles(), RequestOrigin::Mac, None, None).unwrap();
            assert_eq!(f.active(), None);
            assert!(f.phone_events().is_empty());
        },
    );
}

// ---- CR23·C6: one line per action (SX7, IA9) ----

#[test]
fn cr23_c6a_the_phones_open_is_logged() {
    in_own_process(module_path!(), "cr23_c6a_the_phones_open_is_logged", || {
        let log = Log::capture();
        let f = fixture();
        let r = f.post(
            &format!("/api/phone/v1/sessions/{}/open", f.sc),
            None,
            Some("p-1"),
        );
        assert_eq!(r.status, 200);
        let done = log.done();
        assert_eq!(done.len(), 1, "{done:?}");
        assert!(
            matches_ms(
                &done[0],
                "action.done kind=session_open subject=sessions request=p-1 ms=",
                " outcome=ok by=phone"
            ),
            "{}",
            done[0]
        );
    });
}

#[test]
fn cr23_c6b_a_refused_leave_is_logged() {
    in_own_process(module_path!(), "cr23_c6b_a_refused_leave_is_logged", || {
        let log = Log::capture();
        let f = fixture();
        let r = f.post(
            "/api/phone/v1/session/leave",
            Some(json!({"session_id": f.sc})),
            Some("l-2"),
        );
        assert_eq!(r.status, 409);
        let done = log.done();
        assert_eq!(done.len(), 1, "{done:?}");
        assert!(
            matches_ms(
                &done[0],
                "action.done kind=session_leave subject=sessions request=l-2 ms=",
                " outcome=refused:session_changed by=phone"
            ),
            "{}",
            done[0]
        );
    });
}

#[test]
fn cr23_c6c_the_macs_open_is_logged_by_mac() {
    in_own_process(
        module_path!(),
        "cr23_c6c_the_macs_open_is_logged_by_mac",
        || {
            let log = Log::capture();
            let f = fixture();
            session_actions::open(&f.handles(), RequestOrigin::Mac, None, f.sc).unwrap();
            let done = log.done();
            assert_eq!(done.len(), 1, "{done:?}");
            assert!(
                matches_ms(
                    &done[0],
                    "action.done kind=session_open subject=sessions request=- ms=",
                    " outcome=ok by=mac"
                ),
                "{}",
                done[0]
            );
        },
    );
}

// ---- CR23·C7: the feature and no new broadcast (PS1, SX7) ----

#[test]
fn cr23_c7a_hello_offers_sessions() {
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
fn cr23_c7b_a_change_in_a_session_not_active_sends_nothing() {
    let f = fixture();
    let photo =
        f.a.store()
            .photos_in_session(f.sc)
            .unwrap()
            .into_iter()
            .find(|p| p.classification == Classification::Main)
            .unwrap()
            .id;
    let url = f
        .phone
        .ws_url(&format!("/api/phone/v1/ws?pair={}", f.token));
    let after = block(async {
        let (mut ws, _) = connect_async(url).await.unwrap();
        // The text messages that arrive within `window` (the socket's pings are answered while
        // reading and are not counted).
        async fn texts(ws: &mut Ws, window: Duration) -> Vec<String> {
            let end = tokio::time::Instant::now() + window;
            let mut out = Vec::new();
            while let Ok(Some(Ok(message))) = tokio::time::timeout_at(end, ws.next()).await {
                if let Message::Text(t) = message {
                    out.push(t.as_str().to_owned());
                }
            }
            out
        }
        // What the socket sends when it opens (the session, …) is read first.
        texts(&mut ws, Duration::from_millis(800)).await;
        instant::classify(&f.handles(), None, photo, Classification::Condition).unwrap();
        texts(&mut ws, Duration::from_millis(800)).await
    });
    assert_eq!(
        f.a.store().photo(photo).unwrap().classification,
        Classification::Condition
    );
    assert!(after.is_empty(), "{after:?}");
}
