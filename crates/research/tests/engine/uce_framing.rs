//! UCe·U1 (book `08D` §28.5; master plan uc illustrator §6 FR): a drawing framed like a picture,
//! through the research engine harness. Rows UCe·C3–C6 (C4(e) and C2, C7 live in the app suite).
//!
//! Fixtures: the Front of `id2_runs::ill` (Width an `extent` line at the bottom, Height at the
//! right) on `sideboard_front`: its drawing layer is landscape unframed, portrait after a quarter
//! turn (the delivered sheet is always square).

use psm_core::domain::{
    dimension_guide::GuideLineSpec,
    illustration::{Illustration, IllustrationState},
};
use psm_research::{
    domain::Stage,
    fakes,
    illustrate::{
        clear::{SILHOUETTE_BORDER_SHARE, clear_white, crop_to_silhouette},
        frame::{DrawingFrame, frame_drawing, framed_size, map_point},
        mask::Mask,
    },
    illustrator::files::IllustrationFiles,
};
use rusqlite::params;
use serde_json::{Value as Json, json};

use crate::cr34_lengths::{dimension_of, guides};
use crate::id2_runs::{H, Ill, TYPE, W, drawing, ill, prices, tampered, tweaked};

// ---- helpers ---------------------------------------------------------------------------------

const TOP: &str = "top of the piece";
const BOTTOM: &str = "bottom of the piece";

fn settings(s: &Ill) {
    *s.h.ill.settings.lock().unwrap() = Some(json!({"quiet_seconds": 1, "prices": prices()}));
}

/// A framing as the window sends it (`CompositionValues`, shape `free`).
fn framing(turns: u8, rect: (f64, f64, f64, f64)) -> String {
    json!({"kind": "normal", "shape": "free", "orientation": "named", "quarter_turns": turns,
           "flip": "none", "straighten": 0.0,
           "rect": {"x": rect.0, "y": rect.1, "w": rect.2, "h": rect.3}})
    .to_string()
}

fn frame(turns: u8, rect: (f64, f64, f64, f64)) -> DrawingFrame {
    DrawingFrame {
        quarter_turns: turns,
        flip_horizontal: false,
        straighten: 0.0,
        rect,
    }
}

/// The Front drawn from `sideboard_front`.
fn front_drawn() -> Ill {
    let s = ill();
    settings(&s);
    s.styled(1, "sideboard_front");
    s.draw();
    s
}

fn png_of(s: &Ill, row: &Illustration) -> std::path::PathBuf {
    let sha = s.drawing_of(row.source_photo_id.unwrap()).drawing_sha;
    IllustrationFiles::new(&s.h.app.app.paths.root).png_path(&sha)
}

/// The stored drawing's cleared layer, its size.
fn layer(s: &Ill, row: &Illustration) -> image::RgbaImage {
    let rgb = image::open(png_of(s, row)).unwrap().to_rgb8();
    clear_white(&rgb).drawing
}

/// The size of the drawing with its framing applied. DS7 re-derivation (MC-DI13): a delivered sheet
/// is always 1600 × 1600, so the framing's turn shows here and in the sheet's bytes.
fn framed_shape(s: &Ill, view: i64) -> (u32, u32) {
    let shown =
        s.h.service
            .illustration_drawing_get(s.view(view).id)
            .unwrap();
    (shown.width, shown.height)
}

fn webp_bytes(s: &Ill, view: i64) -> Vec<u8> {
    std::fs::read(s.webp_path(s.view(view).webp_sha.as_deref().unwrap())).unwrap()
}

fn landscape(size: (u32, u32)) -> bool {
    size.0 > size.1
}

fn stored_framing(s: &Ill, view: i64) -> Option<String> {
    s.h.query(|c| {
        c.query_row(
            "SELECT framing FROM illustrations WHERE session_id=?1 AND view_id=?2",
            params![s.h.session_id, view],
            |r| r.get(0),
        )
        .unwrap()
    })
}

fn geometry(row: &Illustration) -> Json {
    serde_json::from_str(&row.geometry).unwrap()
}

fn at(v: &Json) -> (f64, f64) {
    (v[0].as_f64().unwrap(), v[1].as_f64().unwrap())
}

fn front_line(s: &Ill, key: &str) -> i64 {
    let dimension = dimension_of(s, key);
    guides(s)
        .get(TYPE)
        .unwrap()
        .lines
        .iter()
        .find(|l| l.dimension_id == dimension && l.view_id == s.front)
        .unwrap()
        .id
}

/// An unframed pixel point of a `size` layer in the framed layer, in pixels.
fn mapped_px(f: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> Option<(f64, f64)> {
    let (fw, fh) = framed_size(f, size);
    map_point(f, size, (p.0 / f64::from(size.0), p.1 / f64::from(size.1)))
        .map(|q| (q.0 * f64::from(fw), q.1 * f64::from(fh)))
}

/// The drawing the run delivers for `sideboard_front` (style answer cropped to its silhouette).
fn delivered_mask() -> Mask {
    let answered = fakes::drawing_of_crop(&drawing("sideboard_front"));
    let rgb = image::load_from_memory(&answered).unwrap().to_rgb8();
    clear_white(&crop_to_silhouette(&rgb, SILHOUETTE_BORDER_SHARE)).silhouette
}

/// Two points on the delivered silhouette's middle column, near 30 % and 70 % of its height
/// (normalised).
fn column_points() -> ((f64, f64), (f64, f64)) {
    let mask = delivered_mask();
    let b = mask.bbox().unwrap();
    let x = (b.x0 + b.x1) / 2;
    let solid = |from: u32| {
        (from..=b.y1)
            .find(|y| mask.get(x, *y))
            .expect("a solid row")
    };
    let h = b.y1 - b.y0;
    let (ya, yb) = (solid(b.y0 + h * 3 / 10), solid(b.y0 + h * 7 / 10));
    let (w, hh) = (f64::from(mask.width), f64::from(mask.height));
    (
        (f64::from(x) / w, f64::from(ya) / hh),
        (f64::from(x) / w, f64::from(yb) / hh),
    )
}

/// The Front with its Height line a straight `spots` line between two named ends the model
/// finds on the middle column; drawn.
fn spots_front() -> Ill {
    let s = ill();
    settings(&s);
    let spec: GuideLineSpec = serde_json::from_value(json!({
        "rule": "spots", "a": {"spot": TOP}, "b": {"spot": BOTTOM},
        "side": "right", "direction": "straight"
    }))
    .unwrap();
    guides(&s)
        .line_set(s.front, dimension_of(&s, H), spec)
        .unwrap();
    let (a, b) = column_points();
    s.h.model.reply(
        Stage::Spots,
        "spots",
        json!({"points": [
            {"name": TOP, "found": true, "x": a.0, "y": a.1},
            {"name": BOTTOM, "found": true, "x": b.0, "y": b.1},
        ]}),
    );
    s.styled(1, "sideboard_front");
    s.draw();
    let height = &geometry(&s.view(s.front))[front_line(&s, H).to_string()];
    assert_eq!(height["origin"], "model", "the precondition: {height}");
    s
}

// ---- C3: lines on the framed drawing ---------------------------------------------------------

#[test]
fn uce_c3a_extent_line_placed_again_on_the_framed_silhouette() {
    let s = front_drawn();
    let row = s.view(s.front);
    let width = front_line(&s, W).to_string();
    let before = at(&geometry(&row)[&width]["a"]);
    let rect = (0.2, 0.0, 0.8, 1.0);
    s.h.service
        .illustration_frame_set(row.id, &framing(0, rect))
        .unwrap();
    let layer = layer(&s, &row);
    let size = layer.dimensions();
    assert!(
        before.0 < 0.2 * f64::from(size.0),
        "the precondition: the unframed Width line starts in the cropped strip"
    );
    let f = frame(0, rect);
    let b = Mask::from_alpha(&frame_drawing(&layer, &f)).bbox().unwrap();
    let entry = &geometry(&s.view(s.front))[&width];
    assert_eq!(entry["origin"], "rule", "{entry}");
    let a = mapped_px(&f, size, at(&entry["a"])).unwrap();
    let z = mapped_px(&f, size, at(&entry["b"])).unwrap();
    let near = |got: f64, want: u32| (got - f64::from(want)).abs() <= 1e-6;
    assert!(near(a.0, b.x0) && near(a.1, b.y1), "{a:?} on {b:?}");
    assert!(near(z.0, b.x1) && near(z.1, b.y1), "{z:?} on {b:?}");
}

#[test]
fn uce_c3b_stored_points_move_with_the_framing() {
    let s = spots_front();
    let id = s.view(s.front).id;
    let width = front_line(&s, W);
    s.h.service
        .illustration_points_set(id, width, None, (0.3, 0.8), (0.7, 0.8))
        .unwrap();
    let before = s.view(s.front);
    let height = front_line(&s, H).to_string();
    let stored = |row: &Illustration, end: &str| at(&geometry(row)[&height][end]);
    let f = frame(1, (0.0, 0.0, 1.0, 1.0));
    s.h.service
        .illustration_frame_set(id, &framing(1, f.rect))
        .unwrap();
    let after = s.view(s.front);
    let size = layer(&s, &after).dimensions();
    let shown = s.h.service.illustration_drawing_get(id).unwrap();
    let (fw, fh) = (f64::from(shown.width), f64::from(shown.height));
    assert_eq!((shown.width, shown.height), framed_size(&f, size));
    let px = |p: Option<(f64, f64)>| {
        let p = p.unwrap();
        (p.0 * fw, p.1 * fh)
    };
    let within = |got: (f64, f64), want: (f64, f64)| {
        (got.0 - want.0).abs() <= 1.0 && (got.1 - want.1).abs() <= 1.0
    };
    let spots = shown
        .lines
        .iter()
        .find(|l| l.line_id.to_string() == height)
        .unwrap();
    for (got, end) in [(spots.a, "a"), (spots.b, "b")] {
        let want = mapped_px(&f, size, stored(&before, end)).unwrap();
        assert!(within(px(got), want), "{end}: {got:?} vs {want:?}");
    }
    let human = shown.lines.iter().find(|l| l.line_id == width).unwrap();
    assert_eq!(human.origin.as_deref(), Some("human"));
    // DS8 re-derivation (MC-DI8): put on the sheet, kept as shares of the unframed drawing.
    let kept: Json = serde_json::from_str(&before.human_points).unwrap();
    let kept = &kept[width.to_string()];
    for (got, p) in [(human.a, at(&kept["a"])), (human.b, at(&kept["b"]))] {
        let want = mapped_px(&f, size, (p.0 * f64::from(size.0), p.1 * f64::from(size.1))).unwrap();
        assert!(within(px(got), want), "{got:?} vs {want:?}");
    }
    for end in ["a", "b"] {
        let (old, new) = (stored(&before, end), stored(&after, end));
        assert!(
            (old.0 - new.0).abs() <= 1e-6 && (old.1 - new.1).abs() <= 1e-6,
            "{end}: {old:?} → {new:?}"
        );
    }
    assert_eq!(after.human_points, before.human_points);
}

#[test]
fn uce_c3c_a_model_end_cropped_away_leaves_the_line_unplaced() {
    let s = spots_front();
    let id = s.view(s.front).id;
    s.h.service.illustration_approve(id).unwrap();
    assert!(s.view(s.front).approved);
    // The bottom half: the top spot (30 % of the piece's height) is outside.
    s.h.service
        .illustration_frame_set(id, &framing(0, (0.0, 0.5, 1.0, 0.5)))
        .unwrap();
    let row = s.view(s.front);
    assert_eq!(row.state, IllustrationState::NeedsPoints);
    assert!(
        !row.approved,
        "approval cleared as a value change clears it"
    );
    let shown = s.h.service.illustration_points_get(id).unwrap();
    let height = shown
        .lines
        .iter()
        .find(|l| l.line_id == front_line(&s, H))
        .unwrap();
    assert_eq!((height.a, height.b), (None, None));
}

// ---- C4: every output is framed --------------------------------------------------------------

#[test]
fn uce_c4a_place_points_on_the_framed_drawing() {
    let s = front_drawn();
    let row = s.view(s.front);
    let rect = (0.1, 0.0, 0.8, 1.0);
    let f = frame(1, rect);
    s.h.service
        .illustration_frame_set(row.id, &framing(1, rect))
        .unwrap();
    let size = layer(&s, &row).dimensions();
    // DS8 re-derivation (MC-DI8): what is shown is the sheet, with the framed piece on it.
    let shown = s.h.service.illustration_points_get(row.id).unwrap();
    assert_eq!((shown.width, shown.height), (1600, 1600));
    let sheet = image::open(&shown.drawing_path).unwrap().to_rgba8();
    assert_eq!(sheet.dimensions(), (1600, 1600));
    let (x0, y0, w, h) = crate::ds7_plan::piece_box(&sheet);
    let width = front_line(&s, W);
    let rule = shown.lines.iter().find(|l| l.line_id == width).unwrap();
    for (got, want) in [
        (rule.a.unwrap(), (x0, y0 + h)),
        (rule.b.unwrap(), (x0 + w, y0 + h)),
    ] {
        assert!(
            (got.0 * 1600.0 - want.0 as f64).abs() <= 1.0
                && (got.1 * 1600.0 - want.1 as f64).abs() <= 1.0,
            "a rule's line ends on the piece's edges: {got:?} vs {want:?}"
        );
    }
    s.h.service
        .illustration_points_set(row.id, width, None, (0.5, 0.75), (0.6, 0.75))
        .unwrap();
    let human: Json = serde_json::from_str(&s.view(s.front).human_points).unwrap();
    let unmapped = |q: (f64, f64)| psm_research::illustrate::frame::unmap_point(&f, size, q);
    let (a, b) = (
        at(&human[width.to_string()]["a"]),
        at(&human[width.to_string()]["b"]),
    );
    let framed = s.h.service.illustration_drawing_get(row.id).unwrap();
    let framed = framed.lines.iter().find(|l| l.line_id == width).unwrap();
    for (got, q) in [(a, framed.a.unwrap()), (b, framed.b.unwrap())] {
        let want = unmapped(q);
        assert!(
            (got.0 - want.0).abs() <= 1e-9 && (got.1 - want.1).abs() <= 1e-9,
            "stored {got:?} vs {want:?}"
        );
    }
    let again = s.h.service.illustration_points_get(row.id).unwrap();
    let line = again.lines.iter().find(|l| l.line_id == width).unwrap();
    for (got, want) in [
        (line.a.unwrap(), (0.5, 0.75)),
        (line.b.unwrap(), (0.6, 0.75)),
    ] {
        assert!(
            (got.0 - want.0).abs() <= 1e-6 && (got.1 - want.1).abs() <= 1e-6,
            "{got:?} vs {want:?}"
        );
    }
}

#[test]
fn uce_c4b_render_is_framed() {
    let s = front_drawn();
    let row = s.view(s.front);
    // DS8 re-derivation (MC-DI13): the picture is the delivered sheet, framed as it is.
    let render =
        || std::fs::read(s.h.service.illustration_render(row.id, None, true).unwrap()).unwrap();
    let unframed = render();
    assert_eq!(unframed, webp_bytes(&s, s.front));
    s.h.service
        .illustration_frame_set(row.id, &framing(1, (0.0, 0.0, 1.0, 1.0)))
        .unwrap();
    let framed = render();
    assert_ne!(framed, unframed);
    assert_eq!(framed, webp_bytes(&s, s.front));
}

#[test]
fn uce_c4c_keep_as_guide_keeps_the_framed_drawing() {
    let s = front_drawn();
    let row = s.view(s.front);
    let rect = (0.1, 0.0, 0.8, 1.0);
    let f = frame(1, rect);
    s.h.service
        .illustration_frame_set(row.id, &framing(1, rect))
        .unwrap();
    let size = layer(&s, &row).dimensions();
    s.h.service
        .illustration_keep_as_guide(row.id, true)
        .unwrap();
    let reference = guides(&s)
        .get(TYPE)
        .unwrap()
        .references
        .into_iter()
        .find(|r| r.view_id == s.front)
        .unwrap();
    let file = psm_research::illustrator::files::GuideFiles::new(&s.h.app.app.paths.root)
        .path(&reference.drawing_sha);
    assert_eq!(
        image::image_dimensions(file).unwrap(),
        framed_size(&f, size)
    );
    let kept: Json = serde_json::from_str(&reference.geometry).unwrap();
    let stored = geometry(&s.view(s.front));
    let width = front_line(&s, W).to_string();
    let want = mapped_px(&f, size, at(&stored[&width]["a"])).unwrap();
    let got = at(&kept[&width]["a"]);
    assert!(
        (got.0 - want.0).abs() <= 1e-6 && (got.1 - want.1).abs() <= 1e-6,
        "{got:?} vs {want:?}"
    );
}

#[test]
fn uce_c4d_clearing_gives_the_same_bytes_as_before() {
    let s = front_drawn();
    let row = s.view(s.front);
    let before = webp_bytes(&s, s.front);
    s.h.service
        .illustration_frame_set(row.id, &framing(1, (0.1, 0.1, 0.8, 0.8)))
        .unwrap();
    assert_ne!(webp_bytes(&s, s.front), before);
    s.h.service.illustration_frame_clear(row.id).unwrap();
    assert!(
        webp_bytes(&s, s.front) == before,
        "the unframed bytes again"
    );
    assert_eq!(stored_framing(&s, s.front), None);
}

// ---- C5: a framing lasts as long as its drawing ----------------------------------------------

#[test]
fn uce_c5a_a_place_run_keeps_the_framing() {
    let s = front_drawn();
    let row = s.view(s.front);
    assert!(landscape(framed_shape(&s, s.front)), "the precondition");
    let unframed = webp_bytes(&s, s.front);
    s.h.service
        .illustration_frame_set(row.id, &framing(1, (0.0, 0.0, 1.0, 1.0)))
        .unwrap();
    let framed = webp_bytes(&s, s.front);
    assert!(framed != unframed, "the framing shows on the sheet");
    // Draw with a styled drawing on the slot's photo queues a `place` run (UCa CD.2).
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    s.h.tick(0);
    assert_eq!(s.runs().len(), 2, "the place run ran");
    assert!(stored_framing(&s, s.front).is_some());
    assert!(!landscape(framed_shape(&s, s.front)), "still framed");
    assert!(webp_bytes(&s, s.front) == framed, "the same framed sheet");
}

#[test]
fn uce_c5b_a_new_drawing_clears_the_framing() {
    let s = front_drawn();
    let row = s.view(s.front);
    s.h.service
        .illustration_frame_set(row.id, &framing(1, (0.0, 0.0, 1.0, 1.0)))
        .unwrap();
    assert!(!landscape(framed_shape(&s, s.front)));
    let framed = webp_bytes(&s, s.front);
    s.cut("sideboard_front");
    s.style(tweaked(&drawing("sideboard_front")));
    s.check("check:1", "sideboard_front");
    s.h.service.illustration_redraw(row.id).unwrap();
    s.h.tick(0);
    assert_ne!(s.view(s.front).drawing_id, row.drawing_id, "a new drawing");
    assert_eq!(stored_framing(&s, s.front), None);
    assert!(landscape(framed_shape(&s, s.front)), "unframed");
    assert!(webp_bytes(&s, s.front) != framed, "a new sheet");
}

#[test]
fn uce_c5c_use_other_attempt_clears_the_framing() {
    let s = ill();
    settings(&s);
    let first = tampered();
    s.cut("sideboard_front");
    s.style_for("style:1", first.clone());
    s.style_for("style:2", tweaked(&first));
    s.check("check:1", "sideboard_front_TAMPERED");
    s.check("check:2", "sideboard_front_TAMPERED");
    s.shoot(1, "sideboard_front");
    s.draw();
    let row = s.view(s.front);
    assert_eq!(row.state, IllustrationState::NeedsCheck);
    s.h.service
        .illustration_frame_set(row.id, &framing(1, (0.0, 0.0, 1.0, 1.0)))
        .unwrap();
    assert!(!landscape(framed_shape(&s, s.front)));
    let framed = webp_bytes(&s, s.front);
    s.h.service.illustration_use_other(row.id).unwrap();
    assert_eq!(stored_framing(&s, s.front), None);
    s.h.tick(0);
    assert!(landscape(framed_shape(&s, s.front)), "unframed");
    assert!(webp_bytes(&s, s.front) != framed, "a new sheet");
}

// ---- C6: a published session's drawing framed ------------------------------------------------

#[test]
fn uce_c6_framing_a_published_drawing_is_a_redraw() {
    let s = front_drawn();
    let row = s.view(s.front);
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2,published_seq=change_seq WHERE id=?1",
            params![s.h.session_id, s.h.now()],
        )
        .unwrap()
    });
    let published_seq =
        s.h.app
            .store()
            .session(s.h.session_id)
            .unwrap()
            .session
            .published_seq;
    s.h.service
        .illustration_frame_set(row.id, &framing(1, (0.0, 0.0, 1.0, 1.0)))
        .unwrap();
    let kinds: Vec<String> = s.h.query(|c| {
        c.prepare("SELECT kind FROM session_changes WHERE session_id=?1 AND seq>?2 ORDER BY seq")
            .unwrap()
            .query_map(params![s.h.session_id, published_seq], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    });
    assert_eq!(kinds, ["drawing_redrawn"]);
}
