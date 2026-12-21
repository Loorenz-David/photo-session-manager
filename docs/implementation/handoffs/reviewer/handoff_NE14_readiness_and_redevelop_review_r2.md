---
plan: NE14_readiness_and_redevelop
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# Re-review NE14_readiness_and_redevelop, round 2 (after fix 1)

**Review history.** Round 1 (`e4757529`) settled C1(a)–(c), C2(a)/(b)/(d), C3(a), C4(a)–(d), C5(a)/(b), C6(a) and
H1–H8. It raised four blocking findings: F1 and F2 (B4, red storage-identity and query-plan suites), F3 (B1, a shared
5,000-row cap drops failures) and F4 (B2, C2(c)'s floor case could not fail). This round looks only at the fix.

**Gate.** The Tracker read `IMPLEMENTED (2026-12-21, opus; fix 1: F1–F4 resolved, …)`. Checkpoint `44e42c21` exists.
Passed.

## Perimeter check
`git show --stat 44e42c21` lists 7 paths:
| Path | Allowed by | Verdict |
|---|---|---|
| `crates/testkit/tests/suite/p01_storage_identity.rs` | F1 | ok (one list entry) |
| `crates/infra/src/sqlite/develop.rs` | F2, F3 | ok |
| `crates/testkit/tests/suite/cr32_query_plans.rs` | F2 ("classification only") | GROWING entry ok. Two ALLOWED entries are a **declared divergence**, judged below |
| `crates/testkit/tests/suite/native/ne14_readiness.rs` | F3 | ok (one new row) |
| `crates/core/src/services/readiness.rs` | F4 (`#[cfg(test)]` only) | ok (the diff is inside `mod tests`) |
| `docs/guide/02_architecture.md` | declared divergence (flow §7A) | ok: one phrase, "of each kind", which F3 would otherwise make stale |
| `docs/implementation/plans/NE14_readiness_and_redevelop.md` | fix session's Tracker and log | ok |

No production or test code changed after the checkpoint (`git diff 44e42c21 HEAD -- crates apps` is empty).

**Divergence: CR32 ALLOWED entries. Sound.** (1) `SELECT kind,ms,at FROM develop_measures ORDER BY id` is the report's
read of every kept measure. That is a total shown to the user by design, which is `AllowKind::Report`, and the per-kind
cap bounds it. The alternatives (per-kind reads that hard-code the kind list in infra, or a new index in `ensure.rs`
outside the perimeter) are not better. (2) `newest_native_camera`: no index holds `raw_info`, and `photos` has no
`created_at` index, so no index-backed form exists. The F2 correction allowed an ALLOWED entry in exactly this case.
The new form has no join and no sort, and stops at the first match on the primary key. Both entries are live (`c1b`
green).

## Checks run (tree `44e42c21` ≡ HEAD for code)
One cargo command at a time:
- `cargo test -p psm-testkit --test suite native::ne14_readiness::`: 12/12 ok
- `cargo test -p psm-testkit --test suite p01_storage_identity::`: 20/20 ok
- `cargo test -p psm-testkit --test suite cr32_query_plans::`: 22/22 ok
- `cargo test -p psm-core`: 354 ok. `cargo test -p psm-infra`: 21 ok
- `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo fmt --all -- --check`: clean.
  `npm run typecheck` (apps/desktop): clean

## Findings resolved
- **F1: resolved.** `develop_measures` (`id, kind, ms, at`) was added to the expected list, and it matches
  `ensure.rs`. The suite is green.
- **F2: resolved.** The table is classified GROWING. The cap delete is
  `DELETE … WHERE id IN (SELECT id … WHERE kind=?1 ORDER BY at DESC,id DESC LIMIT -1 OFFSET 5000)`. The subquery is
  answered by `develop_measures_kind_at(kind, at)`, with the rowid implicit, so it is covering. `newest_native_camera`
  no longer scans and sorts the join. The suite is green.
- **F3: resolved as the correction said.** The cap is per kind. The new row
  `c1c_a_failure_stays_counted_after_more_than_5000_interactive_renders` records one failure through the service,
  then 5,001 interactive measures, and asserts `nd1.failed == 1`. It can fail: under the old shared cap the failure
  (id 1) is the oldest of 5,002 rows and is deleted, so the count would be 0.
- **F4: resolved as the correction said.** The new case uses 20 arrivals × 1000 ms, 20 interactive × 150 ms and
  20 outputs × 3000 ms, and passes. Removing one arrival leaves 19, whose nearest-rank p95 is still 1000 ≤ 2000. That
  case fails, so only the ≥ 20 floor can make the second assert false. `floor.remove(0)` removes an arrival, because
  arrivals come first in the vector.

**Changed seam, read adversarially.**
- Fix assumption "newest = `at`, then `id`": this differs from id order only if the clock steps back. That is
  harmless.
- Fix assumption "most recent photo = highest `photo_id` with RAW facts": photos use `INTEGER PRIMARY KEY` assigned in
  insert order. One case differs from `created_at` order: a copy (`store.rs` copy insert) gets a new id but keeps the
  original's `created_at`. A copy's RAW, and so its camera, is the original's, so M-ND2 cannot pick a wrong camera
  from it. This is recorded as a note only.
- Per-kind bound: the totals read now holds up to 5,000 rows per kind (about 20,000 across the four kinds), and
  `record` still reads it twice per measure on the lane thread. That makes r1's note 2 up to four times larger. It is
  not a wrong outcome, so it is a **note** (backlog).

## Triage
No blocking items remain, so nothing needs triage. MUST: none. DROP: none.

## Remaining findings
None blocking. **Note** (written to `backlog.md`): the per-kind cap raises the report's read bound (see above).
Carry it to NE15/NE18 with r1 note 2.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| r1 note 1 (arrival definition for old photos) | plan/book question, NE15 planning |
| r1 note 2 + r2 note (report read twice per measure, now ≤ 5,000 per kind) | NE15/NE18 |
| r1 note 3 (Re-develop framing outside the undo step) | NE15 (when the button ships) |
| r1 note 4 (`readiness_changed` only on pass changes) | NE15 |
| r1 note 5 (carried NE10–NE13 notes) | NE15/NE18 |

## Lessons for the plans
- **L4** A finding's file list that says "classification only" for the CR32 table should expect ALLOWED entries
  whenever the classification turns an existing whole-table Report read into a SCAN finding. Corrections should say
  "classification and any Report entries it forces".

## Probe declaration
No probes were applied. No production or test file was edited. Files written by this session:
`docs/implementation/plans/NE14_readiness_and_redevelop.md` (Tracker line → APPROVED, one Review log entry),
`docs/implementation/backlog.md` (one entry), `docs/implementation/narratives/NE14_readiness_and_redevelop.md` (new),
and this handoff. Nothing committed. No archgraph delta.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
