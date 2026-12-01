//! CR17·U4 — the publisher's rules through a writer run (`master_plan_corrections.md` §5 WR2–WR4;
//! book 08C §6 amendment 2026-12-01): rows CR17·C12, C13(b). Runs on the research harness with
//! `FakeModel` replying for stage `write`; the outcome is the number of write calls and the
//! `writer_findings` rows the run leaves.

use psm_core::domain::attribute::{AttributeGroup, CoreType, Provenance};
use serde_json::{Value as Json, json};

use crate::{
    harness::Harness,
    w1_note::{add_definitions, definition, layout},
    w2_writer_run::{finding_row, put},
    w2_writer_writes::{
        CLEAN_PARAGRAPHS, CLEAN_REPORT, CLEAN_TITLE, REPORT, answer, clean, run_with,
        texts_harness, write_requests,
    },
};

const SCRATCHES: &str = "custom.condition_scratches";
const UPHOLSTERY: &str = "custom.condition_upholstery";

/// A severity field of the Condition step.
fn severity(h: &Harness, key: &str, label: &str) {
    let mut field = definition(key, label, CoreType::Choice, AttributeGroup::Condition);
    field.choices = psm_core::mechanisms::values::SEVERITY_SET
        .iter()
        .map(|c| (*c).to_owned())
        .collect();
    add_definitions(h, vec![field]);
}

/// The Texts item with the condition report and `Condition.Scratches` = Minor (a fact).
fn scratched() -> Harness {
    let h = texts_harness(true);
    severity(&h, SCRATCHES, "Condition.Scratches");
    layout(&h, "Texts", AttributeGroup::Condition, &[REPORT, SCRATCHES]);
    put(&h, SCRATCHES, json!("Minor"), Provenance::Human, None, None);
    h
}

/// The rewrite's answer: only the condition report, `report`.
fn rewrite(report: &str) -> Json {
    json!({
        "texts": {"condition_report": {"text": report, "facts": [], "reason": "Again."}},
        "findings": [], "questions": [],
    })
}

/// The run's `writer_findings` rows as (kind, type, mode, state, keys).
fn findings(h: &Harness, run: i64) -> Vec<(String, String, String, String, Json)> {
    h.query(|c| {
        let mut stmt = c
            .prepare(
                "SELECT kind,type,mode,state,keys FROM writer_findings WHERE run_id=?1 ORDER BY id",
            )
            .unwrap();
        stmt.query_map([run], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                serde_json::from_str(&r.get::<_, String>(4)?).unwrap(),
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    })
}

#[test]
fn cr17_c12a_a_condition_still_missing_after_the_rewrite_is_a_note() {
    let h = scratched();
    // Neither report names a scratch (nor a scuff, scrape or mark).
    let run = run_with(&h, clean(), Some(rewrite(CLEAN_REPORT)));
    assert_eq!(write_requests(&h).len(), 2);
    let rows = findings(&h, run);
    assert_eq!(
        rows,
        [(
            "finding".to_owned(),
            "missing_in_text".to_owned(),
            "note".to_owned(),
            "open".to_owned(),
            json!([SCRATCHES]),
        )]
    );
    assert!(!rows.iter().any(|r| r.2 == "ask"));
}

#[test]
fn cr17_c12b_a_rewrite_that_names_it_leaves_no_finding() {
    let h = scratched();
    let fixed = "Good. The frame was cleaned and oiled. A few light scratches on the seat rails. \
                 Stable, with no loose joints.";
    let run = run_with(&h, clean(), Some(rewrite(fixed)));
    assert_eq!(write_requests(&h).len(), 2);
    assert!(
        !findings(&h, run).iter().any(|r| r.1 == "missing_in_text"),
        "{:?}",
        findings(&h, run)
    );
}

#[test]
fn cr17_c13b_a_field_the_owner_answered_about_is_not_asked_again() {
    let h = texts_harness(true);
    severity(&h, UPHOLSTERY, "Condition.Upholstery");
    layout(
        &h,
        "Texts",
        AttributeGroup::Condition,
        &[REPORT, UPHOLSTERY],
    );
    finding_row(
        &h,
        "question",
        &[UPHOLSTERY],
        "question|custom.condition_upholstery||is the fabric marked",
        "Is the fabric marked?",
        "answered",
        Some("It is new fabric."),
        Some(h.now()),
    );
    let mut reply = answer(CLEAN_TITLE, &CLEAN_PARAGRAPHS, CLEAN_REPORT);
    reply["questions"] = json!([
        {"keys": [UPHOLSTERY], "text": "Are the specks on the seat marks in the fabric?"},
    ]);
    let run = run_with(&h, reply, None);
    let open_on_upholstery: Vec<_> = findings(&h, run)
        .into_iter()
        .filter(|r| r.0 == "question" && r.3 == "open")
        .filter(|r| r.4.as_array().unwrap().contains(&json!(UPHOLSTERY)))
        .collect();
    assert_eq!(open_on_upholstery, vec![]);
}
