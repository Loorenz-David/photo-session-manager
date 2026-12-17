//! UCl·U2 (`docs/implementation/plans/UCl_views_never_wait.md`) rows C8–C9: what a card without a
//! drawing says (book 08D §30.3; master plan uc_1217 §6 VW.1, VW.4, VW.6) — `waiting` only for an
//! empty container, `preparing` while the container's photo has no ready preview, `ready` when it
//! is in place; and the scan's event when a preview arrives. U1's fixture (`ucl_views::fixture`).

use psm_core::{
    events::AppEvent,
    ports::{events::EventSink, secrets::SecretStore},
    services::template_placement::{HandAction, drop_on_container},
};
use serde_json::json;

use super::ucl_views::{Fx, SIDE, fixture};

/// A photo shot into container `n` whose preview is not made yet (the raw only): (photo, raw).
fn shoot_raw(f: &Fx, n: i64, name: &str) -> (i64, String) {
    let a = &f.s.a;
    let photo = a
        .add_photo(f.s.session, &format!("IMG_{n}_{name}.ARW"))
        .unwrap();
    let hand = HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.app.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    };
    drop_on_container(&hand, photo.id, n).unwrap();
    (photo.id, photo.raw_path)
}

/// The photo's adjusted preview arrives as the preview job writes it, with its photo event.
fn preview_arrives(f: &Fx, photo: i64, raw: &str, name: &str) {
    let a = &f.s.a;
    let store = a.store();
    store.adjusted_event(raw, false).unwrap();
    let generation = store.adjusted_gen(raw).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{photo}-g{generation}.jpg"));
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures/photos")
            .join(format!("{name}.jpg")),
    )
    .unwrap();
    std::fs::write(&path, bytes).unwrap();
    store
        .complete_preview(raw, generation, path.to_str().unwrap(), None, None)
        .unwrap();
    a.app.events.emit(AppEvent::PhotoChanged {
        photo_id: photo,
        session_id: f.s.session,
    });
}

fn changed_events(f: &Fx) -> usize {
    f.s.a
        .events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|e| matches!(e, AppEvent::IllustrationsChanged { session_id } if *session_id == f.s.session))
        .count()
}

#[test]
fn ucl_c8a_an_empty_container_is_waiting() {
    let f = fixture(0);
    let side = f.card(f.s.side);
    assert_eq!(
        (side.state.as_str(), side.source_photo_id),
        ("waiting", None)
    );
}

#[test]
fn ucl_c8b_a_photo_without_its_preview_is_preparing() {
    let f = fixture(0);
    let (p2, _) = shoot_raw(&f, 2, SIDE);
    f.idle();
    let side = f.card(f.s.side);
    assert_eq!(
        (side.state.as_str(), side.source_photo_id),
        ("preparing", Some(p2))
    );
    assert_eq!(f.runs(), vec![], "no run queued");
}

#[test]
fn ucl_c8c_a_ready_photo_not_drawn_by_itself_is_ready() {
    let f = fixture(0);
    f.illustrator_set(json!({"auto": false}));
    let p2 = f.shoot(2, SIDE);
    f.idle();
    let side = f.card(f.s.side);
    assert_eq!(
        (side.state.as_str(), side.source_photo_id),
        ("ready", Some(p2))
    );
}

#[test]
fn ucl_c8d_a_view_on_a_failed_photo_is_failed() {
    let f = fixture(0);
    f.s.a
        .secrets
        .delete(psm_research::service::MODEL_ACCOUNT)
        .unwrap();
    f.s.styled(SIDE);
    f.shoot(2, SIDE);
    f.idle();
    let flat = f.view_add("Side flat");
    f.guide_saved();
    f.idle();
    let card = f.card(flat);
    assert_eq!(
        (card.state.as_str(), card.reason.as_deref()),
        ("failed", Some("No AI key is set"))
    );
    assert!(card.illustration_id.is_some());
}

#[test]
fn ucl_c8e_a_queued_placing_run_shows_its_place_in_line() {
    let f = fixture(0);
    f.side_drawn();
    f.hold_runner();
    let flat = f.view_add("Side flat");
    f.guide_saved();
    f.turn(100);
    let card = f.card(flat);
    assert_eq!(
        (card.state.as_str(), card.queue_before),
        ("queued", Some(1))
    );
}

#[test]
fn ucl_c9_the_scan_tells_the_window_when_the_preview_arrives() {
    let f = fixture(0);
    f.illustrator_set(json!({"auto": false}));
    let (p2, raw) = shoot_raw(&f, 2, SIDE);
    f.idle();
    assert_eq!(f.card(f.s.side).state, "preparing");
    let before = changed_events(&f);
    preview_arrives(&f, p2, &raw, SIDE);
    f.turn(100);
    assert!(
        changed_events(&f) > before,
        "IllustrationsChanged after the turn"
    );
    assert_eq!(f.card(f.s.side).state, "ready");
}
