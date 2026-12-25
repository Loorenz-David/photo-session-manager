//! The engine's SQL (`master_plan_research.md` §6.4). Every function takes the connection of a
//! `SqliteStore::research_transaction`, so engine rows commit together with app rows.

use psm_core::{Error, Result};
use rusqlite::{Connection, OptionalExtension, params};

use crate::{
    domain::{RunState, RunTrigger},
    spending::Source,
};

pub(crate) fn db(error: rusqlite::Error) -> Error {
    Error::InvalidData(error.to_string())
}

/// The engine's five tables and the two partial unique indexes, and (W2, `master_plan_writer.md`
/// §4 Storage) the writer's findings (idempotent).
pub const TABLES: &str = "
CREATE TABLE IF NOT EXISTS research_runs (
    id INTEGER PRIMARY KEY,
    item_id INTEGER NOT NULL,
    session_id INTEGER NOT NULL,
    trigger TEXT NOT NULL,
    state TEXT NOT NULL,
    stage_reached TEXT,
    queued_at INTEGER NOT NULL,
    started_at INTEGER,
    finished_at INTEGER,
    cost_micro_usd INTEGER NOT NULL DEFAULT 0,
    settings_snapshot TEXT,
    form_snapshot TEXT,
    input_snapshot TEXT,
    error TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS research_runs_one_running
    ON research_runs(session_id) WHERE state='running';
CREATE UNIQUE INDEX IF NOT EXISTS research_runs_one_queued_v2
    ON research_runs(session_id) WHERE state='queued' AND trigger<>'illustrate';
CREATE INDEX IF NOT EXISTS research_runs_session ON research_runs(session_id, id);
CREATE INDEX IF NOT EXISTS research_runs_state ON research_runs(state, id);
CREATE INDEX IF NOT EXISTS research_runs_item ON research_runs(item_id, id);
CREATE TABLE IF NOT EXISTS research_steps (
    id INTEGER PRIMARY KEY,
    run_id INTEGER NOT NULL,
    seq INTEGER NOT NULL,
    stage TEXT NOT NULL,
    kind TEXT NOT NULL,
    summary TEXT NOT NULL,
    detail TEXT NOT NULL DEFAULT '',
    source_url TEXT,
    source_title TEXT,
    photo_ids TEXT NOT NULL,
    field_keys TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE(run_id, seq)
);
CREATE TABLE IF NOT EXISTS research_calls (
    id INTEGER PRIMARY KEY,
    run_id INTEGER NOT NULL,
    stage TEXT NOT NULL,
    unit_key TEXT NOT NULL,
    attempt INTEGER NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    effort TEXT NOT NULL,
    state TEXT NOT NULL,
    request TEXT NOT NULL,
    response TEXT,
    usage TEXT,
    cost_micro_usd INTEGER NOT NULL DEFAULT 0,
    started_at INTEGER NOT NULL,
    finished_at INTEGER,
    duration_ms INTEGER,
    error_class TEXT,
    error_text TEXT,
    redaction_hit INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS research_calls_run ON research_calls(run_id, stage, unit_key);
CREATE TABLE IF NOT EXISTS research_call_costs (
    id INTEGER PRIMARY KEY,
    call_id INTEGER UNIQUE,
    run_id INTEGER,
    session_id INTEGER,
    deleted_session INTEGER,
    source TEXT NOT NULL,
    stage TEXT,
    started_at INTEGER NOT NULL,
    cost_micro_usd INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS research_outbound (
    id INTEGER PRIMARY KEY,
    run_id INTEGER NOT NULL,
    call_id INTEGER NOT NULL,
    photo_id INTEGER NOT NULL,
    provider TEXT NOT NULL,
    sent_at INTEGER NOT NULL,
    sha256 TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS research_stage_outputs (
    run_id INTEGER NOT NULL,
    stage TEXT NOT NULL,
    unit_key TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    output TEXT NOT NULL,
    reused_from_run_id INTEGER,
    committed_at INTEGER NOT NULL,
    UNIQUE(run_id, stage, unit_key)
);
CREATE TABLE IF NOT EXISTS writer_findings (
    id INTEGER PRIMARY KEY,
    item_id INTEGER NOT NULL,
    session_id INTEGER NOT NULL,
    run_id INTEGER NOT NULL,
    kind TEXT NOT NULL,
    type TEXT NOT NULL,
    keys TEXT NOT NULL,
    text_field TEXT NOT NULL DEFAULT '',
    identity TEXT NOT NULL,
    text TEXT NOT NULL,
    mode TEXT NOT NULL,
    state TEXT NOT NULL,
    answer TEXT,
    created_at INTEGER NOT NULL,
    resolved_at INTEGER
);
CREATE INDEX IF NOT EXISTS writer_findings_item ON writer_findings(item_id, identity);
CREATE INDEX IF NOT EXISTS writer_findings_session ON writer_findings(session_id);
CREATE INDEX IF NOT EXISTS writer_findings_state_type ON writer_findings(state, type);
CREATE INDEX IF NOT EXISTS research_stage_outputs_reused_from_run_id ON research_stage_outputs(reused_from_run_id);
CREATE INDEX IF NOT EXISTS research_outbound_call_id ON research_outbound(call_id);
CREATE INDEX IF NOT EXISTS research_call_costs_run_id ON research_call_costs(run_id);
CREATE INDEX IF NOT EXISTS research_call_costs_started_at ON research_call_costs(started_at);
CREATE INDEX IF NOT EXISTS research_call_costs_session ON research_call_costs(session_id);
CREATE INDEX IF NOT EXISTS research_calls_started_at ON research_calls(started_at);
CREATE INDEX IF NOT EXISTS research_outbound_run_id ON research_outbound(run_id);
";

pub fn create_tables(conn: &Connection) -> Result<()> {
    // ID2 (DI5.1): `illustrate` runs are one per (item, photo), so several may wait for one
    // session; the one-queued-per-session index of the earlier builds is replaced by one that
    // leaves them out.
    conn.execute_batch("DROP INDEX IF EXISTS research_runs_one_queued;")
        .map_err(db)?;
    conn.execute_batch(TABLES).map_err(db)
}

/// One `research_runs` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRow {
    pub id: i64,
    pub item_id: i64,
    pub session_id: i64,
    pub trigger: RunTrigger,
    pub state: RunState,
    pub stage_reached: Option<String>,
    pub queued_at: i64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub cost_micro_usd: i64,
    pub settings_snapshot: Option<String>,
    pub form_snapshot: Option<String>,
    pub input_snapshot: Option<String>,
    pub error: Option<String>,
}

const RUN_COLUMNS: &str = "id,item_id,session_id,trigger,state,stage_reached,queued_at,started_at,\
    finished_at,cost_micro_usd,settings_snapshot,form_snapshot,input_snapshot,error";

fn run_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RunRow> {
    let trigger: String = r.get(3)?;
    let state: String = r.get(4)?;
    Ok(RunRow {
        id: r.get(0)?,
        item_id: r.get(1)?,
        session_id: r.get(2)?,
        trigger: RunTrigger::parse(&trigger).unwrap_or(RunTrigger::Manual),
        state: RunState::parse(&state).unwrap_or(RunState::Failed),
        stage_reached: r.get(5)?,
        queued_at: r.get(6)?,
        started_at: r.get(7)?,
        finished_at: r.get(8)?,
        cost_micro_usd: r.get(9)?,
        settings_snapshot: r.get(10)?,
        form_snapshot: r.get(11)?,
        input_snapshot: r.get(12)?,
        error: r.get(13)?,
    })
}

/// A run row to insert.
#[derive(Debug, Clone)]
pub struct NewRun {
    pub item_id: i64,
    pub session_id: i64,
    pub trigger: RunTrigger,
    pub state: RunState,
    pub queued_at: i64,
    pub started_at: Option<i64>,
    pub settings_snapshot: Option<String>,
    pub form_snapshot: Option<String>,
    pub input_snapshot: Option<String>,
}

pub fn insert_run(conn: &Connection, run: &NewRun) -> Result<i64> {
    conn.execute(
        "INSERT INTO research_runs(item_id,session_id,trigger,state,queued_at,started_at,\
         settings_snapshot,form_snapshot,input_snapshot) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            run.item_id,
            run.session_id,
            run.trigger.as_str(),
            run.state.as_str(),
            run.queued_at,
            run.started_at,
            run.settings_snapshot,
            run.form_snapshot,
            run.input_snapshot,
        ],
    )
    .map_err(db)?;
    Ok(conn.last_insert_rowid())
}

pub fn run(conn: &Connection, id: i64) -> Result<Option<RunRow>> {
    conn.query_row(
        &format!("SELECT {RUN_COLUMNS} FROM research_runs WHERE id=?1"),
        [id],
        run_row,
    )
    .optional()
    .map_err(db)
}

/// Every research run, oldest first; `session` narrows to one session. Browse runs (A12: one
/// call from the "Search this photo" window), look runs (W1) and writer runs (W2) are not
/// research runs and are left out; see [`all_runs`].
pub fn runs(conn: &Connection, session: Option<i64>) -> Result<Vec<RunRow>> {
    let sql = if session.is_some() {
        format!(
            "SELECT {RUN_COLUMNS} FROM research_runs WHERE session_id=?1 AND trigger NOT IN ('browse','look','write','illustrate','setup') ORDER BY id"
        )
    } else {
        format!(
            "SELECT {RUN_COLUMNS} FROM research_runs WHERE trigger NOT IN ('browse','look','write','illustrate','setup') ORDER BY id"
        )
    };
    let mut stmt = conn.prepare(&sql).map_err(db)?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(session), run_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// Every run, browse runs included (the export), oldest first.
pub fn all_runs(conn: &Connection, session: Option<i64>) -> Result<Vec<RunRow>> {
    let sql = if session.is_some() {
        format!("SELECT {RUN_COLUMNS} FROM research_runs WHERE session_id=?1 ORDER BY id")
    } else {
        format!("SELECT {RUN_COLUMNS} FROM research_runs ORDER BY id")
    };
    let mut stmt = conn.prepare(&sql).map_err(db)?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(session), run_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// Every run in `state`, app-wide, oldest first.
pub fn runs_in_state(conn: &Connection, state: RunState) -> Result<Vec<RunRow>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {RUN_COLUMNS} FROM research_runs WHERE state=?1 ORDER BY id"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map([state.as_str()], run_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

pub fn set_run_state(
    conn: &Connection,
    id: i64,
    state: RunState,
    error: Option<&str>,
    finished_at: Option<i64>,
) -> Result<()> {
    conn.execute(
        "UPDATE research_runs SET state=?1,error=COALESCE(?2,error),\
         finished_at=COALESCE(?3,finished_at) WHERE id=?4",
        params![state.as_str(), error, finished_at, id],
    )
    .map_err(db)?;
    Ok(())
}

pub fn set_stage_reached(conn: &Connection, id: i64, stage: &str) -> Result<()> {
    conn.execute(
        "UPDATE research_runs SET stage_reached=?1 WHERE id=?2",
        params![stage, id],
    )
    .map_err(db)?;
    Ok(())
}

pub fn set_trigger(conn: &Connection, id: i64, trigger: RunTrigger) -> Result<()> {
    conn.execute(
        "UPDATE research_runs SET trigger=?1 WHERE id=?2",
        params![trigger.as_str(), id],
    )
    .map_err(db)?;
    Ok(())
}

/// The start transaction's update (MC-A6): `running`, `started_at` and the three snapshots.
pub fn start_run(
    conn: &Connection,
    id: i64,
    started_at: i64,
    settings_snapshot: &str,
    form_snapshot: &str,
    input_snapshot: &str,
) -> Result<bool> {
    // MC-A6 (MA13): one running run app-wide, re-checked inside the start transaction, so two
    // starts that both read "nothing running" cannot both commit.
    let changed = conn
        .execute(
            "UPDATE research_runs SET state='running',started_at=?1,settings_snapshot=?2,\
             form_snapshot=?3,input_snapshot=?4 WHERE id=?5 AND state='queued' \
             AND NOT EXISTS (SELECT 1 FROM research_runs WHERE state='running')",
            params![
                started_at,
                settings_snapshot,
                form_snapshot,
                input_snapshot,
                id
            ],
        )
        .map_err(db)?;
    Ok(changed == 1)
}

pub fn add_run_cost(conn: &Connection, id: i64, micro_usd: i64) -> Result<()> {
    conn.execute(
        "UPDATE research_runs SET cost_micro_usd=cost_micro_usd+?1 WHERE id=?2",
        params![micro_usd, id],
    )
    .map_err(db)?;
    Ok(())
}

/// SP2 v2: the call's ledger row, upserted from the call and its run: `(call_id, run_id,
/// session_id = the run's, source = SP3 of the run's trigger, stage, started_at, cost)`; a row
/// already there only takes the new cost. The row outlives the call record (retention) and the
/// session (Delete session detaches it, SP2A).
pub fn record_call_cost(conn: &Connection, call_id: i64) -> Result<()> {
    let trigger: Option<String> = conn
        .query_row(
            "SELECT r.trigger FROM research_calls c JOIN research_runs r ON r.id=c.run_id \
             WHERE c.id=?1",
            [call_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    let source = trigger
        .as_deref()
        .and_then(RunTrigger::parse)
        .map_or(Source::Research, Source::of);
    conn.execute(
        "INSERT INTO research_call_costs\
         (call_id,run_id,session_id,source,stage,started_at,cost_micro_usd) \
         SELECT c.id, r.id, r.session_id, ?2, c.stage, c.started_at, c.cost_micro_usd \
         FROM research_calls c LEFT JOIN research_runs r ON r.id=c.run_id WHERE c.id=?1 \
         ON CONFLICT(call_id) DO UPDATE SET cost_micro_usd=excluded.cost_micro_usd",
        params![call_id, source.as_str()],
    )
    .map_err(db)?;
    Ok(())
}

/// One `research_calls` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRow {
    pub id: i64,
    pub run_id: i64,
    pub stage: String,
    pub unit_key: String,
    pub attempt: i64,
    pub provider: String,
    pub model: String,
    pub effort: String,
    pub state: String,
    pub request: String,
    pub response: Option<String>,
    pub usage: Option<String>,
    pub cost_micro_usd: i64,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub duration_ms: Option<i64>,
    pub error_class: Option<String>,
    pub error_text: Option<String>,
    pub redaction_hit: bool,
}

const CALL_COLUMNS: &str = "id,run_id,stage,unit_key,attempt,provider,model,effort,state,request,\
    response,usage,cost_micro_usd,started_at,finished_at,duration_ms,error_class,error_text,\
    redaction_hit";

fn call_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<CallRow> {
    Ok(CallRow {
        id: r.get(0)?,
        run_id: r.get(1)?,
        stage: r.get(2)?,
        unit_key: r.get(3)?,
        attempt: r.get(4)?,
        provider: r.get(5)?,
        model: r.get(6)?,
        effort: r.get(7)?,
        state: r.get(8)?,
        request: r.get(9)?,
        response: r.get(10)?,
        usage: r.get(11)?,
        cost_micro_usd: r.get(12)?,
        started_at: r.get(13)?,
        finished_at: r.get(14)?,
        duration_ms: r.get(15)?,
        error_class: r.get(16)?,
        error_text: r.get(17)?,
        redaction_hit: r.get::<_, i64>(18)? != 0,
    })
}

/// The calls of a run (every run when `None`), in insert order.
pub fn calls(conn: &Connection, run_id: Option<i64>) -> Result<Vec<CallRow>> {
    let sql = if run_id.is_some() {
        format!("SELECT {CALL_COLUMNS} FROM research_calls WHERE run_id=?1 ORDER BY id")
    } else {
        format!("SELECT {CALL_COLUMNS} FROM research_calls ORDER BY id")
    };
    let mut stmt = conn.prepare(&sql).map_err(db)?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(run_id), call_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// A call record in state `sent`.
pub struct NewCall<'a> {
    pub run_id: i64,
    pub stage: &'a str,
    pub unit_key: &'a str,
    pub attempt: i64,
    pub provider: &'a str,
    pub model: &'a str,
    pub effort: &'a str,
    pub request: &'a str,
    pub started_at: i64,
    pub redaction_hit: bool,
}

pub fn insert_call(conn: &Connection, call: &NewCall<'_>) -> Result<i64> {
    conn.execute(
        "INSERT INTO research_calls(run_id,stage,unit_key,attempt,provider,model,effort,state,\
         request,started_at,redaction_hit) VALUES (?1,?2,?3,?4,?5,?6,?7,'sent',?8,?9,?10)",
        params![
            call.run_id,
            call.stage,
            call.unit_key,
            call.attempt,
            call.provider,
            call.model,
            call.effort,
            call.request,
            call.started_at,
            i64::from(call.redaction_hit),
        ],
    )
    .map_err(db)?;
    Ok(conn.last_insert_rowid())
}

/// How a call record ends.
pub struct CallEnd<'a> {
    pub state: &'a str,
    pub response: Option<&'a str>,
    pub usage: Option<&'a str>,
    pub cost_micro_usd: i64,
    pub finished_at: i64,
    pub duration_ms: i64,
    pub error_class: Option<&'a str>,
    pub error_text: Option<&'a str>,
    pub redaction_hit: bool,
}

pub fn end_call(conn: &Connection, id: i64, end: &CallEnd<'_>) -> Result<()> {
    conn.execute(
        "UPDATE research_calls SET state=?1,response=?2,usage=?3,cost_micro_usd=?4,finished_at=?5,\
         duration_ms=?6,error_class=?7,error_text=?8,redaction_hit=MAX(redaction_hit,?9) WHERE id=?10",
        params![
            end.state,
            end.response,
            end.usage,
            end.cost_micro_usd,
            end.finished_at,
            end.duration_ms,
            end.error_class,
            end.error_text,
            i64::from(end.redaction_hit),
            id,
        ],
    )
    .map_err(db)?;
    Ok(())
}

/// The attempt number the next call of a unit gets on one provider: calls never sent do not count.
pub fn next_attempt(
    conn: &Connection,
    run_id: i64,
    stage: &str,
    unit_key: &str,
    provider: &str,
) -> Result<i64> {
    let used: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM research_calls WHERE run_id=?1 AND stage=?2 AND unit_key=?3 \
             AND provider=?4 AND state!='not_sent'",
            params![run_id, stage, unit_key, provider],
            |r| r.get(0),
        )
        .map_err(db)?;
    Ok(used + 1)
}

/// The calls of a run still `sent` with no response (left by a kill).
pub fn open_calls(conn: &Connection, run_id: i64) -> Result<Vec<CallRow>> {
    Ok(calls(conn, Some(run_id))?
        .into_iter()
        .filter(|c| c.state == "sent")
        .collect())
}

/// `(started_at, cost)` of every ledger row (detached included), for today's spend (MC-A8, SP4
/// v2: the rows the spending report reads).
pub fn ledger_costs(conn: &Connection) -> Result<Vec<(i64, i64)>> {
    ledger_costs_since(conn, i64::MIN)
}

/// `(started_at, cost)` of the ledger rows started at or after `since_ms` (CR32: today's spend
/// reads only the last days, answered by `research_call_costs_started_at`).
pub fn ledger_costs_since(conn: &Connection, since_ms: i64) -> Result<Vec<(i64, i64)>> {
    let mut stmt = conn
        .prepare("SELECT started_at,cost_micro_usd FROM research_call_costs WHERE started_at>=?1")
        .map_err(db)?;
    let rows = stmt
        .query_map([since_ms], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// One `research_outbound` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundRow {
    pub id: i64,
    pub run_id: i64,
    pub call_id: i64,
    pub photo_id: i64,
    pub provider: String,
    pub sent_at: i64,
    pub sha256: String,
}

pub fn insert_outbound(
    conn: &Connection,
    run_id: i64,
    call_id: i64,
    photo_id: i64,
    provider: &str,
    sent_at: i64,
    sha256: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO research_outbound(run_id,call_id,photo_id,provider,sent_at,sha256) \
         VALUES (?1,?2,?3,?4,?5,?6)",
        params![run_id, call_id, photo_id, provider, sent_at, sha256],
    )
    .map_err(db)?;
    Ok(())
}

/// A call that never left: its outbound rows are not proof of anything sent.
pub fn delete_outbound(conn: &Connection, call_id: i64) -> Result<()> {
    conn.execute("DELETE FROM research_outbound WHERE call_id=?1", [call_id])
        .map_err(db)?;
    Ok(())
}

pub fn outbound(conn: &Connection, run_id: Option<i64>) -> Result<Vec<OutboundRow>> {
    let sql = if run_id.is_some() {
        "SELECT id,run_id,call_id,photo_id,provider,sent_at,sha256 FROM research_outbound WHERE run_id=?1 ORDER BY id"
    } else {
        "SELECT id,run_id,call_id,photo_id,provider,sent_at,sha256 FROM research_outbound ORDER BY id"
    };
    let mut stmt = conn.prepare(sql).map_err(db)?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(run_id), |r| {
            Ok(OutboundRow {
                id: r.get(0)?,
                run_id: r.get(1)?,
                call_id: r.get(2)?,
                photo_id: r.get(3)?,
                provider: r.get(4)?,
                sent_at: r.get(5)?,
                sha256: r.get(6)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// A trace step to commit; `seq` is taken in the committing transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewStep {
    pub stage: String,
    pub kind: crate::domain::StepKind,
    pub summary: String,
    pub detail: String,
    pub source_url: Option<String>,
    pub source_title: Option<String>,
    pub photo_ids: Vec<i64>,
    pub field_keys: Vec<String>,
}

/// One `research_steps` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRow {
    pub id: i64,
    pub run_id: i64,
    pub seq: i64,
    pub stage: String,
    pub kind: String,
    pub summary: String,
    pub detail: String,
    pub source_url: Option<String>,
    pub source_title: Option<String>,
    pub photo_ids: Vec<i64>,
    pub field_keys: Vec<String>,
    pub created_at: i64,
}

/// Inserts a step at `max(seq of the run) + 1` (gapless, in commit order) and returns its seq.
pub fn insert_step(conn: &Connection, run_id: i64, step: &NewStep, at: i64) -> Result<i64> {
    let seq: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(seq),0)+1 FROM research_steps WHERE run_id=?1",
            [run_id],
            |r| r.get(0),
        )
        .map_err(db)?;
    let photo_ids =
        serde_json::to_string(&step.photo_ids).map_err(|e| Error::InvalidData(e.to_string()))?;
    let field_keys =
        serde_json::to_string(&step.field_keys).map_err(|e| Error::InvalidData(e.to_string()))?;
    conn.execute(
        "INSERT INTO research_steps(run_id,seq,stage,kind,summary,detail,source_url,source_title,\
         photo_ids,field_keys,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            run_id,
            seq,
            step.stage,
            step.kind.as_str(),
            step.summary,
            step.detail,
            step.source_url,
            step.source_title,
            photo_ids,
            field_keys,
            at,
        ],
    )
    .map_err(db)?;
    Ok(seq)
}

pub fn steps(conn: &Connection, run_id: i64) -> Result<Vec<StepRow>> {
    let mut stmt = conn
        .prepare(
            "SELECT id,run_id,seq,stage,kind,summary,detail,source_url,source_title,photo_ids,\
             field_keys,created_at FROM research_steps WHERE run_id=?1 ORDER BY seq",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([run_id], |r| {
            let photo_ids: String = r.get(9)?;
            let field_keys: String = r.get(10)?;
            Ok(StepRow {
                id: r.get(0)?,
                run_id: r.get(1)?,
                seq: r.get(2)?,
                stage: r.get(3)?,
                kind: r.get(4)?,
                summary: r.get(5)?,
                detail: r.get(6)?,
                source_url: r.get(7)?,
                source_title: r.get(8)?,
                photo_ids: serde_json::from_str(&photo_ids).unwrap_or_default(),
                field_keys: serde_json::from_str(&field_keys).unwrap_or_default(),
                created_at: r.get(11)?,
            })
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// One committed unit (`research_stage_outputs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputRow {
    pub run_id: i64,
    pub stage: String,
    pub unit_key: String,
    pub fingerprint: String,
    pub output: String,
    pub reused_from_run_id: Option<i64>,
    pub committed_at: i64,
}

fn output_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<OutputRow> {
    Ok(OutputRow {
        run_id: r.get(0)?,
        stage: r.get(1)?,
        unit_key: r.get(2)?,
        fingerprint: r.get(3)?,
        output: r.get(4)?,
        reused_from_run_id: r.get(5)?,
        committed_at: r.get(6)?,
    })
}

const OUTPUT_COLUMNS: &str =
    "run_id,stage,unit_key,fingerprint,output,reused_from_run_id,committed_at";

pub fn insert_output(conn: &Connection, row: &OutputRow) -> Result<()> {
    conn.execute(
        "INSERT INTO research_stage_outputs(run_id,stage,unit_key,fingerprint,output,\
         reused_from_run_id,committed_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            row.run_id,
            row.stage,
            row.unit_key,
            row.fingerprint,
            row.output,
            row.reused_from_run_id,
            row.committed_at,
        ],
    )
    .map_err(db)?;
    Ok(())
}

pub fn output(
    conn: &Connection,
    run_id: i64,
    stage: &str,
    unit_key: &str,
) -> Result<Option<OutputRow>> {
    conn.query_row(
        &format!(
            "SELECT {OUTPUT_COLUMNS} FROM research_stage_outputs \
             WHERE run_id=?1 AND stage=?2 AND unit_key=?3"
        ),
        params![run_id, stage, unit_key],
        output_row,
    )
    .optional()
    .map_err(db)
}

/// The committed units of a run, in commit order.
pub fn outputs(conn: &Connection, run_id: i64) -> Result<Vec<OutputRow>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {OUTPUT_COLUMNS} FROM research_stage_outputs WHERE run_id=?1 ORDER BY rowid"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map([run_id], output_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// MC-A11 retention: the call rows started at or before `cutoff` (`started_at + record_days ×
/// 86 400 000 ≤ now` ⇔ `started_at ≤ now − record_days × 86 400 000`).
pub fn calls_started_by(conn: &Connection, cutoff: i64) -> Result<Vec<CallRow>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {CALL_COLUMNS} FROM research_calls WHERE started_at<=?1 ORDER BY started_at,id"
        ))
        .map_err(db)?;
    stmt.query_map([cutoff], call_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
}

/// Deletes a call record (retention); SP2A v2 (a): its ledger row stays, detached from the call.
pub fn delete_call(conn: &Connection, id: i64) -> Result<()> {
    conn.execute(
        "UPDATE research_call_costs SET call_id=NULL WHERE call_id=?1",
        [id],
    )
    .map_err(db)?;
    conn.execute("DELETE FROM research_calls WHERE id=?1", [id])
        .map_err(db)?;
    Ok(())
}

/// One `research_feedback` row as the export writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackRow {
    pub id: i64,
    pub key: String,
    pub suggested_value: String,
    pub confidence: String,
    pub final_value: Option<String>,
    pub action: String,
    pub at: i64,
}

/// The item's feedback rows at or after `since` (UTC ms), oldest first.
pub fn feedback_since(conn: &Connection, item_id: i64, since: i64) -> Result<Vec<FeedbackRow>> {
    let mut stmt = conn
        .prepare(
            "SELECT id,key,suggested_value,confidence,final_value,action,at FROM research_feedback \
             WHERE item_id=?1 AND at>=?2 ORDER BY at,id",
        )
        .map_err(db)?;
    stmt.query_map(params![item_id, since], |r| {
        Ok(FeedbackRow {
            id: r.get(0)?,
            key: r.get(1)?,
            suggested_value: r.get(2)?,
            confidence: r.get(3)?,
            final_value: r.get(4)?,
            action: r.get(5)?,
            at: r.get(6)?,
        })
    })
    .map_err(db)?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(db)
}

/// Whether the photo row is gone or `deleted` (MC-A11 exclusions at export time).
pub fn photo_deleted(conn: &Connection, photo_id: i64) -> Result<bool> {
    use rusqlite::OptionalExtension;
    let class: Option<String> = conn
        .query_row(
            "SELECT classification FROM photos WHERE id=?1",
            [photo_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?;
    Ok(class.is_none_or(|c| c == "deleted"))
}

/// The item's folder key (`items.folder_key`).
pub fn folder_key(conn: &Connection, item_id: i64) -> Result<Option<String>> {
    conn.query_row("SELECT folder_key FROM items WHERE id=?1", [item_id], |r| {
        r.get(0)
    })
    .optional()
    .map_err(db)
}

// ---------------------------------------------------------------------------------------------
// ID2 (master plan illustrator §4.4): the session's illustrations and their drawings. The tables
// are created by the app's store (`ensure_illustrator_tables`); the illustrator reads and writes
// them inside `research_transaction`, so a run's result commits with its run row.

use psm_core::domain::illustration::{
    CheckOutcome, DeliveredFormat, DrawingSource, Illustration, IllustrationDrawing,
    IllustrationState,
};

/// A stored snake_case name back to its enum.
fn named<T: serde::de::DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|e| Error::InvalidData(format!("{text}: {e}")))
}

/// An enum to its stored snake_case name.
pub(crate) fn name_of<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

const ILLUSTRATION_COLUMNS: &str = "id,session_id,item_id,view_id,drawing_id,source_photo_id,state,\
    approved,reason,geometry,human_points,values_snapshot,webp_sha,changed_at,file_format,sheet_key";

/// A row and its stored state and file format names (turned into enums by the caller).
fn illustration_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<(Illustration, String, String)> {
    let state: String = r.get(6)?;
    Ok((
        Illustration {
            id: r.get(0)?,
            session_id: r.get(1)?,
            item_id: r.get(2)?,
            view_id: r.get(3)?,
            drawing_id: r.get(4)?,
            source_photo_id: r.get(5)?,
            state: IllustrationState::Failed,
            approved: r.get::<_, i64>(7)? != 0,
            reason: r.get(8)?,
            geometry: r.get(9)?,
            human_points: r.get(10)?,
            values_snapshot: r.get(11)?,
            webp_sha: r.get(12)?,
            file_format: DeliveredFormat::Webp,
            sheet_key: r.get(15)?,
            changed_at: r.get(13)?,
        },
        state,
        r.get(14)?,
    ))
}

fn illustrations_where(conn: &Connection, filter: &str, arg: i64) -> Result<Vec<Illustration>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {ILLUSTRATION_COLUMNS} FROM illustrations WHERE {filter} ORDER BY id"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map([arg], illustration_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    rows.into_iter()
        .map(|(mut row, state, file_format)| {
            row.state = named(&state)?;
            row.file_format = named(&file_format)?;
            Ok(row)
        })
        .collect()
}

/// The illustrations of a session, oldest first.
pub fn illustrations(conn: &Connection, session_id: i64) -> Result<Vec<Illustration>> {
    illustrations_where(conn, "session_id=?1", session_id)
}

pub fn illustration(conn: &Connection, id: i64) -> Result<Option<Illustration>> {
    Ok(illustrations_where(conn, "id=?1", id)?.pop())
}

/// PD2 (CR33): what kind of session change a new WebP on a published session is. The write
/// path decides it (never inferred from the row); a writer that never writes a new WebP passes
/// `Redrawn`, which then writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingChange {
    /// A run delivered the drawing (`draw`, `correct`, `place`): kind `drawing`.
    Delivered,
    /// The drawing was recomposed without a call (values, lines, points): kind `drawing_redrawn`.
    Redrawn,
}

impl DrawingChange {
    fn kind(self) -> &'static str {
        match self {
            Self::Delivered => psm_core::domain::session::SESSION_CHANGE_DRAWING,
            Self::Redrawn => psm_core::domain::session::SESSION_CHANGE_DRAWING_REDRAWN,
        }
    }
}

/// Inserts the (session, view) row or replaces every column of it; returns its id.
///
/// ID4 (PB.6, PD2): a new WebP version on a session that was published records one A10 session
/// change of `change`'s kind (`drawing` / `drawing_redrawn`), so the session shows "Changed after
/// publishing" with the drawing's own reason. DS9 (MC-DI13): the same while its first publish is
/// not finished, whose retry sends the file it froze and not this one.
pub fn put_illustration(
    conn: &Connection,
    row: &Illustration,
    change: DrawingChange,
) -> Result<i64> {
    let before: Option<(Option<String>, Option<i64>)> = conn
        .query_row(
            "SELECT webp_sha,drawing_id FROM illustrations WHERE session_id=?1 AND view_id=?2",
            params![row.session_id, row.view_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db)?;
    // FR.3 (UCe): a new drawing (another `drawing_id`) clears the view's framing.
    let new_drawing = before
        .as_ref()
        .is_some_and(|(_, drawing_id)| *drawing_id != row.drawing_id);
    let new_version = row.webp_sha.is_some() && before.and_then(|b| b.0) != row.webp_sha;
    let told: bool = new_version
        && conn
            .query_row(
                "SELECT published_at IS NOT NULL OR EXISTS(SELECT 1 FROM publish_items p \
                 WHERE p.session_id=sessions.id AND p.step NOT IN ('done','cancelled')) \
                 FROM sessions WHERE id=?1",
                [row.session_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?
            .unwrap_or(false);
    if told {
        conn.execute(
            "UPDATE sessions SET change_seq=change_seq+1,last_activity_at=?2 WHERE id=?1",
            params![row.session_id, row.changed_at],
        )
        .map_err(db)?;
        conn.execute(
            "INSERT INTO session_changes(session_id,seq,kind,raw_path,at) \
             SELECT id,change_seq,?3,NULL,?2 FROM sessions WHERE id=?1",
            params![row.session_id, row.changed_at, change.kind()],
        )
        .map_err(db)?;
    }
    conn.execute(
        "INSERT INTO illustrations(session_id,item_id,view_id,drawing_id,source_photo_id,state,\
         approved,reason,geometry,human_points,values_snapshot,webp_sha,changed_at,file_format,\
         sheet_key) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15) \
         ON CONFLICT(session_id,view_id) DO UPDATE SET item_id=excluded.item_id,\
         drawing_id=excluded.drawing_id,source_photo_id=excluded.source_photo_id,\
         state=excluded.state,approved=excluded.approved,reason=excluded.reason,\
         geometry=excluded.geometry,human_points=excluded.human_points,\
         values_snapshot=excluded.values_snapshot,webp_sha=excluded.webp_sha,\
         changed_at=excluded.changed_at,file_format=excluded.file_format,\
         sheet_key=excluded.sheet_key",
        params![
            row.session_id,
            row.item_id,
            row.view_id,
            row.drawing_id,
            row.source_photo_id,
            name_of(&row.state),
            i64::from(row.approved),
            row.reason,
            row.geometry,
            row.human_points,
            row.values_snapshot,
            row.webp_sha,
            row.changed_at,
            row.file_format.ending(),
            row.sheet_key,
        ],
    )
    .map_err(db)?;
    if new_drawing {
        conn.execute(
            "UPDATE illustrations SET framing=NULL WHERE session_id=?1 AND view_id=?2",
            params![row.session_id, row.view_id],
        )
        .map_err(db)?;
    }
    conn.query_row(
        "SELECT id FROM illustrations WHERE session_id=?1 AND view_id=?2",
        params![row.session_id, row.view_id],
        |r| r.get(0),
    )
    .map_err(db)
}

const DRAWING_COLUMNS: &str = "id,session_id,item_id,source_photo_id,run_id,drawing_sha,other_sha,\
    source,check_outcome,reason,findings,iou,created_at";

fn drawings_where(
    conn: &Connection,
    filter: &str,
    args: &[&dyn rusqlite::ToSql],
) -> Result<Vec<IllustrationDrawing>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {DRAWING_COLUMNS} FROM illustration_drawings WHERE {filter} ORDER BY id"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map(args, |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, Option<String>>(9)?,
                r.get::<_, String>(10)?,
                r.get::<_, Option<f64>>(11)?,
                r.get::<_, i64>(12)?,
            ))
        })
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    rows.into_iter()
        .map(|row| {
            Ok(IllustrationDrawing {
                id: row.0,
                session_id: row.1,
                item_id: row.2,
                source_photo_id: row.3,
                run_id: row.4,
                drawing_sha: row.5,
                other_sha: row.6,
                source: named::<DrawingSource>(&row.7)?,
                check: named::<CheckOutcome>(&row.8)?,
                reason: row.9,
                findings: serde_json::from_str(&row.10).unwrap_or_default(),
                iou: row.11,
                created_at: row.12,
            })
        })
        .collect()
}

pub fn drawing(conn: &Connection, id: i64) -> Result<Option<IllustrationDrawing>> {
    Ok(drawings_where(conn, "id=?1", &[&id])?.pop())
}

/// The latest drawing of a session's photo.
pub fn latest_drawing(
    conn: &Connection,
    session_id: i64,
    photo_id: i64,
) -> Result<Option<IllustrationDrawing>> {
    Ok(drawings_where(
        conn,
        "session_id=?1 AND source_photo_id=?2",
        &[&session_id, &photo_id],
    )?
    .pop())
}

/// CD.1: the photo's latest AI (`styled`) drawing; a code drawing counts as not drawn.
pub fn latest_styled_drawing(
    conn: &Connection,
    session_id: i64,
    photo_id: i64,
) -> Result<Option<IllustrationDrawing>> {
    Ok(drawings_where(
        conn,
        "session_id=?1 AND source_photo_id=?2 AND source='styled'",
        &[&session_id, &photo_id],
    )?
    .pop())
}

pub fn insert_drawing(conn: &Connection, row: &IllustrationDrawing) -> Result<i64> {
    conn.execute(
        "INSERT INTO illustration_drawings(session_id,item_id,source_photo_id,run_id,drawing_sha,\
         other_sha,source,check_outcome,reason,findings,iou,created_at) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            row.session_id,
            row.item_id,
            row.source_photo_id,
            row.run_id,
            row.drawing_sha,
            row.other_sha,
            name_of(&row.source),
            name_of(&row.check),
            row.reason,
            serde_json::to_string(&row.findings).unwrap_or_else(|_| "[]".into()),
            row.iou,
            row.created_at,
        ],
    )
    .map_err(db)?;
    Ok(conn.last_insert_rowid())
}

/// "Use other attempt" (IS3): the two attempts of a drawing change places. FR.3 (UCe): the
/// views of that drawing show another image, so their framing is cleared.
pub fn swap_attempts(conn: &Connection, drawing_id: i64) -> Result<()> {
    let swapped = conn
        .execute(
            "UPDATE illustration_drawings SET drawing_sha=other_sha, other_sha=drawing_sha \
             WHERE id=?1 AND other_sha IS NOT NULL",
            [drawing_id],
        )
        .map_err(db)?;
    if swapped > 0 {
        conn.execute(
            // Through the session's rows (the `(session_id, view_id)` key), not a scan.
            "UPDATE illustrations SET framing=NULL \
             WHERE session_id=(SELECT session_id FROM illustration_drawings WHERE id=?1) \
             AND drawing_id=?1",
            [drawing_id],
        )
        .map_err(db)?;
    }
    Ok(())
}

/// The `illustrate` runs of a session in `states`, oldest first.
pub fn illustrate_runs(conn: &Connection, session_id: Option<i64>) -> Result<Vec<RunRow>> {
    Ok(all_runs(conn, session_id)?
        .into_iter()
        .filter(|r| r.trigger == RunTrigger::Illustrate)
        .collect())
}

/// The `illustrate` runs of one item, in any state, oldest first (asked during work: the busy
/// check, the trigger's scan, the daily correction limit; CR32 DB1 (g): indexed, never every run).
pub fn illustrate_runs_of_item(conn: &Connection, item_id: i64) -> Result<Vec<RunRow>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {RUN_COLUMNS} FROM research_runs WHERE item_id=?1 AND trigger='illustrate' ORDER BY id"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map([item_id], run_row)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)?;
    Ok(rows)
}

/// A run back to `running` after the gateway marked it failed inside an illustrator unit (DI5.4:
/// a failed call is a fallback reason, not the run's end).
pub fn resume_running(conn: &Connection, id: i64) -> Result<()> {
    conn.execute(
        "UPDATE research_runs SET state='running',error=NULL,finished_at=NULL \
         WHERE id=?1 AND state='failed'",
        [id],
    )
    .map_err(db)?;
    Ok(())
}

/// Whether any illustration or drawing row still names the file `sha`: as a delivered file (WebP
/// or PNG, MC-DI13), a drawing layer or the other attempt's layer. A delivered PNG and a drawing
/// layer share one folder and one ending, so a `.png` may go only when this is false. A file a
/// publish froze is in use until that publish is done or cancelled: a retry sends it (07A MC-10).
pub fn sha_in_use(conn: &Connection, sha: &str) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM illustrations WHERE webp_sha=?1) \
         OR EXISTS(SELECT 1 FROM illustration_drawings WHERE drawing_sha=?1 OR other_sha=?1) \
         OR EXISTS(SELECT 1 FROM publish_items WHERE step IN ('held','prepare','upload','update',\
         'describe','failed') AND instr(frozen_illustrations,?1)>0)",
        [sha],
        |r| r.get(0),
    )
    .map_err(db)
}

// IC4 (master plan illustrator §5 TP1): the photographer's tap on the piece, one per photo.

/// A stored tap: where on the photo (0..1 of the whole, unturned preview) and the composition
/// revision it was made on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PieceTap {
    pub x: f64,
    pub y: f64,
    pub composition_rev: i64,
}

/// The photo's stored tap, valid or not.
pub fn piece_tap(conn: &Connection, photo_id: i64) -> Result<Option<PieceTap>> {
    conn.query_row(
        "SELECT x,y,composition_rev FROM illustration_taps WHERE photo_id=?1",
        [photo_id],
        |r| {
            Ok(PieceTap {
                x: r.get(0)?,
                y: r.get(1)?,
                composition_rev: r.get(2)?,
            })
        },
    )
    .optional()
    .map_err(db)
}

/// TP1/TP2: stores the photo's tap; a new tap replaces the earlier one.
pub fn put_piece_tap(conn: &Connection, photo_id: i64, tap: PieceTap, now_ms: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO illustration_taps(photo_id,x,y,composition_rev,tapped_at) \
         VALUES (?1,?2,?3,?4,?5) ON CONFLICT(photo_id) DO UPDATE SET x=excluded.x, \
         y=excluded.y, composition_rev=excluded.composition_rev, tapped_at=excluded.tapped_at",
        params![photo_id, tap.x, tap.y, tap.composition_rev, now_ms],
    )
    .map_err(db)?;
    Ok(())
}

/// TP3: the photo's tap while its revision is `composition_rev`; a tap of another revision is
/// stale and deleted here.
pub fn valid_piece_tap(
    conn: &Connection,
    photo_id: i64,
    composition_rev: i64,
) -> Result<Option<PieceTap>> {
    conn.execute(
        "DELETE FROM illustration_taps WHERE photo_id=?1 AND composition_rev!=?2",
        params![photo_id, composition_rev],
    )
    .map_err(db)?;
    piece_tap(conn, photo_id)
}

/// The photo's composition revision (0 without a composition row).
pub fn composition_rev(conn: &Connection, photo_id: i64) -> Result<i64> {
    Ok(conn
        .query_row(
            "SELECT revision FROM compositions WHERE photo_id=?1",
            [photo_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(db)?
        .unwrap_or(0))
}

/// TP3: the valid taps of a session's photos, by photo.
pub fn session_piece_taps(
    conn: &Connection,
    session_id: i64,
) -> Result<std::collections::HashMap<i64, (f64, f64)>> {
    let mut stmt = conn
        .prepare(
            "SELECT t.photo_id,t.x,t.y FROM illustration_taps t \
             JOIN photos p ON p.id=t.photo_id \
             LEFT JOIN compositions c ON c.photo_id=t.photo_id \
             WHERE p.session_id=?1 AND COALESCE(c.revision,0)=t.composition_rev",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([session_id], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))
        .map_err(db)?;
    rows.collect::<rusqlite::Result<_>>().map_err(db)
}

// ---- UCm (§4.4): the owner's shot choice per (session, view) ---------------------------------

/// SC.1: stores the view's chosen photo, replacing any earlier choice.
pub fn shot_choice_set(
    conn: &Connection,
    session_id: i64,
    view_id: i64,
    photo_id: i64,
    at: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO illustration_shot_choices(session_id,view_id,photo_id,chosen_at) \
         VALUES(?1,?2,?3,?4) ON CONFLICT(session_id,view_id) \
         DO UPDATE SET photo_id=excluded.photo_id, chosen_at=excluded.chosen_at",
        params![session_id, view_id, photo_id, at],
    )
    .map_err(db)?;
    Ok(())
}

/// SC.3, SC.4: drops the view's choice; whether there was one.
pub fn shot_choice_drop(conn: &Connection, session_id: i64, view_id: i64) -> Result<bool> {
    let n = conn
        .execute(
            "DELETE FROM illustration_shot_choices WHERE session_id=?1 AND view_id=?2",
            params![session_id, view_id],
        )
        .map_err(db)?;
    Ok(n > 0)
}

/// The session's stored choices, view → photo (whether in force or not, SC.2).
pub fn shot_choices(
    conn: &Connection,
    session_id: i64,
) -> Result<std::collections::HashMap<i64, i64>> {
    let mut stmt = conn
        .prepare("SELECT view_id,photo_id FROM illustration_shot_choices WHERE session_id=?1")
        .map_err(db)?;
    let rows = stmt
        .query_map([session_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db)?;
    rows.collect::<rusqlite::Result<_>>().map_err(db)
}

/// SC.2: a photo's session and class (`None` for an unknown photo).
pub(crate) fn photo_session_class(
    conn: &Connection,
    photo_id: i64,
) -> Result<Option<(i64, String)>> {
    conn.query_row(
        "SELECT session_id,classification FROM photos WHERE id=?1",
        [photo_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
    .map_err(db)
}
