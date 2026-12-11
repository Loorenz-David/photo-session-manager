---
plan: corrections_e13
role: plan
round: 1
state: DONE
date: 2026-12-08
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan the corrections of 8 December (changelog E13) as three milestones

**Summary.** The gate passed: `intention.md` is **RATIFIED** (2026-10-24), and E13 and its amendments are in the book
(07 §Publish, 08D §17, 10G §12 rule 6, 06 §Page view). I wrote three plans that run strictly in order on
`feature/corrections-e13` (from `origin/main` df9b7e0d) and amended both master plans:
- `CR26_batch_and_compare`: 3 units, 8 criteria, 29 rows; `difficulty: medium`; `depends_on: []`.
- `IC4_piece_and_points`: 3 units, 12 criteria, 45 rows; `difficulty: high`; `depends_on: [CR26_batch_and_compare]`.
- `CR27_page_view`: 2 units, 5 criteria, 19 rows; `difficulty: medium`; `depends_on: [IC4_piece_and_points]`.

All three use the runner's default implementer (Codex; Claude Opus when Codex is out): no `implementer:` key, no
`fable`, projection off. Every unit has at most 8 criteria. No code changed, nothing committed, the book not edited.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Whatever E13 leaves open is a delegated choice, an implementer assumption, or a "Points recorded by planning" line
(IC4 plan; `master_plan_corrections.md` §8 v15; `master_plan_illustrator.md` §6 E13). The only behaviour change outside
E13's own wording is one the book itself names, 08D §17 item 1: "without a framing, the whole photo is the frame". So
with several objects and no framing, the object nearest the centre is drawn, where before it was the largest. The
narrative will say so.

## Write perimeter (complete)
| File | Change |
|---|---|
| `docs/implementation/plans/CR26_batch_and_compare.md` | new (Tracker `NOT_STARTED`, empty Review log) |
| `docs/implementation/plans/IC4_piece_and_points.md` | new (same) |
| `docs/implementation/plans/CR27_page_view.md` | new (same) |
| `docs/implementation/master_plan_corrections.md` | amended v15 (dated 2026-12-08, citing E13): header v15 paragraph; §1 v15; §2 sources row and plan list; §3 CR26/CR27 bullet; new §4.24; §5 CP v15 and BP v15 pointers, new **BA** (BA1–BA7), **PV** (PV1–PV6), "v15 notes on other contracts"; §6 v15 texts; §7 tracker line; §8 v15 points; §10 two rows, totals, gates, runner text |
| `docs/implementation/master_plan_illustrator.md` | amended v3 (dated 2026-12-08, citing E13): §2 IC4 row and IC counts; §3 IC4 bullet; §4.1, §4.3, §4.4, §4.6, §4.8 notes; new §4.10; §5 DI5.4, IS9, KG.3 amendments and new **PC** (PC1–PC6), **TP** (TP1–TP4), **DS** (DS1–DS5), **PP** (PP1–PP4); §6, §7, §9; §10 log v3 |
| `docs/implementation/phases_corrections.txt` | appended one comment line (E13, branch, cross-track order), then `CR26_batch_and_compare`, `CR27_page_view` |
| `docs/implementation/phases_illustrator.txt` | appended one comment line (E13, branch, gate), then `IC4_piece_and_points` |
| `docs/implementation/handoffs/reviewer/handoff_corrections_e13_plan_r1.md` | this file |

**Not touched:**
- code, the book, and `docs/guide/` (each plan names its guide edits for the implementer);
- `STATUS_corrections.md` (its working-tree change is the orchestrator's) and `STATUS_illustrator.md`;
- other roles' prompts and handoffs, other phases' tracker lines.

No archgraph in this repo. No scratch files, no build. No commit (git commands needed an approval this session could
not get; the perimeter above is from my own writes).

## Counts (derived with `grep`: rows = `^| <id>·C<k>(<row>)`, criteria = distinct `<id>·C<k>`)
| Milestone | Units | Criteria (per unit) | Rows (per unit) |
|---|---|---|---|
| CR26_batch_and_compare | 3 | 8 (3, 3, 2) | 29 (13, 10, 6) |
| IC4_piece_and_points | 3 | 12 (4, 4, 4) | 45 (18, 13, 14) |
| CR27_page_view | 2 | 5 (1, 4) | 19 (4, 15) |
| **Total** | **8** | **25** | **93** |

Track totals after this round:
- **Corrections:** 27 milestones, 89 units, 352 criteria, 1,029 rows.
- **Illustrator corrections IC1–IC4:** 4 milestones, 11 units, 37 criteria, 137 rows. The earlier "2, 7, 23, 83" did
  not count IC3.

Coverage:
- E13 (1) → CR26·C1–C6.
- E13 (5) → CR26·C7–C8.
- E13 (2) 08D §17 item 1 → IC4·C1–C8 and C12.
- Item 2 → IC4·C9–C10.
- Item 3 → IC4·C11.
- E13 (6) → CR27·C1–C5.

Every new contract (BA, PV, CP v15, BP v15, PC, TP, DS, PP) is cited by at least one row's trace cell.

## Phase map (five plain lines each)
- **CR26 — batch actions and Compare within the type.**
  1. Any session that is not published can be ticked on the sessions list.
  2. "Review & publish N" counts and opens only the ready or failed ones.
  3. A white ⋯ on the dark bar runs Research again or Write texts again for every ticked session.
  4. The toast says exactly how many were queued and how many skipped (busy, no photos, research not finished, a missing key).
  5. Compare also offers shots of the same item type, listed first, never the card's own shot.
- **IC4 — the piece, the drawings with the session, Place points.**
  1. The cut-out keeps the object that lies most inside the shot's framing, not the largest one in the photo.
  2. The photographer can tap the right object on the photo; it is redrawn as a correction and remembered until the framing changes.
  3. The run's trace says which object was kept and how many were seen.
  4. Drawings are asked for when the session opens, shown at once for a session seen before, preloaded, and their list time is logged.
  5. Place points lists every line by name and moves only the one picked.
- **CR27 — the page view.**
  1. G, or a button in the panel's top bar, switches the photo panel to the page view.
  2. It shows only what publishing sends to the gallery, in publish order (Main photos, then unreviewed), from the publish rule itself.
  3. Each photo appears framed as it will be cropped, two per row, a split photo as its two halves; no headings, numbers or badges.
  4. The panel is twice as wide while it shows; a click shows the photo on the stage, and nothing is edited there.
  5. The choice is remembered across sessions and restarts (`localStorage` `photos.view`).

## Estimated size
From the CR and IC precedents per row, this project's implementer, including review and at most one fix.

| Milestone | New code | Time |
|---|---|---|
| CR26 | ~900 lines Rust and TS (two engine entries, two commands, the bar and menu, the picker) | ~2–2.5 h |
| IC4 | ~2 200 lines Rust and TS (choice rule, port, Vision, `source_box`, unit identity, tap table and action, cache, Place points, tap UI) | ~4–5 h |
| CR27 | ~500 lines Rust and TS (one read and command, the page view, its toggle and CSS) | ~1.5 h |

## Findings for the orchestrator (technical; none needs the owner)
- **F1 — Run again does not refuse a busy session** (`runs.rs::run_again` :393–424). Your finding 1 said it does.
  - It refuses only creation-blocking prerequisites: a queued run becomes `manual`, otherwise a `manual` run is queued
    even beside a running one.
  - So the book's "research queued or running → skipped" cannot come from looping the single command. It also cannot
    be reported that way.
  - BA2 decides it in one engine call over the existing path. The single Run again is unchanged.
- **F2 — The writer's request never asks whether research finished** (`writer/run.rs::request_decision` :164–192).
  - BA3 adds "the latest research run is `finished` or `stopped_at_cap`" for the batch only, using the existing
    `write_texts` origin.
- **F3 — "Unreviewed photos excluded (N2)" in your finding 6 is the older rule.**
  - Changelog 44 (1) replaced it for publishing: `frozen_main` publishes the unreviewed photos after the Main ones, and
    the confirmation says so.
  - PV1 reads `PublishService::split`'s own result, so the page view shows what the shop page will show.
  - If the owner meant to hide unreviewed photos in the page view, that would be a new book decision. It is not
    planned here.
- **F4 — The cut-out unit would reuse a wrong choice.** Its identity is `{"photo": id}`, and `Ctx::unit` reuses a
  committed unit with the same fingerprint (`stages.rs` :497–517). PC5 adds the framing revision, the tap and a rule
  version to the identity. IC4·C5(d) proves it.
- **F5 — No inverse of the framing exists.**
  - The renderer maps turned to source coordinates inline (`render.rs` `Turned::source`, the straighten sampler).
  - PC4 adds `mechanisms::composition::source_box` with the renderer's exact conventions. IC4·C3's expected values
    were computed by hand from them.
- **F6 — `illustrations_list` computes the session's template view twice**: inside `guide_of_session`, then
  `session_view_at`. DS5 measures first and fixes this only above a 30 ms median.
- **F7 — The framing in the fixtures must be valid for shape `original`**: equal width and height fractions. IC4's
  rects are chosen that way, e.g. `(0.30, 0.25, 0.40, 0.40)`.
- **F8 — Cross-track order.** The gate is each plan's `depends_on` Tracker line, checked by the implementer
  (`tools/pipeline/templates/implement.md`), not by `run_phase.sh`. CR27 is listed right after CR26 in
  `phases_corrections.txt` but needs IC4 approved, so launch it only after IC4. Both phases files' comment lines state
  the order.
- **F9 — Stale rows other tracks hold** (fold them if you wish; nothing here edits them): `master_plan_research.md`
  MC-A6 and `master_plan_writer.md` WC3 are unchanged in behaviour, but now have batch callers (BA notes).

## Environment
Unchanged from `master_plan_corrections.md` §9 and `master_plan_illustrator.md` §8. The Vision rows
(`IC4·C4(c)`–`(d)`) need macOS outside the Codex sandbox; a failure inside it is environmental.
