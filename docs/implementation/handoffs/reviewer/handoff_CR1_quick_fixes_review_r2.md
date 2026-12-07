---
plan: CR1_quick_fixes
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-11-28
actor: opus
---
# Handoff: CR1_quick_fixes, re-review r2

**Verdict: APPROVED.** Fix 1 resolved both r1 blocking findings (F1 stage labels, F2 C2(e) test) exactly as corrected,
inside the allowed perimeter. All checks are green. No blocking item remains, so triage is empty. No new notes; r1's
seven notes stay in the backlog. Tracker set to APPROVED. Narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- r1 (opus) settled U1–U3: HD1 (shared per-row and per-record functions, one-session reads), HD2 (fixed slots,
  `PublishProgress` first, `width` + `flex: none` in the CSS), BP1/BP2, SP1–SP6, H1–H8, the removed tests and the guide.
  It raised F1 (B1, `SpendingSection.tsx` stage names) and F2 (B2, C2(e) regex accepts `min-width`). Those settled
  areas are not re-verified here.

## Gate
- Tracker read `IMPLEMENTED (2026-11-28, codex) — fix 1: …`.
- Fix checkpoint `599d216a` exists. The orchestrator committed it because the Codex sandbox could not take the
  worktree's git lock; its content is the fix handoff's two files. The tree was clean at HEAD `2653a05c`. Gate passed.

## Perimeter check
- `git show --stat 599d216a`: `apps/desktop/src/features/settings/SpendingSection.tsx` (+1/−1) and
  `apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx` (+10/−1). These are exactly the files F1 and
  F2 allowed.
- `git diff --stat ced03243 HEAD` (r1 handoff commit → now): beyond those two, only pipeline documents changed (fix
  prompt, fix handoff, re-review prompt, plan tracker and Review log, runner state JSON). No other code file changed.
- The fix handoff's declared perimeter matches the tree.

## Findings resolved
- **F1 · resolved as corrected.** `stageNames` now holds the eight `master_plan_corrections.md` §6 texts exactly:
  observe "Look at photos", find "Visual search", read "Read pages", compare "Compare", labels "Labels", condition
  "Condition", decide "Decide", write "Write texts" (checked against §6, lines 377–378). C8(c)'s observe and decide rows
  still pass.
- **F2 · resolved as corrected.** C2(e) now takes the first `.header-slot-<n>\s*\{([^}]*)\}` body, splits it on `;`,
  and maps each declaration's trimmed property to its value. It requires `get('width')` to be truthy and `get('flex')`
  to be `'none'`. Read adversarially:
  - A rule with only `min-width: 230px; flex: none` produces the key `min-width` and no `width`, so the test fails.
    This is the outcome the row requires.
  - `.header-slot-arrange > *, … { max-width: 100% }` (globals.css:190) cannot be the match, because the regex needs
    `{` right after the class name and optional whitespace. The match is line 188 / 189.
  - A missing rule fails at `toBeDefined()`. `flex: 0 0 auto` would fail (exact `none`). That is stricter than
    necessary but is what the row literally says.
  - The test asserts the declared property set, not internals, so the over-engineering test passes.
- **Divergences:** none declared, none found.

## Checks (run once, tree `2653a05c`, `git status --porcelain` empty)
Written before running: the fix stamp was taken on an uncommitted tree with no diff digest, so it has no tree
identity. The prompt also directs these checks once.

| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/features/settings src/features/shell` | 35 files, 192 passed |
| `npm run typecheck` | exit 0, no output |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |

No Rust file changed in the fix, so no `cargo test` was run. The r1 full stamp stands for the Rust side.

## Triage
| Item | Class | Why |
|---|---|---|
| (none) | — | F1 and F2 are resolved; nothing blocking was seen in the changed seam or in passing. |

## Remaining findings
None blocking. The r1 notes (7) remain in `docs/implementation/backlog_corrections/CR1_quick_fixes.md` (the plan's
Review mode names that file). Carry-forward:

| r1 note | Destination |
|---|---|
| 1 Deleted session's spending leaves the totals (SP4 gap) | plan / orchestrator: book or CR fold (narrative "Not yet" tells the owner) |
| 2 C7(a) re-derives the day-cap sum | backlog_corrections (test hygiene) |
| 3 `usePublish` label switch has no row test; a late answer can land after a session switch | backlog_corrections |
| 4 Slot ellipsis does not reach the button text | backlog_corrections (cosmetic) |
| 5 r1 handoff perimeter list incomplete | closed (process record only) |
| 6 Single-form "opens on Details" check went with the batch test | backlog_corrections |
| 7 Stale `useSessionIdentity` comment | backlog_corrections |

## Lessons for the plans
- None new. r1's lesson stands: a stylesheet row should name the declared property set, which is the shape the fix
  adopted.

## Write perimeter (this session)
- `docs/implementation/handoffs/reviewer/handoff_CR1_quick_fixes_review_r2.md` (new)
- `docs/implementation/narratives/CR1_quick_fixes.md` (new)
- `docs/implementation/plans/CR1_quick_fixes.md`: the Tracker line and one Review log entry
- No production or test file edited, not even temporarily. No mutation probes. No database or state side effects.
  The only file outside the repo is `/tmp/cr1_r2_clippy.log` (clippy output). No commits.
