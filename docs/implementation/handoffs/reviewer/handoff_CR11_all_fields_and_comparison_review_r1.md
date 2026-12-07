---
plan: CR11_all_fields_and_comparison
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-30
actor: opus
---
# CR11 — All fields and the side-by-side comparison: review r1

**Verdict: APPROVED_WITH_NOTES.** No blocking finding under the B1–B4 rules (flow.md §5). All 55 rows have a
boundary test that would fail on a wrong outcome. Five notes are written to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate and perimeter
- Tracker line read `IMPLEMENTED`. Checkpoints `1d6cdc84` (U1), `b4f059cf` (U2), `096261b5` (U3), `4d8d13ba` (U4) and
  close `7db2061a` are all in `git log`.
- `git diff --stat 1d6cdc84^ 7db2061a` = the handoff's declared files (31 paths), nothing extra or missing.
  `p01_storage_identity.rs` is the construction-only entry the plan names.
- HEAD `4b00c69c` differs from `7db2061a` only by the review prompt. So the implementer's closing-gate stamp stands
  (workspace 3051, clippy, fmt, sidecar stub, typecheck, npm test 196 files / 1433).

## Checks run (Review mode, once each, foreground, one cargo at a time)
| Command | Result |
|---|---|
| `cargo test -p psm-core --lib mechanisms::property_rules::` | 44 passed |
| `cargo test -p psm-testkit --test suite -- cr11_all_fields:: cr11_comparisons::` | 19 passed |
| `cd apps/desktop && npx vitest run src/features/settings` | 35 files / 203 passed |
| `npm run typecheck` | clean |

## Verified correct
Full detail is in the plan's Review log, r1 entry. In short:
- **C1–C4, C8 (mechanism).** `comparable`/`fits` match the PR1 v7 table for all 18 kinds (C1(b) checks the full
  table). `holds_any_of` has one arm per kind as PR3 v7 says, with no guessing fallback (the `_` arm is reachable only
  for MediaList, which `fits` refuses). PR4 v7's extra `Incomplete` cases and PR6 v7's text (unit once at the end) are
  in place. Each inline row has a true and a false case on the real function.
- **C5–C7 (service).** `product.title` is read from `items.title` and never from a row. An unaccepted AI title cannot
  reach `items.title` (`title_follows` runs only on accept). `rule_fields` = every form field but photo lists. RE1 v7
  stores made-up values, trims texts and removes repeats by `name_key`, reads a comma as the decimal sign, and refuses
  boolean values other than yes/no. C7(c) shows each refusal leaves `rules(t)` unchanged.
- **C9–C13 (picker).** The UI follows RE3 v7 point by point: tests per kind, ticks plus typed chips, Yes/No ticks, stored
  `yes`/`no` shown as a tick and re-saved as `any_of`, comma decimals, "Not a number", and "Fields could not be read"
  with "+ condition" disabled. Each test asserts the exact `templateRuleConditionsSet` payload.
- **C14–C17 (comparison store and service).** The table matches CP1. CP2's resolution and refusals are in place, and a
  compared set's shot uses its effective presets. CP3 deletes in all four store sites inside their transactions:
  template, set, type container, and dropped added shot. The added-shot id space starts at 2^40 (ET3), so the id-only
  match cannot hit a type container. CP4: nothing outside the editor's service and commands reads the table. C16(c)
  discriminates (a revived row would resolve). C16(a) and C16(d) count raw rows.
- **C18–C19 (Compare on the card).** Picker steps, labels and ordering follow CP5. The comparison is shown per
  `(open set, container)`. The compared preview has no crop drag. A failed read is quiet.
- **Assumptions 1–7.** None contradicts 10G §12 or the contracts. All are given to the owner in plain words in the
  narrative.
- **H1–H8.** Hold: no external write, no RAW/pixel/automation path, no platform concept in core, commands thin. No
  secrets, and no live services in tests.
- **Earlier tests.** Changed exactly as the plan lists them.

## Findings
None blocking.

## Notes written to backlog
File: `docs/implementation/backlog_corrections/CR11_all_fields_and_comparison.md`. The plan names this file; the prompt
said `backlog.md`, which is recorded there as a plan lesson.
1. A money field's typed value is not checked in the editor. RE3 v7's number kinds leave money out, so "abc" is
   refused by the service with the section alert instead of the row's "Not a number".
2. The editor removes repeated typed values ignoring case, while the service uses `name_key`. Nothing visible goes
   wrong, because the returned list replaces the shown one.
3. C16(b) would also pass from the read-time filter. This is harmless: rule ids are AUTOINCREMENT, and C16(a)/(d)
   count raw rows. No test is requested.
4. "The same size" (10G §12 rule 6) is only partly true: `.template-compare-other`'s 10 px padding plus border makes
   the compared picture about 12 px narrower. jsdom cannot measure this. Route: owner try-out step 7.
5. Plan lesson: the corrections reviewer prompt names `backlog.md`, and the plans name `backlog_corrections/<phase>.md`.

## Lessons for the plans
- RE3 v7's "number kinds" list leaves money out, while PR1 v7 gives money canonical-decimal values. The next RE3 edit
  could treat money as a number kind in the editor (note 1).
- A row that relies on a "same size" layout promise can only be checked by hand in jsdom. Name the manual step in
  the row's trace (note 4).

## Write perimeter
- `docs/implementation/plans/CR11_all_fields_and_comparison.md` (Tracker line → APPROVED; Review log r1 entry)
- `docs/implementation/narratives/CR11_all_fields_and_comparison.md` (new)
- `docs/implementation/backlog_corrections/CR11_all_fields_and_comparison.md` (new)
- this handoff
- No production or test code touched, no probes (flow.md §4: no mutation regime), no archgraph delta, no commits.
