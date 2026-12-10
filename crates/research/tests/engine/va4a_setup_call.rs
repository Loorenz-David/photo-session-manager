use crate::id2_runs::{Ill, TYPE, definitions, ill};
use image::{Rgba, RgbaImage};
use psm_core::domain::dimension_guide::ExampleSource;
use psm_core::domain::{
    attribute::{AttributeGroup, CoreType, Definition},
    dimension_guide::{DraftKind, DraftState, LinePlacement, LineSide, NewDraft, SetupEnd},
};
use psm_core::services::dimension_guide::DimensionGuideService;
use psm_research::{
    domain::Stage,
    fakes,
    illustrator::{
        config::IllustratorSettings,
        files::GuideFiles,
        setup::{ExampleOutline, ExampleSourceOption, setup_schema, snap_end},
    },
};
use serde_json::{Value, json};

const LEG: &str = "ill.leg_gap";
const FLOOR: &str = "ill.floor_clearance";
fn answer() -> Value {
    json!({"state":"proposed","field":LEG,"sum":[],"kind":"single","mode":"across",
      "ends":{"a":{"x":0.151,"y":0.7,"words":"front left leg, inner edge"},
              "b":{"x":0.853,"y":0.7,"words":"front right leg, inner edge"}},
      "sentence":"Leg gap, between the front left leg and the front right leg, drawn across the opening at mid-height.",
      "question":null,"add_field":null,"part":null})
}
fn end(x: f64, y: f64) -> SetupEnd {
    SetupEnd { x, y, words: None }
}
fn fixture() -> (Ill, i64) {
    let s = ill();
    let mut defs = definitions();
    for (key, label) in [(LEG, "Leg gap"), (FLOOR, "Floor clearance")] {
        defs.push(Definition {
            integration: "illus".into(),
            key: key.into(),
            label: label.into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"unit_lengths_dmm":{"CENTIMETERS":100}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        });
    }
    s.h.app
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("illus", &defs))
        .unwrap();
    let guide = DimensionGuideService::new(s.h.app.store());
    guide.dimension_add(TYPE, LEG).unwrap();
    let image = RgbaImage::from_fn(1024, 800, |x, y| {
        if (100..=923).contains(&x) && (200..=599).contains(&y) {
            Rgba([20, 20, 20, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    });
    let bytes = psm_research::illustrate::encode::webp_lossless(&image);
    let sha = GuideFiles::new(&s.h.app.app.paths.root)
        .put(&bytes)
        .unwrap();
    s.h.query(|c| c.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,'{}',1)",rusqlite::params![s.front,sha]).unwrap());
    s.h.service
        .example_use(
            s.front,
            s.containers[0],
            &ExampleSourceOption {
                kind: ExampleSource::Reference,
                illustration_id: None,
                sku: None,
                label: "Use the kept drawing (free)".into(),
            },
        )
        .unwrap();
    let draft = guide
        .draft_add(NewDraft {
            view_id: s.front,
            set_id: None,
            line_id: None,
            dimension_id: None,
            sum_of: vec![],
            kind: DraftKind::Single,
            placement: LinePlacement::Across,
            side: LineSide::Bottom,
            a: end(0.151, 0.7),
            b: end(0.853, 0.7),
            part: None,
        })
        .unwrap();
    (s, draft.id)
}
fn run(s: &Ill, id: i64, output: Value) -> psm_core::domain::dimension_guide::LineDraft {
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:1"), output);
    s.h.service.setup_begin(id).unwrap();
    s.h.service.setup_finish(id).unwrap()
}
#[test]
fn va4a_c1a_model_setting_merges() {
    let initial = IllustratorSettings::from_slot(Some(&json!({"models":{}})));
    assert_eq!(initial.models.setup.model, "gpt-6.1-terra");
    assert_eq!(initial.models.setup.effort, "medium");
    let high = IllustratorSettings::from_slot(Some(&json!({"models":{"setup":{"effort":"high"}}})));
    assert_eq!(high.models.setup.model, "gpt-6.1-terra");
    assert_eq!(high.models.setup.effort, "high");
}
#[test]
fn va4a_c2a_availability_order() {
    let (s, _) = fixture();
    assert!(s.h.service.assistant_status().unwrap().available);
    s.no_model_key();
    assert_eq!(
        s.h.service.assistant_status().unwrap().reason.as_deref(),
        Some("no_key")
    );
}
#[test]
fn va4a_c3a_one_call_and_request() {
    let (s, id) = fixture();
    run(&s, id, answer());
    let calls = s.h.model.requests();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].stage, Some(Stage::Setup));
    assert_eq!(calls[0].unit_key, format!("setup:{id}:1"));
    assert_eq!(calls[0].model, "gpt-6.1-terra");
    assert!(calls[0].images.is_empty());
    assert_eq!(calls[0].drawings.len(), 1);
    s.h.query(|c| {
        let snapshot: String = c
            .query_row(
                "SELECT settings_snapshot FROM research_runs WHERE trigger='setup'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let saved: Value = serde_json::from_str(&snapshot).unwrap();
        assert_eq!(saved["stages"]["setup"]["effort"], "medium");
    });
    assert_eq!(
        calls[0]
            .input
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>(),
        vec![
            "drawn",
            "history",
            "lines",
            "measurements",
            "shop_fields",
            "type"
        ]
    );
    assert_eq!(setup_schema()["additionalProperties"], false);
    s.h.query(|c| { let n:i64=c.query_row("SELECT count(*) FROM research_runs WHERE trigger='setup' AND session_id=0 AND state='finished'",[],|r|r.get(0)).unwrap();assert_eq!(n,1);
      let n:i64=c.query_row("SELECT count(*) FROM research_calls WHERE stage='setup'",[],|r|r.get(0)).unwrap();assert_eq!(n,1); });
}
#[test]
fn va4a_c3b_input_content() {
    let (s, id) = fixture();
    run(&s, id, answer());
    let input = &s.h.model.requests()[0].input;
    assert_eq!(input["type"], TYPE);
    assert_eq!(input["history"], json!([]));
    assert_eq!(
        input["shop_fields"],
        json!([{"key":FLOOR,"name":"Floor clearance"}])
    );
    assert_eq!(input["drawn"]["a"]["x"], 0.151);
}
#[test]
fn va4a_c3c_thinking_refuses_second_begin() {
    let (s, id) = fixture();
    let d = s.h.service.setup_begin(id).unwrap();
    assert_eq!(d.state, DraftState::Thinking);
    assert_eq!(
        s.h.service.setup_begin(id).unwrap_err().to_string(),
        "invalid_value: this line is not waiting for the assistant"
    );
    assert!(s.h.model.requests().is_empty());
}
#[test]
fn va4a_c4a_proposal_writes_draft() {
    let (s, id) = fixture();
    let d = run(&s, id, answer());
    assert_eq!(d.state, DraftState::Proposed);
    assert_eq!(d.kind, DraftKind::Single);
    assert_eq!(d.placement, LinePlacement::Across);
    assert_eq!(d.a.words.as_deref(), Some("front left leg, inner edge"));
    assert_eq!(d.history.len(), 1);
    assert_eq!(d.history[0].text, d.sentence.clone().unwrap());
    assert!(
        DimensionGuideService::new(s.h.app.store())
            .get(TYPE)
            .unwrap()
            .lines
            .iter()
            .all(|l| l.dimension_id != d.dimension_id.unwrap())
    );
}
#[test]
fn va4a_c4b_question() {
    let (s, id) = fixture();
    let mut a = answer();
    a["state"] = json!("question");
    a["question"] = json!({"text":"Between the front legs or the back legs?","choices":["Front legs","Back legs"]});
    let d = run(&s, id, a);
    assert_eq!(d.state, DraftState::Question);
    assert_eq!(d.question.unwrap().choices, vec!["Front legs", "Back legs"]);
}
#[test]
fn va4a_c4c_cannot_tell() {
    let (s, id) = fixture();
    let mut a = answer();
    a["state"] = json!("unplaced");
    a["field"] = Value::Null;
    let d = run(&s, id, a);
    assert_eq!(d.state, DraftState::Unplaced);
    assert!(d.dimension_id.is_none());
    assert!(d.reason.is_none());
    assert_eq!(d.history.len(), 1);
}
#[test]
fn va4a_c4d_add_field_offer() {
    let (s, id) = fixture();
    let mut a = answer();
    a["state"] = json!("question");
    a["add_field"] = json!(FLOOR);
    a["question"] = json!({"text":"Add the shop field Floor clearance?","choices":["yes","no"]});
    let d = run(&s, id, a);
    assert_eq!(d.state, DraftState::Question);
    assert_eq!(d.add_field.as_deref(), Some(FLOOR));
    assert_eq!(
        d.question.unwrap().choices,
        vec!["Add Floor clearance", "Pick another measurement"]
    );
}
#[test]
fn va4a_c5a_invalid_answers_unplaced() {
    for bad in [
        "field",
        "sum",
        "repeat",
        "question",
        "add_field",
        "end",
        "missing_field",
    ] {
        let (s, id) = fixture();
        let mut a = answer();
        match bad {
            "field" => a["field"] = json!("depth_cm"),
            "sum" => {
                a["kind"] = json!("sum");
                a["sum"] = json!(["ill.width"]);
            }
            "repeat" => a["kind"] = json!("repeat"),
            "question" => {
                a["state"] = json!("question");
                a["question"] = json!({"text":"Which?","choices":["one"]});
            }
            "add_field" => {
                a["state"] = json!("question");
                a["add_field"] = json!("colour");
                a["question"] = json!({"text":"Add?","choices":["yes","no"]});
            }
            "end" => a["ends"]["a"]["x"] = json!(1.4),
            _ => a["field"] = Value::Null,
        }
        let d = run(&s, id, a);
        assert_eq!(d.state, DraftState::Unplaced, "{bad}");
        assert_eq!(
            d.reason.as_deref(),
            Some("The assistant's answer could not be used"),
            "{bad}"
        );
    }
}
#[test]
fn va4a_c5c_no_key_no_call() {
    let (s, id) = fixture();
    s.no_model_key();
    let d = s.h.service.setup_begin(id).unwrap();
    assert_eq!(d.state, DraftState::Unplaced);
    assert_eq!(d.reason.as_deref(), Some("no_key"));
    assert!(s.h.model.requests().is_empty());
    s.h.query(|c| {
        let n: i64 = c
            .query_row(
                "SELECT count(*) FROM research_runs WHERE trigger='setup'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 0);
    });
}
#[test]
fn va4a_c5b_failed_call_keeps_reason_and_record() {
    let (s, id) = fixture();
    s.h.model.fault_for(
        Stage::Setup,
        &format!("setup:{id}:1"),
        fakes::status(400, "timeout"),
    );
    s.h.service.setup_begin(id).unwrap();
    let d = s.h.service.setup_finish(id).unwrap();
    assert_eq!(d.state, DraftState::Unplaced);
    assert!(d.reason.as_deref().unwrap().contains("timeout"));
    s.h.query(|c| {
        let n: i64 = c
            .query_row(
                "SELECT count(*) FROM research_calls WHERE stage='setup' AND state='failed'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
    });
}
#[test]
fn va4a_c6a_snap_table() {
    let table: Value = serde_json::from_slice(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../illustrate/fixtures/snap_cases.json"
        ))
        .unwrap(),
    )
    .unwrap();
    for case in table["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["alt"] == false)
    {
        let outline: ExampleOutline =
            serde_json::from_value(table["outlines"][case["outline"].as_str().unwrap()].clone())
                .unwrap();
        let p = (
            case["point"][0].as_f64().unwrap(),
            case["point"][1].as_f64().unwrap(),
        );
        let got = snap_end(p, &outline, case["radius"].as_f64().unwrap(), false);
        assert!(
            (got.0 - case["expected"][0].as_f64().unwrap()).abs() < 1e-9,
            "{}",
            case["name"]
        );
        assert!(
            (got.1 - case["expected"][1].as_f64().unwrap()).abs() < 1e-9,
            "{}",
            case["name"]
        );
    }
}
#[test]
fn va4a_c6b_answer_ends_snap() {
    let (s, id) = fixture();
    let mut a = answer();
    a["ends"]["a"]["x"] = json!(0.105);
    let d = run(&s, id, a);
    assert!((d.a.x - 100.0 / 1024.0).abs() < 1e-6);
}
