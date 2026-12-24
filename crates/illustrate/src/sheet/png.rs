//! MC-DI13 "Bytes": the sheet as a PNG file, written with the `png` crate directly because
//! `image`'s encoder writes no `sRGB` chunk.
use image::RgbaImage;

/// The sheet's PNG bytes: 8-bit RGBA, not interlaced, an `sRGB` chunk (perceptual) and no
/// text, time or physical-size chunk; compression `Balanced` with the adaptive filter, fixed
/// here. The same sheet gives the same bytes.
pub fn sheet_png(sheet: &RgbaImage) -> Vec<u8> {
    debug_assert_eq!(sheet.dimensions(), (super::SHEET, super::SHEET));
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, sheet.width(), sheet.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder.set_compression(png::Compression::Balanced);
    encoder.set_filter(png::Filter::Adaptive);
    // Writing to memory cannot fail, and an `RgbaImage` always holds width × height × 4 bytes.
    let mut writer = encoder.write_header().expect("PNG header in memory");
    writer
        .write_image_data(sheet.as_raw())
        .expect("PNG pixels in memory");
    writer.finish().expect("PNG end in memory");
    bytes
}
