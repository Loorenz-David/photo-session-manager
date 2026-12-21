---
phase: NE13_native_outputs
title: Native outputs — each output rendered once from the RAW in memory, no master file, export and publish for native sessions, 07B replacement fed per photo, and the storage kinds
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED, no owner cards; L1–L17 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE12_native_source]
---
# NE13 — Native outputs (book `10M` MC-ND10 §1–§3, MC-ND9 §5–§7; `10K` NS5, NS6, §What the photographer gets 6; M-ND7)

**Tracker:** APPROVED (2026-12-21, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 19 declared paths (`9a033bee`); `ne13_outputs::` 15/15, related export/publish/storage/native modules 283/283, core+infra+integrations unit tests, clippy, fmt green (reviewer run, code tree `9a033bee`); all 15 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; no assumption contradicts the book; 2 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE12_native_source.md` reads APPROVED.)

## Goal
A native session exports and publishes: every output is rendered from the RAW (develop → look → framing → one encode)
through the lane at purpose `output`, no master TIFF exists for a native photo, a published native photo is replaced
exactly when a person changed it, and none of it calls the editing provider.
**Not here:** the perspective in outputs (NE16); clean-up in outputs (SC4–SC6: the render key's `cleanup` is `"off"`
here); timings and the readiness report (NE14).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.5, §4.6, **§5 PC-3, PC-4, PC-6**, §7.5 · book `10M`
**MC-ND10**, **MC-ND9 §5–§7**, MC-ND11 §2–§3, MC-ND14 §3, MC-ND15 §3–§4 · book `10K` NS5, NS6 · book `10D` MC-28 (the
render contract, cache key, "a stale output is never exported or uploaded") · book `07B` MC-21 · book `07A` MC-10 · book
`10F` (kinds, rule 2, rule 3) · `crates/integrations/src/render_output.rs` (`RenderOutputJob`),
`crates/infra/src/imaging/{render.rs, metadata.rs}`, `crates/infra/src/media_store.rs` (`OutputFiles`),
`crates/core/src/ports/images.rs` (`OutputStore`), `crates/core/src/services/{export.rs, publish.rs,
prepare_masters.rs}`, `crates/core/src/mechanisms/{publish.rs, staleness.rs, cleanup.rs}`.

## Files expected to change
`crates/infra/src/imaging/render.rs` (`render_frame`), `crates/infra/src/imaging/metadata.rs` (EXIF from the RAW's
info), `crates/infra/src/media_store.rs` and `crates/core/src/ports/images.rs` (the native output name),
`crates/integrations/src/render_output.rs`, `crates/integrations/src/develop/{render.rs (new), mod.rs}`,
`crates/core/src/services/{develop.rs (generations reader), export.rs, publish.rs, prepare_masters.rs, storage.rs}`,
`crates/core/src/mechanisms/cleanup.rs` (`CleanupKind::Derived`, appended), `crates/core/src/ports/develop.rs`,
`crates/infra/src/sqlite/develop.rs`, `crates/testkit/tests/suite/native/{mod.rs, ne13_outputs.rs}`,
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`imaging::render::render_frame(pixels, values, slot, format, metadata, dest)` (MC-28 steps 2–8 on pixels in memory);
the output name function of `OutputFiles` for a native photo.

## Tasks (in order)
1. `render_frame`: `render_output` becomes "decode the master, then `render_frame`"; the existing P29 tests stay green
   unchanged (the refactor moves no pixel).
2. Native branch of `RenderOutputJob`: for a native photo, `DevelopLane::render_now(photo_id, Output)` (purpose
   `output`, full size, one at a time) → the engine's full-resolution pixels → `render_frame` with the photo's
   composition, slot and format → `outputs/<pk2>/<pk>/<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg`. Metadata from
   the RAW's EXIF through the same allowlist. A pinned photo renders its stored `resolved_json` (MC-ND9 §6). The engine
   identity used is recorded with the output row (MC-ND11 §2).
3. No master for a native photo: `prepare_masters` skips native photos; export and publish do not wait for one.
4. Staleness: `DevelopService::generations(photo_id)` (PC-4) feeds `is_stale`, the output cache check and
   `replacement_candidates`' `raw_retouch_gens` for native photos; a stale output is re-rendered before it is exported
   or uploaded, never used.
5. Export and publish of native sessions: `ExportService` and `PublishService` take outputs from the branch of task 2;
   the "needs Capture One" precondition applies only to Capture One-sourced photos; NE12's temporary export refusal is
   removed.
6. Storage (10F): native previews count as kind `PreviewExport`; derived files are a new kind `Derived`, cleared by the
   budget before masters, except files a pinned photo references (MC-ND12 §5); the `outputs` names of both forms are
   recognised by the scan.
7. Guide: the output path; change-impact row "a caller that asks whether an output is stale".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE13·C1(a) | `TestApp` export of a native session, the files | one photo, default framing, one export format | one output named `<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg`; its pixel size = the format's; it decodes; no file under the masters directory for the photo; the lane request's purpose was `output` | MC-ND10 §2–§3, 10K NS5 |
| NE13·C1(b) | same, pixel content | the `SyntheticScene` (a red field left, blue right) framed to its left half | the output is red throughout (the framing was applied to the developed pixels by the MC-28 renderer) | MC-ND10 §3, 10D MC-28 |
| NE13·C1(c) | same, metadata | a RAW whose info carries camera, lens and a GPS position | the output holds the allowlisted fields and no GPS, exactly as a Capture One output of the same allowlist test does | MC-ND10 §3, 10D MC-28 |
| NE13·C2(a) | `render_frame` against `render_output` | the same pixels given once as a master file and once in memory, same values, slot and format | byte-equal JPEGs | MC-ND10 §3 |
| NE13·C3(a) | two rows on one RAW, both exported | different photo layers | two output files, each named with its own `uid12` and render key, with different pixels | MC-ND10 invariant, M-ND10 |
| NE13·C3(b) | re-export after one change at a time | resolved hash changed; composition revision changed; output format changed | each gives a new file name; the previous output is not used for the new export | MC-ND10 invariant, M-ND10 |
| NE13·C3(c) | a `pinned` photo's output after changes elsewhere | a new look revision, a new baseline, a new session layer, another photo adjusted | its output file's name and bytes are unchanged | MC-ND10 invariant, M-ND5, M-ND9 |
| NE13·C4(a) | publish a native session (`with_fake_shop`), then act, then `PublishService::preview` | after a confirmed publish: a person's exposure change on photo 2 of 3 | the session is dirty; the next run replaces exactly photo 2's link; photos 1 and 3 are untouched on the shop | MC-ND9 §5, 07B, M-ND9 |
| NE13·C4(b) | same | after a confirmed publish: a new look revision (photos are pinned) | nothing is dirty; `preview` proposes no replacement | MC-ND9 §3, M-ND5 |
| NE13·C4(c) | same | a native change on a copy of the RAW in another session | `raw_state` is unchanged; the first session is not dirty and proposes no replacement | MC-ND9 §5, M-ND9 |
| NE13·C5(a) | export while an output is stale | the photo layer changed after an output was rendered | the export waits for the re-render and writes the new pixels; the old file is never copied to the export folder | MC-ND10 §3, 10D MC-28 |
| NE13·C5(b) | `ExportService` | an export of `following` native photos | they are still `following` (export does not pin) | MC-ND9 §7 |
| NE13·C6(a) | two exports of the same state | nothing changed between them | the second renders nothing (no lane request) and the files are byte-equal | MC-ND10 §1, M-ND11 |
| NE13·C7(a) | `TestApp::with_fake_shop`, provider `fail_all`, operations recorded from after the session is selected | a native session: three arrivals, previews, export, publish preview, confirm, upload | every step completes; the shop holds the three images; the provider's operation list is empty | MC-ND14 invariant, M-ND7, M-ND14 |
| NE13·C8(a) | `StorageService::tick` under a low budget | derived files of an unpinned and of a pinned photo, masters of a Capture One photo | the unpinned photo's derived files are cleared before any master; the pinned photo's mask stays | MC-ND12 §5, 10F rule 3 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Where the engine identity used for an output is recorded (a column on the output row or a sidecar row).
- Whether the full-resolution pixels pass to `render_frame` as 16-bit linear (as the master path decodes to) or as the
  engine's finished 8-bit (16-bit linear keeps MC-28's "resize in linear light"; one 16-bit copy at most, MC-ND15 §4).
- The export progress wording while a native output renders.

## Manual try-out (owner; about 8 minutes; Capture One closed)
1. With `"development": {"source": "native"}` still set (NE12), open the native session you made, or make one.
2. Frame one photo differently, adjust another's exposure in the Look section.
3. **Export** the session: files appear in the export folder within a few seconds per photo, with your framing and
   adjustments.
4. **Publish** the item to the shop as usual. Check the product: the photos are the native ones.
5. Change one published photo's exposure: the session shows as changed; Publish offers to replace that one photo only.
6. Capture One was never opened.

## Guide files
`docs/guide/02_architecture.md` (§Native development: outputs from the RAW, no master),
`docs/guide/04_change_impact.md` (rows: "who reads generations", "storage kinds").

## Notes
- C7(a) is M-ND7's behaviour test; its two production weeks are operational (NE15 and NE20 try-outs).
- Projection: PC-4's single reader against every staleness call site (`grep -rn "adjusted_gen\|retouch_gen" crates/core/src`);
  MC-28's eight steps against `render_frame`'s input.
- M-ND5's "within 1 LSB" on the real engine is NE3·C6 and NE7·C8 (class C); here the fake proves the keys and the path.

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE13_native_outputs_projection_r0.md` (L1–L17, findings F1–F9; no owner cards).
Every proposed routing is accepted; the binding wording:

- **L1 (F1).** Strike Task 6's "native previews count as kind `PreviewExport`". Native previews are app cache
  (`previews/`), never a clean-up candidate; the storage report already counts them in `preview_cache_bytes`.
- **L2 (F2).** `CleanupKind::Derived` is inserted **between `PreviewExport` and `Master`** (the enum's declaration order
  is the removal order, so it is exempt from the append-only rule; say so in a comment). Derived files are cleared by
  the budget only, never by a routine rule; a pinned photo's mask (`DevelopStore::pinned_mask_rows`) is kept until its
  item is cleared. `StorageLocations` gains `derived`; item clearing (`item_files`), denied-photo deletion and
  `allowed_item_file` also walk `derived/`. The logged rule name for a derived deletion is the implementer's choice
  (e.g. `budget_derived`).
- **L3 (F3).** PC-4's generation reader feeds exactly these sites: (a) the export run payload's `retouch_gens` snapshot
  (`export.rs` ~600–607), which feeds both `replacement_candidates` and the link's recorded `retouch_gen` in
  `publish.rs`; (b) the `manifest.json` entry's generation (`export.rs` ~608/967) and `staging_current`
  (`publish.rs` ~776), which for a native photo record and compare the output's render key (or the reader's
  `adjusted`) so a stale staged native output is never judged current; (c) `prepare_masters::next` skips native photos.
  The Capture One preview `is_stale` callers (`previews.rs`, `missing.rs`, `prepare_masters.rs:156`) stay on
  `raw_state`. The output cache needs no generation: the name carries the render key.
- **L4.** C4(a) adds: photo 2's new upload is the new render (its bytes differ from the first upload's and equal the
  current output file); photos 1 and 3 get no new upload. Its fixture gives photos 1 and 3 `retouch_gen > 0` before the
  first publish (one Develop-natively or adjustment each), so a link recording 0 would be caught.
- **L5 (F5).** C4(b) and C4(c)'s outcome: the session's `change_seq` is unchanged (not dirty); after a confirmed run every
  link's `revision` is unchanged and the fake shop received no upload. C4(c) keeps "`raw_state` unchanged".
- **L6 (F6, route A).** Native output metadata is read from the RAW file with `metadata::read_master(raw)`.
  `SyntheticScene` writes an `eXIf` chunk before `IEND` holding Make, Model, LensModel, DateTimeOriginal and a GPS IFD
  (add `crates/testkit/src/fake_develop.rs` to Files). C1(c)'s exact outcome: Make and Model equal the scene's; no GPS
  field; no LensModel; every tag is in P29 C5(a)'s `allowed` list; Orientation = 1. Whether `kamadak-exif` reads the
  A7R V ARW is the orchestrator's check on `PSM_TEST_RAW` (never a committed file).
- **L7 (F7).** The engine identity (MC-ND11 §2) is recorded as an `engine` member of the output's `manifest.json` entry;
  C1(a) adds: the manifest entry's `engine` equals the fake engine's identity.
- **L8 (F8).** Delegated choice 2 is restated: `render_frame` takes the engine's `Finished` (`Rgba16`, sRGB-encoded) by
  value and converts to linear in place; no second full-resolution copy (MC-ND15 §4). C2(a) feeds the master's decoded
  samples in that same form.
- **L9 (F9).** C1(a)'s last clause reads: the engine's develop request had `RenderPurpose::Output` at the scene's full
  size (`FakeDevelopEngine::calls()`). The scene's long edge exceeds the format's `long_edge`.
- **L10.** The name's `h<render12>` is `render_key(resolved_hash, "off", RenderPurpose::Output)` (MC-ND10 §1), not
  `photo_develop.render_key`.
- **L11–L14, L17 (delegated).** L11: default framing of a native photo with no stored values comes from the finished
  frame's size (`RawInfo`'s oriented size). L12: `develop/render.rs` calls `psm_infra::imaging::render::render_frame`
  directly (recommended). L13: a new `OutputStore` method for the native name (e.g. `native_path(...)`), unit-tested as
  a core mechanism. L14: `DevelopService::generations` returns e.g. `Generations { adjusted, rendered, retouch }`.
  L17: write the three guide rows named across Task 7 and §Guide files.
- **L15.** Files adds `crates/integrations/src/lib.rs` and `crates/testkit/src/fake_develop.rs`; optionally
  `crates/core/src/domain/storage.rs` if the report gains derived bytes (10F §4).
- **L16.** Task 5's "the 'needs Capture One' precondition" reads: native targets never enter `begin_target`'s master
  branch or its editor wait (`capture_one_needed`).

## Review log

### 2026-12-21 · implement r1 (opus — the prompt named actor `codex`; this session ran on Claude Opus 5.5)
**Built.** A native photo's output comes from its RAW: at an export run's start each target is marked native
(`store.is_native_photo`); `ExportService::begin_native_target` asks `DevelopService::output_start` for the photo's
current resolved recipe and its output render key (`render_key(resolved_hash, "off", Output)`, L10), copies the cached
file when `OutputStore::native_path` already exists (no engine call), else queues `render_output` with `native: true`.
The job's native branch (`integrations/src/develop/render.rs::NativeOutputs`) renders through
`DevelopLane::render_now(…, LanePurpose::Output, …)`, frames and encodes with the new
`imaging::render::render_frame` (MC-28 steps 2–8, shared body `render_samples` with `render_output`), metadata from
`metadata::read_master(raw)` (L6), and commits to `outputs/<pk2>/<pk>/<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg`
(`media_store.rs::native_output_name`, L13) with the engine identity in `<output>.engine.json`, copied into the
manifest entry's `engine` (L7); `native_output_ready` records the render key and adjusted generation. The run-start
refusal of native photos is removed; native targets never enter the master branch or the editor wait (L16).
`DevelopService::generations` (`Generations { adjusted, rendered, retouch }`, L14) is the one reader (PC-4), used by
the export's `retouch_gens` snapshot, the manifest's `adjusted_gen` and publish's `staging_current` (L3);
`prepare_masters` skips native photos. Storage: `CleanupKind::Derived` between `PreviewExport` and `Master` (L2),
`StorageLocations.derived`, budget-only rule `budget_derived`, pinned masks (`pinned_mask_rows`) never candidates; the
three item walks include `derived/`. `SyntheticScene` writes an `eXIf` chunk (Make, Model, LensModel,
DateTimeOriginal, GPS IFD). Guide 02 and 04 updated.
**Assumptions.** (1) Choice 1: the engine identity is a sidecar `<output>.engine.json` beside the output, pruned with
it, read back on a cache hit so the manifest's `engine` is always filled. (2) Choice 2 (L8): `render_frame` takes
`Finished` by value (Rgba16 sRGB; Rgba8 is widened) and linearises in place; `render_output` calls the shared body on
its decoded RGB samples instead of building an RGBA copy. (3) Choice 3: export progress wording is unchanged (the
existing running/done states). (4) A split photo renders once per slot; a job whose file already exists does not
render. (5) Default framing of a native photo without stored values comes from the finished frame's size (L11).
(6) The storage report gains no derived bytes (L15 optional). (7) L9's "at full size": the develop request carries
only the purpose; the fake's `Output` purpose is the full size, so C1(a) asserts the purpose on both calls.
(8) C1(b)'s "red throughout" is r ≥ 200 and g, b ≤ 80 per pixel (the fake's look and JPEG leave g ≈ 51).
**Deviations.** None beyond L15's added files (`integrations/src/lib.rs`, `testkit/src/fake_develop.rs`);
`ports/develop.rs` and `sqlite/develop.rs` needed no change. The full suite run was detached by the tool after 10
minutes; its 19 process-spawning failures ("Bad file descriptor": `p54`, `p55`, `p57`, `p60`, `p63`,
`ucn_settings_log`) passed when re-run in the foreground (32/32).

### 2026-12-21 · review r1 (opus) — APPROVED_WITH_NOTES
**Perimeter.** `git show --stat 9a033bee` = the handoff's 19 declared paths (16 code/test files, 2 guide files, the plan's
Tracker line and Review log); no extra or missing path; tree since = pipeline docs only.
**Checks (reviewer run, code tree `9a033bee`).** `--test suite -- native::ne13_outputs::` 15/15; `native::` + `p09`,
`p13`, `p14`, `p29`, `p30`, `p61`, `p62`, `p69`, `a10` 283/283; `psm-core`/`psm-infra`/`psm-integrations --lib` green
(incl. `mc_nd10_native_output_name`); clippy `-D warnings` and fmt clean. No UI file changed; the implementer's full
stamp (workspace, npm build/test, typecheck) stands, its 19 detached-spawn failures re-run green in the foreground.
**Verified correct.** `render_frame`/`render_output` share `render_samples` (channels 3 or 4, alpha skipped; linearised in
place, L8); C2(a) byte-equality on the same samples. Native branch: `begin_target` short-circuits native targets before the
master branch and the editor wait (L16); `output_start` resolves without queueing (pinned keeps its stored recipe),
key = `render_key(hash, "off", Output)` (L10); cache hit copies by name, miss queues one `render_output` with
`native: true`; job renders through `render_now(…, Output, …)`, default framing from the finished size (L11), metadata
from `read_master(raw)` (L6), temp + rename commit, engine sidecar, prune of older keys incl. sidecars. PC-4:
`DevelopService::generations` feeds the run's `retouch_gens` (→ `replacement_candidates`, link `retouch_gen`), the
manifest `adjusted_gen` and `staging_current` (L3); a native person's change bumps `retouch_gen` + `change_seq`
(`commit_in`), look/baseline/session-layer changes re-resolve following photos eagerly (`propagate`), so the
`adjusted` comparison holds. NE12's refusal removed. Storage: `Derived` between `PreviewExport` and `Master` (L2),
budget-only `budget_derived`, pinned masks excluded at scan and re-checked at deletion, `allowed` limited to `derived/`,
three item walks extended. Tests: each row observed at its boundary and fails on a wrong outcome (C1(b) threshold
excludes blue and the edge; C3(c) pinned photo follows the look so propagation would rename it; C4(a) p1/p3 carry
`retouch_gen > 0`; C6(a) counts engine starts and job rows; C7(a) `fail_all` with an empty op list; C8(a) exact
order). H1–H8 hold (derived deletion bounded to `derived/`; RAW untouched; no Tauri in core).
**Notes (backlog).** (1) `staging_current` compares `adjusted` only for native photos though the manifest carries
`render_key` (safe while resolves are eager) → NE16. (2) The storage report has no derived bytes → NE14.

