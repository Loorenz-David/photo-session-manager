//! DS3 (book 08D MC-DI8, §32 points 6 and 7, MC-DI7 detail views): the piece fitted exactly
//! to its size on the 1600 × 1600 sheet, its place, and the path of a point there and back.
//! Every drawing here is drawn by the test (master plan sheet §3: no owner drawing).
use image::{Rgba, RgbaImage};
use psm_illustrate::{
    frame::DrawingFrame,
    mask::PxBox,
    palette::{OUTLINE, WOOD},
    sheet::{
        Position,
        fit::{from_sheet, place_piece, silhouette_box, to_sheet},
    },
};

const MARGIN_X: u32 = 40;
const MARGIN_Y: u32 = 30;

/// A transparent layer with a piece of `w × h` pixels at (40, 30): a body over the full width
/// for the top three quarters, and a leg at each end down to the bottom.
pub(crate) fn piece(w: u32, h: u32) -> RgbaImage {
    let mut img = RgbaImage::new(w + 2 * MARGIN_X, h + 2 * MARGIN_Y);
    let body = h * 3 / 4;
    let leg = (w / 10).max(2);
    for y in 0..h {
        for x in 0..w {
            if y < body || x < leg || x >= w - leg {
                img.put_pixel(
                    MARGIN_X + x,
                    MARGIN_Y + y,
                    Rgba([WOOD[0], WOOD[1], WOOD[2], 255]),
                );
            }
        }
    }
    img
}

/// A layer with one solid block of `w × h` pixels at (40, 30).
fn block(w: u32, h: u32) -> RgbaImage {
    let mut img = RgbaImage::new(w + 2 * MARGIN_X, h + 2 * MARGIN_Y);
    for y in 0..h {
        for x in 0..w {
            img.put_pixel(
                MARGIN_X + x,
                MARGIN_Y + y,
                Rgba([WOOD[0], WOOD[1], WOOD[2], 255]),
            );
        }
    }
    img
}

/// The box of what is drawn on the sheet: (x0, y0, width, height) of pixels with alpha > 0.
pub(crate) fn drawn_box(sheet: &RgbaImage) -> (u32, u32, u32, u32) {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in sheet.enumerate_pixels() {
        if p[3] > 0 {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    assert!(x0 != u32::MAX, "nothing drawn on the sheet");
    (x0, y0, x1 - x0 + 1, y1 - y0 + 1)
}

/// The sheet scale of a group (MC-DI7 formula), from its widest and tallest view in cm.
fn s0(widest: f64, tallest: f64) -> f64 {
    (1020.0 / widest).min(1060.0 / tallest)
}

fn put(img: &mut RgbaImage, x0: u32, y0: u32, w: u32, h: u32, alpha: u8) {
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            img.put_pixel(x, y, Rgba([WOOD[0], WOOD[1], WOOD[2], alpha]));
        }
    }
}

#[test]
fn ds3_c1_silhouette_box_soft_edge_speck_and_part() {
    let mut img = RgbaImage::new(400, 300);
    // The piece: 200 × 200 at (100, 50), solid.
    put(&mut img, 100, 50, 200, 200, 255);
    // Soft edge on the left: alpha 60 at x = 98, 127 at x = 99 (not the piece).
    put(&mut img, 98, 50, 1, 200, 60);
    put(&mut img, 99, 50, 1, 200, 127);
    // Soft edge on the right: alpha 128 at x = 300 (the piece's first pixel above 127).
    put(&mut img, 300, 50, 1, 200, 128);
    // Soft edge above: alpha 127 on row 49.
    put(&mut img, 100, 49, 200, 1, 127);
    // A speck of 16 px, apart from the piece: 16 / 40 616 = 0.039 %.
    put(&mut img, 10, 10, 4, 4, 255);
    // A part of 400 px beside the piece: 400 / 40 616 = 0.98 %.
    put(&mut img, 360, 270, 20, 20, 255);

    assert_eq!(
        silhouette_box(&img),
        Some(PxBox {
            x0: 100,
            y0: 50,
            x1: 379,
            y1: 289
        })
    );
}

/// (piece view, size in cm, the group's widest and tallest in cm, expected W' × H', position).
type SizeCase = (&'static str, (f64, f64), (f64, f64), (u32, u32), Position);

#[test]
fn ds3_c2_drawn_boxes_are_the_target_sizes() {
    // Master plan sheet §4.6 "Expected numbers".
    let cases: [SizeCase; 9] = [
        (
            "sideboard front",
            (160.0, 71.0),
            (160.0, 71.0),
            (1020, 453),
            Position::Standing,
        ),
        (
            "sideboard side",
            (45.0, 71.0),
            (160.0, 71.0),
            (287, 453),
            Position::Standing,
        ),
        (
            "sideboard top",
            (160.0, 45.0),
            (160.0, 71.0),
            (1020, 287),
            Position::FromAbove,
        ),
        (
            "extending table front",
            (180.0, 75.0),
            (180.0, 90.0),
            (1020, 425),
            Position::Standing,
        ),
        (
            "extending table side",
            (90.0, 75.0),
            (180.0, 90.0),
            (510, 425),
            Position::Standing,
        ),
        (
            "extending table top",
            (180.0, 90.0),
            (180.0, 90.0),
            (1020, 510),
            Position::FromAbove,
        ),
        (
            "extending table extended",
            (270.0, 75.0),
            (270.0, 75.0),
            (1020, 283),
            Position::Standing,
        ),
        (
            "round table front",
            (120.0, 74.0),
            (120.0, 120.0),
            (1020, 629),
            Position::Standing,
        ),
        (
            "round table top",
            (120.0, 120.0),
            (120.0, 120.0),
            (1020, 1020),
            Position::FromAbove,
        ),
    ];
    for (name, (w, h), (widest, tallest), expected, position) in cases {
        let drawing = piece((w * 2.0) as u32, (h * 2.0) as u32);
        let scale = s0(widest, tallest);
        let (sheet, placed) = place_piece(
            &drawing,
            &DrawingFrame::identity(),
            Some((w, h)),
            scale,
            position,
        )
        .expect("a piece");
        let (_, _, dw, dh) = drawn_box(&sheet);
        assert_eq!((dw, dh), expected, "{name}: drawn box");
        assert_eq!((placed.width, placed.height), expected, "{name}: target");
    }
    // A size of 0.1 cm (0.6375 px), and one that rounds to 0 px: never less than 1 × 1.
    for size in [0.1, 0.04] {
        let (sheet, placed) = place_piece(
            &block(320, 142),
            &DrawingFrame::identity(),
            Some((size, size)),
            s0(160.0, 71.0),
            Position::Standing,
        )
        .expect("a piece");
        assert_eq!((placed.width, placed.height), (1, 1), "{size} cm: target");
        assert_eq!(drawn_box(&sheet), (800, 1359, 1, 1), "{size} cm: drawn box");
    }
}

#[test]
fn ds3_c3_positions_on_the_sheet() {
    let sideboard = s0(160.0, 71.0);
    let round = s0(120.0, 120.0);
    let cases = [
        (
            "sideboard front",
            (160.0, 71.0),
            sideboard,
            Position::Standing,
            (290, 907),
        ),
        (
            "sideboard side",
            (45.0, 71.0),
            sideboard,
            Position::Standing,
            (657, 907),
        ),
        (
            "sideboard top",
            (160.0, 45.0),
            sideboard,
            Position::FromAbove,
            (290, 657),
        ),
        (
            "round table top",
            (120.0, 120.0),
            round,
            Position::FromAbove,
            (290, 290),
        ),
    ];
    for (name, (w, h), scale, position, (x, y)) in cases {
        let (sheet, _) = place_piece(
            &piece((w * 2.0) as u32, (h * 2.0) as u32),
            &DrawingFrame::identity(),
            Some((w, h)),
            scale,
            position,
        )
        .expect("a piece");
        let (x0, y0, dw, dh) = drawn_box(&sheet);
        assert_eq!((x0, y0), (x, y), "{name}: top-left of the drawn box");
        if position == Position::Standing {
            assert_eq!(y0 + dh, 1360, "{name}: feet on the floor line");
        }
        let centre_x = f64::from(x0) + f64::from(dw) / 2.0;
        assert!(
            (centre_x - 800.0).abs() <= 1.0,
            "{name}: centre x {centre_x}"
        );
    }
    // A detail view of 40 × 30 cm at its own scale: centred on (800, 800).
    let (sheet, _) = place_piece(
        &piece(160, 120),
        &DrawingFrame::identity(),
        Some((40.0, 30.0)),
        s0(40.0, 30.0),
        Position::Detail,
    )
    .expect("a piece");
    let (x0, y0, dw, dh) = drawn_box(&sheet);
    assert_eq!((x0, y0, dw, dh), (290, 418, 1020, 765));
    let centre = (
        f64::from(x0) + f64::from(dw) / 2.0,
        f64::from(y0) + f64::from(dh) / 2.0,
    );
    assert!(
        (centre.0 - 800.0).abs() <= 1.0 && (centre.1 - 800.0).abs() <= 1.0,
        "detail centre {centre:?}"
    );
}

#[test]
fn ds3_c4_off_proportions_are_fitted_to_the_numbers() {
    let scale = s0(160.0, 71.0);
    // Drawn at 2 px per cm, 5 % too wide (336 × 142) and 5 % too tall (320 × 149).
    for (name, (pw, ph), ratio) in [
        ("5 % too wide", (336, 142), 0.952),
        ("5 % too tall", (320, 149), 1.05),
    ] {
        let (sheet, placed) = place_piece(
            &piece(pw, ph),
            &DrawingFrame::identity(),
            Some((160.0, 71.0)),
            scale,
            Position::Standing,
        )
        .expect("a piece");
        let (_, _, dw, dh) = drawn_box(&sheet);
        assert_eq!((dw, dh), (1020, 453), "{name}: drawn box");
        let factors = placed.factor_x / placed.factor_y;
        assert!(
            (factors - ratio).abs() <= 0.005,
            "{name}: factor_x / factor_y = {factors}"
        );
    }
}

/// The framing of C5: crop, quarter turn, flip and 3° straighten.
fn c5_framing() -> DrawingFrame {
    DrawingFrame {
        quarter_turns: 1,
        flip_horizontal: true,
        straighten: 3.0,
        rect: (0.05, 0.05, 0.9, 0.9),
    }
}

/// A 400 × 300 layer: the piece 280 × 220 at (60, 40) in wood, with a 6 × 6 outline mark at
/// (200, 100), whose centre is the continuous point (203, 103).
fn c5_drawing() -> RgbaImage {
    let mut img = RgbaImage::new(400, 300);
    put(&mut img, 60, 40, 280, 220, 255);
    for y in 100..106 {
        for x in 200..206 {
            img.put_pixel(x, y, Rgba([OUTLINE[0], OUTLINE[1], OUTLINE[2], 255]));
        }
    }
    img
}

const C5_SIZE: (u32, u32) = (400, 300);
const C5_MARK: (f64, f64) = (203.0 / 400.0, 103.0 / 300.0);

#[test]
fn ds3_c5a_a_marked_pixel_lies_under_its_mapped_point() {
    let framing = c5_framing();
    let (sheet, placed) = place_piece(
        &c5_drawing(),
        &framing,
        Some((50.0, 60.0)),
        10.0,
        Position::Standing,
    )
    .expect("a piece");
    // Where the mark was drawn: the centre of the sheet's outline-coloured pixels.
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for (x, y, p) in sheet.enumerate_pixels() {
        if p[3] == 255 && p[0] == OUTLINE[0] && p[1] == OUTLINE[1] && p[2] == OUTLINE[2] {
            sx += f64::from(x) + 0.5;
            sy += f64::from(y) + 0.5;
            n += 1.0;
        }
    }
    assert!(n > 0.0, "the mark is drawn");
    let drawn = (sx / n, sy / n);
    let mapped = to_sheet(&framing, C5_SIZE, &placed, C5_MARK).expect("the mark is placed");
    assert!(
        (drawn.0 - mapped.0).abs() <= 1.0 && (drawn.1 - mapped.1).abs() <= 1.0,
        "drawn {drawn:?}, mapped {mapped:?}"
    );
}

#[test]
fn ds3_c5b_from_sheet_is_the_exact_inverse() {
    let framing = c5_framing();
    let (_, placed) = place_piece(
        &c5_drawing(),
        &framing,
        Some((50.0, 60.0)),
        10.0,
        Position::Standing,
    )
    .expect("a piece");
    let px = |p: (f64, f64)| (p.0 * 400.0, p.1 * 300.0);
    let close = |a: (f64, f64), b: (f64, f64)| {
        let (a, b) = (px(a), px(b));
        (a.0 - b.0).abs() <= 0.01 && (a.1 - b.1).abs() <= 0.01
    };

    // Those points back: the mark and points of the piece.
    for p in [C5_MARK, (0.2, 0.2), (0.5, 0.5), (0.8, 0.8), (0.3, 0.7)] {
        let on_sheet = to_sheet(&framing, C5_SIZE, &placed, p).expect("placed");
        let back = from_sheet(&framing, C5_SIZE, &placed, on_sheet).expect("back");
        assert!(close(back, p), "{p:?} → {on_sheet:?} → {back:?}");
    }

    // A point outside the silhouette box (inside the crop): carried on by the same formula.
    let outside = (0.1, 0.1);
    let on_sheet = to_sheet(&framing, C5_SIZE, &placed, outside).expect("inside the crop");
    let in_box =
        |v: f64, start: i64, len: u32| v >= start as f64 && v <= (start + i64::from(len)) as f64;
    assert!(
        !(in_box(on_sheet.0, placed.x0, placed.width)
            && in_box(on_sheet.1, placed.y0, placed.height)),
        "{on_sheet:?} lies outside the target box"
    );
    let back = from_sheet(&framing, C5_SIZE, &placed, on_sheet).expect("back");
    assert!(
        close(back, outside),
        "{outside:?} → {on_sheet:?} → {back:?}"
    );

    // A point the crop removed has no place, either way.
    assert_eq!(to_sheet(&framing, C5_SIZE, &placed, (0.01, 0.01)), None);
    let cut_x = placed.x0 as f64 - (f64::from(placed.source_box.x0) + 5.0) * placed.factor_x;
    let cut_y = placed.y0 as f64 + f64::from(placed.height) / 2.0;
    assert_eq!(from_sheet(&framing, C5_SIZE, &placed, (cut_x, cut_y)), None);
}

#[test]
fn ds3_c8_detail_without_a_size_keeps_its_proportions() {
    let (sheet, placed) = place_piece(
        &block(800, 400),
        &DrawingFrame::identity(),
        None,
        1.0,
        Position::Detail,
    )
    .expect("a piece");
    assert_eq!((placed.width, placed.height), (1020, 510));
    let (x0, y0, dw, dh) = drawn_box(&sheet);
    assert_eq!((x0, y0, dw, dh), (290, 545, 1020, 510));
    assert_eq!(
        (x0 * 2 + dw, y0 * 2 + dh),
        (1600, 1600),
        "centred on (800, 800)"
    );
}
