use crate::{
    domain::{
        attribute::{CoreType, FormField},
        dimension_guide::{DimensionGuide, GuideDimension},
        measuring::{Page, PhaseName, Position, RunOrigin, SequencePage, StepKind, StepView},
    },
    mechanisms::{
        drawing_size::{self, FieldValues, ViewSize},
        values::canonical_decimal,
    },
};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

/// 10I §11 and D-R1: only a live, valid, nonempty stored value fills a set field.
pub fn property_filled(value: Option<&crate::domain::attribute::Value>) -> bool {
    let Some(value) = value.filter(|v| v.is_live() && v.valid) else {
        return false;
    };
    match value.json() {
        None | Some(Json::Null) => false,
        Some(Json::String(s)) => !s.trim().is_empty(),
        Some(Json::Array(a)) => !a.is_empty(),
        Some(_) => true,
    }
}

/// MC-MT3 (owner 2026-12-12, D44; hardware check D43): the tape's micrometres are first rounded to the
/// whole millimetre its display shows (half up), then to the **nearest** whole centimetre — a
/// millimetre digit of 0–4 rounds down, 5–9 up (605 mm → 61, 604 mm → 60). The T1M sends fractions of a
/// millimetre the display never shows (600 062 µm while it reads 600 mm). Integer arithmetic; `um ≥ 0`.
pub fn cm_from_um(um: i64) -> i64 {
    let mm = (um + 500) / 1_000;
    (mm + 5) / 10
}

/// MC-MT10's value forms: the JSON handed to the attribute service for `value` (a reading's
/// whole centimetres, or a typed number already canonical). A list entry is one-based; writing
/// entry `i` replaces it when `i <= |L|`, appends it when `i = |L| + 1`, and is refused past that
/// (no gaps, MC-MT8). Not a length kind → `None`.
pub fn reading_value(
    kind: StepKind,
    value: &str,
    stored: Option<&[String]>,
    entry: Option<u32>,
) -> Option<Json> {
    let value = value.to_owned();
    match kind {
        StepKind::Decimal => Some(Json::String(value)),
        StepKind::Dimension => Some(json!({"value": value, "unit": "cm"})),
        StepKind::DecimalList => {
            let mut list = stored.unwrap_or_default().to_vec();
            let index = entry?.checked_sub(1)? as usize;
            if index < list.len() {
                list[index] = value;
            } else if index == list.len() {
                list.push(value);
            } else {
                return None;
            }
            Some(json!(list))
        }
        StepKind::Other => None,
    }
}

pub fn typed_number(text: &str) -> Option<String> {
    let normalized = text.trim().replace(',', ".");
    let value = canonical_decimal(&normalized)?;
    (!value.starts_with('-') && !text.trim().starts_with('-')).then_some(value)
}

pub fn display(stored: Option<&Json>, kind: StepKind) -> Option<String> {
    match kind {
        StepKind::Decimal | StepKind::Other => stored?.as_str().map(str::to_owned),
        StepKind::Dimension => {
            let value = stored?.get("value")?.as_str()?;
            match stored?.get("unit").and_then(Json::as_str) {
                Some(unit) if unit != "cm" => Some(format!("{value} {unit}")),
                _ => Some(value.to_owned()),
            }
        }
        StepKind::DecimalList => None,
    }
}

pub fn has_value(step: &StepView) -> bool {
    if !step.available {
        return false;
    }
    if step.kind == StepKind::DecimalList {
        let Some(count) = step.count else {
            return false;
        };
        return step.entries.as_ref().is_some_and(|entries| {
            entries
                .iter()
                .filter(|e| !e.beyond_count && e.value.is_some())
                .count()
                >= count as usize
        });
    }
    step.value.is_some()
}

/// MC-MT7 "unavailable", the one answer to "can the run write this dimension": its step's kind and
/// the reason it cannot be measured (`None` = available). `field` is the item's form field of the
/// dimension's key.
pub fn availability(
    dimension: &GuideDimension,
    field: Option<&FormField>,
) -> (StepKind, Option<&'static str>) {
    let kind = field.map_or(StepKind::Other, |f| match f.definition.core_type {
        CoreType::Decimal => StepKind::Decimal,
        CoreType::DecimalList => StepKind::DecimalList,
        CoreType::Dimension => StepKind::Dimension,
        _ => StepKind::Other,
    });
    let reason = if dimension.field_missing {
        Some("This field is not in the shop")
    } else if field.is_none() {
        Some("Not in this item's form: add it with Customize fields")
    } else if kind == StepKind::Other {
        Some("Not a length field")
    } else if kind == StepKind::Dimension
        && field.is_some_and(|f| {
            f.definition
                .validations
                .get("units")
                .and_then(Json::as_array)
                .is_some_and(|u| !u.iter().any(|v| v.as_str() == Some("cm")))
        })
    {
        Some("This field has no cm unit")
    } else {
        None
    };
    (kind, reason)
}

/// MC-MT16 "measuring field": the dimensions of the type's guide in the Original or in any set
/// (`sets`: each set's own dimensions, in the template's order) that the run can write. One per
/// attribute key, the Original's definition first, then the first set's; in the order MC-MT17
/// gives dimensions outside the effective guide (Original position, set, position, key).
pub fn measuring_fields(
    original: &[GuideDimension],
    sets: &[Vec<GuideDimension>],
    fields: &[FormField],
) -> Vec<GuideDimension> {
    let mut found: Vec<GuideDimension> = Vec::new();
    for source in std::iter::once(original).chain(sets.iter().map(Vec::as_slice)) {
        let mut source: Vec<&GuideDimension> = source.iter().collect();
        source.sort_by(|a, b| (a.position, &a.attribute_key).cmp(&(b.position, &b.attribute_key)));
        for dimension in source {
            if !found
                .iter()
                .any(|d| d.attribute_key == dimension.attribute_key)
            {
                found.push(dimension.clone());
            }
        }
    }
    found.retain(|d| {
        let field = fields.iter().find(|f| f.definition.key == d.attribute_key);
        availability(d, field).1.is_none()
    });
    found
}

/// MC-MT17: the list's steps, in order. The effective guide's dimensions (one per key, the first
/// definition) and every measuring field that is a condition key; the condition dimensions first,
/// and in both parts the effective guide's order before the dimensions outside it.
pub fn ordered_steps(
    effective: &[GuideDimension],
    measuring: &[GuideDimension],
    condition_keys: &[String],
) -> Vec<GuideDimension> {
    let is_condition = |d: &GuideDimension| condition_keys.contains(&d.attribute_key);
    let mut all: Vec<GuideDimension> = Vec::new();
    for dimension in effective
        .iter()
        .chain(measuring.iter().filter(|d| is_condition(d)))
    {
        if !all
            .iter()
            .any(|d| d.attribute_key == dimension.attribute_key)
        {
            all.push(dimension.clone());
        }
    }
    let (mut first, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(is_condition);
    first.extend(rest);
    first
}

/// MC-MT19: the keys Open session needs, by what "filled" means for each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequiredKeys {
    /// Fields a drawing's size is made of: filled above 0 (`drawing_size::size_filled`).
    pub sizes: BTreeSet<String>,
    /// Measuring fields of the sets' conditions: any valid value, 0 included.
    pub conditions: BTreeSet<String>,
}

impl RequiredKeys {
    pub fn contains(&self, key: &str) -> bool {
        self.sizes.contains(key) || self.conditions.contains(key)
    }
}

/// MC-MT19 required keys: every measuring field that is a condition key, and every field the
/// Drawn at of an exported view names, sum members included. A view whose size is not confirmed on
/// the effective guide (PC-3) cannot be sized and gives none.
pub fn required_keys(
    effective: &DimensionGuide,
    measuring: &[GuideDimension],
    condition_keys: &[String],
) -> RequiredKeys {
    let no_values = FieldValues::default();
    RequiredKeys {
        sizes: drawing_size::exported_views(effective)
            .into_iter()
            .filter(|v| drawing_size::view_size(effective, v, &no_values) != ViewSize::NotSet)
            .filter_map(|v| v.drawn_at.as_ref())
            .flat_map(|d| d.horizontal.iter().chain(&d.vertical).cloned())
            .collect(),
        conditions: measuring
            .iter()
            .map(|d| d.attribute_key.clone())
            .filter(|key| condition_keys.contains(key))
            .collect(),
    }
}

/// MC-MT19 blocking: the keys of the steps that are required, not filled and available, in the
/// list's order. A step the run cannot write never blocks: nobody could fill it here.
pub fn blocking(steps: &[StepView], required: &RequiredKeys, values: &FieldValues) -> Vec<String> {
    steps
        .iter()
        .filter(|s| s.available)
        .filter(|s| {
            if required.sizes.contains(&s.key) {
                drawing_size::size_filled(&s.key, values).is_none()
            } else {
                required.conditions.contains(&s.key) && !has_value(s)
            }
        })
        .map(|s| s.key.clone())
        .collect()
}

/// MC-MT15's pages, first match: Properties when it is needed (MC-MT16), Dimensions while an
/// available step is empty or blocks, else the session.
pub fn sequence_page(needs_properties: bool, steps: &[StepView]) -> SequencePage {
    if needs_properties {
        SequencePage::Properties
    } else if steps
        .iter()
        .any(|s| s.available && (s.blocks || !has_value(s)))
    {
        SequencePage::Dimensions
    } else {
        SequencePage::Session
    }
}

/// The place to stand on `step` when it is entered as an empty one, if it is available and empty.
fn empty_target(step: &StepView) -> Option<Position> {
    if !step.available || has_value(step) {
        return None;
    }
    let entry = (step.kind == StepKind::DecimalList)
        .then(|| {
            step.entries.as_ref().and_then(|entries| {
                entries
                    .iter()
                    .find(|e| !e.beyond_count && e.value.is_none())
                    .map(|e| e.index)
            })
        })
        .flatten();
    Some(Position {
        key: step.key.clone(),
        entry,
    })
}

/// The place to stand on a step the run returns to at the end (MC-MT18): one that joined late and
/// is empty, or, for New session, one that blocks Open session (it may hold a size of 0).
fn return_target(step: &StepView, origin: RunOrigin) -> Option<Position> {
    let blocks = step.blocks && origin == RunOrigin::NewSession;
    if !step.late && !blocks {
        return None;
    }
    empty_target(step).or_else(|| {
        blocks.then(|| Position {
            key: step.key.clone(),
            entry: (step.kind == StepKind::DecimalList).then_some(1),
        })
    })
}

/// MC-MT18 next empty from the place `start` (an index in `steps`): forward from it, then the first
/// step from the top the run returns to. `late_only`: the run is already past the forward part.
pub fn next_from(
    steps: &[StepView],
    start: usize,
    late_only: bool,
    origin: RunOrigin,
) -> Option<Position> {
    let forward = (!late_only)
        .then(|| steps.iter().skip(start).find_map(empty_target))
        .flatten();
    forward.or_else(|| steps.iter().find_map(|s| return_target(s, origin)))
}

/// MC-MT7 and MC-MT18: the next unfilled target after `position` — the later missing entries of its
/// own list, then forward without wrap, then the first step the run returns to (joined late, or
/// blocking Open session), never the step just left. From a step reached that way: its own list,
/// then only the other ones.
pub fn next_empty(steps: &[StepView], position: &Position, origin: RunOrigin) -> Option<Position> {
    let at = steps.iter().position(|s| s.key == position.key)?;
    let step = &steps[at];
    if step.available
        && step.kind == StepKind::DecimalList
        && let Some(count) = step.count
    {
        let after = position.entry.unwrap_or(0);
        if let Some(entry) = step.entries.as_ref().and_then(|entries| {
            entries
                .iter()
                .find(|e| e.index > after && e.index <= count && e.value.is_none())
        }) {
            return Some(Position {
                key: position.key.clone(),
                entry: Some(entry.index),
            });
        }
    }
    let forward = (!step.late)
        .then(|| steps.iter().skip(at + 1).find_map(empty_target))
        .flatten();
    forward.or_else(|| {
        steps
            .iter()
            .filter(|s| s.key != position.key)
            .find_map(|s| return_target(s, origin))
    })
}

pub fn first_empty(steps: &[StepView]) -> Option<Position> {
    steps.iter().find_map(empty_target)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    NoRun,
    Stored,
    BeforeArming,
    Properties,
    CountNeeded,
    AtDone,
    NothingLeft,
    NextCount(Position),
    WriteNext(Position),
    BeforeReady,
    /// MC-MT18: a quick press right after the list changed; it was meant for another step.
    StepsChanged,
    WriteCurrent,
}

/// What `decide` reads of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunState {
    pub page: Page,
    pub phase: PhaseName,
    pub armed: std::time::Instant,
    pub ready_since: std::time::Instant,
    /// Set while the step became ready by a change of the list (MC-MT18's 500 ms).
    pub steps_changed_until: Option<std::time::Instant>,
}

/// MC-MT7's ordered acceptance table. The caller advances its pause before asking.
pub fn decide(
    run: Option<RunState>,
    origin: crate::domain::tape::ReadingOrigin,
    received: std::time::Instant,
    next: Option<Position>,
    next_is_unknown_list: bool,
) -> Decision {
    use crate::domain::tape::ReadingOrigin;
    let Some(run) = run else {
        return Decision::NoRun;
    };
    if origin == ReadingOrigin::Stored {
        return Decision::Stored;
    }
    if received < run.armed {
        return Decision::BeforeArming;
    }
    if run.page == Page::Properties {
        return Decision::Properties;
    }
    match run.phase {
        PhaseName::AskingCount => Decision::CountNeeded,
        PhaseName::AtDone => Decision::AtDone,
        PhaseName::Reviewing => match next {
            None => Decision::NothingLeft,
            Some(p) if next_is_unknown_list => Decision::NextCount(p),
            Some(p) => Decision::WriteNext(p),
        },
        PhaseName::Ready if received < run.ready_since => {
            if run
                .steps_changed_until
                .is_some_and(|until| received < until)
            {
                Decision::StepsChanged
            } else {
                Decision::BeforeReady
            }
        }
        PhaseName::Ready => Decision::WriteCurrent,
    }
}

pub fn pause_elapsed(now: std::time::Instant, until: std::time::Instant) -> bool {
    now >= until
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        attribute::{
            AiConfidence, AiStatus, AttributeGroup, CoreType, Definition, Provenance, Value,
        },
        dimension_guide::{DrawnAt, GuideView},
        measuring::*,
        tape::ReadingOrigin,
    };
    use std::time::{Duration, Instant};

    fn stored(json: &str) -> Value {
        Value {
            item_id: 1,
            key: "material".into(),
            value: json.into(),
            valid: true,
            provenance: Provenance::Human,
            ai_confidence: None,
            ai_status: None,
            ai_reason: None,
            ai_sources: None,
            ai_prior: None,
            ai_evidence: None,
            updated_at: 1,
        }
    }

    #[test]
    fn ucf_c1a_nonempty_values_are_filled() {
        for json in ["\"oak\"", "3", "0", "false", "[\"a\"]", "{\"w\":1}", "12.5"] {
            assert!(property_filled(Some(&stored(json))), "{json}");
        }
    }

    #[test]
    fn ucf_c1b_absent_and_empty_values_are_not_filled() {
        assert!(!property_filled(None));
        for json in ["null", "\"\"", "\"   \"", "[]"] {
            assert!(!property_filled(Some(&stored(json))), "{json}");
        }
        let mut cleared = stored("\"oak\"");
        cleared.ai_status = Some(AiStatus::Cleared);
        assert!(!property_filled(Some(&cleared)));
    }

    #[test]
    fn ucf_c1c_ai_suggestion_counts_but_invalid_value_does_not() {
        let mut ai = stored("\"oak\"");
        ai.provenance = Provenance::Ai;
        ai.ai_status = Some(AiStatus::Suggested);
        ai.ai_confidence = Some(AiConfidence::Low);
        assert!(property_filled(Some(&ai)));
        ai.valid = false;
        assert!(!property_filled(Some(&ai)));
    }

    fn step(index: u32, value: Option<&str>, available: bool) -> StepView {
        StepView {
            index,
            dimension_id: index as i64,
            key: index.to_string(),
            label: index.to_string(),
            hint: None,
            required: true,
            blocks: false,
            kind: StepKind::Decimal,
            available,
            reason: None,
            value: value.map(str::to_owned),
            entries: None,
            count: None,
            count_key: None,
            drawing: None,
            measured: false,
            chooses_set: false,
            late: false,
        }
    }
    fn list(index: u32, values: &[&str], count: Option<u32>) -> StepView {
        let shown = count.unwrap_or(0).max(values.len() as u32);
        StepView {
            kind: StepKind::DecimalList,
            value: None,
            count,
            entries: Some(
                (1..=shown)
                    .map(|i| EntryView {
                        index: i,
                        value: values.get(i as usize - 1).map(|v| v.to_string()),
                        beyond_count: count.is_some_and(|n| i > n),
                    })
                    .collect(),
            ),
            ..step(index, None, true)
        }
    }
    const TOOL: RunOrigin = RunOrigin::Tool;
    /// The step at `step` (its key is its number here).
    fn at(step: u32, entry: Option<u32>) -> Position {
        Position {
            key: step.to_string(),
            entry,
        }
    }

    #[test]
    fn next_empty_goes_forward_without_wrap() {
        let steps = [
            step(0, None, true),
            step(1, None, false),
            step(2, Some("2"), true),
            step(3, None, true),
        ];
        assert_eq!(next_empty(&steps, &at(0, None), TOOL), Some(at(3, None)));
        assert_eq!(next_empty(&steps, &at(3, None), TOOL), None);
        assert_eq!(next_empty(&steps, &at(2, None), TOOL), Some(at(3, None)));
        assert_eq!(first_empty(&steps), Some(at(0, None)));
    }

    #[test]
    fn next_empty_fills_the_own_list_before_later_steps() {
        let steps = [
            list(0, &["60"], Some(3)),
            step(1, None, true),
            list(2, &[], None),
        ];
        // Own list's later missing entries first.
        assert_eq!(
            next_empty(&steps, &at(0, Some(1)), TOOL),
            Some(at(0, Some(2)))
        );
        assert_eq!(
            next_empty(&steps, &at(0, Some(2)), TOOL),
            Some(at(0, Some(3)))
        );
        // Past the count: the next step without a value.
        assert_eq!(next_empty(&steps, &at(0, Some(3)), TOOL), Some(at(1, None)));
        // A list of unknown count counts as without a value, with no entry yet.
        assert_eq!(next_empty(&steps, &at(1, None), TOOL), Some(at(2, None)));
        // A full list (or count 0) has a value and is skipped.
        let full = [
            step(0, None, true),
            list(1, &["60", "61"], Some(2)),
            list(2, &[], Some(0)),
        ];
        assert_eq!(next_empty(&full, &at(0, None), TOOL), None);
        assert_eq!(first_empty(&full), Some(at(0, None)));
        // Entries beyond the count are not targets and do not hide a missing one.
        assert!(has_value(&list(0, &["60", "61", "62"], Some(1))));
        assert!(!has_value(&list(0, &["60"], Some(2))));
    }

    #[test]
    fn next_empty_reaches_late_steps_last_and_skipped_ones_never() {
        let late = |index| StepView {
            late: true,
            ..step(index, None, true)
        };
        // 1 joined above, 2 was skipped on purpose, the run stands on 3; 4 is filled.
        let steps = [
            step(0, Some("1"), true),
            late(1),
            step(2, None, true),
            step(3, Some("3"), true),
            step(4, Some("4"), true),
        ];
        assert_eq!(next_empty(&steps, &at(3, None), TOOL), Some(at(1, None)));
        // Reached as a late step: not forward to the skipped one, only to another late one.
        assert_eq!(next_empty(&steps, &at(1, None), TOOL), None);
        let two = [late(0), late(1), step(2, None, true)];
        assert_eq!(next_empty(&two, &at(1, None), TOOL), Some(at(0, None)));
        // Forward comes first.
        let ahead = [late(0), step(1, Some("1"), true), step(2, None, true)];
        assert_eq!(next_empty(&ahead, &at(1, None), TOOL), Some(at(2, None)));
    }

    fn dimension(id: i64, position: i64, key: &str) -> GuideDimension {
        GuideDimension {
            id,
            item_type: "table".into(),
            position,
            attribute_key: key.into(),
            label: None,
            hint: None,
            required: true,
            field_missing: false,
            count_key: None,
        }
    }
    fn field(key: &str, core_type: CoreType) -> FormField {
        FormField {
            definition: Definition {
                integration: "shopify".into(),
                key: key.into(),
                label: key.into(),
                core_type,
                choices: Vec::new(),
                validations: json!({}),
                group: AttributeGroup::Details,
                description: None,
                writable: true,
            },
            value: None,
            is_default: false,
            is_severity: false,
            selected: None,
            default: None,
            saved: Vec::new(),
        }
    }
    fn ids(dimensions: &[GuideDimension]) -> Vec<(i64, &str)> {
        dimensions
            .iter()
            .map(|d| (d.id, d.attribute_key.as_str()))
            .collect()
    }

    #[test]
    fn measuring_fields_are_the_writable_dimensions_of_the_original_and_every_set() {
        let original = [dimension(2, 1, "depth"), dimension(1, 0, "width")];
        let sets = [
            vec![dimension(11, 3, "rail"), dimension(10, 2, "seat")],
            vec![
                dimension(20, 2, "width"),
                dimension(21, 2, "arm"),
                dimension(22, 3, "material"),
            ],
        ];
        let fields = [
            field("width", CoreType::Decimal),
            field("depth", CoreType::Decimal),
            field("seat", CoreType::Decimal),
            field("arm", CoreType::DecimalList),
            field("material", CoreType::Text),
        ];
        // "rail" has no form field and "material" is text: the run cannot write them.
        assert_eq!(
            ids(&measuring_fields(&original, &sets, &fields)),
            vec![(1, "width"), (2, "depth"), (10, "seat"), (21, "arm")]
        );
    }

    #[test]
    fn ordered_steps_put_condition_dimensions_first() {
        let effective = [
            dimension(1, 0, "height"),
            dimension(2, 1, "width"),
            dimension(3, 2, "seat"),
            dimension(9, 3, "width"),
        ];
        let measuring = [
            dimension(1, 0, "height"),
            dimension(5, 1, "depth"),
            dimension(2, 1, "width"),
            dimension(7, 4, "arm"),
            dimension(8, 5, "rail"),
        ];
        let conditions = ["arm", "depth", "width", "shape"].map(str::to_owned);
        // One "width" (the first definition); "rail" is no condition and not in the guide.
        assert_eq!(
            ids(&ordered_steps(&effective, &measuring, &conditions)),
            vec![
                (2, "width"),
                (5, "depth"),
                (7, "arm"),
                (1, "height"),
                (3, "seat")
            ]
        );
    }

    #[test]
    fn ds12_next_empty_returns_to_what_blocks_open_session() {
        let blocks = |step: StepView| StepView {
            blocks: true,
            ..step
        };
        // 0 blocks and was skipped, 1 is optional and was skipped, 2 holds a size of 0.
        let steps = [
            blocks(step(0, None, true)),
            step(1, None, true),
            blocks(step(2, Some("0"), true)),
            step(3, Some("3"), true),
        ];
        let new = RunOrigin::NewSession;
        assert_eq!(next_empty(&steps, &at(3, None), new), Some(at(0, None)));
        assert_eq!(next_empty(&steps, &at(3, None), TOOL), None);
        // Forward still comes first, and the step just left is not returned to.
        assert_eq!(next_empty(&steps, &at(0, None), new), Some(at(1, None)));
        assert_eq!(
            next_empty(&steps[2..], &at(2, None), new),
            None,
            "a size of 0 just written"
        );
        // Reached at the end: only the others that block, not the optional one below it.
        let mut reached = steps.clone();
        reached[0].late = true;
        assert_eq!(next_empty(&reached, &at(0, None), new), Some(at(2, None)));
        assert_eq!(next_from(&steps, 3, false, new), Some(at(0, None)));
    }

    #[test]
    fn ds12_the_sequence_opens_the_first_page_with_something_to_fill() {
        let filled = [step(0, Some("1"), true), step(1, None, false)];
        assert_eq!(sequence_page(true, &filled), SequencePage::Properties);
        assert_eq!(sequence_page(false, &filled), SequencePage::Session);
        assert_eq!(sequence_page(false, &[]), SequencePage::Session);
        let optional = StepView {
            required: false,
            ..step(1, None, true)
        };
        assert_eq!(sequence_page(false, &[optional]), SequencePage::Dimensions);
        // A size of 0 is a value, but not one a drawing can use.
        let zero = StepView {
            blocks: true,
            ..step(0, Some("0"), true)
        };
        assert_eq!(sequence_page(false, &[zero]), SequencePage::Dimensions);
    }

    #[test]
    fn ds12_required_keys_come_from_the_conditions_and_the_sized_views() {
        let view = |id, container, detail_of, horizontal: &[&str], vertical: &[&str]| GuideView {
            id,
            item_type: "table".into(),
            position: id,
            name: id.to_string(),
            container_id: container,
            detail_of,
            drawn_at: Some(DrawnAt {
                horizontal: horizontal.iter().map(|k| (*k).to_owned()).collect(),
                vertical: vertical.iter().map(|k| (*k).to_owned()).collect(),
            }),
        };
        let mut guide = DimensionGuide::empty("table");
        guide.dimensions = ["width", "leaf", "height", "depth", "seat", "rail"]
            .iter()
            .enumerate()
            .map(|(i, key)| dimension(i as i64, i as i64, key))
            .collect();
        guide.views = vec![
            view(1, Some(1), None, &["width", "leaf"], &["height"]),
            // Names a field the guide does not have: not confirmed (PC-3).
            view(2, Some(2), None, &["depth"], &["gone"]),
            // Not exported: no shot, and a detail.
            view(3, None, None, &["seat"], &["height"]),
            view(4, Some(4), Some(1), &["rail"], &["height"]),
        ];
        let measuring = [dimension(8, 8, "arm"), dimension(9, 9, "seat")];
        let required = required_keys(
            &guide,
            &measuring,
            &["arm".to_owned(), "material".to_owned()],
        );
        let keys = |set: &BTreeSet<String>| set.iter().cloned().collect::<Vec<_>>();
        assert_eq!(keys(&required.sizes), ["height", "leaf", "width"]);
        assert_eq!(keys(&required.conditions), ["arm"]);
    }

    #[test]
    fn ds12_blocking_is_required_not_filled_and_available() {
        let required = RequiredKeys {
            sizes: ["0", "1", "2", "3"].map(str::to_owned).into(),
            conditions: ["4", "5"].map(str::to_owned).into(),
        };
        let steps = [
            step(0, Some("0"), true),
            list(1, &[], Some(0)),
            step(2, None, false),
            step(3, Some("45"), true),
            step(4, Some("0"), true),
            step(5, None, true),
            step(6, None, true),
        ];
        let mut values = FieldValues::default();
        values.values.insert("0".into(), json!("0"));
        values.values.insert("3".into(), json!("45"));
        values.counts.insert("1".into(), json!(0));
        // A size of 0 blocks; a list of none, a condition of 0 and what cannot be filled do not.
        assert_eq!(blocking(&steps, &required, &values), ["0", "5"]);
    }

    #[test]
    fn acceptance_table_first_matching_row_wins() {
        let t = Instant::now();
        let q = at(1, None);
        let later = t + Duration::from_millis(5);
        let state = |page, phase, armed, ready_since, steps_changed_until| {
            Some(RunState {
                page,
                phase,
                armed,
                ready_since,
                steps_changed_until,
            })
        };
        let run = |page, phase| state(page, phase, t, t, None);
        let live = ReadingOrigin::Live;
        let dims = Page::Dimensions;
        // 1 no run (even a stored reading).
        assert_eq!(
            decide(None, ReadingOrigin::Stored, t, None, false),
            Decision::NoRun
        );
        // 2 stored beats every later row.
        assert_eq!(
            decide(
                run(Page::Properties, PhaseName::Ready),
                ReadingOrigin::Stored,
                t,
                None,
                false
            ),
            Decision::Stored
        );
        // 3 received before arming beats the page.
        let armed_later = state(Page::Properties, PhaseName::Ready, later, later, None);
        assert_eq!(
            decide(armed_later, live, t, None, false),
            Decision::BeforeArming
        );
        // 4 Properties.
        assert_eq!(
            decide(
                run(Page::Properties, PhaseName::Ready),
                live,
                t,
                None,
                false
            ),
            Decision::Properties
        );
        // 5 asking a count.
        assert_eq!(
            decide(
                run(dims, PhaseName::AskingCount),
                live,
                t,
                Some(q.clone()),
                false
            ),
            Decision::CountNeeded
        );
        // 6 at Done.
        assert_eq!(
            decide(
                run(dims, PhaseName::AtDone),
                live,
                t,
                Some(q.clone()),
                false
            ),
            Decision::AtDone
        );
        // 7 reviewing, nothing left.
        assert_eq!(
            decide(run(dims, PhaseName::Reviewing), live, t, None, false),
            Decision::NothingLeft
        );
        // 8 reviewing, next is a list of unknown count.
        assert_eq!(
            decide(
                run(dims, PhaseName::Reviewing),
                live,
                t,
                Some(q.clone()),
                true
            ),
            Decision::NextCount(q.clone())
        );
        // 9 reviewing, next empty q is written (never p).
        assert_eq!(
            decide(
                run(dims, PhaseName::Reviewing),
                live,
                t,
                Some(q.clone()),
                false
            ),
            Decision::WriteNext(q.clone())
        );
        // 10 ready, received before the step became ready.
        let ready_later = state(dims, PhaseName::Ready, t, later, None);
        assert_eq!(
            decide(ready_later, live, t, Some(q.clone()), false),
            Decision::BeforeReady
        );
        // 10 the same, because the list changed: said, until that moment has passed.
        let changed = state(dims, PhaseName::Ready, t, later, Some(later));
        assert_eq!(
            decide(changed, live, t, None, false),
            Decision::StepsChanged
        );
        assert_eq!(
            decide(changed, live, later, None, false),
            Decision::WriteCurrent
        );
        // 11 ready: write the current step.
        assert_eq!(
            decide(ready_later, live, later, Some(q.clone()), false),
            Decision::WriteCurrent
        );
    }

    #[test]
    fn review_pause_ends_at_exactly_500_ms() {
        let t = Instant::now();
        let until = t + Duration::from_millis(500);
        assert!(!pause_elapsed(t + Duration::from_millis(499), until));
        assert!(pause_elapsed(until, until));
    }

    #[test]
    fn forms_and_numbers() {
        // D44: rounded to the display's whole millimetre first, then to the nearest whole centimetre
        // (0–4 mm down, 5–9 mm up).
        assert_eq!(
            [
                1_203_500, 1_200_000, 605_000, 604_000, 604_500, 600_500, 1, 0
            ]
            .map(cm_from_um),
            [120, 120, 61, 60, 61, 60, 0, 0]
        );
        // The owner's hardware check (T1M V1.4.11, 2026-12-12): what the tape sent → what was measured.
        assert_eq!(
            [
                699_955, 650_417, 600_062, 549_982, 500_047, 450_237, 399_764, 350_028, 300_212,
                249_862, 199_802, 150_211, 100_101, 49_944, 59_808, 50_019, 40_139, 30_000, 19_913,
                9_750, 0,
            ]
            .map(cm_from_um),
            [
                70, 65, 60, 55, 50, 45, 40, 35, 30, 25, 20, 15, 10, 5, 6, 5, 4, 3, 2, 1, 0
            ]
        );
        assert_eq!(
            reading_value(StepKind::Decimal, "121", None, None),
            Some(json!("121"))
        );
        assert_eq!(
            reading_value(StepKind::Dimension, "121", None, None),
            Some(json!({"value":"121","unit":"cm"}))
        );
        let stored = ["60".to_string(), "61".to_string()];
        assert_eq!(
            reading_value(StepKind::DecimalList, "70", Some(&stored), Some(3)),
            Some(json!(["60", "61", "70"]))
        );
        assert_eq!(
            reading_value(StepKind::DecimalList, "70", Some(&stored), Some(1)),
            Some(json!(["70", "61"]))
        );
        assert_eq!(
            reading_value(StepKind::DecimalList, "70", Some(&stored), Some(4)),
            None
        );
        assert_eq!(reading_value(StepKind::Other, "70", None, None), None);
        assert_eq!(typed_number("45,5"), Some("45.5".into()));
        assert_eq!(typed_number("1e3"), None);
        assert_eq!(typed_number("-0.1"), None);
        assert_eq!(typed_number("abc"), None);
        assert_eq!(typed_number(""), None);
        assert_eq!(
            display(
                Some(&json!({"value": "12", "unit": "in"})),
                StepKind::Dimension
            )
            .as_deref(),
            Some("12 in")
        );
        assert_eq!(
            display(
                Some(&json!({"value": "121", "unit": "cm"})),
                StepKind::Dimension
            )
            .as_deref(),
            Some("121")
        );
    }
}
