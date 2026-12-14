---
plan: MGCd_sku_box_follows_type
role: implement
round: 1
state: DONE
date: 2026-12-14
actor: codex (run on Claude Opus 5.5, plan `implementer: opus`)
---
# Handoff — MGCd_sku_box_follows_type, implement r1

Gate: intention RATIFIED; `MGCc_house_sku` Tracker APPROVED (2026-12-14); MGCd was NOT_STARTED. Passed.

## What was built
- **Mac, New session.** The SKU box of a new item now follows the chosen type. It shows the house SKU for that type
  (for example `Ch1-141226` for Dining Chairs) and asks again a quarter of a second after the type stops changing. If
  you type in the box, or clear it, it stops following until the dialog is opened again or you pick another start
  (a Manager card or Create). A Manager card that has its own SKU keeps it. A card without one gets the house SKU for
  its type. Only the answer for the type chosen last is used, and a failed proposal leaves the box as it is, with no
  message.
- **Phone, New item sheet.** The SKU is now an editable, required box (placeholder "Required"). It follows the type the
  same way: `GET /items/sku?item_type=…`, a 250 ms settle, only the latest answer used, and a failed or malformed answer
  leaves the box alone. Start shooting is disabled while the box is empty or holds only spaces, and it sends the
  trimmed value.
- **Phone, always startable.** "New item" is offered whenever the Mac's New item facts are known. Without a proposal
  it is just "New item", and with one it still reads "New item · <SKU>". Every "In Manager" card can be tapped. If the
  facts are refused, the sheet still opens with an empty SKU box and a typed type.
- Guide: `02_architecture.md` (New session dialog, phone start flow) and `04_change_impact.md` (item-commands row:
  the follow rule lives in two screens).

## Tests → criterion rows
U1: `apps/desktop/src/features/sessions/__tests__/mgcd_sku_box.test.tsx`
| Row | Test |
|---|---|
| C1(a) | `mgcd_c1a_create_starts_with_the_no_type_proposal` |
| C1(b)–(e) | `mgcd_c1b_to_c1e_the_box_follows_each_chosen_type_and_create_sends_it` (one sequence, as the rows chain) |
| C1(f) | `mgcd_c1f_a_type_still_being_typed_is_not_asked` |
| C2(a), C2(d) | `mgcd_c2a_c2d_a_typed_sku_is_kept_until_the_dialog_opens_again` |
| C2(b) | `mgcd_c2b_a_cleared_box_stays_empty` |
| C2(c) | `mgcd_c2c_a_late_open_answer_does_not_replace_typed_text` |
| C3(a) | `mgcd_c3a_only_the_type_chosen_last_is_applied` |
| C4(a), C4(b) | `mgcd_c4a_c4b_a_manager_hit_without_sku_gets_the_house_sku_of_its_type` |
| C4(c), C4(d) | `mgcd_c4c_c4d_a_hit_with_its_own_sku_keeps_it_and_create_follows_again` |
| C5(a) | `mgcd_c5a_a_failed_proposal_keeps_the_box_and_says_nothing` |

U2: `apps/desktop/src/phone/__tests__/mgcd_phone_sku.test.tsx`
| Row | Test |
|---|---|
| C6(a) | `mgcd_c6a_new_item_without_a_proposal_is_offered_and_opens_an_empty_box` |
| C6(b) | `mgcd_c6b_new_item_with_a_proposal_reads_as_before` |
| C6(c) | `mgcd_c6c_a_hit_without_sku_or_type_can_be_tapped` |
| C6(d) | `mgcd_c6d_refused_facts_still_open_the_sheet_with_a_typed_type` |
| C7(a) | `mgcd_c7a_the_sheet_has_an_editable_sku_box` |
| C7(b), C7(c) | `mgcd_c7b_c7c_the_box_is_required_and_its_trimmed_value_is_sent` |
| C8(a), C8(b) | `mgcd_c8a_c8b_the_box_follows_the_type`, `mgcd_c8a_start_posts_the_followed_sku` |
| C8(c) | `mgcd_c8c_a_typed_sku_is_kept` |
| C8(d) | `mgcd_c8d_only_the_type_chosen_last_is_applied` |
| C8(e) | `mgcd_c8e_a_manager_hit_without_sku_gets_the_house_sku_of_its_type` |
| C8(f) | `mgcd_c8f_a_hit_with_its_own_sku_keeps_it` |
| C8(g) | `mgcd_c8g_a_failed_answer_keeps_the_box`, `mgcd_c8g_a_malformed_answer_keeps_the_box` |

Declared re-derivations (old → new):
- `mg8_search_group.test.tsx` `mg8_c4b_…`: `nextSku` called twice with no argument, the count asserted right after the click → called once with `''` at open, then the test waits for `toHaveBeenLastCalledWith('Chair')`. The box (`PSM-0042`) and the pick call are unchanged.
- `mgca_phone_cards.test.tsx` `mgca_c11b_no_picture_and_a_hit_that_cannot_start` → renamed `mgca_c11b_no_picture_and_a_hit_without_sku_still_starts`; the no-SKU row went from `disabled === true` to `false`. `mgca_c11c_…`: `PSMT-01` is now read from the sheet's `SKU` box value instead of as text.
- `cr24_start_session.test.tsx` `cr24_c10a_…`: `PSM-0502` is read from the box. The posted body is unchanged.
- `mg8_phone_manager.test.tsx` `mg8_c12a_…` (`PSMT-03`) and `mg8_c12b_…` (`PSM-0502`): the SKU is read from the box. The posted bodies are unchanged.

## Assumptions
1. On the Mac, the "settled type" is the debounced type, and only when it equals the current type. This stops a
   reopened dialog from asking for the previous session's type while the debounce catches up (FT.3 says the open ask is
   `''`). The ask therefore happens once the type has stood still for 250 ms.
2. When a Manager card without a SKU is picked, the box keeps its current value until the answer for the card's type
   arrives. It is not cleared in between.
3. The phone sheet asks nothing while the type is empty (FT.3). A typed type (facts refused) settles the same way as a
   chosen one.
4. The phone checks the answer's shape in `SessionsScreen.propose`. A `sku` that is neither a string nor `null` counts
   as a failed answer, and the sheet ignores it (FT.5).
5. The phone's ask carries no abort signal. A stale answer is dropped by the effect's run flag, which meets FT.2's
   "latest ask" rule.

## Deviations
- `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts` `cr31_c7c_every_phone_api_export_is_in_exactly_one_class`
  asserts the exact `PHONE_CLASSES.ON_DEMAND` list. Registering `proposeSku` (task U2·1) made that test fail, so I added
  `'proposeSku'` to the expected list. This re-derivation was not declared in the plan, but it follows from the plan's
  own task. Old: `['hello','searchShop','newItem','searchManager','managerImage']`. New: `proposeSku` inserted after
  `newItem`.
- No Rust file changed.

## Files changed (declared write perimeter)
Production: `apps/desktop/src/features/sessions/NewSessionDialog.tsx`, `apps/desktop/src/phone/api.ts`,
`apps/desktop/src/phone/state.ts`, `apps/desktop/src/phone/components/NewItemSheet.tsx`,
`apps/desktop/src/phone/components/SessionsScreen.tsx`, `apps/desktop/src/phone/components/ManagerGroup.tsx`,
`apps/desktop/src/lib/query/readGuard.ts`.
Tests (new): `apps/desktop/src/features/sessions/__tests__/mgcd_sku_box.test.tsx`,
`apps/desktop/src/phone/__tests__/mgcd_phone_sku.test.tsx`.
Tests (re-derived): `features/manager/__tests__/mg8_search_group.test.tsx`, `phone/__tests__/mgca_phone_cards.test.tsx`,
`phone/__tests__/cr24_start_session.test.tsx`, `phone/__tests__/mg8_phone_manager.test.tsx`,
`lib/query/__tests__/cr30_read_guard.test.ts` (see Deviations).
Docs: `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`,
`docs/implementation/plans/MGCd_sku_box_follows_type.md` (Tracker line, Review log), this handoff.
No mutation-probe files. No archgraph delta. The reviewer notes file `backlog_manager/MGCd_…` is the reviewer's to write.

## Checkpoint SHA
- U1: `7360fe90`
- U2: `0f290985`
- Closing (tracker, review log, handoff): the `CHECKPOINT (not approved): MGCd close` commit after these (see `git log`).

## Stamp
- `cd apps/desktop && npm run build`: exit 0
- `npm run typecheck`: exit 0
- `npm test`: 2346 passed, 2 failed, 330 files. Both failures are in files this phase did not touch:
  `features/labels/__tests__/l4_label_result.test.tsx` `l4_c9d_…` and
  `features/workspace/__tests__/p33_split_grid.test.tsx` `C4(d)`. Each hit its ~1 s `waitFor` limit under full-suite load.
  Re-run alone, both files pass (19/19). These are pre-existing timing flakes.
- Per unit: `npx vitest run src/features/sessions src/features/manager` 204/204; `npx vitest run src/phone src/lib/query` 558/558; typecheck green after each unit.

## Manual try-out
In `~/Desktop/Developer/Photo-Session-Manager-sku`, start the local Manager (`tools/manager_local/run.sh up`) and the
dev app on scratch data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`). Settings →
Manager should hold the local key, with no SKU prefix in Settings.
1. New session: type `oak` and choose Create "oak". The SKU box is empty because no type is chosen yet. Choose
   `Dining Chairs` and the box shows `Ch1-<today DDMMYY>`.
2. Change the type to `Sofas` and the box shows `Sf1-<today>`. Change it to `Chair`: the box empties and Create
   session waits for a SKU.
3. Choose `Dining Chairs` again, type your own SKU over it, then change the type: your SKU stays.
4. Create the session with `Ch1-<today>`. A new session with `Dining Chairs` then proposes `Ch2-<today>`.
5. Type `PSMT` and pick the "In Manager" card `PSMT-03`. The box shows `PSMT-03` and keeps it when you change the type.
6. On the paired phone: Start a new session and type `PSMT`. Every "In Manager" card can be tapped, and "New item" is
   there. Tap "New item" and choose `Dining Chairs`: the SKU box shows `Ch<N>-<today>`. Type over it and changing the
   type no longer replaces it. Start shooting uses what the box holds.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
