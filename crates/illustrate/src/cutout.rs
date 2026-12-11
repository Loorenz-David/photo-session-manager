use crate::{
    choose::{ChosenBy, CutHint, choose},
    error::IllustrateError,
    mask::Mask,
};
use std::path::Path;
pub struct Cut {
    pub mask: Mask,
    pub by: ChosenBy,
    pub seen: u32,
}
pub trait Cutout: Send + Sync {
    fn cut(&self, photo: &Path, hint: &CutHint) -> Result<Cut, IllustrateError>;
}
pub struct FakeCutout {
    result: Result<Vec<Mask>, String>,
}
impl FakeCutout {
    pub fn new(mask: Mask) -> Self {
        Self::instances(vec![mask])
    }
    pub fn instances(masks: Vec<Mask>) -> Self {
        Self { result: Ok(masks) }
    }
    pub fn failing(text: impl Into<String>) -> Self {
        Self {
            result: Err(text.into()),
        }
    }
}
impl Cutout for FakeCutout {
    fn cut(&self, _photo: &Path, hint: &CutHint) -> Result<Cut, IllustrateError> {
        let masks = self
            .result
            .as_ref()
            .map_err(|s| IllustrateError::Cutout(s.clone()))?;
        let seen = masks.iter().filter(|m| m.bbox().is_some()).count() as u32;
        let choice = choose(masks, hint).ok_or_else(|| {
            if seen == 0 {
                IllustrateError::Cutout("no foreground found".into())
            } else {
                IllustrateError::NothingInFrame { seen }
            }
        })?;
        Ok(Cut {
            mask: masks[choice.index].clone(),
            by: choice.by,
            seen: choice.seen,
        })
    }
}
