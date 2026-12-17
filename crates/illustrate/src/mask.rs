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
    /// CP.1: a copy with every 4-connected region of unset pixels that touches no edge of the mask
    /// set (the rule `clear_white` applies to a drawing's enclosed white): the open spaces enclosed
    /// in the piece count as the piece. A mask with nothing enclosed is returned unchanged.
    pub fn filled(&self) -> Self {
        let (w, h) = (self.width, self.height);
        let mut outside = vec![false; self.bits.len()];
        let mut queue = std::collections::VecDeque::new();
        let mut visit = |x: u32, y: u32, queue: &mut std::collections::VecDeque<(u32, u32)>| {
            let idx = (y * w + x) as usize;
            if !self.bits[idx] && !outside[idx] {
                outside[idx] = true;
                queue.push_back((x, y));
            }
        };
        for x in 0..w {
            visit(x, 0, &mut queue);
            if h > 0 {
                visit(x, h - 1, &mut queue);
            }
        }
        for y in 0..h {
            visit(0, y, &mut queue);
            if w > 0 {
                visit(w - 1, y, &mut queue);
            }
        }
        while let Some((x, y)) = queue.pop_front() {
            if x > 0 {
                visit(x - 1, y, &mut queue);
            }
            if x + 1 < w {
                visit(x + 1, y, &mut queue);
            }
            if y > 0 {
                visit(x, y - 1, &mut queue);
            }
            if y + 1 < h {
                visit(x, y + 1, &mut queue);
            }
        }
        Self {
            width: w,
            height: h,
            bits: outside.into_iter().map(|out| !out).collect(),
        }
    }
    /// CP.1: the share of set pixels in the silhouette's box brought to `aspect` (width ÷ height):
    /// with the bbox `w × h`, the box is `(h·aspect) × h` when `w / h < aspect`, else
    /// `w × (w / aspect)`. `None` for an empty mask.
    pub fn box_fill(&self, aspect: f64) -> Option<f64> {
        let bbox = self.bbox()?;
        let (w, h) = (f64::from(bbox.width()), f64::from(bbox.height()));
        let n = self.bits.iter().filter(|bit| **bit).count() as f64;
        let area = if w / h < aspect {
            h * aspect * h
        } else {
            w * (w / aspect)
        };
        Some(n / area)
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
mod uco_tests {
    use super::*;

    fn ring(open: Option<(u32, u32)>) -> Mask {
        let mut mask = Mask::new(7, 7);
        for i in 1..=5 {
            for (x, y) in [(i, 1), (i, 5), (1, i), (5, i)] {
                mask.set(x, y, true);
            }
        }
        if let Some((x, y)) = open {
            mask.set(x, y, false);
        }
        mask
    }
    fn count(mask: &Mask) -> usize {
        mask.bits.iter().filter(|bit| **bit).count()
    }

    #[test]
    fn uco_c3a_filled_sets_enclosed_spaces_only() {
        let closed = ring(None);
        assert_eq!(count(&closed), 16);
        let filled = closed.filled();
        assert_eq!(count(&filled), 25);
        for y in 2..=4 {
            for x in 2..=4 {
                assert!(filled.get(x, y));
            }
        }
        let open = ring(Some((3, 5)));
        assert_eq!(open.filled(), open);
        assert_eq!(count(&open.filled()), 15);
        let empty = Mask::new(7, 7);
        assert_eq!(empty.filled(), empty);
    }

    #[test]
    fn uco_c3b_box_fill_at_an_aspect() {
        let mut mask = Mask::new(10, 10);
        for y in 3..5 {
            for x in 2..6 {
                mask.set(x, y, true);
            }
        }
        assert_eq!(mask.box_fill(2.0), Some(1.0));
        assert_eq!(mask.box_fill(1.0), Some(0.5));
        assert_eq!(mask.box_fill(4.0), Some(0.5));
        assert_eq!(Mask::new(10, 10).box_fill(1.0), None);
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
