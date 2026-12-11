//! PR (corrections master plan §5; 10G §11 rules 1, 3, 7): conditions on an item's properties, all
//! must hold, an empty property matches nothing, the narrowest matching rule wins. Pure; knows
//! nothing of templates, sessions or the store (10I will reuse it). CR11 (PR v7): every kind but
//! the photo list is comparable and `any_of` fits each with one rule per kind. Numbers are exact
//! rationals of i128 compared by cross-multiplication; an overflow holds nothing; no floating point.

use std::cmp::Ordering;

use serde_json::Value as Json;

use crate::domain::attribute::{CoreType, Definition};
use crate::domain::property_rule::{Condition, ConditionState, Field, Properties, TestKind};
use crate::mechanisms::name_key::name_key;
use crate::mechanisms::sameness::{decimal, factor};
use crate::mechanisms::values::{canonical_decimal, canonical_json};

/// The neutral unit names MC-A1 knows a factor for (`sameness.rs` `factor`).
const NEUTRAL_UNITS: [&str; 7] = ["mm", "cm", "m", "in", "g", "kg", "lb"];

/// PR1 (v7): every kind but the photo list can be tested.
pub fn comparable(kind: CoreType) -> bool {
    kind != CoreType::MediaList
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

/// NC2 (CR19): the six tests that compare a number.
fn number_test(test: TestKind) -> bool {
    matches!(
        test,
        TestKind::Is
            | TestKind::GreaterThan
            | TestKind::LessThan
            | TestKind::AtLeast
            | TestKind::AtMost
            | TestKind::Between
    )
}

/// PR1 (v7), NC2 (CR19): the tests a kind offers. `any_of` fits every comparable kind; booleans
/// keep the stored `yes`/`no` tests; numbers and `choice`/`text` (compared as numbers) take the six
/// number tests.
pub fn fits(kind: CoreType, test: TestKind) -> bool {
    use CoreType as T;
    match kind {
        T::MediaList => false,
        T::Boolean => matches!(test, TestKind::AnyOf | TestKind::Yes | TestKind::No),
        T::Choice | T::Text => test == TestKind::AnyOf || number_test(test),
        // LC2 (a): a list of decimals takes `any_of` and the six number tests.
        T::DecimalList => test == TestKind::AnyOf || number_test(test),
        _ if numeric(kind) => test == TestKind::AnyOf || number_test(test),
        _ => test == TestKind::AnyOf,
    }
}

/// RE1 (v7): a typed number as a canonical decimal: trimmed, one `,` read as the decimal sign.
pub fn number_text(text: &str) -> Option<String> {
    let text = text.trim();
    let text = if text.matches(',').count() == 1 {
        text.replacen(',', ".", 1)
    } else {
        text.to_owned()
    };
    canonical_decimal(&text)
}

/// NC5 (CR19): texts that are all numbers (`number_text` parses each); none → false.
pub fn numeric_texts<'a>(texts: impl IntoIterator<Item = &'a str>) -> bool {
    let mut any = false;
    for text in texts {
        if number_text(text).is_none() {
            return false;
        }
        any = true;
    }
    any
}

fn canonical(v: &str) -> bool {
    canonical_decimal(v).as_deref() == Some(v)
}

/// PR4 on the condition alone (the field, when there is one, already checked).
fn complete(c: &Condition) -> bool {
    if !fits(c.kind, c.test) {
        return false;
    }
    match c.test {
        TestKind::AnyOf => {
            !c.values.is_empty()
                && c.values.iter().all(|v| match c.kind {
                    CoreType::Boolean => v == "yes" || v == "no",
                    CoreType::Money => canonical(v),
                    // LC2 (b): a list's `any_of` values are compared as numbers (`50.0` = `50`).
                    CoreType::DecimalList => canonical_decimal(v).is_some(),
                    kind if numeric(kind) => canonical(v),
                    _ => !v.trim().is_empty(),
                })
                && (!measured(c.kind) || c.unit.as_deref().is_some_and(|u| !u.is_empty()))
        }
        TestKind::Yes | TestKind::No => true,
        TestKind::Is
        | TestKind::AtLeast
        | TestKind::AtMost
        | TestKind::Between
        | TestKind::GreaterThan
        | TestKind::LessThan => {
            let count = if c.test == TestKind::Between { 2 } else { 1 };
            c.values.len() == count
                && c.values.iter().all(|v| canonical(v))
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
    neutral_of(&field.definition, code)
}

/// The neutral name (`mm`, `kg` …) of the definition's `unit_names` whose entry is `code`.
fn neutral_of(definition: &Definition, code: &str) -> Option<&'static str> {
    let names = definition.validations.get("unit_names")?;
    NEUTRAL_UNITS
        .into_iter()
        .find(|name| names.get(*name).and_then(Json::as_str) == Some(code))
}

/// CU3 (CR25): `text` (a number typed in `from`) in the unit `to`: v × factor(from) ÷ factor(to)
/// with MC-A1's factors found through the definition's `unit_names`, as an exact rational written
/// as a canonical decimal — exact when it ends within 4 fraction digits, else rounded half away
/// from zero at 4. `None` when `text` is not a number, the kind is not measured, or either unit
/// has no factor (the caller keeps the value as typed).
pub fn convert_measure(
    kind: CoreType,
    definition: &Definition,
    text: &str,
    from: &str,
    to: &str,
) -> Option<String> {
    if !measured(kind) {
        return None;
    }
    let n = decimal(&number_text(text)?)?;
    let from = factor(kind, neutral_of(definition, from)?)?;
    let to = factor(kind, neutral_of(definition, to)?)?;
    let num = n.0.checked_mul(from.0)?.checked_mul(to.1)?;
    let den = n.1.checked_mul(from.1)?.checked_mul(to.0)?;
    if den <= 0 {
        return None;
    }
    let scaled = num.checked_mul(10_000)?;
    let mut q = scaled.abs() / den;
    if 2 * (scaled.abs() % den) >= den {
        q += 1;
    }
    let sign = if scaled < 0 { "-" } else { "" };
    canonical_decimal(&format!("{sign}{}.{:04}", q / 10_000, q % 10_000))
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
        // NC4 (CR19): a choice or text value is a number when it is a string `number_text` reads.
        CoreType::Choice | CoreType::Text => Some((decimal(&number_text(value.as_str()?)?)?, one)),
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
    if c.test == TestKind::AnyOf {
        // PR3 (v7): each value compared as `is`.
        for text in &c.values {
            if compare(v, bound(text)?)? == Ordering::Equal {
                return Some(true);
            }
        }
        return Some(false);
    }
    let first = bound(c.values.first()?)?;
    let at = compare(v, first)?;
    Some(match c.test {
        TestKind::Is => at == Ordering::Equal,
        TestKind::AtLeast => at != Ordering::Less,
        TestKind::AtMost => at != Ordering::Greater,
        TestKind::GreaterThan => at == Ordering::Greater,
        TestKind::LessThan => at == Ordering::Less,
        TestKind::Between => {
            let second = bound(c.values.get(1)?)?;
            let other = compare(v, second)?;
            (at != Ordering::Less && other != Ordering::Greater)
                || (other != Ordering::Less && at != Ordering::Greater)
        }
        _ => false,
    })
}

/// One of the values by `name_key` (PR3 v7, the name rule).
fn among(text: &str, values: &[String]) -> bool {
    let key = name_key(text);
    values.iter().any(|w| name_key(w) == key)
}

/// PR3 (v7): `any_of`, one rule per kind.
fn holds_any_of(c: &Condition, field: &Field, value: &Json) -> bool {
    use CoreType as T;
    match c.kind {
        T::Choice | T::Text | T::Textarea | T::RichText | T::Url | T::Color | T::Date => {
            value.as_str().is_some_and(|v| among(v, &c.values))
        }
        T::MultiChoice | T::Tags => value.as_array().is_some_and(|items| {
            items
                .iter()
                .filter_map(Json::as_str)
                .any(|v| among(v, &c.values))
        }),
        T::Reference => match value.as_str() {
            Some(text) => among(text, &c.values),
            None => among(&canonical_json(value), &c.values),
        },
        T::Boolean => match value.as_bool() {
            Some(true) => c.values.iter().any(|v| v == "yes"),
            Some(false) => c.values.iter().any(|v| v == "no"),
            None => false,
        },
        T::Money => holds_money(c, value).unwrap_or(false),
        kind if numeric(kind) => holds_number(c, field, value).unwrap_or(false),
        _ => false,
    }
}

/// PR3 (v7): the amount equals one value exactly; the currency is not compared.
fn holds_money(c: &Condition, value: &Json) -> Option<bool> {
    let amount = decimal(value.get("amount")?.as_str()?)?;
    for text in &c.values {
        if compare(amount, decimal(text)?)? == Ordering::Equal {
            return Some(true);
        }
    }
    Some(false)
}

/// LC2 (b): a list holds when any entry, read as a decimal, passes the test (`any_of`: equals one
/// of the values as numbers); an empty list or a non-list passes none.
fn holds_list(c: &Condition, field: &Field, value: &Json) -> bool {
    let Some(entries) = value.as_array() else {
        return false;
    };
    let as_decimal = Condition {
        kind: CoreType::Decimal,
        ..c.clone()
    };
    entries
        .iter()
        .any(|entry| holds_number(&as_decimal, field, entry).unwrap_or(false))
}

fn holds_field(c: &Condition, field: &Field) -> bool {
    if state_of(c, Some(field)) != ConditionState::Ready {
        return false;
    }
    let Some(value) = field.value.as_ref() else {
        return false;
    };
    if c.kind == CoreType::DecimalList {
        return holds_list(c, field, value);
    }
    match c.test {
        TestKind::AnyOf => holds_any_of(c, field, value),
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
        TestKind::AnyOf => format!("{label} is {}{unit}", c.values.join(" or ")),
        TestKind::Yes => format!("{label} is yes"),
        TestKind::No => format!("{label} is no"),
        TestKind::Is => format!("{label} is {first}{unit}"),
        TestKind::AtLeast => format!("{label} at least {first}{unit}"),
        TestKind::AtMost => format!("{label} at most {first}{unit}"),
        TestKind::GreaterThan => format!("{label} is greater than {first}{unit}"),
        TestKind::LessThan => format!("{label} is less than {first}{unit}"),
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
            // CR11: one definition per further kind.
            def("custom.title", "Title", CoreType::Text, &[], json!({})),
            def("custom.story", "Story", CoreType::RichText, &[], json!({})),
            def("custom.link", "Link", CoreType::Url, &[], json!({})),
            def("custom.colour", "Colour", CoreType::Color, &[], json!({})),
            def("custom.made", "Made", CoreType::Date, &[], json!({})),
            def("custom.ref", "Ref", CoreType::Reference, &[], json!({})),
            def("custom.tags", "Tags", CoreType::Tags, &[], json!({})),
            def(
                "custom.wood",
                "Wood",
                CoreType::MultiChoice,
                &["Oak", "Teak"],
                json!({}),
            ),
            def("custom.price", "Price", CoreType::Money, &[], json!({})),
            def("custom.rating", "Rating", CoreType::Rating, &[], json!({})),
            def(
                "custom.photos",
                "Photos",
                CoreType::MediaList,
                &[],
                json!({}),
            ),
            // CR19: the owner's numeric choice fields, and a length with metres.
            def(
                "custom.quantity_choice",
                "Quantity",
                CoreType::Choice,
                &["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
                json!({}),
            ),
            def(
                "custom.extension_quantity",
                "Extension Quantity",
                CoreType::Choice,
                &["1", "2", "3", "4", "5", "6", "7", "8"],
                json!({}),
            ),
            def(
                "custom.length",
                "Length",
                CoreType::Dimension,
                &[],
                json!({"units": ["CENTIMETERS", "METERS"], "unit_names": {"cm": "CENTIMETERS", "m": "METERS"}}),
            ),
            // CR34: a list of decimals (the shop's `list.number_decimal`).
            def(
                "custom.leaves",
                "Extensions",
                CoreType::DecimalList,
                &[],
                json!({"min": "0"}),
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

    // CR11 (PR v7): every kind but the photo list, `any_of` with one rule per kind.

    fn any(key: &str, values: &[&str]) -> Condition {
        c(key, TestKind::AnyOf, values, None)
    }

    #[test]
    fn cr11_c1a_every_kind_but_the_photo_list_is_comparable() {
        for kind in CoreType::ALL {
            assert_eq!(comparable(kind), kind != CoreType::MediaList, "{kind:?}");
        }
    }

    #[test]
    fn cr11_c1b_the_tests_each_kind_offers() {
        use CoreType as T;
        use TestKind as K;
        // CR19 NC2: number kinds gain greater/less than; choice and text take the number tests.
        let numbers = vec![
            K::AnyOf,
            K::Is,
            K::AtLeast,
            K::AtMost,
            K::Between,
            K::GreaterThan,
            K::LessThan,
        ];
        for kind in CoreType::ALL {
            let expected: Vec<TestKind> = match kind {
                T::Choice | T::Text => numbers.clone(),
                T::MultiChoice
                | T::Textarea
                | T::RichText
                | T::Url
                | T::Color
                | T::Date
                | T::Reference
                | T::Tags
                | T::Money => vec![K::AnyOf],
                T::Boolean => vec![K::AnyOf, K::Yes, K::No],
                T::Integer | T::Decimal | T::Rating | T::Dimension | T::Weight => numbers.clone(),
                // CR34 LC2 (a): a list of decimals takes `any_of` and the six number tests.
                T::DecimalList => numbers.clone(),
                T::MediaList => vec![],
            };
            let got: Vec<TestKind> = TestKind::ALL
                .into_iter()
                .filter(|t| fits(kind, *t))
                .collect();
            assert_eq!(got, expected, "{kind:?}");
        }
    }

    #[test]
    fn cr11_c2a_choice_any_of_by_name_key() {
        assert!(holds_with(
            &any("table_shape", &["round"]),
            "table_shape",
            json!("Round")
        ));
        assert!(!holds_with(
            &any("table_shape", &["Square"]),
            "table_shape",
            json!("Round")
        ));
    }

    #[test]
    fn cr11_c2b_text_any_of_by_name_key() {
        assert!(holds_with(
            &any("title", &["oak table"]),
            "title",
            json!("Oak  Table")
        ));
        assert!(!holds_with(
            &any("title", &["oak"]),
            "title",
            json!("Oak  Table")
        ));
    }

    #[test]
    fn cr11_c2c_long_texts_any_of_by_name_key() {
        for key in ["notes", "story"] {
            let value = json!("Line one\nLine two");
            assert!(
                holds_with(&any(key, &["line one line two"]), key, value.clone()),
                "{key}"
            );
            assert!(!holds_with(&any(key, &["line one"]), key, value), "{key}");
        }
    }

    #[test]
    fn cr11_c2d_url_any_of() {
        let value = json!("https://shop.se/a");
        assert!(holds_with(
            &any("link", &["https://shop.se/a"]),
            "link",
            value.clone()
        ));
        assert!(!holds_with(
            &any("link", &["https://shop.se/b"]),
            "link",
            value
        ));
    }

    #[test]
    fn cr11_c2e_color_any_of() {
        assert!(holds_with(
            &any("colour", &["#A1B2C3"]),
            "colour",
            json!("#a1b2c3")
        ));
        assert!(!holds_with(
            &any("colour", &["#a1b2c4"]),
            "colour",
            json!("#a1b2c3")
        ));
    }

    #[test]
    fn cr11_c2f_date_any_of() {
        assert!(holds_with(
            &any("made", &["2024-02-29"]),
            "made",
            json!("2024-02-29")
        ));
        assert!(!holds_with(
            &any("made", &["2024-03-01"]),
            "made",
            json!("2024-02-29")
        ));
    }

    #[test]
    fn cr11_c2g_reference_any_of_by_its_text() {
        assert!(holds_with(
            &any("ref", &["gid://shopify/Metaobject/7"]),
            "ref",
            json!("gid://shopify/Metaobject/7")
        ));
        assert!(holds_with(
            &any("ref", &["{\"id\":7}"]),
            "ref",
            json!({"id": 7})
        ));
        assert!(!holds_with(&any("ref", &["8"]), "ref", json!({"id": 7})));
    }

    #[test]
    fn cr11_c3a_multi_choice_one_element_among_the_values() {
        let value = json!(["Oak", "Teak"]);
        assert!(holds_with(&any("wood", &["teak"]), "wood", value.clone()));
        assert!(!holds_with(&any("wood", &["Pine"]), "wood", value));
    }

    #[test]
    fn cr11_c3b_tags_one_tag_among_the_values() {
        let value = json!(["vintage", "danish"]);
        assert!(holds_with(&any("tags", &["Danish"]), "tags", value.clone()));
        assert!(!holds_with(&any("tags", &["swedish"]), "tags", value));
    }

    #[test]
    fn cr11_c3c_boolean_any_of_yes_no() {
        let got = [
            holds_with(&any("folding", &["yes"]), "folding", json!(true)),
            holds_with(&any("folding", &["no"]), "folding", json!(true)),
            holds_with(&any("folding", &["no"]), "folding", json!(false)),
            holds_with(&any("folding", &["yes", "no"]), "folding", json!(false)),
            holds_with(
                &c("folding", TestKind::Yes, &[], None),
                "folding",
                json!(true),
            ),
        ];
        assert_eq!(got, [true, false, true, true, true]);
    }

    #[test]
    fn cr11_c3d_money_the_amount_only() {
        let value = json!({"amount": "1500", "currency": "SEK"});
        assert!(holds_with(&any("price", &["1500"]), "price", value.clone()));
        assert!(!holds_with(&any("price", &["1499"]), "price", value));
    }

    #[test]
    fn cr11_c4a_integer_any_of_each_value_as_is() {
        assert!(holds_with(
            &any("extensions", &["1", "2"]),
            "extensions",
            json!(2)
        ));
        assert!(!holds_with(
            &any("extensions", &["3"]),
            "extensions",
            json!(2)
        ));
    }

    #[test]
    fn cr11_c4b_decimal_and_rating_any_of() {
        assert!(holds_with(&any("depth", &["1.5"]), "depth", json!("1.5")));
        let rating = json!({"value": "4", "min": "1", "max": "5"});
        assert!(holds_with(
            &any("rating", &["4", "5"]),
            "rating",
            rating.clone()
        ));
        assert!(!holds_with(&any("rating", &["3"]), "rating", rating));
    }

    #[test]
    fn cr11_c4c_measurement_any_of_with_the_unit_rule() {
        let cond = c(
            "width",
            TestKind::AnyOf,
            &["120", "140"],
            Some("CENTIMETERS"),
        );
        assert!(holds_with(
            &cond,
            "width",
            json!({"value": "1200", "unit": "MILLIMETERS"})
        ));
        assert!(!holds_with(
            &cond,
            "width",
            json!({"value": "1200", "unit": "INCHES"})
        ));
    }

    #[test]
    fn cr11_c4d_incomplete_any_of() {
        let cases = [
            (any("table_shape", &[]), "table_shape", json!("Round")),
            (any("folding", &["maybe"]), "folding", json!(true)),
            (any("extensions", &["1,5"]), "extensions", json!(1)),
        ];
        for (cond, key, value) in cases {
            let p = props(&[(key, value)]);
            assert_eq!(state(&cond, &p), ConditionState::Incomplete, "{cond:?}");
            assert!(!holds(&cond, &p), "{cond:?}");
        }
    }

    #[test]
    fn cr11_c8a_condition_text_for_any_of() {
        let p = props(&[]);
        let text = |cond: Condition| condition_text(&cond, p.get(&cond.key));
        assert_eq!(
            text(any("extensions", &["1", "2"])).as_deref(),
            Some("Extensions is 1 or 2")
        );
        assert_eq!(
            text(any("folding", &["yes"])).as_deref(),
            Some("Folding is yes")
        );
        assert_eq!(
            text(c(
                "width",
                TestKind::AnyOf,
                &["120", "140"],
                Some("CENTIMETERS")
            ))
            .as_deref(),
            Some("Width is 120 or 140 cm")
        );
        assert_eq!(
            text(any("price", &["1500"])).as_deref(),
            Some("Price is 1500")
        );
        assert_eq!(
            text(any("notes", &["chipped"])).as_deref(),
            Some("Notes is chipped")
        );
    }

    // ---------------------------------------------------------------- CR19 NC: number conditions

    fn n(key: &str, test: TestKind, values: &[&str]) -> Condition {
        c(key, test, values, None)
    }

    #[test]
    fn cr19_c9a_greater_and_less_on_a_numeric_choice() {
        let gt = n("quantity_choice", TestKind::GreaterThan, &["2"]);
        assert!(holds_with(&gt, "quantity_choice", json!("3")));
        assert!(!holds_with(&gt, "quantity_choice", json!("2")));
        let lt = n("quantity_choice", TestKind::LessThan, &["3"]);
        assert!(holds_with(&lt, "quantity_choice", json!("2")));
        assert!(!holds_with(&lt, "quantity_choice", json!("3")));
    }

    #[test]
    fn cr19_c9b_the_other_number_tests_on_a_choice() {
        let q = "quantity_choice";
        assert!(holds_with(&n(q, TestKind::Is, &["2"]), q, json!("2")));
        assert!(!holds_with(&n(q, TestKind::Is, &["2"]), q, json!("3")));
        assert!(holds_with(&n(q, TestKind::AtLeast, &["2"]), q, json!("2")));
        assert!(!holds_with(&n(q, TestKind::AtLeast, &["2"]), q, json!("1")));
        assert!(holds_with(&n(q, TestKind::AtMost, &["2"]), q, json!("2")));
        assert!(!holds_with(&n(q, TestKind::AtMost, &["2"]), q, json!("3")));
        assert!(holds_with(
            &n(q, TestKind::Between, &["4", "2"]),
            q,
            json!("4")
        ));
        assert!(!holds_with(
            &n(q, TestKind::Between, &["4", "2"]),
            q,
            json!("5")
        ));
    }

    #[test]
    fn cr19_c9c_a_comma_decimal_value() {
        let q = "quantity_choice";
        assert!(holds_with(&n(q, TestKind::Is, &["1.5"]), q, json!("1,5")));
        assert!(holds_with(
            &n(q, TestKind::GreaterThan, &["1"]),
            q,
            json!("1,5")
        ));
    }

    #[test]
    fn cr19_c9d_not_a_number_never_matches() {
        let q = "quantity_choice";
        let tests = [
            n(q, TestKind::Is, &["3"]),
            n(q, TestKind::GreaterThan, &["1"]),
            n(q, TestKind::LessThan, &["9"]),
            n(q, TestKind::AtLeast, &["1"]),
            n(q, TestKind::AtMost, &["9"]),
            n(q, TestKind::Between, &["1", "9"]),
        ];
        let values = [Some(json!("many")), Some(json!("")), None, Some(json!(3))];
        let mut checked = 0;
        for value in &values {
            let mut p = props(&[]);
            p.get_mut("custom.quantity_choice").unwrap().value = value.clone();
            for cond in &tests {
                assert!(!holds(cond, &p), "{value:?} {:?}", cond.test);
                checked += 1;
            }
        }
        assert_eq!(checked, 24);
    }

    #[test]
    fn cr19_c9e_number_kinds_gain_greater_and_less() {
        let gt = n("extensions", TestKind::GreaterThan, &["2"]);
        assert!(holds_with(&gt, "extensions", json!(3)));
        assert!(!holds_with(&gt, "extensions", json!(2)));
        let lt = n("depth", TestKind::LessThan, &["2.5"]);
        assert!(!holds_with(&lt, "depth", json!("2.5")));
        assert!(holds_with(&lt, "depth", json!("2.4")));
        let length = c("length", TestKind::GreaterThan, &["1"], Some("METERS"));
        assert!(holds_with(
            &length,
            "length",
            json!({"value": "120", "unit": "CENTIMETERS"})
        ));
    }

    #[test]
    fn cr19_c9f_a_text_field_compares_as_a_number() {
        let gt = n("model", TestKind::GreaterThan, &["10"]);
        assert!(holds_with(&gt, "model", json!("12")));
    }

    #[test]
    fn cr19_c10a_the_read_back_sentences() {
        let p = props(&[]);
        let text = |cond: Condition| condition_text(&cond, p.get(&cond.key));
        assert_eq!(
            text(n("extension_quantity", TestKind::GreaterThan, &["2"])).as_deref(),
            Some("Extension Quantity is greater than 2")
        );
        assert_eq!(
            text(n("extension_quantity", TestKind::LessThan, &["2"])).as_deref(),
            Some("Extension Quantity is less than 2")
        );
        assert_eq!(
            text(n("quantity_choice", TestKind::Is, &["2"])).as_deref(),
            Some("Quantity is 2")
        );
        assert_eq!(
            text(n("extensions", TestKind::AtLeast, &["2"])).as_deref(),
            Some("Extensions at least 2")
        );
    }

    #[test]
    fn cr19_c10b_narrowest_wins_unchanged() {
        let one = [n("extension_quantity", TestKind::GreaterThan, &["2"])];
        let two = [
            n("extension_quantity", TestKind::GreaterThan, &["1"]),
            n("quantity_choice", TestKind::AnyOf, &["1"]),
        ];
        let candidates: [&[Condition]; 2] = [&one, &two];
        let item = |quantity: &str| {
            props(&[
                ("extension_quantity", json!("3")),
                ("quantity_choice", json!(quantity)),
            ])
        };
        assert_eq!(choose(&candidates, &item("1")), Some(1));
        assert_eq!(choose(&candidates, &item("2")), Some(0));
    }

    // ---------------------------------------------------------------- CR34 LC2: conditions on a list

    #[test]
    fn cr34_c5a_a_list_fits_any_of_and_the_number_tests() {
        let got: Vec<TestKind> = TestKind::ALL
            .into_iter()
            .filter(|t| fits(CoreType::DecimalList, *t))
            .collect();
        let mut want = vec![
            TestKind::AnyOf,
            TestKind::Is,
            TestKind::AtLeast,
            TestKind::AtMost,
            TestKind::Between,
            TestKind::GreaterThan,
            TestKind::LessThan,
        ];
        want.sort_by_key(|t| TestKind::ALL.iter().position(|k| k == t));
        assert_eq!(got, want);
    }

    #[test]
    fn cr34_c5b_greater_than_holds_when_any_entry_passes() {
        let gt = n("leaves", TestKind::GreaterThan, &["45"]);
        assert!(holds_with(&gt, "leaves", json!(["42", "50"])));
    }

    #[test]
    fn cr34_c5c_no_entry_passes() {
        let gt = n("leaves", TestKind::GreaterThan, &["45"]);
        assert!(!holds_with(&gt, "leaves", json!(["42", "45"])));
    }

    #[test]
    fn cr34_c5d_an_empty_list_or_no_value_passes_none() {
        let gt = n("leaves", TestKind::GreaterThan, &["0"]);
        assert!(!holds_with(&gt, "leaves", json!([])));
        assert!(!holds(&gt, &props(&[])));
    }

    #[test]
    fn cr34_c5e_any_of_compares_numbers() {
        assert!(holds_with(
            &any("leaves", &["50.0"]),
            "leaves",
            json!(["42", "50"])
        ));
        assert!(!holds_with(
            &any("leaves", &["5"]),
            "leaves",
            json!(["42", "50"])
        ));
    }
}
