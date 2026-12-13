use crate::{
    AppHandles,
    session_actions::{self, FieldView},
};
use psm_core::{
    Error, Result,
    domain::attribute::CoreType,
    ports::store::Store,
    services::{attributes::AttributesService, dimension_guide::DimensionGuideService},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertiesView {
    pub item_type: String,
    pub fields: Vec<FieldView>,
    pub item_types: Vec<String>,
}

pub fn fields(h: &AppHandles, session_id: i64) -> Result<PropertiesView> {
    let Some(item_id) = session_actions::item_of(h, session_id)? else {
        return Err(Error::NothingToMeasure);
    };
    let item = h.store.item(item_id)?;
    let mut fields = session_actions::fields(h, session_id)?.fields;
    if !item.item_type.is_empty() {
        let guide = DimensionGuideService::new(h.store.as_ref()).for_session(session_id)?;
        let integration = session_actions::integration(h);
        let form =
            AttributesService::new(h.store.as_ref(), h.clock.as_ref(), integration.as_deref())
                .form_get(item_id)?;
        let all = form
            .groups
            .iter()
            .flat_map(|g| g.fields.iter())
            .collect::<Vec<_>>();
        for dimension in guide.dimensions {
            let Some(key) = dimension.count_key else {
                continue;
            };
            if fields.iter().any(|f| f.key == key) {
                continue;
            }
            if let Some(field) = all
                .iter()
                .find(|f| f.definition.key == key && f.definition.core_type == CoreType::Integer)
            {
                fields.push(session_actions::field_view(field));
            }
        }
    }
    Ok(PropertiesView {
        item_type: item.item_type,
        fields,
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
