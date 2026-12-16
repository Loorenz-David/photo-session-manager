//! CR3·U2 (corrections master plan §5 PN1, PM1–PM4; changelog A35 (5)): photo labels in every
//! model call that lists photos, and mentions stored as `[[photo:<id>]]`. Runs on the research
//! harness's Chair item with fixture F's photos (the same structure as the TypeScript and core
//! rows; ids are the store's, so the rows name them by their role in F).

use psm_core::domain::photo::Classification;
use psm_research::{
    api::ResearchApi,
    domain::{RunState, Stage, StepKind},
    rules::mentions::MENTION_RULE,
    stages::{ExecuteOutcome, OBSERVE_UNIT},
    store::{self as rstore, NewStep},
    writer::{api::WriterApi, run::Origin},
};
use serde_json::{Value as Json, json};

use crate::{
    harness::{Harness, SCRATCHES, WOODS},
    w2_writer_run::{put, write_runs},
};
use psm_core::domain::attribute::Provenance;

/// Fixture F on the harness: Main 10 (position 2), 11 (position 1); unreviewed 20 (captured 9),
/// 21 (captured 5); Condition 30 (position 2), 31 (position 1); Deleted 40. Each field holds the
/// store's id of the photo F names by that number.
pub(crate) struct F {
    pub p10: i64,
    pub p11: i64,
    pub p20: i64,
    pub p21: i64,
    pub p30: i64,
    pub p31: i64,
    pub p40: i64,
}

fn set_captured(h: &Harness, photo: i64, at: i64) {
    h.query(|c| {
        c.execute(
            "UPDATE photos SET captured_at=?1 WHERE id=?2",
            rusqlite::params![at, photo],
        )
        .unwrap()
    });
}

/// Adds fixture F's photos to the harness session (each with a research source).
pub(crate) fn fixture_f(h: &Harness) -> F {
    let s = h.session_id;
    // Classifying appends at the end of the group: position 1 first.
    let p11 = h.add_photo_with_preview(s, Classification::Main);
    let p10 = h.add_photo_with_preview(s, Classification::Main);
    let p31 = h.add_photo_with_preview(s, Classification::Condition);
    let p30 = h.add_photo_with_preview(s, Classification::Condition);
    let p20 = h.add_photo_with_preview(s, Classification::Unreviewed);
    let p21 = h.add_photo_with_preview(s, Classification::Unreviewed);
    set_captured(h, p20, 9);
    set_captured(h, p21, 5);
    let p40 = h.add_photo_with_preview(s, Classification::Main);
    h.query(|c| {
        c.execute(
            "UPDATE photos SET classification='deleted', position=NULL WHERE id=?1",
            [p40],
        )
        .unwrap()
    });
    F {
        p10,
        p11,
        p20,
        p21,
        p30,
        p31,
        p40,
    }
}

/// The Observe order of F's photos: Main by position, then unreviewed by id (11, 10, 20, 21).
/// A marking on photo 21 is its label "3" (CR4, EK1A: never its place in the list).
fn script_run(h: &Harness, decide_reason: &str, condition_note: Json) {
    h.model.reply(
        Stage::Observe,
        OBSERVE_UNIT,
        json!({
            "reads": {WOODS: {"value": ["Teak"], "sure": true}},
            "marking_photos": ["3"],
            "note": [{"text": "Two leaves pulled out in [photo 2]", "keys": [WOODS]}],
        }),
    );
    h.model.reply(
        Stage::Labels,
        &format!("photo:{}", photo_21(h)),
        json!({"text": "Stamp on [photo 3]", "labels": {}}),
    );
    h.model.reply(
        Stage::Condition,
        "condition",
        json!({
            "reads": {SCRATCHES: {"value": "Minor", "sure": true}},
            "note": condition_note,
        }),
    );
    h.model.reply(
        Stage::Decide,
        "decide",
        json!({"reasons": {WOODS: decide_reason}}),
    );
}

/// The id of F's photo 21 (the second unreviewed photo added).
fn photo_21(h: &Harness) -> i64 {
    h.query(|c| {
        c.query_row(
            "SELECT id FROM photos WHERE session_id=?1 AND classification='unreviewed' AND captured_at=5",
            [h.session_id],
            |r| r.get(0),
        )
        .unwrap()
    })
}

struct Run {
    h: Harness,
    f: F,
    run: i64,
}

fn run(decide_reason: &str, condition_note: Json) -> Run {
    let h = Harness::chair();
    let f = fixture_f(&h);
    script_run(&h, decide_reason, condition_note);
    let run = h.start_run(&h.stage_config());
    assert_eq!(h.execute(run), ExecuteOutcome::Finished);
    Run { h, f, run }
}

fn plain_run() -> Run {
    run("Seen in the photos.", json!([]))
}

/// The recorded request of the run's call of `stage` (the first one, by call id).
fn request(h: &Harness, run: i64, stage: Stage) -> Json {
    let call = h
        .calls(run)
        .into_iter()
        .find(|c| c.stage == stage.as_str())
        .unwrap_or_else(|| panic!("no {} call", stage.as_str()));
    serde_json::from_str(&call.request).unwrap()
}

/// `text` contains `photo <digit>` (a photo named by a number, PM1).
fn names_a_photo_by_number(text: &str) -> bool {
    text.match_indices("photo ").any(|(at, word)| {
        text[at + word.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    })
}

#[test]
fn cr3_c6a_the_calls_give_each_photo_its_form_label() {
    let Run { h, f, run } = plain_run();
    let observe = request(&h, run, Stage::Observe);
    assert_eq!(
        observe["input"]["photos"],
        json!([
            {"role": "wide", "label": "1"},
            {"role": "closer", "label": "2"},
            {"role": "closer", "label": "4"},
            {"role": "closer", "label": "3"},
        ])
    );
    let condition = request(&h, run, Stage::Condition);
    assert_eq!(
        condition["input"]["photos"],
        json!([{"label": "C1"}, {"label": "C2"}])
    );
    let labels = h
        .calls(run)
        .into_iter()
        .find(|c| c.stage == "labels")
        .expect("a labels call");
    assert_eq!(labels.unit_key, format!("photo:{}", f.p21));
    let labels: Json = serde_json::from_str(&labels.request).unwrap();
    assert_eq!(labels["input"]["photos"], json!([{"label": "3"}]));
    // The images went in the order listed (11, 10, 20, 21; Condition 31, 30).
    assert_eq!(observe_ids(&h, run), vec![f.p11, f.p10, f.p20, f.p21]);
    assert_eq!(condition_ids(&h, run), vec![f.p31, f.p30]);
}

/// The photos the run's Observe step looked at, in the order sent.
fn observe_ids(h: &Harness, run: i64) -> Vec<i64> {
    h.steps(run)
        .into_iter()
        .find(|s| s.stage == "observe")
        .unwrap()
        .photo_ids
}

/// The photos the run's Condition step looked at, in the order sent.
fn condition_ids(h: &Harness, run: i64) -> Vec<i64> {
    h.steps(run)
        .into_iter()
        .find(|s| s.stage == "condition")
        .unwrap()
        .photo_ids
}

#[test]
fn cr3_c6b_stored_steps_name_photos_by_token_only() {
    let Run { h, f, run } = plain_run();
    let steps = h.steps(run);
    let label_step = steps
        .iter()
        .find(|s| s.stage == "labels")
        .expect("a labels step");
    assert_eq!(
        label_step.summary,
        format!("Read the marking on [[photo:{}]]", f.p21)
    );
    assert_eq!(label_step.detail, format!("Stamp on [[photo:{}]]", f.p21));
    for step in &steps {
        assert!(
            !names_a_photo_by_number(&step.summary) && !names_a_photo_by_number(&step.detail),
            "{step:?}"
        );
    }
}

#[test]
fn cr3_c6c_an_old_step_text_is_read_with_the_token() {
    let h = Harness::chair();
    let f = fixture_f(&h);
    let run = h.insert_run(RunState::Finished, None, None);
    let now = h.now();
    h.store()
        .research_transaction(|tx| {
            rstore::insert_step(
                tx.conn(),
                run,
                &NewStep {
                    stage: Stage::Labels.as_str().to_owned(),
                    kind: StepKind::Looked,
                    summary: format!("Read the marking on photo {}", f.p21),
                    detail: String::new(),
                    source_url: None,
                    source_title: None,
                    photo_ids: vec![f.p21],
                    field_keys: Vec::new(),
                },
                now,
            )
        })
        .unwrap();
    let status = ResearchApi::status(h.service.as_ref(), h.session_id).unwrap();
    assert_eq!(
        status.steps[0].summary,
        format!("Read the marking on [[photo:{}]]", f.p21)
    );
}

#[test]
fn cr3_c6d_a_decide_reason_stores_the_photo_it_names() {
    let Run { h, f, .. } = run("[photo 2] shows both leaves; [photo 7] too", json!([]));
    assert_eq!(
        h.row(WOODS).unwrap().ai_reason.as_deref(),
        Some(format!("[[photo:{}]] shows both leaves; a photo too", f.p10).as_str())
    );
}

fn noted_run() -> Run {
    run(
        "Seen in the photos.",
        json!([{"photo": "C2", "text": "Scratch on the top in [photo C2]", "keys": [SCRATCHES]}]),
    )
}

#[test]
fn cr3_c6e_a_condition_note_keeps_its_photo() {
    let Run { h, f, .. } = noted_run();
    let note = h.service.assemble(h.session_id).unwrap();
    let observation = note
        .observations
        .iter()
        .find(|o| o.reference == "c1.1")
        .expect("the condition observation");
    assert_eq!(observation.photo_id, Some(f.p30));
    assert_eq!(observation.photo.as_deref(), Some("[photo C2]"));
    assert_eq!(
        observation.original,
        format!("Scratch on the top in [[photo:{}]]", f.p30)
    );
    let main = note
        .observations
        .iter()
        .find(|o| o.reference == "p1.1")
        .expect("the main observation");
    assert_eq!(
        main.original,
        format!("Two leaves pulled out in [[photo:{}]]", f.p10)
    );
    assert_eq!(main.photo_id, None);
}

/// The writer's default model priced for the fake provider (as the W2 rows do).
fn price_writer_model(h: &Harness) {
    let mut prices = h.research_settings().unwrap()["prices"].clone();
    let rows = prices.as_array_mut().unwrap();
    rows.push(
        json!({"provider": "fake-model", "model": "gpt-6.1-sol", "unit": "input_token",
                     "usd_per_million": "2", "fallback_call_usd": "0.001"}),
    );
    rows.push(
        json!({"provider": "fake-model", "model": "gpt-6.1-sol", "unit": "output_token",
                     "usd_per_million": "10"}),
    );
    h.patch_settings(json!({ "prices": prices }));
}

/// After the noted run, one writer run whose answer has a finding and a question naming photos.
fn writer_run(h: &Harness) -> i64 {
    price_writer_model(h);
    // UCh (NA N3): a research value is never asked about (re-derived: the question's key held
    // the run's suggestion, and the finding was asked): the question's key holds the owner's
    // typed value and the finding is a note.
    put(h, WOODS, json!(["Oak"]), Provenance::Human, None, None);
    h.set_writer_settings(json!({"safeguard": {"field_vs_photos": "note"}}));
    h.model.reply(
        Stage::Write,
        "texts",
        json!({
            "texts": {},
            "findings": [{"type": "field_vs_photos", "keys": [SCRATCHES],
                          "text": "[photo C2] shows a scratch"}],
            "questions": [{"keys": [WOODS], "text": "Is [photo 1] the front?"}],
        }),
    );
    let answer = WriterApi::request(h.service.as_ref(), h.session_id, Origin::WriteTexts).unwrap();
    assert!(answer.queued, "{answer:?}");
    h.tick(0);
    write_runs(h, h.session_id).last().expect("a writer run").id
}

#[test]
fn cr3_c6f_the_writer_reads_and_stores_photo_mentions() {
    let Run { h, f, .. } = noted_run();
    let write = writer_run(&h);
    let sent = request(&h, write, Stage::Write);
    let note = sent["input"]["note"].as_array().unwrap();
    let observation = note
        .iter()
        .find(|o| o["ref"] == "c1.1")
        .expect("the condition observation in the writer input");
    assert_eq!(observation["photo"], json!("[photo C2]"));
    assert_eq!(
        observation["text"],
        json!("Scratch on the top in [photo C2]")
    );
    assert!(
        sent["images"].as_array().unwrap().is_empty(),
        "HW4: no image"
    );
    let stored: Vec<(String, String)> = h.query(|c| {
        let mut statement = c
            .prepare("SELECT kind, text FROM writer_findings WHERE state='open' ORDER BY id")
            .unwrap();
        statement
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    });
    assert_eq!(
        stored,
        vec![
            (
                "finding".to_owned(),
                format!("[[photo:{}]] shows a scratch", f.p30)
            ),
            (
                "question".to_owned(),
                format!("Is [[photo:{}]] the front?", f.p11)
            ),
        ]
    );
    let shown = WriterApi::status(h.service.as_ref(), h.session_id)
        .unwrap()
        .findings;
    assert_eq!(
        shown.iter().map(|v| v.text.clone()).collect::<Vec<_>>(),
        vec![
            format!("[[photo:{}]] shows a scratch", f.p30),
            format!("Is [[photo:{}]] the front?", f.p11),
        ]
    );
}

#[test]
fn cr3_c7a_every_stage_that_names_photos_has_the_mention_rule() {
    let Run { h, run, .. } = noted_run();
    for stage in [
        Stage::Observe,
        Stage::Condition,
        Stage::Labels,
        Stage::Decide,
    ] {
        let sent = request(&h, run, stage);
        assert!(
            sent["instructions"]
                .as_str()
                .unwrap()
                .contains(MENTION_RULE),
            "{}",
            stage.as_str()
        );
    }
    let write = writer_run(&h);
    let sent = request(&h, write, Stage::Write);
    assert!(
        sent["instructions"]
            .as_str()
            .unwrap()
            .contains(MENTION_RULE)
    );
}

#[test]
fn cr3_c7b_a_new_run_records_the_instructions_version() {
    let h = Harness::chair();
    let f = fixture_f(&h);
    assert_ne!(f.p40, f.p10);
    script_run(&h, "Seen in the photos.", json!([]));
    let run = h.queue_follow_up();
    h.tick(1_000);
    assert_eq!(h.run_row(run).state, RunState::Finished);
    let snapshot: Json =
        serde_json::from_str(h.run_row(run).settings_snapshot.as_deref().unwrap()).unwrap();
    assert_eq!(snapshot["instructions_version"], json!(5));
}
