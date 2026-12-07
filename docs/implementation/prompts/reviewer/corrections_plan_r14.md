---
plan: corrections
role: plan
round: 14
date: 2026-12-06
---
# Plan "split reframe after the full photo; units in set conditions" (10G §16, changelog D33) — one milestone

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR24 are APPROVED (`docs/implementation/STATUS_corrections.md`). The contract: `docs/intention/book/10G_shooting_templates.md`
**§16** (and §11/§12/§14 for conditions, §15 for the split defect CR20 fixed), changelog **D33**, the instant standard
(`11_architecture_and_packaging.md`, D31; IA contract in the master plan). Earlier plans: `plans/CR20_split_reframe_and_set_photos.md`
(cause 1 and its repair), `CR21_instant_standard.md`, `CR22_instant_everywhere.md` (framing saves on the standard),
`CR19_…` (number tests), `CR10_…`/`CR11_…` (rule sets, MC-A1 units). Process: `docs/process/flow.md` §10, §4, §7A.

## Evidence (owner's work Mac, build 86900668, orchestrator's reading; the log is NOT in the repo — do not ask for it)
- `composition.repaired count=368` at start (CR20's repair ran).
- Session 218: `composition.refit photo=3384..3387 reason=off_shape from=2560x1707 to=9504x6336` at 15:15:37–16:00 as
  each master arrived ("master prepared in advance"); then `action.done kind=composition_set subject=session:218
  request=hxqbw26c-5 … outcome=refused:composition_invalid` (15:15:57) and `-6` (15:15:58); `-7` onward ok (the owner
  toggled Normal/Split). The refusal line names no photo, reason or frame.
- Other master sizes seen the same day: 9242x6161, 9315x6210 (Capture One crops), so the stored frame changes often.
- Arithmetic: a split rect fitted to 2560x1707 (1707 is 2560/1.5 rounded) and checked on 9504x6336 is off by about
  `2·r.w` px; the 1 px tolerance (`composition.rs validate` ~:122–160, Mac `features/compose/geometry.ts` `validate`
  ~:101–117) refuses it for any r.w > 0.5.
- Suspect (verify, state the cause with a reproducing test): after CR21/CR22 the Mac's compose/editor holds the view's
  frame from before the master arrived (instant view cache / "read once"), builds and pre-validates the rect on that
  frame, and `composition_set` validates against the stored (new) frame. Check every path that saves a framing (Mac
  editor drag/zoom/position/shape/Split toggle/apply framing/reset; phone framing; quick framing carry) and every
  place that reads the frame the editor uses.

## What to plan
1. **Fit, never refuse, on a frame change (§16 decision 2).** A framing save carries the frame it was made on (additive
   field on the Mac command and the phone route; older callers without it keep today's behaviour); the server, when
   that frame differs from the stored one, refits the rect to the stored frame with the existing refit (`refit_rect`,
   store.rs; QF/P58) before validating; a locked ratio / split within tolerance after refit is saved. The Mac's view
   updates its frame when the photo's frame changes (the change signal already carries photo changes — say which).
   The refusal log line gains `photo=… reason=… frame=WxH made_on=WxH`. Say whether the 1 px tolerance stays.
2. **Unit picker in set conditions (§16 decision 1).** `apps/desktop/src/features/settings/RuleConditions.tsx` (~:65,
   :136–153, :193 always use `field.units[0]`); stored `unit` already exists (`crates/core/src/services/template_rules.rs`
   ~:41, ~:152–164 validates it). Picker of the field's units, default = the unit the item form preselects for that
   field (find where the form decides it), else the first; changing the unit converts the typed numbers by MC-A1's
   factors (`crates/core/src/mechanisms/property_rules.rs` `NEUTRAL_UNITS`, `sameness.rs` `factor`) — the conversion
   rule lives in one place both sides use, or the Mac asks the server; existing conditions unchanged. The set's title
   ("… greater than 180 cm") shows the chosen unit. The phone's "Set in use" / set-fields step (CR24) and every other
   reader of condition text show the stored unit — search them all.
3. **The owner's case as a test.** A Sideboards type with a set "Width Dimension greater than 1800 mm" and the item's
   Shopify values Height 76 / Width 190 / Depth 42 with the shop's unit code `CENTIMETERS` (as the adapter stores it,
   with the field's `unit_names`): the set applies; with "Height Dimension less than 700 mm" added it does not; the
   same with the condition stored in cm (180). Proves the conversion from the shop's unit codes end to end.

## Constraints
- **One milestone** `CR25_split_frame_and_rule_units` (`depends_on: [CR24_phone_start_session]`). Projection off;
  ordered units; ≤ 8 criteria per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Additive schema only (`ensure.rs`); probably none — say. Phone wire additive (older phone page keeps working).
- Behaviour tests at boundaries: Rust testkit (a split framing made on the preview frame saved after the master
  replaced it → saved, refit, valid; same for a fixed shape; a save without `made_on` behaves as today; the refusal log
  line fields; the Sideboards case above; unit conversion on change); vitest Mac (editor's frame follows the photo's
  frame change; Split reframe right after a frame change is not refused — a fake whose stored frame differs; unit
  picker default and conversion; condition title shows the unit). No camera, phone, Capture One, Shopify, OpenAI or
  network in the suite.
- Planner lessons: search every component that renders a changed element (all framing save paths; all readers of
  condition text/unit); write the refit rule into the QF/IA contract before the rows.
- Keep it simple, the owner's style; no new visible UI beyond the unit picker.
- Format as `plans/CR24_phone_start_session.md`. Manual try-out in owner words: shoot a split template, then reframe
  on the Mac right after the full photo arrives (and on the phone); a set condition in cm; switch a condition from mm
  to cm and see 1800 become 180; the Sideboards set with only the width condition applies to a 190 cm sideboard.
- Guide updates (flow §7A): `04_change_impact.md` (framing saves ↔ the frame they were made on ↔ refit), `05_working.md`
  (the refusal log line). Amend master plan contracts (dated, citing D33): QF/IA (made_on + refit), the rule-condition
  unit.

## Write
- `docs/implementation/plans/CR25_split_frame_and_rule_units.md`; append to `docs/implementation/phases_corrections.txt`;
  amend `docs/implementation/master_plan_corrections.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r14.md` (as r13), the milestone in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap the book leaves open.
Commit nothing. Change no code. Do not edit the book.
