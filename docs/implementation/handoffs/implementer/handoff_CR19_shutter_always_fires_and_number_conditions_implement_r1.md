---
plan: CR19_shutter_always_fires_and_number_conditions
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: claude-opus
---
# CR19 — The shutter always fires, and number conditions — implement r1

All four units built in order, each with its checkpoint commit; the closing gate ran once (see **Stamp**). Tracker:
`IMPLEMENTED` (actor written as `codex`, as the prompt asks; the session ran on Claude Opus with `PSM_IMPLEMENTER=claude`).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **The camera keeps the tap's focus until the shutter (U1, helper).** After a tap-to-focus that found focus, the helper
  keeps the half-press held (it used to let go at once). The hold ends at the shutter, a new tap or "clear focus", after
  10 s, when the live view stops (session closed, transport switch, quit), when the camera itself lets go, or when the
  camera's own shutter fires; each end lets go exactly once and is reported (`focus.hold`). A shutter pressed while the
  focus is held fires at once, without focusing again.
- **No press is lost (U1, helper).** A press without focusing that brings no exposure within 1.5 s is pressed again once
  with the normal focusing (`capture.retry_af`; if the first press's photo arrives during that focusing, it does not
  press again). A focusing press with no exposure within 1.5 s is reported `capture.not_exposed` and forgotten. The
  helper finishes a capture (exposure or not-exposed) before it reads the next command. If both presses of a retry fire,
  the second photo is named with the same capture (`association: "retry_second"`, within 3 s). All of this lives in one
  class, `ShutterControl`, driven through an operations interface (`ShutterOps`): the SDK build implements it with the
  camera session; the stub ctest (`shutter_control`, 15 cases) drives it with a scripted fake on a manual clock. SDK
  callbacks only record state; every half-press write and press is made by the holder of the action lock.
- **The app follows the hold (U2).** The Mac sends "capture without focusing" (`af=0`) only while the helper reports a
  held focus of the newest tap that has not ended and has not been used (once); a focus result alone no longer does. The
  phone's shutter, the Mac's "Take photo" and every other capture follow the same rule. New log lines: `focus.hold`,
  `capture.retry_af`, `capture.not_taken`, `current_shot.repeat`.
- **"The camera did not take the picture" (U2, U3).** A capture the camera did not take reaches the phone as `failed`,
  the Mac as an error toast with exactly that text, and the log; nothing is recorded and the current shot does not move.
  A second exposure of one capture (a late first press beside its retry, or a second press of a Mac capture) lands on the
  same shot and does not move the current shot again (its photo goes to Condition, as any second photo of one shot).
- **The phone moves on only when the camera fired (U3).** At the press the shot shows the phone's own frame (or the
  sweep) and stays current; the camera's `exposed` report moves it on at once; `failed`, or no report within 8 s, puts it
  back with "The camera did not take the picture" and one read. A second press before the report names the same shot.
- **Number conditions (U4).** Number fields gain "greater than" and "less than". A choice or text field whose choices (or,
  for a text field, whose saved values) are all numbers offers is any of, is, greater than, less than, at least, at most,
  between, and compares as numbers (a comma is the decimal sign; a value that is not a number never matches). The set
  reads "Extension Quantity is greater than 2". Stored sets keep working; the two new tests are stored so that the CR17
  build still reads every set (there "greater than 2" acts as "at least 2").

## Checkpoint SHA
In order: U1 `4c8d1579` · U2 `dbb18bcd` · U3 `f484c032` · U4 `6a76f249` · closing commit (p01 column list, tracker, review log, this handoff): the
`CHECKPOINT (not approved): CR19 closing` commit directly after U4.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR19·C1(a)–(g) | `native/camera-sidecar/tests/test_shutter_control.cpp` `cr19_c1a_…` … `cr19_c1g_…` (ctest `shutter_control`) |
| CR19·C2(a)–(f) | same file, `cr19_c2a_…` … `cr19_c2f_…` |
| CR19·C3(a)–(b) | same file, `cr19_c3a_…`, `cr19_c3b_…` |
| CR19·C4(a)–(e) | `crates/testkit/tests/suite/cr19_shutter_always_fires.rs` `cr19_c4a_…` … `cr19_c4e_…` |
| CR19·C5(a)–(b) | same file, `cr19_c5a_…`, `cr19_c5b_…` |
| CR19·C6(a)–(c) | same file, `cr19_c6a_…` … `cr19_c6c_…` |
| CR19·C7(a) | `apps/desktop/src/features/shell/__tests__/cr19_capture_not_taken.test.tsx` `cr19_c7a_…` |
| CR19·C8(a)–(f) | `apps/desktop/src/phone/__tests__/cr19_advance_at_exposure.test.tsx` `cr19_c8a_…` … `cr19_c8f_…` |
| CR19·C9(a)–(f), C10(a)–(b) | `crates/core/src/mechanisms/property_rules.rs` unit tests `cr19_c9a_…` … `cr19_c10b_…` (core mechanism) |
| CR19·C10(c), C11(a)–(d), C12(a) | `crates/testkit/tests/suite/cr19_number_conditions.rs` |
| CR19·C12(b)–(d) | `apps/desktop/src/features/settings/__tests__/cr19_number_conditions.test.tsx` |

## Assumptions
1. **`capture.retry_af` is emitted after the retry's AF wait**, because `skipped` is decided there; its `waited_ms` is the
   1 500 ms waited for the first exposure. C2(b)'s "at 1 500 ms after the first press's release" is asserted as the
   retry's start (its S1 lock at release + 1 500) and `waited_ms: 1500`. The event also carries `af_result`.
2. **A press the SDK refuses** (`capture.acknowledged success=false`) ends the capture there: no retry and no
   `not_exposed` (the refusal already reaches the phone as `failed`, as before); a held focus still ends `shutter`.
3. **The retry tail is cleared when a new capture starts** (NR4's "one further notification" belongs to the capture it
   followed).
4. **`LiveRunner::stop` ends the hold after the focus thread is joined** (not before): a focus job still running could
   otherwise start a new hold after the end. It is still before `liveview.stopped` and before any disconnect.
5. **The control is owned by `CameraSession`** (`CameraSession::shutter()`), so the SDK callbacks reach it directly; the
   pending-exposure list moved from `CameraSession::Impl::awaiting_exposure` into it (one list decides every
   association). `CameraSession::autofocus` was removed (the focus job's S1 part is the control's). `shutter_control.cpp`
   is part of `crlab_core` (SDK-free), so the stub, the CLI and the ctest all link it.
6. **A stale hold** (remembered but older than 10 s) sends `af=1` and is logged with its age (as CR15's line did); it is
   forgotten (used) either way.
7. **The phone's taking shot is the current shot** while it waits: `taking` sets `current` to the named shot (the shot
   the person saw as current, which may carry a shot choice that was never sent, SF6). Without this, CR15·C11(b)'s
   carried choice would show the Mac's older current shot while C was being taken; the plan states C stays current.
8. **AX2 for a named shot that already holds a photo** adds a waiting tile (as AX2 says), where `predict` would only hold
   it; this shows only before the report.
9. **NR6's memory remembers the binding the exposure row received** (for a late match too) and is not used up by a
   repeat (a third exposure of one capture also keeps the shot).
10. **The number value of a choice/text number test** is the number input of number kinds (plan's delegated choice).

## Deviations
- **Earlier tests changed in behaviour, beyond the plan's list (U4):** `cr11_all_fields::cr11_c7c` — a choice with
  `is ["Round"]` is now refused "not a number" (NC2 makes `is` fit a choice; NC3 reads its value as a number); the case
  "a test a choice does not take" is kept with `yes`. `cr9_rules_editor` `cr9_c4a` and `cr11_picker` `cr11_c9b` — the
  number kinds' option list gains "greater than", "less than" (NC6).
- **Earlier tests changed as the plan lists (U3):** `cr14_c11a` (renamed `…_and_stays_until_the_report`), `cr14_c11b`,
  `cr14_c11c`, `lv3_c14e_a_capture_the_camera_did_not_take_says_not_taken`, `cr15_c11b` (phone).
- **Construction-only (§3 Perimeter rule):** `p45_sidecar_and_protocol.rs` (`out of 5`); `p01_storage_identity.rs`
  (the conditions table's column list gains `test_exact`, found by the closing gate); `cr15_shutter_first.rs`
  `F::focus("focused")` also injects `focus.hold started`; `FIELDS` of `cr9_rules_editor`, `cr10_set_bar`, `cr11_picker`
  gain `numeric`; the `TestKind::ALL` walk (`cr11_c1b_the_tests_each_kind_offers`) sees 9 kinds and choice/text take the
  number tests; generated `bindings.ts`; `crates/testkit/tests/suite/main.rs` (two `mod` lines).
- **Files outside the per-unit lists:** `native/camera-sidecar/src/sdk_stub.cpp` (the stub's `shutter()` with refusing
  operations, required by the new `CameraSession::shutter()`); `apps/desktop/src/phone/api.ts` (`PhoneShot.taking`, the
  plan's "type of PhoneShot"); `crates/core/src/services/property_rules.rs` (`numeric_keys`' body, named by the plan).
- `liveview.hpp` was not changed (the live runner reaches the control through `CameraSession::shutter()`).

## Files changed
**U1:** `native/camera-sidecar/include/crlab/shutter_control.hpp` (new), `src/shutter_control.cpp` (new),
`tests/test_shutter_control.cpp` (new), `include/crlab/camera.hpp`, `src/camera_capture.cpp`, `src/camera_connection.cpp`,
`src/live_runner.cpp`, `src/live_view.cpp`, `src/main.cpp`, `src/sdk_internal.hpp`, `src/sdk_stub.cpp`, `CMakeLists.txt`,
`README.md`; `crates/testkit/tests/suite/p45_sidecar_and_protocol.rs`; guide `02_architecture.md`, `05_working.md`.
**U2:** `crates/core/src/{events.rs, ports/camera.rs, services/camera_ledger.rs, services/current_shot.rs}`,
`crates/integrations/src/camera/{direct/adapter.rs, runtime.rs, sidecar/protocol.rs}`,
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/{App.tsx, services/events.ts, features/shell/CaptureToasts.tsx
(new), features/shell/__tests__/cr19_capture_not_taken.test.tsx (new)}`, `crates/testkit/tests/suite/{main.rs,
cr19_shutter_always_fires.rs (new), cr15_shutter_first.rs}`; guide `02`, `04`, `05`.
**U3:** `apps/desktop/src/phone/{api.ts, predict.ts, state.ts, PhoneApp.tsx}`, phone tests `cr14_quick_picture`,
`lv3_main`, `cr15_shutter_first`, `cr19_advance_at_exposure` (new); guide `02`, `04`.
**U4:** `crates/core/src/{domain/property_rule.rs, mechanisms/property_rules.rs, services/property_rules.rs,
services/template_rules.rs}`, `crates/infra/src/sqlite/{store.rs, ensure.rs}`,
`apps/desktop/src-tauri/src/commands/templates.rs`, `apps/desktop/src/{services/bindings.ts, services/templateRules.ts,
features/settings/RuleConditions.tsx}`, settings tests `cr9_rules_editor`, `cr10_set_bar`, `cr11_picker`,
`cr19_number_conditions` (new), suite `cr19_number_conditions.rs` (new), `cr11_all_fields.rs`; guide `02`, `04`.
**Closing:** `crates/testkit/tests/suite/p01_storage_identity.rs`; the plan's Tracker line and Review log; this handoff.
Not committed (build output): `apps/desktop/src-tauri/binaries/camera-sidecar-aarch64-apple-darwin` (the stub, rebuilt
by `build.sh` and `p45`; gitignored). **Rebuild the work-Mac helper with `--sdk`** before the try-out.

## Stamp
Closing gate, once, one command after the other (2026-12-01):
1. `cd apps/desktop && npm run build` — ok.
2. `cargo test --workspace` — 10 min 35 s; every binary green except the suite: 1 934 passed, 1 failed
   (`p01_storage_identity::c1a_open_creates_all_domain_columns`: its exact column list lacked NC8's `test_exact`, a
   construction edit). Fixed, then re-run only that module: `cargo test -p psm-testkit --test suite --
   p01_storage_identity::` 20/20. The doc-tests the failure skipped: `cargo test --workspace --doc` green.
3. `cargo clippy --workspace --all-targets -- -D warnings` — clean.
4. `cargo fmt --all -- --check` — clean.
5. `tools/sidecar/build.sh --stub --test` — 100% tests passed out of 5 (`shutter_control` 15 cases).
6. `cd apps/desktop && npm run typecheck` — clean.
7. `npm test` — 213 files, 1 557 tests passed.
Per-unit commands during the work: ctest + `p45_sidecar_and_protocol::` (15/15); `cr19_shutter_always_fires::
cr15_shutter_first::` (10 + 22); `npx vitest run src/features/shell` (11 files); `npx vitest run src/phone` (39 files, 417);
`mechanisms::property_rules::` (52); `cr19_number_conditions:: cr8_template_rules:: cr11_all_fields::` (29);
`npx vitest run src/features/settings` (38 files); `export_bindings`. Pre-existing failures: none seen.

## Manual try-out
On the work Mac, build with `tools/release/release.sh --sdk <CrSDK root>` (the SDK half of the helper is not compiled
on this Mac: no Sony SDK here; the stub build and its ctest are green). Camera on Wi-Fi, phone paired.
1. **Tap, then shoot at once (phone).** Tap the product to focus; as soon as the mark is confirmed press the shutter. The
   camera fires at once (no second focusing); the shot shows your picture and the next shot comes up when the camera
   fired. Log: `focus.hold state=started …`, then `capture.request … af=0`.
2. **The same from the Mac.** Tap on the phone, then "Take photo" on the Mac: fires at once.
3. **Tap, wait 12 s, shoot.** The camera focuses first, then fires; the photo lands in the shot you saw
   (`focus.hold … reason=timeout`, `capture.request … af=1`).
4. **No focus possible.** Lens cap on (or a plain white wall), press the shutter: after a few seconds the phone says "The
   camera did not take the picture" and stays on the same shot; the Mac shows the same message (`capture.not_taken`).
   Cap off, press again: the photo lands in that same shot.
5. **Tap, then the cap.** Tap to focus, cap on within a few seconds, press: either a photo lands in the shot (look for
   `capture.retry_af`) or the message comes — never a skipped shot.
6. **A table set.** Settings → Shooting templates → Tables, open a set, choose "Extension Quantity": the condition list
   offers is any of, is, greater than, less than, at least, at most, between. Pick "greater than", type 2: the set reads
   "Tables where Extension Quantity is greater than 2". A table session with Extension Quantity 3 uses it; with 2 not.
7. **Log check:** `focus.hold state=started` after a tap; `capture.request … af=0` for step 1; `capture.not_taken` for
   step 4.
Worth watching (FH2's last line, the try-out's): whether the a7R V keeps a remote half-press for 10 s, and whether a long
exposure (over about 1 s) shows the message although the photo arrives.
