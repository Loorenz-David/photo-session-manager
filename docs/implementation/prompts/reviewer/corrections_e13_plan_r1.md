---
plan: corrections_e13
role: plan
round: 1
date: 2026-12-08
---
# Plan the corrections of 8 December (changelog E13) — three milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13` from
`origin/main` df9b7e0d, where the corrections track CR1–CR25, the illustrator ID1–ID4 + IC1–IC3 and E11/E12 are
merged). The build runs unattended right after you: every plan must be executable without a question; anything the
book leaves open is a **Delegated choice** or an implementer **Assumption**, never a card, unless it is a material
semantic change.

## Context
- Contract: changelog **E13** in `docs/intention/book/16_changelog.md` and the amendments that cite it:
  07 §Publish (batch actions), 08D **§17** (items 1–3), 10G §12 rule 6 (Compare, amended 2026-12-08), 06 **§Page view**.
  Related, unchanged: 08B "Run again" (manual run) and its prerequisites, A19 (a failed run never restarts by itself),
  08C writer requests, 10D framing ("every shortcut has a control"), 08D §5.3 (Named spot), §7.2 (Place points),
  §7.3 (Send back, `max_corrections`).
- Process: `docs/process/flow.md` §10 (milestones of units), §4, §4A, §7A. Track memories
  `docs/implementation/STATUS_corrections.md`, `docs/implementation/STATUS_illustrator.md`.
- Evidence: the owner's export `research-export-20261208-145629` (item T1-051226, runs 329 and 331 drew a stool; the
  orchestrator read it: the style call's input image `56e9acd1…` shows only the stool and a reflector, cropped by
  `style_rect(mask)`; run 330, another photo of the item, drew the table). Not in the repo; the description here is the
  evidence.

## Orchestrator's findings (verified on df9b7e0d; cite them in the plans)
1. **Selection** — `apps/desktop/src/features/sessions/SessionRow.tsx` `isSelectable` = status `ready` or `failed`
   only; `SessionsPage.tsx` keeps the selection to selectable rows; `BatchBar.tsx` has one action, "Review & publish
   N" (`onReview`). Research again = `runResearch(sessionId)` (`services/research.ts`, command → `runs.rs::run_again`,
   which refuses while a run is queued/running and checks prerequisites); write texts = `writerRequest(sessionId,
   origin)` (`services/writer.ts`; origins `next_to_review | all_checked | write_texts`). Decide whether a batch is a
   loop of the existing per-session commands in the UI or one new command; either way the toast reports queued and
   skipped counts exactly (07 amendment). Publish N counts only publishable selected rows.
2. **Wrong piece** — `crates/illustrate/src/vision.rs` `cutout()` keeps the **largest** foreground instance of the
   whole photo; `crates/illustrate/src/cutout.rs` trait `Cutout::cut(photo)` takes no hint; `crates/research/src/
   illustrator/run.rs` `cutout()` renders `render_whole` (framing ignored: `images.rs::render_kind` `whole = true`) and
   `style_call` crops the style input to `style_rect(mask)` (`illustrator/images.rs` ~:74). The job (`IllustratorJob`:
   `kind` draw/correct/place, `note`, `photo_id`) carries no point. The cut-out unit's identity is `{"photo": id}`
   (reuse would keep a wrong choice: the identity must include what decides the choice — framing revision and tap).
   Keep drawing from the whole photo (as today); only the **choice of object** uses the framing rectangle mapped into
   whole-photo coordinates (`tx.composition(photo_id)`; find or add the mapping in the composition code, do not
   re-derive framing math in two places). The Vision call must return every instance's mask/area so the choice can be
   made by rule (framing overlap, then distance to the framing centre; tap → instance under the point, else nearest).
   The tap is stored per photo (additive storage, `ensure.rs`; never a numbered migration) and cleared when the photo's
   framing revision changes. UI: the drawing's large view (`DimensionStage.tsx`) and Send back (`SendBackPopover.tsx`).
3. **Drawings pop in** — `apps/desktop/src/features/workspace/useIllustrations.ts` sets the view to `null` on every
   session change and calls `illustrationsList` only after mount; `DimensionCard.tsx` loads each `webp_path` through
   `illustrationUrl`; the command `illustrations_list` (`apps/desktop/src-tauri/src/commands/illustrations.rs`,
   `spawn_blocking` on the research engine) runs `illustrator/actions.rs::illustrations_list`, which also resolves the
   session's template view (`session_view_at`). No timing is logged. Add the log line of 08D §17 item 2 (document it in
   `docs/guide/05_working.md`'s log table) and measure the real cost on fixtures before choosing the fix; the outcome
   to prove: the strip is requested together with the photos, a session seen before shows its last cards at once, and
   images are preloaded.
4. **Place points** — `apps/desktop/src/features/workspace/PlacePoints.tsx` lists only the unplaced lines while any is
   unplaced (backlog note ID3), else every line; prev/next arrows show only when there are several.
5. **Compare** — `apps/desktop/src/features/settings/ComparePicker.tsx` filters `t.item_type !== itemType`; the
   comparison is stored per card (other template, other rule/set, other container; `TemplatesSection.tsx` ~:607).
   Same item type: list it first; exclude the card's own shot in the set being edited.
6. **Page view** — the right panel is `PhotoPanel.tsx` (`ContainerGrid.tsx`, `PhotoGrid.tsx`, `PhotoTile.tsx`),
   width `--photo-panel-width: 340px` in `workspace.css`. Keys in use: A, C, ⌫/Delete, arrows, Space, F, I, Esc
   (`useKeyboard.ts`), D and R (`WorkspacePage.tsx`); **G is free**. "Will be published" = the publish rules (07: Main
   photos in order; unreviewed photos excluded, N2; reuse the existing derivation the publish confirmation uses, do not
   re-implement it in the UI). Each photo is shown with its framing as it will be published (the existing outputs or
   framed thumbnails). The remembered choice: the app's existing UI-preference storage pattern (find it; settings or
   local storage), across restarts.

## Milestones (strictly sequential, one branch)
1. **`CR26_batch_and_compare`** (`depends_on: []`, corrections track): 07 amendment (selection of every unpublished
   session, ⋯ menu with Research again and Write texts again, exact queued/skipped toasts, Publish N counting only
   publishable rows) and 10G §12 rule 6 amendment (same item type in Compare).
2. **`IC4_piece_and_points`** (`depends_on: [CR26_batch_and_compare]`, illustrator track, `difficulty: high`): 08D §17
   items 1–3 (framing-based choice of the piece, tap the piece with storage and a correction run, trace step text;
   drawings with the session; Place points line list). Engine choice rules are a **Core mechanism** (unit tests on the
   real function with synthetic instance maps); Vision itself is tested only where the host allows (see Constraints).
3. **`CR27_page_view`** (`depends_on: [IC4_piece_and_points]`, corrections track): 06 §Page view.

## Constraints
- Implementers: Codex by default; the runner continues on Claude Opus if Codex runs out (owner 2026-12-08). No
  `implementer: fable`. Projection off. Ordered units ≤ 8 criteria each, a `CHECKPOINT (not approved):` commit per
  unit, one review and one fix budget per milestone, one narrative each (flow §10).
- Tests at boundaries (flow §4); no OpenAI, SerpApi, Shopify, Capture One, camera or phone in any test; fakes and
  fixtures only. The Vision test may fail inside the Codex sandbox only (environmental, not a block); a git
  `index.lock` refusal is environmental too.
- Additive schema only. Behaviour not named in E13 does not change (a session without a framing, a guide without views,
  a template without sets behave exactly as today).
- Guide (`docs/guide/`): 02 (illustrator piece choice, page view), 04 (couplings: tap ↔ framing revision; page view ↔
  publish derivation; batch actions ↔ run prerequisites), 05 (new log line). Amend `master_plan_corrections.md` and
  `master_plan_illustrator.md` contracts (dated, citing E13). Append the ids to `docs/implementation/phases_corrections.txt`
  (CR26, CR27) and `docs/implementation/phases_illustrator.txt` (IC4), each under a comment line naming E13 and this
  branch.
- Manual try-out per milestone in the owner's words, on the work Mac: tick several stopped sessions → ⋯ → Research
  again, see them queue; Compare a Sideboards shot with another Sideboards set's shot; (IC4) open T1-051226's wide
  shot drawing → the table is drawn, or tap the table and see it redrawn; open a session with drawings and see them
  appear with the photos; Place points → pick "Height" from the list and move only it; (CR27) press G in a session,
  see the two-column page grid, press G again, restart the app and see the choice kept.

## Write
- `docs/implementation/plans/CR26_batch_and_compare.md`, `plans/IC4_piece_and_points.md`, `plans/CR27_page_view.md`
  (format as `plans/IC2_guide_sets.md`, empty Review log, Tracker NOT_STARTED); amend both master plans; append to both
  phases files.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e13_plan_r1.md`: files written, each milestone in
  five plain lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e13_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
