//! CR26 U1: batch requests at the wired research and writer handles.
use psm_core::{
    domain::photo::Classification,
    ports::{clock::Clock, secrets::SecretStore},
};
use psm_research::{
    api::{BatchQueued, BatchSkip, ResearchApi},
    domain::{RunState, RunTrigger},
    store::{self, NewRun, RunRow},
    writer::api::WriterApi,
};
use psm_testkit::{TestApp, fixtures::synthetic_jpeg::SyntheticJpeg, research_test_settings};
use serde_json::json;
use std::fs;

fn app() -> TestApp {
    let a = TestApp::with_research().unwrap();
    a.clock.advance(1_763_570_000_000);
    let mut settings = research_test_settings();
    settings["prices"].as_array_mut().unwrap().push(json!({"provider":psm_research::fakes::FakeModel::ID, "model":"gpt-6.1-sol", "unit":"input_token", "usd_per_million":"2", "fallback_call_usd":"0.001"}));
    a.set_research_settings(settings).unwrap();
    a
}
fn session(a: &TestApp, sku: &str, with_photos: bool) -> (i64, i64) {
    let (item, s) = a.items().create_local(sku, "", "Chair", None).unwrap();
    if with_photos {
        for n in 0..2 {
            let raw = format!("{sku}-{n}.ARW");
            let p = a.add_photo(s.session.id, &raw).unwrap();
            a.store().upsert_raw_state(&p.raw_path, None).unwrap();
            a.fake
                .add_image(&p.raw_path, &[&format!("v{}", p.id)], false);
            a.review().classify(p.id, Classification::Main).unwrap();
            a.store().adjusted_event(&p.raw_path, false).unwrap();
            let generation = a.store().adjusted_gen(&p.raw_path).unwrap();
            let preview = a.dir.path().join(format!("{sku}-{n}.jpg"));
            fs::write(&preview, SyntheticJpeg::rgb(300, 200, [20, 30, 40])).unwrap();
            a.store()
                .complete_preview(
                    &p.raw_path,
                    generation,
                    preview.to_str().unwrap(),
                    None,
                    None,
                )
                .unwrap();
        }
    }
    (s.session.id, item.id)
}
fn research(a: &TestApp) -> std::sync::Arc<dyn ResearchApi> {
    a.app.handles().research.unwrap()
}
fn writer(a: &TestApp) -> std::sync::Arc<dyn WriterApi> {
    a.app.handles().writer.unwrap()
}
fn runs(a: &TestApp, s: i64) -> Vec<RunRow> {
    a.app
        .store
        .research_transaction(|tx| store::runs(tx.conn(), Some(s)))
        .unwrap()
}
fn all_runs(a: &TestApp, s: i64) -> Vec<RunRow> {
    a.app
        .store
        .research_transaction(|tx| store::all_runs(tx.conn(), Some(s)))
        .unwrap()
}
fn insert(a: &TestApp, s: i64, item: i64, state: RunState, trigger: RunTrigger) -> i64 {
    a.app
        .store
        .research_transaction(|tx| {
            store::insert_run(
                tx.conn(),
                &NewRun {
                    item_id: item,
                    session_id: s,
                    trigger,
                    state,
                    queued_at: a.clock.now_ms(),
                    started_at: None,
                    settings_snapshot: if trigger == RunTrigger::Write {
                        Some(json!({"writer_origin":"all_checked"}).to_string())
                    } else {
                        None
                    },
                    form_snapshot: None,
                    input_snapshot: None,
                },
            )
        })
        .unwrap()
}
fn answer(queued: &[i64], skipped: &[(i64, &str)]) -> BatchQueued {
    BatchQueued {
        queued: queued.to_vec(),
        skipped: skipped
            .iter()
            .map(|(session_id, reason)| BatchSkip {
                session_id: *session_id,
                reason: (*reason).into(),
            })
            .collect(),
    }
}
#[test]
fn cr26_c1a_failed_and_new_each_queue_manual() {
    let a = app();
    let (s1, i1) = session(&a, "b1", true);
    let (s2, _) = session(&a, "b2", true);
    let old = insert(&a, s1, i1, RunState::Failed, RunTrigger::Auto);
    assert_eq!(
        research(&a).run_many(&[s1, s2]).unwrap(),
        answer(&[s1, s2], &[])
    );
    for s in [s1, s2] {
        let r = runs(&a, s);
        assert_eq!(r.last().unwrap().state, RunState::Queued);
        assert_eq!(r.last().unwrap().trigger, RunTrigger::Manual);
    }
    assert_eq!(runs(&a, s1)[0].id, old);
    assert_eq!(runs(&a, s1)[0].state, RunState::Failed);
}
#[test]
fn cr26_c1b_busy_and_no_photos_skip_without_change() {
    let a = app();
    let (s1, i1) = session(&a, "b3", true);
    let (s2, i2) = session(&a, "b4", true);
    let (s3, _) = session(&a, "b5", false);
    insert(&a, s1, i1, RunState::Queued, RunTrigger::Auto);
    insert(&a, s2, i2, RunState::Running, RunTrigger::Manual);
    assert_eq!(
        research(&a).run_many(&[s1, s2, s3]).unwrap(),
        answer(
            &[],
            &[(s1, "ResearchBusy"), (s2, "ResearchBusy"), (s3, "NoPhotos")]
        )
    );
    assert_eq!(runs(&a, s1).len(), 1);
    assert_eq!(runs(&a, s1)[0].trigger, RunTrigger::Auto);
    assert_eq!(runs(&a, s2).len(), 1);
    assert!(runs(&a, s3).is_empty());
}
#[test]
fn cr26_c1c_missing_key_skips_each_session() {
    let a = app();
    let (s1, _) = session(&a, "b6", true);
    let (s2, _) = session(&a, "b7", true);
    a.secrets
        .delete(psm_research::service::MODEL_ACCOUNT)
        .unwrap();
    assert_eq!(
        research(&a).run_many(&[s1, s2]).unwrap(),
        answer(&[], &[(s1, "NoModelKey"), (s2, "NoModelKey")])
    );
    assert!(runs(&a, s1).is_empty() && runs(&a, s2).is_empty());
}
#[test]
fn cr26_c1d_day_limit_does_not_skip() {
    let a = app();
    let (s, _) = session(&a, "b8", true);
    let mut settings = research_test_settings();
    settings["max_cost_per_day"] = json!("0");
    a.set_research_settings(settings).unwrap();
    assert_eq!(research(&a).run_many(&[s]).unwrap(), answer(&[s], &[]));
    assert_eq!(runs(&a, s)[0].state, RunState::Queued);
}
#[test]
fn cr26_c1e_unasked_failed_session_stays_failed() {
    let a = app();
    let (s1, _) = session(&a, "b9", true);
    let (s2, _) = session(&a, "b10", true);
    let (s5, i5) = session(&a, "b11", true);
    insert(&a, s5, i5, RunState::Failed, RunTrigger::Auto);
    assert_eq!(
        research(&a).run_many(&[s1, s2]).unwrap(),
        answer(&[s1, s2], &[])
    );
    assert_eq!(runs(&a, s5).len(), 1);
    assert_eq!(runs(&a, s5)[0].state, RunState::Failed);
}
#[test]
fn cr26_c2a_finished_and_cap_allow_writer_request() {
    let a = app();
    for (sku, state) in [("b12", RunState::Finished), ("b13", RunState::StoppedAtCap)] {
        let (s, i) = session(&a, sku, true);
        insert(&a, s, i, state, RunTrigger::Manual);
        assert_eq!(writer(&a).request_many(&[s]).unwrap(), answer(&[s], &[]));
        let write = all_runs(&a, s)
            .into_iter()
            .find(|r| r.trigger == RunTrigger::Write)
            .unwrap();
        assert_eq!(write.state, RunState::Queued);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(write.settings_snapshot.as_ref().unwrap())
                .unwrap()["writer_origin"],
            "write_texts"
        );
    }
}
#[test]
fn cr26_c2b_unfinished_research_skips_writer() {
    let a = app();
    let (s1, i1) = session(&a, "b14", true);
    let (s2, _) = session(&a, "b15", true);
    let (s3, i3) = session(&a, "b16", true);
    insert(&a, s1, i1, RunState::Failed, RunTrigger::Auto);
    insert(&a, s3, i3, RunState::Running, RunTrigger::Manual);
    assert_eq!(
        writer(&a).request_many(&[s1, s2, s3]).unwrap(),
        answer(
            &[],
            &[
                (s1, "ResearchNotFinished"),
                (s2, "ResearchNotFinished"),
                (s3, "ResearchNotFinished")
            ]
        )
    );
    for s in [s1, s2, s3] {
        assert!(
            !all_runs(&a, s)
                .iter()
                .any(|r| r.trigger == RunTrigger::Write)
        );
    }
}
#[test]
fn cr26_c2c_writer_own_block_is_returned() {
    let a = TestApp::with_research_fakes_only().unwrap();
    let (s, i) = session(&a, "b17", true);
    insert(&a, s, i, RunState::Finished, RunTrigger::Manual);
    assert_eq!(
        writer(&a).request_many(&[s]).unwrap(),
        answer(&[], &[(s, "NoIntegration")])
    );
    assert!(
        !all_runs(&a, s)
            .iter()
            .any(|r| r.trigger == RunTrigger::Write)
    );
}

#[test]
fn cr26_c2d_queued_writer_takes_deliberate_origin() {
    let a = app();
    let (s, i) = session(&a, "b18", true);
    insert(&a, s, i, RunState::Finished, RunTrigger::Manual);
    let old = insert(&a, s, i, RunState::Queued, RunTrigger::Write);
    assert_eq!(writer(&a).request_many(&[s]).unwrap(), answer(&[s], &[]));
    let writes: Vec<_> = all_runs(&a, s)
        .into_iter()
        .filter(|r| r.trigger == RunTrigger::Write)
        .collect();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].id, old);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(writes[0].settings_snapshot.as_ref().unwrap())
            .unwrap()["writer_origin"],
        "write_texts"
    );
}
#[test]
fn cr26_c2e_batch_requests_publish_nothing() {
    let a = app();
    let (s1, i1) = session(&a, "b19", true);
    let (s2, _) = session(&a, "b20", true);
    insert(&a, s1, i1, RunState::Finished, RunTrigger::Manual);
    writer(&a).request_many(&[s1, s2]).unwrap();
    research(&a).run_many(&[s1, s2]).unwrap();
    let conn = rusqlite::Connection::open(a.app.paths.db()).unwrap();
    for table in ["publish_runs", "publish_items"] {
        let count: i64 = conn
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}
#[test]
fn cr26_c3c_unassigned_and_unknown_are_skipped() {
    let a = app();
    assert_eq!(
        research(&a).run_many(&[1, 999_999]).unwrap(),
        answer(&[], &[(1, "NoItem"), (999_999, "NoItem")])
    );
}
