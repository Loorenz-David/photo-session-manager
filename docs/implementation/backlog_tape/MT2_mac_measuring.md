# MT2_mac_measuring — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · The count question shows "0" for an empty list.** During `asking_count` the backend sends the current step's
  `count` as the stored list's length (`services/measuring.rs` snapshot: `current_count` else `list.len()`), so an empty
  list arrives as `count = 0` and `CountQuestion` prefills `0`. MC-MT8: "prefilled with the stored list's length when it
  is above 0". The photographer sees 0 and must clear it or press +; Enter on it answers 0 and moves on. Destination:
  the MT2 fix if cheap (treat `count = 0` with no stored entries as empty), else MT4 (the phone's question has the same
  input).
- **N2 · Reopening the popup on the same run replays the last value and notice.** `useTyping` and `useNotice` keep
  "already shown" in refs of the mounted popup; the run keeps `last_write` (until the next write) and `notice` (until
  the next write). Closing and reopening the popup on a run the phone still views (a join), or a window reload, types
  the last reading in again and shows a pending notice again. Cosmetic. Destination: MT4 (the phone page meets the same
  on every socket reopen; one rule for both, e.g. remember the shown `rev` / notice id per `run_id` in `lib/measuring/`).
- **N3 · Health reads the name twice.** The `tape` entry's label is "Measuring tape" and the backend's sentence is
  "Measuring tape: <text>" (MC-MT5), so the row reads "Measuring tape" above "Measuring tape: Turn Bluetooth on". As the
  plan's row asks; the owner sees it in the try-out. Destination: orchestrator (book wording, MC-MT5 Health sentence).
- **N4 · MT1's N3 is settled for the Mac.** The popup shows no Type field during the count question (the card holds
  the question), so the Mac cannot type during `asking_count`. The phone's keypad (MT4) still has to decide the same.
  Destination: MT4 plan.
- **N5 · MT1's N2 and N7 are not closed by MT2.** MT2 changed no Rust (N2: a run change made before a command error is
  not emitted), and its Properties tests mock `@/services/measuring`, so a field dropped in `MeasuringPropertiesDto`
  still passes (N7). Destination: MT3 (backend; its phone routes read the same DTO).
