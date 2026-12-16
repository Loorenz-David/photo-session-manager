---
plan: UCa_illustrator_runtime
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# Review — UCa_illustrator_runtime, round 1

Gate: the plan's tracker line read `IMPLEMENTED`. Checkpoint `ac46aa51` is in `git log`. Process authority:
`docs/process/flow.md` §5 (blocking only for B1–B4; no mutation regime).

## Verified correct
- **Perimeter.** `git show --stat ac46aa51` lists exactly the 30 paths the handoff declares: production, tests, guide
  02/04/05, the plan file and `bindings.ts`. The handoff itself was committed separately by the runner (`1c48c122`).
  The phase made one checkpoint for both units instead of one per unit. This is disclosed (an interrupted Codex
  session left them interleaved) and is a note, not a finding.
- **Checks, run by the reviewer on the checkpoint tree (clean):**

  | Check | Result |
  |---|---|
  | `cargo test -p psm-research --test engine uca_` | 28 passed, 0 failed |
  | `cargo test -p psm-research --lib uca_` | 3 passed, 0 failed |
  | `cargo test -p psm-illustrate --lib mask::` | 1 passed, 0 failed |
  | `cargo test -p psm-desktop uca_` | 1 passed, 0 failed |
  | `cargo test -p psm-testkit --test suite` | 2743 passed, 0 failed |
  | `cargo test -p psm-research --test engine` | 732 passed, 0 failed |
  | clippy `-D warnings` | green |
  | `fmt --check` | green |
  | `npm run typecheck` | green |

  The implementer's full app suite ran before its closing-gate rewrite of the overview query, so the reviewer
  re-ran the app suite and the engine once. The implementer's `npm test` stamp (2349) stands: no UI file changed
  besides the generated bindings, and typecheck is green.
- **Production against §6 contracts.**
  - **LF.** With no PNG from `style:1`, a cut-out present and `local_fallback` off, the run delivers nothing and
    sets `failure = plain_failure(why)`. That value becomes the run's `error` and every view's `reason`. With no
    cut-out the run keeps `NO_CUTOUT_REASON`, unchanged in UCa as §8 says. `illustrator.failed` is logged for every
    run that ends with no drawing.
  - **plain_failure.** The words match LF.2 exactly. Credit and quota are matched case-insensitively.
  - **Settings.** `local_fallback` defaults to false, and `validate` uses the exact refusal text.
  - **CD.** `latest_styled_drawing` decides both Draw→Place and the trigger's `drawn`. A `place` run's own drawing
    lookup in `go` is unchanged (CD.2).
  - **RT.** `Queued::Busy{running}` becomes `IllustrationBusy{drawing|waiting}` in all five actions. Use other
    checks for a busy run before it swaps. Tap still stores its tap first (TP2). A refused queue logs
    `queue_refused` and emits no event.
  - **QS.1.** `run_places` gives a running run `before` 0, and a queued run its index in start order plus the
    number of running runs. It is app-wide and shares `runs_in_line` with `line()`.
  - **QS.2.** A card is `queued` with `queue_before` or `drawing`, from its source photo's open run. Removed rows
    are excluded.
  - **QS.3.** `IllustrationsChanged` and `ResearchChanged` are emitted after the queue insert and after
    `start_run`.
  - **QS.4.** One grouped `UNION` query, index-driven (`cr32_query_plans` green with no allowed exception). The
    state precedence, the `needs` and `failed` counts (with `needs_approval`) and the published-only-while-open
    rule match the contract. Sessions listed only for the illustrator have research state `none`.
  - **FP.1.** Redraw reads `container_sources`, and an empty slot is refused.
  - **FP.2.** A photo is a candidate when it is ready, has no styled drawing and has no open run. Then either it
    never had a run, or the latest out-of-date mark of its container is newer than every run of P and P's latest
    run did not fail. "Latest mark" is equivalent to "some view with no run since its mark".
  - **FU.** The asked-with values come from `go` before the questions. The follow-up is queued only when a drawing
    was delivered, `auto` is on and the session is unpublished. A line counts only if it was unplaced, had no
    human points and was not left out. Busy is ignored.
  - **DL.** Every delivered drawing logs one line in §4.6 order: the PNG header size, `Mask::stats` of the cleared
    silhouette, the cut-out bbox and `style_rect` to 3 decimals. A place run logs `none` for mask and crop.
- **Rows.** Each of the 36 rows has one test at the row's boundary. Each test asserts the row's exact outcome and
  would fail on a wrong one. Examples checked by reading what each test would do against a broken production:
  - C4(a) fails if Draw still used `latest_drawing`.
  - C6(d) fails if the trigger ignored CD, because the follow rule would queue B.
  - C6(b) checks the card both before and after B's result.
  - C9(a) counts exactly one `IllustrationsChanged` and no event on refusal.
  - C5(a) checks `code_and_data`, one open run and one `queue_refused` line.
  - C11(a) builds its expected line from the stored PNG.
  - C2(b) pins the one `style:1` call's three attempt rows (MC-A9 retry) and no check call. This is a correct
    reading of "one style call recorded (failed)".
- **Re-derivations.** All are premise-only: `local_fallback: true` added to the code-drawing tests, card
  `drawing` → `queued`, the event count 1 → 3 (QS.3), defaults 9 → 10 fields. Each is declared with its old and new
  outcome. No test that expected `Ok` from a busy action needed changing.
- **Assumptions 1–10.** None contradicts the book. Assumption 3 (a card's queue state follows its drawing's source
  photo) is what row C6(b) requires. It does leave book §27.4 ("every action shows its new state on the card") open
  for Redraw on an out-of-date card. This is a UCb and plan matter (note 1), not a defect here. Assumption 5's
  −0.30 is correct; the plan's −0.70 was a slip.
- **H1–H8.**
  - No external write and no RAW access.
  - No new pixel decoding: only a PNG header read and masks the illustrator already computes.
  - The queue stays one run per (item, photo).
  - The core error is platform-free.
  - Commands only map DTOs, with optional TS fields.
  - Tests use fakes only, with synthetic keys.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
Written to `docs/implementation/backlog_uc_illustrator/UCa_illustrator_runtime.md` (new; the plan names this file):
1. Redraw on an out-of-date card never shows `queued` on that card. Book §27.4 vs row C6(b); for UCb and the
   orchestrator.
2. A refused Tap still emits `IllustrationsChanged`, so UCb's refusal words may clear at once (RT.3).
3. An out-of-credit 429 is still retried three times (MC-A9). There is no cost, only a delay.
4. Plan slip in the C11(c) bullet: −0.70 should be −0.30.
5. FP.2's `latest_failed` branch has no test of its own. C6(e) is ended by the "run since the mark" rule instead.
6. One checkpoint was made for two units.
7. The implementer's full-suite stamp predated the closing-gate fix. The reviewer re-ran it green.

## Write perimeter of this session
- `docs/implementation/backlog_uc_illustrator/UCa_illustrator_runtime.md` (new)
- `docs/implementation/plans/UCa_illustrator_runtime.md` (Tracker line → APPROVED; Review log entry appended)
- `docs/implementation/narratives/UCa_illustrator_runtime.md`
- this handoff

No production or test file was edited, and no probe was applied. Nothing was committed.

## For the orchestrator (fold upstream)
- **UCb.** Decide whether an out-of-date card shows the run of the photo now in its slot. Without that, RT.4's
  "Waiting…" after Redraw on such a card must end on the next `illustrations_changed` or after 4 s (note 1).
- **UCb.** RT.3 refusal words for Tap the piece must survive the `illustrations_changed` that accompanies the
  refusal (note 2).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
