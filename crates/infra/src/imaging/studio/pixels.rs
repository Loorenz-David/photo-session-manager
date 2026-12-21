//! SC4 (book `10M` MC-SR10 §2–§5, MC-SR9 §7–§8; `10L` SRS2, SRS4, SR6; master plan PC-3, PC-5):
//! the clean-up's pixels, made at every render from the stored decisions, as neutral Rust on the
//! engine's developed linear frame (between `develop` and `finish`). Everything is written inside
//! the zone only: the accepted regions are rebuilt by their methods; the piece (the Subject mask
//! minus the roller regions) and its near shadow move down column by column by `s(c)`, values
//! copied exactly; the strip the piece leaves is rebuilt like a roller region; the contact shadow
//! darkens the floor around each contact point. Regions are at analysis size and are mapped to
//! the frame as the methods map them (a frame pixel belongs to the analysis pixel
//! `(x · aw / fw, y · ah / fh)`), so a frame pixel is in exactly one analysis pixel.
use super::methods::{f64_to_half, half_to_f64};
use psm_core::{
    Error, Result,
    domain::{
        develop::{AnalysisRendition, LinearFrame, LinearPixels, Mask},
        studio::{Decisions, Region},
    },
    ports::studio::{MethodContext, StudioMethod},
};
use std::sync::Arc;

fn bitmap(region: &Region, aw: u32, ah: u32) -> Vec<bool> {
    let mut out = vec![false; aw as usize * ah as usize];
    for run in &region.runs {
        if run[0] >= ah {
            continue;
        }
        for x in run[1]..run[2].min(aw) {
            out[(run[0] * aw + x) as usize] = true;
        }
    }
    out
}

/// The decisions at one frame size: the piece, its moving near shadow (`band`) and the zone as
/// analysis-size bitmaps, mapped to frame pixels, and `s(c)` per frame column.
pub struct FramePlan {
    pub width: u32,
    pub height: u32,
    aw: u32,
    piece: Vec<bool>,
    band: Vec<bool>,
    zone: Vec<bool>,
    shifts: Vec<u32>,
    shifting: bool,
    ax: Vec<u32>,
    ay: Vec<u32>,
}

impl FramePlan {
    /// A `width` × `height` frame's plan from analysis-size (`analysis`) regions; `shifts` holds
    /// `s(c)` per frame column (empty = no shift).
    pub fn new(
        width: u32,
        height: u32,
        analysis: [u32; 2],
        piece: &Region,
        band: &Region,
        zone: &Region,
        shifts: Vec<u32>,
    ) -> Self {
        let [aw, ah] = analysis;
        let (fw, fh) = (u64::from(width.max(1)), u64::from(height.max(1)));
        Self {
            width,
            height,
            aw,
            piece: bitmap(piece, aw, ah),
            band: bitmap(band, aw, ah),
            zone: bitmap(zone, aw, ah),
            shifting: shifts.iter().any(|&s| s > 0),
            shifts,
            ax: (0..width)
                .map(|x| (u64::from(x) * u64::from(aw) / fw) as u32)
                .collect(),
            ay: (0..height)
                .map(|y| (u64::from(y) * u64::from(ah) / fh) as u32)
                .collect(),
        }
    }

    fn analysis_index(&self, x: u32, y: u32) -> usize {
        (self.ay[y as usize] * self.aw + self.ax[x as usize]) as usize
    }
    fn at(&self, map: &[bool], x: u32, y: u32) -> bool {
        map.get(self.analysis_index(x, y)).copied().unwrap_or(false)
    }
    /// `s(c)` of frame column `x` (0 without a shift).
    pub fn shift(&self, x: u32) -> u32 {
        self.shifts.get(x as usize).copied().unwrap_or(0)
    }
    pub fn shifting(&self) -> bool {
        self.shifting
    }
    /// The piece where it was (the Subject mask minus the roller regions).
    pub fn piece(&self, x: u32, y: u32) -> bool {
        self.at(&self.piece, x, y)
    }
    pub fn zone(&self, x: u32, y: u32) -> bool {
        self.at(&self.zone, x, y)
    }
    fn band(&self, x: u32, y: u32) -> bool {
        self.at(&self.band, x, y)
    }
    fn moving(&self, x: u32, y: u32) -> bool {
        self.piece(x, y) || self.band(x, y)
    }
    /// The piece's shifted area: `(x, y)` holds the piece pixel `(x, y − s(x))`.
    pub fn shifted_piece(&self, x: u32, y: u32) -> bool {
        let s = self.shift(x);
        s > 0 && y >= s && self.piece(x, y - s)
    }
    /// Where the piece is after the clean-up (shifted, or where it was).
    pub fn piece_now(&self, x: u32, y: u32) -> bool {
        if self.shifting {
            self.shifted_piece(x, y)
        } else {
            self.piece(x, y)
        }
    }
    /// `(x, y)` receives a moved value: a piece pixel always, a near-shadow pixel inside the zone.
    fn written(&self, x: u32, y: u32) -> bool {
        let s = self.shift(x);
        s > 0 && y >= s && {
            let from = y - s;
            self.piece(x, from) || (self.band(x, from) && self.zone(x, y))
        }
    }
    /// A moving pixel nothing moved onto: the strip the piece leaves (rebuilt like a region).
    pub fn vacated(&self, x: u32, y: u32) -> bool {
        self.shift(x) > 0 && self.moving(x, y) && !self.written(x, y)
    }
    /// MC-SR10 §6 (i): what the clean-up may change — the zone and, when the piece moved, its old
    /// and its shifted area.
    pub fn exempt(&self, x: u32, y: u32) -> bool {
        self.zone(x, y) || (self.shifting && (self.piece(x, y) || self.shifted_piece(x, y)))
    }
}

fn words(frame: &LinearFrame) -> (&[u16], bool) {
    match &frame.pixels {
        LinearPixels::Rgba16Unorm(words) => (words, false),
        LinearPixels::Rgba16Float(words) => (words, true),
    }
}

fn words_mut(frame: &mut LinearFrame) -> (&mut Vec<u16>, bool) {
    match &mut frame.pixels {
        LinearPixels::Rgba16Unorm(words) => (words, false),
        LinearPixels::Rgba16Float(words) => (words, true),
    }
}

fn check_size(frame: &LinearFrame, plan: &FramePlan) -> Result<()> {
    let (w, _) = words(frame);
    if frame.width != plan.width
        || frame.height != plan.height
        || w.len() != frame.width as usize * frame.height as usize * 4
    {
        return Err(Error::InvalidData(
            "the clean-up plan does not fit the frame".into(),
        ));
    }
    Ok(())
}

/// MC-SR10 §4 (10L SRS2): each column `c` of the piece and of its near shadow moves down by
/// `s(c)`, values copied exactly, never resampled (a near-shadow pixel only where it lands in the
/// zone). Returns the strip left behind, as the analysis pixels holding a vacated frame pixel
/// (empty when nothing moved).
pub fn shift_piece(frame: &mut LinearFrame, plan: &FramePlan) -> Result<Region> {
    check_size(frame, plan)?;
    let (w, h) = (frame.width, frame.height);
    let (words, _) = words_mut(frame);
    let ah = plan.ay.last().map_or(0, |y| y + 1);
    let mut strip = vec![false; plan.aw as usize * ah as usize];
    for x in 0..w {
        let s = plan.shift(x);
        if s == 0 {
            continue;
        }
        // Bottom-up: a row is read before anything is written onto it.
        for y in (0..h).rev() {
            let dest = y + s;
            if dest >= h || !plan.moving(x, y) {
                continue;
            }
            if plan.piece(x, y) || plan.zone(x, dest) {
                let (from, to) = (((y * w + x) * 4) as usize, ((dest * w + x) * 4) as usize);
                words.copy_within(from..from + 4, to);
            }
        }
        for y in 0..h {
            if plan.vacated(x, y) {
                strip[plan.analysis_index(x, y)] = true;
            }
        }
    }
    let aw = plan.aw;
    Ok(Region::from_fn(aw, ah, |x, y| strip[(y * aw + x) as usize]))
}

/// The strip a shift with this plan leaves, without moving anything (the job asks the methods
/// whether they can rebuild it before it decides to shift).
pub fn strip_of(plan: &FramePlan) -> Region {
    let ah = plan.ay.last().map_or(0, |y| y + 1);
    let mut strip = vec![false; plan.aw as usize * ah as usize];
    for x in 0..plan.width {
        if plan.shift(x) == 0 {
            continue;
        }
        for y in 0..plan.height {
            if plan.vacated(x, y) {
                strip[plan.analysis_index(x, y)] = true;
            }
        }
    }
    let aw = plan.aw;
    Region::from_fn(aw, ah, |x, y| strip[(y * aw + x) as usize])
}

/// The strip is rebuilt by `method`; frame pixels of the strip's analysis pixels that were not
/// vacated (the shifted piece's edge) are kept as they are.
fn rebuild_strip(
    frame: &mut LinearFrame,
    plan: &FramePlan,
    method: &dyn StudioMethod,
    context: &MethodContext<'_>,
    strip: &Region,
) {
    let inside = bitmap(strip, plan.aw, plan.ay.last().map_or(0, |y| y + 1));
    let w = frame.width;
    let mut kept = Vec::new();
    {
        let (words, _) = words(frame);
        for y in 0..frame.height {
            for x in 0..w {
                if inside[plan.analysis_index(x, y)] && !plan.vacated(x, y) {
                    let at = ((y * w + x) * 4) as usize;
                    kept.push((at, [words[at], words[at + 1], words[at + 2], words[at + 3]]));
                }
            }
        }
    }
    method.rebuild(frame, context, strip);
    let (words, _) = words_mut(frame);
    for (at, value) in kept {
        words[at..at + 4].copy_from_slice(&value);
    }
}

/// MC-SR10 §5 (10L SR6): around each contact point `(x, y)` (frame pixels), every pixel where
/// `floor(x, y)` holds is multiplied by `1 − density · g(d)`, `g` the Gaussian of `radius`
/// (`exp(−d² / 2r²)`, `d` from the pixel's centre); alpha is kept. Density 0 is no pixel
/// operation.
pub fn contact_shadow(
    frame: &mut LinearFrame,
    points: &[[f64; 2]],
    density: f64,
    radius: f64,
    floor: impl Fn(u32, u32) -> bool,
) {
    if !(density > 0.0 && radius > 0.0) {
        return;
    }
    let (w, h) = (frame.width, frame.height);
    let reach = (4.0 * radius).ceil();
    let (words, float) = words_mut(frame);
    for point in points {
        let x0 = (point[0] - reach).floor().max(0.0) as u32;
        let y0 = (point[1] - reach).floor().max(0.0) as u32;
        let x1 = ((point[0] + reach).ceil().max(0.0) as u32).min(w);
        let y1 = ((point[1] + reach).ceil().max(0.0) as u32).min(h);
        for y in y0..y1 {
            for x in x0..x1 {
                if !floor(x, y) {
                    continue;
                }
                let (dx, dy) = (f64::from(x) + 0.5 - point[0], f64::from(y) + 0.5 - point[1]);
                let factor = 1.0 - density * (-(dx * dx + dy * dy) / (2.0 * radius * radius)).exp();
                let at = ((y * w + x) * 4) as usize;
                for word in &mut words[at..at + 3] {
                    *word = if float {
                        f64_to_half(half_to_f64(*word) * factor)
                    } else {
                        (f64::from(*word) * factor).round().clamp(0.0, 65535.0) as u16
                    };
                }
            }
        }
    }
}

/// `s(c)` per frame column from the decisions' full-resolution shift (MC-SR10 §4: whole
/// full-resolution pixels, scaled for a preview).
pub fn frame_shifts(full: &[u32], full_width: u32, width: u32) -> Vec<u32> {
    if full.is_empty() || width == 0 {
        return Vec::new();
    }
    if width == full_width {
        return full.to_vec();
    }
    let scale = f64::from(width) / f64::from(full_width.max(1));
    (0..width)
        .map(|c| {
            let at = (u64::from(c) * u64::from(full_width) / u64::from(width)) as usize;
            (f64::from(full[at.min(full.len() - 1)]) * scale).round() as u32
        })
        .collect()
}

/// The decisions' plan at the frame's size.
pub fn frame_plan(decisions: &Decisions, width: u32, height: u32) -> FramePlan {
    FramePlan::new(
        width,
        height,
        decisions.analysis_size,
        &decisions.piece,
        &decisions.band,
        &decisions.zone,
        frame_shifts(&decisions.shift, decisions.full_size[0], width),
    )
}

fn method_of<'a>(
    methods: &'a [Arc<dyn StudioMethod>],
    decided: &str,
) -> Result<&'a dyn StudioMethod> {
    methods
        .iter()
        .find(|m| format!("{}@{}", m.name(), m.version()) == decided)
        .map(|m| m.as_ref())
        .ok_or_else(|| Error::InvalidData(format!("method {decided} is not in this build")))
}

/// MC-SR10 §2: the decisions' pixels on `frame` (the photo's own develop at the render's size),
/// inside the zone only: rebuild regions; shift (with the strip rebuilt); contact shadow. The
/// regions' methods see the photo's analysis rendition and Subject mask; `seed` comes from the
/// render key (MC-ND11 §3). Returns the plan the audit checks against.
pub fn apply_decisions(
    frame: &mut LinearFrame,
    decisions: &Decisions,
    methods: &[Arc<dyn StudioMethod>],
    analysis: &AnalysisRendition,
    subject: &Mask,
    seed: u64,
    max_texture: f64,
) -> Result<FramePlan> {
    let [aw, ah] = decisions.analysis_size;
    if analysis.width != aw || analysis.height != ah || subject.width != aw || subject.height != ah
    {
        return Err(Error::InvalidData(
            "the analysis files do not match the decisions".into(),
        ));
    }
    let context = MethodContext {
        analysis,
        subject,
        plate: None,
        seed,
        max_texture,
    };
    for region in &decisions.regions {
        if let Some(decided) = &region.method {
            method_of(methods, decided)?.rebuild(frame, &context, &region.region);
        }
    }
    let plan = frame_plan(decisions, frame.width, frame.height);
    if plan.shifting() {
        let strip = shift_piece(frame, &plan)?;
        if !strip.is_empty() {
            let decided = decisions.strip_method.as_deref().ok_or_else(|| {
                Error::InvalidData("the decisions shift without a strip method".into())
            })?;
            rebuild_strip(frame, &plan, method_of(methods, decided)?, &context, &strip);
        }
    }
    let shadow = &decisions.contact_shadow;
    if shadow.density > 0.0 {
        let (sx, sy) = (
            f64::from(frame.width) / f64::from(aw.max(1)),
            f64::from(frame.height) / f64::from(ah.max(1)),
        );
        let points: Vec<[f64; 2]> = shadow
            .points
            .iter()
            .map(|p| [p[0] * sx, p[1] * sy])
            .collect();
        let radius =
            shadow.radius_px * f64::from(frame.width) / f64::from(decisions.full_size[0].max(1));
        contact_shadow(frame, &points, shadow.density, radius, |x, y| {
            plan.zone(x, y) && !plan.piece_now(x, y)
        });
    }
    Ok(plan)
}

#[cfg(test)]
pub(crate) mod fixture {
    //! A full-resolution table on two rollers of different heights (SC4·C3(b), C5(b)): 400 × 300,
    //! analysis at the same size; each pixel's red and green words are its column and row, so
    //! every pixel is unique. Without rollers the legs reach the floor line, row 249.
    use super::*;
    use psm_core::{
        domain::studio::RemovableRole,
        mechanisms::studio_cleanup::{ZoneBand, column_shift, gap_per_foot, zone},
    };

    pub const W: u32 = 400;
    pub const H: u32 = 300;
    pub const FLOOR_LINE: u32 = 249;
    /// The two rollers `(x0, y0, x1, y1)`, ends exclusive: 20 px under the left leg, 30 px
    /// under the right one.
    pub const ROLLERS: [(u32, u32, u32, u32); 2] = [(95, 230, 115, 250), (285, 220, 305, 250)];

    pub fn piece() -> Region {
        Region::from_fn(W, H, |x, y| {
            ((100..300).contains(&x) && (100..180).contains(&y))
                || ((100..110).contains(&x) && (180..230).contains(&y))
                || ((290..300).contains(&x) && (180..220).contains(&y))
        })
    }

    pub fn frame() -> LinearFrame {
        let mut words = Vec::new();
        for y in 0..H {
            for x in 0..W {
                words.extend([x as u16, y as u16, (x * 3 + y * 5) as u16, u16::MAX]);
            }
        }
        LinearFrame {
            width: W,
            height: H,
            pixels: LinearPixels::Rgba16Unorm(words),
            white_balance: (5500, 0),
        }
    }

    /// The plan: feet from the rollers (`gap_per_foot`), `s(c)` by `column_shift`, the band below
    /// the piece's lowest row (229) by the largest gap (30), the zone of MC-SR10 §3.
    pub fn plan() -> FramePlan {
        let rollers: Vec<Region> = ROLLERS
            .iter()
            .map(|r| Region::rect(W, H, r.0, r.1, r.2, r.3))
            .collect();
        let feet: Vec<_> = rollers
            .iter()
            .filter_map(|r| gap_per_foot(RemovableRole::Roller, r, r.foot_point().unwrap()))
            .collect();
        let shifts = column_shift(
            &feet
                .iter()
                .map(|f| [f.x, f64::from(f.gap)])
                .collect::<Vec<_>>(),
            W,
        );
        let (x0, x1) = (feet[0].x.floor() as u32, feet[1].x.floor() as u32);
        let piece = piece();
        let lowest = piece.bounds().unwrap().3 - 1;
        let band = Region::from_fn(W, H, |x, y| {
            (x0..=x1).contains(&x) && y > lowest && y <= lowest + 30 && !piece.contains(x, y)
        });
        let z = zone(
            W,
            H,
            &rollers,
            Some(ZoneBand {
                lowest_row: lowest,
                largest_gap: 30,
                x0,
                x1,
            }),
        );
        FramePlan::new(W, H, [W, H], &piece, &band, &z, shifts)
    }

    pub fn pixel(frame: &LinearFrame, x: u32, y: u32) -> [u16; 4] {
        let (words, _) = words(frame);
        let at = ((y * frame.width + x) * 4) as usize;
        [words[at], words[at + 1], words[at + 2], words[at + 3]]
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::*;
    use super::*;

    /// SC4·C3(b): on a full-resolution frame, a piece with a per-pixel unique pattern on two
    /// rollers of different heights (20 and 30 px) → every pixel of the shifted piece equals the
    /// source pixel at `(x, y − s(x))` bit for bit, the audit's check (ii) passes, and the gap
    /// between the piece's lowest row and the floor line is ≤ 2 px at each foot.
    #[test]
    fn mc_sr10_shift_copies_the_piece_exactly_onto_the_floor_line() {
        let plan = plan();
        assert_eq!((plan.shift(104), plan.shift(294)), (20, 30));
        let source = frame();
        let mut shifted = source.clone();
        shift_piece(&mut shifted, &plan).unwrap();
        let mut checked = 0;
        for y in 0..H {
            for x in 0..W {
                if plan.shifted_piece(x, y) {
                    assert_eq!(
                        pixel(&shifted, x, y),
                        pixel(&source, x, y - plan.shift(x)),
                        "({x}, {y})"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, piece().area());
        assert_eq!(super::super::audit::audit(&shifted, &source, &plan), Ok(()));
        for roller in ROLLERS {
            let foot = (roller.0 + roller.2) / 2 - 1;
            let lowest = (0..H).rev().find(|&y| plan.shifted_piece(foot, y)).unwrap();
            assert!(
                lowest.abs_diff(FLOOR_LINE) <= 2,
                "foot column {foot}: lowest row {lowest}"
            );
        }
    }

    /// SC4·C4(a): density 0.3, radius 12 px, one contact point → the floor pixel at the point is
    /// multiplied by 0.7 (≤ 1e-4), at 3 radii by more than 0.99; no pixel of the piece changes.
    #[test]
    fn mc_sr10_contact_shadow_darkens_the_floor_around_the_point() {
        let (w, h) = (200u32, 200u32);
        let source = LinearFrame {
            width: w,
            height: h,
            pixels: LinearPixels::Rgba16Unorm(vec![40_000; (w * h * 4) as usize]),
            white_balance: (5500, 0),
        };
        let piece = |x: u32, y: u32| (50..150).contains(&x) && (20..100).contains(&y);
        let mut shaded = source.clone();
        contact_shadow(&mut shaded, &[[100.5, 110.5]], 0.3, 12.0, |x, y| {
            !piece(x, y)
        });
        let ratio = |x, y| f64::from(pixel(&shaded, x, y)[0]) / 40_000.0;
        assert!((ratio(100, 110) - 0.7).abs() <= 1e-4, "{}", ratio(100, 110));
        assert!(ratio(136, 110) > 0.99, "{}", ratio(136, 110));
        assert!(ratio(100, 146) > 0.99);
        assert_eq!(pixel(&shaded, 100, 110)[3], 40_000, "alpha kept");
        for y in 0..h {
            for x in 0..w {
                if piece(x, y) {
                    assert_eq!(pixel(&shaded, x, y), pixel(&source, x, y), "({x}, {y})");
                }
            }
        }
        assert!(ratio(100, 99) == 1.0 && ratio(100, 100) < 1.0);
    }
}
