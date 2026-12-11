---
plan: CR29_screens_kept_in_the_window
role: implement
round: 1
state: DONE
date: 2026-12-08
actor: codex
---

# CR29 — Screens kept in the window · implement r1

## What was built
- **The Sessions page now comes back at once.** When you open a session and go back, the list is still there: its
  pictures, research pills, conversation badges and label markers all show on the first frame. The same goes for
  another filter or page you already visited. If the phone or research changed a session while the page was closed,
  the page has already caught up when you return. Resting the pointer on a row (or focusing it) reads that session
  ahead, so opening it shows its photos at once. Covers on the list are loaded ahead.
- **Details (D) opens at once the second time.** It shows the values, the AI suggestions, the research and writer
  blocks and the item-type choices as you last saw them, then brings them up to date quietly. A research run or a
  session change while Details is closed is picked up in the background. The first time ever, Details shows the title,
  the item type, the four steps and "Loading the form…", with no empty fields. Accepting or rejecting a suggestion still
  shows at once and goes through the form's lane. The decided form is published so other parts of the window can see
  it. A refusal puts the suggestion back, with one message.
- **Underneath:** one TanStack Query client per window (`lib/query/`) replaces the hand-made caches:
  - `rememberView`/`rememberRows` and the drawings map. The old bound of eight sessions is gone: going back to the
    first of ten sessions shows its photos and drawings at once.
  - Settings: never stale, never retried, never re-read on focus or reconnect, and it keeps working offline.
  - Change messages reach the client through one bridge per window. A kept view never moves back to an older revision.
  - The build does not bundle devtools.

## Tests → criterion rows
New test files (32 tests in total):
- `apps/desktop/src/lib/query/__tests__/cr29_client.test.tsx`: CR29·C1(a)–(d) (QC1 settings, offline, one client,
  search gcTime), C2(a)–(d) (QC4 `keepNewer`, QC5 shown keys).
- `apps/desktop/src/features/workspace/__tests__/cr29_views_in_client.test.tsx`: C3(a)–(c) (the session and template
  views kept, no bound of eight), C4(a)–(c) (drawings kept, newest read wins, `illustrations_changed`), C5(a)–(c)
  (the shown session published as `session:<id>`).
- `apps/desktop/src/features/sessions/__tests__/cr29_sessions_kept.test.tsx`: C6(a)–(d) (the page at once,
  `from=kept`, a new question, back to Open), C7(a)–(b) (side answers kept), C8(a)–(e) (`session_rev`, `labels_changed`,
  `conversations_changed`, `picture_ready` while away), C9(a)–(d) (covers ahead, hover read-ahead).
- `apps/desktop/src/features/form/__tests__/cr29_details_kept.test.tsx`: C10(a)–(d) (Details at once, then current;
  the first open; research/writer/types), C11(a)–(b) (`research_changed` and `session_rev` while closed), C12(a)–(c)
  (decision on the lane, kept answer, shown in the client, rollback with one toast).

Re-derived existing tests (the behaviour each checks is unchanged):

| Test | Row behind the change | Why |
|---|---|---|
| `features/sessions/__tests__/a19_review_queue.test.tsx` | C6(d), KS4 | the table is queried again once a question never asked before has loaded |
| `features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx` c9c, c9d | C6, KS1 | wait for the Page 2 button (`findByRole`): the client notifies on its next tick |
| `h2_list_pages_and_pictures.test.tsx` c9f | C6, KS1 | 2 list calls instead of 3: the clamped answer is kept under page 2's key |
| `features/form/__tests__/a11_ai_review_tab.test.tsx` a19_details_opens… | C10(a), KS5 | `forgetViews()` between its two renders, because the kept form now shows first |
| `features/pending/__tests__/p18_pending_state.test.tsx` C2(b) | C6, QC1 | `waitFor` the rows: the client notifies on its next tick |

## Assumptions
1. `keepNewer` accepts `null` as the kept value or as the answer (the template view may be `null`).
2. A `qk.searchPictures()` key was added to the registry for `picture_ready` of kind `search`.
3. Search keys' `gcTime` (10 min) is set by wrapping the client's `defaultQueryOptions` (no subclass).
4. The window's client is mounted when it is created, so offline and focus handling work without a provider in tests.
5. The drawings bridge entry marks the key stale (`refetchType: 'none'`), then re-reads through `refreshIllustrations`
   only while the key is observed. This keeps DS1's "the newest read wins".
6. Side answers (pills, badges, labels, covers) are not re-read at mount; they follow their bridge entries. Item types
   are re-read at mount.
7. The counts and the Unassigned card keep the last answer's values while a new question loads.
8. MC-H2.3: the asked page goes back to 1 when the question (filter, search, range) changes.
9. A clamped page answer is also kept under the clamped page's key.
10. Labels: `labels_changed` asks the shown labels with `refresh = access && observed`.
11. The form, research and writer followers carry no revision (`offer(undefined)`): the form has none of its own (IA4).
    So two `session_rev {S,30}` signals while a read is pending give exactly two reads (C11(b)).
12. The dialog and the workspace read their own fold, which is the same object they publish as the shown value.
13. `PendingSteps` (the first-open steps) is a list, not tabs: existing tests click `role=tab`.
14. WriterBlock's `refresh` parameter was dropped: the bridge brings the writer status up to date.
15. The hover read-ahead also preloads the session's pictures (`preloadSession`).

## Deviations
- `WorkspacePage.tsx` and `SessionsPage.tsx` were edited in U1, outside U1's file list. Both read the removed
  `rememberedView`/`rememberRows`, so U1 could not compile without them. The change there was minimal.
- `ResearchPill`'s per-session follower, used by the header's pill, stays. Moving the header is CR30's scope. The
  Sessions page's own `onLabelsChanged` summary listener also stays, for the same reason.

## Files changed
Production code:
- `apps/desktop/package.json`, `apps/desktop/package-lock.json`
- `apps/desktop/src/lib/query/`: `client.ts`, `keys.ts`, `revisions.ts`, `shown.ts`, `bridge.ts`, `prefetch.ts`,
  `index.ts` (all new)
- `apps/desktop/src/lib/instant/changes.ts`
- `apps/desktop/src/main.tsx`
- `apps/desktop/src/test/setup.ts`
- `apps/desktop/src/features/workspace/`: `useWorkspaceState.ts`, `WorkspacePage.tsx`, `illustrationsCache.ts`,
  `useIllustrations.ts`, `SessionsPanel.tsx`
- `apps/desktop/src/features/shell/Header.tsx`
- `apps/desktop/src/features/sessions/`: `SessionsPage.tsx`, `usePictures.ts`, `ResearchPill.tsx`, `SessionRow.tsx`
- `apps/desktop/src/features/conversations/SessionBadge.tsx`
- `apps/desktop/src/features/labels/useSessionLabels.ts`
- `apps/desktop/src/features/form/`: `useFormState.ts`, `useReviewDecisions.ts`, `FormDialog.tsx`, `WriterBlock.tsx`,
  `ItemTypePicker.tsx`

Tests:
- New: the four `cr29_*` files above.
- Re-derived: `a19_review_queue`, `h2_list_pages_and_pictures`, `a11_ai_review_tab`, `p18_pending_state`.

Docs:
- `docs/guide/02_architecture.md` (`lib/query/`)
- `docs/guide/04_change_impact.md` (change messages ↔ query keys)
- `docs/guide/05_working.md` (step 7 of How to make an action instant)
- `docs/implementation/plans/CR29_screens_kept_in_the_window.md` (Tracker line and Review log only)
- This handoff.

No Rust was changed. No archgraph delta.

## Checkpoint SHA
1. U1: `4df3015a`
2. U2: `f9a8d6e9`
3. U3: `8faf12e7`
4. Close: the commit after this handoff, which holds the plan's tracker and Review log, the `p18_pending_state`
   re-derivation and this file.

## Stamp
Each command was run once, in this order:
1. `cd apps/desktop && npm run build`: built. `dist` has no `react-query-devtools` and no `ReactQueryDevtools`.
2. `cargo test --workspace`: all test results ok (2208 testkit suite, 466, 306, 273, 165, 142, 81, 34, 20, 11, 1).
3. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
4. `cargo fmt --all -- --check`: clean.
5. `cd apps/desktop && npm run typecheck`: clean.
6. `npm test`: 1873/1874. The one failure was `p18_pending_state` C2(b), which failed every time (see above). It was
   re-derived, and the re-run of that file passed 6/6. With the fix, the suite is 1874 green.

## Manual try-out
On the work Mac:
1. Open the Sessions page, open a session, go back: the list is there at once, with its pictures, pills and badges.
   Change the filter, go to page 2, go back to Open: each shows at once.
2. Leave the Sessions page while the phone or research changes a session. Come back: the change is already there.
3. Rest the pointer on a session row for a moment, then open it: its photos show at once.
4. In a session press **D**: Details opens with the values and AI suggestions. Close it and press D again: it opens at
   once.
5. Open ten or more sessions one after the other, then go back to the first: its photos and drawings show at once.
6. Turn the Mac's Wi-Fi off: the window keeps reading and showing as before.
7. In the day's log, look for `screen.shown screen=sessions … from=kept` and `screen=details … from=kept` on the
   returns.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
