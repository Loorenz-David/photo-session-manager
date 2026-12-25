---
phase: DS5_delivered_files
title: Each delivered drawing knows its file format: names, publish, crash recovery and clean-up work for WebP and PNG side by side
difficulty: high
projection: no
depends_on: []
---
# DS5 — Delivered files (book `08D` MC-DI13; book `07A`)

**Tracker:** IMPLEMENTED | 2026-12-25 | opus | implement r1: `file_format`/`sheet_key` on illustrations; path, upload ending and media type from the row's format; frozen `format` (absent = webp); PNG found after a crash; 10 DS5 tests + 2 unit tests green; workspace suite green but for the known camera/`ucn_settings_log` modules (158/158 alone), clippy, fmt, typecheck, npm test green.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: none; books 08D and 10I RATIFIED.)

## Goal
Every place that names, sends, finds or removes a delivered drawing reads the format from its row. Old WebP drawings go on
as WebP; a PNG is sent as PNG. Nothing delivers a PNG yet.
**Not here:** making sheets (DS7); recomposing before a publish, detail views and order (DS9).

## Read first
`master_plan_sheet.md` §4.1, §4.4, §5 (PC-7) · book `08D` MC-DI13, §10 · book `07A` (staged uploads, crash recovery) · guide
`04_change_impact.md` rows on the illustrator's tables · `crates/research/src/illustrator/{files.rs, actions.rs
(forget_files, store_redrawn), run.rs (result)}`, `crates/research/src/store.rs` (illustration rows, `sha_in_use`),
`crates/core/src/{domain/publish.rs, services/publish.rs (PublishDrawings, upload_drawings), mechanisms/upload_name.rs,
ports/commerce.rs}`, `crates/integrations/src/{lib.rs (IllustratorPublishDrawings), commerce/shopify/adapter.rs}`,
`crates/infra/src/sqlite/{store.rs, session_delete.rs, ensure.rs}`, `crates/testkit/tests/suite/illustrator/{id4_publish.rs,
id2_delete.rs}`.

## Files expected to change
`crates/infra/src/sqlite/{ensure.rs, store.rs, session_delete.rs}`, `crates/research/src/store.rs`,
`crates/research/src/illustrator/{files.rs, actions.rs, run.rs, api.rs, setup.rs}`,
`crates/core/src/domain/{illustration.rs, publish.rs}`, `crates/core/src/services/publish.rs`,
`crates/core/src/mechanisms/upload_name.rs`, `crates/core/src/ports/commerce.rs`, `crates/integrations/src/lib.rs`,
`crates/integrations/src/commerce/shopify/adapter.rs`, `crates/integrations/examples/shopify_probe.rs`,
`crates/testkit/src/fake_commerce.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`,
`crates/testkit/tests/suite/sheet/mod.rs` and `crates/testkit/tests/suite/main.rs` (create or extend: DS1 makes them too),
`crates/testkit/tests/suite/sheet/ds5_files.rs` (new), `docs/guide/{02_architecture.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms/upload_name.rs` (`matches_as`), `DeliveredFormat::{ending, media_type}`.

## Tasks (in order)
1. The two columns; every reader and writer of an illustration row carries `file_format` (and `sheet_key`, unused).
2. `IllustrationFiles`: one path function from sha and format; every fixed `.webp` for a delivered file goes through it.
3. `UploadFormat::Png`; the frozen item's `format`, absent = `webp`; the upload uses it.
4. Crash recovery and the adapter's alt comparison accept `<stem>.png`.
5. `forget_files`, Delete session and retention: a `.png` goes only when no row uses it as a delivered file, a drawing or a
   style layer. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS5·C1 | open of a database without the columns | two drawings, one published | both rows `webp` with no sheet key; second open changes nothing; paths unchanged | MC-DI13, §4.4 |
| DS5·C2 | the card list (service) | one row `webp`, one row `png` | each path has its row's ending and the file exists | MC-DI13 |
| DS5·C3 | publish run with the fake shop | a product with one WebP and one PNG drawing | staged as `<stem>.webp` `image/webp` and `<stem>.png` `image/png`, each with its own bytes | MC-DI13, M-DI15 |
| DS5·C4 | publish resumed | an item frozen before the update (no `format`); one frozen after with PNG | sent as WebP; sent as PNG | MC-DI13, M-DI15 |
| DS5·C5 | publish after a crash (fake shop) | the shop already has `<stem>.png` with the alt text | the file is found and used; no second upload | MC-DI13, 07A |
| DS5·C6 | `forget_files` through a redraw | a PNG sha used by a delivered file and by another row's drawing layer | the file stays; when the last use goes, it is removed | MC-DI13 |
| DS5·C7 | Delete session | a session with a PNG and a WebP drawing | both files and rows are gone; another session's files stay | MC-DI13 |

## Delegated choices
- Where the path function lives, as long as there is one.

## Manual try-out (2 minutes)
Nothing new to see. Open a session with drawings: they show as before. Publish on the test store: the drawings arrive as before.

## Guide files
`02_architecture.md` (item 2b of publishing), `04_change_impact.md` (the row "The guide tables … or the illustrator's").

## Notes
- `webp_sha` and `webp_path` keep their names (master plan §6).
- A new SQL text must pass `cr32_query_plans`.
- A PNG layer and a delivered PNG share one folder and one ending: this is why C6 looks at both uses.

## Review log

### 2026-12-25 — implement r1 (Claude Opus, pipeline-implementer)
**Built.** `DeliveredFormat::{Webp, Png}` (`ending`, `media_type`, `from_ending`, `ALL`) in `domain/illustration.rs`;
`Illustration.file_format` and `Illustration.sheet_key` (serde defaults `webp` / `None`). `ensure_delivered_format_columns`
(after `ensure_drawn_at_columns`) adds `illustrations.file_format TEXT NOT NULL DEFAULT 'webp'` and `sheet_key TEXT`.
`research::store` reads and writes both in `ILLUSTRATION_COLUMNS` / `put_illustration`; `SqliteStore::publish_illustrations`
reads `file_format` into `PublishIllustration.file_format`. `IllustrationFiles::delivered_path(sha, format)` is the one path
function (plus `put_delivered`, `remove_unused`; `webp_path` / `remove_webp` are gone, `put_webp` stays as `put_delivered(..,
Webp)` for the engine tests). The card's `webp_path`, `PublishDrawings::delivered_path(sha, format)` (was `webp_path`), and
`upload_drawings` (path, `matches_as`, `staged_uploads_create_as`) all take the format. `UploadFormat::Png` (`png`,
`image/png`) and `From<DeliveredFormat> for UploadFormat`; `FrozenIllustration.format` (serde default = `webp`) is set from the
row at confirmation. The Shopify adapter's `list_files_by_name` accepts an alt `<stem>.<jpg|webp|png>`. `forget_files` removes
a sha's files under every ending only when `store::sha_in_use` is false (unchanged rule; it already looked at delivered files,
drawing layers and other attempts). Delete session and retention needed no code change: `delete_illustration_rows` already
returns only shas no remaining row names, and `StorageService::remove_illustration_files` removes both endings.
**Judgment calls.** (1) "Style layer" in MC-DI13 is read as `illustration_drawings.other_sha` (the style call's other
attempt); `sha_in_use` already counts it. (2) The old composition's writes (`run.rs` result, `actions.rs` recompose) set
`file_format = webp` and `sheet_key = None` explicitly, since they write a WebP that is not on the sheet. (3) The commerce
port's default `staged_uploads_create_as` refuses PNG like WebP, naming the media type. (4) In the tests a PNG drawing is made
the way DS7 will store one: a PNG in the illustrator's folder and the row's `webp_sha` / `file_format` set by SQL.
(5) DS5·C1's "two drawings, one published" uses two sessions (Front of the first published, Front of a second not), because a
published session gets no automatic draw run (CR33 PD1).
**Deviations.** `crates/research/src/illustrator/trigger.rs` (outside the declared list) gains the two fields in its one
`Illustration { .. }` literal — forced by Task 1. Test files outside the list changed only where the new fields force it:
`FrozenIllustration` literals in `illustrator/{id4_publish, cr42_publish_approves, ic2_sets}.rs` gain
`format: DeliveredFormat::Webp` (same expected outcome), and the column list in `illustrator/id2_guide.rs` (as in
`p01_storage_identity.rs`) gains `file_format`, `sheet_key` (declared re-derivation: MC-DI13 "a new column gives the file's
format"). `setup.rs`, `session_delete.rs`, `shopify_probe.rs` and `fake_commerce.rs` needed no change.
**Observations.** No red baseline was captured before the first production edit. The whole suite showed 103 failures, all
in the known modules (`p45`–`p63`, `ucn_settings_log`); those 13 modules passed 158/158 alone right after (master plan sheet
§7 rule).
