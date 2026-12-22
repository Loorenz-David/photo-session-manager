use crate::{commands::items::CommandError, state::AppState};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State};

/// The `integration` block as shown and as patched (09A MC-23/MC-24). On read the client
/// secret is masked (`••••` + last 4); sending the masked value back keeps the stored secret.
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct IntegrationSettingsDto {
    pub kind: String,
    pub shop_domain: String,
    pub api_version: String,
    pub client_id: String,
    pub client_secret: String,
    pub condition_photos_key: String,
    /// ID3 (08D §10, §4.5): the shop field the dimension drawings go to; empty = none.
    #[serde(default)]
    pub dimension_illustrations_key: String,
}

/// The output setting (10D MC-28): the long edge in pixels (512–8192) and the JPEG quality
/// (60–100) of every exported or uploaded file; JPEG, 4:4:4 and sRGB are fixed.
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct OutputFormatDto {
    pub long_edge: u32,
    pub quality: u8,
}
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct CameraSettingsDto {
    pub receiver_port: u16,
    pub passive_port_start: u16,
    pub passive_port_end: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_take_back: Option<bool>,
}

/// `phone` (LV2, §4.5): the phone server's switch and port (default on, 8686).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct PhoneSettingsDto {
    pub enabled: bool,
    pub port: u16,
}

/// A partial `phone` update: absent fields stay as stored.
#[derive(Serialize, Deserialize, Type, Clone, Default)]
pub struct PhoneSettingsPatchDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
}

/// Changelog 47 (P69): `export.prepare_masters` (Settings → Storage; default on).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ExportSettingsDto {
    pub prepare_masters: bool,
}

/// One research stage's model, effort and image long edge (`master_plan_research.md` §6.6).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ResearchStageDto {
    pub model: String,
    pub effort: String,
    pub image_long_edge: u32,
}

/// One price row of `research.prices`: decimal strings (MC-A8).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ResearchPriceDto {
    pub provider: String,
    pub model: String,
    pub unit: Option<String>,
    pub usd_per_million: Option<String>,
    pub fallback_call_usd: Option<String>,
}

#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ResearchTimeoutsDto {
    pub model: u32,
    pub other: u32,
}

#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ResearchProvidersDto {
    pub model: String,
    pub visual_search: String,
    pub page_reader: String,
}

/// The `research` block (`psm_research::config::ResearchSettings`, §6.6). On read every field is
/// present (a missing slot or field shows its default); a patch replaces the whole block, and the
/// research engine validates it before it is saved (R7·U1).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ResearchSettingsDto {
    pub source_link_key: String,
    #[specta(type = specta_typescript::Number)]
    pub source_wait_seconds: i64,
    pub attribution_keys: Vec<String>,
    pub fill_keys: Vec<String>,
    pub extra_shop_hosts: Vec<String>,
    pub detailed_condition: DetailedConditionDto,
    pub trusted_sites: Vec<String>,
    /// E12: research searches the web by itself (off by default).
    pub web_search: bool,
    pub max_pages: u32,
    pub stages: std::collections::BTreeMap<String, ResearchStageDto>,
    pub max_cost_per_run: String,
    pub max_cost_per_day: String,
    pub prices: Vec<ResearchPriceDto>,
    pub language: String,
    #[specta(type = specta_typescript::Number)]
    pub record_days: i64,
    pub call_timeout_seconds: ResearchTimeoutsDto,
    pub providers: ResearchProvidersDto,
    /// UCi (08A §7B.1): fields whose suggestions need no approval (empty by default).
    pub trusted_keys: Vec<String>,
}

#[derive(Serialize, Deserialize, Type, Clone)]
pub struct DetailedConditionDto {
    pub key: String,
    pub levels: Vec<ConditionLevelDto>,
}

#[derive(Serialize, Deserialize, Type, Clone)]
pub struct ConditionLevelDto {
    pub level: String,
    pub choice: Option<String>,
}

/// `development` (master plan §4.7; NE10 Task 5): the development source, the shadow previews
/// switch and Settings' main and condition looks (`null` = none).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct DevelopmentSettingsDto {
    pub source: String,
    pub shadow_previews: bool,
    #[specta(type = Option<specta_typescript::Number>)]
    pub main_look: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub condition_look: Option<i64>,
}

/// `studio.registration` (master plan §4.7, MC-SR8 §2): the wide plate's registration thresholds.
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct StudioRegistrationDto {
    pub min_features: u32,
    pub min_inliers: u32,
    pub min_inlier_ratio: f64,
    pub max_rms_px: f64,
    pub reproj_px: f64,
    pub iterations: u32,
}

/// `studio.surround` (MC-SR9 §6): the surrounding floor's texture limit (of full scale).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct StudioSurroundDto {
    pub max_texture: f64,
}

/// SC8 Task 7: `studio` (Settings › Studio set › Advanced), always present on read (the stored
/// values or their defaults).
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct StudioSettingsDto {
    pub registration: StudioRegistrationDto,
    pub surround: StudioSurroundDto,
}

/// A partial `studio.registration` update: absent fields stay as stored.
#[derive(Serialize, Deserialize, Type, Clone, Default)]
pub struct StudioRegistrationPatchDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_features: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_inliers: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_inlier_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rms_px: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reproj_px: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iterations: Option<u32>,
}

/// A partial `studio` update; the core merge refuses a value out of range (`invalid_value`).
#[derive(Serialize, Deserialize, Type, Clone, Default)]
pub struct StudioSettingsPatchDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration: Option<StudioRegistrationPatchDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surround: Option<StudioSurroundDto>,
}

fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// A partial `development` update: absent fields stay as stored; a look id must name a look
/// that exists and is not removed (`invalid_data`), `null` = none.
#[derive(Serialize, Deserialize, Type, Clone, Default)]
pub struct DevelopmentSettingsPatchDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_previews: Option<bool>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[specta(type = Option<Option<specta_typescript::Number>>)]
    pub main_look: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[specta(type = Option<Option<specta_typescript::Number>>)]
    pub condition_look: Option<Option<i64>>,
}

/// NE20 (MC-ND14 §6): `capture`, the app-owned capture root (`null` = the default,
/// `~/Pictures/Session Manager/Capture`). A change applies at the next launch.
#[derive(Serialize, Deserialize, Type, Clone, Default)]
pub struct CaptureSettingsDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
}

/// `settings.json` as shown in the settings screen (ch12 §Settings). `preview_delay_s` is the
/// stored value; `effective_preview_delay_s` is the value clamped to 10–30 s (MC-17).
#[derive(Serialize, Deserialize, Type)]
pub struct SettingsDto {
    pub camera: CameraSettingsDto,
    pub document_id: Option<String>,
    pub effective_document_id: String,
    pub default_document_id: String,
    pub preview_recipe: String,
    pub output_format: OutputFormatDto,
    pub style_name: String,
    pub default_shape: String,
    pub master_recipe: String,
    pub export_folder: String,
    pub preview_delay_s: u32,
    pub effective_preview_delay_s: u32,
    pub theme: String,
    pub sku_prefix: Option<String>,
    pub integration: Option<IntegrationSettingsDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export: Option<ExportSettingsDto>,
    /// Settings → Research (R6·U2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub research: Option<ResearchSettingsDto>,
    /// Settings → Phone (LV2); always present on read (the stored value or its default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<PhoneSettingsDto>,
    /// NE10: `development`, always present on read (the stored value or its default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub development: Option<DevelopmentSettingsDto>,
    /// SC8: `studio`, always present on read (the stored value or its defaults).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studio: Option<StudioSettingsDto>,
    /// NE20: `capture` as stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture: Option<CaptureSettingsDto>,
    /// NE20: the app-owned capture root in effect (the stored one or the default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_capture_root: Option<String>,
}

/// A partial update: absent fields stay as stored.
#[derive(Serialize, Deserialize, Type, Default)]
pub struct SettingsPatchDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<CameraSettingsDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_recipe: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<OutputFormatDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_shape: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub master_recipe: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_folder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_delay_s: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku_prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration: Option<IntegrationSettingsDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export: Option<ExportSettingsDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub research: Option<ResearchSettingsDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<PhoneSettingsPatchDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub development: Option<DevelopmentSettingsPatchDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub studio: Option<StudioSettingsPatchDto>,
    /// NE20: refused (`capture_root_refused`) inside the app's data or when not writable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture: Option<CaptureSettingsDto>,
}

fn to_dto(mut value: serde_json::Value) -> Result<SettingsDto, CommandError> {
    // The stored `research` slot read tolerantly, every field present (R6·U2).
    let research = psm_research::config::ResearchSettings::from_slot(value.get("research"));
    value["research"] = serde_json::to_value(research)
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?;
    // NE10: the stored `development` block read tolerantly, every field present.
    let development: psm_core::domain::develop::DevelopSettings = value
        .get("development")
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    value["development"] = serde_json::json!({
        "source": development.source.as_str(),
        "shadow_previews": development.shadow_previews,
        "main_look": development.main_look,
        "condition_look": development.condition_look,
    });
    // SC8: the stored `studio` block read tolerantly, every field present.
    let studio: psm_core::domain::studio::StudioSettings = value
        .get("studio")
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let registration = &studio.registration;
    value["studio"] = serde_json::json!({
        "registration": {
            "min_features": registration.min_features,
            "min_inliers": registration.min_inliers,
            "min_inlier_ratio": registration.min_inlier_ratio,
            "max_rms_px": registration.max_rms_px,
            "reproj_px": registration.reproj_px,
            "iterations": registration.iterations,
        },
        "surround": { "max_texture": studio.surround.max_texture },
    });
    serde_json::from_value(value).map_err(|e| psm_core::Error::InvalidData(e.to_string()).into())
}

#[tauri::command]
#[specta::specta]
pub async fn settings_get(state: State<'_, AppState>) -> Result<SettingsDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<SettingsDto, CommandError> {
        to_dto(app.settings_get()?)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// The styles Capture One lists for Settings → Style (P63): the photographer's own first, then the
/// built-in ones.
#[derive(Serialize, Deserialize, Type)]
pub struct EditorStylesDto {
    pub user: Vec<String>,
    pub built_in: Vec<String>,
}

/// The styles Capture One lists, or `null` when they cannot be read (Capture One not running, or
/// the list unreadable); asking never launches Capture One (P63).
#[tauri::command]
#[specta::specta]
pub async fn editor_styles(
    state: State<'_, AppState>,
) -> Result<Option<EditorStylesDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || match app.editing.styles() {
        Ok(styles) => Ok(Some(EditorStylesDto {
            user: styles.user,
            built_in: styles.built_in,
        })),
        Err(error) => {
            tracing::info!(%error, "Capture One's styles not read");
            Ok(None)
        }
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn settings_set(
    state: State<'_, AppState>,
    patch: SettingsPatchDto,
) -> Result<SettingsDto, CommandError> {
    // NE10 Task 5 (MC-ND9 §1): Settings' looks name looks that exist and are not removed.
    if let Some(development) = &patch.development {
        let app = state.handles()?;
        for look in [development.main_look, development.condition_look] {
            crate::commands::looks::check_look(app.store.as_ref(), look.flatten())?;
        }
    }
    let patch =
        serde_json::to_value(&patch).map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
    let saved = state.settings_set(&patch)?;
    if patch.get("phone").is_some() {
        crate::commands::phone::settings_saved(&saved);
    }
    to_dto(saved)
}

/// Settings → Storage (10F §4): free space on the disk holding the capture root, the space each
/// kind of file uses (computed in the background; `computed` false until the first pass), the
/// minimum free space and, when levels 1–3 cannot reach it, the warning shown in the header.
#[derive(Serialize, Deserialize, Type)]
pub struct StorageDto {
    pub computed: bool,
    pub disk: String,
    pub free_bytes: Option<f64>,
    pub raws_bytes: f64,
    pub duplicates_bytes: f64,
    pub preview_exports_bytes: f64,
    pub preview_cache_bytes: f64,
    pub masters_bytes: f64,
    pub min_free_gb: u32,
    pub warning: Option<String>,
}

fn storage_dto(app: &psm_integrations::AppHandles) -> StorageDto {
    let report = app.storage.report();
    StorageDto {
        computed: report.is_some(),
        disk: report.as_ref().map(|r| r.disk.clone()).unwrap_or_default(),
        free_bytes: report.as_ref().and_then(|r| r.free_bytes).map(|b| b as f64),
        raws_bytes: report.as_ref().map_or(0.0, |r| r.raws_bytes as f64),
        duplicates_bytes: report.as_ref().map_or(0.0, |r| r.duplicates_bytes as f64),
        preview_exports_bytes: report
            .as_ref()
            .map_or(0.0, |r| r.preview_exports_bytes as f64),
        preview_cache_bytes: report
            .as_ref()
            .map_or(0.0, |r| r.preview_cache_bytes as f64),
        masters_bytes: report.as_ref().map_or(0.0, |r| r.masters_bytes as f64),
        min_free_gb: app.settings.storage.min_free_gb,
        warning: app.storage.warning(),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn storage_get(state: State<'_, AppState>) -> Result<StorageDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    Ok(storage_dto(&app))
}

/// Saves the minimum free space (GB); the background job applies it at its next tick.
#[tauri::command]
#[specta::specta]
pub async fn storage_min_free_set(
    _state: State<'_, AppState>,
    app_handle: AppHandle,
    min_free_gb: u32,
) -> Result<StorageDto, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_handle.state::<AppState>();
        state.settings_set(&serde_json::json!({"storage": {"min_free_gb": min_free_gb}}))?;
        let app = state.handles()?;
        Ok(storage_dto(&app))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// Settings → Storage (10F §3): the days a published, clean item's local files are kept.
#[tauri::command]
#[specta::specta]
pub async fn storage_retention_get(state: State<'_, AppState>) -> Result<u32, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    Ok(app.settings.storage.retention_days_after_publish)
}

/// Saves the retention period in days; the background clean-up applies it at its next tick.
#[tauri::command]
#[specta::specta]
pub async fn storage_retention_set(
    _state: State<'_, AppState>,
    app_handle: AppHandle,
    days: u32,
) -> Result<u32, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_handle.state::<AppState>();
        state.settings_set(
            &serde_json::json!({"storage": {"retention_days_after_publish": days}}),
        )?;
        Ok(state
            .handles()?
            .settings
            .storage
            .retention_days_after_publish)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
