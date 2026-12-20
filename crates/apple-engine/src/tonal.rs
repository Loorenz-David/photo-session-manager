//! Fixed adjustment order for engine version 2. Exposure and white balance of the global
//! layer, lens correction and noise controls are in the RAW stage. In `finish`: baseline curve,
//! global contrast, brightness, highlights, shadows, levels, curves, balance, editor and
//! saturation; Subject then Background each take the same sequence and are blended through
//! the stored mask and its complement; matched follows both. Sharpening is a luminance
//! unsharp pass at the end. Curves, levels, balance and editor act in clamped sRGB.

use crate::params::{TonalParams, curve_at, hue_range_weight, tonal};
use psm_core::{
    Result,
    domain::develop::{CurvePoint, MaskInput, ResolvedRecipe},
};

fn clamp(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
fn linear(x: f32) -> f32 {
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
fn srgb(x: f32) -> f32 {
    let x = clamp(x);
    if x <= 0.0031308 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}
fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn hsl(c: [f32; 3]) -> (f32, f32, f32) {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    let light = (max + min) / 2.0;
    if d < 1e-7 {
        return (0.0, 0.0, light);
    }
    let sat = d / (1.0 - (2.0 * light - 1.0).abs()).max(1e-7);
    let hue = if max == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if max == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    (hue * 60.0, sat, light)
}
fn from_hsl(h: f32, s: f32, l: f32) -> [f32; 3] {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let v = match h as i32 {
        0 => [c, x, 0.0],
        1 => [x, c, 0.0],
        2 => [0.0, c, x],
        3 => [0.0, x, c],
        4 => [x, 0.0, c],
        _ => [c, 0.0, x],
    };
    [clamp(v[0] + m), clamp(v[1] + m), clamp(v[2] + m)]
}

fn stack(
    mut rgb: [f32; 3],
    p: &TonalParams,
    neutral: (i64, i64),
    local: bool,
    baseline: &[CurvePoint],
) -> [f32; 3] {
    if local && (p.exposure_ev != 0.0 || p.temperature.is_some() || p.tint.is_some()) {
        let gain = 2f32.powf(p.exposure_ev);
        let t = p.temperature.map_or(1.0, |v| v / neutral.0.max(1) as f32);
        let tint = p.tint.map_or(0.0, |v| v - neutral.1 as f32 / 10.0);
        rgb = [
            srgb(linear(rgb[0]) * gain * t),
            srgb(linear(rgb[1]) * gain * (1.0 - tint / 100.0)),
            srgb(linear(rgb[2]) * gain / t),
        ];
    }
    for channel in &mut rgb {
        *channel = curve_at(baseline, *channel);
    }
    for channel in &mut rgb {
        let x = *channel;
        *channel = clamp(
            (x - 0.5) * (1.0 + p.contrast)
                + 0.5
                + 0.25 * p.brightness
                + p.highlights * x * x * (1.0 - x) * 0.4
                + p.shadows * (1.0 - x) * (1.0 - x) * x * 0.4,
        );
        let black_in = 0.25 * p.black.max(0.0);
        let white_in = 1.0 + 0.25 * p.white.min(0.0);
        let floor = 0.25 * (-p.black).max(0.0);
        let ceiling = 1.0 - 0.25 * p.white.max(0.0);
        *channel = clamp(
            floor
                + ((*channel - black_in) / (white_in - black_in).max(0.01)).clamp(0.0, 1.0)
                    * (ceiling - floor),
        );
        *channel = curve_at(&p.curves[0], *channel);
    }
    for (channel, value) in rgb.iter_mut().enumerate() {
        *value = curve_at(&p.curves[channel + 1], *value);
    }
    let before = luma(rgb);
    let after = curve_at(&p.curves[4], before);
    if before > 1e-7 {
        for channel in &mut rgb {
            *channel = clamp(*channel * after / before);
        }
    } else {
        rgb = [after; 3];
    }
    let y = luma(rgb);
    let weights = [
        (1.0 - 2.0 * y).max(0.0),
        (1.0 - (2.0 * y - 1.0).abs()).max(0.0),
        (2.0 * y - 1.0).max(0.0),
    ];
    for (channel, value) in rgb.iter_mut().enumerate() {
        *value = clamp(
            *value
                + 0.25
                    * (0..3)
                        .map(|zone| weights[zone] * p.balance[zone][channel])
                        .sum::<f32>(),
        );
    }
    for range in &p.editor {
        let (h, s, l) = hsl(rgb);
        let w = hue_range_weight(h, range);
        if w > 0.0 && s > 0.0 {
            rgb = from_hsl(
                h + range.shift * w,
                clamp(s * (1.0 + range.saturation * w)),
                clamp(l + 0.25 * range.lightness * w),
            );
        }
    }
    let y = luma(rgb);
    for channel in &mut rgb {
        *channel = clamp(y + (*channel - y) * (1.0 + p.saturation));
    }
    rgb
}

fn sample(mask: &MaskInput, x: u32, y: u32, width: u32, height: u32) -> f32 {
    let m = &mask.mask;
    if m.width == 0 || m.height == 0 || m.pixels.len() != m.width as usize * m.height as usize {
        return 0.0;
    }
    let sx =
        ((x as f32 + 0.5) * m.width as f32 / width as f32 - 0.5).clamp(0.0, (m.width - 1) as f32);
    let sy = ((y as f32 + 0.5) * m.height as f32 / height as f32 - 0.5)
        .clamp(0.0, (m.height - 1) as f32);
    let x0 = sx.floor() as u32;
    let y0 = sy.floor() as u32;
    let x1 = (x0 + 1).min(m.width - 1);
    let y1 = (y0 + 1).min(m.height - 1);
    let get = |px: u32, py: u32| m.pixels[(py * m.width + px) as usize] as f32 / 255.0;
    let a = sx - x0 as f32;
    let b = sy - y0 as f32;
    (get(x0, y0) * (1.0 - a) + get(x1, y0) * a) * (1.0 - b)
        + (get(x0, y1) * (1.0 - a) + get(x1, y1) * a) * b
}

/// Applies the fixed stack on sRGB-encoded pixels (0…1), from the rendered linear frame.
pub fn apply(
    pixels: &mut [[f32; 3]],
    width: u32,
    height: u32,
    recipe: &ResolvedRecipe,
    mask: Option<&MaskInput>,
    neutral: (i64, i64),
) -> Result<()> {
    let global = tonal(&recipe.develop)?;
    let subject = tonal(&recipe.subject)?;
    let background = tonal(&recipe.background)?;
    let baseline = recipe
        .baseline
        .as_ref()
        .map_or(&[][..], |b| b.tone_curve.as_slice());
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let mut c = stack(*pixel, &global, neutral, false, baseline);
        if let Some(mask) = mask {
            let w = sample(mask, i as u32 % width, i as u32 / width, width, height);
            let sub = stack(c, &subject, neutral, true, &[]);
            let back = stack(c, &background, neutral, true, &[]);
            for k in 0..3 {
                c[k] = clamp(sub[k] * w + back[k] * (1.0 - w));
            }
        }
        *pixel = c;
    }
    // Luminance unsharp mask; radius is in pixels and threshold in tenths of an 8-bit level.
    let (amount, radius, threshold) = global.sharpening;
    if amount > 0.0 {
        let source = pixels.to_vec();
        let r = radius.round().clamp(1.0, 5.0) as i32;
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                let mut sum = 0.0;
                let mut n = 0.0;
                for yy in (y - r)..=(y + r) {
                    for xx in (x - r)..=(x + r) {
                        if xx >= 0 && yy >= 0 && xx < width as i32 && yy < height as i32 {
                            sum += luma(source[(yy as u32 * width + xx as u32) as usize]);
                            n += 1.0;
                        }
                    }
                }
                let idx = (y as u32 * width + x as u32) as usize;
                let diff = luma(source[idx]) - sum / n;
                if diff.abs() > threshold / 2550.0 {
                    for k in 0..3 {
                        pixels[idx][k] = clamp(source[idx][k] + amount * diff);
                    }
                }
            }
        }
    }
    Ok(())
}
