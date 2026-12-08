---
phase: CR29_screens_kept_in_the_window
title: Screens kept in the window — one place in the window keeps the last answer of each screen for the life of the app; going back to the Sessions page (per search, filter and page, with its pills, badges, labels and covers) and opening Details (its form, values, suggestions, AI review, research and writer state) shows that answer at once and brings it up to date in the background; the existing change messages keep the answers current while a screen is not on view; the session views and drawings are no longer limited to the last eight sessions
difficulty: medium
projection: no
depends_on: [CR28_screens_open_at_once]
blocked_on: none
---
# CR29 — Screens kept in the window (changelog E14; book 11 "Instant actions, one standard" rule 7)

**Tracker:** NOT_STARTED

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book 11 rule 7, the window's half (`master_plan_corrections.md` §5 **KS**): (U1) **one place** —
`apps/desktop/src/lib/instant/kept.ts` keeps every screen's last answer for the window's life, and CR22's view cache and
IC4's drawings cache keep theirs there, without the bound of eight; **the Sessions page** shows its kept answer per
question and page at once, reads again in the background, and is kept current while away by the change messages; the
covers of a page are loaded ahead. (U2) **Details** opens at once with the item's last known form, values, suggestions,
AI review, research and writer state; a first open shows the dialog with its fields loading in place; research changes
keep a closed Details current; nothing kept is used to write.
**Not here:** anything in Rust (CR28 made the Mac's reads fast and kept; this milestone only uses them); Settings,
Health and the publish confirmation (`usePageData` stays for them); the phone; a change of what is stored or published.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR29·C<n>(<row>)`. Tests are named after their row (`cr29_c1a_<slug>`).
- **Open details:** read book `11` rule 7 and changelog E14, then `master_plan_corrections.md` §5 **KS**, §4.25, §6 (v16),
  §8 (v16); §5 IA8 and the v16 notes (IA8, DS2); `master_plan_illustrator.md` §5 DS; then the smallest option.
  Record each under **Assumptions**.
- §3's Perimeter rule applies. Expected: a test that asserted the bound of eight (CR22's view cache, IC4's DS2) is
  re-derived to the bound of KS1 (each named in the handoff).
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR29_screens_kept_in_the_window.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** Shopify, Capture One, the camera, the phone, OpenAI, the network.
- Every test calls `forgetViews()` before it (it clears the kept answers too, as a reload of the app does).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The one place; the Sessions page kept per question and page, current while away, covers ahead (KS1–KS4) | 4 | 11 | yes (lib/instant, sessions, conversations badge, labels hook, workspace drawings cache; vitest) |
| U2 | Details and its AI review kept; current while closed; views and drawings beyond eight (KS1, KS5, KS3) | 3 | 7 | yes (form; vitest) |
| **Total** | | **7** | **18** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v16 delta), **§4.25, §5 KS**, §6 (v16), §8 (v16); §5 IA (IA2, IA5, IA8) and the v16
  notes on IA8 and DS2; `master_plan_illustrator.md` §5 DS (DS1–DS3).
- Book `11` "Instant actions, one standard" rules 1–7; changelog **E14**.
- Guide: `02_architecture.md` §Frontend structure, §Events: Rust → UI; `04_change_impact.md` §Backend ↔ frontend
  contract; `05_working.md` §How to make an action instant.

## What planning found (verified in code on this branch, 2026-12-08)
- **`usePageData` keeps nothing between visits** (`apps/desktop/src/lib/pending.ts` :31–61: `data = null`,
  `loading = true` at every mount). The Sessions page reads `sessionsPage(…)` through it (`features/sessions/
  SessionsPage.tsx` :71–74; the question is `[filter, debouncedQuery, range, onlyIds]` and the page, :68–70) and follows
  changes with `revisionedLoad` + `onSessionsChanged` (:88–101) while mounted. Its side reads start empty at every
  mount too: `useResearchOverview(null)` (`ResearchPill.tsx` :133), `usePictures()` (`usePictures.ts`, covers from
  `picture_ready`), `useSessionBadges()` (`conversations/SessionBadge.tsx` :16), `useSessionLabels(…)`
  (`labels/useSessionLabels.ts`). The page starts with filter Open, no search, page 1 (:46–70).
- **Details reads everything again on every open** (`features/form/FormDialog.tsx`): `useFormState(item.id)`
  (`useFormState.ts` :31, `getForm` → `form_get`), `useResearchStatus` (:104–136, `researchStatus`), `useWriterStatus`
  (`WriterBlock.tsx` :15), `useItemTypes(true)` (`ItemTypePicker.tsx` :6); the AI review decisions fold over the stored
  form on the lane `form:<item>` (CR22, `useReviewDecisions`); a linked item's shop read gates the fields (`reading`).
- **The window's memories today:** CR22's view cache (`lib/instant/changes.ts` `rememberView`/`rememberedView`,
  `VIEW_CACHE_SIZE = 8`) and `rememberRows`; IC4's drawings cache (`features/workspace/illustrationsCache.ts`, DS2: eight
  sessions; built before this milestone). `forgetViews()` clears views, rows and revisions.
- **Change messages in the window:** `onSessionsChanged` (any session's `session_rev`, `publish_progress`,
  `research_changed`), `onSessionRevision(id)`, `onResearchChanged(id)`, `onLabelsChanged`, `onPictureReady`,
  `useConversationsChanged` — all exist; nothing new is needed from Rust.

## Unit 1 — The one place and the Sessions page

**Unit id:** `CR29·U1` · **Rows:** CR29·C1–C4 · **Changes app files:** yes

### Goal
§5 **KS1–KS4**: `kept.ts` (`keep`, `kept`, `useKept`, the per-kind bound of 100, the followers); CR22's and IC4's
memories stored there (their APIs unchanged); the Sessions page and its side reads on `useKept`; the followers that keep
the last shown page current while away; covers loaded ahead.

### Read first
§5 KS1–KS4, §4.25 · `apps/desktop/src/lib/instant/{changes.ts, revisioned.ts, index.ts}`, `lib/pending.ts` ·
`features/sessions/{SessionsPage.tsx, usePictures.ts, ResearchPill.tsx (useResearchOverview), SessionRow.tsx}`,
`features/conversations/SessionBadge.tsx`, `features/labels/useSessionLabels.ts`, `features/workspace/
illustrationsCache.ts` · `services/{sessions.ts, events.ts, screens.ts}` · tests `features/sessions/__tests__/
{p07_shell_sessions_ui, h2_list_pages_and_pictures, c2_session_badges, cr26_batch_actions}.test.tsx`,
`lib/instant/__tests__/` (the `RevisionedRead` tests).

### Files
New: `apps/desktop/src/lib/instant/kept.ts`, `lib/instant/__tests__/cr29_kept.test.ts`,
`features/sessions/__tests__/cr29_sessions_kept.test.tsx`. Edited: `lib/instant/{changes.ts, index.ts}`,
`features/sessions/{SessionsPage.tsx, usePictures.ts, ResearchPill.tsx}`, `features/conversations/SessionBadge.tsx`,
`features/labels/useSessionLabels.ts`, `features/workspace/illustrationsCache.ts`.

### Core mechanisms (the only functions with unit tests)
- `kept.ts`: `keep` / `kept` / the bound (KS1) — C1(a)–(b).

### Ordered tasks
1. `kept.ts` (KS1, KS2): the map per kind with its bound, `keep`, `kept`, `useKept`, `forget` (called by
   `forgetViews()`); `rememberView` / `rememberedView` / `rememberRows` / `rememberedRow` and IC4's cache store through
   it (`VIEW_CACHE_SIZE` and DS2's eight replaced by `KEPT_PER_KIND`).
2. The followers (KS3): started by the first `useKept` of their kind and kept for the window's life: the last shown
   `sessions:` key, `overview`, `badges` follow `onSessionsChanged` / `useConversationsChanged`'s source through
   `revisionedLoad` (one read in flight, one after); `covers` follow `onPictureReady`; `labels:` follow `onLabelsChanged`
   (without `refresh`, KS3).
3. The Sessions page (KS4): `sessionsPage` through `useKept` keyed by question and page; its side reads through it; its
   `screen.shown` (CR28 ML4) says `from=kept` when its first rows came from the kept answer. Its starting question is
   today's (Open, no search, page 1).
4. Covers ahead (KS4): each `sessions:` answer preloads its rows' cover URLs not yet preloaded (`new Image().src`).
5. Tests; guide 02 §Frontend structure (`kept.ts`, its kinds and followers), 04 row "change messages ↔ kept answers".

### Criteria (4 criteria, 11 rows)
Boundary: `kept.ts` directly (C1); `SessionsPage` (inside the App's shell where a row needs navigation) with Vitest and
Testing Library, `@/services/*` mocked as `p07_shell_sessions_ui.test.tsx` and `h2_list_pages_and_pictures.test.tsx`
mock them, `@/services/screens` mocked, `@tauri-apps/api/event` `listen` faked so a test can emit `session_rev`,
`research_changed`, `picture_ready`, `labels_changed`; "unmount" = navigating to a session and back (or unmounting the
page). Rows A, B on page 1 of Open; `globalThis.Image` replaced by a recording stub in C4.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR29·C1(a) | `kept.ts` | `keep('form:1', v)`; `kept('form:1')`; `forgetViews()`; `kept('form:1')` | `v`; then `undefined` | KS1, rule 7 ("for the life of the app"; a reload forgets) |
| CR29·C1(b) | the bound | `keep('form:<n>', n)` for n = 1…101 in order, but `keep('form:1', …)` again before n = 101 | `kept('form:2')` is `undefined`; `form:1` and `form:3`…`form:101` are kept | KS1 |
| CR29·C1(c) | beyond eight | `rememberView(n, 'session', view_n, n)` for 20 sessions in turn | `rememberedView(1, 'session')` answers `view_1` | KS1 (IA8 v16: no bound of eight) |
| CR29·C2(a) | first visit | mount with `sessionsPage` pending; then it answers A, B | today's loading state and no rows; then rows A, B; `screenShown('sessions', null, <number>, 'read')` once | KS2 ("a screen seen for the first time … shows what it has as soon as it has it") |
| CR29·C2(b) | going back | after (a): unmount; mount again with `sessionsPage` pending | rows A, B at the first render, no loading state; `screenShown('sessions', null, <number>, 'kept')` once; exactly one `sessionsPage` call started by this mount, with the same question and page | KS2, rule 7 ("going back to a screen shows that answer at once") |
| CR29·C2(c) | only what changed moves | after (b): the pending call answers A, B′ (B's title changed), C | B shows its new title, C appears, A's row element is the same node; with an answer equal to the kept one, no loading state appears at any time | KS2 ("only what changed moves") |
| CR29·C2(d) | per question and page | Open page 1, then page 2 (answered), then filter Published (answered), then Open again with every call pending | Open page 1's kept rows at the first render after the switch; then page 2 → page 2's kept rows; Published → its kept rows, each before its pending answer | KS4, rule 7 ("per search, filter and page") |
| CR29·C2(e) | the side answers | first visit with a research pill on A (`researchOverview`), a conversation badge on B, a label marker on A, a cover for B from `picture_ready`; unmount; mount with all four services pending | all four shown at the first render | KS2, KS4 |
| CR29·C3(a) | current while away | after a first visit, unmount; emit `session_rev {session_id: A, rev: 9}`; `sessionsPage` answers A′ (title changed), B | one `sessionsPage` call with the last shown question and page, one `researchOverview(null)` and one `conversationsSessionBadges()` while the page is not mounted; mounting again shows A′ at the first render | KS3, rule 7 ("a screen not on view is current when it comes back") |
| CR29·C3(b) | a burst away | page not mounted; five `session_rev` signals while the first background `sessionsPage` call is pending; then it answers | two `sessionsPage` calls in all | KS3, IA8 (one read in flight, one after) |
| CR29·C4(a) | covers ahead | a page answer whose rows A, B carry covers (A's already preloaded) | `Image.src` set once, for B's cover URL | KS4, E14 ("the list's cover pictures are loaded ahead") |

### Delegated choices
`useKept`'s equality test (structural, e.g. JSON of the answer) · how a follower learns its key's loader (registered
by the first `useKept` of the kind) · whether `usePageData` is rewritten on `useKept` or left for Settings, Health and
the publish confirmation (their behaviour unchanged either way).

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/sessions src/features/conversations src/features/labels
src/features/workspace` · `npm run typecheck`

## Unit 2 — Details, its AI review, and beyond eight

**Unit id:** `CR29·U2` · **Rows:** CR29·C5–C7 · **Changes app files:** yes

### Goal
§5 **KS5**, KS3: Details shows the kept form (values, suggestions, the AI review step and its count), research status,
writer state and item types at once, then reads them again; a first open shows the dialog with "Loading the form…" in
the fields area; `research_changed` and the session's revision keep a closed Details current; decisions and saves stay
on the stored form (IA). And the session views and drawings beyond the eighth session open at once (KS1).

### Read first
§5 KS1, KS3, KS5, §6 (v16) · `apps/desktop/src/features/form/{FormDialog.tsx, useFormState.ts, WriterBlock.tsx
(useWriterStatus), ItemTypePicker.tsx (useItemTypes)}` and the review decisions hook (`useReviewDecisions`) ·
`features/workspace/{WorkspacePage.tsx, useWorkspaceState.ts, illustrationsCache.ts}` · tests
`features/form/__tests__/{p11_form_ui, a11_ai_review_tab, cr22_review_lane, w3_writer_panel}.test.tsx`,
`features/workspace/__tests__/p08_workspace_ui.test.tsx`.

### Files
New: `features/form/__tests__/cr29_details_kept.test.tsx`, `features/workspace/__tests__/cr29_beyond_eight.test.tsx`.
Edited: `features/form/{FormDialog.tsx, useFormState.ts, WriterBlock.tsx, ItemTypePicker.tsx}`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. `useFormState` on `useKept` (`form:<item>`): the kept form is the stored part the lane folds over (IA2); every
   stored answer (a read, a save's answer, `reload`) replaces it.
2. `useResearchStatus` (`research:<session>`), `useWriterStatus` (`writer:<session>`), `useItemTypes` (`types`) on
   `useKept`.
3. The first open's placeholder (KS5, §6 v16) in place of the fields; the title, item type and steps render.
4. The followers (KS3): `research_changed` of the session and its revision signal re-read the kept `form:`,
   `research:` and `writer:` answers of that session's item while Details is closed.
5. Details' `screen.shown` (CR28 ML4) `from=kept` when its first fields came from the kept form.
6. Tests; guide 05 §How to make an action instant: one line "a screen's read goes through `useKept`".

### Criteria (3 criteria, 7 rows)
Boundary: `FormDialog` (inside `WorkspacePage` where a row needs D or the close/open cycle) with Vitest, services mocked
as `p11_form_ui.test.tsx` and `a11_ai_review_tab.test.tsx` mock them, `@/services/screens` mocked, `listen` faked; item
I of session S, local (not linked); its form F has Width = 80 (`manual`) and Designer = "Wegner" (`ai`, `suggested`,
confidence high).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR29·C5(a) | Details at once | open Details for I (`getForm` answers F), close; open again with `getForm`, `researchStatus` and the writer status pending | at the first render: Width shows 80, the AI review step shows "1" waiting and Designer's suggestion "Wegner"; `screenShown('details', I, <number>, 'kept')` once | KS5, rule 7 ("Details opens at once with the item's last known form, values and suggestions") |
| CR29·C5(b) | brought up to date | after (a): `getForm` answers F′ (Designer accepted elsewhere: `ai`, `accepted`) | Designer shows "Wegner" accepted and the AI review count is 0 | KS2, KS5 |
| CR29·C5(c) | a first open | open Details for I with `getForm` pending (nothing kept) | the dialog shows the item's title, the item type and the steps, and "Loading the form…" where the fields go; no field input; `screenShown` not yet sent; after `getForm` answers, the fields and `screenShown('details', I, <number>, 'read')` | KS5 ("anything still loading shows in place, never as an empty dialog") |
| CR29·C5(d) | research and writer | open, close as in (a) with `researchStatus` answering a finished run and the writer status answering "texts written"; open again with both pending | the research and writer blocks render at the first render as they did when last closed | KS5 |
| CR29·C6(a) | current while closed | after a first open and close: emit `research_changed {session_id: S}`; `getForm` answers F with a new suggestion Maker = "Fritz Hansen" | one `getForm(I)` and one `researchStatus(S)` call while Details is closed; opening again shows Maker's suggestion at the first render | KS3 |
| CR29·C6(b) | never written from | open from the kept F; accept Designer (the AI review's Accept) | `acceptSuggestion` (`services/attributes.ts`, command `attribute_ai_accept`) receives I and Designer's key, on the lane `form:<I>`; after its answer, a reopen shows Designer accepted at the first render | KS5, IA5 (a) ("a kept answer is never used to write") |
| CR29·C7(a) | beyond eight | open sessions 2…13 in turn (each `getSessionView`, `getTemplateView`, `illustrationsList` answered; session 2 has one drawing card), then open session 2 with all three pending | session 2's tiles and its drawing card at the first render | KS1, rule 7 (kept "for the life of the app"; IA8 v16, DS2 v16) |

### Delegated choices
Where the placeholder sits (the fields column; the existing spacing tokens) · whether the item-type list is kept per
`active` flag or once.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/form src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. A git `index.lock` refusal inside the sandbox is environmental.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: `lib/instant/kept.ts` — the one place the window keeps each
  screen's last answer (kinds, keys, the bound of 100, the followers); CR22's views and IC4's drawings stored there.
- `docs/guide/04_change_impact.md`: a row "change messages (`session_rev`, `research_changed`, `picture_ready`,
  `labels_changed`, conversations) ↔ the kept answers' followers (`kept.ts`): a screen that shows a new kind of data
  needs its follower, or it comes back stale".
- `docs/guide/05_working.md` §How to make an action instant: "a screen's read goes through `useKept`; its
  `screen.shown` says `from=kept` on a return".

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/lib src/features/sessions src/features/form
src/features/workspace src/features/conversations src/features/labels` · typecheck. The implementer's full-suite stamp
stands. Only B1–B4 block. Also check, by reading: no write (save, decision, publish, batch action) reads a kept answer
as its input (KS5: the lane folds over the stored part, which each stored answer replaces); the followers start once per
window and never per mount; the bound is per kind. Notes go to
`docs/implementation/backlog_corrections/CR29_screens_kept_in_the_window.md`.

## Manual try-out (the narrative is built from this)
On the work Mac.
1. Open the Sessions page, open a session, go back: the list is there at once, with its pictures, pills and badges.
   Change the filter, go to page 2, go back to Open: each shows at once.
2. Leave the Sessions page while the phone or research changes a session; come back: the change is already there.
3. In a session press **D**: Details opens at once with the values and AI suggestions; close and press D again: at once.
4. Open ten or more sessions one after the other, then go back to the first: its photos and drawings show at once.
5. In the day's log, `screen.shown screen=sessions … from=kept` and `screen=details … from=kept` on the returns.

## Review log
