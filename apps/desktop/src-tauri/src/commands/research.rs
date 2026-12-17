//! Thin research commands over the engine the app builds (R7·U1).

use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

use psm_research::api::{
    BatchQueued, ExportSelection, ResearchApi, ResearchStatus, SecretsInput, SessionResearch,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};

fn unavailable() -> CommandError {
    CommandError {
        code: "research_unavailable".into(),
        message: "Research is not available".into(),
        data: BTreeMap::new(),
    }
}

fn engine(state: &State<'_, AppState>) -> Result<Arc<dyn ResearchApi>, CommandError> {
    state
        .handles()
        .map_err(CommandError::from)?
        .research
        .ok_or_else(unavailable)
}

#[derive(Serialize, Type)]
pub struct BatchSkipDto {
    pub session_id: CommandId,
    pub reason: String,
}

#[derive(Serialize, Type)]
pub struct BatchQueuedDto {
    pub queued: Vec<CommandId>,
    pub skipped: Vec<BatchSkipDto>,
}

impl From<BatchQueued> for BatchQueuedDto {
    fn from(value: BatchQueued) -> Self {
        Self {
            queued: value.queued.into_iter().map(CommandId).collect(),
            skipped: value
                .skipped
                .into_iter()
                .map(|s| BatchSkipDto {
                    session_id: CommandId(s.session_id),
                    reason: s.reason,
                })
                .collect(),
        }
    }
}

#[derive(Serialize, Type)]
pub struct ResearchStatusDto {
    pub reason: Option<ReasonDto>,
    pub run: Option<RunViewDto>,
    pub steps: Vec<StepViewDto>,
    pub fields_filled: u32,
    pub to_review: u32,
    pub can_run: bool,
    /// With the `WaitingForEditor` reason: when the wait for Capture One's previews ends (ms
    /// since the epoch); the panel says "Waiting for Capture One" from then on.
    #[specta(type = Option<specta_typescript::Number>)]
    pub wait_ends_at: Option<i64>,
    /// A6: the latest run is queued: its place in the line and the session being researched.
    pub queue: Option<QueueViewDto>,
}
#[derive(Serialize, Type)]
pub struct QueueViewDto {
    pub position: u32,
    #[specta(type = Option<specta_typescript::Number>)]
    pub running_session_id: Option<i64>,
    pub running_name: Option<String>,
    pub manual: bool,
}
/// A6: one session's research state (`researching`, `waiting`, `to_review`, `done`, `failed`,
/// `blocked`) for the sessions list and the session header.
#[derive(Serialize, Type)]
pub struct SessionResearchDto {
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    pub state: String,
    pub position: Option<u32>,
    pub to_review: u32,
    pub reason: Option<ReasonDto>,
    /// A24: the session's latest writer run (`writing` · `done` · `stopped` · `failed`).
    pub writer: Option<WriterOverviewDto>,
    /// QS.4: the session's drawings (`drawing` · `waiting` · `needs_you` · `failed` · `done`);
    /// absent when the session is not listed for the illustrator.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub illustrator: Option<IllustratorOverviewDto>,
}
/// A24: the writer's state of a session in the overview, and its item's SKU.
#[derive(Serialize, Type)]
pub struct WriterOverviewDto {
    pub state: String,
    pub sku: String,
}
/// QS.4: the illustrator's state of a session in the overview: `before` (with `waiting`) the
/// runs that start before its first queued run; `needs` and `failed` drawing counts; the item's
/// SKU (for the "Drawings ready" notice).
#[derive(Serialize, Type)]
pub struct IllustratorOverviewDto {
    pub state: String,
    pub before: Option<u32>,
    pub needs: u32,
    pub failed: u32,
    pub sku: String,
}
fn count(n: usize) -> u32 {
    n.try_into().unwrap_or(u32::MAX)
}
impl From<SessionResearch> for SessionResearchDto {
    fn from(s: SessionResearch) -> Self {
        Self {
            session_id: s.session_id,
            state: s.state,
            position: s.position.map(count),
            to_review: count(s.to_review),
            reason: s.reason.map(|r| ReasonDto {
                code: r.code,
                sentence: r.sentence,
            }),
            writer: s.writer.map(|w| WriterOverviewDto {
                state: w.state,
                sku: w.sku,
            }),
            illustrator: s.illustrator.map(|i| IllustratorOverviewDto {
                state: i.state,
                before: i.before,
                needs: i.needs,
                failed: i.failed,
                sku: i.sku,
            }),
        }
    }
}
#[derive(Serialize, Type)]
pub struct ReasonDto {
    pub code: String,
    pub sentence: String,
}
#[derive(Serialize, Type)]
pub struct RunViewDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub cost_micro_usd: i64,
    pub state: String,
    pub trigger: String,
    pub stage_reached: Option<String>,
    pub error: Option<String>,
}
#[derive(Serialize, Type)]
pub struct StepViewDto {
    #[specta(type = specta_typescript::Number)]
    pub seq: i64,
    pub stage: String,
    pub kind: String,
    pub summary: String,
    pub detail: String,
    pub source_url: Option<String>,
    pub source_title: Option<String>,
    #[specta(type = Vec<specta_typescript::Number>)]
    pub photo_ids: Vec<i64>,
    pub field_keys: Vec<String>,
    pub unread: bool,
}
impl From<ResearchStatus> for ResearchStatusDto {
    fn from(s: ResearchStatus) -> Self {
        Self {
            reason: s.reason.map(|r| ReasonDto {
                code: r.code,
                sentence: r.sentence,
            }),
            run: s.run.map(|r| RunViewDto {
                id: r.id,
                cost_micro_usd: r.cost_micro_usd,
                state: r.state,
                trigger: r.trigger,
                stage_reached: r.stage_reached,
                error: r.error,
            }),
            steps: s
                .steps
                .into_iter()
                .map(|v| StepViewDto {
                    seq: v.seq,
                    stage: v.stage,
                    kind: v.kind,
                    summary: v.summary,
                    detail: v.detail,
                    source_url: v.source_url,
                    source_title: v.source_title,
                    photo_ids: v.photo_ids,
                    field_keys: v.field_keys,
                    unread: v.unread,
                })
                .collect(),
            fields_filled: count(s.fields_filled),
            to_review: count(s.to_review),
            can_run: s.can_run,
            wait_ends_at: s.wait_ends_at,
            queue: s.queue.map(|q| QueueViewDto {
                position: count(q.position),
                running_session_id: q.running_session_id,
                running_name: q.running_name,
                manual: q.manual,
            }),
        }
    }
}
#[derive(Deserialize, Type)]
pub struct SecretsInputDto {
    pub model_key: Option<String>,
    pub search_key: Option<String>,
    pub reader_key: Option<String>,
}
#[derive(Serialize, Type)]
pub struct SecretsStateDto {
    pub model: bool,
    pub search: bool,
    pub reader: bool,
}
#[derive(Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExportSelectionDto {
    Range {
        #[specta(type = specta_typescript::Number)]
        from: i64,
        #[specta(type = specta_typescript::Number)]
        to: i64,
    },
    Items {
        #[specta(type = Vec<specta_typescript::Number>)]
        ids: Vec<i64>,
    },
}

#[tauri::command]
#[specta::specta]
pub async fn research_status(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<ResearchStatusDto, CommandError> {
    engine(&state)?
        .status(session_id.0)
        .map(Into::into)
        .map_err(Into::into)
}
#[derive(Serialize, Type)]
pub struct SourceSpendDto {
    pub source: String,
    #[specta(type = specta_typescript::Number)]
    pub micro_usd: i64,
}
#[derive(Serialize, Type)]
pub struct StageSpendDto {
    pub stage: String,
    #[specta(type = specta_typescript::Number)]
    pub micro_usd: i64,
}
#[derive(Serialize, Type)]
pub struct PeriodDto {
    #[specta(type = specta_typescript::Number)]
    pub total_micro_usd: i64,
    pub by_source: Vec<SourceSpendDto>,
    pub by_stage: Vec<StageSpendDto>,
    #[specta(type = specta_typescript::Number)]
    pub earlier_micro_usd: i64,
}
#[derive(Serialize, Type)]
pub struct SessionSpendDto {
    /// `null` = a deleted session (SP6 v2: shown as "Deleted session", not openable).
    #[specta(type = Option<specta_typescript::Number>)]
    pub session_id: Option<i64>,
    pub name: String,
    pub sku: String,
    #[specta(type = specta_typescript::Number)]
    pub micro_usd: i64,
}
#[derive(Serialize, Type)]
pub struct SpendingDto {
    pub today: PeriodDto,
    pub month: PeriodDto,
    pub total: PeriodDto,
    pub sessions: Vec<SessionSpendDto>,
}
impl From<psm_research::spending::Period> for PeriodDto {
    fn from(p: psm_research::spending::Period) -> Self {
        Self {
            total_micro_usd: p.total_micro_usd,
            by_source: p
                .by_source
                .into_iter()
                .map(|row| SourceSpendDto {
                    source: match row.source {
                        psm_research::spending::Source::Research => "research",
                        psm_research::spending::Source::Writer => "writer",
                        psm_research::spending::Source::SearchWindow => "search_window",
                    }
                    .into(),
                    micro_usd: row.micro_usd,
                })
                .collect(),
            by_stage: p
                .by_stage
                .into_iter()
                .map(|row| StageSpendDto {
                    stage: row.stage.as_str().into(),
                    micro_usd: row.micro_usd,
                })
                .collect(),
            earlier_micro_usd: p.earlier_micro_usd,
        }
    }
}
impl From<psm_research::spending::SpendingReport> for SpendingDto {
    fn from(report: psm_research::spending::SpendingReport) -> Self {
        Self {
            today: report.today.into(),
            month: report.month.into(),
            total: report.total.into(),
            sessions: report
                .sessions
                .into_iter()
                .map(|row| SessionSpendDto {
                    session_id: row.session_id,
                    name: row.name,
                    sku: row.sku,
                    micro_usd: row.micro_usd,
                })
                .collect(),
        }
    }
}
#[tauri::command]
#[specta::specta]
pub async fn research_spending(state: State<'_, AppState>) -> Result<SpendingDto, CommandError> {
    engine(&state)?
        .spending()
        .map(Into::into)
        .map_err(Into::into)
}
/// A6: the research state of every session that has one (or of `session_id` only), in one call.
#[tauri::command]
#[specta::specta]
pub async fn research_overview(
    state: State<'_, AppState>,
    session_id: Option<CommandId>,
) -> Result<Vec<SessionResearchDto>, CommandError> {
    engine(&state)?
        .overview(session_id.map(|s| s.0))
        .map(|rows| rows.into_iter().map(Into::into).collect())
        .map_err(Into::into)
}
/// UCi TR (08A §7B.2): one field's record, "`accepted_unchanged` of `checked` approved
/// unchanged" over its latest 100 checks.
#[derive(Serialize, Type)]
pub struct TrustRecordDto {
    pub key: String,
    pub accepted_unchanged: u32,
    pub checked: u32,
}

/// UCi: the records of `keys`, in the order given (no checks → 0 of 0).
#[tauri::command]
#[specta::specta]
pub async fn research_trust_records(
    state: State<'_, AppState>,
    keys: Vec<String>,
) -> Result<Vec<TrustRecordDto>, CommandError> {
    engine(&state)?
        .trust_records(&keys)
        .map(|records| {
            records
                .into_iter()
                .map(|r| TrustRecordDto {
                    key: r.key,
                    accepted_unchanged: r.accepted_unchanged,
                    checked: r.checked,
                })
                .collect()
        })
        .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn research_run(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<(), CommandError> {
    engine(&state)?.run(session_id.0).map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn research_run_many(
    state: State<'_, AppState>,
    session_ids: Vec<CommandId>,
) -> Result<BatchQueuedDto, CommandError> {
    engine(&state)?
        .run_many(&session_ids.into_iter().map(|id| id.0).collect::<Vec<_>>())
        .map(Into::into)
        .map_err(Into::into)
}
#[tauri::command]
#[specta::specta]
pub async fn research_secrets_set(
    state: State<'_, AppState>,
    input: SecretsInputDto,
) -> Result<(), CommandError> {
    engine(&state)?
        .secrets_set(SecretsInput {
            model_key: input.model_key,
            search_key: input.search_key,
            reader_key: input.reader_key,
        })
        .map_err(Into::into)
}
#[tauri::command]
#[specta::specta]
pub async fn research_secrets_state(
    state: State<'_, AppState>,
) -> Result<SecretsStateDto, CommandError> {
    engine(&state)?
        .secrets_state()
        .map(|s| SecretsStateDto {
            model: s.model,
            search: s.search,
            reader: s.reader,
        })
        .map_err(Into::into)
}
/// Saves the `research` value a site command returned (R7·U1 task 4) and returns it as text.
fn save_research(
    state: &State<'_, AppState>,
    value: serde_json::Value,
) -> Result<String, CommandError> {
    let saved = state.settings_set(&serde_json::json!({ "research": value }))?;
    Ok(saved["research"].to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn research_settings_reset(state: State<'_, AppState>) -> Result<String, CommandError> {
    let value = engine(&state)?.settings_reset()?;
    save_research(&state, value)
}

#[tauri::command]
#[specta::specta]
pub async fn research_site_add(
    state: State<'_, AppState>,
    site: String,
) -> Result<String, CommandError> {
    let value = engine(&state)?.site_add(&site)?;
    save_research(&state, value)
}
#[tauri::command]
#[specta::specta]
pub async fn research_site_remove(
    state: State<'_, AppState>,
    site: String,
) -> Result<String, CommandError> {
    let value = engine(&state)?.site_remove(&site)?;
    save_research(&state, value)
}
#[tauri::command]
#[specta::specta]
pub async fn research_sites_reorder(
    state: State<'_, AppState>,
    sites: Vec<String>,
) -> Result<String, CommandError> {
    let value = engine(&state)?.sites_reorder(&sites)?;
    save_research(&state, value)
}
#[tauri::command]
#[specta::specta]
pub async fn research_export(
    state: State<'_, AppState>,
    selection: ExportSelectionDto,
    dest: String,
) -> Result<String, CommandError> {
    let selection = match selection {
        ExportSelectionDto::Range { from, to } => ExportSelection::Range { from, to },
        ExportSelectionDto::Items { ids } => ExportSelection::Items(ids),
    };
    let service = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        service
            .export(selection, &PathBuf::from(dest))
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(CommandError::from)
    })
    .await
    .map_err(|error| CommandError::from(psm_core::Error::InvalidData(error.to_string())))?
}
