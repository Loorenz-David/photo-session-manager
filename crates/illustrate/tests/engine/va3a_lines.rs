use psm_illustrate::{
    layer::Metrics,
    lines::{
        Direction, Ends, LinePlacement, LineSpec, NUMBER_GAP, NormEnds, NumberSide, Origin,
        Placement, Rule, Side, Unplaced, across_height_of, layout, place,
    },
    mask::{Mask, PxBox},
    spots::{SpotMap, spot_names},
};

fn spec(side: Side) -> LineSpec {
    LineSpec {
        id: "L3".into(),
        rule: Rule::Extent,
        side,
        row: 0,
        direction: Direction::Straight,
        flip: false,
        placement: LinePlacement::Outside,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    }
}
fn ends() -> Ends {
    Ends {
        a: (100.0, 400.0),
        b: (900.0, 400.0),
        origin: Origin::Rule,
    }
}
fn metrics() -> Metrics {
    Metrics {
        font: 20.0,
        base: 30.0,
        step: 40.0,
        tick: 5.0,
        line_width: 2.0,
    }
}
fn box_() -> PxBox {
    PxBox {
        x0: 100,
        y0: 100,
        x1: 900,
        y1: 400,
    }
}

#[test]
fn va3a_c2a_distance_moves_by_rows() {
    let m = metrics();
    let mut a = spec(Side::Bottom);
    a.distance = 1.0;
    let at_one = layout(&ends(), &a, box_(), &m);
    a.distance = 0.0;
    a.row = 1;
    assert_eq!(at_one.line, layout(&ends(), &a, box_(), &m).line);
    a.row = 0;
    a.distance = -0.5;
    let closer = layout(&ends(), &a, box_(), &m);
    assert_eq!(closer.line.0.1, box_().y1 as f64 + m.base - m.step * 0.5);
}

#[test]
fn va3a_c2b_number_side_moves_label() {
    let m = metrics();
    let mut s = spec(Side::Bottom);
    let old = layout(&ends(), &s, box_(), &m);
    assert_eq!(
        old.label_at,
        (
            (old.line.0.0 + old.line.1.0) / 2.0,
            (old.line.0.1 + old.line.1.1) / 2.0
        )
    );
    s.number_side = Some(NumberSide::Above);
    assert_eq!(
        layout(&ends(), &s, box_(), &m).label_at.1,
        old.label_at.1 - NUMBER_GAP * m.font
    );
    s.number_side = Some(NumberSide::Below);
    assert_eq!(
        layout(&ends(), &s, box_(), &m).label_at.1,
        old.label_at.1 + NUMBER_GAP * m.font
    );
    s.side = Side::Right;
    s.number_side = Some(NumberSide::Left);
    let right = layout(&ends(), &s, box_(), &m);
    assert_eq!(
        right.label_at.0,
        (right.line.0.0 + right.line.1.0) / 2.0 - NUMBER_GAP * m.font
    );
}

#[test]
fn va3a_c3a_example_uses_spot_map() {
    let m = Mask::new(1000, 500);
    let mut s = spec(Side::Bottom);
    s.rule = Rule::Example;
    let mut map = SpotMap::new();
    map.insert("example:L3:a".into(), (100.0, 400.0));
    map.insert("example:L3:b".into(), (900.0, 400.0));
    let mut m = m;
    m.set(500, 300, true);
    assert_eq!(
        place(&m, &s, &map, None),
        Placement::Placed(Ends {
            a: (100.0, 400.0),
            b: (900.0, 400.0),
            origin: Origin::Model
        })
    );
}

#[test]
fn va3a_c3b_human_overrides_missing_example() {
    let mut m = Mask::new(1000, 500);
    m.set(500, 300, true);
    let mut s = spec(Side::Bottom);
    s.rule = Rule::Example;
    assert_eq!(
        place(&m, &s, &SpotMap::new(), None),
        Placement::Unplaced(Unplaced::SpotNotFound("L3".into()))
    );
    assert_eq!(
        place(
            &m,
            &s,
            &SpotMap::new(),
            Some(NormEnds {
                a: (0.2, 0.8),
                b: (0.7, 0.8)
            })
        ),
        Placement::Placed(Ends {
            a: (200.0, 400.0),
            b: (700.0, 400.0),
            origin: Origin::Human
        })
    );
}

#[test]
fn va3a_c3c_spots_ignores_example() {
    let mut s = spec(Side::Bottom);
    s.rule = Rule::Example;
    let spots = LineSpec {
        id: "S".into(),
        rule: Rule::Spots {
            a: psm_illustrate::lines::SpotRef::Named("front left foot".into()),
            b: psm_illustrate::lines::SpotRef::Floor,
        },
        ..spec(Side::Bottom)
    };
    assert_eq!(spot_names(&[s, spots]), vec!["front left foot"]);
}

fn table() -> Mask {
    let mut m = Mask::new(1000, 500);
    for y in 0..500 {
        for x in 0..1000 {
            if y < 100 || !(50..950).contains(&x) {
                m.set(x, y, true);
            }
        }
    }
    m
}
#[test]
fn va3a_c4a_across_inverse_hits_drawn_height() {
    let h = across_height_of(&table(), ((50.0, 300.0), (949.0, 300.0))).unwrap();
    let actual = (499.0 - h * (499.0 - 100.0)).round();
    assert!((actual - 300.0).abs() <= 1.0);
}
#[test]
fn va3a_c4b_across_inverse_refuses_slab() {
    assert_eq!(
        across_height_of(&table(), ((50.0, 50.0), (949.0, 50.0))),
        None
    );
}
