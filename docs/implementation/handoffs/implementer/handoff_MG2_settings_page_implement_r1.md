---
plan: MG2_settings_page
role: implement
round: 1
state: DONE
date: 2026-12-11
actor: claude (fable, pipeline-implementer)
---
# Handoff: MG2_settings_page, implement r1

Gate: intention RATIFIED (book map header; 09D RATIFIED 2026-12-11); `depends_on: [MG1_connection]` Tracker APPROVED;
MG2 Tracker was `NOT_STARTED`. Three units built in order, one checkpoint each, closing gate green. **Not tried in the
running app** (vitest only; see "Not verified").

## ⚠ OWNER DECISIONS REQUIRED (0)
None. One thing for the orchestrator, not the owner: the plan's Manual try-out switches Time tracking on (step 4)
before anyone is picked in the header (step 5), and the Mac refuses that (Assumption 1). The try-out below is reordered.

## What was built
- **Settings → Manager.** A new category after Pricing. The page shows a connection pill beside its title, a
  `Test connection` button, the server and wake addresses, the API key (shown as eight dots once stored, with
  `Replace key` / `Remove key`), the list of photographers with `Add photographer` and `Remove`, the pause reason
  published-item work is booked as, the Time tracking switch and the idle pause in minutes. Every change saves by
  itself; the header says `Saved` or `Not saved` with `Retry`. A refused address or a bad idle value shows under its
  field and the typed text stays.
- **"Who's shooting?"** in the app header, on the Sessions page and inside a session, before the camera dot: a menu of
  the photographers from Settings → Manager, then `Nobody`. The button shows the photographer's username once picked.
  The Mac keeps the choice. It is hidden while Settings → Manager has no photographers.
- **Two new kit parts**, generic and exported: `StatusPill` and `SecretField`.
- Technical: `features/manager/` (new); `qk.workSettings()` = `['work','settings']`, `reads.workSettings()`;
  `onWorkChanged` (EVENT) and the bridge entry `work_changed` → `invalidateQueries({ queryKey: ['work'] })`;
  `SettingsSection` gains `'manager'`. No Rust file, binding or DTO changed.

## Tests → criterion rows
Every row has one test named after it; every test maps to one row (24 ↔ 24).

| Row | Test | File | Assertion is the row's shape? |
|---|---|---|---|
| C1(a) | `mg2_c1a_the_pill_tones` | `components/settings-kit/__tests__/mg2_kit.test.tsx` | yes: role, exact text, `data-tone` ×3, spinner only when busy |
| C1(b) | `mg2_c1b_the_pill_action_and_detail` | same | yes: one click → one call; detail after the pill's text |
| C2(a) | `mg2_c2a_a_stored_key_is_shown_masked` | same | yes |
| C2(b) | `mg2_c2b_entering_a_key` | same | yes: `onSave` calls `[['mk-1']]`, `type="password"`, input empty after |
| C2(c) | `mg2_c2c_cancelling` | same | yes |
| C2(d) | `mg2_c2d_removing` | same | yes: cancel → 0 calls, confirm → 1 |
| C3(a) | `mg2_c3a_the_category` | `features/manager/__tests__/mg2_settings_page.test.tsx` | yes: at `<SettingsPage />`, index of Manager = Pricing + 1, click → `h2` Manager |
| C3(b) | `mg2_c3b_not_connected` | same | yes |
| C4(a) | `mg2_c4a_addresses_save` | same | yes: calls equal `[[{ server }]]`, status `Saved` |
| C4(b) | `mg2_c4b_a_refused_address` | same | yes: text in the field's cell, value kept, `Not saved` |
| C4(c) | `mg2_c4c_the_key` | same | yes: `workKeySet` calls `[['mk-1']]`, dots shown, `mk-1` in no markup and no input value |
| C5(a) | `mg2_c5a_test_connection_answers` | same | yes: five answers, exact text and tone each |
| C5(b) | `mg2_c5b_adding_a_photographer` | same | yes: options `['photographer-b']`, save `[[{ photographers: [a, b] }]]` |
| C5(c) | `mg2_c5c_lists_asleep` | same | yes: text, no select, 1 call until the button is pressed again (then 2) |
| C6(a) | `mg2_c6a_the_pause_reason` | same | yes: `workPauseReasons` asked with `wrk-a`; exact patch; field shows the name |
| C6(b) | `mg2_c6b_the_switch` | same | yes: exact patch; `aria-checked="true"` |
| C7(a) | `mg2_c7a_idle_minutes` | same | yes: `0` → text, no save; `25` → exact patch |
| C7(b) | `mg2_c7b_an_off_reason_is_shown` | same | yes: under the pill, not inside it |
| C7(c) | `mg2_c7c_the_kit_only` | same | yes: all 10 buttons, the switch, both selects and the pill carry kit classes; no inline colour, background, border or shadow |
| C8(a) | `mg2_c8a_nobody_chosen` | `features/manager/__tests__/mg2_picker.test.tsx` | yes: at the real `<Header />`, both variants, before the camera dot; exact item list |
| C8(b) | `mg2_c8b_picking` | same | yes: one call `['wrk-b']`; the pick's answer never arrives, so the button changes only through `work_changed` |
| C9(a) | `mg2_c9a_remembered` | same | yes: no call |
| C9(b) | `mg2_c9b_nobody` | same | yes: calls `[[null]]` |
| C10(a) | `mg2_c10a_absent_without_photographers` | same | yes: both variants, after the settings answered |

Red baseline: not captured (the tests were written after each unit's code; flow.md has no mutation regime). Two real
reds seen and fixed while working: U1's `SecretField` wrapper and input shared one accessible name (fixed in the
part); U3's test press helper did not open the Radix menu in jsdom (fixed in the test, the kit tests' helper).

## Assumptions
1. **The switch needs a photographer *chosen as shooting*** (`current`), because the plan says it mirrors MG1·C15(b)
   and `WorkService::save` refuses otherwise. Adding a photographer does not choose them (C5(b)'s exact patch). So
   the plan's try-out steps 4 → 5 are in the wrong order. Whether the first photographer added should be chosen
   automatically is left open for the orchestrator.
2. Pill texts not in §4.9: `Not tested yet` (key stored, untested), `Testing…` (a test running).
3. Off reasons under the pill: `key_refused`, `worker_refused`, `reason_refused`, `invalid_request` → §4.9's texts;
   `worker_refused` → `Manager does not know this photographer` (one code, two texts in §4.9); `disabled` and
   `not_configured` show nothing there.
4. Pause reasons are asked when the page opens, when the photographer they belong to changes, when a key appears, and
   after a Test connection that connected. Never on a timer.
5. Small texts the plan does not give: `Add a photographer first`, `Not connected`, `Manager has no pause reason for
   this photographer`, `Every photographer in Manager is already here`, `Cancel`, `Save`, `Remove the API key?`,
   `Remove`, `Photographer to add` (accessible name), `Could not change who's shooting: <message>` (toast).
6. `Test connection` is a quiet button in the page header, disabled without a key.
7. Text inputs are `components/ui/input` (the kit has no text input; KT.1 does not list one). Save on Enter and blur.
8. `StatusPill`'s detail is outside the `role="status"` element. `SecretField` takes optional `id` and `disabled`.
9. The picker writes its answer at once and also follows `work_changed`.
10. Tracker actor `fable`, not the template's `codex`.

## Deviations
- **Undeclared re-derivation:** `features/settings/__tests__/t1_settings_drawer.test.tsx` (`t1_c5a`) also pins the
  category list; `'Manager'` added after `'Pricing'`. The plan declared only `va1_shell`. Unavoidable for a green suite.
- Nothing else outside the plan's file lists.

## Not verified
- The dev app was not started; the local Manager was not used. Layout at 924 × 640, the pill beside the title, the
  wider label column (148 px, `manager.css`) and the picker's place in the header have not been seen.
- No Rust command was run (no Rust file changed).

## Files changed (full write perimeter, `4baa7e71..HEAD`)
New: `apps/desktop/src/components/settings-kit/{StatusPill.tsx, SecretField.tsx, __tests__/mg2_kit.test.tsx}`;
`apps/desktop/src/features/manager/{ManagerPage.tsx, PhotographerPicker.tsx, texts.ts, manager.css,
__tests__/mg2_settings_page.test.tsx, __tests__/mg2_picker.test.tsx}`; this handoff.
Edited: `apps/desktop/src/components/settings-kit/{index.ts, kit.css, __tests__/va1_shell.test.tsx}`;
`apps/desktop/src/features/settings/{SettingsNav.tsx, categories.tsx, SettingsPage.tsx,
__tests__/t1_settings_drawer.test.tsx}`; `apps/desktop/src/features/shell/Header.tsx`;
`apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}`; `apps/desktop/src/services/events.ts`;
`docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`;
`docs/implementation/plans/MG2_settings_page.md` (Tracker line, Review log).
Mutation probes: none (regime off). Tool-recorded state: none (no archgraph in this repo).

## Checkpoint SHA
- U1 `e182f23d` · U2 `edee640d` · U3 `7e22055a` · close: the commit that contains this file (plan + handoff only).

## Stamp
Tree: `7e22055a`, `git status --porcelain` empty before and after. Run once, in order, from `apps/desktop`:
| Command | Result |
|---|---|
| `npm run build` | built (the existing chunk-size warning only) |
| `npm run typecheck` | clean |
| `npm test` | 298 files, 2149 tests passed, 0 failed |
`cargo test -p psm-desktop --lib` not run: no Rust file changed (master_plan_manager.md §8). Unit commands were run
after each unit (U1 6 files / 50 tests; U2 73 files / 496 tests; U3 16 files / 95 tests), each green with typecheck.
Pre-existing failures: none.

## Manual try-out (reordered: pick who is shooting before switching tracking on)
1. Terminal: `tools/manager_local/run.sh up`; in another Terminal `tools/manager_local/run.sh key` (the test key is on
   the clipboard).
2. `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`.
3. Settings → Manager. Set **Server address** to `http://127.0.0.1:8765` and **Wake address** to
   `http://127.0.0.1:8766`, pressing Enter after each. Paste the key into **API key**, Enter: eight dots. The pill says
   **Not tested yet**. Press **Test connection**: **Connected**.
4. **Add photographer**: choose `psm-test`; again, `psm-test-2`. Choose **Product photos** as the pause reason. The
   switch is still greyed with its hint.
5. Back on the Sessions page the header shows **Who's shooting?**; pick `psm-test`.
6. Settings → Manager again: switch **Time tracking** on.
7. Quit and reopen: the header still says `psm-test`.
8. Replace the key with `wrong`, **Test connection**: **Key refused**. Paste the right key back.
9. Type `0` in **Idle pause after**, Enter: the range text shows and nothing is saved.
