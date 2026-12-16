use serde::{Deserialize, Serialize};
use std::time::Instant;

pub const SYNC_QUIET_MS: i64 = 2_000;
pub const DUPLICATE_MEMORY: usize = 4_096;
pub const REVIEW_PAUSE_MS: i64 = 500;
pub const PHONE_VIEW_GRACE_MS: i64 = 60_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapeModes {
    pub relative: bool,
    pub center: bool,
    pub from_back: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadingOrigin {
    Live,
    Stored,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Received {
    #[serde(skip, default = "Instant::now")]
    pub mono: Instant,
    pub wall_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TapeReading {
    pub device_id: String,
    pub reading_id: String,
    pub length_um: i64,
    pub modes: TapeModes,
    pub received_at: Received,
    pub origin: ReadingOrigin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TapeItem {
    pub device_id: String,
    pub tape_uuid: u32,
    pub length_um: i64,
    pub flags: TapeModes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapeCandidate {
    pub device_id: Option<String>,
    pub name: String,
    pub model: Option<String>,
    pub battery: Option<u8>,
    pub keyboard_mode: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisconnectedReason {
    NotChosen,
    Away,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NeedsActionReason {
    BluetoothOff,
    BluetoothDenied,
    KeyboardMode,
    UpdateNeeded,
    Protocol,
    NotFound,
    ConnectFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum TapeStatus {
    Disconnected {
        reason: DisconnectedReason,
    },
    Connecting,
    Syncing,
    Connected,
    Reconnecting,
    NeedsAction {
        reason: NeedsActionReason,
    },
    /// UCg (10I §Corrections 14): the adapter attends while a measuring run is open and has not
    /// reached the tape yet.
    Searching,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapeState {
    #[serde(flatten)]
    pub status: TapeStatus,
    pub battery: Option<u8>,
    pub name: Option<String>,
    pub device_id: Option<String>,
    pub note: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapeSettings {
    pub device_id: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone)]
pub enum TapeEvent {
    Candidate(TapeCandidate),
    Status(TapeStatus),
    Battery(u8),
    SyncRequested,
    Item(TapeItem),
    Malformed { detail: String },
}

#[derive(Debug, Clone, Copy)]
pub struct TapeCapabilities {
    pub marks_origin: bool,
}
