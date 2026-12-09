---
plan: CR35_export_shape
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---
# Review handoff: CR35_export_shape, round 1

**Gate.** The plan's Tracker line showed `IMPLEMENTED`. The checkpoints 86944d18 (U1), 25db51cf (U2) and 4cdc706e
(close) are in `git log`. The tree was clean at 79c05264 (review prompt). Passed.

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 item was found.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Perimeter.** `git diff --stat 86944d18^ 4cdc706e` lists 30 files. They equal the handoff's declared files: the
  plan's files, the declared literals and column lists (`id1_render.rs`, `cli.rs`, `p01_storage_identity.rs`,
  `id2_guide.rs`, `id3_illustrator_section.test.tsx`), the re-derived `id2_calls.rs` (declared under Deviations, a
  whole-slot test the plan allows), the guide files, the plan and the handoff. The handoff declares the U1/U2 overlap
  (`redraw_shape` landed in U1). Every file is inside the milestone's perimeter.
- **Checks (Review mode, once each, one cargo command at a time, none in the background).**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-illustrate --test engine cr35_` | 9 passed |
  | `cargo test -p psm-research --test engine -- cr35_ cr33_` | 23 passed |
  | `cargo test -p psm-testkit --test suite -- illustrator::` | 104 passed |
  | `npx vitest run src/features/settings src/features/workspace` | 566 passed |
  | `cargo test -p psm-research -p psm-infra -p psm-testkit --no-fail-fast` | no failed target; testkit suite 2289 passed |

  The last row is an addition, recorded before it ran: narrower evidence was not enough, because the implementer's
  `cargo test --workspace` stopped at the three known `psm-illustrate` Vision ANE failures (`ic4_c4c`, `ic4_c4d`,
  `id1_c2b`; environment, backlog CR26) before it reached the crates this diff changes, and the closing correction
  came after the stamp. The CR27 review set the precedent. The command overran the tool's 10-minute foreground limit
  and the harness moved it to the background; no second cargo command ran while it did. The implementer's clippy, fmt,
  build, typecheck and `npm test` stamps stand.
- **Review-mode reads.** `Frame::AsDrawn` / `ExportShape::AsDrawn` in `crates/research/src`: the two renders
  (`actions.rs` 1322, 1375), the enum's `frame()` and one extra in `place::stored_export_shape` (note 4). `compose_view`
  and `place::webp` take the shape with no default. `put_webp` has two callers: the run's result (`run.rs` 832) and
  `recomposed` (`actions.rs` 233). Their transactions write `export_shape`: `run.rs` beside `store_lines_snapshot`
  when the row has a WebP, and `store_redrawn`. `redraw_shape` has one caller, behind
  `!published && !publish_under_way`. `crates/illustrate/Cargo.toml` names no PSM crate (HD7).
- **ES1 (C1, C2).** `frame_size` matches ES1 (b): it uses `f64::round` and is at least 1. The `Ratio` branch computes
  ES1 (c)'s `s` and `L` from the same canvas `compose` builds, makes the As drawn composition at `L` and overlays it
  centred on a transparent frame. The fitted inner image is no larger than the frame on either side by construction
  (each case checked), so `fw - inner.width()` cannot underflow. Tests: the six sizes and As drawn are exact.
  C2(a)/(b) compare every pixel of the frame against the inner composition at the plan's edges (1600 and 1200), and
  the margin pixels against transparent.
- **ES2 (C3, C6).** The serde names, `as_str`, `from_name` and `ALL` are correct. `validate` gives both error texts
  verbatim. `from_slot` merges `export` per field like `style`, so a damaged shape falls back to 1:1 and the other
  fields are kept. `DEFAULTS_VERSION` is unchanged. In the Settings row, the order and labels match C6(a); a choice
  saves `{export:{shape}}` through the shared `save`, which shows the refusal toast and puts the value back.
- **ES3 (C4, C5).** The run's result reads the setting once and uses it for every view. `recomposed` reads it for each
  compose and returns it to `store_redrawn`. The value, line, points and shape redraws all go through that path.
  `put_illustration`'s upsert does not name `export_shape`, so approve, out-of-date and other row writes keep the
  recorded shape. Published sessions get the new shape on value redraws and Place points and write `drawing_redrawn`
  (C4(b) asserts the single row past `published_seq`).
- **ES4 (C7–C9).** `illustrator_scan` reads the shape once per turn. When the shape differs from `shape_seen`, the
  turn widens the scan to every session; it logs `shape_changed` only when `shape_seen` was `Some`. `redraw_shape`
  filters on WebP, state, guide view, drawing row, busy photo, lines snapshot and stored shape, in that order. A
  failed compose logs `reshape_skipped … error=` and the loop goes on. The session scan, including the candidates,
  continues. The tests observe the WebP size and sha, approval, state, calls, runs, `session_changes`, `change_seq`
  and the exact log lines, each on the row's own input.
- **ES5 (C10).** `checker` moved from the button and the stage body to the two images. The CSS matches ES5 (b).
- **Assumptions.** None of the three contradicts the book. A damaged shape reads as square (ES2 (d) says so). Old rows
  read `as_drawn` (ES3 (c)). An unreadable drawing is skipped and tried again (ES4 (f)). The narrative tells the owner
  all three in plain words.
- **Hard constraints H1–H8.** No change to the camera, Capture One, editing, delete, publish or secrets paths. No live
  service in any test. The engine stays standalone. Business logic stays out of Tauri commands. The schema change is
  an additive `ensure` column with a default; no applied migration is rewritten.
- **Guide (flow §7A).** `01`–`05` carry the rows the plan names. The `04` row for the set tables names
  `export_shape`.

## Findings
None blocking.

## Notes written to backlog
To `docs/implementation/backlog_corrections/CR35_export_shape.md`, the plan's named notes file for this track (the
prompt's generic `backlog.md` is the older location):
1. After a publish that was under way fails, the reshape waits until the session is next noted or the app relaunches.
   A retry straight away can upload the drawing in the old shape. **Lesson for plans:** ES4 (b) could note the session
   when a publish item ends `failed`.
2. `cr35_c8b`'s `shape()` drops the row's `"auto": false`. The test still bites, because the reshape runs before the
   queue.
3. `cr35_c2a`/`c2b` copy the production fit formula instead of using the plan's literal edges. The values are the
   same, so the tests still bite.
4. `stored_export_shape` reads an unknown name as `as_drawn`. That adds one hit to the Review-mode grep. Only a
   hand-edited database can reach it.

## Write perimeter (this session)
- `docs/implementation/plans/CR35_export_shape.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_corrections/CR35_export_shape.md` (new).
- `docs/implementation/narratives/CR35_export_shape.md`: rewritten to the required shape from the planner's draft,
  with the implementer's assumptions added.
- This handoff.
- No production or test code was touched; no probe applied; no database or archgraph state changed. Build outputs
  only under the existing target folder.
