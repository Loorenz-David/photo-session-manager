---
plan: MG8_search_and_correction_screens
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: fable
---
# MG8 — Manager on screen (search group, correction, held completions, the phone's group): implement r1

Gate: intention RATIFIED; `MG7_completion_outbox` APPROVED; MG8 was NOT_STARTED. Three units built and committed in
order; the closing gate ran once and is green. Nothing needs the owner.

## What was built
- **Finding a piece in Manager (Mac).** In New session, from three typed characters, a group **In Manager** lists
  Manager's pieces in Manager's order: SKU, article number, category, upholstery with its swatch, and the preview
  photo. A piece that is already a row of this Mac or of the shop is not repeated: that row reads **· in Manager**.
  "More in Manager: type more", "Nothing in Manager", "Starting Manager…" (the hits appear by themselves when Manager
  is up) and a small "Manager unavailable" note are shown in their cases; with Manager off the dialog is as before.
- **Picking a piece.** Picking a Manager piece opens the usual new-item step already filled (SKU, or the next proposed
  SKU when Manager has none; the proposed type; the article number shown as the barcode). Create session makes the
  item with its Manager link. Picking a row marked "· in Manager" opens it as before and adds the link. A refused SKU
  is shown where the dialog shows its other refusals; nothing opens.
- **Correcting a wrong time.** A session's ⋯ menu shows **Time on this item was wrong…** only when it can work. It asks
  for confirmation, sends once, and shows Manager's answer ("Manager will use the typical time", "Manager has no time
  for this item", "Starting Manager…", "Manager unavailable"). Cancel sends nothing.
- **Completions that wait.** Settings → Manager lists **Completions waiting** (SKU and why) with "Saving this page
  sends them again."; Health names the item **Manager completions**.
- **The phone.** The phone's start list has the same **In Manager** group, marks and texts; tapping a piece opens the
  New item sheet filled in, tapping a marked row starts it directly.

Technical: `features/manager/{ManagerGroup.tsx, CorrectionDialog.tsx, HeldList.tsx, texts.ts}`;
`features/sessions/{NewSessionDialog.tsx, DeleteSession.tsx}`; `lib/query/{keys.ts, reads.ts}` (`workItem`);
`phone/components/ManagerGroup.tsx`, `phone/api.ts` (`searchManager`, `managerImage`, `StartFrom` `supplier`). The fold
is the Mac's (`foldItemsSupplier`; on the phone each hit's `folded`); images are put in an `<img>` only from a `data:`
answer. No backend change, no new DTO field.

## Tests → criterion rows
One behaviour test per row; commands mocked at `services/work.ts`, `services/items.ts` (Mac) and the tests' `FakeMac`
(phone). Never the network.

| Row | Test | File |
|---|---|---|
| C1(a) | `mg8_c1a_manager_is_asked_from_three_characters` | `features/manager/__tests__/mg8_search_group.test.tsx` |
| C1(b) | `mg8_c1b_the_group_lists_the_hits_in_managers_order_with_their_facts_and_images` | same |
| C1(c) | `mg8_c1c_more_and_nothing` | same |
| C2(a) | `mg8_c2a_a_folded_hit_marks_its_mac_row_and_leaves_the_group` | same |
| C2(b) | `mg8_c2b_an_answer_for_an_older_text_is_not_shown_or_folded` | same |
| C3(a) | `mg8_c3a_off_shows_no_group_and_unavailable_a_small_note` | same |
| C3(b) | `mg8_c3b_waking_says_so_and_shows_the_hits_when_manager_is_ready` | same |
| C3(c) | `mg8_c3c_closing_the_dialog_stops_the_wait` | same |
| C4(a) | `mg8_c4a_picking_an_unfolded_hit_prefills_the_new_item_step_and_confirming_picks_it` | same |
| C4(b) | `mg8_c4b_a_hit_without_sku_gets_the_proposed_sku` | same |
| C4(c) | `mg8_c4c_picking_a_folded_row_picks_through_the_mac_and_opens_as_that_row_does` (Mac row, then shop row) | same |
| C4(d) | `mg8_c4d_a_refused_pick_shows_the_refusal_and_opens_nothing` | same |
| C5(a) | `mg8_c5a_an_image_is_shown_only_from_a_data_address` (an `https:` answer is planted and must not render) | same |
| C5(b) | `mg8_c5b_a_lost_image_leaves_a_neutral_tile` | same |
| C6(a) | `mg8_c6a_the_correction_is_offered_only_when_it_can_work` | `features/manager/__tests__/mg8_correction.test.tsx` |
| C7(a) | `mg8_c7a_confirming_marks_the_time_once_and_says_what_manager_will_do` | same |
| C7(b) | `mg8_c7b_no_time_and_failed_have_their_own_words` | same |
| C7(c) | `mg8_c7c_waking_waits_and_shows_the_answer_when_it_changes` | same |
| C7(d) | `mg8_c7d_cancel_sends_nothing_and_closing_while_waking_stops_the_wait` | same |
| C8(a) | `mg8_c8a_held_completions_are_listed_with_their_reason` | `features/manager/__tests__/mg8_held.test.tsx` |
| C8(b) | `mg8_c8b_no_held_completion_no_section` | same |
| C9(a) | `mg8_c9a_health_names_the_held_completions` | same |
| C9(b) | `mg8_c9b_the_dialog_and_the_held_list_are_kit_parts_without_inline_colour` | `mg8_correction.test.tsx` |
| C10(a) | `mg8_c10a_manager_is_asked_from_three_characters_at_the_shops_pace_and_a_stale_answer_is_dropped` | `phone/__tests__/mg8_phone_manager.test.tsx` |
| C10(b) | `mg8_c10b_unfolded_hits_form_the_group_and_a_folded_one_marks_its_mac_row` | same |
| C10(c) | `mg8_c10c_more_nothing_unavailable_and_off` | same |
| C11(a) | `mg8_c11a_waking_asks_again_every_three_seconds_while_the_box_holds_the_text` | same |
| C11(b) | `mg8_c11b_images_are_shown_only_as_data_and_a_lost_one_leaves_a_neutral_tile` | same |
| C12(a) | `mg8_c12a_tapping_an_unfolded_hit_opens_the_new_item_sheet_prefilled_and_confirming_starts_it` | same |
| C12(b) | `mg8_c12b_a_hit_without_sku_starts_with_the_macs_next_sku` | same |
| C12(c) | `mg8_c12c_tapping_a_folded_mac_row_starts_through_the_pick_and_opens_as_that_row_does` | same |
| C13(a) | `mg8_c13a_a_refused_start_goes_back_with_the_phones_notice` | same |
| C13(b) | `mg8_c13b_the_group_uses_the_phones_classes_and_tokens_only` | same |

33 rows, 33 tests (14 + 9 + 10). No unit tests beyond the rows (the plan lists no core mechanism). No red baseline was
recorded before the production edits (the tests were written after each unit's code); I say so rather than reconstruct one.

Rows whose assertion differs from the row's wording, and why:
- **C4(a), C4(c):** the call is asserted with the binding's `folded` (`null`, `{kind:'item', item_id}`,
  `{kind:'shop', external_id}`), not `'none'` / `{mac}` / `{shop}`; C4(a) asserts `title: ''`.
- **C13(a):** the row names `sku_in_shop`; the test answers what the Mac's route really sends for that refusal (code
  `sku_collision`, the message naming `sku_in_shop`; MG6's handoff) and expects the phone's text for it,
  `That SKU is taken. Try again.`.

## Assumptions
1. **The pick's shape** is the generated binding's, not the criteria table's shorthand (see above).
2. **Title of an item made from a Manager piece:** `title: ''`, so the Mac names it by its SKU (`pick_supplier`'s rule).
   The typed search text ("PSM") is not used as a title. Folded rows send the row's own SKU, title and type.
3. **The barcode is shown, not editable,** in the new-item step (`Barcode PSMA-03 · from Manager`) and on the phone's
   sheet.
4. **Hits appear once the Mac has answered the fold** (so a piece is never shown twice for a moment). If the fold cannot
   be asked, every hit stays in the group unmarked. When every hit folded and nothing is truncated, no group shows.
5. **A failed search command shows no group** (as `off`); Manager's own failures come as `unavailable` from the Mac.
6. **Stop on close** is sent only when Manager was asked since the dialog opened.
7. **`work_search_ready` is listened to only while the group waits** (`Starting Manager…`).
8. **Images** are asked only for hits the Mac says have one (Mac window); on the phone, whose hits carry no such flag,
   the preview of every hit and the swatch of every hit with upholstery are asked.
9. **A hit without SKU** is named by its article number in the list.
10. **The correction is asked for when the menu opens** (one `workItem` read per opening), not for every row of the
    sessions list.
11. **The dialog's SKU** is read with `sessionDeletePreview(sessionId)` (the menu only has the session id; no caller,
    command or DTO changed). Until it answers the sentence says "this item".
12. **Not answered yet** (`idle`) reads `Sending…`; after sending the dialog has one button, `Close`;
    `workCorrectionStop` is sent on close whenever the correction was sent (also after a final answer).
13. **Held list:** the heading has no count; an unknown reason is shown as its code.
14. **Phone:** a hit without SKU can be tapped only when the Mac proposed a next SKU (`newItem`); a failed Manager
    search shows nothing and raises no notice; `Nothing found` is not shown while Manager has hits; the mark
    `· in Manager` follows the row's title.

## Deviations
- `apps/desktop/src/features/manager/manager.css` edited (not in U1/U2's file lists): layout rules for the group's
  facts line, the swatch and the dialog's sentence. Tokens only, no colour of its own.
- `apps/desktop/src/phone/state.ts` edited (not in U3's list): the phone's texts live in its `TEXT`.
- `apps/desktop/src/lib/query/readGuard.ts` edited (not in U3's list): `PHONE_CLASSES.ON_DEMAND` gains `searchManager`
  and `managerImage`; the inherited guard requires every export of `phone/api.ts` to be classified.
- **One existing test changed:** `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`, `cr31_c7c`: its expected
  ON_DEMAND list gains the two names (a declared re-derivation; the guard is satisfied, not loosened).
- `docs/guide/02_architecture.md` is in both the U2 and the U3 commit (the phone paragraph came with U3).
- The plan header and the master plan's §7 table say 2 units (9 criteria, 23 rows); the plan file holds 3 units
  (13 criteria, 33 rows). All three were built. The table is not mine to edit.
- No existing New session or session-menu test needed a mock change (the plan allowed for one).

## Files changed
Code: `apps/desktop/src/features/manager/{ManagerGroup.tsx (new), CorrectionDialog.tsx (new), HeldList.tsx (new),
ManagerPage.tsx, texts.ts, manager.css}`, `apps/desktop/src/features/sessions/{NewSessionDialog.tsx,
DeleteSession.tsx}`, `apps/desktop/src/features/health/HealthPage.tsx`, `apps/desktop/src/lib/query/{keys.ts,
reads.ts, readGuard.ts}`, `apps/desktop/src/phone/{api.ts, state.ts, phone.css, components/ManagerGroup.tsx (new),
components/SessionsScreen.tsx, components/NewItemSheet.tsx}`.
Tests: `apps/desktop/src/features/manager/__tests__/{mg8_search_group.test.tsx, mg8_correction.test.tsx,
mg8_held.test.tsx}` (new), `apps/desktop/src/phone/__tests__/mg8_phone_manager.test.tsx` (new),
`apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts` (one expectation).
Docs: `docs/guide/{02_architecture.md, 04_change_impact.md}`,
`docs/implementation/plans/MG8_search_and_correction_screens.md` (Tracker line, Review log), this handoff.
No Rust file, no binding, no architecture-graph delta. No mutation probe was applied (the regime is off).

## Checkpoint SHA
1. U1 `fd4cf80f87b1f3a9041cc11c77172a1b9f9ff834`
2. U2 `ad6e57040be4806ad12769f063d2e535c7a41a52`
3. U3 `54ad42f08f0d12eb2295514b04778f95b4031bf1`
4. Close (tracker, Review log, handoff): the commit that contains this file.

## Stamp
Closing gate, once, on tree `54ad42f0`, in `apps/desktop`, one after the other:
- `npm run build` → exit 0.
- `npm run typecheck` → exit 0.
- `npm test` → exit 0: **2206 passed in 307 files**, 0 failed.
- `cargo test -p psm-desktop --lib`: not run, no Rust file changed (master_plan_manager.md §8).
Unit commands before each checkpoint: U1 170 passed (27 files) after one fix; U2 208 passed (34 files); U3
`src/phone` + `src/lib/query` 503 passed (52 files) after two fixes. Failures met on the way, all fixed before the
checkpoint: U1, six existing New session tests failed because their strict `@/services/events` mock has no
`onWorkSearchReady` (fixed in production: the dialog listens only while it waits); U3, `cr31_c7c` (the guard's list,
above) and my own C13(b) (it read the stylesheet the wrong way).
Not checked by hand: nothing was tried in the running app or against the local Manager in this session.

## Manual try-out
With the local Manager up (`tools/manager_local/run.sh up`) and the dev app set up as in MG2
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`):
1. New session, type `PSM`: a group **In Manager** lists `PSMT-01`…`PSMT-05` with their article numbers; `PSMT-01`
   shows **Armchair** and its upholstery.
2. Pick `PSMT-03`: the new item form is filled (SKU `PSMT-03`, "Barcode PSMA-03 · from Manager"); choose the type if
   none is proposed, Create session, shoot.
3. Make a local item `PSMT-02` the usual way, then type `PSMT-02` in New session: the Mac row ends **· in Manager** and
   the group does not repeat it.
4. After tracking time on `PSMT-01` (MG3's steps), open its session's ⋯ menu: **Time on this item was wrong…** →
   **Mark time as wrong** → **Manager will use the typical time**. `tools/manager_local/run.sh read PSMT-01` shows the
   step marked. On `PSMT-05`, with nothing tracked, the menu entry is absent.
5. On the paired phone: type `PSM` in the start list: the same **In Manager** group; tap `PSMT-04`, Start shooting; the
   session opens on the phone and the Mac.
6. Replace the key with `wrong` and publish something: Settings → Manager shows **Completions waiting**; Health shows
   **Manager completions**. Paste the right key back and save: the list empties.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
