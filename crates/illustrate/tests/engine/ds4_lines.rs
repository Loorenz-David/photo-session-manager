//! DS4 (book 08D MC-DI9, §24, §32 points 8 and 9): lines and numbers on the sheet at fixed
//! sizes and rows; numbers that never touch the piece or each other; crossings cut on the final
//! positions. Every silhouette is drawn by the test (master plan sheet §3).
use image::{Rgba, RgbaImage};
use psm_illustrate::{
    frame::DrawingFrame,
    layer::{DrawnLine, FONT_MEDIUM, FONT_REGULAR},
    lines::{Direction, Ends, LinePlacement, LineSpec, Origin, Placement, Rule, Side, SpotRef},
    mask::PxBox,
    palette::WOOD,
    sheet::{
        Fit, Position,
        fit::place_piece,
        lines::{SheetLayout, SheetLine, draw_sheet, lay_out, sheet_rows, sheet_svg},
        text::number_box,
    },
};
use resvg::usvg;

const TEXT: [u8; 4] = [92, 85, 80, 255];
const HALO: [u8; 4] = [255, 255, 255, 255];

/// A 1600 × 1600 sheet whose piece is every pixel `solid` answers yes for, and the fit of the
/// box `(x0, y0, w, h)`.
fn sheet(solid: impl Fn(u32, u32) -> bool, b: (i64, i64, u32, u32)) -> (RgbaImage, Fit) {
    let img = RgbaImage::from_fn(1600, 1600, |x, y| {
        if solid(x, y) {
            Rgba([WOOD[0], WOOD[1], WOOD[2], 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    });
    let fit = Fit {
        x0: b.0,
        y0: b.1,
        width: b.2,
        height: b.3,
        source_box: PxBox {
            x0: 0,
            y0: 0,
            x1: b.2 - 1,
            y1: b.3 - 1,
        },
        factor_x: 1.0,
        factor_y: 1.0,
    };
    (img, fit)
}

/// A solid block filling the box.
fn block(b: (i64, i64, u32, u32)) -> (RgbaImage, Fit) {
    let (x0, y0) = (b.0 as u32, b.1 as u32);
    sheet(
        move |x, y| x >= x0 && x < x0 + b.2 && y >= y0 && y < y0 + b.3,
        b,
    )
}

fn spec(id: &str, rule: Rule, side: Side, row: u32) -> LineSpec {
    LineSpec {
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
    }
}

fn drawn(spec: LineSpec, a: (f64, f64), b: (f64, f64), origin: Origin, label: &str) -> DrawnLine {
    DrawnLine {
        spec,
        placement: Placement::Placed(Ends { a, b, origin }),
        label: Some(label.into()),
        highlight: false,
        group: None,
        total: false,
    }
}

/// An `extent` line placed by its rule (its ends come from the box).
fn extent(id: &str, side: Side, row: u32, label: &str) -> DrawnLine {
    drawn(
        spec(id, Rule::Extent, side, row),
        (0.0, 0.0),
        (0.0, 0.0),
        Origin::Rule,
        label,
    )
}

/// A line placed by the model between two points (an `example` line Outside).
fn example(id: &str, side: Side, row: u32, a: (f64, f64), b: (f64, f64), label: &str) -> DrawnLine {
    drawn(
        spec(id, Rule::Example, side, row),
        a,
        b,
        Origin::Model,
        label,
    )
}

/// An Across line between two spots.
fn across(id: &str, a: (f64, f64), b: (f64, f64), label: &str) -> DrawnLine {
    let mut s = spec(
        id,
        Rule::Spots {
            a: SpotRef::Named("a".into()),
            b: SpotRef::Named("b".into()),
        },
        Side::Bottom,
        0,
    );
    s.placement = LinePlacement::Across;
    drawn(s, a, b, Origin::Model, label)
}

fn near(a: (f64, f64), b: (f64, f64)) {
    assert!(
        (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6,
        "{a:?} is not {b:?}"
    );
}

fn number(l: &SheetLine) -> &psm_illustrate::sheet::lines::SheetNumber {
    l.number.as_ref().expect("a number")
}

/// The usvg options of the engine: the two bundled Inter faces only.
fn fonts() -> usvg::Options<'static> {
    let mut options = usvg::Options::default();
    options.fontdb_mut().load_font_data(FONT_REGULAR.to_vec());
    options.fontdb_mut().load_font_data(FONT_MEDIUM.to_vec());
    options
}

fn texts(group: &usvg::Group, out: &mut Vec<usvg::Text>) {
    for node in group.children() {
        match node {
            usvg::Node::Text(t) => out.push((**t).clone()),
            usvg::Node::Group(g) => texts(g, out),
            _ => {}
        }
    }
}

/// The vertical extent of the number's own colour on a drawn sheet.
fn digit_height(img: &RgbaImage) -> u32 {
    let ys: Vec<u32> = img
        .enumerate_pixels()
        .filter(|(_, _, p)| p.0 == TEXT)
        .map(|(_, y, _)| y)
        .collect();
    ys.iter().max().unwrap() - ys.iter().min().unwrap() + 1
}

#[test]
fn ds4_c1_numbers_and_lines_one_size_on_every_piece() {
    // The sideboard's front and side at its group's scale: 1020 and 287 px wide (master plan
    // sheet §4.6). The piece is a block drawing placed exactly as the sheet places it.
    let mut drawing = RgbaImage::new(200, 120);
    for y in 10..110 {
        for x in 10..190 {
            drawing.put_pixel(x, y, Rgba([WOOD[0], WOOD[1], WOOD[2], 255]));
        }
    }
    let s0 = 1020.0 / 160.0;
    let mut heights = Vec::new();
    for (size, label, width) in [
        ((160.0, 71.0), "160 cm", 1020),
        ((45.0, 71.0), "45 cm", 287),
    ] {
        let (piece, fit) = place_piece(
            &drawing,
            &DrawingFrame::identity(),
            Some(size),
            s0,
            Position::Standing,
        )
        .unwrap();
        assert_eq!(fit.width, width);
        let layout = lay_out(
            &piece,
            &fit,
            Position::Standing,
            &[extent("w", Side::Bottom, 0, label)],
        );
        let svg = sheet_svg(&layout);
        let doc = usvg::roxmltree::Document::parse(&svg).unwrap();
        let text_nodes: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("text"))
            .collect();
        assert_eq!(text_nodes.len(), 1);
        for t in &text_nodes {
            assert_eq!(t.attribute("font-size"), Some("68"));
            assert_eq!(t.attribute("font-weight"), Some("500"));
            assert_eq!(t.attribute("font-family"), Some("Inter"));
        }
        let paths: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("path"))
            .collect();
        assert!(!paths.is_empty());
        for p in &paths {
            assert_eq!(p.attribute("stroke-width"), Some("4"));
        }
        // The glyphs the renderer shapes come from Inter Medium, not Regular.
        let tree = usvg::Tree::from_str(&svg, &fonts()).unwrap();
        let mut found = Vec::new();
        texts(tree.root(), &mut found);
        let glyphs: Vec<_> = found
            .iter()
            .flat_map(|t| t.layouted())
            .flat_map(|span| &span.positioned_glyphs)
            .collect();
        assert!(!glyphs.is_empty());
        for g in glyphs {
            let face = tree.fontdb().face(g.font).unwrap();
            assert_eq!(face.post_script_name, "Inter-Medium");
            assert_eq!(face.weight.0, 500);
        }
        heights.push(digit_height(&draw_sheet(&piece, &layout)));
    }
    // The drawn digits have the same height on both pieces.
    assert_eq!(heights[0], heights[1], "digit heights {heights:?}");
}

/// A standing box 600 × 400 at (500, 960).
const STANDING: (i64, i64, u32, u32) = (500, 960, 600, 400);

#[test]
fn ds4_c2_rows_at_fixed_distances_distance_ignored() {
    let (piece, fit) = block(STANDING);
    let mut r0 = extent("r0", Side::Right, 0, "71 cm");
    r0.spec.distance = 0.4;
    let mut r3 = example(
        "r3",
        Side::Right,
        3,
        (1080.0, 1000.0),
        (1080.0, 1300.0),
        "30 cm",
    );
    r3.spec.distance = 1.5;
    let t0 = extent("t0", Side::Top, 0, "160 cm");
    let (a, b) = ((600.0, 1100.0), (1000.0, 1000.0));
    let mut aligned = example("al", Side::Top, 1, a, b, "41 cm");
    aligned.spec.direction = Direction::Aligned;
    let lines = [r0, r3, t0, aligned];

    assert_eq!(
        sheet_rows(&lines, Position::Standing),
        [
            Some((Side::Right, 0)),
            Some((Side::Right, 1)),
            Some((Side::Top, 0)),
            Some((Side::Top, 1)),
        ]
    );
    let layout = lay_out(&piece, &fit, Position::Standing, &lines);
    let right_edge = 500.0 + 600.0;
    // Right lines at 60 and 150 px from the box.
    near(layout.lines[0].line.unwrap().0, (right_edge + 60.0, 960.0));
    near(layout.lines[0].line.unwrap().1, (right_edge + 60.0, 1360.0));
    near(
        layout.lines[1].line.unwrap().0,
        (right_edge + 150.0, 1000.0),
    );
    near(
        layout.lines[1].line.unwrap().1,
        (right_edge + 150.0, 1300.0),
    );
    // Top: the straight line at 80 px above the box.
    near(layout.lines[2].line.unwrap().0, (500.0, 960.0 - 80.0));
    near(layout.lines[2].line.unwrap().1, (1100.0, 960.0 - 80.0));
    // The aligned line at 170 px along its normal, pointing away from the box's centre.
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = f64::hypot(dx, dy);
    let mut n = (-dy / len, dx / len);
    let centre = (800.0, 1160.0);
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    if n.0 * (mid.0 - centre.0) + n.1 * (mid.1 - centre.1) < 0.0 {
        n = (-n.0, -n.1);
    }
    near(
        layout.lines[3].line.unwrap().0,
        (a.0 + 170.0 * n.0, a.1 + 170.0 * n.1),
    );
    near(
        layout.lines[3].line.unwrap().1,
        (b.0 + 170.0 * n.0, b.1 + 170.0 * n.1),
    );
}

#[test]
fn ds4_c3_standing_bottom_one_row_from_above_more() {
    let lines = |y_bottom: f64, y_top: f64| {
        [
            extent("b1", Side::Bottom, 0, "160 cm"),
            example(
                "b2",
                Side::Bottom,
                1,
                (600.0, y_bottom),
                (900.0, y_bottom),
                "90 cm",
            ),
            example(
                "t1",
                Side::Top,
                0,
                (550.0, y_top),
                (1050.0, y_top),
                "100 cm",
            ),
        ]
    };
    // Standing: the box's bottom on the floor line (1360).
    let (piece, fit) = block(STANDING);
    let standing = lines(1360.0, 960.0);
    assert_eq!(
        sheet_rows(&standing, Position::Standing),
        [
            Some((Side::Bottom, 0)),
            Some((Side::Top, 1)),
            Some((Side::Top, 0))
        ]
    );
    let layout = lay_out(&piece, &fit, Position::Standing, &standing);
    assert_eq!(layout.lines[0].line.unwrap().0.1, 1360.0 + 80.0);
    assert_eq!(layout.lines[2].line.unwrap().0.1, 960.0 - 80.0);
    assert_eq!(layout.lines[1].line.unwrap().0.1, 960.0 - 170.0);

    // Seen from above: the box centred, both bottom lines stay below.
    let above_box = (500, 600, 600, 400);
    let (piece, fit) = block(above_box);
    let above = lines(1000.0, 600.0);
    assert_eq!(
        sheet_rows(&above, Position::FromAbove),
        [
            Some((Side::Bottom, 0)),
            Some((Side::Bottom, 1)),
            Some((Side::Top, 0))
        ]
    );
    let layout = lay_out(&piece, &fit, Position::FromAbove, &above);
    assert_eq!(layout.lines[0].line.unwrap().0.1, 1000.0 + 80.0);
    assert_eq!(layout.lines[1].line.unwrap().0.1, 1000.0 + 170.0);
    assert_eq!(layout.lines[2].line.unwrap().0.1, 600.0 - 80.0);
}

#[test]
fn ds4_c4_number_box_holds_the_drawn_number_tightly() {
    // A small piece low on the sheet, so nothing else is near the numbers.
    let small = (700, 1160, 200, 200);
    let (piece, fit) = block(small);
    let mut aligned = example(
        "a30",
        Side::Top,
        0,
        (400.0, 400.0),
        (
            400.0 + 400.0 * 30f64.to_radians().cos(),
            400.0 + 400.0 * 30f64.to_radians().sin(),
        ),
        "180",
    );
    aligned.spec.direction = Direction::Aligned;
    let cases = [
        (
            example(
                "h",
                Side::Bottom,
                0,
                (300.0, 1360.0),
                (1300.0, 1360.0),
                "180",
            ),
            0.0,
        ),
        (
            example("v", Side::Right, 0, (900.0, 300.0), (900.0, 1300.0), "180"),
            -90.0,
        ),
        (aligned, 30.0),
    ];
    for (line, angle) in cases {
        let layout: SheetLayout = lay_out(&piece, &fit, Position::Standing, &[line]);
        let n = number(&layout.lines[0]);
        assert!((n.angle - angle).abs() < 1e-9, "angle {}", n.angle);
        let b = n.extent;
        assert_eq!(b, number_box("180", n.centre, n.angle));
        let img = draw_sheet(&piece, &layout);
        // In the box's own axes: the extent of every number and halo pixel (its centre) within
        // 20 px of the box (the line's ends, far away, blend tick and line colours).
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for (x, y, p) in img.enumerate_pixels() {
            if p.0 != TEXT && p.0 != HALO {
                continue;
            }
            let l = b.local((x as f64 + 0.5, y as f64 + 0.5));
            if l.0.abs() > b.half.0 + 20.0 || l.1.abs() > b.half.1 + 20.0 {
                continue;
            }
            assert!(
                l.0.abs() <= b.half.0 && l.1.abs() <= b.half.1,
                "pixel ({x}, {y}) of the number at {angle}° lies outside its box"
            );
            lo = (lo.0.min(l.0), lo.1.min(l.1));
            hi = (hi.0.max(l.0), hi.1.max(l.1));
        }
        for slack in [
            lo.0 + b.half.0,
            b.half.0 - hi.0,
            lo.1 + b.half.1,
            b.half.1 - hi.1,
        ] {
            assert!(
                slack <= 2.0,
                "the box at {angle}° is {slack} px larger than the number"
            );
        }
    }
}

/// The pixels whose centres lie in an axis-aligned box `centre ± half` (the test's own reading
/// of "a box's pixels").
fn box_pixels(centre: (f64, f64), half: (f64, f64)) -> Vec<(i64, i64)> {
    let xs = ((centre.0 - half.0 - 0.5).ceil() as i64)..=((centre.0 + half.0 - 0.5).floor() as i64);
    let ys = ((centre.1 - half.1 - 0.5).ceil() as i64)..=((centre.1 + half.1 - 0.5).floor() as i64);
    ys.flat_map(|y| xs.clone().map(move |x| (x, y))).collect()
}

/// The tries along a line: 0, +1, −1, +2, −2 …
fn tries() -> impl Iterator<Item = f64> {
    std::iter::once(0.0).chain((1..2000).flat_map(|n| [n as f64, -(n as f64)]))
}

#[test]
fn ds4_c5a_parts_number_slides_to_the_first_clear_place() {
    let (piece, fit) = block(STANDING);
    let part = |a: f64, b: f64| {
        let mut l = example("parts", Side::Bottom, 0, (a, 1360.0), (b, 1360.0), "45 cm");
        l.group = Some("parts".into());
        l
    };
    let lines = [part(550.0, 700.0), part(700.0, 850.0)];
    let layout = lay_out(&piece, &fit, Position::Standing, &lines);
    let y = 1360.0 + 80.0;
    let first = number(&layout.lines[0]);
    near(first.centre, (625.0, y));
    // The second number: the smallest whole step from its middle (+ before −) at which its box
    // grown by 8 px shares no pixel with the first number's box.
    let half = number_box("45 cm", (0.0, 0.0), 0.0).half;
    let taken = box_pixels(first.centre, half);
    let k = tries()
        .find(|t| {
            let grown = box_pixels((775.0 + t, y), (half.0 + 8.0, half.1 + 8.0));
            grown.iter().all(|p| !taken.contains(p))
        })
        .unwrap();
    assert_eq!(k, 58.0, "the clear step from the boxes");
    near(number(&layout.lines[1]).centre, (775.0 + k, y));
    assert!(number(&layout.lines[1]).on_line);
}

#[test]
fn ds4_c5b_parts_too_short_number_moves_out_one_row() {
    let (piece, fit) = block(STANDING);
    let part = |a: f64, b: f64| {
        let mut l = example("parts", Side::Top, 0, (a, 960.0), (b, 960.0), "45 cm");
        l.group = Some("parts".into());
        l
    };
    let lines = [part(700.0, 745.0), part(745.0, 790.0)];
    let layout = lay_out(&piece, &fit, Position::Standing, &lines);
    near(number(&layout.lines[0]).centre, (722.5, 880.0));
    let second = number(&layout.lines[1]);
    near(second.centre, (767.5, 880.0 - 90.0));
    assert!(!second.on_line);
    // Inside the sheet, and its line keeps no gap for a number that left it.
    let (x0, y0, x1, y1) = second.extent.bounds(0.0);
    assert!(x0 >= 0.0 && y0 >= 0.0 && x1 <= 1600.0 && y1 <= 1600.0);
    assert_eq!(
        layout.lines[1].dimension,
        vec![layout.lines[1].line.unwrap()]
    );
}

/// The first `t` (1, 2, …) at which an axis-aligned box `centre(t) ± half` grown by 8 px holds
/// no solid pixel.
fn first_clear(
    solid: &dyn Fn(i64, i64) -> bool,
    centre: impl Fn(f64) -> (f64, f64),
    half: (f64, f64),
) -> f64 {
    (1..2000)
        .map(f64::from)
        .find(|t| {
            box_pixels(centre(*t), (half.0 + 8.0, half.1 + 8.0))
                .iter()
                .all(|&(x, y)| !solid(x, y))
        })
        .unwrap()
}

fn never_on_silhouette(layout: &SheetLayout, solid: &dyn Fn(i64, i64) -> bool) {
    for l in &layout.lines {
        if let Some(n) = &l.number {
            let (x0, y0, x1, y1) = n.extent.bounds(0.0);
            for y in y0.floor() as i64..=y1.ceil() as i64 {
                for x in x0.floor() as i64..=x1.ceil() as i64 {
                    if n.extent.contains((x as f64 + 0.5, y as f64 + 0.5), 0.0) {
                        assert!(!solid(x, y), "number on the silhouette at ({x}, {y})");
                    }
                }
            }
        }
    }
}

fn in_rect(x: i64, y: i64, r: (i64, i64, i64, i64)) -> bool {
    x >= r.0 && x <= r.2 && y >= r.1 && y <= r.3
}

#[test]
fn ds4_c6a_across_number_plus_before_minus() {
    // A table: a top, two legs and a post in the middle, symmetric about x = 800.
    let solid = |x: i64, y: i64| {
        in_rect(x, y, (500, 960, 1099, 1059))
            || in_rect(x, y, (500, 1060, 549, 1359))
            || in_rect(x, y, (1050, 1060, 1099, 1359))
            || in_rect(x, y, (790, 1060, 809, 1359))
    };
    let (piece, fit) = sheet(|x, y| solid(x.into(), y.into()), STANDING);
    let layout = lay_out(
        &piece,
        &fit,
        Position::Standing,
        &[across("x", (550.0, 1200.0), (1050.0, 1200.0), "45 cm")],
    );
    let half = number_box("45 cm", (0.0, 0.0), 0.0).half;
    // The same step is clear on both sides; + wins.
    let k = first_clear(&solid, |t| (800.0 + t, 1200.0), half);
    assert_eq!(k, first_clear(&solid, |t| (800.0 - t, 1200.0), half));
    near(number(&layout.lines[0]).centre, (800.0 + k, 1200.0));
    never_on_silhouette(&layout, &solid);
}

#[test]
fn ds4_c6b_floor_clearance_too_low_goes_past_the_nearer_end() {
    // A detail view centred on the sheet: a top, two legs and a shelf 40 px above its floor.
    let solid = |x: i64, y: i64| {
        in_rect(x, y, (500, 500, 1099, 599))
            || in_rect(x, y, (500, 600, 549, 1099))
            || in_rect(x, y, (1050, 600, 1099, 1099))
            || in_rect(x, y, (550, 1050, 1049, 1059))
    };
    let (piece, fit) = sheet(|x, y| solid(x.into(), y.into()), (500, 500, 600, 600));
    let layout = lay_out(
        &piece,
        &fit,
        Position::Detail,
        &[across("clear", (800.0, 1060.0), (800.0, 1100.0), "4 cm")],
    );
    let n = number(&layout.lines[0]);
    assert_eq!(n.angle, -90.0);
    // The lower end is nearer the sheet's edge (500 px against 1060): past it, downwards.
    let along = number_box("4 cm", (0.0, 0.0), 0.0).half;
    let half = (along.1, along.0);
    let t = first_clear(&solid, |t| (800.0, 1100.0 + t), half);
    near(n.centre, (800.0, 1100.0 + t));
    assert!(!n.on_line);
    never_on_silhouette(&layout, &solid);
}

#[test]
fn ds4_c6c_opening_narrower_than_its_number_goes_past_an_end() {
    // A top, two legs and a divider: the opening on the right is 150 px wide.
    let solid = |x: i64, y: i64| {
        in_rect(x, y, (500, 960, 1099, 1059))
            || in_rect(x, y, (500, 1060, 549, 1359))
            || in_rect(x, y, (1050, 1060, 1099, 1359))
            || in_rect(x, y, (880, 1060, 899, 1359))
    };
    let (piece, fit) = sheet(|x, y| solid(x.into(), y.into()), STANDING);
    let layout = lay_out(
        &piece,
        &fit,
        Position::Standing,
        &[across("open", (900.0, 1250.0), (1050.0, 1250.0), "45 cm")],
    );
    // The right end is nearer the sheet's edge (550 px against 900): past it, over the leg.
    let half = number_box("45 cm", (0.0, 0.0), 0.0).half;
    let t = first_clear(&solid, |t| (1050.0 + t, 1250.0), half);
    near(number(&layout.lines[0]).centre, (1050.0 + t, 1250.0));
    never_on_silhouette(&layout, &solid);
}

#[test]
fn ds4_c6d_first_end_outside_the_safe_area_uses_the_other_end() {
    // A wide piece (box 1200 px from x = 200): the opening between the divider and the right
    // leg is 180 px wide.
    let solid = |x: i64, y: i64| {
        in_rect(x, y, (200, 960, 1399, 1059))
            || in_rect(x, y, (200, 1060, 249, 1359))
            || in_rect(x, y, (1350, 1060, 1399, 1359))
            || in_rect(x, y, (1150, 1060, 1169, 1359))
    };
    let (piece, fit) = sheet(|x, y| solid(x.into(), y.into()), (200, 960, 1200, 400));
    let layout = lay_out(
        &piece,
        &fit,
        Position::Standing,
        &[across("open", (1170.0, 1250.0), (1350.0, 1250.0), "45 cm")],
    );
    let half = number_box("45 cm", (0.0, 0.0), 0.0).half;
    // Past the right end (the nearer one) the number would leave the safe area…
    let right = first_clear(&solid, |t| (1350.0 + t, 1250.0), half);
    assert!(1350.0 + right + half.0 > 1500.0);
    // …so it goes past the left end, over the divider.
    let left = first_clear(&solid, |t| (1170.0 - t, 1250.0), half);
    near(number(&layout.lines[0]).centre, (1170.0 - left, 1250.0));
    never_on_silhouette(&layout, &solid);
}

#[test]
fn ds4_c7_crossings_cut_on_the_final_number_positions() {
    // Seen from above: a block 400 × 400 centred. A parts line under it whose second number has
    // to move one row out, and a right line whose lower end lies level with that row.
    let (piece, fit) = block((600, 600, 400, 400));
    let part = |a: f64, b: f64| {
        let mut l = example("parts", Side::Bottom, 0, (a, 1000.0), (b, 1000.0), "4 cm");
        l.group = Some("parts".into());
        l
    };
    let lines = [
        part(880.0, 920.0),
        part(920.0, 960.0),
        example(
            "q",
            Side::Right,
            0,
            (980.0, 700.0),
            (980.0, 1170.0),
            "45 cm",
        ),
    ];
    let layout = lay_out(&piece, &fit, Position::FromAbove, &lines);
    let moved = number(&layout.lines[1]);
    near(moved.centre, (940.0, 1080.0 + 90.0));

    // No extension piece enters another line's number box grown by 2 × the line weight.
    for (i, l) in layout.lines.iter().enumerate() {
        for (j, other) in layout.lines.iter().enumerate() {
            let Some(n) = &other.number else { continue };
            if i == j || l.id == other.id {
                continue;
            }
            for piece in l.extensions.iter().flat_map(|e| &e.pieces) {
                for k in 1..100 {
                    let t = f64::from(k) / 100.0;
                    let p = (
                        piece.0.0 + (piece.1.0 - piece.0.0) * t,
                        piece.0.1 + (piece.1.1 - piece.0.1) * t,
                    );
                    let local = n.extent.local(p);
                    assert!(
                        local.0.abs() >= n.extent.half.0 + 8.0 - 1e-6
                            || local.1.abs() >= n.extent.half.1 + 8.0 - 1e-6,
                        "line {} enters the number of line {} at {p:?}",
                        l.id,
                        other.id
                    );
                }
            }
        }
    }
    // The cut follows the moved number: the right line's lower guide line starts again at the
    // far edge of that number's grown box.
    let lower = layout.lines[2]
        .extensions
        .iter()
        .find(|e| (e.whole.0.1 - 1170.0).abs() < 1e-9)
        .unwrap();
    assert_eq!(lower.pieces.len(), 1);
    near(
        lower.pieces[0].0,
        (940.0 + moved.extent.half.0 + 8.0, 1170.0),
    );
    near(lower.pieces[0].1, lower.whole.1);
}
