---
plan: corrections_e16
role: plan
round: 1
state: DONE
date: 2026-12-09
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan CR33: published sessions are not drawn on their own (changelog E16)

**Summary.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24); book `08D` §18 (rules 1–2) and changelog
E16 are in the book (commit f2f14979). `master_plan_corrections.md` §5 stands in for the mechanism inventory on this
track; v19 adds the contracts before any row uses them (§5 **PD1–PD3**). One milestone on `feature/corrections-e13`:
`CR33_published_not_drawn`, `depends_on: [CR32_database_stays_fast]`, `difficulty: medium`, projection off, the runner's
default implementer (no `implementer:` key). 2 units, 6 criteria, 16 rows (4/2). Track totals, counted with `grep` in the
plan files: 33 milestones, 106 units, 415 criteria, 1,245 rows. I changed no code, committed nothing and did not edit the
book. CR32 was being built in the same tree; I only read its files.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_corrections.md` §8 (v19). Three belong in the
narrative: "n new dimension drawings" counts drawings delivered since the publish (a view drawn twice counts twice); a
drawing run already queued when the session is published still runs; an out-of-date drawing of a published session
waits for Redraw.

## Files written (full write perimeter)
- New: `docs/implementation/plans/CR33_published_not_drawn.md` (Tracker NOT_STARTED, empty Review log).
- Edited: `docs/implementation/master_plan_corrections.md` → v19 (header paragraph; §1 v19; §2 E16 row, the §5 list,
  the plan list; §3 CR33 bullet; §4.28; §5 **PD** (PD1–PD3) and the v19 notes; §6 v19 texts; §7 v19 line; §8 v19 points;
  §10 row, totals, per-unit list, sequencing and try-out lines).
- Edited: `docs/implementation/phases_corrections.txt` (the E16 comment line and `CR33_published_not_drawn` after
  `CR32_database_stays_fast`).
- New: this handoff.
- No code, no book, no guide, no other track's documents, no archgraph state. No commit.

## CR33 in five plain lines
1. When the app starts, when a photo arrives, or when a quiet time ends, it no longer starts a drawing for a session that
   has been published; it writes one log line per session saying so.
2. A line change that would need the model on a published session's drawing is handled as with automatic drawing off:
   no model call, the line left for "Place points".
3. Redraws that need no model call (a changed value, a moved line, placed points) go on as today, and the person's Draw,
   Redraw and Send back still work on a published session.
4. A drawing on a published session records its own reason: "drawing" when a run delivered it, "drawing redrawn" when it
   was redrawn without a call; never "edited in the app" again (the old marks stay).
5. "Changed after publishing" says "New dimension drawing" / "n new dimension drawings" and "Dimension drawing redrawn".

## Size
2 units: U1 the trigger's skip, the log line, the kinds written and counted (4 criteria, 11 rows; Rust: core, infra,
research); U2 the response, bindings, the note's words, the guide (2 criteria, 5 rows; desktop crate and window).
`difficulty: medium`: a missed automatic path fails silently (a published session is drawn again at the next start), and
the kind is written in one crate and read in another.

## What planning verified, and where it adds to the prompt
- **Confirmed:** the start-up scan is `illustrator_scan`'s first turn (every session with an item) → `scan_session`;
  nothing in the candidate rule reads `published_at`; `put_illustration` writes kind `app` on a new `webp_sha` of a
  published session; `published_changes` turns it into `app_edits`; `changeReasons` says "edited in the app".
- **Automatic paths inventoried** (`grep -rn "queue_illustrate\|RunKind::" crates/research/src`): exactly two —
  `scan_session`'s `draw` (reached by noted sessions, quiet timers and the first turn) and `redraw_lines`' `place` (only
  with `auto`). Every other caller is a person's action (`illustration_draw`, `_redraw`, `_use_other`, `_send_back`,
  `_tap_piece`). `RunTrigger::Illustrate` is inserted only in `queue_illustrate_with`.
- **New: the kind cannot be inferred from the stored row.** Use other attempt swaps the picture inside the same drawing
  row (same `drawing_id`), so `put_illustration` takes the kind from its caller (`DrawingChange`, a required argument;
  PD2 (b)). Its four callers that never write a new WebP pass `Redrawn` (inert).
- **New: Place points is a no-call redraw** (`replace_points` → `store_redrawn`), so it reads "Dimension drawing redrawn"
  (row C4(b)).
- **The phone shows no reasons** (nothing under `apps/desktop/src/phone/` reads `changes`): no phone change.
- **One existing test reads the old kind:** `id4_c12a_redraw_after_publish_marks_the_session_changed` (counted `app`);
  re-derived to `drawing_redrawn`. The TS `a10_changed_after_publish` test's `none` constant gains the two fields
  (typecheck). `a10_arrival_and_published_changes.rs` reads fields, so it compiles unchanged.
- **CR32 overlap:** CR32 edits `crates/research/src/store.rs` and `crates/infra/src/sqlite/store.rs` (uncommitted in the
  tree today); CR33 waits for CR32 APPROVED, and CR32's plan check (`cr32_query_plans`) judges CR33's two new reads
  (served by `session_changes_session`). Line numbers in the plan are marked approximate for that reason.

## Delegated choices (recorded in master plan §8 v19)
Two kinds (`drawing`, `drawing_redrawn`), not a flag; the kind set by the write path; every run's delivery (draw,
correct, place) is a new drawing; `new_drawings` counts rows, `drawings_redrawn` is a flag (the book gives one text);
the book's words with its capitals, after the Capture One reason and before "edited in the app"; published =
`published_at` set; a run queued before the publish is not cancelled; an out-of-date drawing of a published session
waits for Redraw; the skip logged once per session per service life, none when `auto` is off; the first turn still runs
the no-call redraws of published sessions.

## For the orchestrator (not done by this round)
- **Other tracks' documents made stale:** `master_plan_illustrator.md` §5 DI5.2, DI5.6, GS.7 (b), PB.6 and §4.8 (the v19
  notes of `master_plan_corrections.md` §5 say what each gains).
- **Fixtures:** the rows make a session published by writing `published_at` and `published_seq = change_seq` (the two
  columns the publish's completion writes); the trigger reads only `published_at`. Stated in the plan's "How to work".
