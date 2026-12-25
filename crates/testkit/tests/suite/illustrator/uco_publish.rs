//! UCo·C7 (book `08D` §31.1, §25; master_plan_uc_1217 §6 CP.6): the publish window counts the
//! drawings it sends with a line without a place.
use super::id4_publish::{Pub, setup};
use psm_core::domain::publish::PublishPreviewItem;
use rusqlite::Connection;
use serde_json::Value as Json;

/// Front and Side drawn (both checked and `to_check`), approval on.
fn front_and_side() -> Pub {
    let p = setup(&["Front", "Side"], true);
    p.draw(1, "sideboard_front", "sideboard_front", "sideboard_front");
    p.draw(2, "sideboard_front", "sideboard_front", "sideboard_front");
    assert_eq!(
        (p.card(0).1, p.card(1).1),
        ("to_check".into(), "to_check".into())
    );
    p
}

fn set_state(p: &Pub, i: usize, state: &str) {
    Connection::open(p.a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE illustrations SET state=?3 WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![p.session, p.views[i], state],
        )
        .unwrap();
}

/// What the check of view `i`'s drawing answered: publishing brings the drawings to the present
/// plan (MC-DI13), which reads the state from it again.
fn check(p: &Pub, i: usize, outcome: &str) {
    Connection::open(p.a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE illustration_drawings SET check_outcome=?3 \
             WHERE id=(SELECT drawing_id FROM illustrations WHERE session_id=?1 AND view_id=?2)",
            rusqlite::params![p.session, p.views[i], outcome],
        )
        .unwrap();
}

/// View `i`'s stored geometry loses the placement of one line (a line with a value); returns
/// that line's id.
fn unplace_one_line(p: &Pub, i: usize) -> i64 {
    let conn = Connection::open(p.a.app.paths.db()).unwrap();
    let text: String = conn
        .query_row(
            "SELECT geometry FROM illustrations WHERE session_id=?1 AND view_id=?2",
            [p.session, p.views[i]],
            |r| r.get(0),
        )
        .unwrap();
    let mut geometry: Json = serde_json::from_str(&text).unwrap();
    let object = geometry.as_object_mut().unwrap();
    let key = object.keys().min().unwrap().clone();
    object.remove(&key);
    conn.execute(
        "UPDATE illustrations SET geometry=?3 WHERE session_id=?1 AND view_id=?2",
        rusqlite::params![p.session, p.views[i], geometry.to_string()],
    )
    .unwrap();
    key.parse().unwrap()
}

/// C7(a)'s state: Front flagged with one line without a place, Side `to_check`.
fn front_flagged_with_a_missing_line() -> (Pub, i64) {
    let p = front_and_side();
    check(&p, 0, "findings");
    set_state(&p, 0, "needs_check");
    let line = unplace_one_line(&p, 0);
    let card = p
        .api()
        .list(p.session)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == p.views[0])
        .unwrap();
    assert_eq!(
        (card.state.as_str(), card.unplaced.len()),
        ("needs_check", 1)
    );
    (p, line)
}

fn counts(item: &PublishPreviewItem) -> (usize, usize, usize, usize, usize) {
    (
        item.drawings_sent,
        item.drawings_approved_now,
        item.drawings_flagged_now,
        item.drawings_not_ready,
        item.drawings_lines_missing,
    )
}

#[test]
fn uco_c7a_a_flagged_drawing_with_a_missing_line_is_counted() {
    let (p, _) = front_flagged_with_a_missing_line();
    assert_eq!(counts(&p.preview()), (2, 2, 1, 0, 1));
}

#[test]
fn uco_c7b_approved_by_hand_earlier_still_counts() {
    let (p, _) = front_flagged_with_a_missing_line();
    p.api().approve(p.id(0)).unwrap();
    let item = p.preview();
    assert_eq!(
        (
            item.drawings_approved_now,
            item.drawings_flagged_now,
            item.drawings_lines_missing
        ),
        (1, 0, 1)
    );
}

#[test]
fn uco_c7c_points_placed_clear_the_count() {
    let (p, line) = front_flagged_with_a_missing_line();
    p.api()
        .points_set(p.id(0), line, None, (0.2, 0.9), (0.8, 0.9))
        .unwrap();
    assert_eq!(p.preview().drawings_lines_missing, 0);
}

#[test]
fn uco_c7d_a_drawing_that_needs_points_is_not_sent_nor_counted() {
    let (p, _) = front_flagged_with_a_missing_line();
    // Its check passed: what it needs is the place.
    check(&p, 0, "passed");
    set_state(&p, 0, "needs_points");
    let item = p.preview();
    assert_eq!(
        (item.drawings_not_ready, item.drawings_lines_missing),
        (1, 0)
    );
}
