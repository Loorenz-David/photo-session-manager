//! NE16 — the four-point perspective at the composition service and in exports (book `10M`
//! MC-ND13 §4–§8, MC-ND12 §2–§4), over `TestApp` and the fake engine. The perspective commands'
//! own rows (C5) are the Tauri command tests in `apps/desktop/src-tauri/src/lib.rs`
//! (`ne16_command_tests`); the arithmetic rows (C1–C3, C4(b)) are `mechanisms/perspective.rs`'s.
use psm_core::{
    Error,
    domain::{
        composition::{Composition, CompositionValues, Frame, Perspective, Rect, Shape},
        develop::{DevelopSource, Layer, LayerName},
        output::OutputFormat,
        photo::Classification,
    },
    mechanisms::{
        canon::canon,
        perspective::{
            PerspectiveFrame, Point, default_rect_in, perspective_frame, rect_in_valid_region,
        },
    },
};
use psm_testkit::{TestApp, fake_develop::SyntheticScene};
use serde_json::json;
use std::fs;

/// The scene's size (3:2, as the camera's 9504 × 6336).
const W: u32 = 600;
const H: u32 = 400;
/// The shared case of a 1.5 : 1 rectangle seen at a 25° / 10° tilt with a 35 mm lens
/// (`perspective_cases.json` `aspect.projected`).
fn points() -> [[f64; 2]; 4] {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../core/src/mechanisms/perspective_cases.json"
    ))
    .unwrap();
    serde_json::from_value(cases["aspect"]["projected"]["points"].clone()).unwrap()
}
const RED: [u8; 3] = [220, 40, 40];
const GREEN: [u8; 3] = [40, 200, 60];
const BLUE: [u8; 3] = [40, 60, 220];
const YELLOW: [u8; 3] = [230, 210, 40];

fn native_app() -> TestApp {
    let mut a = TestApp::with_fake_document().unwrap();
    a.settings_set(&json!({"development": {"source": "native", "shadow_previews": false}}))
        .unwrap();
    a
}
/// A new session `sku` with one Main photo of `scene`, developed natively.
fn shoot(a: &TestApp, sku: &str, scene: &SyntheticScene) -> (i64, i64) {
    let session = a
        .items()
        .create_local(sku, sku, "Sideboard", None)
        .unwrap()
        .1
        .session
        .id;
    let path = scene.write(&a.capture_root().join(sku), "A").unwrap();
    let raw = canon(&path).unwrap();
    a.fake.add_image(&raw, &["A"], true);
    a.watcher_event(&path).unwrap();
    a.tick(1000).unwrap();
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    let photo: i64 = conn
        .query_row("SELECT id FROM photos WHERE raw_path=?1", [raw], |r| {
            r.get(0)
        })
        .unwrap();
    a.review().classify(photo, Classification::Main).unwrap();
    (session, photo)
}
fn source() -> Frame {
    Frame {
        w: i64::from(W),
        h: i64::from(H),
    }
}
/// C7(b)'s surface: small and low on the left of the photo, so its rectified place in the
/// perspective frame is far from its place in the source (a mask sampled without `H` would
/// read the surface's right half or the background at the left half's sample points).
const LOW_LEFT: [[f64; 2]; 4] = [[0.05, 0.55], [0.4, 0.5], [0.42, 0.95], [0.02, 0.92]];
fn frame_of(points: [[f64; 2]; 4]) -> PerspectiveFrame {
    perspective_frame(
        &Perspective {
            points,
            aspect: 1.0,
        },
        source(),
        Some(35.0),
    )
    .unwrap()
}
fn frame_of_points() -> PerspectiveFrame {
    frame_of(points())
}
fn set_perspective(a: &TestApp, id: i64) -> Composition {
    set_points(a, id, points())
}
fn set_points(a: &TestApp, id: i64, points: [[f64; 2]; 4]) -> Composition {
    let revision = a.composition(id).unwrap().revision;
    a.app
        .compositions
        .set_perspective(id, points, 1.0, revision)
        .unwrap()
}
fn free(c: &Composition, rect: Rect) -> CompositionValues {
    let mut values = c.values().unwrap();
    values.shape = Shape::Free;
    values.rect = rect;
    values
}
/// The rect covering exactly the rectified surface (the perspective's rectangle).
fn whole_rectangle(pf: &PerspectiveFrame) -> Rect {
    let (w, h) = (pf.frame.w as f64, pf.frame.h as f64);
    Rect {
        x: pf.rectangle[0][0] / w,
        y: pf.rectangle[0][1] / h,
        w: (pf.rectangle[1][0] - pf.rectangle[0][0]) / w,
        h: (pf.rectangle[3][1] - pf.rectangle[0][1]) / h,
    }
}
fn export(a: &TestApp, session: i64) {
    a.app.export.set_format(OutputFormat {
        long_edge: 300,
        quality: 95,
    });
    a.app.export.run(session).unwrap();
    for _ in 0..20 {
        a.tick(0).unwrap();
    }
}
fn near(actual: [u8; 3], expected: [u8; 3], tolerance: i16) -> bool {
    (0..3).all(|i| (i16::from(actual[i]) - i16::from(expected[i])).abs() <= tolerance)
}

/// A slanted edge of the valid region (one that is not on the frame's border), as its
/// midpoint and outward unit normal, in frame pixels.
fn slanted_edge(pf: &PerspectiveFrame) -> (Point, Point) {
    let v = &pf.valid;
    let area: f64 = (0..v.len())
        .map(|i| v[i][0] * v[(i + 1) % v.len()][1] - v[(i + 1) % v.len()][0] * v[i][1])
        .sum();
    (0..v.len())
        .map(|i| (v[i], v[(i + 1) % v.len()]))
        .filter(|(a, b)| (a[0] - b[0]).abs() > 5.0 && (a[1] - b[1]).abs() > 5.0)
        .map(|(a, b)| -> (Point, Point) {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            // Clockwise polygon on screen (positive area, y down): outward is (dy, −dx).
            let s = area.signum();
            (
                [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
                [s * dy / len, -s * dx / len],
            )
        })
        .max_by(|x, y| room(pf, x).total_cmp(&room(pf, y)))
        .expect("the region has a slanted edge")
}
/// How far from `edge`'s midpoint along its outward normal the frame's box ends (pixels).
fn room(pf: &PerspectiveFrame, edge: &(Point, Point)) -> f64 {
    let ([mx, my], [nx, ny]) = *edge;
    let along = |m: f64, n: f64, end: f64| {
        if n > 1e-9 {
            (end - m) / n
        } else if n < -1e-9 {
            -m / n
        } else {
            f64::INFINITY
        }
    };
    along(mx, nx, pf.frame.w as f64).min(along(my, ny, pf.frame.h as f64))
}
/// The four corners of a rect, each as a rect of no size (a point for `rect_in_valid_region`).
fn corners(r: Rect) -> [Rect; 4] {
    [
        (r.x, r.y),
        (r.x + r.w, r.y),
        (r.x + r.w, r.y + r.h),
        (r.x, r.y + r.h),
    ]
    .map(|(x, y)| Rect {
        x,
        y,
        w: 0.0,
        h: 0.0,
    })
}
/// A free rect of `size` (fractions) with one corner at `corner` (pixels) and the rest on the
/// side `into` points to.
fn rect_from_corner(pf: &PerspectiveFrame, corner: Point, into: Point, size: f64) -> Rect {
    let (w, h) = (pf.frame.w as f64, pf.frame.h as f64);
    let (cx, cy) = (corner[0] / w, corner[1] / h);
    Rect {
        x: if into[0] >= 0.0 { cx } else { cx - size },
        y: if into[1] >= 0.0 {
            cy
        } else {
            cy - size * w / h
        },
        w: size,
        h: size * w / h,
    }
}

#[test]
fn ne16_c4a_set_refuses_a_rect_outside_the_valid_region() {
    let a = native_app();
    let (_, id) = shoot(&a, "K", &SyntheticScene::new(W, H));
    let with_perspective = set_perspective(&a, id);
    let pf = frame_of_points();
    assert_eq!(with_perspective.frame(), Some(pf.frame));
    let long = pf.frame.w.max(pf.frame.h) as f64;
    let ratio = pf.frame.w as f64 / pf.frame.h as f64;

    // Inside: a 10 % rect about the rectangle's centre.
    let c = pf.rectangle_centre();
    let inside = Rect {
        x: c[0] / pf.frame.w as f64 - 0.05,
        y: c[1] / pf.frame.h as f64 - 0.05,
        w: 0.1,
        h: 0.1,
    };
    let saved = a
        .app
        .compositions
        .set(id, free(&with_perspective, inside))
        .unwrap();
    assert_eq!(saved.rect, Some(inside));

    let (mid, out) = slanted_edge(&pf);
    let into = [-out[0], -out[1]];
    // One corner 0.5 % (of the long side) outside the slanted edge, the other three inside.
    let corner = [
        mid[0] + 0.005 * long * out[0],
        mid[1] + 0.005 * long * out[1],
    ];
    let one_out = rect_from_corner(&pf, corner, into, 0.08);
    let corner_in = [
        mid[0] - 0.005 * long * out[0],
        mid[1] - 0.005 * long * out[1],
    ];
    let shifted_in = rect_from_corner(&pf, corner_in, into, 0.08);
    assert!(
        rect_in_valid_region(shifted_in, pf.frame, &pf.valid, 0.0),
        "the same rect 0.5 % inside the edge is valid"
    );
    // Inside the frame's box, wholly beyond a slanted edge: at a corner of the box that the
    // region leaves out, every corner of the rect outside the region.
    let size = 0.06;
    let beyond = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .into_iter()
        .map(|(x, y): (f64, f64)| Rect {
            x: x * (1.0 - size),
            y: y * (1.0 - size * ratio),
            w: size,
            h: size * ratio,
        })
        .find(|r| {
            corners(*r)
                .iter()
                .all(|c| !rect_in_valid_region(*c, pf.frame, &pf.valid, 0.0))
        })
        .expect("a corner of the box is outside the region");
    for r in [one_out, beyond] {
        assert!(
            r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= 1.0 && r.y + r.h <= 1.0,
            "{r:?}"
        );
    }
    for r in [one_out, beyond] {
        assert!(
            matches!(
                a.app.compositions.set(id, free(&saved, r)),
                Err(Error::CompositionInvalid { ref reason }) if reason == "rect_outside"
            ),
            "{r:?}"
        );
        assert_eq!(a.composition(id).unwrap(), saved);
    }
}

#[test]
fn ne16_c4b_reset_makes_the_largest_square_at_the_rectangle_centre() {
    let a = native_app();
    let (_, id) = shoot(&a, "K", &SyntheticScene::new(W, H));
    let with_perspective = set_perspective(&a, id);
    a.app
        .compositions
        .set(
            id,
            free(
                &with_perspective,
                Rect {
                    x: 0.4,
                    y: 0.4,
                    w: 0.2,
                    h: 0.2,
                },
            ),
        )
        .unwrap();
    let reset = a.app.compositions.reset(id).unwrap();
    let pf = frame_of_points();
    let expected = default_rect_in(
        reset.kind,
        Shape::Square,
        reset.orientation,
        pf.frame,
        &pf.valid,
        pf.rectangle_centre(),
    );
    assert_eq!(reset.shape, Shape::Square);
    assert_eq!(reset.rect, Some(expected));
    let r = reset.rect.unwrap();
    let grow = 0.001;
    let ratio = pf.frame.w as f64 / pf.frame.h as f64;
    let larger = Rect {
        x: r.x - grow / 2.0,
        y: r.y - grow * ratio / 2.0,
        w: r.w + grow,
        h: r.h + grow * ratio,
    };
    assert!(!rect_in_valid_region(larger, pf.frame, &pf.valid, 0.0));
}

#[test]
fn ne16_c6a_copy_paste_and_apply_never_carry_the_perspective() {
    let a = native_app();
    let (_, source_photo) = shoot(&a, "K", &SyntheticScene::new(W, H));
    let (_, pasted) = shoot(&a, "J", &SyntheticScene::new(W, H));
    let (_, applied) = shoot(&a, "L", &SyntheticScene::new(W, H));
    let (_, own) = shoot(&a, "M", &SyntheticScene::new(W, H));
    let with_perspective = set_perspective(&a, source_photo);
    let mut framing = free(
        &with_perspective,
        Rect {
            x: 0.45,
            y: 0.4,
            w: 0.1,
            h: 0.15,
        },
    );
    framing.quarter_turns = 1;
    framing.straighten = 2.0;
    let framing = a
        .app
        .compositions
        .set(source_photo, framing)
        .unwrap()
        .values()
        .unwrap();
    let made_on = a.composition(source_photo).unwrap().frame();

    // Copy framing → Paste framing on one photo; Apply composition to selected on another.
    a.app
        .compositions
        .set_made_on(pasted, framing.clone(), made_on)
        .unwrap();
    let result = a
        .app
        .compositions
        .apply_made_on(vec![(applied, framing.clone(), made_on)]);
    assert_eq!(result.applied, vec![applied]);
    for target in [pasted, applied] {
        let c = a.composition(target).unwrap();
        assert_eq!(c.perspective, None, "photo {target}");
        assert_eq!(c.frame(), Some(source()));
        let values = c.values().unwrap();
        assert_eq!(
            (
                values.rect,
                values.quarter_turns,
                values.straighten,
                values.shape
            ),
            (framing.rect, 1, 2.0, Shape::Free)
        );
    }

    // Pasting onto a photo with its own perspective keeps that photo's own.
    let mine = Perspective {
        points: [[0.1, 0.1], [0.9, 0.12], [0.88, 0.9], [0.12, 0.88]],
        aspect: 1.0,
    };
    let revision = a.composition(own).unwrap().revision;
    a.app
        .compositions
        .set_perspective(own, mine.points, mine.aspect, revision)
        .unwrap();
    let own_frame = a.composition(own).unwrap().frame();
    let mut small = framing.clone();
    small.quarter_turns = 0;
    small.straighten = 0.0;
    small.rect = Rect {
        x: 0.45,
        y: 0.45,
        w: 0.1,
        h: 0.1,
    };
    a.app
        .compositions
        .set_made_on(own, small.clone(), own_frame)
        .unwrap();
    let c = a.composition(own).unwrap();
    assert_eq!(c.perspective, Some(mine));
    assert_eq!(c.rect, Some(small.rect));
}

#[test]
fn ne16_c7a_export_rectifies_a_chequered_surface_into_four_quadrants() {
    let a = native_app();
    let scene = SyntheticScene::new(W, H).with_surface(points(), [RED, GREEN, BLUE, YELLOW]);
    let (session, id) = shoot(&a, "K", &scene);
    let with_perspective = set_perspective(&a, id);
    let pf = frame_of_points();
    let rect = whole_rectangle(&pf);
    a.app
        .compositions
        .set(id, free(&with_perspective, rect))
        .unwrap();
    // The same four colours as flat quadrants, exported without a perspective: the colour each
    // takes through the session's look and the JPEG encode.
    let flat = SyntheticScene::new(W, H)
        .with_field(0, 0, W / 2, H / 2, RED)
        .with_field(W / 2, 0, W / 2, H / 2, GREEN)
        .with_field(0, H / 2, W / 2, H / 2, BLUE)
        .with_field(W / 2, H / 2, W / 2, H / 2, YELLOW);
    let (flat_session, flat_id) = shoot(&a, "R", &flat);
    let flat_c = a.composition(flat_id).unwrap();
    a.app
        .compositions
        .set(
            flat_id,
            free(
                &flat_c,
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 1.0,
                    h: 1.0,
                },
            ),
        )
        .unwrap();
    export(&a, session);
    export(&a, flat_session);
    let image = a.decode(&a.export_root().join("K/K_01_main.jpg")).unwrap();
    let reference = a.decode(&a.export_root().join("R/R_01_main.jpg")).unwrap();
    // The format's size: 300 on the long edge, the rect's own ratio on the other.
    let (rw, rh) = (rect.w * pf.frame.w as f64, rect.h * pf.frame.h as f64);
    let expected = if rw >= rh {
        (300, (300.0 * rh / rw).round() as u32)
    } else {
        ((300.0 * rw / rh).round() as u32, 300)
    };
    assert_eq!((image.width(), image.height()), expected);
    let (w, h) = (image.width(), image.height());
    let (fw, fh) = (reference.width(), reference.height());
    for (quadrant, (x, y), (fx, fy)) in [
        ("top-left", (w / 4, h / 4), (fw / 4, fh / 4)),
        ("top-right", (3 * w / 4, h / 4), (3 * fw / 4, fh / 4)),
        ("bottom-left", (w / 4, 3 * h / 4), (fw / 4, 3 * fh / 4)),
        (
            "bottom-right",
            (3 * w / 4, 3 * h / 4),
            (3 * fw / 4, 3 * fh / 4),
        ),
    ] {
        let (actual, colour) = (image.get_pixel(x, y).0, reference.get_pixel(fx, fy).0);
        assert!(
            near(actual, colour, 6),
            "{quadrant} ({x}, {y}): {actual:?}, expected {colour:?}"
        );
    }
}

#[test]
fn ne16_c7b_the_subject_mask_follows_the_perspective_in_outputs() {
    let a = native_app();
    // The Subject is the surface's left half (the fake's mask: every pixel that differs from
    // the scene's background); its right half has the background's colour.
    let grey = [128, 128, 128];
    let left = [96, 96, 96];
    let scene = SyntheticScene::new(W, H).with_surface(LOW_LEFT, [left, grey, left, grey]);
    let (adjusted_session, adjusted) = shoot(&a, "K", &scene);
    let (plain_session, plain) = shoot(&a, "J", &scene);
    let mut subject = Layer::new();
    subject.insert("brightness".into(), json!(70));
    a.app
        .develop_service
        .adjust(adjusted, LayerName::Subject, &subject, None)
        .unwrap();
    let rect = whole_rectangle(&frame_of(LOW_LEFT));
    for id in [adjusted, plain] {
        let c = set_points(&a, id, LOW_LEFT);
        a.app.compositions.set(id, free(&c, rect)).unwrap();
    }
    export(&a, adjusted_session);
    export(&a, plain_session);
    let with = a.decode(&a.export_root().join("K/K_01_main.jpg")).unwrap();
    let without = a.decode(&a.export_root().join("J/J_01_main.jpg")).unwrap();
    let (w, h) = (with.width(), with.height());
    for (x, y) in [(w / 4, h / 4), (w / 4, 3 * h / 4)] {
        let (on, off) = (with.get_pixel(x, y).0[0], without.get_pixel(x, y).0[0]);
        assert!(on >= off + 30, "left half ({x}, {y}): {on} vs {off}");
    }
    for (x, y) in [(3 * w / 4, h / 4), (3 * w / 4, 3 * h / 4)] {
        let (on, off) = (with.get_pixel(x, y).0[0], without.get_pixel(x, y).0[0]);
        assert!(
            on.abs_diff(off) <= 3,
            "right half ({x}, {y}): {on} vs {off}"
        );
    }
}

#[test]
fn ne16_c7c_the_perspective_leaves_the_analysis_key_and_mask_file_alone() {
    let a = native_app();
    let scene = SyntheticScene::new(W, H).with_field(0, 0, 330, 400, [140, 140, 140]);
    let (session, id) = shoot(&a, "K", &scene);
    let mut subject = Layer::new();
    subject.insert("brightness".into(), json!(70));
    a.app
        .develop_service
        .adjust(id, LayerName::Subject, &subject, None)
        .unwrap();
    export(&a, session);
    let key = a.app.develop_service.get(id).unwrap().analysis_key.unwrap();
    let photo = a.store().photo(id).unwrap();
    let pk = psm_core::mechanisms::arrival::path_key(&photo.raw_path);
    let mask = a
        .app
        .paths
        .root
        .join("derived")
        .join(&pk[..2])
        .join(&pk)
        .join(format!("mask-subject-{}.png", &key[..12]));
    let bytes = fs::read(&mask).unwrap();
    set_perspective(&a, id);
    export(&a, session);
    assert_eq!(
        a.app
            .develop_service
            .get(id)
            .unwrap()
            .analysis_key
            .as_deref(),
        Some(key.as_str())
    );
    assert_eq!(fs::read(&mask).unwrap(), bytes);
}

/// Fix 1 (review r1 F1; MC-ND13 §2, §7, MC-ND14 §2): a photo whose session switches to Capture
/// One leaves native with its perspective gone in the same step (no perspective, the native
/// fingerprint's perspective null, the source frame again), and can still be framed and reset.
#[test]
fn ne16_fix1_a_photo_leaving_native_drops_its_perspective_and_can_be_framed() {
    let a = native_app();
    let (session, id) = shoot(&a, "K", &SyntheticScene::new(W, H));
    set_perspective(&a, id);
    a.app
        .develop_service
        .set_session_source(session, DevelopSource::CaptureOne)
        .unwrap();
    let switched = a.composition(id).unwrap();
    assert_eq!(switched.perspective, None);
    assert_eq!(switched.frame(), Some(source()));
    assert_eq!(
        switched
            .fingerprint
            .as_ref()
            .and_then(|f| f.native.as_ref())
            .map(|n| n.perspective.clone()),
        Some(None)
    );
    for _ in 0..20 {
        a.tick(0).unwrap();
    }
    let current = a.composition(id).unwrap();
    let rect = Rect {
        x: 0.1,
        y: 0.1,
        w: 0.5,
        h: 0.5,
    };
    let set = a.app.compositions.set(id, free(&current, rect)).unwrap();
    assert_eq!((set.rect, set.perspective), (Some(rect), None));
    let reset = a.app.compositions.reset(id).unwrap();
    assert_eq!(reset.perspective, None);
    assert_eq!(a.composition(id).unwrap().perspective, None);
}
