//! The Views page's example drawing. A paid make is split at the command boundary:
//! begin records `generating`, while finish runs on a worker and records its result.
use std::path::PathBuf;

use image::{ImageEncoder, imageops::FilterType};
use psm_core::{
    Error, Result,
    domain::dimension_guide::{ExampleSource, ExampleState, ViewExample},
    events::AppEvent,
};
use psm_illustrate::{
    clear::clear_white,
    ports::{CHECK_INSTRUCTION, CheckAnswer, style_prompt},
};
use psm_infra::sqlite::guide;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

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

impl ResearchService {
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

    fn example_write(&self, row: &ViewExample) -> Result<()> {
        self.store
            .research_transaction(|tx| guide::view_example_set(tx.conn(), row))?;
        self.events.emit(AppEvent::GuideExampleChanged {
            view_id: row.view_id,
            container_id: row.container_id,
        });
        Ok(())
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
        self.example_write(&row)?;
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
                row.reason = Some(error.to_string());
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
                other => return Err(data(format!("the style call failed: {other:?}"))),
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
            let mut stmt = tx.conn().prepare("SELECT x.id,x.sku FROM (SELECT i.id, it.sku, i.changed_at, i.session_id, ROW_NUMBER() OVER (PARTITION BY i.session_id ORDER BY i.changed_at DESC,i.id DESC) AS rn FROM illustrations i JOIN dimension_guide_views v ON v.id=i.view_id JOIN items it ON it.id=i.item_id JOIN illustration_drawings d ON d.id=i.drawing_id WHERE it.item_type=?1 AND v.container_id=?2) x WHERE x.rn=1 ORDER BY x.changed_at DESC,x.id DESC LIMIT 3").map_err(data)?;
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
