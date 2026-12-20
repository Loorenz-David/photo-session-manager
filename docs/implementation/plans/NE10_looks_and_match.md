---
phase: NE10_looks_and_match
title: Looks behind Settings — list with where each is used, create, rename, save, duplicate, remove, reference photo, the look of a template shot through the template commands, and Match to reference
difficulty: normal
projection: no
implementer: default
depends_on: [NE8_adjust_actions]
---
# NE10 — Looks and Match to reference (book `10K` §What the photographer gets 4, MC-ND7; `10M` MC-ND17, MC-ND8 §1)

**Tracker:** IMPLEMENTED (2026-12-21, codex; looks commands with where-used, template/settings look slots, Match to reference fit through the lane, C1–C7 green)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE8_adjust_actions.md` reads APPROVED.)

## Goal
Everything Settings › Looks and the template editor's look field need from the backend: the looks commands, "where
used", the Before / After reference rendering, the look carried by the template commands, the Settings defaults, and
the fit of a matched transform from an approved picture.
**Not here:** the screens (NE11); the chart fit and the Camera baseline card's actions (NE18, NE19; `baselines_list`
is here because the page reads it).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3, §4.8 · book `10M` **MC-ND17**, MC-ND8 §1, §4,
MC-ND9 §1, §3 · book `10K` MC-ND7, §Design 4 · evidence `native_develop_r0_r1.md` §R1 (the fit that was measured) and
`tools/spikes/native_develop/fit.py` · `apps/desktop/src-tauri/src/commands/templates.rs`,
`crates/core/src/services/templates.rs`, `crates/core/src/services/looks.rs`, `crates/infra/src/imaging/mod.rs`
(decode and resize helpers).

## Files expected to change
`crates/core/src/mechanisms/match_look.rs` (new), `crates/core/src/mechanisms/mod.rs`,
`crates/core/src/services/looks.rs`, `crates/core/src/services/develop.rs` (reference rendering request),
`crates/core/src/error.rs` (append `NotSamePhoto`, `LookInUse`), `crates/core/src/ports/develop.rs`,
`crates/infra/src/sqlite/develop.rs`, `apps/desktop/src-tauri/src/commands/{looks.rs (new), templates.rs, settings.rs}`,
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/src/ne_tests.rs`,
`apps/desktop/src/services/{bindings.ts, looks.ts (new), templates.ts}`,
`apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}`,
`crates/testkit/tests/suite/native/{mod.rs, ne10_looks.rs}`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::match_look::fit_matched(x, y) -> Result<Matched>` and `apply_matched(pixel, &Matched)` (MC-ND17 §2–§3),
including the flat-neighbourhood selection.

## Tasks (in order)
1. Commands of master plan §4.8's looks rows. `looks_list` returns per look: id, name, newest revision, `where_used`
   (template shots and rules by name, Settings' main / condition, and the number of photos naming it), `matched` state
   (`none`, `fitted`, `fitted_on_earlier_version`), reference photo id.
2. `look_remove`: refused with `look_in_use` while a template shot, a rule, Settings or any photo names the look; else
   sets `removed_at` (revisions are kept: pinned photos may reference them).
3. `look_duplicate` copies the newest revision's layers and `matched` under "<name> copy".
4. Reference rendering: `look_get(id)` returns the reference photo's Original and a Before / After pair of
   `psm-img` URLs requested from the lane at `visible_preview` (Before = the baseline only; After = the look's newest
   revision), announced by `develop_rendered`.
5. Template commands carry `look` on a shot, a rule's shot change and an added shot (the fields NE6 added);
   `SettingsService::set` accepts `development.main_look` / `condition_look` (an unknown or removed look id is refused).
6. Match (MC-ND17): `look_match(id, approved_path)` — `X` from the lane (the reference photo with the look's current
   revision without `matched`, purpose preview), `Y` decoded from the chosen file; frames within 1 % else
   `not_same_photo`; both resized to 384 px on the long edge; `fit_matched`; a new look revision stores the 30 numbers,
   `fitted_on_look_rev`, the reference's `raw_hash` and `Y`'s SHA-256. `look_clear_match(id)`.
7. `looks_changed` after every write; bridge invalidates `qk.looks()` and the kept `qk.look(*)`.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE10·C1(a) | Tauri command `looks_list` | look A named by the Front shot of template "Chair" and by Settings' main look; 3 photos name it | A's `where_used` lists "Chair · Front", "Settings: main look", and `photos = 3` | 10K §Design 4 |
| NE10·C1(b) | `look_save` | contrast 20 on look A | a new revision; `looks_changed` once; photos that follow A re-resolve (NE6) | MC-ND8 §1, MC-ND9 §3 |
| NE10·C1(c) | `look_rename`, `look_duplicate` | rename A to "Main"; duplicate it | no new revision for the rename; a new look "Main copy" at revision 1 with equal layers and equal `matched` | MC-ND8 §4 |
| NE10·C2(a) | `look_remove` | a look named by a template shot; by one photo; by nothing | `look_in_use`; `look_in_use`; removed from `looks_list`, its revisions still readable by revision | MC-ND9 §6 |
| NE10·C3(a) | template command (save a shot) then arrival | the Front shot's look set to B through the command | the stored shot holds B; the next arrival on that shot is stamped B | MC-ND9 §1, 10K ND15 |
| NE10·C3(b) | `settings_set` | `development.main_look` = an id that does not exist | refused (`invalid_data`); the stored setting unchanged | MC-ND9 §1 |
| NE10·C4(a) | `fit_matched` (unit) | `Y` = a known ten-term polynomial of `X` (a synthetic 384 px image with smooth gradients in all channels) | every coefficient within 1e-6 of the known one | MC-ND17 §2, M-ND17 |
| NE10·C4(b) | same | the same pair with a hard edge whose position differs by 2 px between `X` and `Y` | coefficients still within 1e-4 (edge pixels are left out by the neighbourhood rule) | MC-ND17 §2 |
| NE10·C4(c) | same | an image with fewer than 30 usable pixels (all edges) | `invalid_data`: no fit is stored | MC-ND17 §2 |
| NE10·C5(a) | `look_match` on `TestApp` | an approved picture whose size is 10 % wider in proportion than the reference frame | `not_same_photo` ("This picture is not of the same photo"); the look has no new revision | MC-ND17 §1 |
| NE10·C5(b) | same | an approved picture = the fake engine's rendering of the reference passed through a known polynomial | a new revision with `matched` set, `fitted_on_look_rev` = the revision it was fitted on, the reference's `raw_hash`, and `Y`'s SHA-256; `X` was requested without `matched` (the fake engine's recorded request) | MC-ND17 §1–§2 |
| NE10·C5(c) | `look_save` after C5(b), then `looks_list` | contrast changed | `matched` is kept (same 30 numbers); its state reads `fitted_on_earlier_version` | MC-ND17 §4 |
| NE10·C6(a) | `TestApp::kill_and_restart`, then a render request | a look with `matched`, rendered before and after a restart | the two requests the fake engine receives are equal (same 30 numbers) and the render keys are equal | MC-ND17 invariant, M-ND17 |
| NE10·C7(a) | `look_get` | a look with a reference photo | two lane requests at `visible_preview` (Before: no look; After: the look's newest revision); two `develop_rendered` events whose URLs contain their render keys | 10K §Design 4, MC-ND10 §2 |
| NE10·C8(a) | `cr30_read_guard.test.ts` (unchanged) | `services/looks.ts` | passes: three READ exports, the rest ACTION | E14 rule 7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The linear solver for the 10 × 10 normal equations (hand-written Gaussian elimination with partial pivoting in `f64`
  is enough; no new dependency is required).
- `where_used`'s wire shape.
- The file kinds `look_match` accepts (JPEG and PNG at least; whatever `psm-infra`'s decoder reads).

## Manual try-out (owner; about 2 minutes; the screen comes with NE11)
1. `cargo test -p psm-testkit --test suite -- native::ne10_looks::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Native development: looks commands, Match to reference).

## Notes
- MC-ND17 §1 requires `Y` to be of the same RAW; the only machine check the contract gives is the frame proportion
  (1 %); the stored `raw_hash` and file hash record what was used.
- No model runs; `fit_matched` is deterministic.

## Review log

### 2026-12-21 — implement r1 (codex)

**Built.** `mechanisms/match_look.rs`: the ten-term per-channel fit (MC-ND17), flat-pixel rule, 384 px resize and frame check. Looks service and develop service: list with where-used, get, create (optionally from another look's layers), rename (no revision), save (new revision, propagation, one `LooksChanged`), duplicate, remove (refused with `look_in_use` while used), reference photo, Match, clear match. Eleven `looks_*`/`look_*` commands plus three template look commands, with settings `development.main_look`/`condition_look`. Before/After of the reference go to the lane as visible_preview. Frontend services, query keys, reads, bridge invalidation, read-guard entries and regenerated bindings. Tests: C4 unit tests in core, C1/C2/C3/C7 IPC tests in `ne_tests.rs`, C5/C6 in `testkit/suite/native/ne10_looks.rs`.

**Assumptions.** `where_used` = `{places:[{kind,label}], photos}`. `look_create.from` copies layers, not `matched`. A `matched` with no fit record reads as `fitted`. A duplicate keeps the fit record (rev 1); the reference photo is not copied. X is rendered with `render_now` at VisiblePreview, and Y is resized to X's 384 px size. The flat rule applies to both pictures. Any image the `image` crate decodes is accepted. Template shots and settings refuse an unknown or removed look (`invalid_data`). Look names are trimmed, non-empty and at most 60 characters. The fit record is stored inside the `matched` column (`{"coefficients", "fit"}`; plain arrays still read), because the domain and schema files are outside the perimeter.

**Deviations.** `infra/imaging/mod.rs::read_approved` (the image decode lives in infra; the desktop crate has `image` only as a dev-dependency). `commands/mod.rs` registers the module. `cr32_query_plans.rs` has two ALLOWED list scans. The gate's workspace test run was split into the testkit run plus the rest because of the 10-minute command limit.

**Notes.** serde_json without `float_roundtrip` reads stored f64 values back up to 1 ULP off. This is pre-existing and affects every stored float, including the baseline matrix; suggested for the backlog. Seven testkit tests (lv2_c28b, p60 c4b, p63 c1a/c3a, ucn_settings_log ×3) failed under full-suite load and passed when their files were re-run alone (25/25).
