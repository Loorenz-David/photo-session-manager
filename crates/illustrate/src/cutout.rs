use crate::{
    choose::{ChosenBy, CutHint, choose},
    error::IllustrateError,
    mask::Mask,
};
use std::path::Path;
use std::sync::Mutex;

/// The cut-out's text when it finds no object at all (Apple Vision and the fake).
pub const NO_FOREGROUND: &str = "no foreground found";

#[derive(Debug)]
pub struct Cut {
    pub mask: Mask,
    pub by: ChosenBy,
    pub seen: u32,
}
pub trait Cutout: Send + Sync {
    fn cut(&self, photo: &Path, hint: &CutHint) -> Result<Cut, IllustrateError>;
}

/// `FakeCutout::by_size`'s answers: an input size and the instances found at that size.
pub type SizedAnswers = Vec<((u32, u32), Vec<Mask>)>;

/// The test cut-out. `new`, `instances` and `failing` answer every input the same; `by_size`
/// answers by the input image's size, as Apple Vision returns masks at the input's size.
/// Every constructor records the input sizes it received.
pub struct FakeCutout {
    result: Result<Vec<Mask>, String>,
    by_size: Option<SizedAnswers>,
    received: Mutex<Vec<(u32, u32)>>,
}
impl FakeCutout {
    pub fn new(mask: Mask) -> Self {
        Self::instances(vec![mask])
    }
    pub fn instances(masks: Vec<Mask>) -> Self {
        Self {
            result: Ok(masks),
            by_size: None,
            received: Mutex::new(Vec::new()),
        }
    }
    pub fn failing(text: impl Into<String>) -> Self {
        Self {
            result: Err(text.into()),
            by_size: None,
            received: Mutex::new(Vec::new()),
        }
    }
    /// Answers an input of size (w, h) with the instances registered for that size; an
    /// unregistered size or an unreadable file answers `Cutout(NO_FOREGROUND)`.
    pub fn by_size(answers: SizedAnswers) -> Self {
        Self {
            result: Ok(Vec::new()),
            by_size: Some(answers),
            received: Mutex::new(Vec::new()),
        }
    }
    /// The input sizes in call order (`(0, 0)` for an unreadable input).
    pub fn received(&self) -> Vec<(u32, u32)> {
        self.received
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}
impl Cutout for FakeCutout {
    fn cut(&self, photo: &Path, hint: &CutHint) -> Result<Cut, IllustrateError> {
        let size = image::image_dimensions(photo).unwrap_or((0, 0));
        self.received
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(size);
        let masks = match &self.by_size {
            Some(answers) => {
                &answers
                    .iter()
                    .find(|(key, _)| *key == size)
                    .ok_or_else(|| IllustrateError::Cutout(NO_FOREGROUND.into()))?
                    .1
            }
            None => self
                .result
                .as_ref()
                .map_err(|s| IllustrateError::Cutout(s.clone()))?,
        };
        let seen = masks.iter().filter(|m| m.bbox().is_some()).count() as u32;
        let choice = choose(masks, hint).ok_or_else(|| {
            if seen == 0 {
                IllustrateError::Cutout(NO_FOREGROUND.into())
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
