use image::{GrayImage, Luma, RgbaImage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PxBox {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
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
