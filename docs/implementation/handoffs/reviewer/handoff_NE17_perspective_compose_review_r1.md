---
plan: NE17_perspective_compose
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus
---

# NE17 perspective in Compose: review, round 1

**Gate.** The tracker read IMPLEMENTED and checkpoint `0139c049` is in `git log`. The gate passed.

**Perimeter.** `git show --stat 0139c049` lists 29 paths. They equal the handoff's Files changed. The front-end files outside the plan's original list are accepted by Amendments v2. `crates/core/src/services/phone_view.rs`, which Amendments v2 added to the perimeter, was **not** changed (see F1).

**Checks (reviewer run on tree `7a60e772`).** No Rust changed, so no cargo command was run.
- `npm run typecheck`: exit 0.
- `npx vitest run src/features/compose src/phone src/features/workspace`: 141 files, 1 096 tests passed.
- The implementer's full `npm run build && npm run typecheck && npm test` stamp (369 files, 2 533 tests) stands.

## Verified correct
- **C1(a).** `ne17_perspective_math` runs every point set in `perspective_cases.json` and checks:
  - accept or refuse for each row;
  - the projected aspect against the file's 1.5 ± 0.005, and against the Rust value to 1e-9;
  - the fine tune, the side-ratio fallback and the parallel fallback;
  - both expected frame sizes, including the strong tilt clipped to the 3× box;
  - containment by the file's default-square rule (bisection to 1e-4; a 0.001 grow leaves the region).
- **C1(b).** The corners of the known quadrilateral land on the rectangle's corners within 0.01 px at 2560 px. `matrix3d` is a correct column-major CSS transform, read against `applyCss`.
- **Assumption 1 re-derived (`drawnPerspective`).** The editors draw the warp without the focal length or the source size, and this holds:
  - Changing the source size or the target aspect is a diagonal scale on one side of `H`.
  - A diagonal scale keeps axis-aligned bounding boxes axis-aligned, and the 3× box scales with the rectangle.
  - So, in fractions of the frame, the map equals the Mac's except for the frame's ceiling. The 2 px inset covers that.
- **C2(a)/(b).** The existing rows keep their order and the Perspective row comes last, with "4 points" and K. On a Capture One photo (`]`) the button is disabled with its title.
- **C3(a)–(e).**
  - K shows four handles at the 20 % inset, Aspect at 1, Clear disabled and Apply enabled, with the framing handles hidden.
  - A concave drag adds `is-warning` and disables Apply; dragging back undoes both.
  - Apply sends one `perspectiveSet(1, points, 1, 4)`. The test places the handles out of order, and the points arrive re-ordered as seen.
  - Escape, and K again, close the mode with no call to any of the three services.
  - Clear sends `perspectiveClear(1, 7)`.
- **C4(a).** The focused handle moves +1 px, then +10 px, and does not move vertically. The other handles and the framing transform stay unchanged, and no save is sent.
- **C5(a).**
  - The turn · warp · turn⁻¹ layer lands the four points on the rectangle's corners under a quarter turn plus a flip (§5 order).
  - A photo without a perspective produces markup byte-equal to the literal of today's output, with no `.perspective-layer`.
- **C5(b).** A drag far past the edge is held:
  - the Mac's region accepts the saved rect;
  - 5 px further left leaves the region;
  - the frame's own edge is not what stopped it;
  - every save sent lies inside the region.
- **C6(a).** The phone's `PhotoImage` and `ReframeEditor` layers carry exactly the Mac's `matrix3d`. A pan is held at the region's edge, and the phone has no point control and no `.perspective-handle`.
- **C7(a).** A geometry `needs_review` answer shows the banner, with no save until Return. Return saves the proposed rect.
- **Hard constraints H1–H8.** All hold. The diff is front end only; the Mac's `perspective_set` service stays the authority on validity (H8); nothing touches RAWs, external platforms or adapters.
- **Assumptions 1–10.** None contradicts the book. Assumption 7 (row last, against the design board) follows plan task 2.

## Findings

### F1 (blocking: B1 + B2; route: production): Amendments v2 row C6(b) is not built, so the phone feed carries no perspective
- **What is wrong.** `crates/core/src/services/phone_view.rs` `PhoneComposition` (line ~141) has no `perspective` field, and neither builder fills one (the photo builder around line 204, the quick builder around line 256). The phone front end is ready, but it never receives the perspective. On a real phone, a photo with a perspective is drawn un-warped, and its rect, which is in perspective-frame fractions, is applied to the un-warped source picture. That gives a wrong crop and a wrong picture that the photographer can see (try-out step 7). No test exists at row C6(b)'s boundary.
- **Authority.** Plan Amendments v2 (new row NE17·C6(b)); book `10M` MC-ND13 §5; `10K` ND10.
- **Correction.**
  - Add `perspective: Option<Perspective>` to `PhoneComposition` with `#[serde(skip_serializing_if = "Option::is_none")]`.
  - Fill it from the stored composition's perspective in the photo builder, and set it to `None` in the quick-framing builder.
  - Add the C6(b) `TestApp` test: a native photo with a saved perspective gets `PhoneComposition.perspective` equal to the stored one, and a photo without one has no `perspective` key in the serialized JSON.
  - If the test shows that the native photo gets no composition at all because of the `full_frame` gate (backlog note 1), report that in the fix handoff and do not widen the change.
- **Files the fix may touch.** `crates/core/src/services/phone_view.rs`, a new `crates/testkit/tests/suite/ne17_phone_perspective.rs` plus its `mod` line in the suite's `main.rs`, and `apps/desktop/src/phone/api.ts` only if its type must change. Plus the tracker line and Review log of the plan.
- **Checks for the fix.** `cargo test -p psm-testkit --test suite ne17_phone_perspective::`, then `cargo clippy` and `cargo fmt --check` on `psm-core`/testkit, and the phone vitest folder if `api.ts` changes.

## Notes written to backlog
These are in `docs/implementation/backlog.md`, entry "NE17_perspective_compose reviewer r1":
1. The phone receives a composition only under the `full_frame` gate, which may exclude a native photo's served preview.
2. `perspectiveSet` and `perspectiveClear` bypass the framing save lane, so a save in flight can cause a rare revision conflict.
3. Carried and still open: the history guard from NE16 r2 note 1 and the `04_change_impact.md` row from NE16 r2 note 2. NE16 r1 note 1 is answered on the editor side, but not in the service's `fit_made_on`.
4. The Perspective row's place (last, per the plan) differs from the design board.

## Carry-forward
| Note | Destination |
|---|---|
| 1 `full_frame` gate | NE17 fix 1 reports it; otherwise NE18 |
| 2 perspective save lane | NE18 / next corrections pass |
| 3 NE16 r2 notes 1–2, service paste fit | NE18 or the next phase touching history/guide |
| 4 row placement | owner try-out (narrative at approval) |

## Lessons for the plans
- A perimeter gap found during implementation (Amendments v2) reached review without the code it adds. When the orchestrator widens a perimeter after implement, the amended rows go straight to the fix round, as here.

## Mutation-probe declaration
None. No production file was edited (flow.md §4). Files I wrote: this handoff, the plan's Tracker line and Review log, and `docs/implementation/backlog.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
