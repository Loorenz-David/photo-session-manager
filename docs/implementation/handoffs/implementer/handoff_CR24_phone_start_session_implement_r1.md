---
plan: CR24_phone_start_session
role: implement
round: 1
state: DONE
date: 2026-12-06
actor: claude-opus
---
# CR24 — Sessions from the phone, second part — implement r1

I built both units in order and committed a checkpoint after each. The closing gate ran once (see **Stamp**). The
Tracker now reads `IMPLEMENTED`. The prompt asks for the actor `codex`, so the Tracker line says that, but Claude Opus
ran this session. No owner card is open.

## What was built

**In product terms.**
- **Start a session from the phone.** With text in the Sessions screen's search box, the phone shows three groups:
  - **"Sessions"**: existing sessions, as in CR23.
  - **"Start a new session"**: the Mac's items that have no session yet, then shop products marked "in the shop". While
    the shop is still answering this group says "Searching the shop…", and "Shop unavailable" if the shop fails.
  - **"New item · <SKU>"**: the next free SKU the Mac proposes.

  The phone's own sessions and items searches run 75 ms after the last keystroke, the shop search after 300 ms.
- **At the tap.** Tapping an item or a shop product shows "‹ <SKU>" at once, with the empty dock and its loading sweep.
  The shutter stays off. The Mac adopts the product, reads the shop's values, creates the session and:
  - **opens it** when the item's type uses no set fields (the Mac window follows, as in CR23);
  - **otherwise shows the set-fields step**: the SKU and title, only the fields the type's sets use, filled from the
    shop, and "Set in use: …". Changing a field (when the box is left, or at once for a choice or switch) updates "Set in
    use" from the Mac's answer. **Start shooting** opens the session after those writes. ‹ on the step goes back to the
    list; the session stays made, not active.
- **New item.** "New item · PSM-0502" opens a sheet with the SKU and the shop's types (a text box if the types cannot be
  read). Start shooting creates the item and its session. The title is what was typed in the box, or the SKU if the box
  is empty. If someone took that SKU meanwhile, the phone goes back with "That SKU is taken. Try again."
- **Scan a barcode.** A button at the right end of the search box opens the phone's camera for a photo; it is not a live
  scanner, because the page is plain HTTP. The barcode's number goes into the box as if typed, so the searches run.
  Nothing read → "No barcode found". The decoder (`zxing-wasm` 3.1.8, MIT) loads only at the first scan, and the Mac
  serves it; nothing comes from the internet.
- **The Mac's New session dialog is unchanged.** Its commands now call the same shared code the phone uses: item search,
  shop search, next SKU, types, adopt, refresh, create item, create session and rule keys. Their answers are the same.

**In code terms.**
- U1 (SX8–SX10): `psm_integrations::session_actions` gains:
  - the moved bodies `search_items`, `search_shop` (both returning `ItemHit`), `next_sku`, `item_types`, `adopt`,
    `refresh`, `create_item`, `create_session` and `rule_keys`;
  - the new `start` (SH1's read rule; opens through CR23's checks and switch; one `action.done kind=session_start …`
    line), `fields` and `set_field` (`kind_of` folds `kindOf`'s mapping; `set_in_use` = the effective template's
    `rule_name`).

  The Mac commands `items_search`, `items_search_shop`, `items_next_sku`, `item_types_list`, `item_adopt`,
  `item_refresh`, `item_create`, `session_create` and `template_rule_keys` call these functions.

  The phone gains six routes: `GET /items/search`, `/items/search/shop`, `/items/new`, `/sessions/{id}/fields`, and the
  actions `POST /sessions/start` and `/sessions/{id}/fields/{key}` (both through `action_by`, which adds `rev` and
  `session`). `FEATURES` gains `"start_session"`, `wire::error_code` maps `SkuCollision` / `SkuInShop` to
  `409 sku_collision`, and `content_type` serves `wasm` as `application/wasm`.
- U2 (PS9–PS11):
  - `api.ts`: `searchItems`, `searchShop`, `newItem`, `startSession`, `sessionFields`, `setField`.
  - `predict.ts`: `SessionAction` gains `start` (`session_id` = `STARTING` until answered, then `started`) and `field`.
  - `sessions.ts`: `targetOf` / `targetSku` handle `start`.
  - `state.ts`: the reducer action `pending-started`, the §6 v13 texts, and the `sku_collision` notice.
  - `SessionsScreen`: the groups and the scan.
  - New components `StartStep` and `NewItemSheet`, and `barcode.ts::loadDecoder`.
  - `PhoneApp`: posts `start` and `field` on the one lane; their answers set the step or move the target.

**Decoder build check (U2 task 5, after `npm run build`).**
- `dist/assets/phone-*.js` (108 kB) does not contain the reader. It names `./reader-*.js` and
  `./zxing_reader-*.js` only inside the scan's `import()`.
- The reader is its own chunk, `reader-*.js` (38.6 kB). The wasm is `zxing_reader-*.wasm` (946 kB, served from
  `/assets/` as `application/wasm`).
- `phone.html` preloads neither file.
- The reader chunk still holds the package's default jsDelivr `locateFile`, which `loadDecoder` overrides with the
  bundled URL. No CDN request is made.

## Tests → criterion rows
Rust: `crates/testkit/tests/suite/cr24_phone_start.rs`. TypeScript: `phone/__tests__/cr24_start_session.test.tsx`, `phone/__tests__/cr24_scan.test.tsx`.

| Row | Test |
|---|---|
| C1(a) | `cr24_c1a_a_mac_item_without_a_session_is_found` |
| C1(b) | `cr24_c1b_an_item_with_a_session_is_not_an_item_hit` |
| C1(c) | `cr24_c1c_a_shop_product_is_found_by_its_barcode` |
| C2(a) | `cr24_c2a_a_shop_product_with_a_set_field_shows_the_step` |
| C2(b) | `cr24_c2b_a_mac_item_without_fields_opens_at_once` (own process) |
| C2(c) | `cr24_c2c_a_new_item_sent_twice_is_made_once` (own process) |
| C2(d) | `cr24_c2d_a_taken_sku_is_a_collision_and_nothing_is_made` |
| C3(a) | `cr24_c3a_the_fields_read_as_the_start_answered` |
| C3(b) | `cr24_c3b_a_field_written_twice_with_one_id_is_written_once` |
| C3(c) | `cr24_c3c_a_null_value_clears_the_field` |
| C3(d) | `cr24_c3d_a_key_that_is_not_a_set_field_is_refused` |
| C4(a) | `cr24_c4a_new_item_offers_the_next_sku_and_the_shops_types` |
| C4(b) | `cr24_c4b_without_a_shop_the_types_failed` |
| C5(a) | `cr24_c5a_hello_offers_start_session` |
| C5(b) | `cr24_c5b_a_wasm_asset_is_served_as_application_wasm` |
| C6(a) | `cr24_c6a_start_logs_one_action_line` (own process) |
| C6(b) | `cr24_c6b_a_field_write_logs_one_action_line` (own process) |
| C7(a) | the row's commands: `npx vitest run src/features/sessions` (17 files / 85 ✓) and `cargo test -p psm-testkit --test suite -- p18_item_search:: cr17_shop_values:: h2_pages_and_search::` (in the U1 run, 90 ✓ with `cr24_phone_start::`, `lv2_phone_http::`, `cr23_session_actions::`); `git diff b4e3cadf^ 89d252e5 -- apps/desktop/src/features/sessions/` is empty |
| C8(a) | `cr24_c8a_the_three_groups_in_order_with_their_debounces` |
| C8(b) | `cr24_c8b_the_shop_down_says_so_and_the_rest_shows` |
| C9(a) | `cr24_c9a_a_shop_product_starts_at_the_tap` |
| C9(b) | `cr24_c9b_an_opened_start_shows_its_session` |
| C9(c) | `cr24_c9c_the_set_fields_step_writes_and_starts_shooting` |
| C10(a) | `cr24_c10a_new_item_starts_with_the_next_sku_and_a_type` |
| C10(b) | `cr24_c10b_a_sku_taken_meanwhile_goes_back_with_the_notice` |
| C11(a) | `cr24_c11a_a_scanned_barcode_fills_the_box_and_searches` |
| C11(b) | `cr24_c11b_nothing_read_says_so_and_keeps_the_box` |

## Assumptions
(Each is the smallest option consistent with LV-D26 and §5 SX / PS / SH1.)
1. **Set fields = the type's rule keys, in order, that the item's form has.** This is how the Mac's properties step picks
   them (`NewSessionDialog.proceed`). `start` opens the session when that list is empty and `open_when_no_fields` is set.
   A rule key with no active definition is therefore not a field, and does not block the open.
2. **`FieldView.kind`:**

   | Definition | `kind` |
   |---|---|
   | `choice` with choices | `choice` |
   | `choice` without choices, `text`, `textarea`, `rich_text` | `text` |
   | `multi_choice` with choices | `choices` |
   | `boolean` | `boolean` |
   | `integer` | `integer` |
   | `decimal` | `decimal` |
   | anything else (money, dimension, weight, rating, date, color, url, tags, reference, `multi_choice` without choices) | `other` (read-only, "Change this on the Mac") |

   `unit` is the stored value's unit (a dimension or weight object), else `null`. `value` is the live, valid value's
   JSON, else `null`.
3. **`set_field` checks the key against the set fields**, not the raw rule keys, so the refusal (`invalid_value`) and the
   step agree. A JSON `null` or a missing `value` clears the field (`AttributesService::clear`, as the Mac's step does).
4. **A linked Mac item without set fields** reads the shop on a named thread, `psm-start-shop-read`, after the answer
   (delegated choice). An unknown item is `not_found` (`store.item`). "Remote" is checked on the item's session, if it
   has one.
5. **`start` logs one line** (`session_start`). Its open does not log a second `session_open` line.
6. **Phone: while a start has no answer**, the target is `STARTING`: the skeleton with "‹ <SKU>". A tap on ‹ does
   nothing until the answer, because there is no session to leave yet.
7. **Phone: the set-fields step** is local state of the page. It is cleared when any session becomes the target. A
   field's new value shows at once; "Set in use" changes only with the Mac's answer, since the set is the Mac's to
   choose (PL: not predicted).
   - **Number boxes:** an integer is parsed (comma → dot); text that is not an integer is sent as typed. A decimal is
     sent as a string with a dot, because MC-9's canonical decimals are strings. An empty box clears the field.
   - **Pickers:** a choice picker has an empty "—" option, which clears the field.
   - **Start shooting** first sends a box that was typed into but not yet left.
8. **New item** shows only when the Mac proposes a SKU, i.e. when a SKU prefix is set.
   - When the shop lists types, the sheet requires one of them, as the Mac's dialog does. When there are none, or they
     failed, the type is a text box.
   - The title sent is the box's trimmed text. The step shows the SKU when the text is empty.
9. **"Nothing found"** shows when the sessions, the Mac items and the shop have all answered empty. "New item · <SKU>"
   still shows under it. "Start a new session" appears once any answer is in and the shop is still pending
   ("Searching the shop…"), or when the shop failed.
10. **A refused `field`** uses the existing PL5 notice table, through `sessionRefusalNotice`. As PS4 says, it drops the
    later session actions with it, including an `open` from Start shooting that was queued after it.
11. **Scan:** a decoder that fails to load counts as nothing read ("No barcode found"). The reader runs with
    `tryHarder: true`.

## Deviations
- **§4.22 names `rule_keys(h, session_id)`**; the code has `rule_keys(h, item_type)`. That is the Mac command's
  argument (`template_rule_keys(item_type)`), and the command body is "moved unchanged" (SX8). `fields(session_id)`
  reads the session's item type and calls it.
- **`ItemHit` also carries the whole `Item`** (`#[serde(skip)]`, Serialize only), so the Mac's `ItemDto` answers
  exactly as before (folder key, origin, dates). The phone's wire builds its own object in `routes.rs::phone_hit`
  (no picture, no session; `item_id` or `external_id` by kind).
- **`crates/testkit/src/fake_commerce.rs`** (not in the Files list): the fake shop's `item_find` now also returns
  products whose barcode equals the query exactly, as the Shopify adapter does (SH5). Row C1(c) searches the shop by
  barcode and the fake had no barcode match. No existing test depends on the fake missing a barcode.
- **`crates/testkit/tests/suite/cr23_session_actions.rs`** (`cr23_c7a`): the features list gains `"start_session"`.
  This is the declared FEATURES addition (§3 perimeter rule (b)), alongside the planned `lv2_phone_http.rs:260`.
- **`apps/desktop/src/phone/predict.ts` and `state.ts`** (not in U2's Files list): `SessionAction` gains `start` and
  `field` (+ `STARTING`), and the reducer gains `pending-started`, the §6 v13 texts and the `sku_collision` notice. The
  declared changes cannot work without these.
- **`commands/templates.rs`**: `template_rule_keys` now runs its own `spawn_blocking` around `session_actions::rule_keys`
  instead of `rules_run`. Same answer.
- **C2(a)'s test asserts the full `FieldView`** (`choices: []`, `unit: null` beside the row's four keys), as the
  registry type gives it.
- **No file under `apps/desktop/src/features/sessions/` changed.** No file under `src/phone/__tests__/` changed except
  the two new CR24 files. `bindings.ts` is unchanged.

## Files changed
**U1** (`b4e3cadf`):
- `crates/integrations/src/session_actions.rs`
- `crates/integrations/src/phone/routes.rs`
- `crates/integrations/src/phone/wire.rs`
- `apps/desktop/src-tauri/src/commands/items.rs`
- `apps/desktop/src-tauri/src/commands/sessions.rs`
- `apps/desktop/src-tauri/src/commands/templates.rs`
- `crates/testkit/src/fake_commerce.rs`
- `crates/testkit/tests/suite/cr24_phone_start.rs` (new)
- `crates/testkit/tests/suite/main.rs`
- `crates/testkit/tests/suite/lv2_phone_http.rs`
- `crates/testkit/tests/suite/cr23_session_actions.rs`
- `docs/guide/02_architecture.md`
- `docs/guide/04_change_impact.md`
- `docs/guide/05_working.md`

**U2** (`89d252e5`):
- `apps/desktop/package.json`, `apps/desktop/package-lock.json` (`zxing-wasm` 3.1.8 pinned; it brings `@types/emscripten`)
- `apps/desktop/src/phone/PhoneApp.tsx`
- `apps/desktop/src/phone/api.ts`
- `apps/desktop/src/phone/sessions.ts`
- `apps/desktop/src/phone/predict.ts`
- `apps/desktop/src/phone/state.ts`
- `apps/desktop/src/phone/phone.css`
- `apps/desktop/src/phone/barcode.ts` (new)
- `apps/desktop/src/phone/components/SessionsScreen.tsx`
- `apps/desktop/src/phone/components/StartStep.tsx` (new)
- `apps/desktop/src/phone/components/NewItemSheet.tsx` (new)
- `apps/desktop/src/phone/__tests__/cr24_start_session.test.tsx` (new)
- `apps/desktop/src/phone/__tests__/cr24_scan.test.tsx` (new)
- `docs/guide/02_architecture.md`
- `docs/guide/04_change_impact.md`
- `docs/guide/05_working.md`

**Closing** (the checkpoint commit that adds this handoff):
- `docs/implementation/plans/CR24_phone_start_session.md` (the Tracker line and the Review log)
- this handoff

## Checkpoint SHA
U1 `b4e3cadf` · U2 `89d252e5` · closing: the `CHECKPOINT (not approved): CR24 closing` commit directly after `89d252e5`. It holds only the Tracker line, the Review log and this handoff.

## Stamp
Closing gate, once, one command at a time, on the tree at `89d252e5` (U2's checkpoint):

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ |
| `cargo test --workspace` | ✓ 3,315 passed, 0 failed (suite program 2,024 in 534 s) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✓ |
| `cargo fmt --all -- --check` | ✓ |
| `tools/sidecar/build.sh --stub --test` | ✓ 5/5 |
| `cd apps/desktop && npm run typecheck` | ✓ |
| `npm test` | ✓ 227 files / 1,655 tests |

Unit commands:
- U1: `cargo test -p psm-testkit --test suite -- cr24_phone_start:: lv2_phone_http:: p18_item_search:: cr17_shop_values:: h2_pages_and_search:: cr23_session_actions::` 90 ✓; `npm run build` ✓; `cargo check -p psm-desktop` ✓; `npx vitest run src/features/sessions` 17 files / 85 ✓.
- U2: `npx vitest run src/phone` 43 files / 452 ✓; `npm run build` ✓.

No failures, pre-existing or new.

## Manual try-out
On the work Mac (Shopify connected, SKU prefix set) and the paired phone, with no session open on the phone:
1. **A shop product.** In the phone's search box type a table's SKU (a table whose type has a set on Extension
   Quantity). It shows under "Start a new session" with "in the shop".
   - Tap it: "‹ SKU" shows at once, then the step with only Extension Quantity, filled from the shop, and "Set in use:
     …".
   - Change the number and leave the box: "Set in use" follows.
   - Tap Start shooting: the session opens, and the Mac window follows ("Opened on the phone").
2. **A Mac item.** Type the SKU of an item adopted on the Mac without starting its session. It shows under "Start a new
   session" without the shop mark. Tap it; if its type has no sets, it opens at once.
3. **New item.** Type something new (e.g. "oak stool") and tap "New item · PSM-…". Choose the type and tap Start
   shooting. The new item's title is "oak stool".
4. **Scan a barcode.** Tap the barcode button at the right end of the box and photograph a product's label. The number
   appears in the box and the product is found (as a session, a Mac item or a shop product). A blank photo says "No
   barcode found".
5. **The Mac's New session** still works as before: search, shop products, a new item, the properties step.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
