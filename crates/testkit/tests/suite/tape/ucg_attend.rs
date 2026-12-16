//! UCg·C3–C6 (book 10I §Corrections 14; master plan uc_review §5 AT): the REEKON adapter attends
//! while a measuring run is open. `ReekonTape::manual_without_memory` on `ScriptedLink`, stepped on
//! the test thread with a manual clock. No Bluetooth: every link is scripted.
use psm_core::{
    domain::tape::{DisconnectedReason, NeedsActionReason, TapeEvent, TapeStatus},
    ports::tape::TapePort,
};
use psm_integrations::measuring::reekon::{
    adapter::ReekonTape,
    fixtures::tape_advert,
    link::{LinkEvent, LinkState},
    uuids::*,
};
use psm_testkit::{
    clock::ManualClock,
    fake_ble::{DEVICE, PEER, Script, advert, factory},
};
use std::sync::{Arc, Mutex};

/// A `ReekonTape` (production's shape, no memory request) on a scripted link and a manual clock,
/// with every status event kept in order (the `mt5_reekon.rs` rig, copied).
struct Rig {
    tape: Arc<ReekonTape>,
    script: Arc<Mutex<Script>>,
    statuses: Arc<Mutex<Vec<TapeStatus>>>,
    clock: Arc<ManualClock>,
}
impl Rig {
    fn new(script: Script) -> Self {
        let clock = Arc::new(ManualClock::new(0));
        let script = Arc::new(Mutex::new(script));
        let tape = ReekonTape::manual_without_memory(factory(script.clone()), clock.clone());
        let statuses = Arc::new(Mutex::new(Vec::new()));
        let kept = statuses.clone();
        tape.start(Arc::new(move |event| {
            if let TapeEvent::Status(status) = event {
                kept.lock().unwrap().push(status);
            }
        }));
        Self {
            tape,
            script,
            statuses,
            clock,
        }
    }
    /// The rig start of C3(a)–(c), C5, C6: the tape chosen, its fast phase ended unseen
    /// (`not_found`, scan stopped), Bluetooth on.
    fn chosen_and_unseen(script: Script) -> Self {
        let rig = Self::new(script);
        rig.tape.use_device(Some(DEVICE.into()));
        rig.tape.step();
        rig.clock.advance(60_000);
        rig.tape.step();
        assert_eq!(rig.status(), Some(needs(NeedsActionReason::NotFound)));
        assert_eq!(
            rig.calls(),
            [format!("start_scan:{BATTERY_SERVICE}"), "stop_scan".into()]
        );
        rig
    }
    /// The tape chosen, then advertising once.
    fn chosen_and_seen(script: Script) -> Self {
        let rig = Self::new(script);
        rig.tape.use_device(Some(DEVICE.into()));
        rig.tape.step();
        rig.push(LinkEvent::Advert(advert()));
        rig.tape.step();
        rig
    }
    fn push(&self, event: LinkEvent) {
        self.script.lock().unwrap().events.push_back(event);
    }
    fn calls(&self) -> Vec<String> {
        self.script.lock().unwrap().calls.clone()
    }
    fn calls_from(&self, from: usize) -> Vec<String> {
        self.calls()[from..].to_vec()
    }
    fn statuses(&self) -> Vec<TapeStatus> {
        self.statuses.lock().unwrap().clone()
    }
    fn status(&self) -> Option<TapeStatus> {
        self.statuses().last().copied()
    }
    fn count(&self, from: usize, call: &str) -> usize {
        self.calls_from(from).iter().filter(|c| *c == call).count()
    }
}

fn needs(reason: NeedsActionReason) -> TapeStatus {
    TapeStatus::NeedsAction { reason }
}
fn retrieve() -> String {
    format!("retrieve:{SYNC}")
}
fn start_scan() -> String {
    format!("start_scan:{BATTERY_SERVICE}")
}
/// The connect sequence of MC-MT13 on `peer` (no Request Unsynced write, D45).
fn sequence(peer: &str) -> Vec<String> {
    vec![
        format!("connect:{peer}"),
        format!("discover:{peer}"),
        format!("read:{peer}:{SERIAL_NUMBER}"),
        format!("read:{peer}:{FIRMWARE_REVISION}"),
        format!("read:{peer}:{PROTOCOL_VERSION}"),
        format!("mtu:{peer}"),
        format!("subscribe:{peer}:{BATTERY_LEVEL}"),
        format!("read:{peer}:{BATTERY_LEVEL}"),
        format!("subscribe:{peer}:{COMM}"),
    ]
}

#[test]
fn ucg_c3a_attend_takes_the_tape_the_system_holds_connected() {
    let mut script = Script::good();
    script.retrieved = vec![PEER.into()];
    let rig = Rig::chosen_and_unseen(script);
    let from = rig.calls().len();
    rig.tape.attend(true);
    rig.tape.step();
    let mut expected = vec!["power".to_string(), "forget".into(), retrieve()];
    expected.extend(sequence(PEER));
    assert_eq!(rig.calls_from(from), expected);
    assert_eq!(rig.status(), Some(TapeStatus::Connected));
}

#[test]
fn ucg_c3b_attend_with_nothing_held_scans_then_connects_at_sight() {
    let rig = Rig::chosen_and_unseen(Script::good());
    let from = rig.calls().len();
    rig.tape.attend(true);
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        [
            "power".to_string(),
            "forget".into(),
            retrieve(),
            start_scan()
        ]
    );
    assert_eq!(rig.status(), Some(TapeStatus::Searching));

    let from = rig.calls().len();
    rig.push(LinkEvent::Advert(advert()));
    rig.tape.step();
    let mut expected = vec!["stop_scan".to_string()];
    expected.extend(sequence(PEER));
    assert_eq!(rig.calls_from(from), expected);
    assert_eq!(rig.status(), Some(TapeStatus::Connected));
}

#[test]
fn ucg_c3c_a_held_tape_with_another_serial_is_ignored() {
    const OTHER: &str = "peer-other";
    let mut script = Script::good();
    script.retrieved = vec![OTHER.into()];
    script
        .reads
        .insert(SERIAL_NUMBER, b"FFFFFFFFFFFFFFFF".to_vec());
    let rig = Rig::chosen_and_unseen(script);
    let from = rig.calls().len();
    rig.tape.attend(true);
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        [
            "power".to_string(),
            "forget".into(),
            retrieve(),
            format!("connect:{OTHER}"),
            format!("discover:{OTHER}"),
            format!("read:{OTHER}:{SERIAL_NUMBER}"),
            format!("disconnect:{OTHER}"),
            start_scan(),
        ]
    );
    assert_eq!(rig.status(), Some(TapeStatus::Searching));
    assert!(!rig.statuses().contains(&TapeStatus::Connected));

    // OTHER stays ignored: the next run's retrieve returns it again and nothing connects.
    rig.tape.attend(false);
    rig.tape.step();
    let from = rig.calls().len();
    rig.tape.attend(true);
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        [
            "power".to_string(),
            "forget".into(),
            retrieve(),
            start_scan()
        ]
    );
    assert_eq!(rig.status(), Some(TapeStatus::Searching));
    assert!(!rig.statuses().contains(&TapeStatus::Connected));
}

#[test]
fn ucg_c3d_no_tape_chosen_attend_does_nothing() {
    let rig = Rig::new(Script::good());
    rig.tape.attend(true);
    rig.tape.step();
    assert_eq!(rig.calls(), [] as [String; 0]);
    assert_eq!(rig.statuses(), []);
}

#[test]
fn ucg_c4a_a_hanging_discover_ends_after_the_bound_and_searching_retries() {
    let mut script = Script::good();
    script.hang = Some("discover".into());
    let rig = Rig::chosen_and_unseen(script);
    rig.tape.set_step_timeout_ms(50);
    rig.tape.attend(true);
    rig.tape.step();
    let from = rig.calls().len();
    rig.push(LinkEvent::Advert(advert()));
    rig.tape.step();
    let connect = format!("connect:{PEER}");
    let discover = format!("discover:{PEER}");
    assert_eq!(rig.count(from, &connect), 1);
    assert_eq!(rig.count(from, &discover), 1);
    assert_eq!(rig.status(), Some(TapeStatus::Searching));

    // The next attempt 1 s later (manual clock), after the elapsed one.
    rig.clock.advance(999);
    rig.tape.step();
    assert_eq!(rig.count(from, &connect), 1);
    rig.clock.advance(1);
    rig.tape.step();
    let calls = rig.calls_from(from);
    let first_discover = calls.iter().position(|c| *c == discover).unwrap();
    assert!(calls[first_discover + 1..].contains(&connect), "{calls:?}");
    assert_eq!(rig.count(from, &connect), 2);
    assert_eq!(rig.status(), Some(TapeStatus::Searching));
}

#[test]
fn ucg_c4b_a_hanging_disconnect_drops_the_handle_and_the_new_tape_connects() {
    const NEW_PEER: &str = "peer-2";
    const NEW: &str = "090a0b0c0d0e0f10";
    const NEW_LE: [u8; 8] = [0x10, 0x0f, 0x0e, 0x0d, 0x0c, 0x0b, 0x0a, 0x09];
    let rig = Rig::chosen_and_seen(Script::good());
    assert_eq!(rig.status(), Some(TapeStatus::Connected));
    rig.tape.set_step_timeout_ms(50);
    {
        let mut s = rig.script.lock().unwrap();
        s.hang = Some("disconnect".into());
        s.reads.insert(SERIAL_NUMBER, b"090A0B0C0D0E0F10".to_vec());
    }
    let from = rig.calls().len();
    rig.tape.use_device(Some(NEW.into()));
    rig.push(LinkEvent::Advert(tape_advert(NEW_PEER, 2, NEW_LE, None)));
    rig.tape.step();
    let calls = rig.calls_from(from);
    assert_eq!(rig.count(from, &format!("disconnect:{PEER}")), 1);
    let dropped = calls
        .iter()
        .position(|c| *c == format!("disconnect:{PEER}"))
        .unwrap();
    assert!(
        calls[dropped + 1..].contains(&format!("connect:{NEW_PEER}")),
        "{calls:?}"
    );
    assert_eq!(rig.status(), Some(TapeStatus::Connected));
}

#[test]
fn ucg_c4c_a_hanging_subscribe_fails_the_attempt_and_the_fast_schedule_continues() {
    let mut script = Script::good();
    script.hang = Some("subscribe".into());
    let rig = Rig::new(script);
    rig.tape.set_step_timeout_ms(50);
    rig.tape.use_device(Some(DEVICE.into()));
    rig.tape.step();
    let from = rig.calls().len();
    rig.push(LinkEvent::Advert(advert()));
    rig.tape.step();
    let connect = format!("connect:{PEER}");
    let calls = rig.calls_from(from);
    assert_eq!(rig.count(from, &connect), 1);
    // The attempt ended at the hanging subscribe: the peer is let go, nothing is connected.
    let subscribe = calls
        .iter()
        .position(|c| c.starts_with("subscribe:"))
        .unwrap();
    assert_eq!(calls[subscribe + 1..], [format!("disconnect:{PEER}")]);
    assert!(!rig.statuses().contains(&TapeStatus::Connected));

    rig.clock.advance(999);
    rig.tape.step();
    assert_eq!(rig.count(from, &connect), 1);
    rig.clock.advance(1);
    rig.tape.step();
    assert_eq!(rig.count(from, &connect), 2);
}

#[test]
fn ucg_c5a_retry_rereads_bluetooth_after_a_missed_powered_on() {
    let rig = Rig::chosen_and_unseen(Script::good());
    rig.push(LinkEvent::State(LinkState::PoweredOff));
    rig.tape.step();
    assert_eq!(rig.status(), Some(needs(NeedsActionReason::BluetoothOff)));
    // Bluetooth is back on in the system, but no `PoweredOn` event arrives.
    rig.script.lock().unwrap().power = Some(LinkState::PoweredOn);
    let from = rig.calls().len();
    rig.tape.reconnect();
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        ["power".to_string(), "forget".into(), start_scan()]
    );
    assert_eq!(rig.status(), Some(TapeStatus::Reconnecting));
}

#[test]
fn ucg_c5b_retry_with_bluetooth_still_off_only_reads_power() {
    let rig = Rig::chosen_and_unseen(Script::good());
    rig.push(LinkEvent::State(LinkState::PoweredOff));
    rig.tape.step();
    rig.script.lock().unwrap().power = Some(LinkState::PoweredOff);
    let from = rig.calls().len();
    rig.tape.reconnect();
    rig.tape.step();
    assert_eq!(rig.calls_from(from), ["power"]);
    assert_eq!(rig.status(), Some(needs(NeedsActionReason::BluetoothOff)));
}

#[test]
fn ucg_c5c_retry_while_connected_forgets_nothing() {
    let rig = Rig::chosen_and_seen(Script::good());
    assert_eq!(rig.status(), Some(TapeStatus::Connected));
    let from = rig.calls().len();
    rig.tape.reconnect();
    rig.tape.step();
    let calls = rig.calls_from(from);
    assert_eq!(calls.first().map(String::as_str), Some("power"));
    assert!(!calls.iter().any(|c| c == "forget"), "{calls:?}");
}

#[test]
fn ucg_c5d_bluetooth_back_on_while_attending_rereads_forgets_and_retrieves() {
    let rig = Rig::chosen_and_unseen(Script::good());
    rig.tape.attend(true);
    rig.tape.step();
    rig.push(LinkEvent::State(LinkState::PoweredOff));
    rig.tape.step();
    assert_eq!(rig.status(), Some(needs(NeedsActionReason::BluetoothOff)));
    let from = rig.calls().len();
    rig.push(LinkEvent::State(LinkState::PoweredOn));
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        [
            "power".to_string(),
            "forget".into(),
            retrieve(),
            start_scan()
        ]
    );
    assert_eq!(rig.status(), Some(TapeStatus::Searching));
}

#[test]
fn ucg_c6a_attending_never_gives_up() {
    let rig = Rig::chosen_and_unseen(Script::good());
    let (calls, events) = (rig.calls().len(), rig.statuses().len());
    rig.tape.attend(true);
    rig.tape.step();
    for _ in 0..300 {
        rig.clock.advance(1_000);
        rig.tape.step();
    }
    assert_eq!(rig.statuses()[events..], [TapeStatus::Searching]);
    assert_eq!(rig.count(calls, &start_scan()), 1);
    assert_eq!(rig.count(calls, "stop_scan"), 0);
}

#[test]
fn ucg_c6b_attend_off_returns_to_the_slow_phase() {
    let rig = Rig::chosen_and_unseen(Script::good());
    rig.tape.attend(true);
    rig.tape.step();
    for _ in 0..300 {
        rig.clock.advance(1_000);
        rig.tape.step();
    }
    let from = rig.calls().len();
    rig.tape.attend(false);
    rig.tape.step();
    assert_eq!(rig.calls_from(from), ["stop_scan"]);
    assert_eq!(rig.status(), Some(needs(NeedsActionReason::NotFound)));
    assert!(!rig.statuses().contains(&TapeStatus::Disconnected {
        reason: DisconnectedReason::Away
    }));

    rig.clock.advance(59_999);
    rig.tape.step();
    assert_eq!(rig.calls_from(from), ["stop_scan"]);
    rig.clock.advance(1);
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        ["stop_scan".to_string(), start_scan()]
    );
    rig.clock.advance(10_000);
    rig.tape.step();
    assert_eq!(
        rig.calls_from(from),
        ["stop_scan".to_string(), start_scan(), "stop_scan".into()]
    );
}
