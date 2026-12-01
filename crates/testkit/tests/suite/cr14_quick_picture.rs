//! CR14·U1 — the quick picture kept, stored, passed on and served (`master_plan_corrections.md`
//! §5 QP1–QP4, QP6; book 10J LV-D23 (3)): rows CR14·C1–C6 at the ledger, the phone's routes
//! (`TestPhone`), the Mac's template view and the store.
//!
//! Fixture (as `lv9_phone_incoming.rs`): template "Chair" with containers A final 1 shoot 2, B
//! final 2 shoot 1, C final 3 shoot 3; templated session S active; the current shot is B; the
//! direct camera. `live` starts the hub's source and publishes one frame `J` (a 1024 × 680 JPEG).
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use psm_core::{
    domain::{
        camera::{
            CaptureId, ExposureInitiator, ExposureObserved, FIFO_WINDOW_MS, Link, QUICK_KEEP_MS,
        },
        composition::{CompositionState, FrameSource, Origin, Shape},
        live::{CameraFrame, PublishOutcome},
        template::{IncomingShot, Template},
    },
    ports::{camera::CaptureSink, clock::Clock},
    services::{
        phone_view::{PhoneSession, phone_view},
        quick_pictures::QuickPictures,
        template_placement,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, phone::TestPhone};
use serde_json::{Value, json};

/// (app, session S, [A, B, C])
fn fixture() -> (TestApp, i64, [i64; 3]) {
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
    let s = a
        .items()
        .create_local("CR14-U1", "CR14-U1", "Chair", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    (a, s, ids)
}
/// The camera reports a shutter (camera-initiated: the camera body's own button).
fn expose(a: &TestApp, n: u32) -> i64 {
    a.ledger()
        .exposure_observed(ExposureObserved {
            capture_id: Some(CaptureId(format!("cr14-{n}"))),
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
/// The hub's source starts and one frame of `jpeg` arrives; returns its `seq`.
fn live(a: &TestApp, w: u16, h: u16, jpeg: &[u8]) -> u64 {
    a.live_hub().source_started(Link::Wireless, 1);
    match a.live_hub().publish(CameraFrame {
        source: 1,
        frame_no: 1,
        width: w,
        height: h,
        jpeg: jpeg.to_vec(),
        link: Link::Wireless,
    }) {
        PublishOutcome::Forwarded { seq } => seq,
        other => panic!("{other:?}"),
    }
}
/// `J`: the live frame, a 1024 × 680 JPEG.
fn j() -> Vec<u8> {
    SyntheticJpeg::rgb(1024, 680, [30, 120, 200])
}
/// Capture One's preview, a JPEG of `w` × `h`.
fn jpeg(w: u32, h: u32) -> Vec<u8> {
    SyntheticJpeg::rgb(w, h, [200, 100, 50])
}
fn quick_dir(a: &TestApp) -> PathBuf {
    a.app.paths.root.join("quick")
}
fn quick_file(a: &TestApp, exposure: i64) -> PathBuf {
    quick_dir(a).join(format!("{exposure}.jpg"))
}
fn quick(a: &TestApp) -> QuickPictures {
    QuickPictures::new(a.app.store.clone(), quick_dir(a))
}
fn quick_files(a: &TestApp) -> Vec<String> {
    std::fs::read_dir(quick_dir(a))
        .map(|dir| {
            dir.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl Clone for LogBytes {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// Runs `f` with the log lines it writes collected (P70's thread-scoped capture).
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    (value, text)
}
/// The lines of `text` that contain `needle`.
fn lines<'t>(text: &'t str, needle: &str) -> Vec<&'t str> {
    text.lines().filter(|l| l.contains(needle)).collect()
}

/// An HTTP answer: status, `Cache-Control`, body bytes.
struct Got {
    status: u16,
    cache: Option<String>,
    bytes: Vec<u8>,
}
impl Got {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }
}
fn send(method: &str, url: &str, body: Option<Value>) -> Got {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let client = reqwest::Client::new();
        let mut request = match method {
            "POST" => client.post(url),
            _ => client.get(url),
        };
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        let cache = response
            .headers()
            .get("cache-control")
            .map(|v| v.to_str().unwrap().to_owned());
        let bytes = response.bytes().await.unwrap().to_vec();
        Got {
            status,
            cache,
            bytes,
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
    fn url(&self, path: &str, query: &str) -> String {
        self.phone
            .url(&format!("{path}?pair={}{query}", self.token))
    }
    fn get(&self, path: &str, query: &str) -> Got {
        send("GET", &self.url(path, query), None)
    }
    fn post(&self, path: &str, body: Value) -> Got {
        send("POST", &self.url(path, ""), Some(body))
    }
    /// `session` of `GET /session`.
    fn session(&self) -> Value {
        let got = self.get("/api/phone/v1/session", "");
        assert_eq!(got.status, 200);
        got.json()["session"].clone()
    }
    fn preview(&self, photo: i64) -> Got {
        self.get(&format!("/api/phone/v1/photos/{photo}/preview"), "")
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
        .find(|i| i["photo_id"] == json!(photo))
        .unwrap()
}

/// Capture One's preview of the photo at `raw` (requested when it arrived), completed with
/// `bytes`.
fn capture_one_preview(a: &TestApp, bytes: &[u8]) {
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
    a.complete_render_with(&job, bytes).unwrap();
}
/// The embedded-JPEG job's outcome for `raw`: the camera's original preview stored (the
/// fixture's RAW is not a real ARW, so its extractor finds none).
fn embedded_jpeg(a: &TestApp, raw: &str) -> PathBuf {
    let path = a.app.paths.root.join("embedded.jpg");
    std::fs::write(&path, jpeg(600, 400)).unwrap();
    a.store()
        .set_original_preview(raw, Some(&path.to_string_lossy()), None)
        .unwrap();
    path
}

/// C1(a) then C3(a)'s file: the quick picture kept for B's shutter, the file filed and taken in,
/// the embedded-JPEG job's outcome stored. (app, s, B, exposure, photo, raw)
fn arrived() -> (TestApp, i64, i64, i64, i64, String) {
    let (a, s, [_, cb, _]) = fixture();
    live(&a, 1024, 680, &j());
    let e = expose(&a, 1);
    let raw = file(&a, 1);
    // Capture One has the image, so the arrival's preview request is issued (not completed).
    a.fake.add_image(&raw, &["v1"], false);
    arrive(&a, &raw);
    a.tick(1_000).unwrap();
    embedded_jpeg(&a, &raw);
    let p = photo_id(&a, s, &raw);
    (a, s, cb, e, p, raw)
}

// ---- CR14·C1: kept at the exposure (QP1, QP2) ----

#[test]
fn cr14_c1a_the_newest_live_frame_is_kept_at_a_camera_body_exposure() {
    let (a, _, _) = fixture();
    let j = j();
    let seq = live(&a, 1024, 680, &j);
    let (e, log) = logged(|| expose(&a, 1));
    assert_eq!(std::fs::read(quick_file(&a, e)).unwrap(), j);
    let kept = lines(&log, "quick.kept");
    assert_eq!(kept.len(), 1, "{log}");
    assert!(kept[0].ends_with(&format!(
        "quick.kept exposure={e} seq={seq} age_ms=0 bytes={}",
        j.len()
    )));
}

#[test]
fn cr14_c1b_no_live_picture_keeps_nothing_and_binds_as_without_it() {
    let (a, s, [_, cb, _]) = fixture();
    let (e, log) = logged(|| expose(&a, 2));
    assert_eq!(quick_files(&a), Vec::<String>::new());
    let none = lines(&log, "quick.none");
    assert_eq!(none.len(), 1, "{log}");
    assert!(none[0].ends_with(&format!("quick.none exposure={e} reason=no_live")));
    let bound = lines(&log, "current_shot.bound");
    assert_eq!(bound.len(), 1, "{log}");
    assert!(bound[0].ends_with(&format!(
        "current_shot.bound session={s} exposure={e} container={cb}"
    )));
}

#[test]
fn cr14_c1c_a_stale_frame_is_not_kept() {
    let (a, _, _) = fixture();
    live(&a, 1024, 680, &j());
    a.clock.advance(2_001);
    let (e, log) = logged(|| expose(&a, 3));
    assert_eq!(quick_files(&a), Vec::<String>::new());
    let none = lines(&log, "quick.none");
    assert_eq!(none.len(), 1, "{log}");
    assert!(none[0].ends_with(&format!("quick.none exposure={e} reason=stale")));
}

// ---- CR14·C2: before the photo row (QP3) ----

#[test]
fn cr14_c2a_the_phone_sees_and_fetches_the_quick_picture_of_a_shot_on_its_way() {
    let (a, _, [_, cb, _]) = fixture();
    let j = j();
    live(&a, 1024, 680, &j);
    let e = expose(&a, 1);
    let phone = Phone::start(&a);
    let shot = shot_json(&phone.session(), cb);
    assert_eq!(shot["incoming"], json!(true));
    assert_eq!(shot["quick"]["exposure_id"], json!(e));
    let v = shot["quick"]["v"].as_str().unwrap().to_owned();
    // CR16 QF3 adds `revision` and `composition` (asserted by CR16·C1); CR14's two are these.
    let mut fields = shot["quick"].clone();
    fields.as_object_mut().unwrap().remove("revision");
    fields.as_object_mut().unwrap().remove("composition");
    assert_eq!(
        fields,
        json!({"exposure_id": e, "v": v}),
        "exactly the two fields"
    );
    let got = phone.get(
        &format!("/api/phone/v1/exposures/{e}/quick"),
        &format!("&v={v}"),
    );
    assert_eq!(got.status, 200);
    assert_eq!(got.bytes, j);
    assert_eq!(
        got.cache.as_deref(),
        Some("private, max-age=31536000, immutable")
    );
}

#[test]
fn cr14_c2b_the_mac_view_lists_the_shutter_on_its_way_with_its_quick_picture() {
    let (a, s, [_, cb, _]) = fixture();
    live(&a, 1024, 680, &j());
    let e = expose(&a, 1);
    let v = template_placement::session_view_at(a.store(), a.clock.now_ms(), s).unwrap();
    assert_eq!(
        without_framing(v.incoming),
        vec![IncomingShot {
            exposure_id: e,
            container_id: Some(cb),
            quick_preview_path: Some(quick_file(&a, e).to_string_lossy().into_owned()),
            framing: None,
        }]
    );
    // An untemplated session: the shutter joins the end of Main (no container).
    let u = a
        .items()
        .create_local("CR14-U", "CR14-U", "object", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(u).unwrap();
    let e2 = expose(&a, 2);
    let v = template_placement::session_view_at(a.store(), a.clock.now_ms(), u).unwrap();
    assert_eq!(
        without_framing(v.incoming),
        vec![IncomingShot {
            exposure_id: e2,
            container_id: None,
            quick_preview_path: Some(quick_file(&a, e2).to_string_lossy().into_owned()),
            framing: None,
        }]
    );
}
/// CR14's fields of the incoming shots (CR16 QF3's `framing` is asserted by CR16·C1(c)).
fn without_framing(incoming: Vec<IncomingShot>) -> Vec<IncomingShot> {
    incoming
        .into_iter()
        .map(|i| IncomingShot { framing: None, ..i })
        .collect()
}

// ---- CR14·C3: at arrival (QP4) ----

#[test]
fn cr14_c3a_the_arrived_photo_shows_its_quick_picture_before_the_embedded_jpeg() {
    let (a, s, _, e, p, _) = arrived();
    let phone = Phone::start(&a);
    let v = phone.session();
    assert_eq!(image_json(&v, p)["quick"], json!(true));
    let got = phone.preview(p);
    assert_eq!(got.status, 200);
    assert_eq!(got.bytes, j());
    assert_eq!(
        quick(&a)
            .for_photo(p)
            .unwrap()
            .map(|q| PathBuf::from(q.file)),
        Some(quick_file(&a, e))
    );
    let photo = a.store().photo(p).unwrap();
    assert!(photo.original_preview_path.is_some());
    assert_ne!(
        got.bytes,
        std::fs::read(photo.original_preview_path.unwrap()).unwrap()
    );
    let _ = s;
}

#[test]
fn cr14_c3b_the_photo_takes_the_quick_frame_and_can_be_framed() {
    let (a, s, _, _, p, _) = arrived();
    let c = a.composition(p).unwrap();
    let f = c.fingerprint.expect("a frame");
    assert_eq!((f.frame.w, f.frame.h), (1024, 680));
    assert_eq!(f.source, FrameSource::Camera);
    let v = view(&a, s);
    let image = v
        .shots
        .iter()
        .filter_map(|shot| shot.photo.clone())
        .chain(v.extras.clone())
        .find(|i| i.photo_id == p)
        .unwrap();
    assert!(image.quick);
    assert!(image.composition.is_some());
}

// ---- CR14·C4: the crop carries over (QP4, QP5, QP6) ----

/// C3(a), then a 1:1 crop saved on the quick picture through the phone. Returns the rect.
fn framed(a: &TestApp, s: i64, p: i64, phone: &Phone) -> psm_core::domain::composition::Rect {
    let revision = a.composition(p).unwrap().revision;
    let rect = json!({"x": 0.3, "y": 0.1, "w": 0.4 * 680.0 / 1024.0, "h": 0.4});
    let got = phone.post(
        &format!("/api/phone/v1/photos/{p}/composition"),
        json!({"session_id": s, "revision": revision, "values": {
            "kind": "normal", "shape": "1:1", "orientation": "named", "quarter_turns": 0,
            "flip": "none", "straighten": 0.0, "rect": rect,
        }}),
    );
    assert_eq!(got.status, 200, "{}", got.json());
    a.composition(p).unwrap().rect.unwrap()
}

#[test]
fn cr14_c4a_a_crop_made_on_the_quick_picture_is_the_real_photos_crop() {
    let (a, s, _, e, p, _) = arrived();
    let phone = Phone::start(&a);
    let before = framed(&a, s, p, &phone);
    let preview = jpeg(2400, 1600);
    let ((), log) = logged(|| capture_one_preview(&a, &preview));
    let c = a.composition(p).unwrap();
    assert_eq!(c.origin, Origin::User);
    assert_eq!(c.state, CompositionState::Ok);
    let f = c.fingerprint.unwrap();
    assert_eq!((f.frame.w, f.frame.h), (2400, 1600));
    let r = c.rect.unwrap();
    assert!(((r.x + r.w / 2.0) - (before.x + before.w / 2.0)).abs() <= 0.001);
    assert!(((r.y + r.h / 2.0) - (before.y + before.h / 2.0)).abs() <= 0.001);
    assert!(((r.w * 2400.0) / (r.h * 1600.0) - 1.0).abs() <= 0.001);
    let got = phone.preview(p);
    assert_eq!(got.status, 200);
    let adjusted = a.store().photo(p).unwrap().adjusted_preview_path.unwrap();
    assert_eq!(got.bytes, std::fs::read(adjusted).unwrap());
    assert_eq!(image_json(&phone.session(), p)["quick"], json!(false));
    assert!(!quick_file(&a, e).exists());
    let dropped = lines(&log, "quick.dropped");
    assert_eq!(dropped.len(), 1, "{log}");
    assert!(dropped[0].ends_with(&format!("quick.dropped exposure={e} reason=preview")));
}

#[test]
fn cr14_c4b_a_crop_on_the_quick_picture_of_an_upright_photo_asks_to_reframe() {
    let (a, s, _, _, p, _) = arrived();
    let phone = Phone::start(&a);
    framed(&a, s, p, &phone);
    capture_one_preview(&a, &jpeg(1600, 2400));
    assert_eq!(
        a.composition(p).unwrap().state,
        CompositionState::NeedsReview
    );
}

// ---- CR14·C5: retention (QP6) ----

#[test]
fn cr14_c5a_a_file_that_never_comes_takes_its_quick_picture_with_it() {
    let (a, _, _) = fixture();
    live(&a, 1024, 680, &j());
    let first = expose(&a, 1);
    assert!(quick_file(&a, first).exists());
    a.clock.advance(FIFO_WINDOW_MS + 1);
    let (_, log) = logged(|| expose(&a, 4));
    assert!(!quick_file(&a, first).exists());
    assert_eq!(a.store().quick_picture_of_exposure(first).unwrap(), None);
    let dropped = lines(&log, "quick.dropped");
    assert_eq!(dropped.len(), 1, "{log}");
    assert!(dropped[0].ends_with(&format!("quick.dropped exposure={first} reason=never_came")));
    let phone = Phone::start(&a);
    let v = phone.session();
    let text = v.to_string();
    assert!(
        !text.contains(&format!("\"exposure_id\":{first}")),
        "no incoming for the first exposure: {text}"
    );
}

#[test]
fn cr14_c5b_a_photo_capture_one_never_rendered_loses_its_quick_picture_after_a_day() {
    let (mut a, s, _, e, p, _) = arrived();
    a.clock.advance(QUICK_KEEP_MS + 1);
    let ((), log) = logged(|| a.kill_and_restart().unwrap());
    assert!(!quick_file(&a, e).exists());
    assert_eq!(a.store().quick_picture_of_exposure(e).unwrap(), None);
    let dropped = lines(&log, "quick.dropped");
    assert_eq!(dropped.len(), 1, "{log}");
    assert!(dropped[0].ends_with(&format!("quick.dropped exposure={e} reason=expired")));
    let phone = Phone::start(&a);
    let original = a.store().photo(p).unwrap().original_preview_path.unwrap();
    assert_eq!(phone.preview(p).bytes, std::fs::read(original).unwrap());
    assert_eq!(image_json(&phone.session(), p)["quick"], json!(false));
    let _ = s;
}

// ---- CR14·C6: an older database; a retake (QP2, QP6) ----

#[test]
fn cr14_c6a_an_older_database_gets_the_table_at_the_next_start() {
    let (mut a, _, _) = fixture();
    {
        let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        conn.execute("DROP TABLE quick_pictures", []).unwrap();
    }
    a.kill_and_restart().unwrap();
    live(&a, 1024, 680, &j());
    let e = expose(&a, 5);
    assert!(quick_file(&a, e).exists());
    let row = a.store().quick_picture_of_exposure(e).unwrap().unwrap();
    assert_eq!((row.exposure_id, row.width, row.height), (e, 1024, 680));
}

#[test]
fn cr14_c6b_a_retake_while_the_quick_picture_shows_denies_as_today() {
    let (a, s, cb, e, p, _) = arrived();
    let phone = Phone::start(&a);
    let got = phone.post(
        "/api/phone/v1/retake",
        json!({"session_id": s, "container_id": cb}),
    );
    assert_eq!(got.status, 200, "{}", got.json());
    assert_eq!(
        a.store().photo(p).unwrap().classification,
        psm_core::domain::photo::Classification::Deleted
    );
    capture_one_preview(&a, &jpeg(2400, 1600));
    assert!(!quick_file(&a, e).exists());
}
