//! Where illustrations and reference drawings live (master plan illustrator §4.3): content
//! addressed files under the data folder, `<sha[0..2]>/<sha>.<ext>`. Session files are under
//! `illustrations/` (they live and die with the session); reference drawings are under
//! `dimension_guide/` (they belong to the guide and survive session deletion, KG.3).

use std::path::{Path, PathBuf};

use psm_core::{Error, Result};

use crate::files::sha256_hex;

fn io(error: std::io::Error) -> Error {
    Error::InvalidData(format!("illustration file: {error}"))
}

/// A content-addressed folder.
#[derive(Debug, Clone)]
struct ShaFolder {
    root: PathBuf,
}

impl ShaFolder {
    fn path(&self, sha: &str, ext: &str) -> PathBuf {
        let prefix = sha.get(0..2).unwrap_or("00");
        self.root.join(prefix).join(format!("{sha}.{ext}"))
    }

    /// Writes `bytes` (atomically: a temp file renamed into place) and returns their SHA-256.
    fn put(&self, bytes: &[u8], ext: &str) -> Result<String> {
        let sha = sha256_hex(bytes);
        let path = self.path(&sha, ext);
        if path.is_file() {
            return Ok(sha);
        }
        let dir = path.parent().unwrap_or(&self.root);
        std::fs::create_dir_all(dir).map_err(io)?;
        let temp = dir.join(format!(".{sha}.{ext}.partial"));
        std::fs::write(&temp, bytes).map_err(io)?;
        std::fs::rename(&temp, &path).map_err(io)?;
        Ok(sha)
    }

    fn remove(&self, sha: &str, ext: &str) {
        let _ = std::fs::remove_file(self.path(sha, ext));
    }
}

/// A session's illustration files: the delivered WebPs (`<sha>.webp`) and the drawing layers
/// the model or the code made (`<sha>.png`, on white).
#[derive(Debug, Clone)]
pub struct IllustrationFiles(ShaFolder);

impl IllustrationFiles {
    pub fn new(data_dir: &Path) -> Self {
        Self(ShaFolder {
            root: data_dir.join("illustrations"),
        })
    }
    pub fn webp_path(&self, sha: &str) -> PathBuf {
        self.0.path(sha, "webp")
    }
    pub fn png_path(&self, sha: &str) -> PathBuf {
        self.0.path(sha, "png")
    }
    pub fn put_webp(&self, bytes: &[u8]) -> Result<String> {
        self.0.put(bytes, "webp")
    }
    pub fn put_png(&self, bytes: &[u8]) -> Result<String> {
        self.0.put(bytes, "png")
    }
    pub fn remove_webp(&self, sha: &str) {
        self.0.remove(sha, "webp");
    }
    pub fn remove_png(&self, sha: &str) {
        self.0.remove(sha, "png");
    }
}

/// The guide's reference drawings (`<sha>.webp`, the drawing layer without lines).
#[derive(Debug, Clone)]
pub struct GuideFiles(ShaFolder);

impl GuideFiles {
    pub fn new(data_dir: &Path) -> Self {
        Self(ShaFolder {
            root: data_dir.join("dimension_guide"),
        })
    }
    pub fn path(&self, sha: &str) -> PathBuf {
        self.0.path(sha, "webp")
    }
    pub fn png_path(&self, sha: &str) -> PathBuf {
        self.0.path(sha, "png")
    }
    pub fn put_png(&self, bytes: &[u8]) -> Result<String> {
        self.0.put(bytes, "png")
    }
    pub fn put(&self, bytes: &[u8]) -> Result<String> {
        self.0.put(bytes, "webp")
    }
}
