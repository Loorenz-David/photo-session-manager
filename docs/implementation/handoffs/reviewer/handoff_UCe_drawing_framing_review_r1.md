---
plan: UCe_drawing_framing
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus (pipeline-reviewer, claude-opus-5.5)
---
# Review — UCe_drawing_framing, round 1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Four notes went to the backlog.

## Gate
- Tracker read `IMPLEMENTED`. Checkpoints `3cdf6d60` (U1), `f8e2a6cb` (U2) and `b7b99890` (closing) are all in
  `git log`.
- Perimeter: `git diff --stat 3cdf6d60^ b7b99890` matches the handoff's declared files: the plan's U1/U2 lists plus the
  disclosed `ComposeStage.tsx` (exports `drawnBox`), `workspace.css`, `id3_strip.test.tsx`, `id2_guide.rs`, the plan
  file and the handoff. `bindings.ts` is at `apps/desktop/src/services/` (the plan wrote `src/bindings.ts`, and the
  real file is the one the handoff names). No extra or missing path.

## Checks (run once by the reviewer, tree = `b7b99890` + the runner's prompt commit)
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate --test engine uce_frame::` | 3 ok |
| `cargo test -p psm-research --test engine uce_framing::` | 11 ok |
| `cargo test -p psm-research --test engine -- id2_ cr35_shape:: id3_` | 83 ok |
| `cargo test -p psm-testkit --test suite illustrator::` | 152 ok |
| `cargo test -p psm-testkit --test suite p01_storage_identity` | 20 ok |
| `cargo test -p psm-desktop --lib -- id2_c29c export_bindings` | 2 ok; `bindings.ts` unchanged |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` | clean |
| `npx vitest run src/features/workspace src/features/form src/features/compose` | 101 files / 689 ok |

The implementer's full-suite stamp stands. Its one failure, `p29 … c8b` (`NotFound("job-2")`), is a render-job flake
already seen on other branches, and no drawing code is involved.

## Verified correct
- **Frame engine (C1).** `frame.rs` follows MC-28 the way `infra/imaging/render.rs` does: the clockwise turn index map
  `(H0−1−y, x)`, the flip after the turns in the turned frame, straighten sampling at `c + R(−θ)(p − c)` about the
  turned centre, and MC-27's pixel rect (half away from zero, kept inside). The continuous `turn` map `(h0−y, x)`
  agrees with the pixel-centre index map, and the forward `straighten` is the transpose of the inverse. So
  `map_point`/`unmap_point` are exact inverses, and C1(c) proves that on 20 points with turn, flip, 3° and a crop.
  C1(a) (149, 300) is the right image of (300, 50). C1(b) deviation: the plan's pixel (300, 50) lies outside columns
  100–299, so the corrected fixture (299 → 199) tests the same rule. This is a plan defect, not a code one.
- **One loading point (FR.6).** Every session-drawing reader in `actions.rs` goes through `framed_of` →
  `place::framed_drawing`: line changes (~474), value changes (~707), shape/layout redraw (~846), not on piece (~1355),
  points set (~1417) and get (~1506), keep as guide (~1736), render (~1893). So does the run's compose (`run.rs`
  ~1003). The model stages (check, spots, example) and the answer acceptance stay on the unframed layer, as FR.6 (1)
  says. No raw `cleared_drawing` call is left outside the model stages and the guide setup, which has no session drawing.
- **Stored coordinates.** `compose_framed` unmaps the geometry it stores, and `points_set` unmaps framed fractions
  before storing them. `settled_framed` re-places from stored answers mapped into the framed layer. `map_geometry`
  marks a line whose end leaves the crop as unplaced (`no_outline` / `parts_not_found`).
- **FR.3 clearing.** `put_illustration` clears `framing` when `drawing_id` changes, and `swap_attempts` clears it on
  Use other (through the session key, after the query-plan fix). The run keeps the framing only for
  `delivery.existing` with the same `drawing_id`.
- **Commands (C2).** `frame_set` validates with `mechanisms::composition::validate` on the PNG's size, refuses
  `split`, recomposes once through `store_redrawn` (→ `DrawingChange::Redrawn`, C6), logs
  `illustrator.framed … calls=0` and sends one `illustrations_changed`. C2(c) is covered by the three frame commands
  added to `id2_c29c`'s list.
- **Tests per row.** Each row's test observes the row's outcome at its boundary and would fail on a wrong one:
  portrait vs landscape (`as_drawn`, L4); byte equality for clear (C4(d)) and for the place run (C5(a)); the parsed
  framing; exact counts of the log line and the event; mapped points checked against `map_point` of the stored ends;
  stored ends unchanged within 1e-6 and `human_points` byte-equal (C3(b)); framed sizes against `framed_size`; the UI
  rows check the exact command, its count and its JSON, plus the absence of every other write. No test is coupled to
  internals (over-engineering test passed).
- **Screens.** `useComposeGesture` was narrowed to `{id, composition}`, and `CompositionSection`'s `photo` is optional,
  which hides Normal/Split and the output preview. The 27 compose test files pass unchanged. Done holds the machine's
  saves and sends the last values once (nothing when they are unchanged). Cancel sends nothing. Reset framing clears
  once and closes. The editor invalidates `qk.drawingFrame` and `qk.points` (L15).
- **Assumptions.** None contradicts 08D §28.5 or the plan. The narrower frameable set (to check / needs check / needs
  points) is reported to the owner in the narrative.
- **H1–H8.** No write to an external platform. No RAW is touched. The pixel work is the illustrator's own drawing
  composition (08D §28.5, owner 2026-12-16) and adds nothing to photos. Tauri commands are thin. `psm-illustrate` still
  depends on no `psm-*` crate (HD7). The suite stays free of hardware and live services.

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog_uc_illustrator/UCe_drawing_framing.md`, with a pointer line in
`docs/implementation/backlog.md`:
1. The photo tool's picture (`rotate(turns·90deg) scaleX(±1)`, reused by the drawing tool) applies flip before turn,
   while both MC-28 renderers turn and then flip. With an odd turn plus Flip, the result is a half turn from the
   preview. This predates the phase and now reaches drawings. Found by reading, not probed.
2. `frame_set` writes `framing` and the recomposed row in two transactions (H4). The next recomposition repairs it.
3. The frameable states are listed twice (engine `frameable`, window `FRAMEABLE`).
4. Plan lesson: C1(b)'s fixture pixel lay outside its own crop.

## Lessons for the plans
- Check fixture pixels against half-open ranges when a crop is part of the row (C1(b)).
- A plan that reuses a tool across subjects (photos → drawings) should name one row that compares the tool's preview
  with the renderer's output for a non-trivial turn + flip. That row would have caught note 1 in the photo phases.

## Write perimeter (this session)
- `docs/implementation/handoffs/reviewer/handoff_UCe_drawing_framing_review_r1.md` (this file)
- `docs/implementation/narratives/UCe_drawing_framing.md`
- `docs/implementation/backlog_uc_illustrator/UCe_drawing_framing.md` (new)
- `docs/implementation/backlog.md` (one appended line)
- `docs/implementation/plans/UCe_drawing_framing.md` (Tracker line and one Review log entry)
- No production or test file touched. No probe files (flow.md §4). No tool-recorded state. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
