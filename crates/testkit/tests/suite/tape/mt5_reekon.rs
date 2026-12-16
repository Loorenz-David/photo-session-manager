//! MT5 adapter rows (C5–C7): `ReekonTape::manual` on `ScriptedLink`, stepped on the test thread;
//! the run rows through `MeasuringRuntime::manual` with that port on the `table()` app (L32).
//! No Bluetooth: every link is scripted.
use super::{stored, table};
use psm_core::{
    domain::{
        measuring::{Page, View},
        tape::{NeedsActionReason, TapeEvent, TapeStatus},
    },
    ports::tape::TapePort,
};
use psm_integrations::measuring::{
    MeasuringRuntime,
    reekon::{
        adapter::ReekonTape,
        fixtures::{legacy, tape_item},
        link::{LinkError, LinkEvent, LinkState},
        uuids::*,
    },
};
use psm_testkit::{
    TestApp,
    clock::ManualClock,
    fake_ble::{DEVICE, PEER, Script, advert, counting_factory, factory, failing_factory},
};
use serde_json::json;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

/// A `ReekonTape` on a scripted link, with every sink event kept in order.
struct Rig {
    tape: Arc<ReekonTape>,
    script: Arc<Mutex<Script>>,
    events: Arc<Mutex<Vec<TapeEvent>>>,
}
impl Rig {
    fn new(script: Script) -> Self {
        Self::on_clock(script, Arc::new(ManualClock::new(0)))
    }
    fn on_clock(script: Script, clock: Arc<ManualClock>) -> Self {
        Self::built(script, clock, true)
    }
    /// Production's shape since D45: no Request Unsynced write.
    fn without_memory(script: Script) -> Self {
        Self::built(script, Arc::new(ManualClock::new(0)), false)
    }
    fn built(script: Script, clock: Arc<ManualClock>, request_memory: bool) -> Self {
        let script = Arc::new(Mutex::new(script));
        let tape = if request_memory {
            ReekonTape::manual(factory(script.clone()), clock)
        } else {
            ReekonTape::manual_without_memory(factory(script.clone()), clock)
        };
        let events = Arc::new(Mutex::new(Vec::new()));
        let kept = events.clone();
        tape.start(Arc::new(move |event| kept.lock().unwrap().push(event)));
        Self {
            tape,
            script,
            events,
        }
    }
    fn push(&self, event: LinkEvent) {
        self.script.lock().unwrap().events.push_back(event);
    }
    fn notify(&self, characteristic: uuid::Uuid, value: Vec<u8>) {
        self.push(LinkEvent::Notification {
            peer: PEER.into(),
            characteristic,
            value,
        });
    }
    /// The tape is chosen, then advertises once.
    fn choose_and_see(&self) {
        self.tape.use_device(Some(DEVICE.into()));
        self.tape.step();
        self.push(LinkEvent::Advert(advert()));
        self.tape.step();
    }
    fn calls(&self) -> Vec<String> {
        self.script.lock().unwrap().calls.clone()
    }
    fn events(&self) -> Vec<String> {
        self.events.lock().unwrap().iter().map(name).collect()
    }
}

fn name(event: &TapeEvent) -> String {
    match event {
        TapeEvent::Status(status) => format!("status {status:?}"),
        TapeEvent::Battery(n) => format!("battery {n}"),
        TapeEvent::SyncRequested => "sync".into(),
        TapeEvent::Item(item) => format!(
            "item {} {:08x} {}",
            item.device_id, item.tape_uuid, item.length_um
        ),
        TapeEvent::Malformed { detail } => format!("malformed {detail}"),
        TapeEvent::Candidate(c) => format!("candidate {:?}", c.device_id),
    }
}
fn needs(reason: NeedsActionReason) -> String {
    format!("status {:?}", TapeStatus::NeedsAction { reason })
}

/// The connect sequence's calls after the first sighting (MT5·C5(a), L7, L8).
fn sequence_calls() -> Vec<String> {
    vec![
        format!("start_scan:{BATTERY_SERVICE}"),
        "stop_scan".into(),
        format!("connect:{PEER}"),
        format!("discover:{PEER}"),
        format!("read:{PEER}:{SERIAL_NUMBER}"),
        format!("read:{PEER}:{FIRMWARE_REVISION}"),
        format!("read:{PEER}:{PROTOCOL_VERSION}"),
        format!("mtu:{PEER}"),
        format!("subscribe:{PEER}:{BATTERY_LEVEL}"),
        format!("read:{PEER}:{BATTERY_LEVEL}"),
        format!("subscribe:{PEER}:{COMM}"),
        format!("write:{PEER}:{COMM}:0500000000000000"),
    ]
}

#[test]
fn mt5_c5a_connect_sequence() {
    let rig = Rig::new(Script::good());
    rig.choose_and_see();
    assert_eq!(rig.calls(), sequence_calls());
    assert_eq!(rig.events(), ["status Connecting", "battery 82", "sync"]);
}

/// MTC1 C4(a): production accepts V1.4.11 and reaches Connected without a memory request.
#[test]
fn mtc1_c4a_production_connects_without_a_sync_window() {
    let mut script = Script::good();
    script.reads.insert(FIRMWARE_REVISION, b"V1.4.11".to_vec());
    let rig = Rig::without_memory(script);
    rig.choose_and_see();
    let mut expected = sequence_calls();
    expected.pop(); // no `write:…:0500000000000000`
    assert_eq!(rig.calls(), expected);
    assert_eq!(
        rig.events(),
        ["status Connecting", "battery 82", "status Connected"]
    );
}

#[test]
fn mt5_c5b_incompatible_tape_and_serial_mismatch() {
    // (case, the fault, the notice, how many sequence calls run before the disconnect)
    type Fault = fn(&mut Script);
    let cases: [(&str, Fault, NeedsActionReason, usize); 3] = [
        (
            "no Sync service",
            |s| s.services = vec![BATTERY_SERVICE],
            NeedsActionReason::UpdateNeeded,
            4, // … discover
        ),
        (
            "firmware V1.4.0",
            |s| {
                s.reads.insert(FIRMWARE_REVISION, b"V1.4.0".to_vec());
            },
            NeedsActionReason::UpdateNeeded,
            6, // … read(Firmware)
        ),
        (
            "protocol 4",
            |s| {
                s.reads
                    .insert(PROTOCOL_VERSION, 4u32.to_le_bytes().to_vec());
            },
            NeedsActionReason::Protocol,
            7, // … read(Protocol)
        ),
    ];
    for (case, fault, reason, upto) in cases {
        let mut script = Script::good();
        fault(&mut script);
        let rig = Rig::new(script);
        rig.choose_and_see();
        let mut expected = sequence_calls()[..upto].to_vec();
        expected.push(format!("disconnect:{PEER}"));
        assert_eq!(rig.calls(), expected, "{case}");
        assert_eq!(
            rig.events(),
            ["status Connecting".to_string(), needs(reason)],
            "{case}"
        );
        // L10: no scan and no connect until Reconnect tape or a new choice.
        rig.push(LinkEvent::Advert(advert()));
        rig.tape.step();
        assert_eq!(rig.calls(), expected, "{case}: a later advert");
    }

    // Serial Number of another tape: disconnect, no status change, the phase scans on, and that
    // peer is not tried again (L11).
    let mut script = Script::good();
    script
        .reads
        .insert(SERIAL_NUMBER, b"FFFFFFFFFFFFFFFF".to_vec());
    let rig = Rig::new(script);
    rig.choose_and_see();
    let mut expected = sequence_calls()[..5].to_vec();
    expected.push(format!("disconnect:{PEER}"));
    expected.push(format!("start_scan:{BATTERY_SERVICE}"));
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.events(), ["status Connecting"]);
    rig.push(LinkEvent::Advert(advert()));
    rig.tape.step();
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.events(), ["status Connecting"]);
}

/// Runs `f` with this thread's log lines collected.
fn logged(f: impl FnOnce()) -> String {
    #[derive(Clone)]
    struct Bytes(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for Bytes {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let out = Bytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .without_time()
        .with_ansi(false)
        .with_target(false)
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
}

#[test]
fn mt5_c5c_low_mtu_and_unreadable_firmware_are_logged_not_blocking() {
    let mut script = Script::good();
    script.mtu = 23;
    let rig = Rig::new(script);
    let log = logged(|| rig.choose_and_see());
    assert!(
        log.lines()
            .any(|l| l.trim_start().starts_with("WARN") && l.ends_with("tape.mtu 23")),
        "{log}"
    );
    assert_eq!(rig.calls(), sequence_calls());
    assert_eq!(rig.events(), ["status Connecting", "battery 82", "sync"]);

    let mut script = Script::good();
    script.reads.insert(FIRMWARE_REVISION, b"Vx".to_vec());
    let rig = Rig::new(script);
    let log = logged(|| rig.choose_and_see());
    assert!(
        log.lines().any(|l| l.ends_with("tape.firmware Vx")),
        "{log}"
    );
    assert_eq!(rig.calls(), sequence_calls());
    assert_eq!(rig.events(), ["status Connecting", "battery 82", "sync"]);
}

/// A measuring run on the `table()` item, viewed by the Mac and on its Dimensions page (Width
/// ready), over a `ReekonTape` on `script`.
struct RunRig {
    a: TestApp,
    item: i64,
    rig: Rig,
    runtime: Arc<MeasuringRuntime>,
}
fn run_rig(script: Script) -> RunRig {
    run_rig_with_memory(script, true)
}
fn run_rig_with_memory(script: Script, request_memory: bool) -> RunRig {
    let (a, _fake, session, item) = table();
    let rig = Rig::built(script, a.clock.clone(), request_memory);
    let mut handles = a.app.handles();
    handles.settings.integration = Some(json!({"kind": "shopify"}));
    let runtime = MeasuringRuntime::manual(
        rig.tape.clone(),
        Arc::new(move || Ok(handles.clone())),
        a.clock.clone(),
    );
    // The sink that kept events for `Rig` is replaced by the runtime's (start is called once).
    let run = runtime.open(View::Mac, session).unwrap().run.unwrap();
    if run.page == Page::Properties {
        runtime.continue_to_dimensions(run.run_id).unwrap();
    }
    a.clock.advance(5_000);
    runtime.wake().unwrap();
    RunRig {
        a,
        item,
        rig,
        runtime,
    }
}

#[test]
fn mtc1_c4b_live_press_immediately_after_subscribe_writes_step_one() {
    let r = run_rig_with_memory(Script::good(), false);
    r.connect();
    r.a.clock.advance(500);
    r.rig.notify(COMM, tape_item(7, 1_205_000, 0));
    r.step();
    assert_eq!(r.stored("width"), Some(json!("121")));
    assert_eq!(r.runtime.tape_state().status, TapeStatus::Connected);
}
impl RunRig {
    fn step(&self) {
        self.rig.tape.step();
        self.runtime.pump().unwrap();
        self.runtime.wake().unwrap();
    }
    fn connect(&self) {
        self.rig.tape.use_device(Some(DEVICE.into()));
        self.step();
        self.rig.push(LinkEvent::Advert(advert()));
        self.step();
    }
    fn stored(&self, key: &str) -> Option<serde_json::Value> {
        stored(&self.a, self.item, key)
    }
}

#[test]
fn mt5_c5d_item_sent_during_the_request_comes_after_sync_and_writes_nothing() {
    // The sink order, on the adapter alone.
    let mut script = Script::good();
    script.on_write = Some(LinkEvent::Notification {
        peer: PEER.into(),
        characteristic: COMM,
        value: tape_item(7, 1_205_000, 0),
    });
    let rig = Rig::new(script);
    rig.choose_and_see();
    rig.tape.step();
    assert_eq!(
        rig.events(),
        [
            "status Connecting".to_string(),
            "battery 82".into(),
            "sync".into(),
            format!("item {DEVICE} 00000007 1205000"),
        ]
    );

    // With a run on a ready Width step: the item is stored (inside the window) and writes
    // nothing; a press after the window writes.
    let mut script = Script::good();
    script.on_write = Some(LinkEvent::Notification {
        peer: PEER.into(),
        characteristic: COMM,
        value: tape_item(7, 1_205_000, 0),
    });
    let r = run_rig(script);
    r.connect();
    r.step();
    assert_eq!(r.stored("width"), None);
    r.a.clock.advance(2_000);
    r.step();
    r.rig.notify(COMM, tape_item(8, 905_000, 0));
    r.step();
    assert_eq!(r.stored("width"), Some(json!("91")));
}

#[test]
fn mt5_c6a_legacy_twin_then_item_gives_one_reading() {
    let r = run_rig(Script::good());
    r.connect();
    r.a.clock.advance(2_000);
    r.step();
    r.rig.notify(COMM, legacy());
    r.rig.notify(COMM, tape_item(7, 1_205_000, 0));
    r.step();
    assert_eq!(r.stored("width"), Some(json!("121")));
    assert_eq!(r.stored("depth"), None);
}

#[test]
fn mt5_c6b_disconnect_starts_the_fast_phase_and_keeps_the_run() {
    let r = run_rig(Script::good());
    r.connect();
    r.a.clock.advance(2_000);
    r.step();
    let before = r.runtime.snapshot().run;
    assert!(before.is_some());
    let calls = r.rig.calls().len();
    r.rig.push(LinkEvent::Disconnected(PEER.into()));
    r.step();
    // UCg (declared re-derivation): a run is open, so the adapter attends: it asks the system
    // first and shows `searching` (was `Reconnecting`, `[start_scan:<BATTERY>]`).
    assert_eq!(r.runtime.tape_state().status, TapeStatus::Searching);
    assert_eq!(
        r.rig.calls()[calls..],
        [
            format!("retrieve:{SYNC}"),
            format!("start_scan:{BATTERY_SERVICE}")
        ]
    );
    assert_eq!(r.runtime.snapshot().run, before);
}

#[test]
fn mt5_c6c_bluetooth_off_on_and_denied() {
    let rig = Rig::new(Script::good());
    rig.choose_and_see();
    let (calls, events) = (rig.calls().len(), rig.events().len());
    rig.push(LinkEvent::State(LinkState::PoweredOff));
    rig.tape.step();
    assert_eq!(
        rig.events()[events..],
        [needs(NeedsActionReason::BluetoothOff)]
    );
    // L28: a disconnect while Bluetooth is off changes nothing.
    rig.push(LinkEvent::Disconnected(PEER.into()));
    rig.tape.step();
    assert_eq!(
        rig.events()[events..],
        [needs(NeedsActionReason::BluetoothOff)]
    );
    assert_eq!(rig.calls()[calls..], [] as [String; 0]);
    rig.push(LinkEvent::State(LinkState::PoweredOn));
    rig.tape.step();
    assert_eq!(
        rig.events()[events..],
        [
            needs(NeedsActionReason::BluetoothOff),
            "status Reconnecting".into()
        ]
    );
    // UCg (AT.6, declared re-derivation): back on after off, the adapter re-reads the power and
    // forgets stale handles before the fast phase scans (was `[start_scan:<BATTERY>]`).
    assert_eq!(
        rig.calls()[calls..],
        [
            "power".to_string(),
            "forget".into(),
            format!("start_scan:{BATTERY_SERVICE}")
        ]
    );

    let tape = ReekonTape::manual(
        failing_factory(LinkError::PermissionDenied),
        Arc::new(ManualClock::new(0)),
    );
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = seen.clone();
    tape.start(Arc::new(move |event| kept.lock().unwrap().push(event)));
    tape.use_device(Some(DEVICE.into()));
    tape.step();
    tape.step();
    let names: Vec<String> = seen.lock().unwrap().iter().map(name).collect();
    assert_eq!(names, [needs(NeedsActionReason::BluetoothDenied)]);
}

#[test]
fn mt5_c6d_battery_notification_and_malformed_message() {
    let rig = Rig::new(Script::good());
    rig.choose_and_see();
    let events = rig.events().len();
    rig.notify(BATTERY_LEVEL, vec![0x40]);
    rig.notify(COMM, vec![0x0d, 0, 0, 0, 0x22, 0, 0]);
    rig.tape.step();
    assert_eq!(
        rig.events()[events..],
        ["battery 64", "malformed opcode=13 len=- hex=0d000000220000"]
    );
}

#[test]
fn mt5_c7a_bluetooth_link_is_made_lazily_and_reused() {
    let count = Arc::new(AtomicUsize::new(0));
    let script = Arc::new(Mutex::new(Script::good()));
    let tape = ReekonTape::manual(
        counting_factory(script, count.clone()),
        Arc::new(ManualClock::new(0)),
    );
    tape.start(Arc::new(|_| {}));
    tape.use_device(None);
    tape.step();
    tape.scan(false);
    tape.step();
    assert_eq!(count.load(Ordering::SeqCst), 0);
    tape.scan(true);
    tape.step();
    assert_eq!(count.load(Ordering::SeqCst), 1);
    tape.use_device(Some(DEVICE.into()));
    tape.step();
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn mt5_c7b_development_tape_only_in_a_debug_build() {
    use psm_integrations::measuring::{PortKind, port_kind};
    assert_eq!(port_kind(true, Some("1")), PortKind::Dev);
    assert_eq!(port_kind(true, None), PortKind::Reekon);
    assert_eq!(port_kind(false, Some("1")), PortKind::Reekon);
}
