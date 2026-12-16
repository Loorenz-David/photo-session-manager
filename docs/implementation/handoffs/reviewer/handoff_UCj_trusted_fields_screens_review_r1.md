---
plan: UCj_trusted_fields_screens
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus (pipeline-reviewer)
---
# Review — UCj_trusted_fields_screens, r1: APPROVED_WITH_NOTES

## Gate
Tracker line read `IMPLEMENTED`; checkpoints `1cc60c4e` (U1), `872d9d1e` (U2), `f559c24a` (closing) are in `git log`.

## Verified correct
- **Perimeter.** `git diff --stat 1cc60c4e^ f559c24a` = exactly the 18 declared paths (13 UI files, guide 01/02/04,
  plan Tracker/Review log, implementer handoff). No Rust, no fixture edits, nothing undeclared.
- **Checks (Review mode, once, sequential).** `npx vitest run src/features/form src/features/settings`: 97 files, 609
  tests passed. `npm run typecheck`: exit 0. Implementer's closing stamp (build, typecheck, `npm test` 337 files /
  2379 tests) stands.
- **One predicate.** `waitsForReview(v)` = `ai` ∧ `suggested` ∧ (`waits_for_review ?? true`). For every server row this
  equals the plan's `waits_for_review ?? (ai ∧ suggested)` because the backend's `mechanisms::review::waits_for_review`
  is true only on live `ai` + `suggested` rows. The only other `ai_status === 'suggested'` in non-test code is
  `AiPopover.tsx` (which popover actions show), not a list or count. `toReview`, `reviewEntries` (and through it the
  step badge, `waitingSuggestions` → landing, `allChecked` → writer ask), `acceptable`, `acceptAllKeys` and
  `ResearchPanel`'s count all read the helper or `acceptedByAll` (= waits ∧ not low ∧ not conflict). Optimistic accept
  sets `waits_for_review: false`.
- **Hunks in shared files.** `AiReviewTab.tsx`: optional `trusted` prop + the note under "All checked ✓" and "Nothing
  to confirm"; `FormDialog.tsx`: selectors + `trustedSuggestions` + one prop line (declared deviation, see N3).
- **Settings.** `TrustList` uses the kit `Switch`, one `reads.trustRecords(keys)` read, record text from `trustWords.ts`
  (exact §4.5 strings: `Doesn't need my approval`, `a of n approved unchanged`, `Not checked yet`). Research and Writer
  switches save at once, revert and show the section's alert on refusal, and on success call `trustChanged()`
  (prefix invalidation of `['form']`, `['research','status']`, `['research','overview']`, active refetch). Unticking a
  fill key never touches `trusted_keys` (D-R13). Writer condition-report row keyed by `condition_report_key` (D-R12).
- **Tests (21 rows).** Each row's test observes the outcome at the row's boundary and would fail on the wrong one:
  C1(a) exact rows, labels, unchecked switches and both record texts; C1(b)/C2(b) the saved `trusted_keys`; C1(c) list
  shrinks and the next Save still carries `country`; C3(a) `isInvalidated` on the three prefixes and not on
  `['settings','app']`; C3(b) one call with both keys after a rerender; C3(c) alert text and switch back off; C3(d) the
  real `useReviewQueue` drops session 7; C4(a–d) exact row keys and badge (a selector ignoring the field would list 3);
  C5(a–c) landing, `All checked ✓`, `writerRequest(4, 'all_checked')` once; C6(a) `["wood"]`, C6(b) `Accept all (1)`,
  C6(c) row leaves with the accept call pending; C7(a) count 2 with an `accepted` row carrying `waits_for_review true`
  correctly excluded; C7(b) singular text, then no note. No over-engineered test (no call-count-of-internals, no
  private helper, services mocked at the module boundary as the plan prescribes).
- **Assumptions.** None contradicts 08A §7B or 08C §7A.5; all five are told to the owner in the narrative.
- **H1–H8.** Hold: no backend change, no write to an external platform, no platform concept added to core, trust is
  decided by the backend and only read by the window (H8).
- **Guide.** 01, 02, 04 updated as the plan lists.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
`docs/implementation/backlog_uc_review/UCj_trusted_fields_screens.md` (one line in `docs/implementation/backlog.md`):
- **N1** the trust records are read once per app run (`staleTime: Infinity`) and nothing marks them changed, so after
  more reviews Settings shows an old "a of n" until restart.
- **N2** a switch saves the whole shown section (other unsaved edits included; an invalid unrelated edit makes the
  switch refuse) — implementer assumption 2.
- **N3** the declared extra prop line in `FormDialog.tsx` / `AiReviewTab.tsx` beyond "selectors / one line" — lane I
  merge risk, small.
- **N4** two quick switches can flicker before the second reply lands; end state right.

## Lessons for the plans
- A plan row that says "read once" (C3(b)) should also say when the read is marked changed; here the record's freshness
  after review decisions was left unstated (N1).
- "Change only the selectors" in a shared file needs a stated escape for the prop that carries a new count (N3).

## Perimeter declaration
Written: this handoff; `docs/implementation/narratives/UCj_trusted_fields_screens.md` (rewritten from the planner's
draft); `docs/implementation/plans/UCj_trusted_fields_screens.md` (Tracker line, Review log entry);
`docs/implementation/backlog_uc_review/UCj_trusted_fields_screens.md` (new); `docs/implementation/backlog.md` (one line
appended). No production or test file touched; no probes (flow §4); no commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
