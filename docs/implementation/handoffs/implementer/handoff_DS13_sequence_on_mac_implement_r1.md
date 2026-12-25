---
plan: DS13_sequence_on_mac
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: Claude Opus 5.5 (pipeline-implementer, plan `implementer: opus`)
---

# DS13_sequence_on_mac implement r1 handoff

Gate: intention RATIFIED; `plans/DS12_session_sequence.md` Tracker APPROVED (2026-12-25); DS13 was NOT_STARTED. Passed.

## What was built

- **New session goes on into measuring.** Picking an item (a Mac item, a shop product, a Manager hit) or creating one now
  makes the session and asks the Mac's New session sequence once. The New session window closes, the session opens, and
  the measuring popup opens over it on the page the Mac chose: **Properties** or **Dimensions**. When nothing is missing,
  no popup: the session just opens. If the sequence call fails, the session still opens and a message says why; the
  session is never made twice.
- **The window asks no properties any more.** Its "Properties for the shots" step is gone; those fields live on the
  popup's Properties page (one place, one write path, MC-MT15). The window no longer reads the shop itself either: the
  Mac reads it before it decides the page.
- **The popup's last button** reads **Open session** when the run came from New session and **Done** otherwise (tape
  button, Dimensions strip). On a New session run it is grey while a required value is missing, and its note says
  "Still needed: Depth". If the Mac refuses Open session (`values_missing`), the popup stays and shows the names from the
  refusal. On Properties, a New session run with nothing left to measure ends in **Open session** directly.
- **Required marks.** A step the sets or the drawing's size need (or the guide marks) shows **Required** on its row and its card.
- **× always leaves** the popup with the session open (both pages).
- **"Dimensions to take"** shows on the session's photo panel header while the Mac names required dimensions still missing;
  its tooltip names them. Pressing it opens the popup on Dimensions (sequence `dimensions_to_take`). It disappears by itself
  once the values arrive (the Mac re-sends the session view; the button only follows it).
- **Unchanged:** opening a session from the list, moving photos and the tape button start no sequence; the tape button
  opens measuring as before (Properties, "Continue to measure", Done).
- Guide updated: `01_product.md` (create a session), `02_architecture.md` (the dialog and the Mac's screens),
  `04_change_impact.md` (the New session dialog row; the "set" wording row).

## Tests → criterion rows

| Row | Test (file) | Boundary |
|---|---|---|
| DS13·C1(a) | `ds13_c1a_a_picked_item_opens_on_properties`, `ds13_c1a_a_new_item_opens_on_properties` (`features/measuring/__tests__/ds13_sequence.test.tsx`) | New session window + popup host (DOM), services mocked: one `sessionSequenceBegin(90, 'new_session')`, `onOpened(90)`, popup heading Properties, no window, no fields, no form read |
| DS13·C1(b) | `ds13_c1b_the_answer_dimensions_opens_the_popup_on_dimensions`, `ds13_c1b_the_answer_session_opens_the_session_without_a_popup` | same |
| DS13·C2 | `ds13_c2_the_session_opens_the_error_shows_and_no_second_session_is_made` | same: `onOpened(90)` once, toast with the backend's text, `createSession` once, no popup |
| DS13·C3 | `ds13_c3_open_session_disabled_then_enabled_and_done_on_a_tool_run` | popup (DOM) driven by `measuring_changed` snapshots |
| DS13·C4 | `ds13_c4a_close_on_each_page_closes_the_popup`, `ds13_c4b_a_refused_open_session_keeps_the_popup_with_the_names` | popup (DOM): `measuringClose` per page, popup gone; refused `measuringDone` → popup stays, status "Still needed: Depth", no toast |
| DS13·C5 | `ds13_c5a_properties_with_nothing_left_to_measure_ends_in_open_session`, `ds13_c5b_a_required_step_is_marked_required`, `ds13_c5c_the_steps_changed_notice_says_press_again` | popup (DOM) |
| DS13·C6 | `ds13_c6_shown_while_depth_is_missing_gone_when_empty_and_it_starts_dimensions` (`features/workspace/__tests__/ds13_dimensions_to_take.test.tsx`) | photo panel header + popup host (DOM), session view kept in the window client: shown, gone, one `sessionSequenceBegin(7, 'dimensions_to_take')`, popup on Dimensions with Open session disabled |
| DS13·C7 | `ds13_c7a_opening_from_the_list_and_moving_photos_start_no_sequence`, `ds13_c7b_the_tape_button_opens_measuring_as_today` | the window as `App` composes it (header, Sessions page, workspace) and the tape button: `movePhotos` called, `sessionSequenceBegin`/`measuringOpen` not; tape → `measuringOpen(7)`, popup with Continue to measure |

No core mechanisms (the plan lists none); no unit tests added.

**Declared re-derivations** (master_plan_sheet §3; book 10I MC-MT15: "the Mac window's own property fields are replaced by
this sequence, so there is one place and one write path"; MC-MT15 (2): the shop's values are read first by the sequence):

| Test | Old outcome | New outcome |
|---|---|---|
| `cr9_c12a_…` | rule fields shown in the window, saved on blur, Open session → `onOpened(70)` | `onOpened(70)` after one `sessionSequenceBegin(70,'new_session')`; no fields; no rule-key or form read |
| `cr10_c15c_…` | the window's hint "These decide which set of the Table template you shoot." | the hint is absent (its step is gone) |
| `cr9_c12b_…` | existing item's fields prefilled; a choice saved on change | `onOpened(90)` after the sequence; no field; nothing saved |
| `cr9_c13a_…` | rule keys asked for "Chair", `[]` → opens at once | opens at once; rule keys not asked |
| `cr9_c13b_…` | failed rule-key read → opens | unchanged outcome (opens), now via the sequence |
| `cr9_c13c_…` | a failed save shown in the window, which stays until Open session | the window saves nothing; opens at once; no alert |
| `cr22_c11b_…` | opens while the window's `refreshItem(9)` runs | opens after the sequence; the window calls no `refreshItem` |
| `cr22_c11c_…` | waits for the window's shop read, then shows its properties step | waits for the sequence answer (the Mac reads the shop first), then opens; no form read, no step |

## Assumptions

1. **"The session's header" is the photo panel's header** (the plan's file list names `PhotoPanel.tsx` and `workspace.css`).
   "Dimensions to take" sits beside the photo counts as the existing action pill (`pill pill-action`, ruler icon, warning
   border); its tooltip names the missing ones ("Still needed: Depth"). Delegated choice.
2. **Properties' last button** becomes Open session only on a `new_session` run with no empty step and nothing blocking
   (MC-MT15 "Continue … opens the session when no available step is empty"; "with no guide the last button of Properties is
   Open session"). A tape-button run keeps "Continue to measure" there, as today.
3. **A refused Open session's names** show in the popup until the next snapshot arrives; any other refusal stays a toast.
4. **A failed sequence** is shown as a toast with the Mac's sentence (the window closes as the session opens).
5. **The window no longer calls `refreshItem`** for a linked item, nor for a Manager pick of a linked Mac item: the
   sequence reads the shop (MC-MT15 (2); types without sets or a guide are read in the background by the Mac).
6. **"Required"** is shown for any run (tool runs too): the book says a step is shown required when it is in the required
   set or the guide says so; only the blocking is limited to New session runs. On a list step only its first row carries it.
7. **"Dimensions to take" reads no session view of its own**: it follows the view the workspace keeps (`enabled: false`), so
   opening a session costs no extra read.
8. The words "Open session", "Done", "Still needed: <names>", "Required", "Dimensions to take" live in `lib/measuring/words.ts`;
   "The list changed — press again" is the Mac's notice text, shown as it comes.

## Deviations

- `apps/desktop/src/features/measuring/runAction.ts` changed (not in the plan's list): one helper, `refusedNames`, reads the
  labels of a `values_missing` refusal, beside the existing `errorCode`.
- Backlog note DS12 (3) (make `SessionViewResponse.dimensions_to_take` required in TypeScript) **not done**: it needs a Rust
  DTO change (the field's `serde(default)`), outside this phase's files; the screen reads a missing value as empty.
- Tracker actor written as `opus` (the plan's `implementer: opus`), not `codex` as the prompt template says.
- The full Rust suite was started with the tool's background mode and awaited (nothing else ran meanwhile); one cargo
  command at a time throughout.

## Files changed

Code: `apps/desktop/src/features/sessions/NewSessionDialog.tsx`, `apps/desktop/src/features/sessions/SessionProperties.tsx`
(deleted), `apps/desktop/src/features/measuring/{MeasuringPopup.tsx, PropertiesStep.tsx, DimensionsStep.tsx, StepCard.tsx,
measuring.css, runAction.ts}`, `apps/desktop/src/lib/measuring/words.ts`, `apps/desktop/src/features/workspace/DimensionsToTake.tsx`
(new), `apps/desktop/src/features/workspace/{PhotoPanel.tsx, workspace.css}`.
Tests: `apps/desktop/src/features/measuring/__tests__/ds13_sequence.test.tsx` (new),
`apps/desktop/src/features/workspace/__tests__/ds13_dimensions_to_take.test.tsx` (new),
`apps/desktop/src/features/sessions/__tests__/{cr9_new_session_properties.test.tsx, cr22_open_and_start.test.tsx}` (re-derived).
Docs: `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`, `docs/implementation/plans/DS13_sequence_on_mac.md`
(Tracker line, Review log). This handoff (committed by the runner). No Rust, no bindings, no archgraph state.

## Checkpoint SHA

`03ef3b0b` — `CHECKPOINT (not approved): DS13 New session on the Mac goes on into measuring; Open session; Dimensions to take`
(20 paths; the handoff is not in it).

## Stamp

Closing gate, once, one command after the other:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| `cargo test --workspace --no-fail-fast` | psm-testkit suite 3 103 passed, **102 failed — all in the known modules** `p45_sidecar_and_protocol` (2), `p46_direct_camera_adapter` (25), `p48_camera_ownership` (30), `p49_capture_one_alongside` (1), `p50_camera_settings_and_support` (15), `p51b_fingerprint_exact_confirm` (4), `p53_camera_upload_and_log` (1), `p54_camera_cable_and_take_back` (6), `p55_camera_setup_polish` (2), `p57_camera_auto_take_back_and_run2_fixes` (6), `p60_take_back_and_self_healing` (5), `p63_final_check_fixes` (2), `ucn_settings_log` (3); every other target ok; 18 min wall-clock |
| the 13 modules above alone, directly after (`cargo test -p psm-testkit --test suite -- p45_sidecar_and_protocol:: … ucn_settings_log::`) | **158 passed, 0 failed** → the known failure (master_plan_sheet §7) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 396 files, **2 714 passed** |

While working: the two DS13 files (14/14), the two re-derived files (13/13), `src/features/{sessions,measuring,manager,shell}`
and `src/lib/{query,measuring}` (393/393), `src/features/workspace` (337/338: `p33_split_grid` C4(d) failed once under load
at 1 058 ms and passed alone, 7/7; it passed in the full `npm test`).

## Manual try-out

Dev app on scratch data: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev`. Needs an item type
with a Dimension guide whose views have their sizes confirmed (Settings › Views, "Drawn at"), e.g. a sideboard.
1. **New session**, pick (or create) a sideboard without measurements: the window closes, the session opens and the measuring
   popup asks for what is missing (Properties first if a set field is empty, else Dimensions, set dimensions first).
2. Leave Depth empty: the last button reads **Open session**, is grey, and says "Still needed: Depth"; Depth's row says Required.
3. Press ×: the session is open, and the photo panel header shows **Dimensions to take** (hover: "Still needed: Depth").
   Press it, type the depth, press **Open session**: the popup closes and the button is gone.
4. Start **New session** again for the same item: it opens at once, no popup.
5. The **Measure** (tape) button still opens the popup on Properties with "Continue to measure", and its last button reads **Done**.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
