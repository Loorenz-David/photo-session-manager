---
plan: DS1_drawn_at
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-24
actor: opus
---

# DS1_drawn_at review, round 1

**Gate.** Tracker `IMPLEMENTED`; checkpoint `3cbd41ef` exists. Passed.

**Perimeter.** `git show --stat 3cbd41ef` = the 25 paths the handoff declares, no extra or missing path. Two paths the
plan's list names were not touched: `crates/testkit/tests/suite/p01_storage_identity.rs` (master plan §4.4 says this
test names the new step) and `sheet/fixtures.rs` (the fixtures are written inline instead). The first one is why B4-1
below fails.

## Verified correct

Each item was checked by reading the production code and its test, and by running the test.

- **Storage (C1(a), C1(b)).** `ensure_drawn_at_columns` adds `drawn_at TEXT` to the three tables only when it is
  missing, so it is idempotent. It runs after `ensure_guide_set_tables`. `guide.rs` reads and writes the column in
  `read`, `replace`, `set_read` and `set_replace`. The C1(b) test drops the column and opens the store twice. It then
  checks that there is exactly one column and that no view is confirmed.
- **Set override (C2(a), C2(b)).** `effective` applies a set's `drawn_at` only when it is present. `marked` shows such a
  view as Changed. `set_view_drawn_at_set(None)` clears the set's value, so the view follows the Original again.
  `set_view_update` now keeps a stored set `drawn_at` when the set changes the view's shot. The tests check both
  orders: change the shot then the Drawn at, and the reverse.
- **Size (C3).** `view_size` returns `NotSet` when nothing is confirmed, when a side is empty, or when a key is not in
  the effective guide (PC-3). Per side it adds the unrounded centimetres and rounds once with `f64::round` (half away
  from zero) (L3). A valid count of 0 wins over any stored entries (L4). A side whose total is 0 or less is `Missing`
  (L2). `Missing` lists the keys in dimension order, each once. The legacy `{value, unit}` value is converted with the
  definition's `unit_lengths_dmm`. All seven cases of the row and the L2, L3 and L4 additions are asserted with exact
  values.
- **Active session's set (C4).** `for_session` returns the set's effective guide. When the set leaves `extensions` out,
  the view is `NotSet`; after `set_restore` it is sized again (2700 × 750).
- **Scale groups (C5).** `extended` is a horizontal side that is a sum or holds a list key (§32B 4). Only sized views
  are counted, and a group with no sized view is left out. The order is main, extended, then details in guide order
  (L5). The test asserts exact `view_ids`, widest and tallest for the sideboard, the round table and an extending table
  with a detail view.
- **Seen from above (C6).** The view's vertical key set must equal the horizontal key set of another *exported* view,
  compared by key. A round table's top view matches through its front view; the front and side heights never match.
  Front plus top alone gives false; adding a side gives true.
- **Suggestion (C7, C7(b)).** Step 1 takes `extent` lines (largest value, otherwise a sum line before a plain one, then
  line order). Step 2 takes outside, straight, non-`parts` lines (largest value, otherwise line order). Step 3, on the
  vertical axis only, takes the first other view whose confirmed and measurable vertical side, or else its step 1–2
  answer, passes `is_height`. This matches PC-5 (L6–L8). PC-4 holds: the active item counts only when its type is the
  type shown. `drawn_at_view` returns the stored value even when it is stale, plus `sizable`, `reason` and
  `follows_original`, as L9 says. The C7(b) test covers all four cases.
- **Rename and import (C8(a), C8(b)).** Renaming an Original dimension re-keys `drawn_at` in the Original view table and
  in the type's set change and set view tables, in the same transaction. Renaming a set's own dimension changes only
  that set (L1). The C8(a) test covers both. `replace` rejects a key that is not in the guide (L11). `guide-show` leaves
  out a Drawn at that cannot be measured. Importing an old file clears the confirmation. The guide tool test
  `ds1_c8b` passes.
- **Commands and bindings.** The two writes go through `guide_save`, and the read goes through `guide` (READ).
  `GuideViewDto.drawn_at` is `#[specta(optional)]` (L13). The read-guard lists the read and both writes in the right
  classes, and `w1_writer_command_tests` lists the commands. No TypeScript copy of the size rules exists.
- **Checks I ran.** Phase suite `sheet::` 7/7. `drawing_size` and `dimension_guide` core unit tests 24/24.
  `illustrator::ic2_sets::` 27/27. `psm-research-tool --test tool` 38/38. Clippy (`-D warnings`) on the five touched
  crates is clean. `cargo fmt --check`, `npm run typecheck`, the `src/lib/query` UI tests (7 files) and
  `psm-desktop --lib w1_writer` all pass.
- **Assumptions.** None of the five contradicts the intention. "The active item counts only for its own type" is PC-4
  word for word. "Existing views stay unconfirmed" is §32B point 7. The other three are within the delegated choices.
- **Hard constraints.** H1–H8 hold. The commands are thin (H8). Nothing is written outside the app (H1). The schema
  step is idempotent (H4). See note 6 for H7.

## Findings

### B4-1: the suite is red; DS1 breaks three older test files (6 tests)
- **route:** production
- **What is wrong.** I ran `cargo test -p psm-testkit --test suite` and then reran the failures one module at a time.
  Six failures come from this change:
  - `p01_storage_identity::c1a_open_creates_all_domain_columns` expects `dimension_guide_views`,
    `dimension_guide_set_views` and `dimension_guide_set_changes` without `drawn_at`.
  - `illustrator::id2_guide::id2_c1a_fresh_and_second_open_keep_six_tables` has the same exact list of view columns.
  - `cr32_query_plans::cr32_c1a`, `c2a`, `c2d` and `c2e` fail because two new statements in
    `crates/infra/src/sqlite/guide.rs::dimension_field` are not explained and not listed:
    `SELECT rowid,drawn_at FROM {table} WHERE drawn_at IS NOT NULL AND {scope}` and
    `UPDATE {table} SET drawn_at=?2 WHERE rowid=?1`.

  The handoff's stamp names only the IC2 assertion as caused by DS1, so its full-suite claim is contradicted. The other
  104 failures in the full run are the camera-process modules that the handoff marks SANDBOX-ONLY, plus
  `mg7_c6a_publish_never_waits_on_manager`, a timing test that missed its limit while the whole suite was running. The
  re-runs I did all passed: `p45`, `ucn_settings_log` and `mg7_row` as modules. Those are not DS1 findings.
- **Authority.** flow.md §5 B4. master_plan_sheet §4.4 ("`p01_storage_identity` names them") and §3 "Declared
  re-derivations". The plan's file list names `p01_storage_identity.rs`.
- **Correction.**
  - Add `drawn_at` in the actual column position to the three tables' lists in `p01_storage_identity.rs`. Do the same
    for the views list in `illustrator/id2_guide.rs`, and give each list a short comment naming DS1 /
    `ensure_drawn_at_columns`.
  - For CR32, choose one of two ways. Either list the two statements in `cr32_query_plans.rs` with the reason (the
    table and scope come from a fixed list of three tables, so the caller fixes the statement), or write the rename as
    fixed statements per table, which the check can explain.
  - List the re-derived expectations in the fix handoff (old → new, §4.4).
- **Files the fix may touch:** `crates/testkit/tests/suite/p01_storage_identity.rs`,
  `crates/testkit/tests/suite/illustrator/id2_guide.rs`, `crates/testkit/tests/suite/cr32_query_plans.rs`,
  `crates/infra/src/sqlite/guide.rs` (only if the fixed-statements route is chosen).
- **Re-run:** `cargo test -p psm-testkit --test suite -- p01_storage_identity:: illustrator::id2_guide:: cr32_query_plans:: sheet::`.

No B1, B2 or B3 finding.

## Notes written to backlog
1. `guide.rs::read` and `set_read` (view rows) call `.expect("stored Drawn at JSON")`, so a damaged `drawn_at` value
   would crash the store read. The set-changes path returns `InvalidData` instead. The two paths should fail the same
   way.
2. The check "every Drawn at key is in the effective guide" (PC-3) is written three times: `drawing_size::measurable`
   (private), `DimensionGuideService::drawn_at_view` (`sizable`) and `research-tool` `guide-show`. PC-1 lists only
   size, filled, group and seen-from-above, so this is not blocking. Making `measurable` public and calling it would
   keep the three in step for DS2, DS6 and DS12.
3. Suppose a set has its own Drawn at and `set_view_update` is called with the Original's own shot. The change row is
   then stored with `container_id = Some(original's shot)`. If the set's Drawn at is cleared afterwards, the row stays,
   and `marked` keeps showing the view as "Changed" although it equals the Original. DS2 will show this mark.
4. The C5 test leaves out the extending table's top view, so L5's exact "main 1800/900" is not asserted; widest and
   tallest are still proved by the sideboard and the round table. The C6 "a set leaves the side view out" case is
   simulated with `container_id = None` instead of the set's effective guide. Both tests can fail on a wrong outcome.
   They are worth aligning with the shared fixtures when DS3 or DS6 adds `sheet/fixtures.rs`, which master §4.6 asks
   for and DS1 did not create.
5. `set_restore` of a view also drops the set's Drawn at (delegated choice L14–L16, "recorded"), but the handoff's
   Assumptions do not record it. It goes into the narrative at approval.
6. H7: the new core loader `DimensionGuideService::field_values` reads definitions with
   `attribute_definitions("shopify")` and `("local")`. Core already uses the `"shopify"` integration name this way
   (health, attributes, items), so this is not new. Recorded for when a second commerce adapter arrives.

## Lessons for the plans
- A phase that adds a column to a table named in `p01_storage_identity`, `id2_c1a` or `ic2_c1a` should list all three
  tests, plus `cr32_query_plans` when it adds a statement. The implementer's full-suite stamp missed two of them
  because the camera-module noise hid them. A fix handoff should quote the `FAILED` lines of the full run, grouped by
  module, and not only a summary.

## Probe declaration
I edited no production or test file. My only writes are: this handoff, the plan's tracker line and its Review log
entry, and backlog notes. Scratch output is in `/tmp/ds1_*.txt`, outside the repository. I ran the full suite twice;
no state outside the test temp dirs was changed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
