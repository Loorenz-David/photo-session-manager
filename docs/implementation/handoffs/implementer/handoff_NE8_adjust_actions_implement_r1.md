---
plan: NE8_adjust_actions
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# NE8 adjust actions — implement r1

**Who ran this.** The runner began this session on Codex (gpt-6-sol, 23:15). Codex ran out of usage at 23:29 and the
runner continued on Claude Opus. Codex left an uncommitted partial tree. Opus reviewed all of it: it kept the
gesture-coalescing idea and the cache's basic shape, and reworked the rest (see Deviations). Nothing from Codex was
committed unreviewed.

## What was built
- **The editor's view of a photo** (`develop_get`, and every action's answer) now also says:
  - which look the photo uses and where that look came from: its template shot (with the shot's name), Settings'
    main look, Settings' condition look, or picked by the person;
  - whether the person changed this photo (`by_hand`) and its pin state;
  - for Global, Subject and Background, each control's value and whether the photo itself holds it.
- **`develop_controls`** lists every control's unit, range and default, so no screen hard-codes a slider range.
- **The person's actions**, each one call into `DevelopService`, run off the async runtime, none waiting for a render:
  - **Adjust** (`develop_adjust`): a value, or `null` to give the control back to the look. Out of range is refused
    with `control_out_of_range` and nothing is stored.
  - **Back to look** and **the look picker**, on one or several photos, one undo step each time.
  - **Copy to selected**: the source's own values and look onto each target, one undo step for all targets. The
    source is never changed. Clean-up marks are not copied.
  - **Save as look**: a new look from the photo's look plus its own values. The photo then uses it with no own
    values, and its recipe hash is unchanged.
  - **Session layer** (`develop_session_layer_set`): the day's trims; following and look-pinned photos re-resolve,
    pinned ones do not, and no session becomes dirty.
- **A slider drag is one undo step.** Writes with the same `gesture_id` on the same photo and layer join one step,
  whose "before" is the state before the first write. A different or missing id starts a new step.
- **Interactive renders never cross the bridge as bytes.**
  - `develop_interactive` works out the recipe the adjust *would* store (nothing is saved), queues it on the lane at
    purpose `interactive`, and answers at once with `{url, render12}`.
  - When the render finishes and is still the newest request for that photo, its JPEG goes into an in-memory cache
    (newest 8 per window) and `develop_rendered {photo_id, render12, url}` is emitted. A superseded request is dropped
    and a stale result discarded, by the lane's existing latest-wins rule.
  - The `psm-img` scheme serves `psm-img://photo/<id>/<render12>` from the requesting window's cache (`image/jpeg`,
    `Cache-Control: immutable`) and answers 404 for anything else.
- **Events:** `DevelopRendered` → `develop_rendered`, and `LooksChanged` → `looks_changed` (sent by Save as look).
- **Window side:**
  - `services/develop.ts` wrappers; the read guard (one READ, seven ACTION, two EVENT); `qk.developControls()` and
    `reads.developControls`;
  - a row in the bridge's table (`develop_rendered` is never a query);
  - regenerated `bindings.ts`.
- **Guide:** `02_architecture.md` §Native development (NE8 paragraph); `03_rules_and_principles.md` ("pixels never
  cross the bridge", "an image address contains its render key", next to the existing "no command awaits a render").

## Tests → criterion rows
Commands are thin. Each one is `on_service(|s| s.<method>(…))` followed by DTO mapping. The plan tags only C1 with
`ne_tests.rs` and names `develop_controls` as a Tauri command, so:
- **Through Tauri's IPC** (`ne_tests.rs`): C1, C8(b), and every C5 row (the command, the lane, events and the scheme
  handler).
- **In the suite** (`native::ne8_actions`): C2, C3, C4, C6 and C7, calling the exact service method their command
  calls and reading the answer, the stored rows and `History`.

| Row | Test | Assertion shape vs. the row |
|---|---|---|
| NE8·C1(a) | `ne_tests::ne8::ne8_c1a_adjust_returns_the_held_value_and_one_develop_changed` | IPC `develop_adjust` exposure 10 on a following photo → `by_hand=true`, `pin_state="look_pinned"`, `controls.global.exposure == {value:10, held_by_photo:true}`, exactly 1 `DevelopChanged` emitted. Exact. |
| NE8·C1(b) | `…ne8_c1b_out_of_range_exposure_is_refused_and_changes_nothing` | error `code == "control_out_of_range"`; `develop_get` after == before (whole view). Exact. |
| NE8·C1(c) | `…ne8_c1c_adjust_returns_while_the_engine_is_held` | engine held; the command answers within 10 s with exposure 10 while 0 renders have finished; then release. Exact. |
| NE8·C2(a) | `native::ne8_actions::ne8_c2a_back_to_look_drops_the_photos_own_values_in_one_step` | look_pinned photo with 2 overrides → view: no control `held_by_photo` in any layer, `by_hand=false`, `following`; undo list +1, top label "Back to look". Exact. |
| NE8·C2(b) | `…ne8_c2b_a_picked_look_replaces_the_template_shots_look` | arrival stamped with look A from its template shot (origin `TemplateShot`, checked as a precondition) → `set_look_many([p], B)`: look B, origin `Picked`; row `look_pinned`, `by_hand=true`, `look_rev=Some(1)` (MC-ND9 §2 from `following`). Exact. |
| NE8·C3(a) | `…ne8_c3a_copy_to_two_photos_is_one_step_and_one_undo_restores_both` | photo 1 (look A, exposure 10, Subject contrast 5) → targets 2 and 3 hold exactly those overrides, `look_id=A`, `by_hand=true`; photo 1's state unchanged; undo list +1 ("Copy adjustments"); one undo → both targets' full `DevelopState` equal to before. Exact. |
| NE8·C3(b) | `…ne8_c3b_copy_onto_a_pinned_photo_keeps_it_pinned_on_its_pins_and_dirties_its_session` | pinned native target (other session) → stays `Pinned`, holds exposure 10, pins equal to before, `resolved_hash` changed; that session's `change_seq` +1. Exact. |
| NE8·C4(a) | `…ne8_c4a_save_as_look_moves_the_photos_values_into_a_new_look` | new look "Oak", rev 1, layers exactly `{global: {contrast:20, exposure:10}}`; photo `look_id=Oak`, overrides empty, `resolved_hash` equal to before. Exact. |
| NE8·C5(a) | `ne_tests::ne8::ne8_c5a_interactive_answers_its_key_then_one_develop_rendered_nothing_saved` | answer has a 12-char `render12` and `url = psm-img://photo/<id>/<render12>`; no `DevelopRendered` before the lane runs; after: exactly `[(id, render12, url)]`; stored `photo_develop` row equal to before. Exact. |
| NE8·C5(b) | `…ne8_c5b_three_requests_while_the_engine_is_held_announce_only_the_last` | request 1 in flight on a held engine (a pump thread), requests 2 and 3 made; release → the `DevelopRendered` list is exactly `[(id, key3, url3)]`. Exact. |
| NE8·C5(c) | `…ne8_c5c_the_scheme_answers_the_jpeg_for_its_key_and_404_for_another` | `psm_img_response` (the registered handler) for C5(a)'s URL → 200, `Content-Type: image/jpeg`, `Cache-Control: immutable`, and the body decodes to `RawInfo::preview_size()` (a 2600 × 100 scene → 2560 × 98); another 12-hex key → 404. Exact. |
| NE8·C5(d) | `…ne8_c5d_the_same_changes_later_have_the_same_key_and_address` | exposure 40, then 15, then 40 again → the third answer equals the first (`render12` and URL). Exact. |
| NE8·C6(a) | `native::ne8_actions::ne8_c6a_five_writes_of_one_gesture_are_one_step` | 5 adjusts with `drag-1` → undo list +1; one undo → full state equals the state before the first write. Exact. |
| NE8·C6(b) | `…ne8_c6b_two_gestures_are_two_steps_and_undo_takes_back_the_second` | `drag-1` then `drag-2` → one undo → state equals the state after the first write. Exact. |
| NE8·C7(a) | `…ne8_c7a_a_session_trim_reaches_following_and_look_pinned_not_pinned_and_dirties_nothing` | session revision 1 holding exactly the trim; following and look_pinned get a new hash and `session_rev = 1`; the pinned row's state equals before; `change_seq` unchanged. Exact. |
| NE8·C8(a) | `cr30_read_guard.test.ts` (unchanged) | passes with the new exports classified. |
| NE8·C8(b) | `ne_tests::ne8::ne8_c8b_develop_controls_lists_every_registered_control` | the list's length equals `CONTROLS`; for each, `{id, unit, min, max, default}` equals the registry. The expected default comes from `merge` over empty layers, independent of the command's mapping. Exact. |

**Core mechanism unit tests** (`ImageCache`, plan §Core mechanisms), in `crates/integrations/src/develop/interactive.rs`:
- `image_cache_put_then_get_answers_the_same_bytes`;
- `image_cache_keeps_the_newest_eight_per_window`;
- `image_cache_put_again_makes_the_image_newest`.

**Reverse direction:** every test in `ne8_actions.rs` and in `ne_tests::ne8` is in the table; no orphan tests. No
red baseline was recorded before the first production edit: Codex had already edited production code when this
session started.

## Assumptions
1. **The `changes` wire shape** (delegated): control id → value in the control's unit, or `null` = the layer no longer
   holds it. Consequence: temperature and tint cannot be set to an explicit "as shot" (`null`) over a look's value;
   Back to look does that.
2. **Where the look came from is worked out when read** (Task 1). The plan adds no storage, so there is no stored
   origin column. The rules, in order:
   - the template shot whose slot the photo sits in names this look → `template_shot` (with the shot's name);
   - a Condition photo with Settings' condition look → `settings_condition`;
   - Settings' main look → `settings_main`;
   - otherwise → `picked`.

   Edge case: if a template shot's look is later changed, an earlier photo stamped with the old look reads as `picked`.
3. **One undo step for a selection:** Copy to selected, and Back to look or the picker on several photos. The step is
   recorded in the source's session, or the first photo's. Copy gives each target the source's look at its *current*
   revision (the picker's rule, NE6 projection L11). Copy does not carry clean-up marks (delegated; 10L "used only on
   that photo").
4. **Save as look:**
   - the new look holds the look revision's held values with the photo's own values on top, not every control
     expanded; the resolved recipe is the same either way;
   - it keeps the look's matched transform;
   - the photo gets the picker's table cell;
   - undo restores the photo; the new look stays (creating a look is not an undo step).

   The hash stays unchanged unless the session layer also holds a control the photo held, because the session layer
   sits between a look and the photo.
5. **`develop_session_layer_set` changes** are per layer (`{global, subject, background}`, each shaped as in 1). They
   are applied on top of the session's newest revision and saved as a new revision. The command answers the views of
   the session's photos.
6. **`develop_set_look` accepts `null`** (no look), as NE6's `set_look` does.
7. **The interactive recipe** is the one `develop_adjust` would store: MC-ND9 §2's "person writes" cell, so a pinned
   photo's pins are used. It is computed in a read-only transaction, so an interactive key equals the saved key for
   the same values.
8. **"Per window"** = the calling webview's label. `develop_interactive` is generic over the Tauri runtime and takes
   `tauri::Webview<R>` (registered as `develop_interactive::<tauri::Wry>`), so JavaScript passes no window argument.
   Another window gets 404 for that image.
9. **Cache size and JPEG quality** (delegated): 8 images per window; quality 85 (the native preview files use 90).

## Deviations
- **`tauri.conf.json` is unchanged** (the plan says "CSP `img-src` gains `psm-img:`").
  - The app has no content security policy (`"csp": null`), so a `psm-img:` image is already allowed.
  - Adding a policy just to list it would newly restrict every other image, socket and inline style in the app.
  - Codex had added such a policy; it was reverted.
  - If the app gets a CSP later, its `img-src` must include `psm-img:`. The guide says so.
- **`image = "0.25"`:**
  - added to `crates/integrations/Cargo.toml`, to encode the interactive JPEG (the existing encoder in
    `infra/media_store.rs` is private and outside the perimeter);
  - added as a dev-dependency of `apps/desktop/src-tauri/Cargo.toml`, so C5(c) can decode;
  - `Cargo.lock` gains the two dependency edges (no new package).
- **`apps/desktop/src/lib/query/keys.ts` and `reads.ts`**: the `developControls` key and read. Master plan §4.8 names
  `qk.developControls()`; registry files are append-only.
- **`apps/desktop/src/features/workspace/__tests__/ne5_source_tag.test.tsx`**: its `DevelopView` fixture gains the
  three now-required fields (`by_hand`, `pin_state`, `controls`). This is a compile-required fixture change; nothing
  asserted changed.
- **`ne_tests.rs` NE5 row C1(a):** the original exact comparison of the whole view would now include the full control
  map. Codex replaced it with equality on each of the six NE5 fields, which is the same strength for that row; kept.
- **`StepKind::Develop`'s new field** is `gesture: Option<(String, LayerName)>`, and **`StepKind::DevelopBatch`** is
  new (in `history.rs`, which the plan lists).

## Files changed
- Production:
  - `crates/core/src/domain/develop.rs`, `crates/core/src/events.rs`, `crates/core/src/services/develop.rs`,
    `crates/core/src/services/history.rs`;
  - `crates/integrations/src/develop/mod.rs`, `crates/integrations/src/develop/interactive.rs` (new),
    `crates/integrations/Cargo.toml`;
  - `apps/desktop/src-tauri/src/commands/develop.rs`, `apps/desktop/src-tauri/src/lib.rs`,
    `apps/desktop/src-tauri/Cargo.toml`;
  - `apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/services/develop.ts`;
  - `apps/desktop/src/lib/query/{readGuard.ts, bridge.ts, keys.ts, reads.ts}`;
  - `Cargo.lock`.
- Tests:
  - `apps/desktop/src-tauri/src/ne_tests.rs`;
  - `crates/testkit/tests/suite/native/mod.rs`, `crates/testkit/tests/suite/native/ne8_actions.rs` (new);
  - `apps/desktop/src/features/workspace/__tests__/ne5_source_tag.test.tsx`.
- Docs: `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`,
  `docs/implementation/plans/NE8_adjust_actions.md` (Tracker line and Review log).
- This handoff (committed by the runner).
- **Mutation-probe files:** none (flow §4: no mutation regime). No architecture graph in this repository.

## Checkpoint SHA
`5ef0c9bd` — `CHECKPOINT (not approved): implement NE8 adjust actions — Look section commands, interactive renders over
psm-img, one undo step per gesture` (the plan is not made of units: one checkpoint).

## Stamp
Tree `5ef0c9bd`. The closing gate of master plan §7.3 ran once, one command at a time, in the foreground. One
substitution: `cargo test --workspace` was run as two consecutive commands, because one foreground command is capped
at 10 minutes and the whole suite takes about 11. Coverage is identical.

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace --no-run` | built (25 s) |
| `cargo test -p psm-testkit --no-fail-fast` | suite: 2 942 passed, 7 failed (5 min 51 s). All 7 are outside develop:<br>• `ucn_settings_log::ucn_c4{a,b,c}`: "Bad file descriptor", the known §7.7 environment failure;<br>• `p60_take_back_and_self_healing::{c3a, c4b}` and `p63_final_check_fixes::{c1a, c3a}`: 20 s settle waits under full parallel load. |
| re-run `cargo test -p psm-testkit --test suite -- p60_take_back_and_self_healing:: p63_final_check_fixes::` | 12 passed, 0 failed |
| re-run `cargo test -p psm-testkit --test suite -- ucn_settings_log::` | 3 passed, 0 failed |
| `cargo test --workspace --exclude psm-testkit --no-fail-fast` | 2 166 passed, 0 failed (5 min 58 s) |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: 2 `manual_chunks_exact` errors in `interactive.rs` (mine), fixed with `as_chunks::<4>()`; re-run clean. Then re-ran the touched tests: `cargo test -p psm-desktop ne8` (8 passed) and `cargo test -p psm-integrations --lib develop::interactive` (3 passed) |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 353 files passed, 1 failed: `p66_approve_on_arrival_ui.test.tsx` C3(a). Its fixture puts a session "today" 3 minutes ago, so it fails between 00:00 and 00:03; the gate ran at 00:02. Re-run at 00:03:48: 6/6 passed. Pre-existing and unrelated; total 354 files, 2 465 tests green. |

Failure-ID delta against master plan §7.7's baseline (3 `ucn` failures, which pass in a terminal): no new failing ID
after re-runs. The 4 p60/p63 IDs and the p66 UI ID are load- and clock-sensitive, and pass on re-run.

## Manual try-out
Nothing new on screen in this phase; the Look section comes with NE9. About 2 minutes:
1. In a terminal at the repository root: `cargo test -p psm-testkit --test suite -- native::ne8_actions::`. Every line
   reads `ok` (8 tests).
2. `cargo test -p psm-desktop ne8`: every line `ok` (8 tests), covering the adjust command, the interactive render and
   its `psm-img://` address, and the control list.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
