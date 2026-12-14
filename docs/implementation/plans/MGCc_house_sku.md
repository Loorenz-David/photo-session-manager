---
phase: MGCc_house_sku
title: Manager correction MGC5, backend — a new item's SKU is proposed as Manager makes it (`<prefix><N>-<DDMMYY>` from the item type and the day), skipping numbers the shop or Manager hold without ever waiting for Manager to wake; one shared proposal for the Mac's command and a new phone route
difficulty: normal
projection: no
depends_on: [MGCb_relaunch_and_hit_shape]
blocked_on: none
---
# MGCc — The house SKU (book `05B` §"MC-22 amended — the house SKU"; `09D` §5, §15 entry 13; E38; correction MGC5, backend)

**Tracker:** APPROVED (2026-12-14, opus, review r1 APPROVED_WITH_NOTES: perimeter `46aca8be^..77e5dd17` = the declared paths; review mode `house_sku` 3/3, `manager::mgcc_` 33/33, `cr24_phone_start::` + `c5e` + `c9g` 19/19, typecheck green; the implementer's gate was incomplete in its sandbox, so the reviewer ran it on `ebd1667f`: `cargo test --workspace --no-fail-fast` 4649 passed / 0 failed, clippy `-D warnings` and fmt clean; live C11(a) PASS in `manager_live_check.md` (32/32, on `18bf2e7c`, after the last production commit); all 42 rows have a boundary test that fails on a wrong outcome; HS-1…HS-6 hold by reading; `next_sku` unchanged; H1–H8 hold; no assumption contradicts 05B/09D; 1 backlog note; 0 owner cards; handoff_MGCc_house_sku_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The app proposes a new item's SKU the way Manager does: `<prefix><N>-<DDMMYY>`, the prefix from a fixed copy of
Manager's 27-row table keyed by item type, the day from the app's clock, `N` one above the largest number of that
prefix and day among this Mac's items, skipping candidates the shop or Manager hold (≤ 50). A type with no house prefix
keeps today's `<sku_prefix>-<NNNN>` proposal, else none. A source that is not configured, unreachable, asleep or failing
is skipped for that proposal; the proposal never waits for a wake and never fails because of Manager. One shared action
(`session_actions::next_sku(h, item_type)`) serves the Mac's `items_next_sku` command and a new phone route.
**Not here:** any screen (MGCd: the Mac's SKU box following the type, the phone's editable SKU box, Manager hits always
tappable). The window keeps calling `nextSku()` with no type until MGCd, so the Mac behaves as today in between.
`GET /api/phone/v1/items/new` keeps its shape and its no-type proposal. Nothing is reserved; the checks at create
(`SkuCollision`, `SkuInShop`) are unchanged.

## How to work this plan (flow.md §10, master_plan_manager.md §3, §12, §13)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MGCc·C<n>(<row>)`. Tests are named after their row (`mgcc_c4b_<slug>`).
- **Open details:** book `05B` §"MC-22 amended" (the rule, verbatim), `09D` §5, §6.7 and MC-MG16 (headers, who may wake);
  `master_plan_manager.md` §13 (this correction's names, contracts HS-1…HS-6 and choices D25–D39); then the smallest
  option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except this **declared re-derivation** (listed in
  the handoff with its old and new outcome):
  - `crates/testkit/tests/suite/manager/mg6_pick.rs` `mg6_c9c_no_sku_in_manager`: the call
    `session_actions::next_sku(&h)` becomes `session_actions::next_sku(&h, "")` (the signature gains the type). Outcome
    unchanged (the no-type proposal is today's).
- **Must stay green unchanged** (they pin the fallback, which is today's proposal): `p07_shell_sessions_ui.rs`
  `c5e_next_sku_follows_largest_exact_prefix_number`, `p13_publish_runs.rs`
  `c9g_next_sku_skips_remote_candidates_then_falls_back_on_outage` (both call `ItemsService::next_sku`, which does not
  change), `cr24_phone_start.rs` `cr24_c4a_new_item_offers_the_next_sku_and_the_shops_types` and `cr24_c4b_…`
  (`GET /items/new` unchanged), `cr32_query_plans.rs` (no new SQL statement: HS-3), every `manager::mg6_*` search test
  (the probe never touches the kept dialog search: C7(d)), and every window test (`nextSku()` keeps compiling: HS-6).
- **Never in the suite:** production Manager or Shopify; the network. Tests use the fake shop and the fake Manager. The
  live row (C11) runs only through `tools/manager_local/run.sh live` against the local Manager.
- **Test homes:** pure rows (C1–C3) as unit tests in `crates/core/src/mechanisms/house_sku.rs`; C4–C6 in
  `crates/testkit/tests/suite/manager/mgcc_house_sku.rs` (new); C7–C10 in `crates/testkit/tests/suite/manager/
  mgcc_probe.rs` (new); `manager/mod.rs` gains both; C11 in `crates/testkit/examples/manager_live.rs`.
- **The day in tests:** `TestApp`'s `ManualClock` starts at 0. Each service row moves it to **noon UTC** of its day
  (`a.clock.advance(DAY_MS - a.clock.now_ms())`), which is the same local calendar day in every time zone from UTC−11
  to UTC+11 (the dev Mac is Europe/Stockholm): `DAY_MS = 1_797_249_600_000` (2026-12-14T12:00:00Z → `141226`),
  `NEXT_DAY_MS = 1_797_336_000_000` (2026-12-15T12:00:00Z → `151226`). Declare them once in `mgcc_house_sku.rs`
  (`pub(super)`); `mgcc_probe.rs` imports them.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MGCc_house_sku.md` (new).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The house SKU rule in core: the 27-row table, the day code, the number pattern, the proposal over this Mac's items and the shop, the fallback | 6 | 24 | yes (core, testkit) |
| U2 | The Manager probe (`sku=`, never waking), the proposal with Manager, the shared action, the Mac command and the phone route, bindings, the live row, guide | 5 | 18 | yes (core, integrations, desktop, testkit, guide) |
| **Total** | | **11** | **42** | |

## Read first (whole milestone)
- Book `05B` §"MC-22 amended — the house SKU" (whole section: House SKU 1–5, Where it shows, M29 addendum) and §MC-22
  **Proposal** (the fallback); `09D` §5 (the Manager pick bullet, the phone bullet), §6.7 (asleep, who may wake), MC-MG15
  §1 (joiners), MC-MG16 (headers).
- `master_plan_manager.md` §13 (names, HS-1…HS-6, D25–D39), §5 WJ (the wake join), §4.7 (log lines), §8 (environment,
  closing gate), §11 (the phone's routes).
- Manager's own code, read-only (never edited): `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app/
  beyo_manager/domain/items/sku_prefixes.py` (the table, `sku_sequence_pattern`, `next_sku_sequence` strips the stored
  SKU), `services/queries/session_manager/search_items.py` (~119: `sku=` is a case-insensitive prefix match;
  `_match` ~70: exact, then case-insensitive, then prefix, ranked in that order, at most 10).
- Code: `crates/core/src/services/items.rs` (`next_sku` ~143, `check_shop_sku` ~183, `create_local` ~270);
  `crates/core/src/ports/work.rs` (`ItemSupplier` ~37); `crates/core/src/services/work/supplier.rs` (`search_held` ~116;
  its 401 branch ~205); `crates/core/src/services/work/wake.rs` (`WakeFlow::running` ~124, `impl ItemSupplier for
  AwakeWatch` ~607); `crates/core/src/services/work/mod.rs` (`key_stored` ~210); `crates/integrations/src/work/manager/
  mod.rs` (`call` ~62, `impl ItemSupplier for ManagerAdapter` ~273); `crates/integrations/src/work/manager/wire.rs`
  (`query` ~101, `search` ~322); `crates/integrations/src/session_actions.rs` (`items` helper, `next_sku` ~599);
  `crates/integrations/src/phone/routes.rs` (route table ~169, `items_new` ~1590, the `Query(params): Params` pattern of
  `items_search_manager` ~1503); `apps/desktop/src-tauri/src/commands/items.rs` (`items_next_sku` ~240);
  `apps/desktop/src/services/items.ts` (`nextSku` ~16); `crates/testkit/src/{test_app.rs (with_manager ~794,
  with_fake_shop ~446, items() ~303), fake_manager.rs (search ~643, FakeCall ~34, FakeAnswer ~46), fake_commerce.rs
  (item_search ~480, `state.reads`, `state.unreachable`)}`; `crates/testkit/tests/suite/manager/{mg6_search.rs (SEARCH,
  key_only, keyed, hit, page), mg4_wake.rs (WAKE_ROUTE, STATUS_ROUTE)}`; `crates/testkit/tests/suite/cr24_phone_start.rs`
  (`cr24_c4b`: a phone with `sku_prefix` set through `TestPhone::start_following`); `crates/testkit/examples/
  manager_live.rs` (`scenarios()` ~566, `live.check`).

## What planning found (verified, 2026-12-14, HEAD `d8271ba6`)
- `ItemsService::next_sku(prefix)` is today's `<prefix>-<NNNN>`: local SKUs through `items_by_sku_range` (byte order,
  case-sensitive), then up to 50 shop candidates through `item_search`; a shop error returns the first candidate. It
  stays exactly as it is and becomes the fallback (05B House SKU 5 "the earlier proposal").
- `Clock` (`crates/core/src/ports/clock.rs`) gives only `now_ms` (UTC) and `mono`. Core already turns `now_ms` into a
  local day with `chrono::Local` (`crates/core/src/services/sessions.rs` ~651). `ManualClock` starts at 0 in
  `TestApp::create`.
- The shop's `item_search(sku)` matches the variant SKU exactly (`crates/core/src/ports/commerce.rs` ~70; the fake
  compares bytes, `fake_commerce.rs` ~489) and every fake read is logged in `state.reads`.
- `ItemSupplier` has one method that reaches Manager's search (`search(text)`, sent as `q`); `WorkService::search` keeps
  **one** search in memory (`inner.search`) for the dialog. A probe through it would replace the dialog's kept answer,
  and an asleep answer joins the wake flow — both forbidden for the proposal. So the probe is a separate port method and
  service method (HS-4, HS-5).
- `ItemSupplier` is implemented twice: `ManagerAdapter` and the `AwakeWatch` wrapper (which notes non-asleep answers
  for the outbox, WJ.3). Both gain the new method.
- Contract v2 §5.1 allows exactly one of `sku`, `articleNumber`, `q`; `sku` matches `sku` only, by prefix ignoring
  case, exact and case-insensitive matches ranked first, at most 10 (Manager `search_items.py` ~119 and `_match` ~70;
  the fake implements the same, `fake_manager.rs` ~643). An exact, case-insensitive compare on the answer's `sku`
  therefore decides "Manager holds it".
- Manager's own prefix lookup is the trimmed, case-sensitive dict key (`sku_prefix_for_category`); the book says
  "trimmed and ignoring case" for us (D39). Manager matches the stored SKU after `strip()` (D34).
- `items_sku_lower` (`crates/infra/src/sqlite/migrations/023_query_indexes.sql`) and the unique `sku` index exist; HS-3
  needs neither a new index nor a new SQL statement.
- `GET /api/phone/v1/items/new` (`items_new`) answers `{sku, types, types_failed}` and is pinned by `cr24_c4a`.
- `mg6_c9c_no_sku_in_manager` is the only Rust caller of `session_actions::next_sku` outside the command and the route.

## Unit 1 — The house SKU rule

**Unit id:** `MGCc·U1` · **Rows:** MGCc·C1–C6 · **Changes app files:** yes

### Goal
Core gets the rule as data and functions (HS-1, HS-2) and `ItemsService::propose_sku` (HS-3): this Mac's numbers, the
day, the shop skip, the fallback. Manager is a closure argument here (`&|_| None` in U1's rows); U2 wires it.

### Files
New: `crates/core/src/mechanisms/house_sku.rs`, `crates/testkit/tests/suite/manager/mgcc_house_sku.rs`. Edited:
`crates/core/src/mechanisms/mod.rs` (`pub mod house_sku;`), `crates/core/src/services/items.rs` (`propose_sku`; a
private case-variants helper), `crates/testkit/tests/suite/manager/mod.rs`.

### Core mechanisms (the only place unit tests are allowed)
- `HOUSE_SKU_PREFIXES` and `house_prefix(item_type) -> Option<&'static str>` — C1.
- `day_code(day: chrono::NaiveDate) -> String` and `house_sku(prefix, n, day) -> String` — C2.
- `house_number(sku, prefix, day) -> Option<u64>` — C3.

### Ordered tasks
1. `house_sku.rs` per §13 HS-1 and HS-2, with the module doc naming 05B MC-22 amended and E38 and **no** Manager word
   (H7: "house SKU prefixes by item type"); its unit tests are C1–C3.
2. `ItemsService::propose_sku` per HS-3; `next_sku` untouched.
3. `mgcc_house_sku.rs`: `DAY_MS`, `NEXT_DAY_MS`, a helper that moves the clock to a day, and rows C4–C6 on
   `TestApp::with_fake_shop()` with `a.items().with_commerce(Some(a.fake_shop()))` and Manager `&|_| None`.

### Criteria (6 criteria, 24 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCc·C1(a) | `house_prefix` (unit) | each of the 27 types of 05B House SKU 1 written out in the test (Armchairs … Writing Desks) | its prefix as the book lists it (Armchairs `Ach` … Writing Desks `Wd`), all 27; `HOUSE_SKU_PREFIXES.len()` is 27 | 05B House SKU 1 |
| MGCc·C1(b) | `house_prefix` (unit) | `"  dining chairs "`; `"SIDE TABLES"`; `"Nest of Tables"` | `Some("Ch")`; `Some("Sdt")`; `Some("Nt")` | 05B House SKU 1 "trimmed and ignoring case" |
| MGCc·C1(c) | `house_prefix` (unit) | `""`; `"Chair"`; `"Dining Chair"`; `"Side Table"`; `"Lamp"` | `None` each | 05B House SKU 5 "a type not in the table" |
| MGCc·C2(a) | `day_code` (unit) | 2026-12-14; 2027-01-05 | `"141226"`; `"050127"` | 05B House SKU 2 |
| MGCc·C2(b) | `house_sku` (unit) | (`"Ch"`, 3, `"141226"`); (`"T"`, 12, `"050127"`) | `"Ch3-141226"`; `"T12-050127"` (no padding) | 05B House SKU 3 "No padding" |
| MGCc·C3(a) | `house_number` (unit), prefix `Ch`, day `141226` | `Ch3-141226`; `cH12-141226`; `Ch7141226`; `Ch03-141226`; `" Ch4-141226 "` | `Some(3)`; `Some(12)`; `Some(7)`; `Some(3)`; `Some(4)` | 05B House SKU 3 (pattern ignoring case, optional dash), D34 |
| MGCc·C3(b) | `house_number` (unit) | (`Chd1-141226`, `Ch`); (`Sdt3-141226`, `Sd`) | `None`; `None` | 05B House SKU 3 "`Sd` never matches `Sdt3` and `Ch` never matches `Chd1`" |
| MGCc·C3(c) | `house_number` (unit), prefix `Ch`, day `141226` | `Ch3-131226`; `Ch-141226`; `Ch141226`; `Ch3-141226x`; `Ch3--141226`; `XCh3-141226`; `Ch99999999999999999999-141226` | `None` each (another day; no number; no number; trailing text; two dashes; text before the prefix; a number beyond `u64`) | 05B House SKU 3 |
| MGCc·C4(a) | `ItemsService::propose_sku` (service; clock at `DAY_MS`) | no items; `("Dining Chairs", None, no Manager)` | `Ok(Some("Ch1-141226"))` | 05B House SKU 1–3 |
| MGCc·C4(b) | the same | items `Ch1-141226`, `CH4-141226`, `ch2141226`, `Chd9-141226`, `Ch7-131226`, `Sd5-141226` (made with `create_local`); `"Dining Chairs"`; `"Sideboards"`; `"Side Tables"` | `Some("Ch5-141226")`; `Some("Sd6-141226")`; `Some("Sdt1-141226")` | 05B House SKU 3, M29 addendum |
| MGCc·C4(c) | the same, next day | then the clock moved to `NEXT_DAY_MS`; `"Dining Chairs"` | `Some("Ch1-151226")` | 05B House SKU 2 "the Mac's local calendar day when the proposal is made", D32 |
| MGCc·C4(d) | the same | `"  dining chairs "` with C4(b)'s items | `Some("Ch5-141226")` (the table's prefix, not the typed case) | 05B House SKU 1 |
| MGCc·C5(a) | `propose_sku`, no house prefix | item `VF-0420`; (`"Chair"`, `Some("VF")`) | `Some("VF-0421")` | 05B House SKU 5 "the earlier proposal when `sku_prefix` is set" |
| MGCc·C5(b) | the same | (`""`, `Some("VF")`) | `Some("VF-0421")` | 05B House SKU 5 "no type chosen yet" |
| MGCc·C5(c) | the same | (`"Chair"`, `None`); (`"Chair"`, `Some("")`); (`""`, `None`) | `None` each | 05B House SKU 5 "otherwise no proposal" |
| MGCc·C5(d) | the same | item `VF-0420`; (`"Dining Chairs"`, `Some("VF")`) | `Some("Ch1-141226")` (the house prefix wins) | 05B House SKU 1, 5 |
| MGCc·C6(a) | `propose_sku` with the fake shop | C4(b)'s items; the shop holds products `Ch5-141226` and `Ch6-141226`; `"Dining Chairs"` | `Some("Ch7-141226")` | 05B House SKU 4 "skipped while the shop finds it" |
| MGCc·C6(b) | the same | the shop holds `Ch6-141226` only | `Some("Ch5-141226")` (a later held number does not move the proposal) | 05B House SKU 4 |
| MGCc·C6(c) | the shop failing | C4(b)'s items; the shop holds `Ch5-141226`; `state.unreachable = true` | `Ok(Some("Ch5-141226"))`; the shop's `state.reads` gained exactly one `item_search` | 05B House SKU 4 "not asked again for this proposal … never fails", D30 |
| MGCc·C6(d) | 50 held | no items; the shop holds `Ch1-141226` … `Ch50-141226` (50 products) | `Some("Ch1-141226")`; `state.reads` gained exactly 50 `item_search` (none for `Ch51-141226`) | 05B House SKU 4 "up to 50 candidates", D30 |
| MGCc·C6(e) | the shop's answer is exact | the shop holds `ch1-141226` (lower case) and `Ch1-1412260`; no items | `Some("Ch1-141226")` (the shop's search is by exact variant SKU, as today: neither holds it) | 05B House SKU 4 "`item.search`, as today", 07A MC-11 |
| MGCc·C6(f) | no shop configured | `ItemsService` without commerce; C4(b)'s items | `Some("Ch5-141226")` | 05B House SKU 4 "a source that is not configured" |
| MGCc·C6(g) | create stays the check | `create_local("Ch5-141226", …)` while the shop holds it (the proposal skipped it, but a typed SKU can still be it) | `Err(SkuInShop { sku: "Ch5-141226" })`, nothing created | 05B "the checks at create are unchanged" |
| MGCc·C6(h) | nothing is reserved | `propose_sku("Dining Chairs", …)` twice with no create in between | the same `Some("Ch1-141226")` both times | 05B House SKU 4 "Nothing is reserved" |

### Unit test commands
`cargo test -p psm-core house_sku` · `cargo test -p psm-testkit --test suite -- manager::mgcc_house_sku::` ·
`cargo test -p psm-testkit --test suite -- p07_shell_sessions_ui::c5e p13_publish_runs::c9g`

## Unit 2 — The Manager probe, the shared action, the routes

**Unit id:** `MGCc·U2` · **Rows:** MGCc·C7–C11 · **Changes app files:** yes

### Goal
Manager is asked "do you hold exactly this SKU?" with `sku=` (HS-4), through a `WorkService` method that never joins a
wake and never touches the dialog's kept search (HS-5). The shared action, the Mac command and the new phone route pass
the item type (HS-6). The live row proves the lookup against the local Manager.

### Files
New: `crates/testkit/tests/suite/manager/mgcc_probe.rs`. Edited: `crates/core/src/ports/work.rs`
(`ItemSupplier::find_sku`), `crates/core/src/services/work/wake.rs` (`AwakeWatch::find_sku`),
`crates/core/src/services/work/supplier.rs` (`WorkService::holds_sku`), `crates/integrations/src/work/manager/mod.rs`
(`ManagerAdapter::find_sku`), `crates/integrations/src/session_actions.rs` (`next_sku(h, item_type)`),
`crates/integrations/src/phone/routes.rs` (route `GET /api/phone/v1/items/sku` → `items_sku`; `items_new` passes
`""`), `apps/desktop/src-tauri/src/commands/items.rs` (`items_next_sku(item_type)`), `apps/desktop/src/services/
bindings.ts` (regenerated), `apps/desktop/src/services/items.ts` (`nextSku(itemType = '')`),
`crates/testkit/tests/suite/manager/{mod.rs, mg6_pick.rs (declared)}`, `crates/testkit/examples/manager_live.rs` (C11),
`docs/intention/evidence/manager_live_check.md` (regenerated by the live run, when it runs), the guide files below.

### Core mechanisms
None new (the probe is a boundary call; its rows are at the service and the fake's call log).

### Ordered tasks
1. `ItemSupplier::find_sku` in the port; `ManagerAdapter::find_sku` per HS-4 (one `GET
   session-manager/items/search?sku=<sku>` built with `wire::query`, `CallKind::User`, the answer parsed by
   `wire::search`); `AwakeWatch::find_sku` delegates through `self.seen(…)` as `search` does.
2. `WorkService::holds_sku` per HS-5.
3. `session_actions::next_sku(h, item_type)` = `items(h).propose_sku(item_type, h.settings.sku_prefix.as_deref(),
   &|sku| h.work.holds_sku(sku))`; doc comment names E38.
4. `items_next_sku(state, item_type: String)`; the route `GET /api/phone/v1/items/sku` (`items_sku`, `item_type` from
   `Query(params)`, absent = `""`; answer `{"sku": <string|null>}` through `api(…)` as `items_new`); `items_new` calls
   `next_sku(h, "")`.
5. Bindings: `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings`;
   `services/items.ts` `nextSku(itemType = '')` → `commands.itemsNextSku(itemType)` (its doc: the house SKU of the
   type, else the `sku_prefix` proposal, else null). No window call site changes (MGCd passes the type).
6. Re-derive `mg6_c9c`; tests C7–C10.
7. C11: append a scenario at the end of `scenarios()` in `manager_live.rs` and run `tools/manager_local/run.sh live`
   (it rewrites `docs/intention/evidence/manager_live_check.md`). If this session cannot run it (the sandbox forbids the
   local Manager's ports, its Postgres or `~/.psm-local-manager/`), say so in the Review log with the exact error; the
   orchestrator runs it before review, as for MG9 and MGCb.
8. Guide (below).

### Criteria (5 criteria, 18 rows)
Fixtures: `keyed()` and `key_only()` from `mg6_search.rs` (key stored, the fake's addresses, tracking not configured);
the clock at `DAY_MS`; `h = a.app.handles()`. "Manager holds X" = the fake's `SEARCH` route scripted with
`page(vec![hit(…, Some(X), …)], false)`; unscripted, the fake's model (items `PSMT-01…05`) answers, which holds no house
SKU.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCc·C7(a) | `WorkService::holds_sku` and the fake's call log | `keyed()`; the search scripted with one hit whose `sku` is `CH5-141226`; `holds_sku("Ch5-141226")` | `Some(true)`; the fake recorded exactly one call: `GET`, host of `SERVER`, path `/api/v1/session-manager/items/search`, query exactly `sku=Ch5-141226`, `activity_header` `Some("user")`, `key_sent` true | 05B House SKU 4 "Manager's item search by `sku`, exact match ignoring case", contract §5.1, MC-MG16 (`user`), D26 |
| MGCc·C7(b) | the same | scripted hits: `sku` `Ch5-1412261` (article `A-1`), and `sku` null with article `Ch5-141226` | `Some(false)` (a longer SKU and an article number never count) | 05B House SKU 4 "exact match" |
| MGCc·C7(c) | the same | scripted empty page | `Some(false)` | contract §5.1 "an empty array is a 200" |
| MGCc·C7(d) | the dialog's kept search is untouched | `search("PSMT", …)` answered by the model; then `holds_sku("Ch1-141226")`; then `search("PSMT", …)` again | the second search answers the same hits; the fake's search route has exactly 2 calls in all (the first search and the probe), so the kept answer was reused | 09D §5 (the dialog's search), master plan §4.1 `services/work/supplier.rs` "one search at a time is kept" |
| MGCc·C8(a) | `session_actions::next_sku(&h, "Dining Chairs")` | Manager holds `ch1-141226` (first probe), then the model answers | `Some("Ch2-141226")` | 05B House SKU 4 "or Manager holds an item with that SKU" |
| MGCc·C8(b) | the same | the shop holds `Ch1-141226`; Manager's scripted answers: `Ch2-141226` held, then empty | `Some("Ch3-141226")` | 05B House SKU 4, M29 addendum "skipping only numbers the shop or Manager were found to hold", D27 |
| MGCc·C8(c) | the same | items `Ch1-141226`, `Ch2-141226` on this Mac; Manager holds `Ch3-141226` | `Some("Ch4-141226")` | 05B House SKU 3–4 |
| MGCc·C9(a) | the proposal, Manager not configured | `TestApp::with_manager()` with no key stored | `next_sku(&h, "Dining Chairs")` = `Some("Ch1-141226")`; the fake recorded no call at all | 05B House SKU 4 "a source that is not configured … is not asked" |
| MGCc·C9(b) | the proposal, Manager asleep | `keyed()`; the search scripted `503`; then tick 5 s | `Some("Ch1-141226")`; exactly one call to the search route; no call to `WAKE_ROUTE` or `STATUS_ROUTE`; `a.app.work.state()` is not `TrackerState::Waking { .. }` | 05B House SKU 4 "never waits for Manager to wake", 09D §6.7, MC-MG15 §1, D26 |
| MGCc·C9(c) | the same, a time-out | the search scripted `Hang` | as C9(b) | 09D §6.7 "15 s timeout … asleep" |
| MGCc·C9(d) | the same, a refused connection | the search scripted `Refuse` | as C9(b) | 09D §6.7 "a connection error" |
| MGCc·C9(e) | a wake flow already runs | `keyed()`; a dialog `search("PSMT", …)` scripted `503` (it answers `Waking` and the flow starts); then `next_sku(&h, "Dining Chairs")` | `Some("Ch1-141226")`; the search route's call count is unchanged by the proposal; the dialog search still answers `Waking` | 05B House SKU 4 "asleep", D28 |
| MGCc·C9(f) | Manager refuses the key | `keyed()` with a tracking configuration (key, photographer, reason, enabled); the search scripted `401` | `Some("Ch1-141226")`; `a.app.work.state()` is `TrackerState::Off(OffReason::KeyRefused)` (as after a search's 401) | 09D §4 "a 401 at any time turns tracking off", D29 |
| MGCc·C9(g) | Manager answers a server error | the search scripted `500` | `Some("Ch1-141226")`; exactly one call to the search route | 05B House SKU 4 "failing" |
| MGCc·C10(a) | the Mac command's body (`session_actions::next_sku`) | `keyed()`; `"Sofas"`; then `""` with `h.settings.sku_prefix = Some("PSM")` and item `PSM-0500` | `Some("Sf1-141226")`; then `Some("PSM-0501")` | 05B "every new item … on the Mac", House SKU 5 |
| MGCc·C10(b) | the phone route `GET /api/phone/v1/items/sku` | the C10(a) app paired (`mg6_phone.rs`'s `Phone`); `?item_type=Dining%20Chairs` | `200` `{"sku": "Ch1-141226"}`, equal to `session_actions::next_sku(&h, "Dining Chairs")` on the same state | 05B "on the phone", 09D §5 "one shared action", D25 |
| MGCc·C10(c) | the same route | no `item_type` and no `sku_prefix`; `?item_type=Chair` with `sku_prefix` `PSM` (a phone started as `cr24_c4b` starts one) | `{"sku": null}`; `{"sku": "PSM-0501"}` | 05B House SKU 5 |
| MGCc·C11(a) | the live check (local Manager) | the live app with its key; `a.app.work.holds_sku("PSMT-01")`, `holds_sku("psmt-01")`, `holds_sku("PSMT-0")` | row `MGCc·C11(a) Manager's sku lookup holds PSMT-01 in any case and not the prefix PSMT-0` passes: `Some(true)`, `Some(true)`, `Some(false)` | contract §5.1 (grounded live, charter rule 17), D26 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mgcc_probe::` ·
`cargo test -p psm-testkit --test suite -- manager::mg6_` · `cargo test -p psm-testkit --test suite -- cr24_phone_start::` ·
`cargo test -p psm-desktop --lib` · `cd apps/desktop && npm run typecheck` · `tools/manager_local/run.sh live` (C11;
see task 7)

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/01_product.md` the "Create item/session" row (~21): "SKU proposed from a prefix" → the house SKU
  `<prefix><N>-<DDMMYY>` of the item type (05B MC-22 amended, E38), else the `sku_prefix` proposal, else none.
- `docs/guide/02_architecture.md`: the session-actions line (~531) `items_next_sku(item_type)` → `next_sku(h,
  item_type)`; the phone routes (~2256) gain `GET /items/sku?item_type=` → `{sku}`; §Manager (the supplier lines):
  `find_sku` / `holds_sku` (header `user`, never joins a wake, skipped when asleep or a flow runs).
- `docs/guide/03_rules_and_principles.md` (Manager rules): "a SKU proposal never waits for Manager".
- `docs/guide/04_change_impact.md`: the item-commands row (~192) names `items/sku` and `mgcc_house_sku.rs`,
  `mgcc_probe.rs`; a new row: the house prefix table (`mechanisms/house_sku.rs`) ↔ Manager's
  `ITEM_CATEGORY_SKU_PREFIXES` (a change in Manager's table needs an app update; 05B "fixed copy").

## Review mode
The reviewer runs, once: `cargo test -p psm-core house_sku` · `cargo test -p psm-testkit --test suite --
manager::mgcc_` · `cargo test -p psm-testkit --test suite -- cr24_phone_start:: p07_shell_sessions_ui::c5e
p13_publish_runs::c9g` · `cd apps/desktop && npm run typecheck`, and reads `docs/intention/evidence/
manager_live_check.md` for C11 (the row passed, dated after the implementer's last production commit). The
implementer's closing stamp stands. Also check by reading: `house_sku.rs` holds no Manager word or contract identifier
(H7); the table equals 05B's 27 rows; `holds_sku` never calls `wake.join` and never writes `inner.search`; the probe's
header is `user`; `next_sku` (the fallback) is unchanged.

## Manual try-out (the narrative is built from this)
Nothing changes on screen in this milestone: the screens that use the new proposal come in MGCd. In this worktree
(`~/Desktop/Developer/Photo-Session-Manager-sku`):
1. Start the dev app on scratch data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`),
   open New session, type a title and choose Create: the SKU box behaves exactly as before (the `sku_prefix`
   proposal, or empty).
2. Run the live check against the local Manager: `tools/manager_local/run.sh live`. It ends with "0 failed", and the
   row `MGCc·C11(a)` passes: Manager's lookup by SKU finds `PSMT-01` whatever the letter case, and does not count the
   shorter `PSMT-0`.

## Review log

### Implement r1 (2026-12-14, codex)

Built the 27-prefix house rule, local-day sequence, local/shop/Manager candidate checks, a `sku=` lookup that neither wakes Manager nor changes dialog search memory, the shared action, Mac command, phone route, bindings, live scenario and guide updates. The previous no-type proposal remains the fallback; `mg6_c9c` was re-derived only to pass `""` and its outcome stayed unchanged. Assumptions: the plan's `DAY_MS`/`NEXT_DAY_MS` are authoritative fixtures; a missing Manager key means no probe; a failed shop or Manager lookup skips that source for this proposal; the existing fake shop is configured for the shared action tests. No semantic deviation. A temporary hand-edited binding made `npm run build` possible before `export_bindings`; the generated binding matched it. The live check could not start in this sandbox: `tools/manager_local/run.sh live` failed with `PermissionError: [Errno 1] Operation not permitted: '/Users/davidloorenz/.psm-local-manager/key'` at `os.chmod(KEY_FILE, 0o600)`; the orchestrator must run it outside the sandbox before review. The one full suite reached only three known Vision/ANE sandbox failures (`ic4_c4c`, `ic4_c4d`, `id1_c2b`), while 133 other engine tests passed before Cargo stopped. Clippy initially found `single_match` in the new service code; a narrow fix passed clippy on the changed crates. `npm run build`, `cargo fmt --check`, TypeScript typecheck and `npm test` (2324) passed. The closing suite was not rerun by flow §4A.

### Review r1 (2026-12-14, opus) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `46aca8be` (U1), `a1ad5214` (U2) and the closing `77e5dd17` in `git log`.
**Perimeter.** `git diff --stat 46aca8be^ 77e5dd17`: U1's 5 paths and U2's 17 paths are exactly the plan's and the
handoff's lists; the closing commit adds only the clippy edit in `items.rs`, the plan's tracker/log and the handoff. The
evidence file came from the orchestrator's live run (`fc20d09a`). No undeclared path.
**Checks (review mode, once, reviewer, tree `ebd1667f`).** `cargo test -p psm-core house_sku` 3 passed;
`cargo test -p psm-testkit --test suite -- manager::mgcc_` 33 passed; `… -- cr24_phone_start:: p07_shell_sessions_ui::c5e
p13_publish_runs::c9g` 19 passed (the fallback and `GET /items/new` unchanged); `npm run typecheck` clean. The
implementer's closing stamp was incomplete (its workspace run stopped at `psm-illustrate`'s sandbox-only Vision failures
before the app suite ran; clippy re-ran only on changed crates), so the reviewer ran the gate outside the sandbox:
`cargo test --workspace --no-fail-fast` → 4649 passed, 0 failed (the Vision tests included);
`cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean. The implementer's
`npm run build` / `npm test` (2324) stand. C11(a): `docs/intention/evidence/manager_live_check.md` 2026-12-14 09:29,
Session Manager `18bf2e7c` (after `77e5dd17`, the last production change), 32 passed 0 failed, the C11(a) line PASS.
**Verified correct (by reading).**
- HS-1: `HOUSE_SKU_PREFIXES` equals 05B's 27 pairs, compared row by row; `house_prefix` trims and lower-cases both sides.
  `house_sku.rs` holds no Manager word or contract identifier (H7); no added line in `crates/core` names Manager.
- HS-2: `house_number` trims, compares the first `prefix.len()` bytes ignoring ASCII case (`get` keeps char
  boundaries), strips the day then at most one `-`, digits only, `u64` parse (overflow → `None`).
- HS-3: one transaction over the ASCII case variants of the prefix with the existing `items_by_sku_range` (no new SQL;
  `cr32_query_plans` green); `checked_add`; shop first, an error stops the shop for this proposal; Manager asked only
  when the shop does not hold the candidate, and `None` returns the candidate (equivalent to "not asked again"); 50
  held → the first. The store transaction ends before any network call. `next_sku` is byte-for-byte unchanged.
- HS-4: one `GET session-manager/items/search?sku=<trimmed>` via `wire::query`, `CallKind::User`, parsed by
  `wire::search`, held iff a hit's trimmed `sku` equals ignoring case; 3…128 guard. `AwakeWatch::find_sku` goes
  through `seen`.
- HS-5: `holds_sku` returns `None` without a call when no key is stored or `inner.wake.running()`; the lock is dropped
  before the call; `Refused` runs `answer_off` / `recompute` / `settle` as the search's 401 branch; never touches
  `wake.join`/`lift`, `inner.search` or `WorkSearchReady`.
- HS-6: `session_actions::next_sku(h, t)` is the contract's one line; the Tauri command and `GET /items/sku` (token
  through `api`, `item_type` absent = `""`) are thin (H8); `items_new` passes `""`; bindings regenerated; `nextSku(itemType
  = '')` keeps every window call compiling.
- Each of the 42 rows has a test at its boundary that asserts the exact outcome and fails on a wrong one (C1–C3 unit
  tables; C4–C6 values and the shop's read counts; C7 the fake's call record; C7(d)/C9(e) call counts on the fake's
  route are the row's own boundary; C9(f) the tracker state; C10(b) the route body equals the shared action). Variation
  run: `mgcc_c4a` under `TZ=Pacific/Kiritimati` (UTC+14) fails with `Ch1-151226`, so the day is the local calendar day
  (D32) and the test catches a wrong day.
- Declared re-derivation `mg6_c9c` changes only the call; guide 01–04 updated as the plan lists.
**Assumptions (handoff).** Noon-UTC fixtures as the plan sets them; a missing key, running wake or unreachable Manager
skips the probe for this proposal; the shop is asked first and exactly. All three restate D27, D28, D32; none
contradicts 05B or 09D.
**Notes.** 1, in `docs/implementation/backlog_manager/MGCc_house_sku.md` (a hanging Manager can hold a proposal for the
adapter's 15 s time-out, every proposal). **Owner cards:** 0.
