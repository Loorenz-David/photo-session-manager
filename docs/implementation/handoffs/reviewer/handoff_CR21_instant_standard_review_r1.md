---
plan: CR21_instant_standard
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-06
actor: opus
---
# CR21 — The instant standard — review r1

**Verdict: CHANGES_REQUESTED.** There is one blocking finding (F1, B1, route: production). It is a small change in one
file, `lib/instant/revisioned.ts`. Everything else holds: all 41 rows, the phone's wire, IA3, IA7, the IA8 listener
check, and H1–H8.

**Gate.** The tracker read IMPLEMENTED. The checkpoints `3e6c5452` (U1), `f63521e8` (U2), `6e8fe905` (U3) and the
closing `3281c48a` are all in `git log`. The tree was clean.

**Perimeter.** `git diff --stat 3e6c5452^ 3281c48a` lists 86 paths. They match the handoff's Files changed exactly:
- the plan's Files lists;
- the declared construction edits;
- `useTemplateView.ts`, deleted (Deviation 1).

Nothing extra and nothing missing. Two more checks:
- `git diff --name-only 4796c24d 3281c48a -- apps/desktop/src/phone/__tests__ '**/prediction_cases.json'` is empty.
- The plan names `review.rs` and `services/templates.ts` as edited, but neither changed. That is allowed: both fall under
  the plan's delegated choices, and no type required the change.

**Checks** (Review mode, once each, one command at a time):

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr21_instant_commands:: cr21_mac_prediction_cases:: cr13_prediction_cases:: cr13_requests::` | 28 passed |
| `cd apps/desktop && npx vitest run src/lib/instant src/features/workspace src/features/shell src/phone` | 72 files / 610 passed |

The implementer's closing stamp stands (workspace suite, clippy, fmt, sidecar, typecheck, `npm test` 217/1583). No
production file changed after it.

## Verified correct

### IA3: each action once
- **One path.** All five Mac instant commands go through `instant::act`:
  - `photos_classify`, `photos_delete`, `history_undo`, `history_redo`, `session_arrange_next`.
  - The Tauri commands only map the DTOs.
- **What `act` does, in order:**
  - It checks the id's form first: a bad id is `invalid_value`, nothing is done, and the refusal is logged.
  - It then holds the Mac's turn through recall → act → store.
  - A remembered id answers its first outcome (a refusal too) with the revision read now.
  - Each call logs exactly one `action.done` line.
- **Memory.** `RequestMemory` lives in core and is keyed `Phone(pairing)` / `Mac`. The phone's routes and capture keep
  their turns and capture locks and use the shared memory. The RQ2 limits are unchanged (`cr13_requests` 8/8).

### IA4: one revision counter
- **Bumps.** `EventHub::emit` bumps the counter before calling observers for these events:
  - `SessionChanged`, `PhotoAdded` and `PhotoChanged`;
  - `ActiveSessionChanged` with a session.
  - `ActiveSessionChanged(None)` advances the counter without assigning it to a session.
- **Rebuilds.** The counter and the memory are carried across App rebuilds (`transfer_target_to`).
- **The phone.**
  - `Feed.rev()` is `of(active)`.
  - `session_message` reads the counter instead of incrementing its own, so the phone's messages keep their shape and
    stay monotonic.
- **The Mac.**
  - `session_get` and `template_session_view` read `rev` before they build the view (SY1's reading rule).
  - Actions read `rev` after acting.
  - The bridge emits `session_rev` (a thin `EventSink::revision` hook).

### IA7: one classify rule
- **One function.** The phone route (`classify_photo`) and `instant::classify` both reach `template_placement::classify`.
- **Unreviewed or denied photos** go to the group's end through `ReviewService::classify`, which keeps P66's refusal.
- **Ordered photos** go through `move_photo`:
  - the step is labelled by `label_classify`, with the classified photo named first;
  - the current shot is set for the active session;
  - exactly one mirror-tag job is queued.
- **Labels.** The `lv8_c1a` label change is IA7's intended consequence (row C3(b)).

### Arranged — next
- `arranged::arrange` no longer scans every session for a next one.
- The Header sets `#/` and opens the dialog first. It then sends `arrange` with a request id on the session's lane: the
  workspace's lane while one is registered, otherwise a fresh lane.
- It toasts "Arranged" or "Arranged · AI research queued", or "Could not mark the session arranged: …", without
  navigating back.

### The Mac's lane (IA1, IA2, IA5, IA11)
- **Order.** One `Lane` per subject; request ids are `<page>-<n>`; one action is in flight at a time.
- **What shows.** `shown = fold(stored, pending)`.
- **Settling.** An action leaves at `min(view.rev, template.rev) ≥ answered_rev`. `actRevision` always reads after an
  answer, so answered actions do leave.
- **Refusals.** A refusal drops its dependants and later actions on the same photo (Assumption 9; row C11(b) requires
  this outcome), with a toast.
- **Undo.**
  - An undo of an unsent action withdraws it; an undo of a sent one is queued after it.
  - Undo and redo predict from place records.
  - `useHistory` routes ⌘Z, ⇧⌘Z and the toast's Undo to the registered lane.
- **The delete toast** shows at the tap.

### IA6: shared rules and the parity file
- `predictWorkspace` builds the arrangement and calls the moved `lib/instant/arrangement.ts` rules. The phone's
  `predict.ts` and `arrange.ts` import the same rules.
- The parity file is recorded through the seam the commands call (`instant::*`). The vitest test compares the owned
  fields of all 12 cases.

### IA8: the listener check
None of the ten views re-reads on `session_changed`, `photo_changed`, `photo_added` or `history_changed`:
- `useWorkspaceState` keeps `photo_added` only to make a new capture active, and `publish_progress` (no revision, IA10).
- The lists follow `session_rev` through `onSessionsChanged` → `onAnyRevision`, plus `publish_progress` and
  `research_changed`.

### Rows
Each of the 41 rows has one test at the boundary the row names, asserting the exact outcome. Each would fail on a wrong
outcome. Examples:
- **C12(a)** proves the pending entry left: a later rev-13 view shows the photo back in Main.
- **C11(a)** asserts that the refused photo is back at its stored place and that the third action was sent.
- **C13(a)** asserts `historyUndo` is not called before the classify answers, then is called with `<page>-2`.
- **C2(b)** reads the phone's socket message.
- **C7** matches the full log line with an integer `ms`.

No test asserts internals.

### Hard constraints
- **H2:** delete still only hides.
- **H4:** a remembered id is acted on once.
- **H7:** core gains a request origin and a counter, nothing platform-specific.
- **H8:** the commands and the event bridge are thin over `psm_integrations::instant` and the hub.
- **H1, H3, H5, H6:** untouched.
- No live services are used in tests.

## Findings

### CR21·R1·F1: a change announced during a read that brings nothing newer is never read
**Blocking (B1), route: production.**

**What is wrong.** `RevisionedRead.read` in `apps/desktop/src/lib/instant/revisioned.ts`, about lines 101–106 (handoff
Assumption 17, Deviation 4), contains this guard:

```ts
if (view.rev !== undefined && before !== null && view.rev <= before) this.wanted = Math.min(this.wanted, before);
```

When a read brings no newer `rev`, the guard lowers `wanted` to what is shown. It does this even when a signal with a
newer `rev` arrived while that read was in flight. That signal is then dropped: no further read starts, and the view
stays at the old state until some later change is signalled.

**Reproduced.** I ran a scratch vitest probe, then deleted it; it touched no production file.

1. **The lists (`revisionedLoad`):**
   - `offer(10)` → read.
   - `offer(undefined)`, as a `research_changed` or `publish_progress` would → a read in flight.
   - `offer(11)` arrives during that read.
   - Result: 2 loads in total, not 3. The list stays at 10.
2. **The workspace's reader:**
   - shown 10; `message(undefined)` → a read in flight that answers rev 10;
   - `message(11)` arrives during it.
   - Result: `shownRev` stays 10 and no further read starts.

**Where it bites.** The lists hit this deterministically whenever a session changes during one of their
progress-triggered reads:
- the Sessions page, the side panel and the review queue;
- the research pill, the visit bar and the publish state.

A research run emits `research_changed` repeatedly, and runs right after "Arranged — next" while the person shoots the
next session. The workspace hits it after a no-progress read (publish progress, `reload()` after a reorder, move or
drop) that overlaps a phone action or an arrival. The phone's `SessionSync`, which re-exports this class, changed the
same way.

**Authority.**
- `master_plan_corrections.md` §5 **IA8**: "when a read returns, one more iff `wanted > shown`".
- **SY3 (3)**, the phone's rule, which the v12 PL note says must not change ("no change in what the phone does").
- Invariant IA: "each view reads at most once more per burst of changes".
- Book 11 decision 4.

**Why the guard is not needed.** In production a signal cannot exceed what the next read of that view answers:
- the session view and the template view read `of(session)`;
- `revisionedLoad` reads `seen`;
- an answer's `rev` is `of(session)` of the same session.

So the loop the guard prevents only exists with test fakes that answer a fixed `rev` below their own signals.

**Correction.** Either option is acceptable:
- restore rule 3 exactly; or
- end the chase only for what was wanted when the read started (keep `wanted` when it rose during the read).

Any test whose fake answers a `rev` below its own signals is then fixed as construction.

**Files the fix may touch:**
- `apps/desktop/src/lib/instant/revisioned.ts`;
- test files under `apps/desktop/src/**/__tests__/` whose fakes relied on the guard, but **not** `src/phone/__tests__/`;
- one added case in a `lib/instant/__tests__/` test (`RevisionedRead` is a listed core mechanism);
- `docs/guide/02_architecture.md`, about line 1374 ("a read that brings nothing newer ends the chase").

**Re-run:**
- `npx vitest run src/lib/instant src/features src/phone`;
- `npm run typecheck`.

## Notes written to backlog
Both notes are in `docs/implementation/backlog_corrections/CR21_instant_standard.md`. That is the location the plan
names; the prompt named `backlog.md`, and the plan's location matches CR20's precedent.

- **N1** (production, destination CR22): the lane's undo record does not notice a history step made elsewhere (IA11).
  - Example: Mac C on P, then a phone classify of Q, then ⌘Z on the Mac.
  - The Mac shows P put back while the Mac's history undoes Q.
  - The next read corrects the screen.
- **N2** (production, destination CR22): answers outside the instant commands carry `rev: 0` (Assumption 7). They need
  their real `rev` once CR22 puts reorder, move and template drop on the lane.

### Carry-forward dispositions

| Note | Destination |
|---|---|
| N1 | CR22 (the phone moves onto the shared lane; compare the history's top with the lane's newest record) |
| N2 | CR22 (reorder, move and template drop go on the lane through `instant::act`) |

## Assumptions read (none contradicts the intention)
- **Assumption 9 (stacked rule on a refusal).** This is what row C11(b) requires, read together with the 06 amendment
  ("puts that photo back where it was"). It is consistent.
- **Assumptions 1–8 and 10–16, 18–20** are consistent with IA and the plan.
- **Assumption 17** is F1.

## Lessons for the plans
- A plan that moves a contracted reading rule (SY3 → IA8) should name the rule's case table as a core-mechanism test.
  The case here would be "a signal during a read that brings nothing newer is still read". That way a change to the
  moved rule fails a test, not only a review.
- Fixture rule for IA8 rows: a fake Mac must answer every read at a `rev` ≥ every signal it has sent (as the
  `cr21_instant_review` fake does). Writing this into the fixture lines of the CR22 rows would have made the guard
  unnecessary.

## Probe declaration
- One scratch test file, `apps/desktop/src/lib/instant/__tests__/zz_cr21_review_probe.test.ts`, was created, run and
  deleted. `git status` was clean afterwards, apart from this review's own files.
- No production file was edited.
- No database or state was touched.

## Files written by this review
- `docs/implementation/plans/CR21_instant_standard.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_corrections/CR21_instant_standard.md`: new.
- This handoff.

There is no narrative, because the verdict is not an approval.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
