---
plan: DS1_drawn_at
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-24
actor: claude-opus-5-6 (pipeline-projectionist)
---
# Projection of DS1 — Drawn at

The plan can be built, and its storage and structure fit the code as it is today. It still leaves some answers open that
would go wrong without anyone noticing: changing a measurement's field would quietly un-confirm the sizes that sets keep
for themselves, and one side of a view could get a size of zero. Two of the planned tests cannot do their job as written,
and one would use a unit spelling the shop never sends. All of it can be settled by editing the plan; nothing needs the
owner. Next, the orchestrator amends the plan and then starts the implementer.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner.

## Gate and write perimeter
- Gate passed: map RATIFIED; 08D RATIFIED, §32B by E51; 10I RATIFIED. `depends_on` is empty.
- Written: this file only. No code, plan, book or tool state changed. Nothing committed. No test or build was run; every
  code statement below comes from reading.

## Decision ledger
**Must** = the implementer prompt should not go out without it. **Should** = one sentence avoids a guess.

| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| L1 **Must** | **Renaming a field reaches only "the same scope" (PC-2, Task 3).** A set's own Drawn at, and a view the set added, can name Original dimensions (Task 2 checks against the set's guide). Rename the Original's `width` and a set's `["width","extensions"]` keeps the old key; under PC-3 that set's view silently becomes "not confirmed". This contradicts §19 rule 2 ("everything else of it stays … in every view and every set"). `guide.rs::dimension_field` (421) is the one write. | plan gap | Amend PC-2 and Task 3: renaming an Original dimension changes the key in `dimension_guide_views` of the type **and** in `dimension_guide_set_changes` and `dimension_guide_set_views` of the type's sets, in the same transaction. Renaming a set's own dimension changes that set's rows only. Add the set case to C8. |
| L2 **Must** | **A side whose total is 0.** Task 4 judges each field; a list with a valid count of 0 is a filled 0. A side made only of such a list gives `Sized` with 0, and `s0` divides by it. MC-DI6 "Missing": a number of 0 or less has no size. | plan gap | Task 4: a side whose total is 0 or less is `Missing` with that side's keys. Add to C3: horizontal `["extensions"]`, count 0 → `Missing([extensions])`. Note for DS12: `size_filled` is per field, so its gate must use `view_size` for this case. |
| L3 **Must** | **Rounding of a sum.** PC-1 rounds the sum once, as printed. `field_tenths`, by its name, gives one field already rounded; adding those gives another number (180.25 + 45.25: printed 225.5, added tenths 225.6). `sum_value` itself does not round; `cm_text` does afterwards. | plan gap | Task 4: add the unrounded centimetres, round once, half away from zero. `field_tenths` is never added up. Add to C3: width 180.25, extensions `[45.25]` → 2255 wide. |
| L4 **Must** | **A list with entries and a count of 0.** Task 4 says "the sum of its entries, **or** 0 when its count field holds a valid 0": two answers for `[45, 45]` with count 0. | plan gap | MC-DI6 answers literally: a valid count of 0 counts as 0 cm. State "count 0 wins over entries" and add the case to C3 (→ 1800 × 750). |
| L5 **Must** | **`ScaleGroup` when views have no size.** `widest` and `tallest` are plain numbers. Not said: is an unsized view in `view_ids`; is there a group when none of its views is sized; what a detail view without a size gives (R-7 lets it exist). | plan gap | State: `view_ids` holds sized views only; a group with none is not returned; an unsized detail view therefore has no group and its caller keeps its proportions. Order: main, extended, details in guide order. |
| L6 **Must** | **Several `extent` lines on one axis.** §32B 2 says "that axis's `extent` line". An extended view normally has two: Width and the sum Width + Extensions (§21 allows both). Taking the first can pre-fill the closed table's width, which one press confirms. | plan gap (planner contract; the book is silent) | New PC: among several `extent` lines, the largest value in the current item; without values, a sum line before a plain one, then line order. A sum line suggests all its members. Add to C7. |
| L7 **Must** | **"The height field another view uses" (step 3).** Not said: whether "uses" means its confirmed Drawn at or its lines (on day one nothing is confirmed), which view when they differ, and how a top view's vertical depth is kept out. | plan gap | Same PC: other views in guide order; the vertical side of a confirmed, measurable Drawn at, else what steps 1–2 give that view; the first whose keys all pass `mechanisms::dimension_guide::is_height`. Vertical axis only. |
| L8 **Should** | **Step 2 details.** Undefined: an item is there but no candidate has a value; equal values; whether a `parts` line is a candidate; whether "guide order" means lines or dimensions. | plan gap | No value anywhere → as with no item. Equal → line order (`position`, `id`). `parts` lines are left out. In the suggestion "guide order" is line order; in `Missing` it is dimension order. |
| L9 **Must** | **`drawn_at_view` has no criterion row and an undefined answer.** Registry §4.5 lists `sizable`, `reason`, `follows_original`, but no text gives their values, and PC-4 (the active session's item) is tested nowhere. DS2 is built on this answer. | plan gap | Define: `sizable` = `drawn_at` present and every key in the effective guide; `reason` = `null`, `not_confirmed` or `field_not_in_guide`; `drawn_at` = the stored value even when stale; `follows_original` = true only for an Original view read in a set without its own Drawn at. Add C7(b), below. |
| L10 **Should** | **Who loads the values.** The suggestion needs an item's values and declared units in core. `eligible_dimension_fields` returns `unit_names`, not `unit_lengths_dmm`; `values_now` and `unit_lengths` are in `psm-research`, which core cannot call. DS6 plans its own loader and DS12 needs one too. | plan gap | Name one core loader that builds `FieldValues`, built here and reused by DS6 and DS12; it reads as `values_now` does (cleared and invalid rows absent). Adjust DS6 Task 2. If it needs a store method, add `ports/store.rs` and `sqlite/store.rs` to the file list. |
| L11 **Should** | **`replace` and a stale key.** Removing a dimension leaves its key in the Drawn at (PC-3 keeps it on purpose). `guide-show` would write it and `guide-set` → `replace`, which "checks" it, would then refuse the tool's own file. | plan gap | `replace` refuses a key that is not in the guide; `guide-show` leaves out a Drawn at that is not measurable. |
| L12 **Must** | **File list for C8.** The guide file is tested in `crates/research-tool/tests/tool/id2_guide.rs`. `psm-research-tool` depends on `psm-testkit`, so `sheet/ds1_drawn_at.rs` cannot reach it. | plan gap | Add `crates/research-tool/tests/tool/id2_guide.rs` (or a new file there and its `main.rs`) to the list, and split C8, below. |
| L13 **Should** | **Does `GuideViewDto` carry `drawn_at`?** "Every TypeScript literal: add the field only" says yes; §4.5 lists only the new read. | plan gap | Yes, as `Option` with `#[specta(optional)]`, like `count_key`. The TypeScript fixtures then need no edit. |
| L14 | `None` on a view the set itself added: it follows no Original. | free choice | Delegate: it un-confirms the view. |
| L15 | `set_restore` of a view deletes its change row, so also the set's Drawn at, as it does the shot today. | free choice | Delegate: leave it so and record it. |
| L16 | Signatures and the inner form of `FieldValues`; the query key; where the ensure step sits (after `ensure_guide_set_tables`). | free choice | Delegate in writing. |

## Criteria: can the test be written now, with a fixture the system can produce?

| Row | Decidable | Fixture | Finding |
|---|---|---|---|
| C1(a) | yes | yes | — |
| C1(b) | yes | yes | `ALTER TABLE … DROP COLUMN` is already used this way in the suite (`cr7_frame_position.rs` 272). |
| C2(a) | yes | yes | — |
| C2(b) | yes | yes | It fails today, as Task 2 says: `set_view_update` drops the change row (`services/dimension_guide.rs` 743). |
| C3 | yes for the cases listed | **no, one case** | The legacy unit `"mm"` is not what the app stores. The adapter declares `unit_lengths_dmm: {"MILLIMETERS": 10, …}` (`shopify/adapter.rs` 668) and a stored value reads `{"value":"1200","unit":"MILLIMETERS"}` (`property_rules.rs` 690). With `"mm"` the test must invent its own declaration. Use `{value: "1800", unit: "MILLIMETERS"}`. Add the cases of L2, L3, L4. |
| C4 | yes | yes | Three input states, one outcome each. |
| C5 | **no** | yes | The three fixtures follow from §4.6 (table below). "Does not count" and the detail view need L5. |
| C6 | **one case no** | — | "`depth` and `width` both 80" cannot be given to a function that compares keys and takes no values, and with a side view present the top view is correctly *true*. Replace it, below. The other cases are decidable. |
| C7 | **partly** | yes | One `extent` line, and 160 against 40, are decidable. "First in guide order" needs L8 and the height case L7. |
| C8 | **not at one boundary** | yes | Two programs (L12). Its guide must have no sum line: the guide file writes a sum line's `dimension` as an empty text and cannot read it back (`guide.rs`, `unwrap_or_default`). Present behaviour, not DS1's to fix. |

**C5, exact outcomes to write in the row** (tenths; from the fixtures of §4.6):

| Piece | Group | Views | `widest` | `tallest` |
|---|---|---|---|---|
| Sideboard | main | front, side, top | 1600 | 710 |
| Extending table | main | front, side, top | 1800 | 900 (the top view's depth) |
| Extending table | extended | extended | 2700 | 750 |
| Round table | main | front, top | 1200 | 1200 |

**Proposed row texts**
- **C6, replacing the "both 80" case:** a guide with only a front (width × height) and a top (width × depth) → the top is
  false; add a side (depth × height) → true.
- **C7(b), new; service `drawn_at_view`:** the active session's item is of the type shown, two example lines, the second in
  line order the larger → the second is suggested; the active item is of another type → the first; a confirmed view →
  sizable, no reason; the same view in a set that leaves its field out → not sizable, `field_not_in_guide`, stored sides
  still shown.
- **C8(a), service:** rename the Original's height field, with a set that has its own Drawn at using it → both name the new
  key. **C8(b), research-tool:** export and import → the same; an old file imported over a confirmed view → not confirmed.

The phase stays at 8 criteria: every addition is a case of an existing one.

## Reality checks
- Every path under "Files expected to change" exists, or is marked new. Missing from the list: L12, and possibly L10.
- Every function named under "Read first" exists where the plan says. `line_cm` and `entries_cm` answer nothing for a legacy
  `{value, unit}`, as the Notes say.
- Tasks 1 and 2 match the code: `effective` and `marked` look only at a view change's shot today.
- `p01_storage_identity.rs` lists the columns of all three tables, so it must change, as planned.
- The guard file lists writes as well as reads: both new writes go in its write list (`readGuard.ts`, beside
  `dimensionGuideViewUpdate`). The plan names only the read.
- An import sets every `count_key` to `None` today (`research-tool/src/guide.rs`). After importing a table's guide, a count of
  0 no longer fills the extensions and the view waits. Suggest a backlog note.

## Trace check
- C1–C8 trace to §32B, MC-DI6, MC-DI7, PC-2 and PC-3, and those texts support them, except C6's "both 80" case (above).
- M-DI9, the one ledger row given to DS1, is served by C6. PC-4 has no row until C7(b) is added.
