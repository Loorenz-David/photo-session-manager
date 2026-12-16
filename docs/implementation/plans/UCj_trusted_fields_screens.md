---
phase: UCj_trusted_fields_screens
title: Usage corrections UC12–UC13, screens — "Doesn't need my approval" switches with their record ("a of n approved unchanged") in Settings › Research and Settings › Writer; the form's review lists, badge, landing, "All checked", Accept all and the Research panel's count read the one predicate (`waits_for_review`)
difficulty: normal
projection: no
depends_on: [UCi_trusted_fields]
blocked_on: none
implementer: opus
---
# UCj — Trusted fields, screens (book `08A` §7B.1–7B.4; `08C` §7A.5; E41; corrections "UC12–13 screens")

**Tracker:** APPROVED (2026-12-16, opus, review r1: APPROVED_WITH_NOTES — perimeter = declared paths (1cc60c4e, 872d9d1e, f559c24a); review-mode checks green (form+settings 97 files / 609 tests, typecheck); 21 rows read at their boundaries; H1–H8 hold; no assumption contradicts 08A §7B / 08C §7A.5; notes N1–N4 in the lane backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCi_trusted_fields.md`.)

## Goal
Settings › Research shows, for each field in "Fields research fills", a switch **Doesn't need my approval** with the
field's record beside it ("6 of 10 approved unchanged", or "Not checked yet"); Settings › Writer shows the same per
text (title, description, condition report, search title, search description). A switch saves at once (D-R15) and the
form, research status and sessions' counts are read again. The form's "to review" list, its badge, the landing on AI
review, "All checked ✓", Accept all and the Research panel's Accept-all count read `value.waits_for_review` (UCi's DTO
field) instead of computing "suggested" themselves; when only trusted suggestions remain, the AI review tab says so in
one line.
**Not here:** any backend change (UCi did it; a Rust change here is a declared deviation); the AI popover at publish
(unchanged, its `n_withheld` already uses trust); the phone (no review lists there); lane I's AI review additions
(UC14) — this milestone does not add a section to `AiReviewTab.tsx` and changes only which rows are listed and counted.

## How to work this plan (flow.md §10, master_plan_uc_review.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `UCj·C<n>(<row>)`. Tests are named after their row (`ucj_c4a_<slug>`).
- **Open details:** book `08A` §7B.1–7B.4, `08C` §7A.5; `master_plan_uc_review.md` §4.5 (names), §5 WR, TR, §6 D-R14,
  D-R15; guide `03_rules_and_principles.md` §"Fast data, one understanding" and §"Instant actions, one standard",
  `05_working.md` §"How to make an action instant"; then the smallest option. Record each under **Assumptions** in the
  Review log.
- **UI rules:** no Claude Design for this milestone; reuse existing components (`components/settings-kit/Switch.tsx`
  for the switch; the sections' existing row layout); no new colour; every new text in the feature's texts registry
  (`features/settings/trustWords.ts`, `features/form/reviewWords.ts`, new).
- **Shared files with lane I** (master plan §3): in `FormDialog.tsx` change only the review selectors (`toReview`,
  `reviewEntries`, `acceptable`, `waitingSuggestions`, `allChecked`) and nothing else; in `AiReviewTab.tsx` change only
  the empty-state wording branch (one line under "All checked ✓" / "Nothing to confirm"), so lane I's UC14 merges
  cleanly.
- **Must stay green unchanged:** `features/form/__tests__/a11_ai_review_tab*`, `w3_writer_panel*` and every other form
  test whose fixtures carry no trust — fixtures without `waits_for_review` must keep today's lists, so the selector
  treats a missing field as "suggested ⇒ waits" (fixture helpers may set `waits_for_review` from that rule; a fixture
  edit is a declared compile-only re-derivation); `features/settings/__tests__/r6_research_settings*`,
  `r13_research_fills*`; `cr30_read_guard.test.ts`.
- **Never in the suite:** the Tauri backend; services are mocked (`vi.mock('@/services/<module>')`).
- **Test homes:** C1–C3 in `apps/desktop/src/features/settings/__tests__/ucj_trust_switches.test.tsx` (new); C4–C7 in
  `apps/desktop/src/features/form/__tests__/ucj_review_lists.test.tsx` (new).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The switches and records in Settings › Research and › Writer; saving and reading again | 3 | 9 | yes (desktop UI) |
| U2 | The form's lists, badge, landing, All checked, Accept all, the panel's count, the AI review tab's line; guide | 4 | 12 | yes (desktop UI, guide) |
| **Total** | | **7** | **21** | |

## Read first (whole milestone)
- Book `08A_research_agent.md` §7B (whole); `08C` §7A.5; `08B` MC-A10 (amended), MC-A12 (Accept all).
- `master_plan_uc_review.md` §3, §4.4–4.5, §5 WR, TR, §6.
- `plans/UCi_trusted_fields.md` (what the backend now answers: `AttributeValueDto.waits_for_review`,
  `ResearchSettings.trusted_keys`, `WriterSettings.trusted_keys`, `research_trust_records`, the service
  `trustRecords`).
- Code: `apps/desktop/src/features/settings/ResearchSection.tsx` (the "Fields research fills" group ~393–398,
  `ShopFieldPicker`, `edit`, `RESET_KEEPS` 29); `apps/desktop/src/features/settings/WriterSection.tsx` (the groups, e.g.
  "Target lengths" ~227; `edit`; `writerSettingsSave`); `apps/desktop/src/components/settings-kit/Switch.tsx`;
  `apps/desktop/src/services/settings.ts` (`saveResearchSettings` 32), `apps/desktop/src/services/writer.ts`
  (`writerSettingsSave` 64), `apps/desktop/src/services/research.ts`; `apps/desktop/src/lib/query/keys.ts`
  (`researchOverview` 22, `researchStatus` 23, `form` 26), `reads.ts`, `bridge.ts`;
  `apps/desktop/src/features/form/FormDialog.tsx` (`toReview` ~99, `reviewEntries`/`acceptable`/`waitingSuggestions`/
  `allChecked` ~269–299, the landing effect), `StepTabs.tsx` (its `toReview` badge input), `useReviewDecisions.ts`
  (`suggested` 24, the optimistic patch ~33, `acceptAllKeys` 81), `ResearchPanel.tsx` (`suggested` count 137),
  `AiReviewTab.tsx` ("All checked ✓" ~260, "Nothing to confirm" ~284, `emptyReason` 20).
- Tests to copy patterns from: `features/settings/__tests__/r6_research_settings*`, `r13_research_fills*`,
  `features/form/__tests__/a11_ai_review_tab*`.

## What planning found (verified 2026-12-16, HEAD `bbd5adc9`)
- The window computes "waits for review" in four places (`toReview`, `reviewEntries`, `useReviewDecisions.ts`
  `suggested`/`acceptAllKeys`, `ResearchPanel.tsx` line 137). `features/sessions/reviewQueue.ts` (named by the
  corrections list) is left unchanged: `waitingForReview` reads the overview's `to_review` state, which UCi's
  `derived_counts` now computes with trust; it only needs the overview read again after a trust save (C3(d)).
- The optimistic Accept patch (`useReviewDecisions.ts` ~33) sets `ai_status: 'accepted'`; it must also set
  `waits_for_review: false`, or an accepted row would stay listed until the server answers.
- "Fields research fills" uses `ShopFieldPicker` (checkboxes), not the settings kit; the switch and record sit in a
  list of the chosen keys below it, so the picker itself is unchanged.

## Unit 1 — Switches and records

**Unit id:** `UCj·U1` · **Rows:** UCj·C1–C3 · **Changes app files:** yes

### Goal
The two settings sections show a switch and a record per trusted-able key and save trust at once.

### Files
New: `apps/desktop/src/features/settings/trustWords.ts`, `apps/desktop/src/features/settings/TrustList.tsx` (one
shared list: rows of label, `Switch`, record), `apps/desktop/src/features/settings/__tests__/
ucj_trust_switches.test.tsx`. Edited: `ResearchSection.tsx` (a `TrustList` over `research.fill_keys` under the picker),
`WriterSection.tsx` (a `TrustList` over the five text keys, the condition report's key from `condition_report_key`),
`apps/desktop/src/lib/query/keys.ts` (`trustRecords`, appended), `reads.ts` (appended).

### Core mechanisms
None (UI rows only).

### Ordered tasks
1. `trustWords.ts` per §4.5. `TrustList({ keys, labels, trusted, onChange })`: one row per key; the record from
   `useWindowQuery(reads.trustRecords(keys))` (one read for the list).
2. Research: switching saves `{ ...research, trusted_keys }` through the section's existing save path at once; Writer
   likewise through `writerSettingsSave`.
3. After either save succeeds, mark stale `qk.form(*)`, `qk.researchStatus(*)`, `qk.researchOverview(*)` (prefix
   invalidation of `['form']`, `['research','status']`, `['research','overview']`) — the counts and lists then read
   again where shown (fast-data rule; no new change message).

### Criteria (3 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCj·C1(a) | Settings › Research (`ucj_trust_switches.test.tsx`; services mocked) | `fill_keys ["country","wood"]`, `trusted_keys []`; `trustRecords` answers country 6/10, wood 0/0 | two rows labelled by the fields' names, each with a switch `Doesn't need my approval` (off); beside country `6 of 10 approved unchanged`, beside wood `Not checked yet` | 08A §7B.1–7B.2 |
| UCj·C1(b) | the same | switch country on | `saveResearchSettings` called once with `trusted_keys ["country"]`; the switch shows on | 08A §7B.1; D-R15 |
| UCj·C1(c) | the same | `trusted_keys ["country"]`, then country removed from "Fields research fills" | the country row is no longer listed; `trusted_keys` still holds `country` in the next save | D-R13 |
| UCj·C2(a) | Settings › Writer (services mocked) | `condition_report_key "custom.damage_report"`; records for the five keys | five rows (title, description, condition report, search title, search description) with switch and record; the condition report row's key is `custom.damage_report` | 08C §7A.5; D-R12 |
| UCj·C2(b) | the same | switch the title on | `writerSettingsSave` called once with `trusted_keys ["product.title"]` | 08C §7A.5 |
| UCj·C3(a) | the query client after a save | C1(b)'s save resolves | the window client's queries under `['form']`, `['research','status']`, `['research','overview']` are marked stale (spy on `invalidateQueries` or check `isStale`) | 08A §7B "every count and list"; fast-data rule |
| UCj·C3(b) | the record read | the Research section opened with 2 keys, then re-rendered | `trustRecords` called once with `["country","wood"]` | fast-data rule (read once per key) |
| UCj·C3(c) | a failed save | `saveResearchSettings` rejects | the switch returns to off and the section's existing error line shows | guide 05 §"How to make an action instant" (a failure puts the old value back) |
| UCj·C3(d) | `useReviewQueue` (`features/sessions/reviewQueue.ts`, unchanged) after a trust save | the overview first answers session 7 `to_review`; after C1(b)'s save the re-read answers `done` | `waiting` holds 7, then no longer holds 7 (the "Next to review" count drops by one) | 08A §7B "every count and list"; fast-data rule |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 2 — The form reads the predicate

**Unit id:** `UCj·U2` · **Rows:** UCj·C4–C7 · **Changes app files:** yes

### Goal
Every list and count of the form and the Research panel uses `waits_for_review`; the AI review tab explains trusted
values in one line.

### Files
New: `apps/desktop/src/features/form/reviewWords.ts`, `apps/desktop/src/features/form/__tests__/
ucj_review_lists.test.tsx`. Edited: `apps/desktop/src/features/form/FormDialog.tsx` (the review selectors only),
`useReviewDecisions.ts` (`suggested` → `waits`; `acceptAllKeys`; the optimistic patch), `ResearchPanel.tsx` (count),
`AiReviewTab.tsx` (one line in the empty state), form test fixtures that build `AttributeValue`s (compile-only); guide
files.

### Core mechanisms
None.

### Ordered tasks
1. One window helper `waitsForReview(value)` in `useReviewDecisions.ts` (exported): `value?.waits_for_review ??
   (value?.provenance === 'ai' && value.ai_status === 'suggested')` — the server's answer; the fallback only for
   values built without it (fixtures, optimistic copies).
2. `FormDialog`: `toReview`, `reviewEntries`, `acceptable`, `waitingSuggestions`, `allChecked` from it.
3. `acceptAllKeys`, the panel's count: `waitsForReview(v) && v.ai_confidence !== 'low' && !v.conflict`. The optimistic
   accept sets `waits_for_review: false`.
4. `AiReviewTab`: when no row waits and at least one AI value is trusted-and-suggested (`provenance ai`, `ai_status
   suggested`, `waits_for_review false`), show `trustedNote(n)` under the existing heading.

### Criteria (4 criteria, 12 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCj·C4(a) | Details form (`ucj_review_lists.test.tsx`; services mocked) | three `ai` `suggested` values: `country` `waits_for_review false`, `wood` `true`, `era` `true` | the AI review list shows `wood` and `era` only; the step badge reads 2 | 08A §7B.3 "not listed, not counted" |
| UCj·C4(b) | `toReview(fields)` | the same fields | `2` | WR |
| UCj·C4(c) | the same form | `country` trusted but a conflict (`waits_for_review true`, `conflict true`) | `country` is listed | 08A §7B.4 "conflicts are always listed" |
| UCj·C4(d) | the same form | fields without `waits_for_review` (an older fixture) | listed as today (every `ai` `suggested`) | §How to work (fallback) |
| UCj·C5(a) | form landing | opened from Details; every `ai` `suggested` value has `waits_for_review false` | the form does **not** land on AI review | 08A §7B.3 |
| UCj·C5(b) | "All checked" | the same, research not running | the AI review tab shows `All checked ✓`; closing Details asks the writer once (`requestTexts(…, 'all_checked')`) | 08A §7B.3; 08C WC3 |
| UCj·C5(c) | the same | one value `waits_for_review true` | lands on AI review; no `All checked ✓` | WR |
| UCj·C6(a) | `acceptAllKeys(form)` | `country` (trusted, medium), `wood` (waits, medium), `era` (waits, low) | `["wood"]` | 08A §7B.3 "Accept all leaves trusted rows alone" |
| UCj·C6(b) | the Research panel | the same | the button reads `Accept all (1)` | MC-A12 count, WR |
| UCj·C6(c) | Accept on `wood` (optimistic) | `acceptAiValue` held pending | `wood` leaves the list at once (its copy has `waits_for_review false`) | guide 05 §"How to make an action instant" |
| UCj·C7(a) | AI review tab | no value waits; 2 trusted suggestions | `All checked ✓` and `2 AI values you trust are filled in without waiting for you.` | 08A §7B.3 |
| UCj·C7(b) | the same | no value waits; 1 trusted suggestion; then none trusted and nothing AI | `1 AI value you trust is filled in without waiting for you.`; then the line is absent | `reviewWords.ts` |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/form` · `npx vitest run src/features/settings` · `npm run typecheck`

## Closing gate (once, after the last unit)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`. (If a Rust file had to change — a declared deviation — run master plan §7.2 in full.)

## Guide files (flow §7A)
- `docs/guide/01_product.md` the Settings › Research and › Writer rows: "Doesn't need my approval" per field/text with
  its record; the form's review list leaves trusted values out (conflicts stay).
- `docs/guide/02_architecture.md` §Window data: the form's review selectors read `waits_for_review` (one helper
  `waitsForReview`); `qk.trustRecords`; trust saves invalidate the form and research keys.
- `docs/guide/04_change_impact.md` (append): "Change the review rule → `mechanisms/review.rs` only; the window reads
  `waits_for_review` (`useReviewDecisions.ts` `waitsForReview`) — never recompute it in a component".

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/form src/features/settings` ·
`npm run typecheck`. The implementer's closing stamp stands. Also check by reading: no component other than
`waitsForReview` tests `ai_status === 'suggested'` to decide listing or counting; the `FormDialog.tsx` and
`AiReviewTab.tsx` hunks touch only the selectors and the one line; every new text lives in `trustWords.ts` /
`reviewWords.ts`; no new colour or component kit.

## Manual try-out (the narrative is built from this)
In this worktree, on scratch data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`):
1. Settings › Research: under "Fields research fills", each field shows "Doesn't need my approval" and how often you
   approved its suggestions unchanged. Switch it on for a field you always accept (for example the country).
2. Research an item: that field's value is filled in but not on the AI review list; the badge and the sessions' count
   are one lower. A value that disagrees with an earlier one is still listed.
3. Choose Accept all: the trusted field is left as it is (it already counts).
4. Settings › Writer: switch the title on; write texts for an item; the title does not wait for you (unless it carries a
   "Check:" note) and is accepted when you publish.
5. Switch both off: the values wait for review again.

## Review log

### 2026-12-16 — implement r1 (runner implementer, Claude Opus 5.5)
- **Built.** U1: `trustWords.ts`, `TrustList.tsx` (rows: name, the kit `Switch` "Doesn't need my approval", the record from
  one `reads.trustRecords(keys)` read); Settings › Research shows it under "Fields research fills" over `fill_keys`,
  Settings › Writer as a group "Texts that need no approval" over the five texts (condition report key from
  `condition_report_key`); a switch saves at once (`saveResearchSettings` / `writerSettingsSave`), puts the old state
  back and shows the section's error line on a refusal, and on success calls `trustChanged()` (prefix invalidation of
  `['form']`, `['research','status']`, `['research','overview']`, `refetchType: 'active'`). `qk.trustRecords`,
  `reads.trustRecords`, `trustChanged` appended. U2: `waitsForReview`, `acceptedByAll`, `trustedSuggestion` in
  `useReviewDecisions.ts`; `toReview`, `reviewEntries`, `acceptable`, `acceptAllKeys`, the Research panel's count read
  them; the optimistic accept sets `waits_for_review: false`; `reviewWords.ts` `trustedNote(n)` under "All checked ✓" /
  "Nothing to confirm". Guide 01, 02, 04 updated.
- **Assumptions.** (1) `waitsForReview(v)` = `ai` ∧ `suggested` ∧ (`waits_for_review ?? true`) rather than the plan's
  `waits_for_review ?? (ai ∧ suggested)`: the same answer for every server row (the server sets `true` only on live `ai`
  `suggested` rows), and the existing fixtures, which UCi gave `waits_for_review: true` on accepted and human values
  too, keep today's lists with no fixture edit. (2) The Research switch saves the section's shown block with the new
  `trusted_keys` (as the plan says), so other unsaved edits on the page are saved with it; the Writer switch likewise
  saves the shown writer settings (the banned-words box's unsaved text is not included, it is saved by Save). (3) The
  Research trust list sits just below the "Fields research fills" group (inside it would change that group's list items,
  which `r13_research_fills` counts). (4) The list's names and the help line ("Fields that need no approval", "Texts
  that need no approval", one explanatory sentence) are new texts in `trustWords.ts`. (5) While records load, the
  record cell is empty.
- **Deviations.** `FormDialog.tsx` gains one prop line passing `trusted={trustedSuggestions}` to `AiReviewTab` (and the
  count beside the selectors); `AiReviewTab.tsx` gains the optional prop `trusted` besides the two empty-state lines —
  the tab has no other way to know the trusted count. No fixture edits, no Rust change.

### 2026-12-16 · review r1 (opus) — APPROVED_WITH_NOTES
**Perimeter.** `git diff --stat 1cc60c4e^ f559c24a`: exactly the 18 declared paths (13 UI files, guide 01/02/04, the
plan's Tracker/Review log, the implementer handoff); no Rust, no fixture edits.
**Checks (Review mode, once, sequential).** `npx vitest run src/features/form src/features/settings` 97 files / 609
tests passed · `npm run typecheck` exit 0. The implementer's closing stamp (build, typecheck, `npm test` 2379) stands.
**Verified correct.** `waitsForReview` = `ai` ∧ `suggested` ∧ (`waits_for_review ?? true`): equal to the plan's form
for every server row, since `mechanisms::review::waits_for_review` is true only on live `ai` + `suggested` rows; the
only remaining `ai_status === 'suggested'` outside it is `AiPopover.tsx` (shows the popover's actions, not a list or
count). `toReview`, `reviewEntries` (→ badge, landing via `waitingSuggestions`, `allChecked`), `acceptable`,
`acceptAllKeys` and the Research panel's count all read the helper / `acceptedByAll`; the optimistic accept sets
`waits_for_review: false`. `AiReviewTab` hunk = optional `trusted` prop + the note under both empty headings;
`FormDialog` hunk = the selectors + one prop line (declared deviation). New texts only in `trustWords.ts` /
`reviewWords.ts` (exact §4.5 strings); kit `Switch`, no new colour. Settings: the switch saves at once through the
section's save, reverts and shows the section's alert on refusal, and on success invalidates `['form']`,
`['research','status']`, `['research','overview']` (`refetchType: 'active'`); `fill_keys` edits never touch
`trusted_keys` (D-R13). Tests C1–C7 (21 rows) each observe the row's outcome at its boundary and would fail on the
wrong one (e.g. C4(a) a selector ignoring the field lists 3 rows; C7(a) counts an `accepted` row with
`waits_for_review true` as not trusted; C3(d) runs the real `useReviewQueue`). H1–H8 hold (no backend, no write path,
no platform concept in core).
**Assumptions.** None contradicts the book; all five go to the owner in the narrative.
**Notes (lane backlog `backlog_uc_review/UCj_trusted_fields_screens.md`).** N1 the records are read once per app run
and never marked changed; N2 a switch saves the whole shown section (other unsaved edits included); N3 the
FormDialog/AiReviewTab prop line (lane I merge); N4 two quick switches can flicker.
