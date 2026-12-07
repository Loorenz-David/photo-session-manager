# Backlog: CR9_rule_editor_and_session_fields (reviewer notes; none of them blocks)

- **CR9 reviewer r1 (note): a number condition takes only `123` or `1.5`.**
  - `RuleConditions.tsx` `isNumber` is `/^-?\d+(\.\d+)?$/`. A comma decimal ("1,5"), a leading dot (".5") or "+2" is
    never saved: on leaving the box the row only shows "Pick a value", with no word on why.
  - Why it matters: someone who types a comma decimal thinks the value is saved, and the rule stays unused. Route:
    backlog. Fix shape: accept a comma as the decimal sign before saving (the service stores numbers canonically), or
    say "not a number" beside the field.
- **CR9 reviewer r1 (note): an empty property picker when the properties can't be read.**
  - `RulesList.tsx` turns a failed `templateRuleFields` into `[]` with no message. The property picker of a new
    condition then has no options, so a rule can't get a condition, and nothing says why (for example, no shop
    connected, or the shop's fields not read yet).
  - Why it matters: it is a dead end with no explanation. Route: backlog. Fix shape: a quiet line in the Rules area
    ("Properties could not be read."), as is done for the rules read.
