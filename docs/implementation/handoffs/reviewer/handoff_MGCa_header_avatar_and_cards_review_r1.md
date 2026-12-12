---
plan: MGCa_header_avatar_and_cards
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# Review: MGCa_header_avatar_and_cards, round 1

**Verdict: APPROVED_WITH_NOTES.** The checks are green, all 51 rows have a test at their boundary that fails on a
wrong outcome, H1–H8 hold, and no assumption contradicts book 09D. Five notes went to the backlog; none blocks.

## Gate
- Tracker read `IMPLEMENTED`; checkpoints `c1d016c0` (U1), `94b87cc6` (U2), `9597870b` (U3) and the closing
  `d0e9eb75` are in `git log`.

## Verified correct
- **Perimeter.** `git diff --stat c1d016c0^ 9597870b` gives 34 paths, equal to the handoff's New / Edited / Deleted
  list. `d0e9eb75` holds only the implementer handoff and the plan file. The plan's "must stay green unchanged" suites
  are untouched.
- **Checks (Review mode, once, code tree `9597870b`):** `npx vitest run src/features/manager src/features/sessions
  src/features/shell src/components/settings-kit src/phone` gave 99 files and 809 tests, 0 failed. `npm run typecheck`
  is clean. The implementer's full stamp (build, typecheck, `npm test` 309 files / 2232 tests) stands. No Rust changed.
- **Header** (`Header.tsx`): the picker and indicator lines are gone from both variants. `<ManagerAvatar />` is the
  last child of `PageHeader` in all three cases (Sessions page after `New session`; session after the `menu` slot;
  Unassigned after `Assign product`). Exactly one Manager element per variant, and it renders nothing without
  `key_stored`.
- **`needsAttention`** names exactly §12 DOT's states:
  - true when completions are held;
  - true when the state is off with a note outside {null, `disabled`, `not_configured`};
  - true for `wake_refused`, `offline`, `wake_failed`, `wake_too_long`, `unavailable`;
  - false for D24's states.

  `stateView` is byte-unchanged (the `texts.ts` diff only adds).
- **Panel** order and texts match §12 AV:
  - `Nobody` appears only with ≥ 2 photographers (D18).
  - The action item appears only for the `continue` / `retry` kinds. `settings` / `link` fold into `Manager settings`
    (D16).
  - Toasts keep MG2 / MG5's texts.
  - A pick is written through `writeAnswer`.
- **`useTrackerView`** uses one 4 000 ms timer owned by one effect keyed on `holding`. A second `resumed` doesn't
  restart it, a StrictMode re-run restarts and clears it, and there is no `setInterval`.
- **`resultLine`** is byte-identical to the old inline shop line whenever the SKU is non-empty (same barcode rule,
  same folded suffix). Manager's Mac hits go through `ResultCard` and `Thumb`, which asks for the preview only (only
  when `has_preview`; otherwise the type's or title's letter). Phone hits go through the moved `ItemRow`; shop and Mac
  rows render as before. No swatch request is left in the window.
- **`switchNote`** = §12 SN. `complete` (note is null) equals the old rule for every setting a save can produce.
- **Tests:** each row's test asserts exact values at the row's boundary (rendered kit part, `<Header />`,
  `<ManagerAvatar />` panel, `<NewSessionDialog />`, the phone on `FakeMac`, `<ManagerPage />`), and each would fail
  on a wrong outcome. For example, C8(a) pins the 4 s end at 3 999 / 4 000 ms, C9(a)/(b) go through the full state
  tables, and C10(a) compares the whole element tree with the Mac row's. The re-derived `mg8_*` assertions are exactly
  the declared old → new list.
- **Kit and look rules:** no inline style and no literal colour added (diff grep). The kit parts use `sk-` classes
  only. The dot uses the existing `--danger` token.
- **H1–H8:** a frontend-only change: no external write, no RAW access, no UI automation, no platform concept in core,
  no logic tied to Tauri. The suite uses no network and no Manager.
- **Guide:** 02 and 04 are updated for the avatar, the kit additions and the cards. The remaining `has_swatch` lines
  in 02 describe the backend, which MGCb changes.
- **Deviations accepted:** C7(c) (Radix focuses the first item on keyboard open) and C10(a) (cmdk's check mark on
  every row). Both keep the row's outcome.

## Findings
None blocking (B1–B4: none).

## Assumptions (none contradicts the intention)
The 14 implementer assumptions were read against 09D §4, §5, §6.4 and master plan §12. All are within the delegated
choices or the smallest option. The narrative reports them in plain words. Two are surfaced as owner-look notes:
assumption 4 (`Nobody` never checked) and the SKU shown twice on a Manager card (D20 as planned).

## Notes written to backlog
In `docs/implementation/backlog_manager/MGCa_header_avatar_and_cards.md`, with a summary line in
`docs/implementation/backlog.md`:
1. A Manager card names its SKU twice: the title and the line on the Mac, the SKU and the title on the phone. This
   is what the plan asked for; an owner look.
2. `Nobody` is never shown checked, so with nobody chosen the panel has no check. Owner look.
3. `mgca_c5c` and `mgca_c9d` assert call counts on boundary mocks (`workSettingsGet` once, `workState` twice). These
   would change with the refetch policy. Drop them the next time the file is touched.
4. The avatar size, dot position, bare trigger ring and wrapped panel pill are not checked in WebKit. Covered by the
   Manual try-out.
5. Plan lesson: C7(c)'s keyboard path and C10(a)'s row tree were written against the wrong DOM. Check Radix and cmdk
   structure when writing rows.

**Carry-forward dispositions:**

| Note | Destination |
|---|---|
| 1, 2, 4 | the owner's Manual try-out |
| 3 | the next edit of `mgca_avatar.test.tsx` |
| 5 | coordinator (plan lessons) |

## Lessons for the plans
- A row that names a keyboard path through a Radix menu should name the outcome, not the keys: Radix's focus on open
  differs between pointer and keyboard.
- A row that names a DOM tree inside a `components/ui` part should allow for the part's own decorations, or name the
  comparison ("the same tree as the shop row") rather than a literal child list.

## Write perimeter (this session)
- New: this handoff; `docs/implementation/backlog_manager/MGCa_header_avatar_and_cards.md`.
- Edited:
  - `docs/implementation/plans/MGCa_header_avatar_and_cards.md` (the Tracker line, and the Review r1 entry appended);
  - `docs/implementation/backlog.md` (one appended line);
  - `docs/implementation/narratives/MGCa_header_avatar_and_cards.md` (the planning draft, replaced by the final
    narrative).
- No production or test code touched; no probes (the mutation regime is off, flow §4); no commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
