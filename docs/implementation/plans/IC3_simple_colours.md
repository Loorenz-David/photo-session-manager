---
phase: IC3_simple_colours
title: Simpler house colours — two fills only (cream for every part including handles and metal, light greige for upholstery), handles shown by outline only, the metal grey dropped from the palette, style text v4 that also asks the model to count drawers, doors and legs, and saved settings with any earlier shipped text following it
difficulty: normal
projection: no
depends_on: [IC2_guide_sets]
blocked_on: none
---
# IC3 — Simpler house colours

**Tracker:** APPROVED (2026-12-07, opus review r1: APPROVED_WITH_NOTES; all 9 rows proved at their boundary; review-mode checks green; 3 notes in `backlog_illustrator/IC3_simple_colours.md`; narrative written)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §16 item 1 as amended 2026-12-07 (changelog **E10**), master plan illustrator §5 **HL.5** and **MIG.6**. The
owner tried the E9 build: the grey handles looked "very intense … cheap" and asked for something simpler, also for
the future local model. Of the two tested options they chose **two fills**
(`docs/intention/evidence/local_illustrator/simple_colours.jpg`, column B):
- cream `#EFE8DE` for every part (handles and metal included);
- light greige `#DDD5CA` for upholstery only;
- handles shown by their outline only.

This milestone changes:
- the house palette (`METAL` and its blend removed, `FABRIC` changes value);
- the shipped style text (`prompt_v4.txt`);
- the migration of saved settings to the new text.

**Not here:** any change to lines, label style, compose order, the check, approval, publishing, guide sets.
Drawings stored before this change keep their look until Redraw (the snap is at render, HL.3: a value or line redraw
re-snaps the stored drawing with the new palette, which is intended).

Planned by the orchestrator (owner delegation, 2026-12-07) from the owner's choice; no planner session.

## How to work this plan (flow.md §10, master plan illustrator §3)
One runner phase of **one unit**, then a `CHECKPOINT (not approved):` commit. Row ids `IC3·C<n>(<row>)`; tests are
named after their row (`ic3_c1a_palette_values`). For open details, choose the smallest option consistent with 08D §16
item 1 (E10) and HL.5 / MIG.6, and record it under **Assumptions**. Reviewer notes go to
`docs/implementation/backlog_illustrator/IC3_simple_colours.md` (new file).

**No test calls OpenAI, Shopify, Capture One, a camera or the phone.** Engine rows use
`crates/illustrate/fixtures/drawings_full/`. The three `*.v4.webp` files are new: real low-quality answers to
`prompt_v4.txt`, all judged faithful (README there).

Environmental failures are not a block:
- the Apple Vision test may fail inside the Codex sandbox only;
- a git `index.lock` refusal: leave the changes uncommitted, say so, finish DONE.

**Re-derived, never deleted.** Rows of earlier milestones that this milestone changes keep their old intent with the
new values. Each re-derivation is one line in the handoff.
- IC1·C1(a)–(d): add `v4` to their fixture loops; the palette in (b) is the new six-colour `HOUSE_PALETTE`.
- IC1·C1(e): the `palette.rs` snap unit test, with expected values recomputed for the new palette by HL.2's rule.
- IC1·C4(a): now asserts `E9_STYLE_INSTRUCTION` equals the derivation from `prompt_v3.txt`; `STYLE_INSTRUCTION` is
  IC3·C2(a).
- IC1·C5(a)–(e) and the testkit `ic1_settings` rows: `defaults_version` 3 where they pinned 2. A version-2 slot is now
  migrated for its instruction but keeps its quality (MIG.6).
- ID2 `id2_calls` (`defaults_version` 2 → 3) and `id2_settings`.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Six-colour palette, style text v4, MIG.6 | 2 | 9 | yes (engine constants, research config) |

## Read first
- `docs/process/flow.md` (§4, §4A, §7A, §10).
- `master_plan_illustrator.md` §4.9, §5 **HL** (HL.1–HL.5) and **MIG** (MIG.1–MIG.6). Names and values are exact.
- Book `08D` §16 item 1 with its E10 amendment.
- `crates/illustrate/src/{palette.rs, ports.rs, compose.rs}`.
- `crates/research/src/illustrator/config.rs`.
- `crates/illustrate/tests/engine/{ic1_look.rs, id1_render.rs}`.
- `crates/research/tests/engine/ic1_style.rs`.
- `crates/testkit/tests/suite/illustrator/{ic1_settings.rs, id2_settings.rs}`.
- `tools/spikes/dimension_illustrator/prompt_v4.txt`.

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **Handles, knobs and metal fittings are cream with an outline**, like the wood. The metal grey is gone from the
  palette, so a grey handle from an older drawing now snaps to the outline's lighter blend.
- **Upholstery is a lighter greige than before** (`#DDD5CA` instead of `#CDC3B6`), so it still reads as fabric next to
  the wood without looking heavy.
- **The style text also asks the model to count drawers, doors and legs** (the owner's sideboard came back with four
  drawers instead of five).
- **A saved style text that was never edited moves to the new text**, whether it is the one from before E9 or E9's.
  An edited text and a quality you chose stay.
- **Older drawings change colour only when they are redrawn**: Redraw, or a line or value redraw, which re-snaps the
  stored drawing at no cost.

## Unit 1 — Six-colour palette, style text v4, MIG.6

**Unit id:** `IC3·U1` · **Rows:** IC3·C1–C2 · **Changes app files:** yes

### Files
- Edited, engine: `crates/illustrate/src/{palette.rs, ports.rs}`; `crates/illustrate/tests/engine/{ic1_look.rs,
  id1_render.rs}`; new `crates/illustrate/tests/engine/ic3_colours.rs` with its `mod` line in `main.rs`.
- Edited, research: `crates/research/src/illustrator/config.rs`; `crates/research/tests/engine/{ic1_style.rs,
  id2_calls.rs}`.
- Edited, testkit: `crates/testkit/tests/suite/illustrator/{ic1_settings.rs, id2_settings.rs}`.
- Docs: `docs/guide/02_architecture.md` (§`crates/illustrate`: the six-colour palette) and
  `docs/guide/04_change_impact.md` (the palette ↔ style text row: the E9 text is named for MIG).

### Core mechanisms (the only functions with unit tests)
`palette::snap_house` (the existing unit test, re-derived) · `IllustratorSettings::from_slot` ·
`config::migrate_patch`.

### Ordered tasks
1. `palette.rs`:
   - `FABRIC = [221, 213, 202]`; remove `METAL`.
   - `HOUSE_PALETTE: [[u8; 3]; 6]` = [OUTLINE, WOOD, FABRIC, WHITE, [149, 142, 135], [140, 132, 125]].
   - Fix every use of `METAL` or the old length.
2. `ports.rs`:
   - `STYLE_INSTRUCTION` = `prompt_v4.txt`, trimmed, byte for byte.
   - The current text becomes `E9_STYLE_INSTRUCTION`.
   - `LEGACY_STYLE_INSTRUCTION` is unchanged.
3. `config.rs`: `DEFAULTS_VERSION = 3`, with MIG.6 in `from_slot` and `migrate_patch`. Quality `medium` → `low` only
   below version 2; the instruction of an earlier shipped text moves below version 3.
4. Tests, re-derivations, guide rows.

### Criteria (2 criteria, 9 rows)
Boundaries:
- the engine constants and `compose` (decoded output, as in IC1·C1);
- `IllustratorSettings` (unit, core mechanism);
- the App (testkit) for the save path.

"Non-white opaque pixels" below means alpha 255 and not `WHITE`, on `compose(&clear_white(..).drawing, &[],
ComposeOptions::default())`. The measured values before compose are in HL.5. The thresholds leave a margin for the
resize.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC3·C1(a) | `palette` constants | — | `HOUSE_PALETTE` is exactly [[59,52,48], [239,232,222], [221,213,202], [255,255,255], [149,142,135], [140,132,125]]; each blend is `floor((OUTLINE + fill) / 2)` per channel; no fill has a channel ≥ `WHITE_MIN` except WHITE | HL.5, HL.1 |
| IC3·C1(b) | `compose` | the nine `drawings_full/*.{v2,v3,v4}.webp`, no lines | every opaque pixel is one of the six `HOUSE_PALETTE` colours; no pixel is [158,150,141] or [108,101,94] (the removed metal grey and its blend) | HL.5, HL.2 |
| IC3·C1(c) | `compose` | `sideboard_front.v4`, no lines | WOOD ≥ 0.80 of the non-white opaque pixels; FABRIC ≤ 0.08 (the wood piece and its handles stay cream) | 08D §16 item 1 (E10: handles cream, outline only) |
| IC3·C1(d) | `compose` | `easychair_main.v4` and `dchairA_side.v4`, no lines | FABRIC ≥ 0.40 and ≥ 0.20 of the non-white opaque pixels respectively (upholstery reads as fabric) | 08D §16 item 1 (E10: upholstery greige) |
| IC3·C1(e) | `compose` | the three `*.v4`, no lines | IC1·C1(a)'s outline survival ≥ 0.60 holds for `v4` too (same measure) | HL.5 (the outline is still never lost) |
| IC3·C2(a) | `ports` constants | `prompt_v4.txt`, `prompt_v3.txt` | `STYLE_INSTRUCTION == v4.trim()`; `E9_STYLE_INSTRUCTION` == IC1·C4(a)'s derivation from `v3` | HL.5 |
| IC3·C2(b) | `from_slot` (unit) | `{"defaults_version": 2, "style": {"instruction": E9 + "\n", "examples": ["a1"]}, "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}}` | instruction `STYLE_INSTRUCTION`; examples `["a1"]`; style quality `medium` (a version-2 quality is the owner's) | MIG.6 |
| IC3·C2(c) | `from_slot` (unit) | (1) version 2, instruction "My own words"; (2) version 3, instruction E9's text; (3) no version, LEGACY text, quality `medium` | (1) kept; (2) kept as saved (a version-3 slot is never migrated); (3) `STYLE_INSTRUCTION` and `low` | MIG.6, MIG.2 |
| IC3·C2(d) | settings save (App, the `settings_set` path `illustrator_settings_save` uses) | stored slot `{"defaults_version": 2, "style": {"instruction": E9}, "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}}`; save `{"max_corrections": 3}` | the file's slot then holds `defaults_version` 3, `max_corrections` 3, no E9 instruction, style quality `"medium"`; the engine reads `STYLE_INSTRUCTION` and `medium` | MIG.6, MIG.4 |

### Delegated choices
The module layout of the new tests; whether C2(b)/(c) live in `ic1_style.rs` or a new `ic3_style.rs`.

### Unit test commands
- `cargo test -p psm-illustrate`
- `cargo test -p psm-research --lib illustrator::`
- `cargo test -p psm-research --test engine ic1_style:: ic3 id2_calls::`
- `cargo test -p psm-testkit --test suite illustrator::`
- `cargo clippy --workspace --all-targets -- -D warnings`

## Closing gate (once)
Run one command after the other, never in the background, never piped into `head`:
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo fmt --all -- --check`
- `cd apps/desktop && npm run typecheck`
- `cd apps/desktop && npm test`

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §`crates/illustrate`: the palette is six colours (outline, cream, light greige,
  white, two blends).
- `docs/guide/04_change_impact.md`: the palette ↔ style text row names `E9_STYLE_INSTRUCTION` and
  `LEGACY_STYLE_INSTRUCTION` as the texts MIG moves.

## Review mode
The reviewer runs once:
- `cargo test -p psm-illustrate`
- `cargo test -p psm-research --lib illustrator::`
- `cargo test -p psm-research --test engine`
- `cargo test -p psm-testkit --test suite illustrator::`
- clippy and fmt.

The implementer's full-suite stamp stands. Only B1–B4 block.

Also check, by reading:
- no `METAL` remains anywhere;
- the re-derived rows keep their old intent;
- a version-2 `medium` is never turned into `low`.

Compose `sideboard_front.v4` and `easychair_main.v4` with the CLI `psm-illustrate draw` and look at them: cream
handles with an outline, light greige cushions, dark outlines.

Notes go to `docs/implementation/backlog_illustrator/IC3_simple_colours.md`.

## Manual try-out (the narrative is built from this)
On the work Mac, with the signed build. A Redraw costs about $0.02 (low quality) plus $0.003 for the check.
1. Open the sideboard session and press **Redraw** on its card. The handles are cream with a dark outline, like the
   doors, and nothing is filled dark grey. Count the drawers: the drawing should have the same number as the photo.
2. Redraw an armchair or a dining chair with fabric: the seat and back are a light greige, and the wooden frame is
   cream.
3. Go to Settings → Illustrator. The style text mentions "two flat fill colours", unless you had edited it. Quality
   is what you last chose.

## Review log

### 2026-12-07 — implement r1 (actor codex; Claude Opus 5.5 under the runner)
- **Built:** `palette::HOUSE_PALETTE` is six colours (`METAL` and its blend removed, `FABRIC` = [221, 213, 202]);
  `ports::STYLE_INSTRUCTION` = `prompt_v4.txt` trimmed, the E9 text kept as `ports::E9_STYLE_INSTRUCTION`;
  `config::DEFAULTS_VERSION` = 3 with MIG.6 in `from_slot` and `migrate_patch` (instruction moves below 3 when it is
  LEGACY or E9; `medium` → `low` only below 2). Tests `ic3_colours.rs` (C1(a)–(e), C2(a)), `ic3_style.rs` (C2(b), C2(c),
  `migrate_patch` unit), `ic1_settings.rs::ic3_c2d_save_moves_e9_text_keeps_medium` (C2(d)); re-derivations as listed.
- **Assumptions:** C2(b)/(c) in a new `crates/research/tests/engine/ic3_style.rs` (delegated; one `mod` line in that
  crate's `tests/engine/main.rs`); C2(d) placed in `ic1_settings.rs` (the testkit file the perimeter names); IC1·C1(d)
  (single fixture, no loop) now runs on `v3` and `v4`; the snap unit test gained one case: the old metal grey
  [158, 150, 141] snaps to the OUTLINE/WOOD blend.
- **Deviations:** none.
- **Gate:** `cargo test --workspace` ok, clippy ok, fmt ok, typecheck ok, `npm test` 243 files / 1786 tests ok.

### 2026-12-07 — review r1 (actor opus): **APPROVED_WITH_NOTES**
- **Perimeter:** `git show --stat e14d8f45` = the 16 declared paths (incl. the disclosed `mod` lines in both
  `tests/engine/main.rs`); after it only the runner's handoff/prompt commits. Code tree reviewed = `e14d8f45`.
- **Checks (review mode, run once, one at a time):** `cargo test -p psm-illustrate` ok (77 engine + lib);
  `cargo test -p psm-research --lib illustrator::` ok (5); `cargo test -p psm-research --test engine` ok (463);
  `cargo test -p psm-testkit --test suite illustrator::` ok (89); clippy `-D warnings` ok; fmt ok. Implementer's
  full-suite/UI stamp stands.
- **Verified correct:** `HOUSE_PALETTE` = HL.5 exactly (blends `floor((OUTLINE+fill)/2)`: (149,142,135), (140,132,125));
  no `METAL` in code (the only [158,150,141] left are the E9 text, the snap test's old-grey case and C1(b)'s exclusion);
  `STYLE_INSTRUCTION` = `prompt_v4.txt` trimmed, `E9_STYLE_INSTRUCTION` = HL.4 derivation of v3, LEGACY unchanged;
  MIG.6 in both `from_slot` and `migrate_patch` (instruction moves below 3 for LEGACY or E9 by `trim()`; `medium` → `low`
  only below 2, so a version-2 `medium` is never lowered; version 3 read and saved as is). Rows C1(a)–(e), C2(a)–(d)
  each have a boundary test that fails on a wrong outcome (exact palette/blends/WHITE_MIN; every opaque pixel in the
  six on nine fixtures; share thresholds; outline survival; byte-exact texts; exact `from_slot`/stored-slot values).
  Re-derivations keep their intent (IC1·C1 loops gain v4, C1(d) on v3+v4, snap unit values recomputed by HL.2,
  IC1·C4(a) now pins E9, versioned-slot case moved to 3, ID2 `defaults_version` 3). Assumptions within Delegated
  choices; none contradicts 08D §16 item 1 (E10). H1–H8 hold. Guide rows 02/04 updated. CLI `draw` of
  `sideboard_front.v4` / `easychair_main.v4` looked at: cream doors and handles shown by outline, light greige
  cushions, dark outlines, no grey fill.
- **Notes (backlog_illustrator/IC3_simple_colours.md):** plan unit command lacks `--`; an older drawing re-snapped by
  a line/value redraw keeps mid-grey handles (OUTLINE/WOOD blend) until a full Redraw; drawer counting is a request
  to the model with no automated or live evidence yet.
