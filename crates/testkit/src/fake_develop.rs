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
//! So equal recipes give equal pixels and a different recipe gives different pixels.
use image::{ImageFormat, ImageReader, Rgba, RgbaImage};
use psm_core::{
    Error, Result,
    domain::develop::{
        AnalysisRendition, DevelopRequest, EngineIdentity, FinishRequest, Finished, FinishedPixels,
        LinearFrame, LinearPixels, Mask, PREVIEW_LONG_EDGE, RawInfo, RenderPurpose,
    },
    mechanisms::develop::engine_identity_canonical,
    ports::develop::{Analysis, DevelopEngine},
};
use serde_json::{Value, json};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
    sync::{Condvar, Mutex, MutexGuard},
};

const TRAILER: &[u8] = b"\nPSM-SYNTHETIC-SCENE\n";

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
}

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
}

impl SyntheticScene {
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
        }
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
        self.fields
            .iter()
            .rev()
            .find(|(fx, fy, fw, fh, _)| x >= *fx && x < fx + fw && y >= *fy && y < fy + fh)
            .map_or(self.background, |field| field.4)
    }

    /// Writes `<dir>/<name>.ARW` (a PNG and its trailer) and returns the path.
    pub fn write(&self, dir: &Path, name: &str) -> Result<PathBuf> {
        let image = RgbaImage::from_fn(self.width, self.height, |x, y| {
            let [r, g, b] = self.colour_at(x, y);
            Rgba([r, g, b, 255])
        });
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .map_err(invalid)?;
        bytes.extend_from_slice(TRAILER);
        let facts = json!({
            "make": self.make,
            "model": self.model,
            "f35": self.f35,
            "orientation": self.orientation,
            "background": self.background,
        });
        bytes.extend_from_slice(facts.to_string().as_bytes());
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("{name}.ARW"));
        std::fs::write(&path, bytes)?;
        Ok(path)
    }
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
                let x = index as u32 % frame.width;
                let y = index as u32 / frame.width;
                let mx = (x as u64 * mask.width as u64 / frame.width as u64) as u32;
                let my = (y as u64 * mask.height as u64 / frame.height as u64) as u32;
                f64::from(mask.pixels[(my * mask.width + mx) as usize]) / 255.0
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
    background: Mutex<Option<[u8; 3]>>,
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
        *lock(&self.background) = Some(facts.background);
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
        let background = lock(&self.background).ok_or_else(|| invalid("no rendition yet"))?;
        Ok(Mask {
            width: rendition.width,
            height: rendition.height,
            pixels: rendition
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .map(|pixel| if pixel[..3] == background { 0 } else { 255 })
                .collect(),
        })
    }
}
