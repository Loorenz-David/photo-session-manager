use image::{Rgba, RgbaImage};

pub const OUTLINE: [u8; 3] = [59, 52, 48];
pub const WOOD: [u8; 3] = [239, 232, 222];
pub const FABRIC: [u8; 3] = [205, 195, 182];
pub const METAL: [u8; 3] = [158, 150, 141];
pub const WHITE: [u8; 3] = [255, 255, 255];
pub const HOUSE_PALETTE: [[u8; 3]; 8] = [
    OUTLINE,
    WOOD,
    FABRIC,
    METAL,
    WHITE,
    [149, 142, 135],
    [132, 123, 115],
    [108, 101, 94],
];

pub fn snap_house(input: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(input.width(), input.height(), |x, y| {
        let p = input.get_pixel(x, y);
        if p[3] <= 127 {
            return Rgba([0, 0, 0, 0]);
        }
        let colour = HOUSE_PALETTE
            .iter()
            .min_by_key(|candidate| {
                (0..3)
                    .map(|i| (p[i] as i32 - candidate[i] as i32).pow(2))
                    .sum::<i32>()
            })
            .expect("house palette");
        Rgba([colour[0], colour[1], colour[2], 255])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ic1_c1e_palette_snap() {
        let values = [
            [40, 40, 40, 255],
            [248, 247, 245, 255],
            [241, 238, 233, 255],
            [100, 95, 90, 255],
            [210, 200, 190, 255],
            [150, 140, 130, 255],
            [200, 190, 180, 100],
        ];
        let source = RgbaImage::from_fn(values.len() as u32, 1, |x, _| Rgba(values[x as usize]));
        let result = snap_house(&source);
        let expected = [
            [59, 52, 48, 255],
            [255, 255, 255, 255],
            [239, 232, 222, 255],
            [108, 101, 94, 255],
            [205, 195, 182, 255],
            [149, 142, 135, 255],
            [0, 0, 0, 0],
        ];
        for (i, colour) in expected.iter().enumerate() {
            assert_eq!(result.get_pixel(i as u32, 0).0, *colour);
        }
    }
}
