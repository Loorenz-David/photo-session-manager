---
plan: ID4_publish
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: OWNER_DECISIONS_PENDING
date: 2026-12-07
actor: opus (pipeline-reviewer)
---
# Review — ID4_publish, round 1

Gate: the plan's Tracker read `IMPLEMENTED`. Both checkpoints, U1 `3395e63ae5038dd686e0bb5d2affeb2feb0ed8ce` and U2
`937ff8001bd316deb0561a885af45d83ae70c315`, are in `git log`. I followed flow.md, which wins over the doctrine here:
no mutation probes, no tester ledger, and only B1–B4 block. I did not edit any production code.

## Verified correct

**Perimeter.** `git show --stat` of U1 lists 23 paths and U2 lists 17. Both match the handoff's "Files changed"
exactly. The paths outside the plan's list are the declared deviations: `integrations/src/lib.rs` (wiring),
`research/src/store.rs` (PB.6), `infra/sqlite/session_delete.rs`, `StepTabs.tsx` with its test, `DrawingsFieldPill.tsx`
and `p01_storage_identity.rs`. Each one is needed by a row. U2 left no uncommitted production change.

**Checks (run once on the host, one cargo command at a time).**
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- illustrator:: p12_shopify_adapter:: p13_publish_runs:: p14_publish_update:: p64_publish_speed_and_visibility::` | 189 passed, 0 failed (55 s). This includes `id1_clearing::id1_c2b_vision_cutout`, which is green on the host, as the Review log asked. |
| `cd apps/desktop && npx vitest run src/features/publish src/features/settings` | 213 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |

The implementer's full-suite stamp stands (2983 Rust, 1341 UI, build and typecheck all exit 0). Note: the plan writes
its multi-filter commands without `--`, and cargo refuses that form. I ran them with `--`, as the implementer did.

**Rows: production code read first, then its test.**
- **C1(a)–(c).** `core_definition` maps the drawings key as `list.file_reference` → `media_list`, group `dimensions`,
  writable by access. The damage report stays `condition`. `custom.other_files` stays `reference` and read-only. A
  text-typed key maps as text in `details`. `parse("dimensions")` works, and `ALL` still holds only the three form
  steps. The tests go through the real `ShopifyAdapter` over `FakeTransport` and assert each field.
- **C1(d).** `isFormStep` filters the tab list. The core form iterates `AttributeGroup::ALL`, so the group never
  reaches a real layout anyway. The Vitest renders `FormDialog` with a `dimensions` group, then asserts that no
  Dimensions tab exists and that no step shows the field.
- **C2(a)–(c).** `check_integration` clears, then sets `dimension_drawings_field_missing` or `_not_file_list` from the
  stored definitions, and sets nothing when the key is empty or the field is found. The tests go through
  `App::health_check` with the fake shop and assert the exact code, ok flag and sentence. They also cover the fixed
  case and the emptied key.
- **C3(a)–(d).** `staged_uploads_create_as` sends `image/webp`, `<stem>.webp` and `IMAGE`. The JPEG path is the old
  code with the format defaulting to JPEG, and `p12` and `p64` pass unchanged. `matches_as` accepts the plain and
  uuid-v4 `.webp` forms and refuses `.jpg`. `illustration_stem` gives `VF-2310-dim-01-abcdef012345`.
- **C4(a)–(b).** `dimension_drawings_field_status` returns all four values from the stored definitions, and `Unset`
  when there is no integration. The pill's text is asserted exactly for each status, with no pill for `unset`.
- **C5(b).** `illustration_links` and `publish_items.frozen_illustrations` exist after two opens, and they are in
  p01's table list.
- **C6(a).** `sendable` and `not_checked` equal PB.1 over all 8 × 2 × 2 cases, and the unit test checks the named
  cases separately. A `needs_check` drawing is sendable only when approved, so **a `needs_check` drawing can only be
  frozen when approved** (Review mode check). `needs_points` is never sendable.
- **C7(a)–(c).** Preview counts come from real ID2 drawings: the fake image edit, the check fixture and the tampered
  answer giving `needs_check`, with approval on and off. The popover line, the Check button that navigates to the
  real `#/session/<id>` route, and "Publish 6 + 2 + 1" are asserted exactly.
- **C8(a).** The frozen list holds [Front, Back] with their real `webp_sha`, in guide order. The store orders by
  position, then id.
- **C9(a)–(c).** The test asserts two WebP stagings named `<sku>-dim-01-…` and `-03-…`, two `file_create`s, and two
  `ready` links with role `attribute:custom.test_illustration_drawings`. In C9(b), a hook panics on the next staging
  once Front is `ready`. After `kill_and_restart`, Front is staged once and Back once, with one write and the list in
  order. The upload code adopts a file created before a crash, the MC-11 pattern (H4). In C9(c), a details-only item
  stages no JPEG and sends its drawing.
- **C10(a)–(d).** `update_details` writes the link ids in frozen order, and only when the readback differs. It
  verifies them through `file_list_readback` for the drawings key, separately from the condition readback. On a
  mismatch the item fails with `attribute_verification: custom.test_illustration_drawings`. **An empty frozen list
  never writes** (the `!ids.is_empty()` guard; Review mode check). C10(c) seeds an earlier shop list, which stays
  untouched with zero writes.
- **C11(a)–(b).** A missing field skips the drawings (`drawings_key()` requires a stored `media_list`). Photos,
  details and the damage report still publish, and the notification text is asserted exactly. With no key, nothing
  is counted, frozen or staged, and the notification is plain "Published".
- **C12(a)–(d).** `put_illustration` records one `app` session change for each new `webp_sha` on a published session,
  and the session becomes dirty. A republish stages Front under a new stem, so the list is [new Front, Back].
  Unapproving Front gives [Back], and unapproving Back too writes nothing and the shop keeps its list. Condition-photo
  stagings and damage-report writes are the same with and without a drawings key, and `p14` passes unchanged.

Every row except C5(a) has a test at its boundary that would fail on a wrong outcome. No test asserts call counts of
internal collaborators. The over-engineering test finds nothing to flag.

**Assumptions (handoff 1–10).** None contradicts 08D §10, 09A MC-24 or PB:
- 2–10 are recorded in plain words in the narrative.
- 1 (SV-8 not captured) follows the orchestrator's environment note and is the subject of the owner card.

**Hard constraints.**
- H1: drawings are frozen at the recorded confirmation and only frozen ones are sent.
- H2, H3, H5: not touched. The WebP is the engine's, and publish only reads the file.
- H4: links per (illustration, sha), adoption after a crash, and a readback-gated write. C9(b) and C10(b) prove it.
- H6: without commerce or a key, nothing changes.
- H7: shop ids live only in the `illustration_links` link table. Core speaks of a "file list", a "key" and an
  `UploadFormat`.
- H8: `dimension_drawings_field_status` and the DTO fields are thin.

No test calls Shopify, OpenAI or Capture One.

**Probe and SV-8 (read).**
- The `sv8` step is not part of `all`.
- It issues no `metafieldDefinition*` mutation. It reads the definition before and after.
- It ledgers each id and cleans up the value, the files and its own product.
- Its one capture (`target/shopify_probe/captures/sv8_definition_read.json`, untracked) holds no token, secret or
  shop domain.
- The ledger is clean: no entries.

The SV-8 section in `shopify_admin.md` honestly says "not captured" and lists what a host run will record.

**Guide.** `02_architecture.md` §Publish and `04_change_impact.md` (the drawings-field row) are updated for this
change.

## Findings
None blocking (no B1–B4).

**C5(a), open but not blocking.** The SV-8 capture is the row's whole content, and it is missing. The orchestrator's
pre-run Review log note says not to block on the probe's environment and to build on the 08D assumption. A fix cycle
could not close it either. I checked the host's credentials file, counting matches on the domain line only and
printing nothing: it does not name `68c5b4-6a.myshopify.com`, the store 08D §15 (4) created the test field in. So "the
orchestrator runs it on the host" stops at the same first read. Closing the row needs the owner (card 1).

## Notes written to backlog
Seven notes, in `docs/implementation/backlog_illustrator/ID4_publish.md` (the plan's and master plan's named path for
this track):
1. SV-8 cannot be captured with the host's credentials either.
2. The confirmation counts drawings as "sent" even when the shop lacks the field.
3. The "header count" became the Publish button's label.
4. The plan's multi-filter cargo commands need `--` (a planner lesson).
5. Details-only drawings depend on illustrations made after archiving, and no test covers real clearing followed by
   a new drawing.
6. C12(d) compares by counts, because photo stems are random.
7. Drawing files are keyed by (illustration, sha), not by field.

## Write perimeter of this session
- `docs/implementation/plans/ID4_publish.md`: the Tracker line, set to APPROVED, and one Review log entry appended.
- `docs/implementation/narratives/ID4_publish.md` (new).
- `docs/implementation/backlog_illustrator/ID4_publish.md` (new).
- This handoff.

There were no code edits and no probes against production code. The only things this session built and ran were
cargo and vitest test runs. No commits (the runner commits).

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card 1 — The live WebP check needs the store that has the test field**

*What happened.* Before relying on WebP, the build was meant to send one test drawing to a real store: upload it,
attach it to the test field `custom.test_illustration_drawings`, read it back, then delete everything. That field was
created on 6 December in the store `68c5b4-6a.myshopify.com`. The app's credentials file on this Mac
(`~/.psm_shopify.env`) points to a different store, where that field does not exist. The check stopped at its first
read and created nothing. Running it again on this Mac will stop the same way.

*Why it matters.* Everything else is built and tested against a fake shop. The only open question is whether Shopify
accepts a `.webp` file through this path. It very likely does, because Shopify takes WebP images. The project's rule
is to record that once from the real shop before relying on it.

*Options.*
- **a)** Point the credentials file at `68c5b4-6a.myshopify.com` for one run, then run
  `cargo run -p psm-integrations --example shopify_probe -- sv8` (or ask the orchestrator to run it). It fills in the
  evidence and deletes its test product and files. It never touches the field itself.
- **b)** Allow a test file-list field named `custom.test_illustration_drawings` in the store the credentials point
  to. You create it, or you allow the build to create it. Then run the same command.
- **c)** Accept WebP without the recorded check, and treat step 4 of "Try it yourself" as the proof.

*Recommendation:* **a**. It is one run, needs no new field, and cleans up after itself.
