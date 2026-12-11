//! CR40 (book `08D` §24, master_plan_corrections.md §5 XG): where lines cross, the guide line is
//! cut. Every expected coordinate is derived from `Metrics::for_drawing(400, 300)` (font 16,
//! base 24, step 24, tick 4, line width 1.5, so the gap is 3.75 px each side of the crossed line).
use image::{Rgba, RgbaImage};
use psm_illustrate::{
    compose::{ComposeOptions, Frame, compose},
    cross::{self, CrossingKind, LinePair, Seg, Strokes},
    layer::{DrawnLine, LineStyle, line_svg},
    lines::{Direction, Ends, LinePlacement, LineSpec, Origin, Placement, Rule, Side, SpotRef},
    mask::{Mask, PxBox},
};

/// A coffee table: the top, two legs and a shelf, black on transparent, 400×300.
fn table() -> RgbaImage {
    RgbaImage::from_fn(400, 300, |x, y| {
        let top = (40..=359).contains(&x) && (60..=79).contains(&y);
        let legs = ((70..=89).contains(&x) || (310..=329).contains(&x)) && (80..=259).contains(&y);
        let shelf = (70..=329).contains(&x) && (200..=209).contains(&y);
        if top || legs || shelf {
            Rgba([0, 0, 0, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    })
}
fn mask() -> Mask {
    Mask::from_alpha(&table())
}
fn spots() -> Rule {
    Rule::Spots {
        a: SpotRef::Named("top".into()),
        b: SpotRef::Floor,
    }
}
fn spec(id: &str, side: Side, row: u32, placement: LinePlacement) -> LineSpec {
    LineSpec {
        id: id.into(),
        rule: spots(),
        side,
        beside: false,
        moved: false,
        row,
        direction: Direction::Straight,
        flip: false,
        placement,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    }
}
fn line(
    id: &str,
    side: Side,
    row: u32,
    a: (f64, f64),
    b: (f64, f64),
    label: Option<&str>,
) -> DrawnLine {
    DrawnLine {
        spec: spec(id, side, row, LinePlacement::Outside),
        placement: Placement::Placed(Ends {
            a,
            b,
            origin: Origin::Human,
        }),
        label: label.map(str::to_owned),
        highlight: false,
        group: None,
        total: false,
    }
}
fn across(id: &str, a: (f64, f64), b: (f64, f64)) -> DrawnLine {
    DrawnLine {
        spec: spec(id, Side::Bottom, 0, LinePlacement::Across),
        ..line(id, Side::Bottom, 0, a, b, None)
    }
}
fn grouped(mut l: DrawnLine) -> DrawnLine {
    l.group = Some(l.spec.id.clone());
    l
}
#[allow(non_snake_case)]
fn W() -> DrawnLine {
    line(
        "width",
        Side::Bottom,
        0,
        (40.0, 79.0),
        (359.0, 79.0),
        Some("120 cm"),
    )
}
#[allow(non_snake_case)]
fn S() -> DrawnLine {
    line(
        "shelf",
        Side::Right,
        0,
        (329.0, 200.0),
        (329.0, 259.0),
        Some("40 cm"),
    )
}
#[allow(non_snake_case)]
fn A() -> DrawnLine {
    line("a", Side::Bottom, 0, (100.0, 100.0), (300.0, 100.0), None)
}
#[allow(non_snake_case)]
fn B() -> DrawnLine {
    line("b", Side::Right, 0, (200.0, 200.0), (200.0, 240.0), None)
}
#[allow(non_snake_case)]
fn G() -> DrawnLine {
    line(
        "gap",
        Side::Bottom,
        1,
        (90.0, 259.0),
        (310.0, 259.0),
        Some("50 cm"),
    )
}
#[allow(non_snake_case)]
fn D() -> DrawnLine {
    line(
        "drop",
        Side::Bottom,
        1,
        (200.0, 259.0),
        (365.0, 259.0),
        None,
    )
}
fn r(id: &str, a: f64, b: f64) -> DrawnLine {
    line(id, Side::Right, 0, (329.0, a), (329.0, b), None)
}
const OUTLINE: PxBox = PxBox {
    x0: 40,
    y0: 60,
    x1: 359,
    y1: 259,
};
fn strokes(lines: &[DrawnLine]) -> Strokes {
    let m = mask();
    cross::strokes(400, 300, lines, true, m.bbox().unwrap(), Some(&m))
}
fn strokes_unmasked(lines: &[DrawnLine]) -> Strokes {
    cross::strokes(400, 300, lines, true, OUTLINE, None)
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}
#[track_caller]
fn segs(actual: &[Seg], expected: &[Seg]) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "{actual:?} against {expected:?}"
    );
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            close(a.0, e.0) && close(a.1, e.1),
            "{actual:?} against {expected:?}"
        );
    }
}
type Expected = (CrossingKind, (usize, usize), Option<usize>, (f64, f64));
#[track_caller]
fn crossings(s: &Strokes, expected: &[Expected]) {
    assert_eq!(s.crossings.len(), expected.len(), "{:?}", s.crossings);
    for (c, (kind, lines, cut, at)) in s.crossings.iter().zip(expected) {
        assert_eq!(
            (c.kind, c.lines, c.cut),
            (*kind, *lines, *cut),
            "{:?}",
            s.crossings
        );
        assert!(close(c.at, *at), "{:?}", s.crossings);
    }
}
fn pieces(s: &Strokes, line: usize, extension: usize) -> Vec<Seg> {
    s.lines[line].extensions[extension].pieces.clone()
}
fn whole(s: &Strokes, line: usize, extension: usize) -> Vec<Seg> {
    vec![s.lines[line].extensions[extension].whole]
}

use CrossingKind::*;

#[test]
fn cr40_c1a_the_owners_coffee_table() {
    let s = strokes(&[W(), S()]);
    crossings(
        &s,
        &[
            (ExtensionExtension, (0, 1), Some(0), (359.0, 200.0)),
            (ExtensionExtension, (0, 1), Some(0), (359.0, 259.0)),
        ],
    );
    segs(&pieces(&s, 1, 0), &[((330.0, 200.0), (384.6, 200.0))]);
    segs(&pieces(&s, 1, 1), &[((330.0, 259.0), (384.6, 259.0))]);
    segs(&pieces(&s, 0, 0), &[((40.0, 80.0), (40.0, 284.6))]);
}

#[test]
fn cr40_c1b_equal_lengths_the_later_line_yields() {
    let s = strokes_unmasked(&[A(), B()]);
    for (k, y) in [(0, 200.0), (1, 240.0)] {
        segs(
            &pieces(&s, 1, k),
            &[((201.0, y), (296.25, y)), ((303.75, y), (384.6, y))],
        );
    }
    segs(&pieces(&s, 0, 1), &whole(&s, 0, 1));
    segs(&pieces(&s, 0, 1), &[((300.0, 101.0), (300.0, 284.6))]);

    let s = strokes_unmasked(&[B(), A()]);
    segs(
        &pieces(&s, 1, 1),
        &[
            ((300.0, 101.0), (300.0, 196.25)),
            ((300.0, 203.75), (300.0, 236.25)),
            ((300.0, 243.75), (300.0, 284.6)),
        ],
    );
    for k in 0..2 {
        segs(&pieces(&s, 0, k), &whole(&s, 0, k));
    }
}

#[test]
fn cr40_c1c_an_extension_yields_to_a_dimension_line() {
    let s = strokes(&[W(), G()]);
    crossings(
        &s,
        &[
            (ExtensionDimension, (0, 1), Some(1), (90.0, 283.0)),
            (ExtensionDimension, (0, 1), Some(1), (310.0, 283.0)),
        ],
    );
    for (k, x) in [(0, 90.0), (1, 310.0)] {
        segs(
            &pieces(&s, 1, k),
            &[((x, 260.0), (x, 279.25)), ((x, 286.75), (x, 308.6))],
        );
    }
    for k in 0..2 {
        segs(&pieces(&s, 0, k), &whole(&s, 0, k));
    }
}

#[test]
fn cr40_c1d_an_extension_yields_to_a_number() {
    let s = strokes(&[W(), D()]);
    crossings(&s, &[(ExtensionNumber, (0, 1), Some(1), (200.0, 283.0))]);
    segs(
        &pieces(&s, 1, 0),
        &[
            ((200.0, 260.0), (200.0, 271.2)),
            ((200.0, 294.8), (200.0, 308.6)),
        ],
    );
    segs(&pieces(&s, 1, 1), &[((365.0, 260.0), (365.0, 308.6))]);
    segs(
        &s.lines[0].dimension,
        &[
            ((40.0, 283.0), (159.9, 283.0)),
            ((239.1, 283.0), (359.0, 283.0)),
        ],
    );
    let number = s.lines[0].number.unwrap();
    assert!(close(number.centre, (199.5, 283.0)) && close(number.half, (42.72, 8.8)));
}

#[test]
fn cr40_c1e_two_dimension_lines_nothing_cut() {
    let p = across("p", (100.0, 150.0), (300.0, 150.0));
    let q = across("q", (200.0, 100.0), (200.0, 250.0));
    let s = strokes(&[p, q]);
    crossings(&s, &[(DimensionDimension, (0, 1), None, (200.0, 150.0))]);
    segs(&s.lines[0].dimension, &[((100.0, 150.0), (300.0, 150.0))]);
    segs(&s.lines[1].dimension, &[((200.0, 100.0), (200.0, 250.0))]);
    assert!(s.lines.iter().all(|l| l.extensions.is_empty()));
}

#[test]
fn cr40_c2a_one_line_never_crosses_itself() {
    let p1 = grouped(line(
        "p",
        Side::Bottom,
        0,
        (40.0, 259.0),
        (200.0, 259.0),
        None,
    ));
    let p2 = grouped(line(
        "p",
        Side::Bottom,
        0,
        (150.0, 259.0),
        (359.0, 259.0),
        None,
    ));
    let s = strokes(&[p1.clone(), p2]);
    assert!(s.crossings.is_empty(), "{:?}", s.crossings);
    for l in &s.lines {
        for e in &l.extensions {
            segs(&e.pieces, &[e.whole]);
        }
    }
    let q = line("q", Side::Bottom, 0, (150.0, 259.0), (359.0, 259.0), None);
    let s = strokes(&[p1, q]);
    // XG2 (f): E's stroke order — p's right extension (x 200) before q's left one (x 150).
    crossings(
        &s,
        &[
            (ExtensionDimension, (0, 1), Some(0), (200.0, 283.0)),
            (ExtensionDimension, (0, 1), Some(1), (150.0, 283.0)),
        ],
    );
}

#[test]
fn cr40_c2b_near_parallel_strokes_do_not_cross() {
    let w = DrawnLine { label: None, ..W() };
    let s = strokes(&[w.clone(), across("k", (355.0, 100.0), (363.0, 200.0))]);
    assert!(s.crossings.is_empty(), "{:?}", s.crossings);
    segs(&pieces(&s, 0, 1), &[((359.0, 80.0), (359.0, 284.6))]);

    let s = strokes(&[w, across("k", (355.0, 100.0), (375.0, 200.0))]);
    crossings(&s, &[(ExtensionDimension, (0, 1), Some(0), (359.0, 120.0))]);
    segs(
        &pieces(&s, 0, 1),
        &[
            ((359.0, 80.0), (359.0, 100.879)),
            ((359.0, 139.121), (359.0, 284.6)),
        ],
    );
}

#[test]
fn cr40_c2c_a_shared_guide_is_not_a_crossing() {
    let sum = || {
        let mut l = line("sum", Side::Bottom, 1, (40.0, 259.0), (359.0, 259.0), None);
        l.spec.rule = Rule::Extent;
        l.placement = Placement::Placed(Ends {
            a: (40.0, 259.0),
            b: (359.0, 259.0),
            origin: Origin::Rule,
        });
        l
    };
    let segment =
        |a: f64, b: f64| grouped(line("ext", Side::Bottom, 0, (a, 259.0), (b, 259.0), None));
    let s = strokes(&[segment(40.0, 120.0), segment(280.0, 359.0), sum()]);
    assert!(s.crossings.is_empty(), "{:?}", s.crossings);
    segs(&pieces(&s, 2, 0), &[((40.0, 260.0), (40.0, 308.6))]);
    segs(&pieces(&s, 2, 1), &[((359.0, 260.0), (359.0, 308.6))]);

    let s = strokes(&[segment(20.0, 120.0), segment(280.0, 359.0), sum()]);
    crossings(&s, &[(ExtensionDimension, (0, 2), Some(2), (40.0, 283.0))]);
    segs(
        &pieces(&s, 2, 0),
        &[
            ((40.0, 260.0), (40.0, 279.25)),
            ((40.0, 286.75), (40.0, 308.6)),
        ],
    );
    segs(&pieces(&s, 2, 1), &[((359.0, 260.0), (359.0, 308.6))]);
}

#[test]
fn cr40_c3a_the_gaps_exact_size() {
    let s = strokes(&[W(), S()]);
    segs(
        &pieces(&s, 0, 1),
        &[
            ((359.0, 80.0), (359.0, 196.25)),
            ((359.0, 203.75), (359.0, 255.25)),
            ((359.0, 262.75), (359.0, 284.6)),
        ],
    );
    segs(&whole(&s, 0, 1), &[((359.0, 80.0), (359.0, 284.6))]);
}

#[test]
fn cr40_c3b_a_stub_at_the_start_is_dropped() {
    let s = strokes(&[W(), r("r", 87.75, 259.0)]);
    segs(
        &pieces(&s, 0, 1),
        &[
            ((359.0, 91.5), (359.0, 255.25)),
            ((359.0, 262.75), (359.0, 284.6)),
        ],
    );
}

#[test]
fn cr40_c3c_two_close_gaps_merge() {
    let s = strokes(&[W(), r("r", 150.0, 158.0)]);
    segs(
        &pieces(&s, 0, 1),
        &[
            ((359.0, 80.0), (359.0, 146.25)),
            ((359.0, 161.75), (359.0, 284.6)),
        ],
    );
}

#[test]
fn cr40_c3d_the_piece_at_the_line_is_kept() {
    let s = strokes(&[W(), r("r", 60.0, 275.0)]);
    segs(
        &pieces(&s, 0, 1),
        &[
            ((359.0, 80.0), (359.0, 271.25)),
            ((359.0, 278.75), (359.0, 284.6)),
        ],
    );
}

#[test]
fn cr40_c4a_no_crossing_todays_strokes() {
    for s in [strokes(&[W()]), strokes_unmasked(&[W()])] {
        assert!(s.crossings.is_empty());
        segs(&whole(&s, 0, 0), &[((40.0, 80.0), (40.0, 284.6))]);
        segs(&whole(&s, 0, 1), &[((359.0, 80.0), (359.0, 284.6))]);
        for k in 0..2 {
            assert_eq!(pieces(&s, 0, k), whole(&s, 0, k));
        }
    }
}

fn svg_paths(svg: &str) -> Vec<(String, Seg)> {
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
            let d = attr("d")?;
            let values: Vec<f64> = d
                .split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
                .filter(|value| !value.is_empty())
                .map(|value| value.parse().unwrap())
                .collect();
            assert_eq!(values.len(), 4, "expected one straight path: {d}");
            Some((
                attr("stroke")?,
                ((values[0], values[1]), (values[2], values[3])),
            ))
        })
        .collect()
}

#[test]
fn cr40_c4b_the_svg_draws_the_pieces() {
    let m = mask();
    let svg = line_svg(400, 300, 64, &[W(), S()], true, m.bbox().unwrap(), Some(&m));
    let paths = svg_paths(&svg);
    let lines: Vec<_> = paths
        .iter()
        .filter(|(stroke, _)| stroke == LineStyle::LINE)
        .map(|(_, p)| *p)
        .collect();
    let at_423: Vec<Seg> = lines
        .iter()
        .copied()
        .filter(|(a, b)| (a.0 - 423.0).abs() < 1e-3 && (b.0 - 423.0).abs() < 1e-3)
        .collect();
    segs(
        &at_423,
        &[
            ((423.0, 144.0), (423.0, 260.25)),
            ((423.0, 267.75), (423.0, 319.25)),
            ((423.0, 326.75), (423.0, 348.6)),
        ],
    );
    for y in [264.0, 323.0] {
        let guide: Vec<Seg> = lines
            .iter()
            .copied()
            .filter(|(a, b)| (a.1 - y).abs() < 1e-3 && (b.1 - y).abs() < 1e-3)
            .collect();
        segs(&guide, &[((394.0, y), (448.6, y))]);
    }
}

#[test]
fn cr40_c4c_the_picture_has_the_gap_and_no_mark() {
    let out = compose(
        &table(),
        &[W(), S()],
        ComposeOptions {
            numbers: true,
            max_edge: 528,
            frame: Frame::AsDrawn,
        },
    );
    assert_eq!(out.dimensions(), (528, 428));
    let line = Rgba([200, 193, 185, 255]);
    assert_eq!(*out.get_pixel(423, 214), line);
    assert_ne!(*out.get_pixel(423, 261), line);
    assert_eq!(*out.get_pixel(423, 264), line);
}

fn pair(first: &str, second: &str, side: Option<Side>) -> LinePair {
    LinePair {
        first: first.into(),
        second: second.into(),
        side,
    }
}

#[test]
fn cr40_c6a_the_owners_pair_a_side() {
    let m = mask();
    let pairs = cross::pairs(400, 300, &[W(), S()], true, m.bbox().unwrap(), Some(&m));
    assert_eq!(pairs, [pair("width", "shelf", Some(Side::Top))]);
}

#[test]
fn cr40_c6b_no_shorter_side_no_side() {
    let pairs = cross::pairs(400, 300, &[A(), B()], true, OUTLINE, None);
    assert_eq!(pairs, [pair("b", "a", None)]);
}

#[test]
fn cr40_c6c_dimension_lines_only() {
    let p = across("p", (100.0, 150.0), (300.0, 150.0));
    let q = across("q", (200.0, 100.0), (200.0, 250.0));
    let m = mask();
    let pairs = cross::pairs(400, 300, &[p, q], true, m.bbox().unwrap(), Some(&m));
    assert_eq!(pairs, [pair("p", "q", None)]);
}
