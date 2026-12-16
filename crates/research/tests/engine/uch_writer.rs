//! UCh (book 08C §7A; contracts WL, NA, NC of `master_plan_uc_review.md` §5; D-R7, D-R8, D-R11):
//! the writer's request states the stored lengths and the post-check uses the same numbers, a
//! short description is never padded (unit 1, rows UCh·C2, C4(b)); the never-ask rules through a
//! run (unit 2, rows UCh·C8); the owner's note in the input and the facts (unit 3, rows UCh·C10).
//! Runs on the research harness with `FakeModel` replying for stage `write`.

use psm_core::{
    domain::attribute::{AiConfidence, AiStatus, AttributeGroup, CoreType, Provenance},
    services::dimension_guide::DimensionGuideService,
};
use psm_research::writer::{
    config::Lengths,
    defaults::{GRADE_OFF, INSTRUCTION_EN, lengths_text, switch_sentence},
    postcheck::word_count,
};
use serde_json::{Value as Json, json};

use crate::{
    harness::{DESIGNER, Harness, WOOD},
    w1_note::{add_definitions, definition, layout},
    w2_writer_run::{DESCRIPTION, ERA, put},
    w2_writer_writes::{
        CLEAN_REPORT, CLEAN_TITLE, answer, run_with, texts_harness, write_requests,
    },
};

/// The instructions of the run's first write call, as the fake received them.
fn first_instructions(h: &Harness) -> String {
    write_requests(h)[0].instructions.clone()
}

/// The result unit's output of a writer run.
pub(crate) fn result_of(h: &Harness, run: i64) -> Json {
    let row = h
        .outputs(run)
        .into_iter()
        .find(|o| o.stage == "write" && o.unit_key == "result")
        .expect("no result unit");
    serde_json::from_str(&row.output).unwrap()
}

/// A clean description of exactly `n` words.
fn description_of(n: usize) -> String {
    let opening = "A dining chair made in Denmark with a frame of solid teak.";
    let rest = n - word_count(opening);
    format!("{opening} {}.", vec!["teak"; rest].join(" "))
}

#[test]
fn uch_c2a_the_request_states_the_lengths_after_the_instruction() {
    let h = texts_harness(true);
    run_with(
        &h,
        answer(CLEAN_TITLE, &[description_of(60).as_str()], CLEAN_REPORT),
        None,
    );
    let expected = format!(
        "{INSTRUCTION_EN}\n\n{}\n\n{}",
        lengths_text(&Lengths::default(), "en"),
        switch_sentence(GRADE_OFF, "English")
    );
    let sent = first_instructions(&h);
    assert!(sent.starts_with(&expected), "{sent}");
}

#[test]
fn uch_c2b_an_owner_edited_instruction_is_sent_unchanged_with_the_lengths() {
    let h = texts_harness(true);
    h.set_writer_settings(json!({
        "defaults_version": 2,
        "instructions": {"English": {"text": "Write short.", "versions": []}},
    }));
    run_with(
        &h,
        answer(CLEAN_TITLE, &[description_of(60).as_str()], CLEAN_REPORT),
        None,
    );
    let sent = first_instructions(&h);
    assert!(sent.starts_with("Write short.\n\n"), "{sent}");
    assert!(
        sent.contains(&lengths_text(&Lengths::default(), "English")),
        "{sent}"
    );
}

#[test]
fn uch_c2c_the_post_check_uses_the_lengths_the_request_stated() {
    let h = texts_harness(true);
    h.set_writer_settings(json!({
        "defaults_version": 2,
        "lengths": {"description_min_words": 50, "description_max_words": 90},
    }));
    let long = description_of(95);
    assert_eq!(word_count(&long), 95);
    let retry = json!({
        "texts": {"description": {"text": long, "facts": [], "reason": "Again."}},
        "findings": [], "questions": [],
    });
    let run = run_with(
        &h,
        answer(CLEAN_TITLE, &[long.as_str()], CLEAN_REPORT),
        Some(retry),
    );
    assert!(first_instructions(&h).contains("50 to 90 words"));
    let first_hits = &result_of(&h, run)["hits"][0]["hits"];
    assert_eq!(
        first_hits,
        &json!([{"text": "description", "code": "length", "detail": "95 words (50 to 90)"}])
    );
}

#[test]
fn uch_c4b_a_short_description_is_offered_as_written_without_a_retry() {
    let h = texts_harness(true);
    let short = "A dining chair made in Denmark with a frame of solid teak and a seat of woven \
                 papercord. We cleaned and oiled the teak frame.";
    assert_eq!(word_count(short), 25);
    run_with(&h, answer(CLEAN_TITLE, &[short], CLEAN_REPORT), None);
    assert_eq!(write_requests(&h).len(), 1);
    let stored: Json = serde_json::from_str(&h.row(DESCRIPTION).unwrap().value).unwrap();
    assert_eq!(stored, json!(short));
}

// UCh·C8 (NA through a run; D-R11).
const WIDTH: &str = "dims.width";
const COUNTRY: &str = "custom.country";
const QUANTITY: &str = "custom.quantity";

/// The writer item of [`texts_harness`] with width, country and quantity on its Details step;
/// with `guide`, its type's Dimension guide has a dimension on `dims.width`. The width is typed
/// (`120`), the country an unchecked research suggestion, the quantity empty.
fn never_ask_harness(guide: bool) -> Harness {
    let h = texts_harness(true);
    add_definitions(
        &h,
        vec![
            definition(WIDTH, "Width", CoreType::Decimal, AttributeGroup::Details),
            definition(COUNTRY, "Country", CoreType::Text, AttributeGroup::Details),
            definition(
                QUANTITY,
                "Quantity",
                CoreType::Integer,
                AttributeGroup::Details,
            ),
        ],
    );
    layout(
        &h,
        "Texts",
        AttributeGroup::Details,
        &[DESIGNER, ERA, WOOD, WIDTH, COUNTRY, QUANTITY],
    );
    if guide {
        DimensionGuideService::new(h.app.store())
            .dimension_add("Texts", WIDTH)
            .unwrap();
    }
    put(&h, WIDTH, json!("120"), Provenance::Human, None, None);
    put(
        &h,
        COUNTRY,
        json!("Denmark"),
        Provenance::Ai,
        Some(AiStatus::Suggested),
        Some(AiConfidence::Low),
    );
    h
}

/// The clean answer asking `questions` (`(keys, text)`).
fn asking(questions: &[(&[&str], &str)]) -> Json {
    let mut reply = answer(CLEAN_TITLE, &[description_of(60).as_str()], CLEAN_REPORT);
    reply["questions"] = questions
        .iter()
        .map(|(keys, text)| json!({"keys": keys, "text": text}))
        .collect();
    reply
}

/// The texts of the questions a run stored.
fn stored_questions(h: &Harness, run: i64) -> Vec<String> {
    h.query(|c| {
        let mut stmt = c
            .prepare(
                "SELECT text FROM writer_findings WHERE run_id=?1 AND kind='question' ORDER BY id",
            )
            .unwrap();
        stmt.query_map([run], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    })
}

#[test]
fn uch_c8a_a_run_asks_only_the_quantity_question() {
    let h = never_ask_harness(true);
    let run = run_with(
        &h,
        asking(&[
            (&[], "Is this a side table?"),
            (&[WIDTH], "Is the width 120 cm?"),
            (&[COUNTRY], "Is it Danish?"),
            (&[QUANTITY], "How many chairs are sold?"),
        ]),
        None,
    );
    assert_eq!(stored_questions(&h, run), ["How many chairs are sold?"]);
    assert_eq!(result_of(&h, run)["dropped_questions"], json!([]));
}

#[test]
fn uch_c8b_without_a_guide_a_question_on_a_width_field_is_asked() {
    let h = never_ask_harness(false);
    let run = run_with(&h, asking(&[(&[WIDTH], "Is the width 120 cm?")]), None);
    assert_eq!(stored_questions(&h, run), ["Is the width 120 cm?"]);
}

// UCh·C10 (08C §7A.4): the owner's note reaches the writer as `owner_note` and as facts.
const NOTE: &str = psm_core::services::attributes::LOCAL_WRITER_NOTE;

/// The input of the run's first write call.
fn first_input(h: &Harness) -> Json {
    write_requests(h)[0].input.clone()
}

fn with_note(h: &Harness, note: &str) {
    put(h, NOTE, json!(note), Provenance::Human, None, None);
}

#[test]
fn uch_c10a_the_note_is_sent_trimmed_as_owner_note_never_as_a_field() {
    let h = texts_harness(true);
    with_note(&h, "  Model 6431 by Børge Mogensen  ");
    run_with(
        &h,
        answer(CLEAN_TITLE, &[description_of(60).as_str()], CLEAN_REPORT),
        None,
    );
    let input = first_input(&h);
    assert_eq!(input["owner_note"], json!("Model 6431 by Børge Mogensen"));
    let keys: Vec<&str> = input["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["key"].as_str().unwrap())
        .collect();
    assert!(!keys.contains(&NOTE), "{keys:?}");
}

#[test]
fn uch_c10b_a_blank_note_is_not_sent() {
    let h = texts_harness(true);
    with_note(&h, "   ");
    run_with(
        &h,
        answer(CLEAN_TITLE, &[description_of(60).as_str()], CLEAN_REPORT),
        None,
    );
    assert!(
        first_input(&h).get("owner_note").is_none(),
        "{}",
        first_input(&h)
    );
}

/// The codes of the first attempt's hits of a run.
fn first_codes(h: &Harness, run: i64) -> Vec<String> {
    result_of(h, run)["hits"][0]["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["code"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn uch_c10c_names_from_the_note_are_facts_for_the_post_check() {
    let named = "Designed by Børge Mogensen in Denmark. Model 6431 is a dining chair with a frame \
                 of solid teak and a seat of woven papercord. We cleaned the frame, oiled the teak \
                 and rewove the seat with new natural papercord, so the chair is ready for daily \
                 use again at a dining table.";
    let run_named = |note: Option<&str>| {
        let h = texts_harness(true);
        // An unchecked, low designer suggestion: an attribution name that is no fact.
        put(
            &h,
            DESIGNER,
            json!("Børge Mogensen"),
            Provenance::Ai,
            Some(AiStatus::Suggested),
            Some(AiConfidence::Low),
        );
        if let Some(note) = note {
            with_note(&h, note);
        }
        let retry = json!({
            "texts": {"description": {"text": named, "facts": [], "reason": "Again."}},
            "findings": [], "questions": [],
        });
        let run = run_with(&h, answer(CLEAN_TITLE, &[named], CLEAN_REPORT), Some(retry));
        first_codes(&h, run)
    };
    // Without the note the designer is a Names hit (the control).
    assert!(run_named(None).contains(&"names".to_owned()));
    let with = run_named(Some("  Model 6431 by Børge Mogensen  "));
    assert!(
        !with.iter().any(|c| c == "names" || c == "models"),
        "{with:?}"
    );
}
