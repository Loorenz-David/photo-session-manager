use super::{counted, put, table};
use futures_util::StreamExt;
use psm_core::domain::dimension_guide::{ExampleState, ViewExample};
use psm_core::domain::measuring::View;
use psm_core::domain::property_rule::TestKind;
use psm_core::services::{
    dimension_guide::DimensionGuideService,
    template_rules::{ConditionInput, TemplateRulesService},
    templates::TemplatesService,
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::illustrator::files::GuideFiles;
use psm_testkit::phone::TestPhone;
use serde_json::json;

fn drawings_fixture() -> (psm_testkit::TestApp, super::TestTape, i64, [i64; 2], i64) {
    let (a, t, session, _) = super::table_in(psm_testkit::TestApp::with_research().unwrap());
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
    let v1 = guide
        .view_add("table", "Front", Some(shot), None)
        .unwrap()
        .views[0]
        .id;
    let v2 = guide.view_add("table", "Side", None, None).unwrap().views[1].id;
    let current = guide.get("table").unwrap();
    let ids = current.dimensions.iter().map(|d| d.id).collect::<Vec<_>>();
    for line in current.lines {
        guide.line_remove(line.id).unwrap();
    }
    for (view, dimension) in [(v1, ids[0]), (v1, ids[1]), (v2, ids[2])] {
        let side = if view == v1 && dimension == ids[1] {
            "top"
        } else {
            "bottom"
        };
        let spec = serde_json::from_value(json!({"rule":"extent","side":side,"ends":{"a":{"x":0.2,"y":0.3},"b":{"x":0.8,"y":0.3}}})).unwrap();
        guide.line_set(view, dimension, spec).unwrap();
    }
    let image = image::RgbaImage::from_pixel(100, 80, image::Rgba([0, 0, 0, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let sha = GuideFiles::new(&a.app.paths.root)
        .put_png(&png.into_inner())
        .unwrap();
    a.store()
        .view_example_set(&ViewExample {
            view_id: v1,
            container_id: shot,
            state: ExampleState::Ready,
            drawing_sha: Some(sha),
            source: None,
            reason: None,
            run_id: None,
            updated_at: 1,
        })
        .unwrap();
    (a, t, session, [v1, v2], template.id)
}

#[test]
fn mtc1_c1a_run_drawings_are_view_examples_with_placed_lines() {
    let (a, t, session, [v1, v2], _) = drawings_fixture();
    t.runtime.open(View::Mac, session).unwrap();
    let read = a.app.handles().measuring_drawings(session).unwrap();
    assert_eq!(
        read.views.iter().map(|v| v.view_id).collect::<Vec<_>>(),
        vec![v1, v2]
    );
    let file = read.views[0].drawing.as_ref().unwrap();
    assert_eq!((file.width, file.height), (100, 80));
    assert!(file.path.is_file());
    let expected = a
        .app
        .illustrator
        .as_ref()
        .unwrap()
        .lines_on_example(v1, None)
        .unwrap();
    assert_eq!(read.views[0].lines.len(), 2);
    for (got, want) in read.views[0].lines.iter().zip(expected) {
        assert_eq!(
            (got.line_id, got.dimension_id),
            (want.line_id, want.dimension_id)
        );
        assert_eq!(
            (got.a.as_ref(), got.b.as_ref()),
            want.ends
                .as_ref()
                .map(|e| (&e.a, &e.b))
                .map_or((None, None), |(a, b)| (Some(a), Some(b)))
        );
    }
    assert!(read.views[1].drawing.is_none());
    assert_eq!(read.views[1].lines.len(), 1);
}

/// Orchestrator tidy-up (MTC1 N3): a damaged example file leaves only its own view without a drawing; the read still
/// answers, with that view's lines.
#[test]
fn mtc1_c1e_a_damaged_example_blanks_only_its_view() {
    let (a, t, session, [v1, _v2], _) = drawings_fixture();
    t.runtime.open(View::Mac, session).unwrap();
    let path = a.app.handles().measuring_drawings(session).unwrap().views[0]
        .drawing
        .as_ref()
        .unwrap()
        .path
        .clone();
    std::fs::write(&path, b"not a png").unwrap();
    let read = a.app.handles().measuring_drawings(session).unwrap();
    assert_eq!(read.views[0].view_id, v1);
    assert!(read.views[0].drawing.is_none());
    assert_eq!(read.views[0].lines.len(), 2);
}

#[test]
fn mtc1_c1b_run_uses_the_items_guide_set_points() {
    let (a, t, session, [v1, _], template_id) = drawings_fixture();
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template_id).unwrap()[0].id;
    rules
        .rule_conditions_set(
            set,
            vec![ConditionInput {
                key: "shape".into(),
                test: TestKind::AnyOf,
                values: vec!["round".into()],
                unit: None,
            }],
        )
        .unwrap();
    let dim = DimensionGuideService::new(a.store())
        .get("table")
        .unwrap()
        .dimensions[0]
        .id;
    let spec = serde_json::from_value(json!({"rule":"extent","side":"bottom","ends":{"a":{"x":0.11,"y":0.22},"b":{"x":0.77,"y":0.22}}})).unwrap();
    DimensionGuideService::new(a.store())
        .set_line_set(set, v1, dim, spec)
        .unwrap();
    let item = a.store().session(session).unwrap().session.item_id.unwrap();
    put(&a, item, "shape", json!("round"));
    let opened = t.runtime.open(View::Mac, session).unwrap();
    // The snapshot names the rule in use, so the screens key its drawings by it (owner 2026-12-13).
    assert_eq!(opened.run.as_ref().unwrap().rule_id, Some(set));
    let expected = a
        .app
        .illustrator
        .as_ref()
        .unwrap()
        .lines_on_example(v1, Some(set))
        .unwrap();
    let actual = a.app.handles().measuring_drawings(session).unwrap();
    let first = actual.views[0]
        .lines
        .iter()
        .find(|line| line.dimension_id == dim)
        .unwrap();
    let set_line = expected
        .iter()
        .find(|line| line.dimension_id == dim)
        .unwrap()
        .ends
        .as_ref()
        .unwrap();
    assert_eq!(first.a.as_ref(), Some(&set_line.a));
    assert_eq!(first.b.as_ref(), Some(&set_line.b));
    assert_eq!(first.a.as_ref().unwrap().x, 0.11);
}

#[test]
fn mtc1_c1c_steps_point_to_their_view_and_line() {
    let (a, t, session, [v1, v2], _) = drawings_fixture();
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.rule_id, None); // no rule: the type's own guide
    let lines = a.app.handles().measuring_drawings(session).unwrap();
    for index in 0..3 {
        let step = run.steps[index].drawing.as_ref().unwrap();
        assert_eq!(step.view_id, if index < 2 { v1 } else { v2 });
        assert!(
            lines
                .views
                .iter()
                .find(|v| v.view_id == step.view_id)
                .unwrap()
                .lines
                .iter()
                .any(|l| l.line_id == step.line_id)
        );
    }
    assert!(run.steps[3].drawing.is_none());
}

#[test]
fn mtc1_c1d_phone_gets_the_same_views_and_cached_example_file() {
    let (a, t, session, [v1, _], _) = drawings_fixture();
    let run_id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    let expected = a.app.handles().measuring_drawings(session).unwrap();
    let file = expected.views[0].drawing.as_ref().unwrap();
    let phone = TestPhone::start(&a);
    phone.server.set_measuring(t.runtime.clone());
    let token = phone.pair(&a);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let client = reqwest::Client::new();
        let get = |path: String| client.get(phone.url(&path)).bearer_auth(&token);
        let views = get("/api/phone/v1/measuring/drawings".into())
            .send()
            .await
            .unwrap();
        assert_eq!(views.status(), 200);
        let body: serde_json::Value = views.json().await.unwrap();
        assert_eq!(body["views"][0]["view_id"], v1);
        assert_eq!(body["views"][0]["lines"][0]["a"]["x"], 0.2);
        assert_eq!(
            body["views"][0]["drawing"]["path"],
            format!(
                "/api/phone/v1/measuring/view_drawing?run_id={run_id}&view_id={v1}&sha={}",
                file.sha
            )
        );
        assert!(body["views"][1]["drawing"].is_null());
        for _ in 0..2 {
            let path = format!(
                "/api/phone/v1/measuring/view_drawing?run_id={run_id}&view_id={v1}&sha={}",
                file.sha
            );
            let response = get(path).send().await.unwrap();
            assert_eq!(response.status(), 200);
            assert!(
                response
                    .headers()
                    .get("cache-control")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .contains("immutable")
            );
            assert_eq!(
                response.bytes().await.unwrap().as_ref(),
                std::fs::read(&file.path).unwrap()
            );
        }
        for old in [
            "/api/phone/v1/measuring/drawing",
            "/api/phone/v1/measuring/lines",
        ] {
            assert_eq!(get(old.into()).send().await.unwrap().status(), 404);
        }
    });
}

#[test]
fn mtc1_c2a_stored_list_length_is_the_count() {
    let (a, t, session, item) = table();
    put(&a, item, "extension_lengths", json!(["16", "25"]));
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.position.unwrap().key, "width");
    assert_eq!(run.steps[3].count, Some(2));
    assert!(run.steps[3].measured);
    assert_eq!(run.empty_count, 3);
}

#[test]
fn mtc1_c2c_count_field_wins_over_stored_list() {
    let (a, t, session, item) = table();
    counted(&a);
    put(&a, item, "extensions", json!(3));
    put(&a, item, "extension_lengths", json!(["16", "25"]));
    let opened = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    let run = t
        .runtime
        .continue_to_dimensions(opened.run_id)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.steps[3].count, Some(3));
    assert!(!run.steps[3].measured);
    assert_eq!(run.empty_count, 4);
}

#[test]
fn mtc1_c2b_answer_survives_step_changes_and_partial_list() {
    let (a, t, session, item) = table();
    let id = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    t.runtime.continue_to_dimensions(id).unwrap();
    let asking = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(
        asking.phase,
        Some(psm_core::domain::measuring::PhaseName::AskingCount)
    );
    // While asked, the count is unknown: the step has no value and counts as empty.
    assert_eq!(asking.steps[3].count, None);
    assert!(!asking.steps[3].measured);
    assert_eq!(asking.empty_count, 4);
    let ready = t
        .runtime
        .answer_count(id, "extension_lengths", 2)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(ready.steps[3].count, Some(2));
    put(&a, item, "extension_lengths", json!(["16"]));
    t.runtime.choose(id, "width", None).unwrap();
    let returned = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(
        returned.phase,
        Some(psm_core::domain::measuring::PhaseName::Ready)
    );
    assert_eq!(returned.steps[3].count, Some(2));
    assert_eq!(returned.position.unwrap().entry, Some(2));
}

#[test]
fn mtc1_c3_snapshot_marks_only_the_empty_step() {
    let (a, t, session, item) = table();
    put(&a, item, "extension_lengths", json!(["16", "25"]));
    for (key, value) in [("width", "40"), ("depth", "45")] {
        put(&a, item, key, json!(value));
    }
    let snapshot = t.runtime.open(View::Mac, session).unwrap();
    let run = snapshot.run.as_ref().unwrap();
    assert_eq!(
        run.steps.iter().map(|s| s.measured).collect::<Vec<_>>(),
        vec![true, true, false, true]
    );
    assert_eq!(run.empty_count, 1);
    let wire = serde_json::to_value(&snapshot).unwrap();
    assert_eq!(wire["run"]["steps"][2]["measured"], false);
    let emitted = t
        .events()
        .into_iter()
        .filter_map(|event| match event {
            psm_core::events::AppEvent::MeasuringChanged { snapshot } => Some(*snapshot),
            _ => None,
        })
        .next_back()
        .unwrap();
    assert!(!emitted.run.unwrap().steps[2].measured);
    let phone = TestPhone::start(&a);
    phone.server.set_measuring(t.runtime.clone());
    let token = phone.pair(&a);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let response = reqwest::Client::new()
            .get(phone.url("/api/phone/v1/measuring"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let phone_state: serde_json::Value = response.json().await.unwrap();
        assert_eq!(phone_state["run"]["steps"][2]["measured"], false);
        assert_eq!(phone_state["run"]["empty_count"], 1);
        let (mut socket, _) = tokio_tungstenite::connect_async(phone_url(&phone, &token))
            .await
            .unwrap();
        let _hello = socket.next().await.unwrap().unwrap();
        t.runtime.choose(run.run_id, "depth", None).unwrap();
        let event = tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                let message = socket.next().await.unwrap().unwrap().into_text().unwrap();
                let event: serde_json::Value = serde_json::from_str(&message).unwrap();
                if event["type"] == "measuring" {
                    break event;
                }
            }
        })
        .await
        .unwrap();
        assert_eq!(
            event["run"]["steps"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["measured"].as_bool().unwrap())
                .collect::<Vec<_>>(),
            vec![true, true, false, true]
        );
        assert_eq!(event["run"]["empty_count"], 1);
    });
}

fn phone_url(phone: &TestPhone, token: &str) -> String {
    phone.ws_url(&format!("/api/phone/v1/ws?pair={token}"))
}
