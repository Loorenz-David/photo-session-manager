//! Meaning and placement rules shared by guide edits.
use crate::domain::dimension_guide::{
    DimensionGuide, GuideEntity, GuideLineSpec, GuideMark, GuideSetDiff, GuideSetView, LineRule,
    LineSide,
};

pub const GUIDE_SET_ID_BASE: i64 = 1 << 40;
pub const SUM_SLOT_BASE: i64 = 1 << 50;

pub fn effective(original: &DimensionGuide, diff: Option<&GuideSetDiff>) -> DimensionGuide {
    let Some(diff) = diff else {
        return original.clone();
    };
    let hidden = |entity, id| {
        diff.changes
            .iter()
            .any(|c| c.entity == entity && c.target_id == id && c.left_out)
    };
    let mut guide = original.clone();
    guide
        .dimensions
        .retain(|d| !hidden(GuideEntity::Dimension, d.id));
    for dimension in &mut guide.dimensions {
        if let Some(change) = diff.changes.iter().find(|c| {
            c.entity == GuideEntity::Dimension && c.target_id == dimension.id && c.count_changed
        }) {
            dimension.count_key = change.count_key.clone();
        }
    }
    guide.views.retain(|v| !hidden(GuideEntity::View, v.id));
    guide.lines.retain(|l| !hidden(GuideEntity::Line, l.id));
    for view in &mut guide.views {
        if let Some(change) = diff
            .changes
            .iter()
            .find(|c| c.entity == GuideEntity::View && c.target_id == view.id)
            && let Some(drawn_at) = &change.drawn_at
        {
            view.drawn_at = Some(drawn_at.clone());
        }
        if let Some(change) = diff
            .changes
            .iter()
            .find(|c| c.entity == GuideEntity::View && c.target_id == view.id)
            && let Some(id) = change.container_id
        {
            view.container_id = Some(id);
        }
    }
    for line in &mut guide.lines {
        if let Some(change) = diff
            .changes
            .iter()
            .find(|c| c.entity == GuideEntity::Line && c.target_id == line.id)
            && let Some(spec) = &change.spec
        {
            line.spec = spec.clone();
        }
    }
    // What the set adds comes after the Original's (GS.2): readers that sort by position (a
    // view's lines, LS.7's stacking) keep the effective order even after the Original grows.
    let after = |positions: &mut dyn Iterator<Item = i64>| positions.max().map_or(0, |p| p + 1);
    let base = after(&mut original.dimensions.iter().map(|d| d.position));
    guide
        .dimensions
        .extend(diff.dimensions.iter().enumerate().map(|(i, d)| {
            let mut d = d.clone();
            d.position = base + i as i64;
            d
        }));
    let base = after(&mut original.views.iter().map(|v| v.position));
    guide
        .views
        .extend(diff.views.iter().enumerate().map(|(i, v)| {
            let mut v = v.clone();
            v.position = base + i as i64;
            v
        }));
    let mut next: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
    for line in &diff.lines {
        let position = next.entry(line.view_id).or_insert_with(|| {
            after(
                &mut original
                    .lines
                    .iter()
                    .filter(|l| l.view_id == line.view_id)
                    .map(|l| l.position),
            )
        });
        let mut line = line.clone();
        line.position = *position;
        *position += 1;
        guide.lines.push(line);
    }
    guide.lines.retain(|l| {
        guide.views.iter().any(|v| v.id == l.view_id)
            && (if l.dimension_id >= SUM_SLOT_BASE {
                !l.spec.sum_of.is_empty()
                    && l.spec
                        .sum_of
                        .iter()
                        .all(|id| guide.dimensions.iter().any(|d| d.id == *id))
            } else {
                guide.dimensions.iter().any(|d| d.id == l.dimension_id)
            })
    });
    guide
        .references
        .retain(|r| guide.views.iter().any(|v| v.id == r.view_id));
    guide
}

pub fn marked(original: &DimensionGuide, diff: &GuideSetDiff) -> GuideSetView {
    let guide = effective(original, Some(diff));
    let mut marks = Vec::new();
    let mut left_out = DimensionGuide::empty(&original.item_type);
    for d in &original.dimensions {
        let hidden = diff
            .changes
            .iter()
            .any(|c| c.entity == GuideEntity::Dimension && c.target_id == d.id && c.left_out);
        if hidden {
            left_out.dimensions.push(d.clone());
        }
        marks.push((
            GuideEntity::Dimension,
            d.id,
            if hidden {
                GuideMark::LeftOut
            } else {
                if diff.changes.iter().any(|c| {
                    c.entity == GuideEntity::Dimension && c.target_id == d.id && c.count_changed
                }) {
                    GuideMark::Changed
                } else {
                    GuideMark::Original
                }
            },
        ));
    }
    for v in &original.views {
        let change = diff
            .changes
            .iter()
            .find(|c| c.entity == GuideEntity::View && c.target_id == v.id);
        let hidden = change.is_some_and(|c| c.left_out);
        if hidden {
            left_out.views.push(v.clone());
        }
        marks.push((
            GuideEntity::View,
            v.id,
            if hidden {
                GuideMark::LeftOut
            } else if change.is_some_and(|c| c.container_id.is_some() || c.drawn_at.is_some()) {
                GuideMark::Changed
            } else {
                GuideMark::Original
            },
        ));
    }
    for l in &original.lines {
        if left_out.views.iter().any(|v| v.id == l.view_id)
            || left_out.dimensions.iter().any(|d| d.id == l.dimension_id)
        {
            continue;
        }
        let change = diff
            .changes
            .iter()
            .find(|c| c.entity == GuideEntity::Line && c.target_id == l.id);
        let hidden = change.is_some_and(|c| c.left_out);
        if hidden {
            left_out.lines.push(l.clone());
        }
        marks.push((
            GuideEntity::Line,
            l.id,
            if hidden {
                GuideMark::LeftOut
            } else if change.is_some_and(|c| c.spec.is_some()) {
                GuideMark::Changed
            } else {
                GuideMark::Original
            },
        ));
    }
    marks.extend(
        diff.dimensions
            .iter()
            .map(|d| (GuideEntity::Dimension, d.id, GuideMark::Added)),
    );
    marks.extend(
        diff.views
            .iter()
            .map(|v| (GuideEntity::View, v.id, GuideMark::Added)),
    );
    marks.extend(
        diff.lines
            .iter()
            .filter(|l| guide.lines.iter().any(|e| e.id == l.id))
            .map(|l| (GuideEntity::Line, l.id, GuideMark::Added)),
    );
    GuideSetView {
        set_id: diff.set_id,
        set_name: String::new(),
        guide,
        marks,
        left_out,
    }
}

pub const HEIGHT_WORDS: [&str; 5] = ["height", "höjd", "höhe", "hauteur", "altura"];

pub fn is_height(key: &str, label: Option<&str>) -> bool {
    let key = key.to_lowercase();
    let label = label.unwrap_or_default().to_lowercase();
    HEIGHT_WORDS
        .iter()
        .any(|word| key.contains(word) || label.contains(word))
}

/// Returns width first, then height, each at most once.
pub fn starting_lines(dimensions: &[(i64, bool)]) -> Vec<(i64, LineSide)> {
    let mut result = Vec::new();
    if let Some((id, _)) = dimensions.iter().find(|(_, height)| !height) {
        result.push((*id, LineSide::Bottom));
    }
    if let Some((id, _)) = dimensions.iter().find(|(_, height)| *height) {
        result.push((*id, LineSide::Right));
    }
    result
}

pub fn next_free_row(lines: &[GuideLineSpec], side: LineSide) -> u32 {
    let mut row = 0;
    while lines.iter().any(|line| {
        line.side == side
            && line.row == row
            && line.placement() == crate::domain::dimension_guide::LinePlacement::Outside
    }) {
        row += 1;
    }
    row
}

/// Where a new overall line is suggested (book `08D` §32 point 8): the side asked for, at its
/// next free row, except that a second overall width line goes above the piece. A second height
/// line stays on the right, one row further out.
pub fn suggested_place(lines: &[GuideLineSpec], side: LineSide) -> (LineSide, u32) {
    let taken = lines.iter().any(|line| {
        line.side == LineSide::Bottom
            && line.rule == LineRule::Extent
            && !line.beside
            && line.placement() == crate::domain::dimension_guide::LinePlacement::Outside
    });
    let side = if side == LineSide::Bottom && taken {
        LineSide::Top
    } else {
        side
    };
    (side, next_free_row(lines, side))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::dimension_guide::{GuideDimension, GuideLine, GuideSetChange, GuideView};
    fn fixture() -> (DimensionGuide, GuideSetDiff) {
        let mut g = DimensionGuide::empty("Sideboards");
        for (i, key) in ["height", "width", "depth"].iter().enumerate() {
            g.dimensions.push(GuideDimension {
                id: i as i64 + 1,
                item_type: g.item_type.clone(),
                position: i as i64,
                attribute_key: key.to_string(),
                label: None,
                hint: None,
                required: true,
                field_missing: false,
                count_key: None,
            });
        }
        for (i, name) in ["Front", "Side"].iter().enumerate() {
            g.views.push(GuideView {
                id: i as i64 + 10,
                item_type: g.item_type.clone(),
                position: i as i64,
                name: name.to_string(),
                container_id: Some(i as i64 + 100),
                detail_of: None,
                drawn_at: None,
            });
        }
        for (id, view_id, dimension_id, side) in [
            (20, 10, 2, LineSide::Bottom),
            (21, 10, 1, LineSide::Right),
            (22, 11, 3, LineSide::Bottom),
            (23, 11, 1, LineSide::Right),
        ] {
            g.lines.push(GuideLine {
                id,
                view_id,
                dimension_id,
                position: id - 20,
                spec: GuideLineSpec::extent(side),
            });
        }
        (g, GuideSetDiff::empty(50))
    }
    fn change(
        entity: GuideEntity,
        target_id: i64,
        left_out: bool,
        container_id: Option<i64>,
        spec: Option<GuideLineSpec>,
    ) -> GuideSetChange {
        GuideSetChange {
            set_id: 50,
            entity,
            target_id,
            left_out,
            container_id,
            spec,
            count_key: None,
            count_changed: false,
            drawn_at: None,
        }
    }
    #[test]
    fn ic2_c2a_empty_set_is_original() {
        let (g, d) = fixture();
        assert_eq!(effective(&g, None), g);
        assert_eq!(effective(&g, Some(&d)), g);
    }
    #[test]
    fn ic2_c2b_dimension_left_out_removes_its_lines() {
        let (g, mut d) = fixture();
        d.changes
            .push(change(GuideEntity::Dimension, 3, true, None, None));
        let e = effective(&g, Some(&d));
        assert_eq!(
            e.dimensions.iter().map(|x| x.id).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(
            e.lines.iter().map(|x| x.id).collect::<Vec<_>>(),
            [20, 21, 23]
        );
    }
    #[test]
    fn ic2_c2c_view_left_out_or_shot_changed() {
        let (g, mut d) = fixture();
        d.changes
            .push(change(GuideEntity::View, 11, true, None, None));
        assert_eq!(
            effective(&g, Some(&d))
                .views
                .iter()
                .map(|v| v.id)
                .collect::<Vec<_>>(),
            [10]
        );
        d.changes[0] = change(GuideEntity::View, 11, false, Some(500), None);
        let e = effective(&g, Some(&d));
        assert_eq!(e.views[1].container_id, Some(500));
        assert_eq!(
            e.lines
                .iter()
                .filter(|l| l.view_id == 11)
                .map(|l| l.id)
                .collect::<Vec<_>>(),
            [22, 23]
        );
    }
    #[test]
    fn ic2_c2d_line_changes_and_added_dimension() {
        let (g, mut d) = fixture();
        let mut width = GuideLineSpec::extent(LineSide::Bottom);
        width.row = 1;
        d.changes.extend([
            change(GuideEntity::Line, 20, false, None, Some(width)),
            change(GuideEntity::Line, 21, true, None, None),
        ]);
        d.dimensions.push(GuideDimension {
            id: 1000,
            item_type: g.item_type.clone(),
            position: 3,
            attribute_key: "extension".into(),
            label: None,
            hint: None,
            required: true,
            field_missing: false,
            count_key: None,
        });
        d.lines.push(GuideLine {
            id: 1001,
            view_id: 10,
            dimension_id: 1000,
            position: 4,
            spec: GuideLineSpec::extent(LineSide::Bottom),
        });
        let e = effective(&g, Some(&d));
        assert_eq!(
            e.lines
                .iter()
                .filter(|l| l.view_id == 10)
                .map(|l| (l.id, l.spec.row))
                .collect::<Vec<_>>(),
            [(20, 1), (1001, 0)]
        );
    }
    #[test]
    fn ic2_c2e_original_later_edits_flow_through() {
        let (mut g, mut d) = fixture();
        d.changes.push(change(
            GuideEntity::Line,
            20,
            false,
            None,
            Some({
                let mut s = GuideLineSpec::extent(LineSide::Bottom);
                s.row = 1;
                s
            }),
        ));
        g.views[0].name = "Front view".into();
        g.lines.push(GuideLine {
            id: 24,
            view_id: 10,
            dimension_id: 3,
            position: 4,
            spec: GuideLineSpec::extent(LineSide::Top),
        });
        let e = effective(&g, Some(&d));
        assert_eq!(e.views[0].name, "Front view");
        assert_eq!(
            e.lines
                .iter()
                .filter(|l| l.view_id == 10)
                .map(|l| l.id)
                .collect::<Vec<_>>(),
            [20, 21, 24]
        );
    }
    #[test]
    fn ic2_c2f_marks_changes_additions_and_left_out() {
        let (g, mut d) = fixture();
        d.changes.extend([
            change(GuideEntity::Dimension, 3, true, None, None),
            change(GuideEntity::Line, 21, true, None, None),
            change(
                GuideEntity::Line,
                20,
                false,
                None,
                Some({
                    let mut s = GuideLineSpec::extent(LineSide::Bottom);
                    s.row = 1;
                    s
                }),
            ),
        ]);
        d.dimensions.push(GuideDimension {
            id: 1000,
            item_type: g.item_type.clone(),
            position: 3,
            attribute_key: "extension".into(),
            label: None,
            hint: None,
            required: true,
            field_missing: false,
            count_key: None,
        });
        d.lines.push(GuideLine {
            id: 1001,
            view_id: 10,
            dimension_id: 1000,
            position: 4,
            spec: GuideLineSpec::extent(LineSide::Bottom),
        });
        let m = marked(&g, &d);
        for expected in [
            (GuideEntity::Line, 20, GuideMark::Changed),
            (GuideEntity::Dimension, 1000, GuideMark::Added),
            (GuideEntity::Line, 1001, GuideMark::Added),
            (GuideEntity::Dimension, 3, GuideMark::LeftOut),
            (GuideEntity::Line, 21, GuideMark::LeftOut),
            (GuideEntity::View, 10, GuideMark::Original),
        ] {
            assert!(m.marks.contains(&expected), "missing {expected:?}");
        }
        assert_eq!(
            m.left_out.lines.iter().map(|l| l.id).collect::<Vec<_>>(),
            [21]
        );
    }
    #[test]
    fn ic1_c6d_height_words() {
        for (key, label) in [
            ("custom.HEIGHT_dim", None),
            ("custom.x", Some("Hauteur totale")),
            ("custom.x", Some("Höhe")),
            ("custom.altura", None),
        ] {
            assert!(is_height(key, label));
        }
        for (key, label) in [("custom.width", Some("Width")), ("custom.depth", None)] {
            assert!(!is_height(key, label));
        }
    }
    #[test]
    fn starting_lines_choose_meaning_and_order() {
        assert_eq!(
            starting_lines(&[(1, true), (2, false), (3, false)]),
            [(2, LineSide::Bottom), (1, LineSide::Right)]
        );
        assert_eq!(
            starting_lines(&[(1, true), (2, true)]),
            [(1, LineSide::Right)]
        );
        assert!(starting_lines(&[]).is_empty());
    }
    #[test]
    fn next_free_row_fills_first_hole() {
        let mut a = GuideLineSpec::extent(LineSide::Bottom);
        let mut b = a.clone();
        b.row = 2;
        assert_eq!(next_free_row(&[a.clone(), b], LineSide::Bottom), 1);
        assert_eq!(next_free_row(&[a.clone()], LineSide::Right), 0);
        a.row = 1;
        assert_eq!(next_free_row(&[a], LineSide::Bottom), 0);
    }
    #[test]
    fn ds8_c6_second_overall_line_takes_the_free_side() {
        let bottom = GuideLineSpec::extent(LineSide::Bottom);
        let right = GuideLineSpec::extent(LineSide::Right);
        let top = GuideLineSpec::extent(LineSide::Top);
        // The first of each keeps its side.
        assert_eq!(
            suggested_place(&[], LineSide::Bottom),
            (LineSide::Bottom, 0)
        );
        assert_eq!(suggested_place(&[], LineSide::Right), (LineSide::Right, 0));
        // The second width goes above the piece, on the first free row there.
        assert_eq!(
            suggested_place(&[bottom.clone(), right.clone()], LineSide::Bottom),
            (LineSide::Top, 0)
        );
        assert_eq!(
            suggested_place(&[bottom, top], LineSide::Bottom),
            (LineSide::Top, 1)
        );
        // The second height stays on the right.
        assert_eq!(
            suggested_place(&[right], LineSide::Right),
            (LineSide::Right, 1)
        );
        // A line beside its part holds no side.
        let mut beside = GuideLineSpec::extent(LineSide::Bottom);
        beside.beside = true;
        assert_eq!(
            suggested_place(&[beside], LineSide::Bottom),
            (LineSide::Bottom, 1)
        );
    }
}
