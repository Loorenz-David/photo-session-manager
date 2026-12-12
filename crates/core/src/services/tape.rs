use crate::{
    domain::tape::{
        DisconnectedReason, Received, TapeCandidate, TapeEvent, TapeReading, TapeSettings,
        TapeState, TapeStatus,
    },
    mechanisms::tape::{DuplicateMemory, SyncWindow, reading_id, status_text},
};
use std::time::Instant;

pub struct TapeOutcome {
    pub reading: Option<TapeReading>,
    pub state_changed: bool,
    pub candidates_changed: bool,
    pub negative: bool,
}

pub struct TapeService {
    state: TapeState,
    candidates: Vec<TapeCandidate>,
    duplicates: DuplicateMemory,
    window: SyncWindow,
}

impl Default for TapeService {
    fn default() -> Self {
        Self::new()
    }
}

impl TapeService {
    pub fn new() -> Self {
        let status = TapeStatus::Disconnected {
            reason: DisconnectedReason::NotChosen,
        };
        Self {
            state: TapeState {
                status,
                battery: None,
                name: None,
                device_id: None,
                note: None,
                text: status_text(&status).into(),
            },
            candidates: Vec::new(),
            duplicates: DuplicateMemory::default(),
            window: SyncWindow::default(),
        }
    }
    pub fn state(&self) -> TapeState {
        self.state.clone()
    }
    pub fn candidates(&self) -> Vec<TapeCandidate> {
        self.candidates.clone()
    }
    pub fn next_deadline(&self) -> Option<Instant> {
        self.window.end()
    }
    pub fn set_chosen(&mut self, chosen: &TapeSettings) {
        self.state.device_id = chosen.device_id.clone();
        self.state.name = chosen.name.clone();
        if chosen.device_id.is_none() {
            self.set_status(TapeStatus::Disconnected {
                reason: DisconnectedReason::NotChosen,
            });
            self.state.battery = None;
        }
    }
    fn set_status(&mut self, status: TapeStatus) {
        if self.state.status != status {
            let wire = serde_json::to_value(status).unwrap_or_default();
            let name = wire.get("status").and_then(|v| v.as_str()).unwrap_or("");
            match wire.get("reason").and_then(|v| v.as_str()) {
                Some(reason) => tracing::info!("tape.status {name} reason={reason}"),
                None => tracing::info!("tape.status {name}"),
            }
        }
        self.state.status = status;
        self.state.text = status_text(&status).into();
    }
    pub fn advance(&mut self, now: Instant) -> bool {
        if self.window.close(now) {
            self.set_status(TapeStatus::Connected);
            true
        } else {
            false
        }
    }
    pub fn handle(&mut self, event: TapeEvent, received: Received) -> TapeOutcome {
        let before = self.state.clone();
        let mut outcome = TapeOutcome {
            reading: None,
            state_changed: false,
            candidates_changed: false,
            negative: false,
        };
        // Close before an item at exactly the deadline; it is live.
        self.advance(received.mono);
        match event {
            TapeEvent::SyncRequested => {
                self.window.open(received.mono);
                self.set_status(TapeStatus::Syncing);
            }
            TapeEvent::Status(status) => {
                if !(self.window.is_open(received.mono) && status == TapeStatus::Connected) {
                    self.set_status(status);
                }
            }
            TapeEvent::Battery(battery) => self.state.battery = Some(battery),
            TapeEvent::Candidate(candidate) => {
                let existing = self
                    .candidates
                    .iter()
                    .position(|c| c.device_id == candidate.device_id);
                match existing {
                    Some(index) if self.candidates[index] == candidate => {}
                    Some(index) => {
                        self.candidates[index] = candidate;
                        outcome.candidates_changed = true;
                    }
                    None => {
                        self.candidates.push(candidate);
                        outcome.candidates_changed = true;
                    }
                }
            }
            TapeEvent::Malformed { detail } => {
                tracing::warn!("tape.malformed {detail}");
                self.state.note = Some("A tape message could not be read".into());
            }
            TapeEvent::Item(item) => {
                let origin = self.window.on_item(received.mono);
                if item.length_um < 0 {
                    tracing::warn!(
                        "tape.refused device={} uuid={:08x} um={}",
                        item.device_id,
                        item.tape_uuid,
                        item.length_um
                    );
                    outcome.negative = true;
                } else if self.duplicates.seen(&item.device_id, item.tape_uuid) {
                    tracing::debug!(
                        "tape.duplicate device={} uuid={:08x}",
                        item.device_id,
                        item.tape_uuid
                    );
                } else {
                    self.state.note = None;
                    let reading = TapeReading {
                        reading_id: reading_id(&item.device_id, item.tape_uuid),
                        device_id: item.device_id,
                        length_um: item.length_um,
                        modes: item.flags,
                        received_at: received,
                        origin,
                    };
                    tracing::debug!(
                        "tape.reading device={} uuid={:08x} um={} origin={}",
                        reading.device_id,
                        item.tape_uuid,
                        reading.length_um,
                        match reading.origin {
                            crate::domain::tape::ReadingOrigin::Live => "live",
                            crate::domain::tape::ReadingOrigin::Stored => "stored",
                        }
                    );
                    outcome.reading = Some(reading);
                }
            }
        }
        outcome.state_changed = self.state != before;
        outcome
    }
}
