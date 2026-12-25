//! The life of a run around `execute` (MC-A6): when a run row is created, when it may start and
//! in which order, the start transaction, and what the status says when research cannot run.

use std::{collections::HashMap, time::Instant};

use psm_core::{
    Error, Result,
    domain::photo::Classification,
    ports::store::{Store, StoreTx},
};
use rusqlite::params;

use crate::{
    api::{
        IllustratorOverview, QueueView, Reason, ResearchStatus, RunView, SessionResearch, StepView,
        WriterOverview,
    },
    config::{ResearchConfig, ResearchSettings},
    domain::{Prerequisite, RunState, RunTrigger, Stage},
    images::{eligible, source},
    job::KIND,
    rules::{
        cost::{day_spend, parse_micro_usd},
        mentions::legacy_step_text,
        photo_plan::{PhotoCandidate, look_at},
        run_rules::{
            InputSnapshot, MayStart, PrerequisiteInput, StartInput, arranged_queues, first_failing,
            may_start, start_order,
        },
        write_table::never_written,
    },
    service::{ResearchService, form_snapshot},
    shop::ShopFacts,
    store::{self, NewRun, RunRow},
};

/// The error of a queued look or writer run cancelled by Research / Run again (WC1.9).
pub const STARTED_AGAIN: &str = "research started again";
/// CR32: how far back today's spend reads the ledger (any local day starts less than two days
/// before now, whatever the time zone).
const TODAY_LOOKBACK_MS: i64 = 2 * 86_400_000;

/// The instant of each session's last change, used for the missing-source wait.
#[derive(Debug, Default)]
pub struct LiveState {
    pub last_change: HashMap<i64, Instant>,
    /// ID2 (DI5.2): the illustrator's noted sessions and quiet timers.
    pub illustrator: crate::illustrator::trigger::IllustratorLive,
}

/// QS.1: where an open run stands: running, or queued with how many runs start before it (the
/// running run counts as one).
pub(crate) struct RunPlace {
    pub running: bool,
    pub before: u32,
}

/// QS.1: the running runs → `{running, before: 0}`; the queued ones, in start order →
/// `{before: index + running count}`.
fn run_places(running: &[RunRow], line: &[RunRow]) -> HashMap<i64, RunPlace> {
    let mut places = HashMap::new();
    for run in running {
        places.insert(
            run.id,
            RunPlace {
                running: true,
                before: 0,
            },
        );
    }
    for (index, run) in line.iter().enumerate() {
        places.insert(
            run.id,
            RunPlace {
                running: false,
                before: u32::try_from(index + running.len()).unwrap_or(u32::MAX),
            },
        );
    }
    places
}

/// The research photos of a session, as counted for start and snapshots.
#[derive(Debug, Clone)]
pub(crate) struct SessionPhoto {
    id: i64,
    classification: Classification,
    position: Option<i64>,
    revision: i64,
    has_source: bool,
}

impl ResearchService {
    /// The live `research` settings.
    pub fn settings(&self) -> ResearchSettings {
        ResearchSettings::from_slot((self.settings)().as_ref())
    }

    /// The item of a session (`None`: the Unassigned session).
    pub(crate) fn session_item(&self, session_id: i64) -> Result<Option<i64>> {
        self.store
            .research_transaction(|tx| Ok(tx.session(session_id)?.item_id))
    }

    /// The session's eligible photos (`main`, `condition`, `unreviewed`) for a run of `item_id`.
    pub(crate) fn session_photos(
        &self,
        session_id: i64,
        item_id: i64,
    ) -> Result<Vec<SessionPhoto>> {
        let probe = RunRow {
            id: 0,
            item_id,
            session_id,
            trigger: RunTrigger::Arranged,
            state: RunState::Queued,
            stage_reached: None,
            queued_at: 0,
            started_at: None,
            finished_at: None,
            cost_micro_usd: 0,
            settings_snapshot: None,
            form_snapshot: None,
            input_snapshot: None,
            error: None,
        };
        self.store.research_transaction(|tx| {
            let mut out = Vec::new();
            for photo in tx.photos(session_id)? {
                if !eligible(tx, &probe, photo.id)? {
                    continue;
                }
                out.push(SessionPhoto {
                    id: photo.id,
                    classification: photo.classification,
                    position: photo.position,
                    revision: tx.composition(photo.id)?.revision,
                    has_source: source(tx, photo.id)?.is_some(),
                });
            }
            Ok(out)
        })
    }

    /// The photo-derived input identities of the session now (photos with a source only). The
    /// stage 1 part is the photos stage 1 looks at (`rules::photo_plan::look_at` under `limit`):
    /// a change to a photo beyond the limit changes nothing.
    pub(crate) fn input_now(
        &self,
        session_id: i64,
        item_id: i64,
        limit: u32,
    ) -> Result<InputSnapshot> {
        let mut photos: Vec<SessionPhoto> = self
            .session_photos(session_id, item_id)?
            .into_iter()
            .filter(|p| p.has_source)
            .collect();
        photos.sort_by_key(|p| (p.position.unwrap_or(i64::MAX), p.id));
        let ids = |keep: &dyn Fn(Classification) -> bool| -> Vec<(i64, i64)> {
            let mut ids: Vec<(i64, i64)> = photos
                .iter()
                .filter(|p| keep(p.classification))
                .map(|p| (p.id, p.revision))
                .collect();
            ids.sort();
            ids
        };
        let candidates: Vec<PhotoCandidate> = photos
            .iter()
            .map(|p| PhotoCandidate {
                id: p.id,
                classification: p.classification,
                position: p.position,
                revision: p.revision,
            })
            .collect();
        let mut observe: Vec<(i64, i64)> = look_at(
            &candidates,
            usize::try_from(limit.max(1)).unwrap_or(usize::MAX),
        )
        .chosen
        .iter()
        .map(|c| (c.id, c.revision))
        .collect();
        observe.sort();
        Ok(InputSnapshot {
            observe,
            cover: photos
                .iter()
                .find(|p| p.classification == Classification::Main)
                .map(|p| (p.id, p.revision)),
            condition: ids(&|c| c == Classification::Condition),
        })
    }

    /// MC-A8's today's spend over the ledger (SP4 v2): the rows the spending report reads, so a
    /// deleted session or an expired call never lowers it.
    fn today_spend(&self) -> Result<i64> {
        let now = self.clock.now_ms();
        // CR32: a call started two days ago or earlier is never in today's local day.
        let calls = self.store.research_transaction(|tx| {
            store::ledger_costs_since(tx.conn(), now.saturating_sub(TODAY_LOOKBACK_MS))
        })?;
        Ok(day_spend(&calls, now, &chrono::Local))
    }

    pub(crate) fn day_limit_reached(&self, settings: &ResearchSettings) -> Result<bool> {
        let cap = parse_micro_usd(&settings.max_cost_per_day).unwrap_or(0);
        Ok(self.today_spend()? >= cap)
    }

    /// The first `(provider, model)` a run can call with no `fallback_call_usd`.
    pub(crate) fn missing_price(&self, settings: &ResearchSettings) -> Option<(String, String)> {
        let fallbacks = settings.fallbacks();
        let has = |provider: &str, model: &str| {
            fallbacks
                .iter()
                .any(|f| f.provider == provider && f.model == model)
        };
        let mut pairs: Vec<(String, String)> = Vec::new();
        if let Some(model) = &self.providers.model {
            for stage in [
                Stage::Observe,
                Stage::Read,
                Stage::Compare,
                Stage::Labels,
                Stage::Condition,
                Stage::Decide,
            ] {
                pairs.push((model.id(), settings.stage(stage).model));
            }
        }
        if let Some(search) = &self.providers.search {
            pairs.push((search.id(), String::new()));
        }
        if let Some(reader) = &self.providers.reader {
            pairs.push((reader.id(), String::new()));
        }
        pairs.into_iter().find(|(p, m)| !has(p, m))
    }

    pub(crate) fn key_set(&self, account: &str) -> bool {
        self.secrets
            .get(account)
            .ok()
            .flatten()
            .is_some_and(|k| !k.trim().is_empty())
    }

    /// The facts MC-A6's prerequisites are read from, for an item.
    fn prerequisite_input(
        &self,
        item_id: i64,
        settings: &ResearchSettings,
    ) -> Result<PrerequisiteInput> {
        let form = form_snapshot(
            &self.store,
            self.clock.as_ref(),
            self.integration.as_deref(),
            item_id,
        )?;
        Ok(PrerequisiteInput {
            integration: self.shop.is_some(),
            model_key: self.providers.model.is_some()
                && self.key_set(crate::service::MODEL_ACCOUNT),
            search_key: self.providers.search.is_some()
                && self.key_set(crate::service::SEARCH_ACCOUNT),
            missing_price: self.missing_price(settings),
            writable_field: form
                .fields
                .iter()
                .any(|f| !never_written(&f.definition, Some(f.step))),
            chosen_field: form.fields.iter().any(|f| {
                !never_written(&f.definition, Some(f.step))
                    && settings.fill_keys.contains(&f.definition.key)
            }),
            day_limit_reached: self.day_limit_reached(settings)?,
            offline: self.gateway.offline(),
        })
    }

    /// The first failing prerequisite of a session (`None` for the Unassigned session too).
    pub fn first_failing(&self, session_id: i64) -> Result<Option<Prerequisite>> {
        let Some(item_id) = self.session_item(session_id)? else {
            return Ok(None);
        };
        let settings = self.settings();
        Ok(first_failing(&self.prerequisite_input(item_id, &settings)?))
    }

    pub(crate) fn insert_queued(
        &self,
        item_id: i64,
        session_id: i64,
        trigger: RunTrigger,
    ) -> Result<i64> {
        let now = self.clock.now_ms();
        let id = self.store.research_transaction(|tx| {
            store::insert_run(
                tx.conn(),
                &NewRun {
                    item_id,
                    session_id,
                    trigger,
                    state: RunState::Queued,
                    queued_at: now,
                    started_at: None,
                    settings_snapshot: None,
                    form_snapshot: None,
                    input_snapshot: None,
                },
            )
        })?;
        self.changed(session_id);
        Ok(id)
    }

    /// A photo row was created, or a classification, position or composition changed, or a
    /// research source became available. This only moves the source-wait clock.
    /// Never call it inside another service's transaction.
    pub fn session_changed(&self, session_id: i64) {
        self.illustrator_noted(session_id);
        if let Err(error) = self.session_changed_inner(session_id) {
            tracing::warn!(session_id, %error, "research: session change not evaluated");
        }
    }

    fn session_changed_inner(&self, session_id: i64) -> Result<()> {
        let Some(_) = self.session_item(session_id)? else {
            return Ok(());
        };
        self.state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .last_change
            .insert(session_id, self.clock.mono());
        Ok(())
    }

    /// A settings save does not start or cancel a research run.
    pub fn settings_changed(&self) {}

    /// Retire queued runs from builds where photo changes started them automatically.
    pub(crate) fn cancel_legacy_queued(&self) -> Result<()> {
        let now = self.clock.now_ms();
        let cancelled = self.store.research_transaction(|tx| {
            let mut sessions = Vec::new();
            for run in store::runs_in_state(tx.conn(), RunState::Queued)? {
                if matches!(run.trigger, RunTrigger::Auto | RunTrigger::FollowUp) {
                    store::set_run_state(tx.conn(), run.id, RunState::Cancelled, None, Some(now))?;
                    sessions.push(run.session_id);
                }
            }
            Ok(sessions)
        })?;
        for session_id in cancelled {
            self.changed(session_id);
        }
        Ok(())
    }

    /// A photographer has finished arranging this session. A19 (owner 2026-11-18): research
    /// starts by itself at most once per session ([`arranged_queues`]): queued only when no run of
    /// the session is queued, running, finished or stopped at the cost limit. A failed or
    /// cancelled run produced nothing, so arranging again retries it. Afterwards only **Run
    /// again** researches the session again; photo changes queue nothing.
    pub fn arranged(&self, session_id: i64) -> Result<bool> {
        let Some(item_id) = self.session_item(session_id)? else {
            return Err(Error::InvalidData(
                "the Unassigned session is never researched".into(),
            ));
        };
        let settings = self.settings();
        if first_failing(&self.prerequisite_input(item_id, &settings)?)
            .is_some_and(|p| p.blocks_creation())
        {
            return Ok(false);
        }
        if !self
            .session_photos(session_id, item_id)?
            .iter()
            .any(|p| p.classification == Classification::Main)
        {
            return Ok(false);
        }
        let runs = self
            .store
            .research_transaction(|tx| store::runs(tx.conn(), Some(session_id)))?;
        let needed = arranged_queues(&runs.iter().map(|r| r.state).collect::<Vec<_>>());
        if needed {
            self.queue_research(item_id, session_id, RunTrigger::Arranged)?;
        }
        Ok(needed)
    }

    /// Queues a research run. W1 (WC1.9): a queued look or writer run of the session (the
    /// per-session queued index allows one queued run) becomes `cancelled` with
    /// [`STARTED_AGAIN`], in the same transaction.
    fn queue_research(&self, item_id: i64, session_id: i64, trigger: RunTrigger) -> Result<i64> {
        let now = self.clock.now_ms();
        let id = self.store.research_transaction(|tx| {
            let conn = tx.conn();
            for run in store::all_runs(conn, Some(session_id))? {
                if run.state == RunState::Queued && matches!(run.trigger.as_str(), "look" | "write")
                {
                    store::set_run_state(
                        conn,
                        run.id,
                        RunState::Cancelled,
                        Some(STARTED_AGAIN),
                        Some(now),
                    )?;
                }
            }
            store::insert_run(
                conn,
                &NewRun {
                    item_id,
                    session_id,
                    trigger,
                    state: RunState::Queued,
                    queued_at: now,
                    started_at: None,
                    settings_snapshot: None,
                    form_snapshot: None,
                    input_snapshot: None,
                },
            )
        })?;
        self.changed(session_id);
        Ok(id)
    }

    /// **Run again** (MC-A6): a queued run becomes `manual`; otherwise one `manual` run is
    /// queued (also beside a running one).
    pub fn run_again(&self, session_id: i64) -> Result<()> {
        let Some(item_id) = self.session_item(session_id)? else {
            return Err(Error::InvalidData(
                "the Unassigned session is never researched".into(),
            ));
        };
        let settings = self.settings();
        if let Some(blocking) = first_failing(&self.prerequisite_input(item_id, &settings)?)
            .filter(Prerequisite::blocks_creation)
        {
            return Err(Error::InvalidData(blocking.sentence()));
        }
        let queued = self.store.research_transaction(|tx| {
            Ok(store::runs(tx.conn(), Some(session_id))?
                .into_iter()
                .find(|r| r.state == RunState::Queued))
        })?;
        match queued {
            Some(run) => {
                if run.trigger != RunTrigger::Manual {
                    self.store.research_transaction(|tx| {
                        store::set_trigger(tx.conn(), run.id, RunTrigger::Manual)
                    })?;
                    self.changed(session_id);
                }
            }
            None => {
                self.queue_research(item_id, session_id, RunTrigger::Manual)?;
            }
        }
        Ok(())
    }

    /// Since the session's last change on the monotonic clock (at launch: since the launch).
    fn since_change_ms(&self, session_id: i64) -> Result<i64> {
        let last = self
            .state
            .lock()
            .map_err(|e| Error::InvalidData(e.to_string()))?
            .last_change
            .get(&session_id)
            .copied()
            .unwrap_or(self.launched);
        Ok(i64::try_from(
            self.clock
                .mono()
                .saturating_duration_since(last)
                .as_millis(),
        )
        .unwrap_or(i64::MAX))
    }

    fn may_start_run(&self, run: &RunRow, settings: &ResearchSettings) -> Result<MayStart> {
        let any_running = !self
            .store
            .research_transaction(|tx| store::runs_in_state(tx.conn(), RunState::Running))?
            .is_empty();
        // ID2 (DI5.3): an illustrate run ignores the research prerequisites and the day limit at
        // start; its limits apply per call.
        if run.trigger == RunTrigger::Illustrate {
            // DS6 (MC-DI5 note 2026-12-24): it starts only while a view of its photo can be drawn;
            // until then it stays in the line and spends nothing.
            // A read that fails holds nothing back: the run reports it, and other runs go on.
            let waits = self.illustrate_waits(run).unwrap_or_else(|error| {
                tracing::warn!(target: "psm::illustrator", run = run.id, %error, "illustrator: sizes not read");
                false
            });
            if waits {
                return Ok(MayStart::Blocked);
            }
            return Ok(may_start(&StartInput {
                trigger: run.trigger,
                blocked: false,
                any_running,
                day_limit_reached: false,
                since_change_ms: 0,
                source_wait_ms: 0,
                with_source: 0,
                without_source: 0,
            }));
        }
        let input = self.prerequisite_input(run.item_id, settings)?;
        // W1: a look run needs only what its two photo looks call (WC1.8); W2: a writer run
        // what its call needs (WC3 "Start").
        let blocked = if run.trigger == RunTrigger::Look {
            self.look_block(settings).is_some()
        } else if run.trigger == RunTrigger::Write {
            self.writer_block(run.item_id, settings, &self.writer_settings())?
                .is_some()
        } else {
            first_failing(&input).is_some_and(|p| p.blocks_creation())
        };
        let photos = self.session_photos(run.session_id, run.item_id)?;
        Ok(may_start(&StartInput {
            trigger: run.trigger,
            blocked,
            any_running,
            day_limit_reached: input.day_limit_reached,
            since_change_ms: self.since_change_ms(run.session_id)?,
            source_wait_ms: settings.source_wait_seconds.saturating_mul(1_000),
            with_source: photos.iter().filter(|p| p.has_source).count(),
            without_source: photos.iter().filter(|p| !p.has_source).count(),
        }))
    }

    /// Starts the first startable queued run, if no run is running (MC-A6 start order). Returns
    /// the started run's id.
    pub fn tick(&self) -> Result<Option<i64>> {
        // ID2 (DI5.2): the illustrator's scan runs on every runner turn; it never stops the turn.
        if let Err(error) = self.illustrator_scan() {
            tracing::warn!(target: "psm::illustrator", %error, "illustrator: scan failed");
        }
        let (running, queued) = self.store.research_transaction(|tx| {
            Ok((
                store::runs_in_state(tx.conn(), RunState::Running)?,
                store::runs_in_state(tx.conn(), RunState::Queued)?,
            ))
        })?;
        if !running.is_empty() || queued.is_empty() {
            return Ok(None);
        }
        let settings = self.settings();
        let order = start_order(
            &queued
                .iter()
                .map(|r| (r.trigger, r.queued_at, r.id))
                .collect::<Vec<_>>(),
        );
        for id in order {
            let Some(run) = queued.iter().find(|r| r.id == id) else {
                continue;
            };
            if self.may_start_run(run, &settings)? == MayStart::Yes {
                return Ok(self.start(run, &settings)?.then_some(run.id));
            }
        }
        Ok(None)
    }

    /// SH4 (CR17, 08A §7 (b)): before a run's form and input snapshots, the item's shop values
    /// are read again (SH2's precedence), so research sees the shop's value and MC-A1 takes it as
    /// a proposal's "before". Best effort: a failure starts the run on the local values. One line
    /// `research.shop_read`; nothing without a configured shop.
    fn shop_read(&self, run_id: i64, item_id: i64) {
        let Some(shop) = &self.shop else {
            return;
        };
        let read = psm_core::services::attributes::AttributesService::new(
            self.store.as_ref(),
            self.clock.as_ref(),
            self.integration.as_deref(),
        )
        .read_integration_values(Some(shop.adapter()), item_id);
        let outcome = match read {
            Ok(psm_core::services::attributes::RemoteRead::Read) => "read",
            Ok(psm_core::services::attributes::RemoteRead::NotLinked) => "not_linked",
            Ok(psm_core::services::attributes::RemoteRead::Failed(_)) | Err(_) => "failed",
        };
        tracing::info!(
            target: "psm::research",
            "research.shop_read run={run_id} outcome={outcome}"
        );
    }

    /// The start transaction: `running`, `started_at`, the settings, form and input snapshots,
    /// and one `jobs` row of kind `research` whose target is the run. Nothing is written when
    /// another run started first (returns `false`).
    fn start(&self, run: &RunRow, settings: &ResearchSettings) -> Result<bool> {
        if run.trigger == RunTrigger::Illustrate {
            return self.start_illustrate(run, settings);
        }
        self.shop_read(run.id, run.item_id);
        // DS6 (MC-DI12 "Start"): a shop value may be the last one a drawing waits for.
        self.illustrator_noted(run.session_id);
        let facts = match &self.shop {
            Some(shop) => shop.facts(self.external_id(run.item_id)?.as_deref())?,
            None => ShopFacts::default(),
        };
        let mut config = ResearchConfig::from_settings(settings, &facts);
        let form = form_snapshot(
            &self.store,
            self.clock.as_ref(),
            self.integration.as_deref(),
            run.item_id,
        )?;
        let text = |value: serde_json::Result<String>| {
            value.map_err(|e| Error::InvalidData(e.to_string()))
        };
        let input = if run.trigger == RunTrigger::Write {
            // W2 (WC7): the writer's settings, the instruction and examples actually sent, the
            // origin; `stages.write`; the input the call carries (WC2).
            let writer = self.writer_settings();
            let origin = run
                .settings_snapshot
                .as_deref()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                .and_then(|s| {
                    s[crate::writer::run::ORIGIN_KEY]
                        .as_str()
                        .map(str::to_owned)
                })
                .unwrap_or_default();
            config.stages.insert(
                Stage::Write.as_str().to_owned(),
                crate::config::StageConfig {
                    model: writer.model.clone(),
                    effort: writer.effort.clone(),
                    image_long_edge: 0,
                },
            );
            // W4: resolved by the function the preview uses.
            config.writer = Some(crate::writer::config::WriterSnapshot::resolve(
                &writer, &origin,
            ));
            text(serde_json::to_string(
                &self.writer_input(run.session_id, &writer)?,
            ))?
        } else {
            let input = self.input_now(run.session_id, run.item_id, settings.observe_max_photos)?;
            text(serde_json::to_string(&input))?
        };
        let (config, form) = (
            text(serde_json::to_string(&config))?,
            text(serde_json::to_string(&form))?,
        );
        let now = self.clock.now_ms();
        let started = self.store.research_transaction(|tx| {
            if !store::start_run(tx.conn(), run.id, now, &config, &form, &input)? {
                return Ok(false);
            }
            tx.conn()
                .execute(
                    "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,\
                     created_at,updated_at) VALUES (?1,?2,'{}','queued',0,?3,?3,?3)",
                    params![KIND, run.id.to_string(), now],
                )
                .map_err(store::db)?;
            Ok(true)
        })?;
        if started {
            self.changed(run.session_id);
            if run.trigger == RunTrigger::Write {
                tracing::info!(
                    target: "psm::writer",
                    "writer.started run={} session={}",
                    run.id,
                    run.session_id
                );
            }
        }
        Ok(started)
    }

    /// ID2 (DI5.3): an illustrate run's start: the research config without shop facts, the
    /// illustrator's stages and prices, and the run's job; no form or input snapshot.
    fn start_illustrate(&self, run: &RunRow, settings: &ResearchSettings) -> Result<bool> {
        let Some(job) = crate::illustrator::trigger::job_of(run) else {
            let now = self.clock.now_ms();
            self.store.research_transaction(|tx| {
                store::set_run_state(
                    tx.conn(),
                    run.id,
                    RunState::Failed,
                    Some("the run has no illustrator snapshot"),
                    Some(now),
                )
            })?;
            return Ok(false);
        };
        let mut config = ResearchConfig::from_settings(settings, &ShopFacts::default())
            .with_illustrator(self.illustrator_settings());
        config.illustrator = Some(job.clone());
        let text = |value: serde_json::Result<String>| {
            value.map_err(|e| Error::InvalidData(e.to_string()))
        };
        let config = text(serde_json::to_string(&config))?;
        let form = text(serde_json::to_string(
            &crate::service::FormSnapshot::default(),
        ))?;
        let now = self.clock.now_ms();
        let started = self.store.research_transaction(|tx| {
            if !store::start_run(tx.conn(), run.id, now, &config, &form, "{}")? {
                return Ok(false);
            }
            tx.conn()
                .execute(
                    "INSERT INTO jobs(kind,target,payload,status,attempts,next_attempt_at,\
                     created_at,updated_at) VALUES (?1,?2,'{}','queued',0,?3,?3,?3)",
                    params![KIND, run.id.to_string(), now],
                )
                .map_err(store::db)?;
            Ok(true)
        })?;
        if started {
            self.changed(run.session_id);
            self.events
                .emit(psm_core::events::AppEvent::IllustrationsChanged {
                    session_id: run.session_id,
                });
            tracing::info!(
                target: "psm::illustrator",
                "illustrator.started run={} session={} photo={} kind={}",
                run.id,
                run.session_id,
                job.photo_id,
                store::name_of(&job.kind)
            );
        }
        Ok(started)
    }

    /// What the panel shows for a session: the first failing prerequisite or the waiting reason,
    /// the latest run and its steps.
    pub fn status(&self, session_id: i64) -> Result<ResearchStatus> {
        let Some(item_id) = self.session_item(session_id)? else {
            return Ok(ResearchStatus {
                reason: None,
                run: None,
                steps: Vec::new(),
                fields_filled: 0,
                to_review: 0,
                can_run: false,
                wait_ends_at: None,
                queue: None,
            });
        };
        let settings = self.settings();
        let input = self.prerequisite_input(item_id, &settings)?;
        let failing = first_failing(&input);
        let latest = self
            .store
            .research_transaction(|tx| Ok(store::runs(tx.conn(), Some(session_id))?.pop()))?;
        let mut reason = failing.clone();
        let mut wait_ends_at = None;
        if reason.is_none()
            && let Some(run) = latest.as_ref().filter(|r| r.state == RunState::Queued)
            && self.may_start_run(run, &settings)? == MayStart::WaitingForEditor
        {
            reason = Some(Prerequisite::WaitingForEditor);
            // MC-A6 readiness: an automatic run waits `source_wait_seconds` from the session's
            // last change; the panel says "Waiting for Capture One" once that wait has ended.
            let remaining = if run.trigger == RunTrigger::Manual {
                0
            } else {
                settings
                    .source_wait_seconds
                    .saturating_mul(1_000)
                    .saturating_sub(self.since_change_ms(session_id)?)
                    .max(0)
            };
            wait_ends_at = Some(self.clock.now_ms().saturating_add(remaining));
        }
        let steps = match &latest {
            Some(run) => self
                .store
                .research_transaction(|tx| store::steps(tx.conn(), run.id))?
                .into_iter()
                .map(|s| StepView {
                    unread: s.kind == crate::domain::StepKind::Read.as_str()
                        && s.summary == crate::stages::UNREAD,
                    seq: s.seq,
                    stage: s.stage,
                    kind: s.kind,
                    // PM4: a step stored before the mention tokens named its photo by id.
                    summary: legacy_step_text(&s.summary, &s.photo_ids),
                    detail: legacy_step_text(&s.detail, &s.photo_ids),
                    source_url: s.source_url,
                    source_title: s.source_title,
                    photo_ids: s.photo_ids,
                    field_keys: s.field_keys,
                })
                .collect(),
            None => Vec::new(),
        };
        let (fields_filled, to_review) = self.derived_counts(item_id, latest.as_ref())?;
        let queue = match latest.as_ref().filter(|r| r.state == RunState::Queued) {
            Some(run) => self.queue_of(run)?,
            None => None,
        };
        Ok(ResearchStatus {
            reason: reason.map(|r| Reason {
                code: r.code().to_owned(),
                sentence: r.sentence(),
            }),
            run: latest.map(|r| RunView {
                id: r.id,
                cost_micro_usd: r.cost_micro_usd,
                state: r.state.as_str().to_owned(),
                trigger: r.trigger.as_str().to_owned(),
                stage_reached: r.stage_reached,
                error: r.error,
            }),
            steps,
            fields_filled,
            to_review,
            can_run: !failing.as_ref().is_some_and(Prerequisite::blocks_creation),
            wait_ends_at,
            queue,
        })
    }

    /// The name the sessions list shows for a session (item type, or the title when there is
    /// none) with its SKU.
    fn session_name(&self, session_id: i64) -> Result<Option<String>> {
        self.store.research_transaction(|tx| {
            use rusqlite::OptionalExtension;
            tx.conn()
                .query_row(
                    "SELECT CASE WHEN i.item_type<>'' THEN i.item_type ELSE i.title END, i.sku \
                     FROM sessions s JOIN items i ON i.id=s.item_id WHERE s.id=?1",
                    [session_id],
                    |r| {
                        Ok(format!(
                            "{} · {}",
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?
                        ))
                    },
                )
                .optional()
                .map_err(store::db)
        })
    }

    /// A6: the running runs, and the queued runs app-wide in MC-A6 start order.
    fn runs_in_line(&self) -> Result<(Vec<RunRow>, Vec<RunRow>)> {
        let (running, queued) = self.store.research_transaction(|tx| {
            Ok((
                store::runs_in_state(tx.conn(), RunState::Running)?,
                store::runs_in_state(tx.conn(), RunState::Queued)?,
            ))
        })?;
        let order = start_order(
            &queued
                .iter()
                .map(|r| (r.trigger, r.queued_at, r.id))
                .collect::<Vec<_>>(),
        );
        let mut line: Vec<RunRow> = Vec::with_capacity(queued.len());
        for id in order {
            if let Some(run) = queued.iter().find(|r| r.id == id) {
                line.push(run.clone());
            }
        }
        Ok((running, line))
    }

    /// A6: the queued runs app-wide in MC-A6 start order, and the running run's session.
    fn line(&self) -> Result<(Vec<RunRow>, Option<i64>)> {
        let (running, line) = self.runs_in_line()?;
        Ok((line, running.first().map(|r| r.session_id)))
    }

    /// QS.1: every open run's place, from the one app-wide line (research and writer runs
    /// included); the card list and the overview's illustrator entry read it.
    pub(crate) fn illustrate_line(&self) -> Result<HashMap<i64, RunPlace>> {
        let (running, line) = self.runs_in_line()?;
        Ok(run_places(&running, &line))
    }

    /// QS.4: each session's illustrator entry: listed when it has an open `illustrate` run, or
    /// is unpublished and has an illustration row. The open runs and their places come from the
    /// line (`running`, `line`); the rows from one query, grouped by session.
    fn illustrator_overview(
        &self,
        session: Option<i64>,
        running: &[RunRow],
        line: &[RunRow],
    ) -> Result<HashMap<i64, IllustratorOverview>> {
        /// `(session, sku, needs points, needs check, to check, failed)`.
        type Row = (i64, String, i64, i64, i64, i64);
        let rows: Vec<Row> = self.store.research_transaction(|tx| {
            let mut stmt = tx
                .conn()
                .prepare(
                    "SELECT s.id, it.sku, COALESCE(SUM(i.state='needs_points'),0), \
                     COALESCE(SUM(i.state='needs_check' AND i.approved=0),0), \
                     COALESCE(SUM(i.state='to_check' AND i.approved=0),0), \
                     COALESCE(SUM(i.state='failed'),0) \
                     FROM sessions s JOIN items it ON it.id=s.item_id \
                     LEFT JOIN illustrations i ON i.session_id=s.id \
                     WHERE s.id IN (SELECT r.session_id FROM research_runs r \
                        WHERE r.state IN ('queued','running') AND r.trigger='illustrate') \
                        AND (?1 IS NULL OR s.id=?1) \
                     GROUP BY s.id \
                     UNION \
                     SELECT s.id, it.sku, SUM(i.state='needs_points'), \
                     SUM(i.state='needs_check' AND i.approved=0), \
                     SUM(i.state='to_check' AND i.approved=0), SUM(i.state='failed') \
                     FROM sessions s JOIN items it ON it.id=s.item_id \
                     JOIN illustrations i ON i.session_id=s.id \
                     WHERE s.published_at IS NULL AND (?1 IS NULL OR s.id=?1) \
                     GROUP BY s.id",
                )
                .map_err(store::db)?;
            stmt.query_map([session], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            })
            .map_err(store::db)?
            .collect::<rusqlite::Result<Vec<Row>>>()
            .map_err(store::db)
        })?;
        let places = run_places(running, line);
        let mut open: HashMap<i64, Vec<&RunPlace>> = HashMap::new();
        for run in running.iter().chain(line) {
            if run.trigger == RunTrigger::Illustrate
                && let Some(place) = places.get(&run.id)
            {
                open.entry(run.session_id).or_default().push(place);
            }
        }
        let needs_approval = self.illustrator_settings().needs_approval;
        let count = |n: i64| u32::try_from(n).unwrap_or(0);
        let mut out = HashMap::new();
        for (session_id, sku, points, checks, to_check, failed) in rows {
            let needs =
                count(points) + count(checks) + if needs_approval { count(to_check) } else { 0 };
            let failed = count(failed);
            let runs = open.get(&session_id).map(Vec::as_slice).unwrap_or_default();
            let (state, before) = if runs.iter().any(|p| p.running) {
                ("drawing", None)
            } else if let Some(before) = runs.iter().map(|p| p.before).min() {
                ("waiting", Some(before))
            } else if needs > 0 {
                ("needs_you", None)
            } else if failed > 0 {
                ("failed", None)
            } else {
                ("done", None)
            };
            out.insert(
                session_id,
                IllustratorOverview {
                    state: state.to_owned(),
                    before,
                    needs,
                    failed,
                    sku,
                },
            );
        }
        Ok(out)
    }

    /// A6: where a queued run stands in the line.
    fn queue_of(&self, run: &RunRow) -> Result<Option<QueueView>> {
        let (line, running) = self.line()?;
        let Some(index) = line.iter().position(|r| r.id == run.id) else {
            return Ok(None);
        };
        let running_name = match running {
            Some(session_id) => self.session_name(session_id)?,
            None => None,
        };
        Ok(Some(QueueView {
            position: index + 1,
            running_session_id: running,
            running_name,
            manual: run.trigger == RunTrigger::Manual,
        }))
    }

    /// A6: the research state of each unpublished session that has a run, or that is arranged
    /// and cannot be researched; `session` limits it to one session. One pass over the runs and
    /// the suggestions; the form layout is read only for items holding a suggestion.
    pub fn overview(&self, session: Option<i64>) -> Result<Vec<SessionResearch>> {
        /// `(session_id, item_id, state)` of each session's latest run.
        type Latest = (i64, i64, String);
        /// Live unchecked AI suggestions per item.
        type Suggested = HashMap<i64, i64>;
        /// `(session_id, item_id)` of arranged sessions with no run.
        type Unrun = Vec<(i64, i64)>;
        let (latest, suggested, unrun): (Vec<Latest>, Suggested, Unrun) =
            self.store.research_transaction(|tx| {
                let conn = tx.conn();
                let latest_sql = if session.is_some() {
                    "SELECT r.session_id, r.item_id, r.state FROM sessions s JOIN research_runs r ON r.session_id=s.id WHERE s.id=?1 AND s.published_at IS NULL AND r.id=(SELECT MAX(id) FROM research_runs WHERE session_id=r.session_id AND trigger NOT IN ('browse','look','write','illustrate')) ORDER BY r.session_id"
                } else {
                    "SELECT r.session_id, r.item_id, r.state FROM sessions s JOIN research_runs r ON r.session_id=s.id WHERE s.published_at IS NULL AND r.id=(SELECT MAX(id) FROM research_runs WHERE session_id=r.session_id AND trigger NOT IN ('browse','look','write','illustrate')) ORDER BY r.session_id"
                };
                let mut stmt = conn
                    .prepare(latest_sql)
                    .map_err(store::db)?;
                let latest = stmt
                    .query_map(rusqlite::params_from_iter(session), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                    .map_err(store::db)?
                    .collect::<rusqlite::Result<Vec<Latest>>>()
                    .map_err(store::db)?;
                let mut stmt = conn
                    .prepare(
                        "SELECT item_id, COUNT(*) FROM attribute_values \
                         WHERE provenance='ai' AND ai_status='suggested' GROUP BY item_id",
                    )
                    .map_err(store::db)?;
                let suggested = stmt
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                    .map_err(store::db)?
                    .collect::<rusqlite::Result<HashMap<i64, i64>>>()
                    .map_err(store::db)?;
                let unrun_sql = if session.is_some() {
                    "SELECT s.id, s.item_id FROM sessions s WHERE s.id=?1 AND s.arranged_at IS NOT NULL AND s.item_id IS NOT NULL AND s.published_at IS NULL AND NOT EXISTS (SELECT 1 FROM research_runs r WHERE r.session_id=s.id AND r.trigger NOT IN ('browse','look','write','illustrate')) ORDER BY s.id"
                } else {
                    "SELECT s.id, s.item_id FROM sessions s WHERE s.arranged_at IS NOT NULL AND s.item_id IS NOT NULL AND s.published_at IS NULL AND NOT EXISTS (SELECT 1 FROM research_runs r WHERE r.session_id=s.id AND r.trigger NOT IN ('browse','look','write','illustrate')) ORDER BY s.id"
                };
                let mut stmt = conn
                    .prepare(unrun_sql)
                    .map_err(store::db)?;
                let unrun = stmt
                    .query_map(rusqlite::params_from_iter(session), |r| Ok((r.get(0)?, r.get(1)?)))
                    .map_err(store::db)?
                    .collect::<rusqlite::Result<Vec<(i64, i64)>>>()
                    .map_err(store::db)?;
                Ok((latest, suggested, unrun))
            })?;
        // A24: each session's latest writer run, as its state and its item's SKU.
        let writers: HashMap<i64, WriterOverview> = self.store.research_transaction(|tx| {
            let writer_sql = if session.is_some() {
                "SELECT r.session_id, r.state, i.sku FROM sessions s JOIN research_runs r ON r.session_id=s.id JOIN items i ON i.id=r.item_id WHERE s.id=?1 AND r.id=(SELECT MAX(id) FROM research_runs WHERE session_id=r.session_id AND trigger='write') AND s.published_at IS NULL"
            } else {
                "SELECT r.session_id, r.state, i.sku FROM sessions s JOIN research_runs r ON r.session_id=s.id JOIN items i ON i.id=r.item_id WHERE r.id=(SELECT MAX(id) FROM research_runs WHERE session_id=r.session_id AND trigger='write') AND s.published_at IS NULL"
            };
            let mut stmt = tx
                .conn()
                .prepare(writer_sql)
                .map_err(store::db)?;
            let rows = stmt
                .query_map(rusqlite::params_from_iter(session), |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })
                .map_err(store::db)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(store::db)?;
            Ok(rows
                .into_iter()
                .filter_map(|(session_id, state, sku)| {
                    let state = match state.as_str() {
                        "queued" | "running" => "writing",
                        "finished" => "done",
                        "stopped_at_cap" => "stopped",
                        "failed" => "failed",
                        _ => return None,
                    };
                    Some((
                        session_id,
                        WriterOverview {
                            state: state.to_owned(),
                            sku,
                        },
                    ))
                })
                .collect())
        })?;
        let (running_now, line) = self.runs_in_line()?;
        let mut out = Vec::new();
        for (session_id, item_id, state) in latest {
            let to_review = if suggested.get(&item_id).copied().unwrap_or(0) > 0 {
                self.derived_counts(item_id, None)?.1
            } else {
                0
            };
            let position = line
                .iter()
                .position(|r| r.session_id == session_id)
                .map(|i| i + 1);
            let state = match state.as_str() {
                "running" => "researching",
                "queued" => "waiting",
                _ if to_review > 0 => "to_review",
                "finished" | "stopped_at_cap" => "done",
                "failed" => "failed",
                _ => continue,
            };
            out.push(SessionResearch {
                session_id,
                state: state.to_owned(),
                position: if state == "waiting" { position } else { None },
                to_review,
                reason: None,
                writer: None,
                illustrator: None,
            });
        }
        if !unrun.is_empty() {
            let settings = self.settings();
            for (session_id, item_id) in unrun {
                if let Some(blocking) = first_failing(&self.prerequisite_input(item_id, &settings)?)
                    .filter(Prerequisite::blocks_creation)
                {
                    out.push(SessionResearch {
                        session_id,
                        state: "blocked".to_owned(),
                        position: None,
                        to_review: 0,
                        reason: Some(Reason {
                            code: blocking.code().to_owned(),
                            sentence: blocking.sentence(),
                        }),
                        writer: None,
                        illustrator: None,
                    });
                }
            }
        }
        let mut writers = writers;
        for row in &mut out {
            row.writer = writers.remove(&row.session_id);
        }
        for (session_id, writer) in writers {
            out.push(SessionResearch {
                session_id,
                state: "none".to_owned(),
                position: None,
                to_review: 0,
                reason: None,
                writer: Some(writer),
                illustrator: None,
            });
        }
        // QS.4: the illustrator's entry, from the same line and one grouped query.
        let mut illustrator = self.illustrator_overview(session, &running_now, &line)?;
        for row in &mut out {
            row.illustrator = illustrator.remove(&row.session_id);
        }
        for (session_id, illustrator) in illustrator {
            out.push(SessionResearch {
                session_id,
                state: "none".into(),
                position: None,
                to_review: 0,
                reason: None,
                writer: None,
                illustrator: Some(illustrator),
            });
        }
        out.sort_by_key(|s| s.session_id);
        Ok(out)
    }

    /// The store, as the port the app's services take.
    pub fn store(&self) -> &dyn Store {
        self.store.as_ref()
    }
}
