---
plan: MGCa_header_avatar_and_cards
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: fable
---
# Handoff — MGCa_header_avatar_and_cards, implement r1

All three units are built and committed; the closing gate ran once and is green. No Rust file changed. The look was
not checked in a real window (jsdom does no layout): the Manual try-out is the first look at sizes and the dot's place.

⚠ OWNER DECISIONS REQUIRED (0): none.

## What was built
- **A quiet header.** In both headers the "Who's shooting?" picker and the tracking pill are gone. The only Manager
  element is a round avatar with the initial of the photographer shooting, at the far right (after **New session**;
  after the **⋯** menu in a session; after **Assign product** in Unassigned). It appears once a key is stored; with
  nobody chosen it shows a person mark.
- **The dot.** A small dot sits on the avatar only when something is wrong: Manager refused tracking, Manager cannot be
  reached or its start failed or gave up, or completions are held. Not for tracking off by choice, starting Manager,
  idle, another device tracking, or tracking itself.
- **The panel.** Clicking the avatar shows the tracking state in words (and "n completions waiting"), the state's one
  action as the first item (Continue, Track here, Try again), who is shooting with a check beside the name (and
  **Nobody** when two or more are listed), and **Manager settings**.
- **One kind of card in the search.** In New session, Manager's hits are drawn by the same component as shop and Mac
  results: the picture (Manager's preview, else a letter), the SKU in bold, and a line such as
  `PSMT-01 · Armchair · in Manager`. On the phone they are the same row as a shop hit, with the preview as a cover. No
  article number, category, fabric or swatch on either.
- **The switch says what is missing.** Settings → Manager's Time tracking note reads, for example, `Needs a
  photographer and a pause reason` or `Choose who's shooting in the header`.
- Kit: `Avatar` (with its optional dot) and optional `Menu` props (`header`, `checked`, `heading`, `separatorBefore`,
  `bare`). Guide files 02 and 04 updated.

## Tests → criterion rows (51 rows, 51 tests, one each)
| File | Tests | Rows |
|---|---|---|
| `components/settings-kit/__tests__/mgca_kit.test.tsx` | `mgca_c1a`…`c1d`, `mgca_c2a`…`c2d` (8) | MGCa·C1(a–d), C2(a–d) |
| `features/manager/__tests__/mgca_avatar.test.tsx` | `mgca_c3a`…`c3d`, `c4a`…`c4d`, `c5a`…`c5e`, `c6a`…`c6f`, `c7a`…`c7d`, `c8a`…`c8c`, `c9a`…`c9d` (30) | MGCa·C3–C9, row for row |
| `features/manager/__tests__/mgca_cards.test.tsx` | `mgca_c10a`…`c10d` (4) | MGCa·C10(a–d) |
| `phone/__tests__/mgca_phone_cards.test.tsx` | `mgca_c11a`…`c11c` (3) | MGCa·C11(a–c) |
| `features/manager/__tests__/mgca_switch_note.test.tsx` | `mgca_c12a`…`c12f` (6) | MGCa·C12(a–f) |

Boundaries: C1–C2 the rendered kit parts; C3–C4 `<Header />` in its three cases; C5–C9 the rendered `<ManagerAvatar />`
and its opened panel; C10 `<NewSessionDialog />`; C11 the phone app on the `FakeMac`; C12 `<ManagerPage />`. Commands
are mocked at `@/services/work` (Mac) and the Mac's answers (phone). No separate unit tests: the core mechanisms
(`initial`, `useTrackerView`, `needsAttention`, `resultLine`, `switchNote`) are each exercised by their rows.
Two rows are tested with a small difference from their wording; see Deviations (C7(c), C10(a)).

## Assumptions
1. `Menu` gets one more optional prop than the registry lists, `bare` (D22 leaves "how" to the kit); a bare trigger's
   `aria-label` is also its `title`.
2. Avatar 26 px in the kit's fill and ink tokens; the dot is `--danger` with a `--color-bg` ring. No new colour.
3. A checked item's check is drawn by `kit.css`, so the item's text stays its label.
4. `Nobody` is never shown checked; with nobody chosen no item is checked.
5. With an action item present, `Who's shooting?` follows a separator; `Manager settings` has a separator before it
   only when an item precedes it.
6. Idle with held completions: the state block holds only the held line.
7. In the panel the pill's words wrap (two layout rules in `manager.css`) instead of ending in an ellipsis.
8. `useTrackerView()` answers `{ state, view }`; during the 4 s of "Tracking resumed" the dot follows the real state.
9. `resultLine` leaves out an empty SKU; the old shop line began with ` · ` in that one case.
10. Manager's rows carry `aria-busy` while a session is opening, as shop rows do.
11. `data-manager-image` is gone from both Manager groups; the phone still asks the preview of every hit (its hit has
    no `has_preview`).
12. `switchNote` decides whether the switch may turn on; it differs from the old rule only for settings no save can
    produce. `TEXTS.switchNeeds` removed, `TEXTS.choose` added.
13. C11(b)'s "before the New item facts arrived" is played as `GET /items/new` failing.
14. Actor recorded as `fable` (the plan's implementer), not `codex` as the prompt template says.

## Deviations
- **C7(c), plan wording.** Opened by the keyboard, Radix focuses the first item, which is Continue; the row's
  "ArrowDown to Continue" would move off it. The test asserts the focus is on Continue after Enter, then Enter →
  `workContinue()` once. Outcome unchanged.
- **C10(a).** The row's tree names two children; `components/ui/command`'s item appends its check mark to every row.
  The test asserts the two spans in order and that the whole element and class tree equals the Mac row's.
- **Perimeter, one line.** `components/settings-kit/Menu.tsx` (a U1 file) was edited again in U2's commit (the bare
  trigger's `title`).
- Declared re-derivations of `mg8_search_group.test.tsx` and `mg8_phone_manager.test.tsx`, old → new per test, are in
  the plan's Review log entry. `mg8_c5b` was renamed (`…_leaves_the_letter_tile`).

## Files changed (the session's whole write perimeter)
New: `apps/desktop/src/components/settings-kit/{Avatar.tsx, __tests__/mgca_kit.test.tsx}`;
`apps/desktop/src/features/manager/{ManagerAvatar.tsx, useTrackerView.ts, __tests__/mgca_avatar.test.tsx,
__tests__/mgca_cards.test.tsx, __tests__/mgca_switch_note.test.tsx}`; `apps/desktop/src/features/sessions/ResultCard.tsx`;
`apps/desktop/src/phone/components/ItemRow.tsx`; `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx`; this
handoff.
Edited: `apps/desktop/src/components/settings-kit/{Menu.tsx, kit.css, index.ts}`;
`apps/desktop/src/features/shell/Header.tsx`; `apps/desktop/src/features/manager/{texts.ts, manager.css,
ManagerGroup.tsx, ManagerPage.tsx, __tests__/mg8_search_group.test.tsx}`;
`apps/desktop/src/features/sessions/{NewSessionDialog.tsx, ResultThumb.tsx}`;
`apps/desktop/src/phone/components/{SessionsScreen.tsx, ManagerGroup.tsx}`; `apps/desktop/src/phone/{api.ts, state.ts,
phone.css, __tests__/mg8_phone_manager.test.tsx}`; `docs/guide/{02_architecture.md, 04_change_impact.md}`;
`docs/implementation/plans/MGCa_header_avatar_and_cards.md` (Tracker line, Review log entry).
Deleted: `apps/desktop/src/features/manager/{PhotographerPicker.tsx, TimeIndicator.tsx, __tests__/mg2_picker.test.tsx,
__tests__/mg5_header.test.tsx, __tests__/mg5_indicator.test.tsx}`.
No Rust, bindings, storage or tool-recorded state changed. No probe files (the mutation regime is off).

## Checkpoint SHA
1. U1 `c1d016c0` — kit avatar and menu additions.
2. U2 `94b87cc6` — the header avatar, its dot and its panel.
3. U3 `9597870b` — the same cards (Mac, phone), the switch's note, guide.
4. Closing documents (Tracker line, Review log, this handoff): the commit after `9597870b`; its SHA is in the final
   message and `git log` (a file cannot name its own commit).

## Stamp
Tree: `9597870b`, `git status --porcelain` empty before and after. One command after the other, once:
| Command (in `apps/desktop`) | Result |
|---|---|
| `npm run build` | ok |
| `npm run typecheck` | ok, 0 errors |
| `npm test` | 309 files, 2232 tests passed, 0 failed (before this milestone: 307 / 2206) |

Unit commands, each green before its checkpoint: U1 `npx vitest run src/components/settings-kit` (58 tests); U2
`npx vitest run src/features/manager src/features/shell src/components/settings-kit` (204); U3 `npx vitest run
src/features/manager src/features/sessions src/phone` (674); `npm run typecheck` after each. No cargo command was run:
no Rust file changed. Pre-existing failures: none. The commit after the stamp changes documents only.

## Manual try-out
As the plan's Manual try-out (local Manager up, dev app on scratch data, Settings → Manager configured):
1. Sessions page: no "Who's shooting?" text and no pill; a round avatar with a letter after **New session**. In a
   session it is after **⋯**.
2. Click it: the name with a check, **Nobody**, **Manager settings**. Pick the other photographer.
3. Open `PSMT-01`'s session, click in the window, open the avatar: **Tracking · PSMT-01**.
4. `tools/manager_local/run.sh sleep`, keep working, open the avatar: **Starting Manager…** with its step, then
   **Tracking · PSMT-01**.
5. **New session**, type `PSMT`: the "In Manager" rows look like the others (`PSMT-01 · Armchair · in Manager`); the
   same on the phone.
6. Choose **Nobody**, open Settings → Manager: the note reads **Choose who's shooting in the header**.
7. Turn Time tracking off: the panel says **Time tracking off**, no dot.
8. Paste a wrong key and open a session: a dot on the avatar, the panel says **Time tracking unavailable**. Remove the
   key: the avatar disappears.
Worth a look while there, because tests cannot see layout: the avatar's size beside the header buttons, the dot's
place, and the long "Starting Manager…" sentence wrapping inside the panel.
