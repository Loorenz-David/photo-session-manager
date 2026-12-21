---
plan: NE12_native_source
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# Handoff — NE12 Native as a source, implement r1

(The prompt names actor `codex`; this session ran on Claude Opus 5.5, launched by `run_phase.sh`.)

## What was built
- **Native as a source for new sessions.** With `"development": {"source": "native"}` in `settings.json`, every
  new session is native. Sessions made through either path (a new local item, or a session for an adopted shop item)
  are stamped in the transaction that creates them. Older sessions keep Capture One. Without the key, a session is
  Capture One. Photos take their session's source. Unassigned photos take the setting as it is when they arrive.
  A moved or copied photo keeps its own source.
- **A native photo never waits on Capture One.** On arrival it is developed by the engine at the `arrival_develop`
  priority, even with `shadow_previews` off. Its native preview is the Adjusted preview and thumbnail the app shows.
  Capture One gets no preview render, follow, style, folder sync, collection switch or colour tag for it. Capture One's
  hooks for its RAW are ignored. If a Capture One copy of the same RAW exists in another session, that copy's preview
  never overwrites the native photo's preview or framing.
- **Framing on the native frame.** When a native photo's develop starts, its composition takes the engine's image size
  as its frame (`frame_source = native`). A template shot's presets are applied on that frame, as on arrival today.
  When a photo changes source, MC-ND13 §7 decides what happens:
  - framing carried over: defaults and equal frame size;
  - default framing re-made: a photo nobody framed;
  - **needs review** (`geometry`): a photo someone framed, when Capture One's rotation or keystone was not at its
    defaults or the frame sizes differ.

  The rule applies in both directions. "Equal frame size" is read literally (Card 1) in one function,
  `switch_frames_equal`.
- **Switching.**
  - `session_source_set(session, source)` switches the session's unpinned photos. Pinned ones keep Capture One.
  - `develop_natively(photos)` switches the chosen photos, pinned ones included. It counts as a person's change: the
    retouch counter is raised to the RAW's and then +1, and the session becomes dirty.
  - The switched photos are re-developed at `background`.
  - Switching back to Capture One brings back Capture One's preview path.
- **Capture One absent.** An export of a Capture One session that waits 10 minutes for an absent Capture One fails
  with `capture_one_needed`. The `export_progress` event now carries `reason`. A run that holds a native photo is
  refused before any provider call, with "Native outputs arrive with the next update". Native outputs come in NE13.
- **Health** hides the Capture One entries while the setting is native and no unpinned Capture One photo is left. A
  new Capture One photo brings them back.
- **Supporting changes.**
  - Commands `session_source_set` and `develop_natively`, with generated bindings, TS wrappers (`sessionSourceSet`,
    `developNatively`) and read-guard ACTION entries.
  - A `fail_all` switch on the fake Capture One.
  - Guide `02_architecture.md` (§Native development) and `04_change_impact.md` (two new rows).

## Tests → criterion rows
All tests are in `crates/testkit/tests/suite/native/ne12_source.rs` (`native::ne12_source::`):

| Row | Test | Boundary |
|---|---|---|
| C1(a) | `ne12_c1a_a_new_session_takes_the_setting_through_both_paths` | `SessionService::create` + `ItemsService::create_local`, read back from the store; native, then Capture One, then the key removed from `settings.json` and the app restarted |
| C1(b) | `ne12_c1b_an_arrival_takes_its_sessions_source_not_the_setting` | arrival (watcher + tick) |
| C1(c) | `ne12_c1c_unassigned_arrivals_take_the_setting_at_arrival` | arrival into Unassigned (import, no active session) |
| C1(d) + L14 reverse | `ne12_c1d_a_moved_or_copied_photo_keeps_its_source` | `ReviewService` move/copy; the native copy has its own native preview queued at `arrival_develop`; a Capture One photo copied into a native session stays `capture_one` |
| C2(a) | `ne12_c2a_a_native_arrival_is_developed_without_capture_one` | import arrival + tick, fake `fail_all`, ops recorded after the session is selected, `shadow_previews=false`; read model = develop row paths; lane purpose `arrival_develop`; `capture_one_preview` none |
| C2(b) | `ne12_c2b_capture_ones_hook_for_a_native_raw_is_ignored` | `variant_adjusted` hook through the spool; `raw_state` gens, job count and `change_seq` unchanged |
| C2(c) | `ne12_c2c_a_capture_one_copys_preview_leaves_the_native_photo_alone` | Capture One preview completion; native photo's read model, composition and develop paths identical |
| C3(a) | `ne12_c3a_a_native_arrival_on_a_template_shot_is_framed_on_the_native_frame` | 3000 × 2000 scene on a preset shot; frame, `native`, `ok`, rect = `arrival_framing(...)` |
| C4(a)(1a)(1b)(2)(3)(4) | `ne12_c4a_switching_to_native_carries_or_flags_each_framing_by_the_table` | `set_session_source` + tick; 1500 × 1000 native frame, (1b)/(4) against a 1000 × 1000 Capture One frame |
| C4(b) | `ne12_c4b_switching_leaves_pinned_photos_on_capture_one` | `set_session_source`; unpinned → native + one `background` develop each; pinned: read model, composition, hash, outputs untouched |
| C4(c) + L12 | `ne12_c4c_switching_back_follows_capture_one_and_carries_an_equal_frame` | switch back; Capture One's preview is the Adjusted preview again; user framing on an equal frame carried |
| C5(a) | `ne12_c5a_develop_natively_on_a_pinned_photo_is_a_persons_change` | `develop_natively` on a published, pinned photo, `raw_state.retouch_gen=2` → `retouch_gen=3`, `change_seq+1`, dirty, still pinned on the same pins |
| C6(a) | `ne12_c6a_an_export_without_capture_one_fails_with_capture_one_needed` | export with `fail_all`, clock driven past the wait; Failed event + job error `capture_one_needed`; no `develop_native` job |
| C7(a) | `ne12_c7a_health_shows_capture_one_only_while_a_photo_needs_it` | `health_check()` code `recipes` absent, then present |
| C8(a) | `ne12_c8a_default_arrival_shows_capture_ones_preview_and_develops_in_the_background` and the existing stems | default configuration; the stems `p06_live_previews`, `p09_local_export`, `p29_master_and_output_render`, `p65_*` and the publish stems (`p13`, `p14`, `p15`, `p30`, `p62`, `p64`, `p69`, `h3`, `h4`, `a10`) are unchanged (`git diff` empty) and pass in the gate |

The source-switch table's unit half is in `crates/core/src/mechanisms/composition.rs` `ne12_tests`:
- `mc_nd13_native_fingerprints_compatible_iff_equal`
- `mc_nd13_switch_frames_equal_is_the_literal_reading`
- `mc_nd13_source_switch_rows`

## Assumptions
1. The native fingerprint is an optional `native` member of `Fingerprint`. Its `geometry` JSON column holds
   `{rawDecoder, lensCorrection}` (L11).
2. A session switch is not a person's action. It raises `retouch_gen` to the RAW's (L13) and bumps `adjusted_gen`
   only. Develop natively also bumps `retouch_gen` and `change_seq`.
3. A photo switched to Capture One gets a `render_preview` and, if main or condition, its mirror tag. `raw_state` is
   not written.
4. The native frame is adopted only while the composition is not native yet. A decoder change is NE14's.
5. Health counts photos without a develop row as Capture One. It asks this question only while the setting is native.
6. Develop natively records no undo step. History is told of the change.
7. `session_source_set` refuses Unassigned with `invalid_value` and answers the number of photos switched.
8. A native photo's recipe change queues its develop at `background`, whatever the shadow switch says (L3). This
   includes its first automatic resolve.
9. The export refusal for native photos is `invalid_value` with the plan's sentence. Publish reaches it through its
   staged export run.

## Deviations
- **Files beyond the plan's list.** All were needed to compile or pass the gate:
  - core: `domain/composition.rs`, `error.rs`, `events.rs`, `ports/store.rs`, `services/{health,publish,previews,quick_pictures}.rs`;
  - integrations: `integrations/lib.rs` (Health wiring and one `native: None`), `phone/wire.rs`.
- **Test files changed outside NE12.** None is a C8 stem:
  - ten files gained only `native: None` in a `Fingerprint` literal: `cr7`, `cr8`, `cr10`, `cr20`, `cr25`, `t2`, `t3`,
    `t4`, `lv10`, `illustrator/ic4`;
  - `cr32_query_plans.rs`: one ALLOWED row (`Report`) for Health's "any photo without a develop row" check;
  - `p01_storage_identity.rs`: lists the new `sessions.development_source` column;
  - `apps/desktop/src-tauri/src/ne_tests.rs` NE8·C5(a): drains the native photo's own queued develop before taking its
    "nothing saved" baseline. Under L3 a native photo's first resolve now queues that develop.
- **Plan files that needed no change.** `items.rs`, `history.rs`, `editing/capture_one/follow.rs` and
  `template_placement.rs`. Stamping happens in `insert_session`. The skip in `ArrivalService::accept` and the guard in
  `enqueue_mirror_tag` cover the follow and mirror-tag sites.

## Files changed
**Write perimeter.** Commit `df47e9c5` holds 43 paths, plus this handoff (not committed; the orchestrator commits
handoffs). There is no archgraph or other tool-recorded state.
- **Desktop:**
  - `apps/desktop/src-tauri/src/{commands/develop.rs, lib.rs, ne_tests.rs}`
  - `apps/desktop/src/{lib/query/readGuard.ts, services/bindings.ts, services/develop.ts, services/export.ts}`
- **Core:**
  - `crates/core/src/{domain/composition.rs, error.rs, events.rs, mechanisms/composition.rs}`
  - `crates/core/src/ports/{develop.rs, store.rs}`
  - `crates/core/src/services/{arrival.rs, develop.rs, export.rs, health.rs, previews.rs, publish.rs, quick_pictures.rs}`
- **Infra:** `crates/infra/src/sqlite/{develop.rs, ensure.rs, store.rs}`
- **Integrations:** `crates/integrations/src/{lib.rs, phone/wire.rs}`
- **Testkit:**
  - `crates/testkit/src/fake_capture_one.rs`
  - `crates/testkit/tests/suite/native/{mod.rs, ne12_source.rs (new)}`
  - `crates/testkit/tests/suite/{cr7_frame_position, cr8_rules_in_session, cr10_set_orders, cr20_split_reframe, cr25_frame_change, cr32_query_plans, lv10_phone_composition, p01_storage_identity, t2_template_placement, t3_template_hand, t4_template_retake_shift}.rs`
  - `crates/testkit/tests/suite/illustrator/ic4_piece.rs`
- **Docs:**
  - `docs/guide/{02_architecture.md, 04_change_impact.md}`
  - `docs/implementation/plans/NE12_native_source.md` (Tracker line + Review log only)
- **Mutation-probe files:** none (no mutation regime, flow.md).

## Checkpoint SHA
`df47e9c5`: `CHECKPOINT (not approved): NE12_native_source — …`

## Stamp
The closing gate ran once, one command after another:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built (chunk-size warning only, pre-existing) |
| `cargo test --workspace --no-fail-fast` | 2 targets failed, see below |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 361 files, 2502 tests passed |

Failures in `cargo test --workspace --no-fail-fast`, and how each was settled:
- **`p01_storage_identity::c1a`.** Genuine: the new column. Fixed by adding it to the list.
- **Desktop `ne8_c5a`.** Genuine: L3 queues a native photo's first develop. Fixed as described under Deviations.
- **12 environmental failures.** The tool hit its 10-minute limit and moved this run to the background. While it ran
  there, these failed:
  - `p54` ×2, `p57` ×1, `p60` ×5, `p63` ×2: "camera did not settle: Disconnected" with no events;
  - `ucn_settings_log` ×3: "start the isolated test process: Bad file descriptor".

  None of them touches NE12 code.

The failing files were then re-run alone in the foreground:
- `cargo test -p psm-desktop --lib ne8_c5a`: 1 passed.
- `cargo test -p psm-testkit --test suite -- p01_storage_identity:: p54_… p57_… p60_… p63_… ucn_settings_log::`:
  49 passed, 0 failed.

The rest of the workspace passed. That includes `native::` (123 at that point, all green), `cr32_query_plans::` and
every C8 stem.

## Manual try-out
About 6 minutes, from the plan.
1. Quit the app. Add `"development": {"source": "native"}` to `settings.json`. Start the app.
2. Create a **new** session and shoot or import two photos. Capture One may be closed.
3. **Check:** the photos appear developed within a couple of seconds, framed by the template. The develop pill reads
   "Native". There is no "Waiting for Capture One".
4. Open an older session. **Check:** it still reads "Capture One" and behaves as before.
5. Do not export the new session yet. Its export is refused with "Native outputs arrive with the next update" until
   NE13.
6. Remove the setting line to return new sessions to today's behaviour.

## ⚠ OWNER DECISIONS REQUIRED (0)
None new. Card 1 from the projection ("equal frame size" in MC-ND13 §7) is still open with the owner. It was built on
the ratified literal reading, in the single function `mechanisms::composition::switch_frames_equal`, so the owner's
answer is a one-function correction.
