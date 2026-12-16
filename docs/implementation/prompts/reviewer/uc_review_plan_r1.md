---
plan: uc_review
role: plan
round: 1
date: 2026-12-16
---
# Plan Usage corrections 2026-12-16, lane R — measuring, tape, writer, trusted fields (book 10I, 08C §7A, 08A §7B, 08B MC-A10; changelog E41–E43)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-uc-review` (git worktree, branch `feature/uc-review`, from `origin/main` after the commit that adds the
book amendments and `docs/implementation/corrections_2026-12-16.md`; the build runs here). A second lane is planned at the
same time in another worktree: do not plan its rows. Write documents only. The build runs unattended after you.

## Gate and read order
Gate: book `10I_measuring_tape.md` §Corrections after a work day 11–16 (and MC-MT5, MC-MT6, MC-MT12, MC-MT13, D46 they amend); `08C_publication_writer.md` §7A; `08A_research_agent.md` §7B; `08B_research_contracts.md` MC-A10 (the amendment); changelog E41, E42, E43 in `16_changelog.md`. The list to plan is lane R of `corrections_2026-12-16.md`: rows UC12, UC13, UC12–13 screens, UC15–UC20, nothing else.

Read: `docs/process/flow.md` (§4 tests, §4A test runs, §5, §9, §10 milestones of units, log v1.9), `docs/guide/README.md`,
`02_architecture.md`, `03_rules_and_principles.md` (§Fast data, one understanding; research hard rules), `04_change_impact.md`,
`05_working.md`; the evidence `docs/intention/evidence/usage_2026-12-15.md` (numbers and code lines found by the orchestrator:
verify, do not trust blindly); the corrections list `docs/implementation/corrections_2026-12-16.md` (the rows of your lane, and
§Shared files between lanes).

Also: `docs/implementation/master_plan_tape.md`, `STATUS_tape.md`, `backlog_tape/`,
`docs/intention/evidence/reekon_t1m.md` (device facts, hardware check P1–P9); `master_plan_writer.md`, `STATUS_writer.md`;
`master_plan_research.md` (§5 seams, §6 registry); book `08C` whole, `07A` MC-10, `08D` §25 (E25, the precedent for
approving at the publish confirmation). The code: `crates/core/src/services/measuring.rs`, `crates/integrations/src/measuring/`,
`crates/integrations/src/lib.rs` (`measuring_drawings`), `crates/integrations/src/phone/`, `crates/infra/src/sleep.rs`,
`crates/research/src/writer/`, `crates/research/src/config.rs`, `service.rs`, `runs.rs`, `rules/`,
`crates/core/src/mechanisms/publish_partition.rs`, `crates/core/src/services/{publish,attributes}.rs`,
`apps/desktop/src/features/{measuring,form,settings}/`, `apps/desktop/src/phone/`, `lib/query/`.

Owner decisions already taken (do not reopen): an AI-suggested property counts as filled; count fields never force
Properties; the item's own drawing per view, any approval state, else the example; keep the Mac awake while a measuring run is
open (battery cost accepted); trust works at **any** confidence with a per-field record shown beside the switch; conflicts always
listed; trusted values published at any confidence; a trusted title accepted at the publish confirmation; trusted values stay
replaceable by a later run; "Accept all" leaves trusted rows alone; the set-quantity question stays; the notes field is Mac only,
app-local, never published; a changed note shows a hint, never rewrites by itself; the owner's shop texts in the evidence are the
style examples. UCh changes the shipped instruction text (defaults) only; an owner-edited instruction is left alone and the
narrative lists what to add by hand. The `writer.trusted_keys` setting belongs to UCi (it shares the predicate), not UCh.

## Owner constraints
- **Milestones** (flow §10): one runner phase each, units of at most 8 criteria, a `CHECKPOINT (not approved):` commit per
  unit, one review and one fix budget, one narrative each; strictly sequential within the lane, in the order the list gives.
  The milestone ids are fixed: UCf_measuring_opens_and_drawings (UC18–UC19, backend + Mac + phone), UCg_tape_attends (UC20, backend; difficulty high; projection yes; the hardware check is a Manual try-out with the owner, not a criterion the build can run), UCh_writer_plain_words (UC15–UC17, backend + the note field and hint), UCi_trusted_fields (UC12–UC13 backend: settings keys, predicate, record, publish), UCj_trusted_fields_screens (UC12–13 screens; implementer: opus). Use exactly these ids as `phase` and file names
  (`plans/<id>.md`, e.g. `plans/UCf_measuring_opens_and_drawings.md`).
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
- `docs/implementation/master_plan_uc_review.md` (new): registry additions (settings keys, commands, DTO fields, events, migrations, test module
  stems), contract resolution per row, delegated choices, declared re-derivations, sequencing, the shared-file rule.
- `docs/implementation/phases_uc_review.txt` (new): the ids in order, one per line, a header comment.
- One plan per milestone in `docs/implementation/plans/` in the format of `plans/MTC2_mac_corrections.md` and
  `plans/MGCc_house_sku.md` (frontmatter `phase`, `title`, `difficulty`, `projection` (`yes` for UCg_tape_attends only, else `no`), `depends_on` (the
  previous milestone of the lane; the first: none), `blocked_on: none`, `implementer` where it applies; Tracker line
  NOT_STARTED; units with criteria tables naming boundary, input, exact outcome and trace (book section / UC id); Core
  mechanisms; Files expected to change; Delegated choices; Manual try-out; empty Review log).
- One narrative draft per milestone in `docs/implementation/narratives/`.
- `docs/implementation/STATUS_uc_review.md` (new): tracker table of the lane (NOT_STARTED), where the evidence is, the lane's branch.
- Handoff `docs/implementation/handoffs/reviewer/handoff_uc_review_plan_r1.md` (frontmatter `plan`, `role`, `round`, `state`,
  `date`, `actor`): files written, the phase map in plain lines, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do not
edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_uc_review_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
