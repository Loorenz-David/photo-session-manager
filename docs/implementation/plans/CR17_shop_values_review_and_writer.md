---
phase: CR17_shop_values_review_and_writer
title: The shop's values, the instant review page and the publisher's rules — a picked shop product brings all its values before the session step (a failed read never holds the session); an open AI proposal no longer keeps a shop value out (it becomes the proposal's "before", and set conditions see it); research reads the shop's values again before a run; the search box finds a barcode; the AI review buttons answer at the tap and the work runs in order behind; the writer's report check knows near words and British spellings, sends a missing condition back to the writer once and then notes it, asks one question per thing, and follows the company's four rules; the template card's zoomed crop moves with the arrow keys
difficulty: high
projection: no
depends_on: [CR16_framing_on_the_quick_picture]
blocked_on: none
---
# CR17 — The shop's values, the instant review page and the publisher's rules (changelog D28; book 09 amendment, 08A §7 amendment, 08C §6 and §7 amendments, 10G §13)

**Tracker:** NOT_STARTED

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **a picked product brings its values** (book 09 amendment, 08A §7 (b); §5 **SH1–SH4**, PR2 v9): the pick reads every
shop value before the session step; the precedence of a shop value over a stored row, stated once; set conditions see the
shop's value under an open proposal; research re-reads before a run.
(U2) **barcode** (book 09 amendment; §5 **SH5**): the Mac's items and the shop are searched by barcode in the same box.
(U3) **the review page answers at the tap** (08A §7 (a); §5 **IR1–IR4**).
(U4) **the publisher's rules** (08C §6, §7 amendments; §5 **WR1–WR5**).
(U5) **arrow keys on a template card** (10G §13; §5 **TK1**).
**Not here:** writing to Shopify at pick (nothing is written); a shop field for the upholstery material (08C §7 (4): later,
by the owner); a pending layer shared with the phone (IR is local to the form); learning from answers (08C non-goal).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 5 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR17·C<n>(<row>)`. Tests are named after their row (`cr17_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read the book entries first (09 amendment 2026-12-01, 08A §7 amendment, 08C §6 and §7 amendments,
  10G §13), then `master_plan_corrections.md` §5 **SH, IR, WR, TK**, PR2 (v9), §4.18, §6 (v9), §8 (v9); then the smallest
  option with the existing components. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR17_shop_values_review_and_writer.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The shop's values at pick, their precedence, set conditions, research re-read (SH1–SH4, PR2 v9) | 4 | 16 | yes (Rust core, integrations, research, desktop commands; testkit; guide) |
| U2 | Barcode in the same search box (SH5) | 3 | 5 | yes (Rust core, Shopify adapter; fixture; TypeScript Mac; guide) |
| U3 | The review page answers at the tap (IR1–IR4) | 3 | 7 | yes (TypeScript Mac; guide) |
| U4 | The publisher's rules: near words, back to the writer then a note, one question per thing, the four rules, unchanged defaults follow (WR1–WR5) | 5 | 13 | no app file (crate `psm-research` only; guide) |
| U5 | Arrow keys on a template card (TK1) | 1 | 5 | yes (TypeScript Mac; guide) |
| **Total** | | **16** | **46** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v9 delta), **§4.18, §5 SH, IR, WR, TK**, PR (v6, v7, v9), ZD, FP5; §6 (v9), §8 (v9), §9.
- Book `09_integrations.md` (Shopify adapter, the 2026-12-01 amendment), `08A` §7 (amendment), `08C` §6 (amendment, HW3),
  §7 (amendment), `10G` §13; changelog D28.
- `master_plan_research.md` (MC-A1's write table), `master_plan_writer.md` §5 WC5–WC6.
- Guide: `02_architecture.md` §Attributes and the form, §Research, §Writer, §Settings → Shooting templates.

## What planning found (verified in code)
- **A pick keeps four values.** `ItemsService::adopt` (`crates/core/src/services/items.rs:191–224`) stores SKU, barcode,
  type and title from `item_get`; `refresh` (`:294–312`) only the type. The shop's other values are read only by the form
  (`FormDialog.tsx:203–223` → `readShopValues` → command `form_read_integration`, `commands/attributes.rs:531–560` →
  `AttributesService::read_integration_values`, `attributes.rs:1340–1370`). `NewSessionDialog.tsx` `openAction`
  (`:183–196`) adopts or refreshes, creates the session, then `proceed` (`:170–181`) reads `getForm` and shows the step:
  the fields are empty, and CR8's set choice (`template_rules::settle` → `property_rules::properties`) sees no value.
- **An AI row keeps the shop out.** `apply_remote` (`attributes.rs:1372–1453`) skips every row that is not live or whose
  provenance is `Human` **or `Ai`** (`:1415–1419`), so a field with an open (`Suggested`) proposal never gets the shop's
  value, not even as the proposal's "before" (`ai_prior`). `property_rules::properties` (`property_rules.rs:20–48`) also
  ignores `Suggested` rows (CR8 PR2), so a set condition on that field sees nothing.
- **Research takes its "before" from local rows.** MC-A1's write (`crates/research/src/writes.rs:220–260`,
  `rules/write_table.rs:36–90`): `ai_prior` is the stored row (an `Integration` row included); the run's start
  (`crates/research/src/runs.rs:504–560`) holds the shop through `self.shop` (`CommerceShopFacts`, `shop.rs:17–58`, built
  from the app's `CommerceAdapter`, `crates/integrations/src/lib.rs:2039`; the engine harness builds it from the testkit's
  `FakeCommerce`, `tests/engine/harness.rs:107–110`) but reads only facts (`public_listing`).
- **Search.** Local: `search_local` matches SKU or title (`items.rs:43–62`). Shop: `item_find` = exact SKU
  (`item_search`, `VariantSearch` with `sku:"…"`, filtered byte for byte after NFC, `shopify/adapter.rs:822–825`,
  `:951–990`) ∪ title (`TitleSearch`, `:991–1034`). The 2026-10 schema's variant has `barcodes { nodes { value } }`
  (evidence `shopify_admin.md:9–12`), already read by both queries (`graphql.rs:11–12`). **The `barcode:` filter of
  `productVariants`' query is not in the pinned evidence** (SV-6 captured only `sku:`); planning had no network. SH5
  therefore sends it as its own request whose failure only loses barcode hits, and the try-out confirms it.
- **The review page waits.** Every review button runs through `FormDialog`'s `act` (`FormDialog.tsx:322–334`): one queue,
  each action awaited, then `state.reload()` (the whole form) before the next; `ActionButton` stays busy until then
  (`components/ui/action-button.tsx:11–15`). The list is the form's `Suggested` AI rows (`FormDialog.tsx:263–265`).
- **The writer's check.** `damage_terms` (`crates/research/src/writer/postcheck.rs:433–473`) takes the field label's words
  (≥ 4 letters, plural stripped), English only, plus a 17-word Swedish table (`:176–194`); the owner's `damage_terms`
  setting wins when set (empty by default). Any post-check hit, `Damage` included, already sends its texts back once
  (`run.rs:832–895`); a hit left after that becomes a `missing_in_text` candidate (`run.rs:1154–1160`), whose default mode
  is `ask` (`config.rs:98–106`, the settings default `:500–504`). The filter (`safeguard.rs:179–260`) drops a candidate
  only by its exact identity once answered. The writer's settings slot is read by `WriterSettings::from_slot`
  (`config.rs:300–318`); a saved slot holds the whole `safeguard` object, so an owner who saved any writer setting holds
  a copy of `missing_in_text: "ask"`. The instruction is `text: None` for the shipped default (`config.rs:38–44`); the
  shipped English text asks about "an upholstery whose type is not given" (`defaults.rs:68–72`). `INSTRUCTIONS_VERSION`
  (`crates/research/src/config.rs:23`) versions research's stage instructions (EK1A reuse), not the writer's: no writer
  instruction version exists, so none is bumped.
- **The template card's crop** moves by drag only (`settings/PresetPreview.tsx:41–95`, CR7 FP5, position = whole % of
  the room the zoom leaves); the zoom slider saves after `ZOOM_SAVE_MS` 300 (`TemplatesSection.tsx:37`, `:54–74`, CR10 ZD:
  a crop drag's save carries the zoom draft and cancels the slider's pending save, `:184`). The session editor's arrows
  move the frame one screen pixel (Shift 10) in the arrow's direction (`compose/useComposeKeys.ts:25–27`, `:74–78`).
- **Fixtures by type.** Suite: `FakeCommerce` (`add_product`, its per-product metafield values used by `product_values`,
  `fail_before_effect(op)`); `p12_shopify_adapter.rs`'s fixture replay of `fixtures/*.json`; CR8's rule fixtures
  (`cr8_*.rs`, a rule "Extensions is 2"). Research engine: `tests/engine/harness.rs` (the app, the fake model, the fake
  commerce), writer tests `w2_writer_run.rs`, `w2_safeguard.rs`. Mac Vitest: the form's `__tests__/` mocks
  (`a11_ai_review_tab.test.tsx`), the dialog's tests under `features/sessions/__tests__/`, `t1_templates_editor.test.tsx`
  and `cr7_frame_position.test.tsx` (stubbed `getBoundingClientRect`, fake timers).

## Shared for all units
- **Suite:** `crates/testkit/tests/suite/cr17_shop_values.rs` (U1, U2) with one `mod` line. `EXT` = the shop field of
  CR8's tests ("Extensions", a number field of the Tables type); a product `P` (SKU "T-100", barcode "7350000000017",
  type "Tables") whose `EXT` value is 2.
- **Research engine:** `crates/research/tests/engine/cr17_shop_read.rs` (U1 C4) and `cr17_writer_rules.rs` (U4), each
  with its `mod` line in `main.rs`.
- **Core mechanisms (unit tests allowed):** `writer::safeguard::filter` (WR4) and `writer::postcheck::damage_terms`
  (WR1), each through its module's tests as W2 did.

## Unit 1 — The shop's values at pick and their precedence (09 amendment; 08A §7 (b); SH1–SH4, PR2 v9)

**Unit id:** `CR17·U1` · **Rows:** CR17·C1–C4 · **Changes app files:** yes

### Goal
Picking a shop product (new or already linked) reads all its values before the session step; a failed read never holds
the session; `apply_remote` follows SH2's table (an open proposal keeps the person's review and takes the shop value as
its "before"); set conditions read a proposal's "before"; research re-reads the item's shop values once before a run.

### Read first
- `crates/core/src/services/{items.rs, attributes.rs (read_integration_values, apply_remote), property_rules.rs,
  template_rules.rs (settle)}`; `crates/core/src/domain/attribute.rs` (`Value`, `AiPrior`, `AiStatus`).
- `crates/research/src/{runs.rs (start), shop.rs, writes.rs, rules/write_table.rs}`.
- `apps/desktop/src-tauri/src/commands/{items.rs (item_adopt, item_refresh), attributes.rs (form_read_integration)}`.
- Tests `p67_*` (the form's shop read), `cr8_*` (rules), research `harness.rs`.

### Files
- **New:** `crates/integrations/src/item_pick.rs` (`adopt`, `refresh`, SH1; as `session_switch.rs`) + `mod`;
  `crates/testkit/tests/suite/cr17_shop_values.rs` (C1–C3, C5) and its `mod` line;
  `crates/research/tests/engine/cr17_shop_read.rs` (C4) and its `mod` line.
- **Edited:** `items.rs` (`refresh` through the shop read), `attributes.rs` (`apply_remote` per SH2), `property_rules.rs`
  (PR2 v9), `crates/research/src/{runs.rs, shop.rs}` (SH4; the adapter reachable from `CommerceShopFacts`),
  `commands/items.rs` (`item_adopt`, `item_refresh` call `item_pick`).
- **Earlier tests expected to change in behaviour:** a `p67` test asserting that an `Ai` row's `ai_prior` is untouched by
  a shop read, or a `cr8` test asserting that a `Suggested` row holds no property, changes with SH2 / PR2 v9 as its clause
  (planning found `p67_*`'s Human and cleared rows only; list any found as declared deviations).

Guide: `02_architecture.md` §Attributes and the form (the shop read at pick; SH2's table), §Research (the re-read);
`03_rules_and_principles.md` (the value precedence: a person's value and a review decision win; a shop value fills
everything else and is an open proposal's "before"); `04_change_impact.md` (`apply_remote`'s precedence ↔ research's
priors (MC-A1) and set conditions (PR2)); `05_working.md` (`item.shop_read`, `research.shop_read`).

### Ordered tasks
1. **SH2** `apply_remote`'s table; **PR2 v9** the proposal's "before" as the property.
2. **SH1** `item_pick::{adopt, refresh}`; the commands; `item.shop_read`.
3. **SH4** the re-read at a run's start; `research.shop_read`.
4. Tests; guide.

### Criteria (4 criteria, 16 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR17·C1(a) | the pick (suite `cr17_shop_values.rs`) | `P` in the fake shop; `item_pick::adopt(handles, P.id)` | the item's `EXT` value is 2 (`provenance` integration); one line `item.shop_read item=T-100 outcome=read` | SH1, 09 amendment ("all its shop values are read into the item before the session-creation step shows") |
| CR17·C1(b) | a failed read | `fail_before_effect("product_values")`; `adopt` | the item exists and is linked; `EXT` has no value; one line `item.shop_read item=T-100 outcome=failed …`; `adopt` returns `Ok` | SH1 ("a read that fails does not hold up the session") |
| CR17·C1(c) | an item already linked | `P` adopted with `EXT` empty in the shop; the shop's `EXT` set to 3; `item_pick::refresh(handles, item)` | `EXT` = 3 | SH1 ("newly linked or already linked") |
| CR17·C1(d) | the set chosen | Tables' template with a set "Extensions is 2" (CR8 fixture); `adopt`; a session created for the item; `template_placement::session_view(…)` | `rule_name` is that set's name | SH1, 09 amendment ("a set's conditions … then see the shop's values"), RU1 |
| CR17·C2(a) | SH2: no row | no stored `EXT` row; shop 2 | an `Integration` row "2" | SH2 row 1 |
| CR17·C2(b) | SH2: a default | a `Default` row "1"; shop 2 | the row is `Integration` "2" | SH2 row 2 |
| CR17·C2(c) | SH2: an earlier read | an `Integration` row "1"; shop 2 | `Integration` "2" | SH2 row 3 |
| CR17·C2(d) | SH2: the person's value | a `Human` row "4"; shop 2 | unchanged `Human` "4" | SH2 row 4, 08 ("a human edit makes the field human-owned") |
| CR17·C2(e) | SH2: cleared | a cleared `Ai` row; shop 2 | unchanged | SH2 row 5 |
| CR17·C2(f) | SH2: accepted | an `Ai` `Accepted` row "4"; shop 2 | unchanged | SH2 row 6, HW3 (a review decision is final) |
| CR17·C2(g) | SH2: an open proposal over a shop value | an `Ai` `Suggested` row "4" whose `ai_prior` is `Integration` "1"; shop 2 | the row stays `Ai` `Suggested` "4"; its `ai_prior` = `{value: "2", valid: true, provenance: integration}` | SH2 row 7, 09 ("no longer stays out because an AI proposal exists"), 08A §7 (b) ("becomes that proposal's 'before'") |
| CR17·C2(h) | SH2: an open proposal over the person's value | an `Ai` `Suggested` row "4" whose `ai_prior` is `Human` "5"; shop 2 | unchanged (prior `Human` "5") | SH2 row 8 |
| CR17·C3(a) | set conditions see the "before" | C2(g)'s rows (prior "2"); the set "Extensions is 2"; `session_view` | `rule_name` is that set's name; with the proposal accepted ("4") the set no longer applies | PR2 v9 |
| CR17·C4(a) | research re-reads (engine `cr17_shop_read.rs`) | `P` adopted (`EXT` 2 stored); the shop's `EXT` set to 3; a research run queued and started | the run's form snapshot holds `EXT` = 3; one line `research.shop_read run=<id> outcome=read` | SH4, 08A §7 (b) ("the value research sees") |
| CR17·C4(b) | a failed re-read | the same with `fail_before_effect("product_values")` | the run starts with `EXT` = 2; `research.shop_read run=<id> outcome=failed` | SH4 (best effort) |
| CR17·C4(c) | the proposal's "before" | C4(a); the fake model proposes `EXT` = 4 | the field is `Ai` `Suggested` "4" with `ai_prior.value` "3" | SH4, MC-A1 |

### Delegated choices
- Whether `refresh` keeps `item_get` (two requests) or reads the type from `product_values` only (one request; the type
  rule of `read_integration_values` is the same).

### Notes
- SH1 changes no command signature: `item_adopt` / `item_refresh` still answer the item; the dialog's `proceed` reads
  the form after them, so the step shows the shop's values with no UI change.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr17_shop_values:: p67_form_values_defaults_and_batch_step:: cr8_rules_in_session::`
- `cargo test -p psm-research --test engine cr17_shop_read::`
- `cargo clippy -p psm-core -p psm-integrations -p psm-research -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 2 — Barcode in the same search box (09 amendment; SH5)

**Unit id:** `CR17·U2` · **Rows:** CR17·C5–C7 · **Changes app files:** yes

### Goal
The New session search box finds an item by its barcode among the Mac's items and in the shop; a hit found by barcode
says so.

### Read first
- `crates/core/src/services/items.rs` (`search_local`, `search_shop`), `crates/integrations/src/commerce/shopify/{adapter.rs
  (item_search, item_find, search_query), graphql.rs}`, `fixtures/sv6_search_immediate.json`.
- `apps/desktop/src/features/sessions/NewSessionDialog.tsx` (:215–245).
- Tests `p12_shopify_adapter.rs` (fixture replay), the dialog's tests.

### Files
- **New:** `crates/integrations/src/commerce/shopify/fixtures/cr17_search_barcode.json` (synthetic, SV-6's captured shape);
  `apps/desktop/src/features/sessions/__tests__/cr17_barcode.test.tsx` (C7).
- **Edited:** `items.rs` (`search_local`), `adapter.rs` (`item_find` + the barcode request; a `barcode_query` beside
  `search_query`), `NewSessionDialog.tsx` (placeholder, label, the barcode note); `cr17_shop_values.rs` (C5),
  `p12_shopify_adapter.rs` (C6, its fixture list).
- **Earlier tests expected to change in behaviour:** dialog tests that find the box by its placeholder "Title or SKU" or
  its label (the text changes, §6 v9); construction-only.

Guide: `01_product.md` (search by barcode); `02_architecture.md` §Commerce (the barcode request, best effort).

### Ordered tasks
1. `search_local` by barcode; the adapter's barcode hits; the dialog's text and note. 2. Tests; guide.

### Criteria (3 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR17·C5(a) | local search (suite) | a local item with barcode "7350000000017"; `search_local("7350000000017")`, then `search_local("73500")` | the item in both; an item without that barcode in neither | SH5, 09 amendment ("among the Mac's items") |
| CR17·C6(a) | the shop (suite `p12_shopify_adapter.rs`, fixture replay) | `item_find("7350000000017")` answered by SV-6's empty SKU reply, then `cr17_search_barcode.json` (a variant with `barcodes.nodes[0].value` "7350000000017", SKU "T-100"), then an empty title reply | one hit: external id of the fixture's product, `sku` "T-100", `barcode` "7350000000017" | SH5 ("in the shop") |
| CR17·C6(b) | a barcode that only resembles | the barcode reply's variant has barcode "7350000000018" | no hit from it (exact after NFC, as MC-11's SKU rule) | SH5 |
| CR17·C6(c) | the barcode request fails | the barcode reply is a GraphQL error; the title reply has one product | `item_find` returns the title hit (`Ok`) | SH5 (best effort: SKU and title unaffected) |
| CR17·C7(a) | the dialog (Vitest `cr17_barcode.test.tsx`) | type "7350000000017"; the mocked shop search answers an item whose `barcode` is "7350000000017" | the box's placeholder is "Title, SKU or barcode"; the hit's line reads "T-100 · Tables · in the shop · barcode 7350000000017" | SH5, §6 v9 |

### Delegated choices
- The barcode request's order inside `item_find` (after the SKU request, before the title search, as C6(a)'s replay order
  assumes; if changed, the fixture order follows).

### Notes
- The fixture's `source` reads "synthetic: sv6_search_immediate's captured reply with the variant's barcode set to
  7350000000017"; the request's query text is ours and no row asserts it (flow §4). Whether Shopify honours `barcode:` is
  the try-out's step 3.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr17_shop_values:: p12_shopify_adapter::`
- `cd apps/desktop && npx vitest run src/features/sessions` · `npm run typecheck`

## Unit 3 — The review page answers at the tap (08A §7 (a); IR1–IR4)

**Unit id:** `CR17·U3` · **Rows:** CR17·C8–C10 · **Changes app files:** yes

### Goal
Every AI review button (Looks right / Use the suggestion, Keep previous, Dismiss, Use suggestion and Keep previous of a
conflict, Accept all, the AI popover's accept and clear in the steps) shows its result at once; the work runs in order
behind; the form is read again once the queue is empty; a refusal undoes only that decision, with its reason; moving on
never waits.

### Read first
- `apps/desktop/src/features/form/{FormDialog.tsx (act, reviewEntries, conflictActions), AiReviewTab.tsx, AiPopover.tsx,
  useFormState.ts}`, `components/ui/action-button.tsx`.
- `master_plan_corrections.md` §5 **IR**.
- Tests `features/form/__tests__/{a11_ai_review_tab.test.tsx, r6_conflicts_in_form.test.tsx, w3_writer_review.test.tsx}`.

### Files
- **New:** `apps/desktop/src/features/form/useReviewDecisions.ts` (IR1–IR3); `__tests__/cr17_instant_review.test.tsx`
  (C8–C10).
- **Edited:** `FormDialog.tsx` (the review handlers through the hook; the form shown = the stored form with the pending
  decisions applied), `AiReviewTab.tsx`, `AiPopover.tsx` (their handlers no longer awaited for busy state).
- **Earlier tests expected to change in behaviour:** tests that await a review button's busy state or assert a form read
  after each decision (IR2: one read after the queue), each with IR2 as its clause; planning found `a11` (Confirm, :142)
  asserting the re-read form after one decision: still true (one decision, one read).

Guide: `01_product.md` (the review page answers at the tap); `02_architecture.md` §Frontend structure (the form's
pending decisions).

### Ordered tasks
1. **IR1** the decisions and their predicted outcome; **IR2** the order and one read; **IR3** refusal; **IR4** moving on.
2. Tests; guide.

### Criteria (3 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR17·C8(a) | the review tab (Vitest `cr17_instant_review.test.tsx`) | three `Suggested` fields A, B, C; the mocked `acceptSuggestion` held (unresolved); press Looks right on A | at once: A is not in the list, the step tab's count reads 2, the button is not busy; `acceptSuggestion(item, A)` called once | IR1, 08A §7 (a) ("shows its result at once") |
| CR17·C8(b) | Keep previous | B with `ai_prior` "Oak"; press Keep previous (held) | at once B leaves the list and B's field (in its step) shows "Oak" | IR1 |
| CR17·C8(c) | Accept all | A (high), B (low confidence), C (medium); Accept all (held) | at once A and C leave the list; B stays | IR1, MC-A12 ("Accept all skips low") |
| CR17·C9(a) | in order, one read | Looks right on A, then Dismiss on C, both held; resolve A's | `clearAttribute(item, C)` is called only after A's call resolved; `getForm` is called once, after C's call resolved | IR2 ("the work finishes in the background, in order"; "nothing waits on a full reload") |
| CR17·C9(b) | a refusal | Looks right on A; its call rejects with "Field changed" | A is back in the list; the toast "Could not accept: Field changed"; one `getForm` | IR3 ("a refusal undoes it quietly with a short reason") |
| CR17·C10(a) | the last decision | only A waiting; Looks right (held) | at once the tab shows "Every AI suggestion on this item has been checked." and the "Next to review" button | IR4 |
| CR17·C10(b) | moving on | C10(a); press Next to review before the call resolves | the form closes and `onNext` is called at once; `acceptSuggestion(item, A)` still resolves its call (made once) | IR4 ("nothing waits") |

### Delegated choices
- The hook's shape and where the predicted form is computed (a `useMemo` over the stored form and the pending
  decisions); the rule is IR1's table.

### Notes
- C8(b)'s field check opens the field's step (A11's reveal) or reads the shown form state, whichever the existing tests use.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/form` · `npm run typecheck`

## Unit 4 — The publisher's rules (08C §6, §7 amendments; WR1–WR5)

**Unit id:** `CR17·U4` · **Rows:** CR17·C11–C15 · **Changes app files:** no (crate `psm-research`)

### Goal
The report check knows each damage field's usual words, near words and British spellings in both languages; a missing
condition goes back to the writer once and is then a note; a question about a field the owner already answered is not
asked; the shipped instruction holds the company's four rules and "one question per thing"; an owner who never changed
these settings gets the new defaults.

### Read first
- `crates/research/src/writer/{postcheck.rs (damage_terms, DAMAGE_SV, the condition_report check), run.rs (:820–900,
  :1140–1290), safeguard.rs (filter), config.rs (SafeguardModes, WriterSettings, from_slot), defaults.rs}`.
- Book 08C §6 and §7 amendments; `master_plan_writer.md` §5 WC5.7, WC6.
- Tests `crates/research/tests/engine/{w2_writer_run.rs, w2_safeguard.rs}`, `postcheck.rs`'s and `safeguard.rs`'s module
  tests.

### Files
- **New:** `crates/research/tests/engine/cr17_writer_rules.rs` (C12, C13(b)) and its `mod` line.
- **Edited:** `postcheck.rs` (WR1's table; its tests C11), `safeguard.rs` (`FilterInput.answered_keys`, rule 5a; its tests
  C13(a)), `run.rs` (reads the answered keys into the filter), `config.rs` (WR3: the default, `defaults_version`, the
  upgrade in `from_slot`; tests C14), `defaults.rs` (WR5: the texts, `INSTRUCTION_EN_V0` / `INSTRUCTION_SV_V0`; tests C15).
- **Earlier tests expected to change in behaviour:** tests asserting `SafeguardModes::default().missing_in_text == "ask"`
  or a `missing_in_text` candidate stored as a question by default (WR3 as their clause); tests pinning the English or
  Swedish instruction text (WR5). List each in the handoff.

Guide: `02_architecture.md` §Writer (the check's words; back to the writer then a note; one question per thing);
`04_change_impact.md` (the writer's instruction ↔ the post-check's words; a shipped default changed ↔ `defaults_version`);
`05_working.md` (`writer.post_check` lines for the regenerate on damage: attempt 1 with `damage`, attempt 2 without).

### Ordered tasks
1. **WR1** the word table; **WR2** (already: one rewrite; the mode default by WR3).
2. **WR4** answered keys.
3. **WR3** the default and the upgrade; **WR5** the texts and their upgrade.
4. Tests; guide.

### Criteria (5 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR17·C11(a) | the check (`postcheck.rs` module test, English) | `Condition.Dents/Chips` = "Minor"; report "… a small nick on the front leg." | no `Damage` hit | WR1, 08C §6 (2) |
| CR17·C11(b) | British spelling | `Condition.Stains/Discoloration` = "Minor"; report "… light discolouration on the top." | no `Damage` hit | WR1 |
| CR17·C11(c) | still missing | `Condition.Scratches` = "Minor"; report "Restored and ready to use." | one `Damage` hit for that key | WR1 (a real miss still hits) |
| CR17·C11(d) | Swedish | language Swedish; `Condition.Dents/Chips` = "Minor"; report "… ett litet hack i framkanten." | no `Damage` hit | WR1 ("in both languages") |
| CR17·C11(e) | the owner's terms win | `damage_terms` for that key = `["märke"]` (Swedish); report "… ett litet hack …" | a `Damage` hit (the owner's list replaces the table, as today) | WR1, WC5.7 |
| CR17·C12(a) | back to the writer, then a note (engine `cr17_writer_rules.rs`) | `Condition.Scratches` "Minor"; the fake model's first report lacks every scratch word, its rewrite too; default settings | the run made two write calls; one `writer_findings` row of type `missing_in_text`, mode `note`, kind `finding`; no row of mode `ask` | WR2, WR3, 08C §6 (1) ("only if it is still missing does it become a finding, and then a note") |
| CR17·C12(b) | fixed by the rewrite | the same, the rewrite says "a few light scratches" | two write calls; no `missing_in_text` row | WR2 |
| CR17·C13(a) | one question per thing (`safeguard.rs` module test) | an answered finding with keys `[Condition.Upholstery]`; candidates: a question with keys `[Condition.Upholstery, Damage details]`, a question with keys `[Era]` | only the `[Era]` question is kept | WR4, 08C §6 (3) |
| CR17·C13(b) | through a run (engine) | an answered question on `Condition.Upholstery` stored for the item; the fake model's answer asks again about `Condition.Upholstery` | no `open` question row on that key after the run | WR4 |
| CR17·C14(a) | the default (`config.rs` module test) | `SafeguardModes::default()`; `WriterSettings::default().defaults_version` | `missing_in_text` "note"; `defaults_version` = `WRITER_DEFAULTS_VERSION` (1) | WR3 |
| CR17·C14(b) | an unchanged stored copy follows | `from_slot` of a slot holding the old defaults (`safeguard.missing_in_text: "ask"`, no `defaults_version`) and `instructions.English.text` = `INSTRUCTION_EN_V0` | `missing_in_text` "note"; the English instruction `text` is `None`; `defaults_version` 1 | WR3, WR5 ("an owner who has not changed the instruction gets them") |
| CR17·C14(c) | an owner's choice kept | `from_slot` of a slot with `defaults_version: 1`, `missing_in_text: "ask"`, and an English text that differs from `INSTRUCTION_EN_V0` | `missing_in_text` "ask"; the text kept | WR3 |
| CR17·C15(a) | the shipped instruction (`defaults.rs` module test) | `instruction("English")`, `instruction("Swedish")` | each contains every sentence of §6 v9's "Writer rules" for its language, and neither contains "an upholstery whose type is not given" (or its Swedish counterpart in `INSTRUCTION_SV_V0`) | WR5, 08C §7 amendment |

### Delegated choices
- How `run.rs` reads the answered keys (the same statement as `resolved`, with `keys`).

### Notes
- WR2 needs no new code path (planning found every hit already triggers the one rewrite, `run.rs:834`); C12 proves it with
  the new default.
- The Swedish words of WR1 are §5 WR1's table; matching stays substring on the lowercased report (stems), as today.

### Unit test commands
- `cargo test -p psm-research --lib writer::` · `cargo test -p psm-research --test engine cr17_writer_rules:: w2_writer_run:: w2_safeguard::`
- `cargo clippy -p psm-research --all-targets -- -D warnings` · `cargo check --workspace`

## Unit 5 — Arrow keys on a template card (10G §13; TK1)

**Unit id:** `CR17·U5` · **Rows:** CR17·C16 · **Changes app files:** yes

### Goal
On a template card whose crop is zoomed, the arrow keys move the crop like the session's re-framing (one screen pixel,
Shift ten; in the arrow's direction; inside the room), on the card being edited; the moves are saved like a drag.

### Read first
- `apps/desktop/src/features/settings/{PresetPreview.tsx (useCropDrag), TemplatesSection.tsx (useZoomDraft, the card),
  TemplateExample.tsx}`; `features/compose/useComposeKeys.ts`.
- Tests `features/settings/__tests__/{cr7_frame_position.test.tsx, t1_templates_editor.test.tsx}`.

### Files
- **New:** `apps/desktop/src/features/settings/__tests__/cr17_template_keys.test.tsx` (C16).
- **Edited:** `PresetPreview.tsx` (the keys on the crop), `TemplatesSection.tsx` (the save path shared with the drag).
- **Earlier tests expected to change in behaviour:** none.

Guide: `01_product.md` (arrow keys on a template card).

### Criteria (1 criterion, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR17·C16(a) | the card (Vitest `cr17_template_keys.test.tsx`, fake timers, the box stubbed so the room is 60 px wide) | zoom 40, position {x: 50, y: 50}; focus the crop; → | the crop's shown position is {52, 50} at once (step = max(1, round(1 × 100 / 60)) = 2) | TK1, 10G §13 ("the same keys, the same steps") |
| CR17·C16(b) | Shift, and the save | → three times then Shift+↓ once (y room 60 px: +17); 300 ms pass | exactly one save, `onPresets` with `frame_position: {56, 67}` and `zoom: 40` | TK1 ("each move is saved like a drag"), ZD |
| CR17·C16(c) | the limit | position {100, 50}; → ; 300 ms | the shown position stays {100, 50}; no save | TK1 ("the same limits") |
| CR17·C16(d) | not zoomed | zoom 0; focus the card; → | no move, no save, the key's default not prevented | TK1, FP5 (zoom 0: nothing moves) |
| CR17·C16(e) | with the zoom slider | the slider moved to 50 (its save pending); → within 300 ms; 300 ms pass | exactly one save, with `zoom: 50` and the moved position | TK1, ZD ("a crop drag's save carries the zoom draft and cancels the slider's") |

### Delegated choices
- How the crop takes the keys (focusable crop element, focus on press or click) as long as only the card being edited
  reacts.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: search by barcode; the review page answers at the tap; arrow keys on a template card; Book pending rows
  (09 amendment: the barcode filter confirmed by the try-out; 08C §6 (1): an owner who sets Missing in text to Ask later
  still gets questions).
- `02_architecture.md` §Attributes and the form, §Research, §Writer, §Commerce, §Frontend structure.
- `03_rules_and_principles.md`: the value precedence (SH2).
- `04_change_impact.md`: `apply_remote` ↔ research priors and set conditions; the writer's instruction ↔ the post-check's
  words; a shipped default ↔ `defaults_version`.
- `05_working.md`: `item.shop_read`, `research.shop_read`, the writer's two post-check attempts on damage.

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
- `cargo test -p psm-testkit --test suite -- cr17_shop_values:: p12_shopify_adapter::`
- `cargo test -p psm-research --test engine cr17_shop_read:: cr17_writer_rules::` · `cargo test -p psm-research --lib writer::`
- `cd apps/desktop && npx vitest run src/features/form src/features/sessions src/features/settings` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **SH2 is the only place** a shop value meets a stored row (pick, form read and research re-read all go through it);
  nothing is written to the shop.
- **HW3:** no review decision or person's value is changed by a shop read; the writer's filter never re-asks an answered
  field.
- **IR:** a refusal drops only its own decision; the form shown after the queue empties is the stored one.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR17_shop_values_review_and_writer.md`.

## Manual try-out (the narrative is built from this; D28)
On the work Mac, Shopify connected.
1. **A table's extension quantity.** In Shopify a table has its extension quantity filled. New session, search its SKU,
   pick it: the session step shows the quantity already filled (or opens at once), and the set for that quantity is used.
2. **Research sees it.** Run research on that table: its review shows the shop's value as the "before" of any proposal.
3. **Barcode.** In New session type the table's barcode: it is found (the line says "barcode …"). If it is not found in
   the shop, say so (the shop's barcode search is new to the app).
4. **AI review.** Press Looks right, Keep previous and Dismiss quickly on several suggestions: each leaves the list at
   once; nothing waits. Press Next to review right after the last one.
5. **The writer.** Run the writer on a reupholstered chair (Condition.Upholstery None) and on a cane chair with small
   marks: no question about fabric marks, repairs, "completely restored" or the upholstery material; a missing condition
   shows at most as a note.
6. **Template arrow keys.** Settings → Shooting templates: zoom a card's crop, click it, move it with the arrows (Shift
   for bigger steps); reopen: the position is kept.

## Review log
