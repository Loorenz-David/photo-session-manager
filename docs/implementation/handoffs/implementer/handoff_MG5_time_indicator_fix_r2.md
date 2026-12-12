---
plan: MG5_time_indicator
role: fix
round: 2
state: DONE
date: 2026-12-12
actor: fable
---
# MG5 — the header time indicator: fix 1 (round 2)

Gate: the plan's Tracker line said `CHANGES_REQUESTED` (review r1); intention RATIFIED (09D, 2026-12-11). Passed.
The one blocking finding, MG5-R1-F1 (route production), is resolved as its correction clause is written. Nothing
needs the owner.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Finding → what changed → files
| Finding | What changed | Files |
|---|---|---|
| **MG5-R1-F1** (B1): a long text is not cut with an ellipsis; it spills over the header | The correction's rule, verbatim: `.mg-indicator .sk-status, .mg-indicator .sk-status-line { max-width: 100%; }`, plus one comment line saying why (the kit's pill is a column that does not stretch its line, so the indicator's 340 px never reached the text). No test added: the finding says "Do not add a suite test for layout". | `apps/desktop/src/features/manager/manager.css` (+2 lines) |

### The WebKit measurement the finding asks for
**Instrument.** A scratch page outside the repo (`/tmp/mg5fix.mmKw8e/`: `page.html`, `probe.cjs`) that links the
**repo's own** `components/settings-kit/kit.css` and `features/manager/manager.css` by path (no copies), builds the
indicator's DOM as `TimeIndicator.tsx` + `StatusPill.tsx` render it (dot or spinner, text, optional action button,
optional detail, the `QuietButton` link variant), with the app's global `* { box-sizing: border-box }`
(`styles/globals.css:44`), inside a 1 000 px flex row with `gap: 8px`: "Who's shooting?" before the indicator and a
10 px dot (the camera dot's stand-in) after it. Measured with Playwright 1.65.1 driving its WebKit build 2336
(`webkit 27.2`). Run once before the edit and once after it; same page, same command. `ellipsis` means the text
element's `scrollWidth > clientWidth`. All values in px.

| Row | Indicator right | Pill right, before → after | Dot left | Ellipsis, before → after | Inside the indicator, before → after |
|---|---|---|---|---|---|
| A `Tracking · PSMT-01` | 269 | 269 → 269 | 277 | no → no (not needed) | yes → yes |
| B `Tracking · PSMT-02 · Manager can't tell which item` | 447 | 447 → 447 | 455 | no → no (not needed) | yes → yes |
| C `Starting Manager… time tracking starts when it is ready` (busy spinner, detail `Starting the database`) | 469 | **475 → 469** | 477 | **no → yes** | **no → yes** |
| D `Tracking · PSMT-` + 55 × `X` (60-character SKU; row C5(c)) | 469 | **704 → 469** | 477 | **no → yes** | **no → yes** |
| E row D + ` · Manager can't tell which item` | 469 | **880 → 469** | 477 | **no → yes** | **no → yes** |
| F `Tracking was stopped in Manager` + `Continue` | 425 | 349 → 349 (button right 425 → 425) | 433 | no → no (not needed) | yes → yes |
| G `Manager couldn't start` + `Try again` + detail `contact the Manager admin` | 365 | 288 → 288 (button 365, detail 292, both unchanged) | 373 | no → no (not needed) | yes → yes |
| H `Time tracking off` (the link variant) | 255 | 255 → 255 | 263 | no → no (not needed) | yes → yes |
| I `Time tracking unavailable` + `Settings` | 375 | 303 → 303 (button 375 → 375) | 383 | no → no (not needed) | yes → yes |
| J row D in a 300 px row (the indicator shrinks to 202 px, right edge 282) | 282 | **655 → 282** | 290 | **no → yes** | **no → yes** |

- Rows A, B, D reproduce the reviewer's table (269/447/704 before; 469 with an ellipsis after). Row C reads 475
  before where the reviewer read 471: this probe draws the busy state's 10 px spinner, the reviewer's drew the 6 px
  dot.
- One line everywhere: the pill is 23 px high in all ten rows, before and after.
- The six short rows are identical before and after (every number in the two runs).
- The built stylesheet carries the rule (`dist/assets/main-*.css` after `npm run build`:
  `.mg-indicator .sk-status,.mg-indicator .sk-status-line{max-width:100%}`).

**Limits of this measurement (stated, not hidden).**
- **Font.** The app's font is Archivo, loaded from Google Fonts with a system-font fallback. Archivo is not installed
  on this Mac and the probe made no network call, so, like the r1 probe, it measured the system font. Pixel widths in
  Archivo will differ somewhat; the clamping (pill inside the indicator, kit ellipsis) does not depend on the font.
- **Static page, not the running app.** The DOM is hand-built from the two components' source, and the row is a
  stand-in for the header. Not looked at by eye in `tauri dev`.

## Divergences
None. The correction is implemented as written.

## Observations (not acted on; outside this fix's perimeter)
1. **The waking sentence is now always cut by a few pixels.** `Starting Manager… time tracking starts when it is
   ready` needs about 346 px with its spinner and padding (system font); the indicator is at most 340 px (r1
   Assumption 8). Before the fix those 6 px spilled out of the box; now the sentence's last letters give way to the
   ellipsis (text box 306 px for 312 px of text) and the full sentence is the `title`. This is the result the finding
   measured and asked for ("both long texts end at 469 with an ellipsis"). Whether the most common long text should
   fit whole (a wider limit, e.g. 352 px, or shorter words) is a look question for the coordinator or the owner's
   try-out; changing the 340 px was not in the finding.
2. **Not reachable today, noted for MG8 or the kit:** a long text *with* an action button would still let the button
   run past the indicator (the pill may take the line's full width). Measured on a synthetic row (the 60-character
   SKU text + `Continue`, in a second scratch page `page_k.html`): pill right 469 with an ellipsis, button right 546,
   indicator right 469. No state has both: every state with a button has a fixed short text (rows F, G, I fit with
   room to spare).
3. The reviewer's backlog notes (StrictMode `Tracking resumed`, the MG4 Test-connection note, the plan lesson) were
   not touched, as the prompt says.

## Files changed (this session's full write perimeter)
Fix:
- `apps/desktop/src/features/manager/manager.css`

Records:
- `docs/implementation/plans/MG5_time_indicator.md` (the Tracker line; one new Review log entry, "fix 1")
- `docs/implementation/handoffs/implementer/handoff_MG5_time_indicator_fix_r2.md` (this file)

Not in the repo: the scratch folder `/tmp/mg5fix.mmKw8e/` (`page.html`, `page_k.html`, `probe.cjs`, `before.txt`,
`after.txt`, `npm_test.log`). `apps/desktop/dist/` was rebuilt by `npm run build` (git-ignored). The reviewer's `/tmp/mg5probe/`
was read, not changed.

Test files touched: none. Mutation-probe files: none (flow §4: no mutation regime). Archgraph: none in this repo. No
Rust, bindings, settings, database or Manager state touched. Guide: no change needed (a layout rule; no
architecture, rule, coupling or command changed).

## Checkpoint SHA
The commit that carries this file: subject `CHECKPOINT (not approved): MG5 fix 1 — …`, parent `60812352` (the SHA
is in the session's final message and in `git log`). One commit, three paths (the ones listed above).

## Stamp
The plan's **Closing gate**, once, one command after the other, in `apps/desktop`, on tree `60812352` plus the
one-file diff of `manager.css` (`git diff | shasum -a 256` → `23bd17aa64402363…`; `git status --porcelain` showed
only ` M apps/desktop/src/features/manager/manager.css`). The plan and this handoff were written afterwards
(documents only).

| Command | Result |
|---|---|
| `npm run build` | green (`tsc --noEmit` + `vite build`; vite's chunk-size warning only) |
| `npm run typecheck` | green |
| `npm test` | **303 files passed, 2 173 tests passed**, 0 failed (34 s). The `p33_split_grid` flake seen in r1 did not appear. |

Against r1's stamp (302/303 files, 2 172/2 173 tests, the one failure being that flake): no new failure, no test
removed, same counts. No cargo command was run: no Rust file changed, and the master plan's gate for screen
milestones asks for `cargo test -p psm-desktop --lib` only then. There is no separate frontend lint script
(`package.json` has `build`, `typecheck`, `test`).

## Manual try-out (for the narrative, one added step)
With the dev app on scratch data as in MG2, and a session whose item has a very long SKU (or with the window made
narrow): the header's indicator stays one line inside its place beside "Who's shooting?", ends in `…`, never covers
the camera dot, and hovering it shows the whole text.
