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
        true,
    ),
    c(
        "colour_editor",
        "hue degree; whole step",
        -100,
        359,
        0,
        ControlKind::EditorRanges,
        true,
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
                obj.len() == 4
                    && obj.get("hue").is_some_and(|v| int_in(v, 0, 359))
                    && obj.get("shift").is_some_and(|v| int_in(v, -180, 180))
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
pub(crate) fn canonical_sha256(value: Value) -> String {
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
            mask: None,
            warp: None,
        },
    )
}

/// A non-default Subject or Background value needs the one stored analysis mask.
pub fn needs_mask(recipe: &ResolvedRecipe) -> bool {
    [&recipe.subject, &recipe.background]
        .into_iter()
        .any(|layer| {
            CONTROLS.iter().any(|spec| {
                layer
                    .get(spec.id)
                    .is_some_and(|value| *value != default(spec))
            })
        })
}

// --- NE6: following and pinning (book 10M MC-ND9 §2–§4) ---

/// MC-ND9 §2's person and publish events (copy and undo/redo are rows of their own: the copy is
/// written by the copy's transaction, undo/redo restore a recorded state).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PinEvent {
    /// A slider, Copy to selected onto it, the look picker, a per-photo clean-up control.
    PersonWrites,
    BackToLook,
    /// The confirmation of a publish run whose frozen main or condition list holds the photo.
    Confirmation,
    /// Re-develop, explicit, per session or selection.
    Redevelop,
}

/// What an event does to one pin (and to the engine identity the photo was resolved with).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinChange {
    /// The stored revision (or identity) stays.
    Unchanged,
    /// Set to the current revision (or the current engine).
    Current,
}

/// What an event does to the photo's own layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverridesChange {
    /// The layer stays.
    Keep,
    /// The event's own value is written (the person's write; the look picker keeps the layer).
    Write,
    /// The layer is cleared.
    Clear,
}

/// One cell of MC-ND9 §2's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub state: PinState,
    /// `None` = unchanged.
    pub by_hand: Option<bool>,
    pub overrides: OverridesChange,
    pub baseline: PinChange,
    pub look: PinChange,
    pub session: PinChange,
    /// `Current` = the photo is re-resolved now, with the current engine (MC-ND11 §2: a
    /// resolve always runs on the current engine); `Unchanged` = no resolve.
    pub engine: PinChange,
}

/// MC-ND9 §2 (R-N1, R-N2; NE6 projection L11–L13): the new state, mark, layer and pins of a
/// photo in `state` when `event` happens. Total over the three states and four events.
pub fn next_pin_state(state: PinState, event: PinEvent) -> Transition {
    use OverridesChange::{Clear, Keep, Write};
    use PinChange::{Current as C, Unchanged as U};
    use PinState::{Following, LookPinned, Pinned};
    let t =
        |state, by_hand, overrides, [baseline, look, session, engine]: [PinChange; 4]| Transition {
            state,
            by_hand,
            overrides,
            baseline,
            look,
            session,
            engine,
        };
    match (state, event) {
        (Following, PinEvent::PersonWrites) => t(LookPinned, Some(true), Write, [C, C, C, C]),
        (LookPinned, PinEvent::PersonWrites) => t(LookPinned, Some(true), Write, [C, U, C, C]),
        (Pinned, PinEvent::PersonWrites) => t(Pinned, Some(true), Write, [U, U, U, C]),
        (Following, PinEvent::BackToLook) => t(Following, None, Keep, [U, U, U, U]),
        (LookPinned, PinEvent::BackToLook) => t(Following, Some(false), Clear, [C, C, C, C]),
        (Pinned, PinEvent::BackToLook) => t(Pinned, Some(false), Clear, [U, U, U, C]),
        (Following, PinEvent::Confirmation) => t(Pinned, None, Keep, [C, C, C, U]),
        (LookPinned, PinEvent::Confirmation) => t(Pinned, None, Keep, [C, U, C, U]),
        (Pinned, PinEvent::Confirmation) => t(Pinned, None, Keep, [U, U, U, U]),
        (Following, PinEvent::Redevelop) => t(Following, None, Keep, [C, C, C, C]),
        (LookPinned, PinEvent::Redevelop) => t(LookPinned, None, Keep, [C, C, C, C]),
        (Pinned, PinEvent::Redevelop) => t(Pinned, None, Keep, [C, C, C, C]),
    }
}

/// A new revision of one layer, or a new engine identity (MC-ND9 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerChange {
    Look,
    Baseline,
    Session,
    Engine,
}

/// MC-ND9 §3: whether a photo in `state` is re-resolved by `change`. A look revision reaches
/// `following` photos only; a baseline or session revision `following` and `look_pinned`; nothing
/// automatic reaches a `pinned` photo; an engine identity change reaches nobody (MC-ND11 §2).
pub fn reaches(state: PinState, change: LayerChange) -> bool {
    match change {
        LayerChange::Look => state == PinState::Following,
        LayerChange::Baseline | LayerChange::Session => state != PinState::Pinned,
        LayerChange::Engine => false,
    }
}

/// Who caused a change of a photo's recipe (MC-ND9 §4, R-N4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// A person's action on this photo (§2's rows person writes, Back to look, Re-develop,
    /// undo / redo).
    Person,
    /// A propagated revision, a first resolve, a confirmation.
    Automatic,
}

/// Which counters a change moves (MC-ND9 §4). `retouch` also moves the change sequence of the
/// photo's own session; the caller applies it only to a native photo (PC-2: a shadow recipe
/// moves `adjusted_gen` only).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bumps {
    pub adjusted: bool,
    pub retouch: bool,
}

/// MC-ND9 §4: a change of the resolved hash or the render key moves `adjusted_gen`; when, and
/// only when, a person caused it, `retouch_gen` and the session's `change_seq` too. A change that
/// leaves both unchanged moves nothing.
pub fn counters_for(origin: Origin, hash_changed: bool) -> Bumps {
    Bumps {
        adjusted: hash_changed,
        retouch: hash_changed && origin == Origin::Person,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use OverridesChange::{Clear, Keep, Write};
    use PinChange::{Current as C, Unchanged as U};
    use PinState::{Following, LookPinned, Pinned};

    /// MC-ND9 §2, one row per cell (NE6·C2 unit half): the state, mark, layer, then
    /// baseline, look, session, engine.
    #[test]
    fn mc_nd9_next_pin_state_every_cell() {
        let cells = [
            (
                Following,
                PinEvent::PersonWrites,
                LookPinned,
                Some(true),
                Write,
                [C, C, C, C],
            ),
            (
                LookPinned,
                PinEvent::PersonWrites,
                LookPinned,
                Some(true),
                Write,
                [C, U, C, C],
            ),
            (
                Pinned,
                PinEvent::PersonWrites,
                Pinned,
                Some(true),
                Write,
                [U, U, U, C],
            ),
            (
                Following,
                PinEvent::BackToLook,
                Following,
                None,
                Keep,
                [U, U, U, U],
            ),
            (
                LookPinned,
                PinEvent::BackToLook,
                Following,
                Some(false),
                Clear,
                [C, C, C, C],
            ),
            (
                Pinned,
                PinEvent::BackToLook,
                Pinned,
                Some(false),
                Clear,
                [U, U, U, C],
            ),
            (
                Following,
                PinEvent::Confirmation,
                Pinned,
                None,
                Keep,
                [C, C, C, U],
            ),
            (
                LookPinned,
                PinEvent::Confirmation,
                Pinned,
                None,
                Keep,
                [C, U, C, U],
            ),
            (
                Pinned,
                PinEvent::Confirmation,
                Pinned,
                None,
                Keep,
                [U, U, U, U],
            ),
            (
                Following,
                PinEvent::Redevelop,
                Following,
                None,
                Keep,
                [C, C, C, C],
            ),
            (
                LookPinned,
                PinEvent::Redevelop,
                LookPinned,
                None,
                Keep,
                [C, C, C, C],
            ),
            (
                Pinned,
                PinEvent::Redevelop,
                Pinned,
                None,
                Keep,
                [C, C, C, C],
            ),
        ];
        for (from, event, state, by_hand, overrides, [baseline, look, session, engine]) in cells {
            assert_eq!(
                next_pin_state(from, event),
                Transition {
                    state,
                    by_hand,
                    overrides,
                    baseline,
                    look,
                    session,
                    engine
                },
                "{from:?} × {event:?}"
            );
        }
    }

    /// MC-ND9 §3: every state × every change.
    #[test]
    fn mc_nd9_reaches_every_state_and_change() {
        let rows = [
            (Following, [true, true, true, false]),
            (LookPinned, [false, true, true, false]),
            (Pinned, [false, false, false, false]),
        ];
        let changes = [
            LayerChange::Look,
            LayerChange::Baseline,
            LayerChange::Session,
            LayerChange::Engine,
        ];
        for (state, expected) in rows {
            for (change, want) in changes.into_iter().zip(expected) {
                assert_eq!(reaches(state, change), want, "{state:?} × {change:?}");
            }
        }
    }

    /// MC-ND9 §4: both origins × changed or not.
    #[test]
    fn mc_nd9_counters_for_each_origin() {
        let rows = [
            (Origin::Person, true, true, true),
            (Origin::Person, false, false, false),
            (Origin::Automatic, true, true, false),
            (Origin::Automatic, false, false, false),
        ];
        for (origin, changed, adjusted, retouch) in rows {
            assert_eq!(
                counters_for(origin, changed),
                Bumps { adjusted, retouch },
                "{origin:?}, changed {changed}"
            );
        }
    }
}
