//! The one `CIContext` (book `10M` MC-ND11 §3): working colour space extended linear sRGB and
//! working format `RGBAh`, both set explicitly. Created once, lazily (NE3 projection L11), and
//! shared by the engine and the analysis.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_foundation::{CFRetained, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceExtendedLinearSRGB, kCGColorSpaceSRGB};
use objc2_core_image::{
    CIColorKernel, CIContext, CIContextOption, CIFormat, CIImage, CIKernel,
    kCIContextWorkingColorSpace, kCIContextWorkingFormat, kCIFormatRGBAh,
};
use objc2_foundation::{NSData, NSDictionary, NSNumber, NSString};
use psm_core::{Error, Result};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::OnceLock;

/// The context and the colour spaces every render uses.
pub(crate) struct Shared {
    pub context: Retained<CIContext>,
    pub linear: CFRetained<CGColorSpace>,
    pub srgb: CFRetained<CGColorSpace>,
    pub matched: Retained<CIColorKernel>,
}

// SAFETY: a `CIContext` is immutable and thread-safe once created (Apple, "Core Image
// Programming Guide": "CIContext and CIImage objects are immutable, which means each can be
// shared safely among threads"); colour spaces are immutable Core Foundation objects.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

static SHARED: OnceLock<std::result::Result<Shared, String>> = OnceLock::new();

fn space(name: &CFString) -> std::result::Result<CFRetained<CGColorSpace>, String> {
    CGColorSpace::with_name(Some(name)).ok_or_else(|| format!("colour space {name} unavailable"))
}

fn as_object<T>(value: &T) -> &AnyObject {
    // SAFETY: Core Foundation objects are toll-free bridged Objective-C objects.
    unsafe { &*(value as *const T as *const AnyObject) }
}

fn create() -> std::result::Result<Shared, String> {
    // SAFETY: the statics are Core Image's and Core Graphics' own constants.
    let (linear, srgb) = unsafe {
        (
            space(kCGColorSpaceExtendedLinearSRGB)?,
            space(kCGColorSpaceSRGB)?,
        )
    };
    let format = NSNumber::numberWithInt(unsafe { kCIFormatRGBAh });
    let keys: [&CIContextOption; 2] =
        unsafe { [kCIContextWorkingColorSpace, kCIContextWorkingFormat] };
    let values: [&AnyObject; 2] = [as_object(&*linear), as_object(&*format)];
    let options = NSDictionary::from_slices(&keys, &values);
    // SAFETY: the options dictionary holds a colour space and a number, the types Core Image
    // documents for these two keys.
    let context = unsafe { CIContext::contextWithOptions(Some(&options)) };
    let compiled = unsafe {
        CIKernel::kernelsWithMetalString_error(&NSString::from_str(crate::kernels::source()))
    }
    .map_err(|error| format!("Metal adjustment kernel: {}", error.localizedDescription()))?;
    let matched = compiled
        .objectAtIndex(0)
        .downcast::<CIColorKernel>()
        .map_err(|_| "the matched Metal function is not a colour kernel".to_owned())?;
    Ok(Shared {
        context,
        linear,
        srgb,
        matched,
    })
}

/// The process's one context, created at the first call.
pub(crate) fn shared() -> Result<&'static Shared> {
    SHARED
        .get_or_init(create)
        .as_ref()
        .map_err(|_| Error::EngineUnavailable)
}

pub(crate) fn rect(x: f64, y: f64, width: u32, height: u32) -> CGRect {
    CGRect::new(
        CGPoint::new(x, y),
        CGSize::new(f64::from(width), f64::from(height)),
    )
}

/// A `CIImage` over a copy of interleaved 4-channel pixels (`T` = `u8` or `u16`).
pub(crate) fn image_from_pixels<T: Copy>(
    pixels: &[T],
    width: u32,
    height: u32,
    format: CIFormat,
    space: &CGColorSpace,
) -> Result<Retained<CIImage>> {
    let expected = width as usize * height as usize * 4;
    if pixels.len() != expected || expected == 0 {
        return Err(Error::InvalidData(format!(
            "a {width} × {height} image needs {expected} values, got {}",
            pixels.len()
        )));
    }
    let bytes = unsafe {
        std::slice::from_raw_parts(pixels.as_ptr() as *const u8, std::mem::size_of_val(pixels))
    };
    let data = NSData::with_bytes(bytes);
    let row = width as usize * 4 * std::mem::size_of::<T>();
    // SAFETY: `data` holds `row × height` bytes in the declared format.
    Ok(unsafe {
        CIImage::imageWithBitmapData_bytesPerRow_size_format_colorSpace(
            &data,
            row,
            CGSize::new(f64::from(width), f64::from(height)),
            format,
            Some(space),
        )
    })
}

/// Renders `bounds` of `image` into interleaved values of `channels` per pixel (`T` = `u8` or
/// `u16`), first row = the top of the image.
pub(crate) fn render<T: Copy + Default>(
    image: &CIImage,
    bounds: CGRect,
    channels: usize,
    format: CIFormat,
    space: Option<&CGColorSpace>,
) -> Result<Vec<T>> {
    let shared = shared()?;
    let (width, height) = (
        bounds.size.width.round() as usize,
        bounds.size.height.round() as usize,
    );
    if width == 0 || height == 0 {
        return Err(Error::InvalidData("an empty render".into()));
    }
    let mut out = vec![T::default(); width * height * channels];
    let row = width * channels * std::mem::size_of::<T>();
    let data = NonNull::new(out.as_mut_ptr() as *mut c_void).expect("a non-empty buffer");
    // SAFETY: `out` holds exactly `row × height` bytes for the requested format.
    unsafe {
        shared
            .context
            .render_toBitmap_rowBytes_bounds_format_colorSpace(
                image,
                data,
                row as isize,
                bounds,
                format,
                space,
            );
    }
    Ok(out)
}
