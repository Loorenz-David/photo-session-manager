---
plan: MTC2_mac_corrections
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex (run on Claude Opus 5.5, plan `implementer: opus`)
---
# Handoff — MTC2_mac_corrections, implement r1

Gate: the intention is RATIFIED; `MTC1_corrections_backend` reads APPROVED 2026-12-12; MTC2 was NOT_STARTED. Passed.
This session continued round 1, which a network loss cut at 18:28. That round's work was in checkpoint `e573dddf`. I read
that checkpoint, ran the unit test commands (all green), then ran the full §7.3 closing gate once and closed the phase.

## What was built
- **The measuring drawing is the view's example drawing.** When the run opens, the popup reads the run's drawings once
  (`reads.measuringDrawings(runId)`, TanStack Query, `qk.measuringDrawings`). It preloads every view's file with
  `new Image()`. Each step then shows its view's drawing, with **all** of that view's lines drawn over it as SVG. The
  current line is orange, with ticks and its value typing in beside it. The other lines are faint. No per-step render
  call remains.
- **Never an empty frame.** The previous drawing stays until the next one has loaded. A step with no line, and Done,
  show the first view that has a drawing, unzoomed and with nothing highlighted. A view without an example drawing shows
  its name and "No drawing for this view yet — make one in Settings › Views". The view's name stays top-left.
- **The design's zoom** (`lib/measuring/zoom.ts`: `letterbox`, `inFrame`, `contextBox`, `zoomToLine`, shared with the
  phone):
  - the context box follows 10I §Corrections 3;
  - scale is `min(W/bw, H/bh) × 0.86`, clamped to [1, 2.5];
  - points are mapped through the letterbox, and no empty band is left at an edge;
  - the frame glides 0.6 s, eased.
- **Not measured.** A row that is not current and whose step has `measured = false` shows "Not measured" with a small
  warning dot. Done still shows "k not measured".
- **Keep as guide removed** from the dimension cards: the button, `KeepAsGuideDialog.tsx` and its tests. The backend
  and the kept reference drawings are untouched.
- **The "same key" warning fixed.** It came from two lists:
  - `DimensionsStrip`'s cards were keyed by `view_id`, and a view listed for two shots repeated it;
  - `LeftOutLines` was keyed by `line_id`, and one line left out of two parts repeated it.

  Both keys now include the position.
- **Start over.** The pieces:
  - backend: `MeasuringService::start_over`, using the new `AttributesService::clear_values` to make one
    "Start over" history step with provenance kept and an `Edit` activity signal;
  - entry points: `MeasuringRuntime::start_over`, the Mac command `measuring_start_over` and the phone route
    `POST /api/phone/v1/measuring/start_over` (through `action_by`, with its request id);
  - on the Mac: "Start over…" in the popup's ⋯ menu on the Dimensions page, with the book's confirm dialog. The entry
    is disabled when nothing is measured and not offered on Properties.

## Tests → criterion rows
| Row | Test |
|---|---|
| MTC2·C1(a) | `features/measuring/__tests__/mtc2_drawing.test.tsx` `mtc2_c1a_one_read_every_file_preloaded_the_line_drawn_over_the_view_drawing` |
| MTC2·C1(b) | same file `mtc2_c1b_the_previous_drawing_stays_until_the_next_one_has_loaded` |
| MTC2·C1(c) | same file `mtc2_c1c_a_step_without_a_line_and_done_show_the_first_view_whole_without_highlight` |
| MTC2·C1(d) | same file `mtc2_c1d_a_view_without_a_drawing_shows_its_name_and_where_to_make_one` |
| MTC2·C2(a)–(c) | `lib/measuring/__tests__/mtc2_zoom.test.ts` `mtc2_c2a_…`, `mtc2_c2b_…`, `mtc2_c2c_…` (core mechanism) |
| MTC2·C3 | `features/measuring/__tests__/mtc2_dimensions.test.tsx` `mtc2_c3_exactly_the_unmeasured_row_shows_not_measured_with_the_dot_and_done_counts_it` |
| MTC2·C4 | `features/workspace/__tests__/id3_place_send_keep.test.tsx` (the MTC2·C4 test: no "Keep as guide" on a card or in the large view); the workspace suite green |
| MTC2·C5 | `mtc2_dimensions.test.tsx` `mtc2_c5_the_popup_over_a_workspace_with_views_1_and_2_warns_of_no_same_key` (`console.error` spy) |
| MTC2·C6(a) | `crates/testkit/tests/suite/tape/mtc2_start_over.rs` `mtc2_c6a_start_over_clears_every_dimension_as_one_step` |
| MTC2·C6(b) | same file `mtc2_c6b_nothing_measured_is_refused_and_nothing_recorded`, `mtc2_c6b_phone_route_refuses_nothing_and_applies_a_request_id_once` |
| MTC2·C6(c) | `mtc2_dimensions.test.tsx` `mtc2_c6c_start_over_asks_then_calls_once_and_the_first_step_is_the_card`, `mtc2_c6c_cancel_calls_nothing_and_with_nothing_measured_the_entry_is_disabled` |

## Assumptions
- The other lines of the view are faint (grey, 35 % opacity, thin), not hidden. The dot uses the Settings kit token `--warn`.
- The easing is `cubic-bezier(.22, 1, .36, 1)` as a CSS transition, not Motion. Reduced motion turns the glide off.
- A file that fails to load counts as "ready", so the frame never waits forever on a broken file.
- The "first view" for a step without a line, and for Done, is the first view in the read's order that has a drawing.
- Start over clears every dimension field the run's steps write (available steps, unique keys). The run's kept count
  answers and `last_write` are cleared too. The run moves to the first empty step, which after a clear is step 1. Start
  over is refused with `invalid_value` "nothing to clear" when no field held a live value, and outside the Dimensions
  page.
- C6(a)'s test puts the run on step 3 (index 2) before Start over, not step 5. The fixture guide is shorter; the
  outcome checked (back on step 1) is the same.
- The words of the screens are constants in `lib/measuring/words.ts` (`NOT_MEASURED`, `START_OVER_*`), so the phone
  (MTC3) uses the same wording.

## Deviations
Files changed outside U1's **Files** list. Each one is needed by a listed change:
- `crates/core/src/services/attributes.rs`: the new `clear_values`, which clears several keys as one undo step. No
  existing write path cleared several fields as one history step.
- `crates/integrations/src/measuring/mod.rs`: `MeasuringRuntime::start_over`, the seam the Mac command and the phone
  route both call.
- `apps/desktop/src/lib/query/readGuard.ts`: classifies the two new service functions (the read guard test requires
  it).
- `apps/desktop/src/lib/measuring/words.ts`: the new words.
- Older tests updated for the removals and the new read:
  - `features/measuring/__tests__/{mt2_dimensions,mt2_drawing}.test.tsx` and `serviceMock.ts`;
  - `features/workspace/__tests__/{cr35_frame_shown,cr37_not_on_this_piece,cr42_card,id3_place_send_keep,id3_strip}.test.tsx`.

No backend change other than Start over.

## Files changed
Checkpoint `e573dddf` (36 files) plus the continuation `4f0ba229`.
- **Rust:**
  - `apps/desktop/src-tauri/src/commands/measuring.rs`, `apps/desktop/src-tauri/src/lib.rs`
  - `crates/core/src/services/{measuring.rs,attributes.rs}`
  - `crates/integrations/src/measuring/mod.rs`
  - `crates/integrations/src/phone/{measuring.rs,routes.rs}`
  - `crates/testkit/tests/suite/tape/{mod.rs,mtc2_start_over.rs}`
- **UI:**
  - `apps/desktop/src/features/measuring/{DimensionsStep.tsx,MeasuringPopup.tsx,StepDrawing.tsx,TapeMenu.tsx,measuring.css}`
  - `apps/desktop/src/features/measuring/__tests__/{mt2_dimensions,mt2_drawing,mtc2_dimensions,mtc2_drawing}.test.tsx`
  - `apps/desktop/src/features/measuring/__tests__/serviceMock.ts`
  - `apps/desktop/src/features/workspace/{DimensionCard.tsx,DimensionsStrip.tsx}`, `KeepAsGuideDialog.tsx` (deleted)
  - `apps/desktop/src/features/workspace/__tests__/{cr35_frame_shown,cr37_not_on_this_piece,cr42_card,id3_place_send_keep,id3_strip}.test.tsx`
  - `apps/desktop/src/lib/measuring/{zoom.ts,words.ts}`, `apps/desktop/src/lib/measuring/__tests__/mtc2_zoom.test.ts`
  - `apps/desktop/src/lib/query/{keys.ts,reads.ts,readGuard.ts}`
  - `apps/desktop/src/services/{measuring.ts,bindings.ts}`
- **Docs:**
  - `docs/guide/{02_architecture.md,04_change_impact.md}`
  - `docs/implementation/plans/MTC2_mac_corrections.md` (Tracker line and Review log only)
- This handoff.

No archgraph or other tool-recorded state.

## Checkpoint SHA
1. `e573dddf`: round 1's work, up to the network cut.
2. `4f0ba229`: the continuation (rustfmt of `mtc2_start_over.rs`, tracker IMPLEMENTED, review log).

## Stamp
The full §7.3 gate, run once, one command after the other:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built (chunk-size warning only, pre-existing) |
| `cargo test --workspace --no-fail-fast` | exit 0; 4588 passed, 0 failed (suite 2685 passed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | First run: a diff in `mtc2_start_over.rs` (round 1's test). I ran `cargo fmt --all` and re-checked: clean. Formatting only; nothing re-run. |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 323 files, 2288 tests passed |

Unit test commands before the gate:
- `npx vitest run src/features/measuring src/lib/measuring src/features/workspace`: 49 files, 314 tests passed
- `cargo test -p psm-testkit --test suite tape::`: 134 passed

## Manual try-out
On this Mac, in the dev app on `~/psm-tape-dev`, with the tape or `PSM_DEV_TAPE=1`:
1. Open a Dining Tables session → Measure → Continue to measure. The view's example drawing shows at once, zoomed onto
   Height's line, which is orange with its value beside it.
2. Press the tape (or the dashed Press tape). The frame glides to the next line. No grey square appears at any step or
   at Done.
3. Choose a step that has no line (End leg gap). The first view shows whole, with no highlight.
4. Leave a step empty and go on. Its row says "Not measured" with a small dot, and Done says "1 not measured".
5. Open ⋯ → Start over… → Start over. Every dimension is cleared and the first step is current. Press ⌘Z in the
   workspace and every value comes back. With nothing measured, the entry is greyed out.
6. In the workspace's dimension cards there is no "Keep as guide" any more. The console shows no "same key" warning.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
