use super::{counted, put, table};
use psm_core::domain::measuring::View;
use serde_json::json;

#[test]
fn mtc1_c2a_stored_list_length_is_the_count() {
    let (a, t, session, item) = table();
    put(&a, item, "extension_lengths", json!(["16", "25"]));
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_eq!(run.position.unwrap().step, 0);
    assert_eq!(run.steps[3].count, Some(2));
    assert_eq!(run.empty_count, 3);
}

#[test]
fn mtc1_c2c_count_field_wins_over_stored_list() {
    let (a, t, session, item) = table();
    counted(&a);
    put(&a, item, "extensions", json!(3));
    put(&a, item, "extension_lengths", json!(["16", "25"]));
    let opened = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    let run = t
        .runtime
        .continue_to_dimensions(opened.run_id)
        .unwrap()
        .run
        .unwrap();
    assert_eq!(run.steps[3].count, Some(3));
    assert_eq!(run.empty_count, 4);
}
