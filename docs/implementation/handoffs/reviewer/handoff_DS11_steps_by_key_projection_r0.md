---
plan: DS11_steps_by_key
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-25
actor: Claude Opus (`pipeline-projectionist`)
---
# DS11 — projection r0

The phase can be built, but not from the plan as written. The largest gap: a value typed in the product form never reaches an
open measuring run, so the list would not follow it, and a test that sends the message by hand would hide that. The rule for
"visit the new step at the end, but not the one skipped on purpose" also contradicts itself in one ordinary case. And the two
screens lack what they need to know when to wait for the answer instead of guessing. Nothing needs the owner: the coordinator
folds the amendments below into the plan and adds two clarifying sentences to the book, and then the build can start.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner.

## Gate
DS1 Tracker: APPROVED (2026-12-24). Intention: RATIFIED; `10I` E49/E50 ratified 2026-12-24. No owner decision pending for DS11.
Read at `7fd28a90`, clean tree. Everything below was found by reading; no test, build or app was run.

Short names: `SVC` = `crates/core/src/services/measuring.rs`, `RT` = `crates/integrations/src/measuring/mod.rs`,
`KEPT` = `crates/integrations/src/kept.rs`, `RUN` = `apps/desktop/src/lib/measuring/run.ts`.

## Decision ledger
**A = settle before the prompt compiles. B = settle in one line. C = delegate in writing.**

| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| **L1 (A)** | **The run never hears a product-form write.** MC-MT18 wants the set chosen again "whoever made it". The run rebuilds on `SessionChanged` (RT 321), but attribute writes send no change message: KEPT's `item_changed` comment says so, and `attribute_values_set` only calls that function (`commands/attributes.rs` 401). AI decisions, the shop read and `item_type_set` are the same. Undo does announce it (`history.rs` 365). Research and writer writes send only `ResearchChanged`, which RT's observer drops. The older row `mt1_c7e` emits the event by hand, so it passes anyway. | plan gap | New internal `AppEvent::ItemValuesChanged { item_id }`, emitted by `KeptViews::item_changed` **before** its `started()` check. RT's observer queues it and `ResearchChanged`, never taking the run lock in the callback (the run's own writes call `item_changed` under that lock). Do not send `SessionChanged` instead: every screen would reload (CR28 B1-1). Perimeter: `events.rs`, `kept.rs`, `src-tauri/src/lib.rs` (its event match). C6 writes through the form's own path and emits nothing by hand. |
| **L2 (A)** | **A skipped step does return after a late one.** MC-MT18: next empty is "forward from the current step", and only then a step that joined above. List Width, Height, Seat, Depth: Seat was skipped, Height joined above while the run stood on Depth. After Depth the run goes to Height. Forward from Height is Seat, which must not return (R-14, C6). | intention gap (book contradicts itself; its purpose is clear) | One sentence in MC-MT18: *"From a step reached that way, the next is its own list's missing entries, then only the other steps that joined above; choosing a row by hand returns to the forward rule."* A joined step loses the mark when the run enters it going forward, when a row is chosen by hand from it, or when it leaves the list. |
| **L3 (A)** | **A step can move above the position without joining.** A condition dimension inside the effective guide comes before one outside it (MC-MT17). Sets ask for width and depth; the wide set leaves out width. Order before: Width, Depth. After 182 on Width: Depth, Width. Depth, which was next, is now behind the run, did not "join", and is never visited. | intention gap | Same MC-MT18 sentence group: *"A step that was still ahead of the position and is now above it counts as joined."* Add it as C6(b). |
| **L4 (A)** | **The screens cannot know when to wait.** The delegated choice says the prediction waits "when a value would change the set", but the snapshot does not say which fields the sets depend on. It also cannot tell which steps joined late, so `RUN`'s `nextEmpty` would show Done where the Mac goes to the late step. | plan gap | Two fields on `StepView` and its DTO, added to master plan §4.1: `chooses_set: bool` (the step's key, or its count key, is a condition key) and `late: bool` (L2, L3). Prediction: a typed value or count on a `chooses_set` step shows the value and stays on that step until the answer. Start over does the same when such a step holds a value. Otherwise as today. |
| **L5 (A)** | **When the set is chosen again relative to an action.** A phone or Mac action takes the lock directly and can overtake a queued message, so L1's event alone does not give "before the next step is chosen". | plan gap | One private function chooses the set and rebuilds. It is called at the start of `advance` (so in every action, reading and wake) and again after each write in `write`, `answer_count` and `start_over`. Consequence: a guide edited in Settings shows at the next action. `mt1_c7d` ("only after Back and Continue") is then a declared re-derivation, by the E50 note on MC-MT7. |
| **L6 (A)** | **`rule_id` and the list can come from two reads.** `refresh` reads `rule_id` live (SVC 463), apart from the read that built the steps. A form write in between gives the new `rule_id` with the old list. MC-MT18 wants them together. | plan gap | The snapshot's `rule_id`, steps and position come from the same rebuild. Reword the plan's note: the run may keep the last guide and `rule_id` **only to compare and to show**; the choice is always read again. |
| **L7 (A)** | **When `drawings_rev` rises.** Comparing the step list misses a set that changes only views or line ends. `GuideSaved` already raises it (RT 332), so L5 could raise it twice. | plan gap | Raise it once per handled input when the effective guide (dimensions, views, lines), the step order or `rule_id` differs from the last one built. The first build and Continue without a change do not raise it. An input that already raised it does not raise it again. |
| **L8 (A)** | **The quick second press outside C7's case.** (a) "After a reading" only, or also after a typed value or an outside change during the pause? (b) `ready(p)`, and p leaves the list: a press at that moment would go to another field. (c) The next target becomes none, or a list whose count is unknown. | plan gap (M-MT11 decides) | (a) Any rebuild during `reviewing` compares the target before and after, by key and entry. (b) The same 500 ms hold applies. (c) Target none: the pause runs on and row 7 applies. Unknown count: `asking_count`, row 5. The 500 ms run from the reading's `received_at` for its own write, otherwise from the clock at the rebuild. At exactly 500 the press counts. An ignored press does not extend it. |
| **L9 (A)** | **`before_ready` is silent today** (row 10), and the hold must speak. | plan gap | The run keeps `steps_changed_until`. Row 10 gives the notice only while that is set and not passed; choosing a row or Start over clears it. `decide` gets a `StepsChanged` outcome. `decide` is not in Core mechanisms, but its table test exists: list it there or test it through C7. |
| **L10 (A)** | **C5 contradicts MC-MT18 if the added dimension is the next target.** Then the pause ends and the run is ready on the new step, so "the current key stays" is false. | plan gap | Pin C5: Depth is empty and stays next, so Width stays current and `reviewing`. Add C7(b): everything else is filled and the added step is next → `ready` on it, held 500 ms. |
| **L11 (A)** | **Index-only message.** With `key: String` the phone answers 400 `invalid_value` (`routes.rs` 806), not 409. A Mac command without `key` fails in Tauri before our code runs. | plan gap | Phone bodies take `key: Option<String>`; absent → `StepGone`. C4's index-only case is phone only. `wire.rs` `error_code` needs the row (its default is 500), and `PropertiesPage.tsx` `refusalText` needs a sentence. |
| L12 (B) | **Order of refusals.** | plan gap | `run_changed`, then `invalid_number`, then (page Properties) `invalid_value`, then `step_gone`, then unavailable or no count asked → `invalid_value`. |
| L13 (B) | **"From the place where it stood"** when the current step is gone. The nearest surviving step before it and the first surviving step after it give different answers if a new step lands between them. | plan gap | Start just after the nearest earlier step still listed (top if none). |
| L14 (B) | **At Done, and an outside change adds a step.** No current key exists, so neither book rule applies. | plan gap | The run stays at Done (as MC-MT7 for undo) and the row shows as not measured. After a **reading** that adds the only empty step, L8 moves there. |
| L15 (B) | **A count that chooses the set.** The count field can be a condition key ("extensions is 2"), so the answer can remove its own step. | plan gap | Write, rebuild, then: own step still listed → its first missing entry; gone → L13. Add it as C3(b). |
| L16 (B) | **Start over and kept counts.** Today it forgets every answer (`answered_counts.clear()`); MC-MT18 keeps those of hidden steps. | plan gap | Forget only the listed keys' answers and clear every late mark. Clear first, then rebuild, then the first empty step of the new list. |
| L17 (B) | **Wire shape.** Does `position` carry both `step` and `key`? | plan gap | `Position` and `LastWrite` become `{ key, entry, … }` without `step`. The core `next_empty` test helper `at(step, …)` changes with them. |
| L18 (B) | **"Their mirror in `run.ts`"** reads as if the screens also choose and order the steps. | plan gap | Only `next_empty` has a mirror. The screens never compute the list. |
| L19 (B) | **Two definitions of one key in the effective guide.** A set adds a field, and the Original adds it later: `dimension_add` checks only the Original, so both are in the effective guide. | plan gap | The first in the effective order (the Original's) counts; the step's drawing is the first line of either. |
| L20 (C) | An unavailable condition dimension inside the effective guide: first part or not? | free choice | Delegate: placed by its key like the others; it is never current. |
| L21 (C) | How `measuring_fields` gets the form and all sets' guides, and where "available" is decided. | free choice | Delegate, with one bound: "available" is one function, taken out of `step_views`, because DS12's Properties page uses it. |
| L22 (C) | Text of `Error::StepGone` and the phone's sentence. | free choice | Delegate: near "The list changed — choose the row again". |

## Criteria decidability
| Row | Testable now, one exact outcome? | Fixture producible? |
|---|---|---|
| C1 | Yes, once "redefines" is pinned | Only in one order: the other set adds Width **before** the Original does; afterwards `set_dimension_add` refuses it. Assert `dimension_id` is the Original's. |
| C2 | Yes | Yes. The "condition field only a second set has" is one `set_dimension_add`. |
| C3 | Yes for the write and the kept count | Yes. The kept answer needs a list without a count field (`mt1_c14c`). Add L15's case. |
| C4 | Not for "index only" on the command (L11) | Phone: yes. Command: a key not in the list only. |
| C5 | Not as written (L10) | Yes, with Depth empty: 1 820 000 µm gives 182; `GreaterThan` exists. |
| C6 | Not as written (L1, L2) | Yes: Original Width, Height, Seat, Depth; the wide set leaves out Height; 182, stand on Depth with Seat skipped, then 170 in the form → Height joins above. "The current step leaves" is the reverse change while standing on Height. |
| C7 | Yes with L8 | Yes: the wide set leaves out Depth, so the target goes from Depth to Seat. `TestApp`'s clock is manual. |
| C8 | Yes with L16 | Yes. Add: the undo raises `drawings_rev` once more and does not move the run. |

**Traces.** All resolve to an entry that supports the row. M-MT11 is served by C4–C8 and M-MT12's "condition dimensions first" by
C1 and C2. MC-MT18's "whoever made it" is served only by C6's product form, which is why L1 matters. Undo is covered once C8 has
its addition; a property write that changes the set has no row: add it to C5 as (b), on the Properties page.

## Reality checks
- Every path in "Read first" and "Files expected to change" exists, or is correctly marked new (`ds11_steps.rs`).
- **Missing from the perimeter:** `features/measuring/CountQuestion.tsx` and `phone/components/measuring/PhoneCard.tsx` (both send
  `step: step.index`); `apps/desktop/src-tauri/src/mt_tests.rs` (calls the three commands with `step`);
  `crates/testkit/tests/suite/manager/mt1a_activity.rs` (uses the changed runtime calls or route); the L1 files.
- **Re-derivations.** Files that call `choose`, `type_value`, `answer_count` or their routes by number: `mt1_run`, `mt1_writes`,
  `mt1_settings`, `mt3_phone`, `mtc1_corrections`, `mtc2_start_over`, `mt1a_activity`. No `cr34_*` file does, so the plan's
  "CR34 rows" looks wrong. Found by search, not by running.
- `mt1_c13e` (the current list keeps the count it read) changes only its address (key for number); its outcome must stay.
- No query-cost figure exists: `for_session` and `refresh` each build the whole template view today, and L5 adds a read at every
  action. One read per rebuild (L6) keeps it near today's cost. Check `cr32_query_plans`.
- Master plan §4.1 and §4.5 need L1's event and L4's two fields.

## Write perimeter
This file only. No commit, no code, no other document.
