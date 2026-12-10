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
            beside: false,
            moved: false,
            row: 0,
            direction: Direction::Straight,
            flip: false,
            placement: psm_illustrate::lines::LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        };
        DrawnLine {
            placement: place(&c.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some(label.into()),
            highlight,
            group: None,
            total: false,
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
fn svg_paths(svg: &str) -> Vec<(String, String, Option<String>)> {
    svg.split("<path ")
        .skip(1)
        .filter_map(|path| {
            let tag = path.split_once("/>")?.0;
            let attr = |name: &str| {
                let key = format!("{name}=\"");
                let start = tag.match_indices(&key).find_map(|(start, _)| {
                    (start == 0 || tag.as_bytes()[start - 1].is_ascii_whitespace())
                        .then_some(start + key.len())
                })?;
                Some(tag[start..].split_once('"')?.0.to_string())
            };
            Some((attr("stroke")?, attr("d")?, attr("data-line-id")))
        })
        .collect()
}
fn path_points(d: &str) -> ((f64, f64), (f64, f64)) {
    let values: Vec<f64> = d
        .split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .filter(|value| !value.is_empty())
        .map(|value| value.parse().unwrap())
        .collect();
    assert_eq!(values.len(), 4, "expected one straight path: {d}");
    ((values[0], values[1]), (values[2], values[3]))
}
#[test]
fn ic1_c1a_outline_survives() {
    for name in ["sideboard_front", "dchairA_side", "easychair_main"] {
        for version in ["v2", "v3", "v4"] {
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
        for version in ["v2", "v3", "v4"] {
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
        for version in ["v2", "v3", "v4"] {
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
    for version in ["v3", "v4"] {
        let c = clear_white(&full("sideboard_front", version));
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
        assert!(wood * 10 >= opaque, "{version}");
    }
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
        None,
    );
    let paths = svg_paths(&svg);
    let ticks: Vec<_> = paths
        .iter()
        .filter(|(stroke, _, _)| stroke == LineStyle::TICK)
        .collect();
    assert_eq!(ticks.len(), 4, "{paths:?}");
    let metric = Metrics::for_drawing(c.drawing.width(), c.drawing.height());
    for (_, d, _) in ticks {
        let (a, b) = path_points(d);
        let dx = (b.0 - a.0).abs();
        let dy = (b.1 - a.1).abs();
        assert!((dx - dy).abs() <= 0.01, "tick is not a slash: {d}");
        assert!(
            ((dx.hypot(dy)) - 2.0 * metric.tick * 2.0_f64.sqrt()).abs() <= 1.0,
            "tick length: {d}"
        );
    }
    let line_paths: Vec<_> = paths
        .iter()
        .filter(|(stroke, _, _)| stroke == LineStyle::LINE)
        .collect();
    let horizontal: Vec<_> = line_paths
        .iter()
        .filter_map(|(_, d, _)| {
            let (a, b) = path_points(d);
            let expected_y = c.silhouette.bbox().unwrap().y1 as f64
                + canvas_margin(c.drawing.width(), c.drawing.height(), &ls) as f64
                + Metrics::for_drawing(c.drawing.width(), c.drawing.height()).base;
            ((a.1 - b.1).abs() < 0.01 && (a.1 - expected_y).abs() < 0.01).then_some((
                a.0.min(b.0),
                a.0.max(b.0),
                a.1,
            ))
        })
        .collect();
    let vertical: Vec<_> = line_paths
        .iter()
        .filter_map(|(_, d, _)| {
            let (a, b) = path_points(d);
            let expected_x = c.silhouette.bbox().unwrap().x1 as f64
                + canvas_margin(c.drawing.width(), c.drawing.height(), &ls) as f64
                + Metrics::for_drawing(c.drawing.width(), c.drawing.height()).base;
            ((a.0 - b.0).abs() < 0.01 && (a.0 - expected_x).abs() < 0.01).then_some((
                a.1.min(b.1),
                a.1.max(b.1),
                a.0,
            ))
        })
        .collect();
    assert_eq!(
        horizontal.len(),
        2,
        "horizontal dimension is not split: {horizontal:?}"
    );
    assert_eq!(
        vertical.len(),
        2,
        "vertical dimension is not split: {vertical:?}"
    );
    let text_x: f64 = svg
        .split("<text ")
        .nth(1)
        .unwrap()
        .split("x=\"")
        .nth(1)
        .unwrap()
        .split_once('"')
        .unwrap()
        .0
        .parse()
        .unwrap();
    let mut horizontal = horizontal;
    horizontal.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(horizontal[0].1 < text_x && text_x < horizontal[1].0);
    assert!(
        horizontal[1].0 > horizontal[0].1,
        "no number gap: {horizontal:?}"
    );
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
        None,
    );
    assert!(svg.contains("rotate(-90 "));
}
#[test]
fn ic1_c3a_extent_and_gap_stack_and_compose_clears_the_drawn_row() {
    let c = clear_white(&full("sideboard_front", "v2"));
    let mut ls = lines(&c, false);
    ls[1].spec.id = "gap".into();
    ls[1].spec.rule = Rule::Gap {
        at: 0.5,
        pick: psm_illustrate::lines::GapPick::Widest,
    };
    ls[1].spec.side = Side::Bottom;
    ls[1].spec.row = 0;
    let mut gap_ends = match &ls[0].placement {
        Placement::Placed(ends) => ends.clone(),
        Placement::Unplaced(_) => unreachable!(),
    };
    gap_ends.b.0 = gap_ends.a.0 + (gap_ends.b.0 - gap_ends.a.0) * 0.45;
    ls[1].placement = Placement::Placed(gap_ends);
    let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &ls);
    let metric = Metrics::for_drawing(c.drawing.width(), c.drawing.height());
    let svg = line_svg(
        c.drawing.width(),
        c.drawing.height(),
        margin,
        &ls,
        true,
        c.silhouette.bbox().unwrap(),
        None,
    );
    let paths = svg_paths(&svg);
    for (id, row) in [("width", 0.0), ("gap", 1.0)] {
        let (_, d, _) = paths
            .iter()
            .find(|(_, _, line_id)| line_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("missing {id}: {paths:?}"));
        let (a, _) = path_points(d);
        let expected = c.silhouette.bbox().unwrap().y1 as f64
            + margin as f64
            + metric.base
            + metric.step * row;
        assert!(
            (a.1 - expected).abs() < 0.01,
            "{id} at {}, expected {expected}",
            a.1
        );
    }
    let out = encoded(&compose(&c.drawing, &ls, ComposeOptions::default()));
    let width_layout = psm_illustrate::lines::layout(
        match &ls[0].placement {
            Placement::Placed(ends) => ends,
            _ => unreachable!(),
        },
        &ls[0].spec,
        c.silhouette.bbox().unwrap(),
        &metric,
    );
    let sx = out.width() as f64 / (c.drawing.width() + margin * 2) as f64;
    let sy = out.height() as f64 / (c.drawing.height() + margin * 2) as f64;
    let y = ((width_layout.line.0.1 + margin as f64) * sy).round() as u32;
    let x0 = ((width_layout.line.0.0 + margin as f64) * sx).round() as u32;
    let x1 = ((width_layout.line.1.0 + margin as f64) * sx).round() as u32;
    let mid = (x0 + x1) / 2;
    for x in x0..=x1 {
        if (x as i64 - mid as i64).abs() > 170 {
            assert!(
                near_colour(&out, x, y, [200, 193, 185, 255], false),
                "extent row x={x}"
            );
        }
    }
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
        let c = clear_white(&drawing(name));
        let ls = lines(&c, true);
        let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &ls);
        let selected = encoded(&compose(&c.drawing, &ls, ComposeOptions::default()));
        let normal = encoded(&compose(
            &c.drawing,
            &lines(&c, false),
            ComposeOptions::default(),
        ));
        assert!(
            normal.pixels().all(|p| p.0 != [178, 107, 57, 255]),
            "{name}: unselected highlight"
        );
        let sx = selected.width() as f64 / (c.drawing.width() + margin * 2) as f64;
        let sy = selected.height() as f64 / (c.drawing.height() + margin * 2) as f64;
        let metric = Metrics::for_drawing(c.drawing.width(), c.drawing.height());
        let bbox = c.silhouette.bbox().unwrap();
        let width_ends = match &ls[0].placement {
            Placement::Placed(ends) => ends,
            _ => panic!("{name}: width unplaced"),
        };
        let width_layout = psm_illustrate::lines::layout(width_ends, &ls[0].spec, bbox, &metric);
        for end in [width_layout.line.0, width_layout.line.1] {
            let cx = ((end.0 + margin as f64) * sx).round() as i32;
            let cy = ((end.1 + margin as f64) * sy).round() as i32;
            let radius = ((metric.tick + 2.0) * sx.max(sy)).ceil() as i32;
            let highlighted = (-radius..=radius)
                .flat_map(|dy| (-radius..=radius).map(move |dx| (cx + dx, cy + dy)))
                .filter(|(x, y)| {
                    *x >= 0
                        && *y >= 0
                        && (*x as u32) < selected.width()
                        && (*y as u32) < selected.height()
                })
                .filter(|(x, y)| selected.get_pixel(*x as u32, *y as u32).0 == [178, 107, 57, 255])
                .count();
            assert!(
                highlighted >= 6,
                "{name}: endpoint at {end:?} has {highlighted} highlight pixels"
            );
        }
        let lx = ((width_layout.label_at.0 + margin as f64) * sx).round() as i32;
        let ly = ((width_layout.label_at.1 + margin as f64) * sy).round() as i32;
        let rx = (metric.font * 2.0 * sx).ceil() as i32;
        let ry = (metric.font * sy).ceil() as i32;
        let number = (-ry..=ry)
            .flat_map(|dy| (-rx..=rx).map(move |dx| (lx + dx, ly + dy)))
            .filter(|(x, y)| {
                *x >= 0
                    && *y >= 0
                    && (*x as u32) < selected.width()
                    && (*y as u32) < selected.height()
            })
            .filter(|(x, y)| selected.get_pixel(*x as u32, *y as u32).0 == [178, 107, 57, 255])
            .count();
        assert!(
            number >= 30,
            "{name}: highlighted number has {number} pixels"
        );

        let (x0, x1, y, rx, top) = line_geometry(&selected, name);
        let mid = (x0 + x1) / 2;
        for x in x0..=x1 {
            if (x as i64 - mid as i64).abs() > 170 {
                assert!(
                    near_colour(&selected, x, y, [178, 107, 57, 255], false),
                    "{name}: width x={x}"
                );
            }
        }
        let sy = selected.height() as f64 / (c.drawing.height() + margin * 2) as f64;
        let right_end = ((bbox.y1 + margin) as f64 * sy).floor() as u32;
        let right_mid = (top + right_end) / 2;
        for yy in top..=right_end {
            if (yy as i64 - right_mid as i64).abs() > 180 {
                assert!(
                    near_colour(&selected, rx, yy, [200, 193, 185, 255], true),
                    "{name}: right y={yy}"
                );
            }
        }
    }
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
            beside: false,
            moved: false,
            row,
            direction: Direction::Straight,
            flip: false,
            placement: psm_illustrate::lines::LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        };
        ls.push(DrawnLine {
            placement: place(&c.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some("120 cm".into()),
            highlight: false,
            group: None,
            total: false,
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
