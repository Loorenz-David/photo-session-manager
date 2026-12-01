---
plan: CR14_quick_picture
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus (pipeline-reviewer, Opus 5.5)
---
# CR14 — The quick picture: review r1

**Verdict: APPROVED_WITH_NOTES.** All 30 rows across the three units hold at their boundaries, and the checks are green.
No B1–B4 findings. There are 5 notes in `docs/implementation/backlog_corrections/CR14_quick_picture.md` (the plan names
that file as the notes destination for this track).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** The Tracker read IMPLEMENTED. Checkpoints U1 `cb357e23`, U2 `e2d0d641` and U3 `4da326a7` (plus close
  `42086a1c`, docs only) are in `git log`.
- **Perimeter.** For each unit, `git show --name-only` equals the handoff's declared list for that unit (71 paths over
  the range). Every path outside the plan's Files lists is a disclosed deviation:
  - `domain/session.rs`, `services/sessions.rs`, `integrations/src/lib.rs`, `current_shot.rs`, `PhotoPanel.tsx`;
  - the TS fixtures (construction only, required by the generated types) and `remotePhotos.ts`;
  - `p01_storage_identity.rs`;
  - `lv3_main.test.tsx` (`lv3_c14f`, with QP7 as its clause, as the plan allowed).
- **Checks (Review mode, each run once, one at a time).**
  - `cargo test -p psm-testkit --test suite -- cr14_quick_picture::`: 13/13.
  - `npx vitest run src/features/workspace src/phone`: 55 files, 509/509.
  - `npm run typecheck`: clean.
  - The implementer's closing-gate stamp on tree `4da326a7` stands: suite 1847, clippy, fmt, sidecar 2/2, typecheck,
    npm test 1510. The tree has changed only in docs since then.
- **Nothing else moves.**
  - `bind_exposure` runs exactly as before. Its events are only held until the quick row is written, then emitted
    unchanged; a late match adds one `PhotoChanged` per photo.
  - `live_view.rs` and the sidecar are untouched; only `newest()` is read.
  - Placement and filing are unchanged. Arrival adds `adopt_frame` with the quick size, synchronously after
    `place_arrival`. `adopt_frame_tx` sets a frame only when none exists, so the embedded-JPEG job's camera frame is
    then skipped (P58).
- **Picture order.** It is adjusted → quick → embedded JPEG → thumbnail in all three places:
  - `phone_view::preview_file`. `image()` falls back to the next picture if the quick file has gone.
  - `Thumb`: thumbnail ?? adjusted ?? quick ?? original. The thumbnail is written only beside the adjusted preview
    (`store.rs:2819`), so it never comes before the quick picture.
  - `StageImage`: the quick picture is the base layer and stays under the adjusted layer until that layer has loaded.
- **Removal follows QP6's three rules only.**
  - `preview`: in `PreviewService`, after `complete_preview` has committed the adjusted path.
  - `never_came` and `expired`: in `sweep`, at each exposure and once at runtime start.
  - Removal deletes the row first, then the file. No other code path deletes quick files.
- **QP1/QP2.**
  - Exposures with no frame log `no_live`. A frame captured more than 2 000 ms before the exposure's `created_at` logs
    `stale`.
  - The file is written before its row, and a failed insert removes the file.
  - `quick.kept` has the exact field set.
  - The table comes from `ensure_quick_pictures` (`IF NOT EXISTS`), and `AppPaths` creates the `quick/` folder.
- **QP3.**
  - `TemplateView.incoming` comes from `ShotPlan.holds` in a templated session and from `hold_times` in an untemplated
    one.
  - `PhoneShot.quick` is set only while `incoming`.
  - `incoming_quick` is built in the same loops that count PH6b, so its lengths always match the counts.
  - The quick route serves only an exposure of the active session (404 otherwise) and uses the shared `file` helper,
    so SY4's cache rule applies.
- **QP7.**
  - The shutter is a pending `capture` sent through `SessionSync.act`, which closes the CR12 carry-over.
  - The HTTP answer only marks the action accepted (`awaiting`), and the queue does not send an awaiting capture again.
  - `exposed` with `rev` r marks it answered at r. `failed` drops it, shows "Not taken. Try again." and starts one
    read. The 8 s bound still applies.
  - `predict` mirrors CS5: the bound shot is `incoming` and the current shot moves to `nextUntaken` after it. In Free,
    one more Condition tile (templated) or extras tile (untemplated) is added and the current shot is the first not
    taken.
  - Parity cases 26–27 are recorded by the suite from the Mac's real routes and the fake helper's `capture.exposed`.
- **CR13 carry-overs.**
  - (1) Checked, and correct: the direct adapter's `capture` answers at acceptance.
  - (2) Applied: a save whose values the view already holds (`sameValues` and `state ok`) predicts no change.
  - (3) Applied: case 23 sets `values_json()` before the reset.
- **Tests (B2).** Each row's test checks the row's outcome at the row's boundary and would fail on a wrong outcome.
  Discriminating points read:
  - C3(a): bytes = J and ≠ the embedded JPEG.
  - C4(a): centre and ratio within 0.001, plus the exact `quick.dropped` line.
  - C4(b): cannot pass without the quick frame, because the composition POST would be refused as `frame_unknown`.
  - C5(a/b): exact reason lines, and the embedded JPEG served afterwards.
  - C7(b) and C11(b): no `data-over` and no `<img>`.
  - C11(c): the tile's markup equals its markup before the press.
  - C11(d): nothing is revoked before `load`.
  - C14(b): compares the owned fields plus `incoming`.
  - No test reads internals, and no test traces to no row.
- **Assumptions (1–13).** Each lies within the plan's Delegated choices or the QP text, and none contradicts 10J
  LV-D23 (3). Assumptions 7, 8, 10 and 12, plus the queueing in note 3, are explained to the owner in the narrative.
- **Hard constraints H1–H8.**
  - H1: nothing is written to an external platform.
  - H2: the RAW files are untouched.
  - H3: the frame is stored exactly as received, with no pixel processing.
  - H4: `INSERT OR REPLACE` and the idempotent delete make the steps safe to repeat.
  - H7: only core vocabulary is used; `quick_pictures` is keyed by exposure.
  - H8: the logic is in `psm-core`; the routes and Tauri commands are thin.
- **Guide.**
  - `01_product.md` has the feature and its Book pending row.
  - `02_architecture.md` and `04_change_impact.md` are updated.
  - `05_working.md` has the three log lines and the 27-case file.

## Findings
None blocking: no B1–B4.

## Notes written to backlog
These are in `docs/implementation/backlog_corrections/CR14_quick_picture.md`:
1. A crash between writing the quick file and writing its row leaves a file that no QP6 rule removes.
2. When the Mac kept no quick picture but the phone had drawn its own frame, the phone's frame leaves when the Mac's
   view lands, instead of staying until a Mac picture loads (QP7 wording). This is rare and nothing wrong is shown.
3. The shutter now waits its turn behind an action still in flight (PL4/QP7 order). The owner's try-out watches for
   delay.
4. In the dark theme the Mac's sweep is inverted (assumption 7). C9(a) checks the light theme only.
5. In `previews.rs`, `photos_for_raw(...)?` inside the drop loop can skip the committed preview's `PhotoChanged` events
   on a store read error.

**Carry-forward dispositions.**

| Note | Destination |
|---|---|
| 1 | Next phase touching QP6 retention |
| 2 | Owner try-out (narrative step 2); fix only if seen |
| 3 | Owner try-out (narrative step 8); coordinator if felt |
| 4 | Owner (narrative, Choices made for you) |
| 5 | Next phase touching `previews.rs` |

**Lessons for the plans.**
- The plan's notes destination (`backlog_corrections/<phase>.md`) differs from the review prompt's
  (`docs/implementation/backlog.md`). The prompt template should name the track's backlog file.
- QP7's "stays until the Mac's picture has loaded" leaves out the case where the Mac's picture is null. A future
  contract should state that case explicitly.

## Write perimeter
- `docs/implementation/plans/CR14_quick_picture.md` (the Tracker line and the Review log entry)
- `docs/implementation/backlog_corrections/CR14_quick_picture.md` (new)
- `docs/implementation/narratives/CR14_quick_picture.md` (new)
- this handoff

No production or test file was edited, and no probe was applied (flow §4). Nothing was committed.
