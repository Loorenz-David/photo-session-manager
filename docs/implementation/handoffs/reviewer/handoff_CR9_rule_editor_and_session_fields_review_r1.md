---
plan: CR9_rule_editor_and_session_fields
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-11-30
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# Review: CR9 rule editor and session fields (round 1)

**Verdict: CHANGES_REQUESTED.** One blocking finding (B1). Everything else holds.

## Gate
- The tracker line was `IMPLEMENTED`.
- The checkpoints `bc53a984` (U1), `6354c42b` (U2), `20c43821` (U3) and the close commit `b6a2884f` are in `git log`.

## Verified correct
- **Perimeter.** For each unit, `git show --stat` matches the handoff's declared files exactly:
  - U1: 13 paths.
  - U2: 7 paths. Its edits to `RulesList.tsx` and `RuleConditions.tsx` (Tailwind layout utilities) are a declared
    deviation.
  - U3: 6 paths.
  - Close: the plan and the handoff.
  - No earlier test changed. None of the expected construction-only `vi.mock` edits were needed: in jsdom the unmocked
    rules read fails quietly.
- **Checks** (the plan's Review mode, each run once):
  - `npx vitest run src/features/settings src/features/sessions`: 45 files, 247 tests, green.
  - `npm run typecheck`: green.
  - `cargo test -p psm-testkit --test suite -- cr9_rule_fields::`: 1 passed.
  - The implementer's closing-gate stamp stands (workspace suite, clippy, fmt, sidecar stub, `npm test`).
- **RE2, core and commands.**
  - `TemplateRulesService::rule_keys` looks up the template by its type key. It returns the condition keys of the rules
    in list order, distinct, then in condition order, and `[]` when there is no template.
  - The fifteen commands are thin. `rules_run` builds `TemplateRulesService` with `attributes::integration` inside
    `spawn_blocking`. The only logic is DTO mapping and `TestKind::parse` (an unknown test is refused with RE1's
    message).
  - `state` and `mark` go out as snake_case serde names, as the TS types expect.
  - The `ContainerDto::from` / `presets_of` refactor produces the same output as before.
  - `RuleUnitDto.short` is a plain mapping from `unit_names`.
- **RE3, the Rules list.**
  - The heading, the hint and "+ Rule" (adds the rule and selects it) are present.
  - The select button is the sentence, with `aria-pressed`.
  - The name input: its placeholder is `display_name` and its value is `name ?? ""`. Leaving the box or pressing Enter
    saves; Escape restores the old name and saves nothing.
  - The rules drag in their own `DndContext`, which shows the new order at once.
  - Delete asks first (Keep / Delete).
  - A failed rules read shows quietly, with no alert, and the cards stay.
  - Every write goes through `ruleChange`: the returned list replaces the state, and a failure sets the alert and
    re-reads `templateRulesList(template.id)`.
- **RE3, the conditions.**
  - The property picker lists only the comparable fields.
  - Each kind offers its tests.
  - The value control follows the kind: checkboxes (stale options ticked, then no longer offered once unticked), chips,
    nothing for yes/no, a number field with the unit's short name, and From/To for "between".
  - A dimension takes the field's first unit.
  - The texts "Pick a value" and "No longer in the <type> form" appear.
  - "+ condition" adds a local row that is saved when its property is chosen. × saves the list without that row.
- **RE4, the rule's shots on the cards.**
  - With no rule selected the editor renders CR7's DOM:
    - the body split is a fragment;
    - `data-mark` is absent;
    - `useSortable` is not disabled;
    - "Back to the template" is not shown.
  - A type card in a rule:
    - has no name input, no description and no Replace;
    - saves its framing through `templateRuleShotSet(rule, id, {left_out: false, …presets})`;
    - its × leaves the shot out with no confirmation, and it can never reach `removeContainer`;
    - when left out, it shows only "Bring back".
  - An added card is the full card over the rule-shot commands.
  - Only added cards have a drag handle. A drop whose active card is not `added` makes no call. Otherwise the order list
    is `moved(...)` over every shown id, left-out shots included.
  - The add tile calls `templateRuleShotAdd`.
- **NS, the New session dialog.**
  - Both paths, an existing item and a new one, go through `proceed` after `createSession`.
  - The session opens at once when the keys are `[]`, the type is empty, the keys read fails, `getForm` fails or no form
    field matches.
  - Otherwise the fields show in rule-key order with `INPUTS[kindOf]`, prefilled with `storedValue`. Typed kinds save on
    leaving the box (and on Open session); the other kinds save on change. A failed save shows an alert and the step
    stays open.
- **Tests.** Every row from C1 to C13 has a test at its boundary. Each asserts the row's exact outcome and would fail on a
  wrong one. I judged this by reading. For C3(b), C4(a), C7(b), C9(b), C11(b) and C13(c) I also traced the code path
  behind each assertion. No orphan tests.
- **Hard constraints.** H1–H8 hold:
  - no external platform write;
  - no RAW or file move;
  - no pixel work beyond CR8's example copy;
  - the commands are thin, and core has no Tauri dependency;
  - no platform literal added to core.
- **Guide.** `01_product.md`, `02_architecture.md` and `04_change_impact.md` are updated for all three units. The one
  sentence the fix must change is under R1-1.

## Findings

### R1-1: unticking the last option (or removing the last chip) saves nothing (B1, route: production)
- **What is wrong.** `apps/desktop/src/features/settings/RuleConditions.tsx`, `ConditionRow.save`, saves only when
  `complete(next.test, next.values)`. For an "is any of" condition, that holds back the save when the last ticked option
  is unticked, or when the last typed chip is removed. The editor then shows the box unticked and "Pick a value". The
  stored rule is unchanged: its sentence still reads "Table where Shape is Round", and it keeps choosing that rule for
  round tables. When the rule is opened again, Round is ticked again.
- **Evidence.** I ran a temporary Vitest probe in `__tests__/`, then deleted it (`git status` clean). The rule was
  "Shape is Round" with the field choices Round and Square. Unticking Round gave:
  - `templateRuleConditionsSet` calls: 0;
  - the checkbox: `unchecked`;
  - "Pick a value": shown;
  - the sentence button "Table where Shape is Round": still shown.
- **Authority.** `master_plan_corrections.md` §5 RE3: "every pick, tick, chip and number (on blur or Enter, when it
  parses) saves the whole condition list". RE1: "Conditions may be stored incomplete (a value count still short): the
  editor saves each pick". The plan's RE3 rows (CR9·C3(b), C7(b)) rely on it.
- **Correction.** Save every tick and chip change of an `any_of` condition even when the values become empty. CR8's
  service stores it as incomplete, and C3(a) already sends `any_of` with `[]`. Keep the "only when it parses" gate for
  number fields only (C4(a), handoff Assumption 1).
- **Files the fix may touch.**
  - `apps/desktop/src/features/settings/RuleConditions.tsx`.
  - `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx`: one untick-to-empty case beside C3(b) or
    C7(b), asserting the save with `values: []`.
  - `docs/guide/02_architecture.md`: the sentence "A pick saves the whole condition list once the values are complete
    for the test".

## Assumptions read (none contradicts the intention)
Handoff Assumptions 1–16 were read against RE, NS and 10G §11:
- **Assumption 1** (a test change whose numbers are not complete yet is held until they parse): consistent with
  C4(a)'s exact outcome. It does not cover ticks and chips; that gap is R1-1.
- **Assumptions 2–16** are delegated or smallest-option choices that fit the chapter: rules re-read when the template
  changes; the select button is the sentence; the rules' own `DndContext`; "+ Rule" selects the new rule; chips on
  Enter and on leaving the box; a flex row; the look of a left-out card; where the mark word sits; closing the dialog at
  the step just closes it; a failed `getForm` opens at once; an emptied field is cleared; the list of typed kinds; the
  `sku-entry` layout; the unit's short name; an unknown test refused. They go into the narrative at approval.

## Notes written to backlog
These are in `docs/implementation/backlog_corrections/CR9_rule_editor_and_session_fields.md`, the plan's notes file for
this milestone:
- A number condition accepts only `-?\d+(\.\d+)?`. A comma decimal or a leading dot is held silently ("Pick a value").
- A failed `templateRuleFields` leaves the property picker empty with no message.

## Lessons for the plans
- RE3's "every pick … saves" and C4(a)'s "after the From blur no save" pull in two directions. The implementer took the
  number rule ("when it parses") as a general gate. A plan that holds some saves back should name exactly which controls
  are held (numbers) and which always save (ticks, chips, yes/no), with one row for each kind of change that leaves a
  condition incomplete.

## Probe declaration
- One temporary test file, `apps/desktop/src/features/settings/__tests__/zz_cr9_probe.test.tsx`. I created it, ran it
  twice and deleted it. `git status --short` was empty afterwards.
- No production file was touched. No database or app state was involved (jsdom with mocks).

## Write perimeter of this review
- `docs/implementation/plans/CR9_rule_editor_and_session_fields.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_corrections/CR9_rule_editor_and_session_fields.md` (new).
- This handoff.
- No narrative (written only on approval). No commit.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
