//! CR8 PR2: an item's properties for the property-rule mechanism (`mechanisms::property_rules`),
//! and the fields a rule may test. CR11 (PR2 v7): built-in fields included, the title read from
//! the item itself.

use crate::{
    Result,
    domain::{
        attribute::{AiStatus, AttributeGroup, CoreType, Definition},
        property_rule::{Field, Properties},
    },
    mechanisms::property_rules::comparable,
    ports::store::StoreTx,
    services::attributes::{PRODUCT_TITLE, form_fields},
};

/// PR2 (v7): the item type's form fields of each integration (built-in ones included), each with
/// the item's value: `product.title` is the item's own title (trimmed, non-empty, a JSON string),
/// never a row; every other key its stored row when valid, live and not an unaccepted
/// suggestion, as canonical JSON; an unaccepted suggestion's value is its `ai_prior`'s when that
/// prior is valid (PR2 v9); else `None`.
pub fn properties(tx: &dyn StoreTx, item_id: i64, integrations: &[&str]) -> Result<Properties> {
    let item = tx.item(item_id)?;
    let item_type = item.item_type;
    let title = item.title.trim();
    let rows = tx.attribute_values(item_id)?;
    let mut out = Properties::new();
    for integration in integrations {
        for definition in form_fields(tx, &item_type, Some(integration))? {
            if definition.key == PRODUCT_TITLE {
                let value = (!title.is_empty()).then(|| serde_json::Value::from(title));
                out.insert(definition.key.clone(), Field { definition, value });
                continue;
            }
            let value = rows
                .iter()
                .find(|row| row.key == definition.key)
                .and_then(|row| match row.ai_status {
                    Some(AiStatus::Cleared) => None,
                    // PR2 v9: an unaccepted suggestion is not a property; what it would
                    // replace (its valid "before") is.
                    Some(AiStatus::Suggested) => row
                        .ai_prior
                        .as_ref()
                        .filter(|prior| prior.valid)
                        .and_then(|prior| serde_json::from_str(&prior.value).ok()),
                    _ => row.valid.then(|| row.json()).flatten(),
                });
            out.insert(definition.key.clone(), Field { definition, value });
        }
    }
    Ok(out)
}

/// NC5 (CR19): the `rule_fields` keys, in their order, whose field is a number kind; or a `choice`
/// with choices that are all numbers; or a `text` field, or a `choice` without choices, whose saved
/// values (P67) are all JSON strings that are numbers (none saved → not numeric).
pub fn numeric_keys(
    tx: &dyn StoreTx,
    item_type: &str,
    integration: Option<&str>,
) -> Result<Vec<String>> {
    use crate::domain::attribute::CoreType as T;
    use crate::mechanisms::property_rules::{number_text, numeric_texts};
    let mut keys = Vec::new();
    for field in rule_fields(tx, item_type, integration)? {
        let numeric = match field.core_type {
            T::Integer | T::Decimal | T::Rating | T::Dimension | T::Weight | T::DecimalList => true,
            T::Choice if !field.choices.is_empty() => {
                numeric_texts(field.choices.iter().map(String::as_str))
            }
            T::Choice | T::Text => {
                let saved = tx.saved_attribute_values(item_type, &field.key)?;
                !saved.is_empty()
                    && saved.iter().all(|text| {
                        serde_json::from_str::<serde_json::Value>(text)
                            .ok()
                            .and_then(|v| v.as_str().and_then(number_text))
                            .is_some()
                    })
            }
            _ => false,
        };
        if numeric {
            keys.push(field.key);
        }
    }
    Ok(keys)
}

/// CU2 (CR25): the unit a new condition on the measured field `definition` of `item_type` starts
/// in, the first that applies: (1) the unit of the field's default in the type's attribute presets
/// (P67; the item form preselects it for a new item), when it is one of the field's units; (2) the
/// unit most used among the stored, valid, not-cleared values of the field of the type's items,
/// counting only the field's units, a tie going to the one earlier in the field's units; (3) the
/// field's first unit. `None` for a field that is not measured or has no units.
pub fn default_unit(
    tx: &dyn StoreTx,
    item_type: &str,
    definition: &Definition,
) -> Result<Option<String>> {
    if !matches!(definition.core_type, CoreType::Dimension | CoreType::Weight) {
        return Ok(None);
    }
    let Some(units) = definition.units().filter(|units| !units.is_empty()) else {
        return Ok(None);
    };
    for group in AttributeGroup::ALL {
        let Some(preset) = tx.attribute_preset(item_type, group)? else {
            continue;
        };
        let unit = preset
            .layout
            .iter()
            .find(|field| field.key == definition.key)
            .and_then(|field| field.default.as_ref())
            .and_then(|default| default.get("unit")?.as_str());
        if let Some(unit) = unit.filter(|unit| units.contains(unit)) {
            return Ok(Some(unit.to_owned()));
        }
    }
    let used = tx.measured_units(item_type, &definition.key)?;
    let mut best: Option<(&str, usize)> = None;
    for unit in &units {
        let count = used.iter().filter(|u| u.as_str() == *unit).count();
        if count > 0 && best.is_none_or(|(_, n)| count > n) {
            best = Some((unit, count));
        }
    }
    Ok(Some(best.map_or(units[0], |(unit, _)| unit).to_owned()))
}

/// PR1, PR2 (v7), RE1: the fields a rule of `item_type` may test: every form field of the
/// configured integration's form (built-in and shop) except photo lists, in `active_definitions`
/// order.
pub fn rule_fields(
    tx: &dyn StoreTx,
    item_type: &str,
    integration: Option<&str>,
) -> Result<Vec<Definition>> {
    Ok(form_fields(tx, item_type, integration)?
        .into_iter()
        .filter(|d| comparable(d.core_type))
        .collect())
}
