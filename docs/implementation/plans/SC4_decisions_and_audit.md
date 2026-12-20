---
phase: SC4_decisions_and_audit
title: Decisions and pixels — the cached decision file and its key, the zone, the per-column shift, the contact shadow, the audit that drops a clean-up, and the clean-up stage inside every render
difficulty: high
projection: yes
implementer: default
depends_on: [SC3_finders_and_methods]
---
# SC4 — Decisions and the audit (book `10M` MC-SR10 §1–§6; R-N6; `10L` SRS2–SRS4, SRS6, SR17, MC-SR4; M-SR3, M-SR4, M-SR11; amended N14)

**Tracker:** NOT_STARTED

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

## Review log
