---
plan: MG9_live_check
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex
---

# MG9 live check — implement r1

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## What was built

The local Manager live check drives the scripted photography day through Session Manager's real
Manager adapter and reads Manager's own booked time, step states and answers. It uses fake capture
and shop providers. A transport guard aborts calls to hosts other than `127.0.0.1`. The launcher
starts and stops an isolated Manager and writes a readable evidence file. The prior session left
this work uncommitted; this session reviewed it and added the planned guide and launcher entries.

The current run could not start Manager. The exact attempted command was
`tools/manager_local/run.sh live`. It built `psm-testkit`'s `manager_live` example, then exited 1
while starting the local Manager. The launcher reported:

```
File "tools/manager_local/manager_local.py", line 77, in stable_key
    os.chmod(KEY_FILE, 0o600)
PermissionError: [Errno 1] Operation not permitted: '/Users/davidloorenz/.psm-local-manager/key'
```

The path is outside this session's writable roots. The launch wrapper says a blocked command is
a finding and forbids routing around it. The unit test command, closing gate and live readback
are therefore not stamped by this session. The plan tracker remains NOT_STARTED.

## Tests → criterion rows

The `manager_live` example prints the following checks and the earlier interrupted session's
evidence records 29 PASS lines. **This session did not revalidate those outcomes.**

| Criterion rows | Boundary in the live run |
|---|---|
| C1(a), C1(b) | Current activity after each scripted action; Manager's task, step and working records read back |
| C2(a), C2(b) | Instance and sequence in the activity answer; dropped set answer, same-byte retry and one working record |
| C3(a), C3(b), C3(c), C3(d) | Manager refusals and fallback activity; Manager pause, heartbeat latch and Continue; second-instance takeover |
| C4(a), C4(b), C4(c) | Completion request and Manager's marked step after a never-worked publish, worked publish and republish |
| C5(a), C5(b) | Correction answers; supplier hits, picked item link and barcode |
| C6(a), C6(b) | Evidence contents and secret scan; host guard, Manager repository status and database removal |

## Assumptions

- The prior session's 29-PASS output is retained as historical evidence, clearly labelled. It is
  not used as the current unit stamp.
- The planned example uses `TestApp::with_manager_transport` because the existing test app's
  fake Manager constructor did not accept a transport; capture and commerce remain fake.
- For a never-worked item, the example stores the reference from Manager's `open` status answer
  before requesting a correction, as MC-MG13 §2 permits. This is recorded in the evidence.

## Deviations

- The unit command failed before Manager startup. No alternate key location or permissions
  change was attempted. The closing gate was not run and MG9 was not marked IMPLEMENTED.
- New `crates/testkit/src/test_app.rs` helper is within the plan's Core mechanisms allowance.
  The documentation edits are the plan's Guide files.

## Files changed

- `crates/testkit/src/test_app.rs`; `crates/testkit/examples/manager_live.rs`
- `tools/manager_local/run.sh`, `live.sh`, `manager_local.py`, `read.py`, `README.md`
- `docs/intention/evidence/manager_live_check.md`
- `docs/guide/04_change_impact.md`, `docs/guide/05_working.md`
- `docs/implementation/plans/MG9_live_check.md`; this handoff

## Checkpoint SHA

One `CHECKPOINT (not approved):` commit contains these paths. To identify this self-containing
handoff's commit without embedding a circular SHA, run `git log -1 --format=%H --
docs/implementation/handoffs/implementer/handoff_MG9_live_check_implement_r1.md`.

## Stamp

| Command | Result |
|---|---|
| `tools/manager_local/run.sh live` | BLOCKED before Manager startup: `PermissionError: [Errno 1] Operation not permitted` on `~/.psm-local-manager/key` |
| `cargo build -q -p psm-testkit --example manager_live` | Passed inside `live.sh` before startup failure |
| Closing gate | Not run; the unit command could not finish |

## Manual try-out

1. In an environment with access to `~/.psm-local-manager/key`, start Manager's local Docker
   Postgres and Redis.
2. From the repository root, run `tools/manager_local/run.sh live`.
3. Expect `N passed, 0 failed`; then read `docs/intention/evidence/manager_live_check.md` for the
   scripted day and Manager's booked time. The launcher stops the local Manager and drops its
   database when done.

## Orchestrator completion (2026-12-12)

The block was the implementer sandbox, not the work: the launcher writes the local Manager's own
throwaway key under `~/.psm-local-manager/`, outside the sandbox. The orchestrator ran the unit
command outside the sandbox, unchanged:

- `tools/manager_local/run.sh live` → **29 passed, 0 failed** (PSM_ROWS 25 0; 74 calls through the
  host guard, 0 elsewhere); evidence rewritten from this one complete run in
  `docs/intention/evidence/manager_live_check.md`; Manager's repository status empty before and after;
  `psm_local_manager` dropped.
- Closing gate: `npm run build` 0 · `cargo test --workspace` 0 (4412 passed, 0 failed) · clippy 0 ·
  `cargo fmt --check` failed only on `crates/testkit/examples/manager_live.rs` → `cargo fmt --all`
  applied (formatting only), re-check clean, example rebuilt · `npm run typecheck` 0 · `npm test` 0
  (307 files, 2206 tests).

Tracker set to IMPLEMENTED.
