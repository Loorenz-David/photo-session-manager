//! SL (08D §30.1): a second foreground look on the photo's framed area, when the first look on
//! the whole photo found no object inside the framing. The piece found there is placed back on
//! the whole photo.
use std::path::Path;

use crate::{
    choose::{CutHint, NormBox},
    cutout::{Cut, Cutout, NO_FOREGROUND},
    error::IllustrateError,
    mask::PxBox,
};

/// Which look found the piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Whole,
    Framed,
}

/// A piece found by one of the two looks; `cut.mask` is always the whole photo's size.
#[derive(Debug)]
pub struct Looked {
    pub cut: Cut,
    pub look: Look,
}

/// No piece: the first look's error, and the second look's count of objects seen (`None` when
/// no second look ran).
#[derive(Debug)]
pub struct NotFound {
    pub error: IllustrateError,
    pub framed_seen: Option<u32>,
}

/// SL.3: the framing box in pixels, by the pixel rule of the research copy's crop: x0 =
/// floor(x0·w), width = ceil((x1−x0)·w) clamped to ≥ 1 and ≤ w − x0 (same for y).
pub fn framed_box(frame: NormBox, width: u32, height: u32) -> PxBox {
    let x0 = (frame.x0.clamp(0.0, 1.0) * f64::from(width)).floor() as u32;
    let y0 = (frame.y0.clamp(0.0, 1.0) * f64::from(height)).floor() as u32;
    let x0 = x0.min(width.saturating_sub(1));
    let y0 = y0.min(height.saturating_sub(1));
    let w = (((frame.x1 - frame.x0).clamp(0.0, 1.0) * f64::from(width)).ceil() as u32)
        .max(1)
        .min(width.saturating_sub(x0).max(1));
    let h = (((frame.y1 - frame.y0).clamp(0.0, 1.0) * f64::from(height)).ceil() as u32)
        .max(1)
        .min(height.saturating_sub(y0).max(1));
    PxBox {
        x0,
        y0,
        x1: x0 + w - 1,
        y1: y0 + h - 1,
    }
}

/// SL.1–SL.4: the first look on the whole photo; when it finds nothing inside a framing smaller
/// than the photo, a second look on the photo cropped to the framing box (written to `scratch`
/// as PNG), chosen by the same rule, the mask placed back on the whole photo.
pub fn cut_with_second_look(
    cutout: &dyn Cutout,
    photo: &Path,
    hint: &CutHint,
    scratch: &Path,
) -> Result<Looked, NotFound> {
    let first = match cutout.cut(photo, hint) {
        Ok(cut) => {
            return Ok(Looked {
                cut,
                look: Look::Whole,
            });
        }
        Err(error) => error,
    };
    let nothing = match &first {
        IllustrateError::NothingInFrame { .. } => true,
        IllustrateError::Cutout(text) => text == NO_FOREGROUND,
        _ => false,
    };
    let frame = hint.frame.filter(|b| {
        b.x0.abs() > 1e-9
            || b.y0.abs() > 1e-9
            || (b.x1 - 1.0).abs() > 1e-9
            || (b.y1 - 1.0).abs() > 1e-9
    });
    let (Some(frame), true) = (frame, nothing) else {
        return Err(NotFound {
            error: first,
            framed_seen: None,
        });
    };
    let image = match image::open(photo) {
        Ok(image) => image,
        Err(_) => {
            return Err(NotFound {
                error: first,
                framed_seen: None,
            });
        }
    };
    let (width, height) = (image.width(), image.height());
    let area = framed_box(frame, width, height);
    let (cw, ch) = (area.width(), area.height());
    if image
        .crop_imm(area.x0, area.y0, cw, ch)
        .save_with_format(scratch, image::ImageFormat::Png)
        .is_err()
    {
        return Err(NotFound {
            error: first,
            framed_seen: None,
        });
    }
    // D6: a tap outside the framing is not in the framed area, so it is not used.
    let tap = hint.tap.and_then(|(x, y)| {
        let inside = x >= frame.x0 && x <= frame.x1 && y >= frame.y0 && y <= frame.y1;
        inside.then(|| {
            (
                ((x * f64::from(width) - f64::from(area.x0)) / f64::from(cw)).clamp(0.0, 1.0),
                ((y * f64::from(height) - f64::from(area.y0)) / f64::from(ch)).clamp(0.0, 1.0),
            )
        })
    });
    let framed_hint = CutHint {
        frame: Some(NormBox {
            x0: 0.0,
            y0: 0.0,
            x1: 1.0,
            y1: 1.0,
        }),
        tap,
    };
    match cutout.cut(scratch, &framed_hint) {
        Ok(cut) if cut.mask.width == cw && cut.mask.height == ch => Ok(Looked {
            cut: Cut {
                mask: cut.mask.placed(area, width, height),
                by: cut.by,
                seen: cut.seen,
            },
            look: Look::Framed,
        }),
        Err(IllustrateError::NothingInFrame { seen }) => Err(NotFound {
            error: first,
            framed_seen: Some(seen),
        }),
        Ok(_) | Err(_) => Err(NotFound {
            error: first,
            framed_seen: Some(0),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x0: f64, y0: f64, x1: f64, y1: f64) -> NormBox {
        NormBox { x0, y0, x1, y1 }
    }
    fn parts(p: PxBox) -> (u32, u32, u32, u32) {
        (p.x0, p.y0, p.width(), p.height())
    }

    #[test]
    fn uck_c2a_framed_box_uses_the_crop_pixel_rule() {
        assert_eq!(
            parts(framed_box(b(0.25, 0.0, 0.75, 1.0), 320, 200)),
            (80, 0, 160, 200)
        );
        assert_eq!(
            parts(framed_box(b(0.125, 0.0, 0.875, 1.0), 2560, 1707)),
            (320, 0, 1920, 1707)
        );
        assert_eq!(
            parts(framed_box(b(0.999, 0.999, 1.0, 1.0), 10, 10)),
            (9, 9, 1, 1)
        );
    }
}
