---
plan: CR9_rule_editor_and_session_fields
role: fix
round: 2
state: DONE
date: 2026-11-30
actor: opus (pipeline-implementer, Claude Opus 5.5)
---
# Fix r2: CR9 rule editor and session fields (fix 1)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1, one B1). Passed.

## Finding → what changed → files
- **R1-1 (B1, production): unticking the last option, or removing the last chip, saved nothing.**
  - **What changed.** In `ConditionRow.save`, the save now runs when the test is `any_of` **or** the values are
    complete. Every tick and chip change of an "is any of" condition saves the whole condition list, down to
    `values: []`. CR8's service stores that condition as incomplete, and the rule's sentence and matching follow the
    stored rule. Number tests (is / at least / at most / between) keep the gate: they save only once their numbers
    parse (C4(a), handoff r1 Assumption 1). Yes/no was already always complete. The file's header comment now says
    the same.
  - **Test.** `cr9_c3b_unticking_the_last_option_saves_the_condition_with_no_values`, placed beside C3(b). The rule is
    "Shape is Round". Unticking Round must give exactly one `templateRuleConditionsSet(43, [{ key:
    'custom.table_shape', test: 'any_of', values: [], unit: null }])`, the box unticked and "Pick a value" shown.
    Before the fix the save count was 0, so this test would fail (the reviewer's probe showed that).
  - **Guide.** In `docs/guide/02_architecture.md`, the sentence "A pick saves the whole condition list once the values
    are complete for the test" now says that ticks, chips and yes/no always save (the last untick saves `any_of` with
    no values) and that a number condition saves only once its numbers parse.
  - **Files.** `apps/desktop/src/features/settings/RuleConditions.tsx`,
    `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx`, `docs/guide/02_architecture.md`.

## Divergences
None. The correction was applied as written.

## Files changed (declared write perimeter)
- `apps/desktop/src/features/settings/RuleConditions.tsx`
- `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/CR9_rule_editor_and_session_fields.md`: the Tracker line and a Review log entry
- `docs/implementation/handoffs/implementer/handoff_CR9_rule_editor_and_session_fields_fix_r2.md` (this file)

No Rust file, no store, no migration and no shared service changed. No archgraph state. No probe files.

## Checkpoint SHA
This handoff is inside the checkpoint commit, so it cannot quote its own SHA. The commit is the single
`CHECKPOINT (not approved): CR9 fix r2 …` commit that directly follows `c4528f41` on `feature/corrections`. The
session's final message gives the SHA.

## Stamp
Commands run one after another, each once at the end:
- `npx vitest run src/features/settings/__tests__/cr9_rules_editor.test.tsx`: 18 passed (17 before, plus the new
  case).
- `npx vitest run src/features/settings`: 30 files, 172 tests, green.
- `npm run typecheck`: green.
- Not run: clippy, fmt and the cargo suite. No Rust file changed, and the fix touched no shared code (flow.md §4A).
  The package has no `lint` script.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
