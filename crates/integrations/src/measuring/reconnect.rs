//! The reconnect policy of book 10I MC-MT5 (D42), pure over `Instant`s: the adapter feeds it
//! `clock.mono()` and what the link reports, and performs the actions it returns.
//!
//! - A **fast phase** starts on a disconnect, on Reconnect tape and when a tape is chosen: it
//!   scans (Battery 0x180F filter, the adapter's) for at most `FAST_PHASE_MS`. At the first
//!   sighting of the chosen tape the scan stops and an attempt starts at once; a failed attempt
//!   (reported at the attempt's instant) is retried after `RETRY_MS[i]`; 5 attempts in all, then
//!   `needs_action · connect_failed` at once. No attempt starts at or after the phase's end.
//! - The phase ends at `start + FAST_PHASE_MS`: a phase that saw the tape ends in
//!   `connect_failed`; one that saw only a keyboard-mode advertiser in `keyboard_mode`; one that
//!   saw nothing in `disconnected · away` when the tape was seen since start, else
//!   `needs_action · not_found`.
//! - Then a **slow phase**: a `SLOW_SCAN_MS` scan starting at `fast_end + k × SLOW_EVERY_MS`
//!   (k ≥ 1). A sighting of the chosen tape in the slow phase starts a new fast phase at once.
//! - `keyboard_mode` shows from a keyboard-mode sighting until the next connect attempt or the
//!   next phase start.
//! - **Attending** (UCg, book 10I §Corrections 14, master plan uc_review §5 AT): while a measuring
//!   run is open the adapter sets `set_attending(true)`. The policy then uses an **attend phase**
//!   instead of the fast and slow phases: it first asks for a tape the system holds connected
//!   (`Retrieve`), scans whenever no attempt runs, starts an attempt at the first sighting, and
//!   after the k-th failure retries after `ATTEND_RETRY_MS[min(k, 4) − 1]` (then every
//!   `ATTEND_RETRY_EVERY_MS`), showing `searching` between attempts and never `away`,
//!   `not_found` or `connect_failed`. `set_attending(false)` returns to the slow phase anchored
//!   at that instant. Not attending, every path above is unchanged.
use psm_core::domain::tape::{DisconnectedReason, NeedsActionReason, TapeStatus};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub const FAST_PHASE_MS: u64 = 60_000;
pub const CONNECT_TIMEOUT_MS: u64 = 10_000;
pub const RETRY_MS: [u64; 4] = [1_000, 2_000, 4_000, 8_000];
pub const SLOW_EVERY_MS: u64 = 60_000;
pub const SLOW_SCAN_MS: u64 = 10_000;
/// The first attempt at sight and one after each retry wait.
pub const MAX_ATTEMPTS: usize = 1 + RETRY_MS.len();
/// Attend phase: the wait after the k-th failed attempt, k = 1…4 (AT.2).
pub const ATTEND_RETRY_MS: [u64; 4] = [1_000, 2_000, 4_000, 8_000];
/// Attend phase: the wait after every later failed attempt (AT.2, D-R6).
pub const ATTEND_RETRY_EVERY_MS: u64 = 8_000;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// What the adapter does next. `Wait` = nothing is due now (see `next_deadline`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyAction {
    /// Ask the system for a chosen tape it still holds connected (AT.1); a returned peer is
    /// reported back with `on_seen`.
    Retrieve,
    StartScan,
    StopScan,
    Connect,
    Status(TapeStatus),
    Wait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// No tape to look for (none chosen, a blocking fault, Bluetooth off or denied).
    Idle,
    Fast {
        end: Instant,
    },
    Slow {
        anchor: Instant,
        k: u32,
    },
    Connected,
    /// A measuring run is open: look for the tape until it connects (AT.2).
    Attend,
}

#[derive(Debug)]
pub struct ReconnectPolicy {
    phase: Phase,
    pending: VecDeque<PolicyAction>,
    scanning: bool,
    slow_scan_until: Option<Instant>,
    connect_at: Option<Instant>,
    attempts: usize,
    failed: bool,
    seen_in_phase: bool,
    keyboard_in_phase: bool,
    /// The status this policy last emitted in the current phase (none after an attempt starts).
    shown: Option<TapeStatus>,
    ever_seen: bool,
    ever_before_sight: bool,
    /// A measuring run is open (`set_attending`); kept across `stop()` (AT.1 v2).
    attending: bool,
    /// Failed attempts since the attend phase began (AT.2's k).
    attend_failures: u32,
}

impl Default for ReconnectPolicy {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            pending: VecDeque::new(),
            scanning: false,
            slow_scan_until: None,
            connect_at: None,
            attempts: 0,
            failed: false,
            seen_in_phase: false,
            keyboard_in_phase: false,
            shown: None,
            ever_seen: false,
            ever_before_sight: false,
            attending: false,
            attend_failures: 0,
        }
    }
}

impl ReconnectPolicy {
    fn start_phase(&mut self, now: Instant, scan: bool) {
        self.phase = Phase::Fast {
            end: now + ms(FAST_PHASE_MS),
        };
        self.pending.clear();
        self.slow_scan_until = None;
        self.connect_at = None;
        self.attempts = 0;
        self.failed = false;
        self.seen_in_phase = false;
        self.keyboard_in_phase = false;
        self.shown = None;
        if scan {
            self.scanning = true;
            self.pending.push_back(PolicyAction::StartScan);
        }
    }
    fn stop_scanning(&mut self) {
        if self.scanning {
            self.scanning = false;
            self.pending.push_back(PolicyAction::StopScan);
        }
    }
    fn show(&mut self, status: TapeStatus) {
        if self.shown != Some(status) {
            self.shown = Some(status);
            self.pending.push_back(PolicyAction::Status(status));
        }
    }
    /// AT.1: the attend phase begins: ask the system first, show `searching`, scan unless the
    /// scan already runs; k restarts at 0 and a pending attempt is dropped (L10).
    fn enter_attend(&mut self) {
        self.phase = Phase::Attend;
        self.pending.clear();
        self.slow_scan_until = None;
        self.connect_at = None;
        self.attempts = 0;
        self.attend_failures = 0;
        self.failed = false;
        self.seen_in_phase = false;
        self.keyboard_in_phase = false;
        self.shown = None;
        self.pending.push_back(PolicyAction::Retrieve);
        self.show(TapeStatus::Searching);
        self.start_scanning();
    }
    fn start_scanning(&mut self) {
        if !self.scanning {
            self.scanning = true;
            self.pending.push_back(PolicyAction::StartScan);
        }
    }
    /// A measuring run opened (`true`) or the last one closed (`false`) (AT.1, AT.4).
    pub fn set_attending(&mut self, on: bool, now: Instant) {
        if self.attending == on {
            return;
        }
        self.attending = on;
        match (on, self.phase) {
            // Idle: nothing to look for (no tape, Bluetooth off, a fault); Connected: nothing to
            // do. Both only remember the flag.
            (_, Phase::Idle | Phase::Connected) => {}
            (true, Phase::Fast { .. } | Phase::Slow { .. }) => self.enter_attend(),
            (false, Phase::Attend) => {
                self.phase = Phase::Slow { anchor: now, k: 1 };
                self.connect_at = None;
                self.slow_scan_until = None;
                self.stop_scanning();
                self.show(if self.ever_seen {
                    TapeStatus::Disconnected {
                        reason: DisconnectedReason::Away,
                    }
                } else {
                    TapeStatus::NeedsAction {
                        reason: NeedsActionReason::NotFound,
                    }
                });
            }
            (true, Phase::Attend) | (false, Phase::Fast { .. } | Phase::Slow { .. }) => {}
        }
    }
    /// Whether a measuring run is open (the last `set_attending`).
    pub fn attending(&self) -> bool {
        self.attending
    }
    /// A fast phase that is still scanning and has neither seen the tape nor failed (AT.1 v3:
    /// `attend(true)` then re-reads nothing).
    pub fn fast_searching(&self) -> bool {
        matches!(self.phase, Phase::Fast { .. })
            && self.scanning
            && !self.seen_in_phase
            && !self.failed
            && self.attempts == 0
            && self.connect_at.is_none()
    }
    /// The platform reported the connected tape gone: a fast phase (the attend phase while
    /// attending, AT.3).
    pub fn on_disconnect(&mut self, now: Instant) {
        if self.attending {
            self.enter_attend();
        } else {
            self.start_phase(now, true);
        }
    }
    /// Reconnect tape, a tape chosen, Bluetooth back on: a fast phase at once (the attend phase
    /// while attending, AT.1 v2).
    pub fn on_reconnect(&mut self, now: Instant) {
        if self.attending {
            self.enter_attend();
        } else {
            self.start_phase(now, true);
        }
    }
    /// The chosen tape advertised (or the system returned it, AT.1).
    pub fn on_seen(&mut self, now: Instant) {
        if self.phase == Phase::Attend {
            // AT.2: an attempt at once unless one is already due; a sighting during the wait
            // does not bring it forward.
            if self.connect_at.is_none() {
                self.ever_before_sight = self.ever_seen;
                self.seen_in_phase = true;
                self.connect_at = Some(now);
                self.stop_scanning();
            }
            self.ever_seen = true;
            return;
        }
        match self.phase {
            Phase::Idle | Phase::Connected | Phase::Attend => return,
            Phase::Slow { .. } => {
                // A returning tape: a new fast phase whose first attempt is this sighting.
                let scanning = self.scanning;
                self.start_phase(now, false);
                self.scanning = scanning;
            }
            Phase::Fast { .. } => {}
        }
        let Phase::Fast { end } = self.phase else {
            return;
        };
        if now >= end || self.failed || self.attempts > 0 || self.connect_at.is_some() {
            self.ever_seen = true;
            return;
        }
        self.ever_before_sight = self.ever_seen;
        self.ever_seen = true;
        self.seen_in_phase = true;
        self.connect_at = Some(now);
        self.stop_scanning();
    }
    /// An attempt failed; `now` is the instant the attempt started (MT5 L2).
    pub fn on_connect_failed(&mut self, now: Instant) {
        if self.phase == Phase::Attend {
            // AT.2: the next attempt after 1, 2, 4, 8 s, then every 8 s; scan while waiting.
            self.attend_failures += 1;
            let k = self.attend_failures as usize;
            let wait = if k <= ATTEND_RETRY_MS.len() {
                ATTEND_RETRY_MS[k - 1]
            } else {
                ATTEND_RETRY_EVERY_MS
            };
            self.connect_at = Some(now + ms(wait));
            self.show(TapeStatus::Searching);
            self.start_scanning();
            return;
        }
        let Phase::Fast { end } = self.phase else {
            return;
        };
        if self.attempts >= MAX_ATTEMPTS {
            self.failed = true;
            self.connect_at = None;
            self.show(TapeStatus::NeedsAction {
                reason: NeedsActionReason::ConnectFailed,
            });
            return;
        }
        let at = now + ms(RETRY_MS[self.attempts.saturating_sub(1)]);
        // No attempt starts at or after the phase's end; the end then reports connect_failed.
        self.connect_at = (at < end).then_some(at);
    }
    /// The attempt reached a tape whose Serial Number is not the chosen device id: treated as
    /// not seen (the attempt does not count) and the phase scans on.
    pub fn on_serial_mismatch(&mut self, now: Instant) {
        if self.phase == Phase::Attend {
            // Not the tape: the attempt does not count; search on.
            self.connect_at = None;
            self.seen_in_phase = false;
            self.ever_seen = self.ever_before_sight;
            self.show(TapeStatus::Searching);
            self.start_scanning();
            return;
        }
        let Phase::Fast { end } = self.phase else {
            return;
        };
        self.attempts = self.attempts.saturating_sub(1);
        self.connect_at = None;
        self.seen_in_phase = false;
        self.ever_seen = self.ever_before_sight;
        if now < end && !self.scanning {
            self.scanning = true;
            self.pending.push_back(PolicyAction::StartScan);
        }
    }
    pub fn on_connected(&mut self) {
        self.phase = Phase::Connected;
        self.pending.clear();
        self.scanning = false;
        self.slow_scan_until = None;
        self.connect_at = None;
        self.shown = None;
        self.ever_seen = true;
    }
    /// A keyboard-mode advertiser (MC-MT13) was seen while looking for the tape.
    pub fn on_keyboard_seen(&mut self, _now: Instant) {
        if matches!(self.phase, Phase::Idle | Phase::Connected) {
            return;
        }
        self.keyboard_in_phase = true;
        self.show(TapeStatus::NeedsAction {
            reason: NeedsActionReason::KeyboardMode,
        });
    }
    /// Nothing to look for any more (forget, a blocking fault, Bluetooth off or denied).
    pub fn stop(&mut self) {
        self.phase = Phase::Idle;
        self.pending.clear();
        self.slow_scan_until = None;
        self.connect_at = None;
        self.shown = None;
        self.stop_scanning();
    }
    /// Whether the policy wants the link to scan.
    pub fn wants_scan(&self) -> bool {
        self.scanning
    }
    /// The next instant at which `next` has something to do (`None`: only an input can change it).
    pub fn next_deadline(&self) -> Option<Instant> {
        match self.phase {
            Phase::Fast { end } => Some(self.connect_at.map_or(end, |at| at.min(end))),
            Phase::Slow { anchor, k } => Some(
                self.slow_scan_until
                    .unwrap_or(anchor + ms(SLOW_EVERY_MS) * k),
            ),
            Phase::Attend => self.connect_at,
            Phase::Idle | Phase::Connected => None,
        }
    }
    /// The next due action at `now`; call until it answers `Wait`.
    pub fn next(&mut self, now: Instant) -> PolicyAction {
        if let Some(action) = self.pending.pop_front() {
            return action;
        }
        match self.phase {
            Phase::Fast { end } if now >= end => {
                self.phase = Phase::Slow { anchor: end, k: 1 };
                self.connect_at = None;
                self.stop_scanning();
                let status = if self.seen_in_phase {
                    TapeStatus::NeedsAction {
                        reason: NeedsActionReason::ConnectFailed,
                    }
                } else if self.keyboard_in_phase {
                    TapeStatus::NeedsAction {
                        reason: NeedsActionReason::KeyboardMode,
                    }
                } else if self.ever_seen {
                    TapeStatus::Disconnected {
                        reason: DisconnectedReason::Away,
                    }
                } else {
                    TapeStatus::NeedsAction {
                        reason: NeedsActionReason::NotFound,
                    }
                };
                self.show(status);
                self.next(now)
            }
            Phase::Fast { .. } => match self.connect_at {
                Some(at) if at <= now => {
                    self.connect_at = None;
                    self.attempts += 1;
                    self.shown = None;
                    PolicyAction::Connect
                }
                _ => PolicyAction::Wait,
            },
            Phase::Slow { anchor, mut k } => {
                if let Some(until) = self.slow_scan_until {
                    if until <= now {
                        self.slow_scan_until = None;
                        self.scanning = false;
                        return PolicyAction::StopScan;
                    }
                    return PolicyAction::Wait;
                }
                if anchor + ms(SLOW_EVERY_MS) * k > now {
                    return PolicyAction::Wait;
                }
                while anchor + ms(SLOW_EVERY_MS) * k <= now {
                    k += 1;
                }
                self.phase = Phase::Slow { anchor, k };
                self.slow_scan_until = Some(now + ms(SLOW_SCAN_MS));
                self.scanning = true;
                PolicyAction::StartScan
            }
            Phase::Attend => match self.connect_at {
                Some(at) if at <= now => {
                    // The scan of the wait stops before the attempt.
                    if self.scanning {
                        self.scanning = false;
                        return PolicyAction::StopScan;
                    }
                    self.connect_at = None;
                    self.shown = None;
                    PolicyAction::Connect
                }
                _ => PolicyAction::Wait,
            },
            Phase::Idle | Phase::Connected => PolicyAction::Wait,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PolicyAction::*;

    fn needs(reason: NeedsActionReason) -> PolicyAction {
        Status(TapeStatus::NeedsAction { reason })
    }
    fn away() -> PolicyAction {
        Status(TapeStatus::Disconnected {
            reason: DisconnectedReason::Away,
        })
    }
    /// Every action from `from` up to and including `to`, stepping from deadline to deadline,
    /// as (seconds after `t0`, action). `on_connect` answers each attempt.
    fn trace(
        p: &mut ReconnectPolicy,
        t0: Instant,
        from: u64,
        to: u64,
        mut on_connect: impl FnMut(&mut ReconnectPolicy, Instant),
    ) -> Vec<(f64, PolicyAction)> {
        let mut out = Vec::new();
        let mut now = t0 + ms(from * 1000);
        let end = t0 + ms(to * 1000);
        loop {
            loop {
                let action = p.next(now);
                if action == Wait {
                    break;
                }
                out.push(((now - t0).as_millis() as f64 / 1000.0, action.clone()));
                if action == Connect {
                    on_connect(p, now);
                }
            }
            match p.next_deadline() {
                Some(at) if at <= end => now = at.max(now),
                _ => break,
            }
        }
        out
    }
    fn fail(p: &mut ReconnectPolicy, at: Instant) {
        p.on_connect_failed(at);
    }

    #[test]
    fn mt5_c4a_five_attempts_then_connect_failed() {
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.on_connected();
        p.on_disconnect(t);
        assert_eq!(trace(&mut p, t, 0, 2, fail), vec![(0.0, StartScan)]);
        p.on_seen(t + ms(3_000));
        assert_eq!(
            trace(&mut p, t, 3, 60, fail),
            vec![
                (3.0, StopScan),
                (3.0, Connect),
                (4.0, Connect),
                (6.0, Connect),
                (10.0, Connect),
                (18.0, Connect),
                (18.0, needs(NeedsActionReason::ConnectFailed)),
            ]
        );
        // The phase's own end changes nothing (no 6th attempt, the status already shows).
        assert_eq!(p.next(t + ms(60_000)), Wait);
    }

    #[test]
    fn mt5_c4b_fast_phase_then_slow_scans() {
        let t = Instant::now();
        let slow = |end: PolicyAction| {
            let mut v = vec![(0.0, StartScan), (60.0, StopScan), (60.0, end)];
            for start in [
                120.0, 180.0, 240.0, 300.0, 360.0, 420.0, 480.0, 540.0, 600.0,
            ] {
                v.push((start, StartScan));
                if start + 10.0 <= 600.0 {
                    v.push((start + 10.0, StopScan));
                }
            }
            v
        };
        // (i) the tape was seen (connected) earlier in the process.
        let mut p = ReconnectPolicy::default();
        p.on_connected();
        p.on_disconnect(t);
        assert_eq!(trace(&mut p, t, 0, 600, fail), slow(away()));
        // (ii) never seen since start (a tape chosen at start: a fast phase too).
        let mut p = ReconnectPolicy::default();
        p.on_reconnect(t);
        assert_eq!(
            trace(&mut p, t, 0, 600, fail),
            slow(needs(NeedsActionReason::NotFound))
        );
    }

    #[test]
    fn mt5_c4c_reconnect_in_slow_phase_and_keyboard_mode() {
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.on_connected();
        p.on_disconnect(t);
        let mut before = trace(&mut p, t, 0, 419, fail);
        assert_eq!(
            before.drain(..3).collect::<Vec<_>>(),
            vec![(0.0, StartScan), (60.0, StopScan), (60.0, away())]
        );
        // At most one 10 s scan per 60 s, at minutes 2…6.
        assert_eq!(
            before,
            vec![
                (120.0, StartScan),
                (130.0, StopScan),
                (180.0, StartScan),
                (190.0, StopScan),
                (240.0, StartScan),
                (250.0, StopScan),
                (300.0, StartScan),
                (310.0, StopScan),
                (360.0, StartScan),
                (370.0, StopScan),
            ]
        );
        // Reconnect tape at minute 7: a fast phase at once.
        p.on_reconnect(t + ms(420_000));
        assert_eq!(
            trace(&mut p, t, 420, 480, fail),
            vec![(420.0, StartScan), (480.0, StopScan), (480.0, away())]
        );

        // A keyboard-mode advertiser in a phase: keyboard_mode from the sighting (once), still at
        // the phase's end; a connect attempt ends it.
        let mut p = ReconnectPolicy::default();
        p.on_reconnect(t);
        assert_eq!(trace(&mut p, t, 0, 4, fail), vec![(0.0, StartScan)]);
        p.on_keyboard_seen(t + ms(5_000));
        p.on_keyboard_seen(t + ms(6_000));
        assert_eq!(
            trace(&mut p, t, 6, 60, fail),
            vec![
                (6.0, needs(NeedsActionReason::KeyboardMode)),
                (60.0, StopScan),
            ]
        );
        let mut p = ReconnectPolicy::default();
        p.on_reconnect(t);
        assert_eq!(trace(&mut p, t, 0, 4, fail), vec![(0.0, StartScan)]);
        p.on_keyboard_seen(t + ms(5_000));
        assert_eq!(
            trace(&mut p, t, 5, 6, fail),
            vec![(5.0, needs(NeedsActionReason::KeyboardMode))]
        );
        p.on_seen(t + ms(7_000));
        assert_eq!(
            trace(&mut p, t, 7, 60, |p, _| p.on_connected()),
            vec![(7.0, StopScan), (7.0, Connect)]
        );
    }

    // ---- UCg·C1: the attend phase (AT.1–AT.4) ----

    fn searching() -> PolicyAction {
        Status(TapeStatus::Searching)
    }
    /// Only the `Connect` and `Status` actions of a trace.
    fn connects_and_statuses(t: Vec<(f64, PolicyAction)>) -> Vec<(f64, PolicyAction)> {
        t.into_iter()
            .filter(|(_, a)| matches!(a, Connect | Status(_)))
            .collect()
    }
    /// A slow phase after a fast phase that ended unseen (`not_found` at 60 s).
    fn slow_after_unseen_fast(t: Instant) -> ReconnectPolicy {
        let mut p = ReconnectPolicy::default();
        p.on_reconnect(t);
        assert_eq!(
            trace(&mut p, t, 0, 60, fail),
            vec![
                (0.0, StartScan),
                (60.0, StopScan),
                (60.0, needs(NeedsActionReason::NotFound))
            ]
        );
        p
    }
    /// Attending, the attend phase entered at `t` (a disconnect), the tape seen at `t`.
    fn attending_seen_at(t: Instant) -> ReconnectPolicy {
        let mut p = ReconnectPolicy::default();
        p.on_connected();
        p.set_attending(true, t);
        p.on_disconnect(t);
        p.on_seen(t);
        p
    }

    #[test]
    fn ucg_c1a_slow_phase_attends_retrieve_then_scan() {
        let t = Instant::now();
        let mut p = slow_after_unseen_fast(t);
        p.set_attending(true, t + ms(60_000));
        assert_eq!(
            trace(&mut p, t, 60, 60, fail),
            vec![(60.0, Retrieve), (60.0, searching()), (60.0, StartScan)]
        );
        assert_eq!(p.next(t + ms(60_000)), Wait);
    }

    #[test]
    fn ucg_c1b_attempts_at_1_2_4_8_then_every_8_seconds() {
        let t = Instant::now();
        let mut p = attending_seen_at(t);
        let filtered = connects_and_statuses(trace(&mut p, t, 0, 40, fail));
        let mut expected = vec![(0.0, searching())];
        for at in [0.0, 1.0, 3.0, 7.0, 15.0, 23.0, 31.0, 39.0] {
            expected.push((at, Connect));
            expected.push((at, searching()));
        }
        assert_eq!(filtered, expected);
    }

    #[test]
    fn ucg_c1c_never_gives_up_and_scans_while_waiting() {
        let t = Instant::now();
        let mut p = attending_seen_at(t);
        let mut connects = Vec::new();
        let mut now = t;
        let end = t + ms(300_000);
        loop {
            loop {
                let action = p.next(now);
                match action {
                    Wait => break,
                    Connect => {
                        connects.push((now - t).as_secs());
                        p.on_connect_failed(now);
                    }
                    Status(status) => assert!(
                        !matches!(
                            status,
                            TapeStatus::NeedsAction {
                                reason: NeedsActionReason::ConnectFailed
                                    | NeedsActionReason::NotFound
                            } | TapeStatus::Disconnected {
                                reason: DisconnectedReason::Away
                            }
                        ),
                        "{status:?} at {:?}",
                        now - t
                    ),
                    _ => {}
                }
            }
            assert!(p.wants_scan(), "no scan while waiting at {:?}", now - t);
            match p.next_deadline() {
                Some(at) if at <= end => now = at.max(now),
                _ => break,
            }
        }
        let mut expected = vec![0, 1, 3, 7];
        expected.extend((15..=300).step_by(8));
        assert_eq!(connects, expected);
    }

    #[test]
    fn ucg_c1d_fast_phase_still_scanning_retrieves_without_a_second_scan() {
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.on_reconnect(t);
        assert_eq!(trace(&mut p, t, 0, 4, fail), vec![(0.0, StartScan)]);
        p.set_attending(true, t + ms(5_000));
        assert_eq!(
            trace(&mut p, t, 5, 5, fail),
            vec![(5.0, Retrieve), (5.0, searching())]
        );
        assert!(p.wants_scan());
    }

    #[test]
    fn ucg_c1e_connected_only_remembers_then_a_disconnect_attends() {
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.on_connected();
        p.set_attending(true, t);
        assert_eq!(p.next(t), Wait);
        p.on_disconnect(t + ms(10_000));
        assert_eq!(
            trace(&mut p, t, 10, 10, fail),
            vec![(10.0, Retrieve), (10.0, searching()), (10.0, StartScan)]
        );
    }

    #[test]
    fn ucg_c1f_attend_off_never_seen_is_not_found_then_slow_scans() {
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.set_attending(true, t);
        p.on_reconnect(t);
        assert_eq!(
            trace(&mut p, t, 0, 19, fail),
            vec![(0.0, Retrieve), (0.0, searching()), (0.0, StartScan)]
        );
        p.set_attending(false, t + ms(20_000));
        assert_eq!(
            trace(&mut p, t, 20, 80, fail),
            vec![
                (20.0, StopScan),
                (20.0, needs(NeedsActionReason::NotFound)),
                (80.0, StartScan)
            ]
        );
        assert_eq!(p.next_deadline(), Some(t + ms(90_000)));
    }

    #[test]
    fn ucg_c1g_attend_off_after_a_sighting_is_away_then_slow_scans() {
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.set_attending(true, t);
        p.on_reconnect(t);
        p.on_seen(t);
        assert_eq!(
            connects_and_statuses(trace(&mut p, t, 0, 0, fail)),
            vec![(0.0, searching()), (0.0, Connect), (0.0, searching())]
        );
        p.set_attending(false, t + ms(500));
        let after = trace(&mut p, t + ms(500), 0, 60, fail);
        assert_eq!(
            after,
            vec![(0.0, StopScan), (0.0, away()), (60.0, StartScan)]
        );
    }

    #[test]
    fn ucg_c1h_not_attending_keeps_the_mt5_schedule() {
        // The flag set and cleared while connected leaves MC-MT5's schedule exactly (mt5_c4a).
        let t = Instant::now();
        let mut p = ReconnectPolicy::default();
        p.on_connected();
        p.set_attending(true, t);
        p.set_attending(false, t);
        p.on_disconnect(t);
        assert_eq!(trace(&mut p, t, 0, 2, fail), vec![(0.0, StartScan)]);
        p.on_seen(t + ms(3_000));
        assert_eq!(
            trace(&mut p, t, 3, 60, fail),
            vec![
                (3.0, StopScan),
                (3.0, Connect),
                (4.0, Connect),
                (6.0, Connect),
                (10.0, Connect),
                (18.0, Connect),
                (18.0, needs(NeedsActionReason::ConnectFailed)),
            ]
        );
    }
}
