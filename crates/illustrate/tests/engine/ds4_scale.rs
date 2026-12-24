//! DS4 (book 08D MC-DI10, §32 point 10): one scale per group, lowered in whole hundredths until
//! every drawn view keeps 100 px from the sheet's edges; a view that cannot fit even at a quarter
//! of `s0` has too many lines. Drawings are drawn by the test (master plan sheet §3).
use image::{Rgba, RgbaImage};
use psm_illustrate::{
    frame::DrawingFrame,
    layer::DrawnLine,
    lines::{Direction, Ends, LinePlacement, LineSpec, Origin, Placement, Rule, Side},
    palette::WOOD,
    sheet::{
        Position,
        scale::{GroupScale, ScalePiece, ScaleView, draw_view, find_scale},
    },
};

/// A drawing 200 × 120 with a solid piece of 180 × 100 at (10, 10).
fn drawing() -> ScalePiece {
    let mut img = RgbaImage::new(200, 120);
    for y in 10..110 {
        for x in 10..190 {
            img.put_pixel(x, y, Rgba([WOOD[0], WOOD[1], WOOD[2], 255]));
        }
    }
    ScalePiece {
        drawing: img,
        framing: DrawingFrame::identity(),
    }
}

fn line(id: &str, rule: Rule, side: Side, row: u32, ends: Ends, label: &str) -> DrawnLine {
    DrawnLine {
        spec: LineSpec {
            id: id.into(),
            rule,
            side,
            beside: false,
            moved: false,
            row,
            direction: Direction::Straight,
            flip: false,
            placement: LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        },
        placement: Placement::Placed(ends),
        label: Some(label.into()),
        highlight: false,
        group: None,
        total: false,
    }
}

/// The overall line of a side, placed by its rule.
fn extent(id: &str, side: Side, label: &str) -> DrawnLine {
    let ends = Ends {
        a: (0.0, 0.0),
        b: (0.0, 0.0),
        origin: Origin::Rule,
    };
    line(id, Rule::Extent, side, 0, ends, label)
}

/// A right-hand line between two points of the drawing (normalised), in guide row `row`.
fn right(id: &str, row: u32, label: &str) -> DrawnLine {
    let ends = Ends {
        a: (0.9, 0.2),
        b: (0.9, 0.8),
        origin: Origin::Model,
    };
    line(id, Rule::Example, Side::Right, row, ends, label)
}

fn view(id: i64, size: (f64, f64), lines: Vec<DrawnLine>) -> ScaleView {
    ScaleView {
        id,
        size_cm: Some(size),
        position: Position::Standing,
        piece: Some(drawing()),
        lines,
    }
}

/// MC-DI10 "Fits", read by the test on the drawn file: every pixel with alpha > 0 has x and y
/// from 100 to 1499.
fn fits_on_sheet(view: &ScaleView, scale: f64) -> bool {
    let (sheet, _) = draw_view(view, scale).unwrap();
    sheet
        .enumerate_pixels()
        .all(|(x, y, p)| p[3] == 0 || ((100..=1499).contains(&x) && (100..=1499).contains(&y)))
}

#[test]
fn ds4_c8a_one_scale_for_the_group_when_only_the_second_needs_it() {
    // The sideboard's front (160 × 71 cm) fits at s0 = 1020 / 160 = 6.375; a second view of the
    // group, 136.5 cm wide with three right-hand rows, does not.
    let front = view(
        1,
        (160.0, 71.0),
        vec![
            extent("w", Side::Bottom, "160 cm"),
            extent("h", Side::Right, "71 cm"),
        ],
    );
    let second = view(
        2,
        (136.5, 71.0),
        vec![
            extent("w", Side::Bottom, "136.5 cm"),
            extent("h", Side::Right, "71 cm"),
            right("a", 1, "35 cm"),
            right("b", 2, "20 cm"),
        ],
    );
    let s0 = 1020.0 / 160.0;
    assert!(fits_on_sheet(&front, s0));
    assert!(!fits_on_sheet(&second, s0));
    assert_eq!(
        find_scale(std::slice::from_ref(&front)),
        GroupScale {
            scale: Some(s0),
            too_many: vec![]
        }
    );

    let group = find_scale(&[front.clone(), second.clone()]);
    assert!(group.too_many.is_empty());
    let s = group.scale.unwrap();
    let hundredths = (s * 100.0).round();
    assert!(
        (s * 100.0 - hundredths).abs() < 1e-9,
        "{s} is not whole hundredths"
    );
    assert!(s <= s0 - 0.02 + 1e-9, "the fixture needs the shrink: {s}");
    // Both drawn at s keep every pixel within 100…1499.
    assert!(fits_on_sheet(&front, s));
    assert!(fits_on_sheet(&second, s));
    // At the next hundredth up one of them does not fit.
    let up = ((hundredths + 1.0) / 100.0).min(s0);
    assert!(!fits_on_sheet(&front, up) || !fits_on_sheet(&second, up));
}

#[test]
fn ds4_c8c_a_line_the_crop_removed_gives_up_its_row_in_the_search() {
    // The owner cropped the drawing to its left 90 %: the right lines of guide rows 0 and 1 end
    // at x = 0.97 / 0.98, outside the crop, so they are unplaced on the sheet (MC-DI8) and the
    // line of guide row 2 is drawn in the first row.
    let at = |x: f64| Ends {
        a: (x, 0.2),
        b: (x, 0.8),
        origin: Origin::Model,
    };
    let mut cropped = view(
        20,
        (160.0, 71.0),
        vec![
            line("a", Rule::Example, Side::Right, 0, at(0.97), "30 cm"),
            line("b", Rule::Example, Side::Right, 1, at(0.98), "31 cm"),
            line("c", Rule::Example, Side::Right, 2, at(0.8), "32 cm"),
        ],
    );
    cropped.piece.as_mut().unwrap().framing.rect = (0.0, 0.0, 0.9, 1.0);
    let s0 = 1020.0 / 160.0;
    // Drawn at s0 every pixel is within 100…1499: the hundredth-by-hundredth search stops at s0.
    assert!(fits_on_sheet(&cropped, s0));
    assert_eq!(
        find_scale(std::slice::from_ref(&cropped)),
        GroupScale {
            scale: Some(s0),
            too_many: vec![]
        }
    );
}

#[test]
fn ds4_c8b_too_many_lines_named_and_the_other_scaled_alone() {
    // The first view has twelve right-hand rows and is the widest of the group.
    let mut crowded = vec![extent("w", Side::Bottom, "200 cm")];
    crowded.extend((0..12).map(|r| right(&format!("r{r}"), r, "10 cm")));
    let crowded = view(10, (200.0, 71.0), crowded);
    let normal = view(
        11,
        (160.0, 71.0),
        vec![
            extent("w", Side::Bottom, "160 cm"),
            extent("h", Side::Right, "71 cm"),
        ],
    );
    let alone = find_scale(std::slice::from_ref(&normal));
    assert_eq!(alone.scale, Some(1020.0 / 160.0));

    assert_eq!(
        find_scale(&[crowded, normal]),
        GroupScale {
            scale: alone.scale,
            too_many: vec![10]
        }
    );
}
