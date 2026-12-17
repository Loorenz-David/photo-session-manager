//! UCc·C6–C7 (08D §28.4; CS.2–CS.3): a drawing cropped to its silhouette with a fixed border, and
//! the backstop on position and fill.
use image::{Rgb, RgbImage};
use psm_illustrate::{
    backstop::{PlacementDiff, placement_differs},
    clear::{SILHOUETTE_BORDER_SHARE, crop_to_silhouette},
    mask::Mask,
};

/// A white 1000 × 800 image with a dark block over x `x0..=x1`, y `y0..=y1`.
fn picture(x0: u32, x1: u32, y0: u32, y1: u32) -> RgbImage {
    RgbImage::from_fn(1000, 800, |x, y| {
        if (x0..=x1).contains(&x) && (y0..=y1).contains(&y) {
            Rgb([60, 52, 48])
        } else {
            Rgb([255, 255, 255])
        }
    })
}

/// The centre of the image's non-white pixels, on pixel areas.
fn dark_centre(img: &RgbImage) -> (f64, f64) {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if p.0 != [255, 255, 255] {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    (f64::from(x0 + x1 + 1) / 2.0, f64::from(y0 + y1 + 1) / 2.0)
}

fn assert_centred(img: &RgbImage) {
    let (cx, cy) = dark_centre(img);
    assert!(
        (cx - f64::from(img.width()) / 2.0).abs() <= 0.5,
        "x centre {cx}"
    );
    assert!(
        (cy - f64::from(img.height()) / 2.0).abs() <= 0.5,
        "y centre {cy}"
    );
}

#[test]
fn ucc_c6a_cropped_to_the_silhouette_plus_four_percent() {
    let out = crop_to_silhouette(&picture(100, 399, 200, 599), SILHOUETTE_BORDER_SHARE);
    // The 300 × 400 box plus 4 % of 400 = 16 px on each side.
    assert_eq!(out.dimensions(), (332, 432));
    assert_centred(&out);
}

#[test]
fn ucc_c6b_border_past_the_canvas_edge_is_white() {
    let out = crop_to_silhouette(&picture(0, 299, 200, 599), SILHOUETTE_BORDER_SHARE);
    assert_eq!(out.width(), 300 + 32);
    for y in 0..out.height() {
        for x in 0..16 {
            assert_eq!(out.get_pixel(x, y).0, [255, 255, 255], "({x}, {y})");
        }
    }
    assert_eq!(out.get_pixel(16, 16).0, [60, 52, 48]);
    assert_centred(&out);
}

#[test]
fn ucc_c6c_all_white_is_returned_unchanged() {
    let white = RgbImage::from_pixel(1000, 800, Rgb([255, 255, 255]));
    assert_eq!(crop_to_silhouette(&white, SILHOUETTE_BORDER_SHARE), white);
}

/// A 1000 × 1000 mask with a `w` × `h` block whose left top corner is (`x`, `y`).
fn mask_block(x: u32, y: u32, w: u32, h: u32) -> Mask {
    let mut m = Mask::new(1000, 1000);
    for py in y..y + h {
        for px in x..x + w {
            m.set(px, py, true);
        }
    }
    m
}

#[test]
fn ucc_c7a_a_shifted_drawing_differs_in_position() {
    let photo = mask_block(350, 300, 300, 400);
    let drawing = mask_block(500, 300, 300, 400);
    assert_eq!(
        placement_differs(&drawing, &photo),
        Some(PlacementDiff::Position)
    );
}

/// UCo·C2(b) (re-derived, master_plan_uc_1217 §8): the photo is the drawing's block with an
/// opening x 400–599, y 400–699 open at its bottom edge, so it fills its box half as much.
#[test]
fn ucc_c7b_a_larger_drawing_differs_in_fill() {
    let drawing = mask_block(350, 300, 300, 400);
    let mut photo = mask_block(350, 300, 300, 400);
    for y in 400..700 {
        for x in 400..600 {
            photo.set(x, y, false);
        }
    }
    assert_eq!(
        placement_differs(&drawing, &photo),
        Some(PlacementDiff::Fill)
    );
}

#[test]
fn ucc_c7c_small_shift_and_fill_difference_pass() {
    // Shift 50 px (5 %); fill 0.12 against 0.10.
    let photo = mask_block(375, 300, 250, 400);
    let drawing = mask_block(400, 300, 300, 400);
    assert_eq!(placement_differs(&drawing, &photo), None);
}
