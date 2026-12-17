//! UCp (book 08C §7B; contract WV of `master_plan_uc_1217.md` §6): a trusted research value is a
//! fact for the writer, in its input and its post-check (unit 1, rows UCp·C1(a–e), C2); the
//! writer status says when a value the texts left out became a fact (UCp·C3). Unit 2: the new
//! shipped instruction in the request (UCp·C6). Runs on the research harness with `FakeModel`
//! replying for stage `write`.

use psm_core::domain::attribute::{AiConfidence, AiStatus, Provenance};
use psm_research::writer::{
    api::WriterApi,
    config::Lengths,
    defaults::{
        GRADE_OFF, INSTRUCTION_EN, INSTRUCTION_EN_V2, INSTRUCTION_SV, lengths_text, switch_sentence,
    },
};
use serde_json::{Value as Json, json};

use crate::{
    harness::Harness,
    uch_writer::result_of,
    w2_writer_run::{ERA, put, write_runs},
    w2_writer_writes::{
        CLEAN_PARAGRAPHS, CLEAN_REPORT, CLEAN_TITLE, answer, clean, run_with, texts_harness,
        write_requests,
    },
};

/// The fixture of unit 1: `texts_harness(true)`, `ERA` among the fill keys, an unchecked low
/// `ERA` = "1960s" suggestion (`status` / `confidence` as given), trusted or not.
fn era_harness(trusted: bool, status: AiStatus, confidence: AiConfidence) -> Harness {
    let h = texts_harness(true);
    fill_era(&h);
    trust(&h, trusted);
    put(
        &h,
        ERA,
        json!("1960s"),
        Provenance::Ai,
        Some(status),
        Some(confidence),
    );
    h
}

/// Research settings with `ERA` among the fill keys (besides the test settings' own).
fn fill_era(h: &Harness) {
    let mut fill = h.research_settings().unwrap()["fill_keys"].clone();
    fill.as_array_mut().unwrap().push(json!(ERA));
    h.patch_settings(json!({ "fill_keys": fill }));
}

/// Research `trusted_keys`: `[ERA]` or `[]` (as `uci_trust.rs` patches it).
fn trust(h: &Harness, trusted: bool) {
    let keys: Vec<&str> = if trusted { vec![ERA] } else { vec![] };
    h.patch_settings(json!({ "trusted_keys": keys }));
}

/// The `ERA` entry of the stored input of the session's latest writer run.
fn era_entry(h: &Harness) -> Json {
    let run = write_runs(h, h.session_id).pop().unwrap();
    let input: Json = serde_json::from_str(run.input_snapshot.as_deref().unwrap()).unwrap();
    input["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["key"] == ERA)
        .cloned()
        .unwrap()
}

fn era_after_a_run(h: &Harness) -> Json {
    run_with(h, clean(), None);
    era_entry(h)
}

#[test]
fn ucp_c1a_a_trusted_low_value_is_a_fact() {
    let h = era_harness(true, AiStatus::Suggested, AiConfidence::Low);
    let era = era_after_a_run(&h);
    assert_eq!(era["value"], json!("1960s"));
    assert_eq!(era["decision"], json!("unchecked"));
    assert_eq!(era["fact"], json!(true));
}

#[test]
fn ucp_c1b_an_untrusted_low_value_is_no_fact() {
    let h = era_harness(false, AiStatus::Suggested, AiConfidence::Low);
    let era = era_after_a_run(&h);
    assert_eq!(era["value"], json!("1960s"));
    assert_eq!(era["fact"], json!(false));
}

#[test]
fn ucp_c1c_trust_without_the_fill_key_has_no_effect() {
    let h = texts_harness(true);
    trust(&h, true);
    let fill = h.research_settings().unwrap()["fill_keys"].clone();
    assert!(!fill.as_array().unwrap().contains(&json!(ERA)));
    put(
        &h,
        ERA,
        json!("1960s"),
        Provenance::Ai,
        Some(AiStatus::Suggested),
        Some(AiConfidence::Low),
    );
    assert_eq!(era_after_a_run(&h)["fact"], json!(false));
}

#[test]
fn ucp_c1d_a_cleared_trusted_value_stays_out() {
    let h = era_harness(true, AiStatus::Cleared, AiConfidence::Low);
    let era = era_after_a_run(&h);
    assert_eq!(era["value"], Json::Null);
    assert_eq!(era["fact"], json!(false));
}

#[test]
fn ucp_c1e_an_untrusted_medium_value_is_a_fact() {
    let h = era_harness(false, AiStatus::Suggested, AiConfidence::Medium);
    assert_eq!(era_after_a_run(&h)["fact"], json!(true));
}

/// The scripted description: the clean paragraphs and a bare year.
fn with_1960() -> Json {
    let mut paragraphs = CLEAN_PARAGRAPHS.to_vec();
    paragraphs.push("It was made around 1960.");
    answer(CLEAN_TITLE, &paragraphs, CLEAN_REPORT)
}

/// The `years` hits of the run's first attempt.
fn first_years_hits(h: &Harness, run: i64) -> Vec<Json> {
    result_of(h, run)["hits"][0]["hits"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| hit["code"] == "years")
        .cloned()
        .collect()
}

#[test]
fn ucp_c2a_the_post_check_accepts_a_trusted_year() {
    let h = era_harness(true, AiStatus::Suggested, AiConfidence::Low);
    let run = run_with(&h, with_1960(), Some(with_1960()));
    assert_eq!(first_years_hits(&h, run), Vec::<Json>::new());
}

#[test]
fn ucp_c2b_an_untrusted_low_year_is_still_a_hit() {
    let h = era_harness(false, AiStatus::Suggested, AiConfidence::Low);
    let run = run_with(&h, with_1960(), Some(with_1960()));
    assert_eq!(
        first_years_hits(&h, run),
        vec![json!({"text": "description", "code": "years",
                    "detail": "1960 is not in the fields or the note"})]
    );
}

fn new_facts(h: &Harness) -> bool {
    WriterApi::status(h.service.as_ref(), h.session_id)
        .unwrap()
        .new_facts
}

/// C3(a)'s start: untrusted, a run that wrote the texts.
fn written_untrusted() -> Harness {
    let h = era_harness(false, AiStatus::Suggested, AiConfidence::Low);
    run_with(&h, clean(), None);
    h
}

#[test]
fn ucp_c3a_trusting_a_value_the_texts_left_out_shows_new_facts() {
    let h = written_untrusted();
    assert!(!new_facts(&h));
    trust(&h, true);
    assert!(new_facts(&h));
}

#[test]
fn ucp_c3b_accepting_a_value_the_texts_left_out_shows_new_facts() {
    let h = written_untrusted();
    put(
        &h,
        ERA,
        json!("1960s"),
        Provenance::Ai,
        Some(AiStatus::Accepted),
        Some(AiConfidence::Low),
    );
    assert!(new_facts(&h));
}

#[test]
fn ucp_c3c_texts_written_again_clear_new_facts() {
    let h = written_untrusted();
    trust(&h, true);
    assert!(new_facts(&h));
    run_with(&h, clean(), None);
    assert!(!new_facts(&h));
}

#[test]
fn ucp_c3d_never_written_shows_no_new_facts() {
    let h = era_harness(false, AiStatus::Suggested, AiConfidence::Low);
    trust(&h, true);
    assert!(!new_facts(&h));
}

#[test]
fn ucp_c3e_a_value_typed_after_the_run_is_no_new_fact() {
    let h = texts_harness(true);
    fill_era(&h);
    run_with(&h, clean(), None);
    assert_eq!(era_entry(&h)["value"], Json::Null);
    put(&h, ERA, json!("1960s"), Provenance::Human, None, None);
    assert!(!new_facts(&h));
}

#[test]
fn ucp_c3f_trust_removed_again_hides_new_facts() {
    let h = written_untrusted();
    trust(&h, true);
    assert!(new_facts(&h));
    trust(&h, false);
    assert!(!new_facts(&h));
}

// UCp·C6 (08C §7B.3; WV.4–WV.5): the instruction a writer run sends.

/// The instructions of the first write call of one run under the stored `writer` slot `slot`.
fn sent_under(slot: Option<Json>) -> String {
    let h = texts_harness(true);
    if let Some(slot) = slot {
        h.set_writer_settings(slot);
    }
    run_with(&h, clean(), None);
    write_requests(&h)[0].instructions.clone()
}

#[test]
fn ucp_c6a_an_unedited_owner_gets_the_new_instruction() {
    let sent = sent_under(None);
    let expected = format!(
        "{INSTRUCTION_EN}\n\n{}\n\n{}",
        lengths_text(&Lengths::default(), "en"),
        switch_sentence(GRADE_OFF, "English")
    );
    assert!(sent.starts_with(&expected), "{sent}");
    assert!(!sent.contains("Never a sales line"), "{sent}");
}

#[test]
fn ucp_c6b_a_stored_copy_of_the_old_shipped_text_follows_the_new_one() {
    let sent = sent_under(Some(json!({
        "defaults_version": 2,
        "instructions": {"English": {"text": INSTRUCTION_EN_V2, "versions": []}},
    })));
    assert!(sent.starts_with(INSTRUCTION_EN), "{sent}");
    assert!(!sent.starts_with(INSTRUCTION_EN_V2), "{sent}");
}

#[test]
fn ucp_c6c_swedish_gets_the_new_swedish_instruction() {
    let sent = sent_under(Some(json!({"language": "Swedish"})));
    assert!(sent.starts_with(INSTRUCTION_SV), "{sent}");
}

#[test]
fn ucp_c6d_an_edited_instruction_is_never_replaced() {
    let sent = sent_under(Some(json!({
        "defaults_version": 2,
        "instructions": {"English": {"text": "Write short.", "versions": []}},
    })));
    assert!(sent.starts_with("Write short.\n\n"), "{sent}");
}
