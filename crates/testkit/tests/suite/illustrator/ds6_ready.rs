//! DS6·C7 and C8 at publishing (book `08D` MC-DI12, M-DI14 "is not sent"): a delivered drawing
//! whose view waits is kept but neither ready nor sent, and a published session still on the old
//! layout is left as it is. The fixture is ID4's (fake shop, the illustrator's fakes).

use psm_core::{
    domain::{attribute::Provenance, publish::ShownSuggestions},
    services::dimension_guide::DimensionGuideService,
};
use serde_json::json;

use super::id4_publish::{Pub, setup};

const H: &str = "custom.height";
const NAME: &str = "sideboard_front";

fn unconfirm(p: &Pub, view: usize) {
    DimensionGuideService::new(p.a.store())
        .view_drawn_at_set(p.views[view], None)
        .unwrap();
    p.api().guide_saved("Sideboards");
    p.research_tick(1_100);
    p.research_tick(1_100);
}

/// (sent, not ready) of the publish preview.
fn counts(p: &Pub) -> (usize, usize) {
    let item = p.preview();
    (item.drawings_sent, item.drawings_not_ready)
}

fn approved(p: &Pub) -> bool {
    p.api().list(p.session).unwrap().cards[0].approved
}

fn calls(p: &Pub) -> (usize, usize) {
    let fakes = p.a.research_fakes();
    (fakes.image.requests().len(), fakes.model.requests().len())
}

#[test]
fn ds6_c7_a_waiting_drawing_is_kept_and_not_sent() {
    let p = setup(&["Front"], true);
    p.draw(1, NAME, NAME, NAME);
    p.api().approve(p.id(0)).unwrap();
    assert_eq!(counts(&p), (1, 0));
    let (sha, paid) = (p.webp_sha(0), calls(&p));

    p.a.attributes(Some("shopify")).clear(p.item, H).unwrap();
    p.research_tick(1_100);
    assert_eq!(p.card(0).1, "waiting_values");
    assert_eq!(p.webp_sha(0), sha);
    assert!(approved(&p));
    assert_eq!(counts(&p), (0, 1), "not ready, not sent");

    p.a.attributes(Some("shopify"))
        .set_value(
            p.item,
            H,
            json!({"value": "75", "unit": "CENTIMETERS"}),
            Provenance::Human,
        )
        .unwrap();
    p.research_tick(1_100);
    assert_eq!(p.card(0).1, "to_check");
    assert_eq!(p.webp_sha(0), sha, "not composed again");
    assert!(approved(&p));
    assert_eq!(counts(&p), (1, 0));
    assert_eq!(calls(&p), paid);
}

/// What is confirmed is what is sent: the waiting drawing reaches the shop in no upload.
#[test]
fn ds6_c7_publishing_leaves_a_waiting_drawing_out() {
    let p = setup(&["Front", "Side"], false);
    p.draw(1, NAME, NAME, NAME);
    p.draw(2, NAME, NAME, NAME);
    assert_eq!(counts(&p), (2, 0));
    unconfirm(&p, 1);
    assert_eq!(p.card(1).1, "not_set_up");
    assert_eq!(counts(&p), (1, 1));
    p.publish();
    assert_eq!(p.webp_staged().len(), 1);
}

#[test]
fn ds6_c8_published_session_on_the_old_layout_keeps_its_drawings() {
    let p = setup(&["Front"], true);
    p.draw(1, NAME, NAME, NAME);
    p.api().approve(p.id(0)).unwrap();
    // DS7: a new drawing is a sheet; the exception is for one from before it, which has no key.
    p.confirm();
    p.old_layout(0);
    crate::sheet::fixtures::frozen_as_they_are(&p.a, p.session);
    p.drain();
    let sha = p.webp_sha(0);
    unconfirm(&p, 0);
    assert_eq!(p.card(0).1, "to_check", "today's state");
    assert_eq!(p.webp_sha(0), sha);
    assert!(approved(&p));
    assert_eq!(counts(&p), (1, 0));
}

#[test]
fn ds6_c8_unpublished_session_is_not_exempt() {
    let p = setup(&["Front"], true);
    p.draw(1, NAME, NAME, NAME);
    p.api().approve(p.id(0)).unwrap();
    unconfirm(&p, 0);
    assert_eq!(p.card(0).1, "not_set_up");
    assert_eq!(counts(&p), (0, 1));
}

/// When it cannot be told which drawings wait, neither the preview nor the publish goes on: no
/// drawing is let through unchecked.
#[test]
fn ds6_c8_unreadable_waits_stop_the_publish() {
    let p = setup(&["Front"], false);
    p.draw(1, NAME, NAME, NAME);
    let seen = p.preview();
    assert_eq!(seen.drawings_sent, 1);
    let shown = ShownSuggestions {
        session_id: p.session,
        n_withheld: seen.n_withheld,
        conflict_keys: seen.conflicts.into_iter().map(|c| c.key).collect(),
    };
    rusqlite::Connection::open(p.a.app.paths.db())
        .unwrap()
        .execute_batch("DROP TABLE illustration_shot_choices")
        .unwrap();
    let publish = p.a.app.publish.as_ref().unwrap();
    assert!(p.api().list(p.session).is_err());
    assert!(publish.preview(&[p.session]).is_err());
    assert!(
        publish
            .confirm(&[p.session], "Publish images", &[shown])
            .is_err()
    );
    assert!(p.webp_staged().is_empty());
}
