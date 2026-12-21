//! CR7·U3 — the frame position of a template shot (book 10G §3 "Frame position";
//! `master_plan_corrections.md` §5 FP): rows CR7·C6–C9. Fixture `chair7`: three containers in
//! shooting order B, A, C (as T2's `chair`); C (shoot 3) split, zoom 20, frame position {0, 100}.
//! A 6000 × 4000 photo filling C: the split rect {0, 0.125, 1, 0.75} zoomed 20 % is 0.8 × 0.6 and
//! leaves 0.2 × 0.15 of room, so the crop at {0, 100} is {0, 0.275, 0.8, 0.6} (centred: {0.1, 0.2, 0.8, 0.6}).
use psm_core::{
    Error,
    domain::{
        composition::{
            CompositionKind, EditorGeometry, Fingerprint, Frame, FrameSource, Origin, Rect,
        },
        photo::{Classification as C, Photo},
        template::{FramePosition, Presets, Template},
    },
    services::{
        template_placement::{HandAction, back_to_template},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, phone::TestPhone};
use rusqlite::Connection;
use serde_json::{Value, json};

const MOVED: FramePosition = FramePosition { x: 0, y: 100 };

fn app() -> TestApp {
    TestApp::with_camera().unwrap()
}
fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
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
fn c_presets(at: FramePosition) -> Presets {
    Presets {
        split: true,
        shape: None,
        zoom: 20,
        frame_position: at,
        look: None,
        cleanup: None,
    }
}
/// Three containers, shooting order B, A, C; C's presets as `at` gives. Returns the template the
/// presets set returned.
fn chair_at(a: &TestApp, at: FramePosition) -> Template {
    let t = templates(a).create("Chair").unwrap();
    let t = templates(a).container_add(t.id, None).unwrap();
    let t = templates(a).container_add(t.id, None).unwrap();
    let t = templates(a).container_add(t.id, None).unwrap();
    let ids: Vec<_> = t.containers.iter().map(|c| c.id).collect();
    templates(a)
        .shooting_order_set(t.id, &[ids[1], ids[0], ids[2]])
        .unwrap();
    templates(a)
        .container_presets_set(ids[2], c_presets(at))
        .unwrap()
}
fn chair7(a: &TestApp) -> Template {
    chair_at(a, MOVED)
}
fn arrive(a: &TestApp, s: i64, name: &str) -> Photo {
    let path = a.arrival_photo(s, name).unwrap();
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
}
fn frame(a: &TestApp, p: &Photo) {
    a.store()
        .adopt_frame(
            &p.raw_path,
            Fingerprint {
                frame: Frame { w: 6000, h: 4000 },
                source: FrameSource::Camera,
                geometry: EditorGeometry::default(),
                native: None,
            },
        )
        .unwrap();
}
/// f1–f3 arrive in session `s`; `framed` adopts each frame right after its arrival.
fn three(a: &TestApp, s: i64, framed: bool) -> Vec<Photo> {
    (1..=3)
        .map(|n| {
            let p = arrive(a, s, &format!("DSC{n:05}.ARW"));
            if framed {
                frame(a, &p);
            }
            p
        })
        .collect()
}
/// (classification, slot) of one stored photo.
fn place(a: &TestApp, id: i64) -> (C, Option<i64>) {
    let p = a.store().photo(id).unwrap();
    let r = a.store().photo_place_row(id).unwrap();
    (p.classification, r.and_then(|r| r.slot))
}
fn hand(a: &TestApp) -> HandAction<'_> {
    HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    }
}
fn back(a: &TestApp, s: i64) {
    back_to_template(&hand(a), s).unwrap();
}
fn rect_eq(a: Rect, b: Rect) {
    for (x, y) in [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)] {
        assert!((x - y).abs() < 1e-9, "{a:?} != {b:?}");
    }
}
fn moved_rect() -> Rect {
    Rect {
        x: 0.0,
        y: 0.275,
        w: 0.8,
        h: 0.6,
    }
}
/// The frame position of each container of "Chair", by final number 1, 2, 3.
fn positions(t: &Template) -> Vec<FramePosition> {
    let mut cs = t.containers.clone();
    cs.sort_by_key(|c| c.final_no);
    cs.iter().map(|c| c.presets.frame_position).collect()
}
fn container_c(t: &Template) -> Presets {
    t.containers
        .iter()
        .find(|c| c.final_no == 3)
        .unwrap()
        .presets
        .clone()
}

// ---- CR7·C6: the value is stored and validated ----

#[test]
fn cr7_c6a_the_frame_position_is_stored_and_read_back_after_a_reopen() {
    let mut a = app();
    let set = chair7(&a);
    let got = templates(&a).get("Chair").unwrap().unwrap();
    a.kill_and_restart().unwrap();
    let reopened = templates(&a).get("Chair").unwrap().unwrap();
    for t in [&set, &got, &reopened] {
        assert_eq!(container_c(t), c_presets(MOVED));
        assert_eq!(
            positions(t),
            vec![FramePosition::CENTRE, FramePosition::CENTRE, MOVED]
        );
    }
}

fn refused(at: FramePosition) {
    let a = app();
    let t = chair7(&a);
    let c = t.containers.iter().find(|c| c.final_no == 3).unwrap().id;
    let err = templates(&a)
        .container_presets_set(c, c_presets(at))
        .unwrap_err();
    assert!(
        matches!(&err, Error::InvalidValue(m) if m == "preset is out of range"),
        "{err:?}"
    );
    let t = templates(&a).get("Chair").unwrap().unwrap();
    assert_eq!(container_c(&t).frame_position, MOVED);
}

#[test]
fn cr7_c6b_an_x_above_100_is_refused() {
    refused(FramePosition { x: 101, y: 50 });
}

#[test]
fn cr7_c6c_a_y_above_100_is_refused() {
    refused(FramePosition { x: 50, y: 101 });
}

// ---- CR7·C7: the photo that fills the shot gets the moved crop ----

#[test]
fn cr7_c7a_the_pending_frame_path_applies_the_moved_crop() {
    let a = app();
    chair7(&a);
    let s = session(&a, "C7A", "Chair");
    let f = three(&a, s, false);
    frame(&a, &f[2]);
    assert_eq!(place(&a, f[2].id), (C::Main, Some(3)));
    let c = a.composition(f[2].id).unwrap();
    assert_eq!((c.kind, c.origin), (CompositionKind::Split, Origin::User));
    rect_eq(c.rect.unwrap(), moved_rect());
    let row = a.store().photo_place_row(f[2].id).unwrap().unwrap();
    assert_eq!((row.pending_zoom, row.pending_frame_position), (None, None));
}

#[test]
fn cr7_c7b_back_to_template_reapplies_the_moved_crop() {
    let a = app();
    chair7(&a);
    let s = session(&a, "C7B", "Chair");
    let f = three(&a, s, true);
    a.review().classify(f[2].id, C::Condition).unwrap();
    back(&a, s);
    assert_eq!(place(&a, f[2].id), (C::Main, Some(3)));
    let c = a.composition(f[2].id).unwrap();
    assert_eq!(c.kind, CompositionKind::Split);
    rect_eq(c.rect.unwrap(), moved_rect());
}

#[test]
fn cr7_c7c_redo_after_a_frame_arrival_reapplies_the_recorded_position() {
    let a = app();
    chair7(&a);
    let s = session(&a, "C7C", "Chair");
    let f = three(&a, s, false);
    a.review().classify(f[2].id, C::Condition).unwrap();
    back(&a, s);
    a.history().undo(s).unwrap();
    frame(&a, &f[2]);
    a.history().redo(s).unwrap();
    assert_eq!(place(&a, f[2].id), (C::Main, Some(3)));
    rect_eq(a.composition(f[2].id).unwrap().rect.unwrap(), moved_rect());
}

// ---- CR7·C8: an older database opens with every crop centred ----

fn columns(conn: &Connection, table: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test]
fn cr7_c8a_an_older_database_reads_centred() {
    let mut a = app();
    chair_at(&a, FramePosition::CENTRE);
    let s = session(&a, "C8A", "Chair");
    let f = three(&a, s, false);
    {
        let conn = Connection::open(a.app.paths.db()).unwrap();
        for (table, column) in [
            ("template_containers", "frame_x"),
            ("template_containers", "frame_y"),
            ("photo_places", "pending_frame_x"),
            ("photo_places", "pending_frame_y"),
        ] {
            conn.execute(&format!("ALTER TABLE {table} DROP COLUMN {column}"), [])
                .unwrap();
        }
        assert!(!columns(&conn, "template_containers").contains(&"frame_x".to_owned()));
    }
    a.kill_and_restart().unwrap();
    let conn = Connection::open(a.app.paths.db()).unwrap();
    let containers = columns(&conn, "template_containers");
    let places = columns(&conn, "photo_places");
    for column in ["frame_x", "frame_y"] {
        assert!(containers.contains(&column.to_owned()), "{column}");
    }
    for column in ["pending_frame_x", "pending_frame_y"] {
        assert!(places.contains(&column.to_owned()), "{column}");
    }
    let t = templates(&a).get("Chair").unwrap().unwrap();
    let c = container_c(&t);
    assert_eq!((c.frame_position, c.zoom), (FramePosition::CENTRE, 20));
    frame(&a, &f[2]);
    rect_eq(
        a.composition(f[2].id).unwrap().rect.unwrap(),
        Rect {
            x: 0.1,
            y: 0.2,
            w: 0.8,
            h: 0.6,
        },
    );
}

// ---- CR7·C9: the phone's session view carries the position ----

fn get(url: &str, token: &str) -> Value {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let response = reqwest::Client::new()
            .get(url)
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), 200);
        response.json().await.unwrap()
    })
}

#[test]
fn cr7_c9a_the_phone_session_view_carries_each_shots_frame_position() {
    let a = app();
    let t = chair7(&a);
    let mut ids: Vec<_> = t.containers.iter().map(|c| (c.final_no, c.id)).collect();
    ids.sort();
    let (ca, cb, cc) = (ids[0].1, ids[1].1, ids[2].1);
    let s = session(&a, "C9A", "Chair");
    let phone = TestPhone::start(&a);
    let token = phone.pair(&a);
    let v = get(&phone.url("/api/phone/v1/session"), &token);
    assert_eq!(v["session"]["id"], s);
    assert_eq!(
        v["session"]["current"],
        json!({"kind": "shot", "container_id": cb})
    );
    let shot = |id: i64| {
        v["session"]["shots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|shot| shot["container_id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(shot(cc)["frame_position"], json!({"x": 0, "y": 100}));
    assert_eq!(shot(cc)["zoom"], 20);
    assert_eq!(shot(ca)["frame_position"], json!({"x": 50, "y": 50}));
    assert_eq!(shot(cb)["frame_position"], json!({"x": 50, "y": 50}));
}
