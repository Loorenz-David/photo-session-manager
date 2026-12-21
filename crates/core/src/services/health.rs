use crate::domain::{HealthItem, HealthReport};
use crate::{
    Result,
    domain::attribute::{CoreType, Definition},
    ports::{clock::Clock, commerce::CommerceAdapter, store::Store},
    services::attributes::AttributesService,
};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

/// ID4 (PB.2): health codes of the dimension drawings field.
pub const DRAWINGS_FIELD_MISSING: &str = "dimension_drawings_field_missing";
pub const DRAWINGS_FIELD_NOT_FILE_LIST: &str = "dimension_drawings_field_not_file_list";

/// ID4 (PB.2, 08D §10): what the shop's stored definitions say about the drawings key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawingsFieldStatus {
    /// No key is set.
    Unset,
    /// The key is a file list (core `media_list`).
    Found,
    /// No definition has the key.
    Missing,
    /// The key is defined with another type.
    NotFileList,
}

/// The drawings field's status from the stored definitions (`key` empty = `Unset`).
pub fn drawings_field_status(definitions: &[Definition], key: &str) -> DrawingsFieldStatus {
    if key.trim().is_empty() {
        return DrawingsFieldStatus::Unset;
    }
    match definitions.iter().find(|d| d.key == key) {
        None => DrawingsFieldStatus::Missing,
        Some(d) if d.core_type == CoreType::MediaList => DrawingsFieldStatus::Found,
        Some(_) => DrawingsFieldStatus::NotFileList,
    }
}

/// The health sentence (PB.2): "Dimension drawings field <key> not found in the shop" / "… is
/// not a file list" (the key bare, as the condition-photos sentence writes it). The publish
/// notification quotes it.
pub fn drawings_field_sentence(key: &str, not_file_list: bool) -> String {
    if not_file_list {
        format!("Dimension drawings field {key} is not a file list")
    } else {
        format!("Dimension drawings field {key} not found in the shop")
    }
}

/// ID4 (PB.2): the drawings field's status for Settings → Shopify, from the integration's stored
/// definitions (`Unset` without an integration or a key).
pub fn dimension_drawings_field_status(
    store: &dyn Store,
    commerce: Option<&dyn CommerceAdapter>,
) -> Result<DrawingsFieldStatus> {
    let Some(adapter) = commerce else {
        return Ok(DrawingsFieldStatus::Unset);
    };
    let mut definitions = Vec::new();
    store.transaction(&mut |tx| {
        definitions = tx.attribute_definitions("shopify")?;
        Ok(())
    })?;
    Ok(drawings_field_status(
        &definitions,
        &adapter.dimension_illustrations_key(),
    ))
}

/// 10M MC-ND14 §5 (NE12 L7): the Capture One codes Health hides while no photo needs Capture One.
/// Tethering codes (`capture_folder_not_set` and the like) are not among them.
pub const CAPTURE_ONE_CODES: &[&str] = &[
    "hooks_compiled",
    "hooks",
    "hooks_not_installed",
    "recipes",
    "recipe_missing",
    "editor_not_installed",
    "editor_not_pro",
    "automation_denied",
    "editor_not_running",
    "style_not_found",
    "editor_not_following",
    "variant_not_found",
];

/// Whether `code` is one of the Capture One entries (the `document*` codes included).
pub fn is_capture_one_code(code: &str) -> bool {
    CAPTURE_ONE_CODES.contains(&code) || code.starts_with("document")
}

/// Answers whether Health shows the Capture One entries (asked at report time).
pub type CaptureOneShown = Arc<dyn Fn() -> bool + Send + Sync>;

#[derive(Default)]
pub struct HealthService {
    items: Mutex<Vec<HealthItem>>,
    capture_one_shown: Mutex<Option<CaptureOneShown>>,
}

impl HealthService {
    /// ch12 §Health, 09A MC-23/MC-24: whether a Shopify token can be obtained (detail = the
    /// MC-23 message) and whether the condition-photos field exists in the stored definitions
    /// as the one `media_list` field. Without an integration both items are absent.
    pub fn check_integration(
        &self,
        store: &dyn Store,
        clock: &dyn Clock,
        commerce: Option<&dyn CommerceAdapter>,
    ) -> Result<()> {
        let Some(adapter) = commerce else {
            self.clear("integration_token_invalid");
            self.clear("condition_field_missing");
            self.clear(DRAWINGS_FIELD_MISSING);
            self.clear(DRAWINGS_FIELD_NOT_FILE_LIST);
            return Ok(());
        };
        match adapter.check_token() {
            Ok(()) => self.set_ok("integration_token_invalid", "Shopify token obtainable"),
            Err(error) => self.set("integration_token_invalid", error.to_string()),
        }
        let started = Instant::now();
        let refreshed =
            AttributesService::new(store, clock, Some("shopify")).refresh_schema(adapter);
        tracing::info!(
            duration_ms = started.elapsed().as_millis() as u64,
            "health: attributes_schema"
        );
        if let Err(error) = &refreshed {
            tracing::warn!(%error, "health: schema refresh failed");
        }
        let key = adapter.condition_photos_key().to_owned();
        let mut definitions = Vec::new();
        store.transaction(&mut |tx| {
            definitions = tx.attribute_definitions("shopify")?;
            Ok(())
        })?;
        if refreshed.is_err() && definitions.is_empty() {
            self.set(
                "condition_field_missing",
                format!("Condition photos field {key} unknown: shop fields not read yet"),
            );
            return Ok(());
        }
        // ID4 (PB.2): the dimension drawings field, beside the condition-photos field; nothing at
        // all without a key, and nothing while it is found as a file list.
        self.clear(DRAWINGS_FIELD_MISSING);
        self.clear(DRAWINGS_FIELD_NOT_FILE_LIST);
        let drawings = adapter.dimension_illustrations_key();
        match drawings_field_status(&definitions, &drawings) {
            DrawingsFieldStatus::Missing => self.set(
                DRAWINGS_FIELD_MISSING,
                drawings_field_sentence(&drawings, false),
            ),
            DrawingsFieldStatus::NotFileList => self.set(
                DRAWINGS_FIELD_NOT_FILE_LIST,
                drawings_field_sentence(&drawings, true),
            ),
            DrawingsFieldStatus::Unset | DrawingsFieldStatus::Found => {}
        }
        match definitions.iter().find(|definition| definition.key == key) {
            None => self.set(
                "condition_field_missing",
                format!("Condition photos field {key} not found in the shop"),
            ),
            Some(definition) if definition.core_type != CoreType::MediaList => self.set(
                "condition_field_missing",
                format!("Condition photos field {key} is not a file list"),
            ),
            Some(_) => self.set_ok(
                "condition_field_missing",
                format!("Condition photos field {key} found"),
            ),
        }
        Ok(())
    }
    pub fn new() -> Self {
        Self::default()
    }
    /// NE12 (MC-ND14 §5): installs the question "does any photo still need Capture One?"; while
    /// it answers no, `report` leaves the Capture One entries out.
    pub fn set_capture_one_shown(&self, shown: CaptureOneShown) {
        if let Ok(mut slot) = self.capture_one_shown.lock() {
            *slot = Some(shown);
        }
    }
    pub fn set(&self, code: &str, detail: impl Into<String>) {
        if let Ok(mut items) = self.items.lock() {
            items.retain(|item| item.code != code || code == "recipe_missing");
            items.push(HealthItem {
                code: code.into(),
                ok: false,
                detail: detail.into(),
            });
        }
    }
    pub fn set_ok(&self, code: &str, detail: impl Into<String>) {
        if let Ok(mut items) = self.items.lock() {
            items.retain(|item| item.code != code);
            items.push(HealthItem {
                code: code.into(),
                ok: true,
                detail: detail.into(),
            });
        }
    }
    pub fn clear(&self, code: &str) {
        if let Ok(mut items) = self.items.lock() {
            items.retain(|item| item.code != code);
        }
    }
    pub fn has(&self, code: &str) -> bool {
        self.items
            .lock()
            .is_ok_and(|items| items.iter().any(|i| i.code == code && !i.ok))
    }
    pub fn report(
        &self,
        data_dir: &str,
        hooks_compiled: bool,
        nudge_listening: bool,
    ) -> HealthReport {
        let mut report = HealthReport {
            items: vec![
                HealthItem {
                    code: "data_dir".into(),
                    ok: true,
                    detail: data_dir.into(),
                },
                HealthItem {
                    code: "hooks_compiled".into(),
                    ok: hooks_compiled,
                    detail: if hooks_compiled {
                        "Compiled"
                    } else {
                        "Unavailable"
                    }
                    .into(),
                },
                HealthItem {
                    code: "nudge_listening".into(),
                    ok: nudge_listening,
                    detail: if nudge_listening {
                        "Listening"
                    } else {
                        "Unavailable"
                    }
                    .into(),
                },
            ],
        };
        if let Ok(extra) = self.items.lock() {
            report.items.extend(extra.iter().cloned());
        }
        let shown = self
            .capture_one_shown
            .lock()
            .ok()
            .and_then(|slot| slot.clone());
        if shown.is_some_and(|shown| !shown()) {
            report.items.retain(|item| !is_capture_one_code(&item.code));
        }
        report
    }
}
