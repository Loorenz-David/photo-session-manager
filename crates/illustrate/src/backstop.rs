use crate::mask::Mask;
pub const IOU_MIN: f64 = 0.5;
/// CS.2: the largest difference of the silhouettes' centre offsets, per axis, as a share of the
/// canvas.
pub const POSITION_MAX: f64 = 0.10;
/// CP.2 (replaces CS.2's `FILL_MAX`): the largest ratio of the two silhouettes' box fills (the
/// larger over the smaller), each measured in its own box brought to the photo box's shape.
pub const FILL_RATIO_MAX: f64 = 1.5;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementDiff {
    Position,
    Fill,
}
/// CS.2 / CP.2: the drawing's silhouette against the photo's cut-out mask (cropped to the style
/// crop). Both are filled first (`Mask::filled`: the open spaces enclosed in the piece count on
/// both sides). Position: an offset difference (`Mask::stats`) above `POSITION_MAX` on either
/// axis → `Position`. Fill: with `a` = the photo box's width ÷ height, each side's
/// `Mask::box_fill(a)` (its fill in its own box at the photo box's shape, so the AI canvas's
/// margins and shape do not count); one more than `FILL_RATIO_MAX` times the other → `Fill`.
/// An empty mask gives `None` (the IoU backstop decides it).
pub fn placement_differs(drawing: &Mask, photo_crop: &Mask) -> Option<PlacementDiff> {
    let (d, p) = (drawing.filled(), photo_crop.filled());
    let (ds, ps) = (d.stats()?, p.stats()?);
    if (ds.offset.0 - ps.offset.0).abs() > POSITION_MAX
        || (ds.offset.1 - ps.offset.1).abs() > POSITION_MAX
    {
        return Some(PlacementDiff::Position);
    }
    let aspect = f64::from(ps.bbox.width()) / f64::from(ps.bbox.height());
    let (fd, fp) = (d.box_fill(aspect)?, p.box_fill(aspect)?);
    ((fd / fp).max(fp / fd) > FILL_RATIO_MAX).then_some(PlacementDiff::Fill)
}
pub fn iou_by_box(drawing: &Mask, photo: &Mask) -> f64 {
    let (Some(a), Some(b)) = (drawing.bbox(), photo.bbox()) else {
        return 0.0;
    };
    let (w, h) = (a.width(), a.height());
    let (mut intersection, mut union) = (0u64, 0u64);
    for y in 0..h {
        for x in 0..w {
            let va = drawing.get(a.x0 + x, a.y0 + y);
            let vb = photo.get(
                b.x0 + (x as u64 * b.width() as u64 / w as u64) as u32,
                b.y0 + (y as u64 * b.height() as u64 / h as u64) as u32,
            );
            intersection += (va && vb) as u64;
            union += (va || vb) as u64;
        }
    }
    intersection as f64 / union.max(1) as f64
}
