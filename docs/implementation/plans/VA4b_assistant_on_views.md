---
phase: VA4b_assistant_on_views
title: The assistant on the Views page — a drawn line goes to the setup agent ("Assistant is reading the line…"), its proposal is accepted or changed by hand first, its question is answered with a choice, in your words or by hand, "can't tell" asks you to pick, the shop-field offer adds the field; the badge and pill call you back without opening by themselves; when the assistant is off everything works by hand and says why
difficulty: normal
projection: no
depends_on: [VA4a_setup_agent]
blocked_on: none
implementer: fable
---
# VA4b — The assistant on Views (book `08E` VA-D4, VA-D10, VA-D11, VA-D17, MC-VA2, MC-VA5; §5 step 4, screens)

**Tracker:** APPROVED (2026-12-10, opus, review r1: APPROVED_WITH_NOTES. Perimeter = the declared paths of `1fe6c0e6`, `a5077750`, `f0f51642`, `3891a335`. Review-mode checks green: settings/kit/query vitest 67 files / 443 tests, typecheck. All 17 rows have a test at the page boundary that fails on a wrong outcome. The 10 carried items are built and tested. Colour rule, AS.5 and "no ask while off" hold by reading. H1–H8 hold. No assumption contradicts 08E. 4 notes in `backlog_settings/VA4b_assistant_on_views.md`. Not yet tried in the real app: the try-out is paid.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The Views page's Assistant registration becomes real (AS): `pending` from the drafts the agent answered, `unavailable`
from `viewAssistantStatus` (AV); a drawn (or armed) line is asked (`viewSetupAsk`); the card shows the proposal, the
question, can't tell and the add-field offer (VA-D11) over VA4a's commands; the `?` badge on the canvas.
**Not here:** Try on and "Fix on the example" (VA5b); a Rust change.

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `VA4b·C<n>(<row>)`. Tests are named after their row (`va4b_c1a_<slug>`).
- **Open details:** book `08E` VA-D4, VA-D10, VA-D11, VA-D17, VA-D18, MC-VA2, MC-VA5; `master_plan_settings.md` §4.6,
  §4.9, §5 AS, AV, SC, DR, UD; the design README interactions 2, 4–6, 12, "Assistant" and state colours; `View
  Setup.dc.html` (`propose()`, the card markup, `A` (the unavailable texts)); then the smallest option. Record each
  under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Declared re-derivation (named in the handoff): VA3b's test files
  (`va3b_*.test.tsx`) gain a mock of `viewAssistantStatus` answering `{available: false, reason: 'no_research'}`, so
  their by-hand rows keep their meaning now that an available assistant asks; no assertion of theirs changes, except
  `va3b_c12a`, whose empty-text half runs with `{available: true, reason: null}` (no line is drawn in it).
- **Test boundary:** as VA3b (`<ViewsPage …>` in `AssistantProvider` with `<Assistant />`, services mocked, the
  canvas stubs); `viewAssistantStatus` mocked `{available: true, reason: null}` unless a row says otherwise. A draft's
  answer arrives by changing the mocked `viewDrafts` answer and invalidating `qk.viewDrafts(3, null)` (as the bridge
  does on `guide_drafts_changed`).
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA4b_assistant_on_views.md`.
- **Implementer:** Claude Fable (`implementer: fable`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Asking, the proposal card, Accept, edits before Accept; the question card, choices, free answer, by hand, the add-field offer; can't tell; the `?` badge | 4 | 10 | yes (settings) |
| U2 | Pending, badge and pill; unavailable everywhere on the page; the guide | 3 | 7 | yes (settings, guide) |
| **Total** | | **7** | **17** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §7A, §10); `master_plan_settings.md` §4.6, §4.9, §5 AS, AV, SC, DR, UD.
- Book `08E` VA-D4, VA-D10, VA-D11, VA-D17, MC-VA2, MC-VA5.
- Code: VA3b's `dimensions/{ViewsPage.tsx, ViewCanvas.tsx, LineCard.tsx, words.ts}`; VA1's `Assistant`,
  `AssistantProvider`; VA4a's `services/viewSetup.ts` (`viewSetupAsk`, `viewSetupAnswer`, `viewSetupByHand`,
  `viewAssistantStatus`).
- Tests to copy from: VA3b's `va3b_drawing.test.tsx`, `va3b_line_card.test.tsx`; VA1's `va1_assistant.test.tsx`.

## What planning found (verified in the plans and code, 2026-12-09)
- **A draft carries everything the card shows** (DR: state, measurement or sum, kind, placement, ends and their words,
  sentence, question with choices, add_field, part, reason, history); the card needs no other read.
- **The pill needs a time**: a draft's last history entry's `at` (DR.6) orders pending items (AS.3).
- **A setup turn is paid** (≈ ½¢): asking clears the undo stack (UD.5); Accept is a normal undoable change (UD.4).

## Unit 1 — Asking and the card

**Unit id:** `VA4b·U1` · **Rows:** VA4b·C1–C4 · **Changes app files:** yes

### Goal
VA-D10, VA-D11: a new line (drawn, or armed with a measurement) is a draft and is asked at once; while asked the row
reads `Assistant is reading the line…` and its line is grey dashed; the card for each answered state.

### Files
New: `…/__tests__/va4b_proposals.test.tsx`. Edited: `dimensions/{ViewsPage.tsx, ViewCanvas.tsx, LineCard.tsx,
words.ts}`.

### Core mechanisms
None.

### Ordered tasks
1. Available → after `viewDraftAdd`, `viewSetupAsk(id)` (an armed line's draft carries its measurement); the undo
   stack is cleared (UD.5). Unavailable → VA3b's by-hand path.
2. The card: `proposed` → the sentence, `PrimaryButton` `Accept` (→ `viewDraftConfirm`), then VA3b's controls applied
   to the draft (`viewDraftUpdate`; it stays a proposal); `question` → the question, one `QuietButton` per choice
   (→ `viewSetupAnswer(id, {choice})`), a text field `Or answer in your words, then ↵` (Enter → `{text}`; absent for the
   add-field offer), `Set it by hand instead` (→ `viewSetupByHand`); `unplaced` after a turn → `I can't tell what this
   line measures. Pick the measurement below, then drag the dots onto its two ends.` and VA3b's Measures; `thinking` →
   `Assistant is reading the line…`.
3. The canvas: a `question` line's `?` badge at its midpoint (`data-testid="line-question-badge"`); colours by state
   (design README "State colours").
4. Tests (C1–C4).

### Criteria (4 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA4b·C1(a) | a drawn line is asked | draw across the legs | `viewDraftAdd` then `viewSetupAsk(<draft id>)`, each once; the row's sub `Assistant is reading the line…`, its dot `data-state="thinking"`; `UndoButton` `disabled` | VA-D10, SC.1, UD.5 |
| VA4b·C1(b) | an armed line is asked with its measurement | arm `Depth`; draw | `viewDraftAdd` with `dimension_id: 3`, then `viewSetupAsk`; `viewDraftConfirm` not called | VA-D10, VA-D11 |
| VA4b·C2(a) | the proposal card | the draft answered `proposed` (VA4a·C4(a)'s content); select it | the sentence `Leg gap, between the front left leg and the front right leg, drawn across the opening at mid-height.`; exactly one primary button, `Accept`; `Measures` shows `Leg gap`; `Between` reads `front left leg, inner edge and front right leg, inner edge` with `Drag the dots on the drawing to move an end`; `Drawn` `Across` pressed; `Kind` `One line`; `Fine placement`; `Delete line`; the row's sub `Proposal to check` | VA-D11, KT.5, MC-VA2 |
| VA4b·C2(b) | Accept | click `Accept` | `viewDraftConfirm(<id>)` once; the row `Leg gap` · `Confirmed` | VA-D11, DR.4 |
| VA4b·C2(c) | changed before Accept | click `Outside` in `Drawn`; then `Accept` | `viewDraftUpdate(<id>, {placement: 'outside'})`; the row still `Proposal to check`; then `viewDraftConfirm(<id>)` | VA-D11 ("every part of a proposal can be changed by hand") |
| VA4b·C3(a) | the question card | answered `question` `Between the front legs or the back legs?` with `Front legs`, `Back legs` | that text; buttons `Front legs`, `Back legs`; `textbox` `Or answer in your words, then ↵`; button `Set it by hand instead`; the row's sub `Waiting for your answer`; one `line-question-badge` on the canvas | VA-D11, [design] |
| VA4b·C3(b) | answering | click `Front legs`; then (another question) type `under the apron` + Enter; then `Set it by hand instead` | `viewSetupAnswer(<id>, {choice: 'Front legs'})`; `viewSetupAnswer(<id>, {text: 'under the apron'})`; `viewSetupByHand(<id>)` | SC.4 |
| VA4b·C3(c) | the add-field offer | answered `question` with `add_field: 'floor_clearance'` | the question text, buttons `Add Floor clearance` and `Pick another measurement`, no text field; clicking `Add Floor clearance` → `viewSetupAnswer(<id>, {choice: 'Add Floor clearance'})` | VA-D11, SC.4 |
| VA4b·C4(a) | can't tell | answered `unplaced` with a history entry | `I can't tell what this line measures. Pick the measurement below, then drag the dots onto its two ends.`; the line `data-state="unplaced"` (dashed); its row `Could not be placed`; choosing `Depth` → `viewDraftUpdate` then `viewDraftConfirm` | VA-D11 |
| VA4b·C4(b) | other lines while one waits | a `question` draft exists; draw another line | `viewDraftAdd` and `viewSetupAsk` for the new one; the first stays `question` | [design] (interaction 5) |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit` · `npm run typecheck`

## Unit 2 — Pending, pill, unavailable; the guide

**Unit id:** `VA4b·U2` · **Rows:** VA4b·C5–C7 · **Changes app files:** yes

### Goal
AS.3–AS.5 on Views: `pending` = drafts the agent answered (`question`, `proposed`, `unplaced` with history), each `{id,
name (measurement or "Line"), state, at (last history at)}`; the pill selects its line on the page; never opens by
itself. VA-D17: `viewAssistantStatus` unavailable → the circle dimmed, the canvas hint and the card's text, no asking,
`Redraw example` and `Make the example drawing` disabled with the reason.

### Files
New: `…/__tests__/va4b_questions.test.tsx`. Edited: `ViewsPage.tsx`, `ViewCanvas.tsx`, `words.ts`; `docs/guide/
{02_architecture.md, 01_product.md}`.

### Core mechanisms
None.

### Ordered tasks
1. The registration's `pending`, `select` (selects the line on the page), `unavailable` (§4.9 text from AV's reason).
2. Unavailable: the canvas hint `Assistant is off · <reason>. Draw a line, then pick what it measures.`; drawn lines
   are not asked; the paid buttons disabled with the title `Assistant is off · <reason>`.
3. Guide; tests (C5–C7).

### Criteria (3 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA4b·C5(a) | badge and pill, folded | the card folded; drafts answered: Width `proposed` (at 100), Leg gap `question` (at 200) | the badge `2`; the pill `Leg gap` · `needs your answer`; the card stays folded | AS.3, AS.5, VA-D4 ("never forces itself open") |
| VA4b·C5(b) | the pill selects the line | click the pill | the card open on `Leg gap` (its question shown); the list row `Leg gap` selected; the canvas line selected (handles shown) | AS.3, MC-VA5 |
| VA4b·C5(c) | answered items leave the badge | Accept Width's proposal | the badge `1` | AS.3 |
| VA4b·C6(a) | off: everything by hand | `viewAssistantStatus` → `{available: false, reason: 'offline'}`; draw a line | the circle `data-unavailable="true"`; the canvas hint `Assistant is off · you're offline. Draw a line, then pick what it measures.`; `viewDraftAdd` called, `viewSetupAsk` not; the row `Pick measurement` | VA-D17, AV |
| VA4b·C6(b) | off: the card and paid buttons | open the circle with nothing selected | the card reads `Assistant is off · you're offline. Everything still works by hand.`; `Redraw example · about 3¢` `disabled` with the title `Assistant is off · you're offline` | VA-D17 |
| VA4b·C6(c) | each reason's words | reasons `no_key`, `day_limit`, `no_research` | hints with `no OpenAI key in Settings → Research`, `today's spending limit is reached`, `research is not set up` | AV, §4.9 |
| VA4b·C7(a) | answers arrive by themselves | a `thinking` draft selected; the mocked `viewDrafts` answer changes to `proposed` and `qk.viewDrafts(3, null)` is invalidated | the card shows the proposal and `Accept` with no click | §4.6 (bridge), VA-D4 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit src/lib/query` · `npm run typecheck`

## Carried from VA3b review (master plan v5)
1. **Photo choice in the kit** (note 1): the New view dialog's `<button className="sk-shot">` becomes a kit part
   (`ShotChoice` or similar in `components/settings-kit/`, exported from `index.ts`); the dialog uses it.
2. **C6(a)'s test** (note 3): assert the lines come back with "Drawing".
3. **A dropped change** (note 4, UD.1 v5): not tracked; test: switch item type with a save pending → no `Not saved`.
4. **The "↺" restore button** (note 5): an accessible name (`aria-label="Bring back <name>"`), tested by role and name.

## Carried from VA4a review (master plan v7; small backend fixes with one test each)
1. **`thinking` after a quit:** the ensure step (or the drafts read at open) turns a draft left `thinking` into
   `unplaced` with the reason `The app closed while the assistant was reading this line.`; test.
2. **By hand during a turn:** `setup_by_hand` on a `thinking` draft is refused (`setup_busy` or the existing refusal);
   the card offers `Set it by hand instead` only when not thinking; test.
3. **Turn number:** counts turns (asks, answers, fixes), not answers only, so Ask again starts a new turn number; test.
4. **`view_setup.asked … calls=1`** is logged only when a call was made (no key / day limit → `calls=0` or no line); test.
5. **C6(b):** restore a test that an answer's ends snap (`va4a_setup_call.rs`).
6. **Events:** `GuideDraftsChanged` arrives twice per finished turn; event tests count "at least one".

## Closing gate (once, after the last unit; master_plan_settings.md §3)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure › Views page: the registration's `pending` / `unavailable`, the
  asking path, the card per state.
- `docs/guide/01_product.md` the Dimensions guide row: the assistant proposes, asks or says it can't tell; Accept;
  works by hand when off.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit
src/lib/query` · `npm run typecheck`. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by
reading: `--ai*` colours only on what the agent proposed or asks, `--danger` only for unplaced / failures (VA-D4 colour
rule); the Assistant never opens on a pending change (AS.5); no ask while unavailable.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data. **Paid:** each line the assistant reads is about ½¢ (about 5¢ for this try-out).
1. On a view with its example drawing, drag across the legs: the line turns grey "Assistant is reading the line…",
   then blue with a proposal in the round Assistant's card. Read it; Accept.
2. Draw a line it cannot be sure of (between two legs that could be front or back): it asks; answer with a button, or in
   your words + Enter.
3. Draw a floor clearance on a type without that measurement: it offers to add the shop field; add it.
4. Fold the Assistant (–), draw two lines, wait: the badge counts them and the pill names the newest; click the pill.
5. Turn the Wi-Fi off and reopen the page: the Assistant button is dimmed, the hint says you are offline, drawn lines
   ask you to pick the measurement; Redraw example is disabled.
6. Settings → AI spending: the assistant's cost is in today's total (no session listed for it).

## Review log

### 2026-12-10 — implement r1 (claude fable)
Handoff: `docs/implementation/handoffs/implementer/handoff_VA4b_assistant_on_views_implement_r1.md`. Checkpoints:
U1 `1fe6c0e6`, U2 (with the four items carried from VA3b) `a5077750`, the six items carried from VA4a `f0f51642`.

**Built.**
- **U1.** With the assistant available, a drawn line (armed or not) is a draft asked at once (`viewDraftAdd`, then
  `viewSetupAsk`); the undo stack is cleared. `LineCard` has one card per draft state (thinking, proposed with Accept,
  question with choices / free answer / by hand, the add-field offer, can't tell). `ViewCanvas` draws the "?" badge
  and dashes thinking and unplaced lines.
- **U2.** The Views registration's `pending` (the drafts the assistant answered, each with its last turn's time),
  `unavailable` from `viewAssistantStatus`; off: no asking, the canvas hint, the paid buttons disabled with the reason.
  Guide files.
- **Carried from VA3b:** kit `ShotChoice`; C6(a) sees the lines come back; a dropped change is not tracked (kit
  `NOT_MADE`, both pages); the "↺" button is named `Bring back <line>`.
- **Carried from VA4a (Rust):** `thinking` drafts become `unplaced` at store open; `setup_by_hand` refused while
  thinking; the turn number; `view_setup.asked … calls=<0|1>`; C6(b) 4 px off the edge; C11(c) waits for the event.

**Assumptions** (smallest option consistent with 08E; each is one sentence in the handoff).
1. "Can't tell" (and a pending `unplaced`) = an `unplaced` draft whose last history turn is not `by_hand`; an
   `unplaced` draft with no history, or set by hand, is the by-hand card and is not pending.
2. A line the assistant is reading offers nothing in its card and cannot be deleted (SC.6; ⌫ does nothing on it).
3. A drawn line with no measurement that the assistant reads or asks about is named `Line` in the list and the card
   (`Pick measurement` stays the name of a line the owner is to pick for).
4. A proposal's "Fine placement" holds the Side only (a draft stores no distance or number side), with one sentence
   saying the rest can be set after Accept.
5. Measures on a proposal changes the draft and does not confirm it (Accept does); on an unplaced line it confirms at
   once, as VA3b.
6. `Set it by hand instead` pushes nothing on the undo stack and does not clear it (UD.4 lists no inverse; no call).
7. A refused `viewSetupAsk` shows the refusal as the page's alert and leaves the line to be set up by hand (undoable).
8. The question card also has `Delete line`; the add-field offer keeps `Set it by hand instead`.
9. `Try again` (a failed example) stays enabled while the assistant is off: AV lists Redraw, Make and Try on only.
10. An answered `question` / `proposed` draft without a readable history is pending at its `created_at`.
11. The turn number is the assistant's earlier replies on the draft + 1 (a turn that failed before a reply reuses its
    number; each turn has its own run, so no key collides).
12. A dropped change leaves the header on the save that was made (or the status before it); nothing names the dropped
    edit.

**Deviations.**
1. **Rust changed** in a milestone whose Goal says "Not here: a Rust change" and whose closing gate lists only the
   frontend commands: the plan's own "Carried from VA4a review" asks for it (as VA3b's did). The full gate of master
   plan §8 was run, the Rust suite as `--no-run`, then `--workspace --exclude psm-testkit --no-fail-fast`, then
   `-p psm-testkit --no-fail-fast` (the same test programs as `cargo test --workspace`, split so each command ends
   inside the session's 10-minute command limit; `--no-fail-fast` is the VA4a reviewer's lesson).
2. **C1(a)** the list's state dot is the kit's `data-dot="thinking"`; the canvas line carries `data-state="thinking"`
   (both asserted). The row's title is `Line` (assumption 3).
3. **VA3b tests:** the declared mock lives in the shared fixture (`va3b_fixture.tsx` `World.assistant`, default off
   `no_research`; `va3b_mocks.ts` gains the VA4a commands). Besides `va3b_c12a`, three tests run with the assistant
   on: `va3b_c16c` (it ends on the card's empty text), `va3b_c4c` ×2 (they click `Redraw example`, disabled when off).
   No assertion of theirs changed. Re-derived by the carried items: `va3b_c6a` (+ lines back), `va3b_c18` (the button's
   name), `va2_measurements` `va3b_carried_va2_1…` → `va4b_carried_va3b_3…` (now `Saved`, never `Not saved`, no Retry).
4. **Files beyond the units' lists:** `kit.css` (dashes, the badge, the card's question styles), `ItemList.tsx`,
   `useSaveStatus.ts`, `ShotChoice.tsx`, `index.ts` (kit), `NewViewDialog.tsx`, `MeasurementsPage.tsx`,
   `docs/guide/05_working.md`, and the carried items' Rust files.
5. `asked_line` takes the number of calls (its one caller and C4(a)'s test follow).

**For the reviewer.** `--ai*` is used by the pill, the badge, the row and line dots/strokes of `proposed` / `question`
and the "?" badge only; `--danger` by `unplaced`. The card never opens on `pending` (the registration only hands the
list to the kit's Assistant, AS.5 unchanged). No ask while unavailable: `draw` asks only when `assistantOn()`.
Not tried in the real app (the try-out is paid).


### 2026-12-10 — review r1 (opus): APPROVED_WITH_NOTES
Handoff: `docs/implementation/handoffs/reviewer/handoff_VA4b_assistant_on_views_review_r1.md`.

**Verified correct.**
- **Perimeter:** the paths committed in `1fe6c0e6`, `a5077750`, `f0f51642` and `3891a335` are exactly the files the
  handoff declares. The † files are disclosed as deviation 4.
- **Checks (Review mode, run once):** `npx vitest run src/features/settings src/components/settings-kit src/lib/query`
  passed 67 files and 443 tests. `npm run typecheck` exited 0. The implementer's full-gate stamp at `f0f51642` stands,
  because the production tree is unchanged since that commit.
- **C1–C4 (U1):**
  - `draw` asks (`viewDraftAdd` → `viewSetupAsk`, then `'clear'`) only when `assistantOn()`. An armed draft carries
    `dimension_id`.
  - `LineCard` renders one card per state:
    - thinking: the sentence only;
    - question: choices, a free answer (absent when `add_field`), by hand and Delete;
    - proposed: the sentence, one `PrimaryButton` Accept, and the controls changing the draft (`measure` on a proposal
      does not confirm);
    - unplaced with an assistant turn: `CANT_TELL`.
  - The tests drive the real page and assert the exact calls, order, rows and card text.
  - C1(a) builds an undo entry first, so `UndoButton` disabled is a real observation.
  - C3(b) also checks that the by-hand button is absent while thinking (carried VA4a 2).
- **C5–C7 (U2):**
  - `pending` holds the drafts in question, proposed, and unplaced-with-turn states, each with its last turn's `at`.
    The pill's "newest" is discriminated (Leg gap at 200 beats Width at 100).
  - The card stays folded (AS.5).
  - The off texts match §4.9 for all four reasons.
  - `Redraw example` and `Make the example drawing` are disabled, with the title.
  - C7(a) changes the mocked drafts and invalidates the query, as the bridge does.
- **Review-mode reads:**
  - `--ai*` appears only on proposed and question dots and lines, the "?" badge, and the kit's badge and pill.
  - `--danger` appears only on unplaced (plus pre-existing failure styles).
  - The registration only hands `pending` to the kit; nothing opens the card except a selection the owner makes
    (drawing, the pill, a row).
  - Nothing is asked while unavailable.
- **Carried items:**
  - VA3b: `ShotChoice` in the kit; `NOT_MADE` (a dropped change is neither Saved nor Not saved); `Bring back <name>`;
    C6(a) lines back.
  - VA4a: `thinking` becomes `unplaced` at ensure; `setup_by_hand` is refused while thinking; `turn_number` counts
    replies; `asked_line(draft, calls)` counts sent calls; C6(b) starts 4 px off the edge; C11(c) asserts "at least
    one" event and waits for it.
- **Assumptions 1–12:** none contradicts 08E. They are reported in the narrative.
- **H1–H8:**
  - "Add <field>" writes the guide, not Shopify (H1).
  - The interrupted-turn reset makes a restart converge (H4).
  - The setup logic stays in `psm-research`, and the commands stay thin (H8).

**Notes** (in `docs/implementation/backlog_settings/VA4b_assistant_on_views.md`, none blocking):
1. A failed or interrupted turn never shows its `reason`. After a failed answer-turn, the card says "I can't tell…".
2. A `thinking` line whose background turn dies without an answer cannot be deleted or set by hand until the app restarts.
3. Try-out step 4's order: drawing selects the new line and opens the card, so fold after drawing.
4. The closing gate's `cargo test --workspace` does not fit one 10-minute command after a rebuild. The implementer's
   split could be named in plans.
