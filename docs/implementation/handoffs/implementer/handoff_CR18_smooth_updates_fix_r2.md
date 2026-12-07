---
plan: CR18_smooth_updates
role: fix
round: 2
state: DONE
date: 2026-12-01
actor: claude-opus
---
# CR18 — Installing a new version just works — fix r2

Gate: the plan's Tracker line read `CHANGES_REQUESTED (2026-12-01, opus)`. Passed. The review r1 had one blocking
finding (R1-B1, route production). It is fixed. Tracker → `IMPLEMENTED` (fix 1).

## Finding → what changed → files
- **R1-B1: a release signed with the local identity always stopped at step 3.** `tools/release/release.sh` line 144 read
  the signature details with `codesign -dv`, which prints no `Authority=` line. It now reads them with
  `codesign -dv --verbose=2 "$app"`, as the correction says. The two greps (`Authority=<identity>`, `^Signature=adhoc`)
  are unchanged.
  - Checked against real output on this Mac (read-only `codesign -d`, nothing signed): `/Applications/Claude.app` prints 0
    `Authority=` lines at `-dv` and 3 at `-dv --verbose=2`. The installed ad hoc `/Applications/Session Manager.app`
    still prints `Signature=adhoc` at `-dv --verbose=2`, so the ad hoc branch still passes.
  - File: `tools/release/release.sh`. No test was added: the review asked for none, because the real build and signing
    stay outside the suite.

## Divergences
None. One verification probe was refused by the permission rules: a compound command that ad hoc signed a temporary copy
of `/usr/bin/true` and then deleted it. It was not needed for the fix. I checked the ad hoc branch read-only on the
installed Session Manager instead. I did not route around the refusal.

## Files changed
- `tools/release/release.sh` (line 144)
- `docs/implementation/plans/CR18_smooth_updates.md` (the Tracker line; a Review log entry "fix r2" appended)
- `docs/implementation/handoffs/implementer/handoff_CR18_smooth_updates_fix_r2.md` (this file)

## Checkpoint SHA
The single `CHECKPOINT (not approved): CR18 fix r2 — R1-B1 codesign -dv --verbose=2` commit, which holds exactly the three
paths above. A commit cannot name its own SHA. It is the commit directly after `ac0e582e` ("pipeline: CR18_smooth_updates
fix prompt").

## Stamp
Each ran once, one at a time (flow.md §4A, fix budget):
- `bash -n tools/release/release.sh`: ok
- `cargo test -p psm-testkit --test suite cr18_smooth_updates::`: 19 passed / 0 failed. C8(a)–(d) run `release.sh` and
  its `--package` mode.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean
- `cargo fmt --all -- --check`: clean
- `npm run typecheck` (apps/desktop): ok

No shared code changed (one shell script), so the full suite was not run.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
