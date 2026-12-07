---
plan: CR3_photos_while_checking
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-28
actor: opus
---
# Handoff: CR3_photos_while_checking, review r1

**Verdict: APPROVED_WITH_NOTES.** All four units do what A35 (4), (5), (6) and the contracts PN, PM and EK ask, at
the boundaries the user and the model calls can observe. Every one of the 59 rows has a test at its boundary that would
fail on a wrong outcome. All review-mode checks are green and H1–H8 hold. There are no blocking findings. Six notes went
to the milestone backlog. One of them carries weight (the model is not told what a read's `photos` numbers are). The
tracker is set to APPROVED and the narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The tracker line read `IMPLEMENTED (2026-11-28, opus)`.
- These checkpoints exist in `git log`: `87ffd546` (U1), `3fd5f066` (U2), `30b11edc` (U3), `3d48032d` (U4) and the
  closing commit `601f6732`.
- The tree was clean at HEAD `1c2761cc` (the runner's review-prompt commit).
- Gate passed.

## Verified correct

**Perimeter.** I read the units in order with `git show --stat` on each checkpoint and on the closing commit. For each
unit, the committed paths equal the handoff's Files changed. Every path outside a unit's plan list is disclosed under
Deviations and allowed by `master_plan_corrections.md` §3:
- `Value { … }` initialisers across the crates
- `runs.rs` (`StepView` is built there)
- `domain.rs` (`PhotoRead`)
- `commands/writer.rs` and `bindings.ts` (`ObservationDto.photo_id`)
- `WriterBlock.tsx`
- `history.rs` and `writes.rs` (`large_enum_variant` allows)
- the `p01` column list

I read the diffs of the changed earlier tests. They are exactly the declared changes:
- instruction version 3 → 4
- labels in the Observe photos
- `"photos"` in scripted reads
- `ai_evidence: None` lines
- the a12 test reaching Search through the right-click menu
- the `w1_product_note` chip
- "marking index n"

Nothing else about behaviour changed in them.

**Checks (Review mode, run once, one command at a time).** All green:

| Check | Result |
|---|---|
| `cargo test -p psm-core --lib photo_numbers::` | 2/2 |
| `cargo test -p psm-research --lib rules::` | 183/183 |
| `cargo test -p psm-research --test engine -- cr3_mentions:: cr3_evidence::` | 16/16 |
| `cargo test -p psm-testkit --test suite research::cr3_evidence_seam::` | 4/4 |
| `npx vitest run src/features/form src/components` | 155/155 |
| `npm run typecheck` | clean |

The implementer's closing-gate stamp stands: full workspace, clippy, fmt, sidecar stub and `npm test` 1319. Nothing
here contradicts it.

**By reading, per unit:**

**U1: the form's photos (C1–C4).**
- **Numbers.** `photoNumbers` (TS) and `form_labels` (Rust) both apply PN1 to the same fixture F with the same sort
  keys (position or capture time, nulls last, ties by id). The TS version reuses `displayOrder`.
- **Large view.** `LargePhoto` is a portal to `<body>` with `position: fixed`:
  - It is measured from the fields section's left edge and the dialog content's top and bottom, at open and on
    `resize`. It is never inside the fields section, and the section keeps its DOM node and class.
  - Previous and Next walk `displaySequence` and are disabled at the ends.
  - `FormDialog.onEscapeKeyDown` closes the view before the form. The form's own close path also clears it.
- **Right-click menu.** It has exactly View larger and Search this photo, and Search calls
  `openSearchWindow(session, photo)`. The hover "Search" pill is gone.
- **Tests.** C2(a)–(f), C3(a)–(b) and C4(a) each observe the row's outcome in the rendered `FormDialog`, and C4 uses
  stubbed rects with the row's exact numbers. C2(f) would pass even without the dialog's guard, because radix treats a
  portal child as inside. The outcome is still correct; see the note.

**U2: labels and mentions (C5–C7).**
- **Labels in calls.** Observe, Condition and Labels send `label` beside `index`. Each call's table is built from the
  photos it sent (`table_of`). Decide and the writer use the session table (`session_table`), as PM2 says.
- **Mapping.** `map_mentions` follows PM3: one space, brackets required, any case, unknown labels become "a photo",
  existing tokens are left alone. It runs on:
  - Decide reasons
  - Observe and Condition note texts
  - the Labels transcription
  - writer findings and questions (`candidates` covers both)
- **Our own texts.** Step texts write `token(id)`. `legacy_step_text` runs on summary and detail when `StepView` is
  built (`runs.rs`).
- **Writer input.** `Observation.photo_id` is kept, and the writer input names the photo `[photo C<n>]` through
  `for_model`.
- **Rule and version.** `MENTION_RULE` is in all five instruction sets, and `INSTRUCTIONS_VERSION` is 4.
- **PM1 check.** C6(b) checks every stored step of a full run against `photo <digit>`. I found no other stored text
  that names a photo by id or index (grep of `format!` strings in the research crate).

**U3: the evidence kind (C8–C11).**
- **`evidence_of`.** It is EK2's table line by line:
  - visible: read → `photos`, or `label_photo` for the label fallback; no read → `listings`
  - attribution: distinct photos of the label items stating the written value, in label order, else `listings`
  - measured → `listings`
  - condition → the read's photos
  - derived or never written → none
- **Decisions.** Every `decide_*` sets `Decision.evidence` without touching value or confidence. C9(b) runs the five
  other visible MC-A4 rows end to end with unchanged levels.
- **Indexes.** `reads()` maps indexes through the photos actually sent and drops anything out of range (C9(e)).
- **Storage.** `ai_evidence` is:
  - added by `ensure_research_columns` (idempotent, C10(d))
  - read and written by the store, and part of `same_content`
  - snapshotted in `PriorReview` and restored by `keep_previous` (C10(b))
  - `None` on every human or default write (C10(c))
  - `selected_page` for an Ask AI suggestion (C9(f))
- **Lowering.** "No longer supported" keeps the evidence (assumption 7). The reason is rewritten, not cleared, and the
  value is unchanged, so this is consistent with "written and cleared where `ai_reason` is".
- **Decide input.** It carries `evidence {kind, photos: [labels]}` and the EK3 sentence verbatim (C11).

**U4: the screen (C12–C14).**
- **Chips.** `MentionText`/`PhotoChip` show the current PN1 label from `FormPhotosProvider` (wrapped around the whole
  `FormBody`, so all five places get it), or "a removed photo". A chip never shows the id.
- **Hover card.** `PhotoPeek` is a HoverCard (350/80 ms, right, 400 px) with `ZoomablePhoto`. Its wheel listener sits
  on the element, so the dialog's scroll lock does not stop zooming.
- **Evidence line.** `EvidenceLine` texts are EK4's exactly. It leads both the popover and the review entry, and
  "also on n listings" shows the `ResearchLink`s. The ordinary source list is hidden for photo values only.
- **Tests.** Every row's test observes the rendered text and chips.

**Assumptions.** I read all 14. None contradicts A35, the book chapters it amends, or §5. They are reported to the
owner in plain words in the narrative.

**Hard constraints.**
- H1: nothing is written to Shopify.
- H2/H3: no RAW is touched and there is no new pixel work (previews are shown as they are).
- H4: the `ensure` step is idempotent, and `map_mentions` is idempotent on tokens.
- H7: `AiEvidence` and photo numbers are generic core vocabulary.
- H8: the logic is in the research and core services; the DTO is a thin mapping.
- Tests use fakes only, and there are no secrets.

## Findings
None blocking. No should-fix under flow.md §5 (only B1–B4 block; everything else is a note).

## Notes written to backlog
All are in `docs/implementation/backlog_corrections/CR3_photos_while_checking.md`:
1. **The model is never told what a read's `photos` holds (the note with weight).**
   - `OBSERVE`/`CONDITION` were not changed and the schema property has no description. Meanwhile `MENTION_RULE`
     tells the same model to name photos by label.
   - Index ≠ label in ordinary runs (C6(a): index 3 is label "4"). A model answering labels would store wrong photo
     ids in `ai_evidence` without any visible error.
   - Fix: one sentence in each instruction plus `INSTRUCTIONS_VERSION` 5. Route: production, small.
   - It is not B1: EK1 specifies the schema and the mapping, and both are implemented as written. The risk lies in a
     prompt text no row pins.
2. The large view's buttons cannot be reached with Tab (it sits outside the dialog's focus trap). Esc works.
3. A photo that leaves the form while it is shown large swallows one Esc (`largePhotoId` is not cleared).
4. The dialog's outside-pointer guards are redundant (radix already treats portal children as inside). Harmless.
5. Photo labels are re-read when a run resumes after a restart, while PM2 says "at the run's start". Stored mentions
   stay correct; this is wording only.
6. A visible step text changed: "marking photo n ignored" became "marking index n ignored". Cosmetic.

## Lessons for the plans
- A schema field the model fills (EK1 `photos`) needs its meaning in the instruction text, not only in the contract.
  This matters most when another rule in the same prompt (`MENTION_RULE`) uses a different numbering for the same
  photos. A criterion row can pin "the instructions say `photos` are indexes" (the request log shows it), as C7(a)
  pins `MENTION_RULE`.
- When a row asks that the form "stays open" on a pointer event inside a portal (C2(f)), the plan should say whether
  the portal is a React child of the dialog. If it is, radix already protects it and the row cannot tell a guard from
  none.

## Write perimeter (this session)
- `docs/implementation/plans/CR3_photos_while_checking.md`: the Tracker line, and one Review log entry appended
- `docs/implementation/backlog_corrections/CR3_photos_while_checking.md` (new)
- `docs/implementation/narratives/CR3_photos_while_checking.md` (new)
- this handoff

No production or test code was edited. No probes were applied, and no database or state was touched. Nothing was
committed; the runner commits these files.
