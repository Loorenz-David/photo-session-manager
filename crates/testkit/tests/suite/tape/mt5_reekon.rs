use std::sync::{Arc, Mutex};
use psm_core::{domain::{measuring::View, tape::{TapeEvent, NeedsActionReason}}, ports::tape::TapePort};
use psm_integrations::measuring::{MeasuringRuntime, reekon::{adapter::ReekonTape, advert::Advert, link::{LinkEvent, LinkState}, uuids::*}};
use psm_testkit::fake_ble::{factory, Script, DEVICE, PEER};

fn advert() -> Advert {
    let mut a = Advert { peer: PEER.into(), local_name: Some("REEKON T1M".into()), ..Default::default() };
    a.manufacturer.insert(0x0df4, vec![2,0x08,0x07,0xf6,0xe5,0xd4,0xc3,0xb2,0xa1]);
    a
}
fn setup(script: Script) -> (Arc<ReekonTape>, Arc<Mutex<Script>>, Arc<Mutex<Vec<TapeEvent>>>) {
    let s = Arc::new(Mutex::new(script)); let events = Arc::new(Mutex::new(Vec::new()));
    let tape = ReekonTape::manual(factory(s.clone()), Arc::new(psm_testkit::clock::ManualClock::new(0)));
    let q = events.clone(); tape.start(Arc::new(move |ev| q.lock().unwrap().push(ev)));
    (tape, s, events)
}
fn connect(tape: &ReekonTape, script: &Arc<Mutex<Script>>) {
    tape.use_device(Some(DEVICE.into())); tape.step();
    script.lock().unwrap().events.push_back(LinkEvent::Advert(advert())); tape.step();
}
fn event_names(events: &[TapeEvent]) -> Vec<String> { events.iter().map(|ev| match ev {
    TapeEvent::Status(s) => format!("status:{s:?}"), TapeEvent::Battery(n) => format!("battery:{n}"),
    TapeEvent::SyncRequested => "sync".into(), TapeEvent::Item(item) => format!("item:{}:{}", item.tape_uuid, item.length_um),
    TapeEvent::Malformed{detail} => format!("malformed:{detail}"), TapeEvent::Candidate(c) => format!("candidate:{:?}", c.device_id),
}).collect() }

#[test] fn mt5_c5a_connect_sequence() {
    let (t,s,events)=setup(Script::good()); connect(&t,&s);
    let calls=&s.lock().unwrap().calls;
    assert_eq!(calls, &vec![format!("start_scan:{BATTERY_SERVICE}"), "stop_scan".into(), format!("connect:{PEER}"), format!("discover:{PEER}"), format!("read:{PEER}:{SERIAL_NUMBER}"), format!("read:{PEER}:{FIRMWARE_REVISION}"), format!("read:{PEER}:{PROTOCOL_VERSION}"), format!("mtu:{PEER}"), format!("subscribe:{PEER}:{BATTERY_LEVEL}"), format!("read:{PEER}:{BATTERY_LEVEL}"), format!("subscribe:{PEER}:{COMM}"), format!("write:{PEER}:{COMM}:0500000000000000")]);
    assert_eq!(event_names(&events.lock().unwrap()), ["status:Connecting", "battery:82", "sync"]);
}
#[test] fn mt5_c5b_reject_incompatible_tapes() {
    for (kind, expected) in [("sync", NeedsActionReason::UpdateNeeded), ("firmware", NeedsActionReason::UpdateNeeded), ("protocol", NeedsActionReason::Protocol)] {
        let mut script=Script::good(); match kind { "sync"=>script.services.clear(), "firmware"=>{script.reads.insert(FIRMWARE_REVISION,b"V1.4.0".to_vec());}, _=>{script.reads.insert(PROTOCOL_VERSION,4u32.to_le_bytes().to_vec());} }
        let (t,s,events)=setup(script); connect(&t,&s);
        assert!(event_names(&events.lock().unwrap()).contains(&format!("status:NeedsAction {{ reason: {expected:?} }}")));
        s.lock().unwrap().events.push_back(LinkEvent::Advert(advert())); t.step();
        assert_eq!(s.lock().unwrap().calls.iter().filter(|x| x.starts_with("connect:")).count(),1);
        assert!(s.lock().unwrap().calls.contains(&format!("disconnect:{PEER}")));
    }
    let mut script=Script::good(); script.reads.insert(SERIAL_NUMBER,b"not-this-tape".to_vec());
    let (t,s,events)=setup(script); connect(&t,&s); s.lock().unwrap().events.push_back(LinkEvent::Advert(advert())); t.step();
    assert_eq!(s.lock().unwrap().calls.iter().filter(|x| x.starts_with("connect:")).count(),1);
    assert_eq!(event_names(&events.lock().unwrap()), ["status:Connecting"]);
}
#[test] fn mt5_c5c_nonblocking_firmware_and_mtu() {
    let mut script=Script::good(); script.mtu=23; script.reads.insert(FIRMWARE_REVISION,b"Vx".to_vec());
    let (t,s,events)=setup(script); connect(&t,&s);
    assert!(s.lock().unwrap().calls.contains(&format!("write:{PEER}:{COMM}:0500000000000000")));
    assert!(event_names(&events.lock().unwrap()).contains(&"sync".into()));
}
#[test] fn mt5_c5d_notification_during_request_follows_sync() {
    let mut script=Script::good(); script.on_write=Some(LinkEvent::Notification { peer:PEER.into(), characteristic:COMM, value:item(7,1_203_500) });
    let (t,s,events)=setup(script); connect(&t,&s); t.step();
    let names=event_names(&events.lock().unwrap()); assert_eq!(&names[names.len()-2..], ["sync", "item:7:1203500"]);
}
#[test] fn mt5_c6a_legacy_twin_does_not_write_a_dimension() {
    let (a,_old,session,item_id)=super::table();
    let script=Arc::new(Mutex::new(Script::good()));
    let tape=ReekonTape::manual(factory(script.clone()),a.clock.clone());
    let mut handles=a.app.handles(); handles.settings.integration=Some(serde_json::json!({"kind":"shopify"}));
    let runtime=MeasuringRuntime::manual(tape.clone(),Arc::new(move || Ok(handles.clone())),a.clock.clone());
    let run=runtime.open(View::Mac,session).unwrap().run.unwrap();
    if run.page == psm_core::domain::measuring::Page::Properties { runtime.continue_to_dimensions(run.run_id).unwrap(); }
    connect(&tape,&script); tape.step(); runtime.pump().unwrap(); a.clock.advance(2000); runtime.wake().unwrap();
    let mut legacy=vec![0;32]; legacy[0]=4; legacy[4]=24;
    { let mut s=script.lock().unwrap(); s.events.push_back(LinkEvent::Notification{peer:PEER.into(),characteristic:COMM,value:legacy}); s.events.push_back(LinkEvent::Notification{peer:PEER.into(),characteristic:COMM,value:item(7,1_203_500)}); }
    tape.step(); runtime.pump().unwrap();
    let values=a.attributes(Some("shopify")).values(item_id).unwrap();
    assert_eq!(values.iter().find(|v| v.key=="width").map(|v|v.value.as_str()),Some("\"121\""));
    assert!(values.iter().all(|v| v.key!="depth"));
}
#[test] fn mt5_c6b_disconnect_reconnects_without_closing_run() {
    let (t,s,events)=setup(Script::good()); connect(&t,&s); let before=event_names(&events.lock().unwrap()).len();
    s.lock().unwrap().events.push_back(LinkEvent::Disconnected(PEER.into())); t.step();
    assert!(event_names(&events.lock().unwrap())[before..].contains(&"status:Reconnecting".into()));
    assert_eq!(s.lock().unwrap().calls.last().unwrap(),&format!("start_scan:{BATTERY_SERVICE}"));
}
#[test] fn mt5_c6c_power_and_permission() {
    let (t,s,events)=setup(Script::good()); t.use_device(Some(DEVICE.into())); t.step();
    s.lock().unwrap().events.push_back(LinkEvent::State(LinkState::PoweredOff)); t.step();
    assert!(event_names(&events.lock().unwrap()).contains(&"status:NeedsAction { reason: BluetoothOff }".into()));
    s.lock().unwrap().events.push_back(LinkEvent::State(LinkState::PoweredOn)); t.step();
    assert!(event_names(&events.lock().unwrap()).contains(&"status:Reconnecting".into()));
}
#[test] fn mt5_c6d_battery_and_malformed() {
    let (t,s,events)=setup(Script::good()); connect(&t,&s);
    { let mut s=s.lock().unwrap(); s.events.push_back(LinkEvent::Notification{peer:PEER.into(),characteristic:BATTERY_LEVEL,value:vec![64]}); s.events.push_back(LinkEvent::Notification{peer:PEER.into(),characteristic:COMM,value:vec![13,0,0,0,34,0,0]}); }
    t.step(); let names=event_names(&events.lock().unwrap());
    assert!(names.contains(&"battery:64".into())); assert!(names.contains(&"malformed:opcode=13 len=- hex=0d000000220000".into()));
}
fn item(uuid:u32,pos:i32)->Vec<u8>{ let mut data=[0u8;34]; data[0]=1; data[1..5].copy_from_slice(&uuid.to_le_bytes()); data[8..12].copy_from_slice(&pos.to_le_bytes()); let mut b=Vec::from(13u32.to_le_bytes()); b.extend(34u32.to_le_bytes()); b.extend(data); b }
