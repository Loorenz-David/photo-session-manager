---
phase: MG5_time_indicator
title: The header time indicator — every tracking state of 09D §6.4 and §6.7 in words (with the wake phases), the actions Continue, Track here, Try again and Settings, built from the kit's status pill; the window computes no time
difficulty: normal
projection: no
depends_on: [MG4_wake_flow]
blocked_on: none
implementer: fable
---
# MG5 — The time indicator (book `09D` §6.4, §6.7, card 7; master plan §4.1 `TrackerState`, §4.9)

**Tracker:** NOT_STARTED

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The photographer sees what Manager is being told: a small indicator in the header, beside "Who's shooting?", showing
`work_state` in the words of §4.9 with the kit's `StatusPill` (MG2), and the actions the state offers. The window never
computes or shows a duration (09D §6.4: "the window never computes time"; §11 non-goal).
**Not here:** any backend change (the state exists since MG3/MG4); the search group and correction (MG8).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG5·C<n>(<row>)`. Tests are named after their row (`mg5_c2b_<slug>`).
- **Open details:** book `09D` §6.4, §6.7, card 7; wake §3.4; `master_plan_manager.md` §4.1, §4.6 (`WorkStateDto`),
  §4.9, §6 D3–D5; `master_plan_settings.md` §5 KT; then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies. Existing suites stay green unchanged; a header test that counts header children gains
  the indicator (declared re-derivation, named in the handoff).
- **Never in the suite:** the network. Tests mock `@/services/work`.
- **Test homes:** `apps/desktop/src/features/manager/__tests__/{mg5_indicator.test.tsx, mg5_header.test.tsx}`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG5_time_indicator.md`.
- **Implementer:** `fable` (Claude Fable). Look: kit parts and tokens only; compact, one line, the phase as the pill's
  `detail`; no new colour.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | `TimeIndicator`: every state, its words and actions | 5 | 16 | yes (features/manager) |
| U2 | In both header variants; accessibility; guide | 3 | 4 | yes (features/shell, guide) |
| **Total** | | **8** | **20** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.1 (`TrackerState`, `TrackNote`, `WakePhase`), §4.6 (`work_state`, `work_continue`,
  `work_wake_retry`), §4.9 (Indicator), §6 D3–D5.
- Code: `apps/desktop/src/components/settings-kit/StatusPill.tsx` (MG2); `apps/desktop/src/features/manager/
  PhotographerPicker.tsx` (MG2); `apps/desktop/src/features/shell/Header.tsx`; `apps/desktop/src/features/settings/
  SettingsNav.tsx` (`openSettingsSection`); `apps/desktop/src/lib/query/{reads.ts, keys.ts, bridge.ts}`.

## What planning found (verified, 2026-12-11)
- `TrackerState` (MG3/MG4; master plan §4.1) has 13 kinds; idle or no tracked item shows no text (D4), so the
  indicator renders nothing for `Idle`.
- `openSettingsSection(section)` opens Settings on a category (A28); `manager` exists since MG2.

## Unit 1 — The indicator

**Unit id:** `MG5·U1` · **Rows:** MG5·C1–C5 · **Changes app files:** yes

### Goal
`features/manager/TimeIndicator.tsx` reads `reads.workState()` (key `['work','state']`) and renders the state's words
(§4.9), its tone (`ok` tracking; `busy` waking; `warn` offline, not ready, notes, latches; `error` unavailable, failed,
too long; `neutral` off) and its action.

### Files
New: `apps/desktop/src/features/manager/TimeIndicator.tsx`, `__tests__/mg5_indicator.test.tsx`. Edited:
`apps/desktop/src/features/manager/texts.ts`, `apps/desktop/src/lib/query/{reads.ts, keys.ts}` (if MG3 did not add
`workState` there: Assumption).

### Core mechanisms
- One mapping `stateView(dto) → { text, detail, tone, action }` (pure, tested through the rendered component) — C1–C4.
- The only timer: `Resumed` shows 4 s then the state that follows it (D5) — C2(a).

### Criteria (5 criteria, 16 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG5·C1(a) | tracking task work | `workState` → `{ state: 'tracking', sku: 'PSMT-01', kind: 'task' }` | text `Tracking · PSMT-01`, tone `ok`, no action | 09D §6.4 |
| MG5·C1(b) | published-item work | `kind: 'published'` | `Tracking · PSMT-01 · published` | 09D §6.4 |
| MG5·C1(c) | the notes | `note: 'no_task'`; `note: 'cannot_tell'` | `Tracking · PSMT-04 · no Photography task`; `Tracking · PSMT-02 · Manager can't tell which item` (tone `warn`) | 09D §6.4 |
| MG5·C1(d) | idle or nothing | `state: 'idle'` | the indicator renders nothing (the picker stays) | D4 |
| MG5·C2(a) | resumed, briefly | `state: 'resumed'` then (same render) the store's next value `tracking` | `Tracking resumed` for 4 000 ms (fake timers), then `Tracking · PSMT-01` | 09D §6.4, D5 |
| MG5·C2(b) | stopped in Manager | `state: 'stopped_in_manager'` | `Tracking was stopped in Manager`; button `Continue` → `workContinue()` once | 09D §6.4, D3 |
| MG5·C2(c) | another device | `state: 'superseded'` | `Continued on another device`; button `Track here` → `workContinue()` once | 09D §6.4, D3 |
| MG5·C3(a) | offline, not ready | `offline`; `not_ready` | `Time tracking offline`; `Manager is not ready yet` (no action) | 09D §6.4 |
| MG5·C3(b) | unavailable (refused) | `state: 'off', off: 'key_refused'` (also `worker_refused`, `reason_refused`, `invalid_request`); `wake_refused` | `Time tracking unavailable` with button `Settings` → `openSettingsSection('manager')` | 09D §4, §6.4 |
| MG5·C3(c) | off | `state: 'off', off: 'disabled'` and `'not_configured'` | `Time tracking off`, tone `neutral`; clicking it opens Settings → Manager | D4, M-MG5 |
| MG5·C4(a) | waking, with its phase | `state: 'waking'` with `phase` `database`, `server`, `application`, `health_check`, `null` | text `Starting Manager… time tracking starts when it is ready`; detail `Starting the database`, `Starting the server`, `Starting Manager`, `Final checks`, `Starting…`; tone `busy` | 09D §6.7, wake §3.4 |
| MG5·C4(b) | wake failed | `wake_failed`, `needs_operator: false`; then `true` | `Manager couldn't start` with button `Try again` → `workWakeRetry()`; with the operator flag the detail `contact the Manager admin` too | 09D §6.7, wake §3.4 |
| MG5·C4(c) | too long, unknown | `wake_too_long`; `unavailable` | `Manager is taking too long to start`; `Manager unavailable` | 09D §6.7 |
| MG5·C5(a) | follows the backend | `workState` resolves `idle`; the bridge receives `work_changed` and `workState` now resolves `tracking` | the indicator re-renders with `Tracking · PSMT-01` without a reload | §4.6, book 11 rule 7 |
| MG5·C5(b) | no time computed | any state for 5 min of fake timers | no text containing a digit other than the SKU's; no interval timer registered (only the 4 s timeout of C2(a)) | 09D §6.4, §11 |
| MG5·C5(c) | long SKU | `sku` of 60 characters | one line, ellipsis, the full text as the element's `title` | card 7 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager` · `npm run typecheck`

## Unit 2 — In the header

**Unit id:** `MG5·U2` · **Rows:** MG5·C6–C8 · **Changes app files:** yes

### Goal
`TimeIndicator` beside `PhotographerPicker` in both header variants; accessible; guide.

### Files
New: `apps/desktop/src/features/manager/__tests__/mg5_header.test.tsx`. Edited:
`apps/desktop/src/features/shell/Header.tsx`; guide files below.

### Criteria (3 criteria, 4 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG5·C6(a) | both headers | render the Sessions page header and a session page header with `workState` `tracking` | each shows the picker then the indicator, before `CameraDot` | card 7 |
| MG5·C7(a) | announced politely | the indicator | `role="status"`, `aria-live="polite"`; its action buttons named by their text | KT |
| MG5·C7(b) | keyboard | Tab to `Continue`, press Enter | `workContinue()` once | KT |
| MG5·C8(a) | kit only | the rendered indicator | it is a kit `StatusPill` (class `sk-status-pill`); no inline colour | card 7, KT.1 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/shell` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
`cd apps/desktop && npm run build` · `npm run typecheck` · `npm test` (one after the other, never in the background,
never piped into `head`).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: `TimeIndicator` reads `work_state`; the words live in
  `features/manager/texts.ts`.
- `docs/guide/04_change_impact.md`: row **`TrackerState` ↔** `TimeIndicator`'s mapping (a new state needs its words).

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/manager src/features/shell src/lib/query` ·
`npm run typecheck`. The implementer's closing stamp stands. Also check by reading: every `TrackerState` kind of
`bindings.ts` has a branch; no `Date`, `setInterval` or duration in `features/manager/`.

## Manual try-out (the narrative is built from this)
With the local Manager up and the dev app configured as in MG2:
1. Open the `PSMT-01` session and click in the window: the header says **Tracking · PSMT-01**.
2. Make and open a session for `PSMT-04`: **Tracking · PSMT-04 · no Photography task**.
3. In a second Terminal `tools/manager_local/run.sh sleep`; wait a minute: the header says **Starting Manager… time
   tracking starts when it is ready**, with the phase under it, then **Tracking · PSMT-04** again.
4. Settings → Manager, replace the key with `wrong`: back on the session, after the next change the header says
   **Time tracking unavailable** with a **Settings** button that opens the page. Paste the right key back.
5. Leave the Mac alone past the idle pause: the indicator goes quiet; touch the window: it shows the item again.

## Review log
