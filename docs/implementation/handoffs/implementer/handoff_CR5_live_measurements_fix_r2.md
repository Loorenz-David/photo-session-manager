---
plan: CR5_live_measurements
role: fix
round: 2
state: DONE
date: 2026-11-29
actor: opus (pipeline-implementer, Claude Opus 5.5)
---
# Fix 1 for CR5 live measurements

The one blocking finding (CR5-R1-F1, B1, route production) is resolved. When the phone reconnects after failed
attempts, its `client_stats` report now records the original drop (its close code, and `down_ms` counted from that
drop). Before the fix it recorded the last failed attempt. Only `socket.ts` and the test file changed. No Rust, C++ or
guide file changed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The Tracker line read `CHANGES_REQUESTED (2026-11-29, opus)`, from review r1.
- The working tree was clean at the start (HEAD `8acda3c4`).

## Finding → what changed → files
| Finding | What changed | Files |
|---|---|---|
| CR5-R1-F1: a failed reconnect attempt replaces the drop in `client_stats.reconnects` | `PhoneSocket.connect` keeps a per-socket `opened` flag, set in `onopen`. `onclose` calls `stats.closed(…)` only when the flag is set. The effects: (1) a retry that never opened neither replaces the pending close nor adds an entry; (2) a first connect that fails before any open records nothing; (3) the drop stays pending until the next open, which reports it with `down_ms` = open − drop. | `apps/desktop/src/phone/socket.ts` |
| CR5-R1-F1, test | New sibling test `cr5_c7b_a_retry_that_never_opened_keeps_the_drop_and_adds_no_entry`, at the `FakeSocket.sent` boundary. Steps: drop(4408) at t₀+12 000; the retry socket is dropped with 1006 at t₀+15 500 before `accept`; the third socket is accepted at t₀+17 000. Expected: the next report's `reconnects` equals exactly `[{code: 4408, reason: '', down_ms: 5000}]`. **Red baseline, before the production edit:** received `[{code: 1006, reason: '', down_ms: 1500}]`, the reviewer's probe value (1 failed, 5 passed). After the fix: 6/6. | `apps/desktop/src/phone/__tests__/cr5_client_stats.test.tsx` |

Coverage map (flow §4: one behaviour test per row). The existing tests in the file are unchanged.
- C7(b), direct path → `cr5_c7b_a_close_is_reported_on_the_next_open_socket_with_its_code_and_time_down`.
- C7(b), failure path → the new test. It asserts exact equality of the whole `reconnects` array, so it fails on a wrong
  code, a wrong `down_ms` or an extra entry.

## Divergences
None. The correction offered two ways: a per-socket flag in `socket.ts`, or keeping an existing `pendingClose` in
`stats.ts`. I took the flag. A guard in `stats.ts` alone would still record a close from a first connect that never
opened, which breaks "record a close only for a socket that had opened". With the flag, two closes without an open
between them cannot reach the collector, so `stats.ts` needed no change and was not touched.

## Assumptions
- The other checks of the plan's Closing gate were not run: `cargo test --workspace`, `tools/sidecar/build.sh --stub
  --test` and `npm run build`. The fix changed no Rust, C++ or shared code (flow §4A Fix; the finding's fix-cycle checks
  name only `vitest src/phone` and typecheck). The r1 stamp stands for those checks on an unchanged tree.

## Checks (one command at a time, on tree `353a6211`)
| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/phone/__tests__/cr5_client_stats.test.tsx` | before the fix: 1 failed / 5 passed; after: 6/6 |
| `npx vitest run src/phone` | 24 files, 293/293 |
| `npm run typecheck` | clean |
| `npm test` | 179 files, 1330/1330 |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |

## Files changed (this cycle only)
- `apps/desktop/src/phone/socket.ts` (+6/−2)
- `apps/desktop/src/phone/__tests__/cr5_client_stats.test.tsx` (+20, one new test)
- `docs/implementation/plans/CR5_live_measurements.md`: the Tracker line, and a Review log entry "fix r2"
- this handoff (uncommitted; the runner commits it)

No mutation probes, no scratch files, no database or app state touched. No archgraph in this project.

## Checkpoint SHA
`353a6211`: `CHECKPOINT (not approved): CR5_live_measurements fix 1 — a failed retry keeps the drop in client_stats
(CR5-R1-F1)`. It contains exactly the three paths above, not this handoff.

## Stamp
Tree `353a6211`, on 2026-11-29:
- phone Vitest 293/293; full UI 1330/1330 (r1 review: 292; +1 new test, no other delta);
- typecheck, clippy and fmt green;
- the Rust suite and the sidecar ctest were not re-run, because no Rust or C++ file changed since the r1 stamp.
