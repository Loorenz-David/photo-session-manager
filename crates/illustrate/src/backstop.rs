use crate::mask::Mask;
pub const IOU_MIN: f64 = 0.5;
/// CS.2: the largest difference of the silhouettes' centre offsets, per axis, as a share of the
/// canvas.
pub const POSITION_MAX: f64 = 0.10;
/// CS.2: the largest relative difference of the silhouettes' fills.
pub const FILL_MAX: f64 = 0.25;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementDiff {
    Position,
    Fill,
}
/// CS.2: the drawing's silhouette against the photo's cut-out mask (cropped to the style crop),
/// compared by `Mask::stats`: an offset difference above `POSITION_MAX` on either axis →
/// `Position`; else |fill_d − fill_p| ÷ fill_p above `FILL_MAX` → `Fill`. An empty mask gives
/// `None` (the IoU backstop decides it).
pub fn placement_differs(drawing: &Mask, photo_crop: &Mask) -> Option<PlacementDiff> {
    let (d, p) = (drawing.stats()?, photo_crop.stats()?);
    if (d.offset.0 - p.offset.0).abs() > POSITION_MAX
        || (d.offset.1 - p.offset.1).abs() > POSITION_MAX
    {
        return Some(PlacementDiff::Position);
    }
    ((d.fill - p.fill).abs() / p.fill > FILL_MAX).then_some(PlacementDiff::Fill)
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
