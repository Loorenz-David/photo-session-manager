//! What a RAW is, without developing it (book `10M` MC-ND13 §1, MC-ND8 §7): the oriented size of
//! the lens-corrected frame, the orientation, EXIF Make, Model and `FocalLengthIn35mmFormat`,
//! and the as-shot white balance.

use crate::params::RAW_DECODER;
use objc2::rc::Retained;
use objc2_core_image::CIRAWFilter;
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};
use psm_core::{Error, Result, domain::develop::RawInfo};
use std::path::Path;

/// A `CIRAWFilter` on the file with the pinned decoder and lens correction on, the two settings
/// that decide the source frame (MC-ND11 §1, MC-ND13 §1).
pub(crate) fn open(raw: &Path) -> Result<Retained<CIRAWFilter>> {
    let path = raw
        .to_str()
        .ok_or_else(|| Error::InvalidData("the RAW's path is not UTF-8".into()))?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    // SAFETY: a file URL; Core Image answers nil for a file it cannot open.
    let filter = unsafe { CIRAWFilter::filterWithImageURL(&url) }
        .ok_or_else(|| Error::InvalidData(format!("not a RAW Core Image can open: {path}")))?;
    let decoder = NSString::from_str(RAW_DECODER);
    // SAFETY: plain property reads and writes on a live filter.
    unsafe {
        let supported = filter.supportedDecoderVersions();
        if !supported.iter().any(|version| *version == *decoder) {
            return Err(Error::InvalidData(format!(
                "RAW decoder {RAW_DECODER} is not offered for {path}"
            )));
        }
        filter.setDecoderVersion(&decoder);
        filter.setLensCorrectionEnabled(true);
    }
    Ok(filter)
}

/// The size of the frame a full-size develop renders: the RAW filter's output extent at scale 1
/// with lens correction on (= `nativeSize` for orientation 1, IP5; oriented by construction).
pub(crate) fn oriented_size(filter: &CIRAWFilter) -> Result<(u32, u32)> {
    // SAFETY: reading the extent builds no pixels.
    let extent = unsafe {
        filter.setScaleFactor(1.0);
        filter
            .outputImage()
            .ok_or_else(|| Error::InvalidData("the RAW filter gave no image".into()))?
            .extent()
    };
    let (width, height) = (extent.size.width.round(), extent.size.height.round());
    if !(width >= 1.0 && height >= 1.0 && width < 1e6 && height < 1e6) {
        return Err(Error::InvalidData(format!(
            "the RAW's frame is {width} × {height}"
        )));
    }
    Ok((width as u32, height as u32))
}

fn dictionary(properties: &NSDictionary, key: &str) -> Option<Retained<NSDictionary>> {
    let key = NSString::from_str(key);
    properties
        .objectForKey(&key)?
        .downcast::<NSDictionary>()
        .ok()
}

fn text(dict: &NSDictionary, key: &str) -> Option<String> {
    let value = dict.objectForKey(&NSString::from_str(key))?;
    value
        .downcast::<NSString>()
        .ok()
        .map(|text| text.to_string())
}

fn number(dict: &NSDictionary, key: &str) -> Option<f64> {
    let value = dict.objectForKey(&NSString::from_str(key))?;
    value
        .downcast::<NSNumber>()
        .ok()
        .map(|number| number.as_f64())
}

/// `raw_info` of the port (`DevelopEngine::raw_info`).
pub fn raw_info(raw: &Path) -> Result<RawInfo> {
    objc2::rc::autoreleasepool(|_| {
        let filter = open(raw)?;
        let (width, height) = oriented_size(&filter)?;
        // SAFETY: property reads on a live filter.
        let (orientation, temperature, tint, properties) = unsafe {
            (
                filter.orientation() as u32,
                filter.neutralTemperature(),
                filter.neutralTint(),
                filter.properties(),
            )
        };
        let tiff = dictionary(&properties, "{TIFF}");
        let exif = dictionary(&properties, "{Exif}");
        let finite = |value: f32| value.is_finite().then_some(f64::from(value));
        Ok(RawInfo {
            width,
            height,
            orientation,
            make: tiff.as_deref().and_then(|tiff| text(tiff, "Make")),
            model: tiff.as_deref().and_then(|tiff| text(tiff, "Model")),
            f35: exif
                .as_deref()
                .and_then(|exif| number(exif, "FocalLenIn35mmFilm"))
                .filter(|f35| *f35 > 0.0),
            as_shot_temperature: finite(temperature),
            as_shot_tint: finite(tint),
        })
    })
}
