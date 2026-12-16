use super::{counted, put, round_rule, table};
use psm_core::domain::measuring::{Page, Position, View};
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
            step: 0,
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
    put(&a, item, "material", json!("oak"));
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
