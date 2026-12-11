---
phase: VA1_kit_and_shell
title: The Settings kit, the Settings shell with every category inside it, the app-wide Assistant container, and the autosave/undo helpers — the design's shared parts built once in `components/settings-kit/`; Settings opens in the two-level nav with every page as before in the page slot; the Assistant is mounted once for the window and shows nothing until a page registers
difficulty: normal
projection: no
depends_on: [CR36_lines_across_and_sums]
blocked_on: none
implementer: fable
---
# VA1 — The Settings kit and shell (book `08E` VA-D1–VA-D4, MC-VA5, MC-VA6; §5 step 1)

**Tracker:** APPROVED (2026-12-09, opus: review r1 APPROVED_WITH_NOTES; perimeter = the declared paths over `b3e388da`…`43f8854b`; review-mode vitest 83 files / 607 tests + typecheck green (reviewer run, clean tree `7179cde6`); all 42 rows have a boundary test that fails on a wrong outcome; LY/KT/AS CSS read; legacy form, footer rule and leave guard moved unchanged; no assumption contradicts 08E; H1–H8 hold; 5 notes in `backlog_settings/VA1_kit_and_shell.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_settings.md` §5 **KT** (the kit), **SH** (the shell), **AS** (the Assistant container), **UD** (the
helpers, UD.1, UD.2, UD.6; their page callers come in VA2): (U1) the controls; (U2) the containers and the save/undo
helpers; (U3) the shell with every category in it, the Assistant mounted once, the guide.
**Not here:** any page redesign (Dimensions keeps its old section until VA2); a registration of the Assistant (VA4b is
the first; VA2's Measurements page registers none, VA-D6); a Level 2 config for a real category (VA2); a Rust change.

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `VA1·C<n>(<row>)`. Tests are named after their row (`va1_c1a_<slug>`).
- **Open details:** book `08E` §3 (VA-D1–VA-D4, VA-D18), §4 MC-VA5, MC-VA6; `master_plan_settings.md` §4.1, §4.2, §4.9,
  §5 KT, SH, LY, AS, UD; the design README (`claude_design/settings_views/design_handoff_settings_dimensions_views/
  README.md` "Read this first", "Screen layout", "Kit components", "Interactions" 1–13) and `SETTINGS_KIT.md`; then the
  smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared re-derivations** (each
  listed in the handoff):
  - `apps/desktop/src/features/settings/__tests__/c1_pricing_settings.test.tsx` (~16, ~40) and
    `w4_writer_settings.test.tsx` (~21, ~86) render the old `SettingsNav` component with `{active, showResearch,
    onSelect}`: they render the kit's `SettingsNav` with `items={levelOne(showResearch)}` instead (same assertions);
  - `apps/desktop/src/styles/globals.css`'s `.settings-nav` rules are replaced by `kit.css`'s (a test that reads a
    class name of the old nav, if any, is named in the handoff).
- **Test boundary:** the rendered component with Testing Library (`render`, `screen`, `fireEvent`/`userEvent`, as
  `t1_settings_drawer.test.tsx` does); Settings pages with their services mocked as `t1_settings_drawer.test.tsx` mocks
  them. No Rust test (no Rust file changes).
- **Layout (924 × 640)** is not a row (master plan §3): the reviewer reads the CSS against §5 LY; the owner checks it in
  the try-out.
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA1_kit_and_shell.md`.
- **Implementer:** Claude Fable (`implementer: fable`, owner 2026-12-09, VA-D20).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The controls: buttons, `QuietSelect`, `FieldSelect`, `Segmented`, `Switch`, `Menu`, `Disclosure`, `Dialog`, `FormGrid` (KT) | 7 | 13 | yes (new kit folder) |
| U2 | The containers and helpers: `PageHeader`, `UndoButton`, `SaveStatus`, `useSaveStatus`, `useUndoStack`, `ItemList`, `CanvasStage` (KT, UD.1, UD.2, UD.6) | 5 | 14 | yes (kit) |
| U3 | The shell: `SettingsNav` two levels, `SettingsShell`, every category in it; `Assistant` + `AssistantProvider` mounted once; the guide (SH, AS) | 5 | 15 | yes (settings, App, kit, styles, guide) |
| **Total** | | **17** | **42** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §7A, §10); `master_plan_settings.md` §3, §4.1, §4.2, §4.9, §5 KT, SH, LY, AS, UD.
- Book `08E` §1, §3 VA-D1–VA-D4, VA-D18, §4 MC-VA5, MC-VA6.
- Design: the README above (sections named in "Open details"), `SETTINGS_KIT.md`, `View Setup.dc.html` (the kit parts'
  markup and states), render `claude_design/settings_views/prototype_render_1320x771.png`.
- Code: `apps/desktop/src/App.tsx` (`withConversations` ~233, the Toaster ~259–262); `apps/desktop/src/features/settings/
  {SettingsPage.tsx, SettingsNav.tsx}`; `apps/desktop/src/features/shell/PageHeader.tsx` (the app header);
  `apps/desktop/src/components/ui/{button, dialog, select, toggle-group, popover}.tsx`; `apps/desktop/src/styles/
  {tokens.css, globals.css}` (`.settings-nav`); `apps/desktop/src/lib/{routes.ts (setLeaveGuard), keyboard.ts}`.
- Tests to copy from: `apps/desktop/src/features/settings/__tests__/{t1_settings_drawer, c1_pricing_settings,
  a28_test_feedback, p63_settings_save_and_style}.test.tsx`.

## What planning found (verified in code, 2026-12-09, `feature/corrections-e13`)
- **Settings is one form with every section mounted.** `SettingsPage.tsx` renders all sections inside one `<form>`; the
  active one is shown by `data-active` (CSS); the Save footer (`data-testid="settings-footer"`) is active only for
  Capture One, Camera, Export and previews, Shopify (~261); research-dependent sections render only with
  `saved.research` (~293–297). Tests (t1, c1, w4, cr1, a28, p63, id3) depend on this: the shell keeps the form and its
  sections as they are and only replaces the nav and the frame (SH.4).
- **The nav's button text is the category's label.** `t1_c5a` and others read `textContent` and accessible names of the
  nav's buttons: the kit's `›` must be CSS `::after` (KT.3).
- **`SettingsNav.tsx` is mocked by 7 test files** (`vi.mock('@/features/settings/SettingsNav', …)` in labels and
  conversations tests) and its helpers are imported by `LabelDialog.tsx`, `LabelsBox.tsx`, `ConversationsPanel.tsx`: the
  module stays with its helpers; only its component goes (master plan §4.2).
- **Two `PageHeader`s.** `features/shell/PageHeader.tsx` is the app's 56 px header (used by Settings and Health); the
  kit's `PageHeader` is the 52 px page header of a redesigned page. Different modules, aliased where both are imported.
- **The Toaster sits bottom-right** on every route (`App.tsx` ~259–262), where the Assistant goes (AS.1).
- **Radix is installed as the `radix-ui` umbrella (1.8.1)**: `Switch`, `DropdownMenu`, `Collapsible`, `ScrollArea`,
  `ToggleGroup` are exported; `components/ui/` has no switch or dropdown wrapper yet.
- **No browser runner**: vitest on jsdom only; layout is not measurable in a test (master plan §3).

## Unit 1 — The controls

**Unit id:** `VA1·U1` · **Rows:** VA1·C1–C7 · **Changes app files:** yes

### Goal
KT: the kit's controls, each one module, styled from tokens, accessible at the boundary of KT.4.

### Files
New: `apps/desktop/src/components/settings-kit/{index.ts, kit.css, buttons.tsx (QuietButton, PrimaryButton,
DangerTextButton), QuietSelect.tsx, FieldSelect.tsx, Segmented.tsx, Switch.tsx, Menu.tsx, Disclosure.tsx, Dialog.tsx,
FormGrid.tsx}`, `apps/desktop/src/components/settings-kit/__tests__/va1_controls.test.tsx`.

### Core mechanisms
None (rows at the rendered components).

### Ordered tasks
1. `kit.css`: the README's kit values (radii, hairlines, hover/selected fills, `--ai*`, `--danger*`, shadows, motion
   tokens); imported once by `index.ts`.
2. Buttons: native `<button type="button">` with the kit's class; `PrimaryButton` the filled one; `DangerTextButton` text
   in `--danger-700`.
3. `QuietSelect` / `FieldSelect`: on `components/ui/select` (Radix Select); props `{value, options: {value, label,
   leading?: ReactNode}[], onChange, 'aria-label', disabled?}`; `leading` drawn in the trigger and in each option
   (VA-D8 (a) uses it for shot photos in VA3b).
4. `Segmented` (KT.4), `Switch` (Radix `Switch`), `Menu` (Radix `DropdownMenu`; props `{trigger, items: {id, label,
   disabled?}[], onSelect(id), footnote?}`), `Disclosure` (Radix `Collapsible`), `Dialog` (`components/ui/dialog`
   restyled, 560 px, radius 14, props `{open, onOpenChange, title, children, footer}`), `FormGrid` (`{rows: {label, id,
   control}[]}`: a two-column grid, each label `htmlFor` its control).
5. Tests (C1–C7).

### Criteria (7 criteria, 13 rows)
Boundary: each control rendered alone in a test harness with `vi.fn()` callbacks.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA1·C1(a) | Segmented shows its value | `<Segmented aria-label="Drawn" value="outside" options={[{value:'across',label:'Across'},{value:'outside',label:'Outside'}]} />` | `getByRole('group', {name: 'Drawn'})` holds two buttons; `Outside` has `aria-pressed="true"`, `Across` `"false"` | KT.4, VA-D1 |
| VA1·C1(b) | Segmented changes | click `Across`; then click `Across` again after the value became `across` | `onChange` called once with `'across'`; the second click calls nothing | KT.4 |
| VA1·C2(a) | Switch | `<Switch label="Required" checked={false} />`; click it | `getByRole('switch', {name: 'Required'})` has `aria-checked="false"`; `onChange` called once with `true` | KT.4 |
| VA1·C3(a) | Menu opens and picks | `<Menu trigger="+ Add line" items={[Width, Depth]} footnote="Or just draw…" />`; click the trigger; click `Depth` | `getByRole('menu')` with two `menuitem`s and the footnote text; `onSelect` called once with Depth's id; the menu is gone | KT.4, VA-D10 |
| VA1·C3(b) | Menu closes on Esc | open; press Escape | no `menu` in the document; `onSelect` not called | VA-D18 |
| VA1·C3(c) | a disabled item | Width `disabled` | its `menuitem` has `aria-disabled="true"`; clicking it calls nothing | KT.4 |
| VA1·C4(a) | Disclosure | `<Disclosure label="Fine placement">body</Disclosure>`; click the button | before: `aria-expanded="false"`, `body` not visible; after: `"true"`, `body` visible | KT.4, VA-D11 |
| VA1·C5(a) | QuietSelect with leading images | options with `leading: <img alt="Shot 1" />`; value `1` | `getByRole('combobox', {name})` contains the `img` named `Shot 1` and the label; opening it lists each option with its image | KT.4, VA-D8 (a) |
| VA1·C5(b) | QuietSelect / FieldSelect change | choose the second option in each | `onChange` called once with that option's value, for each | KT.4 |
| VA1·C6(a) | Dialog | `<Dialog open title="New view" footer={<PrimaryButton>Create</PrimaryButton>}>…`; press Escape | `getByRole('dialog', {name: 'New view'})` with one button `Create`; Escape calls `onOpenChange(false)` once | KT.4, VA-D18 |
| VA1·C6(b) | buttons | render the three buttons, one `disabled` | each is a `button` with its text as its name; the disabled one has the `disabled` attribute and its `onClick` is not called on click | KT.1 |
| VA1·C7(a) | FormGrid labels its controls | rows Name (input), Required (`Switch`) | `getByLabelText('Name')` is the input; `getByRole('switch', {name: 'Required'})` found | KT.4, VA-D6 |
| VA1·C7(b) | the kit's one entry | `import * as kit from '@/components/settings-kit'` | exports every control of this unit by its §4.1 name | KT.1, VA-D1 |

### Unit test commands
`cd apps/desktop && npx vitest run src/components/settings-kit` · `npm run typecheck`

## Unit 2 — The containers and the save/undo helpers

**Unit id:** `VA1·U2` · **Rows:** VA1·C8–C12 · **Changes app files:** yes

### Goal
KT: `PageHeader` (inline title, slots, `PageHeader.Divider`), `ItemList`, `CanvasStage`; UD.1, UD.2, UD.6: `useSaveStatus`,
`SaveStatus`, `useUndoStack`, `UndoButton`, ⌘Z.

### Files
New: `apps/desktop/src/components/settings-kit/{PageHeader.tsx, SaveStatus.tsx, UndoButton.tsx, useSaveStatus.ts,
useUndoStack.ts, ItemList.tsx, CanvasStage.tsx}`, `…/__tests__/va1_containers.test.tsx`. Edited: `index.ts`, `kit.css`.

### Core mechanisms
- `useUndoStack` (UD.2: the 40-entry bound, the order, ⌘Z outside fields, a failed undo not pushed back) — C10, at the
  hook through a rendered `UndoButton`.
- `useSaveStatus` (UD.1: overlapping saves, failure, retry) — C9.

### Ordered tasks
1. `useSaveStatus` and `SaveStatus` (UD.1; texts §4.9; the dot colour by state, `--danger` only for `failed`).
2. `useUndoStack` and `UndoButton` (UD.2; the ⌘Z listener on `window`, removed on unmount; ignores events whose target is
   an `input`, `textarea`, `select` or `[contenteditable]`, and `shiftKey`).
3. `PageHeader` (`{title, onRename?, children}`; the title is a button showing the text; click → an input with the
   text; Enter / blur / 600 ms after the last keystroke → `onRename(trimmed)` when changed and not empty; Esc or empty →
   the saved text, no call; UD.6); `PageHeader.Divider`; `flex-wrap: wrap` (LY).
4. `ItemList` (`{title, count?, rows, selected, onSelect, add?: {label, onAdd} | ReactNode}`; row `{id, title, sub?, dot?:
   'confirmed'|'proposed'|'question'|'unplaced'|'thinking', mark?: string, ghost?: boolean, action?: {label, onClick}}`;
   rows are buttons with `aria-current="true"` when selected; the header reads `<title> · <count>`).
5. `CanvasStage` (`{state: 'empty'|'generating'|'failed'|'ready', hint?, title?, costLine?, reason?, onRetry?, tools?,
   children}`; container query sizing of LY; `tools` in the top-right slot).
6. Tests (C8–C12).

### Criteria (5 criteria, 14 rows)
Boundary: each part rendered in a harness; the hooks driven through a small test page that renders `SaveStatus` and
`UndoButton` (`vi.useFakeTimers()` where a delay is asserted).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA1·C8(a) | the title renames on Enter | `<PageHeader title="Front" onRename={fn} />`; click `Front`; type `Front view`; Enter | `fn` called once with `'Front view'`; the title shows `Front view` as a button again | UD.6, VA-D7 |
| VA1·C8(b) | Esc and empty revert | edit to `x`, Escape; edit to `   `, Enter | `fn` never called; the title shows `Front` both times | UD.6 |
| VA1·C8(c) | a pause saves | edit to `Fronts`, wait 600 ms (fake timers), then blur | `fn` called once with `'Fronts'` (at 600 ms), not again on blur | UD.6 |
| VA1·C9(a) | saving → saved | `track(p)` with `p` pending; resolve `p` | `Saving…` while pending; `Saved` after | UD.1, VA-D3 |
| VA1·C9(b) | two saves overlap | `track(p1)`, `track(p2)`; resolve `p1`; then `p2` | `Saving…` until `p2` resolves; then `Saved` | UD.1 |
| VA1·C9(c) | a failed save and retry | `track(p, retry)`; reject `p` with `'the shop is offline'`; click `Retry`; `retry` returns a resolving promise | after the rejection: `Not saved` and a `Retry` button; after the click `retry` called once, then `Saved` | UD.1, MC-VA6 ("a failed save shows in SaveStatus and leaves the edit on screen") |
| VA1·C10(a) | undo the last change | push `e1`, `e2`; click `UndoButton` | `e2.undo` called once, `e1.undo` not; the status reads `Undone`; the button still enabled | UD.2, VA-D3 |
| VA1·C10(b) | at most 40 | push 41 entries; click the button 41 times | entries 2–41's `undo` called, newest first, once each; entry 1's never; after 40 clicks the button is `disabled` | UD.2 ("≥ 40") |
| VA1·C10(c) | ⌘Z outside a field | push `e1`; keydown `{key: 'z', metaKey: true}` on `document.body`; push `e2`; the same keydown in an `input`; then with `shiftKey` | `e1.undo` called once; `e2.undo` not called by either later key | UD.2, VA-D18 |
| VA1·C10(d) | a failed undo | push `e1` whose undo rejects | status `Not saved`; the button `disabled` (`e1` not pushed back) | UD.2 |
| VA1·C10(e) | clear | push `e1`; `clear()` | the button `disabled`; ⌘Z calls nothing | UD.5 |
| VA1·C11(a) | ItemList | title `Lines`, count 3, rows A (`dot: 'proposed'`), B (selected), C (`ghost`, action `Restore`); click A; click C's `Restore` | the header text `Lines · 3`; B has `aria-current="true"`; `onSelect('A')` once; C's row has `data-ghost="true"`; its action calls its `onClick` once and not `onSelect` | KT.4, VA-D7, VA-D16 |
| VA1·C12(a) | CanvasStage states | `state="generating" title="Making the example drawing…" costLine="About 3¢"`; then `state="failed" reason="no image"` and click `Try again`; then `state="empty" hint="…"` | each state shows its exact texts; `Try again` calls `onRetry` once; `ready` renders its children and `tools` | KT.4, MC-VA1, VA-D9 |
| VA1·C12(b) | the kit's one entry | `import * as kit` | exports this unit's parts and hooks by their §4.1 names | KT.1 |

### Unit test commands
`cd apps/desktop && npx vitest run src/components/settings-kit` · `npm run typecheck`

## Unit 3 — The shell, the Assistant container, the guide

**Unit id:** `VA1·U3` · **Rows:** VA1·C13–C17 · **Changes app files:** yes

### Goal
SH: `SettingsNav` (two levels, data-driven), `SettingsShell`, `SettingsPage` rendering every category in it (old content
unchanged). AS: `AssistantProvider`, `registerAssistant` / `useAssistantRegistration`, `Assistant`, mounted once in
`App.tsx`.

### Files
New: `apps/desktop/src/components/settings-kit/{SettingsNav.tsx, SettingsShell.tsx, Assistant.tsx, AssistantProvider.tsx}`,
`apps/desktop/src/features/settings/{categories.tsx, LegacyPages.tsx}`, `…/settings-kit/__tests__/{va1_shell,
va1_assistant}.test.tsx`. Edited: `apps/desktop/src/features/settings/{SettingsPage.tsx, SettingsNav.tsx}` (component
removed, helpers kept), `apps/desktop/src/App.tsx` (the provider in `withConversations`; the Toaster's offset),
`apps/desktop/src/styles/globals.css` (`.settings-nav` rules removed), the kit's `index.ts`, `kit.css`; the two
re-derived tests; `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`.

### Core mechanisms
- The Assistant's aggregation over registrations (AS.3–AS.5: badge sum, the newest pill, the shown registration, open
  on selection change only) — C16, at the rendered provider with two registering test pages.

### Ordered tasks
1. `categories.tsx`: `CATEGORIES` (id, label, today's order), `levelOne(showResearch)`, `levelTwo(category, ctx)`
   returning `null` for every category in this milestone.
2. The kit's `SettingsNav` (SH.3, SH.6): the 200 % track, `data-level`, the CSS chevron, `‹ Settings`; Level 2 items.
3. `SettingsShell` (`{header, nav, children}`): the app header row, the nav column, the page slot (LY widths).
4. `SettingsPage`: the app header as today; `SettingsShell` with the kit's `SettingsNav` (`items={levelOne(
   Boolean(saved?.research))}`, `detail={levelTwo(…)}`); `LegacyPages` = today's form and sections moved unchanged
   (SH.4); the section state, `SETTINGS_SECTION_EVENT` listener, `takeRequestedSection`, leave guard unchanged.
5. `SettingsNav.tsx`: delete the component; keep the helpers and type. Re-derive `c1_pricing_settings` and
   `w4_writer_settings` (declared).
6. `AssistantProvider`, `useAssistant`, `registerAssistant`, `useAssistantRegistration`, `Assistant` (AS.1–AS.5; texts
   §4.9; Motion for open/fold with `--dur-med`); `App.tsx`: `withConversations` wraps its page in `AssistantProvider`
   and renders `<Assistant />` once; the Toaster's `offset` keeps toasts above the 48 px circle (bottom 80 px) on every
   route.
7. Guide (below); tests (C13–C17).

### Criteria (5 criteria, 15 rows)
Boundary: `<SettingsPage />` rendered as `t1_settings_drawer.test.tsx` renders it (services mocked, `saved.research` set
or not); the kit's `SettingsNav` with a test `detail`; the Assistant through `AssistantProvider` with test pages calling
`useAssistantRegistration`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA1·C13(a) | Level 1 lists every category | `<SettingsPage />` with research set up; then without | `navigation` `Settings sections` holds 13 buttons named, in order, `Capture One`, `Camera`, `Phone`, `Export and previews`, `Shopify`, `Pricing`, `Storage`, `Research`, `Writer`, `AI spending`, `Shooting templates`, `Dimensions`, `Illustrator`; `Capture One` has `aria-current="page"`; without research 9 (no Research, Writer, AI spending, Illustrator); each button's `textContent` equals its name | SH.2, KT.3, VA-D2 |
| VA1·C13(b) | an old page in the slot | click `Shopify`; then `Pricing` | the section `[data-section="shopify"]` has `data-active="true"` and every other `"false"`; `settings-footer` `data-active="true"`; after `Pricing`: the footer `"false"` | SH.4, VA-D2, VA-D3 ("Old pages keep their behaviour") |
| VA1·C13(c) | opened on a section | `openSettingsSection('pricing')` before render; then, rendered, `openSettingsSection('dimensions')` | starts on `Pricing` (`aria-current`); then `Dimensions` is current and `[data-section="dimensions"]` active | SH.5 |
| VA1·C14(a) | Level 2 drill-down | kit `SettingsNav` with `detail={title: 'Dimensions', items: [link Measurements count 6, group Views, rich Front / Shot 1 · Front, add + New view]}` | the nav has `data-level="2"`; a button `Settings` (the back control, text `‹ Settings`); `Measurements` with `6`; the group label `Views`; a button whose text holds `Front` and `Shot 1 · Front`; `+ New view` | SH.3, SH.6, VA-D5 |
| VA1·C14(b) | Level 2 actions | click `Measurements`, the `Front` row, `+ New view`, `‹ Settings` | each item's `onSelect` called once; `onBack` called once | SH.3 |
| VA1·C14(c) | the scope picker | `detail.scope = {label: 'Item type', value: 'table', options: [table, chest]}`; choose `chest` | `combobox` `Item type` shows `table`; `scope.onChange('chest')` called once | SH.6, VA-D5 |
| VA1·C14(d) | back to Level 1 | rerender with `detail={null}` | `data-level="1"`; the Level 1 buttons present | SH.3 |
| VA1·C15(a) | no registration, no Assistant | `AssistantProvider` + `Assistant` with no page registered | no element named `Assistant` in the document | AS.3, VA-D4 (card 2) |
| VA1·C15(b) | mounted once | two test pages each registering, under one provider | exactly one button named `Assistant` (`getAllByRole` length 1) | AS.1, MC-VA5 |
| VA1·C16(a) | badge and pill | page P1 pending `[{id:'1', name:'Leg gap', state:'question', at: 1}]`; page P2 pending `[{id:'2', name:'Width', state:'proposed', at: 2}, {id:'3', name:'Depth', state:'unplaced', at: 0}]` | the badge reads `3`; the pill reads `Width` and `has a proposal`; the card is not open | AS.3, MC-VA5, VA-D4 |
| VA1·C16(b) | the pill selects on its page | click the pill | the card is open; P2's `select` called once with `'2'`; P1's not | AS.3 ("opening on a pill selects its item on its page") |
| VA1·C16(c) | never forced open | P2 changes its pending list (adds an item) | the card stays folded; the badge reads `4` | AS.5, VA-D4 ("It never forces itself open") |
| VA1·C16(d) | open on selection, fold | P2's `selection` becomes `'2'`; then click `–`; then select again `'2'` (unchanged) | open with the header `✦ Assistant`, P2's `contextLabel`, `renderSubject('2')` and `renderBody('2')`; after `–` folded; the unchanged selection does not reopen | AS.4, AS.5 |
| VA1·C16(e) | unavailable and empty | P2 `unavailable: "Assistant is off · you're offline. Everything still works by hand."`, `selection: null`; click the circle | the circle has `data-unavailable="true"`; the open card's body shows that text, not `emptyText` | AS.3, AS.4, VA-D17 |
| VA1·C17(a) | unregister | unmount P2 | the badge reads `1` (P1's); the pill reads `Leg gap` and `needs your answer`; unmount P1: no `Assistant` | AS.2, MC-VA5 ("Pages unregister when left") |

### Unit test commands
`cd apps/desktop && npx vitest run src/components/settings-kit src/features/settings src/features/labels src/features/conversations` ·
`npm run typecheck`

## Closing gate (once, after the last unit; master_plan_settings.md §3)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`. (No Rust file changes in this milestone; if one has to, the full gate of master plan
§8 runs and the handoff says why.)

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure (`apps/desktop/src`): a paragraph **Settings kit and shell
  (VA1)** — `components/settings-kit/` (the §4.1 parts; `kit.css`), `features/settings/{categories.tsx,
  LegacyPages.tsx}`, `SettingsPage` → `SettingsShell` + the kit's `SettingsNav` (Level 1 / Level 2 configs), the old
  pages in the slot; `AssistantProvider` and `Assistant` mounted once in `App.tsx` `withConversations`; registration
  (`useAssistantRegistration`); `useSaveStatus`, `useUndoStack`.
- `docs/guide/03_rules_and_principles.md` §Design and UX rules: the kit rules — a Settings page composes the kit and
  defines no variant of its parts; one primary per context; redesigned pages have no Save button (always saved, ⌘Z);
  the Assistant is mounted once and only pages that register show it.
- `docs/guide/04_change_impact.md` §Backend ↔ frontend contract (or a new §Settings kit and shell): **Settings
  category or kit part ↔ the shell and tests** — a new category: `CATEGORIES`, `levelTwo`, `SettingsSection`
  (`SettingsNav.tsx`), `LegacyPages` or its page; a kit part's change reaches every redesigned page; `openSettingsSection`
  callers (`LabelDialog.tsx`, `LabelsBox.tsx`, `ConversationsPanel.tsx`); tests `npx vitest run src/components/
  settings-kit src/features/settings`.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/components/settings-kit src/features/settings
src/features/labels src/features/conversations src/lib/query` · `npm run typecheck`. The implementer's full-suite stamp
stands. Only B1–B4 block. Also check, by reading:
- LY at 924 × 640: `kit.css` (and the shell's styles) declare the nav `clamp(190px, 17vw, 230px)`, the main column
  `flex: 1; min-width: 0`, the page header `flex-wrap: wrap`, no fixed width above LY's values, no `overflow-x: scroll`
  on a page column; the legacy pages' slot is full width (no side panel).
- `grep -rn "AssistantProvider" apps/desktop/src/App.tsx` finds one mount; `<Assistant` rendered once.
- No page module under `features/settings/` defines a button, select, switch or menu style of its own for the shell
  (KT.1); the nav chevron is CSS (KT.3).
- `SettingsPage`'s form, sections, footer rule and leave guard are unchanged in behaviour (diff read).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data (no cost).
1. Open Settings: the left column lists every category as before; each opens its page as before (Capture One, Camera,
   Shopify keep the Save button at the bottom; the others save by themselves as today).
2. Make the window as small as it goes (about 924 × 640): nothing is cut off at the right; the pages scroll down, not
   sideways.
3. Labels → a label's "Pricing settings" link (or the conversations panel's) still opens Settings on Pricing.
4. No round Assistant button shows anywhere yet (no page uses it until VA4b).
5. Change a Shopify value, then click Health: the "unsaved changes" question still appears.

## Review log

### 2026-12-09 — implement r1 (Claude Fable, `implementer: fable`; tracker actor written `codex` as the prompt asks)
- **Built.** U1 (`b3e388da`): the kit's controls in `components/settings-kit/` — `QuietButton`, `PrimaryButton`,
  `DangerTextButton`, `QuietSelect`, `FieldSelect`, `Segmented`, `Switch`, `Menu`, `Disclosure`, `Dialog`, `FormGrid`,
  `kit.css`, `index.ts`. U2 (`0c7c8484`): `PageHeader` (+ `.Divider`), `SaveStatus`, `UndoButton`, `useSaveStatus`,
  `useUndoStack`, `ItemList`, `CanvasStage`. U3 (this checkpoint): the kit's `SettingsNav` (two levels) and
  `SettingsShell`; `features/settings/{categories.tsx, LegacyPages.tsx}`; `SettingsPage` renders the shell with every
  category's old page in the slot; the old `SettingsNav` component deleted (helpers kept); `AssistantProvider`,
  `registerAssistant`, `useAssistantRegistration`, `useAssistant`, `Assistant`, mounted once in `App.tsx`
  `withConversations`; the Toaster 80 px from the bottom on every route; `.settings-nav` rules removed; the guide.
- **Tests.** 42 rows → 42 tests: `va1_controls` (13), `va1_containers` (14), `va1_shell` (7), `va1_assistant` (8).
  Unit command: 81 files, 584 tests green. Closing gate, once: `npm run build` ok · `npm run typecheck` ok · `npm test`
  281 files, 2018 tests, all passed. No Rust file changed.
- **Declared re-derivations.** `c1_pricing_settings.test.tsx` (`c1_c20a`) and `w4_writer_settings.test.tsx` (`w4_c6a`)
  render the kit's `SettingsNav` with `items={levelOne(…)}` and `detail={null}`; same assertions. No test read a class
  name of the old nav.
- **Assumptions (each the smallest option; say the word to change one).**
  1. *The shell's props win over SH.1's "owns the routing state".* The plan's task 3 gives `SettingsShell {header, nav,
     children}` and task 4 keeps the section state in `SettingsPage`; the shell is the frame only. `subPage` and
     `params` arrive with the first Level 2 (VA2).
  2. *`LegacyPages` owns the old form's state* (settings, saved, Save, the camera login, the leave guard and its
     dialog), moved with the form unchanged; `SettingsPage` keeps the section state, the `SETTINGS_SECTION_EVENT`
     listener and `takeRequestedSection`, and reads the same kept settings answer for the loading state and the
     research flag (`page.data.research`, the value `saved.research` was set from). `STYLES_UNREADABLE` and
     `DRAWINGS_KEY_REFUSED` are re-exported from `SettingsPage` (tests import them there).
  3. *`useUndoStack(save)` takes the page's save status* (UD.2 "runs it through `track`"); `track` has a third
     argument (`'saved' | 'undone'`) for the word shown after it answers. A failed undo shows `Not saved` with no
     `Retry` (the entry is dropped, UD.2); `Retry` shows only for a failed save that gave a `retry`.
  4. *Overlapping saves are one batch:* `Saving…` until the last answers, `Not saved` if any of them failed (Retry =
     the last failed one's); a save started after that begins a new batch.
  5. *`SaveStatus` takes `save` (the hook's result), `UndoButton` takes `stack`.* `PageHeader` has a `source` slot
     (the left-hand quiet select of the design) besides `children` (the right-hand group); the title's field is named
     `Name`. A title shows what was last saved from it at once and follows the `title` prop when the page changes it.
  6. *`Switch`'s `label` is optional* (inside a `FormGrid` row the row's label names it, through `id`); selects and
     `Segmented` accept an `id` for the same reason. `Menu` also takes `caption`, `disabled`, `align`.
  7. *`ItemList`: the ghost flag is on the row's button* (`data-ghost`), the action is a sibling button (a button
     cannot hold a button). Reorder arrows and `×` of the design are not in the plan's row shape and are not built.
  8. *`CanvasStage` shows `children` and `tools` only when `ready`*, the hint when `ready` or `empty`; the reason is
     shown as given (the page words it, §4.9). The 1080 px wide variant is a CSS variable (`--sk-canvas-max`), no prop.
  9. *The Assistant's state is one per window* (a module-level store the provider hands down), so `registerAssistant`
     works from outside React as MC-VA5 writes it; `useAssistantRegistration(page, null)` registers nothing (for a
     page whose assistant is not built yet). An update keeps a page's place; "most recently registered" is by mount.
  10. *First sight of a page opens nothing* (AS.5 "changes to"): a page that mounts with a selection does not open the
      card; the circle opens it too (C16(e)); when the last page unregisters the card is folded for the next one.
  11. *Esc folds the open card before anything behind it* (capture phase, stopped there) unless a menu, a select's
      list or a dialog is open; the card is a `region` named `Assistant`, the minimise button is named `Minimise`
      (text `–`).
  12. *The pill shows whenever the Assistant is folded and something waits* (not only at the moment a job finishes).
  13. *Dark theme:* the design gives light values only; `kit.css` adds dark values for the kit's fills (`--sk-*`).
  14. *The legacy slot* keeps the old pages' own widths (the form's `max-w-xl`) with a 32 px side padding; the old
      centred 900 px column and `.settings-layout` are gone (dead with the old nav, removed with `.settings-nav`).
  15. *Toasts sit 80 px from the bottom on every route*, also while no Assistant shows (plan task 6).
  16. *The Level 2 title is a heading* (`h2`), the back row a button named `Settings` with the `‹` hidden from names.
- **Deviations.** None from the file perimeter. `QuietSelect.tsx` also exports the shared `KitSelect` that
  `FieldSelect.tsx` wraps (one select, two looks; no extra module). `.settings-layout` and the old nav's media query
  were removed together with the `.settings-nav` rules (same block, dead). `features/settings/SettingsNav.tsx` lost its
  `sections` list (it moved to `CATEGORIES`).
- **For the reviewer.** (a) jsdom has no `PointerEvent`: the Menu tests press the trigger with a `MouseEvent` of type
  `pointerdown` (Radix opens a menu on the press). (b) A select option with a leading image is named by the image's
  `alt` plus its label (`Shot 2 Shot 2 · Side`); callers that want the label alone give the image an empty `alt`.
  (c) **Nothing was looked at in a real window by this session** (no browser runner; the Tauri app was not started):
  the CSS of LY, the slide, the dark values and the Assistant's look are unverified by eye — the try-out is the check.
  (d) While the Assistant's card is open, Esc folds it first; a second Esc goes back as before.

### 2026-12-09 — review r1 (opus, `pipeline-reviewer`): APPROVED_WITH_NOTES
- **Gate.** Tracker `IMPLEMENTED`; checkpoints `b3e388da` (U1), `0c7c8484` (U2), `3c6bf70a` (U3), `43f8854b` (close) in
  `git log` on `feature/settings-kit`.
- **Perimeter.** `git show --stat` per checkpoint = the handoff's Files changed exactly (U1 12, U2 10, U3 20 paths,
  close = the handoff). The two declared re-derivations (`c1_c20a`, `w4_c6a`) change only the render line and the
  import (same assertions). Disclosed: `KitSelect` in `QuietSelect.tsx`; `.settings-layout` and the old nav's media
  query removed with `.settings-nav` (dead once the old nav is gone; `.settings-panes` kept).
- **Checks (Review mode, once, clean tree `7179cde6`).** `npx vitest run src/components/settings-kit src/features/settings
  src/features/labels src/features/conversations src/lib/query` 83 files / 607 tests passed · `npm run typecheck` ok.
  The implementer's closing stamp (build, typecheck, `npm test` 281 / 2018 on `3c6bf70a`'s code) stands.
- **Verified correct (production read, then its test).** C1 `Segmented` (`role=group`, `aria-pressed`, own value calls
  nothing) · C2 Radix `Switch` named by its label · C3 Radix `DropdownMenu`, footnote, Esc, disabled item · C4
  `Collapsible` · C5 one `KitSelect` behind both selects, `leading` in trigger and options · C6 `ui/dialog` restyled,
  Esc → `onOpenChange(false)`; native buttons, disabled not called · C7 `FormGrid` `htmlFor`; the kit's exports · C8
  title: Enter / 600 ms pause / blur save once (`savedRef` stops the blur re-save), Esc and blank revert · C9 one batch
  per overlap, `Saving…` until the last answers, `Not saved` + `Retry` re-tracks · C10 40-entry bound (shift drops the
  oldest), newest first, failed undo not pushed back, ⌘Z skips fields and shift, `clear` · C11 rows as buttons,
  `aria-current`, `data-ghost`, the action a sibling button · C12 the four states · C13 `SettingsPage` → `SettingsShell` +
  kit `SettingsNav` (`levelOne(page.data.research)`, 13/9 in today's order, CSS `›`), `LegacyPages` = the old form,
  sections, footer list, leave guard and dialog moved verbatim (diffed against `b3e388da^`), the section event and
  `takeRequestedSection` kept · C14 Level 2 config (`data-level`, back, title, scope `QuietSelect`, link / group / rich /
  add), Level 1 `inert` + `aria-hidden` while out of view (React 19) · C15–C17 one module store per window, badge = sum
  of `pending`, pill = greatest `at`, pill click opens and calls its page's `select`, opens only on a changed non-null
  selection of the shown (newest) page, `unavailable ?? emptyText` above `renderBody(null)`, unregister on unmount, card
  folded when the last page leaves. Each test observes its row's outcome at the rendered component and would fail on a
  wrong outcome; none asserts internals.
- **Read, not rows.** LY: `.sk-shell-nav` `clamp(190px, 17vw, 230px)`, `.sk-shell-page` `flex: 1; min-width: 0;
  overflow-x: hidden`, `.sk-page-header` `flex-wrap: wrap`, no `overflow-x: scroll`, no fixed width above LY (dialog 560 and
  card 340 capped by `max-width`); the legacy slot is full width. SH.3 slide `--dur-slow` (420 ms) `--ease-out`. AS.1
  `position: fixed; right/bottom 16px; z-index 40` (dialogs 50, toasts above). `App.tsx`: one `AssistantProvider`, one
  `<Assistant />`, inside `withConversations` (every route); `TOAST_OFFSET` on all three Toasters. KT.1: no new button /
  switch style in `features/settings/`. KT.2 values are tokens or the README's literals. Guide 02/03/04 updated.
- **Assumptions.** 1–16 read against 08E VA-D1–VA-D4, VA-D18, MC-VA5, MC-VA6: none contradicts the book. Assumption 1
  departs from master plan SH.1 ("the shell owns the routing state"), a plan-level fold (note 3).
- **H1–H8.** Hold: frontend only, no Rust file, no external write, no live service.
- **Notes (`backlog_settings/VA1_kit_and_shell.md`, 5).** (1) a page that registers and also reads `useAssistant()`
  re-renders without end (`update` on every render, identity compare) → VA4b; (2) the open card takes every Esc in the
  capture phase, before an armed add, a field or the selection → VA4b; (3) SH.1's routing state lives in `SettingsPage`
  → orchestrator before VA2; (4) fold the built signatures (`track(…, retry?, outcome?)`, `useUndoStack(save?)`,
  `PageHeader.source`, `useAssistantRegistration(page, null)`) into master plan §4.1/§5 UD → orchestrator; (5) ⌘Z
  undoes the page behind an open dialog → VA2.
- **Carry-forward.** Notes 1–2 → `VA4b_assistant_on_views`; note 5 → `VA2_measurements`; notes 3–4 → orchestrator
  (master plan fold before VA2 is dispatched).
