---
plan: CR27_page_view
role: implement
round: 1
state: DONE
date: 2026-12-08
actor: codex
---

# CR27 page view — implement r1

## What was built

The photo panel now has a Page view that shows the gallery pictures in publish order, two per row, with the saved framing and each split half as its own picture. The panel doubles in width. G or the panel button switches views, the choice survives session switches and restarts, and clicking a picture opens it on the stage. The list comes from the same `frozen_main` derivation as publish confirmation. Unassigned stays in the normal view.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Tests → criterion rows

| Row | Boundary test or check | Outcome |
|---|---|---|
| C1(a) | `cr27_c1a_page_photos_are_main_in_order_then_unreviewed` | exact ids in main then unreviewed order |
| C1(b) | `cr27_c1b_page_photos_equal_the_confirmations_main` | equals preview `main` for a local item |
| C1(c) | `cr27_c1c_no_page_photos_without_main_or_unreviewed` | two empty lists |
| C1(d) | `cargo test -p psm-desktop export_bindings`, `npm run typecheck`; generated `bindings.ts` inspected | `publishPagePhotos(sessionId: CommandId)` answers `CommandId[]`; `CommandId` is the numeric TypeScript alias |
| C2(a) | `cr27_c2a` | button press state, page grid and return to normal sections |
| C2(b) | `cr27_c2b` | G toggles; field G and ⌘G do not |
| C2(c) | `cr27_c2c` | hint name, G and description |
| C2(d) | `cr27_c2d` | Unassigned has no button or page read |
| C3(a) | `cr27_c3a` | ordered ids, framed picture, plain thumbnail, no condition photo |
| C3(b) | `cr27_c3b` | badges, marks, headings, buttons and tile text absent |
| C3(c) | `cr27_c3c` | exact two-column inline grid template |
| C3(d) | `cr27_c3d` | first and second split halves, CSS framing values |
| C4(a) | `cr27_c4a` | workspace attribute on and off; CSS doubles 340/280 px to 680/560 px |
| C4(b) | `cr27_c4b` | key written then removed |
| C4(c) | `cr27_c4c` | stored choice on mount and in another session |
| C4(d) | `cr27_c4d` | throwing storage starts normal and G still toggles |
| C5(a) | `cr27_c5a` | stage and active tile show clicked photo |
| C5(b) | `cr27_c5b` | no sortable cell or selection; A/C/Delete reach active photo |
| C5(c) | `cr27_c5c` | photo change reads again; rejected read shows the specified error |

## Assumptions

- Used the existing `LayoutGrid` icon and spacing token. The icon and gap were delegated choices.
- Derived split cell rectangles from `splitHalves(pixelRect(...))`, converted back to fractions for `ComposedPicture`; this keeps the thumbnail's existing composition path.
- A stored Page view preference is suppressed in Unassigned and resumes when a normal session opens. This follows the plan's no-page rule for Unassigned.

## Deviations

No implementation deviations. The work was already present in the checkout as the two ordered unit checkpoints when this session began; this session verified it and closed the tracker, Review log and handoff. The full-suite exceptions are recorded under Stamp.

## Files changed

U1 (`c384023a`): `crates/core/src/services/publish.rs`; `apps/desktop/src-tauri/src/commands/publish.rs`, `lib.rs`; `apps/desktop/src/services/publish.ts`, `bindings.ts`; `crates/testkit/tests/suite/cr27_page_view.rs`, `main.rs`.

U2 (`05779530`): `apps/desktop/src/features/workspace/PageView.tsx`, `usePhotosView.ts`, `PhotoPanel.tsx`, `WorkspacePage.tsx`, `workspace.css`, `__tests__/cr27_page_view.test.tsx`; `docs/guide/02_architecture.md`, `04_change_impact.md`.

Closure: `docs/implementation/plans/CR27_page_view.md`; this handoff. No mutation probes and no other paths changed in this session.

## Checkpoint SHA

1. U1: `c384023a` — `CHECKPOINT (not approved): CR27·U1 the page's photos from the publish rule (PV1)`.
2. U2: `05779530` — `CHECKPOINT (not approved): CR27·U2 the page view (PV2–PV6)`.

## Stamp

Checkout before closure: `186cc9a9`, clean; closure changes are documentation only. Commands ran sequentially, with no background cargo command.

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite cr27_page_view::` | 3 passed |
| `cargo test -p psm-desktop export_bindings` | 1 passed; generated binding present |
| `cd apps/desktop && npx vitest run src/features/workspace/__tests__/cr27_page_view.test.tsx` | 15 passed |
| `cd apps/desktop && npx vitest run src/features/workspace` | 30 files, 219 passed |
| `cd apps/desktop && npm run build` | pass |
| `cargo test --workspace` | stopped in `psm-illustrate` engine: 78 passed, 3 failed (`ic4_c4c_vision_scaled_mask`, `ic4_c4d_vision_empty_corner`, `id1_c2b_vision_cutout`). All fail because macOS Vision reports `Could not build inference plan` / failed to load its system ANE model. This is outside the CR27 perimeter, before the remainder of the workspace suite. |
| `cargo test -p psm-illustrate --test engine ic4_piece::` and `... id1_clearing::id1_c2b_vision_cutout` | same three system Vision failures in isolated reruns |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo fmt --all -- --check` | pass |
| `cd apps/desktop && npm run typecheck` | pass |
| `cd apps/desktop && npm test` | 249 files, 1826 tests passed; one failure in `cr15_quick_readers.test.tsx` (`cr15_c2b`: pinned photo image absent under full-suite load) |
| `cd apps/desktop && npx vitest run src/components/photo/__tests__/cr15_quick_readers.test.tsx` | 2 passed on isolated rerun; full-run failure is intermittent and outside CR27 |

## Manual try-out

1. Open a session with several Main photos, including a framed or split photo. Press G. The panel becomes twice as wide and shows the gallery pictures two per row, cover first, without tile badges or headings.
2. Click a picture to show it on the stage. Press G again to return to the normal sorting panel.
3. Hover the Page view button for its G hint. Turn Page view on, quit and reopen the app, then switch sessions: the choice remains on.
