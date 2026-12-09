//! LC5 (CR34; book `08D` §19 rule 1): what a guide line shows of a field's value. A Dimension field
//! keeps `{value, unit}`; a decimal or a list of decimals is a length in centimetres (no unit is
//! looked up).

use serde_json::{Value as Json, json};

use crate::domain::attribute::CoreType;
use crate::mechanisms::values::canonical_decimal;

/// LC5 (a): the value a drawing's snapshot holds for one field: a Dimension `{value, unit}`, a
/// decimal its canonical string, a list its canonical array when it has at least one entry.
/// Anything else (another kind, a value that does not fit, an empty list) → no entry.
pub fn snapshot_value(core_type: CoreType, value: &Json) -> Option<Json> {
    match core_type {
        CoreType::Dimension => (value["value"].is_string() && value["unit"].is_string())
            .then(|| json!({"value": value["value"], "unit": value["unit"]})),
        CoreType::Decimal => value.as_str().and_then(canonical_decimal).map(Json::from),
        CoreType::DecimalList => {
            let entries: Vec<Json> = value
                .as_array()?
                .iter()
                .map(|entry| entry.as_str().and_then(canonical_decimal).map(Json::from))
                .collect::<Option<_>>()?;
            (!entries.is_empty()).then_some(Json::Array(entries))
        }
        _ => None,
    }
}

/// The entries of a snapshot value in centimetres: a decimal → one entry, a list → its entries in
/// order, anything else (a Dimension's object included) → none.
pub fn entries_cm(value: &Json) -> Vec<f64> {
    let number = |v: &Json| v.as_str().and_then(|s| s.parse::<f64>().ok());
    match value {
        Json::String(_) => number(value).into_iter().collect(),
        Json::Array(items) => items.iter().filter_map(number).collect(),
        _ => Vec::new(),
    }
}
