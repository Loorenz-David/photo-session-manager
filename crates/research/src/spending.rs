//! Durable AI cost totals. Call rows can expire while this report remains available.
use std::collections::HashMap;

use chrono::{Datelike, TimeZone};
use psm_core::{Error, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::domain::{RunTrigger, Stage};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Research,
    Writer,
    SearchWindow,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpend {
    pub source: Source,
    pub micro_usd: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageSpend {
    pub stage: Stage,
    pub micro_usd: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    pub total_micro_usd: i64,
    pub by_source: [SourceSpend; 3],
    pub by_stage: Vec<StageSpend>,
    pub earlier_micro_usd: i64,
}
impl Default for Period {
    fn default() -> Self {
        Self {
            total_micro_usd: 0,
            by_source: [
                SourceSpend {
                    source: Source::Research,
                    micro_usd: 0,
                },
                SourceSpend {
                    source: Source::Writer,
                    micro_usd: 0,
                },
                SourceSpend {
                    source: Source::SearchWindow,
                    micro_usd: 0,
                },
            ],
            by_stage: Vec::new(),
            earlier_micro_usd: 0,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSpend {
    pub session_id: i64,
    pub name: String,
    pub sku: String,
    pub micro_usd: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpendingReport {
    pub today: Period,
    pub month: Period,
    pub total: Period,
    pub sessions: Vec<SessionSpend>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerCall {
    pub call_id: i64,
    pub run_id: i64,
    pub stage: Stage,
    pub started_at: i64,
    pub cost_micro_usd: i64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunCost {
    pub id: i64,
    pub session_id: i64,
    pub trigger: RunTrigger,
    pub started_at: Option<i64>,
    pub queued_at: i64,
    pub cost_micro_usd: i64,
}

fn source(trigger: RunTrigger) -> Source {
    match trigger {
        RunTrigger::Write => Source::Writer,
        RunTrigger::Browse => Source::SearchWindow,
        _ => Source::Research,
    }
}
fn source_index(source: Source) -> usize {
    match source {
        Source::Research => 0,
        Source::Writer => 1,
        Source::SearchWindow => 2,
    }
}
fn add(period: &mut Period, source: Source, stage: Option<Stage>, cost: i64) {
    period.total_micro_usd += cost;
    period.by_source[source_index(source)].micro_usd += cost;
    if let Some(stage) = stage {
        if let Some(row) = period.by_stage.iter_mut().find(|row| row.stage == stage) {
            row.micro_usd += cost;
        } else {
            period.by_stage.push(StageSpend {
                stage,
                micro_usd: cost,
            });
        }
    } else {
        period.earlier_micro_usd += cost;
    }
}
fn order(period: &mut Period) {
    period.by_stage.retain(|row| row.micro_usd != 0);
    period.by_stage.sort_by_key(|row| row.stage);
}

/// SP4–SP5: local calendar periods, source and stage totals, retained runs without calls.
pub fn report(
    calls: &[LedgerCall],
    runs: &[RunCost],
    sessions: &[(i64, String, String)],
    now_ms: i64,
    tz: &impl TimeZone,
) -> SpendingReport {
    let now = tz
        .timestamp_millis_opt(now_ms)
        .single()
        .expect("valid current instant");
    let today = now.date_naive();
    let mut result = SpendingReport {
        today: Period::default(),
        month: Period::default(),
        total: Period::default(),
        sessions: Vec::new(),
    };
    let by_run: HashMap<i64, &RunCost> = runs.iter().map(|run| (run.id, run)).collect();
    let mut recorded = HashMap::<i64, i64>::new();
    let mut by_session = HashMap::<i64, i64>::new();
    let mut insert = |when: i64, source: Source, stage: Option<Stage>, cost: i64| {
        let at = tz
            .timestamp_millis_opt(when)
            .single()
            .expect("valid cost instant")
            .date_naive();
        add(&mut result.total, source, stage, cost);
        if at.year() == today.year() && at.month() == today.month() {
            add(&mut result.month, source, stage, cost);
        }
        if at == today {
            add(&mut result.today, source, stage, cost);
        }
    };
    for call in calls {
        let Some(run) = by_run.get(&call.run_id) else {
            continue;
        };
        let cost = call.cost_micro_usd;
        *recorded.entry(call.run_id).or_default() += cost;
        *by_session.entry(run.session_id).or_default() += cost;
        insert(call.started_at, source(run.trigger), Some(call.stage), cost);
    }
    for run in runs {
        let earlier = (run.cost_micro_usd - recorded.get(&run.id).copied().unwrap_or(0)).max(0);
        if earlier > 0 {
            *by_session.entry(run.session_id).or_default() += earlier;
            insert(
                run.started_at.unwrap_or(run.queued_at),
                source(run.trigger),
                None,
                earlier,
            );
        }
    }
    for period in [&mut result.today, &mut result.month, &mut result.total] {
        order(period);
    }
    result.sessions = sessions
        .iter()
        .filter_map(|(id, name, sku)| {
            let cost = by_session.get(id).copied().unwrap_or(0);
            (cost > 0).then(|| SessionSpend {
                session_id: *id,
                name: name.clone(),
                sku: sku.clone(),
                micro_usd: cost,
            })
        })
        .collect();
    result.sessions.sort_by(|a, b| {
        b.micro_usd
            .cmp(&a.micro_usd)
            .then(a.session_id.cmp(&b.session_id))
    });
    result.sessions.truncate(5);
    result
}

/// Consistent reads from the app database for the pure report.
pub type SpendingInputs = (Vec<LedgerCall>, Vec<RunCost>, Vec<(i64, String, String)>);

pub fn read(conn: &Connection) -> Result<SpendingInputs> {
    let mut stmt = conn.prepare("SELECT call_id,run_id,stage,started_at,cost_micro_usd FROM research_call_costs ORDER BY call_id").map_err(crate::store::db)?;
    let raw = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })
        .map_err(crate::store::db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(crate::store::db)?;
    let calls = raw
        .into_iter()
        .map(|(call_id, run_id, stage, started_at, cost_micro_usd)| {
            Ok(LedgerCall {
                call_id,
                run_id,
                stage: Stage::parse(&stage)
                    .ok_or_else(|| Error::InvalidData(format!("unknown research stage {stage}")))?,
                started_at,
                cost_micro_usd,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let runs = crate::store::all_runs(conn, None)?
        .into_iter()
        .map(|run| RunCost {
            id: run.id,
            session_id: run.session_id,
            trigger: run.trigger,
            started_at: run.started_at,
            queued_at: run.queued_at,
            cost_micro_usd: run.cost_micro_usd,
        })
        .collect();
    let mut stmt = conn.prepare("SELECT s.id, CASE WHEN i.item_type<>'' THEN i.item_type WHEN i.title<>'' THEN i.title ELSE i.sku END, i.sku FROM sessions s JOIN items i ON i.id=s.item_id").map_err(crate::store::db)?;
    let sessions = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(crate::store::db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(crate::store::db)?;
    Ok((calls, runs, sessions))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};
    fn run(id: i64, session_id: i64, at: i64, cost: i64) -> RunCost {
        RunCost {
            id,
            session_id,
            trigger: RunTrigger::Manual,
            started_at: Some(at),
            queued_at: at,
            cost_micro_usd: cost,
        }
    }
    fn call(id: i64, run_id: i64, at: i64, cost: i64) -> LedgerCall {
        LedgerCall {
            call_id: id,
            run_id,
            stage: Stage::Observe,
            started_at: at,
            cost_micro_usd: cost,
        }
    }
    #[test]
    fn cr1_c7e_local_midnight_is_the_today_boundary() {
        let now = Local::now().date_naive();
        let midnight = Local
            .from_local_datetime(&now.and_hms_opt(0, 0, 0).unwrap())
            .earliest()
            .unwrap()
            .timestamp_millis();
        let calls = [call(1, 1, midnight - 1, 10), call(2, 1, midnight, 10)];
        let result = report(
            &calls,
            &[run(1, 1, midnight, 20)],
            &[],
            midnight + 1000,
            &Local,
        );
        assert_eq!(result.today.total_micro_usd, 10);
    }
    #[test]
    fn cr1_c7f_costliest_sessions_sort_ties_by_id_and_keep_five() {
        let now = Local::now().timestamp_millis();
        let totals = [9, 50, 50, 0, 30, 20, 10];
        let runs = totals
            .iter()
            .enumerate()
            .map(|(i, cost)| run(i as i64 + 1, i as i64 + 1, now, *cost))
            .collect::<Vec<_>>();
        let calls = totals
            .iter()
            .enumerate()
            .map(|(i, cost)| call(i as i64 + 1, i as i64 + 1, now, *cost))
            .collect::<Vec<_>>();
        let sessions = (1..=7)
            .map(|id| (id, format!("Item {id}"), format!("S{id}")))
            .collect::<Vec<_>>();
        let result = report(&calls, &runs, &sessions, now, &Local);
        assert_eq!(
            result
                .sessions
                .iter()
                .map(|row| row.session_id)
                .collect::<Vec<_>>(),
            [2, 3, 5, 6, 7]
        );
        assert_eq!(
            result
                .sessions
                .iter()
                .map(|row| row.micro_usd)
                .collect::<Vec<_>>(),
            [50, 50, 30, 20, 10]
        );
    }
}
