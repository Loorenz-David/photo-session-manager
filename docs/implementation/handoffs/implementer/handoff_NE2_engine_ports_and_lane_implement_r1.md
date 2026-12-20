---
plan: NE2_engine_ports_and_lane
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: claude-opus (the runner's fallback: Codex Sol at capacity, Terra out of usage)
---
# NE2 — engine ports and the lane: implement r1

## What was built
**In product terms:** the app now has one place every native photo's pixels will go through: a single "develop
lane" that serves work in the photographer's order (what you are adjusting now first, then the pictures on screen in
their order, then new arrivals, studio clean-up, exports and publishes, and background work last). A newer request
for the same photo replaces an older one still waiting, and a result that is already out of date is thrown away and
never shown. Work that must happen (arrivals, exports) is stored in the database, so it survives a crash and runs once
after the restart. The lane never starts more than one full-size render at a time and keeps the engine within 4 GB.
It starts with the app and warms the engine without holding the launch up. After a macOS update, Health says so once
and nothing is re-rendered or marked changed. On a Mac with no engine, Health reads "Photo engine: This Mac cannot
develop photos" and every request fails cleanly. Apple's engine is not connected yet (NE3); all of this runs on a
fake engine in the tests. Nothing on screen changes except that possible Health line.

**In code terms:**
- Core: `domain/develop.rs` (`RenderPurpose`, `LanePurpose`, `RenderSpec`, `DevelopRequest`, `FinishRequest`,
  `RawInfo`, `LinearFrame`/`LinearPixels`, `Finished`/`FinishedPixels`, `AnalysisRendition`, `Mask`, `LaneRequest`,
  `DevelopCompletion`, `PREVIEW_LONG_EDGE`); `mechanisms/develop.rs` (`render_key`, `spec_render_key`,
  `analysis_key`, `engine_identity_canonical`, `engine_requests`); `mechanisms/engine_lane.rs` (new: `LaneQueue`,
  `estimate_peak_bytes`, `admits`, `ENGINE_MEMORY_BUDGET`); `ports/develop.rs` (`DevelopEngine`, `Analysis`,
  `DevelopLane`, `NoEngine`; `DevelopStore` + `engine_os_build`, `set_engine_os_build`, `enqueue_develop_job`);
  `error.rs` (`EngineUnavailable`, appended).
- Infra: `sqlite/develop.rs` (the three store methods; `settings` key `engine.os_build`; native job rows).
- Integrations: `develop/mod.rs` (new: `DevelopRuntime`, `MACOS_UPDATED`), `develop/jobs.rs` (new: kinds, payload,
  `DevelopJobHooks`); `lib.rs` (`Lanes.develop`, `App.develop`, general runner excludes the three kinds, `bind` and
  `start_lane` in `build`, `macos_update` carried across rebuilds).
- Testkit: `fake_develop.rs`, `develop.rs` (new), `test_app.rs`, `lib.rs`; tests `suite/native/ne2_lane.rs`.
- UI: Health `names` gains `engine` ("Photo engine") and `macos_update` ("macOS update").
- Guide: `02_architecture.md`, `03_rules_and_principles.md`.

Signatures fixed by this phase (master plan §4.2 "exact signatures … listed in its handoff"):
`DevelopEngine { identity() -> Result<EngineIdentity>; warm_up() -> Result<()>; raw_info(&Path) -> Result<RawInfo>;
develop(&DevelopRequest) -> Result<LinearFrame>; finish(LinearFrame, &FinishRequest) -> Result<Finished> }` ·
`Analysis { rendition(&Path) -> Result<AnalysisRendition>; subject_mask(&AnalysisRendition) -> Result<Mask> }` ·
`DevelopLane { request(LaneRequest); render_now(i64, LanePurpose, RenderSpec) -> Result<Finished>; pump() ->
Result<bool> }` · `DevelopRuntime::{new, bind(store, health, clock), set_engine(engine, analysis), analysis(),
set_develop_job_hooks(DevelopJobHooks), start_lane(), stop()}`.

## Tests → criterion rows
All in `crates/testkit/tests/suite/native/ne2_lane.rs`; each asserts the row's exact outcome at its boundary.
| Row | Test | Shape |
|---|---|---|
| C1(a) | `ne2_c1a_purposes_served_in_strict_order` | six purposes queued in reverse order before the first pump; `calls()` order = interactive … background (exact list) |
| C1(b) | `ne2_c1b_visible_previews_in_display_order` | photos shown 3rd, 1st, 2nd → served 1st, 2nd, 3rd (exact list) |
| C1(c) | `ne2_c1c_outputs_first_in_first_out` | A, B, C → A, B, C (exact list) |
| C2(a) | `ne2_c2a_interactive_latest_wins` | k1, k2, k3 for one photo → engine receives k3 only; only k3's completion called |
| C2(b) | `ne2_c2b_interactive_for_two_photos_both_served` | both served and both completions called |
| C2(c) | `ne2_c2c_superseded_preview_result_discarded` | k1 held in flight (lane thread), k2 queued, release → k1 rendered but its completion never called; k2 delivered |
| C3(a) | `ne2_c3a_durable_rows_never_dropped_and_read_state_when_they_start` | two `develop_native` rows queued before the first pump; state changed after both were queued (and claimed) → `calls()` = [state 1, state 2]; both rows `done`; two deliveries |
| C3(b) | `ne2_c3b_queued_row_runs_once_after_a_kill` | row queued, `kill_and_restart`, two ticks → row `done`, engine served it exactly once |
| C4(a) | `ne2_c4a_one_full_resolution_render_in_flight` | first output's completion held → second output's `develop` not recorded; after release both served in order |
| C4(b) | `ne2_c4b_memory_admission` | `estimate(9504×6336) < 4e9` and counts more than the 16-bit copy; `admits(out, out) == false`; `admits(out, preview 2560×1707) == true` |
| C5(a) | `ne2_c5a_equal_render_inputs_equal_keys_and_requests` | equal keys; the two recorded request pairs equal (pushed through the runtime) |
| C5(b) | `ne2_c5b_each_render_input_changes_key_and_request` | recipe, clean-up ref, purpose changed in turn → 4 keys pairwise different; 4 recorded requests pairwise different; same RAW |
| C6(a) | `ne2_c6a_os_build_leaves_analysis_key_unchanged` | as amended by L8: only `os_build` differs → equal keys |
| C6(b) | `ne2_c6b_each_analysis_input_changes_key` | RAW hash, engine version, decoder, size, vision changed → each differs from the base |
| C7(a) | `ne2_c7a_engine_identity_canonical_form` | exact string `{"adapter":1,"os_build":"25F84","raw_decoder":"8","vision":"vision-x@1"}` (L7) |
| C7(b) | `ne2_c7b_changed_os_build_tells_health_and_does_nothing_else` | `restart_with_startup` with a changed build → Health `macos_update` = the exact sentence; job rows unchanged; the engine received no call |
| C7(c) | `ne2_c7c_first_start_and_same_build_say_nothing` | first start and same-build restart → no `macos_update` entry |
| C8(a) | `ne2_c8a_lane_starts_without_waiting_for_warm_up` | warm-up held: `start_lane` returns; the request is not started while warming; served after release; one warm-up |
| C8(b) | `ne2_c8b_no_engine_fails_the_request_and_the_lane_goes_on` | `TestApp::without_engine()`: Health `engine` = "This Mac cannot develop photos"; the request fails `engine_unavailable`; with the fakes bound, no `engine` entry and the next request is served |

Every test in the file discharges one row. No unit tests were added (the rows cover the Core mechanisms at their own
boundaries).

## Assumptions
1. Request members (delegated): `DevelopRequest {raw, recipe, purpose}`, `FinishRequest {recipe, studio_cleanup,
   purpose}`; both built by `engine_requests` from the spec alone; no photo id (L10). `FinishRequest` carries the recipe
   because the finish stage applies its tonal layers.
2. `RawInfo` carries what NE3 task 3 says the adapter reports (oriented size, orientation, make, model, `f35`, as-shot
   temperature and tint), because NE3's Files list does not include `domain/develop.rs`.
3. `LinearFrame` pixels are `Rgba16Unorm` or `Rgba16Float` (NE3 keeps its delegated choice); `Finished` is 8-bit RGBA
   for a preview and 16-bit RGBA for an output (NE3 task 4).
4. A `visible_preview`'s display position is an index given with the request; one without an index is served after
   those with one.
5. `estimate_peak_bytes` = pixels × 36 bytes (28 for the engine's render, from IP11; 8 for one 16-bit copy). Output
   9504 × 6336 ≈ 2.17 GB, two ≈ 4.33 GB (refused), output + preview ≈ 2.33 GB (admitted). Because the lane is serial,
   admission is checked against nothing in flight; a render that alone exceeds 4 GB fails with `invalid_data`.
6. `pump()` serves one request; `TestDevelop::drain()` and `TestApp::tick` serve until nothing waits.
7. Durability is a property of the request (job rows and `render_now` are durable), so latest-wins never drops durable
   work whatever its purpose.
8. Key field names (L14): render key `{resolved_hash, cleanup, purpose}`; analysis key `{raw_hash, adapter,
   raw_decoder, lens_correction, size, vision}`. `EngineIdentity` stays NE1's `Value` alias (L11, first option).
9. Only `develop_native` rows are claimed now (the only kind with a handler); `analyse_native` and `studio_cleanup`
   rows stay queued until their phases. An unreadable payload marks the row `failed`; a failed render is `retry` with
   the app's standard back-off.
10. The runtime's `bind` takes store, Health and clock; events are not bound yet (nothing in NE2 emits one).
11. The fake engine's identity is `{adapter: 1, raw_decoder: "fake-1", vision: "fake-1", os_build: "25F84" (settable)}`
    as master plan §4.9 says; its arithmetic is documented at the top of `fake_develop.rs`.
12. The Rust field for the clean-up reference is `studio_cleanup` (master plan §3's naming rule); the key's JSON field
    stays the book's `cleanup`.

## Deviations
None outside the Files list. The interrupted Codex run (Sol, 14:53–15:08) left an uncommitted partial draft of this
phase in the working tree; I reviewed it and rewrote most of it (request shapes, job claiming at every step with state
read at start, durability, `render_now` termination and lane-thread guard, the Health error text, the fake engine of
§4.9). It is all inside this commit; nothing of it was committed before.

## Files changed
Write perimeter (all in checkpoint `8fa783c4`):
`apps/desktop/src/features/health/HealthPage.tsx`, `crates/core/src/domain/develop.rs`, `crates/core/src/error.rs`,
`crates/core/src/mechanisms/develop.rs`, `crates/core/src/mechanisms/engine_lane.rs` (new),
`crates/core/src/mechanisms/mod.rs`, `crates/core/src/ports/develop.rs`, `crates/infra/src/sqlite/develop.rs`,
`crates/integrations/src/develop/mod.rs` (new), `crates/integrations/src/develop/jobs.rs` (new),
`crates/integrations/src/lib.rs`, `crates/testkit/src/develop.rs` (new), `crates/testkit/src/fake_develop.rs` (new),
`crates/testkit/src/lib.rs`, `crates/testkit/src/test_app.rs`, `crates/testkit/tests/suite/native/mod.rs`,
`crates/testkit/tests/suite/native/ne2_lane.rs` (new), `docs/guide/02_architecture.md`,
`docs/guide/03_rules_and_principles.md`, `docs/implementation/plans/NE2_engine_ports_and_lane.md` (Tracker line and
Review log). This handoff is left for the runner to commit.
Mutation-probe files: none (flow §4: no mutation regime). No tool-recorded state (no architecture graph in this repo).

## Checkpoint SHA
`8fa783c4` — CHECKPOINT (not approved): implement NE2 engine ports, keys and the develop lane.

## Stamp
On the tree of `8fa783c4` (the lint fixes after the full run touched only `lib.rs`'s carry block, two iterator
calls in `fake_develop.rs` and one test helper's parameter type; the NE2 module was re-run after them).
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace --no-fail-fast` | 5 004 passed, 4 failed. `ucn_settings_log::ucn_c4a/b/c`: "Bad file descriptor" because the harness moved the run to the background after 10 minutes (master plan §7.7); re-run in the foreground: 3 passed. `p01_storage_identity::c1a_open_creates_all_domain_columns`: **pre-existing since NE1** (its expected table list lacks NE1's `looks`, `look_revisions`, `camera_baselines`, `session_develop`; NE2 adds no table; the test file is outside this perimeter) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean (after three lint fixes) |
| `cargo fmt --all -- --check` | clean |
| `cargo test -p psm-testkit --test suite -- native::ne2_lane::` (after the lint fixes) | 19 passed |
| `cargo test -p psm-testkit --test suite -- cr32_query_plans:: native::` | 65 passed |
| `cd apps/desktop && npm run typecheck` | clean |
| `cd apps/desktop && npm test` | 351 files, 2 457 tests passed |
| H7 grep `objc2_core_image|objc2_vision|CIRAW|VNGenerate` over core, infra, integrations, src-tauri | no match |

**For the orchestrator:** `p01_storage_identity::c1a` keeps the full suite red on this branch until its expected
set gains NE1's four tables (a one-line change in `crates/testkit/tests/suite/p01_storage_identity.rs`, NE1's
debt). It needs no owner decision.

## Manual try-out
1. `cargo test -p psm-testkit --test suite -- native::ne2_lane::` — 19 lines, every one ends `ok`.
2. Open the app as usual: nothing looks different. Health may show "Photo engine: This Mac cannot develop photos"
   until the next phase connects Apple's engine; that is expected for this step.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
