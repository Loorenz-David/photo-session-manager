# Drawing sheet and dimensions at session creation — master plan (v1, 2026-12-24)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, registry §6, environment
§7), `master_plan_illustrator.md`, `master_plan_tape.md`, `master_plan_settings.md` (the Settings kit) and wins over
them on a name listed here. Process: `docs/process/flow.md` with the deltas of §3. Planner: Claude Opus
(`pipeline-planner`). Branch `feature/drawing-sheet`. Running log: `STATUS_sheet.md`. Run order: `phases_sheet.txt`.

## 1. Goal
1. Every drawing the shop receives is a 1600 × 1600 PNG sheet; one product's drawings share one scale, stand on the same
   floor line and carry numbers and lines of one size (book `08D` §32, §32A, §32B).
2. New session goes on into measuring, so that the values the sets and the drawings need exist before the first shot
   (book `10I` rules 17–22, MC-MT15…MC-MT20).

Plans cite the book and do not restate it. **Where the book and this file differ, the book wins and this file is
amended.** Inside the book: §32B (E51) wins over §32A, which wins over §32.

**Not in this track:** a switch "Spans the whole piece" (withdrawn, E51); any check of a drawing's proportions; new view
types; any change to the style, check or spots calls; the look of the numbers (house look §16 stays); deleting the old
composition (examples, reference drawings and the measuring page keep it, MC-DI13).

## 2. Sources of truth
| Content | Where |
|---|---|
| The sheet: decisions; contracts MC-DI6…MC-DI13; "Drawn at" | book `08D_dimension_illustrator.md` §32; §32A; §32B |
| Dimensions at session creation: rules 17–22; contracts MC-MT15…MC-MT20 | book `10I_measuring_tape.md` |
| Which template set is in use | book `10G_shooting_templates.md` §11 |
| Measurements M-DI8…M-DI15, M-MT10…M-MT12 | book `14_measurement_ledger.md` |
| Names | §4 of this file |
| Planner contracts PC-1…PC-8 | §5 of this file |
| Tasks, criteria, Review log | `plans/DS*.md` |

## 3. Standing rules (flow.md applies; these add to it)
- One plan file per phase, at most 8 criteria; the gate is the **Tracker** line of the plan files in `depends_on`.
- Criterion rows are `DS<n>·C<m>`, with `(a)`, `(b)` for a row's cases; tests are named `ds<n>_c<m><letter>_<slug>`. One
  behaviour test per row at its boundary. Unit tests only for the functions under **Core mechanisms**.
- **No call in the suite.** OpenAI, Vision, Shopify and the tape are fakes. A row that says "zero calls" counts the
  fake's calls.
- **Declared re-derivations.** A phase that changes an older test's expected result lists it in its handoff, with the old
  and new outcome and the book sentence that changes it. An older test is never loosened or deleted without that line.
- **One function per question.** Size of a view, "is it filled", scale group and seen-from-above are answered in
  `mechanisms/drawing_size.rs` only (PC-1). A second implementation, in Rust or TypeScript, is a blocking finding.
- **Public repository:** no owner photo, value or path in a fixture. Drawings under `crates/illustrate/fixtures/` or drawn
  by the test.
- Commit named paths only; `docs/guide/` is updated in the same change; reviewer notes go to `backlog.md`.

## 4. Names (registry; exact)
### 4.1 Core (`crates/core/src/`)
| Name | Where | Phase |
|---|---|---|
| `DrawnAt { horizontal: Vec<String>, vertical: Vec<String> }` (attribute keys, 1 or more each) | `domain/dimension_guide.rs` | DS1 |
| `GuideView.drawn_at: Option<DrawnAt>` (`None` = not confirmed); `GuideSetChange.drawn_at: Option<DrawnAt>` (`None` = follows the Original) | `domain/dimension_guide.rs` | DS1 |
| `FieldValues` (value, declared units and count value per key), `ViewSize::{NotSet, Missing(Vec<String>), Sized { width, height }}` (tenths, `i64`) | `mechanisms/drawing_size.rs` (new) | DS1 |
| `field_tenths`, `size_filled`, `view_size`, `scale_groups`, `ScaleGroup { kind, view_ids, widest, tallest }`, `GroupKind::{Main, Extended, Detail(i64)}`, `seen_from_above`, `suggest_drawn_at`, `exported_views` | same | DS1 |
| `DimensionGuideService::{view_drawn_at_set, set_view_drawn_at_set, drawn_at_view}` | `services/dimension_guide.rs` | DS1 |
| `DeliveredFormat::{Webp, Png}` with `ending()`, `media_type()` | `domain/illustration.rs` | DS5 |
| `UploadFormat::Png`; `FrozenIllustration.format` (absent = `webp`) | `domain/publish.rs` | DS5 |
| `PublishDrawings::bring_up_to_date(session_id) -> Result<HashSet<i64>>` (ids still not what the plan says; empty for an exempt session; fails closed) | `services/publish.rs` | DS9 |
| `measuring_fields`, `ordered_steps`, `required_keys`, `blocking`, `sequence_page` | `mechanisms/measuring.rs` | DS11, DS12 |
| `RunOrigin::{NewSession, Tool}`; `RunView.origin`, `RunView.blocking`; `StepView.required` | `domain/measuring.rs` | DS12 |
| `NoticeCode::StepsChanged` (`steps_changed`) | `domain/measuring.rs` | DS11 |
| `StepView.chooses_set: bool`, `StepView.late: bool` (and their DTO fields); `Position`/`LastWrite` = `{ key, entry, … }` without `step` | `domain/measuring.rs` | DS11 |
| `AppEvent::ItemValuesChanged { item_id }` (internal; emitted by `KeptViews::item_changed` before its `started()` check) | `events.rs` | DS11 |
| `Error::StepGone` (`step_gone`, 409), `Error::ValuesMissing { labels }` (`values_missing`, 409) | `error.rs` | DS11, DS12 |
| `Error::ViewNotReady { state, names }` (`view_not_ready`, 409; `state` = `not_set_up` \| `waiting_values`) | `error.rs` | DS6 |
| `PublishDrawings::waiting(session_id) -> Result<HashSet<i64>>` (illustration ids whose view is not set up or waiting; MC-DI12 exception applied; fails closed) | `services/publish.rs` | DS6 |

### 4.2 Engine (`crates/illustrate/src/sheet/`, new; no `psm-*` dependency)
| Name | Phase |
|---|---|
| `mod.rs`: `SHEET = 1600`, `FLOOR = 1360`, `CENTRE = 800`, `MARGIN = 100`, `Position::{Standing, FromAbove, Detail}`, `Fit { x0, y0, width, height, source_box, factor_x, factor_y }` | DS3 |
| `fit.rs`: `silhouette_box`, `fit`, `to_sheet`, `from_sheet`, `place_piece` | DS3 |
| `png.rs`: `sheet_png` | DS3 |
| `lines.rs`: `SheetMetrics`, `sheet_rows`, `lay_out`, `SheetLayout`, `sheet_svg(&SheetLayout) -> String`, `draw_sheet(piece: &RgbaImage, &SheetLayout) -> RgbaImage` · `text.rs`: `number_box` (oriented `{centre, half, angle}`) · `scale.rs`: `find_scale(views: &[ScaleView]) -> GroupScale`, `ScaleView { id, size_cm, position, piece, lines }`, `GroupScale { scale: Option<f64>, too_many: Vec<i64> }` (amended 2026-12-24, DS4 projection L1/L11) | DS4 |
| Direct dependency `png = "0.18"` in `crates/illustrate/Cargo.toml` (0.18.1 is already in `Cargo.lock`) | DS3 |

### 4.3 Research (`crates/research/src/illustrator/`)
| Name | Phase |
|---|---|
| `sizes.rs` (new): reads guide, values, units and counts of a session into `FieldValues` | DS6 |
| `sheet_plan.rs` (new): `SheetPlan`, `ViewPlan`, `ViewWait::{NotSet, TooManyLines, WaitingForShot(i64), WaitingForValues(Vec<String>)}`, `sheet_key`, `recompose_session` | DS6 (`ViewWait`), DS7 |
| `redo.rs` (new): `RedoPublished`, `RedoStatus { running, total, redone, attention: Vec<RedoAttention { session_id, title, needs }> }` | DS9 |
| `LAYOUT_VERSION = 4` | DS7 |

### 4.4 Storage (idempotent steps in `crates/infra/src/sqlite/ensure.rs`; `p01_storage_identity` names them)
| Table | Column | Phase |
|---|---|---|
| `dimension_guide_views`, `dimension_guide_set_views`, `dimension_guide_set_changes` | `drawn_at TEXT` (JSON of `DrawnAt`, NULL as in §4.1) | DS1 |
| `illustrations` | `file_format TEXT NOT NULL DEFAULT 'webp'`; `sheet_key TEXT` (NULL = not on the sheet) | DS5 |

`publish_items.frozen_illustrations` stays one JSON column; its entries gain `format`. `illustrations.export_shape` stays
in the table and is no longer read or written after DS8. No new table.

### 4.5 Commands, routes, events, settings
| Name | Kind | Phase |
|---|---|---|
| `dimension_guide_view_drawn_at_set(view_id, drawn_at)`, `dimension_guide_set_view_drawn_at_set(set_id, view_id, drawn_at)` | command, through `guide_save` | DS1 |
| `dimension_guide_drawn_at(item_type, set_id)` → per view `{ view_id, drawn_at, follows_original, sizable, reason, suggestion }` | command (READ) | DS1 |
| `illustrator_redo_published()`, `illustrator_redo_status()` | command (ACTION, READ) | DS9 |
| `AppEvent::IllustratorRedoChanged` → `illustrator_redo_changed` | event | DS9 |
| `measuring_choose`, `measuring_type`, `measuring_count` and their phone routes take `key`, not `step` | changed command, changed route | DS11 |
| `session_sequence_begin(session_id, from)`, `from` = `new_session` \| `dimensions_to_take` → `{ page, measuring }`, `page` = `properties` \| `dimensions` \| `session` | command | DS12 |
| `POST /api/phone/v1/sessions/{id}/sequence`; `sessions/start` answers `page` and `measuring` too; `FEATURES` + `"session_sequence"` | phone | DS12 |
| `SessionViewResponse.dimensions_to_take: Vec<String>`; the same field in the phone's feed | field | DS12 |
| `illustrator.export.shape` | settings key removed | DS8 |

New card states (`IllustrationCard.state`): `not_set_up`, `waiting_values`, `too_many_lines` (DS7). "Waiting for shot N" stays `waiting`.

### 4.6 Test layout
| Program | New files |
|---|---|
| `psm-core` (inline `#[cfg(test)]`) | Core mechanisms only |
| `crates/illustrate/tests/engine/` | `ds3_fit.rs`, `ds3_png.rs`, `ds4_lines.rs`, `ds4_scale.rs` |
| `crates/research/tests/engine/` | `ds6_waiting.rs`, `ds7_plan.rs`, `ds8_points.rs`, `ds8_shape.rs`, `ds9_redo.rs` |
| `crates/testkit/tests/suite/sheet/` (new module; `mod.rs`, registered in `main.rs`) | `fixtures.rs`, `ds1_drawn_at.rs`, `ds5_files.rs`, `ds6_start.rs`, `ds7_after_publish.rs`, `ds9_publish.rs` |
| `crates/testkit/tests/suite/tape/` | `ds11_steps.rs`, `ds12_sequence.rs` |
| `apps/desktop/src/**/__tests__/` | `ds<n>_*.test.tsx` as each plan names |

**Fixtures (one source each; `fixtures.rs`):**
| Piece | Values (cm) | Views and Drawn at |
|---|---|---|
| Sideboard | width 160, height 71, depth 45 | front width × height; side depth × height; top width × depth |
| Extending table | width 180, depth 90, height 75, extensions `[45, 45]` (count field `extensions_count` 2) | front width × height; side depth × height; top width × depth; extended (width + extensions) × height |
| Round table | diameter 120, height 74 | front diameter × height; top diameter × diameter |

**Expected numbers** (derived from MC-DI7, MC-DI8; tests use these):
| Piece | Group | `s0` | Target boxes `W' × H'` at `s0` |
|---|---|---|---|
| Sideboard | main | 1020 / 160 = 6.375 | front 1020 × 453; side 287 × 453; top 1020 × 287 |
| Extending table | main | 1020 / 180 = 5.6667 | front 1020 × 425; side 510 × 425; top 1020 × 510 |
| Extending table | extended | 1020 / 270 = 3.7778 | extended 1020 × 283 |
| Round table | main | min(8.5, 1060 / 120) = 8.5 | front 1020 × 629; top 1020 × 1020 |

## 5. Planner contracts (each serves the book section named)
- **PC-1 One size module.** `mechanisms/drawing_size.rs` is pure and has no store. Settings, the illustrator and the measuring
  gate call it (MC-DI6, MC-MT19). A sum is rounded to tenths as `place::sum_value` rounds the printed sum.
- **PC-2 Drawn at is stored by attribute key.** Seen-from-above compares keys, and an imported guide gets new ids. When a
  guide dimension's field is changed (§19), the key is changed in the same scope's Drawn at in the same write.
- **PC-3 A Drawn at must be measurable.** A Drawn at naming a key that is not a dimension of the effective guide counts as
  not confirmed. Otherwise a set that leaves a measurement out would leave its view waiting for a value nobody is asked
  for (MC-MT19, M-MT10). The stored value stays, so bringing the measurement back restores it.
- **PC-4 "The current item" for a suggestion** (§32B point 2) is the item of the active session when its type is the type
  shown, otherwise there is none and guide order decides.
- **PC-5 Scale in the sheet key.** `s0` is not a whole number of hundredths, so the key writes the scale as `w:<widest tenths>`
  or `h:<tallest tenths>` when `s = s0` (the bound that gave it; equal: `w`), or `c:<hundredths>` after a search
  (MC-DI11 "no floats printed from memory").
- **PC-6 The old composition stays beside the new one.** `compose.rs`, `layer.rs` and `Frame` are not changed for the
  sheet. Shared helpers are called, not copied.
- **PC-7 Files before sheets.** The app can name, send, find and delete a PNG (DS5) before anything delivers one (DS7).
- **PC-8 A photo with several views.** One run draws the photo once. A view of it that waits gets its drawing and points
  stored, no file, and is composed when it can be sized (MC-DI12 "candidate", "In flight").

## 6. Delegated choices decided once
- `webp_path` and `webp_sha` keep their names in Rust, SQL and TypeScript, and mean "delivered file" (MC-DI13).
- The sheet without lines, which Place points shows, is made like `illustration_render`'s picture, so the Place points
  screen keeps its contract: a picture with its size, and ends normalised on it.
- PNG compression and filter: `Compression::Balanced` with the adaptive filter, fixed in `sheet/png.rs`. If the size of a
  real sheet passes 2 MB, note it in the handoff.
- Words not given by the book follow the nearest existing sentence and are listed in the phase's narrative.

## 7. Environment (run on this Mac 2026-12-24, branch `feature/drawing-sheet` at `3f6899c5`, clean tree)
| Command (repo root unless stated) | Result |
|---|---|
| `rustc --version`; `node --version` | 1.99.1; v22.22.3 |
| `cargo test -p psm-illustrate -p psm-core` | core 456, illustrate 16 + 169 passed; 1 min 56 s with the build |
| `cargo test -p psm-research` | 360 + 803 + 1 passed; the engine program takes 217 s |
| `cargo test -p psm-testkit --test suite -- illustrator:: mt1 mt3 cr24` | 327 passed; 89 s |
| `cargo test -p psm-testkit --test suite` (all 3 129) | **red, twice: 103 failed, then 98 failed**; 8 min 26 s. See below |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | first run, beside a cargo build: 1 test failed, its name not recorded; second run: 387 files, 2 664 tests passed |

Not run by the planner: `cargo clippy`, `npm run build`, `cargo test --workspace`, the app.

**The full suite's failures.** In the logged second run they are all in the camera modules (`p45`–`p63`) and
`ucn_settings_log`; the first run's full list was not kept. The messages are "Bad file descriptor" when a child process
starts, and a fake camera helper that never connects. The same modules run by themselves pass (158 of 158), and none of
the failures is in a module this track changes. `master_plan_native.md` §7.7 saw the same message on 3 tests when the
suite ran without a terminal; that this is the cause here too is likely, not proven.
**Closing gate rule for this track:** a failure in those modules counts as this known one only if the module passes when run
alone directly after; the handoff names the modules. A failure anywhere else is a failure.

**Closing gate, once, one command after the other, in the foreground, never piped into `head`** (flow §4A): `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. After a command or DTO change, regenerate
`bindings.ts` with `cargo test -p psm-desktop export_bindings`.

**Dev app on scratch data:** `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev`. A new drawing there
calls OpenAI and costs money; recomposing does not.

**External shape grounded:** `png` 0.18.1 `encoder.rs`: `set_source_srgb(SrgbRenderingIntent)` (275), `set_color` (291),
`set_depth` (296), `set_compression` (301), `set_filter` (322), `write_header` (282).
**UNPROBED:** that the shop keeps a PNG's transparency (MC-DI13). The orchestrator or the owner tries it once on the test
store with DS9's build, before the work Mac gets it. Never in the suite.

## 8. Tracker and phases
Each plan file's **Tracker** line is that phase's row; sessions change only that line. All `NOT_STARTED` (2026-12-24).
| # | Id | Builds | Impl. | Diff. | Proj. | depends_on | The owner can try |
|---|---|---|---|---|---|---|---|
| 1 | `DS1_drawn_at` | Drawn at storage, view size, groups, seen from above, suggestion | default | high | yes | — | — (shown by DS2) |
| 2 | `DS2_drawn_at_settings` | Drawn at on Settings › Views | opus | normal | no | DS1 | **confirm each view's size** |
| 3 | `DS3_sheet_fit` | the exact fit, positions, a point's path, the PNG | default | high | no | — | — |
| 4 | `DS4_sheet_lines` | lines, rows, numbers, the safe area | default | high | yes | DS3 | — |
| 5 | `DS5_delivered_files` | each drawing's file format, through publish and clean-up | default | high | no | — | — |
| 6 | `DS6_waiting_for_sizes` | no call without a size; the automatic start | default | high | yes | DS1, DS5 | — (words by DS10) |
| 7 | `DS7_product_plan` | one plan per product; drawings delivered on the sheet | default | high | yes | DS4, DS6 | **even drawings side by side** |
| 8 | `DS8_sheet_in_the_app` | Place points, large view and As published on the sheet; Exported shape ends | default | normal | no | DS7 | **place points on the sheet** |
| 9 | `DS9_publish_and_redo` | publish brings drawings up to date; Redo published drawings | default | high | yes | DS7 | — (button by DS10) |
| 10 | `DS10_illustrator_screens` | cards, the link to Settings, Redo with its list | opus | normal | no | DS2, DS8, DS9 | **redo published drawings** |
| 11 | `DS11_steps_by_key` | the measuring list by field; the set chosen again live | default | high | yes | DS1 | **the list follows the width** |
| 12 | `DS12_session_sequence` | the sequence, Properties, required values, "Dimensions to take" | default | high | no | DS11 | — (shown by DS13, DS14) |
| 13 | `DS13_sequence_on_mac` | New session into measuring on the Mac | opus | normal | no | DS12 | **New session on the Mac** |
| 14 | `DS14_sequence_on_phone` | the same on the phone | opus | normal | no | DS13 | **New session on the phone** |

## 9. Sequencing
- The table is the run order. **Second worktree possible:** DS11–DS14 need only DS1 and touch measuring and session files, while
  DS3–DS10 touch the engine, the illustrator and publish. Shared files are the append-only registries, `bindings.ts` and
  `drawing_size.rs` (read only after DS1). DS3 and DS5 have no predecessor either.
- **DS2 before DS6:** the owner can confirm a size before the app starts to require it.
- **One release.** Nothing is installed on the work Mac between DS6 and DS10. If DS1–DS10 are ready first, they can go out
  without DS11–DS14: drawings then wait for values measured the present way.
- **On the day it is installed,** the owner confirms the sizes in Settings › Views first (about 22 presses, §32B point 7).
  Until a view is confirmed, it gets no new drawing in any unpublished session, and an existing drawing of it is not
  sent. Published products keep sending their present drawings.

## 10. Ledger coverage
| Row | Proven by |
|---|---|
| M-DI8 | DS3·C2, DS3·C4, DS7·C1 |
| M-DI9 | DS1·C6, DS3·C3, DS7·C1 |
| M-DI10 | DS4·C8, DS7·C6 |
| M-DI11 | DS3·C6, DS3·C7, DS4·C1 |
| M-DI12 | DS4·C4, DS4·C5, DS4·C6 |
| M-DI13 | DS7·C2, DS7·C3, DS7·C4, DS7·C5, DS7·C7, DS7·C8, DS9·C5, DS9·C6, DS9·C7 |
| M-DI14 | DS6·C2, DS6·C3, DS6·C4, DS6·C5 |
| M-DI15 | DS5·C3, DS5·C4, DS9·C1, DS9·C2, DS9·C3, DS9·C4, DS9·C8 |
| M-MT10 | DS12·C6, DS12·C7, DS12·C8, DS13·C3, DS13·C4, DS13·C6, DS14·C4, DS14·C5, DS14·C6 |
| M-MT11 | DS11·C4, DS11·C5, DS11·C6, DS11·C7, DS11·C8 |
| M-MT12 | DS11·C1, DS11·C2, DS12·C1, DS12·C2, DS12·C3, DS13·C1, DS13·C5, DS14·C1, DS14·C3 |

## 11. Log
- 2026-12-24 v1: written from E48–E51. The six suggested phases became 14, so that none passes 8 criteria and screens are
  apart from Rust.
- 2026-12-24 v1.1: DS4 projection r0 — §4.2 gains `sheet_svg`, `draw_sheet`, `ScaleView`; `GroupScale` becomes a struct
  carrying both a scale and the views with too many lines (L1, L11). Folded by the orchestrator, no owner card.
- 2026-12-25 v1.2: DS6 projection r0 — §4.1 gains `Error::ViewNotReady` and `PublishDrawings::waiting`; §4.6 gains
  `sheet/ds6_start.rs` (C3(b) at the writers' boundary). Folded by the orchestrator, no owner card.
- 2026-12-25 v1.3: DS7 projection r0 — card state `too_many_lines`; `sheet_key` values `''` (asked for, not composed) and
  `too_many:<key>`; testkit `sheet/ds7_after_publish.rs`; DS9 to check `sha_in_use` against frozen publish lists. Folded by
  the orchestrator, no owner card.
- 2026-12-25 v1.4: DS9 projection r0 — `bring_up_to_date` returns the ids still stale; DS9·C8 (retry after a failed
  publish sends the frozen file). MC-DI13 gained two clarifying sentences for the owner's glance. Folded by the orchestrator.
- 2026-12-25 v1.5: DS11 projection r0 — `ItemValuesChanged`, `StepView.chooses_set/late`, Position by key. MC-MT18 gained
  two clarifying sentences for the owner's glance. Folded by the orchestrator.
