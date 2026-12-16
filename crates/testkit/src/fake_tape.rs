use psm_core::{
    domain::tape::{TapeCandidate, TapeCapabilities, TapeEvent, TapeItem, TapeModes, TapeStatus},
    ports::tape::{TapePort, TapeSink},
};
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TapeCall {
    UseDevice(Option<String>),
    Scan(bool),
    Reconnect,
    /// UCg: the runtime told the port whether a measuring run is open.
    Attend(bool),
}

#[derive(Default)]
pub struct FakeTape {
    sink: Mutex<Vec<TapeSink>>,
    calls: Mutex<Vec<TapeCall>>,
}

impl FakeTape {
    fn emit(&self, event: TapeEvent) {
        for sink in self.sink.lock().unwrap().iter() {
            sink(event.clone());
        }
    }
    pub fn item(&self, device_id: &str, uuid: u32, length_um: i64) {
        self.item_with(device_id, uuid, length_um, TapeModes::default());
    }
    pub fn item_with(&self, device_id: &str, uuid: u32, length_um: i64, flags: TapeModes) {
        self.emit(TapeEvent::Item(TapeItem {
            device_id: device_id.into(),
            tape_uuid: uuid,
            length_um,
            flags,
        }));
    }
    pub fn sync(&self) {
        self.emit(TapeEvent::SyncRequested);
    }
    pub fn status(&self, status: TapeStatus) {
        self.emit(TapeEvent::Status(status));
    }
    pub fn battery(&self, battery: u8) {
        self.emit(TapeEvent::Battery(battery));
    }
    pub fn malformed(&self, detail: &str) {
        self.emit(TapeEvent::Malformed {
            detail: detail.into(),
        });
    }
    pub fn candidate(&self, candidate: TapeCandidate) {
        self.emit(TapeEvent::Candidate(candidate));
    }
    pub fn burst(
        &self,
        device_id: &str,
        first_uuid: u32,
        n: u32,
        length_um: i64,
        gap_ms: i64,
        clock: &crate::clock::ManualClock,
    ) {
        for offset in 0..n {
            self.item(device_id, first_uuid + offset, length_um);
            if offset + 1 < n {
                clock.advance(gap_ms);
            }
        }
    }
    pub fn calls(&self) -> Vec<TapeCall> {
        self.calls.lock().unwrap().clone()
    }
}

impl TapePort for FakeTape {
    fn start(&self, sink: TapeSink) {
        self.sink.lock().unwrap().push(sink);
    }
    fn use_device(&self, device_id: Option<String>) {
        self.calls
            .lock()
            .unwrap()
            .push(TapeCall::UseDevice(device_id));
    }
    fn scan(&self, on: bool) {
        self.calls.lock().unwrap().push(TapeCall::Scan(on));
    }
    fn reconnect(&self) {
        self.calls.lock().unwrap().push(TapeCall::Reconnect);
    }
    fn attend(&self, on: bool) {
        self.calls.lock().unwrap().push(TapeCall::Attend(on));
    }
    fn capabilities(&self) -> TapeCapabilities {
        TapeCapabilities {
            marks_origin: false,
        }
    }
}
