---
plan: NE3_apple_engine
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus
---
# NE3 — the Apple engine: review r1

**Summary.** APPROVED_WITH_NOTES. The perimeter matches the 23 declared paths. All 17 criterion rows are implemented
at their boundaries, and each test would fail on a wrong outcome. The class A, B and C tests pass when re-run here on
the real RAW. H1–H8 hold and the H7 grep is clean. There are no blocking findings and four backlog notes.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate:** the Tracker read IMPLEMENTED, and checkpoint `5cf48442` exists.
- **Perimeter:** `git show --stat 5cf48442` lists exactly the handoff's 23 paths: the plan's Files list, plus L10's
  `crates/integrations/src/develop/mod.rs` and `apps/desktop/src-tauri/src/ne_tests.rs`. Nothing is extra or missing.
  HEAD `88d76563` differs only by the implement handoff and this review's prompt.
- **Checks** (one at a time, in the foreground):
  - `PSM_APPLE_TESTS=1 PSM_TEST_RAW=$PSM_TEST_RAW cargo test -p psm-apple-engine`: 16 passed (A 5, B 4, C 7), 7.75 s,
    no `skipped` line.
  - `cargo test -p psm-desktop --lib ne_tests::`: 1 passed.
  - clippy `-D warnings`: exit 0. fmt `--check`: exit 0. `npm run typecheck`: exit 0.
  - The H7 grep over core, infra, integrations and the src-tauri src finds nothing.
  - The implementer's full-suite stamp stands. Its 4 red tests passed when re-run in the foreground, and none of them
    is on this phase's paths.
- **Variation (new evidence):**
  - I ran `develop_check --full` on a second A7R V RAW (a session RAW, only read). Results: decoder 8, 9504 × 6336,
    repeat preview byte-equal, mask 40 % set. I looked at the output: the preview is upright, flat and lens-corrected,
    and the mask sits on the piece.
  - Portrait search: Spotlight finds 1 629 `.ARW` files on this Mac and none is portrait, so IP6 stays the owner's
    try-out.
- **Rows:**
  - **C1(a)–(d):** exact values from the pure `params` functions. Tint −20 → −2.0, and "as shot" is `None`. The preview
    sizes are 2560 × 1707 and 1707 × 2560 by integer rounding (half up).
  - **C2(a):** the whole canonical identity is compared with `sw_vers -buildVersion`. `new()` and `identity()` make no
    framework call (L11).
  - **C3(a)–(c):** the seam `apply_linear_chain` uses the same `linear_chain` that `develop` hangs on
    `setLinearSpaceFilter` (L2). The fixture is half-exact and tagged with the working space, and the compares are
    bit-equal (L3). The matrix follows L4's row convention.
  - **C4(a):** the three "nothing found" shapes all give zeros, and errors give `Err` (L7).
  - **C5–C7:** the shapes are exactly as the rows state, including L5 (C6(c)), L6 (the non-zero clause), L9 (257 on
    16-bit) and L15.
  - **C8(a):** the test calls the same `bind_platform_engine` that `run()` calls after `App::open` (L10, L18). It
    observes the adapter's identity and the Health `engine` entry going away. It does not assert the Vision string
    (L19).
- **Assumptions:** none contradicts the intention.
  - The analysis rendition's neutral settings, the detail scale, the half-float frame, reading `os_build` through
    sysctl and the warm-up are all within the delegated choices.
  - Leaving `baselineExposure`/`shadowBias` at the decoder's values departs from L1's literal wording. The bytes are
    the same, both values are covered by the identity (`raw_decoder`, `os_build`), and MC-ND11 §1 requires the decoder
    to be pinned, not these values. That makes it a note, not B1.
- **H1–H8:**
  - No external write (H1).
  - RAWs are opened read-only, and `develop_check` writes only into its out directory (H2).
  - Pixel work stays behind the ports (H3).
  - H7 is clean.
  - Core gains no framework or Tauri dependency (H8).
- **Guide:** README line 3 and the repo map, `02`, `03` and `05` are updated.
- **Mutation-probe files:** none (flow §4). Scratch output went to `/tmp/ne3_review_out/` only.

## Findings
None blocking.

## Notes written to backlog
1. `baselineExposure`/`shadowBias` are not set explicitly (L1 wording). The bytes are the same today. → NE7.
2. IP6: portrait RAWs are unprobed because there is no portrait RAW on the dev Mac. → owner try-out step 5, NE4.
3. `raw::stage_info` returns a `RawInfo` with `orientation: 1` and no camera facts. It is used only for the size, but a
   later reader would be silently wrong. → NE7.
4. `p29…c8b` failed once with `NotFound("job-2")` in the full run and passed on re-run. This is a possible flake; watch it.

## Carry-forward
| Note | Destination |
|---|---|
| 1 | NE7 (the adjustment stack writes the stage down) |
| 2 | owner try-out step 5; NE4 |
| 3 | NE7 |
| 4 | orchestrator (watch) |

## Lessons for the plans
- A "set every property explicitly" rule should list the properties, or say which per-camera calibration values are
  exempt. Here the implementer had to decide `baselineExposure`/`shadowBias` alone.
