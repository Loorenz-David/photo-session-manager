---
plan: NE12_native_source
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus
---
# Review: NE12 Native as a source, round 1

**Verdict: CHANGES_REQUESTED.** One blocking finding (B2). It is in the proof only: the production behaviour is correct.
The fix touches the NE12 test file and the fake Capture One. No production file is involved.

## Gate
- The Tracker line read `IMPLEMENTED`.
- Checkpoint `df47e9c5` exists.

## Verified correct
**Perimeter.** `git show --stat df47e9c5` lists 43 paths, exactly the handoff's declared files. The files outside the
plan's list are disclosed and needed to compile. No C8 stem file is touched: `p06`, `p09`, `p29`, `p65_*`, `p13`, `p14`,
`p15`, `p30`, `p62`, `p64`, `p69`, `h3`, `h4`, `a10`.

**Checks.** The reviewer ran these once, one at a time, on `df47e9c5` plus the runner's doc commits:

| Check | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::ne12_source::` | 15/15 |
| `cargo test -p psm-core --lib` | 350/350, including the 3 `ne12_tests` |
| `cargo test -p psm-desktop --lib ne_tests` | 18/18 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` | clean |
| vitest on `src/lib/query` and `src/services` | 29/29 |

The implementer's full-suite stamp stands. Its environmental failures were re-run alone and passed.

**Per row (production read first, then the test):**
- **C1(a)–(d) (stamping).**
  - `StoreTx::insert_session` stamps the store's held `development.source` in the creating write, so `SessionService::create` and `ItemsService::create_local` stamp alike.
  - `insert_photo_develop` → `session_source_of_photo` gives a photo its session's source, and the held setting in Unassigned.
  - A copy keeps the original's source. A move keeps its row.
  - A native copy queues its own `analyse_native` and `develop_native` at `arrival_develop`.
  - The tests go through the real service paths and read the store. The C1(a) test removes the key and restarts.
- **C2(b) (hook ignored).** `adjusted_event` returns early for a RAW with no Capture One-sourced photo. The test asserts `raw_state` generations, job count and `change_seq`.
- **C2(c) (L1).** Each per-RAW Capture One path in `store.rs` acts on Capture One-sourced rows only:
  - `complete_preview` (its prior file read, its write and the ids it announces);
  - `adopt_frame_tx` (Capture One frames; the camera frame still goes to all rows);
  - `raw_preview_state`, `preview_states_where`, `ensure_initial_generation`, `set_missing_preview_paths`;
  - the `render_preview` job at insert.

  The test snapshots the native photo's read model, composition and develop paths before and after the copy's render.
- **L2 (read model).** `PHOTO_COLUMNS` and the session list's cover and missing count serve the develop row's files for native photos. `develop_get`'s `capture_one_preview` reads the stored column.
- **L5.** The follow is skipped in `ArrivalService::accept`. `enqueue_mirror_tag` is guarded. A probe confirmed both, with Capture One running: a native arrival classified Main produced no op and no `render_preview` or `mirror_tag` job.
- **C3(a).** `adopt_native_frame` runs at the develop start: `raw_info` size, `FrameSource::Native`, and the native fingerprint `{rawDecoder, lensCorrection}` (L11). The test compares against `arrival_framing` on 3000 × 2000.
- **C4(a)–(c) (switch).**
  - `source_switch_outcome` implements MC-ND13 §7 rows 2–3.
  - Every switch outcome, in both directions (L12), asks the one function `switch_frames_equal`, read literally (card 1).
  - "Geometry at defaults" follows L20 (`keystone_amount` is ignored).
  - The unit tests cover every geometry and origin pair. The behaviour test covers (1a), (1b), (2), (3) and (4) after `tick`.
  - `set_session_source` first creates every row (PC-1), then skips pinned ones. An older published photo is `pinned` (PC-1), so MC-ND14 §2's "published only through Develop natively" holds.
  - C4(b) asserts the pinned photo's read model, composition, hash and outputs. C4(c) asserts Capture One's preview again and an equal-frame user framing carried.
- **C5(a).** `develop_natively` re-resolves on the pins, raises then bumps `retouch_gen` (L13) and touches the session. The test asserts 2 → 3, `change_seq + 1`, dirty, still pinned with the same pin revisions, and a `background` develop.
- **C6(a).**
  - A native run is refused at start, before any provider call (L18).
  - An `Unavailable` wait expiring fails the run with `capture_one_needed`, on the job error and on the `Failed` event's new `reason`. NotLoaded and Busy keep their texts (L6).
  - Publish maps the reason to `Error::CaptureOneNeeded`. The phone answers 409.
  - The test drives the clock past the wait.
- **C7(a).** The Health filter is applied at report time. Entries are hidden only when the setting is native and no unpinned Capture One photo exists (L7). The test checks `recipes`.
- **C8(a).** The default configuration queues shadow previews at `background` only, and Capture One's preview is the Adjusted preview. The stems are unchanged and green in the gate.

**Hard constraints H1–H8.** All hold.
- The new commands are thin wrappers over `DevelopService` (H8).
- No RAW is written or moved (H2). Nothing is written to an external platform (H1). No UI automation (H5).
- `capture_one` as a source value and the `capture_one_needed` code are the book's ratified names (MC-ND14), not adapter identifiers (H7).

**Assumptions 1–9.** None contradicts the book. Assumption 2 (a session switch is not a retouch) cannot be observed for publish today, because published photos are pinned and a switch skips them. Backlog note 4 records it.

## Findings

### R1-F1: C2(a)'s "provider's operation list is empty" cannot fail (B2)
- **route:** production (the implementer owns the behaviour tests; flow.md has no tester).
- **What is wrong.**
  - Under `fail_all` the fake answers `is_running` with "no". The adapter then stops before any scripting call.
  - Separately, `find_image`, `apply_style` and `set_color_tag` fail in `check_id` before they push their op.
  - So the op list stays empty whether or not a native photo triggers Capture One work. MC-ND14 §3's central promise is therefore unguarded: no follow, no render, no colour tag for a native photo.
  - The read-model, lane-purpose and `capture_one_preview` assertions in the same test do not cover this either. With `fail_all` a stray `render_preview` never completes, and a stray follow or mirror tag leaves no trace that the test reads.
- **Evidence.** A reviewer probe: a temporary test appended to `ne12_source.rs`, then reverted (`git checkout`, `shasum -c` OK). It ran the C2(a) arrival, classified the photo Main, and ticked:

  | Source | `fail_all` | ops (L5 scope) |
  |---|---|---|
  | `capture_one` | on | `[]` (the wrong outcome is invisible) |
  | `capture_one` | off | `sync_folder:…/N1`, then 10 × `find_image:…/A.ARW` |
  | `native` | off | `[]`, jobs: `original_preview`, `hash`, `analyse_native`, `develop_native` (production correct) |
- **Authority.**
  - flow.md §5 B2.
  - Plan row NE12·C2(a) with Amendments v2 L5 (scope: no provider op naming the RAW or variant, and no `process:` / `apply_style:` / `set_color_tag:` / `sync_folder:` / `set_current_collection:` op).
  - `master_plan_native.md` §4: `fail_all` means "every script fails; **calls are still recorded**".
  - 10M M-ND14: "the provider receives no call".
- **Correction.** Make the op-list clause able to see a call. Two ways:
  - The fake records every call it receives under `fail_all` and lets the adapter reach it: scripts fail with -600 instead of `is_running` stopping the adapter first.
  - Or C2(a) checks L5's op scope on the native arrival with the fake running normally, and keeps the `fail_all` arrival for "completes with its native preview".

  Either way, check once by hand that the clause fails when the same arrival is Capture One-sourced (for example, run it with the setting `capture_one`). That is a one-off check, not a new test.
- **Files the fix may touch.**
  - `crates/testkit/tests/suite/native/ne12_source.rs`
  - `crates/testkit/src/fake_capture_one.rs`. If `fail_all`'s behaviour changes, re-run C6(a), which also uses it.

## Notes written to backlog
These are under "NE12_native_source reviewer r1" in `docs/implementation/backlog.md`:
1. Unassigned is recognised by a literal `1` in two new places. Use `UNASSIGNED_SESSION`.
2. Planning accuracy: these Files-list entries did not change:
   - `domain/session.rs`, `services/{sessions,review,editing_events,template_placement,items,history}.rs`;
   - `capture_one/follow.rs`, `integrations/src/develop/jobs.rs`.
3. NE6 notes carried here:
   - note 3 (undo leaves a native photo stale) looks answered by `Queue::of`;
   - note 5 (a copy of a photo with no develop row gets no look) is not touched, so it carries to NE14.
4. A session switch raises `retouch_gen` but does not bump it. L13 says "raised, then bumped". This is not observable while published photos are pinned. It carries to NE13.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 `UNASSIGNED_SESSION` | NE12 fix (optional) or NE15 |
| 2 Files-list accuracy | planner, no phase |
| 3 NE6 note 5 | NE14 |
| 4 switch retouch bump | NE13 |

## Lessons for the plans
A fault switch on a fake ("fails every call") must keep the calls **reachable and recorded**. If the adapter's own gate (`is_running`) or a pre-check rejects a call before the fake records it, an "operation list is empty" outcome is satisfied by construction. Rows that assert the absence of provider calls should be paired with a provider that would answer, or the fault must sit after the recording point. This is the same rule for NE13's export and publish rows under M-ND7.

## Probe declaration
- **Files touched:** one, `crates/testkit/tests/suite/native/ne12_source.rs`. A probe test was appended three times with different inputs, then removed with `git checkout`. `shasum -c` confirms the file is byte-identical to the checkpoint.
- **Production files:** none touched.
- **Database or state:** none outside the tests' temporary directories.

## Write perimeter
- `docs/implementation/plans/NE12_native_source.md`: the Tracker line and the Review log entry.
- `docs/implementation/backlog.md`: one appended entry.
- This handoff.

There is no narrative, because the verdict is not an approval.

## ⚠ OWNER DECISIONS REQUIRED (0)
None new. Card 1 from the projection ("equal frame size" in MC-ND13 §7) is still open with the owner. It is built on the literal reading in one function, `switch_frames_equal`.
