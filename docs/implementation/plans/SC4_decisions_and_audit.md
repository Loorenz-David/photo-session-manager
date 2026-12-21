---
phase: SC4_decisions_and_audit
title: Decisions and pixels — the cached decision file and its key, the zone, the per-column shift, the contact shadow, the audit that drops a clean-up, and the clean-up stage inside every render
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED, no owner cards; L1–L19, F1–F9 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [SC3_finders_and_methods]
---
# SC4 — Decisions and the audit (book `10M` MC-SR10 §1–§6; R-N6; `10L` SRS2–SRS4, SRS6, SR17, MC-SR4; M-SR3, M-SR4, M-SR11; amended N14)

**Tracker:** APPROVED (2026-12-21, opus — review r1 APPROVED_WITH_NOTES; handoff `handoffs/reviewer/handoff_SC4_decisions_and_audit_review_r1.md`)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC3_finders_and_methods.md` reads APPROVED.)

## Goal
Rollers are removed in a photo's rendering: decisions are computed once and cached under their key; pixels are made at
every render from the decisions, inside the zone only; the piece is moved down by the measured gap without resampling;
the contact shadow is added; and the audit proves nothing outside the zone changed, or the clean-up is dropped.
**Not here:** evening and set extension (SC5); which photos are cleaned, the jobs' triggers, pinning and the status
list beyond `outside_zone` and `no_method` (SC6: in this phase the test enables clean-up on a photo directly); the
screens (SC9).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3–§4.6, **§5 PC-3, PC-5, PC-6** · book `10M`
**MC-SR10**, MC-SR9 §4, §6–§7, MC-ND10 §1, MC-ND11 §3, MC-ND15 §3–§4 · book `10L` SRS2, SRS3, SRS4, SRS6, MC-SR4 ·
`crates/integrations/src/develop/{mod.rs, jobs.rs, render.rs}`, `crates/infra/src/imaging/studio/` (SC2, SC3),
`crates/core/src/ports/develop.rs` (`develop` → `finish`), `crates/infra/src/media_store.rs` (`DerivedFiles`).

## Files expected to change
`crates/core/src/mechanisms/studio_cleanup.rs` (`decision_key`, `zone`, `gap_per_foot`, `column_shift`, `audit`),
`crates/core/src/domain/studio.rs` (`Decisions`, `PhotoCleanup`, `CleanupStatus`, `CheckReason`),
`crates/core/src/services/{studio.rs, develop.rs}` (the render key's `cleanup`), `crates/core/src/ports/studio.rs`,
`crates/infra/src/imaging/studio/{pixels.rs, audit.rs}` (new), `crates/infra/src/sqlite/{ensure.rs, studio.rs}`
(`photo_cleanup` decision columns), `crates/infra/src/media_store.rs`, `crates/integrations/src/develop/{jobs.rs,
render.rs, mod.rs}`, `crates/integrations/src/studio/mod.rs`, `apps/desktop/src-tauri/src/commands/studio.rs`
(`cleanup_get`), `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/{bindings.ts, studio.ts}`,
`apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}`,
`crates/testkit/tests/suite/native/{mod.rs, sc4_decisions.rs}`, `docs/guide/02_architecture.md`,
`docs/guide/03_rules_and_principles.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::{decision_key, zone, gap_per_foot, column_shift}`; in infra
`imaging::studio::pixels::{shift_piece, contact_shadow}` and `audit::audit`.

## Tasks (in order)
1. `decision_key` (§1): SHA-256 of the canonical object with exactly the listed members (evening and the wide plate are
   members already; SC5 gives them values other than off / null). The per-shot plate id and its analysis key stay
   members and are always null in the first build (N14, 10L SR17).
2. The `studio_cleanup` job for a photo (lane purpose `studio_cleanup`, durable): registration (SC2) → finders, merge,
   gate, acceptance (SC3) → method per accepted region → `gap_per_foot` (the accepted roller region's height in pixels
   at that foot) → `column_shift` → contact shadow parameters (from the set's calibration; none stored yet → density 0)
   → the zone → status and reasons → the decision file `derived/<pk2>/<pk>/cleanup-<key12>.json` (+ mask files) and
   `photo_cleanup` (`decision_key`, `result_hash` = SHA-256 of the decision file, `found`, `methods`, `status`,
   `reasons`, `plate_id`, `wide_plate_id`, `calibration_rev`, `engine`). A decision file that exists for the key is
   reused, never recomputed.
3. The render key's `cleanup` = `result_hash` when clean-up applies and the status is not dropped by the audit, else
   `"off"` (MC-ND10 §1).
4. Pixels at every render (§2, PC-5): `develop` (the photo's own resolved white balance, exposure and develop controls)
   → inside the zone only: rebuild regions; shift; contact shadow → `finish`. No plate is developed here (N14: no
   plate method; the wide plate developed with **the same** values fills past the edge in SC11). For previews the decisions are scaled to the render's size; the shift is in whole
   full-resolution pixels and scaled for a preview. Seeds from the render key.
5. The zone (§3) and the piece (Subject mask minus roller regions).
6. The shift (§4): columns move down by `s(c)`, values copied exactly; the strip the piece leaves is rebuilt like a
   roller region; only for `role == roller`.
7. The audit (§6) on the full-resolution result of the after-arrival run and of every output render: (i) and (ii); a
   failure marks the photo `check` (`outside_zone`), sets the effective clean-up to `"off"`, and the clean-up-off
   render is used everywhere for that photo.
8. PC-3: with nothing accepted (and evening and set extension off) the render performs no pixel operation and is
   byte-identical to clean-up off.
9. `cleanup_get(photo_id) -> CleanupView` (status, reasons, found regions with finder, confidence and method, as
   fractions of the source frame; the summary counts). Guide; rule "clean-up writes only through the zone".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC4·C1(a) | `decision_key` (unit) | each member changed in turn (analysis key, plate id, plate analysis key, wide plate id, a roller kind's revision, calibration revision, set revision, a finder version, a method version, a registration threshold, the texture threshold, a mark, effective evening, the shot's preset) | 14 keys, each different from the base and from each other | MC-SR10 §1 |
| SC4·C1(b) | `TestApp`: a cleaned photo, then `look_save` and an exposure change on the photo | — | `decision_key`, the decision file (name, bytes, modification time) and the fake analysis's call count are unchanged; the photo's cleaned preview changes with the exposure (the rebuilt floor is brighter by the same factor as the floor beside it, ≤ 1 %) | MC-SR10 §1–§2, M-SR11 |
| SC4·C2(a) | `TestApp` output render (the fake engine; scenes on a plain floor, no plate: one roller kind; two kinds) | each scene, clean-up applied | in each output: no pixel of roller colour remains in the roller regions; the audit passes; `status = applied`; `methods` lists `surround@1` per region | MC-SR10 §2, §6, M-SR11, M-SR3, 10L SR17 |
| SC4·C2(b) | same | a scene with no roller | `status = none_found`; the output is byte-identical to the same photo's output with clean-up off | MC-SR9 §4, PC-3, M-SR10 |
| SC4·C2(c) | same | rollers on a textured floor (the surround method unavailable) | the roller regions equal the clean-up-off render; the piece is not shifted; `status = check` with `no_method` | MC-SR9 §6, 10L SR17 |
| SC4·C3(a) | `column_shift` (unit) | feet at columns 100 and 300 with gaps 20 and 30 px | `s(100) = 20`, `s(200) = 25`, `s(300) = 30`, `s(50) = 20`, `s(400) = 30`; all whole numbers | MC-SR10 §4 |
| SC4·C3(b) | `shift_piece` + the audit's check (ii), on a full-resolution frame | a piece with a per-pixel unique pattern on two rollers of different heights | every pixel of the shifted piece equals the source pixel at `(x, y − s(x))` bit for bit; the gap left between the piece's lowest row and the floor line is ≤ 2 px at each foot | MC-SR10 §4, §6, M-SR4 |
| SC4·C3(c) | same | a removable kind whose role is not `roller` (constructed in the test) | no shift and no contact shadow are applied | MC-SR9 §7 |
| SC4·C4(a) | `contact_shadow` (unit) | density 0.3, radius 12 px, one contact point | the floor pixel at the contact point is multiplied by 0.7 (≤ 1e-4); at 3 radii by more than 0.99; no pixel of the piece changes | MC-SR10 §5, 10L SR6 |
| SC4·C5(a) | `audit` (unit) + `TestApp` | a cleaned result with one pixel changed outside the zone, planted through a test method that writes outside its region | the audit fails; the photo is `check` with `outside_zone`; its preview and output equal the clean-up-off render byte for byte; the render key's `cleanup` is `"off"` | MC-SR10 §6, M-SR11, M-SR3 |
| SC4·C5(b) | `audit` | a result whose shifted piece has one pixel altered | fails on check (ii) | MC-SR10 §6 |
| SC4·C6(a) | `zone` (unit) | a 2560-wide analysis frame, one roller region, the piece's lowest row at y = 1500, largest gap 30 px, feet spanning x 800…1700 | the zone = the region dilated by 26 px ∪ the band y 1500…1556 over x 800…1700; nothing else (evening and set extension off) | MC-SR10 §3, 10L SRS4 |
| SC4·C7(a) | the engine requests of one cleaned photo's preview and output render (C2(a)'s scene; the set has a wide plate; no framing past the edge) | — | the fake engine receives no develop request for any plate (N14: the plate-with-the-same-values row moved to SC11·C3(d)) | MC-SR10 §2, 10L SR17 |
| SC4·C7(b) | preview and output of one cleaned photo | — | both use the same decision file; no finder, registration or analysis runs during either render (their call counts stay) | MC-ND11 §3, MC-SR10 §1 |
| SC4·C8(a) | Tauri command `cleanup_get` | the two-roller scene | `status = applied`; two found regions each with finder, confidence and method; the summary counts 2 rollers | 10L §What the photographer gets 4 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The decision file's layout (one JSON plus PNG masks) and how regions are scaled between analysis and render sizes.
- How the strip above the shifted piece is rebuilt when no method is available (the piece is then not shifted and
  the reason is `no_method`).
- Where the full-resolution audit's clean-up-off render comes from (the same `develop` frame before the zone writes: one
  16-bit copy, within MC-ND15 §4).

## Manual try-out (owner; about 2 minutes; nothing on screen yet)
1. `cargo test -p psm-testkit --test suite -- native::sc4_decisions::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: decisions vs pixels, the zone, the audit),
`docs/guide/03_rules_and_principles.md` (rule: content changes only inside the zone, proven by the audit on every output).

## Notes
- Projection: MC-SR10's member list against C1(a) (a member without a key row is a finding); PC-3 against C2(b); memory
  of the output path with the audit's extra copy against MC-ND15 §4 and IP11.
- M-SR4's "0 floating pieces" is the owner's judgement on real shots (SC9 try-out); C3(b) guards the arithmetic.
- The contact shadow has no calibration until SC7; density 0 means the multiplication is skipped (no pixel operation).
- N14 (2026-12-20): C2(a) uses the surround method only; C2(c) added (a textured floor gives `no_method`, the trigger of
  the anticipated per-shot plate); C7(a) no longer develops a plate (its old check is SC11·C3(d)).

## Orchestrator note (2026-12-20, owner N16, R55; binds this plan)
10L SR18 / 10M MC-SR9 §8: rollers are removed in any scene (hand-held, close-ups, other objects); the photographer
keeps roller-coloured things out of shot. A photo whose Subject mask is **untrusted** still gets its found roller
regions rebuilt (`surround`), but the location gate, the shift and the contact shadow do not run, Subject and
Background layers are not applied, and the status gains `mask_untrusted` (Check clean-up).
Apply §8 in the decisions: with `mask_untrusted`, no shift and no contact shadow; the audit protects what lies
outside the roller regions; add one row for it.

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_SC4_decisions_and_audit_projection_r0.md` (L1–L19, F1–F9; no owner cards).
Every proposed routing is accepted; the binding wording:

- **L1 (N16 row).** New row **SC4·C3(d)**: boundary `TestApp` output; input a close-up on a plain floor whose Subject mask
  touches two frame sides, one violet roller under it; outcome `status = check`, `reasons = [mask_untrusted]`; no
  roller-colour pixel remains in the roller region; every output pixel outside the accepted roller regions dilated by
  1 % equals the clean-up-off output (no shift, no contact shadow); the render key's `cleanup` = `result_hash`. Trace
  MC-SR9 §8, R55. Task 5 gains: with `mask_untrusted`, zone = the accepted regions dilated by 1 % only (no band), and the
  audit runs check (i) only.
- **L2.** `mask_untrusted` is a Check clean-up reason (N16, MC-SR9 §8): `CheckReason::MaskUntrusted` is appended (master
  plan §4.3 updated in this commit; SC6's list already carries it by its orchestrator note). MC-SR12 §2's closed list
  gets the same line at the owner's next ratification (backlog).
- **L3.** `decision_key` also takes the mask-trust thresholds `studio.mask.{untrusted_sides, min_coverage}`, and the
  set of roller kinds (not only their revisions). C1(a) gains the members "a mask-trust threshold" and "a roller kind
  added": 16 keys, each different from the base and from each other.
- **L4 (SC4 interim rule).** Clean-up applies = the photo is native ∧ a `photo_cleanup` row exists ∧ `enabled = 1`
  (classification and preset are SC6's). Capture One shadow previews are always `"off"`. The `studio_cleanup` job makes
  decisions only for a photo with such a row; otherwise it runs registration only, as SC2 does. One `StudioStore`
  method, `cleanup_enable(photo_id, set_id, on)` (SC6's `cleanup_set_enabled` calls it later); tests reach it through
  `TestApp`'s store. "Clean-up off" in C2(b) and C5(a) = the same photo rendered after setting it off.
- **L5.** The effective clean-up is read inside the develop resolve, so the stored render key carries it. When the job
  commits decisions, or an audit drops them, the photo is re-resolved; a changed key moves `adjusted_gen` only (never
  `retouch_gen`, never dirty: MC-SR11 §6) and queues `develop_native`.
- **L6.** Job order: decide → full-resolution pixel run + audit (on the lane thread, calling the engine's `develop`
  directly; `render_now` refuses the lane thread) → write the decision file with its **final** status → write the row.
  An audit failure at output time: the row becomes `check` + `outside_zone` (the decision file is left as it is); the
  stored render key becomes `"off"`; this output is made from the uncleaned frame and named with the `"off"` render
  key; later renders use `"off"`.
- **L7 (delegated).** The lane reads the request's `photo_id` → `photo_cleanup.decision_key` → `cleanup-<key12>.json`,
  and uses it only when the file's SHA-256 equals the spec's `studio_cleanup`; on a mismatch the render fails (a durable
  request retries).
- **L8.** `RemovableRole::SetMark` is added as a reserved value, never stored (master plan §4.3). C3(c) is re-anchored on
  `gap_per_foot` (unit): a `SetMark` region gives no foot, so `column_shift` gives s ≡ 0 and there is no contact point.
- **L9.** C6(a): two roller regions with foot points at x 800 and x 1700; square dilation (as SC3's `Ring::of`); 1 % =
  `ceil` (26 at 2560); ranges inclusive: rows 1500 ..= 1556, columns 800 ..= 1700.
- **L10.** `gap_per_foot` is the region's pixel count in the foot's column, in analysis pixels. `column_shift` takes
  full-resolution foot columns and gaps (scaled by full width ÷ analysis width before interpolation) and rounds half
  away from zero after it. C3(a) is in full-resolution units.
- **L11.** The floor line = the piece's lowest row at the foot column in the same scene without rollers (SC3's
  `table(None)`).
- **L12.** `TestApp` can replace the build's methods list. C5(a) uses a method named `surround`, `version` 99, that
  rebuilds its region and also writes one pixel outside it. Files adds `crates/testkit/src/*`.
- **L13.** C7(b) at observable boundaries: across both renders the `FakeAnalysis` call count, the
  `plate_registrations` row (`at`), the decision file (bytes, mtime) and `photo_cleanup.updated_at` are unchanged, and
  both render keys carry the same `result_hash`.
- **L14.** C1(b): after `look_save` and the exposure change, the photo's `studio_cleanup` job is queued again and `tick`
  runs; the key, the file (name, bytes, mtime) and the analysis call count are unchanged, and the preview follows the
  exposure (mean over the rebuilt region vs the floor beside it, within 1 %).
- **L15.** The audit's uncleaned copy exists only between `develop` and `finish`: before `finish` one of the two frames
  is dropped (the copy when the audit passes, the cleaned frame when it fails), so `finish` holds the same buffers as
  with clean-up off and `estimate_peak_bytes` stays true. With nothing to apply, no copy is made (PC-3).
- **L16.** C7(a) also asserts `status = applied` with the wide plate present.
- **L17.** Files adds `apps/desktop/src-tauri/src/ne_tests.rs`, `crates/infra/src/imaging/studio/mod.rs`,
  `crates/testkit/src/{test_app.rs, fake_develop.rs}`, `crates/core/src/domain/develop.rs` (if the spec or request
  changes), and the tests `p01_storage_identity` and `cr32_query_plans` (new `photo_cleanup` columns).
- **L18 (delegated).** `develop_changed {photo_id}` also invalidates `qk.cleanup(id)`; no new event.
- **L19 (assigned to SC4).** MC-SR9 §8's "Subject and Background layers are not applied" for an untrusted mask lands in
  SC4's render path: the mask input is withheld when the photo's decisions say `mask_untrusted`. C3(d) adds: a Subject
  layer with exposure +1 on that photo leaves the output equal to the same photo without the layer.
- **F1–F9 (delegated as proposed).** F1: the preview (`shadow_start`), output (`output_start`), `resolve`'s stored key
  and `interactive_spec` use the effective clean-up; Match to reference stays `"off"`. F2: no `DEVELOP_ENGINE_VERSION`
  bump. F3: `CleanupView.found` = accepted regions, each `{x, y, w, h}` in fractions of the source frame with `finders`,
  `confidence`, `method`; summary `{rollers, rebuilt, unresolved}`; C8(a) asserts `rollers = 2`. F4: `audit`'s result
  names the failed check. F5: the seed = the first 8 bytes of the render key's SHA-256. F6: roller hues far from red;
  scenes 1280 × 800; "roller colour" = inside the kind's hue window. F7: status inline by MC-SR12 §1's first-match rule
  (SC6 extracts `status_of`). F8: the shot's preset = the placed slot's container `presets.cleanup`, absent →
  `CleanupPreset::default()`. F9: the full-resolution run is inside the `studio_cleanup` job on the lane step (purpose
  `studio_cleanup`), admitted by `estimate_peak_bytes`.

## Review log

### 2026-12-21 — implement r1 (opus)
**Built.** The decision key (`mechanisms::studio_cleanup::decision_key` over `DecisionKeyInputs`, 16 members with
L3's mask trust and kind set) and the decisions in the `studio_cleanup` job (`integrations/studio::decide_photo`,
after SC2's registration, only for a native photo whose `photo_cleanup` row is enabled, L4): analysis rendition and
Subject mask stored once (`analysis-<key12>.png` beside `mask-subject-<key12>.png`), finders → merge → gate →
acceptance (marks included) → `choose_method` per region → `gap_per_foot` → `column_shift` (full resolution, L10) →
the strip's method → the zone → status (F7) → the after-arrival full-resolution run with the audit (L6, F9) → the
decision file `cleanup-<key12>.json` (one JSON `Decisions`) → the row (`cleanup_decided`: eleven new `photo_cleanup`
columns). A file that exists for the key is reused. The render key's `cleanup` is `PhotoCleanup::effective`, read in
every resolve, `shadow_start`, `output_start` and `interactive_spec` (L5, F1); the job re-resolves the photo through a
new `DevelopJobHooks::refresh`. The pixels at every render (`DevelopRuntime::render_with_cleanup`, L7: decision file
checked against the spec's hash; L19: mask withheld when untrusted): `pixels.rs` `apply_decisions` (regions, then
`shift_piece` with the strip rebuilt, then `contact_shadow`, density 0 skipped), seeded by the render key (F5); PC-3
when nothing writes pixels. The audit (`audit.rs`, checks (i) and (ii), F4) on every output; a failure finishes the
uncleaned frame, marks the row `check` + `outside_zone`, re-resolves (key `cleanup` → `"off"`) and `NativeOutputs`
names the file with the `"off"` key (L6, L15). `cleanup_get` (Tauri, F3) with `qk.cleanup`, invalidated by
`develop_changed` (L18). Guide 02 §Studio clean-up, 03 rule, 04 row.
**Assumptions.** See the handoff (decision-file layout, band and strip definitions, shift-only-when-every-roller-and-
strip-has-a-method, strip availability judged at analysis size, the job run's seed = the decision key, C2(c)'s gate
radius 60 on the textured floor, C1(b)'s exposure +50).
**Deviations.** Outside the Files list: `core/mechanisms/develop.rs` (`canonical_sha256` crate-visible),
`core/ports/store.rs` + `infra/sqlite/store.rs` (`StoreTx::photo_cleanup`, read inside the resolve), 
`infra/imaging/studio/methods.rs` (half conversions shared with `pixels.rs`); `CLEANUP_OFF` made public;
`cleanup_enable` takes `at` (it queues the job); `DevelopJobHooks` gains `refresh`. No red baseline captured (tests
written with the code).

### 2026-12-21 — review r1 (opus): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `fb01ac86` touches exactly the 38 paths the handoff declares (the handoff itself in
`c4a84357`). Checks (reviewer run, tree `7c0c215a`, code = `fb01ac86`): `native::sc4_decisions::` 8/8; `native::`,
`p01_storage_identity::`, `cr32_query_plans::` and the `studio` modules 248/248; `psm-core --lib` 396, `psm-infra --lib`
29, `psm-integrations --lib` 202, `psm-desktop --lib` 203 (C8(a) included); clippy `-D warnings`, fmt, typecheck green;
UI `src/lib/query` + `src/services` 29/29. The implementer's full-suite stamp stands. Every row read against its code:
`decision_key` hashes one struct holding all MC-SR10 §1 members plus L3's (C1(a) changes 16 in turn, 17 distinct keys);
`column_shift` interpolates, clamps beyond the outer feet and rounds half away from zero (C3(a) also checks 22.5 → 23);
`gap_per_foot` gives no foot for a non-roller role (C3(c)); `zone` = square dilation by `ceil(1 %)` ∪ the inclusive band
(C6(a) compares every pixel of a 1,100 × 250 window and the area); the audit's checks (i)/(ii) compare bit for bit against
the same render's uncleaned copy and name the failure (C5(a) unit, C5(b)); the render path applies regions → shift →
strip → contact shadow (density 0 skipped) between `develop` and `finish`, audits only outputs, keeps one frame before
`finish` (L15) and takes the plain path when the decisions write no pixel (PC-3, C2(b) byte-identical); the decision file
is used only when its SHA-256 equals the spec's clean-up (L7); an output-time drop keeps `result_hash` and adds
`outside_zone`, so `effective` stays `"off"` and a re-queued job for the same key returns early (the drop persists); an
untrusted mask withholds the mask input and the fake engine weights Subject layers by the mask, so C3(d)'s layer
assertion discriminates. H2, H4 (a crash between file and row is repaired by the next run), H7 (grep clean), H8
(`cleanup_get` is one service call) hold. No assumption contradicts 10M/10L.
**Notes** (backlog): the output-time rename in `NativeOutputs::output` has no test; previews are not audited, so a leaky
method shows a cleaned preview until an output runs; `cleanup_enable(off)` does not re-resolve (SC6 must); new
`Cleanup…` symbols outside the §4.3 registry; the job's audit seed differs from the renders'.
