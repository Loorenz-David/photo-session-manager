---
plan: UCd_drawings_in_review
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus-5.5 (pipeline-implementer)
---
# Handoff — UCd_drawings_in_review, implement r1

## What was built
- **The product form's AI review tab now ends with a "Drawings" section.** It lists the session's drawings that need
  the owner: needs points, needs check (not approved), failed, and to check (not approved), the last only while
  "Approve drawings before they are published" is on. Each is the same card as the photo panel's Dimensions strip,
  with the same buttons (Approve, Place points, Send back, Redraw, Remove…). The section shows under the suggestions,
  under "All checked ✓" and under "Nothing to confirm"; with nothing to list it is absent.
- **The large drawing and Place points open inside the form**, over its photo column on the left, not behind the
  form. Close or Esc closes the large drawing and leaves the form open on AI review.
- **Counting.** The AI review tab's number and the header's "n to review" count suggestions plus listed drawings. The
  form opened from Details/D lands on AI review when either waits (a requested field still wins). "All checked ✓"
  and the writer's request still read suggestions only, so drawings never hold them back.
- Code: `useDimensionStage` (the strip's handlers and open-view state, now one copy shared by the strip and the
  section); `RemoveDrawingDialog` exported from `DimensionsStrip.tsx`; `DimensionStage` gains `container`;
  `ReviewDrawings.tsx` (`reviewDrawings`, `useReviewDrawingsCount`, `ReviewDrawings`, words `REVIEW_DRAWINGS_WORDS`);
  `FormDialog` (`toReviewCount`, landing condition, `[data-drawings-stage]` layer in a `relative` wrapper around
  `MediaColumn`); `AiReviewTab` renders the section last. No backend, command or event change.

## Tests → criterion rows
All in `apps/desktop/src/features/form/__tests__/ucd_review_drawings.test.tsx` (13 tests, green).

| Row | Test |
|---|---|
| UCd·C1(a) | `ucd_c1a_lists_needs_points_needs_check_not_approved_and_failed_in_view_order` (also compares the cards' markup with the strip's) |
| UCd·C1(b) | `ucd_c1b_to_check_not_approved_is_listed_only_while_approval_is_on` |
| UCd·C2 (a)–(d) | `ucd_c2a_the_section_ends_the_suggestions_list`, `ucd_c2b_the_section_ends_all_checked`, `ucd_c2c_the_section_ends_nothing_to_confirm`, `ucd_c2d_no_listed_drawing_no_section` |
| UCd·C3 | `ucd_c3_the_section_cards_act_as_the_strip_cards` (drives the section and the strip, compares `illustrationRedraw(104)`, `illustrationApprove(102)`, Place points open on A) |
| UCd·C4 | `ucd_c4_the_badge_and_header_count_suggestions_plus_listed_drawings` (5 / "5 to review"; 1 / "1 to review") |
| UCd·C5 (a)–(c) | `ucd_c5a_a_listed_drawing_lands_the_form_on_ai_review`, `ucd_c5b_nothing_waiting_opens_on_the_first_step`, `ucd_c5c_a_field_position_wins_over_a_listed_drawing` |
| UCd·C6 | `ucd_c6_listed_drawings_never_hold_back_all_checked_or_the_writer` (`requestTexts` calls = `[[7, 'all_checked']]` on close) |
| UCd·C7 | `ucd_c7_the_large_view_opens_over_the_form_media_column` (inside `[data-drawings-stage]`, not in `#dimension-stage-root` nor `body`; Close and Esc leave the form open on AI review) |

## Assumptions
1. The section is rendered once, right after `ReviewBody` inside `AiReviewTab`, not inside each of the three branches:
   the DOM outcome is the same (the tab panel's last element in every branch, C2), and lane R's shared branches stay
   untouched (shared-file rule).
2. RV.1 read literally: "not approved" filters only needs check and to check; needs points and failed are listed
   whatever their approval flag.
3. The large view numbers its card in the session's whole list ("Front · 1 of 4", as the strip) and stays open after
   its card leaves the list (e.g. after Place points), until closed — as the strip keeps it open across reloads.
4. The stage container is an empty `[data-drawings-stage]` element inside a `relative` wrapper around `MediaColumn`;
   the stage (`position: absolute; inset: 0`) fills the photo column. The layout without an open view is unchanged
   (delegated choice).
5. `useReviewDrawingsCount` reuses `reviewDrawings` (one rule for the section and the counts).
6. Esc inside the large view: it used to give up the keys whenever any dialog was on screen; in the form the form
   itself is a dialog, so it now ignores the dialog it is mounted in (other dialogs/popovers still own the keys).
   Without it Esc would have closed the whole form (RV.4 "closing it leaves the form open").
7. Heading text "Drawings" without a count (the plan names the heading exactly; spacing comes from the tab's `gap-6`).
8. The section's own drawings lane (`useDrawingNotes`) publishes to the same `drawings:<session>` subject as the strip
   behind the form; a "Waiting…" note from one side can be replaced by the other side's next change. Accepted as
   smallest (no new state).

## Deviations
None. Declared re-derivations: none — no existing form or workspace test changed (459 form/workspace tests green
untouched; existing form tests seed no drawings).

## Files changed
Write perimeter (checkpoint `3d517cce`):
- New: `apps/desktop/src/features/form/ReviewDrawings.tsx`, `apps/desktop/src/features/workspace/useDimensionStage.ts`,
  `apps/desktop/src/features/form/__tests__/ucd_review_drawings.test.tsx`
- Edited: `apps/desktop/src/features/form/FormDialog.tsx`, `apps/desktop/src/features/form/AiReviewTab.tsx`,
  `apps/desktop/src/features/workspace/DimensionsStrip.tsx`, `apps/desktop/src/features/workspace/DimensionStage.tsx`,
  `docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md` (append)
Second commit: `docs/implementation/plans/UCd_drawings_in_review.md` (Tracker line, Review log), this handoff.
No archgraph, no mutation-probe files (flow.md: no mutation regime).

## Checkpoint SHA
- UCd·U1: `3d517cce`
- Tracker, review log, handoff: the `CHECKPOINT (not approved): UCd_drawings_in_review tracker, review log, handoff` commit after it.

## Stamp
| Command | Result |
|---|---|
| `npx vitest run src/features/form/__tests__/ucd_review_drawings.test.tsx` | 13 passed |
| `npx vitest run src/features/form src/features/workspace` | 71 files, 459 passed |
| `cargo test --workspace` | exit 0; 4716 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run typecheck` | exit 0 |
| `npm test` | 335 files, 2383 passed |

## Manual try-out
`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`
1. Open a session whose Dimensions strip shows a drawing that **needs points** or **failed**, then open its product
   form (Details or D): it opens on **AI review**, and at the bottom you see **Drawings** with that card. The tab's
   number and "n to review" include it.
2. Press **Place points** there: the large drawing opens over the photos on the left; place the points and close (or
   press Esc). The form stays open; the card leaves the list and the number goes down by one.
3. Check all suggestions: "All checked ✓" still shows at once, with the Drawings section under it.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
