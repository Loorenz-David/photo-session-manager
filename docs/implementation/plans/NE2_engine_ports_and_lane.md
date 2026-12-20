---
phase: NE2_engine_ports_and_lane
title: The engine ports, the engine identity, render and analysis keys, the one engine lane with its priorities, and the fake engine the suite runs on
difficulty: high
projection: done (r0 2026-12-20 AMENDMENTS_REQUIRED; L1–L16 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE1_recipes]
---
# NE2 — Engine ports and the lane (book `10M` MC-ND15, MC-ND11 §1–§2, MC-ND10 §1, MC-ND12 §2; `10K` NS1)

**Tracker:** APPROVED (2026-12-20, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 20 declared files (`8fa783c4`); NE2 19/19, native:: + cr32 green, core lib 340, clippy/fmt/typecheck, health UI tests green; all 19 rows bite; H1–H8 hold; the one red suite test `p01_storage_identity::c1a` is NE1's (its four tables), outside this perimeter, routed to the orchestrator; 6 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE1_recipes.md` reads APPROVED.)

## Goal
The seam every pixel crosses: the core ports `DevelopEngine`, `Analysis` and `DevelopLane`, the engine identity, the
render key and the analysis key, and the process's one lane (`DevelopRuntime`) with MC-ND15's order, latest-wins,
durable work and memory admission, proven on a fake engine.
**Not here:** Apple's engine (NE3); any photo row, preview file or arrival wiring (NE4); the `psm-img://` scheme (NE8);
studio ports (SC1–SC3). Nothing a person can see changes.

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.2, §4.3, §4.6, §4.9, §5 PC-3, PC-6, §7 · book `10M`
**MC-ND15, MC-ND11, MC-ND10 §1, MC-ND12 §1–§2** · book `10K` NS1, NS4, NS7, MC-ND5 · evidence
`native_develop_r0_r1.md` §Inventory probes IP8, IP11 · `crates/integrations/src/lib.rs` (`Lanes`,
`open_with_adapter_bind`, `apply_settings`: what survives a rebuild), `crates/integrations/src/measuring/mod.rs` (a
runtime with `pump()` for tests), `crates/infra/src/jobs.rs` (`JobRunner`, `excluding_kinds`),
`crates/core/src/services/health.rs`, `crates/testkit/src/test_app.rs` (`tick`).

## Files expected to change
`crates/core/src/domain/develop.rs`, `crates/core/src/mechanisms/develop.rs` (`render_key`, `analysis_key`,
`engine_identity_canonical`), `crates/core/src/mechanisms/engine_lane.rs` (new), `crates/core/src/mechanisms/mod.rs`,
`crates/core/src/ports/develop.rs` (`DevelopEngine`, `Analysis`, `DevelopLane`, `NoEngine`),
`crates/core/src/error.rs` (append `EngineUnavailable`), `crates/integrations/src/develop/{mod.rs, jobs.rs}` (new),
`crates/integrations/src/lib.rs` (`Lanes.develop`, `App.develop`, the general runner's `excluding_kinds`, the
`macos_update` check at startup), `crates/testkit/src/{fake_develop.rs, develop.rs}` (new), `crates/testkit/src/lib.rs`,
`crates/testkit/src/test_app.rs` (binds the fakes; `tick` pumps the lane),
`crates/testkit/tests/suite/native/{mod.rs, ne2_lane.rs}`, `apps/desktop/src/features/health/HealthPage.tsx` (`names`:
`engine`, `macos_update`), `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::engine_lane::LaneQueue` (`push`, `take_next`, `is_current`) and `estimate_peak_bytes`;
`mechanisms::develop::render_key`, `analysis_key`, `engine_identity_canonical`.

## Tasks (in order)
1. Port types (master plan §4.2, §4.3). `DevelopRequest` and `FinishRequest` carry only what the render key and the
   purpose determine (the resolved recipe, the geometry of its purpose, the mask and decision references), so that the
   request is a pure function of the render key (MC-ND11 invariant). `NoEngine`.
2. `render_key` (MC-ND10 §1), `analysis_key` (MC-ND12 §2), `engine_identity_canonical` (MC-ND11 §1).
3. `LaneQueue`: MC-ND15 §1 (purpose order; within `visible_preview` the display order given with the request, FIFO
   elsewhere), §2 (latest wins for `interactive` and `visible_preview`; `is_current` for finished results), §3 (durable
   purposes never dropped), §4 (one full-resolution render in flight; admission by `estimate_peak_bytes`).
4. `DevelopRuntime` in `Lanes` (created once in `open_with_adapter_bind`, carried by every rebuild): `set_engine`,
   `start_lane` (one thread; calls `warm_up` first; requests made meanwhile queue), `pump` (tests), the `DevelopLane`
   port. Durable work is a job row of kind `develop_native`, `analyse_native` or `studio_cleanup` claimed only by the
   runtime; the App's general runner excludes those kinds. This phase registers a `develop_native` handler that renders
   through the lane and returns the pixels to a callback the test supplies (NE4 gives it its real body).
5. `FakeDevelopEngine`, `FakeAnalysis`, `SyntheticScene`, `TestDevelop` (master plan §4.9); `TestApp` binds them.
6. Startup: compare the engine identity's `os_build` with the `settings` table's `engine.os_build`; when it differs and a
   value was stored, set Health `macos_update` to MC-ND11 §2's sentence, then store the new value. With `NoEngine`, Health
   `engine` is set ("This Mac cannot develop photos").
7. Guide: the lane, what is durable, why the runtime lives in `Lanes`.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE2·C1(a) | `DevelopRuntime` on `TestApp`, the fake engine's `calls()` | the engine held; then one request of each of the six purposes queued in reverse priority order; released | the engine receives them in the order `interactive`, `visible_preview`, `arrival_develop`, `studio_cleanup`, `output`, `background` | MC-ND15 §1, M-ND15 |
| NE2·C1(b) | same | three `visible_preview` requests for photos shown 3rd, 1st, 2nd in the active session | served 1st, 2nd, 3rd | MC-ND15 §1, M-ND15 |
| NE2·C1(c) | same | three `output` requests queued A, B, C | served A, B, C | MC-ND15 §1, M-ND15 |
| NE2·C2(a) | same | the engine held; `interactive` requests for one photo with render keys k1, k2, k3 | the engine receives k3 only | MC-ND15 §2, M-ND15 |
| NE2·C2(b) | same | `interactive` k1 for photo 1 and k2 for photo 2 | both served | MC-ND15 §2 |
| NE2·C2(c) | same | a `visible_preview` in flight for key k1; the photo's current key becomes k2 before it finishes | k1's result is discarded: the completion callback is not called for it; k2 is rendered and delivered | MC-ND15 §2, M-ND15 |
| NE2·C3(a) | job rows + the runtime | two `develop_native` jobs for one photo queued while the engine is held | both run (neither is dropped); each reads the photo's state when it starts | MC-ND15 §3, M-ND15 |
| NE2·C3(b) | `TestApp::kill_and_restart` | a `develop_native` job queued, the app killed before it runs | after the restart it runs once and its row is `done` | MC-ND15 §3, H4 |
| NE2·C4(a) | the fake engine's concurrency record | two `output` (full-resolution) requests, the first held | the second is not started until the first returns | MC-ND15 §4, M-ND6 |
| NE2·C4(b) | `estimate_peak_bytes` | a 9504 × 6336 output; a 2560 × 1707 preview | the output's estimate counts one 16-bit copy besides the engine's own render and is below 4 GiB; a second concurrent output would exceed 4 GiB and is refused admission | MC-ND15 §4, M-ND6, IP11 |
| NE2·C5(a) | `render_key` + the fake engine's `calls()` | the same `{resolved_hash, cleanup, purpose}` requested twice | equal keys; the two recorded requests are equal | MC-ND10 §1, M-ND11 |
| NE2·C5(b) | `render_key` | one of `resolved_hash`, `cleanup` (`"off"` → a result hash), `purpose` changed, each in turn | three keys, each different from the base and from each other; the recorded requests differ | MC-ND10 §1, M-ND11 |
| NE2·C6(a) | `analysis_key` | the same RAW hash with a different exposure, a perspective added, a baseline added | the key is unchanged in all three | MC-ND12 §2, M-ND12 |
| NE2·C6(b) | same | RAW hash, engine version, decoder, size, Vision revision changed, each in turn | five keys, all different from the base | MC-ND12 §2 |
| NE2·C7(a) | `engine_identity_canonical` | `{adapter: 1, raw_decoder: "8", vision: "VNGenerateForegroundInstanceMaskRequest@1", os_build: "25F84"}` | exactly `{"adapter":1,"os_build":"25F84","raw_decoder":"8","vision":"VNGenerateForegroundInstanceMaskRequest@1"}` | MC-ND11 §1 |
| NE2·C7(b) | app start (`TestApp::restart_with_startup`) + Health report | the fake's `os_build` changed between two starts | Health `macos_update` reads "macOS was updated. Published photos are unchanged on the shop; a photo you re-frame or re-develop may differ slightly."; no job row was added and no lane request was made by the change | MC-ND11 §2, M-ND11 |
| NE2·C7(c) | same | the first start ever (no stored build); a start with the same build | no `macos_update` entry in either case | MC-ND11 §2 |
| NE2·C8(a) | `DevelopRuntime::start_lane` with `warm_up` held | a request made while warming | `start_lane` returns at once; the request is served after the warm-up is released, never before | MC-ND15 §5 |
| NE2·C8(b) | `TestApp` left on `NoEngine` | one `visible_preview` request | it fails with `engine_unavailable`; Health `engine` is set; nothing panics and the lane serves the next request | H7, 10K NS1 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The members of `DevelopRequest`, `FinishRequest`, `LinearFrame`, `Finished` beyond what the rows need.
- How a request names its display position for `visible_preview` (an index given by the caller is enough).
- The bytes-per-pixel and buffer counts inside `estimate_peak_bytes`, as long as C4(b) holds and IP11's fact is respected.
- Whether `pump()` runs one request or drains the queue (tests must be able to step).

## Manual try-out (owner; about 2 minutes; nothing on screen yet)
1. `cargo test -p psm-testkit --test suite -- native::ne2_lane::` — every line ends `ok`.
2. Open the app as usual: nothing looks different. Health may show "Photo engine: This Mac cannot develop photos" until
   the next phase connects Apple's engine; that is expected for this one step.

## Guide files
`docs/guide/02_architecture.md` (§Native development: ports, the runtime in `Lanes`, the lane's order, durable job
kinds), `docs/guide/03_rules_and_principles.md` (the H7 grep rule of master plan §3; "no command awaits a render").

## Notes
- Projection: challenge that every row's request shape is producible by the real adapter (master plan §7.5) and that
  the fake's arithmetic cannot make C5 pass for a reason other than the key (rule 2's companion).
- MC-ND15 §6: no Tauri command awaits a render. This phase adds no command; NE5 and NE8 keep the rule.
- C8(b)'s Health entry disappears in NE3 on a Mac, where `AppleEngine` is bound.

## Amendments v2 (projection r0, 2026-12-20; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE2_engine_ports_and_lane_projection_r0.md` (L1–L16). Every proposed routing is
accepted as written there; the points below are the binding wording.

- **L1 (no "engine held" in ordering rows).** C1(a), C1(c), C2(a) and C3(a): everything is queued **before the first
  `pump()`** (no lane thread started); then `pump()` until empty. C1(a)'s order stands; C2(a)'s outcome is "the engine
  receives k3 only". A held engine is used only where a running thread is needed: C4(a) and C8(a).
- **L2 (threading contract; also master plan §4.6).** The runtime claims due rows of `develop_native`,
  `analyse_native`, `studio_cleanup` at each lane step and pushes each as a durable `LaneRequest`; a row becomes `done` /
  `retry` from its request's completion. `render_now` pushes a durable request and waits for its completion; with no
  lane thread started it serves the queue on the caller's thread, in order, up to and including its own request; it is
  never called from the lane thread. Grant: three `only_kind` runners **or** a claim through `Store::job_due` per kind;
  if `crates/infra/src/jobs.rs` changes (e.g. `only_kinds`), it joins Files.
- **L3 (render spec; no photo state yet).** `LaneRequest` = a render spec `{raw, resolved recipe, cleanup ref, render
  purpose}` + lane purpose + optional display index + a completion; the runtime computes `render_key` from the spec.
  Until NE4, the "current key" of `(photo_id, lane purpose)` is the key of the newest request pushed for that pair (NE4
  swaps in `photo_develop.render_key`). A `develop_native` row's payload = `{photo_id, lane_purpose, gen}` (`gen` for
  logs only). When the row starts, its handler asks a test-installed source (`photo_id → spec`) and hands the result to
  a test-installed sink (NE4 gives both real bodies). **C3(a) outcome:** both rows `done`; the engine's `calls()` holds
  two requests; the second is built from the state the test set after both rows were queued.
- **L4.** The job payload carries its `LanePurpose`; `render_now(photo_id, LanePurpose, …)` (master plan §4.2 amended).
- **L5 (identity check sees the bound engine).** The `os_build` comparison and the Health `engine` set/clear run at
  `set_engine` and at each build's `bind` against the runtime's current engine; with `NoEngine` the comparison is
  skipped and the stored value kept. The runtime receives each build's store, Health and events through a per-build
  `bind` (the `camera_runtime.bind(AppBinding)` precedent). `TestApp` keeps `Arc`s to its fakes and source/sink and binds
  them again in `restart`, so a settable `os_build` on the fake survives a restart.
- **L6.** Carry Health `macos_update` across a runtime rebuild as `backup_failed` is carried, until the next launch;
  recompute `engine` from the runtime. Grant: `set` (not `set_ok`) for both.
- **L7.** C7(a)'s vision string is `"vision-x@1"`; exact outcome
  `{"adapter":1,"os_build":"25F84","raw_decoder":"8","vision":"vision-x@1"}`. No Apple names in `crates/core/src` (H7).
- **L8.** C6(a) is replaced: **input** same RAW hash, engine version, decoder, size, vision, and a different `os_build`;
  **outcome** the key is unchanged. (Tonal, look and perspective independence stays with NE7, master plan §10.)
- **L9.** C4(a): a full-resolution request is in flight until its completion has returned (its `Finished` released);
  **outcome** the second output's `develop` is not recorded until the first one's completion returns. C4(b) at
  `admits(in_flight_bytes, next_bytes) -> bool` and `ENGINE_MEMORY_BUDGET = 4_000_000_000` (the book's "4 GB"):
  `estimate_peak_bytes(output 9504 × 6336) < ENGINE_MEMORY_BUDGET`; `admits(estimate(output), estimate(output)) ==
  false`; `admits(estimate(output), estimate(preview 2560 × 1707)) == true`. `admits` joins the Core mechanisms.
- **L10.** One core function builds `(DevelopRequest, FinishRequest)` from the spec: the request carries the RAW
  location and **no photo id**; the cleanup ref goes in `FinishRequest` (ignored by the engine in NE2). C5(a)/(b) push
  through the runtime and compare the recorded pairs, both for the same RAW file.
- **L11 (grant).** Either keep `EngineIdentity` as the `Value` alias with a typed input to `engine_identity_canonical`,
  or make it a struct and edit `crates/testkit/tests/suite/native/ne1_recipes.rs` as a recorded Deviation.
- **L12.** Files gain `crates/core/src/ports/develop.rs` (extend NE1's `DevelopStore`: `engine_os_build` get/set,
  `enqueue_develop_job`) and `crates/infra/src/sqlite/develop.rs`; every new SQL literal passes `cr32_query_plans`.
- **L13 (grant).** A per-request completion receives `Result<Finished>`; a discarded stale result never calls it
  (C2(c)); the `NoEngine` failure calls it with `Err(EngineUnavailable)` (C8(b)).
- **L14 (grant).** Keys use NE1's canonical rules (`canonical_value`), lowercase hex SHA-256 like `resolved_hash`; field
  names recorded under Assumptions.
- **L15.** `TestApp::without_engine()` names C8(b)'s app. C8(b) adds: "and with the fakes bound, no `engine` entry".
  C8(b)'s trace is `10K` NS1 (H7 dropped).
- **L16 (grant).** The lane thread belongs to the process (`Lanes`) with its own stop; production starts it at launch
  when `run_startup`; `pump()` is a no-op (or refused) once `start_lane` has run.

## Review log

### 2026-12-20 — implement r1 (claude-opus; the runner fell back from Codex: Sol at capacity, Terra out of usage)
**Built.** The engine seam and the lane, proven on a fake engine; nothing on screen changes.
- Core: `domain/develop.rs` gains `RenderPurpose`, `LanePurpose`, `RenderSpec`, `DevelopRequest`, `FinishRequest`,
  `RawInfo`, `LinearFrame`/`LinearPixels`, `Finished`/`FinishedPixels`, `AnalysisRendition`, `Mask`, `LaneRequest`,
  `DevelopCompletion`, `PREVIEW_LONG_EDGE`. `mechanisms/develop.rs`: `render_key`, `spec_render_key`, `analysis_key`,
  `engine_identity_canonical`, `engine_requests` (L10: the one function building both requests from the spec).
  `mechanisms/engine_lane.rs`: `LaneQueue` (`push`, `take_next`, `is_current`), `estimate_peak_bytes`, `admits`,
  `ENGINE_MEMORY_BUDGET`. `ports/develop.rs`: `DevelopEngine`, `Analysis`, `DevelopLane`, `NoEngine`; `DevelopStore`
  gains `engine_os_build`, `set_engine_os_build`, `enqueue_develop_job` (appended). `Error::EngineUnavailable`
  ("This Mac cannot develop photos", code `engine_unavailable`, appended).
- Integrations: `develop/` — `DevelopRuntime` (created in `open_with_adapter_bind`, carried in `Lanes`, `App.develop`),
  `bind` per build, `set_engine`, `set_develop_job_hooks`, `start_lane` (one named thread, warm-up first and again
  after each `set_engine`; idle 50 ms like the app's job loops), `stop`; the `DevelopLane` port (`request`,
  `render_now`, `pump`). `develop/jobs.rs`: the three kinds, the payload, the `develop_native` hooks. `lib.rs`: the
  general runner excludes the three kinds; `bind` and (when `run_startup`) `start_lane` in `build`; `macos_update`
  carried across a rebuild (L6). Health page `names`: `engine`, `macos_update`.
- Testkit: `fake_develop.rs` (`FakeDevelopEngine`, `FakeAnalysis`, `SyntheticScene`, with the arithmetic documented
  at the top of the file), `develop.rs` (`TestDevelop`), `TestApp` binds the fakes (`fake_engine`, `fake_analysis`,
  `develop`; `without_engine()`, `bind_fake_engine()`), rebinds them on every restart, and `tick` drains the lane.
- Guide: `02_architecture.md` §Native development, `03_rules_and_principles.md` (H3 row as the book rewrote it; the
  H7 grep rule; no command awaits a render).

**Judgment calls (delegated choices; each the smallest option consistent with 10M).**
1. Request members: `DevelopRequest {raw, recipe, purpose}`, `FinishRequest {recipe, studio_cleanup, purpose}` (the
   finish stage needs the recipe's tonal layers). `RawInfo` carries what NE3 task 3 reports (oriented size,
   orientation, make, model, `f35`, as-shot temperature and tint), because NE3's Files list does not include the core
   domain file. `LinearPixels` is `Rgba16Unorm` or `Rgba16Float` (NE3's delegated choice stays open);
   `FinishedPixels` is `Rgba8` for a preview and `Rgba16` for an output (NE3 task 4 "the requested 8-bit or 16-bit").
2. The display position is an index given with the request (`LaneRequest::at_display_index`); a `visible_preview`
   without one is served after those with one.
3. `estimate_peak_bytes` = pixels × 36 (28 for Core Image's render with its intermediates, from IP11's 3.95 GB for
   two full-resolution 16-bit encodes plus two previews; 8 for the one 16-bit copy). Output 9504 × 6336 ≈ 2.17 GB.
   The lane is serial, so admission is `admits(0, estimate)`; a render that alone exceeds the budget fails with
   `invalid_data` (no new error variant).
4. `pump()` serves one request; `TestDevelop::drain()` and `TestApp::tick` serve until empty.
5. Durability is a request property (`LaneRequest.durable`): job rows and `render_now` are durable; latest-wins and
   `is_current` apply only to non-durable `interactive`/`visible_preview` requests.
6. Key field names (L14): render key `{resolved_hash, cleanup, purpose}`; analysis key `{raw_hash, adapter,
   raw_decoder, lens_correction, size, vision}` (`adapter` = `DEVELOP_ENGINE_VERSION`, as in the identity).
   `EngineIdentity` stays NE1's `Value` alias (L11 first option); `engine_identity_canonical` takes typed arguments.
7. Only `develop_native` rows are claimed in this phase (it is the only kind with a handler); `analyse_native` and
   `studio_cleanup` rows wait for their phases. A claimed row whose payload is unreadable is marked `failed`; a
   failed render is `retry` with the standard back-off (`psm_infra::jobs::backoff`).
8. The `settings`-table key `engine.os_build` is read and written through NE1's `research_transaction` helper, like
   the rest of `sqlite/develop.rs`. The runtime's `bind` receives store, Health and clock; events are not bound yet
   (nothing in NE2 emits one; NE4 adds them with `DevelopChanged`).
9. The Rust field for the clean-up reference is `studio_cleanup` (master plan §3: no bare `cleanup` symbol); the key's
   JSON field stays the book's `cleanup`.

**Deviations.** None outside the Files list. A partial draft of this phase left uncommitted by the interrupted Codex
run was reviewed and largely rewritten (request shapes, job claiming, durability, `render_now`, the fake engine).

**Observations for the reviewer.**
- Pre-existing failure, not this phase's: `p01_storage_identity::c1a_open_creates_all_domain_columns` expects the
  table list from before NE1; NE1's four tables (`looks`, `look_revisions`, `camera_baselines`, `session_develop`)
  make it fail. NE2 adds no table; the test file is outside this perimeter.
- The three `ucn_settings_log::ucn_c4*` tests failed in the full run only because the run was moved to the background
  after 10 minutes ("Bad file descriptor", master plan §7.7); re-run in the foreground they pass.
- H7 grep (`objc2_core_image|objc2_vision|CIRAW|VNGenerate` over core, infra, integrations, src-tauri): no match.


### 2026-12-20 — review r1 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoint `8fa783c4` exists. `git show --stat 8fa783c4` = exactly the 20 declared
files (Files list + L12's `crates/infra/src/sqlite/develop.rs`); no extra, none missing.
**Checks run (HEAD `58cd9cfa`, production tree = `8fa783c4`).** `cargo test -p psm-testkit --test suite -- native::
cr32_query_plans:: p01_storage_identity::`: 84 passed, 1 failed (`p01_storage_identity::c1a`, see below);
`cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean;
`cargo test -p psm-core --lib` 340 passed; `npm run typecheck` clean; `vitest src/features/health` 4 passed. The
implementer's full-suite stamp stands.
**`p01_storage_identity::c1a` (not an NE2 finding).** Its expected table set lacks exactly NE1's `looks`,
`look_revisions`, `camera_baselines`, `session_develop` (left − right = those four); NE2 adds no table or ensure step.
Red since NE1 (NE1's review ran no full suite); the fix is one line in a file outside NE2's perimeter. Routed to the
orchestrator (backlog note 1).
**Verified correct, row by row** (production code read, then its test; each test asserts an exact outcome that a
wrong implementation changes):
- C1(a)/(b)/(c): `LaneQueue::take_next` keys `(rank, display_index | seq, seq)`; tests assert exact served lists (C1(c)
  uses photo ids 7, 5, 9 so an id-sorted queue fails; C1(b) fails under FIFO).
- C2(a)/(b): `push` drops queued non-durable entries of the same `(photo, purpose)` only; exact served list and exact
  completion list. C2(c): `step` checks `is_current` after the render; test holds k1 in flight on the lane thread and
  asserts k1's completion never ran and k2 delivered.
- C3(a): `claim_jobs` claims every due row into durable requests with `spec: None`; the spec is read by the source hook
  in `step` at start; test changes the spec after the claim → served [1, 2], both rows `done`. C3(b): unclaimed row
  survives `kill_and_restart`, served exactly once, row `done`; claimed-but-unserved rows are requeued by the existing
  `requeue_running_jobs` at a start.
- C4(a): the lane is serial and holds `serving` through the completion; test holds the first output's completion and
  asserts the second `develop` has not started. C4(b): `estimate_peak_bytes` = px × 36 (2.17 GB for 9504 × 6336);
  `admits(out, out)` false, `admits(out, preview)` true, as amended L9.
- C5(a)/(b): `engine_requests` builds both requests from the spec only (no photo id); pushed through the runtime on
  the FIFO output lane; pairwise-different keys and recorded pairs (a dropped clean-up ref makes pair 0 = pair 2).
- C6(a)/(b), C7(a): `analysis_key` excludes `os_build`; five inputs each move the key; exact canonical string (L7).
- C7(b)/(c): `check_identity` at `bind` and `set_engine`; with `NoEngine` the stored build is kept, so a restart's
  NoEngine-then-fakes order compares against the right value. Exact sentence, no job row, no engine call; no entry on
  first start and same build. L6 carry across a settings rebuild read in `lib.rs`.
- C8(a): `start_lane` spawns and returns; warm-up precedes the first `step` in `lane_loop`. C8(b): `NoEngine` fails
  the completion with `engine_unavailable`; Health `engine` set, cleared when the fakes are bound; next request served.
- Assumptions 1–12 checked against 10M MC-ND15 §1–§5 and MC-ND11 §1–§2: none contradicts the book.
- H1–H8: no external write (H1); fake scenes in temp dirs, no RAW touched (H2); pixel work behind ports (H3); durable
  rows + start requeue (H4); H5/H6 untouched; H7 grep over core/infra/integrations/src-tauri finds nothing (only a
  prose "Core Image" in an `engine_lane.rs` comment); H8 no Tauri in the runtime. No secrets, no live services.
**Findings.** None blocking.
**Notes (backlog.md, NE2 entry).** (1) `p01_storage_identity::c1a` red since NE1 → orchestrator; (2) `testkit/src/lib.rs`
modules inserted alphabetically, not appended (master plan §3 registry rule; same as NE1's note 2); (3)
`LaneQueue.current` never pruned; (4) `render_now` from inside a completion with no lane thread deadlocks on the
non-reentrant `serving` lock; (5) the guide's NE2 paragraph extends the NE1 section that still swallows the "Paths
below are real at P70" sentence (NE1 note 3 unfixed); (6) `TestApp::tick`'s count omits lane work.
**Mutation probes:** none (flow §4). Files touched by this review: this plan's Tracker line and Review log,
`docs/implementation/backlog.md`, `docs/implementation/narratives/NE2_engine_ports_and_lane.md`,
`docs/implementation/handoffs/reviewer/handoff_NE2_engine_ports_and_lane_review_r1.md`.
