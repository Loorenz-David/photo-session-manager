---
plan: uc_1217
role: plan
round: 1
date: 2026-12-17
---
# Plan Usage corrections 2026-12-17 — cut-out second look, views never wait, use another shot, trust save, export (book 08D §30, 08A §7B.7, §10A; changelog E44–E45)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-uc2` (git worktree, branch `feature/uc-2026-12-17`,
from `main` 638be4f4 plus the commit that adds the book amendments and `docs/implementation/corrections_2026-12-17.md`; the
build runs here). One lane. Write documents only. The build runs unattended after you.

## Gate and read order
Gate: book `08D_dimension_illustrator.md` §30 (and §27, §28.4, §29 it builds on); `08A_research_agent.md` §7B.7 and §10A
(the 2026-12-17 additions); changelog E44, E45 in `16_changelog.md`. The list to plan is `corrections_2026-12-17.md`: rows
UC21–UC26, nothing else.

Read: `docs/process/flow.md` (§4 tests, §4A test runs, §5, §9, §10 milestones of units, log v1.9), `docs/guide/README.md`,
`02_architecture.md`, `03_rules_and_principles.md` (§Fast data, one understanding), `04_change_impact.md`, `05_working.md`;
the evidence `docs/intention/evidence/usage_2026-12-17.md` (causes, numbers and code lines found by the orchestrator: verify,
do not trust blindly). Also `master_plan_uc_illustrator.md` and `master_plan_uc_review.md` (the previous round: registry,
predicate WR, RT.1–RT.4, FR, CS.1–CS.3), `plans/UCa_illustrator_runtime.md`, `plans/UCc_illustrator_accuracy.md`,
`plans/UCe_drawing_framing.md` (formats and the mechanisms you extend). The code: `crates/illustrate/src/`,
`crates/research/src/illustrator/` (`run.rs`, `trigger.rs`, `actions.rs`, `place.rs`, `setup.rs`), `crates/research/src/{export.rs,
store.rs,images.rs}`, `crates/infra/src/sqlite/guide.rs`, `crates/core/src/services/{template_placement.rs,template_rules.rs}`,
`crates/integrations/src/lib.rs` (illustrator noting), `apps/desktop/src-tauri/src/commands/{settings.rs,research.rs,
illustrations.rs,templates.rs}`, `apps/desktop/src/features/{settings,workspace,form}/`, `apps/desktop/src/lib/query/`.

Owner decisions already taken (do not reopen): the second look runs only when the first finds nothing inside the framing
(no change for photos that work today) and adds no paid call; a view is never left "waiting" while its container holds a
ready photo — it reuses the photo's existing AI drawing for its own lines (no new style call), shows the photo's latest
failure, or is queued; published sessions are still never drawn by themselves (§18); "Use another shot" is per (session,
view), wins over the container until "Back to shot N", is dropped by itself when the chosen photo is deleted or classified
out, and is Mac only; the choice list is the session's photos, Main first, then condition, then unreviewed, never deleted;
trust switches save at once (UCj's behaviour) and must stay saved; setup runs are exported, not skipped.

## Owner constraints
- **Milestones** (flow §10): one runner phase each, units of at most 8 criteria, a `CHECKPOINT (not approved):` commit per
  unit, one review and one fix budget, one narrative each; strictly sequential, in this order. Ids fixed:
  `UCn_settings_and_export` (UC25–UC26; Mac + small backend), `UCk_cutout_second_look` (UC21; backend),
  `UCl_views_never_wait` (UC22–UC23; backend + card wording; difficulty high; projection yes),
  `UCm_use_another_shot` (UC24; backend + screens; implementer: opus). Use exactly these ids as `phase` and file names
  (`plans/<id>.md`).
- **Implementers** (flow log v1.9): a milestone that is mostly screens carries `implementer: opus`; backend milestones carry
  no implementer line (runner default). Never `implementer: fable`.
- **No questions during the build.** Anything the book leaves open is a **Delegated choice** or an implementer
  **Assumption**, never a card, unless it is a material semantic change (then a card in your handoff, and say why the book
  does not answer it).
- **Tests (flow §4):** one behaviour test per criterion row at its boundary (service call, command, stored state, a fake
  adapter's received calls, window DOM with mocked services). The cut-out's second look is tested with a fake cut-out that
  answers per input image (the person-only full photo vs the framed crop); no test calls real Vision or a real provider.
  UC25 needs a window test that saves a switch, leaves Settings, comes back and sees it saved, then changes another switch
  and checks the command received both keys. UC26 needs an export test with a setup run (item 0) inside the range. UC22
  needs scan tests for each 12-17 case (set view replaced after drawing; template chosen after the shots with a drawn
  photo dropped in; failed photo) ending in a non-waiting card without a new style call where a drawing exists. Existing
  suites stay green except declared re-derivations: list each with its old and new outcome.
- **Fast data (guide 03):** window state from the shared kept views and change messages (TanStack Query keys,
  `lib/query/bridge.ts`); instant actions follow book 11 "Instant actions, one standard".
- **UI:** no Claude Design; reuse existing components (the card's action row, the photo thumbnails the session already
  shows, the settings kit), existing styles, no new colour. Texts in the feature's texts registry (`drawingWords.ts`,
  `trustWords.ts`).
- **Guide:** each milestone updates `docs/guide/` (01, 02, 04 rows) for what it changes (flow §7A).
- **Manual try-out** per milestone in plain steps for the owner (product words, no file paths outside the steps).

## Write
- `docs/implementation/master_plan_uc_1217.md` (new): registry additions (commands, DTO fields, card states, migrations,
  log lines, test module stems), contract resolution per row, delegated choices, declared re-derivations, sequencing.
- `docs/implementation/phases_uc_1217.txt` (new): the ids in order, one per line, a header comment.
- One plan per milestone in `docs/implementation/plans/` in the format of `plans/UCa_illustrator_runtime.md` (frontmatter
  `phase`, `title`, `difficulty`, `projection` (`yes` for UCl_views_never_wait only, else `no`), `depends_on` (the previous
  milestone; the first: none), `blocked_on: none`, `implementer` where it applies; Tracker line NOT_STARTED; units with
  criteria tables naming boundary, input, exact outcome and trace (book section / UC id); Core mechanisms; Files expected
  to change; Delegated choices; Manual try-out; empty Review log).
- One narrative draft per milestone in `docs/implementation/narratives/`.
- `docs/implementation/STATUS_uc_1217.md` (new): tracker table (NOT_STARTED), where the evidence is, the branch.
- Handoff `docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r1.md` (frontmatter `plan`, `role`, `round`, `state`,
  `date`, `actor`): files written, the phase map in plain lines, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do not
edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
