use psm_core::domain::tape::{
    DisconnectedReason, NeedsActionReason, ReadingOrigin, TapeCandidate, TapeModes, TapeStatus,
};
use psm_core::ports::clock::Clock;
use psm_testkit::{
    TestApp,
    tape::{DEVICE, TestTape},
};

fn setup() -> (TestApp, TestTape) {
    let a = TestApp::new().unwrap();
    let t = TestTape::start(&a);
    (a, t)
}

#[test]
fn mt1_c1a_live_reading_has_the_tapes_identity_units_flags_and_arrival_time() {
    let (a, mut t) = setup();
    let wall = a.clock.now_ms();
    t.fake.item_with(
        DEVICE,
        42,
        1_203_500,
        TapeModes {
            relative: true,
            center: false,
            from_back: true,
        },
    );
    t.pump();
    assert_eq!(t.readings().len(), 1);
    let reading = &t.readings()[0];
    assert_eq!(
        (
            &reading.reading_id,
            reading.length_um,
            reading.origin,
            reading.received_at.wall_ms
        ),
        (
            &format!("{DEVICE}:0000002a"),
            1_203_500,
            ReadingOrigin::Live,
            wall
        )
    );
    assert_eq!(
        reading.modes,
        TapeModes {
            relative: true,
            center: false,
            from_back: true
        }
    );
}

#[test]
fn mt1_c1b_reconnect_does_not_forget_a_duplicate() {
    let (_, mut t) = setup();
    t.press(42, 10);
    t.press(42, 10);
    t.fake.status(TapeStatus::Reconnecting);
    t.fake.status(TapeStatus::Connected);
    t.pump();
    t.press(42, 10);
    assert_eq!(t.readings().len(), 1);
}

#[test]
fn mt1_c1c_oldest_uuid_exits_bounded_memory() {
    let (_, mut t) = setup();
    for uuid in 1..=4_097 {
        t.fake.item(DEVICE, uuid, 10);
    }
    t.pump();
    t.press(1, 10);
    t.press(4_097, 10);
    assert_eq!(t.readings().len(), 4_098);
    assert_eq!(
        t.readings().last().unwrap().reading_id,
        format!("{DEVICE}:00000001")
    );
}

#[test]
fn mt1_c1d_duplicate_identity_is_per_device() {
    let (_, mut t) = setup();
    t.fake.item("a", 7, 1);
    t.fake.item("b", 7, 1);
    t.pump();
    assert_eq!(t.readings().len(), 2);
}

#[test]
fn mt1_c2a_sync_marks_stored_and_shows_loading() {
    let (_, mut t) = setup();
    t.fake.sync();
    t.fake.item(DEVICE, 1, 500_000);
    t.pump();
    assert_eq!(t.readings()[0].origin, ReadingOrigin::Stored);
    assert_eq!(t.state().status, TapeStatus::Syncing);
    assert_eq!(t.state().text, "Loading tape memory…");
}

#[test]
fn mt1_c2b_each_item_extends_the_quiet_window() {
    let (a, mut t) = setup();
    t.fake.sync();
    t.fake.item(DEVICE, 1, 1);
    t.pump();
    for uuid in 2..=3 {
        a.clock.advance(1_999);
        t.fake.item(DEVICE, uuid, 1);
        t.pump();
    }
    a.clock.advance(2_000);
    t.fake.item(DEVICE, 4, 1);
    t.pump();
    assert_eq!(
        t.readings().iter().map(|r| r.origin).collect::<Vec<_>>(),
        vec![
            ReadingOrigin::Stored,
            ReadingOrigin::Stored,
            ReadingOrigin::Stored,
            ReadingOrigin::Live
        ]
    );
    assert_eq!(t.state().status, TapeStatus::Connected);
}

#[test]
fn mt1_c2c_empty_sync_closes_at_exact_deadline() {
    let (a, mut t) = setup();
    t.fake.sync();
    t.pump();
    a.clock.advance(1_999);
    t.wake();
    assert_eq!(t.state().status, TapeStatus::Syncing);
    a.clock.advance(1);
    t.wake();
    assert_eq!(t.state().status, TapeStatus::Connected);
}

#[test]
fn mt1_c2e_repeat_and_negative_extend_sync_window() {
    let (a, mut t) = setup();
    t.press(1, 10);
    t.fake.sync();
    t.pump();
    a.clock.advance(1_500);
    t.fake.item(DEVICE, 1, 10);
    t.fake.item(DEVICE, 2, -1);
    t.pump();
    assert_eq!(t.readings().len(), 1);
    a.clock.advance(1_999);
    t.wake();
    assert_eq!(t.state().status, TapeStatus::Syncing);
    a.clock.advance(1);
    t.wake();
    assert_eq!(t.state().status, TapeStatus::Connected);
}

#[test]
fn mt1_c3a_negative_reading_is_refused() {
    let (_, mut t) = setup();
    t.press(9, -1);
    assert!(t.readings().is_empty());
}

#[test]
fn mt1_c3b_malformed_event_sets_a_note_without_a_reading() {
    let (_, mut t) = setup();
    t.fake.malformed("opcode 13 len 20");
    t.pump();
    assert!(t.readings().is_empty());
    assert_eq!(
        t.state().note.as_deref(),
        Some("A tape message could not be read")
    );
}

#[test]
fn mt1_c3c_good_item_clears_the_malformed_note() {
    let (_, mut t) = setup();
    t.fake.malformed("bad");
    t.pump();
    t.press(1, 1);
    assert_eq!(t.state().note, None);
}

#[test]
fn mt1_c4a_status_serializes_with_exact_reason_and_text() {
    let (_, mut t) = setup();
    let statuses = [
        TapeStatus::Disconnected {
            reason: DisconnectedReason::Away,
        },
        TapeStatus::Connecting,
        TapeStatus::Syncing,
        TapeStatus::Connected,
        TapeStatus::Reconnecting,
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::BluetoothOff,
        },
    ];
    for status in statuses {
        t.fake.status(status);
        t.pump();
        let state = t.state();
        assert_eq!(state.status, status);
        assert_eq!(state.text, psm_core::mechanisms::tape::status_text(&status));
    }
}

#[test]
fn mt1_c4e_candidate_updates_by_device_identity() {
    let (_, mut t) = setup();
    let candidate = TapeCandidate {
        device_id: Some("0011223344556677".into()),
        name: "T1M".into(),
        model: Some("T1M 16 ft".into()),
        battery: Some(70),
        keyboard_mode: false,
    };
    t.fake.candidate(candidate.clone());
    t.fake.candidate(candidate);
    t.fake.candidate(TapeCandidate {
        device_id: None,
        name: "Keyboard".into(),
        model: None,
        battery: None,
        keyboard_mode: true,
    });
    t.pump();
    assert_eq!(t.service.candidates().len(), 2);
}

#[test]
fn mt1_c4f_time_without_an_event_does_not_disconnect() {
    let (a, mut t) = setup();
    t.fake.status(TapeStatus::Connected);
    t.pump();
    a.clock.advance(600_000);
    t.wake();
    assert_eq!(t.state().status, TapeStatus::Connected);
}
