---
plan: uc_illustrator
role: plan
round: 1
state: DONE
date: 2026-12-16
actor: Claude Opus 5.5 (pipeline-planner, implementation-planner doctrine; orchestrated)
---
# Usage corrections 2026-12-16, lane I (the illustrator) — plans for UC1–UC11, UC14

**Summary.** A master plan (`master_plan_uc_illustrator.md`) whose contracts LF, CD, RT, QS, FP, FU, DL, PM, MV, CS,
RV, FR (§6) stand in for the mechanism inventory (as for the illustrator track), a names registry (§4), what planning
found in the code (§5), 17 delegated choices decided once (§7), the declared re-derivations with old/new (§8), and
five milestone plans in the units format of flow §10 with the fixed ids. Gate: the intention map is RATIFIED and
`book/08D_dimension_illustrator.md` is RATIFIED with §27 (E39), §28 (E40), §29 (E41); changelog E39–E41 present. Every
plan was grounded in the code at `bbd5adc9` (cited paths verified to exist or marked new). Lane R (UC12–13, UC15–20)
is not planned here. No owner card: every open point was settled inside the owner's decisions as a delegated choice
or assumption.

Counts (computed from the plan files): 5 milestones, 8 units, 50 criteria, 117 rows; every unit ≤ 8 criteria.
| Milestone | Units | Criteria | Rows | App files | Projection | Implementer |
|---|---|---|---|---|---|---|
| UCa_illustrator_runtime | 2 | 11 | 36 | yes | no | runner default |
| UCb_illustrator_status_screens | 1 | 7 | 19 | yes | no | opus |
| UCc_illustrator_accuracy | 2 | 14 | 31 | U1 no (engine crate), U2 yes | no | runner default (difficulty high) |
| UCd_drawings_in_review | 1 | 7 | 8 | yes | no | opus |
| UCe_drawing_framing | 2 | 11 | 23 | yes | **yes** | opus (difficulty high) |

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Phase map (plain lines)
- UCa_illustrator_runtime — corrections UC1 (no local fallback, backend), UC2, UC3 (data), UC4 (data), UC5, UC6, UC7.
  Depends on: none.
- UCb_illustrator_status_screens — UC1 (the Settings switch), UC3 and UC4 on screen (card words, refusal words, the
  drawing pill, the ready toast). Depends on UCa.
- UCc_illustrator_accuracy — UC8 (parts), UC9 (measured values, setup words, advice list), UC10 (cut-out first,
  silhouette crop, position/fill backstop). Depends on UCb.
- UCd_drawings_in_review — UC14. Depends on UCc. Shares `FormDialog.tsx`/`AiReviewTab.tsx` with lane R (master plan
  §9 shared-file rule).
- UCe_drawing_framing — UC11. Depends on UCd. **Before its projection and implementer:** the orchestrator merges
  `origin/main` (lane R) into `feature/uc-illustrator` and regenerates `bindings.ts`.

## Findings the orchestrator should know (no owner action)
1. **UC9 has no shipped guide to fix.** No Original guide or line spec ships in code; the owner's guides are his data.
   Book §28.3 is therefore met by new words in the Views assistant's instruction plus a read-only `guide-advice`
   command (D14); stored guides are never rewritten. If the owner wants his guides rewritten automatically, that is a
   new request.
2. **The measuring page never shows a session drawing.** It reads the guide's examples (`AppHandles::measuring_drawings`,
   `example_get`). §28.5's "the measuring page shows the framed drawing" is met by Keep as guide keeping the framed
   drawing (D17, FR.4); the book wording could be tightened at the next fold-back.
3. **Book "one end can be found on the outline (extent or gap rule)" (§28.2)** is read as "one end is known, the other
   derived from the measured length" (MV.3). A line with no end known stays unplaced.
4. **Queue position counts research and writer runs** (one app-wide line), so "1 before it" may be another session's
   research (D6).

## Files written (full write perimeter: documents only; no code, no book, no archgraph, no commit)
- `docs/implementation/master_plan_uc_illustrator.md` (new)
- `docs/implementation/plans/UCa_illustrator_runtime.md` (new)
- `docs/implementation/plans/UCb_illustrator_status_screens.md` (new)
- `docs/implementation/plans/UCc_illustrator_accuracy.md` (new)
- `docs/implementation/plans/UCd_drawings_in_review.md` (new)
- `docs/implementation/plans/UCe_drawing_framing.md` (new)
- `docs/implementation/narratives/UCa_illustrator_runtime.md` (new, draft)
- `docs/implementation/narratives/UCb_illustrator_status_screens.md` (new, draft)
- `docs/implementation/narratives/UCc_illustrator_accuracy.md` (new, draft)
- `docs/implementation/narratives/UCd_drawings_in_review.md` (new, draft)
- `docs/implementation/narratives/UCe_drawing_framing.md` (new, draft)
- `docs/implementation/phases_uc_illustrator.txt` (new)
- `docs/implementation/STATUS_uc_illustrator.md` (new)
- `docs/implementation/handoffs/reviewer/handoff_uc_illustrator_plan_r1.md` (this file)

Not touched: the intention book and changelog, `corrections_2026-12-16.md`, other tracks' plans/STATUS/phases files,
other roles' prompts and handoffs, `docs/guide/` (each milestone updates it in its own change), code.

## Declared re-derivations (repeated from master plan §8)
- UCa: `id2_runs.rs` `id2_c14b`, `id2_c18a`, `id2_c18b`, `id2_c18c`, `id2_after.rs` `id3_c23` (code drawing half) —
  old: code drawing by default → new: the same with `local_fallback: true`. `id3_c17b`, testkit `id2_c29b` — queued
  card old `"drawing"` → new `"queued"`. Busy actions old `Ok` → new `Err(illustration_busy)` (implementer lists each).
- UCb: window strip tests that mock a queued card as `'drawing'` → `'queued'` where they meant queued.
- UCc: `id2_c17b` (old: no cut-out → style + check, `to_check`; new: no call, `failed`, "Could not find the piece in the
  photo"); `id2_c18d` reason `NO_CUTOUT_REASON` → `NO_PIECE_REASON`; `cr34_parts.rs` `cr34_c14a` input text gains
  "— 2 expected"; rows pinning a delivered drawing's canvas size → the cropped size.
- UCe: `p01_storage_identity.rs` `illustrations` columns gain `"framing"`.

## Process notes
- No mechanism-inventory session (master plan §3), as for the illustrator track; §6 stands in.
- Reviewer notes go to `docs/implementation/backlog_uc_illustrator/<id>.md` (new folder, created by the first review).
