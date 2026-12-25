//! `impl ResearchApi for ResearchService` (the surface frozen in R2·U2): status with its derived
//! counts, Run again, keys into the secrets port, trusted-site editing and settings validation.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use psm_core::{Error, Result};
use serde_json::Value as Json;

use crate::{
    api::{
        BatchQueued, BatchSkip, ExportSelection, ResearchApi, ResearchStatus, SecretsInput,
        SecretsState, SessionResearch,
    },
    config::{ResearchSettings, validate},
    rules::sites::TrustedSites,
    service::{MODEL_ACCOUNT, READER_ACCOUNT, ResearchService, SEARCH_ACCOUNT},
};

impl ResearchService {
    /// The shop's hosts (refusals of trusted entries name them).
    fn shop_hosts(&self) -> Result<Vec<String>> {
        let mut hosts = match &self.shop {
            Some(shop) => shop.facts(None)?.hosts,
            None => Vec::new(),
        };
        for typed in &self.settings().extra_shop_hosts {
            if let Ok(host) = TrustedSites::parse_entry(typed)
                && !hosts.contains(&host)
            {
                hosts.push(host);
            }
        }
        Ok(hosts)
    }

    /// The live `research` value with `trusted_sites` replaced: what the caller saves.
    fn with_sites(&self, sites: &TrustedSites) -> Json {
        let mut value = match (self.settings)() {
            Some(Json::Object(map)) => Json::Object(map),
            _ => serde_json::to_value(ResearchSettings::default()).unwrap_or_default(),
        };
        value["trusted_sites"] = Json::from(sites.entries().to_vec());
        value
    }

    fn sites(&self) -> TrustedSites {
        TrustedSites::new(self.settings().trusted_sites)
    }

    fn is_set(&self, account: &str) -> Result<bool> {
        Ok(self
            .secrets
            .get(account)?
            .is_some_and(|v| !v.trim().is_empty()))
    }
}

impl ResearchApi for ResearchService {
    fn spending(&self) -> Result<crate::spending::SpendingReport> {
        let (calls, sessions) = self
            .store
            .research_transaction(|tx| crate::spending::read(tx.conn()))?;
        Ok(crate::spending::report(
            &calls,
            &sessions,
            self.clock.now_ms(),
            &chrono::Local,
        ))
    }

    fn status(&self, session_id: i64) -> Result<ResearchStatus> {
        ResearchService::status(self, session_id)
    }

    fn overview(&self, session: Option<i64>) -> Result<Vec<SessionResearch>> {
        ResearchService::overview(self, session)
    }

    fn trust_records(&self, keys: &[String]) -> Result<Vec<crate::trust::TrustRecord>> {
        ResearchService::trust_records(self, keys)
    }

    fn run(&self, session_id: i64) -> Result<()> {
        self.run_again(session_id)
    }

    fn run_many(&self, session_ids: &[i64]) -> Result<BatchQueued> {
        use crate::{domain::RunState, store};
        let mut answer = BatchQueued::default();
        let mut seen = HashSet::new();
        for &id in session_ids {
            if !seen.insert(id) {
                continue;
            }
            let item = match self.session_item(id) {
                Ok(item) => item,
                Err(Error::NotFound(_)) => None,
                Err(err) => return Err(err),
            };
            let reason = if let Some(item_id) = item {
                let runs = self
                    .store
                    .research_transaction(|tx| store::runs(tx.conn(), Some(id)))?;
                if runs
                    .iter()
                    .any(|r| matches!(r.state, RunState::Queued | RunState::Running))
                {
                    Some("ResearchBusy".to_owned())
                } else if self.session_photos(id, item_id)?.is_empty() {
                    Some("NoPhotos".to_owned())
                } else {
                    self.first_failing(id)?
                        .filter(|p| p.blocks_creation())
                        .map(|p| p.code().to_owned())
                }
            } else {
                Some("NoItem".to_owned())
            };
            if let Some(reason) = reason {
                answer.skipped.push(BatchSkip {
                    session_id: id,
                    reason,
                });
            } else {
                self.run_again(id)?;
                answer.queued.push(id);
            }
        }
        Ok(answer)
    }

    fn session_changed(&self, session_id: i64) {
        ResearchService::session_changed(self, session_id);
    }

    fn arranged(&self, session_id: i64) -> Result<bool> {
        ResearchService::arranged(self, session_id)
    }

    fn settings_changed(&self) {
        ResearchService::settings_changed(self);
    }

    fn settings_reset(&self) -> Result<Json> {
        let live = self.settings();
        let reset = ResearchSettings {
            trusted_sites: live.trusted_sites,
            attribution_keys: live.attribution_keys,
            fill_keys: live.fill_keys,
            extra_shop_hosts: live.extra_shop_hosts,
            detailed_condition: live.detailed_condition,
            language: live.language,
            ..ResearchSettings::default()
        };
        serde_json::to_value(reset).map_err(|e| Error::InvalidData(e.to_string()))
    }

    fn validate_settings(&self, settings: &Json) -> Result<()> {
        let mut merged =
            serde_json::to_value(self.settings()).map_err(|e| Error::InvalidData(e.to_string()))?;
        if let Some(patch) = settings.as_object() {
            for (key, value) in patch {
                merged[key] = value.clone();
            }
        }
        validate(&merged).map_err(Error::InvalidData)
    }

    /// Writes each given key under its account (an empty key removes it); never returns one.
    fn secrets_set(&self, input: SecretsInput) -> Result<()> {
        for (account, value) in [
            (MODEL_ACCOUNT, input.model_key),
            (SEARCH_ACCOUNT, input.search_key),
            (READER_ACCOUNT, input.reader_key),
        ] {
            match value.as_deref().map(str::trim) {
                Some("") => self.secrets.delete(account)?,
                Some(key) => self.secrets.set(account, key)?,
                None => {}
            }
        }
        ResearchService::settings_changed(self);
        Ok(())
    }

    fn secrets_state(&self) -> Result<SecretsState> {
        Ok(SecretsState {
            model: self.is_set(MODEL_ACCOUNT)?,
            search: self.is_set(SEARCH_ACCOUNT)?,
            reader: self.is_set(READER_ACCOUNT)?,
        })
    }

    fn site_add(&self, site: &str) -> Result<Json> {
        let mut sites = self.sites();
        sites
            .add(site, &self.shop_hosts()?)
            .map_err(Error::InvalidData)?;
        Ok(self.with_sites(&sites))
    }

    fn site_remove(&self, site: &str) -> Result<Json> {
        let mut sites = self.sites();
        sites.remove(site);
        Ok(self.with_sites(&sites))
    }

    fn sites_reorder(&self, sites: &[String]) -> Result<Json> {
        let mut current = self.sites();
        current.reorder(sites).map_err(Error::InvalidData)?;
        Ok(self.with_sites(&current))
    }

    /// MC-A11 Export research (R7·U2): the selected runs as one folder and one zip; the zip's path.
    fn export(&self, selection: ExportSelection, dest: &Path) -> Result<PathBuf> {
        ResearchService::export(self, selection, dest)
    }

    /// MC-A11 retention (R7·U2): call records older than `record_days` and their only images.
    fn purge_expired(&self, now_ms: i64) -> Result<()> {
        ResearchService::purge_expired(self, now_ms)
    }

    fn browse_matches(&self, session_id: i64) -> Result<Vec<crate::browse::VisualMatch>> {
        ResearchService::browse_matches(self, session_id)
    }

    fn browse_search(
        &self,
        session_id: i64,
        photo_id: i64,
    ) -> Result<Vec<crate::browse::VisualMatch>> {
        ResearchService::browse_search(self, session_id, photo_id)
    }

    fn browse_ask(&self, request: &crate::browse::AskRequest) -> Result<crate::browse::AskAnswer> {
        ResearchService::browse_ask(self, request)
    }
}

/// W1: the writer's surface, on the same service (`master_plan_writer.md` §4 "API").
impl crate::writer::api::WriterApi for ResearchService {
    fn note(&self, session_id: i64) -> Result<crate::writer::note::NoteView> {
        ResearchService::assemble(self, session_id)
    }

    fn look_again(&self, session_id: i64) -> Result<crate::writer::api::Requested> {
        ResearchService::look_again(self, session_id)
    }

    fn request(
        &self,
        session_id: i64,
        origin: crate::writer::run::Origin,
    ) -> Result<crate::writer::api::Requested> {
        ResearchService::writer_request(self, session_id, origin)
    }

    fn request_many(&self, session_ids: &[i64]) -> Result<BatchQueued> {
        use crate::{domain::RunState, store, writer::run::Origin};
        let mut answer = BatchQueued::default();
        let mut seen = HashSet::new();
        for &id in session_ids {
            if !seen.insert(id) {
                continue;
            }
            let item = match self.session_item(id) {
                Ok(item) => item,
                Err(Error::NotFound(_)) => None,
                Err(err) => return Err(err),
            };
            let reason = if item.is_none() {
                Some("NoItem".to_owned())
            } else {
                let latest = self
                    .store
                    .research_transaction(|tx| Ok(store::runs(tx.conn(), Some(id))?.pop()))?;
                if !latest
                    .is_some_and(|r| matches!(r.state, RunState::Finished | RunState::StoppedAtCap))
                {
                    Some("ResearchNotFinished".to_owned())
                } else {
                    None
                }
            };
            if let Some(reason) = reason {
                answer.skipped.push(BatchSkip {
                    session_id: id,
                    reason,
                });
            } else {
                let requested = self.writer_request(id, Origin::WriteTexts)?;
                if requested.queued {
                    answer.queued.push(id);
                } else {
                    answer.skipped.push(BatchSkip {
                        session_id: id,
                        reason: requested
                            .reason
                            .map(|r| r.code)
                            .unwrap_or_else(|| "NothingToWrite".into()),
                    });
                }
            }
        }
        Ok(answer)
    }

    fn answer(&self, finding_id: i64, answer: &str) -> Result<crate::writer::api::Requested> {
        ResearchService::writer_answer(self, finding_id, answer)
    }

    fn dismiss(&self, finding_id: i64) -> Result<()> {
        ResearchService::writer_dismiss(self, finding_id)
    }

    fn status(&self, session_id: i64) -> Result<crate::writer::api::WriterStatus> {
        ResearchService::writer_status(self, session_id)
    }

    fn counts(&self) -> Result<Vec<crate::writer::run::FindingCount>> {
        ResearchService::writer_counts(self)
    }

    fn preview(
        &self,
        settings: &serde_json::Value,
        language: &str,
    ) -> Result<crate::writer::api::Preview> {
        ResearchService::writer_preview(self, settings, language)
    }
}

/// ID2: the illustrator's surface, on the same service (master plan illustrator §4.3).
impl crate::illustrator::api::IllustratorApi for ResearchService {
    fn try_candidates(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<crate::illustrator::setup::TryCandidate>> {
        ResearchService::try_candidates(self, view_id, set_id)
    }
    fn try_on(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        ids: &[i64],
    ) -> Result<Vec<crate::illustrator::setup::TryResult>> {
        ResearchService::try_on(self, view_id, set_id, ids)
    }
    fn assistant_status(&self) -> Result<crate::illustrator::setup::AssistantStatus> {
        ResearchService::assistant_status(self)
    }
    fn setup_begin(&self, draft_id: i64) -> Result<psm_core::domain::dimension_guide::LineDraft> {
        ResearchService::setup_begin(self, draft_id)
    }
    fn setup_finish(&self, draft_id: i64) -> Result<psm_core::domain::dimension_guide::LineDraft> {
        ResearchService::setup_finish(self, draft_id)
    }
    fn setup_answer_begin(
        &self,
        draft_id: i64,
        answer: crate::illustrator::setup::SetupUserAnswer,
    ) -> Result<psm_core::domain::dimension_guide::LineDraft> {
        ResearchService::setup_answer_begin(self, draft_id, answer)
    }
    fn setup_by_hand(&self, draft_id: i64) -> Result<psm_core::domain::dimension_guide::LineDraft> {
        ResearchService::setup_by_hand(self, draft_id)
    }
    fn setup_fix_begin(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        illustration_id: i64,
        at: psm_core::domain::dimension_guide::SetupEnd,
    ) -> Result<psm_core::domain::dimension_guide::LineDraft> {
        ResearchService::setup_fix_begin(self, view_id, set_id, dimension_id, illustration_id, at)
    }
    fn example_outline(
        &self,
        view_id: i64,
    ) -> Result<Option<crate::illustrator::setup::ExampleOutline>> {
        ResearchService::example_outline(self, view_id)
    }
    fn example_outline_for(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<Option<crate::illustrator::setup::ExampleOutline>> {
        ResearchService::example_outline_for(self, view_id, container_id)
    }
    fn lines_on_example(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<crate::illustrator::setup::ExampleLine>> {
        ResearchService::lines_on_example(self, view_id, set_id)
    }
    fn example_crossings(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<crate::illustrator::setup::Crossing>> {
        ResearchService::example_crossings(self, view_id, set_id)
    }
    fn rule_for(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        draft: &crate::illustrator::setup::RuleDraft,
    ) -> Result<psm_core::domain::dimension_guide::GuideLineSpec> {
        ResearchService::rule_for(self, view_id, set_id, draft)
    }
    fn line_move(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        dimension_id: i64,
        a: psm_core::domain::dimension_guide::SetupEnd,
        b: psm_core::domain::dimension_guide::SetupEnd,
    ) -> Result<psm_core::domain::dimension_guide::Confirmed> {
        ResearchService::line_move(self, view_id, set_id, dimension_id, a, b)
    }
    fn example_path(&self, view_id: i64, container_id: i64) -> Result<Option<std::path::PathBuf>> {
        ResearchService::example_path(self, view_id, container_id)
    }
    fn sample_values(
        &self,
        item_type: &str,
    ) -> Result<std::collections::BTreeMap<String, serde_json::Value>> {
        ResearchService::sample_values(self, item_type)
    }
    fn published_labels(&self, view_id: i64, set_id: Option<i64>) -> Result<Vec<(String, String)>> {
        ResearchService::published_labels(self, view_id, set_id)
    }
    fn example_render(
        &self,
        view_id: i64,
        set_id: Option<i64>,
        highlight: Option<i64>,
    ) -> Result<std::path::PathBuf> {
        ResearchService::example_render(self, view_id, set_id, highlight)
    }
    fn example_get(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<Option<psm_core::domain::dimension_guide::ViewExample>> {
        ResearchService::example_get(self, view_id, container_id)
    }
    fn example_sources(
        &self,
        item_type: &str,
        view_id: Option<i64>,
        container_id: i64,
    ) -> Result<Vec<crate::illustrator::setup::ExampleSourceOption>> {
        ResearchService::example_sources(self, item_type, view_id, container_id)
    }
    fn example_begin(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<psm_core::domain::dimension_guide::ViewExample> {
        ResearchService::example_begin(self, view_id, container_id)
    }
    fn example_finish(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<psm_core::domain::dimension_guide::ViewExample> {
        ResearchService::example_finish(self, view_id, container_id)
    }
    fn example_use(
        &self,
        view_id: i64,
        container_id: i64,
        source: &crate::illustrator::setup::ExampleSourceOption,
    ) -> Result<psm_core::domain::dimension_guide::ViewExample> {
        ResearchService::example_use(self, view_id, container_id, source)
    }
    fn list(&self, session_id: i64) -> Result<crate::illustrator::api::IllustrationsView> {
        self.illustrations_list(session_id)
    }

    fn approve(&self, id: i64) -> Result<()> {
        self.illustration_approve(id)
    }

    fn unapprove(&self, id: i64) -> Result<()> {
        self.illustration_unapprove(id)
    }

    fn remove(&self, id: i64) -> Result<()> {
        self.illustration_remove(id)
    }

    fn draw(&self, session_id: i64, view_id: i64) -> Result<()> {
        self.illustration_draw(session_id, view_id)
    }

    fn redraw(&self, id: i64) -> Result<()> {
        self.illustration_redraw(id)
    }

    fn shot_choose(&self, session_id: i64, view_id: i64, photo_id: i64) -> Result<()> {
        self.illustration_shot_choose(session_id, view_id, photo_id)
    }

    fn shot_follow(&self, session_id: i64, view_id: i64) -> Result<()> {
        self.illustration_shot_follow(session_id, view_id)
    }

    fn cancel(&self, id: i64) -> Result<()> {
        self.illustration_cancel(id)
    }

    fn use_other(&self, id: i64) -> Result<()> {
        self.illustration_use_other(id)
    }

    fn cancel_source(&self, session_id: i64, photo_id: i64) -> Result<()> {
        self.illustration_cancel_source(session_id, photo_id)
    }

    fn points_get(&self, id: i64) -> Result<crate::illustrator::api::PlaceView> {
        self.illustration_points_get(id)
    }
    fn drawing_get(&self, id: i64) -> Result<crate::illustrator::api::PlaceView> {
        self.illustration_drawing_get(id)
    }

    fn example_add(&self, path: &std::path::Path) -> Result<String> {
        self.illustrator_example_add(path)
    }

    fn examples(&self) -> Result<Vec<crate::illustrator::api::StyleExample>> {
        self.illustrator_examples()
    }

    fn points_set(
        &self,
        id: i64,
        line_id: i64,
        part: Option<u32>,
        a: (f64, f64),
        b: (f64, f64),
    ) -> Result<()> {
        self.illustration_points_set(id, line_id, part, a, b)
    }

    fn points_reset(&self, id: i64, line_id: i64, part: Option<u32>) -> Result<()> {
        self.illustration_points_reset(id, line_id, part)
    }

    fn not_on_piece(&self, id: i64, line_id: i64) -> Result<()> {
        self.illustration_not_on_piece(id, line_id)
    }

    fn show_again(&self, id: i64, line_id: i64) -> Result<()> {
        self.illustration_show_again(id, line_id)
    }

    fn send_back(&self, id: i64, note: &str) -> Result<()> {
        self.illustration_send_back(id, note)
    }

    fn tap_piece(&self, id: i64, x: f64, y: f64, note: Option<String>) -> Result<()> {
        self.illustration_tap_piece(id, x, y, note.as_deref())
    }

    fn keep_as_guide(&self, id: i64, replace: bool) -> Result<crate::illustrator::api::KeepResult> {
        self.illustration_keep_as_guide(id, replace)
    }

    fn render(&self, id: i64, highlight: Option<i64>, numbers: bool) -> Result<PathBuf> {
        self.illustration_render(id, highlight, numbers)
    }

    fn frame_get(&self, id: i64) -> Result<crate::illustrator::api::DrawingFrameView> {
        self.illustration_frame_get(id)
    }

    fn frame_set(&self, id: i64, framing: &str) -> Result<()> {
        self.illustration_frame_set(id, framing)
    }

    fn frame_clear(&self, id: i64) -> Result<()> {
        self.illustration_frame_clear(id)
    }

    fn reference_render(&self, view_id: i64, highlight: Option<i64>) -> Result<PathBuf> {
        ResearchService::reference_render(self, view_id, highlight)
    }

    fn noted(&self, session_id: i64) {
        self.illustrator_noted(session_id);
    }

    fn guide_saved(&self, item_type: &str) {
        self.illustrator_guide_saved(item_type);
    }

    fn settings(&self) -> crate::illustrator::config::IllustratorSettings {
        self.illustrator_settings()
    }

    fn bring_up_to_date(&self, session_id: i64) -> Result<std::collections::HashSet<i64>> {
        self.illustrations_bring_up_to_date(session_id)
    }

    fn redo_published(&self) -> Result<()> {
        self.illustrator_redo_published()
    }

    fn redo_status(&self) -> Result<crate::illustrator::redo::RedoStatus> {
        self.illustrator_redo_status()
    }
}
