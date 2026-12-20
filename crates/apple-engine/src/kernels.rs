//! Metal source compiled at runtime by Core Image (PC-7, NE7 projection L1). A failure makes
//! the engine unavailable. The matched transform is one colour kernel with channel-major
//! coefficients in MC-ND17's ten-term order.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_image::{CIColorKernel, CIImage, CIVector};
use objc2_foundation::NSArray;
use psm_core::{Error, Result};

pub fn source() -> &'static str {
    include_str!("kernels/adjustments.metal")
}

pub(crate) fn apply_matched(
    image: &CIImage,
    kernel: &CIColorKernel,
    coeff: &[f64],
) -> Result<Retained<CIImage>> {
    if coeff.len() != 30 {
        return Err(Error::InvalidData("matched needs 30 coefficients".into()));
    }
    let vectors: Vec<Retained<CIVector>> = (0usize..3)
        .flat_map(|channel| {
            (0usize..3).map(move |part| {
                let at = channel * 10 + part * 4;
                // Padding is ignored by the Metal kernel's final dot product.
                let get = |j: usize| {
                    if part * 4 + j < 10 {
                        coeff[at + j]
                    } else {
                        0.0
                    }
                };
                // SAFETY: finite coefficient scalars passed as Core Image vector values.
                unsafe { CIVector::vectorWithX_Y_Z_W(get(0), get(1), get(2), get(3)) }
            })
        })
        .collect();
    let mut args: Vec<&AnyObject> = Vec::with_capacity(10);
    args.push(image);
    args.extend(vectors.iter().map(|v| &**v as &AnyObject));
    let array = NSArray::from_slice(&args);
    // SAFETY: the source declares one sample_t followed by nine float4 arguments, matching
    // the CIImage and CIVectors above. The extent is the input's full frame.
    unsafe { kernel.applyWithExtent_arguments(image.extent(), &array) }
        .ok_or_else(|| Error::InvalidData("the matched kernel gave no image".into()))
}
