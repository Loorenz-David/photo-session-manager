---
plan: illustrator
role: plan
round: 1
state: DONE
date: 2026-12-07
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan the dimension illustrator (book 08D) as four overnight milestones

**Summary.** Gate passed: `08D_dimension_illustrator.md` reads RATIFIED (2026-12-06, changelog E8, 0 open cards).
There was no inventory session, so the master plan's §5 deepens MC-DI1…MC-DI5 to contract grade and adds the
contracts I found load-bearing: CL (clearing and silhouette), IMG (images that leave the Mac), IS (states and
actions), KG (keep as guide and retention) and PB (publish). I wrote four sequential milestone plans:
- **ID1_engine**: 3 units, 14 criteria, 52 rows.
- **ID2_guide_runs_strip**: 5 units, 33 criteria, 103 rows.
- **ID3_screens** (`implementer: fable`): 5 units, 28 criteria, 86 rows.
- **ID4_publish**: 2 units, 12 criteria, 33 rows.

Every geometry, check, spots and cost number in a row was recomputed from the recorded fixtures. No code changed and
nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Everything the book leaves open is a delegated choice (master plan §6, and each plan's "Points recorded by
planning"). One stop is armed but not raised: if Shopify refuses WebP files during ID4's first task, ID4 stops
BLOCKED and raises one card then (PNG or another choice), because that would change 08D §6.3's delivered format.

## Write perimeter (complete)
| File | Change |
|---|---|
| `docs/implementation/master_plan_illustrator.md` | new |
| `docs/implementation/phases_illustrator.txt` | new: `ID1_engine`, `ID2_guide_runs_strip`, `ID3_screens`, `ID4_publish` |
| `docs/implementation/plans/ID1_engine.md` | new (Tracker `NOT_STARTED`, empty Review log) |
| `docs/implementation/plans/ID2_guide_runs_strip.md` | new (same) |
| `docs/implementation/plans/ID3_screens.md` | new (same; `implementer: fable`) |
| `docs/implementation/plans/ID4_publish.md` | new (same) |
| `docs/implementation/handoffs/reviewer/handoff_illustrator_plan_r1.md` | this file |

**Not touched:** code; the book; `STATUS.md` and `STATUS_illustrator.md`; other tracks' files; the `main` checkout and
other worktrees; other roles' prompts and handoffs.

**Outside the repo:** probe scripts and a scratch crate in `/tmp/psm_plan_probe/`.

**Build side effects** (both git-ignored; `git status` shows only the files above):
- `apps/desktop/src-tauri/target/`: test builds from the environment timing.
- `apps/desktop/node_modules/`: from `npm ci`.

No archgraph in this repo. No commit.

## Counts (derived with `grep -cE '^\| ID<n>·C[0-9]+\([a-z]\)'` and the distinct `ID<n>·C<k>`)
| Milestone | Units | Criteria | Rows (per unit) | Max criteria per unit |
|---|---|---|---|---|
| ID1_engine | 3 | 14 | 52 (11, 25, 16) | 6 |
| ID2_guide_runs_strip | 5 | 33 | 103 (18, 19, 26, 25, 15) | 8 |
| ID3_screens | 5 | 28 | 86 (18, 15, 15, 20, 18) | 6 |
| ID4_publish | 2 | 12 | 33 (15, 18) | 7 |
| **Total** | **15** | **87** | **274** | |

Ledger coverage: every 08D ledger row M-DI1…M-DI7 and every MC-DI1…MC-DI5 is traced by at least one row (grep).

## Phase map
- **ID1 — the engine.**
  - Builds: the standalone `crates/illustrate`. It clears white, finds the silhouette, cuts out with Apple Vision or a
    fake, runs the gross-shape check and the plain drawing.
  - Builds: the line rules (outer edges, gap, named spots, floor; straight or aligned, flip, rows) and the centimetre
    labels.
  - Builds: the line layer with the embedded font, the small lossless WebP, the request and answer shapes of the
    three model calls, and a command-line tool.
  - Nothing in the app changes.
  - *Owner can try:* draw lines with numbers on a recorded drawing from Terminal and open the WebP in Preview.
- **ID2 — guide, runs, simple strip.**
  - Builds: the guide and the illustrations in the database, with files, retention and reference drawings.
  - Builds: the illustrator inside the research engine. It starts after the preview is ready, and runs style → check
    → one retry → spots → lines → WebP, with a plain drawing when the model cannot be used.
  - Builds: corrections, number-only redraws at no cost, out of date on a photo change, and every card action as an
    API.
  - Builds: calls, cost and day limit in the research record, the settings slot, commands, an event, a guide import
    in the dev tool, and a simple strip.
  - *Owner can try:* import a guide with one Terminal command, shoot a chair, and see the drawing with your numbers.
    Change a number. Approve, Redraw, Remove. About $0.07–0.08 per drawing with your key.
- **ID3 — the screens.**
  - Builds: Settings → Dimensions (dimensions, views, detail views, the line editor, reference drawings).
  - Builds: Settings → Illustrator, and the drawings field in Shopify settings.
  - Builds: the full strip with every state, and the large view with the photo switch.
  - Builds: Place points on the drawing, Send back with its daily counter, and Keep as guide with the replace
    question.
  - *Owner can try:* set up a guide on screen, then place points, send back, and keep as guide (about $0.07–0.08 per
    drawing).
- **ID4 — publishing.**
  - Builds: first, a live check with test fields that the shop accepts WebP files in a file list.
  - Builds: the drawings field mapped in its own group, its status pill, and health messages when the field is
    missing or wrong.
  - Builds: the confirmation line "n sent · n not checked, not sent", and approved drawings uploaded and written in
    view order (resumable, also for details-only items).
  - Builds: "changed after publishing" when a drawing changes.
  - *Owner can try:* publish a test product and see the drawings in the shop's field.

## Estimated size
These are rough figures from the precedents (W2 and LV5 per row), for this project's implementer, including review
and at most one fix.

| Milestone | New code | Time |
|---|---|---|
| ID1 | ~2 500 lines Rust | ~2–3 h |
| ID2 | ~5 500 lines Rust and TS (the largest) | ~4–5 h |
| ID3 | ~3 000 lines TSX | ~3 h |
| ID4 | ~1 500 lines, plus the live capture | ~1.5–2 h |

**Total: about 11–13 h. One night may not finish all four.** The order means a partial night still leaves something
usable:
- after ID1: the CLI;
- after ID2: drawn and numbered illustrations in the session;
- after ID3: every screen.

## Process deltas (recorded in master plan §3)
- **No inventory session.** Master plan §5 stands in for it.
- **Milestones of units** (flow §10). Each unit has ≤ 8 criteria, with a checkpoint commit per unit and one review,
  one fix and one narrative per milestone.
- **Strictly sequential.** This supersedes 08D §15's "ID1 and ID2 may run in parallel".
- **Implementers:** the default (Codex) for ID1, ID2 and ID4; `implementer: fable` on ID3 only.
- **Projection off.** The external shapes are grounded instead:
  - style, check and spots: the recorded fixtures and the spike scripts;
  - Apple Vision: run for real by one row (ID1·C2(b));
  - WebP in Shopify: captured first by ID4·U1 task 1 (SV-8).
- **Difficulty:** `high` on ID1, ID2 and ID4; normal on ID3.
- **ID1 does not run the app suite.** Its gate is the engine crate plus `cargo check --workspace`.
- **No numbered migration.** Every table comes from an idempotent `ensure` step.
- **Names and notes:** row ids `ID<n>·C<k>(<row>)`; reviewer notes go in `docs/implementation/backlog_illustrator/`
  (a new folder).

## Findings for the orchestrator (technical; none needs the owner)
- **F1 — White clearing as 08D §6.3 writes it breaks the gap rule** (planner probe, scripts in
  `/tmp/psm_plan_probe/`).
  - *Cause.* The recorded drawings' house fill is near white: (248,247,245) on `sideboard_front`, (253,252,253) on
    `table_main`. Clearing every enclosed pure-white region also clears the fill inside legs and bodies. The gap rule
    on that alpha then misses `expected.json` on 14 of 15 drawings. No threshold and no span-merging variant fixes it.
  - *Fix.* The outline from the frame edge (the "silhouette") matches all 15. It is how `expected.json` itself was
    computed. Contract CL: rules, the backstop and the spots tolerance use the silhouette. The delivered alpha still
    clears as 08D says.
  - *Fold-back proposal for 08D:* MC-DI2's "alpha outline" reads as this silhouette. §6.3's "the house fill is never
    pure white" is false on the fixtures.
- **F2 — `research.quiet_seconds` no longer exists** (removed by R11). 08D §6.1 names it. The illustrator gets
  `illustrator.quiet_seconds` (default 1 s). Fold-back: §6.1's wording.
- **F3 — WebP in Shopify is not in the evidence** (SV-2 and SV-3 are JPEG only). ID4·U1 captures it first. A refusal
  stops ID4 with a card (see above).
- **F4 — Design text superseded by E5.** The design page's caption "Drawn without style — the styled drawing did not
  match the photo" and "overlap too low" predate E5. Since E5, a styled drawing that fails the gross-shape check
  becomes "needs check", never a plain drawing. ID3 uses the other "Drawn without style — <reason>" texts (no key,
  offline, day limit, cost limit, the call failed).
- **F5 — One run per source photo, not per view.** 08D §6.1 says "a run for (item, view)", but M-DI4 requires one
  style call shared by all views of a source. DI5.1 keys the run on (item, source photo).
- **F6 — "Needs points" cannot be approved or published.** This follows 08D §7.1's table and §10's "left out". It is
  counted as "not checked, not sent".
- **F7 — The Shopify settings status pill moved from ID3 to ID4.** It needs ID4's mapping. ID3 builds the field only.
- **F8 — The prompt's "$0.07 per drawing" is about $0.078 on the recorded usage.** That is $0.075 styled plus $0.003
  checked; a retry doubles it. The plans say "about $0.07–0.08".

## Environment (master plan §8; measured 2026-12-07 in this worktree)
- **Toolchain:** rustc and cargo 1.99.1.
- **Engine dependencies:** resolve and compile offline from the cache (205 packages; 11.5 s compile).
- **Research engine tests:** cold build 48.2 s; one module 2.1 s afterwards.
- **App suite:** one stem 13.1 s.
- **Frontend:** `npm ci` 2.2 s; typecheck 3.6 s; workspace Vitest 4.6 s (107 tests passed).
- **Network:** answered at planning time.
- **Shopify probe credentials:** `~/.psm_shopify.env` exists (never printed).
