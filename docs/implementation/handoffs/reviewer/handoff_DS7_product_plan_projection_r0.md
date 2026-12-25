---
plan: DS7_product_plan
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-25
actor: opus (pipeline-projectionist)
---
# Projection of DS7_product_plan (round 0)

The plan describes the right result, but an implementer would still have to guess how some of it works. The guesses that
matter most are how a published product tells a changed measurement from a changed guide, what happens while another
drawing or a publish is under way, and where "too many lines" is remembered. A wrong guess could change published drawings
without being asked, leave a product at two scales, or send a drawing that should be held back. Each point is answered by
the book or has a small, safe option, so nothing needs the owner. The orchestrator should fold the amendments below into
the plan and then compile the implementer prompt.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner.

## Gate check
- `docs/intention/intention.md` is **RATIFIED**; 08D §32, §32A and §32B (E48, E50, E51) are ratified.
- `plans/DS4_sheet_lines.md` and `plans/DS6_waiting_for_sizes.md`: Tracker APPROVED (2026-12-25).
- No other DS7 handoff exists. Tree clean at `1623b018`, branch `feature/drawing-sheet`.

## Decision ledger
Paths are under `crates/research/src/illustrator/` unless a crate is named. L1–L8 can fail silently and matter most.

| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| L1 | **A published session: value change or guide change?** The first moves the whole product onto the sheet, the second does nothing (MC-DI11, C7, C8). A changed key does not say which it was. `values_snapshot` holds only the fields shown by lines (`place.rs:2000`). A field used only by Drawn at (never drawn, §32B point 1) can change unseen, and a line added by the guide looks like a changed value. | plan gap | Amend: for a published session the scan first asks "did a value change since the last compose?", comparing only fields in that compose's lines snapshot or Drawn at. Only a yes leads to `recompose_session`. Store the Drawn at values and counts in `values_snapshot` under a reserved prefix (e.g. `size:<key>`), so `has_value(…, &stored)` is not misled. For rows from before DS7, the first scan writes this baseline without touching the file. |
| L2 | **A change that must wait has no memory.** Points, marks, framing or a run's drawing can arrive during a publish. After it ends, the scan sees a published session with a different key and no value change, and by L1 leaves it for ever. | plan gap | Amend: use `sheet_key = ''` as "asked for, not composed yet" (no new column). A hand action or run result that cannot compose now stores its inputs, keeps the old file and sets `''`. The scan treats `''` as a change of the session's own, published or not. NULL stays "never on the sheet". |
| L3 | **Nothing asks again when a publish ends.** `ResearchObserver::emit` (`crates/integrations/src/lib.rs`) does not hear `PublishProgress`, and `core/services/publish.rs` emits no `SessionChanged` at Done or Failed. Task 6 and C8 would work only after a restart or another edit. `cr35_c9a` hides this by calling `illustrator_noted` itself. | plan gap | Amend: the observer notes the session on `PublishProgress` with step Done, Failed or Cancelled. Add `crates/integrations/src/lib.rs` to the perimeter, and one testkit case under C8 at that boundary (e.g. `crates/testkit/tests/suite/sheet/ds7_after_publish.rs`), because the engine harness has no observer. |
| L4 | **Geometry in the key.** Recomposing rewrites `geometry`: `settled_framed` measures again, and on a framed drawing it maps, places and unmaps in f64 (`place.rs:1795`, `1635`). If the plan's key uses newly placed ends and the stored key the old ones, last-digit drift gives a new key at every scan. C3's "a second scan changes nothing" then fails for framed drawings, and a published session is marked changed again and again. | plan gap | Amend: the key takes `geometry` **as stored on the row**. After a recomposition, the new geometry and the key computed from it are written together. The inputs check of L6 compares the geometry that was read. Add a framed (straightened) view to C3's second scan. |
| L5 | **"Too many lines": where it is kept and who respects it.** MC-DI12 derives waits when read, but this one needs the search (up to several hundred trials), so a card list cannot derive it. DS6 left `wait_words` → `"too_many_lines"` (`actions.rs:88`). That state is not in master plan §4.5, and `PublishDrawings::waiting` lets it through: it filters only `not_set_up` and `waiting_values` (`integrations/lib.rs:2510`). A drawing already delivered would still be **sent**. | plan gap | Amend: store `sheet_key = 'too_many:' + key`, with the scale text of the `s0` it was tried at, so it is tried again only when an input changes. `webp_sha` stays as it was: NULL for a new view, the old file for a delivered one (MC-DI12). The card state is `too_many_lines`; register it in §4.5. `waiting()` includes it. Hand actions stay allowed, since Place points or fewer lines may cure it. The words on screen are DS10's; C6 asserts the state. |
| L6 | **"Check that the inputs are unchanged" inside the transaction.** The effective guide is read through `DimensionGuideService::for_session`, which takes the store's lock. Calling it inside `research_transaction` (which holds the connection's mutex) hangs. No version of it takes a transaction. | plan gap | Amend, e.g.: read SQLite's `total_changes()` on the app's one connection before reading the inputs, and again first in the write transaction. Equal → write. Different → leave the transaction, read the inputs again; the same → try the write again, otherwise plan again. Files of a thrown-away plan are removed. |
| L7 | **A view whose photo has an open run.** Today that view alone is skipped (`busy`, `actions.rs:749`), as is one for which a `place` run was just queued (`newly_counted`, `recounted`). With one plan, its siblings would move to the new scale and it would not: two scales. | plan gap | Amend: while a run is open for the photo of **any** view that has a drawing, or one has just been queued, the whole session waits. When the run ends (delivered, failed or cancelled) the session is asked again. A first run for a photo without a drawing does not hold the others. State that the `place`-queueing rules of `redraw_lines` and `redraw_values` stay; only their comparisons for composition go. |
| L8 | **What a run's result does when it cannot compose.** Task 5 does not cover inputs that keep changing until the retries run out, or a session with a publish under way. The drawing is paid for and must not be lost. The three tries of "Delegated choices" end in "the next scan", which a run does not have. | plan gap | Amend: the run always stores its drawing, points and end. When it cannot compose, its rows are stored as DS6 stores a waiting view (drawing, no file) with `sheet_key = ''`, and the scan composes them. A view that had a delivered file keeps that file until then. In the normal case the drawing, its rows and the recomposed siblings go in the run's one transaction. The run's own views are `DrawingChange::Delivered`, siblings `Redrawn`. |
| L9 | **Cost of asking.** The key needs `s`, and `s` needs every view drawn (`find_scale`). A scan runs on every noted value and, at start-up, on every session, on the runner's turn. The three DS4 scale tests alone take 10 s in a debug build. | plan gap | Amend: a scan draws nothing when nothing changed. Sound shortcut: if every drawn view's stored key equals its key at `s0`, the group is up to date. For a shrunk group, remember the search result in memory by a hash of the group's inputs. Do **not** accept "all keys match at some smaller `s`": the view that forced it may have left. Report the measured time for one session and for a start-up scan. |
| L10 | **A published product on the old layout whose value changes while none of its views can be sized.** Nothing can be composed, so no key is written, the DS6 exception still holds and the old number is sent as ready. This is likely on the first day, before the sizes are confirmed. The old value redraw that covered it ends here (DS6 A9). | plan gap | Amend from MC-DI12 ("that view alone becomes not ready"): the change sets `''` on the rows that cannot be composed. `old_layout` is then false, and those views show their wait and count as not ready. Files are kept. Add a case to C8. |
| L11 | **Two DS6 review notes were left for DS7** (`backlog.md`, DS6 notes 1 and 2). (1) Publishing a session whose only drawings are held back makes them exempt, so the next publish sends them. (2) Points or framing on a waiting view drop its file. | plan gap | Amend: (1) the exception covers only files a publish has sent (in `frozen_illustrations` of a finished publish). (2) Points, marks and framing on a waiting view are stored with `''` and the old file kept. Add `sizes.rs` to the perimeter. |
| L12 | **Which rows take part.** The plan does not mention `Removed`, `OutOfDate` and `Failed` rows, or views the set leaves out. | plan gap | Amend: today's filter. Only `ToCheck`, `NeedsCheck` and `NeedsPoints` rows of views in the effective guide, with a drawing, are recomposed or count as "has a drawing" in the search. Other views still count in `s0` when sized (MC-DI7). |
| L13 | **Views `scale_groups` leaves out.** (a) A detail view without a size gets no group. (b) A view without a container, drawn from a chosen shot, is not in `exported_views`, though DS6 A15 treats it as exported. (c) `list_keys` has no source in research. | plan gap | Amend: (a) and (b) each form a group of their own. An unsized detail view keeps its proportions; (b) uses its own size and stands on the floor line. (c) Keys whose field definition is a list type. |
| L14 | **Scale text when there is no scale.** PC-5 gives `w:`, `h:` and `c:` only. | plan gap | Extend PC-5: `none`, with W and H written `-`, for a view that keeps its proportions. State that widest and tallest are taken after views with too many lines are set aside. |
| L15 | **Units of the ends.** `ScaleView.lines` wants ends normalised on the **unframed** drawing and calls that "stored geometry". Stored geometry is in unframed drawing **pixels** (`geometry_json`), and `place_framed` answers in **framed** pixels. Only human points are normalised. | plan gap | Add a Note: unmap the framing, then divide by the unframed size, before `lines_on_sheet`. C1 has no such line, so a mistake here would pass. Add to C6 or C3 a placed (non-`extent`) line whose end lies on a known mark. |
| L16 | **Which parts of a line spec are in the key.** C4 leaves out `distance`. `lines_snapshot` writes the whole spec, so it cannot be used as it is. | free choice | Delegate: the spec without `distance`, in guide order, plus the printed numbers and the applied (not the raw) marks. |
| L17 | **Exported shape: DS7 or DS8?** Task 4 ends the comparison in `redraw_shape`; DS8 Task 3 removes `redraw_shape` and `shape_seen`. The Notes say CR35 changes "only where a delivered file is asserted", but every shape-effect row asserts one. | plan gap | Amend: DS7 removes `redraw_shape` and its call; DS8 removes the setting, `shape_seen` and the column writes. The CR35 rows C4a, C4b, C4c, C4d, C7a, C7b, C7c, C8a, C8b, C9a and C9b are checked one by one and listed as re-derived. |
| L18 | **DS3 and DS4 notes addressed to DS7:** the dark 1 px rim, the words for a detail view that does not fit, blank labels, and the `surely_outside` shortcut. `crates/illustrate/src/sheet/` is not in the perimeter. | free choice | Delegate: a detail view that does not fit gets `too_many_lines` like any other; blank labels are filtered in research; the shortcut stays. The rim is looked at once on a real sheet and reported; allow `sheet/fit.rs` for that fix only. |
| L19 | **When the two log lines are written**, given retries and repeated planning. | free choice | Delegate: once per file stored (`fit`) and once per group stored below `s0` (`shrink`), after the write. C6's "one line" depends on it. |

## Reality checks
- Every path in "Read first" and "Files expected to change" exists, or is correctly marked new (`ds7_plan.rs`).
- **Missing from the perimeter:** `crates/integrations/src/lib.rs` (L3, L5), `sizes.rs` (L10, L11), a testkit file for L3,
  `master_plan_sheet.md` §4.5 (orchestrator, L5), and older tests **outside** the two folders named that may read a
  delivered file: `crates/testkit/tests/suite/{tape/ucf_drawings.rs, sheet/ds5_files.rs, cr28_kept_views.rs}`. Allow "any
  older test that asserts a delivered file, listed in the handoff".
- **Re-derivations the Notes do not name:** published sessions no longer follow a guide change (MC-DI11 wins over §18
  point 1 "line redraws go on as today"). Likely affected: `cr36_lines.rs` C21b, `cr39_beside_the_part.rs` C7a–C7c,
  testkit `cr41_lines_reach_drawings.rs` C1c and `ic2_sets.rs` `cr33_c2b`. `cr40_cut_at_crossings.rs:142` pins
  `LAYOUT_VERSION` to 3. These were found by name and search, not by running them.
- `layout_outdated` compares with the literal 3 (`place.rs:537`), as Task 2 says. Once the version is in the key, the scan
  needs no separate question.
- `compose_view` also serves "As published" (`setup.rs:2027`) and must stay until DS8.
- Several actions write inputs in one transaction and the file in another (`reframe` stores the framing first). Under
  "all together", inputs, siblings and keys belong in one write.
- DS4's outputs match the registry: `find_scale`, `draw_view`, `ScaleView`, `GroupScale { scale, too_many }`.
  `GroupScale` does not say whether `s = s0`; the plan compares it with its own `s0`.
- Not traced: `sha_in_use` does not look at frozen publish lists, so a recomposition after a **failed** publish may delete
  a file that a retry still wants. This exists today; DS9 should check it.

## Criteria decidability
| Row | Test writable now? | Fixture producible? | Finding |
|---|---|---|---|
| C1 | Yes, with one addition | Yes | The file also holds lines and numbers, so "the piece's box" is not simply its opaque pixels. State that these views have no lines (Drawn at fields are never drawn, §32B). Add M-DI11 to the trace. |
| C2 | Yes | Yes; the engine's `ill` has only front and side, so `ds7_plan.rs` builds its own guide | The numbers hold: `s` stays 6.375, side 319 × 453, top 1020 × 319. |
| C3 | Not as written | A reader "between the writes" cannot run: the store has one locked connection | Restate: a test-database trigger makes the last row's update fail; afterwards **all three** rows have their old sha and key. Then without the trigger all three change, and a second scan writes nothing (L4). |
| C4 | Yes, after L4, L14, L16 | Yes (pure) | Add the cases: no scale; the same `s` reached by formula and by search. |
| C5 | Not as written | The engine tests are outside the crate, and a recomposition calls no fake to hang a write on | Name the hook: a log line written after composing, outside the lock and before the write, on which the test's log writer changes the height (the suites already capture logs). It is a hook only and is not asserted. |
| C6 | Yes, after L5 and L19 | Yes; `ds4_c8a` and `ds4_c8b` show both shapes | Split: (a) the second view forces a smaller scale, `s` read from both boxes; (b) one crowded view: state `too_many_lines`, no file, the other at its own `s0`. |
| C7 | Yes | Yes (`cr36_lines.rs` `old_layout` shows how) | "Untouched" = same sha, NULL key, same `change_seq`. |
| C8 | Yes, after L1–L3 and L10 | Yes (`cr35_c9a` inserts a publish under way) | Split: (a) the shown value; (b) a value used only by Drawn at; (c) under way, then ended, through the observer (testkit); (d) no view can be sized. |

## Trace check
- The traces of C1–C8 resolve and support their rows, apart from M-DI11 missing on C1.
- Every ledger entry that `master_plan_sheet.md` §10 assigns to DS7 (M-DI8, M-DI9, M-DI10, M-DI13) has a row. M-DI13's
  "a published session is untouched by guide and version changes" rests on C7 and needs L1 to be buildable.

## Write perimeter
This file only. Nothing was committed. One existing test filter was run (`cargo test -p psm-illustrate --test engine ds4_c8`,
3 passed); it wrote only build output.
