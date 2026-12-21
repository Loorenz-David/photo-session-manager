use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    Error,
    domain::composition::{
        Allowance, Composition, CompositionKind, CompositionValues, Flip, Frame, Orientation,
        Perspective, Rect, Shape,
    },
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct RectDto {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
/// SC11 (book `10M` MC-SR13 §1): room beyond each side of the turned frame, fractions of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct AllowanceDto {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}
impl From<Allowance> for AllowanceDto {
    fn from(value: Allowance) -> Self {
        Self {
            left: value.left,
            right: value.right,
            top: value.top,
            bottom: value.bottom,
        }
    }
}
impl AllowanceDto {
    fn is_none(&self) -> bool {
        *self == Self::default()
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FrameDto {
    #[specta(type = specta_typescript::Number)]
    pub w: i64,
    #[specta(type = specta_typescript::Number)]
    pub h: i64,
}
/// NE16 (book `10M` MC-ND13 §2): a native photo's four points (fractions of the source frame,
/// top-left, top-right, bottom-right, bottom-left) and its aspect fine tune.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct PerspectiveDto {
    pub points: [[f64; 2]; 4],
    pub aspect: f64,
}
impl From<Perspective> for PerspectiveDto {
    fn from(value: Perspective) -> Self {
        Self {
            points: value.points,
            aspect: value.aspect,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompositionValuesDto {
    pub kind: String,
    pub shape: String,
    pub orientation: String,
    pub quarter_turns: u8,
    pub flip: String,
    pub straighten: f64,
    pub rect: RectDto,
}
#[derive(Serialize, Deserialize, Type)]
pub struct CompositionApplyItemDto {
    pub photo_id: CommandId,
    pub values: CompositionValuesDto,
    /// FM1 (CR25): the frame `values` were made on (the photo's view frame); null or absent = today.
    pub made_on: Option<FrameDto>,
}
impl From<FrameDto> for Frame {
    fn from(dto: FrameDto) -> Self {
        Self { w: dto.w, h: dto.h }
    }
}
#[derive(Serialize, Type)]
pub struct ApplyRefusalDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    pub reason: String,
}
#[derive(Serialize, Type)]
pub struct ApplyResultDto {
    #[specta(type = Vec<specta_typescript::Number>)]
    pub applied: Vec<i64>,
    pub refused: Vec<ApplyRefusalDto>,
    /// IA4 (CR22): the session's revision read after the action.
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}
impl From<psm_integrations::instant::Answered<psm_integrations::instant::Applied>>
    for ApplyResultDto
{
    fn from(
        answered: psm_integrations::instant::Answered<psm_integrations::instant::Applied>,
    ) -> Self {
        Self {
            applied: answered.value.applied,
            refused: answered
                .value
                .refused
                .into_iter()
                .map(|r| ApplyRefusalDto {
                    photo_id: r.photo_id,
                    reason: r.reason,
                })
                .collect(),
            rev: answered.rev.unwrap_or_default(),
        }
    }
}
/// IA4 (CR22): a saved composition and the session's revision read after the save.
#[derive(Serialize, Type)]
pub struct CompositionAnswerDto {
    pub composition: CompositionDto,
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}
impl From<psm_integrations::instant::Answered<Composition>> for CompositionAnswerDto {
    fn from(answered: psm_integrations::instant::Answered<Composition>) -> Self {
        Self {
            composition: answered.value.into(),
            rev: answered.rev.unwrap_or_default(),
        }
    }
}
impl From<CompositionValues> for CompositionValuesDto {
    fn from(v: CompositionValues) -> Self {
        Self {
            kind: v.kind.as_str().into(),
            shape: v.shape.as_str().into(),
            orientation: v.orientation.as_str().into(),
            quarter_turns: v.quarter_turns,
            flip: v.flip.as_str().into(),
            straighten: v.straighten,
            rect: RectDto {
                x: v.rect.x,
                y: v.rect.y,
                w: v.rect.w,
                h: v.rect.h,
            },
        }
    }
}
impl TryFrom<CompositionValuesDto> for CompositionValues {
    type Error = Error;
    fn try_from(dto: CompositionValuesDto) -> Result<Self, Self::Error> {
        let parse = |value: &str| {
            serde_json::from_value::<serde_json::Value>(serde_json::Value::String(value.into()))
                .unwrap()
        };
        let kind: CompositionKind =
            serde_json::from_value(parse(&dto.kind)).map_err(|_| Error::CompositionInvalid {
                reason: "kind".into(),
            })?;
        let shape = Shape::parse(&dto.shape).ok_or_else(|| Error::CompositionInvalid {
            reason: "shape".into(),
        })?;
        let orientation: Orientation =
            serde_json::from_value(parse(&dto.orientation)).map_err(|_| {
                Error::CompositionInvalid {
                    reason: "orientation".into(),
                }
            })?;
        let flip: Flip =
            serde_json::from_value(parse(&dto.flip)).map_err(|_| Error::CompositionInvalid {
                reason: "flip".into(),
            })?;
        Ok(Self {
            kind,
            shape,
            orientation,
            quarter_turns: dto.quarter_turns,
            flip,
            straighten: dto.straighten,
            rect: Rect {
                x: dto.rect.x,
                y: dto.rect.y,
                w: dto.rect.w,
                h: dto.rect.h,
            },
        })
    }
}
#[derive(Serialize, Type)]
pub struct CompositionDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    pub kind: String,
    pub shape: String,
    pub orientation: String,
    pub quarter_turns: u8,
    pub flip: String,
    pub straighten: f64,
    pub rect: Option<RectDto>,
    /// SC11: the photo's current room beyond the turned frame; absent when it has none (read
    /// as zero), so the answer of a photo without room is unchanged.
    #[serde(default, skip_serializing_if = "AllowanceDto::is_none")]
    #[specta(optional)]
    pub allowance: AllowanceDto,
    /// NE16: the photo's perspective; absent when it has none. With one, `frame` is the
    /// perspective frame (MC-ND13 §4) and `rect` is measured in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perspective: Option<PerspectiveDto>,
    pub frame: Option<FrameDto>,
    /// Where the frame came from: `camera`, `preview` or `master`. Null until a frame exists (P58: the camera preview
    /// is composable only while the frame came from it).
    pub frame_source: Option<String>,
    pub origin: String,
    #[specta(type = specta_typescript::Number)]
    pub revision: i64,
    pub state: String,
    pub review_reason: Option<String>,
    #[specta(type = specta_typescript::Number)]
    pub updated_at: i64,
}
impl From<Composition> for CompositionDto {
    fn from(c: Composition) -> Self {
        Self {
            photo_id: c.photo_id,
            kind: c.kind.as_str().into(),
            shape: c.shape.as_str().into(),
            orientation: c.orientation.as_str().into(),
            quarter_turns: c.quarter_turns,
            flip: c.flip.as_str().into(),
            straighten: c.straighten,
            rect: c.rect.map(|r| RectDto {
                x: r.x,
                y: r.y,
                w: r.w,
                h: r.h,
            }),
            allowance: c.allowance.into(),
            perspective: c.perspective.clone().map(Into::into),
            frame: c.frame().map(|f| FrameDto { w: f.w, h: f.h }),
            frame_source: c.fingerprint.as_ref().map(|f| f.source.as_str().into()),
            origin: c.origin.as_str().into(),
            revision: c.revision,
            state: c.state.as_str().into(),
            review_reason: c.review_reason.map(|r| r.as_str().into()),
            updated_at: c.updated_at,
        }
    }
}
#[tauri::command]
#[specta::specta]
pub async fn composition_set(
    state: State<'_, AppState>,
    photo_id: CommandId,
    values: CompositionValuesDto,
    request_id: Option<String>,
    made_on: Option<FrameDto>,
) -> Result<CompositionAnswerDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::composition_set(
            &app,
            request_id,
            photo_id.0,
            values.try_into()?,
            made_on.map(Into::into),
        )
        .map(Into::into)
        .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}
#[tauri::command]
#[specta::specta]
pub async fn composition_reset(
    state: State<'_, AppState>,
    photo_id: CommandId,
    request_id: Option<String>,
) -> Result<CompositionAnswerDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::composition_reset(&app, request_id, photo_id.0)
            .map(Into::into)
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}

#[cfg(test)]
mod sc11_tests {
    use super::*;
    use psm_core::domain::composition::{Allowance, CompositionState, Origin};
    use serde_json::json;

    #[test]
    fn sc11_c6a_mac_composition_response_carries_current_allowance() {
        let composition = Composition {
            photo_id: 7,
            allowance: Allowance {
                left: 0.3,
                ..Allowance::default()
            },
            kind: CompositionKind::Normal,
            shape: Shape::Free,
            orientation: Orientation::Named,
            quarter_turns: 0,
            flip: Flip::None,
            straighten: 0.0,
            rect: Some(Rect {
                x: -0.2,
                y: 0.2,
                w: 0.5,
                h: 0.5,
            }),
            perspective: None,
            fingerprint: None,
            origin: Origin::User,
            revision: 1,
            state: CompositionState::Ok,
            review_reason: None,
            updated_at: 0,
        };
        let response = serde_json::to_value(CompositionDto::from(composition)).unwrap();
        assert_eq!(
            response["allowance"],
            json!({"left": 0.3, "right": 0.0, "top": 0.0, "bottom": 0.0})
        );
    }
}
#[tauri::command]
#[specta::specta]
pub async fn composition_apply(
    state: State<'_, AppState>,
    items: Vec<CompositionApplyItemDto>,
    request_id: Option<String>,
) -> Result<ApplyResultDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut refused = Vec::new();
        let mut valid: Vec<(i64, CompositionValues, Option<Frame>)> = Vec::new();
        for item in items {
            match item.values.try_into() {
                Ok(values) => valid.push((item.photo_id.0, values, item.made_on.map(Into::into))),
                Err(error) => refused.push(psm_integrations::instant::ApplyRefused {
                    photo_id: item.photo_id.0,
                    reason: psm_core::Error::to_string(&error),
                }),
            }
        }
        psm_integrations::instant::composition_apply(&app, request_id, valid, refused)
            .map(ApplyResultDto::from)
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}

/// QF4 (CR16): the answer of a framing saved on an exposure's quick picture: the held revision, or
/// the photo's once it arrived (QF4 (d)).
#[derive(Serialize, Type)]
pub struct ExposureCompositionDto {
    #[specta(type = specta_typescript::Number)]
    pub revision: i64,
    /// IA4 (CR22): the active session's revision read after the save.
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}
/// QF4, QF8 (CR16): the Mac's Compose on a waiting container saves to its exposure.
#[tauri::command]
#[specta::specta]
pub async fn exposure_composition_set(
    state: State<'_, AppState>,
    exposure_id: CommandId,
    revision: CommandId,
    values: CompositionValuesDto,
    request_id: Option<String>,
) -> Result<ExposureCompositionDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::exposure_composition_set(
            &app,
            request_id,
            exposure_id.0,
            revision.0,
            values.try_into()?,
        )
        .map(|answered| ExposureCompositionDto {
            revision: answered.value,
            rev: answered.rev.unwrap_or_default(),
        })
        .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}
/// QF4 (CR16): Reset on an exposure's quick picture.
#[tauri::command]
#[specta::specta]
pub async fn exposure_composition_reset(
    state: State<'_, AppState>,
    exposure_id: CommandId,
    revision: CommandId,
    request_id: Option<String>,
) -> Result<ExposureCompositionDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::exposure_composition_reset(
            &app,
            request_id,
            exposure_id.0,
            revision.0,
        )
        .map(|answered| ExposureCompositionDto {
            revision: answered.value,
            rev: answered.rev.unwrap_or_default(),
        })
        .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}

/// NE16 (book `10M` MC-ND13 §2, §7–§8): sets a native photo's four points (fractions of the source
/// frame, top-left, top-right, bottom-right, bottom-left) and fine tune at the composition's
/// `revision`. Refused with `perspective_invalid` for a point set §2 refuses; the answer is the
/// saved composition (revision + 1, one undo step).
#[tauri::command]
#[specta::specta]
pub async fn perspective_set(
    state: State<'_, AppState>,
    photo_id: CommandId,
    points: [[f64; 2]; 4],
    aspect: f64,
    revision: CommandId,
    request_id: Option<String>,
) -> Result<CompositionAnswerDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::perspective_set(
            &app, request_id, photo_id.0, points, aspect, revision.0,
        )
        .map(Into::into)
        .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}
/// NE16 (book `10M` MC-ND13 §7–§8): removes a photo's perspective at the composition's `revision`.
#[tauri::command]
#[specta::specta]
pub async fn perspective_clear(
    state: State<'_, AppState>,
    photo_id: CommandId,
    revision: CommandId,
    request_id: Option<String>,
) -> Result<CompositionAnswerDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::perspective_clear(&app, request_id, photo_id.0, revision.0)
            .map(Into::into)
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}
