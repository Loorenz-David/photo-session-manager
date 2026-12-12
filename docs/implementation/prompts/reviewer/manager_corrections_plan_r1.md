---
plan: manager_corrections
role: plan
round: 1
date: 2026-12-12
---
# Plan the Manager corrections track (MGC1–MGC4, book 09D E36–E37)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-manager` (git worktree, branch
`feature/manager-integration`, already merged once to main as PR #41; the build runs here). Write documents only. The
build runs unattended after you: every plan must be executable without a question; anything the book leaves open is a
**Delegated choice** or an implementer **Assumption**, never a card, unless it is a material semantic change.

## Gate and read order
Gate: `docs/intention/book/09D_manager_items_and_time.md` is RATIFIED; the owner's corrections are folded in as §15
entries 10–11, §16 card MG3-1, changelog E36–E37 (`16_changelog.md`). The list to plan is
`docs/implementation/corrections_manager.md` (MGC1–MGC4): plan exactly those, nothing else.

Read: `docs/process/flow.md` (§10 milestones of units), `docs/guide/README.md`, `02_architecture.md`,
`03_rules_and_principles.md`, `04_change_impact.md`; 09D §2, §4, §5, §6.4, §6.5, §15–§16 and the contracts they cite
(MC-MG9…MC-MG11, MC-MG14); `docs/implementation/master_plan_manager.md` (naming registry, topology, rules: reuse them);
the MG plans the corrections touch (`plans/MG3_activity_tracker.md`, `MG5_time_indicator.md`, `MG6_manager_search.md`,
`MG8_search_and_correction_screens.md`) and their backlog notes (`backlog_manager/MG3…MG8`); the code:
`apps/desktop/src/features/shell/Header.tsx`, `apps/desktop/src/features/manager/` (`PhotographerPicker.tsx`, the time
indicator, `ManagerGroup.tsx`, `ManagerPage.tsx`, `texts.ts`), `apps/desktop/src/phone/components/ManagerGroup.tsx`,
how shop results are rendered in the New session search (Mac and phone) — MGC1 reuses **that** card, not a copy —
`apps/desktop/src/components/settings-kit/`, `crates/core/src/services/work/` (launch reconciliation, `instanceId`),
`crates/integrations/src/work/`, the settings storage of the work tracker, `crates/testkit/`.

## Owner constraints
- **Milestones** (flow §10): one runner phase each, units ≤ 8 criteria, a `CHECKPOINT (not approved):` commit per unit,
  one review and one fix budget, one narrative each; strictly sequential. Expected: one backend milestone (MGC2, and
  any backend part of MGC1 such as dropping upholstery from the hit shape) and one screen milestone with
  `implementer: fable` (MGC1 cards on Mac and phone, MGC3, MGC4). Ids `MGC<n>_<slug>`, e.g. `MGCa_…`, `MGCb_…` — choose
  and register them.
- **UI:** no Claude Design; minimal and modern; the avatar is a **generic reusable part** in
  `components/settings-kit/` (with its own test), not page-local. The panel it opens reuses the kit's menu/popover
  parts if one fits. Nothing else in the header changes (Disk warning, camera dot, buttons stay as they are).
- **MGC2** must never take over another Mac's or another launch's activity than this Mac's own previous instance;
  `difficulty: high` for that milestone. The previous `instanceId` is persisted locally (choose where, register it).
- **Tests (flow §4):** one behaviour test per criterion row at its boundary; existing suites stay green except declared
  re-derivations (the MG5 indicator and MG2 picker tests that the avatar replaces, MG8 hit-card tests): list each with
  its old and new outcome. No test calls production Manager or Shopify; MGC2 against the fake Manager, plus one live row
  appended to `tools/manager_local/` live check if it fits in one unit (else a delegated note).
- **Guide:** update `docs/guide/` for what changes.
- **Manual try-out** per milestone in plain steps for the owner.

## Write
- `docs/implementation/master_plan_manager.md`: append a section "Corrections MGC1–MGC4" (milestones, registry
  additions, contract resolution per MGC, sequencing). Do not rewrite earlier sections.
- `docs/implementation/phases_manager_corrections.txt` (header comments like `phases_manager.txt`, then the ids).
- One plan per milestone in `docs/implementation/plans/` in the MG plans' format (frontmatter `phase`, `title`,
  `difficulty`, `projection: no`, `depends_on`, `implementer: fable` where it applies; Tracker line NOT_STARTED; units
  with criteria tables; Core mechanisms; Files expected to change; Delegated choices; Manual try-out; empty Review log).
- One narrative draft per milestone in `docs/implementation/narratives/`.
- `docs/implementation/STATUS_manager.md`: add the new milestones to the tracker table (NOT_STARTED).
- Handoff `docs/implementation/handoffs/reviewer/handoff_manager_corrections_plan_r1.md` (frontmatter `plan`, `role`,
  `round`, `state`, `date`, `actor`): files written, the phase map in plain lines, `⚠ OWNER DECISIONS REQUIRED (n)`
  (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do
not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_manager_corrections_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
