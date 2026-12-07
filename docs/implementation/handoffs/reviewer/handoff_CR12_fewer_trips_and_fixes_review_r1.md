---
plan: CR12_fewer_trips_and_fixes
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# CR12 — Fewer trips and the day's fixes: review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Five notes went to the backlog.

**Gate.** The tracker said `IMPLEMENTED`. All five unit checkpoints (`698d96df`, `3f641853`, `01c6ee90`, `7d9763c0`,
`c999d6e6`) and the close (`0e653f6a`) are in `git log`. Gate passed.

## Verified correct

### Perimeter
`git show --stat` of each checkpoint matches the handoff's "Files changed" exactly. `74e44934`, between U4 and U5, is
the orchestrator's one-line STATUS commit. `crates/testkit/src/test_app.rs` was listed as "if missing" and was not
needed.

### Checks (the plan's Review mode, each run once, one at a time)
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr12_sync:: cr12_fixes:: cr12_freezes::` | 32 passed, 0 failed |
| `tools/sidecar/build.sh --stub --test` | 2/2 ctest; `cr12_c11a`, `cr12_c11b`, `cr12_c11c`, `cr12_c15a` all OK |
| `cd apps/desktop && npx vitest run src/phone src/features/settings` | 69 files / 544 passed |
| `npm run typecheck` | clean |

The implementer's full-gate stamp (workspace tests, clippy, fmt, `npm test` 199/1447) stands; nothing contradicts it.
The worktree was clean before and after (no probe files, no production edits).

### Review mode's reading checks
- **Reading rule (SY1).** Every answer that carries a session reads `rev` before it builds the view.
  - `routes.rs` `with_session` covers `/current`, `/retake`, `/move`, `/classify`, `/delete`, `/capture`,
    `/composition` and `/composition/reset`.
  - `session` (`GET`) reads `feed.rev()` first too.
  - `rev` is read `SeqCst` and grows `SeqCst`.
- **One file call per picture (SY6).** `phone_view::image` makes one `metadata` of the served file. PH6c's `is_file`
  is folded into it (`adjusted_preview_path` set and the metadata `is_file`).
- **No other wait (DF2).** `session_switch` takes A10's ticket, then claims the filing target in order. Only when the
  target was claimed does `CAPTURE_TARGET_ORDER.run(… activate/deactivate)` move to the `capture-one-switch` thread.
  Tethered and remote paths stay inline. The Capture One steps and their order are unchanged.
- **Earlier tests.** Changed earlier tests: those the plan lists, construction-only `p01`, and six declared deviations
  (backlog note 5). I read each one; the asserted outcome is unchanged in all six.

### Per unit (production read first, then the row's test)
- **U1.**
  - **SY1.** The seed is `max(1, now_ms) × 1000` from `AppHandles.clock` (C1(b) proves it with the App's clock).
  - **SY2.**
    - A view that fails to build after the action leaves `session` out, with status 200.
    - Refusals keep exactly `{error: {code, message}}` with `no-store` (C3(d) checks the key sets).
    - `adapter.rs` now records the exposure in the ledger before `apply_live`, so the binding's `SessionChanged`
      comes first. Every `CaptureExposed` still reaches the hub (the `apply_live` call moved into the exposure
      branch).
    - C3(c) fails if the order is reversed: no `session` message would come before `capture`.
  - **SY4.**
    - The five `CacheRule`s match §5's table row for row.
    - `Versioned` applies only when `v` equals the served file's current token.
    - The ETag is `"<len>-<modified ms>"`, with 304 and an empty body on a match.
  - **SY5.** The conditional `UPDATE … last_seen_at < at − 60000` uses a strict `<`: T+60 s writes nothing, T+61 s
    writes. C5(a) fails if every picture writes; C5(b) fails if nothing writes.
  - **SY6.** `ms=` is on both `phone.request` emitters (`routes.rs` `log`, the ws upgrade refusal).
- **U2 (`SessionSync`).**
  - It implements SY3 rules 1–5.
  - The one addition is `covered`: a view without `rev` records what it covers, so an older Mac's view ends the
    "one more read" instead of looping. This is consistent with rule 1 ("leaves `shown` as it was").
  - Refusals: `act` re-throws and `refused()` asks for one read, as before CR12. `camera_not_connected` and `Unpaired`
    keep their earlier no-read behaviour.
  - PH9.5a end (a) now ends on `view.rev ≥ afterRev`; the answer's own session counts.
  - C7–C9 can fail: C7(a) answers out of order, C8(b) counts exactly 2 reads, C8(c)/C9(a) expect zero reads.
  - All four `exampleUrl` callers pass the version (C10(a)).
- **U3.**
  - **DF1.**
    - `reach` is a non-blocking connect bounded by `poll`, with `EINTR` retried and `SO_ERROR` read.
    - The errno table is DF1's.
    - Only `direct-ip:` endpoints are probed (22 with SSH, else 15740).
    - When unreachable, `connect.unreachable` is logged and there is no SDK call (C11(b) asserts the stub's message is
      absent).
  - **DF2.**
    - In the claimed (camera-independent) branch, `activate`/`deactivate` already turn a Capture One failure into
      `editor_not_following` and return `Ok`. So moving that branch to a thread loses nothing the person saw before.
    - The commands now use `h.clock` instead of `SystemClock`; in the app that clock is the system clock.
  - **DF3.**
    - Only `media_readback` → `Error::NotFound` means `ProductGone`; a missing shop link is still a retried failure.
    - The three reasons are counted per slot.
    - The block stores the session's `published_seq`. A blocked item is skipped while that is unchanged, and a new
      publish lifts the block (and clears `verify_after`).
    - Any other read error keeps `VERIFY_RETRY`.
    - The block survives a relaunch (C13(b) reads `media_readback` counts across `kill_and_restart`).
  - **DF5.**
    - `filed_delivery_size(canonical) == len` → accepted at once, and the pending entry is removed.
    - C14(a) ticks at the same monotonic time; C14(b) keeps the 1 s look for a hand-written file.
- **U4 (DF4).**
  - The same rule at every hop: a gap counts in the window of the frame that ends it. That holds in C++ `LiveStats`
    (`prev_new_at_ms_` survives `clear`), the hub's and the viewer's `FrameGaps` (the viewer keeps its last write
    across the window swap) and the phone's collector.
  - `05_working.md` documents it.
  - C15(a), C16(a)/(b), C17(a)/(b) assert the exact numbers.
- **U5 (CP5a).**
  - There is one `compare-results` row, own result first. Both columns render `PresetPreview` with `result={false}`.
  - The own result follows a drag's draft through `onShown`. The effect's dependencies are primitives, so it causes no
    render loop.
  - The CSS removes the compared column's padding and border.
  - C18(a)–(c) assert exactly the row's outcome.

### Assumptions (flow §6)
None contradicts the book. Those the owner may want to know about are in the narrative. One is worth stating here:
`example_version` hashes the template id and the file name, not the file's modification time. That is safe because both
example writers use `copy_example` (a new uuid name each time), and the guide's change-impact table records the
coupling.

### Hard constraints H1–H8
- **H1.** DF3 only reads the shop, and less often; nothing is written.
- **H2.** No RAW is modified; DF5 only accepts earlier, and a block keeps files.
- **H3.** No pixel work was added.
- **H4.** A block and its lifting are persisted. An early accept removes the pending entry.
- **H5.** Capture One is driven only through the existing provider.
- **H6.** Retention runs only with commerce.
- **H7.** The new core strings and columns are generic (`product_gone`, `images_missing`). The Shopify wording of the
  health text is the existing §6 text.
- **H8.** DF2 moved the switch logic out of the Tauri commands into `psm_integrations::session_switch`. The phone
  routes stay thin.
- **No live services.** C11 stays on loopback, and P57's case now injects the probe instead of sending a packet to
  192.0.2.5.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
These are in `docs/implementation/backlog_corrections/CR12_fewer_trips_and_fixes.md`, the file the plan names. The
prompt named `docs/implementation/backlog.md`; this is the same mismatch the CR11 review recorded.
1. **C12(c)'s test reads "last folder" too early.** It reads it the moment T's folder first appears, so it relies on
   A10's unchanged ordering. Route: the next phase that touches `CAPTURE_TARGET_ORDER`.
2. **The phone's own capture skips its answer's session.** It does not go through `SessionSync.act`, so one read per
   shutter press remains. Route: CR13/CR14.
3. **`blocked_missing` is not in the master plan.** It is a third retention column beyond §4.13/DF3. Route: the
   coordinator absorbs it into the master plan.
4. **DF4's `-` wording does not match the log.** DF4 says `-` "with fewer than two frames", but every hop counts a gap
   in the window of the frame that ends it, so a one-frame window shows a number. Route: the coordinator adds one
   sentence to DF4.
5. **Plan lesson: six earlier tests changed beyond the plan's list.** They are timing tests and exact-message tests
   that DF2, DF5 and SY2 move. Route: the planner checks for such tests when listing "Earlier tests expected to
   change".

### Lessons for the plans
- A plan that changes *when* something happens should list the earlier tests that time it. Here DF2 changed when a
  command returns and DF5 when a photo row appears.
- The corrections review prompt template should name `backlog_corrections/<phase>.md`.

## Write perimeter
- `docs/implementation/plans/CR12_fewer_trips_and_fixes.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_corrections/CR12_fewer_trips_and_fixes.md` (new).
- `docs/implementation/narratives/CR12_fewer_trips_and_fixes.md` (new).
- This handoff.

No production or test file was edited, and nothing was probed. The sidecar build rewrote the ignored stub binary
under `apps/desktop/src-tauri/binaries/`. There are no archgraph deltas and no commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
