---
phase: NE12_native_source
title: Native as a development source — the setting, sessions and photos stamped, native arrival and previews without the editing provider, switching a session, Develop natively, and the framing rules of a source change
difficulty: high
projection: yes
implementer: default
depends_on: [NE8_adjust_actions]
---
# NE12 — Native as a source (book `10M` MC-ND14 §1–§5, MC-ND13 §1, §7 (source rows); `10K` ND11, ND12, MC-ND4)

**Tracker:** NOT_STARTED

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

## Review log
