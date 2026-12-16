//! CR34·U3: a list field drawn as repeated parts (`master_plan_corrections.md` §5 LC6, LC7 (a)–(d);
//! book `08D` §19 rule 4), through the research engine harness: the parts question in the spots
//! call, placing and drawing the segments, the card's texts, points per part, and value and count
//! changes. Rows CR34·C14–C18.
//!
//! The boundary: Front on shot 1 drawn from `sideboard_front`, with Width (`measurements.width`,
//! decimal, "120") as an extent line at the bottom and Extensions (`measurements.extensions`, a
//! decimal list) as a parts line (`extension`, top, row 0, total off). The spots fake answers
//! `{"points": [], "parts": [{"name": "extension", "side": "top", "found": F}]}`, `F` built from the
//! drawing's silhouette (the top edge's span split into parts, each 0.02 inside its x range).

use std::sync::{Arc, Mutex};

use psm_core::domain::{
    attribute::CoreType, dimension_guide::GuideLineSpec, illustration::IllustrationState,
};
use psm_research::{
    adapters::openai::schema::schema_for,
    domain::{RunState, Stage},
    illustrate::{
        layer::DrawnLine,
        lines::Placement,
        mask::Mask,
        ports::{SPOTS_INSTRUCTION, spots_schema},
    },
    illustrator::{RunKind, place, trigger::job_of},
    ports::ModelRequest,
    store::{self as rstore, RunRow},
};
use rusqlite::params;
use serde_json::{Value as Json, json};

use crate::cr34_lengths::{MW, decimal, dimension_of, guides, put_json, with_definitions};
use crate::id2_runs::{H, Ill, TYPE, W, ill, prices, silhouette};

/// The owner's extensions field: a list of decimals, in centimetres.
pub(crate) const MX: &str = "measurements.extensions";
pub(crate) const DRAWING: &str = "sideboard_front";

// ---- helpers ---------------------------------------------------------------------------------

fn mask() -> Mask {
    silhouette(DRAWING)
}

/// The first silhouette row of column `x` (pixels), normalised.
fn top_at(mask: &Mask, x: f64) -> f64 {
    let px = (x * f64::from(mask.width)).round() as u32;
    let y = (0..mask.height)
        .find(|y| mask.get(px, *y))
        .expect("a solid pixel in the column");
    f64::from(y) / f64::from(mask.height)
}

/// `n` parts along the top edge, left to right: the silhouette's x range (0.02 inside each end)
/// split into `n` equal spans with a 0.01 gap between them.
pub(crate) fn parts(n: usize) -> Vec<Json> {
    let mask = mask();
    let b = mask.bbox().unwrap();
    let x0 = f64::from(b.x0) / f64::from(mask.width) + 0.02;
    let x1 = f64::from(b.x1) / f64::from(mask.width) - 0.02;
    let span = (x1 - x0) / n as f64;
    (0..n)
        .map(|i| {
            let start = x0 + span * i as f64 + if i > 0 { 0.005 } else { 0.0 };
            let end = x0 + span * (i + 1) as f64 - if i + 1 < n { 0.005 } else { 0.0 };
            json!({"start_x": start, "start_y": top_at(&mask, start),
                   "end_x": end, "end_y": top_at(&mask, end)})
        })
        .collect()
}

fn answer(found: Vec<Json>) -> Json {
    json!({"points": [], "parts": [{"name": "extension", "side": "top", "found": found}]})
}

pub(crate) fn line_of(s: &Ill, key: &str) -> i64 {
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

/// The guide set up as the boundary says (Front: Width at the bottom, Extensions along the top;
/// the Height line removed), `entries` stored, `found` the spots answer (when given). Not drawn.
pub(crate) fn tables_undrawn(entries: Json, total: bool, found: Option<Vec<Json>>) -> Ill {
    let s = ill();
    with_definitions(
        &s,
        vec![
            decimal(MW, "Width", CoreType::Decimal),
            decimal(MX, "Extensions", CoreType::DecimalList),
        ],
    );
    let g = guides(&s);
    g.dimension_field(dimension_of(&s, W), MW).unwrap();
    let height = line_of(&s, H);
    g.line_remove(height).unwrap();
    g.dimension_add(TYPE, MX).unwrap();
    g.line_add(s.front, dimension_of(&s, MX)).unwrap();
    if total {
        let spec: GuideLineSpec = serde_json::from_value(
            json!({"rule": "parts", "part": "extension", "total": true, "side": "top", "row": 0}),
        )
        .unwrap();
        g.line_set(s.front, dimension_of(&s, MX), spec).unwrap();
    }
    put_json(&s, MW, json!("120"));
    put_json(&s, MX, entries);
    if let Some(found) = found {
        s.h.model.reply(Stage::Spots, "spots", answer(found));
    }
    s
}

/// `tables_undrawn` with Front drawn.
pub(crate) fn tables(entries: Json, total: bool, found: Option<Vec<Json>>) -> Ill {
    let s = tables_undrawn(entries, total, found);
    s.styled(1, DRAWING);
    s.draw();
    s
}

fn spots_requests(s: &Ill) -> Vec<Json> {
    s.h.model
        .requests()
        .into_iter()
        .filter(|c| c.stage == Some(Stage::Spots))
        .map(|c| c.input)
        .collect()
}

fn geometry(s: &Ill) -> Json {
    serde_json::from_str(&s.view(s.front).geometry).unwrap()
}

/// What Front draws from its stored geometry and values snapshot (rows stacked).
pub(crate) fn drawn(s: &Ill) -> Vec<DrawnLine> {
    let guide = guides(s).get(TYPE).unwrap();
    let row = s.view(s.front);
    place::drawn_view(
        &guide,
        &place::view_lines(&guide, s.front),
        &serde_json::from_str(&row.geometry).unwrap(),
        &serde_json::from_str(&row.values_snapshot).unwrap(),
        &json!({H: {"CENTIMETERS": 100, "INCHES": 254}}),
    )
}

fn segments(s: &Ill) -> Vec<DrawnLine> {
    let ext = line_of(s, MX).to_string();
    drawn(s)
        .into_iter()
        .filter(|l| l.group.as_deref() == Some(ext.as_str()) && !l.total)
        .collect()
}

pub(crate) fn labels(lines: &[DrawnLine]) -> Vec<String> {
    lines.iter().map(|l| l.label.clone().unwrap()).collect()
}

fn ends(line: &DrawnLine) -> ((f64, f64), (f64, f64)) {
    match &line.placement {
        Placement::Placed(e) => (e.a, e.b),
        Placement::Unplaced(u) => panic!("unplaced {u:?}"),
    }
}

fn item_runs(s: &Ill) -> Vec<RunRow> {
    let item = s.h.item_id;
    s.h.query(|c| rstore::illustrate_runs_of_item(c, item).unwrap())
}

pub(crate) fn all_calls(s: &Ill) -> i64 {
    s.h.query(|c| {
        c.query_row("SELECT COUNT(*) FROM research_calls", [], |r| r.get(0))
            .unwrap()
    })
}

fn until_runs_end(s: &Ill) {
    for _ in 0..20 {
        if item_runs(s)
            .iter()
            .all(|r| !matches!(r.state, RunState::Queued | RunState::Running))
        {
            return;
        }
        s.h.tick(100);
    }
    panic!("the illustrate runs did not end: {:?}", item_runs(s));
}

fn front_id(s: &Ill) -> i64 {
    s.view(s.front).id
}

fn human_keys(s: &Ill) -> Vec<String> {
    let points: Json = serde_json::from_str(&s.view(s.front).human_points).unwrap();
    points.as_object().unwrap().keys().cloned().collect()
}

/// A value event for the session (as the wiring's): the illustrator is noted, one runner turn.
pub(crate) fn value_event(s: &Ill) {
    s.h.service.illustrator_noted(s.h.session_id);
    s.h.tick(1_100);
}

fn publish(s: &Ill) {
    let (session, now) = (s.h.session_id, s.h.now());
    s.h.query(|c| {
        c.execute(
            "UPDATE sessions SET published_at=?2, published_seq=change_seq WHERE id=?1",
            params![session, now],
        )
        .unwrap()
    });
}

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Lines {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(crate) fn logged(f: impl FnOnce()) -> String {
    psm_testkit::logs::keep_log_sites_interested();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(lines.0.lock().unwrap().clone()).unwrap()
}

// ---- C14: the question -----------------------------------------------------------------------

#[test]
fn cr34_c14a_the_spots_call_asks_for_the_parts() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let requests = spots_requests(&s);
    assert_eq!(requests.len(), 1, "exactly one spots call");
    let input = requests[0].as_str().unwrap();
    assert!(
        // UCc re-derivation (PM.2): the question now tells how many parts are expected.
        input.ends_with("Parts: extension — along the top, left to right — 2 expected"),
        "{input}"
    );
    let request = ModelRequest {
        stage: Stage::Spots,
        unit_key: "spots".into(),
        model: String::new(),
        effort: String::new(),
        language: String::new(),
        instructions: SPOTS_INSTRUCTION.into(),
        input: json!(input),
        images: Vec::new(),
        drawings: Vec::new(),
        listing_images: Vec::new(),
    };
    assert_eq!(schema_for(&request), spots_schema());
    assert_eq!(
        spots_schema()["properties"]["parts"]["items"]["required"],
        json!(["name", "side", "found"])
    );
}

#[test]
fn cr34_c14b_nothing_to_ask_makes_no_call() {
    let s = tables(json!([]), false, Some(parts(2)));
    assert!(spots_requests(&s).is_empty(), "no spots call");
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
}

#[test]
fn cr34_c14c_every_part_placed_by_hand_asks_nothing() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let (id, ext) = (front_id(&s), line_of(&s, MX));
    s.h.service
        .illustration_points_set(id, ext, Some(1), (0.2, 0.1), (0.4, 0.1))
        .unwrap();
    s.h.service
        .illustration_points_set(id, ext, Some(2), (0.6, 0.1), (0.8, 0.1))
        .unwrap();
    s.h.model.clear_requests();
    s.h.service.illustration_redraw(id).unwrap();
    until_runs_end(&s);
    assert_eq!(item_runs(&s).len(), 2, "the Redraw ran");
    for input in spots_requests(&s) {
        assert!(!input.as_str().unwrap().contains("Parts:"), "{input}");
    }
}

// ---- C15: segments and the total -------------------------------------------------------------

#[test]
fn cr34_c15a_two_segments_on_one_row() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    let all = drawn(&s);
    let width = line_of(&s, MW).to_string();
    let width_line = all.iter().find(|l| l.spec.id == width).unwrap();
    assert_eq!(width_line.label.as_deref(), Some("120 cm"));
    let segs = segments(&s);
    assert_eq!(labels(&segs), ["50 cm", "50 cm"]);
    let ext = line_of(&s, MX).to_string();
    assert!(
        segs.iter()
            .all(|l| l.group.as_deref() == Some(ext.as_str()))
    );
    assert_eq!(segs[0].spec.row, segs[1].spec.row);
    assert!(
        segs.iter()
            .all(|l| l.spec.side == psm_research::illustrate::lines::Side::Top)
    );
    assert!(
        ends(&segs[0]).0.0 < ends(&segs[1]).0.0,
        "the first is left of the second"
    );
    assert!(all.iter().all(|l| !l.total), "no total");
}

#[test]
fn cr34_c15b_the_total() {
    let s = tables_undrawn(json!(["42", "50"]), false, Some(parts(2)));
    let ext = dimension_of(&s, MX);
    let slot = psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE;
    s.h.query(|c| {
        c.execute("INSERT INTO dimension_guide_lines(view_id,dimension_id,position,spec) VALUES (?1,?2,(SELECT COALESCE(MAX(position),-1)+1 FROM dimension_guide_lines WHERE view_id=?1),?3)",
            params![s.front, slot, json!({"rule":"extent","side":"top","row":1,"sum_of":[ext]}).to_string()]).unwrap();
    });
    s.styled(1, DRAWING);
    s.draw();
    let segs = segments(&s);
    assert_eq!(labels(&segs), ["42 cm", "50 cm"]);
    let all = drawn(&s);
    let sum_id = guides(&s)
        .get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|l| l.dimension_id == slot)
        .unwrap()
        .id;
    let sum = all
        .iter()
        .find(|l| l.spec.id == sum_id.to_string())
        .unwrap();
    assert_eq!(sum.label.as_deref(), Some("92 cm"));
    assert!(sum.spec.row > segs[0].spec.row);
    assert!(all.iter().all(|l| !l.total));
}

#[test]
fn cr34_c15c_the_models_order_does_not_matter() {
    let mut found = parts(2);
    found.reverse();
    let s = tables(json!(["42", "50"]), false, Some(found));
    let segs = segments(&s);
    assert_eq!(labels(&segs), ["42 cm", "50 cm"]);
    assert!(
        ends(&segs[0]).0.0 < ends(&segs[1]).0.0,
        "entry 1 is the left part"
    );
}

#[test]
fn cr34_c15d_another_line_on_the_same_row_moves_out() {
    let s = tables_undrawn(json!(["50", "50"]), false, Some(parts(2)));
    let spec: GuideLineSpec =
        serde_json::from_value(json!({"rule": "extent", "side": "top", "row": 1})).unwrap();
    guides(&s)
        .line_set(s.front, dimension_of(&s, H), spec)
        .unwrap();
    let height = line_of(&s, H);
    s.h.query(|c| {
        c.execute(
            "UPDATE dimension_guide_lines SET spec=json_set(spec,'$.row',0) WHERE id=?1",
            [height],
        )
        .unwrap()
    });
    s.styled(1, DRAWING);
    s.draw();
    let segs = segments(&s);
    assert_eq!(segs.len(), 2);
    assert_eq!(
        segs[0].spec.row, segs[1].spec.row,
        "one row for the segments"
    );
    let other = drawn(&s)
        .into_iter()
        .find(|l| l.spec.id == height.to_string())
        .unwrap();
    assert_ne!(other.spec.row, segs[0].spec.row);
}

// ---- C16: counts and texts -------------------------------------------------------------------

#[test]
fn cr34_c16a_a_count_that_differs_needs_points() {
    let s = tables(json!(["50", "50"]), false, Some(parts(3)));
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(
        front.reason.as_deref(),
        Some("Found 3 extensions, the field has 2")
    );
    assert!(segments(&s).is_empty(), "no Extensions line drawn");
    let width = line_of(&s, MW).to_string();
    assert!(drawn(&s).iter().any(|l| l.spec.id == width), "Width drawn");
    assert_eq!(
        geometry(&s)[line_of(&s, MX).to_string()]["unplaced"],
        "parts_count:3:2"
    );
}

#[test]
fn cr34_c16b_none_found_or_no_call_asks_where_each_part_is() {
    let s = tables(json!(["50", "50"]), false, Some(Vec::new()));
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(
        front.reason.as_deref(),
        Some("Show where each extension starts and ends")
    );
    let s = tables_undrawn(json!(["50", "50"]), false, None);
    // UCa LF: the no-key case is the local (code) drawing, which is opt-in since UCa.
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
    s.no_model_key();
    s.styled(1, DRAWING);
    s.draw();
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(
        front.reason.as_deref(),
        Some("Show where each extension starts and ends")
    );
}

#[test]
fn cr34_c16c_a_part_off_the_drawing_is_dropped() {
    // UCc re-derivation (PM.3): one accepted part of two expected is now split by the entries'
    // lengths, so the row keeps its meaning with three entries: one part dropped leaves two.
    let mut found = parts(3);
    found[2]["end_x"] = json!(1.5);
    let s = tables(json!(["40", "40", "40"]), false, Some(found));
    assert_eq!(
        s.view(s.front).reason.as_deref(),
        Some("Found 2 extensions, the field has 3")
    );
}

#[test]
fn cr34_c16d_the_plural_rule() {
    let cases = [
        ("extension", 2, "extensions"),
        ("drawer", 2, "drawers"),
        ("shelf", 2, "shelves"),
        ("box", 3, "boxes"),
        ("body", 2, "bodies"),
        ("key", 2, "keys"),
        ("knife", 2, "knives"),
        ("brush", 2, "brushes"),
        ("module", 1, "module"),
    ];
    for (part, n, want) in cases {
        assert_eq!(place::plural(part, n), want, "{part} × {n}");
    }
}

// ---- C17: points per part --------------------------------------------------------------------

#[test]
fn cr34_c17a_place_points_lists_each_part() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let view = s.h.service.illustration_points_get(front_id(&s)).unwrap();
    let ext = line_of(&s, MX);
    let listed: Vec<_> = view.lines.iter().filter(|l| l.line_id == ext).collect();
    assert_eq!(listed.len(), 2);
    let found = parts(2);
    for (i, line) in listed.iter().enumerate() {
        assert_eq!(line.part, Some(i as u32 + 1));
        assert_eq!(line.name, format!("Extension {}", i + 1));
        assert_eq!(line.origin.as_deref(), Some("model"));
        let (a, b) = (line.a.unwrap(), line.b.unwrap());
        let start = found[i]["start_x"].as_f64().unwrap();
        let end = found[i]["end_x"].as_f64().unwrap();
        assert!((a.0 - start).abs() < 0.002, "start {a:?} vs {start}");
        assert!((b.0 - end).abs() < 0.002, "end {b:?} vs {end}");
    }
    let width = line_of(&s, MW);
    let widths: Vec<_> = view.lines.iter().filter(|l| l.line_id == width).collect();
    assert_eq!(widths.len(), 1);
    assert_eq!(widths[0].part, None);
}

#[test]
fn cr34_c17b_a_parts_points_win() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let (id, ext) = (front_id(&s), line_of(&s, MX));
    let before = s.view(s.front).webp_sha.clone();
    let (runs, calls) = (item_runs(&s).len(), all_calls(&s));
    s.h.service
        .illustration_points_set(id, ext, Some(2), (0.6, 0.1), (0.9, 0.1))
        .unwrap();
    assert_eq!(human_keys(&s), [format!("{ext}:2")]);
    // UCc re-derivation (CS.3): the delivered drawing is cropped to its silhouette, so its size is
    // the one `points_get` reports, not the recorded canvas.
    let view = s.h.service.illustration_points_get(id).unwrap();
    let (w, h) = (f64::from(view.width), f64::from(view.height));
    let entry = &geometry(&s)[ext.to_string()];
    assert_eq!(entry["parts"][0]["origin"], "model");
    assert_eq!(entry["parts"][1]["origin"], "human");
    let at = |v: &Json| (v[0].as_f64().unwrap(), v[1].as_f64().unwrap());
    let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-6 && (p.1 - q.1).abs() < 1e-6;
    assert!(
        near(at(&entry["parts"][1]["a"]), (0.6 * w, 0.1 * h)),
        "{entry}"
    );
    assert!(
        near(at(&entry["parts"][1]["b"]), (0.9 * w, 0.1 * h)),
        "{entry}"
    );
    assert_ne!(s.view(s.front).webp_sha, before, "the WebP changed");
    assert_eq!((item_runs(&s).len(), all_calls(&s)), (runs, calls));
}

#[test]
fn cr34_c17c_humans_settle_a_count_mismatch() {
    let s = tables(json!(["50", "50"]), false, Some(parts(3)));
    let (id, ext) = (front_id(&s), line_of(&s, MX));
    s.h.service
        .illustration_points_set(id, ext, Some(1), (0.2, 0.1), (0.4, 0.1))
        .unwrap();
    s.h.service
        .illustration_points_set(id, ext, Some(2), (0.6, 0.1), (0.8, 0.1))
        .unwrap();
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    let entry = &geometry(&s)[ext.to_string()];
    assert_eq!(entry["parts"].as_array().unwrap().len(), 2);
    assert!(
        entry["parts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["origin"] == "human")
    );
    assert_eq!(segments(&s).len(), 2);
}

#[test]
fn cr34_c17d_reset_gives_the_part_back_to_the_model() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let (id, ext) = (front_id(&s), line_of(&s, MX));
    s.h.service
        .illustration_points_set(id, ext, Some(2), (0.6, 0.1), (0.9, 0.1))
        .unwrap();
    s.h.service
        .illustration_points_reset(id, ext, Some(2))
        .unwrap();
    assert!(human_keys(&s).is_empty());
    assert_eq!(geometry(&s)[ext.to_string()]["parts"][1]["origin"], "model");
}

// ---- C18: value and count changes ------------------------------------------------------------

#[test]
fn cr34_c18a_a_value_only_change_redraws_without_a_call() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let before: Vec<_> = segments(&s).iter().map(ends).collect();
    let (runs, spots) = (item_runs(&s).len(), spots_requests(&s).len());
    put_json(&s, MX, json!(["50", "55"]));
    value_event(&s);
    assert_eq!(item_runs(&s).len(), runs, "no new run");
    assert_eq!(spots_requests(&s).len(), spots, "no spots call");
    let segs = segments(&s);
    assert_eq!(labels(&segs), ["50 cm", "55 cm"]);
    assert_eq!(segs.iter().map(ends).collect::<Vec<_>>(), before);
}

#[test]
fn cr34_c18b_a_count_change_asks_again() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    let (runs, spots) = (item_runs(&s).len(), spots_requests(&s).len());
    put_json(&s, MX, json!(["50", "50", "50"]));
    s.h.model.reply(Stage::Spots, "spots", answer(parts(3)));
    value_event(&s);
    until_runs_end(&s);
    let all = item_runs(&s);
    assert_eq!(all.len(), runs + 1, "one new illustrate run");
    let newest = all.iter().max_by_key(|r| r.id).unwrap();
    assert_eq!(job_of(newest).unwrap().kind, RunKind::Place);
    assert_eq!(spots_requests(&s).len(), spots + 1, "one more spots call");
    assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
    assert_eq!(labels(&segments(&s)), ["50 cm", "50 cm", "50 cm"]);
}

#[test]
fn cr34_c18c_a_count_change_with_auto_off_waits_for_points() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"auto": false, "quiet_seconds": 1, "prices": prices()}));
    let (id, ext) = (front_id(&s), line_of(&s, MX));
    s.h.service
        .illustration_points_set(id, ext, Some(1), (0.2, 0.1), (0.4, 0.1))
        .unwrap();
    let (runs, calls) = (item_runs(&s).len(), all_calls(&s));
    put_json(&s, MX, json!(["50", "50", "50"]));
    value_event(&s);
    assert_eq!(
        (item_runs(&s).len(), all_calls(&s)),
        (runs, calls),
        "no run, no call"
    );
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(
        front.reason.as_deref(),
        Some("Show where each extension starts and ends")
    );
    assert_eq!(geometry(&s)[ext.to_string()]["model_parts"], Json::Null);
    assert_eq!(human_keys(&s), [format!("{ext}:1")]);
}

#[test]
fn cr34_c18d_a_count_change_on_a_published_session_is_skipped() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    publish(&s);
    let (runs, calls) = (item_runs(&s).len(), all_calls(&s));
    put_json(&s, MX, json!(["50", "50", "50"]));
    let session = s.h.session_id;
    let log = logged(|| value_event(&s));
    assert_eq!(
        (item_runs(&s).len(), all_calls(&s)),
        (runs, calls),
        "no run, no call"
    );
    let line = format!("illustrator.skipped session={session} reason=published");
    assert_eq!(
        log.lines().filter(|l| l.contains(&line)).count(),
        1,
        "{log}"
    );
}

// ---- C21 (CR34·U4): the strip's captions -----------------------------------------------------

fn captions(s: &Ill, view: i64) -> Vec<String> {
    s.h.service
        .illustrations_list(s.h.session_id)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == view)
        .unwrap()
        .captions
}

#[test]
fn cr34_c21a_the_cards_captions() {
    let s = tables(json!(["50", "50"]), false, Some(parts(2)));
    assert_eq!(captions(&s, s.front), ["Extensions: 50 cm, 50 cm"]);
    assert!(
        captions(&s, s.side).is_empty(),
        "a view without a parts line"
    );
    let s = tables(json!([]), false, Some(parts(2)));
    assert!(captions(&s, s.front).is_empty(), "no entries");
}
