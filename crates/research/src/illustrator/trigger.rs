//! When an `illustrate` run is queued (master plan illustrator §5 DI5.1, DI5.2): the scan of
//! noted sessions on every runner turn, the source photo of each guide view's container, the
//! quiet timer, and the one-run-per-(item, photo) insert. The trigger queues a photo only once:
//! after any `illustrate` run for (item, photo) has existed, only an action queues it again,
//! except that a view whose container now holds another photo follows it once (FP.2). A view
//! without a size starts nothing (DS6, MC-DI12): the scan after its last value does.

use std::collections::{BTreeSet, HashMap};

use psm_core::{
    Error, Result,
    domain::{
        dimension_guide::{DimensionGuide, GuideView},
        illustration::{DeliveredFormat, Illustration, IllustrationState},
        session::PublishStep,
    },
    ports::store::StoreTx,
    services::{dimension_guide::DimensionGuideService, template_placement::session_view_at},
};
use psm_illustrate::sheet::scale::GroupScale;
use rusqlite::params;
use serde_json::json;

use super::{
    IllustratorJob, LOG, RunKind, SNAPSHOT_KEY, config::ExportShape, sheet_plan::Recomposed,
};
use crate::{
    domain::{RunState, RunTrigger},
    images::source,
    service::ResearchService,
    store::{self, NewRun, RunRow},
};

/// The illustrator's in-memory state (DI5.2): sessions noted since the last turn (with the
/// instant they were noted) and the pending quiet timers per (session, source photo).
#[derive(Debug, Default)]
pub struct IllustratorLive {
    pub noted: HashMap<i64, i64>,
    pub guide_saved: BTreeSet<String>,
    pub quiet: HashMap<(i64, i64), i64>,
    pub scanned_once: bool,
    pub shape_seen: Option<ExportShape>,
    /// PD1 (f): the published sessions whose skip was logged in this service's life.
    pub skipped_published: BTreeSet<i64>,
    /// UCl VW.3: the (session, view, photo) whose placing run the scan queued in this service's
    /// life; each is queued at most once (a new service starts empty).
    pub placed_views: BTreeSet<(i64, i64, i64)>,
    /// UCl VW.6: per session, the views the last scan found `preparing` (`false`) or `ready`
    /// (`true`); the scan's event is sent when this changes.
    pub shot_states: HashMap<i64, Vec<(i64, bool)>>,
    /// DS6: per session, the views the last scan found without a size; the scan's event is sent
    /// when this changes, so a card says at once that it waits, or no longer does.
    pub waits: HashMap<i64, BTreeSet<i64>>,
    /// DS7: per (session, scale group), what the scale search was last asked with (a hash) and
    /// what it answered, so a scan of an unchanged product draws nothing.
    pub scales: HashMap<(i64, String), (String, GroupScale)>,
}

/// One photo the scan would queue (VW.3): `place` with the views that asked for it, or `draw`.
struct Candidate {
    photo: i64,
    kind: RunKind,
    views: Vec<i64>,
}

/// A view's row the scan writes because its photo's latest run failed (VW.2).
struct FailedView {
    view: i64,
    photo: i64,
    run: i64,
}

/// What `queue_illustrate` did (RT.1): the new run's id, or refused because a run for the same
/// (item, photo) is queued or running (`running`: that run has started).
pub(crate) enum Queued {
    Queued(i64),
    Busy { running: bool },
}

/// The job of a queued or running `illustrate` run, from its settings snapshot (queued: the job
/// alone under `illustrator`; started: the whole config, whose `illustrator` is the job).
pub fn job_of(run: &RunRow) -> Option<IllustratorJob> {
    let text = run.settings_snapshot.as_deref()?;
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    serde_json::from_value(value.get(SNAPSHOT_KEY)?.clone()).ok()
}

/// The queued or running `illustrate` runs of a session (or app-wide).
pub(crate) fn open_runs(conn: &rusqlite::Connection, session: Option<i64>) -> Result<Vec<RunRow>> {
    Ok(store::illustrate_runs(conn, session)?
        .into_iter()
        .filter(|r| matches!(r.state, RunState::Queued | RunState::Running))
        .collect())
}

impl ResearchService {
    /// A session's photos, values or placement may have changed: the next runner turn scans it
    /// (DI5.2, DI5.7). Never fails; cheap (in memory).
    pub fn illustrator_noted(&self, session_id: i64) {
        self.illustrator_noted_at(session_id, self.clock.now_ms());
    }

    /// As [`Self::illustrator_noted`], for a change heard at `at_ms` (the wiring hears events
    /// and tells the engine at its next turn; the quiet time runs from the change).
    pub fn illustrator_noted_at(&self, session_id: i64, at_ms: i64) {
        if let Ok(mut state) = self.state.lock() {
            let noted = state.illustrator.noted.entry(session_id).or_insert(at_ms);
            *noted = (*noted).min(at_ms);
        }
    }

    /// A saved guide notes all sessions of its item type on the next turn (LN2).
    pub fn illustrator_guide_saved(&self, item_type: &str) {
        if let Ok(mut state) = self.state.lock() {
            state.illustrator.guide_saved.insert(item_type.to_owned());
        }
        self.events.emit(psm_core::events::AppEvent::GuideSaved {
            item_type: item_type.to_owned(),
        });
    }

    /// Each container of the session's template → the photo placed in it now (DI5.2: the
    /// template view's `slot` = the container's `final_no`), or `None`.
    pub(crate) fn container_sources(&self, session_id: i64) -> Result<HashMap<i64, Option<i64>>> {
        let view = session_view_at(self.store.as_ref(), self.clock.now_ms(), session_id)?;
        Ok(view
            .containers
            .iter()
            .map(|c| {
                let photo = view
                    .photos
                    .iter()
                    .find(|p| p.slot == Some(c.final_no))
                    .map(|p| p.photo_id);
                (c.id, photo)
            })
            .collect())
    }

    /// UCl (§4.3), UCm SC.2: each view of `guide` → the photo it is drawn from now: the owner's
    /// chosen shot while in force, else the photo in the view's container, `None` without a
    /// container or a photo. Every per-view reader goes through it.
    pub(crate) fn view_sources(
        &self,
        session_id: i64,
        guide: &DimensionGuide,
    ) -> Result<HashMap<i64, Option<i64>>> {
        let containers = self.container_sources(session_id)?;
        let chosen = self.chosen_shots(session_id)?;
        Ok(guide
            .views
            .iter()
            .map(|v| {
                let container = v
                    .container_id
                    .and_then(|c| containers.get(&c).copied().flatten());
                (v.id, chosen.get(&v.id).copied().or(container))
            })
            .collect())
    }

    /// SC.2: the session's stored choices in force (view → photo): the photo is still in the
    /// session and not `deleted`.
    pub(crate) fn chosen_shots(&self, session_id: i64) -> Result<HashMap<i64, i64>> {
        self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut out = HashMap::new();
            for (view, photo) in store::shot_choices(conn, session_id)? {
                if choice_out(conn, session_id, photo)?.is_none() {
                    out.insert(view, photo);
                }
            }
            Ok(out)
        })
    }

    /// SC.4: drops the session's choices no longer in force (logged `shot_dropped`); whether any
    /// was dropped.
    fn drop_stale_choices(&self, session_id: i64) -> Result<bool> {
        let dropped = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let mut dropped = Vec::new();
            for (view, photo) in store::shot_choices(conn, session_id)? {
                if let Some(reason) = choice_out(conn, session_id, photo)? {
                    store::shot_choice_drop(conn, session_id, view)?;
                    dropped.push((view, photo, reason));
                }
            }
            Ok(dropped)
        })?;
        for (view, photo, reason) in &dropped {
            tracing::info!(
                target: LOG,
                "illustrator.shot_dropped session={session_id} view={view} photo={photo} reason={reason}"
            );
        }
        Ok(!dropped.is_empty())
    }

    /// DI5.1: queues one `illustrate` run, unless one is already queued or running for (item,
    /// photo) (the check and the insert share one transaction). Returns the run's id, or `None`
    /// when refused (logged).
    pub(crate) fn queue_illustrate(
        &self,
        session_id: i64,
        item_id: i64,
        job: IllustratorJob,
    ) -> Result<Queued> {
        self.queue_illustrate_with(session_id, item_id, job, |_| Ok(()))
    }

    /// `queue_illustrate` with `also` written in the same transaction, whether or not the run
    /// is queued (IC4 TP2: the tap is stored with its run).
    pub(crate) fn queue_illustrate_with(
        &self,
        session_id: i64,
        item_id: i64,
        job: IllustratorJob,
        also: impl FnOnce(&rusqlite::Connection) -> Result<()>,
    ) -> Result<Queued> {
        let now = self.clock.now_ms();
        let snapshot = json!({ SNAPSHOT_KEY: job }).to_string();
        let id = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            also(conn)?;
            let busy = store::illustrate_runs_of_item(conn, item_id)?
                .into_iter()
                .find(|r| {
                    matches!(r.state, RunState::Queued | RunState::Running)
                        && job_of(r).is_some_and(|j| j.photo_id == job.photo_id)
                });
            if let Some(run) = busy {
                return Ok(Queued::Busy {
                    running: run.state == RunState::Running,
                });
            }
            let id = store::insert_run(
                conn,
                &NewRun {
                    item_id,
                    session_id,
                    trigger: RunTrigger::Illustrate,
                    state: RunState::Queued,
                    queued_at: now,
                    started_at: None,
                    settings_snapshot: None,
                    form_snapshot: None,
                    input_snapshot: None,
                },
            )?;
            conn.execute(
                "UPDATE research_runs SET settings_snapshot=?1 WHERE id=?2",
                params![snapshot, id],
            )
            .map_err(store::db)?;
            Ok(Queued::Queued(id))
        })?;
        let kind = store::name_of(&job.kind);
        match id {
            Queued::Queued(id) => {
                tracing::info!(
                    target: LOG,
                    "illustrator.queued run={id} session={session_id} photo={} kind={kind}",
                    job.photo_id
                );
                self.changed(session_id);
                self.events
                    .emit(psm_core::events::AppEvent::IllustrationsChanged { session_id });
            }
            Queued::Busy { .. } => tracing::info!(
                target: LOG,
                "illustrator.queue_refused session={session_id} photo={} kind={kind} reason=busy",
                job.photo_id
            ),
        }
        Ok(id)
    }

    /// DI5.2 (and DI5.6, DI5.7 from ID2·U4): one runner turn's scan of the noted sessions, the
    /// sessions with a quiet timer, and on the first turn every session.
    pub fn illustrator_scan(&self) -> Result<()> {
        let now = self.clock.now_ms();
        let shape = self.illustrator_settings().export.shape;
        let (noted, saved_types, timers, first) = {
            let mut state = self
                .state
                .lock()
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            let live = &mut state.illustrator;
            let first = !live.scanned_once || live.shape_seen != Some(shape);
            if let Some(old) = live.shape_seen
                && old != shape
            {
                tracing::info!(target: LOG, "illustrator.shape_changed shape={}", shape.as_str());
            }
            live.shape_seen = Some(shape);
            live.scanned_once = true;
            let noted = std::mem::take(&mut live.noted);
            let saved_types = std::mem::take(&mut live.guide_saved);
            let timers: BTreeSet<i64> = live.quiet.keys().map(|(s, _)| *s).collect();
            (noted, saved_types, timers, first)
        };
        let mut sessions: BTreeSet<i64> = noted.keys().copied().chain(timers).collect();
        for item_type in saved_types {
            let ids: Vec<i64> = self.store.research_transaction(|tx| {
                let mut stmt = tx.conn().prepare(
                    "SELECT s.id FROM sessions s JOIN items i ON i.id=s.item_id WHERE i.item_type=?1 ORDER BY s.id"
                ).map_err(store::db)?;
                stmt.query_map(params![item_type], |r| r.get(0))
                    .map_err(store::db)?
                    .collect::<rusqlite::Result<Vec<i64>>>()
                    .map_err(store::db)
            })?;
            tracing::info!(target: LOG, "illustrator.guide_saved item_type={item_type:?} sessions={}", ids.len());
            sessions.extend(ids);
        }
        if first {
            let all: Vec<i64> = self.store.research_transaction(|tx| {
                let mut stmt = tx
                    .conn()
                    .prepare("SELECT id FROM sessions WHERE item_id IS NOT NULL ORDER BY id")
                    .map_err(store::db)?;
                let rows = stmt
                    .query_map([], |r| r.get(0))
                    .map_err(store::db)?
                    .collect::<rusqlite::Result<Vec<i64>>>()
                    .map_err(store::db)?;
                Ok(rows)
            })?;
            sessions.extend(all);
        }
        for session_id in sessions {
            let noted_at = noted.get(&session_id).copied().unwrap_or(now);
            if let Err(error) = self.scan_session(session_id, noted_at, now) {
                tracing::warn!(target: LOG, session_id, %error, "illustrator: session not scanned");
            }
        }
        Ok(())
    }

    /// GS.5, GS.6: the session's effective guide (the Original changed by the set its template
    /// uses for the item); every guide read of the illustrator goes through it.
    pub(crate) fn effective_guide(&self, session_id: i64) -> Result<DimensionGuide> {
        DimensionGuideService::new(self.store.as_ref()).for_session(session_id)
    }

    /// The session's guide, when its item type has a view with a container.
    fn session_guide(&self, session_id: i64) -> Result<Option<(i64, DimensionGuide)>> {
        let item = self
            .store
            .research_transaction(|tx| Ok(tx.session(session_id).ok().and_then(|s| s.item_id)))?;
        let Some(item_id) = item else {
            return Ok(None);
        };
        let guide = self.effective_guide(session_id)?;
        if guide.views.iter().all(|v| v.container_id.is_none()) {
            return Ok(None);
        }
        Ok(Some((item_id, guide)))
    }

    /// PD1 (a): whether the session is published (its last publish confirmed, whatever changed
    /// since): the automatic trigger never starts a run for it.
    pub(crate) fn session_published(&self, session_id: i64) -> Result<bool> {
        self.store
            .research_transaction(|tx| Ok(tx.session(session_id)?.published_at.is_some()))
    }

    pub(crate) fn publish_under_way(&self, session_id: i64) -> Result<bool> {
        self.store.research_transaction(|tx| {
            Ok(tx.latest_publish(session_id)?.is_some_and(|p| {
                matches!(
                    p.step,
                    PublishStep::Held
                        | PublishStep::Prepare
                        | PublishStep::Upload
                        | PublishStep::Update
                        | PublishStep::Describe
                )
            }))
        })
    }

    fn scan_session(&self, session_id: i64, noted_at: i64, now: i64) -> Result<()> {
        let Some((guide, sources)) = self.scan_views(session_id, noted_at, now)? else {
            return Ok(());
        };
        self.shot_event(session_id, &guide, &sources)
    }

    /// VW.6: the session's views without a row whose photo has no open run are `preparing` or
    /// `ready` (VW.1); when that set changed since the last scan (and is not empty), one
    /// `IllustrationsChanged`, so a card leaves `preparing` when the preview arrives.
    fn shot_event(
        &self,
        session_id: i64,
        guide: &DimensionGuide,
        sources: &HashMap<i64, Option<i64>>,
    ) -> Result<()> {
        let states: Vec<(i64, bool)> = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let rows = store::illustrations(conn, session_id)?;
            let open = open_runs(conn, Some(session_id))?;
            let mut out = Vec::new();
            for view in &guide.views {
                let Some(photo) = sources.get(&view.id).copied().flatten() else {
                    continue;
                };
                if rows.iter().any(|r| r.view_id == view.id)
                    || open
                        .iter()
                        .any(|r| job_of(r).is_some_and(|j| j.photo_id == photo))
                {
                    continue;
                }
                out.push((view.id, source(tx, photo)?.is_some()));
            }
            Ok(out)
        })?;
        let changed = {
            let mut state = self
                .state
                .lock()
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            let seen = &mut state.illustrator.shot_states;
            let changed = seen.get(&session_id) != Some(&states);
            if states.is_empty() {
                seen.remove(&session_id);
            } else {
                seen.insert(session_id, states.clone());
            }
            changed
        };
        if changed && !states.is_empty() {
            self.events
                .emit(psm_core::events::AppEvent::IllustrationsChanged { session_id });
        }
        Ok(())
    }

    /// One session's scan (DI5.2, VW.1–VW.3); its guide and view sources, `None` without a
    /// guide view on a container.
    #[allow(clippy::type_complexity)] // The guide and view map the scan read, handed to VW.6.
    fn scan_views(
        &self,
        session_id: i64,
        noted_at: i64,
        now: i64,
    ) -> Result<Option<(DimensionGuide, HashMap<i64, Option<i64>>)>> {
        let Some((item_id, guide)) = self.session_guide(session_id)? else {
            self.clear_timers(session_id, &[])?;
            return Ok(None);
        };
        // PD1 (a): read once per scan; only a person's action starts a run for it.
        let published = self.session_published(session_id)?;
        let settings = self.illustrator_settings();
        // SC.4: a chosen shot deleted or moved out of the session is dropped first.
        let dropped = self.drop_stale_choices(session_id)?;
        let sources = self.view_sources(session_id, &guide)?;
        // DS6 (MC-DI12): which views can be sized now, asked before anything is spent.
        let sizes = self.session_sizes(&guide, session_id, item_id)?;
        let waits_changed = {
            let mut state = self
                .state
                .lock()
                .map_err(|e| Error::InvalidData(e.to_string()))?;
            let now = sizes.waiting();
            state
                .illustrator
                .waits
                .insert(session_id, now.clone())
                .unwrap_or_default()
                != now
        };
        // DI5.6: the source change. Then MC-DI11: the drawings whose sheet changed, with no call.
        let out_of_date = self.mark_out_of_date(session_id, &guide, &sources)?;
        // A plan that could not be stored leaves every drawing as it was; the photos of the
        // session are still looked at below.
        let recomposed = self
            .recompose_session(session_id, item_id, settings.auto && !published)
            .unwrap_or_else(|error| {
                tracing::warn!(target: LOG, session_id, %error, "illustrator: sheets not recomposed");
                Recomposed::default()
            });
        let withheld = recomposed.withheld;
        if dropped || out_of_date || recomposed.changed || waits_changed {
            self.events
                .emit(psm_core::events::AppEvent::IllustrationsChanged { session_id });
        }
        // VW.3: the views of this session already given their placing run in this service life.
        let placed: BTreeSet<(i64, i64)> = self
            .state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .illustrator
            .placed_views
            .iter()
            .filter(|(s, _, _)| *s == session_id)
            .map(|(_, view, photo)| (*view, *photo))
            .collect();
        let (candidates, failed) = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            let rows = store::illustrations(conn, session_id)?;
            // Every `illustrate` run of the item, in any state (review r1 R1-1): a photo that
            // already had one — open, finished, failed or cancelled — is never drawn again by
            // the trigger; only Draw, Redraw or Send back draw it (FP.2's follow aside).
            let item_runs: Vec<RunRow> = store::illustrate_runs_of_item(conn, item_id)?;
            let source_of = |view: &GuideView| sources.get(&view.id).copied().flatten();
            let mut photos: Vec<i64> = Vec::new();
            for photo in guide.views.iter().filter_map(source_of) {
                if !photos.contains(&photo) {
                    photos.push(photo);
                }
            }
            let mut out: Vec<Candidate> = Vec::new();
            let mut failed: Vec<FailedView> = Vec::new();
            for photo in photos {
                let views: Vec<&GuideView> = guide
                    .views
                    .iter()
                    .filter(|v| source_of(v) == Some(photo))
                    .collect();
                let row_of = |view: &GuideView| rows.iter().find(|r| r.view_id == view.id);
                // MC-DI12: some view of the photo not removed (no row: not removed) can be drawn.
                let open_views: Vec<&GuideView> = views
                    .iter()
                    .copied()
                    .filter(|v| row_of(v).is_none_or(|r| r.state != IllustrationState::Removed))
                    .collect();
                let startable = sizes.startable(&open_views);
                let ready = source(tx, photo)?.is_some();
                let drawn = store::latest_styled_drawing(conn, session_id, photo)?.is_some();
                let photo_runs: Vec<&RunRow> = item_runs
                    .iter()
                    .filter(|r| job_of(r).is_some_and(|j| j.photo_id == photo))
                    .collect();
                let had_run = !photo_runs.is_empty();
                let open = photo_runs
                    .iter()
                    .any(|r| matches!(r.state, RunState::Queued | RunState::Running));
                let latest = photo_runs.iter().max_by_key(|r| (r.queued_at, r.id));
                let latest_failed = latest.is_some_and(|r| r.state == RunState::Failed);
                // FP.2: the view follows the photo now in its container. Some view of the photo
                // is out of date and no run for the photo was queued since it was marked (the
                // latest mark is the weakest condition); never after its latest run failed (LF.3).
                let follow_mark = views
                    .iter()
                    .filter_map(|v| row_of(v))
                    .filter(|r| r.state == IllustrationState::OutOfDate)
                    .map(|r| r.changed_at)
                    .max();
                let follow = !latest_failed
                    && follow_mark
                        .is_some_and(|mark| !photo_runs.iter().any(|r| r.queued_at >= mark));
                // VW.1: nothing while the photo's preview is not ready (`preparing`) or a run of
                // the photo is open (its delivery writes every view of the photo, P10).
                if !ready || open {
                    continue;
                }
                // DS6: a view "Back to shot N" sent to this photo while it waited (its row holds
                // no source photo): started once its size is there, whatever the photo's past.
                let followed: Vec<&Illustration> = views
                    .iter()
                    .filter(|v| sizes.wait(v.id).is_none())
                    .filter_map(|v| row_of(v))
                    .filter(|r| {
                        r.state == IllustrationState::OutOfDate && r.source_photo_id.is_none()
                    })
                    .collect();
                let follow_held = followed
                    .iter()
                    .map(|r| r.changed_at)
                    .max()
                    .is_some_and(|mark| !photo_runs.iter().any(|r| r.queued_at >= mark));
                let bare: Vec<i64> = views
                    .iter()
                    .filter(|v| row_of(v).is_none() && sizes.wait(v.id).is_none())
                    .map(|v| v.id)
                    .collect();
                if drawn {
                    // VW.1, VW.3: a view without a row gets the photo's drawing re-placed.
                    let place: Vec<i64> = bare
                        .into_iter()
                        .chain(followed.iter().filter(|_| follow_held).map(|r| r.view_id))
                        .filter(|view| !placed.contains(&(*view, photo)))
                        .collect();
                    if !place.is_empty() {
                        out.push(Candidate {
                            photo,
                            kind: RunKind::Place,
                            views: place,
                        });
                    }
                } else if latest_failed && !follow_held {
                    // VW.2: the photo's latest run failed: the view shows that failure at once.
                    if let Some(run) = latest {
                        for view in bare {
                            let row = Illustration {
                                id: 0,
                                session_id,
                                item_id,
                                view_id: view,
                                drawing_id: None,
                                source_photo_id: Some(photo),
                                state: IllustrationState::Failed,
                                approved: false,
                                reason: run.error.clone(),
                                geometry: "{}".into(),
                                human_points: "{}".into(),
                                values_snapshot: "{}".into(),
                                webp_sha: None,
                                file_format: DeliveredFormat::Webp,
                                sheet_key: None,
                                changed_at: now,
                            };
                            store::put_illustration(conn, &row, store::DrawingChange::Redrawn)?;
                            failed.push(FailedView {
                                view,
                                photo,
                                run: run.id,
                            });
                        }
                    }
                } else if startable && (!had_run || follow || follow_held) {
                    // DI5.2: a photo never drawn (or followed, FP.2) is drawn.
                    out.push(Candidate {
                        photo,
                        kind: RunKind::Draw,
                        views: Vec::new(),
                    });
                }
            }
            Ok((out, failed))
        })?;
        for f in &failed {
            tracing::info!(
                target: LOG,
                "illustrator.view_failed session={session_id} view={} photo={} run={}",
                f.view,
                f.photo,
                f.run
            );
        }
        if !failed.is_empty() {
            self.events
                .emit(psm_core::events::AppEvent::IllustrationsChanged { session_id });
        }
        let photos: Vec<i64> = candidates.iter().map(|c| c.photo).collect();
        if !settings.auto {
            self.clear_timers(session_id, &photos)?;
            return Ok(Some((guide, sources)));
        }
        if published {
            // PD1 (b): nothing queued and no timer kept; PD1 (f): logged once per service life.
            self.clear_timers(session_id, &[])?;
            if !candidates.is_empty() || withheld {
                let first = self
                    .state
                    .lock()
                    .map_err(|e| Error::InvalidData(e.to_string()))?
                    .illustrator
                    .skipped_published
                    .insert(session_id);
                if first {
                    tracing::info!(
                        target: LOG,
                        "illustrator.skipped session={session_id} reason=published"
                    );
                }
            }
            return Ok(Some((guide, sources)));
        }
        self.clear_timers(session_id, &photos)?;
        let quiet_ms = i64::from(settings.quiet_seconds).saturating_mul(1_000);
        for candidate in candidates {
            let photo = candidate.photo;
            let since = {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|e| Error::InvalidData(e.to_string()))?;
                *state
                    .illustrator
                    .quiet
                    .entry((session_id, photo))
                    .or_insert(noted_at)
            };
            if !quiet_elapsed(since, now, quiet_ms) {
                continue;
            }
            self.state
                .lock()
                .map_err(|e| Error::InvalidData(e.to_string()))?
                .illustrator
                .quiet
                .remove(&(session_id, photo));
            let queued = self.queue_illustrate(
                session_id,
                item_id,
                IllustratorJob {
                    photo_id: photo,
                    kind: candidate.kind,
                    note: None,
                },
            )?;
            // VW.3: a placing run is queued at most once per (session, view, photo) per service
            // life; recorded only when it was actually queued (P10).
            if let Queued::Queued(run) = queued
                && candidate.kind == RunKind::Place
            {
                self.state
                    .lock()
                    .map_err(|e| Error::InvalidData(e.to_string()))?
                    .illustrator
                    .placed_views
                    .extend(
                        candidate
                            .views
                            .iter()
                            .map(|view| (session_id, *view, photo)),
                    );
                for view in &candidate.views {
                    tracing::info!(
                        target: LOG,
                        "illustrator.view_placed session={session_id} view={view} photo={photo} run={run}"
                    );
                }
            }
        }
        Ok(Some((guide, sources)))
    }

    /// Drops the session's quiet timers whose photo is no longer a candidate.
    fn clear_timers(&self, session_id: i64, keep: &[i64]) -> Result<()> {
        self.state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .illustrator
            .quiet
            .retain(|(s, p), _| *s != session_id || keep.contains(p));
        Ok(())
    }
}

/// SC.2, SC.4: why a chosen photo is no longer in force (`deleted`: classified out or gone;
/// `moved`: in another session), `None` while it is.
pub(crate) fn choice_out(
    conn: &rusqlite::Connection,
    session_id: i64,
    photo_id: i64,
) -> Result<Option<&'static str>> {
    Ok(match store::photo_session_class(conn, photo_id)? {
        None => Some("deleted"),
        Some((session, _)) if session != session_id => Some("moved"),
        Some((_, class)) if class == "deleted" => Some("deleted"),
        Some(_) => None,
    })
}

/// DI5.2's quiet rule: a candidate queues once `quiet_ms` have passed since its timer started.
pub fn quiet_elapsed(since_ms: i64, now_ms: i64, quiet_ms: i64) -> bool {
    now_ms.saturating_sub(since_ms) >= quiet_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_timer_rule() {
        assert!(!quiet_elapsed(1_000, 1_500, 1_000));
        assert!(quiet_elapsed(1_000, 2_000, 1_000));
        assert!(quiet_elapsed(1_000, 2_100, 1_000));
        assert!(quiet_elapsed(1_000, 1_000, 0));
    }
}
