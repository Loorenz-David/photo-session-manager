//! CR20·U1 — a framing always fits its photo's frame (`master_plan_corrections.md` §5 FR1–FR4; book
//! 10G §15 last paragraph): rows CR20·C1–C5 at the stored composition, `QuickFraming::save`,
//! `CompositionService::set_at_revision`, the phone's routes (`TestPhone`) and the App's start.
//!
//! Frames (inputs we choose): quick `Q` = 1024×683 (Camera), embedded `E` = 1616×1080 (Camera),
//! Capture One's preview `P` = 2560×1707 (Preview), master `M` = 9504×6336 (Master). Template shot
//! `T`: split, zoom 20, frame position (30, 70); the only container of template "Chair", so it is
//! the active session's next shot.
use psm_core::{
    domain::{
        camera::{CaptureId, ExposureInitiator, ExposureObserved, HeldFramingRow, Link},
        composition::{
            Composition, CompositionKind, CompositionState, CompositionValues, EditorGeometry,
            Fingerprint, Flip, Frame, FrameSource, Orientation, Origin, Rect, Shape,
        },
        live::{CameraFrame, PublishOutcome},
        template::{FramePosition, Presets},
    },
    mechanisms::{composition::validate, template::zoomed},
    ports::{camera::CaptureSink, clock::Clock},
    services::{
        quick_framing::{QuickFraming, carry},
        template_placement::arrival_framing,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, phone::TestPhone};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const Q: Frame = Frame { w: 1024, h: 683 };
const E: Frame = Frame { w: 1616, h: 1080 };
const P: Frame = Frame { w: 2560, h: 1707 };
const M: Frame = Frame { w: 9504, h: 6336 };

/// `T`'s presets.
fn t_presets() -> Presets {
    Presets {
        split: true,
        shape: None,
        zoom: 20,
        frame_position: FramePosition { x: 30, y: 70 },
        look: None,
        cleanup: None,
    }
}

/// A templated session (active) whose next shot is `T`: (app, session).
fn templated() -> (TestApp, i64) {
    let a = TestApp::with_camera().unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create("Chair").unwrap();
    let t = templates.container_add(t.id, None).unwrap();
    templates
        .container_presets_set(t.containers[0].id, t_presets())
        .unwrap();
    let s = session(&a, "CR20-U1", "Chair");
    (a, s)
}
fn session(a: &TestApp, sku: &str, kind: &str) -> i64 {
    let s = a
        .items()
        .create_local(sku, sku, kind, None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    s
}
fn photo_id(a: &TestApp, s: i64, raw: &str) -> i64 {
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == raw)
        .unwrap()
        .id
}
/// The hub's source starts and one `Q`-sized frame arrives (the next exposure's quick picture).
fn live(a: &TestApp) {
    a.live_hub().source_started(Link::Wireless, 1);
    match a.live_hub().publish(CameraFrame {
        source: 1,
        frame_no: 1,
        width: Q.w as u16,
        height: Q.h as u16,
        jpeg: SyntheticJpeg::rgb(Q.w as u32, Q.h as u32, [30, 120, 200]),
        link: Link::Wireless,
    }) {
        PublishOutcome::Forwarded { .. } => {}
        other => panic!("{other:?}"),
    }
}
/// The camera reports a shutter (camera-initiated).
fn expose(a: &TestApp, n: u32) -> i64 {
    a.ledger()
        .exposure_observed(ExposureObserved {
            capture_id: Some(CaptureId(format!("cr20-{n}"))),
            at: a.clock.now_ms(),
            initiated: ExposureInitiator::Camera,
            provisional: false,
            requested_at: None,
        })
        .unwrap()
}
fn adopt(a: &TestApp, raw: &str, frame: Frame, source: FrameSource) {
    a.store()
        .adopt_frame(
            raw,
            Fingerprint {
                frame,
                source,
                geometry: EditorGeometry::default(),
                native: None,
            },
        )
        .unwrap();
}
/// `validate(values, stored frame)` of a stored composition.
fn valid(c: &Composition) -> Result<(), &'static str> {
    validate(&c.values().unwrap(), c.frame().unwrap(), c.allowance)
}
fn centre(r: Rect) -> (f64, f64) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}
fn close_centres(a: Rect, b: Rect) {
    let (ca, cb) = (centre(a), centre(b));
    assert!(
        (ca.0 - cb.0).abs() <= 1e-6 && (ca.1 - cb.1).abs() <= 1e-6,
        "{a:?} vs {b:?}"
    );
}
fn held_row(a: &TestApp, exposure: i64) -> Option<HeldFramingRow> {
    let mut row = None;
    a.store()
        .transaction(&mut |tx| {
            row = tx.held_framing(exposure)?;
            Ok(())
        })
        .unwrap();
    row
}

/// The photo of `T` shot with a quick picture on `Q`: (app, session, exposure, photo, raw). The
/// arrival adopted `Q` (QP4) and the exposure's held row records the photo (QF5).
fn shot_on_q() -> (TestApp, i64, i64, i64, String) {
    let (a, s) = templated();
    live(&a);
    let e = expose(&a, 1);
    let raw = a.file_photo("DSC00001.ARW").unwrap();
    a.take_in_photo(&raw).unwrap();
    let p = photo_id(&a, s, &raw);
    (a, s, e, p, raw)
}
/// C1(a)'s photo after `P` and `M`.
fn after_master() -> (TestApp, i64, i64, i64) {
    let (a, s, e, p, raw) = shot_on_q();
    adopt(&a, &raw, P, FrameSource::Preview);
    adopt(&a, &raw, M, FrameSource::Master);
    (a, s, e, p)
}
/// A split framing valid on `Q` but not on `M` (2.8 px off a split there).
fn split_on_q() -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Split,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.2,
            y: 0.3,
            w: 0.6,
            h: 0.6 * 1024.0 / (2.0 * 683.0),
        },
    }
}

/// Lines captured on the test's own thread.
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
/// Runs `f` with a thread-scoped log capture; returns its result and the lines that contain
/// `<name> `, from `name` on.
fn logged<T>(name: &str, f: impl FnOnce() -> T) -> (T, Vec<String>) {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let target = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || LogWriter(target.clone()))
        .without_time()
        .with_ansi(false)
        .finish();
    psm_testkit::logs::keep_log_sites_interested();
    let out = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    let needle = format!("{name} ");
    let lines = text
        .lines()
        .filter_map(|l| l.find(&needle).map(|i| l[i..].to_owned()))
        .collect();
    (out, lines)
}

/// An HTTP answer: status and JSON body.
struct Got {
    status: u16,
    body: Value,
}
fn post(phone: &TestPhone, token: &str, path: &str, body: Value) -> Got {
    let url = phone.url(&format!("{path}?pair={token}"));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let response = reqwest::Client::new()
            .post(url)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        let bytes = response.bytes().await.unwrap();
        Got {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    })
}

// ---- CR20·C1: a frame change fits the rect (FR2) ----

#[test]
fn cr20_c1a_a_split_stays_valid_through_quick_preview_and_master_frames() {
    let (a, _, _, p, raw) = shot_on_q();
    let on_q = a.composition(p).unwrap();
    assert_eq!(on_q.frame(), Some(Q));
    assert_eq!(on_q.kind, CompositionKind::Split);
    assert_eq!(valid(&on_q), Ok(()));
    adopt(&a, &raw, P, FrameSource::Preview);
    let on_p = a.composition(p).unwrap();
    assert_eq!(on_p.frame(), Some(P));
    assert_eq!(on_p.kind, CompositionKind::Split);
    assert_eq!(valid(&on_p), Ok(()));
    adopt(&a, &raw, M, FrameSource::Master);
    let on_m = a.composition(p).unwrap();
    assert_eq!(on_m.frame(), Some(M));
    assert_eq!(on_m.kind, CompositionKind::Split);
    assert_eq!(valid(&on_m), Ok(()));
    let r = on_m.rect.unwrap();
    assert!(
        (r.w * 9504.0 - 2.0 * r.h * 6336.0).abs() <= 1.0,
        "{r:?} is {} px off a split",
        r.w * 9504.0 - 2.0 * r.h * 6336.0
    );
    close_centres(r, on_p.rect.unwrap());
}

/// An untemplated photo with frame `P`: (app, photo, raw).
fn untemplated_on_p() -> (TestApp, i64, String) {
    let a = TestApp::with_camera().unwrap();
    let s = session(&a, "CR20-U1-B", "Lamp");
    let raw = a.arrival_photo(s, "DSC00002.ARW").unwrap();
    let p = photo_id(&a, s, &raw);
    adopt(&a, &raw, P, FrameSource::Preview);
    (a, p, raw)
}

#[test]
fn cr20_c1b_a_square_set_by_hand_on_the_preview_fits_the_master() {
    let (a, p, raw) = untemplated_on_p();
    let square = CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.1,
            y: 0.0,
            w: 1707.0 / 2560.0,
            h: 1.0,
        },
    };
    let set = a.app.compositions.set(p, square).unwrap();
    adopt(&a, &raw, M, FrameSource::Master);
    let c = a.composition(p).unwrap();
    assert_eq!(c.frame(), Some(M));
    assert_eq!(valid(&c), Ok(()));
    assert_eq!(
        (c.kind, c.shape, c.origin, c.revision),
        (
            CompositionKind::Normal,
            Shape::Square,
            Origin::User,
            set.revision
        )
    );
}

#[test]
fn cr20_c1c_a_valid_free_rect_is_never_moved() {
    let (a, p, raw) = untemplated_on_p();
    let free = Rect {
        x: 0.1,
        y: 0.2,
        w: 0.5,
        h: 0.4,
    };
    let values = CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Free,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: free,
    };
    a.app.compositions.set(p, values).unwrap();
    adopt(&a, &raw, M, FrameSource::Master);
    let c = a.composition(p).unwrap();
    assert_eq!(c.frame(), Some(M));
    assert_eq!(c.rect, Some(free));
}

// ---- CR20·C2: a carried framing fits the photo's frame (FR3, QF5 v12) ----

#[test]
fn cr20_c2a_a_late_carry_fits_the_held_framing_to_the_embedded_frame() {
    let (a, s) = templated();
    let raw = a.file_photo("DSC00003.ARW").unwrap();
    a.take_in_photo(&raw).unwrap();
    let p = photo_id(&a, s, &raw);
    adopt(&a, &raw, E, FrameSource::Camera);
    live(&a);
    let e = expose(&a, 3);
    assert_eq!(a.composition(p).unwrap().frame(), Some(E));
    // The held framing (revision 1): T's start on Q, saved before the photo (QF4 (c)).
    let start = arrival_framing(Some(&t_presets()), a.app.compositions.default_shape, Q).0;
    assert!(validate(&start, Q, Default::default()).is_ok());
    assert!(validate(&start, E, Default::default()).is_err());
    a.store()
        .transaction(&mut |tx| {
            tx.put_held_framing(&HeldFramingRow {
                exposure_id: e,
                values: start.clone(),
                revision: 1,
                photo_id: None,
                photo_revision: None,
                updated_at: 0,
            })
        })
        .unwrap();
    let (carried, lines) = logged("quick.framing_carried", || {
        carry(a.store(), a.clock.now_ms(), e, p).unwrap()
    });
    assert!(carried);
    let c = a.composition(p).unwrap();
    assert_eq!(c.frame(), Some(E));
    assert_eq!(valid(&c), Ok(()));
    assert_eq!((c.kind, c.origin), (CompositionKind::Split, Origin::User));
    assert_eq!(
        lines,
        vec![format!("quick.framing_carried exposure={e} photo={p}")]
    );
}

#[test]
fn cr20_c2b_a_carry_on_the_same_frame_keeps_the_values_exactly() {
    let (a, s) = templated();
    live(&a);
    let e = expose(&a, 4);
    assert_eq!(
        QuickFraming::new(&a.app.compositions)
            .save(e, 0, split_on_q())
            .unwrap(),
        1
    );
    // v: the held framing as stored (revision 1), valid on Q.
    let v = held_row(&a, e).unwrap().values;
    assert!(validate(&v, Q, Default::default()).is_ok());
    let raw = a.file_photo("DSC00004.ARW").unwrap();
    a.take_in_photo(&raw).unwrap();
    let p = photo_id(&a, s, &raw);
    let c = a.composition(p).unwrap();
    assert_eq!(c.frame(), Some(Q));
    assert_eq!(c.values().unwrap(), v);
}

// ---- CR20·C3: a quick-picture save after the arrival (FR3, QF4 (d) v12) ----

#[test]
fn cr20_c3a_a_save_on_the_quick_frame_lands_fitted_on_the_master() {
    let (a, _, e, p) = after_master();
    let row = held_row(&a, e).unwrap();
    assert_eq!(row.photo_id, Some(p));
    let v = split_on_q();
    assert!(validate(&v, Q, Default::default()).is_ok());
    assert!(validate(&v, M, Default::default()).is_err());
    let revision = QuickFraming::new(&a.app.compositions)
        .save(e, row.revision, v.clone())
        .unwrap();
    let c = a.composition(p).unwrap();
    assert_eq!(revision, c.revision);
    assert_eq!(c.frame(), Some(M));
    assert_eq!(valid(&c), Ok(()));
    assert_eq!(c.kind, CompositionKind::Split);
    close_centres(c.rect.unwrap(), v.rect);
}

#[test]
fn cr20_c3b_the_phones_exposure_save_after_the_master_is_not_refused() {
    let (a, s, e, p) = after_master();
    let row = held_row(&a, e).unwrap();
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let got = post(
        &phone,
        &token,
        &format!("/api/phone/v1/exposures/{e}/composition"),
        json!({"session_id": s, "revision": row.revision, "values": split_on_q()}),
    );
    assert_eq!(got.status, 200, "{}", got.body);
    assert_eq!(
        got.body["revision"],
        json!(a.composition(p).unwrap().revision)
    );
    assert!(got.body["rev"].is_u64(), "{}", got.body);
    assert!(got.body["session"].is_object(), "{}", got.body);
}

// ---- CR20·C4: a fitted split reframes like any other photo (FR1) ----

#[test]
fn cr20_c4a_the_mac_zooms_a_split_after_the_master() {
    let (a, _, _, p) = after_master();
    let c = a.composition(p).unwrap();
    let values = CompositionValues {
        rect: zoomed(c.rect.unwrap(), 10, FramePosition::CENTRE),
        ..c.values().unwrap()
    };
    let saved = a
        .app
        .compositions
        .set_at_revision(p, c.revision, values.clone())
        .unwrap();
    assert_eq!(saved.revision, c.revision + 1);
    assert_eq!(a.composition(p).unwrap().values().unwrap(), values);
}

#[test]
fn cr20_c4b_the_phone_moves_a_split_after_the_master() {
    let (a, s, _, p) = after_master();
    let c = a.composition(p).unwrap();
    let mut values = c.values().unwrap();
    values.rect.x += 0.01;
    assert!(values.rect.x + values.rect.w <= 1.0);
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let got = post(
        &phone,
        &token,
        &format!("/api/phone/v1/photos/{p}/composition"),
        json!({"session_id": s, "revision": c.revision, "values": values}),
    );
    assert_eq!(got.status, 200, "{}", got.body);
    assert_eq!(got.body["revision"], json!(c.revision + 1));
    assert!(got.body["rev"].is_u64(), "{}", got.body);
    assert!(got.body["session"].is_object(), "{}", got.body);
}

// ---- CR20·C5: the repair at start (FR4) ----

/// Two photos on `M` in an untemplated session, the first written failing `validate` by SQL:
/// (app, session, broken photo, valid photo).
fn stored_unfitted() -> (TestApp, i64, i64, i64) {
    let a = TestApp::with_camera().unwrap();
    let s = session(&a, "CR20-U1-C5", "Lamp");
    let mut ids = Vec::new();
    for name in ["DSC00005.ARW", "DSC00006.ARW"] {
        let raw = a.arrival_photo(s, name).unwrap();
        adopt(&a, &raw, M, FrameSource::Master);
        ids.push(photo_id(&a, s, &raw));
    }
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    conn.execute(
        "UPDATE compositions SET kind='split',x=0,y=0.125073,w=1,h=0.749854,origin='user',revision=3,state='ok' WHERE photo_id=?1",
        [ids[0]],
    )
    .unwrap();
    (a, s, ids[0], ids[1])
}
fn row(a: &TestApp, photo: i64) -> Vec<rusqlite::types::Value> {
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    let mut stmt = conn
        .prepare("SELECT * FROM compositions WHERE photo_id=?1")
        .unwrap();
    let n = stmt.column_count();
    stmt.query_row([photo], |r| {
        (0..n)
            .map(|i| r.get::<_, rusqlite::types::Value>(i))
            .collect()
    })
    .unwrap()
}
fn change_seq(a: &TestApp, s: i64) -> i64 {
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    conn.query_row("SELECT change_seq FROM sessions WHERE id=?1", [s], |r| {
        r.get(0)
    })
    .unwrap()
}

#[test]
fn cr20_c5a_the_start_fits_a_stored_unfitted_split() {
    let (mut a, s, broken, _) = stored_unfitted();
    let before = a.composition(broken).unwrap();
    assert_eq!(valid(&before), Err("split_ratio"));
    let seq = change_seq(&a, s);
    a.kill_and_restart().unwrap();
    let c = a.composition(broken).unwrap();
    assert_eq!(c.frame(), Some(M));
    assert_eq!(valid(&c), Ok(()));
    assert_eq!(
        (c.kind, c.shape, c.origin, c.revision, c.state),
        (
            before.kind,
            before.shape,
            before.origin,
            3,
            CompositionState::Ok
        )
    );
    assert_eq!(change_seq(&a, s), seq);
}

#[test]
fn cr20_c5b_the_start_leaves_a_valid_composition_untouched() {
    let (mut a, _, _, fine) = stored_unfitted();
    assert_eq!(valid(&a.composition(fine).unwrap()), Ok(()));
    let before = row(&a, fine);
    a.kill_and_restart().unwrap();
    assert_eq!(row(&a, fine), before);
}

#[test]
fn cr20_c5c_the_start_logs_how_many_it_repaired() {
    let (mut a, _, _, _) = stored_unfitted();
    let (_, lines) = logged("composition.repaired", || a.kill_and_restart().unwrap());
    assert_eq!(lines, vec!["composition.repaired count=1".to_owned()]);
    let (_, lines) = logged("composition.repaired", || a.kill_and_restart().unwrap());
    assert!(lines.is_empty(), "{lines:?}");
}
