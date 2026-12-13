---
plan: MT1A_activity_signal
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# MT1A_activity_signal — review r1

**Gate:** the plan's Tracker line read `IMPLEMENTED 2026-12-12`; checkpoint `a046d335` is in `git log`. Passed.

## Verified correct
- **Perimeter.** `git show --stat a046d335`: 20 paths, exactly the handoff's "Files changed" (code 12, tests 2, docs 6).
  The deviations outside U1's Files list (`session_actions.rs`, `commands/items.rs`, `integrations/src/work/mod.rs`,
  `master_plan_tape.md` §4.12) are disclosed and justified. No code changed after the checkpoint (`git diff a046d335 HEAD
  -- crates apps` empty; clean tree).
- **Checks run on that tree:** `cargo test -p psm-testkit --test suite manager::` 222 passed · `… tape::` 90 passed ·
  `cargo clippy --workspace --all-targets -- -D warnings` clean · `cargo fmt --all -- --check` 0 · `npm run typecheck` 0.
  The implementer's full-suite stamp (2641 passed, `npm test` 2207) stands: same tree.
- **The signal (`ports/activity.rs`, `WorkService::activity`).** The MG3 photo rule moved verbatim (tracked session, or
  same item via `work_facts`). Every other source marks activity. `input`, `phone_action` and `photo_committed` are thin
  calls of it. `work_input`, `phone_signal` and `PhotoSignal` call it. The `ActivitySignal` impl logs a recording error
  and never fails the caller.
- **Edits through History.** `record` → `record_held(…, edit=true)`. The signal goes out after `drop(op)`, and every
  caller records after its store transaction commits (review ×6, composition ×2, template placement, attributes `act`),
  so the tracker's store read cannot deadlock against an open transaction. Undo/redo signal on success and on
  `StepCannotApply`, not on "nothing to undo". `set_activity` runs on every `App::build`, so it follows rebuilds.
- **Write-path enumeration (Assumption 8) checked against the code.** Every `set_value`/`set_value_as` caller passes
  `Provenance::Human` (commands/attributes ×2, search ×2, `session_actions::write_field`, measuring ×2). Other writes
  record no step and send no signal: `read_integration_values` (plain transaction), `item_pick` adopt/refresh, bring-back
  (`retire_session`) and research (no attribute writes). `ai_suggest` records no step. `Fill defaults` is the only `act`
  step marked `not_an_edit`. `ItemsService::set_type` is shared with shop reads, which is why the signal sits in
  `session_actions::set_type` (the photographer's entry). That placement is correct.
- **Tape.** Only `outcome.reading` with `origin == Live` sends `TapePress`, before the run sees the reading. Inside the
  sync window, `TapeService` turns items into `Stored` readings. Repeats, malformed and negative items produce no
  reading. The early `(self.handles)()?` adds no new failure: `with_ctx` needs the same handles.
- **Rows → tests (each read; each fails on a wrong outcome).**
  - C1(a): press with no run → S7 task, values unchanged.
  - C1(b): a real `Stored` reading is delivered, so an origin-blind signal fails it. The repeat and malformed cases
    reach the runtime.
  - C2(a): `type_value` → task + `width`=88.
  - C2(b): human `set_value` with history → task. This is the service the form command wraps.
  - C2(c): undo and redo each from idle → task, value gone/back.
  - C3: `ai_suggest` → Nothing. `fill_defaults` → Nothing while asserting the step was recorded, so a recorded-step
    signal would fail it.
  - C4: MG3 tests unedited (not in the diff) and green.
  - C5: not configured → no fake-Manager call, `Off(NotConfigured)`, undo applied; `tape::` green.
  - No test touches internals; the over-engineering test passes.
- **Assumptions 1–8:** none contradicts 09D MC-MG9 §1 (d) or 10I §Time in Manager. Assumption 4 ("Edit counts in any
  session") matches "any input the photographer makes". Assumption 6 (a negative press is not a reading) matches 10I
  §Device behaviour. All are reported to the owner in the narrative.
- **H1–H8.** H1: nothing new is written externally. H7: the core port names no device, app or platform ("tape" is
  already a core domain term since MT1). H8: `work_input` and `item_update_identity` stay thin, and the logic lives in
  core/integrations. H2–H6 are untouched. No secrets and no live services.
- **Guide:** `02_architecture.md` (the signal and its sources) and `04_change_impact.md` (a new input → signal or step)
  are updated and accurate. The MT3 plan carries only its one "MT1A hook" line.

## Findings
None blocking (B1–B4 clear).

## Notes written to backlog
`docs/implementation/backlog_tape/MT1A_activity_signal.md` (the plan's named location for this track):
- N1: the plan's Goal says a press during a memory sync signals, but row C1(b) says it does not. The code follows the
  row and 10I. Plan lesson.
- N2: a refused negative press sends no signal (it makes no reading). This matches the book; the owner can widen it.
- N3: the item-type and SKU/barcode signals have no row or test. Informational.

**Lessons for the plans:** keep a plan's Goal examples consistent with its rows (N1). When a plan lists "edits that
record no step", give at least one of them a row, so the beside-the-write path is proven, not only the history path.

## Mutation-probe declaration
None (flow.md §4: no probes; production code was not edited). Files written by this review: this handoff, the
plan's Tracker line and Review log entry, `docs/implementation/narratives/MT1A_activity_signal.md`,
`docs/implementation/backlog_tape/MT1A_activity_signal.md`. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
