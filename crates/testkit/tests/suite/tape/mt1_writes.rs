//! MT1 U3: writing values (forms, rounding, undo verbs, limits), list steps and their count, the
//! count field setting and its storage.
use super::{counted, definition, list_id, put, round_rule, stored, table, table_in};
use psm_core::ports::events::EventSink;
use psm_core::{
    domain::{
        attribute::{CoreType, Provenance},
        dimension_guide::{GuideEntity, GuideMark},
        measuring::{NoticeCode, PhaseName, Position, View},
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_testkit::{TestApp, tape::TestTape};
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

/// The plan fixture with the list's count field `extensions` (MC-MT9).
fn configured() -> (TestApp, TestTape, i64, i64) {
    let (a, t, session, item) = table();
    counted(&a);
    (a, t, session, item)
}

/// Replaces one shop definition's validations.
fn limits(a: &TestApp, key: &str, validations: serde_json::Value) {
    let mut defs = a
        .attributes(Some("shopify"))
        .definitions(Some("shopify"))
        .unwrap()
        .into_iter()
        .filter(|d| d.integration == "shopify")
        .collect::<Vec<_>>();
    defs.iter_mut().find(|d| d.key == key).unwrap().validations = validations;
    a.attributes(Some("shopify"))
        .import_definitions("shopify", defs)
        .unwrap();
}

#[test]
fn mt1_c11a_readings_round_to_the_nearest_centimetre() {
    let (a, mut t, session, item) = table();
    let id = open(&t, session);
    for (uuid, um, expected) in [
        (1, 1_205_000, "121"),
        (2, 1_200_000, "120"),
        (3, 1, "0"),
        (5, 604_000, "60"),
        (6, 605_000, "61"),
        (4, 0, "0"),
    ] {
        t.runtime.choose(id, "width", None).unwrap();
        t.press(uuid, um);
        let value = a
            .attributes(Some("shopify"))
            .values(item)
            .unwrap()
            .into_iter()
            .find(|v| v.key == "width")
            .unwrap();
        assert_eq!(value.value, json!(expected).to_string());
        assert_eq!(value.provenance, Provenance::Human);
    }
}

#[test]
fn mt1_c11b_a_dimension_field_gets_the_value_and_cm() {
    let (a, mut t, session, item) = table();
    DimensionGuideService::new(a.store())
        .dimension_add("table", "legacy_size")
        .unwrap();
    let id = open(&t, session);
    t.runtime.choose(id, "legacy_size", None).unwrap();
    t.press(1, 1_205_000);
    assert_eq!(
        stored(&a, item, "legacy_size"),
        Some(json!({"value":"121","unit":"cm"}))
    );
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.steps[4].value.as_deref(), Some("121"));
}

#[test]
fn mt1_c11c_measuring_calls_nothing_in_the_shop_and_dirties_a_published_session() {
    let (a, _t, _, _) = table_in(TestApp::with_fake_shop().unwrap());
    let product = a.fake_shop().add_product("SHOP-1", "Shop table", None);
    let item = a
        .items()
        .with_commerce(Some(a.fake_shop()))
        .adopt(&product)
        .unwrap()
        .id;
    a.items().set_type(item, "table").unwrap();
    let session = a.sessions().create(item).unwrap().session.id;
    a.store().set_active_session_id(Some(session)).unwrap();
    // What a form edit does to a published session (MC-6: attribute edits leave change_seq).
    a.mark_published(session).unwrap();
    put(&a, item, "material", json!("oak"));
    let form_edit = a.store().session(session).unwrap();
    a.mark_published(session).unwrap();
    let ops = a.fake_shop().mutation_ops();
    let mut t = TestTape::start(&a);
    let id = open(&t, session);
    t.press(1, 1_000_000);
    a.clock.advance(500);
    t.wake();
    t.press(2, 455_000);
    a.clock.advance(500);
    t.wake();
    t.press(3, 700_000);
    t.runtime.type_value(id, "width", None, "88").unwrap();
    assert_eq!(stored(&a, item, "width"), Some(json!("88")));
    assert_eq!(stored(&a, item, "height"), Some(json!("70")));
    assert_eq!(a.fake_shop().mutation_ops(), ops);
    let measured = a.store().session(session).unwrap();
    assert_eq!(measured.dirty, form_edit.dirty);
    assert_eq!(
        measured.session.change_seq - measured.session.published_seq,
        form_edit.session.change_seq - form_edit.session.published_seq
    );
}

#[test]
fn mt1_c11d_a_value_outside_the_limits_is_kept_invalid_and_counts_as_empty() {
    let (a, mut t, session, item) = table();
    limits(&a, "width", json!({"max": "100"}));
    open(&t, session);
    t.press(1, 1_205_000);
    let value = a
        .attributes(Some("shopify"))
        .values(item)
        .unwrap()
        .into_iter()
        .find(|v| v.key == "width")
        .unwrap();
    assert_eq!(value.value, "\"121\"");
    assert!(!value.valid);
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.steps[0].value, None);
    let notice = run.notice.unwrap();
    assert_eq!(notice.code, NoticeCode::OutOfLimits);
    assert_eq!(notice.text, "Width: 121 is outside the field's limits");
    a.clock.advance(500);
    t.wake();
    assert_eq!(
        t.runtime.snapshot().run.unwrap().position,
        at("depth", None)
    );
}

#[test]
fn mt1_c12a_each_list_entry_is_its_own_undo_step() {
    let (a, mut t, session, item) = configured();
    put(&a, item, "extensions", json!(3));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    t.press(1, 600_000);
    a.clock.advance(300);
    t.press(2, 610_000);
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["60", "61"]))
    );
    assert_eq!(
        a.history().state(session).undo.as_deref(),
        Some("Measure Extension lengths")
    );
    a.history().undo(session).unwrap();
    assert_eq!(stored(&a, item, "extension_lengths"), Some(json!(["60"])));
    assert_eq!(
        a.history().state(session).undo.as_deref(),
        Some("Measure Extension lengths")
    );
}

#[test]
fn mt1_c12b_undo_restores_the_value_and_the_run_does_not_move() {
    let (a, mut t, session, item) = table();
    put(&a, item, "width", json!("50"));
    let id = open(&t, session);
    t.runtime.choose(id, "width", None).unwrap();
    t.press(1, 1_000_000);
    a.clock.advance(500);
    t.wake();
    assert_eq!(
        t.runtime.snapshot().run.unwrap().position,
        at("depth", None)
    );
    a.history().undo(session).unwrap();
    assert_eq!(stored(&a, item, "width"), Some(json!("50")));
    a.history().undo(session).unwrap();
    assert_eq!(stored(&a, item, "width"), None);
    a.app
        .handles()
        .events
        .emit(psm_core::events::AppEvent::SessionChanged {
            session_id: session,
        });
    t.pump();
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.position, at("depth", None));
    assert_eq!(run.steps[0].value, None);
    // Next-empty runs forward from depth: width is not revisited by itself.
    t.press(2, 455_000);
    a.clock.advance(500);
    t.wake();
    assert_eq!(
        t.runtime.snapshot().run.unwrap().position,
        at("height", None)
    );
    assert_eq!(stored(&a, item, "width"), None);
}

#[test]
fn mt1_c12c_measure_type_and_set_steps_never_merge_and_edits_still_do() {
    let (a, mut t, session, item) = configured();
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.press(1, 1_000_000);
    t.runtime.type_value(id, "depth", None, "45,5").unwrap();
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    t.runtime.answer_count(id, "extension_lengths", 2).unwrap();
    let mut labels = Vec::new();
    for _ in 0..3 {
        labels.push(a.history().state(session).undo.unwrap());
        a.history().undo(session).unwrap();
    }
    assert_eq!(
        labels,
        vec!["Set Extension count", "Type Depth", "Measure Width"]
    );
    assert_eq!(a.history().state(session).undo, None);
    // The Mac form's two consecutive edits of one key are still one "Edit" step.
    put(&a, item, "material", json!("oak"));
    put(&a, item, "material", json!("pine"));
    assert_eq!(
        a.history().state(session).undo.as_deref(),
        Some("Edit Material")
    );
    a.history().undo(session).unwrap();
    assert_eq!(stored(&a, item, "material"), None);
}

#[test]
fn mt1_c13a_a_list_takes_one_entry_per_press_then_moves_on() {
    let (a, mut t, session, item) = configured();
    put(&a, item, "extensions", json!(3));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let run = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.position, at("extension_lengths", Some(1)));
    for (uuid, expected) in [
        (1, json!(["60"])),
        (2, json!(["60", "60"])),
        (3, json!(["60", "60", "60"])),
    ] {
        t.press(uuid, 600_000);
        assert_eq!(stored(&a, item, "extension_lengths"), Some(expected));
        a.clock.advance(500);
        t.wake();
    }
    // The list was the last step: nothing later is empty, so the run is at Done.
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.phase, Some(PhaseName::AtDone));
    assert_eq!(run.position, None);
}

#[test]
fn mt1_c13b_choosing_past_the_first_missing_entry_chooses_it() {
    let (a, mut t, session, item) = configured();
    put(&a, item, "extensions", json!(3));
    put(&a, item, "extension_lengths", json!(["60"]));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let run = t
        .runtime
        .choose(id, "extension_lengths", Some(3))
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.position, at("extension_lengths", Some(2)));
    t.press(1, 700_000);
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["60", "70"]))
    );
}

#[test]
fn mt1_b1_1_a_typed_list_value_fills_the_first_missing_entry() {
    // No entry given: the typed value is appended at the first missing entry.
    let (a, t, session, item) = configured();
    put(&a, item, "extensions", json!(3));
    put(&a, item, "extension_lengths", json!(["60"]));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime
        .type_value(id, "extension_lengths", None, "70")
        .unwrap();
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["60", "70"]))
    );

    // An entry past the first missing one: the first missing one is filled (no gaps).
    let (a, t, session, item) = configured();
    put(&a, item, "extensions", json!(3));
    put(&a, item, "extension_lengths", json!(["60"]));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime
        .type_value(id, "extension_lengths", Some(3), "71")
        .unwrap();
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["60", "71"]))
    );
}

#[test]
fn mt1_c13c_choosing_a_stored_entry_replaces_only_it() {
    let (a, mut t, session, item) = configured();
    put(&a, item, "extensions", json!(3));
    put(&a, item, "extension_lengths", json!(["60", "61", "62"]));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "extension_lengths", Some(2)).unwrap();
    t.press(1, 700_000);
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["60", "70", "62"]))
    );
}

#[test]
fn mt1_c13d_entries_beyond_the_count_are_shown_and_kept() {
    let (a, mut t, session, item) = configured();
    put(&a, item, "extensions", json!(1));
    put(&a, item, "extension_lengths", json!(["60", "61", "62"]));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let step = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap()
        .steps[3]
        .clone();
    assert!(psm_core::mechanisms::measuring::has_value(&step));
    assert_eq!(
        step.entries
            .unwrap()
            .iter()
            .map(|e| (e.index, e.value.clone(), e.beyond_count))
            .collect::<Vec<_>>(),
        vec![
            (1, Some("60".into()), false),
            (2, Some("61".into()), true),
            (3, Some("62".into()), true)
        ]
    );
    // A press replaces entry 1 only; then nothing in the list is a target any more.
    t.press(1, 700_000);
    a.clock.advance(300);
    t.press(2, 710_000);
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["70", "61", "62"]))
    );
}

#[test]
fn mt1_c13e_the_current_list_keeps_the_count_it_read() {
    let (a, mut t, session, item) = configured();
    put(&a, item, "extensions", json!(2));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    assert_eq!(t.runtime.snapshot().run.unwrap().steps[3].count, Some(2));
    // Written elsewhere: the Properties write (session_actions' write path).
    t.runtime
        .field_set(id, "extensions", Some(json!(4)))
        .unwrap();
    assert_eq!(stored(&a, item, "extensions"), Some(json!(4)));
    t.press(1, 600_000);
    a.clock.advance(500);
    t.wake();
    t.press(2, 610_000);
    a.clock.advance(500);
    t.wake();
    assert_eq!(
        stored(&a, item, "extension_lengths"),
        Some(json!(["60", "61"]))
    );
    let run = t.runtime.snapshot().run.unwrap();
    assert_eq!(run.phase, Some(PhaseName::AtDone));
    assert_eq!(
        t.runtime
            .choose(id, "extension_lengths", None)
            .unwrap()
            .run
            .unwrap()
            .steps[3]
            .count,
        Some(4)
    );
}

#[test]
fn mt1_c14a_a_stored_list_supplies_the_count() {
    let (a, t, session, item) = configured();
    put(&a, item, "extension_lengths", json!(["60", "61"]));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    let run = t
        .runtime
        .choose(id, "extension_lengths", None)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.phase, Some(PhaseName::Ready));
    assert_eq!(run.position, at("extension_lengths", Some(1)));
    assert_eq!(run.steps[3].count, Some(2));
}

#[test]
fn mt1_c14b_the_answer_is_written_to_the_count_field() {
    let (a, t, session, item) = configured();
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    let run = t
        .runtime
        .answer_count(id, "extension_lengths", 3)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.phase, Some(PhaseName::Ready));
    assert_eq!(run.position, at("extension_lengths", Some(1)));
    assert_eq!(stored(&a, item, "extensions"), Some(json!(3)));
    assert_eq!(
        a.history().state(session).undo.as_deref(),
        Some("Set Extension count")
    );
}

#[test]
fn mt1_c14c_without_a_count_field_the_answer_stays_in_the_run() {
    let (a, t, session, item) = table();
    let id = open(&t, session);
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    let run = t
        .runtime
        .answer_count(id, "extension_lengths", 2)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.phase, Some(PhaseName::Ready));
    assert_eq!(run.position, at("extension_lengths", Some(1)));
    assert_eq!(run.steps[3].count, Some(2));
    assert!(
        a.attributes(Some("shopify"))
            .values(item)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn mt1_c14d_zero_finishes_the_step_and_out_of_range_answers_change_nothing() {
    // 0: the step has a value; next-empty from the last step is Done.
    let (a, t, session, item) = configured();
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    let run = t
        .runtime
        .answer_count(id, "extension_lengths", 0)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.steps[3].count, Some(0));
    assert!(psm_core::mechanisms::measuring::has_value(&run.steps[3]));
    assert_eq!(run.phase, Some(PhaseName::AtDone));
    assert_eq!(stored(&a, item, "extensions"), Some(json!(0)));
    t.runtime.done(id).unwrap();
    // 100 (above 99) and 6 (above the count field's max 5) are refused.
    let (a, t, session, item) = configured();
    limits(&a, "extensions", json!({"min": "0", "max": "5"}));
    let id = open(&t, session);
    t.runtime.continue_to_dimensions(id).unwrap();
    t.runtime.choose(id, "extension_lengths", None).unwrap();
    let rev = t.runtime.snapshot().rev;
    let history = a.history().state(session);
    for count in [100, 6] {
        let error = t
            .runtime
            .answer_count(id, "extension_lengths", count)
            .unwrap_err();
        assert_eq!(error.code(), "invalid_number", "{count}");
    }
    assert_eq!(t.runtime.snapshot().rev, rev);
    assert_eq!(a.history().state(session), history);
    assert_eq!(stored(&a, item, "extensions"), None);
    assert_eq!(
        t.runtime.snapshot().run.unwrap().phase,
        Some(PhaseName::AskingCount)
    );
}

#[test]
fn mt1_c15a_the_count_field_is_saved_and_read_back() {
    let (a, _t, session, _) = table();
    let guide = DimensionGuideService::new(a.store());
    guide
        .dimension_count_field(list_id(&a), Some("extensions"), Some("shopify"))
        .unwrap();
    assert_eq!(
        guide.get("table").unwrap().dimensions[3]
            .count_key
            .as_deref(),
        Some("extensions")
    );
    assert_eq!(
        guide.for_session(session).unwrap().dimensions[3]
            .count_key
            .as_deref(),
        Some("extensions")
    );
}

#[test]
fn mt1_c15b_a_count_field_needs_a_list_and_a_whole_number_field() {
    let (a, _t, _, _) = table();
    let guide = DimensionGuideService::new(a.store());
    let all = guide.get("table").unwrap();
    let refused = |id: i64, key: &str| match guide
        .dimension_count_field(id, Some(key), Some("shopify"))
        .unwrap_err()
    {
        psm_core::Error::InvalidValue(reason) => reason,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        refused(all.dimensions[0].id, "extensions"),
        "a count field needs a list measurement"
    );
    for key in ["material", "nope"] {
        assert_eq!(
            refused(all.dimensions[3].id, key),
            "the count field must be a whole-number field of this item type"
        );
    }
    assert!(
        guide
            .get("table")
            .unwrap()
            .dimensions
            .iter()
            .all(|d| d.count_key.is_none())
    );
}

#[test]
fn mt1_c15c_a_set_changes_the_count_field_only_in_that_set() {
    let (a, _t, _, _) = configured();
    let set = round_rule(&a);
    let guide = DimensionGuideService::new(a.store());
    let list = list_id(&a);
    let changed = guide
        .set_dimension_count_field(set, list, None, Some("shopify"))
        .unwrap();
    let dimension = changed
        .guide
        .dimensions
        .iter()
        .find(|d| d.id == list)
        .unwrap();
    assert_eq!(dimension.count_key, None);
    assert!(
        changed
            .marks
            .contains(&(GuideEntity::Dimension, list, GuideMark::Changed))
    );
    assert_eq!(
        guide.get("table").unwrap().dimensions[3]
            .count_key
            .as_deref(),
        Some("extensions")
    );
    let restored = guide
        .set_restore(set, GuideEntity::Dimension, list)
        .unwrap();
    assert_eq!(
        restored.guide.dimensions[3].count_key.as_deref(),
        Some("extensions")
    );
    assert!(
        !restored
            .marks
            .contains(&(GuideEntity::Dimension, list, GuideMark::Changed))
    );
    let rows: i64 = rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM dimension_guide_set_changes WHERE set_id = ?1",
            [set],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 0);
}

#[test]
fn mt1_c15d_a_list_dimension_moved_to_a_decimal_field_loses_its_count_everywhere() {
    let (a, _t, _, _) = configured();
    let mut defs = a
        .attributes(Some("shopify"))
        .definitions(Some("shopify"))
        .unwrap()
        .into_iter()
        .filter(|d| d.integration == "shopify")
        .collect::<Vec<_>>();
    defs.push(definition("leaves", "Leaves", CoreType::Integer));
    a.attributes(Some("shopify"))
        .import_definitions("shopify", defs)
        .unwrap();
    let set = round_rule(&a);
    let guide = DimensionGuideService::new(a.store());
    let list = list_id(&a);
    guide
        .set_dimension_count_field(set, list, Some("leaves"), Some("shopify"))
        .unwrap();
    let width = guide.get("table").unwrap().dimensions[0].id;
    guide.dimension_remove(width).unwrap();
    guide.dimension_field(list, "width").unwrap();
    let count_of = |dims: &[psm_core::domain::dimension_guide::GuideDimension]| {
        dims.iter()
            .find(|d| d.id == list)
            .unwrap()
            .count_key
            .clone()
    };
    assert_eq!(count_of(&guide.get("table").unwrap().dimensions), None);
    assert_eq!(
        count_of(&guide.set_get("table", set).unwrap().guide.dimensions),
        None
    );
}

#[test]
fn mt1_c15e_the_new_columns_exist_once_after_reopening() {
    let (mut a, _t, _, _) = configured();
    for _ in 0..2 {
        a.kill_and_restart().unwrap();
    }
    let db = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    for (table, column) in [
        ("dimension_guide_dimensions", "count_key"),
        ("dimension_guide_set_dimensions", "count_key"),
        ("dimension_guide_set_changes", "count_key"),
        ("dimension_guide_set_changes", "count_changed"),
    ] {
        let n: i64 = db
            .query_row(
                &format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name = ?1"),
                [column],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1, "{table}.{column}");
    }
    assert_eq!(
        DimensionGuideService::new(a.store())
            .get("table")
            .unwrap()
            .dimensions[3]
            .count_key
            .as_deref(),
        Some("extensions")
    );
}
