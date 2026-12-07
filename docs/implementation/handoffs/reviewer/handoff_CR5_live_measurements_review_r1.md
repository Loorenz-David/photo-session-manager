---
plan: CR5_live_measurements
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-11-29
actor: opus (pipeline-reviewer, Opus 5.5)
---
# Review: CR5 live measurements and no help texts, round 1

**Verdict: CHANGES_REQUESTED.** There is one blocking finding (B1, `route: production`). When a phone's reconnect
attempts fail before one succeeds, its `client_stats` report records the **last failed attempt** as the reconnect.
The original drop's close code is lost, and `down_ms` counts only from the last failed attempt. A 5 s outage that
started with a 4408 close is reported as `1006:1500`. This is exactly the case D22 is meant to measure. Everything
else holds: the perimeter, the checks, 28 of 29 rows, Invariant LM, H1–H8 and the guide. The fix is small and local
to the phone's collector or socket.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The Tracker line read `IMPLEMENTED (2026-11-29, opus)`.
- The checkpoints `933c3d64` (U1), `b66b25ef` (U2) and `f9932c99` (closing) are in `git log`.
- The working tree was clean at the start of the review and at its end.

## Verified correct
- **Perimeter.**
  - `git show --stat 933c3d64` = the handoff's U1 list exactly (34 paths: 7 sidecar, 4 infra, 6 integrations, 5
    testkit, desktop `lib.rs`, 6 phone, `Cargo.lock`, 4 guide).
  - `b66b25ef` = the U2 list exactly (9 paths).
  - `f9932c99` = the plan file and the implementer handoff only.
  - Declared deviations (all within master_plan_corrections §3's perimeter rule):
    - `Stage.tsx` changed in U1: a prop passed through, rule (a).
    - `lv3_c21c`, `lv9_c11a` and the second `lv9_c12a` now name the removed text as a literal. They still assert that
      the text is absent, so the assertions are unchanged: rule (b).
    - `Cargo.lock`: one dependency line, `objc2` was already locked.
- **Checks (plan Review mode, run once, one command at a time, on tree `c8b0b1c7`, whose code = `b66b25ef`):**

  | Command | Result |
  |---|---|
  | `tools/sidecar/build.sh --stub --test` | 2/2 ctest programs, liveview 31/0 (incl. `cr5_c1a`–`cr5_c1d`) |
  | `cargo test -p psm-integrations --lib -- phone::client_stats:: phone::link::` | 3/0 |
  | `cargo test -p psm-testkit --test suite -- cr5_live_measurements::` | 14/0 |
  | `npx vitest run src/phone` | 292/292 |
  | `npm run typecheck` | clean |

  The implementer's closing-gate stamp stands for the full suite, clippy, fmt and `npm test`. No later commit changes
  code.
- **Rows, read against production code:**
  - **C1(a)–(d), `LiveStats`.** I re-derived the expected values:
    - Pull times: Σ`pull_us` = 4 800 over 8 pulls → `pull_ms_avg` 0.6, `pull_ms_max` 2.0.
    - JPEG sizes: (1 000 + 3 000) / 2 = 2 000.
    - Error codes are sorted ascending. A NotUpdated pull is never counted as an error code.
    - `frame_gaps` adds only positive jumps between numbered frames, and is reset per epoch.
    - `size_changed` is reset per epoch.

    Two tests compare the whole `encode_object()` exactly, so a wrong count or format fails them.
  - **Sidecar loop.** `LiveStats::on_pull` is called once per pull, after `LivePacer::on_pull`, with the pacer's
    `forward`. The pacer and `FrameRecord` are unchanged (the diff only adds `LiveStats` next to them). The only
    additions to `live_view.cpp` are clock reads; no SDK call was added. `liveview.frame_size` is written only on a
    size change. In `LiveRunner::stop`, the `final: true` window is written after the threads are joined and before
    `liveview.stopped`, under the same `streaming` condition (assumption 3, sound).
  - **C2(a)–(c).**
    - `camera.discovered` over Wi-Fi keeps the camera's address. `liveview.started` sets `live_link`.
    - `via=` is `usb` for a Cable link, `via(ip, interfaces())` for Wi-Fi, and `unknown` otherwise.
    - The tests look up each logged field by its key. The older-helper line parses without an "unparsable" line.
  - **C3(a)–(d), `live.link`.**
    - `link_reports` is one task per `listen`, and `listen` is called once per server. The probe is read through
      `spawn_blocking`. A line is written only while the hub is `Live` or a socket is open.
    - The `link_line` format and the absent values (`-`) match LM3 exactly. The tests compare the whole line.
    - C3(d) checks that no line is written for 5 periods, then that a line with `camera=off` is.
  - **C3(e), `via`.** Matches the mask by interface, in list order. An IPv4-mapped address counts as IPv4. Any other
    IPv6 address gives `unknown`. All six expected results match.
  - **C4(a)–(c), C5(a)–(b), the viewer window and the open/close lines.**
    - Each ping's payload is its number (`u64` little-endian). At most 8 pings wait for a pong. A pong counts only
      when it matches a waiting number.
    - Bytes and send time are added per completed binary write. They are counted before `sent` is incremented, in the
      same task, so a `live.viewer` line can never show bytes without the matching `sent`.
    - `heard_ms_ago` is taken from `last_heard`, which every message read updates, pongs included.
    - Life totals count per socket.
    - What the tests check:
      - Σ `bytes_10s` = 3 096.
      - The idle close comes with 600 ≤ h ≤ 900, `frames=2`, `bytes=2064`.
      - A close by the phone gives h < 300 and `bytes=1032`.
      - A wrong count or a wrong sum fails each test.
  - **C6(a)–(c), `client_stats`.**
    - `parse` applies R1–R11. Each rule has at least one input that the test shows is rejected. The three accepted
      shapes keep their values.
    - The line format is compared exactly (C6(a)).
    - A rejected text only increments `rejected`. Its content is never logged and the socket stays open. C6(b) checks
      2 lines (the two good reports), Σ rejected = 7, and `viewer_count` = 1.
    - An older phone page sends no `client_stats`, so it gets no line, as before.
  - **C7(a)–(e), phone.**
    - The report timer starts when the socket opens and stops when it closes. The window runs from the last report
      sent.
    - `frames_rx` is counted before the gen/seq filter.
    - Time hidden is carried across a report. The `net` mapping follows LM7. Values are rounded to one decimal, half
      away from zero, the same way on the phone and the Mac.
    - Values over a limit are clamped (assumption 8).
    - The C7(e) arithmetic re-derived: gaps 40/60/180 → avg 93.3, max 180; draw avg 11, max 14; the last 8
      reconnects, reason `going_away_`.
  - **C8(a)–(c), C9(a), no help texts.**
    - `hintText` and the hint row are gone.
    - `camera-notice` is rendered only while `cameraNotice` is non-null. It is absolutely placed, and the test shows
      the viewport size unchanged.
    - `HOLD_HINT` is gone from `PhotoDrawer`. The ratio chip and Retake stay.
    - Gesture feedback is untouched.
- **Invariant LM, by reading.**
  - `git diff 20d5cc15 b66b25ef -- crates/core` is empty, so the hub is unchanged.
  - `PhoneTimings::default()` is ping 5 s, idle 15 s, stall 15 s, plus `report` 10 s (the old hard-coded value).
  - `reconnectDelay` and the PH7 retry code are unchanged (the `socket.ts` diff is +30/−0, additions only).
  - No line is written per frame.
  - No new line holds an address, SSID, BSSID, token or path. `wifi.rs` calls only `interfaceName`, `rssiValue`,
    `noiseMeasurement`, `transmitRate`, `wlanChannel`, `channelNumber`, `channelBand` and `channelWidth`.
- **Assumptions.**
  - None contradicts the book or the plan. Each is a delegated choice or a detail of a test.
  - Assumption 8 (phone values past LM6's limits are sent at the limit) and assumption 9 (draw time from
    `performance.now()`) go into the owner narrative when the phase is approved.
- **H1–H8.**
  - H1: no external write.
  - H2 and H3: no RAW or pixel work. Stats only count bytes.
  - H5: CoreWLAN is a public framework API, not UI automation.
  - H7: no core module or table changed.
  - H8: the logic lives in `psm-integrations` and `psm-infra`. Tauri only passes in `SystemLink`.
  - Secrets and no-live-services rules: interfaces are logged by name. Tests use `FakeLink` and the loopback
    interface; C2(a) reads the local `getifaddrs` only.
- **Guide (flow §7A).**
  - `05_working.md` has a row for every LM line and the "How to read a drop" recipe (LM8 steps 1–6).
  - `02_architecture.md`, `03_rules_and_principles.md` (live log rule), `04_change_impact.md` (new row) and
    `01_product.md` (no hint lines, drawer without the hold line) are all updated.

## Findings

### CR5-R1-F1: blocking (B1), `route: production`. A failed reconnect attempt replaces the drop in the phone's report
- **What is wrong.** `socket.ts` `onclose` calls `stats.closed(code, reason, now)` for every socket that closes. That
  includes a reconnect attempt that never opened: a browser fails the handshake with close code 1006 while the phone
  has no Wi-Fi. `ClientStatsCollector.closed` overwrites `pendingClose` each time, so the next `opened` reports the
  **last failed attempt**:
  - its code (1006), not the drop's;
  - `down_ms` from that attempt's close, at most one retry delay plus the connect time (≤ ~4.5 s), not from the drop.

  The original drop's code and reason are lost.
- **Evidence.** A scratch Vitest file, deleted after the run; no production file was touched.
  - Script: open; drop the socket with 4408 at t₀ + 12 000; the retry at +500 fails with 1006 at t₀ + 15 500; the next
    retry is accepted at t₀ + 17 000.
  - The next report's `reconnects` = `[{"code":1006,"reason":"","down_ms":1500}]`.
  - Expected under LM7: `[{"code":4408,…,"down_ms":5000}]`.
- **Why it blocks.**
  - D22 asks for "the reason of every drop". LM7 asks for "each close of the socket … `{code, reason, down_ms (close →
    next open)}`" and the plan title asks for "why it reconnected".
  - With this defect, every phone outage longer than the first 500 ms retry is logged with the wrong cause and a
    capped time down. Step 5 of the recipe ("`closes` with 1006 and a long `down_ms` … = the phone lost the Wi-Fi") can
    then never show a long outage.
  - The boundary is the `client_stats` message the Mac logs. The owner's measured session is what the cure will be
    decided from.
  - Row C7(b) tests only a drop followed directly by a successful open, so the suite does not see this.
- **Authority.** Changelog D22 (1); master_plan_corrections §5 LM7 (`reconnects`, `down_ms (close → next open)`) and
  LM8 step 5; plan row CR5·C7(b).
- **Correction.** Record a close only for a socket that had opened. Keep that close, the first since the last open,
  until the next open: a failed attempt neither replaces it nor adds an entry. One way is a per-socket "opened" flag in
  `socket.ts`; another is to keep an existing `pendingClose` in `closed`.

  Extend the C7(b) test, or add a sibling `cr5_c7b_…` test at the same `FakeSocket.sent` boundary:
  - Input: drop(4408); the retry is dropped with 1006 before `accept`; the next retry is accepted.
  - Expected: the next report holds exactly one entry with code 4408 and `down_ms` from the first close to the open.
- **Files the fix may touch.** `apps/desktop/src/phone/socket.ts`, `apps/desktop/src/phone/stats.ts`,
  `apps/desktop/src/phone/__tests__/cr5_client_stats.test.tsx`. The guide is touched only if a sentence there
  describes a failed attempt (none does today).
- **Fix-cycle checks.** `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`. No Rust file changes.

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR5_live_measurements.md`, the file the plan's Review mode and
master_plan_corrections §3 name for this track:
1. The Mac does not enforce the LM0 rate of one `phone.client_stats` per 10 s per phone. A paired phone that sends
   valid reports in a loop writes one log line per message.
2. If `LiveRunner::stop` runs twice on a streaming epoch, it writes `final` and `liveview.stopped` twice. This
   pre-dates CR5: `streaming` is not reset, as assumption 3 records. It is harmless, but the recipe's "the `final=true`
   line = the last window" assumes one line per stop.

## Lessons for the plans
- A row about reconnects should list the failure path: a drop, then retries that fail, then an open. C7(b) gave only
  the direct path, so a collector that overwrote its pending close passed. Rule of thumb for "each X followed by Y"
  measurements: the fixture includes an intermediate X that is not followed by Y.

## Probe declaration
- File touched by a probe: `apps/desktop/src/phone/__tests__/zz_review_scratch.test.tsx`, created twice, run and
  deleted each time. `git status --short` was empty afterwards.
- No production file was edited. No database or app state was touched.
- Build outputs refreshed by the checks: `target/camera-sidecar/stub`, and the gitignored stub helper copied to
  `apps/desktop/src-tauri/binaries/`.

## Write perimeter
This handoff; the plan file's Tracker line and Review log; `docs/implementation/backlog_corrections/CR5_live_measurements.md`
(new). No narrative: the narrative is written only on approval. No commits.
