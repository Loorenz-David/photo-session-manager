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

pub(crate) const LEG: &str = "ill.leg_gap";
const FLOOR: &str = "ill.floor_clearance";
const EXT: &str = "ill.extensions";
pub(crate) fn answer() -> Value {
    json!({"state":"proposed","field":LEG,"sum":[],"kind":"single","mode":"across",
      "ends":{"a":{"x":0.23566863905325447,"y":0.6418439716312057,"words":"front left leg, inner edge"},
              "b":{"x":0.7673668639053254,"y":0.6418439716312057,"words":"front right leg, inner edge"}},
      "sentence":"Leg gap, between the front left leg and the front right leg, drawn across the opening at mid-height.",
      "question":null,"add_field":null,"part":null})
}
fn end(x: f64, y: f64) -> SetupEnd {
    SetupEnd { x, y, words: None }
}
pub(crate) fn fixture() -> (Ill, i64) {
    let s = ill();
    let mut defs = definitions();
    for (key, label) in [
        (LEG, "Leg gap"),
        (FLOOR, "Floor clearance"),
        (EXT, "Extensions"),
    ] {
        defs.push(Definition {
            integration: "illus".into(),
            key: key.into(),
            label: label.into(),
            core_type: if key == EXT {
                CoreType::DecimalList
            } else {
                CoreType::Dimension
            },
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
    guide.dimension_add(TYPE, EXT).unwrap();
    s.h.query(|c| {
        c.execute(
            "UPDATE attribute_values SET value=?3 WHERE item_id=?1 AND key=?2",
            rusqlite::params![
                s.h.item_id,
                crate::id2_runs::W,
                json!({"value":"126.8","unit":"CENTIMETERS"}).to_string()
            ],
        )
        .unwrap();
    });
    let lines = guide.get(TYPE).unwrap();
    for (key, a_word, b_word) in [
        (crate::id2_runs::W, "left edge", "right edge"),
        (crate::id2_runs::H, "top edge", "floor"),
    ] {
        let dim = lines
            .dimensions
            .iter()
            .find(|d| d.attribute_key == key)
            .unwrap()
            .id;
        let line = lines
            .lines
            .iter()
            .find(|l| l.view_id == s.front && l.dimension_id == dim)
            .unwrap();
        let mut spec = serde_json::to_value(&line.spec).unwrap();
        spec["ends"] = json!({"a":{"x":0.1,"y":0.25,"words":a_word},
                            "b":{"x":0.9,"y":0.75,"words":b_word}});
        s.h.query(|c| {
            c.execute(
                "UPDATE dimension_guide_lines SET spec=?2 WHERE id=?1",
                rusqlite::params![line.id, spec.to_string()],
            )
            .unwrap()
        });
    }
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
            beside: false,
            a: end(0.151, 0.7),
            b: end(0.853, 0.7),
            part: None,
        })
        .unwrap();
    (s, draft.id)
}
pub(crate) fn run(s: &Ill, id: i64, output: Value) -> psm_core::domain::dimension_guide::LineDraft {
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:1"), output);
    s.h.service.setup_begin(id).unwrap();
    s.h.service.setup_finish(id).unwrap()
}
#[test]
fn va5a_carried_finish_error_frees_thinking_with_reason() {
    let (s, id) = fixture();
    assert_eq!(
        s.h.service.setup_begin(id).unwrap().state,
        DraftState::Thinking
    );
    s.h.query(|c| c.execute("DROP TABLE research_runs", []).unwrap());
    let done = s.h.service.setup_finish(id).unwrap();
    assert_eq!(done.state, DraftState::Unplaced);
    assert!(
        done.reason
            .as_deref()
            .is_some_and(|reason| !reason.is_empty())
    );
    let kept = DimensionGuideService::new(s.h.app.store())
        .drafts(s.front, None)
        .unwrap();
    assert_eq!(
        kept.iter().find(|row| row.id == id).unwrap().state,
        DraftState::Unplaced
    );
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
    let mut settings = crate::harness::test_settings();
    settings["max_cost_per_day"] = json!("0");
    crate::harness::save_research(&s.h.app.app.paths, settings);
    assert_eq!(
        s.h.service.assistant_status().unwrap().reason.as_deref(),
        Some("day_limit")
    );
    s.no_model_key();
    assert_eq!(
        s.h.service.assistant_status().unwrap().reason.as_deref(),
        Some("no_key")
    );
    let (offline, id) = fixture();
    offline.h.model.fault(fakes::offline());
    offline.h.service.setup_begin(id).unwrap();
    offline.h.service.setup_finish(id).unwrap();
    assert_eq!(
        offline
            .h
            .service
            .assistant_status()
            .unwrap()
            .reason
            .as_deref(),
        Some("offline")
    );
    offline.no_model_key();
    assert_eq!(
        offline
            .h
            .service
            .assistant_status()
            .unwrap()
            .reason
            .as_deref(),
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
    let drawing = psm_research::files::ResearchFiles::new(&s.h.app.app.paths.root)
        .path(&calls[0].drawings[0]);
    let image = image::open(drawing).unwrap();
    assert_eq!(image.width().max(image.height()), 1024);
    let a = &calls[0].input["drawn"]["a"];
    let b = &calls[0].input["drawn"]["b"];
    let rgb = image.to_rgb8();
    let on_highlight = (0..=8).all(|step| {
        let t = f64::from(step) / 8.0;
        let x = ((a["x"].as_f64().unwrap()
            + (b["x"].as_f64().unwrap() - a["x"].as_f64().unwrap()) * t)
            * f64::from(image.width()))
        .round() as u32;
        let y = ((a["y"].as_f64().unwrap()
            + (b["y"].as_f64().unwrap() - a["y"].as_f64().unwrap()) * t)
            * f64::from(image.height()))
        .round() as u32;
        let pixel = rgb.get_pixel(x.min(image.width() - 1), y.min(image.height() - 1));
        pixel[0] > 100 && pixel[1] > 45 && pixel[2] < 90
    });
    assert!(
        on_highlight,
        "the sent drawing's highlighted stroke follows its drawn ends"
    );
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
    let schema =
        psm_research::adapters::openai::schema::schema_for(&psm_research::ports::ModelRequest {
            stage: Stage::Setup,
            unit_key: format!("setup:{id}:1"),
            model: "gpt-6.1-terra".into(),
            effort: "medium".into(),
            language: "en".into(),
            instructions: String::new(),
            input: calls[0].input.clone(),
            images: vec![],
            drawings: vec![],
            listing_images: vec![],
        });
    assert_eq!(schema, setup_schema());
    s.h.query(|c| { let n:i64=c.query_row("SELECT count(*) FROM research_runs WHERE trigger='setup' AND session_id=0 AND state='finished'",[],|r|r.get(0)).unwrap();assert_eq!(n,1);
      let n:i64=c.query_row("SELECT count(*) FROM research_calls WHERE stage='setup'",[],|r|r.get(0)).unwrap();assert_eq!(n,1); });
}
#[test]
fn va4a_c3b_input_content() {
    let (s, id) = fixture();
    s.h.query(|c| {
        for sql in [
            "UPDATE dimension_guide_dimensions SET item_type='Tables' WHERE item_type=?1",
            "UPDATE dimension_guide_views SET item_type='Tables' WHERE item_type=?1",
            "UPDATE items SET item_type='Tables' WHERE item_type=?1",
        ] {
            c.execute(sql, [TYPE]).unwrap();
        }
    });
    run(&s, id, answer());
    let input = &s.h.model.requests()[0].input;
    assert_eq!(input["type"], "Tables");
    assert_eq!(input["history"], json!([]));
    let dimensions = input["measurements"].as_array().unwrap();
    assert_eq!(
        dimensions.iter().find(|d| d["key"] == EXT).unwrap()["list"],
        true
    );
    assert_eq!(
        dimensions
            .iter()
            .find(|d| d["key"] == crate::id2_runs::W)
            .unwrap()["sample"],
        "126.8"
    );
    assert_eq!(
        input["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["Width", "Height"]
    );
    assert_eq!(input["lines"][0]["a_words"], "left edge");
    assert_eq!(input["lines"][1]["b_words"], "floor");
    assert_eq!(
        input["shop_fields"],
        json!([{"key":FLOOR,"name":"Floor clearance"}])
    );
    assert!((input["drawn"]["a"]["x"].as_f64().unwrap() - 318.624 / 1352.0).abs() < 1e-12);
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
    assert_eq!(
        psm_research::illustrator::setup::asked_line(&d, 1),
        format!("view_setup.asked draft={id} state=proposed calls=1")
    );
    assert_eq!(d.state, DraftState::Proposed);
    assert_eq!(d.kind, DraftKind::Single);
    assert_eq!(d.placement, LinePlacement::Across);
    assert_eq!(d.a.words.as_deref(), Some("front left leg, inner edge"));
    let outline = s.h.service.example_outline(s.front).unwrap().unwrap();
    let snapped = snap_end(
        (0.151 * outline.width as f64, 0.7 * outline.height as f64),
        &outline,
        9.0,
        false,
    );
    assert!((d.a.x - snapped.0).abs() < 1e-12);
    assert!((d.a.y - snapped.1).abs() < 1e-12);
    assert_eq!(d.history.len(), 1);
    assert_eq!(d.history[0].text, d.sentence.clone().unwrap());
    assert!(s.h.app.events.0.lock().unwrap().iter().any(
        |e| matches!(e,psm_core::events::AppEvent::GuideDraftsChanged{view_id} if *view_id==s.front)
    ));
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
    assert_eq!(d.reason.as_deref(), Some("setup failed: timeout"));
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
    // 4 px inside the block's left edge in the sent frame (margin 164): the stored end is the edge itself.
    a["ends"]["a"]["x"] = json!((164.0 + 104.0) / 1352.0);
    let d = run(&s, id, a);
    assert!((d.a.x - 100.0 / 1024.0).abs() < 1e-6);
}

fn question() -> Value {
    let mut a = answer();
    a["state"] = json!("question");
    a["question"] = json!({"text":"Between the front legs or the back legs?","choices":["Front legs","Back legs"]});
    a
}
fn offered() -> Value {
    let mut a = question();
    a["add_field"] = json!(FLOOR);
    a["question"] = json!({"text":"No Floor clearance in this type's measurements. Add the shop field Floor clearance?","choices":["yes","no"]});
    a
}
fn floor_answer() -> Value {
    let mut a = answer();
    a["field"] = json!(FLOOR);
    a
}
#[test]
fn va4a_c7a_choice_makes_second_turn_with_history() {
    let (s, id) = fixture();
    run(&s, id, question());
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:2"), answer());
    let d =
        s.h.service
            .setup_answer(
                id,
                psm_research::illustrator::setup::SetupUserAnswer {
                    choice: Some("Front legs".into()),
                    text: None,
                },
            )
            .unwrap();
    assert_eq!(d.state, DraftState::Proposed);
    let calls = s.h.model.requests();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].unit_key, format!("setup:{id}:2"));
    assert_eq!(calls[1].input["history"][0]["kind"], "question");
    assert_eq!(calls[1].input["history"][1]["kind"], "answer");
    assert_eq!(calls[1].input["history"][1]["text"], "Front legs");
}
#[test]
fn va4a_c7b_free_answer_in_history() {
    let (s, id) = fixture();
    run(&s, id, question());
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:2"), answer());
    s.h.service
        .setup_answer(
            id,
            psm_research::illustrator::setup::SetupUserAnswer {
                choice: None,
                text: Some("under the apron".into()),
            },
        )
        .unwrap();
    assert_eq!(
        s.h.model.requests()[1].input["history"][1]["text"],
        "under the apron"
    );
}
#[test]
fn va4a_c8a_add_field_to_original_then_call() {
    let (s, id) = fixture();
    run(&s, id, offered());
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:2"), floor_answer());
    let d =
        s.h.service
            .setup_answer(
                id,
                psm_research::illustrator::setup::SetupUserAnswer {
                    choice: Some("Add Floor clearance".into()),
                    text: None,
                },
            )
            .unwrap();
    let g = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    let field = g
        .dimensions
        .iter()
        .find(|f| f.attribute_key == FLOOR)
        .unwrap();
    assert_eq!(d.dimension_id, Some(field.id));
    assert_eq!(s.h.model.requests().len(), 2);
}
#[test]
fn va4a_c8b_add_field_to_set_only() {
    let (s, id) = fixture();
    let template: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT id FROM shooting_templates WHERE item_type=?1",
            [TYPE],
            |r| r.get(0),
        )
        .unwrap()
    });
    let set = psm_core::services::template_rules::TemplateRulesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &psm_infra::imaging::ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
        Some("shopify"),
    )
    .rule_add(template)
    .unwrap()[0]
        .id;
    let mut d = s.h.app.store().guide_draft_get(id).unwrap().unwrap();
    d.set_id = Some(set);
    s.h.app.store().guide_draft_put(&d).unwrap();
    run(&s, id, offered());
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:2"), floor_answer());
    let d =
        s.h.service
            .setup_answer(
                id,
                psm_research::illustrator::setup::SetupUserAnswer {
                    choice: Some("Add Floor clearance".into()),
                    text: None,
                },
            )
            .unwrap();
    let service = DimensionGuideService::new(s.h.app.store());
    assert!(
        service
            .get(TYPE)
            .unwrap()
            .dimensions
            .iter()
            .all(|f| f.attribute_key != FLOOR)
    );
    let set_guide = service.set_get(TYPE, set).unwrap().guide;
    assert_eq!(
        d.dimension_id,
        set_guide
            .dimensions
            .iter()
            .find(|f| f.attribute_key == FLOOR)
            .map(|f| f.id)
    );
    assert_eq!(s.h.model.requests().len(), 2);
}
#[test]
fn va4a_c8c_pick_another_adds_nothing() {
    let (s, id) = fixture();
    run(&s, id, offered());
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:2"), answer());
    s.h.service
        .setup_answer(
            id,
            psm_research::illustrator::setup::SetupUserAnswer {
                choice: Some("Pick another measurement".into()),
                text: None,
            },
        )
        .unwrap();
    assert!(
        DimensionGuideService::new(s.h.app.store())
            .get(TYPE)
            .unwrap()
            .dimensions
            .iter()
            .all(|f| f.attribute_key != FLOOR)
    );
    assert_eq!(
        s.h.model.requests()[1].input["history"][1]["text"],
        "Pick another measurement"
    );
}
#[test]
fn va4a_c9a_by_hand_stops_calls() {
    let (s, id) = fixture();
    run(&s, id, question());
    let before = s.h.model.requests().len();
    let d = s.h.service.setup_by_hand(id).unwrap();
    assert_eq!(d.state, DraftState::Unplaced);
    assert_eq!(
        d.history.last().unwrap().kind,
        psm_core::domain::dimension_guide::DraftTurnKind::ByHand
    );
    assert_eq!(s.h.model.requests().len(), before);
}
#[test]
fn va4a_c10a_landed_wrong_revises_draft_only() {
    let (s, _) = fixture();
    let service = DimensionGuideService::new(s.h.app.store());
    let leg = service
        .get(TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == LEG)
        .unwrap()
        .id;
    let spec=serde_json::from_value(json!({"rule":"example","side":"bottom","placement":"across","ends":{"a":{"x":0.15,"y":0.7},"b":{"x":0.85,"y":0.7}}})).unwrap();
    let before = service.line_set(s.front, leg, spec).unwrap();
    let line = before
        .lines
        .iter()
        .find(|l| l.dimension_id == leg && l.view_id == s.front)
        .unwrap()
        .clone();
    let illustration:i64=s.h.query(|c| {c.execute("UPDATE items SET sku='TB-104' WHERE id=?1",[s.h.item_id]).unwrap();
        c.execute("INSERT INTO illustrations(id,session_id,item_id,view_id,state,changed_at) VALUES (41,?1,?2,?3,'ready',1)",rusqlite::params![s.h.session_id,s.h.item_id,s.front]).unwrap();41});
    let d =
        s.h.service
            .setup_fix_begin(s.front, None, leg, illustration, end(0.42, 0.61))
            .unwrap();
    assert_eq!(d.line_id, Some(line.id));
    assert_eq!(d.kind, DraftKind::Single);
    assert_eq!(
        d.history[0].kind,
        psm_core::domain::dimension_guide::DraftTurnKind::LandedWrong
    );
    assert_eq!(d.history[0].text, "landed wrong at (0.42, 0.61) on TB-104");
    s.h.model
        .reply(Stage::Setup, &format!("setup:{}:1", d.id), answer());
    s.h.service.setup_finish(d.id).unwrap();
    assert_eq!(
        DimensionGuideService::new(s.h.app.store())
            .get(TYPE)
            .unwrap()
            .lines
            .iter()
            .find(|l| l.id == line.id)
            .unwrap(),
        &line
    );
}

// ── VA4b, carried from the VA4a review (plan VA4b "Carried from VA4a review", master plan settings v7) ──

/// The app's log lines written on this thread while `work` runs.
fn logged(work: impl FnOnce()) -> String {
    #[derive(Clone, Default)]
    struct Lines(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
    impl std::io::Write for Lines {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, work);
    String::from_utf8(lines.0.lock().unwrap().clone()).unwrap()
}

#[test]
fn va4b_carried_va4a_1_a_line_left_thinking_by_a_quit_is_unplaced_at_the_next_start() {
    let (mut s, id) = fixture();
    assert_eq!(
        s.h.service.setup_begin(id).unwrap().state,
        DraftState::Thinking
    );
    s.h.restart();
    let d = DimensionGuideService::new(s.h.app.store())
        .drafts(s.front, None)
        .unwrap()
        .into_iter()
        .find(|d| d.id == id)
        .unwrap();
    assert_eq!(d.state, DraftState::Unplaced);
    assert_eq!(
        d.reason.as_deref(),
        Some("The app closed while the assistant was reading this line.")
    );
    // It can be asked again.
    assert_eq!(
        s.h.service.setup_begin(id).unwrap().state,
        DraftState::Thinking
    );
}

#[test]
fn va4b_carried_va4a_2_by_hand_is_refused_while_the_assistant_reads_the_line() {
    let (s, id) = fixture();
    s.h.service.setup_begin(id).unwrap();
    let refused = s.h.service.setup_by_hand(id).unwrap_err();
    assert!(
        matches!(&refused, psm_core::Error::InvalidValue(text) if text == "this line is not waiting for the assistant"),
        "{refused:?}"
    );
    let d = DimensionGuideService::new(s.h.app.store())
        .drafts(s.front, None)
        .unwrap()
        .into_iter()
        .find(|d| d.id == id)
        .unwrap();
    assert_eq!(d.state, DraftState::Thinking);
    assert!(d.history.is_empty());
}

#[test]
fn va4b_carried_va4a_3_asking_again_after_by_hand_is_a_new_turn_number() {
    let (s, id) = fixture();
    run(&s, id, question());
    s.h.service.setup_by_hand(id).unwrap();
    s.h.model
        .reply(Stage::Setup, &format!("setup:{id}:2"), answer());
    s.h.service.setup_begin(id).unwrap();
    let d = s.h.service.setup_finish(id).unwrap();
    assert_eq!(d.state, DraftState::Proposed);
    let units: Vec<String> = s.h.query(|c| {
        c.prepare("SELECT unit_key FROM research_calls WHERE stage='setup' ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    });
    assert_eq!(
        units,
        vec![format!("setup:{id}:1"), format!("setup:{id}:2")]
    );
}

#[test]
fn va4b_carried_va4a_4_the_asked_line_counts_a_call_only_when_one_was_sent() {
    // A turn that sends its call.
    let (s, id) = fixture();
    let text = logged(|| {
        run(&s, id, answer());
    });
    assert!(
        text.contains(&format!(
            "view_setup.asked draft={id} state=proposed calls=1"
        )),
        "{text}"
    );

    // A turn that ends before any call: the view's example drawing went away after the line was taken.
    let (s, id) = fixture();
    let text = logged(|| {
        s.h.service.setup_begin(id).unwrap();
        s.h.query(|c| {
            c.execute("DELETE FROM dimension_view_examples", [])
                .unwrap()
        });
        let d = s.h.service.setup_finish(id).unwrap();
        assert_eq!(d.state, DraftState::Unplaced);
    });
    assert!(s.h.model.requests().is_empty());
    assert!(
        text.contains(&format!(
            "view_setup.asked draft={id} state=unplaced calls=0"
        )),
        "{text}"
    );
}
