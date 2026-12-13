---
plan: MT3_phone_api
role: fix
round: 2
state: DONE
date: 2026-12-12
actor: codex
---
# MT3 phone API — fix r2

## Finding → what changed → files

**B1-1 · Failed session drawing returned 500 instead of using the kept reference or returning 404.**
In `phone/measuring.rs`, the drawing route now falls back to `reference_render` only when
`render` returns `IllustrationActionRefused`; other errors are returned unchanged. With no kept
reference, the lookup returns the expected 404 `not_found`. The C8(c) test now creates a failed
illustration without a reference and asserts that response; its existing removed-illustration case
still asserts the kept reference bytes.

Files: `crates/integrations/src/phone/measuring.rs`,
`crates/testkit/tests/suite/tape/mt3_phone.rs`.

## Divergences

None. The optional failed-illustration-with-kept-reference fixture was not added; the existing C8(c)
case covers reference bytes for a removed illustration, and the added failed case covers 404 when no
reference exists.

## Files changed

- `crates/integrations/src/phone/measuring.rs`
- `crates/testkit/tests/suite/tape/mt3_phone.rs`
- `docs/implementation/plans/MT3_phone_api.md` (Review log only; tracker left at CHANGES_REQUESTED)
- `docs/implementation/handoffs/implementer/handoff_MT3_phone_api_fix_r2.md`

## Checkpoint SHA

Enclosing checkpoint commit; resolve its SHA with `git log --format=%H -1 -- docs/implementation/handoffs/implementer/handoff_MT3_phone_api_fix_r2.md`.

## Stamp

- `cargo test -p psm-testkit --test suite -- tape::mt3_phone::mt3_c8c_kept_reference_serves_when_illustration_removed` — PASS, 1/1.
- `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` — PASS, 25/25.
- `cd apps/desktop && npm run build` — PASS.
- `cargo test --workspace --no-fail-fast` — FAIL: MT3 tests pass; `psm-illustrate --test engine` has three Vision/ANE model-load failures; `psm-testkit --test suite` has six failures (five CR18 process tests and one unrelated LV2 socket timeout; 2,660 passed). The CR18 output includes the sandbox refusal `pids_with_prefix:2: operation not permitted: /bin/ps` and `helper_pids:2: operation not permitted: /bin/ps`. This is the exact blocked command; no workaround was attempted.
- `cargo clippy --workspace --all-targets -- -D warnings` — PASS.
- `cargo fmt --all -- --check` — PASS after applying the formatter's requested line wrap.
- `cd apps/desktop && npm run typecheck` — PASS.
- `cd apps/desktop && npm test` — FAIL: 2,254 passed, one unrelated existing failure in `src/features/workspace/__tests__/p33_split_grid.test.tsx`, where C4(d) expected “Main 4–5 of 6” and received “Main 6 of 61 to review”.

The closing gate is not green, so the tracker stays `CHANGES_REQUESTED`; the B1-1 correction is ready for review.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Orchestrator (2026-12-12 12:20)
BLOCKED only by the sandbox. Outside it, at the fix's checkpoint: `cargo test --workspace` PASS (4 547 passed, 0
failed); `npm test` PASS (2 255; `p33_split_grid` passes, a load flake in the sandbox run). State set to DONE; the run
resumes at the re-review (`RESUME=1`).
