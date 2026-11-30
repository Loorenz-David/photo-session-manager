---
plan: CR8_property_rules
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-30
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# CR8 property rules — review r1

**Verdict: APPROVED_WITH_NOTES.** No blocking finding (B1–B4). Two notes go to the backlog.

## Gate
- The plan's Tracker line read `IMPLEMENTED`.
- The checkpoints U1 `4ec68618`, U2 `b36c7dca`, U3 `b64c85c9` and close `8919bb2f` are all in `git log`.
- The working tree was clean at the start.

## Verified correct
**Perimeter.** `git show --stat` of the four checkpoints lists exactly the handoff's declared files: U1 5 paths, U2 17,
U3 25, close 5. Nothing is extra or missing. `store.rs` `session_rule` / `session_rule_put` (the plan lists them under
U3) were committed in U2. That is the same declared file, and only the unit differs.

**Checks (Review mode, each once, one at a time).**
- `cargo test -p psm-core --lib -- property_rules:: template::`: 36 passed.
- `cargo test -p psm-testkit --test suite -- cr8_template_rules:: cr8_rules_in_session::`: 36 passed (17 + 19).
- `cd apps/desktop && npx vitest run src/phone src/features/workspace`: 435 passed.
- `npm run typecheck`: clean.
- The implementer's full closing-gate stamp stands: the tree has not changed since the close checkpoint, and nothing
  contradicts the stamp.

**PR, the mechanism (`mechanisms/property_rules.rs`).**
- No floating point: i128 rationals, `checked_mul` in `compare` and `scale`, and an overflow gives `None`, which holds
  nothing.
- Every unknown case is false:
  - missing key, other integration or changed kind → `Unavailable`;
  - test that doesn't fit, wrong value count, non-canonical number or missing unit → `Incomplete`;
  - empty value → false;
  - a unit without a `unit_names` entry or MC-A1 factor → false.
- `between` takes its bounds in either order.
- `choose` replaces the best only on strictly more conditions, so a tie keeps the lower index.
- `rule_text` produces PR6's exact words (en dash, neutral unit name).

**ET, storage and the effective template.**
- Added shots live only in `template_rule_shots`, never in `template_containers`.
- `sqlite_sequence` is seeded once at 2^40 − 1, in `ensure_template_rule_tables` on every open. There is no numbered
  migration.
- `effective`:
  - orders type containers by their own number;
  - places added shots by `(rank, id)` per anchor, with unknown anchors last;
  - removes left-out shots after anchoring;
  - numbers each order 1…n;
  - merges changes field by field;
  - ignores changes for a container that is missing.
- ET4: `template_rules_forget_container` deletes the removed container's change rows and re-anchors each added shot to
  the predecessor in that order, behind the shots already anchored there. `template_delete` deletes rules with all
  their rows. `session_delete` deletes the session's `session_template_rules` row.

**RU, applying it.**
- `template_for_session` is read only by `settle` and the store's `photo_place_mark` (grep). All 15 readers go through
  `current_shot::template_of`, and each holds `&mut dyn StoreTx` inside `store.transaction`.
- On a change of rule, `settle`:
  - remaps every place row with a slot (Main, Condition and Deleted alike), using the stored slot map, or the type's
    current numbering when there is no row;
  - marks only a Main photo whose container left as placed by hand, with slot `NULL`;
  - re-derives Main positions through `renumber_main_with`;
  - writes no composition, classification or binding;
  - writes the row and one `template.rule` line.
- Same rule with other slots → the slots are rewritten and nothing else changes (10G §7). No rule and no row → nothing
  is written.
- Callers that read before `template_of` read only the `Photo` record (session id, classification), which a remap never
  changes. They read no stale place row.
- RU6: `AttributesService::act` announces the session unless the same step's release already announces it. Undo
  announces as before (p40 c7a now counts 2: the edit and the undo).
- RU7: `TemplateView.rule_name` / `item_type`, `PhoneSession.rule`, `PhoneItem.item_type`, the DTO and `bindings.ts`.
  The Mac line and the phone row use §6's exact texts, and the phone row appears only for templated sessions.

**Tests (flow §4).** All 70 rows have their named test, and each asserts the row's exact outcome at the row's boundary:
- C1–C8 call the real core functions.
- C9–C22 run in the suite against the real store and services.
- C23 is Vitest on the rendered dialog and the phone drawer.

None asserts a fixture or accepts several outcomes. C21(c) discriminates: before RU6 an edit announced nothing (p40 c7a
counted 1 for edit + undo). The earlier tests that changed are:
- the plan's construction-only list;
- `lv3_c24a`, which reads every drawer row (disclosed);
- `r6_a20` and `p40 c7a`, a direct consequence of RU6 (disclosed with the clause).

**Assumptions (20).** None contradicts the intention (10G §11) or PR/ET/RU/RE1. No. 4 accepts again a stale choice
value the rule already holds. It reconciles RE1's options check with RE3's "stale values ticked, every pick saves the
whole list" (see note 2). No. 5 follows `Definition::units()`, which is `None` when there is no list. The rest are
delegated shapes or the smallest option. The narrative states the ones the owner can feel.

**Hard constraints H1–H8.**
- H1: no external write.
- H2: no RAW is touched.
- H3: no pixels.
- H4: each `settle` runs inside one transaction, and repeating a read is a no-op.
- H5: no UI automation.
- H6: with no commerce integration configured there are no rules, and `settle` returns the type template.
- H7: conditions name generic attribute definitions (`integration`, `key`), as attribute presets already do.
- H8: the logic is in core services; Tauri only gains DTO fields.
- No secrets and no live services in tests.

**Guide (flow §7A).** `01`–`05` carry the rows the plan lists: the product row, vocabulary and book-pending, the
architecture of tables / `effective` / `settle`, the rule in `03`, the change-impact rows and the log table row.

## Findings
None blocking.

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR8_property_rules.md` (this track's notes file, as the plan names):
1. **The `template.rule` line can precede a rolled-back transaction** (Assumption 11). A failed caller leaves a log line
   for a change that wasn't stored, and the next read logs it again. Only the log is affected, never placement.
2. **Planner lesson for CR9:** RE1's table should state Assumption 4 (stale choice values a rule already holds are
   accepted on re-save) before CR9's editor relies on it.

## Mutation-probe declaration
None (flow §4: the regime is off). No production file was edited. The review ran tests only and wrote the files listed
below.

## Write perimeter
- `docs/implementation/plans/CR8_property_rules.md`: the Tracker line, plus a Review log entry appended.
- `docs/implementation/backlog_corrections/CR8_property_rules.md` (new).
- `docs/implementation/narratives/CR8_property_rules.md` (new).
- this handoff (new).

## Lessons for the plans
- RE1 vs RE3 on stale options (note 2).
- The plan lists `store.rs` `session_rule` / `session_rule_put` under U3. The implementer put them in U2, with the
  other StoreTx rule methods. That is harmless, but a unit's file list is easier to check when store methods are
  planned with the unit that declares them in the port.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
