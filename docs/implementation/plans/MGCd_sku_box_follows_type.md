---
phase: MGCd_sku_box_follows_type
title: Manager correction MGC5, screens — the Mac's SKU box follows the chosen type with the house SKU until typed over; the phone's New item sheet gets the same editable, required SKU box; Manager hits and "New item" can always be started on the phone
difficulty: normal
projection: no
depends_on: [MGCc_house_sku]
blocked_on: none
implementer: opus
---
# MGCd — The SKU box follows the type (book `05B` §"MC-22 amended" Where it shows; `09D` §5; E38; correction MGC5, screens)

**Tracker:** APPROVED (2026-12-14, opus, review r1 APPROVED_WITH_NOTES: perimeter `7360fe90^..0f290985` = the 16 declared paths (closing `b6c9e02a` = plan + handoff only); review mode `npx vitest run src/features/sessions src/features/manager src/phone src/lib/query` 90 files / 762 passed, typecheck clean; the implementer's 2 load flakes (`l4_label_result`, `p33_split_grid`) re-run alone 19/19; all 30 rows have a boundary test that fails on a wrong outcome; FT.1–FT.6 hold by reading (one follow effect per screen, a typed SKU never replaced, `canStart` and `skuOf` gone, `proposeSku` ON_DEMAND, no new class/inline style/colour); declared re-derivations as listed, plus the disclosed `cr31_c7c` list entry; H1–H8 hold; no assumption contradicts 05B/09D; 3 backlog notes + 1 carried; 0 owner cards; handoff_MGCd_sku_box_follows_type_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
**Mac** (New session): the SKU box of a new item shows the house SKU of the chosen type and **follows the type** while
the photographer has not typed in it; a typed SKU is kept; a Manager hit with its own SKU keeps it; a hit without one
gets the house SKU of its proposed type. **Phone**: the New item sheet gains an **editable, required SKU box** that
follows the type the same way; "New item" is always offered and every Manager hit can always be tapped, with or
without a proposal (09D §5, E38: "on phone it doesn't let me do that"). The SKU sent is what the box holds at
confirmation; the checks at create are unchanged.
**Not here:** any Rust change (MGCc built the proposal, `items_next_sku(item_type)` and `GET /items/sku`); the SKU's
later change in the session's details (05B SKU change, unchanged); new styles or colours (no Claude Design: the
existing SKU box and sheet styles only).

## How to work this plan (flow.md §10, master_plan_manager.md §3, §12, §13)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MGCd·C<n>(<row>)`. Tests are named after their row (`mgcd_c2a_<slug>`).
- **Open details:** book `05B` §"MC-22 amended" (Where it shows), `09D` §5; `master_plan_manager.md` §13 (FT — the
  follow rule, texts, choices D35–D38); then the smallest option. Record each under **Assumptions** in the Review log.
- **Look:** minimal; reuse what exists. Mac: the `sku-entry` form, its `#new-item-sku` input and `ItemTypePicker`
  unchanged in markup. Phone: the sheet's SKU becomes an `input.ph-step-input.ph-mono` (classes that exist) labelled by
  the existing `ph-step-label` "SKU"; no new class, no inline style, no new colour.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared re-derivations** (each
  listed in the handoff with its old and new outcome):
  - `apps/desktop/src/features/manager/__tests__/mg8_search_group.test.tsx` `mg8_c4b_a_hit_without_sku_gets_the_proposed_sku`:
    old: `nextSku` called twice (open, pick) with no argument, the second at once; new: called `('')` at open and
    `('Chair')` once the picked hit's type has settled (FT.2: 250 ms) — the test waits for
    `toHaveBeenLastCalledWith('Chair')` instead of asserting the count right after the click. The box value
    (`PSM-0042`) and the pick call are unchanged.
  - `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx` `mgca_c11b_no_picture_and_a_hit_that_cannot_start`:
    old: the no-SKU hit is `disabled` while the New item facts are refused; new: enabled (09D §5 "a hit can always be
    tapped"); rename `mgca_c11b_no_picture_and_a_hit_without_sku_still_starts`. `mgca_c11c_tapping_opens_the_new_item_sheet_prefilled`:
    the SKU `PSMT-01` is read from the sheet's SKU box (`getByLabelText('SKU')`'s value), not as text.
  - `apps/desktop/src/phone/__tests__/cr24_start_session.test.tsx` `cr24_c10a_new_item_starts_with_the_next_sku_and_a_type`:
    the sheet's `PSM-0502` is read from the box. Posted body unchanged (the type's answer is the harness default,
    a malformed answer, which keeps the box: FT.5).
  - `apps/desktop/src/phone/__tests__/mg8_phone_manager.test.tsx` `mg8_c12a_…` (`PSMT-03`) and `mg8_c12b_…`
    (`PSM-0502`): the SKU read from the box. Posted bodies unchanged (c12a's hit has its own SKU: no follow; c12b's
    proposed type `Chair` is asked and the harness default keeps the box).
- **Must stay green unchanged:** `features/sessions/__tests__/{p07_shell_sessions_ui, p18_item_search, p59_item_type_picker,
  cr17_barcode, cr9_new_session_properties, cr22_open_and_start, h2_search_pictures, p13_publish_runs}.test.tsx`,
  `features/manager/__tests__/mgca_cards.test.tsx`, the rest of `mg8_search_group.test.tsx` and
  `mg8_phone_manager.test.tsx`, `phone/__tests__/{cr24_scan, cr31_sessions_kept}.test.tsx`,
  `lib/query/__tests__/cr30_read_guard.test.ts` (with `proposeSku` registered).
- **Never in the suite:** the network, the Mac's backend. Mac tests mock `@/services/items`, `@/services/sessions` and
  `@/services/work` as `mg8_search_group.test.tsx` does; phone tests use `phoneEnv()` and `FakeMac` from
  `phone/__tests__/helpers.ts` (`answer`, `hold`, `releaseOne`, `gets`, `posts`; fake timers through `advance`).
- **Test homes:** `apps/desktop/src/features/sessions/__tests__/mgcd_sku_box.test.tsx` (new; U1),
  `apps/desktop/src/phone/__tests__/mgcd_phone_sku.test.tsx` (new; U2).
- **Reviewer notes** go to `docs/implementation/backlog_manager/MGCd_sku_box_follows_type.md` (new).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The Mac's SKU box follows the type (Create and Manager hits), typed text kept, stale answers dropped | 5 | 16 | yes (window) |
| U2 | The phone: `proposeSku`, "New item" and Manager hits always startable, the sheet's editable SKU box that follows the type; guide | 3 | 14 | yes (phone, guide) |
| **Total** | | **8** | **30** | |

## Read first (whole milestone)
- Book `05B` §"MC-22 amended — the house SKU" (Where it shows), `09D` §5 (the pick bullet and the phone bullet).
- `master_plan_manager.md` §13 (FT, texts, D35–D38, the phone route), §11 (the phone's Manager search), §12.3 SC
  (Manager rows on `ItemRow`).
- Code: `apps/desktop/src/features/sessions/NewSessionDialog.tsx` (the open effect ~92–114 with `nextSku()`, the SKU
  check ~158, `pickHit` ~241, `createAction` ~250, the Create row ~292, the `sku-entry` form ~308–336,
  `SKU_CHECK_DEBOUNCE_MS` ~22, `useDebounced`); `apps/desktop/src/features/form/ItemTypePicker.tsx` (`onChange` on each
  keystroke and pick); `apps/desktop/src/services/items.ts` (`nextSku(itemType = '')`, MGCc);
  `apps/desktop/src/phone/components/SessionsScreen.tsx` (`fresh` ~68, the facts read ~181–190, `skuOf` ~227,
  `ManagerGroup` ~283, the heading ~284, the two sheets ~289–301); `apps/desktop/src/phone/components/NewItemSheet.tsx`;
  `apps/desktop/src/phone/components/ManagerGroup.tsx` (`canStart` ~109–121); `apps/desktop/src/phone/api.ts` (`NewItem`
  ~288, `newItem` ~302, `request`); `apps/desktop/src/phone/state.ts` (`TEXT` ~69–96, `newItemHeading`);
  `apps/desktop/src/lib/query/readGuard.ts` (`PHONE_CLASSES` ON_DEMAND ~305).
- Tests to imitate: `features/manager/__tests__/mg8_search_group.test.tsx` (mocks, `open()`, `box()`),
  `features/sessions/__tests__/p59_item_type_picker.test.tsx` (choosing a type), `phone/__tests__/mgca_phone_cards.test.tsx`
  (`start`, `type`), `phone/__tests__/cr24_start_session.test.tsx` (the sheet, `posts`).

## What planning found (verified, 2026-12-14, HEAD `d8271ba6`)
- The Mac asks `nextSku()` once at open and once when an unfolded hit without a SKU is picked; it never asks again when
  the type changes. `ItemTypePicker` calls `onChange` on every keystroke as well as on a pick, so a follow without a
  settle delay would ask once per letter.
- The phone shows "New item · <SKU>" and lets a Manager hit be tapped only when the Mac proposed a SKU
  (`canStart={hit => fresh !== null && skuOf(hit) !== null}`; the heading needs `freshSku !== null`): with `sku_prefix`
  empty (the owner's case) every hit is greyed and "New item" is hidden. The sheet shows the SKU as text, not a box.
- `GET /items/new` (the facts) is read once per showing; a failure calls `onError` and leaves `fresh` null, which keeps
  every hit disabled for the whole showing.
- `FakeMac` answers any unregistered path with `200 {ok: true}` (`helpers.ts` ~86–90): a body without a `sku` key.
- `nextSku` is ON_DEMAND in `CLASSES`; `newItem` is ON_DEMAND in `PHONE_CLASSES`; every new export of `phone/api.ts`
  must be classified (`cr30_read_guard.test.ts`).

## Unit 1 — The Mac's SKU box follows the type

**Unit id:** `MGCd·U1` · **Rows:** MGCd·C1–C5 · **Changes app files:** yes

### Goal
The dialog implements §13 FT on the Mac: one follow effect over the settled type; typing stops it; picks restart it.

### Files
New: `apps/desktop/src/features/sessions/__tests__/mgcd_sku_box.test.tsx`. Edited:
`apps/desktop/src/features/sessions/NewSessionDialog.tsx`,
`apps/desktop/src/features/manager/__tests__/mg8_search_group.test.tsx` (declared).

### Core mechanisms
None (window behaviour; rows at the DOM with mocked services).

### Ordered tasks
1. In `NewSessionDialog`: a `skuTyped` flag (state plus a ref for the answer callbacks) reset on open, on `pickHit` and
   on the Create row; `follows = !skuTyped && !(picked?.sku)`; the settled type `useDebounced(itemType,
   SKU_CHECK_DEBOUNCE_MS)`; **one** effect over `[open, settledType, follows]` that asks `nextSku(settledType)` while
   `open && follows` and applies the answer (`proposal ?? ''`) only if it is still that effect's run and `skuTyped` is
   still false. Remove the open effect's own `nextSku()` call and `pickHit`'s (the effect covers both).
2. The SKU input's `onChange` sets `skuTyped`. A hit with its own SKU sets the box to it (no follow).
3. Re-derive `mg8_c4b`; tests C1–C5.

### Criteria (5 criteria, 16 rows)
Fixture: `listItemTypes` → `['Chair', 'Dining Chairs', 'Sofas']`; `nextSku` mocked by type: `''` → `VF-0421`,
`'Dining Chairs'` → `Ch1-141226`, `'Sofas'` → `Sf1-141226`, `'Chair'` → `null`; search text `oak` with no results, then
the Create “oak” row chosen. "Choose type X" = pick X in `ItemTypePicker` (labelled `Item type`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCd·C1(a) | the dialog's DOM | open; choose Create | `nextSku` was first called with `''`; the `SKU` box holds `VF-0421` | 05B Where it shows; House SKU 5 |
| MGCd·C1(b) | the same | then choose `Dining Chairs` | the box holds `Ch1-141226` | 05B "filled with the house SKU of the chosen type" |
| MGCd·C1(c) | the same | then choose `Sofas` | the box holds `Sf1-141226` | 05B "a changed type proposes again" |
| MGCd·C1(d) | the same | then choose `Chair` (answer `null`) | the box is empty; `Create session` is disabled | 05B House SKU 5 "the SKU box starts empty and is required" |
| MGCd·C1(e) | `createItem` | choose `Sofas` again; press `Create session` | `createItem` called once with `{ sku: 'Sf1-141226', title: 'oak', itemType: 'Sofas' }` | 05B "the SKU sent is what the box holds at confirmation" |
| MGCd·C1(f) | the settle delay | type `Din` then `Dining Chairs` into the type field within 100 ms | `nextSku` is called with `'Dining Chairs'` and never with `'Din'`; the box holds `Ch1-141226` | D35 |
| MGCd·C2(a) | the DOM | box at `Ch1-141226` (Dining Chairs); type `MY-1` in the box; choose `Sofas` | the box holds `MY-1`; Create sends `sku: 'MY-1'`, `itemType: 'Sofas'` | 05B "a typed SKU is kept" |
| MGCd·C2(b) | the same | clear the box (empty), then choose `Dining Chairs` | the box stays empty; `Create session` disabled | D36 |
| MGCd·C2(c) | the open-time answer held | `nextSku('')` unresolved; choose Create; type `MY-2`; resolve it with `VF-0421` | the box holds `MY-2` | 05B "a typed SKU is kept" |
| MGCd·C2(d) | reopening | after C2(a), close and reopen the dialog; choose Create | the box holds `VF-0421` (it follows again) | D36 |
| MGCd·C3(a) | a stale answer | `nextSku('Dining Chairs')` held; choose `Sofas` (answered); then resolve the held one | the box holds `Sf1-141226` at the end | 05B "follows the type" (the type chosen last), D35 |
| MGCd·C4(a) | a Manager hit without a SKU | `searchItemsSupplier` answers a hit `sku: null`, `barcode: 'PSMA-05'`, `proposed_type: 'Dining Chairs'`; pick it | the box holds `Ch1-141226`; `Barcode PSMA-05 · from Manager` shown; Create calls `itemPickSupplier` with `{ supplier_id, folded: null, sku: 'Ch1-141226', title: '', item_type: 'Dining Chairs', barcode: 'PSMA-05' }` | 09D §5 "if Manager has none: the house SKU of the chosen type", E38 |
| MGCd·C4(b) | the same, type changed | after picking C4(a)'s hit, choose `Sofas` | the box holds `Sf1-141226` | 05B "follows the type" |
| MGCd·C4(c) | a hit with its own SKU | a hit `sku: 'PSMT-03'`, `proposed_type: 'Chair'`; pick it; choose `Sofas` | the box holds `PSMT-03` before and after | 09D §5, 05B "A Manager hit that has its own SKU keeps it" |
| MGCd·C4(d) | back to Create | after C4(c), choose the Create “…” row | the box holds `Sf1-141226` (the proposal for the type in the field) | D36 |
| MGCd·C5(a) | a failed proposal | box at `Ch1-141226`; `nextSku('Sofas')` rejects; choose `Sofas` | the box still holds `Ch1-141226`; no `role="alert"` text appears | D37 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/sessions src/features/manager` · `npm run typecheck`

## Unit 2 — The phone's SKU box, and always startable

**Unit id:** `MGCd·U2` · **Rows:** MGCd·C6–C8 · **Changes app files:** yes

### Goal
§13 FT on the phone: `proposeSku` asks the Mac's `GET /items/sku`; the sheet's SKU is an editable, required box that
follows the type; "New item" and every Manager hit can be started once the facts are answered or refused.

### Files
New: `apps/desktop/src/phone/__tests__/mgcd_phone_sku.test.tsx`. Edited: `apps/desktop/src/phone/api.ts`
(`proposeSku`), `apps/desktop/src/phone/state.ts` (`TEXT.skuPlaceholder`), `apps/desktop/src/phone/components/
{NewItemSheet.tsx, SessionsScreen.tsx, ManagerGroup.tsx}`, `apps/desktop/src/lib/query/readGuard.ts` (`proposeSku` in
`PHONE_CLASSES` ON_DEMAND, reason "a new item's SKU must be fresh each time"), the declared phone tests, the guide files
below.

### Core mechanisms
None.

### Ordered tasks
1. `api.ts`: `proposeSku(token, itemType, signal?)` → `request<{ sku: string | null }>('GET',
   `/items/sku?item_type=${encodeURIComponent(itemType)}`, token, undefined, undefined, signal)`; register it.
2. `NewItemSheet` per §13 FT (props `sku: string | null`, `follows: boolean`, `propose`, `onStart(item_type, sku)`;
   `SKU_FOLLOW_MS = 250` exported).
3. `SessionsScreen`: the facts read sets `NO_FACTS = { sku: null, types: [], types_failed: true }` on failure (and still
   calls `onError`); the heading shows whenever `starting && fresh !== null`: `newItemHeading(fresh.sku)` when it has
   one, else `TEXT.newItem`; the "New item" sheet gets `sku={fresh.sku}`, `follows`; a picked hit's sheet gets
   `sku={picked.sku ?? fresh.sku}`, `follows={picked.sku === null}`, `proposedType`; `skuOf` goes; both sheets render
   when `fresh !== null`; `onStart` posts the box's trimmed value.
4. `ManagerGroup`: the `canStart` prop is removed; rows are never disabled.
5. Re-derive the declared phone tests; tests C6–C8; guide.

### Criteria (3 criteria, 14 rows)
Fixture: a paired phone with `start_session` (as `mgca_phone_cards.test.tsx`'s `start`), facts
`{ sku: <per row>, types: ['Chair', 'Dining Chairs', 'Sofas'], types_failed: false }`; the Mac answers
`GET /api/phone/v1/items/sku?item_type=Dining%20Chairs` → `{ sku: 'Ch1-141226' }`, `…=Sofas` → `{ sku: 'Sf1-141226' }`,
`…=Chair` → `{ sku: null }`; box text `oak` (or `PSMT` for Manager rows). Timers advance past `SKU_FOLLOW_MS` after
each choice.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCd·C6(a) | the phone's DOM | facts `sku: null` | a heading button `New item` (no SKU) is shown; tapping it opens the sheet with an empty `SKU` box and `Start shooting` disabled | 09D §5 "`New item` can always be started", E38 |
| MGCd·C6(b) | the same | facts `sku: 'PSM-0502'` | the heading button reads `New item · PSM-0502` (unchanged) | CR24 PS9 carried |
| MGCd·C6(c) | Manager rows | facts `sku: null`; Manager answers a hit with `sku: null`, `proposed_type: null` | the row is enabled; tapping it opens the sheet (empty box, barcode shown) | 09D §5 "A hit can always be tapped" |
| MGCd·C6(d) | facts refused | `GET /items/new` answered `503`; a Manager hit with `sku: null` | the row is enabled; tapping it opens the sheet with an empty `SKU` box and a typed type field (no radio group) | D38 |
| MGCd·C7(a) | the sheet's box | facts `sku: 'PSM-0502'`; open New item | an input labelled `SKU` holds `PSM-0502`, placeholder `Required`; it is editable | 05B "On the phone the New item sheet gains this editable SKU box" |
| MGCd·C7(b) | required | open New item; choose `Sofas`; clear the box; then type three spaces; then type `MY-1` | `Start shooting` disabled while the box is empty and while it holds only spaces; enabled with `MY-1` | 05B "(required)" |
| MGCd·C7(c) | what is sent | box `  MY-1 `, type `Sofas`, `Start shooting` | the Mac receives `POST /sessions/start` with `from: { kind: 'new', sku: 'MY-1', title: 'oak', item_type: 'Sofas' }` | 05B "the SKU sent is what the box holds at confirmation" |
| MGCd·C8(a) | follows the type | open New item (`PSM-0502`); choose `Dining Chairs`; then `Sofas` | the Mac received `GET /api/phone/v1/items/sku?item_type=Dining%20Chairs` then `…=Sofas`; the box holds `Ch1-141226`, then `Sf1-141226`; Start posts `sku: 'Sf1-141226'`, `item_type: 'Sofas'` | 05B "follows the type", 09D §5 "as the Mac's dialog does" |
| MGCd·C8(b) | no house prefix | then choose `Chair` | the box is empty; `Start shooting` disabled | 05B House SKU 5 |
| MGCd·C8(c) | typed over | box at `Ch1-141226`; type `MY-3`; choose `Sofas` | after the timers pass `SKU_FOLLOW_MS` and every request is answered, the box holds `MY-3`; Start posts `sku: 'MY-3'` | 05B "a typed SKU is kept" |
| MGCd·C8(d) | a stale answer | hold the Mac; choose `Dining Chairs`, then `Sofas`; release `Sofas`'s request, then `Dining Chairs`'s | the box holds `Sf1-141226` at the end | D35 |
| MGCd·C8(e) | a Manager hit without a SKU | facts `sku: null`; hit `sku: null`, `barcode: 'PSMA-05'`, `proposed_type: 'Dining Chairs'`; tap it | the sheet asks `item_type=Dining%20Chairs` when it opens (after `SKU_FOLLOW_MS`) and the box holds `Ch1-141226`; Start posts `from: { kind: 'supplier', supplier_id: 'itm_5', folded: null, sku: 'Ch1-141226', title: '', item_type: 'Dining Chairs', barcode: 'PSMA-05' }` | 09D §5 "picking a hit starts its session exactly as the Mac's pick does", E38 |
| MGCd·C8(f) | a hit with its own SKU | hit `sku: 'PSMT-01'`, `proposed_type: 'Chair'`; tap; choose `Sofas` | the box holds `PSMT-01` throughout; Start posts `sku: 'PSMT-01'`, `item_type: 'Sofas'` | 05B "A Manager hit that has its own SKU keeps it" |
| MGCd·C8(g) | a failed or malformed answer | box at `Ch1-141226`; the `Sofas` route answered `503` (then, in a second run, `200 {ok: true}`); choose `Sofas` | the box still holds `Ch1-141226`; no notice | D37, FT.5 |

### Unit test commands
`cd apps/desktop && npx vitest run src/phone src/lib/query` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8, a screen milestone)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test` (no Rust file changes here; if one does, also `cargo test -p psm-desktop --lib`).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md`: the New session dialog line (~1981, "Picking an unfolded hit opens the dialog's
  new-item step prefilled (SKU, else `nextSku()`…)") → the box follows the type (`nextSku(type)`, 250 ms settle, typed
  text kept); the phone's start flow (~2279): "New item" always offered, hits always tappable, the sheet's SKU box asks
  `GET /items/sku?item_type=`.
- `docs/guide/04_change_impact.md`: the item-commands row (~192) adds `mgcd_sku_box.test.tsx` and
  `mgcd_phone_sku.test.tsx` to its tests; "the follow rule lives in two screens (Mac dialog, phone sheet): change both".

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/sessions src/features/manager src/phone
src/lib/query` · `npm run typecheck`. The implementer's closing stamp stands. Also check by reading: one follow effect
per screen; a typed SKU is never replaced; no new class, inline style or colour; `canStart` gone; `proposeSku`
registered ON_DEMAND.

## Manual try-out (the narrative is built from this)
In this worktree (`~/Desktop/Developer/Photo-Session-Manager-sku`), with the local Manager up
(`tools/manager_local/run.sh up`) and the dev app on scratch data
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`), Settings → Manager holding the local
key, and **no SKU prefix** in Settings (the owner's case). The local Manager's five test pieces all have a SKU, so the
house SKU shows through Create and the type; a piece without a SKU behaves like step 2 (the automated tests cover it).
1. New session, type `oak`, choose Create “oak”: the SKU box is empty (no type yet). Choose the type `Dining Chairs`
   (type it if the shop's list is not there): the box shows `Ch1-<today as DDMMYY>`.
2. Change the type to `Sofas`: the box shows `Sf1-<today>`. Change it to a type that is not in the house list (for
   example `Chair`): the box empties and Create session waits for a SKU.
3. Choose `Dining Chairs` again, then type your own SKU over it, then change the type: your SKU stays.
4. Create the session with `Ch1-<today>`, then start another New session with `Dining Chairs`: it proposes
   `Ch2-<today>`.
5. Type `PSMT`, pick the "In Manager" card `PSMT-03`: the box shows `PSMT-03` and keeps it when you change the type.
6. On the phone (paired with the dev app), Start a new session, type `PSMT`: every "In Manager" card can be tapped, and
   "New item" is there even without a proposal. Tap "New item": the sheet has a SKU box; choose `Dining Chairs` and it
   shows `Ch<N>-<today>`; type over it and the type no longer changes it; Start shooting uses what the box holds.

## Review log

### 2026-12-14 — implement r1 (codex role, Claude Opus 5.5)
**Built.** U1 (`7360fe90`): `NewSessionDialog` has a `skuTyped` flag (state + ref) reset on open, on `pickHit` and on
the Create row, set by the SKU input's `onChange`; `follows = !skuTyped && !picked?.sku`; one effect over `[open,
settledType, follows]` asks `nextSku(settledType)` and applies `proposal ?? ''` only for its own run while untyped; the
open effect's and `pickHit`'s own `nextSku()` calls are gone. U2 (`0f290985`): `proposeSku` (ON_DEMAND);
`NewItemSheet` with an editable, required SKU box (`input.ph-step-input.ph-mono`, labelled by the existing "SKU" label,
placeholder `TEXT.skuPlaceholder`), one follow effect (`SKU_FOLLOW_MS = 250`), Start disabled on an empty/blank box and
sending the trimmed value; `SessionsScreen`: `NO_FACTS` on a refused facts read (still `onError`), heading "New item" /
"New item · <SKU>" whenever the facts are known, both sheets render once `fresh !== null`, `skuOf` removed, `propose`
refuses a malformed answer; `ManagerGroup` without `canStart`. Guide 02/04 updated.
**Assumptions.** (1) Mac "settled type" = `useDebounced(itemType, SKU_CHECK_DEBOUNCE_MS)` **and equal to the current
type**, so a reopened dialog does not ask the previous session's type while the debounce catches up (FT.3: the open ask is
`''`). (2) A Manager hit without a SKU keeps the box's current value until its type's answer arrives (no clearing in
between). (3) The phone sheet asks nothing for an empty type (FT.3); a typed type (facts refused) settles the same way.
(4) The phone's `propose` validates the answer's `sku` (string or `null`) in `SessionsScreen`; a malformed one is a
rejection that the sheet ignores (FT.5). (5) No abort signal on the phone's ask: a stale answer is dropped by the
effect's run flag (FT.2 "latest ask").
**Deviations.** `cr30_read_guard.test.ts` `cr31_c7c_every_phone_api_export_is_in_exactly_one_class` asserts the exact
`PHONE_CLASSES.ON_DEMAND` list; registering `proposeSku` (task U2·1) required adding it to that expected list — a
re-derivation the plan did not declare (old: 5 names; new: `proposeSku` after `newItem`).


### 2026-12-14 — review r1 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker `IMPLEMENTED`; checkpoints `7360fe90` (U1), `0f290985` (U2), closing `b6c9e02a` in `git log`.
**Verified correct.** Perimeter: `git diff --stat 7360fe90^ 0f290985` = the 16 declared paths (7 production, 2 new
tests, 5 re-derived tests, 2 guide files); the closing commit touches only this plan and the implementer handoff; no
"must stay green unchanged" file changed. Checks (review mode, once): `npx vitest run src/features/sessions
src/features/manager src/phone src/lib/query` 90 files, 762 passed; `npm run typecheck` clean. The implementer's closing
stamp stands (build, typecheck; `npm test` 2346/2348 with two timing flakes in untouched files, re-run alone 19/19).
By reading: the Mac has one follow effect over `[open, settledType, follows]`, the open effect's and `pickHit`'s own
`nextSku()` calls are gone, `skuTyped` (state + ref) is set by the SKU input and reset on open, on a hit and on the
Create row, and an answer is applied only for its own run while untyped (FT.1–FT.5); the phone sheet has one follow
effect (250 ms timer, run flag, typed ref), an `input.ph-step-input.ph-mono` labelled by the existing "SKU" label with
placeholder `Required`, Start disabled on an empty or blank box and sending the trimmed value; `SessionsScreen` sets
`NO_FACTS` on a refused facts read and still calls `onError`, offers "New item" whenever `fresh !== null`, starts a hit
from its own SKU else the facts' SKU, and refuses a malformed `sku`; `ManagerGroup` lost `canStart`, `skuOf` is gone;
`proposeSku` encodes the type and is ON_DEMAND (FT.6). No new class, inline style or colour. Each of the 30 rows has a
test at its boundary that asserts the exact outcome and fails on a wrong one (the stale-answer rows C3(a), C8(d)
resolve the older ask last; C1(f) fails without the settle; C8(g) malformed fails without the shape check). Declared
re-derivations change only what the plan lists; the `cr31_c7c` list entry is the disclosed, necessary consequence of
registering `proposeSku`. Guide 02/04 updated as listed. H1–H8 hold (the box only fills; creating still needs the
press; no live service in the suite). Assumptions (1)–(5) restate FT/D35–D37 choices; none contradicts 05B or 09D.
**Notes** (`backlog_manager/MGCd_sku_box_follows_type.md`): a reopened Mac dialog makes one dropped ask for the previous
type (confirmed with a scratch test, deleted); a hit without a SKU shows the previous box value until its answer; plans
adding a phone export must declare `cr31_c7c`; the MGCc hanging-Manager note carried.
