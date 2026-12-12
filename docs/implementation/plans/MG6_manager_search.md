---
phase: MG6_manager_search
title: Finding items in Manager, backend — the supplier search (3…128 characters, user header, joins the wake, the answer kept for its query), the fold onto Mac and shop rows, picking a hit (reuse, adopt or create; the Manager link and the barcode in one transaction; the item type proposed), preview and swatch bytes in memory only, and the correction "Time on this item was wrong…"
difficulty: normal
projection: no
depends_on: [MG5_time_indicator]
blocked_on: none
---
# MG6 — Manager search, pick and correction: the backend (book `09D` §5, §8, MC-MG6, MC-MG13 §4, MC-MG14, MC-MG15; M-MG6, M-MG12)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter = the handoff's declared paths over `1837e9f4^..c202023b` (U1–U4) + close `ac3cf369`; Review mode green (`manager::` 166, core `work` 16); implementer's full-suite stamp stands; all 49 rows (U1–U4) have a boundary test that fails on a wrong outcome; no supplier URL in any DTO or phone answer, `supplier.rs` writes no file, link + barcode in one SQLite transaction; H1–H8 hold; no assumption contradicts 09D; 0 owner cards; 6 backlog notes in `backlog_manager/MG6_manager_search.md`; handoff_MG6_manager_search_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Everything the New session search and the correction need from the backend: the item supplier's search through
`WorkService` (MC-MG14 §4, wake joiner), the fold (MC-MG14 §2) as a pure function exposed to the window, picking a hit
(MC-MG14 §3), images as data URLs from memory (never disk, never a remote address in the webview), and the correction
(09D §8, MC-MG13 §4) with its wake join. Only the item reference crosses from the supplier into the tracker (MC-MG6).
**Not here:** the screens (MG8); the shop's search (unchanged, D8). **Also here (owner 2026-12-11):** the phone's routes and the shared pick in `start` (Unit 4, master plan §11).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG6·C<n>(<row>)`. Tests are named after their row (`mg6_c6c_<slug>`).
- **Open details:** book `09D` §5, §8, §10A MC-MG6, MC-MG13 §4, MC-MG14, MC-MG15; contract §5.1, §7a;
  `master_plan_manager.md` §4.6, §5 WJ, §6 D8, D10, D11; book `05B` (new item rules); then the smallest option.
  Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions**:
  `apps/desktop/src-tauri/src/lib.rs` `collect_commands!` gains the MG6 commands; `readGuard.ts` `CLASSES` gains the
  MG6 exports.
- **Never in the suite:** the network. The fake answers search (its model, or a script) and serves preview bytes from a
  route the test scripts (`GET https://img.test/…` through the same `ManagerHttp`, recorded).
- **Test homes:** pure rows in `crates/core/src/mechanisms/work.rs`' tests; `TestApp` rows in
  `crates/testkit/tests/suite/manager/{mg6_search.rs, mg6_pick.rs, mg6_correction.rs}`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG6_manager_search.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Supplier search: length rule, the answer, waking, kept answer, stop, off and unavailable, type proposal | 5 | 13 | yes (core, integrations, desktop commands) |
| U2 | Fold, pick, images in memory | 5 | 14 | yes (core, integrations, infra, desktop commands) |
| U3 | Correction: availability, the call, answers, waking, the stored reference | 4 | 9 | yes (core, desktop commands, guide) |
| **Total** | | **14** | **36** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.1 (`SupplierHit`, `SupplierPage`, `ItemSupplier`, `fold`, `search_text`), §4.6, §4.9
  (Search, Correction), §5 AD, WJ, §6.
- Book `09D` §5, §8, MC-MG14, MC-MG15, MC-MG13 §4; contract §5.1 (fields, order, `truncated`), §7a (answers).
- Code: `crates/integrations/src/{session_actions.rs (ItemHit ~317, search_items ~429, search_shop ~448, adopt ~472,
  create_item ~483), item_pick.rs (adopt ~21)}`; `crates/core/src/services/items.rs` (`search_local` ~45,
  `create_local` ~270, `update_identity` ~357); `crates/core/src/ports/store.rs` (`insert_item_link` ~237,
  `item_link`); `apps/desktop/src-tauri/src/commands/items.rs` (`items_search` ~198, `items_search_shop` ~218,
  `item_adopt` ~250, `item_create` ~94); `crates/core/src/services/work/{mod.rs, wake.rs}`.

## What planning found (verified, 2026-12-11)
- The window receives the Mac answer and the shop answer from two commands with their own debounces (75 ms, 300 ms;
  `NewSessionDialog.tsx`). The fold needs all three lists, so it is one pure core function exposed as a command the
  window calls with the lists it holds (`items_supplier_fold`, ON_DEMAND, no I/O): the rule lives once, in Rust.
- Shop hits carry `sku` and `barcode` (`ItemHit`), so the fold has what it needs.
- A preview photo given to the webview as a URL could be kept in its disk cache (MC-MG14 §4): images go as data URLs
  fetched by the backend; the hit DTO carries `has_preview`, never the URL. The upholstery swatch follows the same path
  (same risk).

## Unit 1 — Supplier search

**Unit id:** `MG6·U1` · **Rows:** MG6·C1–C5 · **Changes app files:** yes

### Goal
`services/work/supplier.rs`: `search(query)` → `SupplierSearch { Hits { page, proposed_types }, Waking { phase },
Unavailable, Off }`. One kept answer (the last query's) for the `WorkSearchReady` re-ask and the images. A search
joins the wake (`Joiner::Search(query)`); it is still waiting while its query is the last one asked and the dialog has
not called stop.

### Files
New: `crates/core/src/services/work/supplier.rs`, `crates/testkit/tests/suite/manager/mg6_search.rs`. Edited:
`crates/core/src/{services/work/{mod.rs, wake.rs}, events.rs (WorkSearchReady + arm)}`, `crates/integrations/src/work/
manager/{mod.rs, wire.rs}`, `apps/desktop/src-tauri/src/{commands/items.rs or commands/work.rs, lib.rs}`,
`apps/desktop/src/services/{work.ts, events.ts}`, `readGuard.ts`, bindings (generated).

### Core mechanisms
- `search_text` gate (MG1) — C1. The wake join for a search (MC-MG15 §1–§3) — C3. Item type proposal (MC-MG14 §3,
  case-insensitive, trimmed equality with a known shop product type) — C5.

### Criteria (5 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG6·C1(a) | from three characters | `items_search_supplier("PS")`; `("  PSM ")`; a 129-character text | no call, `{ state: "hits", hits: [] }`; one `GET /api/v1/session-manager/items/search?q=PSM` with `user`; no call | 09D §5, MC-MG14 §4, M-MG6 |
| MG6·C2(a) | the answer | the fake's model for `q=PSMT` | hits in the fake's order with `supplier_id`, `sku`, `barcode` (= `articleNumber`), `category` (`itemType.name`), upholstery `{ name, code }`, `has_preview`; no URL in the DTO | 09D §5, contract §5.1 |
| MG6·C2(b) | truncated and empty | script `{"items":[…10],"truncated":true}`; `{"items":[],"truncated":false}` | `truncated: true`; `hits: []` (state `hits`) | 09D §5 |
| MG6·C3(a) | a search wakes Manager | `items_search_supplier("PSMT")` answered 503; wake `STARTING`, status `READY`; the search answered 200 | the command returns `{ state: "waking" }` at once; after `READY` the same search URL is sent again; one `work_search_ready { query: "PSMT" }` event; `items_search_supplier("PSMT")` then returns the hits with no new call | MC-MG15 §1–§3, D11, wake §5 row 3 |
| MG6·C3(b) | a search and a heartbeat share one flow | applied A, heartbeat due; both answered 503 | one `POST /system/wake`; both re-sent after `READY` | wake §5 row 3, M-MG7 |
| MG6·C3(c) | the query moved on | a search `PSMT` waiting; `items_search_supplier("PSMT-0")` (also asleep) | only `PSMT-0` waits; after `READY` only `PSMT-0` is sent; one event for `PSMT-0` | MC-MG15 §2, MC-MG14 §2 ("only the answer to the box's current query") |
| MG6·C3(d) | the dialog closed | a search waiting alone; `items_search_supplier_stop()` | the flow ends (`nobody`); the kept answer and images dropped | MC-MG15 §2, MC-MG14 §4 |
| MG6·C4(a) | not configured | no key stored | `{ state: "off" }`; no call | 09D §5 |
| MG6·C4(b) | unavailable | answered 401; 404 `Not Found`; 500; a barred wake (MG4·C3(a)) | `{ state: "unavailable" }` each; the 401 also turns tracking Off (`KeyRefused`) | 09D §5, §4 |
| MG6·C4(c) | the other searches are unaffected | the supplier search hangs (a blocking test transport, 2 s); `items_search("PSMT")` and `items_search_shop("PSMT")` meanwhile | both answer as without Manager, within their usual time (< 200 ms with the fakes) | M-MG5, 09D §5 |
| MG6·C4(d) | works with tracking off | key stored, the switch off | the search is sent (search needs only the key) | 09D §5 |
| MG6·C5(a) | the type proposed | shop product types `["Armchair", "Sofa"]`; hit category ` armchair `; hit category `Dining table`; category null | `proposed_type: "Armchair"`; none; none | MC-MG14 §3 |
| MG6·C5(b) | only the reference crosses | after a search, the tracker's next `set` for a session made from a hit | its `item` holds only `itemId`, `articleNumber`, `sku`; no hit field is stored on the session or item other than the link and barcode (U2) | MC-MG6, M-MG6 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg6_search::`

## Unit 2 — Fold, pick, images

**Unit id:** `MG6·U2` · **Rows:** MG6·C6–C10 · **Changes app files:** yes

### Goal
`mechanisms::work::fold` and the command `items_supplier_fold`; `item_pick_supplier` (MC-MG14 §3); `items_supplier_image
(query, supplier_id, which: "preview" | "swatch") -> Option<String>` (a `data:` URL; bytes held only in the kept
answer's memory, dropped with it).

### Files
New: `crates/testkit/tests/suite/manager/mg6_pick.rs`. Edited: `crates/core/src/{mechanisms/work.rs (fold),
services/work/supplier.rs (pick, images), services/items.rs (link + barcode in one transaction)}`,
`crates/core/src/ports/store.rs` (`link_supplier_item(item_id, supplier_id, barcode_if_empty)`),
`crates/infra/src/sqlite/store.rs`, `crates/integrations/src/{session_actions.rs (pick wrapper), work/manager/mod.rs
(preview fetch: no key, the image host only)}`, `apps/desktop/src-tauri/src/commands/work.rs`, services, bindings,
`readGuard.ts`.

### Core mechanisms
- `fold` (MC-MG14 §2) — C6, pure. Pick (MC-MG14 §3) — C7–C9. Images in memory (MC-MG14 §4) — C10.

### Ordered tasks
1. `fold(hits, mac, shop) -> FoldResult { folded: Vec<(row ref, hit index)>, left: Vec<hit index> }`; command.
2. Pick: Mac row → reuse; shop row → `adopt` then link; none → `create_item` with the confirmed fields then link; the
   link + barcode in one transaction (`link_supplier_item`); a different existing `manager` link is kept and logged
   `work.link_kept`.
3. Images: the adapter fetches the image URL with no key and no `X-Beyo-Activity` (it is not a Manager API call;
   `ManagerHttp` with a 15 s timeout); `data:image/<type>;base64,…`; nothing written to disk.
4. Tests C6–C10.

### Criteria (5 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG6·C6(a) | folds by SKU or barcode | Mac row `{sku PSMT-01, barcode null}`; hit `{sku PSMT-01, articleNumber PSMA-01}`; shop row `{sku X, barcode PSMA-02}`; hit `{sku null, articleNumber PSMA-02}` | first hit folds into the Mac row; second into the shop row; `left` empty | MC-MG14 §2, M-MG12 |
| MG6·C6(b) | byte for byte | Mac `{sku psmt-01}`; hit `{sku PSMT-01}` | no fold | MC-MG14 §2 |
| MG6·C6(c) | a contradiction | Mac `{sku PSMT-01, barcode PSMA-09}`; hit `{sku PSMT-01, articleNumber PSMA-01}` | no fold (barcodes both set and different) | MC-MG14 §2 |
| MG6·C6(d) | Mac before shop; one fold per row; two hits | a hit matching a Mac row and a shop row; two hits matching the same Mac row | folds into the Mac row only; the two hits: neither folds, both stay in `left` in Manager's order | MC-MG14 §2 |
| MG6·C7(a) | pick onto a Mac row | Mac item `PSMT-01` with empty barcode and no `manager` link; pick its folded hit (`itm_1`, `PSMA-01`) | the same item id; `item_links` (`manager`, `itm_1`); barcode `PSMA-01`; both written in one transaction (a failure injected after the link leaves neither) | MC-MG14 §3, M-MG6 |
| MG6·C7(b) | an existing link is kept | the item already linked to `manager` `itm_9`; barcode `PSMA-07` | link stays `itm_9`; barcode stays `PSMA-07`; log `work.link_kept` | MC-MG14 §3 |
| MG6·C8(a) | pick onto a shop row | shop product (`FakeCommerce`, SKU `PSMT-02`, barcode empty); pick its folded hit | adopted as `item_adopt` does (linked to the shop); then `manager` link `itm_2` and barcode `PSMA-02` | MC-MG14 §3 |
| MG6·C9(a) | a new item from a hit | unfolded hit `{itm_3, PSMT-03, PSMA-03, category null}`; `item_pick_supplier({ supplier_id: "itm_3", sku: "PSMT-03", barcode: "PSMA-03", title: "…", item_type: "Chair" })` | a local item (`origin = local`) with that SKU, barcode `PSMA-03`, type `Chair`; `manager` link `itm_3` | 09D §5, card 5, M-MG6 |
| MG6·C9(b) | 05B refusals | the same SKU already exists on this Mac; the SKU is taken in the shop (05B shop check) | refused with 05B's texts; nothing created; no link | MC-MG14 §3, 05B |
| MG6·C9(c) | no SKU in Manager | hit `{sku null, articleNumber PSMA-05}` picked with the SKU the dialog proposed (`nextSku`) | the item has the proposed SKU and barcode `PSMA-05` | 09D §5 |
| MG6·C10(a) | preview as data | a hit with a preview; `items_supplier_image("PSMT", "itm_1", "preview")`; the fake serves 1 KB of JPEG bytes at `https://img.test/a1.jpg` | returns `data:image/jpeg;base64,…` of exactly those bytes; the image call carries no key and no `X-Beyo-Activity` | MC-MG14 §4 |
| MG6·C10(b) | never on disk | the same, then list every file under the test's data folder and the process temp folder created during the call | no file contains those bytes; no new file at all | MC-MG14 §4, M-MG6 |
| MG6·C10(c) | dropped with the list | a new query `PSMT-0`; then `items_supplier_image("PSMT", "itm_1", "preview")` | `None` (no call) | MC-MG14 §4 |
| MG6·C10(d) | the swatch the same way | `which: "swatch"` for a hit whose upholstery has an image URL | a `data:` URL; no URL in any DTO | MC-MG14 §4 |

### Unit test commands
`cargo test -p psm-core --lib work` · `cargo test -p psm-testkit --test suite -- manager::mg6_pick::`

## Unit 3 — Correction

**Unit id:** `MG6·U3` · **Rows:** MG6·C11–C14 · **Changes app files:** yes

### Goal
`services/work/correction.rs`: `item(session_id) -> { correctable }` (tracking configured — key, photographer, reason,
switch on — and a stored `work_ref` for the item, MC-MG13 §2); `correct(session_id)` → `mark_inaccurate` (`user`;
`worker_id` = the current photographer; the item reference now; the stored `work_ref`), with the answers of 09D §8 and
D10; a 5xx retried with the same bytes on the MC-MG11 §6 schedule while the dialog waits; asleep joins the wake
(`Joiner::Correction`); `correction_get`, `correction_stop`.

### Files
New: `crates/core/src/services/work/correction.rs`, `crates/testkit/tests/suite/manager/mg6_correction.rs`. Edited:
`crates/core/src/services/work/{mod.rs, wake.rs}`, `apps/desktop/src-tauri/src/{commands/work.rs, lib.rs}`, services,
bindings, `readGuard.ts`, guide files below.

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG6·C11(a) | when it is offered | `work_item(S7)` with: configured and a stored `work_ref`; no stored ref; the switch off | `correctable` true; false; false | 09D §8 |
| MG6·C12(a) | the call | `work_correct(S7)` with stored ref `tsp_1`, current `wrk-a` | one `POST /api/v1/photography/items/mark-time-inaccurate` with `user`, body `{"workerId":"wrk-a","item":{…},"photographyRef":"tsp_1"}` | 09D §8, contract §7a |
| MG6·C12(b) | done | answered `marked`; separately `already_marked` (with `photographyRef` `tsp_2`) | `{ state: "done" }` each; the stored ref becomes `tsp_2` after the second | 09D §8, MC-MG13 §2 |
| MG6·C12(c) | no time | 409 `NO_RECORDED_TIME`; 409 `NO_PHOTOGRAPHY_TASK` | `{ state: "no_time" }` each | 09D §8 |
| MG6·C12(d) | other answers | 422 `INVALID_REQUEST`; 409 `PHOTOGRAPHY_REF_MISMATCH` | `{ state: "failed" }`; logged; no retry | D10 |
| MG6·C13(a) | a 5xx is retried while the dialog waits | answered 500 twice, then `marked` | the same bytes sent at +1 s and +2 s; then `done` via `work_correction_get(S7)` | MC-MG13 §4 |
| MG6·C13(b) | the dialog closes | answered 500; `work_correction_stop(S7)` | no further call | MC-MG13 §4 |
| MG6·C14(a) | a correction wakes Manager | answered 503; wake `STARTING`, `READY`; then `marked` | `work_correct` → `{ state: "waking" }`; after `READY` the same bytes once; `work_correction_get(S7)` → `done`; one `work_changed` | MC-MG15 §1, MC-MG13 §4 |
| MG6·C14(b) | it stops waiting when closed | waking; `work_correction_stop(S7)`, nobody else waiting | the flow ends (`nobody`) | MC-MG15 §2 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg6_correction::` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/lib/query` · `npm run typecheck`

## Unit 4 — The phone's Manager search (owner 2026-12-11; 09D §5, E35; master plan §11)

**Unit id:** `MG6·U4` · **Rows:** MG6·C15–C19 · **Changes app files:** yes

### Goal
The phone gets what the Mac's New session dialog gets: `GET /api/phone/v1/items/search/manager`, the image route, and
`StartFrom::Supplier` in `session_actions::start` running the same pick as `item_pick_supplier`. No second search or
pick path: both sides call the Unit 1–2 services.

### Files
New: `crates/testkit/tests/suite/manager/mg6_phone.rs`. Edited: `crates/integrations/src/phone/routes.rs` (two routes),
`crates/integrations/src/session_actions.rs` (`StartFrom::Supplier`), `crates/integrations/src/phone/wire.rs` if the
hit shape lives there.

### Criteria (5 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG6·C15(a) | same search as the Mac | paired phone token; fake Manager answers `PSMT` with `PSMT-01`, `PSMT-03`; Mac has item `PSMT-01` without a session | `GET /api/phone/v1/items/search/manager?q=PSMT` → `state: "hits"`; `items` = both hits in Manager's order, `PSMT-01` with `folded: {kind: "item", item_id}`, `PSMT-03` with `folded: null`; exactly one Manager search call, header `X-Beyo-Activity: user` | 09D §5, MC-MG14 §2 |
| MG6·C15(b) | under 3 characters, off | `q=PS`; tracking off (no key) | `PS` → `state: "hits"`, `items: []`, no Manager call; no key → `state: "off"`, no call | 09D §5, M-MG5 |
| MG6·C15(c) | no URL ever | any hit with preview and swatch | the JSON contains no `http` string anywhere | MC-MG14 §4 |
| MG6·C16(a) | image as data | `GET …/items/search/manager/image?q=PSMT&supplier_id=itm_1&which=preview` after C15(a) | `{data_url: "data:image/jpeg;base64,…"}` of the fake's bytes; nothing written to disk (C10(b)'s check) | MC-MG14 §4 |
| MG6·C16(b) | a query no longer kept | the same with `q=OTHER` | `{data_url: null}`, no call | MC-MG14 §4 |
| MG6·C17(a) | start from an unfolded hit | `POST /api/phone/v1/sessions/start {from: {kind: "supplier", supplier_id: "itm_3", folded: null, sku: "PSMT-03", title: "", item_type: "Chair", barcode: "PSMA-03"}, open_when_no_fields: true}` | a local item `PSMT-03`, barcode `PSMA-03`, type `Chair`, `manager` link `itm_3`; its session created; answer as `start` answers today (opened per its set fields) | card 5, MC-MG14 §3 |
| MG6·C17(b) | start from a folded Mac row | `folded: {kind: "item", item_id: <PSMT-01>}` | the same item id gains the link and barcode (C7(a)); its session started | MC-MG14 §3 |
| MG6·C17(c) | start from a folded shop row | `folded: {kind: "shop", external_id}` | adopted as `StartFrom::Shop` does, then linked | MC-MG14 §3 |
| MG6·C18(a) | refusals as today | the SKU taken on this Mac; taken in the shop | 409 `sku_collision` / `sku_in_shop` as `StartFrom::New`; nothing created, no link | 05B |
| MG6·C18(b) | one pick for both sides | the same input through `item_pick_supplier` and through the phone | identical item rows and links (field by field) | MC-MG14 §3 |
| MG6·C19(a) | waking | the Manager search answers 503; wake `STARTING` | the route answers `{state: "waking", phase}` without waiting; one wake flow; after `READY` a new ask returns hits | MC-MG15 |
| MG6·C19(b) | a phone search keeps waiting only while asked | waking; the phone asks at t=0 and stops | the search leaves the flow 10 s after the last ask (no other joiner → the flow stops) | MC-MG15 §2, master plan §11 |
| MG6·C19(c) | the phone's start counts as photographer action | C17(a) with tracking on | the session's open sends one `set` with `takeOver: true` (MG3's rule for phone opens) | MC-MG11, 10J |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg6_phone::` · `cargo test -p psm-integrations --lib phone`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Manager: the supplier search (kept answer, images as data URLs), the fold, the
  pick, the correction.
- `docs/guide/03_rules_and_principles.md` §Hard constraints: a supplier's preview never reaches the disk or the webview
  as a URL; only the item reference crosses from the supplier into the tracker.
- `docs/guide/04_change_impact.md`: row **The item supplier ↔** New session search (MG8), `item_links` (`manager`),
  `items.barcode`; what breaks: duplicate items, a cached preview; tests `manager::mg6_*`.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- manager::` · `cargo test -p psm-core --lib work`.
The implementer's full-suite stamp stands. Also check by reading: no DTO field holds a URL from the supplier; nothing in
`supplier.rs` writes a file; the pick's link and barcode are written in one transaction.

## Manual try-out (the narrative is built from this)
Nothing new is on screen: the window does not ask for Manager's items until MG8 adds the "In Manager" group and the
correction dialog. With the local Manager up and the dev app configured as in MG2, the owner checks that nothing
changed: New session still finds this Mac's items and the shop's as before, and time tracking (MG3–MG5) works as
before.

## Review log

### 2026-12-12 — implement r1 (codex)
**Built:** U1 the supplier search (`services/work/supplier.rs`: 3…128 characters, `user` header, the answer kept for
its query, a sleeping Manager joins the one wake flow as `Joiner::Search`, `work_search_ready` after `READY`,
`items_search_supplier[_stop]`); U2 the fold (`mechanisms::work::fold`, `items_supplier_fold`), the pick
(`session_actions::pick_supplier`, `item_pick_supplier`; link + barcode in one transaction via
`Store::link_supplier_item`), preview/swatch as `data:` URLs from memory (`items_supplier_image`), the type proposed;
U3 the correction (`services/work/correction.rs`, `work_item`, `work_correct`, `work_correction_get/_stop`); U4 the
phone's `GET /api/phone/v1/items/search/manager`, its `/image` route and `StartFrom::Supplier` in `start`.
Checkpoints 1837e9f4 (U1), 02932a22 (U2), 7058cdfd (U3), c202023b (U4). Closing gate green.
**Assumptions:** the core answer is `SupplierSearch::{Hits{hits, truncated}, Waking{phase}, Unavailable, Off}` with
URL-free hit views (`has_preview`, `has_swatch`, `proposed_type`) instead of `Hits{page, proposed_types}`; base64 is a
small encoder in `mechanisms::work` (no new dependency); the shop's types are read once per kept answer; the fold
treats empty strings as unset; a failed preview fetch answers `null`; a search 401 turns tracking Off (KeyRefused) as
any 401 does; a correction during 5xx retries reads `idle`; a correction still asleep after its re-sends follows the
retry schedule; a heartbeat after `READY` keeps its own rhythm (C3(b)); C10(b)/C16(a) check the data folder for new
files and the temp folder only for the preview's bytes (tests run in parallel); the phone fold uses the same query's
Mac items without a session (`search_items`) and shop products (`search_shop`, a shop error folds nothing); the
phone's wire answers both 05B refusals with code `sku_collision` today (message names `sku_in_shop`), so C18(a)
checks "as `StartFrom::New`" byte for byte; the phone's `phase` is snake_case like the window's DTO.
**Deviations:** `services/work/tracker.rs` edited (Inner gains `search`, `corrections`; `answer_off` `pub(super)`;
`tick` runs the search and correction turns) though not listed; `services/items.rs` not edited (the link goes through
the `Store` port and `WorkService::link_pick`); `keys.ts`/`reads.ts` left to MG8 (no screen reads `workItem` yet);
`mg6_pick.rs` helpers made `pub(crate)` for `mg6_phone.rs`; the plan's header counts 3 units, Unit 4 was built too.

### 2026-12-12 — review r1 (opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `1837e9f4` (U1), `02932a22` (U2), `7058cdfd` (U3), `c202023b` (U4) and close
`ac3cf369` in `git log`; worktree clean; code tree = `c202023b`.
**Perimeter.** `git diff --stat 1837e9f4^ c202023b` = the handoff's declared files exactly (production 17, tests 5, guide
3). Close commit = plan, handoff, guide. Plan-listed adapter files untouched (MG1 already had search and preview), and
the `tracker.rs` edit is a disclosed deviation.
**Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- manager::` 166 passed ·
`cargo test -p psm-core --lib work` 16 passed. The implementer's stamp (build, `cargo test --workspace`, clippy, fmt,
typecheck, `npm test` 303/2173) stands, and nothing contradicts it.
**Verified correct.**
- Search (`supplier.rs` `search_held`): no key gives `Off` before any call. `search_text` (trimmed, 3…128 chars) gates
  the call. The adapter sends `GET …/session-manager/items/search?q=` with `user` and the key. One kept answer per
  query, so a re-ask makes no call. Asleep joins `Joiner::Search(query)` only when it is still the kept query, and is
  barred after `FAILED`. `READY` sets `resend` and `search_turn` re-sends (3 more, 3 s apart), keeps the page and emits
  one `work_search_ready`. A flow that ends without `READY` makes the search unavailable and tells it. Stop or a new
  query drops the memory and its images, and the flow ends `nobody`. A 401 latches Off(KeyRefused). Shop/Mac searches
  never touch the work lock (C4(c) with a 2 s blocking transport).
- No supplier URL leaves the backend: `SupplierHitView`/`SupplierHitDto` and the phone JSON carry `has_preview`/
  `has_swatch` only. Images go through `ItemSupplier::preview` (https only, no headers, so no key and no
  `X-Beyo-Activity`), become `data_url` (magic-byte type, own base64), and are held only in `SearchMemory.images`.
  There are no fs calls in `supplier.rs` or `correction.rs`.
- Fold (MC-MG14 §2): byte-for-byte equality on SKU or barcode, no contradiction on either pair, Mac before shop, a row
  taken by two hits folds neither, left hits in Manager's order. Empty strings count as unset. The command only maps
  row keys.
- Pick (MC-MG14 §3): Mac row → `store.item`; shop row → `adopt`; none → `create_item` (05B refusals, title falls back to
  SKU). Then `link_supplier_item`: one SQLite transaction, link inserted only when none, a different link kept (and
  `work.link_kept` logged), barcode set only when empty after trim. C7(a)'s trigger-injected abort proves the
  rollback. Phone `StartFrom::Supplier` calls the same `pick_supplier` (C18(b) compares rows and links field by field).
- Correction (`correction.rs`): offered only with key + photographer + reason + switch on + a stored `work_ref`. One
  `MarkRequest` built and kept per session, sent `user`. `marked`/`already_marked` → done and the returned ref is
  stored. `NO_RECORDED_TIME`/`NO_PHOTOGRAPHY_TASK` → no_time. 5xx → retried on `set_retry_delay_s` (+1, +2 …) until
  stop. Asleep → `Joiner::Correction`, re-sent after `READY`, one `work_changed`. Other answers → failed, logged, no
  retry.
- Every row's test reads the outcome at its boundary (the fake's call log with query/header/key/body, the service or
  command answer, stored rows, emitted events, `work.*` log lines) with exact values. Each would fail on a wrong
  outcome. No test is coupled to internals.
- H1–H8: no Manager word or wire code in core (`WORK_SUPPLIER_LINK` lives in infra; `mg1_c4c` green). Commands and phone
  routes are thin over `WorkService`/`session_actions` (H8). Only local rows are written by a pick (H1). Photography is
  unaffected without a key (H6). Guide §Manager, rules and change-impact rows are updated.
**Assumptions** (handoff): none contradicts 09D. The C3(b) heartbeat-not-re-sent reading follows MC-MG15 §2 over the
row's wording. The phone's single `sku_collision` code is today's `start` behaviour. All are in the owner narrative.
**Notes** (6, `backlog_manager/MG6_manager_search.md`): one kept search shared by the Mac dialog and the phone; a
sticky "unavailable" per text; phone hits lack picture flags (MG8·U3); master plan §11 refusal-code wording; unfolded
pick in two steps (recoverable); plan lesson (unit count, file lists, C3(b) vs MC-MG15 §2).
**Probe declaration.** No file edited outside the review's own records; no database or settings touched.
