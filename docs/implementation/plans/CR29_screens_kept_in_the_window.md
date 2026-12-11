---
phase: CR29_screens_kept_in_the_window
title: Screens kept in the window — the window keeps its answers in one TanStack Query client for the life of the app; going back to the Sessions page (per search, filter and page, with its pills, badges, labels and covers), to a session (its photos, template and drawings, beyond eight sessions) or to Details (its form, AI review, research and writer state) shows the kept answer at once and brings it up to date; the change messages are listened to once for the window and keep the answers current while a screen is not on view; an action's shown result is written into the client so every part of the window shows it at once; a session row hovered is read ahead
difficulty: high
projection: no
depends_on: [CR28_screens_open_at_once]
blocked_on: none
---
# CR29 — Screens kept in the window, on one query client (changelog E14 and its second and third amendments; book 11 "Instant actions, one standard" rule 7)

**Tracker:** APPROVED (2026-12-09, opus: review r1 APPROVED_WITH_NOTES; perimeter = declared paths `4df3015a^..5c25cce6`; review-mode vitest 795/796, the one red a pre-existing midnight-sensitive test, green under another TZ; typecheck clean; all 41 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 6 notes in `backlog_corrections/CR29_screens_kept_in_the_window.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book 11 rule 7, the window's half, on **TanStack Query** (`master_plan_corrections.md` §5 **QC1–QC6**, **KS1–KS5**,
v17): (U1) **the foundation** — one query client for the window (its settings, its key registry, the revision rule
inside it, the one event bridge, the action bridge that writes an action's shown result into it); CR22's view cache and
remembered rows and IC4's drawings cache move into the client and the bound of eight goes; (U2) **the Sessions page**
shows its kept answer per question and page with its pills, badges, labels and covers, is kept current while away by the
bridge, loads its covers ahead and reads a hovered session ahead; (U3) **Details** opens at once with the item's last
known form, AI review, research and writer state, is kept current while closed, and is never written from.
**Not here:** anything in Rust (CR28 made the Mac's reads fast and kept); the other reads of the window (research panel
and pages, conversations, labels box, templates, settings, health, publish, camera and phone status, the search window)
and the read guard: **CR30**; the phone: **CR31**; `usePageData` (Settings, Health and the publish confirmation keep it
until CR30); a change of what is stored or published.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR29·C<n>(<row>)`. Tests are named after their row (`cr29_c1a_<slug>`).
- **Open details:** read book `11` rule 7 (all bullets, including "The window keeps its answers with TanStack Query" and
  "All of the window's data, one understanding") and changelog E14 with its three amendments, then
  `master_plan_corrections.md` §5 **QC**, **KS**, §4.26, §6 (v17), §8 (v17); §5 IA2, IA5, IA8 and the v17 notes (IA8,
  DS2, ML4); `master_plan_illustrator.md` §5 DS; then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies. Expected: tests that asserted the bound of eight (CR22's view cache in
  `features/sessions/__tests__/cr22_open_and_start.test.tsx` / `features/workspace/__tests__/cr22_session_actions.test.tsx`,
  IC4's DS2 in `features/workspace/__tests__/ic4_drawings_with_session.test.tsx`) are re-derived to "no bound"; a test
  that expected a remount to start empty (a loading state, or a read, at every visit) is re-derived to the kept answer
  (each named in the handoff with the row of this plan that changed it).
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR29_screens_kept_in_the_window.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** Shopify, Capture One, the camera, the phone, OpenAI, the network.
- **A fresh client per test:** `src/test/setup.ts`'s `afterEach` calls `forgetViews()`, which now also replaces the
  window's client (`resetWindowClient()`, QC1). No test builds a `QueryClientProvider` itself: every hook of the client
  layer passes `windowClient()` to TanStack explicitly (QC1).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The one client: settings, keys, revision rule, bridge, action bridge; CR22's and IC4's memories moved in, no bound of eight (QC1–QC5, KS1) | 5 | 17 | yes (package, main, lib/query, lib/instant, workspace, sessions panel, header, test setup; vitest) |
| U2 | The Sessions page kept per question and page, its side answers, current while away, covers ahead, a hovered row read ahead (KS2–KS4, QC3, QC6) | 4 | 15 | yes (sessions, conversations badge, labels hook; vitest) |
| U3 | Details and its AI review kept, current while closed, never written from (KS5, QC3, QC5) | 3 | 9 | yes (form; vitest) |
| **Total** | | **12** | **41** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v17 delta), **§4.26, §5 QC, §5 KS**, §6 (v17), §8 (v17); §5 IA (IA1, IA2, IA5, IA8)
  and the v17 notes; `master_plan_illustrator.md` §5 DS (DS1–DS3).
- Book `11` "Instant actions, one standard" rules 1–7; changelog **E14** (three amendments).
- TanStack Query v5 (`@tanstack/react-query`, the version the lock file pins after this unit's `npm install`): the public
  guides "Important Defaults", "Network Mode", "Query Invalidation", "Updates from Mutation Responses" and the
  `QueryClient` reference (`setQueryData`, `getQueryData`, `fetchQuery`, `prefetchQuery`, `invalidateQueries`
  `refetchType`, `refetchQueries` `type`, `clear`); `useQuery(options, queryClient)` (the optional second argument).
- Guide: `02_architecture.md` §Frontend structure, §Events: Rust → UI; `04_change_impact.md` §Backend ↔ frontend
  contract, §Instant actions; `05_working.md` §How to make an action instant.

## What planning found (verified in code on this branch, 2026-12-08; CR27 and CR28 are built before this runs)
- **`usePageData` keeps nothing between visits** (`apps/desktop/src/lib/pending.ts` :31–61). The Sessions page reads
  `sessionsPage(…)` through it (`features/sessions/SessionsPage.tsx` :71–74; the question is `[filter, debouncedQuery,
  range, onlyIds]` and the page, :59–70) and follows changes with `revisionedLoad` + `onSessionsChanged` (:85–99) while
  mounted. **The key holds `range`, never `rangeStart(range)`** (a timestamp computed from now, :72: a key built from it
  would differ at every render). The side reads start empty at every mount: `useResearchOverview(null)`
  (`ResearchPill.tsx` :133–166, own `onSessionsChanged` follower), `usePictures()` (`usePictures.ts`, own
  `picture_ready` listener), `useSessionBadges()` (`conversations/SessionBadge.tsx` :16–31, own
  `useConversationsChanged`), `useSessionLabels(…)` (`labels/useSessionLabels.ts`, own `labels_changed` listener; the
  MC-L3.7 refresh rule). The Labels box number (`labelsSummary`, :112–135) is CR30's.
- **The session's stored parts** (`features/workspace/useWorkspaceState.ts` :171–246): a `RevisionedRead` per part
  (`getSessionView`, `getTemplateView`), CR22's view cache (`rememberView`/`rememberedView`, `lib/instant/changes.ts`
  :102–123, `VIEW_CACHE_SIZE = 8`) as each part's first "read", `revisionOf(sessionId)` deciding whether to read on
  open; framing answers patched in (`storeComposition`, :265–274); the lane's settle on both parts' revisions (:391–395);
  `onSessionRevision` per mounted session (:398–401). `rememberRows` / `rememberedRow` (:125–132) are written by
  `SessionsPage.tsx` :104 and `workspace/SessionsPanel.tsx` :59 and read by `shell/Header.tsx` :89.
- **IC4's drawings cache** (`features/workspace/illustrationsCache.ts`): eight sessions, one read in flight per session
  shared by the open and the strip (DS1), the latest read wins, drawings preloaded once per path (DS3);
  `useIllustrations.ts` re-reads on `illustrations_changed` while mounted.
- **Details reads everything again on every open** (`features/form/FormDialog.tsx`): `useFormState(item.id)`
  (`useFormState.ts` :31–62, `getForm` → `form_get`; latest read wins), `useResearchStatus` (:104–136, own
  `research_changed` listener), `useWriterStatus` (`WriterBlock.tsx` :15–30), `useItemTypes(true)`
  (`ItemTypePicker.tsx` :6–20); the AI review decisions on the lane `form:<item>` (`useReviewDecisions.ts`, CR22,
  `predictForm`).
- **Test isolation today:** `src/test/setup.ts` `afterEach` → `forgetViews()`, `forgetLanes()`, `forgetIllustrations()`.
- **TanStack Query is not installed** (`apps/desktop/package.json`); npm's `latest` on 2026-12-08 is `5.108.7`
  (peer `react ^18 || ^19`; the app has React 19.3.1).

## Unit 1 — The one client

**Unit id:** `CR29·U1` · **Rows:** CR29·C1–C5 · **Changes app files:** yes

### Goal
§5 **QC1–QC5**, KS1: `@tanstack/react-query` added; the window's one client with its settings, created once per
webview in `main.tsx`; the key registry; the revision rule inside the client (`keepNewer`, `revisioned`); the event
bridge's start (its entries for the screens of U2–U3 are added by those units); the action bridge (`publishShown`,
`useShown`) for `session:<id>`; the workspace's stored parts, CR22's remembered views and rows, and IC4's drawings kept
in the client, without the bound of eight.

### Read first
§5 QC1–QC5, KS1, §4.26 · `apps/desktop/src/main.tsx`, `lib/instant/{changes.ts, revisioned.ts, lane.ts, pending.ts,
index.ts}`, `src/test/setup.ts` · `features/workspace/{useWorkspaceState.ts, WorkspacePage.tsx, illustrationsCache.ts,
useIllustrations.ts, SessionsPanel.tsx, preload.ts (CR28)}`, `features/shell/Header.tsx` (:85–110) · tests
`features/workspace/__tests__/{p08_workspace_ui, cr22_session_actions, ic4_drawings_with_session, cr28_open_and_preload}
.test.tsx`, `features/sessions/__tests__/cr22_open_and_start.test.tsx`, `lib/instant/__tests__/cr21_revisioned_read.test.ts`.

### Files
New: `apps/desktop/src/lib/query/{client.ts, keys.ts, revisions.ts, bridge.ts, shown.ts, index.ts}`,
`lib/query/__tests__/cr29_client.test.tsx`, `features/workspace/__tests__/cr29_views_in_client.test.tsx`. Edited:
`apps/desktop/package.json`, `apps/desktop/package-lock.json` (`npm install @tanstack/react-query@^5.108.7`), `main.tsx`,
`lib/instant/changes.ts`, `src/test/setup.ts`, `features/workspace/{useWorkspaceState.ts, illustrationsCache.ts,
useIllustrations.ts, SessionsPanel.tsx}`, `features/shell/Header.tsx`.

### Core mechanisms (the only functions with unit tests)
- `keepNewer` / `revisioned` (QC4) — C2(a)–(d).
- The client's settings (QC1), through a probe component that reads with `useWindowQuery` — C1(a)–(d).

### Ordered tasks
1. Dependency: `npm install @tanstack/react-query@^5.108.7` in `apps/desktop` (package.json and lock). **No
   `@tanstack/react-query-devtools`.**
2. `lib/query/client.ts` (QC1): `createWindowClient()` with the defaults of QC1; the holder `windowClient()` /
   `resetWindowClient()`; `useWindowQuery(options)` = `useQuery(options, windowClient())`; `SEARCH_GC_MS`. `main.tsx`
   wraps both of its branches (`<App/>`, `<SearchWindow/>`) in `QueryClientProvider client={windowClient()}`.
   `forgetViews()` (`changes.ts`) calls `resetWindowClient()` and `stopWindowBridge()` besides what it clears today.
3. `lib/query/keys.ts` (QC2): the key builders of §4.26 for this milestone's keys.
4. `lib/query/revisions.ts` (QC4): `keepNewer(key, answer)`, `revisioned(key, load)`.
5. `lib/query/bridge.ts` (QC3): `ensureWindowBridge()` (idempotent; started by the first hook of the client layer and
   kept), `stopWindowBridge()`; the entry `illustrations_changed` → the session's `drawings` key (QC3 table). U2/U3 add
   their entries.
6. The workspace (KS1, QC4): the session view and template view are the keys `qk.sessionView(s)` /
   `qk.templateView(s)`; each part's `RevisionedRead` reads through `windowClient().fetchQuery({ queryKey, queryFn:
   revisioned(key, load), staleTime: 0 })` and shows what the client keeps at the first render; on open it reads iff
   nothing is kept or `revisionOf(s)` is higher than the kept part's `rev` (CR22's rule, unchanged); `storeComposition`
   writes through `keepNewer`; CR28's `preloadSession` and `screenShown('session', …, 'kept'|'read')` unchanged in
   meaning. `rememberView` / `rememberedView` / `VIEW_CACHE_SIZE` are removed (their callers use the keys).
7. Rows (KS1): every list answer writes each row to `qk.sessionRow(id)` (`setQueryData`; `SessionsPanel.tsx`, and
   `SessionsPage.tsx` in U2); the header reads `qk.sessionRow(s)` where it read `rememberedRow(s)`. `rememberRows` /
   `rememberedRow` are removed.
8. Drawings (KS1, DS1–DS3): `illustrationsCache.ts` keeps its exports' meaning on `qk.drawings(s)` (one read in flight per
   session shared by the open and the strip — `fetchQuery` while one is in flight shares it; the latest read wins; the
   drawings preloaded once per path); `CACHE_SIZE` removed; `useIllustrations` reads the key and no longer listens to
   `illustrations_changed` itself (the bridge does).
9. The action bridge (QC5): `publishShown(subject, value)` / `useShown(subject)` on `qk.shown(subject)`; the
   workspace's lane publishes `foldShown(stored, pending)` for `session:<id>` whenever the stored parts or the pending
   list change, while the workspace is mounted.
10. Tests; guide 02 §Frontend structure (the client, the holder, the keys, the bridge, the shown keys).

### Criteria (5 criteria, 17 rows)
Boundary: C1, C2 at the client layer directly (a probe component that reads with `useWindowQuery`, and
`keepNewer`/`revisioned`); C3–C5 at `WorkspacePage` with Vitest and Testing Library, `@/services/*` mocked as
`p08_workspace_ui.test.tsx` and `ic4_drawings_with_session.test.tsx` mock them, `@/services/screens` mocked,
`@tauri-apps/api/event` `listen` faked so a test can emit `session_rev` and `illustrations_changed`; "leave" = navigating
to another session (or unmounting). Session views carry `rev`. The `offline` / `visibilitychange` events are the ones
TanStack Query v5's `onlineManager` / `focusManager` listen to on `window` (public guides "Network Mode" and "Window Focus
Refetching"; `onlineManager` starts online in v5).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR29·C1(a) | offline | `window.dispatchEvent(new Event('offline'))`; then mount a probe reading key K with a load answering `'x'` | the load is called once and the probe shows `'x'` (the read is not paused) | QC1 (`networkMode: 'always'`: the Mac's commands need no network) |
| CR29·C1(b) | focus | probe answered `'x'` (one load call); dispatch `visibilitychange` (document visible) and `focus` on `window` | still one load call | QC1 (no refetch on focus: the change messages are the update path) |
| CR29·C1(c) | a refused read | the probe's load rejects with `Error('locked')`; wait 5 s of fake time | one load call; the probe shows the error `locked`; nothing kept for K | QC1 (`retry: false`: a refused read shows its error as today) |
| CR29·C1(d) | kept, and the search bound | a probe reads `qk.sessionsPage('open','',…,1)` and one reads `qk.sessionsPage('open','ab',…,1)`; both answer; both unmount; advance fake time `SEARCH_GC_MS` + 1 ms, then 24 h | the search key is gone after `SEARCH_GC_MS`; the key without search is still kept after 24 h | QC1, KS1 ("for the life of the app"; a typed search is dropped after its idle time) |
| CR29·C2(a) | older never replaces newer | `qk.sessionView(S)` keeps rev 10; `keepNewer` with an answer at rev 9 | the kept value is still the rev-10 view (same object) | QC4, IA8 rule 1 |
| CR29·C2(b) | equal | as (a) with an answer at rev 10 (another title) | the answer is kept | QC4 (rule 1: `rev ≥ shown` applies) |
| CR29·C2(c) | newer | as (a) with an answer at rev 11 | the answer is kept | QC4 |
| CR29·C2(d) | without revision | as (a) with an answer without `rev` | the answer is kept | QC4 (rule 1: a view without `rev` is applied) |
| CR29·C3(a) | beyond eight | open sessions 1…20 in turn (each view and template view answered, no revision signalled); open session 1 with both reads pending | session 1's tiles at the first render; no `getSessionView(1)` call started by this open; `screenShown('session', 1, <number>, 'kept')` once | KS1, IA8 v17 (no bound of eight) |
| CR29·C3(b) | a higher revision meanwhile | after (a)'s first visit of S at rev 5, leave; emit `session_rev {S, 7}`; open S with `getSessionView(S)` pending, then answering rev 7 with one more photo | S's kept tiles at the first render; exactly one `getSessionView(S)` call; then the new photo's tile | KS2, IA8 (read iff `revisionOf` is higher) |
| CR29·C3(c) | a reload forgets | after a first visit of S: `forgetViews()`; open S with `getSessionView` pending | the loading state of today and no tile | QC1, KS1 ("a reload forgets") |
| CR29·C4(a) | drawings beyond eight | open sessions 2…13 in turn (`illustrationsList` answered; session 2 has one card); open session 2 with `illustrationsList` pending | session 2's drawing card at the first render | KS1, DS2 v17 |
| CR29·C4(b) | one read per open | open S with `illustrationsList(S)` pending | exactly one `illustrationsList(S)` call (the open and the strip share it) | DS1 |
| CR29·C4(c) | the newest read wins | S open; `illustrations_changed {S}` → a second `illustrationsList(S)`; the second answers (two cards), then the first (one card) | two cards shown, and still two after the first answers | DS1 ("an older answer never replaces a newer one"), QC4 |
| CR29·C5(a) | shown at once, in the client | S open with photo P unreviewed; a probe beside the workspace reads `useShown('session:S')`; press the Condition key on P with `classifyPhoto` pending | the probe's view has P in Condition (and the tile moved) before `classifyPhoto` answers | QC5, rule 7 ("an action's shown result is written into the same kept answers") |
| CR29·C5(b) | a refusal rolls back only it | three classifies (P1→Condition, P2→Condition, P3→Main) with the second's `classifyPhoto` rejecting (refused) | the probe shows P1 in Condition and P3 in Main, P2 where it was; one `toast.error` | QC5, IA5 (b) |
| CR29·C5(c) | nothing pending | S open, no action made | the probe's view is the object `windowClient().getQueryData(qk.sessionView(S))` holds | QC5 (with nothing pending, shown = stored) |

### Delegated choices
How a key written only by the bridge is read (`initialData` / `enabled: false`) · whether `fetchQuery` or
`ensureQueryData` backs each part's `RevisionedRead` (the rows decide the outcome) · the probe's shape (test-only).

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/workspace src/features/sessions src/features/shell` ·
`npm run typecheck`

## Unit 2 — The Sessions page

**Unit id:** `CR29·U2` · **Rows:** CR29·C6–C9 · **Changes app files:** yes

### Goal
§5 **KS2–KS4**, QC3, QC6: the Sessions page reads `sessionsPage` through the client keyed by question and page and shows
the kept answer at once, reading again in the background (`refetchOnMount: 'always'` for this key); its research pills,
conversation badges, label markers and covers come from their keys; the bridge entries keep the last shown page and its
side answers current while away (one subscription per window); the covers of an answer are loaded ahead; hovering a row
reads that session's view, template view and drawings ahead.

### Read first
§5 KS2–KS4, QC3, QC6 · `features/sessions/{SessionsPage.tsx, usePictures.ts, ResearchPill.tsx (useResearchOverview),
SessionRow.tsx, HoverPreview.tsx}`, `features/conversations/{SessionBadge.tsx, useConversations.ts
(useConversationsChanged)}`, `features/labels/useSessionLabels.ts` · `services/{sessions.ts, events.ts, screens.ts}` ·
tests `features/sessions/__tests__/{p07_shell_sessions_ui, h2_list_pages_and_pictures, c2_session_badges,
cr26_batch_actions}.test.tsx`.

### Files
New: `features/sessions/__tests__/cr29_sessions_kept.test.tsx`, `lib/query/prefetch.ts`. Edited:
`features/sessions/{SessionsPage.tsx, usePictures.ts, ResearchPill.tsx, SessionRow.tsx}`,
`features/conversations/SessionBadge.tsx`, `features/labels/useSessionLabels.ts`, `lib/query/{keys.ts, bridge.ts}`.

### Core mechanisms (the only functions with unit tests)
None (the rows are at the page).

### Ordered tasks
1. The page (KS4): `sessionsPage` through `useWindowQuery({ queryKey: qk.sessionsPage(filter, query, range, onlyIds,
   page), refetchOnMount: 'always', placeholderData: none })`; the loading state only when nothing is kept for the key;
   the starting question unchanged (Open, no search, any time, not "To review", page 1); MC-H2.1's clamp unchanged; each
   answer writes its rows to `qk.sessionRow(id)`; `screen.shown` `from=kept` when the first rows came from the client.
   The page's own `onSessionsChanged` effect goes (the bridge follows).
2. Side answers (KS4): `useResearchOverview(null)` on `qk.researchOverview(null)`; `useSessionBadges` on
   `qk.conversationBadges()`; `useSessionLabels` on `qk.labelsStatus(ids)` (MC-L3.7's `refresh` rule kept: refresh when
   the ids differ from the last refreshing call of this window, or `refreshOnOpen`); `usePictures`'s covers on
   `qk.covers()` (a map written by the bridge). Their own listeners go.
3. Bridge entries (QC3 rows for these keys): the last shown `sessionsPage` key, `researchOverview(null)` on
   `onSessionsChanged` through one `revisionedLoad` per key (one read in flight, one after); badges on
   `conversations_changed`; the last shown page's labels on `labels_changed` without `refresh`; covers on
   `picture_ready` kind `cover`; other `sessionsPage` keys marked stale (`refetchType: 'none'`).
4. Covers ahead (KS4): `prefetch.ts` `preloadCovers(rows)` on each `sessionsPage` answer (shown or background): each
   cover URL not yet loaded this run gets `new Image().src` once.
5. A row read ahead (QC6): `SessionRow`'s `onMouseEnter` / `onFocus` → `prefetchSession(id)`: the session view, the
   template view and the drawings of that session are fetched into their keys unless kept and `revisionOf(id)` is not
   higher than the kept view's `rev` (CR28's kept set answers them on the Mac).
6. Tests; guide 04 a row "change messages ↔ query keys" (the bridge's table).

### Criteria (4 criteria, 15 rows)
Boundary: `SessionsPage` (inside the App's shell where a row needs navigation) with Vitest and Testing Library,
`@/services/*` mocked as `p07_shell_sessions_ui.test.tsx` and `h2_list_pages_and_pictures.test.tsx` mock them,
`@/services/screens` mocked, `listen` faked so a test can emit `session_rev`, `research_changed`, `picture_ready`,
`labels_changed`, `conversations_changed`; "leave" = navigating to a session and back (or unmounting the page). Rows A, B
on page 1 of Open; `globalThis.Image` replaced by a recording stub in C9. Hover: Testing Library's `fireEvent.mouseEnter`
on the row (it dispatches `mouseover`, which React's `onMouseEnter` listens to).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR29·C6(a) | first visit | mount with `sessionsPage` pending; then it answers A, B | today's loading state and no rows; then rows A, B; `screenShown('sessions', null, <number>, 'read')` once | KS2 ("a screen seen for the first time … shows what it has as soon as it has it") |
| CR29·C6(b) | going back | after (a): leave; mount again with `sessionsPage` pending | rows A, B at the first render, no loading state; `screenShown('sessions', null, <number>, 'kept')` once; exactly one `sessionsPage` call started by this mount, with the same question and page | KS2, rule 7 ("going back to a screen shows that answer at once … brought up to date in the background") |
| CR29·C6(c) | only what changed moves | after (b): the pending call answers A, B′ (B's title changed), C | B shows its new title, C appears, A's row element is the same node; with an answer equal to the kept one, no loading state at any time | KS2 ("only what changed moves") |
| CR29·C6(d) | per question and page | Open page 1, then page 2 (answered), then filter Published (answered), then Open again with every call pending | Open page 1's kept rows at the first render after the switch; then page 2 → page 2's kept rows; Published → its kept rows, each before its pending answer | KS4, rule 7 ("per search, filter and page") |
| CR29·C7(a) | the side answers | first visit with a research pill on A (`researchOverview`), a conversation badge on B, a label marker on A, a cover for B from `picture_ready`; leave; mount with all four services pending | all four shown at the first render | KS4 |
| CR29·C7(b) | one row, everywhere | after a first visit: `windowClient().getQueryData(qk.sessionRow(A))` | A's row as the page answered it | KS1, QC2 (the rows the header reads) |
| CR29·C8(a) | current while away | after a first visit, leave; emit `session_rev {session_id: A, rev: 9}`; `sessionsPage` answers A′ (title changed), B | one `sessionsPage` call with the last shown question and page and one `researchOverview(null)` while the page is not mounted; mounting again shows A′ at the first render | KS3, rule 7 ("a screen not on view is current when it comes back") |
| CR29·C8(b) | a burst away | page not mounted; five `session_rev` signals while the first background `sessionsPage` call is pending; then it answers | two `sessionsPage` calls in all | KS3, IA8 (one read in flight, one after) |
| CR29·C8(c) | listened to once | mount and leave the page three times; then emit one `session_rev {A, 12}` | exactly one `sessionsPage` call after the signal (not one per past mount) | QC3 ("listened to once for the whole window") |
| CR29·C8(d) | badges and labels away | page not mounted; emit `conversations_changed`, then `labels_changed {product_ids: [A's product], access: false}` | one `conversationsSessionBadges()` call; one `labelsStatus({session_ids: [A, B], refresh: false})` call | KS3, MC-L3.7 (no Pricing call while away) |
| CR29·C8(e) | a cover away | page not mounted; emit `picture_ready {kind: 'cover', session_id: A, path: '/c/a.jpg'}`; mount | A's cover shows `/c/a.jpg` at the first render | KS3, H2 MC-H1.3 |
| CR29·C9(a) | covers ahead | a page answer whose rows A, B carry covers (A's already loaded this run) | `Image.src` set once, for B's cover URL | KS4, E14 ("the list's cover pictures are loaded ahead") |
| CR29·C9(b) | a hovered row read ahead | rows A, B shown; hover B (nothing kept for B) | one `getSessionView(B)`, one `getTemplateView(B)`, one `illustrationsList(B)`; then opening B with every service pending shows B's tiles at the first render and starts no `getSessionView(B)` | QC6, rule 7 bullet "prefetched where a next screen is likely" |
| CR29·C9(c) | nothing twice | after (b), hover B again (no revision signalled for B) | no further call for B | QC6, IA8 |
| CR29·C9(d) | a newer revision | after (b): emit `session_rev {B, 20}` (kept B at rev 10); hover B | one more `getSessionView(B)` and one more `getTemplateView(B)` | QC6, QC4 |

### Delegated choices
How the "last shown" `sessionsPage` key is recorded for the bridge (a module variable of `bridge.ts` set by the page) ·
the labels' "last refreshing call" memory (a module variable beside the bridge).

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/sessions src/features/conversations src/features/labels
src/features/workspace` · `npm run typecheck`

## Unit 3 — Details and its AI review

**Unit id:** `CR29·U3` · **Rows:** CR29·C10–C12 · **Changes app files:** yes

### Goal
§5 **KS5**, QC3, QC5: Details shows the kept form (values, suggestions, the AI review step and its count), research
status, writer state and item types at once, then reads the form, research and writer state again; a first open shows
the dialog with "Loading the form…" where the fields go; the bridge keeps a closed Details current on `research_changed`
and the session's revision; the AI review lane publishes its shown form into the client; a decision's or save's answer
becomes the kept form; nothing kept is the input of a write.

### Read first
§5 KS5, QC3, QC5, §6 (v17) · `features/form/{FormDialog.tsx, useFormState.ts, useReviewDecisions.ts, WriterBlock.tsx
(useWriterStatus), ItemTypePicker.tsx (useItemTypes), AiReviewTab.tsx}` · tests `features/form/__tests__/{p11_form_ui,
a11_ai_review_tab, cr22_review_lane, w3_writer_panel, item_type_list}.test.tsx`.

### Files
New: `features/form/__tests__/cr29_details_kept.test.tsx`. Edited: `features/form/{FormDialog.tsx, useFormState.ts,
useReviewDecisions.ts, WriterBlock.tsx, ItemTypePicker.tsx}`, `lib/query/{keys.ts, bridge.ts}`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. `useFormState` on `qk.form(item)` (with `meta: { session }`; `refetchOnMount: 'always'`): the kept form is the stored
   part the lane folds over (IA2); every stored answer (a read, `reload`, a decision's answer row) is written through
   `setQueryData`; the latest read still wins (P67). Drafts and the 300 ms writes unchanged.
2. `useResearchStatus` on `qk.researchStatus(s)` (`refetchOnMount: 'always'`), `useWriterStatus` on `qk.writerStatus(s)`
   (`refetchOnMount: 'always'`), `useItemTypes(active)` on `qk.itemTypes(active)`; their own listeners go.
3. The first open's placeholder (KS5, §6 v17) in place of the fields; the title, item type and steps render.
4. Bridge entries (QC3): `research_changed {s}` → refetch the kept `form` keys whose `meta.session` is s,
   `researchStatus(s)`, `writerStatus(s)`; the session's revision signal → the same keys; one `revisionedLoad` per key.
5. The form lane (QC5): `useReviewDecisions` publishes `predictForm(form, decisions)` for `form:<item>`; the field values
   and the AI review step read it.
6. Details' `screen.shown` (CR28 ML4) `from=kept` when its first fields came from the kept form.
7. Tests; guide 05 §How to make an action instant: "reads go through the window's client (`useWindowQuery`, a key of
   `lib/query/keys.ts`); actions through the instant layer, which publishes the shown result into the client".

### Criteria (3 criteria, 9 rows)
Boundary: `FormDialog` (inside `WorkspacePage` where a row needs the close/open cycle) with Vitest, services mocked as
`p11_form_ui.test.tsx` and `a11_ai_review_tab.test.tsx` mock them, `@/services/screens` mocked, `listen` faked; item I of
session S, local (not linked); its form F has Width = 80 (`manual`) and Designer = "Wegner" (`ai`, `suggested`,
confidence high).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR29·C10(a) | Details at once | open Details for I (`getForm` answers F), close; open again with `getForm`, `researchStatus` and the writer status pending | at the first render: Width shows 80, the AI review step shows "1" waiting and Designer's suggestion "Wegner"; `screenShown('details', I, <number>, 'kept')` once; one `getForm(I)` call started by this open | KS5, rule 7 ("Details opens at once with the item's last known form, values and suggestions") |
| CR29·C10(b) | brought up to date | after (a): `getForm` answers F′ (Designer accepted elsewhere: `ai`, `accepted`) | Designer shows "Wegner" accepted and the AI review count is 0 | KS2, KS5 |
| CR29·C10(c) | a first open | open Details for I with `getForm` pending (nothing kept) | the dialog shows the item's title, the item type and the steps, and "Loading the form…" where the fields go; no field input; `screenShown` not yet sent; after `getForm` answers, the fields and `screenShown('details', I, <number>, 'read')` | KS5 ("anything still loading shows in place, never as an empty dialog") |
| CR29·C10(d) | research, writer, types | open, close as in (a) with `researchStatus` answering a finished run, the writer status "texts written" and `listItemTypes` two types; open again with the three pending | the research and writer blocks and the item-type choices render at the first render as when last closed | KS5 |
| CR29·C11(a) | current while closed | after a first open and close: emit `research_changed {session_id: S}`; `getForm` answers F with a new suggestion Maker = "Fritz Hansen" | one `getForm(I)` and one `researchStatus(S)` call while Details is closed; opening again shows Maker's suggestion at the first render | KS3 |
| CR29·C11(b) | the session's revision | Details closed after a first open; emit `session_rev {S, 30}` twice while the first `getForm(I)` is pending | two `getForm(I)` calls in all | KS3, IA8 |
| CR29·C12(a) | never written from | open from the kept F; accept Designer (the AI review's Accept) | `acceptSuggestion` (`services/attributes.ts`, command `attribute_ai_accept`) receives I and Designer's key, on the lane `form:<I>`; after its answer, a reopen shows Designer accepted at the first render | KS5, IA5 (a) ("a kept answer is never used to write") |
| CR29·C12(b) | the decision in the client | open Details for I; a probe reads `useShown('form:I')`; Accept Designer with `acceptSuggestion` pending | the probe's form shows Designer accepted before the answer | QC5 |
| CR29·C12(c) | a refused decision | as (b), `acceptSuggestion` rejects (refused) | the probe's form shows Designer `suggested` again; the IR3 toast once | QC5, IA5 (b), IR3 |

### Delegated choices
Where the placeholder sits (the fields column; the existing spacing tokens) · whether `itemTypes` is one key per
`active` flag or one key filtered.

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/form src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. A git `index.lock` refusal inside the sandbox is environmental.
`npm run build` must not bundle `@tanstack/react-query-devtools` (it is not a dependency).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: `lib/query/` — the window's one TanStack Query client (one per
  webview, `windowClient()`), its settings (QC1), its keys (`keys.ts`), the revision rule (`revisions.ts`), the event
  bridge (`bridge.ts`), the shown keys (`shown.ts`); CR22's views and IC4's drawings kept there; no bound of eight.
- `docs/guide/04_change_impact.md`: a row "change messages (`session_rev`, `research_changed`, `publish_progress`,
  `picture_ready`, `labels_changed`, `conversations_changed`, `illustrations_changed`) ↔ query keys (`lib/query/
  bridge.ts`): a screen that shows a new kind of data needs its key and its bridge entry, or it comes back stale".
- `docs/guide/05_working.md` §How to make an action instant: reads through `useWindowQuery` and a key; actions through
  the instant layer, whose shown result is published into the client (`publishShown`).

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/lib src/features/sessions src/features/form
src/features/workspace src/features/conversations src/features/labels src/features/shell` · typecheck. The implementer's
full-suite stamp stands. Only B1–B4 block. Also check, by reading: no write (save, decision, publish, batch action) takes
a kept answer as its input (KS5); the bridge subscribes once per window, never per mount; no query of a revisioned key
can lower the kept `rev` (QC4); `package.json` has no devtools.

## Manual try-out (the narrative is built from this)
On the work Mac.
1. Open the Sessions page, open a session, go back: the list is there at once, with its pictures, pills and badges.
   Change the filter, go to page 2, go back to Open: each shows at once.
2. Leave the Sessions page while the phone or research changes a session; come back: the change is already there.
3. Rest the pointer on a session row for a moment, then open it: its photos show at once.
4. In a session press **D**: Details opens at once with the values and AI suggestions; close and press D again: at once.
5. Open ten or more sessions one after the other, then go back to the first: its photos and drawings show at once.
6. Turn the Mac's Wi-Fi off: the window keeps reading and showing as before.
7. In the day's log, `screen.shown screen=sessions … from=kept` and `screen=details … from=kept` on the returns.

## Review log

### 2026-12-08 — implement r1 (Claude Opus, as the implementer)
**Built.** U1 (`4df3015a`): `@tanstack/react-query` 5.108.7 (no devtools); `lib/query/` — `windowClient()` (one per
webview, QC1 settings, search keys collected after 10 min, mounted at creation), `qk` keys, `keepNewer`/`revisioned`
(QC4), `publishShown`/`useShown` (QC5), `useWindowQuery`; the workspace's session and template views, the drawings and
the session rows moved from `rememberView`/`rememberRows`/the drawings map into the client (the bound of eight gone);
`forgetViews()` resets the client and the bridge. U2 (`f9a8d6e9`): the Sessions page and its side answers (covers,
search pictures, research pills, badges, labels) read by key; `lib/query/bridge.ts` (once per window) routes
`session_rev`, `conversations_changed`, `labels_changed`, `picture_ready`, `illustrations_changed` to the keys;
`prefetchSession` on a row's hover/focus, `preloadCovers` per answer. U3 (`8faf12e7`): Details' form, research status,
writer status and item types read by key; `research_changed` and a session revision bring the closed form up to date;
a decision's answer lays itself over the kept form, the shown form is published as `form:<item>`; a first open shows
title, type, the steps and "Loading the form…" without fields.
**Assumptions.** `keepNewer` accepts `null`; a `searchPictures` key added to the registry; search keys' `gcTime` set by
wrapping `defaultQueryOptions`; the drawings entry marks stale then re-reads only while observed (DS1, newest read
wins); side answers are not re-read at mount, item types are; counts and the Unassigned card keep the last answer while
a new question loads; MC-H2.3 — the asked page goes back to 1 when the question changes; a clamped answer is kept under
its page's key; labels `refresh = access && observed`; form/research/writer followers offer no revision (the form has
none, IA4); `PendingSteps` is a list, not tabs (tabs were clicked by existing tests); WriterBlock's refresh parameter
dropped; the hover read-ahead also preloads the pictures.
**Deviations.** `WorkspacePage.tsx` and `SessionsPage.tsx` edited in U1 (outside its file list: they read the removed
`rememberedView`/`rememberRows`); `ResearchPill`'s per-session header follower kept (CR30's scope). Re-derived tests:
`a19_review_queue` (KS4), `h2_list_pages_and_pictures` c9c/c9d/c9f (C6, KS1), `a11_ai_review_tab` a19 (C10(a), KS5),
`p18_pending_state` C2(b) (C6, QC1: the client tells the page on its next tick).

### 2026-12-09 — review r1 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `4df3015a`, `f9a8d6e9`, `8faf12e7`, close `5c25cce6` exist. `git diff --stat
4df3015a^ 5c25cce6` = the handoff's declared files (42 paths, incl. the declared U1 deviation `WorkspacePage.tsx`,
`SessionsPage.tsx`); no extra or missing path.
**Checks (Review mode).** `npx vitest run src/lib src/features/sessions src/features/form src/features/workspace
src/features/conversations src/features/labels src/features/shell` on clean `6ea72c14`: 795/796. The red is
`p66_approve_on_arrival_ui` C3(a) (pre-existing, untouched by CR29): run at 00:00:03 CET, it expects sessions made
`now − 2 min` under "Today"; the same file is 6/6 under `TZ=Asia/Tokyo` on the same tree. Not B4 (backlog note).
`npm run typecheck` clean. Implementer's full-suite stamp stands.
**Verified correct.** QC1 settings exactly as the contract (offline, focus, no retry, `gcTime` ∞, search keys
`SEARCH_GC_MS` via `defaultQueryOptions`), one client per webview, provider in both `main.tsx` branches, no devtools in
`package.json`/lock. QC4: every write to `sessionView`/`templateView` goes through `keepNewer` (workspace reads and
prefetch via `revisioned`; `storeComposition`, `patchPhoto` via `keepNewer`); no other writer of those keys. QC3: one
subscription set per window behind a module flag (`ensureWindowBridge`), none per mount; C8(c) proves it. KS2/KS1: the
workspace reads the kept parts first and re-reads iff `revisionOf` is higher (CR22's rule unchanged); the bound of eight
is gone (C3(a), C4(a)). KS4: per question and page keys holding the `range` token, `refetchOnMount: 'always'`, rows to
`sessionRow`, covers ahead. KS5 (by reading): no save, decision, publish or batch action takes a kept answer as input —
decisions send item id + key (C12(a)), field writes send the user's drafts, accept-all keys come from the shown fold as
before; a decision's answer row is laid over the kept form (`storeAnswer`). QC5: `publishShown` for `session:<id>` and
`form:<item>` (C5, C12). All 41 rows: each test observes the row's outcome at its boundary and would fail on the wrong
one. Re-derived tests (`a19_review_queue`, `h2` c9c/c9d/c9f, `a11` a19, `p18` C2(b)) only wait a tick or count the call
the new rule removes; none weakened. Assumptions 1–15: none contradicts the intention.
**Findings.** None blocking.
**Notes** (`backlog_corrections/CR29_screens_kept_in_the_window.md`): midnight-sensitive p66 test; covers map outlives
the page and overrides a later row cover; two outcome-equivalent mechanism departures (drawings in-flight map, QC3
drawings entry); C10(d) research button sub-check weak; header reads `sessionRow` once (unchanged); U1 file list missed
two importers of removed exports (plan lesson).
