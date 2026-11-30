//! PR (corrections master plan §5; 10G §11 rules 1, 3, 7): conditions on an item's properties, all
//! must hold, an empty property matches nothing, the narrowest matching rule wins. Pure; knows
//! nothing of templates, sessions or the store (10I will reuse it). Numbers are exact rationals of
//! i128 compared by cross-multiplication; an overflow holds nothing; no floating point.

use std::cmp::Ordering;

use serde_json::Value as Json;

use crate::domain::attribute::CoreType;
use crate::domain::property_rule::{Condition, ConditionState, Field, Properties, TestKind};
use crate::mechanisms::name_key::name_key;
use crate::mechanisms::sameness::{decimal, factor};
use crate::mechanisms::values::canonical_decimal;

/// The neutral unit names MC-A1 knows a factor for (`sameness.rs` `factor`).
const NEUTRAL_UNITS: [&str; 7] = ["mm", "cm", "m", "in", "g", "kg", "lb"];

/// PR1: the nine kinds a condition can test.
pub fn comparable(kind: CoreType) -> bool {
    use CoreType as T;
    matches!(
        kind,
        T::Choice
            | T::MultiChoice
            | T::Text
            | T::Boolean
            | T::Integer
            | T::Decimal
            | T::Rating
            | T::Dimension
            | T::Weight
    )
}

fn numeric(kind: CoreType) -> bool {
    use CoreType as T;
    matches!(
        kind,
        T::Integer | T::Decimal | T::Rating | T::Dimension | T::Weight
    )
}

fn measured(kind: CoreType) -> bool {
    matches!(kind, CoreType::Dimension | CoreType::Weight)
}

/// PR1: the tests a kind offers.
pub fn fits(kind: CoreType, test: TestKind) -> bool {
    use CoreType as T;
    match kind {
        T::Choice | T::MultiChoice | T::Text => test == TestKind::AnyOf,
        T::Boolean => matches!(test, TestKind::Yes | TestKind::No),
        _ if numeric(kind) => matches!(
            test,
            TestKind::Is | TestKind::AtLeast | TestKind::AtMost | TestKind::Between
        ),
        _ => false,
    }
}

/// PR4 on the condition alone (the field, when there is one, already checked).
fn complete(c: &Condition) -> bool {
    if !fits(c.kind, c.test) {
        return false;
    }
    match c.test {
        TestKind::AnyOf => !c.values.is_empty() && c.values.iter().all(|v| !v.trim().is_empty()),
        TestKind::Yes | TestKind::No => true,
        TestKind::Is | TestKind::AtLeast | TestKind::AtMost | TestKind::Between => {
            let count = if c.test == TestKind::Between { 2 } else { 1 };
            c.values.len() == count
                && c.values
                    .iter()
                    .all(|v| canonical_decimal(v).as_deref() == Some(v.as_str()))
                && (!measured(c.kind) || c.unit.as_deref().is_some_and(|u| !u.is_empty()))
        }
    }
}

fn state_of(c: &Condition, field: Option<&Field>) -> ConditionState {
    let Some(field) = field else {
        return ConditionState::Unavailable;
    };
    if field.definition.key != c.key
        || field.definition.integration != c.integration
        || field.definition.core_type != c.kind
    {
        return ConditionState::Unavailable;
    }
    if complete(c) {
        ConditionState::Ready
    } else {
        ConditionState::Incomplete
    }
}

/// PR4: `Unavailable` (not a field of the type's form, or of another kind now), `Incomplete` (the
/// test does not fit, a value is missing or not canonical, no unit), else `Ready`.
pub fn state(c: &Condition, p: &Properties) -> ConditionState {
    state_of(c, p.get(&c.key))
}

/// A rational with a positive denominator.
type Ratio = (i128, i128);

fn compare(a: Ratio, b: Ratio) -> Option<Ordering> {
    Some(a.0.checked_mul(b.1)?.cmp(&b.0.checked_mul(a.1)?))
}

fn scale(a: Ratio, by: Ratio) -> Option<Ratio> {
    Some((a.0.checked_mul(by.0)?, a.1.checked_mul(by.1)?))
}

/// The neutral name (`mm`, `kg` …) whose `unit_names` entry is `code`.
fn neutral<'a>(field: &'a Field, code: &str) -> Option<&'a str> {
    let names = field.definition.validations.get("unit_names")?;
    NEUTRAL_UNITS
        .into_iter()
        .find(|name| names.get(*name).and_then(Json::as_str) == Some(code))
}

/// The value's number in the condition's unit's terms: the pair (value, bound scale) to compare
/// against bounds. For a measurement in another unit both sides are scaled to the smallest unit
/// by MC-A1's factors; a unit without a factor gives `None`.
fn number(c: &Condition, field: &Field, value: &Json) -> Option<(Ratio, Ratio)> {
    let one = (1, 1);
    match c.kind {
        CoreType::Integer => Some(((i128::from(value.as_i64()?), 1), one)),
        CoreType::Decimal => Some((decimal(value.as_str()?)?, one)),
        CoreType::Rating => Some((decimal(value.get("value")?.as_str()?)?, one)),
        CoreType::Dimension | CoreType::Weight => {
            let n = decimal(value.get("value")?.as_str()?)?;
            let unit = value.get("unit")?.as_str()?;
            let wanted = c.unit.as_deref()?;
            if unit == wanted {
                return Some((n, one));
            }
            let from = factor(c.kind, neutral(field, unit)?)?;
            let to = factor(c.kind, neutral(field, wanted)?)?;
            Some((scale(n, from)?, to))
        }
        _ => None,
    }
}

fn holds_number(c: &Condition, field: &Field, value: &Json) -> Option<bool> {
    let (v, bound_scale) = number(c, field, value)?;
    let bound = |text: &str| -> Option<Ratio> { scale(decimal(text)?, bound_scale) };
    let first = bound(c.values.first()?)?;
    let at = compare(v, first)?;
    Some(match c.test {
        TestKind::Is => at == Ordering::Equal,
        TestKind::AtLeast => at != Ordering::Less,
        TestKind::AtMost => at != Ordering::Greater,
        TestKind::Between => {
            let second = bound(c.values.get(1)?)?;
            let other = compare(v, second)?;
            (at != Ordering::Less && other != Ordering::Greater)
                || (other != Ordering::Less && at != Ordering::Greater)
        }
        _ => false,
    })
}

fn holds_field(c: &Condition, field: &Field) -> bool {
    if state_of(c, Some(field)) != ConditionState::Ready {
        return false;
    }
    let Some(value) = field.value.as_ref() else {
        return false;
    };
    match c.test {
        TestKind::AnyOf => match c.kind {
            CoreType::Choice => value
                .as_str()
                .is_some_and(|v| c.values.iter().any(|w| w == v)),
            CoreType::Text => value.as_str().is_some_and(|v| {
                let key = name_key(v);
                c.values.iter().any(|w| name_key(w) == key)
            }),
            CoreType::MultiChoice => value.as_array().is_some_and(|items| {
                items
                    .iter()
                    .filter_map(Json::as_str)
                    .any(|v| c.values.iter().any(|w| w == v))
            }),
            _ => false,
        },
        TestKind::Yes => value.as_bool() == Some(true),
        TestKind::No => value.as_bool() == Some(false),
        _ => holds_number(c, field, value).unwrap_or(false),
    }
}

/// PR3, PR4: the condition holds for the properties. Anything unknown or incomplete holds nothing.
pub fn holds(c: &Condition, p: &Properties) -> bool {
    p.get(&c.key).is_some_and(|field| holds_field(c, field))
}

/// PR5: at least one condition, and every one holds.
pub fn matches(conditions: &[Condition], p: &Properties) -> bool {
    !conditions.is_empty() && conditions.iter().all(|c| holds(c, p))
}

/// PR5: among the matching candidates, the one with the most conditions; a tie goes to the lower
/// index (higher in the list); none matches → `None`.
pub fn choose(candidates: &[&[Condition]], p: &Properties) -> Option<usize> {
    let mut best: Option<(usize, usize)> = None;
    for (index, conditions) in candidates.iter().enumerate() {
        if matches(conditions, p) && best.is_none_or(|(_, most)| conditions.len() > most) {
            best = Some((index, conditions.len()));
        }
    }
    best.map(|(index, _)| index)
}

/// PR6: the condition as words, `None` unless it is `Ready`.
pub fn condition_text(c: &Condition, field: Option<&Field>) -> Option<String> {
    if state_of(c, field) != ConditionState::Ready {
        return None;
    }
    let field = field?;
    let label = &field.definition.label;
    let unit = if measured(c.kind) {
        let code = c.unit.as_deref().unwrap_or_default();
        format!(" {}", neutral(field, code).unwrap_or(code))
    } else {
        String::new()
    };
    let first = c.values.first().map(String::as_str).unwrap_or_default();
    Some(match c.test {
        TestKind::AnyOf => format!("{label} is {}", c.values.join(" or ")),
        TestKind::Yes => format!("{label} is yes"),
        TestKind::No => format!("{label} is no"),
        TestKind::Is => format!("{label} is {first}{unit}"),
        TestKind::AtLeast => format!("{label} at least {first}{unit}"),
        TestKind::AtMost => format!("{label} at most {first}{unit}"),
        TestKind::Between => {
            let second = c.values.get(1).map(String::as_str).unwrap_or_default();
            format!("{label} {first}–{second}{unit}")
        }
    })
}

/// PR6: the ready conditions' texts joined by " and ", or "New set" when none is ready (CR10).
pub fn rule_text(conditions: &[Condition], p: &Properties) -> String {
    let texts: Vec<String> = conditions
        .iter()
        .filter_map(|c| condition_text(c, p.get(&c.key)))
        .collect();
    if texts.is_empty() {
        "New set".to_owned()
    } else {
        texts.join(" and ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::attribute::{AttributeGroup, Definition};
    use serde_json::json;

    fn def(
        key: &str,
        label: &str,
        kind: CoreType,
        choices: &[&str],
        validations: Json,
    ) -> Definition {
        Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: label.into(),
            core_type: kind,
            choices: choices.iter().map(|c| (*c).to_owned()).collect(),
            validations,
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        }
    }

    fn definitions() -> Vec<Definition> {
        vec![
            def(
                "custom.extensions",
                "Extensions",
                CoreType::Integer,
                &[],
                json!({}),
            ),
            def(
                "custom.table_shape",
                "Shape",
                CoreType::Choice,
                &["Round", "Square", "Oval"],
                json!({}),
            ),
            def(
                "custom.quantity",
                "Quantity",
                CoreType::Integer,
                &[],
                json!({}),
            ),
            def(
                "custom.width",
                "Width",
                CoreType::Dimension,
                &[],
                json!({"units": ["CENTIMETERS", "MILLIMETERS"], "unit_names": {"cm": "CENTIMETERS", "mm": "MILLIMETERS"}}),
            ),
            def(
                "custom.folding",
                "Folding",
                CoreType::Boolean,
                &[],
                json!({}),
            ),
            def("custom.notes", "Notes", CoreType::Textarea, &[], json!({})),
            def(
                "custom.colours",
                "Colours",
                CoreType::MultiChoice,
                &["Black", "Oak", "White"],
                json!({}),
            ),
            def("custom.model", "Model", CoreType::Text, &[], json!({})),
            def("custom.depth", "Depth", CoreType::Decimal, &[], json!({})),
            def("custom.grade", "Grade", CoreType::Rating, &[], json!({})),
            def(
                "custom.weight",
                "Weight",
                CoreType::Weight,
                &[],
                json!({"units": ["KILOGRAMS", "POUNDS"], "unit_names": {"kg": "KILOGRAMS", "lb": "POUNDS"}}),
            ),
        ]
    }

    fn definition(key: &str) -> Definition {
        definitions()
            .into_iter()
            .find(|d| d.key == format!("custom.{key}"))
            .expect("fixture definition")
    }

    /// Properties with every fixture field empty, then `values` set.
    fn props(values: &[(&str, Json)]) -> Properties {
        let mut p: Properties = definitions()
            .into_iter()
            .map(|d| {
                (
                    d.key.clone(),
                    Field {
                        definition: d,
                        value: None,
                    },
                )
            })
            .collect();
        for (key, value) in values {
            p.get_mut(&format!("custom.{key}"))
                .expect("fixture key")
                .value = Some(value.clone());
        }
        p
    }

    fn c(key: &str, test: TestKind, values: &[&str], unit: Option<&str>) -> Condition {
        Condition {
            integration: "shopify".into(),
            key: format!("custom.{key}"),
            kind: definition(key).core_type,
            test,
            values: values.iter().map(|v| (*v).to_owned()).collect(),
            unit: unit.map(str::to_owned),
        }
    }

    fn holds_with(cond: &Condition, key: &str, value: Json) -> bool {
        holds(cond, &props(&[(key, value)]))
    }

    #[test]
    fn cr8_c1a_choice_is_any_of_holds() {
        let cond = c("table_shape", TestKind::AnyOf, &["Round"], None);
        assert!(holds_with(&cond, "table_shape", json!("Round")));
    }

    #[test]
    fn cr8_c1b_choice_other_option_does_not_hold() {
        let cond = c("table_shape", TestKind::AnyOf, &["Round"], None);
        assert!(!holds_with(&cond, "table_shape", json!("Square")));
    }

    #[test]
    fn cr8_c1c_several_values_are_or() {
        let cond = c("table_shape", TestKind::AnyOf, &["Round", "Oval"], None);
        assert!(holds_with(&cond, "table_shape", json!("Oval")));
        assert!(!holds_with(&cond, "table_shape", json!("Square")));
    }

    #[test]
    fn cr8_c1d_multi_choice_holds_on_any_element() {
        let cond = c("colours", TestKind::AnyOf, &["Oak"], None);
        assert!(holds_with(&cond, "colours", json!(["Black", "Oak"])));
        assert!(!holds_with(&cond, "colours", json!(["Black", "White"])));
    }

    #[test]
    fn cr8_c1e_text_compares_by_name_key() {
        let cond = c("model", TestKind::AnyOf, &["Round table"], None);
        assert!(holds_with(&cond, "model", json!("  round TABLE ")));
        assert!(!holds_with(&cond, "model", json!("Round tables")));
    }

    #[test]
    fn cr8_c2a_yes() {
        let cond = c("folding", TestKind::Yes, &[], None);
        assert!(holds_with(&cond, "folding", json!(true)));
        assert!(!holds_with(&cond, "folding", json!(false)));
    }

    #[test]
    fn cr8_c2b_no() {
        let cond = c("folding", TestKind::No, &[], None);
        assert!(holds_with(&cond, "folding", json!(false)));
        assert!(!holds_with(&cond, "folding", json!(true)));
    }

    #[test]
    fn cr8_c3a_number_is() {
        let cond = c("extensions", TestKind::Is, &["2"], None);
        assert!(holds_with(&cond, "extensions", json!(2)));
        assert!(!holds_with(&cond, "extensions", json!(1)));
        assert!(!holds_with(&cond, "extensions", json!(3)));
    }

    #[test]
    fn cr8_c3b_at_least_inclusive() {
        let cond = c("quantity", TestKind::AtLeast, &["7"], None);
        assert!(holds_with(&cond, "quantity", json!(7)));
        assert!(!holds_with(&cond, "quantity", json!(6)));
    }

    #[test]
    fn cr8_c3c_at_most_inclusive() {
        let cond = c("quantity", TestKind::AtMost, &["12"], None);
        assert!(holds_with(&cond, "quantity", json!(12)));
        assert!(!holds_with(&cond, "quantity", json!(13)));
    }

    #[test]
    fn cr8_c3d_between_inclusive() {
        let cond = c("quantity", TestKind::Between, &["7", "12"], None);
        let got: Vec<bool> = [6, 7, 12, 13]
            .into_iter()
            .map(|n| holds_with(&cond, "quantity", json!(n)))
            .collect();
        assert_eq!(got, vec![false, true, true, false]);
    }

    #[test]
    fn cr8_c3e_between_bounds_in_either_order() {
        let cond = c("quantity", TestKind::Between, &["12", "7"], None);
        assert!(holds_with(&cond, "quantity", json!(9)));
    }

    #[test]
    fn cr8_c3f_exact_decimals_and_rating_value() {
        let depth = c("depth", TestKind::Is, &["2.5"], None);
        assert!(holds_with(&depth, "depth", json!("2.5")));
        assert!(!holds_with(&depth, "depth", json!("2.51")));
        let grade = c("grade", TestKind::AtLeast, &["4"], None);
        assert!(holds_with(
            &grade,
            "grade",
            json!({"max": "5", "min": "1", "value": "4.5"})
        ));
    }

    #[test]
    fn cr8_c4a_unit_converted_by_unit_names() {
        let cond = c("width", TestKind::AtLeast, &["120"], Some("CENTIMETERS"));
        assert!(holds_with(
            &cond,
            "width",
            json!({"unit": "MILLIMETERS", "value": "1200"})
        ));
        assert!(!holds_with(
            &cond,
            "width",
            json!({"unit": "CENTIMETERS", "value": "119.9"})
        ));
    }

    #[test]
    fn cr8_c4b_unit_without_factor_holds_nothing() {
        let cond = c("width", TestKind::AtLeast, &["120"], Some("CENTIMETERS"));
        assert!(!holds_with(
            &cond,
            "width",
            json!({"unit": "INCHES", "value": "60"})
        ));
    }

    #[test]
    fn cr8_c4c_weight_exact_factors() {
        let cond = c(
            "weight",
            TestKind::AtMost,
            &["0.45359237"],
            Some("KILOGRAMS"),
        );
        assert!(holds_with(
            &cond,
            "weight",
            json!({"unit": "POUNDS", "value": "1"})
        ));
        assert!(!holds_with(
            &cond,
            "weight",
            json!({"unit": "POUNDS", "value": "1.0001"})
        ));
    }

    #[test]
    fn cr8_c5a_key_not_in_the_form_is_unavailable() {
        let cond = c("extensions", TestKind::Is, &["2"], None);
        let mut p = props(&[("extensions", json!(2))]);
        p.remove("custom.extensions");
        assert!(!holds(&cond, &p));
        assert_eq!(state(&cond, &p), ConditionState::Unavailable);
    }

    #[test]
    fn cr8_c5b_empty_value_holds_nothing() {
        let cond = c("extensions", TestKind::Is, &["2"], None);
        let p = props(&[]);
        assert!(!holds(&cond, &p));
        assert_eq!(state(&cond, &p), ConditionState::Ready);
    }

    #[test]
    fn cr8_c5c_kind_changed_is_unavailable() {
        let cond = c("extensions", TestKind::Is, &["2"], None);
        let mut p = props(&[]);
        let field = p.get_mut("custom.extensions").expect("field");
        field.definition.core_type = CoreType::Decimal;
        field.value = Some(json!("2"));
        assert!(!holds(&cond, &p));
        assert_eq!(state(&cond, &p), ConditionState::Unavailable);
    }

    #[test]
    fn cr8_c5d_incomplete_or_not_fitting_is_incomplete() {
        let cases = [
            (
                c("extensions", TestKind::Is, &[], None),
                "extensions",
                json!(2),
            ),
            (
                c("quantity", TestKind::Between, &["7"], None),
                "quantity",
                json!(9),
            ),
            (
                c("extensions", TestKind::AnyOf, &["2"], None),
                "extensions",
                json!(2),
            ),
        ];
        for (cond, key, value) in cases {
            let p = props(&[(key, value)]);
            assert!(!holds(&cond, &p), "{cond:?}");
            assert_eq!(state(&cond, &p), ConditionState::Incomplete, "{cond:?}");
        }
    }

    #[test]
    fn cr8_c6a_all_conditions_must_hold() {
        let rule = [
            c("extensions", TestKind::Is, &["2"], None),
            c("table_shape", TestKind::AnyOf, &["Round"], None),
        ];
        assert!(matches(
            &rule,
            &props(&[("extensions", json!(2)), ("table_shape", json!("Round"))])
        ));
        assert!(!matches(
            &rule,
            &props(&[("extensions", json!(2)), ("table_shape", json!("Square"))])
        ));
    }

    #[test]
    fn cr8_c6b_no_condition_matches_nothing() {
        assert!(!matches(
            &[],
            &props(&[("extensions", json!(2)), ("table_shape", json!("Round"))])
        ));
    }

    fn two_round() -> Properties {
        props(&[("extensions", json!(2)), ("table_shape", json!("Round"))])
    }

    #[test]
    fn cr8_c7a_most_conditions_wins() {
        let narrow = [
            c("extensions", TestKind::Is, &["2"], None),
            c("table_shape", TestKind::AnyOf, &["Round"], None),
        ];
        let wide = [c("extensions", TestKind::Is, &["2"], None)];
        assert_eq!(choose(&[&wide, &narrow], &two_round()), Some(1));
    }

    #[test]
    fn cr8_c7b_tie_goes_to_the_higher() {
        let round = [c("table_shape", TestKind::AnyOf, &["Round"], None)];
        let two = [c("extensions", TestKind::Is, &["2"], None)];
        let first = [&round[..], &two[..]];
        assert_eq!(choose(&first, &two_round()), Some(0));
        let swapped = [&two[..], &round[..]];
        let chosen = choose(&swapped, &two_round());
        assert_eq!(chosen, Some(0));
        assert_eq!(swapped[chosen.unwrap_or(9)], &two[..]);
    }

    #[test]
    fn cr8_c7c_no_match_is_none() {
        let narrow = [
            c("extensions", TestKind::Is, &["2"], None),
            c("table_shape", TestKind::AnyOf, &["Round"], None),
        ];
        let one = [c("extensions", TestKind::Is, &["1"], None)];
        let p = props(&[("extensions", json!(2)), ("table_shape", json!("Square"))]);
        assert_eq!(choose(&[&narrow, &one], &p), None);
    }

    #[test]
    fn cr8_c7d_rule_text_from_conditions() {
        let conditions = [
            c("extensions", TestKind::Is, &["2"], None),
            c("table_shape", TestKind::AnyOf, &["Round", "Oval"], None),
            c("quantity", TestKind::Between, &["7", "12"], None),
            c("width", TestKind::AtLeast, &["120"], Some("CENTIMETERS")),
            c("folding", TestKind::Yes, &[], None),
        ];
        assert_eq!(
            rule_text(&conditions, &props(&[])),
            "Extensions is 2 and Shape is Round or Oval and Quantity 7–12 and Width at least 120 cm and Folding is yes"
        );
        assert_eq!(
            rule_text(&[c("extensions", TestKind::Is, &[], None)], &props(&[])),
            "New set"
        );
    }
}
