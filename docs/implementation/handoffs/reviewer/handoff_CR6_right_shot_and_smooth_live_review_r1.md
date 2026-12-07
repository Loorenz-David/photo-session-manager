---
plan: CR6_right_shot_and_smooth_live
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-29
actor: opus
---
# Review — CR6 right shot and smooth live, round 1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Six notes, written to the backlog.

**Gate.** The plan's Tracker line said IMPLEMENTED. Checkpoints `1b57edbb` (U1), `9d1f515a` (U2), `6ffea706` (U3) and
the close `a2ec7fd4` are all in `git log`.

## Verified correct
- **Perimeter.** `git diff --stat 1b57edbb^ a2ec7fd4` shows 56 paths, exactly the handoff's declared files: the units'
  files, the construction-only edits (11 `ExposureObserved` literals, `p45`, `Stage.tsx`, the inline literal in
  `client_stats.rs`), the guide, the plan's Tracker line and Review log, and the handoff. Nothing extra, nothing missing.
- **Checks** (the plan's Review mode, each run once, on a clean tree at `1e2a2f2f`):
  - `cargo test -p psm-testkit --test suite -- lv2_current_shot:: lv5_current_shot:: cr6_live::`: 52 passed.
  - `cargo test -p psm-integrations --lib -- phone::clock:: phone::client_stats::`: 4 passed.
  - `tools/sidecar/build.sh --stub --test`: 2/2, with 33 liveview cases including `cr6_c7a` and `cr6_c7b`.
  - `npx vitest run src/phone`: 307 passed.
  - `npm run typecheck`: clean.
  - The implementer's full stamp stands: suite 1715, clippy, fmt, `npm test` 1344.
- **U1, the ledger (C1–C4).**
  - The late-match SQL holds all four LR1 conditions. (1) is unchanged. (2) is `d.session_id IS ?3` (NULL-safe). (3)
    and (4) are `completed_at BETWEEN from AND to`, with `from = max(exposed_at − LATE_REPORT_MS, requested_at)`.
  - The exposure update writes only `status='received'`, never `session_id`.
  - `Store::match_late_exposure` is removed from the port and from SQLite.
  - `FIFO_WINDOW_MS` and its uses are untouched: `associate`, `hold_times`, CS4a, `shot_order`.
  - `ledger.late_match` is logged after the commit.
  - LR2: the helper writes `ms_since_capture_request` as an integer (`Fields::num`), so `opt_i64` reads it. The
    adapter sets `requested_at` only for a non-`none` association that has a `capture_id`.
  - Every U1 row would fail under the old rule (any session, 300 s). C1(b) and C1(c) test both sides of the 15 000 ms
    edge. C2(a) fails without LR2: the stray is in the same session and 3 s old, so the old path would match it.
  - The plan's regression tests ran green unchanged: `lv2_c3b`, `lv2_c7b`, `lv5_c3a`, `lv5_c3b`. `p57::c3a` is in the
    implementer's stamp.
- **U2, the sweep (C5–C6).**
  - `PhotoImage` puts a text-less `photo-wait` beside the `<img>` until that `<img>`'s `onLoad`, on both the plain and
    the composed path. A later preview of a photo already shown in the same instance gets no sweep.
  - The failed and gave-up paths are unchanged.
  - CSS: the base is `--ph-divider` #cfcfcc (relative luminance ≈ 0.62). The band is white with no opacity. There is
    exactly one `animation`, 1.4 s and `infinite`. The gave-up and reduced-motion rules are kept, and
    `lv7_loading_cue` is green unchanged.
  - C5(a)–(e) check for the wait before and after `load`. C6(a) fails on the old look.
- **U3, the live picture (C7–C12).**
  - *`Playout`.* The first sample is due at once. Every later frame is due at `c + base + 150`, and `base ≤ transit`, so
    no frame waits more than 150 ms after it arrives. The delay is a constant. `take` returns the newest due frame and
    drops the older ones. The buffer resets on a new demand, on open, on close and on a stale close.
  - C9(a)–(d) are the plan's tables, checked exactly. C10(a) fails without pacing (the third draw must come at T + 250).
  - *Frame age.* `ClockSync` takes the offset from the smallest round trip. Age = `now + offset − capturedAtMs`,
    clamped. That gives C11(c)'s 80.
  - *RV1.* An `OPEN` socket shown again gets a probe. If no message arrives within 3 000 ms, the phone detaches the
    socket, calls `close(4000, "stale")`, records the close and connects at attempt 0. Any message clears the probe.
    C12(a) and C12(b) check both outcomes.
  - *Mac side.*
    - The reader order is demand → clock → `client_stats`.
    - `clock::parse` follows CK1, and C11(b) covers its cases.
    - The age keys are optional and range-checked by R8 (C11(d)).
    - `mac_ms` comes from `SystemClock`.
    - C11(a) runs over a real socket, and the socket stays open throughout.
  - *Helper.*
    - `emit_stats` puts the window in a named local and calls `stats_event_fields`. `stop`'s final line goes through
      the same function.
    - `build.sh` passes `CRLAB_BUILD_ID`, with `-dirty` when `native/camera-sidecar` has uncommitted changes.
    - `HelperCopy`, its states and the `camera.helper_copy` line match HC1 (C8(a)/(b)).
  - *Unchanged:* `reconnectDelay`, `PhoneTimings::default()`, the hub and `LatestSlot`. No frame is re-encoded, and
    `LivePacer` is untouched.
- **Logs.** The new lines (`ledger.late_match`, `camera.helper_copy`, `sdk.init build=`, the `phone.client_stats` age
  keys) carry ids, states, times and hex digests only. None holds an address, token or path.
- **Changed tests.** The plan listed `lv6_c4b`, `lv6_c4c`, `lv9_c4d`, `cr5_c7a` and `cr5_c6a`. The handoff adds
  `cr5_c7c` under RV1: the change is correct and its assertion is unchanged (note 2). No ledger test changed under LR.
- **Assumptions 1–9.** None contradicts the intention or the plan. They are stated in plain words in the narrative.
- **H1–H8.** All hold:
  - No external write. No RAW touched. No pixel work (frames are not re-encoded).
  - The late match stays inside one transaction (H4).
  - No UI automation of other apps.
  - Core gains only a plain `requested_at` time and `LATE_REPORT_MS` (H7).
  - Tauri and the HTTP server are untouched as business logic (H8).
  - No live service is called in tests. No secrets.
- **Guide (§7A).** All of these are updated: `01_product.md` (the sweep sentence, two Book pending rows),
  `02_architecture.md`, `03_rules_and_principles.md` (the 150 ms bound), `04_change_impact.md` (two rows) and
  `05_working.md` (log rows, the "A photo in the wrong shot" recipe, frame age, the release-build check).

## Findings
None blocking (no B1–B4).

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR6_right_shot_and_smooth_live.md`, the file the plan's Review mode
names for this track. The reviewer prompt names `docs/implementation/backlog.md`; I followed the plan.
1. `emit_stats` itself is reached by no test (the stub never streams). It was verified by reading. The orchestrator
   should check that the next measured log's `liveview.stats` lines carry the window fields.
2. `cr5_c7c` changed although the plan did not list it. The change is correct (RV1). Lesson for the planner: when a
   rule changes socket liveness, search every test that hides and shows the page.
3. The stub helper's `sdk.init` has no `build=` (only the SDK build reports it).
4. `CRLAB_BUILD_ID` is a CMake cache value: a direct `cmake --build` that skips `build.sh` keeps the old id.
5. `refresh_sidecar_copy` now also runs (hashing the bundle) when no support is installed. Harmless.
6. Planning's "refreshed at every start" suspicion: the orchestrator should read `camera.helper_copy state=` in the
   next log.

## Lessons for the plans
- When a rule changes when a socket counts as alive (RV1 here), the plan's list of tests expected to change should come
  from a search of every test that hides and shows the page. It should not be limited to the socket test file.

## Write perimeter
- `docs/implementation/plans/CR6_right_shot_and_smooth_live.md`: the Tracker line, plus a Review log entry appended.
- `docs/implementation/backlog_corrections/CR6_right_shot_and_smooth_live.md` (new).
- `docs/implementation/narratives/CR6_right_shot_and_smooth_live.md` (new).
- This handoff.
- Build output only, no tracked file: `tools/sidecar/build.sh --stub --test` rebuilt `target/camera-sidecar/stub` and
  `apps/desktop/src-tauri/binaries/camera-sidecar-aarch64-apple-darwin`. Both are untracked; `git status` was clean
  after the run.
- No production code edited and no mutation probes (flow §4). No commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
