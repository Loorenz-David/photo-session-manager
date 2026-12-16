---
plan: uc_illustrator
role: plan
round: 1
date: 2026-12-16
---
# Plan Usage corrections 2026-12-16, lane I — the illustrator (book 08D §27–§29, changelog E39–E41)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-uc-illustrator` (git worktree, branch `feature/uc-illustrator`, from `origin/main` after the commit that adds the
book amendments and `docs/implementation/corrections_2026-12-16.md`; the build runs here). A second lane is planned at the
same time in another worktree: do not plan its rows. Write documents only. The build runs unattended after you.

## Gate and read order
Gate: book `08D_dimension_illustrator.md` §27, §28, §29 (and §6, §7, §18, §20, §25, §26 they amend or rely on); changelog E39, E40, E41 in `16_changelog.md`. The list to plan is lane I of `corrections_2026-12-16.md`: rows UC1–UC11 and UC14, nothing else.

Read: `docs/process/flow.md` (§4 tests, §4A test runs, §5, §9, §10 milestones of units, log v1.9), `docs/guide/README.md`,
`02_architecture.md`, `03_rules_and_principles.md` (§Fast data, one understanding; research hard rules), `04_change_impact.md`,
`05_working.md`; the evidence `docs/intention/evidence/usage_2026-12-15.md` (numbers and code lines found by the orchestrator:
verify, do not trust blindly); the corrections list `docs/implementation/corrections_2026-12-16.md` (the rows of your lane, and
§Shared files between lanes).

Also: `docs/implementation/master_plan_illustrator.md` (registry: reuse its names), `STATUS_illustrator.md`,
`backlog_illustrator/`; book `08E_view_assistant_and_settings_kit.md` (Views, examples, the assistant's line suggestions);
`10D_composition_and_framing.md` (the picture framing tool UC11 reuses); `08A_research_agent.md` §7 and §7B (the AI review
tab UC14 extends: lane R changes which suggestions it lists, lane I only adds a Drawings section at its end). The code:
`crates/illustrate/`, `crates/research/src/illustrator/`, `crates/research/src/runs.rs`, `service.rs`,
`apps/desktop/src-tauri/src/commands/illustrations.rs`, `apps/desktop/src/features/workspace/` (Dimension*), 
`features/sessions/ResearchPill.tsx`, `features/form/`, `features/compose/`, `lib/query/`.

Owner decisions already taken (do not reopen): local drawing setting default off and, when off, failed + reason +
wait for Redraw (no automatic retry); code drawings count as not drawn; a new photo in a view's slot is queued
automatically when it has no AI drawing; the illustrator may use measured values to place or check points; framing is the
same tool as pictures (turn, flip, straighten, crop); drawings in AI review count in the badge and the landing but never
hold back "All checked" or the writer. The owner could not name the off-centre sessions ("mostly chairs"): UC7's log line
and UC10's crop are the answer; no investigation milestone.

## Owner constraints
- **Milestones** (flow §10): one runner phase each, units of at most 8 criteria, a `CHECKPOINT (not approved):` commit per
  unit, one review and one fix budget, one narrative each; strictly sequential within the lane, in the order the list gives.
  The milestone ids are fixed: UCa_illustrator_runtime (UC1–UC7 backend: setting, code drawings, refusal result, overview entry + events, current photo, follow-up placing run, log line), UCb_illustrator_status_screens (UC1 toggle, UC3–UC4 screens: card states, refusal answer, pill, notice; implementer: opus), UCc_illustrator_accuracy (UC8–UC10, engine and app; difficulty high), UCd_drawings_in_review (UC14; implementer: opus), UCe_drawing_framing (UC11, backend + screens; difficulty high; implementer: opus). Use exactly these ids as `phase` and file names
  (`plans/<id>.md`, e.g. `plans/UCa_illustrator_runtime.md`).
- **Implementers** (flow log v1.9): a milestone that is mostly screens carries `implementer: opus`; backend milestones carry
  no implementer line (runner default). Never `implementer: fable`. Mark `difficulty: high` where the work is hard.
- **No questions during the build.** Every plan must be executable without a question; anything the book leaves open is a
  **Delegated choice** or an implementer **Assumption**, never a card, unless it is a material semantic change (then a
  card in your handoff, and say why the book does not answer it).
- **Tests (flow §4):** one behaviour test per criterion row at its boundary (service call, command, phone route, stored
  state, a fake adapter's received calls, window/phone DOM with mocked services). Existing suites stay green except declared
  re-derivations: list each with its old and new outcome. No test calls a real provider, Shopify or Bluetooth.
- **Fast data (guide 03):** window and phone state come from the shared kept views and change messages (TanStack Query keys,
  `lib/query/bridge.ts`; phone socket messages), never per-component copies of server state. Instant actions follow book 11
  "Instant actions, one standard" (guide 05_working "How to make an action instant").
- **UI:** no Claude Design; reuse existing components, the settings kit (08E) where a settings page uses it, existing styles;
  no new colour. Texts in the feature's texts registry.
- **Guide:** each milestone updates `docs/guide/` (01, 02, 04 rows) for what it changes (flow §7A).
- **Manual try-out** per milestone in plain steps for the owner (product words, no file paths outside the steps).

## Write
- `docs/implementation/master_plan_uc_illustrator.md` (new): registry additions (settings keys, commands, DTO fields, events, migrations, test module
  stems), contract resolution per row, delegated choices, declared re-derivations, sequencing, the shared-file rule.
- `docs/implementation/phases_uc_illustrator.txt` (new): the ids in order, one per line, a header comment.
- One plan per milestone in `docs/implementation/plans/` in the format of `plans/MTC2_mac_corrections.md` and
  `plans/MGCc_house_sku.md` (frontmatter `phase`, `title`, `difficulty`, `projection` (`yes` for UCe_drawing_framing only, else `no`), `depends_on` (the
  previous milestone of the lane; the first: none), `blocked_on: none`, `implementer` where it applies; Tracker line
  NOT_STARTED; units with criteria tables naming boundary, input, exact outcome and trace (book section / UC id); Core
  mechanisms; Files expected to change; Delegated choices; Manual try-out; empty Review log).
- One narrative draft per milestone in `docs/implementation/narratives/`.
- `docs/implementation/STATUS_uc_illustrator.md` (new): tracker table of the lane (NOT_STARTED), where the evidence is, the lane's branch.
- Handoff `docs/implementation/handoffs/reviewer/handoff_uc_illustrator_plan_r1.md` (frontmatter `plan`, `role`, `round`, `state`,
  `date`, `actor`): files written, the phase map in plain lines, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do not
edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_uc_illustrator_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
