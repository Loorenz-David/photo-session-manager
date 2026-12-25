//! After the run (master plan illustrator §5 DI5.6–DI5.8, IS1–IS5, KG.1–KG.2): the strip's
//! data, the card actions, the redraws that need no call (values, points), the source change,
//! corrections and "Keep as guide". Each change commits in one transaction and is followed by
//! one `IllustrationsChanged` (IS8).

use std::{collections::HashMap, path::PathBuf};

use chrono::TimeZone;
use psm_core::{
    Error, Result,
    domain::{
        composition::CompositionValues,
        dimension_guide::{DimensionGuide, GuideLine},
        illustration::{DrawingSource, Illustration, IllustrationDrawing, IllustrationState},
    },
    events::AppEvent,
    ports::store::Store,
    services::template_placement::session_view_at,
};
use psm_illustrate::{
    clear::Cleared,
    encode::webp_lossless,
    layer::DrawnLine,
    lines::{Ends, LineSpec, NormEnds, PartsPlacement, Placement, Rule},
    sheet::png::sheet_png,
    spots::{PartsAnswer, SpotAnswer, SpotMap, accept, accept_parts},
};
use rusqlite::{OptionalExtension, params};

use super::{
    IllustratorJob, LOG, RunKind,
    api::{
        CardLine, DrawingFrameView, IllustrationCard, IllustrationsView, KeepResult, PlaceLine,
        PlaceView, StyleExample,
    },
    example,
    files::{GuideFiles, IllustrationFiles},
    place,
    run::views_of_photo,
    sheet_plan::{ASKED, Begin, Purpose, SheetInput, SheetWork, ViewChange, ViewWait, is_too_many},
    trigger::{Queued, job_of, open_runs},
};
use crate::{
    domain::{RunState, Stage},
    images::source,
    service::ResearchService,
    store::{self, DrawingChange, db},
};

/// MC-DI10 "Limit": what the card of a view says whose lines do not fit the sheet.
pub const TOO_MANY_LINES: &str = "Too many lines to fit the sheet";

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
        self.framed_with(drawing, framing.as_ref())
    }

    fn framed_with(
        &self,
        drawing: &IllustrationDrawing,
        framing: Option<&CompositionValues>,
    ) -> Result<place::FramedDrawing> {
        place::framed_drawing(
            &self.illustration_files().png_path(&drawing.drawing_sha),
            framing.map(place::drawing_frame).as_ref(),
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

    pub(super) fn illustrations_changed(&self, session_id: i64) {
        self.events
            .emit(AppEvent::IllustrationsChanged { session_id });
    }

    /// Removes the files of `shas` no row uses any more (MC-DI13): a `.png` may be a delivered
    /// file or a drawing layer, so it goes only when the sha is neither (`store::sha_in_use`).
    pub(crate) fn forget_files(&self, shas: &[String]) -> Result<()> {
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

    /// The model's accepted spots and parts for the photo's drawing: the latest `spots` answer
    /// of an `illustrate` run of (session, photo) that has any (each kind on its own).
    pub(super) fn latest_spots(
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

    pub(super) fn latest_example(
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
    pub(super) fn model_parts(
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

    /// A hand action's change of one view, with every other drawing whose sheet it moves (MC-DI11).
    /// When the view cannot be composed now, its inputs are stored and the scan composes it.
    fn recompose_by_hand(
        &self,
        row: &Illustration,
        reason: &'static str,
        change: &dyn Fn(&SheetInput) -> Result<ViewChange>,
    ) -> Result<()> {
        let may_queue =
            self.illustrator_settings().auto && !self.session_published(row.session_id)?;
        self.recompose(&SheetWork {
            session_id: row.session_id,
            item_id: row.item_id,
            purpose: Purpose::Change,
            may_queue,
            run: None,
            reason,
            plan: true,
            changes: &|input| Ok(vec![change(input)?]),
            begin: &|_| Ok(Begin::Go(None)),
            finish: &|_, _| Ok(()),
        })?;
        self.illustrations_changed(row.session_id);
        Ok(())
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
            let exempt =
                row.is_some_and(|r| r.state == IllustrationState::Removed) || sizes.exempt(row);
            // DS7 (MC-DI10): the last plan found no scale at which its lines fit. A detail view
            // says so too; a run on its way says what it does.
            let too_many = run_place.is_none()
                && row.is_some_and(|r| settled(r.state) && is_too_many(r.sheet_key.as_deref()));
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
            let wait = wait.or(too_many.then_some(ViewWait::TooManyLines));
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
                    Some(("too_many_lines", _)) => Some(TOO_MANY_LINES.to_owned()),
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
        row.sheet_key = None;
        row.state = IllustrationState::Removed;
        row.approved = false;
        row.changed_at = self.clock.now_ms();
        self.store.research_transaction(|tx| {
            store::put_illustration(tx.conn(), &row, DrawingChange::Redrawn).map(|_| ())
        })?;
        if let Some(old) = old {
            self.forget_files(&[old])?;
        }
        // Its lines no longer hold the group's scale down (MC-DI10).
        self.illustrator_noted(row.session_id);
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
        // The session waited for the run: its plan is asked again.
        self.illustrator_noted(session_id);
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
                // The file shows the attempt that was swapped out: it stays until the other one
                // is composed, by the run queued below or, if that ends without one, by the scan.
                let asked = view.webp_sha.is_some();
                if view.approved || asked {
                    view.approved = false;
                    if asked {
                        view.sheet_key = Some(ASKED.to_owned());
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
        let reason = if show { "shown" } else { "not_on_piece" };
        self.recompose_by_hand(&row, reason, &|input| {
            let stored = input.row(id)?;
            let row = &stored.row;
            if !settled(row.state) {
                return Err(refused());
            }
            let drawing = stored.drawing.as_ref().ok_or_else(refused)?;
            let guide = &input.guide;
            let lines = place::view_lines(guide, row.view_id);
            let line = lines
                .iter()
                .find(|line| line.id == line_id)
                .ok_or_else(|| Error::NotFound(format!("line {line_id}")))?;
            let mut marks = stored.marks.clone();
            let applied = place::not_on_piece_lines(guide, &lines, &marks).contains(&line_id);
            if place::line_required(guide, line) || applied == !show {
                return Err(refused());
            }
            let entries = marks.as_object_mut().ok_or_else(refused)?;
            if show {
                entries.remove(&line_id.to_string());
            } else {
                entries.insert(line_id.to_string(), place::line_entry(line));
            }
            let framed = self.framed_with(drawing, stored.framing.as_ref())?;
            let human = place::human_points(&row.human_points);
            let placed =
                place::settled_framed(&row.geometry, &framed, guide, &lines, &human, &input.values);
            Ok(ViewChange {
                row: row.clone(),
                drawing: drawing.clone(),
                framing: stored.framing.clone(),
                marks,
                geometry: framed.unmap_geometry(&place::geometry_json(&placed)),
                lines,
                keeps_approval: !show,
            })
        })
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
        self.recompose_by_hand(&row, "points", &|input| {
            let stored = input.row(id)?;
            let row = &stored.row;
            if row.state == IllustrationState::Removed {
                return Err(refused());
            }
            let drawing = stored.drawing.as_ref().ok_or_else(refused)?;
            let (guide, values) = (&input.guide, &input.values);
            let lines = place::view_lines(guide, row.view_id);
            let Some(line) = lines.iter().find(|l| l.id == line_id) else {
                return Err(Error::NotFound(format!("line {line_id}")));
            };
            let parts_line = matches!(place::line_spec(line).rule, Rule::Parts { .. });
            let key = match (parts_line, part) {
                (false, None) => line_id.to_string(),
                (true, Some(i))
                    if i >= 1 && (i as usize) <= place::part_count(guide, line, values) =>
                {
                    place::part_key(&line_id.to_string(), i as usize)
                }
                _ => return Err(Error::InvalidValue(format!("part of line {line_id}"))),
            };
            let framed = self.framed_with(drawing, stored.framing.as_ref())?;
            let mut human = place::human_points(&row.human_points);
            match ends {
                // MC-DI8: Place points takes points on the sheet; they are stored in the unframed
                // drawing's coordinates.
                Some(ends) => {
                    let sheet = self.bare_sheet(input, row.view_id, &framed)?;
                    human.insert(
                        key,
                        NormEnds {
                            a: sheet.to_drawing(ends.a),
                            b: sheet.to_drawing(ends.b),
                        },
                    );
                }
                None => {
                    if human.remove(&key).is_none() {
                        return Err(refused());
                    }
                }
            }
            let (spots, parts) = self.answers_of(row, drawing, guide, &lines, &framed)?;
            let placed =
                place::place_framed(&framed, guide, &lines, &spots, &parts, &human, values).0;
            let mut row = row.clone();
            row.human_points =
                serde_json::to_string(&human).map_err(|e| Error::InvalidData(e.to_string()))?;
            Ok(ViewChange {
                row,
                drawing: drawing.clone(),
                framing: stored.framing.clone(),
                marks: stored.marks.clone(),
                geometry: framed.unmap_geometry(&place::geometry_json(&placed)),
                lines,
                keeps_approval: true,
            })
        })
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

    /// ID3 (08D §7.2), DS8 (MC-DI8 "Points"): what Place points shows: the sheet without its
    /// lines, and every line of the view with its ends normalised on it.
    pub fn illustration_points_get(&self, id: i64) -> Result<PlaceView> {
        self.place_view(id, true)
    }

    /// The drawing layer alone, as framed, and every line of the view with its ends normalised on
    /// it: what the measuring page shows (MC-DI13: it keeps the old composition).
    pub fn illustration_drawing_get(&self, id: i64) -> Result<PlaceView> {
        self.place_view(id, false)
    }

    fn place_view(&self, id: i64, on_sheet: bool) -> Result<PlaceView> {
        let row = self.illustration_row(id)?;
        if row.state == IllustrationState::Removed {
            return Err(refused());
        }
        let drawing = self.drawing_row(&row)?.ok_or_else(refused)?;
        let guide = self.guide_of_session(row.session_id)?;
        let lines = place::view_lines(&guide, row.view_id);
        // FR.4 (UCe): Place points works on the framed layer, as shown.
        let framed = self.framed_of(&row, &drawing)?;
        let sheet = if on_sheet {
            let input = self.sheet_input(row.session_id, row.item_id, None)?;
            Some(self.bare_sheet(&input, row.view_id, &framed)?)
        } else {
            None
        };
        let (fw, fh) = framed.framed_size;
        let (fw, fh) = (f64::from(fw.max(1)), f64::from(fh.max(1)));
        // A pixel of the framed layer, normalised on what is shown.
        let norm = |p: (f64, f64)| match &sheet {
            Some(sheet) => sheet.of_framed(p),
            None => ((p.0 / fw).clamp(0.0, 1.0), (p.1 / fh).clamp(0.0, 1.0)),
        };
        let shown_ends = |spec: &LineSpec, e: &Ends| match &sheet {
            Some(sheet) => sheet.ends(spec, e),
            None => (norm(e.a), norm(e.b)),
        };
        let values = self.values_of(&row, &guide, &lines)?;
        // LA6 (g): a line without stored geometry is shown where its rule puts it (no call).
        let human = place::human_points(&row.human_points);
        let placed = place::settled_framed(&row.geometry, &framed, &guide, &lines, &human, &values);
        let human = framed.map_human(&human);
        let labels = self.field_labels()?;
        let mut listed = Vec::new();
        for (line, (spec, placed)) in lines.iter().zip(&placed) {
            let place_line = |name: String, part: Option<u32>, ends: Option<&Ends>| {
                let shown = ends.map(|e| shown_ends(spec, e));
                PlaceLine {
                    line_id: line.id,
                    name,
                    side: store::name_of(&spec.side),
                    direction: store::name_of(&spec.direction),
                    a: shown.map(|(a, _)| a),
                    b: shown.map(|(_, b)| b),
                    origin: ends.map(|e| store::name_of(&e.origin)),
                    part,
                }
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
                                    a: stored.map(|e| norm((e.a.0 * fw, e.a.1 * fh))),
                                    b: stored.map(|e| norm((e.b.0 * fw, e.b.1 * fh))),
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
        let (drawing_path, (width, height)) = match &sheet {
            Some(sheet) => (
                self.sheet_to_file(&sheet_png(&sheet.image))?,
                sheet.image.dimensions(),
            ),
            None => (
                self.render_to_file(&webp_lossless(&framed.framed.drawing))?,
                framed.framed_size,
            ),
        };
        Ok(PlaceView {
            drawing_path,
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
        self.reframe(&row, Some(&values))
    }

    /// FR.3: clears the framing and recomposes once with no call (the unframed WebP again).
    pub fn illustration_frame_clear(&self, id: i64) -> Result<()> {
        let row = self.illustration_row(id)?;
        self.reframe(&row, None)
    }

    /// FR.2: the view recomposed on the new framing: the model's answers accepted on the
    /// unframed layer, mapped with the photographer's points into the framed one, every line
    /// placed again there (rule lines on the framed silhouette); stored with the framing.
    fn reframe(&self, row: &Illustration, values: Option<&CompositionValues>) -> Result<()> {
        self.recompose_by_hand(row, "framing", &|input| {
            let stored = input.row(row.id)?;
            let drawing = stored
                .drawing
                .as_ref()
                .filter(|_| frameable(&stored.row))
                .ok_or_else(refused)?;
            let guide = &input.guide;
            let lines = place::view_lines(guide, stored.row.view_id);
            let framed = self.framed_with(drawing, values)?;
            let human = place::human_points(&stored.row.human_points);
            let (spots, parts) = self.answers_of(&stored.row, drawing, guide, &lines, &framed)?;
            let placed = place::place_framed(
                &framed,
                guide,
                &lines,
                &spots,
                &parts,
                &human,
                &input.values,
            )
            .0;
            Ok(ViewChange {
                row: stored.row.clone(),
                drawing: drawing.clone(),
                framing: values.cloned(),
                marks: stored.marks.clone(),
                geometry: framed.unmap_geometry(&place::geometry_json(&placed)),
                lines,
                keeps_approval: false,
            })
        })?;
        tracing::info!(target: LOG, "illustrator.framed illustration={} calls=0", row.id);
        Ok(())
    }

    fn render_to_file(&self, bytes: &[u8]) -> Result<PathBuf> {
        self.shown_file(bytes, "webp")
    }

    /// A sheet made to be shown, kept where the other pictures made to be shown are.
    pub(crate) fn sheet_to_file(&self, png: &[u8]) -> Result<PathBuf> {
        self.shown_file(png, "png")
    }

    fn shown_file(&self, bytes: &[u8], ending: &str) -> Result<PathBuf> {
        let sha = crate::files::sha256_hex(bytes);
        let dir = self.data_dir.join("illustrations").join("render");
        std::fs::create_dir_all(&dir).map_err(|e| Error::InvalidData(e.to_string()))?;
        let path = dir.join(format!("{sha}.{ending}"));
        if !path.is_file() {
            std::fs::write(&path, bytes).map_err(|e| Error::InvalidData(e.to_string()))?;
        }
        Ok(path)
    }

    /// KG.2, DS8: the drawing on its sheet as it is delivered, `highlight` in the highlight
    /// colour, numbers on or off.
    pub fn illustration_render(
        &self,
        id: i64,
        highlight: Option<i64>,
        numbers: bool,
    ) -> Result<PathBuf> {
        let row = self.illustration_row(id)?;
        if row.drawing_id.is_none() {
            return Err(refused());
        }
        let input = self.sheet_input(row.session_id, row.item_id, None)?;
        self.sheet_to_file(&self.sheet_image(&input, id, None, highlight, numbers)?)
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

/// FR (UCe): a view that may be framed: it has a drawing and is not removed or out of date. DS7:
/// also while it waits for a size or its lines do not fit (a crop can make room for them).
fn frameable(row: &Illustration) -> bool {
    row.drawing_id.is_some() && settled(row.state)
}

/// A drawing that takes part in the product's plan.
fn settled(state: IllustrationState) -> bool {
    matches!(
        state,
        IllustrationState::ToCheck | IllustrationState::NeedsCheck | IllustrationState::NeedsPoints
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
