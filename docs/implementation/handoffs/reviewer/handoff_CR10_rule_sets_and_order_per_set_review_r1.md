---
plan: CR10_rule_sets_and_order_per_set
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-30
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# Review CR10_rule_sets_and_order_per_set (round 1): APPROVED_WITH_NOTES

The milestone holds at every boundary. All 45 rows have a behaviour test that asserts the exact outcome and would fail on
a wrong one. Every Review-mode check is green, the perimeter equals the declared files, and H1–H8 hold. There are three
non-blocking notes (backlog). The narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
**Gate.** The tracker read IMPLEMENTED. Checkpoints `b75cab62` (U1), `ce5dae97` (U2), `791ede8e` (U3) and the close
`5aa36cdf` exist.

**Perimeter.** `git show --stat` of each unit checkpoint matches the handoff's declared files for that unit: 20 / 10 / 15
paths, nothing extra or missing. `git diff --stat 791ede8e HEAD` shows only docs (plan, implementer handoff, review
prompt), so the code tree equals the implementer's closing-gate stamp: workspace suite 1775, clippy, fmt, sidecar stub,
typecheck, npm test 1417. That stamp stands.

**Checks run (once each, plan's Review mode):**
| Command | Result |
|---|---|
| `cargo test -p psm-core --lib mechanisms::template::` | 15 passed |
| `cargo test -p psm-testkit --test suite -- cr10_set_orders::` | 16 passed |
| `npx vitest run src/features/settings src/features/workspace src/features/sessions src/phone` | 97 files / 699 passed |
| `npm run typecheck` | clean |

**Plan's "check by reading" items:**
- **One order code.** `mechanisms/template.rs::own_sequence` wraps ET2's anchored `sequence` for each order inside
  `sequences`. `sequences` has two callers, `effective` and `rule_view` (`services/template_rules.rs:320`). Every session
  reader goes through `effective` (RU1). Anchor columns appear only in store read/write, `forget_container` and the
  service's anchor writes. No reader orders by anchors on its own.
- **Removal.** `template_rules_forget_container` removes the container id from `final_order` and `shoot_order` of every
  rule of the template. It runs on the caller's connection inside the same transaction, before re-anchoring. Added-shot
  ids are never reused (ET3, AUTOINCREMENT), so only containers need this.
- **Log.** `settle` queues `template.rule` with `StoreTx::after_commit`. Text and target are unchanged. The only two
  `SqliteTx` constructions (`Store::transaction` and the generic `research_transaction`) take the queue before
  `commit()`. They run it only after `Ok`, once the lock is released, and drop it when `op` or the commit fails. Nothing
  else moved out of the transaction.
- **Editor.** With the Original open the editor is CR7's except for the × wording ("Delete shot …", confirmation "Delete
  … and its example photo?" with "Keep" / "Delete shot"). The set bar shows "Sets could not be read." with no
  `role="alert"` and no "+ Set".
- **Tests.** The changed earlier tests are exactly the plan's list: `cr8_c11b` deleted, t1 `c6j`, cr9_rules_editor C2(a)–(c),
  C5(a), C6(a)–(b) deleted and the rest opened through the bar, cr9_rule_shots wording / `template-sets` / c11b second
  half, `cr8_rule_in_use` ×2 → C15(a)/(b), lv3_drawers row, `cr8_c7d`. Beyond that there are only construction-only
  edits: p01 columns, two `Rule {` literals, two TS mocks, the `rule2` fixtures.

**Per row (production code read, then the test):**
- C1(a)–(e): `own_sequence` keeps listed ids that are shots of the set, once each, then the rest in anchored order.
  Left-out ids stay and ET2 step 3 drops their numbers. The inline tests assert full `(id, final_no, shoot_no)` lists, or
  ids plus numbers.
- C2(a)–(f): `rule_shots_order_set` compares sorted `ids` with the sorted base + added ids, which catches missing,
  repeated and unknown ids with the RE1 v7 message, and nothing is stored (C2(e) compares `rules(t)` before and after).
  It writes anchors only when there is no own list and the base keeps the Original's relative order; otherwise it stores
  the own list. `rule_order_reset` sets `NULL`. Tests assert `own_*` flags and the full index orders. C2(a) follows a
  later Original reorder. C2(b) asserts the Original and another set unchanged.
- C3(a)–(d), C4(a)–(b): exact slots, `main_order`, `next_shot`, `current`, phone list and the B type framing `rect` across
  the change of set (identity remap with differing orders).
- C5(a): asserts the rowid-reuse precondition (D == old C id), then D goes last in both own orders.
- C6(a): drops both columns, restarts, and the columns are back; views unchanged; session final A1 T2 B3 C4.
- C7(a): if the line were still logged inside the transaction, the rolled-back `drop_on_container` would capture it and
  the empty assertion would fail. The next read logs exactly one `reason=first` line. C7(b): "New set" for a fresh row
  and for an SQL-forced `'New rule'` row.
- C8–C13 (`SetBar.tsx`, `TemplatesSection.tsx`): rows, sentences, counts, disabled ends, jump closes the list, + Set opens
  the new set with one empty condition, name on Enter, delete with Keep / Delete then Original, the Original's hint, the
  optimistic priority drop, the frame and line (usable / not usable), × wording and calls with or without confirmation.
  Each asserts the exact call or text.
- C14(a)–(d): a drop sends `moved(shownIds, …)` with every shown id, left-out ids in place and no handle on a left-out
  card. "Own order" and the reset show per shown order.
- C15(a)–(c): exact strings "Set in use: …" / "Set in use: Original", phone row `['Set', …]` with no "Template" row, and the
  New session hint.
- C16(a)–(b): `useZoomDraft` reads the latest presets from a ref and the crop save cancels the pending timer. On the
  pre-fix code C16(a) would see two `setPresets` calls, because the old timer compared the zoom captured when the slider
  moved. C16(b) asserts the second save carries shape "1:1".

**Assumptions.** None contradicts the intention.
- Assumption 1 (the phone lists shots in shooting order, so C3(c) is asserted on that exact list plus the final numbers)
  is existing PH6 behaviour (`phone_view.rs:244` via `current_shot::order`). The test is stronger than the row's wording.
- Assumptions 2–10 are delegated storage, layout and test-mechanics choices, or follow ET6 / RE1 v7 directly
  (Assumption 4: a reset only clears the list, so added shots keep their last anchors).

**H1–H8.** No external write (H1). No RAW or pixel work (H2, H3). Order writes and reset are idempotent and run in one
transaction each (H4). No UI automation (H5). Nothing commerce-dependent in the workflow (H6). Nothing platform-specific
in core (H7). `template_rule_order_reset` is a thin `rules_run` over `TemplateRulesService` (H8). No live services, no
secrets.

**Guide (§7A).** `01_product.md`, `02_architecture.md`, `04_change_impact.md` and `05_working.md` describe ET6,
`after_commit`, `SetBar`, RE6/ZD, the wording and the log row as built. No stale row found for the changed area.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR10_rule_sets_and_order_per_set.md`. This is the track's per-phase backlog,
which the plan names. The review prompt's generic `docs/implementation/backlog.md` defers to it.
1. The set-list priority drag is verified only through the captured drag end. The real pointer drag inside the Radix
   popover is unverified, so it is called out in narrative step 3 for the owner's try-out.
2. Plan lesson: CR10·C3(c) gave the phone's shot list in final order. The phone lists in shooting order (PH6).
3. Plan lesson: deleting CR9·C5(a) left clearing a set's name (RE5 "as CR9's name input") without a test. The code path
   is unchanged, so this is not a defect.

## Lessons for the plans
- When a row reads the phone's `shots`, state the list order from PH6 (shooting order) and assert final numbers
  separately.
- When a row is deleted as "replaced", check that each user-visible behaviour it covered appears in a replacing row.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| Set-list drag unverified in the real popover | owner try-out of this milestone (narrative step 3); a fix, if needed, goes to the next settings phase (CR11) |
| C3(c) phone order (plan lesson) | planner / orchestrator, before CR11's phone rows |
| Clearing a set's name not covered (plan lesson) | planner, CR11 (it touches the set bar's conditions) |

## Write perimeter and probes
Written: this handoff, `docs/implementation/narratives/CR10_rule_sets_and_order_per_set.md`,
`docs/implementation/backlog_corrections/CR10_rule_sets_and_order_per_set.md` (new), and the plan file's Tracker line
and Review log entry. No production or test file was touched. No probes, since flow.md §4 has no mutation regime. No
database or tool-recorded state changed. Nothing committed: the runner commits.
