//! Images the illustrator sends (master plan illustrator §5 IMG): the drawing on white for the
//! check and spots calls, stored in the research file store and named by SHA (IMG.4), and the
//! style crop around the cut-out (IMG.2).

use image::{ImageEncoder, Rgba, RgbaImage, imageops::FilterType};
use psm_core::{Error, Result, domain::composition::Rect};
use psm_illustrate::mask::Mask;

use crate::files::ResearchFiles;

/// A drawing JPEG in the research file store; only its SHA crosses the provider boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingImage {
    sha256: String,
}

impl DrawingImage {
    /// Store the JPEG that was rendered from a drawing; the SHA names its immutable bytes.
    pub fn store(files: &ResearchFiles, jpeg: &[u8]) -> Result<Self> {
        Ok(Self {
            sha256: files.put(jpeg)?,
        })
    }

    /// IMG.3: the cleared drawing composited on `#FFFFFF`, long edge `long_edge`, JPEG `quality`.
    pub fn on_white(
        files: &ResearchFiles,
        drawing: &RgbaImage,
        long_edge: u32,
        quality: u8,
    ) -> Result<Self> {
        let mut white = RgbaImage::from_pixel(drawing.width(), drawing.height(), Rgba([255; 4]));
        image::imageops::overlay(&mut white, drawing, 0, 0);
        let rgb = image::DynamicImage::ImageRgba8(white).to_rgb8();
        let edge = rgb.width().max(rgb.height()).max(1);
        let rgb = if edge != long_edge {
            let scale = f64::from(long_edge) / f64::from(edge);
            image::imageops::resize(
                &rgb,
                ((f64::from(rgb.width()) * scale).round() as u32).max(1),
                ((f64::from(rgb.height()) * scale).round() as u32).max(1),
                FilterType::Lanczos3,
            )
        } else {
            rgb
        };
        let mut bytes = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, quality)
            .write_image(
                &rgb,
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        Self::store(files, &bytes)
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// IMG.2: the cut-out's box plus 8 % of its larger side on each side, clamped to the frame,
/// normalised to the mask's frame; the whole frame without a cut-out.
pub fn style_rect(mask: Option<&Mask>) -> Rect {
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };
    let Some(mask) = mask else { return whole };
    let Some(b) = mask.bbox() else { return whole };
    let (w, h) = (f64::from(mask.width.max(1)), f64::from(mask.height.max(1)));
    let margin = 0.08 * f64::from(b.width().max(b.height()));
    let x0 = (f64::from(b.x0) - margin).max(0.0);
    let y0 = (f64::from(b.y0) - margin).max(0.0);
    let x1 = (f64::from(b.x1 + 1) + margin).min(w);
    let y1 = (f64::from(b.y1 + 1) + margin).min(h);
    Rect {
        x: x0 / w,
        y: y0 / h,
        w: (x1 - x0) / w,
        h: (y1 - y0) / h,
    }
}

/// A mask as the PNG the cut-out unit stores.
pub fn mask_png(mask: &Mask) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let gray = mask.to_gray();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &gray,
            gray.width(),
            gray.height(),
            image::ExtendedColorType::L8,
        )
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    Ok(bytes)
}

/// A stored mask PNG back as a mask.
pub fn mask_from_png(bytes: &[u8]) -> Result<Mask> {
    let gray = image::load_from_memory(bytes)
        .map_err(|e| Error::InvalidData(e.to_string()))?
        .to_luma8();
    Ok(Mask::from_gray(&gray))
}

/// An RGB image as PNG bytes.
pub fn rgb_png(rgb: &image::RgbImage) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            rgb,
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| Error::InvalidData(e.to_string()))?;
    Ok(bytes)
}
