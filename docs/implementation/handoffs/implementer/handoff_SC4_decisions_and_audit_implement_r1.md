---
plan: SC4_decisions_and_audit
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# SC4 — Decisions and the audit: implement r1

(The prompt names the actor `codex`; this session ran on Claude Opus, so the tracker and this file say `opus`.)

## What was built
- **The decision key** (`mechanisms::studio_cleanup::decision_key` over `DecisionKeyInputs`): SHA-256 of the canonical
  JSON of every member of MC-SR10 §1 with L3's additions — analysis key, per-shot plate id and its analysis key
  (always null, N14), wide plate id, the set's kinds as `(id, rev)`, calibration revision, set revision, finder and
  method versions, registration thresholds, `max_texture`, the mask-trust thresholds, the marks, effective evening
  (off until SC5) and the shot's `CleanupPreset` (F8: the placed slot's container preset, else the default). A look
  change touches none of them.
- **The decisions**, made once per key by the `studio_cleanup` job after SC2's registration
  (`integrations/studio::decide_photo`), only for a native photo whose `photo_cleanup` row is enabled (L4): the
  photo's analysis rendition and Subject mask (stored once as `analysis-<key12>.png` beside the existing
  `mask-subject-<key12>.png`), the finders per kind plus the photo's marks, merge, gate, acceptance, `choose_method`
  per region, `gap_per_foot` per roller, `column_shift` in full-resolution pixels (L10), the band under the piece, the
  strip's method, the zone, the contact shadow parameters (density 0: no calibration yet), the status (F7, first
  match). Then the **after-arrival run** (L6, F9): one full-resolution `develop` on the lane thread, the pixels, the
  audit (a failure adds `outside_zone`); then the decision file `derived/<pk2>/<pk>/cleanup-<key12>.json` (one JSON
  `Decisions`) and the row (`cleanup_decided`: eleven new `photo_cleanup` columns `decision_key`, `result_hash`,
  `status`, `reasons`, `found`, `methods`, `plate_id`, `wide_plate_id`, `calibration_rev`, `engine`, `updated_at`).
  A file that exists for the key is reused, never recomputed.
- **The render key's `cleanup`** = `PhotoCleanup::effective` (the result hash while the photo is native, enabled and
  not dropped by an audit; else `"off"`), read inside every resolve (`effective_cleanup_in`, so the stored key carries
  it), `shadow_start`, `output_start` and `interactive_spec`; Match to reference and Capture One shadow previews stay
  `"off"` (L5, F1). After deciding, the job re-resolves the photo through a new `DevelopJobHooks::refresh`; a changed
  key moves `adjusted_gen` and queues `develop_native` (the existing `commit_in` path).
- **The pixels at every render** (`DevelopRuntime::render_with_cleanup`, between `develop` and `finish`): the lane
  reads the photo's decision file and uses it only when its SHA-256 equals the spec's `studio_cleanup`, else the
  render fails (L7). `infra/imaging/studio/pixels.rs` `apply_decisions`: rebuild the regions with their methods;
  `shift_piece` moves each column of the piece and its near band down by `s(c)` (values copied, never resampled; a
  band pixel only where it lands in the zone) and the strip left behind is rebuilt by its method (pixels of the
  strip's analysis pixels that were not vacated are restored); `contact_shadow` (skipped at density 0). Previews scale
  the decisions to their size; the seed is the render key's first 8 bytes (F5). Decisions that write no pixel take
  the clean-up-off path (PC-3, no copy made). An untrusted mask withholds the mask input (L19).
- **The audit** (`audit.rs` `audit`, F4: `AuditFailure::{OutsideZone, ShiftedPiece}` with the first pixel) on the
  job's run and on every output render. At output time the uncleaned copy lives only until `finish` (L15); a failure
  finishes the uncleaned frame, marks the row `check` + `outside_zone` (`cleanup_audit_failed`, file untouched),
  re-resolves (key → `"off"`), and `NativeOutputs::output` names the file with the `"off"` key (L6).
- **`cleanup_get(photo_id)`** (Tauri; `StudioService::cleanup_get`; `services/studio.ts` `cleanupGet`, READ
  `qk.cleanup(id)` in `lib/query`, invalidated by `develop_changed`, L18): enabled, status, reasons, found regions
  (box in fractions of the frame, finders, confidence, method), summary `{rollers, rebuilt, unresolved}` (F3).
- `RemovableRole::SetMark` reserved (L8); `CheckReason::MaskUntrusted` (L2); `DevelopRuntime::set_studio_methods`
  lets a test replace the build's methods (L12).
- Guide: `02_architecture.md` §Studio clean-up (decisions vs pixels, the zone, the audit) and the lane paragraph;
  `03_rules_and_principles.md` rule "studio clean-up writes only through the zone, proven by the audit";
  `04_change_impact.md` row "a member of the clean-up decisions, or a clean-up step that writes pixels".

## Tests → criterion rows
| Row | Test | Shape matches the row? |
|---|---|---|
| SC4·C1(a) | `psm-core` `mechanisms::studio_cleanup::tests::mc_sr10_decision_key_changes_with_each_member` | yes: 16 members changed in turn (L3), 17 keys all distinct |
| SC4·C1(b) | `native::sc4_decisions::sc4_c1b_a_look_change_keeps_the_decisions_and_the_pixels_follow` | yes (L14): `save_as_look` + exposure +50, job re-queued and ticked; key, file (path, bytes, mtime) and `FakeAnalysis::calls` unchanged; rebuilt floor and floor beside change by the same factor (≤ 1 %), and the floor does brighten |
| SC4·C2(a) | `sc4_c2a_rollers_are_removed_from_the_output` | yes: one kind (two violet rollers) and two kinds (violet + green, hue 132°); no roller-colour pixel in the roller regions of each output; key carries `result_hash` (audit passed); `applied`; `methods = [surround@1, surround@1]`. Also checks each leg reaches the floor line and the strip is floor |
| SC4·C2(b) | `sc4_c2b_nothing_found_renders_as_clean_up_off` | yes: `none_found`; output byte-identical to the same photo with clean-up set off |
| SC4·C2(c) | `sc4_c2c_a_textured_floor_gives_no_method` | yes: `check`, `[no_method]`, every method `None`; output byte-identical to clean-up off (roller regions as they were, piece not shifted) |
| SC4·C3(a) | `mc_sr10_column_shift_interpolates_between_the_feet` | yes: 20, 25, 30, 20, 30, whole numbers |
| SC4·C3(b) | `psm-infra` `imaging::studio::pixels::tests::mc_sr10_shift_copies_the_piece_exactly_onto_the_floor_line` | yes: per-pixel unique pattern, rollers 20 and 30 px; every shifted pixel equals source `(x, y − s(x))`; check (ii) passes; gap to the floor line (L11: the legs' row without rollers) ≤ 2 px at each foot |
| SC4·C3(c) | `mc_sr9_a_set_mark_gives_no_foot_so_no_shift_and_no_contact_point` | yes (L8): a `SetMark` region gives no foot, so no shift and no contact point; a roller of the same region gives one |
| SC4·C3(d) | `sc4_c3d_an_untrusted_mask_rebuilds_the_roller_only` | yes (L1, L19): mask touches 2 sides; `check`, `[mask_untrusted]`; no roller colour in the region; every pixel outside the region dilated by 1 % equals clean-up off; key carries `result_hash`; a Subject layer +100 leaves the output unchanged |
| SC4·C4(a) | `mc_sr10_contact_shadow_darkens_the_floor_around_the_point` | yes: ×0.7 at the point (≤ 1e-4), > 0.99 at 3 radii, no piece pixel changes |
| SC4·C5(a) | unit: `imaging::studio::audit::tests::mc_sr10_audit_fails_one_pixel_outside_the_zone`; `TestApp`: `sc4_c5a_a_write_outside_the_zone_drops_the_clean_up` | yes (L12): a `surround@99` that writes one pixel outside; after-arrival audit fails; `check` + `[outside_zone]`; stored key's cleanup `"off"`; preview and output equal clean-up off byte for byte. Second part: decided with `surround@1`, rendered with a leaky `surround@1` → output-time drop (row, stored key, later renders `"off"`) |
| SC4·C5(b) | `mc_sr10_audit_fails_a_resampled_shift` | yes: one shifted pixel off by one fails check (ii) at that pixel |
| SC4·C6(a) | `mc_sr10_zone_is_the_dilated_regions_and_the_band` | yes (L9): 2560 wide, regions dilated by 26, band rows 1500 ..= 1556 over 800 ..= 1700, nothing else; untrusted: regions only |
| SC4·C7(a) | `sc4_c7a_no_plate_is_developed` | yes (L16): wide plate present, `applied`, `wide_plate_id` set; the preview and output make exactly 2 develop requests, all of the photo's RAW, none of the plate's |
| SC4·C7(b) | `sc4_c7b_renders_read_the_decisions_and_run_nothing` | yes (L13): analysis calls, registration `at`, file bytes + mtime, `updated_at` unchanged; preview and output keys carry the same `result_hash` |
| SC4·C8(a) | `apps/desktop/src-tauri/src/ne_tests.rs` `sc4::sc4_c8a_cleanup_get_shows_the_two_rollers` (Tauri IPC) | yes: `applied`, two regions each with `["colour"]`, confidence ≥ 0.8, `surround@1`, boxes at the rollers; summary `{2, 2, 0}`; an unknown photo is `not_found` |

No red baseline was captured: the tests were written with the code in this session.

## Assumptions
- **Decision file layout** (delegated): one JSON `Decisions` (regions, piece, band and zone as run-length `Region`s at
  analysis size; feet; `s(c)` per full-resolution column; strip method; contact shadow; status, reasons). No PNG masks
  beside it: the Subject mask is the existing `mask-subject-<key12>.png` and the analysis rendition is stored as
  `analysis-<key12>.png` (both keyed by the analysis key), read at every render, never recomputed.
- **Scaling** (delegated): a frame pixel `(x, y)` belongs to analysis pixel `(x·aw/fw, y·ah/fh)`, as SC3's
  `SurroundMethod` maps it; a preview's `s(c)` = `round(s_full(c·full_w/fw) · fw/full_w)`.
- **The band** that moves with the piece: rows `(L, L + G]` over the feet's columns, minus the piece (L = the piece's
  lowest row, G = the largest gap); its pixels move only where they land in the zone. The zone's band is MC-SR10 §3's
  `L ..= L + G + 1 %`.
- **No method** (delegated): regions with a method are still rebuilt; the piece is shifted only when every roller
  region and the strip the shift would leave have a method (the strip judged at analysis size), else no shift and
  `no_method`. With `no_method` only (no `outside_zone`) the effective clean-up stays the result hash (L4 drops only on
  `outside_zone`); such decisions write no pixel, so the output equals clean-up off.
- **The audit's uncleaned frame** (delegated): one clone of the developed frame before the zone writes; one of the two
  is dropped before `finish`.
- **The job's own run** is seeded by the decision key (its render key is not known before the result hash); renders
  use the render key (F5).
- Contact points stored in the decisions are the feet (only when the piece shifts); density 0 until SC7.
- Tests: C2(c)'s kind gates at radius 60 (the fake mask on a textured floor holds only the red piece, so the rollers'
  feet are 48 analysis px below the contact points); C1(b) uses exposure +50 (the row names no value).
- Pinned photos keep their stored recipe and key (SC6 pins the decisions); `cleanup_enable(off)` does not re-resolve
  by itself (the store cannot); tests re-resolve, SC6's `cleanup_set_enabled` should call `resolve`.

## Deviations
- Files outside the plan's list: `crates/core/src/mechanisms/develop.rs` (`canonical_sha256` made `pub(crate)` for
  `decision_key`); `crates/core/src/ports/store.rs` and `crates/infra/src/sqlite/store.rs` (`StoreTx::photo_cleanup`,
  so the effective clean-up is read inside the resolve's transaction); `crates/infra/src/imaging/studio/methods.rs`
  (`half_to_f64` / `f64_to_half` `pub(super)` for `pixels.rs`); `crates/testkit/src/develop.rs` (the stand-in's new
  `refresh` hook); `docs/guide/04_change_impact.md` (one row).
- `crates/testkit/tests/suite/native/ne2_lane.rs` (NE2·C5(b)): its "cleaned" spec carried a made-up hash; under L7 a
  render with a hash that is not the photo's decision file now fails, so the test plants a real (no-pixel) decision
  file and uses its hash. The row's assertion (each input changes key and request) is unchanged.
- `CLEANUP_OFF` is public (the lane and `NativeOutputs` compare with it).
- `StudioStore::cleanup_enable` takes `at` (it queues the photo's `studio_cleanup` job).
- `DevelopJobHooks` gains `refresh` (`DevelopService::resolve`).
- The output-time rename in `NativeOutputs::output` (L6) is not exercised by a test through an export run; C5(a)
  covers the lane's drop, the row and the stored key through `render_now`.

## Files changed
Code: `crates/core/src/{domain/studio.rs, mechanisms/develop.rs, mechanisms/studio_cleanup.rs, ports/store.rs,
ports/studio.rs, services/develop.rs, services/studio.rs}`; `crates/infra/src/{imaging/studio/mod.rs,
imaging/studio/methods.rs, imaging/studio/pixels.rs (new), imaging/studio/audit.rs (new), media_store.rs,
sqlite/ensure.rs, sqlite/store.rs, sqlite/studio.rs}`; `crates/integrations/src/{develop/jobs.rs, develop/mod.rs,
develop/render.rs, studio/mod.rs}`; `crates/testkit/src/develop.rs`; `apps/desktop/src-tauri/src/{commands/studio.rs,
lib.rs, ne_tests.rs}`; `apps/desktop/src/{services/bindings.ts (generated), services/studio.ts,
lib/query/keys.ts, lib/query/reads.ts, lib/query/bridge.ts, lib/query/readGuard.ts}`.
Tests: `crates/testkit/tests/suite/native/{mod.rs, sc4_decisions.rs (new), ne2_lane.rs}`,
`crates/testkit/tests/suite/{p01_storage_identity.rs, cr32_query_plans.rs}` (the new columns; the year seed's
`status` value).
Docs: `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`;
`docs/implementation/plans/SC4_decisions_and_audit.md` (tracker line, review log); this handoff.
Runtime state: new `photo_cleanup` columns (added by `ensure`, no migration); new derived files
`analysis-<key12>.png`, `cleanup-<key12>.json`. No archgraph delta.

## Checkpoint SHA
`fb01ac86` (`CHECKPOINT (not approved): SC4_decisions_and_audit implement r1`; every path above except this handoff,
left for the runner to commit, as for SC2 and SC3).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | 5,239 passed, 61 failed. The tool moved the run to the background after 10 min. 60 failures are the known camera-module load flake (`p46`, `p48`, `p49`, `p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`, `p63`) and `ucn_settings_log` (background cargo), as SC2/SC3 recorded; 1 was SC4's: `native::ne2_lane::ne2_c5b_each_render_input_changes_key_and_request` (see Deviations) |
| `cargo test -p psm-testkit --test suite -- <the 12 failing modules>` (foreground) | 143 passed, 0 failed |
| `cargo test -p psm-testkit --test suite native::ne2_lane::` (after the fix) | 19 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: 1 lint (`cmp_owned` in `sc4_decisions.rs`); after the fix: exit 0 |
| `cargo fmt --all -- --check` | after `cargo fmt --all` (my files only): exit 0 |
| `cargo test -p psm-testkit --test suite native::sc4_decisions::` (after lint + fmt) | 8 passed |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 371 files, 2,544 tests passed |
| (while working) `cargo test -p psm-core --lib studio_cleanup`; `cargo test -p psm-infra --lib studio`; `cargo test -p psm-desktop --lib sc4` | 22; 8; 1 passed |

## Manual try-out
1. `cargo test -p psm-testkit --test suite -- native::sc4_decisions::` — every line ends `ok` (8 tests, about 30 s).
Nothing is on screen yet (SC9).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
