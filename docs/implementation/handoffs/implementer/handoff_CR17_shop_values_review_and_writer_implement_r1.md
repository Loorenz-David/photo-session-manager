---
plan: CR17_shop_values_review_and_writer
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: claude-opus
---
# CR17 — The shop's values, the instant review page and the publisher's rules — implement r1

All five units built in order, each with its checkpoint commit; the closing gate ran once and is green after one fix (a
research test whose scripted shop had no answer for the new shop read). Tracker: `IMPLEMENTED` (actor written as
`codex`, as the prompt asks; the session ran on Claude Opus with `PSM_IMPLEMENTER=claude`).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **A picked shop product brings its values (U1).** Picking a product in New session (new or already linked) now reads
  all its shop values into the item before the session step shows, the same read the item form does. A table whose
  extension quantity is filled in Shopify therefore arrives with it, and the set for that quantity is chosen. A failed
  read never stops the pick (the step shows what the Mac has). The rule for a shop value meeting a stored value is in one
  place: a value the person typed and a review decision (accepted, cleared) stay; the shop's value fills everything else;
  an open AI proposal stays open and the shop's value becomes its "before" (Keep previous restores it). Set conditions
  read that "before" under an open proposal. Research reads the item's shop values again at the start of every run (a
  failure starts on the local values), so a proposal's "before" is the shop's value. Log lines `item.shop_read` and
  `research.shop_read`. Nothing is written to the shop.
- **Barcode in the same search box (U2).** The New session box reads "Title, SKU or barcode" and finds items by barcode
  among the Mac's items (part of the barcode is enough) and in the shop (exact barcode; one extra Shopify request, best
  effort). A hit found by its barcode ends its line with "· barcode 7350000000017".
- **The AI review page answers at the tap (U3).** Accept / Looks right, Keep previous, Dismiss / Clear, a conflict's Use
  suggestion and Keep previous, Accept all (tab and research panel) and the field popover's actions show their result
  at once: the row leaves, the counts drop, the field shows the value, "All checked ✓" / Next to review appear. The work
  runs one call at a time behind; the form is read once when the last call finishes; a refusal brings that suggestion
  back with "Could not accept: <reason>" (today's texts). Next to review and closing never wait.
- **The publisher's rules (U4).** The report check knows each damage field's usual words, near words and British
  spellings in English and Swedish ("nick" for dents and chips, "discolouration", "hack" in Swedish, …); the owner's own
  terms still replace them. A condition the report omits sends the texts back to the writer once; if it is still missing
  it is a **note** (Missing in text is a note by default). A field the owner already answered about is never asked about
  again. The shipped English and Swedish instructions carry the company's four rules and "one question per field", and
  no longer ask about an upholstery type. An owner who never changed these settings gets the new defaults even if an
  earlier save stored the old ones (`defaults_version`); an owner who picks Ask later keeps it.
- **Arrow keys on a template card (U5).** On a zoomed crop in Settings → Shooting templates, once pressed (or reached
  with Tab), the arrows move the crop like re-framing in a session: one screen pixel, Shift ten, never outside the
  photo. It follows at once and is saved 0.3 s after the last press, like a drag (with the zoom slider's value).

## Tests → criterion rows
| Row | Test | Shape as the row specifies? |
|---|---|---|
| CR17·C1(a) | suite `cr17_shop_values::cr17_c1a_a_pick_reads_the_products_values` | yes: EXT 2 / integration; one `item.shop_read item=T-100 outcome=read ms=` line; no shop mutation |
| CR17·C1(b) | `cr17_c1b_a_failed_read_does_not_hold_the_pick` | yes: Ok, item linked, EXT none, one `outcome=failed … reason=` line |
| CR17·C1(c) | `cr17_c1c_an_item_already_linked_reads_the_value_again` | yes: EXT 3 after `item_pick::refresh` |
| CR17·C1(d) | `cr17_c1d_the_set_is_chosen_from_the_shops_value` | yes: `rule_name` "Extensions is 2" via `template_placement::session_view` |
| CR17·C2(a)–(h) | `cr17_c2a…cr17_c2h` (8 tests) | yes: each asserts the stored row after the read (whole row where "unchanged") |
| CR17·C3(a) | `cr17_c3a_set_conditions_see_the_proposals_before` | yes: rule chosen with prior "2"; none after accepting "4" |
| CR17·C4(a) | engine `cr17_shop_read::cr17_c4a_a_run_starts_from_the_shops_values` | yes: form snapshot holds the shop's new value; one `research.shop_read run=<id> outcome=read` line (field: see Assumption 5) |
| CR17·C4(b) | `cr17_c4b_a_failed_read_starts_on_the_local_values` | yes: started, snapshot holds the stored value, `outcome=failed` |
| CR17·C4(c) | `cr17_c4c_the_proposals_before_is_the_shops_value` | yes: `Ai` `Suggested` "Minor", `ai_prior` = the re-read value, integration |
| CR17·C5(a) | suite `cr17_c5a_local_search_finds_an_item_by_its_barcode` | yes: full and partial barcode find exactly that item |
| CR17·C6(a) | suite `p12_shopify_adapter::cr17_c6a_a_barcode_finds_the_product` | yes: replay SKU-empty → barcode fixture → empty title; one hit, id, sku, barcode |
| CR17·C6(b) | `cr17_c6b_a_barcode_that_only_resembles_is_no_hit` | yes: `…018` → no hit |
| CR17·C6(c) | `cr17_c6c_a_failed_barcode_request_keeps_the_title_hit` | yes: GraphQL error on barcode; Ok with the title hit |
| CR17·C7(a) | Vitest `cr17_barcode.test.tsx` `cr17_c7a…` | yes: placeholder and the exact line text |
| CR17·C8(a)–(c) | Vitest `cr17_instant_review.test.tsx` `cr17_c8a…c8c` | yes: list, count, not busy, one call; "Oak" shown in Details; Accept all leaves the low one |
| CR17·C9(a) | `cr17_c9a_the_work_goes_in_order_and_the_form_is_read_once_after` | yes: clear only after accept resolved; `getForm` 0 then 1 after the last |
| CR17·C9(b) | `cr17_c9b_a_refusal_brings_the_suggestion_back_with_its_reason` | yes: A back, toast text, one `getForm` |
| CR17·C10(a) | `cr17_c10a_the_last_decision_shows_the_checked_state_at_once` | yes, as two renders (see Assumption 8) |
| CR17·C10(b) | `cr17_c10b_moving_on_never_waits_and_the_call_still_goes` | yes: closes, `onNext` at once; the held call resolves, made once |
| CR17·C11(a)–(e) | research lib `writer::postcheck::tests::cr17_c11a…c11e` | yes: no `Damage` hit / one hit for the key |
| CR17·C12(a) | engine `cr17_writer_rules::cr17_c12a…` | yes: two write calls; exactly one row finding / missing_in_text / note; no ask row |
| CR17·C12(b) | `cr17_c12b_a_rewrite_that_names_it_leaves_no_finding` | yes: two calls, no missing_in_text row |
| CR17·C13(a) | lib `writer::safeguard::tests::cr17_c13a_one_question_per_thing` | yes: only the `[Era]` question stored |
| CR17·C13(b) | engine `cr17_c13b_a_field_the_owner_answered_about_is_not_asked_again` | yes: no open question on that key after the run |
| CR17·C14(a)–(c) | lib `writer::config::tests::cr17_c14a…c14c` | yes |
| CR17·C15(a) | lib `writer::defaults::tests::cr17_c15a…` | yes: every sentence of §6 v9 (written in the test from the plan) in each language; the removed example absent |
| CR17·C16(a)–(e) | Vitest `cr17_template_keys.test.tsx` `cr17_c16a…c16e` | yes (C16(e): zoom 50 leaves 75 px, so the move is +1 %) |

Every test in the new files maps to a row; no orphan tests.

## Assumptions
1. `item.shop_read … reason=<code>` is the error text up to its first `:` with spaces as `_` (`provider`,
   `no_integration`); `Error` has no codes.
2. `item_pick` takes the integration from `settings.integration.kind`, as the form command does.
3. Delegated: `item_pick::refresh` reads `product_values` only (one request); `ItemsService::refresh` is unchanged.
4. The test fake shop's `fail_before_effect(op)` now also fails one read of that op (the rows name it for
   `product_values`; it only failed writes before).
5. C4's engine field is the harness's Condition choice `custom.scratches` ("None" stored, "Moderate" in the shop,
   "Minor" proposed) — the engine harness has no number field `EXT` in its layout; the rule does not depend on the field.
6. Delegated: the barcode request is sent after the SKU request and before the title search.
7. Review page: the step counts' "filled" numbers update with the read; a pending decision that no longer applies to the
   stored row changes nothing (no flash when the read arrives).
8. C10(a): with a review queue the checked state is "All checked ✓" + Next to review; without one it is the sentence
   "Every AI suggestion on this item has been checked." (A19's two variants); the test shows both at the tap.
9. "One question per thing" compares the question's form keys and its text field with the answered rows' keys.
10. Settings → Writer's save stores `defaults_version` 1 (the form already shows the upgraded values), so a later Ask is
    kept.
11. Template card: a press on the crop gives it the keys (Tab reaches it too); a plain click still opens Replace photo, as
    CR7 FP5 says; a key that moves nothing is not swallowed.

## Deviations
- Files outside the units' lists, required by the compiler or a declared addition: `crates/integrations/src/lib.rs` (`mod
  item_pick`), `crates/testkit/src/fake_commerce.rs` (Assumption 4), `apps/desktop/src-tauri/src/commands/writer.rs`
  (`settings_of` sets the new field; U4 said "no app file").
- Earlier tests changed only in how they find or script things: `p18_item_search`, `p13_publish_runs`,
  `p59_item_type_picker`, `cr9_new_session_properties`, `p07_shell_sessions_ui`, `h2_search_pictures` (the box's new
  label, §6 v9); suite `research/r8_shop_facts.rs` a17_c6a (its scripted shop answers the new `ProductValues` read with
  no product; it failed only on the unmatched request — the closing gate's one failure).
- Earlier tests changed with WR3 as their clause: `writer::config` w2_c1a (default note, `defaults_version` 1),
  `writer::safeguard` w2_c21c / w2_c21e (Missing in text set to Ask explicitly), engine `w2_safeguard` w2_c23a (the
  owner's Ask stored at version 1), desktop `lib.rs` `w4_tests` (default shown "note").
- No `p67` or `cr8` test changed (both green unchanged). Tracker actor written as `codex` per the prompt; the session ran
  on Claude Opus.

## Files changed
U1 `91b468dc`: `crates/core/src/services/{attributes.rs, property_rules.rs}`, `crates/integrations/src/{item_pick.rs (new),
lib.rs}`, `crates/research/src/{runs.rs, shop.rs}`, `apps/desktop/src-tauri/src/commands/items.rs`,
`crates/testkit/src/fake_commerce.rs`, `crates/testkit/tests/suite/{cr17_shop_values.rs (new), main.rs}`,
`crates/research/tests/engine/{cr17_shop_read.rs (new), main.rs}`, `docs/guide/{02,03,04,05}`.
U2 `5619be0f`: `crates/core/src/services/items.rs`, `crates/integrations/src/commerce/shopify/{adapter.rs,
fixtures/cr17_search_barcode.json (new)}`, `crates/testkit/tests/suite/{cr17_shop_values.rs, p12_shopify_adapter.rs}`,
`apps/desktop/src/features/sessions/{NewSessionDialog.tsx, __tests__/cr17_barcode.test.tsx (new), __tests__/p18_item_search,
p13_publish_runs, p59_item_type_picker, cr9_new_session_properties, h2_search_pictures, p07_shell_sessions_ui}`,
`docs/guide/{01,02}`.
U3 `c8f2d2a1`: `apps/desktop/src/features/form/{useReviewDecisions.ts (new), FormDialog.tsx, AiReviewTab.tsx, AiPopover.tsx,
__tests__/cr17_instant_review.test.tsx (new)}`, `docs/guide/{01,02}`.
U4 `6254e989`: `crates/research/src/writer/{postcheck.rs, safeguard.rs, run.rs, config.rs, defaults.rs}`,
`crates/research/tests/engine/{cr17_writer_rules.rs (new), main.rs, w2_safeguard.rs}`,
`apps/desktop/src-tauri/src/{commands/writer.rs, lib.rs}`, `docs/guide/{01,02,04,05}`.
U5 `87d89dad`: `apps/desktop/src/features/settings/{PresetPreview.tsx, TemplatesSection.tsx,
__tests__/cr17_template_keys.test.tsx (new)}`, `docs/guide/01_product.md`.
Close: `crates/testkit/tests/suite/research/r8_shop_facts.rs`, the plan file (Tracker line, Review log), this handoff.
No mutation probes were applied (flow §4: no mutation regime); no archgraph in this project.

## Checkpoint SHA
U1 `91b468dc` · U2 `5619be0f` · U3 `c8f2d2a1` · U4 `6254e989` · U5 `87d89dad` · close: the `CHECKPOINT (not approved):
CR17 close` commit that carries this file.

## Stamp
Closing gate, once, one command at a time, on the tree of U5 `87d89dad` (+ the r8 fix):
1. `cd apps/desktop && npm run build` — built (chunk-size warning only).
2. `cargo test --workspace` — 13 test programs; 1 failure: suite `research::r8_shop_facts::a17_c6a` ("FakeTransport:
   unmatched request graphql ProductValues", the SH4 re-read). Fixed; re-ran `cargo test -p psm-testkit --test suite --
   research::r8_shop_facts::` 5/5; the skipped doc-tests `cargo test --workspace --doc` green. Totals: suite 1900, engine
   385, research lib 300, desktop lib 136, others green.
3. `cargo clippy --workspace --all-targets -- -D warnings` — clean.
4. `cargo fmt --all -- --check` — clean.
5. `tools/sidecar/build.sh --stub --test` — 2/2.
6. `cd apps/desktop && npm run typecheck` — clean.
7. `npm test` — 210 files, 1547 tests passed.
Pre-existing failures: none.

## Manual try-out
On the work Mac, Shopify connected.
1. **A table's extension quantity.** In Shopify give a table an extension quantity. New session → type its SKU → pick
   it: the session step shows the quantity filled (or opens at once) and the set for that quantity is used. The log has
   `item.shop_read item=<sku> outcome=read`.
2. **Research sees it.** Run research on that table: a proposal on a field filled in Shopify shows the shop's value as
   "Replaces … · from Shopify"; the log has `research.shop_read run=<id> outcome=read`.
3. **Barcode.** In New session type the table's barcode: the line ends "· barcode <barcode>". If the shop hit does not
   appear (only a local one, or none), say so: Shopify's barcode search is new to the app and unconfirmed.
4. **AI review.** Press Accept, Keep previous and Dismiss quickly on several suggestions: each leaves the list at once;
   nothing shows "…" busy. Press Next to review right after the last one: the next session opens at once.
5. **The writer.** Run the writer on a reupholstered chair (Condition.Upholstery None) and on a cane chair with small
   marks: no question about fabric marks, repairs, "completely restored" or the upholstery material; a missing condition
   shows at most as a note.
6. **Template arrow keys.** Settings → Shooting templates: zoom a card's crop, press on the crop with a small drag (a
   plain click still opens Replace photo) or Tab to it, then use the arrows (Shift for bigger steps); wait a moment,
   reopen: the position is kept.
