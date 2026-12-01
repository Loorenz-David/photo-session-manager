---
plan: CR13_instant_actions
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: codex (implementer Claude Opus 5.5, PSM_IMPLEMENTER=claude)
---
# CR13 — Instant actions: implement r1

Gate: the intention reads **RATIFIED**; `CR12_fewer_trips_and_fixes` is APPROVED (its Tracker line); CR13 was
NOT_STARTED. Three units, worked in order, each checkpointed after its unit test commands.

## What was built
- **Every phone action shows its result at the tap (U3, U2).**
  - Choose a shot, Next, Retake (from the photo drawer or by swiping left), a drop, a swipe to Main or Condition, a delete,
    and Reframe Done or Reset all show at once. The phone works out the result with the Mac's own rules.
  - The current shot moves on where the Mac would move it. Next skips a shot whose photo is on its way (before, Next could
    aim at a shot the Mac then refused).
  - The success toasts show at the action ("Shot 01 reopened", "Image deleted", "Framing saved"…). The reframe editor
    closes at Done.
  - Every part of the phone shows the same thing: the dock, the Preview and its strip, the Next button, the Item drawer,
    the template picture and the viewport.
- **Actions go to the Mac in the background (U3, U1).**
  - They go in order, one at a time. Each carries its own id (`X-PSM-Request`).
  - The Mac does an id once while it remembers it: 64 ids per phone, for 10 minutes. A resend after a Wi-Fi hiccup gets
    the first answer back and does nothing again. The log line says `request=<id> repeat=true|false`.
  - `hello` now names the Mac's start (`boot`). If the Mac was relaunched, the phone does not resend.
  - An action stays shown over whatever the Mac sends until the Mac's view includes it.
- **A refusal goes back quietly (U3).**
  - Only that action goes back, together with whatever was made on top of it that is now impossible. Nothing else moves.
  - A short notice says why ("That shot already has a photo", "That move is not possible", "That shot changed on the
    Mac", …; §6 v8's table).
  - An action the Mac never answers goes back after 8 s, with no notice.
  - An action that could not be sent is sent again with the same id: when the phone's connection comes back, or 1 s later
    if the connection is up.
- **The rules stay equal on both sides (U2).**
  - `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` holds 25 phone actions. For each one it has the Mac's
    view before, and the Mac's real answer after. The suite records them through the phone server's routes; only the suite
    writes the file.
  - Vitest checks the phone's `predict` against every case. All 25 matched.

## Tests → criterion rows
| Row | Test | Assertion shape |
|---|---|---|
| CR13·C1(a) | suite `cr13_requests::cr13_c1a_a_resent_retake_is_done_once` | both 200 ok; P Deleted; the second answer's A empty; exactly one "Retake shot 1" step (undo once → P back, the next undo is not a retake) — as the row |
| CR13·C1(b) | `cr13_c1b_a_repeated_refusal_answers_the_first_outcome` | third answer 409 `shot_filled`; current Free (not A) — as the row (a Free step added, see Assumptions) |
| CR13·C1(c) | `cr13_c1c_another_pairing_has_its_own_ids` | 200, `session.current` = B — as the row |
| CR13·C1(d) | `cr13_c1d_an_id_is_forgotten_after_ten_minutes` | +600 001 ms → 409 `not_in_template` — as the row |
| CR13·C1(e) | `cr13_c1e_only_the_last_64_ids_are_kept` | 64 more ids → 409 `not_in_template` — as the row |
| CR13·C1(f) | `cr13_c1f_a_bad_id_is_refused_and_nothing_is_done` | 400 `invalid_value`; current unchanged (Free) — as the row |
| CR13·C2(a) | `cr13_c2a_hello_names_the_servers_start` | 16 lowercase hex, same twice, another server's differs — as the row |
| CR13·C3(a) | `cr13_c3a_the_log_names_the_request_and_the_repeat` | three `/current` lines end `request=r3 repeat=false`, `request=r3 repeat=true`, `request=- repeat=false` — as the row |
| CR13·C4(a) | suite `cr13_prediction_cases::cr13_c4a_the_case_file_is_what_the_mac_answers` | the 25 recorded cases equal the committed file — as the row |
| CR13·C5(a) | Vitest `cr13_predict` `cr13_c5a_choose_*` (6) | owned fields equal, or the same refusal code — as the row |
| CR13·C5(b) | `cr13_c5b_retake_*` (2) | as (a) |
| CR13·C5(c) | `cr13_c5c_move_*` (7) | as (a) |
| CR13·C5(d) | `cr13_c5d_classify_*` (4) | as (a) |
| CR13·C5(e) | `cr13_c5e_delete_*` (2) | as (a) |
| CR13·C5(f) | `cr13_c5f_reframe_*` (3) | as (a) and each image's composition values equal — as the row |
| CR13·C5(g) | `cr13_c5g_another_sessions_action_is_refused_session_changed` | `{refused: 'session_changed'}` — as the row |
| CR13·C6(a) | `cr13_c6a_next_skips_a_shot_on_its_way` | `{enabled: true, label: 'Next shot', container_id: S3}` — as the row |
| CR13·C6(b) | `cr13_c6b_free_shot_after_the_last_untaken` | `{enabled: true, label: 'Free shot', container_id: null}` — as the row |
| CR13·C7(a) | Vitest `cr13_instant` `cr13_c7a_…` | held: dock current `s13`, Next "Free shot", drawer "Current shot" `03/03 · 1:1` — as the row |
| CR13·C7(b) | `cr13_c7b_…` | held: template `<img>` = C's example URL; viewport ratio 0.8 (C's) — as the row |
| CR13·C7(c) | `cr13_c7c_…` | held: strip has 201 last among Condition, its shot `s12` empty and current; Images "1 main · 2 condition" — as the row |
| CR13·C8(a) | `cr13_c8a_…` | C current at once; one POST `/current` `{session_id, container_id: C}` with an `X-PSM-Request` id; after `{ok, rev, session}` no `GET /session` — as the row |
| CR13·C8(b) | `cr13_c8b_…` | C current at once; one POST `/current {C}` — as the row |
| CR13·C9(a) | `cr13_c9a_…` | held: Preview closed; A `s11` empty and current; toast "Shot 01 reopened" — as the row |
| CR13·C9(b) | `cr13_c9b_…` | held: the Preview shows 202; A empty in the strip and current — as the row |
| CR13·C10(a) | `cr13_c10a_…` | held: A shows 202; current `s13` (next untaken after A); main count unchanged — as the row |
| CR13·C10(b) | `cr13_c10b_…` | held: 202 gone; "1 main · 1 condition" — as the row |
| CR13·C11(a) | `cr13_c11a_…` | at Done: editor closed; the Preview's composed frame = the sent values' layout (and not the old one); one POST `…/composition` — as the row |
| CR13·C11(b) | `cr13_c11b_…` | at Done: the Preview draws `resetValues(frame, '1:1')`; one POST `…/composition/reset` — as the row |
| CR13·C12(a) | `cr13_c12a_…` | after 409 `shot_filled`: current A; 203 stays at the extras' end; then the classify is sent; toast "That shot already has a photo" — as the row |
| CR13·C12(b) | `cr13_c12b_…` | after 409 `invalid_value`: 201 back in B; the stacked action left unsent (no POST `/current {B}`); toast "That move is not possible" — the stacked action is a tap, not a drag (see Assumptions) |
| CR13·C12(c) | `cr13_c12c_…` | each §6 v8 code shows its notice; 500 without a body → "That did not work. Try again." — as the row |
| CR13·C13(a) | `cr13_c13a_…` | answer rev 10 (C), then a read rev 9 (A): current stays `s13` — as the row |
| CR13·C13(b) | `cr13_c13b_…` | read rev 9 (A) while held: C stays; answer rev 10: C; the next view rev 11 shows A (nothing pending) — as the row (the read starts before the tap, see Assumptions) |
| CR13·C14(a) | `cr13_c14a_…` | rejected; C stays; after close + open the same POST is sent again with the same `X-PSM-Request` — as the row |
| CR13·C14(b) | `cr13_c14b_…` | +8 000 ms: current `s11` (the Mac's); one `GET /session`; no toast — as the row |
| CR13·C14(c) | `cr13_c14c_…` | another `boot` at open: no second POST; current `s11` — as the row |

Every test in the new files maps to a row above. The changed earlier tests are listed under Deviations.

## Assumptions
1. **Order of a phone's actions on the Mac (RQ3).** Each phone waits its turn by the token its requests carry: one
   token per pairing, known before the database is read, so the turn is in arrival order (a fair
   `tokio::sync::Mutex`). The memory is kept per verified pairing.
   - Every action POST takes the turn, with or without an id.
   - An outcome is remembered for any answer after the pairing is verified, refusals and 500s included.
   - A bad header is not remembered; its log line says `request=-`.
2. **Every `phone.request` line** carries `request= repeat=`. Routes without an id write `request=- repeat=false`.
3. **C1(b) and C1(f) test setup.** Each test moves the current shot to Free first.
   - C1(b): Retake made A current.
   - C1(f): the fixture's current shot is already B.
   - Without that step, "nothing was done" could not be told apart from "it was done".
4. **Case file fixtures (C4).**
   - The reframe cases use `TestApp::with_fake_document()`, as the lv10 fixture does.
   - Case 3 moves the clock 310 s forward before the shutter. Within 300 s the shutter is sorted among the fixture's
     files and takes one of their places. Within 15 s it would count as a late report (CR6 LR).
5. **Prediction details that copy what the routes do (PL2).**
   - Classifying a photo that is not in the view → `not_found`.
   - Retake in a session without a template → `no_template`.
   - A move target the phone never sends predicts no change.
   - After a save, the composition revision goes up by one. That field is not compared.
6. **The capture toast (PL1).** It reads the shown view. The photos it has seen in a session only grow, so a photo that
   a refusal puts back is not taken for a new capture.
7. **An action the prediction refuses at the tap** is not queued; its notice shows at once. The check again just before
   sending stays. A refusal found by that check causes no extra read.
8. **No HTTP answer (PL5 (c)).** Any rejected request counts: one that is not an `ApiError` and not `Unpaired`.
   - It is sent again 1 s later, if the socket is open at that moment.
   - Otherwise it is sent at the next socket open, once `hello` names the same `boot`.
   - On another `boot`, the read the socket open makes anyway is the "one read".
9. **The plan's "B" in C7–C14** is the chair fixture's C, the last empty shot in shooting order.
   - C9 uses the chair session with a photo in A.
   - C10(a) uses `sortSession`'s A: empty and current.
   - C7(b) gives C a 0.8 ratio so the viewport change can be seen.
10. **C13(b).** A `session` message that arrives while an action is in flight starts no read (SY3 (2)). So the test
    starts the read (message rev 9) just before the tap. The outcome is the row's.
11. **C12(b).** While anything is pending, nothing can be lifted (PL1's rule). So the action stacked on the swipe cannot be
    a drag. The test stacks taps instead: Free, then the shot the swipe emptied. The refusal makes that last tap
    impossible, so it is never sent.
    - The clause tested is the row's: "what was stacked on it leaves unsent".
    - **For the coordinator:** the row's input as written cannot be made through the UI.

## Deviations
- `crates/testkit/tests/suite/lv2_phone_http.rs` `lv2_c17b`: its exact `hello` object gains `boot`. This is a declared
  addition; nothing else it asserts changed.
- `apps/desktop/src/phone/socket.ts`: one getter, `get open()`, for PL5 (c) "while the socket is open". Nothing else
  changed.
- `apps/desktop/src/phone/__tests__/cr12_sync.test.tsx`: a `SentRequest` literal gains `request: null` (type only).
- **Earlier tests changed beyond the plan's list, each for the clause named:**
  - `lv8_swipe.test.tsx` `lv8_c6a`: "CONDITION 02" → "CONDITION 01" (PL1: the Preview reads the shown view).
  - `lv8_drag_reliability.test.tsx` `lv8_c15e`: "IMAGE 05 · EXTRA" → "IMAGE 04 · EXTRA" (PL1, same reason).
  - `lv9_one_step.test.tsx` `lv9_c8e` and `lv9_c9c`: the second POST is asserted after the first answer (PL4: one at a
    time).
- **The listed changes, made as listed:**
  - `lv10_c14d`: the editor closes at the first Done; one request.
  - `lv10_c15b`: the editor closes at Done; on refusal the Preview shows the framing it had before; the toast is
    unchanged. Its now unused `showsPanned`/`PANNED` were removed.
  - `lv8_c15c`: the toast is now "That move is not possible".
- `helpers.ts` `FakeMac` gained `releaseOne(key)` besides the planned `request` field, `reject(key)` and `hello.boot`.
  C12(a) and C13(b) need one held request answered before another.
- The tracker actor is written as the CR12 handoff wrote it: "codex (implementer Claude Opus 5.5)". This session ran on
  Claude.

## Files changed
- **U1** (`8de3cfee`): `crates/integrations/src/phone/{requests.rs (new), mod.rs, routes.rs, server.rs, wire.rs}`,
  `crates/testkit/tests/suite/{cr13_requests.rs (new), main.rs, lv2_phone_http.rs}`,
  `docs/guide/{02_architecture.md, 05_working.md}`.
- **U2** (`75744e51`): `apps/desktop/src/phone/{predict.ts (new), state.ts}`,
  `apps/desktop/src/phone/__tests__/{cr13_predict.test.ts (new), fixtures/prediction_cases.json (new, written by the suite)}`,
  `crates/testkit/tests/suite/{cr13_prediction_cases.rs (new), main.rs}`,
  `docs/guide/{03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.
- **U3** (`000a1fa4`): `apps/desktop/src/phone/{PhoneApp.tsx, state.ts, api.ts, socket.ts}`,
  `apps/desktop/src/phone/__tests__/{cr13_instant.test.tsx (new), helpers.ts, cr12_sync.test.tsx, lv10_save_and_guides.test.tsx, lv8_drag_reliability.test.tsx, lv8_swipe.test.tsx, lv9_one_step.test.tsx}`,
  `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.
- **Close:** `docs/implementation/plans/CR13_instant_actions.md` (Tracker line, Review log), this handoff.
- **Probe edits:** one, applied and reverted, nothing committed. `apps/desktop/src/phone/predict.ts`'s `shownOf` was
  made to ignore `pending` to check that the C7–C14 tests can fail: 17 of 19 failed. The file is restored (no diff).
- No architecture graph in this repo; no tool-recorded state.

## Checkpoint SHA
U1 `8de3cfee` · U2 `75744e51` · U3 `000a1fa4` · close: the `CHECKPOINT (not approved): CR13 implement r1 close` commit
that carries this file.

## Stamp
Closing gate, run once on tree `000a1fa4`, one command after the other. No failures, so nothing was re-run, and no
failures existed before.

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built (only the chunk-size warning, as before) |
| `cargo test --workspace` | exit 0; suite 1834 passed (308 s); other test targets 246, 133, 20, 160, 290, 379, 30, 1 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `tools/sidecar/build.sh --stub --test` | exit 0; ctest 2/2 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | exit 0; 201 files, 1493 tests |

## Manual try-out
Build the app from this branch for the work Mac (camera helper with `--sdk`). Use a real session, over Wi-Fi.
1. **Change shots fast.** Tap empty shots one after another, and press Next several times quickly.
   - Each change shows at the tap, with no pause and no jump back.
   - Next skips a shot that is still waiting for its photo.
2. **Sort.**
   - Drag photos between shots. Swipe up to Condition. Swipe left to retake or delete. Open the photo drawer and press
     Retake.
   - Each result and its toast show at once.
   - The current shot moves on where the Mac would move it.
3. **Reframe.** Open Reframe on a photo, change the crop and press Done. The editor closes and the new crop shows at once.
4. **A refusal.** On the Mac, fill a shot. Then quickly tap that same shot on the phone, before the phone updates.
   - The phone goes back to the shot that was current and says "That shot already has a photo".
   - Nothing else moves.
5. **Wi-Fi hiccup.** Right after an action, walk the phone out of Wi-Fi range for a few seconds, then come back.
   - On the Mac, the action is done once: one move, one retake.
   - In the log, a resend shows as `phone.request … request=<id> repeat=true`.
6. Note the clock time of anything that looks wrong. Bring back that day's log:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
