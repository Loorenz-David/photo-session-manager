//! CR16·U1 — framing held on the exposure (`master_plan_corrections.md` §5 QF1–QF6; book 10J LV-D24
//! (4)): rows CR16·C1–C7 (C2(d) is the desktop command's inline test) at the phone's routes
//! (`TestPhone`), the Mac's template view, the store and the arrival.
//!
//! Fixture (CR14's): template "Chair" with containers A final 1 shoot 2, B final 2 shoot 1, C final 3
//! shoot 3; templated session S active; the current shot is B, whose presets are 1:1 with zoom 20 %
//! at frame position {x: 30, y: 70}; the direct camera. `live` publishes one 1024 × 680 frame `J`.
use std::sync::{Arc, Mutex};

use psm_core::{
    domain::{
        camera::{CaptureId, ExposureInitiator, ExposureObserved, FIFO_WINDOW_MS, Link},
        composition::{
            CompositionKind, CompositionState, CompositionValues, Frame, Orientation, Origin, Shape,
        },
        live::{CameraFrame, PublishOutcome},
        template::{FramePosition, HeldFraming, Presets, Template},
    },
    mechanisms::{composition::default_rect, template::zoomed},
    ports::{camera::CaptureSink, clock::Clock},
    services::{
        phone_view::{PhoneComposition, PhoneSession, phone_view},
        template_placement,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{
    TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, isolation::in_own_process, phone::TestPhone,
};
use serde_json::{Value, json};

/// B's presets: 1:1, zoom 20 % at {30, 70}.
const ZOOM: u8 = 20;
const AT: FramePosition = FramePosition { x: 30, y: 70 };

/// (app, session S, B)
fn fixture() -> (TestApp, i64, i64) {
    let a = TestApp::with_camera().unwrap();
    let templates = || {
        TemplatesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            a.app.paths.root.join("templates"),
        )
    };
    let t = templates().create("Chair").unwrap();
    let t = (0..3).fold(t, |t: Template, _| {
        templates().container_add(t.id, None).unwrap()
    });
    let ids = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    templates()
        .shooting_order_set(t.id, &[ids[1], ids[0], ids[2]])
        .unwrap();
    templates()
        .container_presets_set(
            ids[1],
            Presets {
                split: false,
                shape: Some(Shape::Square),
                zoom: ZOOM,
                frame_position: AT,
                look: None,
                cleanup: None,
            },
        )
        .unwrap();
    let s = a
        .items()
        .create_local("CR16-U1", "CR16-U1", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    (a, s, ids[1])
}
/// The camera reports a shutter (camera-initiated).
fn expose(a: &TestApp, n: u32) -> i64 {
    a.ledger()
        .exposure_observed(ExposureObserved {
            capture_id: Some(CaptureId(format!("cr16-{n}"))),
            at: a.clock.now_ms(),
            initiated: ExposureInitiator::Camera,
            provisional: false,
            requested_at: None,
        })
        .unwrap()
}
/// The shutter's file is filed, not yet taken in.
fn file(a: &TestApp, n: u32) -> String {
    a.file_photo(&format!("DSC{n:05}.ARW")).unwrap()
}
/// The filed file is taken in: its photo exists.
fn arrive(a: &TestApp, path: &str) {
    a.take_in_photo(path).unwrap();
}
fn photo_id(a: &TestApp, s: i64, path: &str) -> i64 {
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
        .id
}
/// The hub's source starts and one 1024 × 680 frame `J` arrives.
fn live(a: &TestApp) {
    a.live_hub().source_started(Link::Wireless, 1);
    match a.live_hub().publish(CameraFrame {
        source: 1,
        frame_no: 1,
        width: 1024,
        height: 680,
        jpeg: SyntheticJpeg::rgb(1024, 680, [30, 120, 200]),
        link: Link::Wireless,
    }) {
        PublishOutcome::Forwarded { .. } => {}
        other => panic!("{other:?}"),
    }
}
fn view(a: &TestApp, s: i64) -> PhoneSession {
    phone_view(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        Shape::Square,
        Some(s),
        a.clock.now_ms(),
    )
    .unwrap()
    .session
    .unwrap()
}
/// `FRAMING`: a 1:1 framing on the 1024 × 680 frame.
fn framing() -> Value {
    json!({
        "kind": "normal", "shape": "1:1", "orientation": "named", "quarter_turns": 0,
        "flip": "none", "straighten": 0.0,
        "rect": {"x": 0.3, "y": 0.1, "w": 0.4 * 680.0 / 1024.0, "h": 0.4},
    })
}
fn framing_values() -> CompositionValues {
    serde_json::from_value(framing()).unwrap()
}
/// The values part of a phone composition (its frame and state left out).
fn values_of(c: &PhoneComposition) -> CompositionValues {
    CompositionValues {
        kind: c.kind,
        shape: c.shape,
        orientation: c.orientation,
        quarter_turns: c.quarter_turns,
        flip: c.flip,
        straighten: c.straighten,
        rect: c.rect,
    }
}
/// The values part of a phone composition in JSON.
fn values_json(c: &Value) -> CompositionValues {
    let mut c = c.clone();
    let object = c.as_object_mut().unwrap();
    object.remove("frame");
    object.remove("state");
    serde_json::from_value(c).unwrap()
}
/// C1(a)'s start: `zoomed(default_rect(normal, 1:1, named, 1024 × 680), 20, {30, 70})`.
fn start() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: psm_core::domain::composition::Flip::None,
        straighten: 0.0,
        rect: zoomed(
            default_rect(
                CompositionKind::Normal,
                Shape::Square,
                Orientation::Named,
                Frame { w: 1024, h: 680 },
            ),
            ZOOM,
            AT,
        ),
    }
}
/// Capture One's preview (the arrival's request), completed with a `w` × `h` JPEG.
fn capture_one_preview(a: &TestApp, w: u32, h: u32) {
    let job = a
        .fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .unwrap()
        .0
        .clone();
    a.complete_render_with(&job, &SyntheticJpeg::rgb(w, h, [200, 100, 50]))
        .unwrap();
}
fn held_row(a: &TestApp, exposure: i64) -> Option<psm_core::domain::camera::HeldFramingRow> {
    let mut row = None;
    a.store()
        .transaction(&mut |tx| {
            row = tx.held_framing(exposure)?;
            Ok(())
        })
        .unwrap();
    row
}

/// An HTTP answer: status and JSON body.
struct Got {
    status: u16,
    body: Value,
}
fn send(method: &str, url: &str, body: Option<Value>, request: Option<&str>) -> Got {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let client = reqwest::Client::new();
        let mut r = match method {
            "POST" => client.post(url),
            _ => client.get(url),
        };
        if let Some(id) = request {
            r = r.header("X-PSM-Request", id);
        }
        if let Some(body) = body {
            r = r.json(&body);
        }
        let response = r.send().await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.bytes().await.unwrap();
        Got {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    })
}
struct Phone {
    phone: TestPhone,
    token: String,
}
impl Phone {
    fn start(a: &TestApp) -> Self {
        let phone = TestPhone::start(a);
        let token = phone.pair(a);
        Self { phone, token }
    }
    fn url(&self, path: &str) -> String {
        self.phone.url(&format!("{path}?pair={}", self.token))
    }
    fn session(&self) -> Value {
        let got = send("GET", &self.url("/api/phone/v1/session"), None, None);
        assert_eq!(got.status, 200);
        got.body["session"].clone()
    }
    fn post(&self, path: &str, body: Value, request: Option<&str>) -> Got {
        send("POST", &self.url(path), Some(body), request)
    }
    /// QF4: `POST /exposures/<e>/composition`.
    fn save(&self, s: i64, e: i64, revision: i64, values: Value, request: Option<&str>) -> Got {
        self.post(
            &format!("/api/phone/v1/exposures/{e}/composition"),
            json!({"session_id": s, "revision": revision, "values": values}),
            request,
        )
    }
}
/// The shot of `container` in a phone view (JSON).
fn shot_json(v: &Value, container: i64) -> Value {
    v["shots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["container_id"] == json!(container))
        .unwrap()
        .clone()
}
/// The phone's image of `photo` wherever it shows in a view (JSON).
fn image_json(v: &Value, photo: i64) -> Value {
    let shots = v["shots"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s.get("photo").cloned());
    let groups = ["extras", "condition"]
        .iter()
        .flat_map(|g| v[g].as_array().cloned().unwrap_or_default());
    shots
        .chain(groups)
        .filter(|i| !i.is_null())
        .find(|i| i["photo_id"] == json!(photo))
        .unwrap()
}

/// A process-wide log capture (lines written on the phone server's threads too); use only inside
/// `in_own_process`.
struct Log(Arc<Mutex<Vec<u8>>>);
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
    /// The lines that contain `<name> `, from `name` on.
    fn lines(&self, name: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        let needle = format!("{name} ");
        text.lines()
            .filter_map(|l| l.find(&needle).map(|i| l[i..].to_owned()))
            .collect()
    }
}

// ---- CR16·C1: the start (QF2, QF3) ----

#[test]
fn cr16_c1a_the_shot_on_its_way_offers_the_start_on_the_quick_frame() {
    let (a, _, cb) = fixture();
    live(&a);
    let e = expose(&a, 1);
    let phone = Phone::start(&a);
    let shot = shot_json(&phone.session(), cb);
    assert_eq!(shot["quick"]["exposure_id"], json!(e));
    let composition = &shot["quick"]["composition"];
    assert_eq!(composition["frame"], json!({"w": 1024, "h": 680}));
    assert_eq!(composition["shape"], json!("1:1"));
    assert_eq!(values_json(composition), start());
    assert_eq!(shot["quick"]["revision"], json!(0));
}

#[test]
fn cr16_c1b_the_start_is_what_the_photo_gets_at_arrival() {
    let (a, s, cb) = fixture();
    live(&a);
    expose(&a, 1);
    let shot = view(&a, s)
        .shots
        .into_iter()
        .find(|shot| shot.container_id == cb)
        .unwrap();
    let started = values_of(shot.quick.unwrap().composition.as_ref().unwrap());
    let raw = file(&a, 1);
    arrive(&a, &raw);
    let p = photo_id(&a, s, &raw);
    assert_eq!(a.composition(p).unwrap().values().unwrap(), started);
}

#[test]
fn cr16_c1c_the_macs_view_gives_the_framing_of_the_shot_on_its_way() {
    let (a, s, _) = fixture();
    live(&a);
    expose(&a, 1);
    let v = template_placement::session_view_at(a.store(), a.clock.now_ms(), s).unwrap();
    assert_eq!(
        v.incoming[0].framing,
        Some(HeldFraming {
            frame: Frame { w: 1024, h: 680 },
            values: start(),
            revision: 0,
        })
    );
}

// ---- CR16·C2: saving before the photo (QF4) ----

/// C1(a) and the phone: (app, s, B, exposure, phone).
fn on_its_way() -> (TestApp, i64, i64, i64, Phone) {
    let (a, s, cb) = fixture();
    live(&a);
    let e = expose(&a, 1);
    let phone = Phone::start(&a);
    (a, s, cb, e, phone)
}

#[test]
fn cr16_c2a_a_save_before_arrival_is_held_on_the_exposure() {
    in_own_process(
        module_path!(),
        "cr16_c2a_a_save_before_arrival_is_held_on_the_exposure",
        || {
            let log = Log::capture();
            let (_a, s, cb, e, phone) = on_its_way();
            let got = phone.save(s, e, 0, framing(), Some("q-1"));
            assert_eq!(got.status, 200, "{}", got.body);
            assert_eq!(got.body["revision"], json!(1));
            assert!(got.body["rev"].is_u64());
            let shot = shot_json(&got.body["session"], cb);
            assert_eq!(values_json(&shot["quick"]["composition"]), framing_values());
            assert_eq!(shot["quick"]["revision"], json!(1));
            assert_eq!(
                log.lines("quick.framing_saved"),
                vec![format!("quick.framing_saved exposure={e} revision=1")]
            );
        },
    );
}

#[test]
fn cr16_c2b_a_stale_revision_is_refused() {
    let (a, s, _, e, phone) = on_its_way();
    assert_eq!(phone.save(s, e, 0, framing(), None).status, 200);
    let mut other = framing();
    other["rect"]["x"] = json!(0.1);
    let got = phone.save(s, e, 0, other, None);
    assert_eq!(got.status, 409);
    assert_eq!(got.body["error"]["code"], json!("composition_changed"));
    let row = held_row(&a, e).unwrap();
    assert_eq!((row.values, row.revision), (framing_values(), 1));
}

#[test]
fn cr16_c2c_invalid_values_are_refused_and_nothing_is_stored() {
    let (a, s, _, e, phone) = on_its_way();
    let mut bad = framing();
    bad["rect"]["w"] = json!(1.2);
    let got = phone.save(s, e, 0, bad, None);
    assert_eq!(got.status, 400);
    assert_eq!(got.body["error"]["code"], json!("composition_invalid"));
    assert_eq!(held_row(&a, e), None);
}

// ---- CR16·C3: carried at arrival (QF5) ----

/// C2(a), then the file filed and taken in (Capture One has the image, so its preview request is
/// issued, not completed). (app, s, B, exposure, photo, phone)
fn carried() -> (TestApp, i64, i64, i64, i64, Phone) {
    let (a, s, cb, e, phone) = on_its_way();
    let got = phone.save(s, e, 0, framing(), Some("q-1"));
    assert_eq!(got.status, 200, "{}", got.body);
    let raw = file(&a, 1);
    a.fake.add_image(&raw, &["v1"], false);
    arrive(&a, &raw);
    let p = photo_id(&a, s, &raw);
    (a, s, cb, e, p, phone)
}

#[test]
fn cr16_c3a_the_held_framing_becomes_the_photos_at_arrival() {
    in_own_process(
        module_path!(),
        "cr16_c3a_the_held_framing_becomes_the_photos_at_arrival",
        || {
            let log = Log::capture();
            let (a, _, _, e, p, phone) = carried();
            let c = a.composition(p).unwrap();
            assert_eq!(c.values().unwrap(), framing_values());
            assert_eq!(c.origin, Origin::User);
            assert!(a.store().photo_place_row(p).unwrap().unwrap().frame_by_hand);
            let image = image_json(&phone.session(), p);
            assert!(image["composition"].is_object(), "{image}");
            assert_eq!(image["exposure_id"], json!(e));
            assert_eq!(
                log.lines("quick.framing_carried"),
                vec![format!("quick.framing_carried exposure={e} photo={p}")]
            );
        },
    );
}

#[test]
fn cr16_c3b_capture_ones_frame_keeps_the_carried_framing() {
    let (a, _, _, _, p, _) = carried();
    capture_one_preview(&a, 2400, 1600);
    let c = a.composition(p).unwrap();
    let f = c.fingerprint.as_ref().unwrap();
    assert_eq!((f.frame.w, f.frame.h), (2400, 1600));
    assert_eq!(c.origin, Origin::User);
    assert_eq!(c.state, CompositionState::Ok);
    let r = c.rect.unwrap();
    let want = framing_values().rect;
    assert!(((r.x + r.w / 2.0) - (want.x + want.w / 2.0)).abs() <= 0.001);
    assert!(((r.y + r.h / 2.0) - (want.y + want.h / 2.0)).abs() <= 0.001);
    assert!(((r.w * 2400.0) / (r.h * 1600.0) - 1.0).abs() <= 0.001);
}

// ---- CR16·C4: a late match (QF3, QP4) ----

#[test]
fn cr16_c4a_a_late_match_holds_nothing_the_photo_is_framed_by_its_own_routes() {
    let (a, s, _) = fixture();
    live(&a);
    let raw = file(&a, 2);
    arrive(&a, &raw);
    let p = photo_id(&a, s, &raw);
    let e = expose(&a, 2);
    let phone = Phone::start(&a);
    let v = phone.session();
    let image = image_json(&v, p);
    assert_eq!(image["quick"], json!(true));
    assert!(image["composition"].is_object(), "{image}");
    let held: Vec<&Value> = v["shots"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|shot| shot["quick"]["exposure_id"] == json!(e))
        .collect();
    assert!(held.is_empty(), "{v}");
}

// ---- CR16·C5: a save after arrival (QF4 (d)) ----

/// C1(a), the file filed and taken in with no save. (app, s, exposure, photo, phone)
fn arrived_unsaved() -> (TestApp, i64, i64, i64, Phone) {
    let (a, s, _, e, phone) = on_its_way();
    let raw = file(&a, 1);
    arrive(&a, &raw);
    let p = photo_id(&a, s, &raw);
    (a, s, e, p, phone)
}

#[test]
fn cr16_c5a_a_save_that_lands_after_arrival_goes_to_the_photo() {
    let (a, s, e, p, phone) = arrived_unsaved();
    let at_arrival = a.composition(p).unwrap().revision;
    let got = phone.save(s, e, 0, framing(), None);
    assert_eq!(got.status, 200, "{}", got.body);
    let c = a.composition(p).unwrap();
    assert_eq!(c.values().unwrap(), framing_values());
    assert_eq!(c.revision, at_arrival + 1);
    assert_eq!(got.body["revision"], json!(c.revision));
}

#[test]
fn cr16_c5b_a_photo_framed_after_arrival_keeps_its_framing() {
    let (a, s, e, p, phone) = arrived_unsaved();
    let other = json!({
        "kind": "normal", "shape": "1:1", "orientation": "named", "quarter_turns": 0,
        "flip": "none", "straighten": 0.0,
        "rect": {"x": 0.1, "y": 0.2, "w": 0.5 * 680.0 / 1024.0, "h": 0.5},
    });
    let revision = a.composition(p).unwrap().revision;
    let got = phone.post(
        &format!("/api/phone/v1/photos/{p}/composition"),
        json!({"session_id": s, "revision": revision, "values": other}),
        None,
    );
    assert_eq!(got.status, 200, "{}", got.body);
    let got = phone.save(s, e, 0, framing(), None);
    assert_eq!(got.status, 409);
    assert_eq!(got.body["error"]["code"], json!("composition_changed"));
    assert_eq!(
        a.composition(p).unwrap().values().unwrap(),
        serde_json::from_value::<CompositionValues>(other).unwrap()
    );
}

// ---- CR16·C6: retention (QF6) ----

#[test]
fn cr16_c6a_a_retakes_new_shot_starts_from_the_shots_framing() {
    let (a, s, cb, _, _, phone) = carried();
    let got = phone.post(
        "/api/phone/v1/retake",
        json!({"session_id": s, "container_id": cb}),
        None,
    );
    assert_eq!(got.status, 200, "{}", got.body);
    live(&a);
    let e3 = expose(&a, 3);
    let shot = view(&a, s)
        .shots
        .into_iter()
        .find(|shot| shot.container_id == cb)
        .unwrap();
    let quick = shot.quick.unwrap();
    assert_eq!(quick.exposure_id, e3);
    assert_eq!(values_of(quick.composition.as_ref().unwrap()), start());
    assert_eq!(quick.revision, 0);
}

#[test]
fn cr16_c6b_a_file_that_never_comes_takes_its_held_framing_with_it() {
    let (a, s, _, e, phone) = on_its_way();
    assert_eq!(phone.save(s, e, 0, framing(), None).status, 200);
    a.clock.advance(FIFO_WINDOW_MS + 1);
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let target = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || LogWriter(target.clone()))
        .without_time()
        .with_ansi(false)
        .finish();
    psm_testkit::logs::keep_log_sites_interested();
    tracing::subscriber::with_default(subscriber, || expose(&a, 4));
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    assert!(
        text.lines()
            .any(|l| l.ends_with(&format!("quick.dropped exposure={e} reason=never_came"))),
        "{text}"
    );
    assert_eq!(held_row(&a, e), None);
    let got = phone.save(s, e, 1, framing(), None);
    assert_eq!(got.status, 404);
    assert_eq!(got.body["error"]["code"], json!("not_found"));
}

// ---- CR16·C7: an older database (QF1) ----

#[test]
fn cr16_c7a_an_older_database_gets_the_table_at_the_next_start() {
    let (mut a, s, cb) = fixture();
    {
        let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        conn.execute("DROP TABLE held_framings", []).unwrap();
    }
    a.kill_and_restart().unwrap();
    {
        let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='held_framings')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(exists);
    }
    live(&a);
    let e = expose(&a, 5);
    let phone = Phone::start(&a);
    let got = phone.save(s, e, 0, framing(), Some("q-7"));
    assert_eq!(got.status, 200, "{}", got.body);
    assert_eq!(got.body["revision"], json!(1));
    let shot = shot_json(&got.body["session"], cb);
    assert_eq!(values_json(&shot["quick"]["composition"]), framing_values());
    assert_eq!(shot["quick"]["revision"], json!(1));
}
