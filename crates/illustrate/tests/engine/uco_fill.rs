//! UCo·C1–C2 (08D §31.2; master_plan_uc_1217 §6 CP.2): the size check compares the piece in its
//! own box brought to the photo box's shape, with the open spaces enclosed in the piece counted on
//! both sides; position stays.
use psm_illustrate::{
    backstop::{PlacementDiff, placement_differs},
    mask::Mask,
};

/// The plan's X-table fixture: a `cw × ch` mask; inside the box (x0, y0, w, h) a pixel is set in
/// the top `top` rows, or within `leg ÷ 2` of either crossed leg (the line from the top's lower
/// left to the box's lower right, and its mirror). The triangle between the top and the crossing
/// is an enclosed open space.
fn x_table(cw: u32, ch: u32, (x0, y0, w, h): (u32, u32, u32, u32), top: u32, leg: u32) -> Mask {
    let mut mask = Mask::new(cw, ch);
    let near = |x: f64, y: f64, (ax, ay): (f64, f64), (bx, by): (f64, f64)| {
        let (dx, dy) = (bx - ax, by - ay);
        (dy * (x - ax) - dx * (y - ay)).abs() / (dx * dx + dy * dy).sqrt() <= f64::from(leg) / 2.0
    };
    let (l, r) = (f64::from(x0), f64::from(x0 + w - 1));
    let (t, b) = (f64::from(y0 + top), f64::from(y0 + h - 1));
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let (fx, fy) = (f64::from(x), f64::from(y));
            if y < y0 + top || near(fx, fy, (l, t), (r, b)) || near(fx, fy, (r, t), (l, b)) {
                mask.set(x, y, true);
            }
        }
    }
    mask
}

/// The photo crop of run 1495 at a quarter (evidence usage_2026-12-17 §5).
fn photo() -> Mask {
    x_table(357, 213, (24, 25, 308, 164), 10, 8)
}

#[test]
fn uco_c1a_thicker_legs_on_a_wide_canvas_pass() {
    let drawing = x_table(384, 256, (10, 29, 364, 198), 11, 13);
    assert_eq!(placement_differs(&drawing, &photo()), None);
}

#[test]
fn uco_c1b_a_square_canvas_passes() {
    let drawing = x_table(256, 256, (28, 73, 200, 109), 7, 8);
    assert_eq!(placement_differs(&drawing, &photo()), None);
}

#[test]
fn uco_c1c_the_same_piece_with_wide_margins_passes() {
    let drawing = x_table(384, 256, (107, 82, 170, 92), 6, 5);
    assert_eq!(placement_differs(&drawing, &photo()), None);
}

#[test]
fn uco_c1d_a_piece_half_as_tall_differs_in_fill() {
    let drawing = x_table(384, 256, (22, 81, 340, 92), 6, 5);
    assert_eq!(
        placement_differs(&drawing, &photo()),
        Some(PlacementDiff::Fill)
    );
}

#[test]
fn uco_c1e_open_spaces_drawn_filled_in_differ_in_fill() {
    let mut drawing = Mask::new(384, 256);
    for y in 35..=219 {
        for x in 22..=361 {
            drawing.set(x, y, true);
        }
    }
    assert_eq!(
        placement_differs(&drawing, &photo()),
        Some(PlacementDiff::Fill)
    );
}

#[test]
fn uco_c1f_a_moved_piece_differs_in_position() {
    let drawing = x_table(384, 256, (110, 58, 260, 141), 8, 10);
    assert_eq!(
        placement_differs(&drawing, &photo()),
        Some(PlacementDiff::Position)
    );
}

/// UCo·C2(c): `ucc_c7b`'s old input, the same solid shape at another size on the canvas.
#[test]
fn uco_c2c_the_same_solid_shape_at_another_size_passes() {
    let block = |x0: u32, y0: u32, w: u32, h: u32| {
        let mut m = Mask::new(1000, 1000);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                m.set(x, y, true);
            }
        }
        m
    };
    let drawing = block(350, 300, 300, 400);
    let photo = block(400, 350, 200, 300);
    assert_eq!(placement_differs(&drawing, &photo), None);
}
