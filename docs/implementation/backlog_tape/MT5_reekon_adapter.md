# MT5_reekon_adapter — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · A press notified just before a drop can be lost.** `BtleplugLink::events()` (`reekon/link.rs` ~148–189)
  drains btleplug's central events first and removes the peer's notification stream on `DeviceDisconnected`, and only
  then drains notifications. A Comm notification that arrived in the same 50 ms poll as the disconnect is dropped.
  Why it matters: a narrow window (a press right before the tape goes out of range or is switched off). Whether the
  tape re-sends it as unsynced at the next connect is not known. Destination: a correction only if the hardware
  check (P7) shows a lost press. The fix is to drain the notification streams before handling `DeviceDisconnected`.
- **N2 · The hardware check prints no `tape.*` log lines.** `psm-tape-check` installs no tracing subscriber (handoff
  Assumption 14). `tape.connect step=<name> ok=false`, `tape.firmware` warnings and `tape.link error=…` are invisible
  there. A tape that will not connect shows only `status The tape would not connect…`, without the step that failed.
  Why it matters: the owner's morning check is the only place these facts are observed (M-MT5). Destination: a small
  correction if the check fails to connect: give the check binary a stderr subscriber (`tracing-subscriber` is
  already a workspace dependency of testkit).
- **N3 · A data folder that chose the development tape now asks for Bluetooth at start.** From MT5, `run()` binds
  the REEKON adapter whenever `PSM_DEV_TAPE` is not `1`. `$HOME/psm-tape-dev` from the MT2–MT4 try-outs may have
  "Development tape" (`00000000000000d1`) saved. Launching it without `PSM_DEV_TAPE` creates the Bluetooth link,
  shows the macOS prompt and searches for a tape that does not exist: `Not found — is another app connected?` until
  the real tape is chosen. This is correct behaviour for a chosen tape. Destination: none. The narrative's try-out
  tells the owner to pick the real tape.
- **N4 · A tape chosen while Bluetooth is off says "Reconnecting…" when Bluetooth comes back.** `adapter.rs`
  `LinkState::PoweredOn` sets `phase_status = Reconnecting` even when the phase began as a fresh choice. Cosmetic
  (the book's "Connecting…" would be truer). Destination: backlog.
- **N5 · A tape whose serial does not match its advert is skipped until the next choice or Reconnect tape**
  (handoff Assumption 6), longer than the plan's "for the rest of the phase" (L11). This only happens on a hardware
  anomaly (S4: on the T1M the serial equals the advertised id). Destination: none unless the hardware check shows a
  mismatch.
