use crate::{
    AppHandles,
    session_actions::{self, FieldView},
};
use psm_core::{Error, Result, mechanisms::measuring::property_filled, ports::store::Store};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertiesView {
    pub item_type: String,
    pub fields: Vec<FieldView>,
    pub item_types: Vec<String>,
}

/// MC-MT16: no item type, or an empty condition field that is not a dimension the run measures. An
/// empty count field never asks for the page.
pub fn needs_properties(h: &AppHandles, session_id: i64) -> bool {
    needs_properties_read(h, session_id).unwrap_or(true)
}

fn needs_properties_read(h: &AppHandles, session_id: i64) -> Result<bool> {
    let Some(item_id) = session_actions::item_of(h, session_id)? else {
        return Ok(true);
    };
    let item = h.store.item(item_id)?;
    if item.item_type.trim().is_empty() {
        return Ok(true);
    }
    let fields = session_actions::property_fields(h, session_id, &item)?;
    Ok(fields
        .conditions
        .iter()
        .any(|field| !property_filled(field.value.as_ref())))
}

/// MC-MT16: the item type and the one list of property fields the phone's fields route has too.
pub fn fields(h: &AppHandles, session_id: i64) -> Result<PropertiesView> {
    let Some(item_id) = session_actions::item_of(h, session_id)? else {
        return Err(Error::NothingToMeasure);
    };
    Ok(PropertiesView {
        item_type: h.store.item(item_id)?.item_type,
        fields: session_actions::fields(h, session_id)?.fields,
        item_types: session_actions::item_types(h).unwrap_or_default(),
    })
}

pub fn set(
    h: &AppHandles,
    session_id: i64,
    key: &str,
    value: Option<serde_json::Value>,
) -> Result<PropertiesView> {
    if !fields(h, session_id)?
        .fields
        .iter()
        .any(|field| field.key == key)
    {
        return Err(Error::InvalidValue(format!(
            "{key} is not a property of this session"
        )));
    }
    let item_id = session_actions::item_of(h, session_id)?.ok_or(Error::NothingToMeasure)?;
    session_actions::write_field(h, item_id, key, value)?;
    fields(h, session_id)
}
