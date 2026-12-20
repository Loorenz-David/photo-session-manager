//! The RAW stage (book `10K` MC-ND2 step 1, `10M` MC-ND11 §3): decode with the pinned decoder,
//! lens correction, exposure and white balance, the detail amounts, the camera baseline's matrix
//! in linear light, at the purpose's one geometry; and `finish`, which turns the linear frame
//! into the purpose's pixels through the NE7 adjustment stack.

use crate::context::{self, image_from_pixels, rect, render};
use crate::info;
use crate::params::{RawStageParams, raw_stage};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_core_foundation::CGRect;
use objc2_core_image::{
    CIFilter, CIImage, CIRAWFilter, CIVector, kCIFormatRGBA16, kCIFormatRGBAh, kCIInputImageKey,
};
use objc2_foundation::{NSObjectNSKeyValueCoding, NSString};
use psm_core::{
    Error, Result,
    domain::develop::{
        DevelopRequest, FinishRequest, Finished, FinishedPixels, LinearFrame, LinearPixels,
        RawInfo, RenderPurpose, ResolvedBaseline,
    },
};

/// The camera baseline's linear chain (MC-ND16 §A.4, NE3 projection L2, L4): a colour matrix
/// with `out_i = Σ_j m[i][j] · in_j` (row *i* = output channel *i*), alpha kept, no bias.
/// `None` without a baseline: the chain is empty. The tone curve and the LUT are not here (L14).
fn linear_chain(baseline: Option<&ResolvedBaseline>) -> Option<Retained<CIFilter>> {
    let baseline = baseline?;
    let m = baseline.matrix;
    // SAFETY: `CIColorMatrix` is a built-in filter; its vector inputs take `CIVector`s.
    unsafe {
        let filter = CIFilter::filterWithName(&NSString::from_str("CIColorMatrix"))?;
        let set = |key: &str, x: f64, y: f64, z: f64, w: f64| {
            let vector = CIVector::vectorWithX_Y_Z_W(x, y, z, w);
            filter.setValue_forKey(Some(&*vector as &AnyObject), &NSString::from_str(key));
        };
        set("inputRVector", m[0][0], m[0][1], m[0][2], 0.0);
        set("inputGVector", m[1][0], m[1][1], m[1][2], 0.0);
        set("inputBVector", m[2][0], m[2][1], m[2][2], 0.0);
        set("inputAVector", 0.0, 0.0, 0.0, 1.0);
        set("inputBiasVector", 0.0, 0.0, 0.0, 0.0);
        Some(filter)
    }
}

fn frame_image(frame: &LinearFrame) -> Result<Retained<CIImage>> {
    let shared = context::shared()?;
    let pixels = match &frame.pixels {
        LinearPixels::Rgba16Float(values) => values,
        LinearPixels::Rgba16Unorm(_) => {
            return Err(Error::InvalidData(
                "the Apple engine's linear frames are half float".into(),
            ));
        }
    };
    image_from_pixels(
        pixels,
        frame.width,
        frame.height,
        unsafe { kCIFormatRGBAh },
        &shared.linear,
    )
}

/// The whole image as a `size` rectangle at its origin. A fractional extent edge is filled from
/// its neighbour, never left transparent.
pub(crate) fn whole(image: &CIImage, size: (u32, u32)) -> (CGRect, Retained<CIImage>) {
    // SAFETY: plain image operations.
    unsafe {
        let extent = image.extent();
        let bounds = rect(
            extent.origin.x.round(),
            extent.origin.y.round(),
            size.0,
            size.1,
        );
        (
            bounds,
            image
                .imageByClampingToExtent()
                .imageByCroppingToRect(bounds),
        )
    }
}

/// Renders the whole of an image of `size` as the linear frame: half-float RGBA in extended
/// linear sRGB, the context's working space, so nothing is converted on the way.
fn linear_frame(image: &CIImage, size: (u32, u32)) -> Result<LinearFrame> {
    let shared = context::shared()?;
    let (bounds, image) = whole(image, size);
    let pixels = render::<u16>(
        &image,
        bounds,
        4,
        unsafe { kCIFormatRGBAh },
        Some(&shared.linear),
    )?;
    Ok(LinearFrame {
        width: size.0,
        height: size.1,
        pixels: LinearPixels::Rgba16Float(pixels),
        white_balance: (5500, 0),
    })
}

/// The seam of the baseline's matrix (NE3 projection L2): the same chain `develop` hangs on the
/// RAW filter's linear-space hook, applied to a frame in the frame's own units. Without a
/// baseline the chain is empty and the frame comes back unchanged.
pub fn apply_linear_chain(
    frame: &LinearFrame,
    baseline: Option<&ResolvedBaseline>,
) -> Result<LinearFrame> {
    let Some(filter) = linear_chain(baseline) else {
        return Ok(frame.clone());
    };
    autoreleasepool(|_| {
        let input = frame_image(frame)?;
        // SAFETY: the matrix filter's input image and output.
        let output = unsafe {
            filter.setValue_forKey(Some(&*input as &AnyObject), kCIInputImageKey);
            filter.outputImage()
        }
        .ok_or_else(|| Error::InvalidData("the linear chain gave no image".into()))?;
        let mut result = linear_frame(&output, (frame.width, frame.height))?;
        result.white_balance = frame.white_balance;
        Ok(result)
    })
}

/// Sets every value of the RAW stage on the filter (NE3 projection L1: every float property the
/// stage owns is set explicitly).
pub(crate) fn configure(filter: &CIRAWFilter, params: &RawStageParams) {
    // SAFETY: plain property writes on a live filter; the decoder was checked at `open`.
    unsafe {
        filter.setDecoderVersion(&NSString::from_str(params.decoder));
        filter.setLensCorrectionEnabled(params.lens_correction);
        filter.setDraftModeEnabled(params.draft);
        filter.setGamutMappingEnabled(params.gamut_mapping);
        filter.setHighlightRecoveryEnabled(params.highlight_recovery);
        filter.setScaleFactor(params.scale);
        filter.setExposure(params.exposure_ev);
        if let Some(temperature) = params.temperature {
            filter.setNeutralTemperature(temperature);
        }
        if let Some(tint) = params.tint {
            filter.setNeutralTint(tint);
        }
        filter.setLuminanceNoiseReductionAmount(params.luminance_noise_reduction);
        filter.setColorNoiseReductionAmount(params.colour_noise_reduction);
        filter.setDetailAmount(params.detail);
        filter.setMoireReductionAmount(params.moire_reduction);
        filter.setSharpnessAmount(params.sharpness);
        filter.setBoostAmount(params.boost);
        filter.setBoostShadowAmount(params.boost_shadow);
        filter.setLocalToneMapAmount(params.local_tone_map);
        filter.setContrastAmount(params.contrast);
        filter.setExtendedDynamicRangeAmount(params.extended_dynamic_range);
    }
}

/// The RAW filter's output for the stage, before any render.
pub(crate) fn stage_image(
    filter: &CIRAWFilter,
    params: &RawStageParams,
    baseline: Option<&ResolvedBaseline>,
) -> Result<Retained<CIImage>> {
    configure(filter, params);
    let chain = linear_chain(baseline);
    // SAFETY: the hook takes any filter with an input image (IP9: it runs in the lens-corrected
    // frame); `None` clears it.
    unsafe {
        filter.setLinearSpaceFilter(chain.as_deref());
        filter.outputImage()
    }
    .ok_or_else(|| Error::InvalidData("the RAW filter gave no image".into()))
}

/// The oriented native size and the rest of the RAW's facts the stage needs.
pub(crate) fn stage_info(filter: &CIRAWFilter) -> Result<RawInfo> {
    let (width, height) = info::oriented_size(filter)?;
    Ok(RawInfo {
        width,
        height,
        orientation: 1,
        make: None,
        model: None,
        f35: None,
        as_shot_temperature: None,
        as_shot_tint: None,
    })
}

/// `DevelopEngine::develop`: the lens-corrected, scene-linear frame at the purpose's geometry —
/// preview the whole image at `2560 / long edge`, output the whole image at full size, never in
/// bands (MC-ND11 §3).
pub fn develop(request: &DevelopRequest) -> Result<LinearFrame> {
    autoreleasepool(|_| {
        let filter = info::open(&request.raw)?;
        let info = stage_info(&filter)?;
        let params = raw_stage(&request.recipe, &info, request.purpose);
        let image = stage_image(&filter, &params, request.recipe.baseline.as_ref())?;
        let mut frame = linear_frame(&image, params.size)?;
        // The global effective neutral is the RAW filter's own as-shot value when the recipe
        // leaves it null (L4); the local layers shift from this, never from a fixed camera.
        frame.white_balance = unsafe {
            (
                (params
                    .temperature
                    .unwrap_or_else(|| filter.neutralTemperature())
                    .round() as i64),
                (params.tint.unwrap_or_else(|| filter.neutralTint()) * 10.0).round() as i64,
            )
        };
        Ok(frame)
    })
}

/// `DevelopEngine::finish`: the linear frame adjusted and encoded as sRGB, 8-bit for a preview,
/// 16-bit for an output (`RenderPurpose`).
pub fn finish(frame: LinearFrame, request: &FinishRequest) -> Result<Finished> {
    autoreleasepool(|_| {
        let shared = context::shared()?;
        let image = frame_image(&frame)?;
        let bounds = rect(0.0, 0.0, frame.width, frame.height);
        let encoded = render::<u16>(
            &image,
            bounds,
            4,
            unsafe { kCIFormatRGBA16 },
            Some(&shared.srgb),
        )?;
        let mut rgb: Vec<[f32; 3]> = encoded
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                [
                    p[0] as f32 / 65535.0,
                    p[1] as f32 / 65535.0,
                    p[2] as f32 / 65535.0,
                ]
            })
            .collect();
        if psm_core::mechanisms::develop::needs_mask(&request.recipe) && request.mask.is_none() {
            return Err(Error::InvalidData(
                "a local adjustment needs its stored Subject mask".into(),
            ));
        }
        crate::tonal::apply(
            &mut rgb,
            frame.width,
            frame.height,
            &request.recipe,
            request.mask.as_ref(),
            frame.white_balance,
        )?;
        if let Some(coeff) = request.recipe.matched.as_deref() {
            let intermediate: Vec<u16> = rgb
                .iter()
                .flat_map(|p| {
                    [
                        (p[0] * 65535.0).round() as u16,
                        (p[1] * 65535.0).round() as u16,
                        (p[2] * 65535.0).round() as u16,
                        65535,
                    ]
                })
                .collect();
            let input = image_from_pixels(
                &intermediate,
                frame.width,
                frame.height,
                unsafe { kCIFormatRGBA16 },
                &shared.srgb,
            )?;
            let output = crate::kernels::apply_matched(&input, &shared.matched, coeff)?;
            let values = render::<u16>(
                &output,
                bounds,
                4,
                unsafe { kCIFormatRGBA16 },
                Some(&shared.srgb),
            )?;
            rgb = values
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| {
                    [
                        p[0] as f32 / 65535.0,
                        p[1] as f32 / 65535.0,
                        p[2] as f32 / 65535.0,
                    ]
                })
                .collect();
        }
        let pixels = match request.purpose {
            RenderPurpose::Preview => FinishedPixels::Rgba8(
                rgb.iter()
                    .flat_map(|p| {
                        [
                            (p[0] * 255.0).round() as u8,
                            (p[1] * 255.0).round() as u8,
                            (p[2] * 255.0).round() as u8,
                            255,
                        ]
                    })
                    .collect(),
            ),
            RenderPurpose::Output => FinishedPixels::Rgba16(
                rgb.iter()
                    .flat_map(|p| {
                        [
                            (p[0] * 65535.0).round() as u16,
                            (p[1] * 65535.0).round() as u16,
                            (p[2] * 65535.0).round() as u16,
                            65535,
                        ]
                    })
                    .collect(),
            ),
        };
        Ok(Finished {
            width: frame.width,
            height: frame.height,
            pixels,
        })
    })
}
