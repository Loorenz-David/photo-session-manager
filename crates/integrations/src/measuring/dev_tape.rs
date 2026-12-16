use psm_core::{
    domain::tape::{
        DisconnectedReason, TapeCandidate, TapeCapabilities, TapeEvent, TapeItem, TapeModes,
        TapeStatus,
    },
    ports::tape::{TapePort, TapeSink},
};
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};

pub const DEV_ID: &str = "00000000000000d1";

#[derive(Default)]
pub struct DevTape {
    sink: Mutex<Option<TapeSink>>,
    next: AtomicU32,
}

impl DevTape {
    fn emit(&self, event: TapeEvent) {
        if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink(event);
        }
    }
    pub fn press(&self, length_um: i64, stored: bool) {
        if stored {
            self.emit(TapeEvent::SyncRequested);
        }
        self.emit(TapeEvent::Item(TapeItem {
            device_id: DEV_ID.into(),
            tape_uuid: self.next.fetch_add(1, Ordering::SeqCst) + 1,
            length_um,
            flags: TapeModes::default(),
        }));
    }
}

impl TapePort for DevTape {
    fn start(&self, sink: TapeSink) {
        *self.sink.lock().unwrap() = Some(sink);
    }
    fn use_device(&self, device_id: Option<String>) {
        if device_id.is_some() {
            self.emit(TapeEvent::Status(TapeStatus::Connected));
            self.emit(TapeEvent::Battery(100));
        } else {
            self.emit(TapeEvent::Status(TapeStatus::Disconnected {
                reason: DisconnectedReason::NotChosen,
            }));
        }
    }
    fn scan(&self, on: bool) {
        if on {
            self.emit(TapeEvent::Candidate(TapeCandidate {
                device_id: Some(DEV_ID.into()),
                name: "Development tape".into(),
                model: Some("T1M 16 ft".into()),
                battery: Some(100),
                keyboard_mode: false,
            }));
        }
    }
    fn reconnect(&self) {
        self.emit(TapeEvent::Status(TapeStatus::Reconnecting));
        self.emit(TapeEvent::Status(TapeStatus::Connected));
    }
    /// The development tape is always connected: nothing to attend.
    fn attend(&self, _on: bool) {}
    fn capabilities(&self) -> TapeCapabilities {
        TapeCapabilities {
            marks_origin: false,
        }
    }
}
