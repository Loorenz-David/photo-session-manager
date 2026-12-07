---
plan: CR15_shutter_first
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus (pipeline-reviewer, Opus 5.5)
---
# CR15 — The shutter first: review r1

**Verdict: APPROVED_WITH_NOTES.** All 35 rows across the four units hold at their boundaries, and the checks are green.
No B1–B4 findings. There are 5 notes in `docs/implementation/backlog_corrections/CR15_shutter_first.md` (the plan names
that file as this track's notes destination).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** The Tracker read IMPLEMENTED. Checkpoints U1 `27de1881`, U2 `d51a152a`, U3 `48717682`, U4 `8ffb269c` (+ close
  `01c2fe00`, docs only) are in `git log`.
- **Perimeter.** For each unit, `git show --stat` equals the handoff's declared list for that unit. Every path outside
  the plan's Files lists is disclosed:
  - `camera/runtime.rs` (`now_ms`), `phone/mod.rs`, `ports/store.rs`, `sqlite/{store,ensure}.rs`, `phone/socket.ts`;
  - `lib.rs`'s fmt reflow in U2;
  - four earlier tests (`cr12_c4d`, `cr13_c3a`, `cr14_c11a`, `lv7_c3a`), each with its clause.
  The scratch measurement test is not tracked. `git status` is clean.
- **Checks (Review mode, each run once, one at a time).**
  - `cargo test -p psm-testkit --test suite -- cr15_shutter_first:: cr13_prediction_cases::`: 23/23.
  - `npm run build`, then `cargo test -p psm-desktop --lib asset_scope`: 2/2.
  - `npx vitest run src/phone src/components/photo src/features/search`: 46 files, 459/459.
  - `npm run typecheck`: clean.
  - The implementer's closing-gate stamp on tree `8ffb269c` stands: suite 1869, clippy, fmt, sidecar 2/2, typecheck,
    npm test 1520. The tree has changed only in docs since then.
- **U1 (QP3, QP4 v9).**
  - `asset_scope_dirs` = previews, templates, `paths.quick()`. The setup has one `allow_directory` call, inside the loop
    over that list.
  - `PhotoPreviewImage` and `PinnedPhoto` choose adjusted → quick → embedded.
  - C2's fixtures carry both a quick path and an embedded path, so the old order fails them.
- **SF1/SF2 (`routes.rs::capture`, `fire`).**
  - The capture never takes the turn. Before the camera command it does only: handles, `verify`, the request id, the
    per-pairing capture lock (only with an id), `recall`, the body, `guard`, the `CameraService` health checks, and
    `capture_named`'s record. `ensure_fed` and `rev` come after the command.
  - A repeat answers the stored `capture_id` with the current `rev` and writes no `capture.tap`.
  - C3(a) would time out on the old lane, where the capture blocked on the held turn.
- **SF3.**
  - `capture_named` writes the record under the `named` mutex, around the camera command. `bind_exposure` takes the same
    mutex (`take_named`) before its transaction. So the record exists by construction.
  - `in_template` turns a foreign container into none. The advance runs from `binding.container_id`. A late match keeps
    the earlier binding.
  - A record is forgotten at use, at `clear`, after 60 000 ms, or beyond 32.
  - Lock order holds:
    - The HTTP thread holds `named`, then takes the adapter's `state`, `focus` and `supervisor`, each briefly.
    - The runtime tick releases `supervisor` before `adapter.step`.
    - `step` calls `exposure_observed` without `state` held.
    - So there is no cycle.
- **SF4 (`FocusMemory`).**
  - `requested` runs on every `focus` call: the tap, and the clear (a `focus` with `af=false`). The helper answers a
    clear `af:"skipped"`, which maps to `NoReport` and forgets the success.
  - Only a result of the newest request is kept as a success. `af=0` iff the age is ≤ 10 000.
  - The memory sits in the adapter's `capture`, so the Mac's own shutter is covered (C6(a)).
  - C5(a)–(e) assert the exact `af` and line at 9 999 / 10 001 ms, not-found, a newer request, and clear.
- **SF5.** `tap_to_mac_ms` = the App's clock at handler start − `tapped_at`, or `-`. C7 asserts the exact lines.
- **SA1.** In `action`, `drop(turn)` comes after the stored outcome (or the recall), before `with_session`. Every phone
  action goes through `action`.
- **SA2/SA3.**
  - `get` matches session, rev and `now < valid_until`. `put` stores the rev that was read before the build.
  - A build that fails keeps nothing, and an older rev never replaces a newer one.
  - `valid_until` = min(the oldest hold's `exposed_at + FIFO_WINDOW_MS + 1`, `built_at + 2 000`).
  - Checked: every phone action announces synchronously. Composition saves emit `PhotoChanged`. `AppEventsBridge`
    raises `rev` inside `emit`. So an action's answer can never be served a view from before the action.
  - C8(d) builds 0.5 s before the window end, so it fails without (b).
- **SA4.**
  - One `template_of` (so one settle), with `current_in` inside the same transaction.
  - Batched place, composition and quick reads, with the same rows and the same NotFound semantics as the old
    per-photo reads.
  - All `metadata` calls happen in `assemble`, after the transaction.
  - The indexes are additive (`ensure.rs`).
  - The measurement, its numbers before and after, and the causes removed are in the plan's Review log.
- **SF6 / PL v9 (phone).**
  - `onCapture` names the shown view's current shot and adds the capture through `capture-add`, which drops only unsent
    `current` entries of the same session. It sends at once, beside the queue; the queue skips captures.
  - After the answer, a read starts only if `wanted > shown`.
  - A carried `shot_filled` shows no notice.
  - `predict` binds to `action.shot`.
  - C11(a) would fail on the old queue.
- **Assumptions.** None of 1–19 contradicts 10J LV-D24 or §5 SF/SA. The narrative explains 3, 4, 8, 9, 14, 15 and 17,
  and the 2-second reuse, in plain words.
- **H1–H8 hold.**
  - H1: no external write.
  - H2: no RAW is touched.
  - H3: no pixel processing.
  - H4: a capture with an id fires once while remembered.
  - H5: no UI automation.
  - H6: no commerce.
  - H7: `FOCUS_FRESH_MS` and named shots are generic.
  - H8: the rules live in core and the adapter; the routes stay thin.
- **Guide.** `01`, `02`, `04` and `05` carry the shutter lane, the named shot, focus memory, the view cache, the new log
  lines and the "shutter was late" recipe.

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog_corrections/CR15_shutter_first.md`:
1. C13(a) asserts `wait_ms = 0` (declared deviation from the row's 12 ms). On that input, a constant 0 would also pass.
   The production code is right by reading. A resend-path input would discriminate without counting clock calls.
2. C4(a)'s U1 fixture gives B for both "move on from C" and "do not move on". It does catch moving on from the current
   shot, which gives Free.
3. C1(b) is a source-text check of `lib.rs`, so a harmless rename turns it red (plan-allowed instrument).
4. Four earlier tests changed beyond the plan's list. All are declared, each with its clause.
5. A phone view still takes the store lock about five times, outside its transaction. That matters if the owner's next
   log shows store waits.

## Lessons for the plans
- A timing row needs an input the boundary can produce without counting clock calls. For the phone's capture, the
  resend path is that input.
- A named-shot row needs a fixture where the next untaken shot after the named one differs from the current shot.
- When a request body or log line gains a field, grep every test that asserts it exactly, and list each one under
  "Earlier tests expected to change".

## Write perimeter
- `docs/implementation/plans/CR15_shutter_first.md`: Tracker line and Review log entry only.
- `docs/implementation/backlog_corrections/CR15_shutter_first.md` (new).
- `docs/implementation/narratives/CR15_shutter_first.md` (new).
- This handoff.
- No production or test file was edited. There were no mutation probes (flow §4), no archgraph delta, and no commits
  (the runner commits).
- Build artefacts only: `apps/desktop/dist/` (`npm run build`) and cargo `target/`.
