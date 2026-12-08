---
plan: CR26_batch_and_compare
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-08
actor: opus
---
# CR26 review r1: CHANGES_REQUESTED

The engine side (batch Research again, batch Write texts again, their commands) and Compare within the item type are
correct and well tested. Two small things block. The sessions UI suite is red because of this phase, though the
handoff calls the failure pre-existing (F1, a test-only fix). The publish confirmation gets the sessions in screen
order instead of the order they were ticked (F2, one line).

## Verified correct

- **Gate.** Tracker `IMPLEMENTED`. Checkpoints `74ec5746` (U1), `ecb22e79` (U2), `cefca8d7` (U3) and the record
  `79422eab` are all in `git log`. Tree clean at `ec3a5536`.
- **Perimeter.** `git diff --stat 74ec5746^ cefca8d7` = 26 paths, equal to the handoff's Files changed (U1 12, U2 5,
  U3 9). `79422eab` adds only the plan's tracker/log and the handoff.
- **Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite research::cr26_batch_actions::` 11/11;
  `… cr11_comparisons::` 13/13; `cargo test -p psm-desktop cr26_c3` 2/2; `cargo clippy --workspace --all-targets -- -D
  warnings` green; `cargo fmt --all -- --check` green; `npm run typecheck` green;
  `npx vitest run src/features/sessions src/features/settings` **390/391: `h2_c9f_a` red (F1)**. The implementer's
  full-suite stamp stands for Rust. Its one stop (`psm-illustrate` Vision ANE model) is environmental; no CR26 path
  is in that crate.
- **BA2 `run_many`** follows the contract's order of checks:
  - ids asked twice count once, at their first place;
  - missing session or no item → `NoItem` (a store error still fails the call);
  - any `queued`/`running` research run → `ResearchBusy`, with no change (`store::runs` already leaves out `browse`,
    `look`, `write` and `illustrate`);
  - no research photos → `NoPhotos`;
  - first failing prerequisite that blocks creation → its `code()`. This is the same check `run_again` refuses on, so
    `run_again` cannot fail on a prerequisite after it;
  - otherwise `run_again` itself is called.

  The day limit `"0"` counts as reached (`today_spend >= cap`), so C1(d) does test the right case.
- **BA3 `request_many`:** `NoItem`, then the latest research run (`store::runs(..).pop()`, ordered by id) must be
  `finished` or `stopped_at_cap`, else `ResearchNotFinished`. After that it is the writer's own `writer_request(id,
  WriteTexts)`, unchanged: a refusal gives its `WriterBlock` code; an Insert, or AlreadyQueued taking the A24 origin,
  counts as `queued`.
- **BA4:** each command is a single engine call. Without the engine it answers `research_unavailable`, tested through
  the Tauri mock runtime. The DTOs match §4.24; bindings and TS wrappers are present.
- **BA5–BA7:**
  - selectable = not published; publishable = ready or failed;
  - the header label, and the bar disabled at 0;
  - the ⋯ is a Radix `DropdownMenu` with class `photo-menu`, exactly two items, n = the selected count;
  - one call with the selected ids in selection order;
  - toast and error texts match §6 v15 word for word; the selection is kept and nothing opens.
- **The plan's read-only checks.**
  - No research or writer rule is written again in TypeScript: the toast counts are the engine's list lengths.
  - A single session's Run again, Write texts, `request_decision`, publish and the row ⋯ are unchanged.
  - Nothing in the ⋯ menu publishes (C2(e)).
- **CP v15:**
  - `comparison_set` refuses only `other == card` ("compare with another shot"). A `Some(0)` set names no set, and
    `resolve` refuses it before the equality check.
  - The picker lists the open item type first, then the others in `listTemplates()` order.
  - It leaves out the card's own shot only in the card's own set. Original = `null` on both sides.
  - The description matches §6 v15.
- **Rows.** Each of the 29 rows has a test at its boundary that fails on a wrong outcome (F2 aside).
  `cr11_c14d` and `cr11_c18c` were re-derived under their own names.
- **Assumptions.** None contradicts the book: a missing id → `NoItem`, as BA2 step 1 says; `session_photos` includes
  pending previews, the set BA2 step 3 names; duplicates count at their first place (BA1); no badge (the plan's
  default).
- **H1–H8 hold.** Nothing is published; no file is touched; the commands are thin; the rules live in the research
  crate. The guide rows are updated (§7A).

## Findings

**F1: B4, route: production (fix session). The sessions UI suite is red because of CR26.**
- **What is wrong.** `h2_list_pages_and_pictures.test.tsx` `h2_c9f_a_clamped_answer_is_the_current_page` fails 3/3 on
  `cefca8d7` and passes 3/3 on the parent `dc767747` (scratch worktree, removed afterwards). The handoff's
  "pre-existing" claim is wrong.
- **Cause.** A race in the test, not a paging regression. After the clamped answer (page 3 → page 2 of 2), the page
  reads page 2 again (MC-H2.1, unchanged; the calls are `[1, 3, 2]` on the parent too). The test's mock answers that
  read with `pages: 3`, so the "Page 3" button returns. Before CR26 the assertion ran before that read landed. CR26
  renders a checkbox on each of the 25 `in_progress` rows, and now the read lands first. On the parent, a 150 ms wait
  before the assertion fails the same way.
- **Authority.** flow.md §5 B4 (suite red); §4 over-engineering test (the mock is the defect).
- **Correction.** Make the mock consistent with a shrunken list: once page 3 has been answered as clamped, every later
  answer reports 2 pages (30 sessions). Then wait for the third `sessionsPage` call before asserting "Page 3" is
  absent. The row's outcome is unchanged and no production code changes.
- **Files the fix may touch.** `apps/desktop/src/features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx`
  (this test only).

**F2: B1, route: production (fix session). Review & publish opens the publishable ids in screen order, not
selection order.**
- **What is wrong.** `SessionsPage.tsx` builds `publishable` from `groups.flatMap(rows).filter(selected ∧
  isPublishable)`, and `onReview` hands that to the confirmation. `PublishService::preview` keeps the order of the ids
  it receives, so the confirmation lists the sessions in screen order instead of tick order. Before CR26 it got
  `[...selected]`. The same sessions are published.
- **Why the test missed it.** C5(a) ticks R1, R2, R3 in screen order, so it cannot tell the two orders apart.
- **Authority.** master_plan_corrections §5 BA6 ("opens BP1's confirmation with those ids in selection order"); v15
  note BP ("the publishable selected ids, in selection order").
- **Correction.** Take the ids from the selection: `[...selected].filter(id => that row is publishable)`, and use its
  length for the count. C5(a) may tick in a non-screen order (e.g. Lamp, Table, Sofa → `sessionIds` `[23, 22]`) so the
  row can tell the orders apart.
- **Files the fix may touch.** `apps/desktop/src/features/sessions/SessionsPage.tsx`,
  `apps/desktop/src/features/sessions/__tests__/cr26_batch_actions.test.tsx`.

## Notes written to backlog

`docs/implementation/backlog_corrections/CR26_batch_and_compare.md`:
- **N1.** `cr26_c1a` does not assert "exactly one new run" per session.
- **N2.** The `psm-illustrate` Vision ANE test stops `cargo test --workspace` on this Mac (environmental).
- **N3 (process).** Check a "pre-existing" failure on the phase's parent commit before calling it pre-existing.

## Lessons for the plans

- Rows that promise an order (C5(a) "in selection order") need an input whose selection order differs from screen
  order. Otherwise the row cannot fail on that order.
- Turning on a checkbox for more rows changes render timing on the sessions page. Racy waits in neighbouring tests
  (`h2_*`) are exposed by that. Plans touching `SessionsPage` should list `h2_list_pages_and_pictures.test.tsx` in the
  unit's test command, as this plan did.

## Write perimeter of this session

- `docs/implementation/plans/CR26_batch_and_compare.md`: Tracker line and the Review log entry.
- `docs/implementation/backlog_corrections/CR26_batch_and_compare.md`: new file.
- This handoff.
- **Probes:** a scratch worktree of `dc767747` at `/tmp/psm_pre_cr26`. Its node_modules was a symlink, and only the
  worktree copy of `h2_list_pages_and_pictures.test.tsx` was edited, to add a 150 ms wait and log the calls. The
  worktree was removed (`git worktree list` shows only the main checkout). No file of the repository tree was edited
  for a probe, and no database or state was touched.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
