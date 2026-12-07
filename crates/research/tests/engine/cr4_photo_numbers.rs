//! CR4·U1 (corrections master plan §5 EK1 amended, EK1A; changelog A35 follow-up (10)): one
//! numbering for photos. Requests list photos by their PN1 label only; every photo number the
//! model returns (a read's `photos`, `marking_photos`, a Condition note's `photo`) is a label
//! mapped through the call's table of the photos sent; `INSTRUCTIONS_VERSION` 5 and no photo look
//! committed under another version is reused. Runs on the research harness's Chair item with
//! fixture F (CR3): Observe sends 11, 10, 20, 21 = labels "1", "2", "4", "3"; Condition 31, 30 =
//! "C1", "C2".

use psm_core::domain::attribute::{AiConfidence, AiEvidence, EvidenceKind};
use psm_research::{
    adapters::openai::schema::{
        MARKING_PHOTOS_DESCRIPTION, NOTE_PHOTO_DESCRIPTION, READ_PHOTOS_DESCRIPTION, check,
        schema_for,
    },
    domain::{RunState, Stage},
    ports::ModelRequest,
    rules::mentions::MENTION_RULE,
    stages::{ExecuteOutcome, OBSERVE_UNIT},
    store::OutputRow,
};
use serde_json::{Value as Json, json};

use crate::{
    cr3_mentions::{F, fixture_f},
    harness::{Harness, SCRATCHES, WOODS},
};

/// EK1A's `OBSERVE` text, exactly.
const OBSERVE_EK1A: &str = "The photos show one piece. Each photo is listed in `photos`, in the \
    order the images are given, with its label (its number on the item's form, such as \"2\" or \
    \"C1\") and its role. The wide photo says what the piece is and how many there are; read wood, \
    material, colour and surface from the closer photos. Give one answer per listed field, from \
    the photo that shows it best, with the field's own choice string when one names the same \
    thing, and mark it sure or unsure; in its `photos`, give the labels of the photos that show \
    it. In `marking_photos`, give the labels of the photos that show a label, stamp or marking. \
    Also write `note`: short factual observations of what the piece is, its form, construction, \
    materials and visible details, each tagged with the keys from `note_fields` it bears on (none \
    when it bears on no field).";

/// EK1A's `CONDITION` text, exactly.
const CONDITION_EK1A: &str = "For each listed condition field, read the wear the condition \
    photos show. Each photo is listed in `photos`, in the order the images are given, with its \
    label (such as \"C1\"). Mark each read sure or unsure, and in its `photos` give the labels of \
    the photos that show it. Also write `note`: per photo, named in `photo` by its label, the wear \
    it shows and where, tagged with the condition keys from `note_fields` it bears on.";

/// EK1A's three schema descriptions, exactly.
const READ_TEXT: &str = "The labels of the photos that show this value, as listed in `photos` (for example \"2\" or \"C1\").";
const MARKING_TEXT: &str =
    "The labels of the photos that show a label, stamp or marking, as listed in `photos`.";
const NOTE_TEXT: &str = "The label of the photo this observation is about, as listed in `photos`.";

fn observe_reply(h: &Harness, reply: Json) {
    h.model.reply(Stage::Observe, OBSERVE_UNIT, reply);
}

fn condition_reply(h: &Harness, reply: Json) {
    h.model.reply(Stage::Condition, "condition", reply);
}

/// One run on a fresh harness with fixture F and the scripted replies, finished.
fn run_f(script: impl FnOnce(&Harness, &F)) -> (Harness, F, i64) {
    let h = Harness::chair();
    let f = fixture_f(&h);
    script(&h, &f);
    let run = h.start_run(&h.stage_config());
    assert_eq!(h.execute(run), ExecuteOutcome::Finished);
    (h, f, run)
}

/// The recorded request of the run's first call of `stage`.
fn request(h: &Harness, run: i64, stage: Stage) -> Json {
    let call = h
        .calls(run)
        .into_iter()
        .find(|c| c.stage == stage.as_str())
        .unwrap_or_else(|| panic!("no {} call", stage.as_str()));
    serde_json::from_str(&call.request).unwrap()
}

/// Whether `value` holds, at any depth, an object with the key `index`.
fn has_index_key(value: &Json) -> bool {
    match value {
        Json::Object(map) => map.contains_key("index") || map.values().any(has_index_key),
        Json::Array(items) => items.iter().any(has_index_key),
        _ => false,
    }
}

fn evidence(ids: &[i64]) -> Option<AiEvidence> {
    Some(AiEvidence::new(EvidenceKind::Photos, ids.to_vec()))
}

/// (value, confidence, evidence) of the stored row of `key`.
fn stored(h: &Harness, key: &str) -> (Json, Option<AiConfidence>, Option<AiEvidence>) {
    let row = h.row(key).unwrap_or_else(|| panic!("{key} not written"));
    (
        serde_json::from_str(&row.value).unwrap(),
        row.ai_confidence,
        row.ai_evidence,
    )
}

#[test]
fn cr4_c1a_requests_give_photos_by_label_only() {
    let (h, f, run) = run_f(|h, _| {
        observe_reply(h, json!({"reads": {}, "marking_photos": ["3"], "note": []}));
    });
    let observe = request(&h, run, Stage::Observe);
    assert_eq!(
        observe["input"]["photos"],
        json!([
            {"label": "1", "role": "wide"},
            {"label": "2", "role": "closer"},
            {"label": "4", "role": "closer"},
            {"label": "3", "role": "closer"},
        ])
    );
    let condition = request(&h, run, Stage::Condition);
    assert_eq!(
        condition["input"]["photos"],
        json!([{"label": "C1"}, {"label": "C2"}])
    );
    let labels: Vec<_> = h
        .model
        .requests()
        .into_iter()
        .filter(|c| c.stage == Some(Stage::Labels))
        .collect();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].unit_key, format!("photo:{}", f.p21));
    assert_eq!(labels[0].input["photos"], json!([{"label": "3"}]));
    for call in h.model.requests() {
        assert!(
            !has_index_key(&call.input),
            "{:?} {}",
            call.stage,
            call.input
        );
    }
}

fn observe_request(input: Json) -> ModelRequest {
    ModelRequest {
        stage: Stage::Observe,
        unit_key: OBSERVE_UNIT.into(),
        model: "m".into(),
        effort: "low".into(),
        language: "English".into(),
        instructions: String::new(),
        input,
        images: Vec::new(),
        listing_images: Vec::new(),
        drawings: Vec::new(),
    }
}

#[test]
fn cr4_c1b_the_schema_asks_for_labels_and_refuses_numbers() {
    let fields = json!([{"key": "custom.maker", "core_type": "text", "choices": []}]);
    let observe = schema_for(&observe_request(
        json!({"photos": [{"label": "1", "role": "wide"}], "fields": fields}),
    ));
    let read = &observe["properties"]["reads"]["properties"]["custom.maker"];
    assert_eq!(
        read["properties"]["photos"],
        json!({"type": "array", "items": {"type": "string"}, "description": READ_TEXT})
    );
    assert_eq!(
        observe["properties"]["marking_photos"],
        json!({"type": "array", "items": {"type": "string"}, "description": MARKING_TEXT})
    );
    let condition = schema_for(&ModelRequest {
        stage: Stage::Condition,
        ..observe_request(json!({"photos": [{"label": "C1"}], "fields": fields}))
    });
    assert_eq!(
        condition["properties"]["note"]["items"]["properties"]["photo"],
        json!({"type": "string", "description": NOTE_TEXT})
    );
    // The crate's constants are EK1A's texts.
    assert_eq!(
        (
            READ_PHOTOS_DESCRIPTION,
            MARKING_PHOTOS_DESCRIPTION,
            NOTE_PHOTO_DESCRIPTION
        ),
        (READ_TEXT, MARKING_TEXT, NOTE_TEXT)
    );
    let reply = |photos: Json| {
        json!({
            "reads": {"custom.maker": {"value": "Kai", "sure": true, "photos": photos}},
            "marking_photos": [],
            "note": [],
        })
    };
    assert_eq!(check(&observe, &reply(json!(["2"]))), Ok(()));
    assert_eq!(
        check(&observe, &reply(json!([2]))),
        Err("$.reads.custom.maker.photos[0] is not of type string".to_owned())
    );
}

#[test]
fn cr4_c1c_the_instructions_say_labels_and_the_run_is_version_5() {
    let (h, _, run) = run_f(|h, _| {
        observe_reply(h, json!({"reads": {}, "marking_photos": ["3"], "note": []}));
    });
    let observe = request(&h, run, Stage::Observe);
    let condition = request(&h, run, Stage::Condition);
    assert_eq!(
        observe["instructions"],
        json!(format!("{OBSERVE_EK1A} {MENTION_RULE}"))
    );
    assert_eq!(
        condition["instructions"],
        json!(format!("{CONDITION_EK1A} {MENTION_RULE}"))
    );
    for sent in [&observe, &condition] {
        assert!(!sent["instructions"].as_str().unwrap().contains("index"));
    }
    let snapshot: Json =
        serde_json::from_str(h.run_row(run).settings_snapshot.as_deref().unwrap()).unwrap();
    assert_eq!(snapshot["instructions_version"], json!(5));
}

/// The woods read of C2: sure, no listings, naming `photos`.
fn woods_run(photos: Json) -> (Harness, F) {
    let (h, f, _) = run_f(|h, _| {
        observe_reply(
            h,
            json!({"reads": {WOODS: {"value": ["Teak"], "sure": true, "photos": photos}},
                   "marking_photos": [], "note": []}),
        );
    });
    (h, f)
}

#[test]
fn cr4_c2a_a_read_names_its_photos_by_label() {
    let (h, f) = woods_run(json!(["2", "4"]));
    // A position reading would give [10, 21] (the fourth photo sent is 21, label "3").
    assert_eq!(
        stored(&h, WOODS),
        (
            json!(["Teak"]),
            Some(AiConfidence::Medium),
            evidence(&[f.p10, f.p20])
        )
    );
}

#[test]
fn cr4_c2b_a_number_or_a_label_not_sent_names_no_photo() {
    let (h, _) = woods_run(json!([2, "9", "C1"]));
    assert_eq!(
        stored(&h, WOODS),
        (json!(["Teak"]), Some(AiConfidence::Medium), evidence(&[]))
    );
}

fn scratches_run(photos: Json) -> (Harness, F) {
    let (h, f, _) = run_f(|h, _| {
        condition_reply(
            h,
            json!({"reads": {SCRATCHES: {"value": "Minor", "sure": true, "photos": photos}},
                   "note": []}),
        );
    });
    (h, f)
}

#[test]
fn cr4_c2c_a_condition_read_names_its_photo_by_label() {
    let (h, f) = scratches_run(json!(["C2"]));
    assert_eq!(
        stored(&h, SCRATCHES),
        (
            json!("Minor"),
            Some(AiConfidence::Medium),
            evidence(&[f.p30])
        )
    );
    let (h, _) = scratches_run(json!([2]));
    assert_eq!(
        stored(&h, SCRATCHES),
        (json!("Minor"), Some(AiConfidence::Medium), evidence(&[]))
    );
}

fn observe_step_detail(h: &Harness, run: i64) -> String {
    h.steps(run)
        .into_iter()
        .find(|s| s.stage == "observe")
        .expect("the observe step")
        .detail
}

#[test]
fn cr4_c3a_marking_labels_give_the_labels_units() {
    let (h, f, run) = run_f(|h, _| {
        observe_reply(h, json!({"reads": {}, "marking_photos": ["4"], "note": []}));
    });
    let labels: Vec<_> = h
        .model
        .requests()
        .into_iter()
        .filter(|c| c.stage == Some(Stage::Labels))
        .collect();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].unit_key, format!("photo:{}", f.p20));
    let step = h
        .steps(run)
        .into_iter()
        .find(|s| s.stage == "labels")
        .expect("a labels step");
    assert_eq!(
        step.summary,
        format!("Read the marking on [[photo:{}]]", f.p20)
    );
    assert!(
        !observe_step_detail(&h, run).contains("ignored"),
        "{}",
        observe_step_detail(&h, run)
    );

    let (h, _, run) = run_f(|h, _| {
        observe_reply(h, json!({"reads": {}, "marking_photos": ["7"], "note": []}));
    });
    assert!(
        h.model
            .requests()
            .iter()
            .all(|c| c.stage != Some(Stage::Labels))
    );
    let detail = observe_step_detail(&h, run);
    assert!(
        detail
            .lines()
            .any(|l| l == "marking label 7 ignored: not among the photos sent"),
        "{detail}"
    );
}

#[test]
fn cr4_c3b_a_condition_note_names_its_photo_by_label() {
    let (h, f, run) = run_f(|h, _| {
        condition_reply(
            h,
            json!({"reads": {}, "note": [
                {"photo": "C2", "text": "scratch", "keys": []},
                {"photo": 2, "text": "dent", "keys": []},
                {"photo": "", "text": "wear", "keys": []},
            ]}),
        );
    });
    let output: Json = serde_json::from_str(
        &h.outputs(run)
            .into_iter()
            .find(|o| o.stage == "condition")
            .expect("the condition unit")
            .output,
    )
    .unwrap();
    let photos: Vec<(String, Json)> = output["note"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            (
                o["text"].as_str().unwrap().to_owned(),
                o["photo_id"].clone(),
            )
        })
        .collect();
    assert_eq!(
        photos,
        vec![
            ("scratch".to_owned(), json!(f.p30)),
            ("dent".to_owned(), Json::Null),
            ("wear".to_owned(), Json::Null),
        ]
    );
    // The product note ("What research saw") carries the same photos.
    let note = h.service.assemble(h.session_id).unwrap();
    let mut seen: Vec<(String, Option<i64>)> = note
        .observations
        .iter()
        .filter(|o| ["scratch", "dent", "wear"].contains(&o.original.as_str()))
        .map(|o| (o.original.clone(), o.photo_id))
        .collect();
    seen.sort();
    assert_eq!(
        seen,
        vec![
            ("dent".to_owned(), None),
            ("scratch".to_owned(), Some(f.p30)),
            ("wear".to_owned(), None),
        ]
    );
}

/// The observe and condition outputs of `run`.
fn looks(h: &Harness, run: i64) -> Vec<OutputRow> {
    h.outputs(run)
        .into_iter()
        .filter(|o| o.stage == "observe" || o.stage == "condition")
        .collect()
}

/// C4: a finished arranged run on fixture F, its snapshot's version set to `version`, then an
/// older build's follow-up. Returns (harness, first run, second run).
fn follow_up_after(version: u32) -> (Harness, i64, i64) {
    let h = Harness::chair();
    fixture_f(&h);
    observe_reply(
        &h,
        json!({"reads": {WOODS: {"value": ["Teak"], "sure": true, "photos": ["1"]}},
               "marking_photos": [], "note": []}),
    );
    condition_reply(
        &h,
        json!({"reads": {SCRATCHES: {"value": "Minor", "sure": true, "photos": ["C1"]}},
               "note": []}),
    );
    h.changed();
    h.tick(1_000);
    let first = h.runs(h.session_id)[0].id;
    assert_eq!(h.run_row(first).state, RunState::Finished);
    assert_eq!(looks(&h, first).len(), 2);
    h.query(|c| {
        c.execute(
            "UPDATE research_runs SET settings_snapshot = \
             json_set(settings_snapshot, '$.instructions_version', ?1) WHERE id = ?2",
            rusqlite::params![version, first],
        )
        .unwrap()
    });
    h.model.clear_requests();
    let second = h.queue_follow_up();
    h.tick(1_000);
    assert_eq!(h.run_row(second).state, RunState::Finished);
    (h, first, second)
}

fn requests_of(h: &Harness, stage: Stage) -> usize {
    h.model
        .requests()
        .iter()
        .filter(|c| c.stage == Some(stage))
        .count()
}

#[test]
fn cr4_c4a_a_photo_look_of_another_version_is_looked_at_again() {
    let (h, _, second) = follow_up_after(4);
    assert_eq!(requests_of(&h, Stage::Observe), 1);
    assert_eq!(requests_of(&h, Stage::Condition), 1);
    let outputs = looks(&h, second);
    assert_eq!(outputs.len(), 2);
    assert!(
        outputs.iter().all(|o| o.reused_from_run_id.is_none()),
        "{outputs:?}"
    );

    // Control: the same with the snapshot left at 5 copies both looks.
    let (h, first, second) = follow_up_after(5);
    assert_eq!(requests_of(&h, Stage::Observe), 0);
    assert_eq!(requests_of(&h, Stage::Condition), 0);
    let outputs = looks(&h, second);
    assert_eq!(outputs.len(), 2);
    assert!(
        outputs.iter().all(|o| o.reused_from_run_id == Some(first)),
        "{outputs:?}"
    );
}
