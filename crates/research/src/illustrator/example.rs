//! Transfer the owner's lines from a ready example drawing to a new drawing (08E MC-VA3).

use std::{collections::BTreeMap, path::PathBuf};

use image::{Rgba, RgbaImage};
use psm_core::services::dimension_guide::DimensionGuideService;
use psm_core::{
    Result,
    domain::dimension_guide::{DimensionGuide, GuideLine, GuideView, LineRule, SetupEnds},
    domain::illustration::Illustration,
};
use psm_illustrate::{
    compose::{ComposeOptions, compose},
    layer::DrawnLine,
    lines::{Ends, Origin, Placement},
    mask::Mask,
    spots::{SpotAnswer, SpotMap, accept as accept_spots},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use super::place;
use crate::service::ResearchService;

/// The instruction used by the recorded transfer test, verbatim.
pub const EXAMPLE_INSTRUCTION: &str = "The first image is an EXAMPLE furniture line drawing on which the owner drew dimension lines. The second image is a NEW line drawing of a different piece of the same kind. For each named dimension line of the example, find what it measures on the new drawing and give its two measured ends on the new drawing's outline, as x, y in normalised coordinates of the second image (0,0 top-left, 1,1 bottom-right). Give the points the measurement is taken between (on the piece itself, e.g. the outer edges of the top, the inner edges of two legs, the floor under a leg), not where the example's line is drawn off to the side. found=false (zeros) if the new piece has no such measurement or you are unsure.";

pub fn example_schema() -> Json {
    let point = json!({"type":"object","additionalProperties":false,"required":["x","y"],"properties":{"x":{"type":"number"},"y":{"type":"number"}}});
    json!({"type":"object","additionalProperties":false,"required":["lines"],"properties":{"lines":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","found","a","b"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"a":point,"b":point}}}}})
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Answer {
    pub name: String,
    pub found: bool,
    pub a: Point,
    pub b: Point,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone)]
pub struct Line {
    pub line: GuideLine,
    pub name: String,
    pub a_words: String,
    pub b_words: String,
    pub ends: SetupEnds,
    pub drawing: PathBuf,
}

pub fn lines_for(
    svc: &ResearchService,
    guide: &DimensionGuide,
    views: &[GuideView],
    rows: &[Illustration],
    photo_id: i64,
) -> Result<Vec<Line>> {
    let mut out = Vec::new();
    let fields = DimensionGuideService::new(svc.store.as_ref()).fields()?;
    for view in views {
        let Some(container) = view.container_id else {
            continue;
        };
        let Some(drawing) = svc.example_path(view.id, container)? else {
            continue;
        };
        let human = rows
            .iter()
            .find(|r| r.view_id == view.id && r.source_photo_id == Some(photo_id))
            .map(|r| place::human_points(&r.human_points))
            .unwrap_or_default();
        for line in place::view_lines(guide, view.id) {
            if !matches!(line.spec.rule, LineRule::Example)
                || human.contains_key(&line.id.to_string())
            {
                continue;
            }
            let Some(ends) = line.spec.ends.clone() else {
                continue;
            };
            let name = guide
                .dimensions
                .iter()
                .find(|d| d.id == line.dimension_id)
                .map(|d| {
                    d.label
                        .clone()
                        .or_else(|| {
                            fields
                                .iter()
                                .find(|f| f.key == d.attribute_key)
                                .map(|f| f.label.clone())
                        })
                        .unwrap_or_else(|| d.attribute_key.clone())
                })
                .unwrap_or_else(|| line.id.to_string());
            out.push(Line {
                line,
                name,
                a_words: ends.a.words.clone().unwrap_or_default(),
                b_words: ends.b.words.clone().unwrap_or_default(),
                ends,
                drawing: drawing.clone(),
            });
        }
    }
    Ok(out)
}

pub fn input_text(lines: &[Line]) -> String {
    format!(
        "Example lines: {}",
        lines
            .iter()
            .map(|l| format!("{}: {} to {}", l.name, l.a_words, l.b_words))
            .collect::<Vec<_>>()
            .join("; ")
    )
}

/// The first model image contains only the requested example lines, with their names in place of values.
pub fn annotated(lines: &[Line]) -> Result<RgbaImage> {
    let mut groups: BTreeMap<PathBuf, Vec<&Line>> = BTreeMap::new();
    for line in lines {
        groups.entry(line.drawing.clone()).or_default().push(line);
    }
    let mut panels = Vec::new();
    for (path, group) in groups {
        let image = image::open(path)
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?
            .to_rgba8();
        let drawn = group
            .iter()
            .map(|l| DrawnLine {
                spec: place::line_spec(&l.line),
                placement: Placement::Placed(Ends {
                    a: (
                        l.ends.a.x * f64::from(image.width()),
                        l.ends.a.y * f64::from(image.height()),
                    ),
                    b: (
                        l.ends.b.x * f64::from(image.width()),
                        l.ends.b.y * f64::from(image.height()),
                    ),
                    origin: Origin::Human,
                }),
                label: Some(l.name.clone()),
                highlight: false,
                group: None,
                total: false,
            })
            .collect::<Vec<_>>();
        panels.push(compose(&image, &drawn, ComposeOptions::default()));
    }
    let width = panels.iter().map(RgbaImage::width).max().unwrap_or(1);
    let height = panels.iter().map(RgbaImage::height).sum::<u32>().max(1);
    let mut joined = RgbaImage::from_pixel(width, height, Rgba([255; 4]));
    let mut y = 0;
    for panel in panels {
        image::imageops::overlay(&mut joined, &panel, 0, i64::from(y));
        y += panel.height();
    }
    Ok(joined)
}

/// Both reported ends must pass the same silhouette tolerance as the legacy spots call.
pub fn accept(mask: &Mask, lines: &[Line], answers: &[Answer]) -> SpotMap {
    let mut out = SpotMap::new();
    for line in lines {
        let Some(answer) = answers.iter().find(|a| a.name == line.name && a.found) else {
            continue;
        };
        let found = accept_spots(
            mask,
            &[
                SpotAnswer {
                    name: "a".into(),
                    found: true,
                    x: answer.a.x,
                    y: answer.a.y,
                },
                SpotAnswer {
                    name: "b".into(),
                    found: true,
                    x: answer.b.x,
                    y: answer.b.y,
                },
            ],
        );
        if let (Some(a), Some(b)) = (found.get("a"), found.get("b")) {
            out.insert(format!("example:{}:a", line.line.id), *a);
            out.insert(format!("example:{}:b", line.line.id), *b);
        }
    }
    out
}

pub fn counted(mask: &Mask, lines: &[Line], answers: &[Answer]) -> (SpotMap, usize) {
    let accepted = accept(mask, lines, answers);
    let found = accepted.len() / 2;
    (accepted, found)
}
