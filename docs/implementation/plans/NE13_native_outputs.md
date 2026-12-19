---
phase: NE13_native_outputs
title: Native outputs — each output rendered once from the RAW in memory, no master file, export and publish for native sessions, 07B replacement fed per photo, and the storage kinds
difficulty: high
projection: yes
implementer: default
depends_on: [NE12_native_source]
---
# NE13 — Native outputs (book `10M` MC-ND10 §1–§3, MC-ND9 §5–§7; `10K` NS5, NS6, §What the photographer gets 6; M-ND7)

**Tracker:** NOT_STARTED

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

## Review log
