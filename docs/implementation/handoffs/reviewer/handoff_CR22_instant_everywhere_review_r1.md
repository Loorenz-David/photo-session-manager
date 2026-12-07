---
plan: CR22_instant_everywhere
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-06
actor: opus
---
# CR22 — Instant everywhere in the first wave — review r1

Verdict **APPROVED_WITH_NOTES**. All six units hold against the plan, book 11 "Instant actions, one standard" and
`master_plan_corrections.md` §5 IA. Every one of the 39 rows has a test at its boundary that fails on a wrong outcome.
H1–H8 hold. There are no blocking findings, and five notes went to the backlog. Tracker → `APPROVED`; narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct

**Gate and perimeter.**
- The tracker read `IMPLEMENTED`.
- The checkpoints `203bb732`, `1e0bf413`, `d6924f4d`, `15a63d98`, `6e901ae5`, `1f259a74` and `27d4642c` are all in `git log`, and the tree was clean.
- `git diff --stat 203bb732^ 27d4642c` lists 72 paths. That equals the handoff's declared list:
  - the plan's Files;
  - the disclosed construction edits: `SessionsPage.tsx`, `SessionsPanel.tsx`, `src/test/setup.ts`, `lane.ts` `forgetLanes`, services/bindings;
  - the listed earlier tests (Deviations 2–3).
- After `27d4642c` only runner files changed.
- `git diff --name-only 203bb732^ 27d4642c -- apps/desktop/src/phone/__tests__ crates/testkit/tests/suite/prediction_cases.json` is empty.

**Checks (the plan's Review mode, once each).**

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr22_instant_commands:: cr21_mac_prediction_cases:: cr13_prediction_cases::` | 10/10 ✓ |
| `cd apps/desktop && npx vitest run src/lib/instant src/features/workspace src/features/compose src/features/sessions src/features/settings src/features/form src/phone` | run 1: 1 failed, `p33_split_grid` C4(d), a `waitFor` timeout at :127 (the known load flake; failing id captured, the file alone 7/7). Run 2: 170 files / 1225 ✓ |
| `npm run typecheck` | ✓. Re-taken because the implementer's typecheck predated the closing edits to `p31_gestures` / `p32_controls` in `27d4642c`. |

The implementer's full-suite (`cargo test --workspace --no-fail-fast`, 3,277), clippy and fmt stamps stand. They were
taken after the last Rust change.

**Production code, per unit (read):**

- **U1.**
  - The nine session commands go through `instant::act` with the source session's subject and `rev` read after the action: `photos_reorder`, `photos_move`, `photos_copy`, `template_drop`, `composition_set`, `composition_reset`, `composition_apply`, `exposure_composition_set` and `_reset`.
  - The editor commands go through `instant::editor`, with `template:<id>` found by store lookup.
  - The AI decisions (`attribute_ai_*`, `attribute_conflict_resolve`) go through `instant::decision` with `form:<item>`.
  - The Tauri commands stay thin (H8).
  - The parity file has 18 cases, and the recorder equals the committed file.
- **U2.**
  - `predictWorkspace`'s reorder, move (remove + `settleCurrent`), copy (no change), template drop (fill, swap, or retake with the occupant denied) and framings (values, `revision + 1`, `frame_unknown`, no-op on equal values) follow the services, as the parity cases record.
  - Framings settle by answer: `storeComposition` patches only a newer-or-equal revision. Reorder, move, copy and drop settle by revision. The settle effect now also runs on `pending` changes, so answers without a revision leave.
  - IA12 withdraws only the *unsent* framing of the same photo (or exposure).
  - Refusals restore the stored state. They show `refusalText`, or `Not saved:` / `Not applied:` / `Not reset:` for framings.
  - `stacked` now covers placing actions only.
- **U3.**
  - `changes.ts` keeps a cache of eight sessions (session view and template view, each with its `rev`), plus the list rows.
  - Each `RevisionedRead`'s first read answers the remembered view. `revisionOf(session)` then wants a read only when the known revision is higher.
  - `Header` shows the remembered list row until `sessionRow` answers.
  - `NewSessionDialog` runs `refreshItem` alongside `createSession` and awaits it only when the type has rule keys (SH1, card 1 as the owner decided). `adoptItem`, the shop pick (IA10), is still awaited.
- **U4.**
  - There is one `Lane` per template, and each predicted write carries its `predict`.
  - An answer becomes the stored template or rules, with the later pending writes folded over it.
  - A refusal shows the alert, drops only that write and re-reads the part it touched.
  - IA12 works by write key (`presets:<id>`, `label:<id>`, the orders, `shot:<rule>:<container>`).
  - `SetBar` writes through `change`; its `onSets` prop is gone.
- **U5.**
  - `FormDialog`'s `actionQueue` is gone.
  - Decisions and the dialog's other writes go on the module-held lane `form:<item>`, which outlives the dialog (IR4).
  - Answer rows overlay the form, and no form read follows a decision (IA5 (a) by answer).
  - A refusal shows IR3's toast and reads the form once.
  - `predictForm` and `acceptAllKeys` are unchanged (IR1).
- **U6.**
  - The phone takes `requestIds`, `nextToSend`, `settled` and `ANSWERED_WITHOUT_REV` from `lib/instant`.
  - `ANSWERED_WITHOUT_REV` going from −1 to 0 is equivalent. Revisions are positive, and `settled(pending, rev ?? Infinity)` keeps the old rule that a view without a revision settles every answered action.
  - Resend, the bound, `boot` and the capture lane are untouched.
- **Guide.** 02, 03, 04 and 05 match the code. 03's list of lane actions equals the code, and 05's recipe follows IA. Nothing of IA10 is predicted.

**Tests (row → its test, judged by reading).** Each row's test observes the row's outcome at its boundary and fails on
a wrong outcome:
- C1(a)–(f): one effect, `repeat`, equal answers, and the source `rev` for C1(b).
- C3(a)/(b): the exact log line, with integer `ms`.
- C4–C9: what is shown at once, the exact call with a `<page>-<n>` id, the stored state after a refusal, and the toast text. C8(b) would fail on the tile if the second save were sent instead of the third.
- C10(a)/(b)/(d): the count of reads per session. C10(c): the header text from the row while `sessionRow` never answers.
- C11(a)–(c): `onOpened` versus the properties step around a deferred `refreshItem`.
- C12–C13: the card state at the tap, calls one at a time, the alert, and latest-wins `[10, 30]`.
- C14–C15: the answer row shown without `getForm`, the order of calls, IR3's text, and both decisions sent after Next.
- C16: the phone suite with no test file changed, and `cr13_prediction_cases` with its file unchanged.

C10(d) switches through app navigation. That is the right boundary: the side panel's rows are drop targets only
(`SessionsPanel.tsx`, `useDroppable`, no open control).

**Assumptions 1–18.** None contradicts book 11 decisions 1–6 or §5 IA, so nothing is B1:
- Assumption 5 (Template Back / Shift back and the stand-in reset stay off the lane): these are not in decision 3's list.
- Assumption 11 (the next photo after a move follows the pre-existing `defaultActive` rule): the plan row is ambiguous, and the book attaches "the next photo opening at once" to Main / Condition / Delete.
- Assumption 18 (the phone does not adopt the `Lane` class): behaviour is unchanged per C16; see N4.

The narrative reports every assumption in plain words.

**Hard constraints H1–H8.** None is touched adversely:
- No external write (H1).
- RAW files are moved only by the unchanged A21 path (H2).
- No pixel work (H3).
- Request ids strengthen idempotency (H4).
- No UI automation (H5).
- No commerce dependency added (H6).
- The subjects are generic, with no platform concept in core (H7).
- The commands are thin and the logic sits in `psm_integrations::instant` and the services (H8).
- No secret and no live service in the suite.

## Findings
None blocking (B1–B4).

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR22_instant_everywhere.md`, where the plan's "Reviewer notes" line puts
them; the corrections track keeps its notes there rather than in `backlog.md`.

| Note | Route | Destination |
|---|---|---|
| N1: a session reopened while its previous lane still sends does not fold those actions. There is a new `Lane` per mount, and the cache shows the stored view, so there is a brief stale picture and, for that window, two lanes of one subject. This is pre-existing since CR21; the cache makes it easier to reach. Fix: adopt `laneOf('session:<id>')` on mount. | production | next corrections phase on the session lane |
| N2: an answered decision can be hidden by a form read started before it was stored (a refusal or a `write` reload racing the next decision). It self-corrects at the next read. | production | the review page's next phase |
| N3: the P33 C4(d) `waitFor` flake recurred under the parallel Review-mode run (1 of 2). | verification | any phase touching workspace tests |
| N4: the phone's resend, bound and `boot` stay in `PhoneApp`. Only ids, the pick and settle are shared. PL v12's "the send loop lives in `lib/instant/`" is met in behaviour but only partly in structure. | plan | orchestrator / book PL |
| N5: `instant::template_of(Container)` scans every template on each Original write. | production | when IA9 shows the editor slow |
| CR21 N1 (carried, still open): the Mac's undo record does not notice a history step made elsewhere. | production | next corrections phase on the session lane |
| CR21 N2: resolved by CR22. Reorder, move, copy and drop now answer their real `rev`. | — | closed |

## Lessons for the plans
- **C5(a) "the next photo is active"** names no rule. The book's "next photo opens at once" belongs to Main / Condition / Delete. A row that wants something other than the existing `defaultActive` after a move should name the photo.
- **C10(d) "from the side panel"** assumed an open control the panel does not have. Name the switching gesture that exists (app navigation, or a row control to be built).
- **Plan Files named deleted paths.** `useTemplateView.ts` was removed by CR21, and there are no `quick*.rs` commands. Plans written right after a sibling milestone should re-check their paths against that milestone's checkpoint.
- **Review mode vs. the prompt on the backlog file.** The prompt said `backlog.md`; the plan said `backlog_corrections/<phase>.md`. The plan's line was followed, as on CR21.

## Write perimeter of this session
- `docs/implementation/plans/CR22_instant_everywhere.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_corrections/CR22_instant_everywhere.md` (new).
- `docs/implementation/narratives/CR22_instant_everywhere.md` (new).
- This handoff (new).

No production or test file was edited. No probe touched a file, and there is no archgraph delta. Nothing was committed.
