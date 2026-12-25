use crate::{
    cr34_parts::{all_calls, logged, value_event},
    id2_runs::{self, Ill, TYPE},
};
use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance, Value},
        dimension_guide::{GuideLineSpec, SetupEnd},
        illustration::IllustrationState,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::Stage,
    files::ResearchFiles,
    illustrator::{
        config::IllustratorSettings,
        example::{self, EXAMPLE_INSTRUCTION},
        files::GuideFiles,
        place,
    },
};
use serde_json::{Value as Json, json};

const LEG: &str = "ill.leg_gap";
const A: &str = "inner edge of the leftmost leg";
const B: &str = "inner edge of the rightmost leg";

fn recorded() -> Json {
    serde_json::from_slice(&id2_runs::fx(
        "responses/example/table_main__table_extended.json",
    ))
    .unwrap()
}

pub(crate) fn fixture(ready: bool, with_spots: bool) -> (Ill, i64) {
    let s = id2_runs::ill();
    let mut defs = id2_runs::definitions();
    defs.push(Definition {
        integration: "illus".into(),
        key: LEG.into(),
        label: "Leg gap".into(),
        core_type: CoreType::Dimension,
        choices: vec![],
        validations: json!({"unit_lengths_dmm":{"CENTIMETERS":100}}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    });
    s.h.app
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("illus", &defs))
        .unwrap();
    let g = DimensionGuideService::new(s.h.app.store());
    let guide = g.dimension_add(TYPE, LEG).unwrap();
    let leg_dim = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == LEG)
        .unwrap()
        .id;
    let spec: GuideLineSpec = serde_json::from_value(
        json!({"rule":"example","side":"bottom","row":1,"placement":"across",
        "ends":{"a":{"x":0.271,"y":0.78,"words":A},"b":{"x":0.732,"y":0.78,"words":B}}}),
    )
    .unwrap();
    let guide = g.line_set(s.front, leg_dim, spec).unwrap();
    let leg_line = guide
        .lines
        .iter()
        .find(|l| l.view_id == s.front && l.dimension_id == leg_dim)
        .unwrap()
        .id;
    if with_spots {
        let depth_dim = guide
            .dimensions
            .iter()
            .find(|d| d.attribute_key == id2_runs::SEAT)
            .unwrap()
            .id;
        let spec: GuideLineSpec = serde_json::from_value(
            json!({"rule":"spots","a":{"spot":"top edge"},"b":"floor","side":"right","row":1}),
        )
        .unwrap();
        g.line_set(s.front, depth_dim, spec).unwrap();
        s.h.model.reply(
            Stage::Spots,
            "spots",
            json!({"points":[{"name":"top edge","found":true,"x":0.264,"y":0.237}],"parts":[]}),
        );
    }
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: LEG.into(),
        value: json!({"value":"109","unit":"CENTIMETERS"}).to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
    if ready {
        let sha = GuideFiles::new(&s.h.app.app.paths.root)
            .put_png(&id2_runs::drawing("table_main"))
            .unwrap();
        s.h.query(|c| c.execute("INSERT INTO dimension_view_examples(view_id,container_id,state,drawing_sha,source,updated_at) VALUES (?1,?2,'ready',?3,'style',1)",
            rusqlite::params![s.front,s.containers[0],sha]).unwrap());
    }
    (s, leg_line)
}
fn answer(s: &Ill, value: Json) {
    s.h.model.reply(Stage::Example, "example", value);
}
fn draw(s: &Ill) {
    s.cut("table_extended");
    s.style(id2_runs::drawing("table_extended"));
    s.check("check:1", "table_extended");
    s.shoot(1, "table_extended");
    s.draw();
    if s.illustrations().is_empty() {
        panic!("run error: {:?}", s.h.service.execute(s.run().id));
    }
}
fn geometry(s: &Ill, id: i64) -> Json {
    serde_json::from_str::<Json>(&s.view(s.front).geometry)
        .unwrap_or_default()
        .get(id.to_string())
        .cloned()
        .unwrap_or_default()
}
fn example_calls(s: &Ill) -> usize {
    s.h.model
        .requests()
        .iter()
        .filter(|r| r.stage == Some(Stage::Example))
        .count()
}

#[test]
fn va5a_c1a_default_model() {
    let m = IllustratorSettings::from_slot(Some(&json!({"models":{}})))
        .models
        .example;
    assert_eq!(
        (m.model.as_str(), m.effort.as_str()),
        ("gpt-6.1-terra", "medium")
    );
}

#[test]
fn va5a_c2a_one_call_after_spots() {
    let (s, _) = fixture(true, true);
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    assert_eq!(
        s.calls(s.run().id)
            .iter()
            .map(|c| c.0.as_str())
            .collect::<Vec<_>>(),
        ["style", "check", "spots", "example"]
    );
    let calls = s.h.model.requests();
    let ex = calls
        .iter()
        .find(|r| r.stage == Some(Stage::Example))
        .unwrap();
    assert_eq!(
        (example_calls(&s), ex.unit_key.as_str(), ex.model.as_str()),
        (1, "example", "gpt-6.1-terra")
    );
    assert_eq!(
        s.h.query(|c| c
            .query_row(
                "SELECT count(*) FROM research_calls WHERE stage='example' AND effort='medium'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap()),
        1
    );
}
#[test]
fn va5a_c2b_recorded_request_shape() {
    let (s, _) = fixture(true, false);
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    let r =
        s.h.model
            .requests()
            .into_iter()
            .find(|r| r.stage == Some(Stage::Example))
            .unwrap();
    assert_eq!(r.instructions, EXAMPLE_INSTRUCTION);
    assert_eq!(
        r.input,
        json!(format!("Example lines: Leg gap: {A} to {B}"))
    );
    assert!(r.images.is_empty());
    assert_eq!(r.drawings.len(), 2);
    for sha in &r.drawings {
        let image = image::open(ResearchFiles::new(&s.h.app.app.paths.root).path(sha)).unwrap();
        assert_eq!(image.width().max(image.height()), 1024);
    }
    let req = psm_research::ports::ModelRequest {
        stage: Stage::Example,
        unit_key: "example".into(),
        model: "gpt-6.1-terra".into(),
        effort: "medium".into(),
        language: "en".into(),
        instructions: r.instructions,
        input: r.input,
        images: vec![],
        drawings: r.drawings,
        listing_images: vec![],
    };
    assert_eq!(
        psm_research::adapters::openai::schema::schema_for(&req),
        example::example_schema()
    );
}
#[test]
fn va5a_c3a_recorded_ends_placed() {
    let (s, id) = fixture(true, false);
    let raw = recorded();
    answer(&s, raw["answer"].clone());
    draw(&s);
    let g = geometry(&s, id);
    // UCc re-derivation (CS.3): the answer's fractions are of the delivered drawing, which is
    // cropped to its silhouette (was the recorded canvas).
    let image =
        s.h.service
            .illustration_drawing_get(s.view(s.front).id)
            .unwrap();
    let ans = &raw["answer"]["lines"][2];
    for end in ["a", "b"] {
        for (i, key, size) in [(0, "x", image.width), (1, "y", image.height)] {
            let got = g[end][i].as_f64().unwrap();
            let want = ans[end][key].as_f64().unwrap() * f64::from(size);
            assert!((got - want).abs() < 0.01, "{end}: {got} != {want}");
        }
    }
    assert_eq!(g["origin"], "model");
}
#[test]
fn va5a_c3b_not_found_asks_for_points() {
    let (s, id) = fixture(true, false);
    let mut a = recorded()["answer"].clone();
    a["lines"][2]["found"] = json!(false);
    answer(&s, a);
    draw(&s);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert_eq!(
        s.view(s.front).reason.as_deref(),
        Some("Show where \"Leg gap\" goes")
    );
    assert_eq!(geometry(&s, id)["a"], Json::Null);
    assert_eq!(
        serde_json::from_str::<Json>(&s.view(s.front).geometry)
            .unwrap()
            .as_object()
            .unwrap()
            .values()
            .filter(|x| x["a"].is_array())
            .count(),
        2
    );
}
#[test]
fn va5a_c3c_off_outline_rejected() {
    let (s, id) = fixture(true, false);
    let mut a = recorded()["answer"].clone();
    a["lines"][2]["b"]["x"] = json!(0.932);
    answer(&s, a);
    draw(&s);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert_eq!(geometry(&s, id)["a"], Json::Null);
}
#[test]
fn va5a_c3d_number_from_piece() {
    let (s, id) = fixture(true, false);
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    let guide = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    let lines = place::view_lines(&guide, s.front);
    let values: Json = serde_json::from_str(&s.view(s.front).values_snapshot).unwrap();
    let lengths = json!({LEG:{"CENTIMETERS":100},id2_runs::W:{"CENTIMETERS":100},id2_runs::H:{"CENTIMETERS":100}});
    let drawn = place::drawn_view(
        &guide,
        &lines,
        &serde_json::from_str(&s.view(s.front).geometry).unwrap(),
        &values,
        &lengths,
    );
    assert_eq!(
        drawn
            .iter()
            .find(|l| l.spec.id == id.to_string())
            .unwrap()
            .label
            .as_deref(),
        Some("109 cm")
    );
}
#[test]
fn va5a_c4a_no_call_when_not_needed() {
    let (s, _) = fixture(false, false);
    draw(&s);
    assert_eq!(example_calls(&s), 0);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    let (s, id) = fixture(true, false);
    s.h.query(|c| {
        c.execute("DELETE FROM dimension_guide_lines WHERE id=?1", [id])
            .unwrap()
    });
    draw(&s);
    assert_eq!(example_calls(&s), 0);
    let (s, id) = fixture(true, false);
    s.h.query(|c|c.execute("INSERT INTO illustrations(session_id,item_id,view_id,source_photo_id,state,approved,geometry,human_points,values_snapshot,changed_at) VALUES (?1,?2,?3,1,'needs_points',0,'{}',?4,'{}',1)",rusqlite::params![s.h.session_id,s.h.item_id,s.front,json!({id.to_string():{"a":[0.271,0.78],"b":[0.732,0.78]}}).to_string()]).unwrap());
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    assert_eq!(example_calls(&s), 0);
    assert_eq!(geometry(&s, id)["origin"], "human");
}
#[test]
fn va5a_c4b_offline_still_delivers() {
    let (s, id) = fixture(true, false);
    s.h.model
        .fault_for(Stage::Example, "example", psm_research::fakes::offline());
    draw(&s);
    assert_eq!(geometry(&s, id)["a"], Json::Null);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert!(s.view(s.front).webp_sha.is_some());
}
#[test]
fn va5a_c4c_spots_unchanged() {
    let (s, _) = fixture(true, true);
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    let spots =
        s.h.model
            .requests()
            .into_iter()
            .find(|r| r.stage == Some(Stage::Spots))
            .unwrap();
    assert!(spots.input.as_str().unwrap().contains("top edge"));
    assert!(!spots.input.as_str().unwrap().contains("Leg gap"));
    assert_eq!(
        serde_json::from_str::<Json>(&s.view(s.front).geometry)
            .unwrap()
            .as_object()
            .unwrap()
            .values()
            .filter(|v| v["origin"] == "model")
            .count(),
        2
    );
}
#[test]
fn va5a_c5a_edited_ends_queue_one_place() {
    let (s, id) = fixture(true, false);
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    let before = s.runs().len();
    answer(&s, recorded()["answer"].clone());
    let confirmed =
        s.h.service
            .line_move(
                s.front,
                None,
                s.h.query(|c| {
                    c.query_row(
                        "SELECT dimension_id FROM dimension_guide_lines WHERE id=?1",
                        [id],
                        |r| r.get::<_, i64>(0),
                    )
                    .unwrap()
                }),
                SetupEnd {
                    x: 0.25,
                    y: 0.55,
                    words: Some(A.into()),
                },
                SetupEnd {
                    x: 0.75,
                    y: 0.78,
                    words: Some(B.into()),
                },
            )
            .unwrap();
    assert_eq!(
        confirmed
            .guide
            .lines
            .iter()
            .find(|l| l.id == id)
            .unwrap()
            .spec
            .rule,
        psm_core::domain::dimension_guide::LineRule::Example
    );
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!(s.runs().len(), before + 1);
    assert_eq!(example_calls(&s), 2);
}
#[test]
fn va5a_c5b_value_change_no_call() {
    let (s, _) = fixture(true, false);
    answer(&s, recorded()["answer"].clone());
    draw(&s);
    let before = all_calls(&s);
    s.h.put(&Value {
        item_id: s.h.item_id,
        key: LEG.into(),
        value: json!({"value":"111","unit":"CENTIMETERS"}).to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    });
    value_event(&s);
    assert_eq!(all_calls(&s), before);
    assert_eq!(
        serde_json::from_str::<Json>(&s.view(s.front).values_snapshot).unwrap()[LEG]["value"],
        "111"
    );
}
#[test]
fn va5a_c6a_log_found_counts() {
    let (s, _) = fixture(true, false);
    answer(&s, recorded()["answer"].clone());
    let text = logged(|| draw(&s));
    assert!(text.contains(&format!(
        "illustrator.example lines=1 found=1 illustration={}",
        s.view(s.front).id
    )));
    let (s, _) = fixture(true, false);
    let mut a = recorded()["answer"].clone();
    a["lines"][2]["found"] = json!(false);
    answer(&s, a);
    let text = logged(|| draw(&s));
    assert!(text.contains(&format!(
        "illustrator.example lines=1 found=0 illustration={}",
        s.view(s.front).id
    )));
}
/// VA5b carried 2 (XC.4, master plan v10): a line the example call did not find is asked again
/// only when its own spec changes; an edit of another line of its view redraws the piece with no
/// call and leaves the line waiting for its points.
#[test]
fn va5b_carried_2_a_line_not_found_is_not_asked_again_when_another_line_changes() {
    let (s, id) = fixture(true, false);
    let mut a = recorded()["answer"].clone();
    a["lines"][2]["found"] = json!(false);
    answer(&s, a);
    draw(&s);
    let (runs, calls, key) = (s.runs().len(), example_calls(&s), s.view(s.front).sheet_key);
    answer(&s, recorded()["answer"].clone());
    let g = DimensionGuideService::new(s.h.app.store());
    let guide = g.get(TYPE).unwrap();
    let other = guide
        .lines
        .iter()
        .find(|l| l.view_id == s.front && l.id != id)
        .unwrap();
    let mut spec = serde_json::to_value(&other.spec).unwrap();
    spec["row"] = json!(3);
    g.line_set(
        s.front,
        other.dimension_id,
        serde_json::from_value(spec).unwrap(),
    )
    .unwrap();
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
    assert_eq!((s.runs().len(), example_calls(&s)), (runs, calls));
    // DS7 re-derivation (MC-DI9 "without holes"): the only line of its side takes row 0 whatever
    // row the guide gives, so the picture may be the same; that it was composed again shows in the key.
    assert_ne!(s.view(s.front).sheet_key, key);
    assert_eq!(s.view(s.front).state, IllustrationState::NeedsPoints);
    assert_eq!(geometry(&s, id)["a"], Json::Null);
}
