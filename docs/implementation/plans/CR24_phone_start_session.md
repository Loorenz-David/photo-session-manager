---
phase: CR24_phone_start_session
title: Sessions from the phone, second part — starting a session from the phone (a Mac item, a shop product, or a New item with the next SKU and a type), the set-fields step (only the fields the sets use, filled from the shop, "Set in use", Start shooting), the photo barcode scan, and the Mac's item search and session start on the same shared actions
difficulty: high
projection: no
depends_on: [CR23_phone_sessions]
blocked_on: none
---
# CR24 — Sessions from the phone, second part (changelog D32; book 10J LV-D26 (1), (4), (5), (7))

**Tracker:** APPROVED (2026-12-06, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the 28 declared paths (`b4e3cadf^..89d252e5`) + closing `371228e0` (tracker, Review log, handoff); Review-mode Rust 65/65 and vitest 537 ✓ on clean `fb7e3653`; all 27 rows have a boundary test that fails on a wrong outcome; SX8 holds (the nine Mac commands call `session_actions` with unchanged answers); no file under `src/features/sessions/` changed; the decoder loads only at a scan, its wasm from `/assets/` (`prepareZXingModule` overrides kept by `readBarcodes`, read in the installed 3.1.8); start and field writes ride the phone's one lane; no assumption contradicts LV-D26 / §5 SX, PS; H1–H8 hold; 5 backlog notes (`backlog_corrections/CR24_phone_start_session.md`); handoff `handoff_CR24_phone_start_session_review_r1.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **starting on the shared actions** (§5 **SX8–SX10**): the Mac's item commands (search, shop search, next SKU,
types, adopt, refresh, create item, create session, rule keys) call `session_actions`; the phone gains item search,
New item facts, `start` (a shop product, a Mac item, a new item; opens at once when no field is needed), the set
fields and their writes, and the feature `start_session`; `.wasm` files are served as `application/wasm`.
(U2) **starting on the phone** (§5 **PS9–PS11**): the Sessions screen's "Start a new session" and "New item" groups, the
start at the tap, the set-fields step with "Set in use" and Start shooting, the photo barcode scan.
**Not here:** the rest of the item form (it stays on the Mac), AI, research, pricing, publishing, labels, deleting.
The Mac's New session dialog keeps its TypeScript and its commands; only their Rust bodies move (no change the person
can see).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR24·C<n>(<row>)`. Tests are named after their row (`cr24_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book 10J LV-D26 and changelog D32, then `master_plan_corrections.md` §5 **SX** (SX8–SX10),
  **PS** (PS9–PS11), **SH** (SH1 with its v12 and v13 notes; card 1 of r12: the step waits for the shop's values), §4.22,
  §6 (v13), §8 (v13); then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR24_phone_start_session.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, Capture One, the phone hardware, Shopify, OpenAI, the network. The barcode decoder
  never runs in the suite (a fake `loadDecoder`).
- **No file under `apps/desktop/src/phone/__tests__/` changes except the two new CR24 files**; no file under
  `apps/desktop/src/features/sessions/` changes.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Starting on the shared actions: items, start, fields, the Mac's item commands moved (SX8–SX10) | 7 | 18 | yes (integrations, desktop commands; suite) |
| U2 | Starting on the phone: groups, start at the tap, the set-fields step, New item, the scan (PS9–PS11) | 4 | 9 | yes (phone, package.json; vitest) |
| **Total** | | **11** | **27** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `plans/CR23_phone_sessions.md` and its Review log (the module, the routes, the Sessions screen, the phone's lane).
- `master_plan_corrections.md` §3 (v13 delta), **§4.22, §5 SX, PS**, **SH** (SH1, SH2, SH5), **NS**, **RU1**, the v13
  notes, §6 (v13), §8 (v13).
- Book `10J` LV-D26 (4), (5); `09` amendment (the shop's values at pick); `10G` §11 rules 3–5 (the set chosen from the
  item's properties); `05B` MC-22 (the SKU proposal); `05A` MC-9 (value forms).
- Guide: `02_architecture.md` §Attributes and the form: the shop's values, §The phone server; `04_change_impact.md`
  §Shopify, §The phone.

## What planning found (verified in code, 2026-12-06)
- **The Mac's New session dialog** (`features/sessions/NewSessionDialog.tsx`): local search 75 ms
  (`ITEM_SEARCH_DEBOUNCE_MS`), shop search 300 ms (`SHOP_SEARCH_DEBOUNCE_MS`), `nextSku`; a shop hit → `adoptItem`
  (`item_pick::adopt`, SH1's read included); a linked item → `refreshItem` awaited only when the type has rule keys
  (CR22·U3, card 1); a new item → `createItem` (`ItemsService::create_local`, which also creates the session and checks
  the SKU against the shop); then `createSession`, `templateRuleKeys`, `getForm` and the properties step
  (`SessionProperties.tsx`: `setAttributeValue` / `clearAttribute`). It stays as it is: this milestone moves only the
  Rust bodies its commands run.
- **The commands' bodies** live in the desktop crate: `commands/items.rs` `search_local` (:186–209, with pictures and
  the item's session), `search_shop` (:211–231), `items_next_sku` (:263–275, `settings.sku_prefix`), `item_types_list`
  (:116–127, the shop's types; `NoIntegration` without one), `item_adopt` / `item_refresh` (`item_pick`),
  `item_create`; `commands/sessions.rs` `session_create` (:129–142); `commands/templates.rs` `template_rule_keys`
  (:1063); `commands/attributes.rs` `form_get` / `attribute_values_set` (Provenance Human) / `attribute_ai_clear`.
- **The set in use** for a session is the effective template's rule (`current_shot::template_of`, RU1; the phone's view
  carries it as `rule`, `phone_view.rs:594–598`).
- **A Mac item to start a session for** is an item without a session (an adopted product never started); `create_local`
  always makes a session, so a local item is found as a session (CR23 SX2).
- **The barcode decoder** (installed facts read from `zxing-wasm@3.1.8`, MIT, on 2026-12-06): `zxing-wasm/reader`
  exports `prepareZXingModule(options)` and `readBarcodes(input: Blob | ArrayBuffer | Uint8Array | ImageData,
  readerOptions?)` → `ReadResult[]` (`text`, `format`, `isValid`); the wasm is the export
  `zxing-wasm/reader/zxing_reader.wasm` (946 kB; the reader script 43 kB) and is fetched **from jsDelivr by default**
  (`dist/es/share.js`), so `locateFile` must point at the file Vite bundles under `/assets/`. Formats include `EAN13`,
  `EAN8`, `UPCA`, `UPCE`, `Code128`. `wire::content_type` has no `wasm` (falls to `application/octet-stream`,
  `phone/wire.rs:264–284`); WebAssembly's streaming compile wants `application/wasm`.
- **Fixtures by type.** Rust: `cr17_shop_values.rs`'s `app()` (`TestApp::with_fake_shop`, the shop field `EXT`
  "Extensions", a number), `product(a, Some(2))` (product P: SKU `T-100`, barcode `7350000000017`, type "Tables", EXT 2),
  `tables_with_set` (the Tables template with the set "Extensions is 2"); `TestPhone`; the collecting sink. Phone vitest:
  `helpers.ts` (`FakeMac` with `hello.features` + `"sessions"`, `"start_session"`), `vi.mock('../barcode')` for the
  decoder.

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr24_phone_start.rs` (U1, + `mod`); vitest
  `phone/__tests__/cr24_start_session.test.tsx` (U2, C8–C10), `phone/__tests__/cr24_scan.test.tsx` (U2, C11).
- **Core mechanisms (unit tests allowed):** none.

## Unit 1 — Starting on the shared actions (SX8–SX10)

**Unit id:** `CR24·U1` · **Rows:** CR24·C1–C7 · **Changes app files:** yes

### Goal
`session_actions` gains the item actions, `start`, `fields` and `set_field` (SX8–SX10); the Mac's item commands call
them with no change in what they answer; the phone gains six routes (§4.22) and the feature `start_session`; `.wasm` is
served as `application/wasm`.

### Files
- **New:** `crates/testkit/tests/suite/cr24_phone_start.rs` (+ `mod`).
- **Edited:** `crates/integrations/src/session_actions.rs`, `crates/integrations/src/phone/{routes.rs, wire.rs}`;
  `apps/desktop/src-tauri/src/commands/{items.rs, sessions.rs, templates.rs}` (the bodies named in SX8 call the module;
  `search_local` / `search_shop` moved).
- **Earlier tests expected to change in behaviour:** `lv2_phone_http.rs:260` (the features list gains
  `"start_session"` at its end).

Guide: `02_architecture.md` §The phone server (starting a session from the phone), §Attributes and the form: the shop's
values (the phone's start follows SH1); `04_change_impact.md` (the Mac's item commands ↔ `session_actions` ↔ the phone's
start); `05_working.md` (the routes, `session_start` / `session_field_set` lines).

### Ordered tasks
1. Move `search_local` / `search_shop` into `session_actions` as `search_items` / `search_shop` returning `ItemHit`;
   the commands map `ItemHit` to `ItemDto` as today. Then `next_sku`, `item_types`, `adopt`, `refresh`, `create_item`,
   `create_session`, `rule_keys` (SX8) and the commands that call them.
2. `fields` and `set_field` (SX10): the kind mapping from the definition's `core_type` and `choices`; the write and the
   clear the Mac's properties step uses; `set_in_use` read after the write.
3. `start` (SX9) with SH1's rule for the read and `open_when_no_fields`.
4. The routes (§4.22): the GETs through `api`; `start` and the field write through `action` (ids, the pairing's turn;
   the answers carry `rev` and `session`); `FEATURES` gains `"start_session"`; `wire::error_code` maps
   `SkuCollision` and `SkuInShop` → `(409, "sku_collision")`; `content_type` `wasm` → `application/wasm`.

### Criteria (7 criteria, 18 rows)
Fixture: `cr17_shop_values.rs`'s `app()`, product P (`product(a, Some(2))`, not yet linked), `tables_with_set`; product Q
(SKU `T-200`, title "Side lamp", type "Lamps", no rules) adopted through `item_pick::adopt` with no session; a local
item L (SKU `PSM-0500`, with its session); `settings.sku_prefix` = `PSM`; a paired phone; no active session.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR24·C1(a) | `GET /items/search?q=T-200` | the fixture | `items` = [Q] as `{kind: "item", item_id, sku, title, item_type, barcode}` | SX8, LV-D26 (1) ("Mac items") |
| CR24·C1(b) | the same, `q=PSM-0500` | the fixture | `items` = [] (L has a session: it is found as a session) | SX8, SX2 |
| CR24·C1(c) | `GET /items/search/shop?q=7350000000017` | the fixture | `items` = [P] as `{kind: "shop", external_id, sku: "T-100", title, item_type: "Tables", barcode: "7350000000017"}` | SX8, SH5, LV-D26 (5) |
| CR24·C2(a) | `POST /sessions/start {from: {kind: "shop", external_id: P}, open_when_no_fields: true}` with an id | the fixture | `opened: false`; `fields` = [`{key: EXT, label: "Extensions", kind: "integer", value: 2}`]; `set_in_use: "Extensions is 2"`; P is a linked item with one session; still no active session | SX9, SX10, SH1 (card 1), LV-D26 (4) |
| CR24·C2(b) | the same, `from: {kind: "item", item_id: Q}` | the fixture | `opened: true`; Q's session active; the answer's `session.id` is it; one `PhoneOpenedSession {Some(it)}` | SX9, SX5, LV-D26 (4), (6) |
| CR24·C2(c) | the same, `from: {kind: "new", sku: "PSM-0501", title: "", item_type: "Lamps"}`, id `p-9`, sent twice | the fixture | one item `PSM-0501` titled "PSM-0501", type "Lamps", with one session; `opened: true` | SX9, RQ2, LV-D26 (4) |
| CR24·C2(d) | the same with `sku: "PSM-0500"` | the fixture | 409 `sku_collision`; no item or session added | SX9, MC-22 |
| CR24·C3(a) | `GET /sessions/{P's session}/fields` | after C2(a) | the same `fields` and `set_in_use` as C2(a)'s answer | SX10 |
| CR24·C3(b) | `POST /sessions/{P's session}/fields/{EXT} {value: 3}` with an id, sent twice | after C2(a) | P's item holds EXT = 3 with provenance Human, written once (one history step); the answer's `field.value` is 3 and `set_in_use` is `null` | SX10, NS, RU1 |
| CR24·C3(c) | the same with `{value: null}` | after C3(b) | the item's EXT row cleared; the answer's `field.value` is `null` | SX10 |
| CR24·C3(d) | the same for a key that is not a rule key (`title`) | after C2(a) | 400 `invalid_value`; nothing written | SX10 |
| CR24·C4(a) | `GET /items/new` | the fixture | `{sku: "PSM-0501", types: <the fake shop's types>, types_failed: false}` | SX8, MC-22, LV-D26 (1) ("New item with the next free SKU and a type") |
| CR24·C4(b) | the same | a `TestApp` without a shop integration | `types: []`, `types_failed: true` | SX8 |
| CR24·C5(a) | `GET /hello` | — | `features` = `["live", "capture", "focus", "current_shot", "move", "sessions", "start_session"]` | PS1 |
| CR24·C5(b) | `GET /assets/zx.wasm` | a file `assets/zx.wasm` in the test web root | `Content-Type: application/wasm`; `Cache-Control: public, max-age=31536000, immutable` | PS11, SY4 |
| CR24·C6(a) | the log | C2(a) | `action.done kind=session_start subject=sessions request=<its id> ms=<integer> outcome=ok by=phone` | SX7, IA9 |
| CR24·C6(b) | the log | C3(b)'s first call | `action.done kind=session_field_set subject=sessions request=<its id> ms=<integer> outcome=ok by=phone` | SX7 |
| CR24·C7(a) | the Mac's New session dialog and item search on the moved bodies | `npx vitest run src/features/sessions` and `cargo test -p psm-testkit --test suite -- p18_item_search:: cr17_shop_values:: h2_pages_and_search::` | all pass, and `git diff` shows no file under `apps/desktop/src/features/sessions/` changed | SX8, LV-D26 (7) ("the same actions"), no behaviour change |

### Delegated choices
- The order of `items` (the module's search order) and the shop hits' order (the shop's).
- Whether `start`'s background read (a linked item, no fields) uses a named thread or the blocking pool; it logs
  `item.shop_read` as SH1 does.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr24_phone_start:: lv2_phone_http:: p18_item_search:: cr17_shop_values::`
- `cd apps/desktop && npm run build && cargo check -p psm-desktop`

## Unit 2 — Starting on the phone (PS9–PS11)

**Unit id:** `CR24·U2` · **Rows:** CR24·C8–C11 · **Changes app files:** yes

### Goal
With `start_session` in `hello.features`, the Sessions screen's search shows the three groups (PS5); a tap on an item or
New item is a `start` on the phone's lane with the skeleton at once (PS9); the set-fields step (PS10); the scan (PS11),
its decoder loaded at the first scan only.

### Files
- **New:** `phone/barcode.ts` (`loadDecoder`), `phone/components/{StartStep.tsx, NewItemSheet.tsx}`;
  `phone/__tests__/{cr24_start_session.test.tsx, cr24_scan.test.tsx}`.
- **Edited:** `phone/{PhoneApp.tsx, api.ts, sessions.ts, phone.css}`, `phone/components/SessionsScreen.tsx`;
  `apps/desktop/package.json` and its lock file (`zxing-wasm` pinned `3.1.8`, MIT).
- **Earlier tests expected to change in behaviour:** none.

Guide: `02_architecture.md` §The phone server (starting, the set-fields step, the scan); `05_working.md` (the decoder:
package, version, licence, size, lazy load, no CDN).

### Ordered tasks
1. `api.ts`: `searchItems`, `searchShop` (with an `AbortSignal`), `newItem`, `startSession`, `sessionFields`, `setField`.
2. `SessionsScreen`: the groups and their debounces (PS5); "New item · <SKU>" (the SKU from `GET /items/new`, read once
   per showing, when the box first has text).
3. `PhoneApp` / `sessions.ts`: `start` and `field` as session actions (PS3, PS9): the skeleton at once; the answer opens
   the session or shows `StartStep`; Start shooting = `open` after the field actions before it.
4. `StartStep` (PS10) and `NewItemSheet` (PS9) in the phone's look.
5. `barcode.ts`: `loadDecoder()` imports `zxing-wasm/reader` and `zxing-wasm/reader/zxing_reader.wasm?url` dynamically,
   calls `prepareZXingModule` with `overrides.locateFile` answering the bundled URL for the `.wasm`, and returns
   `file → the first valid result's text, or null` over the formats `EAN13`, `EAN8`, `UPCA`, `UPCE`, `Code128` (the
   option names as the installed `ReaderOptions` gives them). The scan button opens `<input type="file" accept="image/*"
   capture="environment">`. Check after `npm run build` that the phone's entry script does not contain the decoder
   (its own chunk and the `.wasm` asset) and record it in the handoff.

### Criteria (4 criteria, 9 rows)
Fixture: `phoneEnv()` with `features` + `"sessions"`, `"start_session"`; no active session; answers:
`/sessions/search?q=oak` → [B: `PSM-4413` "Oak table", published]; `/items/search?q=oak` → [Q: `T-200` "Side lamp"];
`/items/search/shop?q=oak` → [P: `T-100` "Oak bench"]; `/items/new` → `{sku: "PSM-0502", types: ["Lamps", "Tables"],
types_failed: false}`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR24·C8(a) | the search | type `oak` | at 75 ms one `GET /sessions/search?q=oak` and one `GET /items/search?q=oak`; at 300 ms one `GET /items/search/shop?q=oak`; the groups in order: "Sessions" [B], "Start a new session" [Q, then P marked "in the shop"], "New item · PSM-0502" | PS5, PS9, LV-D26 (1) |
| CR24·C8(b) | the shop down | `/items/search/shop` answers 500 | "Shop unavailable" under "Start a new session"; B and Q shown | PS5 |
| CR24·C9(a) | start at the tap | tap P with the Mac holding | at once "‹ T-100", the dock empty with the sweep, the shutter disabled; one `POST /sessions/start` with body `{from: {kind: "shop", external_id: <P's>}, open_when_no_fields: true}` and an id | PS9, LV-D26 (4), (7) |
| CR24·C9(b) | opened | the start answers `opened: true` with its `session` | that session's dock and shutter | PS9 |
| CR24·C9(c) | the set-fields step | the start answers `opened: false`, `session_id` S, `fields` [Extensions, integer, 2], `set_in_use: "Extensions is 2"`; change the box to 3 and leave it; the write answers `set_in_use: null`; tap Start shooting | the step shows the title, one field "Extensions" holding 2, "Set in use: Extensions is 2", "Start shooting"; one `POST /sessions/S/fields/<EXT> {value: 3}`; then "Set in use: Original"; then `POST /sessions/S/open` (after the field's answer) | PS10, LV-D26 (4) |
| CR24·C10(a) | New item | tap "New item · PSM-0502", choose "Lamps", tap Start shooting | the sheet shows "PSM-0502" and the types "Lamps", "Tables"; one `POST /sessions/start` with `{from: {kind: "new", sku: "PSM-0502", item_type: "Lamps", title: "oak"}, open_when_no_fields: true}`; "‹ PSM-0502" at once | PS9, LV-D26 (4) |
| CR24·C10(b) | a SKU taken meanwhile | the start answers 409 `sku_collision` | the notice "That SKU is taken. Try again."; the Sessions screen | PS4, §6 v13 |
| CR24·C11(a) | the scan | before any tap `loadDecoder` (mocked) not called; tap "Scan a barcode"; a file chosen in the input (`accept="image/*"`, `capture="environment"`); the fake decoder answers `7350000000017` | `loadDecoder` called once, its decoder given that file; the box holds `7350000000017`; after 75 ms the searches run with `q=7350000000017` | PS11, LV-D26 (5) |
| CR24·C11(b) | nothing read | the fake decoder answers `null` | the notice "No barcode found"; the box unchanged | PS11 |

### Delegated choices
- The inputs' look per kind within PS10 and the phone's tokens; the New item sheet's layout.
- Where the scan button sits inside the search box (its right end).

### Unit test commands
- `cd apps/desktop && npx vitest run src/phone`
- `cd apps/desktop && npm run build` (the decoder's own chunk, task 5)

## Guide files (flow §7A)
- `02_architecture.md`: §The phone server (starting a session from the phone, the set-fields step, the scan),
  §Attributes and the form: the shop's values (the phone's start follows SH1).
- `04_change_impact.md`: the Mac's item and session-creation commands ↔ `session_actions` ↔ the phone's start; the
  decoder ↔ `wire::content_type`.
- `05_working.md`: the routes, the `action.done` lines, the barcode decoder (package, version, licence, size, lazy load,
  no CDN).

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test`
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cargo test -p psm-testkit --test suite -- cr24_phone_start:: cr23_session_actions:: lv2_phone_http::`
- `cd apps/desktop && npx vitest run src/phone src/features/sessions`

Only B1–B4 block. Also check, by reading: the Mac's item commands call `session_actions` and answer what they answered
(SX8); no file under `src/features/sessions/` changed; the decoder is loaded only at a scan and never from a CDN; the
phone's start and field writes are on its one lane.

Notes go to `docs/implementation/backlog_corrections/CR24_phone_start_session.md`.

## Manual try-out (the narrative is built from this; D32)
On the work Mac (Shopify connected) and the phone.
1. **A shop product.** On the phone's Sessions screen type a table's SKU (a table with Extension Quantity in the shop):
   it shows under "Start a new session". Tap it: a short step shows only Extension Quantity, filled from the shop, and
   "Set in use: …"; change it and see the set change; Start shooting. The Mac follows.
2. **New item.** Type something new, tap "New item · <SKU>", choose the type, Start shooting.
3. **Scan a barcode label.** Tap the scan button, photograph the label: the number appears and the product is found.
4. **The Mac's New session still works** as before (search, shop products, a new item, the properties step).

## Review log

### 2026-12-06 — implement r1 (Claude Opus 5.5; tracker actor `codex` as the prompt asks)
**Built.** U1 (SX8–SX10): `session_actions` gains the Mac's moved item bodies (`search_items`, `search_shop` → `ItemHit`,
`next_sku`, `item_types`, `adopt`, `refresh`, `create_item`, `create_session`, `rule_keys`), `start` (SH1's read rule,
CR23's open checks and switch, one `session_start` line) and `fields` / `set_field`; the nine Mac commands call them
with unchanged answers; six phone routes, `FEATURES` + `"start_session"`, `sku_collision`, `.wasm` as
`application/wasm`. U2 (PS9–PS11): `start` and `field` session actions on the phone's one lane (`STARTING` until
answered), the Sessions screen's three groups (75 / 300 ms, aborted on change), `StartStep`, `NewItemSheet`, the scan
(`barcode.ts::loadDecoder`, dynamic import at the first scan, `locateFile` on the bundled wasm; the build keeps the
reader and the wasm out of the phone's entry and preloads).

**Assumptions** (full list in the handoff): set fields = rule keys the item's form has (the Mac's step's pick), opening
when none; `FieldView.kind` folds `kindOf` (else `other`), `unit` from a measured value; `set_field` checks against the
set fields, `null` clears; a linked item without fields reads the shop on a named thread after the answer; one log line
per start; ‹ does nothing while a start is unanswered; the step is page state; number boxes parse comma decimals,
decimals sent as strings; New item only with a proposed SKU, a listed type required; a decoder load error = nothing read.

**Deviations.** `rule_keys(h, item_type)` (the Mac command's argument) for §4.22's `rule_keys(h, session_id)`; `ItemHit`
carries the whole `Item` (serde-skipped) for the Mac's DTO; the fake shop's `item_find` also matches an exact barcode
(as the adapter, SH5; needed for C1(c)); `cr23_c7a`'s features list; `phone/predict.ts` and `state.ts` changed with the
declared phone files; `template_rule_keys` no longer goes through `rules_run`.

**Stamp.** Closing gate once, on `89d252e5`: build ✓ · `cargo test --workspace` 3,315 ✓ (0 failed) · clippy ✓ · fmt ✓ ·
sidecar stub 5/5 ✓ · typecheck ✓ · `npm test` 227 files / 1,655 ✓.

### 2026-12-06 — review r1 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker `IMPLEMENTED`; checkpoints `b4e3cadf` (U1), `89d252e5` (U2), closing `371228e0` in `git log`; intention
`RATIFIED`. Tree at review `fb7e3653`, `git status --porcelain` empty.
**Perimeter.** `git diff --stat b4e3cadf^ 89d252e5` = 28 paths = the handoff's declared list (the plan's Files + the
disclosed `fake_commerce.rs`, `cr23_session_actions.rs`, `predict.ts`, `state.ts`, guide 02/04/05); the closing commit holds
only the plan and the handoff. No file under `src/features/sessions/` and none under `src/phone/__tests__/` but the two
new CR24 files.
**Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- cr24_phone_start:: cr23_session_actions::
lv2_phone_http::` 65 ✓; `npx vitest run src/phone src/features/sessions` 537 ✓. The implementer's closing stamp
(`89d252e5`, no production change since) stands for the full suite, clippy, fmt, sidecar, typecheck, `npm test`.
**Verified correct.** SX8: the nine Mac commands call `session_actions`; `hit_dto` rebuilds `ItemDto` exactly as the
removed `search_local` / `search_shop` did; `rule_keys` builds the same `TemplateRulesService` as `rules_run`. SX9: shop →
`item_pick::adopt` (read before the answer); Mac item → `not_found` / `remote_item`, linked + keyed → `refresh` awaited,
else a named thread after the answer; New → title trimmed or SKU, `SkuCollision` / `SkuInShop` → 409 `sku_collision`;
`create_session` reuses; open only with no set field and `open_when_no_fields`, through CR23's checks and switch, one
`PhoneOpenedSession` for the phone. SX10: set fields = rule keys the form has, `kind_of` = `kindOf`'s fold, `set_in_use`
= the effective template's `rule_name`; `set_field` refuses non-fields, writes Human / clears as the Mac's step, reads
after. Routes: GETs through `api`, start and field through `action_by` (memory, turn, `rev` + `session`). Phone: `start` /
`field` are session actions on the one lane; `targetOf` STARTING → session / none; step on `opened: false`; Start
shooting = `open` after the field actions; the decoder is a dynamic import at the first scan, its wasm located on
`/assets/` (`prepareZXingModule` stores the overrides, `readBarcodes` instantiates with them; installed 3.1.8 read).
Every row C1(a)–C11(b) has a boundary test that fails on a wrong outcome. H1–H8 hold. No assumption contradicts LV-D26
or §5 SX / PS.
**Notes (backlog_corrections/CR24_phone_start_session.md).** N1 `start` checks the link with a literal `"shopify"`; N2 the
phone's item search queues covers for hits it drops; N3 ‹ inert while a start is unanswered; N4 (plan) §4.22's
`rule_keys` signature; N5 (plan) C1(c)'s fixture needed the fake shop's barcode match.
