---
phase: UCb_illustrator_status_screens
title: Usage corrections, illustrator screens — the local-drawing switch, cards that say waiting (with place in line) or drawing, a refused tap that answers, waiting shown at the tap, an illustrator pill beside research and writer, the "Drawings ready" notice
difficulty: normal
projection: no
depends_on: [UCa_illustrator_runtime]
blocked_on: none
implementer: opus
---
# UCb — Illustrator status screens (book `08D` §27.1, §27.4–§27.6; changelog E39; corrections UC1 toggle, UC3–UC4 screens)

**Tracker:** APPROVED (2026-12-16, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 20 declared paths of `d45d9669`; window tests 161 files / 1025 green and typecheck clean (reviewer run); all 19 rows have a boundary test that fails on a wrong outcome; assumptions consistent with 08D §27; H1–H8 hold; `cr18_c7c` installer timing red on this Mac, untouched by UCb (backlog note); 3 notes)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCa_illustrator_runtime.md`.)

## Goal
The window shows what UCa made true: Settings › Illustrator gets the switch **"Use the local drawing when the AI drawing
cannot be made"** (off); a card (and its large view) says **"Waiting · n before it"** / **"Waiting · next"** for a
queued drawing and **"Drawing…"** only while it runs; a refused Draw/Redraw/Send back/Tap answers on the card
("Already drawing" / "Already waiting"); an accepted action shows **"Waiting…"** at once; an **illustrator pill** stands
beside the research and writer pills in the sessions list, the labels list and the session header; a one-time notice
**"Drawings ready for <SKU>"** appears when a session's drawings finish. All from the window's kept keys
(`qk.drawings`, `qk.researchOverview`) refreshed by change messages (QS.5).
**Not here:** any backend change (a needed one is a declared deviation); AI review (UCd); framing (UCe).

## How to work this plan (flow.md §10; master_plan_uc_illustrator.md §3)
One runner phase, one unit; run the **Unit test commands**, then a `CHECKPOINT (not approved):` commit.
- **Row ids** `UCb·C<n>(<row>)`; tests named after their row.
- **Open details:** book `08D` §27.4–§27.6; `master_plan_uc_illustrator.md` §4.1, §4.4 (exact words), §6 RT.3–RT.4,
  QS.5–QS.6, §7 D4–D8; guide `05_working.md` "How to make an action instant" rule 7 (`publishShown`/`useShown`) and
  `03_rules_and_principles.md` §Fast data; then the smallest option. Record under **Assumptions**.
- **Declared re-derivations:** `master_plan_uc_illustrator.md` §8 (UCb). Every other window test stays green, including
  `src/lib/query/__tests__/cr30_read_guard.test.ts` (no new read outside `lib/query`).
- **UI:** no Claude Design, no new colour: the pill reuses `pill research-pill` (and its dot while drawing); the card
  reuses `dimension-card-state` / `dimension-card-reason` and `ProgressDots`; Settings reuses `IllustratorSection`'s
  `Switch` row.
- **Implementer:** `implementer: opus` (flow log v1.9).
- **Reviewer notes** go to `docs/implementation/backlog_uc_illustrator/UCb_illustrator_status_screens.md`.

## Read first
- `master_plan_uc_illustrator.md` §4.1, §4.2 (`queued`, `queue_before`, `IllustratorOverview`, `illustration_busy`),
  §4.4, §6 RT, QS, §7.
- Code: `apps/desktop/src/features/settings/IllustratorSection.tsx` (type ~18, `Switch` ~36, rows ~115–120);
  `apps/desktop/src/features/workspace/{DimensionsStrip.tsx (run ~35), DimensionCard.tsx (wordsOf, actionsOf,
  DimensionActions), DimensionStage.tsx, SendBackPopover.tsx (refusal ~30), useIllustrations.ts,
  illustrationsCache.ts}`; `apps/desktop/src/features/sessions/{ResearchPill.tsx (ResearchPill, WriterPill, writerToast,
  WriterToasts, useResearchOverview), SessionRow.tsx ~73}`; `apps/desktop/src/features/shell/Header.tsx` ~218;
  `apps/desktop/src/features/labels/LabelRow.tsx` ~69; `apps/desktop/src/App.tsx` ~327; `apps/desktop/src/lib/query/
  {bridge.ts (~303 overview load, ~335 illustrations subscription), keys.ts, shown.ts}`;
  `apps/desktop/src/services/{illustrations.ts, research.ts, bindings.ts}`.
- Tests to copy the setup from: `features/workspace/__tests__/{id3_strip.test.tsx, id3_place_send_keep.test.tsx}`,
  `features/sessions/__tests__/{w3_writer_triggers.test.tsx, c2_session_badges.test.tsx}`,
  `features/settings/__tests__/id3_illustrator_section.test.tsx`, `lib/query/__tests__/mt1_bridge.test.ts`.

## Unit 1 — The switch, the card's states and answers, the pill, the notice

**Unit id:** `UCb·U1` · **Rows:** UCb·C1–C7 · **Changes app files:** yes (window only)

### Files
New: `apps/desktop/src/features/workspace/drawingWords.ts`, the four test files of master plan §4.7 (UCb). Edited:
`features/settings/IllustratorSection.tsx`, `features/workspace/{DimensionCard.tsx, DimensionsStrip.tsx,
DimensionStage.tsx, SendBackPopover.tsx}`, `features/sessions/{ResearchPill.tsx, SessionRow.tsx}`,
`features/shell/Header.tsx`, `features/labels/LabelRow.tsx`, `App.tsx`, `lib/query/bridge.ts`, `workspace.css` only if
a class is missing (no new colour), the re-derived tests of §8 (UCb), `docs/guide/{01_product.md, 04_change_impact.md}`.

### Core mechanisms
- `illustratorLabel(row)` and `drawingsToast(before, now, sku)` in `ResearchPill.tsx` — C5, C6 (pure, tested through
  their rows' DOM where possible; a direct test only for the word table C5(e)).

### Ordered tasks
1. Settings switch (§4.1 words), saving `{local_fallback}` like `auto`.
2. `drawingWords.ts`; `wordsOf`/`actionsOf` handle `queued` (Cancel, like `drawing`); the large view uses the same words.
3. RT.3–RT.4: the strip's `run` stops swallowing `illustration_busy`: it publishes the refusal for that card; the
   accepted action publishes "Waiting…" until the list answers; other refusals as today.
4. `IllustratorPill`, `IllustratorToasts` (QS.6), placed beside `WriterPill` / `WriterToasts`.
5. Bridge: the overview read is also offered on `illustrations_changed` (QS.5).

### Criteria (7 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCb·C1(a) | Settings › Illustrator (DOM, services mocked) | settings without `local_fallback` | a switch labelled "Use the local drawing when the AI drawing cannot be made", unchecked, with the §4.1 sub-text | 08D §27.1; §4.1 |
| UCb·C1(b) | same | turn it on | `illustratorSettingsSave` called once with `{"local_fallback": true}`; the switch shows the answer's value; a refusal shows its text in that row | 08D §27.1 |
| UCb·C2(a) | `DimensionCard` / strip (DOM) | card `state: 'queued', queue_before: 2` | text "Waiting · 2 before it"; no progress dots; actions exactly [Cancel] | 08D §27.5; QS.2; D6 |
| UCb·C2(b) | same | `queue_before: 0`; then `state: 'drawing'` | "Waiting · next"; then "Drawing…" with the dots and [Cancel] | QS.2 |
| UCb·C2(c) | large view (`DimensionStage`) | the same two cards | the same words as the small card | 08D §27.5 "never disagree" |
| UCb·C3(a) | strip (DOM) | `illustrationRedraw` rejects `{code: 'illustration_busy', data: {state: 'drawing'}}` | the card shows "Already drawing"; its pill and state unchanged; Redraw usable again | 08D §27.4; RT.3 |
| UCb·C3(b) | same | `illustrationDraw` rejects with state `waiting`; Send back's send rejects with state `drawing` | "Already waiting" on the Draw card; "Already drawing" in Send back's popover | RT.3 |
| UCb·C3(c) | same | after C3(a), an `illustrations_changed` for the session (or 4 s with fake timers) | the words are gone | RT.3; D4 |
| UCb·C4(a) | strip (DOM) | a `to_check` card; Redraw whose command never resolves | at once "Waiting…" on the card and in its large view; Redraw called exactly once | 08D §27.4; RT.4 |
| UCb·C4(b) | same | the list then answers the card `queued` (`queue_before: 0`) | "Waiting · next" replaces "Waiting…" | RT.4 |
| UCb·C4(c) | same | the command rejects `illustration_busy` | "Waiting…" goes; "Already drawing"/"Already waiting" shows; the stored card state is shown again | RT.4 |
| UCb·C5(a) | sessions list row (DOM; `researchOverview` mocked) | a row with `illustrator: {state: 'drawing'}` | an illustrator pill "Drawing…" with the dot, beside the research and writer pills | 08D §27.6; QS.4 |
| UCb·C5(b) | same | `{state: 'waiting', before: 2}`; `{state: 'waiting', before: 0}` | "Drawing waits · 2 before it"; "Drawing waits · next" | QS.4; §4.4 |
| UCb·C5(c) | same | `{state: 'needs_you', needs: 3}`; `{state: 'failed', failed: 1}`; `{state: 'failed', failed: 2}`; `{state: 'done'}` | "Drawings need you · 3"; "Drawing failed"; "2 drawings failed"; no pill | QS.4 |
| UCb·C5(d) | session header (DOM) | the header's session with `{state: 'waiting', before: 1}` | the header shows "Drawing waits · 1 before it" | 08D §27.6 |
| UCb·C5(e) | labels list row (DOM) | a label row whose session has `{state: 'drawing'}` | the same "Drawing…" pill | 08D §27.6 |
| UCb·C6(a) | `IllustratorToasts` (DOM, sonner mocked) | overview read 1: S1 `drawing`; read 2: S1 `needs_you`, SKU "Ch3-151226" | exactly one toast "Drawings ready for Ch3-151226" | 08D §27.6; QS.6 |
| UCb·C6(b) | same | first read already `done`; or `drawing` → `failed`; or `waiting` → row gone | no toast; no toast; one toast | QS.6; D8 |
| UCb·C7 | window bridge (`ucb_bridge.test.ts`, events mocked as `mt1_bridge` does) | one `illustrations_changed {session_id: 5}` | the overview (`qk.researchOverview(null)`) is read again once (one read in flight, one after), and `qk.drawings(5)` as today | 08D §27.5 "updated by change messages"; QS.5 |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/workspace src/features/sessions
src/features/settings src/features/shell src/features/labels src/lib/query` · `npm run typecheck`.

## Files expected to change
As U1 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- The pill's tone per state (existing `data-research-state` styles; no new colour).
- Whether the refusal words sit in the card's state line or replace its reason line for their 4 s.
- How the "Waiting…" shown result is keyed (per card view id inside the session's drawings lane).

## Manual try-out (owner; this Mac, dev data; an OpenAI key for step 4)
1. Settings › Illustrator: the new switch **Use the local drawing when the AI drawing cannot be made** is off.
2. Open a session with drawings while research runs in another session; press **Redraw**: the card says **Waiting…**
   at once, then **Waiting · 1 before it**, then **Drawing…** when its turn comes.
3. Press **Redraw** again while it draws: the card says **Already drawing**.
4. Go back to the sessions list: the session's row has a pill **Drawing…** beside the AI pill; when it finishes, a
   notice **Drawings ready for <SKU>** appears once, and a session that needs points shows **Drawings need you · 1**.

## Closing gate
Full gate (master plan §3), once.

## Guide files
`docs/guide/01_product.md` (the illustrator pill and notice), `04_change_impact.md` (append: card words come from
`drawingWords.ts`; the overview is re-read on `illustrations_changed`).

## Review log

### 2026-12-16 · implement r1 (Claude Opus 5.5, pipeline-implementer)
- **Built (U1):** Settings › Illustrator switch "Use the local drawing when the AI drawing cannot be made" (off when
  missing; saves `{local_fallback}`); `drawingWords.ts` (card words registry + `useDrawingNotes`, the drawings lane
  `drawings:<session>` published with `publishShown`); cards and the large view say "Waiting · n before it" / "Waiting ·
  next" for `queued` (actions [Cancel], no dots, faded drawing) and "Drawing…" with dots only while running; Draw,
  Redraw, Use other, Send back and Tap the piece show "Waiting…" at once and answer `illustration_busy` with "Already
  drawing" / "Already waiting" (card and large view; Send back's popover and the tap's alert too) until the next answer
  of `qk.drawings(s)` or 4 s; `IllustratorPill` in the sessions row, labels row and session header;
  `IllustratorToasts` in `App.tsx`; the bridge offers the overview read on `illustrations_changed`.
- **Assumptions:** see the handoff (pill tones reuse the research pill's states; the note replaces the card's words
  line; notes keyed by view id in the session's lane; queuing actions no longer disable the strip's buttons).
- **Deviations:** none (no backend change).
- **Re-derived (§8):** `id3_strip.test.tsx` `id3_c17b_first_drawing_is_cancelled_by_its_source_photo` — its queued
  first drawing is mocked `state: 'queued'` (was `'drawing'`); every other `'drawing'` mock means running and stays.

### 2026-12-16 · review r1 (opus, pipeline-reviewer) — APPROVED_WITH_NOTES
- **Perimeter:** `git show --stat d45d9669` = the 20 paths the handoff declares (13 production/test files, 2 guide
  files, the plan file); nothing extra, nothing missing.
- **Checks (reviewer run, checkpoint tree):** `npx vitest run src/features/workspace src/features/sessions
  src/features/settings src/features/shell src/features/labels src/lib/query` 161 files / 1025 passed (includes
  `cr30_read_guard`); `npm run typecheck` clean. Implementer's full-suite stamp stands for clippy, fmt, `npm test` and
  the other crates. `cr18_smooth_updates::cr18_c7c` re-run alone: still red (9.6 s vs < 6 s); UCb changes nothing it
  runs (no Rust, no `tools/release/`), UCa's review passed the same script — environmental, backlog note, not B4.
- **Rows verified by reading code and test:** C1 (switch off when missing, saves `{local_fallback: true}` once, shows
  the answer's value — the test makes the engine answer `true` to an "off" tap — and a refusal in the row); C2 (`queued`
  → `queuedWords`, no dots, [Cancel]; `drawing` → dots; the large view reads the same `cardWords`); C3 (busy refusals
  through `useDrawingNotes.queue` → "Already …", pill/state untouched, Redraw enabled; Send back's popover via
  `busyWords`; cleared on the next `qk.drawings(s)` success or `REFUSAL_MS`, both tested at the boundary); C4
  ("Waiting…" on card and large view while the command is pending, Redraw called once; replaced by the list's
  `queued`; a busy rejection restores the stored state and its actions); C5 (pill words, dot, order beside research
  and writer in the sessions row, labels row and header; word table as the plan's core mechanism); C6 (one toast on
  drawing → needs_you across two reads; none on first read or → failed; one when the row goes); C7 (bridge offers
  `qk.researchOverview(null)` on `illustrations_changed`, one in flight + one after, drawings read as before).
- **Assumptions:** none contradicts 08D §27; reported to the owner in the narrative.
- **H1–H8:** window-only change; no external write, no RAW, no pixels, no automation, no core change.
- **Notes** (`backlog_uc_illustrator/UCb_illustrator_status_screens.md`): the installer timing test; "Drawings ready"
  after a cancel; an empty overview answer counting as "not listed".
