---
plan: uc_review
role: plan
round: 1
state: DONE
date: 2026-12-16
actor: Claude Opus 5.5 (pipeline-planner, implementation-planner doctrine; orchestrated)
---
# Planning of lane R of the usage corrections 2026-12-16, round 1: handoff

DONE. Gate passed: `docs/intention/intention.md` reads "Status: RATIFIED"; the amendments this lane builds exist at
`bbd5adc9` (`10I` §Corrections after a work day 11–16; `08C` §7A; `08A` §7B; `08B` MC-A10 amended paragraph; changelog
E41, E42, E43). Prompt: `docs/implementation/prompts/reviewer/uc_review_plan_r1.md`. Planned exactly the lane R rows of
`corrections_2026-12-16.md` (UC12, UC13, UC12–13 screens, UC15–UC20), nothing of lane I. Nothing committed, no code
changed, the book not edited.

Counts, derived from the plan files (rows: `grep -cE '^\| UC[f-j]·C[0-9]+\([a-z]\)'`; criteria: distinct
`UC<x>·C<k>`; units: `## Unit <n>` headings): **5 milestones, 12 units, 44 criteria, 153 rows**; every unit ≤ 8
criteria.
| Milestone | Units | Criteria | Rows | Implementer | Difficulty | Projection |
|---|---|---|---|---|---|---|
| `UCf_measuring_opens_and_drawings` | 2 | 8 | 30 | default | normal | no |
| `UCg_tape_attends` | 3 | 8 | 29 | default | high | **yes** |
| `UCh_writer_plain_words` | 3 | 11 | 39 | default | normal | no |
| `UCi_trusted_fields` | 2 | 10 | 34 | default | normal | no |
| `UCj_trusted_fields_screens` | 2 | 7 | 21 | opus | normal | no |

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner before the build. Every point the book leaves open is a delegated choice
(`master_plan_uc_review.md` §6, D-R1–D-R15), each one sentence in a narrative's "Choices made for you". Two things the
owner does are operational, not decisions: the tape hardware check (`10I` §16, UCg's Manual try-out), and, only if he
edited the writer instruction, adding the new rules by hand (listed in UCh's narrative, "Needs you").

## Files written (write perimeter; all new, all documents)
- `docs/implementation/master_plan_uc_review.md`
- `docs/implementation/phases_uc_review.txt`
- `docs/implementation/STATUS_uc_review.md`
- `docs/implementation/plans/UCf_measuring_opens_and_drawings.md`, `UCg_tape_attends.md`, `UCh_writer_plain_words.md`,
  `UCi_trusted_fields.md`, `UCj_trusted_fields_screens.md`
- `docs/implementation/narratives/UCf_measuring_opens_and_drawings.md`, `UCg_tape_attends.md`,
  `UCh_writer_plain_words.md`, `UCi_trusted_fields.md`, `UCj_trusted_fields_screens.md` (drafts; the reviewer rewrites
  each at approval)
- this handoff
No code, no `Cargo.lock`, no book or ledger file, no other role's prompt or handoff, no tracker row of another track or
lane, no `STATUS.md`. No commits. No archgraph in this repository. Nothing outside the repository. No cargo or npm
command was run (only reads, `git`, `ls`, `grep`).

## Phase map (plain lines per milestone)
**UCf_measuring_opens_and_drawings** — UC18–UC19; backend + Mac + phone; default implementer; 2 units, 8 criteria, 30 rows.
- Measure opens on Dimensions when the set fields are filled (an AI suggestion counts; count fields never force Properties).
- Each view shows the item's own drawing (any approval state, not removed or failed) with its placed lines, else the example; on the Mac and through the phone's file route.
- An open run's drawings refresh when the item's illustrations, a view's example or a view's lines change (`drawings_rev`, new internal event `GuideSaved`).
- Run ids are seeded from the clock, so a restart never shows a stale drawing.
- The owner can try: open Measure on filled and unfilled items, move a line while measuring, restart.

**UCg_tape_attends** — UC20; backend; default implementer; difficulty high; projection yes; 3 units, 8 criteria, 29 rows.
- While a run is open the adapter attends: Retry's power re-read and forget, retrieve an already-connected tape, continuous scan, retries 1-2-4-8 s then every 8 s, never "away".
- "Searching — press the tape's button" is a new status with the muted dot on both screens.
- Every Bluetooth step and disconnect is bounded at 10 s; Retry after Bluetooth off/on works.
- The Mac holds an idle-sleep assertion while a run is open.
- The owner can try: the hardware check of `10I` §16 (recorded in `reekon_t1m.md` §Probes).

**UCh_writer_plain_words** — UC15–UC17; backend + the note field and hint; default implementer; 3 units, 11 criteria, 39 rows.
- Lengths stated from the stored settings only; stored pre-A29 lengths upgraded once; the minimum is never padded.
- The shipped instruction in plain buyer words with the owner's defaults; 15 banned entries added; the owner's three shop texts as examples (English, Swedish translations).
- The safeguard drops questions about the item type, measurements, research values, shop-default condition fields; the quantity question stays.
- "Notes for the publisher" (app-local, Mac only, never published or researched) feeds the writer and the post-check's facts; "Notes changed · Write texts" hint.
- The owner can try: write texts and count the questions; type a note and see it used; publish and check the note is absent.

**UCi_trusted_fields** — UC12–UC13 backend; default implementer; 2 units, 10 criteria, 34 rows.
- `research.trusted_keys`, `writer.trusted_keys` (empty by default; exported with the writer settings).
- One core predicate `waits_for_review` used by the research counts, Accept all and a new DTO field for the window.
- Publishing freezes trusted suggestions at any confidence, keeps trusted conflicts pending, accepts a trusted title at the confirmation (feedback `trusted`, no undo step).
- The per-field record (last 100 checks) and its command.
- The owner can try: only by editing `settings.json` (switches come in UCj).

**UCj_trusted_fields_screens** — UC12–13 screens; `implementer: opus`; 2 units, 7 criteria, 21 rows.
- "Doesn't need my approval" switches with "a of n approved unchanged" in Settings › Research and › Writer.
- A save re-reads the form, research status and overview (so "Next to review" follows).
- The form's list, badge, landing, "All checked", Accept all and the Research panel's count read `waits_for_review`.
- One line in the AI review tab when only trusted values remain.
- The owner can try: flip a switch, research an item, see a shorter list.

## Process deltas (all in `master_plan_uc_review.md` §3)
- Milestones of units (flow §10), strictly sequential; each `depends_on` names the previous milestone; UCf has none.
- `implementer: opus` only on UCj; no `implementer: fable` anywhere; backend milestones carry no implementer line.
- No Bluetooth, OpenAI, SerpApi, Shopify or Manager in any test. The hardware check is never a criterion.
- Shared registries append-only; `FormDialog.tsx` / `AiReviewTab.tsx` hunks limited to selectors and one line (lane I
  UC14); `bindings.ts` regenerated; lane R merges first.
- Declared re-derivations, each with old and new outcome: `master_plan_uc_review.md` §8 (and in each plan).

## Findings beyond the corrections list (recorded in `master_plan_uc_review.md` §12; none changes semantics)
1. `points_get` already renders the drawing layer to a content-addressed file, so the item's drawing has a stable sha
   without a new illustrator method.
2. No app event fires when lines are set up on Settings › Views, hence the new `AppEvent::GuideSaved`.
3. btleplug 0.13.5 (the installed copy) has `retrieve_peripherals` and `clear_peripherals`, so no native code is needed;
   a retrieved peripheral has no advert, so the Serial Number check confirms it.
4. Core cannot read research settings: publish reads trust through a new `TrustSource` port, wired like
   `SettingsStockDefaults`.
5. `local.writer_note` would enter the writer's fields by the default visible-keys rule unless left out; the note joins
   the post-check's facts so names from it are not hits.
6. The corrections list names `reviewQueue.ts`: it exists at `apps/desktop/src/features/sessions/reviewQueue.ts` and
   needs no change (it reads the overview state UCi computes); UCj·C3(d) checks it follows a trust save.

## Notes for the orchestrator
- Start with `tools/pipeline/run_phase.sh phase UCf_measuring_opens_and_drawings` (the phases are in
  `phases_uc_review.txt`, not `phases.txt`).
- UCg's projection: anything but `PROJECTED_CLEAN` stops for you; amend `master_plan_uc_review.md` §5 AT / §7.3 or the
  UCg plan, never the book's §14 behaviour.
- **Book fold-back (wording only):** ledger M-MT4 still caps reconnect attempts at 5 per 60 s fast phase; `10I` §14
  supersedes that while a run is open. The plan holds M-MT4 only when no run is open (master plan §9). Please add "when
  no measuring run is open" to M-MT4 (`10I` ledger table and `14_measurement_ledger.md`) with the owner's E43.
- The build dir is absent in this worktree: UCf's first cargo command builds cold (budget it once).
- The framing of drawings on the measuring page (`10I` §12 "framed drawings are served framed") becomes true when lane I
  serves framed layers through `points_get`; lane I's plan owns that row.
