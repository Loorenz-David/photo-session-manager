//! MC-DI10: the safe area and the scale search. A view fits when every non-transparent pixel
//! of its drawn sheet, halos included, has x and y from 100 to 1499 (and nothing it draws lies
//! off the sheet). A group keeps one scale: `s0`, or else the first whole hundredth below it,
//! downwards one by one, at which every view with a drawing fits. Never by halving: a smaller
//! scale can move a number and stop fitting.
use image::RgbaImage;

use super::{
    Fit, MARGIN, Position, SHEET,
    fit::{CONTAINER, fit, place_piece, silhouette_box},
    lines::{SheetLayout, SheetMetrics, draw_sheet, lay_out, lines_on_sheet, sheet_rows},
};
use crate::{
    frame::{DrawingFrame, frame_drawing},
    layer::DrawnLine,
    lines::{Direction, Placement, Rule, Side},
    mask::PxBox,
};

/// A view's drawing and the owner's framing of it.
#[derive(Debug, Clone)]
pub struct ScalePiece {
    pub drawing: RgbaImage,
    pub framing: DrawingFrame,
}

/// One view of a scale group. `size_cm` is its (width, height) in centimetres (`None`: a detail
/// view without a size, which keeps its proportions); `piece` its drawing (`None`: not drawn yet,
/// it counts in `s0` but takes no part in the search); `lines` its drawn lines with their ends
/// normalised on the unframed drawing (stored geometry) and `beside` landed.
#[derive(Debug, Clone)]
pub struct ScaleView {
    pub id: i64,
    pub size_cm: Option<(f64, f64)>,
    pub position: Position,
    pub piece: Option<ScalePiece>,
    pub lines: Vec<DrawnLine>,
}

/// The group's scale in pixels per centimetre (`None` when no view with a size is left), and the
/// views that do not fit even at a quarter of `s0` ("Too many lines to fit the sheet"), in the
/// order they were given.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupScale {
    pub scale: Option<f64>,
    pub too_many: Vec<i64>,
}

/// One view drawn at `scale`: the sheet with its lines, and its layout. `None` without a drawing
/// or without a silhouette.
pub fn draw_view(view: &ScaleView, scale: f64) -> Option<(RgbaImage, SheetLayout)> {
    let piece = view.piece.as_ref()?;
    let (sheet, placed) = place_piece(
        &piece.drawing,
        &piece.framing,
        view.size_cm,
        scale,
        view.position,
    )?;
    let lines = lines_on_sheet(
        &view.lines,
        &piece.framing,
        piece.drawing.dimensions(),
        &placed,
    );
    let layout = lay_out(&sheet, &placed, view.position, &lines);
    Some((draw_sheet(&sheet, &layout), layout))
}

/// MC-DI10 "Fits": every pixel with alpha > 0 has x and y from 100 to 1499, and every stroke and
/// number box lies on the sheet (a line drawn wholly off the sheet has no pixel to show it).
pub fn fits(sheet: &RgbaImage, layout: &SheetLayout) -> bool {
    let (lo, hi) = (MARGIN, SHEET - MARGIN);
    let pixels = sheet
        .enumerate_pixels()
        .filter(|(x, y, _)| *x < lo || *x >= hi || *y < lo || *y >= hi)
        .all(|(_, _, p)| p[3] == 0);
    let edge = f64::from(SHEET);
    let on = |p: (f64, f64)| (0.0..=edge).contains(&p.0) && (0.0..=edge).contains(&p.1);
    let geometry = layout.lines.iter().all(|l| {
        l.dimension
            .iter()
            .chain(&l.ticks)
            .chain(l.extensions.iter().flat_map(|e| &e.pieces))
            .all(|s| on(s.0) && on(s.1))
            && l.number
                .as_ref()
                .is_none_or(|n| n.extent.corners(0.0).into_iter().all(on))
    });
    pixels && geometry
}

/// What the quick check needs of a drawn view, worked out once.
struct Prepared {
    source_box: PxBox,
}

fn prepare(view: &ScaleView) -> Option<Prepared> {
    let piece = view.piece.as_ref()?;
    let source_box = silhouette_box(&frame_drawing(&piece.drawing, &piece.framing))?;
    Some(Prepared { source_box })
}

/// A sound shortcut (delegated choice A14): `true` only when a straight Outside dimension line at
/// `scale` certainly paints a full pixel outside the safe area or lies off the sheet, so `fits`
/// would answer no. A 4 px stroke at `L` fully covers the pixels between `L − 2` and `L + 2`; a
/// line of 20 px or more keeps at least a fifth of itself beside its number's gap.
fn surely_outside(view: &ScaleView, prepared: &Prepared, scale: f64) -> bool {
    let Some(piece) = view.piece.as_ref() else {
        return false;
    };
    let placed: Fit = fit(prepared.source_box, view.size_cm, scale, view.position);
    let lines = lines_on_sheet(
        &view.lines,
        &piece.framing,
        piece.drawing.dimensions(),
        &placed,
    );
    // The rows `lay_out` uses: taken on the lines as the sheet leaves them, where a line whose end
    // the owner's crop removed is unplaced and gives up its row (MC-DI8).
    let rows = sheet_rows(&lines, view.position);
    let m = SheetMetrics::SHEET;
    let (x0, y0) = (placed.x0 as f64, placed.y0 as f64);
    let (x1, y1) = (x0 + f64::from(placed.width), y0 + f64::from(placed.height));
    lines.iter().zip(&rows).any(|(line, row)| {
        let (Some((side, r)), Placement::Placed(e)) = (row, &line.placement) else {
            return false;
        };
        if line.spec.direction != Direction::Straight {
            return false;
        }
        let rule_extent = line.spec.rule == Rule::Extent && e.origin == crate::lines::Origin::Rule;
        let off = m.offset(*side, Direction::Straight, *r);
        let (across, length) = match side {
            Side::Top | Side::Bottom => {
                let length = if rule_extent {
                    x1 - x0
                } else {
                    (e.b.0 - e.a.0).abs()
                };
                (
                    if *side == Side::Top {
                        y0 - off
                    } else {
                        y1 + off
                    },
                    length,
                )
            }
            Side::Left | Side::Right => {
                let length = if rule_extent {
                    y1 - y0
                } else {
                    (e.b.1 - e.a.1).abs()
                };
                (
                    if *side == Side::Left {
                        x0 - off
                    } else {
                        x1 + off
                    },
                    length,
                )
            }
        };
        length >= 20.0
            && (across >= f64::from(SHEET - MARGIN) - 1.0 || across <= f64::from(MARGIN) + 1.0)
    })
}

/// MC-DI10: the group's scale. `s0 = min(1020 / widest, 1060 / tallest)` over the views with a
/// size that are not set aside; try `s0`, then whole hundredths downwards from the largest one
/// below `s0` to the smallest one at or above `s0 / 4`; the first value at which every view with a
/// drawing fits is the scale. When none fits, the views that do not fit at that last value have
/// too many lines; they are set aside and the rest are searched again on their own.
pub fn find_scale(views: &[ScaleView]) -> GroupScale {
    let prepared: Vec<Option<Prepared>> = views.iter().map(prepare).collect();
    let fits_at = |i: usize, scale: f64| -> bool {
        let view = &views[i];
        let Some(p) = &prepared[i] else {
            // No drawing (or nothing drawn on it): nothing to keep inside the safe area.
            return true;
        };
        if surely_outside(view, p, scale) {
            return false;
        }
        draw_view(view, scale).is_none_or(|(sheet, layout)| fits(&sheet, &layout))
    };
    let mut too_many: Vec<i64> = Vec::new();
    loop {
        let active: Vec<usize> = (0..views.len())
            .filter(|&i| !too_many.contains(&views[i].id))
            .collect();
        let sizes: Vec<(f64, f64)> = active.iter().filter_map(|&i| views[i].size_cm).collect();
        if sizes.is_empty() {
            // Only views that keep their proportions: their size does not follow a scale.
            too_many.extend(
                active
                    .iter()
                    .filter(|&&i| !fits_at(i, 1.0))
                    .map(|&i| views[i].id),
            );
            return GroupScale {
                scale: None,
                too_many,
            };
        }
        let widest = sizes.iter().map(|s| s.0).fold(0.0, f64::max);
        let tallest = sizes.iter().map(|s| s.1).fold(0.0, f64::max);
        let s0 = (CONTAINER.0 / widest).min(CONTAINER.1 / tallest);
        let top = (s0 * 100.0 - 1e-9).ceil() as i64 - 1;
        let bottom = (s0 * 25.0 - 1e-9).ceil() as i64;
        let trials = std::iter::once(s0).chain((bottom..=top).rev().map(|h| h as f64 / 100.0));
        let mut last = s0;
        for scale in trials {
            last = scale;
            if active.iter().all(|&i| fits_at(i, scale)) {
                return GroupScale {
                    scale: Some(scale),
                    too_many,
                };
            }
        }
        too_many.extend(
            active
                .iter()
                .filter(|&&i| !fits_at(i, last))
                .map(|&i| views[i].id),
        );
        if active.iter().all(|&i| too_many.contains(&views[i].id)) {
            return GroupScale {
                scale: None,
                too_many,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_scale_counts_views_without_a_drawing_in_s0_only() {
        let view = |id, width: f64, piece| ScaleView {
            id,
            size_cm: Some((width, 50.0)),
            position: Position::Standing,
            piece,
            lines: Vec::new(),
        };
        let drawing = ScalePiece {
            drawing: RgbaImage::from_pixel(40, 20, image::Rgba([239, 232, 222, 255])),
            framing: DrawingFrame::identity(),
        };
        // The undrawn view is the widest: it sets s0 = 1020 / 200 and is not checked.
        assert_eq!(
            find_scale(&[view(1, 200.0, None), view(2, 100.0, Some(drawing))]),
            GroupScale {
                scale: Some(1020.0 / 200.0),
                too_many: Vec::new()
            }
        );
        // No view with a size left: no scale.
        assert_eq!(
            find_scale(&[]),
            GroupScale {
                scale: None,
                too_many: Vec::new()
            }
        );
    }
}
