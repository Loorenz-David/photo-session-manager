---
plan: NE12_native_source
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: opus
---
# Fix 1: NE12 Native as a source (round 2)

Gate: the plan's Tracker line read `CHANGES_REQUESTED`. The task list was the review r1 blocking finding R1-F1, routed
`production`.

## Finding → what changed → files
**R1-F1 (B2): C2(a)'s "the provider's operation list is empty" could not fail.**
- **What changed.** I took the correction's second route: C2(a) now checks L5's op scope on a native arrival while the
  fake Capture One is running normally, and keeps the `fail_all` arrival for "completes with its native preview".
  - New helper `import_arrival(a, sku, name)`: an import of a synthetic RAW, known to the fake as variant `name`, then
    one `tick`.
  - New helper `provider_work_of_an_arrival(a, session, sku, name)` does these steps in order:
    1. selects the session;
    2. clears the op list (session selection's folder routing is tethering, per the plan's Notes);
    3. imports the RAW and classifies the photo Main;
    4. ticks 5 × 15 s;
    5. returns `capture_one_work(ops, raw, name)`, which is L5's scope.
  - C2(a) works in the native session `N1`:
    1. Arrival `B` with the fake answering: its provider work must be `[]`. This covers no follow, no preview request
       and no colour tag.
    2. Then `fail_all`, and arrival `A`. Its assertions are unchanged: the native preview is the Adjusted preview and
       the thumbnail through the read model, every `develop_native` row has `lane_purpose = arrival_develop`, and
       `capture_one_preview = None`.
  - The old op-list assertion under `fail_all` was vacuous, so I removed it.
- **One-off check (not a new test).** I appended a temporary probe test that ran the same helper on a Capture
  One-sourced session (the default setting). It recorded:
  - `sync_folder:…/N1`
  - 3 × `find_image:…/B.ARW`
  - `find_image_in_folder:…/B.ARW`
  - `process_started:B:PSM Preview`
  - `process:B:PSM Preview`
  - then `find_image`, `find_image_in_folder`, `process_started` and `process` once more

  The assertion failed, as it should. I then restored the file from a copy taken before the probe was appended, and
  grep finds no probe left.
- **Files.** `crates/testkit/tests/suite/native/ne12_source.rs`

## Divergences
None. The correction offered two routes, and I took the second one as written. `crates/testkit/src/fake_capture_one.rs`
is unchanged, so `fail_all` behaves as before, and C6(a), which uses it, is still green in the run below.

## Files changed
This cycle's perimeter, commit `2b78f60f`:
- `crates/testkit/tests/suite/native/ne12_source.rs`: the fix.
- `docs/implementation/plans/NE12_native_source.md`: the Tracker line, and the Review log entry "fix r2".
- This handoff. The runner commits it.

**Probe files (applied and reverted, not part of the fix):** `crates/testkit/tests/suite/native/ne12_source.rs`. I
appended the temporary test `ne12_probe_capture_one_sourced_arrival_is_seen`, ran it (it failed, as expected), and then
restored the file from `/tmp/ne12_fixed.rs`. No production file was touched.

## Checkpoint SHA
`2b78f60f`

## Stamp
I ran these on the tree at `2b78f60f`'s content, one command at a time:

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | clean |
| `cargo test -p psm-testkit --test suite native::ne12_source::` | 15/15 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `npm run typecheck` (in `apps/desktop`) | clean |

I did not run the full suite, because no shared code changed: one test file only.

## ⚠ OWNER DECISIONS REQUIRED (0)
None new. Projection card 1 ("equal frame size", MC-ND13 §7) is still open with the owner, as the review recorded.
