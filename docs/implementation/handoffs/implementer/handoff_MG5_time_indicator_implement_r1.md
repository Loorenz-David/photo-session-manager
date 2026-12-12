---
plan: MG5_time_indicator
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: fable
---
# MG5 — the header time indicator: implement r1

Gate: intention RATIFIED; `MG4_wake_flow` APPROVED; MG5 was NOT_STARTED. Both units built and committed; closing gate
run once. Nothing needs the owner.

⚠ OWNER DECISIONS REQUIRED (0): none.

## What was built
- **For the photographer:** beside "Who's shooting?" the header now says what Manager is being told: `Tracking ·
  <SKU>` (with `· published`, `· no Photography task`, `· Manager can't tell which item`), `Tracking resumed` (4 s),
  `Tracking was stopped in Manager` + **Continue**, `Continued on another device` + **Track here**, `Time tracking
  offline`, `Manager is not ready yet`, `Starting Manager… time tracking starts when it is ready` with the phase under
  it, `Manager couldn't start` + **Try again** (and `contact the Manager admin`), `Manager is taking too long to
  start`, `Manager unavailable`, `Time tracking unavailable` + **Settings**, and `Time tracking off` (a click opens
  Settings → Manager). Idle shows nothing. No time or duration is ever shown.
- **In code:** `features/manager/TimeIndicator.tsx` (reads `reads.workState()`, kit `StatusPill`); the mapping
  `stateView` and the words `INDICATOR` / `PHASES` in `features/manager/texts.ts`; mounted in both `Header.tsx`
  variants between `PhotographerPicker` and `CameraDot`. No backend change, no bindings change.

## Tests → criterion rows (Task 0 map; 20 rows → 20 tests; every test maps to a row)
`apps/desktop/src/features/manager/__tests__/mg5_indicator.test.tsx` (boundary: rendered `<TimeIndicator />`,
`@/services/work` mocked):

| Row | Test | Asserts the row's shape? |
|---|---|---|
| C1(a) | `mg5_c1a_tracking_task_work` | yes: text, tone `ok`, no button |
| C1(b) | `mg5_c1b_published_item_work` | yes |
| C1(c) | `mg5_c1c_the_notes` | yes: both texts, tone `warn` |
| C1(d) | `mg5_c1d_idle_shows_nothing` | yes for the indicator (empty container after the read answered); "the picker stays" is seen at the header in C6(a)/`mg2_picker`, not re-asserted here |
| C2(a) | `mg5_c2a_resumed_for_four_seconds` | yes: 3 999 ms still resumed, 4 000 ms the next state (fake timers) |
| C2(b) | `mg5_c2b_stopped_in_manager` | yes: text, `Continue`, `workContinue()` once |
| C2(c) | `mg5_c2c_another_device` | yes |
| C3(a) | `mg5_c3a_offline_and_not_ready` | yes |
| C3(b) | `mg5_c3b_unavailable_refused` | yes: 4 off reasons + `wake_refused`, each `Settings` → `openSettingsSection('manager')`; the reason is in `note` (Assumption 1) |
| C3(c) | `mg5_c3c_off` | yes: both reasons, tone `neutral`, click → Settings → Manager |
| C4(a) | `mg5_c4a_waking_with_its_phase` | yes: five phases, text, detail, tone `busy` |
| C4(b) | `mg5_c4b_wake_failed` | yes: `Try again` → `workWakeRetry()` once; operator detail |
| C4(c) | `mg5_c4c_too_long_and_unknown` | yes |
| C5(a) | `mg5_c5a_follows_the_backend` | yes: `work_changed` through the real bridge (Tauri `listen` mocked) |
| C5(b) | `mg5_c5b_no_time_computed` | yes: 16 inputs, 5 min of fake timers, no digit beyond the SKU, same words, no pending timer, `setInterval` never called |
| C5(c) | `mg5_c5c_long_sku` | partly: `title` = the full text and one `.sk-status-text`; the ellipsis itself is CSS (`kit.css`), which jsdom cannot lay out |

`apps/desktop/src/features/manager/__tests__/mg5_header.test.tsx` (boundary: `<Header />`, both variants):

| Row | Test | Asserts the row's shape? |
|---|---|---|
| C6(a) | `mg5_c6a_in_both_headers` | yes: picker → indicator → camera dot, Sessions page and session |
| C7(a) | `mg5_c7a_announced_politely` | yes: `role="status"`, `aria-live="polite"`, button named `Continue` |
| C7(b) | `mg5_c7b_keyboard` | weaker than a real Tab+Enter: native enabled button, tab order, focus, then key + the click a browser derives (Deviation 4) |
| C8(a) | `mg5_c8a_kit_only` | yes: class `sk-status-pill`; no `style` attribute on or inside the indicator |

Red baseline: **not captured** (tests written after the component; all 20 passed at first run). No mutation ledger
(flow §4).

## Assumptions
1. The off reason is read from `note` (the DTO has no `off` field; the plan's rows write `off:`).
2. `resumed` tone `ok`; `wake_refused` tone `error`.
3. A tracking note's words win over `kind`.
4. `off` without a reason → `Time tracking off`; an unknown off reason → `Time tracking unavailable · Settings`; an
   unknown state shows nothing.
5. `Time tracking off` is the pill inside a kit `QuietButton` (no separate Settings button).
6. A refused action command shows a toast (`Could not continue tracking: …` / `Could not start Manager: …`).
7. `Tracking resumed` stays if the kept state is still `resumed` after 4 s; a second `resumed` inside the 4 s does not
   restart the timer.
8. The indicator is at most 340 px wide, then ellipsis + `title`; the wake phase is a second quiet line (the pill's
   `detail`).
9. D4 as written: a Mac that never configured Manager shows `Time tracking off` in the header.

## Deviations
1. **`components/settings-kit/StatusPill.tsx` edited (outside the plan's file list):** `aria-live="polite"` added to
   the `role="status"` pill. Needed by C7(a) + C8(a) together; a wrapper would nest live regions; 09D §4 "Look" sends
   missing needs to the kit. Behaviour of Settings → Manager's pill unchanged (`mg2_kit` green, unedited).
2. **`features/manager/manager.css` edited (outside the plan's file list):** three layout rules, no colour.
3. `lib/query/reads.ts`, `keys.ts` untouched (MG3 had `workState`).
4. C7(b) tested without `user-event` (not installed; no dependency added).
5. Actor `fable`, not the template's `codex`.
6. No existing test edited; no header test needed the declared re-derivation.

## Files changed (full write perimeter)
U1 (`bf896754`):
- `apps/desktop/src/features/manager/TimeIndicator.tsx` (new)
- `apps/desktop/src/features/manager/__tests__/mg5_indicator.test.tsx` (new)
- `apps/desktop/src/features/manager/texts.ts`
- `apps/desktop/src/features/manager/manager.css` (declared addition)
- `apps/desktop/src/components/settings-kit/StatusPill.tsx` (declared addition)

U2 (`f274422b`):
- `apps/desktop/src/features/shell/Header.tsx`
- `apps/desktop/src/features/manager/__tests__/mg5_header.test.tsx` (new)
- `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`

Close commit:
- `docs/implementation/plans/MG5_time_indicator.md` (Tracker line, Review log)
- `docs/implementation/handoffs/implementer/handoff_MG5_time_indicator_implement_r1.md`

Mutation-probe files: none. Archgraph: none in this repo. No Rust file, no bindings, no settings changed.

## Checkpoint SHA
U1 `bf896754` · U2 `f274422b` · close: the commit that carries this file (subject `CHECKPOINT (not approved): MG5
close …`; see `git log`).

## Stamp (closing gate, once, on `f274422b`, tree clean; the close commit adds documents only)
| Command (`apps/desktop`) | Result |
|---|---|
| `npm run build` | green (vite's chunk-size warning only) |
| `npm run typecheck` | green |
| `npm test` | 303 files: 302 passed, 1 failed; 2 173 tests: 2 172 passed, 1 failed — `src/features/workspace/__tests__/p33_split_grid.test.tsx` C4(d) (`Main 4–5 of…` wait), the recorded flake (`backlog_corrections/CR22`, `CR25`, `CR30`, `CR32`, `backlog_live/LV8`) |
| `npx vitest run src/features/workspace/__tests__/p33_split_grid.test.tsx` (only the failing file) | 7/7 passed |

Unit commands: U1 `npx vitest run src/features/manager src/components/settings-kit` 11 files / 87 tests green,
typecheck green; U2 `npx vitest run src/features/manager src/features/shell` 20 files / 118 tests green, typecheck
green. No cargo command was needed or run (no Rust file changed).

## Manual try-out
With the local Manager up (`tools/manager_local/run.sh up`) and the dev app on scratch data configured as in MG2
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`):
1. Open the `PSMT-01` session and click in the window: the header says **Tracking · PSMT-01** beside the photographer.
2. Make and open a session for `PSMT-04`: **Tracking · PSMT-04 · no Photography task**.
3. In a second Terminal `tools/manager_local/run.sh sleep`; wait a minute: **Starting Manager… time tracking starts
   when it is ready**, the phase under it, then **Tracking · PSMT-04** again.
4. Settings → Manager, replace the key with `wrong`: back on the session, after the next change the header says
   **Time tracking unavailable** with a **Settings** button that opens the page. Paste the right key back.
5. Switch Time tracking off in Settings → Manager: the header says **Time tracking off**; a click on it opens
   Settings → Manager.
6. Leave the Mac alone past the idle pause: the indicator goes quiet; touch the window: it shows the item again.

Not checked by hand in this session (no live run against the local Manager; the look in the real header, in
particular the two-line waking state and the width beside the picker, is unverified by eye).

## For the coordinator to fold upstream
- `master_plan_manager.md` §4.6 / the plan's C3 rows: the off reason travels in `WorkStateDto.note`, not `off`.
- The plan's file lists could name `manager.css` and the kit pill's `aria-live`.
