---
phase: NE12_native_source
title: Native as a development source — the setting, sessions and photos stamped, native arrival and previews without the editing provider, switching a session, Develop natively, and the framing rules of a source change
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED; L1–L21 folded in Amendments v2 by the orchestrator; owner card 1 open, built on the ratified literal rule; no new round)
implementer: default
depends_on: [NE8_adjust_actions]
---
# NE12 — Native as a source (book `10M` MC-ND14 §1–§5, MC-ND13 §1, §7 (source rows); `10K` ND11, ND12, MC-ND4)

**Tracker:** APPROVED (2026-12-21, opus; re-review r2: R1-F1 resolved, the C2(a) provider clause now watches a native import arrival with the fake Capture One answering and fails when the same arrival is Capture One-sourced (reviewer re-checked); `ne12_source::` 15/15, clippy, fmt, typecheck green; one new backlog note)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE8_adjust_actions.md` reads APPROVED.)

## Goal
A session can be native: its photos are developed by the app's engine at arrival (purpose `arrival_develop`), their
Adjusted preview is the native one, their framing is measured in the native source frame, and nothing in their arrival
or preview path calls the editing provider. The setting defaults to `capture_one`; nothing changes for the owner until
a session is made native on purpose.
**Not here:** outputs, export and publish of native photos (NE13: until then a native photo's export is refused with a
plain reason); the screens for the switch (NE15: this phase ships the commands); the readiness report (NE14);
retirement (NE20).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3–§4.8, §5 PC-1, PC-2, PC-4 · book `10M`
**MC-ND14**, **MC-ND13 §1, §7**, MC-ND9 §4, MC-ND15 §1 · book `10K` ND11, ND12, MC-ND4, §What the photographer gets 1 ·
book `10D` MC-27 (fingerprint, `needs_review`), `10G` §4 (framing at placement) · book `05A` MC-2 ·
`crates/core/src/services/arrival.rs`, `previews.rs`, `template_placement.rs` (`arrival_framing`),
`crates/core/src/services/editing_events.rs`, `crates/core/src/domain/composition.rs` (`FrameSource`, `Fingerprint`),
`crates/core/src/mechanisms/composition.rs` (`fingerprint_compatible`, `review_reason`, `refit_rect`),
`crates/core/src/services/sessions.rs`, `crates/core/src/services/health.rs`.

## Files expected to change
`crates/core/src/domain/composition.rs` (`FrameSource::Native`; the native fingerprint members),
`crates/core/src/mechanisms/composition.rs` (`fingerprint_compatible` for native; `source_switch_outcome`),
`crates/core/src/domain/session.rs`, `crates/core/src/services/{sessions.rs, arrival.rs, previews.rs, develop.rs,
template_placement.rs, review.rs, health.rs, editing_events.rs, export.rs}`, `crates/core/src/error.rs` (append
`CaptureOneNeeded`), `crates/core/src/ports/{store.rs, develop.rs}`, `crates/infra/src/sqlite/{ensure.rs, store.rs,
develop.rs}` (`sessions.development_source`), `crates/integrations/src/develop/jobs.rs`,
`apps/desktop/src-tauri/src/commands/develop.rs` (`session_source_set`, `develop_natively`),
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/{bindings.ts, develop.ts}`,
`apps/desktop/src/lib/query/readGuard.ts`, `crates/integrations/src/phone/wire.rs` (`error_code`: `capture_one_needed`),
`crates/testkit/src/fake_capture_one.rs` (`fail_all`), `crates/testkit/tests/suite/native/{mod.rs, ne12_source.rs}`,
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::composition::source_switch_outcome(origin, stored_geometry, old_frame, new_frame) -> SwitchOutcome`
(MC-ND13 §7 rows 2–3) and `fingerprint_compatible` for native fingerprints.

## Tasks (in order)
1. `sessions.development_source` (ensure step): stamped from `development.source` when a session is created; existing
   sessions read `capture_one`. A photo's `photo_develop.source` = its session's at arrival; an Unassigned arrival takes
   the setting's value at that moment; move and copy keep the photo's source (MC-ND14 §1).
2. Native arrival: after the row and placement, one `develop_native` job at purpose `arrival_develop` (and
   `analyse_native`); no hook wait, no style, no provider render, no colour tag (MC-ND14 §3). The photo's Adjusted
   preview path is the native preview; the existing "waiting for the editor" preview state is never entered.
3. Framing at arrival: the composition's frame is the engine's `raw_info` oriented native size with
   `FrameSource::Native`; the native fingerprint = `{native, frame size, raw_decoder, lens_correction: on,
   perspective: null}` (MC-ND13 §1, §7).
4. `session_source_set(session_id, source)`: every photo of the session that is not `pinned` takes the source; framings
   by `source_switch_outcome` (MC-ND13 §7 rows 2–3); pinned photos keep theirs; a photo switched to native queues its
   develop; one switched to Capture One follows today's path. `develop_natively(photo_ids)`: the same for chosen
   photos, pinned ones included, as a person's action on each (retouch: MC-ND9 §4).
5. A Capture One photo's render that needs the provider while it is absent fails with `capture_one_needed`
   (MC-ND14 §4); it is never developed natively by itself.
6. Health: the Capture One entries are shown only while some photo that is not pinned is Capture One-sourced
   (MC-ND14 §5).
7. Shadow previews (NE4) are made only for Capture One-sourced photos; a native photo's own preview replaces them.
8. Guide: sources; change-impact row "a new provider call in arrival or preview must skip native photos".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE12·C1(a) | `SessionService::create`, then the store | setting `native`; setting `capture_one`; the key missing from `settings.json` | the session's source is `native`; `capture_one`; `capture_one` | MC-ND14 §1, M-ND14 |
| NE12·C1(b) | arrival | a native session while the setting has since become `capture_one` | the photo's source is `native` (its session's) | MC-ND14 §1, 10K ND11 |
| NE12·C1(c) | arrival into Unassigned | setting `native`, then `capture_one`, one arrival under each | sources `native`, then `capture_one` | MC-ND14 §1, R-N13 |
| NE12·C1(d) | `ReviewService` move and `copy_photos` | a native photo moved into, and copied into, a Capture One session | both keep `native` | MC-ND14 §1, M-ND14 |
| NE12·C2(a) | native arrival + `tick`, the fake Capture One's operation list (reset after the session is selected) | one RAW; the fake provider set to `fail_all` | the photo has its native preview as the Adjusted preview; the lane request's purpose was `arrival_develop`; the provider's operation list is empty | MC-ND14 §3, M-ND14, M-ND7 |
| NE12·C2(b) | same | the provider's hook event for that RAW arrives anyway | ignored for a native photo: no `raw_state` change, no job | MC-ND14 §3, MC-ND9 §5 |
| NE12·C3(a) | native arrival on a template shot | a `SyntheticScene` RAW of 3000 × 2000 | the composition's frame is 3000 × 2000, `frame_source = native`, state `ok`, the rect = the shot's preset framing as 10G §4 computes it on that frame | MC-ND13 §1, 10G §4 |
| NE12·C4(a) | `session_source_set` to native | photos: (1) default origin; (2) user origin, Capture One geometry at defaults and equal frame size; (3) user origin, Capture One rotation 1.5°; (4) user origin, different frame size | (1) default carried or re-made per the table; (2) carried over, state unchanged; (3) and (4) `needs_review` (`geometry`) | MC-ND13 §7, M-ND13 |
| NE12·C4(b) | same | a session holding a `pinned` photo and two unpinned ones | the unpinned ones become `native` and get a develop job; the pinned one keeps `capture_one`, its composition, hash and outputs untouched | MC-ND14 §2, M-ND14 |
| NE12·C4(c) | same, back to Capture One | a native unpinned photo | its source is `capture_one` and its Adjusted preview follows the provider's path again | MC-ND14 §2 |
| NE12·C5(a) | `develop_natively` | a `pinned` Capture One photo in a session with a ready link | source `native`; `retouch_gen` + 1; that session's `change_seq` + 1 (dirty); it stays `pinned`, re-resolved on its pins | MC-ND14 §2, MC-ND9 §4, M-ND14 |
| NE12·C6(a) | a Capture One photo's output render with the provider failing | export of a Capture One session | the export's result for that photo carries `capture_one_needed`; no native develop job was created for it | MC-ND14 §4 |
| NE12·C7(a) | Health report | all photos native or pinned; then one unpinned Capture One photo arrives | no Capture One entry; then the entry appears | MC-ND14 §5 |
| NE12·C8(a) | arrival in the default configuration (setting untouched) | a Capture One session's arrival, preview, export and publish | the existing suites for them pass with their test files unchanged; the photo's Adjusted preview is the provider's; the only lane requests are at `background` (the shadow preview) | 10K ND12 |

## Delegated choices (decide the smallest option; record under Assumptions)
- For C4(a)(1): whether a default-origin framing is recomputed or carried when the frame size is equal (the table allows
  "carried over" only for the defaults-and-equal-size row; otherwise re-made).
- What a native photo's export says until NE13 ("Native outputs arrive with the next update"; replaced in NE13).
- How "Capture One's stored geometry at defaults" is read (the existing fingerprint's `geometry`).

## Manual try-out (owner; about 6 minutes; the switch gets a screen in NE15)
1. Quit the app. In `settings.json` add `"development": {"source": "native"}`. Start the app.
2. Create a **new** session and shoot or import two photos. Capture One may be closed.
3. The photos appear developed within a couple of seconds, already framed by the template, with the pill reading
   "Native". No "Waiting for Capture One".
4. Open an older session: it still reads "Capture One" and behaves as before.
5. Do not export the new session yet (next phase). Remove the setting line again if you want to return to today's
   behaviour for new sessions.

## Guide files
`docs/guide/02_architecture.md` (§Native development: sources per session and photo),
`docs/guide/04_change_impact.md` (rows: "a provider call in arrival / preview", "a new session-creating path").

## Notes
- Session selection's capture-folder routing through the provider is tethering, not development, and stays as it is
  until NE20; C2(a) therefore records provider operations from after the session is selected.
- Projection: MC-ND14's enumerated rows against C1–C5 (a missing combination is a finding); every provider call site
  in arrival and previews (`grep -n "editing\." crates/core/src/services/{arrival,previews,editing_events}.rs`).
- The decoder-change row of MC-ND13 §7 is NE14's (Re-develop); the perspective row is NE16's.

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE12_native_source_projection_r0.md` (L1–L21, owner card 1). Every proposed routing
is accepted unless stated otherwise; the binding wording:

- **Card 1 (open with the owner).** Until the owner answers, "equal frame size" in MC-ND13 §7 is read **literally, as
  ratified**: the Capture One fingerprint's `frame_w × frame_h` equals the native frame's integers exactly. This is the
  safe reading (a mismatch asks for review; nothing is silently kept). The comparison lives in **one** named function,
  `mechanisms::composition::switch_frames_equal(c1: (u32,u32), native: (u32,u32)) -> bool`, used by every switch
  outcome (both directions, L12), so the owner's answer is a one-function correction. Fixtures must be unambiguous
  under both readings: C4(a)(2) exact equal sizes; C4(a)(4) a different aspect (e.g. 3000 × 2000 against 2000 × 2000).
- **L1 (mixed-source RAWs).** Every per-RAW Capture One path acts only on the RAW's Capture One-sourced rows. A RAW
  with none gets no `render_preview` job, no preview request, no hook handling and no frame adoption.
  `complete_preview` and `adopt_frame` write only Capture One-sourced rows, and the file they delete is read from a
  Capture One-sourced row. New row **NE12·C2(c)**: boundary `PreviewService` completion; input a RAW with a native
  photo and a Capture One copy of it in another session, the copy's preview completes; outcome the native photo's
  Adjusted preview path, thumbnail path and composition are byte-identical before and after. Trace MC-ND14 §3, M-ND14.
- **L2 (Option A).** The photo read model serves `photo_develop.preview_path` / `thumbnail_path` as the Adjusted
  preview and thumbnail when the photo's source is `native`; `photos.adjusted_preview_path` / `thumbnail_path` stay
  Capture One's files only and `develop_get`'s `capture_one_preview` reports only those. C2(a)'s outcome reads
  `store.photo(id).adjusted_preview_path == develop row preview_path` (and thumbnail likewise) through the read model.
- **L3.** A native photo's `develop_native` rows are queued and served whatever `development.shadow_previews` says
  (that switch governs only Capture One photos' background previews, PC-2). C2(a)'s fixture sets
  `development.shadow_previews = false`.
- **L4.** Stamping happens inside the single store write: `StoreTx::insert_session` takes the source (read from the
  live setting by its callers, or held by the store as `set_new_photo_look` does; implementer's choice). Add
  `crates/core/src/services/items.rs` to Files. C1(a) is asserted through **both** `SessionService::create` and the
  new-item path.
- **L5.** A native photo skips the Capture One follow (`photo_arrived`, `arrival_noted`) and never queues a mirror tag:
  one guard where the mirror tag is queued covers arrival, review, undo and keep-published (10K MC-ND4 "never wait on
  Capture One"; MC-ND14 §3 "no colour tag"). Add `crates/integrations/src/editing/capture_one/follow.rs` and
  `crates/core/src/services/history.rs` to Files. C2(a) uses an **import** arrival with `follow_capture` set; its scope:
  no provider op naming the RAW or its variant, and no `process:`, `apply_style:`, `set_color_tag:`, `sync_folder:`,
  `set_current_collection:` op, recorded from after the session is selected.
- **L6.** *Absent* = `EditorWait::Unavailable` (not running, document not open, launch deferred, -600). When that wait
  expires on an output render, the run fails with the code `capture_one_needed` (this replaces only the Unavailable
  expiry sentence). NotLoaded and Busy keep today's texts and timings. `fail_all` makes every script fail with the
  -600 "application isn't running" error (Unavailable class). C6(a)'s outcome: the export run's recorded failure
  reason is `capture_one_needed` and the `ExportProgress` `Failed` event carries it, after the wait (the test drives
  the clock); no `develop_native` job exists for the photo. It is "the run", not "that photo". Previews of Capture One
  photos keep today's deferral in NE12.
- **L7.** The hidden codes are `hooks_compiled`, `hooks`, `hooks_not_installed`, `recipes`, `recipe_missing`,
  `editor_not_installed`, `editor_not_pro`, `automation_denied`, `editor_not_running`, `style_not_found`,
  `editor_not_following`, `variant_not_found` and the `document*` codes; tethering codes (`capture_folder_not_set` and
  the like) stay. The filter applies at report time. Orchestrator reading of MC-ND14 §5 for the empty library: the
  entries are hidden only when **no unpinned Capture One photo exists and `development.source` is `native`**, so a
  default install (and `p24`/`p04`'s empty-library assertions) still show Capture One. C7(a)'s fixture sets the
  setting to `native` and checks the code `recipes`.
- **L8.** C4(a)(1) splits into **(1a)** default origin, Capture One geometry at defaults, equal frame → carried, rect
  unchanged, state `ok`; and **(1b)** default origin, rotation 1.5° → default re-made =
  `default_rect(kind, shape, orientation, native frame)`, state `ok`. The first Delegated choice is deleted. "Default
  origin" means a photo framed without presets (template shots with active presets store `origin = user`).
- **L10.** The switch outcome is applied per photo when the switched photo's develop starts (where `raw_info` is read),
  with the frame adoption. A composition without a fingerprint is framed as at arrival (`first_rect` / the pending
  path). `needs_review` keeps the rect and stores the native fingerprint (as `adopt_frame_one`'s incompatible branch).
  C4(a) asserts after `tick`.
- **L11.** For `frame_source = native` the `geometry` JSON holds `{rawDecoder, lensCorrection}` (perspective null until
  NE16). In NE12 two native fingerprints are compared only by `fingerprint_compatible`'s unit tests.
- **L12 (orchestrator reading).** Native → Capture One applies MC-ND13 §7's source rows symmetrically when Capture One's
  first preview is observed for the switched photo: Capture One's geometry at defaults and `switch_frames_equal` →
  carried; otherwise default re-made (`origin = default`) or `needs_review` (`geometry`) (`origin = user`). C4(c) adds
  that outcome for a user-origin photo with an equal frame and defaults (carried, state unchanged).
- **L13.** On a source change the new source's retouch counter is first raised to at least the old one's
  (`max(photo_develop.retouch_gen, raw_state.retouch_gen)`), then bumped. C5(a)'s fixture has
  `raw_state.retouch_gen = 2` and asserts `photo_develop.retouch_gen = 3`.
- **L14.** Develops queued by a switch and by Develop natively use the `background` purpose; a copy of a native photo
  queues its own develop at `arrival_develop`. C1(d)'s outcome adds: the native copy gets its own native preview. Also
  add the reverse: a Capture One photo copied into a native session stays `capture_one`.
- **L15.** The lane purpose is observed on the `develop_native` job row's `lane_purpose` payload (C2(a), C8(a)). C8(a)'s
  stems: `p06_live_previews`, `p09_local_export`, `p29_master_and_output_render`, the `p65_*` stem, and the publish
  stems; proof: `git diff` of those test files is empty and the closing gate passes.
- **L16.** C2(b)'s input is `HookEvent::VariantAdjusted` for the RAW; outcome `raw_state.adjusted_gen` and
  `retouch_gen` unchanged, no `jobs` row added, no `change_seq` move.
- **L17–L20 (delegated, with these limits).** L17: the column default `capture_one` applies to every row including
  Unassigned, and it is never read for Unassigned. L18: a native photo's export and publish are refused at run start,
  before any provider call. L19: a native arrival with `NoEngine` gets no preview, Health `engine` explains it, and it
  never falls back to Capture One. L20: "geometry at defaults" = rotation 0, both keystones 0, flip `none`;
  `keystone_amount` is ignored.
- **L21.** Files adds `crates/core/src/services/items.rs`, `crates/integrations/src/editing/capture_one/follow.rs`,
  `crates/core/src/services/history.rs` (and the existing `template_placement.rs` entry covers its mirror-tag site).

## Review log

### 2026-12-21 · implement r1 (opus — the prompt named actor `codex`; this session ran on Claude Opus 5.5)
**Built.** `sessions.development_source` (added by `ensure_develop_tables`; index `photo_develop_source`), stamped in
`StoreTx::insert_session` from the store's held value (`SqliteStore::set_new_session_source`, set by
`DevelopService::set_settings`), so `SessionService::create` and `ItemsService::create_local` stamp alike. A photo
row's source is its session's at `insert_photo_develop` (Unassigned: the setting's; a copy: the original's). Native
arrival: `analyse_native` + `develop_native` at `arrival_develop` whatever `shadow_previews` says, no `render_preview`
for a RAW without a Capture One photo, no follow (`ArrivalService::accept`), no mirror tag (guard in
`enqueue_mirror_tag`). Every per-RAW Capture One path in `store.rs` acts on Capture One-sourced rows only (L1). Read
model (`PHOTO_COLUMNS`) serves the develop row's preview/thumbnail for native photos (L2). Native frame: adopted at the
develop start (`shadow_start` → `Store::adopt_native_frame`), `Fingerprint.native = {rawDecoder, lensCorrection}`;
MC-ND13 §7's source rows in `mechanisms/composition.rs` (`switch_frames_equal`, `geometry_at_defaults`,
`source_switch_outcome`), both directions (L10, L12). `DevelopService::set_session_source` / `develop_natively` and the
commands `session_source_set`, `develop_natively` (bindings, TS wrappers, read guard). Export: native runs refused at
start (L18); an `Unavailable` wait expiring fails the run with `capture_one_needed` (`ExportProgress.reason`, new
`Error::CaptureOneNeeded`, publish maps it). Health filter (`CAPTURE_ONE_CODES`, `set_capture_one_shown`). Fake
Capture One `fail_all` (-600). Guide 02 and 04 updated.
**Assumptions.** (1) The native fingerprint is stored as an optional `native` member of `Fingerprint` (serde default),
so every `Fingerprint { … }` literal gained `native: None`. (2) A session switch is not a person's action: it raises
`retouch_gen` to the RAW's (L13) but bumps only `adjusted_gen`; Develop natively bumps both and `change_seq`. (3) To
Capture One a switched photo gets a `render_preview` and its mirror tag (main/condition); `raw_state` is not written.
(4) The native frame is adopted only when the composition is not native already (a decoder change is NE14's).
(5) Health: photos without a develop row count as needing Capture One; the predicate is asked only when the setting is
native. (6) Develop natively records no undo step (history announces the change). (7) `session_source_set` refuses
Unassigned (`invalid_value`) and answers the number of photos switched. (8) A native photo's recipe change queues its
develop (`background`) whatever the shadow switch says (L3), including its first automatic resolve.
**Deviations.** Files outside the plan's list, all compiler- or gate-required: `domain/composition.rs`, `error.rs`,
`events.rs` (`ExportProgress.reason`), `phone/wire.rs` (409 `capture_one_needed`), `services/{health,publish,previews,
quick_pictures}.rs`, `integrations/lib.rs` (Health wiring, one `native: None`), `ports/store.rs`; test files with only a
`native: None` added (`cr7`, `cr8`, `cr10`, `cr20`, `cr25`, `t2`, `t3`, `t4`, `lv10`, `illustrator/ic4`); `cr32` gains
one ALLOWED row (Health's "any photo still needs Capture One"); `p01` lists the new column; desktop `ne_tests.rs`
NE8·C5(a) drains the native photo's own queued develop before its "nothing saved" baseline (L3 makes a native photo's
first resolve queue it). `items.rs`, `history.rs`, `follow.rs`, `template_placement.rs` needed no change (stamping is in
`insert_session`; the mirror-tag guard and the follow skip cover their sites). C8's stems are unchanged (`git diff` empty).

### 2026-12-21 · review r1 (opus): CHANGES_REQUESTED
**Checked.** Gate: the Tracker line read IMPLEMENTED; `df47e9c5` exists. Perimeter: `git show --stat df47e9c5` = the 43 paths
the handoff declares (the over-list files are disclosed and needed to compile; C8 stems untouched). Checks run by the reviewer
on `df47e9c5` + the runner's doc commits: `native::ne12_source::` 15/15, `psm-core --lib` 350/350 (the 3 `ne12_tests`),
`psm-desktop --lib ne_tests` 18/18, clippy `-D warnings` clean, fmt clean, `npm run typecheck` clean, vitest on
`src/lib/query` + `src/services` 29/29. The implementer's full-suite stamp stands (environmental failures re-run green).
**Verified correct.** Stamping in `insert_session` (both creation paths), Unassigned takes the held setting, copy/move
keep the source, the copy of a native photo queues its own develop at `arrival_develop` (C1). Every per-RAW Capture One
path in `store.rs` (`adjusted_event`, `complete_preview`, `adopt_frame_tx`, `raw_preview_state`, `preview_states_where`,
`ensure_initial_generation`, `set_missing_preview_paths`, `render_preview` at insert) filters to Capture One-sourced rows
(L1); the read model (`PHOTO_COLUMNS`, session list cover/missing count) serves the develop row's files (L2); the
follow skip and the `enqueue_mirror_tag` guard (L5). Native frame adoption at develop start and MC-ND13 §7 rows in
`source_switch_outcome` / `switch_frames_equal` (one function, literal), both directions (L10, L12); L20 defaults.
`set_session_source` skips pinned rows after PC-1 creates every row (published photos are pinned, PC-1), so a published
photo changes source only through `develop_natively`; `develop_natively` raises then bumps `retouch_gen`, touches the
session, re-resolves pinned rows on their pins (L13, C5). Export: native run refused before any provider call (L18);
Unavailable expiry → `capture_one_needed` on the run and the `Failed` event; publish maps it (L6, C6). Health filter at
report time, shown unless setting native and no unpinned Capture One photo (L7, C7). Every criterion test other than
C2(a)'s provider clause observes its row's outcome at its boundary and would fail on the wrong outcome (read-through).
H1–H8 hold (commands thin, no RAW write, no external write, no UI automation). Assumptions 1–9: none contradicts the book
(session switch not a retouch is unobservable for publish because published photos are pinned).
**Findings.** R1-F1 (B2, route: production): C2(a)'s third outcome "the provider's operation list is empty" cannot fail.
Under `fail_all` the fake answers `is_running` false, so the adapter reaches no scripting call, and `find_image`,
`apply_style`, `set_color_tag` fail in `check_id` before recording. Reviewer probe (temporary test, reverted, checksum
identical): the same import arrival **Capture One-sourced**, classified Main, with `fail_all` → `ops = []`; with `fail_all`
off → `sync_folder:…/N1` + 10 × `find_image:…/A.ARW`; native with `fail_all` off → `ops = []` (production correct).
Authority: flow.md §5 B2; plan C2(a) + Amendments L5; `master_plan_native.md` §4 (`fail_all`: "every script fails; calls
are still recorded"); M-ND14. Correction: make the op-list clause able to see a call. Either the fake records every call
it receives under `fail_all` and lets the adapter reach it (scripts fail with -600), or C2(a) checks L5's op scope for
the native arrival with the fake running, keeping the `fail_all` arrival for "completes with the native preview". Check
once that the clause fails when the arrival is Capture One-sourced. Files: `crates/testkit/tests/suite/native/ne12_source.rs`,
`crates/testkit/src/fake_capture_one.rs` (then re-run C6(a), which uses `fail_all`).
**Notes** (backlog): four, see `backlog.md` NE12 r1.
**Probe declaration.** One file touched and restored: `crates/testkit/tests/suite/native/ne12_source.rs` (appended probe
test, `git checkout`, `shasum -c` OK). No production file touched; no DB or state outside test temp dirs.

### 2026-12-21 · fix r2 (opus, fix 1)
**R1-F1 resolved** by the correction's second route (test file only; the fake is unchanged, so `fail_all` and C6(a) are
untouched). C2(a) now has two arrivals in the native session `N1`: (1) with the fake Capture One running and answering,
an **import** arrival of `B`, classified Main and ticked five times at 15 s, recorded from after the session is selected
(L5's scope via `capture_one_work`), asserted empty; (2) the existing `fail_all` arrival of `A`, which asserts the native
preview as the Adjusted preview and thumbnail through the read model, `arrival_develop` on every `develop_native` row and
`capture_one_preview = None`. The vacuous op-list assertion under `fail_all` is removed. **One-off check** (temporary probe
test appended, run, then the file restored from a copy taken before it): the same helper on a Capture One-sourced
session recorded `sync_folder:…/N1`, 3 × `find_image:…/B.ARW`, `find_image_in_folder:…`, `process_started:B:PSM Preview`,
`process:B:PSM Preview` (twice), so the clause fails on the wrong outcome. Checks, one at a time: fmt clean,
`native::ne12_source::` 15/15, clippy `-D warnings` clean, `npm run typecheck` clean. No full suite (no shared code
changed). Backlog notes not touched (not the fix's task).

### 2026-12-21 · re-review r2 (opus): APPROVED_WITH_NOTES
**Perimeter.** `git show --stat 2b78f60f`: `crates/testkit/tests/suite/native/ne12_source.rs` (the finding's allowed file) and
this plan file (Tracker line, Review log). Nothing else; `fake_capture_one.rs` unchanged, so `fail_all` and C6(a) are as
reviewed in r1. HEAD after the checkpoint adds only the runner's fix handoff and re-review prompt.
**R1-F1: resolved** as the correction's second route. `provider_work_of_an_arrival` selects the session, clears the op
list, imports `B`, classifies it Main, ticks 5 × 15 s and returns `capture_one_work` (L5's scope: ops naming the RAW, its
file name or variant, and every `process:`/`process_started:`/`apply_style:`/`set_color_tag:`/`sync_folder:`/
`set_current_collection:` op). The fake answers normally, so a call would be recorded. The `fail_all` arrival keeps the
read-model, `arrival_develop` and `capture_one_preview = None` outcomes; the vacuous clause is gone. **Reviewer check by
changed input** (temporary test appended, run, `git checkout`, `shasum -c` OK): the same helper on a Capture One-sourced
`N1` returned `sync_folder:…/N1`, 3 × `find_image:…/B.ARW`, `find_image_in_folder`, `process_started:B:PSM Preview`,
`process:B:PSM Preview`, then `find_image`/`find_image_in_folder`/`process_started`/`process` again: the clause fails on
the wrong outcome.
**Checks** (one at a time, on HEAD `6ecb6b61`): `native::ne12_source::` 15/15; clippy `-D warnings` clean; fmt clean;
`npm run typecheck` clean. No full suite (test file only; the implementer's stamp stands).
**Triage.** No blocking item remains; nothing to triage.
**Notes** (backlog, NE12 r2): one. Settled areas from r1 not re-verified.
