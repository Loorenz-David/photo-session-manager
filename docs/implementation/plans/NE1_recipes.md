---
phase: NE1_recipes
title: Recipes — controls, layers, the resolved recipe with its canonical form and hash, the camera key, and looks, baselines and the session layer stored as immutable revisions
difficulty: high
projection: no
implementer: default
depends_on: []
---
# NE1 — Recipes (book `10M` MC-ND8; `10K` NS2, NS3, §Domain model)

**Tracker:** APPROVED (2026-12-20, opus; review r1 APPROVED_WITH_NOTES: perimeter = declared files + disclosed `cr32_query_plans.rs` (`449921ab`); NE1 24/24, cr32 22/22, core lib 340, clippy/fmt/typecheck green on `5526f41b`; all 24 rows bite; H1–H8 hold; 3 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: 10K, 10L and 10M RATIFIED,
changelog N10 and N13.)

## Goal
The data every later phase resolves and hashes: the control registry, the three mergeable layers, the resolved recipe,
its canonical bytes and hash, the camera key, and storage of looks, camera baselines and the session layer as
revisions that are never rewritten.
**Not here:** any engine or pixel (NE2, NE3); the photo's own row, pins and generations (NE4, NE6); commands and screens
(NE8–NE11); the chart fit that writes a baseline's numbers (NE18); the matched transform's fit (NE10; its slot in the
look exists here).

## Read first
`docs/process/flow.md` §4, §4A, §5, §6 · `master_plan_native.md` §3, §4.3, §4.4, §4.9, §7 · book `10M` §0 (R-N1, R-N3),
§1, **MC-ND8 in full**, MC-ND16 "Invariant" last clause · book `10K` §The adjustment set, §Domain model · book `05A`
conventions ("canonical") and MC-3 (how hashes are written) · `crates/core/src/mechanisms/hash.rs`,
`crates/infra/src/sqlite/ensure.rs` (the shape of an ensure step), `crates/infra/src/sqlite/guide.rs` (a store module).

## Files expected to change
`crates/core/src/domain/develop.rs` (new), `crates/core/src/domain/mod.rs`, `crates/core/src/mechanisms/develop.rs`
(new), `crates/core/src/mechanisms/mod.rs`, `crates/core/src/ports/develop.rs` (new: `DevelopStore` only),
`crates/core/src/ports/mod.rs`, `crates/core/src/services/looks.rs` (new), `crates/core/src/services/mod.rs`,
`crates/core/src/error.rs` (append `ControlOutOfRange`), `crates/infra/src/sqlite/ensure.rs`
(`ensure_develop_tables`), `crates/infra/src/sqlite/develop.rs` (new), `crates/infra/src/sqlite/mod.rs`,
`crates/infra/src/sqlite/store.rs` (the ensure call, last in the list), `crates/testkit/tests/suite/main.rs`
(`mod native;`), `crates/testkit/tests/suite/native/{mod.rs, ne1_recipes.rs}` (new), `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
In `crates/core/src/mechanisms/develop.rs`: `merge` (MC-ND8 §3), `resolve` (§4, §8), `canonical_bytes` (§5),
`resolved_hash` and `hash12` (§6), `camera_key` (§7), and the range check of `CONTROLS` (§2).

## Tasks (in order)
1. `CONTROLS`: one entry per control of MC-ND8 §2 with its integer unit, range and default; the same tonal controls for
   Subject and Background. Ranges the contract does not state are fixed here: exposure −500…500 (1/100 EV), temperature
   2000…15000 K, tint −1500…1500 (1/10), sharpening radius 10…500 (1/100 px), threshold 0…100 (1/10); the rest as §2
   states them. A curve, the colour-balance wheel and the colour-editor range list are each one control (one value).
2. `Layer` = the controls a layer **holds** (an explicit default is held; absent is not). `merge`, `resolve`.
3. `ResolvedRecipe` with exactly the members of MC-ND8 §4; `engine` and `analysis_key` are inputs given by the caller
   (NE2 supplies real ones; tests pass fixed values). `canonical_bytes`, `resolved_hash`, `hash12`.
4. `camera_key(make, model)`.
5. `ensure_develop_tables`: `camera_baselines`, `looks`, `look_revisions`, `session_develop` (master plan §4.4), with
   the indexes their reads need (`cr32_query_plans` stays green).
6. `DevelopStore` + `sqlite/develop.rs`; `LooksService`: create a look (revision 1), save a change (inserts `rev + 1`,
   refuses an out-of-range value), rename (the `looks` row only), read newest and read a named revision; the same for a
   baseline (`put_baseline` takes numbers; NE18 computes them) and the session layer.
7. Guide: the recipe model and the "never rewrite a revision" rule.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE1·C1(a) | `mechanisms::develop::merge` | `contrast` held by no layer | the control's default | MC-ND8 §3, M-ND8 |
| NE1·C1(b) | same | look holds exposure +31; session and photo hold nothing | 31 | MC-ND8 §3, M-ND8 |
| NE1·C1(c) | same | look +31, session +10, photo nothing; then photo −5 | 10; then −5 | MC-ND8 §3, M-ND8 |
| NE1·C1(d) | same | look +31, photo holds exposure 0 explicitly | 0 | MC-ND8 §3, M-ND8 |
| NE1·C1(e) | same | look holds an R curve of 4 points; photo holds an R curve of 2 points | exactly the photo's 2 points (no point of the look's) | MC-ND8 §3, M-ND8 |
| NE1·C2(a) | `canonical_bytes` | the same recipe built from JSON inputs with keys in two different orders and extra whitespace | byte-equal outputs; no space or newline byte; keys of every object in ascending byte order | MC-ND8 §5, M-ND8 |
| NE1·C2(b) | same | a baseline matrix holding `-0.0` and `0.1` | the bytes hold `0` for the first and `0.1` for the second (shortest round-trip) | MC-ND8 §5, M-ND8 |
| NE1·C2(c) | `LooksService::put_baseline` | a matrix holding NaN; one holding +∞ | each refused (`invalid_data`); `camera_baselines` has no new row | MC-ND8 §5 |
| NE1·C3(a) | `resolve` + `resolved_hash` | exposure +20 set in the look only; the same +20 set in the photo layer over a look that holds nothing | equal hashes | MC-ND8 §4, M-ND8 |
| NE1·C3(b) | same | for every entry of `CONTROLS` in turn: the base recipe with that one control moved by one unit inside its range | each hash differs from the base hash and from every other one | MC-ND8 §6, M-ND8 |
| NE1·C3(c) | `LooksService::rename` then `resolve` | a look renamed | the resolved hash is unchanged; `look_revisions` has no new row | MC-ND8 §4, M-ND8 |
| NE1·C3(d) | `resolved_hash`, `hash12` | any recipe | 64 lowercase hex characters = SHA-256 of `canonical_bytes`; `hash12` = its first 12 | MC-ND8 §6 |
| NE1·C4(a) | `LooksService::save` | exposure 501 (above the range) | `control_out_of_range`; no new revision; the newest revision reads as before | MC-ND8 §2, M-ND8 |
| NE1·C4(b) | same | exposure 500; exposure −500 | accepted; stored 500 and −500 (never clamped to something else) | MC-ND8 §2 |
| NE1·C4(c) | same | a curve of 6 points; a curve whose `x` values are 0, 300, 300 | each `control_out_of_range`; nothing stored | MC-ND8 §2 |
| NE1·C5(a) | `LooksService::save` then a raw read of `look_revisions` | a look at revision 1 saved with a new contrast | a row `rev = 2` exists; the row `rev = 1` is byte-equal to what it was | MC-ND8 §1 |
| NE1·C5(b) | `put_baseline`, `set_session_layer` | a second baseline for one camera; a second session layer | each inserts `rev + 1`; the earlier rows unchanged | MC-ND8 §1 |
| NE1·C5(c) | `TestApp::kill_and_restart`, then the reads | looks, a baseline and a session layer written before | the same newest revisions and values after the restart | MC-ND8 §1, H4 |
| NE1·C6(a) | `camera_key` | Make `"SONY "`, Model `"ILCE-7RM5\0\0"` | `SONY|ILCE-7RM5` | MC-ND8 §7 |
| NE1·C6(b) | same | Make `"Sony  Corp"`, Model `" ilce  7rm5 "` | `SONY CORP|ILCE 7RM5` | MC-ND8 §7 |
| NE1·C6(c) | same | Make missing; Model missing | `UNKNOWN` in both cases | MC-ND8 §7 |
| NE1·C7(a) | `resolve` | a baseline stored for `SONY|ZV-E10` only; the photo's camera key `SONY|ILCE-7RM5` | `baseline` is `null` in the canonical bytes | MC-ND8 §8, M-ND16 |
| NE1·C7(b) | same | baselines revision 1 and 2 for the photo's camera key; the photo pins none | `baseline` holds revision 2's matrix | MC-ND8 §4 |
| NE1·C7(c) | same | camera key `UNKNOWN` with a baseline stored under `UNKNOWN` by hand in the test | `baseline` is `null` (`UNKNOWN` matches no baseline) | MC-ND8 §7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The Rust shape of a control's value (an enum of integer, curve, wheel, range list) and of `Layer`'s JSON.
- Whether `look_revisions` stores a full layer or only held controls (the merge must not tell the difference).
- The exact unit and range of the colour-balance wheel and of a colour-editor range, within MC-ND8 §2's integer rule.

## Manual try-out (owner; about 2 minutes; nothing on screen yet)
1. In the repository folder: `cargo test -p psm-testkit --test suite -- native::ne1_recipes::`
2. Every line ends `ok`. This phase adds no screen: it is the recipe arithmetic the later phases stand on.

## Guide files
`docs/guide/02_architecture.md` (new section "Native development": layers, the resolved recipe, where it is stored),
`docs/guide/04_change_impact.md` (row "a new control": `CONTROLS`, the adapter's mapping, `RECIPE_SCHEMA` rule of MC-ND8 §9).

## Notes
- MC-ND8 §9: any later change to the canonical form bumps `RECIPE_SCHEMA` with a migration; stored canonical bytes of
  pinned photos are never rewritten. This phase ships schema 1.

## Review log

- **2026-12-20, implement r1 (codex).** Added the schema-1 control registry, held-value layers, merge and resolve,
  canonical JSON and SHA-256, EXIF camera key, and append-only SQLite revisions for looks, baselines and session trims.
  All 24 NE1 criterion tests pass, as does `cr32_query_plans`; build, clippy, format, typecheck and UI tests pass.
  The full Rust suite failed only on the documented `/bin/ps` sandbox process cases and Apple's Vision ANE model load.
  Assumptions: held controls are JSON values in sorted maps; `look_revisions` stores only held values in its three
  layers; Subject and Background use exposure, white balance, basic tonal sliders, saturation and curves; the wheel
  is three RGB triples of whole steps −100…100; each colour-editor range has hue 0…359 and saturation/lightness
  −100…100. The matched transform is stored as optional coefficients and fitted later. Deviation: appended the four
  new tables to the shared query-plan test's `GROWING` registry, required by that guard.
- **2026-12-20, review r1 (opus): APPROVED_WITH_NOTES.** Perimeter: `git show --stat 449921ab` = the plan's declared
  files + `cr32_query_plans.rs` (disclosed deviation, needed by the DB1 table guard) + this plan file; no production
  change after the checkpoint. Checks run on `5526f41b`: `native::ne1_recipes::` 24/24, `cr32_query_plans::` 22/22,
  `psm-core --lib` 340, clippy `-D warnings`, fmt, typecheck green; the implementer's full-suite stamp stands (only the
  documented sandbox `/bin/ps` and Vision ANE classes). Verified by reading: `merge` takes photo > session > look per
  control from `CONTROLS`, absent key = not held, explicit default held, composite values replaced whole (C1);
  `canonical_value` re-sorts every object through a `BTreeMap` (byte order, independent of serde_json's
  `preserve_order`), maps every zero number (incl. `-0.0`) to `0`, compact `to_vec`; non-finite matrix/matched refused
  before `to_value` (which would otherwise write `null`) (C2); `ResolvedRecipe` = exactly MC-ND8 §4's members, no look
  name/id/rev (C3a, C3c); C3(b) fails if any control is missing from the resolved recipe or collides; full SHA-256 hex,
  `hash12` a prefix (C3d); `validate_layers` refuses before the store transaction, so a refused save writes nothing; no
  `UPDATE`/`DELETE` on any revision table, rename touches `looks` only (C4, C5); `camera_key` = trim NULs, collapse ASCII
  whitespace, upper-case, missing/empty → `UNKNOWN` (C6); `resolve` drops a baseline whose key differs or is `UNKNOWN`
  (C7). Tables match master plan §4.4 column for column, with `(key, rev DESC)` indexes. H7 grep clean; no Tauri in
  core (H8). Assumptions within MC-ND8 §2 and the Delegated choices; none contradicts the book. Notes (backlog): registry
  insertion order, guide 02 header split, `put_baseline` accepts an unnormalised camera key (→ NE18).
