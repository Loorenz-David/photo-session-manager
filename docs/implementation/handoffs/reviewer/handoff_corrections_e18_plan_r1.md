---
plan: corrections_e18
role: plan
round: 1
state: DONE
date: 2026-12-09
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan CR35: the exported drawing's shape is a setting, square by default (changelog E18)

**Summary.**
- **Gate.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24). Book `08D` §20 (rules 1–5) and changelog
  E18 are in the book (HEAD e1c2f4ae on `feature/corrections-e13`). `CR34_lengths_in_cm`'s Tracker line reads APPROVED.
- **Contracts.** `master_plan_corrections.md` §5 stands in for the mechanism inventory on this track. v21 adds the
  contracts before any row uses them (§5 **ES1–ES5**).
- **The milestone.** One milestone, `CR35_export_shape`:
  - `depends_on: [CR34_lengths_in_cm]` (APPROVED);
  - `difficulty: medium`, projection off;
  - the runner's default implementer (no `implementer:` key);
  - 2 units, 10 criteria, 31 rows (U1 6 criteria / 22 rows, U2 4 / 9).
- **Track totals**, counted with `grep` in the plan files: 35 milestones, 114 units, 453 criteria, 1,370 rows.
- **What I did not do.** I changed no code, committed nothing, and did not edit the book or the guide.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_corrections.md` §8 (v21) and stated in the
narrative's "Choices made for you". The ones the owner is most likely to notice:
- the first start of this version redoes every unpublished drawing as a square, once, at no cost;
- a session in the middle of a publish is left alone until the publish ends;
- the card's checker pattern now outlines exactly the drawing, so the frame is visible.

## Files written (full write perimeter)
- **New:** `docs/implementation/plans/CR35_export_shape.md` (Tracker NOT_STARTED, empty Review log, the CR33 layout).
- **Edited:** `docs/implementation/master_plan_corrections.md` → v21:
  - the header paragraph (v21, citing E18);
  - §1 v21;
  - §2: the E18 row, the §5 list and the plan list;
  - §3: the CR35 bullet, with the rule-17 paragraph;
  - §4.30;
  - §5 **ES** (ES1–ES5) and the v21 notes;
  - §6 v21 texts;
  - §7 v21 line;
  - §8 v21 points;
  - §10: the row, totals, per-unit list, sequencing and try-out paragraph.
- **Edited:** `docs/implementation/phases_corrections.txt` (the E18 comment line, then `CR35_export_shape` after
  `CR34_lengths_in_cm`).
- **New:** `docs/implementation/narratives/CR35_export_shape.md`.
- **New:** this handoff.
- **Not touched:** code, the book, the guide, other tracks' documents and archgraph state (none in this repo). No commit.

## CR35 in five plain lines
1. The engine frames the whole composed drawing (piece, lines, numbers, border) inside the chosen shape at the 1600 px
   long edge, centred, the rest transparent, never cropped; As drawn is today's output, unchanged.
2. Settings → Illustrator → Exported shape (`illustrator.export.shape`): Square (1:1) by default, three portraits, two
   landscapes, As drawn; read live, validated, a damaged value reads as 1:1.
3. Every composition of a delivered drawing (every run, value and line redraws, Place points) uses the setting and
   records the shape per drawing; the highlight and reference renders and Keep as guide stay as drawn.
4. A change of the setting (and the first start of this version) recomposes the drawings of unpublished sessions with no
   call, approval kept, once; never a published session, never one in the middle of a publish, never an out-of-date one.
5. The card and the large view draw the transparency pattern on the drawing itself, so the frame that will be published
   is the frame that is approved.

## Size
| Unit | Builds | Criteria | Rows |
|---|---|---|---|
| U1 | the frame, the setting, every composition, the renders | 6 | 22 |
| U2 | the recompose on change, the card and large view, the guide | 4 | 9 |

`difficulty: medium` (the prompt's). Three failures would be silent: every drawing recomposed at every start (no record
of the shape), a published session marked changed by the setting, and a frozen upload's file deleted under a publish.
Each is guarded by one contract clause and one row (ES3 (c) / C7(b), ES4 (g) / C7(c), ES4 (b) / C9(a)).

## What planning verified, and where it adds to the prompt
- **Confirmed: one composition, two composers.** `compose` is one pass, so framing its output afterwards moves the
  piece, lines and labels together by construction (ES1 (c)). The delivered WebP is written only by the run's result and
  `recomposed` (`put_webp` at `run.rs` 831, `actions.rs` 228); both go through `place::compose_view` → `place::webp`.
  The two other `place::webp` callers are renders (`illustration_render`, `reference_render`).
- **Confirmed: Keep as guide never composes** (`webp_lossless(&cleared.drawing)`), so book rule 5 needs nothing there.
- **Confirmed: an unpublished recompose writes no `session_changes` row** (`put_illustration`'s `published_at IS NOT
  NULL` guard), as the prompt asked to verify.
- **New: no settings hook exists.** The `illustrator` slot is read live and is in the no-rebuild list, so nothing tells the
  illustrator it changed. ES4 (a) compares the setting with the last one the runner's turn saw and scans every session
  once on a change.
- **New: the shape is stored, not derived.** Every fixture drawing is square (1254 × 1254) and a chair as drawn is already
  1600 × 1600, so the WebP's size cannot tell a 1:1 frame from an as-drawn square. `illustrations.export_shape` (ensure
  step, default `as_drawn`, the `lines_snapshot` precedent) makes the decision exact and idempotent. The research rows
  use a cropped `wide()` drawing (1254 × 836, the piece intact per `expected.json`) so 1:1 and As drawn differ.
- **New: a publish under way must not be recomposed.** `upload_drawings` reads the frozen WebP by its sha, and
  `forget_files` deletes a replaced WebP that no row references (`sha_in_use` ignores publish items). A session is
  unpublished for its whole first publish, so ES4 (b) skips sessions whose latest confirmed publish item is held,
  preparing, uploading, updating or describing (row C9(a)). The same hazard exists today for a value redraw during a
  first publish; it is not changed here (see "For the orchestrator").
- **New: out-of-date drawings are excluded** (ES4 (h), row C8(b)): `recomposed` derives the state from the compose, so
  recomposing an `out_of_date` drawing would make it read as current.
- **New: a drawing that cannot be read is skipped with a line** (ES4 (f), row C9(b)); otherwise a missing file would stop
  the session's whole scan at every start.
- **New: the card hides a non-square frame today.** The `checker` pattern sits on the card's square box and the large
  view's body, so a 4:5 drawing looks the same as a square one. ES5 moves it onto the image (rows C10(a), C10(b)).
- **Rule 17.** No row's observable is owned outside this repo (§3 CR35): the rows compare our framed output with our own
  As drawn output, never with a third-party rendering.
- **Declared additions, named in the plan:** the `ComposeOptions` literals of `cli.rs` and `id1_render.rs` (four); the
  exact `illustrations` column lists of `p01_storage_identity.rs` and `id2_guide.rs`. Only `id2_c15b` reads a delivered
  drawing's size, and its "long edge 1600" holds for every shape.

## Delegated choices (recorded in master plan §8 v21)
- **Labels:** the prompt's; ordered from square outward (4:5, 3:4, 2:3, then 4:3, 3:2), As drawn last.
- **Rounding:** 2:3 / 3:2 → 1067 px (half away from zero).
- **The frame comes after today's composition:** the border is kept; the fit may draw a tall drawing smaller in a wide
  frame, numbers included (their size relative to the piece is today's).
- **Defaults:** the engine's is As drawn (HD7, other callers unchanged); the app's is 1:1 with no default inside the app.
- **Renders** (highlight, reference) are not exports.
- **The recompose** runs whatever "Draw automatically" says (no call); the first start recomposes every unpublished
  drawing once.
- **Excluded from the recompose:** published sessions, a publish under way, out-of-date / failed / removed / drawing rows,
  a drawing waiting for its `place` run or with a run under way.

## For the orchestrator (not done by this round)
- **Other tracks' documents made stale:** `master_plan_illustrator.md` §4.1, §4.5, DI5.7, GS.7, §8 "Output size". The v21
  notes of `master_plan_corrections.md` §5 say what each gains.
- **A backlog row:** a value or line redraw during a session's first publish can delete the frozen WebP today
  (`forget_files` / `sha_in_use` do not consider `publish_items.frozen_illustrations`). CR35 guards only its own path.
- **Line numbers:** the plan's code line numbers are from HEAD e1c2f4ae (`~` where approximate).
