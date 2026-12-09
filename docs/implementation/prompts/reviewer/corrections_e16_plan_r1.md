---
plan: corrections_e16
role: plan
round: 1
date: 2026-12-09
---
# Plan CR33: published sessions are not drawn on their own (changelog E16)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`).
**CR32 is being built in this same tree right now** (runner, Codex): read code, never edit it; touch only the files
named under Write. The build runs unattended after you.

## Authority
Book `docs/intention/book/08D_dimension_illustrator.md` §18 (rules 1–2) with §6 step 1 and §10's last bullet;
`16_changelog.md` E16; A10 (published sessions never reopen silently: `ChangedPill.tsx`, `published_changes`).

## What the orchestrator found (verify, do not trust)
- Work Mac log 2026-12-09 07:33–07:36 UTC: at start-up `illustrator_scan` (first turn: every session with an item,
  `crates/research/src/illustrator/trigger.rs` ~159–196) → `scan_session` (~205–310) queued `kind=draw` runs for
  sessions 132, 133, 134, 179 (two photos each: candidates = any view open, source ready, not drawn, no earlier
  `illustrate` run of the item for that photo). Nothing in the candidate rule looks at `published_at`.
- Each delivered drawing went through `store::put_illustration` (`crates/research/src/store.rs` ~955–975): a new
  `webp_sha` on a session with `published_at IS NOT NULL` bumps `change_seq` and inserts a `session_changes` row of
  kind **`app`** → `published_changes` (`crates/infra/src/sqlite/store.rs` ~900) sets `app_edits` → the pill says
  "edited in the app" (`apps/desktop/src/features/sessions/ChangedPill.tsx` `changeReasons`). DB on the work Mac: six
  `app` rows (T2-201126, T3-201126, Ch9-011226), raw_path NULL, 08:34:40…08:36:30 local.
- Other automatic paths that may start a run: the arrival/quiet timer path (`noted`, `quiet`), the place run queued by
  `redraw_lines` when `auto` is on (`actions.rs` ~250–270), anything else that calls `queue_illustrate` without a
  person's action. Inventory them all (`grep -rn "queue_illustrate\|RunKind::" crates/research/src`). Person-started
  ones (Draw, Redraw, Send back, tap the piece, Place points, correction) are untouched.
- `PublishedChanges` (`crates/core/src/domain/session.rs` ~31) is exported to TS (`services/bindings.ts`; regenerate
  with `cargo test -p psm-desktop export_bindings`); the phone may show the same reasons (check `apps/desktop/src/phone/`
  and the phone's session payload); the Sessions page reads it through the CR29 client (keys in `lib/query/`).

## What the plan must settle (delegated choices, record them)
- **One milestone `CR33_published_not_drawn`**, `depends_on: [CR32_database_stays_fast]`, difficulty low or medium,
  one or two units, ≤ 8 criteria each:
  - **Rule 1:** the automatic trigger (every automatic path found) skips a session with `published_at IS NOT NULL`;
    quiet timers of such a session are dropped; the automatic **no-call** line/value redraws (`redraw_lines` without a
    run, `redraw_values`) still happen; a `place` run that `redraw_lines` would queue automatically for a published
    session is not queued (the view stays `needs_points` as with `auto` off; say so). One log line when a candidate is
    skipped for this reason (`illustrator.skipped session=<id> reason=published`, once per session per app run, not per
    scan).
  - **Rule 2:** a new `session_changes` kind for drawings (name it, e.g. `drawing`, and `drawing_redrawn` for a
    no-call value/line redraw on a published session, or one kind plus a flag: decide), written by
    `put_illustration` instead of `app`; `PublishedChanges` gains the counts (fields named in the registry);
    `changeReasons` adds "New dimension drawing" / "n new dimension drawings" and "Dimension drawing redrawn" (exact
    texts in §6), and a drawing no longer sets `app_edits`. Existing `app` rows stay as they are (book §18 last
    paragraph). Same texts on the phone if it shows reasons.
- **Tests:** behaviour tests at the boundary: the start-up scan queues nothing for a published session with a view
  ready and never drawn, and still queues for an unpublished one; a person's Draw on a published session runs and marks
  it changed with the new line; a value redraw on a published session gives "Dimension drawing redrawn"; `changeReasons`
  for each kind; the existing illustrator suites (`crates/research/tests/`, `ID*`/`IC*` tests) stay green except tests
  that asserted `app_edits` from a drawing (named in the handoff).
- **Guide:** 04 (a new `session_changes` kind ↔ `published_changes` and `changeReasons`), 03 if a rule line fits
  (automatic AI work never starts on a published session).

## Write
- `docs/implementation/plans/CR33_published_not_drawn.md` (Tracker NOT_STARTED, empty Review log, same layout as
  `plans/CR31_phone_reads_one_client.md`).
- `master_plan_corrections.md` → **v19** (header line citing E16; a short §5 family **PD** for rules 1–2; §4 names;
  §6 texts; §8 points; §10 sequencing). CR32's planner wrote v18: build on it.
- `docs/implementation/phases_corrections.txt`: an E16 comment line in the style of the E15 line and the line
  `CR33_published_not_drawn` after `CR32_database_stays_fast`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e16_plan_r1.md`: files written, CR33 in five plain
  lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e16_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
