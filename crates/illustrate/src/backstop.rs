use crate::mask::Mask;
pub const IOU_MIN: f64 = 0.5;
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
