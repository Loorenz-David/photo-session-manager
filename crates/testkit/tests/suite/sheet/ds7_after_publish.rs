//! DS7 C8(c) (book `08D` MC-DI11 "Published sessions"): while a publish is under way the drawings
//! stay as they are sent, and the session is asked again when it ends, through the app's own
//! events. The product and the fake shop are DS5's (`ds5_files.rs`); nothing leaves the machine.

use psm_core::{domain::illustration::DeliveredFormat, domain::session::PublishStep};

use super::ds5_files::{Files, setup};

/// Front and Side as a build before the sheet left them (a WebP each, layout 3, no key), with a
/// publish confirmed. Returns the delivered files.
fn under_way() -> (Files, [String; 2]) {
    let f = setup();
    f.draw(0, 1);
    f.draw(0, 2);
    f.old_webp(0, 0);
    f.old_webp(0, 1);
    f.confirm();
    let shas = delivered(&f);
    (f, shas)
}

fn delivered(f: &Files) -> [String; 2] {
    [f.row(0, 0).1, f.row(0, 1).1]
}

/// View `v` delivers a sheet and has its key.
fn on_the_sheet(f: &Files, v: usize) {
    let (_, sha, format, key, _) = f.row(0, v);
    assert_eq!(format, "png", "view {v}");
    assert!(key.is_some_and(|k| !k.is_empty()), "view {v} has its key");
    let path = f.files().delivered_path(&sha, DeliveredFormat::Png);
    assert_eq!(image::image_dimensions(path).unwrap(), (1600, 1600));
}

/// (change_seq, published_seq) of the session.
fn seqs(f: &Files) -> (i64, Option<i64>) {
    f.db()
        .query_row(
            "SELECT change_seq,published_seq FROM sessions WHERE id=?1",
            [f.session()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

#[test]
fn ds7_c8c_a_value_changed_while_publishing_is_composed_when_it_ends() {
    let (f, sent) = under_way();
    f.set_width(0, "200");
    f.research_tick(1_100);
    assert_eq!(delivered(&f), sent, "nothing while it is under way");
    f.drain();
    let item = f.latest();
    assert_eq!(item.step, PublishStep::Done, "{:?}", item.error);
    f.research_tick(0);
    on_the_sheet(&f, 0);
    on_the_sheet(&f, 1);
    let (seq, published) = seqs(&f);
    assert!(
        seq > published.expect("published"),
        "changed after publishing"
    );
}

#[test]
fn ds7_c8c_a_cancelled_publish_asks_again_too() {
    let (f, sent) = under_way();
    f.set_width(0, "200");
    f.research_tick(1_100);
    assert_eq!(delivered(&f), sent, "nothing while it is under way");
    f.a.app
        .publish
        .as_ref()
        .unwrap()
        .cancel(f.latest().id)
        .unwrap();
    f.drain();
    assert_eq!(f.latest().step, PublishStep::Cancelled);
    f.research_tick(0);
    on_the_sheet(&f, 0);
    on_the_sheet(&f, 1);
}
