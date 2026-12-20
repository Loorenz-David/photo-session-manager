---
plan: NE1_recipes
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus
---
# NE1_recipes — review r1

**Gate.** Plan tracker read `IMPLEMENTED`; checkpoint `449921ab269adaa1546fb2fcebafd8d4285ad9e8` is in `git log`
(branch `feature/native-development`, HEAD `5526f41b`). Passed.

## Verified correct

**Perimeter.** `git show --stat 449921ab`: 20 paths = the plan's "Files expected to change" + `crates/testkit/tests/suite/cr32_query_plans.rs`
(disclosed deviation; the DB1 table-classification guard requires every new table to be classified) + the plan's
tracker/Review-log lines. Nothing missing, nothing undisclosed. `git diff 449921ab HEAD -- crates apps` is empty (the
code under review is the checkpoint).

**Checks (run once, on `5526f41b`, one cargo command at a time).** `cargo test -p psm-testkit --test suite native::ne1_recipes::`
24/24 · `cargo test -p psm-testkit --test suite cr32_query_plans::` 22/22 · `cargo test -p psm-core --lib` 340/340 ·
`cargo clippy --workspace --all-targets -- -D warnings` clean · `cargo fmt --all -- --check` clean · `npm run typecheck`
clean. The implementer's full-suite stamp stands (its only failures are the documented sandbox `/bin/ps` and Vision ANE
classes, untouched by this diff). The `ControlDefault` change made after that stamp only touches the new develop types,
which the runs above cover.

**Rows (production read, then test; "bites" = the test fails on a wrong outcome).**
| Row | Production | Test bites? |
|---|---|---|
| C1(a–e) | `merge` iterates `CONTROLS`, `photo.get().or(session).or(look)` else `default(spec)`; a `Layer` is a `BTreeMap` where a present key is held | yes: exact values asserted; C1(e) compares the whole curve value, so any point of the look's would fail |
| C2(a) | `canonical_value` rebuilds every object through a `BTreeMap` (byte order) and `to_vec` is compact; sorting is explicit, so it holds whatever serde_json's `preserve_order` setting | yes: two inputs with different key order and whitespace must give equal bytes; no space/tab/newline; re-serialisation equality |
| C2(b) | every number equal to 0.0 (incl. `-0.0`) becomes integer `0`; others are serde_json's shortest form | yes: exact substring `"matrix":[[0,0.1,0]`, no `-0` |
| C2(c) | `put_baseline` refuses non-finite matrix/ΔE before the store call (`invalid_data`); `canonical_bytes` also refuses before `to_value` (which would otherwise write `null`) | yes: code + `count(*) = 0` |
| C3(a) | layer position not in `ResolvedRecipe` | yes |
| C3(b) | `ResolvedRecipe` carries every control, fully expanded | yes: every `CONTROLS` entry moved one unit, each hash ≠ base and pairwise distinct; a dropped control would equal base |
| C3(c) | `rename_look` updates `looks.name` only; names/ids/revs are not in `ResolvedRecipe` | yes: hash equal, rev 1, revision count 1 |
| C3(d) | lowercase hex SHA-256 of `canonical_bytes`; `hash12` = `&hash[..12]` | yes |
| C4(a–c) | `validate_layers` before the transaction; integers via `as_i64` in `min..=max`, curves ≤5 points with strictly increasing x in 0…1000 | yes: codes, newest revision unchanged, counts |
| C5(a–b) | only `INSERT` with `MAX(rev)+1` inside one transaction; no `UPDATE`/`DELETE` on revision tables; PK `(id, rev)` | yes: rev 2 present, rev 1 bytes equal, newest reads new value |
| C5(c) | SQLite, read back after `kill_and_restart` on a fresh store | yes |
| C6(a–c) | `trim_end_matches('\0')`, `split_ascii_whitespace().join(" ")`, ASCII upper-case; missing or empty → `UNKNOWN` | yes: exact strings |
| C7(a–c) | `resolve` keeps a baseline only when `camera_key != "UNKNOWN"` and keys are equal | yes: canonical `baseline` is `null`; C7(b) matrix value of rev 2 |

**Contract checks.** `ResolvedRecipe` members = MC-ND8 §4 exactly (`schema, camera_key, baseline, develop, subject,
background, matched, lens_correction: true, engine, analysis_key`). Ranges = MC-ND8 §2 plus the plan's Task 1 fixes
(exposure ±500, temperature 2000…15000 nullable, tint ±1500 nullable, radius 10…500, threshold 0…100). Tables =
master plan native §4.4 column for column, with `(key, rev DESC)` indexes; cr32 green. `ControlOutOfRange` appended
at the end of `Error` and its code table.

**Hard constraints.** H1, H2, H5, H6 not touched. H3/H7: no pixel code; the H7 grep (`objc2_core_image|objc2_vision|CIRAW|VNGenerate`
over core/infra/integrations/src-tauri) is empty; the camera key is a generic EXIF string. H4: each write is one
transaction; a refused write stores nothing; revisions survive a restart. H8: core has no Tauri/HTTP/UI dependency. No
secrets, no live services.

**Assumptions (none contradicts the book; reported to the owner in the narrative).** Held-only storage of look
revisions (a Delegated choice; merge-equivalent). Subject/Background = exposure, white balance, the six basic tonal
sliders, saturation and curves (the smallest reading of "the same tonal controls"). Wheel = three RGB triples −100…100;
colour-editor entry = hue 0…359, saturation/lightness −100…100 (Delegated choice, integer rule respected). Matched slot
= optional coefficients, fitted in NE10.

## Findings

None blocking (B1–B4).

## Notes written to backlog

Appended to `docs/implementation/backlog.md` under "NE1_recipes reviewer r1":
1. `put_baseline` stores any camera-key string as given (unnormalised, even `UNKNOWN`) → a baseline no photo matches, silently. **Carry to NE18** (normalise or refuse at the service).
2. Registry order: `mod native;` inserted alphabetically and the four `GROWING` rows at the head of the list, against master plan native §3's append-at-end rule (merge-conflict risk only).
3. Guide `02_architecture.md`: the NE1 section splits the file's header (the "Paths below are real at P70" sentence now follows it).

| Note | Destination |
|---|---|
| 1 | NE18 (baseline fit writes baselines) |
| 2 | next phase touching `suite/main.rs` / cr32 (any NE phase) |
| 3 | next phase updating `docs/guide/02_architecture.md` (NE4) |

**Lesson for the plans.** None blocking. Row C5(a) "the row rev = 1 is byte-equal" was proved on the `global` column;
a plan wanting the whole row should say "every column".

**Probe declaration.** No production or test file was edited; no probe applied. Files written: this handoff, the plan's
tracker line and Review log entry, `docs/implementation/backlog.md` (append), `docs/implementation/narratives/NE1_recipes.md`.
Test runs created temp databases only (cleaned by the test harness).

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
