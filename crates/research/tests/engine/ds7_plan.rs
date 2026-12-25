//! DS7 (book `08D` MC-DI7 to MC-DI12, M-DI8, M-DI9, M-DI10, M-DI13): the drawings of a session are
//! planned together, delivered as PNG sheets, and composed again exactly when their sheet key
//! changes, in one transaction and with no call. One test per criterion row of
//! `plans/DS7_product_plan.md` (C8(c), a publish that ends, is the testkit's
//! `sheet/ds7_after_publish.rs`). The files' pixels are read; the piece is drawn by the test or is
//! a recorded drawing; "zero calls" counts what the fake image edit and the fake model received.

use std::sync::{Arc, Mutex};

use image::{Rgb, RgbImage, RgbaImage};
use psm_core::{
    domain::{
        attribute::{AiStatus, AttributeGroup, CoreType, Definition, Provenance, Value},
        dimension_guide::GuideLineSpec,
        illustration::{DeliveredFormat, Illustration, IllustrationState},
    },
    ports::store::Store,
    services::{dimension_guide::DimensionGuideService, templates::TemplatesService},
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    domain::RunState,
    illustrate::{clear::clear_white, cutout::FakeCutout, palette::WOOD},
    illustrator::{api::IllustrationCard, files::IllustrationFiles},
};
use rusqlite::params;
use serde_json::{Value as Json, json};

use crate::harness::Harness;
use crate::id2_after::logged;
use crate::id2_runs::{Ill, TYPE, confirm, png, prices};

pub(crate) const WIDTH: &str = "ds7.width";
pub(crate) const HEIGHT: &str = "ds7.height";
pub(crate) const DEPTH: &str = "ds7.depth";
const EXTENSIONS: &str = "ds7.extensions";
const COUNT: &str = "ds7.extensions_count";

// ---- the product -----------------------------------------------------------------------------

/// A view: its name, and what it is drawn at.
pub(crate) type ViewSpec<'a> = (&'a str, &'a [&'a str], &'a [&'a str]);

/// A product whose views have a shot each (view `n` on shot `n + 1`), a confirmed size and no
/// lines; nothing is drawn yet.
pub(crate) struct Product {
    pub(crate) s: Ill,
    pub(crate) views: Vec<i64>,
}

pub(crate) fn text(cm: &str) -> Json {
    json!(cm)
}

pub(crate) fn product(values: &[(&str, Json)], views: &[ViewSpec<'_>]) -> Product {
    let mut h = Harness::new();
    let other_session = h.session_id;
    let definitions: Vec<Definition> = values
        .iter()
        .map(|(key, _)| Definition {
            integration: "ds7".into(),
            key: (*key).into(),
            label: (*key).trim_start_matches("ds7.").into(),
            core_type: match *key {
                EXTENSIONS => CoreType::DecimalList,
                COUNT => CoreType::Integer,
                _ => CoreType::Decimal,
            },
            choices: vec![],
            validations: json!({}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        })
        .collect();
    h.app
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("ds7", &definitions))
        .unwrap();
    let templates = TemplatesService::new(
        h.app.store(),
        h.app.clock.as_ref(),
        &ImageOpsImpl,
        h.app.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    let mut containers = Vec::new();
    for _ in views {
        containers = templates
            .container_add(t.id, None)
            .unwrap()
            .containers
            .iter()
            .map(|c| c.id)
            .collect();
    }
    let guides = DimensionGuideService::new(h.app.store());
    for (key, _) in values.iter().filter(|(key, _)| *key != COUNT) {
        guides.dimension_add(TYPE, key).unwrap();
    }
    let guide = guides.get(TYPE).unwrap();
    if let Some(d) = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == EXTENSIONS)
    {
        guides
            .dimension_count_field(d.id, Some(COUNT), Some("ds7"))
            .unwrap();
    }
    let mut ids = Vec::new();
    for ((name, horizontal, vertical), container) in views.iter().zip(&containers) {
        let guide = guides.view_add(TYPE, name, Some(*container), None).unwrap();
        let view = guide.views.last().unwrap().id;
        for line in guide.lines.iter().filter(|l| l.view_id == view) {
            guides.line_remove(line.id).unwrap();
        }
        confirm(&guides, view, horizontal, vertical);
        ids.push(view);
    }
    let (item, session) = h
        .app
        .items()
        .create_local("DS7-1", "A piece", TYPE, None)
        .unwrap();
    h.item_id = item.id;
    h.session_id = session.session.id;
    *h.ill.settings.lock().unwrap() = Some(json!({"quiet_seconds": 1, "prices": prices()}));
    let p = Product {
        s: Ill {
            h,
            containers,
            front: ids[0],
            side: ids[ids.len() - 1],
            other_session,
        },
        views: ids,
    };
    for (key, value) in values {
        p.put(key, value.clone());
    }
    p
}

/// The sideboard of master plan §4.6: width 160, height 71, depth 45.
pub(crate) fn sideboard() -> Product {
    product(
        &[
            (WIDTH, text("160")),
            (HEIGHT, text("71")),
            (DEPTH, text("45")),
        ],
        &[
            ("Front", &[WIDTH], &[HEIGHT]),
            ("Side", &[DEPTH], &[HEIGHT]),
            ("Top", &[WIDTH], &[DEPTH]),
        ],
    )
}

pub(crate) fn sideboard_drawn() -> Product {
    let p = sideboard();
    p.draw_recorded(0, "sideboard_front");
    p.draw_recorded(1, "sideboard_side");
    p.draw_recorded(2, "chest_front");
    p
}

impl Product {
    pub(crate) fn guides(&self) -> DimensionGuideService<'_> {
        DimensionGuideService::new(self.s.h.app.store())
    }
    pub(crate) fn put(&self, key: &str, value: Json) {
        self.s.h.put(&Value {
            item_id: self.s.h.item_id,
            key: key.into(),
            value: value.to_string(),
            valid: true,
            provenance: Provenance::Human,
            ai_evidence: None,
            ai_confidence: None,
            ai_status: None::<AiStatus>,
            ai_reason: None,
            ai_sources: None,
            ai_prior: None,
            updated_at: self.s.h.now(),
        });
    }
    /// The session is noted and looked at once: a value or the guide changed.
    pub(crate) fn scan(&self) {
        self.s.h.service.illustrator_noted(self.s.h.session_id);
        self.s.h.tick(0);
    }
    /// A line of `key` on view `n`.
    pub(crate) fn line(&self, n: usize, key: &str, spec: Json) -> i64 {
        let dimension = self
            .guides()
            .get(TYPE)
            .unwrap()
            .dimensions
            .iter()
            .find(|d| d.attribute_key == key)
            .unwrap()
            .id;
        let spec: GuideLineSpec = serde_json::from_value(spec).unwrap();
        self.guides()
            .line_set(self.views[n], dimension, spec)
            .unwrap()
            .lines
            .iter()
            .find(|l| l.view_id == self.views[n] && l.dimension_id == dimension)
            .unwrap()
            .id
    }
    /// View `n`'s photo is taken and its drawing delivered: the recorded drawing `name`.
    pub(crate) fn draw_recorded(&self, n: usize, name: &str) {
        self.s.styled(n as i64 + 1, name);
        self.s.draw();
        self.delivered_run(n);
    }
    /// The same with a drawing of the test's own.
    pub(crate) fn draw_own(&self, n: usize, drawn: &RgbImage) {
        self.s
            .h
            .ill
            .cutout
            .set(FakeCutout::new(clear_white(drawn).silhouette));
        self.s.style(png(drawn));
        self.s.check("check:1", "sideboard_front");
        self.s.shoot(n as i64 + 1, "sideboard_front");
        self.s.draw();
        self.delivered_run(n);
    }
    fn delivered_run(&self, n: usize) {
        assert_eq!(
            self.s.runs().last().unwrap().state,
            RunState::Finished,
            "view {n} drawn"
        );
        assert!(self.row(n).drawing_id.is_some());
    }
    pub(crate) fn row(&self, n: usize) -> Illustration {
        self.s.view(self.views[n])
    }
    pub(crate) fn rows(&self) -> Vec<Illustration> {
        (0..self.views.len()).map(|n| self.row(n)).collect()
    }
    fn files(&self) -> IllustrationFiles {
        IllustrationFiles::new(&self.s.h.app.app.paths.root)
    }
    /// The sheet view `n` delivered: a PNG of 1600 × 1600.
    pub(crate) fn sheet(&self, n: usize) -> RgbaImage {
        let row = self.row(n);
        assert_eq!(row.file_format, DeliveredFormat::Png);
        let path = self
            .files()
            .delivered_path(row.webp_sha.as_deref().unwrap(), row.file_format);
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(
            image::guess_format(&bytes).unwrap(),
            image::ImageFormat::Png
        );
        let sheet = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(sheet.dimensions(), (1600, 1600));
        sheet
    }
    pub(crate) fn approve_all(&self) {
        for row in self.rows() {
            self.s.h.service.illustration_approve(row.id).unwrap();
        }
    }
    fn card(&self, n: usize) -> IllustrationCard {
        self.s
            .h
            .service
            .illustrations_list(self.s.h.session_id)
            .unwrap()
            .cards
            .into_iter()
            .find(|c| c.view_id == self.views[n])
            .unwrap()
    }
    /// Every paid call the fakes received.
    pub(crate) fn calls(&self) -> usize {
        self.s.h.ill.image.requests().len() + self.s.h.model.requests().len()
    }
    /// The drawings as a build before the sheet left them: a WebP each, layout 3, no key, only the
    /// lines' values in the snapshot.
    pub(crate) fn old_layout(&self) {
        for (n, row) in self.rows().into_iter().enumerate() {
            let old = self
                .files()
                .put_webp(format!("a WebP of layout 3, view {n}").as_bytes())
                .unwrap();
            let mut values: serde_json::Map<String, Json> =
                serde_json::from_str(&row.values_snapshot).unwrap();
            values.retain(|key, _| !key.starts_with("size:"));
            self.s.h.query(|c| {
                c.execute(
                    "UPDATE illustrations SET webp_sha=?2,file_format='webp',sheet_key=NULL,\
                     layout_version=3,values_snapshot=?3 WHERE id=?1",
                    params![row.id, old, Json::Object(values).to_string()],
                )
                .unwrap()
            });
        }
    }
    pub(crate) fn publish(&self) {
        self.s.h.query(|c| {
            c.execute(
                "UPDATE sessions SET published_at=?2,published_seq=change_seq WHERE id=?1",
                params![self.s.h.session_id, self.s.h.now()],
            )
            .unwrap()
        });
    }
    /// (change_seq, published_seq): apart = "changed after publishing".
    pub(crate) fn seqs(&self) -> (i64, i64) {
        self.s.h.query(|c| {
            c.query_row(
                "SELECT change_seq,published_seq FROM sessions WHERE id=?1",
                [self.s.h.session_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap()
        })
    }
    /// The `.png` and `.webp` files of the illustrator's folder.
    fn files_on_disk(&self) -> usize {
        let root = self.s.h.app.app.paths.root.join("illustrations");
        std::fs::read_dir(root)
            .unwrap()
            .flatten()
            .filter(|d| d.path().is_dir() && d.file_name().len() == 2)
            .flat_map(|d| std::fs::read_dir(d.path()).unwrap().flatten())
            .count()
    }
}

// ---- pixels ----------------------------------------------------------------------------------

/// The box of the opaque pixels: (x0, y0, width, height).
pub(crate) fn piece_box(sheet: &RgbaImage) -> (i64, i64, i64, i64) {
    let mut b = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
    for (x, y, p) in sheet.enumerate_pixels() {
        if p[3] > 127 {
            let (x, y) = (i64::from(x), i64::from(y));
            b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
    }
    (b.0, b.1, b.2 - b.0 + 1, b.3 - b.1 + 1)
}

pub(crate) fn near(got: i64, want: i64, what: &str) {
    assert!(
        (got - want).abs() <= 1,
        "{what}: {got}, expected {want} ± 1"
    );
}

/// The piece fills `width` × `height`, centred, its feet on the floor line.
pub(crate) fn stands(sheet: &RgbaImage, width: i64, height: i64) {
    let (x0, y0, w, h) = piece_box(sheet);
    near(w, width, "width");
    near(h, height, "height");
    near(y0 + h, 1360, "the feet");
    near(x0 + w / 2, 800, "the centre");
}

/// Seen from above: centred on the sheet.
fn lies(sheet: &RgbaImage, width: i64, height: i64) {
    let (x0, y0, w, h) = piece_box(sheet);
    near(w, width, "width");
    near(h, height, "height");
    near(x0 + w / 2, 800, "the centre, across");
    near(y0 + h / 2, 800, "the centre, down");
}

/// A solid piece on white, the size of the recorded drawings. Its left half starts at y 300, its
/// right half at `step`.
pub(crate) fn stepped(step: u32) -> RgbImage {
    let mut out = RgbImage::from_pixel(1254, 1254, Rgb([255, 255, 255]));
    for y in 300..900 {
        for x in 200..1050 {
            if x < 625 || y >= step {
                out.put_pixel(x, y, Rgb(WOOD));
            }
        }
    }
    out
}

/// A solid block.
fn block() -> RgbImage {
    stepped(300)
}

// ---- C1: the sheet ---------------------------------------------------------------------------

#[test]
fn ds7_c1a_sideboard_on_the_sheet() {
    let p = sideboard_drawn();
    stands(&p.sheet(0), 1020, 453);
    stands(&p.sheet(1), 287, 453);
    lies(&p.sheet(2), 1020, 287);
    assert!(p.rows().iter().all(|r| r.sheet_key.is_some()));
}

#[test]
fn ds7_c1b_extending_table_on_the_sheet() {
    let p = product(
        &[
            (WIDTH, text("180")),
            (DEPTH, text("90")),
            (HEIGHT, text("75")),
            (EXTENSIONS, json!(["45", "45"])),
            (COUNT, json!(2)),
        ],
        &[
            ("Front", &[WIDTH], &[HEIGHT]),
            ("Side", &[DEPTH], &[HEIGHT]),
            ("Top", &[WIDTH], &[DEPTH]),
            ("Extended", &[WIDTH, EXTENSIONS], &[HEIGHT]),
        ],
    );
    p.draw_recorded(0, "sideboard_front");
    p.draw_recorded(1, "sideboard_side");
    p.draw_recorded(2, "chest_front");
    p.draw_recorded(3, "table_main");
    stands(&p.sheet(0), 1020, 425);
    stands(&p.sheet(1), 510, 425);
    lies(&p.sheet(2), 1020, 510);
    stands(&p.sheet(3), 1020, 283);
}

// ---- C2: only what depends on the value ------------------------------------------------------

#[test]
fn ds7_c2a_depth_moves_side_and_top_and_leaves_the_front() {
    let p = sideboard_drawn();
    p.approve_all();
    let before = p.rows();
    let calls = p.calls();
    p.put(DEPTH, text("50"));
    let log = logged(|| p.scan());
    let after = p.rows();
    assert_eq!(after[0], before[0], "the front's key has no depth");
    for n in [1, 2] {
        assert_ne!(after[n].webp_sha, before[n].webp_sha);
        assert_ne!(after[n].sheet_key, before[n].sheet_key);
    }
    stands(&p.sheet(1), 319, 453);
    lies(&p.sheet(2), 1020, 319);
    assert!(after.iter().all(|r| r.approved), "approval kept");
    assert_eq!(p.calls(), calls, "zero calls");
    assert_eq!(p.s.runs().len(), 3, "no run");
    assert_eq!(
        log.matches("illustrator.sheet.fit").count(),
        2,
        "one line per file stored: {log}"
    );
}

// ---- C3: all together ------------------------------------------------------------------------

/// The three rows change together or not at all; what they end at is stable, also for a framed
/// view, whose rule lines are placed on the framed drawing and stored on the unframed one.
#[test]
fn ds7_c3a_all_rows_or_none_and_a_second_scan_writes_nothing() {
    let p = sideboard();
    p.line(1, HEIGHT, json!({"rule": "extent", "side": "right"}));
    p.draw_recorded(0, "sideboard_front");
    p.draw_recorded(1, "sideboard_side");
    p.draw_recorded(2, "chest_front");
    p.s.h
        .service
        .illustration_frame_set(
            p.row(1).id,
            &json!({"kind": "normal", "shape": "free", "orientation": "named",
                    "quarter_turns": 0, "flip": "none", "straighten": 2.0,
                    "rect": {"x": 0.06, "y": 0.06, "w": 0.88, "h": 0.88}})
            .to_string(),
        )
        .unwrap();
    p.scan();
    let before = p.rows();
    let files = p.files_on_disk();

    // The write of the last row fails.
    p.s.h.query(|c| {
        c.execute_batch(&format!(
            "CREATE TRIGGER ds7_stop BEFORE UPDATE ON illustrations \
             WHEN NEW.view_id={} AND NEW.sheet_key IS NOT OLD.sheet_key \
             BEGIN SELECT RAISE(ABORT,'stopped by the test'); END",
            p.views[2]
        ))
        .unwrap()
    });
    p.put(WIDTH, text("200"));
    p.scan();
    assert_eq!(p.rows(), before, "every row keeps its old file and key");
    assert_eq!(p.files_on_disk(), files, "the thrown-away sheets are gone");

    p.s.h
        .query(|c| c.execute_batch("DROP TRIGGER ds7_stop").unwrap());
    p.scan();
    let after = p.rows();
    for (n, (new, old)) in after.iter().zip(&before).enumerate() {
        assert_ne!(new.webp_sha, old.webp_sha, "view {n}");
        assert_ne!(new.sheet_key, old.sheet_key, "view {n}");
    }
    // One scale: 1020 / 200 = 5.1.
    stands(&p.sheet(0), 1020, 362);
    lies(&p.sheet(2), 1020, 230);

    let events = p.s.changed_events();
    let log = logged(|| p.scan());
    assert_eq!(p.rows(), after, "a second scan writes nothing");
    assert_eq!(p.s.changed_events(), events);
    assert!(
        !log.contains("illustrator.sheet"),
        "nothing composed: {log}"
    );
}

/// A15: a line's end that the owner put on the step of a cropped drawing is drawn at the step.
#[test]
fn ds7_c3b_a_placed_end_stays_on_its_mark_through_crop_and_fit() {
    let p = sideboard();
    let line = p.line(
        0,
        DEPTH,
        json!({"rule": "spots", "a": {"spot": "step"}, "b": "floor", "side": "right",
               "direction": "straight"}),
    );
    p.draw_own(0, &stepped(500));
    let id = p.row(0).id;
    // The lower fifth and the outer tenth on the left are cropped away.
    p.s.h
        .service
        .illustration_frame_set(
            id,
            &json!({"kind": "normal", "shape": "free", "orientation": "named",
                    "quarter_turns": 0, "flip": "none", "straighten": 0.0,
                    "rect": {"x": 0.1, "y": 0.0, "w": 0.9, "h": 0.8}})
            .to_string(),
        )
        .unwrap();
    let shown = p.s.h.service.illustration_points_get(id).unwrap();
    let framed = image::open(&shown.drawing_path).unwrap().to_rgba8();
    let column = framed.width() * 8 / 10;
    let step = (0..framed.height())
        .find(|y| framed.get_pixel(column, *y)[3] > 127)
        .unwrap();
    let at = |y: f64| {
        (
            f64::from(column) / f64::from(framed.width()),
            y / f64::from(framed.height()),
        )
    };
    p.s.h
        .service
        .illustration_points_set(
            id,
            line,
            None,
            at(f64::from(step)),
            at(f64::from(framed.height()) - 1.0),
        )
        .unwrap();
    assert_eq!(p.row(0).state, IllustrationState::ToCheck);
    let sheet = p.sheet(0);
    // The piece ends at x 1310; the line stands 60 px to its right.
    let opaque = |x: u32, y: u32| sheet.get_pixel(x, y)[3] > 127;
    let step_on_sheet = (0..1600).find(|y| opaque(1200, *y)).unwrap();
    let line_top = (0..1600).find(|y| opaque(1370, *y)).unwrap();
    assert!(
        (i64::from(line_top) - i64::from(step_on_sheet)).abs() <= 3,
        "the line starts at {line_top}, the step is at {step_on_sheet} (a stroke is 4 px)"
    );
}

/// A7: while a run of one of the drawings is open the session waits; what the owner did meanwhile
/// is kept and shown when the run ends.
#[test]
fn ds7_c3c_a_hand_action_under_an_open_run_waits_for_its_end() {
    let p = sideboard();
    let line = p.line(0, WIDTH, json!({"rule": "extent", "side": "bottom"}));
    p.draw_recorded(0, "sideboard_front");
    p.draw_recorded(1, "sideboard_side");
    p.draw_recorded(2, "chest_front");
    let side = p.row(1).id;
    p.s.h.service.illustration_redraw(side).unwrap();
    let before = p.row(0);
    p.s.h
        .service
        .illustration_points_set(before.id, line, None, (0.3, 0.8), (0.7, 0.8))
        .unwrap();
    let kept = p.row(0);
    assert_eq!(kept.webp_sha, before.webp_sha, "the old file stays");
    assert_ne!(
        kept.human_points, before.human_points,
        "the points are kept"
    );
    p.s.h.service.illustration_cancel(side).unwrap();
    p.s.h.tick(0);
    let shown = p.row(0);
    assert_ne!(shown.webp_sha, before.webp_sha);
    assert_eq!(shown.human_points, kept.human_points);
    p.sheet(0);
}

// ---- C5: a value written while it composes ----------------------------------------------------

/// What the hook does, once.
type Act = Box<dyn FnOnce() + Send>;

#[derive(Clone)]
struct Hook {
    text: Arc<Mutex<Vec<u8>>>,
    act: Arc<Mutex<Option<Act>>>,
}

impl std::io::Write for Hook {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.text.lock().unwrap().extend_from_slice(buf);
        if String::from_utf8_lossy(buf).contains("illustrator.sheet.composed")
            && let Some(act) = self.act.lock().unwrap().take()
        {
            act();
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The composing says one log line before its write; there the height changes.
#[test]
fn ds7_c5a_a_value_written_while_composing_is_the_one_delivered() {
    let p = sideboard_drawn();
    let files = p.files_on_disk();
    p.put(WIDTH, text("170"));
    let store = p.s.h.store().clone();
    let row = Value {
        value: text("85").to_string(),
        ..p.s.h.row(HEIGHT).unwrap()
    };
    let hook = Hook {
        text: Arc::default(),
        act: Arc::new(Mutex::new(Some(Box::new(move || {
            store
                .transaction(&mut |tx| tx.put_attribute_value(&row))
                .unwrap();
        })))),
    };
    psm_testkit::logs::keep_log_sites_interested();
    let writer = hook.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, || p.scan());
    assert!(hook.act.lock().unwrap().is_none(), "the hook ran");
    // 1020 / 170 = 6: the front 85 × 6 = 510 high, never 71 × 6 = 426.
    stands(&p.sheet(0), 1020, 510);
    stands(&p.sheet(1), 270, 510);
    lies(&p.sheet(2), 1020, 270);
    assert_eq!(p.files_on_disk(), files, "the first result is not kept");
}

// ---- C6: a run that changes the group ---------------------------------------------------------

/// The front, and a side of 136.5 cm whose three right-hand lines need a smaller scale.
#[test]
fn ds7_c6a_a_runs_view_lowers_the_scale_of_the_first() {
    let keys = ["ds7.a", "ds7.b"];
    let p = product(
        &[
            (WIDTH, text("160")),
            (HEIGHT, text("71")),
            (DEPTH, text("136.5")),
            (keys[0], text("35")),
            (keys[1], text("20")),
        ],
        &[
            ("Front", &[WIDTH], &[HEIGHT]),
            ("Side", &[DEPTH], &[HEIGHT]),
        ],
    );
    for (row, key) in [HEIGHT, keys[0], keys[1]].into_iter().enumerate() {
        p.line(
            1,
            key,
            json!({"rule": "extent", "side": "right", "row": row}),
        );
    }
    p.draw_own(0, &block());
    let alone = p.row(0);
    stands(&p.sheet(0), 1020, 453);
    let mut log = String::new();
    // One turn: the run's result is the only write that can change the front.
    log.push_str(&logged(|| p.draw_own(1, &block())));
    let front = p.row(0);
    assert_ne!(front.webp_sha, alone.webp_sha, "the front follows");
    assert_eq!(front.changed_at, p.row(1).changed_at);
    let (_, _, width, height) = piece_box(&p.sheet(0));
    // The side has no line on its left: its box starts at 800 − W'/2.
    let side_width = 2 * (800 - piece_box(&p.sheet(1)).0);
    let s = width as f64 / 160.0;
    assert!(s < 6.375 - 0.005, "a smaller scale: {s}");
    assert!(
        (side_width as f64 / 136.5 - s).abs() < 0.03,
        "one scale: front {width}, side {side_width}"
    );
    near(height, (71.0 * s).round() as i64, "the front's height");
    assert_eq!(log.matches("illustrator.sheet.shrink").count(), 1, "{log}");
    // The next scan has nothing to do.
    let rows = p.rows();
    p.scan();
    assert_eq!(p.rows(), rows);
}

/// A side with twelve right-hand rows fits at no scale: it says so, has no file, and the front
/// has the scale it has alone.
#[test]
fn ds7_c6b_a_crowded_view_says_so_and_the_other_is_scaled_alone() {
    let rows: Vec<String> = (0..12).map(|n| format!("ds7.row{n}")).collect();
    let mut values = vec![
        (WIDTH, text("160")),
        (HEIGHT, text("71")),
        (DEPTH, text("200")),
    ];
    values.extend(rows.iter().map(|key| (key.as_str(), text("10"))));
    let p = product(
        &values,
        &[
            ("Front", &[WIDTH], &[HEIGHT]),
            ("Side", &[DEPTH], &[HEIGHT]),
        ],
    );
    for (row, key) in rows.iter().enumerate() {
        p.line(
            1,
            key,
            json!({"rule": "extent", "side": "right", "row": row}),
        );
    }
    p.draw_own(0, &block());
    p.draw_own(1, &block());
    let card = p.card(1);
    assert_eq!(
        (card.state.as_str(), card.reason.as_deref(), card.webp_path),
        (
            "too_many_lines",
            Some("Too many lines to fit the sheet"),
            None
        )
    );
    assert_eq!(p.row(1).webp_sha, None, "no file");
    stands(&p.sheet(0), 1020, 453);
    // A crowded view is not searched again, and it comes back when its lines fit.
    let calls = p.calls();
    let kept = p.rows();
    p.scan();
    assert_eq!(p.rows(), kept);
    let guide = p.guides().get(TYPE).unwrap();
    for line in guide.lines.iter().skip(1) {
        p.guides().line_remove(line.id).unwrap();
    }
    p.scan();
    assert_eq!(p.card(1).state, "to_check");
    p.sheet(1);
    assert_eq!(p.calls(), calls, "zero calls");
}

// ---- C7: the start ----------------------------------------------------------------------------

#[test]
fn ds7_c7a_the_start_brings_an_unpublished_session_onto_the_sheet() {
    let mut p = sideboard_drawn();
    p.approve_all();
    p.old_layout();
    let calls = p.calls();
    p.s.h.relaunch();
    p.s.h.tick(0);
    stands(&p.sheet(0), 1020, 453);
    stands(&p.sheet(1), 287, 453);
    lies(&p.sheet(2), 1020, 287);
    assert!(p.rows().iter().all(|r| r.approved), "approval kept");
    assert_eq!(p.calls(), calls, "zero calls");
    assert_eq!(p.s.runs().len(), 3, "no run");
}

#[test]
fn ds7_c7b_a_published_session_is_untouched_by_the_start_and_by_the_guide() {
    let mut p = sideboard_drawn();
    p.old_layout();
    p.publish();
    let untouched = |p: &Product| -> Vec<(Option<String>, Option<String>)> {
        p.rows()
            .into_iter()
            .map(|r| (r.webp_sha, r.sheet_key))
            .collect()
    };
    let (before, seqs) = (untouched(&p), p.seqs());
    assert!(
        before
            .iter()
            .all(|(sha, key)| sha.is_some() && key.is_none())
    );
    p.s.h.relaunch();
    p.s.h.tick(0);
    assert_eq!((untouched(&p), p.seqs()), (before.clone(), seqs));
    // The guide: a new line, and another size of the side.
    p.line(0, HEIGHT, json!({"rule": "extent", "side": "right"}));
    confirm(&p.guides(), p.views[1], &[WIDTH], &[HEIGHT]);
    p.scan();
    p.scan();
    assert_eq!((untouched(&p), p.seqs()), (before, seqs));
}

// ---- C8: a published session ------------------------------------------------------------------

/// The sideboard with the width shown on its front, drawn before the sheet and published.
fn published() -> Product {
    let p = sideboard();
    p.line(0, WIDTH, json!({"rule": "extent", "side": "bottom"}));
    p.draw_recorded(0, "sideboard_front");
    p.draw_recorded(1, "sideboard_side");
    p.draw_recorded(2, "chest_front");
    p.old_layout();
    p.publish();
    p.scan();
    assert!(p.rows().iter().all(|r| r.sheet_key.is_none()));
    assert_eq!(p.seqs().0, p.seqs().1);
    p
}

#[test]
fn ds7_c8a_a_shown_value_puts_the_whole_product_on_the_sheet() {
    let p = published();
    let calls = p.calls();
    p.put(WIDTH, text("200"));
    p.scan();
    // 1020 / 200 = 5.1; the front has its width line below, so its top edge is read.
    assert_eq!(piece_box(&p.sheet(0)).1, 1360 - 362);
    stands(&p.sheet(1), 230, 362);
    lies(&p.sheet(2), 1020, 230);
    let (seq, published) = p.seqs();
    assert!(seq > published, "changed after publishing");
    assert_eq!(p.calls(), calls, "zero calls");
    // From here the guide alone changes nothing again.
    let rows = p.rows();
    p.line(1, HEIGHT, json!({"rule": "extent", "side": "right"}));
    p.scan();
    assert_eq!(p.rows(), rows);
}

#[test]
fn ds7_c8b_a_value_only_the_size_uses_does_the_same() {
    let p = published();
    p.put(DEPTH, text("50"));
    p.scan();
    stands(&p.sheet(1), 319, 453);
    lies(&p.sheet(2), 1020, 319);
    p.sheet(0);
    let (seq, published) = p.seqs();
    assert!(seq > published, "changed after publishing");
}

#[test]
fn ds7_c8d_no_view_can_be_sized_the_files_stay_and_the_cards_wait() {
    let p = published();
    for view in &p.views {
        p.guides().view_drawn_at_set(*view, None).unwrap();
    }
    let before = p.rows();
    p.put(WIDTH, text("200"));
    p.scan();
    for (n, old) in before.iter().enumerate() {
        let row = p.row(n);
        assert_eq!(row.webp_sha, old.webp_sha, "the file stays");
        assert_eq!(p.card(n).state, "not_set_up");
        assert!(p.card(n).webp_path.unwrap().is_file());
    }
    // Confirmed again, they are composed without another change of a value.
    let sizes: [(&[&str], &[&str]); 3] = [
        (&[WIDTH], &[HEIGHT]),
        (&[DEPTH], &[HEIGHT]),
        (&[WIDTH], &[DEPTH]),
    ];
    for (view, (horizontal, vertical)) in p.views.iter().zip(sizes) {
        confirm(&p.guides(), *view, horizontal, vertical);
    }
    p.scan();
    stands(&p.sheet(1), 230, 362);
    lies(&p.sheet(2), 1020, 230);
    assert_eq!(p.card(0).state, "to_check");
}
