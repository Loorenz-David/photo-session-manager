//! DS3 (book 08D MC-DI13 "Bytes", M-DI11): the sheet's PNG file, read chunk by chunk.
use psm_illustrate::{
    frame::DrawingFrame,
    sheet::{Position, fit::place_piece, png::sheet_png},
};

use crate::ds3_fit::piece;

/// The sideboard front (160 × 71 cm, drawn at 2 px per cm) on the sheet at its `s0`, 6.375.
fn sideboard_front() -> (Vec<u8>, psm_illustrate::sheet::Fit) {
    let (sheet, placed) = place_piece(
        &piece(320, 142),
        &DrawingFrame::identity(),
        Some((160.0, 71.0)),
        1020.0 / 160.0,
        Position::Standing,
    )
    .expect("a piece");
    (sheet_png(&sheet), placed)
}

/// The file's chunks in order: (type, data). Checks the signature and every length.
fn chunks(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let mut out = Vec::new();
    let mut at = 8;
    while at < bytes.len() {
        let len = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let kind = String::from_utf8(bytes[at + 4..at + 8].to_vec()).unwrap();
        out.push((kind, bytes[at + 8..at + 8 + len].to_vec()));
        at += 12 + len;
    }
    assert_eq!(at, bytes.len(), "chunks end at the file's end");
    out
}

#[test]
fn ds3_c6_sheet_png_bytes() {
    let (bytes, placed) = sideboard_front();
    // For the orchestrator's eyes (plan: Manual try-out).
    let _ = std::fs::write(std::env::temp_dir().join("ds3_sideboard_front.png"), &bytes);

    let chunks = chunks(&bytes);
    let (kind, ihdr) = &chunks[0];
    assert_eq!(kind, "IHDR");
    assert_eq!(
        u32::from_be_bytes(ihdr[0..4].try_into().unwrap()),
        1600,
        "width"
    );
    assert_eq!(
        u32::from_be_bytes(ihdr[4..8].try_into().unwrap()),
        1600,
        "height"
    );
    assert_eq!(ihdr[8], 8, "bit depth");
    assert_eq!(ihdr[9], 6, "colour type RGBA");
    assert_eq!(ihdr[12], 0, "not interlaced");
    let srgb: Vec<_> = chunks.iter().filter(|(k, _)| k == "sRGB").collect();
    assert_eq!(srgb.len(), 1, "one sRGB chunk");
    assert_eq!(srgb[0].1, vec![0], "sRGB rendering intent perceptual");
    for forbidden in ["tEXt", "zTXt", "iTXt", "tIME", "pHYs"] {
        assert!(
            chunks.iter().all(|(k, _)| k != forbidden),
            "no {forbidden} chunk"
        );
    }
    assert_eq!(chunks.last().unwrap().0, "IEND");

    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .expect("a PNG")
        .to_rgba8();
    assert_eq!(image.dimensions(), (1600, 1600));
    let in_box = |x: u32, y: u32| {
        let (x, y) = (i64::from(x), i64::from(y));
        x >= placed.x0
            && x < placed.x0 + i64::from(placed.width)
            && y >= placed.y0
            && y < placed.y0 + i64::from(placed.height)
    };
    let outside: Vec<_> = image
        .enumerate_pixels()
        .filter(|(x, y, p)| !in_box(*x, *y) && p[3] != 0)
        .map(|(x, y, _)| (x, y))
        .take(5)
        .collect();
    assert!(
        outside.is_empty(),
        "visible pixels outside the box: {outside:?}"
    );
    assert!(
        image.pixels().any(|p| p[3] == 255),
        "the piece itself is drawn"
    );
}

#[test]
fn ds3_c7_same_input_same_bytes() {
    let (first, _) = sideboard_front();
    let (second, _) = sideboard_front();
    assert_eq!(first, second);
}
