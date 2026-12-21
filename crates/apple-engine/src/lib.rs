//! The Apple adapter of book `10K` NS1: `AppleEngine` ([`DevelopEngine`]) and `AppleAnalysis`
//! ([`Analysis`]) on Core Image's RAW filter and Vision. Every Core Image, Vision and Metal call
//! of the app lives in this crate (H7); the adapter returns pixels and never writes a product
//! file (PC-6).
//!
//! # What `DEVELOP_ENGINE_VERSION` 2 fixes (book `10M` MC-ND11 §1)
//!
//! **Every RAW filter** (develop and analysis rendition) is set explicitly to:
//! - decoder `RAW_DECODER` = `"8"`; lens correction on; draft mode off; gamut mapping on and
//!   highlight recovery on (the filter's own defaults, written explicitly);
//! - the scene-linear tone settings (NE3 projection L1): `boostAmount = 0`,
//!   `boostShadowAmount = 0`, `localToneMapAmount = 0`, `contrastAmount = 0`,
//!   `extendedDynamicRangeAmount = 0`;
//! - `scaleFactor` = the purpose's one geometry: preview, interactive and analysis renditions
//!   are the whole image at `2560 / long edge`; outputs the whole image at 1, never in bands;
//! - the detail amounts (`luminanceNoiseReductionAmount`, `colorNoiseReductionAmount`,
//!   `detailAmount`, `moireReductionAmount`) from the recipe, by the table in [`params`];
//!   RAW sharpness is fixed at 0 because the luminance unsharp pass lives in `finish`;
//!   `exposure` from the recipe; `neutralTemperature` / `neutralTint` only when the
//!   recipe holds them (absent = as shot).
//!
//! `baselineExposure` and `shadowBias` are the decoder's per-camera calibration values and are
//! left as the pinned decoder reports them for the camera (they move only with `raw_decoder` or
//! `os_build`, both in the identity).
//!
//! **The camera baseline's matrix** runs in linear light on the RAW filter's linear-space hook
//! (IP9: in the lens-corrected frame) as `CIColorMatrix` with `out_i = Σ_j m[i][j] · in_j`, alpha
//! kept, no bias; `baseline: null` hangs nothing on the hook. The baseline's tone curve is
//! first in `finish`; an optional baseline LUT remains unimplemented in this build.
//!
//! **The linear frame** is half-float RGBA in extended linear sRGB, the one `CIContext`'s
//! working colour space (working format `RGBAh`). `finish` builds the adjustment stack as one
//! Core Image graph on the shared context and renders it once (NE7 projection L1, PC-7 settled
//! as runtime-compiled Metal kernels, [`kernels`]): the frame is encoded to sRGB values, then
//! the baseline tone curve, contrast, brightness, highlights, shadows, levels, curves, three-way
//! colour balance, the colour editor and saturation run as colour kernels in that order
//! ([`tonal`]). Global comes first; Subject and Background follow through the bilinearly
//! sampled stored mask and its complement; then the luminance unsharp step and the ten-term
//! matched transform. Each kernel is compiled from its own Metal string, once, with the
//! context; a failed compilation is `EngineUnavailable`, without a fallback. The output is sRGB:
//! 8-bit for a preview, 16-bit for an output.
//!
//! **The analysis rendition's fixed neutral settings** (MC-ND12 §1): the RAW filter settings
//! above with exposure 0, as-shot white balance, every detail amount 0, no camera baseline, at
//! the preview geometry, encoded as sRGB RGBA8.
//!
//! **The Subject mask**: `VNGenerateForegroundInstanceMaskRequest` revision 1 on the rendition,
//! all instances, scaled to the rendition's size; float → 8-bit by `round(clamp(v, 0, 1) · 255)`
//! (soft, NE3 projection L8); nothing found → every value 0.

#[cfg(target_os = "macos")]
pub mod kernels;
pub mod params;
#[cfg(target_os = "macos")]
pub mod tonal;

#[cfg(target_os = "macos")]
mod context;
#[cfg(target_os = "macos")]
pub mod info;
#[cfg(target_os = "macos")]
pub mod raw;
#[cfg(target_os = "macos")]
pub mod vision;
#[cfg(target_os = "macos")]
mod warp;

pub use params::RAW_DECODER;
use psm_core::{
    Error, Result,
    domain::develop::{
        AnalysisRendition, DevelopRequest, EngineIdentity, FinishRequest, Finished, LinearFrame,
        Mask, RawInfo,
    },
    mechanisms::develop::engine_identity_canonical,
    ports::develop::{Analysis, DevelopEngine},
};
use std::path::Path;

/// Bumped by any change to a kernel, filter chain, stage order, interpolation, the neutral
/// settings or a clean-up method (MC-ND11 §1).
pub const DEVELOP_ENGINE_VERSION: u32 = 4;
/// The Vision request and its revision, set explicitly (MC-ND11 §1).
pub const VISION_REQUEST: &str = "VNGenerateForegroundInstanceMaskRequest@1";

/// The macOS build string (`sysctl kern.osversion`, the value `sw_vers -buildVersion` prints).
#[cfg(target_os = "macos")]
fn os_build() -> Result<String> {
    use std::sync::OnceLock;
    static BUILD: OnceLock<Option<String>> = OnceLock::new();
    BUILD
        .get_or_init(|| {
            let name = c"kern.osversion";
            let mut buffer = [0u8; 256];
            let mut length = buffer.len();
            // SAFETY: `buffer` holds `length` writable bytes; sysctl writes at most that many.
            let status = unsafe {
                libc::sysctlbyname(
                    name.as_ptr(),
                    buffer.as_mut_ptr().cast(),
                    &mut length,
                    std::ptr::null_mut(),
                    0,
                )
            };
            (status == 0).then(|| {
                let end = buffer[..length.min(buffer.len())]
                    .iter()
                    .position(|byte| *byte == 0)
                    .unwrap_or(length);
                String::from_utf8_lossy(&buffer[..end]).trim().to_owned()
            })
        })
        .clone()
        .filter(|build| !build.is_empty())
        .ok_or(Error::EngineUnavailable)
}

/// Core Image's RAW engine behind the develop port. Creating it touches no framework (NE3
/// projection L11): the context is made at `warm_up` or the first render.
#[derive(Debug, Default)]
pub struct AppleEngine {
    _private: (),
}

/// Vision behind the analysis port.
#[derive(Debug, Default)]
pub struct AppleAnalysis {
    _private: (),
}

impl AppleEngine {
    /// `Error::EngineUnavailable` on a platform without Apple's frameworks.
    pub fn new() -> Result<Self> {
        if cfg!(target_os = "macos") {
            Ok(Self { _private: () })
        } else {
            Err(Error::EngineUnavailable)
        }
    }
}

impl AppleAnalysis {
    pub fn new() -> Result<Self> {
        if cfg!(target_os = "macos") {
            Ok(Self { _private: () })
        } else {
            Err(Error::EngineUnavailable)
        }
    }
}

#[cfg(target_os = "macos")]
impl DevelopEngine for AppleEngine {
    fn identity(&self) -> Result<EngineIdentity> {
        Ok(engine_identity_canonical(
            DEVELOP_ENGINE_VERSION,
            RAW_DECODER,
            VISION_REQUEST,
            &os_build()?,
        ))
    }

    /// Opens Core Image, the RAW engine and Vision's model once (about 5 s on the first launch,
    /// evidence §R0, IP7), so the first photo does not pay for it.
    fn warm_up(&self) -> Result<()> {
        objc2::rc::autoreleasepool(|_| {
            context::shared()?;
            // SAFETY: a class method that loads the RAW engine's camera list.
            let _ = unsafe { objc2_core_image::CIRAWFilter::supportedCameraModels() };
            let grey = AnalysisRendition {
                width: 64,
                height: 64,
                pixels: [128, 128, 128, 255].repeat(64 * 64),
            };
            vision::subject_mask(&grey).map(|_| ())
        })
    }

    fn raw_info(&self, raw: &Path) -> Result<RawInfo> {
        info::raw_info(raw)
    }

    fn develop(&self, request: &DevelopRequest) -> Result<LinearFrame> {
        raw::develop(request)
    }

    fn finish(&self, frame: LinearFrame, request: &FinishRequest) -> Result<Finished> {
        raw::finish(frame, request)
    }
}

#[cfg(target_os = "macos")]
impl Analysis for AppleAnalysis {
    fn rendition(&self, raw: &Path) -> Result<AnalysisRendition> {
        vision::rendition(raw)
    }

    fn subject_mask(&self, rendition: &AnalysisRendition) -> Result<Mask> {
        vision::subject_mask(rendition)
    }
}

#[cfg(not(target_os = "macos"))]
impl DevelopEngine for AppleEngine {
    fn identity(&self) -> Result<EngineIdentity> {
        Err(Error::EngineUnavailable)
    }
    fn warm_up(&self) -> Result<()> {
        Err(Error::EngineUnavailable)
    }
    fn raw_info(&self, _: &Path) -> Result<RawInfo> {
        Err(Error::EngineUnavailable)
    }
    fn develop(&self, _: &DevelopRequest) -> Result<LinearFrame> {
        Err(Error::EngineUnavailable)
    }
    fn finish(&self, _: LinearFrame, _: &FinishRequest) -> Result<Finished> {
        Err(Error::EngineUnavailable)
    }
}

#[cfg(not(target_os = "macos"))]
impl Analysis for AppleAnalysis {
    fn rendition(&self, _: &Path) -> Result<AnalysisRendition> {
        Err(Error::EngineUnavailable)
    }
    fn subject_mask(&self, _: &AnalysisRendition) -> Result<Mask> {
        Err(Error::EngineUnavailable)
    }
}
