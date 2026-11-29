//! CR4·U2 (rows CR4·C8(a)–(c), C9(a)–(b); corrections master plan §5 SP2A v2, SP4 v2, SP5 v2;
//! changelog A35 follow-up (11) "paid AI cost stays counted"): through the wired app, deleting a
//! session never lowers Settings → AI spending nor today's spend that the day limit checks; the
//! deleted session shows as an entry without a session, and ids SQLite hands out again never
//! adopt or overwrite its paid cost.

use std::fs;

use psm_core::{
    domain::photo::{Classification as C, NewPhoto, PhotoSource},
    mechanisms::hash::sha256_file,
    ports::{clock::Clock, store::Store},
};
use psm_integrations::session_delete;
use psm_research::{
    api::ResearchApi,
    domain::RunState,
    spending::{SessionSpend, Source, SpendingReport},
    store as rstore,
};
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg};

/// 2025-11-12 00:53 UTC. Every cost below is written at the clock's instant and read a few
/// seconds later, so all of it is "today" whatever the Mac's time zone.
const NOW_MS: i64 = 1_762_908_800_000;

fn app() -> TestApp {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(NOW_MS);
    a
}

fn research(a: &TestApp) -> &dyn ResearchApi {
    a.app.research.as_deref().unwrap()
}

/// A local item and its session; returns (session id, name shown, sku).
fn session(a: &TestApp, sku: &str, item_type: &str) -> (i64, String, String) {
    let (_, session) = a
        .items()
        .create_local(sku, "Lounge chair", item_type, None)
        .unwrap();
    (session.session.id, item_type.to_owned(), sku.to_owned())
}

/// A finished run of `session` with `trigger` and one answered call per `(stage, cost)`, each
/// recorded in the ledger as the gateway records it (SP2 v2). Returns (run id, call ids).
fn run_with_calls(
    a: &TestApp,
    session: i64,
    trigger: &str,
    calls: &[(&str, i64)],
) -> (i64, Vec<i64>) {
    let now = a.clock.now_ms();
    a.app
        .store
        .research_transaction(|tx| {
            let conn = tx.conn();
            let item: i64 = conn
                .query_row(
                    "SELECT item_id FROM sessions WHERE id=?1",
                    [session],
                    |r| r.get(0),
                )
                .unwrap();
            let total: i64 = calls.iter().map(|(_, cost)| cost).sum();
            conn.execute(
                "INSERT INTO research_runs(item_id,session_id,trigger,state,queued_at,started_at,\
                 finished_at,cost_micro_usd) VALUES (?1,?2,?3,'finished',?4,?4,?4,?5)",
                rusqlite::params![item, session, trigger, now, total],
            )
            .unwrap();
            let run = conn.last_insert_rowid();
            let mut ids = Vec::new();
            for (stage, cost) in calls {
                conn.execute(
                    "INSERT INTO research_calls(run_id,stage,unit_key,attempt,provider,model,effort,\
                     state,request,cost_micro_usd,started_at,finished_at) VALUES \
                     (?1,?2,'u',1,'fake-model','m1','low','answered','{}',?3,?4,?4)",
                    rusqlite::params![run, stage, cost, now],
                )
                .unwrap();
                let call = conn.last_insert_rowid();
                rstore::record_call_cost(conn, call)?;
                ids.push(call);
            }
            Ok((run, ids))
        })
        .unwrap()
}

fn report(a: &TestApp) -> SpendingReport {
    research(a).spending().unwrap()
}

fn entry(id: Option<i64>, name: &str, sku: &str, cost: i64) -> SessionSpend {
    SessionSpend {
        session_id: id,
        name: name.to_owned(),
        sku: sku.to_owned(),
        micro_usd: cost,
    }
}

/// C8(a)'s state: session K kept (one arranged run, 500) and session S, the newest, with an
/// arranged run (observe 1 200, decide 800), a write run (300) and a browse run (200).
struct Spent {
    a: TestApp,
    k: (i64, String, String),
    s: i64,
    s_runs: Vec<i64>,
    s_calls: Vec<i64>,
    before: SpendingReport,
    after: SpendingReport,
}

fn spent_then_deleted() -> Spent {
    let a = app();
    let k = session(&a, "K-1", "Lamp");
    run_with_calls(&a, k.0, "arranged", &[("observe", 500)]);
    let (s, s_name, s_sku) = session(&a, "S-1", "Chair");
    let mut s_runs = Vec::new();
    let mut s_calls = Vec::new();
    for (trigger, calls) in [
        ("arranged", &[("observe", 1_200), ("decide", 800)][..]),
        ("write", &[("write", 300)][..]),
        ("browse", &[("read", 200)][..]),
    ] {
        let (run, ids) = run_with_calls(&a, s, trigger, calls);
        s_runs.push(run);
        s_calls.extend(ids);
    }
    let before = report(&a);
    assert_eq!(
        before.sessions,
        vec![
            entry(Some(s), &s_name, &s_sku, 2_500),
            entry(Some(k.0), &k.1, &k.2, 500)
        ]
    );
    session_delete::delete(&a.app.handles(), s).unwrap();
    let after = report(&a);
    Spent {
        a,
        k,
        s,
        s_runs,
        s_calls,
        before,
        after,
    }
}

#[test]
fn cr4_c8a_deleting_a_session_never_lowers_spending() {
    let x = spent_then_deleted();
    assert_eq!(x.after.today, x.before.today);
    assert_eq!(x.after.month, x.before.month);
    assert_eq!(x.after.total, x.before.total);
    // The plan's row says 3 500; its own costs and sources (2 500 + 300 + 200) sum to 3 000.
    assert_eq!(x.after.total.total_micro_usd, 3_000);
    assert_eq!(
        x.after
            .total
            .by_source
            .iter()
            .map(|s| (s.source, s.micro_usd))
            .collect::<Vec<_>>(),
        vec![
            (Source::Research, 2_500),
            (Source::Writer, 300),
            (Source::SearchWindow, 200)
        ]
    );
    assert_eq!(
        x.after.sessions,
        vec![
            entry(None, "", "", 2_500),
            entry(Some(x.k.0), &x.k.1, &x.k.2, 500)
        ]
    );
}

/// Every ledger row: (call_id, run_id, session_id, deleted_session, cost).
#[allow(clippy::type_complexity)]
fn ledger(a: &TestApp) -> Vec<(Option<i64>, Option<i64>, Option<i64>, Option<i64>, i64)> {
    a.app
        .store
        .research_transaction(|tx| {
            let mut stmt = tx
                .conn()
                .prepare(
                    "SELECT call_id,run_id,session_id,deleted_session,cost_micro_usd \
                     FROM research_call_costs ORDER BY id",
                )
                .unwrap();
            Ok(stmt
                .query_map([], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap())
        })
        .unwrap()
}

#[test]
fn cr4_c8b_deleted_sessions_leave_detached_numbered_rows() {
    let x = spent_then_deleted();
    let s2 = session(&x.a, "S-2", "Stool").0;
    let (s2_run, _) = run_with_calls(&x.a, s2, "arranged", &[("observe", 100)]);
    session_delete::delete(&x.a.app.handles(), s2).unwrap();
    let rows = ledger(&x.a);
    // K's row, then S's four, then S2's one.
    assert_eq!(rows.len(), 6);
    for row in &rows[1..5] {
        assert_eq!((row.0, row.1, row.2, row.3), (None, None, None, Some(1)));
    }
    assert_eq!(rows[5], (None, None, None, Some(2), 100));
    let deleted_runs: Vec<i64> = x.s_runs.iter().copied().chain([s2_run]).collect();
    for row in &rows {
        assert!(
            row.1.is_none_or(|run| !deleted_runs.contains(&run)),
            "{row:?}"
        );
        assert!(
            row.2.is_none_or(|session| session != x.s && session != s2),
            "{row:?}"
        );
    }
}

#[test]
fn cr4_c8c_ids_handed_out_again_never_adopt_paid_cost() {
    let x = spent_then_deleted();
    let (fresh, name, sku) = session(&x.a, "N-1", "Sofa");
    assert_eq!(
        fresh, x.s,
        "SQLite hands the deleted session's id to the next session"
    );
    let (_, calls) = run_with_calls(&x.a, fresh, "arranged", &[("observe", 70)]);
    // SQLite gives a new row max(id) + 1: the first of S's deleted call ids comes back.
    assert_eq!(calls[0], *x.s_calls.iter().min().unwrap());
    let after = report(&x.a);
    assert_eq!(
        after.sessions,
        vec![
            entry(None, "", "", 2_500),
            entry(Some(x.k.0), &x.k.1, &x.k.2, 500),
            entry(Some(fresh), &name, &sku, 70),
        ]
    );
    assert_eq!(after.total.total_micro_usd, 3_070);
}

/// A RAW with its adjusted preview, classified Main (a session research can start on).
fn main_photo(a: &TestApp, session_id: i64, name: &str) {
    let dir = a.dir.path().join("Capture/raws");
    fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{name}.ARW"));
    fs::write(&raw, format!("raw bytes of {name}")).unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.review().classify(photo.id, C::Main).unwrap();
    a.store().adjusted_event(&photo.raw_path, false).unwrap();
    let generation = a.store().adjusted_gen(&photo.raw_path).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{}-g{generation}.jpg", photo.id));
    fs::write(&path, SyntheticJpeg::rgb(1600, 1200, [120, 90, 40])).unwrap();
    a.store()
        .complete_preview(
            &photo.raw_path,
            generation,
            path.to_str().unwrap(),
            None,
            None,
        )
        .unwrap();
}

/// After C8(a)'s delete, the day limit at `limit` USD, a new session B arranged and one tick.
/// Returns (app, B, B's run).
fn arranged_under_limit(limit: &str) -> (TestApp, i64, i64) {
    let x = spent_then_deleted();
    let a = x.a;
    let mut settings = psm_testkit::research_test_settings();
    settings["max_cost_per_day"] = serde_json::json!(limit);
    a.set_research_settings(settings).unwrap();
    assert_eq!(report(&a).today.total_micro_usd, 3_000);
    let b = session(&a, "B-1", "Table").0;
    main_photo(&a, b, "b-main");
    assert!(research(&a).arranged(b).unwrap(), "B's run is queued");
    let run = a
        .app
        .store
        .research_transaction(|tx| rstore::runs(tx.conn(), Some(b)))
        .unwrap()
        .last()
        .unwrap()
        .id;
    a.tick(1_100).unwrap();
    (a, b, run)
}

fn run_state(a: &TestApp, run: i64) -> RunState {
    a.app
        .store
        .research_transaction(|tx| rstore::run(tx.conn(), run))
        .unwrap()
        .unwrap()
        .state
}

#[test]
fn cr4_c9a_the_day_limit_still_counts_a_deleted_sessions_cost() {
    // The limit equals today's spend (3 000 micro-USD; the plan's 3 500 is its arithmetic slip).
    let (a, b, run) = arranged_under_limit("0.003");
    assert_eq!(run_state(&a, run), RunState::Queued);
    let reason = research(&a).status(b).unwrap().reason.unwrap();
    assert_eq!(
        (reason.code.as_str(), reason.sentence.as_str()),
        ("DayLimit", "Day limit reached")
    );
}

#[test]
fn cr4_c9b_just_above_todays_spend_the_run_starts() {
    let (a, _, run) = arranged_under_limit("0.003001");
    assert_ne!(run_state(&a, run), RunState::Queued);
}
