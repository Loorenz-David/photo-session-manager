//! Recipe units → the RAW filter's values (book `10M` MC-ND8 §2, MC-ND11 §1, §3). Pure: no
//! framework call, so every mapping here is tested on every machine (master plan native §7.4
//! class A).
//!
//! **Detail controls → the RAW filter's amounts** (NE3 projection L13; the scale is the
//! adapter's, part of `DEVELOP_ENGINE_VERSION`; monotonic, 0 = off, always set explicitly):
//!
//! | Recipe control | Recipe range | RAW filter property | Value |
//! |---|---|---|---|
//! | `noise_luma` | 0…100 | `luminanceNoiseReductionAmount` | control / 100 (0…1) |
//! | `noise_colour` | 0…100 | `colorNoiseReductionAmount` | control / 100 (0…1) |
//! | `noise_detail` | 0…100 | `detailAmount` | control / 100 (0…1) |
//! | `moire` | 0…100 | `moireReductionAmount` | control / 100 (0…1) |
//! | `sharpening_amount` | 0…1000 | `sharpnessAmount` | control / 1000 (0…1) |
//!
//! `sharpening_radius` and `sharpening_threshold` belong to the adjustment stack (NE7) and are
//! ignored here. Exposure is 1/100 EV, temperature K and tint 1/10 (MC-ND8 §2).

use psm_core::domain::develop::{PREVIEW_LONG_EDGE, RawInfo, RenderPurpose, ResolvedRecipe};

/// The RAW decoder set on every filter (MC-ND11 §1; IP4: 7 and 8 differ). The identity reports
/// this same constant; `recipe.engine` only feeds the recipe's hash (NE3 projection L12).
pub const RAW_DECODER: &str = "8";

/// The scene-linear tone settings set explicitly on every RAW filter (NE3 projection L1; part
/// of `DEVELOP_ENGINE_VERSION`): no tone boost, no shadow boost, no local tone mapping, no
/// contrast, no extended dynamic range. Tone comes from the baseline's curve and the look (NE7).
pub const NEUTRAL_BOOST: f32 = 0.0;
pub const NEUTRAL_BOOST_SHADOW: f32 = 0.0;
pub const NEUTRAL_LOCAL_TONE_MAP: f32 = 0.0;
pub const NEUTRAL_CONTRAST: f32 = 0.0;
pub const NEUTRAL_EXTENDED_DYNAMIC_RANGE: f32 = 0.0;
/// Gamut mapping and highlight recovery: set explicitly to the RAW filter's own default (on).
pub const GAMUT_MAPPING: bool = true;
pub const HIGHLIGHT_RECOVERY: bool = true;

/// Every value the RAW stage sets on a `CIRAWFilter` (NE3 projection L16: field types are the
/// adapter's; "as shot" is `None`).
#[derive(Debug, Clone, PartialEq)]
pub struct RawStageParams {
    pub decoder: &'static str,
    pub lens_correction: bool,
    pub draft: bool,
    /// `scaleFactor`: the purpose's one geometry (MC-ND11 §3).
    pub scale: f32,
    /// The rendered size of that geometry.
    pub size: (u32, u32),
    pub exposure_ev: f32,
    /// Kelvin; `None` = as shot (no neutral value is set on the filter).
    pub temperature: Option<f32>,
    /// The RAW filter's tint units; `None` = as shot.
    pub tint: Option<f32>,
    pub luminance_noise_reduction: f32,
    pub colour_noise_reduction: f32,
    pub detail: f32,
    pub moire_reduction: f32,
    pub sharpness: f32,
    pub boost: f32,
    pub boost_shadow: f32,
    pub local_tone_map: f32,
    pub contrast: f32,
    pub extended_dynamic_range: f32,
    pub gamut_mapping: bool,
    pub highlight_recovery: bool,
}

fn int(recipe: &ResolvedRecipe, control: &str) -> Option<i64> {
    recipe.develop.get(control).and_then(|value| value.as_i64())
}

fn amount(recipe: &ResolvedRecipe, control: &str, full: f32) -> f32 {
    int(recipe, control).unwrap_or(0) as f32 / full
}

/// MC-ND11 §3: preview (and interactive, and the analysis rendition) = the whole image at
/// `PREVIEW_LONG_EDGE / long edge`; output = the whole image at full size.
pub fn scale_for(geometry: RenderPurpose, native_size: (u32, u32)) -> f32 {
    match geometry {
        RenderPurpose::Output => 1.0,
        RenderPurpose::Preview => {
            PREVIEW_LONG_EDGE as f32 / native_size.0.max(native_size.1).max(1) as f32
        }
    }
}

/// The preview's size: long edge `PREVIEW_LONG_EDGE`, short edge rounded half up
/// (9504 × 6336 → 2560 × 1707, IP5).
pub fn preview_size(native_size: (u32, u32)) -> (u32, u32) {
    let long = u64::from(native_size.0.max(native_size.1).max(1));
    let side =
        |side: u32| ((u64::from(side) * u64::from(PREVIEW_LONG_EDGE) + long / 2) / long) as u32;
    (side(native_size.0), side(native_size.1))
}

fn size_for(geometry: RenderPurpose, native_size: (u32, u32)) -> (u32, u32) {
    match geometry {
        RenderPurpose::Output => native_size,
        RenderPurpose::Preview => preview_size(native_size),
    }
}

/// The RAW stage of a develop (book `10K` MC-ND2 step 1): the recipe's `develop` layer in the
/// RAW filter's units, at the geometry's scale of the RAW's oriented native size.
pub fn raw_stage(
    recipe: &ResolvedRecipe,
    info: &RawInfo,
    geometry: RenderPurpose,
) -> RawStageParams {
    let native = (info.width, info.height);
    RawStageParams {
        exposure_ev: int(recipe, "exposure").unwrap_or(0) as f32 / 100.0,
        temperature: int(recipe, "temperature").map(|kelvin| kelvin as f32),
        tint: int(recipe, "tint").map(|tenths| tenths as f32 / 10.0),
        luminance_noise_reduction: amount(recipe, "noise_luma", 100.0),
        colour_noise_reduction: amount(recipe, "noise_colour", 100.0),
        detail: amount(recipe, "noise_detail", 100.0),
        moire_reduction: amount(recipe, "moire", 100.0),
        sharpness: amount(recipe, "sharpening_amount", 1000.0),
        ..neutral(native, geometry)
    }
}

/// The analysis rendition's RAW stage (MC-ND12 §1): the pinned decoder, lens correction on,
/// as-shot white balance, exposure 0 and the adapter's fixed neutral settings (every detail
/// amount 0, the scene-linear tone settings above), at the preview geometry.
pub fn rendition_stage(info: &RawInfo) -> RawStageParams {
    neutral((info.width, info.height), RenderPurpose::Preview)
}

fn neutral(native: (u32, u32), geometry: RenderPurpose) -> RawStageParams {
    RawStageParams {
        decoder: RAW_DECODER,
        lens_correction: true,
        draft: false,
        scale: scale_for(geometry, native),
        size: size_for(geometry, native),
        exposure_ev: 0.0,
        temperature: None,
        tint: None,
        luminance_noise_reduction: 0.0,
        colour_noise_reduction: 0.0,
        detail: 0.0,
        moire_reduction: 0.0,
        sharpness: 0.0,
        boost: NEUTRAL_BOOST,
        boost_shadow: NEUTRAL_BOOST_SHADOW,
        local_tone_map: NEUTRAL_LOCAL_TONE_MAP,
        contrast: NEUTRAL_CONTRAST,
        extended_dynamic_range: NEUTRAL_EXTENDED_DYNAMIC_RANGE,
        gamut_mapping: GAMUT_MAPPING,
        highlight_recovery: HIGHLIGHT_RECOVERY,
    }
}
