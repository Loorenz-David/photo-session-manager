---
plan: SC3_finders_and_methods
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# SC3 — Finders and methods: implement r1

## What was built
- **Roller kinds.** A studio set can have kinds of roller to remove ("Violet roller", 60 mm). Each kind has a role
  (`roller`, the only one for now), the finders it uses in order (`colour`, `shape`, `location`), their settings (hue
  band and least saturation, an outline, a location radius), an acceptance threshold (0.8) and a revision that goes up
  by one on every save. Commands `roller_kind_create`, `roller_kind_save`, `roller_kind_remove`; `studio_get` lists
  them; each change sends `studio_changed`.
- **Finding rollers** on a photo's analysis picture and Subject mask: the colour finder (connected patches of the
  kind's colour in the lower part of the piece) and the shape finder (the kind's outline matched under each foot of
  the piece). `location` is not a finder but a gate: a found roller must sit within the radius of one of the piece's
  contact points.
- **Acceptance**, as pure functions: merging overlapping finds of one kind (IoU ≥ 0.3), ordering by foot point, the
  location gate, the threshold, and the **untrusted mask** rule (orchestrator note, owner N16): when the Subject mask
  touches two or more sides of the frame or covers under 2 % of it, the gate is skipped and rollers are still
  accepted.
- **Mark roller**: `cleanup_mark_roller(photo, kind, box)` stores a box on that one photo; `cleanup_unmark` removes
  it. A mark counts as an accepted roller (confidence 1, finder `mark`, no gate).
- **The surrounding-floor method** (`surround@1`): usable when the floor around the roller is plain enough (texture ≤
  `studio.surround.max_texture`, 0.015); it rebuilds the roller's area from a smooth surface fitted to the floor
  around it plus matched noise, seeded, touching nothing outside the area. `choose_method` takes the first usable
  method in the set's order; none → `no_method`. `studio_set_methods(order)` stores the order and refuses unknown or
  repeated names and the reserved `plate`.
- **A shot's clean-up preset** `{rollers, set_extension, margins}` on template shots, a set's changes and added shots,
  stored as JSON, set by `template_container_cleanup_set`, `template_rule_shot_cleanup_set`,
  `template_rule_added_shot_cleanup_set`; absent = all on, no margins; margins above 0.5 refused.
- Nothing is applied to a photo's rendering yet (SC4). Guide: `02_architecture.md` §Studio clean-up paragraph,
  `04_change_impact.md` row "a studio finder or method" (bump its `version()` and `DEVELOP_ENGINE_VERSION`, PC-5).

## Tests → criterion rows
| Row | Test | Shape matches the row? |
|---|---|---|
| SC3·C1(a) | `apps/desktop/src-tauri/src/ne_tests.rs` `sc3::sc3_c1a_roller_kind_create_then_save` (Tauri IPC) | yes: role, threshold 0.8, rev 1 then 2, `studio_changed` 1 then 2, band read back by `studio_get` |
| SC3·C2 rows 1–4 | `psm-core` `mechanisms::studio_cleanup::tests::mc_sr9_iou_030_of_one_kind_merges`, `…_iou_029_of_one_kind_stays_two`, `…_different_kinds_never_merge`, `…_results_are_ordered_by_foot_point_x_then_y` | yes, one test per row; exact IoU asserted on the fixture |
| SC3·C3 rows 1–3 | `mc_sr9_location_gate_radius_and_absence` | yes (29 passes, 31 fails, 500 px away without `location` passes) |
| SC3·C3 rows 4–5 | `mc_sr9_threshold_is_inclusive_at_080` | yes |
| SC3·C3 row 6 | `mc_sr9_a_mark_skips_the_gate` | yes, and the same candidate as a found one is refused |
| SC3·C4(a) | `native::sc3_finders::sc3_c4a_colour_finder_finds_two_violet_rollers` | yes: 2 candidates, IoU ≥ 0.8, confidence ≥ 0.8, foot on the roller's base row |
| SC3·C4(b) | `sc3_c4b_no_rollers_and_a_violet_cushion_give_nothing_accepted` | yes: none; every cushion candidate fails the gate and is not accepted |
| SC3·C4(c) | `sc3_c4c_shape_finder_matches_the_outline_under_each_foot` | yes: 2 ≥ 0.8 with IoU ≥ 0.8; none without rollers |
| SC3·C4(d) (orchestrator note N16) | `sc3_c4d_an_untrusted_mask_still_accepts_a_violet_roller` | yes: `mask_untrusted = true` on a close-up touching 3 sides; the roller is accepted, and refused when the gate applies |
| SC3·C5 rows 1–2 | `psm-infra` `imaging::studio::methods::tests::mc_sr9_choose_method_surround_on_plain_and_textured_floors` | yes: `surround@1`; `None` |
| SC3·C5 rows 3–4 | `mc_sr9_first_available_in_order_wins`, `mc_sr9_order_decides_between_available_methods` | yes: `m2@1`; `m1@1` |
| SC3·C6(a) | `ne_tests.rs` `sc3::sc3_c6a_studio_set_methods_refuses_plate_repeats_and_unknown_names` | yes: new set `["surround"]`; three refusals `invalid_data` with nothing written or announced; then stored (rev 2) |
| SC3·C6(b) | `mc_sr9_surround_rebuilds_a_plain_floor_inside_the_region_only`, `mc_sr9_surround_is_unavailable_on_wood_grain` | yes: available, mean within 1 % per channel, every pixel outside bit-equal; unavailable |
| SC3·C6(c) | `mc_nd11_surround_noise_follows_the_seed` | yes: equal seeds bit-equal, another seed differs |
| SC3·C7(a) | `sc3_c7a_mark_roller_marks_one_photo_only` | yes: stored JSON on photo 1, no row on photo 2, unmark → `[]` |
| SC3·C8(a) | `sc3_c8a_shot_cleanup_preset_round_trips_and_follows` | yes (at the service the template commands call): stored and read back equal; a rule change leaves the shot's preset; an unedited shot is `None` = all on |
| SC3·C8(b) | `sc3_c8b_a_margin_above_half_is_refused` | yes: `invalid_data`, nothing stored |

Every test in the phase's test files maps to a row above. Task 6 (the role branch) has no row; it is
`RemovableRole::shifts_and_shadows()`. No red baseline was captured by this session: the first r1 session wrote code
and tests together and its log is gone, so I do not claim one.

## Assumptions
- Colour finder: patches grown through pixels within 10° of the band at half the least saturation, searched in the
  lower 35 % of the piece's box; confidence = share of the patch inside the band itself.
- Shape finder: the outline is slid under each foot; score = overlap over union in a slightly widened window; the best
  placement per foot is reported from 0.7 up.
- Contact points: the lowest points of the stretches of the piece's lower outline that sit lower than their
  neighbours (cut at jumps over 0.5 % of the long edge).
- A kind that lists `location` without a radius accepts nothing through the gate.
- Floor texture: luminance minus a local box mean, standard deviation over the ring 3 % of the long edge wide; a ring
  under 16 floor pixels counts as unusable.
- Surround fill: second-order surface per colour channel plus seeded Gaussian noise of the ring's own spread.
- Regions are stored as run-length rows at analysis size; Mark roller boxes as fractions 0…1 of the photo.
- Untrusted mask: 2 or more frame sides touched, or under 2 % coverage; settings `studio.mask.untrusted_sides`,
  `studio.mask.min_coverage`.
- Saving a kind without a threshold keeps its threshold.
- The orchestrator note's extra row is named `SC3·C4(d)`.

## Deviations
- Files outside the plan's list (perimeter rule, compiler-required or registry-required):
  `crates/core/src/mechanisms/template.rs`, `crates/core/src/services/template_rules.rs`,
  `crates/core/src/services/phone_view.rs`, `crates/core/src/ports/store.rs` (the `cleanup` field and its store
  method); 18 suite files given `cleanup: None` by construction (`cr7`, `cr8` ×2, `cr10`, `cr11` ×2, `cr16`, `cr20`,
  `cr22`, `lv2` ×3, `ne6_pinning`, `ne12_source`, `t1`–`t4`); `p01_storage_identity.rs` and `cr32_query_plans.rs` (new
  tables and columns, master plan §3); `apps/desktop/src-tauri/src/ne_tests.rs` (Tauri rows, master plan §4.9).
- `crates/infra/src/settings_file.rs` (in the Files list) is unchanged: the settings live in core `StudioSettings`.
- This session (r1, second half) changed only lint fixes: `crates/infra/src/imaging/studio/{finders.rs, methods.rs}`
  (a type alias; iterator loops; `is_multiple_of`), no behaviour change.

## Files changed
Phase perimeter (WIP `542b9c25` + this checkpoint):
`apps/desktop/src-tauri/src/commands/{studio.rs, templates.rs}`, `apps/desktop/src-tauri/src/{lib.rs, ne_tests.rs}`,
`apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/services/{bindings.ts, studio.ts, templates.ts}`,
`crates/core/src/domain/{studio.rs, template.rs}`, `crates/core/src/mechanisms/{studio_cleanup.rs, template.rs}`,
`crates/core/src/ports/{store.rs, studio.rs}`, `crates/core/src/services/{phone_view.rs, studio.rs, template_rules.rs,
templates.rs}`, `crates/infra/src/imaging/studio/{finders.rs, methods.rs, mod.rs}`, `crates/infra/src/sqlite/{ensure.rs,
store.rs, studio.rs}`, `crates/integrations/src/studio/mod.rs`, `crates/testkit/tests/suite/native/{mod.rs,
sc3_finders.rs, ne6_pinning.rs, ne12_source.rs}`, `crates/testkit/tests/suite/{cr7_frame_position, cr8_rules_in_session,
cr8_template_rules, cr10_set_orders, cr11_all_fields, cr11_comparisons, cr16_quick_framing, cr20_split_reframe,
cr22_instant_commands, cr32_query_plans, lv2_current_shot, lv2_phone_http, lv2_phone_ops, p01_storage_identity,
t1_templates, t2_template_placement, t3_template_hand, t4_template_retake_shift}.rs`, `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`, `docs/implementation/plans/SC3_finders_and_methods.md` (Tracker line, Review log),
this handoff.
This session's own changes: `crates/infra/src/imaging/studio/{finders.rs, methods.rs}`, the plan file, this handoff.
No files were touched by mutation probes (flow.md: no mutation regime).

## Checkpoint SHA
WIP of the first half: `542b9c25`. This session's checkpoint: `afa0fcfd` (`CHECKPOINT (not approved):
SC3_finders_and_methods implement r1`: the lint fixes and the plan file; this handoff is left for the runner to commit,
as for SC2).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | 5,237 passed, 46 failed. The tool moved this run to the background after 10 min. All 46 failures are in the known camera-module load flake (`p48`, `p49`, `p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`, `p63`; SC2's stamp records the same flake) and `ucn_settings_log` (fails when cargo runs in the background, master plan §7.7). All 22 SC3 tests passed; the tree was unchanged afterwards (bindings up to date) |
| `cargo test -p psm-testkit --test suite -- <the 11 failing modules>` (foreground) | 118 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: 4 lint errors in `finders.rs` / `methods.rs`; after the fix: exit 0 |
| `cargo fmt --all -- --check` | exit 0 (after formatting the fix) |
| `cargo test -p psm-infra studio`; `cargo test -p psm-testkit --test suite -- native::sc3_finders::` (after the lint fix) | 4 passed; 7 passed |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 371 files, 2,544 tests passed |

## Manual try-out
Nothing shows on screen yet. In Terminal, at the repository folder:
1. `cargo test -p psm-testkit --test suite -- native::sc3_finders::`: 7 lines, each `ok` (finders on drawn scenes, the
   close-up, Mark roller, the shot clean-up preset).
2. `cargo test -p psm-infra studio`: 4 lines `ok` (the surrounding-floor method on a plain and a wood-grain floor).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
