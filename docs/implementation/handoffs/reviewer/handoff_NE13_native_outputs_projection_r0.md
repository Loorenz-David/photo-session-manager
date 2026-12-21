---
plan: NE13_native_outputs
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-21
actor: claude-opus-5.5 (pipeline-projectionist)
---
# Projection of NE13_native_outputs (round 0)

The plan for native exports and publishing can be built, but not exactly as written. Four of its sentences would lead an
implementer to code that looks finished and passes its tests while doing the wrong thing. Read literally, one storage
line would delete every native preview each minute. Another would clear masks *after* masters instead of before. The
staleness wiring names the wrong place, so a changed photo could be re-uploaded with its old pixels. The metadata row
uses a test photo that cannot carry the data it checks. Nothing needs the owner: each fix is a few lines of plan text,
listed below for the orchestrator. Once those lines change, the implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Every row below is a plan-text amendment or an explicit delegation the orchestrator can make
from the book (10F, 10M MC-ND10/ND11/ND12, 07B MC-21).

## Gate check
- Intention: `docs/intention/intention.md` **RATIFIED**; 10K and 10M **RATIFIED 2026-12-19** (N10, N13).
- Dependency: `plans/NE12_native_source.md` Tracker = **APPROVED (2026-12-21)**. No upstream handoff for NE13 sits in
  `OWNER_DECISIONS_PENDING`.
- Plan frontmatter `projection: yes`. Criteria: 8 groups (C1–C8), 15 rows, within flow §9's limit of 8 criteria.
- Inputs read: `docs/process/flow.md`, `master_plan_native.md` §3, §4.2–§4.9, §5, §7, §8, §10, the plan, 10M MC-ND9–ND12,
  ND14, ND15, 10K NS5/NS6/§What the photographer gets, 10D MC-28/MC-29, 07B MC-21, 10F, and the code named in Read first.

## Decision ledger

| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| L1 | Task 6 "native previews count as kind `PreviewExport`" | **plan gap (silent-failure)** | Strike the clause. Replace it with: "native previews are app cache (`previews/`), never a clean-up candidate; the report already counts them in `preview_cache_bytes`" |
| L2 | `CleanupKind::Derived` "appended" vs "cleared by the budget before masters" | **plan gap (silent-failure)** | State the level: insert `Derived` between `PreviewExport` and `Master`, and exempt the enum from the append-only rule, because its order is the removal order. Budget only, never a routine rule. Item clearing also removes `derived/` (see findings) |
| L3 | PC-4: which call sites the generation reader feeds | **plan gap (silent-failure)** | Replace Task 4's list with the enumerated sites in finding F3 (export snapshot `retouch_gens`, manifest + `staging_current`, `prepare_masters::next`). Say that the Capture One preview `is_stale` callers stay on `raw_state` |
| L4 | C4(a) cannot fail when a stale staged file is re-uploaded | **plan gap (criterion too weak)** | Add to C4(a): photo 2's new upload is the new render (its bytes differ from the first upload and equal the current output). Photos 1 and 3 get no new upload |
| L5 | C4(b), C4(c) "`preview` proposes no replacement" | **plan gap (no such observable)** | Rewrite the outcome at a boundary that exists (finding F5) |
| L6 | Native output metadata: from the RAW file's EXIF, or from `RawInfo`? The C1(c) fixture | **plan gap (rule 17: fixture not producible)** | Route A (finding F6): `metadata::read_master(raw)`. `SyntheticScene` writes an `eXIf` chunk before `IEND`. Add `crates/testkit/src/fake_develop.rs` to Files. State C1(c)'s exact tag set |
| L7 | "engine identity recorded with the output row": there is no output row | **plan gap (false premise)** | Pick the home. Smallest: an `engine` member on the staging `manifest.json` entry, or a JSON sidecar beside the output. A new table also brings `p01_storage_identity` (§3). State "recorded, not asserted", or add a row |
| L8 | Delegated choice 2 ("16-bit linear or the engine's finished 8-bit") | **plan gap (false premise)** | The engine's output purpose only ever returns sRGB `Rgba16`. Restate the choice as finding F8 does, with the MC-ND15 §4 memory constraint |
| L9 | C1(a) "the lane request's purpose was `output`" | **plan gap (no such observable)** | Restate: "the engine's develop request had `RenderPurpose::Output` at the scene's full size" (`FakeDevelopEngine::calls()`) |
| L10 | Which render key goes into `h<render12>` | plan gap (minor) | Name it: `render_key(resolved_hash, "off", RenderPurpose::Output)` (MC-ND10 §1). Not `photo_develop.render_key`, which is the preview's |
| L11 | Default framing of a native photo with no stored values (the job materialises from master dims today) | free choice → delegate | "From the finished frame's size (= `RawInfo`'s oriented size)" |
| L12 | Whether the native branch calls `psm_infra::imaging::render::render_frame` directly or through a new `Imaging` method | free choice → delegate | Record under Assumptions. Recommend the direct call from `develop/render.rs` (integrations already depends on psm-infra) |
| L13 | Form of the native name in `OutputStore` (`path` takes `adjusted_gen: i64`) | free choice → delegate | A new method (e.g. `native_path(raw, uid12, slot, render12, revision, format_key)`), named in the handoff. It is a listed core mechanism, so it gets its unit test |
| L14 | `DevelopService::generations` return shape | free choice → delegate | e.g. `Generations { adjusted, rendered, retouch }` |
| L15 | Files list omits files the tasks need | plan gap (perimeter) | Add `crates/integrations/src/lib.rs` (job wiring, `StorageLocations.derived` at :1431, giving the reader to export/publish) and `crates/testkit/src/fake_develop.rs` (L6). Optionally `crates/core/src/domain/storage.rs` if the report gains derived bytes (10F §4 "space used by each kind") |
| L16 | Task 5 "the 'needs Capture One' precondition" names nothing that exists | plan gap (wording) | Restate: "native targets never enter `begin_target`'s master branch or its editor wait (`capture_one_needed`)" |
| L17 | Guide row names differ between Task 7 and §Guide files | free choice → delegate | Write the three rows named across both |

## Findings (reality checks and decidability), with artifact and line

**F1 (L1). `PreviewExport` is a delete-every-tick kind.** `crates/core/src/mechanisms/cleanup.rs` `plan_cleanup` step 1
gives every `CleanupKind::PreviewExport` candidate `Rule::PreviewCopied`, whatever the free space. 10F rule 2 defines
the kind as Capture One's export in `Output/_session_manager/` that has already been copied into the cache
(`storage.rs` `is_preview_export` :192, `export_candidates` :1232). Native previews live in `previews/<pk2>/<pk>/native-…`.
The report already counts them in `preview_cache_bytes` (`storage.rs:1471`, a deep walk of `previews/`). Read
literally, Task 6 deletes every native preview on each tick. NE4's `check_missing_previews` then re-renders them in a
loop. No criterion row would notice.

**F2 (L2). Ordering, plus three loops that omit `derived/`.** `CleanupKind` derives `Ord` in declaration order
(`Duplicate, PreviewExport, Master`), and `plan_cleanup` sorts by `(kind, since_ms, path)`. An appended `Derived` is
cleared after masters. That contradicts MC-ND12 §5 ("before masters") and C8(a). Separately, MC-ND12 §5 keeps a pinned
photo's mask "until its item is cleared". Item clearing (`item_files` :1086–1092), denied-photo deletion (:654–658) and
`allowed_item_file` (:1398–1402) walk `preview_cache`, `masters` and `outputs` only, so derived files would never be
removed by 10F rule 3. `StorageLocations` (:126–139) has no `derived` field. Pinned keys are readable through the
existing `DevelopStore::pinned_mask_rows`. The rule name logged for a derived deletion (e.g. `budget_derived`) is a free
choice.

**F3 (L3). The real PC-4 sites** (`grep -rn "adjusted_gen\|retouch_gen" crates/core/src`, run as the plan's Notes ask):
- a. `services/export.rs:600–607`: the run payload's `retouch_gens` snapshot reads `preview_state(raw).retouch_gen`.
  `publish.rs:1522` reads it back as `export_gen`. It feeds **both** the `replacement_candidates` map (:1547) **and** the
  link's recorded `retouch_gen` (:1536, :1568). This snapshot is the one place 07B is fed. If only :1547 is switched
  to the reader, links keep recording `raw_state`'s value (0 for a native photo). Every native photo with
  `retouch_gen > 0` is then replaced on every publish. C4(a)'s fixture (photos 1 and 3 untouched before the first
  publish, so `retouch_gen = 0`) would not catch it.
- b. `export.rs:608` → `Target.adjusted_gen` (raw_state) → `manifest.json` entry (:967) → `publish.rs:776`
  `staging_current` compares it with `store.adjusted_gen(raw)`. A native change never moves `raw_state` (MC-ND9 §5), so
  a staging folder holding a stale native output is judged current and re-uploaded (`publish.rs:1617–1620`). That
  silently breaks MC-28's rule that a stale output is never uploaded. The manifest has to record what the native output
  was rendered from (its output render key, or the reader's `adjusted`), and `staging_current` has to compare the same
  value through the reader.
- c. `is_stale` callers `previews.rs:269, :764`, `missing.rs:57` and `prepare_masters.rs:156` are the Capture One preview
  pipeline. They are per RAW and act only on Capture One rows since NE12 L1. They should stay on `raw_state`. Task 4's
  "feeds `is_stale`" invites rewriting per-RAW code into per-photo code for no criterion.
- d. `prepare_masters.rs:187` `next()`: skips native photos (Task 3, correct as written).
- The "output cache check" in Task 4 needs no generation for native photos: the name carries the render key, so a
  changed photo misses the cache by name.

**F4 (L4).** C4(a)'s outcome ("replaces exactly photo 2's link") holds even when F3b re-uploads photo 2's old file
under a new revision. The row needs a pixel or byte clause.

**F5 (L5).** `PublishPreview` / `PublishPreviewItem` (`domain/publish.rs:171–197, :267`) carry no replacement field.
Replacement is decided in the run's prepare step after confirmation (`publish.rs:1547`). Proposed outcome for C4(b) and
C4(c): "`change_seq` of the session unchanged (not dirty); after a confirmed run, every link's `revision` is unchanged
and the fake shop received no upload". For C4(c), keep "`raw_state` unchanged" as well.

**F6 (L6). The C1(c) fixture cannot be produced today.** `RawInfo` (`domain/develop.rs:191–203`) has `make` and `model`
only: no date, copyright, lens or GPS. The fake "RAW" is a PNG followed by a JSON trailer (`fake_develop.rs:109–131`)
carrying make, model, f35, orientation and background. It has no EXIF. With the installed `kamadak-exif 0.6.1`,
`read_from_container` takes the PNG branch. Its chunk scanner (`png.rs` `get_exif_attr_sub`) does not stop at `IEND`,
so it walks into the trailer and errors, and `metadata::read_master` returns no tags. So neither `RawInfo` nor the
file's EXIF can yield "camera, lens and a GPS position" from today's fixture.
- Route A (recommended): read the RAW file with `metadata::read_master`. A real ARW is a TIFF container (the TIFF
  branch, `reader.rs:142`). `SyntheticScene` gains an `eXIf` chunk before `IEND` with Make, Model, LensModel and a GPS
  IFD.
- Route B would widen `RawInfo` and the Apple adapter's `info.rs` for a test-only purpose.
- Exact C1(c) outcome to write: Make and Model equal the scene's; no field of GPS context; no LensModel; every tag in
  P29 C5(a)'s `allowed` list (`p29_master_and_output_render.rs:839–853`); Orientation = 1.
- **UNPROBED:** that `kamadak-exif` reads Make, Model and DateTimeOriginal from the owner's A7R V ARW. That is the try-out's
  check, or the orchestrator's on `PSM_TEST_RAW`. Never a committed file.

**F7 (L7).** No table holds outputs (`grep "CREATE TABLE" crates/infra/src` finds none). Outputs are files keyed by name.
MC-ND11 §2 ("the identity used is recorded with the file") still binds, so the plan must name a home. No criterion row
asserts it today.

**F8 (L8).** At `RenderPurpose::Output` the engine returns `FinishedPixels::Rgba16`, sRGB-encoded
(`apple-engine/src/raw.rs:257`; fake `fake_develop.rs:417, :434`). No 8-bit output exists. MC-ND15 §4 allows one
full-resolution 16-bit copy besides Core Image's render. At 61 MP the `Finished` buffer is about 490 MB. Building a
separate linear RGB16 copy (about 370 MB) before the `cut` buffer exceeds that. The real choice is the form
`render_frame` takes: recommend the engine's `Finished` (or its RGBA16 sRGB `Vec`) by value, converted to linear in
place. C2(a) then feeds the master's decoded samples in that same form, and the byte-equality holds by construction
of Task 1.

**F9 (L9).** `LanePurpose` reaches no public boundary. The fake records `DevelopRequest { purpose: RenderPurpose, … }`
(`FakeDevelopEngine::calls()`, `fake_develop.rs:252`), and the full size is visible there.

**Reality checks that passed:**
- Every path in Files exists, or is marked new (`develop/render.rs`, `native/ne13_outputs.rs`).
- `LanePurpose::Output`, `DevelopLane::render_now(photo_id, purpose, spec)` (`ports/develop.rs:37`) and
  `spec_render_key` exist.
- `FakeCaptureOneScripting` `fail_all` exists (NE12).
- `TestApp::with_fake_shop` exists (`test_app.rs:474`).
- `SyntheticScene::two_fields` exists (for C1(b)).
- `OutputFiles::prune`'s key parser (`media_store.rs:96–103`) already handles the `h<render12>` form, and the storage
  walks are by folder, so "both name forms recognised by the scan" needs no change.
- `NATIVE_OUTPUTS_LATER` is referenced only in `export.rs` and `docs/guide/02_architecture.md`, so no NE12 test breaks
  when it is removed.
- The trace IDs M-ND5, M-ND7, M-ND9, M-ND10, M-ND11 and M-ND14 all exist in chapter 14. The §10 ledger entries claiming
  NE13 are each served by at least one row.

## Criteria decidability (can the test be written now, with one exact outcome? is the fixture producible?)

| Row | Writable now | Producible | Note |
|---|---|---|---|
| C1(a) | after L9 | yes | "pixel size = the format's": the long edge = `format.long_edge` (the scene must exceed 2048) |
| C1(b) | yes (needs a tolerance, e.g. r ≥ 200, g/b ≤ 50 after JPEG) | yes | `two_fields` |
| C1(c) | after L6 | **no** until L6 | F6 |
| C2(a) | after L8 fixes the input form | yes | core mechanism test |
| C3(a) | yes | yes | two rows on one RAW = a copy (MC-ND9 §2 copy row) |
| C3(b) | yes | yes | three sub-cases, one exact file name each |
| C3(c) | yes | yes | pinned via a confirmed publish (`with_fake_shop`) |
| C4(a) | after L4 | yes (once F3a/F3b are fixed in code) | |
| C4(b) | after L5 | yes | |
| C4(c) | after L5 | yes | |
| C5(a) | yes | yes | the name changes with the render key, so the old file misses the cache by name |
| C5(b) | yes | yes | `pin_state` read through `DevelopStore::photo_develop` |
| C6(a) | yes | yes | `engine.calls()` length unchanged, files byte-equal |
| C7(a) | yes | yes | the provider's recorded operations after selection = ∅ |
| C8(a) | after L2 | yes | the deletion list order shows derived before master; the pinned key's mask is still on disk |

## Write perimeter of this session
- Written: `docs/implementation/handoffs/reviewer/handoff_NE13_native_outputs_projection_r0.md` (this file).
- No code, plan, intention, prompt or tracker edited. No commit. No archgraph delta.

## Appendix (non-authoritative)
Not provided: this projection produced findings, not a skeleton. The implementer receives the amended plan only.
