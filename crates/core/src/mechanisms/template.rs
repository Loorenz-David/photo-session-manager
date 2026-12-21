/// Item types are the same despite casing or whitespace at their ends.
pub fn type_key(item_type: &str) -> String {
    item_type.trim().to_lowercase()
}

use crate::domain::composition::{
    CompositionKind, CompositionValues, Frame, Orientation, Rect, Shape,
};
use crate::domain::template::{
    AddedShot, Container, FramePosition, Presets, Rule, RuleInUse, ShotChange, Template,
};
use crate::mechanisms::composition::{default_rect, turned_frame};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected<'a> {
    Main(&'a Container),
    Condition,
}

pub fn expected(index: usize, containers: &[Container]) -> Expected<'_> {
    containers
        .iter()
        .find(|c| c.shoot_no == index as i64)
        .map_or(Expected::Condition, Expected::Main)
}

/// CR7 FP2: the crop `zoom` % smaller than `rect`, placed at `at` (% of the room it leaves, from the
/// left and the top). With `FramePosition::CENTRE` it keeps `rect`'s centre; for every `at` it lies inside `rect`.
pub fn zoomed(rect: Rect, zoom: u8, at: FramePosition) -> Rect {
    let factor = 1.0 - f64::from(zoom) / 100.0;
    let w = rect.w * factor;
    let h = rect.h * factor;
    Rect {
        x: rect.x + (rect.w - w) * f64::from(at.x) / 100.0,
        y: rect.y + (rect.h - h) * f64::from(at.y) / 100.0,
        w,
        h,
    }
}

/// P58 / QF2 (CR16): the rect a frameless composition gets on its first frame: the default rect of
/// its shape on `frame` (turned by `quarter_turns`), then `zoom` % smaller at `at` when a shot's zoom
/// is pending. Arrival's frame adoption and the start of a framing on a quick picture both use it.
pub fn first_rect(
    kind: CompositionKind,
    shape: Shape,
    orientation: Orientation,
    quarter_turns: u8,
    frame: Frame,
    zoom: Option<u8>,
    at: FramePosition,
) -> Rect {
    let rect = default_rect(kind, shape, orientation, turned_frame(frame, quarter_turns));
    zoom.map_or(rect, |zoom| zoomed(rect, zoom, at))
}

/// PH6 (`master_plan_live.md` §5): the width/height ratio the phone shows for a shot: split → 2.0;
/// else the presets' shape (or `default_shape` when the container has none): `1:1` 1.0, `4:5` 0.8,
/// `3:2` 1.5, `2:3` 0.6667, `16:9` 1.7778; `original` and `free` → `None` (the phone uses the live
/// frame's aspect).
pub fn shot_ratio(presets: &Presets, default_shape: Shape) -> Option<f64> {
    if presets.split {
        return Some(2.0);
    }
    match presets.shape.unwrap_or(default_shape) {
        Shape::Square => Some(1.0),
        Shape::FourFive => Some(0.8),
        Shape::ThreeTwo => Some(1.5),
        Shape::TwoThree => Some(2.0 / 3.0),
        Shape::SixteenNine => Some(16.0 / 9.0),
        Shape::Original | Shape::Free => None,
    }
}

pub fn preset_values(
    presets: &Presets,
    current: &CompositionValues,
    frame: Frame,
) -> CompositionValues {
    let kind = if presets.split {
        CompositionKind::Split
    } else {
        CompositionKind::Normal
    };
    let shape = presets.shape.unwrap_or(current.shape);
    let orientation = Orientation::Named;
    let rect = zoomed(
        default_rect(
            kind,
            shape,
            orientation,
            turned_frame(frame, current.quarter_turns),
        ),
        presets.zoom,
        presets.frame_position,
    );
    CompositionValues {
        kind,
        shape,
        orientation,
        rect,
        ..current.clone()
    }
}

/// CR8 ET3: the first id of a rule's added shot (`template_rule_shots` is seeded so its ids start
/// here); a type container's rowid is far below it. Exact in JSON and TypeScript (< 2^53).
pub const RULE_SHOT_ID_BASE: i64 = 1 << 40;

/// One shot of a rule's sequence: a type container or an added shot.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Entry<'a> {
    Type(&'a Container),
    Added(&'a AddedShot),
}

impl Entry<'_> {
    pub(crate) fn id(&self) -> i64 {
        match self {
            Entry::Type(c) => c.id,
            Entry::Added(a) => a.id,
        }
    }
}

/// ET2 step 2 for one order: the base containers by `number`, each followed by the added shots
/// anchored after it (`None` = before the first) by `(rank, id)`; an unknown anchor goes last.
/// Left-out shots are still in the sequence.
fn sequence<'a>(
    base: &'a [Container],
    added: &'a [AddedShot],
    number: impl Fn(&Container) -> i64,
    place: impl Fn(&AddedShot) -> (Option<i64>, i64),
) -> Vec<Entry<'a>> {
    let mut types: Vec<&Container> = base.iter().collect();
    types.sort_by_key(|c| (number(c), c.id));
    let anchored = |anchor: Option<i64>| -> Vec<Entry<'a>> {
        let mut shots: Vec<&AddedShot> = added.iter().filter(|a| place(a).0 == anchor).collect();
        shots.sort_by_key(|a| (place(a).1, a.id));
        shots.into_iter().map(Entry::Added).collect()
    };
    let mut out = anchored(None);
    for c in &types {
        out.push(Entry::Type(c));
        out.extend(anchored(Some(c.id)));
    }
    let mut lost: Vec<&AddedShot> = added
        .iter()
        .filter(|a| {
            place(a)
                .0
                .is_some_and(|id| !base.iter().any(|c| c.id == id))
        })
        .collect();
    lost.sort_by_key(|a| (place(a).1, a.id));
    out.extend(lost.into_iter().map(Entry::Added));
    out
}

/// CR10 ET6: an order with the set's own list `own`: the ids of `own` that are shots of the set
/// (entries of `anchored`), in `own`'s order, each once; then every other shot in `anchored`'s
/// order (a shot added later goes at the end). Without a list: `anchored` unchanged.
fn own_sequence<'a>(anchored: Vec<Entry<'a>>, own: Option<&[i64]>) -> Vec<Entry<'a>> {
    let Some(own) = own else {
        return anchored;
    };
    let mut out: Vec<Entry<'a>> = Vec::with_capacity(anchored.len());
    for id in own {
        if out.iter().any(|e| e.id() == *id) {
            continue;
        }
        if let Some(entry) = anchored.iter().find(|e| e.id() == *id) {
            out.push(*entry);
        }
    }
    for entry in &anchored {
        if !out.iter().any(|e| e.id() == entry.id()) {
            out.push(*entry);
        }
    }
    out
}

/// ET2 step 2 (with CR10 ET6's own lists): the final and the shooting sequence of `base` under
/// `rule`, left-out shots included. The only order code: `effective`, the editor view and so every
/// session reader use it.
pub(crate) fn sequences<'a>(
    base: &'a Template,
    rule: &'a Rule,
) -> (Vec<Entry<'a>>, Vec<Entry<'a>>) {
    (
        own_sequence(
            sequence(
                &base.containers,
                &rule.added,
                |c| c.final_no,
                |a| (a.final_after, a.final_rank),
            ),
            rule.final_order.as_deref(),
        ),
        own_sequence(
            sequence(
                &base.containers,
                &rule.added,
                |c| c.shoot_no,
                |a| (a.shoot_after, a.shoot_rank),
            ),
            rule.shoot_order.as_deref(),
        ),
    )
}

/// ET2 step 3: the base presets with a change's stored fields in place.
pub fn changed_presets(base: &Presets, change: Option<&ShotChange>) -> Presets {
    let Some(change) = change else {
        return base.clone();
    };
    Presets {
        split: change.split.unwrap_or(base.split),
        shape: change.shape.unwrap_or(base.shape),
        zoom: change.zoom.unwrap_or(base.zoom),
        frame_position: change.frame_position.unwrap_or(base.frame_position),
        look: change.look.unwrap_or(base.look),
        cleanup: change
            .cleanup
            .clone()
            .unwrap_or_else(|| base.cleanup.clone()),
    }
}

/// An entry as a container of the rule (numbers left at 0). OP2 (CR20): the one place a set's own
/// example, name and description of a type shot enter the effective template (`example_path` is
/// left for the reader to present in the template's folder, as it does for every container).
pub(crate) fn entry_container(entry: Entry<'_>, rule: &Rule) -> Container {
    match entry {
        Entry::Type(c) => {
            let change = rule.changes.iter().find(|ch| ch.container_id == c.id);
            let own_example = change.and_then(|ch| ch.example_file.clone());
            Container {
                presets: changed_presets(&c.presets, change),
                final_no: 0,
                shoot_no: 0,
                example_path: if own_example.is_some() {
                    None
                } else {
                    c.example_path.clone()
                },
                example_file: own_example.or_else(|| c.example_file.clone()),
                name: change
                    .and_then(|ch| ch.name.clone())
                    .or_else(|| c.name.clone()),
                description: change
                    .and_then(|ch| ch.description.clone())
                    .or_else(|| c.description.clone()),
                ..c.clone()
            }
        }
        Entry::Added(a) => Container {
            id: a.id,
            final_no: 0,
            shoot_no: 0,
            example_file: a.example_file.clone(),
            example_path: a.example_path.clone(),
            presets: a.presets.clone(),
            name: a.name.clone(),
            description: a.description.clone(),
        },
    }
}

/// Whether the rule leaves this shot out.
pub(crate) fn left_out(rule: &Rule, id: i64) -> bool {
    rule.changes
        .iter()
        .any(|ch| ch.container_id == id && ch.left_out)
}

/// CR8 ET2: the effective template = the type's template with the rule applied. `None` → the
/// base unchanged. Type containers keep their ids, names and examples; numbers are 1…n in each
/// order; left-out shots are removed; changes of shots not in the base are ignored.
pub fn effective(base: &Template, rule: Option<&Rule>) -> Template {
    let Some(rule) = rule else {
        return Template {
            rule: None,
            ..base.clone()
        };
    };
    let (finals, shoots) = sequences(base, rule);
    let kept = |e: &&Entry<'_>| !left_out(rule, e.id());
    let shoot_no = |id: i64| -> i64 {
        shoots
            .iter()
            .filter(kept)
            .position(|e| e.id() == id)
            .map_or(0, |p| p as i64 + 1)
    };
    let containers = finals
        .iter()
        .filter(kept)
        .enumerate()
        .map(|(n, e)| Container {
            final_no: n as i64 + 1,
            shoot_no: shoot_no(e.id()),
            ..entry_container(*e, rule)
        })
        .collect();
    Template {
        id: base.id,
        item_type: base.item_type.clone(),
        containers,
        rule: Some(RuleInUse {
            id: rule.id,
            name: rule.name.clone().unwrap_or_else(|| rule.auto_name.clone()),
        }),
    }
}

#[cfg(test)]
mod tests {
    fn shaped(shape: Option<Shape>) -> Presets {
        Presets {
            split: false,
            shape,
            zoom: 0,
            frame_position: FramePosition::CENTRE,
            look: None,
            cleanup: None,
        }
    }
    fn ratio_near(value: Option<f64>, want: f64) -> bool {
        value.is_some_and(|v| (v - want).abs() < 1e-4)
    }

    /// LV2·C12(b): the PH6 ratio table.
    #[test]
    fn lv2_c12b_shot_ratio_follows_the_ph6_table() {
        let split = Presets {
            split: true,
            shape: Some(Shape::ThreeTwo),
            zoom: 20,
            frame_position: FramePosition::CENTRE,
            look: None,
            cleanup: None,
        };
        assert_eq!(shot_ratio(&split, Shape::Square), Some(2.0));
        assert!(ratio_near(
            shot_ratio(&shaped(Some(Shape::Square)), Shape::Original),
            1.0
        ));
        assert!(ratio_near(
            shot_ratio(&shaped(Some(Shape::FourFive)), Shape::Square),
            0.8
        ));
        assert!(ratio_near(
            shot_ratio(&shaped(Some(Shape::ThreeTwo)), Shape::Square),
            1.5
        ));
        assert!(ratio_near(
            shot_ratio(&shaped(Some(Shape::TwoThree)), Shape::Square),
            0.6667
        ));
        assert!(ratio_near(
            shot_ratio(&shaped(Some(Shape::SixteenNine)), Shape::Square),
            1.7778
        ));
        assert_eq!(
            shot_ratio(&shaped(Some(Shape::Original)), Shape::Square),
            None
        );
        assert_eq!(shot_ratio(&shaped(Some(Shape::Free)), Shape::Square), None);
        assert!(ratio_near(shot_ratio(&shaped(None), Shape::Square), 1.0));
    }

    use super::*;
    use crate::domain::composition::{Flip, Shape};
    use crate::mechanisms::composition::validate;

    #[test]
    fn t1_c4a_type_key() {
        assert_eq!(type_key("Dining chair"), "dining chair");
        assert_eq!(type_key("  STOL "), "stol");
        assert_eq!(type_key("Ö-stol"), "ö-stol");
    }

    fn chair() -> Vec<Container> {
        (1..=3)
            .map(|i| Container {
                id: i,
                final_no: i,
                shoot_no: [2, 1, 3][(i - 1) as usize],
                example_file: None,
                example_path: None,
                presets: Presets::default(),
                name: None,
                description: None,
            })
            .collect()
    }
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }
    fn rect_is(a: Rect, b: Rect) {
        close(a.x, b.x);
        close(a.y, b.y);
        close(a.w, b.w);
        close(a.h, b.h);
    }
    #[test]
    fn t2_c2a_shoot_to_final() {
        let containers = chair();
        assert!(
            matches!(expected(1,&containers), Expected::Main(c) if c.id == 2 && c.final_no == 2)
        );
        assert!(
            matches!(expected(2,&containers), Expected::Main(c) if c.id == 1 && c.final_no == 1)
        );
        assert!(
            matches!(expected(3,&containers), Expected::Main(c) if c.id == 3 && c.final_no == 3)
        );
        assert!(matches!(expected(4, &containers), Expected::Condition));
    }
    #[test]
    fn t2_c2b_zoom_centred() {
        rect_is(
            zoomed(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 1.0,
                    h: 1.0,
                },
                20,
                FramePosition::CENTRE,
            ),
            Rect {
                x: 0.1,
                y: 0.1,
                w: 0.8,
                h: 0.8,
            },
        );
        rect_is(
            zoomed(
                Rect {
                    x: 0.0,
                    y: 0.25,
                    w: 1.0,
                    h: 0.5,
                },
                50,
                FramePosition::CENTRE,
            ),
            Rect {
                x: 0.25,
                y: 0.375,
                w: 0.5,
                h: 0.25,
            },
        );
        let r = Rect {
            x: 0.1,
            y: 0.2,
            w: 0.3,
            h: 0.4,
        };
        rect_is(zoomed(r, 0, FramePosition::CENTRE), r);
    }
    #[test]
    fn t2_c2c_preset_values() {
        let frame = Frame { w: 6000, h: 4000 };
        let original = CompositionValues {
            kind: CompositionKind::Normal,
            shape: Shape::Original,
            orientation: Orientation::Named,
            quarter_turns: 0,
            flip: Flip::None,
            straighten: 0.0,
            rect: Rect {
                x: 0.0,
                y: 0.0,
                w: 1.0,
                h: 1.0,
            },
        };
        let split = preset_values(
            &Presets {
                split: true,
                shape: None,
                zoom: 20,
                frame_position: FramePosition::CENTRE,
                look: None,
                cleanup: None,
            },
            &original,
            frame,
        );
        assert_eq!(split.kind, CompositionKind::Split);
        rect_is(
            split.rect,
            Rect {
                x: 0.1,
                y: 0.2,
                w: 0.8,
                h: 0.6,
            },
        );
        assert!(validate(&split, frame, Default::default()).is_ok());
        let square = preset_values(
            &Presets {
                split: false,
                shape: Some(Shape::Square),
                zoom: 0,
                frame_position: FramePosition::CENTRE,
                look: None,
                cleanup: None,
            },
            &original,
            frame,
        );
        assert_eq!(square.kind, CompositionKind::Normal);
        assert_eq!(square.shape, Shape::Square);
        rect_is(
            square.rect,
            Rect {
                x: 1.0 / 6.0,
                y: 0.0,
                w: 2.0 / 3.0,
                h: 1.0,
            },
        );
    }

    fn cr8_container(id: i64, final_no: i64, shoot_no: i64, presets: Presets) -> Container {
        Container {
            id,
            final_no,
            shoot_no,
            example_file: None,
            example_path: None,
            presets,
            name: Some(format!("c{id}")),
            description: None,
        }
    }
    fn cr8_presets(split: bool, shape: Option<Shape>, zoom: u8) -> Presets {
        Presets {
            split,
            shape,
            zoom,
            frame_position: FramePosition::CENTRE,
            look: None,
            cleanup: None,
        }
    }
    /// The suite's `table`: A=1 "Front", B=2 "Side" (Square, zoom 30), C=3 "Detail".
    fn cr8_table() -> Template {
        Template {
            id: 7,
            item_type: "Table".into(),
            containers: vec![
                cr8_container(1, 1, 1, Presets::default()),
                cr8_container(2, 2, 2, cr8_presets(false, Some(Shape::Square), 30)),
                cr8_container(3, 3, 3, Presets::default()),
            ],
            rule: None,
        }
    }
    fn cr8_rule(changes: Vec<ShotChange>, added: Vec<AddedShot>) -> Rule {
        Rule {
            id: 5,
            template_id: 7,
            position: 1,
            name: None,
            auto_name: "Extensions is 2".into(),
            conditions: vec![],
            changes,
            added,
            final_order: None,
            shoot_order: None,
        }
    }
    fn cr8_added(
        id: i64,
        final_after: Option<i64>,
        final_rank: i64,
        shoot_after: Option<i64>,
        shoot_rank: i64,
    ) -> AddedShot {
        AddedShot {
            id,
            presets: cr8_presets(true, None, 0),
            final_after,
            final_rank,
            shoot_after,
            shoot_rank,
            ..AddedShot::default()
        }
    }
    /// `(id, final_no, shoot_no)` in container order.
    fn cr8_numbers(t: &Template) -> Vec<(i64, i64, i64)> {
        t.containers
            .iter()
            .map(|c| (c.id, c.final_no, c.shoot_no))
            .collect()
    }
    fn cr8_shoot_order(t: &Template) -> Vec<i64> {
        let mut c: Vec<_> = t.containers.iter().collect();
        c.sort_by_key(|c| c.shoot_no);
        c.into_iter().map(|c| c.id).collect()
    }

    #[test]
    fn cr8_c8a_no_rule_is_the_base() {
        let base = Template {
            id: 1,
            item_type: "Chair".into(),
            containers: vec![
                cr8_container(1, 1, 2, cr8_presets(true, None, 10)),
                cr8_container(2, 2, 1, Presets::default()),
                cr8_container(3, 3, 3, cr8_presets(false, Some(Shape::Square), 20)),
            ],
            rule: None,
        };
        let got = effective(&base, None);
        assert_eq!(got, base);
        assert_eq!(got.rule, None);
    }

    #[test]
    fn cr8_c8b_changes_and_added_shots() {
        let t = RULE_SHOT_ID_BASE + 1;
        let rule = cr8_rule(
            vec![ShotChange {
                container_id: 2,
                zoom: Some(10),
                ..ShotChange::default()
            }],
            vec![cr8_added(t, Some(1), 0, Some(3), 0)],
        );
        let got = effective(&cr8_table(), Some(&rule));
        assert_eq!(
            cr8_numbers(&got),
            vec![(1, 1, 1), (t, 2, 4), (2, 3, 2), (3, 4, 3)]
        );
        assert_eq!(
            got.containers[2].presets,
            cr8_presets(false, Some(Shape::Square), 10)
        );
        assert_eq!(got.containers[1].presets, cr8_presets(true, None, 0));
        assert_eq!(
            got.rule,
            Some(RuleInUse {
                id: 5,
                name: "Extensions is 2".into()
            })
        );
    }

    #[test]
    fn cr8_c8c_left_out_and_one_field_changed() {
        let moved = FramePosition { x: 0, y: 100 };
        let rule = cr8_rule(
            vec![
                ShotChange {
                    container_id: 3,
                    left_out: true,
                    ..ShotChange::default()
                },
                ShotChange {
                    container_id: 1,
                    frame_position: Some(moved),
                    ..ShotChange::default()
                },
            ],
            vec![],
        );
        let got = effective(&cr8_table(), Some(&rule));
        assert_eq!(cr8_numbers(&got), vec![(1, 1, 1), (2, 2, 2)]);
        let a = &got.containers[0].presets;
        assert_eq!((a.split, a.zoom, a.frame_position), (false, 0, moved));
        // The other fields follow the type's current values, whatever they are.
        let mut base = cr8_table();
        base.containers[0].presets = cr8_presets(true, None, 25);
        let a = &effective(&base, Some(&rule)).containers[0].presets;
        assert_eq!((a.split, a.zoom, a.frame_position), (true, 25, moved));
    }

    #[test]
    fn cr8_c8d_anchor_none_and_ranks() {
        let (u, v) = (RULE_SHOT_ID_BASE + 1, RULE_SHOT_ID_BASE + 2);
        let rule = cr8_rule(
            vec![],
            vec![
                cr8_added(u, None, 1, Some(2), 2),
                cr8_added(v, None, 0, Some(2), 1),
            ],
        );
        let got = effective(&cr8_table(), Some(&rule));
        let finals: Vec<i64> = got.containers.iter().map(|c| c.id).collect();
        assert_eq!(finals, vec![v, u, 1, 2, 3]);
        assert_eq!(cr8_shoot_order(&got), vec![1, 2, v, u, 3]);
    }

    #[test]
    fn cr8_c8e_unknown_anchor_last_and_missing_change_ignored() {
        let x = RULE_SHOT_ID_BASE + 1;
        let rule = cr8_rule(
            vec![ShotChange {
                container_id: 98,
                zoom: Some(40),
                ..ShotChange::default()
            }],
            vec![cr8_added(x, Some(99), 0, Some(99), 0)],
        );
        let got = effective(&cr8_table(), Some(&rule));
        let finals: Vec<i64> = got.containers.iter().map(|c| c.id).collect();
        assert_eq!(finals, vec![1, 2, 3, x]);
        assert_eq!(
            got.containers
                .iter()
                .map(|c| c.final_no)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
        assert!(got.containers.iter().all(|c| c.id != 98));
    }

    // CR10 ET6: the suite's set "Extensions is 2" — T added, final after A, shooting after C.
    const CR10_T: i64 = RULE_SHOT_ID_BASE + 1;
    fn cr10_rule(final_order: Option<Vec<i64>>, shoot_order: Option<Vec<i64>>) -> Rule {
        Rule {
            final_order,
            shoot_order,
            ..cr8_rule(vec![], vec![cr8_added(CR10_T, Some(1), 0, Some(3), 0)])
        }
    }
    fn cr10_ids(t: &Template) -> Vec<i64> {
        t.containers.iter().map(|c| c.id).collect()
    }

    #[test]
    fn cr10_c1a_own_final_order() {
        let (a, b, c, t) = (1, 2, 3, CR10_T);
        let got = effective(&cr8_table(), Some(&cr10_rule(Some(vec![c, a, t, b]), None)));
        assert_eq!(
            cr8_numbers(&got),
            vec![(c, 1, 3), (a, 2, 1), (t, 3, 4), (b, 4, 2)]
        );
    }

    #[test]
    fn cr10_c1b_own_shooting_order_only() {
        let (a, b, c, t) = (1, 2, 3, CR10_T);
        let got = effective(&cr8_table(), Some(&cr10_rule(None, Some(vec![t, c, b, a]))));
        assert_eq!(
            cr8_numbers(&got),
            vec![(a, 1, 4), (t, 2, 1), (b, 3, 3), (c, 4, 2)]
        );
    }

    #[test]
    fn cr10_c1c_a_shot_added_to_the_original_later_goes_last() {
        let (a, b, c, d, t) = (1, 2, 3, 4, CR10_T);
        let mut base = cr8_table();
        base.containers
            .push(cr8_container(d, 4, 4, Presets::default()));
        let got = effective(&base, Some(&cr10_rule(Some(vec![c, a, t, b]), None)));
        assert_eq!(cr10_ids(&got), vec![c, a, t, b, d]);
        assert_eq!(
            got.containers
                .iter()
                .map(|c| c.final_no)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5]
        );
        assert_eq!(got.containers[4].shoot_no, 5);
    }

    #[test]
    fn cr10_c1d_unknown_ids_and_repeats_are_dropped() {
        let (a, b, c, t) = (1, 2, 3, CR10_T);
        let got = effective(
            &cr8_table(),
            Some(&cr10_rule(Some(vec![c, 99, a, t, b, c]), None)),
        );
        assert_eq!(cr10_ids(&got), vec![c, a, t, b]);
        assert_eq!(
            got.containers
                .iter()
                .map(|c| c.final_no)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
    }

    #[test]
    fn cr10_c1e_a_left_out_shot_keeps_its_place_unnumbered() {
        let (a, b, c, t) = (1, 2, 3, CR10_T);
        let rule = Rule {
            changes: vec![ShotChange {
                container_id: b,
                left_out: true,
                ..ShotChange::default()
            }],
            ..cr10_rule(Some(vec![c, b, a, t]), None)
        };
        let got = effective(&cr8_table(), Some(&rule));
        assert_eq!(cr8_numbers(&got), vec![(c, 1, 2), (a, 2, 1), (t, 3, 3)]);
    }
}
