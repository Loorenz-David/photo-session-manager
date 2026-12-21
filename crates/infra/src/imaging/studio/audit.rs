//! SC4 (book `10M` MC-SR10 §6; `10L` SR4, PC-3): the audit of every output. Two checks of the
//! cleaned frame against the same render's uncleaned frame:
//! (i) every pixel outside the zone and, when the piece moved, outside the piece's old and
//! shifted area, is bit-identical to the uncleaned frame;
//! (ii) when the piece moved, every pixel of its shifted area equals the uncleaned pixel at
//! `(x, y − s(x))` bit for bit.
//! A failed check names itself and the first pixel it found (F4).
use super::pixels::FramePlan;
use psm_core::domain::develop::{LinearFrame, LinearPixels};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditFailure {
    /// Check (i): a pixel outside what the clean-up may change differs.
    OutsideZone { x: u32, y: u32 },
    /// Check (ii): a pixel of the shifted piece is not the piece's pixel copied exactly.
    ShiftedPiece { x: u32, y: u32 },
}

impl std::fmt::Display for AuditFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutsideZone { x, y } => {
                write!(f, "check (i): pixel ({x}, {y}) outside the zone changed")
            }
            Self::ShiftedPiece { x, y } => {
                write!(
                    f,
                    "check (ii): shifted piece pixel ({x}, {y}) is not an exact copy"
                )
            }
        }
    }
}

fn words(frame: &LinearFrame) -> &[u16] {
    match &frame.pixels {
        LinearPixels::Rgba16Unorm(words) | LinearPixels::Rgba16Float(words) => words,
    }
}

/// MC-SR10 §6: `Ok` when both checks pass. Frames of different sizes or encodings fail check
/// (i) at `(0, 0)`.
pub fn audit(
    cleaned: &LinearFrame,
    source: &LinearFrame,
    plan: &FramePlan,
) -> Result<(), AuditFailure> {
    let same_kind =
        std::mem::discriminant(&cleaned.pixels) == std::mem::discriminant(&source.pixels);
    let (a, b) = (words(cleaned), words(source));
    let (w, h) = (source.width, source.height);
    if !same_kind
        || cleaned.width != w
        || cleaned.height != h
        || plan.width != w
        || plan.height != h
        || a.len() != b.len()
        || a.len() != w as usize * h as usize * 4
    {
        return Err(AuditFailure::OutsideZone { x: 0, y: 0 });
    }
    let at = |x: u32, y: u32| ((y * w + x) * 4) as usize;
    for y in 0..h {
        for x in 0..w {
            let i = at(x, y);
            if !plan.exempt(x, y) && a[i..i + 4] != b[i..i + 4] {
                return Err(AuditFailure::OutsideZone { x, y });
            }
            if plan.shifting() && plan.shifted_piece(x, y) {
                let j = at(x, y - plan.shift(x));
                if a[i..i + 4] != b[j..j + 4] {
                    return Err(AuditFailure::ShiftedPiece { x, y });
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::pixels::{fixture::*, shift_piece};
    use super::*;

    fn set(frame: &mut LinearFrame, x: u32, y: u32, value: u16) {
        if let LinearPixels::Rgba16Unorm(words) = &mut frame.pixels {
            words[((y * frame.width + x) * 4) as usize] = value;
        }
    }

    /// SC4·C5(a) (unit part): a cleaned frame that differs from the uncleaned one in a single
    /// pixel outside the zone fails check (i) at that pixel; the same change inside the zone
    /// passes.
    #[test]
    fn mc_sr10_audit_fails_one_pixel_outside_the_zone() {
        let plan = plan();
        let source = frame();
        let mut cleaned = source.clone();
        shift_piece(&mut cleaned, &plan).unwrap();
        assert!(!plan.exempt(10, 10));
        set(&mut cleaned, 10, 10, 9);
        assert_eq!(
            audit(&cleaned, &source, &plan),
            Err(AuditFailure::OutsideZone { x: 10, y: 10 })
        );
        let mut inside = source.clone();
        shift_piece(&mut inside, &plan).unwrap();
        let (zx, zy) = (150u32, 240u32);
        assert!(plan.zone(zx, zy) && !plan.shifted_piece(zx, zy));
        set(&mut inside, zx, zy, 9);
        assert_eq!(audit(&inside, &source, &plan), Ok(()));
    }

    /// SC4·C5(b): a shift that resamples (one shifted-piece pixel off by one, as a bilinear
    /// shift would leave it) fails check (ii) at that pixel.
    #[test]
    fn mc_sr10_audit_fails_a_resampled_shift() {
        let plan = plan();
        let source = frame();
        let mut cleaned = source.clone();
        shift_piece(&mut cleaned, &plan).unwrap();
        let (x, y) = (200u32, 150u32);
        assert!(plan.shifted_piece(x, y));
        let value = {
            let LinearPixels::Rgba16Unorm(words) = &cleaned.pixels else {
                unreachable!()
            };
            words[((y * W + x) * 4) as usize]
        };
        set(&mut cleaned, x, y, value + 1);
        assert_eq!(
            audit(&cleaned, &source, &plan),
            Err(AuditFailure::ShiftedPiece { x, y })
        );
    }
}
