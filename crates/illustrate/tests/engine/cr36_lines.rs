use image::{Rgba, RgbaImage};
use psm_illustrate::{
    compose::{ComposeOptions, Frame, compose},
    layer::{DrawnLine, Metrics, canvas_margin, line_svg, stacked_rows},
    lines::{
        Direction, Ends, GapPick, LinePlacement, LineSpec, Origin, Placement, Rule, Side, SpotRef,
        drawn_layout, layout, place,
    },
    mask::Mask,
    spots::SpotMap,
};
fn table() -> Mask {
    let mut m = Mask::new(200, 200);
    for y in 40..=189 {
        for x in 20..=179 {
            if (y <= 59 && (30..=169).contains(&x))
                || (y >= 60 && ((20..=34).contains(&x) || (165..=179).contains(&x)))
            {
                m.set(x, y, true);
            }
        }
    }
    m
}
fn front(centre: bool) -> Mask {
    let mut m = Mask::new(200, 200);
    for y in 40..=189 {
        for x in 20..=179 {
            if (y <= 59)
                || (y >= 60
                    && (x <= 34 - (y - 60) / 10
                        || x >= 165 + (y - 60) / 10
                        || (centre && (95..=104).contains(&x))))
            {
                m.set(x, y, true);
            }
        }
    }
    m
}
fn spec(rule: Rule, side: Side, placement: LinePlacement) -> LineSpec {
    LineSpec {
        id: "line".into(),
        rule,
        side,
        beside: false,
        moved: false,
        row: 0,
        direction: Direction::Straight,
        flip: false,
        placement,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    }
}
fn gap() -> Rule {
    Rule::Gap {
        at: 0.1,
        pick: GapPick::Outermost,
    }
}
fn spots() -> Rule {
    Rule::Spots {
        a: SpotRef::Named("top".into()),
        b: SpotRef::Floor,
    }
}
fn ends(a: (f64, f64), b: (f64, f64), origin: Origin) -> Ends {
    Ends { a, b, origin }
}
fn measured(m: &Mask, s: &LineSpec) -> Ends {
    match place(m, s, &SpotMap::new(), None) {
        Placement::Placed(e) => e,
        p => panic!("{p:?}"),
    }
}
fn dl(m: &Mask, s: &LineSpec, e: &Ends) -> psm_illustrate::lines::DrawnLayout {
    drawn_layout(
        e,
        s,
        m.bbox().unwrap(),
        &Metrics::for_drawing(200, 200),
        Some(m),
    )
}
fn line(m: &Mask, s: LineSpec, e: Ends) -> DrawnLine {
    let _ = m;
    DrawnLine {
        spec: s,
        placement: Placement::Placed(e),
        label: Some("62.5 cm".into()),
        highlight: false,
        group: None,
        total: false,
    }
}
fn image(m: &Mask) -> RgbaImage {
    RgbaImage::from_fn(200, 200, |x, y| {
        if m.get(x, y) {
            Rgba([59, 52, 48, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    })
}
fn output(m: &Mask, lines: &[DrawnLine]) -> RgbaImage {
    compose(
        &image(m),
        lines,
        ComposeOptions {
            numbers: false,
            max_edge: 264,
            frame: Frame::AsDrawn,
        },
    )
}
fn approx(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}")
}
fn pair(a: (f64, f64), b: (f64, f64)) {
    approx(a.0, b.0);
    approx(a.1, b.1)
}
fn segment(a: ((f64, f64), (f64, f64)), b: ((f64, f64), (f64, f64))) {
    pair(a.0, b.0);
    pair(a.1, b.1)
}
#[test]
fn cr36_c1a_inside_outline() {
    let m = table();
    let s = spec(spots(), Side::Right, LinePlacement::Outside);
    let e = ends((100., 59.), (100., 189.), Origin::Rule);
    let d = dl(&m, &s, &e);
    segment(d.line, ((191., 59.), (191., 189.)));
    assert_eq!(d.extensions.len(), 2);
    segment(d.extensions[0], ((169.5, 59.), (191., 59.)));
    segment(d.extensions[1], ((179.5, 189.), (191., 189.)));
}
#[test]
fn cr36_c1b_outside_outline() {
    let m = table();
    let s = spec(Rule::Extent, Side::Top, LinePlacement::Outside);
    let e = ends((20., 40.), (179., 40.), Origin::Rule);
    let d = dl(&m, &s, &e);
    segment(d.line, ((20., 28.), (179., 28.)));
    segment(d.extensions[0], ((20., 39.5), (20., 28.)));
    segment(d.extensions[1], ((179., 39.5), (179., 28.)));
}
#[test]
fn cr36_c1c_edge() {
    let m = table();
    let s = spec(Rule::Extent, Side::Bottom, LinePlacement::Outside);
    let e = ends((20., 189.), (179., 189.), Origin::Rule);
    let d = dl(&m, &s, &e);
    segment(d.extensions[0], ((20., 189.5), (20., 201.)));
    segment(d.extensions[1], ((179., 189.5), (179., 201.)));
}
#[test]
fn cr36_c1d_measured_ends_stay() {
    let m = table();
    for (s, e) in [
        (
            spec(spots(), Side::Right, LinePlacement::Outside),
            ends((100., 59.), (100., 189.), Origin::Rule),
        ),
        (
            spec(Rule::Extent, Side::Top, LinePlacement::Outside),
            ends((20., 40.), (179., 40.), Origin::Rule),
        ),
        (
            spec(Rule::Extent, Side::Bottom, LinePlacement::Outside),
            ends((20., 189.), (179., 189.), Origin::Rule),
        ),
    ] {
        let old = layout(&e, &s, m.bbox().unwrap(), &Metrics::for_drawing(200, 200));
        let new = dl(&m, &s, &e);
        assert_eq!(new.line, old.line);
        assert_eq!(new.label_at, old.label_at);
        assert_eq!(new.label_deg, old.label_deg);
        let no_mask = drawn_layout(
            &e,
            &s,
            m.bbox().unwrap(),
            &Metrics::for_drawing(200, 200),
            None,
        );
        assert_eq!(no_mask.line, old.line);
        assert_eq!(no_mask.extensions, old.extensions);
    }
}
#[test]
fn cr36_c2a_across_gap_middle() {
    let m = front(false);
    let s = spec(gap(), Side::Bottom, LinePlacement::Across);
    let e = measured(&m, &s);
    pair(e.a, (24., 174.));
    pair(e.b, (175., 174.));
    let d = dl(&m, &s, &e);
    segment(d.line, ((29., 125.), (170., 125.)));
    assert!(d.extensions.is_empty());
    pair(d.label_at, (99.5, 125.));
}
#[test]
fn cr36_c2b_across_gap_height() {
    let m = front(false);
    let mut s = spec(gap(), Side::Bottom, LinePlacement::Across);
    s.across_height = 0.25;
    let d = dl(&m, &s, &measured(&m, &s));
    segment(d.line, ((26., 157.), (173., 157.)));
}
#[test]
fn cr36_c2c_blocked_opening() {
    let m = front(true);
    let s = spec(gap(), Side::Bottom, LinePlacement::Across);
    let e = measured(&m, &s);
    let d = dl(&m, &s, &e);
    segment(d.line, (e.a, e.b));
    assert!(d.extensions.is_empty());
}
#[test]
fn cr36_c2d_outside_gap() {
    let m = front(false);
    let s = spec(gap(), Side::Bottom, LinePlacement::Outside);
    let d = dl(&m, &s, &measured(&m, &s));
    segment(d.line, ((24., 201.), (175., 201.)));
    segment(d.extensions[0], ((24., 174.5), (24., 201.)));
    segment(d.extensions[1], ((175., 174.5), (175., 201.)));
}
#[test]
fn cr36_c3a_across_spots() {
    let m = table();
    let s = spec(spots(), Side::Right, LinePlacement::Across);
    let d = dl(&m, &s, &ends((100., 59.), (100., 189.), Origin::Rule));
    segment(d.line, ((100., 59.), (100., 189.)));
    assert!(d.extensions.is_empty());
    pair(d.label_at, (100., 124.));
    approx(d.label_deg, -90.);
}
#[test]
fn cr36_c3b_hand_gap() {
    let m = front(false);
    let s = spec(gap(), Side::Bottom, LinePlacement::Across);
    let d = dl(&m, &s, &ends((30., 150.), (160., 150.), Origin::Human));
    segment(d.line, ((30., 150.), (160., 150.)));
    assert!(d.extensions.is_empty());
}
#[test]
fn cr36_c4a_across_no_row() {
    let m = front(false);
    let e = ends((30., 150.), (160., 150.), Origin::Rule);
    let a = line(
        &m,
        spec(gap(), Side::Bottom, LinePlacement::Across),
        e.clone(),
    );
    let b = line(
        &m,
        spec(Rule::Extent, Side::Bottom, LinePlacement::Outside),
        e.clone(),
    );
    let c = line(
        &m,
        spec(Rule::Extent, Side::Bottom, LinePlacement::Outside),
        e,
    );
    assert_eq!(stacked_rows(&[a, b, c]), [0, 0, 1]);
}
#[test]
fn cr36_c4b_across_no_margin() {
    let m = front(false);
    let e = ends((30., 150.), (160., 150.), Origin::Rule);
    let mut a = line(&m, spec(gap(), Side::Bottom, LinePlacement::Across), e);
    a.spec.row = 5;
    assert_eq!(canvas_margin(200, 200, &[a.clone()]), 32);
    a.spec.placement = LinePlacement::Outside;
    assert_eq!(canvas_margin(200, 200, &[a]), 82);
}
#[test]
fn cr36_c5a_svg_extensions() {
    let m = table();
    let s = spec(spots(), Side::Right, LinePlacement::Outside);
    let e = ends((100., 59.), (100., 189.), Origin::Rule);
    let svg = line_svg(
        200,
        200,
        32,
        &[line(&m, s, e)],
        true,
        m.bbox().unwrap(),
        Some(&m),
    );
    assert!(svg.contains("M201.5 91 L223.8 91"), "{svg}");
    assert!(svg.contains("M211.5 221 L223.8 221"));
    assert!(!svg.contains("M132.5 91"));
}
#[test]
fn cr36_c5b_composed_no_crossing() {
    let m = table();
    let s = spec(spots(), Side::Right, LinePlacement::Outside);
    let e = ends((100., 59.), (100., 189.), Origin::Rule);
    let with = output(&m, &[line(&m, s, e)]);
    let without = output(&m, &[]);
    assert_eq!(with.get_pixel(182, 91), without.get_pixel(182, 91));
    assert!(with.get_pixel(210, 91)[3] > 0);
    assert_eq!(without.get_pixel(210, 91)[3], 0);
}
#[test]
fn cr36_c5c_composed_across() {
    let m = front(false);
    let s = spec(gap(), Side::Bottom, LinePlacement::Across);
    let e = measured(&m, &s);
    let across = output(&m, &[line(&m, s.clone(), e.clone())]);
    let mut outside = s;
    outside.placement = LinePlacement::Outside;
    let outside = output(&m, &[line(&m, outside, e)]);
    assert!(across.get_pixel(92, 157)[3] > 0);
    assert_eq!(across.get_pixel(56, 227)[3], 0);
    assert_eq!(outside.get_pixel(92, 157)[3], 0);
    assert!(outside.get_pixel(56, 227)[3] > 0);
}
