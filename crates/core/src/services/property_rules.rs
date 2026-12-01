//! CR8 PR2: an item's properties for the property-rule mechanism (`mechanisms::property_rules`),
//! and the fields a rule may test. CR11 (PR2 v7): built-in fields included, the title read from
//! the item itself.

use crate::{
    Result,
    domain::{
        attribute::{AiStatus, Definition},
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
