---
plan: NE13_native_outputs
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: codex (this session ran on Claude Opus 5.5)
---

# NE13 · Native outputs — implement r1

## What was built
**In product terms.** A natively developed session now exports and publishes without Capture One. Each exported
photo is developed again from its RAW at full size by the app's own engine. Your framing and adjustments are applied,
and the file is saved as a JPEG with the camera's details (make, model, time taken; no location, no lens line).
Exporting the same photo again, unchanged, copies the saved file and does not develop it again. Any change to that
photo's look, framing or the export size gives a new file, so an old version is never sent. After a publish, changing
one photo makes the session "changed", and the next publish replaces that one photo only. A new look version does not
touch photos that were already published (pinned), and neither does a change on a copy of the photo in another
session. When the disk runs short, the app's helper files (subject masks) are cleared before Capture One masters, and
the mask of a published photo is kept. The message "Native outputs arrive with the next update" is gone.

**In code terms.**
- **Export.** `ExportService::start` marks each target native (`store.is_native_photo`).
  - `begin_native_target` reads `DevelopService::output_start`: the current resolved recipe, plus the output render key
    `render_key(resolved_hash, "off", Output)` (L10).
  - If the file at `OutputStore::native_path` exists, it is copied.
  - Otherwise `render_output` is queued with `native: true`.
  - Native targets never enter the master branch or the editor wait (L16). The run-start refusal is removed.
- **Job.** `render_output`'s native branch is `integrations/src/develop/render.rs::NativeOutputs`:
  - It calls `DevelopLane::render_now(photo, LanePurpose::Output, spec)`.
  - Framing: the stored composition values, or the default rect from the finished size (L11).
  - Metadata: `metadata::read_master(raw)` (L6).
  - It renders with `imaging::render::render_frame`, then commits to
    `outputs/<pk2>/<pk>/<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg`.
  - It writes the engine identity to `<output>.engine.json` and prunes older files.
  - `ExportService::native_output_ready` records the render key, the adjusted generation and the engine. The manifest
    entry gains `render_key` and `engine` (L7).
- **Renderer.** `render_frame(Finished, values, slot, format, meta, dest)` takes the engine's RGBA16 sRGB by value and
  linearises in place (L8). `render_output` and `render_frame` share one body (`render_samples`, MC-28 steps 2–8).
- **Generations (PC-4).** `DevelopService::generations` → `Generations { adjusted, rendered, retouch }` (L14).
  - For a native photo it reads the develop row; otherwise `raw_state`.
  - `ExportService::generations` delegates to it.
  - It feeds the `retouch_gens` snapshot, the manifest's `adjusted_gen` and publish's `staging_current` (L3).
  - `prepare_masters::next` skips native photos.
- **Storage.**
  - `CleanupKind::Derived` sits between `PreviewExport` and `Master`. Declaration order is removal order, so it is
    exempt from the append-only rule (commented).
  - Derived files are cleared by the budget only, under rule `budget_derived`.
  - Pinned masks (`DevelopStore::pinned_mask_rows`) are never candidates.
  - `StorageLocations.derived` added. `delete_denied`, `item_files` and `allowed_item_file` walk `derived/` (L2).
- **Fixture.** `SyntheticScene` writes an `eXIf` chunk before `IEND`: Make, Model, LensModel, DateTimeOriginal
  (`SCENE_DATE_TIME`) and a GPS IFD.
- **Guide.** `02_architecture.md` §Native development: the "Native outputs (NE13)" paragraph. `04_change_impact.md`:
  four rows (native output name, the generation reader, the MC-28 renderer, storage kinds).

## Tests → criterion rows
Module `crates/testkit/tests/suite/native/ne13_outputs.rs` passes 15/15:
`cargo test -p psm-testkit --test suite -- native::ne13_outputs::`.

| Row | Test |
|---|---|
| C1(a) | `ne13_c1a_one_output_from_the_raw_no_master` |
| C1(b) | `ne13_c1b_the_framing_is_applied_to_the_developed_pixels` |
| C1(c) | `ne13_c1c_the_raws_metadata_through_the_allowlist` |
| C2(a) | `ne13_c2a_render_frame_equals_render_output_byte_for_byte` |
| C3(a) | `ne13_c3a_two_rows_on_one_raw_output_their_own_files` |
| C3(b) | `ne13_c3b_each_change_gives_a_new_file_name` |
| C3(c) | `ne13_c3c_a_pinned_photos_output_is_unchanged_by_changes_elsewhere` |
| C4(a) | `ne13_c4a_a_persons_change_replaces_exactly_that_photo` |
| C4(b) | `ne13_c4b_a_new_look_revision_dirties_nothing_on_pinned_photos` |
| C4(c) | `ne13_c4c_a_change_on_a_copy_leaves_the_published_session_alone` |
| C5(a) | `ne13_c5a_a_stale_output_is_rendered_again_never_copied` |
| C5(b) | `ne13_c5b_export_does_not_pin` |
| C6(a) | `ne13_c6a_a_second_export_of_the_same_state_renders_nothing` |
| C7(a) | `ne13_c7a_shoot_export_and_publish_with_capture_one_failing_every_call` |
| C8(a) | `ne13_c8a_derived_files_go_before_masters_a_pinned_mask_stays` |
| Core mechanism (name) | unit `psm_infra::media_store::tests::mc_nd10_native_output_name` |
| Core mechanism (`render_frame`) | covered by C2(a) at its boundary; no separate unit test |

## Assumptions
1. **Choice 1 (where the engine identity is recorded):** a sidecar `<output>.engine.json` beside the output file.
   - It is written atomically (temp file + rename) and pruned with its jpg.
   - On a cache hit it is read back, so the manifest's `engine` is always filled.
2. **Choice 2 (L8):** `render_frame` takes `Finished` by value; Rgba8 is widened ×257. `render_output` calls the
   shared `render_samples` on its decoded RGB samples instead of making an RGBA copy, so the master path keeps its
   memory profile.
3. **Choice 3 (progress wording):** unchanged. A native output uses the existing running/done progress states.
4. A split photo renders once per slot. A job whose target file already exists does not render.
5. L11: default framing comes from the finished frame's size.
6. L15: the storage report gains no derived bytes (optional), so there is no bindings change.
7. L9's "at the scene's full size": `DevelopRequest` carries only the purpose. The fake engine renders the `Output`
   purpose at full size, so C1(a) asserts `RenderPurpose::Output` on both the develop and the finish call. The scene's
   long edge (600) exceeds the format's (300).
8. C1(b)'s "red throughout" is read as r ≥ 200 and g, b ≤ 80 for every pixel. The fake's look and JPEG leave g ≈ 51 in
   the red.
9. C4(c): the copy's change is shown by its develop row's `adjusted_gen` rising. A never-published session has no
   dirty flag to assert.

## Deviations
- **Files:** only those L15 adds (`crates/integrations/src/lib.rs`, `crates/testkit/src/fake_develop.rs`).
  `crates/core/src/ports/develop.rs` and `crates/infra/src/sqlite/develop.rs` needed no change.
- **Gate run:** the tool moved the full `cargo test --workspace` run to the background after 10 minutes, and it
  finished there.
  - 19 tests that start a child process failed with "Bad file descriptor": `p54_camera_cable_and_take_back`,
    `p55_camera_setup_polish`, `p57_camera_auto_take_back_and_run2_fixes`, `p60_take_back_and_self_healing`,
    `p63_final_check_fixes` and `ucn_settings_log` (the last is the known baseline: it fails when detached).
  - Per §4A, only those files were re-run, in the foreground: 32/32 passed.
  - No other failure.

## Files changed
Production:
- `crates/core/src/mechanisms/cleanup.rs`
- `crates/core/src/ports/images.rs`
- `crates/core/src/services/{develop,export,prepare_masters,publish,storage}.rs`
- `crates/infra/src/imaging/render.rs`
- `crates/infra/src/media_store.rs`
- `crates/integrations/src/develop/mod.rs`
- `crates/integrations/src/develop/render.rs` (new)
- `crates/integrations/src/lib.rs`
- `crates/integrations/src/render_output.rs`

Tests and fixtures:
- `crates/testkit/src/fake_develop.rs`
- `crates/testkit/tests/suite/native/mod.rs`
- `crates/testkit/tests/suite/native/ne13_outputs.rs` (new)

Docs:
- `docs/guide/02_architecture.md`
- `docs/guide/04_change_impact.md`
- `docs/implementation/plans/NE13_native_outputs.md` (Tracker line and Review log only)

This handoff is not in the checkpoint; the pipeline commits it, as for NE12. There is no tool-recorded state (no
archgraph) and no mutation-probe files.

## Checkpoint SHA
`9a033bee`: `CHECKPOINT (not approved): NE13_native_outputs — native outputs rendered from the RAW …`

## Stamp
The closing gate ran once, one command after another:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built (chunk-size warning only) |
| `cargo test --workspace --no-fail-fast` | 5145 passed, 19 failed (all detached-process spawn errors, see Deviations); the 6 failing files re-run in the foreground: 32/32 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 361 files, 2502 tests passed |

## Manual try-out
About 8 minutes, with Capture One closed and `"development": {"source": "native"}` set:
1. Open a native session, or make one. Frame one photo differently and change another's exposure.
2. **Export** the session. Files appear in the export folder within a few seconds per photo, with your framing and
   adjustments. Export again: it is near-instant, because nothing is developed again.
3. **Publish** the item to the shop. The product's photos are the native ones.
4. Change one published photo's exposure. The session shows as changed, and Publish replaces that one photo only.
5. Capture One was never opened.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
