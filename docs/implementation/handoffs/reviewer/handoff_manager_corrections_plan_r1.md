---
plan: manager_corrections
role: plan
round: 1
state: DONE
owner_cards: 0
date: 2026-12-12
actor: pipeline-planner (Claude Opus 5.5)
---
# Planning of the Manager corrections MGC1–MGC4 (09D E36–E37) — handoff, round 1

**Summary.** The gate passed. 09D reads `Status: RATIFIED`. §15 holds entries 10–11, card MG3-1 is answered (b),
§16 has 0 open cards, and the changelog has E36–E37. While I was planning, the owner's commit `5783af27` added a
**small dot on the avatar** to 09D §6.4 and to `corrections_manager.md`. The plans include it (contract DOT, rows
MGCa·C1(d) and C9).

I planned the corrections as **2 milestones, 5 units, 20 criteria and 76 rows**. Counts come from the plan files:
`grep -cE '^\| MGC[ab]·C[0-9]+\([a-z]\)'` per file for rows, and distinct `MGC…·C<n>` for criteria. Every unit has at
most 8 criteria.

The order is screens first (`MGCa`, Fable), then backend (`MGCb`, runner default, difficulty high). The reason is in
master plan §12.1 / D13: the hit shape can only shrink after no screen reads it. I wrote documents only: no code, no
book edit, nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. Planning resolved the open points below. They are recorded for the orchestrator; none of them changes what the
owner ratified.

1. **Launch `takeOver` exception versus older contract text.**
   - 09D §6.5 (E36) now lets the launch `set` carry `takeOver: true` for this Mac's own previous instance.
   - MC-MG3, MC-MG11 §4 and M-MG3 still say the launch never does.
   - Plan: master plan §12.3 TK-L.
   - *Proposed fold-back:* each of the three cites §6.5's crash-relaunch exception.
2. **The launch `set` still names nothing** (R-MG2: the app starts idle).
   - "The time continues without the photographer acting" holds because the `set` is now accepted rather than
     latched Superseded. The next session is tracked without Track here, which is backlog MG3 note 1's actual loss.
   - The leftover task step is paused by that `set` (Manager's §6.6 semantics). Nothing is re-sent on the
     photographer's behalf.
3. **"Previous instance"** is the id recorded by the last launch reconciliation on this Mac's database (D14). It is
   stored in a new single-row table `work_instance`, not in `settings.json` (D15). It fails closed.
4. **The dot's grey zone.** The book lists when the dot shows and when it does not. States it names neither way
   (`stopped_in_manager`, `not_ready`, tracking notes) get no dot (D24). The narrative tells the owner how to change
   this.
5. **`Nobody` is offered only with two or more photographers** (D18). This follows E37: with one listed photographer,
   that one is the one shooting.
6. **The phone card gets a picture slot.** The phone's shop rows have none today; Manager's preview is its picture
   (09D §5). The shared `ItemRow` takes an optional picture, and shop rows render byte-identical (the `cr24` tests stay
   unchanged).
7. **§11 of the master plan** (phone hit with `upholstery`, `which=preview|swatch`) is superseded by §12.3 HS from
   MGCb on. §11 is not rewritten.

## Files written (the whole write perimeter)
- `docs/implementation/master_plan_manager.md`: appended §12 "Corrections MGC1–MGC4" (§12.1–§12.8). Earlier
  sections are untouched.
- `docs/implementation/phases_manager_corrections.txt` (new)
- `docs/implementation/plans/MGCa_header_avatar_and_cards.md` (new)
- `docs/implementation/plans/MGCb_relaunch_and_hit_shape.md` (new)
- `docs/implementation/narratives/MGCa_header_avatar_and_cards.md` (new; draft)
- `docs/implementation/narratives/MGCb_relaunch_and_hit_shape.md` (new; draft)
- `docs/implementation/STATUS_manager.md`: two `NOT_STARTED` rows added to the tracker table, and one dated line
  appended.
- `docs/implementation/handoffs/reviewer/handoff_manager_corrections_plan_r1.md` (this file)

No code, no book chapter, no archgraph or other tool state. Nothing committed or pushed.

## Phase map
- `MGCa_header_avatar_and_cards`
  - Fable, difficulty normal, depends on `MG9_live_check`.
  - 3 units, 12 criteria, 51 rows.
  - U1, the kit's `Avatar` with its dot and the `Menu` additions: 2 criteria, 8 rows.
  - U2, the header avatar, its dot and panel (MGC4): 7 criteria, 30 rows.
  - U3, the same cards on Mac and phone (MGC1) and the switch's note (MGC3): 3 criteria, 13 rows.
  - Declared re-derivations:
    - `mg2_picker`, `mg5_header` and `mg5_indicator` are deleted with the components they test.
    - `mg8_search_group` and `mg8_phone_manager` get the Manager row texts and images (swatch gone; `mg8_c13b` keeps
      its DOM half).
- `MGCb_relaunch_and_hit_shape`
  - Runner default, difficulty high, depends on `MGCa_header_avatar_and_cards`.
  - 2 units, 8 criteria, 25 rows.
  - U1, crash relaunch (MGC2): 5 criteria, 15 rows. C5 is two rows appended to the local-Manager live check. If the
    session's sandbox cannot run it, the orchestrator runs `tools/manager_local/run.sh live` before review, as for MG9.
  - U2, hit shape without upholstery or swatch, and the single photographer (MGC1/MGC3 backend): 3 criteria, 10 rows.
  - Declared re-derivations:
    - `mg3_c19a`: launch `takeOver` `false` → `true`.
    - `mg1_c11b`: slot `current` `null` → `"wrk-a"`.
    - `mg6_*` hit expectations change; `mg6_c10d` is deleted.
    - The window's typed hit fixtures change (type-only).
  - Declared testkit addition: `TestApp::with_shared_manager`.
- Correction → home:
  - MGC1: MGCa·U3 (C10, C11) and MGCb·U2 (C6, C7).
  - MGC2: MGCb·U1 (C1–C5).
  - MGC3: MGCa·U3 (C12) and MGCb·U2 (C8).
  - MGC4: MGCa·U1–U2 (C1–C9).
