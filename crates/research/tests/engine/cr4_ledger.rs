//! CR4·U2 (corrections master plan §5 SP1 v2, SP2 v2, SP2A v2; changelog A35 follow-up (11)):
//! the cost ledger carries its own source and session, is detached (never deleted) when its call
//! goes, and is backfilled once from CR1's shape, run remainders included.

use psm_research::{
    api::ResearchApi,
    domain::{RunState, Stage},
    fakes::ModelScript,
    gateway::CallRequest,
    ports::ModelRequest,
    schema,
};
use serde_json::json;

use crate::harness::Harness;

/// A ledger row: (call_id, run_id, session_id, deleted_session, source, stage, started_at, cost).
type Row = (
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    String,
    Option<String>,
    i64,
    i64,
);

fn ledger(h: &Harness) -> Vec<Row> {
    h.query(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT call_id,run_id,session_id,deleted_session,source,stage,started_at,\
                 cost_micro_usd FROM research_call_costs ORDER BY id",
            )
            .unwrap();
        stmt.query_map([], |r| {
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
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
    })
}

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

/// One gateway call of `run` whose cost is `cost` micro-USD (one input token = one micro-USD).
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

/// A running run of the harness session with `trigger`.
fn run_with(h: &Harness, trigger: &str) -> i64 {
    let run = h.running_run(&h.config());
    h.query(|conn| {
        conn.execute(
            "UPDATE research_runs SET trigger=?1 WHERE id=?2",
            rusqlite::params![trigger, run],
        )
        .unwrap()
    });
    run
}

fn finish(h: &Harness, run: i64) {
    h.query(|conn| {
        conn.execute(
            "UPDATE research_runs SET state='finished' WHERE id=?1",
            [run],
        )
        .unwrap()
    });
}

#[test]
fn cr4_c5a_each_ledger_row_carries_its_source_and_session() {
    let h = Harness::new();
    let mut expected: Vec<Row> = Vec::new();
    for (trigger, stage, cost, source) in [
        ("arranged", Stage::Observe, 600, "research"),
        ("write", Stage::Write, 300, "writer"),
        ("browse", Stage::Read, 200, "search_window"),
    ] {
        let run = run_with(&h, trigger);
        scripted_call(&h, run, stage, "u", cost);
        finish(&h, run);
        let calls = h.calls(run);
        assert_eq!(calls.len(), 1);
        let call = &calls[0];
        assert_eq!(call.cost_micro_usd, cost);
        expected.push((
            Some(call.id),
            Some(run),
            Some(h.session_id),
            None,
            source.to_owned(),
            Some(stage.as_str().to_owned()),
            call.started_at,
            cost,
        ));
    }
    assert_eq!(ledger(&h), expected);
}

#[test]
fn cr4_c5b_retention_detaches_the_row_and_a_reused_call_id_keeps_its_own() {
    let h = Harness::new();
    let run = run_with(&h, "arranged");
    scripted_call(&h, run, Stage::Observe, "a", 400);
    let a = h.calls(run).last().unwrap().clone();
    h.service.purge_expired(h.now() + 40 * 86_400_000).unwrap();
    assert!(h.calls(run).is_empty());
    scripted_call(&h, run, Stage::Observe, "b", 90);
    let b = h.calls(run).last().unwrap().clone();
    assert_eq!(
        b.id, a.id,
        "SQLite hands the expired call's id to the next call"
    );
    assert_eq!(
        ledger(&h),
        vec![
            (
                None,
                Some(run),
                Some(h.session_id),
                None,
                "research".to_owned(),
                Some("observe".to_owned()),
                a.started_at,
                400
            ),
            (
                Some(b.id),
                Some(run),
                Some(h.session_id),
                None,
                "research".to_owned(),
                Some("observe".to_owned()),
                b.started_at,
                90
            ),
        ]
    );
    assert_eq!(h.service.spending().unwrap().total.total_micro_usd, 490);
}

/// C6: a database whose ledger is in CR1's shape, after one `schema::ensure`.
struct Old {
    h: Harness,
    r1: i64,
    c1: i64,
    r2: i64,
    r3: i64,
    now: i64,
    t2: i64,
    q3: i64,
}

fn old_shape() -> Old {
    let h = Harness::new();
    let now = h.now();
    let t2 = now + 1_000;
    let q3 = now + 2_000;
    let r1 = h.insert_run(RunState::Finished, None, None);
    let r2 = h.insert_run(RunState::Finished, None, None);
    let r3 = h.insert_run(RunState::Finished, None, None);
    let c1 = h.query(|conn| {
        conn.execute(
            "UPDATE research_runs SET trigger='write',started_at=?1,cost_micro_usd=700 WHERE id=?2",
            rusqlite::params![now, r1],
        )
        .unwrap();
        conn.execute(
            "UPDATE research_runs SET trigger='arranged',started_at=?1,cost_micro_usd=1000 \
             WHERE id=?2",
            rusqlite::params![t2, r2],
        )
        .unwrap();
        conn.execute(
            "UPDATE research_runs SET trigger='look',started_at=NULL,queued_at=?1,\
             cost_micro_usd=300 WHERE id=?2",
            rusqlite::params![q3, r3],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO research_calls(run_id,stage,unit_key,attempt,provider,model,effort,state,\
             request,cost_micro_usd,started_at) VALUES (?1,'write','u',1,'fake','m','low',\
             'answered','{}',700,?2)",
            rusqlite::params![r1, now],
        )
        .unwrap();
        let c1 = conn.last_insert_rowid();
        conn.execute_batch(
            "DROP TABLE research_call_costs;
             CREATE TABLE research_call_costs (call_id INTEGER PRIMARY KEY, run_id INTEGER NOT \
             NULL, stage TEXT NOT NULL, started_at INTEGER NOT NULL, cost_micro_usd INTEGER NOT \
             NULL);",
        )
        .unwrap();
        let insert = |call: i64, run: i64, stage: &str, at: i64, cost: i64| {
            conn.execute(
                "INSERT INTO research_call_costs VALUES (?1,?2,?3,?4,?5)",
                rusqlite::params![call, run, stage, at, cost],
            )
            .unwrap();
        };
        // P: c1 of R1. O: a call of a run that no longer exists. R2's one row (its call expired).
        // Q: names R1 but is older than R1 (R1 reused the id of a deleted run).
        insert(c1, r1, "write", now, 700);
        insert(9_001, 9_999, "read", now, 250);
        insert(9_002, r2, "observe", t2, 600);
        insert(9_003, r1, "observe", now - 1, 40);
        c1
    });
    schema::ensure(h.store()).unwrap();
    Old {
        h,
        r1,
        c1,
        r2,
        r3,
        now,
        t2,
        q3,
    }
}

fn row(
    call: Option<i64>,
    run: Option<i64>,
    session: Option<i64>,
    source: &str,
    stage: Option<&str>,
    at: i64,
    cost: i64,
) -> Row {
    (
        call,
        run,
        session,
        None,
        source.to_owned(),
        stage.map(str::to_owned),
        at,
        cost,
    )
}

#[test]
fn cr4_c6a_copied_rows_keep_live_runs_and_orphans_lose_them() {
    let o = old_shape();
    let rows = ledger(&o.h);
    let s = Some(o.h.session_id);
    assert_eq!(
        rows[0],
        row(
            Some(o.c1),
            Some(o.r1),
            s,
            "writer",
            Some("write"),
            o.now,
            700
        )
    );
    assert_eq!(
        rows[1],
        row(None, None, None, "research", Some("read"), o.now, 250)
    );
    assert_eq!(
        rows[3],
        row(None, None, None, "research", Some("observe"), o.now - 1, 40)
    );
}

#[test]
fn cr4_c6b_run_remainders_become_ledger_rows() {
    let o = old_shape();
    let rows = ledger(&o.h);
    let s = Some(o.h.session_id);
    assert_eq!(rows.len(), 6);
    assert_eq!(
        rows[2],
        row(None, Some(o.r2), s, "research", Some("observe"), o.t2, 600)
    );
    assert_eq!(
        rows[4],
        row(None, Some(o.r2), s, "research", None, o.t2, 400)
    );
    assert_eq!(
        rows[5],
        row(None, Some(o.r3), s, "research", None, o.q3, 300)
    );
    for (run, cost) in [(o.r1, 700), (o.r2, 1_000), (o.r3, 300)] {
        assert_eq!(o.h.run_row(run).cost_micro_usd, cost);
        let sum: i64 = rows.iter().filter(|r| r.1 == Some(run)).map(|r| r.7).sum();
        assert_eq!(sum, cost, "run {run}");
    }
}

#[test]
fn cr4_c6c_a_second_ensure_changes_nothing() {
    let o = old_shape();
    let first = ledger(&o.h);
    schema::ensure(o.h.store()).unwrap();
    let ids = |h: &Harness| -> Vec<i64> {
        h.query(|conn| {
            let mut stmt = conn
                .prepare("SELECT id FROM research_call_costs ORDER BY id")
                .unwrap();
            stmt.query_map([], |r| r.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        })
    };
    let before = ids(&o.h);
    schema::ensure(o.h.store()).unwrap();
    assert_eq!(ledger(&o.h), first);
    assert_eq!(ids(&o.h), before);
}
