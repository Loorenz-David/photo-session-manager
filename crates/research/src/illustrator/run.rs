//! One `illustrate` run (master plan illustrator §5 DI5.4, DI3, DI4, IMG): units `cutout` →
//! `style:1` → `check:1` → [`style:2` → `check:2`] → (`code`) → `spots` → `result`. Each unit
//! commits its output in one transaction and never runs again, so a run resumes after a crash
//! without repeating a committed call. Every call goes through the gateway; a call that cannot
//! run, or fails, is a fallback reason (a code drawing, a check that could not run, spots not
//! found), never the end of the run. UCc CS: a failed cut-out ends the run before any call; the
//! check unit's backstop also compares position and fill; a delivered drawing is cropped to its
//! silhouette.

use psm_core::{
    Error, Result,
    domain::{
        dimension_guide::{DimensionGuide, GuideView},
        illustration::{
            CheckOutcome, DeliveredFormat, DrawingSource, Illustration, IllustrationDrawing,
            IllustrationState,
        },
    },
    events::AppEvent,
};
use psm_core::{
    domain::composition::Frame, mechanisms::composition::source_box, ports::store::StoreTx,
};
use psm_illustrate::{
    backstop::{IOU_MIN, PlacementDiff, iou_by_box, placement_differs},
    choose::{ChosenBy, CutHint, NormBox},
    clear::{SILHOUETTE_BORDER_SHARE, crop_to_silhouette},
    code_drawing::code_drawing,
    error::IllustrateError,
    framed::{Look, Looked, cut_with_second_look},
    mask::{Mask, PxBox},
    ports::{
        CHECK_INSTRUCTION, CheckAnswer, SPOTS_INSTRUCTION, SpotAnswer, spots_input_text,
        style_prompt,
    },
    spots::{PartsAnswer, PartsQuestion, SpotMap, accept, accept_parts},
};
use serde_json::{Value as Json, json};

use super::{
    IllustratorJob, LOG, RunKind,
    config::IllustratorSettings,
    example,
    files::IllustrationFiles,
    images::{DrawingImage, mask_from_png, mask_png, rgb_png, style_rect},
    place,
    sheet_plan::{ASKED, Begin, SheetInput, SheetWork, ViewChange},
};
use crate::{
    config::ResearchConfig,
    domain::{RunState, Stage, StepKind},
    gateway::{Answer, CallRequest, GatewayOutcome},
    ports::{ImageEditRequest, ModelRequest},
    service::{FormSnapshot, MODEL_ACCOUNT, ResearchService},
    stages::{Ctx, ExecuteOutcome, Flow, Work, step},
    store::{self, OutputRow, RunRow},
};

/// PC5: the version of the rule that chooses the piece; part of the cut-out unit's identity.
pub const PIECE_RULE: u32 = 2;

/// The `result` unit's key (stage `spots`).
pub const RESULT_UNIT: &str = "result";
const CHECK_TEXT: &str = "Image 1: the photo. Image 2: the drawing.";

/// The views of a session whose source is `photo_id` now (DI4 "all views whose source is the
/// drawing's photo"), guide order.
pub(crate) fn views_of_photo(
    svc: &ResearchService,
    guide: &DimensionGuide,
    session_id: i64,
    photo_id: i64,
) -> Result<Vec<GuideView>> {
    let sources = svc.view_sources(session_id, guide)?;
    Ok(guide
        .views
        .iter()
        .filter(|v| sources.get(&v.id).copied().flatten() == Some(photo_id))
        .cloned()
        .collect())
}

/// The run's job and illustrator settings from its snapshot.
fn job_and_settings(config: &ResearchConfig) -> Option<(IllustratorJob, IllustratorSettings)> {
    Some((
        config.illustrator.clone()?,
        config.illustrator_settings.clone().unwrap_or_default(),
    ))
}

/// Why a call cannot be made before the gateway (DI5.5), in the reason's words.
fn gate(ctx: &Ctx<'_>, stage: Stage) -> Option<String> {
    let svc = ctx.svc;
    let provider = match stage {
        Stage::Style => svc.providers.image.as_ref().map(|p| p.id()),
        _ => svc.providers.model.as_ref().map(|p| p.id()),
    };
    let Some(provider) = provider.filter(|_| svc.key_set(MODEL_ACCOUNT)) else {
        return Some("no key".into());
    };
    if svc.day_limit_reached(&svc.settings()).unwrap_or(false) {
        return Some("day limit".into());
    }
    let model = ctx.config.stage(stage).model;
    let priced = ctx
        .config
        .prices
        .iter()
        .any(|p| p.provider == provider && p.model == model)
        || ctx
            .config
            .price_table()
            .fallback(&provider, &model)
            .is_some();
    if !priced {
        return Some("price missing".into());
    }
    None
}

/// The reason a gateway outcome other than an answer gives (DI3.5, DI3.6). A failed call left
/// the run `failed` in the gateway; the run goes on.
fn refused(ctx: &Ctx<'_>, stage: Stage, outcome: GatewayOutcome) -> Result<String> {
    Ok(match outcome {
        GatewayOutcome::Answered(_) => "the answer could not be read".into(),
        GatewayOutcome::NotDetermined(text) => text,
        GatewayOutcome::SkipToDecide | GatewayOutcome::EndAtCap => "cost limit".into(),
        GatewayOutcome::HoldOffline => "offline".into(),
        GatewayOutcome::RunFailed { text, .. } => {
            ctx.svc
                .store
                .research_transaction(|tx| store::resume_running(tx.conn(), ctx.run.id))?;
            let prefix = format!("{} failed: ", stage.as_str());
            text.strip_prefix(&prefix).unwrap_or(&text).to_owned()
        }
    })
}

fn log_stage(run_id: i64, stage: &str, outcome: &str) {
    tracing::info!(target: LOG, "illustrator.stage run={run_id} stage={stage} outcome={outcome}");
}

fn committed(flow: Flow) -> Json {
    match flow {
        Flow::Done(done) => done.output,
        Flow::Skip | Flow::Halt(_) => Json::Null,
    }
}

fn commit(output: Json, summary: &str, stage: Stage) -> Result<Work> {
    Ok(Work::Commit {
        output,
        steps: vec![step(stage, StepKind::Looked, summary)],
    })
}

/// PC6: why the cut-out unit kept no object; the second look's count when one ran (SL.4).
enum NoCut {
    NothingInFrame(u32, Option<u32>),
    Other(String, Option<u32>),
}

/// One styled attempt's outputs.
struct Attempt {
    png: Option<String>,
    fallback: Option<String>,
}

/// The check's outcome for one attempt.
#[derive(Clone)]
struct Checked {
    outcome: CheckOutcome,
    findings: Vec<String>,
    reason: Option<String>,
    iou: Option<f64>,
}

impl Checked {
    fn of(output: &Json) -> Self {
        let outcome = match output["outcome"].as_str() {
            Some("passed") => CheckOutcome::Passed,
            Some("findings") => CheckOutcome::Findings,
            Some("backstop") => CheckOutcome::Backstop,
            _ => CheckOutcome::NotRun,
        };
        Self {
            outcome,
            findings: serde_json::from_value(output["findings"].clone()).unwrap_or_default(),
            reason: output["reason"].as_str().map(str::to_owned),
            iou: output["iou"].as_f64(),
        }
    }
}

struct Runner<'a> {
    ctx: &'a Ctx<'a>,
    job: IllustratorJob,
    settings: IllustratorSettings,
    files: IllustrationFiles,
}

impl Runner<'_> {
    fn run_id(&self) -> i64 {
        self.ctx.run.id
    }

    /// PC4–PC6, TP3: the photo's framing (in whole-photo fractions) and its valid tap decide
    /// which object is cut out; the unit's identity carries both and the rule, so a changed
    /// framing or tap is never answered from an earlier run's choice.
    fn cutout(&self) -> Result<Option<Mask>> {
        let svc = self.ctx.svc;
        let photo_id = self.job.photo_id;
        let (composition, tap) = svc.store.research_transaction(|tx| {
            let composition = tx.composition(photo_id)?;
            let tap = store::valid_piece_tap(tx.conn(), photo_id, composition.revision)?;
            Ok((composition, tap))
        })?;
        let identity = json!({
            "photo": photo_id,
            "framing": composition.revision,
            // A unit's identity holds no float (MA fingerprint rule): the tap in millionths.
            "tap": tap.map(|t| [(t.x * 1e6).round() as i64, (t.y * 1e6).round() as i64]),
            "rule": PIECE_RULE,
        });
        let output = committed(self.ctx.unit(Stage::Style, "cutout", identity, |_| {
            let copy = svc.images.render_whole(photo_id, self.run_id(), 2048);
            let cut = copy
                .map_err(|e| NoCut::Other(e.to_string(), None))
                .and_then(|copy| {
                    let (w, h) = image::image_dimensions(copy.path())
                        .map_err(|e| NoCut::Other(e.to_string(), None))?;
                    let frame = composition.values().map(|values| {
                        let b = source_box(
                            &values,
                            Frame {
                                w: i64::from(w),
                                h: i64::from(h),
                            },
                        );
                        NormBox {
                            x0: b.x,
                            y0: b.y,
                            x1: b.x + b.w,
                            y1: b.y + b.h,
                        }
                    });
                    let hint = CutHint {
                        frame,
                        tap: tap.map(|t| (t.x, t.y)),
                    };
                    // SL.5: the framed area's scratch copy (PNG, lossless), removed when the
                    // unit ends, found or not.
                    let scratch = svc
                        .files
                        .temp_path()
                        .map_err(|e| NoCut::Other(e.to_string(), None))?
                        .with_extension("png");
                    let cut =
                        cut_with_second_look(svc.cutout.as_ref(), copy.path(), &hint, &scratch);
                    let _ = std::fs::remove_file(&scratch);
                    let second = match &cut {
                        Ok(looked) if looked.look == Look::Framed => {
                            Some(("found", looked.cut.seen))
                        }
                        Err(missing) => missing.framed_seen.map(|seen| ("nothing", seen)),
                        Ok(_) => None,
                    };
                    if let Some((outcome, seen)) = second {
                        tracing::info!(target: LOG, "illustrator.second_look run={} photo={photo_id} outcome={outcome} seen={seen}", self.run_id());
                    }
                    cut.map_err(|missing| match missing.error {
                        IllustrateError::NothingInFrame { seen } => {
                            NoCut::NothingInFrame(seen, missing.framed_seen)
                        }
                        other => NoCut::Other(other.to_string(), missing.framed_seen),
                    })
                });
            // SL.5: the step says which look found the piece, or that neither did.
            let nor = |framed_seen: Option<u32>| {
                framed_seen
                    .map(|m| format!(", nor on the framed area ({m} seen)"))
                    .unwrap_or_default()
            };
            let (output, summary) = match cut {
                Ok(Looked { cut, look }) => {
                    let by = store::name_of(&cut.by);
                    let kept = match cut.by {
                        ChosenBy::Framing => "kept the object inside the framing",
                        ChosenBy::Photo => "kept the object nearest the photo's centre",
                        ChosenBy::Tap => "kept the object you tapped",
                    };
                    let (look, found) = match look {
                        Look::Whole => ("whole", ""),
                        Look::Framed => ("framed", ", found on the framed area"),
                    };
                    (
                        json!({"mask": svc.files.put(&mask_png(&cut.mask)?)?, "by": by,
                               "seen": cut.seen, "look": look}),
                        format!("Cut out the piece: {kept}{found} ({} seen)", cut.seen),
                    )
                }
                Err(NoCut::NothingInFrame(seen, framed_seen)) => {
                    let text = IllustrateError::NothingInFrame { seen }.to_string();
                    (
                        json!({"mask": null, "by": null, "seen": seen,
                               "framed_seen": framed_seen, "error": text}),
                        format!("Cut out the piece: {text}{}", nor(framed_seen)),
                    )
                }
                Err(NoCut::Other(error, framed_seen)) => (
                    json!({"mask": null, "by": null, "seen": 0,
                           "framed_seen": framed_seen, "error": error}),
                    format!("Cut out the piece: {error}{}", nor(framed_seen)),
                ),
            };
            log_stage(
                self.run_id(),
                "cutout",
                if output["mask"].is_null() {
                    "failed"
                } else {
                    "ok"
                },
            );
            commit(output, &summary, Stage::Style)
        })?);
        match output["mask"].as_str() {
            Some(sha) => {
                let bytes = std::fs::read(svc.files.path(sha))
                    .map_err(|e| Error::InvalidData(format!("cut-out mask: {e}")))?;
                Ok(Some(mask_from_png(&bytes)?))
            }
            None => Ok(None),
        }
    }

    fn style(&self, attempt: u32, note: Option<&str>, mask: Option<&Mask>) -> Result<Attempt> {
        let key = format!("style:{attempt}");
        let output = committed(self.ctx.unit(
            Stage::Style,
            &key,
            json!({"attempt": attempt, "note": note}),
            |ctx| {
                let output = match gate(ctx, Stage::Style) {
                    Some(why) => json!({"png": null, "fallback": why}),
                    None => self.style_call(&key, note, mask)?,
                };
                log_stage(
                    self.run_id(),
                    "style",
                    output["fallback"].as_str().unwrap_or("ok"),
                );
                commit(output, "drew the piece", Stage::Style)
            },
        )?);
        Ok(Attempt {
            png: output["png"].as_str().map(str::to_owned),
            fallback: output["fallback"].as_str().map(str::to_owned),
        })
    }

    fn style_call(&self, key: &str, note: Option<&str>, mask: Option<&Mask>) -> Result<Json> {
        let svc = self.ctx.svc;
        let failed =
            |why: String| json!({"png": null, "fallback": format!("the style call failed: {why}")});
        let whole = match svc
            .images
            .render_whole(self.job.photo_id, self.run_id(), 2048)
        {
            Ok(whole) => whole,
            Err(error) => return Ok(failed(error.to_string())),
        };
        let photo = whole.crop_of(style_rect(mask), &svc.files, 1536)?;
        let stage = self.ctx.config.stage(Stage::Style);
        let request = ImageEditRequest {
            unit_key: key.to_owned(),
            model: stage.model,
            quality: self.settings.models.style.quality.clone(),
            prompt: style_prompt(&self.settings.style.instruction, note),
            source: crate::ports::EditSource::Photo(photo),
            examples: self.settings.style.examples.clone(),
        };
        let called = svc.gateway.call(
            self.run_id(),
            Stage::Style,
            key,
            CallRequest::ImageEdit(request),
        )?;
        Ok(match called.outcome {
            GatewayOutcome::Answered(Answer::Image(reply)) => {
                json!({"png": self.files.put_png(&reply.png)?})
            }
            other => {
                let why = refused(self.ctx, Stage::Style, other)?;
                match why.as_str() {
                    "cost limit" | "offline" => json!({"png": null, "fallback": why}),
                    _ => failed(why),
                }
            }
        })
    }

    fn check(&self, attempt: u32, png: &str, mask: Option<&Mask>) -> Result<Checked> {
        let svc = self.ctx.svc;
        let key = format!("check:{attempt}");
        let output = committed(self.ctx.unit(
            Stage::Check,
            &key,
            json!({"attempt": attempt, "png": png}),
            |ctx| {
                let cleared = place::cleared_drawing(&self.files.png_path(png))?;
                log_stage(self.run_id(), "clear", "ok");
                let mut iou = None;
                if let Some(mask) = mask {
                    // CS.2 / CP.2: position and fill against the photo crop the style call was sent.
                    if let Some(diff) =
                        placement_differs(&cleared.silhouette, &mask.cropped(style_box(mask)))
                    {
                        let outcome = match diff {
                            PlacementDiff::Position => "position",
                            PlacementDiff::Fill => "fill",
                        };
                        log_stage(self.run_id(), "backstop", outcome);
                        return commit(
                            json!({"outcome": "backstop", "findings": [], "iou": null,
                                   "reason": place::PLACEMENT_REASON}),
                            "the drawing's position or size differs from the photo",
                            Stage::Check,
                        );
                    }
                    // CP.3: against the cut-out with its enclosed open spaces filled in, as
                    // the drawing's silhouette has them (`clear_white`).
                    let value = iou_by_box(&cleared.silhouette, &mask.filled());
                    iou = Some(value);
                    if value < IOU_MIN {
                        log_stage(self.run_id(), "backstop", "differs");
                        return commit(
                            json!({"outcome": "backstop", "findings": [], "iou": value,
                                   "reason": place::BACKSTOP_REASON}),
                            "the drawing's shape differs from the photo",
                            Stage::Check,
                        );
                    }
                    log_stage(self.run_id(), "backstop", "ok");
                }
                let not_run = |why: &str| {
                    json!({"outcome": "not_run", "findings": [], "iou": iou,
                           "reason": place::not_checked_reason(why)})
                };
                let output = match gate(ctx, Stage::Check) {
                    Some(why) => not_run(&why),
                    None => {
                        let whole = match svc.images.render_whole(self.job.photo_id, self.run_id(), 1024) {
                            Ok(whole) => whole,
                            Err(error) => {
                                return commit(not_run(&error.to_string()), "checked", Stage::Check);
                            }
                        };
                        let drawing = DrawingImage::on_white(&svc.files, &cleared.drawing, 1024, 88)?;
                        let stage = ctx.config.stage(Stage::Check);
                        let request = ModelRequest {
                            stage: Stage::Check,
                            unit_key: key.clone(),
                            model: stage.model,
                            effort: stage.effort,
                            language: ctx.config.language.clone(),
                            instructions: CHECK_INSTRUCTION.to_owned(),
                            input: json!(CHECK_TEXT),
                            images: vec![whole],
                            drawings: vec![drawing.sha256().to_owned()],
                            listing_images: Vec::new(),
                        };
                        let called = svc.gateway.call(
                            self.run_id(),
                            Stage::Check,
                            &key,
                            CallRequest::Model(request),
                        )?;
                        match called.outcome {
                            GatewayOutcome::Answered(Answer::Model(reply)) => {
                                match serde_json::from_value::<CheckAnswer>(reply.output) {
                                    Ok(answer) => {
                                        let findings = answer.findings();
                                        if findings.is_empty() {
                                            json!({"outcome": "passed", "findings": [], "iou": iou, "reason": null})
                                        } else {
                                            json!({"outcome": "findings", "findings": findings, "iou": iou,
                                                   "reason": findings.join("; ")})
                                        }
                                    }
                                    Err(_) => not_run("the answer could not be read"),
                                }
                            }
                            other => not_run(&refused(ctx, Stage::Check, other)?),
                        }
                    }
                };
                log_stage(
                    self.run_id(),
                    "check",
                    output["outcome"].as_str().unwrap_or("not_run"),
                );
                commit(output, "checked the drawing against the photo", Stage::Check)
            },
        )?);
        Ok(Checked::of(&output))
    }

    /// DI3.5: the code drawing, made from the photo and the cut-out (no call).
    fn code(&self, mask: &Mask) -> Result<Option<String>> {
        let svc = self.ctx.svc;
        let output = committed(self.ctx.unit(Stage::Style, "code", json!({}), |_| {
            let output = match svc
                .images
                .render_whole(self.job.photo_id, self.run_id(), 2048)
            {
                Ok(whole) => {
                    let photo = image::open(whole.path())
                        .map_err(|e| Error::InvalidData(e.to_string()))?
                        .to_rgb8();
                    let mask = if (mask.width, mask.height) == photo.dimensions() {
                        mask.clone()
                    } else {
                        mask.resized(photo.width(), photo.height())
                    };
                    json!({"png": self.files.put_png(&rgb_png(&code_drawing(&photo, &mask))?)?})
                }
                Err(_) => json!({"png": null}),
            };
            log_stage(self.run_id(), "draw", "code");
            commit(output, "drew the piece from its outline", Stage::Style)
        })?);
        Ok(output["png"].as_str().map(str::to_owned))
    }

    /// DI4, LC6 (d): one spots call per drawing, made when there are spot names or parts
    /// questions; the committed unit keeps `{"answers", "parts"}` (a unit without `parts` reads
    /// as no parts found).
    fn spots(
        &self,
        png: &str,
        names: &[String],
        parts: &[PartsQuestion],
    ) -> Result<(Vec<SpotAnswer>, Vec<PartsAnswer>)> {
        let svc = self.ctx.svc;
        let mut identity = json!({"png": png, "names": names});
        if !parts.is_empty() {
            identity["parts"] = Json::Array(
                parts
                    .iter()
                    .map(|q| json!({"name": q.name, "side": place::side_name(q.side)}))
                    .collect(),
            );
        }
        let output = committed(self.ctx.unit(Stage::Spots, "spots", identity, |ctx| {
            if names.is_empty() && parts.is_empty() {
                return commit(json!({"answers": []}), "no spots to find", Stage::Spots);
            }
            let output = match gate(ctx, Stage::Spots) {
                Some(why) => json!({"answers": [], "not_run": why}),
                None => {
                    let cleared = place::cleared_drawing(&self.files.png_path(png))?;
                    let drawing = DrawingImage::on_white(&svc.files, &cleared.drawing, 1024, 88)?;
                    let stage = ctx.config.stage(Stage::Spots);
                    let request = ModelRequest {
                        stage: Stage::Spots,
                        unit_key: "spots".into(),
                        model: stage.model,
                        effort: stage.effort,
                        language: ctx.config.language.clone(),
                        instructions: SPOTS_INSTRUCTION.to_owned(),
                        input: json!(spots_input_text(names, parts)),
                        images: Vec::new(),
                        drawings: vec![drawing.sha256().to_owned()],
                        listing_images: Vec::new(),
                    };
                    let called = svc.gateway.call(
                        self.run_id(),
                        Stage::Spots,
                        "spots",
                        CallRequest::Model(request),
                    )?;
                    match called.outcome {
                        GatewayOutcome::Answered(Answer::Model(reply)) => {
                            json!({"answers": reply.output["points"].clone(),
                                       "parts": reply.output["parts"].clone()})
                        }
                        other => {
                            json!({"answers": [], "not_run": refused(ctx, Stage::Spots, other)?})
                        }
                    }
                }
            };
            log_stage(
                self.run_id(),
                "spots",
                output["not_run"].as_str().unwrap_or("ok"),
            );
            commit(output, "found the named spots", Stage::Spots)
        })?);
        Ok((
            serde_json::from_value(output["answers"].clone()).unwrap_or_default(),
            serde_json::from_value(output["parts"].clone()).unwrap_or_default(),
        ))
    }

    fn example(&self, png: &str, lines: &[example::Line]) -> Result<(Vec<example::Answer>, bool)> {
        if lines.is_empty() {
            return Ok((Vec::new(), false));
        }
        let svc = self.ctx.svc;
        let identity = json!({"png": png, "lines": lines.iter().map(|l| json!({"id":l.line.id,"spec":serde_json::to_string(&l.line.spec).unwrap_or_default(),"example":l.drawing})).collect::<Vec<_>>()});
        let output = committed(self.ctx.unit(Stage::Example, "example", identity, |ctx| {
            let output = match gate(ctx, Stage::Example) {
                Some(why) => json!({"answers": [], "not_run": why}),
                None => {
                    let annotated = example::annotated(lines)?;
                    let first = DrawingImage::on_white(&svc.files, &annotated, 1024, 88)?;
                    let cleared = place::cleared_drawing(&self.files.png_path(png))?;
                    let second = DrawingImage::on_white(&svc.files, &cleared.drawing, 1024, 88)?;
                    let stage = ctx.config.stage(Stage::Example);
                    let called = svc.gateway.call(self.run_id(), Stage::Example, "example", CallRequest::Model(ModelRequest {
                        stage: Stage::Example, unit_key: "example".into(), model: stage.model, effort: stage.effort,
                        language: ctx.config.language.clone(), instructions: example::EXAMPLE_INSTRUCTION.into(),
                        input: json!(example::input_text(lines)), images: Vec::new(),
                        drawings: vec![first.sha256().into(), second.sha256().into()], listing_images: Vec::new(),
                    }))?;
                    match called.outcome {
                        GatewayOutcome::Answered(Answer::Model(reply)) => json!({"answers": reply.output["lines"], "called": true}),
                        other => json!({"answers": [], "not_run": refused(ctx, Stage::Example, other)?, "called": true}),
                    }
                }
            };
            commit(output, "placed lines from the example", Stage::Example)
        })?);
        Ok((
            serde_json::from_value(output["answers"].clone()).unwrap_or_default(),
            output["called"] == true,
        ))
    }
}

/// CS.2: the pixel box of `style_rect(mask)` on the mask (the photo crop the style call sees).
pub fn style_box(mask: &Mask) -> PxBox {
    let r = style_rect(Some(mask));
    let (w, h) = (f64::from(mask.width), f64::from(mask.height));
    let last = |v: f64, n: u32| (v.ceil() as u32).clamp(1, n.max(1)) - 1;
    let x0 = ((r.x * w).floor() as u32).min(mask.width.saturating_sub(1));
    let y0 = ((r.y * h).floor() as u32).min(mask.height.saturating_sub(1));
    PxBox {
        x0,
        y0,
        x1: last((r.x + r.w) * w, mask.width).max(x0),
        y1: last((r.y + r.h) * h, mask.height).max(y0),
    }
}

/// Runs a started `illustrate` run.
pub(crate) fn execute(svc: &ResearchService, run: RunRow) -> Result<ExecuteOutcome> {
    let config = ResearchConfig::from_snapshot(run.settings_snapshot.as_deref())?;
    let Some((job, settings)) = job_and_settings(&config) else {
        let now = svc.clock.now_ms();
        svc.store.research_transaction(|tx| {
            store::set_run_state(
                tx.conn(),
                run.id,
                RunState::Failed,
                Some("the run has no illustrator snapshot"),
                Some(now),
            )
        })?;
        return Ok(ExecuteOutcome::Failed);
    };
    let done = svc.store.research_transaction(|tx| {
        store::output(tx.conn(), run.id, Stage::Spots.as_str(), RESULT_UNIT)
    })?;
    if done.is_some() {
        return Ok(ExecuteOutcome::Finished);
    }
    let ctx = Ctx {
        svc,
        earlier_run: None,
        run,
        config,
        form: FormSnapshot::default(),
        // The illustrator's calls name no photo by its form label (PN1 is research's).
        labels: Vec::new(),
    };
    let runner = Runner {
        ctx: &ctx,
        files: IllustrationFiles::new(&svc.data_dir),
        job,
        settings,
    };
    runner.go()
}

/// What the result unit delivers.
struct Delivery {
    /// The drawing (`None`: nothing could be drawn).
    drawing: Option<IllustrationDrawing>,
    /// An existing drawing row reused by a `place` run.
    existing: bool,
    /// LF.1: with no drawing and the local drawing off, the call's reason in plain words; the
    /// run's `error` and every view's reason.
    failure: Option<String>,
    /// DL: the cut-out mask the style call was cropped by (`None` for a `place` run).
    mask: Option<Mask>,
}

impl Runner<'_> {
    fn go(&self) -> Result<ExecuteOutcome> {
        let svc = self.ctx.svc;
        let session_id = self.ctx.run.session_id;
        let existing = match self.job.kind {
            RunKind::Place => svc.store.research_transaction(|tx| {
                store::latest_drawing(tx.conn(), session_id, self.job.photo_id)
            })?,
            _ => None,
        };
        let delivery = match existing {
            Some(drawing) => Delivery {
                drawing: Some(drawing),
                existing: true,
                failure: None,
                mask: None,
            },
            None => self.draw()?,
        };
        let mut guide = svc.effective_guide(session_id)?;
        let fields =
            psm_core::services::dimension_guide::DimensionGuideService::new(svc.store.as_ref())
                .fields()?;
        for dimension in &mut guide.dimensions {
            if dimension.label.is_none() {
                dimension.label = fields
                    .iter()
                    .find(|f| f.key == dimension.attribute_key)
                    .map(|f| f.label.clone());
            }
        }
        let views = views_of_photo(svc, &guide, session_id, self.job.photo_id)?;
        let rows = svc
            .store
            .research_transaction(|tx| store::illustrations(tx.conn(), session_id))?;
        let human = |view: &GuideView| -> std::collections::HashMap<String, psm_illustrate::lines::NormEnds> {
            rows.iter()
                .find(|r| r.view_id == view.id && r.source_photo_id == Some(self.job.photo_id))
                .map(|r| place::human_points(&r.human_points))
                .unwrap_or_default()
        };
        let keys: Vec<String> = views
            .iter()
            .flat_map(|v| place::view_lines(&guide, v.id))
            .flat_map(|l| place::line_keys(&guide, &l))
            .collect();
        let values = svc
            .store
            .research_transaction(|tx| place::values_now(tx, self.ctx.run.item_id, &keys))?;
        let (answers, parts) = match &delivery.drawing {
            Some(drawing) => {
                let mut names: Vec<String> = Vec::new();
                let mut questions: Vec<PartsQuestion> = Vec::new();
                for view in &views {
                    let lines = place::view_lines(&guide, view.id);
                    let marks = rows
                        .iter()
                        .find(|r| r.view_id == view.id)
                        .map(|r| {
                            svc.store.research_transaction(|tx| {
                                place::stored_not_on_piece(tx.conn(), r.session_id, r.view_id)
                            })
                        })
                        .transpose()?
                        .unwrap_or_else(|| serde_json::json!({}));
                    let marked = place::not_on_piece_lines(&guide, &lines, &marks);
                    let counted = place::counted_lines(&guide, &lines, &values, &marked);
                    names.extend(place::needed_spots(&counted, &human(view)));
                    for question in place::parts_questions(&guide, &counted, &human(view), &values)
                    {
                        if !questions.contains(&question) {
                            questions.push(question);
                        }
                    }
                }
                names.sort();
                names.dedup();
                self.spots(&drawing.drawing_sha, &names, &questions)?
            }
            None => (Vec::new(), Vec::new()),
        };
        let mut example_lines = example::lines_for(svc, &guide, &views, &rows, self.job.photo_id)?;
        example_lines.retain(|l| {
            let marks = rows
                .iter()
                .find(|r| r.view_id == l.line.view_id)
                .and_then(|r| {
                    svc.store
                        .research_transaction(|tx| {
                            place::stored_not_on_piece(tx.conn(), r.session_id, r.view_id)
                        })
                        .ok()
                })
                .unwrap_or_else(|| serde_json::json!({}));
            !place::not_on_piece_lines(&guide, std::slice::from_ref(&l.line), &marks)
                .contains(&l.line.id)
                && place::has_value(&guide, &l.line, &values)
        });
        let (example_answers, example_called) = match &delivery.drawing {
            Some(drawing) => self.example(&drawing.drawing_sha, &example_lines)?,
            None => (Vec::new(), false),
        };
        self.result(
            &delivery,
            &guide,
            &views,
            &rows,
            &answers,
            &parts,
            &example_lines,
            &example_answers,
            example_called,
            &values,
        )
    }

    /// Cut-out, styled attempts with their checks, or (only with `local_fallback`, LF.1) the
    /// code drawing (DI3).
    fn draw(&self) -> Result<Delivery> {
        // CS.1: no cut-out, no style call; the run fails saying the piece was not found.
        let Some(mask) = self.cutout()? else {
            return Ok(Delivery {
                drawing: None,
                existing: false,
                failure: Some(place::NO_PIECE_REASON.to_owned()),
                mask: None,
            });
        };
        let note = self.job.note.as_deref();
        let first = self.style(1, note, Some(&mask))?;
        let svc = self.ctx.svc;
        let now = svc.clock.now_ms();
        // CS.3: a delivered attempt is its PNG cropped to the silhouette (check and backstop
        // used the raw answer).
        let cropped = |png: &str| -> Result<String> {
            let rgb = image::open(self.files.png_path(png))
                .map_err(|e| Error::InvalidData(format!("drawing {png}: {e}")))?
                .to_rgb8();
            self.files.put_png(&rgb_png(&crop_to_silhouette(
                &rgb,
                SILHOUETTE_BORDER_SHARE,
            ))?)
        };
        let row = |png: &str,
                   other: Option<&str>,
                   source,
                   checked: &Checked,
                   reason|
         -> Result<IllustrationDrawing> {
            Ok(IllustrationDrawing {
                id: 0,
                session_id: self.ctx.run.session_id,
                item_id: self.ctx.run.item_id,
                source_photo_id: self.job.photo_id,
                run_id: Some(self.run_id()),
                drawing_sha: cropped(png)?,
                other_sha: other.map(cropped).transpose()?,
                source,
                check: checked.outcome,
                reason,
                findings: checked.findings.clone(),
                iou: checked.iou,
                created_at: now,
            })
        };
        let Some(png1) = first.png else {
            let why = first
                .fallback
                .unwrap_or_else(|| "the style call failed".into());
            if !self.settings.local_fallback {
                return Ok(Delivery {
                    drawing: None,
                    existing: false,
                    failure: Some(place::plain_failure(&why)),
                    mask: None,
                });
            }
            return Ok(Delivery {
                drawing: self
                    .code(&mask)?
                    .map(|png| {
                        row(
                            &png,
                            None,
                            DrawingSource::Code,
                            &Checked {
                                outcome: CheckOutcome::NotChecked,
                                findings: Vec::new(),
                                reason: None,
                                iou: None,
                            },
                            Some(place::code_reason(&why)),
                        )
                    })
                    .transpose()?,
                existing: false,
                failure: None,
                mask: Some(mask.clone()),
            });
        };
        let check1 = self.check(1, &png1, Some(&mask))?;
        if check1.outcome != CheckOutcome::Findings {
            let reason = check1.reason.clone();
            return Ok(Delivery {
                drawing: Some(row(&png1, None, DrawingSource::Styled, &check1, reason)?),
                existing: false,
                failure: None,
                mask: Some(mask.clone()),
            });
        }
        let retry_note = match note {
            Some(note) => format!("{note}; {}", check1.findings.join("; ")),
            None => check1.findings.join("; "),
        };
        let second = self.style(2, Some(&retry_note), Some(&mask))?;
        let Some(png2) = second.png else {
            let reason = check1.reason.clone();
            return Ok(Delivery {
                drawing: Some(row(&png1, None, DrawingSource::Styled, &check1, reason)?),
                existing: false,
                failure: None,
                mask: Some(mask.clone()),
            });
        };
        let check2 = self.check(2, &png2, Some(&mask))?;
        let reason = check2.reason.clone();
        Ok(Delivery {
            drawing: Some(row(
                &png2,
                Some(&png1),
                DrawingSource::Styled,
                &check2,
                reason,
            )?),
            existing: false,
            failure: None,
            mask: Some(mask),
        })
    }

    /// The `result` unit: the drawing row, every view's illustration and delivered file, the other
    /// drawings of the session whose sheet the new one moves (MC-DI11), and the run's end, in one
    /// transaction; then the event (DI5.4, IS8). A view that cannot be composed now keeps the
    /// drawing and its lines, and the scan composes it.
    #[allow(clippy::too_many_arguments)] // The inputs keep each placement source explicit at this transaction boundary.
    fn result(
        &self,
        delivery: &Delivery,
        guide: &DimensionGuide,
        views: &[GuideView],
        rows: &[Illustration],
        answers: &[SpotAnswer],
        parts: &[PartsAnswer],
        example_lines: &[example::Line],
        example_answers: &[example::Answer],
        example_called: bool,
        asked_values: &place::ValuesSnapshot,
    ) -> Result<ExecuteOutcome> {
        let svc = self.ctx.svc;
        let run = &self.ctx.run;
        let now = svc.clock.now_ms();
        // FR.6 (UCe): loaded once; answers are accepted on the unframed layer.
        let cleared = match &delivery.drawing {
            Some(d) => Some(place::framed_drawing(
                &self.files.png_path(&d.drawing_sha),
                None,
            )?),
            None => None,
        };
        let mut spots = cleared
            .as_ref()
            .map(|c| accept(&c.unframed.silhouette, answers))
            .unwrap_or_default();
        let example_found = cleared
            .as_ref()
            .map(|c| example::counted(&c.unframed.silhouette, example_lines, example_answers));
        if let Some((accepted, _)) = &example_found {
            spots.extend(accepted.clone());
        }
        let found = cleared
            .as_ref()
            .map(|c| accept_parts(&c.unframed.silhouette, parts))
            .unwrap_or_default();
        let keys: Vec<String> = views
            .iter()
            .flat_map(|v| place::view_lines(guide, v.id))
            .flat_map(|l| place::line_keys(guide, &l))
            .collect();
        let values = svc
            .store
            .research_transaction(|tx| place::values_now(tx, run.item_id, &keys))?;
        let delivered = delivery.drawing.is_some();
        let planned = views.len();
        // The run's own rows without a drawing (LF.1), written as they are.
        let failed: Vec<Illustration> = if delivered {
            Vec::new()
        } else {
            views
                .iter()
                .map(|view| self.failed_row(delivery, rows, view.id, now))
                .collect()
        };
        let changes = |input: &SheetInput| -> Result<Vec<ViewChange>> {
            let (Some(drawing), Some(cleared)) = (&delivery.drawing, &cleared) else {
                return Ok(Vec::new());
            };
            views
                .iter()
                .filter_map(|view| {
                    self.view_change(
                        &Placing {
                            delivery,
                            drawing,
                            cleared,
                            guide,
                            spots: &spots,
                            found: &found,
                            asked_values,
                            now,
                        },
                        input,
                        view,
                    )
                    .transpose()
                })
                .collect()
        };
        let begin = |conn: &rusqlite::Connection| -> Result<Begin> {
            let Some(current) = store::run(conn, run.id)? else {
                return Ok(Begin::Stop);
            };
            if !matches!(current.state, RunState::Running | RunState::Failed) {
                return Ok(Begin::Stop);
            }
            for row in &failed {
                store::put_illustration(conn, row, store::DrawingChange::Delivered)?;
            }
            Ok(Begin::Go(match &delivery.drawing {
                Some(d) if delivery.existing => Some(d.id),
                Some(d) => Some(store::insert_drawing(conn, d)?),
                None => None,
            }))
        };
        let finish = |conn: &rusqlite::Connection, drawing_id: Option<i64>| -> Result<()> {
            store::insert_output(
                conn,
                &OutputRow {
                    run_id: run.id,
                    stage: Stage::Spots.as_str().to_owned(),
                    unit_key: RESULT_UNIT.to_owned(),
                    fingerprint: String::new(),
                    output: json!({"drawing_id": drawing_id, "views": planned}).to_string(),
                    reused_from_run_id: None,
                    committed_at: now,
                },
            )?;
            store::set_stage_reached(conn, run.id, Stage::Spots.as_str())?;
            conn.execute(
                "UPDATE research_runs SET state=?1, error=?2, finished_at=?3 WHERE id=?4",
                rusqlite::params![
                    if delivered {
                        RunState::Finished
                    } else {
                        RunState::Failed
                    }
                    .as_str(),
                    (!delivered).then_some(
                        delivery
                            .failure
                            .as_deref()
                            .unwrap_or(place::NO_CUTOUT_REASON)
                    ),
                    now,
                    run.id
                ],
            )
            .map_err(store::db)?;
            Ok(())
        };
        let automatic =
            svc.illustrator_settings().auto && !svc.session_published(run.session_id)?;
        let stored = svc.recompose(&SheetWork {
            session_id: run.session_id,
            item_id: run.item_id,
            purpose: super::sheet_plan::Purpose::Change,
            may_queue: automatic,
            run: Some(run.id),
            reason: "drawn",
            plan: delivered,
            changes: &changes,
            begin: &begin,
            finish: &finish,
        })?;
        if stored.stopped {
            return Ok(ExecuteOutcome::NotRunning);
        }
        // The session waited for this run: what its result did not bring up to date is asked now.
        svc.illustrator_noted(run.session_id);
        // FU.1–2: a line whose value arrived while the run asked its questions, now unplaced,
        // gets one more placing run (only where an automatic run may be queued).
        if delivered && automatic {
            let mut arrived = 0usize;
            // A view stored without a new file is asked for by the scan that composes it.
            for row in stored
                .own
                .iter()
                .filter(|r| r.sheet_key.as_deref() != Some(ASKED))
            {
                let lines = place::view_lines(guide, row.view_id);
                let placed = place::placements_from_geometry(&row.geometry, &lines);
                let human = place::human_points(&row.human_points);
                let marks = svc.store.research_transaction(|tx| {
                    place::stored_not_on_piece(tx.conn(), run.session_id, row.view_id)
                })?;
                let left_out = place::not_on_piece_lines(guide, &lines, &marks);
                for (line, (_, position)) in lines.iter().zip(placed.iter()) {
                    if !place::has_value(guide, line, asked_values)
                        && place::has_value(guide, line, &values)
                        && !position.is_placed()
                        && !human.contains_key(&line.id.to_string())
                        && !left_out.contains(&line.id)
                    {
                        arrived += 1;
                    }
                }
            }
            // FU.3: an ordinary `place` run; busy is ignored (the automatic paths never answer).
            if arrived > 0
                && let super::trigger::Queued::Queued(_) = svc.queue_illustrate(
                    run.session_id,
                    run.item_id,
                    IllustratorJob {
                        photo_id: self.job.photo_id,
                        kind: RunKind::Place,
                        note: None,
                    },
                )?
            {
                tracing::info!(target: LOG, "illustrator.follow_up run={} session={} photo={} lines={arrived}", run.id, run.session_id, self.job.photo_id);
            }
        }
        if example_called {
            let id = svc.store.research_transaction(|tx| {
                let illustrations = store::illustrations(tx.conn(), run.session_id)?;
                Ok(illustrations
                    .iter()
                    .find(|r| example_lines.iter().any(|l| l.line.view_id == r.view_id))
                    .map_or(0, |r| r.id))
            })?;
            tracing::info!(target: LOG, "illustrator.example lines={} found={} illustration={}", example_lines.len(), example_found.as_ref().map_or(0, |(_, n)| *n), id);
        }
        svc.events.emit(AppEvent::IllustrationsChanged {
            session_id: run.session_id,
        });
        svc.changed(run.session_id);
        // §4.6: a run that ends with no drawing says why in plain words.
        if !delivered {
            let reason = delivery
                .failure
                .as_deref()
                .unwrap_or(place::NO_CUTOUT_REASON);
            tracing::info!(target: LOG, "illustrator.failed run={} session={} reason={reason}", run.id, run.session_id);
        }
        // DL: one line per delivered drawing, its geometry and the crop the style call was sent.
        if let (Some(drawing), Some(cleared)) = (&delivery.drawing, &cleared)
            && let Some(stats) = cleared.unframed.silhouette.stats()
        {
            let (w, h) = image::image_dimensions(self.files.png_path(&drawing.drawing_sha))
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            let bbox = stats.bbox;
            let mask = delivery.mask.as_ref().and_then(Mask::bbox).map_or_else(
                || "none".to_owned(),
                |b| format!("{},{},{},{}", b.x0, b.y0, b.x1, b.y1),
            );
            let crop = delivery.mask.as_ref().map_or_else(
                || "none".to_owned(),
                |mask| {
                    let r = style_rect(Some(mask));
                    format!("{:.3},{:.3},{:.3},{:.3}", r.x, r.y, r.w, r.h)
                },
            );
            tracing::info!(target: LOG,
                "illustrator.drawing run={} session={} drawing={} size={}x{} silhouette={},{},{},{} fill={:.3} offset={:.3},{:.3} mask={} crop={}",
                run.id, run.session_id, drawing.drawing_sha, w, h,
                bbox.x0, bbox.y0, bbox.x1, bbox.y1,
                stats.fill, stats.offset.0, stats.offset.1, mask, crop);
        }
        match &delivery.drawing {
            Some(drawing) => tracing::info!(
                target: LOG,
                "illustrator.delivered session={} drawing={} source={} check={} views={}",
                run.session_id,
                drawing.drawing_sha,
                store::name_of(&drawing.source),
                store::name_of(&drawing.check),
                planned
            ),
            None => tracing::info!(
                target: LOG,
                "illustrator.delivered session={} drawing=none source=none check=none views={}",
                run.session_id,
                planned
            ),
        }
        Ok(if delivered {
            ExecuteOutcome::Finished
        } else {
            ExecuteOutcome::Failed
        })
    }

    /// A view's row when nothing could be drawn: why, and no drawing.
    fn failed_row(
        &self,
        delivery: &Delivery,
        rows: &[Illustration],
        view_id: i64,
        now: i64,
    ) -> Illustration {
        let run = &self.ctx.run;
        let previous = rows.iter().find(|r| r.view_id == view_id);
        let same_photo = previous.filter(|r| r.source_photo_id == Some(self.job.photo_id));
        let (state, reason) = place::view_outcome(None, &[], false);
        Illustration {
            id: previous.map_or(0, |r| r.id),
            session_id: run.session_id,
            item_id: run.item_id,
            view_id,
            drawing_id: None,
            source_photo_id: Some(self.job.photo_id),
            state,
            approved: self.job.kind == RunKind::Place && same_photo.is_some_and(|r| r.approved),
            reason: delivery.failure.clone().or(reason),
            geometry: "{}".into(),
            human_points: same_photo.map_or_else(|| "{}".to_owned(), |r| r.human_points.clone()),
            values_snapshot: "{}".into(),
            webp_sha: None,
            file_format: DeliveredFormat::default(),
            sheet_key: None,
            changed_at: now,
        }
    }

    /// One view of the run's photo with its lines placed on the drawing; `None` for a view the
    /// result leaves as it is.
    fn view_change(
        &self,
        placing: &Placing<'_>,
        input: &SheetInput,
        view: &GuideView,
    ) -> Result<Option<ViewChange>> {
        let (delivery, drawing, guide) = (placing.delivery, placing.drawing, placing.guide);
        let run = &self.ctx.run;
        let stored = input.row_of(view.id);
        let previous = stored.map(|s| &s.row);
        let same_photo = previous.is_some_and(|r| r.source_photo_id == Some(self.job.photo_id));
        let same_drawing =
            delivery.existing && previous.is_some_and(|p| p.drawing_id == Some(drawing.id));
        // MC-DI12: a delivered drawing whose view waits keeps its file, points and approval
        // while a `place` run serves another view of the same drawing.
        if input.waits(view.id)
            && same_drawing
            && same_photo
            && previous
                .is_some_and(|p| p.webp_sha.is_some() && p.state != IllustrationState::OutOfDate)
        {
            return Ok(None);
        }
        let human_text = previous
            .filter(|_| same_photo)
            .map_or_else(|| "{}".to_owned(), |r| r.human_points.clone());
        let lines = place::view_lines(guide, view.id);
        // FR.3 (UCe): the view's framing holds while it keeps its drawing (a `place` run on the
        // same drawing); a new drawing is composed unframed.
        let framing = stored
            .filter(|_| same_drawing)
            .and_then(|s| s.framing.clone());
        let framed = place::FramedDrawing::from_cleared(
            psm_illustrate::clear::Cleared {
                drawing: placing.cleared.unframed.drawing.clone(),
                silhouette: placing.cleared.unframed.silhouette.clone(),
            },
            framing.as_ref().map(place::drawing_frame).as_ref(),
        );
        let (placed, measured) = place::place_framed(
            &framed,
            guide,
            &lines,
            placing.spots,
            &place::model_parts_of(&lines, placing.found),
            &place::human_points(&human_text),
            &input.values,
        );
        // MV.4: the lines the measured values changed.
        for m in &measured {
            tracing::info!(target: LOG, "illustrator.measured run={} line={} kind={} model_px={} measured_px={}", run.id, m.line_id, m.kind, m.model_px.round() as i64, m.measured_px.round() as i64);
        }
        Ok(Some(ViewChange {
            row: Illustration {
                id: previous.map_or(0, |r| r.id),
                session_id: run.session_id,
                item_id: run.item_id,
                view_id: view.id,
                drawing_id: delivery.existing.then_some(drawing.id),
                source_photo_id: Some(self.job.photo_id),
                state: previous.map_or(IllustrationState::ToCheck, |r| r.state),
                // DI3.7: a draw or correct run needs approval again; a place run keeps it.
                approved: self.job.kind == RunKind::Place
                    && same_photo
                    && previous.is_some_and(|r| r.approved),
                reason: None,
                geometry: "{}".into(),
                human_points: human_text,
                // PC-8, for a view stored without a file: the values the questions were asked
                // with, so a line valued since is asked for when the view is composed.
                values_snapshot: json!(place::shown_values(guide, &lines, placing.asked_values))
                    .to_string(),
                webp_sha: previous.and_then(|r| r.webp_sha.clone()),
                file_format: previous.map_or(DeliveredFormat::Png, |r| r.file_format),
                sheet_key: previous.and_then(|r| r.sheet_key.clone()),
                changed_at: placing.now,
            },
            drawing: drawing.clone(),
            framing,
            marks: stored.map_or_else(|| json!({}), |s| s.marks.clone()),
            geometry: framed.unmap_geometry(&place::geometry_json(&placed)),
            lines,
            keeps_approval: false,
        }))
    }
}

/// What the views of one result are placed from.
struct Placing<'a> {
    delivery: &'a Delivery,
    drawing: &'a IllustrationDrawing,
    cleared: &'a place::FramedDrawing,
    guide: &'a DimensionGuide,
    spots: &'a SpotMap,
    found: &'a place::FoundParts,
    asked_values: &'a place::ValuesSnapshot,
    now: i64,
}
