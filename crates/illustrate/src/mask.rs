use image::{GrayImage, Luma, RgbaImage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PxBox {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}
/// DL (UCa): where a silhouette sits on its canvas. `fill` = set pixels ÷ (width × height);
/// `offset` = (bbox centre − canvas centre) ÷ (width, height), signed, both centres measured on
/// pixel areas (a box covering columns 10..=29 is centred at 20).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SilhouetteStats {
    pub bbox: PxBox,
    pub fill: f64,
    pub offset: (f64, f64),
}
impl PxBox {
    pub fn width(self) -> u32 {
        self.x1 - self.x0 + 1
    }
    pub fn height(self) -> u32 {
        self.y1 - self.y0 + 1
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    pub width: u32,
    pub height: u32,
    pub bits: Vec<bool>,
}
impl Mask {
    pub fn from_alpha(image: &RgbaImage) -> Self {
        let mut out = Self::new(image.width(), image.height());
        for (x, y, pixel) in image.enumerate_pixels() {
            out.set(x, y, pixel[3] > 0);
        }
        out
    }
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            bits: vec![false; width as usize * height as usize],
        }
    }
    pub fn get(&self, x: u32, y: u32) -> bool {
        self.bits[(y * self.width + x) as usize]
    }
    pub fn set(&mut self, x: u32, y: u32, value: bool) {
        self.bits[(y * self.width + x) as usize] = value;
    }
    pub fn bbox(&self) -> Option<PxBox> {
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        (x0 != u32::MAX).then_some(PxBox { x0, y0, x1, y1 })
    }
    /// DL: the silhouette's box, fill and centre offset; `None` for an empty mask.
    pub fn stats(&self) -> Option<SilhouetteStats> {
        let bbox = self.bbox()?;
        let pixels = self.bits.iter().filter(|bit| **bit).count();
        let width = f64::from(self.width);
        let height = f64::from(self.height);
        let centre = |lo: u32, hi: u32| (f64::from(lo) + f64::from(hi) + 1.0) / 2.0;
        Some(SilhouetteStats {
            bbox,
            fill: pixels as f64 / (width * height),
            offset: (
                (centre(bbox.x0, bbox.x1) - width / 2.0) / width,
                (centre(bbox.y0, bbox.y1) - height / 2.0) / height,
            ),
        })
    }
    /// The part of the mask inside `b` (inclusive), as a mask of `b`'s size.
    pub fn cropped(&self, b: PxBox) -> Self {
        let mut out = Self::new(b.width(), b.height());
        for y in 0..out.height {
            for x in 0..out.width {
                out.set(x, y, self.get(b.x0 + x, b.y0 + y));
            }
        }
        out
    }
    /// SL.4: a `width × height` mask, all off, with this mask copied at (`at.x0`, `at.y0`).
    /// This mask must be `at`'s size and `at` must lie inside the new mask (the caller checks).
    pub fn placed(&self, at: PxBox, width: u32, height: u32) -> Self {
        let mut out = Self::new(width, height);
        for y in 0..self.height {
            for x in 0..self.width {
                out.set(at.x0 + x, at.y0 + y, self.get(x, y));
            }
        }
        out
    }
    pub fn resized(&self, width: u32, height: u32) -> Self {
        let mut out = Self::new(width, height);
        if self.width == 0 || self.height == 0 {
            return out;
        }
        for y in 0..height {
            for x in 0..width {
                out.set(
                    x,
                    y,
                    self.get(x * self.width / width, y * self.height / height),
                );
            }
        }
        out
    }
    pub fn from_gray(img: &GrayImage) -> Self {
        let mut out = Self::new(img.width(), img.height());
        for (x, y, p) in img.enumerate_pixels() {
            out.set(x, y, p[0] >= 128);
        }
        out
    }
    pub fn to_gray(&self) -> GrayImage {
        GrayImage::from_fn(self.width, self.height, |x, y| {
            Luma([if self.get(x, y) { 255 } else { 0 }])
        })
    }
}

#[cfg(test)]
mod uca_tests {
    use super::*;
    #[test]
    fn uca_c11c_stats_and_empty_mask() {
        let mut mask = Mask::new(100, 50);
        assert_eq!(mask.stats(), None);
        for y in 5..15 {
            for x in 10..30 {
                mask.set(x, y, true);
            }
        }
        let stats = mask.stats().unwrap();
        assert_eq!(
            stats.bbox,
            PxBox {
                x0: 10,
                y0: 5,
                x1: 29,
                y1: 14
            }
        );
        // 200 set pixels of 5 000; the block covers x 10..30 and y 5..15 (centre (20, 10)) on a
        // canvas centred at (50, 25).
        assert!((stats.fill - 200.0 / 5_000.0).abs() < 1e-12);
        assert!((stats.offset.0 - (20.0 - 50.0) / 100.0).abs() < 1e-12);
        assert!((stats.offset.1 - (10.0 - 25.0) / 50.0).abs() < 1e-12);
    }
}

#[cfg(test)]
mod uck_tests {
    use super::*;
    #[test]
    fn uck_c2b_placed_copies_only_set_pixel() {
        let mut mask = Mask::new(3, 2);
        mask.set(2, 1, true);
        let placed = mask.placed(
            PxBox {
                x0: 4,
                y0: 5,
                x1: 6,
                y1: 6,
            },
            10,
            10,
        );
        let mut expected = Mask::new(10, 10);
        expected.set(6, 6, true);
        assert_eq!(placed, expected);
    }
}
