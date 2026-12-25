use super::{counted, put, round_rule, table};
use psm_core::domain::measuring::{Page, Position, View};
use psm_core::events::AppEvent;
use psm_core::ports::clock::Clock;
use psm_testkit::tape::TestTape;
use serde_json::json;

#[test]
fn ucf_c2a_filled_set_fields_open_dimensions() {
    let (a, t, session, item) = table();
    round_rule(&a);
    counted(&a);
    put(&a, item, "shape", json!("round"));
    put(&a, item, "material", json!("oak"));
    rusqlite::Connection::open(a.app.paths.db()).unwrap()
        .execute("UPDATE attribute_values SET provenance='ai', ai_status='suggested', ai_confidence='low' WHERE item_id=?1 AND key='material'", [item]).unwrap();
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.page, Page::Dimensions);
    assert_eq!(
        run.position,
        Some(Position {
            key: "width".into(),
            entry: None
        })
    );
}

#[test]
fn ucf_c2b_empty_set_field_opens_properties() {
    let (a, t, session, item) = table();
    round_rule(&a);
    put(&a, item, "shape", json!("round"));
    assert_eq!(
        t.runtime
            .open(View::Mac, session)
            .unwrap()
            .run
            .unwrap()
            .page,
        Page::Properties
    );
}

#[test]
fn ucf_c2c_an_untyped_item_opens_properties() {
    let (a, t, _, _) = table();
    let (_, session) = a
        .items()
        .create_local("T-UNTYPED", "Untyped", "", None)
        .unwrap();
    a.store()
        .set_active_session_id(Some(session.session.id))
        .unwrap();
    let run = t
        .runtime
        .open(View::Mac, session.session.id)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.page, Page::Properties);
}

#[test]
fn ucf_c2d_count_field_does_not_force_properties_or_change_on_join() {
    let (a, t, session, _) = table();
    counted(&a);
    let first = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(first.page, Page::Dimensions);
    let joined = t
        .runtime
        .open(View::Phone(4), session)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(
        (joined.run_id, joined.page),
        (first.run_id, Page::Dimensions)
    );
}

#[test]
fn ucf_c2e_filling_while_open_waits_for_continue() {
    let (a, t, session, item) = table();
    round_rule(&a);
    put(&a, item, "shape", json!("round"));
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.page, Page::Properties);
    let before = page_changes(&t).len();
    t.runtime
        .field_set(run.run_id, "material", Some(json!("oak")))
        .unwrap();
    let emitted = page_changes(&t).split_off(before);
    assert!(
        emitted.iter().all(|page| *page == Some(Page::Properties)),
        "field_set moved the run off Properties: {emitted:?}"
    );
    assert_eq!(t.runtime.snapshot().run.unwrap().page, Page::Properties);
    assert_eq!(
        t.runtime
            .continue_to_dimensions(run.run_id)
            .unwrap()
            .run
            .unwrap()
            .page,
        Page::Dimensions
    );
}

/// The run's page in every `MeasuringChanged` snapshot emitted so far (`None`: no run).
fn page_changes(t: &TestTape) -> Vec<Option<Page>> {
    t.events()
        .into_iter()
        .filter_map(|e| match e {
            AppEvent::MeasuringChanged { snapshot } => Some(snapshot.run.map(|r| r.page)),
            _ => None,
        })
        .collect()
}

#[test]
fn ucf_c6a_run_id_uses_the_clock_seed() {
    let (a, _, session, _) = table();
    a.clock.advance(5);
    let t = TestTape::start(&a);
    assert_eq!(a.clock.now_ms(), 5);
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.run_id, 5_000);
}

#[test]
fn ucf_c6b_restarted_services_use_different_clock_seeds() {
    let (a, _, session, _) = table();
    a.clock.advance(5);
    let first = TestTape::start(&a);
    let first_id = first
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    a.clock.advance(1);
    let second = TestTape::start(&a);
    let second_id = second
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    assert_eq!((first_id, second_id), (5_000, 6_000));
}

#[test]
fn ucf_c6c_one_service_assigns_consecutive_ids_even_with_zero_seed() {
    let (_a, t, session, _) = table();
    let first = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    t.runtime.done(first).unwrap();
    let second = t
        .runtime
        .open(View::Mac, session)
        .unwrap()
        .run
        .unwrap()
        .run_id;
    assert_eq!((first, second), (1_000, 1_001));
}
