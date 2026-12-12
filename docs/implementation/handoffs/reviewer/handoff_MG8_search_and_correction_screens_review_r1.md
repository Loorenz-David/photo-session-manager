---
plan: MG8_search_and_correction_screens
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MG8 — Search group and correction screens: review r1

**Verdict: APPROVED_WITH_NOTES.** No blocking finding (B1–B4). Five notes, all in the backlog.

Gate: tracker IMPLEMENTED; checkpoints `fd4cf80f` (U1), `ad6e5704` (U2), `54ad42f0` (U3) and close `3ed0889a` exist in
`git log`; worktree clean at start.

## Verified correct
- **Perimeter.** `git show --stat` of each checkpoint equals the handoff's declared files: production 18, tests 5
  (4 new + the one re-derived `cr31_c7c` expectation in `cr30_read_guard.test.ts`), guide 2, plan + handoff. The four
  files outside the plan's lists (`manager.css`, `phone/state.ts`, `readGuard.ts`, `cr30_read_guard.test.ts`) are
  disclosed deviations, and each is needed (styles, the phone's text table, the inherited read guard). No Rust file,
  no binding.
- **Checks (once).** `cd apps/desktop && npx vitest run src/features/manager src/features/sessions src/features/health
  src/lib/query src/phone` → 685 passed in 82 files. `src/phone` was added to the Review mode because U3 changes it.
  `npm run typecheck` → clean. The implementer's closing stamp (build, typecheck, `npm test` 2206 passed in 307 files)
  stands; nothing contradicts it.
- **C1–C3 (Mac group).** Asked once per debounced trimmed text of 3…128 characters. Only the latest ask's answer for
  the box's current text is shown or folded. The fold is the Mac's (`foldItemsSupplier`, keys `mac:<id>` /
  `shop:<external_id>`), re-asked when any of the three answers changes. Stale fold answers are dropped. `off` → no
  group; `unavailable` → the note; Mac and shop rows unchanged. Waking listens to `work_search_ready` only while
  waiting, for the current text only. Stop on close runs once, only if Manager was asked.
- **C4 (picking).** Unfolded hit → the prefilled new-item step → `itemPickSupplier({folded: null, …})` → the same
  `proceed` as `createAction`. Folded row → `itemPickSupplier` with `{kind:'item'|'shop'}`, then opens as that row. A
  refusal shows in the dialog's existing alert. The `folded` shape is the generated binding's (§4.6's three cases).
- **C5 / C11(b) (images).** Only a `data:` answer is put in an `<img>`; anything else leaves the neutral tile. No
  `https:` image source in `features/manager/` or the phone group (grep, non-test).
- **C6–C7 (correction).** Offered only when `workItem` says `correctable` (backend: tracking configured and a stored
  `photographyRef`, `correction.rs`). Nothing is sent before confirmation, and a second send is guarded. Answers follow
  §4.9 and D10. Waiting re-reads at `work_changed`, which the backend emits when the wake ends
  (`wake.rs` `ended_corrections`). Close after sending → `workCorrectionStop` once; Cancel sends nothing.
- **C8–C9 (held, Health, kit).** The section is absent for `[]`. §4.9's six reasons are matched word for word, plus the
  footnote. Health's name is added. Kit `Dialog` / `ItemList` / buttons / `StatusPill`, with no inline style.
- **C10–C13 (phone).** Same 3…128 rule at the shop's pace; the old request is aborted. Waking re-asks every 3 s only
  while the box holds the text. The fold comes from the Mac on each hit. Unfolded tap → prefilled `NewItemSheet` →
  `{kind:'supplier', folded:null}`; folded row → `{kind:'supplier', folded}` directly. C13(a)'s `sku_collision` input
  is the real wire code: `crates/integrations/src/phone/wire.rs:29` maps `SkuInShop` to it.
- **Tests.** Each of the 33 rows has one test at its boundary (dialog, menu, page, phone screen over the fake Mac),
  asserting the exact outcome; each would fail on a wrong outcome. No orphan tests. The fold is never computed in
  TypeScript.
- **Hard constraints H1–H8.** No backend change. The only write to Manager (the correction) follows an explicit
  confirmation. No network in tests. No key in the window.
- **Assumptions (14).** None contradicts 09D. They are all reported to the owner in the narrative's "Choices made for
  you".

## Findings
None blocking. (Notes below.)

## Notes written to backlog
In `docs/implementation/backlog_manager/MG8_search_and_correction_screens.md`, with a pointer line in
`docs/implementation/backlog.md`:
1. Held completions on Settings → Manager are kit `ItemList` buttons with a no-op `onSelect`. They look clickable and
   do nothing.
2. If the box drops under 3 characters while Manager wakes, the Mac's old search stays a joiner until the dialog
   closes. The cost is one extra search after `READY`, and nobody sees it.
3. `mg8_c13b` also asserts on source text (`style=` in the component source; a `phone.css` slice from a comment
   marker). This is implementation-coupled; the DOM half proves the row.
4. `CorrectionDialog` borrows `sessionDeletePreview` for its SKU, which is a hidden coupling.
5. Lesson for the plans: the plan's unit table, its "2 units" line and `master_plan_manager.md` §7 still say 2 units /
   9 criteria / 23 rows, but the file holds 3 / 13 / 33. The Review mode omits `src/phone`.

**Carry-forward.** Notes 1, 3 and 4 → the next Manager or Settings-kit screen pass. Note 2 → none unless seen. Note 5 →
the coordinator at milestone close.

## Write perimeter
- `docs/implementation/plans/MG8_search_and_correction_screens.md`: Tracker line → APPROVED; Review log entry appended.
- `docs/implementation/narratives/MG8_search_and_correction_screens.md`: rewritten from the planning draft.
- `docs/implementation/backlog_manager/MG8_search_and_correction_screens.md`: new.
- `docs/implementation/backlog.md`: one line appended.
- This handoff.
- No production or test file touched. No probe applied (flow §4: the regime is off). No database or settings state
  changed. Nothing committed (the runner commits).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
