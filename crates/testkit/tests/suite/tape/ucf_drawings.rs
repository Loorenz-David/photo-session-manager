use super::{put, table_in};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use psm_core::{
    domain::dimension_guide::{ExampleState, ViewExample},
    services::{dimension_guide::DimensionGuideService, templates::TemplatesService},
};
use psm_core::{
    domain::measuring::{MeasuringSnapshot, View},
    events::AppEvent,
    ports::events::EventSink,
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::illustrator::files::{GuideFiles, IllustrationFiles};
use psm_testkit::{TestApp, phone::TestPhone, tape::TestTape};
use rusqlite::{Connection, params};
use serde_json::json;

fn fixture() -> (TestApp, TestTape, i64, i64, i64, i64) {
    let (a, t, session, item) = table_in(TestApp::with_research().unwrap());
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let template = templates.create("table").unwrap();
    let template = templates.container_add(template.id, None).unwrap();
    let shot = template.containers[0].id;
    let guide = DimensionGuideService::new(a.store());
    let front = guide
        .view_add("table", "Front", Some(shot), None)
        .unwrap()
        .views[0]
        .id;
    let side = guide
        .view_add("table", "Side", Some(shot), None)
        .unwrap()
        .views[1]
        .id;
    let current = guide.get("table").unwrap();
    for line in current.lines {
        guide.line_remove(line.id).unwrap();
    }
    for (view, dimension) in [
        (front, current.dimensions[0].id),
        (front, current.dimensions[1].id),
        (side, current.dimensions[2].id),
    ] {
        let side = if view == front && dimension == current.dimensions[1].id {
            "top"
        } else {
            "bottom"
        };
        let spec = serde_json::from_value(json!({"rule":"extent","side":side,
            "ends":{"a":{"x":0.2,"y":0.3},"b":{"x":0.8,"y":0.3}}}))
        .unwrap();
        guide.line_set(view, dimension, spec).unwrap();
    }
    // The example is a blank page; the item's drawing has an outline (a dark block), so its lines can be placed.
    let png = |image: RgbaImage| {
        let mut png = std::io::Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(image)
            .write_to(&mut png, ImageFormat::Png)
            .unwrap();
        png.into_inner()
    };
    let blank = RgbaImage::from_pixel(100, 80, Rgba([255, 255, 255, 255]));
    let mut drawn = blank.clone();
    for x in 20..80 {
        for y in 20..60 {
            drawn.put_pixel(x, y, Rgba([0, 0, 0, 255]));
        }
    }
    let sha = IllustrationFiles::new(&a.app.paths.root)
        .put_png(&png(drawn))
        .unwrap();
    let example_sha = GuideFiles::new(&a.app.paths.root)
        .put_png(&png(blank))
        .unwrap();
    for view_id in [front, side] {
        a.store()
            .view_example_set(&ViewExample {
                view_id,
                container_id: shot,
                state: ExampleState::Ready,
                drawing_sha: Some(example_sha.clone()),
                source: None,
                reason: None,
                run_id: None,
                updated_at: 1,
            })
            .unwrap();
    }
    let db = Connection::open(a.app.paths.db()).unwrap();
    db.execute("INSERT INTO illustration_drawings(session_id,item_id,source_photo_id,drawing_sha,source,check_outcome,created_at)
        VALUES (?1,?2,1,?3,'styled','findings',1)", params![session, item, sha]).unwrap();
    let drawing_id = db.last_insert_rowid();
    db.execute("INSERT INTO illustrations(session_id,item_id,view_id,drawing_id,source_photo_id,state,changed_at)
        VALUES (?1,?2,?3,?4,1,'needs_check',1)", params![session, item, front, drawing_id]).unwrap();
    let illustration_id = db.last_insert_rowid();
    (a, t, session, front, side, illustration_id)
}

/// One placed line: (line id, dimension id, end a, end b), ends as fractions of the drawing.
type PlacedLine = (i64, i64, (f64, f64), (f64, f64));

/// Places both Front lines by hand (fractions of the drawing) and returns them, in guide order.
fn place_front(a: &TestApp, front: i64, id: i64) -> Vec<PlacedLine> {
    let lines: Vec<_> = DimensionGuideService::new(a.store())
        .get("table")
        .unwrap()
        .lines
        .into_iter()
        .filter(|l| l.view_id == front)
        .collect();
    assert_eq!(lines.len(), 2);
    let placed: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let y = 0.25 + 0.5 * i as f64;
            (l.id, l.dimension_id, (0.125, y), (0.875, y))
        })
        .collect();
    let points: serde_json::Map<_, _> = placed
        .iter()
        .map(|(line, _, a, b)| (line.to_string(), json!({"a": [a.0, a.1], "b": [b.0, b.1]})))
        .collect();
    Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE illustrations SET human_points=?1 WHERE id=?2",
            params![serde_json::Value::Object(points).to_string(), id],
        )
        .unwrap();
    placed
}

/// The view's example answer, as `measuring_drawings` gave it at `bbd5adc9`: (path, sha).
fn example_of(a: &TestApp, view: i64) -> (std::path::PathBuf, String) {
    let api = a.app.illustrator.as_ref().unwrap();
    let shot = DimensionGuideService::new(a.store())
        .get("table")
        .unwrap()
        .views
        .into_iter()
        .find(|v| v.id == view)
        .unwrap()
        .container_id
        .unwrap();
    (
        api.example_path(view, shot).unwrap().unwrap(),
        api.example_get(view, shot)
            .unwrap()
            .unwrap()
            .drawing_sha
            .unwrap(),
    )
}

/// C3(a)'s expected Front answer, checked against one read of the drawings.
fn assert_item_drawing(
    a: &TestApp,
    got: &psm_core::domain::measuring::MeasuringDrawings,
    front: i64,
    id: i64,
    placed: &[PlacedLine],
) {
    // DS8 re-derivation (MC-DI13): the drawing layer, which Place points no longer shows.
    let place = a.app.illustrator.as_ref().unwrap().drawing_get(id).unwrap();
    let front_view = &got.views[0];
    assert_eq!(front_view.view_id, front);
    let file = front_view.drawing.as_ref().unwrap();
    assert_eq!(
        (&file.path, file.width, file.height),
        (&place.drawing_path, place.width, place.height)
    );
    assert_eq!(
        file.sha,
        place.drawing_path.file_stem().unwrap().to_str().unwrap()
    );
    assert_ne!(file.sha, example_of(a, front).1);
    let lines: Vec<_> = front_view
        .lines
        .iter()
        .map(|l| {
            (
                l.line_id,
                l.dimension_id,
                l.a.as_ref().map(|p| (p.x, p.y)),
                l.b.as_ref().map(|p| (p.x, p.y)),
            )
        })
        .collect();
    let want: Vec<_> = placed
        .iter()
        .map(|(line, dim, a, b)| (*line, *dim, Some(*a), Some(*b)))
        .collect();
    assert_eq!(lines, want);
}

#[test]
fn ucf_c3a_item_drawing_is_read_with_its_lines() {
    let (a, _t, session, front, _, id) = fixture();
    let placed = place_front(&a, front, id);
    let got = a.app.handles().measuring_drawings(session).unwrap();
    assert_item_drawing(&a, &got, front, id, &placed);
}

#[test]
fn ucf_c3b_an_unillustrated_view_uses_its_example() {
    let (a, _t, session, _, side, _) = fixture();
    let got = a.app.handles().measuring_drawings(session).unwrap();
    assert_eq!(got.views[1].view_id, side);
    let api = a.app.illustrator.as_ref().unwrap();
    let shot = DimensionGuideService::new(a.store())
        .get("table")
        .unwrap()
        .views[1]
        .container_id
        .unwrap();
    let example = api.example_get(side, shot).unwrap().unwrap();
    let file = got.views[1].drawing.as_ref().unwrap();
    assert_eq!(file.sha, example.drawing_sha.unwrap());
    assert_eq!(file.path, api.example_path(side, shot).unwrap().unwrap());
    assert_eq!((file.width, file.height), (100, 80));
    let expected_lines = api.lines_on_example(side, None).unwrap();
    assert_eq!(got.views[1].lines.len(), expected_lines.len());
    for (got, want) in got.views[1].lines.iter().zip(expected_lines) {
        assert_eq!(
            (got.line_id, got.dimension_id),
            (want.line_id, want.dimension_id)
        );
        assert_eq!(got.a.as_ref(), want.ends.as_ref().map(|e| &e.a));
        assert_eq!(got.b.as_ref(), want.ends.as_ref().map(|e| &e.b));
    }
}

#[test]
fn ucf_c3c_removed_failed_or_undrawn_item_drawing_falls_back() {
    let (a, _t, session, front, _, id) = fixture();
    let (path, sha) = example_of(&a, front);
    let db = Connection::open(a.app.paths.db()).unwrap();
    let front_file = |label: &str| {
        let got = a.app.handles().measuring_drawings(session).unwrap();
        assert_eq!(got.views[0].view_id, front, "{label}");
        let file = got.views[0].drawing.clone().unwrap();
        assert_eq!(
            (file.path, file.sha),
            (path.clone(), sha.clone()),
            "{label}"
        );
    };
    for state in ["removed", "failed"] {
        db.execute(
            "UPDATE illustrations SET state=?1 WHERE id=?2",
            params![state, id],
        )
        .unwrap();
        front_file(state);
    }
    // Waiting: the illustration is being drawn, no drawing row yet (`points_get` refuses).
    db.execute(
        "UPDATE illustrations SET state='drawing', drawing_id=NULL WHERE id=?1",
        [id],
    )
    .unwrap();
    front_file("waiting");
}

#[test]
fn ucf_c3d_parts_line_uses_outer_ends_only_when_all_parts_are_placed() {
    let (a, _t, session, front, _, id) = fixture();
    let guide = DimensionGuideService::new(a.store());
    let dim = guide.get("table").unwrap().dimensions[3].id;
    let spec = serde_json::from_value(json!({"rule":"parts","part":"extension",
        "total":false,"side":"top","row":1}))
    .unwrap();
    let line = guide
        .line_set(front, dim, spec)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.view_id == front && l.dimension_id == dim)
        .unwrap();
    let item = a.store().session(session).unwrap().session.item_id.unwrap();
    put(&a, item, "extension_lengths", json!(["10", "20", "30"]));
    let db = Connection::open(a.app.paths.db()).unwrap();
    let points = format!(
        r#"{{"{0}:1":{{"a":[0.1,0.2],"b":[0.2,0.2]}},"{0}:2":{{"a":[0.3,0.2],"b":[0.4,0.2]}},"{0}:3":{{"a":[0.5,0.2],"b":[0.6,0.2]}}}}"#,
        line.id
    );
    db.execute(
        "UPDATE illustrations SET human_points=?1 WHERE id=?2",
        params![points, id],
    )
    .unwrap();
    let placed = a.app.handles().measuring_drawings(session).unwrap();
    let joined = placed.views[0]
        .lines
        .iter()
        .find(|l| l.line_id == line.id)
        .unwrap();
    assert_eq!(joined.a.as_ref().map(|p| (p.x, p.y)), Some((0.1, 0.2)));
    assert_eq!(joined.b.as_ref().map(|p| (p.x, p.y)), Some((0.6, 0.2)));
    let missing = format!(
        r#"{{"{0}:1":{{"a":[0.1,0.2],"b":[0.2,0.2]}},"{0}:3":{{"a":[0.5,0.2],"b":[0.6,0.2]}}}}"#,
        line.id
    );
    db.execute(
        "UPDATE illustrations SET human_points=?1 WHERE id=?2",
        params![missing, id],
    )
    .unwrap();
    let unplaced = a.app.handles().measuring_drawings(session).unwrap();
    let joined = unplaced.views[0]
        .lines
        .iter()
        .find(|l| l.line_id == line.id)
        .unwrap();
    assert_eq!((joined.a.as_ref(), joined.b.as_ref()), (None, None));
}

#[test]
fn ucf_c3e_reading_drawings_is_stable_and_does_not_write() {
    let (a, _t, session, _, _, id) = fixture();
    let db = Connection::open(a.app.paths.db()).unwrap();
    let before: i64 = db
        .query_row(
            "SELECT changed_at FROM illustrations WHERE id=?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    let rows_before: (i64, i64) = (
        db.query_row("SELECT COUNT(*) FROM illustrations", [], |r| r.get(0))
            .unwrap(),
        db.query_row("SELECT COUNT(*) FROM illustration_drawings", [], |r| {
            r.get(0)
        })
        .unwrap(),
    );
    let first = a.app.handles().measuring_drawings(session).unwrap();
    let second = a.app.handles().measuring_drawings(session).unwrap();
    let after: i64 = db
        .query_row(
            "SELECT changed_at FROM illustrations WHERE id=?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(before, after);
    assert_eq!(
        rows_before,
        (
            db.query_row("SELECT COUNT(*) FROM illustrations", [], |r| r.get(0))
                .unwrap(),
            db.query_row("SELECT COUNT(*) FROM illustration_drawings", [], |r| r
                .get(0))
                .unwrap(),
        )
    );
}

fn phone(a: &TestApp, t: &TestTape) -> (TestPhone, String) {
    let phone = TestPhone::start(a);
    phone.server.set_measuring(t.runtime.clone());
    let token = phone.pair(a);
    (phone, token)
}

#[test]
fn ucf_c4a_phone_serves_the_item_drawing_listed_by_drawings() {
    let (a, t, session, front, _, _) = fixture();
    let run = t
        .runtime
        .open(psm_core::domain::measuring::View::Mac, session)
        .unwrap()
        .run
        .unwrap();
    let expected = a.app.handles().measuring_drawings(session).unwrap();
    let file = expected.views[0].drawing.as_ref().unwrap();
    assert_ne!(file.sha, example_of(&a, front).1);
    let (phone, token) = phone(&a, &t);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let client = reqwest::Client::new();
            let response = client
                .get(phone.url("/api/phone/v1/measuring/drawings"))
                .bearer_auth(&token)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 200);
            let body: serde_json::Value = response.json().await.unwrap();
            let path = format!(
                "/api/phone/v1/measuring/view_drawing?run_id={}&view_id={front}&sha={}",
                run.run_id, file.sha
            );
            assert_eq!(body["views"][0]["drawing"]["path"], path);
            let image = client
                .get(phone.url(&path))
                .bearer_auth(&token)
                .send()
                .await
                .unwrap();
            assert_eq!(image.status(), 200);
            assert_eq!(
                image.bytes().await.unwrap().as_ref(),
                std::fs::read(&file.path).unwrap()
            );
        });
}

#[test]
fn ucf_c4b_phone_refuses_the_replaced_example_sha() {
    let (a, t, session, front, _, _) = fixture();
    let run = t
        .runtime
        .open(psm_core::domain::measuring::View::Mac, session)
        .unwrap()
        .run
        .unwrap();
    let shot = DimensionGuideService::new(a.store())
        .get("table")
        .unwrap()
        .views[0]
        .container_id
        .unwrap();
    let old_sha = a
        .app
        .illustrator
        .as_ref()
        .unwrap()
        .example_get(front, shot)
        .unwrap()
        .unwrap()
        .drawing_sha
        .unwrap();
    let (phone, token) = phone(&a, &t);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let path = format!(
                "/api/phone/v1/measuring/view_drawing?run_id={}&view_id={front}&sha={old_sha}",
                run.run_id
            );
            let response = reqwest::Client::new()
                .get(phone.url(&path))
                .bearer_auth(&token)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 404);
        });
}

#[test]
fn ucf_c4c_phone_serves_the_other_views_example() {
    let (a, t, session, _, side, _) = fixture();
    let run = t
        .runtime
        .open(psm_core::domain::measuring::View::Mac, session)
        .unwrap()
        .run
        .unwrap();
    let expected = a.app.handles().measuring_drawings(session).unwrap();
    let file = expected.views[1].drawing.as_ref().unwrap();
    let (phone, token) = phone(&a, &t);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let path = format!(
                "/api/phone/v1/measuring/view_drawing?run_id={}&view_id={side}&sha={}",
                run.run_id, file.sha
            );
            let response = reqwest::Client::new()
                .get(phone.url(&path))
                .bearer_auth(&token)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 200);
            assert_eq!(
                response.bytes().await.unwrap().as_ref(),
                std::fs::read(&file.path).unwrap()
            );
        });
}

#[test]
fn ucf_c4d_mac_drawings_command_reads_the_item_drawing() {
    let (a, t, session, front, _, id) = fixture();
    let placed = place_front(&a, front, id);
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    // `measuring_drawings_get(run_id)`'s body: the open run of that id → its session's drawings.
    let open = t.runtime.snapshot().run.unwrap();
    assert_eq!(open.run_id, run.run_id);
    let got = a.app.handles().measuring_drawings(open.session_id).unwrap();
    assert_item_drawing(&a, &got, front, id, &placed);
}

fn changes(t: &TestTape) -> Vec<MeasuringSnapshot> {
    t.events()
        .into_iter()
        .filter_map(|e| match e {
            AppEvent::MeasuringChanged { snapshot } => Some(*snapshot),
            _ => None,
        })
        .collect()
}

#[test]
fn ucf_c5a_illustration_change_refreshes_its_open_run() {
    let (a, t, session, _, _, _) = fixture();
    let before = t.runtime.open(View::Mac, session).unwrap();
    let count = changes(&t).len();
    a.app.handles().events.emit(AppEvent::IllustrationsChanged {
        session_id: session,
    });
    t.runtime.pump().unwrap();
    let after = changes(&t);
    assert_eq!(after.len(), count + 1);
    let now = &after[count];
    assert!(now.rev > before.rev);
    let (old, new) = (before.run.unwrap(), now.run.as_ref().unwrap());
    assert_eq!((old.drawings_rev, new.drawings_rev), (0, 1));
    assert_eq!(
        (new.run_id, new.page, new.position.clone()),
        (old.run_id, old.page, old.position.clone())
    );
}

#[test]
fn ucf_c5b_other_sessions_illustration_does_not_refresh() {
    let (a, t, session, _, _, _) = fixture();
    t.runtime.open(View::Mac, session).unwrap();
    let count = changes(&t).len();
    a.app.handles().events.emit(AppEvent::IllustrationsChanged {
        session_id: session + 1,
    });
    t.runtime.pump().unwrap();
    assert_eq!(changes(&t).len(), count);
    assert_eq!(t.runtime.snapshot().run.unwrap().drawings_rev, 0);
}

#[test]
fn ucf_c5c_example_and_guide_changes_each_refresh() {
    let (a, t, session, front, _, _) = fixture();
    t.runtime.open(View::Mac, session).unwrap();
    let count = changes(&t).len();
    a.app.handles().events.emit(AppEvent::GuideExampleChanged {
        view_id: front,
        container_id: 1,
    });
    a.app.handles().events.emit(AppEvent::GuideSaved {
        item_type: "table".into(),
    });
    t.runtime.pump().unwrap();
    let got = changes(&t);
    assert_eq!(got.len(), count + 2);
    assert_eq!(got[count].run.as_ref().unwrap().drawings_rev, 1);
    assert_eq!(got[count + 1].run.as_ref().unwrap().drawings_rev, 2);
}

#[test]
fn ucf_c5d_no_open_run_emits_no_drawing_change() {
    let (a, t, session, front, _, _) = fixture();
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    t.runtime.done(id).unwrap();
    let count = changes(&t).len();
    for event in [
        AppEvent::IllustrationsChanged {
            session_id: session,
        },
        AppEvent::GuideExampleChanged {
            view_id: front,
            container_id: 1,
        },
        AppEvent::GuideSaved {
            item_type: "table".into(),
        },
    ] {
        a.app.handles().events.emit(event);
    }
    t.runtime.pump().unwrap();
    assert_eq!(changes(&t).len(), count);
}

#[test]
fn ucf_c5e_guide_saved_emits_one_internal_event() {
    let (a, t, _, _, _, _) = fixture();
    let before = t.events().len();
    a.app.illustrator.as_ref().unwrap().guide_saved("table");
    let events = t.events();
    assert_eq!(
        events[before..]
            .iter()
            .filter(|e| matches!(e,
        AppEvent::GuideSaved { item_type } if item_type == "table"))
            .count(),
        1
    );
}
