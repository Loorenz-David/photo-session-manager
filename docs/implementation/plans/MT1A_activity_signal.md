---
phase: MT1A_activity_signal
title: One central activity signal — every photographer edit (any form, Mac or phone, undo and redo) and every live tape press count as activity for Manager's idle rule, through one backend entry that the window input, phone actions and new photos also use
difficulty: normal
projection: no
depends_on: [MT1_tape_and_run]
blocked_on: none
implementer: opus
---
# MT1A — One central activity signal (book `09D` MC-MG9 §1 (d), §15 entry 11; `10I` §Time in Manager; changelog D41)

**Tracker:** APPROVED 2026-12-12 (opus, review r1, APPROVED_WITH_NOTES) — all 8 rows hold at their boundaries; manager:: 222 / tape:: 90, clippy, fmt, typecheck green; H1–H8 hold; notes N1–N3 in `backlog_tape/MT1A_activity_signal.md`

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MT1_tape_and_run.md`.) Written by the orchestrator 2026-12-12 after the Manager track
(PR #41) was merged into this branch (merge `03f8c66c`); owner decision D41.

## Goal
The owner (2026-12-12): "any form of input the user fills counts towards activity, a general and central reusable
action". Today Manager's tracker (`crates/core/src/services/work/tracker.rs`) refreshes `last_activity` from three
sources, each with its own call: the window's key/pointer/wheel report (`WorkService::input`, command `work_input`),
a phone action (`phone_action`, called by `phone_signal` in `crates/integrations/src/phone/routes.rs`) and a committed
photo (`photo_committed`). A tape press arrives over Bluetooth, so it is none of these; a value written without a key
in the window (a typed value from the phone's measuring page, a paste from a menu) is not one either.

Build **one reusable activity signal** in the backend and route every source through it:
- a small core port, e.g. `ActivitySignal` (name it in the registry of `master_plan_tape.md` §Naming, new section
  "MT1A"), with `fn signal(&self, source: ActivitySource)`; `ActivitySource` enumerates `WindowInput`, `PhoneAction`,
  `PhotoCommitted { session_id }`, `Edit { session_id }`, `TapePress`. The work tracker is its implementation
  (`PhotoCommitted` keeps its rule: a signal only for the tracked session's item; every other source is a signal).
  With the Manager integration off, signals change nothing observable (M-MG5).
- **Edits:** the one place every photographer edit already passes calls it: the edit history (`History::record` /
  `record_held`, and undo / redo in `HistoryService`) with `Edit { session_id }`; a photographer edit that records no
  history step (e.g. the item type, identity, the count answer, if any of them records none) calls it beside its write.
  Writes the photographer did not make never call it: AI suggestions (`ai_suggest`), research fills, defaults
  (`fill_defaults`, `prefill_defaults`), values read from the shop or Manager, the bring-back of a session. Enumerate
  each write path you find under **Assumptions** with "signal" / "no signal".
- **Tape:** every reading with `origin = live` that the tape runtime (`crates/integrations/src/measuring/mod.rs`)
  receives calls it with `TapePress`, **whether the run fills a step with it or not** (a press while memory loads, on
  Properties, at Done, with no run). Stored readings, repeats and malformed items never do.
- **Existing callers move onto it:** `work_input` → `WindowInput`; `phone_signal` → `PhoneAction`; the photo arrival
  hook → `PhotoCommitted`. Their behaviour is unchanged (the MG3 tests stay green untouched).
- **Opening the measuring form from the phone** is a phone action on the run's session: MT3's `POST /measuring/open`
  goes through the phone's `action` wrapper (which signals) and reports the session as the phone's target the way the
  phone's `open` does (`Cause::Phone`). MT3 builds that route; this milestone adds one line to MT3's plan (§Goal, "MT1A
  hook") saying so, and nothing else in MT3.

**Not here:** any change to the run's semantics, the tracker's desired-activity rules, the indicator, the screens.

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase, one unit. Run its **Unit test commands**, then make a `CHECKPOINT (not approved):` commit.
- **Row ids** `MT1A·C<n>(<row>)`; tests named after their row (`mt1a_c2a_a_typed_value_ends_idle`).
- **Open details:** book `09D` MC-MG9, MC-MG8 §1; `10I` MC-MT1, MC-MT4, MC-MT10; then the smallest option. Record each
  under **Assumptions**.
- **Test home:** `crates/testkit/tests/suite/manager/mt1a_activity.rs` (new; its `mod` line in `manager/mod.rs`).
  Harness: the MG3 helpers in `manager/mg3_inputs.rs` (`configured()`, `session()`, `report()`, `task()`, `MINUTE`;
  make them `pub(crate)` if they are not) and MT1's `TestTape` (`crates/testkit`, `tape/` suite) for presses. Idle is
  reached with `a.app.work.idle_now()` (as `mg3_c2c`), never by waiting real time.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MT1A_activity_signal.md`.
- **Implementer:** `implementer: opus` (owner 2026-12-12: Opus, not Fable).

## U1 — The signal and its sources

**Files:** `crates/core/src/ports/` (new `activity.rs` + `mod.rs` line) or `crates/core/src/services/work/` (your
choice, recorded), `crates/core/src/services/work/{mod.rs,tracker.rs}`, `crates/core/src/services/history.rs`,
`crates/core/src/services/{attributes,items,measuring}.rs` (only where an edit records no step),
`crates/integrations/src/lib.rs` (wiring: the App hands the signal to `History` and the tape runtime),
`crates/integrations/src/measuring/mod.rs`, `crates/integrations/src/phone/routes.rs` (`phone_signal`),
`apps/desktop/src-tauri/src/commands/work.rs` (`work_input`), the photo-arrival call site of `photo_committed`,
`crates/testkit/tests/suite/manager/{mod.rs, mt1a_activity.rs}`, `docs/implementation/plans/MT3_phone_api.md` (one
line, §Goal), `docs/guide/{02_architecture.md,04_change_impact.md}`.

**Core mechanisms:** none beyond the source → signal mapping (tested at the boundary below).

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT1A·C1(a) | `WorkService` (via `a.app`) | configured, session S7 reported, idle (`idle_now`); a live tape press with **no** run open (`TestTape` inject live) | `a.app.work.desired()` = the S7 task; no attribute value changed | MC-MG9 §1 (d), 10I §Time in Manager |
| MT1A·C1(b) | same | idle; a press while the tape is `syncing` (stored readings arriving), then a repeat of a seen reading id | still `Desired::Nothing` after both | MC-MG9 §1 (d), MC-MT4 |
| MT1A·C2(a) | measuring run (Mac command path) | run open on S7's item, idle; a typed value on the Dimensions page | the S7 task; the value written as MT1 writes it | MC-MG9 §1 (d) |
| MT1A·C2(b) | attribute write path | idle; the photographer sets one property of S7's item (the form's set-value command) | the S7 task | MC-MG9 §1 (d) |
| MT1A·C2(c) | history | idle; undo of that edit; idle again; redo | the S7 task after each | MC-MG9 §1 (d) |
| MT1A·C3 | attribute write path | idle; `ai_suggest` writes a suggestion on S7's item; `fill_defaults` fills a default | still `Desired::Nothing` after both | MC-MG9 §1 (d) (not signals) |
| MT1A·C4 | the three moved callers | the MG3 suite `manager::mg3_` | green, no MG3 test edited | M-MG8 |
| MT1A·C5 | Manager off (not configured) | a press, an edit, an undo | no call reaches the fake Manager; outcomes as before (MT1 suite green) | M-MG5 |

**Unit test commands:** `cargo test -p psm-testkit --test suite manager::` · `cargo test -p psm-testkit --test suite
tape::` · `cargo check --workspace`.

## Files expected to change
As U1 **Files**. Nothing under `apps/desktop/src/` (the window already reports input; no screen changes).

## Delegated choices (implementer decides; record under Assumptions)
- Port in `ports/` vs a trait beside the tracker; the exact names (registry).
- How `History` holds the signal (an `Option<Arc<dyn …>>` set at App build, or passed at record) — the smallest change
  that keeps `History::new` callers in tests compiling.
- Whether a burst of signals is coalesced (the tracker's `signal` is in-memory; coalescing is optional).

## Manual try-out (owner; on this Mac, about 5 minutes; with the local Manager of MG9 or simply the indicator)
1. Settings → Manager configured against the local Manager (`tools/manager_local/run.sh`), idle pause 1 minute.
2. Open a session; wait one minute without touching anything: the time indicator shows the idle pause.
3. With the development tape (`PSM_DEV_TAPE=1`), press "Press tape" once (MT2) — or type a value on the phone's form —
   without touching the Mac: the indicator shows the time running again.

## Closing gate
`master_plan_tape.md` §7.3, once, in order.

## Guide files
`docs/guide/02_architecture.md` (the activity signal: one entry, its sources), `04_change_impact.md` (a new kind of
photographer input → call the activity signal, or record a history step).

## Review log
- **2026-12-12 implement r1 (Claude Opus 5.5, pipeline-implementer).** Built U1: the port `ports/activity.rs`
  (`ActivitySignal`, `ActivitySource`; registry `master_plan_tape.md` §4.12), implemented by `WorkService`
  (`activity(source)`; `input`/`phone_action`/`photo_committed` now call it). `History` holds the signal
  (`set_activity`, set in `App::build`) and sends `Edit` on every recorded step, undo and redo; `Fill defaults` is
  recorded without it (`Act.not_an_edit`). Item type (`session_actions::set_type`) and SKU/barcode
  (`item_update_identity`) send `Edit` beside their write (`session_actions::edit_signal`). The tape runtime sends
  `TapePress` for each live reading. `work_input`, `phone_signal`, `PhotoSignal` moved onto the signal. MT3 §Goal has
  its MT1A hook line. Tests `manager/mt1a_activity.rs` (7, one per row; C4 = the MG3 suite unchanged). Assumptions and
  the write-path enumeration in the handoff; deviations: `session_actions.rs`, `commands/items.rs`,
  `integrations/src/work/mod.rs` (the photo call site) and `master_plan_tape.md` §4.12 outside the U1 Files list.
- **2026-12-12 review r1 (Claude Opus 5.5, pipeline-reviewer) — APPROVED_WITH_NOTES.** Perimeter: `a046d335` = the
  handoff's 20 declared paths (deviations disclosed); no code change since. Checks run on that tree: `manager::` 222
  passed, `tape::` 90 passed, clippy `-D warnings`, fmt, typecheck green; the implementer's full-suite stamp stands.
  Verified correct: `WorkService::activity` keeps MG3's photo rule verbatim (tracked session or same item) and counts
  every other source; `input`/`phone_action`/`photo_committed` are thin calls of it, MG3 tests untouched. `History`
  signals `Edit` after the operation lock is dropped and after the store transaction commits (all `record` callers:
  review, composition, template placement, attributes `act`); undo/redo signal on success and `StepCannotApply`, not
  on "nothing to undo". Write-path enumeration checked: every `set_value`/`set_value_as` caller is `Provenance::Human`;
  shop reads (`read_integration_values`), bring-back and research record no step; `ai_suggest` records none;
  `Fill defaults` is the only `act` step marked `not_an_edit`. Tape: only `outcome.reading` with `origin = Live`
  signals; stored readings (window-classified), repeats, malformed and negative items produce no live reading.
  Tests: each row's test fails on the wrong outcome (C1(b) receives a real `Stored` reading, so an origin-blind signal
  would fail it; C3 asserts the "Fill defaults" step was recorded, so a recorded-step signal would fail it). H1–H8
  hold (port in core names no device or platform; commands stay thin). Assumptions: none contradicts 09D MC-MG9 §1 (d)
  or 10I. Notes N1–N3 → `backlog_tape/MT1A_activity_signal.md` (plan Goal vs C1(b) on presses during a memory sync;
  negative presses not activity; type/identity signals have no row).
