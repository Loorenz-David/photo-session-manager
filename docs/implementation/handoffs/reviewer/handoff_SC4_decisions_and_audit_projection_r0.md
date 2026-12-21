---
plan: SC4_decisions_and_audit
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-21
actor: pipeline-projectionist (Claude Opus 5.5)
---
# Projection — SC4_decisions_and_audit (round 0)

The plan for how rollers are actually removed from a photo is sound in its arithmetic, but an implementer could not
build it as written without making about a dozen decisions on their own. The most important ones: the plan never says
how a photo's picture is re-made once its clean-up has been worked out. It also does not say what turns clean-up on for
a photo in this phase. And the close-up case you decided on 2026-12-20 (a piece filling the frame) has no test, although
the orchestrator's note asks for one. Two of the fifteen test rows cannot be written as they stand: one describes a kind
of object the code cannot express, and one has inputs that contradict each other. Nothing here needs you: every gap can
be answered from the book or your earlier decisions, so the orchestrator amends the plan and then compiles the
implementer prompt.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. The one semantic point (the close-up / untrusted-mask behaviour) was decided by the owner in
N16; what remains is folding it into the reason list, the registry and this plan, which is the orchestrator's work.

## Gate check
- Intention map `docs/intention/intention.md`: **RATIFIED**; book `10M` header: **RATIFIED 2026-12-19** (amended N14,
  N16). Pass.
- `plans/SC3_finders_and_methods.md` Tracker reads APPROVED (commit `c5a2cba9`). Pass. No upstream handoff for SC4 in
  `OWNER_DECISIONS_PENDING`. Pass.
- Working tree clean at `62e55374` (branch `feature/native-development`).

## Write perimeter
This file only. No plan, book, code or tracker edits; no commit.

## Decision ledger
Classification: **PG** plan gap (amend the plan) · **IG** intention/registry gap (route upstream: book `10M` or master
plan) · **FC** free choice (record an explicit delegation). Severity is by silent-failure risk.

| # | Decision point | Class | Sev | Proposed routing |
|---|---|---|---|---|
| L1 | The orchestrator note (N16) says "add one row for it"; the plan has **no** untrusted-mask row, and it does not say what the zone and the audit are when the mask is untrusted (no shift → no band; check (ii) has nothing to check). | PG | high | Add **SC4·C3(d)** (the criteria count stays 8): `TestApp` output; a close-up on a plain floor whose Subject mask touches two frame sides, one violet roller under it → `status = check`, `reasons = [mask_untrusted]`; no roller-colour pixel remains in the roller region; every output pixel outside the accepted roller regions dilated by 1 % equals the clean-up-off output (so no shift and no contact shadow); the render key's `cleanup` = `result_hash`. Task 5 gains: with `mask_untrusted`, zone = accepted regions dilated by 1 % only (no band), audit = check (i) only. |
| L2 | `mask_untrusted` is a reason in 10M MC-SR9 §8, but MC-SR12 §2's **closed** reason list, the registry `CheckReason {…}` (master plan §4.3) and SC6 Task 7's list do not carry it. An implementer following §4.3 has no variant to write. | IG | high | Orchestrator folds N16: append `mask_untrusted` to MC-SR12 §2 (no renumbering); append `CheckReason::MaskUntrusted` to master plan §4.3; align SC6 Task 7 / its status rows. Not an owner card: N16 already decided the behaviour. |
| L3 | `decision_key`'s members (MC-SR10 §1, C1(a)) omit the **mask-trust thresholds** `studio.mask.{untrusted_sides, min_coverage}` that SC3 added (`domain/studio.rs` `MaskTrust`). They decide the gate, the shift and the contact shadow. Changing them would silently reuse decisions computed with the old values. Also, C1(a) varies "a roller kind's revision" only. A key built from revisions alone (e.g. the highest one) would miss a kind being **added or removed**. | IG + PG | high | 10M MC-SR10 §1: "registration, texture **and mask-trust** thresholds" (orchestrator fold, a completeness fix of a cache key, not a semantic change). C1(a) gains two members, "a mask-trust threshold" and "a roller kind added". That gives **16 keys**, each different from the base and from each other. |
| L4 | **What makes clean-up apply in SC4?** Task 3 says "when clean-up applies", which is SC6's `applies_to`. The Goal says "the test enables clean-up on a photo directly" but names no way to do it, and the plan's Files have no store method or test helper for it. Meanwhile, every native arrival already queues a `studio_cleanup` job (`sqlite/develop.rs` ~l.893), and `photo_cleanup.enabled` defaults to 1. If the job were extended as written, decisions would be made for every native photo. C2(b) and C5(a) also need "the same photo with clean-up off", which has no defined way to get it. | PG | high | SC4 interim rule: **applies = the photo is native ∧ a `photo_cleanup` row exists ∧ `enabled = 1`**. Classification and preset are SC6's. Capture One shadow previews are always `"off"`. The job makes decisions only for a photo with such a row; otherwise it runs registration only, as SC2 does. Name one `StudioStore` method (e.g. `cleanup_enable(photo_id, set_id, on)`, which SC6's `cleanup_set_enabled` will call later). Tests reach it through `TestApp`'s store. "Clean-up off" in C2(b) and C5(a) = the same photo rendered after setting it off. |
| L5 | **Nothing re-makes the picture once decisions land.** `resolve` stores `photo_develop.render_key` with `"off"` (`services/develop.rs:2037`). `shadow_finished` throws away any result whose key is not the row's (`:1547`). So a cleaned preview would never be committed. The plan also does not say which counters move when the effective clean-up changes. | PG | high | Task 3 amended: the effective clean-up is read inside the develop resolve, so the stored render key carries it. When the job commits decisions, or an audit drops them, the photo is re-resolved. A changed key moves `adjusted_gen` only (automatic origin: never `retouch_gen`, never dirty; MC-SR11 §6 "automatic clean-up is never a retouch") and queues `develop_native`. C1(b), C2(a) and C5(a) depend on this. |
| L6 | **Where the audit's outcome lives, and the order inside the job.** Task 2 writes the decision file (whose SHA-256 is `result_hash`) with "status and reasons". Task 7 audits afterwards. The plan does not say whether a failed audit rewrites the file (which changes `result_hash`) or only the row. Nor does it say what a failing **output** render writes, or under which file name. | PG | high | Job order: decide → full-resolution pixel run + audit (on the lane thread, calling the engine's `develop` directly, since `render_now` refuses the lane thread, `develop/mod.rs` `render_now_inner`) → write the decision file with its **final** status → write the row. A failure at output time: the row becomes `check` + `outside_zone` (the decision file is left as it is); the stored render key becomes `"off"`; this output is made from the uncleaned frame and named with the `"off"` render key (MC-ND10 invariant: a change of effective clean-up changes the file name); later renders use `"off"`. |
| L7 | **How a render finds its decisions.** `RenderSpec` carries only `studio_cleanup = result_hash`; the decision file is named by `decision_key`'s key12. The free `render()` (`develop/mod.rs:120`) has no store or photo id. | FC | med | Delegate explicitly: the lane reads the request's `photo_id` → `photo_cleanup.decision_key` → `cleanup-<key12>.json`, and uses it only when the file's SHA-256 equals the spec's `studio_cleanup`. On a mismatch the render fails (a durable request retries), so it never makes wrong pixels under a key it does not match. |
| L8 | **C3(c) cannot be built.** `RemovableRole` has one variant, `Roller` (`domain/studio.rs`), and the table has `CHECK (role IN ('roller'))`. A kind "whose role is not `roller`" cannot be constructed. Also, the row's boundary (`shift_piece` + audit) never sees a role: the role branch lives where the decisions are made. | PG + IG | high | Master plan §4.3: add the reserved `RemovableRole::SetMark` (never stored, as `PlateKind::Shot`, `CheckReason::CameraMoved`; MC-SR9 §7 anticipates it). Re-anchor C3(c) on `gap_per_foot` (unit): a `SetMark` region gives no foot, so `column_shift` gives s ≡ 0 and there is no contact point. Alternative: drop the row as "structurally held" (master plan §10 already lists `set_mark`). Recommended: reshape. |
| L9 | **C6(a)'s inputs contradict each other, and its outcome is not exact.** "One roller region" has one foot point, yet the feet "span x 800…1700". Also unstated: the dilation shape (square or disc), how 1 % of 2560 (25.6) is rounded, and whether "1500…1556" and "800…1700" include their ends. Any of these changes the pixel set "and nothing else". | PG | med | Two roller regions with foot points at x 800 and x 1700 (or `zone` takes the span as an argument). Square dilation (as SC3's surround ring, `methods.rs` `Ring::of`). 1 % = `ceil` (26). Ranges inclusive: rows 1500 ..= 1556, columns 800 ..= 1700. |
| L10 | **Units of the gap and the shift.** Regions (and so `gap_per_foot`) are at analysis size; `s(c)` is in whole full-resolution pixels. In `TestApp` the analysis rendition (2560 × 1600) is **larger** than the full-resolution scene (1280 × 800, SC3's scenes). The plan does not say where the scaling and the rounding happen. | PG | med | `gap_per_foot` = the region's pixel count in the foot's column, in analysis pixels. `column_shift` takes full-resolution foot columns and gaps (scaled by full width ÷ analysis width before interpolation), rounding half away from zero after it. C3(a) is in full-resolution units. |
| L11 | C3(b): "the gap left between the piece's lowest row and **the floor line**" — the floor line is not defined. | PG | med | M-SR4 defines it ("against roller-free shots of the same pieces"): the floor line = the piece's lowest row at the foot column in the same scene without rollers (as SC3's `table(None)`). |
| L12 | C5(a)'s "test method that writes outside its region" has no way in. `integrations/studio::methods()` is a fixed list, `set_methods` refuses unknown names, and `crates/testkit/src` is not in Files. | PG | med | Name the hook: `TestApp` can replace the build's methods list. Use a method named `surround`, `version` 99, that rebuilds its region and also writes one pixel outside it, so the set's order needs no change. Add `crates/testkit/src/*` to Files. Faking a **port** (`StudioMethod`, `ports/studio.rs`) is not mocking an internal collaborator (precedent: `FakeDevelopEngine`). |
| L13 | C7(b): "no finder, registration or analysis runs (their call counts stay)". Finders and registration have no observable counter, and flow §4 forbids internal call counts. | PG | med | Restate at observable boundaries: across both renders the `FakeAnalysis` call count, the `plate_registrations` row (`at`), the decision file (bytes, mtime) and `photo_cleanup.updated_at` are unchanged, and both render keys carry the same `result_hash`. |
| L14 | C1(b) can pass without testing anything: in SC4 nothing re-runs the job after a look change (SC6 adds jobs on key change). So "decision file unchanged" would hold even if the job never reused anything. | PG | med | C1(b) input: after `look_save` and the exposure change, the photo's `studio_cleanup` job is queued again (the hook of L4) and `tick` runs. Then the key, the file (name, bytes, mtime) and the analysis call count are unchanged, and the preview follows the exposure (mean over the rebuilt region vs. the floor beside it, ≤ 1 %). |
| L15 | **Memory.** The delegated choice claims the audit's uncleaned copy is "one 16-bit copy, within MC-ND15 §4" but never counts it. The output path already holds the `LinearFrame` and then `finish`'s `Finished` (RGBA16 each). A copy that lives through `finish` is a third full-resolution 16-bit buffer: about 0.48 GB at 9504 × 6336, beside IP11's 3.95 GB for two copies. | PG | med | Amend the delegated choice: the uncleaned copy exists only between `develop` and `finish`. Before `finish`, one of the two frames is dropped: the copy when the audit passes, the cleaned frame when it fails. So `finish` holds the same buffers as with clean-up off, and `estimate_peak_bytes` (`engine_lane.rs`, one 8 B/px copy) stays true. With nothing to apply, no copy is made (PC-3: "the same engine calls and buffers"). |
| L16 | Trace: M-SR11 enumerates scenes "with and without a wide plate". The audit and status are asserted only for "no plate" (C2(a)); C7(a)'s scene has a wide plate but asserts only engine requests. | PG | low | C7(a) also asserts `status = applied` (the audit passes) with the wide plate present. |
| L17 | Files list omissions: `apps/desktop/src-tauri/src/ne_tests.rs` (C8(a) is a Tauri row; master plan §4.9, SC1/SC3 precedent), `crates/infra/src/imaging/studio/mod.rs` (the two new modules), `crates/testkit/src/{test_app.rs, fake_develop.rs}` (L4, L12), `crates/core/src/domain/develop.rs` (if the spec or request changes, L7), `p01_storage_identity` and `cr32_query_plans` (the new `photo_cleanup` columns; master plan §3, SC3 deviations). | PG | low | Add them to Files (else they are perimeter deviations every review must clear). |
| L18 | `qk.cleanup(photoId)` is added, but no event is named to invalidate it (`bridge.ts` is in Files with nothing to say). | FC | low | Delegate: `develop_changed {photo_id}` (already emitted when the preview is committed) also invalidates `qk.cleanup(id)`. No new event. |
| L19 | **No phase owns one part of N16**: MC-SR9 §8 says "Subject and Background layers are not applied" for an untrusted mask. The master plan log gives this to NE7 "once SC3 defines it", but NE7 is APPROVED, SC3 did not wire it into rendering, and SC4's note leaves it out. | IG (ownership) | med | Orchestrator assigns it. SC4's render path is the natural home (withhold the mask input when the decisions say `mask_untrusted`), or SC6. Not an owner card. |
| F1 | Which render specs carry the effective clean-up. Today 5 sites hard-code `"off"` (`services/develop.rs` `interactive_spec`, `look_reference_specs`/match, `shadow_start`, `output_start`, `resolve`). | FC | med | Delegate: preview (`shadow_start`), output (`output_start`), `resolve`'s stored key and `interactive_spec` use the effective value. Match to reference stays `"off"` (it compares looks, and clean-up is irrelevant there). |
| F2 | Whether SC4 bumps `DEVELOP_ENGINE_VERSION` (PC-5, MC-ND11 §1). A bump changes every `analysis_key`, so every mask would be recomputed. | FC | med | Delegate: **no bump**. Renders with clean-up off are unchanged, and the decisions already carry method and finder versions. |
| F3 | `CleanupView` shape: "regions as fractions", "finder" vs the merged `finders` list, what "summary counts" are, and what `found` holds. | FC | low | Delegate: `found` = accepted regions; each region as a bounding box `{x, y, w, h}` in fractions of the source frame, with `finders` (list), `confidence`, `method`; summary `{rollers, rebuilt, unresolved}`. C8(a) asserts `rollers = 2`. |
| F4 | `audit`'s signature. C5(b) needs to know **which** check failed. | FC | low | Delegate: the result names the failed check (i) or (ii). |
| F5 | The seed from the render key (Task 4). | FC | low | Delegate: the first 8 bytes of the render key's SHA-256. |
| F6 | C2(a) fixture: the fake piece is always red `[250,20,20]` (`SyntheticScene::with_piece`), and the shift moves it into the rows the rollers occupied. Region scaling is exact only when the scene divides 2560. | FC | low | Delegate (implementer notes): roller hues far from red (SC3's violet); scenes 1280 × 800 like SC3's; "roller colour" = inside the kind's hue window. |
| F7 | Status before SC6's `status_of`. | FC | low | Delegate: computed inline by MC-SR12 §1's first-match rule; SC6 extracts it. |
| F8 | "The shot's CleanupPreset" of a photo (a key member). | FC | low | Delegate: the placed slot's container `presets.cleanup` (the `look_view` path, `services/develop.rs:321`); absent → `CleanupPreset::default()`. |
| F9 | The lane purpose and thread of the after-arrival full-resolution run. | FC | low | Delegate: inside the `studio_cleanup` job on the lane step (purpose `studio_cleanup`), admitted by `estimate_peak_bytes`. |

## Criteria decidability (can the test be written now, one exact outcome, at the named boundary? Can the fixture be produced?)
| Row | Writable now | Fixture producible | Blocking ledger rows |
|---|---|---|---|
| C1(a) | yes | yes (unit inputs) | L3 (members missing → 16 keys) |
| C1(b) | no | yes | L4, L5, L14 |
| C2(a) | no | yes (F6) | L4, L5, L6 |
| C2(b) | no | yes | L4 (the "clean-up off" side) |
| C2(c) | yes once L4 lands | yes: `FakeAnalysis` puts only the red piece in the mask on a textured floor (`fake_develop.rs` `subject_mask`); surround is unavailable there (SC3·C6(b)) | L4 |
| C3(a) | yes | yes | L10 (units) |
| C3(b) | no | yes | L11 |
| C3(c) | **no** | **no**: there is no non-`roller` role | L8 |
| C4(a) | yes | yes (the shape of the Gaussian falloff passes both readings of "radius": 1 − 0.3·e^(−4.5) > 0.99) | — |
| C5(a) | no | no until the hook exists | L6, L12 |
| C5(b) | yes | yes | F4 |
| C6(a) | **no** | inputs contradict each other | L9 |
| C7(a) | yes | yes (`FakeDevelopEngine::calls()` records each `DevelopRequest.raw`) | L16 (trace) |
| C7(b) | no | — | L13 |
| C8(a) | yes | yes | F3, L17 (`ne_tests.rs`) |
| (new) C3(d) | after L1, L2 | yes: SC3·C4(d) builds a two-sides mask | L1, L2 |

**Rule 17 (dependencies outside our code):** SC4's rows use only our fakes and our pixel code. The shapes the fakes
produce were checked against the installed code: the fake engine works in `Rgba16Unorm`; the surround method reads
`Rgba16Unorm` and `Rgba16Float` (`methods.rs` ~l.293); the fake mask on plain vs textured floors behaves as noted. No
Apple framework shape enters a row.

## Trace verification
- Rows → ledger: every row's trace resolves (MC-SR10 §1–§6, MC-SR9 §4/§6/§7, MC-ND11 §3, PC-3, 10L SR6/SR17,
  §What the photographer gets 4, M-SR3/M-SR4/M-SR10/M-SR11), and each says what its row asserts. C3(c) traces MC-SR9 §7
  correctly, but its fixture fails (L8).
- Ledger → rows: M-SR3 (C2(a), C5(a)), M-SR4 (C3(b)), M-SR11 (C1(b), C2(a), C5(a)) are served. The "with a wide plate"
  half of M-SR11 is served once L16 is applied. MC-SR9 §8 (N16) has no row until L1 is applied.

## Reality checks
- Every path in "Files expected to change" exists, except `imaging/studio/{pixels.rs, audit.rs}` and
  `suite/native/sc4_decisions.rs`, which are new as marked. Omissions are in L17.
- Read-first resolves: `master_plan_native.md` §3, §4.3–§4.6, §5 PC-3/5/6; 10M MC-SR10, MC-SR9 §4/§6–§8, MC-ND10 §1,
  MC-ND11 §3, MC-ND15 §3–§4; 10L SRS2/3/4/6, MC-SR4; `ports/develop.rs`; `media_store.rs` `DerivedFiles` (l.184).
- Prior phases verified in code: SC3's `accepted(…, mask_untrusted)`, `mask_untrusted`, `choose_method`,
  `SurroundMethod` (version 1), `Region` runs at analysis size, `CleanupPreset` on `Presets`. SC2's `studio_cleanup`
  job runs registration only (`develop/mod.rs` `claim_jobs`). `photo_cleanup` has only `photo_id, set_id, enabled,
  marks, rev` (`ensure.rs` ~l.972). `PhotoCleanup`, `CleanupStatus`, `CheckReason`, `CleanupView` and `cleanup_get` do
  not exist yet. `RenderSpec.studio_cleanup` exists and is `"off"` everywhere.
- Criteria: 8 (C1–C8), 15 rows; 16 with L1. Within the 8-criteria limit.

## Appendix (non-authoritative; not for the implementer)
The paper skeleton was discarded per doctrine. The ledger above is the whole product.
