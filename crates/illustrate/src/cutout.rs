use crate::{error::IllustrateError, mask::Mask};
use std::path::Path;
pub trait Cutout: Send + Sync {
    fn cut(&self, photo: &Path) -> Result<Mask, IllustrateError>;
}
pub struct FakeCutout {
    result: Result<Mask, String>,
}
impl FakeCutout {
    pub fn new(mask: Mask) -> Self {
        Self { result: Ok(mask) }
    }
    pub fn failing(text: impl Into<String>) -> Self {
        Self {
            result: Err(text.into()),
        }
    }
}
impl Cutout for FakeCutout {
    fn cut(&self, _photo: &Path) -> Result<Mask, IllustrateError> {
        self.result.clone().map_err(IllustrateError::Cutout)
    }
}
