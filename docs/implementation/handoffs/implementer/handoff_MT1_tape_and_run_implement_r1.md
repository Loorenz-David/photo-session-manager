---
plan: MT1_tape_and_run
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex (07:17–08:12, U1 and a first draft of U2–U4), completed by claude-opus-5.5 after codex's capacity limit
---

# MT1 tape and run: implement r1 handoff

## What was built

There is nothing new on screen yet. All of MT1 is backend: the tape connection, the measuring run, and the commands the
popup (MT2) and Settings › Tape (MT4) will call.

- **The tape (U1).** A tape port with a status, candidates, a sync request, battery, and measurements. The tape service
  remembers the last 4096 readings per device, so a repeated reading is ignored. A reading counts as *stored* when it
  arrives within 2 s of a sync request; otherwise it is *live*. Only live readings measure. The service also keeps the
  status sentence ("No tape chosen — pick one in Settings › Tape", "Turn Bluetooth on" …) and Health's `tape` line.
- **The measuring run (U2).** One run per active session:
  - It has two pages, Properties and Dimensions, and a position on a guide step.
  - A live reading fills the chosen step. The step stays on screen for 500 ms (review pause), then the run moves to the
    next empty step, never wrapping around.
  - An Extensions-style list step asks "How many Extensions?" once per visit, then fills entry by entry.
  - Each kind of write has its own Undo label: `Measure Width`, `Type Depth`, `Set Extension count`. A form edit stays
    `Edit …`.
  - Every change sends one whole, revisioned snapshot. A run closes for one of these reasons: done, views left, session
    switched, re-armed, item changed.
- **The runtime (U3).** The run's holder lives outside the App, so a Settings save that rebuilds the App keeps the run.
  The next press writes through the new App.
  - The holder's event observer only queues session events. `pump` and `wake` process them under the run lock.
  - A rebuilt App gets Health `tape` back.
  - With no tape bound, the app uses `NoTape`, and typing still works.
  - `DevTape` is a debug-only development tape, started with `PSM_DEV_TAPE=1`. The command `tape_dev_press` drives it.
- **The guide's count field (U4).**
  - A list dimension (Extensions) can name a whole-number field (`extensions`) that holds its count. Sets can override
    it.
  - Changing the dimension's field clears the count field in the Original and in every set, in one transaction.
  - Two new columns are added: `count_key` on the dimension tables, and `count_key` + `count_changed` on set changes.
- **Commands, events, window (U4).**
  - The §4.5 commands are all `pub async fn` and answer typed DTOs, so `bindings.ts` carries their shapes.
  - Three events: `measuring_changed`, `tape_changed`, `tape_candidates_changed`.
  - The window bridge keeps the highest measuring revision and writes the tape state whole. Query keys, reads and the
    read guard are appended at the end of their lists.
  - The tape choice is saved in the settings slot `tape: {device_id, name}`, which does not rebuild the App.
  - Guide notes were added to `02`–`05`.

## Tests → criterion rows

- **One test per row**, named `mt1_c<row>`:
  - `crates/testkit/tests/suite/tape/`:
    - `mt1_tape.rs`: C1–C4
    - `mt1_run.rs`: C5–C10
    - `mt1_writes.rs`: C11–C15
    - `mt1_settings.rs`: C16, C17(a,d), C18(a), C19, C20(c)
  - `apps/desktop/src-tauri/src/mt_tests.rs`:
    - `mt1_c17bc_*`: C17(b), C17(c)
    - `mt1_c18b_*`: C18(b)
    - `mt1_c20a_*`: C20(a), every §4.5 command invoked through IPC
    - `mt1_c20b_*`: C20(b)
  - `apps/desktop/src/lib/query/__tests__/mt1_bridge.test.ts`: C18(c).
  - C20(d): the unchanged `cr30_read_guard.test.ts` is green with the new exports.
- **Unit tests** for the plan's core mechanisms are in `crates/core/src/mechanisms/measuring.rs` (5): next-empty without
  wrap, the own list before later steps, all 11 acceptance-table rows, the review pause ending at exactly 500 ms, forms
  and numbers.
- **Counts:** `tape::` has 89 tests, all passing; `psm-desktop --lib` has 157, all passing.
- **Tests the relaunch strengthened** (the codex drafts were weaker):
  - **C7(a,b)** (unavailable reasons): four reasons, using another integration's fields and an inch-only Dimension.
  - **C11(c):** checked against what a form edit does.
  - **C12(c):** the exact label sequence.
  - **C14(d):** min/max values.
  - **C15(c,e).**
  - **C16(a):** the whole run is equal after the rebuild.
  - **C17(c):** Health is cleared on forget.
  - **C18(a):** exactly 7 events.
  - **C18(b):** new.
  - **C19(a):** rule keys `shape`, `material`, then `extensions`.
  - **C20(a):** every command.
  - **C20(c):** the name, the candidate name, and reconnecting → connected.

## Assumptions

Delegated choices, or the smallest option consistent with 10I:

1. **`has_properties` callback kept** (U2/U4 delegated choice). Properties counts as present when the item has
   Properties fields, or when its item type is empty. An untyped item therefore opens on Properties, where its type can
   be chosen (MC-MT12).
2. **`pump()` keeps going** when one input fails. It logs `measuring.pump error=<code>` and returns the first error,
   so a single bad reading cannot stall later ones.
3. **`wake()` moves the run only at a deadline:** `next_deadline() <= now`.
4. **A measured write the store refuses** logs `measuring.write_failed` and sets notice `write_failed` ("<label> could
   not be saved"). The run then moves on; the command does not fail.
5. **`TestTape` keeps a shadow `TapeService`** for U1's reading/state rows, beside the real runtime.
6. **C19(a)–(c) are asserted at `MeasuringRuntime`,** which the commands call one-to-one. C20(a) covers the command
   layer and the DTO shapes.
7. **C19(a)'s `item_types`** is compared with the picker's own source (`session_actions::item_types`). There is no shop
   in that fixture, so the list is empty.

## Deviations

1. **`AttributesService::set_value_as` checks a Decimal field's min/max for `Measure` and `Type`,** storing
   `valid=false`. MC-MT10 assumes `set_value` already does this, but today MC-9 checks limits only for decimal-list
   entries. The form's `Edit` path is unchanged. This is a candidate to fold back into 10I or MC-9 (see What happens
   next).
2. **C15(a) passes `Some("shopify")`** where the row says `None`. Without an integration there are no form fields, so
   the count field is rightly refused.
3. **C11(c)** says "dirties a published session", but MC-6 says attribute edits never move `change_seq`. Neither a
   measured write nor a form edit dirties a published session today. The test asserts that measuring does exactly what
   a form edit does.
4. **`TestTape::start_following` takes `Arc<Mutex<TestApp>>`** so the test can rebuild the App the runtime follows.
5. **Codex had added a `SessionChanged` emit after measured writes.** I removed it, because the contract asks only for
   `kept.item_changed`.
6. **`tape_scan` and `tape_reconnect` answer `Result<(), CommandError>`** rather than nothing. The project's
   `commands_are_async` rule needs `pub async fn`, and an async command that borrows `State` must return `Result`.
7. **Registry entries are appended at the ends of their lists** (`keys.ts`, `reads.ts`, `readGuard.ts`, the
   `bridge.ts` subscriptions, `collect_commands!`), per master_plan_tape §3.
8. **One checkpoint covers U2–U4** instead of one per unit. Codex wrote the three units interleaved and left them
   uncommitted.

**Declared additions used** (plan §"Declared additions"):

- `count_key: None` in the `GuideDimension` literals of `crates/research-tool/src/guide.rs` and
  `crates/research/src/illustrator/place.rs`.
- The new columns in `p01_storage_identity.rs`.
- `dimension_guide_count_field_set` and `dimension_guide_set_count_field_set` in the `id2_c29c` command list in
  `lib.rs`.
- **Same kind, not named in the plan:** the same column lists in `illustrator/ic2_sets.rs` (including its column count
  6 → 8) and `illustrator/id2_guide.rs`.

## Files changed

**Write perimeter, U1 (`50679e3f`):**

- `crates/core/src/domain/tape.rs`, `crates/core/src/ports/tape.rs`
- `crates/core/src/mechanisms/tape.rs`, `crates/core/src/services/tape.rs`
- `crates/core/src/{domain,mechanisms,ports,services}/mod.rs`
- `crates/testkit/src/{fake_tape.rs, tape.rs, lib.rs}`
- `crates/testkit/tests/suite/main.rs`, `crates/testkit/tests/suite/tape/{mod.rs, mt1_tape.rs}`

**U2–U4 (`dcffa51e`), core:**

- `crates/core/src/domain/{measuring.rs (new), dimension_guide.rs, mod.rs}`
- `crates/core/src/{error.rs, events.rs}`
- `crates/core/src/mechanisms/{measuring.rs (new), dimension_guide.rs, tape.rs (lint), mod.rs}`
- `crates/core/src/services/{measuring.rs (new), attributes.rs, dimension_guide.rs, settings.rs, tape.rs, mod.rs}`

**U2–U4, infra and integrations:**

- `crates/infra/src/{settings_file.rs, sqlite/ensure.rs, sqlite/guide.rs, sqlite/store.rs}`
- `crates/integrations/src/measuring/{mod.rs, properties.rs, no_tape.rs, dev_tape.rs}` (new)
- `crates/integrations/src/{lib.rs, session_actions.rs}`
- `crates/research-tool/src/guide.rs`, `crates/research/src/illustrator/place.rs` (declared literals)

**U2–U4, testkit:**

- `crates/testkit/src/{fake_tape.rs, tape.rs}`
- `crates/testkit/tests/suite/tape/{mod.rs, mt1_tape.rs, mt1_run.rs, mt1_writes.rs, mt1_settings.rs}`
- `crates/testkit/tests/suite/{p01_storage_identity.rs, illustrator/ic2_sets.rs, illustrator/id2_guide.rs}`

**U2–U4, desktop:**

- `apps/desktop/src-tauri/src/commands/{measuring.rs (new), dimension_guide.rs, mod.rs}`
- `apps/desktop/src-tauri/src/{lib.rs, mt_tests.rs (new)}`
- `apps/desktop/src/services/{bindings.ts (regenerated), measuring.ts (new), dimensionGuide.ts}`
- `apps/desktop/src/lib/query/{keys.ts, reads.ts, readGuard.ts, bridge.ts, __tests__/mt1_bridge.test.ts (new)}`

**U2–U4, docs:**

- `docs/guide/{02_architecture, 03_rules_and_principles, 04_change_impact, 05_working}.md`
- `docs/implementation/plans/MT1_tape_and_run.md` (tracker line and Review log only)

**Close (`see Checkpoint SHA`):** `crates/testkit/tests/suite/tape/mt1_settings.rs` (C20(c) tightened) and this handoff.

**Not touched:** no archgraph or tool-recorded state; no other role's prompt or handoff; no other phase's tracker row;
the intention's status.

## Checkpoint SHA

1. `50679e3f`: CHECKPOINT (not approved): MT1 U1 tape service (codex)
2. `dcffa51e`: CHECKPOINT (not approved): MT1 U2–U4 measuring run, runtime, count field, commands; tracker
   IMPLEMENTED, Review log
3. The handoff commit: CHECKPOINT (not approved): MT1 implement r1 handoff, C20(c) tightened. Its SHA is the one
   `git log -1 -- docs/implementation/handoffs/implementer/handoff_MT1_tape_and_run_implement_r1.md` prints.

## Stamp

The closing gate (master_plan_tape §7.3) ran in order on 2026-12-12:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| `cargo test --workspace --no-fail-fast` | first run: two research literals missing `count_key` (a declared addition), fixed. Second run: 4 failures, all caused by this change: the column lists in `p01_storage_identity`, `ic2_c1a` and `id2_c1a`, and `p17_tests::commands_are_async` (the measuring commands were not `pub async fn`). Fixed, then re-ran the failing files: `psm-desktop --lib` 157 ok; testkit `tape:: illustrator:: p01_storage_identity::` 253 ok; `psm-core --lib` 303 ok. The other targets were already green on that run (testkit suite 2415 passed before the fixes). |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: 11 `collapsible_if`, fixed by `cargo clippy --fix -p psm-core` (our files only). Re-run: exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 296 files, 2126 tests passed |
| After C20(c) tightening | `cargo clippy -p psm-testkit --all-targets -D warnings` exit 0, `tape::` 89 ok, fmt check exit 0 |

**Pre-existing failures:** none.

## Manual try-out

There is nothing new on screen yet. On this Mac, about 5 minutes:

1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo test -p psm-testkit --test suite -- tape::`: every line ends `ok` (89 tests).
3. `cargo test -p psm-testkit --test suite -- tape::mt1_tape::mt1_c2d`: the 1 000-reading burst fills nothing.
(The development tape, `PSM_DEV_TAPE=1` in a debug build, has no screen yet. Its presses come with MT2/MT4 through
`tape_dev_press`, and its behaviour is checked by `mt1_c20b` and `mt1_c20c`.)

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
