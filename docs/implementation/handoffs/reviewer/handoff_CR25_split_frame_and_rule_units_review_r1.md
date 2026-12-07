---
plan: CR25_split_frame_and_rule_units
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-06
actor: opus
---
# CR25 — Split reframe after the full photo; units in set conditions — review r1

Verdict **APPROVED_WITH_NOTES**. The production code does what 10G §16 and §5 FM1–FM7 / CU1–CU5 require. Each of the 35
rows has a test at its boundary that would fail on a wrong outcome. H1–H8 hold. No blocking finding. 3 notes went to
the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
The plan's Tracker read `IMPLEMENTED`. Checkpoints U1 `b9707849`, U2 `5d46ced0`, U3 `15976b6c` and closing `e0ce3136`
are in `git log`. The intention is RATIFIED. The tree is clean at `90eea7f0`.

## Verified correct
- **Perimeter.** The committed paths equal the handoff's declared Files changed: U1 16 paths, U2 16, U3 20 (52 in
  all). The closing commit holds the plan and the handoff. No extra or missing path.
- **Checks** (Review mode, each run once, on clean `90eea7f0`):
  - **Rust.** `cargo test -p psm-testkit --test suite -- cr25_frame_change:: cr25_rule_units:: cr20_split_reframe::
    lv10_phone_composition::` → 47/47 ✓.
  - **Vitest.** `npx vitest run src/features/compose src/features/workspace src/features/settings src/phone` →
    1,028/1,029.
    - The one failure is `p33_split_grid.test.tsx` C4(d), at :127: the stage bar did not reach "Main 4–5 of 6"
      within the 1 s `waitFor`.
    - It is a known flake, in the backlog since P35 and recurring in P37, P41, P45 and CR22.
    - The file passes 7/7 alone, and `src/features/workspace` passes 138/138 in two re-runs (variation run on an
      anomalous red).
    - CR25 changes nothing that test reads, so this is not B4 (note N1).
  - **Full stamp.** The implementer's closing stamp on `15976b6c` stands: no production file changed after it.
- **FM1–FM2 (the fit).**
  - `set_unrecorded` calls `fit_made_on` before `validate`. It fits only when `made_on` is given and differs in `w` or
    `h`, and only the rect changes (`fitted` → `refit_rect`).
  - Everything reaches this one place: `set_made_on`, `apply_made_on` and `set_at_revision_made_on`, so the Mac's set,
    apply and the phone's route. `set` / `set_at_revision` / `apply` pass `None`, which keeps today's behaviour.
  - `set_at_revision_made_on` compares the fitted values for "same values save nothing".
  - The phone's `CompositionBody.made_on` is `#[serde(default)]`.
  - **Tests.** C1(a)/(b) assert `rect == refit_rect(SPLIT_P|SQUARE_P, M)`, kind/shape, validity on M, `r + 1` and
    origin `user`. C1(c)/(d) and C2(b) assert the exact code and reason and an unchanged revision and rect. C2(a)
    asserts 200, `r + 1` and valid on M. C3(a) asserts `applied` / `refused`, both valid on M, and one history step.
- **FM4 (the refusal line).** It is written once per `validate` `Err`, on target `psm::composition`, before the error
  returns, so before IA9's `action.done`. C4(b) matches both whole lines and their order. C4(c) shows
  `made_on=9504x6336`. C4(a) shows exactly one `composition.refit … from=2560x1707 to=9504x6336` and no refusal line.
- **FM5 (frame changes are announced).**
  - `adopt_frame_tx` now runs `adopt_frame_one` per photo. It compares frame and rect before and after, and records
    `changed` only for photos that did not become `needs_review`.
  - `commit_prepared` and `master_ready` emit `PhotoChanged` for `needs_review ∪ changed`. In `master_ready` the
    emission moved ahead of `fail_runs`, with the same set for `needs_review`.
  - The preview caller keeps only `needs_review` (it announces already).
  - **Tests.** C5(a)/(b) count exactly one new `PhotoChanged {Z, S}`, a greater session revision, and Z's frame
    600×400, valid, in `session_view`. C5(c) shows that a same-size master announces nothing.
- **FM6 (the editor follows the frame).**
  - `ComposeMode` keys `seenOf` on revision@frame, so a frame change at the same revision dispatches `Saved`.
  - When the machine is idle and gets a `Saved` with frame ≠ `state.frame`, it calls `adopt`: frame, values, entry,
    live and view.
  - During a gesture the change is not lost: the save's answer reaches the machine through `onSettled`.
  - C6(a) would fail without either half: the save would say P and would not validate on M.
- **FM7 (every save names its frame).** I read every call site (grep of `setComposition|applyComposition|
  saveComposition|.frame(|applyFrames` outside tests):
  - **Editor.** Every save goes through the `Save` effect with the pre-event state's `frame`, the Blur flush included.
    S and paste are `SetValues` through the machine.
  - **Grid and menu Split / Normal.** A single photo goes to `state.frame(…, made_on)`. Several photos become
    `applyFrames` items with `made_on`.
  - **Apply framing.** Each item carries the frame `refitClipboard` used.
  - **The lane.** It passes `made_on` to `setComposition` and in the `applyComposition` items.
  - **QF8 stand-in.** It still uses `frameQuick`, the exposure route without `made_on` (QF4).
  - **Phone.** Reframe's save sends `made_on` = the editor's frame at Done. Resets and `compose_quick*` send none.
  - **Tests.** C6(b), C7(a)/(b) and C8(a) assert the exact `made_on`, including C7(b)'s second frame, 1616×1080.
- **CU1–CU4 (units in set conditions).**
  - **Picker.** `ChoiceSelect` "Unit of condition k", with the field's units in order labelled by `short`. It appears
    only for measured kinds that have units and are available; otherwise the unit text stays. It sends the parsing
    values, the new unit, and the previous unit as `from_unit` (C13(a)/(b), including "no `templateRuleConditionsSet`").
  - **`rule_condition_unit_set`.** It does `rule_conditions_set`'s write (`condition_of`, auto name, save, views) for
    one index. It returns `InvalidValue` for a missing index or a `from_unit` outside a measured field's units, and
    writes nothing then (C9(e)).
  - **`convert_measure`.** It computes v·f(from)/f(to) as an exact i-rational, ×10⁴ with half away from zero, then
    `canonical_decimal`. It returns `None` when a unit has no factor, and the value is kept as typed. C9(a)–(d) assert
    `180`, `1205`/`1400`, `70.8661` and `1800` (FEET). C10(a) asserts the name and sentence in cm.
  - **`default_unit`.** Order: the preset default from any group, then the most-used valid, not-cleared stored unit
    among the field's units (a tie goes to the earlier unit), then the first unit. C11(a)/(b)/(c) each test one step;
    C13(c)/(d) test the editor's starting unit.
  - **Owner's case.** C12(a)–(d) run it through `session_actions::start` / `fields` with the shop's own value shapes.
- **Plan rules.**
  - No file under `src/phone/__tests__/` changed except the new CR25 file and `lv10_c14a`.
  - `prediction_cases.json` and `mac_prediction_cases.json` are unchanged.
  - TypeScript has no unit factor (it only names the command).
  - `validate`'s 1 px rule (`mechanisms/composition.rs`, `geometry.ts`) is untouched.
  - The guide rows in `02`, `04` and `05` are present and accurate.
- **Assumptions 1–11.** None contradicts 10G §16 or §5 FM / CU. Each is in the narrative in plain words.
- **H1–H8.**
  - H8: the fit and the conversion live in core services, and the Tauri commands only map DTOs.
  - H7: core reads unit codes only through the definition's `unit_names`.
  - H1: nothing is written to an external platform.
  - H2, H3: no RAW or pixel change.
  - H4: no new non-idempotent step.
  - The suite touches no live service.

## Findings
None blocking (B1–B4).

## Notes written to backlog
All three are in `docs/implementation/backlog_corrections/CR25_split_frame_and_rule_units.md` (the plan's notes file).
- **N1** (verification): the `p33_split_grid` C4(d) flake recurred. → Any phase that touches the workspace tests.
- **N2** (production): the phone's save fits twice (`set_at_revision_made_on` fits, then `set_unrecorded` fits again).
  It is harmless while `refit_rect` returns a valid rect. → The next composition phase.
- **N3** (process): the tracker actor says `codex` for a Claude session. → Orchestrator, the implement prompt template.

## Carry-forward
| Note | Destination |
|---|---|
| N1 | the next phase touching `src/features/workspace` tests |
| N2 | the next composition phase |
| N3 | orchestrator (runner prompt template) |

## Lessons for the plans
- The prompt and the plan name different notes files (`backlog.md` vs `backlog_corrections/<phase>.md`). I followed the
  plan, as the corrections track does. The review prompt template could take the path from the plan.

## Write perimeter
- `docs/implementation/plans/CR25_split_frame_and_rule_units.md`: the Tracker line and the Review log entry
  "review r1".
- `docs/implementation/backlog_corrections/CR25_split_frame_and_rule_units.md` (new).
- `docs/implementation/narratives/CR25_split_frame_and_rule_units.md` (new).
- This handoff (new).
- No production or test file was touched. No probes were run (flow.md §4: no mutation regime). No database or
  archgraph state was changed. Commits: none (the runner commits).
