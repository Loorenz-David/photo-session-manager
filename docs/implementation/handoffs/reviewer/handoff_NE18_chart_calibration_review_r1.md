---
plan: NE18_chart_calibration
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# NE18 — Chart calibration: review round 1

**Gate:** the tracker read `IMPLEMENTED`; checkpoint `e1eb1935` is in `git log`; the tree was clean, and HEAD (`72b3db64`) differs from it only in pipeline files.

## Verified correct
- **Perimeter:** `git show --stat e1eb1935` lists 17 paths, the same as the handoff's declared list. That is the amended Files list plus the plan file. `services/looks.rs` is untouched, as L1 says. There are no extra or missing paths.
- **Checks** (Review mode default, code tree `e1eb1935`, one command at a time, all in the foreground):

  | Command | Result |
  |---|---|
  | `cargo test -p psm-core --lib` | 374 passed, 0 failed (`mc_nd16_` 7/7) |
  | `cargo test -p psm-testkit --test suite native::` | 162 passed, 0 failed (`ne18_chart::` 5/5) |
  | `cargo test -p psm-integrations --lib` | 202 passed, 0 failed |
  | `cargo test -p psm-desktop --lib` | 196 passed, 0 failed. `export_bindings` rewrote `bindings.ts` byte-identical (git status clean afterwards) |
  | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
  | `cargo fmt --all -- --check` | exit 0 |
  | `npm run typecheck` | exit 0 |
  | `npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts` | 15/15 |

  The implementer's full-suite stamp stands. It reports 5 219/0, after the 36 child-process tests were re-run in the foreground, and nothing contradicts it.
- **Rule 17:**
  - `REFERENCE_LAB_D50` was compared by script with the evidence section's table: all 24 rows and 72 values are equal.
  - `chart_cases.json` holds the evidence's 34 Sharma–Wu–Dalal pairs, with tolerance 1e-4.
  - `CHART_EDITIONS = ["2014"]`, because the evidence lists no other edition.
- **Rows** (each row's production code was read first, then its test):
  - **C1(a):** The test checks the exact grid centres (1e-9) and that the centres nearest the corners are 1, 6, 24, 19.
  - **C1(b):** The test turns the chart's pixels and places the corners in the turned chart's 1→6→24→19 order. Only dark skin and white are coloured; every other patch is grey. So a swapped axis or a wrong corner order would read grey or the other colour, and the test bites.
  - **C2(a):** The test asserts exact equality, in both `Rgba16Unorm` and `Rgba16Float`, with a 10 % dark border and 5 % salt.
  - **C3(a):** The test checks L8 (i)–(iv) as amended, plus a refused unknown edition.
  - **C3(b):** The test checks every published pair.
  - **C4(a)** and **C4(b):** The tests use the L9 and L11 inputs exactly. In C4(b) the rows sum to 1 by construction, because the third column is eliminated; neutral in gives neutral out.
  - **C5(a):** The fixture is L10's, and the test asserts that the photo's own recipe holds the exposure, the temperature and a baseline. Even so, the recorded `started()` request is the registry defaults: exposure 0, temperature and tint null, `baseline` None, `matched` None, lens correction on, purpose Preview. The `camera_baselines` count stays at 1. The mean ≤ 0.5 bound also proves corner order, sampling and fit end to end on the fake engine.
  - **C5(c):** A crossed set of corners returns `perspective_invalid`, and no new engine request is recorded.
  - **C5(b):** An unknown token returns `invalid_data` and the count stays at 1. Confirm gives rev 2, with the stored row equal to the returned one, edition `2014`, and mean and max equal to the result's. The stored matrix gives M·D ≈ I within 0.03. A re-used token returns `invalid_data` and the count stays at 2.
  - **C6(a):** The `following` and `look_pinned` photos change hash and carry the new rev and matrix. The `pinned` photo keeps its hash and JSON unchanged. The other camera's photo keeps its hash and `baseline` stays null.
  - **C7(a):** `nd2` reports exactly the result's mean and max for that camera, and `passed` is true.
- **Mechanisms:**
  - The sRGB, Bradford and Lab conversions in the two directions are exact inverses (C3(a)(ii) ≤ 1e-6).
  - The ΔE2000 code follows Sharma et al., including the hue-mean and Δh′ branches.
  - The median is the lower middle; no value is clipped (N3).
  - `develop_now` holds `serving`, uses the same admission estimate as renders, and refuses calls from the lane's own thread.
  - `chart_confirm` restores the pending token if `put_baseline` fails, and emits `LooksChanged` only on success.
  - Corner order: `validate_points` requires a clockwise, convex quadrilateral. A rotation keeps that, so every rotation the person places is accepted, as M-ND16 requires.
- **Assumptions 1–8:** each sits inside L1–L16 or the delegated choices. None contradicts 10M MC-ND16 or 10K.
- **H1–H8:**
  - H2: the RAW is only read.
  - H4: the token is consumed once, and a re-used token writes nothing.
  - H7: no device, application or platform concept is added to core. The ColorChecker is a reference target.
  - H8: the commands are thin, and the logic lives in `DevelopService` and `mechanisms/chart.rs`.
  - No secrets or live services are involved, and no chart shot is committed (synthetic fixtures only).
- **Guide:** `02_architecture.md` gains the paragraph "Camera baseline from a chart", which says where the reference table lives.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
Appended to `docs/implementation/backlog.md` as "NE18_chart_calibration reviewer r1":
1. **A small chart is refused as `perspective_invalid`.** NE16's validation sets an area floor of 5 % of the photo and corner angles of 20…160°. The error's wording speaks of perspective, not of the chart. Carry to NE19: the dialog's wording, or relax the floor for charts.
2. **The reported ΔE is the fit's.** Nothing yet re-samples the chart photo developed with the new baseline (projection N1). Carry to NE19's chart-day try-out.
3. **L13's refusals have no test.** These are the unknown edition and the `UNKNOWN` camera. It was a delegated choice and the code reads correctly.

## Lessons for the plans
- Reusing `validate_points` for chart corners brings in perspective's minimum-area and angle limits. A chart plan should say whether those limits are wanted, and which error code the person sees.

## Write perimeter and probes
- **Written:**
  - `docs/implementation/plans/NE18_chart_calibration.md`: the Tracker line and a Review log entry.
  - `docs/implementation/backlog.md`: one appended entry.
  - `docs/implementation/narratives/NE18_chart_calibration.md`: new.
  - This handoff.
- No production or test file was edited. No mutation probe was run (flow §4). The `export_bindings` test rewrote `bindings.ts` with identical bytes, so there is no diff.
- Nothing is committed: the runner commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
