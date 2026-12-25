//! The Views page's example drawing. A paid make is split at the command boundary:
//! begin records `generating`, while finish runs on a worker and records its result.
use std::path::PathBuf;

use super::{
    example, place,
    sheet_plan::{OwnLines, SheetPlan, ViewPlan},
    sizes,
};
use image::{ImageEncoder, imageops::FilterType};
use psm_core::domain::dimension_guide::{
    DimensionGuide, DraftKind, DraftQuestion, DraftState, DraftTurn, DraftTurnKind, GapPick,
    GuideLineSpec, LineDraft, LinePlacement, LineRule, LineSide, SetupEnd, SetupEnds,
};
use psm_core::mechanisms::{dimension_guide::suggested_place, drawing_size::FieldValues};
use psm_core::ports::store::Store;
use psm_core::{
    Error, Result,
    domain::dimension_guide::{ExampleSource, ExampleState, ViewExample},
    events::AppEvent,
};
use psm_illustrate::{
    clear::clear_white,
    ports::{CHECK_INSTRUCTION, CheckAnswer, style_prompt},
};
use psm_illustrate::{
    frame::DrawingFrame,
    layer::DrawnLine,
    lines::{self, Placement},
    mask::Mask,
    sheet::{
        Position,
        png::sheet_png,
        scale::{ScalePiece, ScaleView, draw_view, find_scale},
    },
    spots::SpotMap,
};
use psm_infra::sqlite::guide;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExampleOutline {
    pub width: u32,
    pub height: u32,
    pub rows: Vec<Vec<[u32; 2]>>,
}

/// SN.2–SN.5: the same independent edge search used by the Views canvas.
pub fn snap_end(point: (f64, f64), outline: &ExampleOutline, radius: f64, alt: bool) -> (f64, f64) {
    let opaque = |x: u32, y: u32| -> bool {
        outline
            .rows
            .get(y as usize)
            .is_some_and(|runs| runs.iter().any(|r| r[0] <= x && x <= r[1]))
    };
    let nearest = |value: f64, candidates: Vec<u32>| -> f64 {
        candidates
            .into_iter()
            .filter(|c| (*c as f64 - value).abs() <= radius)
            .min_by(|a, b| {
                (value - *a as f64)
                    .abs()
                    .total_cmp(&(value - *b as f64).abs())
                    .then(a.cmp(b))
            })
            .map(f64::from)
            .unwrap_or(value)
    };
    let (mut x, mut y) = point;
    if !alt {
        let row = point.1.round() as usize;
        let xs = outline
            .rows
            .get(row)
            .into_iter()
            .flatten()
            .flat_map(|r| [r[0], r[1]])
            .collect();
        x = nearest(point.0, xs);
        let col = point.0.round() as u32;
        let mut ys = Vec::new();
        let mut first = true;
        for row in 0..outline.height {
            if opaque(col, row) {
                if first {
                    ys.push(row);
                    first = false;
                }
                if row + 1 == outline.height || !opaque(col, row + 1) {
                    ys.push(row);
                }
            }
        }
        ys.push(outline.height.saturating_sub(1));
        y = nearest(point.1, ys);
    }
    (x / f64::from(outline.width), y / f64::from(outline.height))
}

pub fn setup_schema() -> serde_json::Value {
    fn object(properties: serde_json::Value) -> serde_json::Value {
        let required = properties
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        json!({"type":"object","properties":properties,"required":required,"additionalProperties":false})
    }
    let string = json!({"type":"string"});
    let nullable_string = json!({"type":["string","null"]});
    let point = object(json!({"x":{"type":"number"},"y":{"type":"number"},"words":string}));
    json!({
        "type":"object","additionalProperties":false,
        "required":["state","field","sum","kind","mode","ends","sentence","question","add_field","part","beside"],
        "properties":{
            "state":{"type":"string","enum":["proposed","question","unplaced"]},
            "field":nullable_string,"sum":{"type":"array","items":string},
            "kind":{"type":"string","enum":["single","repeat","sum"]},
            "mode":{"type":"string","enum":["across","outside"]},
            "beside":{"type":"boolean"},
            "ends":object(json!({"a":point,"b":point})),"sentence":string,
            "question":{"anyOf":[object(json!({"text":string,"choices":{"type":"array","items":string}})),{"type":"null"}]},
            "add_field":nullable_string,"part":nullable_string
        }
    })
}

pub const SETUP_INSTRUCTION: &str = "Identify the drawn measurement line. Give one proposal, one question, or say you cannot tell. Use only the supplied fields and answer the strict schema. Set beside to true when the line measures one part of the piece that stands away from the piece's middle (its ends lie on that part, for example the height of a cabinet at one end of a bench) or when the person's words name a part (\"the cabinet\", \"the drawer unit\"), and then say in the sentence that the line will stand beside that part on each piece, whichever side it is on; otherwise false. For a chair's or a seat's overall width, propose the extent rule (outermost left to outermost right of the silhouette). For a seat depth, name both ends: \"front edge of the seat\" and \"where the seat meets the backrest\". For repeated parts, name the parts themselves (for an extending table \"leaf\"), never the field.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssistantStatus {
    pub available: bool,
    pub reason: Option<String>,
}

/// §4.7: the log line of one finished setup turn; `calls` is the number of calls the turn sent (0 when it ended
/// before any call: no ready example, a refusal before sending).
pub fn asked_line(draft: &LineDraft, calls: usize) -> String {
    let state = match draft.state {
        DraftState::Proposed => "proposed",
        DraftState::Question => "question",
        _ => "unplaced",
    };
    format!(
        "view_setup.asked draft={} state={} calls={}",
        draft.id, state, calls
    )
}

/// SC.2: a turn's number in its unit key `setup:<draft>:<turn>`: the assistant's earlier replies on the draft + 1, so
/// an answer, a fix and asking again after "by hand" each start a new number.
fn turn_number(draft: &LineDraft) -> usize {
    draft
        .history
        .iter()
        .filter(|h| matches!(h.kind, DraftTurnKind::Proposal | DraftTurnKind::Question))
        .count()
        + 1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupUserAnswer {
    pub choice: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupAnswer {
    pub state: String,
    pub field: Option<String>,
    pub sum: Vec<String>,
    pub kind: String,
    pub mode: String,
    #[serde(default)]
    pub beside: bool,
    pub ends: SetupEnds,
    pub sentence: String,
    pub question: Option<DraftQuestion>,
    pub add_field: Option<String>,
    pub part: Option<String>,
}

/// The ends lie at the piece's left and right edges, within the tolerance `rule_for` uses.
fn spans_width(outline: &ExampleOutline, a: &SetupEnd, b: &SetupEnd) -> bool {
    let runs = || outline.rows.iter().flatten();
    let (Some(x0), Some(x1)) = (runs().map(|r| r[0]).min(), runs().map(|r| r[1]).max()) else {
        return false;
    };
    let y0 = outline.rows.iter().position(|r| !r.is_empty()).unwrap_or(0);
    let y1 = outline
        .rows
        .iter()
        .rposition(|r| !r.is_empty())
        .unwrap_or(0);
    let t = 0.02 * f64::from(x1 - x0).max((y1 - y0) as f64);
    let (left, right) = (a.x.min(b.x), a.x.max(b.x));
    let width = f64::from(outline.width);
    (left * width - f64::from(x0)).abs() <= t && (right * width - f64::from(x1)).abs() <= t
}

/// SC.3: validate the entire structured answer before replacing any part of the draft.
pub fn accept_answer(
    draft: &LineDraft,
    answer: SetupAnswer,
    guide: &DimensionGuide,
    eligible: &[psm_core::domain::dimension_guide::EligibleDimensionField],
    outline: &ExampleOutline,
    now: i64,
) -> Option<LineDraft> {
    let dimension = |key: &str| guide.dimensions.iter().find(|d| d.attribute_key == key);
    let field = answer.field.as_deref().map(dimension).transpose_option()?;
    let sum = answer
        .sum
        .iter()
        .map(|key| dimension(key).map(|d| d.id))
        .collect::<Option<Vec<_>>>()?;
    let kind = match answer.kind.as_str() {
        "single" => DraftKind::Single,
        "repeat" => DraftKind::Repeat,
        "sum" if sum.len() >= 2 => DraftKind::Sum,
        _ => return None,
    };
    if kind == DraftKind::Repeat
        && !eligible.iter().any(|e| {
            Some(e.key.as_str()) == answer.field.as_deref()
                && e.core_type == psm_core::domain::attribute::CoreType::DecimalList
        })
    {
        return None;
    }
    let placement = match answer.mode.as_str() {
        "across" => LinePlacement::Across,
        "outside" => LinePlacement::Outside,
        _ => return None,
    };
    let state = match answer.state.as_str() {
        "proposed" if field.is_some() || !sum.is_empty() => DraftState::Proposed,
        "question"
            if answer
                .question
                .as_ref()
                .is_some_and(|q| (2..=3).contains(&q.choices.len()) && !q.text.is_empty()) =>
        {
            DraftState::Question
        }
        "unplaced" => DraftState::Unplaced,
        _ => return None,
    };
    if answer.add_field.as_ref().is_some_and(|key| {
        !eligible
            .iter()
            .any(|e| &e.key == key && dimension(key).is_none())
    }) {
        return None;
    }
    if answer.add_field.is_some() && state != DraftState::Question {
        return None;
    }
    let valid_end = |e: &SetupEnd| {
        e.x.is_finite()
            && e.y.is_finite()
            && (0.0..=1.0).contains(&e.x)
            && (0.0..=1.0).contains(&e.y)
    };
    if !valid_end(&answer.ends.a) || !valid_end(&answer.ends.b) {
        return None;
    }
    let snap = |mut e: SetupEnd| {
        (e.x, e.y) = snap_end(
            (
                e.x * f64::from(outline.width),
                e.y * f64::from(outline.height),
            ),
            outline,
            9.0,
            false,
        );
        e
    };
    let mut next = draft.clone();
    next.state = state;
    next.dimension_id = field.map(|d| d.id);
    next.sum_of = sum;
    next.kind = kind;
    next.placement = placement;
    next.beside = answer.beside && placement == LinePlacement::Outside;
    next.a = snap(answer.ends.a);
    next.b = snap(answer.ends.b);
    // §32 point 8: a new width across the whole piece goes above it when one is already below.
    // Only the first proposal suggests a side; after it the side is what the owner sees and picks.
    if draft.line_id.is_none()
        && draft.last_proposal.is_none()
        && placement == LinePlacement::Outside
        && !next.beside
        && kind != DraftKind::Repeat
        && spans_width(outline, &next.a, &next.b)
    {
        let lines: Vec<GuideLineSpec> = guide
            .lines
            .iter()
            .filter(|l| l.view_id == draft.view_id)
            .map(|l| l.spec.clone())
            .collect();
        next.side = suggested_place(&lines, draft.side).0;
    }
    next.sentence = Some(answer.sentence.clone());
    next.question = answer.question.map(|mut q| {
        if let Some(key) = &answer.add_field {
            let name = eligible
                .iter()
                .find(|e| &e.key == key)
                .unwrap()
                .label
                .clone();
            q.choices = vec![format!("Add {name}"), "Pick another measurement".into()];
        }
        q
    });
    next.add_field = answer.add_field;
    next.part = answer.part;
    next.reason = None;
    if state == DraftState::Proposed {
        next.last_proposal =
            Some(psm_core::domain::dimension_guide::DraftProposal::from_draft(&next));
    }
    next.history.push(DraftTurn {
        kind: if state == DraftState::Question {
            DraftTurnKind::Question
        } else {
            DraftTurnKind::Proposal
        },
        text: answer.sentence,
        at: now,
    });
    Some(next)
}

trait OptionTranspose<T> {
    fn transpose_option(self) -> Option<Option<T>>;
}
impl<T> OptionTranspose<T> for Option<Option<T>> {
    fn transpose_option(self) -> Option<Option<T>> {
        match self {
            Some(Some(v)) => Some(Some(v)),
            Some(None) => None,
            None => Some(None),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExampleLine {
    pub line_id: i64,
    pub dimension_id: i64,
    pub name: String,
    pub rule: LineRule,
    pub kind: String,
    pub ends: Option<SetupEnds>,
    pub origin: String,
    pub side: psm_illustrate::lines::Side,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleDraft {
    pub a: SetupEnd,
    pub b: SetupEnd,
    pub kind: String,
    pub placement: LinePlacement,
    pub side: LineSide,
    pub part: Option<String>,
    pub dimension_name: Option<String>,
}

fn end(x: f64, y: f64) -> SetupEnd {
    SetupEnd { x, y, words: None }
}
fn near(a: (f64, f64), b: (f64, f64), t: f64) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) <= t
}
fn matches_ends(a: (f64, f64), b: (f64, f64), p: (f64, f64), q: (f64, f64), t: f64) -> bool {
    (near(a, p, t) && near(b, q, t)) || (near(a, q, t) && near(b, p, t))
}

/// A deterministic choice from the example's silhouette and the owner's drawn ends.
pub fn rule_for(mask: &Mask, draft: &RuleDraft) -> GuideLineSpec {
    let mut spec = GuideLineSpec::extent(draft.side);
    spec.ends = Some(SetupEnds {
        a: draft.a.clone(),
        b: draft.b.clone(),
    });
    if draft.kind == "repeat" {
        spec.rule = LineRule::Parts {
            part: draft
                .part
                .clone()
                .or_else(|| draft.dimension_name.clone())
                .unwrap_or_default(),
            total: false,
        };
        spec.placement = Some(LinePlacement::Outside);
        return spec.trimmed();
    }
    let Some(bbox) = mask.bbox() else {
        spec.rule = LineRule::Example;
        return spec.trimmed();
    };
    let p = (
        draft.a.x * mask.width as f64,
        draft.a.y * mask.height as f64,
    );
    let q = (
        draft.b.x * mask.width as f64,
        draft.b.y * mask.height as f64,
    );
    let t = 0.02 * (bbox.x1 - bbox.x0).max(bbox.y1 - bbox.y0) as f64;
    let horizontal = (q.0 - p.0).abs() >= (q.1 - p.1).abs();
    if horizontal && draft.placement == LinePlacement::Outside {
        for y in [bbox.y0, bbox.y1] {
            if matches_ends(
                p,
                q,
                (bbox.x0 as f64, y as f64),
                (bbox.x1 as f64, y as f64),
                t,
            ) {
                return spec.trimmed();
            }
        }
    } else if !horizontal && draft.placement == LinePlacement::Outside {
        for x in [bbox.x0, bbox.x1] {
            if matches_ends(
                p,
                q,
                (x as f64, bbox.y0 as f64),
                (x as f64, bbox.y1 as f64),
                t,
            ) {
                return spec.trimmed();
            }
        }
    }
    if horizontal {
        let y = (p.1 + q.1) / 2.0;
        let at = ((bbox.y1 as f64 - y) / (bbox.y1 - bbox.y0).max(1) as f64).clamp(0.01, 0.99);
        let row = (bbox.y1 as f64 - at * (bbox.y1 - bbox.y0) as f64).round() as u32;
        let mut runs = Vec::<(u32, u32)>::new();
        let mut start = None;
        for x in bbox.x0..=bbox.x1 + 1 {
            let solid = x <= bbox.x1 && mask.get(x, row);
            match (solid, start) {
                (true, None) => start = Some(x),
                (false, Some(a)) => {
                    runs.push((a, x - 1));
                    start = None
                }
                _ => {}
            }
        }
        if runs.len() >= 2 {
            let mut candidates = vec![GapPick::Outermost, GapPick::Widest];
            candidates.extend((1..runs.len()).map(|n| GapPick::Nth(n as u32)));
            for pick in candidates {
                let mut candidate = spec.clone();
                candidate.rule = LineRule::Gap { at, pick };
                let engine = serde_json::to_value(&candidate).ok().and_then(|mut v| {
                    v.as_object_mut()?.insert("id".into(), json!("draft"));
                    serde_json::from_value::<lines::LineSpec>(v).ok()
                });
                if let Some(engine) = engine
                    && let Placement::Placed(ends) =
                        lines::place(mask, &engine, &SpotMap::new(), None)
                    && matches_ends(p, q, ends.a, ends.b, t)
                {
                    candidate.placement = Some(draft.placement);
                    if draft.placement == LinePlacement::Across {
                        candidate.across_height = lines::across_height_of(mask, (p, q));
                    }
                    return candidate.trimmed();
                }
            }
        }
    }
    spec.rule = LineRule::Example;
    spec.placement = Some(draft.placement);
    spec.trimmed()
}

use super::{
    files::{GuideFiles, IllustrationFiles},
    images::DrawingImage,
};
use crate::{
    config::ResearchConfig,
    domain::{RunState, RunTrigger, Stage},
    gateway::{Answer, CallRequest, GatewayOutcome},
    ports::{EditSource, ImageEditRequest, ModelRequest},
    service::{MODEL_ACCOUNT, ResearchService},
    shop::ShopFacts,
    store::{self, NewRun},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExampleSourceOption {
    pub kind: ExampleSource,
    pub illustration_id: Option<i64>,
    pub sku: Option<String>,
    pub label: String,
}

fn data(error: impl std::fmt::Display) -> Error {
    Error::InvalidData(error.to_string())
}

/// EX.4: a style call that gave no image, worded as a piece's (`run.rs` `refused`), without
/// touching any run.
fn style_refusal(outcome: GatewayOutcome) -> String {
    match outcome {
        GatewayOutcome::Answered(_) => "the answer could not be read".into(),
        GatewayOutcome::NotDetermined(text) => text,
        GatewayOutcome::SkipToDecide | GatewayOutcome::EndAtCap => "cost limit".into(),
        GatewayOutcome::HoldOffline => "offline".into(),
        GatewayOutcome::RunFailed { text, .. } => {
            let prefix = format!("{} failed: ", Stage::Style.as_str());
            text.strip_prefix(&prefix).unwrap_or(&text).to_owned()
        }
    }
}

/// The failed example's reason the page shows: an error's message without its `invalid_*` code.
fn reason_text(error: &Error) -> String {
    match error {
        Error::InvalidData(message) | Error::InvalidValue(message) => message.clone(),
        other => other.to_string(),
    }
}

fn png(image: &image::RgbaImage) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            image,
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(data)?;
    Ok(bytes)
}

fn outline_of(mask: &Mask) -> ExampleOutline {
    let edge = mask.width.max(mask.height).max(1);
    let width = (512.0 * mask.width as f64 / edge as f64).round().max(1.0) as u32;
    let height = (512.0 * mask.height as f64 / edge as f64).round().max(1.0) as u32;
    let mask = mask.resized(width, height);
    let mut rows = Vec::new();
    for y in 0..height {
        let mut spans = Vec::new();
        let mut start = None;
        for x in 0..=width {
            let solid = x < width && mask.get(x, y);
            match (solid, start) {
                (true, None) => start = Some(x),
                (false, Some(a)) => {
                    spans.push([a, x - 1]);
                    start = None
                }
                _ => {}
            }
        }
        rows.push(spans);
    }
    ExampleOutline {
        width,
        height,
        rows,
    }
}

impl ResearchService {
    fn example_drawing(&self, view_id: i64, container_id: i64) -> Result<Option<image::RgbaImage>> {
        let Some(row) = self.example_get(view_id, container_id)? else {
            return Ok(None);
        };
        if row.state != ExampleState::Ready {
            return Ok(None);
        }
        let sha = row
            .drawing_sha
            .ok_or_else(|| data("ready example has no drawing"))?;
        Ok(Some(
            image::open(GuideFiles::new(&self.data_dir).png_path(&sha))
                .map_err(data)?
                .to_rgba8(),
        ))
    }

    fn example_guide(&self, view_id: i64, set_id: Option<i64>) -> Result<DimensionGuide> {
        psm_core::services::dimension_guide::DimensionGuideService::new(self.store.as_ref())
            .view_guide(view_id, set_id)
    }

    /// The silhouette of the view's ready example: the shot is the view's in `set_id`'s guide
    /// (EX.1: a set that changes the view's shot uses that shot's row).
    fn example_view_mask(&self, view_id: i64, set_id: Option<i64>) -> Result<Option<Mask>> {
        let guide = self.example_guide(view_id, set_id)?;
        let shot = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .and_then(|v| v.container_id);
        let Some(shot) = shot else { return Ok(None) };
        Ok(self
            .example_drawing(view_id, shot)?
            .map(|image| Mask::from_alpha(&image)))
    }

    pub fn example_outline(&self, view_id: i64) -> Result<Option<ExampleOutline>> {
        let Some(mask) = self.example_view_mask(view_id, None)? else {
            return Ok(None);
        };
        Ok(Some(outline_of(&mask)))
    }

    pub fn example_outline_for(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<Option<ExampleOutline>> {
        Ok(self
            .example_drawing(view_id, container_id)?
            .map(|image| outline_of(&Mask::from_alpha(&image))))
    }

    pub fn lines_on_example(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<ExampleLine>> {
        let guide = self.example_guide(view_id, set_id)?;
        let lines = place::view_lines(&guide, view_id);
        let labels = self.field_labels()?;
        let view = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .ok_or_else(|| Error::NotFound(format!("view {view_id}")))?;
        let example = if let Some(shot) = view.container_id {
            self.example_get(view_id, shot)?
        } else {
            None
        };
        let mask = if example
            .as_ref()
            .is_some_and(|e| e.state == ExampleState::Ready)
        {
            if let Some(shot) = view.container_id {
                self.example_drawing(view_id, shot)?
                    .map(|image| Mask::from_alpha(&image))
            } else {
                None
            }
        } else {
            None
        };
        let reference = guide.references.iter().find(|r| r.view_id == view_id);
        let reference_placed = if example
            .as_ref()
            .is_some_and(|e| e.source == Some(ExampleSource::Reference))
        {
            reference.map(|r| place::placements_from_geometry(&r.geometry, &lines))
        } else {
            None
        };
        let mut out = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            let (ends, origin) = if mask.is_none() {
                (None, "none")
            } else if let Some(ends) = &line.spec.ends {
                (Some(ends.clone()), "stored")
            } else if let Some(mask) = &mask {
                let placed = place::place_lines(
                    mask,
                    &guide,
                    std::slice::from_ref(line),
                    &SpotMap::new(),
                    &Default::default(),
                    &Default::default(),
                    &Default::default(),
                );
                match &placed[0].1 {
                    place::Placed::One(Placement::Placed(ends))
                        if !matches!(
                            line.spec.rule,
                            LineRule::Spots { .. } | LineRule::Example | LineRule::Parts { .. }
                        ) =>
                    {
                        (
                            Some(SetupEnds {
                                a: end(ends.a.0 / mask.width as f64, ends.a.1 / mask.height as f64),
                                b: end(ends.b.0 / mask.width as f64, ends.b.1 / mask.height as f64),
                            }),
                            "rule",
                        )
                    }
                    _ => {
                        let reference = reference_placed.as_ref().and_then(|r| r.get(index));
                        if let Some((_, place::Placed::One(Placement::Placed(ends)))) = reference {
                            (
                                Some(SetupEnds {
                                    a: end(
                                        ends.a.0 / mask.width as f64,
                                        ends.a.1 / mask.height as f64,
                                    ),
                                    b: end(
                                        ends.b.0 / mask.width as f64,
                                        ends.b.1 / mask.height as f64,
                                    ),
                                }),
                                "reference",
                            )
                        } else {
                            (None, "none")
                        }
                    }
                }
            } else {
                (None, "none")
            };
            let name = place::line_name(&guide, line, &labels);
            let fallback = place::line_spec(line);
            let side = match (&mask, &ends) {
                (Some(mask), Some(ends)) if fallback.beside => {
                    let placed =
                        place::Placed::One(Placement::Placed(psm_illustrate::lines::Ends {
                            a: (
                                ends.a.x * f64::from(mask.width),
                                ends.a.y * f64::from(mask.height),
                            ),
                            b: (
                                ends.b.x * f64::from(mask.width),
                                ends.b.y * f64::from(mask.height),
                            ),
                            origin: if origin == "rule" {
                                psm_illustrate::lines::Origin::Rule
                            } else {
                                psm_illustrate::lines::Origin::Human
                            },
                        }));
                    place::landed_side(mask, &fallback, &placed)
                }
                _ => fallback.side,
            };
            out.push(ExampleLine {
                line_id: line.id,
                dimension_id: line.dimension_id,
                name,
                rule: line.spec.rule.clone(),
                kind: if matches!(line.spec.rule, LineRule::Parts { .. }) {
                    "repeat"
                } else {
                    "single"
                }
                .into(),
                ends,
                origin: origin.into(),
                side,
            });
        }
        Ok(out)
    }
    pub fn rule_for(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        draft: &RuleDraft,
    ) -> Result<GuideLineSpec> {
        let mask = self
            .example_view_mask(view_id, set_id)?
            .ok_or_else(|| Error::NotFound("ready example".into()))?;
        Ok(rule_for(&mask, draft))
    }

    /// DR.5: a confirmed line's ends moved. RC again on the example (the set's shot in a set);
    /// what the owner chose for the line stays: its row, sum, distance, number side, direction,
    /// flip and, for a repeated-parts line, its part's name.
    pub fn line_move(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        a: SetupEnd,
        b: SetupEnd,
    ) -> Result<psm_core::domain::dimension_guide::Confirmed> {
        let guide = self.example_guide(view_id, set_id)?;
        let line = guide
            .lines
            .iter()
            .find(|l| l.view_id == view_id && l.dimension_id == dimension_id)
            .ok_or_else(|| Error::NotFound("line".into()))?;
        let part = match &line.spec.rule {
            LineRule::Parts { part, .. } => Some(part.clone()),
            _ => None,
        };
        let draft = RuleDraft {
            a,
            b,
            kind: if part.is_some() { "repeat" } else { "single" }.into(),
            placement: line.spec.placement(),
            side: line.spec.side,
            part,
            dimension_name: guide
                .dimensions
                .iter()
                .find(|d| d.id == dimension_id)
                .map(|d| d.label.clone().unwrap_or_else(|| d.attribute_key.clone())),
        };
        let mut spec = self.rule_for(view_id, set_id, &draft)?;
        spec.row = line.spec.row;
        spec.sum_of = line.spec.sum_of.clone();
        spec.distance = line.spec.distance;
        spec.number_side = line.spec.number_side;
        spec.direction = line.spec.direction;
        spec.flip = line.spec.flip;
        spec.beside = line.spec.beside;
        psm_core::services::dimension_guide::DimensionGuideService::new(self.store.as_ref())
            .line_move(view_id, set_id, dimension_id, spec)
    }

    /// The ready example drawing's file (a PNG of `GuideFiles`), for the Views page's canvas;
    /// `None` while there is no ready example for the key.
    pub fn example_path(&self, view_id: i64, container_id: i64) -> Result<Option<PathBuf>> {
        Ok(self
            .example_get(view_id, container_id)?
            .filter(|row| row.state == ExampleState::Ready)
            .and_then(|row| row.drawing_sha)
            .map(|sha| GuideFiles::new(&self.data_dir).png_path(&sha)))
    }

    pub fn sample_values(
        &self,
        item_type: &str,
    ) -> Result<std::collections::BTreeMap<String, serde_json::Value>> {
        let guide = self.store.dimension_guide_get(item_type)?;
        let keys: Vec<String> = guide
            .dimensions
            .iter()
            .map(|d| d.attribute_key.clone())
            .collect();
        self.samples_of(item_type, &keys)
    }

    /// Each field's value on the newest piece of the type that has one.
    fn samples_of(
        &self,
        item_type: &str,
        keys: &[String],
    ) -> Result<std::collections::BTreeMap<String, serde_json::Value>> {
        self.store.research_transaction(|tx| {
            let mut values=std::collections::BTreeMap::new();
            for key in keys {
                let mut stmt=tx.conn().prepare("SELECT DISTINCT s.item_id FROM sessions s JOIN items i ON i.id=s.item_id JOIN attribute_values v ON v.item_id=i.id AND v.key=?2 WHERE i.item_type=?1 AND v.valid=1 AND (v.ai_status IS NULL OR v.ai_status<>'cleared') ORDER BY s.created_at DESC,s.id DESC").map_err(data)?;
                let ids=stmt.query_map(params![item_type,key],|r|r.get::<_,i64>(0)).map_err(data)?
                    .collect::<rusqlite::Result<Vec<_>>>().map_err(data)?;
                for id in ids {
                    if let Some(value)=place::values_now(tx,id,std::slice::from_ref(key))?.remove(key) {
                        values.insert(key.clone(),value);break;
                    }
                }
            }
            Ok(values)
        })
    }

    /// The plan of the type's sheets with the sample values, as a piece's own values give it.
    fn sample_plan(&self, guide: &DimensionGuide) -> Result<SheetPlan> {
        let sizes = guide.views.iter().filter_map(|v| v.drawn_at.as_ref());
        let mut keys: Vec<String> = sizes
            .flat_map(|d| d.horizontal.iter().chain(&d.vertical))
            .cloned()
            .collect();
        keys.sort();
        keys.dedup();
        let count_keys: Vec<(String, String)> = guide
            .dimensions
            .iter()
            .filter(|d| keys.contains(&d.attribute_key))
            .filter_map(|d| Some((d.attribute_key.clone(), d.count_key.clone()?)))
            .collect();
        let counted: Vec<String> = count_keys.iter().map(|(_, count)| count.clone()).collect();
        let values = self.samples_of(&guide.item_type, &keys)?;
        let counts = self.samples_of(&guide.item_type, &counted)?;
        let (unit_lengths_dmm, lists) = self.store.research_transaction(|tx| {
            Ok((
                place::unit_lengths(tx, &keys)?,
                sizes::list_keys(tx, &keys)?,
            ))
        })?;
        let fields = FieldValues {
            values: values.into_iter().collect(),
            unit_lengths_dmm,
            counts: count_keys
                .into_iter()
                .filter_map(|(key, count)| Some((key, counts.get(&count)?.clone())))
                .collect(),
        };
        Ok(SheetPlan::new(guide, &fields, &lists))
    }

    fn published(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<
        Vec<(
            psm_core::domain::dimension_guide::GuideLine,
            ExampleLine,
            Vec<String>,
        )>,
    > {
        let guide = self.example_guide(view_id, set_id)?;
        let values = self.sample_values(&guide.item_type)?;
        let keys: Vec<String> = guide
            .dimensions
            .iter()
            .map(|d| d.attribute_key.clone())
            .collect();
        let lengths = self
            .store
            .research_transaction(|tx| place::unit_lengths(tx, &keys))?;
        let on = self.lines_on_example(view_id, set_id)?;
        let mut out = Vec::new();
        for line in place::view_lines(&guide, view_id) {
            let Some(example) = on.iter().find(|e| e.line_id == line.id) else {
                continue;
            };
            if example.ends.is_none() {
                continue;
            }
            // SV.2: the numbers come through a piece's label code (`drawn_lines`); a line with
            // no number to show (no sample, a sum member without one, an unknown unit) shows
            // the measurement's name.
            let labels = if line.spec.is_sum() {
                match place::sum_value(&guide, &line, &values, &lengths, &Default::default()) {
                    place::SumValue::Cm(cm) => place::cm_text(cm).map(|label| vec![label]),
                    place::SumValue::Missing(_) | place::SumValue::UnknownUnit => None,
                }
            } else {
                let key = guide
                    .dimensions
                    .iter()
                    .find(|d| d.id == line.dimension_id)
                    .map(|d| d.attribute_key.clone())
                    .unwrap_or_default();
                let value = values.get(&key);
                if matches!(line.spec.rule, LineRule::Parts { .. }) {
                    let entries: Vec<String> = value
                        .map(psm_core::mechanisms::lengths::entries_cm)
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(place::cm_text)
                        .collect();
                    (!entries.is_empty()).then_some(entries)
                } else {
                    match place::label_for(
                        value,
                        lengths.get(&key).unwrap_or(&serde_json::Value::Null),
                    ) {
                        place::LineLabel::Label(label) => Some(vec![label]),
                        place::LineLabel::NoValue | place::LineLabel::UnknownUnit => None,
                    }
                }
            }
            .unwrap_or_else(|| vec![example.name.clone()]);
            out.push((line, example.clone(), labels));
        }
        Ok(out)
    }

    pub fn published_labels(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<(String, String)>> {
        Ok(self
            .published(view_id, set_id)?
            .into_iter()
            .flat_map(|(_, example, labels)| {
                labels
                    .into_iter()
                    .map(move |label| (example.name.clone(), label))
            })
            .collect())
    }

    pub fn published_drawn(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        width: u32,
        height: u32,
        highlight: Option<i64>,
    ) -> Result<Vec<psm_illustrate::layer::DrawnLine>> {
        use psm_illustrate::lines::{Ends, Origin};
        let mut drawn = Vec::new();
        for (line, example, labels) in self.published(view_id, set_id)? {
            let Some(norm) = example.ends else { continue };
            for label in labels {
                drawn.push(DrawnLine {
                    spec: place::land(place::line_spec(&line), example.side),
                    placement: Placement::Placed(Ends {
                        a: (norm.a.x * f64::from(width), norm.a.y * f64::from(height)),
                        b: (norm.b.x * f64::from(width), norm.b.y * f64::from(height)),
                        origin: if example.origin == "rule" {
                            Origin::Rule
                        } else {
                            Origin::Human
                        },
                    }),
                    label: Some(label),
                    highlight: highlight == Some(line.id),
                    group: matches!(line.spec.rule, LineRule::Parts { .. })
                        .then(|| line.id.to_string()),
                    total: false,
                });
            }
        }
        Ok(drawn)
    }

    /// XG8 (c)–(d) (CR40): the lines that cross on the view's ready example drawing, as As
    /// published draws them; nothing when the view has no shot or no ready example. No call, no
    /// write.
    pub fn example_crossings(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<Crossing>> {
        let guide = self.example_guide(view_id, set_id)?;
        let view = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .ok_or_else(|| Error::NotFound(format!("view {view_id}")))?;
        let Some(shot) = view.container_id else {
            return Ok(Vec::new());
        };
        if !self
            .example_get(view_id, shot)?
            .is_some_and(|e| e.state == ExampleState::Ready)
        {
            return Ok(Vec::new());
        }
        let Some(image) = self.example_drawing(view_id, shot)? else {
            return Ok(Vec::new());
        };
        let drawn = self.published_drawn(view_id, set_id, image.width(), image.height(), None)?;
        let mask = Mask::from_alpha(&image);
        let Some(outline) = mask.bbox() else {
            return Ok(Vec::new());
        };
        let pairs = psm_illustrate::cross::pairs(
            image.width(),
            image.height(),
            &drawn,
            true,
            outline,
            Some(&mask),
        );
        let names = self.lines_on_example(view_id, set_id)?;
        Ok(crossings_of(&pairs, |id| {
            names
                .iter()
                .find(|l| l.line_id == id)
                .map(|l| l.name.clone())
        }))
    }

    /// SV.2, DS8 (MC-DI13): the view's example "As published": on the sheet a piece with the sample
    /// values gets, with the other views' examples deciding its scale as a product's drawings do.
    /// Without a size to draw it at, the example keeps its proportions.
    pub fn example_render(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        highlight: Option<i64>,
    ) -> Result<PathBuf> {
        let guide = self.example_guide(view_id, set_id)?;
        let shot_of = |id: i64| {
            guide
                .views
                .iter()
                .find(|v| v.id == id)
                .and_then(|v| v.container_id)
        };
        let shot = shot_of(view_id).ok_or_else(|| Error::NotFound("view shot".into()))?;
        // An example taken from a piece is that piece's drawing on white.
        let drawing_of = |id: i64, shot: i64| -> Result<Option<image::RgbaImage>> {
            Ok(self.example_drawing(id, shot)?.map(|image| {
                if image.pixels().all(|p| p[3] == 255) {
                    clear_white(&image::DynamicImage::ImageRgba8(image).to_rgb8()).drawing
                } else {
                    image
                }
            }))
        };
        let image =
            drawing_of(view_id, shot)?.ok_or_else(|| Error::NotFound("ready example".into()))?;
        let sheet_of = |view: &ViewPlan, drawing: Option<image::RgbaImage>, highlight| {
            let lines = match drawing {
                Some(_) => self.example_lines(view.view_id, set_id, highlight)?,
                None => Vec::new(),
            };
            Ok::<_, Error>(ScaleView {
                id: view.view_id,
                size_cm: view.size_cm(),
                position: view.position,
                piece: drawing.map(|drawing| ScalePiece {
                    drawing,
                    framing: DrawingFrame::identity(),
                }),
                lines,
            })
        };
        let plan = self.sample_plan(&guide)?;
        let (own, scale) = match plan.view(view_id) {
            None => {
                let alone = ViewPlan {
                    view_id,
                    position: Position::Standing,
                    size: None,
                };
                (sheet_of(&alone, Some(image), highlight)?, 1.0)
            }
            Some((group, view)) => {
                let own = sheet_of(view, Some(image), highlight)?;
                let mut views = vec![own.clone()];
                for other in group.views.iter().filter(|v| v.view_id != view_id) {
                    // Another view's example that cannot be read counts by its size only.
                    let drawing = shot_of(other.view_id)
                        .and_then(|shot| drawing_of(other.view_id, shot).ok().flatten());
                    views.push(sheet_of(other, drawing, None)?);
                }
                let found = find_scale(&views);
                let scale = if found.too_many.contains(&view_id) {
                    group.s0(&[]).map(|(scale, _)| scale)
                } else {
                    found.scale
                };
                (own, scale.unwrap_or(1.0))
            }
        };
        let (sheet, _) =
            draw_view(&own, scale).ok_or_else(|| data("the example has no piece on it"))?;
        self.sheet_to_file(&sheet_png(&sheet))
    }

    /// The lines As published draws, their ends normalised on the example. A line that measures the
    /// whole piece ends on the piece's edges, as it does on a delivered sheet.
    fn example_lines(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        highlight: Option<i64>,
    ) -> Result<Vec<DrawnLine>> {
        let mut lines = self.published_drawn(view_id, set_id, 1, 1, highlight)?;
        for line in &mut lines {
            if line.spec.rule == lines::Rule::Extent
                && let Placement::Placed(ends) = &mut line.placement
            {
                ends.origin = lines::Origin::Rule;
            }
        }
        Ok(lines)
    }

    fn setup_render(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        draft: &LineDraft,
    ) -> Result<(image::RgbaImage, u32, u32, u32)> {
        use psm_illustrate::{
            compose::{ComposeOptions, compose},
            layer::canvas_margin,
            lines::{
                Direction, Ends, LinePlacement as EnginePlacement, LineSpec, NumberSide, Origin,
                Rule, Side,
            },
        };
        let guide = self.example_guide(view_id, set_id)?;
        let shot = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .and_then(|v| v.container_id)
            .ok_or_else(|| Error::NotFound("view shot".into()))?;
        let image = self
            .example_drawing(view_id, shot)?
            .ok_or_else(|| Error::NotFound("ready example".into()))?;
        let (source_width, source_height) = (image.width(), image.height());
        let mut drawn = self.published_drawn(view_id, set_id, source_width, source_height, None)?;
        drawn.push(DrawnLine {
            spec: LineSpec {
                id: format!("setup-draft-{}", draft.id),
                rule: Rule::Extent,
                side: Side::Bottom,
                beside: false,
                moved: false,
                row: 0,
                direction: Direction::Straight,
                flip: false,
                placement: EnginePlacement::Across,
                across_height: 0.5,
                distance: 0.0,
                number_side: Some(NumberSide::Below),
            },
            placement: Placement::Placed(Ends {
                a: (
                    draft.a.x * f64::from(source_width),
                    draft.a.y * f64::from(source_height),
                ),
                b: (
                    draft.b.x * f64::from(source_width),
                    draft.b.y * f64::from(source_height),
                ),
                origin: Origin::Human,
            }),
            label: Some(" ".into()),
            highlight: true,
            group: None,
            total: false,
        });
        let margin = canvas_margin(source_width, source_height, &drawn);
        Ok((
            compose(&image, &drawn, ComposeOptions::default()),
            source_width,
            source_height,
            margin,
        ))
    }
    pub fn example_get(&self, view_id: i64, container_id: i64) -> Result<Option<ViewExample>> {
        self.store
            .research_transaction(|tx| guide::view_example_get(tx.conn(), view_id, container_id))
    }

    /// Resolve the shot through the view's home, then use that template's file layout.
    fn example_photo(&self, view_id: i64, container_id: i64) -> Result<Option<PathBuf>> {
        let guide = match self.example_guide(view_id, None) {
            Ok(guide) => guide,
            Err(Error::NotFound(_)) => return Ok(None),
            Err(error) => return Err(error),
        };
        let Some(template) = self
            .store
            .template_get(&psm_core::mechanisms::template::type_key(&guide.item_type))?
        else {
            return Ok(None);
        };
        let home = self.store.dimension_guide_set_of_view(view_id)?;
        let file = if let Some(set_id) = home {
            let mut rule = None;
            self.store.transaction(&mut |tx| {
                rule = tx
                    .template_rules(template.id)?
                    .into_iter()
                    .find(|r| r.id == set_id);
                Ok(())
            })?;
            rule.and_then(|r| {
                psm_core::mechanisms::template::effective(&template, Some(&r))
                    .containers
                    .into_iter()
                    .find(|c| c.id == container_id)
                    .and_then(|c| c.example_file)
            })
        } else {
            let original = template
                .containers
                .iter()
                .find(|c| c.id == container_id)
                .and_then(|c| c.example_file.clone());
            if original.is_some() {
                original
            } else {
                let mut added = None;
                self.store.transaction(&mut |tx| {
                    added = tx
                        .template_rules(template.id)?
                        .into_iter()
                        .flat_map(|r| r.added)
                        .find(|s| s.id == container_id)
                        .and_then(|s| s.example_file);
                    Ok(())
                })?;
                added
            }
        };
        Ok(file.map(|file| {
            self.data_dir
                .join("templates")
                .join(template.id.to_string())
                .join(file)
        }))
    }

    /// The row only; `GuideExampleChanged` is emitted by the command once the change is over (EX.5).
    fn example_write(&self, row: &ViewExample) -> Result<()> {
        self.store
            .research_transaction(|tx| guide::view_example_set(tx.conn(), row))
    }

    /// Refusals happen before a run. A missing shot photo is an error and writes nothing.
    pub fn example_begin(&self, view_id: i64, container_id: i64) -> Result<ViewExample> {
        if self.example_photo(view_id, container_id)?.is_none() {
            return Err(Error::InvalidValue("the shot has no example photo".into()));
        }
        let reason = if !self.key_set(MODEL_ACCOUNT) {
            Some("no_key")
        } else if self.day_limit_reached(&self.settings())? {
            Some("day_limit")
        } else if self.gateway.offline() {
            Some("offline")
        } else {
            None
        };
        let now = self.clock.now_ms();
        let row = ViewExample {
            view_id,
            container_id,
            state: if reason.is_some() {
                ExampleState::Failed
            } else {
                ExampleState::Generating
            },
            drawing_sha: None,
            source: None,
            reason: reason.map(str::to_owned),
            run_id: None,
            updated_at: now,
        };
        // EX.4 (v4): a refusal before any call is reported, never stored over a ready drawing.
        let keeps_ready = reason.is_some()
            && self
                .example_get(view_id, container_id)?
                .is_some_and(|kept| kept.state == ExampleState::Ready);
        if !keeps_ready {
            self.example_write(&row)?;
        }
        Ok(row)
    }

    fn setup_run(&self) -> Result<i64> {
        let config = ResearchConfig::from_settings(&self.settings(), &ShopFacts::default())
            .with_illustrator(self.illustrator_settings());
        let config = serde_json::to_string(&config).map_err(data)?;
        let now = self.clock.now_ms();
        self.store.research_transaction(|tx| {
            store::insert_run(
                tx.conn(),
                &NewRun {
                    item_id: 0,
                    session_id: 0,
                    trigger: RunTrigger::Setup,
                    state: RunState::Finished,
                    queued_at: now,
                    started_at: Some(now),
                    settings_snapshot: Some(config),
                    form_snapshot: None,
                    input_snapshot: None,
                },
            )
        })
    }

    fn finish_state(
        &self,
        mut row: ViewExample,
        run_id: Option<i64>,
        result: Result<(String, Option<String>)>,
    ) -> Result<ViewExample> {
        row.updated_at = self.clock.now_ms();
        row.run_id = run_id;
        row.source = Some(ExampleSource::Style);
        match result {
            Ok((sha, reason)) => {
                row.state = ExampleState::Ready;
                row.drawing_sha = Some(sha);
                row.reason = reason;
            }
            Err(error) => {
                row.state = ExampleState::Failed;
                row.drawing_sha = None;
                row.reason = Some(reason_text(&error));
            }
        }
        let calls = if let Some(run_id) = run_id {
            self.store.research_transaction(|tx| {
                store::set_run_state(
                    tx.conn(),
                    run_id,
                    RunState::Finished,
                    None,
                    Some(self.clock.now_ms()),
                )?;
                tx.conn()
                    .query_row(
                        "SELECT COUNT(*) FROM research_calls WHERE run_id=?1",
                        [run_id],
                        |r| r.get::<_, i64>(0),
                    )
                    .map_err(data)
            })?
        } else {
            0
        };
        self.example_write(&row)?;
        tracing::info!(target: super::LOG, "view_setup.example view={} shot={} source=style state={} calls={}",
            row.view_id,row.container_id,if row.state == ExampleState::Ready {"ready"} else {"failed"},
            calls);
        Ok(row)
    }

    /// One style call and one drawing check. Findings keep the drawing; no retry is made.
    pub fn example_finish(&self, view_id: i64, container_id: i64) -> Result<ViewExample> {
        let row = self
            .example_get(view_id, container_id)?
            .ok_or_else(|| Error::NotFound("example".into()))?;
        if row.state != ExampleState::Generating {
            return Ok(row);
        }
        let Some(path) = self.example_photo(view_id, container_id)? else {
            return self.finish_state(
                row,
                None,
                Err(Error::InvalidValue("the shot has no example photo".into())),
            );
        };
        let run_id = match self.setup_run() {
            Ok(id) => id,
            Err(error) => return self.finish_state(row, None, Err(error)),
        };
        let result = (|| -> Result<(String, Option<String>)> {
            let image = image::open(path).map_err(data)?.to_luma8();
            let edge = image.width().max(image.height());
            let input = if edge > 1536 {
                let scale = 1536.0 / edge as f64;
                image::imageops::resize(
                    &image,
                    (image.width() as f64 * scale).round() as u32,
                    (image.height() as f64 * scale).round() as u32,
                    FilterType::Lanczos3,
                )
            } else {
                image
            };
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92)
                .write_image(
                    &input,
                    input.width(),
                    input.height(),
                    image::ExtendedColorType::L8,
                )
                .map_err(data)?;
            let photo_sha = self.files.put(&jpeg)?;
            let config = ResearchConfig::from_settings(&self.settings(), &ShopFacts::default())
                .with_illustrator(self.illustrator_settings());
            let illustrator = self.illustrator_settings();
            let style = config.stage(Stage::Style);
            let called = self.gateway.call(
                run_id,
                Stage::Style,
                "style:1",
                CallRequest::ImageEdit(ImageEditRequest {
                    unit_key: "style:1".into(),
                    source: EditSource::File(photo_sha.clone()),
                    examples: illustrator.style.examples.clone(),
                    prompt: style_prompt(&illustrator.style.instruction, None),
                    model: style.model,
                    quality: illustrator.models.style.quality.clone(),
                }),
            )?;
            let reply = match called.outcome {
                GatewayOutcome::Answered(Answer::Image(reply)) => reply,
                other => return Err(Error::InvalidData(style_refusal(other))),
            };
            let rgb = image::load_from_memory(&reply.png).map_err(data)?.to_rgb8();
            let cleared = clear_white(&rgb);
            let sha = GuideFiles::new(&self.data_dir).put_png(&png(&cleared.drawing)?)?;
            let photo = DrawingImage::store(&self.files, &jpeg)?;
            let drawing = DrawingImage::on_white(&self.files, &cleared.drawing, 1024, 88)?;
            let check = config.stage(Stage::Check);
            let checked = self.gateway.call(
                run_id,
                Stage::Check,
                "check:1",
                CallRequest::Model(ModelRequest {
                    stage: Stage::Check,
                    unit_key: "check:1".into(),
                    model: check.model,
                    effort: check.effort,
                    language: config.language,
                    instructions: CHECK_INSTRUCTION.into(),
                    input: json!("Image 1: the photo. Image 2: the drawing."),
                    images: vec![],
                    drawings: vec![photo.sha256().into(), drawing.sha256().into()],
                    listing_images: vec![],
                }),
            )?;
            let reason = match checked.outcome {
                GatewayOutcome::Answered(Answer::Model(reply)) => {
                    serde_json::from_value::<CheckAnswer>(reply.output)
                        .ok()
                        .map(|answer| answer.findings().join("; "))
                        .filter(|reason| !reason.is_empty())
                }
                _ => None,
            };
            Ok((sha, reason))
        })();
        self.finish_state(row, Some(run_id), result)
    }

    pub fn example_sources(
        &self,
        item_type: &str,
        view_id: Option<i64>,
        container_id: i64,
    ) -> Result<Vec<ExampleSourceOption>> {
        let mut out = Vec::new();
        if let Some(view) = view_id {
            let reference: Option<i64> = self.store.research_transaction(|tx| {
                tx.conn().query_row("SELECT r.view_id FROM dimension_guide_references r WHERE r.view_id=?1 AND EXISTS (SELECT 1 FROM dimension_guide_views v WHERE v.id=r.view_id AND v.item_type=?2 AND v.container_id=?3 UNION ALL SELECT 1 FROM dimension_guide_set_views v JOIN template_rules tr ON tr.id=v.set_id JOIN shooting_templates t ON t.id=tr.template_id WHERE v.id=r.view_id AND t.item_type=?2 AND v.container_id=?3)",
                    params![view,item_type,container_id], |r| r.get(0)).optional().map_err(data)
            })?;
            if reference.is_some() {
                out.push(ExampleSourceOption {
                    kind: ExampleSource::Reference,
                    illustration_id: None,
                    sku: None,
                    label: "Use the kept drawing (free)".into(),
                });
            }
        }
        let pieces: Vec<(i64,String)> = self.store.research_transaction(|tx| {
            let mut stmt = tx.conn().prepare("SELECT x.id,x.sku FROM (SELECT i.id, it.sku, i.changed_at, i.session_id, ROW_NUMBER() OVER (PARTITION BY i.session_id ORDER BY i.changed_at DESC,i.id DESC) AS rn FROM (SELECT id FROM dimension_guide_views WHERE container_id=?2 UNION ALL SELECT id FROM dimension_guide_set_views WHERE container_id=?2) v CROSS JOIN illustrations i ON i.view_id=v.id JOIN items it ON it.id=i.item_id JOIN illustration_drawings d ON d.id=i.drawing_id WHERE it.item_type=?1) x WHERE x.rn=1 ORDER BY x.changed_at DESC,x.id DESC LIMIT 3").map_err(data)?;
            stmt.query_map(params![item_type,container_id], |r| Ok((r.get(0)?,r.get(1)?))).map_err(data)?
                .collect::<rusqlite::Result<Vec<_>>>().map_err(data)
        })?;
        out.extend(pieces.into_iter().map(|(id, sku)| ExampleSourceOption {
            kind: ExampleSource::Piece,
            illustration_id: Some(id),
            label: format!("Use the drawing of {sku} (free)"),
            sku: Some(sku),
        }));
        Ok(out)
    }

    pub fn example_use(
        &self,
        view_id: i64,
        container_id: i64,
        source: &ExampleSourceOption,
    ) -> Result<ViewExample> {
        let item_type = self.example_guide(view_id, None)?.item_type;
        let allowed = self.example_sources(&item_type, Some(view_id), container_id)?;
        if !allowed.iter().any(|candidate| {
            candidate.kind == source.kind && candidate.illustration_id == source.illustration_id
        }) {
            return Err(Error::NotFound("example source".into()));
        }
        let bytes = match source.kind {
            ExampleSource::Style => return Err(Error::InvalidValue("choose a drawing".into())),
            ExampleSource::Reference => {
                let sha: String = self.store.research_transaction(|tx| {
                    tx.conn()
                        .query_row(
                            "SELECT drawing_sha FROM dimension_guide_references WHERE view_id=?1",
                            [view_id],
                            |r| r.get(0),
                        )
                        .map_err(data)
                })?;
                let image = image::open(GuideFiles::new(&self.data_dir).path(&sha))
                    .map_err(data)?
                    .to_rgba8();
                png(&image)?
            }
            ExampleSource::Piece => {
                let id = source
                    .illustration_id
                    .ok_or_else(|| Error::NotFound("illustration".into()))?;
                let sha: String = self.store.research_transaction(|tx| tx.conn().query_row(
                    "SELECT d.drawing_sha FROM illustrations i JOIN illustration_drawings d ON d.id=i.drawing_id WHERE i.id=?1",[id],|r|r.get(0)).map_err(data))?;
                std::fs::read(IllustrationFiles::new(&self.data_dir).png_path(&sha))
                    .map_err(data)?
            }
        };
        let sha = GuideFiles::new(&self.data_dir).put_png(&bytes)?;
        let row = ViewExample {
            view_id,
            container_id,
            state: ExampleState::Ready,
            drawing_sha: Some(sha),
            source: Some(source.kind),
            reason: None,
            run_id: None,
            updated_at: self.clock.now_ms(),
        };
        self.example_write(&row)?;
        tracing::info!(target: super::LOG, "view_setup.example view={} shot={} source={} state=ready calls=0",
            view_id,container_id,if source.kind==ExampleSource::Piece {"piece"} else {"reference"});
        Ok(row)
    }
}

impl ResearchService {
    pub fn assistant_status(&self) -> Result<AssistantStatus> {
        let reason = if !self.key_set(MODEL_ACCOUNT) {
            Some("no_key")
        } else if self.day_limit_reached(&self.settings())? {
            Some("day_limit")
        } else if self.gateway.offline() {
            Some("offline")
        } else {
            None
        };
        Ok(AssistantStatus {
            available: reason.is_none(),
            reason: reason.map(str::to_owned),
        })
    }

    pub fn setup_begin(&self, draft_id: i64) -> Result<LineDraft> {
        let mut draft = self
            .store
            .guide_draft_get(draft_id)?
            .ok_or_else(|| Error::NotFound("draft".into()))?;
        if draft.state == DraftState::Thinking {
            return Err(Error::InvalidValue(
                "this line is not waiting for the assistant".into(),
            ));
        }
        let status = self.assistant_status()?;
        if !status.available {
            draft.state = DraftState::Unplaced;
            draft.reason = status.reason;
        } else {
            draft.state = DraftState::Thinking;
            draft.reason = None;
        }
        self.store.guide_draft_put(&draft)
    }

    fn setup_failed(&self, mut draft: LineDraft, reason: String) -> Result<LineDraft> {
        draft.state = DraftState::Unplaced;
        draft.reason = Some(reason);
        let draft = self.store.guide_draft_put(&draft)?;
        self.events.emit(AppEvent::GuideDraftsChanged {
            view_id: draft.view_id,
        });
        Ok(draft)
    }

    pub fn setup_finish(&self, draft_id: i64) -> Result<LineDraft> {
        let result = self.setup_finish_inner(draft_id);
        if let Err(error) = &result
            && let Some(draft) = self.store.guide_draft_get(draft_id)?
            && draft.state == DraftState::Thinking
        {
            return self.setup_failed(draft, reason_text(error));
        }
        result
    }

    fn setup_finish_inner(&self, draft_id: i64) -> Result<LineDraft> {
        let draft = self
            .store
            .guide_draft_get(draft_id)?
            .ok_or_else(|| Error::NotFound("draft".into()))?;
        if draft.state != DraftState::Thinking {
            return Err(Error::InvalidValue(
                "this line is not waiting for the assistant".into(),
            ));
        }
        let run_id = self.setup_run()?;
        let result = (|| -> Result<LineDraft> {
            let guide = self.example_guide(draft.view_id, draft.set_id)?;
            let service = psm_core::services::dimension_guide::DimensionGuideService::new(
                self.store.as_ref(),
            );
            let eligible = service.fields()?;
            let outline = self
                .example_view_mask(draft.view_id, draft.set_id)?
                .map(|mask| outline_of(&mask))
                .ok_or_else(|| Error::NotFound("ready example".into()))?;
            let samples = self.sample_values(&guide.item_type)?;
            let measurements = guide.dimensions.iter().map(|d| {
                let field = eligible.iter().find(|f| f.key == d.attribute_key);
                json!({"key":d.attribute_key,"name":d.label.as_ref().unwrap_or(&field.map(|f| f.label.clone()).unwrap_or_default()),
                    "hint":d.hint,"list":field.is_some_and(|f| f.core_type == psm_core::domain::attribute::CoreType::DecimalList),
                    "sample":samples.get(&d.attribute_key).and_then(|v| v.get("value")).and_then(|v| v.as_str()).or_else(|| samples.get(&d.attribute_key).and_then(|v| v.as_str()))})
            }).collect::<Vec<_>>();
            let lines = self
                .lines_on_example(draft.view_id, draft.set_id)?
                .into_iter()
                .map(|l| {
                    let name = guide
                        .dimensions
                        .iter()
                        .find(|d| d.id == l.dimension_id)
                        .and_then(|d| {
                            d.label.clone().or_else(|| {
                                eligible
                                    .iter()
                                    .find(|f| f.key == d.attribute_key)
                                    .map(|f| f.label.clone())
                            })
                        })
                        .unwrap_or(l.name);
                    json!({"name":name,"a_words":l.ends.as_ref().and_then(|e| e.a.words.clone()),
                    "b_words":l.ends.as_ref().and_then(|e| e.b.words.clone())})
                })
                .collect::<Vec<_>>();
            let shop_fields = eligible
                .iter()
                .filter(|f| !guide.dimensions.iter().any(|d| d.attribute_key == f.key))
                .map(|f| json!({"key":f.key,"name":f.label}))
                .collect::<Vec<_>>();
            let (image, source_width, source_height, margin) =
                self.setup_render(draft.view_id, draft.set_id, &draft)?;
            let (frame_width, frame_height) = (image.width(), image.height());
            let scale = f64::from(frame_width)
                / f64::from(source_width.saturating_add(margin.saturating_mul(2)));
            let scale_y = f64::from(frame_height)
                / f64::from(source_height.saturating_add(margin.saturating_mul(2)));
            let in_frame = |e: &SetupEnd| SetupEnd {
                x: (f64::from(margin) + e.x * f64::from(source_width)) * scale
                    / f64::from(frame_width),
                y: (f64::from(margin) + e.y * f64::from(source_height)) * scale_y
                    / f64::from(frame_height),
                words: e.words.clone(),
            };
            let input = json!({"type":guide.item_type,"measurements":measurements,"lines":lines,
                "drawn":{"a":in_frame(&draft.a),"b":in_frame(&draft.b)},
                "history":draft.history,"shop_fields":shop_fields});
            let drawing = DrawingImage::on_white(&self.files, &image, 1024, 88)?;
            let config = ResearchConfig::from_settings(&self.settings(), &ShopFacts::default())
                .with_illustrator(self.illustrator_settings());
            let model = config.stage(Stage::Setup);
            let unit = format!("setup:{}:{}", draft_id, turn_number(&draft));
            let called = self.gateway.call(
                run_id,
                Stage::Setup,
                &unit,
                CallRequest::Model(ModelRequest {
                    stage: Stage::Setup,
                    unit_key: unit.clone(),
                    model: model.model,
                    effort: model.effort,
                    language: config.language,
                    instructions: SETUP_INSTRUCTION.into(),
                    input,
                    images: vec![],
                    drawings: vec![drawing.sha256().into()],
                    listing_images: vec![],
                }),
            )?;
            let answer = match called.outcome {
                GatewayOutcome::Answered(Answer::Model(reply)) => {
                    serde_json::from_value::<SetupAnswer>(reply.output).ok()
                }
                other => return Err(data(style_refusal(other))),
            }
            .map(|mut answer| {
                let to_outline = |e: &mut SetupEnd| {
                    e.x = (e.x * f64::from(frame_width) / scale - f64::from(margin))
                        / f64::from(source_width);
                    e.y = (e.y * f64::from(frame_height) / scale_y - f64::from(margin))
                        / f64::from(source_height);
                };
                to_outline(&mut answer.ends.a);
                to_outline(&mut answer.ends.b);
                answer
            });
            accept_answer(
                &draft,
                answer.ok_or_else(|| data("The assistant's answer could not be used"))?,
                &guide,
                &eligible,
                &outline,
                self.clock.now_ms(),
            )
            .ok_or_else(|| data("The assistant's answer could not be used"))
        })();
        let result = match result {
            Ok(next) => {
                let next = self.store.guide_draft_put(&next)?;
                self.events.emit(AppEvent::GuideDraftsChanged {
                    view_id: next.view_id,
                });
                next
            }
            Err(error) => self.setup_failed(draft, reason_text(&error))?,
        };
        let mut sent = 0;
        self.store.research_transaction(|tx| {
            sent = store::calls(tx.conn(), Some(run_id))?
                .iter()
                .filter(|call| call.state != "not_sent")
                .count();
            store::set_run_state(
                tx.conn(),
                run_id,
                RunState::Finished,
                None,
                Some(self.clock.now_ms()),
            )
        })?;
        tracing::info!(target: super::LOG, "{}", asked_line(&result, sent));
        Ok(result)
    }

    pub fn setup_answer_begin(&self, draft_id: i64, answer: SetupUserAnswer) -> Result<LineDraft> {
        let mut draft = self
            .store
            .guide_draft_get(draft_id)?
            .ok_or_else(|| Error::NotFound("draft".into()))?;
        if draft.state == DraftState::Thinking {
            return Err(Error::InvalidValue(
                "this line is not waiting for the assistant".into(),
            ));
        }
        let text = match (answer.choice, answer.text) {
            (Some(choice), None)
                if draft
                    .question
                    .as_ref()
                    .is_some_and(|q| q.choices.contains(&choice)) =>
            {
                choice
            }
            (None, Some(text)) if !text.trim().is_empty() => text,
            _ => {
                return Err(Error::InvalidValue(
                    "answer with one choice or free text".into(),
                ));
            }
        };
        if let Some(key) = &draft.add_field {
            let eligible = psm_core::services::dimension_guide::DimensionGuideService::new(
                self.store.as_ref(),
            )
            .fields()?;
            if let Some(field) = eligible.iter().find(|f| &f.key == key)
                && text == format!("Add {}", field.label)
            {
                let service = psm_core::services::dimension_guide::DimensionGuideService::new(
                    self.store.as_ref(),
                );
                let guide = self.example_guide(draft.view_id, draft.set_id)?;
                let updated = if let Some(set_id) = draft.set_id {
                    service.set_dimension_add(set_id, key)?.guide
                } else {
                    service.dimension_add(&guide.item_type, key)?
                };
                draft.dimension_id = updated
                    .dimensions
                    .iter()
                    .find(|d| d.attribute_key == *key)
                    .map(|d| d.id);
                draft.add_field = None;
            }
        }
        draft.history.push(DraftTurn {
            kind: DraftTurnKind::Answer,
            text,
            at: self.clock.now_ms(),
        });
        self.store.guide_draft_put(&draft)?;
        self.setup_begin(draft_id)
    }

    pub fn setup_answer(&self, draft_id: i64, answer: SetupUserAnswer) -> Result<LineDraft> {
        let began = self.setup_answer_begin(draft_id, answer)?;
        if began.state == DraftState::Thinking {
            self.setup_finish(draft_id)
        } else {
            Ok(began)
        }
    }

    pub fn setup_by_hand(&self, draft_id: i64) -> Result<LineDraft> {
        let mut draft = self
            .store
            .guide_draft_get(draft_id)?
            .ok_or_else(|| Error::NotFound("draft".into()))?;
        // SC.6: a turn in flight would write its answer over the owner's choice; by hand waits for it.
        if draft.state == DraftState::Thinking {
            return Err(Error::InvalidValue(
                "this line is not waiting for the assistant".into(),
            ));
        }
        draft.state = DraftState::Unplaced;
        draft.question = None;
        draft.reason = None;
        draft.history.push(DraftTurn {
            kind: DraftTurnKind::ByHand,
            text: String::new(),
            at: self.clock.now_ms(),
        });
        let draft = self.store.guide_draft_put(&draft)?;
        self.events.emit(AppEvent::GuideDraftsChanged {
            view_id: draft.view_id,
        });
        Ok(draft)
    }

    pub fn setup_fix_begin(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        illustration_id: i64,
        at: SetupEnd,
    ) -> Result<LineDraft> {
        let guide = self.example_guide(view_id, set_id)?;
        let line = guide
            .lines
            .iter()
            .find(|l| l.view_id == view_id && l.dimension_id == dimension_id)
            .ok_or_else(|| Error::NotFound("line".into()))?;
        let sku: String = self.store.research_transaction(|tx| {
            tx.conn().query_row(
            "SELECT it.sku FROM illustrations i JOIN items it ON it.id=i.item_id WHERE i.id=?1",
            [illustration_id], |r| r.get(0)).map_err(data)
        })?;
        let ends = line
            .spec
            .ends
            .clone()
            .ok_or_else(|| Error::NotFound("line ends".into()))?;
        let kind = if matches!(line.spec.rule, LineRule::Parts { .. }) {
            DraftKind::Repeat
        } else if !line.spec.sum_of.is_empty() {
            DraftKind::Sum
        } else {
            DraftKind::Single
        };
        let service =
            psm_core::services::dimension_guide::DimensionGuideService::new(self.store.as_ref());
        let mut draft = service.draft_add(psm_core::domain::dimension_guide::NewDraft {
            view_id,
            set_id,
            line_id: Some(line.id),
            dimension_id: Some(dimension_id),
            sum_of: line.spec.sum_of.clone(),
            kind,
            placement: line.spec.placement(),
            side: line.spec.side,
            beside: line.spec.beside,
            a: ends.a,
            b: ends.b,
            part: match &line.spec.rule {
                LineRule::Parts { part, .. } => Some(part.clone()),
                _ => None,
            },
        })?;
        draft.history.push(DraftTurn {
            kind: DraftTurnKind::LandedWrong,
            text: format!("landed wrong at ({}, {}) on {}", at.x, at.y, sku),
            at: self.clock.now_ms(),
        });
        self.store.guide_draft_put(&draft)?;
        self.setup_begin(draft.id)
    }

    pub fn setup_fix(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        illustration_id: i64,
        at: SetupEnd,
    ) -> Result<LineDraft> {
        let draft = self.setup_fix_begin(view_id, set_id, dimension_id, illustration_id, at)?;
        if draft.state == DraftState::Thinking {
            self.setup_finish(draft.id)
        } else {
            Ok(draft)
        }
    }
}

/// A recent piece whose drawing can be used to try this view's lines (TO.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TryCandidate {
    pub illustration_id: i64,
    pub session_id: i64,
    pub sku: String,
    pub name: String,
    pub drawing: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TryLine {
    pub line_id: i64,
    pub name: String,
    pub a: Option<SetupEnd>,
    pub b: Option<SetupEnd>,
    pub found: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TryResult {
    pub illustration_id: i64,
    pub path: PathBuf,
    pub lines: Vec<TryLine>,
    /// XG8 (b) (CR40): the lines that cross on this piece's drawing.
    pub crossings: Vec<Crossing>,
}

/// XG8 (CR40): two of a view's lines that cross on a drawing, the one whose guide lines are cut
/// more often first, with the side that would shorten them (book `08D` §24 rule 3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Crossing {
    pub first: i64,
    pub second: i64,
    pub first_name: String,
    pub second_name: String,
    pub side: Option<psm_illustrate::lines::Side>,
}

/// XG8 (b)–(c): engine pairs as `Crossing`s, named by `name` (a pair with an id that is not a
/// line id is left out).
fn crossings_of(
    pairs: &[psm_illustrate::cross::LinePair],
    name: impl Fn(i64) -> Option<String>,
) -> Vec<Crossing> {
    pairs
        .iter()
        .filter_map(|pair| {
            let first = pair.first.parse::<i64>().ok()?;
            let second = pair.second.parse::<i64>().ok()?;
            Some(Crossing {
                first,
                second,
                first_name: name(first)?,
                second_name: name(second)?,
                side: pair.side,
            })
        })
        .collect()
}

impl ResearchService {
    pub fn try_candidates(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<TryCandidate>> {
        let guide = self.example_guide(view_id, set_id)?;
        if !guide.views.iter().any(|v| v.id == view_id) {
            return Err(Error::NotFound("view".into()));
        }
        let rows = self.store.research_transaction(|tx| {
            let mut stmt=tx.conn().prepare("SELECT il.id,il.session_id,it.sku,it.title,d.drawing_sha FROM illustrations il JOIN items it ON it.id=il.item_id JOIN illustration_drawings d ON d.id=il.drawing_id WHERE il.view_id=?1 AND it.item_type=?2 ORDER BY il.changed_at DESC,il.id DESC").map_err(data)?;
            stmt.query_map(params![view_id,guide.item_type],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?))).map_err(data)?
                .collect::<rusqlite::Result<Vec<_>>>().map_err(data)
        })?;
        Ok(rows
            .into_iter()
            .filter_map(|(illustration_id, session_id, sku, name, sha)| {
                let drawing = IllustrationFiles::new(&self.data_dir).png_path(&sha);
                drawing.is_file().then_some(TryCandidate {
                    illustration_id,
                    session_id,
                    sku,
                    name,
                    drawing,
                })
            })
            .take(12)
            .collect())
    }

    /// Try the view's current lines on existing drawings. The only persisted records are a setup run and its calls;
    /// the WebP goes to the render cache, as an on-demand render does (TO.2).
    pub fn try_on(&self, view_id: i64, set_id: Option<i64>, ids: &[i64]) -> Result<Vec<TryResult>> {
        if let Some(reason) = self.assistant_status()?.reason {
            return Err(Error::InvalidValue(reason));
        }
        let guide = self.example_guide(view_id, set_id)?;
        let view = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .ok_or_else(|| Error::NotFound("view".into()))?
            .clone();
        let candidates = self.try_candidates(view_id, set_id)?;
        let lines = place::view_lines(&guide, view_id);
        // A line is named as the example call and the piece's card name it: the measurement's
        // label, else its field's label, else the key (a sum by its members).
        let labels = self.field_labels()?;
        let keys = lines
            .iter()
            .flat_map(|l| place::line_keys(&guide, l))
            .collect::<Vec<_>>();
        let selected = ids
            .iter()
            .map(|id| {
                candidates
                    .iter()
                    .find(|c| c.illustration_id == *id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound(format!("illustration {id}")))
            })
            .collect::<Result<Vec<_>>>()?;
        let mut run_id = None;
        let mut calls = 0;
        let mut results = Vec::new();
        for candidate in selected {
            let (row, drawing, values, lengths) = self.store.research_transaction(|tx| {
                let conn = tx.conn();
                let row = store::illustration(conn, candidate.illustration_id)?
                    .ok_or_else(|| Error::NotFound("illustration".into()))?;
                let drawing = store::drawing(
                    conn,
                    row.drawing_id
                        .ok_or_else(|| Error::NotFound("drawing".into()))?,
                )?
                .ok_or_else(|| Error::NotFound("drawing".into()))?;
                let values = place::values_now(tx, row.item_id, &keys)?;
                let lengths = place::unit_lengths(tx, &keys)?;
                Ok((row, drawing, values, lengths))
            })?;
            let cleared = place::cleared_drawing(&candidate.drawing)?;
            let examples = example::lines_for(
                self,
                &guide,
                std::slice::from_ref(&view),
                &[],
                drawing.source_photo_id,
            )?;
            let mut spots = SpotMap::new();
            if !examples.is_empty() {
                let id = match run_id {
                    Some(id) => id,
                    None => {
                        let id = self.setup_run()?;
                        run_id = Some(id);
                        id
                    }
                };
                let first =
                    DrawingImage::on_white(&self.files, &example::annotated(&examples)?, 1024, 88)?;
                let second = DrawingImage::on_white(&self.files, &cleared.drawing, 1024, 88)?;
                let config = ResearchConfig::from_settings(&self.settings(), &ShopFacts::default())
                    .with_illustrator(self.illustrator_settings());
                let model = config.stage(Stage::Example);
                let unit = format!("example:{}", candidate.illustration_id);
                let called = self.gateway.call(
                    id,
                    Stage::Example,
                    &unit,
                    CallRequest::Model(ModelRequest {
                        stage: Stage::Example,
                        unit_key: unit.clone(),
                        model: model.model,
                        effort: model.effort,
                        language: config.language,
                        instructions: example::EXAMPLE_INSTRUCTION.into(),
                        input: json!(example::input_text(&examples)),
                        images: vec![],
                        drawings: vec![first.sha256().into(), second.sha256().into()],
                        listing_images: vec![],
                    }),
                )?;
                calls += 1;
                if let GatewayOutcome::Answered(Answer::Model(reply)) = called.outcome {
                    let answers: Vec<example::Answer> =
                        serde_json::from_value(reply.output["lines"].clone()).unwrap_or_default();
                    spots = example::accept(&cleared.silhouette, &examples, &answers);
                }
            }
            let placed = place::place_lines(
                &cleared.silhouette,
                &guide,
                &lines,
                &spots,
                &Default::default(),
                &Default::default(),
                &values,
            );
            let stored = place::geometry_json(&placed);
            let geometry: serde_json::Value = serde_json::from_str(&stored).map_err(data)?;
            let line_results: Vec<TryLine> = lines
                .iter()
                .map(|line| {
                    let entry = &geometry[line.id.to_string()];
                    let point = |key: &str| -> Option<SetupEnd> {
                        Some(SetupEnd {
                            x: entry[key][0].as_f64()? / f64::from(cleared.drawing.width()),
                            y: entry[key][1].as_f64()? / f64::from(cleared.drawing.height()),
                            words: None,
                        })
                    };
                    let a = point("a");
                    let b = point("b");
                    let name = place::line_name(&guide, line, &labels);
                    let name = if name.is_empty() {
                        line.id.to_string()
                    } else {
                        name
                    };
                    TryLine {
                        line_id: line.id,
                        name,
                        a: a.clone(),
                        b: b.clone(),
                        found: a.is_some() && b.is_some(),
                    }
                })
                .collect();
            // DS8: the piece's sheet with these lines, as it would be delivered.
            let input = self.sheet_input_with(&guide, row.session_id, row.item_id)?;
            let own = OwnLines {
                lines: lines.clone(),
                geometry: stored,
            };
            let path =
                self.sheet_to_file(&self.sheet_image(&input, row.id, Some(own), None, true)?)?;
            let pairs =
                place::view_crossings(&guide, &lines, &cleared.drawing, &placed, &values, &lengths);
            let crossings = crossings_of(&pairs, |id| {
                line_results
                    .iter()
                    .find(|l| l.line_id == id)
                    .map(|l| l.name.clone())
            });
            results.push(TryResult {
                illustration_id: row.id,
                path,
                lines: line_results,
                crossings,
            });
        }
        tracing::info!(target:super::LOG,"view_setup.tried view={view_id} drawings={} calls={calls}",results.len());
        Ok(results)
    }
}
