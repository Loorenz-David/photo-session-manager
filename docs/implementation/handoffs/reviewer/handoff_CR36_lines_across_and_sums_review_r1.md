---
plan: CR36_lines_across_and_sums
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus (pipeline-reviewer)
---
# Review — CR36 lines across what they measure, extension lines at the piece, sum lines (r1)

**Gate.** Passed. The tracker read `IMPLEMENTED`, and all six checkpoints exist in `git log`: `b5a2d235` (U1),
`901a0a71` (U2), `61977936` (U3), `d2614daa` (U4), `0e502094` (U5), `88b88ad3` (close).

**Context.** Codex built U1–U3 and stopped without notes, and Claude Opus built U4–U5. Nobody reviewed U1–U3 inside the
implement session, so this review read that code in full: engine, core, service, infra, research and commands.

## Verified correct
- **Perimeter.** Each checkpoint commits exactly the declared paths, including the handoff's declared extras
  (`id3_line_editor.test.tsx` re-derivations, `services/dimensionGuide.ts`, `lib/query/readGuard.ts`,
  `workspace.css`). The commits interleaved in the range (`31211d51`, `2c9de2ad`, `5906e61f`) are the 08E track's book
  and prompt and touch no CR36 path.
- **Checks (Review mode, run once, one cargo at a time).**

  | Command | Result |
  |---|---|
  | engine `cr36_` | 15 passed |
  | core `dimension_guide` | 14 passed |
  | research `cr36_ cr34_ cr35_` | 64 passed |
  | suite `illustrator::` | 118 passed |
  | vitest `src/features/settings` | 329 passed |

  The implementer's full-suite, clippy, fmt, typecheck and `npm test` stamp stands.
- **Review-mode greps.**
  - `line_key(` remains only in `part_count` and `drawn_lines`, which read one line's own field. Every value reader
    uses `line_keys`.
  - No drawn total is left.
  - The switch writes only `lines_snapshot=''` to `illustrations` and nothing to `session_changes`.
  - `redraw_shape` is called only for an unpublished session with no publish under way.
  - `crates/illustrate` has no PSM dependency.
- **C1–C5 (engine).**
  - `drawn_layout`: the extension start is the last opaque sample on the way to the line plus `0.25·tick`, or end plus
    gap when the way is clear. Measured ends, the line and the label equal `layout`'s, and with no mask the start is
    today's.
  - Across gap (rule ends only): the underside is searched upward from the gap row at the opening's centre, then
    `y = round(floor − h·(floor − underside))`, then the inner edges at y. It falls back to the given ends when the
    centre is solid. I re-derived 125 and 157 on the P mask.
  - Across lines take no row (`stacked_rows`) and no margin (`canvas_margin`).
  - The C5 composed-pixel tests bite on both directions.
- **C6–C7.**
  - Reader defaults: gap → Across, others Outside; height 0.5.
  - `trimmed` drops defaults, a height that is not on a gap Across, and both keys on a parts line.
  - `validate` refuses, in order: total, parts sum, duplicate member, height outside (0, 1), extent or parts Across.
  - The service skips Across lines for row conflicts. Across → Outside on a taken row moves to the next free row.
    `replace`'s place check covers Outside lines only.
- **C8–C9.** `line_spec` hands the resolved placement and height to the engine. An old line's snapshot is
  byte-identical. A placement or height change redraws through GS.7 with no call, and approval is kept.
- **C10.**
  - The slot is the largest over the Original and every set, plus 1. Members are stored in guide order, and a
    duplicate is refused at add.
  - `effective` keeps a sum only while all its members exist.
  - `dimension_remove`, `dimension_usage`, the set's leave-out of a dimension, and infra `replace` all drop sums that
    name a removed dimension.
- **C11–C13.**
  - `sum_value`: a decimal or list by `entries_cm`; a Dimension member by its unit's dmm; an unknown unit gives no
    number; a missing member means the line is not drawn.
  - `captions` writes "A + B: A has no value" / "A and B have no value".
  - Sum names appear in Place points and in `unplaced`.
  - The LC4 (e) re-key (`json_each(spec,'$.sum_of')`) keeps a field change from redrawing, and the next value redraws.
- **C14–C17 (editor).** Placement is shown for gap and spots lines only. The slider is 5–95 in steps of 5 and saves on
  arrow keys. Side and Row are hidden for an Across gap. A rule change drops the placement. "Sum of…" uses the set's
  command inside a set. A sum's rules have no Repeated parts. "Show the total" is gone, and a part rename saves
  `total: false`.
- **C18–C21.**
  - The switch is one transaction gated by `guide_lines_e19`, so it runs once. Original totals are converted first.
    Sets that hid the total get a `left_out` row on the new sum line before their own changes are converted. A set
    that turned the total on, or a set's own total, gets a set sum line on the first free row of the set's effective
    view. Gap specs are untouched.
  - `layout_version` is written beside every composed WebP. The only two writers of `webp_sha` are the run result and
    `store_redrawn`.
  - `redraw_shape` adds reason `layout`. `settled_placements` keeps the stored geometry and its origin, so a stored
    rule gap is recomposed Across, and only lines without geometry (the new sum) are placed by their rule with no call.
  - The recompose is idempotent. A published session is kept, and its converted sum appears at the next value change.
- **Tests.** Each of the 63 rows has a test at its boundary that asserts the exact outcome and would fail on a wrong
  one. None reads internals or counts internal calls (over-engineering test applied).
- **Assumptions 1–10.** None contradicts book `08D` §21. All are put to the owner in the narrative.
- **H1–H8.** All hold. Commands are thin (H8). No platform terms were added to core (H7). The switch and the recompose
  are idempotent (H4). No live service is used in the suite.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
`docs/implementation/backlog_corrections/CR36_lines_across_and_sums.md`, as the plan directs for this track:
1. The switch blanks `lines_snapshot` on published views too, so a later guide-line change does not redraw those views
   (GS.7 reads `''` as equal). An example is adding Width to the converted sum, which book rule 4 asks the owner to do.
   Untouched published views do redraw on the same change. The plan chose this design. The narrative tells the owner in
   "Not yet".
2. `captions` and `sum_value` disagree on a Dimension object without a string `value`: the sum is hidden and no member
   is named. Probably unreachable.
3. `line_set` / `set_line_set` on a sum slot do not refuse a member set that duplicates another sum on the view. The
   duplicate check runs only at add.
4. Until its flag is set, app start parses every stored spec. One unparseable row stops the store from opening, where
   before it failed only the guide read.

## Lessons for the plans
- C20/C21's "composed before CR36" can't be set up by `layout_version=0` alone, because today's engine recomposes to
  identical bytes. The implementer's stand-in WebP (assumption 7) is the right fixture. A future layout-version bump
  should name it in the plan.
- When a switch blanks GS.7 snapshots, the plan should say whether that applies to published sessions (note 1).

## Probe declaration
No production file was edited, even temporarily. My only writes are this handoff, the plan's Tracker line and Review
log entry, the narrative `docs/implementation/narratives/CR36_lines_across_and_sums.md` (it replaces the draft committed with the
plan in `42ec7389`, as flow §7 has the reviewer write it at approval), and the backlog file above.
Test runs wrote nothing outside the build folders. The pre-existing uncommitted change to
`docs/implementation/master_plan_settings.md` (another track) was left untouched.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
