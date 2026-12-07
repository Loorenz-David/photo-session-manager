use crate::harness::Harness;
use chrono::{Datelike, Local, TimeZone};
use psm_research::{
    api::ResearchApi,
    domain::{RunState, Stage},
    fakes::{self, ModelScript},
    gateway::CallRequest,
    ports::ModelRequest,
    schema,
    spending::{Source, SpendingReport},
    store,
};
use serde_json::json;

fn model(stage: Stage, unit: &str) -> CallRequest {
    CallRequest::Model(ModelRequest {
        stage,
        unit_key: unit.into(),
        model: "m1".into(),
        effort: "low".into(),
        language: "English".into(),
        instructions: "look".into(),
        input: json!({}),
        images: vec![],
        listing_images: vec![],
        drawings: Vec::new(),
    })
}
fn ledger(h: &Harness) -> Vec<(Option<i64>, i64, String, i64, i64)> {
    h.query(|conn| { let mut stmt = conn.prepare("SELECT call_id,run_id,stage,started_at,cost_micro_usd FROM research_call_costs ORDER BY call_id").unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap() })
}
fn scripted_call(h: &Harness, run: i64, stage: Stage, unit: &str, cost: i64) {
    h.model.script(
        stage,
        unit,
        ModelScript {
            output: json!({}),
            usage: Some(vec![("input_token".into(), cost)]),
            response: None,
        },
    );
    h.gateway()
        .call(run, stage, unit, model(stage, unit))
        .unwrap();
}
#[test]
fn cr1_c6a_each_gateway_call_keeps_a_matching_ledger_row() {
    let h = Harness::new();
    let run = h.running_run(&h.config());
    h.query(|conn| {
        conn.execute(
            "UPDATE research_runs SET trigger='arranged' WHERE id=?1",
            [run],
        )
        .unwrap()
    });
    scripted_call(&h, run, Stage::Observe, "observe", 1_200);
    scripted_call(&h, run, Stage::Decide, "decide", 800);
    let calls = h.calls(run);
    let rows = ledger(&h);
    assert_eq!(
        rows,
        calls
            .iter()
            .map(|call| (
                Some(call.id),
                call.run_id,
                call.stage.clone(),
                call.started_at,
                call.cost_micro_usd
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(rows.len(), 2);
    assert_eq!(h.run_row(run).cost_micro_usd, 2_000);
}
#[test]
fn cr1_c6b_timeout_uses_the_fallback_in_the_ledger() {
    let h = Harness::new();
    let run = h.running_run(&h.config());
    h.model.fault(fakes::transient("timed out"));
    h.gateway()
        .call(
            run,
            Stage::Observe,
            "timeout",
            model(Stage::Observe, "timeout"),
        )
        .unwrap();
    let calls = h.calls(run);
    let rows = ledger(&h);
    assert_eq!(rows[0].4, calls[0].cost_micro_usd);
    assert_eq!(rows[0].4, 1_000);
}
#[test]
fn cr1_c6c_retention_keeps_the_ledger_and_total() {
    let h = Harness::new();
    let run = h.running_run(&h.config());
    scripted_call(&h, run, Stage::Observe, "observe", 1_200);
    scripted_call(&h, run, Stage::Decide, "decide", 800);
    h.service.purge_expired(h.now() + 40 * 86_400_000).unwrap();
    assert!(h.calls(run).is_empty());
    assert_eq!(ledger(&h).len(), 2);
    assert_eq!(h.service.spending().unwrap().total.total_micro_usd, 2_000);
}
#[test]
fn cr1_c6d_ensure_backfills_once() {
    let h = Harness::new();
    let run = h.running_run(&h.config());
    for n in 0..3 {
        scripted_call(&h, run, Stage::Observe, &format!("u{n}"), 100);
    }
    h.query(|conn| {
        conn.execute_batch("DROP TABLE research_call_costs")
            .unwrap()
    });
    schema::ensure(h.store()).unwrap();
    schema::ensure(h.store()).unwrap();
    let calls = h.calls(run);
    let rows = ledger(&h);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows,
        calls
            .iter()
            .map(|call| (
                Some(call.id),
                call.run_id,
                call.stage.clone(),
                call.started_at,
                call.cost_micro_usd
            ))
            .collect::<Vec<_>>()
    );
}

#[test]
fn cr1_c9a_status_reports_the_latest_runs_cost() {
    let h = Harness::new();
    let run = h.insert_run(RunState::Finished, None, None);
    h.set_run_cost(run, 120_000);
    let status = h.service.status(h.session_id).unwrap();
    assert_eq!(status.run.unwrap().cost_micro_usd, 120_000);
}

fn insert_cost(h: &Harness, trigger: &str, stage: &str, at: i64, cost: i64) -> i64 {
    let run = h.insert_run(RunState::Finished, None, None);
    h.query(|conn| {
        conn.execute("UPDATE research_runs SET trigger=?1,started_at=?2,cost_micro_usd=?3 WHERE id=?4", rusqlite::params![trigger, at, cost, run]).unwrap();
        conn.execute("INSERT INTO research_calls(run_id,stage,unit_key,attempt,provider,model,effort,state,request,cost_micro_usd,started_at) VALUES (?1,?2,'u',1,'fake','m','low','answered','{}',?3,?4)", rusqlite::params![run,stage,cost,at]).unwrap();
        store::record_call_cost(conn, conn.last_insert_rowid()).unwrap();
    });
    run
}
fn sample() -> (Harness, SpendingReport) {
    let h = Harness::new();
    let now = h.now();
    let date = Local.timestamp_millis_opt(now).single().unwrap();
    let month = Local
        .with_ymd_and_hms(date.year(), date.month(), 1, 12, 0, 0)
        .single()
        .unwrap()
        .timestamp_millis();
    let last_month = month - 86_400_000;
    insert_cost(&h, "arranged", "observe", now, 600);
    insert_cost(&h, "arranged", "decide", now, 400);
    insert_cost(&h, "write", "write", now, 300);
    insert_cost(&h, "browse", "read", now, 200);
    insert_cost(&h, "look", "condition", month, 400);
    insert_cost(&h, "arranged", "observe", last_month, 5_000);
    let report = h.service.spending().unwrap();
    (h, report)
}
#[test]
fn cr1_c7a_spending_periods_match_the_local_day_cap_source() {
    let (h, report) = sample();
    assert_eq!(
        (
            report.today.total_micro_usd,
            report.month.total_micro_usd,
            report.total.total_micro_usd
        ),
        (1_500, 1_900, 6_900)
    );
    let today = h
        .query(|conn| store::ledger_costs(conn).unwrap())
        .into_iter()
        .filter(|(at, _)| {
            Local
                .timestamp_millis_opt(*at)
                .single()
                .unwrap()
                .date_naive()
                == Local
                    .timestamp_millis_opt(h.now())
                    .single()
                    .unwrap()
                    .date_naive()
        })
        .map(|(_, cost)| cost)
        .sum::<i64>();
    assert_eq!(report.today.total_micro_usd, today);
}
#[test]
fn cr1_c7b_sources_follow_the_run_trigger() {
    let (_, report) = sample();
    assert_eq!(
        report
            .today
            .by_source
            .iter()
            .map(|row| (row.source, row.micro_usd))
            .collect::<Vec<_>>(),
        vec![
            (Source::Research, 1_000),
            (Source::Writer, 300),
            (Source::SearchWindow, 200)
        ]
    );
    assert_eq!(
        report
            .month
            .by_source
            .iter()
            .map(|row| row.micro_usd)
            .collect::<Vec<_>>(),
        vec![1_400, 300, 200]
    );
    assert_eq!(
        report
            .total
            .by_source
            .iter()
            .map(|row| row.micro_usd)
            .collect::<Vec<_>>(),
        vec![6_400, 300, 200]
    );
}
#[test]
fn cr1_c7c_stages_follow_the_stage_order() {
    let (_, report) = sample();
    assert_eq!(
        report
            .today
            .by_stage
            .iter()
            .map(|row| (row.stage, row.micro_usd))
            .collect::<Vec<_>>(),
        vec![
            (Stage::Observe, 600),
            (Stage::Read, 200),
            (Stage::Decide, 400),
            (Stage::Write, 300)
        ]
    );
}
#[test]
fn cr1_c7d_older_run_without_calls_counts_as_earlier_research() {
    let (h, baseline) = sample();
    let run = h.insert_run(RunState::Finished, None, None);
    let now = Local.timestamp_millis_opt(h.now()).single().unwrap();
    let earlier = Local
        .with_ymd_and_hms(now.year(), now.month(), 1, 12, 0, 0)
        .single()
        .unwrap()
        .timestamp_millis();
    h.query(|conn| conn.execute("UPDATE research_runs SET trigger='manual',started_at=?1,cost_micro_usd=7000 WHERE id=?2", rusqlite::params![earlier,run]).unwrap());
    // CR4 (SP1 v2): a run's cost without call rows becomes a ledger row at the backfill (here the
    // path of a database that never had the ledger).
    h.query(|conn| {
        conn.execute_batch("DROP TABLE research_call_costs")
            .unwrap()
    });
    schema::ensure(h.store()).unwrap();
    let report = h.service.spending().unwrap();
    assert_eq!(report.month.earlier_micro_usd, 7_000);
    assert_eq!(report.total.earlier_micro_usd, 7_000);
    assert_eq!(
        report.month.total_micro_usd,
        baseline.month.total_micro_usd + 7_000
    );
    assert_eq!(report.today, baseline.today);
    assert_eq!(report.month.by_stage, baseline.month.by_stage);
    assert_eq!(
        report.month.by_source[0].micro_usd,
        baseline.month.by_source[0].micro_usd + 7_000
    );
}
