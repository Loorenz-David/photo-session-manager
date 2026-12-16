//! The live illustrator settings slot and its validated run defaults.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::config::PriceRow;
use psm_illustrate::compose::Frame;
use psm_illustrate::ports::{E9_STYLE_INSTRUCTION, LEGACY_STYLE_INSTRUCTION, STYLE_INSTRUCTION};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ExportShape {
    #[serde(rename = "1:1")]
    #[default]
    OneOne,
    #[serde(rename = "4:5")]
    FourFive,
    #[serde(rename = "2:3")]
    TwoThree,
    #[serde(rename = "3:4")]
    ThreeFour,
    #[serde(rename = "4:3")]
    FourThree,
    #[serde(rename = "3:2")]
    ThreeTwo,
    #[serde(rename = "as_drawn")]
    AsDrawn,
}
impl ExportShape {
    pub const ALL: [Self; 7] = [
        Self::OneOne,
        Self::FourFive,
        Self::TwoThree,
        Self::ThreeFour,
        Self::FourThree,
        Self::ThreeTwo,
        Self::AsDrawn,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OneOne => "1:1",
            Self::FourFive => "4:5",
            Self::TwoThree => "2:3",
            Self::ThreeFour => "3:4",
            Self::FourThree => "4:3",
            Self::ThreeTwo => "3:2",
            Self::AsDrawn => "as_drawn",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shape| shape.as_str() == name)
    }
    pub fn frame(self) -> Frame {
        match self {
            Self::OneOne => Frame::Ratio {
                width: 1,
                height: 1,
            },
            Self::FourFive => Frame::Ratio {
                width: 4,
                height: 5,
            },
            Self::TwoThree => Frame::Ratio {
                width: 2,
                height: 3,
            },
            Self::ThreeFour => Frame::Ratio {
                width: 3,
                height: 4,
            },
            Self::FourThree => Frame::Ratio {
                width: 4,
                height: 3,
            },
            Self::ThreeTwo => Frame::Ratio {
                width: 3,
                height: 2,
            },
            Self::AsDrawn => Frame::AsDrawn,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportSettings {
    pub shape: ExportShape,
}

pub const DEFAULTS_VERSION: u32 = 3;

/// MIG.6: an earlier shipped style text, never edited by the owner.
fn earlier_shipped(instruction: &str) -> bool {
    let trimmed = instruction.trim();
    trimmed == LEGACY_STYLE_INSTRUCTION || trimmed == E9_STYLE_INSTRUCTION
}

pub fn migrate_patch(stored: Option<&Json>, patch: &Json) -> Json {
    let Some(fields) = patch.as_object() else {
        return patch.clone();
    };
    let version = stored
        .and_then(|v| v.get("defaults_version"))
        .and_then(Json::as_u64)
        .unwrap_or(0);
    if version >= DEFAULTS_VERSION as u64 {
        return patch.clone();
    }
    let mut result = fields.clone();
    if !result.contains_key("style")
        && let Some(style) = stored
            .and_then(|v| v.get("style"))
            .and_then(Json::as_object)
    {
        let mut style = style.clone();
        if style
            .get("instruction")
            .and_then(Json::as_str)
            .is_some_and(earlier_shipped)
        {
            style.insert("instruction".into(), Json::String(STYLE_INSTRUCTION.into()));
        }
        result.insert("style".into(), Json::Object(style));
    }
    if !result.contains_key("models")
        && let Some(models) = stored
            .and_then(|v| v.get("models"))
            .and_then(Json::as_object)
    {
        let mut models = models.clone();
        if version < 2
            && models
                .get("style")
                .and_then(Json::as_object)
                .and_then(|v| v.get("quality"))
                .and_then(Json::as_str)
                == Some("medium")
            && let Some(style) = models.get_mut("style").and_then(Json::as_object_mut)
        {
            style.insert("quality".into(), Json::String("low".into()));
        }
        result.insert("models".into(), Json::Object(models));
    }
    result.insert("defaults_version".into(), Json::from(DEFAULTS_VERSION));
    Json::Object(result)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleSettings {
    pub instruction: String,
    pub examples: Vec<String>,
}
impl Default for StyleSettings {
    fn default() -> Self {
        Self {
            instruction: psm_illustrate::ports::STYLE_INSTRUCTION.into(),
            examples: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImageModel {
    pub model: String,
    pub quality: String,
}
impl Default for ImageModel {
    fn default() -> Self {
        Self {
            model: "gpt-image-2".into(),
            quality: "low".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextModel {
    pub model: String,
    pub effort: String,
}
impl Default for TextModel {
    fn default() -> Self {
        Self {
            model: "gpt-6.1-terra".into(),
            effort: "low".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IllustratorModels {
    pub style: ImageModel,
    pub check: TextModel,
    pub spots: TextModel,
    pub setup: TextModel,
    pub example: TextModel,
}
impl Default for IllustratorModels {
    fn default() -> Self {
        Self {
            style: ImageModel::default(),
            check: TextModel::default(),
            spots: TextModel::default(),
            setup: TextModel {
                model: "gpt-6.1-terra".into(),
                effort: "medium".into(),
            },
            example: TextModel {
                model: "gpt-6.1-terra".into(),
                effort: "medium".into(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IllustratorSettings {
    pub defaults_version: u32,
    pub auto: bool,
    pub local_fallback: bool,
    pub needs_approval: bool,
    pub quiet_seconds: u32,
    pub style: StyleSettings,
    pub models: IllustratorModels,
    pub prices: Vec<PriceRow>,
    pub max_corrections: u32,
    pub export: ExportSettings,
}
impl Default for IllustratorSettings {
    fn default() -> Self {
        let price = |unit: Option<&str>, rate: Option<&str>, fallback: Option<&str>| PriceRow {
            provider: "openai".into(),
            model: "gpt-image-2".into(),
            unit: unit.map(str::to_owned),
            usd_per_million: rate.map(str::to_owned),
            fallback_call_usd: fallback.map(str::to_owned),
        };
        Self {
            defaults_version: DEFAULTS_VERSION,
            auto: true,
            local_fallback: false,
            needs_approval: true,
            quiet_seconds: 1,
            style: StyleSettings::default(),
            models: IllustratorModels::default(),
            prices: vec![
                price(Some("input_token"), Some("8.00"), None),
                price(Some("output_token"), Some("30.00"), None),
                price(None, None, Some("0.10")),
            ],
            max_corrections: 5,
            export: ExportSettings::default(),
        }
    }
}
impl IllustratorSettings {
    /// A damaged field is ignored independently; the other saved fields survive.
    pub fn from_slot(slot: Option<&Json>) -> Self {
        let Some(Json::Object(given)) = slot else {
            return Self::default();
        };
        let mut merged = serde_json::to_value(Self::default()).unwrap();
        for (key, value) in given {
            if key == "style" || key == "models" || key == "export" {
                if let Some(fields) = value.as_object() {
                    for (field, child) in fields {
                        if key == "models" {
                            if let Some(parts) = child.as_object() {
                                for (part, leaf) in parts {
                                    let mut trial = merged.clone();
                                    trial[key][field][part] = leaf.clone();
                                    if serde_json::from_value::<Self>(trial.clone()).is_ok() {
                                        merged = trial;
                                    }
                                }
                            }
                        } else {
                            let mut trial = merged.clone();
                            trial[key][field] = child.clone();
                            if serde_json::from_value::<Self>(trial.clone()).is_ok() {
                                merged = trial;
                            }
                        }
                    }
                }
            } else {
                let mut trial = merged.clone();
                trial[key] = value.clone();
                if serde_json::from_value::<Self>(trial.clone()).is_ok() {
                    merged = trial;
                }
            }
        }
        let mut settings: Self = serde_json::from_value(merged).unwrap_or_default();
        let version = given
            .get("defaults_version")
            .and_then(Json::as_u64)
            .unwrap_or(0);
        if version < DEFAULTS_VERSION as u64 {
            if earlier_shipped(&settings.style.instruction) {
                settings.style.instruction = STYLE_INSTRUCTION.into();
            }
            if version < 2
                && given
                    .get("models")
                    .and_then(|v| v.pointer("/style/quality"))
                    .and_then(Json::as_str)
                    == Some("medium")
            {
                settings.models.style.quality = "low".into();
            }
        }
        settings.defaults_version = DEFAULTS_VERSION;
        settings
    }
    pub fn validate(patch: &Json) -> Result<(), String> {
        let Some(obj) = patch.as_object() else {
            return Err("illustrator must be an object".into());
        };
        if let Some(version) = obj.get("defaults_version")
            && !version.as_u64().is_some_and(|x| x <= u32::MAX as u64)
        {
            return Err("defaults_version must be an unsigned integer".into());
        }
        if let Some(value) = obj.get("local_fallback")
            && !value.is_boolean()
        {
            return Err("local_fallback must be true or false".into());
        }
        if let Some(v) = obj.get("quiet_seconds")
            && !v.as_u64().is_some_and(|x| x <= 600)
        {
            return Err("quiet_seconds must be 0–600".into());
        }
        if let Some(v) = obj.get("max_corrections")
            && !v.as_u64().is_some_and(|x| x <= 20)
        {
            return Err("max_corrections must be 0–20".into());
        }
        if let Some(export) = obj.get("export") {
            let Some(export) = export.as_object() else {
                return Err("export must be an object".into());
            };
            if let Some(shape) = export.get("shape")
                && !shape.as_str().and_then(ExportShape::from_name).is_some()
            {
                return Err(
                    "export.shape must be one of 1:1, 4:5, 2:3, 3:4, 4:3, 3:2, as_drawn".into(),
                );
            }
        }
        if let Some(examples) = obj.get("style").and_then(|style| style.get("examples"))
            && !examples
                .as_array()
                .is_some_and(|x| x.len() <= 3 && x.iter().all(Json::is_string))
        {
            return Err("style.examples must hold at most three names".into());
        }
        if let Some(models) = obj.get("models") {
            for name in ["style", "check", "spots", "setup", "example"] {
                if let Some(model) = models.get(name) {
                    if let Some(v) = model.get("model")
                        && !v.as_str().is_some_and(|s| !s.trim().is_empty())
                    {
                        return Err(format!("models.{name}.model must not be blank"));
                    }
                    if name == "style" {
                        if let Some(v) = model.get("quality")
                            && !matches!(v.as_str(), Some("low" | "medium" | "high"))
                        {
                            return Err("models.style.quality must be low, medium or high".into());
                        }
                    } else if let Some(v) = model.get("effort")
                        && !matches!(
                            v.as_str(),
                            Some("none" | "minimal" | "low" | "medium" | "high" | "xhigh")
                        )
                    {
                        return Err(format!("models.{name}.effort is invalid"));
                    }
                }
            }
        }
        if let Some(v) = obj.get("prices") {
            let Some(rows) = v.as_array() else {
                return Err("prices must be a list".into());
            };
            for row in rows {
                for name in ["usd_per_million", "fallback_call_usd"] {
                    if let Some(amount) = row.get(name).filter(|v| !v.is_null())
                        && amount
                            .as_str()
                            .and_then(crate::rules::cost::parse_micro_usd)
                            .is_none()
                    {
                        return Err(format!("prices.{name} is invalid"));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uca_c1a_missing_local_fallback_is_off() {
        for slot in [
            None,
            Some(serde_json::json!({})),
            Some(serde_json::json!({"auto": true})),
        ] {
            assert!(!IllustratorSettings::from_slot(slot.as_ref()).local_fallback);
        }
    }
    #[test]
    fn uca_c1b_local_fallback_type() {
        let on = serde_json::json!({"local_fallback": true});
        assert!(IllustratorSettings::from_slot(Some(&on)).local_fallback);
        assert_eq!(IllustratorSettings::validate(&on), Ok(()));
        assert_eq!(
            IllustratorSettings::validate(&serde_json::json!({"local_fallback": false})),
            Ok(())
        );
        assert_eq!(
            IllustratorSettings::validate(&serde_json::json!({"local_fallback": "yes"})),
            Err("local_fallback must be true or false".into())
        );
    }
    #[test]
    fn cr35_c3a_default_shape() {
        assert_eq!(IllustratorSettings::default().export.shape.as_str(), "1:1");
        assert_eq!(
            IllustratorSettings::from_slot(Some(&serde_json::json!({"auto":false})))
                .export
                .shape
                .as_str(),
            "1:1"
        );
    }
    #[test]
    fn cr35_c3b_all_shapes_round_trip() {
        for shape in ExportShape::ALL {
            let name = shape.as_str();
            let slot = serde_json::json!({"export":{"shape":name}});
            assert_eq!(IllustratorSettings::validate(&slot), Ok(()));
            assert_eq!(
                IllustratorSettings::from_slot(Some(&slot))
                    .export
                    .shape
                    .as_str(),
                name
            );
        }
    }
    #[test]
    fn cr35_c3c_invalid_shape_refused() {
        assert_eq!(
            IllustratorSettings::validate(&serde_json::json!({"export":{"shape":"16:9"}})),
            Err("export.shape must be one of 1:1, 4:5, 2:3, 3:4, 4:3, 3:2, as_drawn".into())
        );
        assert_eq!(
            IllustratorSettings::validate(&serde_json::json!({"export":"1:1"})),
            Err("export must be an object".into())
        );
    }
    #[test]
    fn cr35_c3d_damaged_shape_keeps_other_field() {
        let got = IllustratorSettings::from_slot(Some(
            &serde_json::json!({"export":{"shape":"16:9"},"max_corrections":3}),
        ));
        assert_eq!(got.export.shape.as_str(), "1:1");
        assert_eq!(got.max_corrections, 3);
    }
    #[test]
    fn defaults_tolerant_read_and_validation() {
        let d = IllustratorSettings::default();
        assert_eq!(
            (d.auto, d.needs_approval, d.quiet_seconds, d.max_corrections),
            (true, true, 1, 5)
        );
        assert_eq!(d.models.style.model, "gpt-image-2");
        assert_eq!(d.models.check.model, "gpt-6.1-terra");
        let got = IllustratorSettings::from_slot(Some(
            &serde_json::json!({"auto":false,"max_corrections":"five"}),
        ));
        assert!(!got.auto);
        assert_eq!(got.max_corrections, 5);
        for bad in [
            serde_json::json!({"models":{"style":{"quality":"ultra"}}}),
            serde_json::json!({"max_corrections":21}),
            serde_json::json!({"style":{"examples":["a","b","c","d"]}}),
            serde_json::json!({"models":{"check":{"model":""}}}),
        ] {
            assert!(IllustratorSettings::validate(&bad).is_err());
        }
    }
}
