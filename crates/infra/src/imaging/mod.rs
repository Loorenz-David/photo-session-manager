//! The only crate that decodes pixels (H3 as narrowed by 10D): header-only dimensions, 640 px
//! thumbnails (P28) and the output renderer of MC-28 (P29).
pub mod linear;
pub mod metadata;
pub mod render;
pub mod research;
pub mod studio;

use psm_core::{
    Result,
    domain::{
        composition::{CompositionValues, Frame, OutputSlot},
        output::{OutputFormat, OutputInfo},
    },
    ports::images::Imaging,
};
use std::{fs, path::Path};

/// NE10 (MC-ND17 §1): the approved picture the person chose for Match to reference, decoded
/// (any format `image` reads: JPEG, PNG, TIFF…) as sRGB-encoded values in 0…1, with the SHA-256
/// of its file.
pub fn read_approved(path: &Path) -> Result<psm_core::services::looks::ApprovedPicture> {
    let decoded = image::open(path)
        .map_err(|e| psm_core::Error::InvalidData(format!("the picture cannot be read: {e}")))?
        .to_rgb32f();
    let (width, height) = decoded.dimensions();
    Ok(psm_core::services::looks::ApprovedPicture {
        image: psm_core::mechanisms::match_look::RgbImage {
            width,
            height,
            pixels: decoded.into_raw().into_iter().map(f64::from).collect(),
        },
        sha256: psm_core::mechanisms::hash::sha256_file(path)?,
    })
}

pub struct ImageOpsImpl;
impl Imaging for ImageOpsImpl {
    fn dimensions(&self, path: &Path) -> Result<Option<Frame>> {
        Ok(image::image_dimensions(path).ok().map(|(w, h)| Frame {
            w: i64::from(w),
            h: i64::from(h),
        }))
    }
    fn thumbnail(&self, source: &Path, dest: &Path, long_edge: u32) -> Result<bool> {
        let Ok(img) = image::open(source) else {
            return Ok(false);
        };
        let scaled = img.resize(long_edge, long_edge, image::imageops::FilterType::Lanczos3);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let temp = dest.with_extension(format!("{}.tmp", std::process::id()));
        let file = fs::File::create(&temp)?;
        let mut writer = std::io::BufWriter::new(file);
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, 80);
        if encoder.encode_image(&scaled).is_err() {
            let _ = fs::remove_file(temp);
            return Ok(false);
        }
        drop(writer);
        fs::rename(temp, dest)?;
        Ok(true)
    }
    fn render_output(
        &self,
        master: &Path,
        values: &CompositionValues,
        slot: OutputSlot,
        format: &OutputFormat,
        dest: &Path,
    ) -> Result<OutputInfo> {
        render::render_output(master, values, slot, format, dest)
    }
    fn render_research(
        &self,
        preview: &Path,
        values: &CompositionValues,
        long_edge: u32,
        dest: &Path,
    ) -> Result<OutputInfo> {
        research::render_research(preview, values, long_edge, dest)
    }
}
