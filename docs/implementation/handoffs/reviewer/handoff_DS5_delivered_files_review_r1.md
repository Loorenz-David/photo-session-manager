---
plan: DS5_delivered_files
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review — DS5_delivered_files, round 1

**Gate.** Tracker line read `IMPLEMENTED`; checkpoint `fa0336a2` exists. Passed. Process authority: `docs/process/flow.md`
(no mutation probes; blocking only for B1–B4).

## Verified correct
- **Perimeter.** `git show --stat fa0336a2` = 25 paths = the handoff's declared list (15 production, 7 test, 3 docs).
  Outside the plan's expected list: `crates/research/src/illustrator/trigger.rs` (its one `Illustration { .. }` literal,
  forced by Task 1) and the declared re-derivations in `illustrator/{id4_publish, cr42_publish_approves, ic2_sets,
  id2_guide}.rs` and `p01_storage_identity.rs` (add `format: Webp` to frozen literals / two column names; nothing loosened).
  Plan-listed files left unchanged (`setup.rs`, `session_delete.rs`, `shopify_probe.rs`, `fake_commerce.rs`) are
  disclosed and need no change (read: they already handle both endings / any MIME). Tree after the checkpoint differs
  only in pipeline docs.
- **Checks** (reviewer run, code tree `fa0336a2`, one cargo command at a time): `cargo test -p psm-testkit --test suite
  sheet::ds5_files::` 10/10 · `cargo test -p psm-core --lib ds5` 2/2 · `cargo test -p psm-testkit --test suite -- cr32
  p01_storage_identity:: illustrator::id2_guide:: illustrator::id4_publish::` 108/108 (covers `cr32_query_plans` for the
  changed SELECT) · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo fmt --all -- --check` exit 0.
  No TS or DTO change, so the implementer's typecheck / npm test / full-workspace stamp stands (failures only in the
  master plan sheet §7 known modules, 158/158 alone).
- **Production, read against 08D MC-DI13:**
  - `ensure_delivered_format_columns`: each column guarded by `has_column`, `file_format TEXT NOT NULL DEFAULT 'webp'`,
    `sheet_key TEXT`; runs on every open after `ensure_drawn_at_columns`. Matches master plan sheet §4.4.
  - `research::store`: `ILLUSTRATION_COLUMNS` positions 14/15 match `illustration_row`; `file_format` parsed through
    `named`. `put_illustration` writes and upserts both. It is the only writer of `webp_sha` (every other
    `UPDATE illustrations` touches other columns); its callers build a row with the format (`run.rs`, `trigger.rs`,
    `actions.rs` recompose → `Webp`, `None`) or write back a row read with its format — sha and format move together.
  - One path function: `IllustrationFiles::delivered_path(sha, format)`; the card, `PublishDrawings::delivered_path`
    (wiring in `integrations/src/lib.rs`) and `upload_drawings` use it. Remaining fixed `.webp` sites are render/guide
    files, not delivered files.
  - Publish: frozen entry written from `row.file_format`; `FrozenIllustration.format` serde default `Webp`;
    `upload_drawings` takes path, `matches_as` and `staged_uploads_create_as` from `frozen.format`. Stem unchanged.
  - Adapter `list_files_by_name`: alt equal to `<stem>.{jpg,webp,png}` accepted; other stems still rejected.
  - Clean-up: `forget_files` → `remove_unused` (both endings) only for shas `sha_in_use` reports unused (delivered,
    drawing layer, other attempt); `delete_illustration_rows` applies the same three-way rule; storage removes both endings.
- **Criterion rows** (each test observes the row's outcome at its boundary and fails on a wrong one):
  C1 exact `[(webp, None)×2]` after columns dropped and reopen, paths equal, second open full-dump equal · C2 exact
  `<sha>.webp` / `<sha>.png` file names, PNG bytes read back · C3 exact staged list (name, media type, uploaded-bytes
  sha) · C4 format stripped → WebP; `png` frozen (asserted in the stored JSON) → PNG · C5 one staging, one `file_create`,
  link = created id `ready`; adapter alt case with a negative neighbour · C6 both orders (stays while a use remains,
  removed with the last; the redraw path is exercised in (b)) · C7 both files and rows gone, other session's WebP and PNG
  kept. Core-mechanism unit tests are on the two listed functions only.
- **Assumptions.** "Style layer" read as `illustration_drawings.other_sha`: consistent with MC-DI13 (it widens what is
  protected; nothing can be deleted that the book keeps). The other four are within Delegated choices / the plan's own
  test-fixture note. None contradicts the intention.
- **H1–H8.** H1: no new shop write path; uploads still only after confirmation. H4: resume uses the frozen format; crash
  recovery finds the PNG (C5). H7: `DeliveredFormat` is a file format, no platform concept in core. H2, H3, H5, H6, H8
  untouched. No live service in the suite (fake shop, fake transport).

## Findings
None blocking.

## Notes written to backlog
1. Retention / Delete session build illustration paths in `core/services/storage.rs` from a fixed `["webp","png"]`, not
   `DeliveredFormat::ALL`; correct today.
2. C4's cases have row format = frozen format, so "frozen wins over row" is verified by reading only; becomes reachable
   in DS9 (redo of published drawings).
3. The card / DTO field `webp_path` now carries `.png` paths too; name only.

## Lessons for the plans
- A resume row that says "the frozen X is used" should give an input where the frozen X and the current X differ; DS9's
  resume rows are the natural place.

## Mutation-probe declaration
None (flow.md §4). No production file touched. Files written: this handoff, `docs/implementation/narratives/DS5_delivered_files.md`,
`docs/implementation/backlog.md` (appended), `docs/implementation/plans/DS5_delivered_files.md` (Tracker line, Review log).

## Carry-forward
| Note | Destination |
|---|---|
| 1 storage path builder | DS7 (first phase that delivers PNG) or backlog |
| 2 frozen vs row format | DS9 |
| 3 `webp_path` field name | DS7 / DS10 (next DTO change) |

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
