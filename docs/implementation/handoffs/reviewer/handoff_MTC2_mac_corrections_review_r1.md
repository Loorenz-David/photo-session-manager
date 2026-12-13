---
plan: MTC2_mac_corrections
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus (pipeline-reviewer)
---
# Review — MTC2_mac_corrections, round 1

**Gate.** Passed:
- the plan's Tracker line read `IMPLEMENTED`;
- checkpoints `e573dddf` and `4f0ba229` exist in `git log`;
- `MTC1_corrections_backend` is APPROVED.

**Authorities read.**
- `docs/process/flow.md` (it wins);
- `master_plan_tape.md` §2–§4.13, §7;
- book 10I: §The design, and §Corrections after the hardware check 1–4 and 8;
- chapter 01 H1–H8;
- the plan;
- the implementer handoff;
- the design's `renderVals`;
- MTC1's reviewer notes N1–N4.

## Verified correct
**Perimeter.** `git diff --stat e573dddf^ 4f0ba229` (38 paths) matches the handoff's Files list and its declared
Deviations. The deviations are `crates/core/src/services/attributes.rs` (`clear_values`),
`crates/integrations/src/measuring/mod.rs` (`MeasuringRuntime::start_over`), `lib/query/readGuard.ts`,
`lib/measuring/words.ts`, and the older tests changed by the removals. The range also holds the orchestrator's plan and
state commit `3115de52`. Two plan-listed files were not needed and are unchanged: `StepCard.tsx` and
`domain/measuring.rs`. The runner's commit `aaea5d8c` holds the `KeepAsGuideDialog.tsx` deletion and the §4.13
registry, which is note N1.

**Checks**, run once, one at a time:
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::` | 134 passed |
| `cd apps/desktop && npx vitest run src/features/measuring src/lib/measuring src/features/workspace src/lib/query` | 341 passed |
| `npm run typecheck` | clean |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |

The implementer's full §7.3 stamp stands (4588 Rust, 2288 UI); nothing contradicts it.

**Rows.** For each row I read the production code, then the test.
| Row | Production | Test observes / would fail if wrong |
|---|---|---|
| C1(a) | `StepDrawing`: `useWindowQuery(reads.measuringDrawings(run_id))`; one `new Image()` per view with a drawing; `targetOf` picks the step's own view; every placed line drawn as SVG through `letterbox`/`inFrame`; no render import | One read (called once across three steps), both srcs preloaded, V1's src, the current line's exact ends through the letterbox, one faint line, the exact transform, render mocks never called |
| C1(b) | `shown = target if kept === null or ready.has(target.src), else kept` | V1's src and line 11 stay until V2's `load` fires; then V2 with line 21; back to a loaded V1 at once |
| C1(c) | No own line, or Done (`step = null`): the first view with a drawing, `lineId = null`, so the zoom is `WHOLE` | From V2: Front's src, the `WHOLE` transform, no current line, both lines faint, for the no-line step and for Done |
| C1(d) | `src = null` renders `NO_DRAWING`, with the name kept | The exact words, the name, no `<img>` |
| C2(a)–(c) | `zoomToLine` re-derived against 10I §Corrections 3 and `renderVals`: the context box (15 % at each end; across, the larger of 40 % of the length and 20 % of the shorter side), × 0.86, clamped to [1, 2.5], the letterbox, edge-keeping offsets | (a): the exact formula, ≥ 1.35, both ends in the frame, the letterboxed y ≠ 0.26 × 520, no empty band; (b): exactly 2.5 and centred; (c): exactly `{1, 0, 0}` |
| C3 | `Row missing = available && !measured` (also for a list's empty entries within the count); the mark replaces "—" only when there is no value | Exactly one marked row (Depth), its text, the dot, and Done's "1 not measured" |
| C4 | The `keep` action, its label, `onKeep` and the dialog are removed | No "Keep as guide" on any card state or in the large view; the service is never called. The removed id3 tests were Keep-only |
| C5 | `DimensionsStrip` key `${view_id}:${shot}:${at}`; `LeftOutLines` key `${line_id}:${at}` | The fixture repeats views 1 and 2 and a left-out line id, so the old `key={card.view_id}` would warn. The test measures one step and asserts no "same key" `console.error` |
| C6(a) | `MeasuringService::start_over`: refuses outside Dimensions; takes the keys of the available steps; one `AttributesService::act` (one undo step "Start over", `Edit` signal through `record_held`); then clears `answered_counts`, `last_write` and the notice, and enters `first_empty` | Width, depth, height and the list are `None`; the property is kept; every step is unmeasured; the position is step 0; the count question comes back; the undo label is "Start over"; the signal is exactly `[Edit]`; one undo restores 78 and `[16, 25]` and the prior label |
| C6(b) | Refused before any run change when 0 values were cleared; the phone route goes through the `run_action!` macro and `action_by` with the request id | The runtime: `invalid_value`, snapshot unchanged, no undo step. The phone: 400 `invalid_value` and no step; the same `X-PSM-Request` twice gives an identical answer and one step ("Type Depth" restored under it) |
| C6(c) | `TapeMenu`: the entry only on Dimensions, disabled by `anyMeasured`; a Radix confirm with the book's words; `runAction(measuringStartOver)` | The confirm's exact text and Cancel; nothing is called before confirming; called once with run 3; the card is Width; Cancel calls nothing; disabled with nothing measured; absent on Properties |

**Assumptions** (handoff): none contradicts 10I. They are:
- the other lines are faint;
- a CSS ease, off under reduced motion;
- a failed file counts as ready;
- the first view is the first with a drawing in the read's order;
- the scope of Start over (every available dimension key; answers and `last_write` cleared; refused with nothing live);
- C6(a) starts from step 3;
- the words are shared constants.

Each is in the narrative in plain words.

**Hard constraints.** H1–H8 hold:
- no external write (H1);
- the command (`measuring_start_over`, one line) and the phone route (the macro) are thin, and the logic is in
  `psm-core` (H8);
- nothing device-specific was added to core (H7);
- the request id makes the phone action idempotent (H4).

No live service, no Bluetooth, no secrets.

**Guide.** `02_architecture.md` and `04_change_impact.md` are updated for the drawing read, the zoom, Start over and
the removal.

**Earlier notes settled.** MTC1 N4 (mark only available rows) is honoured. MTC1 N1 (the guide's count order) was
settled by MTC1's fix.

## Findings
None blocking (B1–B4). Seven notes are below.

## Notes written to backlog
In `docs/implementation/backlog_tape/MTC2_mac_corrections.md`, with a pointer line in `docs/implementation/backlog.md`:
1. **N1:** the dialog deletion and the §4.13 registry are in the runner's `aaea5d8c`, not a checkpoint, and the
   handoff's Files list omits `master_plan_tape.md`.
2. **N2:** on a fresh run, every non-current row says "Not measured" (the plan's rule taken literally). This is told to
   the owner.
3. **N3:** the frame is still blank in three cases: while the drawings read loads; when the read fails (together with
   MTC1 N3); and when no view has a drawing.
4. **N4:** Start over clears like the form's Clear (provenance kept, `cleared` feedback), not as a `Provenance::Human`
   write. Nothing visible changes for values from the tape or typing.
5. **N5:** MTC1 N2 is still open. The Mac commands are proved at the runtime, and the drawings DTO was checked by
   reading.
6. **N6:** Keep as guide's service export, read-guard entry and Rust command have no UI caller left.
7. **N7:** strip card keys include the position.

## Files written by this review
- `docs/implementation/handoffs/reviewer/handoff_MTC2_mac_corrections_review_r1.md` (this file)
- `docs/implementation/plans/MTC2_mac_corrections.md`: the Tracker line, and an appended Review log entry
- `docs/implementation/narratives/MTC2_mac_corrections.md`: rewritten from the built result
- `docs/implementation/backlog_tape/MTC2_mac_corrections.md`: new
- `docs/implementation/backlog.md`: one appended line

No production code or test was edited, and no probe was applied. Nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
