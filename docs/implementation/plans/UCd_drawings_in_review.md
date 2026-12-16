---
phase: UCd_drawings_in_review
title: Usage corrections, drawings in the AI review — the drawings that need the owner listed at the end of the AI review tab with the strip's cards and actions, counted in the badge and the landing, never holding back "All checked" or the writer
difficulty: medium
projection: no
depends_on: [UCc_illustrator_accuracy]
blocked_on: none
implementer: opus
---
# UCd — Drawings in the AI review (book `08D` §29; changelog E41; correction UC14)

**Tracker:** APPROVED (2026-12-16, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 10 declared paths of `3d517cce`; reviewer run green: form + workspace vitest 71 files / 459, typecheck clean; no Rust changed, implementer's full-suite/clippy/fmt stamp stands; all 7 rows have a boundary test that fails on a wrong outcome; assumptions consistent with 08D §29; H1–H8 hold; 3 notes)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCc_illustrator_accuracy.md`.)

## Goal
The product form's **AI review** tab ends with a **"Drawings"** section listing the session's drawings that need the
owner (RV.1), as the same `DimensionCard`s with the same actions as the Dimensions strip, whatever the tab shows above
it (suggestions, "All checked", "Nothing to confirm"). The tab's badge and the header's "n to review" count
suggestions **plus** listed drawings, and the form lands on AI review when either is waiting. "All checked" and the
writer's request read suggestions only, as today. The large view and Place points open over the form's media column.
Frontend only: no backend, no command, no event.
**Not here:** the **Frame** button (UCe adds it to the large view, which this section reuses).

## How to work this plan (flow.md §10; master_plan_uc_illustrator.md §3)
One runner phase of 1 unit; a `CHECKPOINT (not approved):` commit at its end.
- **Row ids** `UCd·C<n>(<row>)`; tests named after their row, in
  `apps/desktop/src/features/form/__tests__/ucd_review_drawings.test.tsx`.
- **Open details:** book `08D` §29, §7.1–§7.3 (the cards and the large view); `master_plan_uc_illustrator.md` §4.4
  (UCd), §6 RV, §7 D16, §9 (shared-file rule); `docs/guide/05_working.md` (fast data: the kept `qk.drawings(s)` key);
  then the smallest option. Record under **Assumptions**.
- **Shared-file rule (lane R):** `features/form/FormDialog.tsx` and `features/form/AiReviewTab.tsx` are also changed by
  lane R. Add only: the section at the tab's end, the drawings' count to the two counts, the landing condition. Never
  change which suggestions are listed, the suggestion rows, or how `allChecked` is computed.
- **UI:** no Claude Design; no new colour or component kit; the section reuses `DimensionCard`, `DimensionStage`,
  `section-caps` and the tab's existing spacing (D16). The heading text lives in `ReviewDrawings.tsx`'s texts beside
  the component (the feature's registry for this section).
- **Declared re-derivations:** none expected. Form tests that count the badge with a session whose drawings key holds
  listed drawings would change; existing form tests seed no drawings (verify; list any found with old/new).
- **Reviewer notes** go to `docs/implementation/backlog_uc_illustrator/UCd_drawings_in_review.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | The listing rule, the section in every branch, the shared card actions and large view, the counts and landing | 7 | yes |
| **Total** | | **7** | |

## Read first
- Book `08D` §29 (whole), §7.1–§7.3; changelog E41.
- `master_plan_uc_illustrator.md` §4.4 (UCd), §5 UC14, §6 RV, §9.
- Code: `apps/desktop/src/features/form/{FormDialog.tsx (reviewEntries ~270, waitingSuggestions ~276, allChecked
  ~280, landing ~293–299, ReviewList ~430, StepTabs toReview ~456, MediaColumn ~463, AiReviewTab ~473), AiReviewTab.tsx
  (AiReviewTab ~240, ReviewBody: "All checked" ~253, "Nothing to confirm" ~280, list ~291), ReviewList.tsx,
  StepTabs.tsx (toReview ~25–65), MediaColumn.tsx}`; `apps/desktop/src/features/workspace/{DimensionsStrip.tsx (the
  handlers ~35–48, the stage ~68–72, the remove dialog ~73–91), DimensionCard.tsx (DimensionHandlers, DimensionCard),
  DimensionStage.tsx (DIMENSION_STAGE_ROOT ~11, createPortal ~112/157), useIllustrations.ts, illustrationsCache.ts}`;
  `apps/desktop/src/lib/query/keys.ts` (`qk.drawings` ~20).
- Tests to copy the setup from: `features/form/__tests__/a11_ai_review_tab.test.tsx`, `cr22_review_lane.test.tsx`;
  `features/workspace/__tests__/cr35_frame_shown.test.tsx` (seeding `qk.drawings`).

## Unit 1 — Drawings in the AI review

**Unit id:** `UCd·U1` · **Rows:** UCd·C1–C7 · **Changes app files:** yes

### Files
New: `apps/desktop/src/features/form/ReviewDrawings.tsx`, `apps/desktop/src/features/workspace/useDimensionStage.ts`
(the strip's handler and open-view state, moved out of `DimensionsStrip.tsx` so the strip and the section share one
copy), `apps/desktop/src/features/form/__tests__/ucd_review_drawings.test.tsx`. Edited:
`apps/desktop/src/features/form/{FormDialog.tsx, AiReviewTab.tsx}`, `apps/desktop/src/features/workspace/
{DimensionsStrip.tsx, DimensionStage.tsx}`, `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.

### Core mechanisms
- `reviewDrawings(view, needsApproval)` (RV.1) — tested through the rendered section (C1), not as a unit.

### Ordered tasks
1. `useDimensionStage(sessionId)`: the strip's `run`, `handlers`, open view, placing, tap request and remove dialog
   state, returned for a caller to render the cards, `DimensionStage` and the remove dialog. `DimensionsStrip` uses it
   (behaviour unchanged; its tests pass untouched).
2. `DimensionStage` gains `container?: HTMLElement | null` (default: `#dimension-stage-root`, then `document.body`,
   as today).
3. `ReviewDrawings`: reads `useIllustrations(sessionId)` (the strip's `qk.drawings(s)` key, no new read), lists
   `reviewDrawings(view.cards, view.needs_approval)`, renders heading "Drawings" + cards + stage (into the container)
   + remove dialog; renders nothing when the list is empty or `sessionId` is undefined. Export `reviewDrawings` and a
   `useReviewDrawingsCount(sessionId)` for the form's counts.
4. `AiReviewTab`: render `<ReviewDrawings>` as the last child in each of the three branches of `ReviewBody` (pass a
   `drawingsContainer` prop from the form).
5. `FormDialog`: `drawingsToReview = useReviewDrawingsCount(sessionId)`; the `ReviewList` count and `StepTabs`
   `toReview` = `reviewEntries.length + drawingsToReview`; the landing effect's condition `waitingSuggestions > 0 ||
   drawingsToReview > 0` (dependencies updated; still lands once); a positioned element over `MediaColumn` given to
   the tab as the container. `allChecked`, `requestTexts` and `waitingSuggestions` untouched.

### Criteria (7 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCd·C1(a) | rendered form, AI review tab (`qk.drawings(7)` seeded) | `needs_approval: false`; cards: A `needs_points`, B `needs_check` not approved, C `needs_check` approved, D `failed`, E `to_check` not approved, F `queued`, G `drawing`, H `out_of_date`, I `removed`, J `waiting` | the "Drawings" section lists A, B, D in view order, each as a `DimensionCard` (same `aria-label`s as the strip) | 08D §29; RV.1 |
| UCd·C1(b) | same | the same cards with `needs_approval: true` | A, B, D, E listed | RV.1 |
| UCd·C2 | same | (a) 2 suggestions + listed drawings; (b) no suggestions, AI fields present, research idle, `nextToReview` given ("All checked ✓"); (c) no suggestions, no AI ("Nothing to confirm"); (d) branch (a) with no listed drawing | (a)–(c): the section with heading "Drawings" is the last element of the tab panel after the branch's content; (d): no "Drawings" heading | RV.2 |
| UCd·C3 | the section's card buttons (services mocked) | press **Redraw** on D; **Place points** on A; **Approve** on B | `illustrationRedraw(D.id)` called once; the large view opens on A in placing mode; `illustrationApprove(B.id)` called once — the same calls the strip makes for the same cards (one test drives both and compares) | 08D §29 "same actions"; RV.2 |
| UCd·C4 | rendered form | 2 suggestions to review and 3 listed drawings | the AI review tab's count (`data-review-count`) is 5 and the header shows "5 to review"; with 0 suggestions and 1 listed drawing: 1 and "1 to review" | RV.3 badge |
| UCd·C5 | rendered form, opened without a position | (a) 0 suggestions, 1 listed drawing; (b) 0 and 0; (c) a `field` position given, 1 listed drawing | (a) the AI review tab is selected; (b) the first step as today; (c) the field's step (a position wins, as today) | RV.3 landing; form C4 |
| UCd·C6 | rendered form | 0 suggestions, AI fields present, research idle, 2 listed drawings | "All checked ✓" shown and `requestTexts(…, 'all_checked')` called once (the writer's request is not held back); the section below it | 08D §29 "never hold back"; RV.3 |
| UCd·C7 | the large view from the section | open drawing A's large view from the section | the stage element is inside the form's media-column container (not `#dimension-stage-root`, not `document.body`), and closing it leaves the form open on AI review | RV.4 |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/form/__tests__/ucd_review_drawings.test.tsx`
· `npx vitest run src/features/form src/features/workspace` · `npm run typecheck`.

## Files expected to change
As U1 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- The exact element the stage portals into (a `relative` wrapper around `MediaColumn`, or an absolutely placed layer
  over it), as long as C7 holds and the form's layout is unchanged when no stage is open.
- Whether `useReviewDrawingsCount` reuses `reviewDrawings` (it must: one rule, C1 and C4 agree).
- The section's spacing (existing classes, D16).

## Manual try-out (owner; this Mac, dev data)
1. Open a session whose Dimensions strip shows a drawing that **needs points** or **failed**, then open its product
   form: it opens on **AI review**, and at the bottom you see **Drawings** with that card.
2. Press **Place points** there: the large drawing opens over the photos on the left; place the points and close.
   The card leaves the list; the badge goes down by one.
3. Check all suggestions: "All checked ✓" still shows at once, with the Drawings section under it.

## Closing gate
Full gate (master plan §3), once.

## Guide files
`docs/guide/01_product.md` (AI review lists the drawings that need you), `02_architecture.md` (`useDimensionStage`,
`ReviewDrawings`), `04_change_impact.md` (append: the review counts read suggestions + drawings; "All checked" reads
suggestions only).

## Review log
- **2026-12-16 implement r1 (Claude Opus, `pipeline-implementer`).** Built U1: `useDimensionStage` (the strip's
  handlers and open-view state, now shared), `RemoveDrawingDialog` (exported from `DimensionsStrip.tsx`),
  `DimensionStage container`, `ReviewDrawings` (`reviewDrawings`, `useReviewDrawingsCount`, heading "Drawings"), the
  section after `ReviewBody` in `AiReviewTab`, `FormDialog` counts (`toReviewCount`), landing condition and a
  `[data-drawings-stage]` layer in a `relative` wrapper around `MediaColumn`. Tests
  `features/form/__tests__/ucd_review_drawings.test.tsx` (13, rows C1–C7). Assumptions: the section is rendered after
  `ReviewBody` (once) rather than inside each branch (same DOM outcome, less churn in lane R's file); approval filters
  only needs check / to check (RV.1 literal); the large view numbers the card in the session's whole list and stays
  open after its card leaves the list; Esc in the large view ignores the dialog it is mounted in (fix needed for RV.4).
  Deviations: none. Re-derivations: none (existing form tests seed no drawings; all 459 form/workspace tests unchanged
  and green).
- **2026-12-16 review r1 (Claude Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Perimeter: `git show --stat
  3d517cce` = the 10 declared paths exactly (tracker/handoff in `0aa158ff`). Checks (reviewer, clean tree): `npx vitest
  run src/features/form src/features/workspace` 71 files / 459 passed; `npm run typecheck` clean; frontend-only diff, so
  the implementer's `cargo test --workspace` / clippy / fmt / `npm test` stamp stands. Verified correct: `reviewDrawings`
  matches RV.1 (needs_points, failed always; needs_check not approved; to_check not approved only while
  `needs_approval`; view order; everything else excluded) and is the single rule behind the section and
  `useReviewDrawingsCount` (C1, C4 agree); the section renders after `ReviewBody` in `AiReviewTab`, so it is the panel's
  last element in all three branches, and the suggestion rows and `allChecked`/`requestTexts`/`waitingSuggestions` are
  untouched (shared-file rule held); badge and "n to review" read `toReviewCount`; landing adds `drawingsToReview > 0`
  and still runs once with a field position winning; `useDimensionStage` is a faithful move of the strip's state
  (strip tests untouched and green); `DimensionStage` portals to `container ?? #dimension-stage-root ?? body` and its
  window-capture Esc handler now ignores only the dialog that contains it, which runs before Radix's document-capture
  Esc, so Esc closes the view not the form. Tests: C1(a)/(b) exact name lists plus outerHTML equality with the strip;
  C2 `lastElementChild` per branch and (d) absence; C3 drives section and strip and compares exact call args; C4 exact
  5/1 counts and header labels; C5 (a)–(c) selected tabs; C6 `requestTexts` calls `[[7,'all_checked']]`; C7 container
  membership, not workspace root / body, Close and Esc keep the form open. Each fails on a wrong outcome. Assumptions
  1–8 are consistent with 08D §29 (none B1). H1–H8: no backend, command, event, write or pixel work. Notes (3, in
  `backlog_uc_illustrator/UCd_drawings_in_review.md`): landing misses drawings read after the form (scratch-test
  probe confirmed, file deleted); two "Waiting…" lanes; `useDrawingNotes(-1)`.
