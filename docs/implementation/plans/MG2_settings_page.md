---
phase: MG2_settings_page
title: Settings → Manager — a page in the Settings shell composed from the kit (addresses, the masked key, Test connection, photographers, the pause reason, the switch, idle minutes); two new generic kit parts (status pill, secret field); the header's "Who's shooting?" picker
difficulty: normal
projection: no
depends_on: [MG1_connection]
blocked_on: none
implementer: fable
---
# MG2 — Settings → Manager and "Who's shooting?" (book `09D` §4, card 1, card 7; master plan §4.6, §4.9)

**Tracker:** APPROVED (2026-12-11, opus, review r1 APPROVED_WITH_NOTES: perimeter = the 25 declared paths over `e182f23d^..7e22055a` + close commit; Review mode green (vitest 88 files / 578 tests, typecheck); implementer's closing stamp stands; all 24 rows have a boundary test that fails on a wrong outcome; H1–H8 hold, no component receives a key value, kit parts name nothing of Manager; no assumption contradicts 09D; 7 backlog notes in `backlog_manager/MG2_settings_page.md`; handoff_MG2_settings_page_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The owner connects Session Manager to Manager: **Settings → Manager**, a page inside the Settings shell (08E), built
only from the Settings kit, minimal and modern (card 7: no Claude Design). Two parts the kit lacks are added **to the
kit**, generic, each with its own test: a **status pill** and a **masked secret field**. The header gains the
**"Who's shooting?"** picker (card 1), remembered across launches.
**Not here:** the time indicator (MG5); held completions on the page (MG8); any backend change beyond reading MG1's
commands (none expected; a missing DTO field is an Assumption and a declared addition).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG2·C<n>(<row>)`. Tests are named after their row (`mg2_c3a_<slug>`).
- **Open details:** book `09D` §4, card 1, card 7; `master_plan_manager.md` §4.6, §4.9, §6 (D4, D7);
  `master_plan_settings.md` §4.1, §5 KT, SH, LY, UD; the kit's README if present; then the smallest option. Record each
  under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared re-derivations**:
  `apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx` — the category lists at `ALL` (line ~38) and
  in `va1_c13a` (line ~69) gain `'Manager'` after `'Pricing'` (same assertions, one more name); any header test that
  counts the header's buttons gains the picker.
- **Never in the suite:** the network. Window tests mock `@/services/work` (as the Settings tests mock their services).
- **Test homes:** kit rows `apps/desktop/src/components/settings-kit/__tests__/mg2_kit.test.tsx`; page rows
  `apps/desktop/src/features/manager/__tests__/mg2_settings_page.test.tsx`; header rows
  `apps/desktop/src/features/manager/__tests__/mg2_picker.test.tsx`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG2_settings_page.md`.
- **Implementer:** `fable` (Claude Fable). Look: the kit's parts and `tokens.css` only; no new colour, radius or
  shadow literal; no page-local button, switch, select or pill style (KT.1).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Kit: `StatusPill`, `SecretField` (generic, exported, own tests) | 2 | 6 | yes (kit) |
| U2 | Settings → Manager page in the shell | 5 | 13 | yes (features/manager, features/settings, query keys/reads) |
| U3 | Header "Who's shooting?" picker; guide | 3 | 5 | yes (features/shell, features/manager, guide) |
| **Total** | | **10** | **24** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.6 (MG1 commands and DTOs), §4.9 (texts), §6 D4, D7; `master_plan_settings.md` §5 KT, SH.
- Book `09D` §4, §16 cards 1 and 7.
- Code: `apps/desktop/src/components/settings-kit/{index.ts, kit.css, buttons.tsx, FormGrid.tsx, PageHeader.tsx,
  ItemList.tsx, QuietSelect.tsx, FieldSelect.tsx, Switch.tsx, SaveStatus.tsx, useSaveStatus.ts, Dialog.tsx}`,
  `__tests__/va1_shell.test.tsx`; `apps/desktop/src/features/settings/{SettingsPage.tsx (LegacyPages slot ~60, the
  Dimensions pages ~61), categories.tsx (CATEGORIES, levelOne), SettingsNav.tsx (SettingsSection, openSettingsSection,
  SETTINGS_SECTION_EVENT), PricingSection.tsx (a key field today)}`; `apps/desktop/src/features/shell/Header.tsx`
  (the two header variants ~190 and ~223); `apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts}`;
  `apps/desktop/src/services/work.ts` (MG1).

## What planning found (verified, 2026-12-11)
- Settings' redesigned pages are mounted in `SettingsPage.tsx` beside the legacy slot (Dimensions is the pattern);
  a new category needs an id in `SettingsSection`, an entry in `CATEGORIES` and a page branch.
- `va1_shell.test.tsx` pins the category list twice (with and without research): declared re-derivation above.
- The header has two variants (session page, Sessions page); both get the picker.
- The kit has no pill and no masked field; Pricing's key field is page-local today (not reused; the new kit part is
  generic so Pricing may adopt it later — not in this milestone).

## Unit 1 — Kit: status pill and secret field

**Unit id:** `MG2·U1` · **Rows:** MG2·C1–C2 · **Changes app files:** yes

### Goal
`StatusPill` (`tone: 'neutral' | 'ok' | 'warn' | 'error' | 'busy'`, `children`, optional `action: { label, onClick }`,
optional `detail` line) and `SecretField` (`stored: boolean`, `onSave(value)`, `onRemove()`, `label`; shows `••••••••`
when stored, never the value; `Replace key` opens an input of `type="password"`, Enter or Save submits, Esc cancels;
`Remove key` asks through the kit `Dialog`), both in the kit, exported from `index.ts`, styled in `kit.css` with tokens.

### Files
New: `apps/desktop/src/components/settings-kit/{StatusPill.tsx, SecretField.tsx}`,
`__tests__/mg2_kit.test.tsx`. Edited: `index.ts`, `kit.css`.

### Core mechanisms
- `SecretField` never renders or keeps a stored value (it has none: the window never receives the key, MC-MG16) — C2.

### Criteria (2 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG2·C1(a) | the pill's tones | render `<StatusPill tone="ok">Connected</StatusPill>`, `tone="busy"`, `tone="error"` | `role="status"`; text `Connected`; `data-tone` `ok`/`busy`/`error`; `busy` shows the kit's spinner | card 7, KT |
| MG2·C1(b) | the pill's action and detail | `action={{ label: 'Try again', onClick }}`, `detail="Starting the database"` | a button named `Try again` calls `onClick` once; the detail line renders under the text | card 7 |
| MG2·C2(a) | stored key shown masked | `<SecretField stored label="API key" …/>` | text `••••••••`; buttons `Replace key`, `Remove key`; no input element | 09D §4, MC-MG16 |
| MG2·C2(b) | entering a key | `stored={false}`: type `mk-1`, press Enter | `onSave('mk-1')` once; the input is `type="password"`; after save the input is cleared | 09D §4 |
| MG2·C2(c) | cancelling | `Replace key`, type `x`, Esc | `onSave` not called; back to the masked state | KT |
| MG2·C2(d) | removing | `Remove key`, confirm in the dialog | `onRemove()` once; cancel instead → not called | KT |

### Unit test commands
`cd apps/desktop && npx vitest run src/components/settings-kit` · `npm run typecheck`

## Unit 2 — Settings → Manager

**Unit id:** `MG2·U2` · **Rows:** MG2·C3–C7 · **Changes app files:** yes

### Goal
The `manager` category (label `Manager`, after `Pricing`) shows `ManagerPage`: `PageHeader` `Manager` with the
connection `StatusPill`; a `FormGrid` with `Server address`, `Wake address` (text fields, saved on blur/Enter through
`workSettingsSave`, refusals shown under the field), `API key` (`SecretField` → `workKeySet` / `workKeyClear`), a
`Test connection` button (`workTest`; the pill shows the answer); `Photographers` (`ItemList` of the chosen
photographers with `Remove`; `Add photographer` opens a `QuietSelect` of `workWorkers()` not yet chosen);
`Published-item work is booked as` (`FieldSelect` over `workPauseReasons(current ?? first photographer)`; stores id and
name); `Time tracking` (`Switch`; disabled with the hint `Needs a key, a photographer and a pause reason` until all
three exist); `Idle pause after` (number field, `minutes`, 1–120). `SaveStatus` in the header. The page reads
`workSettingsGet` through `lib/query` (`reads.workSettings()`, key `['work','settings']`); `work_changed` invalidates
`['work']`.

### Files
New: `apps/desktop/src/features/manager/{ManagerPage.tsx, manager.css (only layout, tokens), texts.ts (§4.9 page
texts)}`, `__tests__/mg2_settings_page.test.tsx`. Edited: `apps/desktop/src/features/settings/{SettingsNav.tsx
(SettingsSection gains 'manager'), categories.tsx, SettingsPage.tsx}`, `apps/desktop/src/lib/query/{keys.ts,
reads.ts, bridge.ts}`, `apps/desktop/src/services/events.ts` (`onWorkChanged`), `readGuard.ts` (`onWorkChanged` in
EVENT), the declared re-derivation.

### Core mechanisms
- The switch's precondition mirrors MG1·C15(b) (the backend refuses anyway) — C6.
- Lists are asked only when the page opens or `Add photographer` opens (never on a timer: wake §2.3) — C5.

### Criteria (5 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG2·C3(a) | the category | render `SettingsPage` (with research) | Level 1 lists `Manager` right after `Pricing`; clicking it shows the page title `Manager` | 09D §4, SH |
| MG2·C3(b) | not connected | settings with `key_stored: false` | pill `Not connected` (`neutral`); the switch disabled with `Needs a key, a photographer and a pause reason` | 09D §4 |
| MG2·C4(a) | addresses save | type `http://127.0.0.1:8765` in `Server address`, Enter | `workSettingsSave({ server: 'http://127.0.0.1:8765' })` once; `SaveStatus` `Saved` | 09D §4, AD.1 |
| MG2·C4(b) | a refused address | `workSettingsSave` rejects `Use an https address (http only for this Mac)` | the text under the field; the field keeps the typed value; `SaveStatus` `Not saved` | AD.1 |
| MG2·C4(c) | the key | `SecretField` save `mk-1` | `workKeySet('mk-1')` once; the page shows `••••••••`; the DOM never contains `mk-1` after the call resolves | MC-MG16 |
| MG2·C5(a) | Test connection answers | `workTest` resolves `connected`, `key_refused`, `not_ready`, `waking`, `network` (`detail` `Manager did not answer`) | pill `Connected` (ok), `Key refused` (error), `Manager is not ready yet` (warn), `Starting Manager…` (busy), `Network error: Manager did not answer` (error) | 09D §4 |
| MG2·C5(b) | adding a photographer | `workWorkers` → `[a, b]`, chosen `[a]`; `Add photographer`, pick `photographer-b` | the select offers only `photographer-b`; `workSettingsSave({ photographers: [a, b] })` | 09D §4 |
| MG2·C5(c) | lists asleep | `workWorkers` rejects `Manager is asleep · Test connection wakes it` | that text in place of the select; no retry until the button is pressed again | MC-MG15 §1, wake §2.3 |
| MG2·C6(a) | the pause reason | `workPauseReasons('wrk-a')` → `[{ id: 'rsn-photos', name: 'Product photos' }]`; choose it | `workSettingsSave({ pause_reason: { id: 'rsn-photos', name: 'Product photos' } })`; the field shows `Product photos` | 09D §4, contract §5.3 |
| MG2·C6(b) | the switch | key, photographer and reason present; toggle `Time tracking` | `workSettingsSave({ enabled: true })`; the switch on | 09D §4 |
| MG2·C7(a) | idle minutes | type `0`; type `25` | `0`: the field shows `Idle pause after must be 1 to 120 minutes` and nothing is saved; `25`: `workSettingsSave({ idle_minutes: 25 })` | MC-MG9 §2 |
| MG2·C7(b) | an off reason is shown | settings status carries `off: 'key_refused'` | under the pill: `Manager refused the key` | 09D §4 |
| MG2·C7(c) | the kit only | the rendered page | every button, switch, select and pill is a kit part (checked by their kit class names); no inline colour | card 7, KT.1 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/settings src/components/settings-kit src/lib/query`
· `npm run typecheck`

## Unit 3 — "Who's shooting?"

**Unit id:** `MG2·U3` · **Rows:** MG2·C8–C10 · **Changes app files:** yes

### Goal
`PhotographerPicker` in both header variants (before `CameraDot`): a kit `Menu` button labelled with the current
photographer's username, or `Who's shooting?` when none; items are the chosen photographers plus `Nobody`; picking calls
`workPhotographerSet`. Hidden when Settings → Manager has no photographers.

### Files
New: `apps/desktop/src/features/manager/PhotographerPicker.tsx`, `__tests__/mg2_picker.test.tsx`. Edited:
`apps/desktop/src/features/shell/Header.tsx`; guide files below.

### Criteria (3 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG2·C8(a) | nobody chosen | photographers `[a, b]`, `current: null` | header button `Who's shooting?`; menu items `photographer-a`, `photographer-b`, `Nobody` | card 1 |
| MG2·C8(b) | picking | choose `photographer-b` | `workPhotographerSet('wrk-b')` once; after `work_changed` the button reads `photographer-b` | card 1, D7 |
| MG2·C9(a) | remembered | settings `current: 'wrk-a'` at mount | button `photographer-a` (no call made) | card 1 |
| MG2·C9(b) | Nobody | choose `Nobody` | `workPhotographerSet(null)` | card 1 |
| MG2·C10(a) | absent without photographers | photographers `[]` | no picker in either header variant | 09D §1 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/shell` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
`cd apps/desktop && npm run build` · `npm run typecheck` · `npm test` (one after the other, never in the background,
never piped into `head`).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: `features/manager/` (the page, the picker), the kit's
  `StatusPill` and `SecretField`.
- `docs/guide/04_change_impact.md` §Settings kit and shell: the `manager` category row (`va1_shell` lists).
- `docs/guide/03_rules_and_principles.md` §Design and UX rules: a part the kit lacks is added to the kit (generic, own
  test), never page-local (card 7).

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/components/settings-kit src/features/manager
src/features/settings src/features/shell src/lib/query` · `npm run typecheck`. The implementer's closing stamp stands.
Also check by reading: no style literal outside tokens in `features/manager/`; `StatusPill` and `SecretField` name
nothing of Manager; no component receives a key value.

## Manual try-out (the narrative is built from this)
1. Terminal: `tools/manager_local/run.sh up`, then in another Terminal `tools/manager_local/run.sh key` (the test key is
   now on the clipboard).
2. Start the dev app on scratch data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`).
3. Settings → Manager: set **Server address** to `http://127.0.0.1:8765` and **Wake address** to
   `http://127.0.0.1:8766` (never leave the production wake address while testing locally). Paste the key into
   **API key**. Press **Test connection**: it says **Connected**.
4. **Add photographer**: `psm-test`, then `psm-test-2`. Choose **Product photos** as the pause reason. Switch
   **Time tracking** on.
5. Back on the Sessions page, the header shows **Who's shooting?**; pick `psm-test`. Quit and reopen: it still says
   `psm-test`.
6. In Settings → Manager, replace the key with `wrong` and press **Test connection**: **Key refused**. Paste the right
   key back.

## Review log

### Implement r1 (2026-12-11, Claude Fable, `pipeline-implementer`)
**Built.** U1 (`e182f23d`): the kit's `StatusPill` and `SecretField`, exported from `index.ts`, styled in `kit.css`
(tokens only; a small `.sk-spinner` beside the canvas one, same `sk-spin` keyframes). U2 (`edee640d`): the `manager`
category after Pricing; `features/manager/{ManagerPage.tsx, texts.ts, manager.css}`; `qk.workSettings()` /
`reads.workSettings()`; `onWorkChanged` (EVENT) and the bridge's `work_changed` → invalidate `['work']`. U3
(`7e22055a`): `PhotographerPicker` in both header variants before `CameraDot`; guide 02, 03, 04. No Rust file, no
binding and no DTO changed (MG1's commands were enough).

**Tests → rows.** One test per row, named after it: `mg2_kit.test.tsx` C1(a)–C2(d) (6); `mg2_settings_page.test.tsx`
C3(a)–C7(c) (13); `mg2_picker.test.tsx` C8(a)–C10(a) (5). No unit tests beyond the rows (the core mechanisms are
covered by C2, C5, C6). C8(b) makes the pick's own answer never arrive, so the button can only change through
`work_changed` and the bridge. C8(a) and C10(a) render the real `Header` in both variants.

**Assumptions (each the smallest option; the reviewer reads these).**
1. *The switch's precondition is "a photographer chosen as shooting", not "a photographer in the list".* The plan says
   the page mirrors MG1·C15(b); `WorkService::save` requires `current`. So with photographers added but nobody picked
   in the header, the switch stays disabled with `Needs a key, a photographer and a pause reason`. **This makes the
   plan's Manual try-out steps 4 and 5 run in the wrong order** (step 4 switches tracking on before step 5 picks who
   is shooting). The handoff's try-out puts the header pick first. Adding a photographer does not pick them (C5(b)'s
   exact patch is `{ photographers }`); whether the first photographer added should become the one shooting is left
   to the orchestrator (card 1 says "picked once" in the header).
2. *Two pill texts §4.9 does not list.* `configured` (a key is stored, no test answered since) shows `Not tested yet`
   (neutral); while a test runs the pill shows `Testing…` (busy).
3. *Off reasons.* `status.off` `key_refused`, `worker_refused`, `reason_refused`, `invalid_request` map to §4.9's
   texts under the pill (the pill's `detail`); `worker_refused` shows `Manager does not know this photographer` (the
   DTO has one worker code for §4.9's two worker texts; `worker_unknown` / `worker_not_allowed` are mapped too in case
   MG3 splits it). `disabled` and `not_configured` show nothing there (the switch and its hint say it).
4. *When the pause reasons are asked.* When the page opens, and again when the photographer they belong to
   (`current ?? first`) changes, when the key appears, and after a Test connection that answered `connected`. Each is
   a person's step; never a timer. A refused list shows the Mac's text under the field; the stored reason stays shown.
5. *Texts the plan does not give:* `Add a photographer first`, `Not connected` (reason field with no list to ask),
   `Manager has no pause reason for this photographer`, `Every photographer in Manager is already here`, the add
   row's `Cancel`, the select's accessible name `Photographer to add`, the remove dialog `Remove the API key?` with
   `Cancel` / `Remove`, the secret field's `Save` / `Cancel`, the picker's failure toast `Could not change who's
   shooting: <message>`.
6. *`Test connection` is a `QuietButton` in the page header* beside the pill (the page has no `PrimaryButton`). It is
   disabled without a key (the Mac refuses `Not connected`).
7. *Text inputs are `components/ui/input`* (as `MeasurementsPage`): the kit has no text input part and KT.1 does not
   list one. Addresses and idle minutes save on Enter and on leaving the field (no typing-pause save: the plan says
   blur/Enter). Idle minutes are checked in the window first (digits, 1–120); the Mac checks again.
8. *`StatusPill`'s `detail` sits outside the `role="status"` element*, so the pill's announced text is exactly its
   label. *`SecretField`* takes an optional `id` (the `FormGrid` label) and `disabled`; an empty key is not sent.
9. *The picker* writes its answer to the kept settings at once and also follows `work_changed`; while a photographer
   is chosen the menu carries the caption `Who's shooting?`.
10. Tracker actor written as `fable` (the prompt's template says `codex`; this session ran on Claude Fable as the
    plan's `implementer: fable` directs).

**Deviations.**
- **An undeclared re-derivation:** `apps/desktop/src/features/settings/__tests__/t1_settings_drawer.test.tsx`
  (`t1_c5a`) pins the Level 1 list too; it gains `'Manager'` after `'Pricing'` (same assertion, one more name), exactly
  as the plan declares for `va1_shell`. Without it the category cannot be added with the suite green. For the
  coordinator: the plan's declared list missed this file.
- `va1_shell.test.tsx`: the two declared lists only.
- No header test counts buttons, so none changed.

**Not done / for the reviewer.**
- **Not tried in the running app.** Everything above is from vitest (jsdom has no layout). The page's look at
  924 × 640, the pill beside the title, the 148 px label column and the picker's place in the header are unseen.
- MG1's backlog note stands and is visible here: a save of another Settings page rebuilds the App and the pill falls
  back to `Not tested yet`.


### Review r1 (2026-12-11, Opus 5.5, `pipeline-reviewer`) — APPROVED_WITH_NOTES
**Gate.** Tracker read `IMPLEMENTED`; checkpoints `e182f23d`, `edee640d`, `7e22055a` and the close `023ccedf` in `git log`.
**Perimeter.** `git diff --stat e182f23d^ 7e22055a` = 25 paths, equal to the handoff's declared list (plan + handoff in
the close commit). The one path outside the plan's lists, `t1_settings_drawer.test.tsx`, is a disclosed re-derivation of
the same kind the plan declares (one name added to a pinned category list); accepted, noted as a plan lesson.
**Checks (Review mode, run once).** `npx vitest run src/components/settings-kit src/features/manager src/features/settings
src/features/shell src/lib/query` → 88 files, 578 tests passed; `npm run typecheck` clean. The implementer's closing
stamp (build, typecheck, `npm test` 298 / 2149) stands.
**Verified correct (by reading the production code, then the row's test).**
- C1–C2: `StatusPill` is the `role="status"` element with `data-tone`, the spinner only for `busy`, `detail` outside the
  status; `SecretField` has no value prop, renders eight dots and no input when `stored`, a `type="password"` input
  otherwise, clears its draft before `onSave`, Esc cancels, `Remove key` goes through the kit `Dialog`. Each test pins
  the exact text, tone, call list or absence of an input, so a wrong outcome fails.
- C3–C7: the `manager` category sits after `pricing` in `CATEGORIES`; `SettingsPage` hides `LegacyPages` and mounts
  `ManagerPage`. The page reads `reads.workSettings()` (`['work','settings']`), saves each field with one exact patch,
  shows refusals under their field with the typed text kept, maps the five test answers to §4.9's texts and tones, asks
  the workers only on `Add photographer` and filters the chosen ones out, asks the reasons for `current ?? first`, gates
  the switch exactly as `WorkService::save` does (`key_stored && current && pause_reason`), checks idle 1–120 before
  sending, shows the off reason under the pill. Tests assert exact call lists (`toEqual([[patch]])`), exact texts and
  tones, and C7(c) counts all 10 buttons, both selects, the switch and the one pill against kit classes.
- C8–C10: `PhotographerPicker` is a kit `Menu` in both `Header` variants before `CameraDot`, items = photographers +
  `Nobody`, renders nothing without photographers; C8(b) never resolves the pick, so only the bridge's `work_changed`
  → `invalidateQueries(['work'])` can change the button. `onWorkChanged` is in `CLASSES.EVENT`.
- Review-mode reads: `features/manager/manager.css` is layout only (no colour, radius or shadow); the new `kit.css`
  rules use tokens and radii the kit already uses (`999px`, `50%`); `StatusPill` and `SecretField` name nothing of
  Manager; no component receives a key value (the page passes `stored={key_stored}` only).
- H1–H8: no external write beyond the settings the owner saves (Manager's lists are reads); no core, Tauri or Rust
  change; no live service in the suite (`@/services/work` mocked); fixture key `mk-1` is made-up.
- Guide 02, 03, 04 updated for the changed area.
**Assumptions.** None contradicts 09D. Assumption 1 (the switch needs a photographer *picked as shooting*) follows the
plan's mirror rule and MG1's backend; it reorders the try-out (narrative uses the handoff's order). Assumption 4 (reasons
also re-asked on a person's step: key added, photographer changed, a connected test) keeps "never on a timer".
**Notes (7, `backlog_manager/MG2_settings_page.md`).** Local `tested` copy can contradict a later status; the switch
hint does not point to the header pick; a refused field value is sent twice (Enter then blur); photographer rows are
dead buttons; plan missed the `t1_settings_drawer` re-derivation; "Nobody" in the header turns tracking off (MG1 note,
now one click away); never seen in the running app.
