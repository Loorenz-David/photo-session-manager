---
plan: CR15_shutter_first
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: claude-opus
---
# CR15 — The shutter first — implement r1

All four units built in order, each with its checkpoint commit; the closing gate ran once and is green. Tracker:
`IMPLEMENTED`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **The Mac shows the quick picture (U1).** The window may now read `<data>/quick` (`asset_scope_dirs` = previews,
  templates, quick; the setup allows exactly that list through one loop), so the containers, waiting tiles, tiles and the
  large view show the quick picture they already asked for. The hover peek (`PhotoPeek`) and the search window's pinned
  photo show adjusted → quick → embedded JPEG (no sweep on a peek).
- **The shutter lane on the Mac (U2).** `POST /capture` never takes the pairing's action turn and builds no view: before
  the camera command only the pairing check, the session guard, the request-id lookup (under its own per-pairing
  capture lock when it has an id) and the named shot's record; the answer is `{capture_id, rev}`. The body may name the
  shot (`shot: {container_id | null}`): the exposure binds to it (a container outside the effective template → none) and
  the current shot moves on from it; without it, as before. The direct camera remembers the newest tap-to-focus and
  whether it succeeded: within 10 s of a success (and no new tap or clear) every app capture, the phone's or the Mac's,
  sends `af=0`; `capture.request capture= af= focus_age_ms=` and `capture.tap capture= request= tap_to_mac_ms=
  phone_wait_ms=` are logged.
- **Faster answers (U3).** An action's turn ends when its outcome is stored, before its view is built. The Mac keeps
  one view per (session, revision), reused by every answer and read while valid (until a shot it shows on its way ends,
  at most 2 s), `view=built|cached|-` on `phone.request`. Each build logs `phone.view session= rev= ms= current_ms=
  build_ms= files_ms= photos=`. The build reads everything in one store transaction with one settle of the effective
  template, batch reads per session, file look-ups after the store's lock, and two new indexes (measurement in the plan's
  Review log: 0.95 → 0.36 ms at 400 × 25 photos).
- **The shutter lane on the phone (U4).** The shutter is sent the moment it is pressed, beside any action in flight,
  naming the shot shown as current and carrying the tap time in the Mac's clock (`null` before the first clock sample)
  and the phone's wait; unsent shot choices before it are dropped (the shutter carries them); its answer starts no read;
  a `shot_filled` refusal of a choice the shutter carries shows no notice. `predict` binds to the named shot; case 28
  `capture_named_shot` is in the shared case file.

## Tests → criterion rows
| Row | Test | Assertion shape |
|---|---|---|
| C1(a) | `psm-desktop` `cr15_asset_scope_tests::cr15_c1a_asset_scope_has_previews_templates_and_quick` | exact list; `[2] == AppPaths::quick()` |
| C1(b) | `…::cr15_c1b_asset_scope_setup_allows_only_the_list` | exactly one `.allow_directory(` call, `allow_directory(dir, true)` inside `for dir in scope {`, `scope` = `asset_scope_dirs(&app.paths)`, one asset-scope use |
| C2(a) | `cr15_quick_readers.test.tsx` `cr15_c2a_…` | peek `<img src>` = `asset:/q/51.jpg` |
| C2(b) | `cr15_c2b_…` | pinned `src` = `asset:/q/51.jpg`, then `asset:/a.jpg` with an adjusted preview |
| C3(a) | suite `cr15_shutter_first::cr15_c3a_capture_answers_while_the_turn_is_held` | capture 200 within 5 s while turn held; `capture id=<id> af=` line; `/current` unfinished, then 200 after release |
| C3(b) | `cr15_c3b_a_repeated_capture_fires_once` | same id; exactly one `capture id=<first>` line (2 lines total after a later sentinel capture) |
| C3(c) | `cr15_c3c_the_capture_answer_is_its_id_and_rev` | keys exactly `capture_id`, `rev`; `rev` = the next read's `rev` |
| C4(a) | `cr15_c4a_the_exposure_binds_to_the_named_shot` | stored binding C; current B |
| C4(b) | `cr15_c4b_free_named_binds_to_none` | binding none; current B |
| C4(c) | `cr15_c4c_no_shot_binds_to_the_current_shot` | binding B |
| C4(d) | `cr15_c4d_a_named_shot_not_in_the_template_binds_to_none` | binding none |
| C5(a) | `cr15_c5a_no_second_focus_within_ten_seconds` (own process) | line `capture id=<id> af=0`; exactly `capture.request capture=<id> af=0 focus_age_ms=9999` |
| C5(b) | `cr15_c5b_…` | `af=1`; `… af=1 focus_age_ms=10001` |
| C5(c) | `cr15_c5c_…` | `af=1`; `… af=1 focus_age_ms=-` |
| C5(d) | `cr15_c5d_a_newer_focus_on_its_way_focuses_again` | `af=1` |
| C5(e) | `cr15_c5e_a_cleared_focus_focuses_again` | `af=1` |
| C6(a) | `cr15_c6a_the_macs_own_shutter_skips_the_second_focus` | `CameraService::capture` → `af=0` |
| C7(a) | `cr15_c7a_the_tap_time_is_logged` (own process) | exactly `capture.tap capture=<id> request=c-9 tap_to_mac_ms=300 phone_wait_ms=12` |
| C7(b) | `cr15_c7b_no_offset_on_the_phone` | exactly `… request=- tap_to_mac_ms=- phone_wait_ms=12` |
| C8(a) | `cr15_c8a_a_read_with_nothing_changed_reuses_the_view` | equal bodies; `view=` built, cached; one `phone.view` |
| C8(b) | `cr15_c8b_an_actions_view_is_reused_by_the_read` | same rev and session; current built, read cached |
| C8(c) | `cr15_c8c_a_change_builds_the_view_again` | built, built; rev higher; current Free |
| C8(d) | `cr15_c8d_a_shot_on_its_way_ends_the_view_at_its_window` | built (B incoming), cached, built (B not incoming), same rev |
| C8(e) | `cr15_c8e_a_view_is_reused_for_at_most_two_seconds` | built, cached (+1 999), built (+2 001) |
| C9(a) | `cr15_c9a_each_build_logs_its_cost` | one line; keys exactly session, rev, ms, current_ms, build_ms, files_ms, photos; session, rev equal; numbers ≥ 0; `photos=8` |
| C10(a) | `cr15_c10a_the_capture_builds_no_view` | capture's `view=-`; no `phone.view` |
| C11(a) | `cr15_shutter_first.test.tsx` `cr15_c11a_…` | one `/capture` posted while the move is held; `shot = {container_id: A}`; order move, capture |
| C11(b) | `cr15_c11b_…` | `shot = {container_id: C}`; no `/current` ever; C incoming, A not; current A (next not taken after C) |
| C11(c) | `cr15_c11c_…` | `shot = {container_id: null}` |
| C12(a) | `cr15_c12a_…` | no `GET /session` after the answer nor after `exposed`; stays shown at a rev-11 view; leaves at the rev-12 view |
| C12(b) | `cr15_c12b_…` | no "That shot already has a photo"; C still incoming |
| C13(a) | `cr15_c13a_…` | `tapped_at = 5 250`, `wait_ms = 0` (see Deviations) |
| C13(b) | `cr15_c13b_…` | `tapped_at = null`; `wait_ms` number ≥ 0 |
| C14(a) | suite `cr13_prediction_cases::cr13_c4a_…` (case 28 added, 28 cases) | recorded list equals the committed file |
| C14(b) | `cr13_predict.test.ts` `cr15_c14b_capture_capture_named_shot` | owned fields + `incoming` equal the Mac's |

Every test in the new files maps to a row. No core-mechanism unit tests (the plan lists none).

## Assumptions
1. **C1(b) instrument:** the setup takes the list through one loop; the inline test reads `lib.rs` up to its own module.
2. **Peek:** the quick picture shows without EXIF orientation (it is the live frame) and without the sweep.
3. **SF3 record:** `CurrentShots::capture_named` holds a named-shot mutex around the camera command and stores
   `(capture id → session, shot)` before releasing it; `bind_exposure` takes that mutex first (`take_named`, before its
   transaction), so the record exists before the exposure can be bound. Used once, forgotten at use, at `clear` (session
   switch), after 60 s; at most 32. A record of another session than the exposure's is not used (CS5 applies).
4. **SF4 memory:** keyed to the newest focus request id: a result of an older request never sets a success (it forgets
   it), so "no focus request since" holds when results arrive out of order.
5. **SF1:** `ensure_fed` (the socket bridge registration, which reads the store) runs after the camera command.
6. **SF5:** `capture.tap` is written only when the camera command was sent (a refused capture has no capture id; a
   repeat writes none). "Handler start" = the App's clock read right after the handles resolve.
7. **`hold_turn`:** blocking (`blocking_lock_owned`), returns `TurnGuard`; call it outside the async runtime.
8. **SA4 numbers:** one decimal (a view is sub-millisecond on this Mac). `build_ms` = the whole view transaction
   (including waiting for the store's lock and the current shot's part); `current_ms` = resolving the current shot inside
   it; `files_ms` = the assembly after the transaction (the file look-ups).
9. **SA3 (b):** a quick picture's 24 h is never earlier than (c)'s 2 s, so it is not computed.
10. **No active session:** the view (`null`) is built and logged (`session=-`) but not kept.
11. **Cost fix:** all four candidates removed (batched rows, one settle, files after the lock) plus two indexes added by
    `ensure_view_indexes` (no numbered migration; §3 Data rule).
12. **A failed view build** keeps nothing and the answer has no `session` (`view=-`).
13. **Cache replacement:** an entry of a newer revision of the same session is not replaced by an older one.
14. **Phone `capture-add`:** drops the pending `current` actions of the same session whose `sent` is false (never sent, or
    no HTTP answer); a choice in flight is kept (its refusal is then the quiet `shot_filled`).
15. **Phone resend:** a capture without an HTTP answer waits beside the queue and goes again with its id 1 s later while
    the socket is open, or at the next socket open (PL5 (c) for the lane).
16. **PL5 (b) v9 test:** `shot_filled` + a `current` action + a pending capture naming that container (including Free).
17. **`predict` for a named shot that has a photo:** no waiting tile (the Mac's `incoming` needs an empty shot); the shot
    still counts as taken.
18. **Case 28:** U1's C has a photo, so the case empties C first (a retake) and keeps current B; then names C.
19. **Actor:** this session ran on Claude (Opus) per the plan's "Implementer: Claude"; the prompt template's `codex` was
    not used for the tracker's actor.

## Deviations
- **C8(c)** changes the shot through the Mac's service (App events), not `POST /current`: a phone action caches its own
  answer's view at the new revision, so the following read is `cached` by design (C8(b)).
- **C8(d)** builds 0.5 s before the exposure's window ends and moves 501 ms, so the test cannot pass on (c)'s 2 s bound
  alone (the row's "+ FIFO_WINDOW_MS + 1" is far beyond 2 s).
- **C7(a)** the fixture's App clock is past 50 000: `tapped_at = now − 300` gives the row's `tap_to_mac_ms=300`.
- **C13(a)** asserts `wait_ms = 0`: SF6 sends the request in the same instant as the press, so a 12 ms wait cannot occur;
  `tapped_at = 5 250` as the row says.
- **Earlier tests changed beyond the plan's list** (each only for a declared change): `cr12_sync::cr12_c4d` (SA3 (c): the
  read after a template edit advances `VIEW_CACHE_MS + 1`), `cr13_requests::cr13_c3a` (its tail check stops before the new
  ` view=` key), `cr14_quick_picture.test.tsx` `cr14_c11a` and `lv7_loading_cue.test.tsx` `lv7_c3a` (the capture body,
  SF6). Listed ones: `cr12_c3c` (no `session`), `lv3_c14a` (body).
- **Files outside the unit lists** (§3 Perimeter rule (a)): `crates/integrations/src/camera/runtime.rs`
  (`CameraRuntime::now_ms`, the adapter's clock), `crates/integrations/src/phone/mod.rs` (`view_cache` module),
  `crates/core/src/ports/store.rs` + `crates/infra/src/sqlite/{store.rs, ensure.rs}` (the cost fix's batch reads and
  indexes, declared by U3 as "whichever store file"), `apps/desktop/src/phone/socket.ts` (`clockOffset()`).
- `apps/desktop/src-tauri/src/lib.rs` got its `cargo fmt` reflow in the U2 commit.
- `camera_ledger.rs` was not changed (the capture id already reaches the binding through `NewExposure.capture_id`).

## Files changed
U1: `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/components/photo/PhotoPeek.tsx`,
`apps/desktop/src/features/search/SearchWindow.tsx`, `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx`
(new), `docs/guide/04_change_impact.md`.
U2: `crates/core/src/domain/camera.rs`, `crates/core/src/services/current_shot.rs`,
`crates/integrations/src/camera/direct/adapter.rs`, `crates/integrations/src/camera/runtime.rs`,
`crates/integrations/src/phone/{requests.rs, routes.rs, server.rs, wire.rs}`, `crates/testkit/tests/suite/{main.rs,
cr12_sync.rs, cr15_shutter_first.rs (new)}`, `apps/desktop/src-tauri/src/lib.rs` (fmt), `docs/guide/{02_architecture.md,
04_change_impact.md, 05_working.md}`.
U3: `crates/core/src/ports/store.rs`, `crates/core/src/services/{current_shot.rs, phone_view.rs}`,
`crates/infra/src/sqlite/{ensure.rs, store.rs}`, `crates/integrations/src/phone/{mod.rs, routes.rs, server.rs,
view_cache.rs (new)}`, `crates/testkit/tests/suite/{cr12_sync.rs, cr13_requests.rs, cr15_shutter_first.rs}`,
`docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.
U4: `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, predict.ts, socket.ts, state.ts, sync.ts}`,
`apps/desktop/src/phone/__tests__/{cr15_shutter_first.test.tsx (new), cr13_predict.test.ts, cr14_quick_picture.test.tsx,
lv3_main.test.tsx, lv7_loading_cue.test.tsx, fixtures/prediction_cases.json}`,
`crates/testkit/tests/suite/cr13_prediction_cases.rs`, `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.
Close: `docs/implementation/plans/CR15_shutter_first.md` (Tracker line, Review log), this handoff.
Not touched: `docs/implementation/STATUS_corrections.md` (modified in the worktree before this session; left as found).
Scratch (created and deleted, never committed): `crates/testkit/tests/suite/cr15_scratch_measure.rs` and its `mod` line.
No mutation probes (flow §4).

## Checkpoint SHA
- U1 `27de1881` · U2 `d51a152a` · U3 `48717682` · U4 `8ffb269c` · close: the `CHECKPOINT (not approved): CR15 close`
  commit that carries this handoff (its SHA is in `git log`; the tree of the code is `8ffb269c`'s).

## Stamp
Tree `8ffb269c` (clean except the pre-existing `STATUS_corrections.md`), run once, one command after the other:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | exit 0; suite 1869 passed (346 s), every crate green; 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `tools/sidecar/build.sh --stub --test` | exit 0, 2/2 CTest |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 205 files, 1520 tests passed |
Pre-existing failures: none.

## Manual try-out
Build the app from this branch for the work Mac (camera helper with `--sdk`); a real session, phone on Wi-Fi.
1. **The Mac shows the quick picture.** Shoot from the phone: the Mac's container (and the large view when you open the
   photo) shows the picture at once under the sweep until Capture One's picture replaces it. Hover a photo number chip
   in the form, or pin a photo in the search window, while it still shows its quick picture: the same picture.
2. **Shutter right after a shot change.** On the phone tap a shot (or Next) and press the shutter at once: the camera
   fires at once and the photo lands in the shot you chose.
3. **Tap to focus, then shoot.** Tap to focus; when the point turns green press the shutter: no second focus sound or
   delay. Wait more than 10 s and shoot: it focuses as before. The Mac's own shutter button behaves the same.
4. **Several actions in a row.** Move a photo, choose a shot and press the shutter quickly: the photo is taken at once;
   the rest settles in the background.
5. Bring back that day's log (`~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`):
   `capture.tap … tap_to_mac_ms=` (phone → Mac), `capture.request … af=` (whether the camera focused), `phone.view … ms=
   build_ms=` (what each session read cost; a large `ms` with small parts means waiting elsewhere), `phone.request …
   view=cached` (reads answered without rebuilding).
