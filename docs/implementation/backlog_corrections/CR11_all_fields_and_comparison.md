# Backlog: CR11_all_fields_and_comparison (reviewer notes; none of them blocks)

- **CR11 reviewer r1 (note): a money condition's typed value is not checked in the editor.**
  - `RuleConditions.tsx` counts only integer, decimal, rating, dimension and weight as number kinds (RE3 v7 lists exactly
    these). So a money field's "is any of" box adds any text as a chip and saves it. The service then refuses "abc" with
    "not a number" and the section shows that as an alert, not the row's quiet "Not a number". A comma ("1500,50") is
    still read correctly by the service (`number_text`).
  - Why it matters: a small difference in feedback on the one number-like kind RE3 left out. Route: the next settings
    phase or a one-line RE3 amendment (add `money` to the editor's number kinds).
- **CR11 reviewer r1 (note): the editor and the service remove repeated values by different rules.**
  - The typed box skips a value equal to one already there *ignoring case* (`toLowerCase`). The service removes
    repeats by `name_key` (case, accents, punctuation and spaces folded). So "oak  table" next to "Oak table" is sent
    twice and the service stores it once. The answer replaces the list, so the person ends up seeing what is stored.
  - Why it matters: nothing visible goes wrong; it is two spellings of one rule. Route: none needed unless the editor
    starts keeping values the service does not return.
- **CR11 reviewer r1 (note): CR11·C16(b) would stay green without the set-side delete in `template_rule_rows_delete`.**
  - `comparisons()` already skips a row whose set no longer resolves, and `template_rules.id` is `AUTOINCREMENT`, so
    a leftover row can never reappear. C16(a) and C16(d) count the raw rows. C16(c) proves the container case, where
    rowids *are* reused. So the outcome the person sees is fully covered.
  - Why it matters: only table hygiene (a leftover row would sit unused). No test is asked for (flow §4: no tests for
    confidence). Route: none.
- **CR11 reviewer r1 (manual check): "the same size" for the two pictures is only covered by CSS.**
  - `.template-compare` is two equal grid columns, but `.template-compare-other` has `padding-left: 10px` and a 2 px
    border, so the compared picture is about 12 px narrower than the card's own. jsdom has no layout, so C19(a) checks
    the crop's geometry, not the rendered width.
  - Why it matters: 10G §12 rule 6 says "the same size". Route: the owner's try-out step (A22); if the difference shows,
    a one-line CSS change in the next settings phase.
- **CR11 reviewer r1 (plan lesson): the reviewer prompt names `docs/implementation/backlog.md`, and the plan names this file.**
  - These notes follow the plan (its "How to work this plan" and Review mode both name this file). Route: coordinator
    (the corrections track's review template could name `backlog_corrections/<phase>.md`).
