//! `psm_research::schema::ensure`: the engine's tables in the app database file, created by an
//! idempotent step outside the numbered migration list (`master_plan_research.md` §6.4). Run by
//! whoever opens the store for research.
//!
//! The cost ledger `research_call_costs` (corrections master plan §5 SP1 v2) is backfilled once,
//! inside the ensure that creates its shape: the table absent, or in CR1's shape (no `source`
//! column), which is rebuilt in the same transaction. A later ensure changes nothing.

use std::collections::HashMap;

use psm_core::Result;
use psm_infra::sqlite::store::SqliteStore;
use rusqlite::{Connection, OptionalExtension, params};

use crate::{domain::RunTrigger, spending::Source, store::db};

pub fn ensure(store: &SqliteStore) -> Result<()> {
    store.research_transaction(|tx| {
        let conn = tx.conn();
        let exists = table_exists(conn, "research_call_costs")?;
        let current = exists && has_column(conn, "research_call_costs", "source")?;
        if exists && !current {
            conn.execute_batch("ALTER TABLE research_call_costs RENAME TO research_call_costs_v1")
                .map_err(db)?;
        }
        crate::store::create_tables(conn)?;
        if !current {
            backfill(conn, exists)?;
            if exists {
                conn.execute_batch("DROP TABLE research_call_costs_v1")
                    .map_err(db)?;
            }
        }
        Ok(())
    })
}

fn table_exists(conn: &Connection, name: &str) -> Result<bool> {
    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
        [name],
        |_| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
    .map_err(db)
}

fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    conn.query_row(
        "SELECT 1 FROM pragma_table_info(?1) WHERE name=?2",
        params![table, column],
        |_| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
    .map_err(db)
}

/// A run as the backfill needs it.
struct Run {
    session_id: i64,
    source: Source,
    queued_at: i64,
    started_at: Option<i64>,
    cost: i64,
}

fn rows<T>(
    conn: &Connection,
    sql: &str,
    map: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let mut stmt = conn.prepare(sql).map_err(db)?;
    stmt.query_map([], map)
        .map_err(db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db)
}

#[allow(clippy::too_many_arguments)]
fn insert(
    conn: &Connection,
    call_id: Option<i64>,
    run_id: Option<i64>,
    session_id: Option<i64>,
    source: Source,
    stage: Option<&str>,
    started_at: i64,
    cost: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO research_call_costs\
         (call_id,run_id,session_id,source,stage,started_at,cost_micro_usd) \
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            call_id,
            run_id,
            session_id,
            source.as_str(),
            stage,
            started_at,
            cost
        ],
    )
    .map_err(db)?;
    Ok(())
}

/// SP1 v2's backfill: (1) each CR1 row copied, its run kept only while that run exists and is not
/// newer than the row (else an orphan: source Research, no run, no session); (2) each call with
/// no row gets one as SP2 v2 writes it; (3) each run's cost above the sum of its rows becomes one
/// stage-less row (v1's "earlier runs").
fn backfill(conn: &Connection, from_v1: bool) -> Result<()> {
    let runs: HashMap<i64, Run> = rows(
        conn,
        "SELECT id,session_id,trigger,queued_at,started_at,cost_micro_usd FROM research_runs",
        |r| {
            let trigger: String = r.get(2)?;
            Ok((
                r.get::<_, i64>(0)?,
                Run {
                    session_id: r.get(1)?,
                    source: RunTrigger::parse(&trigger).map_or(Source::Research, Source::of),
                    queued_at: r.get(3)?,
                    started_at: r.get(4)?,
                    cost: r.get(5)?,
                },
            ))
        },
    )?
    .into_iter()
    .collect();
    // (run_id, started_at) of every call record.
    let calls: HashMap<i64, (i64, i64)> = rows(
        conn,
        "SELECT id,run_id,started_at FROM research_calls",
        |r| Ok((r.get::<_, i64>(0)?, (r.get(1)?, r.get(2)?))),
    )?
    .into_iter()
    .collect();
    if from_v1 {
        let old: Vec<(i64, i64, String, i64, i64)> = rows(
            conn,
            "SELECT call_id,run_id,stage,started_at,cost_micro_usd FROM research_call_costs_v1 \
             ORDER BY call_id",
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        for (call_id, run_id, stage, started_at, cost) in old {
            let run = runs.get(&run_id).filter(|run| started_at >= run.queued_at);
            // The same call: the record with that id, of that run, started at the same instant.
            let call = run
                .and_then(|_| calls.get(&call_id))
                .filter(|(of_run, at)| *of_run == run_id && *at == started_at)
                .map(|_| call_id);
            match run {
                Some(run) => insert(
                    conn,
                    call,
                    Some(run_id),
                    Some(run.session_id),
                    run.source,
                    Some(&stage),
                    started_at,
                    cost,
                )?,
                None => insert(
                    conn,
                    None,
                    None,
                    None,
                    Source::Research,
                    Some(&stage),
                    started_at,
                    cost,
                )?,
            }
        }
    }
    let mut missing: Vec<i64> = rows(
        conn,
        "SELECT c.id FROM research_calls c WHERE NOT EXISTS \
         (SELECT 1 FROM research_call_costs l WHERE l.call_id=c.id)",
        |r| r.get(0),
    )?;
    missing.sort_unstable();
    for call_id in missing {
        crate::store::record_call_cost(conn, call_id)?;
    }
    let recorded: HashMap<i64, i64> = rows(
        conn,
        "SELECT run_id, SUM(cost_micro_usd) FROM research_call_costs \
         WHERE run_id IS NOT NULL GROUP BY run_id",
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
    )?
    .into_iter()
    .collect();
    let mut ids: Vec<&i64> = runs.keys().collect();
    ids.sort_unstable();
    for id in ids {
        let run = &runs[id];
        let remainder = run.cost - recorded.get(id).copied().unwrap_or(0);
        if remainder > 0 {
            insert(
                conn,
                None,
                Some(*id),
                Some(run.session_id),
                run.source,
                None,
                run.started_at.unwrap_or(run.queued_at),
                remainder,
            )?;
        }
    }
    Ok(())
}
