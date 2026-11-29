---
plan: corrections
role: plan
round: 6
date: 2026-11-29
---
# Plan the property rules for shooting templates (book 10G §11, changelog D25) — one or two milestones of the corrections track

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR7 are APPROVED (`docs/implementation/STATUS_corrections.md`). CR7 added the **frame position** to a container's
presets (`docs/implementation/plans/CR7_simple_view_and_frame_position.md`, contract FP in
`master_plan_corrections.md`). The owner decided **property rules** for shooting templates: read
`docs/intention/book/10G_shooting_templates.md` **§11 whole** (rules 1–7, the editor paragraph under rule 6 — "a
condition is three pickers in a row: property → condition → value", built from the description in the owner's
"simple, easy to use and understand, no pain" style, no design prototype — non-goals, acceptance A10–A16), the §3
amendment note, §4 (as amended by 10J MC-LV3), §5–§7, and changelog **D25** (`16_changelog.md`). Placement authority
since 10J: one current shot (`docs/intention/book/10J_live_preview.md` MC-LV3, `master_plan_live.md` CS contracts) —
the rule decides **which containers exist and their presets**; the current-shot mechanism is otherwise unchanged.
Process: `docs/process/flow.md` §10, §4, §7A; this track's §3 Perimeter rule.

## Where to look (verify before writing rows)
- Item properties: `crates/core/src/domain/attribute.rs` (18 `CoreType`s, `Definition`, `Value` canonical form,
  `Preset { item_type, group, layout }` = the fields of an item type's form, i.e. the metafields the person uses for
  that type; table `attribute_presets`); the item's live values (`form_get`, `FormField`). Which kinds §11 offers:
  choice/multi-choice ("is any of" the shop's options), boolean, integer/decimal/dimension/weight/rating (is, at least,
  at most, between; unit shown), short text ("is any of" typed values); none of the others. Canonical forms of
  dimension/weight values decide how a range compares (state the unit rule).
- Templates: `crates/core/src/domain/template.rs`, `services/templates.rs`, `mechanisms/template.rs`
  (`preset_values`, `shot_ratio`, CR7 frame position), `services/template_placement.rs`, `services/current_shot.rs`
  (next empty container in shooting order, Free, retake), the store (`crates/infra/src/sqlite/store.rs` template and
  container reads ~:170; `photo_places`), additive schema in `crates/infra/src/sqlite/ensure.rs` (new tables with
  `CREATE TABLE IF NOT EXISTS`, new columns additive; **no numbered migration**: the owner keeps older zips as
  fallbacks that must still open the data).
- Where the template is read for a session: the session view (Mac `apps/desktop/src/features/workspace/`, containers,
  template info window), the phone session view (`crates/integrations/src/phone/`, PH6 shots, dock, Next), the
  warnings / Back to template / Shift the rest back (10G §6).
- Editor: `apps/desktop/src/features/settings/TemplatesSection.tsx`, `TemplateExample.tsx` (cards, add tile, ×,
  presets, CR7 crop drag, save on every change).
- Session creation: `apps/desktop/src/features/sessions/NewSessionDialog.tsx` (+ `services/sessions.ts`): §11 rule 4
  "the session-creation step shows the properties the type's rules use so the person can fill them there" — reuse the
  item form's own field inputs where possible (find them under `features/`), saving to the item like the form does.

## What to plan (10G §11; outcomes there are the contract)
1. **The shared mechanism** (core, knows nothing of templates): conditions on item properties, all must hold, empty
   matches nothing, several values = "any of"; choose among candidate rules: most conditions wins, tie → list order.
   Pure, unit-testable, documented as a contract other features (10I measurement recording) will reuse.
2. **Rules on a template, stored as differences** (§11 rule 2): per type shot: framing override (split, shape, zoom,
   frame position) or left out; added shots (example, name, description, presets) with their place in final and
   shooting order among the type's shots; ordered rule list; a type shot deleted removes its overrides; a type shot
   added later appears in every rule. Define the **effective template** = type template ⊕ the chosen rule, with stable
   container identities so placed photos, `shot_container_id`, current shot and Back to template keep working; state
   how an added shot's id/numbering works and what final/shooting numbers the effective template gets.
3. **Applying it**: every reader of "the session's template" reads the effective template for the session's item
   (Mac session view, template info naming the rule, phone session view + Item drawer naming the rule, placement,
   current shot / Next, presets on fill, warnings, Back to template, Shift the rest back). §11 rule 4: re-chosen when a
   property changes while the session is open — shots not yet taken follow; nothing placed moves; a left-out shot
   keeps its photo until moved (say how it shows). Log one line when the rule in use for a session changes
   (`template.rule session= rule=|none reason=`), and add it to the guide's log table.
4. **Editor** (§11 rule 6 + the picker paragraph): Rules list under the type's cards; + Rule → conditions as
   property/condition/value rows (+ condition, ×), auto-name from the conditions until renamed, one-sentence read-back
   ("Tables where Extensions is 2"); the rule's shots on the same cards (changed/added marked, left-out shown and
   restorable); drag to order rules; delete with confirmation; save on every change. Simple: no new screens beyond
   what §11 says.
5. **Session creation** shows the properties the type's rules use (only those), prefilled from the item.

## Constraints
- Split into **one or two milestones** as sizing demands (the planner's call; e.g. CR8 = mechanism + storage +
  effective template + applying it, CR9 = editor + session creation; each with its own try-out). Ids
  `CR8_…` (`depends_on: [CR7_simple_view_and_frame_position]`) and, if split, `CR9_…`. Projection off; ordered units;
  ≤ 8 criteria per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Behaviour tests at boundaries: testkit suite for the mechanism, storage, effective template, placement/current shot
  with a rule (A11–A15), a reopened database and an old database without the new tables; vitest for the editor, the
  session-creation fields and the phone naming the rule. No camera, phone, Shopify or network.
- Format as `plans/CR7_simple_view_and_frame_position.md`. Manual try-out in owner words (a table type with rule
  "Extensions is 2", a chair rule "Quantity 7–12", A10–A16 as steps).
- Guide updates (flow §7A): `01_product.md` (shooting templates), `02_architecture.md` (the shared rule mechanism,
  effective template), `03`/`04` if a rule or coupling changes (attribute presets ↔ template rules: deleting a field
  from a type's form or a choice option a rule uses — say what happens and how the editor shows it), `05_working.md`
  log table. Amend master plan contracts (a short contract for the rule mechanism, one for the effective template).
- Apply the CR7 reviewer's planner lesson: when a row changes a rendered element, search every component that renders
  it; count fixtures by type, not by file name.

## Write
- `docs/implementation/plans/CR8_….md` (and `CR9_….md` if split); append to `docs/implementation/phases_corrections.txt`;
  amend `docs/implementation/master_plan_corrections.md` (names, contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r6.md` (as r5), the milestone(s) in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap 10G §11 leaves open.
Commit nothing. Change no code. Do not edit the book.
