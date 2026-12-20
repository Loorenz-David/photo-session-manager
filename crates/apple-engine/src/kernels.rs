//! Metal source compiled at run time by Core Image (PC-7, NE7 projection L1): every step of the
//! adjustment stack is a colour kernel of `kernels/adjustments.metal`. Each kernel is compiled
//! from its own string (the shared helpers, its section, the closing line): Core Image runs the
//! first function of a multi-function string for every kernel it returns. A compile failure, or
//! a missing function, makes the engine unavailable; there is no fallback. The matched
//! transform's coefficients are channel-major in MC-ND17's ten-term order.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_foundation::CGRect;
use objc2_core_image::{CIColorKernel, CIImage, CIKernel, CIVector};
use objc2_foundation::{NSArray, NSNumber, NSString};
use psm_core::{Error, Result};

pub fn source() -> &'static str {
    include_str!("kernels/adjustments.metal")
}

const SECTION: &str = "// kernel: ";
const END: &str = "// end of kernels";

/// One complete Metal string per `// kernel: <name>` section of [`source`]: the text before
/// the first section, the section, and the text from the end marker on.
pub fn sources() -> Vec<(String, String)> {
    let all = source();
    let (Some(first), Some(end)) = (all.find(SECTION), all.find(END)) else {
        return Vec::new();
    };
    let (prelude, closing) = (&all[..first], &all[end..]);
    all[first..end]
        .split(SECTION)
        .filter(|section| !section.trim().is_empty())
        .map(|section| {
            let name = section.lines().next().unwrap_or_default().trim().to_owned();
            (name, format!("{prelude}{SECTION}{section}{closing}"))
        })
        .collect()
}

/// The compiled kernels, one field per Metal function.
pub(crate) struct Kernels {
    pub to_encoded: Retained<CIColorKernel>,
    pub local_gain: Retained<CIColorKernel>,
    pub tone_levels: Retained<CIColorKernel>,
    pub curves: Retained<CIColorKernel>,
    pub luma_curve: Retained<CIColorKernel>,
    pub balance: Retained<CIColorKernel>,
    pub editor: Retained<CIColorKernel>,
    pub saturation: Retained<CIColorKernel>,
    pub blend: Retained<CIColorKernel>,
    pub luma_of: Retained<CIColorKernel>,
    pub box_sum: Retained<CIColorKernel>,
    pub sharpen: Retained<CIColorKernel>,
    pub matched: Retained<CIColorKernel>,
}

/// Compiles every kernel once (`context::shared`).
pub(crate) fn compile() -> std::result::Result<Kernels, String> {
    let sources = sources();
    let find = |name: &str| -> std::result::Result<Retained<CIColorKernel>, String> {
        let (_, text) = sources
            .iter()
            .find(|(section, _)| section == name)
            .ok_or_else(|| format!("the Metal function {name} is missing"))?;
        // SAFETY: Core Image compiles a Metal source string; the error is returned, not thrown.
        let compiled = unsafe { CIKernel::kernelsWithMetalString_error(&NSString::from_str(text)) }
            .map_err(|error| format!("Metal kernel {name}: {}", error.localizedDescription()))?;
        let kernel = compiled
            .iter()
            .next()
            .ok_or_else(|| format!("the Metal function {name} did not compile"))?;
        // SAFETY: a compiled kernel's name.
        if unsafe { kernel.name() }.to_string() != name {
            return Err(format!("the Metal section {name} holds another function"));
        }
        kernel
            .downcast::<CIColorKernel>()
            .map_err(|_| format!("the Metal function {name} is not a colour kernel"))
    };
    Ok(Kernels {
        to_encoded: find("to_encoded")?,
        local_gain: find("local_gain")?,
        tone_levels: find("tone_levels")?,
        curves: find("curves")?,
        luma_curve: find("luma_curve")?,
        balance: find("balance")?,
        editor: find("editor")?,
        saturation: find("saturation")?,
        blend: find("blend")?,
        luma_of: find("luma_of")?,
        box_sum: find("box")?,
        sharpen: find("sharpen")?,
        matched: find("matched")?,
    })
}

/// One argument of a kernel call, in the Metal function's order.
pub(crate) enum Arg<'a> {
    Image(&'a CIImage),
    Vec4([f32; 4]),
    Float(f32),
}

/// Applies a colour kernel over `extent`.
pub(crate) fn apply(
    kernel: &CIColorKernel,
    extent: CGRect,
    args: &[Arg<'_>],
) -> Result<Retained<CIImage>> {
    enum Held<'a> {
        Image(&'a CIImage),
        Vector(Retained<CIVector>),
        Number(Retained<NSNumber>),
    }
    let held: Vec<Held<'_>> = args
        .iter()
        .map(|arg| match arg {
            Arg::Image(image) => Held::Image(image),
            // SAFETY: finite scalars passed as Core Image vector values.
            Arg::Vec4(v) => Held::Vector(unsafe {
                CIVector::vectorWithX_Y_Z_W(
                    f64::from(v[0]),
                    f64::from(v[1]),
                    f64::from(v[2]),
                    f64::from(v[3]),
                )
            }),
            Arg::Float(x) => Held::Number(NSNumber::numberWithFloat(*x)),
        })
        .collect();
    let objects: Vec<&AnyObject> = held
        .iter()
        .map(|held| match held {
            Held::Image(image) => *image as &AnyObject,
            Held::Vector(vector) => &**vector as &AnyObject,
            Held::Number(number) => &**number as &AnyObject,
        })
        .collect();
    let array = NSArray::from_slice(&objects);
    // SAFETY: each caller passes the images, vectors and numbers its Metal function declares,
    // in order (`kernels/adjustments.metal`).
    unsafe { kernel.applyWithExtent_arguments(extent, &array) }
        .ok_or_else(|| Error::InvalidData("an adjustment kernel gave no image".into()))
}

/// The matched transform (MC-ND17 §3) on encoded values: three `float4` per channel.
pub(crate) fn apply_matched(
    image: &CIImage,
    kernel: &CIColorKernel,
    extent: CGRect,
    coeff: &[f64],
) -> Result<Retained<CIImage>> {
    if coeff.len() != 30 {
        return Err(Error::InvalidData("matched needs 30 coefficients".into()));
    }
    // Padding beyond the ten terms is 0 and meets the kernel's zero terms.
    let part = |channel: usize, part: usize| {
        Arg::Vec4(std::array::from_fn(|j| {
            let term = part * 4 + j;
            if term < 10 {
                coeff[channel * 10 + term] as f32
            } else {
                0.0
            }
        }))
    };
    let mut args = vec![Arg::Image(image)];
    for channel in 0..3 {
        for p in 0..3 {
            args.push(part(channel, p));
        }
    }
    apply(kernel, extent, &args)
}
