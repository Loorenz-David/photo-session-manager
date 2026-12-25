//! MT1 U2: the measuring run (views, arming, closing, steps, the acceptance table, the review
//! pause, choosing, typing, Done), on the production runtime with the fake tape.
use super::{counted, definition, put, round_rule, stored, table};
use psm_core::{
    domain::{
        attribute::CoreType,
        dimension_guide::GuideEntity,
        measuring::{
            CloseReason, MeasuringSnapshot, NoticeCode, Page, PhaseName, Position, StepKind, View,
        },
    },
    events::AppEvent,
    ports::{clock::Clock, events::EventSink},
    services::dimension_guide::DimensionGuideService,
};
use psm_testkit::{
    TestApp,
    tape::{DEVICE, TestTape},
};
use serde_json::json;

fn at(key: &str, entry: Option<u32>) -> Option<Position> {
    Some(Position {
        key: key.into(),
        entry,
    })
}

fn open(t: &TestTape, session: i64) -> u64 {
    t.runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id
}

fn changes(t: &TestTape) -> Vec<MeasuringSnapshot> {
    t.events()
        .into_iter()
        .filter_map(|e| match e {
            AppEvent::MeasuringChanged { snapshot } => Some(*snapshot),
            _ => None,
        })
        .collect()
}

fn values(a: &TestApp, item: i64) -> Vec<(String, String)> {
    a.attributes(Some("shopify"))
        .values(item)
        .unwrap()
        .into_iter()
        .map(|v| (v.key, v.value))
        .collect()
}

#[test]
fn mt1_c5a_rule_key_in_the_form_arms_on_properties() {
    let (a, t, session, _) = table();
    round_rule(&a);
    let seed = a.clock.now_ms().max(1) as u64 * 1_000;
    let snapshot = t.runtime.open(View::Mac, session).unwrap();
    assert!(snapshot.rev > seed);
    let run = snapshot.run.unwrap();
    assert_eq!(run.run_id, seed);
    assert_eq!(run.page, Page::Properties);
    assert_eq!(run.phase, None);
    assert_eq!(run.position, None);
    assert!(run.views.mac);
    assert!(run.views.phones.is_empty());
    assert_eq!(run.header.item_type, "table");
    assert_eq!(run.header.id_line, "T-1");
}

#[test]
fn mt1_c5b_no_property_field_arms_on_the_first_empty_guide_step() {
    let (a, t, session, _) = table();
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.run_id, a.clock.now_ms().max(1) as u64 * 1_000);
    assert_eq!(run.page, Page::Dimensions);
    assert_eq!(run.phase, Some(PhaseName::Ready));
    assert_eq!(run.position, at("width", None));
    assert_eq!(
        run.steps.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
        vec!["width", "depth", "height", "extension_lengths"]
    );
}

#[test]
fn mt1_c5c_opening_again_joins_the_same_run() {
    let (a, mut t, session, _) = table();
    round_rule(&a);
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.press(1, 1_000_000);
    let before = t.runtime.snapshot().run.unwrap();
    let after = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(after.run_id, id);
    assert_eq!(after.page, Page::Dimensions);
    assert_eq!(
        (after.page, after.position, after.steps),
        (before.page, before.position, before.steps)
    );
}

#[test]
fn mt1_c5d_unassigned_session_cannot_arm_a_run() {
    let (a, t, _, _) = table();
    let unassigned = a.sessions().unassigned().unwrap();
    a.store()
        .set_active_session_id(Some(unassigned.session.id))
        .unwrap();
    let error = t
        .runtime
        .open(View::Mac, unassigned.session.id)
        .unwrap_err();
    assert_eq!(error.code(), "nothing_to_measure");
    assert!(t.runtime.snapshot().run.is_none());
    assert!(changes(&t).is_empty());
}

#[test]
fn mt1_c5e_a_session_that_is_not_active_cannot_arm() {
    let (a, t, _session, _) = table();
    let (_, second) = a
        .items()
        .create_local("T-2", "Other", "table", None)
        .unwrap();
    let error = t.runtime.open(View::Mac, second.session.id).unwrap_err();
    assert_eq!(error.code(), "session_changed");
    assert!(t.runtime.snapshot().run.is_none());
    assert!(changes(&t).is_empty());
}

#[test]
fn mt1_c5f_an_item_swapped_without_an_event_closes_then_rearms() {
    let (a, t, session, _) = table();
    let seed = a.clock.now_ms().max(1) as u64 * 1_000;
    let old = open(&t, session);
    let (other, _) = a
        .items()
        .create_local("T-2", "Other", "table", None)
        .unwrap();
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE sessions SET item_id = ?1 WHERE id = ?2",
            [other.id, session],
        )
        .unwrap();
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(old, seed);
    assert_eq!(run.run_id, seed + 1);
    assert_eq!(run.item_id, other.id);
    let seen = changes(&t);
    let n = seen.len();
    let closed = &seen[n - 2];
    assert!(closed.run.is_none());
    assert_eq!(closed.closed.as_ref().unwrap().run_id, seed);
    assert_eq!(closed.closed.as_ref().unwrap().why, CloseReason::Rearmed);
    assert_eq!(seen[n - 1].run.as_ref().unwrap().run_id, seed + 1);
}

#[test]
fn mt1_c6a_done_closes_the_run() {
    let (_a, t, session, _) = table();
    let id = open(&t, session);
    let closed = t.runtime.done(id).unwrap();
    assert!(closed.run.is_none());
    let why = closed.closed.unwrap();
    assert_eq!((why.run_id, why.why), (id, CloseReason::Done));
    assert_eq!(
        changes(&t).last().unwrap().closed.as_ref().unwrap().why,
        CloseReason::Done
    );
}

#[test]
fn mt1_c6b_the_last_view_leaving_closes_the_run() {
    let (_a, t, session, _) = table();
    let id = open(&t, session);
    let closed = t.runtime.leave(View::Mac, id).unwrap();
    assert!(closed.run.is_none());
    assert_eq!(closed.closed.unwrap().why, CloseReason::ViewsLeft);
}

#[test]
fn mt1_c6c_switching_the_active_session_closes_the_run() {
    let (a, mut t, session, _) = table();
    open(&t, session);
    let (_, other) = a
        .items()
        .create_local("T-2", "Other", "table", None)
        .unwrap();
    psm_integrations::session_switch::open(&a.app.handles(), other.session.id).unwrap();
    t.pump();
    let snapshot = t.runtime.snapshot();
    assert!(snapshot.run.is_none());
    assert_eq!(snapshot.closed.unwrap().why, CloseReason::SessionSwitched);
}

#[test]
fn mt1_c6d_the_sessions_item_changing_or_going_closes_the_run() {
    for deleted in [false, true] {
        let (a, mut t, session, item) = table();
        open(&t, session);
        let (other, _) = a
            .items()
            .create_local("T-2", "Other", "table", None)
            .unwrap();
        let db = rusqlite::Connection::open(a.app.paths.db()).unwrap();
        if deleted {
            // The session still points at an item that is gone.
            db.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
            db.execute("DELETE FROM items WHERE id = ?1", [item])
                .unwrap();
        } else {
            db.execute(
                "UPDATE sessions SET item_id = ?1 WHERE id = ?2",
                [other.id, session],
            )
            .unwrap();
        }
        a.app.handles().events.emit(AppEvent::SessionChanged {
            session_id: session,
        });
        t.pump();
        let snapshot = t.runtime.snapshot();
        assert!(snapshot.run.is_none(), "deleted: {deleted}");
        assert_eq!(snapshot.closed.unwrap().why, CloseReason::ItemChanged);
    }
}

#[test]
fn mt1_c6e_a_closed_run_takes_no_reading_and_no_action() {
    let (a, mut t, session, item) = table();
    let id = open(&t, session);
    t.runtime.done(id).unwrap();
    let rev = t.runtime.snapshot().rev;
    let emitted = changes(&t).len();
    t.press(77, 1_000_000);
    assert!(values(&a, item).is_empty());
    assert_eq!(
        t.runtime.choose(id, "width", None).unwrap_err().code(),
        "run_changed"
    );
    assert_eq!(t.runtime.snapshot().rev, rev);
    assert_eq!(changes(&t).len(), emitted);
}

#[test]
fn mt1_c6f_an_old_run_id_cannot_type_into_the_new_run() {
    let (a, t, session, item) = table();
    let old = open(&t, session);
    t.runtime.done(old).unwrap();
    assert_eq!(open(&t, session), old + 1);
    let rev = t.runtime.snapshot().rev;
    let error = t.runtime.type_value(old, "width", None, "40").unwrap_err();
    assert_eq!(error.code(), "run_changed");
    assert_eq!(t.runtime.snapshot().rev, rev);
    assert!(values(&a, item).is_empty());
}

#[test]
fn mt1_c7a_the_set_in_use_gives_the_steps() {
    let (a, t, session, item) = table();
    let set = round_rule(&a);
    let guide = DimensionGuideService::new(a.store());
    let original = guide.get("table").unwrap();
    guide
        .set_leave_out(set, GuideEntity::Dimension, original.dimensions[1].id)
        .unwrap();
    put(&a, item, "shape", json!("round"));
    put(&a, item, "material", json!("oak"));
    let id = open(&t, session);
    let run = t.runtime.continue_to_dimensions(id).unwrap().run.unwrap();
    let expected = guide.for_session(session).unwrap().dimensions;
    assert_eq!(
        expected
            .iter()
            .map(|d| d.attribute_key.as_str())
            .collect::<Vec<_>>(),
        vec!["width", "height", "extension_lengths"]
    );
    assert_eq!(run.steps.len(), 3);
    for (step, d) in run.steps.iter().zip(&expected) {
        assert_eq!(step.dimension_id, d.id);
        assert_eq!(step.key, d.attribute_key);
        assert_eq!(step.hint, d.hint);
        assert_eq!(step.required, d.required);
    }
    assert_eq!(
        run.steps
            .iter()
            .map(|s| s.label.as_str())
            .collect::<Vec<_>>(),
        vec!["Width", "Height", "Extensions"]
    );
}

#[test]
fn mt1_c7b_unusable_dimensions_are_unavailable_with_their_reason() {
    let (a, t, session, item) = table();
    let shopify = |extra: &[(&str, &str, CoreType)], skip: &str| {
        let mut defs = a
            .attributes(Some("shopify"))
            .definitions(Some("shopify"))
            .unwrap()
            .into_iter()
            .filter(|d| d.integration == "shopify" && d.key != skip)
            .collect::<Vec<_>>();
        for (key, label, kind) in extra {
            defs.push(definition(key, label, *kind));
        }
        a.attributes(Some("shopify"))
            .import_definitions("shopify", defs)
            .unwrap();
    };
    // A shop field the guide will lose, and a Dimension field measured only in inches.
    shopify(&[("seat_height", "Seat height", CoreType::Decimal)], "");
    let mut rail = definition("rail", "Rail", CoreType::Dimension);
    rail.validations = json!({"units": ["in"], "unit_lengths_dmm": {"in": 254}});
    let mut defs = a
        .attributes(Some("shopify"))
        .definitions(Some("shopify"))
        .unwrap()
        .into_iter()
        .filter(|d| d.integration == "shopify")
        .collect::<Vec<_>>();
    defs.push(rail);
    a.attributes(Some("shopify"))
        .import_definitions("shopify", defs)
        .unwrap();
    // Length fields of another integration: not active for this item's form.
    let mut foot = definition("foot_height", "Foot height", CoreType::Decimal);
    foot.integration = "other".into();
    let mut material = definition("material", "Material", CoreType::Decimal);
    material.integration = "other".into();
    a.attributes(Some("other"))
        .import_definitions("other", vec![foot, material])
        .unwrap();
    let guide = DimensionGuideService::new(a.store());
    for key in ["seat_height", "foot_height", "material", "rail"] {
        guide.dimension_add("table", key).unwrap();
    }
    shopify(&[], "seat_height");
    for key in ["width", "depth", "height"] {
        put(&a, item, key, json!("50"));
    }
    counted(&a);
    put(&a, item, "extensions", json!(0));
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    let id = run.run_id;
    let run = t.runtime.continue_to_dimensions(id).unwrap().run.unwrap();
    let reasons = run.steps[4..]
        .iter()
        .map(|s| (s.key.as_str(), s.available, s.reason.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        vec![
            ("seat_height", false, Some("This field is not in the shop")),
            (
                "foot_height",
                false,
                Some("Not in this item's form: add it with Customize fields")
            ),
            ("material", false, Some("Not a length field")),
            ("rail", false, Some("This field has no cm unit")),
        ]
    );
    // Never current: with every available step valued the run is at Done, and choosing one is refused.
    assert_eq!(run.phase, Some(PhaseName::AtDone));
    assert_eq!(run.position, None);
    assert!(t.runtime.choose(id, "foot_height", None).is_err());
}

#[test]
fn mt1_c7c_an_invalid_stored_value_counts_as_empty() {
    let (a, t, session, item) = table();
    put(&a, item, "width", json!("bad"));
    put(&a, item, "depth", json!("45"));
    let width = a
        .attributes(Some("shopify"))
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == "width")
        .unwrap();
    assert!(!width.valid);
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.position, at("width", None));
    assert_eq!(run.steps[0].value, None);
    assert_eq!(run.steps[1].value.as_deref(), Some("45"));
}

/// DS11 re-derivation (book 10I MC-MT17, MC-MT18): the list is no longer fixed until Back and
/// Continue; a guide edited in Settings shows at the next action, and the run does not move.
#[test]
fn mt1_c7d_a_guide_change_shows_at_the_next_action() {
    let (a, t, session, _) = table();
    let id = open(&t, session);
    DimensionGuideService::new(a.store())
        .dimension_add("table", "legacy_size")
        .unwrap();
    let next = t.runtime.choose(id, "depth", None).unwrap().run.unwrap();
    assert_eq!(next.steps.len(), 5);
    assert_eq!(next.steps[4].key, "legacy_size");
    assert_eq!(next.position, at("depth", None));
    assert_eq!(next.drawings_rev, 1);
}

#[test]
fn mt1_c7e_a_value_written_elsewhere_shows_without_moving_the_run() {
    let (a, mut t, session, item) = table();
    let id = open(&t, session);
    t.runtime.choose(id, "depth", None).unwrap();
    let emitted = changes(&t).len();
    put(&a, item, "width", json!("88"));
    a.app.handles().events.emit(AppEvent::SessionChanged {
        session_id: session,
    });
    t.pump();
    let updated = t.runtime.snapshot();
    let run = updated.run.as_ref().unwrap();
    assert_eq!(run.position, at("depth", None));
    assert_eq!(run.steps[0].value.as_deref(), Some("88"));
    assert_eq!(changes(&t).len(), emitted + 1);
    a.app.handles().events.emit(AppEvent::SessionChanged {
        session_id: session,
    });
    t.pump();
    assert_eq!(t.runtime.snapshot().rev, updated.rev);
    assert_eq!(changes(&t).len(), emitted + 1);
}

#[test]
fn mt1_c8a_no_run_never_writes_a_field() {
    let (a, mut t, _session, item) = table();
    t.press(1, 1_000_000);
    assert!(values(&a, item).is_empty());
    assert!(t.runtime.snapshot().run.is_none());
}

#[test]
fn mt1_c8b_a_stored_reading_says_memory_is_loading() {
    let (a, mut t, session, item) = table();
    open(&t, session);
    t.fake.sync();
    t.pump();
    a.clock.advance(10);
    t.press(1, 1_000_000);
    let notice = t.runtime.snapshot().run.unwrap().notice.unwrap();
    assert_eq!(notice.code, NoticeCode::Syncing);
    assert_eq!(notice.text, "Tape memory still loading");
    assert!(values(&a, item).is_empty());
}

#[test]
fn mt1_c8c_a_reading_received_before_arming_is_ignored_quietly() {
    let (a, mut t, session, item) = table();
    t.fake.item(DEVICE, 1, 1_000_000);
    a.clock.advance(5);
    open(&t, session);
    t.pump();
    assert!(values(&a, item).is_empty());
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.notice, None);
    assert_eq!(run.phase, Some(PhaseName::Ready));
}

#[test]
fn mt1_c8d_a_press_on_properties_asks_to_continue() {
    let (a, mut t, session, item) = table();
    round_rule(&a);
    open(&t, session);
    t.press(1, 1_000_000);
    let notice = t.runtime.snapshot().run.unwrap().notice.unwrap();
    assert_eq!(notice.code, NoticeCode::Properties);
    assert_eq!(notice.text, "Continue to measure first");
    assert!(values(&a, item).is_empty());
}

#[test]
fn mt1_c8e_a_press_while_asking_the_count_asks_for_it() {
    let (a, mut t, session, item) = table();
    counted(&a);
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let asking = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(asking.phase, Some(PhaseName::AskingCount));
    t.press(1, 1_000_000);
    let notice = t.runtime.snapshot().run.unwrap().notice.unwrap();
    assert_eq!(notice.code, NoticeCode::CountNeeded);
    assert_eq!(notice.text, "How many Extensions? Enter the number first");
    assert!(values(&a, item).is_empty());
}

#[test]
fn mt1_c8f_a_press_at_done_asks_to_choose_a_dimension() {
    let (a, mut t, session, item) = table();
    counted(&a);
    for key in ["width", "depth", "height"] {
        put(&a, item, key, json!("50"));
    }
    put(&a, item, "extensions", json!(0));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    assert_eq!(
        t.runtime.snapshot().run.unwrap().phase,
        Some(PhaseName::AtDone)
    );
    let before = values(&a, item);
    t.press(1, 1_000_000);
    let notice = t.runtime.snapshot().run.unwrap().notice.unwrap();
    assert_eq!(notice.code, NoticeCode::AtDone);
    assert_eq!(notice.text, "Choose a dimension to measure it again");
    assert_eq!(values(&a, item), before);
}

#[test]
fn mt1_c8g_a_reading_received_before_the_step_was_chosen_is_ignored() {
    let (a, mut t, session, item) = table();
    let id = open(&t, session);
    t.fake.item(DEVICE, 1, 1_000_000);
    a.clock.advance(5);
    t.runtime.choose(id, "depth", None).unwrap();
    t.pump();
    assert!(values(&a, item).is_empty());
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.position, at("depth", None));
    assert_eq!(run.phase, Some(PhaseName::Ready));
    assert_eq!(run.notice, None);
}

#[test]
fn mt1_c9a_a_press_writes_the_ready_step() {
    let (a, mut t, session, item) = table();
    open(&t, session);
    t.press(1, 1_205_000);
    assert_eq!(stored(&a, item, "width"), Some(json!("121")));
    let snapshot = t.runtime.snapshot();
    let run = snapshot.run.unwrap();
    assert_eq!(run.phase, Some(PhaseName::Reviewing));
    assert_eq!(run.position, at("width", None));
    let last = run.last_write.unwrap();
    assert_eq!(
        (last.key.as_str(), last.entry, last.value.as_str()),
        ("width", None, "121")
    );
    assert_eq!(last.rev, snapshot.rev);
}

#[test]
fn mt1_c9b_the_review_pause_ends_at_500_ms() {
    let (a, mut t, session, _) = table();
    open(&t, session);
    t.press(1, 1_205_000);
    a.clock.advance(499);
    t.wake();
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(
        (run.phase, run.position),
        (Some(PhaseName::Reviewing), at("width", None))
    );
    a.clock.advance(1);
    t.wake();
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(
        (run.phase, run.position),
        (Some(PhaseName::Ready), at("depth", None))
    );
}

#[test]
fn mt1_c9c_a_second_press_inside_the_pause_fills_the_next_step() {
    let (a, mut t, session, item) = table();
    open(&t, session);
    t.press(1, 1_205_000);
    a.clock.advance(300);
    t.press(2, 455_000);
    assert_eq!(stored(&a, item, "width"), Some(json!("121")));
    assert_eq!(stored(&a, item, "depth"), Some(json!("46")));
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(
        (run.phase, run.position),
        (Some(PhaseName::Reviewing), at("depth", None))
    );
    // The new pause runs from this reading: 499 ms later still on depth, at 500 it moves.
    a.clock.advance(499);
    t.wake();
    assert_eq!(
        t.runtime.snapshot().run.unwrap().position,
        at("depth", None)
    );
    a.clock.advance(1);
    t.wake();
    assert_eq!(
        t.runtime.snapshot().run.unwrap().position,
        at("height", None)
    );
}

#[test]
fn mt1_c9d_a_second_press_with_nothing_left_writes_nothing() {
    let (a, mut t, session, item) = table();
    counted(&a);
    put(&a, item, "extensions", json!(0));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "height", None).unwrap();
    t.press(1, 600_000);
    a.clock.advance(300);
    let before = values(&a, item);
    t.press(2, 700_000);
    assert_eq!(values(&a, item), before);
    assert_eq!(stored(&a, item, "height"), Some(json!("60")));
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.phase, Some(PhaseName::AtDone));
    let notice = run.notice.unwrap();
    assert_eq!(notice.code, NoticeCode::NothingLeft);
    assert_eq!(notice.text, "Nothing left to measure");
}

#[test]
fn mt1_c9e_a_second_press_before_an_unknown_count_asks_instead() {
    let (a, mut t, session, item) = table();
    let id = open(&t, session);
    t.runtime.choose(id, "height", None).unwrap();
    t.press(1, 600_000);
    a.clock.advance(300);
    t.press(2, 700_000);
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.phase, Some(PhaseName::AskingCount));
    assert_eq!(run.position, at("extension_lengths", None));
    assert_eq!(run.notice.unwrap().code, NoticeCode::CountNeeded);
    assert_eq!(stored(&a, item, "extension_lengths"), None);
    assert_eq!(stored(&a, item, "height"), Some(json!("60")));
}

#[test]
fn mt1_c9f_the_next_empty_step_skips_unavailable_ones_and_never_wraps() {
    let (a, mut t, session, item) = table();
    put(&a, item, "width", json!("50"));
    let id = open(&t, session);
    assert_eq!(
        t.runtime.snapshot().run.unwrap().position,
        at("depth", None)
    );
    let remaining = a
        .attributes(Some("shopify"))
        .definitions(Some("shopify"))
        .unwrap()
        .into_iter()
        .filter(|d| d.integration == "shopify" && d.key != "depth")
        .collect();
    a.attributes(Some("shopify"))
        .import_definitions("shopify", remaining)
        .unwrap();
    t.runtime.choose(id, "width", None).unwrap();
    t.press(1, 1_000_000);
    a.clock.advance(500);
    t.wake();
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(stored(&a, item, "width"), Some(json!("100")));
    assert!(!run.steps[1].available);
    assert_eq!(run.steps[1].value, None);
    assert_eq!(run.position, at("height", None));
}

#[test]
fn mt1_c10a_choosing_a_step_is_retake_and_writes_nothing() {
    let (a, mut t, session, item) = table();
    let id = open(&t, session);
    t.press(1, 1_000_000);
    a.clock.advance(500);
    t.wake();
    t.press(2, 455_000);
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(
        (run.phase, run.position),
        (Some(PhaseName::Reviewing), at("depth", None))
    );
    let history = a.history().state(session);
    let before = values(&a, item);
    let chosen = t.runtime.choose(id, "width", None).unwrap().run.unwrap();
    assert_eq!(
        (chosen.phase, chosen.position),
        (Some(PhaseName::Ready), at("width", None))
    );
    assert_eq!(values(&a, item), before);
    assert_eq!(a.history().state(session), history);
    a.clock.advance(1);
    t.press(3, 1_205_000);
    assert_eq!(stored(&a, item, "width"), Some(json!("121")));
    assert_eq!(stored(&a, item, "depth"), Some(json!("46")));
}

#[test]
fn mt1_c10b_a_typed_value_is_kept_as_typed() {
    let (a, t, session, item) = table();
    let id = open(&t, session);
    let run = t
        .runtime
        .type_value(id, "depth", None, "45,5")
        .unwrap()
        .run
        .unwrap();
    assert_eq!(
        (run.phase, run.position),
        (Some(PhaseName::Reviewing), at("depth", None))
    );
    assert_eq!(stored(&a, item, "depth"), Some(json!("45.5")));
    assert_eq!(
        a.history().state(session).undo.as_deref(),
        Some("Type Depth")
    );
}

#[test]
fn mt1_c10c_a_typed_text_that_is_not_a_number_is_refused() {
    let (a, t, session, item) = table();
    let id = open(&t, session);
    let rev = t.runtime.snapshot().rev;
    for text in ["abc", "-1", ""] {
        let error = t.runtime.type_value(id, "width", None, text).unwrap_err();
        assert_eq!(error.code(), "invalid_number", "{text:?}");
    }
    assert_eq!(t.runtime.snapshot().rev, rev);
    assert!(values(&a, item).is_empty());
}

#[test]
fn mt1_c10d_done_counts_each_empty_step_once() {
    let (a, t, session, item) = table();
    counted(&a);
    put(&a, item, "width", json!("50"));
    put(&a, item, "height", json!("50"));
    put(&a, item, "extensions", json!(2));
    put(&a, item, "extension_lengths", json!(["60"]));
    let id = open(&t, session);
    let open_run = t.runtime.continue_to_dimensions(id).unwrap().run.unwrap();
    assert_eq!(open_run.empty_count, 2);
    let closed = t.runtime.done(id).unwrap();
    assert_eq!(closed.closed.unwrap().why, CloseReason::Done);
    let seen = changes(&t);
    let last_open = seen.iter().rev().find_map(|s| s.run.clone()).unwrap();
    assert_eq!(last_open.empty_count, 2);
}

#[test]
fn mt1_c10e_a_field_gone_from_the_form_fails_the_press_and_moves_on() {
    let (a, mut t, session, item) = table();
    open(&t, session);
    let remaining = a
        .attributes(Some("shopify"))
        .definitions(Some("shopify"))
        .unwrap()
        .into_iter()
        .filter(|d| d.integration == "shopify" && d.key != "width")
        .collect();
    a.attributes(Some("shopify"))
        .import_definitions("shopify", remaining)
        .unwrap();
    t.press(1, 1_000_000);
    let run = t.runtime.snapshot().run.unwrap();
    assert!(!run.steps[0].available);
    // DS11: the guide is read again with the list (MC-MT18), so the row gives the actual reason.
    assert_eq!(
        run.steps[0].reason.as_deref(),
        Some("This field is not in the shop")
    );
    assert_eq!(run.position, at("depth", None));
    let notice = run.notice.unwrap();
    assert_eq!(notice.code, NoticeCode::WriteFailed);
    assert_eq!(notice.text, "Width could not be saved");
    assert!(values(&a, item).is_empty());
}

#[test]
fn mt1_c10f_an_equal_value_adds_no_history_step_and_moves_on() {
    let (a, mut t, session, item) = table();
    put(&a, item, "width", json!("121"));
    let id = open(&t, session);
    let before = a.history().state(session);
    t.runtime.choose(id, "width", None).unwrap();
    t.press(2, 1_205_000);
    assert_eq!(a.history().state(session), before);
    assert_eq!(stored(&a, item, "width"), Some(json!("121")));
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(
        (run.phase, run.position),
        (Some(PhaseName::Reviewing), at("width", None))
    );
    assert_eq!(run.steps[0].kind, StepKind::Decimal);
}
