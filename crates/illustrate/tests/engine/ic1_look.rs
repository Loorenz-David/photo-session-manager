use super::common::*;
use psm_illustrate::{
    clear::clear_white,
    compose::{ComposeOptions, compose},
    encode::{reduce_colours, webp_lossless},
    layer::{DrawnLine, LineStyle, Metrics, canvas_margin, line_svg},
    lines::{Direction, LineSpec, Placement, Rule, Side, place},
    palette::{HOUSE_PALETTE, WOOD},
    spots::SpotMap,
};
use std::collections::HashSet;

fn full(name: &str, version: &str) -> image::RgbImage {
    image::open(fixture(&format!("drawings_full/{name}.{version}.webp")))
        .unwrap()
        .to_rgb8()
}
fn lines(c: &psm_illustrate::clear::Cleared, highlight: bool) -> Vec<DrawnLine> {
    [
        ("width", Side::Bottom, "120 cm", highlight),
        ("height", Side::Right, "45.5 cm", false),
    ]
    .into_iter()
    .map(|(id, side, label, highlight)| {
        let spec = LineSpec {
            id: id.into(),
            rule: Rule::Extent,
            side,
            row: 0,
            direction: Direction::Straight,
            flip: false,
        };
        DrawnLine {
            placement: place(&c.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some(label.into()),
            highlight,
        }
    })
    .collect()
}
fn encoded(c: &image::RgbaImage) -> image::RgbaImage {
    image::load_from_memory(&webp_lossless(&reduce_colours(c, 16)))
        .unwrap()
        .to_rgba8()
}
fn luminance(p: &[u8; 4]) -> u32 {
    (2126 * p[0] as u32 + 7152 * p[1] as u32 + 722 * p[2] as u32) / 10000
}
#[test]
fn ic1_c1a_outline_survives() {
    for name in ["sideboard_front", "dchairA_side", "easychair_main"] {
        for version in ["v2", "v3"] {
            let c = clear_white(&full(name, version));
            let src = c
                .drawing
                .pixels()
                .filter(|p| p[3] > 127 && luminance(&p.0) < 100)
                .count() as f64;
            let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &[]);
            let out = encoded(&compose(&c.drawing, &[], ComposeOptions::default()));
            let s = out.width().max(out.height()) as f64
                / (c.drawing.width().max(c.drawing.height()) + 2 * margin) as f64;
            let dark = out
                .pixels()
                .filter(|p| p[3] > 127 && luminance(&p.0) < 100)
                .count() as f64;
            assert!(
                dark / (src * s * s) >= 0.60,
                "{name}.{version}: {}",
                dark / (src * s * s)
            );
        }
    }
}
#[test]
fn ic1_c1b_palette_only() {
    for name in ["sideboard_front", "dchairA_side", "easychair_main"] {
        for version in ["v2", "v3"] {
            let c = clear_white(&full(name, version));
            let cases = if name == "sideboard_front" && version == "v2" {
                vec![vec![], lines(&c, true)]
            } else {
                vec![vec![]]
            };
            for ls in cases {
                let out = encoded(&compose(&c.drawing, &ls, ComposeOptions::default()));
                let colours: HashSet<_> = out.pixels().map(|p| p.0).collect();
                assert!(colours.len() <= 16);
                for p in out.pixels() {
                    assert!(p[3] == 0 || p[3] == 255);
                    if p[3] > 0 {
                        let rgb = [p[0], p[1], p[2]];
                        assert!(
                            HOUSE_PALETTE.contains(&rgb)
                                || (!ls.is_empty()
                                    && [[200, 193, 185], [92, 85, 80], [178, 107, 57]]
                                        .contains(&rgb)),
                            "{rgb:?}"
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn ic1_c1c_final_reduction_is_identity() {
    for name in ["sideboard_front", "dchairA_side", "easychair_main"] {
        for version in ["v2", "v3"] {
            let c = clear_white(&full(name, version));
            let cases = if name == "sideboard_front" && version == "v2" {
                vec![vec![], lines(&c, true)]
            } else {
                vec![vec![]]
            };
            for ls in cases {
                let out = compose(&c.drawing, &ls, ComposeOptions::default());
                assert_eq!(reduce_colours(&out, 16), out);
                assert_eq!(
                    image::load_from_memory(&webp_lossless(&out))
                        .unwrap()
                        .to_rgba8(),
                    out
                );
            }
        }
    }
}
#[test]
fn ic1_c1d_cream_fill_not_cleared() {
    let c = clear_white(&full("sideboard_front", "v3"));
    let out = compose(&c.drawing, &[], ComposeOptions::default());
    for (x, y) in [
        (0, 0),
        (out.width() - 1, 0),
        (0, out.height() - 1),
        (out.width() - 1, out.height() - 1),
    ] {
        assert_eq!(out.get_pixel(x, y)[3], 0);
    }
    let opaque = out.pixels().filter(|p| p[3] > 0).count();
    let wood = out
        .pixels()
        .filter(|p| p.0 == [WOOD[0], WOOD[1], WOOD[2], 255])
        .count();
    assert!(wood * 10 >= opaque);
}
#[test]
fn ic1_c2c_slash_ticks_and_gap() {
    let c = clear_white(&full("sideboard_front", "v2"));
    let ls = lines(&c, false);
    let svg = line_svg(
        c.drawing.width(),
        c.drawing.height(),
        canvas_margin(c.drawing.width(), c.drawing.height(), &ls),
        &ls,
        true,
        c.silhouette.bbox().unwrap(),
    );
    assert_eq!(
        svg.matches(&format!("stroke=\"{}\"", LineStyle::TICK))
            .count(),
        4
    );
    assert!(!svg.contains("L0 0 L"));
    assert_eq!(svg.matches("data-line-id=").count(), 2);
    assert_eq!(svg.matches("<text ").count(), 2);
}
#[test]
fn ic1_c2d_vertical_label_bottom_to_top() {
    let c = clear_white(&full("sideboard_front", "v2"));
    let ls = lines(&c, false);
    let svg = line_svg(
        c.drawing.width(),
        c.drawing.height(),
        200,
        &ls,
        true,
        c.silhouette.bbox().unwrap(),
    );
    assert!(svg.contains("rotate(-90 "));
}
#[test]
fn ic1_c3a_duplicate_place_stacks_without_mutating_spec() {
    let c = clear_white(&full("sideboard_front", "v2"));
    let mut ls = lines(&c, false);
    ls[1].spec.side = Side::Bottom;
    ls[1].spec.row = 0;
    ls[1].placement = place(&c.silhouette, &ls[1].spec, &SpotMap::new(), None);
    let before = ls[1].spec.row;
    let svg = line_svg(
        c.drawing.width(),
        c.drawing.height(),
        200,
        &ls,
        true,
        c.silhouette.bbox().unwrap(),
    );
    assert!(svg.contains("data-line-id=\"height\""));
    assert_eq!(ls[1].spec.row, before);
    assert_eq!(psm_illustrate::layer::stacked_rows(&ls), [0, 1]);
}
#[test]
fn ic1_c3d_unplaced_does_not_take_row() {
    let c = clear_white(&full("sideboard_front", "v2"));
    let mut ls = lines(&c, false);
    ls[0].placement = Placement::Unplaced(psm_illustrate::lines::Unplaced::NoEmptySpan);
    ls[1].spec.side = Side::Bottom;
    assert_eq!(psm_illustrate::layer::stacked_rows(&ls), [0, 0]);
}

fn fixture_line_image(
    name: &str,
    highlighted: bool,
) -> (
    image::RgbaImage,
    Vec<DrawnLine>,
    u32,
    psm_illustrate::mask::PxBox,
) {
    let c = clear_white(&drawing(name));
    let ls = lines(&c, highlighted);
    let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &ls);
    let out = encoded(&compose(&c.drawing, &ls, ComposeOptions::default()));
    (out, ls, margin, c.silhouette.bbox().unwrap())
}
fn line_geometry(img: &image::RgbaImage, name: &str) -> (u32, u32, u32, u32, u32) {
    let c = clear_white(&drawing(name));
    let ls = lines(&c, false);
    let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &ls);
    let b = c.silhouette.bbox().unwrap();
    let metric = Metrics::for_drawing(c.drawing.width(), c.drawing.height());
    let sx = img.width() as f64 / (c.drawing.width() + 2 * margin) as f64;
    let sy = img.height() as f64 / (c.drawing.height() + 2 * margin) as f64;
    (
        ((b.x0 + margin) as f64 * sx).ceil() as u32,
        ((b.x1 + margin) as f64 * sx).floor() as u32,
        ((b.y1 as f64 + metric.base + margin as f64) * sy).round() as u32,
        ((b.x1 as f64 + metric.base + margin as f64) * sx).round() as u32,
        ((b.y0 + margin) as f64 * sy).ceil() as u32,
    )
}
fn near_colour(img: &image::RgbaImage, x: u32, y: u32, col: [u8; 4], vertical: bool) -> bool {
    (-4..=4).any(|o| {
        let (xx, yy) = if vertical {
            (x as i32 + o, y as i32)
        } else {
            (x as i32, y as i32 + o)
        };
        xx >= 0
            && yy >= 0
            && (xx as u32) < img.width()
            && (yy as u32) < img.height()
            && img.get_pixel(xx as u32, yy as u32).0 == col
    })
}
#[test]
fn ic1_c2a_lines_survive_all_fixtures() {
    for name in [
        "cabinet_front",
        "cabinet_open",
        "cabinet_side",
        "chest_front",
        "chest_side",
        "dchairA_main",
        "dchairA_side",
        "dchairB_main",
        "dchairB_side",
        "easychair_main",
        "easychair_side",
        "sideboard_front",
        "sideboard_side",
        "table_extended",
        "table_main",
    ] {
        let (img, _, _, _) = fixture_line_image(name, false);
        let (x0, x1, y, rx, top) = line_geometry(&img, name);
        let mid = (x0 + x1) / 2;
        for x in x0..=x1 {
            if (x as i64 - mid as i64).abs() > 170 {
                assert!(
                    near_colour(&img, x, y, [200, 193, 185, 255], false),
                    "{name} bottom x={x}"
                );
            }
        }
        let c = clear_white(&drawing(name));
        let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &lines(&c, false));
        let sy = img.height() as f64 / (c.drawing.height() + 2 * margin) as f64;
        let end = ((c.silhouette.bbox().unwrap().y1 + margin) as f64 * sy).floor() as u32;
        let mid = (top + end) / 2;
        for yy in top..=end {
            if (yy as i64 - mid as i64).abs() > 180 {
                assert!(
                    near_colour(&img, rx, yy, [200, 193, 185, 255], true),
                    "{name} right y={yy}"
                );
            }
        }
    }
}
#[test]
fn ic1_c2b_number_on_line_and_in_gap() {
    let (img, _, _, _) = fixture_line_image("sideboard_front", false);
    let (x0, x1, y, _, _) = line_geometry(&img, "sideboard_front");
    let mid = (x0 + x1) / 2;
    let pixels: Vec<_> = img
        .enumerate_pixels()
        .filter(|(x, yy, p)| {
            (*x as i64 - mid as i64).abs() <= 45
                && (*yy as i64 - y as i64).abs() <= 30
                && p.0 == [92, 85, 80, 255]
        })
        .collect();
    assert!(pixels.len() >= 30, "{} text pixels", pixels.len());
    let min_y = pixels.iter().map(|(_, yy, _)| *yy).min().unwrap();
    let max_y = pixels.iter().map(|(_, yy, _)| *yy).max().unwrap();
    assert!((max_y - min_y) as f64 >= img.width().max(img.height()) as f64 * 0.015);
    assert!((max_y - min_y) as f64 <= img.width().max(img.height()) as f64 * 0.03);
    let min_x = pixels.iter().map(|(x, _, _)| *x).min().unwrap();
    let max_x = pixels.iter().map(|(x, _, _)| *x).max().unwrap();
    for yy in min_y.saturating_sub(2)..=(max_y + 2).min(img.height() - 1) {
        for x in min_x.saturating_sub(2)..=(max_x + 2).min(img.width() - 1) {
            assert_ne!(
                img.get_pixel(x, yy).0,
                [200, 193, 185, 255],
                "line at {x},{yy}; box {min_x}..{max_x},{min_y}..{max_y}; centre {mid},{y}"
            );
        }
    }
}
#[test]
fn ic1_c2e_highlight_all_and_none() {
    let (selected, _, _, _) = fixture_line_image("sideboard_front", true);
    let (normal, _, _, _) = fixture_line_image("sideboard_front", false);
    let (x0, x1, y, _, _) = line_geometry(&selected, "sideboard_front");
    let mid = (x0 + x1) / 2;
    for x in x0..=x1 {
        if (x as i64 - mid as i64).abs() > 170 {
            assert!(near_colour(&selected, x, y, [178, 107, 57, 255], false));
        }
    }
    assert!(
        selected
            .pixels()
            .filter(|p| p.0 == [178, 107, 57, 255])
            .count()
            > 100
    );
    assert!(normal.pixels().all(|p| p.0 != [178, 107, 57, 255]));
}
#[test]
fn ic1_c3c_three_rows_fit_output() {
    let c = clear_white(&drawing("table_main"));
    let mut ls = Vec::new();
    for row in 0..3 {
        let spec = LineSpec {
            id: format!("width-{row}"),
            rule: Rule::Extent,
            side: Side::Bottom,
            row,
            direction: Direction::Straight,
            flip: false,
        };
        ls.push(DrawnLine {
            placement: place(&c.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some("120 cm".into()),
            highlight: false,
        });
    }
    let img = encoded(&compose(&c.drawing, &ls, ComposeOptions::default()));
    assert_eq!(img.width().max(img.height()), 1600);
    let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &ls);
    let b = c.silhouette.bbox().unwrap();
    let sx = img.width() as f64 / (c.drawing.width() + 2 * margin) as f64;
    let sy = img.height() as f64 / (c.drawing.height() + 2 * margin) as f64;
    let metric = Metrics::for_drawing(c.drawing.width(), c.drawing.height());
    let x0 = ((b.x0 + margin) as f64 * sx).ceil() as u32;
    let x1 = ((b.x1 + margin) as f64 * sx).floor() as u32;
    for row in 0..3 {
        let y = ((b.y1 as f64 + metric.base + metric.step * row as f64 + margin as f64) * sy)
            .round() as u32;
        assert!(y < img.height());
        let mid = (x0 + x1) / 2;
        for x in x0..=x1 {
            if (x as i64 - mid as i64).abs() > 170 {
                assert!(near_colour(&img, x, y, [200, 193, 185, 255], false));
            }
        }
    }
}
