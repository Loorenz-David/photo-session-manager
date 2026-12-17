---
phase: UCm_use_another_shot
title: Usage corrections 2026-12-17, Use another shot — the owner picks a session photo for one view, it is drawn at once and kept for that view over its container until Back to shot N, and dropped by itself when that photo is deleted
difficulty: normal
projection: no
depends_on: UCl_views_never_wait
blocked_on: none
implementer: opus
---
# UCm — Use another shot (book `08D` §30.4, §30.3 last sentence, §29; changelog E44; correction UC24)

**Tracker:** APPROVED — 2026-12-17, opus: review r1 APPROVED_WITH_NOTES; perimeter = declared files + disclosed re-derivations (`b9e89e35^..16810a44`); stem 14, `illustrator::` 188, p01 20, cr32 22, `ucm_c6`, bindings (no diff), 7 window files 77, clippy/fmt/typecheck green (reviewer run); all 10 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 3 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
`plans/UCl_views_never_wait.md`'s Tracker line reads APPROVED.)

## Goal
A stored per-(session, view) shot choice that wins over the container (`view_sources`, UCl's seam), set by **Use another
shot** (drawn at once by Draw's rule) and dropped by **Back to shot N** or by itself when the chosen photo is deleted or
leaves the session (SC). On the Mac: the action on every drawing card in every state but drawing (the strip, the large
view, the AI review's Drawings section), a picker of the session's photos, "Shot chosen by you".
**Not here:** the phone (Mac only; it shows the view's drawing as before); the per-view scan itself (UCl).

## How to work this plan (flow.md §10; master_plan_uc_1217.md §3)
One runner phase of 2 units, **in order**. After each unit run its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** `UCm·C<n>(<row>)`; tests named after their row (`ucm_c1a_<slug>`).
- **Open details:** book `08D` §30.4, §27.4–§27.7, §29; `master_plan_uc_1217.md` §4.4 (names), §6 SC, §7 D11–D14;
  `master_plan_uc_illustrator.md` §6 RT, QS, FP, CD; then the smallest option. Record each under **Assumptions**.
- **Fast data:** the card list stays the kept `qk.drawings(s)` answer refreshed by `illustrations_changed`; the picker
  reads the session's photos from the kept session view (`reads.sessionView`), never its own copy; the choose and follow
  actions go through the strip's drawings lane (`useDrawingNotes` `queue`, RT.4) — AI calls are never instant (IA10).
- **UI:** no Claude Design; reuse `components/ui/dialog`, `Thumb` (`features/workspace/PhotoTile.tsx` ~36), the card's
  action row (`DimensionActions`); words only in `drawingWords.ts`; no new colour.
- **Declared re-derivations** (`master_plan_uc_1217.md` §8, UCm).
- **Reviewer notes** go to `docs/implementation/backlog_uc_1217/UCm_use_another_shot.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | The stored choice, `view_sources` honouring it, choose / follow actions and commands, dropped by itself, card field, bindings | 6 | yes |
| U2 | The card's actions and words, the picker, Back to shot N, refusals, guide | 4 | yes |
| **Total** | | **10** | |

## Read first (whole milestone)
- Book `08D` §30 (all), §29, §27.4–§27.7, §18 items 1–2; evidence `usage_2026-12-17.md` §2.
- `master_plan_uc_1217.md` §4.3 (`view_sources`), §4.4, §4.5, §5 (UC24), §6 SC, VW, §7 D11–D14, §8 (UCm).
- Code: `crates/infra/src/sqlite/ensure.rs` (`ensure_illustrator_tables` ~126); `crates/research/src/store.rs`;
  `crates/research/src/illustrator/{trigger.rs (view_sources, scan_session), actions.rs (illustrations_list_of,
  illustration_draw ~1170, accepted/refused helpers), api.rs, run.rs (views_of_photo)}`, `crates/research/src/
  api_impl.rs`; `apps/desktop/src-tauri/src/commands/illustrations.rs` (`illustration_draw` ~334 and its registration);
  `apps/desktop/src/services/illustrations.ts`; `apps/desktop/src/lib/query/{readGuard.ts, reads.ts (sessionView ~166)}`;
  `apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, DimensionsStrip.tsx, drawingWords.ts,
  useDimensionStage.ts, PhotoTile.tsx (Thumb)}`; `apps/desktop/src/features/form/ReviewDrawings.tsx`; tests
  `apps/desktop/src/features/workspace/__tests__/{ucb_card_status.test.tsx, id3_strip.test.tsx}`,
  `crates/testkit/tests/suite/illustrator/{id2_commands.rs, ucl_views.rs}`, `crates/testkit/tests/suite/
  p01_storage_identity.rs` (~963).

## Unit 1 — The stored choice

**Unit id:** `UCm·U1` · **Rows:** UCm·C1–C6 · **Changes app files:** yes

### Files
New: `crates/testkit/tests/suite/illustrator/ucm_shot_choice.rs`. Edited: `crates/infra/src/sqlite/ensure.rs`,
`crates/research/src/{store.rs, api_impl.rs}`, `crates/research/src/illustrator/{trigger.rs, actions.rs, api.rs}`,
`apps/desktop/src-tauri/src/commands/illustrations.rs` (two commands, the card DTO field), the command registration
(`apps/desktop/src-tauri/src/lib.rs` beside `illustration_draw`) and the test fakes of `IllustratorApi` there,
`apps/desktop/src/services/{bindings.ts (regenerated), illustrations.ts}`, `apps/desktop/src/lib/query/readGuard.ts`,
`crates/testkit/tests/suite/{illustrator/mod.rs, p01_storage_identity.rs}`.

### Core mechanisms
None.

### Ordered tasks
1. The table (§4.4) and the store functions.
2. `view_sources` honours an eligible choice (SC.2); the scan drops ineligible choices (SC.4).
3. `illustration_shot_choose` / `illustration_shot_follow` (SC.1, SC.3), `IllustratorApi`, commands, card
   `chosen_photo_id`; bindings; TS services filed as ACTION.

### Criteria (6 criteria)
Fixture: `ucl_views.rs`'s fixture (Chairs; S1 Front, S2 Side; P1 in S1, P2 in S2), plus P3 a `condition` photo with an
adjusted preview not in any container, P4 an `unreviewed` one; P1 and P2 drawn (styled); `auto` on.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCm·C1(a) | `IllustratorApi::shot_choose` | (session, Side, P3); P3 never drawn | `Ok`; one queued run for P3 kind `draw`; `illustration_shot_choices` holds (session, Side, P3); one `illustrator.shot_chosen` line | 08D §30.4 "drawn at once (Draw's rule …)"; SC.1 |
| UCm·C1(b) | same | (session, Side, P1) — P1 already has a styled drawing in the session | one queued run for P1 kind `place`; after it runs, no style call was made and Side's row has P1's `drawing_id`, `source_photo_id == P1` | SC.1; CD.2 |
| UCm·C1(c) | same | `auto` off; and separately the session published | the run is queued in both cases | SC.1; D11 |
| UCm·C1(d) | same | a photo of another session; a `deleted` photo of this session; an unknown view id | each `Err(IllustrationActionRefused)`; nothing stored, nothing queued | SC.1 |
| UCm·C1(e) | same | a `draw` run for P3 already queued | `Err(illustration_busy {state: "waiting"})`; the choice (Side, P3) **is** stored | SC.1; RT.1 |
| UCm·C2(a) | `illustrations_list` + runner turns | C1(a) delivered; then the session's order changed so P4 fills S2 (as `uca_runtime`'s re-order); turns until idle | Side's card: `source_photo_id == P3`, `chosen_photo_id == Some(P3)`, state not `out_of_date`; no run for P4 is queued for Side | 08D §30.4 "wins over the container: re-ordering … does not change it"; SC.2 |
| UCm·C2(b) | same | the template also has view "Side detail" on S2 (no choice) | "Side detail" follows S2 (its card's `source_photo_id == P4`) while Side keeps P3 | SC.2 |
| UCm·C3(a) | `IllustratorApi::shot_follow` | C1(a) delivered (Side on P3) | `Ok`; the choice row gone; one run queued for P2 kind `place` (P2 has a styled drawing); after it, Side's row `source_photo_id == P2`; `chosen_photo_id == None`; one `illustrator.shot_followed` | 08D §30.4 "Back to shot N, which drops the choice and follows the container again"; SC.3; D13 |
| UCm·C3(b) | same | S2 empty at that moment | `Ok`; the choice gone; nothing queued; Side's card shows its last drawing `out_of_date` after a turn | SC.3 |
| UCm·C3(c) | same | a view with no choice | `Err(IllustrationActionRefused)` | SC.3 |
| UCm·C4(a) | runner turns | C1(a) delivered; P3 classified `deleted` | after one turn: the choice row gone; one `illustrator.shot_dropped … photo=<P3> reason=deleted`; Side's row `out_of_date` (its source is now P2's container photo); `IllustrationsChanged {session}` emitted | 08D §30.4 "deleted or classified out drops the choice by itself"; SC.4 |
| UCm·C4(b) | same | P3 moved to another session (the photo move service) | the same with `reason=moved` | SC.4 |
| UCm·C4(c) | `illustrations_list` before any turn | C4(a)'s deletion | Side's `chosen_photo_id == None` already (ignored by `view_sources`) | SC.2, SC.4 |
| UCm·C5 | the per-view scan (UCl's VW.1 through `view_sources`) | a choice (Side, P4) where P4's latest run failed and P4 has no drawing; one turn | Side's row `failed` with that run's reason (`source_photo_id == P4`) | SC.2; VW.2 |
| UCm·C6 | the Mac commands through the mock app (as `a25_c23a_new_commands_reach_wired_app_and_bindings`, `apps/desktop/src-tauri/src/lib.rs` ~90) with `TestApp::with_research()` | `illustration_shot_choose {sessionId, viewId, photoId}` for a ready photo of the session; then `illustration_shot_follow {sessionId, viewId}` | the first answers `null` and the store holds the choice; the second answers `null` and the choice is gone; `illustrationShotChoose` and `illustrationShotFollow` are filed as ACTION (`readGuard.ts`, checked by `cr30_read_guard.test.ts`) | SC.1, SC.3 |

**Unit test commands:** `cargo test -p psm-testkit --test suite illustrator::ucm_shot_choice::` · `cargo test -p
psm-testkit --test suite illustrator::` · `cargo test -p psm-testkit --test suite p01_storage_identity::` · `cargo test -p
psm-desktop ucm_c6` · `cargo test -p psm-desktop export_bindings` · `cd apps/desktop && npx vitest run
src/lib/query/__tests__/cr30_read_guard.test.ts`.

## Unit 2 — The screens

**Unit id:** `UCm·U2` · **Rows:** UCm·C7–C10 · **Changes app files:** yes

### Files
New: `apps/desktop/src/features/workspace/ShotPicker.tsx`, `apps/desktop/src/features/workspace/__tests__/
ucm_use_another_shot.test.tsx`. Edited: `apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx,
drawingWords.ts, useDimensionStage.ts (the picker's open state, shared by the strip and the AI review section)}`,
`apps/desktop/src/features/workspace/DimensionsStrip.tsx` and `apps/desktop/src/features/form/ReviewDrawings.tsx`
(mount the picker), `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms
None.

### Ordered tasks
1. `actionsOf`: `use_another_shot` in every state but `drawing`; `back_to_shot` when `chosen_photo_id !== null`
   (every state but `drawing`); the "Shot chosen by you" line.
2. `ShotPicker` (SC.6) on the session's kept view; pick → `queue(view, () => illustrationShotChoose(…))`, close.
3. Back to shot N → `queue(view, () => illustrationShotFollow(…))`.
4. Guide: `01` (Use another shot), `02` (the stored choice, `view_sources`), `04` (append: "deleting or moving a photo ↔
   a view's chosen shot"), `05` (the three `shot_*` lines).

### Criteria (4 criteria)
Fixture: `DimensionsStrip` (and, for C7(c), `ReviewDrawings` inside its form context) with `illustrationsList` and the
illustration services mocked and the session's kept view answered with photos: M1, M2 (`main`, session order M2 then
M1), K1 (`condition`), U1 (`unreviewed`), D1 (`deleted`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCm·C7(a) | window DOM | one card per state: `waiting`, `preparing`, `ready`, `queued`, `drawing`, `needs_points`, `needs_check`, `to_check`, `out_of_date`, `failed`, `removed` | "Use another shot" is in the action row of every card except `drawing` (10 of 11) | 08D §30.4 "in every state but drawing"; §30.3 "A waiting card offers Use another shot"; SC.5 |
| UCm·C7(b) | same | open the large view of a `to_check` card | its action row has "Use another shot" | 08D §30.4 "the large view"; SC.5 |
| UCm·C7(c) | `ReviewDrawings` | a `failed` card listed in the AI review | its action row has "Use another shot" | 08D §29, §30.4; SC.5 |
| UCm·C8(a) | window DOM | press "Use another shot" on Side (`source_photo_id` = M1) | a dialog "Use another shot for Side" lists, in order, M2, M1, K1, U1 (no D1); M1 is marked "In use" | 08D §30.4 "Main first, then condition and unreviewed; deleted never … the photo in use marked"; SC.6; D12 |
| UCm·C8(b) | same | pick K1 | `illustrationShotChoose` called once with `(sessionId, Side's view id, K1)`; the dialog closes; the card says "Waiting…" until the list answers | SC.1, SC.6; RT.4 |
| UCm·C8(c) | same | the service rejects `{ code: 'illustration_busy', data: { state: 'drawing' } }` | the card says "Already drawing" | RT.3; SC.1 |
| UCm·C9(a) | window DOM | a card with `chosen_photo_id` set, `shot: 2`, state `to_check` | the card shows "Shot chosen by you" and the action "Back to shot 2"; with `shot: null` "Back to its shot" | 08D §30.4 "the card says 'Shot chosen by you' and offers Back to shot N"; SC.5 |
| UCm·C9(b) | same | press "Back to shot 2" | `illustrationShotFollow` called once with `(sessionId, viewId)`; "Waiting…" on the card | SC.3 |
| UCm·C10 | window DOM | after C8(b) the mocked list answers Side with `chosen_photo_id` K1 and state `queued` (an `illustrations_changed` for the session) | the card shows "Shot chosen by you" and "Waiting · next" or "Waiting · n before it" from the kept list; no component keeps its own copy (the large view, if open, shows the same) | QS.5; SC.5; guide 03 §Fast data |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/workspace/__tests__/ucm_use_another_shot.test.tsx
src/features/workspace/__tests__/ucl_card_words.test.tsx src/features/workspace/__tests__/id3_strip.test.tsx
src/features/workspace/__tests__/ucb_card_status.test.tsx src/features/form/__tests__/ucd_review_drawings.test.tsx` ·
`cd apps/desktop && npm run typecheck`.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- The picker's thumbnail size and grid (existing thumbnail and dialog styles, D14).
- Where "Shot chosen by you" sits on the card (under the state words; `data-shot-chosen`).
- Whether the large view closes on pick (it stays open; the card it shows updates from the kept list).
- How the scan reads the choices (one query per scanned session).

## Manual try-out (owner; this Mac, dev data, master plan §11; an OpenAI key is needed for step 3)
1. Start the app on the dev data and open a session with drawings.
2. On a drawing card press **Use another shot**: the session's photos open, Main first, then condition and unreviewed,
   with the one in use marked.
3. Pick another photo: the card says "Waiting…", then the drawing is made from that photo, and the card says "Shot chosen
   by you".
4. Re-order the photos so another photo fills that container: the view keeps your photo.
5. Press **Back to shot 2**: the view follows its container's photo again.
6. Choose a shot again, then delete that photo: the view goes back to its container by itself.
7. The same button is on the large view and in the item form's AI review › Drawings.

## Guide files
`docs/guide/01_product.md`, `02_architecture.md`, `04_change_impact.md` (append, U2 task 4), `05_working.md`.

## Review log

### 2026-12-17 — implement r1 (Claude Opus 5.5)
**Built.** U1 (`b9e89e35`): table `illustration_shot_choices` (`ensure_illustrator_tables`), store `shot_choice_set` /
`shot_choice_drop` / `shot_choices` (+ `photo_session_class`); `view_sources` gives a view its stored choice while the photo
is in the session and not `deleted` (`chosen_shots`, `trigger::choice_out`), else its container's photo; each scan first
drops choices no longer in force (`shot_dropped … reason=deleted|moved`, `IllustrationsChanged`). `illustration_shot_choose`
(refused: view not in the guide, photo not in the session or deleted) stores the choice in the transaction that queues
Draw's rule (`place` with a styled drawing in the session, else `draw`), regardless of `auto` and publishing; busy keeps
the choice and answers `illustration_busy`. `illustration_shot_follow` (refused without a stored choice) drops it and
queues Draw's rule for the container's photo, nothing for an empty container. Both note the session and log
`shot_chosen` / `shot_followed`. Card `chosen_photo_id`; `IllustratorApi::{shot_choose, shot_follow}`; Tauri commands
`illustration_shot_choose` / `illustration_shot_follow` (registered with `illustration_draw`, in the research-unavailable
list); bindings regenerated; TS `illustrationShotChoose` / `illustrationShotFollow` filed ACTION. U2 (`bbd15a10`):
`actionsOf` appends **Use another shot** in every state but `drawing` and **Back to shot N** / **Back to its shot** while a
choice is in force (`labelOf`); `ShotChosenLine` ("Shot chosen by you", `data-shot-chosen`) on the card and the large
view; `ShotPicker.tsx` (dialog "Use another shot for <view>", Main → condition → unreviewed by position, deleted never,
"In use" on the card's `source_photo_id`), reading the kept `reads.sessionView`; its open state `picking` in
`useDimensionStage`, mounted in the strip and the AI review's Drawings section; pick and Back go through the drawings lane
(`queueAction`). Guide 01, 02, 04 (appended), 05.
**Assumptions.** A1 the card DTO's `chosen_photo_id` is optional (absent when none, as `piece_tap`), so the 18 window
fixtures that build a card stay unchanged; the window treats absent and null alike. A2 while a choice is in force the card
also shows `queued`/`drawing` (and its place in line) for a run of the chosen photo, not only of the row's old source photo,
so the card says "Waiting · …" while the chosen shot's drawing is on its way (QS.2 otherwise unchanged). A3 an unknown photo
id counts as `deleted` (`choice_out`). A4 both actions note the session for the next scan (so C3(b)'s out-of-date mark and
a busy choice's placing need no other event). A5 "Use another shot" is appended after a state's own actions; Back to shot
N after it. A6 picker grid: 4 columns of square `Thumb` buttons in the existing dialog, Tailwind classes, no new colour
(D14); the large view stays open on pick. A7 C5 is tested with Side having no row (P2 never drawn), the failed run and the
choice inserted, then one turn: VW.2 writes rows only for views without a drawing (08D §30.2 "a view without a drawing").
**Deviations.** Files outside the declared perimeter, each a re-derivation forced by the new table or button:
`crates/testkit/tests/suite/cr32_query_plans.rs` (`illustration_shot_choices` classified GROWING, `cr32_c1c`);
window tests `id3_strip`, `ucl_card_words`, `ucb_card_status` (U2 commands) and `cr37_not_on_this_piece` (gate): each exact
button list gains "Use another shot" (drawing cards unchanged); `id3_c17a` renamed `…_offers_use_another_shot`.
**Gate.** `npm run build` ok; `cargo test --workspace --no-fail-fast` 4909 passed, 4 failed → `cr32_c1c` fixed (stem green,
22), `ucn_settings_log` ×3 "start the isolated test process: Bad file descriptor" (process spawn under the parallel suite;
stem green alone, 3); clippy, fmt, typecheck green; `npm test` 2437/2439 → cr37 ×2 re-derived (file green, 6).

### 2026-12-17 — review r1 (Claude Opus 5.5): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git diff --stat b9e89e35^ 16810a44` = U1 + U2 files, the plan, the handoff, and the
disclosed re-derivations (`cr32_query_plans.rs`; `id3_strip`, `ucl_card_words`, `ucb_card_status`, `cr37_not_on_this_piece`
— each only gains "Use another shot" in an exact list; no assertion loosened). SC.1: `illustration_shot_choose` refuses
an unguided view and a photo whose `choice_out` is `Some` (other session, `deleted`, unknown), stores the choice inside
`queue_illustrate_with`'s transaction before the busy check (so busy keeps it, committed), picks `place`/`draw` by
`latest_styled_drawing`, ignores `auto` and publishing. SC.2: `view_sources` = in-force choice, else container; every
per-view reader (list, scan, delivery `views_of_photo`, Draw, Redraw) goes through it; the only direct
`container_sources` reader is `shot_follow` (correct: it is dropping the choice); the card's `shot` stays the container's
number. SC.3: refused without a stored choice; drop + Draw's rule for the container photo in one transaction; empty
container drops only. SC.4: `drop_stale_choices` runs first in every scan, logs `shot_dropped … reason=`, emits
`IllustrationsChanged`. SC.5–SC.6: `actionsOf` appends Use another shot except `drawing`, Back to shot N / its shot while
`chosen_photo_id` set; `ShotPicker` reads the kept `reads.sessionView`, groups main → condition → unreviewed by
`position`, drops deleted, marks `source_photo_id` "In use", picks through `queueAction`. Tests: all 24 tests read
against their rows, each observes the row's outcome at its boundary with exact values (C8(a) input listed out of order,
so the order is the picker's own). Checks (reviewer run): stem 14, `illustrator::` 188, `p01_storage_identity::` 20,
`cr32_query_plans::` 22, `ucm_c6` 1, `export_bindings` 1 (bindings unchanged), clippy `-D warnings`, fmt, 7 window files
77/77, typecheck — all green; the implementer's full-suite stamp stands (its 3 `ucn_settings_log` spawn failures are
another phase's tests, green alone). Assumptions A1–A8: none contradicts 08D §30.4 or SC. H1–H8 hold (thin commands,
no external write, research tables only, idempotent upsert). Guide 01/02/04/05 updated.
**Notes** (`backlog_uc_1217/UCm_use_another_shot.md`): R1 after Back the card reads "Out of date" until the container's
drawing lands (A2 covers only the chosen photo); R2 picker "Photo N" vs card "shot N" numbering; R3 C6's photo has no
preview (no effect).
