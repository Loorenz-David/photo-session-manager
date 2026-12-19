---
phase: NE2_engine_ports_and_lane
title: The engine ports, the engine identity, render and analysis keys, the one engine lane with its priorities, and the fake engine the suite runs on
difficulty: high
projection: yes
implementer: default
depends_on: [NE1_recipes]
---
# NE2 — Engine ports and the lane (book `10M` MC-ND15, MC-ND11 §1–§2, MC-ND10 §1, MC-ND12 §2; `10K` NS1)

**Tracker:** NOT_STARTED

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

## Review log
