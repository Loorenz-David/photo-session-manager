//! CR25·U1 — a framing made on another frame is fitted, never refused for the frame change
//! (`plans/CR25_split_frame_and_rule_units.md` rows CR25·C1–C5; `master_plan_corrections.md` §5
//! FM1–FM5; book 10G §16 decision 2): at the Mac's instant commands, the phone's photo composition
//! route (`TestPhone`), the log, and the export's two master sites.
//!
//! Frames (inputs we choose): Capture One's preview `P` = 2560×1707, the master `M` = 9504×6336.
//! `SPLIT_P` and `SQUARE_P` are valid on `P` and off by more than a pixel on `M`.
use psm_core::{
    domain::{
        composition::{
            Composition, CompositionKind, CompositionValues, EditorGeometry, Fingerprint, Flip,
            Frame, FrameSource, Orientation, Origin, Rect, Shape,
        },
        photo::{Classification as C, NewPhoto, Photo, PhotoSource},
    },
    events::AppEvent,
    mechanisms::{
        composition::{refit_rect, validate},
        hash::sha256_file,
    },
};
use psm_integrations::{AppHandles, instant};
use psm_testkit::{
    TestApp,
    fixtures::{
        synthetic_jpeg::SyntheticJpeg,
        synthetic_master::{PAPER, SyntheticMaster},
    },
    phone::TestPhone,
};
use serde_json::{Value, json};
use std::{
    fs,
    sync::{Arc, Mutex},
};

const P: Frame = Frame { w: 2560, h: 1707 };
const M: Frame = Frame { w: 9504, h: 6336 };

/// A split made on `P` (on `M`: `split_ratio`, about 1.67 px).
fn split_p() -> CompositionValues {
    let h = 0.9 * 2560.0 / (2.0 * 1707.0);
    CompositionValues {
        kind: CompositionKind::Split,
        shape: Shape::Square,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: Rect {
            x: 0.05,
            y: (1.0 - h) / 2.0,
            w: 0.9,
            h,
        },
    }
}
/// A 1:1 made on `P` (on `M`: `off_shape`, about 1.24 px).
fn square_p() -> CompositionValues {
    CompositionValues {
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
    }
}

/// The fixture: an active session S with photos X and Y, each adopted on `P` then on `M`.
struct Fx {
    a: TestApp,
    s: i64,
    x: i64,
    y: i64,
}
impl Fx {
    fn h(&self) -> AppHandles {
        self.a.app.handles()
    }
    fn c(&self, photo: i64) -> Composition {
        self.a.composition(photo).unwrap()
    }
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
fn fixture() -> Fx {
    let a = TestApp::with_camera().unwrap();
    let s = a
        .items()
        .create_local("CR25-U1", "CR25-U1", "Sideboard", None)
        .unwrap()
        .1
        .session
        .id;
    a.sessions().activate(s).unwrap();
    let mut ids = Vec::new();
    for name in ["DSC00001.ARW", "DSC00002.ARW"] {
        let raw = a.arrival_photo(s, name).unwrap();
        adopt(&a, &raw, P, FrameSource::Preview);
        adopt(&a, &raw, M, FrameSource::Master);
        let id = a
            .store()
            .photos_in_session(s)
            .unwrap()
            .into_iter()
            .find(|p| p.raw_path == raw)
            .unwrap()
            .id;
        assert_eq!(a.composition(id).unwrap().frame(), Some(M));
        ids.push(id);
    }
    Fx {
        a,
        s,
        x: ids[0],
        y: ids[1],
    }
}
fn valid(c: &Composition) -> Result<(), &'static str> {
    validate(&c.values().unwrap(), c.frame().unwrap(), c.allowance)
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
/// Runs `f` with a thread-scoped log capture; returns its result and, for each name, the lines
/// that contain `<name> `, from `name` on.
fn logged<T>(names: &[&str], f: impl FnOnce() -> T) -> (T, Vec<String>) {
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
    let lines = text
        .lines()
        .filter_map(|l| {
            names
                .iter()
                .find_map(|name| l.find(&format!("{name} ")).map(|i| l[i..].to_owned()))
        })
        .collect();
    (out, lines)
}

// ---- CR25·C1: the Mac's set fits a framing made on another frame (FM1, FM2) ----

#[test]
fn cr25_c1a_a_split_made_on_the_preview_is_fitted_to_the_master() {
    let f = fixture();
    let r = f.c(f.x).revision;
    let answered =
        instant::composition_set(&f.h(), Some("cr25-c1a".into()), f.x, split_p(), Some(P)).unwrap();
    let c = f.c(f.x);
    assert_eq!(answered.value.revision, r + 1);
    assert_eq!(c.kind, CompositionKind::Split);
    assert_eq!(c.rect, Some(refit_rect(&split_p(), M)));
    assert_eq!(valid(&c), Ok(()));
    assert_eq!((c.revision, c.origin), (r + 1, Origin::User));
}

#[test]
fn cr25_c1b_a_fixed_shape_made_on_the_preview_is_fitted_to_the_master() {
    let f = fixture();
    let r = f.c(f.x).revision;
    instant::composition_set(&f.h(), Some("cr25-c1b".into()), f.x, square_p(), Some(P)).unwrap();
    let c = f.c(f.x);
    assert_eq!((c.kind, c.shape), (CompositionKind::Normal, Shape::Square));
    assert_eq!(c.rect, Some(refit_rect(&square_p(), M)));
    assert_eq!(valid(&c), Ok(()));
    assert_eq!(c.revision, r + 1);
}

#[test]
fn cr25_c1c_a_save_without_made_on_is_refused_as_today() {
    let f = fixture();
    let before = f.c(f.x);
    let refusal = instant::composition_set(&f.h(), Some("cr25-c1c".into()), f.x, split_p(), None)
        .unwrap_err();
    assert_eq!(refusal.code, "composition_invalid");
    assert_eq!(
        refusal.data.get("reason").map(String::as_str),
        Some("split_ratio")
    );
    let after = f.c(f.x);
    assert_eq!((after.revision, after.rect), (before.revision, before.rect));
}

#[test]
fn cr25_c1d_a_save_made_on_the_stored_frame_is_not_fitted() {
    let f = fixture();
    let before = f.c(f.x);
    let refusal =
        instant::composition_set(&f.h(), Some("cr25-c1d".into()), f.x, split_p(), Some(M))
            .unwrap_err();
    assert_eq!(refusal.code, "composition_invalid");
    assert_eq!(
        refusal.data.get("reason").map(String::as_str),
        Some("split_ratio")
    );
    let after = f.c(f.x);
    assert_eq!((after.revision, after.rect), (before.revision, before.rect));
}

// ---- CR25·C2: the phone's photo composition route takes `made_on` (FM1, FM2) ----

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

#[test]
fn cr25_c2a_the_phones_reframe_made_on_the_preview_is_saved_fitted() {
    let f = fixture();
    let r = f.c(f.x).revision;
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let got = post(
        &phone,
        &token,
        &format!("/api/phone/v1/photos/{}/composition", f.x),
        json!({"session_id": f.s, "revision": r, "values": split_p(), "made_on": {"w": 2560, "h": 1707}}),
    );
    assert_eq!(got.status, 200, "{}", got.body);
    assert_eq!(got.body["revision"], json!(r + 1));
    let c = f.c(f.x);
    assert_eq!(c.frame(), Some(M));
    assert_eq!(valid(&c), Ok(()));
}

#[test]
fn cr25_c2b_an_older_phone_page_without_made_on_is_refused_as_today() {
    let f = fixture();
    let before = f.c(f.x);
    let phone = TestPhone::start(&f.a);
    let token = phone.pair(&f.a);
    let got = post(
        &phone,
        &token,
        &format!("/api/phone/v1/photos/{}/composition", f.x),
        json!({"session_id": f.s, "revision": before.revision, "values": split_p()}),
    );
    assert_eq!(got.status, 400, "{}", got.body);
    assert_eq!(got.body["error"]["code"], json!("composition_invalid"));
    let after = f.c(f.x);
    assert_eq!((after.revision, after.rect), (before.revision, before.rect));
}

// ---- CR25·C3: Apply framing fits each item to its photo (FM1, FM2) ----

#[test]
fn cr25_c3a_apply_framing_made_on_the_preview_fits_every_photo() {
    let f = fixture();
    let steps = |a: &TestApp| {
        a.app
            .history
            .store()
            .lock()
            .unwrap()
            .get(&f.s)
            .map_or(0, |l| l.undo.len())
    };
    let before = steps(&f.a);
    let answered = instant::composition_apply(
        &f.h(),
        None,
        vec![(f.x, split_p(), Some(P)), (f.y, square_p(), Some(P))],
        vec![],
    )
    .unwrap();
    assert_eq!(answered.value.applied, vec![f.x, f.y]);
    assert_eq!(answered.value.refused, vec![]);
    assert_eq!(valid(&f.c(f.x)), Ok(()));
    assert_eq!(valid(&f.c(f.y)), Ok(()));
    assert_eq!(f.c(f.x).frame(), Some(M));
    assert_eq!(f.c(f.y).frame(), Some(M));
    assert_eq!(steps(&f.a), before + 1);
}

// ---- CR25·C4: the log (FM2 / FR3, FM4) ----

#[test]
fn cr25_c4a_a_fitted_save_logs_one_refit_line_with_both_frames() {
    let f = fixture();
    let (_, lines) = logged(&["composition.refit", "composition.refused"], || {
        instant::composition_set(&f.h(), Some("cr25-c4a".into()), f.x, split_p(), Some(P)).unwrap()
    });
    assert_eq!(
        lines,
        vec![format!(
            "composition.refit photo={} reason=split_ratio from=2560x1707 to=9504x6336",
            f.x
        )]
    );
}

#[test]
fn cr25_c4b_a_refusal_without_made_on_logs_the_photo_reason_and_frame() {
    let f = fixture();
    let (_, lines) = logged(&["composition.refused", "action.done"], || {
        instant::composition_set(&f.h(), Some("cr25-c4b".into()), f.x, split_p(), None).unwrap_err()
    });
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(
        lines[0],
        format!(
            "composition.refused photo={} reason=split_ratio frame=9504x6336 made_on=-",
            f.x
        )
    );
    let done = &lines[1];
    let prefix = format!(
        "action.done kind=composition_set subject=session:{} request=cr25-c4b ms=",
        f.s
    );
    assert!(done.starts_with(&prefix), "{done}");
    let rest = &done[prefix.len()..];
    let (ms, outcome) = rest.split_once(' ').unwrap();
    assert!(ms.parse::<u64>().is_ok(), "{done}");
    assert_eq!(outcome, "outcome=refused:composition_invalid");
}

#[test]
fn cr25_c4c_a_refusal_made_on_the_stored_frame_names_it() {
    let f = fixture();
    let (_, lines) = logged(&["composition.refused"], || {
        instant::composition_set(&f.h(), Some("cr25-c4c".into()), f.x, split_p(), Some(M))
            .unwrap_err()
    });
    assert_eq!(
        lines,
        vec![format!(
            "composition.refused photo={} reason=split_ratio frame=9504x6336 made_on=9504x6336",
            f.x
        )]
    );
}

// ---- CR25·C5: a master's frame change is announced (FM5) ----

const NOW_MS: i64 = 1_762_250_400_000;

fn last_issued(a: &TestApp) -> String {
    a.fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .unwrap()
        .0
        .clone()
}
/// A Ready session (as `p69`'s `photo` builds it: a Main photo whose adjusted preview is
/// 2560×1707) whose photo Z is framed `SPLIT_P`: (app, session, Z).
fn ready() -> (TestApp, i64, Photo) {
    let a = TestApp::with_fake_shop().unwrap();
    a.clock.advance(NOW_MS);
    let s = a
        .items()
        .create_local("CR25-C5", "Oak", "Sideboard", None)
        .unwrap()
        .1
        .session
        .id;
    let dir = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&dir).unwrap();
    let raw = dir.join("z.ARW");
    fs::write(&raw, "raw bytes of z").unwrap();
    let z = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: s,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(NOW_MS),
            source: PhotoSource::Capture,
            created_at: NOW_MS,
        })
        .unwrap();
    a.fake
        .add_image(&z.raw_path, &[&format!("v{}", z.id)], false);
    a.store().upsert_raw_state(&z.raw_path, None).unwrap();
    a.app.previews.request_initial(&z.raw_path).unwrap();
    a.complete_render_with(
        &last_issued(&a),
        &SyntheticJpeg::rgb(2560, 1707, [200, 100, 50]),
    )
    .unwrap();
    a.review().classify(z.id, C::Main).unwrap();
    assert_eq!(a.composition(z.id).unwrap().frame(), Some(P));
    a.app.compositions.set(z.id, split_p()).unwrap();
    (a, s, z)
}
fn photo_changed(a: &TestApp, z: i64) -> usize {
    a.events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|e| matches!(e, AppEvent::PhotoChanged { photo_id, .. } if *photo_id == z))
        .count()
}
/// The master job the prepare step asked for, completed with a master of `w`×`h`.
fn prepare_with_master(a: &TestApp, w: u32, h: u32) {
    let asked = a.app.prepare_masters.tick().unwrap().requested;
    assert!(
        asked.is_some(),
        "a master is prepared for the Ready session"
    );
    let job = last_issued(a);
    assert!(a.is_master_job(&job));
    a.complete_master_render(&job, &SyntheticMaster::solid(w, h, PAPER))
        .unwrap();
    // The prepare step runs again (the delivery is taken up before it looks for more).
    let _ = a.app.prepare_masters.tick().unwrap();
}
/// The session's view (what `session_get` answers): Z's composition.
fn z_in_view(a: &TestApp, s: i64, z: i64) -> Composition {
    let (view, _) = instant::session_view(&a.app.handles(), s).unwrap();
    view.compositions
        .into_iter()
        .find(|c| c.photo_id == z)
        .unwrap()
}

#[test]
fn cr25_c5a_a_master_prepared_in_advance_announces_the_frame_change() {
    let (a, s, z) = ready();
    let rev = a.app.handles().revisions().of(s);
    let events = photo_changed(&a, z.id);
    prepare_with_master(&a, 600, 400);
    assert_eq!(photo_changed(&a, z.id), events + 1);
    assert!(a.events.0.lock().unwrap().iter().any(|e| matches!(
        e,
        AppEvent::PhotoChanged { photo_id, session_id } if *photo_id == z.id && *session_id == s
    )));
    assert!(a.app.handles().revisions().of(s) > rev);
    let c = z_in_view(&a, s, z.id);
    assert_eq!(c.frame(), Some(Frame { w: 600, h: 400 }));
    assert_eq!(valid(&c), Ok(()));
}

#[test]
fn cr25_c5b_a_master_delivered_to_a_running_export_announces_the_frame_change() {
    let (a, s, z) = ready();
    a.app.export.run(s).unwrap();
    let job = last_issued(&a);
    assert!(a.is_master_job(&job));
    let rev = a.app.handles().revisions().of(s);
    let events = photo_changed(&a, z.id);
    a.complete_master_render(&job, &SyntheticMaster::solid(600, 400, PAPER))
        .unwrap();
    for _ in 0..3 {
        a.tick(1100).unwrap();
    }
    assert_eq!(photo_changed(&a, z.id), events + 1);
    assert!(a.app.handles().revisions().of(s) > rev);
    let c = z_in_view(&a, s, z.id);
    assert_eq!(c.frame(), Some(Frame { w: 600, h: 400 }));
    assert_eq!(valid(&c), Ok(()));
}

#[test]
fn cr25_c5c_a_master_of_the_same_size_announces_nothing() {
    let (a, _, z) = ready();
    let events = photo_changed(&a, z.id);
    prepare_with_master(&a, 2560, 1707);
    assert_eq!(photo_changed(&a, z.id), events);
    assert_eq!(a.composition(z.id).unwrap().frame(), Some(P));
}
