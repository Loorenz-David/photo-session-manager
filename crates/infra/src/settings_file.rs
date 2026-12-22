use crate::paths::AppPaths;
use psm_core::{
    Error, Result,
    domain::{
        camera::CameraSettings,
        develop::DevelopSettings,
        live::PhoneSettings,
        output::OutputFormat,
        storage::{ExportSettings, StorageSettings},
        studio::StudioSettings,
        tape::TapeSettings,
    },
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::PathBuf,
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub camera: CameraSettings,
    pub document_id: Option<String>,
    pub preview_recipe: String,
    pub master_recipe: String,
    /// 10D MC-28: the size and quality of every output (replaces the retired `web_recipe`, which
    /// is ignored on read and dropped on the next save).
    pub output_format: OutputFormat,
    pub style_name: String,
    pub default_shape: String,
    pub export_folder: String,
    #[serde(deserialize_with = "deserialize_preview_delay")]
    pub preview_delay_s: u32,
    pub theme: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku_prefix: Option<String>,
    pub integration: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub research: Option<serde_json::Value>,
    /// W3 (`master_plan_writer.md` §4 Settings): the writer's opaque slot, read live by the
    /// research engine (`psm_research::writer::config::WriterSettings::from_slot`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writer: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub illustrator: Option<serde_json::Value>,
    /// C1 (`master_plan_conversations.md` §4 Settings): the conversations slot
    /// (`ConversationSettings`: server, sound, banner), read live through the slot port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversations: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_tracker: Option<serde_json::Value>,
    /// 10F §4: the minimum free space (Settings → Storage; default 20 GB).
    pub storage: StorageSettings,
    /// Changelog 47 (P69): `export.prepare_masters` — masters prepared once a session is Ready.
    pub export: ExportSettings,
    /// Changelog 45 (P65): `commerce.inventory_default` — the stock a new item starts with.
    pub commerce: CommerceSettings,
    /// LV2 (`master_plan_live.md` §4.5): the phone server's switch and port.
    pub phone: PhoneSettings,
    pub tape: TapeSettings,
    /// NE4 (master plan §4.7): `{source, shadow_previews, main_look, condition_look}`; missing →
    /// `native` (N18, NE20), `true`, none, none. A file that says `capture_one` keeps it.
    pub development: DevelopSettings,
    pub studio: StudioSettings,
    /// NE20 (master plan §4.7, PC-8): `{"root": <path>}`, the app-owned capture folder; missing
    /// or empty → `<home>/Pictures/Session Manager/Capture` (`effective_capture_root`).
    pub capture: CaptureSettings,
}

/// NE20 (book `10M` MC-ND14 §6, master plan PC-8): `capture.root`, the app-owned capture root new
/// sessions are filed under while Capture One is out of the path. A change takes effect at the
/// next launch.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CaptureSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
}

/// Changelog 45 (P65): `{"inventory_default": null | {"location_id", "location_name", "quantity"}}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CommerceSettings {
    pub inventory_default: Option<InventoryDefault>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryDefault {
    pub location_id: String,
    pub location_name: String,
    pub quantity: i64,
}

fn deserialize_preview_delay<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<u32, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value {
        serde_json::Value::Number(n) => {
            n.as_u64().and_then(|v| u32::try_from(v).ok()).unwrap_or(15)
        }
        serde_json::Value::String(s) => s.parse().unwrap_or(15),
        _ => 15,
    })
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            camera: CameraSettings::default(),
            document_id: None,
            preview_recipe: "PSM Preview".into(),
            master_recipe: "PSM Master".into(),
            output_format: OutputFormat::default(),
            style_name: String::new(),
            default_shape: "1:1".into(),
            export_folder: PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Pictures/Session Manager Export")
                .to_string_lossy()
                .into_owned(),
            preview_delay_s: 15,
            theme: "light".into(),
            sku_prefix: None,
            integration: None,
            research: None,
            writer: None,
            illustrator: None,
            conversations: None,
            work_tracker: None,
            storage: StorageSettings::default(),
            export: ExportSettings::default(),
            commerce: CommerceSettings::default(),
            phone: PhoneSettings::default(),
            tape: TapeSettings::default(),
            development: DevelopSettings::default(),
            studio: StudioSettings::default(),
            capture: CaptureSettings::default(),
        }
    }
}

impl Settings {
    fn from_legacy(raw: &[u8]) -> Result<Self> {
        let value: serde_json::Value =
            serde_json::from_slice(raw).map_err(|e| Error::InvalidData(e.to_string()))?;
        let mut settings: Self =
            serde_json::from_value(value.clone()).map_err(|e| Error::InvalidData(e.to_string()))?;
        if value.get("default_shape").is_none()
            && let Some(legacy) = value.get("crop_on_arrival").and_then(|v| v.as_str())
        {
            settings.default_shape = legacy_default_shape(legacy).into();
        }
        Ok(settings)
    }
    pub fn default_document_id(&self, paths: &AppPaths) -> PathBuf {
        paths.home.join("Pictures/Session Manager")
    }
    /// NE20 (PC-8): `capture.root` when set, else the default app-owned capture root.
    pub fn effective_capture_root(&self, paths: &AppPaths) -> PathBuf {
        self.capture
            .root
            .as_deref()
            .filter(|root| !root.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| paths.default_capture_root())
    }
    pub fn effective_document_id(&self, paths: &AppPaths) -> PathBuf {
        self.document_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.default_document_id(paths))
    }
    pub fn open_lenient(paths: &AppPaths) -> Result<(Self, Option<String>)> {
        let path = paths.settings();
        if !path.exists() {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)?;
            serde_json::to_writer_pretty(&mut file, &Self::default())
                .map_err(|e| Error::InvalidData(e.to_string()))?;
        }
        let raw = fs::read(&path)?;
        match Self::from_legacy(&raw) {
            Ok(settings) => Ok((settings, None)),
            Err(error) => {
                tracing::warn!(%error, "settings.json invalid; using defaults");
                Ok((Self::default(), Some(error.to_string())))
            }
        }
    }
    pub fn open(paths: &AppPaths) -> Result<Self> {
        let path = paths.settings();
        if !path.exists() {
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)?;
            f.write_all(
                serde_json::to_string_pretty(&Self::default())
                    .map_err(|e| Error::InvalidData(e.to_string()))?
                    .as_bytes(),
            )?;
        }
        let raw = fs::read(&path)?;
        let settings = Self::from_legacy(&raw)?;
        Ok(settings)
    }

    pub fn set(paths: &AppPaths, settings: &Self) -> Result<()> {
        let path = paths.settings();
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = (|| -> Result<()> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temp)?;
            serde_json::to_writer_pretty(&mut file, settings)
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            file.flush()?;
            file.sync_all()?;
            fs::rename(&temp, &path)?;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}

pub fn legacy_default_shape(value: &str) -> &'static str {
    match value {
        "off" => "original",
        "4x5" => "4:5",
        "2x3" => "2:3",
        "16x9" => "16:9",
        _ => "1:1",
    }
}

/// The typed `integration` block (09A MC-23/MC-24):
/// `{"kind":"shopify","shop_domain","api_version","client_id","client_secret","condition_photos_key"}`.
/// An absent `api_version` reads as `"2026-10"`; an absent `condition_photos_key` as
/// `"custom.damage_report"`. `Debug` never shows the client secret.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationSettings {
    pub kind: String,
    pub shop_domain: String,
    #[serde(default = "default_api_version")]
    pub api_version: String,
    pub client_id: String,
    pub client_secret: String,
    #[serde(default = "default_condition_photos_key")]
    pub condition_photos_key: String,
    #[serde(default)]
    pub dimension_illustrations_key: String,
}

fn default_api_version() -> String {
    "2026-10".into()
}

fn default_condition_photos_key() -> String {
    "custom.damage_report".into()
}

impl std::fmt::Debug for IntegrationSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IntegrationSettings")
            .field("kind", &self.kind)
            .field("shop_domain", &self.shop_domain)
            .field("api_version", &self.api_version)
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("condition_photos_key", &self.condition_photos_key)
            .field(
                "dimension_illustrations_key",
                &self.dimension_illustrations_key,
            )
            .finish()
    }
}

impl Settings {
    /// The typed integration block; `None` when the key is absent or `null`.
    pub fn integration_settings(&self) -> Result<Option<IntegrationSettings>> {
        match &self.integration {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(value) => serde_json::from_value(value.clone())
                .map(Some)
                .map_err(|e| Error::InvalidData(format!("integration settings: {e}"))),
        }
    }
}
