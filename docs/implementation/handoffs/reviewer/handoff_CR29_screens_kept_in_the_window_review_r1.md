---
plan: CR29_screens_kept_in_the_window
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---

# CR29 — Screens kept in the window · review r1

APPROVED_WITH_NOTES. All 41 rows hold at their boundaries; no B1–B4. Six notes went to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** The plan's Tracker line said IMPLEMENTED. Checkpoints `4df3015a` (U1), `f9a8d6e9` (U2), `8faf12e7` (U3) and the
  close `5c25cce6` all exist.
- **Perimeter.** `git diff --stat 4df3015a^ 5c25cce6` lists exactly the handoff's declared files (42 paths). That
  includes the declared U1 deviation (`WorkspacePage.tsx`, `SessionsPage.tsx`, the importers of removed exports). No
  path is extra or missing.
- **Checks (plan Review mode), run once on clean `6ea72c14`:**
  - `npx vitest run src/lib src/features/sessions src/features/form src/features/workspace src/features/conversations
    src/features/labels src/features/shell`: 795/796.
  - The one red is `features/workspace/__tests__/p66_approve_on_arrival_ui.test.tsx` C3(a). CR29 did not touch that
    file. The run started at 00:00:03 CET. The test makes sessions `now − 2 min` and expects them under the "Today"
    filter, so it fails in the first minutes after local midnight.
  - Variation run: the same file under `TZ=Asia/Tokyo` on the same tree (local 08:00) was 6/6 green. So it is an
    environmental, pre-existing failure, not B4. Backlog note filed.
  - `npm run typecheck`: clean.
  - The implementer's full-suite stamp stands (flow §4A). Cargo was not re-run: no Rust changed.
- **QC1.** `createWindowClient()` sets exactly the contract's defaults. Search keys get `SEARCH_GC_MS` through
  `defaultQueryOptions`, so every path that builds a query gets it. There is one client per webview (`windowClient()`),
  `main.tsx` wraps both branches in `QueryClientProvider`, and `forgetViews()` → `resetWindowClient()` +
  `stopWindowBridge()`. No `@tanstack/react-query-devtools` in `package.json` or the lock file; the lock adds only
  `@tanstack/query-core` and `@tanstack/react-query`.
- **QC4.** `keepNewer` refuses only when both values have a numeric `rev` and the answer's is lower. `revisioned`
  returns what `keepNewer` kept, so TanStack's own write cannot lower `rev`. Every writer of `sessionView` and
  `templateView` was grepped:
  - the workspace reads and `prefetchSession` go through `revisioned`;
  - `storeComposition` and `patchPhoto` go through `keepNewer`;
  - there is no other writer.
- **QC3.** `ensureWindowBridge()` subscribes once per window behind a module flag, called from `useWindowQuery`. No
  screen keeps its own listener for these keys. The exception is `ResearchPill`'s per-session header follower, which is
  CR30's scope and declared. C8(c) proves one subscription across three mounts. Every entry matches the QC3 table; the
  drawings entry is an outcome-equivalent variant (see notes).
- **KS1/KS2 (workspace).** A kept view or template is the first "read" and is shown at the first render. A read
  happens only when `revisionOf(s)` is higher than the kept `rev` or the key is invalidated, which is CR22's rule
  unchanged. The bound of eight is gone from both the views and the drawings.
- **KS4 (Sessions page).**
  - The key holds the `range` token, never `rangeStart(range)`; `rangeStart` is computed inside the query function.
  - The page uses `refetchOnMount: 'always'` and shows the loading state only when nothing is kept.
  - Each answer writes its rows to `sessionRow` and preloads its covers.
  - MC-H2.1's clamp still holds, and the clamped answer is also kept under its own page.
  - `screen.shown` sends `from=kept` when the first rows came from the client.
- **KS5 (read for the Review mode's "no write takes a kept answer as input").**
  - Decisions send the item id and the field key through the lane `form:<item>` (C12(a) asserts
    `acceptSuggestion(I, 'designer', <request id>)`).
  - Field saves send the user's drafts.
  - Accept-all derives its keys from the shown fold, as before CR29.
  - No publish or batch action reads a CR29 key.
  - A decision's answer row is laid over the kept form (`storeAnswer`); a refusal re-reads.
- **QC5.** The workspace publishes `foldShown(stored, pending)` for `session:<id>` and the form lane publishes
  `predictForm` for `form:<item>`, both while mounted. With nothing pending the published value is the stored object
  (C5(c) checks identity).
- **Rows C1–C12 (41 rows).** For each row I read the production path and its test. Every test observes the row's
  outcome at the row's boundary and would fail on a wrong outcome. Examples:
  - C3(a) fails if session 1 is evicted.
  - C3(b) with C3(a) fixes "reads iff higher" from both sides.
  - C6(c) asserts node identity for the unchanged row.
  - C8(b) and C11(b) pin "one in flight, one after".
  - C9(c) and C9(d) pin "nothing twice" against "a newer revision reads".
  - C12(c) asserts the rollback and exactly one toast with its text.
- **Re-derived tests.** `a19_review_queue`, `h2_list_pages_and_pictures` c9c/c9d/c9f, `a11_ai_review_tab` a19 and
  `p18_pending_state` C2(b) only wait a tick, run `forgetViews()` between runs, or count the one call the new
  kept-clamp removes. None weakens an outcome.
- **Assumptions 1–15.** None contradicts the intention. All are reported to the owner in the narrative.
- **H1–H8.** The change is UI only. It adds no external write (H1), touches no file on disk (H2), does no pixel work
  (H3), keeps idempotence (H4), does no UI automation (H5), adds no commerce dependency (H6) and no platform concept
  in core (H7), and changes no business logic in Rust (H8). No secret and no live service in the tests.
- **Guide.** `02_architecture.md` (`lib/query/`), `04_change_impact.md` (change messages ↔ query keys) and
  `05_working.md` (step 7) were updated as the plan's Guide files section asks.

## Findings
None blocking.

## Notes written to backlog
To `docs/implementation/backlog_corrections/CR29_screens_kept_in_the_window.md`, as the plan directs; the prompt's
generic `backlog.md` is superseded by the plan's named file for this track.
1. `p66_approve_on_arrival_ui` C3(a) is midnight-sensitive (pre-existing). Fix: fake the clock.
2. The covers map (`qk.covers()`) now lives for the run, and `SessionRow` prefers it over the row's own
   `cover_preview_path`. A once-fetched shop cover can therefore override a later local cover until a reload.
3. Two departures from the plan's mechanism wording that give the same outcome:
   - the drawings cache keeps its own in-flight map instead of sharing reads through `fetchQuery`;
   - the bridge's `illustrations_changed` entry invalidates with `refetchType: 'none'` and calls `refreshIllustrations`
     while observed, instead of QC3's `refetchType: 'active'`.
4. C10(d)'s `/Research/` button sub-check would pass without a kept research status. The region text equality carries
   the row.
5. The header reads `qk.sessionRow(s)` once, in an effect, without subscribing (unchanged behaviour). CR30 should make
   it a `useWindowQuery`.
6. Plan lesson: U1's file list missed two importers of the exports it removes.

## Lessons for the plans
- A task that removes an export lists every importer in its unit's Files (U1 task 6/7 → `WorkspacePage.tsx`,
  `SessionsPage.tsx`).
- A criterion that depends on "today" or a time filter fixes the clock in its fixture. This applies to existing tests
  as well (note 1).

## Write perimeter (this session)
- `docs/implementation/plans/CR29_screens_kept_in_the_window.md`: the Tracker line → APPROVED, and the Review log entry
  "review r1".
- `docs/implementation/backlog_corrections/CR29_screens_kept_in_the_window.md` (new).
- `docs/implementation/narratives/CR29_screens_kept_in_the_window.md` (new).
- This handoff (new).
- No production or test code was touched. There were no mutation probes (flow §4), no archgraph delta and no commit.
  The runner commits these files.
