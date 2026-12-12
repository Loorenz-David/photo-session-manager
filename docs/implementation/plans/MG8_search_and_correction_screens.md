---
phase: MG8_search_and_correction_screens
title: Manager on screen — the "In Manager" group in the New session search (from 3 characters, Manager's order, category, upholstery and swatch, the preview as data, "· in Manager" on folded rows, waking, unavailable), picking a hit, the session menu's "Time on this item was wrong…" dialog, held completions on Settings → Manager and their Health name
difficulty: normal
projection: no
depends_on: [MG7_completion_outbox]
blocked_on: none
implementer: fable
---
# MG8 — Search group and correction screens (book `09D` §5, §7 (held rows shown), §8, card 5, card 7; M-MG6)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter = the handoff's declared paths over `fd4cf80f^..3ed0889a` (U1–U3 + close), deviations disclosed; Review mode + `src/phone` green once (685 passed in 82 files), typecheck clean; implementer's closing stamp (build, typecheck, `npm test` 2206/307) stands; all 33 rows have a boundary test that fails on a wrong outcome; no `https:` image source, the fold never computed in TypeScript; H1–H8 hold; 0 blocking, 5 notes in backlog_manager/MG8; 0 owner cards; handoff_MG8_search_and_correction_screens_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The photographer finds a piece in Manager while creating a session and picks it; a wrong time is corrected from the
session's ⋯ menu; the owner sees completions that wait on Settings → Manager and in Health. Everything uses MG6's and
MG7's commands and the kit's parts and tokens (card 7).
**Not here:** any backend change (a missing DTO field is an Assumption and a declared addition). **Also here (owner 2026-12-11):** the phone's "In Manager" group (Unit 3, master plan §11).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG8·C<n>(<row>)`. Tests are named after their row (`mg8_c2a_<slug>`).
- **Open details:** book `09D` §5, §7, §8, cards 5 and 7; `master_plan_manager.md` §4.6 (MG6–MG7 commands), §4.9
  (Search, Correction, Held), §6 D10, D11; the New session dialog's current behaviour (book `05B`); then the smallest
  option. Record each under **Assumptions**.
- §3's Perimeter rule applies. Existing New session and session-menu tests stay green unchanged (the group is absent
  when `searchItemsSupplier` answers `off`, which their mocks get by default: add `@/services/work` to their mocks only
  if a test fails on an unmocked call — declared re-derivation, named in the handoff).
- **Never in the suite:** the network. Tests mock `@/services/work`, `@/services/items`.
- **Test homes:** `apps/desktop/src/features/manager/__tests__/{mg8_search_group.test.tsx, mg8_correction.test.tsx,
  mg8_held.test.tsx}`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG8_search_and_correction_screens.md`.
- **Implementer:** `fable` (Claude Fable). Look: the group reads like the dialog's existing result groups; kit parts
  and tokens only.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The "In Manager" group, fold marks, states, picking | 5 | 14 | yes (features/manager, features/sessions) |
| U2 | Correction dialog; held rows on the page; Health name; guide | 4 | 9 | yes (features/manager, features/sessions, features/health, guide) |
| **Total** | | **9** | **23** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.6 (`items_search_supplier`, `items_search_supplier_stop`, `items_supplier_fold`,
  `items_supplier_image`, `item_pick_supplier`, `work_item`, `work_correct`, `work_correction_get`,
  `work_correction_stop`, `work_settings_get().held`), §4.9, §6 D10, D11.
- Code: `apps/desktop/src/features/sessions/NewSessionDialog.tsx` (debounces ~76–77, the shop search ~134, the SKU
  check ~151, `openAction` ~195 (adopt), `createAction` ~213, `nextSku` ~98); `apps/desktop/src/features/sessions/
  DeleteSession.tsx` (`SessionActionsMenu` ~31); `apps/desktop/src/features/health/HealthPage.tsx` (`names`, the rows
  ~49); `apps/desktop/src/features/manager/{ManagerPage.tsx, texts.ts}`; `apps/desktop/src/components/settings-kit/
  {Dialog.tsx, ItemList.tsx, StatusPill.tsx}`; `apps/desktop/src/services/events.ts` (`onWorkSearchReady`).

## What planning found (verified, 2026-12-11)
- The dialog keeps the Mac and shop answers in its own state (`localResults`, `shopResults`) per query; the fold is
  asked of the backend with those lists (`items_supplier_fold`), so the rule has one home (MG6).
- Health shows any item by `names[item.code] ?? item.code`: a name for `work_completions_held` is the only change there.
- Images come only as `data:` URLs (MG6): an `<img src>` with an `https:` address would break MC-MG14 §4.

## Unit 1 — "In Manager"

**Unit id:** `MG8·U1` · **Rows:** MG8·C1–C5 · **Changes app files:** yes

### Goal
`features/manager/ManagerGroup.tsx` inside `NewSessionDialog`: asks `searchItemsSupplier(text)` with the shop's
debounce once the trimmed text has 3…128 characters; renders the group per §4.9; asks `foldItemsSupplier` whenever the
Mac, shop or Manager answer for the current text changes; marks folded rows of the Mac and shop groups with
`· in Manager`; images via `itemsSupplierImage`; picking per MC-MG14 §3 through `itemPickSupplier`; on close
`searchItemsSupplierStop()`.

### Files
New: `apps/desktop/src/features/manager/{ManagerGroup.tsx, __tests__/mg8_search_group.test.tsx}`. Edited:
`apps/desktop/src/features/sessions/NewSessionDialog.tsx`, `apps/desktop/src/features/manager/texts.ts`.

### Criteria (5 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG8·C1(a) | from three characters | type `PS`, then `PSM` (fake timers past 300 ms) | no `searchItemsSupplier` call for `PS`; one for `PSM` | 09D §5, M-MG6 |
| MG8·C1(b) | the group's rows | answer with two hits (`PSMT-01` `PSMA-01` Armchair, upholstery `Velvet Moss`, preview and swatch; `PSMT-03` no category) | heading `In Manager`; rows in that order showing SKU, article number, category (none for the second), upholstery name and swatch; the preview image | 09D §5 |
| MG8·C1(c) | more, nothing | `truncated: true`; `hits: []` | the line `More in Manager: type more`; the text `Nothing in Manager` | 09D §5 |
| MG8·C2(a) | folded rows | Mac answer has `PSMT-01`; fold answer `{ folded: [{ row_key: <mac PSMT-01>, supplier_id: 'itm_1' }], left: ['itm_3'] }` | the Mac row reads `… · in Manager`; the group shows only `PSMT-03` | MC-MG14 §2, M-MG6 |
| MG8·C2(b) | only the current text | an answer for `PSM` arrives after the text became `PSMT-0` | it is not shown or folded | MC-MG14 §2 |
| MG8·C3(a) | off and unavailable | `{ state: 'off' }`; `{ state: 'unavailable' }` | no group at all; a small `Manager unavailable` note in place of the group; the Mac and shop groups unchanged | 09D §5, M-MG5 |
| MG8·C3(b) | waking | `{ state: 'waking' }`, then `work_search_ready { query: 'PSMT' }` while the text is `PSMT`, and the re-ask answers hits | `Starting Manager…` in the group; then the hits | D11, MC-MG15 |
| MG8·C3(c) | closing stops the wait | close the dialog while waking | `searchItemsSupplierStop()` once | MC-MG15 §2 |
| MG8·C4(a) | pick an unfolded hit | pick `PSMT-03` (`proposed_type` `Chair`) | the dialog's new-item step opens prefilled: SKU `PSMT-03`, barcode `PSMA-03`, type `Chair`; confirming calls `itemPickSupplier({ supplier_id: 'itm_3', folded: 'none', sku: 'PSMT-03', barcode: 'PSMA-03', item_type: 'Chair', title })` and opens the session as `createAction` does | card 5, MC-MG14 §3 |
| MG8·C4(b) | a hit without SKU | hit `{ sku: null, articleNumber: 'PSMA-05' }` | SKU prefilled from `nextSku()`; barcode `PSMA-05` | 09D §5 |
| MG8·C4(c) | pick a folded row | pick the Mac row `PSMT-01 · in Manager`; separately a folded shop row | `itemPickSupplier` with `folded: { mac: <item_id> }` / `{ shop: <external_id> }`; the session opens as for that row today | MC-MG14 §3 |
| MG8·C4(d) | 05B refusals shown | `itemPickSupplier` rejects with 05B's SKU-taken text | the text shown where the dialog shows `createItem`'s refusals; nothing opens | 05B |
| MG8·C5(a) | images only as data | the rendered group | every `<img>` in it has a `src` starting `data:`; no element has an `https:` image source | MC-MG14 §4, M-MG6 |
| MG8·C5(b) | a lost image | `itemsSupplierImage` resolves `null` | a neutral placeholder; no broken image | card 7 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/sessions` · `npm run typecheck`

## Unit 2 — Correction, held rows, Health

**Unit id:** `MG8·U2` · **Rows:** MG8·C6–C9 · **Changes app files:** yes

### Goal
`SessionActionsMenu` gains `Time on this item was wrong…` when `workItem(sessionId).correctable`; it opens
`CorrectionDialog` (kit `Dialog`) with §4.9's texts; the answer shown per state; `workCorrectionStop` on close.
`ManagerPage` shows `Completions waiting` from `held`. Health names `work_completions_held` `Manager completions`.

### Files
New: `apps/desktop/src/features/manager/{CorrectionDialog.tsx, HeldList.tsx}`,
`__tests__/{mg8_correction.test.tsx, mg8_held.test.tsx}`. Edited: `apps/desktop/src/features/sessions/
DeleteSession.tsx` (`SessionActionsMenu`), `apps/desktop/src/features/manager/{ManagerPage.tsx, texts.ts}`,
`apps/desktop/src/features/health/HealthPage.tsx` (`names`), `apps/desktop/src/lib/query/{keys.ts, reads.ts}`
(`workItem`), guide files below.

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG8·C6(a) | offered only when it can work | `workItem(7)` → `{ correctable: true }`; then `false` | the menu shows `Time on this item was wrong…`; with `false` it does not | 09D §8 |
| MG8·C7(a) | confirm and done | open it; the dialog shows the title, the body with the session's SKU, `Mark time as wrong`, `Cancel`; press `Mark time as wrong`; `workCorrect(7)` → `done` | text `Manager will use the typical time`; one call | 09D §8 |
| MG8·C7(b) | no time, failed | `no_time`; `failed` | `Manager has no time for this item`; `Manager unavailable` | 09D §8, D10 |
| MG8·C7(c) | waking | `waking`; then `work_changed` and `workCorrectionGet(7)` → `done` | `Starting Manager…`, then `Manager will use the typical time` | MC-MG13 §4, MC-MG15 |
| MG8·C7(d) | cancel and close | `Cancel` before confirming; closing while waking | no `workCorrect`; `workCorrectionStop(7)` once | MC-MG15 §2 |
| MG8·C8(a) | held rows | `held: [{ sku: 'PSMT-02', reason: 'key_refused' }, { sku: 'PSMT-03', reason: 'item_unclear' }]` | section `Completions waiting`, rows `PSMT-02 · Manager refused the key`, `PSMT-03 · Manager can't tell which item`, footnote `Saving this page sends them again.` | MC-MG12 §7, §4.9 |
| MG8·C8(b) | none | `held: []` | no section | MC-MG12 §7 |
| MG8·C9(a) | Health | `getHealth` returns `{ code: 'work_completions_held', ok: false, detail: '2 completion(s) to Manager waiting · Settings → Manager' }` | row named `Manager completions` with that detail | D9 |
| MG8·C9(b) | kit only | the dialog and the held list | kit `Dialog`, `ItemList`, buttons; no inline colour | card 7, KT.1 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/manager src/features/sessions src/features/health src/lib/query` ·
`npm run typecheck`

## Unit 3 — The phone's "In Manager" group (owner 2026-12-11; 09D §5, E35; master plan §11)

**Unit id:** `MG8·U3` · **Rows:** MG8·C10–C13 · **Changes app files:** yes

### Goal
`apps/desktop/src/phone/components/ManagerGroup.tsx` (new) in `SessionsScreen.tsx`'s start list, beside the Mac and
shop groups, in the phone's own look (`phone.css` tokens): the same rows and texts as the Mac group, `· in Manager` on
the folded Mac/shop rows, images from `managerImage` as data, tap → `startSession` with `{kind: 'supplier', …}` (an
unfolded hit first opens the phone's New item sheet prefilled, as `NewItemSheet` does for a new item).

### Files
New: `apps/desktop/src/phone/components/ManagerGroup.tsx`, `apps/desktop/src/phone/__tests__/mg8_phone_manager.test.tsx`.
Edited: `apps/desktop/src/phone/{api.ts, components/SessionsScreen.tsx, components/NewItemSheet.tsx (prefill), phone.css}`.

### Criteria (4 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG8·C10(a) | from three characters, at the shop's pace | type `PS`, then `PSM` (fake timers past the shop search delay) | no `searchManager` for `PS`; one for `PSM`; a stale answer for an older text is dropped | 09D §5 |
| MG8·C10(b) | the rows | answer `PSMT-01` (Armchair, upholstery, folded onto the Mac row) and `PSMT-03` (no category) | heading `In Manager`; only `PSMT-03` in the group; the Mac row reads `… · in Manager` | 09D §5, MC-MG14 §2 |
| MG8·C10(c) | more, nothing, unavailable, off | `truncated`; `items: []`; `state: 'unavailable'`; `state: 'off'` | `More in Manager: type more`; `Nothing in Manager`; `Manager unavailable`; no group | 09D §5, M-MG5 |
| MG8·C11(a) | waking | `state: 'waking'`, then hits on a re-ask | `Starting Manager…`; re-asked every 3 s while the box holds the text; no re-ask after the text changes | master plan §11, MC-MG15 |
| MG8·C11(b) | images as data | the rendered group | every `<img>` `src` starts `data:`; a `null` image → a neutral placeholder | MC-MG14 §4 |
| MG8·C12(a) | tap an unfolded hit | tap `PSMT-03` (`proposed_type` `Chair`) | the New item sheet opens prefilled (SKU `PSMT-03`, barcode `PSMA-03`, type `Chair`); confirming calls `startSession` with `{kind: 'supplier', supplier_id: 'itm_3', folded: null, sku: 'PSMT-03', title, item_type: 'Chair', barcode: 'PSMA-03'}` | card 5 |
| MG8·C12(b) | a hit without SKU | `{sku: null, articleNumber: 'PSMA-05'}` | SKU prefilled from the phone's `newItem` answer (next SKU); barcode `PSMA-05` | 09D §5 |
| MG8·C12(c) | tap a folded row | tap the Mac row `PSMT-01 · in Manager` | `startSession` with `{kind: 'supplier', folded: {kind: 'item', item_id}}`; the session opens as a Mac-row tap does | MC-MG14 §3 |
| MG8·C13(a) | refusals | `startSession` rejects `sku_in_shop` | the phone's existing refusal text for that code; nothing opens | 05B |
| MG8·C13(b) | the phone's look | the group | uses `phone.css` classes and tokens only; no inline colour | card 7 |

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
`cd apps/desktop && npm run build` · `npm run typecheck` · `npm test` (one after the other, never in the background,
never piped into `head`).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: `ManagerGroup` in `NewSessionDialog`, `CorrectionDialog` in the
  session menu, `HeldList` on the Manager page.
- `docs/guide/04_change_impact.md`: row **New session search ↔** the Manager group (fold by the backend, images as
  data URLs).

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/manager src/features/sessions
src/features/health src/lib/query` · `npm run typecheck`. The implementer's closing stamp stands. Also check by
reading: no `https:` image source in `features/manager/`; the fold is never computed in TypeScript.

## Manual try-out (the narrative is built from this)
With the local Manager up and the dev app configured as in MG2:
1. New session: type `PSM`. A group **In Manager** lists `PSMT-01`…`PSMT-05` with their article numbers; `PSMT-01`
   shows **Armchair** and its upholstery.
2. Pick `PSMT-03`: the new item form is filled (SKU `PSMT-03`, barcode `PSMA-03`); confirm and shoot.
3. Make a local item `PSMT-02` the usual way first, then type `PSMT-02` in New session: the Mac row says
   **· in Manager** and the group does not repeat it.
4. After tracking time on `PSMT-01` (MG3's steps), open its session's ⋯ menu: **Time on this item was wrong…** →
   **Mark time as wrong**: **Manager will use the typical time**. `tools/manager_local/run.sh read PSMT-01` shows the
   step marked. Do the same on `PSMT-05` after tracking nothing: the menu item is not there (no recorded time known).
5. On the paired phone: start a session, type `PSM`: the same **In Manager** group; tap `PSMT-04`, confirm, and the
   session opens on the phone and the Mac.
6. Replace the key with `wrong` and publish something: Settings → Manager shows **Completions waiting**; Health shows
   **Manager completions**. Paste the right key back and save: the list empties.

## Review log

### 2026-12-12 — implement r1 (fable)
**Built.** U1: `features/manager/ManagerGroup.tsx` (`useManagerSearch`, `ManagerGroup`) in `NewSessionDialog`: Manager
asked at the shop's debounce for 3…128 characters, only the current text's answer shown or folded, the fold asked of the
Mac (`foldItemsSupplier`, rows keyed `mac:<id>` / `shop:<external id>`), `· in Manager` on folded rows, the group's
lines (`More in Manager: type more`, `Nothing in Manager`, `Starting Manager…`, the `Manager unavailable` note), images
only from `data:` answers, picking (the new-item step prefilled; folded rows through `itemPickSupplier`), stop on close.
U2: `CorrectionDialog` (kit `Dialog`, buttons, `StatusPill`) from `SessionActionsMenu` when `reads.workItem` says
`correctable`; `HeldList` (kit `ItemList`) on `ManagerPage`; Health's name; `qk.workItem` / `reads.workItem`; guide.
U3: the phone's `phone/components/ManagerGroup.tsx` in `SessionsScreen`, `searchManager` / `managerImage` and
`StartFrom` `supplier` in `phone/api.ts`, `NewItemSheet` prefill (`barcode`, `proposedType`), `phone.css`.

**Assumptions (smallest option; details in the handoff).**
- The pick's `folded` uses the binding's real shape (`null`, `{kind:'item', item_id}`, `{kind:'shop', external_id}`), not
  the criteria table's shorthand (`'none'`, `{mac}`, `{shop}`); §4.6 names the same three cases.
- An unfolded pick sends `title: ''` (Manager gives no title; the Mac then names the item by its SKU, `pick_supplier`).
  The typed search text is not used as the title.
- The barcode in the new-item step is shown, not editable (`Barcode PSMA-03 · from Manager`).
- Hits show once the Mac's fold has answered; a failed fold shows every hit unfolded; when every hit folded and nothing
  is truncated there is no group. A failed search command shows no group (as `off`).
- `searchItemsSupplierStop` is called on close only when Manager was asked since the dialog opened; `work_search_ready`
  is listened to only while the group waits.
- The correction is asked for (`workItem`) each time the menu opens, not for every row of the list. The dialog's SKU is
  read with `sessionDeletePreview` (the menu has only the session id; no caller or DTO changed). `idle` reads
  `Sending…`; after sending the one button is `Close`; `workCorrectionStop` is called on close whenever it was sent.
- Held list: heading without a count; a reason this window does not know is shown as it came.
- Phone: a hit without SKU needs the Mac's next SKU (`newItem`), else its row cannot be tapped; C13(a) is tested with
  the wire's real code (`sku_collision`, which MG6·U4 sends for both 05B refusals) → `That SKU is taken. Try again.`;
  a failed Manager search is silent (no toast); `Nothing found` is not shown while Manager has hits.

**Deviations.**
- `features/manager/manager.css` edited (not in U1/U2's lists): layout of the group's facts, the swatch and the dialog's
  sentence; tokens only.
- `phone/state.ts` (the phone's `TEXT`), `lib/query/readGuard.ts` (`PHONE_CLASSES.ON_DEMAND` gains `searchManager`,
  `managerImage`) and the guard's own row test `cr30_read_guard.test.ts` `cr31_c7c` (its expected list gains the two
  names: a declared re-derivation, the tripwire satisfied) edited though not in U3's list.
- The plan header says 2 units (9 criteria, 23 rows); the file holds 3 (13 criteria, 33 rows). All three were built.
- No existing New session or session-menu test needed a mock change.

**For the reviewer.** No Rust file changed (no cargo run). The fold is never computed in TypeScript: the Mac window asks
`foldItemsSupplier`, the phone reads each hit's `folded`. No `https:` image source: both image components put a URL in
`<img>` only when it starts with `data:` (`mg8_c5a`, `mg8_c11b` plant an `https:` answer). Not tried by hand against the
local Manager in this session.

### 2026-12-12 — review r1 (opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `fd4cf80f` (U1), `ad6e5704` (U2), `54ad42f0` (U3) and close `3ed0889a` in
`git log`; worktree clean.
**Perimeter.** `git show --stat` per checkpoint = the handoff's declared files exactly (production 18, tests 5 incl. the
one re-derived `cr30_read_guard` expectation, guide 2, plan + handoff). Beyond-list files (`manager.css`,
`phone/state.ts`, `readGuard.ts`, `cr30_read_guard.test.ts`) are disclosed deviations; none is a backend file.
**Checks (Review mode, once; `src/phone` added because U3 changes it).** `npx vitest run src/features/manager
src/features/sessions src/features/health src/lib/query src/phone`: 685 passed in 82 files. `npm run typecheck`: clean.
The implementer's closing stamp (build, typecheck, `npm test` 2206/307) stands; nothing contradicts it.
**Verified correct.**
- Search group (C1–C3). `useManagerSearch` asks once per debounced trimmed text of 3…128 characters (`[...text].length`);
  an answer is kept only when its ask is the latest **and** the box still holds its text, and only `answer.query ===
  title` is shown or folded (C2(b)). The fold is asked of the Mac (`foldItemsSupplier`) with the dialog's rows keyed
  `mac:<id>` / `shop:<external_id>`, re-asked when the hits or either row list changes, stale fold answers dropped by
  a counter; hits render only after the fold answers, so a piece is never shown twice. `off` → no group, `unavailable`
  → the note outside the group, Mac and shop groups untouched (M-MG5). `work_search_ready` is listened to only while
  waking and re-asks only for the box's current text. Stop on close runs in the `open` effect's cleanup, once, only
  if Manager was asked.
- Picking (C4). Unfolded: the new-item step prefilled (SKU or `nextSku()`, proposed type, barcode shown); Create calls
  `itemPickSupplier({folded: null, …})` instead of `createItem`, then the same `proceed` as `createAction`. Folded:
  `openAction` picks through the Mac (`{kind:'item'}` / `{kind:'shop'}`; the window no longer calls `adoptItem`), then
  opens as that row does. Refusals go through the dialog's existing `errorText` → `role="alert"`. The binding's
  `folded` shape is the plan's shorthand made real (§4.6 names the same three cases).
- Images (C5, C11(b)). Both image components put a URL in `<img>` only when it starts with `data:`; otherwise the
  neutral tile. `grep https:` over `features/manager/` and the phone group (non-test): nothing.
- Correction (C6–C7). The menu item appears only when `reads.workItem(sessionId)` answers `correctable` (read fresh at
  each opening; a failed read hides it). Nothing is sent before `Mark time as wrong`; `sent` guards a second send;
  answers map per §4.9 and D10 (anything else → `Manager unavailable`). While `waking`/`idle` it re-reads
  `workCorrectionGet` at each `work_changed`, which the backend emits when a correction's wake ends
  (`wake.rs` `ended_corrections`). Close after sending → `workCorrectionStop` once; Cancel sends nothing.
- Held and Health (C8–C9). `HeldList` returns nothing for `[]`, else the kit `ItemList` with `heldLine` (§4.9's six
  reasons word for word) and the footnote; Health's `names` gains `work_completions_held`. Kit parts only; no inline
  style in either surface.
- Phone (C10–C13). Same 3…128 rule at `SHOP_SEARCH_MS`, the older text's request aborted; waking re-asks every 3 s
  while the box holds the text (the timer is cleared on change); the fold is the Mac's (`folded` on each hit, only
  looked up). Unfolded tap → `NewItemSheet` prefilled → `startSession({kind:'supplier', folded:null, title:''})`;
  folded Mac/shop row → `{kind:'supplier', folded}` directly. C13(a) uses the wire's real code: `phone/wire.rs` maps
  both `SkuCollision` and `SkuInShop` to `sku_collision`, so the test's input is what the phone receives.
- Every one of the 33 rows has its test at the row's boundary (the dialog, the menu, the page, the phone screen over
  the fake Mac), and each asserts the exact outcome, so a wrong outcome fails it. No orphan tests.
- Hard constraints: no Rust file changed (H7, H8 untouched; the fold stays in the backend); the correction write to
  Manager happens only after its confirmation; no network in tests; no key in the window.
**Assumptions.** None contradicts 09D; all go to the owner narrative in plain words.
**Notes (backlog_manager/MG8_search_and_correction_screens.md).** (1) Held rows are kit buttons that do nothing. (2)
Below 3 characters while waking, the Mac's old search stays a joiner until close. (3) `mg8_c13b` also asserts on
source text. (4) The correction dialog borrows `sessionDeletePreview` for its SKU. (5) Lesson: the plan's and §7's
unit/criteria/row counts predate Unit 3; Review mode omits `src/phone`.
**Probes.** None (flow §4: the mutation regime is off). No file outside this review's documents was touched.
