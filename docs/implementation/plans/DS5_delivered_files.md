---
phase: DS5_delivered_files
title: Each delivered drawing knows its file format: names, publish, crash recovery and clean-up work for WebP and PNG side by side
difficulty: high
projection: no
depends_on: []
---
# DS5 — Delivered files (book `08D` MC-DI13; book `07A`)

**Tracker:** NOT_STARTED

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
