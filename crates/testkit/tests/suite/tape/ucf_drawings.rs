use super::{put, table_in};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use psm_core::{
    domain::dimension_guide::{ExampleState, ViewExample},
    services::{dimension_guide::DimensionGuideService, templates::TemplatesService},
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
    let image = RgbaImage::from_pixel(100, 80, Rgba([255, 255, 255, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    let bytes = png.into_inner();
    let sha = IllustrationFiles::new(&a.app.paths.root)
        .put_png(&bytes)
        .unwrap();
    let example_sha = GuideFiles::new(&a.app.paths.root).put_png(&bytes).unwrap();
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
        VALUES (?1,?2,?3,?4,1,'to_check',1)", params![session, item, front, drawing_id]).unwrap();
    let illustration_id = db.last_insert_rowid();
    (a, t, session, front, side, illustration_id)
}

#[test]
fn ucf_c3a_item_drawing_is_read_with_its_lines() {
    let (a, _t, session, front, _, id) = fixture();
    let api = a.app.illustrator.as_ref().unwrap();
    let place = api.points_get(id).unwrap();
    let got = a.app.handles().measuring_drawings(session).unwrap();
    let front_view = &got.views[0];
    assert_eq!(front_view.view_id, front);
    let file = front_view.drawing.as_ref().unwrap();
    assert_eq!(
        (&file.path, file.width, file.height),
        (&place.drawing_path, place.width, place.height)
    );
    assert_eq!(file.sha, file.path.file_stem().unwrap().to_str().unwrap());
    assert_eq!(front_view.lines.len(), 2);
    for (got, want) in front_view.lines.iter().zip(place.lines.iter()) {
        assert_eq!(got.line_id, want.line_id);
        assert_eq!(got.a.as_ref().map(|p| (p.x, p.y)), want.a);
        assert_eq!(got.b.as_ref().map(|p| (p.x, p.y)), want.b);
    }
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
fn ucf_c3c_removed_or_failed_item_drawing_falls_back() {
    let (a, _t, session, _, _, id) = fixture();
    let db = Connection::open(a.app.paths.db()).unwrap();
    for state in ["removed", "failed"] {
        db.execute(
            "UPDATE illustrations SET state=?1 WHERE id=?2",
            params![state, id],
        )
        .unwrap();
        let got = a.app.handles().measuring_drawings(session).unwrap();
        let file = got.views[0].drawing.as_ref().unwrap();
        assert_eq!((file.width, file.height), (100, 80), "{state}");
    }
    db.execute("DELETE FROM illustrations WHERE id=?1", [id])
        .unwrap();
    let waiting = a.app.handles().measuring_drawings(session).unwrap();
    assert_eq!(
        (
            waiting.views[0].drawing.as_ref().unwrap().width,
            waiting.views[0].drawing.as_ref().unwrap().height
        ),
        (100, 80)
    );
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
fn ucf_c4d_mac_drawings_read_uses_the_item_drawing() {
    let (a, _t, session, front, _, _) = fixture();
    let got = a.app.handles().measuring_drawings(session).unwrap();
    assert_eq!(got.views[0].view_id, front);
    assert_eq!(
        got.views[0]
            .drawing
            .as_ref()
            .unwrap()
            .path
            .extension()
            .unwrap(),
        "webp"
    );
}
