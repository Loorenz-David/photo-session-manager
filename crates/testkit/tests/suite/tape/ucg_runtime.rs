//! UCg·C7 (book 10I §Corrections 14–15; master plan uc_review §5 AW): the measuring runtime tells
//! the tape port to attend, and holds the Mac awake, exactly while a run is open. `TestTape` with
//! the fake tape and the fake idle-sleep assertion.
use super::table;
use psm_core::domain::{measuring::View, tape::TapeStatus};
use psm_testkit::{fake_tape::TapeCall, tape::TestTape};

fn attend_calls(t: &TestTape) -> Vec<TapeCall> {
    t.fake
        .calls()
        .into_iter()
        .filter(|c| matches!(c, TapeCall::Attend(_)))
        .collect()
}

#[test]
fn ucg_c7a_opening_a_run_attends_and_holds_the_mac_awake() {
    let (_a, t, session, _) = table();
    t.runtime.open(View::Mac, session).unwrap();
    assert_eq!(t.fake.calls().last(), Some(&TapeCall::Attend(true)));
    assert_eq!(t.sleep.held().as_deref(), Some("Measuring with the tape"));
    assert_eq!(t.sleep.holds(), 1);
}

#[test]
fn ucg_c7b_done_stops_attending_and_releases() {
    let (_a, t, session, _) = table();
    let run = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    t.runtime.done(run.run_id).unwrap();
    assert_eq!(
        attend_calls(&t),
        [TapeCall::Attend(true), TapeCall::Attend(false)]
    );
    assert_eq!(t.sleep.held(), None);
}

#[test]
fn ucg_c7c_a_rearm_and_a_phone_joining_call_nothing() {
    let (a, t, session, _) = table();
    let first = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    // mt1_c5f's route: the session's item swapped without an event, then `open` rearms (A's
    // run closes and B's opens in one action).
    let (other, _) = a
        .items()
        .create_local("T-2", "Other", "table", None)
        .unwrap();
    rusqlite::Connection::open(a.app.paths.db())
        .unwrap()
        .execute(
            "UPDATE sessions SET item_id = ?1 WHERE id = ?2",
            [other.id, session],
        )
        .unwrap();
    let rearmed = t.runtime.open(View::Mac, session).unwrap().run.unwrap();
    assert_ne!(rearmed.run_id, first.run_id);
    assert_eq!(rearmed.item_id, other.id);
    t.runtime.open(View::Phone(4), session).unwrap();
    assert_eq!(attend_calls(&t), [TapeCall::Attend(true)]);
    assert_eq!(t.sleep.holds(), 1);
    assert_eq!(t.sleep.held().as_deref(), Some("Measuring with the tape"));
}

#[test]
fn ucg_c7d_searching_sets_no_health_entry() {
    let (a, mut t, session, _) = table();
    t.runtime.open(View::Mac, session).unwrap();
    t.fake.status(TapeStatus::Searching);
    t.pump();
    t.wake();
    assert_eq!(t.state().status, TapeStatus::Searching);
    let items = a.app.health_check().unwrap().items;
    assert!(!items.iter().any(|i| i.code == "tape"), "{items:?}");
}
