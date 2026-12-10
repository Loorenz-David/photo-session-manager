//! CR40 (book `08D` §24, master_plan_corrections.md §5 XG6–XG8): drawings from before are
//! recomposed once with no call; Settings is told which lines cross, at no cost.
use crate::{
    cr34_lengths::{dimension_of, guides},
    cr34_parts::{all_calls, logged},
    id2_runs::{Ill, png},
    va5a_example_call,
};
use image::{Rgb, RgbImage};
use psm_core::domain::illustration::IllustrationState;
use psm_research::{
    illustrate::{cutout::FakeCutout, mask::Mask},
    illustrator::place,
};
use serde_json::json;

const LEG: &str = "ill.leg_gap";

/// The coffee table of the engine's CR40 tests, black on white: the top, two legs and a shelf.
/// The shelf has a one-pixel notch at `x = 200` so the space between the legs is open to the
/// background, as on a real drawing: `clear_white` fills closed white into the silhouette, which
/// would leave the gap line no opening and the backstop a different shape. No row's geometry
/// passes through `x = 200` on the shelf.
fn table_rgb() -> (RgbImage, Mask) {
    let mut image = RgbImage::from_pixel(400, 300, Rgb([255, 255, 255]));
    let mut mask = Mask::new(400, 300);
    for y in 0..300 {
        for x in 0..400 {
            let top = (40..=359).contains(&x) && (60..=79).contains(&y);
            let legs =
                ((70..=89).contains(&x) || (310..=329).contains(&x)) && (80..=259).contains(&y);
            let shelf = (70..=329).contains(&x) && x != 200 && (200..=209).contains(&y);
            if top || legs || shelf {
                image.put_pixel(x, y, Rgb([0, 0, 0]));
                mask.set(x, y, true);
            }
        }
    }
    (image, mask)
}
fn leg_gap(s: &Ill, side: &str, row: u32) {
    guides(s)
        .line_set(
            s.front,
            dimension_of(s, LEG),
            serde_json::from_value(json!({"rule":"gap","at":0.3,"pick":"outermost",
                "side":side,"row":row,"placement":"outside"}))
            .unwrap(),
        )
        .unwrap();
}
/// Front: Width at the bottom (row 0), Height on the right (row 0), Leg gap a gap line at the
/// bottom on row 1 (its guide lines cross Width's dimension line).
pub(crate) fn table_world() -> Ill {
    let (s, _) = va5a_example_call::fixture(false, false);
    leg_gap(&s, "bottom", 1);
    s
}
fn drawn_table_in(s: &Ill) {
    let (image, mask) = table_rgb();
    s.h.ill.cutout.set(FakeCutout::new(mask));
    s.style(png(&image));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
}
fn drawn_table() -> Ill {
    let s = table_world();
    drawn_table_in(&s);
    assert_eq!(
        s.view(s.front).state,
        IllustrationState::ToCheck,
        "{:?}",
        s.view(s.front).reason
    );
    s
}
fn publish(s: &Ill) {
    let (session, now) = (s.h.session_id, s.h.now());
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2,published_seq=change_seq WHERE id=?1",
            rusqlite::params![session, now],
        )
        .unwrap()
    });
}
fn composed_before(s: &Ill) {
    let (session, view) = (s.h.session_id, s.front);
    s.h.query(|c| {
        c.execute(
            "UPDATE illustrations SET layout_version=2, webp_sha='old' WHERE session_id=?1 AND view_id=?2",
            rusqlite::params![session, view],
        )
        .unwrap()
    });
}
fn layout_version(s: &Ill) -> Option<i64> {
    let (session, view) = (s.h.session_id, s.front);
    s.h.query(|c| place::stored_layout_version(c, session, view).unwrap())
}
fn restart_and_tick(s: &mut Ill, ticks: usize) -> String {
    logged(|| {
        s.h.restart();
        for _ in 0..ticks {
            s.h.tick(1_100);
        }
    })
}

#[test]
fn cr40_c5a_unpublished_drawings_recomposed_once() {
    let mut s = drawn_table();
    let id = s.view(s.front).id;
    s.h.service.illustration_approve(id).unwrap();
    let sha = s.view(s.front).webp_sha;
    composed_before(&s);
    let (calls, runs) = (all_calls(&s), s.runs().len());
    let log = restart_and_tick(&mut s, 2);
    assert_eq!((all_calls(&s), s.runs().len()), (calls, runs));
    assert_eq!(
        log.matches(&format!(
            "illustrator.redrawn illustration={id} reason=layout calls=0"
        ))
        .count(),
        1,
        "{log}"
    );
    assert_eq!(layout_version(&s), Some(place::LAYOUT_VERSION));
    assert_eq!(place::LAYOUT_VERSION, 3);
    let after = s.view(s.front);
    assert_eq!(after.webp_sha, sha);
    assert!(after.approved);
}

#[test]
fn cr40_c5b_published_drawings_untouched() {
    let mut s = drawn_table();
    publish(&s);
    composed_before(&s);
    let published_seq =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .published_seq;
    let calls = all_calls(&s);
    restart_and_tick(&mut s, 1);
    assert_eq!(s.view(s.front).webp_sha.as_deref(), Some("old"));
    assert_eq!(layout_version(&s), Some(2));
    assert_eq!(all_calls(&s), calls);
    let later: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT count(*) FROM session_changes WHERE session_id=?1 AND seq>?2",
            rusqlite::params![s.h.session_id, published_seq],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(later, 0);
}

#[test]
fn cr40_c5c_once_only() {
    let mut s = drawn_table();
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    composed_before(&s);
    restart_and_tick(&mut s, 2);
    let sha = s.view(s.front).webp_sha;
    let log = restart_and_tick(&mut s, 1);
    assert!(!log.contains("reason=layout"), "{log}");
    assert_eq!(s.view(s.front).webp_sha, sha);
}
