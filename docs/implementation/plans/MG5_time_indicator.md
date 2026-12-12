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

**Tracker:** APPROVED (2026-12-12, opus, re-review r2: APPROVED_WITH_NOTES; perimeter = `617f1bfd` touches only `manager.css` + its records; MG5-R1-F1 resolved as written, confirmed by a reviewer WebKit 27.2 run on the committed CSS (60-character SKU and waking sentence end at the indicator edge with the kit ellipsis, short and action states unchanged); manager vitest 6 files / 41 green, typecheck green, fix stamp (build, typecheck, `npm test` 303/2173) stands; no MUST; 2 new notes in `backlog_manager/MG5_time_indicator.md`; 0 owner cards; handoff_MG5_time_indicator_review_r2.md)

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

### 2026-12-12 — implement r1 (fable)
**Built.** `features/manager/TimeIndicator.tsx`: reads `reads.workState()` and draws the kit `StatusPill` from one pure
mapping, `stateView` (`features/manager/texts.ts`, with the words in `INDICATOR` and the wake phases in `PHASES`).
Actions: Continue / Track here → `workContinue`, Try again → `workWakeRetry`, Settings → `openSettingsSection('manager')`;
`Time tracking off` is a kit `QuietButton` around the pill that opens Settings → Manager. `Tracking resumed` is held
4 000 ms by the component's only timer (a `setTimeout`), then the kept state shows. Mounted in both `Header.tsx`
variants between `PhotographerPicker` and `CameraDot`. Guide: `02_architecture.md` (the indicator paragraph),
`04_change_impact.md` (the `TrackerState ↔` row). Checkpoints: U1 `bf896754`, U2 `f274422b`.

**Assumptions (smallest option; each for the narrative).**
1. *The off reason arrives in `note`.* The plan's rows write `off: 'key_refused'`; `WorkStateDto` (MG3) has no `off`
   field and carries the reason in `note`. The tests use the DTO's real shape.
2. *Tones the plan does not name:* `resumed` is `ok`; `wake_refused` is `error` (it shows `Time tracking unavailable`).
3. *A note wins over the kind:* `tracking` with `note: no_task|cannot_tell` shows the note's words whatever `kind` says
   (the backend sends these as published-item work; §4.9 has no `· published · no Photography task`).
4. *`off` with no reason, or a reason this window does not know:* no reason → `Time tracking off`; an unknown reason →
   `Time tracking unavailable · Settings` (a refusal is the safer reading). An unknown `state` shows nothing.
5. *`Time tracking off` as a link:* the whole pill is inside a kit `QuietButton` (KT.1: no page-local button), named by
   its text; no separate `Settings` button, as C3(c) says "clicking it".
6. *A failed action* (the command itself refused) shows a toast (`Could not continue tracking: …`, `Could not start
   Manager: …`), as the picker does; §4.9 has no text for it.
7. *`Tracking resumed` while the kept state is still `resumed` after 4 s* stays (the window cannot know what follows);
   a second `resumed` inside the 4 s does not restart the timer.
8. *Width:* the indicator may shrink and is at most 340 px wide; longer text ends in the kit's ellipsis with the whole
   text as `title` (on the indicator's wrapper). The wake phase is the pill's `detail`, a second quiet line under it,
   as the plan's "Look" says.
9. *D4 as written:* a Mac that never set Manager up (`not_configured`) shows `Time tracking off` in the header.

**Deviations (declared).**
1. `components/settings-kit/StatusPill.tsx` (not in the plan's file list): one attribute, `aria-live="polite"`, on
   the pill's `role="status"` element. C7(a) asks for `role="status"` and `aria-live="polite"` on the indicator, C8(a)
   says the indicator *is* the kit pill; a wrapper carrying them would nest two live regions (announced twice). 09D §4
   "Look": a need the kit lacks is added to the kit, generic. `role="status"` already implies polite, so Settings →
   Manager's pill behaves as before; `mg2_kit` stays green unchanged.
2. `features/manager/manager.css` (not in the plan's file list): three layout rules (`.mg-indicator`,
   `.mg-indicator-link`), no colour. The alternative was inline style, which C8(a) forbids in spirit.
3. `reads.ts` / `keys.ts` not edited: MG3 already added `workState` there.
4. C7(b): `@testing-library/user-event` is not installed and jsdom does not turn Enter on a focused button into a
   click. The test proves the button is a native, enabled `<button>` in the tab order that takes focus, then sends
   the key and the click a browser derives from it. No dependency added.
5. Tracker actor is `fable` (the plan's `implementer: fable`), not the prompt template's `codex`.

**Observations for the reviewer.**
- No red baseline was captured: the row tests were written after the component and passed at first run. Each asserts
  exact text, tone, buttons and calls for its own input.
- No header test counts the header's children in a way the indicator changes (`cr1_header_steady` counts after
  `details`); no existing test was edited. Header tests that do not mock `workState` leave the read failed, and the
  indicator renders nothing there (as the picker does without settings).
- C5(b) asserts `vi.getTimerCount() === 0` after 5 minutes and that `setInterval` was never called, over 16 inputs
  covering all 13 kinds except `idle`.
- `p33_split_grid` C4(d) failed once in the full `npm test` and passed alone (the flake recorded in
  `backlog_corrections/` and `backlog_live/`); it renders nothing of this phase.


### 2026-12-12 — review r1 (opus): CHANGES_REQUESTED
**Perimeter.** `git diff --stat bf896754^ f274422b` = the 9 declared paths (the two declared extras `StatusPill.tsx`,
`manager.css` included); close `ad74de8b` = plan + handoff only. Nothing missing, nothing extra.
**Checks (Review mode, once).** `npx vitest run src/features/manager src/features/shell src/lib/query` 24 files / 144
tests green; `npx vitest run src/components/settings-kit` 50 green (the pill's added `aria-live`); `npm run typecheck`
green. Implementer's closing stamp stands.
**Verified correct.** `stateView` has a branch for all 13 kinds of `WorkStateDto.state` (idle and unknown → nothing);
every word equals §4.9 / 09D §6.4, §6.7; tones as the plan's Goal; Continue and Track here → `workContinue`, Try again
→ `workWakeRetry`, Settings and the `Time tracking off` link → `openSettingsSection('manager')`; the off reason is read
from `note` (the DTO's real field); `Tracking resumed` holds exactly 4 000 ms through a `work_changed` and then shows the
kept state; the only timer is that `setTimeout`, no `Date`/`setInterval`/duration in the indicator (`useWorkInput`'s
`Date.now()` is MG3's input throttle, not shown); mounted picker → indicator → camera dot in both header variants; the
pill is `role="status"` + `aria-live="polite"`, kit classes only, no inline style. Tests C1(a)–C5(b), C6–C8 observe
their row's outcome at the rendered component/header and fail on a wrong word, tone, button or call. H1–H8 hold
(display and existing commands only). Assumptions 1–9 are consistent with 09D and D3–D5.
**Finding MG5-R1-F1 (B1, route production).** C5(c) "one line, ellipsis": measured in WebKit (Playwright's WebKit,
the app's `kit.css` + `manager.css`, global `border-box`), the 60-character SKU's pill is not cut. `.sk-status` (a
column flex with `align-items: flex-start`) sizes `.sk-status-line` to its content, so the pill ends ~235 px past the
340 px `.mg-indicator` and over the camera dot, with no ellipsis; the waking sentence overflows the box too. Correction:
in `manager.css`, `.mg-indicator .sk-status, .mg-indicator .sk-status-line { max-width: 100%; }` (measured: both cut
with an ellipsis inside 340 px; short texts unchanged). Files: `apps/desktop/src/features/manager/manager.css` only.
**Notes** (`backlog_manager/MG5_time_indicator.md`): StrictMode (dev builds) keeps `Tracking resumed` forever when the
indicator mounts while the kept state is `resumed` (probe-confirmed); the MG4 "FAILED bar after a passing Test
connection" note is still open; plan lesson on layout rows and the DTO's `note` field.

### 2026-12-12 — fix 1 (fable): MG5-R1-F1
**Changed.** `apps/desktop/src/features/manager/manager.css` only: the finding's rule as written,
`.mg-indicator .sk-status, .mg-indicator .sk-status-line { max-width: 100%; }`, with one comment line saying why
(the kit's pill is a column that does not stretch its line, so the indicator's width has to be passed down). No
component, test, kit or guide file changed; no test added (the finding says not to add a layout test).
**Measured (WebKit 27.2, Playwright's build 2336; scratch page outside the repo that links the repo's own `kit.css`
and `manager.css`; global `border-box`; a 1 000 px flex row, "Who's shooting?" before, a 10 px dot after; system
font).** Indicator right edge 469 in the long rows, camera dot at 477.

| Text | Pill right edge before → after | Ellipsis before → after |
|---|---|---|
| `Tracking · PSMT-` + 55 × `X` (60-character SKU) | 704 → **469** | no → **yes** |
| the same + ` · Manager can't tell which item` | 880 → **469** | no → **yes** |
| `Starting Manager… time tracking starts when it is ready` (spinner, detail `Starting the database`) | 475 → **469** | no → **yes** |
| the 60-character SKU in a 300 px row (the indicator shrinks to 202 px) | 655 → **282** (= the indicator's edge) | no → **yes** |
| `Tracking · PSMT-01`; `… · Manager can't tell which item`; `Tracking was stopped in Manager` + Continue; `Manager couldn't start` + Try again + detail; `Time tracking off` (link); `Time tracking unavailable` + Settings | unchanged (269, 447, 349, 288, 255, 303) | not needed |

Every row is one line (pill height 23 px throughout). The built stylesheet (`dist/assets/main-*.css`) carries the rule.
**Judgment calls.** None beyond the comment line. **Divergences.** None.
**Observations for the reviewer.**
- *The waking sentence is now always cut by a few pixels.* Its full width is 312 px of text in the system font; with
  the spinner and the pill's padding it needs about 346 px, 6 px more than the indicator's 340 px (Assumption 8), so its
  last letters give way to the ellipsis (text box 306 px for 312 px of text), with the full sentence as the `title`. Before the fix the same 6 px spilled out of the box.
  This is the outcome the finding measured and asked for; widening the 340 px is outside this fix's perimeter.
- *The font.* The app's font is Archivo, loaded from Google Fonts, and falls back to the system font. Like the r1
  probe, this measurement used the system font (Archivo is not installed on this Mac and the probe made no network
  call). Widths in Archivo differ by some pixels; the clamping does not depend on the font.
- *Not looked at by eye in the running app* (no `tauri dev` run in this session).
**Checks (the plan's Closing gate, once, one after the other, on `60812352` + this one-file diff).**
`npm run build` green (vite's chunk-size warning only); `npm run typecheck` green; `npm test` 303 files / 2 173 tests
passed (the `p33_split_grid` flake did not appear). No cargo command (no Rust file changed).

### 2026-12-12 — re-review r2 (opus): APPROVED_WITH_NOTES
**Perimeter.** `git show --stat 617f1bfd`: `apps/desktop/src/features/manager/manager.css` (+2), the fix handoff, this
plan (Tracker line, Review log). Exactly F1's allowed files. `6c454f1a` adds only the re-review prompt.
**F1 resolved.** The rule is the correction verbatim (`.mg-indicator .sk-status, .mg-indicator .sk-status-line
{ max-width: 100%; }`). Variation run by the reviewer (Playwright 1.65.1, WebKit 27.2, a scratch page linking the
repo's own `kit.css` and `manager.css` at `617f1bfd`): rows A–I at 1 000 px reproduce the fix's table (60-character SKU
and waking sentence: pill right 469 = indicator right, ellipsis yes, camera-dot stand-in at 477; short and action
states unchanged); added a 260 px row for C, F, G, H, I and SKU+Continue: every pill ends at the indicator's edge with
an ellipsis, one line (23 px).
**Checks.** `npx vitest run src/features/manager` 6 files / 41 green; `npm run typecheck` green (both run as the prompt
directs; code tree identical to the fix's stamp, which stands: build green, `npm test` 303 files / 2 173 tests). No Rust
changed, so no cargo command.
**Triage.** No blocking item remains, so no MUST.
**Notes** (`backlog_manager/MG5_time_indicator.md`): the waking sentence is always cut by its last few letters at
340 px (owner look question); in the 260 px probe row the `Continue` / `Try again` / `Settings` buttons end 72–77 px
past the indicator (not made worse by the fix, and not shown reachable at the 1 100 px minimum window).
