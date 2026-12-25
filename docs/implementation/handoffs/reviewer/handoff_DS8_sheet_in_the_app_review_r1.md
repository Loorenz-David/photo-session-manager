---
plan: DS8_sheet_in_the_app
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review — DS8_sheet_in_the_app, round 1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `7895d2fb` exists. Passed. The only commit after it adds this review's prompt, so the
reviewed code tree is `7895d2fb`.

## ⚠ OWNER DECISIONS REQUIRED (0)
none

## Verified correct
- **Perimeter.** The 37 committed paths equal the handoff's list. Paths outside the plan's list are declared; the measuring page's own read
  (`drawing_get`) needs them, because C4 keeps that page's bytes while `points_get` changes.
- **Checks** (reviewer run, one cargo command at a time, no code changed):

| Command | Result |
|---|---|
| `cargo test -p psm-research -p psm-core -p psm-infra -p psm-integrations -p psm-desktop --no-fail-fast` | no failure; research 361 + 830 + 1 |
| `cargo test -p psm-testkit --test suite -- illustrator:: tape:: sheet:: p01_storage_identity::` | 417/417 |
| `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all -- --check`; `npm run typecheck` | ok |

  The full suite, `npm run build` and `npm test` were not repeated (no UI file changed); they rest on the implementer's stamp. Its 107
  failures are in 15 camera and settings-log modules that it reports passing alone. I did not rerun those modules; the diff touches none of them.

| Row | Judgement |
|---|---|
| C1 | `replace_points` takes the ends through `BareSheet::to_drawing` (`from_sheet`), `place_view` brings them back. The test puts a point on a step found in the pixels, through a crop and 3°, and reads the delivered stroke's pixels. |
| C2 | A point the crop removed is listed with no ends. Older points are compared with a separate calculation from the framed drawing's box and the sheet's box. |
| C3 | `sheet_image` and `example_render` call the engine's `draw_view` at the group's scale. The test compares every pixel with the delivered file, and only colour differs with a highlight. |
| C4 | No file of the drawing engine is in the diff. Reference, example and measuring drawing are compared byte for byte with the old functions' output, made at test time as the row allows. |
| C5 | `export` is no longer validated or read, and `drop_retired` runs where a save is merged. The test reads the saved file, with the other fields kept, for `16:9`, `4:5`, a number, and a non-object. |
| C6 | `suggested_place` serves `line_add`, `set_line_add` and the assistant's first proposal. The test asserts the exact side and row for all four cases. |

- **Older tests.** Each changed expectation names its book sentence. The removed `cr35` rows were about the shape's effect, which §32 point 1 ends;
  what remained true in that file is kept.
- **Assumptions.** None contradicts the book. Place points at the group's largest scale still shows the sheet and uses the exact inverse (MC-DI8).
- **H1–H8.** Hold. Nothing new is sent to a platform or paid for, no photo is touched, the core change holds no platform name, and Tauri stays thin.
- **Guide.** Updated in the same change; the "exported shape" row is gone.

Not checked: the running app. The implementer did not run the manual try-out either.

## Findings
None blocking.

## Notes written to backlog
1. An example taken from a piece is stored on white, so Settings › Views takes the whole picture as its outline (older than DS8).
2. A second width line drawn by hand without the assistant still starts below, while the delivered sheet puts it above.
3. No screen calls `illustration_render`; its highlight recolours a few soft-edge pixels of other lines.
4. The crossing note is still worked out on the drawing's own shape.

## Files written
This file; the plan's Tracker line and Review log; `backlog.md`; `narratives/DS8_sheet_in_the_app.md`. No production or test file was touched, there were no
probes, and nothing was committed.
