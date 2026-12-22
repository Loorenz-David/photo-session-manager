use crate::{Error, Result};
use serde_json::Value;

pub struct SettingsService;

impl SettingsService {
    pub fn get(settings: &Value) -> Value {
        let mut shown = settings.clone();
        if let Some(secret) = shown.pointer_mut("/integration/client_secret")
            && let Some(raw) = secret.as_str()
        {
            let end = raw
                .chars()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<String>();
            *secret = Value::String(format!("••••{end}"));
        }
        let effective = settings
            .get("preview_delay_s")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(15)
            .clamp(10, 30);
        shown["effective_preview_delay_s"] = Value::from(effective);
        shown
    }

    pub fn set(current: &Value, patch: &Value) -> Result<Value> {
        let mut next = current.clone();
        let changes = patch
            .as_object()
            .ok_or_else(|| Error::InvalidValue("settings patch".into()))?;
        for (key, value) in changes {
            if ![
                "document_id",
                "preview_recipe",
                "master_recipe",
                "output_format",
                "style_name",
                "export_folder",
                "preview_delay_s",
                "theme",
                "sku_prefix",
                "integration",
                "default_shape",
                "camera",
                "storage",
                "export",
                "research",
                "writer",
                "illustrator",
                "conversations",
                "phone",
                "tape",
                "development",
                "studio",
                "capture",
            ]
            .contains(&key.as_str())
            {
                return Err(Error::InvalidValue(key.clone()));
            }
            if key == "export_folder"
                && !value
                    .as_str()
                    .is_some_and(|s| std::path::Path::new(s).is_absolute())
            {
                return Err(Error::RelativePath);
            }
            if key == "storage" {
                if !valid_storage(value) {
                    return Err(Error::InvalidValue("storage".into()));
                }
                // P62: the fields given replace those stored; the others are kept.
                let mut storage = match current.get("storage") {
                    Some(Value::Object(stored)) => stored.clone(),
                    _ => serde_json::Map::new(),
                };
                if let Some(fields) = value.as_object() {
                    for (field, v) in fields {
                        storage.insert(field.clone(), v.clone());
                    }
                }
                next[key] = Value::Object(storage);
                continue;
            }
            if key == "research"
                || key == "writer"
                || key == "conversations"
                || key == "illustrator"
            {
                // R7·U1: the top-level fields given replace those stored; the others are kept.
                // The research engine validates the patch before this runs (W3: the writer's
                // slot likewise; C1: the conversations slot, validated by the caller first).
                let Some(fields) = value.as_object() else {
                    return Err(Error::InvalidValue(key.clone()));
                };
                let mut research = match current.get(key.as_str()) {
                    Some(Value::Object(stored)) => stored.clone(),
                    _ => serde_json::Map::new(),
                };
                for (field, v) in fields {
                    research.insert(field.clone(), v.clone());
                }
                next[key] = Value::Object(research);
                continue;
            }
            if key == "export" {
                // Changelog 47 (P69): `{"prepare_masters": bool}`; other stored fields kept.
                let Some(prepare) = value
                    .as_object()
                    .filter(|fields| fields.keys().all(|f| f == "prepare_masters"))
                    .and_then(|fields| fields.get("prepare_masters"))
                    .and_then(Value::as_bool)
                else {
                    return Err(Error::InvalidValue("export".into()));
                };
                let mut export = match current.get("export") {
                    Some(Value::Object(stored)) => stored.clone(),
                    _ => serde_json::Map::new(),
                };
                export.insert("prepare_masters".into(), Value::Bool(prepare));
                next[key] = Value::Object(export);
                continue;
            }
            if key == "phone" {
                // LV2 (§4.5, §6): `{"enabled"?: bool, "port"?: u16}`; the fields given replace
                // those stored. The port is refused below 1024, on the FTP control port and inside
                // the FTP passive range (`phone_port_invalid`).
                let Some(fields) = value.as_object().filter(|fields| {
                    fields.iter().all(|(field, v)| match field.as_str() {
                        "enabled" => v.is_boolean(),
                        "port" => v.is_u64(),
                        _ => false,
                    })
                }) else {
                    return Err(Error::InvalidValue("phone".into()));
                };
                if let Some(port) = fields.get("port").and_then(Value::as_u64)
                    && !valid_phone_port(port, current.get("camera"))
                {
                    return Err(Error::PhonePortInvalid);
                }
                let mut phone = match current.get("phone") {
                    Some(Value::Object(stored)) => stored.clone(),
                    _ => serde_json::Map::new(),
                };
                for (field, v) in fields {
                    phone.insert(field.clone(), v.clone());
                }
                next[key] = Value::Object(phone);
                continue;
            }
            if key == "capture" {
                // NE20 (master plan §4.7, PC-8): `{"root": <absolute path>}`. Where it may be
                // (outside the data directory, writable) is checked by the caller, which knows it.
                let Some(root) = value
                    .as_object()
                    .filter(|fields| fields.keys().all(|field| field == "root"))
                    .and_then(|fields| fields.get("root"))
                    .and_then(Value::as_str)
                else {
                    return Err(Error::InvalidValue("capture".into()));
                };
                if !std::path::Path::new(root).is_absolute() {
                    return Err(Error::RelativePath);
                }
                next[key] = serde_json::json!({ "root": root });
                continue;
            }
            if key == "development" {
                // NE4 (master plan §4.7; projection L15): `{"shadow_previews"?: bool,
                // "source"?: "capture_one" | "native"}`; NE6 (projection L5) adds
                // `"main_look"?, "condition_look"?: look id | null`; the fields given replace
                // those stored.
                let Some(fields) = value.as_object().filter(|fields| {
                    fields.iter().all(|(field, v)| match field.as_str() {
                        "shadow_previews" => v.is_boolean(),
                        "main_look" | "condition_look" => {
                            v.is_null() || v.as_i64().is_some_and(|id| id > 0)
                        }
                        "source" => v
                            .as_str()
                            .and_then(crate::domain::develop::DevelopSource::parse)
                            .is_some(),
                        _ => false,
                    })
                }) else {
                    return Err(Error::InvalidValue("development".into()));
                };
                let mut development = match current.get("development") {
                    Some(Value::Object(stored)) => stored.clone(),
                    _ => serde_json::Map::new(),
                };
                for (field, v) in fields {
                    development.insert(field.clone(), v.clone());
                }
                next[key] = Value::Object(development);
                continue;
            }
            if key == "studio" {
                // SC2: `{"registration"?: {…}}`; SC8 (orchestrator note 1): `"surround"?:
                // {"max_texture": finite > 0}`. At least one block; the fields given replace those
                // stored.
                let Some(blocks) = value.as_object().filter(|blocks| {
                    !blocks.is_empty()
                        && blocks
                            .keys()
                            .all(|block| matches!(block.as_str(), "registration" | "surround"))
                }) else {
                    return Err(Error::InvalidValue("studio".into()));
                };
                let empty = serde_json::Map::new();
                let registration = match blocks.get("registration") {
                    None => &empty,
                    Some(block) => block
                        .as_object()
                        .filter(|fields| !fields.is_empty())
                        .ok_or_else(|| Error::InvalidValue("studio".into()))?,
                };
                let surround = match blocks.get("surround") {
                    None => &empty,
                    Some(block) => block
                        .as_object()
                        .filter(|fields| {
                            !fields.is_empty() && fields.keys().all(|f| f == "max_texture")
                        })
                        .ok_or_else(|| Error::InvalidValue("studio".into()))?,
                };
                if registration.keys().any(|field| {
                    !matches!(
                        field.as_str(),
                        "min_features"
                            | "min_inliers"
                            | "min_inlier_ratio"
                            | "max_rms_px"
                            | "reproj_px"
                            | "iterations"
                    )
                }) {
                    return Err(Error::InvalidValue("studio".into()));
                }
                let mut studio = match current.get("studio") {
                    Some(stored @ Value::Object(_)) => stored.clone(),
                    _ => serde_json::json!({}),
                };
                if let Some(texture) = surround.get("max_texture") {
                    if !texture.as_f64().is_some_and(|n| n.is_finite() && n > 0.0) {
                        return Err(Error::InvalidValue("studio.surround.max_texture".into()));
                    }
                    if !studio.get("surround").is_some_and(Value::is_object) {
                        studio["surround"] = serde_json::json!({});
                    }
                    studio["surround"]["max_texture"] = texture.clone();
                }
                if !registration.is_empty()
                    && !studio.get("registration").is_some_and(Value::is_object)
                {
                    studio["registration"] = serde_json::json!({});
                }
                for (field, val) in registration {
                    let valid = match field.as_str() {
                        "min_features" | "min_inliers" | "iterations" => {
                            val.as_u64().is_some_and(|n| n > 0 && n <= 100_000)
                        }
                        "min_inlier_ratio" => val.as_f64().is_some_and(|n| n > 0.0 && n <= 1.0),
                        _ => val
                            .as_f64()
                            .is_some_and(|n| n.is_finite() && n > 0.0 && n <= 100.0),
                    };
                    if !valid {
                        return Err(Error::InvalidValue(format!("studio.registration.{field}")));
                    }
                    studio["registration"][field] = val.clone();
                }
                next[key] = studio;
                continue;
            }
            if key == "camera" && !valid_camera(value) {
                return Err(Error::InvalidValue("camera".into()));
            }
            if key == "document_id" {
                let id = value
                    .as_str()
                    .ok_or_else(|| Error::InvalidValue("document_id".into()))?;
                if !id.is_empty() && !std::path::Path::new(id).is_absolute() {
                    return Err(Error::RelativePath);
                }
                next[key] = if id.is_empty() {
                    Value::Null
                } else {
                    value.clone()
                };
                continue;
            }
            if key == "default_shape"
                && !value
                    .as_str()
                    .is_some_and(|s| crate::domain::composition::Shape::parse(s).is_some())
            {
                return Err(Error::InvalidValue("default_shape".into()));
            }
            // 10D MC-28: JPEG, 4:4:4 and sRGB are fixed; the long edge and quality are settings.
            if key == "output_format" && !valid_output_format(value) {
                return Err(Error::InvalidValue("output_format".into()));
            }
            if key == "master_recipe" && !value.as_str().is_some_and(|s| !s.is_empty()) {
                return Err(Error::InvalidValue("master_recipe".into()));
            }
            if key == "integration" && !value.is_null() {
                let mut integration = value.clone();
                if let Some(secret) = integration.get("client_secret").and_then(Value::as_str)
                    && current
                        .pointer("/integration/client_secret")
                        .and_then(Value::as_str)
                        .is_some_and(|stored| {
                            let tail = stored
                                .chars()
                                .rev()
                                .take(4)
                                .collect::<Vec<_>>()
                                .into_iter()
                                .rev()
                                .collect::<String>();
                            secret == format!("••••{tail}")
                        })
                {
                    let previous = current
                        .pointer("/integration/client_secret")
                        .cloned()
                        .ok_or_else(|| Error::InvalidValue("client_secret".into()))?;
                    integration["client_secret"] = previous;
                }
                next[key] = integration;
            } else {
                next[key] = value.clone();
            }
        }
        Ok(next)
    }
}
/// §6 port rule: 1024–65535, not the FTP control port, not inside the FTP passive range (the
/// camera settings as stored; 10E defaults when absent).
fn valid_phone_port(port: u64, camera: Option<&Value>) -> bool {
    let defaults = crate::domain::camera::CameraSettings::default();
    let read = |key: &str, default: u16| {
        camera
            .and_then(|c| c.get(key))
            .and_then(Value::as_u64)
            .unwrap_or(u64::from(default))
    };
    let control = read("receiver_port", defaults.receiver_port);
    let start = read("passive_port_start", defaults.passive_port_start);
    let end = read("passive_port_end", defaults.passive_port_end);
    (1024..=65535).contains(&port) && port != control && !(start..=end).contains(&port)
}

fn valid_camera(value: &Value) -> bool {
    if !value.get("auto_take_back").is_none_or(Value::is_boolean) {
        return false;
    }
    let port = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_u64)
            .filter(|p| (1024..=65535).contains(p))
    };
    let (Some(control), Some(start), Some(end)) = (
        port("receiver_port"),
        port("passive_port_start"),
        port("passive_port_end"),
    ) else {
        return false;
    };
    start <= end && end - start + 1 >= 2 && !(start..=end).contains(&control)
}

/// `{"min_free_gb": 0..=100000, "retention_days_after_publish": 0..=3650}`, one or both
/// (10F §3, §4; 0 GB = no minimum; 0 days = cleared at the first clean-up after publish).
fn valid_storage(value: &Value) -> bool {
    let Some(fields) = value.as_object() else {
        return false;
    };
    !fields.is_empty()
        && fields.iter().all(|(field, v)| match field.as_str() {
            "min_free_gb" => v.as_u64().is_some_and(|gb| gb <= 100_000),
            "retention_days_after_publish" => v.as_u64().is_some_and(|days| days <= 3_650),
            _ => false,
        })
}

/// `{"long_edge": 512..=8192, "quality": 60..=100}`, both integers.
fn valid_output_format(value: &Value) -> bool {
    let in_range = |key: &str, range: std::ops::RangeInclusive<u64>| {
        value
            .get(key)
            .and_then(Value::as_u64)
            .is_some_and(|v| range.contains(&v))
    };
    value.is_object() && in_range("long_edge", 512..=8192) && in_range("quality", 60..=100)
}
