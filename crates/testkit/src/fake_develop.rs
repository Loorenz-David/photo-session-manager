//! The fake develop engine the suite runs on (master plan §4.9). A test "RAW" is a PNG written
//! under a RAW extension by [`SyntheticScene`], followed by a small JSON trailer (camera make and
//! model, `f35`, orientation, the scene's background colour). The fakes only produce the shapes
//! the real adapter produces.
//!
//! **The fake's arithmetic (documented, deterministic):**
//! - `develop`: each sRGB pixel to linear light, times `2^(exposure / 100)` (exposure in 1/100
//!   EV); a set `temperature` multiplies red by `temperature / 5500` and blue by
//!   `5500 / temperature`; a set `tint` multiplies green by `1 - tint / 1000`. A preview is the
//!   scene scaled (nearest pixel) to 2560 on the long edge when it is larger; an output is full
//!   size. The frame is `Rgba16Unorm`.
//! - `finish`: `brightness` multiplies every channel by `1 + brightness / 100`; `saturation`
//!   moves each channel away from the pixel's mean by `1 + saturation / 100`; every other integer
//!   control of the recipe's `develop` layer adds `value × 16` (of 65 535) to every channel. Then
//!   linear to sRGB, 8-bit for a preview, 16-bit for an output.
//!
//! - NE16 `finish` with a `warp` (MC-ND13 §5): before the tonal arithmetic, each pixel of the
//!   perspective frame takes the source pixel nearest to the inverse of `H` at its centre
//!   (transparent black outside the source), and the Subject mask is sampled at that same source
//!   position, so the mask follows `H`.
//!
//! So equal recipes give equal pixels and a different recipe gives different pixels.
//!
//! NE13 (projection L6): the PNG also carries an `eXIf` chunk before `IEND` (the EXIF a camera
//! writes, read by `kamadak-exif` as a RAW's): `Make` and `Model` (the scene's), an Exif IFD with
//! `DateTimeOriginal` ([`SCENE_DATE_TIME`]) and `LensModel` ([`SCENE_LENS`]), and a GPS IFD.
use image::{ImageFormat, ImageReader, Rgba, RgbaImage};
use psm_core::{
    Error, Result,
    domain::develop::{
        AnalysisRendition, DevelopRequest, EngineIdentity, FinishRequest, Finished, FinishedPixels,
        LinearFrame, LinearPixels, Mask, PREVIEW_LONG_EDGE, RawInfo, RenderPurpose,
    },
    mechanisms::{
        develop::engine_identity_canonical,
        perspective::{Point, homography, inverse, map},
    },
    ports::develop::{Analysis, DevelopEngine},
};
use serde_json::{Value, json};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
    sync::{Condvar, Mutex, MutexGuard},
};

const TRAILER: &[u8] = b"\nPSM-SYNTHETIC-SCENE\n";
/// The `DateTimeOriginal` of every scene's EXIF.
pub const SCENE_DATE_TIME: &str = "2026:12:21 10:11:12";
/// The `LensModel` of every scene's EXIF (an output never carries it).
pub const SCENE_LENS: &str = "FAKE 20-70mm F4 G";

/// One TIFF directory entry (little-endian).
struct ExifEntry {
    tag: u16,
    kind: u16,
    count: u32,
    data: Vec<u8>,
}

fn exif_ascii(tag: u16, text: &str) -> ExifEntry {
    let mut data = text.as_bytes().to_vec();
    data.push(0);
    ExifEntry {
        tag,
        kind: 2,
        count: data.len() as u32,
        data,
    }
}

fn exif_long(tag: u16, value: u32) -> ExifEntry {
    ExifEntry {
        tag,
        kind: 4,
        count: 1,
        data: value.to_le_bytes().to_vec(),
    }
}

fn exif_ifd_size(entries: &[ExifEntry]) -> usize {
    let extra: usize = entries
        .iter()
        .filter(|e| e.data.len() > 4)
        .map(|e| e.data.len().div_ceil(2) * 2)
        .sum();
    2 + 12 * entries.len() + 4 + extra
}

fn write_exif_ifd(out: &mut Vec<u8>, entries: &mut [ExifEntry]) {
    entries.sort_by_key(|e| e.tag);
    let mut extra_at = out.len() + 2 + 12 * entries.len() + 4;
    let mut extra = Vec::new();
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for e in entries.iter() {
        out.extend_from_slice(&e.tag.to_le_bytes());
        out.extend_from_slice(&e.kind.to_le_bytes());
        out.extend_from_slice(&e.count.to_le_bytes());
        if e.data.len() <= 4 {
            let mut inline = e.data.clone();
            inline.resize(4, 0);
            out.extend_from_slice(&inline);
        } else {
            out.extend_from_slice(&(extra_at as u32).to_le_bytes());
            let mut data = e.data.clone();
            if data.len() % 2 == 1 {
                data.push(0);
            }
            extra_at += data.len();
            extra.extend_from_slice(&data);
        }
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&extra);
}

/// The scene's EXIF as a little-endian TIFF structure (the `eXIf` chunk's payload).
fn scene_exif(make: Option<&str>, model: Option<&str>) -> Vec<u8> {
    let mut ifd0 = vec![exif_long(0x8769, 0), exif_long(0x8825, 0)];
    if let Some(make) = make {
        ifd0.push(exif_ascii(0x010F, make));
    }
    if let Some(model) = model {
        ifd0.push(exif_ascii(0x0110, model));
    }
    let mut exif = vec![
        exif_ascii(0x9003, SCENE_DATE_TIME),
        exif_ascii(0xA434, SCENE_LENS),
    ];
    let mut gps = vec![
        ExifEntry {
            tag: 0x0000,
            kind: 1,
            count: 4,
            data: vec![2, 3, 0, 0],
        },
        exif_ascii(0x0001, "N"),
        ExifEntry {
            tag: 0x0002,
            kind: 5,
            count: 3,
            data: [59u32, 1, 19, 1, 48, 1]
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect(),
        },
    ];
    let exif_at = 8 + exif_ifd_size(&ifd0);
    let gps_at = exif_at + exif_ifd_size(&exif);
    for e in &mut ifd0 {
        match e.tag {
            0x8769 => e.data = (exif_at as u32).to_le_bytes().to_vec(),
            0x8825 => e.data = (gps_at as u32).to_le_bytes().to_vec(),
            _ => {}
        }
    }
    let mut out = b"II".to_vec();
    out.extend_from_slice(&42u16.to_le_bytes());
    out.extend_from_slice(&8u32.to_le_bytes());
    write_exif_ifd(&mut out, &mut ifd0);
    write_exif_ifd(&mut out, &mut exif);
    write_exif_ifd(&mut out, &mut gps);
    out
}

/// CRC-32 of a PNG chunk's type and data (ISO 3309, as PNG specifies).
fn png_crc(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Inserts an `eXIf` chunk holding `payload` before the PNG's `IEND` (its last 12 bytes).
fn with_exif_chunk(mut png: Vec<u8>, payload: &[u8]) -> Vec<u8> {
    let at = png.len() - 12;
    let mut chunk = Vec::with_capacity(payload.len() + 12);
    chunk.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let mut typed = b"eXIf".to_vec();
    typed.extend_from_slice(payload);
    chunk.extend_from_slice(&typed);
    chunk.extend_from_slice(&png_crc(&typed).to_be_bytes());
    png.splice(at..at, chunk);
    png
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::InvalidData(error.to_string())
}

/// The facts a scene file carries after its pixels.
#[derive(Debug, Clone)]
struct SceneFacts {
    make: Option<String>,
    model: Option<String>,
    f35: Option<f64>,
    orientation: u32,
    background: [u8; 3],
    textured: bool,
}

/// NE16: one painted surface of a [`SyntheticScene`]: its corners (fractions, top-left,
/// top-right, bottom-right, bottom-left) and its quadrant colours (top-left, top-right,
/// bottom-left, bottom-right).
pub type Surface = ([[f64; 2]; 4], [[u8; 3]; 4]);

/// A synthetic scene: a background colour with rectangular fields painted over it in order.
#[derive(Debug, Clone)]
pub struct SyntheticScene {
    pub width: u32,
    pub height: u32,
    pub background: [u8; 3],
    /// `(x, y, width, height, colour)`, painted in order.
    pub fields: Vec<(u32, u32, u32, u32, [u8; 3])>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub f35: Option<f64>,
    pub orientation: u32,
    /// NE16: quadrilaterals painted after the fields, each as a 2 × 2 chequer in its own
    /// coordinates: `(corners as fractions TL, TR, BR, BL; colours TL, TR, BL, BR quadrant)`.
    pub surfaces: Vec<Surface>,
    /// NE18: a ColorChecker painted over everything else ([`SyntheticScene::chart`]).
    pub chart: Option<ChartPaint>,
    /// SC2: deterministic coloured floor tiles; the piece is the [250,20,20] field.
    pub texture_seed: Option<u64>,
    /// Plate-to-photo warp in analysis-pixel coordinates, applied by inverse sampling.
    pub scene_warp: Option<[[f64; 3]; 3]>,
    /// SC5: a floor in linear light, with an optional small cast-shadow box.
    pub floor_light: Option<FloorLight>,
}

pub type CastShadow = (u32, u32, u32, u32, f64);
pub type FloorLight = (f64, f64, Option<CastShadow>, bool);

/// NE18: a ColorChecker Classic painted into a scene: its 24-patch area between `corners`
/// (fractions; the outer corners of patch 1, 6, 24 and 19, as MC-ND16 §A.1 places them), each
/// cell bilinear in those corners, the outer `border` fraction of every cell dark ([`CHART_DARK`]).
#[derive(Debug, Clone)]
pub struct ChartPaint {
    pub corners: [[f64; 2]; 4],
    /// Each patch's 8-bit sRGB colour, patch 1 first.
    pub colours: [[u8; 3]; 24],
    pub border: f64,
}

/// The dark border between a synthetic chart's patches.
pub const CHART_DARK: [u8; 3] = [20, 20, 20];

impl SyntheticScene {
    pub fn lit_floor(
        width: u32,
        height: u32,
        left: f64,
        right: f64,
        shadow: Option<(u32, u32, u32, u32, f64)>,
        texture: bool,
    ) -> Self {
        let mut scene = Self::new(width, height);
        scene.background = [250; 3];
        scene.floor_light = Some((left, right, shadow, texture));
        scene
    }

    pub fn set_with_surroundings(width: u32, height: u32, piece: bool) -> Self {
        Self::lit_floor(width, height, 0.9, 0.9, None, true).with_surroundings(piece)
    }

    /// SC5: a dark stand at the left edge and a coloured wall at the right painted over this
    /// floor's registration features ([`SyntheticScene::with_features`]), then the piece when
    /// `piece`.
    pub fn with_surroundings(self, piece: bool) -> Self {
        let (width, height) = (self.width, self.height);
        let mut scene = self
            .with_features()
            .with_field(0, 0, 30, height, [15, 15, 15])
            .with_field(width - 180, 0, 180, height, [70, 110, 170]);
        if piece {
            scene = scene.with_piece(width / 3, height / 3, width / 3, height / 3);
        }
        scene
    }

    /// SC5: small coloured squares over the floor, so a wide plate registers to the photo.
    pub fn with_features(self) -> Self {
        let mut scene = self;
        for row in 0..10u32 {
            for col in 0..13u32 {
                let x = 48 + col * 31;
                let y = 18 + row * 36;
                let n = col.wrapping_mul(23491) ^ row.wrapping_mul(37111);
                let colour = [
                    30 + (n % 170) as u8,
                    40 + ((n / 7) % 150) as u8,
                    50 + ((n / 31) % 140) as u8,
                ];
                scene = scene.with_field(x, y, 8, 8, colour);
            }
        }
        scene
    }

    /// An empty set with a reproducible floor texture (SC2).
    pub fn textured_floor(width: u32, height: u32, seed: u64) -> Self {
        let mut scene = Self::new(width, height);
        scene.texture_seed = Some(seed);
        scene
    }

    /// Paints the masked piece over the floor texture.
    pub fn with_piece(self, x: u32, y: u32, width: u32, height: u32) -> Self {
        self.with_field(x, y, width, height, [250, 20, 20])
    }

    /// Maps the unwarped scene into the output frame with `H`.
    pub fn warped_by(mut self, h: [[f64; 3]; 3]) -> Self {
        self.scene_warp = Some(h);
        self
    }
    /// A mid-grey scene of this size from a made-up camera ("FAKE", "SCENE-1"), 35 mm, upright.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            background: [128, 128, 128],
            fields: Vec::new(),
            make: Some("FAKE".into()),
            model: Some("SCENE-1".into()),
            f35: Some(35.0),
            orientation: 1,
            surfaces: Vec::new(),
            chart: None,
            texture_seed: None,
            scene_warp: None,
            floor_light: None,
        }
    }

    /// NE18 (projection L4, L9): a mid-grey scene holding a ColorChecker whose 24-patch area has
    /// the outer corners `corners` (fractions; patch 1, 6, 24, 19). Each patch is the chart
    /// maker's reference (`reference_linear_srgb("2014")`) passed through `distortion` in linear
    /// light, then painted as 8-bit sRGB; each cell's outer `border` fraction is dark.
    pub fn chart(
        width: u32,
        height: u32,
        corners: [[f64; 2]; 4],
        distortion: [[f64; 3]; 3],
        border: f64,
    ) -> Self {
        let reference = psm_core::mechanisms::chart::reference_linear_srgb("2014")
            .expect("the 2014 edition has a reference");
        let colours = reference.map(|r| {
            [0, 1, 2].map(|i| {
                let linear = (0..3).map(|j| distortion[i][j] * r[j]).sum::<f64>();
                (to_srgb(linear) * 255.0).round() as u8
            })
        });
        let mut scene = Self::new(width, height);
        scene.chart = Some(ChartPaint {
            corners,
            colours,
            border,
        });
        scene
    }

    /// NE16: a surface seen in perspective: the quadrilateral `corners` (fractions of the scene,
    /// top-left, top-right, bottom-right, bottom-left) painted as a 2 × 2 chequer of `colours`
    /// (top-left, top-right, bottom-left, bottom-right quadrant of the surface itself), mapped
    /// through the homography of the corners, so rectifying the corners gives four equal
    /// axis-aligned quadrants.
    pub fn with_surface(mut self, corners: [[f64; 2]; 4], colours: [[u8; 3]; 4]) -> Self {
        self.surfaces.push((corners, colours));
        self
    }

    /// A field painted over what is there.
    pub fn with_field(mut self, x: u32, y: u32, width: u32, height: u32, colour: [u8; 3]) -> Self {
        self.fields.push((x, y, width, height, colour));
        self
    }

    /// The left half in one colour, the right half in another.
    pub fn two_fields(width: u32, height: u32, left: [u8; 3], right: [u8; 3]) -> Self {
        let half = width / 2;
        Self::new(width, height)
            .with_field(0, 0, half, height, left)
            .with_field(half, 0, width - half, height, right)
    }

    pub fn colour_at(&self, x: u32, y: u32) -> [u8; 3] {
        let (x, y) = if let Some(h) = self.scene_warp {
            let Some(inverse) = inverse(h) else {
                return self.background;
            };
            let point = map(inverse, [x as f64 + 0.5, y as f64 + 0.5]);
            if point[0] < 0.0
                || point[1] < 0.0
                || point[0] >= self.width as f64
                || point[1] >= self.height as f64
            {
                return self.background;
            }
            (point[0].floor() as u32, point[1].floor() as u32)
        } else {
            (x, y)
        };
        let (w, h) = (f64::from(self.width), f64::from(self.height));
        let centre = [f64::from(x) + 0.5, f64::from(y) + 0.5];
        if let Some(chart) = &self.chart {
            let corners = chart.corners.map(|c| [c[0] * w, c[1] * h]);
            if let Some([u, v]) = psm_core::mechanisms::chart::chart_uv(corners, centre)
                && (0.0..1.0).contains(&u)
                && (0.0..1.0).contains(&v)
            {
                let (cu, cv) = (u * 6.0, v * 4.0);
                let (lu, lv) = (cu.fract(), cv.fract());
                let b = chart.border;
                if lu < b || lu > 1.0 - b || lv < b || lv > 1.0 - b {
                    return CHART_DARK;
                }
                return chart.colours[cv.floor() as usize * 6 + cu.floor() as usize];
            }
        }
        for (corners, colours) in self.surfaces.iter().rev() {
            let unit = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            let Some(g) = homography(corners.map(|c| [c[0] * w, c[1] * h]), unit) else {
                continue;
            };
            let [u, v] = map(g, centre);
            if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                return colours[usize::from(v >= 0.5) * 2 + usize::from(u >= 0.5)];
            }
        }
        let texture = self
            .texture_seed
            .map(|seed| {
                let mut n = seed
                    ^ (u64::from(x / 28).wrapping_mul(0x9e3779b97f4a7c15))
                    ^ (u64::from(y / 28).wrapping_mul(0xbf58476d1ce4e5b9));
                n ^= n >> 30;
                n = n.wrapping_mul(0xbf58476d1ce4e5b9);
                n ^= n >> 27;
                n = n.wrapping_mul(0x94d049bb133111eb);
                n ^= n >> 31;
                [
                    ((n & 0x7f) as u8) + 40,
                    (((n >> 8) & 0x7f) as u8) + 40,
                    (((n >> 16) & 0x7f) as u8) + 40,
                ]
            })
            .unwrap_or(self.background);
        let texture = if let Some((left, right, shadow, tiles)) = self.floor_light {
            let t = f64::from(x) / f64::from(self.width.max(1));
            let mut value = left + (right - left) * t;
            if let Some((sx, sy, sw, sh, factor)) = shadow
                && x >= sx
                && x < sx + sw
                && y >= sy
                && y < sy + sh
            {
                value *= factor;
            }
            if tiles {
                let mut n = u64::from(x / 28).wrapping_mul(0x9E3779B97F4A7C15)
                    ^ u64::from(y / 28).wrapping_mul(0xBF58476D1CE4E5B9);
                n ^= n >> 30;
                n = n.wrapping_mul(0xBF58476D1CE4E5B9);
                n ^= n >> 27;
                value *= [0.76, 0.84, 0.93, 1.0][(n & 3) as usize];
            }
            let byte = (to_srgb(value.clamp(0.0, 1.0)) * 255.0).round() as u8;
            [byte; 3]
        } else {
            texture
        };
        self.fields
            .iter()
            .rev()
            .find(|(fx, fy, fw, fh, _)| x >= *fx && x < fx + fw && y >= *fy && y < fy + fh)
            .map_or(texture, |field| field.4)
    }

    /// Writes `<dir>/<name>.ARW` (a PNG and its trailer) and returns the path.
    pub fn write(&self, dir: &Path, name: &str) -> Result<PathBuf> {
        let inverse_warp = self.scene_warp.and_then(inverse);
        let mut unwarped = self.clone();
        unwarped.scene_warp = None;
        let image = RgbaImage::from_fn(self.width, self.height, |x, y| {
            let colour = if let Some(h) = inverse_warp {
                let p = map(h, [x as f64 + 0.5, y as f64 + 0.5]);
                if p[0] < 0.0
                    || p[1] < 0.0
                    || p[0] >= self.width as f64
                    || p[1] >= self.height as f64
                {
                    self.background
                } else {
                    unwarped.colour_at(p[0].floor() as u32, p[1].floor() as u32)
                }
            } else {
                unwarped.colour_at(x, y)
            };
            let [r, g, b] = colour;
            Rgba([r, g, b, 255])
        });
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .map_err(invalid)?;
        let mut bytes = with_exif_chunk(
            bytes,
            &scene_exif(self.make.as_deref(), self.model.as_deref()),
        );
        bytes.extend_from_slice(TRAILER);
        let facts = json!({
            "make": self.make,
            "model": self.model,
            "f35": self.f35,
            "orientation": self.orientation,
            "background": self.background,
            "textured": self.texture_seed.is_some() || self.floor_light.is_some(),
        });
        bytes.extend_from_slice(facts.to_string().as_bytes());
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("{name}.ARW"));
        std::fs::write(&path, bytes)?;
        Ok(path)
    }
}

/// NE16: the frame warped by `warp` (inverse nearest-neighbour mapping: each output pixel takes
/// the source pixel nearest to `H⁻¹` of its centre; outside the source it stays transparent
/// black) and the source position of every output pixel.
fn warped(
    frame: LinearFrame,
    warp: &psm_core::domain::develop::Warp,
) -> Result<(LinearFrame, Vec<Point>)> {
    let inverse =
        inverse(warp.h).ok_or_else(|| invalid("the perspective transform is singular"))?;
    let LinearPixels::Rgba16Unorm(source) = &frame.pixels else {
        return Err(invalid("the fake engine makes Rgba16Unorm frames"));
    };
    let (sw, sh) = (i64::from(frame.width), i64::from(frame.height));
    let (w, h) = (warp.width as usize, warp.height as usize);
    let mut pixels = vec![0u16; w * h * 4];
    let mut sources = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let at = map(inverse, [x as f64 + 0.5, y as f64 + 0.5]);
            sources.push(at);
            let (sx, sy) = (at[0].floor() as i64, at[1].floor() as i64);
            if (0..sw).contains(&sx) && (0..sh).contains(&sy) {
                let from = ((sy * sw + sx) * 4) as usize;
                let to = (y * w + x) * 4;
                pixels[to..to + 4].copy_from_slice(&source[from..from + 4]);
            }
        }
    }
    Ok((
        LinearFrame {
            width: warp.width,
            height: warp.height,
            pixels: LinearPixels::Rgba16Unorm(pixels),
            white_balance: frame.white_balance,
        },
        sources,
    ))
}

/// A scene file's PNG bytes and its facts.
fn read_scene(path: &Path) -> Result<(Vec<u8>, SceneFacts)> {
    let mut bytes = std::fs::read(path)?;
    let at = bytes
        .windows(TRAILER.len())
        .rposition(|window| window == TRAILER)
        .ok_or_else(|| invalid(format!("not a synthetic scene: {}", path.display())))?;
    let facts: Value = serde_json::from_slice(&bytes[at + TRAILER.len()..]).map_err(invalid)?;
    let text = |key: &str| facts[key].as_str().map(str::to_owned);
    let channel = |i: usize| facts["background"][i].as_u64().unwrap_or(0) as u8;
    let facts = SceneFacts {
        make: text("make"),
        model: text("model"),
        f35: facts["f35"].as_f64(),
        orientation: facts["orientation"].as_u64().unwrap_or(1) as u32,
        background: [channel(0), channel(1), channel(2)],
        textured: facts["textured"].as_bool().unwrap_or(false),
    };
    bytes.truncate(at);
    Ok((bytes, facts))
}

fn decode(png: &[u8]) -> Result<RgbaImage> {
    Ok(image::load_from_memory_with_format(png, ImageFormat::Png)
        .map_err(invalid)?
        .to_rgba8())
}

/// Nearest-pixel scale so the long edge is `long` (never enlarged).
fn scaled_to(image: RgbaImage, long: u32) -> RgbaImage {
    let edge = image.width().max(image.height());
    if edge <= long {
        return image;
    }
    let size = |side: u32| {
        ((u64::from(side) * u64::from(long) + u64::from(edge) / 2) / u64::from(edge)).max(1) as u32
    };
    let (width, height) = (size(image.width()), size(image.height()));
    RgbaImage::from_fn(width, height, |x, y| {
        let sx = (u64::from(x) * u64::from(image.width()) / u64::from(width)) as u32;
        let sy = (u64::from(y) * u64::from(image.height()) / u64::from(height)) as u32;
        *image.get_pixel(sx, sy)
    })
}

fn to_linear(value: f64) -> f64 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn to_srgb(value: f64) -> f64 {
    let value = value.clamp(0.0, 1.0);
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

fn number(recipe: &psm_core::domain::develop::Layer, id: &str) -> Option<f64> {
    recipe.get(id).and_then(|value| value.as_f64())
}

/// Holds calls until released.
#[derive(Default)]
struct Gate {
    held: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn wait(&self) {
        let mut held = lock(&self.held);
        while *held {
            held = self
                .changed
                .wait(held)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
    fn set(&self, held: bool) {
        *lock(&self.held) = held;
        self.changed.notify_all();
    }
}

/// The deterministic engine of master plan §4.9. Identity `{adapter: 1, raw_decoder: "fake-1",
/// vision: "fake-1", os_build: <settable>}`.
pub struct FakeDevelopEngine {
    os_build: Mutex<String>,
    started: Mutex<Vec<DevelopRequest>>,
    calls: Mutex<Vec<(DevelopRequest, FinishRequest)>>,
    developing: Mutex<Option<DevelopRequest>>,
    fail_next: Mutex<Option<Error>>,
    warm_ups: Mutex<usize>,
    warm_gate: Gate,
    develop_gate: Gate,
}

impl Default for FakeDevelopEngine {
    fn default() -> Self {
        Self {
            os_build: Mutex::new("25F84".into()),
            started: Mutex::default(),
            calls: Mutex::default(),
            developing: Mutex::default(),
            fail_next: Mutex::default(),
            warm_ups: Mutex::default(),
            warm_gate: Gate::default(),
            develop_gate: Gate::default(),
        }
    }
}

impl FakeDevelopEngine {
    /// Every finished render's two requests, in the order the engine served them.
    pub fn calls(&self) -> Vec<(DevelopRequest, FinishRequest)> {
        lock(&self.calls).clone()
    }
    /// Every `develop` call, recorded when it begins (before a hold).
    pub fn started(&self) -> Vec<DevelopRequest> {
        lock(&self.started).clone()
    }
    pub fn warm_ups(&self) -> usize {
        *lock(&self.warm_ups)
    }
    pub fn set_os_build(&self, build: &str) {
        *lock(&self.os_build) = build.into();
    }
    /// The next `develop` call fails with this error.
    pub fn fail_next(&self, error: Error) {
        *lock(&self.fail_next) = Some(error);
    }
    /// `warm_up` waits until [`Self::release_warm_up`].
    pub fn hold_warm_up(&self) {
        self.warm_gate.set(true);
    }
    pub fn release_warm_up(&self) {
        self.warm_gate.set(false);
    }
    /// `develop` calls are recorded as started, then wait until [`Self::release`].
    pub fn hold(&self) {
        self.develop_gate.set(true);
    }
    pub fn release(&self) {
        self.develop_gate.set(false);
    }
}

impl DevelopEngine for FakeDevelopEngine {
    fn identity(&self) -> Result<EngineIdentity> {
        Ok(engine_identity_canonical(
            1,
            "fake-1",
            "fake-1",
            &lock(&self.os_build),
        ))
    }

    fn warm_up(&self) -> Result<()> {
        self.warm_gate.wait();
        *lock(&self.warm_ups) += 1;
        Ok(())
    }

    fn raw_info(&self, raw: &Path) -> Result<RawInfo> {
        let (png, facts) = read_scene(raw)?;
        let (width, height) = ImageReader::with_format(Cursor::new(png), ImageFormat::Png)
            .into_dimensions()
            .map_err(invalid)?;
        Ok(RawInfo {
            width,
            height,
            orientation: facts.orientation,
            make: facts.make,
            model: facts.model,
            f35: facts.f35,
            as_shot_temperature: Some(5500.0),
            as_shot_tint: Some(0.0),
        })
    }

    fn develop(&self, request: &DevelopRequest) -> Result<LinearFrame> {
        lock(&self.started).push(request.clone());
        self.develop_gate.wait();
        if let Some(error) = lock(&self.fail_next).take() {
            return Err(error);
        }
        let (png, _) = read_scene(&request.raw)?;
        let mut image = decode(&png)?;
        if request.purpose == RenderPurpose::Preview {
            image = scaled_to(image, PREVIEW_LONG_EDGE);
        }
        let layer = &request.recipe.develop;
        let gain = 2f64.powf(number(layer, "exposure").unwrap_or(0.0) / 100.0);
        let temperature = number(layer, "temperature").map(|k| k / 5500.0);
        let green = 1.0 - number(layer, "tint").unwrap_or(0.0) / 1000.0;
        let factors = [
            gain * temperature.unwrap_or(1.0),
            gain * green,
            gain / temperature.unwrap_or(1.0),
        ];
        let mut pixels = Vec::with_capacity(image.as_raw().len());
        for pixel in image.pixels() {
            for (channel, factor) in factors.iter().enumerate() {
                let linear = to_linear(f64::from(pixel[channel]) / 255.0) * factor;
                pixels.push((linear.clamp(0.0, 1.0) * 65535.0).round() as u16);
            }
            pixels.push(u16::MAX);
        }
        *lock(&self.developing) = Some(request.clone());
        Ok(LinearFrame {
            width: image.width(),
            height: image.height(),
            pixels: LinearPixels::Rgba16Unorm(pixels),
            white_balance: (
                number(layer, "temperature").unwrap_or(5500.0) as i64,
                number(layer, "tint").unwrap_or(0.0) as i64,
            ),
        })
    }

    fn finish(&self, frame: LinearFrame, request: &FinishRequest) -> Result<Finished> {
        let source_size = (frame.width, frame.height);
        // NE16: the warp comes first; `sources` keeps each output pixel's source position.
        let (frame, sources) = match &request.warp {
            Some(warp) => {
                let (frame, sources) = warped(frame, warp)?;
                (frame, Some(sources))
            }
            None => (frame, None),
        };
        let LinearPixels::Rgba16Unorm(linear) = frame.pixels else {
            return Err(invalid("the fake engine makes Rgba16Unorm frames"));
        };
        let layer = &request.recipe.develop;
        let brightness = 1.0 + number(layer, "brightness").unwrap_or(0.0) / 100.0;
        let saturation = 1.0 + number(layer, "saturation").unwrap_or(0.0) / 100.0;
        let offset: f64 = layer
            .iter()
            .filter(|(id, _)| {
                !matches!(
                    id.as_str(),
                    "exposure" | "temperature" | "tint" | "brightness" | "saturation"
                )
            })
            .filter_map(|(_, value)| value.as_i64())
            .map(|value| value as f64 * 16.0 / 65535.0)
            .sum();
        let mut out8 = Vec::new();
        let mut out16 = Vec::new();
        for (index, pixel) in linear.as_chunks::<4>().0.iter().enumerate() {
            let rgb: Vec<f64> = pixel[..3]
                .iter()
                .map(|v| f64::from(*v) / 65535.0 * brightness)
                .collect();
            let mean = rgb.iter().sum::<f64>() / 3.0;
            let weight = request.mask.as_ref().map_or(0.0, |input| {
                let mask = &input.mask;
                let (mx, my) = match &sources {
                    None => {
                        let x = index as u32 % frame.width;
                        let y = index as u32 / frame.width;
                        (
                            (x as u64 * mask.width as u64 / frame.width as u64) as i64,
                            (y as u64 * mask.height as u64 / frame.height as u64) as i64,
                        )
                    }
                    Some(sources) => (
                        (sources[index][0] * f64::from(mask.width) / f64::from(source_size.0))
                            .floor() as i64,
                        (sources[index][1] * f64::from(mask.height) / f64::from(source_size.1))
                            .floor() as i64,
                    ),
                };
                if mx < 0 || my < 0 || mx >= i64::from(mask.width) || my >= i64::from(mask.height) {
                    0.0
                } else {
                    f64::from(mask.pixels[(my as u32 * mask.width + mx as u32) as usize]) / 255.0
                }
            });
            let local = |layer: &psm_core::domain::develop::Layer, value: f64, mean: f64| {
                let gain = 2f64.powf(number(layer, "exposure").unwrap_or(0.0) / 100.0);
                let bright = 1.0 + number(layer, "brightness").unwrap_or(0.0) / 100.0;
                let sat = 1.0 + number(layer, "saturation").unwrap_or(0.0) / 100.0;
                let balance = layer
                    .get("colour_balance")
                    .and_then(|v| v.get("midtones"))
                    .and_then(Value::as_array)
                    .and_then(|v| v.first())
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
                    / 400.0;
                mean + (value * gain * bright - mean) * sat + balance
            };
            for value in rgb {
                let global = mean + (value - mean) * saturation + offset;
                let sub = local(&request.recipe.subject, global, mean);
                let back = local(&request.recipe.background, global, mean);
                let encoded = to_srgb(if request.mask.is_some() {
                    sub * weight + back * (1.0 - weight)
                } else {
                    global
                });
                match request.purpose {
                    RenderPurpose::Preview => out8.push((encoded * 255.0).round() as u8),
                    RenderPurpose::Output => out16.push((encoded * 65535.0).round() as u16),
                }
            }
            match request.purpose {
                RenderPurpose::Preview => out8.push(u8::MAX),
                RenderPurpose::Output => out16.push(u16::MAX),
            }
        }
        let develop = lock(&self.developing)
            .take()
            .ok_or_else(|| invalid("finish without develop"))?;
        lock(&self.calls).push((develop, request.clone()));
        Ok(Finished {
            width: frame.width,
            height: frame.height,
            pixels: match request.purpose {
                RenderPurpose::Preview => FinishedPixels::Rgba8(out8),
                RenderPurpose::Output => FinishedPixels::Rgba16(out16),
            },
        })
    }
}

/// The fake analysis of master plan §4.9: the rendition is the scene scaled to 2560 on the long
/// edge; the Subject mask is every pixel that differs from the scene's background colour.
#[derive(Default)]
pub struct FakeAnalysis {
    background: Mutex<Option<([u8; 3], bool)>>,
    calls: Mutex<usize>,
    failing: Mutex<bool>,
}

impl FakeAnalysis {
    pub fn calls(&self) -> usize {
        *lock(&self.calls)
    }
    pub fn fail_all(&self) {
        *lock(&self.failing) = true;
    }
}

impl Analysis for FakeAnalysis {
    fn rendition(&self, raw: &Path) -> Result<AnalysisRendition> {
        let (png, facts) = read_scene(raw)?;
        let image = decode(&png)?;
        let long = image.width().max(image.height()).max(1);
        let size = |side: u32| {
            ((u64::from(side) * u64::from(PREVIEW_LONG_EDGE) + u64::from(long) / 2)
                / u64::from(long))
            .max(1) as u32
        };
        let (width, height) = (size(image.width()), size(image.height()));
        let scaled = RgbaImage::from_fn(width, height, |x, y| {
            let sx = (u64::from(x) * u64::from(image.width()) / u64::from(width)) as u32;
            let sy = (u64::from(y) * u64::from(image.height()) / u64::from(height)) as u32;
            *image.get_pixel(sx, sy)
        });
        *lock(&self.background) = Some((facts.background, facts.textured));
        Ok(AnalysisRendition {
            width,
            height,
            pixels: scaled.into_raw(),
        })
    }

    fn subject_mask(&self, rendition: &AnalysisRendition) -> Result<Mask> {
        *lock(&self.calls) += 1;
        if *lock(&self.failing) {
            return Err(invalid("analysis failed"));
        }
        let (background, textured) =
            lock(&self.background).ok_or_else(|| invalid("no rendition yet"))?;
        Ok(Mask {
            width: rendition.width,
            height: rendition.height,
            pixels: rendition
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .map(|pixel| {
                    if (textured && pixel[..3] != [250, 20, 20])
                        || (!textured && pixel[..3] == background)
                    {
                        0
                    } else {
                        255
                    }
                })
                .collect(),
        })
    }
}
