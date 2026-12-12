//! MG7·U1 (`plans/MG7_completion_outbox.md`): the completion row in the publish success commit
//! (book 09D §7; MC-MG12 §1–§3, MC-MG13 §3, R-MG8) on `TestApp::with_manager()` and the fake shop:
//! the photographer frozen at confirmation, one row per item commit of every kind of publish, none
//! for a failed or cancelled one, written iff tracking is on with a key, atomic with the commit,
//! the stored reference and `untracked`, and publish never waiting on Manager. Rows MG7·C1–C6.
//! The helpers here are shared by the other MG7 files.
use super::mg3_answers::tracking_a;
use super::mg3_inputs::{configure, db, session};
use super::mg3_sender::sent;
use crate::h3_bring_back::archived_of;
use crate::p62_retention_after_publish::{clear_all, shop_app};
use psm_core::{
    domain::{
        attribute::AiConfidence,
        photo::{Classification, NewPhoto, PhotoSource},
        session::PublishStep,
        work::{KEY_ACCOUNT, OffReason, TrackerState},
    },
    ports::{clock::Clock, secrets::SecretStore, store::Store},
    services::work::WorkSettingsPatch,
};
use psm_integrations::work::manager::transport::{HttpCall, HttpReply, ManagerHttp, NetError};
use psm_testkit::{
    ConfirmAsShown, RESEARCH_INTEGRATION, TestApp,
    fake_manager::{FakeManager, WORKER_A, WORKER_B},
    fixtures::synthetic_jpeg::SyntheticJpeg,
};
use serde_json::{Value as Json, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// One `work_completions` row as stored.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub id: i64,
    pub session_id: Option<i64>,
    pub item_id: Option<i64>,
    pub session_ref: String,
    pub worker_id: String,
    pub item_ref: Json,
    pub work_ref: Option<String>,
    pub untracked: bool,
    pub state: String,
    pub attempts: i64,
    pub next_at: i64,
    pub held_reason: Option<String>,
    pub result: Option<String>,
    pub final_at: Option<i64>,
    pub created_at: i64,
}

/// Every completion row, in id order.
pub(crate) fn rows(a: &TestApp) -> Vec<Row> {
    let conn = db(a);
    let mut stmt = conn
        .prepare(
            "SELECT id, session_id, item_id, session_ref, worker_id, item_ref, work_ref, untracked, \
             state, attempts, next_at, held_reason, result, final_at, created_at \
             FROM work_completions ORDER BY id",
        )
        .unwrap();
    stmt.query_map([], |r| {
        Ok(Row {
            id: r.get(0)?,
            session_id: r.get(1)?,
            item_id: r.get(2)?,
            session_ref: r.get(3)?,
            worker_id: r.get(4)?,
            item_ref: serde_json::from_str(&r.get::<_, String>(5)?).unwrap(),
            work_ref: r.get(6)?,
            untracked: r.get(7)?,
            state: r.get(8)?,
            attempts: r.get(9)?,
            next_at: r.get(10)?,
            held_reason: r.get(11)?,
            result: r.get(12)?,
            final_at: r.get(13)?,
            created_at: r.get(14)?,
        })
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

/// The rows of one session.
pub(crate) fn rows_of(a: &TestApp, session: i64) -> Vec<Row> {
    rows(a)
        .into_iter()
        .filter(|r| r.session_id == Some(session))
        .collect()
}

/// The session's `published_at`.
pub(crate) fn published_at(a: &TestApp, session: i64) -> Option<i64> {
    a.store().session(session).unwrap().session.published_at
}

/// S7: `PSMT-01` (barcode `PSMA-01`, linked to the supplier's `itm_1`): (session, item).
pub(crate) fn s7(a: &TestApp) -> (i64, i64) {
    let (s, item) = session(a, "PSMT-01", Some("PSMA-01"));
    a.items().link(item, "manager", "itm_1", None).unwrap();
    (s, item)
}

/// A rendered Main photo in `session` (what a publish needs), as `mg3_inputs::publish` makes it.
pub(crate) fn prepare(a: &TestApp, session: i64) {
    let item = a.store().session(session).unwrap().session.item_id.unwrap();
    let folder = a.store().item(item).unwrap().folder_key;
    let dir = a.capture_root().join(&folder);
    std::fs::create_dir_all(&dir).unwrap();
    let raw = dir.join(format!("{folder}_M{}.ARW", a.clock.now_ms()));
    std::fs::write(&raw, format!("raw bytes {}", raw.display())).unwrap();
    let photo = a
        .store()
        .photo_insert_or_get(NewPhoto {
            session_id: session,
            raw_path: raw.to_string_lossy().into_owned(),
            raw_hash: Some(psm_core::mechanisms::hash::sha256_file(&raw).unwrap()),
            captured_at: Some(a.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: a.clock.now_ms(),
        })
        .unwrap();
    a.fake
        .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
    a.store().upsert_raw_state(&photo.raw_path, None).unwrap();
    a.app.previews.request_initial(&photo.raw_path).unwrap();
    let issued = a
        .fake
        .state
        .lock()
        .unwrap()
        .issued
        .last()
        .unwrap()
        .0
        .clone();
    a.complete_render_with(&issued, &SyntheticJpeg::rgb(600, 400, [200, 100, 50]))
        .unwrap();
    a.review().classify(photo.id, Classification::Main).unwrap();
}

/// Confirms the publish of `sessions` as shown.
pub(crate) fn confirm(a: &TestApp, sessions: &[i64]) {
    a.app
        .publish
        .as_ref()
        .unwrap()
        .confirm_as_shown(sessions, "Publish images")
        .unwrap();
}

/// Lets the publish jobs and renders run.
pub(crate) fn drain(a: &TestApp) {
    for _ in 0..12 {
        a.tick(1_100).unwrap();
        a.complete_all_renders().unwrap();
    }
}

fn step(a: &TestApp, session: i64) -> Option<PublishStep> {
    a.store().latest_publish(session).unwrap().map(|l| l.step)
}

/// A first publish (or a republish with a new photo) of `session`, to its end.
pub(crate) fn publish(a: &TestApp, session: i64) {
    prepare(a, session);
    confirm(a, &[session]);
    drain(a);
    assert_eq!(step(a, session), Some(PublishStep::Done));
}

/// `a` (any fake-shop app) with the fake Manager as its transport (reopened, as
/// `TestApp::with_manager` does); not configured.
pub(crate) fn with_fake_manager(mut a: TestApp) -> TestApp {
    let fake = Arc::new(FakeManager::default());
    psm_integrations::work::with_test_manager(&a.app.paths, fake.clone());
    a.manager = Some(fake);
    a.kill_and_restart().unwrap();
    a
}

/// `TestApp::with_manager()`, configured (`wrk-a` shooting), its outbox paused: rows stay as
/// their commit wrote them.
pub(crate) fn configured_paused() -> TestApp {
    let a = TestApp::with_manager().unwrap();
    configure(&a);
    a.pause_outbox();
    a
}

// ---------------------------------------------------------------------------------------------
// MG7·C1 the photographer is frozen at confirmation

#[test]
fn mg7_c1a_the_photographer_is_frozen() {
    let a = configured_paused();
    let (s, _) = s7(&a);
    prepare(&a, s);
    confirm(&a, &[s]);
    a.app.work.photographer(Some(WORKER_B.into())).unwrap();
    drain(&a);
    assert_eq!(step(&a, s), Some(PublishStep::Done));
    let frozen: Option<String> = db(&a)
        .query_row(
            "SELECT frozen_worker FROM publish_items WHERE session_id=?1",
            [s],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(frozen.as_deref(), Some(WORKER_A));
    let rows = rows_of(&a, s);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].worker_id, WORKER_A);
}

#[test]
fn mg7_c1b_nobody_chosen_at_confirmation() {
    let a = configured_paused();
    let (s, _) = s7(&a);
    a.app.work.photographer(None).unwrap();
    prepare(&a, s);
    confirm(&a, &[s]);
    a.app.work.photographer(Some(WORKER_A.into())).unwrap();
    a.app
        .work
        .save(WorkSettingsPatch {
            enabled: Some(true),
            ..Default::default()
        })
        .unwrap();
    drain(&a);
    assert_eq!(step(&a, s), Some(PublishStep::Done));
    let frozen: Option<String> = db(&a)
        .query_row(
            "SELECT frozen_worker FROM publish_items WHERE session_id=?1",
            [s],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(frozen, None);
    assert_eq!(rows(&a), vec![], "no worker, no row");
}

// ---------------------------------------------------------------------------------------------
// MG7·C2 one row per item commit, none for a failure

#[test]
fn mg7_c2a_the_first_publish() {
    let a = configured_paused();
    let (s, item) = s7(&a);
    publish(&a, s);
    let at = published_at(&a, s).expect("published");
    let rows = rows(&a);
    assert_eq!(rows.len(), 1, "exactly one row");
    let r = &rows[0];
    assert_eq!(r.session_id, Some(s));
    assert_eq!(r.item_id, Some(item));
    assert_eq!(r.session_ref, s.to_string());
    assert_eq!(r.worker_id, WORKER_A);
    assert_eq!(
        r.item_ref,
        json!({"supplier_id": "itm_1", "barcode": "PSMA-01", "sku": "PSMT-01"})
    );
    assert_eq!(r.state, "pending");
    assert_eq!(r.attempts, 0);
    assert_eq!(r.next_at, at, "the commit's time");
    assert_eq!(r.created_at, at);
}

/// Each new row of `session` was committed with the session's `published_at` of that commit.
fn one_more_row(a: &TestApp, session: i64, before: usize) {
    let rows = rows_of(a, session);
    assert_eq!(rows.len(), before + 1, "one row for the commit");
    assert_eq!(Some(rows[before].created_at), published_at(a, session));
}

#[test]
fn mg7_c2b_republish_and_changes_only() {
    let a = configured_paused();
    let (s, _) = s7(&a);
    publish(&a, s);
    one_more_row(&a, s, 0);
    // A republish with a new photo.
    a.clock.advance(60_000);
    publish(&a, s);
    one_more_row(&a, s, 1);
    // A publish of changes only (nothing new to upload).
    a.clock.advance(60_000);
    confirm(&a, &[s]);
    drain(&a);
    assert_eq!(step(&a, s), Some(PublishStep::Done));
    one_more_row(&a, s, 2);
}

#[test]
fn mg7_c2b_a_selection_of_two_items() {
    let a = configured_paused();
    let (sa, _) = s7(&a);
    let (sb, _) = session(&a, "PSMT-02", Some("PSMA-02"));
    prepare(&a, sa);
    prepare(&a, sb);
    confirm(&a, &[sa, sb]);
    drain(&a);
    assert_eq!(step(&a, sa), Some(PublishStep::Done));
    assert_eq!(step(&a, sb), Some(PublishStep::Done));
    one_more_row(&a, sa, 0);
    one_more_row(&a, sb, 0);
}

/// The fake-shop app with the condition field (`p62`'s), the fake Manager, configured, paused.
fn shop_with_manager() -> TestApp {
    let a = with_fake_manager(shop_app());
    configure(&a);
    a.pause_outbox();
    a
}

#[test]
fn mg7_c2b_details_only_and_after_bring_back() {
    let a = shop_with_manager();
    // An archived item (published, then cleared): its first publish committed a row.
    let r = archived_of(&a, "PSMT-11", "Sideboard", 2, 1);
    assert_eq!(rows_of(&a, r.session).len(), 1);
    clear_all(&a);
    // The archived item's details-only publish (H4).
    a.clock.advance(60_000);
    confirm(&a, &[r.session]);
    drain(&a);
    assert_eq!(step(&a, r.session), Some(PublishStep::Done));
    assert!(
        a.store()
            .publish_item(
                a.store()
                    .latest_publish(r.session)
                    .unwrap()
                    .unwrap()
                    .item_id
            )
            .unwrap()
            .details_only
    );
    one_more_row(&a, r.session, 1);
    // Brought back, then published (H3).
    a.remote().bring_back(r.session).unwrap();
    for photo in a.store().photos_in_session(r.session).unwrap() {
        if photo.classification != Classification::Deleted {
            a.fake
                .add_image(&photo.raw_path, &[&format!("v{}", photo.id)], false);
        }
    }
    drain(&a);
    a.clock.advance(60_000);
    confirm(&a, &[r.session]);
    drain(&a);
    assert_eq!(step(&a, r.session), Some(PublishStep::Done));
    one_more_row(&a, r.session, 2);
}

#[test]
fn mg7_c2b_a_held_item_released() {
    let a = with_fake_manager(TestApp::with_fake_shop().unwrap());
    configure(&a);
    a.pause_outbox();
    a.research_fields(&["k1"]).unwrap();
    let (s, item) = s7(&a);
    prepare(&a, s);
    a.research_conflict(item, "k1", "Oak", "Walnut", AiConfidence::High)
        .unwrap();
    confirm(&a, &[s]);
    assert_eq!(step(&a, s), Some(PublishStep::Held));
    drain(&a);
    assert_eq!(rows(&a), vec![], "nothing while held");
    a.attributes(Some(RESEARCH_INTEGRATION))
        .accept(item, "k1")
        .unwrap();
    drain(&a);
    assert_eq!(step(&a, s), Some(PublishStep::Done));
    one_more_row(&a, s, 0);
}

#[test]
fn mg7_c2c_failures_write_nothing() {
    // The upload fails.
    let a = configured_paused();
    let (s, _) = s7(&a);
    prepare(&a, s);
    a.fake_shop().fail_before_effect("upload");
    confirm(&a, &[s]);
    drain(&a);
    assert_eq!(step(&a, s), Some(PublishStep::Failed));
    assert_eq!(rows(&a), vec![], "a failed publish");
    // Cancelled.
    let b = configured_paused();
    let (s, _) = s7(&b);
    prepare(&b, s);
    confirm(&b, &[s]);
    let service = b.app.publish.clone().unwrap();
    service
        .cancel(b.store().latest_publish(s).unwrap().unwrap().item_id)
        .unwrap();
    drain(&b);
    assert_eq!(step(&b, s), Some(PublishStep::Cancelled));
    assert_eq!(rows(&b), vec![], "a cancelled publish");
    // A selection whose second item fails.
    let c = configured_paused();
    let (sa, _) = s7(&c);
    let (sb, _) = session(&c, "PSMT-02", None);
    prepare(&c, sa);
    prepare(&c, sb);
    confirm(&c, &[sa, sb]);
    // The first item's upload goes through; the second one's is refused.
    for _ in 0..30 {
        c.tick(1_100).unwrap();
        c.complete_all_renders().unwrap();
        if step(&c, sa) == Some(PublishStep::Done) {
            break;
        }
    }
    assert_eq!(step(&c, sa), Some(PublishStep::Done));
    c.fake_shop().fail_before_effect("upload");
    drain(&c);
    assert_eq!(step(&c, sb), Some(PublishStep::Failed));
    assert_eq!(rows_of(&c, sa).len(), 1, "the first item's row");
    assert_eq!(rows_of(&c, sb), vec![], "none for the failed one");
}

// ---------------------------------------------------------------------------------------------
// MG7·C3 written iff the switch is on and a key is stored

#[test]
fn mg7_c3a_written_iff() {
    // The switch off.
    let a = configured_paused();
    a.app
        .work
        .save(WorkSettingsPatch {
            enabled: Some(false),
            ..Default::default()
        })
        .unwrap();
    let (s, _) = s7(&a);
    publish(&a, s);
    assert_eq!(rows(&a), vec![], "switched off");
    // No key stored (the switch was on).
    let b = configured_paused();
    b.secrets.delete(KEY_ACCOUNT).unwrap();
    let (s, _) = s7(&b);
    publish(&b, s);
    assert_eq!(rows(&b), vec![], "no key");
    // Manager refusing the key (401) at the time: Manager's last answer does not matter.
    let c = configured_paused();
    c.app.work.key_set("wrong").unwrap();
    let (s, _) = s7(&c);
    c.tick(5_000).unwrap();
    assert_eq!(
        c.app.work.state(),
        TrackerState::Off(OffReason::KeyRefused),
        "Manager's last answer was 401"
    );
    publish(&c, s);
    assert_eq!(rows_of(&c, s).len(), 1, "written whatever Manager answered");
}

// ---------------------------------------------------------------------------------------------
// MG7·C4 atomic with the commit

#[test]
fn mg7_c4a_atomic() {
    let a = configured_paused();
    let (s, _) = s7(&a);
    prepare(&a, s);
    db(&a)
        .execute_batch(
            "CREATE TRIGGER mg7_injected AFTER INSERT ON work_completions \
             BEGIN SELECT RAISE(ABORT, 'injected'); END;",
        )
        .unwrap();
    confirm(&a, &[s]);
    drain(&a);
    assert_ne!(step(&a, s), Some(PublishStep::Done));
    assert_eq!(rows(&a), vec![]);
    let (published, seq): (Option<i64>, Option<i64>) = db(&a)
        .query_row(
            "SELECT published_at, published_seq FROM sessions WHERE id=?1",
            [s],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(published, None);
    assert_eq!(seq.unwrap_or(0), 0);
}

// ---------------------------------------------------------------------------------------------
// MG7·C5 the stored reference and `untracked`, frozen at the commit

#[test]
fn mg7_c5a_tracked_item() {
    let a = configured_paused();
    let (s, item) = s7(&a);
    a.app
        .store
        .record_task_work(item, a.clock.now_ms(), Some("tsp_1"))
        .unwrap();
    publish(&a, s);
    let r = &rows(&a)[0];
    assert!(!r.untracked);
    assert_eq!(r.work_ref.as_deref(), Some("tsp_1"));
}

#[test]
fn mg7_c5b_untracked_item() {
    let a = configured_paused();
    let (s, _) = s7(&a);
    publish(&a, s);
    let r = &rows(&a)[0];
    assert!(r.untracked);
    assert_eq!(r.work_ref, None);
}

#[test]
fn mg7_c5c_the_reference_at_the_commit() {
    let a = configured_paused();
    let (s, item) = s7(&a);
    publish(&a, s);
    a.items()
        .update_identity(item, Some("PSMT-01-B"), None)
        .unwrap();
    assert_eq!(a.store().item(item).unwrap().sku, "PSMT-01-B");
    assert_eq!(rows(&a)[0].item_ref["sku"], json!("PSMT-01"));
}

// ---------------------------------------------------------------------------------------------
// MG7·C6 publish never waits on Manager

/// A transport in front of the fake that takes 2 s per call.
struct Slow(Arc<FakeManager>);

impl ManagerHttp for Slow {
    fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
        std::thread::sleep(Duration::from_secs(2));
        self.0.send(req)
    }
}

/// A transport that never connects.
struct Down;

impl ManagerHttp for Down {
    fn send(&self, _req: HttpCall) -> Result<HttpReply, NetError> {
        Err(NetError::Connect)
    }
}

/// The wall time of `confirm` and the publish's run to its end (the outbox paused).
fn timed_publish(a: &TestApp, s: i64) -> Duration {
    prepare(a, s);
    let started = Instant::now();
    confirm(a, &[s]);
    drain(a);
    let took = started.elapsed();
    assert_eq!(step(a, s), Some(PublishStep::Done));
    took
}

#[test]
fn mg7_c6a_publish_never_waits_on_manager() {
    // Without Manager.
    let base = TestApp::with_fake_shop().unwrap();
    base.pause_outbox();
    let (s, _) = session(&base, "PSMT-01", Some("PSMA-01"));
    let without = timed_publish(&base, s);
    // Manager configured behind a transport that takes 2 s per call.
    let mut a = TestApp::with_manager().unwrap();
    psm_integrations::work::with_test_manager(
        &a.app.paths,
        Arc::new(Slow(a.manager.clone().unwrap())),
    );
    a.kill_and_restart().unwrap();
    configure(&a);
    a.pause_outbox();
    // The launch reconciliation (09D §6.5) first; then the activity lane has nothing to send
    // (no input since launch: idle).
    a.tick(5_000).unwrap();
    let (s, _) = s7(&a);
    let calls = a.fake_manager().calls().len();
    let with = timed_publish(&a, s);
    assert_eq!(
        a.fake_manager().calls().len(),
        calls,
        "no Manager call while publishing"
    );
    assert_eq!(rows_of(&a, s).len(), 1);
    let diff = with.as_millis().abs_diff(without.as_millis());
    eprintln!("mg7_c6a with Manager {with:?}, without {without:?}");
    assert!(diff <= 100, "with Manager {with:?}, without {without:?}");
}

/// The outcome of a publish of `PSMT-01` on `a`: (step, published_at).
fn outcome(a: &TestApp) -> (Option<PublishStep>, Option<i64>) {
    let (s, _) = session(a, "PSMT-01", Some("PSMA-01"));
    publish(a, s);
    (step(a, s), published_at(a, s))
}

#[test]
fn mg7_c6b_manager_off_does_not_change_publish() {
    let base = TestApp::with_fake_shop().unwrap();
    let expected = outcome(&base);
    // No key.
    let a = TestApp::with_manager().unwrap();
    assert_eq!(outcome(&a), expected, "no key");
    // Manager answering 401.
    let b = TestApp::with_manager().unwrap();
    configure(&b);
    b.app.work.key_set("wrong").unwrap();
    assert_eq!(outcome(&b), expected, "401");
    // No network (`Refuse`).
    let mut c = TestApp::with_manager().unwrap();
    psm_integrations::work::with_test_manager(&c.app.paths, Arc::new(Down));
    c.kill_and_restart().unwrap();
    configure(&c);
    assert_eq!(outcome(&c), expected, "refused");
}

#[test]
fn mg7_c6c_no_row_without_manager_configured() {
    let a = TestApp::with_fake_shop().unwrap();
    let (s, _) = session(&a, "PSMT-01", None);
    publish(&a, s);
    assert!(published_at(&a, s).is_some());
    let count: i64 = db(&a)
        .query_row("SELECT COUNT(*) FROM work_completions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

/// `observedAt` (RFC 3339) as epoch ms.
fn observed_ms(body: &Json) -> i64 {
    chrono::DateTime::parse_from_rfc3339(body["observedAt"].as_str().unwrap())
        .unwrap()
        .timestamp_millis()
}

#[test]
fn mg7_c6d_the_switch_to_published_item_work_follows() {
    let (a, s) = tracking_a();
    a.pause_outbox();
    let from = sent(&a).len();
    publish(&a, s);
    let row = rows_of(&a, s).pop().expect("the row");
    let published = sent(&a)
        .into_iter()
        .skip(from)
        .find(|x| x.kind == "non_task")
        .expect("a set naming published-item work");
    assert_eq!(published.intent, "set");
    assert!(!published.take_over);
    assert_eq!(published.sku.as_deref(), Some("PSMT-01"));
    assert!(
        row.created_at <= observed_ms(&published.body),
        "the row was committed before that set"
    );
}

#[test]
fn mg7_c6e_one_row_per_commit() {
    let a = configured_paused();
    let (s, _) = s7(&a);
    publish(&a, s);
    a.clock.advance(60_000);
    publish(&a, s);
    let rows = rows_of(&a, s);
    assert_eq!(rows.len(), 2);
    assert!(rows[0].id < rows[1].id);
}
