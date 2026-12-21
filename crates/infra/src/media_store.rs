//! The two render caches of 10D MC-28 in app storage: masters (`masters/<pk[0..2]>/<pk>/
//! master-<adjusted_gen>.tif`, one per RAW, the previous generation deleted on commit) and outputs
//! (`outputs/<pk[0..2]>/<pk>/<uid12>-<slot>-g<g>-r<rev>-<format_key>.jpg`, the name being the cache
//! key). Plain file helpers; core decides when they are used. NE4: the native preview files of
//! MC-ND10 §2 (`previews/<pk[0..2]>/<pk>/native-<uid12>-<render12>.jpg` and `…-thumb.jpg`). NE13:
//! the native output name `<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg` and, beside each
//! native output, `<same name>.engine.json` (the engine identity it was rendered with, MC-ND11 §2).

use crate::paths::AppPaths;
use psm_core::{
    Error, Result,
    domain::{
        composition::OutputSlot,
        develop::{AnalysisRendition, Finished, FinishedPixels, Mask},
        output::slot_name,
    },
    mechanisms::arrival::path_key,
    ports::{
        develop::{DerivedStore, NativePreviewStore},
        images::{MasterStore, OutputStore},
    },
};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

fn folder(paths: &AppPaths, kind: &str, raw: &str) -> PathBuf {
    let key = path_key(raw);
    paths.root.join(kind).join(&key[..2]).join(key)
}

fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

pub struct MasterFiles(pub AppPaths);
impl MasterStore for MasterFiles {
    fn path(&self, raw: &str, adjusted_gen: i64) -> PathBuf {
        folder(&self.0, "masters", raw).join(format!("master-{adjusted_gen}.tif"))
    }
    fn commit(&self, raw: &str, adjusted_gen: i64, source: &Path) -> Result<PathBuf> {
        let dest = self.path(raw, adjusted_gen);
        let dir = dest.parent().map(Path::to_path_buf).unwrap_or_default();
        fs::create_dir_all(&dir)?;
        let temp = dir.join(format!(".master-{adjusted_gen}-{}.tmp", std::process::id()));
        fs::copy(source, &temp)?;
        fs::rename(&temp, &dest)?;
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if path != dest && name.starts_with("master-") && name.ends_with(".tif") {
                remove_file(&path)?;
            }
        }
        // Capture One's copy in its output folder has served its purpose (361 MB per 61 MP
        // master); the RAW and the committed master are untouched.
        if let Err(error) = remove_file(source) {
            tracing::warn!(%error, source = %source.display(), "editor master output not removed");
        }
        Ok(dest)
    }
    fn remove_all(&self, raw: &str) -> Result<()> {
        match fs::remove_dir_all(folder(&self.0, "masters", raw)) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }
}

/// The engine record kept beside a native output (`<output name without .jpg>.engine.json`).
const ENGINE_SUFFIX: &str = ".engine.json";

fn engine_record(dest: &Path) -> PathBuf {
    dest.with_extension("engine.json")
}

/// NE13 core mechanism (MC-ND10 §2): the file name of a native photo's output.
pub fn native_output_name(
    uid12: &str,
    slot: OutputSlot,
    render12: &str,
    revision: i64,
    format_key: &str,
) -> String {
    format!(
        "{uid12}-{}-h{render12}-r{revision}-{format_key}.jpg",
        slot_name(slot)
    )
}

pub struct OutputFiles(pub AppPaths);
impl OutputStore for OutputFiles {
    fn path(
        &self,
        raw: &str,
        uid12: &str,
        slot: OutputSlot,
        adjusted_gen: i64,
        revision: i64,
        format_key: &str,
    ) -> PathBuf {
        folder(&self.0, "outputs", raw).join(format!(
            "{uid12}-{}-g{adjusted_gen}-r{revision}-{format_key}.jpg",
            slot_name(slot)
        ))
    }
    fn native_path(
        &self,
        raw: &str,
        uid12: &str,
        slot: OutputSlot,
        render12: &str,
        revision: i64,
        format_key: &str,
    ) -> PathBuf {
        folder(&self.0, "outputs", raw).join(native_output_name(
            uid12, slot, render12, revision, format_key,
        ))
    }
    fn record_engine(&self, dest: &Path, engine: &str) -> Result<()> {
        let record = engine_record(dest);
        let temp = record.with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&temp, engine)?;
        fs::rename(&temp, &record)?;
        Ok(())
    }
    fn engine_of(&self, dest: &Path) -> Option<String> {
        fs::read_to_string(engine_record(dest)).ok()
    }
    fn commit(&self, dest: &Path, temp: &Path) -> Result<()> {
        if let Some(dir) = dest.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::rename(temp, dest)?;
        Ok(())
    }
    fn prune(&self, raw: &str, uid12: &str, keep: &Path) -> Result<()> {
        let key_of = |name: &str| -> Option<String> {
            let rest = name.strip_prefix(&format!("{uid12}-"))?;
            let rest = rest
                .strip_suffix(ENGINE_SUFFIX)
                .or_else(|| rest.strip_suffix(".jpg"))?;
            let (_, key) = rest.split_once('-')?;
            Some(key.to_string())
        };
        let keep_name = keep.file_name().unwrap_or_default().to_string_lossy();
        let Some(keep_key) = key_of(&keep_name) else {
            return Ok(());
        };
        let dir = folder(&self.0, "outputs", raw);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        for entry in entries {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if let Some(key) = key_of(&name)
                && key != keep_key
            {
                remove_file(&path)?;
            }
        }
        Ok(())
    }
}

/// The long edge of a native preview's thumbnail (the app's thumbnails are 640 px, P28).
pub const NATIVE_THUMBNAIL_LONG_EDGE: u32 = 640;
/// JPEG quality of a native preview and of its thumbnail.
pub const NATIVE_PREVIEW_QUALITY: u8 = 90;

/// MC-ND10 §2: a native preview and its thumbnail per photo row and render key (PC-6: written
/// here from the engine's pixels, temp + rename).
pub struct NativePreviewFiles(pub AppPaths);

/// One 8-bit Subject mask per RAW and analysis key (MC-ND12 §3).
pub struct DerivedFiles(pub AppPaths);

impl DerivedStore for DerivedFiles {
    fn mask_path(&self, raw: &str, key12: &str) -> PathBuf {
        folder(&self.0, "derived", raw).join(format!("mask-subject-{key12}.png"))
    }

    fn mask(&self, raw: &str, key12: &str) -> Result<Option<Mask>> {
        let path = self.mask_path(raw, key12);
        if !path.is_file() {
            return Ok(None);
        }
        let image = image::open(&path)
            .map_err(|error| Error::InvalidData(format!("{}: {error}", path.display())))?
            .into_luma8();
        Ok(Some(Mask {
            width: image.width(),
            height: image.height(),
            pixels: image.into_raw(),
        }))
    }

    fn write_mask(&self, raw: &str, key12: &str, mask: &Mask) -> Result<PathBuf> {
        let path = self.mask_path(raw, key12);
        let image = image::GrayImage::from_raw(mask.width, mask.height, mask.pixels.clone())
            .ok_or_else(|| Error::InvalidData("mask pixels do not match their size".into()))?;
        let dir = path.parent().expect("mask path has a folder");
        fs::create_dir_all(dir)?;
        let temp = dir.join(format!(".mask-subject-{key12}-{}.png", std::process::id()));
        image
            .save_with_format(&temp, image::ImageFormat::Png)
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        fs::rename(&temp, &path)?;
        Ok(path)
    }
}

/// SC4 (master plan §4.5; MC-SR10 §1, MC-ND12 §1): the photo's analysis rendition
/// (`analysis-<key12>.png`, RGBA8) and its decision files (`cleanup-<key12>.json`, named by the
/// decision key) beside its mask. Written temp + rename (PC-6).
impl DerivedFiles {
    pub fn shadow_path(&self, raw: &str, key12: &str) -> PathBuf {
        folder(&self.0, "derived", raw).join(format!("cleanup-{key12}-shadow.png"))
    }

    pub fn write_shadow(
        &self,
        raw: &str,
        key12: &str,
        width: u32,
        height: u32,
        words: &[u16],
    ) -> Result<Vec<u8>> {
        let image = image::ImageBuffer::<image::Luma<u16>, Vec<u16>>::from_raw(
            width,
            height,
            words.to_vec(),
        )
        .ok_or_else(|| Error::InvalidData("shadow field does not match its size".into()))?;
        let path = self.shadow_path(raw, key12);
        fs::create_dir_all(path.parent().expect("shadow folder"))?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        image
            .save_with_format(&temp, image::ImageFormat::Png)
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        fs::rename(&temp, &path)?;
        fs::read(&path).map_err(Into::into)
    }

    pub fn read_shadow(&self, raw: &str, key12: &str) -> Result<Option<(Vec<u16>, Vec<u8>)>> {
        let path = self.shadow_path(raw, key12);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .into_luma16();
        Ok(Some((image.into_raw(), bytes)))
    }
    pub fn analysis_path(&self, raw: &str, key12: &str) -> PathBuf {
        folder(&self.0, "derived", raw).join(format!("analysis-{key12}.png"))
    }

    pub fn read_analysis(&self, raw: &str, key12: &str) -> Result<Option<AnalysisRendition>> {
        let path = self.analysis_path(raw, key12);
        if !path.is_file() {
            return Ok(None);
        }
        let image = image::open(&path)
            .map_err(|error| Error::InvalidData(format!("{}: {error}", path.display())))?
            .into_rgba8();
        Ok(Some(AnalysisRendition {
            width: image.width(),
            height: image.height(),
            pixels: image.into_raw(),
        }))
    }

    pub fn write_analysis(&self, raw: &str, key12: &str, image: &AnalysisRendition) -> Result<()> {
        let path = self.analysis_path(raw, key12);
        let rgba = image::RgbaImage::from_raw(image.width, image.height, image.pixels.clone())
            .ok_or_else(|| Error::InvalidData("analysis pixels do not match their size".into()))?;
        let dir = path.parent().expect("analysis path has a folder");
        fs::create_dir_all(dir)?;
        let temp = dir.join(format!(".analysis-{key12}-{}.png", std::process::id()));
        rgba.save_with_format(&temp, image::ImageFormat::Png)
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        fs::rename(&temp, &path)?;
        Ok(())
    }

    /// The decision file of a decision key (`cleanup-<key12>.json`).
    pub fn decisions_path(&self, raw: &str, key12: &str) -> PathBuf {
        folder(&self.0, "derived", raw).join(format!("cleanup-{key12}.json"))
    }

    /// The decision file's bytes, `None` when it is not there.
    pub fn read_decisions(&self, raw: &str, key12: &str) -> Result<Option<Vec<u8>>> {
        match fs::read(self.decisions_path(raw, key12)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub fn write_decisions(&self, raw: &str, key12: &str, bytes: &[u8]) -> Result<PathBuf> {
        let path = self.decisions_path(raw, key12);
        let dir = path.parent().expect("decision path has a folder");
        fs::create_dir_all(dir)?;
        let temp = dir.join(format!(".cleanup-{key12}-{}.json", std::process::id()));
        fs::write(&temp, bytes)?;
        fs::rename(&temp, &path)?;
        Ok(path)
    }
}

impl NativePreviewFiles {
    pub fn preview_path(&self, raw: &str, uid12: &str, render12: &str) -> PathBuf {
        folder(&self.0, "previews", raw).join(format!("native-{uid12}-{render12}.jpg"))
    }
    pub fn thumbnail_path(&self, raw: &str, uid12: &str, render12: &str) -> PathBuf {
        folder(&self.0, "previews", raw).join(format!("native-{uid12}-{render12}-thumb.jpg"))
    }
}

/// sRGB RGB8 of the engine's finished pixels (alpha dropped; a 16-bit result keeps its high byte).
fn rgb8(finished: &Finished) -> Result<image::RgbImage> {
    let pixels: Vec<u8> = match &finished.pixels {
        FinishedPixels::Rgba8(values) => values
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect(),
        FinishedPixels::Rgba16(values) => values
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [(p[0] >> 8) as u8, (p[1] >> 8) as u8, (p[2] >> 8) as u8])
            .collect(),
    };
    image::RgbImage::from_raw(finished.width, finished.height, pixels)
        .ok_or_else(|| Error::InvalidData("finished pixels do not match their size".into()))
}

/// One JPEG under `dest`, written to a temporary name beside it and renamed into place.
fn write_jpeg(image: &image::RgbImage, dest: &Path) -> Result<()> {
    let dir = dest.parent().map(Path::to_path_buf).unwrap_or_default();
    fs::create_dir_all(&dir)?;
    let name = dest.file_name().unwrap_or_default().to_string_lossy();
    let temp = dir.join(format!(".{name}-{}.tmp", std::process::id()));
    let written = (|| -> Result<()> {
        let file = fs::File::create(&temp)?;
        let mut writer = std::io::BufWriter::new(file);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, NATIVE_PREVIEW_QUALITY)
            .encode_image(image)
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        std::io::Write::flush(&mut writer)?;
        Ok(())
    })();
    if let Err(error) = written {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    fs::rename(&temp, dest)?;
    Ok(())
}

impl NativePreviewStore for NativePreviewFiles {
    fn write(
        &self,
        raw: &str,
        uid12: &str,
        render12: &str,
        finished: &Finished,
    ) -> Result<(PathBuf, PathBuf)> {
        let preview = self.preview_path(raw, uid12, render12);
        let thumbnail = self.thumbnail_path(raw, uid12, render12);
        let image = rgb8(finished)?;
        write_jpeg(&image, &preview)?;
        let long = image.width().max(image.height());
        let small = if long > NATIVE_THUMBNAIL_LONG_EDGE {
            image::DynamicImage::ImageRgb8(image)
                .resize(
                    NATIVE_THUMBNAIL_LONG_EDGE,
                    NATIVE_THUMBNAIL_LONG_EDGE,
                    image::imageops::FilterType::Lanczos3,
                )
                .to_rgb8()
        } else {
            image
        };
        if let Err(error) = write_jpeg(&small, &thumbnail) {
            let _ = remove_file(&preview);
            return Err(error);
        }
        Ok((preview, thumbnail))
    }
    fn remove(&self, path: &Path) -> Result<()> {
        remove_file(path)
    }
}

/// SC1 (book `10M` MC-SR7 §4; master plan §4.5): the plates' copies in app storage. A plate's
/// `file` is relative to the data folder (`plates/<set_id>/<plate_id>.<ext>`). The RAW is copied
/// to a temporary name beside the target, its SHA-256 checked, then renamed into place; the RAW
/// itself stays where it arrived (H2).
pub struct PlateFiles(pub AppPaths);

impl PlateFiles {
    pub fn path(&self, file: &str) -> PathBuf {
        self.0.root.join(file)
    }

    pub fn analysis_path(&self, plate: &psm_core::domain::studio::Plate, key12: &str) -> PathBuf {
        self.path(&plate.file)
            .with_file_name(format!("{}-analysis-{key12}.png", plate.id))
    }
    pub fn mask_path(&self, plate: &psm_core::domain::studio::Plate, key12: &str) -> PathBuf {
        self.path(&plate.file)
            .with_file_name(format!("{}-mask-{key12}.png", plate.id))
    }
    pub fn write_analysis(
        &self,
        plate: &psm_core::domain::studio::Plate,
        key12: &str,
        image: &AnalysisRendition,
        mask: &Mask,
    ) -> Result<()> {
        let rgba = image::RgbaImage::from_raw(image.width, image.height, image.pixels.clone())
            .ok_or_else(|| Error::InvalidData("plate analysis pixels do not match size".into()))?;
        let gray = image::GrayImage::from_raw(mask.width, mask.height, mask.pixels.clone())
            .ok_or_else(|| Error::InvalidData("plate mask pixels do not match size".into()))?;
        for (path, data) in [
            (
                self.analysis_path(plate, key12),
                image::DynamicImage::ImageRgba8(rgba),
            ),
            (
                self.mask_path(plate, key12),
                image::DynamicImage::ImageLuma8(gray),
            ),
        ] {
            fs::create_dir_all(path.parent().expect("plate folder"))?;
            let temp = path.with_extension(format!("{}.tmp", std::process::id()));
            data.save_with_format(&temp, image::ImageFormat::Png)
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            fs::rename(temp, path)?;
        }
        Ok(())
    }
    pub fn read_analysis(
        &self,
        plate: &psm_core::domain::studio::Plate,
        key12: &str,
    ) -> Result<Option<(AnalysisRendition, Mask)>> {
        let (a, m) = (
            self.analysis_path(plate, key12),
            self.mask_path(plate, key12),
        );
        if !a.exists() || !m.exists() {
            return Ok(None);
        }
        let a = image::open(a)
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .into_rgba8();
        let m = image::open(m)
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .into_luma8();
        Ok(Some((
            AnalysisRendition {
                width: a.width(),
                height: a.height(),
                pixels: a.into_raw(),
            },
            Mask {
                width: m.width(),
                height: m.height(),
                pixels: m.into_raw(),
            },
        )))
    }

    /// Copies `source` to the plate's `file` unless that file already holds `raw_hash` (a copy
    /// interrupted before its rename leaves only the temporary file, which is replaced). Returns
    /// the target and whether this call wrote it. A copy whose hash differs is removed and
    /// refused (`InvalidData`), and nothing is renamed.
    pub fn copy_in(&self, source: &Path, file: &str, raw_hash: &str) -> Result<(PathBuf, bool)> {
        let target = self.path(file);
        if target.is_file() && psm_core::mechanisms::hash::sha256_file(&target)? == raw_hash {
            return Ok((target, false));
        }
        let dir = target
            .parent()
            .ok_or_else(|| Error::InvalidData(format!("plate file {file} has no folder")))?;
        fs::create_dir_all(dir)?;
        let name = target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let temp = dir.join(format!(".{name}.part"));
        fs::copy(source, &temp)?;
        let copied = psm_core::mechanisms::hash::sha256_file(&temp)?;
        if copied != raw_hash {
            let _ = fs::remove_file(&temp);
            return Err(Error::InvalidData(format!(
                "plate copy of {} does not match its hash",
                source.display()
            )));
        }
        fs::rename(&temp, &target)?;
        Ok((target, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NE13 core mechanism (MC-ND10 §2): the native output name carries the photo row's uid12,
    /// the slot, `h` + the output render key's 12 characters, the composition revision and the
    /// format key; each of them changes the name.
    #[test]
    fn mc_nd10_native_output_name() {
        let name = native_output_name(
            "0a1b2c3d4e5f",
            OutputSlot::Single,
            "abcdef012345",
            3,
            "jpeg-2048-q90",
        );
        assert_eq!(
            name,
            "0a1b2c3d4e5f-single-habcdef012345-r3-jpeg-2048-q90.jpg"
        );
        for other in [
            native_output_name(
                "0a1b2c3d4e5f",
                OutputSlot::Left,
                "abcdef012345",
                3,
                "jpeg-2048-q90",
            ),
            native_output_name(
                "0a1b2c3d4e5f",
                OutputSlot::Single,
                "abcdef012346",
                3,
                "jpeg-2048-q90",
            ),
            native_output_name(
                "0a1b2c3d4e5f",
                OutputSlot::Single,
                "abcdef012345",
                4,
                "jpeg-2048-q90",
            ),
            native_output_name(
                "0a1b2c3d4e5f",
                OutputSlot::Single,
                "abcdef012345",
                3,
                "jpeg-2048-q80",
            ),
            native_output_name(
                "ffffffffffff",
                OutputSlot::Single,
                "abcdef012345",
                3,
                "jpeg-2048-q90",
            ),
        ] {
            assert_ne!(other, name);
        }
    }
}
