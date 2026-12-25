---
plan: DS5_delivered_files
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-implementer)
---
# Handoff — DS5_delivered_files, implement r1

**Gate:** intention RATIFIED; books 08D and 10I RATIFIED; `depends_on: []`; DS5 tracker was `NOT_STARTED`. Passed.

## What was built
- **Each delivered drawing knows its file format.** Every illustration row now says whether its delivered file is a WebP or
  a PNG (`illustrations.file_format`, `webp` for every row that existed before), and carries an empty sheet key for DS7
  (`sheet_key`, NULL = not on the sheet). Opening an old database adds both columns once; opening it again changes nothing.
- **Names and paths follow the row.** The illustrator's card shows `<sha>.webp` or `<sha>.png`, whichever the row says. One
  path function, `IllustrationFiles::delivered_path(sha, format)`, makes it, and every delivered-file path goes through it
  (the card, publishing).
- **Publish sends each drawing as what it is.** At confirmation the frozen list records each drawing's format with its sha.
  The upload uses it: a WebP goes up as `<stem>.webp` / `image/webp`, a PNG as `<stem>.png` / `image/png`, each with its own
  bytes. The stem doesn't change. An item frozen before this change has no format and is sent as WebP.
- **Crash recovery finds PNGs.** After a crash, a PNG already in the shop under `<stem>.png` (or its uniquified name) is found
  and used, with no second upload. The Shopify adapter also recognises a file still processing by its alt text `<stem>.png`.
- **Clean-up never removes a PNG still in use.** A delivered PNG and a drawing layer share the folder and the `.png` ending. A
  file goes (redraw, Remove, Delete session, retention) only when its sha is used neither as a delivered file nor as a drawing
  layer nor as the other attempt. This was already the rule. It is now proven for PNGs and documented in the guide.
- Nothing delivers a PNG yet (DS7). Today's drawings stay WebP and behave exactly as before.

Code: `DeliveredFormat::{Webp, Png}` with `ending()`, `media_type()` (core `domain/illustration.rs`); `Illustration.file_format`,
`.sheet_key`; `UploadFormat::Png`; `FrozenIllustration.format` (serde default `webp`); `PublishIllustration.file_format`;
`PublishDrawings::delivered_path(sha, format)` (was `webp_path(sha)`); `ensure_delivered_format_columns` (infra);
`IllustrationFiles::{delivered_path, put_delivered, remove_unused}` (research; `webp_path`/`remove_webp` removed, `put_webp`
kept as `put_delivered(.., Webp)`).

## Tests → criterion rows
`cargo test -p psm-testkit --test suite sheet::ds5_files::`: 10 passed. Core mechanisms (`cargo test -p psm-core --lib ds5`):
2 passed.

| Row | Test | Assertion shape |
|---|---|---|
| DS5·C1 | `sheet::ds5_files::ds5_c1a_open_without_the_columns_reads_webp_and_changes_nothing_twice` | two drawings (first session's Front published, a second session's Front not); both columns dropped, app reopened → rows exactly `[("webp", None), ("webp", None)]`; both card paths equal to before, end `.webp`, exist; a second reopen leaves every column of every row (and the column list) identical, paths unchanged. Exact |
| DS5·C2 | `sheet::ds5_files::ds5_c2a_each_card_path_has_its_rows_ending_and_the_file_exists` | Front row `webp`, Side row `png`; card file names exactly `<front sha>.webp` and `<side sha>.png`; the WebP exists; the PNG's bytes equal the PNG made. Exact |
| DS5·C3 | `sheet::ds5_files::ds5_c3a_publish_stages_webp_as_webp_and_png_as_png_with_their_bytes` | publish Done; the drawings staged are exactly `[(<stem1>.webp, image/webp, sha of front bytes), (<stem2>.png, image/png, sha of side bytes)]` (uploaded-bytes sha per filename, from the fake shop). Exact |
| DS5·C4 (a) | `sheet::ds5_files::ds5_c4a_item_frozen_without_a_format_is_sent_as_webp` | frozen JSON rewritten to `[{illustration_id, webp_sha}]` (no `format`), app restarted, run resumed → Done; staged exactly `[(<stem>.webp, image/webp, sha)]` |
| DS5·C4 (b) | `sheet::ds5_files::ds5_c4b_item_frozen_with_png_is_sent_as_png` | frozen JSON exactly `[{illustration_id, webp_sha, "format": "png"}]`; restart, resume → Done; staged exactly `[(<stem>.png, image/png, sha)]` |
| DS5·C5 | `sheet::ds5_files::ds5_c5a_png_created_before_a_crash_is_found_and_not_uploaded_again` | the process dies right after the shop's `file_create` (the shop has `<stem>.png`); restart → Done; one staging, one `file_create` in total; the link holds the created file's id, `ready` |
| DS5·C5 (adapter) | `sheet::ds5_files::ds5_c5b_adapter_finds_a_processing_file_by_its_png_alt` | Shopify adapter over the fake transport: a processing file with alt `<stem>.png` and no CDN name is returned (exactly that one, `Processing`, no filename); another stem's `.png` alt is not |
| DS5·C6 | `sheet::ds5_files::ds5_c6a_redraw_keeps_a_png_still_used_as_a_drawing_layer_then_it_goes_with_the_last_use` | Front delivers (as PNG) the sha that is another session's drawing layer; a width change recomposes Front (new sha, `webp`) → the `.png` stays; deleting the other session (last use) → removed |
| DS5·C6 (order reversed) | `sheet::ds5_files::ds5_c6b_redraw_removes_the_png_when_its_delivered_use_was_the_last` | the other session deleted first → the `.png` stays (Front still delivers it); then the redraw → removed by `forget_files` |
| DS5·C7 | `sheet::ds5_files::ds5_c7a_delete_session_removes_its_png_and_webp_and_keeps_another_sessions_files` | session with Front WebP and Side PNG deleted → both files gone, 0 rows; the other session's WebP and PNG delivered files stay, its row still `png` |
| Core mechanism | `psm-core domain::illustration::tests::ds5_delivered_format_ending_and_media_type` | `webp`/`image/webp`, `png`/`image/png`, default `Webp`, `from_ending` |
| Core mechanism | `psm-core mechanisms::upload_name::tests::ds5_matches_as_png` | `<stem>.png` plain and uniquified match as PNG; `.webp`/`.jpg` don't; a WebP stem never matches `.png` |

Every test in `ds5_files.rs` is in this table. C5 and C6 carry a second case each, (b): C5's adapter alt comparison (Task 4)
and C6 with the order reversed. **No red baseline was captured** before the first production edit. Without the change, C1–C5
and C5(b) could not compile or would fail (no column, `.webp` path, WebP staging, second upload, alt refused). C6 and C7 also
hold on the old clean-up rule, which already checked every use. The tests prove it for PNGs.

## Assumptions
- **"Style layer"** (MC-DI13) is read as `illustration_drawings.other_sha`, the style call's other attempt. `sha_in_use` and the
  Delete session query already count it next to the drawing layer.
- **The old composition writes `webp`, no sheet key.** Its writes (`run.rs` result, `actions.rs` recompose) set
  `file_format = webp` and `sheet_key = None` explicitly, since what they write is a WebP that is not on the sheet.
- **The path function lives in `IllustrationFiles`** (delegated). The publish service reaches it through
  `PublishDrawings::delivered_path(sha, format)`.
- **The commerce port's default `staged_uploads_create_as` refuses PNG** as it refused WebP, naming the media type. The
  real adapter and the fake shop take every format.
- **Test fixture:** a PNG drawing is made the way DS7 will store one: a PNG in the illustrator's folder (`put_delivered`),
  and the row's `webp_sha` / `file_format` set by SQL. DS5·C1's "two drawings, one published" uses two sessions. A published
  session gets no automatic draw run (CR33 PD1), so a second drawing can't be added to the published one.

## Deviations
- `crates/research/src/illustrator/trigger.rs` (not in the declared list): its one `Illustration { .. }` literal gains the two
  fields. Task 1 forces this ("every writer of an illustration row carries `file_format`").
- **Declared re-derivations** (older tests, outcome unchanged or extended by MC-DI13 "a new column gives the file's format"):
  - `illustrator/id4_publish.rs`, `illustrator/cr42_publish_approves.rs`, `illustrator/ic2_sets.rs`: `FrozenIllustration`
    literals gain `format: DeliveredFormat::Webp`. The old expectation `{illustration_id, webp_sha}` becomes the same plus
    `webp`. Nothing is loosened.
  - `illustrator/id2_guide.rs::id2_c1a_fresh_and_second_open_keep_six_tables` and `p01_storage_identity.rs::c1a`: the
    `illustrations` column list gains `file_format`, `sheet_key` after `framing`.
- Listed but unchanged (no change needed): `setup.rs` (reads drawing layers only), `session_delete.rs` and storage (already
  return/remove only unused shas, both endings), `fake_commerce.rs` (already stages any format with its MIME type),
  `examples/shopify_probe.rs` (no `UploadFormat` match; the PNG transparency probe is DS9's, UNPROBED).

## Files changed
Production: `crates/core/src/domain/{illustration.rs, publish.rs}`, `crates/core/src/mechanisms/upload_name.rs`,
`crates/core/src/ports/commerce.rs`, `crates/core/src/services/publish.rs`, `crates/infra/src/sqlite/{ensure.rs, store.rs}`,
`crates/integrations/src/lib.rs`, `crates/integrations/src/commerce/shopify/adapter.rs`,
`crates/research/src/store.rs`, `crates/research/src/illustrator/{actions.rs, api.rs, files.rs, run.rs, trigger.rs}`.
Tests: `crates/testkit/tests/suite/sheet/{ds5_files.rs (new), mod.rs}`, `crates/testkit/tests/suite/p01_storage_identity.rs`,
`crates/testkit/tests/suite/illustrator/{id4_publish.rs, cr42_publish_approves.rs, ic2_sets.rs, id2_guide.rs}`.
Docs: `docs/guide/{02_architecture.md, 04_change_impact.md}`, `docs/implementation/plans/DS5_delivered_files.md` (Tracker line,
Review log). No mutation probes (flow.md §4); no other file touched. No command or DTO changed, so `bindings.ts` is unchanged.

## Checkpoint SHA
`fa0336a2` — `CHECKPOINT (not approved): DS5_delivered_files — each delivered drawing knows its file format …` (25 paths;
clean tree after it). This handoff is left for the runner to commit.

## Stamp
Closing gate, once, one after the other, on the tree committed as `fa0336a2`:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built (the usual chunk-size notice) |
| `cargo test --workspace --no-fail-fast` | psm-testkit suite 3 043 passed, **103 failed**, all in the known modules `p45_sidecar_and_protocol` (4), `p46_direct_camera_adapter` (24), `p48_camera_ownership` (30), `p49_capture_one_alongside` (1), `p50_camera_settings_and_support` (15), `p51b_fingerprint_exact_confirm` (4), `p53_camera_upload_and_log` (1), `p54_camera_cable_and_take_back` (6), `p55_camera_setup_polish` (2), `p57_camera_auto_take_back_and_run2_fixes` (6), `p60_take_back_and_self_healing` (5), `p63_final_check_fixes` (2), `ucn_settings_log` (3); every other target green (5 389 passed in total) |
| those 13 modules alone, directly after (`cargo test -p psm-testkit --test suite -- p45_…:: … ucn_settings_log::`) | **158 passed, 0 failed**: the known failure (master plan sheet §7 rule) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 389 files, 2 676 tests passed |

## Manual try-out
Nothing new to see (no drawing is a PNG until DS7).
1. `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev` (or your normal app). Opening it adds the two
   columns once.
2. Open a session that already has dimension drawings: the cards show the same drawings as before.
3. Publish it on the test store: the drawings arrive as before, as `…-dim-NN-….webp`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
