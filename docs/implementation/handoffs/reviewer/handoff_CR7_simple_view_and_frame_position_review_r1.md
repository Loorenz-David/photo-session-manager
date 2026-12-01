---
plan: CR7_simple_view_and_frame_position
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-29
actor: claude-opus-5.5 (pipeline-reviewer)
---
# CR7 — review r1 handoff

**Verdict: APPROVED_WITH_NOTES.** Simplified view (U1), double-tap back to basic (U2) and frame position (U3) are
built as SV, DT and FP say; all 30 rows have a boundary test that fails on a wrong outcome; nothing blocks (B1–B4).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
Tracker IMPLEMENTED; checkpoints `48546a27` (U1), `87a87faf` (U2), `e648d8ba` (U3), `d9f58981` (close) in `git log`.
Intention RATIFIED. Passed.

## Verified correct
- **Perimeter.** `git show --stat` of the four checkpoints = exactly the handoff's declared files (U1 10, U2 4, U3 41,
  close 2), including the three disclosed deviations (`t2_template_containers.test.tsx` fixture, `globals.css` two
  rules, `TemplateLayer.tsx` in U1). Tree `8ead36d5` clean at review start.
- **Checks (Review mode, each once).** Vitest `src/phone src/features/settings` 58 files / 470 passed; `npm run
  typecheck` clean; `cargo test -p psm-testkit --test suite -- cr7_frame_position:: t2_template_placement::` 29 passed.
  The implementer's closing-gate stamp (suite 1723, clippy, fmt, sidecar 2/2, typecheck, `npm test` 1366) stands: no
  file changed after it.
- **SV.** Storage reads true only for `"on"`; the drawer row writes `"on"`/`"off"`. With `simple`, `Stage` drops the
  exposure label, split pills, top row (mode pill, AF chip and ×) and the template name label; the reticle shows only
  while `!focus.confirmed`; `OverlayBar` reads `"<n>%"`. With it off every changed expression reduces to the pre-CR7
  one. Dock, control bar, toasts, lock control, flash, camera notice, guides and split line untouched. `Preview` drops
  only the hold's pill and the bar's word. C1–C3 tests each assert an element that is present with the setting off.
- **DT.** A slide clears the last tap; any other release is a tap; a double-tap resets the overlay to
  `DEFAULT_OVERLAY`, buzzes `HAPTIC.unlock` once, cancels the focus timer, and unlocks only when locked; a single tap
  focuses only when locked. `isDoubleTap`, its constants and the Preview's double-tap are unchanged. C4 ends at 0.35
  from 0.42; C5(b)/(c) pin the 300 ms / 50 px edges against C4(b)'s 299 / 49; C5(d) fails if a slide's release counted.
- **FP.** `zoomed(rect, zoom, at)` per FP2 (CENTRE = today's numbers; inline rows green); `preset_values` passes the
  position; validation `> 100`; `ensure_template_columns` (4 columns, idempotent, no migration); NULL reads 50; the
  pending position is `Some` only beside `pending_zoom`; `template_frame_unknown`, `adopt_frame_tx`,
  `restore_composition` and the frame-by-hand clear all carry or clear it with `pending_zoom`; every other `PlaceRow`
  write is read-modify-write, so the position is never dropped. `has_presets` unchanged. `PhoneShot.frame_position`;
  both phone layers take the one `cropOrigin`, and their boxes equal the viewport (`inset:0`, 100 %), so the origin
  % is the viewport's; `tapToFrame` un-zooms about the same point. The card drag computes room = box × (base − crop),
  rounds and clamps, saves once at release, swallows the post-drag click; other preset saves spread
  `container.presets`; a failed save re-reads the template. Numbers re-derived: rect `{0, 0.275, 0.8, 0.6}` (centred
  `{0.1, 0.2, 0.8, 0.6}`), tap (0.43359, 0.6) (centred (0.5, 0.5)), drag 75/30 and `left` 15 %.
- **Changed earlier tests.** Construction-only exactly as the plan lists, plus the disclosed workspace fixture; no
  assertion changed in behaviour.
- **Assumptions 1–7.** None contradicts the intention: 1 follows Invariant SV and LV-D22 "no text on the picture"; 2
  and 3 are fixture readings; 4–7 are delegated choices. All stated in the narrative.
- **H1–H8.** Hold: no external write, no RAW touched, display-only CSS transforms (H3), idempotent `ensure` (H4), core
  `FramePosition` is a plain value (H7), commands thin (H8). No secret, no live service in tests.
- **Guide.** `01_product.md`, `02_architecture.md`, `04_change_impact.md` updated as the plan names (flow §7A).

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog_corrections/CR7_simple_view_and_frame_position.md` (the plan's named notes file, the
corrections track's convention since CR1):
1. A zoom change followed within 300 ms by a crop drag: the delayed zoom save carries the previously captured
   `container.presets` and puts the old `frame_position` back (rare; the crop jumps back once). Route: backlog.
2. Planner lesson: the fixtures' "shot B" is the current shot A; the survey missed `TemplateLayer`'s label and
   `t2_template_containers.test.tsx`.

## Lessons for the plans
- When a row removes text from a screen, the survey lists every component the screen renders (the template layer's
  label was outside `Stage.tsx`).
- Name fixture shots by their role (the current shot) or by index, not by a letter the fixture does not use.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| Zoom-then-drag race on the card | corrections backlog (next card-touching phase, or owner try-out report) |
| Planner survey lesson | orchestrator → planner, next corrections plan |

## Write perimeter
- `docs/implementation/plans/CR7_simple_view_and_frame_position.md`: Tracker line, Review log entry (review r1).
- `docs/implementation/backlog_corrections/CR7_simple_view_and_frame_position.md` (new).
- `docs/implementation/narratives/CR7_simple_view_and_frame_position.md` (new).
- This handoff (new).
- No production or test file touched, no probe applied (flow §4: no mutation regime); no tool-recorded state. Nothing
  committed (the runner commits).
