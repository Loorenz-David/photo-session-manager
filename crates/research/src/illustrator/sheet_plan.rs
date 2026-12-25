//! The sheet's plan of a product (book 08D MC-DI11, MC-DI7 to MC-DI10; master plan sheet §4.3).
//! The drawings of one session are planned together: groups and positions from the guide and the
//! values, one scale per group, and a key per view that says everything its delivered file depends
//! on. A file is made again exactly when its key in the present plan differs from the stored one,
//! with no model call, and the rows of a session change in one transaction.
//!
//! Every caller asks the same question through `recompose`: the scan (values, guide, set,
//! start-up), a hand action (points, marks, framing) and a run's result. The stored key says:
//! NULL never on the sheet · `''` asked for and not composed yet · `too_many:…` its lines do not fit.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
};

use psm_core::{
    Error, Result,
    domain::{
        composition::CompositionValues,
        dimension_guide::{DimensionGuide, GuideLine, GuideView},
        illustration::{DeliveredFormat, Illustration, IllustrationDrawing, IllustrationState},
    },
    mechanisms::drawing_size::{
        FieldValues, GroupKind, ViewSize, scale_groups, seen_from_above, view_size,
    },
    ports::store::StoreTx,
};
use psm_illustrate::{
    clear::Cleared,
    frame::{DrawingFrame, framed_size},
    layer::DrawnLine,
    lines::{Ends, LineSpec, Origin, Placement, Rule, Side, place_parts},
    sheet::{
        Fit, Position, SHEET,
        fit::{from_sheet, place_piece},
        png::sheet_png,
        scale::{GroupScale, ScalePiece, ScaleView, draw_view, find_scale},
    },
};
use rusqlite::{Connection, params};
use serde_json::{Value as Json, json};

use super::{
    IllustratorJob, LOG, RunKind,
    actions::TOO_MANY_LINES,
    example, place, redo, sizes,
    trigger::{job_of, open_runs},
};
use crate::{
    files::sha256_hex,
    service::ResearchService,
    store::{self, DrawingChange, db},
};

/// Why a view is not drawn now (MC-DI12). Derived when it is read, never stored: a stored state
/// would outlive the value that ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewWait {
    /// Its "Drawn at" is not confirmed (§32B point 2).
    NotSet,
    /// Its lines do not fit the sheet, even at a quarter of the group's scale (MC-DI10).
    TooManyLines,
    /// Its container (shooting number) has no photo.
    WaitingForShot(i64),
    /// The attribute keys of its "Drawn at" without a value, in guide order, each once.
    WaitingForValues(Vec<String>),
}

/// The stored key of a view that was asked for and is not composed yet.
pub const ASKED: &str = "";
/// What a stored key starts with when the view's lines do not fit the sheet.
const TOO_MANY: &str = "too_many:";
/// The reserved prefix of the "Drawn at" fields in a row's values snapshot.
const SIZE_PREFIX: &str = "size:";
/// How often a changed input is planned again before it is left to the next scan.
const PLAN_TRIES: usize = 4;
/// How often the same plan is offered again when only unrelated rows were written meanwhile.
const WRITE_TRIES: usize = 20;
/// MC-DI8 "Log": a ratio between the x and y factors beyond this, either way, is a warning.
const STRETCH_WARNING: f64 = 1.15;

/// Whether a stored key says that the view's lines do not fit the sheet.
pub(crate) fn is_too_many(key: Option<&str>) -> bool {
    key.is_some_and(|k| k.starts_with(TOO_MANY))
}

// ---- the pure plan -------------------------------------------------------------------------------

/// The scale as the key writes it (PC-5): no float is printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleText {
    /// `s0`, given by the group's widest view (tenths of a centimetre).
    Widest(i64),
    /// `s0`, given by the group's tallest view.
    Tallest(i64),
    /// Found by the search, in whole hundredths.
    Hundredths(i64),
    /// The view keeps its proportions and follows no scale.
    NoScale,
}

impl ScaleText {
    fn text(self) -> String {
        match self {
            Self::Widest(tenths) => format!("w:{tenths}"),
            Self::Tallest(tenths) => format!("h:{tenths}"),
            Self::Hundredths(hundredths) => format!("c:{hundredths}"),
            Self::NoScale => "none".into(),
        }
    }
}

/// One line of a view as the key writes it: its spec, whether the owner marked it "not on this
/// piece", and the numbers it prints.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyLine {
    pub line_id: i64,
    pub spec: Json,
    pub marked: bool,
    pub numbers: Vec<String>,
}

/// Everything a delivered file depends on (MC-DI11 "Sheet key").
#[derive(Debug, Clone)]
pub struct KeyInput<'a> {
    pub version: i64,
    pub position: Position,
    pub scale: ScaleText,
    /// Width and height in tenths of a centimetre; `None` for a view that keeps its proportions.
    pub size: Option<(i64, i64)>,
    pub drawing_sha: &'a str,
    pub framing: Option<&'a CompositionValues>,
    pub lines: &'a [KeyLine],
    /// The geometry as stored on the row.
    pub geometry: &'a str,
}

/// JSON with its object keys in order, whatever map the build uses.
fn canonical(value: &Json) -> String {
    match value {
        Json::Object(fields) => {
            let sorted: BTreeMap<&String, &Json> = fields.iter().collect();
            let fields: Vec<String> = sorted
                .into_iter()
                .map(|(k, v)| format!("{}:{}", json!(k), canonical(v)))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
        Json::Array(items) => {
            let items: Vec<String> = items.iter().map(canonical).collect();
            format!("[{}]", items.join(","))
        }
        other => other.to_string(),
    }
}

/// A line's spec without `distance`, which the sheet ignores (MC-DI9).
fn sheet_spec(spec: &Json) -> Json {
    let mut spec = spec.clone();
    if let Some(fields) = spec.as_object_mut() {
        fields.remove("distance");
    }
    spec
}

/// MC-DI11: SHA-256 over the canonical text of what the file depends on.
pub fn sheet_key(input: &KeyInput<'_>) -> String {
    let position = match input.position {
        Position::Standing => "standing",
        Position::FromAbove => "above",
        Position::Detail => "detail",
    };
    let (width, height) = input.size.map_or(("-".into(), "-".into()), |(w, h)| {
        (w.to_string(), h.to_string())
    });
    let framing = input
        .framing
        .and_then(|f| serde_json::to_value(f).ok())
        .map_or_else(|| "-".to_owned(), |f| canonical(&f));
    let lines: Vec<String> = input
        .lines
        .iter()
        .map(|l| {
            canonical(&json!([
                l.line_id,
                sheet_spec(&l.spec),
                l.marked,
                l.numbers
            ]))
        })
        .collect();
    sha256_hex(
        format!(
            "version={}\nposition={position}\nscale={}\nwidth={width}\nheight={height}\n\
             drawing={}\nframing={framing}\nlines=[{}]\ngeometry={}\n",
            input.version,
            input.scale.text(),
            input.drawing_sha,
            lines.join(","),
            input.geometry,
        )
        .as_bytes(),
    )
}

/// One view of the plan: where it sits and its size (`None`: it keeps its proportions).
#[derive(Debug, Clone, PartialEq)]
pub struct ViewPlan {
    pub view_id: i64,
    pub position: Position,
    /// Width and height in tenths of a centimetre.
    pub size: Option<(i64, i64)>,
}

impl ViewPlan {
    pub(crate) fn size_cm(&self) -> Option<(f64, f64)> {
        self.size.map(|(w, h)| (w as f64 / 10.0, h as f64 / 10.0))
    }
}

/// The views that share one scale.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupPlan {
    /// `main`, `extended`, `detail:<view>` or `view:<view>`, as the log names it.
    pub name: String,
    pub views: Vec<ViewPlan>,
}

impl GroupPlan {
    /// The largest scale at which the widest and the tallest view fill the container, with the
    /// views in `aside` left out, and how the key writes it. `None` when no sized view is left.
    pub(crate) fn s0(&self, aside: &[i64]) -> Option<(f64, ScaleText)> {
        // The engine answers it, so the container is known in one place.
        let scale_of = |width: i64, height: i64| {
            find_scale(&[ScaleView {
                id: 0,
                size_cm: Some((width as f64 / 10.0, height as f64 / 10.0)),
                position: Position::Standing,
                piece: None,
                lines: Vec::new(),
            }])
            .scale
        };
        let sizes: Vec<(i64, i64)> = self
            .views
            .iter()
            .filter(|v| !aside.contains(&v.view_id))
            .filter_map(|v| v.size)
            .collect();
        let widest = sizes.iter().map(|s| s.0).max()?;
        let tallest = sizes.iter().map(|s| s.1).max()?;
        let scale = scale_of(widest, tallest)?;
        // The width gives it when a flat piece as wide has the same scale (equal: the width).
        let text = if scale_of(widest, 1) == Some(scale) {
            ScaleText::Widest(widest)
        } else {
            ScaleText::Tallest(tallest)
        };
        Some((scale, text))
    }

    /// The scale text of a view of this group at `s0`, all its views counted.
    fn text_at_s0(&self) -> ScaleText {
        self.s0(&[]).map_or(ScaleText::NoScale, |(_, text)| text)
    }

    /// The scale text of the group's fitting views after the search answered `found`.
    fn text_of(&self, found: &GroupScale) -> ScaleText {
        match (found.scale, self.s0(&found.too_many)) {
            (Some(scale), Some((s0, text))) if scale == s0 => text,
            (Some(scale), _) => ScaleText::Hundredths((scale * 100.0).round() as i64),
            (None, _) => ScaleText::NoScale,
        }
    }
}

/// The plan of a product: its groups in order (main, extended, details, then views without a
/// container). A view that cannot be sized is in none, unless it is a detail view (§32B point 5).
#[derive(Debug, Clone, PartialEq)]
pub struct SheetPlan {
    pub groups: Vec<GroupPlan>,
}

impl SheetPlan {
    pub fn new(guide: &DimensionGuide, values: &FieldValues, list_keys: &HashSet<String>) -> Self {
        let view_plan = |view_id: i64| {
            let view = guide.views.iter().find(|v| v.id == view_id)?;
            Some(ViewPlan {
                view_id,
                position: if view.detail_of.is_some() {
                    Position::Detail
                } else if view.container_id.is_some() && seen_from_above(guide, view) {
                    Position::FromAbove
                } else {
                    Position::Standing
                },
                size: match view_size(guide, view, values) {
                    ViewSize::Sized { width, height } => Some((width, height)),
                    ViewSize::NotSet | ViewSize::Missing(_) => None,
                },
            })
        };
        let mut groups: Vec<GroupPlan> = scale_groups(guide, values, list_keys)
            .into_iter()
            .map(|g| GroupPlan {
                name: match g.kind {
                    GroupKind::Main => "main".into(),
                    GroupKind::Extended => "extended".into(),
                    GroupKind::Detail(view) => format!("detail:{view}"),
                },
                views: g.view_ids.into_iter().filter_map(view_plan).collect(),
            })
            .collect();
        for view in &guide.views {
            if groups
                .iter()
                .any(|g| g.views.iter().any(|v| v.view_id == view.id))
            {
                continue;
            }
            // MC-DI7 leaves out a detail view without a size, which keeps its proportions, and a
            // view without a container (drawn from a chosen shot), which has its own scale.
            let alone = view_plan(view.id).filter(|v| {
                view.detail_of.is_some() || (view.container_id.is_none() && v.size.is_some())
            });
            if let Some(alone) = alone {
                let kind = if view.detail_of.is_some() {
                    "detail"
                } else {
                    "view"
                };
                groups.push(GroupPlan {
                    name: format!("{kind}:{}", view.id),
                    views: vec![alone],
                });
            }
        }
        Self { groups }
    }

    /// The view and its group, when it can be drawn now.
    pub fn view(&self, view_id: i64) -> Option<(&GroupPlan, &ViewPlan)> {
        self.groups.iter().find_map(|g| {
            let view = g.views.iter().find(|v| v.view_id == view_id)?;
            Some((g, view))
        })
    }

    /// Whether the view can be drawn now.
    fn has(&self, view_id: i64) -> bool {
        self.view(view_id).is_some()
    }
}

// ---- what is read --------------------------------------------------------------------------------

/// One illustration row with what the plan needs beside it.
#[derive(Debug, Clone)]
pub(crate) struct SheetRow {
    pub(crate) row: Illustration,
    pub(crate) drawing: Option<IllustrationDrawing>,
    pub(crate) framing: Option<CompositionValues>,
    pub(crate) marks: Json,
    lines_snapshot: String,
}

impl SheetRow {
    /// A settled drawing of a view of `guide` (removed, failed and out-of-date rows take no part).
    fn takes_part(&self, guide: &DimensionGuide) -> bool {
        self.drawing.is_some()
            && matches!(
                self.row.state,
                IllustrationState::ToCheck
                    | IllustrationState::NeedsCheck
                    | IllustrationState::NeedsPoints
            )
            && guide.views.iter().any(|v| v.id == self.row.view_id)
    }

    /// Whether a publish may send the drawing as its row stands (its view's wait aside).
    fn can_be_sent(&self) -> bool {
        self.row.webp_sha.is_some()
            && !is_too_many(self.row.sheet_key.as_deref())
            && matches!(
                self.row.state,
                IllustrationState::ToCheck | IllustrationState::NeedsCheck
            )
    }
}

/// Everything a session's plan is made from, read before anything is composed.
pub(crate) struct SheetInput {
    /// SQLite's count of changed rows when the reading began: the same count at the write means
    /// that nothing was written meanwhile.
    mark: i64,
    /// The same reading as text, compared when the count moved.
    fingerprint: String,
    /// The effective guide, its dimensions labelled.
    pub(crate) guide: DimensionGuide,
    pub(crate) rows: Vec<SheetRow>,
    pub(crate) values: place::ValuesSnapshot,
    pub(crate) lengths: HashMap<String, Json>,
    fields: FieldValues,
    list_keys: HashSet<String>,
    published: bool,
    under_way: bool,
    /// The photos with a queued or running run (the caller's own run left out).
    open_photos: HashSet<i64>,
    /// Those whose run asks where lines belong on the drawing the photo already has.
    placing: HashSet<i64>,
    /// Of a published session still on the old layout: the files a finished publish sent.
    sent: HashSet<String>,
}

impl SheetInput {
    pub(crate) fn row_of(&self, view_id: i64) -> Option<&SheetRow> {
        self.rows.iter().find(|r| r.row.view_id == view_id)
    }

    /// The row with this id: a hand action starts from what is stored now.
    pub(crate) fn row(&self, id: i64) -> Result<&SheetRow> {
        self.rows
            .iter()
            .find(|r| r.row.id == id)
            .ok_or_else(|| Error::NotFound(format!("illustration {id}")))
    }

    /// Whether the view cannot be sized now (a detail view never waits for a size).
    pub(crate) fn waits(&self, view_id: i64) -> bool {
        self.guide.views.iter().any(|v| {
            v.id == view_id
                && v.detail_of.is_none()
                && !matches!(
                    view_size(&self.guide, v, &self.fields),
                    ViewSize::Sized { .. }
                )
        })
    }

    /// MC-DI12 "Exception": a published session none of whose drawings has a sheet key.
    fn old_layout(&self) -> bool {
        self.published && old_layout(&self.rows)
    }

    /// Whether a drawing that could be sent shows a file no publish sent: a drawing change, which
    /// ends the exception (asked of a session on the old layout only).
    fn delivered_since(&self) -> bool {
        self.rows.iter().any(|r| {
            r.takes_part(&self.guide)
                && r.can_be_sent()
                && r.row
                    .webp_sha
                    .as_ref()
                    .is_some_and(|sha| !self.sent.contains(sha))
        })
    }

    fn view(&self, view_id: i64) -> Option<&GuideView> {
        self.guide.views.iter().find(|v| v.id == view_id)
    }

    /// `<view>: <what it needs>`, as Redo's list says it.
    fn need(&self, view_id: i64, words: &str) -> String {
        let name = self.view(view_id).map_or("", |v| v.name.as_str());
        format!("{name}: {words}")
    }

    /// What a view that cannot be sized needs, in its card's sentence (MC-DI12).
    fn size_need(&self, view_id: i64) -> String {
        let missing = match self
            .view(view_id)
            .map(|v| view_size(&self.guide, v, &self.fields))
        {
            Some(ViewSize::Missing(keys)) => self
                .guide
                .dimensions
                .iter()
                .filter(|d| keys.contains(&d.attribute_key))
                .map(|d| place::dimension_name(&self.guide, d.id, &HashMap::new()))
                .collect::<Vec<_>>()
                .join(", "),
            _ => return self.need(view_id, redo::SET_UP),
        };
        self.need(view_id, &format!("{}: {missing}", redo::MEASUREMENTS))
    }

    /// Whether a run is open for the photo of a drawing of this session: the whole session waits
    /// for it, because its result changes the plan.
    fn run_open(&self) -> bool {
        self.rows
            .iter()
            .filter(|r| r.row.state != IllustrationState::Removed)
            .filter_map(|r| r.drawing.as_ref())
            .any(|d| self.open_photos.contains(&d.source_photo_id))
    }

    /// The "Drawn at" fields of a view with their values and counts, as the row keeps them.
    fn size_entries(&self, view_id: i64) -> Vec<(String, Json)> {
        let drawn_at = self
            .guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .and_then(|v| v.drawn_at.as_ref());
        drawn_at
            .into_iter()
            .flat_map(|d| d.horizontal.iter().chain(&d.vertical))
            .map(|key| (format!("{SIZE_PREFIX}{key}"), self.size_entry(key)))
            .collect()
    }

    fn size_entry(&self, key: &str) -> Json {
        json!({
            "value": self.fields.values.get(key),
            "count": self.fields.counts.get(key),
        })
    }

    /// The values snapshot of a file composed now: what its lines show, and its size.
    fn values_snapshot(&self, view_id: i64, lines: &[GuideLine]) -> String {
        let mut shown = place::shown_values(&self.guide, lines, &self.values);
        shown.extend(self.size_entries(view_id));
        json!(shown).to_string()
    }

    /// MC-DI11 "Published sessions": whether a value the row's last file shows, or was sized by,
    /// changed since. A guide change alone is no such change.
    fn value_changed(&self, row: &SheetRow) -> bool {
        let stored = snapshot_of(&row.row.values_snapshot);
        let sized = stored
            .iter()
            .filter_map(|(key, was)| Some((key.strip_prefix(SIZE_PREFIX)?, was)))
            .any(|(key, was)| *was != self.size_entry(key));
        if sized {
            return true;
        }
        let dimensions: HashSet<i64> = match serde_json::from_str::<Json>(&row.lines_snapshot) {
            Ok(Json::Array(lines)) => lines
                .iter()
                .flat_map(|l| {
                    let sum: Vec<i64> = l["spec"]["sum_of"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Json::as_i64)
                        .collect();
                    if sum.is_empty() {
                        l["dimension_id"].as_i64().into_iter().collect()
                    } else {
                        sum
                    }
                })
                .collect(),
            // Written before the snapshot existed: the guide's lines of now.
            _ => place::view_lines(&self.guide, row.row.view_id)
                .iter()
                .flat_map(|l| {
                    if l.spec.is_sum() {
                        l.spec.sum_of.clone()
                    } else {
                        vec![l.dimension_id]
                    }
                })
                .collect(),
        };
        self.guide
            .dimensions
            .iter()
            .filter(|d| dimensions.contains(&d.id))
            .any(|d| stored.get(&d.attribute_key) != self.values.get(&d.attribute_key))
    }
}

/// Whether no row has a sheet key: every file is of the layout before the sheet.
fn old_layout(rows: &[SheetRow]) -> bool {
    rows.iter().all(|r| r.row.sheet_key.is_none())
}

fn snapshot_of(text: &str) -> place::ValuesSnapshot {
    serde_json::from_str(text).unwrap_or_default()
}

/// The part of a stored values snapshot that belongs to the view's lines.
fn line_values(text: &str) -> place::ValuesSnapshot {
    let mut values = snapshot_of(text);
    values.retain(|key, _| !key.starts_with(SIZE_PREFIX));
    values
}

/// Whether two lines snapshots differ in anything the sheet draws (`''`, written before IC2,
/// counts as equal; `distance` is ignored on the sheet).
fn lines_changed(stored: &str, now: &str) -> bool {
    let drawn = |text: &str| -> Json {
        let mut lines: Json = serde_json::from_str(text).unwrap_or(Json::Null);
        for line in lines.as_array_mut().into_iter().flatten() {
            line["spec"] = sheet_spec(&line["spec"]);
        }
        lines
    };
    !stored.is_empty() && stored != now && drawn(stored) != drawn(now)
}

fn total_changes(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT total_changes()", [], |r| r.get(0))
        .map_err(db)
}

// ---- what a caller changes -----------------------------------------------------------------------

/// A view whose inputs a hand action or a run's result changes. `row` holds the new inputs
/// (points, approval, drawing, photo) and, for the case that it cannot be composed now, the values
/// snapshot and the delivered file to keep.
pub(crate) struct ViewChange {
    pub(crate) row: Illustration,
    pub(crate) drawing: IllustrationDrawing,
    pub(crate) framing: Option<CompositionValues>,
    pub(crate) marks: Json,
    /// The view's lines the geometry was placed for.
    pub(crate) lines: Vec<GuideLine>,
    /// Where they are, in pixels of the unframed drawing.
    pub(crate) geometry: String,
    /// Whether the approval stays when the drawing comes to need points.
    pub(crate) keeps_approval: bool,
}

/// What `begin` answers inside the write: stop without writing, or go on with the id of the
/// drawing it inserted.
pub(crate) enum Begin {
    Stop,
    Go(Option<i64>),
}

type Changes<'a> = dyn Fn(&SheetInput) -> Result<Vec<ViewChange>> + 'a;
type BeginWrite<'a> = dyn Fn(&Connection) -> Result<Begin> + 'a;
type FinishWrite<'a> = dyn Fn(&Connection, Option<i64>) -> Result<()> + 'a;

/// Why a session is planned. Only `Scan` queues a run by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// A hand action or a run's result: the caller changes a view, the others follow.
    Change,
    /// The scan: a published session only when a value of it changed or a drawing was asked for.
    Scan,
    /// Before a publish: from what is stored now, whatever runs are open. A published session
    /// still on the old layout is left as it is until it changed (MC-DI12 "Exception").
    Publish,
    /// Redo published drawings: the session as a whole, or not at all and what it needs.
    Redo,
}

/// One request to bring a session's sheets up to date.
pub(crate) struct SheetWork<'a> {
    pub(crate) session_id: i64,
    pub(crate) item_id: i64,
    pub(crate) purpose: Purpose,
    /// Whether a run may be queued by itself (`auto` on and the session not published).
    pub(crate) may_queue: bool,
    /// The run whose result this is; its views are `Delivered`, not `Redrawn`.
    pub(crate) run: Option<i64>,
    /// Why the caller's own views change, as the log says it.
    pub(crate) reason: &'static str,
    /// Whether the session is planned at all: a run that drew nothing only ends.
    pub(crate) plan: bool,
    pub(crate) changes: &'a Changes<'a>,
    /// Written in the same transaction, before and after the rows.
    pub(crate) begin: &'a BeginWrite<'a>,
    pub(crate) finish: &'a FinishWrite<'a>,
}

impl SheetWork<'static> {
    /// The session as it is stored, with no change of the caller's own.
    pub(crate) fn whole(session_id: i64, item_id: i64, purpose: Purpose, may_queue: bool) -> Self {
        Self {
            session_id,
            item_id,
            purpose,
            may_queue,
            run: None,
            reason: "sheet",
            plan: true,
            changes: &|_| Ok(Vec::new()),
            begin: &|_| Ok(Begin::Go(None)),
            finish: &|_, _| Ok(()),
        }
    }
}

/// What a request did.
#[derive(Debug, Default)]
pub(crate) struct Recomposed {
    /// Whether any view changed.
    pub(crate) changed: bool,
    /// Whether a `place` run was not queued only because the session is published.
    pub(crate) withheld: bool,
    /// `begin` said stop: nothing was written.
    pub(crate) stopped: bool,
    /// The caller's own rows as written.
    pub(crate) own: Vec<Illustration>,
    /// The illustrations whose file still is not what the plan says.
    pub(crate) stale: HashSet<i64>,
    /// `Redo` left the session as it was: what it needs, one text per view.
    pub(crate) needs: Vec<String>,
}

/// A view that takes part in the plan now.
struct Part {
    row: Illustration,
    drawing: IllustrationDrawing,
    framing: Option<CompositionValues>,
    marks: Json,
    lines: Vec<GuideLine>,
    geometry: String,
    own: bool,
    keeps_approval: bool,
    reason: &'static str,
    stored_lines: String,
}

/// Lines tried on a drawing: the view's lines and where they are, as a row stores them.
pub(crate) struct OwnLines {
    pub(crate) lines: Vec<GuideLine>,
    pub(crate) geometry: String,
}

/// One row to write.
struct Write {
    row: Illustration,
    marks: Json,
    lines: String,
    framing: Option<CompositionValues>,
    own: bool,
    /// Only the snapshots: the delivered file already is what the plan says.
    quiet: bool,
    reason: &'static str,
    /// The x and y factors of a file composed now.
    composed: Option<(f64, f64)>,
    old_file: Option<String>,
}

struct Shrink {
    group: String,
    s0: f64,
    s: f64,
}

#[derive(Default)]
struct Planned {
    writes: Vec<Write>,
    shrinks: Vec<Shrink>,
    withheld: bool,
    /// The session is looked at again on the next turn.
    note: bool,
    /// The illustrations left with a file that is not what the plan says.
    stale: HashSet<i64>,
    /// `Redo`: why the session is left as it is, one text per view.
    needs: Vec<String>,
}

enum Stored {
    Done,
    Stopped,
    Changed,
}

/// The files of one attempt: the cleared drawing layers, each read once, the ones that cannot be
/// drawn, and the sheets it stored.
#[derive(Default)]
struct Layers {
    read: RefCell<HashMap<String, Rc<Cleared>>>,
    broken: RefCell<HashSet<String>>,
    made: RefCell<Vec<String>>,
}

impl Layers {
    fn get(&self, svc: &ResearchService, sha: &str) -> Result<Rc<Cleared>> {
        if let Some(layer) = self.read.borrow().get(sha) {
            return Ok(layer.clone());
        }
        let layer = place::cleared_drawing(&svc.illustration_files().png_path(sha))
            .inspect_err(|_| self.broke(sha))?;
        let layer = Rc::new(layer);
        self.read.borrow_mut().insert(sha.to_owned(), layer.clone());
        Ok(layer)
    }

    fn broke(&self, sha: &str) {
        self.broken.borrow_mut().insert(sha.to_owned());
    }

    fn framed(
        &self,
        svc: &ResearchService,
        sha: &str,
        framing: Option<&CompositionValues>,
    ) -> Result<place::FramedDrawing> {
        let layer = self.get(svc, sha)?;
        Ok(place::FramedDrawing::from_cleared(
            Cleared {
                drawing: layer.drawing.clone(),
                silhouette: layer.silhouette.clone(),
            },
            framing.map(place::drawing_frame).as_ref(),
        ))
    }
}

/// A view's lines where they belong now.
struct Settled {
    geometry: String,
    /// A line needs the model's answer: a `place` run would ask for it.
    ask: bool,
    /// The lines whose measured meaning changed (their stored places are of another question).
    asked_anew: Vec<i64>,
    lines_changed: bool,
    reason: &'static str,
}

impl ResearchService {
    /// The guide's dimensions with the names the photographer reads.
    fn labelled_guide(&self, session_id: i64) -> Result<DimensionGuide> {
        let mut guide = self.effective_guide(session_id)?;
        let labels = self.field_labels()?;
        for dimension in &mut guide.dimensions {
            if dimension.label.is_none() {
                dimension.label = labels.get(&dimension.attribute_key).cloned();
            }
        }
        Ok(guide)
    }

    pub(crate) fn sheet_input(
        &self,
        session_id: i64,
        item_id: i64,
        run: Option<i64>,
    ) -> Result<SheetInput> {
        self.sheet_input_of(session_id, item_id, run, None)
    }

    /// The same with another guide than the session's own (Settings tries a set's lines on it).
    pub(crate) fn sheet_input_with(
        &self,
        guide: &DimensionGuide,
        session_id: i64,
        item_id: i64,
    ) -> Result<SheetInput> {
        self.sheet_input_of(session_id, item_id, None, Some(guide))
    }

    fn sheet_input_of(
        &self,
        session_id: i64,
        item_id: i64,
        run: Option<i64>,
        guide: Option<&DimensionGuide>,
    ) -> Result<SheetInput> {
        let mark = self
            .store
            .research_transaction(|tx| total_changes(tx.conn()))?;
        // The store's own lock is taken by the guide's reading: never inside a transaction.
        let guide = match guide {
            Some(guide) => guide.clone(),
            None => self.labelled_guide(session_id)?,
        };
        let under_way = self.publish_under_way(session_id)?;
        let mut input = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut rows = Vec::new();
            for row in store::illustrations(conn, session_id)? {
                rows.push(SheetRow {
                    drawing: match row.drawing_id {
                        Some(id) => store::drawing(conn, id)?,
                        None => None,
                    },
                    framing: place::stored_framing(conn, session_id, row.view_id)?,
                    marks: place::stored_not_on_piece(conn, session_id, row.view_id)?,
                    lines_snapshot: place::stored_lines_snapshot(conn, session_id, row.view_id)?,
                    row,
                });
            }
            let open: Vec<IllustratorJob> = open_runs(conn, Some(session_id))?
                .iter()
                .filter(|r| Some(r.id) != run)
                .filter_map(job_of)
                .collect();
            let published = tx.session(session_id)?.published_at.is_some();
            let sent = if published && old_layout(&rows) {
                sizes::sent_files(tx, session_id)?
            } else {
                HashSet::new()
            };
            // Every field a line, a size or an earlier size may name.
            let mut keys: Vec<String> = guide
                .dimensions
                .iter()
                .map(|d| d.attribute_key.clone())
                .chain(
                    guide
                        .views
                        .iter()
                        .filter_map(|v| v.drawn_at.as_ref())
                        .flat_map(|d| d.horizontal.iter().chain(&d.vertical))
                        .cloned(),
                )
                .chain(rows.iter().flat_map(|r| {
                    snapshot_of(&r.row.values_snapshot)
                        .into_keys()
                        .filter_map(|k| k.strip_prefix(SIZE_PREFIX).map(str::to_owned))
                }))
                .collect();
            keys.sort();
            keys.dedup();
            let fields = sizes::field_values_of(tx, &guide, item_id, &keys)?;
            Ok(SheetInput {
                mark,
                fingerprint: String::new(),
                values: fields.values.clone().into_iter().collect(),
                lengths: fields.unit_lengths_dmm.clone(),
                list_keys: sizes::list_keys(tx, &keys)?,
                fields,
                rows,
                open_photos: open.iter().map(|j| j.photo_id).collect(),
                placing: open
                    .iter()
                    .filter(|j| j.kind == RunKind::Place)
                    .map(|j| j.photo_id)
                    .collect(),
                sent,
                published,
                under_way,
                guide,
            })
        })?;
        let sorted = |map: &HashMap<String, Json>| -> BTreeMap<String, String> {
            map.iter().map(|(k, v)| (k.clone(), canonical(v))).collect()
        };
        let mut open: Vec<i64> = input.open_photos.iter().copied().collect();
        open.sort_unstable();
        let mut lists: Vec<&String> = input.list_keys.iter().collect();
        lists.sort();
        input.fingerprint = sha256_hex(
            format!(
                "{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{lists:?}\n{open:?}\n{}\n{}",
                input.guide,
                input.rows,
                sorted(&input.fields.values),
                sorted(&input.fields.unit_lengths_dmm),
                sorted(&input.fields.counts),
                input.published,
                input.under_way,
            )
            .as_bytes(),
        );
        Ok(input)
    }

    /// MC-DI11 for the scan: the drawings whose key in the present plan differs from the stored
    /// one are composed again, all in one transaction, with no call. A published session is
    /// looked at only when a value of its drawings changed or one was asked for by hand.
    pub(crate) fn recompose_session(
        &self,
        session_id: i64,
        item_id: i64,
        may_queue: bool,
    ) -> Result<Recomposed> {
        self.recompose(&SheetWork::whole(
            session_id,
            item_id,
            Purpose::Scan,
            may_queue,
        ))
    }

    /// MC-DI13 "Before freezing": the session's drawings brought to the present plan with no call.
    /// Answers the illustrations whose file still is not what the plan says; none for a published
    /// session still on the old layout that did not change (MC-DI12 "Exception").
    pub fn illustrations_bring_up_to_date(&self, session_id: i64) -> Result<HashSet<i64>> {
        let Some(item_id) = self.session_item(session_id)? else {
            return Ok(HashSet::new());
        };
        // What the scan would ask the model is left for it, as the scan itself would do.
        let may_queue = self.illustrator_settings().auto && !self.session_published(session_id)?;
        let done = self.recompose(&SheetWork::whole(
            session_id,
            item_id,
            Purpose::Publish,
            may_queue,
        ))?;
        if done.changed {
            self.illustrations_changed(session_id);
        }
        Ok(done.stale)
    }

    /// Whether a published session has a drawing whose file is not what the plan says. Nothing is
    /// composed or written.
    pub(crate) fn sheets_differ(&self, session_id: i64, item_id: i64) -> Result<bool> {
        let input = self.sheet_input(session_id, item_id, None)?;
        let mut parts = input
            .rows
            .iter()
            .filter(|r| r.takes_part(&input.guide))
            .peekable();
        if parts.peek().is_none() {
            return Ok(false);
        }
        if parts.any(|r| r.row.sheet_key.as_deref().is_none_or(|k| k == ASKED)) {
            return Ok(true);
        }
        let work = SheetWork::whole(session_id, item_id, Purpose::Publish, false);
        let planned =
            self.plan_session(&input, Vec::new(), &work, false, true, &Layers::default())?;
        Ok(!planned.stale.is_empty())
    }

    /// Plans, composes and stores (MC-DI11 "All together"): the files first, then the rows in one
    /// transaction, if nothing the plan was made from changed meanwhile. One session at a time,
    /// from the first reading to the clean-up: an attempt thrown away removes its files, which
    /// another thread may just have composed too. Never called inside a store transaction.
    pub(crate) fn recompose(&self, work: &SheetWork<'_>) -> Result<Recomposed> {
        let composing = self
            .state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .illustrator
            .composing
            .clone();
        let _one = composing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut tries = 0;
        loop {
            tries += 1;
            let mut input = self.sheet_input(work.session_id, work.item_id, work.run)?;
            let changes = (work.changes)(&input)?;
            let give_up = tries > PLAN_TRIES;
            if give_up && work.purpose == Purpose::Scan {
                self.illustrator_noted(work.session_id);
                return Ok(Recomposed::default());
            }
            if tries > PLAN_TRIES * 10 || (give_up && work.purpose != Purpose::Change) {
                return Err(Error::InvalidData(format!(
                    "session {} keeps changing",
                    work.session_id
                )));
            }
            let layers = Layers::default();
            let planned = self.plan_session(&input, changes, work, give_up, false, &layers);
            let made = layers.made.take();
            let planned = match planned {
                Ok(planned) => planned,
                Err(error) => {
                    self.forget_files(&made)?;
                    return Err(error);
                }
            };
            if !planned.needs.is_empty() {
                self.forget_files(&made)?;
                return Ok(Recomposed {
                    needs: planned.needs,
                    ..Recomposed::default()
                });
            }
            if work.purpose != Purpose::Change && planned.writes.is_empty() {
                if planned.note {
                    self.illustrator_noted(work.session_id);
                }
                return Ok(Recomposed {
                    withheld: planned.withheld,
                    stale: planned.stale,
                    ..Recomposed::default()
                });
            }
            if !made.is_empty() {
                tracing::info!(
                    target: LOG,
                    "illustrator.sheet.composed session={} views={}",
                    work.session_id,
                    made.len()
                );
            }
            let stored = self.store_planned(&mut input, &planned, work);
            match stored {
                Ok(Stored::Done) => return self.stored(work, planned),
                Ok(Stored::Stopped) => {
                    self.forget_files(&made)?;
                    return Ok(Recomposed {
                        stopped: true,
                        ..Recomposed::default()
                    });
                }
                Ok(Stored::Changed) => self.forget_files(&made)?,
                Err(error) => {
                    self.forget_files(&made)?;
                    return Err(error);
                }
            }
        }
    }

    /// The transaction. The count of changed rows is asked first: when it moved, the transaction
    /// is left and the inputs are read again; the same inputs → the write is tried again.
    fn store_planned(
        &self,
        input: &mut SheetInput,
        planned: &Planned,
        work: &SheetWork<'_>,
    ) -> Result<Stored> {
        for _ in 0..WRITE_TRIES {
            let stored = self.store.research_transaction(|tx| {
                let conn = tx.conn();
                if total_changes(conn)? != input.mark {
                    return Ok(None);
                }
                let Begin::Go(drawing_id) = (work.begin)(conn)? else {
                    return Ok(Some(Stored::Stopped));
                };
                for write in &planned.writes {
                    write_row(conn, write, drawing_id, work.run.is_some())?;
                }
                (work.finish)(conn, drawing_id)?;
                Ok(Some(Stored::Done))
            })?;
            if let Some(stored) = stored {
                return Ok(stored);
            }
            let again = self.sheet_input(work.session_id, work.item_id, work.run)?;
            if again.fingerprint != input.fingerprint {
                return Ok(Stored::Changed);
            }
            input.mark = again.mark;
        }
        Ok(Stored::Changed)
    }

    /// After the write: the replaced files go and the log lines are written.
    fn stored(&self, work: &SheetWork<'_>, planned: Planned) -> Result<Recomposed> {
        let old: Vec<String> = planned
            .writes
            .iter()
            .filter_map(|w| w.old_file.clone())
            .collect();
        self.forget_files(&old)?;
        for write in planned.writes.iter().filter(|w| !w.quiet) {
            let id = write.row.id;
            if write.row.sheet_key.as_deref() == Some(ASKED) {
                tracing::info!(
                    target: LOG,
                    "illustrator.sheet.asked view={} reason={}",
                    write.row.view_id,
                    write.reason
                );
            } else if !(write.own && work.run.is_some()) {
                tracing::info!(
                    target: LOG,
                    "illustrator.redrawn illustration={id} reason={} calls=0",
                    write.reason
                );
            }
            if let Some((x, y)) = write.composed {
                let ratio = (x / y).max(y / x);
                let line = format!(
                    "illustrator.sheet.fit session={} view={} x={x:.4} y={y:.4} ratio={ratio:.3}",
                    work.session_id, write.row.view_id
                );
                if ratio > STRETCH_WARNING {
                    tracing::warn!(target: LOG, "{line}");
                } else {
                    tracing::info!(target: LOG, "{line}");
                }
            }
        }
        for shrink in &planned.shrinks {
            tracing::info!(
                target: LOG,
                "illustrator.sheet.shrink item={} group={} s0={:.4} s={:.2}",
                work.item_id,
                shrink.group,
                shrink.s0,
                shrink.s
            );
        }
        if planned.note {
            self.illustrator_noted(work.session_id);
        }
        Ok(Recomposed {
            changed: planned.writes.iter().any(|w| !w.quiet),
            withheld: planned.withheld,
            stopped: false,
            stale: planned.stale,
            needs: Vec::new(),
            own: planned
                .writes
                .into_iter()
                .filter(|w| w.own)
                .map(|w| w.row)
                .collect(),
        })
    }

    /// `dry`: only which drawings differ (`Planned::stale`); nothing is composed, no write planned.
    fn plan_session(
        &self,
        input: &SheetInput,
        changes: Vec<ViewChange>,
        work: &SheetWork<'_>,
        give_up: bool,
        dry: bool,
        layers: &Layers,
    ) -> Result<Planned> {
        let mut planned = Planned::default();
        if !work.plan {
            return Ok(planned);
        }
        let now = self.clock.now_ms();
        let own: HashSet<i64> = changes.iter().map(|c| c.row.view_id).collect();
        let waits = input.under_way || input.run_open();
        // While a publish is under way its drawings stay: another one is only told what differs.
        let dry = dry || (work.purpose == Purpose::Publish && input.under_way);
        match work.purpose {
            Purpose::Change => {}
            Purpose::Scan => {
                if waits || (input.published && !self.published_asks(input, &mut planned)) {
                    return Ok(planned);
                }
            }
            Purpose::Publish => {
                if input.old_layout()
                    && !input.delivered_since()
                    && !self.published_asks(input, &mut planned)
                {
                    if dry {
                        planned.writes.clear();
                    }
                    return Ok(planned);
                }
            }
            Purpose::Redo => {
                if waits {
                    planned.needs.push(
                        if input.under_way {
                            redo::PUBLISHING_NOW
                        } else {
                            redo::DRAWING_NOW
                        }
                        .to_owned(),
                    );
                    return Ok(planned);
                }
            }
        }
        let plan = SheetPlan::new(&input.guide, &input.fields, &input.list_keys);
        let mut hold = work.purpose == Purpose::Change
            && (waits
                || give_up
                || changes.iter().any(|c| {
                    place::lines_snapshot(&c.lines)
                        != place::lines_snapshot(&place::view_lines(&input.guide, c.row.view_id))
                }));
        let mut parts: Vec<Part> = Vec::new();
        if !hold {
            let mut queued = false;
            for sheet_row in input
                .rows
                .iter()
                .filter(|r| r.takes_part(&input.guide) && !own.contains(&r.row.view_id))
            {
                let row = &sheet_row.row;
                let Some(drawing) = &sheet_row.drawing else {
                    continue;
                };
                if !plan.has(row.view_id) {
                    planned.stale.insert(row.id);
                    if work.purpose == Purpose::Redo {
                        planned.needs.push(input.size_need(row.view_id));
                        continue;
                    }
                    // The product of a published session goes onto the sheet: this view cannot
                    // now, so it is asked for and shows its wait.
                    if input.published && row.sheet_key.as_deref() != Some(ASKED) {
                        planned.writes.push(asked(sheet_row, now));
                    }
                    continue;
                }
                let lines = place::view_lines(&input.guide, row.view_id);
                let settled =
                    match self.settled(input, sheet_row, drawing, &lines, layers, work.may_queue) {
                        Ok(settled) => settled,
                        Err(error) => {
                            tracing::warn!(
                                target: LOG,
                                "illustrator.reshape_skipped illustration={} error={error}",
                                row.id
                            );
                            planned.stale.insert(row.id);
                            if work.purpose == Purpose::Redo {
                                planned
                                    .needs
                                    .push(input.need(row.view_id, redo::NOT_REDONE));
                            }
                            continue;
                        }
                    };
                if settled.ask {
                    if !work.may_queue {
                        planned.withheld |= self.illustrator_settings().auto;
                    } else if work.purpose == Purpose::Publish {
                        // Its line waits for the model's answer: the drawing stays as it is, the
                        // scan asks, and the others are composed.
                        planned.stale.insert(row.id);
                        planned.note = true;
                        continue;
                    } else if work.purpose == Purpose::Scan {
                        self.queue_place(work, sheet_row, drawing, &lines, &settled)?;
                        queued = true;
                        continue;
                    } else {
                        // The scan asks the model for this view first.
                        hold = true;
                        planned.note = true;
                        break;
                    }
                }
                let part = Part {
                    row: row.clone(),
                    drawing: drawing.clone(),
                    framing: sheet_row.framing.clone(),
                    marks: place::kept_not_on_piece(&sheet_row.marks, &lines),
                    lines,
                    geometry: settled.geometry,
                    own: false,
                    keeps_approval: settled.lines_changed,
                    reason: settled.reason,
                    stored_lines: sheet_row.lines_snapshot.clone(),
                };
                // The same line, already asked: its answer is on the way, and the drawing would
                // lose its state and its approval to it for a moment.
                if work.purpose == Purpose::Publish
                    && input.placing.contains(&drawing.source_photo_id)
                    && sheet_row.can_be_sent()
                    && outcome(input, &part).0 == IllustrationState::NeedsPoints
                {
                    planned.stale.insert(row.id);
                    continue;
                }
                parts.push(part);
            }
            if queued {
                return Ok(Planned {
                    withheld: planned.withheld,
                    ..Planned::default()
                });
            }
        }
        if hold {
            planned.writes.clear();
            parts.clear();
        }
        for change in changes {
            if hold || !plan.has(change.row.view_id) {
                planned
                    .writes
                    .push(asked_change(input, change, work.reason, now));
                continue;
            }
            parts.push(Part {
                marks: place::kept_not_on_piece(&change.marks, &change.lines),
                row: change.row,
                drawing: change.drawing,
                framing: change.framing,
                lines: change.lines,
                geometry: change.geometry,
                own: true,
                keeps_approval: change.keeps_approval,
                reason: work.reason,
                stored_lines: String::new(),
            });
        }
        for group in &plan.groups {
            loop {
                let before = (planned.writes.len(), planned.shrinks.len());
                let Err(error) =
                    self.plan_group(input, group, &parts, layers, work, now, dry, &mut planned)
                else {
                    break;
                };
                planned.writes.truncate(before.0);
                planned.shrinks.truncate(before.1);
                // A sibling whose drawing file cannot be read does not stop the others.
                let broken = layers.broken.borrow();
                let Some(at) = parts
                    .iter()
                    .position(|p| !p.own && broken.contains(&p.drawing.drawing_sha))
                else {
                    return Err(error);
                };
                let skipped = parts.remove(at);
                planned.stale.insert(skipped.row.id);
                if work.purpose == Purpose::Redo {
                    planned
                        .needs
                        .push(input.need(skipped.row.view_id, redo::NOT_REDONE));
                }
                tracing::warn!(
                    target: LOG,
                    "illustrator.reshape_skipped illustration={} error={error}",
                    skipped.row.id
                );
            }
        }
        if dry {
            planned.writes.clear();
        }
        if work.purpose == Purpose::Redo {
            let lost = lost_by(input, &planned.writes);
            planned.needs.extend(lost);
        }
        Ok(planned)
    }

    /// Whether the scan recomposes a published session: a drawing was asked for by hand, or a
    /// value of one changed. When not, a row from before the sheet gets the sizes it is compared
    /// with from now on; its file is not touched.
    fn published_asks(&self, input: &SheetInput, planned: &mut Planned) -> bool {
        let rows: Vec<&SheetRow> = input
            .rows
            .iter()
            .filter(|r| r.takes_part(&input.guide))
            .collect();
        if rows
            .iter()
            .any(|r| r.row.sheet_key.as_deref() == Some(ASKED) || input.value_changed(r))
        {
            return true;
        }
        for r in rows {
            let mut stored = snapshot_of(&r.row.values_snapshot);
            let sizes = input.size_entries(r.row.view_id);
            if r.row.sheet_key.is_some()
                || sizes.is_empty()
                || stored.keys().any(|k| k.starts_with(SIZE_PREFIX))
            {
                continue;
            }
            stored.extend(sizes);
            let mut row = r.row.clone();
            row.values_snapshot = json!(stored).to_string();
            planned.writes.push(quiet(row, r.lines_snapshot.clone()));
        }
        false
    }

    /// DI5.7, GS.7: a line of a delivered view needs the model's answer: one `place` run is
    /// queued. The lines are written with it, so the scan does not ask again; the stored places
    /// of a line that now measures something else go.
    fn queue_place(
        &self,
        work: &SheetWork<'_>,
        sheet_row: &SheetRow,
        drawing: &IllustrationDrawing,
        lines: &[GuideLine],
        settled: &Settled,
    ) -> Result<()> {
        if settled.lines_changed {
            let mut geometry: Json =
                serde_json::from_str(&sheet_row.row.geometry).unwrap_or_else(|_| json!({}));
            if let Some(entries) = geometry.as_object_mut() {
                for id in &settled.asked_anew {
                    entries.remove(&id.to_string());
                }
            }
            self.store.research_transaction(|tx| {
                let conn = tx.conn();
                conn.execute(
                    "UPDATE illustrations SET geometry=?2 WHERE id=?1",
                    params![sheet_row.row.id, geometry.to_string()],
                )
                .map_err(db)?;
                place::store_lines_snapshot(
                    conn,
                    work.session_id,
                    sheet_row.row.view_id,
                    &place::lines_snapshot(lines),
                )
            })?;
        }
        self.queue_illustrate(
            work.session_id,
            work.item_id,
            IllustratorJob {
                photo_id: drawing.source_photo_id,
                kind: RunKind::Place,
                note: None,
            },
        )?;
        Ok(())
    }

    /// The view's lines where they belong now, from the stored places and answers, with no call.
    /// Nothing of the view itself changed: the geometry as stored. Its lines changed: they are
    /// placed again from the answers the drawing already has. A value changed, or it is not on the
    /// sheet yet: the stored places, corrected by the values.
    fn settled(
        &self,
        input: &SheetInput,
        sheet_row: &SheetRow,
        drawing: &IllustrationDrawing,
        lines: &[GuideLine],
        layers: &Layers,
        may_queue: bool,
    ) -> Result<Settled> {
        let (guide, row, now) = (&input.guide, &sheet_row.row, &input.values);
        let stored = line_values(&row.values_snapshot);
        let shown = place::shown_values(guide, lines, now);
        let human = place::human_points(&row.human_points);
        let marked = place::not_on_piece_lines(guide, lines, &sheet_row.marks);
        let mut settled = Settled {
            geometry: row.geometry.clone(),
            ask: false,
            asked_anew: Vec::new(),
            lines_changed: false,
            reason: "sheet",
        };
        let view: Vec<_> = guide
            .views
            .iter()
            .filter(|v| v.id == row.view_id)
            .cloned()
            .collect();
        let examples = || {
            example::lines_for(
                self,
                guide,
                &view,
                std::slice::from_ref(row),
                drawing.source_photo_id,
            )
        };
        if lines_changed(&sheet_row.lines_snapshot, &place::lines_snapshot(lines)) {
            settled.lines_changed = true;
            settled.reason = "lines";
            let old: Json = serde_json::from_str(&sheet_row.lines_snapshot).unwrap_or_default();
            settled.asked_anew = lines
                .iter()
                .filter(|line| {
                    let was = old
                        .as_array()
                        .and_then(|rows| rows.iter().find(|o| o["line_id"] == line.id));
                    let spec = serde_json::to_value(&line.spec).unwrap_or_default();
                    was.is_none_or(|was| {
                        place::side_free(&sheet_spec(&was["spec"]))
                            != place::side_free(&sheet_spec(&spec))
                    })
                })
                .map(|l| l.id)
                .collect();
            let counted = place::counted_lines(guide, lines, now, &marked);
            let framed = layers.framed(self, &drawing.drawing_sha, sheet_row.framing.as_ref())?;
            let examples = examples()?;
            let (mut spots, found) =
                self.latest_spots(row.session_id, drawing.source_photo_id, &framed.unframed)?;
            spots.extend(self.latest_example(
                row.session_id,
                drawing.source_photo_id,
                &framed.unframed,
                &examples,
            )?);
            // XC.4: an `example` line is asked again only when its own spec changed (its ends or
            // their words); one an earlier call did not find stays "needs points" through the
            // edits of the view's other lines. NV2 (a): only a line that counts is asked.
            let changed_examples: Vec<i64> = examples
                .iter()
                .map(|l| l.line.id)
                .filter(|id| settled.asked_anew.contains(id))
                .collect();
            for id in &changed_examples {
                spots.remove(&format!("example:{id}:a"));
                spots.remove(&format!("example:{id}:b"));
            }
            let parts = Self::model_parts(row, lines, &found);
            settled.ask = changed_examples
                .iter()
                .any(|id| counted.iter().any(|l| l.id == *id))
                || place::needed_spots(&counted, &human)
                    .into_iter()
                    .any(|name| !spots.contains_key(&name))
                || place::parts_questions(guide, &counted, &human, now)
                    .iter()
                    .any(|q| {
                        counted.iter().any(|l| {
                            let spec = place::line_spec(l);
                            matches!(&spec.rule, Rule::Parts { part, .. } if *part == q.name)
                                && spec.side == q.side
                                && !parts.contains_key(&spec.id)
                        })
                    });
            let placed = place::place_framed(&framed, guide, lines, &spots, &parts, &human, now).0;
            settled.geometry = framed.unmap_geometry(&place::geometry_json(&placed));
            return Ok(settled);
        }
        let on_sheet = row.sheet_key.as_deref().is_some_and(|k| k != ASKED);
        if on_sheet && shown == stored {
            let sizes_differ = input
                .size_entries(row.view_id)
                .iter()
                .any(|(key, now)| snapshot_of(&row.values_snapshot).get(key) != Some(now));
            if sizes_differ {
                settled.reason = "values";
            }
            return Ok(settled);
        }
        settled.reason = if shown != stored || row.webp_sha.is_none() {
            "values"
        } else if row.sheet_key.is_none() {
            "layout"
        } else {
            "asked"
        };
        // A line whose value arrived after the drawing's questions were asked.
        let old_placed = place::placements_from_geometry(&row.geometry, lines);
        let mut example_ids: Option<Vec<i64>> = None;
        for (line, (_, placement)) in lines.iter().zip(&old_placed) {
            if !place::counts(guide, line, now, &marked)
                || place::has_value(guide, line, &stored)
                || placement.is_placed()
                || human.contains_key(&line.id.to_string())
            {
                continue;
            }
            settled.ask |= match place::line_spec(line).rule {
                Rule::Spots { .. } => {
                    !place::needed_spots(std::slice::from_ref(line), &human).is_empty()
                }
                Rule::Example => {
                    if example_ids.is_none() {
                        example_ids = Some(examples()?.iter().map(|e| e.line.id).collect());
                    }
                    example_ids
                        .as_ref()
                        .is_some_and(|ids| ids.contains(&line.id))
                }
                _ => false,
            };
        }
        // LC7 (c): a parts line whose number of entries changed.
        let recounted: Vec<i64> = lines
            .iter()
            .filter(|l| matches!(place::line_spec(l).rule, Rule::Parts { .. }))
            .filter(|l| place::part_count(guide, l, now) != place::part_count(guide, l, &stored))
            .map(|l| l.id)
            .collect();
        settled.ask |= lines.iter().filter(|l| recounted.contains(&l.id)).any(|l| {
            let m = place::part_count(guide, l, now);
            place::part_humans(&human, &l.id.to_string(), m)
                .iter()
                .any(Option::is_none)
        });
        if settled.ask && may_queue {
            return Ok(settled);
        }
        let framed = layers.framed(self, &drawing.drawing_sha, sheet_row.framing.as_ref())?;
        // LA6 (g): a line without stored geometry (a sum line the update added) by its rule.
        let mut placed = place::settled_framed(&row.geometry, &framed, guide, lines, &human, now);
        // Invariant LC7: no model part of the old count is kept.
        let framed_human = framed.map_human(&human);
        for (line, (spec, slot)) in lines.iter().zip(placed.iter_mut()) {
            if !recounted.contains(&line.id) {
                continue;
            }
            let m = place::part_count(guide, line, now);
            *slot = place::Placed::Parts {
                placement: place_parts(
                    &framed.framed.silhouette,
                    spec,
                    None,
                    &place::part_humans(&framed_human, &spec.id, m),
                    m,
                ),
                model: None,
            };
        }
        settled.geometry = framed.unmap_geometry(&place::geometry_json(&placed));
        Ok(settled)
    }

    /// One group: its scale, then every drawn view whose key at that scale is not the stored one.
    #[allow(clippy::too_many_arguments)] // The attempt's inputs and its one output.
    fn plan_group(
        &self,
        input: &SheetInput,
        group: &GroupPlan,
        parts: &[Part],
        layers: &Layers,
        work: &SheetWork<'_>,
        now: i64,
        dry: bool,
        planned: &mut Planned,
    ) -> Result<()> {
        let members: Vec<(&ViewPlan, Option<&Part>)> = group
            .views
            .iter()
            .map(|v| (v, parts.iter().find(|p| p.row.view_id == v.view_id)))
            .collect();
        if members.iter().all(|(_, part)| part.is_none()) {
            return Ok(());
        }
        let keys = GroupKeys::new(input, &members);
        let at_s0 = group.text_at_s0();
        let found = self.found_scale(input, work.session_id, group, &members, &keys, layers)?;
        let scale_text = group.text_of(&found);
        let mut stored_below = false;
        for (view, part) in &members {
            let Some(part) = part else { continue };
            let too_many = found.too_many.contains(&view.view_id);
            let key = if too_many {
                format!("{TOO_MANY}{}", keys.at(view, part, at_s0))
            } else {
                keys.at(view, part, scale_text)
            };
            let lines = place::lines_snapshot(&part.lines);
            let values_snapshot = input.values_snapshot(view.view_id, &part.lines);
            let same = part.row.sheet_key.as_deref() == Some(key.as_str())
                && (too_many || part.row.webp_sha.is_some());
            if same && !part.own {
                if part.row.values_snapshot != values_snapshot || part.stored_lines != lines {
                    let mut row = part.row.clone();
                    row.values_snapshot = values_snapshot;
                    planned.writes.push(quiet(row, lines));
                }
                continue;
            }
            if dry {
                planned.stale.insert(part.row.id);
                continue;
            }
            let mut row = part.row.clone();
            let mut composed = None;
            let old_file = row.webp_sha.clone();
            if !too_many && !same {
                let scale_view = scale_view(self, input, view, Some(part), layers)?;
                let Some((sheet, layout)) = draw_view(&scale_view, found.scale.unwrap_or(1.0))
                else {
                    layers.broke(&part.drawing.drawing_sha);
                    return Err(Error::InvalidData(format!(
                        "drawing {} has no piece on it",
                        part.drawing.drawing_sha
                    )));
                };
                let sha = self
                    .illustration_files()
                    .put_delivered(&sheet_png(&sheet), DeliveredFormat::Png)?;
                layers.made.borrow_mut().push(sha.clone());
                composed = Some((layout.fit.factor_x, layout.fit.factor_y));
                row.webp_sha = Some(sha);
                row.file_format = DeliveredFormat::Png;
                stored_below |= matches!(scale_text, ScaleText::Hundredths(_));
            }
            settle_state(input, part, &mut row);
            row.geometry = part.geometry.clone();
            row.values_snapshot = values_snapshot;
            row.sheet_key = Some(key);
            row.changed_at = now;
            planned.writes.push(Write {
                old_file: old_file.filter(|old| row.webp_sha.as_deref() != Some(old.as_str())),
                marks: part.marks.clone(),
                lines,
                framing: part.framing.clone(),
                own: part.own,
                quiet: false,
                reason: part.reason,
                composed,
                row,
            });
        }
        if stored_below && let (Some(s), Some((s0, _))) = (found.scale, group.s0(&found.too_many)) {
            planned.shrinks.push(Shrink {
                group: group.name.clone(),
                s0,
                s,
            });
        }
        Ok(())
    }

    /// The sheet of one view without its lines (MC-DI8 "Points"), at its group's `s0`: the piece
    /// does not move while its points are placed one after another, which can change the scale the
    /// lines need. A view that cannot be sized now keeps its drawing's proportions.
    pub(crate) fn bare_sheet(
        &self,
        input: &SheetInput,
        view_id: i64,
        framed: &place::FramedDrawing,
    ) -> Result<BareSheet> {
        let plan = SheetPlan::new(&input.guide, &input.fields, &input.list_keys);
        let (scale, position, size) =
            plan.view(view_id)
                .map_or((1.0, Position::Standing, None), |(group, view)| {
                    (
                        group.s0(&[]).map_or(1.0, |(scale, _)| scale),
                        view.position,
                        view.size_cm(),
                    )
                });
        let framing = framed.frame.unwrap_or_else(DrawingFrame::identity);
        let (image, fit) =
            place_piece(&framed.unframed.drawing, &framing, size, scale, position)
                .ok_or_else(|| Error::InvalidData("the drawing has no piece on it".into()))?;
        Ok(BareSheet {
            image,
            framing,
            drawing_size: framed.size,
            fit,
        })
    }

    /// The PNG of one drawing of a session on its sheet as it is delivered, with one line
    /// highlighted and its numbers on or off; `lines` stands for its own lines when they are only
    /// tried. Nothing is stored. A view that cannot be sized now keeps its drawing's proportions;
    /// one with too many lines is shown at its group's `s0`.
    pub(crate) fn sheet_image(
        &self,
        input: &SheetInput,
        id: i64,
        lines: Option<OwnLines>,
        highlight: Option<i64>,
        numbers: bool,
    ) -> Result<Vec<u8>> {
        let row = &input.row(id)?.row;
        let layers = Layers::default();
        let part_of = |r: &SheetRow| -> Option<Part> {
            let lines = place::view_lines(&input.guide, r.row.view_id);
            Some(Part {
                row: r.row.clone(),
                drawing: r.drawing.clone()?,
                framing: r.framing.clone(),
                marks: place::kept_not_on_piece(&r.marks, &lines),
                lines,
                geometry: r.row.geometry.clone(),
                own: false,
                keeps_approval: true,
                reason: "",
                stored_lines: String::new(),
            })
        };
        let mut own = part_of(input.row(id)?)
            .ok_or_else(|| Error::NotFound("the view has no drawing".into()))?;
        if let Some(tried) = lines {
            own.lines = tried.lines;
            own.geometry = tried.geometry;
            own.marks = json!({});
        }
        let plan = SheetPlan::new(&input.guide, &input.fields, &input.list_keys);
        let alone = ViewPlan {
            view_id: row.view_id,
            position: Position::Standing,
            size: None,
        };
        let (view, scale) = match plan.view(row.view_id) {
            None => (&alone, 1.0),
            Some((group, view)) => {
                // A sibling whose file cannot be read takes no part, as in the plan.
                let siblings: Vec<Part> = input
                    .rows
                    .iter()
                    .filter(|r| r.row.id != row.id && r.takes_part(&input.guide))
                    .filter(|r| group.views.iter().any(|v| v.view_id == r.row.view_id))
                    .filter_map(part_of)
                    .filter(|p| layers.get(self, &p.drawing.drawing_sha).is_ok())
                    .collect();
                let members: Vec<(&ViewPlan, Option<&Part>)> = group
                    .views
                    .iter()
                    .map(|v| {
                        let part = std::iter::once(&own)
                            .chain(&siblings)
                            .find(|p| p.row.view_id == v.view_id);
                        (v, part)
                    })
                    .collect();
                let keys = GroupKeys::new(input, &members);
                let found =
                    self.found_scale(input, row.session_id, group, &members, &keys, &layers)?;
                let s0 = || group.s0(&[]).map(|(scale, _)| scale);
                let scale = if found.too_many.contains(&row.view_id) {
                    s0()
                } else {
                    found.scale
                };
                (view, scale.unwrap_or(1.0))
            }
        };
        let mut shown = scale_view(self, input, view, Some(&own), &layers)?;
        let highlight = highlight.map(|id| id.to_string());
        for line in &mut shown.lines {
            line.highlight = highlight.as_deref() == Some(line.spec.id.as_str());
            if !numbers {
                line.label = None;
            }
        }
        let (sheet, _) = draw_view(&shown, scale).ok_or_else(|| {
            Error::InvalidData(format!(
                "drawing {} has no piece on it",
                own.drawing.drawing_sha
            ))
        })?;
        Ok(sheet_png(&sheet))
    }

    /// The group's scale for its drawn views (MC-DI10).
    fn found_scale(
        &self,
        input: &SheetInput,
        session_id: i64,
        group: &GroupPlan,
        members: &[(&ViewPlan, Option<&Part>)],
        keys: &GroupKeys,
        layers: &Layers,
    ) -> Result<GroupScale> {
        let at_s0 = group.text_at_s0();
        // A9: every drawn view already is what the plan says at `s0`, so all of them fit there.
        let up_to_date = members.iter().all(|(view, part)| {
            part.is_none_or(|p| {
                p.row.webp_sha.is_some()
                    && p.row.sheet_key.as_deref() == Some(keys.at(view, p, at_s0).as_str())
            })
        });
        if up_to_date {
            return Ok(GroupScale {
                scale: group.s0(&[]).map(|(scale, _)| scale),
                too_many: Vec::new(),
            });
        }
        let mut text = String::new();
        for (view, part) in members {
            let key = part.map_or_else(|| "-".to_owned(), |p| keys.at(view, p, at_s0));
            text.push_str(&format!("{}:{:?}:{key}\n", view.view_id, view.size));
        }
        self.scale_of_group(
            input,
            session_id,
            group,
            sha256_hex(text.as_bytes()),
            members,
            layers,
        )
    }

    /// MC-DI10's search, remembered per group by what it was asked with (A9).
    fn scale_of_group(
        &self,
        input: &SheetInput,
        session_id: i64,
        group: &GroupPlan,
        asked: String,
        members: &[(&ViewPlan, Option<&Part>)],
        layers: &Layers,
    ) -> Result<GroupScale> {
        let slot = (session_id, group.name.clone());
        let known = self
            .state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .illustrator
            .scales
            .get(&slot)
            .filter(|(with, _)| *with == asked)
            .map(|(_, found)| found.clone());
        if let Some(found) = known {
            return Ok(found);
        }
        let mut views: Vec<ScaleView> = members
            .iter()
            .map(|(view, part)| scale_view(self, input, view, *part, layers))
            .collect::<Result<_>>()?;
        // The answer does not depend on the order; a scale is given up at the first view that does
        // not fit, so the view with the most lines is asked first (A9).
        views.sort_by_key(|v| std::cmp::Reverse(v.lines.len()));
        let found = find_scale(&views);
        self.state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .illustrator
            .scales
            .insert(slot, (asked, found.clone()));
        Ok(found)
    }
}

/// A sheet without lines, as Place points shows it (MC-DI8 "Points"): the piece on it and the
/// path of a point both ways, with points of the sheet normalised by its edge.
pub(crate) struct BareSheet {
    pub(crate) image: image::RgbaImage,
    framing: DrawingFrame,
    drawing_size: (u32, u32),
    fit: Fit,
}

impl BareSheet {
    /// Where a pixel of the framed drawing lies on the sheet.
    pub(crate) fn of_framed(&self, p: (f64, f64)) -> (f64, f64) {
        let f = &self.fit;
        on_sheet((
            f.x0 as f64 + (p.0 - f64::from(f.source_box.x0)) * f.factor_x,
            f.y0 as f64 + (p.1 - f64::from(f.source_box.y0)) * f.factor_y,
        ))
    }

    /// A drawn line's ends on the sheet; an `extent` line placed by its rule ends on the piece's
    /// box (MC-DI8).
    pub(crate) fn ends(&self, spec: &LineSpec, ends: &Ends) -> ((f64, f64), (f64, f64)) {
        if spec.rule != Rule::Extent || ends.origin != Origin::Rule {
            return (self.of_framed(ends.a), self.of_framed(ends.b));
        }
        let f = &self.fit;
        let (x0, y0) = (f.x0 as f64, f.y0 as f64);
        let (x1, y1) = (x0 + f64::from(f.width), y0 + f64::from(f.height));
        let (a, b) = match spec.side {
            Side::Top => ((x0, y0), (x1, y0)),
            Side::Bottom => ((x0, y1), (x1, y1)),
            Side::Left => ((x0, y0), (x0, y1)),
            Side::Right => ((x1, y0), (x1, y1)),
        };
        (on_sheet(a), on_sheet(b))
    }

    /// A point put on the sheet, back on the unframed drawing (normalised), which is how points
    /// are stored. One put beside the framed drawing goes to its nearest edge.
    pub(crate) fn to_drawing(&self, p: (f64, f64)) -> (f64, f64) {
        let edge = f64::from(SHEET);
        let p = (p.0 * edge, p.1 * edge);
        let back = |p| from_sheet(&self.framing, self.drawing_size, &self.fit, p);
        back(p)
            .or_else(|| {
                let (w, h) = framed_size(&self.framing, self.drawing_size);
                let f = &self.fit;
                let clamp = |v: f64, start: i64, origin: u32, size: u32, factor: f64| {
                    let from = start as f64 - f64::from(origin) * factor;
                    v.clamp(from, from + f64::from(size) * factor)
                };
                back((
                    clamp(p.0, f.x0, f.source_box.x0, w, f.factor_x),
                    clamp(p.1, f.y0, f.source_box.y0, h, f.factor_y),
                ))
            })
            .unwrap_or((0.0, 0.0))
    }
}

/// Sheet pixels as shares of the sheet's edge, kept on it.
fn on_sheet(p: (f64, f64)) -> (f64, f64) {
    let edge = f64::from(SHEET);
    ((p.0 / edge).clamp(0.0, 1.0), (p.1 / edge).clamp(0.0, 1.0))
}

/// The lines of a group's drawn views as their keys write them, made once per attempt.
struct GroupKeys(HashMap<i64, Vec<KeyLine>>);

impl GroupKeys {
    fn new(input: &SheetInput, members: &[(&ViewPlan, Option<&Part>)]) -> Self {
        Self(
            members
                .iter()
                .filter_map(|(v, part)| Some((v.view_id, key_lines(input, (*part)?))))
                .collect(),
        )
    }

    fn at(&self, view: &ViewPlan, part: &Part, scale: ScaleText) -> String {
        sheet_key(&KeyInput {
            version: place::LAYOUT_VERSION,
            position: view.position,
            scale,
            size: view.size,
            drawing_sha: &part.drawing.drawing_sha,
            framing: part.framing.as_ref(),
            lines: self.0.get(&view.view_id).map_or(&[], Vec::as_slice),
            geometry: &part.geometry,
        })
    }
}

/// The part's lines as the key writes them.
fn key_lines(input: &SheetInput, part: &Part) -> Vec<KeyLine> {
    let marked = place::not_on_piece_lines(&input.guide, &part.lines, &part.marks);
    part.lines
        .iter()
        .map(|line| {
            let marked = marked.contains(&line.id);
            KeyLine {
                line_id: line.id,
                spec: serde_json::to_value(&line.spec).unwrap_or_default(),
                marked,
                numbers: if marked {
                    Vec::new()
                } else {
                    place::printed_numbers(&input.guide, line, &input.values, &input.lengths)
                },
            }
        })
        .collect()
}

/// The part's lines that count, where they are, and what they draw.
fn drawn_part(
    input: &SheetInput,
    part: &Part,
) -> (Vec<GuideLine>, Vec<(LineSpec, place::Placed)>, place::Drawn) {
    let marked = place::not_on_piece_lines(&input.guide, &part.lines, &part.marks);
    let counted = place::counted_lines(&input.guide, &part.lines, &input.values, &marked);
    let placed = place::placements_from_geometry(&part.geometry, &counted);
    let drawn = place::drawn_lines(
        &input.guide,
        &counted,
        &placed,
        &input.values,
        &input.lengths,
        None,
    );
    (counted, placed, drawn)
}

/// The state of a drawing with the part's lines, and its reason.
fn outcome(input: &SheetInput, part: &Part) -> (IllustrationState, Option<String>) {
    let (counted, placed, drawn) = drawn_part(input, part);
    place::counted_outcome(
        &input.guide,
        &part.drawing,
        &counted,
        &placed,
        drawn.unknown_unit,
    )
}

/// MC-DI11 "so a shop never loses a drawing by it": what each view needs whose drawing can be sent
/// now and could not be after `writes`. A detail view is never sent from the sheet and asks for
/// nothing; a view without a shot of its own is sent only while its old file is (MC-DI13).
fn lost_by(input: &SheetInput, writes: &[Write]) -> Vec<String> {
    let mut needs = Vec::new();
    for was in input
        .rows
        .iter()
        .filter(|r| r.takes_part(&input.guide) && r.can_be_sent())
    {
        let view_id = was.row.view_id;
        let Some(view) = input.view(view_id).filter(|v| v.detail_of.is_none()) else {
            continue;
        };
        if view.container_id.is_none() {
            let sent = was
                .row
                .webp_sha
                .as_ref()
                .is_some_and(|s| input.sent.contains(s));
            if sent {
                needs.push(input.need(view_id, redo::SET_UP));
            }
            continue;
        }
        let Some(write) = writes.iter().find(|w| !w.quiet && w.row.view_id == view_id) else {
            continue;
        };
        if is_too_many(write.row.sheet_key.as_deref()) {
            needs.push(input.need(view_id, TOO_MANY_LINES));
        } else if write.row.state == IllustrationState::NeedsPoints {
            let reason = write.row.reason.as_deref();
            needs.push(input.need(view_id, reason.unwrap_or("Place the points of a line")));
        }
    }
    needs
}

/// DI3.7: the row's state and reason with the lines where they are now; the approval goes when
/// the drawing comes to need points, unless the caller keeps it.
fn settle_state(input: &SheetInput, part: &Part, row: &mut Illustration) {
    let (state, reason) = outcome(input, part);
    if !part.keeps_approval
        && row.state != IllustrationState::NeedsPoints
        && state == IllustrationState::NeedsPoints
    {
        row.approved = false;
    }
    row.state = state;
    row.reason = reason;
}

/// The engine's view: its size, its drawing with the framing, and its lines with their ends
/// normalised on the unframed drawing.
fn scale_view(
    svc: &ResearchService,
    input: &SheetInput,
    view: &ViewPlan,
    part: Option<&Part>,
    layers: &Layers,
) -> Result<ScaleView> {
    let mut out = ScaleView {
        id: view.view_id,
        size_cm: view.size_cm(),
        position: view.position,
        piece: None,
        lines: Vec::new(),
    };
    let Some(part) = part else { return Ok(out) };
    let layer = layers.get(svc, &part.drawing.drawing_sha)?;
    let (w, h) = layer.drawing.dimensions();
    let norm = |p: (f64, f64)| (p.0 / f64::from(w), p.1 / f64::from(h));
    out.lines = drawn_part(input, part)
        .2
        .lines
        .into_iter()
        .map(|line| DrawnLine {
            placement: match &line.placement {
                Placement::Placed(ends) => Placement::Placed(Ends {
                    a: norm(ends.a),
                    b: norm(ends.b),
                    origin: ends.origin,
                }),
                unplaced => unplaced.clone(),
            },
            label: line.label.clone().filter(|l| !l.trim().is_empty()),
            ..line
        })
        .collect();
    out.piece = Some(ScalePiece {
        drawing: layer.drawing.clone(),
        framing: part
            .framing
            .as_ref()
            .map_or_else(DrawingFrame::identity, place::drawing_frame),
    });
    Ok(out)
}

/// Only the row's snapshots are written: its file already is what the plan says.
fn quiet(row: Illustration, lines: String) -> Write {
    Write {
        row,
        marks: Json::Null,
        lines,
        framing: None,
        own: false,
        quiet: true,
        reason: "sheet",
        composed: None,
        old_file: None,
    }
}

/// A sibling that cannot be composed now, asked for: everything it has stays.
fn asked(sheet_row: &SheetRow, now: i64) -> Write {
    let mut row = sheet_row.row.clone();
    row.sheet_key = Some(ASKED.to_owned());
    row.changed_at = now;
    Write {
        row,
        marks: sheet_row.marks.clone(),
        lines: sheet_row.lines_snapshot.clone(),
        framing: sheet_row.framing.clone(),
        own: false,
        quiet: false,
        reason: "values",
        composed: None,
        old_file: None,
    }
}

/// The caller's change stored without a file of its own: the inputs are kept, a delivered file
/// stays, and the scan composes it.
fn asked_change(input: &SheetInput, change: ViewChange, reason: &'static str, now: i64) -> Write {
    let part = Part {
        marks: place::kept_not_on_piece(&change.marks, &change.lines),
        row: change.row,
        drawing: change.drawing,
        framing: change.framing,
        lines: change.lines,
        geometry: change.geometry,
        own: true,
        keeps_approval: change.keeps_approval,
        reason,
        stored_lines: String::new(),
    };
    let mut row = part.row.clone();
    settle_state(input, &part, &mut row);
    row.geometry = part.geometry;
    row.sheet_key = Some(ASKED.to_owned());
    row.changed_at = now;
    Write {
        row,
        marks: part.marks,
        lines: place::lines_snapshot(&part.lines),
        framing: part.framing,
        own: true,
        quiet: false,
        reason,
        composed: None,
        old_file: None,
    }
}

fn write_row(
    conn: &Connection,
    write: &Write,
    drawing_id: Option<i64>,
    delivered: bool,
) -> Result<()> {
    let (session_id, view_id) = (write.row.session_id, write.row.view_id);
    if write.quiet {
        conn.execute(
            "UPDATE illustrations SET values_snapshot=?3 WHERE session_id=?1 AND view_id=?2",
            params![session_id, view_id, write.row.values_snapshot],
        )
        .map_err(db)?;
        return place::store_lines_snapshot(conn, session_id, view_id, &write.lines);
    }
    let mut row = write.row.clone();
    if write.own && drawing_id.is_some() {
        row.drawing_id = drawing_id;
    }
    let change = if write.own && delivered {
        DrawingChange::Delivered
    } else {
        DrawingChange::Redrawn
    };
    store::put_illustration(conn, &row, change)?;
    // After the row: a new drawing clears the framing of the old one.
    if write.own {
        place::store_framing(conn, session_id, view_id, write.framing.as_ref())?;
    }
    place::store_not_on_piece(conn, session_id, view_id, &write.marks)?;
    // GS.7: the lines this file draws.
    place::store_lines_snapshot(conn, session_id, view_id, &write.lines)?;
    if row.sheet_key.as_deref() != Some(ASKED) {
        // LA6 (f): the layout this file was composed with.
        place::store_layout_version(conn, session_id, view_id, place::LAYOUT_VERSION)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use psm_core::domain::dimension_guide::{DrawnAt, GuideDimension, GuideView};

    use super::*;

    /// One changed input of a key.
    type Change<'a> = (&'a str, Box<dyn Fn(&mut KeyInput<'static>) + 'a>);

    fn line(spec: Json, marked: bool, number: &str) -> &'static [KeyLine] {
        vec![KeyLine {
            line_id: 7,
            spec,
            marked,
            numbers: vec![number.into()],
        }]
        .leak()
    }

    fn framing(straighten: f64) -> CompositionValues {
        serde_json::from_value(json!({
            "kind": "normal", "shape": "free", "orientation": "named",
            "quarter_turns": 0, "flip": "none", "straighten": straighten,
            "rect": {"x": 0.1, "y": 0.1, "w": 0.8, "h": 0.8}
        }))
        .unwrap()
    }

    fn spec(side: &str, distance: Option<f64>) -> Json {
        let mut spec = json!({"rule": "extent", "side": side, "row": 0});
        if let Some(distance) = distance {
            spec["distance"] = json!(distance);
        }
        spec
    }

    fn input() -> KeyInput<'static> {
        KeyInput {
            version: 4,
            position: Position::Standing,
            scale: ScaleText::Widest(1000),
            size: Some((1000, 710)),
            drawing_sha: "drawing",
            framing: None,
            lines: line(spec("bottom", None), false, "100 cm"),
            geometry: r#"{"lines":[{"line_id":7,"a":[0.1,0.9],"b":[0.9,0.9]}]}"#,
        }
    }

    /// C4: the same input gives the same key, and so does one that differs only in what the sheet
    /// ignores.
    #[test]
    fn ds7_c4a_the_same_drawing_has_the_same_key() {
        let key = sheet_key(&input());
        assert_eq!(key.len(), 64);
        assert_eq!(key, sheet_key(&input()));
        // MC-DI9: a line's distance is not used on the sheet.
        let mut moved = input();
        moved.lines = line(spec("bottom", Some(1.5)), false, "100 cm");
        assert_eq!(key, sheet_key(&moved));
        // The order in which the spec's fields were written says nothing.
        let mut reordered = input();
        reordered.lines = line(
            json!({"row": 0, "side": "bottom", "rule": "extent"}),
            false,
            "100 cm",
        );
        assert_eq!(key, sheet_key(&reordered));
    }

    /// C4: every input that changes the picture changes the key.
    #[test]
    fn ds7_c4b_everything_the_file_shows_is_in_the_key() {
        let changes: Vec<Change<'_>> = vec![
            ("position", Box::new(|k| k.position = Position::FromAbove)),
            ("detail", Box::new(|k| k.position = Position::Detail)),
            ("scale", Box::new(|k| k.scale = ScaleText::Widest(1010))),
            (
                "scale of the tallest",
                Box::new(|k| k.scale = ScaleText::Tallest(1000)),
            ),
            // 1020 / 100 cm = 10.2 by the formula, and 10.2 found by the search.
            (
                "the same scale by search",
                Box::new(|k| k.scale = ScaleText::Hundredths(1020)),
            ),
            ("no scale", Box::new(|k| k.scale = ScaleText::NoScale)),
            ("width", Box::new(|k| k.size = Some((1001, 710)))),
            ("height", Box::new(|k| k.size = Some((1000, 711)))),
            ("no size", Box::new(|k| k.size = None)),
            ("drawing", Box::new(|k| k.drawing_sha = "another")),
            (
                "framing",
                Box::new(|k| k.framing = Some(Box::leak(Box::new(framing(0.0))))),
            ),
            (
                "another framing",
                Box::new(|k| k.framing = Some(Box::leak(Box::new(framing(1.0))))),
            ),
            (
                "a line's side",
                Box::new(|k| k.lines = line(spec("top", None), false, "100 cm")),
            ),
            (
                "a number",
                Box::new(|k| k.lines = line(spec("bottom", None), false, "101 cm")),
            ),
            (
                "a mark",
                Box::new(|k| k.lines = line(spec("bottom", None), true, "100 cm")),
            ),
            ("no line", Box::new(|k| k.lines = &[])),
            (
                "a point",
                Box::new(|k| {
                    k.geometry = r#"{"lines":[{"line_id":7,"a":[0.1,0.8],"b":[0.9,0.9]}]}"#;
                }),
            ),
            ("version", Box::new(|k| k.version = 5)),
        ];
        let mut seen = HashMap::from([(sheet_key(&input()), "nothing")]);
        for (what, change) in &changes {
            let mut changed = input();
            change(&mut changed);
            if let Some(same) = seen.insert(sheet_key(&changed), what) {
                panic!("{what} has the key of {same}");
            }
        }
    }

    fn view(id: i64, container: Option<i64>, horizontal: &[&str], vertical: &[&str]) -> GuideView {
        let keys = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect();
        GuideView {
            id,
            item_type: "Tables".into(),
            position: id,
            name: format!("View {id}"),
            container_id: container,
            detail_of: None,
            drawn_at: (!horizontal.is_empty()).then(|| DrawnAt {
                horizontal: keys(horizontal),
                vertical: keys(vertical),
            }),
        }
    }

    fn guide(views: Vec<GuideView>) -> DimensionGuide {
        let mut guide = DimensionGuide::empty("Tables");
        guide.dimensions = ["width", "height", "depth", "unused"]
            .iter()
            .zip(1..)
            .map(|(key, id)| GuideDimension {
                id,
                item_type: "Tables".into(),
                position: id,
                attribute_key: (*key).into(),
                label: None,
                hint: None,
                required: false,
                field_missing: false,
                count_key: None,
            })
            .collect();
        guide.views = views;
        guide
    }

    fn fields(values: &[(&str, &str)]) -> FieldValues {
        FieldValues {
            values: values
                .iter()
                .map(|(key, cm)| ((*key).to_owned(), json!(cm)))
                .collect(),
            ..FieldValues::default()
        }
    }

    fn sideboard() -> DimensionGuide {
        guide(vec![
            view(1, Some(1), &["width"], &["height"]),
            view(2, Some(2), &["depth"], &["height"]),
            view(3, Some(3), &["width"], &["depth"]),
        ])
    }

    /// C4: a field that no view uses changes neither the plan nor, with it, any key.
    #[test]
    fn ds7_c4c_a_field_no_view_uses_is_not_in_the_plan() {
        let plan = |unused: &str| {
            SheetPlan::new(
                &sideboard(),
                &fields(&[
                    ("width", "160"),
                    ("height", "71"),
                    ("depth", "45"),
                    ("unused", unused),
                ]),
                &HashSet::new(),
            )
        };
        assert_eq!(plan("10"), plan("99"));
    }

    #[test]
    fn ds7_c4d_the_plan_of_a_sideboard() {
        let plan = SheetPlan::new(
            &sideboard(),
            &fields(&[("width", "160"), ("height", "71"), ("depth", "45")]),
            &HashSet::new(),
        );
        let sized = |view_id, position, size| ViewPlan {
            view_id,
            position,
            size: Some(size),
        };
        assert_eq!(
            plan.groups,
            [GroupPlan {
                name: "main".into(),
                views: vec![
                    sized(1, Position::Standing, (1600, 710)),
                    sized(2, Position::Standing, (450, 710)),
                    sized(3, Position::FromAbove, (1600, 450)),
                ],
            }]
        );
        let main = &plan.groups[0];
        assert_eq!(main.s0(&[]), Some((6.375, ScaleText::Widest(1600))));
        // Without its widest views the side decides, and its height gives the scale.
        assert_eq!(
            main.s0(&[1, 3]),
            Some((1060.0 / 71.0, ScaleText::Tallest(710)))
        );
        let found = |scale, too_many: &[i64]| GroupScale {
            scale,
            too_many: too_many.to_vec(),
        };
        for (answer, text) in [
            (found(Some(6.375), &[]), ScaleText::Widest(1600)),
            (found(Some(6.12), &[]), ScaleText::Hundredths(612)),
            (found(Some(1060.0 / 71.0), &[1, 3]), ScaleText::Tallest(710)),
            (found(None, &[1, 2, 3]), ScaleText::NoScale),
        ] {
            assert_eq!(main.text_of(&answer), text);
        }
    }

    /// A view without a size is in no group; a detail view without one keeps its proportions and
    /// is alone, and so is a view drawn from a chosen shot (A13).
    #[test]
    fn ds7_c4e_views_outside_the_group() {
        let mut detail = view(4, Some(1), &[], &[]);
        detail.detail_of = Some(1);
        let plan = SheetPlan::new(
            &guide(vec![
                view(1, Some(1), &["width"], &["height"]),
                view(2, Some(2), &["depth"], &["height"]),
                view(3, Some(3), &[], &[]),
                detail,
                view(5, None, &["width"], &["height"]),
                view(6, None, &[], &[]),
            ]),
            &fields(&[("width", "160"), ("height", "71")]),
            &HashSet::new(),
        );
        let groups: Vec<(&str, Vec<(i64, bool)>)> = plan
            .groups
            .iter()
            .map(|g| {
                let views = g.views.iter().map(|v| (v.view_id, v.size.is_some()));
                (g.name.as_str(), views.collect())
            })
            .collect();
        assert_eq!(
            groups,
            [
                ("main", vec![(1, true)]),
                ("detail:4", vec![(4, false)]),
                ("view:5", vec![(5, true)]),
            ]
        );
        assert_eq!(plan.groups[1].views[0].position, Position::Detail);
        assert_eq!(plan.groups[1].text_at_s0(), ScaleText::NoScale);
        assert_eq!(plan.groups[2].views[0].position, Position::Standing);
        assert!(!plan.has(2), "its depth has no value");
        assert!(!plan.has(3) && !plan.has(6), "its Drawn at is not set");
    }
}
