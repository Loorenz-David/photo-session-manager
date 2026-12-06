use crate::mask::Mask;
use image::{Rgb, RgbImage};
pub fn code_drawing(photo: &RgbImage, cutout: &Mask) -> RgbImage {
    let (w, h) = photo.dimensions();
    let stroke = (w.max(h) as f64 / 1024.0 * 2.0).round().max(1.0) as i32;
    RgbImage::from_fn(w, h, |x, y| {
        if x >= cutout.width || y >= cutout.height || !cutout.get(x, y) {
            return Rgb([255, 255, 255]);
        }
        let mut edge = false;
        for dy in -stroke..=stroke {
            for dx in -stroke..=stroke {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0
                    || ny < 0
                    || nx >= w as i32
                    || ny >= h as i32
                    || !cutout.get(nx as u32, ny as u32)
                {
                    edge = true;
                }
            }
        }
        if edge {
            Rgb([38, 38, 38])
        } else {
            Rgb([241, 238, 233])
        }
    })
}
