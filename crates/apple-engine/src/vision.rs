//! The analysis rendition and the Subject mask (book `10M` MC-ND12 §1, §3), through Vision's
//! foreground instance mask request (the shape of `crates/illustrate/src/vision.rs`).

use crate::context::{self, image_from_pixels, rect, render};
use crate::info;
use crate::params::rendition_stage;
use crate::raw::{stage_image, stage_info, whole};
use objc2::AllocAnyThread;
use objc2::rc::autoreleasepool;
use objc2_core_image::kCIFormatRGBA8;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
};
use objc2_foundation::{NSArray, NSDictionary};
use objc2_vision::{
    VNGenerateForegroundInstanceMaskRequest, VNGenerateForegroundInstanceMaskRequestRevision1,
    VNImageRequestHandler, VNRequest,
};
use psm_core::{
    Error, Result,
    domain::develop::{AnalysisRendition, Mask},
};
use std::path::Path;

/// `Analysis::rendition`: one per RAW, the RAW stage's neutral settings at the preview
/// geometry, no camera baseline, encoded as sRGB RGBA8 (MC-ND12 §1).
pub fn rendition(raw: &Path) -> Result<AnalysisRendition> {
    autoreleasepool(|_| {
        let shared = context::shared()?;
        let filter = info::open(raw)?;
        let params = rendition_stage(&stage_info(&filter)?);
        let image = stage_image(&filter, &params, None)?;
        let (bounds, image) = whole(&image, params.size);
        let pixels = render::<u8>(
            &image,
            bounds,
            4,
            unsafe { kCIFormatRGBA8 },
            Some(&shared.srgb),
        )?;
        Ok(AnalysisRendition {
            width: params.size.0,
            height: params.size.1,
            pixels,
        })
    })
}

/// The Subject mask's float → 8-bit rule (NE3 projection L8; part of `DEVELOP_ENGINE_VERSION`):
/// soft, `round(clamp(v, 0, 1) · 255)`.
fn to_8bit(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

const ONE_COMPONENT_8: u32 = 0x4C30_3038; // 'L008'
const ONE_COMPONENT_32_FLOAT: u32 = 0x4C30_3066; // 'L00f'

/// A one-component buffer (8-bit or 32-bit float) as 8-bit values, rows top first.
fn read_mask(buffer: &CVPixelBuffer) -> Result<(u32, u32, Vec<u8>)> {
    // SAFETY: the buffer is locked read-only while its rows are read within their stride.
    unsafe {
        CVPixelBufferLockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly);
    }
    let width = CVPixelBufferGetWidth(buffer);
    let height = CVPixelBufferGetHeight(buffer);
    let stride = CVPixelBufferGetBytesPerRow(buffer);
    let format = CVPixelBufferGetPixelFormatType(buffer);
    let base = CVPixelBufferGetBaseAddress(buffer) as *const u8;
    let mut out = Vec::with_capacity(width * height);
    let mut result = Ok(());
    if base.is_null() {
        result = Err(Error::InvalidData("the mask buffer has no pixels".into()));
    } else {
        for y in 0..height {
            let row = unsafe { base.add(y * stride) };
            for x in 0..width {
                let value = match format {
                    ONE_COMPONENT_8 => unsafe { *row.add(x) },
                    ONE_COMPONENT_32_FLOAT => {
                        to_8bit(unsafe { (row.add(x * 4) as *const f32).read_unaligned() })
                    }
                    other => {
                        result = Err(Error::InvalidData(format!(
                            "unexpected mask pixel format {other:#x}"
                        )));
                        break;
                    }
                };
                out.push(value);
            }
            if result.is_err() {
                break;
            }
        }
    }
    unsafe {
        CVPixelBufferUnlockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly);
    }
    result.map(|()| (width as u32, height as u32, out))
}

/// `Analysis::subject_mask`: Vision's foreground mask of all instances, request revision 1, at
/// the rendition's size, 8-bit. Nothing found (no results, an empty result list, or an
/// observation with no instance) gives an all-zero mask; a failed request is an error, never
/// zeros (NE3 projection L7).
pub fn subject_mask(rendition: &AnalysisRendition) -> Result<Mask> {
    autoreleasepool(|_| {
        let shared = context::shared()?;
        let (width, height) = (rendition.width, rendition.height);
        let zeros = || Mask {
            width,
            height,
            pixels: vec![0; width as usize * height as usize],
        };
        let image = image_from_pixels(
            &rendition.pixels,
            width,
            height,
            unsafe { kCIFormatRGBA8 },
            &shared.srgb,
        )?;
        // SAFETY: a render of the image's own rectangle.
        let picture = unsafe {
            shared.context.createCGImage_fromRect_format_colorSpace(
                &image,
                rect(0.0, 0.0, width, height),
                kCIFormatRGBA8,
                Some(&shared.srgb),
            )
        }
        .ok_or_else(|| Error::InvalidData("the rendition could not be drawn".into()))?;
        // SAFETY: Vision's documented calls on a live image; the request is used once.
        unsafe {
            let handler = VNImageRequestHandler::initWithCGImage_options(
                VNImageRequestHandler::alloc(),
                &picture,
                &NSDictionary::new(),
            );
            let request = VNGenerateForegroundInstanceMaskRequest::new();
            request.setRevision(VNGenerateForegroundInstanceMaskRequestRevision1);
            let as_request: &VNRequest = &request;
            handler
                .performRequests_error(&NSArray::from_slice(&[as_request]))
                .map_err(|error| {
                    Error::InvalidData(format!("Subject mask: {}", error.localizedDescription()))
                })?;
            let Some(results) = request.results() else {
                return Ok(zeros());
            };
            if results.count() == 0 {
                return Ok(zeros());
            }
            let observation = results.objectAtIndex(0);
            let instances = observation.allInstances();
            if instances.count() == 0 {
                return Ok(zeros());
            }
            let buffer = observation
                .generateScaledMaskForImageForInstances_fromRequestHandler_error(
                    &instances, &handler,
                )
                .map_err(|error| {
                    Error::InvalidData(format!(
                        "Subject mask (scaled): {}",
                        error.localizedDescription()
                    ))
                })?;
            let (mask_width, mask_height, pixels) = read_mask(&buffer)?;
            if (mask_width, mask_height) != (width, height) {
                return Err(Error::InvalidData(format!(
                    "the Subject mask is {mask_width} × {mask_height}, the rendition {width} × {height}"
                )));
            }
            Ok(Mask {
                width,
                height,
                pixels,
            })
        }
    })
}
