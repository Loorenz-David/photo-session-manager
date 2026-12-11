---
phase: CR31_phone_reads_one_client
title: The phone reads one client — the phone's page keeps its answers in its own TanStack Query client (its session view under the revision rule, the Sessions screen per page, its searches per text), shows a kept answer at once and reads again in the background, keeps reading when the phone reports offline, starts over after a reconnect to a relaunched Mac, writes its actions' shown result into the client, never keeps a new item's SKU, and a suite check refuses a phone screen that reads around the client
difficulty: medium
projection: no
depends_on: [CR30_window_reads_one_client]
blocked_on: none
---
# CR31 — The phone reads one client (changelog E14, third amendment; book 11 rule 7 "All of the window's data, one understanding": "The phone's page does the same with its own client")

**Tracker:** APPROVED (2026-12-09, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 12 declared paths (2ee630ce^..5d672cf8); `npx vitest run src/phone src/lib` 50 files / 490 tests and typecheck green on 778455be; all 15 rows observed at `PhoneApp` / the Sessions screen / the guard and able to fail; H1–H8 hold; 4 notes (3 code, 1 process) in `backlog_corrections/CR31_phone_reads_one_client.md`; handoff `handoffs/reviewer/handoff_CR31_phone_reads_one_client_review_r1.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_corrections.md` §5 **QC9** (with QC1, QC4, QC5, QC8 applied to the phone): (U1) the phone's own client
(`apps/desktop/src/phone/query.ts`), its session view kept under the revision rule and reset when the socket opens, its
shown session (the pending fold) written into the client; (U2) the Sessions screen and its searches kept, the new
item's SKU never kept, and the phone's read guard.
**Not here:** the Mac's side (CR28 made `/sessions` and the session open answer from the kept views; CR31 only reads
them); the phone's wire, routes and screens' looks (unchanged); the live picture, the socket's camera messages and the
capture lane (SF6: a stream and actions, not kept answers).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR31·C<n>(<row>)`. Tests are named after their row (`cr31_c1a_<slug>`).
- **Open details:** book `11` rule 7 (last bullet), `10J` LV-D23 (4) and LV-D26 (the phone's sync and Sessions screen),
  `master_plan_corrections.md` §5 QC9, SY3 (as moved into `RevisionedRead`), PL, IA; then the smallest option. Record
  each under **Assumptions**.
- §3's Perimeter rule applies. The phone's existing suites (`src/phone/__tests__/`) stay green unchanged except a test
  that expected the Sessions screen empty at a second open (re-derived to the kept page; named in the handoff).
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR31_phone_reads_one_client.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** a real phone, the network, the camera. The phone's tests use `__tests__/helpers.ts` (fake
  socket, timers, `fetch`).
- **A fresh client per test:** the phone's `__tests__/helpers.ts` (or the shared `src/test/setup.ts`) resets the phone's
  client after each test (`resetPhoneClient()`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The phone's client; its session view under the revision rule; reset at a socket open; the shown session in the client; offline (QC9, QC1, QC4, QC5) | 4 | 8 | yes (phone; vitest) |
| U2 | The Sessions screen and searches kept; a new item never kept; the phone's read guard (QC9, QC8) | 3 | 7 | yes (phone, the guard; vitest) |
| **Total** | | **7** | **15** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **QC (QC1, QC4, QC5, QC8, QC9)**, IA2, IA5, IA8, SY3 (rule 5: a socket open starts
  over), PL, KV (the Mac answers the phone from its kept views), §4.26, §8 (v17).
- Book `11` rule 7; `10J` LV-D26.
- `apps/desktop/src/phone/{main.tsx, PhoneApp.tsx (SessionSync :145–160, the send queue, `sync.opened()` :502), api.ts
  (reads :192–296), sync.ts, state.ts (`reduce`, the fold), components/SessionsScreen.tsx (:90–200)}` · tests
  `phone/__tests__/{cr12_sync, cr13_instant, cr23_sessions_screen, cr24_start_session}.test.tsx`, `helpers.ts`.
- The CR29 and CR30 plans' Review logs (what the Mac window learned).

## What planning found (verified in code on this branch, 2026-12-08)
- **The phone's session view** is read by `SessionSync` (`RevisionedRead<PhoneSession>`, `sync.ts`) with
  `read: () => session(token)` (`PhoneApp.tsx` :155) and applied to the reducer (`dispatch({type: 'view', …})`); the
  socket's `session {session_id, rev}` messages are its change channel; a socket open calls `sync.opened()` (SY3 rule 5:
  `shown = null`, one read — a relaunched Mac counts its revisions from its own start, possibly lower).
- **Its other reads** (`api.ts`): `hello` (the handshake: `boot`, read at each open), `session`, `sessionsPage`,
  `searchSessions`, `searchItems`, `searchShop` (Shopify through the Mac), `newItem` (`GET /items/new`: a new item's SKU),
  `sessionFields` (exported, not called by a screen today). The Sessions screen (`components/SessionsScreen.tsx`) reads
  page 1 at each open (:96) and a search per typed text with an `AbortSignal` (:154–175).
- **The page has no React provider** (`phone/main.tsx`): `<StrictMode><PhoneApp/></StrictMode>`.
- **The phone runs in Safari over the Mac's Wi-Fi**, often without internet; TanStack Query's default `networkMode`
  (`online`) would pause reads while the browser reports offline.

## Unit 1 — The phone's client and its session view

**Unit id:** `CR31·U1` · **Rows:** CR31·C1–C4 · **Changes app files:** yes

### Goal
QC9 (a)–(d): `phone/query.ts` — `createPhoneClient()` with QC1's settings, the holder `phoneClient()` /
`resetPhoneClient()`, `usePhoneQuery`, the phone's keys (`pk.*`, §4.26); `SessionSync` reads through
`phoneClient().fetchQuery` with QC4's `revisioned` (the phone's key `pk.session()`); `sync.opened()` also clears the
kept view's revision so a relaunched Mac's lower revisions are taken; the reducer's shown session (the pending fold) is
published into `pk.shown()` and the screens read it from there.

### Files
New: `apps/desktop/src/phone/query.ts`, `phone/__tests__/cr31_phone_client.test.tsx`. Edited: `phone/{main.tsx,
PhoneApp.tsx, sync.ts}`, `phone/__tests__/helpers.ts` (the reset).

### Core mechanisms
None (the rows are at `PhoneApp`).

### Ordered tasks
1. `phone/query.ts` (QC9): the client with QC1's defaults (`networkMode: 'always'`, `retry: false`, no refetch on focus
   or reconnect, `staleTime: Infinity`, `gcTime: Infinity` except search keys `SEARCH_GC_MS`); `main.tsx` wraps
   `PhoneApp` in `QueryClientProvider client={phoneClient()}`; hooks pass `phoneClient()` explicitly.
2. `SessionSync`'s read through `pk.session()` (`revisioned`, QC4); its `opened()` (SY3 rule 5) also forgets the kept
   revision (`phoneClient().removeQueries({ queryKey: pk.session() })` before its read).
3. The shown session (QC5): the reducer's fold published to `pk.shown()` at each change; `Stage`, `Dock` and the
   template layer read it through `PhoneApp` as today (one value, from the client).
4. Tests.

### Criteria (4 criteria, 8 rows)
Boundary: `PhoneApp` with `__tests__/helpers.ts` (fake socket and `fetch`), as `cr12_sync.test.tsx` and
`cr13_instant.test.tsx` drive it.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR31·C1(a) | kept by revision | the phone shows S at rev 10; a `session {S, 11}` message; `GET /session` answers rev 11 with a new photo | one `GET /session`; the new photo shown; `pk.session()` holds rev 11 | QC9 (a), SY3 |
| CR31·C1(b) | older never replaces newer | rev 11 shown; a read started earlier answers rev 10 last | the rev-11 view stays shown and kept | QC4, SY3 rule 1 |
| CR31·C2(a) | a relaunched Mac | rev 50 shown; the socket closes and opens (`hello` with another `boot`); `GET /session` answers rev 3 with another photo | the rev-3 view is shown and kept | QC9 (b), SY3 rule 5 |
| CR31·C2(b) | the same Mac | rev 50 shown; the socket closes and opens (same `boot`); `GET /session` answers rev 50 | one `GET /session`; the view unchanged | SY3 rule 5 |
| CR31·C3(a) | the shown result in the client | S shown; classify photo P to Condition with its request pending | `phoneClient().getQueryData(pk.shown())` has P in Condition before the answer, and the screen shows it | QC9 (c), QC5, rule 7 ("the phone's page does the same") |
| CR31·C3(b) | a refusal rolls back only it | two actions (P1 → Condition, P2 → Condition), the first refused | `pk.shown()` has P2 in Condition and P1 where it was; the notice once | QC5, PL5 (b) |
| CR31·C4(a) | offline | `window.dispatchEvent(new Event('offline'))`; a `session {S, 12}` message | one `GET /session` | QC9 (d), QC1 (`networkMode: 'always'`) |
| CR31·C4(b) | a page load forgets | a page reload (`resetPhoneClient()` and a new `PhoneApp`) | the first `GET /session` is read as today (the loading state of today until it answers) | QC9 (memory only) |

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 2 — The Sessions screen, searches, a new item, the guard

**Unit id:** `CR31·U2` · **Rows:** CR31·C5–C7 · **Changes app files:** yes

### Goal
QC9 (e)–(g): the Sessions screen reads `pk.sessionsPage(n)` (shown at once, read again at each open,
`refetchOnMount: 'always'`); a search per text `pk.search(kind, q)` (`kind` = `sessions` | `items`; kept
`SEARCH_GC_MS`; the `AbortSignal` passed through TanStack's `signal`); `searchShop`, `newItem` and `hello` are never kept
(ON_DEMAND); the phone's read guard: no file of `phone/` outside `phone/query.ts` imports a phone READ (`session`,
`sessionsPage`, `searchSessions`, `searchItems`, `sessionFields`) from `./api` / `../api` (the query functions of
`pk.*`, including `SessionSync`'s read of `pk.session()`, live in `phone/query.ts`).

### Files
New: `phone/__tests__/cr31_sessions_kept.test.tsx`. Edited: `phone/components/SessionsScreen.tsx`, `phone/query.ts`,
`lib/query/readGuard.ts` and `lib/query/__tests__/cr30_read_guard.test.ts` (the phone's READ list and scope).

### Core mechanisms
The phone's read list in `readGuard.ts` — C7.

### Ordered tasks
1. The Sessions screen on `pk.sessionsPage(n)` and `pk.search(kind, q)`; the shop search and `newItem` called as today.
2. The guard (QC8 extended): the phone's classes (READ: `session`, `sessionsPage`, `searchSessions`, `searchItems`,
   `sessionFields`; ON_DEMAND: `hello`, `searchShop`, `newItem`; the rest ACTION/HELPER) and the phone's scope.
3. Guide 02 §Frontend structure (the phone's client); 04 (the phone's `session` message ↔ `pk.session()`).

### Criteria (3 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR31·C5(a) | the Sessions screen again | open the Sessions screen (`GET /sessions?page=1` answers A, B), close it, open it again with the read pending | A, B at the first render; one more `GET /sessions?page=1` | QC9 (e), rule 7, LV-D26 |
| CR31·C5(b) | replaced when it differs | after (a) the read answers A′, B | A′ shown | KS2 (the phone's way) |
| CR31·C6(a) | a search kept per text | type "ab" (sessions search answers), clear, type "ab" again with the read pending | the "ab" results at the first render after the debounce | QC9 (f) |
| CR31·C6(b) | a new item never kept | open New item twice (each `GET /items/new` answers another SKU) | two `GET /items/new` calls; the second shows the second SKU | QC9 (g) (a kept SKU would give two items one SKU) |
| CR31·C7(a) | the phone as built | every `.ts`/`.tsx` under `apps/desktop/src/phone` | no reads around the client | QC8, QC9 |
| CR31·C7(b) | a planted phone read | plus `phone/components/X.tsx` = `import { sessionsPage } from '../api';` | one finding: `phone/components/X.tsx sessionsPage` | QC8, rule 15 |
| CR31·C7(c) | the phone's exports classified | every export of `phone/api.ts` | each in exactly one class | QC8 |

### Unit test commands
`cd apps/desktop && npx vitest run src/phone src/lib` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: `phone/query.ts`, the phone's own client and keys; it cannot
  share the Mac window's memory; the Mac keeps both in step (KV).
- `docs/guide/04_change_impact.md`: the phone's `session` message ↔ `pk.session()`; a socket open ↔ the kept revision
  forgotten.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/phone src/lib` · typecheck. The implementer's
full-suite stamp stands. Only B1–B4 block. Also check, by reading: `newItem`, `hello` and `searchShop` are not kept; the
capture lane and the live picture are untouched.

## Manual try-out (the narrative is built from this)
On the work Mac and the phone.
1. On the phone open Sessions, open a session, go back to Sessions: the list is there at once.
2. Search "ab", clear it, search "ab" again: the results show at once.
3. Start two New items in a row: each gets its own SKU.
4. Quit and reopen Session Manager on the Mac while the phone stays on a session: the phone shows the session again
   when it reconnects.

## Review log

### 2026-12-09 — implement r1 (implementer, Claude Opus 5.5 in the codex slot)
- **Built.** U1: `phone/query.ts` (`createPhoneClient` with QC1's settings, `phoneClient`/`resetPhoneClient`,
  `usePhoneQuery`, `pk`, `SEARCH_GC_MS`); `SessionSync` reads through `readPhoneSession` (a `fetchQuery` of
  `pk.session()` with `staleTime: 0`, its function keeping through `keepNewerSession`); `SessionSync` is now a subclass
  whose `opened()` calls `forgetPhoneSession()` before rule 5's read; `PhoneApp` publishes the reducer's fold to
  `pk.shown()` at each render that changes it and uses the value read back as `view`; `main.tsx` adds the provider;
  `helpers.ts` resets the client after each test. U2: the Sessions screen reads page 1 through
  `usePhoneQuery(phoneReads.sessionsPage(token, 1))` with `refetchOnMount: 'always'` (SY3's "one more" kept for the
  `session` stamp), "Show more" pages through `fetchQuery` of `pk.sessionsPage(n)`, the sessions and items searches
  through `pk.search(kind, q)` after the 75 ms debounce; the shop search and `newItem` as before. `readGuard.ts`:
  `PHONE_CLASSES`, `PHONE_ALLOW` (empty), `classifyPhone`, `phoneReadsAround`, `phoneWatched`. Guide 02 and 04.
- **Assumptions.** (1) A search key is read again whenever its text is searched again (`staleTime: 0` on the search
  hooks): the kept answer shows at once while the read is out (row C6(a) "with the read pending"). (2) A read cancelled
  because a socket open forgot the kept view writes nothing and answers what the replacing read answers (no extra
  read). (3) Pages after the first ("Show more") are fetched into their keys but appended in the screen's own state;
  they are dropped when page 1's answer changes. (4) `phoneReads.fields` exists for `pk.fields(s)`, unused by a screen
  (as `sessionFields` was). (5) The shown session is written to the client during `PhoneApp`'s render (idempotent; no
  observer of `pk.shown()` exists, so no React update in render) rather than in an effect, so no screen lags one
  render behind the reducer.
- **Deviations.** None from the plan. No existing phone test needed re-deriving (the Sessions screen test that the plan
  expected might need it still passes unchanged). The full Rust suite ran twice (a second invocation to list only
  non-ok result lines), both green.


### 2026-12-09 — review r1 (reviewer, opus) — APPROVED_WITH_NOTES
- **Perimeter.** `git diff --stat 2ee630ce^ 5d672cf8` = the 12 paths the handoff declares (U1 6, U2 7, `query.ts` in
  both); the close commit 93fa5a5a holds only this plan file and the implementer handoff. No Rust, wire, route,
  capture-lane or live-picture file.
- **Checks (Review mode, once, tree 778455be clean):** `npx vitest run src/phone src/lib` 50 files / 490 tests green;
  `npm run typecheck` green. The implementer's closing-gate stamp stands.
- **Verified correct.** `createPhoneClient` carries QC1's defaults verbatim, search keys get `SEARCH_GC_MS` through
  `setQueryDefaults(['phone','search'])`; `main.tsx` provider; hooks pass `phoneClient()`. `SessionSync.opened()`
  removes `pk.session()` before rule 5's read; a read in flight at that moment is cancelled (TanStack 5.108.7
  `removeQueries` → `destroy` → silent cancel + abort), its answer is not kept, and `readPhoneSession`'s catch shares the
  replacing read. `pk.shown()` holds the reducer's fold (no structural sharing; same object with nothing pending).
  Sessions screen: page 1 on `pk.sessionsPage(1)` with `refetchOnMount: 'always'`, SY3's one-more on `stamp` kept;
  searches on `pk.search(kind, q)` after the 75 ms debounce with TanStack's `signal` (an abandoned text's request is
  aborted on observer removal). `newItem`, `hello`, `searchShop` are called as before and never kept. Guard:
  `PHONE_CLASSES` covers every export of `phone/api.ts` once; scope `phone/` minus `query.ts` and `__tests__/`; named,
  aliased, namespace and `import()` forms are found (planted sources). Each row's test reads the outcome at its
  boundary and fails on the wrong outcome: C2(a) keeps rev 50 without the forget; C3 reads the client's `pk.shown()`;
  C4(a) pauses under TanStack's default `online` mode (jsdom `offline` event → `onlineManager`); C6(b) shows the first
  SKU if `newItem` were kept.
- **Assumptions.** None contradicts the book or §5 QC9; all six go to the narrative.
- **Notes** (backlog file): `keepNewerSession` never decides in a reachable case (C1(b) is held by the cancellation);
  `pk.shown()` written during render is safe only while nothing observes the key; `pk.session()` is not advanced by an
  action's carried view. Process: the closing gate ran the full Rust suite twice (handoff, declared).
- **Lesson for plans.** The review prompt names `docs/implementation/backlog.md`, the plan names
  `backlog_corrections/<phase>.md`; the plan's file was used (as CR30).
