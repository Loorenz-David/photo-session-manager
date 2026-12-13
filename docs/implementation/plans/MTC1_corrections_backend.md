---
phase: MTC1_corrections_backend
title: Corrections after the hardware check, backend — the measuring drawing is the view's example drawing (one file per view, the lines' points over it), counts without a count field, the not-measured mark, no sync window for the T1M
difficulty: normal
projection: no
depends_on: [MT5_reekon_adapter]
blocked_on: none
---
# MTC1 — Corrections after the hardware check, backend (book `10I` §Corrections after the hardware check 1, 2, 4, 5; changelog D46)

**Tracker:** APPROVED 2026-12-12 (opus) — re-review r2: B1-1 resolved at `0ddb23a3` (perimeter = the allowed files); no blocking item left; notes N1–N4 stay in `backlog_tape/MTC1_corrections_backend.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MT5_reekon_adapter.md`.) Written by the orchestrator 2026-12-12 from the owner's use of the
build with the real tape (screenshots: "6 of 7 measured" with every row showing a value; "How many extensions?" asked
again while both entries were stored; an empty grey square for steps without a line and at Done) and the diagnosis
recorded in D46.

## Goal
1. **The view's example drawing is the measuring drawing** (10I §Corrections 1–2). Today `MeasuringService` gives each
   step a `StepDrawing { view_id, view_name, line_id }` and the screens render a new image per line
   (`illustrationRender` / `illustrationReferenceRender`, `crates/research/src/illustrator/actions.rs` ~1747–1801: decode,
   clear, encode a 1600 px webp per call, 2.3–2.5 s each; phone `/api/phone/v1/measuring/drawing` and `/lines` in
   `crates/integrations/src/phone/measuring.rs` 335–400). Replace that with **one read per run** that returns, for every
   view of the run's guide (in view order): `view_id`, `view_name`, the **example drawing** of the view's own shot
   (`dimension_guide_views.container_id`; `dimension_view_examples` row with `state = ready`) as a file the screens can
   load (Mac: its path for `convertFileSrc`, as `illustrationUrl` does; phone: a route serving the bytes by view, with a
   strong cache header keyed by the drawing's sha), its pixel `width` × `height`, and its lines placed **exactly as the
   Views page places them** (`IllustratorSetup::lines_on_example(view_id, set_id)` with the run's guide set; each line:
   `line_id`, `dimension_id`, ends `a`, `b` as fractions 0–1 of the drawing, `null` when unplaced). A view without a
   ready example has `drawing = null` and its lines still listed. The phone may get a smaller copy (≤ 1024 px long side,
   made once per sha and kept on disk) — record the choice. Each step keeps `drawing: { view_id, line_id }` (or `null`
   when its dimension has no line on any view) so the screens pick the view and the line from the one read.
   The per-step render paths stop being used by measuring (`/measuring/drawing` and `/measuring/lines` are removed; the
   illustrator's own renders stay for the illustrator). Keep as guide's backend stays (its data is still offered on
   Views, VA-D9); MTC2 removes its button.
2. **Counts without a count field** (10I §Corrections 4, MC-MT8). Today a list step without a count field counts as
   measured only while it is the current step (`services/measuring.rs` ~246–249 takes the count from the count field
   only; the run's answer lives in one `current_count` slot cleared by `enter`, `mechanisms/measuring.rs` ~70, ~320).
   New rule for every step, current or not: the count is the count field's value; else the run's answer **for that
   step**, kept in a per-step map for the whole run (leaving the step and returning never asks again; a later answer
   replaces it); else the **stored list's length** when it has entries (book 10I §Corrections 4 as amended after round 1). The step asks "How many …?" only when none of the three
   exists. The `n of m measured` total and Done's "k not measured" use the same rule.
3. **The not-measured mark** (10I §Corrections 4). Every step view carries `measured: bool` (the rule the total uses),
   so a row can be marked. It goes to both screens through the run snapshot (MC-MT11) and the bindings.
4. **No sync window for the T1M** (10I §Corrections 5). The production adapter (`ReekonTape::new` / `started`, no memory
   request since D45) reports `connected` directly after subscribing: it no longer emits `SyncRequested` on connect.
   `with_memory_request` (the check's `--request-memory`) and `manual` keep emitting it. The tape service keeps its window
   code. A live press right after connecting fills the current step.

**Not here:** any screen (MTC2 Mac, MTC3 phone); the zoom (computed by the screens from the line's points); the instant
lane (MTC3).

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase, one unit. Run the **Unit test commands**, then make a `CHECKPOINT (not approved):` commit.
- **Row ids** `MTC1·C<n>(<row>)`; tests named after their row (`mtc1_c2a_stored_list_length_is_the_count`).
- **Open details:** book `10I` §Corrections after the hardware check, MC-MT8, MC-MT11, MC-MT4, MC-MT13; `08E` MC-VA1,
  VA-D12; then the smallest option. Record each under **Assumptions**.
- **Test home:** `crates/testkit/tests/suite/tape/mtc1_corrections.rs` (new; its `mod` line in `tape/mod.rs`). Harness:
  MT1's run helpers (`tape/mt1_run.rs`), MT3's phone helpers (`tape/mt3_phone.rs`), MT5's `Rig` (`tape/mt5_reekon.rs`);
  an example drawing is made the way `illustrator/va3a_drafts.rs` makes one (no AI call).
- **Reviewer notes** go to `docs/implementation/backlog_tape/MTC1_corrections_backend.md`.

## U1 — Drawings, counts, the mark, the connect

**Files:** `crates/core/src/services/measuring.rs`, `crates/core/src/mechanisms/measuring.rs`, the port the run uses to
read the guide's example drawings and lines (in `crates/core/src/ports/` or beside the illustrator's existing port —
your choice, recorded; core names no device or platform), `crates/research/src/illustrator/{setup.rs,api.rs}` and
`crates/research/src/api_impl.rs` (only to expose what the run needs), `crates/integrations/src/lib.rs` (wiring),
`crates/integrations/src/phone/{measuring.rs,routes.rs}`, `crates/integrations/src/measuring/reekon/adapter.rs`,
`apps/desktop/src-tauri/src/commands/measuring.rs` (one thin command for the run's drawings) and its registration in `apps/desktop/src-tauri/src/lib.rs`, `crates/core/src/domain/measuring.rs` (`StepView.measured`, the drawings read's types), the command DTOs that mirror them, `apps/desktop/src/services/bindings.ts`
(regenerated), `crates/testkit/tests/suite/tape/{mod.rs,mtc1_corrections.rs}`, existing `tape/` tests only where a
row's old expectation is superseded by D46 (name each in the handoff), `docs/guide/{02_architecture.md,04_change_impact.md}`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MTC1·C1(a) | the run's drawings read (Mac command) | a guide with views V1 (example ready, lines for dimensions 1, 2) and V2 (no example; a line for dimension 3); a run open | two views in order; V1 `drawing` = the example's file with its width × height; V1's lines' `a`/`b` equal `lines_on_example(V1, set)`'s; V2 `drawing = null`, its line listed | 10I §Corrections 1 |
| MTC1·C1(b) | same | the run's item belongs to a guide set (IC2) that moves a line | the points are the set's (`lines_on_example(view, Some(set))`) | 10I §Corrections 1 |
| MTC1·C1(c) | step views | the run above; dimension 4 has no line on any view | steps 1–3 carry `drawing { view_id, line_id }` of their line; step 4 `drawing = null` | 10I §Corrections 2 |
| MTC1·C1(d) | phone routes | the phone reads the run's drawings, then the V1 drawing file twice | the same views and points as C1(a); the file's bytes with a cache header keyed by sha; `/measuring/drawing` and `/measuring/lines` answer 404 | 10I §Corrections 2 |
| MTC1·C2(a) | run steps | list dimension L without a count field, stored list `[16, 25]`, run on another step | L `measured = true`, count 2; the total counts it | 10I §Corrections 4 |
| MTC1·C2(b) | run steps | L without a count field, nothing stored; run reaches L, answers 2, measures one entry, moves to the next step, comes back | asked once; on return no question, count 2, entry 2 is the current | 10I §Corrections 4 |
| MTC1·C2(c) | run steps | L **with** a count field holding 3, stored list of 2 | count 3 (the field wins), `measured = false` | MC-MT8 |
| MTC1·C3 | snapshot (Mac event and phone socket) | the run of C2(a) with one other step empty | every step view has `measured`; exactly the empty one is `false`; "k not measured" = 1 | 10I §Corrections 4 |
| MTC1·C4(a) | `ReekonTape` (`Rig::without_memory`) | a good script: connect, subscribe | events `status Connecting`, `battery 82`, `status Connected`; no `sync` | 10I §Corrections 5 |
| MTC1·C4(b) | tape runtime + run | connected without memory; one live item 0.5 s after subscribing with the Dimensions page on step 1 | step 1 written; no "Tape memory still loading" | 10I §Corrections 5 |
| MTC1·C4(c) | `ReekonTape::manual` | as MT5·C5(a) | unchanged (`sync` still emitted) | D45 `--request-memory` |

**Unit test commands:** `cargo test -p psm-testkit --test suite tape::` · `cargo test -p psm-testkit --test suite illustrator::` ·
`cargo test -p psm-integrations --lib measuring` · `cargo check --workspace`.

## Files expected to change
As U1 **Files**. Nothing else under `apps/desktop/src/` than the regenerated bindings (the screens move in MTC2/MTC3;
until then the old screens may show no drawing — acceptable between milestones, never on approval of MTC3).

## Delegated choices (implementer decides; record under Assumptions)
- The read's name and shape (registry: `master_plan_tape.md` §4, new section "MTC1"); whether the drawings ride in the
  snapshot or a separate read (a separate read is preferred: they do not change during a run).
- The phone's smaller copy (size, format) or the original file.
- Where the per-step answered counts live (`Run` field) and how they serialise in a snapshot.

## Closing gate
`master_plan_tape.md` §7.3, once, in order.

## Guide files
`docs/guide/02_architecture.md` (measuring drawings = the view's example; one read per run), `04_change_impact.md`
(changing a view's example drawing or lines changes the measuring drawing; a list's count rule).

## Continuation after round 1 (orchestrator, 2026-12-12)
Round 1 (Codex) stopped BLOCKED at checkpoint `1d2502f5` (C2(a), C2(c), C4(a)–(c) built and green; MT1·C14 expectations
updated under D46). Resolved: (1) the C2(b) contradiction — the run's answer comes **before** the stored length (book
and Goal 2 amended), so C2(b) stands as written; (2) the perimeter — U1 Files now include `crates/core/src/domain/measuring.rs`,
the command's registration in `apps/desktop/src-tauri/src/lib.rs` and the command DTOs. Continue from `1d2502f5`:
adjust the count order, then build C1(a)–(d), C2(b), C3 and run the closing gate.

## Review log

- 2026-12-12 re-review r2 (opus, APPROVED). **Perimeter:** `git show --stat 0ddb23a3` = `crates/core/src/services/measuring.rs`,
  `crates/testkit/tests/suite/tape/mtc1_corrections.rs` (both allowed by B1-1) and this plan file (Tracker + Review log);
  `0ddb23a3..9dee96dc` adds only the runner's fix handoff and re-review prompt. **B1-1 resolved as its correction said:**
  `step_views` gives the current step `run.current_count` alone, so a list step in `asking_count` has `count = None` and
  `has_value` returns false (`mechanisms/measuring.rs` `has_value` DecimalList branch), so `measured = false` and
  `empty_count` includes it. `mtc1_c2b` now asserts `count None`, `measured false`, `empty_count 4` while asked; the
  pre-fix values (`Some(0)`, true, 3) were observed by the r1 probe, so the assertions can fail on the defect. **Changed seam
  read:** non-current steps keep field → answer → non-empty stored length; a current `Ready` step keeps the count
  `read_count` set on entering (`set_position` sets `AskingCount` only for a DecimalList with `current_count` None, so a
  current list step in `Ready` always has `Some`); `entries` while asked are `shown = max(0, 0) = 0`, as before;
  `next_empty` skips its own-list branch for `count None` and goes strictly forward, so it is unchanged; `CountQuestion` /
  `PhoneCard` prefill `step.count ?? (stored > 0 ? stored : null)`, so there is no 0 prefill while asked. **Checks (clean tree
  `9dee96dc`, one cargo command at a time):** `tape::` 131, `psm-core --lib` 321, clippy `-D warnings`, fmt, typecheck all
  green. The fix's suite-`phone` 188 stamp is cited (same production tree). No triage items. Verdict APPROVED; N1–N4 are
  unchanged in the backlog.

- 2026-12-12 fix r2 (opus, fix 1). **B1-1:** `MeasuringService::step_views` no longer gives the current step in `asking_count` the stored list length; its count is `run.current_count` (`None` while asked), so the step reports `measured = false` and is counted in `empty_count` (MC-MT7, 10I §Corrections 4). `mtc1_c2b` now asserts, while asked, `count == None`, `measured == false`, `empty_count == 4`. Checks: `tape::` 131, suite `phone` 188, `psm-core --lib` 321, clippy, fmt, typecheck green. No divergences.

- 2026-12-12 review r1 (opus, CHANGES_REQUESTED). **Verified:** perimeter `1d2502f5^..29d35ae4` = the declared files
  (deviations `mt_tests.rs`, `tape_check_bin.rs`, `fixtures.ts`, `master_plan_tape.md`, the `mt1_writes.rs` C14 and
  `mt3_phone.rs` C8 removals all declared and superseded by D46); reviewer checks green on clean `78dfb162` (`tape::` 131,
  `illustrator::` 144, suite `phone` 188, integrations lib 191, `tape_check_bin` 2, core measuring 6, desktop `mt_tests` 6,
  clippy, fmt, typecheck, vitest measuring+phone 545). C1(a)–(d), C2(a)–(c), C4(a)–(c) hold at their boundaries; the
  phone file route caches immutably only when the URL's sha equals the ready row's; H1–H8 hold; no assumption contradicts
  10I. **B1-1 (route: production):** `MeasuringService::step_views` gives the current list step in `asking_count` the
  count `Some(list.len())` = `Some(0)` (asking now happens only with an empty list), so `has_value` is true: the step
  reports `measured = true` and `empty_count` leaves it out (probe on `table()`: choose step 3 → `AskingCount`,
  `count Some(0)`, `measured true`, `empty_count 3` of 4; after leaving it `measured false`, `empty_count 4`). Contradicts
  10I §Corrections 4 / MC-MT7 (unknown count = no value) and Goal 2–3. Fix: while asking, the count is unknown (`None`);
  extend a C2/C3 test with the asking state. Notes N1–N4 in `backlog_tape/MTC1_corrections_backend.md`. Lesson: count
  rows should enumerate the step's states (not current · current ready · current asking).

- 2026-12-12 implement r1 continuation (codex): completed the view-example drawing read for the Mac command and paired phone, including effective guide-set points, ready PNG metadata, a sha-keyed phone file route, and removal of the per-step render routes. The snapshot now marks each step `measured` from the same rule as `empty_count`; per-step run answers precede stored-list length. The prior checkpoint `1d2502f5` supplies the production T1M direct-connect change. Assumptions: a separate read is used because the examples stay fixed during a run; the phone receives the original PNG with a run-scoped relative URL and immutable cache when its sha matches; the existing `IllustratorApi` is the port for examples and placed lines; `StepDrawing.view_name` stays temporarily for the pre-MTC2/MTC3 screens. Deviations: `master_plan_tape.md` gains the required MTC1 registry; the measuring UI test fixture gained the new required DTO field; stale D44 and D45 test fixtures in `mt_tests.rs` and `tape_check_bin.rs` were corrected after the closing gate exposed them. `mt3_phone.rs` C8(a)–(d) tests and their now-unused fixture were removed because D46 replaces per-step illustration rendering and kept-reference fallback with the example drawing routes. The full gate was run before the checkpoint to honour the wrapper's single-commit rule; only failing targets and changed phase tests were rerun afterward. Sandbox-only gate failures: Apple Vision ANE model (three `psm-illustrate` tests) and `/bin/ps` (five `cr18_smooth_updates` tests). No Bluetooth scan, camera, Capture One, or network service was used.

- 2026-12-12 implement r1 (codex, BLOCKED): completed the independent T1M direct-connect path and the book's list-count precedence (count field, nonempty stored list, per-step run answer). Added boundary tests for C2(a) count/total, C2(c) count/total, C4(a), C4(b); MT5 C5(a) retains the memory-request event for C4(c). Updated MT1 C14(a)/(b) expectations superseded by D46. C2(b) is contradictory: the book's ordered rule makes a one-entry stored list override an earlier answer of two when returning, while the criterion requires count two. C3 and C1 require `crates/core/src/domain/measuring.rs` to add snapshot fields, outside U1's Files perimeter; C1's new Tauri command also requires registering it in `apps/desktop/src-tauri/src/lib.rs`, likewise outside the perimeter. These are plan defects, so the tracker stays NOT_STARTED and the complete closing gate was not run. No owner decision was made.
