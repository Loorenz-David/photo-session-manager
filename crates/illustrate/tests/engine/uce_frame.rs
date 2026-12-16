//! UCe·C1 (08D §28.5; FR.2, 10D MC-27/MC-28): the frame engine — a drawing layer turned,
//! flipped, straightened and cropped, and points carried through the same transform.
use image::{Rgba, RgbaImage};
use psm_illustrate::frame::{DrawingFrame, frame_drawing, framed_size, map_point, unmap_point};

/// A transparent 400 × 200 layer with one opaque pixel at (300, 50).
fn layer() -> RgbaImage {
    let mut img = RgbaImage::new(400, 200);
    img.put_pixel(300, 50, Rgba([10, 20, 30, 255]));
    img
}

fn opaque(img: &RgbaImage) -> Vec<(u32, u32)> {
    img.enumerate_pixels()
        .filter(|(_, _, p)| p.0[3] > 0)
        .map(|(x, y, _)| (x, y))
        .collect()
}

#[test]
fn uce_c1a_quarter_turn_clockwise() {
    let frame = DrawingFrame {
        quarter_turns: 1,
        flip_horizontal: false,
        straighten: 0.0,
        rect: (0.0, 0.0, 1.0, 1.0),
    };
    let out = frame_drawing(&layer(), &frame);
    assert_eq!(out.dimensions(), (200, 400));
    assert_eq!(opaque(&out), vec![(149, 300)]);
    assert_eq!(out.get_pixel(149, 300).0, [10, 20, 30, 255]);
}

#[test]
fn uce_c1b_crop_by_the_pixel_rule() {
    let frame = DrawingFrame {
        quarter_turns: 0,
        flip_horizontal: false,
        straighten: 0.0,
        rect: (0.25, 0.0, 0.5, 1.0),
    };
    // Plan fixture defect (handoff, Deviations): the crop is columns 100..=299, so the row's
    // pixel (300, 50) lies just outside it and "(200, 50)" is not inside a 200-wide layer. The
    // row's rule (x − left) is checked on the last column inside the crop, (299, 50) → (199, 50),
    // and (300, 50) is checked to be cut away.
    let mut img = layer();
    img.put_pixel(299, 50, Rgba([40, 50, 60, 255]));
    let out = frame_drawing(&img, &frame);
    assert_eq!(out.dimensions(), (200, 200));
    assert_eq!(framed_size(&frame, (400, 200)), (200, 200));
    assert_eq!(opaque(&out), vec![(199, 50)]);
    assert_eq!(out.get_pixel(199, 50).0, [40, 50, 60, 255]);
}

#[test]
fn uce_c1c_map_and_unmap_are_inverse() {
    let frame = DrawingFrame {
        quarter_turns: 1,
        flip_horizontal: true,
        straighten: 3.0,
        rect: (0.1, 0.1, 0.8, 0.8),
    };
    let size = (400, 200);
    let mut checked = 0;
    for i in 0..5 {
        for j in 0..4 {
            let framed = (0.05 + 0.225 * f64::from(i), 0.1 + 0.25 * f64::from(j));
            let p = unmap_point(&frame, size, framed);
            let mapped = map_point(&frame, size, p).expect("a point inside the crop maps");
            assert!(
                (mapped.0 - framed.0).abs() <= 1e-6 && (mapped.1 - framed.1).abs() <= 1e-6,
                "{framed:?} → {p:?} → {mapped:?}"
            );
            let back = unmap_point(&frame, size, mapped);
            assert!(
                (back.0 - p.0).abs() <= 1e-6 && (back.1 - p.1).abs() <= 1e-6,
                "{p:?} → {mapped:?} → {back:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 20);
    assert_eq!(map_point(&frame, size, (0.02, 0.02)), None);
}
