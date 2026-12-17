//! UCk (`docs/implementation/plans/UCk_cutout_second_look.md`) rows C3–C5: the run's cut-out
//! looks again on the framed area when the owner stands at the side of the shot (book 08D
//! §30.1, master plan uc_1217 §6 SL.5). The sideboard session of `ic4_piece.rs`, its shot framed
//! at (0.25, 0.00, 0.50, 1.00); the cut-out is `FakeCutout::by_size`, answering the whole
//! render's size and the framed box's size; the styled drawing is made from the piece's mask.

use super::ic4_piece::{S, fixture, logged, sideboards};
use psm_core::{
    domain::composition::{
        CompositionKind, CompositionValues, Flip, Frame, Orientation, Rect, Shape,
    },
    mechanisms::composition::source_box,
};
use psm_research::{
    domain::Stage,
    illustrate::{
        choose::{CutHint, NormBox},
        cutout::{Cut, Cutout, FakeCutout},
        error::IllustrateError,
        framed::framed_box,
        mask::{Mask, PxBox},
    },
    illustrator::{
        images::{mask_from_png, mask_png},
        place,
        run::style_box,
    },
};
use serde_json::Value as Json;
use std::sync::Arc;

/// The owner's framing of shot 1: the middle half of the photo, full height (x, y, w, h).
const FRAMED: (f64, f64, f64, f64) = (0.25, 0.00, 0.50, 1.00);

/// A `FakeCutout` the test keeps a handle on (to read what it received).
struct Shared(Arc<FakeCutout>);
impl Cutout for Shared {
    fn cut(&self, photo: &std::path::Path, hint: &CutHint) -> Result<Cut, IllustrateError> {
        self.0.cut(photo, hint)
    }
}

/// The sizes the run's cut-out sees: the whole render (the fixture photo rendered whole at the
/// cut-out's long edge, as `render_whole` does) and the framed box on it (`source_box` as
/// `Runner::cutout` derives the framing, then `framed_box`).
struct Sizes {
    whole: (u32, u32),
    area: PxBox,
}
fn sizes() -> Sizes {
    let dir = tempfile::tempdir().unwrap();
    let preview = dir.path().join("front.jpg");
    std::fs::write(&preview, fixture("photos/sideboard_front.jpg")).unwrap();
    let whole_values = |rect| CompositionValues {
        kind: CompositionKind::Normal,
        shape: Shape::Original,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect,
    };
    let info = psm_infra::imaging::research::render_research(
        &preview,
        &whole_values(Rect {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        }),
        2048,
        &dir.path().join("whole.jpg"),
    )
    .unwrap();
    let whole = (info.width, info.height);
    let (x, y, w, h) = FRAMED;
    let b = source_box(
        &whole_values(Rect { x, y, w, h }),
        Frame {
            w: i64::from(whole.0),
            h: i64::from(whole.1),
        },
    );
    let area = framed_box(
        NormBox {
            x0: b.x,
            y0: b.y,
            x1: b.x + b.w,
            y1: b.y + b.h,
        },
        whole.0,
        whole.1,
    );
    Sizes { whole, area }
}
fn rect(size: (u32, u32), x0: u32, y0: u32, x1: u32, y1: u32) -> Mask {
    let mut m = Mask::new(size.0, size.1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            m.set(x, y, true);
        }
    }
    m
}
impl Sizes {
    fn crop(&self) -> (u32, u32) {
        (self.area.width(), self.area.height())
    }
    /// The owner at the right edge of the whole render, outside the framing.
    fn person(&self) -> Mask {
        let (w, h) = self.whole;
        rect(self.whole, w * 9 / 10, h / 5, w - 1, h - 1)
    }
    /// The sideboard in the framed area's own coordinates: a wide block in its middle.
    fn piece(&self) -> Mask {
        let (cw, ch) = self.crop();
        rect(
            self.crop(),
            cw / 5,
            ch * 2 / 5,
            cw * 4 / 5 - 1,
            ch * 3 / 5 - 1,
        )
    }
    /// The piece placed back on the whole render.
    fn piece_on_whole(&self) -> Mask {
        self.piece().placed(self.area, self.whole.0, self.whole.1)
    }
}

/// The styled drawing the fake image call answers: the piece's style crop drawn black on white,
/// so the backstop finds the drawing where the photo has the piece (one style call, one check).
fn drawing_of(piece: &Mask) -> Vec<u8> {
    let crop = piece.cropped(style_box(piece));
    let rgb = image::RgbImage::from_fn(crop.width, crop.height, |x, y| {
        if crop.get(x, y) {
            image::Rgb([30, 30, 30])
        } else {
            image::Rgb([255, 255, 255])
        }
    });
    let mut png = Vec::new();
    rgb.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}
/// The session with its cut-out answering `whole` for the whole render and `framed` for the
/// framed box; returns the session and the fake.
fn session(sizes: &Sizes, whole: Vec<Mask>, framed: Vec<Mask>) -> (S, Arc<FakeCutout>) {
    let s = sideboards(5);
    let fake = Arc::new(FakeCutout::by_size(vec![
        (sizes.whole, whole),
        (sizes.crop(), framed),
    ]));
    s.a.research_fakes().cutout.set(Shared(fake.clone()));
    s.a.research_fakes()
        .image
        .reply(drawing_of(&sizes.piece_on_whole()), None);
    (s, fake)
}
/// Shot 1's photo framed at `FRAMED` (shape `free`: a half-width framing of the square fixture
/// photo is not the original's shape), Front delivered (quiet time passed).
fn delivered(s: &S) -> i64 {
    let photo = s.place_photo(s.shots[0], "sideboard_front", true);
    let (x, y, w, h) = FRAMED;
    s.a.app
        .compositions
        .set(
            photo,
            CompositionValues {
                kind: CompositionKind::Normal,
                shape: Shape::Free,
                orientation: Orientation::Named,
                quarter_turns: 0,
                flip: Flip::None,
                straighten: 0.0,
                rect: Rect { x, y, w, h },
            },
        )
        .unwrap();
    s.tick(1_100);
    s.settle();
    photo
}
fn check_calls(s: &S) -> usize {
    s.a.research_fakes()
        .model
        .requests()
        .iter()
        .filter(|c| c.stage == Some(Stage::Check))
        .count()
}
fn style_calls(s: &S) -> usize {
    s.a.research_fakes().image.requests().len()
}
/// The front view's card (state, reason).
fn front_card(s: &S) -> (String, Option<String>) {
    let card = s
        .api()
        .list(s.session)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == s.front)
        .unwrap();
    (card.state, card.reason)
}
/// The `illustrator.second_look` lines of `log`, from `illustrator.second_look` on.
fn second_looks(log: &str) -> Vec<String> {
    log.lines()
        .filter_map(|l| {
            l.find("illustrator.second_look")
                .map(|at| l[at..].to_owned())
        })
        .collect()
}

// ---- C3: the run's cut-out unit (SL.5) ------------------------------------------------------

#[test]
fn uck_c3a_person_at_the_side_the_framed_area_finds_the_piece() {
    let z = sizes();
    let (s, _) = session(&z, vec![z.person()], vec![z.piece()]);
    let photo = delivered(&s);
    let runs = s.runs(photo);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].3, "finished", "the run delivers a drawing");
    let (output, _) = s.cutout_of(runs[0].0);
    assert_eq!(output["look"], "framed");
    assert_eq!(output["by"], "framing");
    assert_eq!(output["seen"], 1);
    assert_eq!(
        s.cutout_steps(runs[0].0),
        [
            "Cut out the piece: kept the object inside the framing, found on the framed area (1 seen)"
        ]
    );
    assert_eq!(style_calls(&s), 1, "one style call");
    assert_eq!(check_calls(&s), 1, "one check call");
    let (state, _) = front_card(&s);
    assert!(
        state == "to_check" || state == "needs_points",
        "a drawing: {state}"
    );
}

#[test]
fn uck_c3b_the_stored_mask_is_the_piece_on_the_whole_render() {
    let z = sizes();
    let (s, _) = session(&z, vec![z.person()], vec![z.piece()]);
    let photo = delivered(&s);
    let run = s.runs(photo)[0].0;
    let stored = mask_from_png(&s.mask_bytes(run)).unwrap();
    assert_eq!((stored.width, stored.height), z.whole);
    let piece = z.piece().bbox().unwrap();
    assert_eq!(
        stored.bbox(),
        Some(PxBox {
            x0: piece.x0 + z.area.x0,
            y0: piece.y0 + z.area.y0,
            x1: piece.x1 + z.area.x0,
            y1: piece.y1 + z.area.y0,
        })
    );
    assert_eq!(s.mask_bytes(run), mask_png(&z.piece_on_whole()).unwrap());
}

#[test]
fn uck_c3c_nothing_on_the_framed_area_either_fails_as_before() {
    let z = sizes();
    let (s, _) = session(&z, vec![z.person()], vec![]);
    let photo = delivered(&s);
    let runs = s.runs(photo);
    let run = runs[0].0;
    assert_eq!(style_calls(&s), 0, "no style call");
    assert_eq!(runs[0].3, "failed");
    let (state, reason) = front_card(&s);
    assert_eq!(state, "failed");
    assert_eq!(reason.as_deref(), Some(place::NO_PIECE_REASON));
    let (output, _) = s.cutout_of(run);
    assert_eq!(output["framed_seen"], 0);
    assert_eq!(output["mask"], Json::Null);
    assert_eq!(
        s.cutout_steps(run),
        [
            "Cut out the piece: no object inside the framing (1 seen), nor on the framed area (0 seen)"
        ]
    );
}

#[test]
fn uck_c3d_a_first_look_inside_the_framing_is_today_s_cut() {
    let z = sizes();
    let (s, fake) = session(&z, vec![z.piece_on_whole()], vec![z.piece()]);
    let photo = delivered(&s);
    let run = s.runs(photo)[0].0;
    let (output, _) = s.cutout_of(run);
    assert_eq!(output["look"], "whole");
    assert_eq!(
        s.cutout_steps(run),
        ["Cut out the piece: kept the object inside the framing (1 seen)"]
    );
    assert_eq!(
        fake.received(),
        vec![z.whole],
        "one input: the whole render"
    );
}

// ---- C4: the second look's log line (SL.5) --------------------------------------------------

#[test]
fn uck_c4_one_log_line_per_second_look() {
    let z = sizes();
    for (whole, framed, outcome) in [
        (vec![z.person()], vec![z.piece()], Some("found seen=1")),
        (vec![z.person()], vec![], Some("nothing seen=0")),
        (vec![z.piece_on_whole()], vec![z.piece()], None),
    ] {
        let (s, _) = session(&z, whole, framed);
        let mut photo = 0;
        let log = logged(|| photo = delivered(&s));
        let run = s.runs(photo)[0].0;
        let expected: Vec<String> = outcome
            .map(|o| format!("illustrator.second_look run={run} photo={photo} outcome={o}"))
            .into_iter()
            .collect();
        assert_eq!(second_looks(&log), expected);
        if outcome.is_some() {
            assert!(
                log.lines()
                    .filter(|l| l.contains("illustrator.second_look"))
                    .all(|l| l.contains("psm::illustrator")),
                "{log}"
            );
        }
    }
}

// ---- C5: Redraw on the owner's failed view --------------------------------------------------

#[test]
fn uck_c5_redraw_of_a_failed_view_now_draws() {
    let z = sizes();
    let (s, _) = session(&z, vec![z.person()], vec![]);
    let photo = delivered(&s);
    assert_eq!(
        front_card(&s),
        ("failed".to_owned(), Some(place::NO_PIECE_REASON.to_owned()))
    );
    s.a.research_fakes().cutout.set(FakeCutout::by_size(vec![
        (z.whole, vec![z.person()]),
        (z.crop(), vec![z.piece()]),
    ]));
    s.api().redraw(s.illustration(s.front)).unwrap();
    s.settle();
    let runs = s.runs(photo);
    assert_eq!(runs.len(), 2);
    assert_eq!(
        (runs[1].1.as_str(), runs[1].3.as_str()),
        ("draw", "finished")
    );
    let (state, reason) = front_card(&s);
    assert!(
        state == "to_check" || state == "needs_points",
        "a drawing: {state}"
    );
    assert_ne!(reason.as_deref(), Some(place::NO_PIECE_REASON));
}
