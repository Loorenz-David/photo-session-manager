---
plan: SC4_decisions_and_audit
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# SC4 — Decisions and the audit: review r1

**Gate.** The Tracker line read `IMPLEMENTED` (2026-12-21, opus); checkpoint `fb01ac86` is in `git log`. Passed.
Mode: first review, under `docs/process/flow.md` (no mutation probes, no production edits).

## Verified correct
- **Perimeter.** `git show --stat fb01ac86`: 38 paths, exactly the handoff's "Files changed" list (code, tests, guide,
  plan); the handoff itself is in `c4a84357`. The paths outside the plan's Files list (`mechanisms/develop.rs`,
  `ports/store.rs`, `sqlite/store.rs`, `imaging/studio/methods.rs`, `testkit/src/develop.rs`, `ne2_lane.rs`,
  `04_change_impact.md`) are declared as deviations, each a one- or few-line seam; no finding.
- **Checks** (reviewer run; tree `7c0c215a`, code = `fb01ac86`, working tree clean):
  `cargo test -p psm-testkit --test suite native::sc4_decisions::` 8/8 ·
  `… -- native:: p01_storage_identity:: cr32_query_plans:: studio` 248/248 · `psm-core --lib` 396 · `psm-infra --lib` 29 ·
  `psm-integrations --lib` 202 · `psm-desktop --lib` 203 (C8(a) included) · `cargo clippy --workspace --all-targets -- -D
  warnings` exit 0 · `cargo fmt --all -- --check` exit 0 · `npm run typecheck` exit 0 · vitest `src/lib/query src/services`
  29/29. The implementer's full-suite stamp (known camera-load flake only, re-run green) stands.
- **Rows, code then test:**
  - C1(a): `DecisionKeyInputs` holds every MC-SR10 §1 member plus L3's mask-trust thresholds and kind set; the key is the
    canonical SHA-256 of the whole struct, so no member can be dropped silently. The test changes 16 members in turn and
    requires 17 distinct keys.
  - C1(b): the look change re-queues the job; `decide_photo` recomputes the same key, finds the file and the row
    matching, returns early. The test checks key, file path/bytes/mtime, analysis calls, and that the rebuilt floor and a
    distant floor brighten by the same factor (and that they do brighten).
  - C2(a)/(b)/(c): status by first match (F7); `writes_pixels()` false → the plain render (PC-3), byte-identical in C2(b);
    on the textured floor every region has no method, nothing is shifted, the whole output equals clean-up off (stronger
    than the row). C2(a) also checks the legs reach the floor line and the strip is floor.
  - C3(a): interpolation, clamping beyond the outer feet, half-away-from-zero rounding (22.5 → 23 also checked).
  - C3(b), C4(a), C5(b): unit tests on the full-resolution fixture with per-pixel unique values; audit check (ii) compares
    against `(x, y − s(x))` bit for bit.
  - C3(c): `gap_per_foot` returns `None` for `SetMark`, so no shift and no contact point (L8).
  - C3(d): an untrusted mask gives no feet, no band, zone = dilated regions; the render withholds the mask input (L19).
    The fake engine weights Subject layers by the mask, so "the +100 Subject layer leaves the output unchanged" can fail.
  - C5(a): after-arrival and output-time drops both covered; `cleanup_audit_failed` keeps `result_hash` and adds
    `outside_zone`, `PhotoCleanup::effective` then returns `"off"`, and a re-queued job for the same key returns early,
    so the drop persists. L15: one frame survives `apply_and_audit` before `finish`.
  - C6(a): square dilation by `ceil(1 %)` ∪ inclusive band; the test compares every pixel of a 1,100 × 250 window and the
    total area.
  - C7(a)/(b): exactly two develop requests, both of the photo's RAW; analysis calls, registration `at`, file, row
    `updated_at` unchanged; both keys carry the same `result_hash`.
  - C8(a): `cleanup_get` is one service call behind the Tauri command (H8); the IPC test checks status, two regions with
    finder/confidence/method/boxes, summary `{2, 2, 0}`, and `not_found` for an unknown photo.
- **L7:** a render uses the decision file only when its SHA-256 equals the spec's clean-up; otherwise the render fails.
- **Hard constraints.** H2: only `derived/` files are written. H3/H7: grep for `objc2_core_image|objc2_vision|CIRAW|
  VNGenerate` in core/infra/integrations/src-tauri is empty. H4: a crash between the file and the row is repaired by
  the next run (the file is found, the row rewritten). H8: business logic in services and integrations, the command is
  thin. H1, H5, H6 not touched.
- **Assumptions.** None contradicts 10M or 10L. They are reported in plain words in the narrative.

## Findings
None blocking (flow.md §5 B1–B4).

## Notes written to backlog
`docs/implementation/backlog.md`, entry "SC4_decisions_and_audit reviewer r1":
1. The output-time rename in `NativeOutputs::output` (an audit drop mid-export names the file with the `"off"` key) has
   no test through an export run.
2. Previews are not audited (as the book says), so a method that leaks after the job's audit shows a cleaned preview
   until an output drops it.
3. `cleanup_enable(off)` does not re-resolve; SC6's `cleanup_set_enabled` must call `resolve`.
4. New `Cleanup…` symbols (`CleanupFound`, `CleanupDecided`, `CleanupSummary`, `CleanupRender`, `cleanup_decided`,
   `cleanup_audit_failed`) are not in master plan §4.3.
5. The job's audited run is seeded by the decision key, renders by the render key.

## Files written by this review
`docs/implementation/plans/SC4_decisions_and_audit.md` (Tracker line, Review log entry),
`docs/implementation/backlog.md` (one entry), `docs/implementation/narratives/SC4_decisions_and_audit.md` (new), this
handoff. No production or test file touched; no probes; no commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
