//! UCh (book 08C §7A; contracts WL, NA, NC of `master_plan_uc_review.md` §5; D-R7, D-R8, D-R11):
//! the writer's request states the stored lengths and the post-check uses the same numbers, a
//! short description is never padded (unit 1, rows UCh·C2, C4(b)); the never-ask rules through a
//! run (unit 2, rows UCh·C8); the owner's note in the input and the facts (unit 3, rows UCh·C10).
//! Runs on the research harness with `FakeModel` replying for stage `write`.

use psm_research::writer::{
    config::Lengths,
    defaults::{GRADE_OFF, INSTRUCTION_EN, lengths_text, switch_sentence},
    postcheck::word_count,
};
use serde_json::{Value as Json, json};

use crate::{
    harness::Harness,
    w2_writer_run::DESCRIPTION,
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
