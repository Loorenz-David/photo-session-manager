use crate::{
    domain::measuring::{Page, PhaseName, Position, StepKind, StepView},
    mechanisms::values::canonical_decimal,
};
use serde_json::{Value as Json, json};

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

/// Next unfilled target strictly after `position`, with the current list's later entries first.
pub fn next_empty(steps: &[StepView], position: Position) -> Option<Position> {
    if let Some(step) = steps.get(position.step as usize)
        && step.available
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
                step: position.step,
                entry: Some(entry.index),
            });
        }
    }
    steps
        .iter()
        .enumerate()
        .skip(position.step as usize + 1)
        .find_map(|(i, step)| {
            if !step.available || has_value(step) {
                return None;
            }
            let entry = if step.kind == StepKind::DecimalList {
                step.entries.as_ref().and_then(|entries| {
                    entries
                        .iter()
                        .find(|e| !e.beyond_count && e.value.is_none())
                        .map(|e| e.index)
                })
            } else {
                None
            };
            Some(Position {
                step: i as u32,
                entry,
            })
        })
}

pub fn first_empty(steps: &[StepView]) -> Option<Position> {
    steps.iter().enumerate().find_map(|(i, step)| {
        if !step.available || has_value(step) {
            return None;
        }
        let entry = if step.kind == StepKind::DecimalList {
            step.entries.as_ref().and_then(|entries| {
                entries
                    .iter()
                    .find(|e| !e.beyond_count && e.value.is_none())
                    .map(|e| e.index)
            })
        } else {
            None
        };
        Some(Position {
            step: i as u32,
            entry,
        })
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    NoRun,
    Stored,
    BeforeArming,
    Properties,
    CountNeeded,
    AtDone,
    NothingLeft,
    NextCount,
    WriteNext(Position),
    BeforeReady,
    WriteCurrent(Position),
}

/// MC-MT7's ordered acceptance table. The caller advances its pause before asking.
pub fn decide(
    run: Option<(
        Page,
        PhaseName,
        Position,
        std::time::Instant,
        std::time::Instant,
    )>,
    origin: crate::domain::tape::ReadingOrigin,
    received: std::time::Instant,
    next: Option<Position>,
    next_is_unknown_list: bool,
) -> Decision {
    use crate::domain::tape::ReadingOrigin;
    let Some((page, phase, position, armed, ready)) = run else {
        return Decision::NoRun;
    };
    if origin == ReadingOrigin::Stored {
        return Decision::Stored;
    }
    if received < armed {
        return Decision::BeforeArming;
    }
    if page == Page::Properties {
        return Decision::Properties;
    }
    match phase {
        PhaseName::AskingCount => Decision::CountNeeded,
        PhaseName::AtDone => Decision::AtDone,
        PhaseName::Reviewing => match next {
            None => Decision::NothingLeft,
            Some(_) if next_is_unknown_list => Decision::NextCount,
            Some(p) => Decision::WriteNext(p),
        },
        PhaseName::Ready if received < ready => Decision::BeforeReady,
        PhaseName::Ready => Decision::WriteCurrent(position),
    }
}

pub fn pause_elapsed(now: std::time::Instant, until: std::time::Instant) -> bool {
    now >= until
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        attribute::{AiConfidence, AiStatus, Provenance, Value},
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
            kind: StepKind::Decimal,
            available,
            reason: None,
            value: value.map(str::to_owned),
            entries: None,
            count: None,
            count_key: None,
            drawing: None,
            measured: false,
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
    fn at(step: u32, entry: Option<u32>) -> Position {
        Position { step, entry }
    }

    #[test]
    fn next_empty_goes_forward_without_wrap() {
        let steps = [
            step(0, None, true),
            step(1, None, false),
            step(2, Some("2"), true),
            step(3, None, true),
        ];
        assert_eq!(next_empty(&steps, at(0, None)), Some(at(3, None)));
        assert_eq!(next_empty(&steps, at(3, None)), None);
        assert_eq!(next_empty(&steps, at(2, None)), Some(at(3, None)));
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
        assert_eq!(next_empty(&steps, at(0, Some(1))), Some(at(0, Some(2))));
        assert_eq!(next_empty(&steps, at(0, Some(2))), Some(at(0, Some(3))));
        // Past the count: the next step without a value.
        assert_eq!(next_empty(&steps, at(0, Some(3))), Some(at(1, None)));
        // A list of unknown count counts as without a value, with no entry yet.
        assert_eq!(next_empty(&steps, at(1, None)), Some(at(2, None)));
        // A full list (or count 0) has a value and is skipped.
        let full = [
            step(0, None, true),
            list(1, &["60", "61"], Some(2)),
            list(2, &[], Some(0)),
        ];
        assert_eq!(next_empty(&full, at(0, None)), None);
        assert_eq!(first_empty(&full), Some(at(0, None)));
        // Entries beyond the count are not targets and do not hide a missing one.
        assert!(has_value(&list(0, &["60", "61", "62"], Some(1))));
        assert!(!has_value(&list(0, &["60"], Some(2))));
    }

    #[test]
    fn acceptance_table_first_matching_row_wins() {
        let t = Instant::now();
        let p = at(0, None);
        let q = at(1, None);
        let later = t + Duration::from_millis(5);
        let run = |page, phase| Some((page, phase, p, t, t));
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
        let armed_later = Some((Page::Properties, PhaseName::Ready, p, later, later));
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
            decide(run(dims, PhaseName::AskingCount), live, t, Some(q), false),
            Decision::CountNeeded
        );
        // 6 at Done.
        assert_eq!(
            decide(run(dims, PhaseName::AtDone), live, t, Some(q), false),
            Decision::AtDone
        );
        // 7 reviewing, nothing left.
        assert_eq!(
            decide(run(dims, PhaseName::Reviewing), live, t, None, false),
            Decision::NothingLeft
        );
        // 8 reviewing, next is a list of unknown count.
        assert_eq!(
            decide(run(dims, PhaseName::Reviewing), live, t, Some(q), true),
            Decision::NextCount
        );
        // 9 reviewing, next empty q is written (never p).
        assert_eq!(
            decide(run(dims, PhaseName::Reviewing), live, t, Some(q), false),
            Decision::WriteNext(q)
        );
        // 10 ready, received before the step became ready.
        let ready_later = Some((dims, PhaseName::Ready, p, t, later));
        assert_eq!(
            decide(ready_later, live, t, Some(q), false),
            Decision::BeforeReady
        );
        // 11 ready: write the current step.
        assert_eq!(
            decide(ready_later, live, later, Some(q), false),
            Decision::WriteCurrent(p)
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
