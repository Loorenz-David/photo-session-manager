---
phase: CR3_photos_while_checking
title: Look at the photos while checking the form — a click opens a photo large beside the fields (the fields keep their place and size) with the shared trackpad zoom, Search this photo moves to the right-click menu, the form's photos carry the numbers the AI uses; every photo the AI mentions is a chip with that number and a hover preview; and each research value says what evidence it rests on (photos first, agreeing listings second), with the reason written knowing it
difficulty: high
projection: no
depends_on: [CR2_search_window]
blocked_on: none
---
# CR3 — Photos while checking (changelog A35 (4), (5), (6))

**Tracker:** APPROVED (2026-11-28, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the four unit checkpoints plus the closing commit, all paths declared (deviations disclosed); review-mode checks green; all 59 rows have a boundary test that fails on a wrong outcome; MC-A4 levels unchanged; H1–H8 hold; 6 backlog notes (one with weight: the Observe/Condition instructions never say a read's `photos` are indexes).

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **A35** corrections (4), (5), (6):
(U1) the form's photos: numbers (Main 1…n, Condition C1…Cn), a large view beside the fields with the shared zoom, the
right-click menu (View larger, Search this photo) (PN, A35 (4)).
(U2) research and the writer give photos their numbers in every call and store every mention as the real photo
(PM1–PM4); old step texts are shown without internal ids.
(U3) each research value records its evidence kind and photos; the reason is written knowing it (EK1–EK3).
(U4) the screen: mentions as chips with a hover preview, the evidence line leading the popover and the AI review tab
(PM5, EK4).
**Not here:** value or confidence rules (MC-A4 unchanged: the evidence kind never changes a written value or level);
the export of research files; the search window (CR2); the writer's own texts (titles, descriptions) never mention
photos and are untouched.

**Cut session (orchestrator, 2026-11-28 18:07):** the first implement session started Unit 1 and was cut by Codex's
usage limit after two minutes, leaving **uncommitted edits** (`FormDialog.tsx`, `MediaColumn.tsx`, the a12 search test,
new `LargePhoto.tsx`, `photoNumbers.ts`). Read `git diff` and `git status` first: keep what serves Unit 1, finish it.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `CR3·C<n>(<row>)`; tests named after their row (`cr3_c6d_<slug>`). Open details:
A35 first, then `master_plan_corrections.md` §5 and §6, then the smallest option; recorded under **Assumptions**.
Reviewer notes: `docs/implementation/backlog_corrections/CR3_photos_while_checking.md`. Implementer: the runner default
(Codex), effort high (`difficulty: high`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The form's photos: numbers, large view, right-click menu (PN1, A35 (4)) | 4 | 11 | yes (TypeScript, guide) |
| U2 | Photo labels in every call; mentions stored as photos (PN1 Rust, PM1–PM4) | 3 | 11 | yes (Rust, guide) |
| U3 | The evidence kind: reads name their photos, derivation, storage, the Decide input (EK1–EK3) | 4 | 21 | yes (Rust, guide) |
| U4 | Chips with a hover preview; the evidence line (PM5, EK4) | 3 | 16 | yes (TypeScript, guide) |
| **Total** | | **14** | **59** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_corrections.md` §3, §4.3, **§5 ZM1, PN, PM, EK**, §6, §8,
§9 · changelog A35 (4), (5), (6) and the owner's screenshot described there · book `08A` §7–§9 (the A35 paragraph and
"Amended (changelog A35 (6))"), `08B` **MC-A4** (with its A35 amendment), MC-A7 (units and fingerprints), MC-A12
(writes, Keep previous), `08C` §11 (the writer block), `05A` MC-5 (display order) · plans `CR2_search_window.md` U2 (the
shared zoom this milestone reuses) · guide `02_architecture.md` §Research (A run, step by step; Storage),
`03_rules_and_principles.md` (research hard rules).

## What planning found (the causes; each unit fixes its own)
- **(4)** `features/form/MediaColumn.tsx` (300 px column, `FormDialog.tsx:455–457`): a click opens the search window,
  a hover pill says "Search"; thumbnails carry no number. The dialog is `w-[min(1120px,96vw)]` centred
  (`FormDialog.tsx:151`), so a large view inside it would take the fields' width; shadcn's `DialogContent` is centred by a
  CSS transform, so a `position: fixed` child is placed relative to the dialog, not the window, and a click outside
  `DialogContent` closes the dialog (radix "pointer down outside"). Context-menu precedent:
  `features/workspace/PhotoMenu.tsx:66–89` (`PhotoContextMenu`, radix ContextMenu).
- **(5)** Values carry no photo reference (`crates/core/src/domain/attribute.rs:206–220`). Steps carry `photo_ids`
  (`crates/research/src/api.rs:16–28`) that the UI never reads. `stages.rs:1329` writes "Read the marking on photo
  {photo.id}" and the Observe step detail "photo {id}: <removed>" (`stages.rs` ~930): the internal id the owner saw.
  Observe and Condition number photos 1… per call (`stages.rs:47–54, 871–874`; the model answers `marking_photos` and a
  Condition note's `photo` by that index). The Decide prompt (`stages.rs:68`, input `decide.rs:244–255`) has no photos
  at all. Product-note observations name "condition photo n" as text (`writer/note.rs:185, 417–419`); writer findings and
  questions have no photo field (`writer/api.rs:62–75`; the writer sees no image, HW4). Hover card precedent:
  `features/sessions/HoverPreview.tsx` (shadcn HoverCard, `openDelay` 350, `closeDelay` 80).
- **(6)** `decide_visible` (`rules/confidence.rs:286–332`) writes the photo read and attaches agreeing listings as
  `sources`; the reason call receives key, label, value, confidence, sources, others — not where the value came from — so
  it explains a photo read as a web finding (the owner's screenshot: "Extension Quantity · 2 … suggested by the
  references to two pull-out leaves"). Photo reads have no photo (`adapters/openai/schema.rs` `photo_read` = `{value,
  sure}`), so "which photos" does not exist yet; a visible read may also come from a label statement
  (`decide.rs` `Evidence::photo_read` fallback), and a label item keeps its `photo_id` (`decide.rs:143–153`).
  `Provenance` has no evidence (`attribute.rs:107–114`); AI writes: `writes.rs:155–224`.

## Shared for all units
- **UI boundary:** `FormDialog` (or the component a row names) rendered with `@/services/*` mocked, as
  `features/form/__tests__/p67_form_values_ui.test.tsx` and `w1_product_note.test.tsx` do; HoverCard opened by
  `pointerEnter` and timers advanced past 350 ms, as the sessions hover tests do. Photo fixture **F** (also the Rust
  fixture of C5(a)): Main 10 (position 2), 11 (position 1); unreviewed 20 (`captured_at` 9), 21 (`captured_at` 5);
  Condition 30 (position 2), 31 (position 1); Deleted 40. PN1 labels: 11 "1", 10 "2", 21 "3", 20 "4", 31 "C1", 30 "C2".
- **Rust boundary:** the research `Harness` (`crates/research/tests/engine/harness.rs`; `FakeModel` scripted replies and
  request log) for the engine; a `TestApp::with_research()` for the app seam (C10).
- **Core mechanisms** (the only unit tests, flow §4): `features/form/photoNumbers.ts` (U1),
  `crates/core/src/mechanisms/photo_numbers.rs`, `crates/research/src/rules/mentions.rs` (U2),
  `crates/research/src/rules/evidence.rs` (U3).

## Unit 1 — The form's photos (A35 (4); PN1)

**Unit id:** `CR3·U1` · **Rows:** CR3·C1–C4 · **Changes app files:** yes (TypeScript, guide)

### Goal
`photoNumbers`; the badges; a click opens `LargePhoto` (CR2's `ZoomablePhoto`, the photo's preview, title "Photo
<label>", Previous / Next through the form's order Main → unreviewed → Condition, stopping at the ends, Close and Esc);
placed from the window's left edge to the fields' left edge and over the dialog's height, never over the fields; the
right-click menu; the hover pill removed.

### Read first
`features/form/{MediaColumn.tsx, FormDialog.tsx}`, `features/workspace/{order.ts, PhotoMenu.tsx, PhotoTile.tsx (Thumb)}`,
`components/zoom/ZoomablePhoto.tsx` (CR2), `components/ui/dialog.tsx`, `features/form/__tests__/p67_form_values_ui.test.tsx`
(how the form is rendered in tests).

### Files
New: `features/form/photoNumbers.ts`, `features/form/LargePhoto.tsx`, `features/form/__tests__/{cr3_core.test.ts,
cr3_form_photos.test.tsx}`. Edited: `features/form/MediaColumn.tsx`, `features/form/FormDialog.tsx`. Guide:
`01_product.md` (the form's photos), `04_change_impact.md` (a row: "the form's photo column / large view").

### Core mechanisms
`photoNumbers` (rows C1).

### Ordered tasks
1. `photoNumbers`; badges and `aria-label`s; remove the hover pill; click → large view.
2. `LargePhoto` (portal to `document.body`, `position: fixed`, measured from the fields section and the dialog content at
   open and on `resize`); the dialog ignores pointer-down inside it and Esc while it is open.
3. The context menu (radix ContextMenu as `PhotoContextMenu`, two items).
4. Tests; guide.

### Criteria (4 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR3·C1(a) | `photoNumbers` | fixture F | `Map {11→"1", 10→"2", 21→"3", 20→"4", 31→"C1", 30→"C2"}`; 40 absent | PN1, MC-5 |
| CR3·C1(b) | `photoNumbers` | Main 14 (position 1), 12 (null), 13 (null) | `{14→"1", 12→"2", 13→"3"}` | PN1 (null positions last by id) |
| CR3·C2(a) | `FormDialog`, step Details, fixture F | render | the photo buttons in the column are named, in order, "Photo 1", "Photo 2", "Photo 3", "Photo 4", "Photo C1", "Photo C2", each showing its label in a `[data-photo-number]` badge; no button or text "Search" in the column | PN1, A35 (4) |
| CR3·C2(b) | same | click "Photo 2" | an element `aria-label="Large photo"` with the title "Photo 2" contains `[data-testid="zoomable-photo"]` and photo 10's preview image; the fields section (`aria-label="Details fields"`) is the same DOM node as before with the same `className`; the large view is not inside it | A35 (4) ("the fields keep their place and size") |
| CR3·C2(c) | same | from "Photo 4" press "Next photo"; at "Photo 1"; at "Photo C2" | the title becomes "Photo C1"; "Previous photo" is disabled at "Photo 1"; "Next photo" is disabled at "Photo C2" | A35 (4) ("the item's other photos to step through") |
| CR3·C2(d) | same | large view open; press Escape; press Escape again | after the first: no "Large photo", the form still open (`onOpenChange` not called); after the second: the form's own close path runs (`onOpenChange(false)` after the save, as today) | A35 (4) ("close (Esc)") |
| CR3·C2(e) | same | press "Close large photo" | no "Large photo"; the form open | A35 (4) |
| CR3·C2(f) | same | `pointerDown` and `click` on the large view's image | the form stays open (`onOpenChange` not called) | A35 (4) (the view is outside the dialog's box) |
| CR3·C3(a) | same | `contextMenu` on "Photo C1" | a menu with exactly the items "View larger", "Search this photo", in that order | A35 (4) |
| CR3·C3(b) | same | choose "Search this photo"; then on "Photo 2" choose "View larger" | `openSearchWindow(<session id>, 31)` once; then the large view titled "Photo 2" | A35 (4) |
| CR3·C4(a) | same | fields section rect `{left: 520}`, dialog content rect `{top: 60, bottom: 840}` (stubbed); open the large view; then the fields' left becomes 600 and `resize` fires | the large view's style: `position: fixed`, `left: 0px`, `width: 520px`, `top: 60px`, `height: 780px`; after the resize `width: 600px` | A35 (4) ("the photo column's place and the free space outside the form, never the fields' width") |

### Delegated choices
The badge's look (the `Thumb` corner label style the column already uses for "Cover"/"01") · the large view's
background (the app's surface token) and whether the step tabs keep it open (they do; the photos do not change with the
step) · whether the photo shown is the adjusted preview or the original when both exist (the same as `Thumb`).

### Notes
- The large view covers the photo column and the space left of the dialog; on a narrow window that space is the column
  alone.
- Clicking a thumbnail while the large view is open shows that photo.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/form` · `npm run typecheck`

## Unit 2 — Photo labels in every call; mentions stored as photos (A35 (5); PN1, PM1–PM4)

**Unit id:** `CR3·U2` · **Rows:** CR3·C5–C7 · **Changes app files:** yes (Rust, guide)

### Goal
`form_labels` (PN1 in Rust); every call that lists photos gives their labels and `MENTION_RULE`; `map_mentions` on
every model text we store; our own step texts write the token; `legacy_step_text` at read; `Observation.photo_id`; the
writer input names an observation's photo `[photo C<n>]` and its findings/questions are mapped; `INSTRUCTIONS_VERSION` 4.

### Read first
`crates/research/src/{stages.rs (OBSERVE, CONDITION, DECIDE, observe ~840–960, labels ~1310–1360), decide.rs,
api.rs (StepView), api_impl.rs (status), config.rs (INSTRUCTIONS_VERSION), writer/{note.rs, input.rs, run.rs, api.rs},
adapters/openai/schema.rs}`, `crates/core/src/mechanisms/position.rs` or wherever MC-5's order lives in Rust (grep
`unreviewed` ordering; `features/workspace/order.ts` is its TS form), tests `crates/research/tests/engine/{stages.rs,
photo_look.rs, w1_note.rs, w2_writer_run.rs}`.

### Files
New: `crates/core/src/mechanisms/photo_numbers.rs` (+ `mod.rs` line), `crates/research/src/rules/mentions.rs` (+
`rules/mod.rs` line), `crates/research/tests/engine/cr3_mentions.rs` (+ `mod` line in `engine/main.rs`). Edited:
`crates/research/src/{stages.rs, decide.rs, api_impl.rs, config.rs, writer/note.rs, writer/input.rs, writer/run.rs,
writer/api.rs}`. Engine tests that pin an instruction text or `instructions_version` 3 change to the new text / 4
(listed in the handoff). Guide: `02_architecture.md` §Research (photo labels and mention tokens),
`03_rules_and_principles.md` (research rules: no stored text names a photo by id or position).

### Core mechanisms
`form_labels`, `map_mentions`, `legacy_step_text` (rows C5).

### Ordered tasks
1. `form_labels`; `mentions.rs` (`map_mentions`, `legacy_step_text`, `token`, `MENTION_RULE`).
2. Labels in the Observe, Condition and Labels inputs; the label tables; `MENTION_RULE` in their instructions and in
   `DECIDE` and the writer's; `INSTRUCTIONS_VERSION` 4.
3. `map_mentions` on Decide reasons, Observe/Condition note texts, writer findings and questions; tokens in our step
   texts; `legacy_step_text` in `StepView`; `Observation.photo_id`; the writer input's `[photo C<n>]`.
4. Tests; guide.

### Criteria (3 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR3·C5(a) | `form_labels` | fixture F as `Photo` rows | `[(11,"1"), (10,"2"), (21,"3"), (20,"4"), (31,"C1"), (30,"C2")]` (the same labels as CR3·C1(a)) | PN1 |
| CR3·C5(b) | `map_mentions` | table `[("2",10), ("C1",31)]`; texts "[photo 2] shows two leaves", "[Photo C1] and [photo 2]", "see [photo 9]", "photo 2 shows", "[[photo:10]] ok" | "[[photo:10]] shows two leaves"; "[[photo:31]] and [[photo:10]]"; "see a photo"; "photo 2 shows"; "[[photo:10]] ok" | PM3 |
| CR3·C5(c) | `legacy_step_text` | ("Read the marking on photo 1234", [1234]); ("photo 99: removed", [1234]) | "Read the marking on [[photo:1234]]"; unchanged | PM4 |
| CR3·C6(a) | the model requests (FakeModel log) | a run on fixture F's photos (Main and unreviewed observed, Condition looked at) | the Observe input's `photos` entries carry `label` = the photo's PN1 label (beside `index`); the Condition input's carry "C1", "C2"; the Labels request for photo 21 carries label "3" | PM2 |
| CR3·C6(b) | stored steps | the same run with a marking on photo 21 | the Labels step's summary is "Read the marking on [[photo:21]]"; no step summary or detail of the run matches the pattern `photo [0-9]` | PM1, PM3, A35 (5) ("never the internal id") |
| CR3·C6(c) | `ResearchApi::status` | an old run's stored step "Read the marking on photo 21" with `photo_ids` [21] | the `StepView` summary is "Read the marking on [[photo:21]]" | PM4 |
| CR3·C6(d) | stored `ai_reason` | the Decide reply `{"reasons": {"<key>": "[photo 2] shows both leaves; [photo 7] too"}}` | `ai_reason` = "[[photo:10]] shows both leaves; a photo too" | PM2 (Decide table), PM3 |
| CR3·C6(e) | the product note | a Condition note entry for the photo at index 2 of the call (photo 30) | the note's observation for it has `photo_id` 30 | PM1, A35 (5) ("What research saw") |
| CR3·C6(f) | the writer | a writer run after (e); the fake writer answers a finding "[photo C2] shows a scratch" | the writer request's input names that observation's photo "[photo C2]"; the stored finding text and its `FindingView.text` are "[[photo:30]] shows a scratch" | PM2, PM3, HW4 (no image sent) |
| CR3·C7(a) | the model requests | the run of (a) and the writer run of (f) | the instructions of Observe, Condition, Labels, Decide and the writer each contain `MENTION_RULE` exactly | PM2 |
| CR3·C7(b) | a new run's settings snapshot | start a run | its `instructions_version` is 4 | PM2, MC-A7 |

### Delegated choices
Where the label tables are built (once per run in the stage context) · the label of a photo that left the session
between the run's start and a call (it is not sent; nothing to label) · how `Observation.photo` (the text) is kept for
the writer input (it becomes "[photo C<n>]"; "photo no longer in the condition photos" stays as is).

### Notes
- A Labels unit's fingerprint already includes `instructions_version` (`stages.rs` ~1318); the version bump means a run
  after this change does not reuse a unit computed before it (MC-A7), which is intended: the reused text would carry ids.

### Unit test commands
`cargo test -p psm-core --lib photo_numbers::` · `cargo test -p psm-research --lib rules::mentions` · `cargo test -p
psm-research --test engine cr3_mentions::` · `cargo test -p psm-research --test engine -- stages:: w1_note::
w2_writer_run::` · `cargo clippy -p psm-research --all-targets -- -D warnings`

## Unit 3 — The evidence kind (A35 (6); EK1–EK3)

**Unit id:** `CR3·U3` · **Rows:** CR3·C8–C11 · **Changes app files:** yes (Rust, guide)

### Goal
EK1: reads name their photos (schema `photos` per read; mapped to ids; label fallback keeps its photo). EK2:
`evidence_of`, `Decision.evidence`, `Value.ai_evidence`, the column, written and cleared beside `ai_reason`, kept in
`PriorReview`; Ask AI "Fill fields" writes `selected_page`. EK3: the Decide input's `evidence` and the instruction.
`AttributeValueDto.ai_evidence` and bindings.

### Read first
`crates/research/src/{rules/confidence.rs (Decision, decide_visible, decide_condition, decide_attribution_without_shop,
decide_measured), decide.rs (Evidence, the reasons call), writes.rs, browse.rs (Ask AI suggest), adapters/openai/schema.rs
(photo_read, schema_for)}`, `crates/core/src/domain/attribute.rs` (`Value`, `AiPrior`, `PriorReview`),
`crates/core/src/services/attributes.rs` (Keep previous, human edits), `crates/infra/src/sqlite/{ensure.rs, store.rs}`
(attribute value columns), `apps/desktop/src-tauri/src/commands/attributes.rs` (`AttributeValueDto`), tests
`crates/research/tests/engine/{writes.rs, browse.rs, a24_deliberate_write.rs}`, `crates/research/src/rules/confidence.rs`
inline tests (the MC-A4 table rows).

### Files
New: `crates/research/src/rules/evidence.rs` (+ `rules/mod.rs`), `crates/research/tests/engine/cr3_evidence.rs` (+
`mod` line), `crates/testkit/tests/suite/research/cr3_evidence_seam.rs` (+ `research/mod.rs` line). Edited:
`crates/core/src/domain/attribute.rs`, `crates/core/src/services/attributes.rs`, `crates/infra/src/sqlite/{ensure.rs,
store.rs}`, `crates/research/src/{rules/confidence.rs, decide.rs, stages.rs, writes.rs, browse.rs,
adapters/openai/schema.rs}`, `apps/desktop/src-tauri/src/commands/attributes.rs` (+ bindings). The openai schema test
that pins the read's keys (`schema.rs` `w1_c1a_…` and its siblings) gains `photos` (listed in the handoff). Guide:
`02_architecture.md` §Research (Storage: `ai_evidence`; A run: the evidence kind), `03_rules_and_principles.md`
(research: the evidence kind never changes value or confidence), `04_change_impact.md` research rows (AI columns:
`ai_evidence` beside `ai_reason`).

### Core mechanisms
`evidence_of` (rows C8, one per EK2 table line).

### Ordered tasks
1. EK1: `photos` in `photo_read` for Observe (with photos) and Condition; the mapping; `PhotoRead` carries photo ids and
   whether it came from a label.
2. EK2: `evidence_of`; `Decision.evidence` set by each `decide_*`; storage (`ensure`, the store's reads/writes, `Value`,
   `PriorReview`); written/cleared beside `ai_reason`; `browse.rs` suggest → `selected_page`.
3. EK3: the Decide input and instruction.
4. DTO, bindings; tests; guide.

### Criteria (4 criteria, 21 rows)
C8: `evidence_of` per EK2 line (photo ids are fixture values).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR3·C8(a) | `evidence_of` | Visible, stage 1 read with photos [10, 11], no listings | `Photos [10, 11]` | EK2 line 1 |
| CR3·C8(b) | `evidence_of` | Visible, stage 1 read with photos [10] (sure), listings `w` at high agreeing (written high) | `Photos [10]` | EK2 line 1 (listings stay `sources`) |
| CR3·C8(c) | `evidence_of` | Visible, read from a label statement on photo 21 | `LabelPhoto [21]` | EK2 line 2 |
| CR3·C8(d) | `evidence_of` | Visible, no read, `w` = A at low | `Listings []` | EK2 line 3 |
| CR3·C8(e) | `evidence_of` | Attribution, label items stating A on photos 21 and 20 (in that order) and on 21 again, listings stating B; A written | `LabelPhoto [21, 20]` | EK2 line 4 |
| CR3·C8(f) | `evidence_of` | Attribution, shop `match` stating A, no label | `Listings []` | EK2 line 5 |
| CR3·C8(g) | `evidence_of` | Measured, two trusted `match` listings | `Listings []` | EK2 line 6 |
| CR3·C8(h) | `evidence_of` | Condition, stage 6 read with photos [31] | `Photos [31]` | EK2 line 7 |
| CR3·C8(i) | `evidence_of` | any class, not determined (e.g. Attribution tie, MC-A4 row 8) | `None` | EK2 line 9 |
| CR3·C9(a) | engine run | a visible field: the Observe reply's read `{value: 2, sure: true, photos: [2, 3]}` (sent photos 11, 10, 21 at indexes 1–3); two trusted `match` listings stating 2 | stored value 2, confidence `high` (MC-A4 visible row 1), `ai_sources` = the two pages, `ai_evidence` `{kind: photos, photo_ids: [10, 21]}` | EK1, EK2, A35 (6) |
| CR3·C9(b) | engine run | the five other visible rows of MC-A4's table (sure + strong disagreeing; sure + low/none; unsure; none + `w`; none + none) | each written value and confidence exactly as MC-A4's row; evidence `photos`, `photos`, `photos`, `listings`, none | EK2, MC-A4 (value and confidence unchanged), MA11 |
| CR3·C9(c) | engine run | an attribution field: a label on photo 21 names A | value A `high`; `ai_evidence` `{label_photo, [21]}` | EK2 |
| CR3·C9(d) | engine run | a condition field: the Condition reply's read `{value, sure: true, photos: [1]}` with sent photos 31, 30 | confidence `medium`; `ai_evidence` `{photos, [31]}` | EK1, EK2 |
| CR3·C9(e) | engine run | as (a) but the read's `photos` = [7] (3 sent) | `ai_evidence` `{photos, []}`; value and confidence as (a) | EK1 (index outside ignored) |
| CR3·C9(f) | Ask AI | `browse_ask` in Suggest mode writes one suggestion from a selected page | that row's `ai_evidence` = `{selected_page, []}` | EK2 line 8 |
| CR3·C10(a) | the app seam | after (a)'s kind of run through `TestApp::with_research()`, `form_get(item)` | the field's `Value.ai_evidence` = `Some({Photos, [ids]})` | EK2 (storage) |
| CR3·C10(b) | Keep previous | a reviewed AI value with evidence `photos [10]` becomes a prior under a new suggestion (evidence `listings`); then Keep previous | the restored row's `ai_evidence` = `{photos, [10]}` | EK2, MC-A12 |
| CR3·C10(c) | a human edit | `set_value(item, key, v, Provenance::Human)` on a row with evidence | `ai_evidence` = `None` | EK2 |
| CR3·C10(d) | the store | a value row written without evidence (as before this track); the store opened twice | it reads `ai_evidence` `None`; the `ai_evidence` column exists once | EK2, §3 Data |
| CR3·C11(a) | the Decide request | the run of C9(a) plus a listings-only field | the visible field's input entry has `"evidence": {"kind": "photos", "photos": ["2", "3"]}` (PN1 labels of 10, 21); the listings field's `{"kind": "listings", "photos": []}` | EK3, 08B MC-A4 amendment |
| CR3·C11(b) | the Decide request | same | its instructions contain EK3's sentence exactly | EK3, A35 (6) ("never explained as found on the web") |

### Delegated choices
How `PhotoRead` records its origin (a field or an enum) · whether the store keeps `ai_evidence` as one JSON column or
two (one, as §4.3) · how `decide_*` return the evidence (in `Decision`, computed by `evidence_of`).

### Notes
- The evidence never feeds back into a level: MC-A4's rows are unchanged and C9(b) proves it on the visible table.
- The Ask AI answer mode writes nothing (A18), so it has no evidence.

### Unit test commands
`cargo test -p psm-research --lib rules::` · `cargo test -p psm-research --test engine -- cr3_evidence:: writes::
browse:: a24_deliberate_write::` · `cargo test -p psm-testkit --test suite research::cr3_evidence_seam::` · `cargo test
-p psm-desktop export_bindings` · `cargo clippy -p psm-research --all-targets -- -D warnings`

## Unit 4 — Chips with a hover preview; the evidence line (A35 (5), (6); PM5, EK4)

**Unit id:** `CR3·U4` · **Rows:** CR3·C12–C14 · **Changes app files:** yes (TypeScript, guide)

### Goal
`FormPhotosProvider` (the form's photos for any text in the form); `MentionText` and `PhotoChip` (current PN1 label,
"a removed photo"); `PhotoPeek` (HoverCard with `ZoomablePhoto`); used for AI reasons (popover, review tab), research
steps, product-note observations (`photo_id`), writer findings and questions; `EvidenceLine` leading the popover and the
review tab, with "also on n listings" showing the links (`ResearchLink`).

### Read first
`features/form/{AiPopover.tsx, AiReviewTab.tsx, ResearchPanel.tsx, ProductNote.tsx, WriterPanel.tsx, FormDialog.tsx}`,
`features/sessions/HoverPreview.tsx`, `components/ui/hover-card.tsx`, `components/zoom/ZoomablePhoto.tsx`,
`components/ResearchLink.tsx` (CR2), `services/attributes.ts` (the value type with `ai_evidence`), tests
`features/form/__tests__/{w1_product_note.test.tsx, p67_form_values_ui.test.tsx}` and the AI popover/review tab tests in
that folder.

### Files
New: `components/photo/{PhotoMention.tsx, PhotoPeek.tsx}`, `features/form/{FormPhotos.tsx, EvidenceLine.tsx}`,
`features/form/__tests__/{cr3_mentions_ui.test.tsx, cr3_evidence_ui.test.tsx}`. Edited: `features/form/{AiPopover.tsx,
AiReviewTab.tsx, ResearchPanel.tsx, ProductNote.tsx, WriterPanel.tsx, FormDialog.tsx}`. A product-note test that asserts
the text "condition photo n" changes to the chip (listed in the handoff). Guide: `01_product.md` §Research assistant
(chips, preview, where a value came from), `02_architecture.md` §Frontend structure (`components/photo`),
`04_change_impact.md` (a row: "AI text that names photos" → tokens and `MentionText`).

### Core mechanisms
None new (`photoNumbers` from U1).

### Ordered tasks
1. `FormPhotosProvider` in `FormBody`; `MentionText`, `PhotoChip`, `PhotoPeek`.
2. Use them in the five places.
3. `EvidenceLine` in the popover and the review tab.
4. Tests; guide.

### Criteria (3 criteria, 16 rows)
Boundary: the component a row names inside `FormPhotosProvider` with fixture F.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR3·C12(a) | `MentionText` | "[[photo:10]] shows two leaves" | a chip reading "2", then " shows two leaves"; the text content contains neither "10" nor "[[" | PM5, A35 (5) |
| CR3·C12(b) | `MentionText` | "[[photo:99]] is gone" (99 not in F) | "a removed photo is gone"; no chip | PM5 |
| CR3·C12(c) | `MentionText` | (a) re-rendered after photo 10 moves to position 1 (11 to 2) | the chip reads "1" | PM5, PN1 ("current number") |
| CR3·C12(d) | `PhotoChip` | `pointerEnter` on the chip of (a), timers past 350 ms; then a ctrl wheel on the card's photo | a hover card with `[data-testid="zoomable-photo"]` showing photo 10's preview; after the wheel its `data-zoom` > 1 | PM5, ZM1, A35 (5) ("with the shared zoom") |
| CR3·C13(a) | `AiPopover` | a suggestion whose `ai_reason` is "[[photo:10]] shows two leaves" | the reason shows the chip "2"; no "[[photo:" in the popover's text | PM5 |
| CR3·C13(b) | `AiReviewTab` | an entry with that reason | the same | PM5 |
| CR3·C13(c) | `ResearchPanel` | a step with summary "Read the marking on [[photo:21]]" and a detail with "[[photo:31]]" | chips "3" and "C1"; no "[[photo:" | PM5, A35 (5) |
| CR3·C13(d) | `ProductNote` | a condition observation with `photo_id` 31 | a chip "C1" beside its text; no "condition photo" text | PM5, A35 (5) ("What research saw") |
| CR3·C13(e) | `WriterPanel` | an open finding "[[photo:30]] shows a scratch" and a question "Is [[photo:11]] the front?" | chips "C2" and "1"; no "[[photo:" | PM5, A35 (5) ("writer findings and questions") |
| CR3·C14(a) | `AiPopover` | `ai_evidence` `{photos, [10, 31]}`, 3 `ai_sources` | `[data-evidence]` is the first line: "From photos" then chips "2", "C1"; a button "also on 3 listings"; pressing it shows the 3 links | EK4, A35 (6) |
| CR3·C14(b) | `AiPopover` | `{photos, [10]}`, no sources | "From photo" then chip "2"; no "also on" button | EK4 |
| CR3·C14(c) | `AiPopover` | `{label_photo, [31]}` | "From the label in photo" then chip "C1" | EK4 |
| CR3·C14(d) | `AiPopover` | `{listings, []}` with 2 sources; then with 1 | "From 2 listings"; "From 1 listing" | EK4 |
| CR3·C14(e) | `AiPopover` | `{selected_page, []}` | "From the page you selected" | EK4 |
| CR3·C14(f) | `AiPopover` | `{photos, []}`; then `ai_evidence` null | "From the photos"; no `[data-evidence]` | EK4 |
| CR3·C14(g) | `AiReviewTab` | an entry with C14(a)'s value | the entry leads with the same line and button | EK4, A35 (6) ("the popover and the AI review tab") |

### Delegated choices
The chip's look (a small rounded `Thumb`-sized pill with the label, the app's tokens) · whether the chip shows a tiny
thumbnail (allowed, never the id) · where the evidence line sits relative to the confidence line (first, as A35 says
"lead with it").

### Notes
- Texts stored before U2 (old reasons) show as stored; old step texts are already converted by PM4 at read.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/form src/components` · `npm run typecheck`

## Guide files (flow §7A)
Named per unit above. In short: `01_product.md` (§Research assistant: the form's photos and large view, chips with a
preview, where a value came from), `02_architecture.md` (§Research: labels in calls, mention tokens, `ai_evidence`;
§Frontend structure: `components/photo`), `03_rules_and_principles.md` (research rules: no stored text names a photo by id
or position; the evidence kind never changes value or confidence), `04_change_impact.md` (form photos, AI text with
photos, AI columns).

## Closing gate (once, after the last unit)
`cd apps/desktop && npm run build` (first) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings` · `cargo fmt --all -- --check` · `tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run
typecheck` · `npm test`. One command at a time.

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-core --lib photo_numbers::` · `cargo test -p
psm-research --lib rules::` · `cargo test -p psm-research --test engine -- cr3_mentions:: cr3_evidence::` · `cargo test
-p psm-testkit --test suite research::cr3_evidence_seam::` · `cd apps/desktop && npx vitest run src/features/form
src/components` · `npm run typecheck`. Only B1–B4 block. Also check, by reading: the large view never sits over the
fields and Esc closes it before the form; the TS and Rust photo numbers share fixture F; no stored text names a photo by
id or call index (PM1) and every model text we store passes `map_mentions`; `evidence_of` is EK2's table and no
`decide_*` level changed (MC-A4); `ai_evidence` is written and cleared exactly where `ai_reason` is; the changed tests
are exactly those listed. Notes go to `docs/implementation/backlog_corrections/CR3_photos_while_checking.md`.

## Manual try-out (the narrative is built from this)
On this Mac, the app built from this branch, with the real data and the trackpad:
1. Open a researched session's form. The photos on the left carry small numbers (1, 2, … and C1, C2, …).
2. Click a photo: it opens large on the left, the fields stay where they were. Pinch to zoom, two fingers to move; the
   arrows step through the other photos; Esc closes it (a second Esc closes the form).
3. Right-click a photo: View larger, Search this photo.
4. Run research again (Research → Run again). Open a suggestion's AI popover: it starts with where the value came from
   ("From photos 2, 5", or "From 3 listings"); "also on 3 listings" opens the shop links. The reason talks about the
   photos for a value seen in them.
5. Hover a photo number in a reason, a research step, "What research saw" or a writer question: the photo appears beside
   the text; pinch to look closer.

## Review log
- 2026-11-28, opus (Claude, implementer; the runner switched CR3 from Codex), implement r1: U1 `87ffd546`, U2 `3fd5f066`, U3 `30b11edc`, U4 `3d48032d`, closing commit (p01 column list, this log, the handoff). Built: PN1 `photoNumbers`/`form_labels` (fixture F in both); the form's photo badges, `LargePhoto` (portal, fixed, measured from the fields' left edge and the dialog's height, Esc/pointer guards in `FormDialog`), the right-click menu; labels in Observe/Condition/Labels, `MENTION_RULE` in those plus Decide and the writer, `map_mentions` on every stored model text, tokens in our step texts, `legacy_step_text` at status read, `Observation.photo_id`, `INSTRUCTIONS_VERSION` 4; EK1 `photos` per read, `evidence_of` + `Decision.evidence`, `attribute_values.ai_evidence` (ensure step, store, `Value`, `PriorReview`), Ask AI `selected_page`, the Decide input's `evidence` + EK3 sentence, `AttributeValueDto.ai_evidence`; `FormPhotosProvider`, `MentionText`/`PhotoChip`/`PhotoPeek`, `EvidenceLine` in the popover and the review tab. Assumptions (handoff): labels computed when a run's execution starts; a condition observation's photo text is its PN1 label `[photo C<n>]` (was the index among the damage report's photos); the writer reads tokens back as labels (`mentions::for_model`); lowering keeps the evidence (the value is unchanged); C9 rows use the woods field (no integer visible field in the harness); C10(b) builds the prior in the store. Deviations (handoff): `StepView` is built in `runs.rs` (not `api_impl.rs`); `Value` initialisers across crates gained `ai_evidence: None`; clippy `large_enum_variant` allowed on `FieldState` and `WriteOutcome`; `suggest_with_evidence_in` added beside `suggest_in`; the DTO field is omitted when absent; `WriterBlock.tsx` shows chips too; `PhotoPreviewImage` moved to `components/photo/PhotoPeek.tsx`; earlier tests changed only for the declared additions (listed). Closing gate: build, `cargo test --workspace` (one failure, `p01_storage_identity::c1a` exact column list, fixed and re-run green with the doc-tests), clippy, fmt, stub sidecar, typecheck, `npm test` (176 files, 1319 tests) green. No live Capture One probe (not needed by any row).
- 2026-11-28, opus, review r1: **APPROVED_WITH_NOTES.** Gate: tracker IMPLEMENTED; `87ffd546` (U1), `3fd5f066` (U2), `30b11edc` (U3), `3d48032d` (U4) and closing `601f6732` exist. Perimeter: each checkpoint's paths equal the handoff's Files changed for its unit; every path outside a unit's list is a disclosed deviation allowed by §3 (`Value` initialisers, `runs.rs` for `StepView`, `domain.rs` `PhotoRead`, `commands/writer.rs` + bindings for `ObservationDto.photo_id`, `WriterBlock.tsx`, the two `large_enum_variant` allows, `p01` column list); changed earlier tests are exactly those listed (instruction version 4, labels in Observe photos, `"photos"` in scripted reads, `ai_evidence: None` lines, the a12 menu path, `w1_product_note` chip). Review-mode checks run once, all green: core `photo_numbers::` 2/2, research `rules::` 183/183, engine `cr3_mentions:: cr3_evidence::` 16/16, testkit `research::cr3_evidence_seam::` 4/4, Vitest form + components 155/155, typecheck. Verified by reading: `photoNumbers` and `form_labels` both implement PN1 on the same fixture F (TS `order.ts` and Rust sort keys agree, nulls last by id); `LargePhoto` is portalled and fixed, left 0 → the fields' left, dialog top → bottom, re-measured on resize, never inside the fields section; Esc closes it before the form (`onEscapeKeyDown`); the menu has exactly View larger / Search this photo; Observe, Condition and Labels send labels, and their tables come from the photos sent; Decide and the writer use the session table; `map_mentions` runs on Decide reasons, Observe/Condition note texts, the Labels transcription and writer findings/questions; our own step texts write tokens; `legacy_step_text` runs at `StepView`; `evidence_of` matches EK2 line by line (attribution uses distinct label photos in label order; measured is listings; condition is the read's photos; derived/never-written is none); each `decide_*` sets `evidence` and leaves value and confidence unchanged (C9(b) proves the five other visible MC-A4 rows); `ai_evidence` is stored, read, compared in `same_content`, restored by Keep previous and cleared by every human write; lowering keeps it (assumption 7, the value is unchanged); the Decide input carries labels and the EK3 sentence; EK4 texts are exact; chips show the current label and never the id. H1–H8 and the no-live-services rule hold. No assumption contradicts A35 or §5. Notes: `backlog_corrections/CR3_photos_while_checking.md` (the Observe/Condition instructions never say a read's `photos` are indexes while `MENTION_RULE` speaks of labels, the one with weight; large view not reachable by Tab; photo removed while viewed swallows one Esc; redundant outside-pointer guards; labels re-read at resume; "marking index n" wording).
