//! After the run (master plan illustrator §5 DI5.6–DI5.8, IS1–IS5, KG.1–KG.2): the strip's
//! data, the card actions, the redraws that need no call (values, points), the source change,
//! corrections and "Keep as guide". Each change commits in one transaction and is followed by
//! one `IllustrationsChanged` (IS8).

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use chrono::TimeZone;
use psm_core::{
    Error, Result,
    domain::{
        composition::CompositionValues,
        dimension_guide::{DimensionGuide, GuideLine},
        illustration::{
            DeliveredFormat, DrawingSource, Illustration, IllustrationDrawing, IllustrationState,
        },
    },
    events::AppEvent,
    ports::store::Store,
    services::template_placement::session_view_at,
};
use psm_illustrate::{
    clear::Cleared,
    encode::webp_lossless,
    layer::DrawnLine,
    lines::{Ends, LineSpec, NormEnds, PartsPlacement, Placement, Rule, place_parts},
    spots::{PartsAnswer, SpotAnswer, SpotMap, accept, accept_parts},
};
use rusqlite::{OptionalExtension, params};

use super::{
    IllustratorJob, LOG, RunKind,
    api::{
        CardLine, DrawingFrameView, IllustrationCard, IllustrationsView, KeepResult, PlaceLine,
        PlaceView, StyleExample,
    },
    config::ExportShape,
    example,
    files::{GuideFiles, IllustrationFiles},
    place,
    run::views_of_photo,
    sheet_plan::ViewWait,
    sizes::SessionSizes,
    trigger::{Queued, job_of, open_runs},
};
use crate::{
    domain::{RunState, Stage},
    images::source,
    service::ResearchService,
    store::{self, DrawingChange, db},
};

/// DI5.8: how many of `started` (ms) fall on the local calendar date of `now_ms` in `tz`.
pub fn corrections_on_day<Tz: TimeZone>(started: &[i64], now_ms: i64, tz: &Tz) -> u32 {
    let day = |ms: i64| tz.timestamp_millis_opt(ms).single().map(|t| t.date_naive());
    let today = day(now_ms);
    started
        .iter()
        .filter(|ms| today.is_some() && day(**ms) == today)
        .count() as u32
}

fn refused() -> Error {
    Error::IllustrationActionRefused
}

fn accepted(queued: Queued) -> Result<()> {
    match queued {
        Queued::Queued(_) => Ok(()),
        Queued::Busy { running } => Err(Error::IllustrationBusy {
            state: if running { "drawing" } else { "waiting" }.into(),
        }),
    }
}

/// DS6 (MC-DI12): a view's wait as the card and a refused action say it: the state's name and the
/// missing measurements' names.
fn wait_words(
    guide: &DimensionGuide,
    labels: &HashMap<String, String>,
    wait: &ViewWait,
) -> (&'static str, Vec<String>) {
    match wait {
        ViewWait::NotSet => ("not_set_up", Vec::new()),
        ViewWait::TooManyLines => ("too_many_lines", Vec::new()),
        ViewWait::WaitingForShot(_) => ("waiting", Vec::new()),
        ViewWait::WaitingForValues(keys) => (
            "waiting_values",
            guide
                .dimensions
                .iter()
                .filter(|d| keys.contains(&d.attribute_key))
                .map(|d| place::dimension_name(guide, d.id, labels))
                .collect(),
        ),
    }
}

fn state_name(state: IllustrationState) -> String {
    store::name_of(&state)
}

fn pure_beside_switch(old: &serde_json::Value, new: &serde_json::Value) -> bool {
    let (Some(old), Some(new)) = (old.as_array(), new.as_array()) else {
        return false;
    };
    if old.len() != new.len()
        || old
            .iter()
            .zip(new)
            .any(|(a, b)| a["line_id"] != b["line_id"])
    {
        return false;
    }
    let mut switched = false;
    for (a, b) in old.iter().zip(new) {
        if a["dimension_id"] != b["dimension_id"]
            || place::side_free(&a["spec"]) != place::side_free(&b["spec"])
        {
            return false;
        }
        if a["spec"]["beside"] != b["spec"]["beside"] {
            switched = true;
        }
    }
    switched
}

impl ResearchService {
    pub(crate) fn field_labels(&self) -> Result<HashMap<String, String>> {
        Ok(
            psm_core::services::dimension_guide::DimensionGuideService::new(self.store.as_ref())
                .fields()?
                .into_iter()
                .map(|f| (f.key, f.label))
                .collect(),
        )
    }
    pub(crate) fn illustration_files(&self) -> IllustrationFiles {
        IllustrationFiles::new(&self.data_dir)
    }

    fn illustration_row(&self, id: i64) -> Result<Illustration> {
        self.store
            .research_transaction(|tx| store::illustration(tx.conn(), id))?
            .ok_or_else(|| Error::NotFound(format!("illustration {id}")))
    }

    fn drawing_row(&self, row: &Illustration) -> Result<Option<IllustrationDrawing>> {
        let Some(drawing_id) = row.drawing_id else {
            return Ok(None);
        };
        self.store
            .research_transaction(|tx| store::drawing(tx.conn(), drawing_id))
    }

    /// FR.6 (UCe): the view's drawing through the one loading point, with its stored framing.
    fn framed_of(
        &self,
        row: &Illustration,
        drawing: &IllustrationDrawing,
    ) -> Result<place::FramedDrawing> {
        let framing = self.store.research_transaction(|tx| {
            place::stored_framing(tx.conn(), row.session_id, row.view_id)
        })?;
        place::framed_drawing(
            &self.illustration_files().png_path(&drawing.drawing_sha),
            framing.as_ref().map(place::drawing_frame).as_ref(),
        )
    }

    /// GS.6: the session's effective guide.
    fn guide_of_session(&self, session_id: i64) -> Result<DimensionGuide> {
        self.effective_guide(session_id)
    }

    /// DS6 (MC-DI12 "By hand"): refuses an action that would draw a view without a size. Only the
    /// size is asked: a sized view without a photo stays choosable (§30.4).
    fn sized_or_refused(
        &self,
        guide: &DimensionGuide,
        session_id: i64,
        item_id: i64,
        view_id: i64,
    ) -> Result<()> {
        let sizes = self.session_sizes(guide, session_id, item_id)?;
        let Some(wait) = sizes.wait(view_id) else {
            return Ok(());
        };
        let (state, names) = wait_words(guide, &self.field_labels()?, wait);
        Err(Error::ViewNotReady {
            state: state.to_owned(),
            names,
        })
    }

    fn row_sized_or_refused(&self, row: &Illustration) -> Result<()> {
        let guide = self.guide_of_session(row.session_id)?;
        self.sized_or_refused(&guide, row.session_id, row.item_id, row.view_id)
    }

    /// DS6 (MC-DI5 note 2026-12-24): whether a queued run must wait: its photo has views and none
    /// of them can be drawn now.
    pub(crate) fn illustrate_waits(&self, run: &store::RunRow) -> Result<bool> {
        let Some(job) = job_of(run) else {
            return Ok(false);
        };
        let guide = self.guide_of_session(run.session_id)?;
        let views = views_of_photo(self, &guide, run.session_id, job.photo_id)?;
        let sizes = self.session_sizes(&guide, run.session_id, run.item_id)?;
        Ok(!views.is_empty() && !sizes.startable(&views.iter().collect::<Vec<_>>()))
    }

    fn illustrations_changed(&self, session_id: i64) {
        self.events
            .emit(AppEvent::IllustrationsChanged { session_id });
    }

    /// Removes the files of `shas` no row uses any more (MC-DI13): a `.png` may be a delivered
    /// file or a drawing layer, so it goes only when the sha is neither (`store::sha_in_use`).
    fn forget_files(&self, shas: &[String]) -> Result<()> {
        let files = self.illustration_files();
        let unused: Vec<String> = self.store.research_transaction(|tx| {
            let mut out = Vec::new();
            for sha in shas {
                if !store::sha_in_use(tx.conn(), sha)? {
                    out.push(sha.clone());
                }
            }
            Ok(out)
        })?;
        for sha in unused {
            files.remove_unused(&sha);
        }
        Ok(())
    }

    /// Writes a recomposed row (one transaction), drops the replaced WebP, logs and emits.
    fn store_redrawn(
        &self,
        row: &Illustration,
        lines: &[GuideLine],
        shape: ExportShape,
        old_webp: Option<String>,
        reason: &str,
        marks_override: Option<&serde_json::Value>,
    ) -> Result<()> {
        self.store.research_transaction(|tx| {
            store::put_illustration(tx.conn(), row, DrawingChange::Redrawn)?;
            let marks = match marks_override {
                Some(m) => m.clone(),
                None => place::stored_not_on_piece(tx.conn(), row.session_id, row.view_id)?,
            };
            place::store_not_on_piece(
                tx.conn(),
                row.session_id,
                row.view_id,
                &place::kept_not_on_piece(&marks, lines),
            )?;
            // GS.7: the lines this compose drew.
            place::store_lines_snapshot(
                tx.conn(),
                row.session_id,
                row.view_id,
                &place::lines_snapshot(lines),
            )?;
            place::store_export_shape(tx.conn(), row.session_id, row.view_id, shape)?;
            // LA6 (f): the layout this WebP was composed with.
            place::store_layout_version(
                tx.conn(),
                row.session_id,
                row.view_id,
                place::LAYOUT_VERSION,
            )
        })?;
        if let Some(old) = old_webp.filter(|old| row.webp_sha.as_deref() != Some(old.as_str())) {
            self.forget_files(&[old])?;
        }
        tracing::info!(
            target: LOG,
            "illustrator.redrawn illustration={} reason={reason} calls=0",
            row.id
        );
        Ok(())
    }

    /// The model's accepted spots and parts for the photo's drawing: the latest `spots` answer
    /// of an `illustrate` run of (session, photo) that has any (each kind on its own).
    fn latest_spots(
        &self,
        session_id: i64,
        photo_id: i64,
        cleared: &Cleared,
    ) -> Result<(SpotMap, place::FoundParts)> {
        let (answers, parts) = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut runs = store::illustrate_runs(conn, Some(session_id))?;
            runs.retain(|r| job_of(r).is_some_and(|j| j.photo_id == photo_id));
            runs.sort_by_key(|r| std::cmp::Reverse(r.id));
            let mut answers: Vec<SpotAnswer> = Vec::new();
            let mut parts: Vec<PartsAnswer> = Vec::new();
            for run in runs {
                if let Some(output) = store::output(conn, run.id, Stage::Spots.as_str(), "spots")? {
                    let value: serde_json::Value =
                        serde_json::from_str(&output.output).unwrap_or_default();
                    if answers.is_empty() {
                        answers =
                            serde_json::from_value(value["answers"].clone()).unwrap_or_default();
                    }
                    if parts.is_empty() {
                        parts = serde_json::from_value(value["parts"].clone()).unwrap_or_default();
                    }
                    if !answers.is_empty() && !parts.is_empty() {
                        break;
                    }
                }
            }
            Ok((answers, parts))
        })?;
        Ok((
            accept(&cleared.silhouette, &answers),
            accept_parts(&cleared.silhouette, &parts),
        ))
    }

    fn latest_example(
        &self,
        session_id: i64,
        photo_id: i64,
        cleared: &Cleared,
        lines: &[example::Line],
    ) -> Result<SpotMap> {
        let answers = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut runs = store::illustrate_runs(conn, Some(session_id))?;
            runs.retain(|r| job_of(r).is_some_and(|j| j.photo_id == photo_id));
            runs.sort_by_key(|r| std::cmp::Reverse(r.id));
            for run in runs {
                if let Some(output) =
                    store::output(conn, run.id, Stage::Example.as_str(), "example")?
                {
                    let value: serde_json::Value =
                        serde_json::from_str(&output.output).unwrap_or_default();
                    let answers: Vec<example::Answer> =
                        serde_json::from_value(value["answers"].clone()).unwrap_or_default();
                    if !answers.is_empty() {
                        return Ok(answers);
                    }
                }
            }
            Ok(Vec::new())
        })?;
        Ok(example::accept(&cleared.silhouette, lines, &answers))
    }

    /// The model parts to place a view's parts lines with on a recompose: the ones the stored
    /// geometry keeps (LC7 (c): dropped ones stay dropped), else the latest answer's for the
    /// line's `(part, side)`.
    fn model_parts(
        row: &Illustration,
        lines: &[GuideLine],
        found: &place::FoundParts,
    ) -> place::ModelParts {
        let stored = place::stored_model_parts(&row.geometry);
        let mut out = place::model_parts_of(lines, found);
        for (id, parts) in stored {
            match parts {
                Some(parts) => {
                    out.insert(id, parts);
                }
                None => {
                    out.remove(&id);
                }
            }
        }
        out
    }

    /// The model's answers for a view's drawing, accepted on the unframed layer (FR.6 (1)): the
    /// latest spots and example answers of its photo, and the model parts the stored geometry
    /// keeps (else the latest answer's).
    fn answers_of(
        &self,
        row: &Illustration,
        drawing: &IllustrationDrawing,
        guide: &DimensionGuide,
        lines: &[GuideLine],
        framed: &place::FramedDrawing,
    ) -> Result<(SpotMap, place::ModelParts)> {
        let (mut spots, found) =
            self.latest_spots(row.session_id, drawing.source_photo_id, &framed.unframed)?;
        let views = guide
            .views
            .iter()
            .find(|v| v.id == row.view_id)
            .cloned()
            .into_iter()
            .collect::<Vec<_>>();
        let examples = example::lines_for(
            self,
            guide,
            &views,
            std::slice::from_ref(row),
            drawing.source_photo_id,
        )?;
        spots.extend(self.latest_example(
            row.session_id,
            drawing.source_photo_id,
            &framed.unframed,
            &examples,
        )?);
        Ok((spots, Self::model_parts(row, lines, &found)))
    }

    /// The row recomposed from its drawing with `placed` and the values of now.
    fn recomposed(
        &self,
        row: &Illustration,
        guide: &DimensionGuide,
        lines: &[GuideLine],
        drawing: &IllustrationDrawing,
        framed: &place::FramedDrawing,
        placed: &[(LineSpec, place::Placed)],
    ) -> Result<(Illustration, ExportShape)> {
        let marks = self.store.research_transaction(|tx| {
            place::stored_not_on_piece(tx.conn(), row.session_id, row.view_id)
        })?;
        self.recomposed_with_marks(row, guide, lines, drawing, framed, placed, &marks)
    }

    #[allow(clippy::too_many_arguments)] // NV4: the marks are passed when an action changes them.
    fn recomposed_with_marks(
        &self,
        row: &Illustration,
        guide: &DimensionGuide,
        lines: &[GuideLine],
        drawing: &IllustrationDrawing,
        framed: &place::FramedDrawing,
        placed: &[(LineSpec, place::Placed)],
        marks: &serde_json::Value,
    ) -> Result<(Illustration, ExportShape)> {
        let shape = self.illustrator_settings().export.shape;
        let keys: Vec<String> = lines
            .iter()
            .flat_map(|l| place::line_keys(guide, l))
            .collect();
        let (values, lengths) = self.store.research_transaction(|tx| {
            Ok((
                place::values_now(tx, row.item_id, &keys)?,
                place::unit_lengths(tx, &keys)?,
            ))
        })?;
        let marked = place::not_on_piece_lines(guide, lines, marks);
        let mut labelled = guide.clone();
        let fields =
            psm_core::services::dimension_guide::DimensionGuideService::new(self.store.as_ref())
                .fields()?;
        for dimension in &mut labelled.dimensions {
            if dimension.label.is_none() {
                dimension.label = fields
                    .iter()
                    .find(|f| f.key == dimension.attribute_key)
                    .map(|f| f.label.clone());
            }
        }
        let composed = place::compose_framed(
            &labelled, lines, drawing, framed, placed, &values, &lengths, shape, &marked,
        );
        let mut out = row.clone();
        out.state = composed.state;
        out.reason = composed.reason;
        out.geometry = composed.geometry;
        // The old composition delivers a WebP, not on the sheet (MC-DI13).
        out.file_format = DeliveredFormat::Webp;
        out.sheet_key = None;
        // DS6 (M-DI14): a view that waits gets no file; it is composed once it can be sized, with
        // the values its file last showed still to compare against.
        let sizes = self.session_sizes(guide, row.session_id, row.item_id)?;
        if sizes.held(row.view_id, Some(row)) {
            out.webp_sha = None;
        } else {
            out.values_snapshot = composed.values_snapshot;
            out.webp_sha = Some(
                self.illustration_files()
                    .put_delivered(&composed.webp, out.file_format)?,
            );
        }
        out.changed_at = self.clock.now_ms();
        Ok((out, shape))
    }

    /// GS.7: whether the view's effective lines differ from those of the illustration's last
    /// compose (`''`, written before IC2, counts as equal).
    fn lines_differ(&self, row: &Illustration, lines: &[GuideLine]) -> Result<bool> {
        let stored = self.store.research_transaction(|tx| {
            place::stored_lines_snapshot(tx.conn(), row.session_id, row.view_id)
        })?;
        Ok(!stored.is_empty() && stored != place::lines_snapshot(lines))
    }

    /// GS.7 (b): every delivered illustration whose view's effective lines changed (the set in
    /// use changed) has its lines placed again on the stored drawing (rule lines on the
    /// silhouette, a `spots` line from its human points or the spots already answered for the
    /// drawing) and its WebP recomposed with no call, approval kept. When a `spots` line has
    /// neither, one `place` run is queued (DI4's spots call) and the snapshot is written then, so
    /// the scan never queues it again. With `illustrator.auto` off nothing is queued (08D §5.2):
    /// the view is recomposed with that spot unplaced (`needs_points`) and its snapshot written.
    /// PD1 (c): the `place` run needs `may_queue` (`auto` on and the session not published);
    /// without it the view is handled as with `auto` off. Returns (whether any illustration
    /// changed, whether a `place` run was withheld only because the session is published). DS6: a
    /// view that waits is left as it is; its drawing without a file is composed once it is sized.
    pub(crate) fn redraw_lines(
        &self,
        session_id: i64,
        item_id: i64,
        guide: &DimensionGuide,
        sizes: &SessionSizes,
        may_queue: bool,
        published: bool,
    ) -> Result<(bool, bool)> {
        let rows = self
            .store
            .research_transaction(|tx| store::illustrations(tx.conn(), session_id))?;
        let mut changed = false;
        let mut withheld = false;
        for row in rows {
            if (row.webp_sha.is_none() && row.drawing_id.is_none())
                || sizes.held(row.view_id, Some(&row))
                || !matches!(
                    row.state,
                    IllustrationState::ToCheck
                        | IllustrationState::NeedsCheck
                        | IllustrationState::NeedsPoints
                )
                || !guide.views.iter().any(|v| v.id == row.view_id)
            {
                continue;
            }
            let lines = place::view_lines(guide, row.view_id);
            if !self.lines_differ(&row, &lines)? {
                continue;
            }
            let old_snapshot = self.store.research_transaction(|tx| {
                place::stored_lines_snapshot(tx.conn(), session_id, row.view_id)
            })?;
            let old_lines: serde_json::Value =
                serde_json::from_str(&old_snapshot).unwrap_or_default();
            let new_lines: serde_json::Value =
                serde_json::from_str(&place::lines_snapshot(&lines)).unwrap_or_default();
            if published && pure_beside_switch(&old_lines, &new_lines) {
                continue;
            }
            let Some(drawing) = self.drawing_row(&row)? else {
                continue;
            };
            let framed = self.framed_of(&row, &drawing)?;
            let (mut spots, found) =
                self.latest_spots(session_id, drawing.source_photo_id, &framed.unframed)?;
            let human = place::human_points(&row.human_points);
            let values = self.values_of(&row, guide, &lines)?;
            let marks = self.store.research_transaction(|tx| {
                place::stored_not_on_piece(tx.conn(), session_id, row.view_id)
            })?;
            let marked = place::not_on_piece_lines(guide, &lines, &marks);
            let counted = place::counted_lines(guide, &lines, &values, &marked);
            let view = guide
                .views
                .iter()
                .find(|v| v.id == row.view_id)
                .cloned()
                .into_iter()
                .collect::<Vec<_>>();
            let examples = example::lines_for(
                self,
                guide,
                &view,
                std::slice::from_ref(&row),
                drawing.source_photo_id,
            )?;
            spots.extend(self.latest_example(
                session_id,
                drawing.source_photo_id,
                &framed.unframed,
                &examples,
            )?);
            let changed_examples = examples
                .iter()
                .filter(|l| {
                    let old = old_lines
                        .as_array()
                        .and_then(|rows| rows.iter().find(|old| old["line_id"] == l.line.id));
                    old.is_none_or(|old| {
                        place::side_free(&old["spec"])
                            != place::side_free(
                                &serde_json::to_value(&l.line.spec).unwrap_or_default(),
                            )
                    })
                })
                .map(|l| l.line.id)
                .collect::<Vec<_>>();
            for id in &changed_examples {
                spots.remove(&format!("example:{id}:a"));
                spots.remove(&format!("example:{id}:b"));
            }
            let parts = Self::model_parts(&row, &lines, &found);
            // XC.4: an `example` line is asked again only when its own spec changed (its ends
            // or their words); one an earlier call did not find stays "needs points" through
            // the edits of the view's other lines. NV2 (a): only a line that counts is asked.
            let unanswered = changed_examples
                .iter()
                .any(|id| counted.iter().any(|l| l.id == *id))
                || place::needed_spots(&counted, &human)
                    .into_iter()
                    .any(|name| !spots.contains_key(&name))
                || place::parts_questions(guide, &counted, &human, &values)
                    .iter()
                    .any(|q| {
                        counted.iter().any(|l| {
                            let spec = place::line_spec(l);
                            matches!(&spec.rule, Rule::Parts { part, .. } if *part == q.name)
                                && spec.side == q.side
                                && !parts.contains_key(&spec.id)
                        })
                    });
            // 08D §5.2: with `auto` off nothing starts a run; the view is recomposed below with
            // no call, the unanswered spot left unplaced (`needs_points` "Show where …", Place
            // points on the card), and its snapshot written so value redraws (DI5.7) go on.
            // PD1 (c): a published session is handled the same way (no automatic run).
            if unanswered && !may_queue && self.illustrator_settings().auto {
                withheld = true;
            }
            if unanswered && may_queue {
                self.store.research_transaction(|tx| {
                    place::store_lines_snapshot(
                        tx.conn(),
                        session_id,
                        row.view_id,
                        &place::lines_snapshot(&lines),
                    )
                })?;
                self.queue_illustrate(
                    session_id,
                    item_id,
                    IllustratorJob {
                        photo_id: drawing.source_photo_id,
                        kind: RunKind::Place,
                        note: None,
                    },
                )?;
                continue;
            }
            let placed =
                place::place_framed(&framed, guide, &lines, &spots, &parts, &human, &values).0;
            let (redrawn, shape) =
                self.recomposed(&row, guide, &lines, &drawing, &framed, &placed)?;
            self.store_redrawn(&redrawn, &lines, shape, row.webp_sha.clone(), "lines", None)?;
            changed = true;
        }
        Ok((changed, withheld))
    }

    /// The values of now of a view's lines.
    fn values_of(
        &self,
        row: &Illustration,
        guide: &DimensionGuide,
        lines: &[GuideLine],
    ) -> Result<place::ValuesSnapshot> {
        let keys: Vec<String> = lines
            .iter()
            .flat_map(|l| place::line_keys(guide, l))
            .collect();
        self.store
            .research_transaction(|tx| place::values_now(tx, row.item_id, &keys))
    }

    /// DI5.7: every delivered illustration of the session whose shown values changed is
    /// recomposed from its stored drawing and geometry (no call). LC7 (c): when the number of
    /// entries of a parts line changed, that line's stored model parts are dropped and, if
    /// `may_queue` (`auto` on and the session not published) and some part has no human points,
    /// one `place` run is queued (the spots call with the parts question); otherwise the view is
    /// recomposed with that line placed from human points or left unplaced. Returns (whether any
    /// illustration changed, whether a `place` run was withheld only because the session is
    /// published). DS6: as `redraw_lines` for a view that waits.
    pub(crate) fn redraw_values(
        &self,
        session_id: i64,
        item_id: i64,
        guide: &DimensionGuide,
        sizes: &SessionSizes,
        may_queue: bool,
    ) -> Result<(bool, bool)> {
        let (rows, open) = self.store.research_transaction(|tx| {
            Ok((
                store::illustrations(tx.conn(), session_id)?,
                open_runs(tx.conn(), Some(session_id))?,
            ))
        })?;
        let busy: HashSet<i64> = open
            .iter()
            .filter_map(|r| job_of(r).map(|j| j.photo_id))
            .collect();
        let mut changed = false;
        let mut withheld = false;
        for row in rows {
            if (row.webp_sha.is_none() && row.drawing_id.is_none())
                || sizes.held(row.view_id, Some(&row))
                || !matches!(
                    row.state,
                    IllustrationState::ToCheck
                        | IllustrationState::NeedsCheck
                        | IllustrationState::NeedsPoints
                )
            {
                continue;
            }
            // GS.7 (c): a view the set in use leaves out keeps its illustration as it is.
            if !guide.views.iter().any(|v| v.id == row.view_id) {
                continue;
            }
            let Some(drawing) = self.drawing_row(&row)? else {
                continue;
            };
            let lines = place::view_lines(guide, row.view_id);
            // A published side switch stays pending until another change needs a composition.
            if self.lines_differ(&row, &lines)? {
                let old = self.store.research_transaction(|tx| {
                    place::stored_lines_snapshot(tx.conn(), session_id, row.view_id)
                })?;
                let old: serde_json::Value = serde_json::from_str(&old).unwrap_or_default();
                let new: serde_json::Value =
                    serde_json::from_str(&place::lines_snapshot(&lines)).unwrap_or_default();
                if !pure_beside_switch(&old, &new) {
                    continue;
                }
            }
            let now = self.values_of(&row, guide, &lines)?;
            let shown = place::shown_values(guide, &lines, &now);
            let stored: place::ValuesSnapshot =
                serde_json::from_str(&row.values_snapshot).unwrap_or_default();
            // DS6 (PC-8): a drawing stored without a file while its view waited is composed now.
            if shown == stored && row.webp_sha.is_some() {
                continue;
            }
            // A run of this drawing's photo is on its way; it composes the values of then.
            if busy.contains(&drawing.source_photo_id) {
                continue;
            }
            let human = place::human_points(&row.human_points);
            let marks = self.store.research_transaction(|tx| {
                place::stored_not_on_piece(tx.conn(), session_id, row.view_id)
            })?;
            let marked = place::not_on_piece_lines(guide, &lines, &marks);
            let old_placed = place::placements_from_geometry(&row.geometry, &lines);
            let view = guide
                .views
                .iter()
                .find(|v| v.id == row.view_id)
                .cloned()
                .into_iter()
                .collect::<Vec<_>>();
            let examples = example::lines_for(
                self,
                guide,
                &view,
                std::slice::from_ref(&row),
                drawing.source_photo_id,
            )?;
            let newly_counted = lines.iter().zip(&old_placed).any(|(line, (_, placement))| {
                if !place::counts(guide, line, &now, &marked)
                    || place::has_value(guide, line, &stored)
                    || placement.is_placed()
                    || human.contains_key(&line.id.to_string())
                {
                    return false;
                }
                match place::line_spec(line).rule {
                    Rule::Spots { .. } => {
                        !place::needed_spots(std::slice::from_ref(line), &human).is_empty()
                    }
                    Rule::Example => examples.iter().any(|e| e.line.id == line.id),
                    _ => false,
                }
            });
            let recounted: Vec<&GuideLine> = lines
                .iter()
                .filter(|l| matches!(place::line_spec(l).rule, Rule::Parts { .. }))
                .filter(|l| {
                    place::part_count(guide, l, &now) != place::part_count(guide, l, &stored)
                })
                .collect();
            let framed = self.framed_of(&row, &drawing)?;
            // LA6 (g): a line without stored geometry (a sum line the update added) by its rule.
            let mut placed =
                place::settled_framed(&row.geometry, &framed, guide, &lines, &human, &now);
            if newly_counted {
                if may_queue {
                    self.queue_illustrate(
                        session_id,
                        item_id,
                        IllustratorJob {
                            photo_id: drawing.source_photo_id,
                            kind: RunKind::Place,
                            note: None,
                        },
                    )?;
                    continue;
                }
                if self.illustrator_settings().auto {
                    withheld = true;
                }
            }
            if !recounted.is_empty() {
                let ask = recounted.iter().any(|l| {
                    let m = place::part_count(guide, l, &now);
                    place::part_humans(&human, &l.id.to_string(), m)
                        .iter()
                        .any(Option::is_none)
                });
                if ask && may_queue {
                    self.queue_illustrate(
                        session_id,
                        item_id,
                        IllustratorJob {
                            photo_id: drawing.source_photo_id,
                            kind: RunKind::Place,
                            note: None,
                        },
                    )?;
                    continue;
                }
                if ask && self.illustrator_settings().auto {
                    withheld = true;
                }
                // LC7 (c), invariant LC7: no model part of the old count is kept.
                let framed_human = framed.map_human(&human);
                for (line, (spec, slot)) in lines.iter().zip(placed.iter_mut()) {
                    if !recounted.iter().any(|l| l.id == line.id) {
                        continue;
                    }
                    let m = place::part_count(guide, line, &now);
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
            }
            let (mut redrawn, shape) =
                self.recomposed(&row, guide, &lines, &drawing, &framed, &placed)?;
            if row.state != IllustrationState::NeedsPoints
                && redrawn.state == IllustrationState::NeedsPoints
            {
                redrawn.approved = false;
            }
            self.store_redrawn(
                &redrawn,
                &lines,
                shape,
                row.webp_sha.clone(),
                "values",
                None,
            )?;
            changed = true;
        }
        Ok((changed, withheld))
    }

    /// Reframe settled, unpublished drawings from their saved geometry without a model call.
    pub(crate) fn redraw_shape(
        &self,
        session_id: i64,
        guide: &DimensionGuide,
        sizes: &SessionSizes,
        shape: ExportShape,
    ) -> Result<bool> {
        let (rows, open) = self.store.research_transaction(|tx| {
            Ok((
                store::illustrations(tx.conn(), session_id)?,
                open_runs(tx.conn(), Some(session_id))?,
            ))
        })?;
        let busy: HashSet<i64> = open
            .iter()
            .filter_map(|r| job_of(r).map(|j| j.photo_id))
            .collect();
        let mut changed = false;
        for row in rows {
            if row.webp_sha.is_none()
                || sizes.held(row.view_id, Some(&row))
                || !matches!(
                    row.state,
                    IllustrationState::ToCheck
                        | IllustrationState::NeedsCheck
                        | IllustrationState::NeedsPoints
                )
            {
                continue;
            }
            if !guide.views.iter().any(|v| v.id == row.view_id) {
                continue;
            }
            let Some(drawing) = self.drawing_row(&row)? else {
                continue;
            };
            if busy.contains(&drawing.source_photo_id) {
                continue;
            }
            let lines = place::view_lines(guide, row.view_id);
            if self.lines_differ(&row, &lines)? {
                continue;
            }
            let (stored, layout) = self.store.research_transaction(|tx| {
                Ok((
                    place::stored_export_shape(tx.conn(), session_id, row.view_id)?,
                    place::stored_layout_version(tx.conn(), session_id, row.view_id)?,
                ))
            })?;
            // LA6 (g)-(h): also a drawing composed in an older layout, once.
            let reason = if stored != Some(shape) {
                "shape"
            } else if place::layout_outdated(layout.unwrap_or(0), row.state) {
                "layout"
            } else {
                continue;
            };
            let attempt = (|| {
                let framed = self.framed_of(&row, &drawing)?;
                let human = place::human_points(&row.human_points);
                let values = self.values_of(&row, guide, &lines)?;
                let placed =
                    place::settled_framed(&row.geometry, &framed, guide, &lines, &human, &values);
                let (redrawn, actual) =
                    self.recomposed(&row, guide, &lines, &drawing, &framed, &placed)?;
                self.store_redrawn(&redrawn, &lines, actual, row.webp_sha.clone(), reason, None)
            })();
            match attempt {
                Ok(()) => changed = true,
                Err(error) => {
                    tracing::warn!(target: LOG, "illustrator.reshape_skipped illustration={} error={error}", row.id)
                }
            }
        }
        Ok(changed)
    }

    /// DI5.6: views whose source photo (`view_sources`: view → photo) is no longer the photo of
    /// their drawing → `out_of_date`, approval and human points cleared. Returns whether any
    /// changed.
    pub(crate) fn mark_out_of_date(
        &self,
        session_id: i64,
        guide: &DimensionGuide,
        sources: &HashMap<i64, Option<i64>>,
    ) -> Result<bool> {
        let now = self.clock.now_ms();
        let marked = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut marked = Vec::new();
            for mut row in store::illustrations(conn, session_id)? {
                if matches!(
                    row.state,
                    IllustrationState::Removed | IllustrationState::OutOfDate
                ) {
                    continue;
                }
                if !guide.views.iter().any(|v| v.id == row.view_id) {
                    continue;
                }
                let current = sources.get(&row.view_id).copied().flatten();
                if current == row.source_photo_id {
                    continue;
                }
                row.state = IllustrationState::OutOfDate;
                row.approved = false;
                row.human_points = "{}".into();
                row.changed_at = now;
                store::put_illustration(conn, &row, DrawingChange::Redrawn)?;
                marked.push((row.view_id, current));
            }
            Ok(marked)
        })?;
        for (view, photo) in &marked {
            tracing::info!(
                target: LOG,
                "illustrator.out_of_date session={session_id} view={view} photo={}",
                photo.map_or_else(|| "none".to_owned(), |p| p.to_string())
            );
        }
        Ok(!marked.is_empty())
    }

    // ---- IS1 ---------------------------------------------------------------------------------

    /// IS1, with DS4's line: `illustrator.listed session= cards= ms=` once per call.
    pub fn illustrations_list(&self, session_id: i64) -> Result<IllustrationsView> {
        let started = std::time::Instant::now();
        let view = self.illustrations_list_of(session_id)?;
        tracing::info!(
            target: LOG,
            "illustrator.listed session={session_id} cards={} ms={}",
            view.cards.len(),
            started.elapsed().as_millis()
        );
        Ok(view)
    }

    fn illustrations_list_of(&self, session_id: i64) -> Result<IllustrationsView> {
        let settings = self.illustrator_settings();
        let mut empty = IllustrationsView {
            needs_approval: settings.needs_approval,
            item_type: String::new(),
            cards: Vec::new(),
        };
        let Some(item_id) = self.session_item(session_id)? else {
            return Ok(empty);
        };
        let guide = self.guide_of_session(session_id)?;
        empty.item_type = guide.item_type.clone();
        let (rows, open, drawings, taps, approved_by) = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let rows = store::illustrations(conn, session_id)?;
            let approved_by: HashMap<i64, Option<String>> = {
                let mut stmt = conn
                    .prepare("SELECT id,approved_by FROM illustrations WHERE session_id=?1")
                    .map_err(db)?;
                stmt.query_map([session_id], |r| Ok((r.get(0)?, r.get(1)?)))
                    .map_err(db)?
                    .collect::<rusqlite::Result<_>>()
                    .map_err(db)?
            };
            let mut drawings = HashMap::new();
            for row in &rows {
                if let Some(id) = row.drawing_id
                    && let Some(d) = store::drawing(conn, id)?
                {
                    drawings.insert(id, d);
                }
            }
            // TP3: the valid taps of the session's photos (a stale one is not shown).
            let taps = store::session_piece_taps(conn, session_id)?;
            Ok((
                rows,
                open_runs(conn, Some(session_id))?,
                drawings,
                taps,
                approved_by,
            ))
        })?;
        if guide.views.is_empty() && rows.is_empty() {
            return Ok(empty);
        }
        let template = session_view_at(self.store.as_ref(), self.clock.now_ms(), session_id)?;
        let sources = self.view_sources(session_id, &guide)?;
        let chosen = self.chosen_shots(session_id)?;
        let line = self.illustrate_line()?;
        let files = self.illustration_files();
        // LC7 (e): the values of now of every line's field, and each field's label.
        let keys: Vec<String> = guide
            .lines
            .iter()
            .flat_map(|l| place::line_keys(&guide, l))
            .collect();
        let values = self
            .store
            .research_transaction(|tx| place::values_now(tx, item_id, &keys))?;
        let labels = self.field_labels()?;
        let sizes = self.session_sizes(&guide, session_id, item_id)?;
        let mut cards = Vec::new();
        for view in &guide.views {
            let container = view
                .container_id
                .and_then(|c| template.containers.iter().find(|x| x.id == c));
            let current = sources.get(&view.id).copied().flatten();
            let row = rows.iter().find(|r| r.view_id == view.id);
            let photo = row.and_then(|r| r.source_photo_id).or(current);
            let drawing = row
                .and_then(|r| r.drawing_id)
                .and_then(|id| drawings.get(&id));
            let chosen_photo = chosen.get(&view.id).copied();
            // QS.2: the open run of the card's source photo, and its place in the line (UCm: or
            // of the chosen shot, while its drawing is on its way).
            let run_place = open
                .iter()
                .find(|r| {
                    job_of(r).is_some_and(|j| {
                        photo == Some(j.photo_id) || chosen_photo == Some(j.photo_id)
                    })
                })
                .and_then(|r| line.get(&r.id))
                .filter(|_| row.is_none_or(|r| r.state != IllustrationState::Removed));
            let state = match (run_place, row, current) {
                (Some(place), _, _) if place.running => "drawing".to_owned(),
                (Some(_), _, _) => "queued".to_owned(),
                (None, Some(r), _) => state_name(r.state),
                // VW.1, VW.4: no row; the container is empty, or its photo's preview is not ready
                // yet, or the photo is in place (drawn by the scan, or by Draw).
                (None, None, None) => "waiting".to_owned(),
                (None, None, Some(p)) => {
                    if self
                        .store
                        .research_transaction(|tx| Ok(source(tx, p)?.is_some()))?
                    {
                        "ready".to_owned()
                    } else {
                        "preparing".to_owned()
                    }
                }
            };
            // DS6 (MC-DI12), first match before today's states: not set up, no photo in the
            // container, a measurement missing. A published session still on the old layout keeps
            // today's state (its files stay as they are). So does a drawing the owner removed:
            // it waits for nothing, no value starts it again.
            let exempt = row.is_some_and(|r| r.state == IllustrationState::Removed)
                || (sizes.old_layout
                    && row.is_none_or(|r| r.webp_sha.is_some() || r.drawing_id.is_none()));
            let wait = if view.detail_of.is_some()
                || exempt
                || (view.container_id.is_none() && current.is_none())
            {
                None
            } else {
                match (sizes.wait(view.id), current) {
                    (Some(ViewWait::NotSet), _) => Some(ViewWait::NotSet),
                    (_, None) => Some(ViewWait::WaitingForShot(
                        container.map_or(0, |c| c.shoot_no),
                    )),
                    (wait, Some(_)) => wait.cloned(),
                }
            };
            let waiting = wait.as_ref().map(|wait| wait_words(&guide, &labels, wait));
            let state = waiting
                .as_ref()
                .map_or(state, |(name, _)| (*name).to_owned());
            let lines = place::view_lines(&guide, view.id);
            let marks = self.store.research_transaction(|tx| {
                place::stored_not_on_piece(tx.conn(), session_id, view.id)
            })?;
            let marked = place::not_on_piece_lines(&guide, &lines, &marks);
            let counted = place::counted_lines(&guide, &lines, &values, &marked);
            let placed = row
                .map(|r| place::placements_from_geometry(&r.geometry, &counted))
                .unwrap_or_default();
            let unplaced = counted
                .iter()
                .zip(&placed)
                .filter(|(_, (_, p))| !p.is_placed())
                .map(|(line, _)| place::line_name(&guide, line, &labels))
                .collect();
            let offer_not_on_piece = if state == "needs_points" {
                place::asked_line(&counted, &placed)
                    .filter(|line| !place::line_required(&guide, line))
                    .map(|line| CardLine {
                        line_id: line.id,
                        name: place::line_name(&guide, line, &labels),
                    })
            } else {
                None
            };
            let left_out = lines
                .iter()
                .filter(|line| marked.contains(&line.id))
                .map(|line| CardLine {
                    line_id: line.id,
                    name: place::line_name(&guide, line, &labels),
                })
                .collect();
            cards.push(IllustrationCard {
                illustration_id: row.map(|r| r.id),
                view_id: view.id,
                name: view.name.clone(),
                shot: container.map(|c| c.shoot_no),
                detail_of: view.detail_of,
                state,
                queue_before: run_place
                    .filter(|p| !p.running && waiting.is_none())
                    .map(|p| p.before),
                approved: row.is_some_and(|r| r.approved),
                approved_by_publish: row.is_some_and(|r| {
                    r.approved
                        && approved_by.get(&r.id).and_then(Option::as_deref) == Some("publish")
                }),
                reason: match waiting {
                    Some((_, names)) => (!names.is_empty()).then(|| names.join(", ")),
                    None => row.and_then(|r| r.reason.clone()),
                },
                webp_path: row.and_then(|r| {
                    r.webp_sha
                        .as_deref()
                        .map(|sha| files.delivered_path(sha, r.file_format))
                }),
                other_attempt: drawing.is_some_and(|d| d.other_sha.is_some()),
                unplaced,
                offer_not_on_piece,
                left_out,
                corrections_today: match photo {
                    Some(p) => self.corrections_today(item_id, p)?,
                    None => 0,
                },
                max_corrections: settings.max_corrections,
                source_photo_id: photo,
                style_note: drawing
                    .filter(|d| d.source == DrawingSource::Code)
                    .and_then(|d| d.reason.clone()),
                piece_tap: photo.and_then(|p| taps.get(&p).copied()),
                captions: captions(&guide, &lines, &values, &labels),
                chosen_photo_id: chosen_photo,
            });
        }
        Ok(IllustrationsView {
            needs_approval: settings.needs_approval,
            item_type: guide.item_type.clone(),
            cards,
        })
    }

    /// DI5.8: `correct` runs of (item, photo) queued or started on today's local date.
    pub(crate) fn corrections_today(&self, item_id: i64, photo_id: i64) -> Result<u32> {
        let started: Vec<i64> = self.store.research_transaction(|tx| {
            Ok(store::illustrate_runs_of_item(tx.conn(), item_id)?
                .into_iter()
                .filter(|r| {
                    job_of(r).is_some_and(|j| j.photo_id == photo_id && j.kind == RunKind::Correct)
                })
                .filter(|r| r.state != RunState::Cancelled)
                .map(|r| r.started_at.unwrap_or(r.queued_at))
                .collect())
        })?;
        Ok(corrections_on_day(
            &started,
            self.clock.now_ms(),
            &chrono::Local,
        ))
    }

    // ---- IS2–IS4 -----------------------------------------------------------------------------

    fn set_approved(&self, id: i64, approved: bool) -> Result<()> {
        let mut row = self.illustration_row(id)?;
        let allowed = if approved {
            matches!(
                row.state,
                IllustrationState::ToCheck | IllustrationState::NeedsCheck
            ) && row.drawing_id.is_some()
        } else {
            row.approved
        };
        if !allowed {
            return Err(refused());
        }
        row.approved = approved;
        row.changed_at = self.clock.now_ms();
        self.store.research_transaction(|tx| {
            store::put_illustration(tx.conn(), &row, DrawingChange::Redrawn)?;
            if approved {
                tx.conn()
                    .execute(
                        "UPDATE illustrations SET approved_by='hand' WHERE id=?1",
                        [id],
                    )
                    .map_err(|e| Error::InvalidData(e.to_string()))?;
            }
            Ok(())
        })?;
        self.illustrations_changed(row.session_id);
        Ok(())
    }

    pub fn illustration_approve(&self, id: i64) -> Result<()> {
        self.set_approved(id, true)
    }

    pub fn illustration_unapprove(&self, id: i64) -> Result<()> {
        self.set_approved(id, false)
    }

    pub fn illustration_remove(&self, id: i64) -> Result<()> {
        let mut row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let old = row.webp_sha.take();
        row.state = IllustrationState::Removed;
        row.approved = false;
        row.changed_at = self.clock.now_ms();
        self.store.research_transaction(|tx| {
            store::put_illustration(tx.conn(), &row, DrawingChange::Redrawn).map(|_| ())
        })?;
        if let Some(old) = old {
            self.forget_files(&[old])?;
        }
        self.illustrations_changed(row.session_id);
        Ok(())
    }

    /// IS4 Draw: `place` when the view's photo already has a drawing, else `draw`.
    pub fn illustration_draw(&self, session_id: i64, view_id: i64) -> Result<()> {
        let item_id = self.session_item(session_id)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(session_id)?;
        let view = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .ok_or_else(|| Error::NotFound(format!("view {view_id}")))?;
        self.sized_or_refused(&guide, session_id, item_id, view_id)?;
        let photo = self
            .view_sources(session_id, &guide)?
            .get(&view.id)
            .copied()
            .flatten()
            .ok_or_else(refused)?;
        let drawn = self.store.research_transaction(|tx| {
            store::latest_styled_drawing(tx.conn(), session_id, photo)
        })?;
        let kind = if drawn.is_some() {
            RunKind::Place
        } else {
            RunKind::Draw
        };
        accepted(self.queue_illustrate(
            session_id,
            item_id,
            IllustratorJob {
                photo_id: photo,
                kind,
                note: None,
            },
        )?)
    }

    /// UCm SC.1: the owner's shot for one view. Refused for a view not in the session's guide,
    /// or a photo not in the session or `deleted`. The choice is stored (replacing any) in the
    /// transaction that queues Draw's rule for the photo (`place` when it has an AI drawing in
    /// the session, else `draw`), whatever `auto` and publishing say; busy → the choice stays
    /// and the action answers `illustration_busy`.
    pub fn illustration_shot_choose(
        &self,
        session_id: i64,
        view_id: i64,
        photo_id: i64,
    ) -> Result<()> {
        let item_id = self.session_item(session_id)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(session_id)?;
        if !guide.views.iter().any(|v| v.id == view_id) {
            return Err(refused());
        }
        let (eligible, drawn) = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            Ok((
                super::trigger::choice_out(conn, session_id, photo_id)?.is_none(),
                store::latest_styled_drawing(conn, session_id, photo_id)?.is_some(),
            ))
        })?;
        if !eligible {
            return Err(refused());
        }
        self.sized_or_refused(&guide, session_id, item_id, view_id)?;
        let kind = if drawn { RunKind::Place } else { RunKind::Draw };
        let now = self.clock.now_ms();
        let queued = self.queue_illustrate_with(
            session_id,
            item_id,
            IllustratorJob {
                photo_id,
                kind,
                note: None,
            },
            |conn| store::shot_choice_set(conn, session_id, view_id, photo_id, now),
        )?;
        tracing::info!(
            target: LOG,
            "illustrator.shot_chosen session={session_id} view={view_id} photo={photo_id}"
        );
        // The next turn scans the session (DI5.6 marks the view's older drawing; a busy choice
        // is placed after the open run, VW.1).
        self.illustrator_noted(session_id);
        if matches!(queued, Queued::Busy { .. }) {
            self.illustrations_changed(session_id);
        }
        accepted(queued)
    }

    /// UCm SC.3: drops the view's choice (refused without one); when the view's container holds
    /// a photo it is queued by Draw's rule (busy → `illustration_busy`, the choice still
    /// dropped); an empty container queues nothing.
    pub fn illustration_shot_follow(&self, session_id: i64, view_id: i64) -> Result<()> {
        let chosen = self.store.research_transaction(|tx| {
            Ok(store::shot_choices(tx.conn(), session_id)?.contains_key(&view_id))
        })?;
        if !chosen {
            return Err(refused());
        }
        let guide = self.guide_of_session(session_id)?;
        let container = guide
            .views
            .iter()
            .find(|v| v.id == view_id)
            .and_then(|v| v.container_id);
        let photo = match container {
            Some(c) => self
                .container_sources(session_id)?
                .get(&c)
                .copied()
                .flatten(),
            None => None,
        };
        let item = self.session_item(session_id)?;
        // DS6 (M-DI14): a view without a size drops the choice and queues nothing.
        let waits = match item {
            Some(item_id) => self
                .session_sizes(&guide, session_id, item_id)?
                .wait(view_id)
                .is_some(),
            None => false,
        };
        let queued = match (photo, item) {
            (Some(photo), Some(_)) if waits => {
                let now = self.clock.now_ms();
                self.store.research_transaction(|tx| {
                    let conn = tx.conn();
                    store::shot_choice_drop(conn, session_id, view_id)?;
                    // The drawing is of the other photo: out of date as DI5.6 says, with no
                    // source photo, which is what the scan starts it by when the value comes.
                    if let Some(mut row) = store::illustrations(conn, session_id)?
                        .into_iter()
                        .find(|r| r.view_id == view_id)
                        .filter(|r| r.state != IllustrationState::Removed)
                        .filter(|r| r.source_photo_id != Some(photo))
                    {
                        row.state = IllustrationState::OutOfDate;
                        row.approved = false;
                        row.human_points = "{}".into();
                        row.source_photo_id = None;
                        row.changed_at = now;
                        store::put_illustration(conn, &row, DrawingChange::Redrawn)?;
                    }
                    Ok(())
                })?;
                None
            }
            (Some(photo), Some(item_id)) => {
                let drawn = self.store.research_transaction(|tx| {
                    store::latest_styled_drawing(tx.conn(), session_id, photo)
                })?;
                let kind = if drawn.is_some() {
                    RunKind::Place
                } else {
                    RunKind::Draw
                };
                Some(self.queue_illustrate_with(
                    session_id,
                    item_id,
                    IllustratorJob {
                        photo_id: photo,
                        kind,
                        note: None,
                    },
                    |conn| store::shot_choice_drop(conn, session_id, view_id).map(|_| ()),
                )?)
            }
            _ => {
                self.store.research_transaction(|tx| {
                    store::shot_choice_drop(tx.conn(), session_id, view_id).map(|_| ())
                })?;
                None
            }
        };
        tracing::info!(
            target: LOG,
            "illustrator.shot_followed session={session_id} view={view_id}"
        );
        self.illustrator_noted(session_id);
        match queued {
            Some(Queued::Queued(_)) => Ok(()),
            Some(busy) => {
                self.illustrations_changed(session_id);
                accepted(busy)
            }
            None => {
                self.illustrations_changed(session_id);
                Ok(())
            }
        }
    }

    /// IS4 Redraw: the whole pass for the illustration's source photo.
    pub fn illustration_redraw(&self, id: i64) -> Result<()> {
        let row = self.illustration_row(id)?;
        let guide = self.guide_of_session(row.session_id)?;
        self.sized_or_refused(&guide, row.session_id, row.item_id, row.view_id)?;
        let photo = self
            .view_sources(row.session_id, &guide)?
            .get(&row.view_id)
            .copied()
            .flatten()
            .ok_or_else(refused)?;
        accepted(self.queue_illustrate(
            row.session_id,
            row.item_id,
            IllustratorJob {
                photo_id: photo,
                kind: RunKind::Draw,
                note: None,
            },
        )?)
    }

    /// IS4 Cancel: a queued or running run of the illustration's source photo ends `cancelled`.
    pub fn illustration_cancel(&self, id: i64) -> Result<()> {
        let row = self.illustration_row(id)?;
        let photo = row.source_photo_id.ok_or_else(refused)?;
        self.cancel_runs_of(row.session_id, photo)
    }

    /// ID3 (carried from the ID2 review): the same for a view that has no illustration row yet
    /// (its first drawing): the open runs of (session, source photo) end `cancelled`.
    pub fn illustration_cancel_source(&self, session_id: i64, photo_id: i64) -> Result<()> {
        self.cancel_runs_of(session_id, photo_id)
    }

    fn cancel_runs_of(&self, session_id: i64, photo: i64) -> Result<()> {
        let now = self.clock.now_ms();
        let cancelled = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut cancelled = Vec::new();
            for run in open_runs(conn, Some(session_id))? {
                if job_of(&run).is_some_and(|j| j.photo_id == photo) {
                    store::set_run_state(conn, run.id, RunState::Cancelled, None, Some(now))?;
                    cancelled.push(run.id);
                }
            }
            Ok(cancelled)
        })?;
        if cancelled.is_empty() {
            return Err(refused());
        }
        for run in cancelled {
            tracing::info!(target: LOG, "illustrator.cancelled run={run} session={session_id}");
        }
        self.changed(session_id);
        self.illustrations_changed(session_id);
        Ok(())
    }

    /// IS3: swap the two attempts and place the lines again on the other one.
    pub fn illustration_use_other(&self, id: i64) -> Result<()> {
        let row = self.illustration_row(id)?;
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        if drawing.other_sha.is_none() || row.state == IllustrationState::Removed {
            return Err(refused());
        }
        // DS6 (M-DI14): it queues a run, so it is refused as Draw is.
        let guide = self.guide_of_session(row.session_id)?;
        self.sized_or_refused(&guide, row.session_id, row.item_id, row.view_id)?;
        let sizes = self.session_sizes(&guide, row.session_id, row.item_id)?;
        if let Some(run) = self.store.research_transaction(|tx| {
            Ok(store::illustrate_runs_of_item(tx.conn(), row.item_id)?
                .into_iter()
                .find(|r| {
                    matches!(r.state, RunState::Queued | RunState::Running)
                        && job_of(r).is_some_and(|job| job.photo_id == drawing.source_photo_id)
                }))
        })? {
            return Err(Error::IllustrationBusy {
                state: if run.state == RunState::Running {
                    "drawing"
                } else {
                    "waiting"
                }
                .into(),
            });
        }
        // ID3 (HD2: you approve the picture you see): the other attempt is a different picture,
        // so every view of this drawing loses its approval with the swap.
        let now = self.clock.now_ms();
        self.store.research_transaction(|tx| {
            let conn = tx.conn();
            store::swap_attempts(conn, drawing.id)?;
            for mut view in store::illustrations(conn, row.session_id)? {
                if view.drawing_id != Some(drawing.id) {
                    continue;
                }
                // DS6: a waiting view's file shows the attempt that was swapped out; it is made
                // again from the other one once the view can be sized.
                let stale = view.webp_sha.is_some() && sizes.held(view.view_id, Some(&view));
                if view.approved || stale {
                    view.approved = false;
                    if stale {
                        view.webp_sha = None;
                    }
                    view.changed_at = now;
                    store::put_illustration(conn, &view, DrawingChange::Redrawn)?;
                }
            }
            Ok(())
        })?;
        self.illustrations_changed(row.session_id);
        accepted(self.queue_illustrate(
            row.session_id,
            row.item_id,
            IllustratorJob {
                photo_id: drawing.source_photo_id,
                kind: RunKind::Place,
                note: None,
            },
        )?)
    }

    // ---- IS5 ---------------------------------------------------------------------------------

    fn change_not_on_piece(&self, id: i64, line_id: i64, show: bool) -> Result<()> {
        let row = self.illustration_row(id)?;
        if row.webp_sha.is_none()
            || !matches!(
                row.state,
                IllustrationState::NeedsPoints
                    | IllustrationState::ToCheck
                    | IllustrationState::NeedsCheck
            )
        {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(row.session_id)?;
        let lines = place::view_lines(&guide, row.view_id);
        let line = lines
            .iter()
            .find(|line| line.id == line_id)
            .ok_or_else(|| Error::NotFound(format!("line {line_id}")))?;
        let mut marks = self.store.research_transaction(|tx| {
            place::stored_not_on_piece(tx.conn(), row.session_id, row.view_id)
        })?;
        let applied = place::not_on_piece_lines(&guide, &lines, &marks).contains(&line_id);
        if place::line_required(&guide, line) || applied == !show {
            return Err(refused());
        }
        if show {
            marks
                .as_object_mut()
                .ok_or_else(refused)?
                .remove(&line_id.to_string());
        } else {
            marks
                .as_object_mut()
                .ok_or_else(refused)?
                .insert(line_id.to_string(), place::line_entry(line));
        }
        let framed = self.framed_of(&row, &drawing)?;
        let human = place::human_points(&row.human_points);
        let values = self.values_of(&row, &guide, &lines)?;
        let placed = place::settled_framed(&row.geometry, &framed, &guide, &lines, &human, &values);
        let (mut redrawn, shape) =
            self.recomposed_with_marks(&row, &guide, &lines, &drawing, &framed, &placed, &marks)?;
        if show
            && row.state != IllustrationState::NeedsPoints
            && redrawn.state == IllustrationState::NeedsPoints
        {
            redrawn.approved = false;
        }
        self.store_redrawn(
            &redrawn,
            &lines,
            shape,
            row.webp_sha.clone(),
            if show { "shown" } else { "not_on_piece" },
            Some(&marks),
        )?;
        self.illustrations_changed(row.session_id);
        Ok(())
    }

    pub fn illustration_not_on_piece(&self, id: i64, line_id: i64) -> Result<()> {
        self.change_not_on_piece(id, line_id, false)
    }

    pub fn illustration_show_again(&self, id: i64, line_id: i64) -> Result<()> {
        self.change_not_on_piece(id, line_id, true)
    }

    /// LC7 (a): a parts line's points are keyed `"<line_id>:<i>"` (`part` = `Some(i)`, 1..=m);
    /// any other line's `"<line_id>"` (`part` = `None`).
    fn replace_points(
        &self,
        id: i64,
        line_id: i64,
        part: Option<u32>,
        ends: Option<NormEnds>,
    ) -> Result<()> {
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(row.session_id)?;
        let lines = place::view_lines(&guide, row.view_id);
        let Some(line) = lines.iter().find(|l| l.id == line_id) else {
            return Err(Error::NotFound(format!("line {line_id}")));
        };
        let values = self.values_of(&row, &guide, &lines)?;
        let parts_line = matches!(place::line_spec(line).rule, Rule::Parts { .. });
        let key = match (parts_line, part) {
            (false, None) => line_id.to_string(),
            (true, Some(i))
                if i >= 1 && (i as usize) <= place::part_count(&guide, line, &values) =>
            {
                place::part_key(&line_id.to_string(), i as usize)
            }
            _ => return Err(Error::InvalidValue(format!("part of line {line_id}"))),
        };
        let framed = self.framed_of(&row, &drawing)?;
        let mut human = place::human_points(&row.human_points);
        match ends {
            // FR.2 (UCe): Place points takes points on the framed layer; they are stored in the
            // unframed drawing's coordinates.
            Some(ends) => {
                human.insert(
                    key,
                    NormEnds {
                        a: framed.unmap_norm(ends.a),
                        b: framed.unmap_norm(ends.b),
                    },
                );
            }
            None => {
                if human.remove(&key).is_none() {
                    return Err(refused());
                }
            }
        }
        let (spots, parts) = self.answers_of(&row, &drawing, &guide, &lines, &framed)?;
        let placed =
            place::place_framed(&framed, &guide, &lines, &spots, &parts, &human, &values).0;
        let mut with_points = row.clone();
        with_points.human_points =
            serde_json::to_string(&human).map_err(|e| Error::InvalidData(e.to_string()))?;
        let (redrawn, shape) =
            self.recomposed(&with_points, &guide, &lines, &drawing, &framed, &placed)?;
        self.store_redrawn(
            &redrawn,
            &lines,
            shape,
            row.webp_sha.clone(),
            "points",
            None,
        )?;
        self.illustrations_changed(row.session_id);
        Ok(())
    }

    pub fn illustration_points_set(
        &self,
        id: i64,
        line_id: i64,
        part: Option<u32>,
        a: (f64, f64),
        b: (f64, f64),
    ) -> Result<()> {
        let clamp = |(x, y): (f64, f64)| {
            let c = |v: f64| {
                if v.is_finite() {
                    v.clamp(0.0, 1.0)
                } else {
                    0.0
                }
            };
            (c(x), c(y))
        };
        self.replace_points(
            id,
            line_id,
            part,
            Some(NormEnds {
                a: clamp(a),
                b: clamp(b),
            }),
        )
    }

    pub fn illustration_points_reset(
        &self,
        id: i64,
        line_id: i64,
        part: Option<u32>,
    ) -> Result<()> {
        self.replace_points(id, line_id, part, None)
    }

    /// ID3 (08D §7.2): what Place points shows: the drawing layer alone (the frame the points
    /// are normalised to; the delivered WebP has a margin around it) and every line of the view
    /// with its ends in that frame.
    pub fn illustration_points_get(&self, id: i64) -> Result<PlaceView> {
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(row.session_id)?;
        let lines = place::view_lines(&guide, row.view_id);
        // FR.4 (UCe): Place points works on the framed layer, as shown.
        let framed = self.framed_of(&row, &drawing)?;
        let (width, height) = framed.framed_size;
        let norm = |(x, y): (f64, f64)| {
            (
                (x / f64::from(width.max(1))).clamp(0.0, 1.0),
                (y / f64::from(height.max(1))).clamp(0.0, 1.0),
            )
        };
        let values = self.values_of(&row, &guide, &lines)?;
        // LA6 (g): a line without stored geometry is shown where its rule puts it (no call).
        let human = place::human_points(&row.human_points);
        let placed = place::settled_framed(&row.geometry, &framed, &guide, &lines, &human, &values);
        let human = framed.map_human(&human);
        let labels = self.field_labels()?;
        let mut listed = Vec::new();
        for (line, (spec, placed)) in lines.iter().zip(&placed) {
            let place_line = |name: String, part: Option<u32>, ends: Option<&Ends>| PlaceLine {
                line_id: line.id,
                name,
                side: store::name_of(&spec.side),
                direction: store::name_of(&spec.direction),
                a: ends.map(|e| norm(e.a)),
                b: ends.map(|e| norm(e.b)),
                origin: ends.map(|e| store::name_of(&e.origin)),
                part,
            };
            match placed {
                place::Placed::One(placement) => {
                    let ends = match placement {
                        Placement::Placed(ends) => Some(ends),
                        Placement::Unplaced(_) => None,
                    };
                    listed.push(place_line(
                        place::line_name(&guide, line, &labels),
                        None,
                        ends,
                    ));
                }
                // LC7 (b): one entry per part, `<Part> <i>`.
                place::Placed::Parts { placement, .. } => {
                    let Rule::Parts { part, .. } = &spec.rule else {
                        continue;
                    };
                    let mut chars = part.chars();
                    let title: String = chars
                        .next()
                        .map(|c| c.to_uppercase().chain(chars).collect())
                        .unwrap_or_default();
                    for i in 1..=place::part_count(&guide, line, &values) {
                        let name = format!("{title} {i}");
                        let part = Some(i as u32);
                        match placement {
                            PartsPlacement::Placed(segments) => {
                                listed.push(place_line(name, part, segments.get(i - 1)));
                            }
                            PartsPlacement::Unplaced(_) => {
                                let stored = human.get(&place::part_key(&line.id.to_string(), i));
                                listed.push(PlaceLine {
                                    line_id: line.id,
                                    name,
                                    side: store::name_of(&spec.side),
                                    direction: store::name_of(&spec.direction),
                                    a: stored
                                        .map(|e| (e.a.0.clamp(0.0, 1.0), e.a.1.clamp(0.0, 1.0))),
                                    b: stored
                                        .map(|e| (e.b.0.clamp(0.0, 1.0), e.b.1.clamp(0.0, 1.0))),
                                    origin: stored.map(|_| "human".to_string()),
                                    part,
                                });
                            }
                        }
                    }
                }
            }
        }
        let lines = listed;
        Ok(PlaceView {
            drawing_path: self.render_to_file(&webp_lossless(&framed.framed.drawing))?,
            width,
            height,
            lines,
        })
    }

    // ---- ID3: house-style examples (§4.5) ----------------------------------------------------

    fn example_copies(&self) -> PathBuf {
        self.data_dir.join("dimension_guide").join("examples")
    }

    /// Stores a PNG or JPEG file as a house-style example: its bytes in the research file store
    /// (what the style call sends, by SHA-256) and a copy under `dimension_guide/examples/` the
    /// settings screen can show. Returns the SHA-256; saving it into `style.examples` is the
    /// caller's settings write.
    pub fn illustrator_example_add(&self, path: &std::path::Path) -> Result<String> {
        let bytes =
            std::fs::read(path).map_err(|e| Error::InvalidValue(format!("example: {e}")))?;
        let ext = match image::guess_format(&bytes) {
            Ok(image::ImageFormat::Png) => "png",
            Ok(image::ImageFormat::Jpeg) => "jpg",
            _ => return Err(Error::InvalidValue("example must be a PNG or JPEG".into())),
        };
        let sha = self.files.put(&bytes)?;
        let dir = self.example_copies();
        std::fs::create_dir_all(&dir).map_err(|e| Error::InvalidData(e.to_string()))?;
        std::fs::write(dir.join(format!("{sha}.{ext}")), &bytes)
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        Ok(sha)
    }

    /// The saved examples (`style.examples`) with the copy the screen shows.
    pub fn illustrator_examples(&self) -> Result<Vec<StyleExample>> {
        let dir = self.example_copies();
        Ok(self
            .illustrator_settings()
            .style
            .examples
            .into_iter()
            .map(|sha| {
                let png = dir.join(format!("{sha}.png"));
                let path = if png.is_file() {
                    png
                } else {
                    dir.join(format!("{sha}.jpg"))
                };
                StyleExample { sha, path }
            })
            .collect())
    }

    // ---- DI5.8 -------------------------------------------------------------------------------

    pub fn illustration_send_back(&self, id: i64, note: &str) -> Result<()> {
        let note = note.trim();
        if note.is_empty() {
            return Err(Error::InvalidValue("note".into()));
        }
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        self.row_sized_or_refused(&row)?;
        let max = self.illustrator_settings().max_corrections;
        if self.corrections_today(row.item_id, drawing.source_photo_id)? >= max {
            return Err(Error::CorrectionLimit);
        }
        accepted(self.queue_illustrate(
            row.session_id,
            row.item_id,
            IllustratorJob {
                photo_id: drawing.source_photo_id,
                kind: RunKind::Correct,
                note: Some(note.to_owned()),
            },
        )?)
    }

    /// TP2 (IS9): refused as Send back is; stores the tap (clamped to 0..1) for the drawing's
    /// source photo at its composition revision and queues a `correct` run with the note (blank
    /// = none), in one transaction, under DI5.8's count.
    pub fn illustration_tap_piece(
        &self,
        id: i64,
        x: f64,
        y: f64,
        note: Option<&str>,
    ) -> Result<()> {
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        self.row_sized_or_refused(&row)?;
        let max = self.illustrator_settings().max_corrections;
        if self.corrections_today(row.item_id, drawing.source_photo_id)? >= max {
            return Err(Error::CorrectionLimit);
        }
        let photo = drawing.source_photo_id;
        let clamp = |v: f64| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
        let now = self.clock.now_ms();
        let note = note.map(str::trim).filter(|n| !n.is_empty());
        let queued = self.queue_illustrate_with(
            row.session_id,
            row.item_id,
            IllustratorJob {
                photo_id: photo,
                kind: RunKind::Correct,
                note: note.map(str::to_owned),
            },
            |conn| {
                let composition_rev = store::composition_rev(conn, photo)?;
                store::put_piece_tap(
                    conn,
                    photo,
                    store::PieceTap {
                        x: clamp(x),
                        y: clamp(y),
                        composition_rev,
                    },
                    now,
                )
            },
        )?;
        self.illustrations_changed(row.session_id);
        accepted(queued)
    }

    // ---- KG ----------------------------------------------------------------------------------

    pub fn illustration_keep_as_guide(&self, id: i64, replace: bool) -> Result<KeepResult> {
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let existing: Option<i64> = self.store.research_transaction(|tx| {
            tx.conn()
                .query_row(
                    "SELECT kept_at FROM dimension_guide_references WHERE view_id=?1",
                    [row.view_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)
        })?;
        if let Some(kept_at) = existing
            && !replace
        {
            return Ok(KeepResult::NeedsConfirm { kept_at });
        }
        // FR.4 (UCe): the framed layer and the framed geometry.
        let framed = self.framed_of(&row, &drawing)?;
        let geometry = framed.map_geometry(&row.geometry);
        let sha = GuideFiles::new(&self.data_dir).put(&webp_lossless(&framed.framed.drawing))?;
        let kept_at = self.clock.now_ms();
        self.store.research_transaction(|tx| {
            tx.conn()
                .execute(
                    "INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at,\
                     from_illustration_id) VALUES (?1,?2,?3,?4,?5) ON CONFLICT(view_id) DO UPDATE \
                     SET drawing_sha=excluded.drawing_sha,geometry=excluded.geometry,\
                     kept_at=excluded.kept_at,from_illustration_id=excluded.from_illustration_id",
                    params![row.view_id, sha, geometry, kept_at, row.id],
                )
                .map_err(db)?;
            Ok(())
        })?;
        tracing::info!(
            target: LOG,
            "illustrator.kept_as_guide illustration={} view={} replaced={}",
            row.id,
            row.view_id,
            existing.is_some()
        );
        Ok(KeepResult::Kept { kept_at })
    }

    // ---- FR (UCe): framing a drawing ---------------------------------------------------------

    /// FR (§4.4): the stored framing and the unframed drawing layer (what the framing tool
    /// shows), with the layer's size.
    pub fn illustration_frame_get(&self, id: i64) -> Result<DrawingFrameView> {
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let framing = self.store.research_transaction(|tx| {
            place::stored_framing(tx.conn(), row.session_id, row.view_id)
        })?;
        let unframed = place::framed_drawing(
            &self.illustration_files().png_path(&drawing.drawing_sha),
            None,
        )?;
        let (width, height) = unframed.size;
        Ok(DrawingFrameView {
            framing: framing
                .map(|values| serde_json::to_string(&values))
                .transpose()
                .map_err(|e| Error::InvalidData(e.to_string()))?,
            width,
            height,
            drawing_path: self.render_to_file(&webp_lossless(&unframed.unframed.drawing))?,
        })
    }

    /// FR.1–FR.2, FR.5 (08D §28.5): validates the framing on the drawing's frame, stores it on
    /// the view's row and recomposes once with no call (`illustrator.framed … calls=0`);
    /// approval is kept unless the view becomes `needs_points` (as a value change). A published
    /// session's new WebP is a redraw (`DrawingChange::Redrawn`).
    pub fn illustration_frame_set(&self, id: i64, framing: &str) -> Result<()> {
        let row = self.illustration_row(id)?;
        let drawing = self.drawing_row(&row)?;
        let (Some(drawing), true) = (drawing, frameable(&row)) else {
            return Err(refused());
        };
        let size =
            image::image_dimensions(self.illustration_files().png_path(&drawing.drawing_sha))
                .map_err(|e| Error::InvalidData(e.to_string()))?;
        let values = place::parse_framing(framing, size)?;
        self.reframe(&row, &drawing, Some(&values))
    }

    /// FR.3: clears the framing and recomposes once with no call (the unframed WebP again).
    pub fn illustration_frame_clear(&self, id: i64) -> Result<()> {
        let row = self.illustration_row(id)?;
        let drawing = self.drawing_row(&row)?;
        let (Some(drawing), true) = (drawing, frameable(&row)) else {
            return Err(refused());
        };
        self.reframe(&row, &drawing, None)
    }

    /// FR.2: the view recomposed on the new framing: the model's answers accepted on the
    /// unframed layer, mapped with the photographer's points into the framed one, every line
    /// placed again there (rule lines on the framed silhouette); stored with the framing.
    fn reframe(
        &self,
        row: &Illustration,
        drawing: &IllustrationDrawing,
        values: Option<&CompositionValues>,
    ) -> Result<()> {
        let guide = self.guide_of_session(row.session_id)?;
        let lines = place::view_lines(&guide, row.view_id);
        let framed = place::framed_drawing(
            &self.illustration_files().png_path(&drawing.drawing_sha),
            values.map(place::drawing_frame).as_ref(),
        )?;
        let human = place::human_points(&row.human_points);
        let now = self.values_of(row, &guide, &lines)?;
        let (spots, parts) = self.answers_of(row, drawing, &guide, &lines, &framed)?;
        let placed = place::place_framed(&framed, &guide, &lines, &spots, &parts, &human, &now).0;
        let (mut redrawn, shape) =
            self.recomposed(row, &guide, &lines, drawing, &framed, &placed)?;
        if row.state != IllustrationState::NeedsPoints
            && redrawn.state == IllustrationState::NeedsPoints
        {
            redrawn.approved = false;
        }
        self.store.research_transaction(|tx| {
            place::store_framing(tx.conn(), row.session_id, row.view_id, values)
        })?;
        self.store_redrawn(
            &redrawn,
            &lines,
            shape,
            row.webp_sha.clone(),
            "framing",
            None,
        )?;
        tracing::info!(target: LOG, "illustrator.framed illustration={} calls=0", row.id);
        self.illustrations_changed(row.session_id);
        Ok(())
    }

    fn render_to_file(&self, bytes: &[u8]) -> Result<PathBuf> {
        let sha = crate::files::sha256_hex(bytes);
        let dir = self.data_dir.join("illustrations").join("render");
        std::fs::create_dir_all(&dir).map_err(|e| Error::InvalidData(e.to_string()))?;
        let path = dir.join(format!("{sha}.webp"));
        if !path.is_file() {
            std::fs::write(&path, bytes).map_err(|e| Error::InvalidData(e.to_string()))?;
        }
        Ok(path)
    }

    /// KG.2: the drawing with its lines, `highlight` in the highlight colour, numbers on or off.
    pub fn illustration_render(
        &self,
        id: i64,
        highlight: Option<i64>,
        numbers: bool,
    ) -> Result<PathBuf> {
        let row = self.illustration_row(id)?;
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(row.session_id)?;
        let lines = place::view_lines(&guide, row.view_id);
        let keys: Vec<String> = lines
            .iter()
            .flat_map(|l| place::line_keys(&guide, l))
            .collect();
        let (values, lengths) = self.store.research_transaction(|tx| {
            Ok((
                place::values_now(tx, row.item_id, &keys)?,
                place::unit_lengths(tx, &keys)?,
            ))
        })?;
        // FR.4 (UCe): the framed layer, the stored geometry mapped into it.
        let framed = self.framed_of(&row, &drawing)?;
        let placed = place::placements_from_geometry(&framed.map_geometry(&row.geometry), &lines);
        let drawn = place::drawn_lines(&guide, &lines, &placed, &values, &lengths, highlight);
        self.render_to_file(&place::webp(
            &framed.framed.drawing,
            &drawn.lines,
            numbers,
            psm_illustrate::compose::Frame::AsDrawn,
        ))
    }

    /// KG.2 for a kept reference: its drawing and every placed line, no numbers.
    pub fn reference_render(&self, view_id: i64, highlight: Option<i64>) -> Result<PathBuf> {
        let item_type = self
            .store
            .dimension_guide_owner(
                psm_core::domain::dimension_guide::GuideEntity::View,
                view_id,
            )?
            .ok_or_else(|| Error::NotFound(format!("view {view_id}")))?;
        let guide = self.store.dimension_guide_get(&item_type)?;
        let reference = guide
            .references
            .iter()
            .find(|r| r.view_id == view_id)
            .ok_or_else(|| Error::NotFound(format!("reference of view {view_id}")))?;
        let bytes = std::fs::read(GuideFiles::new(&self.data_dir).path(&reference.drawing_sha))
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        let drawing = image::load_from_memory(&bytes)
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .to_rgba8();
        let lines = place::view_lines(&guide, view_id);
        let mut drawn: Vec<DrawnLine> = Vec::new();
        for ((spec, placed), line) in place::placements_from_geometry(&reference.geometry, &lines)
            .into_iter()
            .zip(&lines)
        {
            let (segments, group) = match placed {
                place::Placed::One(Placement::Placed(ends)) => (vec![ends], None),
                place::Placed::Parts {
                    placement: PartsPlacement::Placed(segments),
                    ..
                } => (segments, Some(spec.id.clone())),
                _ => continue,
            };
            for ends in segments {
                drawn.push(DrawnLine {
                    spec: spec.clone(),
                    placement: Placement::Placed(ends),
                    label: None,
                    highlight: highlight == Some(line.id),
                    group: group.clone(),
                    total: false,
                });
            }
        }
        self.render_to_file(&place::webp(
            &drawing,
            &drawn,
            false,
            psm_illustrate::compose::Frame::AsDrawn,
        ))
    }
}

/// FR (UCe): a view that may be framed: it shows a delivered drawing (a WebP) and is not
/// removed or out of date.
fn frameable(row: &Illustration) -> bool {
    row.webp_sha.is_some()
        && matches!(
            row.state,
            IllustrationState::ToCheck
                | IllustrationState::NeedsCheck
                | IllustrationState::NeedsPoints
        )
}

/// LC7 (e): the strip's caption of each parts line of a view whose list has entries: the
/// dimension's shown name (its label, else its field's), then each entry in centimetres.
fn captions(
    guide: &DimensionGuide,
    lines: &[GuideLine],
    values: &place::ValuesSnapshot,
    labels: &HashMap<String, String>,
) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| {
            if line.spec.is_sum() {
                let missing: Vec<String> = line
                    .spec
                    .sum_of
                    .iter()
                    .filter_map(|id| {
                        let d = guide.dimensions.iter().find(|d| d.id == *id)?;
                        match values.get(&d.attribute_key) {
                            Some(value)
                                if value.is_object()
                                    || !psm_core::mechanisms::lengths::entries_cm(value)
                                        .is_empty() =>
                            {
                                None
                            }
                            _ => Some(place::dimension_name(guide, *id, labels)),
                        }
                    })
                    .collect();
                if missing.is_empty() {
                    return None;
                }
                let joined = match missing.as_slice() {
                    [one] => one.clone(),
                    [a, b] => format!("{a} and {b}"),
                    _ => format!(
                        "{} and {}",
                        missing[..missing.len() - 1].join(", "),
                        missing.last().unwrap()
                    ),
                };
                let verb = if missing.len() == 1 { "has" } else { "have" };
                return Some(format!(
                    "{}: {joined} {verb} no value",
                    place::sum_name(guide, line, labels)
                ));
            }
            if !matches!(place::line_spec(line).rule, Rule::Parts { .. }) {
                return None;
            }
            let dimension = guide
                .dimensions
                .iter()
                .find(|d| d.id == line.dimension_id)?;
            let entries =
                psm_core::mechanisms::lengths::entries_cm(values.get(&dimension.attribute_key)?);
            if entries.is_empty() {
                return None;
            }
            let name = dimension.label.clone().unwrap_or_else(|| {
                labels
                    .get(&dimension.attribute_key)
                    .cloned()
                    .unwrap_or_else(|| dimension.attribute_key.clone())
            });
            let shown: Vec<String> = entries.iter().filter_map(|e| place::cm_text(*e)).collect();
            Some(format!("{name}: {}", shown.join(", ")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn correction_count_per_local_day() {
        let tz = chrono_tz::Europe::Berlin;
        let at = |d: u32, h: u32, m: u32| {
            tz.with_ymd_and_hms(2026, 12, d, h, m, 0)
                .single()
                .unwrap()
                .timestamp_millis()
        };
        let started = [at(7, 0, 5), at(7, 12, 0), at(6, 23, 59), at(8, 0, 0)];
        assert_eq!(corrections_on_day(&started, at(7, 23, 59), &tz), 2);
        assert_eq!(corrections_on_day(&started, at(8, 0, 1), &tz), 1);
        assert_eq!(corrections_on_day(&[], at(8, 0, 1), &tz), 0);
        // The same instant is another date in another zone.
        assert_eq!(
            corrections_on_day(&[at(7, 0, 5)], at(7, 12, 0), &chrono::Utc),
            0
        );
    }
}
