---
plan: ID4_publish
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: claude (pipeline-implementer)
---
# Handoff — ID4_publish, implement r1

Gate: the intention is RATIFIED, ID3's Tracker is APPROVED, and ID4's Tracker was NOT_STARTED. The prompt names the actor
`codex`, but this session ran on Claude, and the tracker line and this file say so (ID3 did the same).

## What was built

**For the photographer.**
- **Settings → Shopify, "Dimension drawings key":** a pill next to the saved key. It reads **Found** when the shop has
  that field as a file list, **Not found in the shop** when it has no such field, and **Not a file list** when the
  field has another type. With no key set there is no pill.
- **Health:** "Dimension drawings field `<key>` not found in the shop" or "… is not a file list" while the field is
  wrong. Nothing shows once the field is fixed, and nothing shows while no key is set.
- **The product form** has no "Dimensions" step. The drawings field is never shown there; the session's Dimensions
  strip is where you edit drawings.
- **Publish confirmation:** each session gets the line "Dimension drawings 1 sent · 1 not checked, not sent". A
  **Check** button opens the session (its Dimensions strip) when some drawings are left out. With drawings, the
  Publish button reads "Publish 6 + 2 + 1" (main + condition + drawings). Without drawings it reads as before.
- **What a publish sends:** approved drawings (or every delivered "to check" drawing when "approve before publishing"
  is off), in the guide's view order. They go as WebP files named `<SKU>-dim-<NN>-<12 hex>.webp`, into the
  configured field, after the condition photos.
  - A drawing that needs a check, or is missing a line, is left out until it is approved or fixed.
  - Publishing again with nothing changed uploads and writes nothing.
  - When nothing is sendable, the shop's list is left as it is (never cleared).
  - An archived item (details-only publish) still sends its drawings.
  - When the field is missing from the shop, everything else publishes, and the notification says "Published.
    Dimension drawings were not published: Dimension drawings field … not found in the shop".
- **Changed after publishing:** when a drawing is redrawn after publish (for example, the width changes), the session
  shows "Changed after publishing". The next publish uploads the new file and replaces the list.

**In the code.**
- **Core:**
  - `AttributeGroup::Dimensions`.
  - `UploadFormat {Jpeg, Webp}`, `FrozenIllustration`, `PublishIllustration`, `IllustrationLink`.
  - `PublishPreviewItem.drawings_sent` / `drawings_not_checked`; `PublishItem.frozen_illustrations`.
  - `mechanisms::illustrations::{sendable, not_checked}`.
  - `upload_name::{matches_as, illustration_stem}`.
  - Commerce port: `dimension_illustrations_key`, `file_list_readback`, `staged_uploads_create_as`.
  - Store port: `publish_illustrations`, `illustration_link`, `upsert_illustration_link`.
  - `health::{DrawingsFieldStatus, drawings_field_status, drawings_field_sentence, dimension_drawings_field_status}`
    and the two health codes.
  - `PublishService`:
    - `PublishDrawings` trait, `set_drawings`.
    - `drawing_partition` (preview and confirm), `upload_drawings`.
    - The drawings write and readback in `update_details`.
    - `drawings_not_published` (done text).
- **Infra:**
  - `illustration_links` table and `publish_items.frozen_illustrations` (in `ensure_illustrator_tables`).
  - The three store methods.
  - Link rows deleted with their illustrations.
- **Research:** `store::put_illustration` records one A10 change (kind `app`) for a new `webp_sha` on a published
  session (PB.6).
- **Integrations:**
  - `ShopifyAdapter::with_dimension_illustrations_key`, the drawings mapping in `core_definition`.
  - The drawings key is excluded from `attributes_read` and from the product's values.
  - WebP staged uploads (`mimeType image/webp`, `<stem>.webp`).
  - `list_files_by_name` accepts `<stem>.webp`.
  - `file_list_readback`.
  - The wiring: the key from settings, and `IllustratorPublishDrawings` (`needs_approval` read live, WebP folder).
  - Probe step `sv8`.
- **Desktop:**
  - `AttributeGroupDto::Dimensions`, `DrawingsFieldStatusDto` + command `dimension_drawings_field_status`.
  - `PreviewItemDto.drawings_sent` / `drawings_not_checked` (left out when 0).
  - Bindings regenerated.
  - `DrawingsFieldPill.tsx`, `SettingsPage.tsx`, `StepTabs.tsx` (`isFormStep`), `PublishPopover.tsx`.
- **Testkit:** `FakeCommerce.set_drawings_key`, `file_list`, `staged_mime_types`, `file_list_readback`, and WebP staging.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a) | `illustrator::id4_mapping::id4_c1a_drawings_key_maps_to_a_media_list_in_dimensions` |
| C1(b) | `illustrator::id4_mapping::id4_c1b_drawings_key_of_another_type_is_mapped_as_that_type` |
| C1(c) | `illustrator::id4_mapping::id4_c1c_dimensions_group_parses` |
| C1(d) | Vitest `features/form/__tests__/id4_no_dimensions_step.test.tsx` |
| C2(a) | `illustrator::id4_mapping::id4_c2a_health_reports_a_missing_drawings_field` |
| C2(b) | `illustrator::id4_mapping::id4_c2b_health_reports_a_drawings_field_that_is_not_a_file_list` |
| C2(c) | `illustrator::id4_mapping::id4_c2c_health_clears_the_message_once_fixed_and_says_nothing_without_a_key` |
| C3(a) | `illustrator::id4_mapping::id4_c3a_webp_staged_upload_request` |
| C3(b) | the existing `p64_publish_speed_and_visibility::` and `p12_shopify_adapter::c6a_staged_upload_request` pass unchanged |
| C3(c) | unit `mechanisms::upload_name::tests::id4_c3c_matches_the_webp_extension` |
| C3(d) | unit `mechanisms::upload_name::tests::id4_c3d_illustration_stem` |
| C4(a) | `illustrator::id4_mapping::id4_c4a_field_status_for_settings` |
| C4(b) | Vitest `features/settings/__tests__/id4_drawings_field.test.tsx` |
| C5(a) | `docs/intention/evidence/shopify_admin.md` §SV-8: **not captured** (environment), see Assumptions |
| C5(b) | `illustrator::id4_mapping::id4_c5b_links_table_and_frozen_column_survive_a_second_open` + `p01_storage_identity::` list |
| C6(a) | unit `mechanisms::illustrations::tests::id4_c6a_partition_of_every_state` (8 states incl. waiting × 2 × 2) |
| C7(a) | `illustrator::id4_publish::id4_c7a_preview_counts_with_approval_on` |
| C7(b) | `illustrator::id4_publish::id4_c7b_preview_counts_with_approval_off` |
| C7(c) | Vitest `features/publish/__tests__/id4_publish_line.test.tsx` |
| C8(a) | `illustrator::id4_publish::id4_c8a_confirm_freezes_the_sendable_drawings_in_view_order` |
| C9(a) | `illustrator::id4_publish::id4_c9a_two_webp_uploads_two_files_two_ready_links` |
| C9(b) | `illustrator::id4_publish::id4_c9b_resume_after_a_kill_between_the_two_drawings` |
| C9(c) | `illustrator::id4_publish::id4_c9c_details_only_item_publishes_its_drawing` |
| C10(a) | `illustrator::id4_publish::id4_c10a_field_holds_front_then_back_and_the_damage_report_is_unchanged` |
| C10(b) | `illustrator::id4_publish::id4_c10b_nothing_changed_nothing_uploaded_or_written` |
| C10(c) | `illustrator::id4_publish::id4_c10c_no_sendable_drawing_leaves_the_shop_list` |
| C10(d) | `illustrator::id4_publish::id4_c10d_readback_mismatch_fails_naming_the_key` |
| C11(a) | `illustrator::id4_publish::id4_c11a_missing_field_publishes_everything_else_and_says_so` |
| C11(b) | `illustrator::id4_publish::id4_c11b_no_key_no_drawing_no_message` |
| C12(a) | `illustrator::id4_publish::id4_c12a_redraw_after_publish_marks_the_session_changed` |
| C12(b) | `illustrator::id4_publish::id4_c12b_republish_replaces_front` |
| C12(c) | `illustrator::id4_publish::id4_c12c_unapproved_later_is_left_out_and_an_empty_list_writes_nothing` |
| C12(d) | `illustrator::id4_publish::id4_c12d_condition_photos_and_damage_report_as_without_drawings` + `p14_publish_update::` unchanged |

The U2 tests make real drawings with ID2's seams: fake cut-out, image edit, and check model, with the fixture
`sideboard_front` drawing. "Needs check" is the check answer `sideboard_front_TAMPERED`. The photos have real RAW
hashes, so they publish too.

## Assumptions
1. **SV-8 not captured (environment).** `~/.psm_shopify.env` names a store without
   `custom.test_illustration_drawings`; the test field is in the store 08D §15 (4) names. The `sv8` step stopped at its
   first read (an empty `metafieldDefinitions` reply) and created nothing, so the ledger has no entries. This follows
   the orchestrator's environment note. The redacted capture is `target/shopify_probe/captures/sv8_definition_read.json`.
   The build rests on the 08D assumption: SV-2/SV-3 carry over with `image/webp` and `.webp`. **C5(a) stays open until
   the host run:** `cargo run -p psm-integrations --example shopify_probe -- sv8` with credentials for that store.
2. Health and notification sentences write the key without backticks, as the condition-photos sentence does.
3. Preview counts and the frozen list are computed whenever a drawings key is set, even when the shop lacks the field.
   This is how the notification knows drawings were skipped. Without a key both are 0 and nothing is frozen.
4. The stem uses the item's folder key (the sanitized SKU, as photo stems do). NN is the view's index in the item type's
   guide order (position, then id), plus 1.
5. A row without a WebP is never sent. It counts as "not checked" when its state is to check, needs check or needs
   points. `sendable` / `not_checked` take `Option<IllustrationState>`, where `None` is waiting (the 8th state of C6).
6. Drawings upload one after the other (stage, PUT, `file_create_many`, poll per drawing). This is the resume point
   C9(b) describes. They do not count in the photo progress total; the progress text says "Uploading dimension drawings
   i of n".
7. `needs_approval` is read live from the illustrator slot; it is on when the slot cannot be read. A publish service
   without the illustrator wiring publishes no drawings.
8. The pill shows only while the typed key equals the saved key.
9. C9(c) makes the item archived by inserting `item_retention.cleared_at` directly (as `a16_…` does). Real clearing
   would also delete the drawings (KG.3).
10. The probe's WebP is the engine's delivered WebP of `fixtures/drawings/sideboard_front.png` (a delegated size choice).

## Deviations
- **Files outside the listed perimeter:**
  - `crates/integrations/src/lib.rs`: the adapter key builder call and the `IllustratorPublishDrawings` wiring.
  - `crates/research/src/store.rs`: PB.6. The plan named `research/src/illustrator/`, but every illustration write goes
    through `put_illustration`.
  - `crates/infra/src/sqlite/session_delete.rs`: link rows are deleted with their illustrations.
  - `apps/desktop/src/features/form/StepTabs.tsx` and the new `features/form/__tests__/id4_no_dimensions_step.test.tsx`
    (C1(d)).
  - `apps/desktop/src/features/settings/DrawingsFieldPill.tsx`.
  - `crates/testkit/tests/suite/p01_storage_identity.rs` (the table list, as C5(b) asks).
- **No header count:** the app header has no publish count, so "6 + 2 + 1" is on the popover's Publish button (08D's
  prototype shows it on a Publish button).
- **No `ShopifyConfig` field:** the adapter key comes from a builder (`with_dimension_illustrations_key`), not a new
  `ShopifyConfig` field. This keeps the existing test literals unchanged.
- **Two test-file placements:**
  - `drawingsLine` lives in `PublishPopover.tsx`, not `services/publish.ts`, because p15 mocks that module wholesale.
  - The status wrapper lives in `DrawingsFieldPill.tsx` for the same reason (the ID3 settings test mocks
    `services/illustrations`).
- **Command syntax:** the unit commands as written (`cargo test -p psm-testkit --test suite a:: b::`) are refused by
  cargo ("unexpected argument"). I ran them as `cargo test -p psm-testkit --test suite -- a:: b::`.

## Files changed
**U1 (`3395e63`):**
- `apps/desktop/src-tauri/src/commands/{attributes,illustrations}.rs`, `apps/desktop/src-tauri/src/lib.rs`
- `apps/desktop/src/features/form/StepTabs.tsx`, `apps/desktop/src/features/form/__tests__/id4_no_dimensions_step.test.tsx`
- `apps/desktop/src/features/settings/{DrawingsFieldPill.tsx, SettingsPage.tsx, __tests__/id4_drawings_field.test.tsx}`
- `apps/desktop/src/services/bindings.ts`
- `crates/core/src/domain/{attribute,publish}.rs`, `crates/core/src/mechanisms/upload_name.rs`
- `crates/core/src/ports/commerce.rs`, `crates/core/src/services/health.rs`
- `crates/infra/src/sqlite/ensure.rs`
- `crates/integrations/examples/shopify_probe.rs`, `crates/integrations/src/commerce/shopify/adapter.rs`,
  `crates/integrations/src/lib.rs`
- `crates/testkit/src/fake_commerce.rs`
- `crates/testkit/tests/suite/illustrator/{mod.rs, id4_mapping.rs}`, `crates/testkit/tests/suite/p01_storage_identity.rs`
- `docs/intention/evidence/shopify_admin.md` (§SV-8)

**U2 (`937ff80`):**
- `apps/desktop/src-tauri/src/commands/publish.rs`
- `apps/desktop/src/features/publish/{PublishPopover.tsx, __tests__/id4_publish_line.test.tsx}`
- `apps/desktop/src/services/bindings.ts`
- `crates/core/src/domain/publish.rs`, `crates/core/src/mechanisms/{mod.rs, illustrations.rs}`
- `crates/core/src/ports/store.rs`, `crates/core/src/services/publish.rs`
- `crates/infra/src/sqlite/{store.rs, session_delete.rs}`
- `crates/integrations/src/lib.rs`, `crates/research/src/store.rs`
- `crates/testkit/tests/suite/illustrator/{mod.rs, id4_publish.rs}`
- `docs/guide/02_architecture.md` (§Publish 2b), `docs/guide/04_change_impact.md` (the drawings field row)

**Close (uncommitted):**
- `docs/implementation/plans/ID4_publish.md`: the Tracker line and the Review log entry.
- This handoff.

**Not touched:** `docs/implementation/STATUS_illustrator.md` (the orchestrator's uncommitted change). No metafield
definition was created, changed or deleted, and no test calls Shopify.

## Checkpoint SHA
1. U1: `3395e63ae5038dd686e0bb5d2affeb2feb0ed8ce`
2. U2: `937ff8001bd316deb0561a885af45d83ae70c315`

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| `cargo test --workspace` | exit 0. 24 test binaries, 2983 passed, 0 failed (suite 1721). `id1_clearing::id1_c2b_vision_cutout` passed here |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | exit 0. 171 files, 1341 tests passed |

Unit runs:
- U1:
  - `cargo test -p psm-core --lib upload_name`: 2 passed.
  - suite `illustrator:: p12_shopify_adapter:: p64_publish_speed_and_visibility:: p01_storage_identity::`: 135 passed.
  - vitest `src/features/settings src/features/form`: 290 passed.
  - typecheck and clippy: clean.
- U2:
  - `cargo test -p psm-core --lib illustrations`: 1 passed.
  - suite `illustrator:: p13_publish_runs:: p14_publish_update:: h4_details_only_publish:: a10_arrival_and_published_changes::`:
    141 passed.
  - vitest `src/features/publish`: 30 passed.
  - typecheck and clippy: clean.

## Manual try-out
On a test product only. In Shopify admin, use a product file-list field, for example
`custom.test_illustration_drawings`. Your own test field works; the field 08D's shaper created is in the store 08D §15
names.
1. Settings → Shopify: type the key and save. The pill says **Found**. Type a key that doesn't exist and save: **Not
   found in the shop**, and Health says so.
2. In a session with a drawn piece, approve Front and leave Side unchecked.
3. Press Publish. The confirmation says "Dimension drawings 1 sent · 1 not checked, not sent", and the button reads
   "Publish <main> + <condition> + 1". **Check** opens the session.
4. In Shopify admin, the product's field holds Front's drawing, a WebP file named `<SKU>-dim-01-….webp`.
5. Change the width: the session shows "Changed after publishing". Publish again: the field holds the new drawing.
6. Approve Side and publish: both drawings, in view order.
7. Before trying with the real shop, run `cargo run -p psm-integrations --example shopify_probe -- sv8` once with
   credentials for the store holding the test field. It fills SV-8 and cleans up after itself.
8. Delete the test field and the test product afterwards.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
