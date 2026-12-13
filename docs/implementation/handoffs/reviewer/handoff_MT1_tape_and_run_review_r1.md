---
plan: MT1_tape_and_run
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-12
actor: opus (claude-opus-5.5, pipeline-reviewer)
---

# MT1 tape and run: review r1

**Verdict: CHANGES_REQUESTED.** There are two blocking findings, both small. The backend is otherwise sound and the
full closing gate is green.

## Gate

- The tracker read `IMPLEMENTED`.
- Checkpoints `50679e3f` (U1), `dcffa51e` (U2–U4) and `6c9849d7` (handoff, C20(c)) are all in `git log`.
- **Perimeter.** The committed paths in `50679e3f`, `dcffa51e` and `6c9849d7` equal the handoff's declared files. That
  includes the declared additions: the research crates' `count_key: None` literals, and the column lists in
  `p01_storage_identity`, `ic2_sets` and `id2_guide`. One checkpoint covers U2–U4; the implementer declared this
  (deviation 8). The pipeline commits in between touch only `docs/implementation`, `docs/process/flow.md` and
  `tools/pipeline`. Nothing outside the perimeter was found.

## Checks run (master_plan_tape §7.3, once, in order)

Tree: `dc2c84ac`, which is `6c9849d7` plus the review prompt only.

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| `cargo test --workspace --no-fail-fast` | exit 0. testkit suite 2418, psm-core 303, psm-desktop 157, psm-integrations 171, research 704 / 136 / 34, illustrate 11, others green |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 296 files, 2126 tests passed |

The plan's Closing gate section names §7.3. The implementer's stamp was a partial re-run after fixes, so I ran the whole
gate once. The suite ran in the harness background after the 10-minute foreground limit, as the only cargo process.

## Verified correct

I checked each of these by reading the code and then the test that proves it.

**Tape service (MC-MT4)**
- The order is negative → duplicate → reading.
- Refused items and repeats still move the sync window.
- The window: `open` at sync, end = item + 2 000 ms, `stored` iff `mono < end`, close at `now ≥ end`. This is proven
  by the `SyncWindow` unit test and C2(b), and through the run by C2(d).
- The 4 096-pair memory is per device, oldest out first. Proven by the unit test and C1(c).
- `reading_id` format.
- All 13 status texts are pinned exactly in the `status_text` unit test.
- Health `tape` is set or cleared on the runtime's state (C4(b), C4(c), C16(e), C17(c)).
- `TapeChanged` and `TapeCandidatesChanged` fire once per real change, from the runtime (C4(d), C4(e)).

**The run (MC-MT6, MC-MT7, MC-MT11)**
- Arming on Properties or Dimensions, joining, re-arming when the item changes without an event, Unassigned refused,
  and a non-active session refused.
- The five close reasons.
- `run_changed` for a stale `run_id`: nothing written and `rev` unchanged.
- The 11-row acceptance table, in first-match order. It has a unit test, and rows 1–11 are each exercised through the
  runtime in C8/C9.
- The sink stamps `received_at` at emit, which makes the "before arming" and "before ready" cases decidable (C8(c),
  C8(g)).
- The 500 ms pause: 499 still reviewing, 500 moved. A second press restarts the pause from its own reading.
- Next-empty goes forward only, never wraps, and fills its own list first.
- An invalid stored value counts as empty.
- The order is fixed until Back then Continue.
- An outside write shows without moving the run, and is emitted only when the content changed.

**Writing (MC-MT3, MC-MT8, MC-MT9, MC-MT10)**
- Values are rounded up: `ceil(um / 10 000)` in i64.
- Value forms: decimal string, list, Dimension `{value, unit: "cm"}`.
- Provenance is human.
- The undo verbs Measure, Type and Set never coalesce; the form's Edit still does.
- An equal value adds no undo step.
- Out-of-limits values are kept, marked invalid, and get a notice.
- No shop mutation happens (H1).
- List entries are contiguous; entries beyond the count are shown and kept.
- One count per visit.
- The count question: prefill, write and label, 0…99, and the field's own min/max.
- The count field: storage (idempotent `ensure_tape_columns`), its two refusal reasons, the set override and bring-back
  (the row is deleted), and clearing in the Original and every set when the field becomes a non-list.

**The holder, settings and commands (MC-MT5, MC-MT6, MC-MT9, MC-MT11, MC-MT12, MC-MT14)**
- The holder lives outside `App` with per-action handles. Across a Settings rebuild the run is equal, the next press
  writes through the new store and history, and Health is re-applied.
- The observer only queues, so there is no lock taken inside an emit.
- The `tape` settings slot does not rebuild the App.
- `tape_choose` and `tape_forget` save the slot, then call the port.
- `startup` tells the port only when a tape is saved.
- The commands are thin, `pub async`, and run in `spawn_blocking`. Their DTO JSON equals the core serde: C18(b) for
  the snapshot, C17(b) for the tape state.
- The bridge keeps the highest `rev` and writes the tape state whole.
- The read guard is green.
- `DevTape`, its wiring and `tape_dev_press` sit behind `cfg(debug_assertions)`. The release `with_debug_tape_command`
  is the identity.

**Hard constraints**
- H1: no integration call on any measuring write (C11(c)).
- H3: no pixels.
- H4: idempotent column ensure.
- H7: no device concepts in core tables. One brand word appears in a user text; see note N4.
- H8: the commands only convert DTOs; the logic is in core and integrations.
- No Bluetooth dependency was added, and the suite needs no tape, shop or network.
- The guide files 02–05 were updated.

## Findings

### B1-1 · route: production · A typed value on a list step writes the wrong entry

- **What is wrong.** `MeasuringService::type_value` (`crates/core/src/services/measuring.rs`, `type_value`) first
  calls `choose`, which moves the run to the first missing entry. It then calls `write(ctx, Position { step, entry }, …)`
  with the caller's own `entry`, and `write` falls back to `p.entry.unwrap_or(1)`. The typed number therefore goes to
  the requested entry, not to the one the run chose. I confirmed this with a probe test (test file only, reverted).
  Setup: count field `extensions = 3`, stored `extension_lengths = ["60"]`.
  - `type_value(run, 3, None, "70")` stored `["70"]`: entry 1 was overwritten. The expected result is `["60","70"]`.
  - `type_value(run, 3, Some(3), "71")` answered `Err(invalid_value)`. The first missing entry should have been filled.
- **Authority.**
  - 10I MC-MT7, Typed values: "the service chooses q, then handles the typed value as row 11". Row 11 writes the
    current position.
  - MC-MT7, Choosing: "Choosing a list entry beyond the first missing one chooses the first missing one (no gaps,
    MC-MT8)".
  - MC-MT8: entries are contiguous.
  - The command `measuring_type(run_id, step, entry: Option<u32>, text)` (master_plan_tape §4.5) accepts both inputs.
- **Correction.** After `choose`, write to the position the run now holds (`run.position`), not to the requested
  `Position`. Add one behaviour test with the two inputs above:
  - `None` appends at the first missing entry.
  - An entry past the first missing one fills the first missing one.
- **Files the fix may touch:** `crates/core/src/services/measuring.rs`, `crates/testkit/tests/suite/tape/mt1_writes.rs`.

### B2-1 · route: production · U1's tape-state rows read the harness's copy of the tape service

- **What is wrong.** `TestTape` (`crates/testkit/src/tape.rs`) keeps a second `TapeService`, which the harness feeds
  from its own sink.
  - `TestTape::state()` returns that copy's state.
  - `TestTape::wake()` calls `self.service.advance(...)` on the copy before `runtime.wake()`.

  Rows C2(a) (status and text), C2(b) (`connected`), C2(c), C2(e) (window end), C3(b) and C3(c) (note), C4(a) and
  C4(f) therefore assert a state the harness produced itself. The state the screens receive (`tape_get`,
  `tape_changed`) is `runtime.tape_state()`.

  Concrete case: if `MeasuringRuntime::wake` stopped advancing its tape service, an empty sync would leave the tape
  menu on "Loading tape memory…" until the next press. Every one of these tests would still pass. No other test asserts
  the runtime's status after a window closed by `wake`; C16(b) asserts only the run.
- **Authority.**
  - flow §5 B2: "its test cannot fail on a wrong outcome (… asserts the fixture …)".
  - The plan's U1 harness: `TestTape::start` is "a `MeasuringRuntime::manual` … with a `FakeTape`", and the rows'
    boundary is "`TestTape` (tape service)".
  - master_plan_tape §3: "Rust rows on the production path".
  - Implementer assumption 5 declared the copy; that is what is being judged here.
- **Correction.** `TestTape::state()` reads `self.runtime.tape_state()`, and `TestTape::wake()` no longer advances the
  copy. The copy may stay as the source of `readings()`, since the runtime does not expose readings.
- **Files the fix may touch:** `crates/testkit/src/tape.rs`, and `crates/testkit/tests/suite/tape/mt1_tape.rs` only if
  an assertion has to follow.

## Assumptions read (flow §6)

None contradicts 10I.
1. An untyped item opens on Properties. This is consistent with MC-MT12: with no item type, Properties offers the type
   choice.
2. The pump keeps going past one failed input.
3. `wake` moves the run only at a deadline.
4. A failed measured write becomes a `write_failed` notice and the run moves on.
5. The harness's copy of the tape service. Acceptable for reading rows (note N6); not acceptable for state rows (B2-1).
6. C19 is asserted at the runtime (note N7).
7. `item_types` is compared with the picker's own source.

The deviations are reported for fold-back:
- `set_value_as` checks limits for Measure and Type only (note N5).
- C15(a) passes the shop integration, because without one the form has no fields.
- C11(c) asserts "as a form edit does". Under MC-6 neither moves `change_seq`, so the book's "becomes dirty" premise
  does not hold today.

## Notes written to backlog

`docs/implementation/backlog_tape/MT1_tape_and_run.md` (new; the place the plan names) holds N1–N8, with a one-line
pointer in `docs/implementation/backlog.md`:
- N1: two pumpers can swap events once MT5's adapter emits from its own thread.
- N2: a change made before a command error is not emitted, and `rev` skips.
- N3: typing during the count question.
- N4: the brand word in a core status text.
- N5: out-of-limits is checked only for measured and typed values (fold-back).
- N6: the reading rows read the copy.
- N7: the Properties DTO is proven only at the runtime.
- N8: two names for the note file.

### Carry-forward dispositions

| Note | Destination |
|---|---|
| N1 | MT5 |
| N2 | the MT1 fix (same seam as B1-1) or MT2 |
| N3 | orchestrator (book wording), MT2 plan |
| N4 | MT5 |
| N5 | orchestrator → owner (10I MC-MT10 / 05A MC-9 fold-back) |
| N6 | none (note) |
| N7 | MT2 |
| N8 | orchestrator (review prompt template) |

## Lessons for the plans

- MC-MT7's typed-value rule should say that the write goes to the position the choose settled on, and what typing does
  in `asking_count` (N3). A row "typed value on a list step with no entry / a later entry" would have caught B1-1.
- A harness row ("`TestTape` (tape service)") should name which instance it observes. "The runtime's tape state" would
  have prevented B2-1.

## Probe declaration and write perimeter

- **Probe.** I appended one temporary test (`zz_review_probe_typed_list_entry`) to
  `crates/testkit/tests/suite/tape/mt1_writes.rs`, ran it once, and restored the file with `git checkout`. `shasum -c`
  confirmed it is byte-identical. No production file was touched. The only side effects were TestApp temp dirs and the
  rebuilt test binary in `target/`.
- **Files written by this review:**
  - this handoff
  - `docs/implementation/backlog_tape/MT1_tape_and_run.md` (new)
  - one appended line in `docs/implementation/backlog.md`
  - the Tracker line and one Review log entry in `docs/implementation/plans/MT1_tape_and_run.md`
- **Not written:** the narrative, which is written only on approval. No other role's files, no other phase's tracker,
  no archgraph. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. N5 (should the Mac form also mark out-of-limits lengths invalid?) is a fold-back for the orchestrator to raise
with the owner at a phase end. It does not hold this phase.
