---
plan: master_sheet
role: plan
round: 1
date: 2026-12-24
---
# Plan the drawing sheet (E48, E50, E51) and dimensions at session creation (E49)

Repository root: this checkout, branch `feature/drawing-sheet`. Read `docs/process/flow.md` first: it is the
project's process authority and wins over your doctrine where they differ (no tester role, no named mutations,
behaviour tests at boundaries, one automatic fix then triage, narratives for the owner). Then `docs/guide/README.md`,
`03_rules_and_principles.md`, `04_change_impact.md`.

**Gate:** 08D §32, §32A, §32B and 10I §Dimensions when the session is created (rules 17–22) plus its contracts
MC-MT15…MT20 are RATIFIED (chapter 16 E48–E51; R-2…R-17 ratified, R-1 withdrawn by E51). The inventory handoff
`docs/implementation/handoffs/reviewer/handoff_drawing_sheet_inventory_r1.md` reports DONE; read it, including its
"For the planner" section. **E51 (§32B) wins over the inventory where they differ:** a view's size comes from its
confirmed "Drawn at" fields, not from its lines; there is no "Spans the whole piece" switch.

**Read only what the track touches:** `intention.md`; chapters 01 and 14 (M-DI8…M-DI15, M-MT10…M-MT12); 08D §5.4,
§6, §10, §16, §18–§23, §28, §30–§32B and MC-DI1…DI13; 08E (Settings › Views, the settings kit) as far as the view
card goes; 10I (whole chapter, it is the measuring sequence) with MC-MT6…MT20; 10G §11; 04 S-B.
Reuse the existing registries: `docs/implementation/master_plan.md` (§3 rules, §6 registry, §7 environment),
`master_plan_illustrator.md`, `master_plan_tape.md`, `master_plan_settings.md`. Name things only where new.

**Write:**
- `docs/implementation/master_plan_sheet.md` (thin, like `master_plan_native.md`): goal and pointers, standing
  rules by reference plus deltas, naming registry for what is new (tables/columns, e.g. the view's Drawn at
  storage on views and set views, commands, events, settings keys, test layout), environment as verified by running
  the commands (`cargo test` for the touched crates, `npm test`, `npm run typecheck`), tracker, sequencing;
- one plan per phase in `docs/implementation/plans/DS<n>_<slug>.md`;
- `docs/implementation/phases_sheet.txt` (one phase id per line, execution order);
- `docs/implementation/STATUS_sheet.md` (track memory, short).

**Phases.** Start from the inventory's suggested order, adapted to E51:
(1) Drawn at storage + the size function both Settings and the illustrator call + suggestion + Settings confirm
and warning; scale groups; seen from above;
(2) the sheet composition in `crates/illustrate` (exact fit, fixed metrics, rows, label placement, safe-area search
on geometry, deterministic PNG);
(3) one plan per product, recomposition keys, waiting / cannot-be-sized states, automatic start;
(4) file format, publish order, Redo published drawings, removal of the Exported shape setting;
(5) measuring by field key with the live set, measure-first order;
(6) New session on Mac and phone, page skipping, Properties without dimension fields, the Open session gate,
"Dimensions to take".
Merge or split where the sizes call for it; ≤ 8 criteria each. Mark `difficulty: high` on silent-failure phases.
Phases with screens carry `implementer: opus` (owner: no Fable); others use the runner default.
Each plan file: frontmatter `phase`, `title`, `difficulty`, `projection: no|yes`, `depends_on`, optional
`implementer`; Goal (and what is NOT in it) · Read-first · Files expected to change (paths must exist or be marked
new) · Core mechanisms (the only unit-testable functions) · Ordered tasks · Criteria table (row id, boundary, input,
exact outcome, trace to an M-id or contract) · Delegated choices · Manual try-out on this Mac (steps the owner can
follow) · Notes · empty Review log. Every phase that changes these features updates
`docs/checklists/native_and_cleanup_test_guide.md` only if it touches what that guide covers, and `docs/guide`
where the change-impact table asks.

Fixtures: the sideboard (160 × 71 × 45), the extending table (180 × 90 × 75, two 45 cm leaves) and a round table
from 08D §32 / MC-DI7. Never commit owner photos or data; tests use fakes (no live Shopify, no model calls).

Decision cards only for what the book truly leaves open; recommend an answer for each.

Handoff at `docs/implementation/handoffs/reviewer/handoff_master_plan_sheet_r1.md` (frontmatter
`plan: master_sheet`, `role: plan`, `round: 1`, `state`, `date`, `actor`): files written, the phase map (per phase,
in plain words: what it builds, what the owner can try after it), estimated size per phase,
`⚠ OWNER DECISIONS REQUIRED (n)`. Commit nothing; the orchestrator commits.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_master_plan_sheet_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
