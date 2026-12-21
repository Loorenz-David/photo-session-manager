---
plan: NE14_readiness_and_redevelop
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: opus
---

# Fix 1 for NE14_readiness_and_redevelop (round 2)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1). Passed.

## Finding → what changed → files

**F1 (B4) `p01_storage_identity::c1a` red.** Added `develop_measures` (`id, kind, ms, at`) to the expected
table and column list. This is a list entry only. The schema is unchanged.
→ `crates/testkit/tests/suite/p01_storage_identity.rs`

**F2 (B4) `cr32_query_plans` red (8 tests).**
- `develop_measures` is classified GROWING ("a row per native render and failure, the newest 5 000 of each kind").
- `newest_native_camera` no longer joins `photos` and sorts every develop row by `p.created_at`. It is now
  `SELECT raw_info FROM photo_develop WHERE raw_info IS NOT NULL ORDER BY photo_id DESC LIMIT 1`. This walks
  photo_develop's primary key newest first (`photo_id` = `photos.id`, which is assigned in creation order) and
  stops at the first row with RAW facts. There is no sort and no join.
- The plan still reads `SCAN photo_develop`, because no existing index holds `raw_info`, and the judge flags any
  `SCAN` of a growing table, even a walk that stops early. `photos` has no `created_at` index, so walking `photos`
  newest first would be a `SCAN photos` too. As the correction allows when no index-backed form exists, the
  statement is in ALLOWED with a reason (Report). It follows the existing NE12 Health entry, which is also a walk
  that stops at its first match.
- The per-kind cap delete (F3) is index-backed: `SEARCH … USING INTEGER PRIMARY KEY` plus a `SEARCH … USING
  COVERING INDEX develop_measures_kind_at (kind=?)` subquery.
- The report's read of every kept measure (`SELECT kind,ms,at FROM develop_measures ORDER BY id`) is a whole-table
  read by design (M-ND1 counts, M-ND4's newest 200). It is in ALLOWED as a Report, bounded by the per-kind cap.
  See Divergences.
→ `crates/infra/src/sqlite/develop.rs`, `crates/testkit/tests/suite/cr32_query_plans.rs`

**F3 (B1) the shared 5,000 cap drops failures and arrivals.** The cap now applies per kind:
`DELETE FROM develop_measures WHERE id IN (SELECT id FROM develop_measures WHERE kind=?1 ORDER BY at DESC,id DESC
LIMIT -1 OFFSET 5000)`. Each kind keeps its newest 5,000. "Newest" means by the time it was recorded, then by id,
which is the order of the existing `(kind, at)` index. New boundary row
`c1c_a_failure_stays_counted_after_more_than_5000_interactive_renders`: one `develop_failed` is recorded through
`ReadinessService::record`, then 5,001 `interactive` measures through the store. The test asserts
`readiness.get().nd1.failed == 1`. Under the old shared cap the failure row is the oldest of 5,002 rows and would
be deleted, so the result would be 0.
→ `crates/infra/src/sqlite/develop.rs`, `crates/testkit/tests/suite/native/ne14_readiness.rs`

**F4 (B2) the C2(c) "19 values" case could not fail on a missing floor.** The `truncate(19)` case is replaced with
a fresh set:
- 20 `arrival_preview` × 1000, 20 `interactive` × 150 and 20 `output` × 3000 → `nd4.passed` is true.
- Removing one arrival (19 left, p95 1000) → false.

Every p95 passes, so only the ≥ 20 floor can make the second assert false.
→ `crates/core/src/services/readiness.rs` (`#[cfg(test)]` module only)

## Divergences
- **F2, ALLOWED entries in `cr32_query_plans.rs`.** The finding's file list said "classification only". With the
  table classified GROWING, the report's whole-table read of `develop_measures` becomes a SCAN finding. The two
  index-backed alternatives were worse:
  - reading per kind would hard-code the PC-9 kind vocabulary in infra and silently drop any future kind;
  - adding an index would need `ensure.rs`, which the finding does not allow.

  The read is a total over every kept row shown on purpose, which is exactly `AllowKind::Report`, and F3 bounds it
  to 5,000 rows per kind. For `newest_native_camera` the correction itself allows an ALLOWED entry when no
  index-backed form exists, and none does with the current indexes (reasons above). Both entries are live
  (`c1b` green).
- **Guide.** `docs/guide/02_architecture.md` said "keeps the newest 5,000 render observations". F3 makes that
  stale, so the line now says "of each kind". This follows the CLAUDE.md / flow §7A rule to keep the guide current
  in the same change. It is one phrase.

## Files changed
- `crates/infra/src/sqlite/develop.rs` (per-kind cap; `newest_native_camera` query)
- `crates/core/src/services/readiness.rs` (`#[cfg(test)]` only: `c2c_p95_threshold_and_sample_floor`)
- `crates/testkit/tests/suite/p01_storage_identity.rs` (expected table list)
- `crates/testkit/tests/suite/cr32_query_plans.rs` (GROWING classification; two ALLOWED entries)
- `crates/testkit/tests/suite/native/ne14_readiness.rs` (new row `c1c_a_failure_stays_counted_after_more_than_5000_interactive_renders`)
- `docs/guide/02_architecture.md` (one phrase: per kind)
- `docs/implementation/plans/NE14_readiness_and_redevelop.md` (Tracker line; Review log entry)
- This handoff (committed by the runner).

There are no mutation-probe files and no archgraph delta.

## Checkpoint SHA
`44e42c21`. Holds the seven paths above, not this handoff.

## Stamp
Run one after the other in the sandbox, on the fixed tree:
- `cargo test -p psm-testkit --test suite cr32_query_plans::`: 22/22 ok
- `cargo test -p psm-testkit --test suite p01_storage_identity::`: 20/20 ok
- `cargo test -p psm-core readiness`: 4/4 ok
- `cargo test -p psm-testkit --test suite native::ne14_readiness::`: 12/12 ok
- `cargo test -p psm-core`: 354 ok
- `cargo test -p psm-infra`: 21 ok
- `cargo test -p psm-testkit --test suite native::`: 150 ok (42.6 s)
- `cargo clippy --workspace --all-targets -- -D warnings`: clean
- `cargo fmt --all -- --check`: clean
- `npm run typecheck` (apps/desktop): clean

I did not run the full suite. The fix touches two develop-store statements that only the readiness service uses,
and the test lists. The UI is untouched.

## Assumptions
- "Newest" for the per-kind cap is by `at` then `id`, the order of the existing `(kind, at)` index. It differs from
  id order only if the clock steps backwards.
- "Most recent photo" for M-ND2 is the highest `photo_id` with RAW facts. Photo ids are assigned at row creation,
  so this is the same order as `created_at` except under a clock step.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
