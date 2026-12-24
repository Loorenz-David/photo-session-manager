//! The single, store-free interpretation of a view's confirmed measurements.
use super::dimension_guide::is_height;
use crate::domain::dimension_guide::{
    DimensionGuide, DrawnAt, GuideLine, GuideView, LineDirection, LinePlacement, LineRule, LineSide,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct FieldValues {
    pub values: HashMap<String, Value>,
    pub unit_lengths_dmm: HashMap<String, Value>,
    pub counts: HashMap<String, Value>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewSize {
    NotSet,
    Missing(Vec<String>),
    Sized { width: i64, height: i64 },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupKind {
    Main,
    Extended,
    Detail(i64),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaleGroup {
    pub kind: GroupKind,
    pub view_ids: Vec<i64>,
    pub widest: i64,
    pub tallest: i64,
}

fn cm(value: &Value, units: &Value) -> Option<f64> {
    let number = |v: &Value| {
        v.as_str()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|n| n.is_finite())
    };
    if let Some(s) = value.as_str() {
        return s.parse::<f64>().ok().filter(|n| n.is_finite());
    }
    if let Some(a) = value.as_array() {
        return a
            .iter()
            .map(number)
            .collect::<Option<Vec<_>>>()
            .map(|v| v.iter().sum());
    }
    let n = number(&value["value"])?;
    let unit = value["unit"].as_str()?;
    let length = units.get(unit)?.as_f64()?;
    Some(n * length / 100.0)
}
/// A field is filled at zero only when its list count is a valid zero.
pub fn size_filled(key: &str, values: &FieldValues) -> Option<f64> {
    if values.counts.get(key).and_then(|v| {
        v.as_str()
            .and_then(|s| s.parse::<i64>().ok())
            .or_else(|| v.as_i64())
    }) == Some(0)
    {
        return Some(0.0);
    }
    cm(
        values.values.get(key)?,
        values.unit_lengths_dmm.get(key).unwrap_or(&Value::Null),
    )
    .filter(|n| *n > 0.0)
}
pub fn field_tenths(key: &str, values: &FieldValues) -> Option<i64> {
    size_filled(key, values).map(|v| (v * 10.0).round() as i64)
}
fn measurable(guide: &DimensionGuide, drawn: &DrawnAt) -> bool {
    drawn
        .horizontal
        .iter()
        .chain(&drawn.vertical)
        .all(|key| guide.dimensions.iter().any(|d| d.attribute_key == *key))
}
pub fn view_size(guide: &DimensionGuide, view: &GuideView, values: &FieldValues) -> ViewSize {
    let Some(drawn) = &view.drawn_at else {
        return ViewSize::NotSet;
    };
    if !measurable(guide, drawn) || drawn.horizontal.is_empty() || drawn.vertical.is_empty() {
        return ViewSize::NotSet;
    }
    let mut missing = HashSet::new();
    let axis = |keys: &[String], missing: &mut HashSet<String>| -> Option<i64> {
        let mut sum = 0.0;
        for key in keys {
            match size_filled(key, values) {
                Some(n) if n >= 0.0 => sum += n,
                _ => {
                    missing.insert(key.clone());
                }
            }
        }
        if sum <= 0.0 {
            for key in keys {
                missing.insert(key.clone());
            }
        }
        if keys.iter().any(|k| missing.contains(k)) {
            None
        } else {
            Some((sum * 10.0).round() as i64)
        }
    };
    let width = axis(&drawn.horizontal, &mut missing);
    let height = axis(&drawn.vertical, &mut missing);
    if !missing.is_empty() {
        return ViewSize::Missing(
            guide
                .dimensions
                .iter()
                .filter(|d| missing.contains(&d.attribute_key))
                .map(|d| d.attribute_key.clone())
                .collect(),
        );
    }
    ViewSize::Sized {
        width: width.unwrap(),
        height: height.unwrap(),
    }
}
pub fn exported_views(guide: &DimensionGuide) -> Vec<&GuideView> {
    guide
        .views
        .iter()
        .filter(|v| v.container_id.is_some() && v.detail_of.is_none())
        .collect()
}
pub fn scale_groups(
    guide: &DimensionGuide,
    values: &FieldValues,
    list_keys: &HashSet<String>,
) -> Vec<ScaleGroup> {
    let mut groups = vec![];
    for kind in [GroupKind::Main, GroupKind::Extended] {
        let views = exported_views(guide).into_iter().filter(|v| {
            let extended = v.drawn_at.as_ref().is_some_and(|d| {
                d.horizontal.len() > 1 || d.horizontal.iter().any(|k| list_keys.contains(k))
            });
            extended == (kind == GroupKind::Extended)
        });
        let mut group = ScaleGroup {
            kind: kind.clone(),
            view_ids: vec![],
            widest: 0,
            tallest: 0,
        };
        for v in views {
            if let ViewSize::Sized { width, height } = view_size(guide, v, values) {
                group.view_ids.push(v.id);
                group.widest = group.widest.max(width);
                group.tallest = group.tallest.max(height);
            }
        }
        if !group.view_ids.is_empty() {
            groups.push(group);
        }
    }
    for v in guide.views.iter().filter(|v| v.detail_of.is_some()) {
        if let ViewSize::Sized { width, height } = view_size(guide, v, values) {
            groups.push(ScaleGroup {
                kind: GroupKind::Detail(v.id),
                view_ids: vec![v.id],
                widest: width,
                tallest: height,
            });
        }
    }
    groups
}
pub fn seen_from_above(guide: &DimensionGuide, view: &GuideView) -> bool {
    let Some(drawn) = &view.drawn_at else {
        return false;
    };
    let vertical: HashSet<_> = drawn.vertical.iter().collect();
    exported_views(guide).into_iter().any(|other| {
        other.id != view.id
            && other
                .drawn_at
                .as_ref()
                .is_some_and(|d| d.horizontal.iter().collect::<HashSet<_>>() == vertical)
    })
}
fn line_keys(guide: &DimensionGuide, line: &GuideLine) -> Vec<String> {
    let ids = if line.spec.sum_of.is_empty() {
        vec![line.dimension_id]
    } else {
        line.spec.sum_of.clone()
    };
    ids.iter()
        .filter_map(|id| {
            guide
                .dimensions
                .iter()
                .find(|d| d.id == *id)
                .map(|d| d.attribute_key.clone())
        })
        .collect()
}
fn candidate(
    guide: &DimensionGuide,
    view: &GuideView,
    horizontal: bool,
    values: Option<&FieldValues>,
) -> Option<Vec<String>> {
    let mut lines: Vec<_> = guide
        .lines
        .iter()
        .filter(|l| {
            l.view_id == view.id
                && matches!(l.spec.side, LineSide::Top | LineSide::Bottom) == horizontal
        })
        .collect();
    lines.sort_by_key(|l| (l.position, l.id));
    for extent in [true, false] {
        let mut choices: Vec<_> = lines
            .iter()
            .filter(|l| {
                if extent {
                    matches!(l.spec.rule, LineRule::Extent)
                } else {
                    l.spec.placement() == LinePlacement::Outside
                        && l.spec.direction == LineDirection::Straight
                        && !matches!(l.spec.rule, LineRule::Parts { .. })
                }
            })
            .map(|l| (line_keys(guide, l), *l))
            .filter(|(keys, _)| !keys.is_empty())
            .collect();
        if choices.is_empty() {
            continue;
        }
        if let Some(values) = values {
            choices.sort_by(|(ak, al), (bk, bl)| {
                let a = ak
                    .iter()
                    .map(|k| size_filled(k, values))
                    .collect::<Option<Vec<_>>>()
                    .map(|v| v.iter().sum::<f64>());
                let b = bk
                    .iter()
                    .map(|k| size_filled(k, values))
                    .collect::<Option<Vec<_>>>()
                    .map(|v| v.iter().sum::<f64>());
                b.partial_cmp(&a)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| {
                        if extent {
                            (ak.len() == 1).cmp(&(bk.len() == 1))
                        } else {
                            std::cmp::Ordering::Equal
                        }
                    })
                    .then_with(|| al.position.cmp(&bl.position))
                    .then_with(|| al.id.cmp(&bl.id))
            });
        } else if extent {
            choices.sort_by_key(|(keys, l)| (keys.len() == 1, l.position, l.id));
        }
        return Some(choices[0].0.clone());
    }
    None
}
pub fn suggest_drawn_at(
    guide: &DimensionGuide,
    view: &GuideView,
    values: Option<&FieldValues>,
) -> DrawnAt {
    let horizontal = candidate(guide, view, true, values).unwrap_or_default();
    let vertical = candidate(guide, view, false, values)
        .or_else(|| {
            guide
                .views
                .iter()
                .filter(|v| v.id != view.id)
                .filter_map(|v| {
                    v.drawn_at
                        .as_ref()
                        .filter(|d| measurable(guide, d))
                        .map(|d| d.vertical.clone())
                        .or_else(|| candidate(guide, v, false, values))
                })
                .find(|keys| {
                    !keys.is_empty()
                        && keys.iter().all(|k| {
                            guide
                                .dimensions
                                .iter()
                                .find(|d| d.attribute_key == *k)
                                .is_some_and(|d| is_height(k, d.label.as_deref()))
                        })
                })
        })
        .unwrap_or_default();
    DrawnAt {
        horizontal,
        vertical,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::dimension_guide::{GuideDimension, GuideLineSpec};
    use serde_json::json;
    fn guide() -> DimensionGuide {
        let keys = [
            "width",
            "height",
            "depth",
            "extensions",
            "extensions_count",
            "diameter",
        ];
        let dimensions = keys
            .iter()
            .enumerate()
            .map(|(i, key)| GuideDimension {
                id: i as i64 + 1,
                item_type: "Table".into(),
                position: i as i64,
                attribute_key: (*key).into(),
                label: None,
                hint: None,
                required: true,
                field_missing: false,
                count_key: (key == &"extensions").then(|| "extensions_count".into()),
            })
            .collect();
        DimensionGuide {
            item_type: "Table".into(),
            dimensions,
            views: vec![],
            lines: vec![],
            references: vec![],
        }
    }
    fn view(id: i64, horizontal: &[&str], vertical: &[&str]) -> GuideView {
        GuideView {
            id,
            item_type: "Table".into(),
            position: id,
            name: format!("View {id}"),
            container_id: Some(1),
            detail_of: None,
            drawn_at: Some(DrawnAt {
                horizontal: horizontal.iter().map(|s| s.to_string()).collect(),
                vertical: vertical.iter().map(|s| s.to_string()).collect(),
            }),
        }
    }
    fn values() -> FieldValues {
        FieldValues {
            values: HashMap::from([
                ("width".into(), json!("180")),
                ("height".into(), json!("75")),
                ("depth".into(), json!("90")),
                ("extensions".into(), json!(["45", "45"])),
            ]),
            unit_lengths_dmm: HashMap::from([("width".into(), json!({"MILLIMETERS":10}))]),
            counts: HashMap::new(),
        }
    }
    #[test]
    fn ds1_c3_exact_sizes_and_missing_fields() {
        let g = guide();
        let v = view(1, &["width", "extensions"], &["height"]);
        let mut f = values();
        f.values.insert("width".into(), json!("160"));
        f.values.insert("height".into(), json!("71"));
        assert_eq!(
            view_size(&g, &view(9, &["width"], &["height"]), &f),
            ViewSize::Sized {
                width: 1600,
                height: 710
            }
        );
        f.values.insert("width".into(), json!("180"));
        f.values.insert("height".into(), json!("75"));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Sized {
                width: 2700,
                height: 750
            }
        );
        f.values
            .insert("width".into(), json!({"value":"1800","unit":"MILLIMETERS"}));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Sized {
                width: 2700,
                height: 750
            }
        );
        f.values.insert("extensions".into(), json!([]));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Missing(vec!["extensions".into()])
        );
        f.counts.insert("extensions".into(), json!(0));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Sized {
                width: 1800,
                height: 750
            }
        );
        f.values.insert("extensions".into(), json!(["45", "45"]));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Sized {
                width: 1800,
                height: 750
            }
        );
        f.values.insert("width".into(), json!("180.25"));
        f.counts.clear();
        f.values.insert("extensions".into(), json!(["45.25"]));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Sized {
                width: 2255,
                height: 750
            }
        );
        f.values.insert("width".into(), json!("0"));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Missing(vec!["width".into()])
        );
        f.values
            .insert("width".into(), json!({"value":"1800","unit":"UNKNOWN"}));
        assert_eq!(
            view_size(&g, &v, &f),
            ViewSize::Missing(vec!["width".into()])
        );
        f.values.insert("width".into(), json!("180"));
        f.values.insert("extensions".into(), json!([]));
        f.counts.insert("extensions".into(), json!(0));
        assert_eq!(
            view_size(&g, &view(2, &["extensions"], &["height"]), &f),
            ViewSize::Missing(vec!["extensions".into()])
        );
    }
    #[test]
    fn ds1_c5_groups_only_sized_views() {
        let mut g = guide();
        let mut sideboard = guide();
        sideboard.views = vec![
            view(10, &["width"], &["height"]),
            view(11, &["depth"], &["height"]),
            view(12, &["width"], &["depth"]),
        ];
        let mut sb_values = values();
        sb_values.values.insert("width".into(), json!("160"));
        sb_values.values.insert("height".into(), json!("71"));
        sb_values.values.insert("depth".into(), json!("45"));
        assert_eq!(
            scale_groups(&sideboard, &sb_values, &HashSet::new()),
            vec![ScaleGroup {
                kind: GroupKind::Main,
                view_ids: vec![10, 11, 12],
                widest: 1600,
                tallest: 710
            }]
        );
        let mut round = guide();
        round.views = vec![
            view(20, &["diameter"], &["height"]),
            view(21, &["diameter"], &["diameter"]),
        ];
        let mut round_values = values();
        round_values.values.insert("diameter".into(), json!("120"));
        round_values.values.insert("height".into(), json!("74"));
        assert_eq!(
            scale_groups(&round, &round_values, &HashSet::new()),
            vec![ScaleGroup {
                kind: GroupKind::Main,
                view_ids: vec![20, 21],
                widest: 1200,
                tallest: 1200
            }]
        );
        g.views = vec![
            view(1, &["width"], &["height"]),
            view(2, &["depth"], &["height"]),
            view(3, &["width", "extensions"], &["height"]),
            view(4, &["width"], &["height"]),
        ];
        g.views[3].detail_of = Some(1);
        let f = values();
        assert_eq!(
            scale_groups(&g, &f, &HashSet::from(["extensions".into()])),
            vec![
                ScaleGroup {
                    kind: GroupKind::Main,
                    view_ids: vec![1, 2],
                    widest: 1800,
                    tallest: 750
                },
                ScaleGroup {
                    kind: GroupKind::Extended,
                    view_ids: vec![3],
                    widest: 2700,
                    tallest: 750
                },
                ScaleGroup {
                    kind: GroupKind::Detail(4),
                    view_ids: vec![4],
                    widest: 1800,
                    tallest: 750
                }
            ]
        );
        g.views[0].drawn_at = None;
        g.views[3].drawn_at = None;
        assert_eq!(
            scale_groups(&g, &f, &HashSet::from(["extensions".into()]))[0].view_ids,
            vec![2]
        );
    }
    #[test]
    fn ds1_c6_above_needs_another_exported_view() {
        let mut g = guide();
        let mut round = guide();
        round.views = vec![
            view(10, &["diameter"], &["height"]),
            view(11, &["diameter"], &["diameter"]),
        ];
        assert!(seen_from_above(&round, &round.views[1]));
        assert!(!seen_from_above(&round, &round.views[0]));
        g.views = vec![
            view(1, &["width"], &["height"]),
            view(2, &["width"], &["depth"]),
        ];
        assert!(!seen_from_above(&g, &g.views[1]));
        g.views.push(view(3, &["depth"], &["height"]));
        assert!(seen_from_above(&g, &g.views[1]));
        assert!(!seen_from_above(&g, &g.views[0]));
        g.views[2].container_id = None;
        assert!(!seen_from_above(&g, &g.views[1]));
    }
    #[test]
    fn ds1_c7_suggestion_uses_extent_then_largest_example() {
        let mut g = guide();
        let v = view(1, &["width"], &["height"]);
        g.views.push(v.clone());
        g.lines.push(GuideLine {
            id: 1,
            view_id: 1,
            dimension_id: 1,
            position: 0,
            spec: GuideLineSpec::extent(LineSide::Bottom),
        });
        assert_eq!(suggest_drawn_at(&g, &v, None).horizontal, vec!["width"]);
        assert!(suggest_drawn_at(&g, &v, None).vertical.is_empty());
        g.views.push(view(2, &["depth"], &["height"]));
        assert_eq!(suggest_drawn_at(&g, &v, None).vertical, vec!["height"]);
        g.lines.clear();
        for (i, dimension_id) in [(1, 1), (2, 3)] {
            let mut spec = GuideLineSpec::extent(LineSide::Bottom);
            spec.rule = LineRule::Example;
            g.lines.push(GuideLine {
                id: i,
                view_id: 1,
                dimension_id,
                position: i - 1,
                spec,
            });
        }
        let mut f = values();
        f.values.insert("width".into(), json!("40"));
        f.values.insert("depth".into(), json!("160"));
        assert_eq!(suggest_drawn_at(&g, &v, Some(&f)).horizontal, vec!["depth"]);
        assert_eq!(suggest_drawn_at(&g, &v, None).horizontal, vec!["width"]);
    }
}
