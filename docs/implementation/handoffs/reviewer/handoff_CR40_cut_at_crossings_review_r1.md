---
plan: CR40_cut_at_crossings
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# Handoff — CR40_cut_at_crossings, review r1

**Verdict: APPROVED_WITH_NOTES.** No blocking finding (B1–B4). Three notes go to the backlog.

## Gate
- The tracker showed `IMPLEMENTED`. Checkpoints `f9da6e43` (U1) and `ebce8957` (U2) are in `git log`.
- No code path changed after `ebce8957`. HEAD `92dd7940` adds only the closing commit (Tracker, Review log, implement
  handoff) and the review prompt.

## Verified correct
- **Perimeter.** `git diff --stat f9da6e43^ ebce8957` lists 29 paths, exactly the handoff's declared files: engine
  `cross.rs` (new), `layer.rs`, `lib.rs`, the test `cr40_crossings.rs` + `main.rs`; research `place.rs`, `setup.rs`,
  `api.rs`, `api_impl.rs`, `cr40_cut_at_crossings.rs` + `main.rs`; desktop `view_setup.rs`, `lib.rs`, `bindings.ts`,
  `viewSetup.ts`, `keys.ts`, `reads.ts`, `readGuard.ts`, `ViewsPage.tsx`, `TryOnPanel.tsx`, `words.ts`,
  `cr40_crossings.test.tsx`; the guide 02/03/04. The declared test changes (`cr37_nothing_to_draw.rs`,
  `cr39_beside_the_part.rs`, `va3b_mocks.ts`, `va5b_try_on.test.tsx`, `BlockingFinish`) match the plan. `cr37_c7c`'s
  assertion `1` → `LAYOUT_VERSION` is forced by its declared fixture change and keeps its meaning. Nothing extra,
  nothing missing.
- **Checks (Review mode, run once each, one after the other).**
  | Command | Result |
  |---|---|
  | `cargo test -p psm-illustrate --test engine -- cr40_` | 18 passed |
  | `cargo test -p psm-research --test engine -- cr40_ cr37_` | 32 passed |
  | `cd apps/desktop && npx vitest run src/features/settings/__tests__/cr40_crossings.test.tsx` | 10 passed |
  The implementer's full-suite stamp (three per-crate `cargo test` runs, clippy, fmt, typecheck, `npm test` 2107) is
  on the same code tree and stands.
- **Review-mode reading checks.**
  - `line_svg` takes its extension strokes only from `cross::strokes` (`strokes.lines[i].extensions[*].pieces`). The
    rest of its output is untouched: the same `path` call, colour, width and highlight, and the same dimension,
    ticks and number code. `extension_wholes` repeats the formulas used before CR40, so with no crossing
    `pieces == [whole]` and the output is byte for byte as before (Invariant XG5).
  - Only extensions are ever cut. Removed stretches are collected per extension only; `DimensionDimension` has
    `cut: None`, and dimension segments, ticks and number boxes are never changed (Invariant XG3).
  - The shared-guide test (`shared_guide`) uses the dimension line's ends `a`/`b`, point-to-segment distance `≤ tick`
    and `|cos θ| < MIN_CROSSING_SIN`. It exempts only dimension segments and ticks (XG2 (e)).
  - XG7 (b): an `extent` line with `Origin::Rule` is placed again on the opposite side with `lines::place` when a mask
    is given. Without a mask it keeps its ends (Assumption 3). `r'` is the lowest row on the other side not held by
    another placed, labelled Outside line. A side is suggested only for an Outside + Straight line, and only when
    `there < now − tick`. Beside lines use their landed `spec.side`.
  - `layout_outdated` is `version < 3`, `LAYOUT_VERSION` = 3. `actions.rs` (`redraw_shape` and its guards) is not in
    the diff.
  - No card, session DTO, event or phone read gains crossings. They appear only in `setup.rs` (`try_on`,
    `example_crossings`), `place.rs` (`Composed`), the API trait and its implementation, `view_setup.rs`, `lib.rs`
    (registration in both lists, `BlockingFinish`), the bindings, and the Views page and Try on panel.
  - `example_crossings` and Try on's crossings make no provider call, start no run and write nothing. `example_crossings`
    reads the guide, the example row, the example file and `published_drawn` only (C7(a), (b), (d) assert calls and runs
    unchanged).
  - No line's side or row is written anywhere for a crossing.
- **The geometry against XG1–XG4.**
  - XG1 (c)–(e): the number gap, the slash ticks and the number box follow the plan (`label_at`, swapped past 45°).
  - XG2: segments are closed; parallel segments and `|sin θ| < 0.17` do not cross; a line never crosses one with the
    same `spec.id`; the order is XG2 (f)'s.
  - XG3 (a): on a tie within 1 px the later line is cut.
  - XG4: `H = 2.5·lw`; a segment crossing removes `H/|sin θ|` each side; a number removes its box grown by `2·lw`.
    Stretches are clipped to `[0, L]` and merged when they touch. Pieces under `4·lw` are dropped, except the one
    ending at `L`.
- **XG8 and XG9.**
  - `compose_view`'s pairs use the cleared drawing's `from_alpha` mask and its bbox, as `compose` does.
    `example_crossings` uses the example's alpha mask with `published_drawn(…, None)`, which is what `example_render`
    draws.
  - `qk.viewCrossings` sits under `['view','lines',viewId]` (`staleTime: 0`), is listed as a READ in `readGuard.ts`
    and is read only through `reads.viewCrossings`.
  - `crossingRows` follows XG9 (c): an unordered pair; names by majority, a tie going to the earliest; a side only when
    every holding result agrees on it; rows ordered by `n`, then first appearance.
  - The words match §6 v26.
- **Every criterion row (35).** Each test observes its row's outcome at the row's boundary and fails on a wrong
  outcome:
  - C1–C4: exact crossing lists (kind, lines, cut, at), exact pieces within `1e-3`, exact SVG paths, exact pixels.
  - C5: the exact log count, version, sha, approval and `session_changes`.
  - C6: exact `LinePair`s.
  - C7: exact `Crossing`s and calls/runs unchanged.
  - C8–C9: exact paragraph text, order and absence.
  None of them accepts several outcomes or asserts its own fixture. The over-engineering test passes: no test reads
  internals, call counts or query text.
- **Assumptions (implementer).** None contradicts book `08D` §24 or XG.
  - (1) The research fixture's one-pixel shelf notch is a fixture change only; every row's expected outcome is the
    plan's.
  - (2) C2(a)'s crossing order is XG2 (f)'s.
  - (3)–(9) are the smallest options consistent with XG7–XG9 and §4.35. They are reported in plain words in the
    narrative.
- **Hard constraints H1–H8.** H1: no external write. H2: no RAW touched. H3: no new pixel processing, only the
  illustrator's own vector layer (already sanctioned) drawing gaps. H4: the recompose is idempotent (C5(c)). H5: no UI
  automation. H6: no commerce dependency. H7: no platform concepts in core. H8: the logic is in the engine and the
  research service, and the command is thin. No secrets, no live services in the suite.
- **The guide** (02/03/04) gained the rows the plan names. Not stale.

## Findings
None blocking. None should-fix.

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR40_cut_at_crossings.md` (the plan's named destination for reviewer notes):
1. `compose_view` computes `cross::pairs` on every composition (shooting, recompose, Try on), but only Try on reads it.
   XG8 (a) asks for this, so it is a lesson for the contract: compute the pairs in `try_on` only.
2. `cr40_c8c`'s second half waits a fixed 20 ms before asserting that there is no note. Today it bites, but on a very
   slow machine it could pass before the read lands. Low.
3. Stale cross-references that the orchestrator folds, as the v26 notes say: book `08D` §16 rule 2,
   `master_plan_illustrator.md` §4.1, `master_plan_settings.md` EX/TO.

### Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 pairs computed on every composition | the next plan that touches `compose_view` or Try on (contract lesson for XG8 (a)) |
| 2 fixed wait in `cr40_c8c` | the next window-test pass on the Settings Views page |
| 3 stale cross-references | the orchestrator's next book/master-plan fold |

## Lessons for the plans
- XG8 (a) puts Settings-only data (`Composed.crossings`) on a type every composition produces. A contract that names a
  single reader should compute the data at that reader.
- The plan's research fixture `table_rgb()` (a closed silhouette) cannot pass `clear_white` + the backstop. Fixtures
  meant for the drawn path need an opening to the background. Worth a line in the corrections master plan's fixture
  guidance.

## Write perimeter (this session)
- `docs/implementation/plans/CR40_cut_at_crossings.md` (the Tracker line → APPROVED, and the Review log entry
  "review r1").
- `docs/implementation/narratives/CR40_cut_at_crossings.md` (rewritten from the planning draft).
- `docs/implementation/backlog_corrections/CR40_cut_at_crossings.md` (new).
- This handoff.
- Mutation probes: none (flow.md §4). No production or test file was touched. Nothing committed (the runner commits).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
