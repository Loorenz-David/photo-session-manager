---
plan: NE13_native_outputs
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# NE13 · Native outputs — review r1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `9a033bee` exists. Passed.

## Verified correct
- **Perimeter.** `git show --stat 9a033bee` lists the 19 paths the implementer handoff declares: 16 code and test files,
  2 guide files, and the plan file (Tracker line and Review log only, diff checked). There are no extra or missing paths.
  The tree after the checkpoint changed pipeline docs only.
- **Checks (run by the reviewer on code tree `9a033bee`).**
  - `cargo test -p psm-testkit --test suite -- native::ne13_outputs::`: 15/15.
  - `native::` plus `p09`, `p13`, `p14`, `p29`, `p30`, `p61`, `p62`, `p69` and `a10`: 283/283.
  - `cargo test -p psm-core -p psm-infra -p psm-integrations --lib`: green, including `mc_nd10_native_output_name`.
  - clippy `-D warnings` and `cargo fmt --check`: clean.
  - No UI file changed, so the implementer's full stamp stands (workspace suite, npm build/test, typecheck). Its 19
    detached-spawn failures were re-run in the foreground and passed.
- **Renderer (C2).** `render_output` and `render_frame` share `render_samples`. It takes 3 or 4 channels and skips alpha
  in the index remap. Samples are linearised in place, so there is no second full-size copy (L8). C2(a) feeds the same
  decoded samples as RGBA16 and gets byte-equal JPEGs.
- **Native branch (C1, C3, C5, C6).**
  - `begin_target` sends a native target to `begin_native_target` before the master branch and the editor wait (L16).
  - `output_start` resolves without queueing, and a pinned photo keeps its stored recipe. The key is
    `render_key(hash, "off", Output)` (L10).
  - A cached file is copied by name. A missing file gets one `render_output` row with `native: true`.
  - `NativeOutputs::output` calls `render_now(…, Output, …)`. A photo with no stored values gets the default framing of
    the finished size (L11). Metadata comes from `read_master(raw)` (L6).
  - The file is committed through temp + rename, with an engine sidecar.
  - `prune` removes older keys and their sidecars; the other slot of the same key stays.
  - NE12's refusal is gone; no reference to it remains in Rust or TypeScript.
- **PC-4 (C4).**
  - `DevelopService::generations` reads the develop row for a native photo and `raw_state` otherwise.
  - It feeds the run's `retouch_gens` snapshot (and through it `replacement_candidates` and the link's `retouch_gen`),
    the manifest's `adjusted_gen` and `staging_current` (L3 a, b). `prepare_masters` skips native photos (L3 c).
  - When a person changes a native photo, `retouch_gen` and the session's `change_seq` both rise (`commit_in`).
  - Look, baseline and session-layer changes re-resolve following photos eagerly (`propagate`), so comparing `adjusted`
    is correct today (see note 1).
- **Storage (C8).**
  - `Derived` sits between `PreviewExport` and `Master`, with a comment explaining why (L2). It has the budget-only rule
    `budget_derived`.
  - Pinned masks are left out at the scan and checked again at deletion.
  - `allowed` accepts only paths under `derived/`.
  - `delete_denied`, `item_files` and `allowed_item_file` now walk `derived/`.
  - The wiring is in `App` (`with_develop`, `StorageLocations.derived`, `export.set_develop`).
- **Tests.** Every row is observed at its boundary, and each test fails on a wrong outcome:
  - C1(b): the threshold excludes both the blue field and the red-blue edge.
  - C1(c): the exact allowlist, no GPS-context tag, no LensModel, Orientation = 1. The fixture writes a real `eXIf`
    chunk.
  - C3(c): the pinned photo follows the look that gets a new revision, so a missed pin would rename its file.
  - C4(a): photos 1 and 3 carry `retouch_gen > 0` before the first publish (L4). Photo 2's second upload equals the
    current output and differs from the first.
  - C4(b) and C4(c): `change_seq` is unchanged, no upload, link revisions unchanged (L5).
  - C6(a): engine starts and `render_output` rows are counted.
  - C7(a): `fail_all` and an empty op list after the session is selected.
  - C8(a): the exact order and rule names.
  - No orphan tests, and no tests coupled to the implementation.
- **Assumptions.** Read against 10M MC-ND10, MC-ND11 §2 and MC-ND12 §5 and against 10F. None contradicts the
  intention; all are told to the owner in the narrative.
- **H1–H8.**
  - H1: publish confirmation is unchanged.
  - H2: derived deletion is limited to `derived/` and no RAW is touched.
  - H3: pixels go through the engine and the MC-28 renderer, with one encode.
  - H4: the cache key is the file name, with temp + rename commits.
  - H7: no device or platform concept in core.
  - H8: no Tauri in the services.
  - No live service is called.

## Findings
None blocking.

## Notes written to backlog
1. `publish.rs::staging_current` compares only `adjusted` for native photos, although the manifest now records
   `render_key`. This is safe while resolves are eager. A lazy resolve path would let an old staged native output pass as
   current. → NE16.
2. The storage report has no derived-bytes figure (assumption 6, 10F §4 optional). → NE14 or the storage screen's next
   phase.

**Carry-forward.** Note 1 → NE16 (the perspective joins the output key). Note 2 → NE14.

**Lessons for the plans.** C1(a)'s "at full size" cannot be observed through `DevelopRequest`, which carries only the
purpose. Later rows about output size should name `Finished`'s dimensions at the lane boundary.

**Probe declaration.** No production file was edited, not even temporarily (flow §4). The only files written are this
handoff, the narrative, the plan's Tracker line and Review log, and one backlog entry.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
