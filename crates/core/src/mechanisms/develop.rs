use crate::{Error, Result, domain::develop::*};
use serde_json::{Number, Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const fn c(
    id: &'static str,
    unit: &'static str,
    min: i64,
    max: i64,
    default: i64,
    kind: ControlKind,
    tonal: bool,
) -> ControlSpec {
    ControlSpec {
        id,
        unit,
        min,
        max,
        default: match kind {
            ControlKind::Integer => ControlDefault::Integer(default),
            ControlKind::OptionalInteger => ControlDefault::Null,
            ControlKind::Curve | ControlKind::EditorRanges => ControlDefault::EmptyList,
            ControlKind::Wheel => ControlDefault::ZeroWheel,
        },
        kind,
        tonal,
    }
}

/// Schema 1 control registry. Complex values have one entry and replace as a whole.
pub const CONTROLS: &[ControlSpec] = &[
    c(
        "exposure",
        "1/100 EV",
        -500,
        500,
        0,
        ControlKind::Integer,
        true,
    ),
    c(
        "temperature",
        "K",
        2000,
        15000,
        0,
        ControlKind::OptionalInteger,
        true,
    ),
    c(
        "tint",
        "1/10",
        -1500,
        1500,
        0,
        ControlKind::OptionalInteger,
        true,
    ),
    c("contrast", "step", -100, 100, 0, ControlKind::Integer, true),
    c(
        "brightness",
        "step",
        -100,
        100,
        0,
        ControlKind::Integer,
        true,
    ),
    c(
        "highlights",
        "step",
        -100,
        100,
        0,
        ControlKind::Integer,
        true,
    ),
    c("shadows", "step", -100, 100, 0, ControlKind::Integer, true),
    c("black", "step", -100, 100, 0, ControlKind::Integer, true),
    c("white", "step", -100, 100, 0, ControlKind::Integer, true),
    c(
        "saturation",
        "step",
        -100,
        100,
        0,
        ControlKind::Integer,
        true,
    ),
    c(
        "vibrance",
        "step",
        -100,
        100,
        0,
        ControlKind::Integer,
        false,
    ),
    c(
        "curve_rgb",
        "0..1000 point",
        0,
        1000,
        0,
        ControlKind::Curve,
        true,
    ),
    c(
        "curve_r",
        "0..1000 point",
        0,
        1000,
        0,
        ControlKind::Curve,
        true,
    ),
    c(
        "curve_g",
        "0..1000 point",
        0,
        1000,
        0,
        ControlKind::Curve,
        true,
    ),
    c(
        "curve_b",
        "0..1000 point",
        0,
        1000,
        0,
        ControlKind::Curve,
        true,
    ),
    c(
        "curve_luma",
        "0..1000 point",
        0,
        1000,
        0,
        ControlKind::Curve,
        true,
    ),
    c(
        "colour_balance",
        "whole step",
        -100,
        100,
        0,
        ControlKind::Wheel,
        false,
    ),
    c(
        "colour_editor",
        "hue degree; whole step",
        -100,
        359,
        0,
        ControlKind::EditorRanges,
        false,
    ),
    c(
        "sharpening_amount",
        "step",
        0,
        1000,
        0,
        ControlKind::Integer,
        false,
    ),
    c(
        "sharpening_radius",
        "1/100 px",
        10,
        500,
        100,
        ControlKind::Integer,
        false,
    ),
    c(
        "sharpening_threshold",
        "1/10",
        0,
        100,
        0,
        ControlKind::Integer,
        false,
    ),
    c("noise_luma", "step", 0, 100, 0, ControlKind::Integer, false),
    c(
        "noise_colour",
        "step",
        0,
        100,
        0,
        ControlKind::Integer,
        false,
    ),
    c(
        "noise_detail",
        "step",
        0,
        100,
        0,
        ControlKind::Integer,
        false,
    ),
    c("moire", "step", 0, 100, 0, ControlKind::Integer, false),
];

fn default(spec: &ControlSpec) -> Value {
    match spec.default {
        ControlDefault::Null => Value::Null,
        ControlDefault::EmptyList => json!([]),
        ControlDefault::ZeroWheel => {
            json!({"shadows":[0,0,0], "midtones":[0,0,0], "highlights":[0,0,0]})
        }
        ControlDefault::Integer(value) => json!(value),
    }
}

fn int_in(value: &Value, min: i64, max: i64) -> bool {
    value.as_i64().is_some_and(|n| (min..=max).contains(&n))
}

fn valid(spec: &ControlSpec, value: &Value) -> bool {
    match spec.kind {
        ControlKind::Integer => int_in(value, spec.min, spec.max),
        ControlKind::OptionalInteger => value.is_null() || int_in(value, spec.min, spec.max),
        ControlKind::Curve => {
            let Some(points) = value.as_array() else {
                return false;
            };
            if points.len() > 5 {
                return false;
            }
            let mut last_x = None;
            for point in points {
                let (Some(x), Some(y), Some(obj)) =
                    (point.get("x"), point.get("y"), point.as_object())
                else {
                    return false;
                };
                if obj.len() != 2 || !int_in(x, 0, 1000) || !int_in(y, 0, 1000) {
                    return false;
                }
                let x = x.as_i64().unwrap();
                if last_x.is_some_and(|old| x <= old) {
                    return false;
                }
                last_x = Some(x);
            }
            true
        }
        ControlKind::Wheel => {
            let Some(obj) = value.as_object() else {
                return false;
            };
            obj.len() == 3
                && ["shadows", "midtones", "highlights"].iter().all(|key| {
                    obj.get(*key)
                        .and_then(Value::as_array)
                        .is_some_and(|a| a.len() == 3 && a.iter().all(|v| int_in(v, -100, 100)))
                })
        }
        ControlKind::EditorRanges => value.as_array().is_some_and(|ranges| {
            ranges.iter().all(|range| {
                let Some(obj) = range.as_object() else {
                    return false;
                };
                obj.len() == 3
                    && obj.get("hue").is_some_and(|v| int_in(v, 0, 359))
                    && obj.get("saturation").is_some_and(|v| int_in(v, -100, 100))
                    && obj.get("lightness").is_some_and(|v| int_in(v, -100, 100))
            })
        }),
    }
}

pub fn validate_layer(layer: &Layer, tonal_only: bool) -> Result<()> {
    for (id, value) in layer {
        let Some(spec) = CONTROLS.iter().find(|c| c.id == id) else {
            return Err(Error::ControlOutOfRange(id.clone()));
        };
        if (tonal_only && !spec.tonal) || !valid(spec, value) {
            return Err(Error::ControlOutOfRange(id.clone()));
        }
    }
    Ok(())
}

pub fn validate_layers(layers: &RecipeLayers) -> Result<()> {
    validate_layer(&layers.global, false)?;
    validate_layer(&layers.subject, true)?;
    validate_layer(&layers.background, true)
}

/// Returns all registered controls, including defaults; the last holding layer wins.
pub fn merge(look: &Layer, session: &Layer, photo: &Layer, tonal_only: bool) -> Layer {
    CONTROLS
        .iter()
        .filter(|s| !tonal_only || s.tonal)
        .map(|spec| {
            let value = photo
                .get(spec.id)
                .or_else(|| session.get(spec.id))
                .or_else(|| look.get(spec.id))
                .cloned()
                .unwrap_or_else(|| default(spec));
            (spec.id.to_owned(), value)
        })
        .collect()
}

pub fn resolve(
    camera_key: &str,
    baseline: Option<&CameraBaseline>,
    [look, session, photo]: [&RecipeLayers; 3],
    matched: Option<Vec<f64>>,
    engine: Value,
    analysis_key: String,
) -> ResolvedRecipe {
    let baseline = baseline
        .filter(|b| camera_key != "UNKNOWN" && b.camera_key == camera_key)
        .map(|b| ResolvedBaseline {
            matrix: b.calibration.matrix,
            lut_digest: b.calibration.lut_digest.clone(),
            tone_curve: b.tone_curve.clone(),
        });
    ResolvedRecipe {
        schema: RECIPE_SCHEMA,
        camera_key: camera_key.to_owned(),
        baseline,
        develop: merge(&look.global, &session.global, &photo.global, false),
        subject: merge(&look.subject, &session.subject, &photo.subject, true),
        background: merge(
            &look.background,
            &session.background,
            &photo.background,
            true,
        ),
        matched,
        lens_correction: true,
        engine,
        analysis_key,
    }
}

fn canonical_value(value: Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(canonical_value).collect()),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(k, v)| (k, canonical_value(v)))
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        Value::Number(n) if n.as_f64() == Some(0.0) => Value::Number(Number::from(0)),
        other => other,
    }
}

pub fn canonical_bytes(recipe: &ResolvedRecipe) -> Result<Vec<u8>> {
    if recipe
        .baseline
        .as_ref()
        .is_some_and(|b| b.matrix.iter().flatten().any(|v| !v.is_finite()))
        || recipe
            .matched
            .as_ref()
            .is_some_and(|m| m.iter().any(|v| !v.is_finite()))
    {
        return Err(Error::InvalidData("non-finite recipe number".into()));
    }
    let value = serde_json::to_value(recipe).map_err(|e| Error::InvalidData(e.to_string()))?;
    serde_json::to_vec(&canonical_value(value)).map_err(|e| Error::InvalidData(e.to_string()))
}

pub fn resolved_hash(recipe: &ResolvedRecipe) -> Result<String> {
    Ok(Sha256::digest(canonical_bytes(recipe)?)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub fn hash12(hash: &str) -> &str {
    &hash[..12]
}

pub fn camera_key(make: Option<&str>, model: Option<&str>) -> String {
    fn normalise(s: &str) -> String {
        s.trim_end_matches('\0')
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_uppercase()
    }
    match (make.map(normalise), model.map(normalise)) {
        (Some(make), Some(model)) if !make.is_empty() && !model.is_empty() => {
            format!("{make}|{model}")
        }
        _ => "UNKNOWN".into(),
    }
}

// --- NE2: render key, analysis key, engine identity (book 10M MC-ND10 §1, MC-ND12 §2, MC-ND11 §1) ---

/// Lowercase hex SHA-256 of a value's canonical JSON (NE1's canonical rules).
fn canonical_sha256(value: Value) -> String {
    let bytes = serde_json::to_vec(&canonical_value(value)).expect("a JSON value serializes");
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// MC-ND10 §1: SHA-256 of the canonical `{resolved_hash, cleanup, purpose}`; `cleanup` is the
/// effective clean-up result hash or `"off"`, `purpose` is `preview` or `output`.
pub fn render_key(resolved_hash: &str, cleanup: &str, purpose: RenderPurpose) -> String {
    canonical_sha256(json!({
        "resolved_hash": resolved_hash,
        "cleanup": cleanup,
        "purpose": purpose,
    }))
}

/// The render key of a render spec (the one place the lane and its callers compute it).
pub fn spec_render_key(spec: &RenderSpec) -> Result<String> {
    Ok(render_key(
        &resolved_hash(&spec.recipe)?,
        &spec.studio_cleanup,
        spec.purpose,
    ))
}

/// MC-ND12 §2: SHA-256 of the canonical `{raw_hash, adapter (DEVELOP_ENGINE_VERSION),
/// raw_decoder, lens_correction: true, size: [w, h], vision}`. The engine identity's `os_build`,
/// tonal values, the perspective and the baseline are not in it.
pub fn analysis_key(raw_hash: &str, identity: &EngineIdentity, size: [u32; 2]) -> String {
    canonical_sha256(json!({
        "raw_hash": raw_hash,
        "adapter": identity.get("adapter"),
        "raw_decoder": identity.get("raw_decoder"),
        "lens_correction": true,
        "size": size,
        "vision": identity.get("vision"),
    }))
}

/// MC-ND11 §1: the canonical `{adapter, raw_decoder, vision, os_build}` (keys sorted).
pub fn engine_identity_canonical(
    adapter: u32,
    raw_decoder: &str,
    vision: &str,
    os_build: &str,
) -> EngineIdentity {
    canonical_value(json!({
        "adapter": adapter,
        "raw_decoder": raw_decoder,
        "vision": vision,
        "os_build": os_build,
    }))
}

/// The engine's two requests, built from the spec alone (so equal render keys give equal
/// requests, MC-ND11 invariant). The RAW's location is carried; no photo id is.
pub fn engine_requests(spec: &RenderSpec) -> (DevelopRequest, FinishRequest) {
    (
        DevelopRequest {
            raw: spec.raw.clone(),
            recipe: spec.recipe.clone(),
            purpose: spec.purpose,
        },
        FinishRequest {
            recipe: spec.recipe.clone(),
            studio_cleanup: spec.studio_cleanup.clone(),
            purpose: spec.purpose,
        },
    )
}
