---
plan: corrections
role: plan
round: 7
date: 2026-11-30
---
# Plan rule sets, all fields, order per set and side-by-side comparison (book 10G §12, changelog D26) — one or two milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR9 are APPROVED (`docs/implementation/STATUS_corrections.md`). CR8 built property rules (mechanism, storage as
differences, effective template, applying it) and CR9 their editor and the New session fields
(`plans/CR8_property_rules.md`, `plans/CR9_rule_editor_and_session_fields.md`, contracts PR, ET, RU, RE in
`master_plan_corrections.md`). The owner used the editor and could not tell whether the cards showed the template or a
rule. Read `docs/intention/book/10G_shooting_templates.md` **§12 whole** (it amends §11 rules 1, 2, 6; rules 3, 4, 5, 7
unchanged), §11, §3, and changelog **D26**. The owner's screenshots showed the CR9 Rules list below the cards with a
rule open ("Sets", Quantity is any of 1–5) while the cards above looked like the template's.

## What to plan (10G §12; its outcomes are the contract)
1. **Sets in the editor** (`apps/desktop/src/features/settings/TemplatesSection.tsx`, `RulesList.tsx`,
   `RuleConditions.tsx`, `TemplateExample.tsx`): the Original as the first, permanent set; a set bar above the cards
   (Original, then sets in priority order; name, condition sentence, number of changed shots; previous/next; a list to
   jump; + Set); the open set's conditions/name/priority/delete edited in the set bar (the Rules list below the cards
   goes); the set frame and the "Editing set … · Original" line; × = Delete shot (Original, confirm) vs Leave out in
   this set. Rename user-facing "rule" to "set" everywhere it shows (Mac Template window "Set in use: …", phone ⋯
   drawer row, New session, log line wording may stay `template.rule`; state it). Code and storage names may stay.
2. **Order per set** (§12 rule 4): storage of a set's own final and shooting orders (additive schema only, `ensure.rs`,
   no numbered migration — older zips must still open the data), "Own order" / "Use the Original's order", a shot
   added to the Original later goes last in a set's own orders, a shot deleted from the Original leaves them; the
   effective template (ET) uses the set's own orders; placement, Next, Main/publish order and the phone follow. Verify
   that CR8's slot remap on a change of set (RU) still keeps every placed photo in its own shot when the orders differ.
3. **All fields, is any of for everything** (§12 rule 5): `crates/core/src/services/property_rules.rs` `rule_fields`
   today = the type's form fields of a non-core integration with a `comparable` kind
   (`mechanisms/property_rules.rs` ~:20: nine kinds). Widen to every field of the type's form, built-in (core) fields
   included, all kinds except photo lists; `any_of` for every kind (predefined values loaded as ticks; typed made-up
   values allowed and stored; comparison rule per kind stated: canonical JSON equality, text case/space rule, tags =
   any tag among the values, numbers by value, measurements via the existing unit factors); numbers keep is / at least
   / at most / between; built-in fields' values read from wherever the item holds them (PR2 `properties` reads only
   integration rows today — find the built-in values, e.g. the item's own columns). Comma decimals accepted
   (`RuleConditions.tsx` `isNumber`; CR9 backlog). "Fields could not be read" instead of an empty picker (CR9 backlog).
   Update the RE1 validation (made-up values are no longer refused for choice fields; the CR8 stale-option amendment
   folds in).
4. **Side-by-side comparison** (§12 rule 6): Compare on a card → item type (any other with a template) → set (Original
   first) → shot (thumbnails); shown beside the own shot at the same size, each with its own crop/presets; remembered
   per card per set (additive storage) until ×; a view only (nothing in sessions or on the phone; deleting the compared
   template, set or shot removes the comparison quietly — state it).
5. **Carry-overs:** CR7 backlog "a crop drag released within 300 ms of moving the zoom slider is lost"
   (`TemplatesSection.tsx` `useZoomDraft`); CR8 backlog "`template.rule` logged before commit" (emit after commit).

## Constraints
- **One or two milestones** as sizing demands (e.g. CR10 = sets editor + order per set + carry-overs; CR11 = all fields +
  comparison). Ids `CR10_…` (`depends_on: [CR9_rule_editor_and_session_fields]`) and, if split, `CR11_…`. Projection off;
  ordered units; ≤ 8 criteria per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Behaviour tests at boundaries: testkit suite (order per set through placement/Next/publish order, a set change
  mid-session with different orders, widened fields and any_of on each kind, built-in field values, comparison storage
  and its quiet removal, an old database), vitest for the set bar, frame/line, × wording, order switch, picker (all
  fields, ticks + typed values, comma), comparison picker and view. No camera, phone, Shopify or network.
- Keep it simple in the owner's style ("simple, easy to use and understand, no pain"); no design prototype; reuse the
  existing card, picker and drag components.
- Format as `plans/CR9_rule_editor_and_session_fields.md`. Manual try-out in owner words following A17–A22, starting
  from the owner's real "Sets" set on Armchairs.
- Guide updates (flow §7A): `01_product.md` (templates: sets, comparison), `02_architecture.md` (effective template with
  set orders), `04_change_impact.md` (form fields ↔ set conditions; deleting a template/shot ↔ comparisons),
  `05_working.md` if a log line changes. Amend master plan contracts PR, ET, RU, RE (dated, citing 10G §12) and add a
  short contract for the comparison.
- Planner lessons from CR7/CR8 reviews: search every component that renders a changed element; count fixtures by type;
  write rules an editor depends on into the contract before the editor's rows.

## Write
- `docs/implementation/plans/CR10_….md` (and `CR11_….md` if split); append to `docs/implementation/phases_corrections.txt`;
  amend `docs/implementation/master_plan_corrections.md` (names, contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r7.md` (as r6), the milestone(s) in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap §12 leaves open.
Commit nothing. Change no code. Do not edit the book.
