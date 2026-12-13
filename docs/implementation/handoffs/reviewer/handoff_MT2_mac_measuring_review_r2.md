---
plan: MT2_mac_measuring
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MT2_mac_measuring — re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** The only blocking finding of r1 (B1-1, a `decimal_list` set field read-only on the
popup's Properties) is fixed as its correction said. The fix stayed inside its allowed files. Its new test observes
the outcome and would fail on a wrong one. No new findings. r1's five notes stay in the backlog with their destinations.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
r1 settled 41 of 42 rows (C1–C13 except the `decimal_list` reading), the design layout, H1–H8, the guide and the
perimeter of U1–U3. Those areas were not re-verified. This round covers the changed seam only: `ListBoxes` in
`PropertiesStep.tsx`, its CSS and its test.

## Gate
- Tracker before this session: `IMPLEMENTED 2026-12-12 (opus, fix 1)` with a fix note ✓.
- Fix checkpoint `eed12ea2` exists (`CHECKPOINT (not approved): MT2_mac_measuring fix 1 …`) ✓.
- Intention `docs/intention/intention.md`: `Status: RATIFIED` ✓.

## Perimeter check
`git show --stat eed12ea2`:
| Path | Allowed by B1-1? |
|---|---|
| `apps/desktop/src/features/measuring/PropertiesStep.tsx` | yes |
| `apps/desktop/src/features/measuring/measuring.css` | yes |
| `apps/desktop/src/features/measuring/__tests__/mt2_properties.test.tsx` | yes |
| `docs/implementation/plans/MT2_mac_measuring.md` (tracker line, Review log entry) | yes (session close) |

Nothing else changed: no helper file (it was optional), no `phone/`, no Rust, no `services/*.ts`, and no guide file.
`git diff --stat eed12ea2 HEAD` (`fff6e6fc`) lists only the fix handoff and this round's prompt, so the app tree under
review is the fix's tree and its gate stamp stands (`npm run build` green with no "Press tape" in the bundle;
`npm run typecheck` green; `npm test` 317 files / 2255 passed). `git status --porcelain` was empty at entry.

**Checks run here** (flow.md §4A; once each, in sequence, from `apps/desktop`):
| Command | Result |
|---|---|
| `npx vitest run src/features/measuring/__tests__/mt2_properties.test.tsx` | 1 file, 5 passed |
| `npm run typecheck` | green |

No Rust file changed, so no `cargo test`, clippy or fmt (no crate touched). No full suite was run because the tree
matches the fix's stamp.

## Findings resolved
### B1-1 · A list set field could not be edited on Properties — **resolved as corrected**
- `FieldInput` now routes `decimal_list` to `ListBoxes`. It draws one text box per stored entry
  (`"<label> entry <n>"`), a remove × per entry and Add. `other` stays read-only, as on the phone.
- It mirrors `phone/components/StartStep.tsx` (CR34 LC8). `listValue` is identical to the phone's: trim, comma → dot,
  blanks dropped, any non-number → `undefined` (nothing sent), empty → `null`. Edited boxes are held while
  `JSON.stringify(field.value)` is unchanged and follow the stored value after an answer, which is the phone's rule.
  A changed box sends on blur. Remove sends at once. Add alone sends nothing.
- The value shape matches the backend contract. `crates/core/src/mechanisms/values.rs` `decimal_list` (LC1 (e))
  takes a JSON array of decimal strings, and `null` clears the value. Validation failures (min/max) come back as a
  command error and reach `toast.error` through `setField`, as the other kinds do.
- **Test.** `mt2_c3e_a_list_field_is_edited_per_entry` asserts the exact `(run, key, list)` call at each step:
  `abc` → no call; `50,5` → `["60","50.5"]`; remove 1 → `["50.5"]`; Add + `45` → `["50.5","45"]`; remove both →
  `null`. It also asserts that the read-only text is absent. It would fail on a read-only field, a missing comma → dot,
  a sent invalid list, or a wrong remove index. It mocks only the service boundary (`@/services/measuring`), as the
  file's other rows do. It passes the over-engineering test.
- **Candidate row MT2·C3(e)** is accepted. It traces to MC-MT12 "Drawn by kind" (`decimal_list`) and is recorded in
  the plan's Review log.
- **Fix assumptions** (handoff): `cm` in each entry box when the key is a guide length, the same rule the single decimal
  box follows; an Add-ed blank box sends nothing. Neither contradicts the book. Both are in the narrative.

## Triage
No blocking items remain, so there is nothing to classify.
| Item | Class | Why |
|---|---|---|
| — | — | — |

## Remaining findings
None blocking. I noticed nothing new in passing. Removing an Add-ed blank box writes the unchanged list once, which is
harmless. It is not a note.

## Notes / carry-forward dispositions (unchanged from r1; in `docs/implementation/backlog_tape/MT2_mac_measuring.md`)
| Note | Destination |
|---|---|
| N1 count question prefills `0` for an empty list (fix did not take it) | MT4 |
| N2 reopening the popup on the same run replays the last value / notice | MT4 |
| N3 Health reads "Measuring tape" twice | orchestrator (10I MC-MT5 Health sentence) |
| N4 MT1 N3 settled for the Mac; phone keypad still to decide | MT4 plan |
| N5 MT1 N2, N7 not closed by MT2 | MT3 |

## Lessons for the plans
- Same as r1: a "drawn by kind" contract that defines a kind by reference to another screen ("as the phone draws
  them") needs its own criterion row per such kind. Here the fix's candidate row C3(e) closes the gap after the fact.

## Write perimeter (this session)
- `docs/implementation/plans/MT2_mac_measuring.md`: the Tracker line (→ APPROVED) and one Review log entry appended.
- `docs/implementation/narratives/MT2_mac_measuring.md`: rewritten from the built result (it was the planning draft).
- This handoff.
- No production or test file edited, no probe applied, no backlog change, and no build output regenerated (vitest and
  tsc write nothing tracked). No archgraph in this repo.
- Nothing committed; the runner commits these files and makes the approval commit.
