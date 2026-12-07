---
phase: ID4_publish
title: Publishing the drawings — a live check that the shop takes WebP files in a file-list field (test fields only), the drawings field mapped as a file list in its own group with its status in Shopify settings and health messages when it is missing or wrong, WebP uploads, the confirmation line "n sent · n not checked, not sent", approved drawings uploaded and written in view order (idempotent and resumable, also for details-only items), changed-after-publish marking
difficulty: high
projection: no
depends_on: [ID3_screens]
blocked_on: none
---
# ID4 — Publishing the drawings

**Tracker:** APPROVED (2026-12-07, opus — review r1: APPROVED_WITH_NOTES; perimeter exact for U1 `3395e63` and U2 `937ff80`; review-mode checks green; 32 of 33 rows proven at their boundary; C5(a) (SV-8 capture) open on an owner card — the host's credentials name another store; 7 notes in `docs/implementation/backlog_illustrator/ID4_publish.md`; handoff `docs/implementation/handoffs/reviewer/handoff_ID4_publish_review_r1.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §10 (amending `09A` MC-24 / M30 and `07A` MC-14) by master plan §5 PB (ledger row M-DI5).
(U1) ground WebP in Shopify (capture SV-8 with test fields), the drawings field's mapping, its group, health and its
status in Shopify settings, WebP staged uploads. (U2) the publish: partition, preview and confirmation line, frozen
list, upload, update with readback, missing field, details-only, changed after publish. **Not here:** any change to
condition photos or the damage report (they must stay byte-identical), the tape.

## How to work this plan (flow.md §10, master plan §3)
One runner phase of 2 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `ID4·C<n>(<row>)`; tests named after their row (`id4_c8a_upload_view_order`).
Open details: the smallest option consistent with 08D, 09A MC-24, 07A MC-14 and master plan §5 PB, recorded under
**Assumptions**. Reviewer notes: `docs/implementation/backlog_illustrator/ID4_publish.md`. **Tests use the real
`ShopifyAdapter` over `FakeTransport` (as `p12_shopify_adapter` does) or the fake shop (`crates/testkit/src/
fake_commerce.rs`)**; no test calls Shopify. Only task 1 of U1 talks to the shop, through the probe, with test fields
named `custom.test_illustration_*`.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | SV-8 capture, mapping, group, health, field status, WebP uploads | 5 | 15 | yes |
| U2 | Partition, confirmation, frozen list, upload, update, missing field, details-only, changed after publish | 7 | 18 | yes |
| **Total** | | **12** | **33** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §10) · `master_plan_illustrator.md` §3, §4.2, §4.4, §4.5, §5 PB · book `08D` §10 ·
`09A` MC-24 and the M30 amendment note · `07A` MC-14 · `docs/intention/evidence/shopify_admin.md` SV-2, SV-3, Cleanup
ledger · `crates/core/src/services/publish.rs` (`preview`, `confirm`, `upload`, `update_details`) ·
`crates/core/src/mechanisms/{publish_partition.rs, upload_name.rs}` · `crates/core/src/ports/commerce.rs`
(`staged_uploads_create_many`, `file_create_many`, `condition_photos_readback`) · `crates/integrations/src/commerce/
shopify/{adapter.rs (core_definition, staged uploads, file create), type_map.rs}` ·
`crates/integrations/examples/shopify_probe.rs` · `crates/core/src/services/health.rs` ·
`apps/desktop/src/features/publish/PublishPopover.tsx`, `apps/desktop/src/features/settings/SettingsPage.tsx` ·
`docs/guide/02_architecture.md` §Publish.

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **A drawing with a missing line, or one waiting for your check, is left out of the publish** and the confirmation
  says how many; it follows on a later publish once approved.
- **Each new version of a drawing is a new file in the shop** (`<sku>-dim-<NN>-<12 hex>.webp`); the field is replaced
  with the new list, never emptied by a publish without drawings.
- **The product form shows no Dimensions step;** the strip in the session is where the drawings are handled.

## Unit 1 — SV-8 capture, mapping, group, health, field status, WebP uploads

**Unit id:** `ID4·U1` · **Rows:** ID4·C1–C5 · **Changes app files:** yes

### Goal
Ground WebP (task 1), then PB.2 and the WebP upload path; the status pill ID3 left out.

### Read first
Master plan §5 PB.2, PB.4 · SV-2, SV-3 · `shopify_probe.rs` (steps, Redactor, ledger, cleanup) · `adapter.rs` lines
of `core_definition` and `staged_uploads_create_many` (it writes `.jpg` / `image/jpeg` today) · `health.rs`
(`condition_field_missing`).

### Files
New: `crates/core/src/mechanisms/illustrations.rs` (§4.2; the stem helper may live in `upload_name.rs`),
`crates/testkit/tests/suite/illustrator/id4_mapping.rs`, `apps/desktop/src/features/settings/__tests__/
id4_drawings_field.test.tsx`. Edited: `crates/integrations/examples/shopify_probe.rs` (step `sv8`),
`docs/intention/evidence/shopify_admin.md` (section SV-8 + ledger lines), `crates/core/src/{domain/attribute.rs,
ports/commerce.rs, services/health.rs, mechanisms/upload_name.rs, mechanisms/mod.rs}`,
`crates/integrations/src/commerce/shopify/adapter.rs`, `crates/testkit/src/fake_commerce.rs`,
`crates/infra/src/sqlite/ensure.rs` (`illustration_links`, `publish_items.frozen_illustrations`),
`crates/testkit/tests/suite/{p01_storage_identity.rs, illustrator/mod.rs}`, `apps/desktop/src-tauri/src/commands/
illustrations.rs` (`dimension_drawings_field_status`), `apps/desktop/src/features/settings/SettingsPage.tsx`,
`apps/desktop/src/features/form/StepTabs.tsx` (no step for `dimensions`), bindings.

### Core mechanisms (the only functions with unit tests)
`upload_name::matches` with the `.webp` extension.

### Ordered tasks
1. **Capture SV-8 first** (rule 17; master plan §3). Add probe step `sv8` (not part of `all`): with
   `~/.psm_shopify.env` (never printed; the Redactor applies), **read** the existing metafield definition
   `custom.test_illustration_drawings` (`list.file_reference`, images; created by the shaper 2026-12-06, 08D §15 item 4)
   and confirm its type — **never create, change or delete a metafield definition** (orchestrator amendment
   2026-12-07: the owner's test fields stay until the owner removes them); on the probe's DRAFT product
   (SV-7's, or a new DRAFT created and deleted by the step): `stagedUploadsCreate` with `mimeType: "image/webp"`,
   `resource: IMAGE`, a filename `psm-probe-dim-01-<12 hex>.webp` (a 64×64 lossless WebP made by `psm_illustrate`),
   `PUT`, `fileCreate` with `contentType: IMAGE`, poll to `READY`, `metafieldsSet` the list with the file id, read it
   back, read the file's CDN filename; then a second `fileCreate` with the same filename (uniquifier form). Ledger every
   id; `cleanup` deletes the file, the value and the product if the step created it — never the definition. Write section **SV-8** in
   `shopify_admin.md` (what was sent, what came back, the captures under `target/shopify_probe/`, the ledger lines).
   **If Shopify refuses WebP at any step**, stop: `STATE: BLOCKED` with one owner card (send PNG instead, or another
   choice) — that changes 08D §6.3's delivered format. If the network or the credentials are missing, stop BLOCKED
   with the reason (no card).
2. `AttributeGroup::Dimensions`; `core_definition` maps the drawings key (PB.2); the adapter's config gains the key;
   the fake shop likewise. `StepTabs` shows no step for the group.
3. Health (PB.2) beside `condition_field_missing`.
4. Staged uploads with a MIME type; `matches` accepts the stem with `.webp`; JPEG requests unchanged.
5. `dimension_drawings_field_status()` → `unset` / `found` / `missing` / `not_file_list` from the stored definitions;
   the pill beside the field in Shopify settings ("Found", "Not found in the shop", "Not a file list").
6. Tests.

### Criteria (5 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID4·C1(a) | `ShopifyAdapter` schema read over `FakeTransport` | definitions `custom.test_illustration_drawings` (`list.file_reference`, PUBLIC_READ_WRITE), `custom.damage_report` (the condition key), `custom.other_files` (`list.file_reference`); drawings key = the first | the first → `media_list`, group `dimensions`, writable; the damage report unchanged (`media_list`, `condition`); `custom.other_files` stays `reference`, read-only | PB.2, M30 amended |
| ID4·C1(b) | same | the drawings key defined as `single_line_text_field` | mapped as text (not `media_list`), group `details` | PB.2 |
| ID4·C1(c) | `AttributeGroup` | `parse("dimensions")`, `Dimensions.as_str()` | `Some(Dimensions)`; "dimensions" | §4.2 |
| ID4·C1(d) | product form (Vitest) | a layout with a `dimensions` group field | no "Dimensions" step tab; the field not rendered in the form | master plan §6 |
| ID4·C2(a) | health (App, fake shop) | drawings key set, not among the definitions | message "Dimension drawings field `custom.test_illustration_drawings` not found in the shop" (`dimension_drawings_field_missing`) | PB.2, 08D §10 |
| ID4·C2(b) | health | the key defined as text | `dimension_drawings_field_not_file_list` "… is not a file list" | PB.2 |
| ID4·C2(c) | health | then fixed (a file list) and the schema refreshed; and the key empty | the message cleared; no drawings message at all when empty | PB.2 |
| ID4·C3(a) | `ShopifyAdapter` staged upload over `FakeTransport` | one WebP file (stem, size, `image/webp`) | the request's input: `mimeType` "image/webp", `filename` "<stem>.webp", `resource` IMAGE | PB.4, SV-8 |
| ID4·C3(b) | same | the JPEG uploads of `p64_publish_speed_and_visibility` | requests byte-identical to before (the existing tests pass unchanged) | PB.4 (no regression) |
| ID4·C3(c) | `upload_name::matches` | stem "S1-dim-01-abcdef012345" vs "s1-dim-01-abcdef012345.webp", "…_<uuid v4>.webp", "….jpg" | true, true, false | PB.4, MC-11 |
| ID4·C3(d) | `illustration_stem` | sku "VF-2310", view position 0, sha "abcdef0123456789…" | "VF-2310-dim-01-abcdef012345" | PB.4 |
| ID4·C4(a) | `dimension_drawings_field_status` (App) | key unset; found as a file list; missing; text | `unset`, `found`, `missing`, `not_file_list` | PB.2 |
| ID4·C4(b) | Shopify settings (Vitest) | each status | no pill; "Found"; "Not found in the shop"; "Not a file list" | 08D §10 [rule design] |
| ID4·C5(a) | SV-8 evidence | `shopify_admin.md` | section SV-8 lists stagedUploadsCreate (image/webp), PUT, fileCreate (IMAGE), READY, metafieldsSet accepted, readback equal, the CDN filename form, the uniquifier, and the cleanup lines | rule 17, PB.4 |
| ID4·C5(b) | storage | the store opened twice | `illustration_links` and `publish_items.frozen_illustrations` exist; p01's list holds them | §4.4 |

### Delegated choices
How the MIME type travels through the port (a new parameter, or a typed file record) · the probe step's sizes and
timeouts.

### Notes
- C5(a) is checked by the reviewer by reading; it is the grounding of every WebP row.

### Unit test commands
`cargo test -p psm-core --lib upload_name illustrations` · `cargo test -p psm-testkit --test suite illustrator::
p12_shopify_adapter:: p64_publish_speed_and_visibility:: p01_storage_identity::` · `cd apps/desktop && npx vitest run
src/features/settings src/features/form` · `npm run typecheck` · `cargo clippy --workspace --all-targets -- -D
warnings`

## Unit 2 — Partition, confirmation, frozen list, upload, update, missing field, details-only, changed after publish

**Unit id:** `ID4·U2` · **Rows:** ID4·C6–C12 · **Changes app files:** yes

### Goal
PB.1, PB.3–PB.6 in the publish service; the confirmation line in the popover.

### Read first
Master plan §5 PB · `publish.rs` (`preview`, `confirm`, `upload`, `update_details`, the condition-photo path as the
pattern) · `crates/testkit/tests/suite/{p13_publish_runs.rs, p14_publish_update.rs, h4_details_only_publish.rs,
a10_arrival_and_published_changes.rs}` · `PublishPopover.tsx`.

### Files
New: `crates/testkit/tests/suite/illustrator/id4_publish.rs`, `apps/desktop/src/features/publish/__tests__/
id4_publish_line.test.tsx`. Edited: `crates/core/src/{services/publish.rs, domain/publish.rs, mechanisms/
illustrations.rs, ports/store.rs}`, `crates/infra/src/sqlite/` (link rows, frozen column), `crates/research/src/
illustrator/` (the A10 change on a new `webp_sha` of a published session, PB.6), `apps/desktop/src/features/publish/
PublishPopover.tsx`, the header publish count, bindings. Guide: `docs/guide/02_architecture.md` §Publish (drawings),
`docs/guide/04_change_impact.md` (row: "the drawings field" → mapping, health, publish, Shopify settings).

### Core mechanisms (the only functions with unit tests)
`mechanisms::illustrations::{sendable, not_checked}`.

### Ordered tasks
1. Partition (PB.1); preview counts; confirm freezes (PB.3).
2. Upload (PB.4) after the condition photos, also for details-only items.
3. Update (PB.5) beside the damage report, readback verification; nothing on an empty list.
4. Missing field path (PB.2): drawings skipped, the notification sentence.
5. Changed after publish (PB.6).
6. Popover line "Dimension drawings n sent · m not checked, not sent" with "Check" (opens the session's strip); the
   header count adds the drawings ("6 + 2 + 1").
7. Tests; guide.

### Criteria (7 criteria, 18 rows)
Boundary: the App (testkit) with the fake shop, publishing a session whose illustrations are set up through the
illustrator API with fakes (ID2's seams), unless the row says otherwise.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID4·C6(a) | `sendable` / `not_checked` (pure) | every state × approved × `needs_approval` (8 × 2 × 2) | true exactly per PB.1; `needs_points` never sendable; `needs_check` sendable only when approved | PB.1, HD2 |
| ID4·C7(a) | `publish_preview` | Front `to_check` approved, Side `needs_check` not approved, `needs_approval` on | `drawings_sent` 1, `drawings_not_checked` 1 | PB.3, M-DI5 |
| ID4·C7(b) | `publish_preview` | `needs_approval` off; Front `to_check` not approved; Side `needs_check` not approved | sent 1 (Front), not checked 1 (Side: needs check is never sent without Approve) | PB.1, HD2 |
| ID4·C7(c) | popover (Vitest) | the preview of C7(a) | the line "Dimension drawings 1 sent · 1 not checked, not sent" with "Check"; the header count "6 + 2 + 1" for 6 main, 2 condition, 1 drawing | 08D §10 [rule design] |
| ID4·C8(a) | `publish_confirm` | views Front, Side, Back in guide order; Front and Back approved `to_check`, Side `needs_check` | `frozen_illustrations` = [Front, Back] with their `webp_sha` | PB.3 |
| ID4·C9(a) | upload | C8(a) | two staged uploads named `<sku>-dim-01-…webp` and `<sku>-dim-03-…webp` (`image/webp`), two `file_create_many` files, links `ready` with role `attribute:custom.test_illustration_drawings` | PB.4 |
| ID4·C9(b) | resume | the run killed once Front's link is `ready` and before Back is staged; resumed | no second staging of the first; the second uploaded once; one value written | PB.4, H4 |
| ID4·C9(c) | details-only (remote item, 10H) | a remote item's session with one approved drawing | the drawing uploaded and written; no photo staged | PB.4, 08D §10 |
| ID4·C10(a) | update | C9(a) | the fake shop's `custom.test_illustration_drawings` = the two file ids in order Front, Back; the readback equals it; the damage report value is unchanged | PB.5, M-DI5 |
| ID4·C10(b) | update | publish again with nothing changed | no new upload, no metafield write (value equal to the readback) | PB.5, H4 |
| ID4·C10(c) | update | a session with no sendable drawing, the shop holding an earlier list | nothing written (the list stays) | PB.5, 08D §10 |
| ID4·C10(d) | readback mismatch | the fake shop answers a different list on readback | the item ends with an `AttributeVerification` naming the drawings key | PB.5 |
| ID4·C11(a) | missing field | the key set, not found in the shop | photos, details and the damage report published; drawings not uploaded; the notification says "Dimension drawings were not published: Dimension drawings field `custom.test_illustration_drawings` not found in the shop" | PB.2, 08D §10 |
| ID4·C11(b) | key empty | no key | no drawing uploaded; no message | PB.2 |
| ID4·C12(a) | changed after publish | after C10(a), the width changes (a redraw with a new `webp_sha`) | the session shows "Changed after publishing" (one A10 change, kind `app`) | PB.6 |
| ID4·C12(b) | republish | then publish | Front uploaded under a new stem; the list = [new Front id, Back id] | PB.6, 08D §10 |
| ID4·C12(c) | unapproved later | Front unapproved after publish, then publish | Front not sent; Back still approved → the list = [Back id]; with Back unapproved too, nothing is written and the shop keeps its list | PB.1, PB.5 |
| ID4·C12(d) | condition photos | every run above | condition-photo uploads and the damage report requests identical to a run without drawings (`p14_publish_update` passes unchanged) | 08D §10 (unchanged) |

### Delegated choices
Where the drawings step sits inside `upload` (after condition photos) · the notification's exact punctuation beyond
the sentence above.

### Notes
- C12(c): with a non-empty sendable list the field is replaced by that list (08D §10 "the next publish replaces the
  files"); only an empty list leaves it as it is.

### Unit test commands
`cargo test -p psm-core --lib illustrations` · `cargo test -p psm-testkit --test suite illustrator::
p13_publish_runs:: p14_publish_update:: h4_details_only_publish:: a10_arrival_and_published_changes::` · `cd
apps/desktop && npx vitest run src/features/publish` · `npm run typecheck` · `cargo clippy --workspace --all-targets
-- -D warnings`

## Closing gate (once, after the last unit; replaces the template's closing gate)
One command after the other: `cd apps/desktop && npm run build` · `cargo test --workspace` · `cargo clippy --workspace
--all-targets -- -D warnings` · `cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`.

## Review mode
The reviewer reads the units in order, reads SV-8, and runs, once: `cargo test -p psm-testkit --test suite
illustrator:: p12_shopify_adapter:: p13_publish_runs:: p14_publish_update:: p64_publish_speed_and_visibility::` · `cd
apps/desktop && npx vitest run src/features/publish src/features/settings` · clippy, fmt. The implementer's full-suite
stamp stands. Only B1–B4 block. Also check, by reading: a `needs_check` drawing can only be frozen when approved; an
empty frozen list never writes; the probe printed no secret and the ledger is clean. Notes go to
`docs/implementation/backlog_illustrator/ID4_publish.md`.

## Manual try-out (the narrative is built from this)
On a test product only. In Shopify admin, a file-list field for products named, for trying,
`custom.test_illustration_drawings` (the build's probe made and removed one; make your own to try).
1. Settings → Shopify: type that key; the pill says "Found".
2. In a session with a drawn chair, approve Front; leave Side unchecked.
3. Publish: the confirmation says "Dimension drawings 1 sent · 1 not checked, not sent".
4. In Shopify admin the product's field holds Front's drawing (a WebP file).
5. Change the width: the session says "Changed after publishing"; publish again: the field holds the new drawing.
6. Approve Side and publish: both drawings, in view order.
7. Delete the test field and the test product afterwards.

## Review log
- 2026-12-07 orchestrator (environment, before the run): if task 1's live probe cannot reach the shop from the
  session (no network, Keychain refused or prompting, no token), **do not BLOCK**: record SV-8 in
  `shopify_admin.md` as "not captured in the session (environment) — orchestrator runs it on the host", build the
  rest on the 08D assumption that a file-list field takes a WebP uploaded as an image, and finish with STATE: DONE.
  Never create, change or delete a metafield definition (see SV-8 above).
- 2026-12-07 orchestrator (lesson from ID3): when a row depends on which DTO field holds a value, the test fixture must
  use the field the engine actually fills; read the engine's producer before writing the fixture.
- 2026-12-07 orchestrator: SV-8 reads the existing `custom.test_illustration_drawings` definition and never creates or deletes a definition (it is the owner's test field, 08D §15 item 4).
- 2026-12-07 orchestrator (environment): `id1_clearing::id1_c2b_vision_cutout` fails **inside the Codex sandbox only**
  ("failed to load ANE model"); it passes on the host. An implementer or fix session records that one failure as
  environmental in its stamp and **does not BLOCK** on it; the reviewer runs it on the host. A git `index.lock`
  refusal is also environmental: leave the changes uncommitted, say so, and finish with STATE: DONE.
- 2026-12-07 implementer (claude, implement r1). **Built:** U1: the `sv8` probe step (not run to the end, see
  below); `AttributeGroup::Dimensions` (not a form step; `isFormStep` hides it in the form); the adapter maps the
  drawings key (`list.file_reference`) to `media_list` / `dimensions` and keeps it out of `attributes_read`; health
  `dimension_drawings_field_missing` / `_not_file_list`; `dimension_drawings_field_status` + the Settings → Shopify
  pill; `UploadFormat` and `staged_uploads_create_as` (JPEG requests unchanged); `matches_as`, `illustration_stem`;
  `illustration_links` + `publish_items.frozen_illustrations`. U2: `mechanisms::illustrations::{sendable,
  not_checked}`; preview counts, frozen list at confirm, per-drawing WebP upload after the condition photos (and for
  details-only items), the file-list write beside the damage report with readback verification, the missing-field
  notification, PB.6 in `research::store::put_illustration`, the popover line with Check and "Publish 6 + 2 + 1".
  **SV-8:** `~/.psm_shopify.env` names a store without `custom.test_illustration_drawings`; the step stopped at its
  first read, created nothing; recorded in `shopify_admin.md` as not captured (environment); C5(a) stays open until
  the host run. **Assumptions:** sentences without backticks (condition-field precedent); counts and the frozen list
  whenever a key is set (the missing-field notification needs the frozen list), 0 without a key; the stem uses the
  item's folder key (as photo stems do); NN = index in the item type's guide order; a drawing without a WebP is never
  sent and counts as not checked when its state is one of the three; drawings upload one after the other (the C9(b)
  resume point); the drawings do not count in the photo progress total; `needs_approval` defaults to on when the
  slot cannot be read. **Deviations:** files outside the listed perimeter: `crates/integrations/src/lib.rs`
  (adapter key builder, `PublishDrawings` wiring), `crates/research/src/store.rs` (PB.6; the plan named
  `research/src/illustrator/`), `infra/sqlite/session_delete.rs` (links go with their illustrations),
  `features/form/StepTabs.tsx` + its new test, `features/settings/DrawingsFieldPill.tsx`; no header count exists, so
  "6 + 2 + 1" is the popover's Publish button.
- 2026-12-07 reviewer (opus, review r1). **Verdict APPROVED_WITH_NOTES.** Gate: Tracker IMPLEMENTED, both
  checkpoints in `git log`. **Perimeter:** `git show --stat` of `3395e63` (23 paths) and `937ff80` (17 paths) equals the
  handoff's Files changed; the out-of-plan paths are the declared deviations. **Checks (host, run once):** suite
  `-- illustrator:: p12_shopify_adapter:: p13_publish_runs:: p14_publish_update:: p64_publish_speed_and_visibility::`
  189 passed / 0 failed (includes `id1_clearing::id1_c2b_vision_cutout`, green on the host); vitest
  `src/features/publish src/features/settings` 213 passed; clippy `-D warnings` and `fmt --check` clean. The
  implementer's full-suite stamp stands. **Verified correct by reading:** PB.1 `sendable` / `not_checked` match the
  contract over all 8×2×2 cases (a `needs_check` drawing is sendable only when approved, so it can be frozen only when
  approved; `needs_points` never); preview counts and the frozen list in guide order (position, then id); WebP staging
  through the adapter (`image/webp`, `<stem>.webp`, JPEG path byte-identical); one-at-a-time drawing upload with
  `illustration_links` per (illustration, sha) and MC-11 adoption after a crash (H4); the drawings write beside the
  damage report, only when the readback differs, verified by its own file-list readback, and **an empty frozen list
  never writes** (`!ids.is_empty()` guard; C10(c), C12(c)); the drawings key excluded from `attributes_read` and from
  form writes; missing/not-file-list field → drawings skipped, everything else published, notification quotes the
  health sentence; PB.6 in `put_illustration` (one `app` change on a published session per new `webp_sha`). Every row
  but C5(a) has a test at its boundary that fails on a wrong outcome. H1–H8 hold (frozen at confirm; link table holds
  the platform ids; commands thin). **Probe:** `sv8` is not in `all`, issues no definition mutation, and its one
  capture holds no token or shop domain. **C5(a) open:** SV-8 was not captured, and the host's `~/.psm_shopify.env`
  names another store than the one holding the test field, so a host rerun stops the same way → owner card. Notes:
  `docs/implementation/backlog_illustrator/ID4_publish.md` (7).
- 2026-12-07 orchestrator: **owner card 1 answered "a"** under the owner's overnight delegation. The orchestrator ran
  SV-8 through the owner's Shopify connector on the store that holds `custom.test_illustration_drawings` (steps 1–6
  and 8; no definition touched; all test records deleted): WebP staged as `image/webp`, PUT 200, `fileCreate` IMAGE →
  READY `image/webp`, file-list value accepted and read back, CDN keeps transparency (WebP and PNG). Evidence in
  `docs/intention/evidence/shopify_admin.md` §SV-8. **ID4·C5(a) closed.** Lesson: never send the staged target's
  `acl` as `x-goog-acl` (unsigned → 400).
