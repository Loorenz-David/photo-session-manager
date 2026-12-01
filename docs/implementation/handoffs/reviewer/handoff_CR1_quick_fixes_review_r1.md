---
plan: CR1_quick_fixes
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-11-28
actor: opus
---
# Handoff: CR1_quick_fixes, review r1

**Verdict: CHANGES_REQUESTED.** Two small blocking findings: one B1 (three stage names in Settings → AI spending
do not match the exact texts) and one B2 (the C2(e) stylesheet test accepts `min-width` only). Everything else
holds. Seven notes went to the backlog. No owner cards.

## Gate
- The Tracker line read `IMPLEMENTED (2026-11-28, codex)`.
- Checkpoints `f0d3395e` (U1), `b6230099` (U2), `d68047a1` (U3 partial) and `6e991530` (continuation) all exist in
  `git log`. The tree was clean at review time. Gate passed.

## Verified correct
- **Perimeter.** `git show --stat` on each checkpoint (plus `920ecccd`, which holds only the blocked r1 handoff). Every
  declared Files path of U1–U3 and the continuation is present. The extra paths are all perimeter-rule edits (§3
  (a) compiler-required, (b) fixture/mock-only): a `sessionRow` mock, `name`/`sku` on preview fixtures,
  `cost_micro_usd: 0` on status fixtures, "AI spending" in the t1 nav list, three borrow fixes in the SQLite store,
  and `mod` order in `suite/main.rs`. I read each one: none changes a behavioural assertion. The handoff does not list
  the U1–U3 extras (backlog note).
- **Checks, run once on tree `687300a9` (code = `6e991530`), as the plan's Review mode says:**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-testkit --test suite -- cr1_session_row:: cr1_batch_preview::` | 6 passed |
  | `cargo test -p psm-research --test engine cr1_spending::` | 9 passed |
  | `cargo test -p psm-research --lib spending::` | 2 passed |
  | `npx vitest run src/features/shell src/features/sessions src/features/publish src/features/settings src/features/form` | 72 files, 396 passed |
  | `npm run typecheck` | exit 0 |

  The implementer's full stamp stands (workspace suite, whole-workspace clippy, fmt, sidecar stub, `npm test` 1,255).
  It was taken before the final SQL predicate change. That change touched one store function, and its four row tests
  pass. Nothing I ran contradicts the stamp.
- **HD1 (by reading).** `SessionsService::list` and `row` share one private `row_from_record`. `session_list_records`
  and `session_list_record` share one private store function `session_list_record(conn, id, …)`. So the two paths
  cannot drift. `row` reads only that session's data: `remote_cover(id)` (the same SQL as `remote_covers`, with
  `WHERE s.id=?2`) and `session_cleared(id)` (the same join as `cleared_sessions`). Session 1 and an unknown id give
  `None`. `list`'s filter and query still use the same status and title/SKU as before. C1(a–d) compare `row(id)` with
  the list's row by struct equality, across arranged, late-photo-changed and shop-only remote rows. They would fail
  on any field that differs.
- **HD2 (by reading).** `.header-actions` for a session ≠ 1 always renders the `details`, `arrange`, `output` and
  `menu` spans. The arrange button appears only once identity is known, and never for an archived session. The output
  slot is empty while `integrationKind` is unknown, then shows Export or Publish. `PublishProgress` is the first child.
  CSS sets `width: 230px` / `110px` and `flex: none`. These spans are flex items, so the width applies. Nothing in
  `Header` waits on `sessions_list`. `usePublish` keeps its full-list read only for the bell count, as §4.1 allows.
  C2(a–d, f) and C3(a–b) observe the rendered slot sequence, the slot contents and the `sessionRow` calls. C3(a)'s
  sessions mock has no `listSessions` at all, so a header that still used it would fail.
- **BP1/BP2.** "Review & publish N" now sets `batchIds` and opens `PublishPopover modal` with the ids in selection
  order. Confirm calls `publishConfirm(ids, summary, shown)` once, then `onConfirmed`, which clears the selection and
  reloads. Cancel and Esc call only `onClose`, which keeps the selection. The page's own Esc handler is off while the
  dialog is open. `BatchQueue.tsx` is deleted. `queueStrip`, `queueConfirm` and `publishSlot` are gone (grep finds no
  reference left). The single-session popover call sites are unchanged. `preview` sets `name` (item type, else title)
  and `sku` from `store.item`; nothing else in the preview changed. C4(a)'s `getForm`/`getSessionView` mocks are the
  modules the old `BatchQueue` imported, so its "not called" checks are real.
- **Removed tests are exactly those listed:** p15 `C5(a)`, `C5(b)` and `queueFixtures`; p67 `C4(a)`, the test that
  rendered `BatchQueue`.
- **SP1/SP2.** The ledger DDL matches SP1. `schema::ensure` backfills with `INSERT OR IGNORE … FROM research_calls`.
  `end_call` is the only statement that sets a call's cost, and its three callers in `gateway.rs` (answered, failed
  with fallback, recovered-open) are each followed by `record_call_cost`, in the same transaction, which upserts from
  the call row. Retention deletes only `research_calls` and `research_outbound`, never the ledger.
- **SP3–SP5.** In `report`, `write` maps to Writer, `browse` to Search window and every other trigger to Research.
  Periods use local calendar dates from `chrono::Local`. Earlier cost is `run.cost − Σ ledger` when above 0, dated by
  `started_at` and else `queued_at`; it goes into the period total, the source and `earlier_micro_usd`, never a stage.
  Stages are sorted by `Stage`'s derived `Ord` (declared observe … write) and zeros are dropped. The costliest
  sessions are sorted by greater total, ties by id; zeros and missing sessions are left out; five are kept. C6(a–d),
  C7(a–f) and C9(a) assert exact values. The harness clock is fixed (T0 = 2025-10-25), so the "earlier this month"
  fixtures never land on today.
- **SP6 (except the finding).** `money()` moved unchanged to `lib/money.ts`, and WriterPanel re-exports it. The
  ResearchPanel shows `Cost <money>` under `[data-run-cost]` when a run exists. `RunView.cost_micro_usd` is set in both
  `runs.rs` and `writer/api.rs`. Settings lists "AI spending" after Writer, only when research is configured. The
  section reads once each time it opens. C8(a–e) and C9(b–d) observe the rendered texts.
- **Assumptions.** (1) Existing Settings layout, read on open: delegated choices; consistent with SP6 and the plan's
  Notes. (2) SKU as the name when a session has no type and no title: the plan's delegated choice. (3) One `money()`
  everywhere: as §4.1 says. None contradicts the book.
- **H1–H8.** H1: batch publish still needs the confirmation button (one `publishConfirm`). H4: ledger upsert and
  backfill are idempotent (C6(d)). H6: Export shows when no integration is set. H7: no platform concept added to core
  (`name`/`sku` are core item fields). H8: `session_row` and `research_spending` are thin wrappers around service
  calls. H2, H3 and H5 are untouched. No secrets, and the tests call no live service.
- **Guide.** 01, 02 and 04 are updated for the one-row read, the batch path and the ledger, and the book-pending row
  is added.

## Findings

### F1 · B1 · route: production. Three stage names in Settings → AI spending are not the exact texts
- **What is wrong.** `SpendingSection.tsx` `stageNames` maps `find → "Find"`, `read → "Read"`, `write → "Write"`.
  The exact texts are "Visual search" (find), "Read pages" (read) and "Write texts" (write). Observe, compare,
  labels, condition and decide match. The owner opening Settings → AI spending after a run with page reading or a
  writer run sees "Read $0.20" and "Write $0.30" where the plan says "Read pages" and "Write texts".
- **Authority.** `master_plan_corrections.md` §6 Texts ("exact; UI"), Spending: stages "Look at photos" (observe),
  "Visual search" (find), "Read pages" (read), "Compare", "Labels", "Condition", "Decide", "Write texts" (write). The
  CR1 plan's "Open details: A35 first, then §5 and §6".
- **Correction.** Set `stageNames` to the eight §6 texts exactly. No new test is required. C8(c)'s observe and decide
  rows must still pass.
- **Files the fix may touch.** `apps/desktop/src/features/settings/SpendingSection.tsx`.

### F2 · B2 · route: production (test). C2(e) accepts a stylesheet with only `min-width`
- **What is wrong.** `cr1_c2e_slots_have_fixed_css_width_and_flex` matches
  `\.header-slot-<n>\s*\{[^}]*width:\s*[^;]+;[^}]*flex:\s*none`. The `[^}]*` before `width:` also takes in `min-`,
  so `.header-slot-arrange { min-width: 230px; flex: none; }` passes. I checked this by running the same regex in
  `node` against a stylesheet with only `min-width`: both slots pass. The row says "declare a `width:` (not only
  `min-width`)". A slot with only `min-width` grows with its label and moves Details. That is exactly the user-visible
  fault HD2 prevents, and this test would not catch it.
- **Authority.** CR1 plan row CR1·C2(e). flow.md §5 B2 ("its test cannot fail on a wrong outcome … accepts several
  outcomes").
- **Correction.** Make the match require the property `width` itself, not a property ending in `width`. For example,
  take the rule body (`\{([^}]*)\}`), split it on `;`, and check that one declaration's property is exactly `width`
  and one is `flex: none`. A boundary such as `(?:^|[\s;{])width\s*:` also works. The production CSS already
  satisfies this, so only the test changes.
- **Files the fix may touch.** `apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx`.

**Fix-cycle test scope.** `cd apps/desktop && npx vitest run src/features/settings src/features/shell` and `npm run
typecheck`. No Rust file changes, so no Rust suite.

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR1_quick_fixes.md` (the plan's Review mode names this file, not
`backlog.md`):
1. A deleted session's spending drops out of every total, because the report skips ledger rows whose run is gone. SP4
   "total always" and "today = day cap" disagree in this case. Route: plan.
2. C7(a) re-derives the day-cap sum instead of calling `day_spend`.
3. The `usePublish` switch to `sessionRow` has no row test, and a stale answer can land after a session switch.
4. The slot ellipsis does not reach the button text (cosmetic).
5. The handoff's perimeter list leaves out the U1–U3 perimeter-rule files.
6. The single-form "opens on Details" check left with the removed batch test (as planned).
7. A stale doc comment on `useSessionIdentity`.

## Lessons for the plans
- A criterion row about a stylesheet ("declares `width:` not only `min-width`") invites a text regex. Next time, name
  the check as the declared property set of the rule, not the text.
- When a contract says "kept for good", say what happens when its owner row is deleted (session deletion cascades to
  runs). SP4 left this open.

## Write perimeter (this session)
- `docs/implementation/handoffs/reviewer/handoff_CR1_quick_fixes_review_r1.md` (new)
- `docs/implementation/backlog_corrections/CR1_quick_fixes.md` (new folder and file)
- `docs/implementation/plans/CR1_quick_fixes.md`: the Tracker line and one Review log entry
- No production or test file was edited, not even temporarily. The only probe ran a regex in `node` from `/tmp`
  against an in-memory string; it touched no file. No commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
