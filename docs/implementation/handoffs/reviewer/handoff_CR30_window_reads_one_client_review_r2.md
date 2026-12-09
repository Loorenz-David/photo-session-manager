---
plan: CR30_window_reads_one_client
role: review
round: 2
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-09
actor: opus
---

# CR30 — The window reads one client · re-review r2 (after fix 1)

CHANGES_REQUESTED, with one MUST item, which is test-only. Fix 1 resolved CR30-R1-B1 cleanly. While checking, I found
that the full UI suite is red in about half of its runs, and that this phase caused it. One test, `cr15_quick_readers`
c2b, has raced since U3 moved the search window's read into the client. It passed 5 of 5 full runs before CR30 and
fails 5 of 9 after. The product is unaffected; the correction is a one-line wait in that test. Fix budget: fix 1 is
spent. Per flow §5, the orchestrator decides between `FIX2_AUTHORISED` and a card.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Whether to authorise fix 2 is the orchestrator's call (flow §5).

## Review history
- **r1** settled C1–C14, the read guard, the bridge, KS5 and H1–H8.
- r1 found one B1: a template write's answer was kept under the item type picked when it answered.
- This round re-checks only that seam, plus anything seen in passing.

## Perimeter check
- `git show --stat f6564bf7` (the fix checkpoint) lists:
  - `apps/desktop/src/features/settings/TemplatesSection.tsx`;
  - `apps/desktop/src/features/settings/__tests__/cr30_settings_templates_health.test.tsx`;
  - `docs/implementation/plans/CR30_window_reads_one_client.md`: the Tracker line and the Review log, which every
    session may touch.

  These are exactly the finding's allowed files. Nothing is extra.
- After the checkpoint, `git diff --stat f6564bf7 HEAD` shows only the fix handoff and this round's prompt (runner
  commits).
- The tree is `f972285d`, and `git status --porcelain` is empty.

## Checks run (one at a time, tree `f972285d` clean)
- `npx vitest run src/features/settings`: 50 files / 306 tests green. This includes both new cases.
- `npm run typecheck`: clean.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- **Full `npm test`, 5 runs.** Reason, recorded before the run: the fix handoff reports a flake that shows only under
  the full parallel run, so narrower evidence cannot answer whether this phase made the suite red.
  - Runs 1, 3 and 5: `cr15_quick_readers` c2b failed.
  - Run 1 also failed `p33_split_grid` C4(d).
  - Runs 2 and 4: 264 / 1916 green.
- **Same suite on the pre-CR30 tree, 5 runs.** Built with `git archive 0e3b20e3 apps/desktop` into
  `/tmp/cr30_r2_pre.z9TT`, with `node_modules` symlinked.
  - c2b passed 5/5.
  - The only failure was a copy artifact: `geometry.test.ts` imports `crates/core/…/composition_cases.json`, which the
    copy did not include.

## Findings resolved
**CR30-R1-B1: resolved as its correction said.** Each clause, with what I checked:
- **Keyed by the template's own type.** `keepTemplate(type, answer, picked)` writes `qk.template(type)` with the
  template's own `item_type` at every write site:
  - lane `send`: `answer.item_type`;
  - create: `made.item_type`;
  - add photos: `latest.item_type`;
  - delete: the deleted template's `item_type`, captured before the call. `null` is kept under it.
- **Shown only while picked.** The editor takes the answer only when `sameType(picked, type)` is true (`type_key`:
  trimmed, lower case). The lane path also needs `alive`.
- **Failure paths.**
  - `failure` re-reads the click-time type and shows it only while that type is still picked.
  - The lane's `refused` path re-reads the picked type. That is the read's own key, so it is correct.
- **The test bites.** I read the new `it.each` against the r1 code:
  - In both cases, `kept('Armchairs')` = [1,2,3] fails the assertion of [1,2,3,4].
  - In the "Add container" case, the shown-cards assertion fails too, because r1's `storeTemplate` called
    `setTemplate` with the Armchairs answer while Tables was picked.
  - It traces to C10 and the finding's correction, so it is not an orphan.
- **Declared judgment call (sound).** The answer is also written under the picked spelling of the same type. Without
  it, that spelling's kept answer would go stale where r1 kept it current. It stays within the finding's files.

## Triage (flow §5)
| Item | Class | Why |
|---|---|---|
| CR30-R2-B4: `cr15_quick_readers` c2b red in about half of full UI runs | **MUST** | Red suite (B4). This phase introduced it (0/5 before, 5/9 after). Every later phase's closing gate hits it. |

No item was DROPped. Notes, not blocking: see "Notes written to backlog".

## Remaining findings

### CR30-R2-B4: the search window's quick-picture test races since U3 · B4 · MUST · route: production (test re-derivation)
- **What is wrong.** `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx` ›
  `cr15_c2b_the_pinned_photo_shows_the_quick_picture_then_the_adjusted_preview` fails intermittently at `:111`.
  - `getByRole('img')` finds nothing inside `pinned-photo`.
  - `SearchWindow.tsx:605` renders the `pinned-photo` container empty until the view has arrived.
  - The test waits for the container only, then asserts the image at once.
  - U3 changed the read from a direct `getSessionView` call to `freshRead(reads.sessionView(sessionId))`, which goes
    through TanStack `fetchQuery` and `revisioned`. The longer async chain often lands after `waitFor`'s first check
    under parallel load.
  - Implement r1 re-derived other timing-coupled tests (Deviation 1, `setup.ts`), but not this one.
- **Evidence.**
  - 3 of 5 full runs failed here on `f972285d`, and the fix handoff saw 2 of 4.
  - 5 of 5 passed on the pre-CR30 tree.
  - The file passes alone.
- **Product impact.** None. The window shows an empty frame, then the photo, as before CR30.
- **Authority.** flow.md §5 B4 ("the build, suite … is red"), with triage MUST for a red suite.
- **Correction (test only).**
  - In both renders, replace the immediate assertion with a wait for the expected image:
    `await waitFor(() => expect(within(screen.getByTestId('pinned-photo')).getByRole('img')).toHaveAttribute('src',
    'asset:/q/51.jpg'))`, and the same with `'asset:/a.jpg'` for the second render.
  - The row's meaning is unchanged: the quick picture first, then the adjusted preview.
- **File the fix may touch.** `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx` (plus the plan's
  Tracker line and Review log).
- **Done when.** The file passes alone, and c2b passes in at least 3 consecutive full `npm test` runs.

## Notes written to backlog
`docs/implementation/backlog_corrections/CR30_window_reads_one_client.md`, "Re-review r2 notes":
1. **A switch away and back during a pending write.** The answer is kept correctly but is not shown until the type is
   picked again. This is pre-existing: it comes from the lane's `alive` guard. I confirmed it with a scratch probe.
2. **Third spellings of a type are not refreshed** by the type's writes. This was declared by fix r2, and r1 behaved
   the same. Suggested fix: key `qk.template` by `type_key`.
3. **The `p33_split_grid` C4(d) flake** is known since 2026-11-05 and is not attributable to CR30.

## Lessons for the plans
- When a phase moves a screen's read behind a shared client, the plan should name the tests that mount that screen
  through the old read, so they are re-derived. Here the search window moved, and a test from another feature's folder
  (`components/photo`) still mounted it.
- A fix round that sees a flake should state whether the flake existed before the phase, for example with one
  comparison run on the pre-phase tree. "Unrelated" was a guess, and it turned out wrong.

## Mutation-probe declaration
- **No production file was touched.**
- **Scratch test.** `apps/desktop/src/features/settings/__tests__/zz_cr30_r2_probe.test.tsx` was a copy of the CR30
  settings test plus one probe test. It was created, run twice and deleted, and `git status --porcelain` was empty
  afterwards.
- **Outside the repository**, the following were left in place: deleting them was refused by the session's
  permissions. They are not part of the repository.
  - `/tmp/cr30_r2_pre.z9TT/`: the pre-CR30 `git archive` copy, with a `node_modules` symlink to the repo's.
  - `/tmp/cr30_r2_pre_{1..5}.log` and `/tmp/cr30_r2_ui_{1..3}.log`: run logs.
- No database, app state or archgraph was involved.

## Write perimeter
- `docs/implementation/plans/CR30_window_reads_one_client.md`: the Tracker line, and the Review log entry "re-review
  r2".
- `docs/implementation/backlog_corrections/CR30_window_reads_one_client.md`: the "Re-review r2 notes" section.
- This handoff.

No commits were made; the runner commits these. There is no narrative, because the phase is not approved.
