---
plan: corrections_e14
role: plan
round: 3
date: 2026-12-08
---
# Re-plan `CR29_screens_kept_in_the_window` on TanStack Query (changelog E14, second amendment)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`). The
E13 chain is **being built in this same tree right now** (IC4, then CR27): read code, never edit it; touch only the files
named under Write. The build runs unattended after you.

## What changed
Round 2 (`handoffs/reviewer/handoff_corrections_e14_plan_r2.md`, commit 984b80d1) planned CR28 and CR29. The owner then
decided (book 11 rule 7, new bullet "The window keeps its answers with TanStack Query"; changelog E14, second
amendment; `CLAUDE.md` Frontend line): the window's kept answers live in **one TanStack Query client**
(`@tanstack/react-query`, current stable v5), not a homemade `lib/instant/kept.ts`. The instant layer of rules 1–3
(predicted results of actions, `lib/instant/` lanes, `useReviewDecisions`) stays; **no Zustand**.

**CR28 is unchanged** (do not edit `plans/CR28_screens_open_at_once.md` nor §5 ML/OW/KV). Re-plan **CR29 only**, and
amend `master_plan_corrections.md` §5 **KS** (and the §3/§4.25/§6/§8/§10 lines that describe CR29) to v17, dated and
citing the second amendment.

## What the re-plan must settle (delegated choices, record them)
- **One client** created once for the window (above the router, in `main.tsx`/`App.tsx`), `staleTime` / `gcTime` that
  honour "kept for the life of the app" (no eviction of open-session data within a working day; KS1's 100-per-kind bound
  may become `gcTime: Infinity` plus an explicit bound, or be dropped: decide and say why). No refetch on window focus
  unless it is already the app's behaviour (the change messages are the update path); `retry` as the app's error
  rules expect (a refused read shows its error as today).
- **Query keys** per screen: the Sessions page per question and page (`[filter, query, range, onlyIds, page]`), its side
  reads (research overview, pictures/covers, badges, labels), a session's view and template view, IC4's drawings,
  Details (`form_get`, research status, writer status, item types).
- **Change messages → cache:** `onSessionsChanged`, `onSessionRevision`, `onResearchChanged`, `onLabelsChanged`,
  `onPictureReady`, `useConversationsChanged` subscribed **once** for the window (not per mounted screen), each calling
  `setQueryData` or `invalidateQueries` on the keys it affects, so a screen not on view is current when it returns.
- **Revisions:** CR22's revision rule (an older answer never replaces a newer one; `RevisionedRead`, `revisionedLoad`)
  must hold inside the query functions / `setQueryData` (KV3 of CR28 advances revisions on activation): fold it in, do
  not lose it.
- **Replace, don't duplicate:** CR22's view cache (`rememberView`/`rememberedView`, `VIEW_CACHE_SIZE = 8`),
  `rememberRows`, and IC4's `illustrationsCache.ts` (DS2) move into the query client; `forgetViews()` becomes clearing
  the client (tests). The bound of eight goes (the v16 notes on IA8 and DS2 are re-stated for v17). `usePageData` stays
  for Settings, Health and the publish confirmation (or moves too if it is smaller: decide).
- **Prefetch:** the covers of the page shown, and on hover/selection of a session row its session view (CR28's kept
  set answers it at once), so an open finds its data already in the client.
- **Details:** opens at once from the client; a first open shows the dialog with "Loading the form…" in place; nothing
  read from the client is used to write (KS5: writes still go through the existing commands and actions).
- **Tests:** vitest with a fresh `QueryClient` per test (`retry: false`); keep the round-2 rows' behaviour (return shows
  kept rows before any new answer and replaces them when the answer differs; a change message updates a screen not on
  view; Details shows the last form at once; beyond eight sessions), re-derived against the client. Add
  `@tanstack/react-query` to `apps/desktop/package.json` and the lock file (an `npm install` in the implementer's run);
  no devtools in the shipped bundle.
- **Guide:** 02 §Frontend structure (the query client and its keys), 04 (change messages ↔ query keys), 05 §How to make
  an action instant (reads go through the client; actions through the instant layer).
- Units ≤ 8 criteria; keep `difficulty: medium` unless the move of CR22's cache makes it high; `depends_on:
  [CR28_screens_open_at_once]` unchanged.

## Write
- Rewrite `docs/implementation/plans/CR29_screens_kept_in_the_window.md` (same id, Tracker NOT_STARTED, empty Review
  log); amend `master_plan_corrections.md` to v17 (KS and the CR29 lines only); update the CR29 part of the E14 comment
  line in `docs/implementation/phases_corrections.txt` if its unit names change.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r3.md`: files written, CR29 in five plain
  lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r3.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
