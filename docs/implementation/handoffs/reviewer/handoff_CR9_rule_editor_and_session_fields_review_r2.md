---
plan: CR9_rule_editor_and_session_fields
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-11-30
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# Re-review: CR9 rule editor and session fields (round 2, after fix 1)

**Verdict: APPROVED.** The fix resolves R1-1 as the correction asked. The perimeter is clean, the checks are green, and
no blocking item remains.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- Round 1 settled everything except R1-1: RE2 commands and core, RE3 list and conditions, RE4 rule shots, NS dialog,
  tests C1–C13, H1–H8 and the guide. Those areas are not re-verified here.
- Round 1 raised one B1 (R1-1): an `any_of` condition emptied by its last untick or chip removal saved nothing.

## Gate
- The tracker read `IMPLEMENTED (… fix 1)`.
- The fix checkpoint `536538de` exists, and it directly follows the fix prompt commit `c4528f41`.
- HEAD is `a7964b8a`. It differs from `536538de` only by the r2 prompt file, so the production tree is the fix tree.
  `git status --porcelain` was empty at the start.

## Perimeter check
`git show --stat 536538de`:

| Path | Allowed by |
|---|---|
| `apps/desktop/src/features/settings/RuleConditions.tsx` | R1-1 |
| `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx` | R1-1 (one untick-to-empty case) |
| `docs/guide/02_architecture.md` | R1-1 (the save-gate sentence) |
| `docs/implementation/plans/CR9_rule_editor_and_session_fields.md` | the fix session's Tracker line and Review log |
| `docs/implementation/handoffs/implementer/handoff_…_fix_r2.md` | the fix session's handoff |

Nothing else changed: no Rust, no store, no migration. The test diff adds one test and edits no existing test.

## Checks (each run once, one at a time)
- `cd apps/desktop && npx vitest run src/features/settings`: 30 files, 172 tests, green. This includes the named file
  `cr9_rules_editor.test.tsx` (18 tests).
- `npm run typecheck`: green.
- `cargo clippy --workspace --all-targets -- -D warnings`: green.
- `cargo fmt --all -- --check`: green (exit 0).
- No `cargo test -p psm-testkit` stem was run: R1-1 names no Rust test file, and no crate changed.

## Findings resolved
**R1-1: resolved as corrected.**
- **The change.** `ConditionRow.save` now calls `onSave` when `next.test === 'any_of' || complete(next.test, next.values)`.
- **The adversarial reading of the changed seam:**
  - **Checkbox untick.** This includes a stale option ("no longer an option"). It saves the list without that option,
    down to `values: []`.
  - **Chip ×.** It saves the same way, down to `[]`.
  - **`addTyped`.** It still saves only a non-empty chip that is not already there. Leaving an empty box makes no call,
    so the any_of bypass adds no spurious save.
  - **`changeTest` into `any_of`.** The `slice(0, 1)` would cut a multi-value list. It cannot be reached: choice and
    text kinds offer only `any_of`, and `ChoiceSelect` passes Radix `onValueChange`, which fires only when the value
    changes.
  - **Number tests** (is, at least, at most, between) still go through `complete()`, so C4(a)'s parse gate is unchanged
    and green. Yes/no is unaffected.
  - **After the empty save,** the returned rule resets the draft through the `useEffect`. "Pick a value" shows from the
    stored `incomplete` state or the incomplete draft. The `master_plan_corrections` (v6, CR8) PR5 rule says an
    incomplete rule never applies, so the stored rule stops matching round tables. That is the outcome R1-1 required.
- **The test.** `cr9_c3b_unticking_the_last_option_saves_the_condition_with_no_values` uses rule "Shape is Round" and
  unticks Round. It asserts:
  - exactly one `templateRuleConditionsSet(43, [{ key: 'custom.table_shape', test: 'any_of', values: [], unit: null }])`;
  - the box is unticked;
  - "Pick a value" shows.

  On the pre-fix code it would fail: the r1 probe recorded 0 calls. It asserts one exact outcome at the service
  boundary, and the over-engineering test passes: only a behaviour change would force an edit.
- **The guide.** The `02_architecture.md` sentence now says ticks, chips and yes/no always save, and numbers save once
  they parse. No other guide line (01, 04) states the old gate.
- **Divergences.** The fix handoff declares none, and I found none.

## Triage (flow.md §5)
| Item | Class | Reason |
|---|---|---|
| (none) | — | No blocking item remains after fix 1. |

## Remaining findings
None blocking. Nothing new was seen in passing.

Open notes carried forward (unchanged from r1, already in
`docs/implementation/backlog_corrections/CR9_rule_editor_and_session_fields.md`):

| Note | Destination |
|---|---|
| A number condition takes only `-?\d+(\.\d+)?`. A comma decimal is held silently. | backlog (corrections track) |
| A failed `templateRuleFields` leaves the property picker empty with no message. | backlog (corrections track) |

## Lessons for the plans
- None new. Round 1's lesson stands: name which controls are held back (numbers) and which always save (ticks, chips,
  yes/no), with one row per kind of change that leaves a condition incomplete.

## Probe declaration
- No probe files, no production edits.
- I ran no mutation probes (flow.md §4).
- No database or app state was touched.

## Write perimeter of this review
- `docs/implementation/plans/CR9_rule_editor_and_session_fields.md`: the Tracker line (→ APPROVED) and the re-review r2
  Review log entry.
- `docs/implementation/narratives/CR9_rule_editor_and_session_fields.md` (new).
- This handoff.
- No backlog change. No archgraph state. No commit.
