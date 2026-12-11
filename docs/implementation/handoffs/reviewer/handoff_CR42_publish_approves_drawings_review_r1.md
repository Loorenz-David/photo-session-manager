---
plan: CR42_publish_approves_drawings
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-11
actor: opus
---
# CR42 review r1 handoff

APPROVED_WITH_NOTES. Confirming a publish now approves, inside the confirming transaction, exactly the drawings it
freezes. The code matches PA1–PA8 and book `08D` §25. Every one of the 34 rows has a discriminating boundary test.
No B1–B4 finding. Three non-blocking notes are in the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The tracker read `IMPLEMENTED`.
- Checkpoints `b6b96d82` (U1), `43740692` (U2) and `43a7a9d9` (closing) exist on `feature/settings-kit`.
- `git diff 43a7a9d9 HEAD` touches only pipeline files (the implementer handoff, the review prompt, the state JSON).
  The reviewed tree equals the implementer's stamped tree.
- The previous runner attempt left `state: NEEDS_ORCHESTRATOR (reviewer state MISSING)` and no reviewer handoff. This
  session is the complete review.

## Verified correct
- **Perimeter.** `git diff --stat b6b96d82^ 43a7a9d9` lists 41 paths, exactly the handoff's declared list.
  - The plan's Files sections did not list 14 of them: 12 workspace vitest fixtures that gained
    `approved_by_publish: false`, which the new required DTO field forces, and the pinned schema lists `id2_c1a` and
    `p01 c1a`, which gained the new column.
  - The handoff declares all 14 as deviations, and none changes behaviour (note 2).
- **Checks (Review mode, run once, one command at a time).**
  - `cargo test -p psm-core --lib mechanisms::illustrations`: 1 passed.
  - `cargo test -p psm-testkit --test suite -- illustrator::cr42_ illustrator::id4_publish::`: 26 passed.
  - `npx vitest run src/features/publish src/features/workspace/__tests__/cr42_card.test.tsx`: 8 files, 34 passed.
  - The implementer's closing-gate stamp stands (workspace tests, clippy, fmt, typecheck, `npm test`), because the
    tree is unchanged since.
- **PA1.**
  - `sendable(state, has_webp)` is true for {to_check, needs_check} with a WebP.
  - `not_ready` is ¬sendable and the state is not None/Removed.
  - The C1 test enumerates the 7 stored states and waiting, each with and without a WebP (16 cases), against the row
    table.
  - `drawing_partition` reads only the drawings key and the rows. `PublishDrawings::needs_approval` and its wiring
    (`IllustratorPublishDrawings`) are removed.
- **PA2.**
  - `approved_now` counts sendable rows that are not approved, and `flagged_now` is the `needs_check` subset of those.
  - All four counts are 0 without a key.
  - The DTO fields are `skip_serializing_if = is_zero` and the bindings are regenerated.
- **PA3.**
  - The partition is read before the transaction.
  - `tx.illustrations_approve_for_publish` runs per item inside `store.transaction`, after that item's
    `SuggestionsChanged` / "preview changed" checks.
  - `SqliteTx`'s per-entry rule equals PA3 (b):
    - no row, another WebP, or a state outside the two → dropped;
    - already approved → kept, row untouched;
    - otherwise `approved=1, approved_by='publish', changed_at=at` → kept, counted.
  - `frozen_illustrations = approved.kept` keeps the partition order.
  - `NeedsReview` refuses before the transaction. The other refusals roll it back; C4(c) proves the store method
    writes in the caller's transaction.
  - `approvals.clear()` at the closure's top keeps a retried closure from doubling the counts.
- **PA4.** The event and the log line come after the commit, only for sessions with a non-empty `approved_now`. The
  UPDATE touches no `change_seq` or `session_changes`, so no session change is recorded.
- **PA5.** Upload and update still read `frozen_illustrations` only. C5(a) asserts a single `publish_items` row and
  Side `(true, publish)` after the kill and resume.
- **PA6.**
  - The ensure-step column is added behind a `has_column` guard.
  - `set_approved(true)` writes `hand` in the same research transaction.
  - `put_illustration`'s upsert does not name `approved_by`.
  - The only writers of `approved=1` are `set_approved` (→ `hand`) and the store method (→ `publish`). A grep over
    the crates finds no other.
  - The card's `approved_by_publish` = `approved ∧ approved_by='publish'`, so a NULL from before the change reads as
    by hand.
- **PA7.**
  - `drawingsLine` matches the four §6 v27 examples word for word.
  - Check shows when `now > 0 || notReady > 0`.
  - The bridge's `illustrations_changed {s}` now also calls `previewsChanged(s)`, the same function `research_changed`
    uses, and the header table row is amended.
  - The pill reads `Approved by publishing` (tone ok), and `actionsOf` is unchanged.
- **Rows → tests.** Each row's test observes its outcome at the named boundary and would fail on a wrong one: exact
  4-tuples, exact frozen lists with SHAs, `(approved, approved_by)` per view, exact log text, exact window strings and
  the exact call argument. None asserts internals, so the over-engineering test passes.
  - **C3(d).** The refusal precedes the approval call for that item, so the test proves "a refused confirmation leaves
    no approval and no log line" at the service boundary. C4(c) covers rollback at the store.
  - **Re-derived ID4 tests.** None was deleted.
    - `id4_c8a`, `id4_c9b` and `id4_c12c` send Side (needs check) only through the confirmation's approval. The
      frozen list or `by(p,1) = (true, publish)` asserts it.
    - `id4_c7a` keeps Front's hand approval out of `approved_now`.
    - `id4_c10c` now keeps a drawing out by Remove (PA6 (b)).
    - The old `id4_c12c` "empty list writes nothing" outcome is still asserted by `id4_c10c`.
- **No call.** `confirm` reaches only the store and events. C6(e) asserts `research_calls` and `illustrate` runs are
  unchanged.
- **H1–H8.**
  - H1: approval and sending happen only at the recorded confirmation.
  - H4: resume is unchanged and proven by C5(a).
  - H7: `illustrations` holds no platform concept; the shop stays in the adapter.
  - H8: the Tauri commands only map fields.
  - H2, H3, H5 and H6 are untouched.
  - No secrets and no live services.
- **Guide (§7A).** 02 (Publish 2b, the Illustrations column), 03 (the rule) and 04 (the new coupling row and the
  drawings-field row) are current.
- **Assumptions.** None contradicts the intention:
  - (1) Row B is approved through `api().approve`, which writes `hand`.
  - (2) Two rows share one test where they share a world.
  - (3) Height changes through the attribute service.
  - (4) `by` also returns `changed_at`.

  All four are test-fixture choices and are reported to the owner in plain words.

## Findings
None blocking.
- B1: no behaviour contradicts PA or §25.
- B2: every row has a discriminating boundary test.
- B3: H1–H8 hold.
- B4: the Review-mode checks are green and the stamp stands.

## Notes written to backlog
These are in `docs/implementation/backlog_corrections/CR42_publish_approves_drawings.md`, the file the plan names for
reviewer notes.
1. **Inline SQL.** `approved_by` is read in `illustrations_list` and written in `set_approved` by inline SQL in
   `actions.rs`, not through `research::store`. This is cosmetic layering; the behaviour is correct.
2. **Perimeter (planning lesson).** The plan's Files did not list the fixture and pinned-schema edits that a new
   required card field and a new column force. A plan that adds either should list them.
3. **Duplicated match.** `drawing_partition` computes `has_webp` and then matches on `webp_sha` again. Cosmetic.

## Lessons for the plans
- When a plan adds a required field to a DTO that many vitest fixtures build, or a column to a table that a test pins
  by column list, its Files section should name those fixtures and lists. Then the perimeter check is exact and does
  not depend on a declared deviation.

## Write perimeter (this session)
- `docs/implementation/handoffs/reviewer/handoff_CR42_publish_approves_drawings_review_r1.md` (this file).
- `docs/implementation/plans/CR42_publish_approves_drawings.md`: the Tracker line and the review r1 Review log entry.
- `docs/implementation/narratives/CR42_publish_approves_drawings.md`: rewritten from the planning draft.
- `docs/implementation/backlog_corrections/CR42_publish_approves_drawings.md`: new.
- No production or test file was touched. No probes, no commits, no architecture-graph delta.
