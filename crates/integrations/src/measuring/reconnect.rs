use std::time::{Duration, Instant};
use psm_core::domain::tape::{DisconnectedReason, NeedsActionReason, TapeStatus};

pub const FAST_PHASE_MS: u64 = 60_000;
pub const CONNECT_TIMEOUT_MS: u64 = 10_000;
pub const RETRY_MS: [u64; 4] = [1_000, 2_000, 4_000, 8_000];
pub const SLOW_EVERY_MS: u64 = 60_000;
pub const SLOW_SCAN_MS: u64 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyAction { ScanStart, ScanStop, Connect, Status(TapeStatus), None }

pub struct ReconnectPolicy {
    phase_start: Option<Instant>,
    fast_end: Option<Instant>,
    scan_until: Option<Instant>,
    next_scan: Option<Instant>,
    connect_at: Option<Instant>,
    attempts: usize,
    seen_in_phase: bool,
    ever_seen: bool,
    keyboard_seen: bool,
    scanning: bool,
    paused: bool,
    pending: Vec<PolicyAction>,
}
impl Default for ReconnectPolicy {
    fn default() -> Self { Self { phase_start: None, fast_end: None, scan_until: None, next_scan: None, connect_at: None, attempts: 0, seen_in_phase: false, ever_seen: false, keyboard_seen: false, scanning: false, paused: false, pending: Vec::new() } }
}
impl ReconnectPolicy {
    fn phase(&mut self, now: Instant) {
        self.phase_start = Some(now);
        self.fast_end = Some(now + Duration::from_millis(FAST_PHASE_MS));
        self.next_scan = Some(now);
        self.scan_until = Some(now + Duration::from_millis(FAST_PHASE_MS));
        self.connect_at = None; self.attempts = 0; self.seen_in_phase = false;
        self.keyboard_seen = false; self.paused = false;
        if self.scanning { self.scanning = false; self.pending.push(PolicyAction::ScanStop); }
    }
    pub fn on_disconnect(&mut self, now: Instant) { self.phase(now); }
    pub fn on_reconnect(&mut self, now: Instant) { self.phase(now); }
    pub fn on_seen(&mut self, now: Instant) {
        self.ever_seen = true; self.seen_in_phase = true;
        if !self.paused && self.phase_start.is_some_and(|s| now < s + Duration::from_millis(FAST_PHASE_MS)) && self.attempts == 0 { self.connect_at = Some(now); }
        if self.scanning { self.scanning = false; self.pending.push(PolicyAction::ScanStop); }
    }
    pub fn on_connect_failed(&mut self, now: Instant) {
        if self.attempts >= 5 { self.paused = true; self.connect_at = None; self.pending.push(PolicyAction::Status(TapeStatus::NeedsAction { reason: NeedsActionReason::ConnectFailed })); }
        else if let Some(start) = self.phase_start {
            let at = now + Duration::from_millis(RETRY_MS[self.attempts - 1]);
            if at < start + Duration::from_millis(FAST_PHASE_MS) { self.connect_at = Some(at); }
            else { self.connect_at = None; }
        }
    }
    pub fn on_connected(&mut self) { self.paused = true; self.phase_start = None; self.fast_end = None; self.connect_at = None; self.next_scan = None; self.scan_until = None; self.scanning = false; self.pending.clear(); }
    pub fn on_keyboard_seen(&mut self, _now: Instant) { self.keyboard_seen = true; self.pending.push(PolicyAction::Status(TapeStatus::NeedsAction { reason: NeedsActionReason::KeyboardMode })); }
    pub fn next_deadline(&self) -> Option<Instant> { [self.connect_at, self.next_scan, self.scan_until, self.fast_end].into_iter().flatten().min() }
    pub fn next(&mut self, now: Instant) -> PolicyAction {
        if !self.pending.is_empty() { return self.pending.remove(0); }
        if self.paused { return PolicyAction::None; }
        if self.connect_at.is_some_and(|at| at <= now) {
            self.connect_at = None; self.attempts += 1; self.keyboard_seen = false;
            return PolicyAction::Connect;
        }
        if self.scanning && self.scan_until.is_some_and(|end| end <= now) {
            self.scanning = false; self.scan_until = None;
            return PolicyAction::ScanStop;
        }
        if self.fast_end.is_some_and(|end| end <= now) {
            let end = self.fast_end.take().unwrap();
            self.next_scan = Some(end + Duration::from_millis(SLOW_EVERY_MS));
            self.scan_until = None;
            let status = if self.keyboard_seen { TapeStatus::NeedsAction { reason: NeedsActionReason::KeyboardMode } }
                else if self.seen_in_phase { TapeStatus::NeedsAction { reason: NeedsActionReason::ConnectFailed } }
                else if self.ever_seen { TapeStatus::Disconnected { reason: DisconnectedReason::Away } }
                else { TapeStatus::NeedsAction { reason: NeedsActionReason::NotFound } };
            return PolicyAction::Status(status);
        }
        if self.next_scan.is_some_and(|at| at <= now) {
            let at = self.next_scan.take().unwrap();
            if self.fast_end.is_none() {
                self.scan_until = Some(at + Duration::from_millis(SLOW_SCAN_MS));
                self.next_scan = Some(at + Duration::from_millis(SLOW_EVERY_MS));
            }
            self.scanning = true; return PolicyAction::ScanStart;
        }
        PolicyAction::None
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn mt5_c4a_five_attempts() {
        let t = Instant::now(); let mut p = ReconnectPolicy::default(); p.on_disconnect(t);
        assert_eq!(p.next(t), PolicyAction::ScanStart);
        p.on_seen(t + Duration::from_secs(3)); assert_eq!(p.next(t), PolicyAction::ScanStop);
        let at = [3,4,6,10,18];
        for (i, secs) in at.into_iter().enumerate() {
            let now = t + Duration::from_secs(secs);
            assert_eq!(p.next(now), PolicyAction::Connect);
            p.on_connect_failed(now);
            if i == 4 { assert_eq!(p.next(now), PolicyAction::Status(TapeStatus::NeedsAction { reason: NeedsActionReason::ConnectFailed })); }
        }
        assert_eq!(p.next(t + Duration::from_secs(59)), PolicyAction::None);
    }
    #[test] fn mt5_c4b_scan_phases() {
        let t = Instant::now();
        for ever in [false, true] {
            let mut p = ReconnectPolicy::default(); if ever { p.on_seen(t); } p.on_disconnect(t);
            assert_eq!(p.next(t), PolicyAction::ScanStart);
            assert_eq!(p.next(t + Duration::from_secs(60)), PolicyAction::ScanStop);
            assert_eq!(p.next(t + Duration::from_secs(60)), PolicyAction::Status(if ever { TapeStatus::Disconnected { reason: DisconnectedReason::Away } } else { TapeStatus::NeedsAction { reason: NeedsActionReason::NotFound } }));
            for minute in 2..=10 {
                let start = t + Duration::from_secs(minute * 60);
                assert_eq!(p.next(start), PolicyAction::ScanStart);
                assert_eq!(p.next(start + Duration::from_secs(10)), PolicyAction::ScanStop);
            }
        }
    }
    #[test] fn mt5_c4c_reconnect_and_keyboard() {
        let t = Instant::now(); let mut p = ReconnectPolicy::default(); p.on_disconnect(t); p.next(t);
        p.on_keyboard_seen(t + Duration::from_secs(1));
        assert_eq!(p.next(t), PolicyAction::Status(TapeStatus::NeedsAction { reason: NeedsActionReason::KeyboardMode }));
        p.next(t + Duration::from_secs(60));
        assert_eq!(p.next(t + Duration::from_secs(60)), PolicyAction::Status(TapeStatus::NeedsAction { reason: NeedsActionReason::KeyboardMode }));
        for minute in 2..=6 { let s=t+Duration::from_secs(minute*60); assert_eq!(p.next(s), PolicyAction::ScanStart); assert_eq!(p.next(s+Duration::from_secs(10)), PolicyAction::ScanStop); }
        p.on_reconnect(t + Duration::from_secs(420)); assert_eq!(p.next(t + Duration::from_secs(420)), PolicyAction::ScanStart);
    }
}
