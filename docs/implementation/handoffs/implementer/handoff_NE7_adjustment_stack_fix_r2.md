---
plan: NE7_adjustment_stack
role: fix
round: 2
state: BLOCKED
date: 2026-12-20
actor: codex
---

# NE7 adjustment stack: fix r2

## ⚠ OWNER DECISIONS REQUIRED (0)

None. F2 is a production correction already specified by review r1; it remains unresolved.

## Finding → what changed → files

### F1 (B4): C2(c) black-level test fixture

Changed the black-level case to render a dedicated linear 0.03125 patch, which encodes below the 0.25 input black point, then retains the exact `[0, 0, 0]` assertion. The white-level case is unchanged.

Files: `crates/apple-engine/tests/engine/frameworks.rs`.

The requested test command was run:
`PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine --test engine frameworks::ne7_c2c_known_tonal_answers`

It compiled, then failed before reaching the assertion because `CIContext.contextWithOptions` returned null in the sandbox. This does not establish whether the corrected expected answer passes on the Apple framework runtime.

### F2 (B1): GPU adjustment stack

No production change was made. The required shared-context GPU stack, including the runtime-compiled curves, colour balance and editor kernels, mask blend and sharpening, remains unimplemented. This correction was not completed in this session; the phase must remain `CHANGES_REQUESTED` until F2 is resolved.

Files: none.

## Divergences

F2's correction was not implemented, so there is no alternative mechanism to record. The test limitation above is environmental; it does not explain or waive F2.

## Files changed

- `crates/apple-engine/tests/engine/frameworks.rs`
- `docs/implementation/plans/NE7_adjustment_stack.md` (fix r2 Review log)
- `docs/implementation/handoffs/implementer/handoff_NE7_adjustment_stack_fix_r2.md`

## Checkpoint SHA

The checkpoint commit containing this handoff.

## Stamp

- Named F1 test compiled; execution was blocked at Core Image context initialization (`CIContext.contextWithOptions` returned null).
- `cargo fmt --all -- --check` passed; `git diff --check` passed.
- F2 is unresolved. No closing suite, lint or typecheck stamp is claimed.
- Tracker remains `CHANGES_REQUESTED`.
