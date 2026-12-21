//! NE16 (book `10M` MC-ND13 §4–§5): the perspective warp of an output, with Core Image's
//! perspective transform. The four corners of the source frame are mapped by `H` (top-left
//! origin, `y` down, as core's arithmetic) and handed to the filter in Core Image's bottom-left
//! coordinates of the perspective frame; the result is cropped to that frame. Core Image samples
//! the transform bilinearly (its default sampler); the interpolation is part of
//! `DEVELOP_ENGINE_VERSION` (MC-ND11 §1).
use crate::context::rect;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_image::{CIFilter, CIImage, CIVector, kCIInputImageKey};
use objc2_foundation::{NSObjectNSKeyValueCoding, NSString};
use psm_core::{Error, Result, domain::develop::Warp, mechanisms::perspective::map};

/// `image` (the source frame, `source` = its width and height) in the perspective frame.
pub(crate) fn apply(image: &CIImage, source: (u32, u32), warp: &Warp) -> Result<Retained<CIImage>> {
    let (w, h) = (f64::from(source.0), f64::from(source.1));
    // The image's own corners, top-left first, in the filter's key order.
    let corners = [
        ("inputTopLeft", [0.0, 0.0]),
        ("inputTopRight", [w, 0.0]),
        ("inputBottomRight", [w, h]),
        ("inputBottomLeft", [0.0, h]),
    ];
    // SAFETY: a built-in filter given one image and four two-component vectors, on the thread
    // that renders it; every object is retained for the call.
    unsafe {
        let filter = CIFilter::filterWithName(&NSString::from_str("CIPerspectiveTransform"))
            .ok_or(Error::EngineUnavailable)?;
        filter.setValue_forKey(Some(image as &AnyObject), kCIInputImageKey);
        for (key, corner) in corners {
            let [x, y] = map(warp.h, corner);
            let vector = CIVector::vectorWithX_Y(x, f64::from(warp.height) - y);
            filter.setValue_forKey(Some(&*vector as &AnyObject), &NSString::from_str(key));
        }
        filter
            .outputImage()
            .map(|result| result.imageByCroppingToRect(rect(0.0, 0.0, warp.width, warp.height)))
            .ok_or(Error::EngineUnavailable)
    }
}
