---
plan: CR3_photos_while_checking
role: implement
round: 1
state: DONE
date: 2026-11-28
actor: opus
---

# CR3 photos while checking — implement r1

Implemented by Claude Opus. The runner moved CR3 from Codex to Opus, and the prompt template's `actor: codex` was
replaced by `opus`. Gate: the intention is RATIFIED, `CR2_search_window` is APPROVED and CR3 was NOT_STARTED. A cut
session had left uncommitted Unit 1 edits. I kept and finished them: `FormDialog.tsx`, `MediaColumn.tsx`,
`LargePhoto.tsx`, `photoNumbers.ts` and the a12 test.

## What was built

- **The form's photos (A35 (4)).** Every photo in the Details form's photo column carries a small number:
  - Main and unreviewed photos are numbered 1…n.
  - Condition photos are numbered C1…Cn.
  - These are the same numbers the AI is given.

  A click opens the photo **large**:
  - It runs from the window's left edge to the fields' left edge, over the dialog's full height. The fields keep their
    place and size.
  - It uses the shared trackpad zoom.
  - Previous and Next step through Main, then unreviewed, then Condition, and stop at the ends.
  - Close and Esc shut it. A second Esc closes the form as before.

  Clicking another thumbnail shows that photo. A right-click offers **View larger** and **Search this photo**. The hover
  "Search" pill is gone.
- **Photo mentions (A35 (5)).** Every model call that lists photos now gives each photo its form label. Each stage's
  instructions, plus Decide and the writer, ask for `[photo <label>]`. Every model text we store goes through
  `map_mentions` and is saved as `[[photo:<id>]]`:
  - Decide reasons
  - Observe and Condition note texts
  - the Labels transcription
  - writer findings and questions

  Our own step texts write the token directly, so "Read the marking on photo 1234" becomes a token. Old step texts are
  converted when the status is read. A condition observation keeps its `photo_id`, and the writer sees it as
  `[photo C2]`. `INSTRUCTIONS_VERSION` is now 4.
- **Where a value came from (A35 (6)).** Photo reads (Observe with photos, and Condition) name the photos that show
  them. Each decision records its evidence through `evidence_of`: photos, a label in a photo, listings, or Ask AI's
  selected page. The evidence is stored in `attribute_values.ai_evidence` and is written and cleared exactly where
  `ai_reason` is. Keep previous restores it, and a person's edit clears it. The Decide call receives each field's
  evidence with photo labels, plus the EK3 rule: never explain a photo value as a web finding. MC-A4's values and
  confidence levels are unchanged.
- **On screen.** Each mention is a chip with the photo's current number. Hovering a chip shows the photo in a card with
  the shared zoom. A photo that has left the form reads "a removed photo". Chips appear in:
  - AI reasons, in the popover and in the AI review tab
  - research steps
  - "What research saw"
  - writer findings and questions, in the panel and in the review tab's writer block

  The popover and the review tab entry lead with the evidence line: "From photos 2 C1", "From the label in photo C1",
  "From 3 listings" or "From the page you selected". For a value read from photos, the agreeing listings sit behind
  **also on 3 listings**.

## Tests → criterion rows

- **C1(a–b):** `features/form/__tests__/cr3_core.test.ts` (`cr3_c1a`, `cr3_c1b`).
- **C2(a–f), C3(a–b), C4(a):** `features/form/__tests__/cr3_form_photos.test.tsx`, one test per row. They render
  `FormDialog` with mocked services and fixture F (`cr3_fixture.ts`).
- **C5(a):** `crates/core/src/mechanisms/photo_numbers.rs` (`cr3_c5a_…`, the same fixture F).
- **C5(b–c):** `crates/research/src/rules/mentions.rs` (`cr3_c5b_…`, `cr3_c5c_…`).
- **C6(a–f), C7(a–b):** `crates/research/tests/engine/cr3_mentions.rs`. These run on the harness with fixture F's
  structure, so the photo ids are the store's. They read the recorded requests (`h.calls(run)`), stored steps and
  rows, `ResearchApi::status`, `assemble`, the writer request and `writer_findings`/`WriterApi::status`. C7(b) starts a
  run through the queue and reads its live snapshot.
- **C8(a–i):** `crates/research/src/rules/evidence.rs`. Each row runs the real `decide_*` and checks both
  `evidence_of` and `Decision.evidence`.
- **C9(a–f), C11(a–b):** `crates/research/tests/engine/cr3_evidence.rs`.
- **C10(a–d):** `crates/testkit/tests/suite/research/cr3_evidence_seam.rs`. It goes through the wired
  `TestApp::with_research()`, `form_get`, `keep_previous`, `set_value` and a re-opened store.
- **C12(a–d), C13(a–e):** `features/form/__tests__/cr3_mentions_ui.test.tsx`.
- **C14(a–g):** `features/form/__tests__/cr3_evidence_ui.test.tsx`, which shares setup through
  `cr3_ui_fixtures.tsx`.

## Assumptions

1. The "labels at the run's start" are read when a run's execution starts (`stages::execute`). A run resumed after a
   restart reads them again at the resume.
2. A condition observation's photo text is now its PN1 label, `[photo C<n>]` (Condition by position). It used to be
   "condition photo n", the index among the damage report's selected photos. A photo excluded from the report still
   reads "photo no longer in the condition photos" and stays out of the writer input.
3. The writer receives stored tokens back as `[photo <label>]` in observation texts and `research_saw`. A helper,
   `rules::mentions::for_model`, does this; it is not in the registry. A photo without a label becomes "a photo".
4. The Labels stage's transcription is also a stored model text, so it goes through `map_mentions`.
5. `MENTION_RULE` is added to the writer instructions after the switch sentences and before the examples, so it also
   shows in "Preview what is sent".
6. The label of a photo missing at call time is `null` in that call (a delegated choice). Photos that are sent always
   have one.
7. Lowering a suggestion ("No longer supported") keeps its `ai_evidence`, because the value stays the same and only the
   reason changes.
8. Writer texts, the derived condition grade and the legacy core `ai_suggest` record no evidence.
9. The large view is a `role="region"` portalled to `<body>` with `pointer-events: auto`, because the modal form turns
   pointer events off outside itself. It shows the adjusted preview, else the original turned upright, else the
   thumbnail. It stays open across step tabs. In Customize mode it keeps its last measured place.
10. Evidence chips are sorted in form order. For `photos` and `label_photo` values, the regular source list is hidden
    behind "also on n listings". For `listings` and `selected_page` values, the sources stay listed as before.
11. The chip is a small pill with an image icon and the number, and its accessible name is "Photo <n>". The hover card
    is 400 px wide with a 300 px photo.
12. C9 uses the harness's woods multi-choice field ("Teak") for the visible rows, since the harness has no integer
    visible field. C9(b)'s "sure, listings low" row uses one untrusted `similar` listing.
13. C10(b) builds the prior directly in the store. Under HA1 no product path makes a reviewed AI row the prior of a
    research suggestion; the restore path itself is the real `keep_previous`.
14. `AttributeValueDto.ai_evidence` is left out of the JSON when absent, so it is optional in TypeScript. Absent means
    "no evidence", the same as before.

## Deviations

These follow the perimeter rule of master_plan_corrections §3:

- **U1:**
  - `features/search/__tests__/a12_search_window.test.tsx`: Search this photo moved to the right-click menu (A35 (4)).
  - `cr3_fixture.ts`: a new shared test fixture.
- **U2:**
  - `StepView` is built in `crates/research/src/runs.rs`, so `legacy_step_text` is applied there and `api_impl.rs` is
    unchanged.
  - `writer/api.rs` is unchanged: `FindingView.text` is the stored text, which is already mapped.
  - `apps/desktop/src-tauri/src/commands/writer.rs` and `services/bindings.ts`: `ObservationDto.photo_id`, needed for
    U4's chip.
  - `w1_product_note.test.tsx` fixture: `photo_id: null`.
  - The step detail "marking photo n ignored" now reads "marking index n ignored", because PM1 forbids naming a photo by
    its call index.
  - Earlier tests changed for the declared changes:
    - `engine/photo_look.rs`: labels in Observe photos, the marking text, version 4.
    - `engine/stages.rs`: the fingerprint's version is 4.
    - `engine/w1_note.rs`: the instruction ending, version 4, Condition photo labels, `[photo C1]`/`[photo C3]`.
- **U3:**
  - A `Value { … }` initialiser gained `ai_evidence: None` in each of these files (the compiler requires it):
    - `crates/core/src/services/attributes.rs` (Keep previous restores `review.ai_evidence`)
    - `crates/core/src/mechanisms/publish_partition.rs`
    - `crates/research/src/rules/write_table.rs`
    - `crates/research/src/writer/{note.rs, writes.rs}`
    - `crates/testkit/src/test_app.rs`
    - the engine tests `a24_deliberate_write.rs`, `stages.rs`, `w1_note.rs`, `w2_writer_run.rs`,
      `w2_writer_writes.rs`, `writes.rs`
    - the suite tests `p14_publish_update.rs`, `research/{r2_foundation, r5_feedback_and_undo, r5_publish_hold,
      w1_note_seam, w3_title, w5_carried, w5_seo_publish}.rs`
  - `crates/core/src/services/history.rs` and `crates/research/src/writes.rs`: `#[allow(clippy::large_enum_variant)]`
    on `FieldState` and `WriteOutcome`. The larger `Value` tripped the lint.
  - `writes::suggest_with_evidence_in` was added; `suggest`/`suggest_in` keep their signatures and pass no evidence.
  - `crates/research/src/domain.rs`: `PhotoRead` gained `photo_ids` and `from_label`.
  - `adapters/openai/schema.rs`: the tests `w1_c1a`/`w1_c1b` now also check the read's `photos`.
  - `engine/adapter_openai.rs` (`a15_c6a`) and `engine/photo_look.rs` (`a26_c7a`): their derived replies gained
    `"photos"`, now required by the strict schema.
  - `crates/testkit/tests/suite/p01_storage_identity.rs`: the exact `attribute_values` column list gained
    `ai_evidence`. This was found and fixed at the closing gate.
- **U4:**
  - `features/form/WriterBlock.tsx`: the review tab's writer questions and notes show chips too.
  - `features/form/LargePhoto.tsx`: `PhotoPreviewImage` moved to `components/photo/PhotoPeek.tsx`.
  - `cr3_ui_fixtures.tsx`: a new test helper.
  - `w1_product_note.test.tsx`: the "condition photo 1" assertion became the chip "C1". This change was listed in the
    plan.

## Files changed

- **U1:**
  - `apps/desktop/src/features/form/{photoNumbers.ts, LargePhoto.tsx, MediaColumn.tsx, FormDialog.tsx}`
  - `apps/desktop/src/features/form/__tests__/{cr3_fixture.ts, cr3_core.test.ts, cr3_form_photos.test.tsx}`
  - `apps/desktop/src/features/search/__tests__/a12_search_window.test.tsx`
  - `docs/guide/01_product.md`, `docs/guide/04_change_impact.md`
- **U2:**
  - `crates/core/src/mechanisms/{photo_numbers.rs, mod.rs}`
  - `crates/research/src/rules/{mentions.rs, mod.rs}`
  - `crates/research/src/{stages.rs, decide.rs, runs.rs, config.rs}`
  - `crates/research/src/writer/{note.rs, input.rs, run.rs}`
  - `crates/research/tests/engine/{cr3_mentions.rs, main.rs, photo_look.rs, stages.rs, w1_note.rs}`
  - `apps/desktop/src-tauri/src/commands/writer.rs`, `apps/desktop/src/services/bindings.ts`
  - `apps/desktop/src/features/form/__tests__/w1_product_note.test.tsx`
  - `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`
- **U3:**
  - `crates/core/src/domain/attribute.rs`
  - `crates/core/src/services/{attributes.rs, history.rs}`
  - `crates/core/src/mechanisms/publish_partition.rs`
  - `crates/infra/src/sqlite/{ensure.rs, store.rs}`
  - `crates/research/src/rules/{evidence.rs, mod.rs, confidence.rs, write_table.rs}`
  - `crates/research/src/{decide.rs, stages.rs, writes.rs, browse.rs, domain.rs, adapters/openai/schema.rs}`
  - `crates/research/src/writer/{note.rs, writes.rs}`
  - `crates/research/tests/engine/{cr3_evidence.rs, main.rs, a24_deliberate_write.rs, adapter_openai.rs,
    photo_look.rs, stages.rs, w1_note.rs, w2_writer_run.rs, w2_writer_writes.rs, writes.rs}`
  - `crates/testkit/src/test_app.rs`
  - `crates/testkit/tests/suite/p14_publish_update.rs`
  - `crates/testkit/tests/suite/research/{cr3_evidence_seam.rs, mod.rs, r2_foundation.rs, r5_feedback_and_undo.rs,
    r5_publish_hold.rs, w1_note_seam.rs, w3_title.rs, w5_carried.rs, w5_seo_publish.rs}`
  - `apps/desktop/src-tauri/src/commands/attributes.rs`, `apps/desktop/src/services/bindings.ts`
  - `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`
- **U4:**
  - `apps/desktop/src/components/photo/{PhotoMention.tsx, PhotoPeek.tsx}`
  - `apps/desktop/src/features/form/{FormPhotos.tsx, EvidenceLine.tsx, AiPopover.tsx, AiReviewTab.tsx,
    ResearchPanel.tsx, ProductNote.tsx, WriterPanel.tsx, WriterBlock.tsx, FormDialog.tsx, LargePhoto.tsx}`
  - `apps/desktop/src/features/form/__tests__/{cr3_mentions_ui.test.tsx, cr3_evidence_ui.test.tsx,
    cr3_ui_fixtures.tsx, w1_product_note.test.tsx}`
  - `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`
- **Closing:**
  - `crates/testkit/tests/suite/p01_storage_identity.rs`
  - `docs/implementation/plans/CR3_photos_while_checking.md` (Tracker line, Review log)
  - this handoff

The only tool-recorded state is the generated `services/bindings.ts`. There is no archgraph and no mutation ledger
(flow.md §4).

## Checkpoint SHA

In order: U1 `87ffd546` · U2 `3fd5f066` · U3 `30b11edc` · U4 `3d48032d` · closing commit (p01 column list, plan
Tracker and Review log, this handoff). Its SHA is reported in the final message.

## Stamp

Unit test commands, run after each unit, all green:
- **U1:** `npx vitest run src/features/form` plus the a12 file: 22 files, 139 tests. Typecheck clean.
- **U2:**
  - `cargo test -p psm-core --lib photo_numbers::`: 2
  - `cargo test -p psm-research --lib rules::mentions`: 6
  - `cargo test -p psm-research --test engine cr3_mentions::`: 8
  - `cargo test -p psm-research`: 279 lib + 357 engine
  - clippy for `psm-research`: clean
- **U3:**
  - `cargo test -p psm-research --lib rules::`: 183
  - `cargo test -p psm-research --test engine cr3_evidence::`: 8
  - full `psm-research`: 288 + 365
  - `psm-research-tool`: 30
  - `cargo test -p psm-testkit --test suite research::cr3_evidence_seam::`: 4
  - `cargo test -p psm-desktop export_bindings`: green
  - clippy for `psm-research`: clean
- **U4:** `npx vitest run src/features/form src/components src/features/search src/features/sessions`: 47 files,
  280 tests. Typecheck clean.

Closing gate, run once, one command at a time:
1. `cd apps/desktop && npm run build`: built.
2. `cargo test --workspace`: one failure, `p01_storage_identity::c1a_open_creates_all_domain_columns` (an exact column
   list, now including the new column). After the fix, `cargo test -p psm-testkit --test suite p01_storage_identity::`
   passed 20/20 and `cargo test --workspace --doc` passed. The suite is the last test binary. Every other binary was
   green in the gate run: core 192, desktop 133, infra 20, integrations 154, research 288 + 365, tool 30, suite 1683/1684.
3. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
4. `cargo fmt --all -- --check`: clean.
5. `tools/sidecar/build.sh --stub --test`: 2/2.
6. `npm run typecheck`: clean.
7. `npm test`: 176 files, 1319 tests passed.

No pre-existing failures.

## Manual try-out

On this Mac, run `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev`, or use the built
app with real data:

1. **The photo numbers.** Open a researched session's form. The photos on the left show small numbers (1, 2, …;
   C1, C2, …).
2. **The large view.** Click a photo. It opens large on the left while the fields stay where they were. Pinch to zoom
   and move with two fingers. The arrows step through the other photos and stop at the ends. Esc closes the large photo,
   and a second Esc closes the form.
3. **The right-click menu.** Right-click a photo to see **View larger** and **Search this photo**.
4. **Where a value came from.** Run research again (Research → Run again; the version bump means nothing is reused).
   Open a suggestion's AI popover. It starts with where the value came from, for example "From photos 2 3" or
   "From 3 listings". **also on n listings** shows the shop links. For a value read from photos, the reason should talk
   about the photos.
5. **The chip preview.** Hover a photo number in a reason, a research step, "What research saw" or a writer question.
   The photo appears beside the text, and you can pinch to look closer. Steps from earlier runs show chips too, instead
   of "photo 1234".

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
