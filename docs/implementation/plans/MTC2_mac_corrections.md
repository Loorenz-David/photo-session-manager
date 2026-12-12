---
phase: MTC2_mac_corrections
title: Corrections after the hardware check, Mac — the view's example drawing shown at once with the line drawn over it, the design's zoom, never an empty square, the not-measured mark, Keep as guide removed, the duplicate-key warning
difficulty: normal
projection: no
depends_on: [MTC1_corrections_backend]
blocked_on: none
implementer: opus
---
# MTC2 — Corrections after the hardware check, Mac (book `10I` §Corrections after the hardware check 1–4; changelog D46)

**Tracker:** APPROVED 2026-12-12 (opus) — review r1 APPROVED_WITH_NOTES: all 13 rows have a boundary test that fails on a wrong outcome; tape:: 134, UI 341, clippy, fmt, typecheck green (reviewer run); H1–H8 hold; notes N1–N7 in `backlog_tape/MTC2_mac_corrections.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MTC1_corrections_backend.md`.) Written by the orchestrator 2026-12-12 (owner D46).

## Goal
The Mac popup's Dimensions page (`apps/desktop/src/features/measuring/`) after MTC1:
1. **Drawing from the run's one read** (MTC1's read; its name in `master_plan_tape.md` §4 "MTC1"). When the run opens,
   read the views once (TanStack Query, as the window's other kept reads: `lib/query`) and **preload every view's
   drawing** (`new Image()` per file). `StepDrawing` shows the current step's view drawing and draws **all of that view's
   lines over it as SVG** — the current line highlighted in the design's orange with ticks and its value typing in at
   its side (as today's `mt-line-value`, in step with the card), the others faint or hidden (the design's look:
   `docs/intention/evidence/design/10I_measuring_mac.dc.html` `renderVals`). No per-step render call remains
   (`illustrationRender` / `illustrationReferenceRender` are no longer imported here).
2. **Never empty:** moving between steps keeps the previous image until the next one has loaded; a step with
   `drawing = null` and Done show the **first view's** drawing (the first with a drawing) unzoomed with no highlight; a
   view whose drawing is `null` shows its name and "No drawing for this view yet — make one in Settings › Views"
   (never a blank square). The view's name stays in the top-left corner.
3. **The design's zoom** (`10I` §Corrections 3), in `apps/desktop/src/lib/measuring/zoom.ts` (shared with the phone,
   MTC3): the **context box** = the line's own box widened by 15 % of the line's length at each end and, across the
   line, at least 40 % of the line's length and at least 20 % of the drawing's shorter side, centred on the line; scale
   `min(W/bw, H/bh) × 0.86` clamped to [1, 2.5]; the drawing is letterboxed in the square at its own aspect (the read's
   width × height) and points map through the letterbox; the frame glides 0.6 s eased (the design's easing) and does
   not leave an empty band at an edge when the box allows.
4. **The not-measured mark:** a row whose step has `measured = false` (MTC1) and is not the current one shows, in its
   value slot, "Not measured" in the design's secondary text with a small warning-colour dot (Settings kit tokens);
   Done's "k not measured" stays.
5. **Keep as guide removed** (10I §Corrections 1): its button in the dimension cards and `KeepAsGuideDialog.tsx`
   are removed with their tests (`features/workspace`: `DimensionsStrip.tsx`, `DimensionCard.tsx`, the tests that
   import it — list each); nothing else in the illustrator changes.
6. **The React warning** "Encountered two children with the same key, `1`" (and `2`) seen while measuring: find its
   component (render the popup over a workspace whose views have ids 1 and 2; candidates: `DimensionsStrip.tsx:67`
   `key={card.view_id}`, `DimensionCard.tsx:112`, `ResearchPanel.tsx:193`, `WriterPanel.tsx:57`), make its key unique
   and add a test that fails on the warning (spy on `console.error`).

7. **Start over** (10I §Corrections 8, added by the owner 2026-12-12 while MTC1 ran) — **backend and Mac**: a run
   action `start_over` in `MeasuringService` (one history step through the run's write path: every dimension field of
   the run's guide cleared, lists to empty, the run's kept count answers cleared, the run on step 1; refused with nothing
   to clear), a thin Mac command and the phone route (`POST /api/phone/v1/measuring/start_over`, through the phone's
   `action` wrapper with a request id, like `/measuring/type`), the snapshot sent after it; on the Mac, "Start over…" in
   the popup's three-dot menu on the Dimensions page, with the confirm dialog of the book, disabled when nothing is
   measured. The phone's menu entry is MTC3's.

**Not here:** the phone's screens (MTC3); the instant lane (MTC3); backend changes other than Start over (a needed one
is a declared deviation). Because of Start over this milestone changes Rust: its closing gate is the full §7.3 gate.

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase, one unit; run the **Unit test commands**, then a `CHECKPOINT (not approved):` commit.
- **Row ids** `MTC2·C<n>(<row>)`; tests named after their row.
- **Open details:** `10I` §Corrections after the hardware check, §The design, MC-MT11; the design file; then the smallest
  option; record under **Assumptions**.
- **Test home:** `apps/desktop/src/features/measuring/__tests__/mtc2_*.test.tsx` and
  `apps/desktop/src/lib/measuring/__tests__/` (the zoom); fixtures in `__tests__/fixtures.ts`, `serviceMock.ts`.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MTC2_mac_corrections.md`.
- **Implementer:** `implementer: opus` (owner 2026-12-12: Opus, not Fable).

## U1 — The drawing, the zoom, the mark, the removals

**Files:** `apps/desktop/src/features/measuring/{StepDrawing.tsx,DimensionsStep.tsx,StepCard.tsx,MeasuringPopup.tsx,measuring.css}`,
`apps/desktop/src/lib/measuring/zoom.ts` (+ tests), `apps/desktop/src/services/measuring.ts`, `apps/desktop/src/lib/query/{keys.ts,reads.ts}`
(the run's drawings read), `apps/desktop/src/features/workspace/{DimensionsStrip.tsx,DimensionCard.tsx,KeepAsGuideDialog.tsx}`
and their tests, the component the duplicate key comes from, for Start over: `crates/core/src/services/measuring.rs`, `crates/core/src/domain/measuring.rs`, `apps/desktop/src-tauri/src/{commands/measuring.rs,lib.rs}`, `crates/integrations/src/phone/{measuring.rs,routes.rs}`, `apps/desktop/src/services/bindings.ts` (regenerated), `crates/testkit/tests/suite/tape/{mod.rs,mtc2_start_over.rs}`, `apps/desktop/src/features/measuring/TapeMenu.tsx` (or the popup's menu), `docs/guide/{02_architecture.md,04_change_impact.md}`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MTC2·C1(a) | `StepDrawing` (rendered popup, service mocked) | run with views V1 (drawing, lines d1, d2) and V2 (drawing, line d3); current step d1 | one read of the run's drawings; both files preloaded; V1's image shown; an SVG line at d1's points highlighted; no render call made | 10I §Corrections 1–2 |
| MTC2·C1(b) | same | the step moves d1 → d3 while V2's image has not loaded | V1's image stays shown until V2's `load`; then V2 with d3 highlighted | 10I §Corrections 2 |
| MTC2·C1(c) | same | a step with `drawing = null`; then Done | the first view's drawing, `WHOLE` zoom, no highlight; never an empty frame | 10I §Corrections 2 |
| MTC2·C1(d) | same | the step's view has `drawing = null` | its name and "No drawing for this view yet — make one in Settings › Views" | 10I §Corrections 1 |
| MTC2·C2(a) | `zoom.ts` | a 1600 × 1235 drawing; a vertical line 0.26 → 0.87 of the height at x 0.91 | scale = `min(W/bw, H/bh) × 0.86` of the context box, ≥ 1.35; the line's both ends inside the frame; points mapped through the letterbox (an end at y = 0.26 lands at the letterboxed y, not 0.26 × 520) | 10I §Corrections 3 |
| MTC2·C2(b) | same | a short line (8 % of the width) | scale 2.5 (the cap); the line centred | same |
| MTC2·C2(c) | same | a line across 90 % of the width | scale 1 … 1.1; nothing cut off | same |
| MTC2·C3 | `DimensionsStep` | snapshot with one non-current step `measured = false`, the others true | exactly that row shows "Not measured" with the dot; Done shows "1 not measured" | 10I §Corrections 4 |
| MTC2·C4 | the workspace strip | a session with a drawing | no "Keep as guide" control anywhere; `KeepAsGuideDialog` gone; workspace suite green | 10I §Corrections 1 |
| MTC2·C5 | the popup over a workspace with view ids 1 and 2 | open, measure one step | no "same key" warning (`console.error` spy) | owner log 2026-12-12 |
| MTC2·C6(a) | `MeasuringService` (testkit, `tape/mtc2_start_over.rs`) | run on a guide with a single field (78), a list `[16, 25]`, a kept count answer, the run on step 5; `start_over` | every dimension field empty / `[]`; no kept answer; the run on step 1; **one** history step; one undo restores 78 and `[16, 25]`; properties unchanged; an `Edit` activity signal |
| MTC2·C6(b) | same + phone route | nothing measured; `start_over` (Mac command and `POST …/start_over`) | refused (nothing to clear), nothing recorded; a repeated request id answers once |
| MTC2·C6(c) | the popup | ⋯ → "Start over…" → Start over | the confirm dialog's text; the command called once; the first step is the card; with nothing measured the entry is disabled |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/measuring src/lib/measuring src/features/workspace` ·
`npm run typecheck` · `cargo test -p psm-testkit --test suite tape::`.

## Files expected to change
As U1 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- How faint the other lines of the view are (or hidden); the dot's token.
- The easing curve name (the design's) and whether the zoom transition is CSS or Motion.

## Manual try-out (owner; this Mac, the dev app on `~/psm-tape-dev`, the tape or `PSM_DEV_TAPE=1`)
1. Open a Dining Tables session → Measure → Continue to measure: the drawing is there at once, zoomed onto Height's line.
2. Press the tape (or Press tape): the next step glides to its line; no grey square at any step or at Done.
3. A step with no line (End leg gap): the first view unzoomed, no highlight.
4. "n of m measured": a step left empty shows "Not measured" on its row.

## Closing gate
The full `master_plan_tape.md` §7.3 gate (Start over changes Rust).

## Guide files
`docs/guide/02_architecture.md`, `04_change_impact.md` (the measuring drawing comes from Views; the zoom helper is shared
with the phone).

## Continuation after round 1 (orchestrator, 2026-12-12 18:3x)
Round 1 (Opus) was cut at 18:28 by a network loss (API unreachable) before its handoff. Its work is committed as
checkpoint `e573dddf` (36 files: the drawing, zoom, mark, Keep as guide removal, Start over backend + tests in progress).
Continue from that checkpoint: read `git show --stat e573dddf`, run the unit test commands to see where it stands,
finish what is missing, then the closing gate and the handoff.

## Review log
- **2026-12-12 implement r1 (continued after the network cut; Opus).** Built U1: the run's drawings from one read
  (`reads.measuringDrawings`, every file preloaded, the view's lines drawn over it as SVG, the previous drawing kept until
  the next has loaded, the first view whole for a step without a line and Done, the missing-drawing words); the design's
  zoom (`lib/measuring/zoom.ts` `zoomToLine`, 0.6 s `cubic-bezier(.22, 1, .36, 1)`); the "Not measured" mark; Keep as
  guide removed (button, dialog, tests); the duplicate key (DimensionsStrip cards and `LeftOutLines` keys); Start over
  (service, runtime, Mac command, phone route, ⋯ menu entry with confirm). Assumptions and deviations: see
  `handoffs/implementer/handoff_MTC2_mac_corrections_implement_r1.md` (outside-perimeter files: `services/attributes.rs`
  `clear_values`, `integrations/src/measuring/mod.rs`, `lib/query/readGuard.ts`, `lib/measuring/words.ts`, older tests
  updated). Closing gate green (4588 Rust tests, clippy, fmt, typecheck, 2288 UI tests).
- **2026-12-12 review r1 (opus): APPROVED_WITH_NOTES.**
  - **Gate:** Tracker IMPLEMENTED; checkpoints `e573dddf` and `4f0ba229` exist.
  - **Perimeter:** the range `e573dddf^..4f0ba229` equals the handoff's Files list plus its declared deviations
    (`attributes.rs` `clear_values`, `MeasuringRuntime::start_over`, `readGuard.ts`, `words.ts`, older tests). The
    plan-listed `StepCard.tsx` and `domain/measuring.rs` were unchanged, which is fine. The runner's `aaea5d8c` holds the
    `KeepAsGuideDialog.tsx` deletion and the §4.13 registry (N1).
  - **Checks run once:**
    - `cargo test -p psm-testkit --test suite tape::`: 134 passed;
    - `npx vitest run src/features/measuring src/lib/measuring src/features/workspace src/lib/query`: 341 passed;
    - `npm run typecheck`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`:
      clean;
    - the implementer's full §7.3 stamp stands.
  - **Verified correct, row by row:**
    - **C1(a)–(d):** `StepDrawing` reads `reads.measuringDrawings` once and preloads each file. It keeps the shown
      drawing until `ready` holds the next src. With no own line it takes the first view with a drawing, `WHOLE`, with
      no highlight. A `null` drawing shows `NO_DRAWING` and the name. No `illustrationRender` import is left. The tests
      fire `load` on an `Image` double and assert the src, the SVG line ends through the letterbox, the transform and the
      call counts.
    - **C2:** `zoomToLine` was re-derived against 10I §Corrections 3 and the design's `renderVals`. The tests assert the
      exact formula, the 1.35 floor, the 2.5 cap with centring, and `{1, 0, 0}` for a 90 % line.
    - **C3:** the mark is only on available, non-current rows with `measured = false`, which settles MTC1 N4. The test
      asserts exactly one mark and Done's note.
    - **C4:** the button, the action and the dialog are gone, and the backend is untouched. The test asserts no control
      in any state, card or large view.
    - **C5:** the keys of `DimensionsStrip` and `LeftOutLines` are fixed. The `console.error` test would fail on the old
      `key={card.view_id}`, because its fixture repeats views 1 and 2.
    - **C6:** `start_over` resolves the keys from the available steps and clears them in one `act` (one history step,
      `Edit` signal). It refuses on 0 cleared before touching the run, then clears the answers and `last_write` and
      enters `first_empty`. The phone route goes through `action_by`. The tests assert the cleared values, the property
      kept, one undo restoring 78 and `[16, 25]`, the signal, the refusal recording nothing, and a repeated request id
      applied once. The ⋯ entry asks first, calls once, is disabled with nothing measured, and is absent on Properties.
  - **Assumptions:** none contradicts 10I; each is in the narrative.
  - **Constraints:** H1–H8 hold (no external write; the command and the route are thin; the logic is in the core
    service).
  - **Guide:** 02 and 04 are updated.
  - **Notes:** N1–N7 in `backlog_tape/MTC2_mac_corrections.md`.
