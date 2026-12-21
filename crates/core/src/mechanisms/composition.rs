//! MC-27 geometry shared with the Compose editor through `composition_cases.json`.
//!
//! `Frame { w, h }` is Capture One's crop-ignored export after its own orientation.
//! Quarter turns and horizontal flip run first; `turned_frame` swaps dimensions for
//! odd turns. Straighten then rotates clockwise on screen about the centre, and the
//! fractional rect is measured in that turned frame with the origin at the top left.
//! A split forces a 2:1 rect; `orientation = turned` inverts a named shape ratio.
//!
//! Validation reports the first of: turns_range, straighten_range, fraction_range,
//! rect_outside, rect_too_small, off_shape or split_ratio, then rect_outside again
//! if inverse-rotated corners leave the source by more than 1e-6 of its long side.
//! The short rect side must be at least 5% of the turned frame's short side, and a
//! locked ratio may differ by at most one source pixel.
//!
//! Pixel coordinates round half away from zero. A split's width rounds down to an
//! even value and becomes two adjacent, equally wide square halves. Fingerprints
//! compare Capture One geometry to 1e-6 on reals, exact flip and amount, source
//! orientation, and pixel dimensions only when both observations are masters.
use crate::domain::composition::{
    Allowance, CompositionKind, CompositionValues, EditorGeometry, Fingerprint, Frame, FrameSource,
    Orientation, Origin, PixelRect, Rect, ReviewReason, Shape,
};

pub const MIN_RECT_FRACTION: f64 = 0.05;

pub fn turned_frame(frame: Frame, quarter_turns: u8) -> Frame {
    if quarter_turns % 2 == 1 {
        Frame {
            w: frame.h,
            h: frame.w,
        }
    } else {
        frame
    }
}

/// A plate's source-frame coverage expressed on the turned and flipped frame.
pub fn turned_allowance(
    source: Allowance,
    quarter_turns: u8,
    flip: crate::domain::composition::Flip,
) -> Allowance {
    let mut result = match quarter_turns % 4 {
        0 => source,
        1 => Allowance {
            left: source.bottom,
            right: source.top,
            top: source.left,
            bottom: source.right,
        },
        2 => Allowance {
            left: source.right,
            right: source.left,
            top: source.bottom,
            bottom: source.top,
        },
        _ => Allowance {
            left: source.top,
            right: source.bottom,
            top: source.right,
            bottom: source.left,
        },
    };
    if flip == crate::domain::composition::Flip::Horizontal {
        std::mem::swap(&mut result.left, &mut result.right);
    }
    result
}

/// Inverse of `turned_allowance`: the margins to add around the source pixels.
pub fn source_allowance(
    mut turned: Allowance,
    quarter_turns: u8,
    flip: crate::domain::composition::Flip,
) -> Allowance {
    if flip == crate::domain::composition::Flip::Horizontal {
        std::mem::swap(&mut turned.left, &mut turned.right);
    }
    match quarter_turns % 4 {
        0 => turned,
        1 => Allowance {
            left: turned.top,
            right: turned.bottom,
            top: turned.right,
            bottom: turned.left,
        },
        2 => Allowance {
            left: turned.right,
            right: turned.left,
            top: turned.bottom,
            bottom: turned.top,
        },
        _ => Allowance {
            left: turned.bottom,
            right: turned.top,
            top: turned.left,
            bottom: turned.right,
        },
    }
}

/// Axis-aligned extent of the framed output in the unturned source photo.
pub fn source_box(values: &CompositionValues, frame: Frame) -> Rect {
    let turned = turned_frame(frame, values.quarter_turns);
    let (wt, ht, w0, h0) = (
        turned.w as f64,
        turned.h as f64,
        frame.w as f64,
        frame.h as f64,
    );
    let (sin, cos) = values.straighten.to_radians().sin_cos();
    let mut bounds = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for px in [values.rect.x * wt, (values.rect.x + values.rect.w) * wt] {
        for py in [values.rect.y * ht, (values.rect.y + values.rect.h) * ht] {
            let (dx, dy) = (px - wt / 2.0, py - ht / 2.0);
            let u = (wt / 2.0 + cos * dx + sin * dy).clamp(0.0, wt);
            let v = (ht / 2.0 - sin * dx + cos * dy).clamp(0.0, ht);
            let u = if values.flip == crate::domain::composition::Flip::Horizontal {
                wt - u
            } else {
                u
            };
            let (x, y) = match values.quarter_turns % 4 {
                0 => (u, v),
                1 => (v, h0 - u),
                2 => (w0 - u, h0 - v),
                _ => (w0 - v, u),
            };
            bounds.0 = bounds.0.min(x / w0);
            bounds.1 = bounds.1.min(y / h0);
            bounds.2 = bounds.2.max(x / w0);
            bounds.3 = bounds.3.max(y / h0);
        }
    }
    let x = bounds.0.clamp(0.0, 1.0);
    let y = bounds.1.clamp(0.0, 1.0);
    Rect {
        x,
        y,
        w: bounds.2.clamp(0.0, 1.0) - x,
        h: bounds.3.clamp(0.0, 1.0) - y,
    }
}

#[cfg(test)]
mod ic4_source_box_tests {
    use super::*;
    use crate::domain::composition::{Flip, Shape};
    fn values(rect: Rect) -> CompositionValues {
        CompositionValues {
            kind: CompositionKind::Normal,
            shape: Shape::Original,
            orientation: Orientation::Named,
            quarter_turns: 0,
            flip: Flip::None,
            straighten: 0.0,
            rect,
        }
    }
    fn assert_box(actual: Rect, expected: (f64, f64, f64, f64), tol: f64) {
        for (a, e) in [
            (actual.x, expected.0),
            (actual.y, expected.1),
            (actual.w, expected.2),
            (actual.h, expected.3),
        ] {
            assert!((a - e).abs() <= tol, "{actual:?} expected {expected:?}");
        }
    }
    #[test]
    fn ic4_c3a_normal() {
        assert_box(
            source_box(
                &values(Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 0.5,
                    h: 0.25,
                }),
                Frame { w: 400, h: 300 },
            ),
            (0.0, 0.0, 0.5, 0.25),
            1e-9,
        );
    }
    #[test]
    fn ic4_c3b_turns() {
        for (turn, expected) in [
            (1, (0.0, 0.5, 0.25, 0.5)),
            (2, (0.5, 0.75, 0.5, 0.25)),
            (3, (0.75, 0.0, 0.25, 0.5)),
        ] {
            let mut v = values(Rect {
                x: 0.0,
                y: 0.0,
                w: 0.5,
                h: 0.25,
            });
            v.quarter_turns = turn;
            assert_box(source_box(&v, Frame { w: 400, h: 300 }), expected, 1e-9);
        }
    }
    #[test]
    fn ic4_c3c_flip() {
        let mut v = values(Rect {
            x: 0.0,
            y: 0.0,
            w: 0.5,
            h: 0.25,
        });
        v.flip = Flip::Horizontal;
        assert_box(
            source_box(&v, Frame { w: 400, h: 300 }),
            (0.5, 0.0, 0.5, 0.25),
            1e-9,
        );
    }
    #[test]
    fn ic4_c3d_straighten_and_clamp() {
        let mut v = values(Rect {
            x: 0.5,
            y: 0.5,
            w: 0.25,
            h: 0.25,
        });
        v.straighten = 10.0;
        assert_box(
            source_box(&v, Frame { w: 400, h: 300 }),
            (0.5, 0.442117, 0.278761, 0.304085),
            1e-5,
        );
        v.rect = Rect {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        };
        assert_box(
            source_box(&v, Frame { w: 400, h: 300 }),
            (0.0, 0.0, 1.0, 1.0),
            1e-9,
        );
    }
}
pub fn orientation_of(frame: Frame) -> &'static str {
    if frame.w > frame.h {
        "landscape"
    } else if frame.w < frame.h {
        "portrait"
    } else {
        "square"
    }
}
pub fn shape_ratio(
    kind: CompositionKind,
    shape: Shape,
    orientation: Orientation,
    frame: Frame,
) -> Option<f64> {
    if kind == CompositionKind::Split {
        return Some(2.0);
    }
    let r = match shape {
        Shape::Original => return Some(frame.w as f64 / frame.h as f64),
        Shape::Square => 1.0,
        Shape::FourFive => 4.0 / 5.0,
        Shape::ThreeTwo => 3.0 / 2.0,
        Shape::TwoThree => 2.0 / 3.0,
        Shape::SixteenNine => 16.0 / 9.0,
        Shape::Free => return None,
    };
    Some(if orientation == Orientation::Turned {
        1.0 / r
    } else {
        r
    })
}
pub fn default_rect(
    kind: CompositionKind,
    shape: Shape,
    orientation: Orientation,
    turned: Frame,
) -> Rect {
    let Some(r) = shape_ratio(kind, shape, orientation, turned) else {
        return Rect {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        };
    };
    let frame_ratio = turned.w as f64 / turned.h as f64;
    if r >= frame_ratio {
        let h = frame_ratio / r;
        Rect {
            x: 0.0,
            y: (1.0 - h) / 2.0,
            w: 1.0,
            h,
        }
    } else {
        let w = r / frame_ratio;
        Rect {
            x: (1.0 - w) / 2.0,
            y: 0.0,
            w,
            h: 1.0,
        }
    }
}
pub fn inside_after_straighten(rect: Rect, turned: Frame, straighten: f64) -> bool {
    inside_after_straighten_with_allowance(rect, turned, straighten, Allowance::default())
}

pub fn inside_after_straighten_with_allowance(
    rect: Rect,
    turned: Frame,
    straighten: f64,
    allowance: Allowance,
) -> bool {
    let w = turned.w as f64;
    let h = turned.h as f64;
    let cx = w / 2.0;
    let cy = h / 2.0;
    let (sin, cos) = straighten.to_radians().sin_cos();
    let epsilon = 1e-6 * w.max(h);
    for px in [rect.x * w, (rect.x + rect.w) * w] {
        for py in [rect.y * h, (rect.y + rect.h) * h] {
            let dx = px - cx;
            let dy = py - cy;
            let sx = cx + cos * dx + sin * dy;
            let sy = cy - sin * dx + cos * dy;
            if sx < -allowance.left * w - epsilon
                || sx > (1.0 + allowance.right) * w + epsilon
                || sy < -allowance.top * h - epsilon
                || sy > (1.0 + allowance.bottom) * h + epsilon
            {
                return false;
            }
        }
    }
    true
}
pub fn validate(
    values: &CompositionValues,
    frame: Frame,
    allowance: Allowance,
) -> std::result::Result<(), &'static str> {
    validate_in(values, frame, allowance, None)
}
/// NE16 (book `10M` MC-ND13 §4): [`validate`] for a photo with a perspective: `valid_region`
/// is the valid region in the turned and flipped frame (pixels); the rect must then lie inside
/// it after straighten instead of inside the rotated image. `None` = [`validate`].
pub fn validate_in(
    values: &CompositionValues,
    frame: Frame,
    allowance: Allowance,
    valid_region: Option<&[[f64; 2]]>,
) -> std::result::Result<(), &'static str> {
    if values.quarter_turns > 3 {
        return Err("turns_range");
    }
    if !values.straighten.is_finite() || values.straighten.abs() > 45.0 {
        return Err("straighten_range");
    }
    let r = values.rect;
    if [r.x, r.y, r.w, r.h].iter().any(|v| !v.is_finite())
        || r.x < -allowance.left
        || r.y < -allowance.top
        || r.x > 1.0 + allowance.right
        || r.y > 1.0 + allowance.bottom
        || r.w > 1.0 + allowance.left + allowance.right
        || r.h > 1.0 + allowance.top + allowance.bottom
        || r.w <= 0.0
        || r.h <= 0.0
    {
        return Err("fraction_range");
    }
    if r.x < -allowance.left - 1e-9
        || r.y < -allowance.top - 1e-9
        || r.x + r.w > 1.0 + allowance.right + 1e-9
        || r.y + r.h > 1.0 + allowance.bottom + 1e-9
    {
        return Err("rect_outside");
    }
    let t = turned_frame(frame, values.quarter_turns);
    if (r.w * t.w as f64).min(r.h * t.h as f64) < MIN_RECT_FRACTION * t.w.min(t.h) as f64 {
        return Err("rect_too_small");
    }
    if let Some(ratio) = shape_ratio(values.kind, values.shape, values.orientation, t) {
        if values.kind == CompositionKind::Normal
            && (r.w * t.w as f64 - ratio * r.h * t.h as f64).abs() > 1.0
        {
            return Err("off_shape");
        }
        if values.kind == CompositionKind::Split
            && (r.w * t.w as f64 - 2.0 * r.h * t.h as f64).abs() > 1.0
        {
            return Err("split_ratio");
        }
    }
    if let Some(region) = valid_region {
        if !crate::mechanisms::perspective::rect_in_valid_region(r, t, region, values.straighten) {
            return Err("rect_outside");
        }
    } else if values.straighten != 0.0
        && !inside_after_straighten_with_allowance(r, t, values.straighten, allowance)
    {
        return Err("rect_outside");
    }
    Ok(())
}
/// The rect carried onto a new source frame (P58: the camera preview's frame replaced by Capture
/// One's). Unchanged when it is still valid there; otherwise its locked ratio is re-applied in the
/// new frame and it shrinks about its centre until it lies inside the image again.
pub fn refit_rect(values: &CompositionValues, frame: Frame) -> Rect {
    refit_rect_in(values, frame, None)
}
/// NE16: [`refit_rect`] inside a perspective's valid region (as [`validate_in`]).
pub fn refit_rect_in(
    values: &CompositionValues,
    frame: Frame,
    valid_region: Option<&[[f64; 2]]>,
) -> Rect {
    if validate_in(values, frame, Allowance::default(), valid_region).is_ok() {
        return values.rect;
    }
    let turned = turned_frame(frame, values.quarter_turns);
    let r = values.rect;
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let (mut w, mut h) = (r.w, r.h);
    if let Some(ratio) = shape_ratio(values.kind, values.shape, values.orientation, turned) {
        w = ratio * h * turned.h as f64 / turned.w as f64;
        if w > 1.0 {
            h /= w;
            w = 1.0;
        }
    }
    let place = |w: f64, h: f64| Rect {
        x: (cx - w / 2.0).clamp(0.0, 1.0 - w),
        y: (cy - h / 2.0).clamp(0.0, 1.0 - h),
        w,
        h,
    };
    let mut candidate = values.clone();
    for _ in 0..400 {
        candidate.rect = place(w, h);
        if validate_in(&candidate, frame, Allowance::default(), valid_region).is_ok() {
            return candidate.rect;
        }
        w *= 0.995;
        h *= 0.995;
    }
    default_rect(values.kind, values.shape, values.orientation, turned)
}
pub fn pixel_rect(rect: Rect, turned: Frame) -> PixelRect {
    PixelRect {
        left: (rect.x * turned.w as f64).round() as i64,
        top: (rect.y * turned.h as f64).round() as i64,
        width: (rect.w * turned.w as f64).round() as i64,
        height: (rect.h * turned.h as f64).round() as i64,
    }
}
pub fn split_halves(pixel: PixelRect) -> (PixelRect, PixelRect) {
    let half = (pixel.width / 2).max(0);
    let left = PixelRect {
        width: half,
        height: half,
        ..pixel
    };
    let right = PixelRect {
        left: pixel.left + half,
        width: half,
        height: half,
        ..pixel
    };
    (left, right)
}
pub fn geometry_equal(
    a: &crate::domain::composition::EditorGeometry,
    b: &crate::domain::composition::EditorGeometry,
) -> bool {
    (a.rotation - b.rotation).abs() <= 1e-6
        && (a.keystone_vertical - b.keystone_vertical).abs() <= 1e-6
        && (a.keystone_horizontal - b.keystone_horizontal).abs() <= 1e-6
        && a.flip == b.flip
        && a.keystone_amount == b.keystone_amount
}
/// MC-ND13 §7 (NE12): two fingerprints of which one is native are compatible iff equal
/// (`{native, frame size, raw_decoder, lens_correction, perspective}`); a native one is never
/// compatible with a Capture One or camera one (a source switch has its own rows,
/// [`source_switch_outcome`]).
pub fn fingerprint_compatible(stored: &Fingerprint, observed: &Fingerprint) -> bool {
    if stored.source == FrameSource::Native || observed.source == FrameSource::Native {
        return stored.source == observed.source
            && stored.frame == observed.frame
            && stored.native.is_some()
            && stored.native == observed.native;
    }
    geometry_equal(&stored.geometry, &observed.geometry)
        && orientation_of(stored.frame) == orientation_of(observed.frame)
        && !(stored.source == FrameSource::Master
            && observed.source == FrameSource::Master
            && stored.frame != observed.frame)
}
/// NE12 (projection L20): Capture One's stored geometry "at defaults" (MC-ND13 §7): rotation 0,
/// both keystones 0 and no flip; `keystone_amount` is not looked at.
pub fn geometry_at_defaults(geometry: &EditorGeometry) -> bool {
    geometry.rotation == 0.0
        && geometry.keystone_vertical == 0.0
        && geometry.keystone_horizontal == 0.0
        && geometry.flip == "none"
}

/// NE12 (Amendments v2, card 1 open): whether Capture One's frame and the native frame are the
/// "equal frame size" of MC-ND13 §7. Read literally, as ratified: the integers are equal. Every
/// switch outcome (both directions) asks this one function.
pub fn switch_frames_equal(c1: (u32, u32), native: (u32, u32)) -> bool {
    c1 == native
}

/// What a source switch does to a photo's framing (MC-ND13 §7 rows 2–3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchOutcome {
    /// The rect and state stay; only the frame and fingerprint become the new source's.
    Carried,
    /// The default framing is made again in the new frame (`origin = default`).
    DefaultRemade,
    /// The rect stays and the composition asks for review (`geometry`).
    NeedsReview,
}

/// MC-ND13 §7 rows 2–3 (NE12; applied the same way native → Capture One, projection L12):
/// `stored_geometry` is Capture One's geometry, `old_frame` and `new_frame` the two sources'
/// frames. Capture One's geometry at defaults and equal frames → carried; anything else → the
/// default re-made for `origin = default`, `needs_review` (`geometry`) for `origin = user`.
pub fn source_switch_outcome(
    origin: Origin,
    stored_geometry: &EditorGeometry,
    old_frame: Frame,
    new_frame: Frame,
) -> SwitchOutcome {
    let size = |f: Frame| (f.w.max(0) as u32, f.h.max(0) as u32);
    if geometry_at_defaults(stored_geometry)
        && switch_frames_equal(size(old_frame), size(new_frame))
    {
        return SwitchOutcome::Carried;
    }
    match origin {
        Origin::Default => SwitchOutcome::DefaultRemade,
        Origin::User => SwitchOutcome::NeedsReview,
    }
}
pub fn review_reason(stored: &Fingerprint, observed: &Fingerprint) -> ReviewReason {
    if geometry_equal(&stored.geometry, &observed.geometry) {
        ReviewReason::Frame
    } else {
        ReviewReason::Geometry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::composition::{CompositionKind, Orientation, Shape};
    use serde::de::DeserializeOwned;
    use serde_json::Value;
    fn cases() -> Vec<Value> {
        serde_json::from_str::<Value>(include_str!("composition_cases.json")).unwrap()["cases"]
            .as_array()
            .unwrap()
            .clone()
    }
    fn parse<T: DeserializeOwned>(v: &Value) -> T {
        serde_json::from_value(v.clone()).unwrap()
    }
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-9, "{a} != {b}");
    }
    fn rect_eq(a: Rect, b: Rect) {
        close(a.x, b.x);
        close(a.y, b.y);
        close(a.w, b.w);
        close(a.h, b.h);
    }
    #[test]
    fn c1a_default_rect() {
        for c in cases().into_iter().filter(|c| c["op"] == "default_rect") {
            let i = &c["input"];
            let frame: Frame = parse(&i["frame"]);
            let got = default_rect(
                parse::<CompositionKind>(&i["kind"]),
                parse::<Shape>(&i["shape"]),
                parse::<Orientation>(&i["orientation"]),
                turned_frame(frame, i["turns"].as_u64().unwrap() as u8),
            );
            rect_eq(got, parse(&c["expect"]));
        }
    }
    #[test]
    fn c1b_pixel_rect_and_halves() {
        for c in cases()
            .into_iter()
            .filter(|c| c["op"] == "pixel_rect" || c["op"] == "split_halves")
        {
            let i = &c["input"];
            if c["op"] == "pixel_rect" {
                assert_eq!(
                    pixel_rect(parse(&i["rect"]), parse(&i["frame"])),
                    parse(&c["expect"]),
                    "{}",
                    c["id"]
                );
            } else {
                let (left, right) = split_halves(parse(&i["pixel"]));
                assert_eq!(left, parse(&c["expect"]["left"]));
                assert_eq!(right, parse(&c["expect"]["right"]));
            }
        }
    }
    #[test]
    fn c1c_validate() {
        for c in cases().into_iter().filter(|c| c["op"] == "validate") {
            let i = &c["input"];
            let result = validate(
                &parse(&i["values"]),
                parse(&i["frame"]),
                i["values"]["allowance"]
                    .as_object()
                    .map(|_| parse(&i["values"]["allowance"]))
                    .unwrap_or_default(),
            );
            let actual = result.err().unwrap_or("ok");
            assert_eq!(
                actual,
                c["expect"]["result"].as_str().unwrap(),
                "{}",
                c["id"]
            );
        }
    }
    #[test]
    fn sc11_c2b_allowance_rows() {
        for c in cases().into_iter().filter(|c| {
            c["op"] == "validate" && c["id"].as_str().is_some_and(|id| id.starts_with("sc11-"))
        }) {
            let i = &c["input"];
            let actual = validate(
                &parse(&i["values"]),
                parse(&i["frame"]),
                parse(&i["values"]["allowance"]),
            )
            .err()
            .unwrap_or("ok");
            assert_eq!(
                actual,
                c["expect"]["result"].as_str().unwrap(),
                "{}",
                c["id"]
            );
        }
    }
    #[test]
    fn sc11_c3_negative_pixel_origin() {
        for c in cases().into_iter().filter(|c| {
            c["op"] == "pixel_rect" && c["id"].as_str().is_some_and(|id| id.starts_with("sc11-"))
        }) {
            let i = &c["input"];
            assert_eq!(
                pixel_rect(parse(&i["rect"]), parse(&i["frame"])),
                parse(&c["expect"])
            );
        }
    }
    #[test]
    fn c1d_fingerprint_and_inside() {
        for c in cases()
            .into_iter()
            .filter(|c| c["op"] == "fingerprint" || c["op"] == "inside")
        {
            let i = &c["input"];
            if c["op"] == "fingerprint" {
                let a: Fingerprint = parse(&i["stored"]);
                let b: Fingerprint = parse(&i["observed"]);
                assert_eq!(
                    fingerprint_compatible(&a, &b),
                    c["expect"]["compatible"].as_bool().unwrap(),
                    "{}",
                    c["id"]
                );
                if !fingerprint_compatible(&a, &b) {
                    assert_eq!(
                        review_reason(&a, &b).as_str(),
                        c["expect"]["reason"].as_str().unwrap()
                    );
                }
            } else {
                assert_eq!(
                    inside_after_straighten(
                        parse(&i["rect"]),
                        parse(&i["frame"]),
                        i["straighten"].as_f64().unwrap()
                    ),
                    c["expect"]["inside"].as_bool().unwrap()
                );
            }
        }
    }
}

/// NE12 core mechanisms (book `10M` MC-ND13 §7): the native fingerprint and the source switch.
#[cfg(test)]
mod ne12_tests {
    use super::*;
    use crate::domain::composition::NativeFrame;

    fn native(w: i64, h: i64, decoder: &str) -> Fingerprint {
        Fingerprint {
            frame: Frame { w, h },
            source: FrameSource::Native,
            geometry: EditorGeometry::default(),
            native: Some(NativeFrame {
                raw_decoder: decoder.into(),
                lens_correction: true,
                perspective: None,
            }),
        }
    }

    #[test]
    fn mc_nd13_native_fingerprints_compatible_iff_equal() {
        let a = native(3000, 2000, "8");
        assert!(fingerprint_compatible(&a, &native(3000, 2000, "8")));
        assert!(!fingerprint_compatible(&a, &native(3000, 2000, "7")));
        assert!(!fingerprint_compatible(&a, &native(3000, 2001, "8")));
        let mut perspective = native(3000, 2000, "8");
        perspective.native.as_mut().unwrap().perspective = Some("[0.1,0.1]".into());
        assert!(!fingerprint_compatible(&a, &perspective));
        let mut no_lens = native(3000, 2000, "8");
        no_lens.native.as_mut().unwrap().lens_correction = false;
        assert!(!fingerprint_compatible(&a, &no_lens));
        let capture_one = Fingerprint {
            frame: Frame { w: 3000, h: 2000 },
            source: FrameSource::Preview,
            geometry: EditorGeometry::default(),
            native: None,
        };
        assert!(!fingerprint_compatible(&a, &capture_one));
        assert!(!fingerprint_compatible(&capture_one, &a));
    }

    #[test]
    fn mc_nd13_switch_frames_equal_is_the_literal_reading() {
        assert!(switch_frames_equal((3000, 2000), (3000, 2000)));
        assert!(!switch_frames_equal((2560, 1707), (9504, 6336)));
        assert!(!switch_frames_equal((3000, 2000), (2000, 2000)));
    }

    #[test]
    fn mc_nd13_source_switch_rows() {
        let equal = (Frame { w: 3000, h: 2000 }, Frame { w: 3000, h: 2000 });
        let other = (Frame { w: 3000, h: 2000 }, Frame { w: 2000, h: 2000 });
        let defaults = EditorGeometry::default();
        let rotated = EditorGeometry {
            rotation: 1.5,
            ..EditorGeometry::default()
        };
        let keystoned = EditorGeometry {
            keystone_vertical: 4.0,
            ..EditorGeometry::default()
        };
        let flipped = EditorGeometry {
            flip: "horizontal".into(),
            ..EditorGeometry::default()
        };
        let amount_only = EditorGeometry {
            keystone_amount: 50,
            ..EditorGeometry::default()
        };
        for origin in [Origin::Default, Origin::User] {
            assert_eq!(
                source_switch_outcome(origin, &defaults, equal.0, equal.1),
                SwitchOutcome::Carried
            );
            assert_eq!(
                source_switch_outcome(origin, &amount_only, equal.0, equal.1),
                SwitchOutcome::Carried
            );
        }
        for geometry in [&rotated, &keystoned, &flipped] {
            assert_eq!(
                source_switch_outcome(Origin::Default, geometry, equal.0, equal.1),
                SwitchOutcome::DefaultRemade
            );
            assert_eq!(
                source_switch_outcome(Origin::User, geometry, equal.0, equal.1),
                SwitchOutcome::NeedsReview
            );
        }
        assert_eq!(
            source_switch_outcome(Origin::Default, &defaults, other.0, other.1),
            SwitchOutcome::DefaultRemade
        );
        assert_eq!(
            source_switch_outcome(Origin::User, &defaults, other.0, other.1),
            SwitchOutcome::NeedsReview
        );
    }
}
