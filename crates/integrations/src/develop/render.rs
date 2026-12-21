//! The native branch of the `render_output` job (book `10M` MC-ND10 §1–§3, MC-ND11 §2, MC-ND15
//! §3–§4; `10K` NS5; master plan §4.6): a natively developed photo's output is rendered from its
//! RAW, never from a master. The photo's current state is read when the row starts
//! (`DevelopService::output_start`: a pinned photo renders its stored recipe); the lane renders
//! it at purpose `output` (full size, one at a time); `render_frame` applies 10D MC-28 steps 2–8
//! to those pixels in memory with the metadata of the RAW's EXIF; the file is committed under
//! `<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg` with the engine identity recorded beside
//! it. No editing-provider call and no master file (MC-ND14 §3).

use super::DevelopRuntime;
use psm_core::{
    Error, Result,
    domain::{
        composition::{Composition, CompositionValues, Frame, OutputSlot},
        develop::{LanePurpose, Warp},
    },
    mechanisms::{
        composition::{default_rect, turned_frame},
        develop::hash12,
        perspective::perspective_frame,
    },
    ports::{
        clock::Clock,
        develop::DevelopLane,
        images::{OutputStore, uid12},
        store::Store,
    },
    services::{
        develop::{CLEANUP_OFF, DevelopService},
        export::{ExportService, NativeMade},
        readiness::ReadinessService,
    },
};
use psm_infra::imaging::{metadata, render::render_frame_extended};
use std::{path::Path, sync::Arc, time::Instant};

pub struct NativeOutputs {
    pub store: Arc<dyn Store>,
    pub develop: Arc<DevelopService>,
    pub lane: Arc<DevelopRuntime>,
    pub outputs: Arc<dyn OutputStore>,
    pub export: Arc<ExportService>,
    pub readiness: Arc<ReadinessService>,
    pub clock: Arc<dyn Clock>,
}

impl NativeOutputs {
    /// One native output of `(photo, slot)` for the export run `run_id`: rendered unless the
    /// file of the photo's current key is already there, then handed to the run. A render that
    /// fails fails the run (as a master render does).
    pub fn run(&self, job_id: i64, run_id: i64, photo_id: i64, slot: OutputSlot) -> Result<()> {
        match self.output(photo_id, slot) {
            Ok((dest, revision, made)) => self
                .export
                .native_output_ready(run_id, photo_id, slot, &dest, revision, made),
            Err(error) => {
                tracing::warn!(%error, job = job_id, photo_id, "native output render failed");
                self.export.output_failed(run_id, "render")
            }
        }
    }

    fn output(
        &self,
        photo_id: i64,
        slot: OutputSlot,
    ) -> Result<(std::path::PathBuf, i64, NativeMade)> {
        let photo = self.store.photo(photo_id)?;
        let composition = self.store.composition(photo_id)?;
        let mut start = self.develop.output_start(photo_id)?;
        let format = self.export.format();
        let uid = uid12(&photo.uid);
        let path_of = |render_key: &str| {
            self.outputs.native_path(
                &photo.raw_path,
                &uid,
                slot,
                hash12(render_key),
                composition.revision,
                &format.format_key(),
            )
        };
        let mut dest = path_of(&start.render_key);
        if !dest.is_file() {
            let started = Instant::now();
            let started_at = self.clock.now_ms();
            // MC-ND11 §2: the identity of the engine the render runs on is recorded with it.
            let engine = serde_json::to_string(&self.lane.identity()?)
                .map_err(|error| Error::InvalidData(error.to_string()))?;
            // NE16 (MC-ND13 §5): with a perspective the engine warps the full-size develop into
            // the perspective frame before its tonal stack; the framing below runs on that frame.
            let finished = match self.warp_of(photo_id, &composition)? {
                Some(warp) => self.lane.render_now_warp(
                    photo_id,
                    LanePurpose::Output,
                    start.spec.clone(),
                    warp,
                )?,
                None => self
                    .lane
                    .render_now(photo_id, LanePurpose::Output, start.spec.clone())?,
            };
            // SC4 (projection L6): an audit that failed during this render dropped the clean-up;
            // the pixels are the uncleaned frame, so the file is named with the "off" key.
            if start.spec.studio_cleanup != CLEANUP_OFF {
                let after = self.develop.output_start(photo_id)?;
                if after.spec.studio_cleanup == CLEANUP_OFF {
                    dest = path_of(&after.render_key);
                    start = after;
                }
            }
            // Projection L11: a photo without stored framing takes the default framing of the
            // finished frame (the RAW's oriented size).
            let values = composition.values().unwrap_or_else(|| {
                let frame = Frame {
                    w: i64::from(finished.width),
                    h: i64::from(finished.height),
                };
                CompositionValues {
                    kind: composition.kind,
                    shape: composition.shape,
                    orientation: composition.orientation,
                    quarter_turns: composition.quarter_turns,
                    flip: composition.flip,
                    straighten: composition.straighten,
                    rect: default_rect(
                        composition.kind,
                        composition.shape,
                        composition.orientation,
                        turned_frame(frame, composition.quarter_turns),
                    ),
                }
            });
            // Projection L6: the RAW's own EXIF through the same allowlist.
            let meta = metadata::read_master(Path::new(&photo.raw_path));
            let temp = dest.with_extension("jpg.render");
            let original = composition
                .frame()
                .filter(|_| composition.allowance != Default::default())
                .map(|frame| (frame, composition.allowance));
            let rendered =
                render_frame_extended(finished, original, &values, slot, &format, &meta, &temp)
                    .and_then(|_| self.outputs.commit(&dest, &temp))
                    .and_then(|_| self.outputs.record_engine(&dest, &engine));
            if let Err(error) = rendered {
                let _ = std::fs::remove_file(&temp);
                return Err(error);
            }
            if let Err(error) = self
                .readiness
                .record("output", self.clock.now_ms().saturating_sub(started_at))
            {
                tracing::warn!(%error, "native output timing not stored");
            }
            tracing::info!(
                photo_id,
                slot = ?slot,
                ms = started.elapsed().as_millis() as u64,
                "native output rendered"
            );
            if let Err(error) = self.outputs.prune(&photo.raw_path, &uid, &dest) {
                tracing::warn!(%error, "stale outputs not pruned");
            }
        }
        let made = NativeMade {
            render_key: start.render_key,
            adjusted: start.adjusted,
            engine: self.outputs.engine_of(&dest),
        };
        Ok((dest, composition.revision, made))
    }

    /// The output's warp (MC-ND13 §4–§5): `H` and the perspective frame's size from the stored
    /// perspective, the RAW's oriented size and its `f35`; `None` without a perspective.
    fn warp_of(&self, photo_id: i64, composition: &Composition) -> Result<Option<Warp>> {
        let Some(perspective) = &composition.perspective else {
            return Ok(None);
        };
        let mut info = None;
        self.store.transaction(&mut |tx| {
            info = tx.photo_develop(photo_id)?.and_then(|row| row.raw_info);
            Ok(())
        })?;
        let info = info.ok_or(Error::FrameUnknown)?;
        let source = Frame {
            w: i64::from(info.width),
            h: i64::from(info.height),
        };
        let pf =
            perspective_frame(perspective, source, info.f35).ok_or(Error::PerspectiveInvalid)?;
        Ok(Some(Warp {
            h: pf.h,
            width: pf.frame.w as u32,
            height: pf.frame.h as u32,
        }))
    }
}
