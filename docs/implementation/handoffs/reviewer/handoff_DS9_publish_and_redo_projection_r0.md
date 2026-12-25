---
plan: DS9_publish_and_redo
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-25
actor: Claude Opus (`pipeline-projectionist`)
---
# DS9 — projection r0

The phase can be built, but not from the plan as written. The step it tells the builder to reuse does nothing for a published
product, so "Redo published drawings" would finish without redoing anything. Some situations are also undecided where a drawing
could drop out of the shop, or an old number could be sent. The intention book answers all of them except one narrow case, which
is routed to the coordinator with a recommendation. Nothing needs the owner; the coordinator folds the amendments below into the
plan, and then the build can start.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner.

## Gate
DS7 Tracker: APPROVED (2026-12-25). Intention: RATIFIED. No owner decision pending for DS9. Read at `6312d7e1`, clean tree.
Everything below was found by reading; no test, build or app was run.

Short names: `SP` = `crates/research/src/illustrator/sheet_plan.rs`, `PUB` = `crates/core/src/services/publish.rs`,
`SIZ` = `crates/research/src/illustrator/sizes.rs`.

## Decision ledger
**A = must be settled before the prompt compiles. B = settle in one line. C = delegate in writing.**

| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| **L1 (A)** | **Task 3 names `recompose_session`, which leaves published sessions alone.** It runs with `scan: true`; `plan_session` (SP 1042) then returns empty unless `published_asks` finds a changed value or an asked-for row. An old-layout session with no value change is untouched: C5 fails. For the same reason a published session already on the sheet, with a changed guide, would not be brought up to date before a publish (MC-DI13 "Before freezing", M-DI15). | plan gap | `SheetWork` gets a purpose in place of `scan: bool`: *scan* (as today), *publish*, *redo*. *Publish* and *redo* plan a published session in full. Neither ever queues a run. |
| **L2 (A)** | **"Except on a published session still on the old layout" (task 1), read literally, sends an old number.** Height changed, publish pressed at once: MC-DI12 says the exception ends with a value, point, framing or drawing change. | plan gap (book decides) | *Publish* on an old-layout session asks the scan's question (`published_asks`). No → nothing recomposed, files sent as they are. Yes → the whole product goes onto the sheet. Add this as **C4(b)**. |
| **L3 (A)** | Old-layout session with a file delivered **after** the last publish (key NULL, not in `SessionSizes.sent`). DS7 A11 (1) limits the exception to files a publish sent. `published_asks` does not notice it, so the file would be neither exempt nor recomposed: not ready until Redo. | plan gap | It is a drawing change (MC-DI12): *publish* treats a delivered file not in `sent` as "asked", and the whole product goes onto the sheet. |
| **L4 (A)** | **How core learns that a key differs.** The registry's `bring_up_to_date(session_id)` returns nothing, and `waiting` covers only the three card states (`integrations/src/lib.rs` 2506). A drawing left stale (unreadable layer, publish under way, a line that needs the model) would be sent. | plan gap | `bring_up_to_date(session_id) -> Result<HashSet<i64>>`: ids whose file is still not what the plan says; empty for an exempt session. `drawing_partition` holds back `waiting ∪ that set`. An error stops preview and confirm, as `waiting` does. Amend master plan §4.1. |
| **L5 (A)** | **Where it is called.** "Before the freeze" leaves the preview open. If only `confirm` recomposes, the window's counts (§25 rule 3) differ from what is sent. `confirm` also calls `preview_with`, which reads the shop, and only then partitions (PUB 1049, 1070), so an earlier call can be seconds old. | plan gap | Call it at the start of `drawing_partition`: preview and confirm are both covered, and the unchanged case costs about 1 ms (DS7 measurement). In `confirm`, make the partition the last read before the transaction. Emit `IllustrationsChanged` only when a row changed, because the window reads the preview again on that event. |
| **L6 (A)** | **A drawing replaced between partition and transaction is dropped without a word.** `illustrations_approve_for_publish` skips a row whose sha moved (`infra/sqlite/store.rs` 2724–2728); the publish goes on and the shop's list is written without it. Redo in the background makes this reachable. | plan gap | In `confirm`, if a session keeps fewer drawings than were partitioned, refuse with the existing "publish preview changed; review again" and write nothing. The store function stays as it is (`cr42_c4a_c4b`). |
| **L7 (A)** | **A line that needs the model's answer**, on an unpublished session with `auto` on. `may_queue: true` queues a run and composes nothing. `false` composes and writes the new lines snapshot, so the scan never asks again: opening the Publish window would cancel the automatic placement for good. | plan gap | In *publish*, such a view is left untouched, returned as stale (not ready), and the session is noted for the scan. The other views are composed. Zero calls. |
| **L8 (A)** | **Open runs.** `plan_session` holds the whole session while any photo of a drawing has an open run (A7). A queued run waiting for a size (backlog, DS7 r1 note 3) would keep every drawing out of every publish. | plan gap | *Publish* ignores open runs: it composes from what is stored, and the run's result is planned again later under the same `total_changes()` guard. A publish already under way still holds; stale drawings then count as not ready. *Redo* does wait: the session is listed as "Drawing now". |
| **L9 (A)** | **Redo's skip covers less than its reason.** MC-DI11 skips "so a shop never loses a drawing by it". Two more results of a recomposition stop a drawing from being sent: `too_many:` (MC-DI10 "treated as cannot be sized") and a `to_check` / `needs_check` drawing that becomes `needs_points` because the guide gained a line. An unreadable drawing file is skipped with a warning today, which would leave two scales in one product. | plan gap (book decides) | *Redo* plans first. If any drawing that can be sent now could not be sent afterwards, or a layer cannot be read, nothing of the session is written and it is listed with that need. A drawing already in `needs_points` does not block. |
| **L10 (A)** | **Which views make Redo skip:** every exported view of the guide, or only views with a drawing? A top view never drawn and never confirmed would block a product for ever under the first reading. | plan gap | Views with a drawing that takes part (`SheetRow::takes_part`), detail views excepted (never refused, §32B point 5). The book's reason clause supports only these. |
| **L11 (A)** | **Clean-up against retry** (plan Notes; no task and no row). Confirmed: `sha_in_use` (`research/src/store.rs` 1251) looks at `illustrations` and `illustration_drawings` only. After a **failed** publish the session is noted, a changed value recomposes it and deletes the frozen file; the retry then reads a missing file (PUB, `upload_drawings`, `std::fs::read`). | plan gap | Make it a task: a sha is also in use while a `publish_items` row whose step is neither `done` nor `cancelled` names it in `frozen_illustrations`. Add **DS9·C8** (the eighth and last row): publish fails, height changes, scan, retry → the frozen file is uploaded byte for byte. The retry sends what was confirmed (07A MC-10) and the session stays "changed after publishing". Accept that a file kept this way stays on disk afterwards (backlog). |
| **L12 (A)** | **How Redo runs and is stopped.** "One background pass" and "stopped after one session" name no thread, no stop and no seam. There is no stop command in §4.5. | plan gap | A queue in `IllustratorLive`, one session per research runner turn (wake 250 ms), after the scan. "Stopped" = the service is relaunched, which C7 does with the harness's `relaunch`. A research job running in the same turn delays the pass; the status still says running. |
| **L13 (A)** | **What `total` counts and what a second press shows.** DS10·C5 shows "2 of 4", then "3 redone, 1 need attention". | plan gap | `total` = published sessions with a differing drawing, found at the start of the pass, attention included; progress = `redone + attention.len()`. A press while running does nothing. A press after the end starts a new pass, so with nothing left: 0 redone, and the sessions needing attention are listed again. In memory only. |
| **L14 (A)** | **C6's fixture cannot be built as described.** Drawn at belongs to the item type's guide (or a guide set), not to a session. Unconfirming a view for one of three products of one type unconfirms it for all three. | plan gap | The unconfirmed product has its own item type (or a guide set). The one without a depth may share the first one's type. |
| **L15 (A)** | **Detail views on an old-layout published product.** MC-DI13: "exported views only". MC-DI12: its files "are sent as they are". A price change would take a detail drawing out of the shop's list. | intention gap, answered by the book's own reason and the plan's Goal | The exception wins for files a publish already sent; after Redo or a change, detail views are no longer sent. Coordinator: one sentence in MC-DI13. |
| **L16 (B)** | **A conflict settled after confirming.** A `held` item freezes its drawings at confirmation; the owner then settles the height (MC-A10). The shop gets the new height as a value and the old one on the drawing. `publish_under_way` holds the recomposition until the publish ends. | intention gap | Recommended: leave it out of DS9 and record it as a known exception in MC-DI13 and the backlog. The session is recomposed when the publish ends and says "changed after publishing"; the next publish corrects it. The alternative (freeze the drawings again on release) needs its own contract. |
| **L17 (B)** | **Two threads composing at once** (command thread for a publish, runner for scan or Redo). An attempt that is thrown away calls `forget_files` on its files. The other thread may have composed the same bytes and not written its rows yet, and would then name a deleted file. No lock covers this; hand actions already have the race, DS9 makes it common. | plan gap | One mutex in the service around `recompose`, from the first read to the clean-up. Never held while a store transaction of the caller is open. |
| **L18 (B)** | **Where the exported-views filter goes.** `effective_illustrations` is also used by `frozen_drawings`, for runs confirmed earlier. Filtering there would drop a detail drawing from a run confirmed before the update. | plan gap | Filter in `drawing_partition` only, with `drawing_size::exported_views` (PC-1). `sendable` and `not_ready` then need no new parameter. |
| **L19 (B)** | A view **without a container**, drawn from a chosen shot (UCm). It is not an exported view (§32A), so it is no longer sent; nothing says whether it is counted. | plan gap | Not sent, counted as not ready, so the window shows it. Only detail views go uncounted (MC-DI13). An already sent file of an exempt session stays, as L15. |
| **L20 (B)** | `RedoAttention.needs` has no type or words, and a failed session has no place. | plan gap | `needs: Vec<String>`, one per view, "`<view>: <the card's sentence>`"; also "Publishing now", "Drawing now", "Could not be redone" (logged, the pass goes on). `title` = the item's title, its type when empty. All in `attention`. |
| **L21 (C)** | The new `IllustratorApi` methods' names; where the queue's state lives; log lines (suggested: `illustrator.redo.done redone= attention= ms=`); how often `IllustratorRedoChanged` is sent (suggested: start, each session, end). | free choice | Delegate. |
| **L22 (C)** | DS7 r1 backlog notes 1 (`size:` entries not re-keyed when a dimension's field changes) and 2 (an asked view makes a published session follow the guide). Note 1 says "before DS9's Redo". | free choice | Neither blocks: *redo* and *publish* compare keys, not snapshots. Leave both in the backlog, or take note 1 here with `infra/sqlite/guide.rs` added to the perimeter. |

## Criteria: can the test be written now, and can its fixture exist?
| Row | Decidable | Fixture | What to change |
|---|---|---|---|
| C1 | yes, after L4, L5 | yes (`ds5_files.rs` product; no `research_tick` after the value) | Say how "shows the new height" is read: the frozen sha is the row's new sha, the staged bytes are that file, and the piece's box in it has the new height. |
| C2 | **weak** | needs a testkit product with depth and a detail view; `Pub` and `Files` have width and height only | A detail that is not ready would be left out today too. Split: (a) a **ready** detail is not sent; (b) a not-ready one is not counted. |
| C3 | yes | "one view" holds only for front + side: with a top view, the depth is missing in two views | Name the product: front and side. |
| C4 | yes | yes (`old_layout`, `unconfirm` in `ds6_ready.rs`) | "Sent unchanged" = same frozen shas and format, same shop list, no new upload (their links are `ready`). Add C4(b) from L2. |
| C5 | after L1, L12, L13 | needs several sessions; `ds7_plan.rs` `Product` has one, the harness has `new_session` | "Not in the count" = `total` is 3. The start-up scan puts the unpublished session on the sheet by itself, so do not assert that it is unchanged. |
| C6 | after L9, L10, L20 | **not as written** (L14) | Two item types. Add (b): a view with too many lines is listed and keeps its file. |
| C7 | after L12, L13 | yes; "under way" = a `publish_items` row at `upload` | Three cases: (a) second press; (b) relaunch after one session; (c) under way, then ended, then pressed again. |
| C8 (new) | yes | the fake shop fails an upload | See L11. |

No fixture depends on an outside library's shape. The PNG transparency check stays a manual try-out, rightly outside the suite.

## Traces
C1–C4 → M-DI15 and C5–C7 → M-DI13 resolve and support their rows. M-DI15's "never a drawing whose key differs" has no row for a
drawing that stays stale; one case of L7 or L8 under C3 would serve it. The new C8 traces to 07A MC-10 and H4.

## Reality checks
- Every path under "Files expected to change" exists or is marked new. `sheet/fixtures.rs` and `sheet/mod.rs` exist.
- **Missing from the perimeter:** `crates/research/src/illustrator/sizes.rs` (the exemption, L3),
  `crates/research/src/api_impl.rs` (the only production `impl IllustratorApi`), `crates/testkit/tests/suite/sheet/fixtures.rs`, and
  the older tests below. `apps/desktop/src-tauri/src/lib.rs` is listed; its test fake at line 7207 implements the trait too.
- **Older tests likely to change** (declare each with old and new outcome):
  - `sheet/ds5_files.rs` C1a, C3a and C4a: they put an old WebP on an **unpublished** session and confirm. It would now be
    recomposed to PNG first. C3a's mix of one WebP and one PNG can no longer be confirmed at all: a session with one sheet key
    is not on the old layout. Simplest for all three: confirm first, then put the WebP into the frozen entry and the row,
    which is an item confirmed before the update (still a real case, MC-DI13 "Frozen publish items").
  - `illustrator/uco_publish.rs` C7a and C7b: they edit the stored geometry by hand. The key then differs, the preview recomposes,
    and the drawing probably becomes `needs_points`.
  - `illustrator/ic2_sets.rs` near line 1401 sets `sheet_key=NULL`; check it.
- `readGuard.ts` lists `publishPreview` as a read. It will now also bring drawings up to date, as it already arranges a session;
  say so in its comment.
- DS7's measurement: 0.2 s to compose three drawings in a release build, 1 ms when nothing changed, about 4 s in a development
  build. The first Publish window after a change waits that long.

## Next
The coordinator folds L1–L20 into the plan, records L21–L22 as delegated or deferred, amends master plan sheet §4.1 (L4) and adds
C8 to its §10, adds the sentences of L15 and L16 to MC-DI13, and compiles the implementer prompt.

**Write perimeter of this session:** this file only. No commit.
