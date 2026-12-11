---
plan: VA1_kit_and_shell
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---
# VA1 — The Settings kit and shell — review r1

**Verdict: APPROVED_WITH_NOTES.** The perimeter matches the declared files. The review-mode checks are green. All 42
rows have a test at their boundary that would fail on a wrong outcome. The legacy form moved over unchanged. No
assumption contradicts 08E, and H1–H8 hold. The 5 notes are for later phases (VA2, VA4b, and a master plan fold); none
blocks.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** Tracker `IMPLEMENTED`. Checkpoints `b3e388da` (U1), `0c7c8484` (U2), `3c6bf70a` (U3) and `43f8854b`
  (close) are in `git log` on `feature/settings-kit`. The review ran on the clean tree `7179cde6` (`git status
  --porcelain` empty).
- **Perimeter (step 1).** `git show --stat` per checkpoint = the handoff's Files changed exactly: U1 12 paths, U2 10,
  U3 20 (kit, `categories.tsx`, `LegacyPages.tsx`, `SettingsPage.tsx`, `SettingsNav.tsx`, `App.tsx`, `globals.css`,
  the two declared re-derived tests, guide 02/03/04, plan); close = the handoff. Re-derivations `c1_c20a`, `w4_c6a`:
  only the import and the render line changed; the assertions are the same.
- **Checks (step 2, Review mode, once).** `cd apps/desktop && npx vitest run src/components/settings-kit
  src/features/settings src/features/labels src/features/conversations src/lib/query` → 83 files / 607 tests passed;
  `npm run typecheck` → ok. The implementer's closing stamp stands (`npm run build`, typecheck, `npm test` 281 files /
  2018 tests on `3c6bf70a`'s code). No Rust file changed.
- **Rows (step 3).** For each row, I read the production code and then its test:
  - C1 `Segmented`: `role=group` + `aria-label`, `aria-pressed`, and a click on its own value calls nothing.
  - C2 Radix `Switch`, named through `<label htmlFor>`.
  - C3 Radix `DropdownMenu`: footnote after a separator, Esc closes it, a disabled item has `aria-disabled` and calls
    nothing.
  - C4 Radix `Collapsible`: `aria-expanded`, and the body hidden or absent before the click.
  - C5 one `KitSelect` behind `QuietSelect` and `FieldSelect`; `leading` is drawn in the trigger and in each option;
    `onChange` gets the value.
  - C6 `ui/dialog` restyled and named by `DialogTitle`; Esc → `onOpenChange(false)` once; native buttons with
    `type=button`; a disabled one is not called.
  - C7 `FormGrid` `label htmlFor` → control `id`; `index.ts` exports every §4.1 name.
  - C8 the title saves once, on Enter, on blur or 600 ms after the last key (`savedRef` stops the blur re-save after a
    pause save); Esc and a blank name revert.
  - C9 overlapping saves are one batch: `Saving…` until the last answers; `Not saved` + `Retry`, and Retry re-tracks
    the retry.
  - C10 at most 40 entries (the 41st push drops the oldest); newest first; a failed undo is not pushed back; ⌘Z skips
    fields and shift; `clear` empties the stack.
  - C11 rows are buttons with `aria-current` and `data-ghost`; the action is a sibling button, so it never selects the
    row.
  - C12 the four `CanvasStage` states, each with its texts.
  - C13 `SettingsPage` = the app header + `SettingsShell` + the kit's `SettingsNav` with `items={levelOne(
    page.data.research)}`: 13 in today's order, 9 without research, `›` drawn by CSS `::after`. `LegacyPages` is the old
    form, sections, footer list, leave guard and "Save your changes?" dialog, moved verbatim (diffed against
    `b3e388da^:SettingsPage.tsx`). The section state, `SETTINGS_SECTION_EVENT` listener and `takeRequestedSection` stay
    in `SettingsPage`.
  - C14 Level 2 from `detail` (`data-level`, back button named `Settings`, `h2` title, scope `QuietSelect`, link with
    count, group, rich, add). Level 1 is `inert` + `aria-hidden` while out of view (React 19.3 renders boolean `inert`).
  - C15–C17 one store per window. Badge = sum of `pending`, hidden at 0. Pill = the greatest `at`; a click opens the
    card and calls that page's `select(id)`. The card opens only when the shown (newest) page's selection changes to a
    new non-null value. Without a selection the body shows `unavailable ?? emptyText` above `renderBody(null)`. A page
    unregisters on unmount, and the card folds when the last page leaves.

  Every test observes its row's outcome at the rendered component and would fail on a wrong outcome. None asserts
  internals or call counts of internal collaborators, and none passes the over-engineering test's failure condition.
- **Reading checks (Review mode list).** LY: `.sk-shell-nav { width: clamp(190px, 17vw, 230px) }`; `.sk-shell-page {
  flex: 1; min-width: 0; overflow-x: hidden; overflow-y: auto }`; `.sk-page-header { flex-wrap: wrap }`; no
  `overflow-x: scroll`; no fixed width above LY (dialog 560 and card 340 are both capped by `max-width`); the legacy
  slot is full width with no side panel. SH.3: the slide is `--dur-slow` (420 ms) `--ease-out` on a 200 % track.
  AS.1: `position: fixed; right: 16px; bottom: 16px; z-index: 40` (below dialogs at 50 and Sonner). `App.tsx`: one
  `AssistantProvider` and one `<Assistant />` inside `withConversations` (used by all three routes), and
  `TOAST_OFFSET = {bottom: 80}` on all three Toasters (sonner 2.0.8 accepts an object offset; typecheck green). KT.1:
  no new button or switch style in `features/settings/`. KT.2: tokens or the README literals (`#eceae9`, `#e8e6e5`,
  the 8/12/16/22 % hairlines). KT.3: the chevron is CSS. Guide 02/03/04 match the built names.
- **Assumptions (step 4).** I read 1–16 against 08E VA-D1–VA-D4, VA-D18, MC-VA5 and MC-VA6; none contradicts the
  book. Assumption 1 (the shell is a frame; the category lives in `SettingsPage`) departs from master plan §5 SH.1,
  which says the shell owns the routing state. That is a plan-level fold, not a B1 (note 3). All of them are reported
  to the owner in the narrative.
- **Hard constraints (step 5).** H1–H8 hold: frontend only, no Rust, no external write, no live service, no secret.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
In `docs/implementation/backlog_settings/VA1_kit_and_shell.md` (the plan's and master plan §3's reviewer-notes
location):
1. A page that registers and also reads `useAssistant()` re-renders without end: `useAssistantRegistration` calls
   `update` after every render, and `update` publishes a new state on any new registration object. → VA4b.
2. The open card takes every Esc in the capture phase, before an armed add, a field being edited or the selection.
   VA-D18 lists those as layers. → VA4b.
3. SH.1's `{category, subPage, params}` lives in `SettingsPage`, not the shell, and `subPage`/`params` do not exist
   yet. → orchestrator, before VA2 is dispatched.
4. Fold the built signatures into master plan §4.1 / §5 UD: `track(promise, retry?, outcome?)`,
   `useUndoStack(save?)`, `SaveStatus {save}`, `UndoButton {stack}`, `PageHeader {…, source?}`,
   `useAssistantRegistration(page, null)`. → orchestrator.
5. ⌘Z undoes the page behind an open dialog (the window listener skips only fields). → VA2.

**Carry-forward dispositions.** Notes 1–2 → `VA4b_assistant_on_views`; note 5 → `VA2_measurements`; notes 3–4 →
orchestrator (master plan fold before VA2).

## Lessons for the plans
- The prompt says reviewer notes go to `docs/implementation/backlog.md`; the plan and master plan §3 say
  `backlog_settings/<milestone>.md`. I followed the plan. The prompt template should point at the track's backlog folder.
- SH.1 and plan task 3 disagree on who owns the routing state. Plans should not give a component a narrower prop shape
  than the contract they cite without amending the contract.

## Write perimeter
- `docs/implementation/backlog_settings/VA1_kit_and_shell.md` (new)
- `docs/implementation/narratives/VA1_kit_and_shell.md` (planning draft replaced)
- `docs/implementation/plans/VA1_kit_and_shell.md` (Tracker line; Review log entry)
- this handoff

No production or test file was edited, not even temporarily; no probe; nothing committed (the runner commits).
