---
plan: SC5_evening_and_set_extension
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude-opus (runner fallback; the phase was built by codex gpt-6-sol in the same round)
---

# SC5 implement r1

This round ran in two sessions. Codex (gpt-6-sol) built the whole phase and committed it as `f5ef787b`. It
then reported BLOCKED because its sandbox could not run the Core Image engine tests (`CIContext` returned NULL).
Next, the runner's Claude fallback (this session) checked that build against the criteria and amendments v2,
added the missing L30 test, ran the full closing gate on the dev Mac outside the sandbox, and fixed the two
regressions the gate found. The Core Image tests pass here: `psm-apple-engine --test engine` ran 30 tests, all passed.

## What was built
- **Even background.** The background is evened while the photo keeps its own grain, exposure, white balance and
  cast shadow. This is a flat-field division: frame × (reference-white Y ÷ fitted floor surface). The pixels it
  changes are the background outside the Subject mask dilated by 0.5 % of the long edge, plus the rebuilt roller
  regions and the vacated strip (N17). The set remembers the **Even background** switch, and a photo can override
  it (`cleanup_set_evening`); clearing the override makes the photo follow the switch again. The reference white
  is a stored linear RGB value per set (default 0.9 neutral).
- **Shadow ratio.** The ratio is computed at decision time for every decided photo. Its denominator is a robust
  second-order surface fitted to the floor; the wide plate is not used. It is stored as a checked 16-bit PNG
  whose hash is part of the decisions.
- **The set's outline.** When a wide plate arrives, the white set is found on it automatically. A person can
  replace that outline with their own polygon. Each set-level change (outline, reference white) moves the set's
  revision; the switch itself does not, because it reaches the decision key through effective evening.
- **Set extension.** When the wide plate registers to the photo, the outline is carried into the photo. Stands
  and walls outside it are replaced by the set's continuation: the nearby floor continued along the fitted
  surface, plus grain seeded from the render key. The piece is never touched. If registration fails, or the
  registered plate has no outline yet, the photo gets *Check* with `set_region_unknown`. A set without a wide
  plate records no reason.
- **Audit and commands.** The audit covers both operations through a separate `background_zone`. The Tauri
  commands, generated TS bindings, `studio.ts` service calls and the architecture guide are updated. There is
  no screen UI in this phase.

## Tests → criterion rows
SC5 behaviour tests are in `crates/testkit/tests/suite/native/sc5_evening.rs`; the unit tests are named per row.

| Row | Test | Result |
|---|---|---|
| C1(a) | `pixels::sc5_tests::sc5_c1a_fitted_shadow_ratio_rejects_cast_shadow_and_clamps_bright_patch` (unit; includes the L20 bright patch → 1.2) | ok |
| C1(b) | `sc5_c1b_shadow_words_do_not_depend_on_wide_plate` | ok |
| C2(a) | `sc5_c2a_evened_floor_and_shadow_follow_exposure` (flatness ≤ 2 %, shadow 0.7 × ref ± 3 %, `applied`, +1 EV doubles ± 3 %) | ok |
| C2(a) L30 | `sc5_c2a_rebuilt_rollers_are_evened_with_the_floor` (**added this session**): two violet rollers removed on a floor at linear 0.7, Even background on → rebuilt roller pixels within 3 % of the evened open floor; `applied` | ok |
| C2(b) | `sc5_c2b_switch_off_keeps_the_10k_bytes` (no roller → byte-identical to clean-up off); the roller case (L18) stays covered by the unchanged SC4 tests, which pass | ok |
| C2(c) | `sc5_c2c_piece_pixels_remain_exact` | ok |
| C3(a)–(e) | `sc5_c3a_…`, `sc5_c3b_…`, `sc5_c3c_…`, `sc5_c3d_…`, `sc5_c3e_clearing_override_follows_switch` | ok |
| C3(f) | `sc5_c3f_switch_survives_restart` | ok |
| C4(a) | `set_region::tests::sc5_c4a_white_connected_set_excludes_stand_and_grey_wall` (unit) | ok |
| C4(b) | `sc5_c4b_person_outline_replaces_automatic`, `sc5_c4b_reference_white_is_a_validated_set_revision` (L27) | ok |
| C5(a) | `sc5_c5a_set_continues_over_stand_and_wall` | ok |
| C5(b) | `sc5_c5b_shot_preset_disables_extension` | ok |
| C5(c) | `sc5_c5c_seed_follows_render_key_without_redeciding` | ok |
| C6(a) | `sc5_c6a_unregistered_outline_is_check` | ok |
| C6(b) | `sc5_c6b_no_plate_has_no_set_region_reason` | ok |
| C7(a) | `sc5_c7a_dilation_band_is_outside_the_audit_zone` | ok |

## Assumptions
- **Shadow fit.** One robust step: fit, drop samples whose ratio is below 0.9, refit once. The σ = 4 px blur is
  applied to the ratio. The quadratic fit and the continuation are the first method versions.
- **Automatic set finding.** A pixel belongs to the set when its linear luminance is ≥ 0.55, its channel span is
  ≤ 0.10, and it is connected to the bottom floor. The result is one polygon. A self-crossing hand polygon is
  accepted, and scanline fill decides its interior.
- **Carry and continuation.** The outline is carried through the registration homography and rasterised by
  scanlines. The continuation is a rowwise continuation of the nearest in-set floor along the fitted surface,
  plus grain seeded from the render key. Its shadow is carried from the boundary and applied only where S < 1.
- **Reference white and keys.** The reference white is stored as a linear RGB triple. The set switch does not
  bump the set revision (L4); effective evening is part of the decision key. Re-finding an identical automatic
  outline does not bump the revision again.
- **C2(a) +1 EV case.** It uses a darker scene with reference white 0.4, so the doubled value stays below the
  16-bit ceiling.
- **Fake sharpening offset (this session).** The SC5 exact-white tests set the photo's sharpening radius to its
  minimum (10). The fake engine adds every non-colour integer control to the output as an offset, and the
  default radius (100) adds 0.024 linear. At the minimum the offset is 0.0024.
- **L30 test scene (this session).** The test uses a uniform floor at linear 0.7, darker than the 0.9 reference
  white. A floor that falls off from 0.9 to 0.6 across a 1280-px table made the shift's strip report
  `no_method`, so that phase could not apply at all. The test measures the roller pixels on the outer side of
  each leg. The inner side lies in the shift's strip; in SC5's lit-floor scenes the fake Subject mask is the
  piece colour only (L16), so the strip's rebuild samples violet roller pixels from the analysis rendition.
  That is a fixture artefact; real Subject masks include the rollers, as SC4's scenes do.

## Deviations
- `crates/apple-engine/src/lib.rs`: `DEVELOP_ENGINE_VERSION` 3 → 4, as PC-5 requires (Codex).
  `crates/infra/src/sqlite/ensure.rs`: the `photo_cleanup.even_override` migration (Codex). Both files are
  outside the original list.
- `crates/testkit/tests/suite/native/sc4_decisions.rs`: the approved SC4·C7(a) fixture now uses a shot preset
  with set extension off (L5; Codex).
- **This session:** `crates/testkit/tests/suite/p01_storage_identity.rs`. The approved schema-registry test
  `c1a_open_creates_all_domain_columns` now lists the new `photo_cleanup.even_override` column; it failed
  without it. The file is outside the plan's list, and the change is a direct consequence of the
  required migration.
- **This session:** `crates/testkit/src/fake_develop.rs`. The Codex run had made the fake ignore the default
  sharpening radius in its output offset. That broke the approved
  `native::ne16_perspective::ne16_c7b_the_subject_mask_follows_the_perspective_in_outputs` deterministically
  (123 vs the 126 it needs). I restored the fake's original offset rule; SC5's tests now use the
  minimum-sharpening helper instead. The fake's other SC5 additions (`lit_floor`, `set_with_surroundings`,
  `textured` for lit floors) stay.
- An architecture-graph batch from the Codex session added three SC5 nodes and two edges. The tool reported
  `evidence-file-missing` for every relative path, so those anchors are unreliable. That state lives outside
  git; I did not touch it.

## Files changed
Declared write perimeter, both sessions.
- Codex (`f5ef787b`):
  - `apps/desktop/src-tauri/src/commands/studio.rs`
  - `apps/desktop/src-tauri/src/lib.rs`
  - `apps/desktop/src/lib/query/readGuard.ts`
  - `apps/desktop/src/services/bindings.ts`
  - `apps/desktop/src/services/studio.ts`
  - `crates/apple-engine/src/lib.rs`
  - `crates/core/src/domain/studio.rs`
  - `crates/core/src/mechanisms/studio_cleanup.rs`
  - `crates/core/src/ports/studio.rs`
  - `crates/core/src/services/studio.rs`
  - `crates/infra/src/imaging/studio/mod.rs`
  - `crates/infra/src/imaging/studio/pixels.rs`
  - `crates/infra/src/imaging/studio/set_region.rs` (new)
  - `crates/infra/src/media_store.rs`
  - `crates/infra/src/sqlite/ensure.rs`
  - `crates/infra/src/sqlite/studio.rs`
  - `crates/integrations/src/develop/mod.rs`
  - `crates/integrations/src/studio/mod.rs`
  - `crates/testkit/src/fake_develop.rs`
  - `crates/testkit/tests/suite/native/mod.rs`
  - `crates/testkit/tests/suite/native/ne2_lane.rs`
  - `crates/testkit/tests/suite/native/sc4_decisions.rs`
  - `crates/testkit/tests/suite/native/sc5_evening.rs` (new)
  - `docs/guide/02_architecture.md`
  - `docs/implementation/plans/SC5_evening_and_set_extension.md` (Tracker line + Review log)
- This session (`25c66062`, `4d041ec8`):
  - `crates/testkit/tests/suite/native/sc5_evening.rs`
  - `crates/testkit/tests/suite/p01_storage_identity.rs`
  - `crates/testkit/src/fake_develop.rs`
  - `docs/implementation/plans/SC5_evening_and_set_extension.md` (Review log)
- This handoff is left for the runner's commit.

## Checkpoint SHA
1. `f5ef787b`: CHECKPOINT (not approved): SC5_evening_and_set_extension implement r1 (Codex build).
2. `25c66062`: … implement r1 (continued: L30 test, fake offset restored, schema test).
3. `4d041ec8`: … implement r1 (review log).

The plan has no units.

## Stamp
Run on the dev Mac, outside the sandbox, at `25c66062`'s tree unless noted.

| Command | Result |
|---|---|
| `cargo test --workspace --no-fail-fast` (once) | `psm-apple-engine` engine 30/30, `psm-core` 396, `psm-desktop` 203, `psm-illustrate` engine 169, `psm-infra` 31, `psm-integrations` 202, `psm-research` 360 + 803, research tool 37. The suite: 3,004 passed, 67 failed, run on the tree before this session's fixes. |
| The 67, sorted | 1 real: `p01_storage_identity::c1a` (schema list) → fixed. 1 real: `native::ne16_perspective::ne16_c7b` (fake offset) → fixed. 65 camera/timing tests that fail only under full parallel load: p46, p48, p49, p50, p51b, p53, p54, p55, p57, p60, p63, `ucn_settings_log`, `manager::mg7_row::mg7_c6a` (a 60 ms vs 199 ms timing comparison). |
| Re-runs of the failing files | `cargo test -p psm-testkit --test suite -- native:: p01_storage_identity:: manager::mg7_row::` → 263 passed, 0 failed. Each camera module alone (p46 25, p48 32, p49 21, p50 22, p51b 4, p53 7, p54 6, p55 3, p57 8, p60 8, p63 4, ucn_settings_log 3) → all passed. |
| `cargo test -p psm-testkit --test suite -- native::sc5_evening::` | 19 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 371 files, 2,544 tests passed |

Pre-existing: the camera/timing tests fail under the full parallel run and pass alone. Earlier phases show the
same pattern (the Codex stamp saw 73 of them).

## Manual try-out
1. `cargo test -p psm-testkit --test suite -- native::sc5_evening::`: all 19 lines end `ok`.
2. There is nothing on screen yet. The switch, override, outline and reference white are service commands
   (`studio_set_even_background`, `cleanup_set_evening`, `studio_set_outline`, `studio_set_reference_white`);
   the screens come in later phases (SC6, SC8).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
