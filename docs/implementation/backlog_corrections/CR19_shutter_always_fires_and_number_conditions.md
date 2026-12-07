# Backlog: CR19_shutter_always_fires_and_number_conditions (reviewer notes; none of them blocks)

- **CR19 reviewer r1 (note): a press the SDK refuses gets no "did not take" toast on the Mac and no retry.**
  - `ShutterControl::capture` (`native/camera-sidecar/src/shutter_control.cpp`, the `!p.ok()` / `!p2.ok()` branches)
    ends the capture with `capture.acknowledged success=false` only (handoff Assumption 2). The adapter maps that to the
    phone's `failed` (notice shown, shot stays), but no `capture.not_exposed` is emitted, so `capture_not_taken` never
    fires: the Mac shows no toast and the log has no `capture.not_taken`. A refused **held** press is also not pressed
    again with focusing. §5 Invariant NR ("every capture ends with an exposure or a `not_exposed` report") and LV-D25 (3)
    ("on the phone and the Mac, with the notice") hold only for presses the SDK accepted.
  - Why it matters: "Take photo" on the Mac while the camera refuses the command (busy, card full) shows nothing on the
    Mac. Never observed in the project's logs. Smallest fix: emit `capture.not_exposed {retried}` on a refused press (or
    have the adapter call `capture_not_taken` on `acknowledged success=false`), plus one ctest case with a refusing fake.
- **CR19 reviewer r1 (note, route: plan): C3(a) does not discriminate the 3 s retry tail.**
  - The third notification reads `none` because `notify_exposure` resets the tail after the second (`retry_second`), not
    because 3 001 ms passed. A tail with no time bound (or a different `kRetryTailMs`) passes C3(a) unchanged: the
    fixture has two sufficient causes. A discriminating row would send **one** further notification after 3 001 ms.
  - Why it matters: with an unbounded tail, a photo from the camera body's own shutter taken later (before the next app
    capture) would be named the retried capture and go to that shot's Condition instead of the current shot.
- **CR19 reviewer r1 (note): U2's checkpoint carries a placeholder file not in its list.** `dbb18bcd` adds a one-line
  `crates/testkit/tests/suite/cr19_number_conditions.rs` (so U2's `mod` line compiles); U4 fills it. Harmless; the
  per-unit perimeter differs from the handoff by that one path.
- **CR19 reviewer r1 (note): `LiveRunner::stop` now takes ActionLock (`lock_capture`).** Today every caller
  (`before_disconnect` through `tm.step()` on the main loop, and `quit`) runs outside the lock, so it cannot deadlock.
  A later change that stops the live view from inside a capture (main loop holding ActionLock) would hang the helper.
  - Why it matters: worth a row in `04_change_impact.md` §Camera sidecar ("stopping the live runner ↔ ActionLock").
- **CR19 reviewer r1 (note): `cr11_c7c`'s refusal text changed.** A choice with `is ["Round"]` is now refused "not a
  number" (NC2 makes `is` fit every choice; NC3 parses its value) instead of "the condition does not fit the property".
  Consistent with the contract; the editor never offers `is` on a non-numeric choice. No action.
- **CR19 reviewer r1 (note): the tracker actor was written as `codex`** while the session ran on Claude Opus
  (`PSM_IMPLEMENTER=claude`), as in CR18. The implement prompt template should take the actor from the runner.
