---
plan: NE20_retirement
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-22
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# NE20 — Retirement: review r1

**Gate:** the Tracker line read `IMPLEMENTED`, and checkpoint `af347737` is in `git log`. Passed. The tree was clean apart
from the runner's commits of the handoff and prompt, which are docs only, so the code tree is `af347737`.

**Write perimeter of this session:**
- `docs/implementation/plans/NE20_retirement.md` (the Tracker line and a Review log entry)
- `docs/implementation/backlog.md` (one appended entry)
- `docs/implementation/narratives/NE20_retirement.md` (new)
- this handoff

No production or test file was touched. No probes were made (flow §4: no mutation regime). No database or state was
touched outside the test temp directories.

## Verified correct

**Perimeter.** `git show --stat af347737` lists exactly the 37 paths the handoff declares. Each path outside the plan's
Files list is disclosed under Deviations and needed by a task or amendment:
- `core/error.rs`: the A11 variant.
- `integrations/{session_switch.rs, session_delete.rs}`: wiring for A7.
- `integrations/photo_files.rs`: the Move photos guard (Task 4).
- `research-tool/accept.rs`: A1 applied to its scratch app.
- the Tauri DTO and bindings: the fields A11 adds.

Files listed but left unchanged are also declared.

**Checks (reviewer run, one command at a time):**

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::ne20_retirement::` | 12/12 |
| `cargo test -p psm-testkit --test suite native::ne12_source::` | 15/15 |
| `cargo test -p psm-core --lib ne20` | 8/8 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` | clean |
| `npx vitest run src/features/settings` | 490/490 |

The implementer's full-suite stamp stands. Its first-run red was the known camera-sidecar "Bad file descriptor" load
family (backlog NE10, SC1), and those files were re-run green. The `u4_accept` regression came from the default flip,
was fixed in `accept.rs` and re-run green.

**Production, by reading:**

*The predicate and the start-up.*
- `services::develop::editing_needed` is one predicate. `capture_one_shown` now calls it, so Health follows the same rule
  (A4). An unreadable photo count keeps Capture One in the path.
- The open-time snapshot `App.editing_needed` gates four callers (A3, A12): the open-time start-up thread, `App::startup`,
  Health's re-run of the start-up, and Take the camera back's step 5. The start-up log line is written once.

*Checks made live, at each call:*
- `EditingEventsDispatcher` ignores provider events.
- `MirrorTag::run` returns `Ok` (done, not retried) with no provider call (A8).
- `SessionsService::activate`/`deactivate` only move the filing target for a native session, or for any session while
  Capture One is not needed (A7).
- Bring-back's `sync_folder` runs only for a Capture One session while Capture One is needed (A5). Move photos' sync
  follows the same check.
- Native photos never queue a colour tag at all (`enqueue_mirror_tag`'s `is_native`, MC-ND14 §3).

*Capture roots (A6, MC-ND14 §6).*
- `arrival::capture_roots` returns [app-owned, Capture One], deduplicated by canonical path.
- While Capture One is not needed, the Capture One root is listed only while a session that is not cleared has a RAW
  under it (`raws_kept_under`).
- The Capture One root comes from `<data>/capture_one_root`, written after each successful inspection, else from the
  document formula. The provider is never asked for it.
- Every root is scanned, and each one gets a watcher. Attribution takes the deepest matching root.

*While Capture One is not needed (A2):*
- The camera runtime's root is the app-owned root, created if missing.
- Staging is `<root>/.incoming/sdk-<run>`, so the ledger's rename stays on one volume.
- `.duplicates`, the free-space check and new remote item folders use the app-owned root.
- Existing folders stay in the root that holds them (`root_holding`, H2).
- Session delete accepts a RAW under any root of the list.

*Settings.*
- `capture.root` is checked in `SettingsSetContext` before anything is saved (A11). The data-directory and not-writable
  cases both return `capture_root_refused` with their sentences. The write probe is removed.
- The DTO adds `capture` and `effective_capture_root`.
- The UI makes one `saveSettings({capture:{root}})`, shows the refusal inline and carries the next-launch note.

*Default source (N18, A1).* `DevelopSettings::default()` is native. The pre-NE20 `TestApp` constructors write
`capture_one`. `without_editing()` writes no `development` key, creates no Capture One document, and sets `fail_all`.

**Tests, row by row.** Each one observes the row's outcome at the row's boundary and would fail on a wrong outcome:

| Row | What the test checks |
|---|---|
| C1 | Four unit rows on the real function, plus the store-level pin/unpin flip. |
| C2(a) | The fake's op list is never cleared, so any start-up, switch ensure or Health re-run records `editor_info`, `launch`, `set_hook` or `document_info`. A retried or failed colour-tag job keeps the `until` from finishing. The shop holds 3 media and the publish is Done. Limit: note 1. |
| C2(b) | No `is_capture_one_code` item in the Health report. |
| C-DEF | No `development` key in the file, `native` read back, a native photo, 1 media, no ops. |
| C3(a) | The folder is absent before the delivery and created under the chosen root. The canonical `raw_path` is inside that root. |
| C3(b) | The exact list `[app, c1]`, an unchanged photo count, an unchanged path and hash. Limit: note 3. |
| C3(c) | The exact list `[app]`. |
| C3(d) | Source `capture_one` in the old session; no start-up op even after a Health read (A12). |
| C4(a) | No colour-tag op and no `mirror_tag` job. |
| C5(a) | The existing suite files are unchanged except the A1(b) edit to `ne12_source.rs`. |
| C5(b) | `document_info` recorded, a render issued, a Capture One Health item. |
| C6(a) | DOM: the path shown, exactly one save with the exact payload, the refusal text in an alert, the path unchanged. |
| C6(b) | Code, sentence and stored file for all three cases. |
| C7(a) | A filed delivery that was not taken in is taken in by the open-time scan after `kill_and_restart`, with no ops. |

**Hard constraints H1–H8 hold.**
- H1: publishing still goes through `confirm_as_shown`.
- H2: no RAW is moved; folders stay in their root; the only write is the probe file in a user-chosen folder.
- H4: covered by C7(a).
- H5: unchanged.
- H6: unchanged.
- H7: no new device- or app-specific concept in core beyond NE4's `DevelopSource`. The H7 grep (`objc2_core_image`,
  `objc2_vision`, `CIRAW`, `VNGenerate`) is empty.
- H8: the rules live in services and integrations; the Tauri command only maps the DTO.

The guide pages were updated for capture roots, `editing_needed` and H3.

**Assumptions.** None contradicts the book.
- Assumption 1 (the remembered root is kept in a file, not the `settings` table) is a storage detail.
- Assumption 3 (the app-owned root applies only while Capture One is not needed) follows amendment A2 word for word.
  It is narrower than MC-ND14 §6, which is a plan-versus-book gap, not an implementer defect: see note 2 and the lessons.
- The rest are within the Delegated choices.

All of them are given to the owner in the narrative.

## Findings
None blocking (flow §5 B1–B4).

## Notes written to backlog
These are under "NE20_retirement reviewer r1" in `docs/implementation/backlog.md`.

1. **The fake hides calls under `fail_all`.** `FakeCaptureOneScripting::check_id` returns before the op is pushed. So
   with `fail_all` (and no open document), `sync_folder`, `set_captures`, `set_current_collection`, `find_image`,
   `set_color_tag`, `process`, `save`, `apply_style`, `ensure_recipe`, `recipe_exists` and `get_captures` are never
   recorded. C2(a) therefore cannot fail on an ungated bring-back or Move photos `sync_folder`, which A5 meant it to
   observe. The production code was read and is gated correctly, so no wrong outcome reaches a user and this is not B2.
   The fix is to record the op before `check_id` in the fake.
2. **The app-owned root is used only while Capture One is not needed (A2).** The book's MC-ND14 §6 says it
   unconditionally. While an older unpinned Capture One photo keeps Capture One needed, a new native session's folder
   and its direct-camera deliveries go to `<document>/Capture`. That is the same folder on a default install, but a
   different one when the Capture One document or the Capture folder has been changed. In that case Settings' line "New
   sessions' folders … go here" is not true. Nothing is lost.
3. **C3(b) does not open the Original.** It observes "still in the session view, RAW path and hash unchanged", but
   opening the old photo's Original is not checked.
4. **Leaving a session under tether.** `deactivate` asks the source of Unassigned, not of the session being left. With
   the tether adapter, setting `native` and a Capture One session active, tethered shots keep filing into the left
   session's folder. This is out of scope by the plan's Tethering note.
5. **Cost of the root check.** `raws_kept_under` runs one query per session. That is fine at today's library size.

For the orchestrator: the implementer proposed a new Capture One sentence for `CLAUDE.md` (implementer handoff, "Proposed
`CLAUDE.md` sentence"). `CLAUDE.md` is the owner's file, so the sentence still has to be put to the owner.

## Lessons for the plans
- **`fail_all` hides calls.** A row that proves "the provider receives no call" with `fail_all` has to know that the
  fake's `check_id` drops the call before it is recorded. Either the fixture records first, or the row names an
  observable for each call it means to exclude (A5's bring-back sync was routed into C2(a) and cannot be seen there).
- **A2 narrowed the book's §6.** It limited the app-owned root to the state where Capture One is not needed. The plan
  has no row for "native session while Capture One is still needed", and the book's §6 reads unconditionally. Fold
  A2's reading into MC-ND14 §6, or plan a per-session-source filing root. The owner is likely to be in that state for a
  while: unpublished older photos are unpinned.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The two readings the owner may want to change are in the narrative's "Choices made for you": cleared items still
counting, and new sessions going to the Capture One folder while Capture One is needed. Each comes with the sentence to
say. Neither needs an answer for this phase to stand.
