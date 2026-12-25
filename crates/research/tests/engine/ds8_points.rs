//! DS8 (book `08D` MC-DI8 "Points", MC-DI13, §32 points 1 and 8): what the owner sees of a
//! delivered drawing is its sheet. One test per criterion row C1 to C4 and C6 of
//! `plans/DS8_sheet_in_the_app.md`; places are read from the pictures' pixels.

use image::RgbaImage;
use psm_core::{
    domain::dimension_guide::{DraftPatch, DraftState, ExampleSource, LineSide, SetupEnd},
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    illustrate::{
        clear::clear_white,
        compose::Frame,
        encode::webp_lossless,
        frame::{DrawingFrame, frame_drawing, framed_size, map_point},
        layer::DrawnLine,
        lines::Placement,
    },
    illustrator::{
        api::{PlaceLine, PlaceView},
        files::{GuideFiles, IllustrationFiles},
        place,
        setup::ExampleSourceOption,
    },
};
use rusqlite::params;
use serde_json::{Value as Json, json};

use crate::ds7_plan::{
    DEPTH, HEIGHT, Product, WIDTH, piece_box, product, sideboard, stepped, text,
};
use crate::id2_runs::TYPE;

// ---- helpers ---------------------------------------------------------------------------------

const CROP: DrawingFrame = DrawingFrame {
    quarter_turns: 0,
    flip_horizontal: false,
    straighten: 3.0,
    rect: (0.1, 0.05, 0.85, 0.8),
};

/// The drawing of view `n` cropped and turned by 3°.
fn crop(p: &Product, n: usize) {
    let (x, y, w, h) = CROP.rect;
    p.s.h
        .service
        .illustration_frame_set(
            p.row(n).id,
            &json!({"kind": "normal", "shape": "free", "orientation": "named",
                    "quarter_turns": 0, "flip": "none", "straighten": CROP.straighten,
                    "rect": {"x": x, "y": y, "w": w, "h": h}})
            .to_string(),
        )
        .unwrap();
}

/// A line down the right side between two marks of the piece.
fn marked_line(p: &Product) -> i64 {
    p.line(
        0,
        DEPTH,
        json!({"rule": "spots", "a": {"spot": "step"}, "b": "floor", "side": "right",
               "direction": "straight"}),
    )
}

fn points(p: &Product, n: usize) -> PlaceView {
    p.s.h.service.illustration_points_get(p.row(n).id).unwrap()
}

fn listed(view: &PlaceView, line: i64) -> PlaceLine {
    view.lines
        .iter()
        .find(|l| l.line_id == line)
        .unwrap()
        .clone()
}

fn open(path: &std::path::Path) -> RgbaImage {
    image::open(path).unwrap().to_rgba8()
}

/// The first opaque pixel of a column, from above.
fn top_of(sheet: &RgbaImage, x: u32) -> f64 {
    let y = (0..sheet.height()).find(|y| sheet.get_pixel(x, *y)[3] > 127);
    f64::from(y.expect("something in the column"))
}

/// Within a pixel of the sheet.
fn close(got: (f64, f64), want: (f64, f64), what: &str) {
    let off = ((got.0 - want.0) * 1600.0, (got.1 - want.1) * 1600.0);
    assert!(
        off.0.abs() <= 1.0 && off.1.abs() <= 1.0,
        "{what}: {got:?}, expected {want:?} (off by {off:?} px)"
    );
}

/// The stored drawing of view `n`, cleared, with its geometry.
fn layer(p: &Product, n: usize) -> (RgbaImage, Json) {
    let row = p.row(n);
    let sha =
        p.s.drawing_of(row.source_photo_id.unwrap())
            .drawing_sha
            .clone();
    let files = IllustrationFiles::new(&p.s.h.app.app.paths.root);
    let rgb = image::open(files.png_path(&sha)).unwrap().to_rgb8();
    (
        clear_white(&rgb).drawing,
        serde_json::from_str(&row.geometry).unwrap(),
    )
}

// ---- C1, C2: points --------------------------------------------------------------------------

/// C1: through a crop and 3° of straightening, an end put on the piece's step comes back where it
/// was put, and the delivered line ends there.
#[test]
fn ds8_c1_a_point_put_on_the_sheet_comes_back_and_the_line_ends_on_it() {
    let p = sideboard();
    let line = marked_line(&p);
    p.draw_own(0, &stepped(500));
    crop(&p, 0);
    let calls = p.calls();
    let shown = points(&p, 0);
    assert_eq!((shown.width, shown.height), (1600, 1600));
    let sheet = open(&shown.drawing_path);
    assert_eq!(sheet.dimensions(), (1600, 1600));
    let step = top_of(&sheet, 1200);
    let (a, b) = ((1200.0 / 1600.0, step / 1600.0), (0.75, 1350.0 / 1600.0));
    p.s.h
        .service
        .illustration_points_set(p.row(0).id, line, None, a, b)
        .unwrap();
    let back = points(&p, 0);
    let placed = listed(&back, line);
    close(placed.a.unwrap(), a, "the first end");
    close(placed.b.unwrap(), b, "the second end");
    assert_eq!(placed.origin.as_deref(), Some("human"));
    assert_eq!(back.drawing_path, shown.drawing_path, "the same sheet");

    // The delivered file: beside the piece runs the 4 px stroke that carries the end out to the
    // number, centred on the end.
    let sheet = p.sheet(0);
    assert_eq!(top_of(&sheet, 1200), step, "the piece did not move");
    let end = top_of(&sheet, 1330) + 2.0;
    assert!(
        (end - step).abs() <= 1.0,
        "the line starts at {end}, the step is at {step}"
    );
    assert_eq!(p.calls(), calls, "zero calls");
}

/// C2: a line with a point the crop removed has no place; points of an earlier build, stored on
/// the unframed drawing, lie on the same spot of the piece.
#[test]
fn ds8_c2_a_cropped_point_is_unplaced_and_older_points_stay_on_the_piece() {
    let p = sideboard();
    let line = marked_line(&p);
    let across = p.line(
        0,
        WIDTH,
        json!({"rule": "spots", "a": {"spot": "left"}, "b": {"spot": "right"},
               "side": "bottom", "direction": "straight"}),
    );
    p.draw_own(0, &stepped(500));
    let (drawing, _) = layer(&p, 0);
    let (w, h) = (f64::from(drawing.width()), f64::from(drawing.height()));
    let solid = |x: u32| f64::from(top_of(&drawing, x) as u32);
    // Two places on the step, as an earlier build stored them; the second
    // line's left end lies in the strip the crop takes away.
    let column = (drawing.width() * 3 / 4, drawing.width() * 5 / 8);
    let ends = [
        (f64::from(column.0) / w, solid(column.0) / h),
        (f64::from(column.1) / w, solid(column.1) / h),
    ];
    let human = json!({
        line.to_string(): {"a": [ends[0].0, ends[0].1], "b": [ends[1].0, ends[1].1]},
        across.to_string(): {"a": [0.03, 0.5], "b": [0.7, 0.5]},
    });
    let id = p.row(0).id;
    p.s.h.query(|c| {
        c.execute(
            "UPDATE illustrations SET human_points=?2,geometry='{}' WHERE id=?1",
            params![id, human.to_string()],
        )
        .unwrap()
    });
    crop(&p, 0);
    let shown = points(&p, 0);
    let gone = listed(&shown, across);
    assert_eq!((gone.a, gone.b, gone.origin), (None, None, None));

    // The same spots, carried to the sheet by hand: the framed drawing, its box, the sheet's box.
    let framed = frame_drawing(&drawing, &CROP);
    let from = piece_box(&framed);
    let to = piece_box(&open(&shown.drawing_path));
    let (fw, fh) = framed_size(&CROP, drawing.dimensions());
    let on_sheet = |p: (f64, f64)| {
        let q = map_point(&CROP, drawing.dimensions(), p).unwrap();
        let along = |v: f64, size: u32, start: i64, len: i64, at: i64, out: i64| {
            (at as f64 + (v * f64::from(size) - start as f64) * out as f64 / len as f64) / 1600.0
        };
        (
            along(q.0, fw, from.0, from.2, to.0, to.2),
            along(q.1, fh, from.1, from.3, to.1, to.3),
        )
    };
    let placed = listed(&shown, line);
    close(placed.a.unwrap(), on_sheet(ends[0]), "on the step");
    close(
        placed.b.unwrap(),
        on_sheet(ends[1]),
        "further left on the step",
    );
    assert_eq!(placed.origin.as_deref(), Some("human"));
}

// ---- C3: the large view and As published -----------------------------------------------------

/// The sideboard with its overall lines, all three views drawn.
fn sideboard_with_lines() -> (Product, i64) {
    let p = sideboard();
    let width = p.line(0, WIDTH, json!({"rule": "extent", "side": "bottom"}));
    p.line(0, HEIGHT, json!({"rule": "extent", "side": "right"}));
    p.line(1, DEPTH, json!({"rule": "extent", "side": "bottom"}));
    p.draw_recorded(0, "sideboard_front");
    p.draw_recorded(1, "sideboard_side");
    p.draw_recorded(2, "chest_front");
    (p, width)
}

/// Both pictures cover the same pixels; how many differ in colour.
fn recoloured(shown: &RgbaImage, delivered: &RgbaImage) -> usize {
    assert_eq!(shown.dimensions(), (1600, 1600));
    let mut other = 0;
    for (a, b) in shown.pixels().zip(delivered.pixels()) {
        assert_eq!(a[3], b[3], "the same pixels are drawn");
        other += usize::from(a != b);
    }
    other
}

/// C3: the large view with a line highlighted and Settings' As published are the delivered sheet;
/// the highlight changes colour only.
#[test]
fn ds8_c3_the_large_view_and_as_published_are_the_delivered_sheet() {
    let (p, width) = sideboard_with_lines();
    let id = p.row(0).id;
    let delivered = p.sheet(0);
    let service = &p.s.h.service;
    let plain = open(&service.illustration_render(id, None, true).unwrap());
    assert_eq!(plain, delivered);
    let lit = open(&service.illustration_render(id, Some(width), true).unwrap());
    assert!(
        recoloured(&lit, &delivered) > 1000,
        "the line is recoloured"
    );
    // All but the odd soft edge of the other line is the width line under the piece.
    let changed: Vec<u32> = lit
        .enumerate_pixels()
        .filter(|(x, y, a)| *a != delivered.get_pixel(*x, *y))
        .map(|(_, y, _)| y)
        .collect();
    let above = changed.iter().filter(|y| **y < 1360).count();
    assert!(above * 100 < changed.len(), "{above} of {}", changed.len());

    // The same drawing as the view's example, the piece's values as the samples.
    for n in 0..3 {
        service
            .example_use(
                p.views[n],
                p.s.containers[n],
                &ExampleSourceOption {
                    kind: ExampleSource::Piece,
                    illustration_id: Some(p.row(n).id),
                    sku: None,
                    label: String::new(),
                },
            )
            .unwrap();
    }
    let published = open(&service.example_render(p.views[0], None, None).unwrap());
    assert_eq!(published, delivered);
    let lit = open(
        &service
            .example_render(p.views[0], None, Some(width))
            .unwrap(),
    );
    assert!(recoloured(&lit, &delivered) > 1000);
}

// ---- C4: what keeps the old composition ------------------------------------------------------

/// C4: the kept reference, a view's example and the measuring page's drawing have the bytes the
/// old composition gives.
#[test]
fn ds8_c4_reference_example_and_measuring_drawing_keep_their_bytes() {
    let (p, _) = sideboard_with_lines();
    crop(&p, 0);
    let service = &p.s.h.service;
    let row = p.row(0);
    let (drawing, _) = layer(&p, 0);
    let framed = frame_drawing(&drawing, &CROP);

    // The measuring page: the framed drawing layer, its lines normalised on it.
    let measured = service.illustration_drawing_get(row.id).unwrap();
    assert_eq!(
        std::fs::read(&measured.drawing_path).unwrap(),
        webp_lossless(&framed)
    );
    assert_eq!((measured.width, measured.height), framed.dimensions());

    // The reference: the drawing and every placed line, no numbers, in the drawing's own shape.
    service.illustration_keep_as_guide(row.id, true).unwrap();
    let guide = DimensionGuideService::new(p.s.h.app.store())
        .get(TYPE)
        .unwrap();
    let kept = guide
        .references
        .iter()
        .find(|r| r.view_id == p.views[0])
        .unwrap();
    let files = GuideFiles::new(&p.s.h.app.app.paths.root);
    let old_layer = open(&files.path(&kept.drawing_sha));
    let lines = place::view_lines(&guide, p.views[0]);
    let drawn: Vec<DrawnLine> = place::placements_from_geometry(&kept.geometry, &lines)
        .into_iter()
        .map(|(spec, placed)| {
            let place::Placed::One(Placement::Placed(ends)) = placed else {
                panic!("an unplaced line");
            };
            DrawnLine {
                spec,
                placement: Placement::Placed(ends),
                label: None,
                highlight: false,
                group: None,
                total: false,
            }
        })
        .collect();
    assert_eq!(drawn.len(), 2);
    assert_eq!(
        std::fs::read(service.reference_render(p.views[0], None).unwrap()).unwrap(),
        place::webp(&old_layer, &drawn, false, Frame::AsDrawn)
    );

    // The example of a view: the drawing it was made from, untouched.
    let piece =
        p.s.drawing_of(p.row(1).source_photo_id.unwrap())
            .drawing_sha
            .clone();
    service
        .example_use(
            p.views[1],
            p.s.containers[1],
            &ExampleSourceOption {
                kind: ExampleSource::Piece,
                illustration_id: Some(p.row(1).id),
                sku: None,
                label: String::new(),
            },
        )
        .unwrap();
    let example = service
        .example_path(p.views[1], p.s.containers[1])
        .unwrap()
        .unwrap();
    let source = IllustrationFiles::new(&p.s.h.app.app.paths.root).png_path(&piece);
    assert_eq!(
        std::fs::read(example).unwrap(),
        std::fs::read(source).unwrap()
    );
}

// ---- C6: where a new line goes ---------------------------------------------------------------

/// C6: the first width goes below and the first height on the right; a second width goes above the
/// piece, a second height one row further out.
#[test]
fn ds8_c6_a_second_overall_line_is_added_on_the_free_side() {
    let p = product(
        &[
            (WIDTH, text("160")),
            (HEIGHT, text("71")),
            (DEPTH, text("45")),
            ("ds7.inner height", text("60")),
        ],
        &[("Front", &[WIDTH], &[HEIGHT])],
    );
    let add = |key: &str| {
        let guides = p.guides();
        let dimension = guides
            .get(TYPE)
            .unwrap()
            .dimensions
            .iter()
            .find(|d| d.attribute_key == key)
            .unwrap()
            .id;
        let guide = guides.line_add(p.views[0], dimension).unwrap();
        let line = guide
            .lines
            .iter()
            .find(|l| l.dimension_id == dimension)
            .unwrap();
        (line.spec.side, line.spec.row)
    };
    assert_eq!(add(WIDTH), (LineSide::Bottom, 0));
    assert_eq!(add(HEIGHT), (LineSide::Right, 0));
    assert_eq!(add(DEPTH), (LineSide::Top, 0));
    assert_eq!(add("ds7.inner height"), (LineSide::Right, 1));
}

/// Task 4, the assistant: its first proposal of a line across the whole piece takes the top when
/// a width already is below; a line between two inner points keeps the side it was drawn with.
#[test]
fn ds8_c6_the_assistant_proposes_a_second_width_above() {
    // The example's piece spans x 100 to 923 of 1024; the front has its Width below.
    let proposed = |ends: Option<(Json, Json)>| {
        let (s, id) = crate::va4a_setup_call::fixture();
        let guides = DimensionGuideService::new(s.h.app.store());
        let edge = |x: f64| SetupEnd {
            x: x / 1024.0,
            y: 0.7,
            words: None,
        };
        guides
            .draft_update(
                id,
                DraftPatch {
                    a: Some(edge(100.0)),
                    b: Some(edge(923.0)),
                    ..DraftPatch::default()
                },
            )
            .unwrap();
        let mut answer = crate::va4a_setup_call::answer();
        answer["mode"] = json!("outside");
        if let Some((a, b)) = ends {
            for (end, at) in [("a", a), ("b", b)] {
                answer["ends"][end]["x"] = at["x"].clone();
                answer["ends"][end]["y"] = at["y"].clone();
            }
        }
        let draft = crate::va4a_setup_call::run(&s, id, answer);
        assert_eq!(draft.state, DraftState::Proposed);
        let drawn = s.h.model.requests()[0].input["drawn"].clone();
        (draft.side, drawn)
    };
    let (inner, drawn) = proposed(None);
    assert_eq!(inner, LineSide::Bottom);
    // The drawn ends as the assistant sees them: the piece's two edges.
    let (whole, _) = proposed(Some((drawn["a"].clone(), drawn["b"].clone())));
    assert_eq!(whole, LineSide::Top);
}
