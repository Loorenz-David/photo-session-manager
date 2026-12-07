---
plan: CR24_phone_start_session
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-06
actor: opus
---
# CR24 — Phone start session — review r1: APPROVED_WITH_NOTES

First review of the milestone (two units, 11 criteria, 27 rows). There is no blocking finding (B1–B4). Five notes went
to the backlog: three about production code and two plan lessons. The tracker line now reads `APPROVED`. The Review log
entry and the owner narrative are written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker `IMPLEMENTED` (2026-12-06). Checkpoints `b4e3cadf` (U1), `89d252e5` (U2) and the closing `371228e0` are in
  `git log`. The intention header reads `RATIFIED`.
- Tree at review: `fb7e3653` (the runner's review prompt on top of `371228e0`). `git status --porcelain` was empty.

## Verified correct
**Perimeter.** `git diff --stat b4e3cadf^ 89d252e5` gives 28 paths, exactly the handoff's declared list:
- the plan's Files;
- the disclosed extras: `crates/testkit/src/fake_commerce.rs` (exact barcode match, as SH5's adapter), `cr23_session_actions.rs` (the features list, the §3 perimeter rule (b)), and `phone/predict.ts` / `state.ts` (needed by the declared phone changes);
- guide 02, 04 and 05.

`371228e0` holds only the plan file and the implementer handoff. Nothing under `apps/desktop/src/features/sessions/`
changed. Nothing under `apps/desktop/src/phone/__tests__/` changed except the two new CR24 files. `bindings.ts` is
unchanged.

**Checks (Review mode, one run each, one cargo command at a time).**

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr24_phone_start:: cr23_session_actions:: lv2_phone_http::` | 65 passed, 0 failed (19 s) |
| `cd apps/desktop && npx vitest run src/phone src/features/sessions` | 537 passed |

The implementer's closing stamp was taken on `89d252e5`, and no production file has changed since. It therefore stands
for the full workspace suite (3,315), clippy, fmt, sidecar stub 5/5, typecheck and `npm test` (1,655). That includes
C7(a)'s `p18_item_search::`, `cr17_shop_values::` and `h2_pages_and_search::`.

**By reading: U1 (SX8–SX10).**
- **SX8.** All nine Mac commands call `session_actions`: `items_search`, `items_search_shop`, `items_next_sku`,
  `item_types_list`, `item_adopt`, `item_refresh`, `item_create`, `session_create` and `template_rule_keys`. Their answers
  are unchanged:
  - `hit_dto` builds `ItemDto {picture_path, session_id, ..item.into()}` exactly as the removed `search_local` did. For
    the shop it did the same, with `session_id` `None`, which equals `From<Item>`'s default.
  - `rule_keys` constructs the same `TemplateRulesService` that `rules_run` did (store, clock, `ImageOpsImpl`, templates
    root, `integration(h)` ≡ `attributes::integration`).
- **The phone's `/items/search`** drops hits with a session.
- **`/items/new`** maps any `item_types` error to `types: [], types_failed: true`.
- **SX9 `start`.**
  - Shop: `item_pick::adopt`, which reads the shop before returning.
  - Item: `store.item` (`not_found`) and the session's remote state (`remote_item`). A linked item whose type has rule
    keys has `refresh` awaited. Otherwise the refresh runs on the `psm-start-shop-read` thread after the answer.
  - New: the title is trimmed, or the SKU when empty; there is no barcode. `create_local`'s `SkuCollision` / `SkuInShop`
    becomes 409 `sku_collision` (`wire::error_code`), and nothing is created.
  - `create_session` reuses an existing session.
  - The open happens iff there is no set field and `open_when_no_fields`. It goes through CR23's `switch_to`, and
    `tell_the_mac` sends one `PhoneOpenedSession`, for the phone only.
  - There is one `session_start` line, because `logged` wraps the whole action.
- **SX10.**
  - `fields`: the type's rule keys, in order, that `form_get` has.
  - `kind_of` folds `kindOf`'s mapping.
  - `set_in_use` = `session_view_at(…).rule_name`, which is `None` for the Original.
  - `set_field` refuses a key that is not a field with `invalid_value` before any write. A value goes through
    `AttributesService::set_value(…, Human)`, as `attribute_values_set` does. `null` goes through `clear`, as the Mac's
    step does. The field is read again after the write. The session must exist; the action is not guarded by the active
    session.
- **Routes.** The GETs go through `api` (paired). Start and field go through `action_by`: the pairing's request memory
  and turn, with `rev` and `session` beside the answer. `FEATURES` gains `start_session` at its end. `content_type`
  serves `wasm` as `application/wasm`; C5(b) also sees the immutable cache rule.

**By reading: U2 (PS9–PS11).**
- **The one lane.** `start` and `field` are `SessionAction`s, posted on the one lane in order.
- **The target.** `targetOf` gives `STARTING` before the answer, then the session (`opened: true`) or none
  (`opened: false`).
- **The step.** `pending-started` records the answer, and the step is set on `opened: false`. A field's answer replaces
  the field and the set-in-use line. Start shooting = `open` after the field actions, and first sends a box that was
  typed into but not left.
- **The search.** The Sessions and items searches run at 75 ms and the shop at 300 ms. All three use one
  `AbortController` per text, and a stale answer is dropped. The groups come in order: Sessions, Start a new session
  (items then shop), New item. "New item" reads `/items/new` once per mount, at the first text.
- **The decoder.** `barcode.ts` imports `zxing-wasm/reader` and the `?url` wasm dynamically, at the first scan only
  (`SessionsScreen` imports `barcode.ts`, which has no static zxing import). It sets `locateFile` to the bundled URL.
  I checked this against the installed 3.1.8 `dist/es/share.js`:
  - `prepareZXingModule({overrides})` without `fireImmediately` stores the overrides.
  - `readBarcodes` then calls the module with `fireImmediately: true` and instantiates with the stored overrides.
  - So the jsDelivr default `locateFile` is never used.
  - The format names match the installed `ReaderOptions` (typecheck green).

**Rows.** All 27 rows C1(a)–C11(b) have a test at the row's boundary that fails on a wrong outcome:
- Exact JSON bodies: C1, C2(a), C4, C5(a).
- Store, history-step and event observations: C2, C3.
- An exact log line with an integer `ms`: C6.
- Request counts at 74/75 ms and 299/300 ms, group order and the "in the shop" mark: C8.
- The skeleton, a disabled shutter and the exact start body with its id: C9(a).
- The POST order start → field → open, and the set-in-use line before and after: C9(c).
- The new-item body and the notice: C10.
- The mocked `loadDecoder` not called before the scan and called once with the file, the box, and the searches after
  75 ms: C11.

No test is implementation-coupled under flow.md §4's over-engineering test.

**Assumptions (flow.md §6).** None of the 11 contradicts LV-D26 or §5 SX / PS / SH1. Assumption 1 (the set fields = the
rule keys the form has) is the Mac's properties step's own pick and the only way to build a `FieldView`. Assumption 6
(‹ inert while starting) is a reading of PS6 for a target that is not a session yet. It is noted (N3) and stated in the
narrative. The others are delegated choices or the smallest options, and all of them appear in the narrative in plain
words.

**Hard constraints.**
- **H1:** the start only reads the shop (adopt, values, SKU check).
- **H2, H3 and H5:** untouched. The barcode read is LV-D26 (5)'s ratified decision and processes no photo of the
  workflow.
- **H4:** start and field are idempotent by request id (C2(c), C3(b)).
- **H6:** without a shop, New item takes a typed type, and C4(b) covers it.
- **H7:** no platform name in core. N1 notes a literal in the integrations crate.
- **H8:** the logic lives in the Tauri-free `session_actions`; the commands and routes are thin.
- **Secrets and live services:** no secret, and no live service in the suite.

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog_corrections/CR24_phone_start_session.md`:
- **N1** (production, destination: second commerce adapter / next `start` change): `start` checks the shop link with
  the literal `item_link(item_id, "shopify")` instead of the configured integration's kind.
- **N2** (production, next phone phase): `GET /items/search` runs `search_items`, which queues cover downloads
  (`CoverSource::Search`) for hits with a session, and the route then drops those hits.
- **N3** (production, next phone phase): ‹ is inert while a start is unanswered. On a slow shop read this lasts seconds
  and there is no way back.
- **N4** (plan): the §4.22 registry says `rule_keys(h, session_id)`; the code has `rule_keys(h, item_type)`.
- **N5** (plan): C1(c)'s fixture relied on the fake shop matching a barcode, and `fake_commerce.rs` was not in Files.

## Lessons for the plans
- A row whose fixture depends on a fake's search semantics names the fake's file in Files or states that the fake was
  checked (N5).
- Registry signatures for "moved unchanged" bodies quote the moved command's own arguments (N4).

## Write perimeter (this session)
- `docs/implementation/plans/CR24_phone_start_session.md` (the Tracker line; a Review log entry appended)
- `docs/implementation/backlog_corrections/CR24_phone_start_session.md` (new)
- `docs/implementation/narratives/CR24_phone_start_session.md` (new)
- this handoff (new)

No production or test file was edited. There were no probes, and no store or tool state was changed. No archgraph is
in use. Nothing was committed (the runner commits).
