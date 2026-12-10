use psm_illustrate::{
    layer::{DrawnLine, stacked_rows},
    lines::{Direction, Ends, LinePlacement, LineSpec, Origin, Placement, Rule, Side},
};

fn line(side: Side, row: u32, moved: bool) -> DrawnLine {
    DrawnLine {
        spec: LineSpec {
            id: format!("{side:?}{row}"),
            rule: Rule::Extent,
            side,
            beside: moved,
            moved,
            row,
            direction: Direction::Straight,
            flip: false,
            placement: LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        },
        placement: Placement::Placed(Ends {
            a: (0.0, 0.0),
            b: (10.0, 0.0),
            origin: Origin::Rule,
        }),
        label: Some("1 cm".into()),
        highlight: false,
        group: None,
        total: false,
    }
}
#[test]
fn cr39_c3a_fixed_rows_unchanged() {
    assert_eq!(
        stacked_rows(&[
            line(Side::Bottom, 0, false),
            line(Side::Bottom, 2, false),
            line(Side::Bottom, 0, false)
        ]),
        [0, 2, 1]
    );
    assert_eq!(
        stacked_rows(&[line(Side::Bottom, 0, false), line(Side::Right, 0, false)]),
        [0, 0]
    );
    assert_eq!(
        stacked_rows(&[
            line(Side::Left, 1, false),
            line(Side::Left, 1, false),
            line(Side::Left, 1, false)
        ]),
        [1, 2, 3]
    );
}
#[test]
fn cr39_c3b_moved_lowest_free() {
    assert_eq!(
        stacked_rows(&[line(Side::Left, 0, false), line(Side::Left, 3, true)]),
        [0, 1]
    );
    assert_eq!(
        stacked_rows(&[line(Side::Left, 1, false), line(Side::Left, 0, true)]),
        [1, 0]
    );
}
#[test]
fn cr39_c3c_fixed_wins_even_when_later() {
    assert_eq!(
        stacked_rows(&[line(Side::Left, 0, true), line(Side::Left, 0, false)]),
        [1, 0]
    );
}
#[test]
fn cr39_c3d_moved_lines_in_order() {
    assert_eq!(
        stacked_rows(&[
            line(Side::Right, 0, false),
            line(Side::Left, 0, true),
            line(Side::Left, 0, true)
        ]),
        [0, 0, 1]
    );
}
#[test]
fn cr39_c3e_parts_group_and_total() {
    let fixed = line(Side::Top, 0, false);
    let mut first = line(Side::Top, 0, true);
    first.group = Some("g".into());
    let mut second = first.clone();
    let mut total = first.clone();
    total.total = true;
    assert_eq!(stacked_rows(&[fixed, first, second, total]), [0, 1, 1, 2]);
}
