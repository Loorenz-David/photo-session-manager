use psm_core::{
    domain::tape::{DisconnectedReason, TapeCapabilities, TapeEvent, TapeStatus},
    ports::tape::{TapePort, TapeSink},
};
use std::sync::Mutex;

#[derive(Default)]
pub struct NoTape {
    sink: Mutex<Option<TapeSink>>,
}

impl TapePort for NoTape {
    fn start(&self, sink: TapeSink) {
        *self.sink.lock().unwrap() = Some(sink);
    }
    fn use_device(&self, device_id: Option<String>) {
        if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink(TapeEvent::Status(TapeStatus::Disconnected {
                reason: if device_id.is_some() {
                    DisconnectedReason::Away
                } else {
                    DisconnectedReason::NotChosen
                },
            }));
        }
    }
    fn scan(&self, _on: bool) {}
    fn reconnect(&self) {}
    fn attend(&self, _on: bool) {}
    fn capabilities(&self) -> TapeCapabilities {
        TapeCapabilities {
            marks_origin: false,
        }
    }
}
