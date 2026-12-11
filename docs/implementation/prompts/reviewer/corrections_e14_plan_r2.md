---
plan: corrections_e14
role: plan
round: 2
date: 2026-12-08
---
# Plan "screens open with what was last seen" (changelog E14) — one milestone, after CR27

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`). The
E13 chain (CR26 → IC4 → CR27) is **being built in this same tree right now**: read code, never edit it; files under
`docs/implementation/` other than the ones you write below belong to the running sessions. Plan against `origin/main`
df9b7e0d plus what the E13 plans say they add (`plans/CR26_batch_and_compare.md`, `plans/IC4_piece_and_points.md`,
`plans/CR27_page_view.md`); where E13 touches the same screens (the illustrations strip of IC4, the page view of CR27,
the batch bar of CR26), build on their contracts, do not redo them. The build runs unattended after you.

## Context
- Contract: book 11 "Instant actions, one standard", **rule 7** (E14), and rules 1–6 (D31) it extends; changelog E14.
  The instant layer built by CR21/CR22 (`apps/desktop/src/lib/instant/`, `rememberedView`/`rememberView`,
  `RevisionedRead`, `revisionedLoad`, `rememberRows`) is the base: extend it, do not add a second mechanism.
- Process: `docs/process/flow.md` §10, §4, §4A, §7A; `master_plan_corrections.md` (v15 and its instant-standard
  contracts from CR21/CR22).

## Orchestrator's findings (verified on df9b7e0d)
1. **The Sessions page re-reads everything on return** — `apps/desktop/src/lib/pending.ts` `usePageData` starts with
   `data = null`, `loading = true` on every mount; `features/sessions/SessionsPage.tsx` loads `sessionsPage(...)` through
   it, so leaving and coming back shows a reload. The same hook serves `SettingsPage`, `HealthPage`, `PublishPopover`.
   Change messages already exist (`onSessionsChanged` with revisions, `revisionedLoad`); the research overview, pictures,
   badges and labels are separate reads on the same page (`useResearchOverview`, `usePictures`, `useSessionBadges`,
   `useSessionLabels`).
2. **A session shows only after Capture One switched (the defect of rule 7).** Code on df9b7e0d: the Mac opens with
   `activateSession` (`App.tsx` `useCaptureTarget`, not awaited by the view) → command `session_activate` (async) →
   `integrations/session_actions.rs::open` (logged `action.done kind=session_open ms=`) → `switch_to` (session record,
   `is_remote`) → `session_switch::open`: `CAPTURE_TARGET_ORDER.claim` sets the filing target, then the Capture One
   `activate` runs on a `capture-one-switch` thread (`core/services/sessions.rs::activate`, steps ensure,
   bring_document_to_front, inspect_document, set_capture_folder …). The view is `session_get` (`spawn_blocking` →
   `integrations/instant.rs::session_view`, store only) plus `template_session_view`; `useWorkspaceState.ts` already
   shows a `rememberedView` on a return. The store is **one** `Mutex<Connection>` (`infra/src/sqlite/store.rs`
   `SqliteStore.conn`): every read waits behind any holder. Work Mac log 2026-12-08 (51 opens; not in the repo):
   `session_open` median 952 ms, p90 1.8 s, max 2.8 s, all **before** `arrival.target`; Capture One `switch_step`s follow
   (~0.5 s); the owner sees Capture One switch at ~1.5 s and the session at ~2 s. Camera lines dominate the log (14.9k of
   22.4k: `camera.event props.read` etc.), phone and conversations sync are next. **Find what holds the connection** during
   an open (instrument first: per store call, wait for the mutex vs work, behind a cheap guard; one log line per screen
   open) and fix the holders that span slow steps; the session must show at the tap from the kept views and never wait
   for the open action, Capture One or the shop. The tiles already use the 640 px `thumbnail_path` (`PhotoTile.tsx`
   `Thumb`; made in `core/services/previews.rs` ~:458); `original.jpg` (full size) is only a placeholder before Capture
   One's preview: **no new thumbnail copies.**
2b. **Keep every unpublished session ready (owner rule, rule 7 bullet 3).** At start-up read the views of every
   unpublished session (≤ ~60) into the kept set, keep them current with the existing change messages (session
   revision, `RevisionedRead`), serve the Mac's open and the **phone's** Sessions screen and session open from them
   (phone routes in `integrations/src/phone/routes.rs`, its session view cache from CR15 SA2/SA4 `phone.view … view=
   cached`), preload the thumbnails of the session being opened. Published sessions are read on demand as today. Mind
   memory: views only, no image bytes held in Rust.
3. **Details** (`features/form/FormDialog.tsx`) reads its status, form and research state in several effects on every
   open (~:119–:299); nothing is kept between opens.
4. **Logging** — `action.done kind=session_open … ms=` exists (`docs/guide/05_working.md` log table); there is no line for
   a screen's time to show its data. Add one per screen of rule 7 (first visit and return), documented in 05.

## Milestone
**`CR28_screens_open_at_once`** (`depends_on: [CR27_page_view]`, corrections track, `difficulty: high`): rule 7 in
this order of units: (1) measurement (store wait/work per call, a line per screen open on Mac and phone, documented in
guide 05); (2) the session shows at the tap and never waits for the open action, Capture One or the shop, and the
connection holders found in (1) no longer span slow steps; (3) every unpublished session kept ready from start-up for
the Mac and the phone; (4) the Sessions page kept per question and page; Details and its AI review and IC4's drawings
strip kept. Each kept answer is refreshed in the background by the existing change messages and never used to write.
Units ≤ 8 criteria; split into two milestones (`CR28_…`, `CR29_…`) if that keeps each reviewable.

## Constraints
- Implementer: Codex by default; the runner continues on Claude Opus if Codex runs out. No `implementer: fable`.
  Projection off. One review, one fix budget, one narrative (flow §10).
- Tests at boundaries (flow §4): e.g. a return to the Sessions page renders the kept rows before any new answer and
  replaces them when the answer differs; a change message updates a kept answer of a screen not on view; a session view is served
  from the kept set before any store read, and an open never waits for a held fake Capture One; Details shows the last known form at once. No camera, Capture One, Shopify or
  OpenAI in tests.
- Guide: 02 (kept views, store timing), 04 (coupling: change messages ↔ kept views; store holders ↔ slow
  steps), 05 (log lines). Amend `master_plan_corrections.md` (dated, citing E14). Append
  `CR28_screens_open_at_once` to `docs/implementation/phases_corrections.txt` under a comment line naming E14.
- Manual try-out in the owner's words on the work Mac: open the Sessions page, open a session, go back — the list is
  there at once; open a session — the photos show before Capture One
  switches; open a session from the phone — as fast; press D — Details opens at once; read the new
  log lines.

## Write
- `docs/implementation/plans/CR28_screens_open_at_once.md` (format as the E13 plans, empty Review log, Tracker
  NOT_STARTED); amend `master_plan_corrections.md`; append to `phases_corrections.txt`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r2.md`: files written, the milestone in five
  plain lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r2.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
