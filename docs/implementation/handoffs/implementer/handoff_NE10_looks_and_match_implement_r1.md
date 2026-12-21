---
plan: NE10_looks_and_match
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: codex
---
# Handoff — NE10 Looks and Match to reference, implement r1

## What was built
- **Looks behind Settings.** The photographer can:
  - list looks, each with where it is used: template shots ("Chair · Front"), rule shots ("template · rule · shot"), the Settings main/condition look, and how many photos carry it;
  - create a look, optionally starting from another look's layers;
  - rename a look (no new revision);
  - save changes, which makes a new immutable revision, re-resolves the photos that follow the look, and announces `LooksChanged` once;
  - duplicate a look ("<name> copy");
  - remove a look. A look still in use is refused with `look_in_use`; an unused look is soft-removed.
- **The look of a template shot** is set through the template commands: `template_container_look_set`, `template_rule_shot_look_set` (with an `inherit` flag) and `template_rule_added_shot_look_set`. Settings gained `development.main_look` and `condition_look`. Each slot refuses a look that is unknown or removed. A look set on a shot is stamped on the next arrival.
- **Reference photo.** A look can hold a reference photo. `look_get` asks the develop lane for the reference's Before (no look) and After (look + matched) as visible_preview renders and announces both.
- **Match to reference (MC-ND17).**
  1. Choose an approved picture of the reference photo.
  2. The app renders X (the look without `matched`), checks the frame proportion (1 %), and resizes both pictures to 384 px.
  3. It fits ten terms per channel over the pixels that are flat in both pictures.
  4. It stores the fit as a new revision with its record: the look revision, the RAW hash and the picture's sha256.
  - The state reads none, fitted, or fitted on an earlier version. Clear match removes the fit.
  - Too few usable pixels, or colours that cannot be told apart, give `invalid_data`. A different frame gives `not_same_photo`.
- **Frontend plumbing:**
  - `services/looks.ts`
  - template look setters
  - query keys and reads
  - bridge invalidation on `LooksChanged`
  - read-guard entries
  - regenerated bindings

## Tests → criterion rows
| Row | Test |
|---|---|
| C1 | `ne_tests::ne10::ne10_c1a_looks_list_says_where_a_look_is_used`, `ne10_c1b_look_save_makes_a_revision_announces_once_and_re_resolves_followers`, `ne10_c1c_rename_makes_no_revision_and_duplicate_copies_layers_and_matched` |
| C2 | `ne10_c2a_a_used_look_is_not_removed_an_unused_one_is` |
| C3 | `ne10_c3a_the_shot_look_set_through_the_command_stamps_the_next_arrival`, `ne10_c3b_settings_refuse_a_main_look_that_does_not_exist` |
| C4 | `psm-core match_look::ne10_c4a_…known_polynomial_is_fitted_back`, `ne10_c4b_…edge_moved_by_two_pixels_is_left_out`, `ne10_c4c_…fewer_than_thirty_usable_pixels_is_refused` (+ `mc_nd17_apply_matched_evaluates_the_terms_and_clamps`) |
| C5 | `testkit suite native::ne10_looks::ne10_c5a`, `ne10_c5b`, `ne10_c5c` |
| C6 | `native::ne10_looks::ne10_c6a` (same engine requests and render keys after kill and restart) |
| C7 | `ne10_c7a_look_get_asks_the_lane_for_before_and_after_and_announces_both` (a durable background request queued first is served after both previews) |

## Assumptions
- The `where_used` wire shape is `{places:[{kind,label}], photos}`. `kind` is one of template_shot, rule_shot or settings.
- `look_create.from` is a look id. Its layers are copied; its `matched` is not.
- A look with `matched` but no fit record reads as `fitted`.
- A duplicate keeps `matched` and the fit record (rev 1 if the original was fitted). The reference photo is not copied.
- Before and After are durable visible_preview lane requests.
- X is rendered with `render_now` at VisiblePreview. Y is resized to X's 384-px size.
- The flat-pixel rule (3×3 neighbourhood within 0.1) applies to both X and Y.
- Accepted picture files are whatever the `image` crate decodes (JPEG, PNG, TIFF…).
- Template shots and settings refuse an unknown or removed look with `invalid_data`. Writes to a removed look give `not_found`.
- Look names are trimmed, non-empty and at most 60 characters (`invalid_value` otherwise).
- The fit record is stored inside the `matched` column as `{"coefficients":[…],"fit":{…}}`, and plain arrays are still read. The domain and schema files are outside the perimeter.

## Deviations
- `crates/infra/src/imaging/mod.rs`: new `read_approved`. Decoding needs `image`, which the desktop crate has only as a dev-dependency, and decoding belongs in infra.
- `apps/desktop/src-tauri/src/commands/mod.rs`: registers `looks`.
- `crates/testkit/tests/suite/cr32_query_plans.rs`: two ALLOWED list scans, the looks list and the distinct baseline camera keys.
- The closing gate's `cargo test --workspace` ran as two commands (testkit, then the rest) because of the 10-minute foreground limit.

## Notes for review
- **Pre-existing:** serde_json is built without `float_roundtrip`, so stored f64 values (matched, baseline matrix) can read back up to 1 ULP off. C6 still matches exactly before and after a restart. Suggested for the backlog.
- **Flaky under full-suite load:** `lv2_c28b`, `p60 c4b`, `p63 c1a`, `p63 c3a` and `ucn_settings_log` ×3 (the known "Bad file descriptor" issue, §7.7). Re-running their files alone gave 25/25 passed.

## Files changed
**New:**
- `crates/core/src/mechanisms/match_look.rs`
- `apps/desktop/src-tauri/src/commands/looks.rs`
- `apps/desktop/src/services/looks.ts`
- `crates/testkit/tests/suite/native/ne10_looks.rs`

**Modified:**
- `crates/core/src/{error.rs, mechanisms/mod.rs, ports/develop.rs, services/develop.rs, services/looks.rs}`
- `crates/infra/src/{imaging/mod.rs, sqlite/develop.rs}`
- `apps/desktop/src-tauri/src/{commands/mod.rs, commands/settings.rs, commands/templates.rs, lib.rs, ne_tests.rs}`
- `apps/desktop/src/lib/query/{bridge.ts, keys.ts, readGuard.ts, reads.ts}`
- `apps/desktop/src/services/{bindings.ts, templates.ts}`
- `crates/testkit/tests/suite/{cr32_query_plans.rs, native/mod.rs}`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/NE10_looks_and_match.md` (Tracker line + Review log)

**Plus this handoff.** No database migrations. No archgraph state.

## Checkpoint SHA
`7cd35551`

## Stamp
| Command | Result |
|---|---|
| `npm run build` (apps/desktop) | ok |
| `cargo test -p psm-testkit --no-fail-fast` | 2946 passed, 7 failed (flaky); their files re-run alone 25/25 passed |
| `cargo test --workspace --no-fail-fast --exclude psm-testkit` | all passed (core 347, desktop 191, integrations 202, engines 29/169/803, others) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean (after fixing five lints in `match_look.rs` and one in `sqlite/develop.rs`; affected tests re-run green) |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` | clean |
| `npm test` | 357 files, 2484 tests passed |

## Manual try-out
- `cargo test -p psm-testkit --test suite -- native::ne10_looks::` is the Match to reference end to end. It fits a known colour transform back within 0.02, refuses a different frame and survives a restart.
- `cargo test -p psm-desktop ne10` runs the looks commands.
- There is no screen in this phase. The Looks screen comes later.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
