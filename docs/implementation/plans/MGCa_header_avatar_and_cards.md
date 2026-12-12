---
phase: MGCa_header_avatar_and_cards
title: Manager corrections, screens — one round avatar replaces the header's picker and time indicator (a generic kit part, its panel from the kit's menu), Manager's hits on the same card as shop results (Mac and phone, no category, upholstery or swatch), and the time tracking switch's note naming what is missing
difficulty: normal
projection: no
depends_on: [MG9_live_check]
blocked_on: none
implementer: fable
---
# MGCa — The header avatar, the same cards, the switch's note (book `09D` §4, §5, §6.4; E36–E37; corrections MGC1, MGC3, MGC4)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter `c1d016c0^..9597870b` = the 34 declared paths; review-mode vitest 99 files / 809 tests and typecheck green (reviewer run, code tree `9597870b`); the implementer's full stamp stands (309 / 2232); all 51 rows have a boundary test that fails on a wrong outcome; `stateView` unchanged, `needsAttention` = §12 DOT exactly, one Manager element per header variant, last; no inline style or new colour; H1–H8 hold; no assumption contradicts 09D; 5 backlog notes; 0 owner cards; handoff_MGCa_header_avatar_and_cards_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The header gets quiet (MGC4): in both headers the only Manager element is a **round avatar** with the initial of the
photographer shooting, right-most, shown once a key is stored; tapping it opens a small panel with who is shooting, the
tracking state in words (with the one action the state offers) and "Manager settings". A **small dot** on the avatar
appears only when something is wrong (tracking refused or offline, or completions held: E37 as amended by the owner's
commit `5783af27`). The avatar, with its optional dot, is a generic kit part. The New session search shows Manager's hits on **the same card as shop results**, on the Mac and on the phone
(MGC1). Settings → Manager's time tracking switch says what is missing (MGC3, window half).
**Not here** (MGCb, the next milestone): any Rust change — the crash relaunch (MGC2), dropping upholstery and the
swatch from the hit shape the backend sends, and "a single listed photographer is the one shooting" (MGC3's backend
rule). This milestone only stops *reading* upholstery, category and the swatch; the backend keeps sending them until
MGCb. The avatar carries no words, pill or colour of the tracking state: only the dot, and only for §12 DOT's states.

## How to work this plan (flow.md §10, master_plan_manager.md §3 and §12)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MGCa·C<n>(<row>)`. Tests are named after their row (`mgca_c5b_<slug>`).
- **Open details:** book `09D` §4, §5, §6.4 (E36, E37); `master_plan_manager.md` §4.9 (texts kept), §12 (this track's
  names, texts and choices); `master_plan_settings.md` §5 KT (the kit's rules); then the smallest option. Record each
  under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared re-derivations** (each
  listed in the handoff with its old and new outcome):
  - **Deleted with the components they test** (`PhotographerPicker.tsx`, `TimeIndicator.tsx`), their rows moving to
    this plan: `apps/desktop/src/features/manager/__tests__/mg2_picker.test.tsx` (`mg2_c8a` picker before the camera
    dot, items A, B, Nobody → MGCa·C3, C5(a); `mg2_c8b` the button follows `work_changed` → C4(d), C5(c); `mg2_c9a` the
    button names the photographer → C4(c); `mg2_c9b` Nobody → C5(d); `mg2_c10a` absent without photographers → C4(a)
    absent without a **key**, C5(e) a key and no photographer shows the empty mark);
    `mg5_header.test.tsx` (`mg5_c6a` picker, indicator, camera dot in both headers → C3; `mg5_c7a` announced politely →
    C6(f); `mg5_c7b` Continue by keyboard → C7(c); `mg5_c8a` kit only → C1(c), C3(d));
    `mg5_indicator.test.tsx` (`mg5_c1a`…`mg5_c5c`, 16 tests: each state's words, tone and action on the header pill →
    C6–C8: the same words and tones in the panel, the actions as menu items).
  - **Edited:** `apps/desktop/src/features/manager/__tests__/mg8_search_group.test.tsx` — every expected row text built
    from the old facts (SKU, article number, category, upholstery) becomes the card's title and line, and the swatch
    expectations go (known: `mg8_c1b`, `mg8_c2a`, `mg8_c5a` images `[PREVIEW, SWATCH]` → `[PREVIEW]`, `mg8_c5b` the empty
    tile → the first-letter tile of C10(d)); `apps/desktop/src/phone/__tests__/mg8_phone_manager.test.tsx` — the same
    (known: `mg8_c10b`, `mg8_c11b`, and `mg8_c13b`, which keeps its DOM half and drops its two source-text assertions,
    because the `/* MG8·U3` rules it sliced go with the swatch: backlog MG8 note 3).
  - A shell header test that lists the header's elements and stores a key gains the avatar at the end (none known:
    the shell tests in `features/shell/__tests__/` do not mock a stored key).
  - **Must stay green unchanged** (they prove the shop and Mac cards did not move): `features/sessions/__tests__/
    {p18_item_search, cr17_barcode, p07_shell_sessions_ui, p13_publish_runs}.test.tsx`,
    `phone/__tests__/cr24_start_session.test.tsx`, `components/settings-kit/__tests__/va1_*.test.tsx` (the `Menu`
    additions are optional props).
- **Never in the suite:** the network, Manager. Tests mock `@/services/work` (Mac) and the Mac's answers (phone, the
  `phoneEnv` harness of `mg8_phone_manager.test.tsx`).
- **Test homes:** `apps/desktop/src/components/settings-kit/__tests__/mgca_kit.test.tsx`;
  `apps/desktop/src/features/manager/__tests__/{mgca_avatar.test.tsx, mgca_cards.test.tsx, mgca_switch_note.test.tsx}`;
  `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MGCa_header_avatar_and_cards.md` (new).
- **Implementer:** `fable` (Claude Fable). Look: minimal and modern, kit parts and tokens only (`master_plan_settings.md`
  §5 KT); no Claude Design; no new colour; nothing else in the header moves (Disk warning, camera dot, buttons stay as
  they are).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Kit: the `Avatar` part (with its optional dot) and the `Menu`'s optional additions | 2 | 8 | yes (components/settings-kit) |
| U2 | The avatar in both headers, its dot and its panel (MGC4) | 7 | 30 | yes (features/manager, features/shell) |
| U3 | Manager's hits on the shop's card, Mac and phone (MGC1); the switch's note (MGC3); guide | 3 | 13 | yes (features/manager, features/sessions, phone, guide) |
| **Total** | | **12** | **51** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.9 (Header, Indicator, Search texts: kept unless §12 replaces them), §6 D3–D5, §12 (this
  track: names, texts, choices D13–D24).
- Book `09D` §4 (the switch's note, E37), §5 (the same card, E36), §6.4 (the avatar, its dot and its panel, E37).
- Code: `apps/desktop/src/features/shell/Header.tsx` (both variants; `PhotographerPicker` and `TimeIndicator` lines);
  `apps/desktop/src/features/manager/{PhotographerPicker.tsx, TimeIndicator.tsx, texts.ts (stateView, TEXTS, SEARCH),
  ManagerGroup.tsx, ManagerPage.tsx (complete, the switch), manager.css}`; `apps/desktop/src/components/settings-kit/
  {Menu.tsx, StatusPill.tsx, buttons.tsx, kit.css, index.ts}`; `apps/desktop/src/features/sessions/{NewSessionDialog.tsx
  (the result rows ~291–304), ResultThumb.tsx}`; `apps/desktop/src/phone/components/{SessionsScreen.tsx (ItemRow ~36,
  Row ~51), ManagerGroup.tsx}`, `apps/desktop/src/phone/{api.ts (ManagerHit, managerImage), state.ts (TEXT), phone.css}`;
  `apps/desktop/src/features/settings/SettingsNav.tsx` (`openSettingsSection`).
- Backlog notes this milestone must not re-open: `backlog_manager/MG5_time_indicator.md` note 1 (the 4 s timer under
  StrictMode: the rewritten timer is C8(c)), `backlog_manager/MG8_search_and_correction_screens.md` note 3.

## What planning found (verified, 2026-12-12, HEAD `5783af27`)
- The dot's inputs are already in the window: the tracker's state (`reads.workState()`; `state` and, when off, `note`:
  `key_refused`, `worker_refused`, `reason_refused`, `invalid_request` are refusals, `disabled` and `not_configured` are
  choices) and the held completions (`reads.workSettings()` → `held`, `HeldRowDto { sku, reason }`). A change to the held
  rows already marks the window's Manager reads changed (`crates/core/src/services/work/outbox.rs` `held_changed` → `work_changed`).
- Both header variants mount `<PhotographerPicker />` then `<TimeIndicator />` before `<CameraDot />`
  (`Header.tsx` ~192–193, ~227–228). The session variant ends with `[data-header-slot="menu"]` (the ⋯ menu); the
  Unassigned variant (session 1) ends with `Assign product` (no ⋯ menu); the Sessions page ends with `New session`.
- The kit's `Menu` (`Menu.tsx`) is Radix `DropdownMenu` with `caption`, flat `items` (`{ id, label, disabled }`) and a
  `footnote`; its trigger is wrapped in `QuietButton`. It has no checked item, no separator between items and no
  non-item block: §12 KT-A adds them as optional props (generic; existing callers unchanged). A button inside a Radix
  menu's non-item area is not reachable by the arrow keys, so the state's action is a **menu item**, not the pill's
  button.
- `stateView` (`texts.ts`) is the one map from `WorkState` to words, tone and action; it stays the authority for the
  panel's words. Its `link` and `settings` actions open Settings → Manager, which the panel's always-present
  `Manager settings` item already does (D16).
- Mac shop and Mac-item rows are inline JSX in `NewSessionDialog.tsx`: `CommandItem.result-row` > `ResultThumb`
  (`span.result-thumb`: the picture, else the first letter of the type, else the title) + `span.result-text` >
  `strong` (title) + `small` (`<sku>[ · <type>] · in the shop|local item[ · barcode <b>][ · in Manager]`).
  Manager's rows (`features/manager/ManagerGroup.tsx` ~163–187) are a different card (SKU, article number, category,
  upholstery with swatch).
- Phone shop and Mac-item rows are `ItemRow` in `SessionsScreen.tsx` (~36): `button.ph-session-row` >
  `span.ph-session-text` > `span.ph-mono.ph-session-sku` + `span.ph-session-title` (+ the folded mark) +
  `span.ph-session-meta` (`in the shop`, shop rows only). No picture. Session rows (`Row`, ~51) carry a
  `span.ph-session-cover`. Manager's phone rows (`phone/components/ManagerGroup.tsx` ~110–135) are a different card.
- A Manager hit has no title: a picked hit's item is named by its SKU (`session_actions::pick_supplier` ~584–589,
  empty title → the SKU). So the card's title is the SKU (else the article number), which is how the item's own card
  reads once picked.
- The switch's precondition (`ManagerPage.tsx` ~160 `complete`) mirrors `WorkService::save`: key, `current`, pause
  reason. Its note is one fixed sentence (`TEXTS.switchNeeds`) whatever is missing (backlog MG2 note 2).

## Unit 1 — Kit: the avatar and the menu's additions

**Unit id:** `MGCa·U1` · **Rows:** MGCa·C1–C2 · **Changes app files:** yes

### Goal
A generic `Avatar` in the Settings kit, and three optional `Menu` additions any page may use (§12 KT-A).

### Files
New: `apps/desktop/src/components/settings-kit/Avatar.tsx`, `apps/desktop/src/components/settings-kit/__tests__/
mgca_kit.test.tsx`. Edited: `apps/desktop/src/components/settings-kit/{Menu.tsx, kit.css, index.ts}`.

### Core mechanisms
- The initial: the first character (a whole grapheme, e.g. `[...text][0]`) of the trimmed name, upper-cased with the
  user's locale rules; an empty or missing name → the person mark (§12 KT-A) — C1(a)(b).

### Ordered tasks
1. `Avatar({ name, dot }: { name: string | null; dot?: boolean })`: a `span.sk-avatar` (round, kit tokens),
   `aria-hidden` (its trigger names it), holding the initial or an inline person-mark `svg`, and, when `dot`, one
   `span.sk-avatar-dot` (small, at its corner, the kit's attention tone; no new colour). Exported from `index.ts`.
2. `Menu`: `header?: ReactNode` (a non-item block at the top), `MenuItem.checked?: boolean` (a `DropdownMenu.CheckboxItem`
   with its indicator), `MenuItem.heading?: string` (a `DropdownMenu.Label` right before the item, after a separator when
   it is not the first entry), `MenuItem.separatorBefore?: boolean`; the trigger may show only its content without the
   quiet button's chrome (D22: how is the kit's choice, generic). `kit.css`: `.sk-avatar`, `.sk-menu-header`, the check.
3. Tests C1–C2.

### Criteria (2 criteria, 8 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCa·C1(a) | the rendered `Avatar` | `name` `photographer-a`; then ` åsa `; then `Émile` | one `.sk-avatar` whose text is `P`; then `Å`; then `É` | 09D §6.4 (E37), §12 KT-A |
| MGCa·C1(b) | the rendered `Avatar` | `name` `null`; `''`; `'   '` | the `.sk-avatar` holds one `svg` (the person mark) and its text is `''` each time | 09D §6.4 "an empty person mark" |
| MGCa·C1(c) | kit only | the avatar with a name and without, with `dot` and without | no element in or on it has a `style` attribute; every class on it and inside starts with `sk-`; it is `aria-hidden="true"` | card 7, `master_plan_settings.md` §5 KT |
| MGCa·C1(d) | the dot | `name` `photographer-a` with `dot` `true`; then `false`; then omitted; then `name` `null` with `dot` `true` | exactly one `.sk-avatar-dot` inside the `.sk-avatar`, and the text is still `P`; then none; then none; then one beside the person mark | 09D §6.4 "a small dot on the avatar" (E37), §12 KT-A |
| MGCa·C2(a) | `Menu`, opened | items `[{id:'a', label:'A', checked:true}, {id:'b', label:'B', checked:false}, {id:'c', label:'C'}]` | `A` and `B` have role `menuitemcheckbox` with `aria-checked` `true` / `false`; `C` has role `menuitem`; selecting `B` calls `onSelect('b')` once | §12 KT-A |
| MGCa·C2(b) | `Menu`, opened | items `A` (`heading: 'People'`), `B`, `C` (`separatorBefore: true`), `D` (`heading: 'More'`) | in order: label `People`, `A`, `B`, separator, `C`, separator, label `More`, `D`; no separator before `People` (first entry); focus moved by `ArrowDown` from `A` lands on `B`, then `C`, then `D`, never on a label | §12 KT-A |
| MGCa·C2(c) | `Menu`, opened | `header={<span data-testid="h">State</span>}`, items `A`, `B` | `h` is inside the menu content before the first item and inside no `menuitem`; `ArrowDown` from `A` lands on `B`, never on `h` | §12 KT-A |
| MGCa·C2(d) | `Menu` as before | a menu with only `caption`, `items`, `footnote` (the existing props) | the same DOM as before this unit: caption label, items of role `menuitem`, separator, footnote (the `va1_*` kit tests stay green unchanged) | §12 KT-A, perimeter |

### Unit test commands
`cd apps/desktop && npx vitest run src/components/settings-kit` · `npm run typecheck`

## Unit 2 — The avatar in both headers and its panel

**Unit id:** `MGCa·U2` · **Rows:** MGCa·C3–C9 · **Changes app files:** yes

### Goal
`features/manager/ManagerAvatar.tsx` replaces `PhotographerPicker` and `TimeIndicator` in both header variants: the
kit `Menu` whose trigger is the kit `Avatar`, at the right-most place, with its dot per §12 DOT. Its panel (§12 AV): the
state in words (header block, with the held completions' count when some wait), the state's action as the first item,
`Who's shooting?` with the photographers (the current one checked) and `Nobody`, then `Manager settings`.

### Files
New: `apps/desktop/src/features/manager/{ManagerAvatar.tsx, useTrackerView.ts}`,
`apps/desktop/src/features/manager/__tests__/mgca_avatar.test.tsx`. Edited: `apps/desktop/src/features/shell/
Header.tsx`, `apps/desktop/src/features/manager/{texts.ts (AVATAR texts), manager.css (rules no element uses any more
are removed)}`. Deleted: `apps/desktop/src/features/manager/{PhotographerPicker.tsx, TimeIndicator.tsx}` and
`__tests__/{mg2_picker.test.tsx, mg5_header.test.tsx, mg5_indicator.test.tsx}` (declared above).

### Core mechanisms
- `useTrackerView()` — the kept `work_state` (`reads.workState()`) → `stateView(…)` with D5's rule (`Tracking resumed`
  for 4 000 ms, then the state that follows; one effect owns and clears the timer, so a StrictMode double mount cannot
  leave it stuck: backlog MG5 note 1) — C6, C8.
- `needsAttention(state, held)` (pure, in `texts.ts` beside `stateView`) — §12 DOT: true exactly for an off state whose
  `note` is a refusal (anything but `null`, `disabled`, `not_configured`), `wake_refused`, `offline`, `wake_failed`,
  `wake_too_long`, `unavailable`, or any held completion — C9.

### Ordered tasks
1. `useTrackerView` (the 4 s rule, no other timer).
2. `ManagerAvatar`: reads `reads.workSettings()` (photographers, `current`, `key_stored`, `held`) and
   `useTrackerView()`; renders nothing without a stored key; otherwise the kit `Menu` with
   `trigger={<Avatar name={username|null} dot={needsAttention(…)} />}`, `aria-label` per §12 AV texts (the attention
   suffix when the dot shows), `header` = the state's kit `StatusPill` (no `action` prop: actions are items) and, when
   completions are held, the held line (§12 AV), items per §12 AV. Picking a photographer: `workPhotographerSet(id | null)`, answer written to `qk.workSettings()`
   (`writeAnswer`), a refusal as MG2's toast `Could not change who's shooting: <message>`. The state's action:
   `workContinue()` (Continue, Track here; D3) / `workWakeRetry()` (Try again), refusals as MG5's toasts.
   `Manager settings` → `openSettingsSection('manager')`.
3. `Header.tsx`: remove the two old elements from both variants; mount `<ManagerAvatar />` as the last child of
   `PageHeader` in all three cases (Sessions page after `New session`; a session after the ⋯ menu slot; Unassigned
   after `Assign product`). Nothing else in the header changes.
4. Delete the old components and their tests; tests C3–C9.

### Criteria (7 criteria, 30 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCa·C3(a) | `<Header />`, Sessions page | key stored, `[A, B]`, `current` `wrk-a` | the avatar's trigger is the last element of the header's action area, after the `New session` button | 09D §6.4 (E37) |
| MGCa·C3(b) | `<Header sessionId={5} />` | the same | the trigger comes after `[data-header-slot="menu"]` and is the last element of the action area | 09D §6.4 |
| MGCa·C3(c) | `<Header sessionId={1} />` (Unassigned) | the same | the trigger comes after `Assign product` and is the last element | 09D §6.4, D17 |
| MGCa·C3(d) | both headers, panel closed | the same, state `tracking` `PSMT-01` | the header holds no text `Who's shooting?` or `Tracking · PSMT-01`, no `.mg-indicator`, no `role="status"`; the elements before the avatar are, in order, the ones the header had before this milestone minus the picker and the indicator (Disk warning, camera dot, buttons unchanged) | 09D §6.4 "no other Manager text, pill or picker" |
| MGCa·C4(a) | both headers | `key_stored` false, `[A, B]`, `current` `wrk-a` | no avatar trigger in either header | 09D §6.4 "shown once a key is stored" |
| MGCa·C4(b) | both headers | key stored, `[A, B]`, `current` null | the trigger holds the avatar's person mark (no letter); its accessible name is `Who's shooting?` | 09D §6.4, §12 AV |
| MGCa·C4(c) | both headers | key stored, `current` `wrk-a` (`photographer-a`) | the avatar's text is `P`; the trigger's accessible name is `Who's shooting: photographer-a` | 09D §6.4, §12 AV |
| MGCa·C4(d) | the kept settings | the Mac's settings change to `current` `wrk-b` and `work_changed` arrives (no click here) | the trigger's accessible name becomes `Who's shooting: photographer-b` without a reload | book 11 rule 7, `master_plan_manager.md` §4.6 |
| MGCa·C5(a) | the panel | key, `[A, B]`, `current` `wrk-a`, state `idle`; open it | entries in order: label `Who's shooting?`, `photographer-a` (checked), `photographer-b` (not checked), `Nobody` (not checked), separator, `Manager settings` | 09D §6.4, card 1, D18 |
| MGCa·C5(b) | the panel | key, `[A]`, `current` `wrk-a` | `photographer-a` (checked), then `Manager settings`; no `Nobody` | 09D §4 (E37), D18 |
| MGCa·C5(c) | picking | from C5(a), choose `photographer-b` | `workPhotographerSet` called once with `'wrk-b'`; its answer is kept; the trigger's name becomes `Who's shooting: photographer-b` | card 1, D7 |
| MGCa·C5(d) | `Nobody` | from C5(a), choose `Nobody` | `workPhotographerSet` called once with `null`; the avatar shows the person mark | card 1 |
| MGCa·C5(e) | no photographer listed | key stored, `[]` | the avatar shows the person mark; the panel holds no photographer item, no `Who's shooting?` label and no `Nobody`; `Manager settings` is there | 09D §6.4, D18 |
| MGCa·C6(a) | the panel's state block | state `tracking` task `PSMT-01`; published; note `no_task`; note `cannot_tell` | the block's kit pill reads `Tracking · PSMT-01` (tone `ok`); `Tracking · PSMT-01 · published` (`ok`); `Tracking · PSMT-01 · no Photography task` (`warn`); `Tracking · PSMT-01 · Manager can't tell which item` (`warn`) | 09D §6.4, `master_plan_manager.md` §4.9 |
| MGCa·C6(b) | idle | state `idle` | the panel holds no state block (no `role="status"`), only its items | 09D §6.4 "nothing", D4 |
| MGCa·C6(c) | off | state `off` with note `null`, `disabled`, `not_configured`; then `key_refused`; then `wake_refused` | `Time tracking off` (`neutral`) ×3; `Time tracking unavailable` (`error`); `Time tracking unavailable` (`error`) | 09D §6.4, MG5's `stateView` |
| MGCa·C6(d) | the other plain states | `offline`; `not_ready`; `unavailable`; `wake_too_long` | `Time tracking offline` (`warn`); `Manager is not ready yet` (`warn`); `Manager unavailable` (`error`); `Manager is taking too long to start` (`error`) | 09D §6.4, §6.7 |
| MGCa·C6(e) | waking and failing | `waking` phase `server`; `waking` phase `null`; `wake_failed` with `needs_operator` true | `Starting Manager… time tracking starts when it is ready` (`busy`) with the detail `Starting the server`; the same with `Starting…`; `Manager couldn't start` (`error`) with the detail `contact the Manager admin` | 09D §6.7, wake §3.4 |
| MGCa·C6(f) | announced | state `stopped_in_manager`, panel open | the block's pill has `role="status"` and `aria-live="polite"` and reads `Tracking was stopped in Manager` | MG5·C7(a) carried |
| MGCa·C7(a) | the state's action | `stopped_in_manager`; `superseded`; `wake_failed` | the first item is `Continue`; `Track here`; `Try again`; choosing it calls `workContinue()` once; `workContinue()` once; `workWakeRetry()` once | 09D §6.4, D3, D16 |
| MGCa·C7(b) | no action item | `tracking`; `off` (`disabled`); `off` (`key_refused`); `offline` | no item but the photographers', `Nobody` and `Manager settings`; choosing `Manager settings` calls `openSettingsSection('manager')` once | 09D §6.4 "Manager settings", D16 |
| MGCa·C7(c) | keyboard | `stopped_in_manager`; focus the trigger, `Enter` opens the panel, `ArrowDown` to `Continue`, `Enter` | `workContinue()` called once | MG5·C7(b) carried |
| MGCa·C7(d) | a refused action | `workContinue` rejects `boom`; `workWakeRetry` rejects `boom`; `workPhotographerSet` rejects `boom` | toasts `Could not continue tracking: boom`; `Could not start Manager: boom`; `Could not change who's shooting: boom` | MG5, MG2 texts kept |
| MGCa·C8(a) | resumed | the kept state becomes `resumed`, then `tracking` `PSMT-01` 1 s later; fake timers | the block reads `Tracking resumed` (`ok`) until 4 000 ms after it first showed, then `Tracking · PSMT-01`; a second `resumed` inside the 4 s does not move that end | D5 |
| MGCa·C8(b) | no time computed | every state of C6 shown in turn, 10 min of fake time | `setInterval` never called; the only timer ever pending is C8(a)'s; no text in the panel holds a digit followed by `min`, `:` or `h` | 09D §6.4 "the window never computes time" |
| MGCa·C8(c) | StrictMode | the panel mounted under `<StrictMode>` while the kept state is already `resumed`, then `tracking` | after 4 000 ms the block reads `Tracking · PSMT-01` | D5, backlog MG5 note 1 |
| MGCa·C9(a) | the dot, something wrong | key, `[A]`, `current` `wrk-a`, `held` `[]`; the kept state in turn: `off` note `key_refused`; `off` `worker_refused`; `off` `reason_refused`; `off` `invalid_request`; `wake_refused`; `offline`; `wake_failed`; `wake_too_long`; `unavailable` | each time the trigger's avatar holds one `.sk-avatar-dot` and the trigger's accessible name is `Who's shooting: photographer-a · Time tracking needs attention` | 09D §6.4 (E37) "refused … or offline (Manager unreachable, the wake failed or gave up)", §12 DOT |
| MGCa·C9(b) | no dot | the same, the kept state in turn: `off` note `null`; `off` `disabled`; `off` `not_configured`; `idle`; `waking` phase `server`; `superseded`; `tracking` `PSMT-01`; `resumed`; `stopped_in_manager`; `not_ready`; `tracking` with note `no_task` | each time no `.sk-avatar-dot`; the accessible name is `Who's shooting: photographer-a` | 09D §6.4 "not for tracking off by choice, starting Manager, idle, or another Mac tracking", §12 DOT, D24 |
| MGCa·C9(c) | held completions | state `tracking` `PSMT-01`; `held` `[{sku:'PSMT-02', reason:'item_unclear'}]`; then `held` two rows; then the kept settings change to `held` `[]` and `work_changed` arrives | one `.sk-avatar-dot`, and the panel's state block reads `Tracking · PSMT-01` and, under it, `1 completion waiting`; then `2 completions waiting`; then no dot and no waiting line | 09D §6.4 "completions are held because Manager refused them", §7; §12 AV |
| MGCa·C9(d) | the dot follows the state | state `offline`, then the kept state becomes `tracking` `PSMT-01` and `work_changed` arrives | the dot shows, then is gone without a reload | 09D §6.4, book 11 rule 7 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/shell src/components/settings-kit` ·
`npm run typecheck`

## Unit 3 — The same cards, and the switch's note

**Unit id:** `MGCa·U3` · **Rows:** MGCa·C10–C12 · **Changes app files:** yes

### Goal
On the Mac, a Manager hit is rendered by the **same component** as a shop row (`ResultCard`, §12 SC); on the phone, by
the same `ItemRow` as a shop row. Neither shows category, upholstery or a swatch; Manager's preview stays the picture.
Settings → Manager's switch note names what is missing (§12 SN).

### Files
New: `apps/desktop/src/features/sessions/ResultCard.tsx`, `apps/desktop/src/phone/components/ItemRow.tsx`,
`apps/desktop/src/features/manager/__tests__/{mgca_cards.test.tsx, mgca_switch_note.test.tsx}`,
`apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx`. Edited: `apps/desktop/src/features/sessions/
{NewSessionDialog.tsx (its rows through ResultCard), ResultThumb.tsx (exports Thumb)}`,
`apps/desktop/src/features/manager/{ManagerGroup.tsx, ManagerPage.tsx, texts.ts, manager.css}`,
`apps/desktop/src/phone/components/{SessionsScreen.tsx (ItemRow moved out), ManagerGroup.tsx}`,
`apps/desktop/src/phone/{api.ts (ManagerHit without upholstery; managerImage 'preview' only), state.ts (TEXT.managerWhere),
phone.css (the upholstery and swatch rules go)}`, the two `mg8_*` test files (declared), guide files below.

### Core mechanisms
- `resultLine({ sku, type, where, barcode, typed, folded })` — the one line both Mac cards print: `[sku, type, where,
  barcode === typed.trim() ? 'barcode ' + barcode : null]` without the empty ones, joined by ` · `, then ` · in Manager`
  when folded (byte-identical to today's shop line) — C10.
- `switchNote(settings)` — §12 SN — C12.

### Ordered tasks
1. `ResultCard` (`CommandItem.result-row` > `thumb` + `span.result-text` > `strong` + `small`) and `resultLine`; the
   dialog's shop and Mac rows render through it with the same props they had (their tests stay green unchanged).
   `ResultThumb.tsx` exports `Thumb({ src, letter })` (the `span.result-thumb` it already renders).
2. Mac `ManagerGroup`: each hit through `ResultCard`: thumb = `Thumb` with the hit's preview `data:` URL (asked with
   `itemsSupplierImage(query, id, 'preview')` only when `has_preview`), else the first letter of `proposed_type`, else
   of the title; title = `sku ?? barcode`; line = `resultLine({ sku, type: proposed_type, where: SEARCH.where, barcode,
   typed })`. The swatch, category and upholstery rendering go.
3. Phone: `ItemRow` moves to `phone/components/ItemRow.tsx` with props `{ sku, title, meta, inManager, picture?,
   disabled?, testId?, onTap }` (shop and Mac-item rows render exactly as before); the phone `ManagerGroup` renders each
   hit as `ItemRow` with `sku`/`title` = `sku ?? barcode`, `meta` = `TEXT.managerWhere`, `picture` = a
   `span.ph-session-cover` with the preview `data:` URL (or empty), `disabled` = `!canStart(hit)`.
4. `switchNote` in `texts.ts`; `ManagerPage.tsx` shows it beside the switch and as its `title`.
5. Re-derive the two `mg8_*` files; tests C10–C12; guide.

### Criteria (3 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCa·C10(a) | the New session dialog | the Mac search answers a local item `PSMT-09` "Oak chair"; the shop answers nothing; Manager answers `ARMCHAIR` (`sku` `PSMT-01`, `barcode` `PSMA-01`, `category` `Armchair`, `proposed_type` `Armchair`, `upholstery` Velvet Moss, `has_preview`, `has_swatch`); type `PSMT` | the "In Manager" row and the Mac row have the same element and class tree (`[cmdk-item].result-row` > `span.result-thumb` + `span.result-text` > `strong` + `small`); the Manager row's `strong` is `PSMT-01` and its `small` is `PSMT-01 · Armchair · in Manager`; the group holds no text `PSMA-01` or `Velvet Moss` and no `[data-manager-image="swatch"]`; `itemsSupplierImage` is never called with `'swatch'` | 09D §5 (E36), MGC1 |
| MGCa·C10(b) | a hit without SKU or type | `NO_SKU` (`sku` null, `barcode` `PSMA-05`, `category` `Dining`, `proposed_type` null, no preview); type `PSMA` | `strong` `PSMA-05`; `small` `in Manager`; no text `Dining` | 09D §5, §12 SC |
| MGCa·C10(c) | found by its barcode | `ARMCHAIR`; type `PSMA-01` | `small` `PSMT-01 · Armchair · in Manager · barcode PSMA-01` (the shop row's barcode rule) | 09D §5, CR17 SH5 |
| MGCa·C10(d) | the picture | `ARMCHAIR` with the preview `data:image/jpeg;base64,AAAA`; then the image answer `null`; then `PLAIN` (`PSMT-03`, no type, no preview) | the row's `span.result-thumb` holds one `img` with that `src`; then no `img` and the text `A`; then the text `P` — as a shop row without a picture shows its letter | 09D §5 "Manager's preview photo as its picture", MC-MG14 §4 |
| MGCa·C11(a) | the phone's start list | the Mac answers a shop hit `PSMT-09` "Oak chair" and Manager `ARMCHAIR` with its preview; type `PSMT` | the Manager row is a `button.ph-session-row` whose `span.ph-session-text` holds `span.ph-mono.ph-session-sku` `PSMT-01`, `span.ph-session-title` `PSMT-01`, `span.ph-session-meta` `in Manager` — the same classes in the same order as the shop row's (`PSMT-09`, `Oak chair`, `in the shop`) — and before it a `span.ph-session-cover` holding the preview; the group holds no text `PSMA-01`, `Armchair` or `Velvet Moss`; no request for `which=swatch` | 09D §5 (E36), MGC1 |
| MGCa·C11(b) | no picture, cannot start | `PLAIN` with the image answer `null`; `NO_SKU` before the New item facts arrived | `PLAIN`'s `span.ph-session-cover` is empty; `NO_SKU`'s button is disabled | 09D §5, MG8·U3 carried |
| MGCa·C11(c) | tapping | tap the `ARMCHAIR` row | the New item sheet opens prefilled with SKU `PSMT-01`, barcode `PSMA-01`, type `Armchair` (MG8·C12(a)'s outcome) | 09D §5 card 5, MG8 carried |
| MGCa·C12(a) | the switch's note | nothing stored (no key, `[]`, no reason) | note and switch `title` `Needs a key, a photographer and a pause reason`; switch disabled | 09D §4 (E37), §12 SN |
| MGCa·C12(b) | the note | a key only | `Needs a photographer and a pause reason` | §12 SN |
| MGCa·C12(c) | the note | a key, `[A, B]`, `current` null, a reason | `Choose who's shooting in the header`; switch disabled | 09D §4 (E37), MGC3 |
| MGCa·C12(d) | the note | a key, `[A, B]`, `current` null, no reason | `Needs a pause reason · Choose who's shooting in the header` | §12 SN |
| MGCa·C12(e) | the note | no key, `[A]`, `current` `wrk-a`, a reason | `Needs a key` | §12 SN |
| MGCa·C12(f) | complete | a key, `[A]`, `current` `wrk-a`, a reason | no note; the switch enabled and without `title` | 09D §4 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/sessions src/phone` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`. No Rust file changes in this milestone (if one does, `cargo test -p psm-desktop --lib`
too, and say why).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: the MG2 picker and MG5 indicator entries become one entry for
  `ManagerAvatar` (the avatar, its dot and `needsAttention`, its panel, `useTrackerView`, its place in `Header.tsx`); the MG8 search group entry: the
  hits render through `ResultCard` (Mac) and `ItemRow` (phone), preview only; the kit's `Avatar` and `Menu` additions.
- `docs/guide/04_change_impact.md` §Settings kit and shell: `Avatar`, the `Menu` additions (optional props: existing
  callers unchanged); §Manager rows that name `PhotographerPicker.tsx`, `mg2_picker.test.tsx` (`mg2_c8b`) or
  `TimeIndicator` now name `ManagerAvatar.tsx` and `mgca_avatar.test.tsx`; the New session row: a change to the shop
  card (`ResultCard`, `resultLine`, phone `ItemRow`) changes Manager's hits too, by design.
- `docs/guide/03_rules_and_principles.md`: nothing new (no rule changes).

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/manager src/features/sessions src/features/shell
src/components/settings-kit src/phone` · `npm run typecheck`. The implementer's closing stamp stands. Also check by
reading: `Header.tsx` mounts exactly one Manager element per variant, last; `ManagerGroup.tsx` (Mac) renders no field
but those of `ResultCard`; the phone group renders `ItemRow`; no inline style; no new colour; `stateView` unchanged;
`needsAttention` names exactly §12 DOT's states.

## Manual try-out (the narrative is built from this)
With the local Manager up (`tools/manager_local/run.sh up`) and the dev app on scratch data, Settings → Manager
configured as in MG2 (addresses `http://127.0.0.1:8765` / `http://127.0.0.1:8766`, the key, `psm-test` and
`psm-test-2`, **Product photos**, Time tracking on):
1. Look at the Sessions page header: no "Who's shooting?" text and no tracking pill; a round avatar with a letter at the
   far right, after **New session**. Open a session: the avatar is after the **⋯** button, at the far right.
2. Click the avatar: a small panel shows who is shooting (a check beside the name), **Nobody**, and **Manager settings**.
   Pick `psm-test-2`: the avatar keeps its letter (both names start with p) and hovering or VoiceOver names the new one.
3. Open `PSMT-01`'s session and click in the window, then open the avatar: **Tracking · PSMT-01**.
4. In a second Terminal, `tools/manager_local/run.sh sleep`, keep working a minute, open the avatar: **Starting
   Manager…** with the start-up step, then **Tracking · PSMT-01** again.
5. **New session**, type `PSMT`: the "In Manager" rows look like the other rows (a picture, the SKU in bold, `PSMT-01 ·
   Armchair · in Manager`); no fabric or swatch line. On the phone's New session search the same.
6. In the avatar choose **Nobody**, then open Settings → Manager: the note beside Time tracking reads **Choose who's
   shooting in the header**. Pick `psm-test` again in the avatar: the note goes.
7. Turn Time tracking off in Settings → Manager: the panel says **Time tracking off** and there is no dot on the avatar
   (off by choice is not wrong). Turn it back on.
8. In Settings → Manager paste a wrong key (for example `wrong`) and open a session: a small dot appears on the avatar
   and its panel says **Time tracking unavailable**. Remove the key: the avatar disappears. Paste the right key back
   (`tools/manager_local/run.sh key` prints it) and open a session: the avatar is back without a dot.

## Review log

### Implement r1 (2026-12-12, fable)
**Built.** U1: the kit's `Avatar` (initial or person mark, optional dot) and the `Menu`'s optional `header`, `checked`,
`heading`, `separatorBefore`, plus `bare` (D22). U2: `ManagerAvatar` (+ `useTrackerView`, `needsAttention`, `avatarName`,
`heldCount`, `AVATAR` in `texts.ts`) mounted last in the three header cases; `PhotographerPicker`, `TimeIndicator` and
their three test files deleted. U3: `ResultCard` + `resultLine`, `Thumb`; the dialog's rows and Manager's hits through
`ResultCard`; the phone's `ItemRow` moved out and used by the phone's Manager group; `switchNote`; the two `mg8_*` files
re-derived; guide 02 and 04. `stateView` is unchanged.
**Gate.** Once, on `9597870b` (clean tree): `npm run build` ok · `npm run typecheck` ok · `npm test` 309 files, 2232
tests, 0 failed (before: 307 / 2206; −3 files −25 tests deleted, +5 files +51 tests). No Rust file changed, so no cargo
command was run. Not checked in a real WebKit window: the look (sizes, the dot's place, the wrapped pill) is CSS only
and jsdom does no layout; the Manual try-out is the first look.
**Assumptions.**
1. D22: the kit's `Menu` gets one more optional prop, `bare` (the trigger keeps the kit button, without its padding and
   fill; hover and open show a ring). A bare trigger has no words, so its `aria-label` is also its `title` (the
   try-out's "hovering names the new one").
2. The avatar is 26 px, the kit's fill and ink tokens; the dot is `--danger` ("something is wrong"; no new colour) with
   a ring of `--color-bg`.
3. A checked item's check is drawn by `kit.css` (`.sk-menu-check-mark::before`), inside Radix's `ItemIndicator`, so
   the item's text and accessible name stay its label.
4. `Nobody` is a checkbox item that is never checked (AV: "the current one checked"); with nobody chosen no item is
   checked.
5. With an action item present, `Who's shooting?` follows a separator (KT-A's heading rule); `Manager settings` has a
   separator before it only when an item precedes it.
6. Idle with held completions: the state block holds only the held line (AV: "no block when idle and none wait").
7. In the panel the kit pill's words wrap (two layout rules in `manager.css`), so the long waking sentence is readable
   in a 280 px menu instead of ending in an ellipsis.
8. `useTrackerView()` answers `{ state, view }`: the dot needs the raw state, the block the view. While "Tracking
   resumed" is held for its 4 s the dot follows the real state.
9. `resultLine` leaves out an empty SKU (the plan's rule). The old shop line began with ` · ` for an item whose SKU is
   empty; that one case now reads without the leading separator.
10. Manager's rows carry `aria-busy` while a session is opening, as the shop's rows do (same card, same props).
11. The `data-manager-image` attribute is gone from both Manager groups (the tile is the shop's `span.result-thumb`,
    the phone's `span.ph-session-cover`); the phone asks for the preview of every hit, as before (its hit has no
    `has_preview`).
12. `switchNote` decides the switch (`complete` = no note). It differs from the old test only for settings no save can
    produce (a `current` with no photographer listed). `TEXTS.switchNeeds` is removed; `TEXTS.choose` added.
13. C11(b) "before the New item facts arrived" is played as `GET /items/new` failing (the facts never arrive).
14. The tracker line names the actor `fable` (the plan's implementer), not `codex` as the prompt template says.
**Deviations.**
- **C7(c).** The row says "Enter opens the panel, ArrowDown to Continue, Enter". Radix puts the focus on the first item
  when the menu is opened by the keyboard, and Continue is the first item, so an ArrowDown would leave it. The test
  does: focus the trigger, Enter, the focus is on Continue (asserted), Enter → `workContinue()` once. The row's outcome
  is unchanged; its input has one key fewer. Plan wording, for the coordinator.
- **C10(a).** The row's tree lists two children of the row; the list's own item part (`components/ui/command`) appends
  its check mark to every row, shop and Manager alike. The test asserts the two spans in order and that the whole
  element and class tree equals the Mac row's.
- **U2's commit holds one kit line** (`Menu.tsx`: the bare trigger's `title`), written while building the avatar.
**Declared re-derivations (old → new).**
- Deleted: `mg2_picker.test.tsx` (5 tests), `mg5_header.test.tsx` (4), `mg5_indicator.test.tsx` (16); rows moved as
  the plan lists (→ C3–C9).
- `mg8_search_group.test.tsx`: helper `rows()` reads each row's `.result-text` (title + line) instead of the whole
  row; `mg8_c1b` `['PSMT-01PSMA-01ArmchairVelvet Moss', 'PSMT-03PSMA-03']` → `['PSMT-01PSMT-01 · Armchair · in Manager',
  'PSMT-03PSMT-03 · in Manager']`, preview from `.result-thumb img`, image calls exactly `[['PSM','itm_1','preview']]`
  (was: preview and swatch); `mg8_c2a`, `mg8_c2b`, `mg8_c3b` `['PSMT-03PSMA-03']` → `['PSMT-03PSMT-03 · in Manager']`;
  `mg8_c5a` images `[PREVIEW, SWATCH]` → `[PREVIEW]`; `mg8_c5b` (renamed `…_leaves_the_letter_tile`) the empty
  `[data-manager-image="preview"]` tile → `.result-thumb` with the text `A`.
- `mg8_phone_manager.test.tsx`: fixtures without `upholstery`; `images()` answers the preview only; `mg8_c10b`,
  `mg8_c11a` `['PSMT-03PSMA-03']` → `['PSMT-03PSMT-03in Manager']`; `mg8_c10c` `['PSMT-01ArmchairPSMA-01Velvet Moss']` →
  `['PSMT-01PSMT-01in Manager']`; `mg8_c11b` images `[PREVIEW, SWATCH]` → `[PREVIEW]`, the lost tile found by
  `.ph-session-cover`; `mg8_c12b` `['PSMA-05']` → `['PSMA-05PSMA-05in Manager']`; `mg8_c13b` keeps its DOM half, its two
  source-text assertions are gone.
- No shell header test needed the avatar added (none stores a key).


### Review r1 (2026-12-12, opus) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `c1d016c0`, `94b87cc6`, `9597870b` (and closing `d0e9eb75`) are in `git log`.
**Perimeter.** `git diff --stat c1d016c0^ 9597870b` = 34 paths, equal to the handoff's New/Edited/Deleted list; the
closing commit holds only the handoff and this plan. The "must stay green unchanged" suites (`p18_item_search`,
`cr17_barcode`, `p07_shell_sessions_ui`, `p13_publish_runs`, `cr24_start_session`, `va1_*`) are untouched.
**Checks (Review mode, once, code tree `9597870b`).** `npx vitest run src/features/manager src/features/sessions
src/features/shell src/components/settings-kit src/phone`: 99 files, 809 tests, 0 failed · `npm run typecheck`: ok.
The implementer's closing stamp (build, typecheck, `npm test` 309 / 2232) stands. No Rust file changed.
**Verified correct.**
- Kit (C1–C2): `Avatar`'s initial is the first code point of the trimmed name, locale upper-cased; null, `''` and
  blanks give the svg mark; `aria-hidden`, `sk-` classes only. `Menu`'s `checked`/`heading`/`separatorBefore`/`header`
  are optional; an existing caller's DOM is unchanged (C2(d) asserts the entries and classes, and `va1_*` stay green).
  `bare` (D22) only adds a class and a `title`.
- Header (C3–C4): both `PhotographerPicker` and `TimeIndicator` lines are removed from both variants; `<ManagerAvatar />`
  is the last child of `PageHeader` in all three cases (after `New session`; after the conditional whose session branch
  ends with `[data-header-slot="menu"]` and whose Unassigned branch is `Assign product`). Nothing else moved: C3(d)
  lists every element in order. Renders nothing without `key_stored`.
- Panel (C5–C7): items in §12 AV order; `Nobody` only for ≥ 2 photographers (D18); `Manager settings` →
  `openSettingsSection('manager')` (D16); the action item only for `continue`/`retry` kinds (the `settings`/`link`
  kinds of `wake_refused` and off are dropped, D16); toasts keep MG2/MG5's texts. Picking writes the answer with
  `writeAnswer(qk.workSettings())`. `stateView` is byte-unchanged (the `texts.ts` diff only adds).
- Timer (C8): `useTrackerView` holds `Tracking resumed` for one 4 000 ms timer owned by one effect keyed on `holding`.
  A second `resumed` while holding does not restart it, and a StrictMode re-run restarts and clears it. C8(a) pins the
  end at 3 999 / 4 000 ms. There is no `setInterval`.
- Dot (C9): `needsAttention` = held > 0, or off with a note outside {null, `disabled`, `not_configured`}, or one of
  `wake_refused`, `offline`, `wake_failed`, `wake_too_long`, `unavailable`. That is exactly §12 DOT; D24's states give
  no dot. The ` · Time tracking needs attention` suffix goes on the accessible name.
- Cards (C10–C11): `resultLine` is byte-identical to the old inline shop line whenever the SKU is non-empty (the
  barcode rule `barcode === typed.trim()`, typed non-empty; ` · in Manager` when folded). Manager's Mac hits render
  through `ResultCard` with `Thumb` (preview only when `has_preview`, else the type's or title's letter). The phone's
  Manager hits render through the moved `ItemRow` (shop rows render as before: `meta` null for Mac items, `disabled`
  absent). No swatch request remains, and `ManagerHit` (phone) drops `upholstery` (a type-only change; the wire field
  is ignored).
- Switch (C12): `switchNote` follows §12 SN (`listed` gives X / X and Y / X, Y and Z; `Choose who's shooting in the
  header` when photographers are listed and `current` is null; joined by ` · `). `complete = note === null` matches
  the old rule for every reachable setting.
- Tests: every row's test observes its outcome at the row's boundary with exact values and would fail on a wrong one.
  The re-derived `mg8_*` assertions are exactly the declared old → new list. No inline style or literal colour was
  added (diff grep). Guide 02/04 entries are updated; the remaining `swatch` mentions in 02 are backend rows (MGCb).
- H1–H8: a frontend-only change; no external write, no Tauri dependency in logic, no device or platform concept in
  core. No network or Manager in the suite.
**Assumptions.** None contradicts 09D §4/§5/§6.4. Assumption 4 (`Nobody` never checked) and the SKU shown twice on a
Manager card are owner-look notes.
**Deviations accepted.** C7(c) (Radix focuses the first item on keyboard open; outcome unchanged) and C10(a) (cmdk's
check mark on every row; the test compares the whole tree with the Mac row's). The kit line in U2's commit is inside
the declared perimeter.
**Notes → `backlog_manager/MGCa_header_avatar_and_cards.md`** (5): SKU twice on a Manager card (owner look);
`Nobody` never checked (owner look); two call counts on boundary mocks (`mgca_c5c`, `mgca_c9d`); WebKit layout
unchecked (try-out); plan lesson on C7(c)/C10(a) wording.
**Carry-forward.** Notes 1, 2 and 4 → the owner's Manual try-out; note 3 → the next touch of `mgca_avatar.test.tsx`;
note 5 → the coordinator. MGCb's backend items (crash relaunch, hit shape, single photographer) are unchanged.
