---
plan: MGCd_sku_box_follows_type
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-14
actor: opus
---

# Review r1: MGCd_sku_box_follows_type

**Gate.** The tracker showed `IMPLEMENTED`. Checkpoints `7360fe90` (U1) and `0f290985` (U2), plus the closing commit
`b6c9e02a`, are all in `git log`. The gate passed.

## Verified correct

- **Perimeter.** `git diff --stat 7360fe90^ 0f290985` lists exactly the 16 declared paths:
  - 7 production files: `NewSessionDialog.tsx`, `phone/api.ts`, `phone/state.ts`, `NewItemSheet.tsx`,
    `SessionsScreen.tsx`, `ManagerGroup.tsx`, `readGuard.ts`;
  - 2 new test files;
  - 5 re-derived test files;
  - 2 guide files.

  The closing commit changes only the plan's tracker and log and the implementer handoff. None of the "must stay green
  unchanged" files changed.
- **Checks.** Each ran once, on the tree at `32c737a3`:

  | Command | Result |
  |---|---|
  | `cd apps/desktop && npx vitest run src/features/sessions src/features/manager src/phone src/lib/query` | 90 files, 762 passed |
  | `npm run typecheck` | clean |
  | `npx vitest run` on the two files the implementer called flakes (`l4_label_result`, `p33_split_grid`) | 19 passed |

  The implementer's closing stamp stands (build and typecheck green; `npm test` 2346/2348). Its two failures are
  timing flakes in files this phase did not touch, and both pass when run alone.
- **Mac (FT.1–FT.5).**
  - `skuTyped` is kept as both state and a ref.
  - The SKU input's `onChange` sets it. It is reset on open, in `pickHit`, and on the Create row.
  - `follows = !skuTyped && !picked?.sku`, and the settled type is `useDebounced(itemType, SKU_CHECK_DEBOUNCE_MS)`
    while it equals `itemType`.
  - There is exactly one follow effect, over `[open, settledType, follows]`. It applies `proposal ?? ''` only for its
    own run, and only while the box is untyped. A rejection is swallowed.
  - The open effect and `pickHit` no longer call `nextSku`.
  - A hit with its own SKU sets the box to it, and nothing follows.
  - The markup and `ItemTypePicker` are unchanged.
- **Phone (FT.1–FT.6).**
  - `proposeSku` sends `GET /items/sku?item_type=<encoded>` and is registered as `ON_DEMAND` with the plan's reason.
  - `NewItemSheet`:
    - has one follow effect (a `SKU_FOLLOW_MS = 250` timer, a run flag, and a typed ref), and does not ask while the
      type is empty;
    - the box is `input.ph-step-input.ph-mono` (classes that already exist), labelled by the existing "SKU" label,
      with placeholder `TEXT.skuPlaceholder = 'Required'`;
    - Start is disabled while the box is empty or blank, and sends the trimmed value.
  - `SessionsScreen`:
    - a refused facts read sets `NO_FACTS` and still calls `onError`;
    - the heading reads `New item` or `New item · <SKU>` whenever `fresh !== null`;
    - both sheets render once `fresh !== null`;
    - a hit starts from its own SKU, else the facts' SKU, with `follows={picked.sku === null}`;
    - `propose` refuses a `sku` that is neither a string nor `null`;
    - `skuOf` is removed.
  - `ManagerGroup` has no `canStart` prop, and its rows are never disabled.
  - No new class, inline style or colour was added.
- **Rows.** All 30 rows have a test at the boundary the row names: the dialog's DOM, `createItem` or
  `itemPickSupplier`, the phone's DOM, or the requests and posts `FakeMac` received. Each test asserts the exact outcome
  and would fail on a wrong one. Examples:
  - C1(f) would see `'Din'` asked without the settle delay.
  - C3(a) and C8(d) resolve the older ask last, so a missing run guard would overwrite the box.
  - C2(c) and C8(c) would lose the typed text without the typed guard.
  - C8(g) "malformed" would empty the box without the shape check.
  - C6(a) and C6(c) would fail with the old `freshSku !== null` and `canStart` gates.
  - C8(e) checks that nothing is asked before `SKU_FOLLOW_MS` has passed and that the right type is asked after it.

  Where several rows share one test (C1(b)–(e), C2(a)+(d), C4(a)+(b), C4(c)+(d), C7(b)+(c)), the rows chain, and each
  is asserted at its own step.
- **Re-derivations.** `mg8_c4b`, `mgca_c11b` (renamed) and `mgca_c11c`, `cr24_c10a`, `mg8_c12a` and `mg8_c12b` change
  only what the plan declares. The posted bodies are unchanged. `cr31_c7c` gains `proposeSku` in its exact
  `ON_DEMAND` list. The plan did not declare this, but the implementer disclosed it, and it follows from the plan's own
  task U2·1. It is not a finding; there is a planning note about it in the backlog.
- **Guide.** The `02_architecture.md` dialog and phone start lines and the `04_change_impact.md` item-commands row are
  updated as the plan lists.
- **Assumptions.** None contradicts 05B "Where it shows" or 09D §5:
  - (1) The settled type must equal the current type. This keeps the FT.3 open ask at `''`.
  - (2) The box is not cleared between a hit pick and its answer.
  - (3) Nothing is asked for an empty type (FT.3).
  - (4) A malformed answer counts as a failure (FT.5).
  - (5) A run flag is used instead of an abort (FT.2, "latest ask").

  The narrative states each one in plain words.
- **H1–H8 hold.**
  - H1: the box only fills itself; creating still takes the photographer's press, and the create-time checks are
    unchanged.
  - H8: the follow rule is screen behaviour, and the proposal logic stays in the backend's shared action.
  - No Rust file changed. No live service is in the suite: the Mac's services are mocked and the phone uses `FakeMac`.

## Findings

None blocking (B1–B4). This review applied no mutation probes and made no production edits. To check one note, it
added a scratch test file, `apps/desktop/src/features/sessions/__tests__/zz_reviewer_scratch.test.tsx`, ran it, and
deleted it; `git status` was clean afterwards.

## Notes written to backlog

All four are in `docs/implementation/backlog_manager/MGCd_sku_box_follows_type.md`, the location the plan names:
1. **A stray ask on reopen.** A reopened Mac dialog makes one ask for the previous session's type before its reset
   lands. The answer is dropped, so the box is never wrong, but the ask is wasted work that can reach the shop and
   Manager. The scratch test confirmed it: the calls were `['Sofas'], ['']`.
2. **A stale value after a pick.** Picking a Manager hit without a SKU keeps the box's previous value until its type
   answers. Pressing Create inside that fraction of a second sends the old value. This is assumption (2).
3. **Planning lesson.** A plan that adds a phone API export must declare the `cr31_c7c` re-derivation.
4. **Carried from MGCc.** A hanging Manager can make each type change take up to 15 s to fill the box.

## Write perimeter (this session)
- `docs/implementation/handoffs/reviewer/handoff_MGCd_sku_box_follows_type_review_r1.md` (this file)
- `docs/implementation/plans/MGCd_sku_box_follows_type.md` (Tracker line → APPROVED; Review log entry)
- `docs/implementation/narratives/MGCd_sku_box_follows_type.md` (rewritten from the planning draft)
- `docs/implementation/backlog_manager/MGCd_sku_box_follows_type.md` (new)
- The scratch test file named under Findings was created and deleted (no trace). No production file was touched, no
  commit was made, and there is no archgraph delta.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
