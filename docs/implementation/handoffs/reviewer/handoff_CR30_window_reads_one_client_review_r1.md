---
plan: CR30_window_reads_one_client
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-09
actor: opus
---

# CR30 — The window reads one client · review r1

CHANGES_REQUESTED. One B1, in the template editor. The other 38 rows hold at their boundaries, and the checks are
green. Four notes went to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** The plan's Tracker line said IMPLEMENTED. The checkpoints `b20614a4` (U1), `b7afa6ae` (U2), `8033ebbb` (U3),
  `9f1fbffe` (U4) and the close commit `87dd7d25` all exist.
- **Perimeter.** `git diff --stat b20614a4^ 9f1fbffe` lists exactly the handoff's 82 declared paths: code, new and
  re-derived tests, and guides 02, 04 and 05. Nothing is extra or missing. The close commit holds only the handoff and
  the plan.
- **Checks (plan Review mode), run once on clean `da1558b6`:** `npx vitest run src/lib src/features` passed all
  217 files / 1446 tests, and `npm run typecheck` was clean. The implementer's full-suite stamp stands; no Rust
  changed.
- **Criterion rows.** I read each row's production code and its test:
  - **C1–C4:** one sessions list for the panel and the picker, one more read at `session_rev`, the header's row from
    the kept row, one active-session read and its write on switch, one camera status pushed to both parts, one
    take-back read, the page view kept and re-read at the revision, and the conflicts from the kept view.
  - **C5–C8:** conversations kept and read again before the panel reopens, Pricing settings read once, the Labels box
    page kept, one summary read for five changes (leading plus trailing throttle in the bridge), IA8 on publish
    activity, the preview kept and then read, and spending read when shown again.
  - **C9–C12:** Settings kept, Storage's save answer kept, Health kept and then refreshed, one template list, the
    editor's shown template holding the pending container (C10(b)), the template write making a kept session read its
    template view (C10(c)), the search window's saved pages, definitions and stock places read once, and `usePageData`
    gone.
  - **C13–C14:** the guard over the repository and planted sources.
  - Each test observes the outcome at the row's boundary and would fail on a wrong one. For example, C10(c) relies on
    `templateWritten()`: without it the kept template view is used and `getTemplateView` is called 0 times.
- **Read guard (QC8).** `readGuard.ts` parses with the TS compiler API. It catches named, aliased and namespace
  imports, `import()` calls and `commands` from `bindings`, and it skips type-only imports. Allow-list entries with no
  reason or no matching import are findings. The READ class is QC8's list verbatim plus `writerNote` (a read the list
  missed; declared). Both `ALLOW` reasons are true:
  - ComposeMode reads the incoming framing as the input of a framing save.
  - `illustrationsCache` is the drawings key's own loader, and its answer goes to `qk.drawings(s)`.
- **No notice became a key.** These stay at their consumers with a comment: capture-not-taken, arrival toasts, file
  drop, bring back's progress, export progress, the Edit menu, search events, open-AI-review and the phone follow.
- **Bridge (QC3).** The entries match the table. `history_changed` and `camera_fingerprint_pending` write their
  payload instead of refetching. Both messages carry the whole answer, so the outcome is the same (declared deviation).
- **KS5.** No write takes a kept answer as its input, except where the plan asks for it. The plan row C4(c) explicitly
  makes `ConflictList` take the session's item from the kept view.
- **H1–H8.** All hold. The change is frontend-only and adds no write to a platform, no pixel work and no Rust.
- **Assumptions.** None contradicts the intention. They are listed in plain words for the owner's narrative at
  approval.

## Findings

### CR30-R1-B1 — a template write's answer is kept under the wrong item type · B1 · route: production
- **What is wrong.** `apps/desktop/src/features/settings/TemplatesSection.tsx` writes each template write's answer to
  `qk.template(itemTypeRef.current)`, both in the lane's `send` and in `storeTemplate` (create, add photos, delete).
  That is the item type picked *when the answer arrives*, not the template's own `item_type`. The item type picker is
  never disabled while a write runs.
- **Evidence.** A scratch probe (test only, deleted after the run) mounted `TemplatesSection`:
  1. Picked Armchairs (2 containers), pressed "Add container" with `addContainer` pending, switched to Tables, and
     let the answer arrive.
  2. Result: `qk.template('Tables')` held the Armchairs template (3 containers), `qk.template('Armchairs')` still held
     2, and the editor showed Armchairs' cards with Tables picked.
  3. Picking Armchairs and then Tables again still showed Armchairs' cards under Tables and never showed the added
     container. `getTemplate` was not called again, because `keptOrRead` returns the kept answer.

  This lasts for the life of the window. Dimensions and the Compare picker read the same keys. Before CR30, picking a
  type again always read it fresh, so the cached mix-up is new.
- **Authority.** `master_plan_corrections.md` §5 QC2 ("a key holds exactly the read's arguments that change its
  answer"); book 11 rule 7 ("All of the window's data, one understanding"); plan U3 task 2 (QC7: "the answer … is
  written with `setQueryData`" to *its* key).
- **Correction.**
  - Key every answered template by its own `item_type`: the answer's in `send` and `storeTemplate`, and for a delete
    the deleted template's type.
  - Let the editor take an answer as its shown template only when that type is still the one picked.
  - Add one boundary test: an add answered after switching types leaves each type's kept template its own.
- **Files the fix may touch.** `apps/desktop/src/features/settings/TemplatesSection.tsx`;
  `apps/desktop/src/features/settings/__tests__/cr30_settings_templates_health.test.tsx`.

## Notes written to backlog
`docs/implementation/backlog_corrections/CR30_window_reads_one_client.md` (the plan's notes file):
1. The header's one-session research pill still listens for itself and is not kept current while away (pre-existing,
   CR29).
2. The read guard does not see `export … from '@/services/…'` re-exports.
3. CR29's covers note is still open; CR29's header-row note is resolved by CR30.
4. C1(c) and C9(b) were read as the handoff declares; lesson for plans: name the command a row's input runs.

## Lessons for the plans
- A key built from UI state (here the picked item type) is wrong as soon as the answer can outlive the state. When a
  plan says "a write's answer is written to its key", it should name where the key's arguments come from: the answer,
  or the request.

## Mutation-probe declaration
No production file was touched. One scratch test file,
`apps/desktop/src/features/settings/__tests__/zz_cr30_review_probe.test.tsx`, was created, run twice and deleted.
`git status` was clean afterwards, before this handoff was written. No database or app state was involved.

## Write perimeter
- `docs/implementation/plans/CR30_window_reads_one_client.md` (Tracker line, Review log entry)
- `docs/implementation/backlog_corrections/CR30_window_reads_one_client.md` (new)
- this handoff

No commits made (the runner commits these).
