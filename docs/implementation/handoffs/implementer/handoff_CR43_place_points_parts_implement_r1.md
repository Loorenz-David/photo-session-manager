---
plan: CR43_place_points_parts
role: implement
round: 1
state: DONE
date: 2026-12-11
actor: codex
---
# CR43 implementer handoff

## What was built
A part placed by hand now appears with its stored points while another part still needs points. Every owner-facing example and Try on line uses the field label, so Settings' crossing note and As published no longer show field keys. Place points now draws its picture, lines and handles in the same measured frame and remeasures on resize. When Done stores points but some are still missing, it stays open once on the first missing line or part and says what remains. A second Done or Cancel closes it.

## Tests → criterion rows
One boundary test per row:

| Row | Test |
|---|---|
| C1(a) | `cr43_c1a_one_stored_part_is_listed_while_another_is_missing` |
| C1(b) | `cr43_c1b_count_mismatch_still_lists_stored_part` |
| C1(c) | `cr43_c1c_reset_removes_stored_part` |
| C1(d) | `cr43_c1d_last_part_completes_line` |
| C2(a) | `cr43_c2a_crossing_uses_field_labels` |
| C2(b) | `cr43_c2b_example_sum_and_parts_use_field_labels` |
| C2(c) | `cr43_c2c_published_names_use_field_labels` |
| C3(a) | `cr43_c3a_tall_surface_draws_handles_at_clicks` |
| C3(b) | `cr43_c3b_wide_surface_draws_and_maps_stored_ends` |
| C3(c) | `cr43_c3c_wide_drawing_uses_its_own_frame` |
| C3(d) | `cr43_c3d_resize_remeasures_and_done_without_changes_closes` |
| C4(a) | `cr43_c4a_done_stays_on_first_missing_part` |
| C4(b) | `cr43_c4b_second_done_closes` |
| C4(c) | `cr43_c4c_second_done_stores_missing_part_and_closes` |
| C4(d) | `cr43_c4d_done_closes_when_nothing_missing_after_store` |
| C4(e) | `cr43_c4e_done_without_change_closes_without_read` |
| C4(f) | `cr43_c4f_cancel_after_message_closes` |
| C4(g) | `cr43_c4g_half_placed_part_keeps_its_draft` |
| C4(h) | `cr43_c4h_multiple_missing_parts_are_counted` |

Declared re-derivations: `cr38_c3b` previously expected field key `ill.width`, now expects `Width`; `id3_c23b` now answers its later read with the stored human ends, while still expecting one store and closure. `cr40_cut_at_crossings.rs` exposes `ready_table_example` to the new tests. No other existing test needed a name or Done re-derivation.

## Assumptions
The first missing line or part is the first in the service's list. A half-placed draft remains while a stored draft is dropped. A second Done closes even if points are still missing. These follow the plan's PX3 contract and §26 rule 3.

## Deviations
No product or file-perimeter deviation. The closing list's bare `npm test` failed at the repository root because there is no root `package.json`; running `npm test` in `apps/desktop` passed. The full Rust suite's eight failures are the documented macOS Vision and process-isolation failures; CR43 tests passed.

## Files changed
- `crates/research/src/illustrator/{actions.rs,place.rs,setup.rs}`
- `crates/research/tests/engine/{main.rs,cr43_place_points_parts.rs,cr38_set_view_examples.rs,cr40_cut_at_crossings.rs}`
- `apps/desktop/src/features/workspace/{PlacePoints.tsx,workspace.css}`
- `apps/desktop/src/features/workspace/__tests__/{cr43_place_points.test.tsx,id3_place_send_keep.test.tsx}`
- `docs/guide/{02_architecture.md,03_rules_and_principles.md,04_change_impact.md}`
- `docs/implementation/plans/CR43_place_points_parts.md`
- `docs/implementation/handoffs/implementer/handoff_CR43_place_points_parts_implement_r1.md`

## Checkpoint SHA
1. U1: `5b3bd6ab`
2. U2: `7d1d07c8`

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine -- cr43_ cr34_parts:: cr38_set_view_examples:: cr40_cut_at_crossings:: va3a_ va4a_ va5a_ cr39_beside_the_part::` | 159 passed |
| `cargo check --workspace` | passed |
| `cd apps/desktop && npx vitest run src/features/workspace` | 40 files, 269 tests passed |
| `cd apps/desktop && npm run typecheck` (unit) | passed |
| `cd apps/desktop && npm run build` | passed |
| `cargo test --workspace --no-fail-fast` | nonzero only for known failures: `ic4_c4c`, `ic4_c4d`, `id1_c2b` failed because Vision could not load its ANE model file; `cr18_c6a`, `cr18_c6b`, `cr18_c7b`, `cr18_c7c`, `cr18_c7f` failed in the sandbox's process-isolation area. The targeted `cargo test -p psm-testkit --test suite cr18_smooth_updates::cr18_c6a_helpers_of_an_earlier_run_are_ended_before_the_first_start -- --exact --nocapture` reproduced `assertion failed: wait_until(Duration::from_secs(1), || !alive(current.pid) && !alive(old.pid))` at `cr18_smooth_updates.rs:447`. The test's process listing uses `/bin/ps -axww -o pid=,ppid=,args=`. |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `cd apps/desktop && npm run typecheck` (closing) | passed |
| `npm test` (repository root) | ENOENT: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/package.json` does not exist |
| `cd apps/desktop && npm test` | 295 files, 2,125 tests passed |

## Manual try-out
1. On the work Mac, open the extending table session whose flat-front drawing needs points. Make the window narrow and tall and open Place points.
2. Tap Extension 1's start and end on the tabletop. The handles should land at the taps and stay there when the window is resized.
3. Click Done. The view should stay open on Extension 2 and say “Saved. Extension 2 still needs its points.”
4. Click Done again to close, then reopen. Extension 1 should be placed and offer Reset points.
5. Place Extension 2 and click Done. The drawing should leave Needs points.
6. In Settings → Dimensions → Tables → flat front extended, check that the example crossing note uses “Extensions” and “Width + Extensions,” not field keys.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
