---
plan: MG2_settings_page
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-11
actor: opus (pipeline-reviewer)
---
# Handoff: MG2_settings_page, review r1

**Gate passed.** The tracker read `IMPLEMENTED`. Checkpoints U1 `e182f23d`, U2 `edee640d`, U3 `7e22055a` and close `023ccedf` are in
`git log`. Authorities read: `docs/process/flow.md`, `master_plan_manager.md` §3, §4.6, §4.8, §4.9, §6,
`master_plan_settings.md` KT, SH, book 09D §1, §4, MC-MG16, cards 1 and 7, chapter 01 H1–H8, the plan and the implementer handoff.

## Verified correct
- **Perimeter.** `git diff --stat e182f23d^ 7e22055a` has 25 paths, and they match the handoff's declared list (plan and handoff are in
  the close commit). Nothing extra and nothing missing. The one path outside the plan's lists, `t1_settings_drawer.test.tsx`, is
  a disclosed re-derivation of the declared kind: one name added to a pinned category list. It is accepted and recorded as a plan lesson.
- **Checks (Review mode, run once by the reviewer).** `npx vitest run src/components/settings-kit src/features/manager
  src/features/settings src/features/shell src/lib/query` gave 88 files and 578 tests passed. `npm run typecheck` was clean. The implementer's
  closing stamp stands: build, typecheck, `npm test` 298 files / 2149 tests.
- **Rows (24/24).** For each row I read the production code first, then its test. Every test observes the row's outcome at the row's
  boundary and would fail on a wrong outcome:
  - C1(a)–(b): `role="status"`, exact text, `data-tone` ×3, the spinner only for `busy`, one click gives one call, and the detail sits outside the status.
  - C2(a)–(d): with a key stored, eight dots and no `input`. Enter gives `onSave` calls `[['mk-1']]` on a `type="password"` input, which is then cleared. Esc gives no call and returns to the mask.
    The dialog's Cancel gives 0 calls and Remove gives 1.
  - C3(a)–(b): the `Manager` index is Pricing + 1 in the real `SettingsPage`, and the click shows the `h2`. Not connected shows a neutral pill, a disabled switch and the exact hint.
  - C4(a)–(c): the exact patch `[[{ server }]]` and `Saved`. A refusal shows in the field's cell, keeps the typed value and shows `Not saved`. `workKeySet`
    gets `[['mk-1']]`, the dots show, and `mk-1` is in no markup and no input value.
  - C5(a)–(c): five answers, each with exact text and tone. The workers are not asked at open, the offered list is only `photographer-b`, and the exact
    photographers patch is sent. When the Mac is asleep, its text replaces the select, and there is 1 call until the button is pressed again (then 2).
  - C6(a)–(b): the reasons are asked with `wrk-a`, the exact `pause_reason` patch is sent, and the field shows the name. The switch is enabled only when
    key, current and reason are all present. That mirrors `WorkService::save` (`crates/core/src/services/work/mod.rs:271`). The `{ enabled: true }` patch is sent.
  - C7(a)–(c): `0` shows the range text in the field's cell with no call, and `25` sends the exact patch. The off reason shows under the pill, not in it.
    All 10 buttons, both selects, the switch and the single pill carry kit classes, and there is no inline colour.
  - C8(a)–C10(a): these run on the real `Header` in both variants, with the picker before `CameraDot` and the exact item list. In C8(b) the pick never
    resolves, so the button can change only through `work_changed` → the bridge → `invalidateQueries(['work'])`. Remembered:
    no call. Nobody: `[[null]]`. Without photographers there is no picker in either variant, checked after the settings are kept.
- **Review-mode reads.** `features/manager/manager.css` is layout only. The new `kit.css` rules use tokens and the radii the kit
  already uses (`999px`, `50%`). `StatusPill` and `SecretField` name nothing of Manager. No component receives a key value: the page
  passes `stored={key_stored}`, and `SecretField` has no value prop.
- **H1–H8 and secrets.** H1: only owner-initiated settings saves; Manager's lists are reads. H2–H6: untouched. H7/H8: no Rust,
  core or Tauri change; the logic lives in the backend and the window only mirrors it. No live service in the suite
  (`@/services/work` is mocked, Tauri `listen` is mocked). The fixture key `mk-1` is made up and the key never reaches the window.
- **Assumptions.** None contradicts 09D:
  - Assumption 1 (the switch needs a photographer *picked as shooting*) follows the plan's mirror rule and MG1's backend; card 1 puts the pick in the header. Its effect on the try-out order is reflected in the narrative.
  - Assumption 4 (the reasons are re-asked after a person's step) keeps "never on a timer" (wake §2.3).
  - The rest are small texts and placements, listed in the narrative.
- **Guide.** 02 §Frontend structure, 03 §Design and UX rules and 04 §Settings kit / Manager rows are updated for the changed area.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
`docs/implementation/backlog_manager/MG2_settings_page.md` is the plan's named home for reviewer notes. There are 7 notes:
1. The page keeps a local copy of the last Test answer and prefers it over the Mac's `status.connection`. After MG3, a 401 could leave
   `Connected` beside "Manager refused the key". Route: MG3/MG5.
2. The switch hint does not point to the header pick when that is the only thing missing; the plan's try-out stalled on it. Route:
   orchestrator/owner (it is offered in the narrative's choices).
3. A refused address or idle value is sent twice (Enter, then blur).
4. The photographer rows are focusable buttons that do nothing.
5. Plan lesson: the declared re-derivations missed `t1_settings_drawer.test.tsx`.
6. "Nobody" in the header turns tracking off in one click (MG1's note, now reachable). Route: orchestrator before MG3. The narrative says it.
7. Never seen in the running app (layout at 924 × 640, the picker's place in the header). Route: owner try-out.

## Write perimeter (this session)
- `docs/implementation/plans/MG2_settings_page.md`: the Tracker line (→ APPROVED) and the Review r1 entry in the Review log.
- `docs/implementation/narratives/MG2_settings_page.md`: rewritten from the planning draft.
- `docs/implementation/backlog_manager/MG2_settings_page.md`: new.
- This handoff.

No production or test file was touched. No probe was run, because the mutation regime is off. No commit was made; the runner commits these files.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Two optional preferences are offered in the narrative's "Choices made for you": how the first photographer gets picked, and whether picking again resumes tracking. They are not gates. The second must be settled by the orchestrator before MG3, per MG1's note.
