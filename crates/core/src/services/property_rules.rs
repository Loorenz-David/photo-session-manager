//! CR8 PR2: an item's properties for the property-rule mechanism (`mechanisms::property_rules`),
//! and the fields a rule may test.

use crate::{
    Result,
    domain::{
        attribute::{AiStatus, Definition},
        property_rule::{Field, Properties},
    },
    mechanisms::property_rules::comparable,
    ports::store::StoreTx,
    services::attributes::{CORE_INTEGRATION, form_fields},
};

/// PR2: the item type's form fields of each integration, each with the item's value: the stored
/// row when valid, live and not an unaccepted suggestion, as canonical JSON; else `None`.
pub fn properties(tx: &dyn StoreTx, item_id: i64, integrations: &[&str]) -> Result<Properties> {
    let item_type = tx.item(item_id)?.item_type;
    let rows = tx.attribute_values(item_id)?;
    let mut out = Properties::new();
    for integration in integrations {
        for definition in form_fields(tx, &item_type, Some(integration))? {
            let value = rows
                .iter()
                .find(|row| row.key == definition.key)
                .filter(|row| {
                    row.valid
                        && !matches!(
                            row.ai_status,
                            Some(AiStatus::Cleared) | Some(AiStatus::Suggested)
                        )
                })
                .and_then(|row| row.json());
            out.insert(definition.key.clone(), Field { definition, value });
        }
    }
    Ok(out)
}

/// PR1, RE1: the fields a rule of `item_type` may test: the form fields of the configured
/// integration whose kind is comparable, in `active_definitions` order; built-in fields are not
/// offered (10G §11 rule 6).
pub fn rule_fields(
    tx: &dyn StoreTx,
    item_type: &str,
    integration: Option<&str>,
) -> Result<Vec<Definition>> {
    Ok(form_fields(tx, item_type, integration)?
        .into_iter()
        .filter(|d| d.integration != CORE_INTEGRATION && comparable(d.core_type))
        .collect())
}
