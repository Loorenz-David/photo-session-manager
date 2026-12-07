//! Generated drawing copies used by model calls; only SHA names cross the provider boundary.

use crate::files::ResearchFiles;
use psm_core::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingImage {
    sha256: String,
}
impl DrawingImage {
    /// Store the JPEG that was rendered from a drawing; the SHA names its immutable bytes.
    pub fn store(files: &ResearchFiles, jpeg: &[u8]) -> Result<Self> {
        Ok(Self { sha256: files.put(jpeg)? })
    }
    pub fn sha256(&self) -> &str { &self.sha256 }
}
