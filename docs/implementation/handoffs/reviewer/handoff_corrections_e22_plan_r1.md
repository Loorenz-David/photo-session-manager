---
plan: corrections_e22
role: plan
round: 1
state: DONE
date: 2026-12-10
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan corrections_e22: CR37, a line with nothing to draw never blocks a drawing (book 08D §22)

**Summary.**
- **Gate.** Passed. The intention header reads RATIFIED (2026-10-24). Book `08D` §22 rules 1–3 and changelog E22 were
  ratified by the owner on 2026-12-10 (commit `41b8eed3`). HEAD at planning: `1fa30c8a` on `feature/settings-kit`.
- **Contract first.** `master_plan_corrections.md` v23 adds §5 **NV** (NV1–NV7 and the v23 notes on other contracts)
  before any criterion row uses it. It also adds §4.32 names, §6 v23 texts, the §7 tracker line, the §8 (v23) points and
  the §10 row, dependency and try-out paragraphs, plus the v23 header and the §1, §2 and §3 entries.
- **One milestone, two units:** `CR37_nothing_to_draw`. U1 (the research service, 7 criteria, 24 rows) → U2 (the card,
  the commands, the window and the guide, 4 criteria, 12 rows). Settings: `difficulty: high`, projection off, the
  runner's default implementer (Codex, or Claude Opus when Codex is out). It is not Fable: U1 is almost all Rust service
  logic, and U2's window change is one button and one line on an existing card. `depends_on: [CR36_lines_across_and_sums,
  VA5b_try_on_pieces]`.
- **Totals**, recounted with `grep` over the plan files: 37 milestones, 121 units, 485 criteria and 1,469 rows (v22 had
  36, 119, 474 and 1,433). Every unit has at most 8 criteria.
- **The orchestrator's findings were verified in code** (plan § "What planning found"):
  - The stool is blocked because `view_outcome` / `compose_view` treat an unplaced example line as blocking whether or
    not it has a value.
  - `needed_spots` and `example::lines_for` run over every line in `go` and in `redraw_lines`.
  - Rule lines are always placed, with no call.
  - Hand points are cleared by a source change, not by a guide-line change.
  - `put_illustration` upserts a fixed column list, so a new column survives every row write.
- **What I did not do.** I changed no code and made no commit. I did not edit the book, `master_plan_illustrator.md`,
  `master_plan_settings.md`, another role's files or other phases' tracker rows.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice E22 left open is recorded in §8 (v23) and stated in the narrative's "Choices made for you". The ones
the owner is most likely to notice:
- A "Not on this piece" mark is kept through a new photo. The book says it resets "only when the guide line itself
  changes".
- Switching Required on ignores a mark but does not erase it.
- Approval is asked again only when a drawing changes into Needs points.
- The one-time recompose touches only unpublished drawings that are Needs points.

## For the orchestrator (not owner decisions)
- **Book row.** In 08D §22 rule 2, the parenthetical "(as hand points are, §6)" does not match the code. Hand points are
  cleared by a source change (DI5.6) and kept through a guide-line change. The plan follows the rule's own "reset only
  when the guide line itself changes" (NV4 (e)). Suggested fix: drop the parenthetical, or say "unlike hand points".
- **Other tracks' documents made stale** (listed in NV's v23 notes for you to fold):
  - `master_plan_illustrator.md`: DI3.7, DI4, DI5.6, DI5.7, IS1, IS5 and GS.7 (b).
  - `master_plan_settings.md`: XC.1–XC.2. TO is unchanged.
- **A pinned literal changes.** `crates/research/tests/engine/cr36_lines.rs` ~527 asserts `LAYOUT_VERSION == 1`. The
  plan tells the implementer to turn it into a contract assertion (`>= 1`), because NV6 raises the version to 2. This
  edits a test from an approved phase, and the plan declares it.

## Files written (full write perimeter)
- **New:**
  - `docs/implementation/plans/CR37_nothing_to_draw.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/narratives/CR37_nothing_to_draw.md` (planning draft, marked as such; the implementer rewrites
    it).
  - This handoff.
- **Modified:**
  - `docs/implementation/master_plan_corrections.md`: the v23 header paragraph; the §1, §2 and §3 entries; §4.32; §5 NV
    and the v23 notes; §6 v23; the §7 line; the §8 (v23) points; the §10 row, totals, per-unit list, CR37 dependency
    paragraph and try-out paragraph.
  - `docs/implementation/phases_corrections.txt`: a comment line and `CR37_nothing_to_draw` appended.
- **Not written:** no code, book, guide, STATUS, archgraph or tool state. Nothing is committed. The orchestrator commits
  these files, as with earlier plan rounds ("plan: CR36… (E19), master plan v22").

## Phase map
**CR37_nothing_to_draw** (default implementer, high; after CR36 and VA5b)
- Only lines with a value that are not left out decide a drawing's state and are asked of the AI. A stool without a
  shelf is drawn and can be approved.
- A value typed later:
  - a line placed by a rule shows at once;
  - a line that needs the AI costs one place run (or Needs points with no call when the session is published or
    automatic drawing is off);
  - approval is asked again on a change into Needs points.
- "Not on this piece" on a Needs points card (not for required measurements), stored per drawing in
  `illustrations.not_on_piece`:
  - it is kept through Redraw, recomposes, value changes and a new photo;
  - it is dropped at the first composition after the guide line changes;
  - "<name> is left out · Show it again" undoes it.
- `LAYOUT_VERSION` 2: unpublished Needs points drawings from before are recomposed once, with no call and approval kept.
  Publishing is unchanged.
- 2 units, 11 criteria, 36 rows. Fakes only, no live or paid call. Guide files `02`–`05` are named in the plan.
