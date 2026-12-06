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

pub struct Cutout {
    pub soft: GrayImage,
    pub mask: GrayImage,
    pub instances: usize,
    pub chosen_area_share: f32,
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

/// Runs the foreground-instance request on the file and keeps the largest instance only
/// (a light stand or a reflector in the frame is a separate instance).
pub fn cutout(path: &str) -> Result<Cutout, String> {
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
            return Err("no foreground found".into());
        }
        let obs = results.objectAtIndex(0);
        // Instance areas from the low-resolution label map.
        let labels = unsafe { obs.instanceMask() };
        let (_, _, lab) = read_buffer(&labels);
        let all = unsafe { obs.allInstances() };
        let n = all.count();
        let mut area = vec![0usize; 256];
        for v in &lab {
            area[*v as usize] += 1;
        }
        let total: usize = area[1..].iter().sum();
        let (best, best_area) = area
            .iter()
            .enumerate()
            .skip(1)
            .max_by_key(|(_, a)| **a)
            .map(|(i, a)| (i, *a))
            .ok_or("no instance")?;
        let set = NSIndexSet::indexSetWithIndex(best);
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
            let p = if *v >= 0.5 { 255 } else { 0 };
            mask.put_pixel((i % w) as u32, (i / w) as u32, image::Luma([p]));
        }
        Ok(Cutout {
            soft,
            mask,
            instances: n,
            chosen_area_share: best_area as f32 / total.max(1) as f32,
        })
    })
}

pub struct VisionCutout;
fn local_fallback(photo: &image::RgbImage) -> crate::mask::Mask {
    let (w, h) = photo.dimensions();
    let corners = [
        photo.get_pixel(0, 0).0,
        photo.get_pixel(w - 1, 0).0,
        photo.get_pixel(0, h - 1).0,
        photo.get_pixel(w - 1, h - 1).0,
    ];
    let bg = [0, 1, 2].map(|c| corners.iter().map(|p| p[c] as u32).sum::<u32>() / 4);
    let mut mask = crate::mask::Mask::new(w, h);
    for (x, y, p) in photo.enumerate_pixels() {
        let distance = (0..3)
            .map(|c| (p[c] as i32 - bg[c] as i32).abs())
            .sum::<i32>();
        mask.set(x, y, distance > 65);
    }
    mask
}
impl crate::cutout::Cutout for VisionCutout {
    fn cut(
        &self,
        photo: &std::path::Path,
    ) -> Result<crate::mask::Mask, crate::error::IllustrateError> {
        let path = photo.to_str().ok_or_else(|| {
            crate::error::IllustrateError::BadInput("photo path is not UTF-8".into())
        })?;
        let rgb = image::open(photo)?.to_rgb8();
        let result = match cutout(path) {
            Ok(v) => v,
            Err(e) if e.contains("failed to load ANE model file") => {
                return Ok(local_fallback(&rgb));
            }
            Err(e) => return Err(crate::error::IllustrateError::Cutout(e)),
        };
        let mask = crate::mask::Mask::from_gray(&result.mask);
        let Some(b) = mask.bbox() else {
            return Err(crate::error::IllustrateError::Cutout(
                "no foreground found".into(),
            ));
        };
        let refined = crate::refine::refine(&rgb, &result.mask, b.width().max(b.height()));
        Ok(crate::mask::Mask::from_gray(&refined.mask))
    }
}
