//! UCk·C1: the cut-out's second look on the framed area (SL.1–SL.4), with `FakeCutout::by_size`.
use psm_illustrate::{
    choose::{ChosenBy, CutHint, NormBox},
    cutout::{FakeCutout, NO_FOREGROUND},
    error::IllustrateError,
    framed::{Look, Looked, NotFound, cut_with_second_look},
    mask::{Mask, PxBox},
};
use std::path::PathBuf;

const WHOLE: (u32, u32) = (320, 200);
const CROP: (u32, u32) = (160, 200);

/// A fresh folder holding a 320 × 200 photo; returns (photo, scratch).
fn photo(name: &str) -> (PathBuf, PathBuf) {
    let dir =
        std::env::temp_dir().join(format!("psm-illustrate-uck-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let photo = dir.join("photo.png");
    image::RgbImage::from_pixel(WHOLE.0, WHOLE.1, image::Rgb([200, 180, 160]))
        .save(&photo)
        .unwrap();
    (photo, dir.join("scratch.png"))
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
/// The owner at the right edge of the whole photo, outside the framing.
fn person() -> Mask {
    rect(WHOLE, 290, 20, 319, 199)
}
/// The piece in the crop's own coordinates.
fn piece() -> Mask {
    rect(CROP, 40, 60, 119, 179)
}
fn other() -> Mask {
    rect(CROP, 130, 60, 159, 179)
}
fn framing() -> NormBox {
    NormBox {
        x0: 0.25,
        y0: 0.0,
        x1: 0.75,
        y1: 1.0,
    }
}
fn hint(frame: Option<NormBox>, tap: Option<(f64, f64)>) -> CutHint {
    CutHint { frame, tap }
}
fn found(result: Result<Looked, NotFound>) -> Looked {
    match result {
        Ok(looked) => looked,
        Err(missing) => panic!(
            "expected a piece, got {:?} (framed_seen {:?})",
            missing.error, missing.framed_seen
        ),
    }
}
fn missing(result: Result<Looked, NotFound>) -> NotFound {
    match result {
        Ok(looked) => panic!("expected no piece, got a {:?} look", looked.look),
        Err(missing) => missing,
    }
}

#[test]
fn uck_c1a_person_outside_framing_finds_piece_on_framed_area() {
    let (photo, scratch) = photo("c1a");
    let fake = FakeCutout::by_size(vec![(WHOLE, vec![person()]), (CROP, vec![piece()])]);
    let looked = found(cut_with_second_look(
        &fake,
        &photo,
        &hint(Some(framing()), None),
        &scratch,
    ));
    assert_eq!(looked.look, Look::Framed);
    assert_eq!((looked.cut.mask.width, looked.cut.mask.height), WHOLE);
    assert_eq!(
        looked.cut.mask.bbox(),
        Some(PxBox {
            x0: 120,
            y0: 60,
            x1: 199,
            y1: 179
        })
    );
    assert_eq!(looked.cut.by, ChosenBy::Framing);
    assert_eq!(looked.cut.seen, 1);
    assert_eq!(fake.received(), vec![WHOLE, CROP]);
}

#[test]
fn uck_c1b_tap_inside_framing_wins_on_the_framed_area_and_a_tap_outside_is_dropped() {
    let (photo, scratch) = photo("c1b");
    let placed = piece().placed(
        PxBox {
            x0: 80,
            y0: 0,
            x1: 239,
            y1: 199,
        },
        WHOLE.0,
        WHOLE.1,
    );
    let fake = || FakeCutout::by_size(vec![(WHOLE, vec![]), (CROP, vec![piece(), other()])]);
    let inside = found(cut_with_second_look(
        &fake(),
        &photo,
        &hint(Some(framing()), Some((0.45, 0.5))),
        &scratch,
    ));
    assert_eq!(inside.look, Look::Framed);
    assert_eq!(inside.cut.by, ChosenBy::Tap);
    assert_eq!(inside.cut.mask, placed);
    let outside = found(cut_with_second_look(
        &fake(),
        &photo,
        &hint(Some(framing()), Some((0.1, 0.5))),
        &scratch,
    ));
    assert_eq!(outside.look, Look::Framed);
    assert_eq!(outside.cut.by, ChosenBy::Framing);
    assert_eq!(outside.cut.mask, placed);
}

#[test]
fn uck_c1c_first_look_inside_framing_needs_no_second_look() {
    let (photo, scratch) = photo("c1c");
    let inside = rect(WHOLE, 100, 50, 200, 150);
    let fake = FakeCutout::by_size(vec![(WHOLE, vec![inside.clone()]), (CROP, vec![piece()])]);
    let looked = found(cut_with_second_look(
        &fake,
        &photo,
        &hint(Some(framing()), None),
        &scratch,
    ));
    assert_eq!(looked.look, Look::Whole);
    assert_eq!(looked.cut.mask, inside);
    assert_eq!(fake.received(), vec![WHOLE]);
}

#[test]
fn uck_c1d_no_framing_or_whole_photo_framing_has_no_second_look() {
    let (photo, scratch) = photo("c1d");
    let whole = NormBox {
        x0: 0.0,
        y0: 0.0,
        x1: 1.0,
        y1: 1.0,
    };
    for frame in [None, Some(whole)] {
        let fake = FakeCutout::by_size(vec![(WHOLE, vec![]), (CROP, vec![piece()])]);
        let missing = missing(cut_with_second_look(
            &fake,
            &photo,
            &hint(frame, None),
            &scratch,
        ));
        assert!(
            matches!(&missing.error, IllustrateError::Cutout(text) if text == NO_FOREGROUND),
            "{:?}",
            missing.error
        );
        assert_eq!(missing.framed_seen, None);
        assert_eq!(fake.received(), vec![WHOLE]);
    }
}

#[test]
fn uck_c1e_nothing_or_a_wrong_size_mask_on_the_framed_area_finds_no_piece() {
    let (photo, scratch) = photo("c1e");
    for crop_answer in [vec![], vec![person()]] {
        let fake = FakeCutout::by_size(vec![(WHOLE, vec![person()]), (CROP, crop_answer)]);
        let missing = missing(cut_with_second_look(
            &fake,
            &photo,
            &hint(Some(framing()), None),
            &scratch,
        ));
        assert!(
            matches!(missing.error, IllustrateError::NothingInFrame { seen: 1 }),
            "{:?}",
            missing.error
        );
        assert_eq!(missing.framed_seen, Some(0));
    }
}

#[test]
fn uck_c1f_another_cutout_error_has_no_second_look() {
    let (photo, scratch) = photo("c1f");
    let fake = FakeCutout::failing("perform: busy");
    let missing = missing(cut_with_second_look(
        &fake,
        &photo,
        &hint(Some(framing()), None),
        &scratch,
    ));
    assert!(
        matches!(&missing.error, IllustrateError::Cutout(text) if text == "perform: busy"),
        "{:?}",
        missing.error
    );
    assert_eq!(missing.framed_seen, None);
    assert_eq!(fake.received().len(), 1);
}
