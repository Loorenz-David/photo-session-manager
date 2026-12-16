use crate::domain::tape::{
    DUPLICATE_MEMORY, NeedsActionReason, ReadingOrigin, SYNC_QUIET_MS, TapeStatus,
};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct DuplicateMemory {
    devices: HashMap<String, (VecDeque<u32>, HashSet<u32>)>,
}

impl DuplicateMemory {
    /// Returns true if this device and UUID pair was already observed.
    pub fn seen(&mut self, device: &str, uuid: u32) -> bool {
        let (order, keys) = self.devices.entry(device.to_owned()).or_default();
        if !keys.insert(uuid) {
            return true;
        }
        order.push_back(uuid);
        if order.len() > DUPLICATE_MEMORY
            && let Some(oldest) = order.pop_front()
        {
            keys.remove(&oldest);
        }
        false
    }
}

#[derive(Default)]
pub struct SyncWindow {
    end: Option<Instant>,
}

impl SyncWindow {
    pub fn open(&mut self, mono: Instant) {
        self.end = Some(mono + Duration::from_millis(SYNC_QUIET_MS as u64));
    }
    pub fn on_item(&mut self, mono: Instant) -> ReadingOrigin {
        if self.is_open(mono) {
            self.end = Some(mono + Duration::from_millis(SYNC_QUIET_MS as u64));
            ReadingOrigin::Stored
        } else {
            self.end = None;
            ReadingOrigin::Live
        }
    }
    pub fn is_open(&self, now: Instant) -> bool {
        self.end.is_some_and(|end| now < end)
    }
    pub fn end(&self) -> Option<Instant> {
        self.end
    }
    pub fn close(&mut self, now: Instant) -> bool {
        if self.end.is_some_and(|end| now >= end) {
            self.end = None;
            true
        } else {
            false
        }
    }
}

pub fn reading_id(device_id: &str, uuid: u32) -> String {
    format!("{device_id}:{uuid:08x}")
}

pub fn status_text(status: &TapeStatus) -> &'static str {
    match status {
        TapeStatus::Disconnected {
            reason: crate::domain::tape::DisconnectedReason::NotChosen,
        } => "No tape chosen — pick one in Settings › Tape",
        TapeStatus::Disconnected {
            reason: crate::domain::tape::DisconnectedReason::Away,
        } => "Tape away — press its button, or Reconnect tape",
        TapeStatus::Connecting => "Connecting…",
        TapeStatus::Syncing => "Loading tape memory…",
        TapeStatus::Connected => "Connected",
        TapeStatus::Reconnecting => "Reconnecting…",
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::BluetoothOff,
        } => "Turn Bluetooth on",
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::BluetoothDenied,
        } => {
            "Allow Bluetooth for Session Manager in System Settings › Privacy & Security › Bluetooth"
        }
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::KeyboardMode,
        } => "Switch the tape to APP in its Bluetooth menu",
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::UpdateNeeded,
        } => "Update the tape in REEKON's app",
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::Protocol,
        } => "This tape's software is newer than this app understands",
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::NotFound,
        } => "Not found — is another app connected?",
        TapeStatus::NeedsAction {
            reason: NeedsActionReason::ConnectFailed,
        } => "The tape would not connect — turn it off and on",
        TapeStatus::Searching => "Searching — press the tape's button",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tape::DisconnectedReason;
    #[test]
    fn duplicate_memory_evicts_oldest_per_device() {
        let mut memory = DuplicateMemory::default();
        for uuid in 1..=4_097 {
            assert!(!memory.seen("a", uuid));
        }
        assert!(memory.seen("a", 4_097));
        assert!(!memory.seen("a", 1));
        assert!(!memory.seen("b", 4_097));
    }
    #[test]
    fn sync_window_extends_and_closes_at_end() {
        let mut window = SyncWindow::default();
        let start = Instant::now();
        window.open(start);
        assert_eq!(
            window.on_item(start + Duration::from_millis(1_999)),
            ReadingOrigin::Stored
        );
        assert!(window.is_open(start + Duration::from_millis(3_998)));
        assert!(!window.is_open(start + Duration::from_millis(3_999)));
        assert_eq!(
            window.on_item(start + Duration::from_millis(3_999)),
            ReadingOrigin::Live
        );
        assert!(window.end().is_none());
    }
    #[test]
    fn ids_and_status_texts() {
        assert_eq!(
            reading_id("a1b2c3d4e5f60708", 42),
            "a1b2c3d4e5f60708:0000002a"
        );
        let cases = [
            (
                TapeStatus::Disconnected {
                    reason: DisconnectedReason::NotChosen,
                },
                "No tape chosen — pick one in Settings › Tape",
            ),
            (
                TapeStatus::Disconnected {
                    reason: DisconnectedReason::Away,
                },
                "Tape away — press its button, or Reconnect tape",
            ),
            (TapeStatus::Connecting, "Connecting…"),
            (TapeStatus::Syncing, "Loading tape memory…"),
            (TapeStatus::Connected, "Connected"),
            (TapeStatus::Reconnecting, "Reconnecting…"),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::BluetoothOff,
                },
                "Turn Bluetooth on",
            ),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::BluetoothDenied,
                },
                "Allow Bluetooth for Session Manager in System Settings › Privacy & Security › Bluetooth",
            ),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::KeyboardMode,
                },
                "Switch the tape to APP in its Bluetooth menu",
            ),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::UpdateNeeded,
                },
                "Update the tape in REEKON's app",
            ),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::Protocol,
                },
                "This tape's software is newer than this app understands",
            ),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::NotFound,
                },
                "Not found — is another app connected?",
            ),
            (
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::ConnectFailed,
                },
                "The tape would not connect — turn it off and on",
            ),
        ];
        for (status, expected) in cases {
            assert_eq!(status_text(&status), expected);
        }
    }

    /// UCg·C2(a): the book's words while the adapter attends (10I §Corrections 14).
    #[test]
    fn ucg_c2a_searching_text() {
        assert_eq!(
            status_text(&TapeStatus::Searching),
            "Searching — press the tape's button"
        );
    }

    /// UCg·C2(b): the wire name `searching` (D-R5), and back.
    #[test]
    fn ucg_c2b_searching_wire_name() {
        let state = crate::domain::tape::TapeState {
            status: TapeStatus::Searching,
            battery: None,
            name: None,
            device_id: None,
            note: None,
            text: status_text(&TapeStatus::Searching).into(),
        };
        let json = serde_json::to_value(&state).unwrap();
        assert_eq!(json["status"], "searching");
        let back: crate::domain::tape::TapeState = serde_json::from_value(json).unwrap();
        assert_eq!(back.status, TapeStatus::Searching);
    }
}
