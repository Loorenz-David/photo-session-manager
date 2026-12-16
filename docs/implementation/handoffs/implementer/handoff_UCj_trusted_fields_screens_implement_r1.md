---
plan: UCj_trusted_fields_screens
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus (runner implementer, `implementer: opus`; tracker actor `codex` as the prompt asks)
---
# Handoff — UCj_trusted_fields_screens, implement r1

## What was built
- **Trust switches in Settings.** Settings › Research: under "Fields research fills", a list "Fields that need no
  approval" with one row per chosen field: the field's name, a switch **Doesn't need my approval**, and its record
  ("6 of 10 approved unchanged", or "Not checked yet"). Settings › Writer: a new group "Texts that need no approval" with
  the five texts (Title, Description, Condition report — the settings' condition-report field —, Search title, Search
  description), same switch and record. A switch saves at once; if the save is refused, the switch flips back and the
  section's error line says why. After a save the forms, research statuses and the sessions' review counts are read
  again where shown (so "Next to review" and the badges drop at once).
- **The form follows trust.** The AI review list, the step badge, opening on AI review, "All checked ✓", Accept all (tab
  and Research panel) now use the server's "waits for review" answer: trusted suggestions are filled in but not listed
  or counted; a trusted value that is a conflict is still listed. When only trusted suggestions remain, the AI review tab
  says "*n* AI values you trust are filled in without waiting for you." An accepted row leaves the list at the tap.
- Code: `features/settings/trustWords.ts`, `TrustList.tsx` (new); `ResearchSection.tsx`, `WriterSection.tsx`;
  `lib/query/keys.ts` (`qk.trustRecords`), `reads.ts` (`reads.trustRecords`, `trustChanged()`);
  `features/form/useReviewDecisions.ts` (`waitsForReview`, `acceptedByAll`, `trustedSuggestion`; optimistic accept sets
  `waits_for_review: false`), `FormDialog.tsx` (selectors), `ResearchPanel.tsx` (count), `AiReviewTab.tsx` (trusted line),
  `reviewWords.ts` (new). Guide 01, 02, 04.

## Tests → criterion rows
`apps/desktop/src/features/settings/__tests__/ucj_trust_switches.test.tsx`:
| Row | Test |
|---|---|
| UCj·C1(a) | `ucj_c1a_each_filled_field_shows_its_switch_and_record` |
| UCj·C1(b) | `ucj_c1b_switching_a_field_on_saves_its_trust_at_once` |
| UCj·C1(c) | `ucj_c1c_an_unticked_field_leaves_the_list_and_keeps_its_trust` |
| UCj·C2(a) | `ucj_c2a_the_writer_lists_its_five_texts_with_switch_and_record` |
| UCj·C2(b) | `ucj_c2b_switching_the_title_on_saves_the_writer_trust` |
| UCj·C3(a) | `ucj_c3a_a_saved_switch_marks_forms_and_research_counts_changed` |
| UCj·C3(b) | `ucj_c3b_the_records_are_read_once_for_the_list` |
| UCj·C3(c) | `ucj_c3c_a_failed_save_puts_the_switch_back_and_says_why` |
| UCj·C3(d) | `ucj_c3d_a_trust_save_drops_a_session_from_next_to_review` |

`apps/desktop/src/features/form/__tests__/ucj_review_lists.test.tsx`:
| Row | Test |
|---|---|
| UCj·C4(a) | `ucj_c4a_trusted_suggestions_are_neither_listed_nor_counted` |
| UCj·C4(b) | `ucj_c4b_to_review_counts_the_waiting_values` |
| UCj·C4(c) | `ucj_c4c_a_trusted_conflict_is_still_listed` |
| UCj·C4(d) | `ucj_c4d_values_without_the_answer_are_listed_as_before` |
| UCj·C5(a) | `ucj_c5a_only_trusted_suggestions_do_not_land_on_ai_review` |
| UCj·C5(b) | `ucj_c5b_only_trusted_suggestions_are_all_checked_and_ask_the_writer_on_close` |
| UCj·C5(c) | `ucj_c5c_one_waiting_value_lands_on_ai_review_without_all_checked` |
| UCj·C6(a) | `ucj_c6a_accept_all_leaves_trusted_rows_alone` |
| UCj·C6(b) | `ucj_c6b_the_research_panel_counts_only_waiting_rows` |
| UCj·C6(c) | `ucj_c6c_an_accepted_row_leaves_the_list_at_once` |
| UCj·C7(a) | `ucj_c7a_all_checked_says_how_many_trusted_values_were_filled_in` |
| UCj·C7(b) | `ucj_c7b_one_trusted_value_is_said_alone_and_none_says_nothing` |

## Assumptions
1. `waitsForReview(v)` = `provenance ai` ∧ `ai_status suggested` ∧ (`waits_for_review ?? true`) instead of the plan's
   `waits_for_review ?? (ai ∧ suggested)`. Same answer for every row the server sends (it sets `true` only on live
   `ai` + `suggested` rows); the existing form fixtures (UCi gave them `waits_for_review: true` even on accepted and human
   values) keep today's lists with no fixture edit. The `ai_status === 'suggested'` test lives only in that helper.
2. A Research switch saves the section's shown block with the new `trusted_keys` (the plan's `{ ...research,
   trusted_keys }`), so other unsaved edits on that page are saved with it; a Writer switch saves the shown writer
   settings (the extra-banned-words box's unsaved text is left for Save writer settings).
3. The Research trust list sits directly below the "Fields research fills" group, not inside it (inside, its rows would
   be counted by `r13_research_fills`, which must stay green unchanged).
4. New texts (in `trustWords.ts`): list names "Fields that need no approval" / "Texts that need no approval" and one
   help line ("Switched on: its suggestions are filled in without waiting for your review. A value that disagrees with
   an earlier one is still listed."); the writer texts' names Title, Description, Condition report, Search title,
   Search description.
5. While the records load, the record cell is empty (no placeholder text).

## Deviations
- `FormDialog.tsx`: besides the selectors, one prop line `trusted={trustedSuggestions}` passed to `AiReviewTab` (and the
  count computed beside the selectors). `AiReviewTab.tsx`: an optional prop `trusted` and the line under each empty
  heading. The tab had no other way to know how many trusted values there are; lane I's sections are untouched.
- No form fixture edits; no Rust change (closing gate §7.2 not needed).

## Files changed
Declared write perimeter:
- `apps/desktop/src/features/settings/trustWords.ts` (new)
- `apps/desktop/src/features/settings/TrustList.tsx` (new)
- `apps/desktop/src/features/settings/ResearchSection.tsx`
- `apps/desktop/src/features/settings/WriterSection.tsx`
- `apps/desktop/src/features/settings/__tests__/ucj_trust_switches.test.tsx` (new)
- `apps/desktop/src/lib/query/keys.ts` (appended)
- `apps/desktop/src/lib/query/reads.ts` (appended: import, `reads.trustRecords`, `trustChanged`)
- `apps/desktop/src/features/form/useReviewDecisions.ts`
- `apps/desktop/src/features/form/FormDialog.tsx`
- `apps/desktop/src/features/form/ResearchPanel.tsx`
- `apps/desktop/src/features/form/AiReviewTab.tsx`
- `apps/desktop/src/features/form/reviewWords.ts` (new)
- `apps/desktop/src/features/form/__tests__/ucj_review_lists.test.tsx` (new)
- `docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`
- `docs/implementation/plans/UCj_trusted_fields_screens.md` (Tracker line, Review log)
- this handoff
Mutation-probe files: none (flow §4: no mutation regime). No tool-recorded state (no archgraph in this project).

## Checkpoint SHA
- U1: `1cc60c4e`
- U2: `872d9d1e`
- Closing (tracker, review log, handoff): the `CHECKPOINT (not approved): UCj closing …` commit after these.

## Stamp
| Command (in `apps/desktop`) | Result |
|---|---|
| `npx vitest run src/features/settings` (U1) | 66 files, 424 tests passed |
| `npx vitest run src/features/form` (U2) | 31 files, 185 tests passed |
| `npm run build` | exit 0 (chunk-size warning only, pre-existing) |
| `npm run typecheck` | exit 0 |
| `npm test` | 337 files, 2379 tests passed |
Pre-existing failures: none.

## Manual try-out
In this worktree, on scratch data: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`.
1. Settings › Research: below "Fields research fills", each chosen field shows "Doesn't need my approval" and how often
   you approved its suggestions unchanged. Switch it on for a field you always accept (for example the country). It
   saves at once (no Save button needed).
2. Research an item: that field is filled in but not on the AI review list; the badge and the sessions' count are one
   lower. A value that disagrees with an earlier one is still listed.
3. Choose Accept all: the trusted field is left as it is.
4. If only trusted values remain, AI review says "All checked ✓" (or "Nothing to confirm") with "*n* AI values you
   trust are filled in without waiting for you."
5. Settings › Writer › "Texts that need no approval": switch the Title on; write texts for an item; the title does not
   wait for you (unless it carries a "Check:" note) and is accepted when you publish.
6. Switch both off: the values wait for review again.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
