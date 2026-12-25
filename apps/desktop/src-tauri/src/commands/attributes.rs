//! P10 attribute commands: thin wrappers over `AttributesService` (ch08). Values cross the boundary
//! as JSON text (the stored canonical JSON, MC-9); the UI parses it.

use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    Error,
    domain::attribute::{
        AiEvidence, AttributeGroup, Definition, EvidenceKind, Form, Preset, PresetField,
        Provenance, Value,
    },
    mechanisms::{
        review::{self, TrustedKeys},
        values::canonical_json,
    },
    ports::{clock::SystemClock, store::Store, trust::TrustSource},
    services::attributes::{AttributesService, RemoteRead},
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

#[derive(Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum AttributeGroupDto {
    Details,
    Condition,
    Product,
    /// ID4: the dimension drawings field's group (never a step of the form).
    Dimensions,
}

impl From<AttributeGroupDto> for AttributeGroup {
    fn from(value: AttributeGroupDto) -> Self {
        match value {
            AttributeGroupDto::Details => Self::Details,
            AttributeGroupDto::Condition => Self::Condition,
            AttributeGroupDto::Product => Self::Product,
            AttributeGroupDto::Dimensions => Self::Dimensions,
        }
    }
}

impl From<AttributeGroup> for AttributeGroupDto {
    fn from(value: AttributeGroup) -> Self {
        match value {
            AttributeGroup::Details => Self::Details,
            AttributeGroup::Condition => Self::Condition,
            AttributeGroup::Product => Self::Product,
            AttributeGroup::Dimensions => Self::Dimensions,
        }
    }
}

/// One definition. `core_type` is one of the 19 core types (ch08); `validations` is JSON text.
#[derive(Serialize, Type)]
pub struct DefinitionDto {
    pub integration: String,
    pub key: String,
    pub label: String,
    pub core_type: String,
    pub choices: Vec<String>,
    pub validations: String,
    pub group: AttributeGroupDto,
    pub description: Option<String>,
    pub writable: bool,
}

impl From<Definition> for DefinitionDto {
    fn from(d: Definition) -> Self {
        Self {
            integration: d.integration,
            key: d.key,
            label: d.label,
            core_type: d.core_type.as_str().into(),
            choices: d.choices,
            validations: canonical_json(&d.validations),
            group: d.group.into(),
            description: d.description,
            writable: d.writable,
        }
    }
}

/// One stored value: `value` is canonical JSON text when `valid`, else the value as received.
/// `provenance` is `human` / `ai` / `default` / `integration` (P67: read from the linked product,
/// shown "from Shopify"); `ai_confidence` `high` / `medium` / `low`; `ai_status` `suggested` /
/// `accepted`.
#[derive(Serialize, Type)]
pub struct AttributeValueDto {
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    pub key: String,
    pub value: String,
    pub valid: bool,
    pub provenance: String,
    pub ai_confidence: Option<String>,
    pub ai_status: Option<String>,
    pub ai_reason: Option<String>,
    pub ai_sources: Option<Vec<String>>,
    pub ai_prior: Option<AiPriorDto>,
    /// EK2 (CR3): where an AI value came from; absent for other rows and rows written before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_evidence: Option<AiEvidenceDto>,
    #[specta(type = specta_typescript::Number)]
    pub updated_at: i64,
    /// MC-A1 conflict (`publish_partition::is_conflict`; R7·U1): the form offers Keep previous /
    /// Use suggestion / Edit exactly when this is true.
    pub conflict: bool,
    /// WR (UCi, 08A §7B.3): this suggestion waits for the owner's review
    /// (`mechanisms::review::waits_for_review` with the trust in force when it was read).
    pub waits_for_review: bool,
}

impl AttributeValueDto {
    /// The value with its MC-A1 conflict flag and whether it waits for review (WR), decided by
    /// core against its definition and the trust in force.
    pub(crate) fn of(v: Value, definition: Option<&Definition>, trusted: &TrustedKeys) -> Self {
        let conflict =
            definition.is_some_and(|d| psm_core::mechanisms::publish_partition::is_conflict(d, &v));
        let waits_for_review = review::waits_for_review(&v, definition, trusted);
        Self {
            conflict,
            waits_for_review,
            ..v.into()
        }
    }
}

/// The trust in force now (`settings.json`, read at each call).
pub(crate) fn trusted(app: &psm_integrations::AppHandles) -> TrustedKeys {
    psm_integrations::trust::SettingsTrust {
        paths: app.paths.clone(),
    }
    .trusted()
}

/// EK2: `kind` is `photos`, `label_photo`, `listings` or `selected_page`.
#[derive(Serialize, Type)]
pub struct AiEvidenceDto {
    pub kind: String,
    #[specta(type = Vec<specta_typescript::Number>)]
    pub photo_ids: Vec<i64>,
}

impl From<AiEvidence> for AiEvidenceDto {
    fn from(evidence: AiEvidence) -> Self {
        Self {
            kind: match evidence.kind {
                EvidenceKind::Photos => "photos",
                EvidenceKind::LabelPhoto => "label_photo",
                EvidenceKind::Listings => "listings",
                EvidenceKind::SelectedPage => "selected_page",
            }
            .to_owned(),
            photo_ids: evidence.photo_ids,
        }
    }
}

#[derive(Serialize, Type)]
pub struct AiPriorDto {
    pub value: String,
    pub valid: bool,
    pub provenance: String,
}

impl From<Value> for AttributeValueDto {
    fn from(v: Value) -> Self {
        // §4.4: without its definition and the trust a suggestion is never hidden.
        let waits_for_review = review::waits_for_review(&v, None, &TrustedKeys::default());
        Self {
            item_id: v.item_id,
            key: v.key,
            value: v.value,
            valid: v.valid,
            provenance: v.provenance.as_str().into(),
            ai_confidence: v.ai_confidence.map(|c| c.as_str().into()),
            ai_status: v.ai_status.map(|s| s.as_str().into()),
            ai_reason: v.ai_reason,
            ai_sources: v.ai_sources,
            ai_prior: v.ai_prior.map(|p| AiPriorDto {
                value: p.value,
                valid: p.valid,
                provenance: p.provenance.as_str().into(),
            }),
            ai_evidence: v.ai_evidence.map(AiEvidenceDto::from),
            updated_at: v.updated_at,
            // Without its definition a value is never shown as a conflict; the form and the
            // values list use `AttributeValueDto::of`.
            conflict: false,
            waits_for_review,
        }
    }
}

/// One field of a preset layout; `default` is JSON text.
#[derive(Serialize, Deserialize, Type)]
pub struct PresetFieldDto {
    pub key: String,
    pub default: Option<String>,
}

#[derive(Serialize, Deserialize, Type)]
pub struct PresetDto {
    pub item_type: String,
    pub group: AttributeGroupDto,
    pub layout: Vec<PresetFieldDto>,
}

impl From<Preset> for PresetDto {
    fn from(p: Preset) -> Self {
        Self {
            item_type: p.item_type,
            group: p.group.into(),
            layout: p
                .layout
                .into_iter()
                .map(|f| PresetFieldDto {
                    key: f.key,
                    default: f.default.as_ref().map(canonical_json),
                })
                .collect(),
        }
    }
}

#[derive(Serialize, Type)]
pub struct FormFieldDto {
    pub definition: DefinitionDto,
    pub value: Option<AttributeValueDto>,
    pub is_default: bool,
    pub is_severity: bool,
    /// For a `media_list` field: the selected condition photo ids in condition order (MC-14).
    #[specta(type = Option<Vec<specta_typescript::Number>>)]
    pub selected: Option<Vec<i64>>,
    /// P67: the field's default for the item's type (JSON text), if any.
    pub default: Option<String>,
    /// P67: the field's saved values for the item's type (JSON text), most recent first.
    pub saved: Vec<String>,
}

#[derive(Serialize, Type)]
pub struct FormGroupDto {
    pub group: AttributeGroupDto,
    pub fields: Vec<FormFieldDto>,
    pub filled: u32,
    pub total: u32,
}

#[derive(Serialize, Type)]
pub struct FormDto {
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    pub groups: Vec<FormGroupDto>,
    /// P67: the item's type is the one read from its linked product.
    pub item_type_from_integration: bool,
}

impl FormDto {
    /// The form as the window shows it, each value with WR under `trusted`.
    fn of(form: Form, trusted: &TrustedKeys) -> Self {
        Self {
            item_id: form.item_id,
            groups: form
                .groups
                .into_iter()
                .map(|g| FormGroupDto {
                    group: g.group.into(),
                    filled: u32::try_from(g.filled).unwrap_or(u32::MAX),
                    total: u32::try_from(g.total).unwrap_or(u32::MAX),
                    fields: g
                        .fields
                        .into_iter()
                        .map(|f| FormFieldDto {
                            value: f
                                .value
                                .map(|v| AttributeValueDto::of(v, Some(&f.definition), trusted)),
                            definition: f.definition.into(),
                            is_default: f.is_default,
                            is_severity: f.is_severity,
                            selected: f.selected,
                            default: f.default.as_ref().map(canonical_json),
                            saved: f.saved.iter().map(canonical_json).collect(),
                        })
                        .collect(),
                })
                .collect(),
            item_type_from_integration: form.item_type_from_integration,
        }
    }
}

fn parse(text: &str) -> Result<serde_json::Value, CommandError> {
    serde_json::from_str(text)
        .map_err(|e| CommandError::from(Error::InvalidValue(format!("not JSON: {e}"))))
}

/// The configured integration's kind, whose definitions are the active set (none without one).
pub(crate) fn integration(app: &psm_integrations::AppHandles) -> Option<String> {
    app.settings
        .integration
        .as_ref()
        .and_then(|value| value.get("kind"))
        .and_then(|kind| kind.as_str())
        .map(str::to_owned)
}

pub(crate) fn with_service<T>(
    app: &psm_integrations::AppHandles,
    op: impl FnOnce(&AttributesService<'_>) -> psm_core::Result<T>,
) -> Result<T, CommandError> {
    let integration = integration(app);
    let service = AttributesService::new(app.store.as_ref(), &SystemClock, integration.as_deref())
        .with_history(app.history.as_ref());
    op(&service).map_err(Into::into)
}

/// IA1, IA3, IA9 (CR22): an AI review decision on the lane `form:<item id>`
/// (`psm_integrations::instant::decision`): a request id and one `action.done` line; it answers the
/// decided row (IA5 (a) by answer).
fn decision<T: serde::Serialize + serde::de::DeserializeOwned>(
    app: &psm_integrations::AppHandles,
    kind: &str,
    item_id: i64,
    request_id: Option<String>,
    op: impl FnOnce(&AttributesService<'_>) -> psm_core::Result<T>,
) -> Result<T, CommandError> {
    let integration = integration(app);
    let service = AttributesService::new(app.store.as_ref(), &SystemClock, integration.as_deref())
        .with_history(app.history.as_ref());
    psm_integrations::instant::decision(app, kind, item_id, request_id, || op(&service))
        // CR28 review r1 B1-1: a decided value changes what the item's kept views show.
        .inspect(|_| app.kept.item_changed(item_id))
        .map(|answered| answered.value)
        .map_err(Into::into)
}

/// The active definitions: title, description, tags, then the integration's (ch08 §Schema).
#[tauri::command]
#[specta::specta]
pub async fn attributes_definitions_list(
    state: State<'_, AppState>,
) -> Result<Vec<DefinitionDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<DefinitionDto>, CommandError> {
        let integration = integration(&app);
        AttributesService::new(app.store.as_ref(), &SystemClock, integration.as_deref())
            .with_history(app.history.as_ref())
            .definitions(integration.as_deref())
            .map(|defs| defs.into_iter().map(Into::into).collect())
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn attribute_values_get(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<Vec<AttributeValueDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<AttributeValueDto>, CommandError> {
        with_service(&app, |s| {
            let definitions = s.definitions(integration(&app).as_deref())?;
            let trusted = trusted(&app);
            Ok(s.values(item_id.0)?
                .into_iter()
                .map(|v| {
                    let definition = definitions.iter().find(|d| d.key == v.key);
                    AttributeValueDto::of(v, definition, &trusted)
                })
                .collect())
        })
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// A human edit of one field: `value` is JSON text, stored canonical or, if it does not fit the
/// definition, verbatim with `valid = false` (MC-9).
#[tauri::command]
#[specta::specta]
pub async fn attribute_values_set(
    state: State<'_, AppState>,
    item_id: CommandId,
    key: String,
    value: String,
) -> Result<AttributeValueDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<AttributeValueDto, CommandError> {
        let raw = parse(&value)?;
        with_service(&app, |s| {
            s.set_value(item_id.0, &key, raw, Provenance::Human)
        })
        // CR28 review r1 B1-1: the kept views of the item's session are stale.
        .inspect(|_| app.kept.item_changed(item_id.0))
        .map(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// "Accept all": suggested AI values except low-confidence ones, conflicts and trusted ones (UCi,
/// 08A §7B.3) become accepted. Returns the count.
#[tauri::command]
#[specta::specta]
pub async fn attribute_ai_accept_all(
    state: State<'_, AppState>,
    item_id: CommandId,
    request_id: Option<String>,
) -> Result<u32, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<u32, CommandError> {
        decision(
            &app,
            "attribute_ai_accept_all",
            item_id.0,
            request_id,
            |s| s.accept_all_with(item_id.0, &trusted(&app)),
        )
        .map(|n| u32::try_from(n).unwrap_or(u32::MAX))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn attribute_ai_clear(
    state: State<'_, AppState>,
    item_id: CommandId,
    key: String,
    request_id: Option<String>,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), CommandError> {
        decision(&app, "attribute_ai_clear", item_id.0, request_id, |s| {
            s.clear(item_id.0, &key)
        })
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// "Looks right" on a suggestion (MC-A12): `ai` + `suggested` becomes `ai` + `accepted`.
#[tauri::command]
#[specta::specta]
pub async fn attribute_ai_accept(
    state: State<'_, AppState>,
    item_id: CommandId,
    key: String,
    request_id: Option<String>,
) -> Result<AttributeValueDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<AttributeValueDto, CommandError> {
        decision(&app, "attribute_ai_accept", item_id.0, request_id, |s| {
            s.accept(item_id.0, &key)
        })
        .map(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// The three actions on a conflict (MC-A10, MC-A12).
#[derive(Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ConflictActionDto {
    KeepPrevious,
    UseSuggestion,
    Edit,
}

/// Resolves a conflict: Keep previous, Use suggestion, or Edit with `value` (JSON text, as in
/// `attribute_values_set`). `value` is required for Edit and refused with any other action.
#[tauri::command]
#[specta::specta]
pub async fn attribute_conflict_resolve(
    state: State<'_, AppState>,
    item_id: CommandId,
    key: String,
    action: ConflictActionDto,
    value: Option<String>,
    request_id: Option<String>,
) -> Result<AttributeValueDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<AttributeValueDto, CommandError> {
        const KIND: &str = "attribute_conflict_resolve";
        match (action, value) {
            (ConflictActionDto::KeepPrevious, None) => {
                decision(&app, KIND, item_id.0, request_id, |s| {
                    s.keep_previous(item_id.0, &key)
                })
            }
            (ConflictActionDto::UseSuggestion, None) => {
                decision(&app, KIND, item_id.0, request_id, |s| {
                    s.accept(item_id.0, &key)
                })
            }
            (ConflictActionDto::Edit, Some(value)) => {
                let raw = parse(&value)?;
                decision(&app, KIND, item_id.0, request_id, |s| {
                    s.set_value(item_id.0, &key, raw, Provenance::Human)
                })
            }
            (ConflictActionDto::Edit, None) => Err(CommandError::from(Error::InvalidValue(
                "Edit needs a value".into(),
            ))),
            (_, Some(_)) => Err(CommandError::from(Error::InvalidValue(
                "only Edit takes a value".into(),
            ))),
        }
        .map(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn presets_get(
    state: State<'_, AppState>,
    item_type: String,
    group: AttributeGroupDto,
) -> Result<PresetDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<PresetDto, CommandError> {
        with_service(&app, |s| s.presets_get(&item_type, group.into())).map(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// Customize fields: stores the layout of one step for one item type (refused with
/// `invalid_value` for unknown keys, ill-fitting defaults, or a Product step without title,
/// description and tags).
#[tauri::command]
#[specta::specta]
pub async fn presets_set(
    state: State<'_, AppState>,
    preset: PresetDto,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), CommandError> {
        let mut layout = Vec::with_capacity(preset.layout.len());
        for field in preset.layout {
            layout.push(PresetField {
                key: field.key,
                default: field.default.as_deref().map(parse).transpose()?,
            });
        }
        let preset = Preset {
            item_type: preset.item_type,
            group: preset.group.into(),
            layout,
        };
        with_service(&app, |s| s.presets_set(preset))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// The item's form: Details, Condition, Product with ordered fields, values and fill counts.
#[tauri::command]
#[specta::specta]
pub async fn form_get(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<FormDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<FormDto, CommandError> {
        let trusted = trusted(&app);
        psm_integrations::views::form(&app, item_id.0)
            .map(|form| FormDto::of(form, &trusted))
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// P67: the outcome of reading one item's linked product for its form: `state` is `read`,
/// `not_linked` or `failed` (then `error` says why); `item_type` and `title` are the item's own
/// after the read (the product's when the photographer had not changed them here).
#[derive(Serialize, Type)]
pub struct FormReadDto {
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    pub state: String,
    pub error: Option<String>,
    pub item_type: String,
    pub title: String,
}

/// P67 (changelog 46 (3)): reads the linked product of each item once (one request per product)
/// and shows its values in the item's form. Never writes to the platform.
#[tauri::command]
#[specta::specta]
pub async fn form_read_integration(
    state: State<'_, AppState>,
    item_ids: Vec<CommandId>,
) -> Result<Vec<FormReadDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<FormReadDto>, CommandError> {
        let mut out = Vec::with_capacity(item_ids.len());
        for item_id in item_ids {
            let read = with_service(&app, |s| {
                s.read_integration_values(app.commerce.as_deref(), item_id.0)
            })?;
            // CR28 review r1 B1-1: the read may have written the item's type, title and values.
            app.kept.item_changed(item_id.0);
            psm_integrations::session_actions::note_drawings(&app, item_id.0);
            let (state, error) = match read {
                RemoteRead::Read => ("read", None),
                RemoteRead::NotLinked => ("not_linked", None),
                RemoteRead::Failed(error) => ("failed", Some(error)),
            };
            let item = app.store.item(item_id.0).map_err(CommandError::from)?;
            out.push(FormReadDto {
                item_id: item_id.0,
                state: state.into(),
                error,
                item_type: item.item_type,
                title: item.title,
            });
        }
        Ok(out)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// P67 (changelog 46 (4)): "Save as default" for one field and item type; `value` is JSON text,
/// `null` removes the default. Returns the stored default.
#[tauri::command]
#[specta::specta]
pub async fn attribute_default_set(
    state: State<'_, AppState>,
    item_type: String,
    key: String,
    value: Option<String>,
) -> Result<Option<String>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, CommandError> {
        let raw = value.as_deref().map(parse).transpose()?;
        with_service(&app, |s| s.default_set(&item_type, &key, raw))
            .map(|stored| stored.as_ref().map(canonical_json))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// P67: "Save value" — adds the value (JSON text) to the field's saved values for the item type.
/// Returns the saved values, most recent first.
#[tauri::command]
#[specta::specta]
pub async fn attribute_saved_value_add(
    state: State<'_, AppState>,
    item_type: String,
    key: String,
    value: String,
) -> Result<Vec<String>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<String>, CommandError> {
        let raw = parse(&value)?;
        with_service(&app, |s| s.saved_value_add(&item_type, &key, raw))
            .map(|values| values.iter().map(canonical_json).collect())
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// P67: removes one saved value of the field for the item type. Returns the values left.
#[tauri::command]
#[specta::specta]
pub async fn attribute_saved_value_remove(
    state: State<'_, AppState>,
    item_type: String,
    key: String,
    value: String,
) -> Result<Vec<String>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<String>, CommandError> {
        let raw = parse(&value)?;
        with_service(&app, |s| s.saved_value_remove(&item_type, &key, raw))
            .map(|values| values.iter().map(canonical_json).collect())
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// P67: "Fill defaults" — every empty field of the item's form that has a default gets it.
/// Returns how many were filled.
#[tauri::command]
#[specta::specta]
pub async fn attribute_fill_defaults(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<u32, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<u32, CommandError> {
        with_service(&app, |s| s.fill_defaults(item_id.0))
            // CR28 review r1 B1-1: the kept views of the item's session are stale.
            .inspect(|_| app.kept.item_changed(item_id.0))
            .map(|n| u32::try_from(n).unwrap_or(u32::MAX))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
