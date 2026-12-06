---
plan: corrections
role: plan
round: 12
state: OWNER_DECISIONS_PENDING
date: 2026-12-06
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 12: milestones CR20, CR21, CR22 (changelog D31; book 11 "Instant actions, one standard", 06 amendment 2026-12-06, 10G §15)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24). CR19's Tracker line reads APPROVED (2026-12-01);
  every CR1–CR19 Tracker line reads APPROVED. HEAD `ce6c3014`. D31's book text (06, 10G, 11, 16) is in the working tree
  of `feature/corrections`, **not yet committed**: the plans cite it as read on 2026-12-06 (master plan §8 v12). The
  orchestrator commits the book.
- **Split cause verified in code (CR20·U1).** The cause is in `adopt_frame_tx`'s compatible-master branch. When Capture
  One's master replaces the preview's frame size, the rect keeps its fractions and is **not refitted**. A split rect from
  a 3:2 preview is about 1.85 px off its ratio on the 9504×6336 master (about 1.6 px for a square). That is past
  `validate`'s 1 px, so every later reframe is refused until the person makes the shot Normal and Split again.
  - Second path: QF5's `carry` at a late match writes values validated on the quick frame onto the preview's frame.
  - Third path: QF4 (d) validates on the quick frame, then saves on the photo's frame.
  - FR fixes all three with `refit_rect` (it changes the rect only when it is invalid), plus a repair at start. The
    repair changes only the rect, so nothing is marked changed and nothing renders again. CR20·U1 task 1 confirms the
    cause with a test before the fix.
- **Set photos verified (CR20·U2).** Nothing stores a set's own example today:
  - `template_rule_changes` has only framing columns.
  - The editor's `ruleCard` passes empty `onLabel` / `onReplace`.
  - `rule_shot_set` rebuilds the row with `change_of`, so it would drop new fields.

  OP adds three additive columns, read through `entry_container` (the one place every reader goes through), with file
  cleanup on every path that drops a copy.
- **Instant standard verified (CR21–CR22).** The phone already has the whole mechanism: prediction, the pending fold,
  request ids, the revision, the read rules and the case file. The Mac has none of it:
  - `useWorkspaceState.run` awaits every command, then reads twice.
  - Ten listeners re-read on every change event.
  - "Arranged — next" awaits `next_unarranged`.
  - The template editor and `NewSessionDialog` await each step.

  The two classify paths (phone and Mac) differ in four ways. IA7 makes them one rule; only two of the differences can
  be seen (master plan §8 v12).
- **Design (master plan §5 v12).**
  - **IA1–IA12** is the one contract: subjects and lanes; stored / pending / shown; request ids with one memory in core;
    one revision counter in core; how actions end (by revision or by answer); one set of rules in `lib/instant/` with
    two parity files; one classify rule; told once, read once, plus the view cache; the `action.done` log; what is never
    instant; undo and redo in the lane; the newest save wins.
  - PL and IR are folded into IA, with the parts that stay listed. RQ, SY1, QF4 (d), QF5, ET1, ET2, RE1, RE4 and SH1
    carry dated notes.
- **Milestones.** Counted with `grep` on `^| CR<n>·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR20_split_reframe_and_set_photos` | U1 | every framing fits its photo's frame: frame changes, the carry, the quick picture's save, the repair at start (FR1–FR4) | 5 | 12 |
  | | U2 | a set's own photo, name and description for a type shot: storage, the effective template, writes, files, the editor (OP1–OP5) | 5 | 16 |
  | `CR21_instant_standard` | U1 | the Mac's commands on the standard: request ids, one revision, one memory, one classify rule, the Mac's parity file (12 cases), the `action.done` log | 7 | 19 |
  | | U2 | the shared rules and the Mac's session lane: Main / Condition / Delete and the next photo at the tap, order, refusal, settle by revision, undo and redo | 6 | 12 |
  | | U3 | told once, read once (`session_rev`, `changes.ts`, `RevisionedRead`); "Arranged — next" at the tap; `next_unarranged` dropped | 3 | 10 |
  | `CR22_instant_everywhere` | U1 | ids, revisions and the log for the remaining commands; parity reaches 18 cases | 3 | 9 |
  | | U2 | move, reorder, copy, Split / Normal, framing on the lane | 6 | 11 |
  | | U3 | opening, switching and starting sessions; the view cache (8 sessions); SH1 per card 1's default | 2 | 7 |
  | | U4 | the template editor on the template's lane (settle by answer, newest save wins) | 2 | 6 |
  | | U5 | the AI review page on the item's lane (IR2 retired) | 2 | 4 |
  | | U6 | the phone on the shared lane, with no behaviour change; the guide's recipe "How to make an action instant" | 1 | 2 |
  | **Total** | | | **42** | **108** |
- **Settings.**
  - Gates: CR20 needs CR19; CR21 needs CR20; CR22 needs CR21. All three are `difficulty: high` and `projection: no`.
    Master plan §3 v12 gives why projection is off: every row's observable is ours, with no SDK, shop or network
    behaviour asserted.
  - Implementer: Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
  - Schema changes are additive only, in `ensure.rs`; older zips still open the data.
  - The suite needs no camera, phone, Capture One, Shopify, OpenAI or network.
- **Guide updates (flow §7A)** are named in each plan's "Guide files":
  - `02` architecture: framing fits its frame, a set's own example (CR20); the core counter and memory, the change
    signal, the session lane (CR21); the view cache, the editor's, review page's and phone's lanes (CR22).
  - `03` rules: the instant principle and its exceptions (CR21), the first-wave list complete (CR22).
  - `04` change impact: `refit_rect` and the effective-template readers (CR20); the shared rules and both parity files,
    the ten listeners (CR21); `lane.ts`, the view cache (CR22).
  - `05` working: the `composition.refit` / `composition.repaired` and `action.done` log lines, and the recipe "How to
    make an action instant" (CR22·U6).
- **Totals after v12** (recounted over all plan files): 22 milestones, 75 units, 299 criteria, 868 rows. Every unit has
  at most 8 criteria.
- **Not touched.** No code was changed. No book chapter was edited (the D31 edits in the working tree were there before
  this session). Nothing is committed.
- **Limits of this session.** The causes come from code and arithmetic. The work Mac's log of the failing split shots
  was not read. CR20·U1's first task proves the cause with a test before it fixes anything. The timings in the
  `action.done` log are measured only by the try-out.

## ⚠ OWNER DECISIONS REQUIRED (1)
**Card 1 — Starting a new session from a shop product: wait for the shop, or show the step at once?**
- **The conflict.** The 09 amendment (SH1) says a picked shop product's values arrive before the properties step shows.
  D31 says starting a new session is instant. Both cannot hold when the shop is slow.
- **Options.**
  - (A) Show the properties step at once and fill in the shop's values as they arrive. A value you typed is kept (SH2).
  - (B) Keep the book as written: the step waits for the shop read, about a second.
- **Recommendation.** (A): it is what "instant" means, and SH2 already protects what you type.
- **If you say nothing.** (B), the book as written. CR22·U3 is planned that way. Types without properties never wait in
  either case.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR20_split_reframe_and_set_photos.md` | New: the milestone plan in CR19's format. It has: frontmatter; Tracker `NOT_STARTED`; the units table; read first; what planning found, with `file:line` and fixtures by type; and per unit the goal, read first, files, earlier tests expected to change, ordered tasks, criteria with trace cells, delegated choices, notes and unit test commands. Then guide files, closing gate, review mode, the manual try-out in the owner's words, and an empty Review log. |
| `docs/implementation/plans/CR21_instant_standard.md` | New: the same format. |
| `docs/implementation/plans/CR22_instant_everywhere.md` | New: the same format. |
| `docs/implementation/master_plan_corrections.md` | v12, dated 2026-12-06, citing D31. **Header:** the v12 note. **§1** goal. **§2** a D31 row; contracts and plans lists. **§3** the CR20–CR22 delta. New **§4.21** names. **§5**: **FR1–FR4**, **OP1–OP5**, **IA1–IA12**, and notes on PL, RQ, SY1, IR, QF4 (d), QF5, ET1, ET2, RE1, RE4 and SH1. **§6** v12 texts. **§7** tracker (v12). **§8** points (v12). **§10** three rows, totals (22 / 75 / 299 / 868), sequencing and runner lines. |
| `docs/implementation/phases_corrections.txt` | Three header comments (CR20–CR22) and the three ids appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r12.md` | This file. |

Nothing else was touched:
- no code;
- no book chapter;
- no guide file (the plans order `02`–`05`);
- no other track's file;
- no tracker row of another phase;
- no `STATUS*.md`;
- no prompt or other role's handoff;
- no archgraph state (there is none in this repo);
- no commits.

## The milestones in plain words
**CR20 — Split shots reframe again, and a set can have its own photos.**
- **Split shots.** A split shot's crop no longer gets stuck with "make it Normal and Split again". When Capture One's
  full-size photo replaces the preview, or a crop made on the quick picture is carried over, the crop is fitted to the
  real photo. Photos that are already stuck are fixed when the app starts, without marking them changed.
- **A set's own photos.** In a set, a shot that comes from the Original can have its own example photo, name and
  description. Choose them with Replace and the name field, and undo them with "Use the Original's photo". The phone,
  the Template window and the comparison show the set's version. The add tile reads "Add shot to <set>".

**CR21 — Instant on the Mac, by one standard.**
- **Reviewing photos.** Main, Condition and Delete show at once, and the next photo opens at once, however fast you
  press. ⌘Z and redo show at once too. The delete toast shows at the tap.
- **Arranged — next.** It opens the Sessions page and the New session search at the tap. "Arranged" follows a moment
  later.
- **Under the hood.** The Mac and the phone now share one set of rules, one classify rule and one way of telling every
  screen about a change, so each screen reads once instead of several times. Every action logs how long it took.

**CR22 — Instant everywhere else.**
- **In a session.** Moving, reordering, copying, Split / Normal and framing all show at once.
- **Sessions.** A session you opened before opens at once, and a new session opens as soon as it is made.
- **Settings and review.** The template editor and the AI review page never wait.
- **The phone and the guide.** The phone works exactly as before, on the shared code. The guide gets a recipe, "How to
  make an action instant".
