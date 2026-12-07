---
phase: CR22_instant_everywhere
title: The rest of the photographer's first-wave actions on the instant standard — reorder, move, copy, template drop, Split / Normal and framing saves and applying a framing on the Mac; opening and switching sessions and starting a new session; the template editor's saves (Original and sets); the AI review page moved onto the standard (its own queue retired); the phone moved onto the shared lane with no change in what it does — and a guide section so later actions follow the standard by default
difficulty: high
projection: no
depends_on: [CR21_instant_standard]
blocked_on: none
---
# CR22 — Instant everywhere in the first wave (changelog D31; book 11 "Instant actions, one standard" decision 3)

**Tracker:** APPROVED (2026-12-06, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the 72 declared paths (`203bb732^..27d4642c`); Review-mode Rust 10/10 and vitest 170 files / 1225 ✓ (one known P33 C4(d) flake on the first run, green alone and on the second run), typecheck ✓ on the final tree; all 39 rows have a boundary test that fails on a wrong outcome; no assumption contradicts book 11 / IA; H1–H8 hold; 5 new backlog notes (`backlog_corrections/CR22_instant_everywhere.md`); handoff `handoff_CR22_instant_everywhere_review_r1.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **the remaining commands take ids and answer revisions** (§5 **IA3, IA4, IA9**): reorder, move, copy, template drop,
the composition saves (photo and quick picture), apply framing, the template editor's predicted saves and the AI
review decisions take a request id; the session ones answer `rev`; each logs `action.done`; six more parity cases.
(U2) **the open session's other actions** (decision 3; §5 **IA1, IA2, IA5, IA6, IA12**): reorder, move to another
session, copy, a template drop, Split / Normal and every framing save, and applying a framing show at the tap on the
session lane; a refusal puts them back with the reason.
(U3) **opening, switching and starting sessions** (decision 3; §5 **IA8** view cache): a session opens or switches with
what the window already knows, at once, and reads only if its revision moved; starting a new session waits only for
local steps (and for the shop only where the book says so, card 1).
(U4) **the template editor** (decision 3; §5 **IA1, IA5 (a) by answer, IA12**): split, shape, zoom, crop, names,
descriptions, the orders, a set's shot changes and its order show at the tap on the template's lane.
(U5) **the AI review page on the standard** (decision 3; §5 **IA**, IR v12): its decisions go on the item's lane and settle
by their answers; the page-local queue and its "read when the queue is empty" are retired.
(U6) **the phone on the shared lane** (decision 3; §5 **IA**, PL v12): `PhoneApp`'s queue and `state.ts`'s pending list
run on `lib/instant/`, with the phone's transport rules unchanged; the guide's "How to make an action instant".
**Not here / never instant** (IA10, decision 6): publish, export, research runs and their progress, the camera's capture,
Capture One's own work (session switch, tags, renders), the shop's reads and writes, deleting a session, Settings saves
other than the template editor.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 6 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR22·C<n>(<row>)`. Tests are named after their row (`cr22_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book 11 "Instant actions, one standard" and changelog D31 first, then `master_plan_corrections.md`
  §5 **IA** (with IA12), the v12 notes on **PL**, **IR**, **SH1**, §4.21, §6 (v12), §8 (v12); then the smallest option.
  Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR22_instant_everywhere.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, Capture One, the phone hardware, Shopify, OpenAI, the network.
- **Card 1** (handoff r12): until the owner answers, U3's C11(c) is built as the book reads today (SH1: a picked shop
  product's values are read before the properties step shows). If the owner picks the other branch, the orchestrator
  amends that one row before the prompt is compiled.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Ids, revisions and `action.done` for the remaining commands; six parity cases (IA3, IA4, IA9) | 3 | 9 | yes (Rust integrations, desktop commands; suite) |
| U2 | Reorder, move, copy, template drop, framing saves and apply on the session lane (IA1, IA2, IA5, IA6, IA12) | 6 | 11 | yes (workspace, compose; vitest) |
| U3 | Opening and switching sessions; starting a new session (IA8 view cache; SH1) | 2 | 7 | yes (workspace, sessions, App; vitest) |
| U4 | The template editor on the template's lane (IA1, IA5, IA12) | 2 | 6 | yes (Settings editor; vitest) |
| U5 | The AI review page on the item's lane (IA, IR v12) | 2 | 4 | yes (form; vitest) |
| U6 | The phone on the shared lane; the guide's recipe (IA, PL v12) | 1 | 2 | yes (phone; guide) |
| **Total** | | **16** | **39** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v12 delta), **§4.21, §5 IA** and the v12 notes on PL, IR, SH, §6 (v12), §8 (v12).
- `plans/CR21_instant_standard.md` (what is already on the standard; its Review log).
- Book `11_architecture_and_packaging.md` "Instant actions, one standard"; `06` (move/copy, reorder, undo); `10D`
  (Compose); `10G` §11–§15 (the editor); `08A` §7 (a) (the review page); `09` amendment (the shop's values at pick).
- Guide: `02_architecture.md` §Workspace, §Events, §Shooting templates, §The phone server; `04_change_impact.md`.

## What planning found (verified in code)
- **Reorder** is optimistic for the drag but not undone on a refusal (`useWorkspaceState.ts:220–231`, `run`'s `catch`
  only toasts, then a full reload); **move** (`:233–241`) and **copy** (`:243`) await the command; **template drop / Back /
  Shift back** (`:246–275`) await. `refusalText` (`:29–35`) names `target_published` and `target_has_raw`.
- **Framing saves**: `features/compose/useCompositionSaves.ts` already keeps one save in flight per photo and the newest
  waiting (latest wins), and patches the workspace row at the answer (`onStored`); the strip and stage show the stored row
  until then. Quick-picture saves go to `setExposureComposition` (QF8). **Apply framing** = `applyComposition(items)`
  (`services/compositions.ts:37–38`, `composition_apply`).
- **Opening a session**: navigation is immediate; `App.tsx:111–125` activates without awaiting it, but the workspace
  starts empty and waits for `getSessionView` and `getTemplateView` (and the header for its row) on every open, even
  for a session just left at the same revision.
- **Starting a session**: `NewSessionDialog.tsx:174–209`: `openAction` awaits `adoptItem` (a shop product, network) or
  `refreshItem` (a linked item: SH1's shop read, network; best effort), then `createSession`, then `proceed` awaits
  `templateRuleKeys` and `getForm` (local) before opening or showing the properties step. SH1 (09 amendment): a picked
  product brings its shop values **before the session-creation step shows**.
- **The template editor** (`features/settings/TemplatesSection.tsx`): `change` (`:286–288`) and `ruleChange`
  (`:289–303`) await each write and replace the template / rules with the answer; only the Original's order is shown at
  once (`:336–339`); a failure shows `role="alert"` and re-reads the rules. The zoom slider keeps a draft (`useZoomDraft`).
- **The AI review page**: `features/form/useReviewDecisions.ts` (IR): its own queue (`FormDialog`'s), `predictForm`,
  "read the form once the queue is empty"; each decision's command answers the stored `AttributeValue`
  (`services/attributes.ts:65–67`).
- **The phone**: after CR21 its rules and pending fold come from `lib/instant/`; its send loop (`PhoneApp.tsx` `send`
  ~:180–252: one at a time, resend 1 s on a network failure, 8 s bound, `boot`, the capture lane) is still its own.
- **Fixtures by type.** As CR21 (workspace mocks, deferred and never-resolving commands); Settings: `cr10_set_bar.test.tsx`'s
  mocks; form: `cr17_review_page.test.tsx`'s (IR); phone: `helpers.ts` (`FakeMac`, `FakeSocket`).

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr22_instant_commands.rs` (U1, + `mod`); the parity recorder of CR21
  (`cr21_mac_prediction_cases.rs`) gains six cases; vitest `features/workspace/__tests__/cr22_session_actions.test.tsx`
  (U2), `features/sessions/__tests__/cr22_open_and_start.test.tsx` (U3), `features/settings/__tests__/
  cr22_editor_instant.test.tsx` (U4), `features/form/__tests__/cr22_review_lane.test.tsx` (U5).
- **Core mechanisms (unit tests allowed):** `predictWorkspace` (the parity file, C2).
- **Parity cases appended** (18 in all after this milestone), by type: **reorder 2** — `reorder_main`,
  `reorder_condition`; **move 1** — `move_to_session` (to an unpublished session); **template drop 1** —
  `template_drop_swap` (an extra onto a filled shot); **composition 2** — `composition_split_to_normal`,
  `composition_reset`.

## Unit 1 — Ids, revisions and the log for the remaining commands (IA3, IA4, IA9)

**Unit id:** `CR22·U1` · **Rows:** CR22·C1–C3 · **Changes app files:** yes

### Goal
Through `psm_integrations::instant`: `photos_reorder`, `photos_move`, `photos_copy`, `template_drop`, `composition_set`,
`composition_reset`, `composition_apply`, `exposure_composition_set`, `exposure_composition_reset` take `request_id` and
answer `rev` (the source session's); the template editor's predicted commands (§4.21 list) and the AI decision commands
take `request_id` (they answer their view or row, IA5 (a) by answer); all log `action.done`.

### Files
- **Edited:** `crates/integrations/src/instant.rs`; `apps/desktop/src-tauri/src/commands/{photos.rs, templates.rs,
  compositions.rs, attributes.rs, quick*.rs}` (as present), `bindings.ts`, the TS services' signatures;
  `cr21_mac_prediction_cases.rs` (six cases) and its JSON file. **New:** `cr22_instant_commands.rs` (+ `mod`).
- **Earlier tests expected to change in behaviour:** none.

### Criteria (3 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR22·C1(a) | `instant::reorder` | Condition photo 2 → position 1 with `m2-1`, twice | one reorder, one history step; the second answers the first's result with `repeat: true`, `rev` ≥ the first's | IA3, IA4 |
| CR22·C1(b) | `instant::move_photos` | two photos to session B with `m2-2`, twice | moved once (B holds each once); the answer's `rev` is the source session's | IA3, IA4 |
| CR22·C1(c) | `instant::composition_set` | values `v` at revision `r` with `m2-3`, twice | the composition's revision is `r + 1` after both; the second answers the first's | IA3 |
| CR22·C1(d) | `instant::copy_photos` | one photo to session B with `m2-4`, twice | one copy in B | IA3 |
| CR22·C1(e) | a template editor command through `instant` (`template_container_presets_set`) | split on with `m2-5`, twice | stored once; both answers carry the same template | IA3, IA5 (a) by answer |
| CR22·C1(f) | an AI decision through `instant` (`attribute_ai_accept`) | accept key `k` with `m2-6`, twice | one decision (one history step); both answers the same row | IA3 |
| CR22·C2(a) | the Mac's parity file | the recorder with the six new cases (18 in all) | equal to the committed file, else the test fails | IA6 |
| CR22·C3(a) | the log | C1(e)'s first call | `action.done kind=template_container_presets_set subject=template:<id> request=m2-5 ms=<integer> outcome=ok` | IA9 |
| CR22·C3(b) | the log | C1(f)'s first call | `action.done kind=attribute_ai_accept subject=form:<item id> request=m2-6 ms=<integer> outcome=ok` | IA9 |

### Delegated choices
- The exact command names follow the existing ones (§4.21 lists the predicted editor commands); a command not in that
  list goes on its lane without an id (done each time, shown at its answer).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr22_instant_commands:: cr21_mac_prediction_cases::`
- `cd apps/desktop && npm run build && cargo test -p psm-desktop export_bindings`

## Unit 2 — The open session's other actions (IA1, IA2, IA5, IA6, IA12)

**Unit id:** `CR22·U2` · **Rows:** CR22·C4–C9 · **Changes app files:** yes

### Goal
`reorder`, `move`, `copy`, `templateDrop`, the Compose saves (photo and quick picture), Split / Normal, Reset and Apply
framing go through the session lane with `predictWorkspace` (and the composition values for framing); a refusal puts
the shown state back with `refusalText`.

### Files
- **Edited:** `features/workspace/{useWorkspaceState.ts, instantWorkspace.ts, WorkspacePage.tsx}`,
  `features/compose/{useCompositionSaves.ts, ComposeMode.tsx (as needed), CompositionSection.tsx (apply)}`. **New:**
  `features/workspace/__tests__/cr22_session_actions.test.tsx`.
- **Earlier tests expected to change in behaviour:** compose-save tests that asserted the strip tile changes only at the
  answer (it now changes at the save); list them.

Guide: `02_architecture.md` §Workspace (which actions are on the session lane; IA12 for saves).

### Criteria (6 criteria, 11 rows)
Fixture: CR21's workspace fixture; the named command mocks never resolve unless the row says otherwise.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR22·C4(a) | reorder (drag in Condition) | drag Condition photo 2 over photo 1 | at once the strip shows it first; `photosReorder(id, 1, <page>-n)` called once | IA2, book 11 decision 3 ("move and reorder") |
| CR22·C4(b) | the same, refused | `photosReorder` rejects `{code: 'invalid_value', message: 'photo has no ordered group'}` | the stored order is back; `toast.error` "photo has no ordered group" | IA5 (b) |
| CR22·C5(a) | move to another session (drop on a session in the side panel) | the active photo | at once it leaves the strip and the next photo is active; `photosMove([id], B, <page>-n)` called | IA2 |
| CR22·C5(b) | the same, refused | rejects `{code: 'target_published'}` | the photo is back where it was; `toast.error` "Published sessions cannot receive photos." | IA5 (b), `refusalText` |
| CR22·C6(a) | copy, then a classify at once | copy the active photo to B (never resolving), then key C | the C shows at once; the classify is sent only after the copy's answer (same lane, in order) | IA1 |
| CR22·C7(a) | template drop | drag the extra onto Back (filled) | at once the two swap as `template_drop_swap`'s after shows; `templateDrop` called once | IA6 |
| CR22·C8(a) | Compose: Split / Normal | on Back's photo choose Normal | the strip tile and the stage show the normal framing at once; `setComposition` called once | IA2, book 11 decision 3 ("Split / Normal, framing saves") |
| CR22·C8(b) | two saves of one photo | two crop moves; the first save in flight (never resolving), the second waiting, then a third | only the third is sent after the first (the second is replaced while unsent); the tile shows the third's framing throughout | IA12 |
| CR22·C8(c) | a refused save | `setComposition` rejects `{code: 'composition_invalid', message: 'composition_invalid: off_shape'}` | the tile shows the stored framing again; `toast.error` with that message | IA5 (b) |
| CR22·C9(a) | Apply framing to three selected photos | apply | the three tiles show the framing at once; `applyComposition` called once with the three | IA2 ("applying a framing") |
| CR22·C9(b) | the same, refused | `applyComposition` rejects | the three show their stored framings; `toast.error` with the message | IA5 (b) |

### Delegated choices
- How the framing prediction writes the shown composition (the values, `revision + 1`, as the phone's `composition`
  branch does).
- A quick-picture save (QF8) goes on the same lane; its prediction is QF7's (the stand-in's values).

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/workspace src/features/compose src/lib/instant`

## Unit 3 — Opening, switching and starting sessions (IA8 view cache; SH1)

**Unit id:** `CR22·U3` · **Rows:** CR22·C10–C11 · **Changes app files:** yes

### Goal
The window keeps, for this run, the last read view (session view and template view, with their `rev`) of up to eight
sessions; opening or switching to one shows it at once and reads only if `changes.ts` holds a higher revision for it; a
session never opened shows its header from the list row at once. Starting a session awaits only local steps, and the
shop only where SH1 requires it.

### Files
- **Edited:** `features/workspace/{useWorkspaceState.ts, useTemplateView.ts}`, `lib/instant/changes.ts` (the view
  cache), `features/shell/Header.tsx` (the row from the list while its own read is on its way),
  `features/sessions/NewSessionDialog.tsx`. **New:** `features/sessions/__tests__/cr22_open_and_start.test.tsx`.
- **Earlier tests expected to change in behaviour:** NS / SH1 dialog tests that awaited `refreshItem` before opening a
  session whose type has no rule keys (now it opens first); list them.

### Criteria (2 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR22·C10(a) | opening a session left at the same revision | open A (read at `rev 30`), go to the list, open A again, no signal for A meanwhile | A's photos show at the tap; `getSessionView(A)` and `getTemplateView(A)` not called the second time | IA8, book 11 decision 3 ("opening and switching sessions") |
| CR22·C10(b) | its revision moved | as (a) with a signal `rev 31` for A while on the list | A's last view shows at the tap; one `getSessionView(A)` (and one template read) follows and replaces it | IA8 |
| CR22·C10(c) | a session never opened | open B from the list (never-resolving `getSessionView`) | the header shows B's SKU and title from the list row at once | IA8 |
| CR22·C10(d) | switching from the side panel | from A to C (C read earlier at its revision) | C's photos show at the tap; no read | IA8 |
| CR22·C11(a) | starting a session for a local item (no shop link) | pick it; its type has no rule keys | the session opens as soon as `createSession` answers; `refreshItem` and `adoptItem` not called | book 11 decision 3 ("starting a new session") |
| CR22·C11(b) | a linked item, type without rule keys | pick it; `refreshItem` never resolves | the session opens after `createSession`; `refreshItem` was called (its values land in the background, SH2) | SH1 v12, book 11 decision 3 |
| CR22·C11(c) | a linked item, type with rule keys (card 1: the book as written) | pick it; `refreshItem` deferred | the properties step shows only after `refreshItem` resolves | SH1 (09 amendment), card 1 |

### Delegated choices
- The cache's size (eight) and keying; it is memory only and cleared when the app reloads.

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/sessions src/features/workspace src/features/shell`

## Unit 4 — The template editor on the template's lane (IA1, IA5 (a) by answer, IA12)

**Unit id:** `CR22·U4` · **Rows:** CR22·C12–C13 · **Changes app files:** yes

### Goal
`change` and `ruleChange` become the lane `template:<id>`: a predicted write (presets, labels, the Original's and a set's
orders, a set's shot change, a set's type label and photo reset) shows at the tap; writes go one at a time; each answer's
template / rules become the stored view, with later pending writes still applied; a refusal shows the alert, drops that
write (and what depended on it) and re-reads, as today.

### Files
- **Edited:** `features/settings/TemplatesSection.tsx`, `features/settings/SetBar.tsx` (its writes through the same lane).
  **New:** `features/settings/__tests__/cr22_editor_instant.test.tsx`.

### Criteria (2 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR22·C12(a) | the Original's card (never-resolving `setPresets`) | toggle Split on Front | the card shows split at once | IA2, book 11 decision 3 ("the template editor's saves") |
| CR22·C12(b) | a set's type card (never-resolving `templateRuleShotSet`) | × "Leave out Back in this set" | Back shows "Left out" and "Bring back" at once | IA2 |
| CR22·C12(c) | a set's order (never-resolving `templateRuleShotsOrderSet`) | drag Side's card before Front in the set | the cards show the new order at once (the owner's try-out) | IA2 |
| CR22·C13(a) | two writes in a row (deferred mocks) | zoom save on Front, then a name on Back | both shown at once; the mocks receive one call at a time, in that order | IA1 |
| CR22·C13(b) | a refusal | the second rejects `{message: 'name is too long'}` | Back's name is back; the alert "name is too long"; the first stays applied | IA5 (b) |
| CR22·C13(c) | latest wins on one card | three zoom saves on Front while the first is in flight | the first and the third are sent (the second replaced while unsent); the card shows the third | IA12 |

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/settings`

## Unit 5 — The AI review page on the item's lane (IA, IR v12)

**Unit id:** `CR22·U5` · **Rows:** CR22·C14–C15 · **Changes app files:** yes

### Goal
`useReviewDecisions` keeps `predictForm` and `acceptAllKeys` (IR1) and runs its decisions on the lane `form:<item>`:
each answer's row becomes the stored field (no form read for a decision); a refusal drops that decision only, with the
IR3 toast; Next to review and closing never wait (IR4). `FormDialog`'s page-local queue is retired.

### Files
- **Edited:** `features/form/{useReviewDecisions.ts, FormDialog.tsx}`. **New:** `features/form/__tests__/
  cr22_review_lane.test.tsx`.
- **Earlier tests expected to change in behaviour:** CR17's IR2 rows that counted the form read once the queue is empty
  (now no read for a decision); list them.

### Criteria (2 criteria, 4 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR22·C14(a) | a decision (deferred `acceptSuggestion`) | Looks right on key `k` | shown accepted at once; when it resolves with the stored row, the field shows that row and `getForm` is not called | IA5 (a) by answer, IR v12 |
| CR22·C14(b) | two decisions | Accept all, then Keep previous on one of them | both shown at once; calls one at a time in that order | IA1 |
| CR22·C15(a) | a refusal | the first of two decisions rejects `{message: 'stale'}` | that field is back as stored; toast "<failure>: stale" (IR3's text); the second still sent and applied | IA5 (b), IR3 |
| CR22·C15(b) | moving on | Next to review while two decisions are unanswered | the next item opens at once; both decisions are still sent | IR4 |

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/form`

## Unit 6 — The phone on the shared lane; the guide's recipe (IA, PL v12)

**Unit id:** `CR22·U6` · **Rows:** CR22·C16 · **Changes app files:** yes

### Goal
`PhoneApp`'s send loop and `state.ts`'s pending list run on `lib/instant/{pending, lane}.ts` with a phone transport that
keeps PL4–PL5 exactly (HTTP with `X-PSM-Request`, the capture lane, resend after 1 s, the 8 s bound, `boot`); nothing the
phone shows or sends changes. The guide gains "How to make an action instant".

### Files
- **Edited:** `phone/{PhoneApp.tsx, state.ts}`, `lib/instant/lane.ts` (the transport hooks the phone needs);
  `docs/guide/05_working.md` (the recipe). **No file under `apps/desktop/src/phone/__tests__/` changes.**

### Criteria (1 criterion, 2 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR22·C16(a) | the phone's own tests | `npx vitest run src/phone` on the changed phone | every test passes, and `git diff` shows no file under `src/phone/__tests__/` changed (the wire, the order, the resend, the bounds and the notices are what they were) | IA (one lane), PL v12, book 11 decision 3 ("the phone move[s] onto the same standard") |
| CR22·C16(b) | the phone's parity | `cargo test -p psm-testkit --test suite -- cr13_prediction_cases::` | passes with `prediction_cases.json` unchanged | IA6, PL3 |

### Ordered tasks
1. The phone transport for `lane.ts` (PL4–PL5 (c)–(e): resend, bound, boot; the capture lane separate).
2. `state.ts` keeps `mac`/`pending`/`view` but computes them with `lib/instant/pending.ts`.
3. **The guide's recipe** `05_working.md` "How to make an action instant": (1) the Rust command goes through
   `instant::act` (request id, `rev` or its view, `action.done`); (2) add a parity case if it changes the session's
   arrangement; (3) a prediction in `predictWorkspace` (or the subject's own) using `lib/instant/arrangement.ts`;
   (4) the UI calls the subject's lane, never awaits it; (5) a refusal text in `refusalText`; (6) a vitest with a
   never-resolving command. And what is never instant (IA10).

### Unit test commands
- `cd apps/desktop && npx vitest run src/phone src/lib/instant`
- `cargo test -p psm-testkit --test suite -- cr13_prediction_cases::`

## Guide files (flow §7A)
- `02_architecture.md`: §Workspace (every action on the session lane; the view cache), §Shooting templates (the editor's
  lane), §Research / form (the review page on the item's lane), §The phone server (the phone's lane is the shared one).
- `03_rules_and_principles.md`: the instant principle's list of first-wave actions is complete; "later actions use it by
  default".
- `04_change_impact.md`: `lib/instant/lane.ts` ↔ the Mac and the phone; the view cache ↔ `changes.ts`; the editor's and
  the review page's lanes.
- `05_working.md`: "How to make an action instant" (U6).

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test`
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cargo test -p psm-testkit --test suite -- cr22_instant_commands:: cr21_mac_prediction_cases:: cr13_prediction_cases::`
- `cd apps/desktop && npx vitest run src/lib/instant src/features/workspace src/features/compose src/features/sessions src/features/settings src/features/form src/phone`

Only B1–B4 block. Also check, by reading: no file under `src/phone/__tests__/` changed; `FormDialog`'s own queue is gone;
every action the book's decision 3 lists goes through a lane (the guide's list matches the code); nothing of IA10 is
predicted.

Notes go to `docs/implementation/backlog_corrections/CR22_instant_everywhere.md`.

## Manual try-out (the narrative is built from this; D31)
On the work Mac and the phone.
1. **Move fast.** In an open session drag photos to reorder them, drop one on another session, change one to Normal and
   back to Split in Compose: each shows at once.
2. **Open another session from the list**, go back, open it again: the second time it is there at once.
3. **Start a new session** for a saved item: it opens as soon as it is made.
4. **A template card in a set.** Settings → Shooting templates → a set: drag a card, leave one out, change a zoom: each
   shows at once.
5. **The review page.** Accept and keep suggestions quickly, then Next to review: nothing waits.
6. **The phone** works as before (shoot, classify, move, reframe).

## Review log

### 2026-12-06 — implement r1 (Claude Opus 5.5; tracker actor `codex` as the prompt asks)
**Built.** U1 (IA3, IA4, IA9): `photos_reorder`, `photos_move`, `photos_copy`, `template_drop`, `composition_set`,
`composition_reset`, `composition_apply`, `exposure_composition_set` / `_reset` go through `instant::act` (request id,
the source session's `rev`, `action.done`); the template editor's predicted commands answer their template / rules and
the AI decisions their row (IA5 (a) by answer), each under its subject (`template:<id>`, `form:<item>`); six Mac parity
cases (18 in all). U2 (IA1, IA2, IA5, IA12): reorder, move, copy, template drop, the Compose saves (photo and quick
picture), Split / Normal, Reset and Apply framing on the session lane with `predictWorkspace` and the composition values;
IA12 = withdraw the unsent save of the same photo, then add. U3 (IA8, SH1): the window's view cache (`changes.ts`, eight
sessions, session + template view with `rev`, list rows for the header); opening/switching shows the remembered view and
reads only if a higher revision is known; New session awaits `refreshItem` only when the type has rule keys (card 1 as
the owner decided, r12). U4: the editor's `change` / `ruleChange` on the lane `template:<id>` with predictions; a refusal
drops that write, alerts and re-reads the part. U5: `useReviewDecisions` on the lane `form:<item>` (module-held, outlives
the dialog); each answer row overlays the form; `FormDialog`'s queue retired. U6: the phone keeps its reducer as its one
pending list and uses the shared `requestIds`, `nextToSend`, `settled`, `ANSWERED_WITHOUT_REV`; no file under
`src/phone/__tests__/` changed; `prediction_cases.json` unchanged; guide 05 "How to make an action instant".

**Assumptions** (full list in the handoff): framings settle by answer, reorder / move / copy / drop by revision; the
stand-in reset and Template Back / Shift back stay off the lane; a move's next active photo follows the existing
`defaultActive` rule; the view cache seeds through each `RevisionedRead`'s first read; C10(d) switches by app navigation
(the side panel's rows have no open control); a template refusal drops only that write; the review page overlays answer
rows until the next form read (Clear / Accept all use the predicted field); U6 does not adopt the `Lane` class on the
phone (two copies of the truth otherwise).

**Deviations.** Construction edits outside the Files lists: `SessionsPage.tsx`, `SessionsPanel.tsx` (hand their rows to
the cache), `src/test/setup.ts` (clears the view cache and the lanes between tests), `lane.ts` in U5 (`forgetLanes`), the
request-id / `rev` assertions of about 40 earlier tests, p28 / p40 desktop tests (new answer shapes), p31 C6(b) / p32
C3(c) (a reopening in the same test forgets the view cache). **Behaviour changes in earlier tests:** p31 C7(a) and p26
C2(a) (one lane: the second save / reorder goes after the first's answer), cr17_c9a (no form read after decisions),
cr17_c10a (the first decision answered before reopening), r6_research_panel a18_c5a, a11 conflict and a18 rows (render
between actions).

**Stamp.** Closing gate once: build ✓ · `cargo test --workspace` failed in `psm-desktop` (p28 c7b, p40 c2c: the new
answer shapes) → fixed, re-run with `--no-fail-fast` ✓ (3,277) · clippy ✓ · fmt ✗ (the fix's formatting) → `cargo fmt
--all`, ✓ · sidecar 5/5 ✓ · typecheck ✓ · `npm test` 2 failed (p31 C6(b), p32 C3(c): the view cache across a reopening
in one test) → fixed, the two files re-run 25/25 ✓ (whole run 222 files / 1612 tests, 1610 passed before the fix).

### 2026-12-06 — review r1 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `203bb732` … `1f259a74` + closing `27d4642c` in `git log`; tree clean.
**Perimeter.** `git diff --stat 203bb732^ 27d4642c` = 72 paths = the handoff's list (plan Files + the disclosed
construction edits: `SessionsPage`, `SessionsPanel`, `test/setup.ts`, `lane.ts` `forgetLanes`, services/bindings, the
listed earlier tests); nothing after `27d4642c` but runner files. No file under `src/phone/__tests__/`;
`prediction_cases.json` unchanged. **Checks (once each, Review mode).** `cargo test -p psm-testkit --test suite --
cr22_instant_commands:: cr21_mac_prediction_cases:: cr13_prediction_cases::` 10/10 ✓; `npx vitest run src/lib/instant
src/features/{workspace,compose,sessions,settings,form} src/phone` first run 1 failed (`p33_split_grid` C4(d) `waitFor`
timeout, the known load flake; failing id captured, the file alone 7/7), second run 170 files / 1225 ✓; `npm run
typecheck` ✓ (the implementer's typecheck predated the closing p31/p32 test edits). The implementer's full-suite,
clippy and fmt stamps stand (taken after the last Rust change). **Verified correct (by reading).** U1: the nine session
commands go through `instant::act` with the source session's subject and `rev` read after; editor commands through
`instant::editor` (`template:<id>` by store lookup), AI decisions through `instant::decision` (`form:<item>`); commands
stay thin (H8). U2: `predictWorkspace` reorder / move / copy / template drop / framings match the services' rules as
recorded in the 18 parity cases; framings settle by answer (`storeComposition` keeps the newer revision), the others
by revision; IA12 withdraws only unsent framings of the same photo / exposure; refusals restore the stored state with
`refusalText` or the framing texts; `stacked` limited to placing actions. U3: view cache of eight sessions (session +
template view with `rev`), first read of each `RevisionedRead` is the remembered one, `revisionOf` drives the follow-up
read; header from the list row; `NewSessionDialog` awaits `refreshItem` only when the type has rule keys (card 1 as the
owner decided), `adoptItem` (shop pick, IA10) still awaited. U4: one lane per template, predictions per write, answer =
stored part with later writes folded, refusal = alert + drop + re-read of that part, IA12 by write key. U5:
`FormDialog`'s `actionQueue` is gone; decisions and other writes on `form:<item>` (module-held lane), answer rows
overlay the form, no form read for a decision, refusal = IR3 toast + one read. U6: phone uses `requestIds`,
`nextToSend`, `settled`, `ANSWERED_WITHOUT_REV` (0 for −1 is equivalent: revisions are positive and `rev ?? Infinity`
keeps the old "no rev → settle all"). Guide 02/03/04/05 match the code; nothing of IA10 is predicted. **Tests.** Every
row's test observes its outcome at the row's boundary and fails on a wrong one (e.g. C8(b) would fail on the tile if
the second save were kept instead of the third; C10(a)/(d) count reads; C11(c) asserts the step absent before
`refreshItem` resolves). **Assumptions.** None contradicts book 11 or §5 IA; all go to the narrative. **Notes**
(`backlog_corrections/CR22_instant_everywhere.md`): N1 a session reopened while its previous lane still sends does not
show those actions (pre-existing since CR21, easier to reach with the cache); N2 an answer row can be hidden by a form
read started before it; N3 P33 C4(d) flake; N4 the phone's resend/bound/boot stay in `PhoneApp`; N5 `template_of` scans
all templates. CR21 N1 carried (still open), CR21 N2 resolved.
