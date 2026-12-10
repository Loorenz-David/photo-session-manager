//! The Views page's example drawing. A paid make is split at the command boundary:
//! begin records `generating`, while finish runs on a worker and records its result.
use std::path::PathBuf;

use super::place;
use image::{ImageEncoder, imageops::FilterType};
use psm_core::domain::dimension_guide::{
    DimensionGuide, GapPick, GuideLineSpec, LinePlacement, LineRule, LineSide, SetupEnd, SetupEnds,
};
use psm_core::ports::store::Store;
use psm_core::{
    Error, Result,
    domain::dimension_guide::{ExampleSource, ExampleState, ViewExample},
};
use psm_illustrate::{
    clear::clear_white,
    ports::{CHECK_INSTRUCTION, CheckAnswer, style_prompt},
};
use psm_illustrate::{
    lines::{self, Placement},
    mask::Mask,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExampleLine {
    pub line_id: i64,
    pub dimension_id: i64,
    pub name: String,
    pub rule: LineRule,
    pub kind: String,
    pub ends: Option<SetupEnds>,
    pub origin: String,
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
        let item_type = self
            .store
            .dimension_guide_owner(
                psm_core::domain::dimension_guide::GuideEntity::View,
                view_id,
            )?
            .ok_or_else(|| Error::NotFound(format!("view {view_id}")))?;
        if let Some(set_id) = set_id {
            Ok(
                psm_core::services::dimension_guide::DimensionGuideService::new(
                    self.store.as_ref(),
                )
                .set_get(&item_type, set_id)?
                .guide,
            )
        } else {
            self.store.dimension_guide_get(&item_type)
        }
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
                let spec = place::line_spec(line);
                match lines::place(mask, &spec, &SpotMap::new(), None) {
                    Placement::Placed(ends)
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
            let name = if line.spec.is_sum() {
                place::sum_name(&guide, line, &Default::default())
            } else {
                place::dimension_name(&guide, line.dimension_id, &Default::default())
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
        self.store.research_transaction(|tx| {
            let mut values=std::collections::BTreeMap::new();
            for dimension in &guide.dimensions {
                let mut stmt=tx.conn().prepare("SELECT DISTINCT s.item_id FROM sessions s JOIN items i ON i.id=s.item_id JOIN attribute_values v ON v.item_id=i.id AND v.key=?2 WHERE i.item_type=?1 AND v.valid=1 AND (v.ai_status IS NULL OR v.ai_status<>'cleared') ORDER BY s.created_at DESC,s.id DESC").map_err(data)?;
                let ids=stmt.query_map(params![item_type,dimension.attribute_key],|r|r.get::<_,i64>(0)).map_err(data)?
                    .collect::<rusqlite::Result<Vec<_>>>().map_err(data)?;
                for id in ids {
                    if let Some(value)=place::values_now(tx,id,std::slice::from_ref(&dimension.attribute_key))?.remove(&dimension.attribute_key) {
                        values.insert(dimension.attribute_key.clone(),value);break;
                    }
                }
            }
            Ok(values)
        })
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

    pub fn example_render(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        highlight: Option<i64>,
    ) -> Result<PathBuf> {
        use psm_illustrate::{
            compose::{ComposeOptions, compose},
            layer::DrawnLine,
            lines::{Ends, Origin},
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
        let mut drawn = Vec::new();
        for (line, example, labels) in self.published(view_id, set_id)? {
            let Some(norm) = example.ends else { continue };
            for label in labels {
                let spec = place::line_spec(&line);
                drawn.push(DrawnLine {
                    spec,
                    placement: Placement::Placed(Ends {
                        a: (
                            norm.a.x * image.width() as f64,
                            norm.a.y * image.height() as f64,
                        ),
                        b: (
                            norm.b.x * image.width() as f64,
                            norm.b.y * image.height() as f64,
                        ),
                        // A line placed by its rule is drawn as a piece draws it (a legacy
                        // Across gap at its across height); drawn or kept ends stay where they are.
                        origin: if example.origin == "rule" {
                            Origin::Rule
                        } else {
                            Origin::Human
                        },
                    }),
                    label: Some(label),
                    highlight: highlight == Some(line.id),
                    group: if matches!(line.spec.rule, LineRule::Parts { .. }) {
                        Some(line.id.to_string())
                    } else {
                        None
                    },
                    total: false,
                });
            }
        }
        let rendered = compose(&image, &drawn, ComposeOptions::default());
        let bytes = png(&rendered)?;
        let sha = crate::files::sha256_hex(&bytes);
        let folder = self.data_dir.join("illustrations").join("render");
        std::fs::create_dir_all(&folder).map_err(data)?;
        let path = folder.join(format!("{sha}.png"));
        if !path.exists() {
            std::fs::write(&path, bytes).map_err(data)?;
        }
        Ok(path)
    }
    pub fn example_get(&self, view_id: i64, container_id: i64) -> Result<Option<ViewExample>> {
        self.store
            .research_transaction(|tx| guide::view_example_get(tx.conn(), view_id, container_id))
    }

    /// The Original shot's example file. Set-owned shots use the same container id and file
    /// storage, so this path remains stable for a view's chosen source.
    fn example_photo(&self, view_id: i64, container_id: i64) -> Result<Option<PathBuf>> {
        let row: Option<(i64, Option<String>)> = self.store.research_transaction(|tx| {
            tx.conn().query_row("SELECT t.id,c.example_file FROM dimension_guide_views v JOIN shooting_templates t ON t.item_type=v.item_type JOIN template_containers c ON c.template_id=t.id AND c.id=?2 WHERE v.id=?1",
                params![view_id,container_id], |r| Ok((r.get(0)?,r.get(1)?))).optional().map_err(data)
        })?;
        Ok(row.and_then(|(template, file)| {
            file.map(|file| {
                self.data_dir
                    .join("templates")
                    .join(template.to_string())
                    .join(file)
            })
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
                tx.conn().query_row("SELECT r.view_id FROM dimension_guide_references r JOIN dimension_guide_views v ON v.id=r.view_id WHERE r.view_id=?1 AND v.item_type=?2 AND v.container_id=?3",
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
            let mut stmt = tx.conn().prepare("SELECT x.id,x.sku FROM (SELECT i.id, it.sku, i.changed_at, i.session_id, ROW_NUMBER() OVER (PARTITION BY i.session_id ORDER BY i.changed_at DESC,i.id DESC) AS rn FROM dimension_guide_views v CROSS JOIN illustrations i ON i.view_id=v.id JOIN items it ON it.id=i.item_id JOIN illustration_drawings d ON d.id=i.drawing_id WHERE it.item_type=?1 AND v.container_id=?2) x WHERE x.rn=1 ORDER BY x.changed_at DESC,x.id DESC LIMIT 3").map_err(data)?;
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
        let item_type: String = self.store.research_transaction(|tx| {
            tx.conn()
                .query_row(
                    "SELECT item_type FROM dimension_guide_views WHERE id=?1",
                    [view_id],
                    |r| r.get(0),
                )
                .map_err(data)
        })?;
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
