//! Durable AI cost totals (corrections master plan §5 SP v2). Call rows can expire and sessions
//! can be deleted while this report keeps every paid cost: it reads the ledger alone.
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
/// One entry of the costliest sessions (SP5 v2): a live session (`session_id` set), or a deleted
/// one (`session_id` `None`, `name` and `sku` `""`; A35 (11) "Deleted session").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSpend {
    pub session_id: Option<i64>,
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
/// One `research_call_costs` row (SP1 v2). `call_id`, `run_id`, `session_id` name a row only
/// while it exists; `deleted_session` is the number given when its session was deleted; `stage`
/// `None` is an earlier run's remainder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerCall {
    pub call_id: Option<i64>,
    pub run_id: Option<i64>,
    pub session_id: Option<i64>,
    pub deleted_session: Option<i64>,
    pub source: Source,
    pub stage: Option<Stage>,
    pub started_at: i64,
    pub cost_micro_usd: i64,
}

impl Source {
    /// SP3: the source of a run's cost, by its trigger (the one mapping).
    pub fn of(trigger: RunTrigger) -> Self {
        match trigger {
            RunTrigger::Write => Source::Writer,
            RunTrigger::Browse => Source::SearchWindow,
            _ => Source::Research,
        }
    }

    /// The stored text (the serialisation): `research`, `writer`, `search_window`.
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Research => "research",
            Source::Writer => "writer",
            Source::SearchWindow => "search_window",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Source::Research, Source::Writer, Source::SearchWindow]
            .into_iter()
            .find(|s| s.as_str() == text)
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

/// SP4 v2 / SP5 v2: every ledger row (detached included) in its local calendar periods, by source
/// and stage (a row without a stage counts as earlier runs); the five costliest session entries,
/// live (a `sessions` row) and deleted (one per deletion number).
pub fn report(
    calls: &[LedgerCall],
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
    let mut live = HashMap::<i64, i64>::new();
    let mut deleted = HashMap::<i64, i64>::new();
    for call in calls {
        let at = tz
            .timestamp_millis_opt(call.started_at)
            .single()
            .expect("valid cost instant")
            .date_naive();
        let cost = call.cost_micro_usd;
        add(&mut result.total, call.source, call.stage, cost);
        if at.year() == today.year() && at.month() == today.month() {
            add(&mut result.month, call.source, call.stage, cost);
        }
        if at == today {
            add(&mut result.today, call.source, call.stage, cost);
        }
        if let Some(session) = call.session_id {
            *live.entry(session).or_default() += cost;
        } else if let Some(number) = call.deleted_session {
            *deleted.entry(number).or_default() += cost;
        }
    }
    for period in [&mut result.today, &mut result.month, &mut result.total] {
        order(period);
    }
    // (total, deleted?, id or deletion number, entry): greater first; ties live by id, then
    // deleted by deletion number.
    let mut entries: Vec<(i64, bool, i64, SessionSpend)> = sessions
        .iter()
        .filter_map(|(id, name, sku)| {
            let cost = live.get(id).copied().unwrap_or(0);
            (cost > 0).then(|| {
                (
                    cost,
                    false,
                    *id,
                    SessionSpend {
                        session_id: Some(*id),
                        name: name.clone(),
                        sku: sku.clone(),
                        micro_usd: cost,
                    },
                )
            })
        })
        .chain(
            deleted
                .iter()
                .filter(|(_, cost)| **cost > 0)
                .map(|(number, cost)| {
                    (
                        *cost,
                        true,
                        *number,
                        SessionSpend {
                            session_id: None,
                            name: String::new(),
                            sku: String::new(),
                            micro_usd: *cost,
                        },
                    )
                }),
        )
        .collect();
    entries.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    result.sessions = entries.into_iter().take(5).map(|e| e.3).collect();
    result
}

/// Consistent reads from the app database for the pure report: every ledger row and the
/// sessions `(id, name, sku)` (name = item type, else title, else SKU).
pub type SpendingInputs = (Vec<LedgerCall>, Vec<(i64, String, String)>);

/// Every ledger row (SP1 v2), oldest id first.
pub fn ledger(conn: &Connection) -> Result<Vec<LedgerCall>> {
    let mut stmt = conn
        .prepare(
            "SELECT call_id,run_id,session_id,deleted_session,source,stage,started_at,\
             cost_micro_usd FROM research_call_costs ORDER BY id",
        )
        .map_err(crate::store::db)?;
    type Raw = (
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        String,
        Option<String>,
        i64,
        i64,
    );
    let raw: Vec<Raw> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
            ))
        })
        .map_err(crate::store::db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(crate::store::db)?;
    raw.into_iter()
        .map(
            |(call_id, run_id, session_id, deleted_session, source, stage, started_at, cost)| {
                Ok(LedgerCall {
                    call_id,
                    run_id,
                    session_id,
                    deleted_session,
                    source: Source::parse(&source).ok_or_else(|| {
                        Error::InvalidData(format!("unknown cost source {source}"))
                    })?,
                    stage: stage
                        .map(|stage| {
                            Stage::parse(&stage).ok_or_else(|| {
                                Error::InvalidData(format!("unknown research stage {stage}"))
                            })
                        })
                        .transpose()?,
                    started_at,
                    cost_micro_usd: cost,
                })
            },
        )
        .collect()
}

pub fn read(conn: &Connection) -> Result<SpendingInputs> {
    let calls = ledger(conn)?;
    let mut stmt = conn.prepare("SELECT s.id, CASE WHEN i.item_type<>'' THEN i.item_type WHEN i.title<>'' THEN i.title ELSE i.sku END, i.sku FROM sessions s JOIN items i ON i.id=s.item_id").map_err(crate::store::db)?;
    let sessions = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(crate::store::db)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(crate::store::db)?;
    Ok((calls, sessions))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};

    /// A ledger row of a live session (`session`), a deleted one (`deleted`), or neither.
    fn row(
        session: Option<i64>,
        deleted: Option<i64>,
        source: Source,
        stage: Option<Stage>,
        at: i64,
        cost: i64,
    ) -> LedgerCall {
        LedgerCall {
            call_id: None,
            run_id: None,
            session_id: session,
            deleted_session: deleted,
            source,
            stage,
            started_at: at,
            cost_micro_usd: cost,
        }
    }

    fn live(session: i64, at: i64, cost: i64) -> LedgerCall {
        row(
            Some(session),
            None,
            Source::Research,
            Some(Stage::Observe),
            at,
            cost,
        )
    }

    fn local_ms(date: chrono::NaiveDate, h: u32) -> i64 {
        Local
            .from_local_datetime(&date.and_hms_opt(h, 0, 0).unwrap())
            .earliest()
            .unwrap()
            .timestamp_millis()
    }

    fn sources(period: &Period) -> Vec<i64> {
        period.by_source.iter().map(|s| s.micro_usd).collect()
    }

    fn stages(period: &Period) -> Vec<(Stage, i64)> {
        period
            .by_stage
            .iter()
            .map(|s| (s.stage, s.micro_usd))
            .collect()
    }

    #[test]
    fn cr1_c7e_local_midnight_is_the_today_boundary() {
        let now = Local::now().date_naive();
        let midnight = local_ms(now, 0);
        let calls = [live(1, midnight - 1, 10), live(1, midnight, 10)];
        let result = report(&calls, &[], midnight + 1000, &Local);
        assert_eq!(result.today.total_micro_usd, 10);
    }

    #[test]
    fn cr1_c7f_costliest_sessions_sort_ties_by_id_and_keep_five() {
        let now = Local::now().timestamp_millis();
        let totals = [9, 50, 50, 0, 30, 20, 10];
        let calls = totals
            .iter()
            .enumerate()
            .map(|(i, cost)| live(i as i64 + 1, now, *cost))
            .collect::<Vec<_>>();
        let sessions = (1..=7)
            .map(|id| (id, format!("Item {id}"), format!("S{id}")))
            .collect::<Vec<_>>();
        let result = report(&calls, &sessions, now, &Local);
        assert_eq!(
            result
                .sessions
                .iter()
                .map(|row| row.session_id)
                .collect::<Vec<_>>(),
            [Some(2), Some(3), Some(5), Some(6), Some(7)]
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

    #[test]
    fn cr4_c7a_the_report_reads_live_deleted_and_orphan_rows_alike() {
        let today = Local::now().date_naive();
        let now = local_ms(today, 12);
        let noon = now;
        // Before this month: the last day of the previous month.
        let first = today.with_day(1).unwrap();
        let before = local_ms(first.pred_opt().unwrap(), 12);
        let calls = [
            row(
                Some(5),
                None,
                Source::Research,
                Some(Stage::Observe),
                noon,
                600,
            ),
            row(Some(5), None, Source::Writer, Some(Stage::Write), noon, 300),
            row(
                None,
                Some(1),
                Source::SearchWindow,
                Some(Stage::Read),
                noon,
                200,
            ),
            row(
                None,
                Some(2),
                Source::Research,
                Some(Stage::Decide),
                before,
                1_000,
            ),
            row(
                None,
                None,
                Source::Research,
                Some(Stage::Condition),
                noon,
                100,
            ),
            row(Some(5), None, Source::Research, None, before, 50),
        ];
        let sessions = [(5, "Chair".to_owned(), "C-1".to_owned())];
        let result = report(&calls, &sessions, now, &Local);
        for period in [&result.today, &result.month] {
            assert_eq!(period.total_micro_usd, 1_200);
            assert_eq!(sources(period), [700, 300, 200]);
            assert_eq!(
                stages(period),
                [
                    (Stage::Observe, 600),
                    (Stage::Read, 200),
                    (Stage::Condition, 100),
                    (Stage::Write, 300)
                ]
            );
            assert_eq!(period.earlier_micro_usd, 0);
        }
        assert_eq!(result.total.total_micro_usd, 2_250);
        assert_eq!(sources(&result.total), [1_750, 300, 200]);
        assert_eq!(
            stages(&result.total),
            [
                (Stage::Observe, 600),
                (Stage::Read, 200),
                (Stage::Condition, 100),
                (Stage::Decide, 1_000),
                (Stage::Write, 300)
            ]
        );
        assert_eq!(result.total.earlier_micro_usd, 50);
        let entry = |id: Option<i64>, name: &str, sku: &str, cost: i64| SessionSpend {
            session_id: id,
            name: name.to_owned(),
            sku: sku.to_owned(),
            micro_usd: cost,
        };
        assert_eq!(
            result.sessions,
            vec![
                entry(None, "", "", 1_000),
                entry(Some(5), "Chair", "C-1", 950),
                entry(None, "", "", 200),
            ]
        );
    }

    #[test]
    fn cr4_c7b_costliest_entries_order_live_then_deleted_on_ties() {
        let now = Local::now().timestamp_millis();
        let deleted = |number: i64, cost: i64| {
            row(
                None,
                Some(number),
                Source::Research,
                Some(Stage::Observe),
                now,
                cost,
            )
        };
        let calls = [
            live(1, now, 500),
            live(3, now, 500),
            deleted(1, 500),
            live(4, now, 900),
            deleted(2, 100),
            live(6, now, 50),
        ];
        let sessions = [1, 3, 4, 6]
            .into_iter()
            .map(|id| (id, format!("Item {id}"), format!("S{id}")))
            .collect::<Vec<_>>();
        let result = report(&calls, &sessions, now, &Local);
        assert_eq!(
            result
                .sessions
                .iter()
                .map(|e| (e.session_id, e.micro_usd))
                .collect::<Vec<_>>(),
            [
                (Some(4), 900),
                (Some(1), 500),
                (Some(3), 500),
                (None, 500),
                (None, 100)
            ]
        );
    }
}
