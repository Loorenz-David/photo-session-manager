use super::common::*;
use image::{Rgb, RgbImage};
use psm_illustrate::{
    backstop::iou_by_box,
    choose::{ChosenBy, CutHint},
    clear::clear_white,
    code_drawing::code_drawing,
    cutout::{Cutout, FakeCutout},
    mask::Mask,
};

#[test]
fn id1_c1a_sideboard_clear() {
    let input = drawing("sideboard_front");
    let out = clear_white(&input);
    let b = out.silhouette.bbox().unwrap();
    near(b.x0 as f64, 46., 12.);
    near(b.y0 as f64, 353., 5.);
    near(b.x1 as f64, 1207., 12.);
    near(b.y1 as f64, 877., 5.);
    assert_eq!(out.drawing.get_pixel(0, 0)[3], 0);
    assert!(input.enumerate_pixels().any(|(x, y, p)| x > b.x0
        && x < b.x1
        && y > b.y0
        && y < b.y1
        && p.0.iter().all(|v| *v >= 245)
        && out.drawing.get_pixel(x, y)[3] == 0));
    assert!(input.enumerate_pixels().all(|(x,y,p)| p.0.iter().all(|v|*v>=245)||out.drawing.get_pixel(x,y)[3]==255));
}
#[test]
fn id1_c1b_enclosed_regions() {
    let mut img = RgbImage::from_pixel(400, 400, Rgb([255, 255, 255]));
    for y in 100..=300 {
        for x in 100..=300 {
            if !(104..=296).contains(&x) || !(104..=296).contains(&y) {
                img.put_pixel(x, y, Rgb([0, 0, 0]));
            }
        }
    }
    for y in 190..=194 {
        for x in 190..=194 {
            if x == 190 || x == 194 || y == 190 || y == 194 {
                img.put_pixel(x, y, Rgb([0, 0, 0]));
            }
        }
    }
    let c = clear_white(&img);
    assert_eq!(c.drawing.get_pixel(150, 150)[3], 0);
    assert_eq!(c.drawing.get_pixel(192, 192)[3], 255);
    assert_eq!(c.silhouette.bbox().unwrap().x0, 100);
    assert!(c.silhouette.get(150, 150));
}
#[test]
fn id1_c1c_chest_fill() {
    let input = drawing("chest_front");
    let out = clear_white(&input);
    let b = out.silhouette.bbox().unwrap();
    near(b.x0 as f64, 180., 9.);
    near(b.y0 as f64, 194., 8.);
    near(b.x1 as f64, 1072., 9.);
    near(b.y1 as f64, 999., 8.);
    assert!(
        input
            .enumerate_pixels()
            .any(|(x, y, p)| p.0 == [243, 241, 238] && out.drawing.get_pixel(x, y)[3] == 255)
    );
}
#[test]
fn id1_c1d_below_threshold() {
    let img = RgbImage::from_pixel(100, 100, Rgb([244, 244, 244]));
    let c = clear_white(&img);
    assert!(c.drawing.pixels().all(|p| p[3] == 255));
    assert_eq!(c.silhouette.bbox().unwrap().x1, 99);
}
#[test]
fn id1_c2a_fake_cutout() {
    let mut m = Mask::new(10, 10);
    for y in 2..=5 {
        for x in 2..=5 {
            m.set(x, y, true);
        }
    }
    let cut = FakeCutout::new(m.clone())
        .cut(std::path::Path::new("anything"), &CutHint::default())
        .unwrap();
    assert_eq!(cut.mask, m);
    assert_eq!(cut.by, ChosenBy::Photo);
    assert_eq!(cut.seen, 1);
    assert!(
        matches!(FakeCutout::failing("no subject").cut(std::path::Path::new("anything"), &CutHint::default()),Err(psm_illustrate::error::IllustrateError::Cutout(s)) if s=="no subject")
    );
}
#[cfg(target_os = "macos")]
#[test]
fn id1_c2b_vision_cutout() {
    let photo = fixture("photos/sideboard_front.jpg");
    let cut = psm_illustrate::vision::VisionCutout
        .cut(&photo, &CutHint::default())
        .unwrap();
    let m = cut.mask;
    let p = image::open(photo).unwrap();
    assert_eq!((m.width, m.height), (p.width(), p.height()));
    assert!(m.bbox().is_some());
    assert!(iou_by_box(&clear_white(&drawing("sideboard_front")).silhouette, &m) >= 0.5);
}
#[test]
fn id1_c3a_tampered_still_passes() {
    let original = drawing("sideboard_front");
    let a = clear_white(&original).silhouette;
    let mut tampered = original;
    for y in (tampered.height() as f64 * 0.585) as u32..(tampered.height() as f64 * 0.71) as u32 {
        for x in (tampered.width() as f64 * 0.755) as u32..(tampered.width() as f64 * 0.80) as u32 {
            tampered.put_pixel(x, y, Rgb([255, 255, 255]));
        }
    }
    let b = clear_white(&tampered).silhouette;
    near(iou_by_box(&a, &a), 1., 0.);
    assert!(iou_by_box(&a, &b) >= 0.5);
}
#[test]
fn id1_c3b_mismatched_shapes() {
    let a = clear_white(&drawing("dchairA_main")).silhouette;
    let b = clear_white(&drawing("table_main")).silhouette;
    near(iou_by_box(&a, &b), 0.28, 0.03);
    let a = clear_white(&drawing("sideboard_front")).silhouette;
    let b = clear_white(&drawing("chest_front")).silhouette;
    near(iou_by_box(&a, &b), 0.93, 0.03);
}
#[test]
fn id1_c3c_empty() {
    let a = Mask::new(20, 20);
    let b = clear_white(&drawing("chest_front")).silhouette;
    assert_eq!(iou_by_box(&a, &b), 0.);
    assert_eq!(iou_by_box(&b, &a), 0.);
}
#[test]
fn id1_c4a_code_drawing() {
    let photo = image::open(fixture("photos/sideboard_front.jpg"))
        .unwrap()
        .to_rgb8();
    let (w, h) = photo.dimensions();
    let mut m = Mask::new(w, h);
    for y in h * 3 / 10..h * 7 / 10 {
        for x in w * 2 / 10..w * 8 / 10 {
            m.set(x, y, true);
        }
    }
    let out = code_drawing(&photo, &m);
    assert_eq!(out.dimensions(), (w, h));
    for y in 0..h {
        for x in 0..w {
            let p = out.get_pixel(x, y);
            if !m.get(x, y) {
                assert_eq!(p.0, [255, 255, 255]);
            } else {
                assert!(p.0.iter().any(|v| *v < 245));
            }
        }
    }
    let b = clear_white(&out).silhouette.bbox().unwrap();
    near(b.x0 as f64, (w * 2 / 10) as f64, 1.);
    near(b.y0 as f64, (h * 3 / 10) as f64, 1.);
}
#[test]
fn id1_c4b_code_deterministic() {
    let p = drawing("sideboard_front");
    let mut m = Mask::new(p.width(), p.height());
    m.set(1, 1, true);
    assert_eq!(code_drawing(&p, &m), code_drawing(&p, &m));
}
