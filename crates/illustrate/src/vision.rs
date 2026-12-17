//! S1: Apple Vision foreground cutout through objc2-vision.

use image::GrayImage;
use objc2::AllocAnyThread;
use objc2::rc::autoreleasepool;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
};
use objc2_foundation::{NSArray, NSDictionary, NSIndexSet, NSString, NSURL};
use objc2_vision::{VNGenerateForegroundInstanceMaskRequest, VNImageRequestHandler, VNRequest};

pub struct Instance {
    pub soft: GrayImage,
    pub mask: GrayImage,
}

/// Reads a one-component buffer (8-bit labels or 32-bit float) into rows of f32.
fn read_buffer(buf: &CVPixelBuffer) -> (usize, usize, Vec<f32>) {
    unsafe {
        CVPixelBufferLockBaseAddress(buf, CVPixelBufferLockFlags::ReadOnly);
    }
    let w = CVPixelBufferGetWidth(buf);
    let h = CVPixelBufferGetHeight(buf);
    let stride = CVPixelBufferGetBytesPerRow(buf);
    let fmt = CVPixelBufferGetPixelFormatType(buf);
    let base = CVPixelBufferGetBaseAddress(buf) as *const u8;
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let row = unsafe { base.add(y * stride) };
        for x in 0..w {
            let v = match fmt {
                // 'L008' OneComponent8
                0x4C303038 => unsafe { *row.add(x) as f32 },
                // 'L00f' OneComponent32Float
                0x4C303066 => unsafe { *(row.add(x * 4) as *const f32) },
                other => panic!("unexpected pixel format {other:#x}"),
            };
            out.push(v);
        }
    }
    unsafe {
        CVPixelBufferUnlockBaseAddress(buf, CVPixelBufferLockFlags::ReadOnly);
    }
    (w, h, out)
}

/// Runs the foreground-instance request and returns every nonempty scaled instance.
pub fn cutout(path: &str) -> Result<Vec<Instance>, String> {
    autoreleasepool(|_| {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let handler = unsafe {
            VNImageRequestHandler::initWithURL_options(
                VNImageRequestHandler::alloc(),
                &url,
                &NSDictionary::new(),
            )
        };
        let request = unsafe { VNGenerateForegroundInstanceMaskRequest::new() };
        let as_request: &VNRequest = &request;
        let requests = NSArray::from_slice(&[as_request]);
        handler
            .performRequests_error(&requests)
            .map_err(|e| format!("perform: {}", e.localizedDescription()))?;
        let results = unsafe { request.results() }.ok_or("no results")?;
        if results.count() == 0 {
            return Err(crate::cutout::NO_FOREGROUND.into());
        }
        let obs = results.objectAtIndex(0);
        let all = unsafe { obs.allInstances() };
        let mut instances = Vec::new();
        let mut index = all.firstIndex();
        // NSIndexSet answers NSNotFound (NSIntegerMax) past the last index.
        while index < isize::MAX as usize {
            let set = NSIndexSet::indexSetWithIndex(index);
            let scaled = unsafe {
                obs.generateScaledMaskForImageForInstances_fromRequestHandler_error(&set, &handler)
            }
            .map_err(|e| format!("scaled mask: {}", e.localizedDescription()))?;
            let (w, h, vals) = read_buffer(&scaled);
            let mut mask = GrayImage::new(w as u32, h as u32);
            let mut soft = GrayImage::new(w as u32, h as u32);
            for (i, v) in vals.iter().enumerate() {
                soft.put_pixel(
                    (i % w) as u32,
                    (i / w) as u32,
                    image::Luma([(v.clamp(0.0, 1.0) * 255.0) as u8]),
                );
                mask.put_pixel(
                    (i % w) as u32,
                    (i / w) as u32,
                    image::Luma([if *v >= 0.5 { 255 } else { 0 }]),
                );
            }
            if mask.pixels().any(|p| p[0] != 0) {
                instances.push(Instance { soft, mask });
            }
            index = all.indexGreaterThanIndex(index);
        }
        if instances.is_empty() {
            Err(crate::cutout::NO_FOREGROUND.into())
        } else {
            Ok(instances)
        }
    })
}

pub struct VisionCutout;
impl crate::cutout::Cutout for VisionCutout {
    fn cut(
        &self,
        photo: &std::path::Path,
        hint: &crate::choose::CutHint,
    ) -> Result<crate::cutout::Cut, crate::error::IllustrateError> {
        let path = photo.to_str().ok_or_else(|| {
            crate::error::IllustrateError::BadInput("photo path is not UTF-8".into())
        })?;
        let rgb = image::open(photo)?.to_rgb8();
        let instances = cutout(path).map_err(crate::error::IllustrateError::Cutout)?;
        let masks: Vec<_> = instances
            .iter()
            .map(|instance| crate::mask::Mask::from_gray(&instance.mask))
            .collect();
        let choice = crate::choose::choose(&masks, hint).ok_or(
            crate::error::IllustrateError::NothingInFrame {
                seen: masks.len() as u32,
            },
        )?;
        let chosen = &instances[choice.index];
        let mask = &masks[choice.index];
        let Some(b) = mask.bbox() else {
            return Err(crate::error::IllustrateError::Cutout(
                crate::cutout::NO_FOREGROUND.into(),
            ));
        };
        let refined = crate::refine::refine(&rgb, &chosen.mask, b.width().max(b.height()));
        Ok(crate::cutout::Cut {
            mask: crate::mask::Mask::from_gray(&refined.mask),
            by: choice.by,
            seen: choice.seen,
        })
    }
}
