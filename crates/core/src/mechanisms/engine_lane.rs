//! MC-ND15 §1–§4: the engine lane's queue and its memory admission (book `10M`).
use crate::domain::develop::{LanePurpose, LaneRequest};
use std::collections::HashMap;

/// M-ND6's "4 GB" for the engine's peak memory.
pub const ENGINE_MEMORY_BUDGET: u64 = 4_000_000_000;

/// Bytes per pixel counted for the engine's own render: Core Image's working buffers in half
/// float (RGBAh, 8 bytes a pixel) with its intermediates. IP11 measured 3.95 GB for two
/// full-resolution 16-bit encodes and two previews, so one full-resolution render with its copy
/// is about 2 GB, near 32 bytes a pixel on 9504 × 6336.
const ENGINE_RENDER_BYTES_PER_PIXEL: u64 = 28;
/// The one 16-bit RGBA copy the output path may hold besides the engine's render (MC-ND15 §4).
const COPY_16_BIT_BYTES_PER_PIXEL: u64 = 8;

/// MC-ND15 §4: a render's estimated peak = pixels × bytes per pixel, counting the engine's own
/// render and one 16-bit copy.
pub fn estimate_peak_bytes(width: u32, height: u32) -> u64 {
    u64::from(width)
        * u64::from(height)
        * (ENGINE_RENDER_BYTES_PER_PIXEL + COPY_16_BIT_BYTES_PER_PIXEL)
}

/// MC-ND15 §4: a request is admitted only when the engine stays within the budget with it.
pub fn admits(in_flight_bytes: u64, next_bytes: u64) -> bool {
    in_flight_bytes.saturating_add(next_bytes) <= ENGINE_MEMORY_BUDGET
}

/// MC-ND15 §1's strict order.
fn rank(purpose: LanePurpose) -> u8 {
    match purpose {
        LanePurpose::Interactive => 0,
        LanePurpose::VisiblePreview => 1,
        LanePurpose::ArrivalDevelop => 2,
        LanePurpose::StudioCleanup => 3,
        LanePurpose::Output => 4,
        LanePurpose::Background => 5,
    }
}

fn latest_wins(purpose: LanePurpose) -> bool {
    matches!(
        purpose,
        LanePurpose::Interactive | LanePurpose::VisiblePreview
    )
}

/// The lane's queue: which request is next (§1), latest wins (§2), durable work kept (§3).
#[derive(Default)]
pub struct LaneQueue {
    entries: Vec<(u64, LaneRequest)>,
    next_seq: u64,
    /// The newest render key pushed for each `(photo_id, purpose)` that latest-wins covers.
    current: HashMap<(i64, LanePurpose), String>,
}

impl LaneQueue {
    /// §2: a request for `interactive` or `visible_preview` replaces any queued request of the
    /// same `(photo_id, purpose)` and becomes that pair's current key. Durable requests are
    /// never dropped (§3).
    pub fn push(&mut self, request: LaneRequest) {
        if !request.durable && latest_wins(request.purpose) {
            let pair = (request.photo_id, request.purpose);
            self.entries
                .retain(|(_, queued)| queued.durable || (queued.photo_id, queued.purpose) != pair);
            self.current.insert(pair, request.render_key.clone());
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.entries.push((seq, request));
    }

    /// §1: the highest purpose first; within `visible_preview` the display order given with the
    /// request (a request without one after those with one), first-in first-out otherwise.
    pub fn take_next(&mut self) -> Option<LaneRequest> {
        let index = self
            .entries
            .iter()
            .enumerate()
            .min_by_key(|(_, (seq, request))| {
                let within = if request.purpose == LanePurpose::VisiblePreview {
                    request.display_index.map_or(u64::MAX, |i| i as u64)
                } else {
                    *seq
                };
                (rank(request.purpose), within, *seq)
            })
            .map(|(index, _)| index)?;
        Some(self.entries.remove(index).1)
    }

    /// §2: whether a finished result for this key may be shown or committed. Purposes latest-wins
    /// does not cover are always current.
    pub fn is_current(&self, photo_id: i64, purpose: LanePurpose, key: &str) -> bool {
        if !latest_wins(purpose) {
            return true;
        }
        self.current
            .get(&(photo_id, purpose))
            .is_none_or(|current| current == key)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
