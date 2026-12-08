---
plan: corrections_e14
role: plan
round: 1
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
2. **An open session already remembers its view** (`features/workspace/useWorkspaceState.ts` ~:175, `rememberedView`
   for `session` and `template`), so a return shows the last view; the slow part is the **pictures**: `PhotoTile.tsx`
   renders `previewUrl(developed)` / `previewUrl(original_preview_path)` straight from the previews folder; on the dev
   Mac those files have a median of ~650 KB and some are full size (6240 × 4160), decoded for a small tile. A small
   tile copy (made once, kept, named by the source and its generation; additive, under the app's data folder per 10F)
   and loading ahead are the expected fix; measure before and after on fixtures.
3. **Details** (`features/form/FormDialog.tsx`) reads its status, form and research state in several effects on every
   open (~:119–:299); nothing is kept between opens.
4. **Logging** — `action.done kind=session_open … ms=` exists (`docs/guide/05_working.md` log table); there is no line for
   a screen's time to show its data. Add one per screen of rule 7 (first visit and return), documented in 05.

## Milestone
**`CR28_screens_open_at_once`** (`depends_on: [CR27_page_view]`, corrections track, `difficulty: high`): rule 7 for the
Sessions page (per question and page), an open session's pictures (tile copies + preload of the session being opened
and of the list's cover pictures), Details and its AI review, and the illustrations strip of IC4 (kept answer), each kept
for the life of the app and refreshed in the background by the existing change messages; the log lines. A kept answer
is never used to write (rule 7 last line). Units ≤ 8 criteria.

## Constraints
- Implementer: Codex by default; the runner continues on Claude Opus if Codex runs out. No `implementer: fable`.
  Projection off. One review, one fix budget, one narrative (flow §10).
- Tests at boundaries (flow §4): e.g. a return to the Sessions page renders the kept rows before any new answer and
  replaces them when the answer differs; a change message updates a kept answer of a screen not on view; a tile asks for
  the small copy, not the full preview; Details shows the last known form at once. No camera, Capture One, Shopify or
  OpenAI in tests.
- Guide: 02 (screen memory, tile copies), 04 (coupling: change messages ↔ kept answers; tile copies ↔ preview
  generation and storage cleanup), 05 (log lines). Amend `master_plan_corrections.md` (dated, citing E14). Append
  `CR28_screens_open_at_once` to `docs/implementation/phases_corrections.txt` under a comment line naming E14.
- Manual try-out in the owner's words on the work Mac: open the Sessions page, open a session, go back — the list is
  there at once; open a large session — tiles appear without filling in; press D — Details opens at once; read the new
  log lines.

## Write
- `docs/implementation/plans/CR28_screens_open_at_once.md` (format as the E13 plans, empty Review log, Tracker
  NOT_STARTED); amend `master_plan_corrections.md`; append to `phases_corrections.txt`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r1.md`: files written, the milestone in five
  plain lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
