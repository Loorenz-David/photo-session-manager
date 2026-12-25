//! MT1A·U1 (`plans/MT1A_activity_signal.md`): the one activity signal (book 09D MC-MG9 §1 (d),
//! 10I §Time in Manager; D41). Every photographer edit (any form, its undo and redo) and every
//! live tape press end Manager's idle; writes the photographer did not make, stored readings and
//! repeats do not. Idle is reached with `idle_now` (as `mg3_c2c`), never by waiting.
use super::mg3_inputs::{configured, report, task};
use crate::tape::{put, stored, table_in};
use psm_core::domain::{
    attribute::AiConfidence,
    measuring::View,
    work::{Desired, OffReason},
};
use psm_testkit::{
    TestApp,
    tape::{DEVICE, TestTape},
};
use serde_json::json;

/// The tape suite's `table` item (SKU `T-1`) on a configured Manager app, its session reported
/// by the window and idle: (app, tape, session, item).
fn idle_table() -> (TestApp, TestTape, i64, i64) {
    let (a, t, s7, item) = table_in(configured());
    report(&a, Some(s7));
    a.app.work.idle_now().unwrap();
    assert_eq!(
        a.app.work.desired(),
        Desired::Nothing,
        "idle before the input"
    );
    (a, t, s7, item)
}

fn values(a: &TestApp, item: i64) -> Vec<(String, String)> {
    a.attributes(Some("shopify"))
        .values(item)
        .unwrap()
        .into_iter()
        .map(|v| (v.key, v.value))
        .collect()
}

fn open(t: &TestTape, session: i64) -> u64 {
    t.runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id
}

#[test]
fn mt1a_c1a_a_live_press_without_a_run_ends_idle() {
    let (a, mut t, s7, item) = idle_table();
    let before = values(&a, item);
    t.press(1, 500_000);
    assert_eq!(a.app.work.desired(), task(s7, "T-1"));
    assert_eq!(values(&a, item), before, "no attribute value changed");
}

#[test]
fn mt1a_c1b_stored_readings_and_repeats_do_not_end_idle() {
    let (a, mut t, _, _) = idle_table();
    t.fake.sync();
    t.fake.item(DEVICE, 1, 500_000);
    t.pump();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "a stored reading");
    // Past the memory's quiet window, so a new id would be live: the seen id is a repeat.
    a.clock.advance(5_000);
    t.wake();
    t.fake.item(DEVICE, 1, 500_000);
    t.pump();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "a repeat");
    t.fake.malformed("0x01");
    t.pump();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "a malformed item");
}

#[test]
fn mt1a_c2a_a_typed_value_ends_idle() {
    let (a, t, s7, item) = table_in(configured());
    report(&a, Some(s7));
    let id = open(&t, s7);
    a.app.work.idle_now().unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing);
    t.runtime.type_value(id, "width", None, "88").unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "T-1"));
    assert_eq!(stored(&a, item, "width"), Some(json!("88")));
}

#[test]
fn mt1a_c2b_a_form_edit_ends_idle() {
    let (a, _t, s7, item) = idle_table();
    put(&a, item, "material", json!("oak"));
    assert_eq!(a.app.work.desired(), task(s7, "T-1"));
}

#[test]
fn mt1a_c2c_undo_and_redo_end_idle() {
    let (a, _t, s7, item) = idle_table();
    put(&a, item, "material", json!("oak"));
    a.app.work.idle_now().unwrap();
    a.history().undo(s7).unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "T-1"), "after undo");
    assert_eq!(stored(&a, item, "material"), None);
    a.app.work.idle_now().unwrap();
    a.history().redo(s7).unwrap();
    assert_eq!(a.app.work.desired(), task(s7, "T-1"), "after redo");
    assert_eq!(stored(&a, item, "material"), Some(json!("oak")));
}

#[test]
fn mt1a_c3_ai_suggestions_and_defaults_are_not_activity() {
    let (a, _t, s7, item) = idle_table();
    let attrs = a.attributes(Some("shopify"));
    attrs
        .ai_suggest(
            item,
            "shape",
            json!("round"),
            AiConfidence::High,
            Some("label"),
            vec![],
        )
        .unwrap();
    assert_eq!(a.app.work.desired(), Desired::Nothing, "an AI suggestion");
    attrs
        .default_set("table", "material", Some(json!("oak")))
        .unwrap();
    assert_eq!(attrs.fill_defaults(item).unwrap(), 1);
    assert_eq!(
        a.history().state(s7).undo.as_deref(),
        Some("Fill defaults"),
        "the step was recorded"
    );
    assert_eq!(a.app.work.desired(), Desired::Nothing, "a filled default");
}

#[test]
fn mt1a_c5_manager_off_no_call_and_outcomes_as_before() {
    let (a, mut t, s7, item) = table_in(TestApp::with_manager().unwrap());
    report(&a, Some(s7));
    t.press(1, 500_000);
    put(&a, item, "material", json!("oak"));
    a.history().undo(s7).unwrap();
    a.tick(60_000).unwrap();
    assert_eq!(a.fake_manager().calls(), vec![], "no call reaches Manager");
    assert_eq!(a.app.work.desired(), Desired::Off(OffReason::NotConfigured));
    assert_eq!(stored(&a, item, "material"), None, "the undo applied");
}
