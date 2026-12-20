//! The adjustment stack of engine version 2 (book `10K` §The adjustment set, MC-ND2 step 4),
//! built as one Core Image graph on the shared context and rendered once by `raw::finish`
//! (NE7 projection L1). Every step is a colour kernel of `kernels/adjustments.metal`.
//!
//! **Order.** Exposure and white balance of the global layer, lens correction and the noise
//! controls are the RAW stage's. Here: the linear frame → sRGB-encoded values clamped to 0…1
//! (L21); the baseline tone curve (L5); contrast, brightness, highlights and shadows; the levels;
//! the RGB curve; the R, G and B curves; the luma curve; colour balance; each colour-editor range
//! in turn; saturation. Subject and Background then each take the same sequence (preceded by a
//! local exposure / white-balance gain in linear light, L4) and are blended through the stored
//! mask and its complement. Sharpening (L3) is a luminance unsharp step after the blend; the
//! matched transform (MC-ND17 §3) follows in `raw::finish`.
//!
//! **Formulas** (`x` an encoded channel value, every result clamped to 0…1):
//! - tone: `(x − 0.5)(1 + contrast) + 0.5 + 0.25·brightness + 0.4·highlights·x²(1 − x)
//!   + 0.4·shadows·(1 − x)²x`, each control / 100;
//! - levels (L8): input black `0.25·max(b, 0)`, input white `1 − 0.25·max(−w, 0)`, output floor
//!   `0.25·max(−b, 0)`, output ceiling `1 − 0.25·max(w, 0)`, linear between (b, w / 100);
//! - curves: `params::curve_at` through the points; the luma curve scales r, g, b by
//!   `curve(Y) / Y` (Y = Rec. 709 luma);
//! - colour balance: zone weights `max(1 − 2Y, 0)`, `max(1 − |2Y − 1|, 0)`, `max(2Y − 1, 0)`,
//!   adding `0.25 · weight · value / 100` per channel;
//! - colour editor: in HSL, weight `params::hue_range_weight`; hue `+ shift·w`, saturation
//!   `· (1 + s·w)`, lightness `+ 0.25·l·w`;
//! - saturation: `Y + (x − Y)(1 + s)`;
//! - sharpening: `x + amount · (Y − mean Y)` where `|Y − mean Y|` exceeds `threshold / 2550`,
//!   the mean over a `(2r + 1)²` box (r = radius rounded, 1…5) clipped to the frame.
//!
//! A step whose values are neutral is left out of the graph (the identity).

use crate::kernels::{Arg, Kernels, apply};
use crate::params::{TonalParams, tonal};
use objc2::rc::Retained;
use objc2_core_foundation::{CGAffineTransform, CGRect, CGSize};
use objc2_core_image::{CIImage, kCIFormatL8};
use objc2_foundation::NSData;
use psm_core::{
    Result,
    domain::develop::{CurvePoint, MaskInput, ResolvedRecipe},
};

/// A curve as the kernel reads it: `(x0..x3)`, `(x4, y0..y2)`, `(y3, y4, count, 0)`, in 0…1.
fn curve_args(points: &[CurvePoint]) -> [[f32; 4]; 3] {
    let n = points.len().min(5);
    let x = |i: usize| points.get(i).map_or(0.0, |p| p.x as f32 / 1000.0);
    let y = |i: usize| points.get(i).map_or(0.0, |p| p.y as f32 / 1000.0);
    [
        [x(0), x(1), x(2), x(3)],
        [x(4), y(0), y(1), y(2)],
        [y(3), y(4), n as f32, 0.0],
    ]
}

/// The per-channel curve kernel with one curve for each of r, g and b.
fn curves(
    k: &Kernels,
    image: &CIImage,
    extent: CGRect,
    channels: [&[CurvePoint]; 3],
) -> Result<Retained<CIImage>> {
    let mut args = vec![Arg::Image(image)];
    for points in channels {
        args.extend(curve_args(points).map(Arg::Vec4));
    }
    apply(&k.curves, extent, &args)
}

/// One layer's sequence. `local` adds the layer's own exposure and white-balance gain (L4),
/// shifting from the global effective `neutral` (kelvin, tint in tenths).
fn stack(
    k: &Kernels,
    mut image: Retained<CIImage>,
    extent: CGRect,
    p: &TonalParams,
    neutral: (i64, i64),
    local: bool,
    baseline: &[CurvePoint],
) -> Result<Retained<CIImage>> {
    if local && (p.exposure_ev != 0.0 || p.temperature.is_some() || p.tint.is_some()) {
        let gain = 2f32.powf(p.exposure_ev);
        let t = p.temperature.map_or(1.0, |v| v / neutral.0.max(1) as f32);
        let tint = p.tint.map_or(0.0, |v| v - neutral.1 as f32 / 10.0);
        let factors = [gain * t, gain * (1.0 - tint / 100.0), gain / t, 1.0];
        image = apply(
            &k.local_gain,
            extent,
            &[Arg::Image(&image), Arg::Vec4(factors)],
        )?;
    }
    if !baseline.is_empty() {
        image = curves(k, &image, extent, [baseline; 3])?;
    }
    if [
        p.contrast,
        p.brightness,
        p.highlights,
        p.shadows,
        p.black,
        p.white,
    ]
    .iter()
    .any(|v| *v != 0.0)
    {
        let tone = [p.contrast, p.brightness, p.highlights, p.shadows];
        let levels = [
            0.25 * p.black.max(0.0),
            1.0 + 0.25 * p.white.min(0.0),
            0.25 * (-p.black).max(0.0),
            1.0 - 0.25 * p.white.max(0.0),
        ];
        image = apply(
            &k.tone_levels,
            extent,
            &[Arg::Image(&image), Arg::Vec4(tone), Arg::Vec4(levels)],
        )?;
    }
    if !p.curves[0].is_empty() {
        let rgb = p.curves[0].as_slice();
        image = curves(k, &image, extent, [rgb; 3])?;
    }
    if p.curves[1..4].iter().any(|c| !c.is_empty()) {
        image = curves(
            k,
            &image,
            extent,
            [&p.curves[1], &p.curves[2], &p.curves[3]],
        )?;
    }
    if !p.curves[4].is_empty() {
        let mut args = vec![Arg::Image(&image)];
        args.extend(curve_args(&p.curves[4]).map(Arg::Vec4));
        image = apply(&k.luma_curve, extent, &args)?;
    }
    if p.balance.iter().flatten().any(|v| *v != 0.0) {
        let zone = |z: [f32; 3]| Arg::Vec4([z[0], z[1], z[2], 0.0]);
        image = apply(
            &k.balance,
            extent,
            &[
                Arg::Image(&image),
                zone(p.balance[0]),
                zone(p.balance[1]),
                zone(p.balance[2]),
            ],
        )?;
    }
    for range in &p.editor {
        let r = [range.hue, range.shift, range.saturation, range.lightness];
        image = apply(&k.editor, extent, &[Arg::Image(&image), Arg::Vec4(r)])?;
    }
    if p.saturation != 0.0 {
        image = apply(
            &k.saturation,
            extent,
            &[Arg::Image(&image), Arg::Float(p.saturation)],
        )?;
    }
    Ok(image)
}

/// A layer that changes nothing in its stack (L11's registry defaults give this).
fn is_neutral(p: &TonalParams) -> bool {
    p.exposure_ev == 0.0
        && p.temperature.is_none()
        && p.tint.is_none()
        && [
            p.contrast,
            p.brightness,
            p.highlights,
            p.shadows,
            p.black,
            p.white,
        ]
        .iter()
        .all(|v| *v == 0.0)
        && p.curves.iter().all(Vec::is_empty)
        && p.balance.iter().flatten().all(|v| *v == 0.0)
        && p.editor.is_empty()
        && p.saturation == 0.0
}

/// The stored mask as an image over `extent` (L22): per-axis scale = frame / mask,
/// centre-aligned, bilinear, edges clamped. An unusable mask is 0 everywhere (all Background).
pub(crate) fn mask_image(mask: &MaskInput, extent: CGRect) -> Retained<CIImage> {
    let m = &mask.mask;
    let usable =
        m.width > 0 && m.height > 0 && m.pixels.len() == m.width as usize * m.height as usize;
    let (width, height, pixels) = if usable {
        (m.width, m.height, m.pixels.as_slice())
    } else {
        (1, 1, &[0u8][..])
    };
    let data = NSData::with_bytes(pixels);
    // SAFETY: `data` holds `width × height` one-byte values; no colour space, so the values
    // reach the kernel unchanged.
    unsafe {
        let image = CIImage::imageWithBitmapData_bytesPerRow_size_format_colorSpace(
            &data,
            width as usize,
            CGSize::new(f64::from(width), f64::from(height)),
            kCIFormatL8,
            None,
        );
        let scale = CGAffineTransform {
            a: extent.size.width / f64::from(width),
            b: 0.0,
            c: 0.0,
            d: extent.size.height / f64::from(height),
            tx: 0.0,
            ty: 0.0,
        };
        image
            .imageByClampingToExtent()
            .imageBySamplingLinear()
            .imageByApplyingTransform(scale)
            .imageByCroppingToRect(extent)
    }
}

/// The luminance unsharp step (L3) with the global layer's amount, radius and threshold.
fn sharpen(
    k: &Kernels,
    image: Retained<CIImage>,
    extent: CGRect,
    (amount, radius, threshold): (f32, f32, f32),
) -> Result<Retained<CIImage>> {
    let r = radius.round().clamp(1.0, 5.0) as i32;
    // Transparent outside the frame (`luma_of` keeps the input's alpha).
    let luma = apply(&k.luma_of, extent, &[Arg::Image(&image)])?;
    // The box mean: two passes of 2r + 1 translated copies, transparent outside the frame, so
    // the alpha carries the share of taps inside it and `r / a` is the clipped mean.
    let pass = |source: &CIImage, horizontal: bool| -> Result<Retained<CIImage>> {
        let shifted: Vec<Retained<CIImage>> = (0..11)
            .map(|i| {
                let offset = f64::from((i - r).min(r));
                let (tx, ty) = if horizontal {
                    (offset, 0.0)
                } else {
                    (0.0, offset)
                };
                // SAFETY: an integer translation of a finite image.
                unsafe {
                    source.imageByApplyingTransform(CGAffineTransform {
                        a: 1.0,
                        b: 0.0,
                        c: 0.0,
                        d: 1.0,
                        tx,
                        ty,
                    })
                }
            })
            .collect();
        let share = 1.0 / (2 * r + 1) as f32;
        let w = |i: i32| if i <= 2 * r { share } else { 0.0 };
        let mut args: Vec<Arg<'_>> = shifted.iter().map(|image| Arg::Image(image)).collect();
        args.push(Arg::Vec4([w(0), w(1), w(2), w(3)]));
        args.push(Arg::Vec4([w(4), w(5), w(6), w(7)]));
        args.push(Arg::Vec4([w(8), w(9), w(10), 0.0]));
        apply(&k.box_sum, extent, &args)
    };
    let rows = pass(&luma, true)?;
    let mean = pass(&rows, false)?;
    apply(
        &k.sharpen,
        extent,
        &[
            Arg::Image(&image),
            Arg::Image(&mean),
            Arg::Float(amount),
            Arg::Float(threshold / 2550.0),
        ],
    )
}

/// The stack on the linear `frame` (working space) over `extent`: global, then Subject and
/// Background through `mask`, then sharpening. The result holds encoded values; `raw::finish`
/// renders it without colour matching.
pub(crate) fn apply_stack(
    k: &Kernels,
    frame: &CIImage,
    extent: CGRect,
    recipe: &ResolvedRecipe,
    mask: Option<&CIImage>,
    neutral: (i64, i64),
) -> Result<Retained<CIImage>> {
    let global = tonal(&recipe.develop)?;
    let subject = tonal(&recipe.subject)?;
    let background = tonal(&recipe.background)?;
    let baseline = recipe
        .baseline
        .as_ref()
        .map_or(&[][..], |b| b.tone_curve.as_slice());
    // `branch` tells the two sides of a masked render apart. Core Image merges identical
    // sub-graphs, and a global chain shared by both sides is stored once in a half-float buffer
    // (one step off at 8 bits); built per side, every step fuses into the final pass, and a side
    // left neutral renders exactly as the unmasked frame (C3).
    let global_stack = |branch: f32| {
        let encoded = apply(
            &k.to_encoded,
            extent,
            &[Arg::Image(frame), Arg::Float(branch)],
        )?;
        stack(k, encoded, extent, &global, neutral, false, baseline)
    };
    let mut image = match mask {
        Some(mask) if !(is_neutral(&subject) && is_neutral(&background)) => {
            let layer = |p: &TonalParams, branch: f32| -> Result<Retained<CIImage>> {
                let global = global_stack(branch)?;
                if is_neutral(p) {
                    Ok(global)
                } else {
                    stack(k, global, extent, p, neutral, true, &[])
                }
            };
            let (sub, back) = (layer(&subject, 1.0)?, layer(&background, 0.0)?);
            apply(
                &k.blend,
                extent,
                &[Arg::Image(&sub), Arg::Image(&back), Arg::Image(mask)],
            )?
        }
        _ => global_stack(0.0)?,
    };
    if global.sharpening.0 > 0.0 {
        image = sharpen(k, image, extent, global.sharpening)?;
    }
    Ok(image)
}
