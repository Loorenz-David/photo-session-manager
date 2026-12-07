---
plan: IC3_simple_colours
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: codex
---
# Handoff — IC3_simple_colours, implement r1

## What was built
- **Simpler house look.** Every delivered drawing now has two fills:
  - cream `#EFE8DE` for wood, frame, legs, doors, drawers, and also handles, knobs and metal fittings;
  - light greige `#DDD5CA` for upholstery only.
  The dark outline, white and the outline's blend with each fill stay. There is no metal grey any more: a grey handle
  in an older stored drawing snaps to the outline's lighter blend when it is redrawn.
- **Style text v4.** The shipped style text asks for "only two flat fill colours" and says handles are shown by their
  outline only. It also asks the model to count the drawers, doors and legs and draw exactly that many.
- **Saved settings follow.** If a saved style text was never edited (the pre-E9 text or the E9 text), it reads as v4,
  and it is written as v4 at the next save (`defaults_version` 3). A text the owner edited stays. A quality saved at
  version 2 (for example `medium`) stays; only a pre-E9 slot's `medium` still moves to `low`.
- Engine: `palette::HOUSE_PALETTE: [[u8; 3]; 6]`, `METAL` removed, `FABRIC = [221, 213, 202]`. Ports:
  `STYLE_INSTRUCTION` = `prompt_v4.txt` trimmed, new `E9_STYLE_INSTRUCTION`, `LEGACY_STYLE_INSTRUCTION` unchanged.
  Research: `DEFAULTS_VERSION = 3`, MIG.6 in `IllustratorSettings::from_slot` and `config::migrate_patch`.

## Tests → criterion rows
| Row | Test |
|---|---|
| IC3·C1(a) | `crates/illustrate/tests/engine/ic3_colours.rs::ic3_c1a_palette_values` |
| IC3·C1(b) | `ic3_colours.rs::ic3_c1b_palette_only` (nine fixtures, v2/v3/v4) |
| IC3·C1(c) | `ic3_colours.rs::ic3_c1c_sideboard_handles_cream` |
| IC3·C1(d) | `ic3_colours.rs::ic3_c1d_upholstery_greige` |
| IC3·C1(e) | `ic3_colours.rs::ic3_c1e_outline_survives_v4` |
| IC3·C2(a) | `ic3_colours.rs::ic3_c2a_style_text_v4` |
| IC3·C2(b) | `crates/research/tests/engine/ic3_style.rs::ic3_c2b_e9_text_follows_quality_stays` |
| IC3·C2(c) | `ic3_style.rs::ic3_c2c_own_text_and_version_3_stay_legacy_moves` |
| IC3·C2(d) | `crates/testkit/tests/suite/illustrator/ic1_settings.rs::ic3_c2d_save_moves_e9_text_keeps_medium` |
| core mechanism `migrate_patch` | `ic3_style.rs::ic3_migrate_patch_version_2_slot` |
| core mechanism `snap_house` | `palette.rs::tests::ic1_c1e_palette_snap` (re-derived) |

Re-derivations (old intent kept, new values):
- IC1·C1(a)–(c) (`ic1_look.rs`): the fixture loops now include `v4`; (b) checks against the new six-colour `HOUSE_PALETTE`.
- IC1·C1(d) (`ic1_look.rs`): it had one fixture and no loop; it now runs on `sideboard_front` `v3` and `v4`.
- IC1·C1(e) (`palette.rs` unit test): the expected values are recomputed by HL.2's rule. [100,95,90] now snaps to
  OUTLINE/FABRIC (140,132,125) and [210,200,190] to FABRIC (221,213,202). One case was added: the old metal grey
  [158,150,141] snaps to OUTLINE/WOOD (149,142,135).
- IC1·C4(a) (`id1_render.rs`): it now asserts `E9_STYLE_INSTRUCTION` equals the v3 derivation.
- IC1·C5(b) (`ic1_style.rs`): the "versioned slot stays" case is now at version 3. The `migrate_patch` test expects
  `defaults_version` 3.
- IC1·C5(c) (testkit `ic1_settings.rs`): it expects `defaults_version` 3.
- ID2 `id2_calls::id2_c7a`: `defaults_version` 2 → 3. `id2_settings::id2_c7c`: the stored slot holds `defaults_version` 3.

## Assumptions
- C2(b) and C2(c), plus a `migrate_patch` unit test, are in a new `crates/research/tests/engine/ic3_style.rs` (a
  delegated choice). That needed one `mod` line in `crates/research/tests/engine/main.rs`, which is not in the plan's
  file list.
- C2(d) is in `ic1_settings.rs`, the testkit file the perimeter names, rather than in a new testkit file.
- C1(e) measures the `compose` output directly. IC1·C1(a) measures it after encode, but IC1·C1(c) proves the encode
  leaves the image unchanged, so both measures give the same result.
- The plan's unit command `cargo test -p psm-research --test engine ic1_style:: ic3 id2_calls::` needs `--` before
  the filters. I ran `cargo test -p psm-research --test engine -- ic1_style:: ic3 id2_calls::`.

## Deviations
None.

## Files changed
- Engine: `crates/illustrate/src/palette.rs`, `crates/illustrate/src/ports.rs`,
  `crates/illustrate/tests/engine/{ic1_look.rs, id1_render.rs, main.rs}`, new `crates/illustrate/tests/engine/ic3_colours.rs`.
- Research: `crates/research/src/illustrator/config.rs`, `crates/research/tests/engine/{ic1_style.rs, id2_calls.rs, main.rs}`,
  new `crates/research/tests/engine/ic3_style.rs`.
- Testkit: `crates/testkit/tests/suite/illustrator/{ic1_settings.rs, id2_settings.rs}`.
- Guide: `docs/guide/02_architecture.md` (six-colour palette), `docs/guide/04_change_impact.md` (palette ↔ style text
  row names `LEGACY_STYLE_INSTRUCTION` and `E9_STYLE_INSTRUCTION`).
- Plan: `docs/implementation/plans/IC3_simple_colours.md` (Tracker line, Review log entry).
- This handoff (left for the runner to commit).
No archgraph or other tool-recorded state.

## Checkpoint SHA
- U1: `e14d8f45`

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | ok (77 engine tests + unit) |
| `cargo test -p psm-research --lib illustrator::` | ok (5) |
| `cargo test -p psm-research --test engine -- ic1_style:: ic3 id2_calls::` | ok (25) |
| `cargo test -p psm-testkit --test suite illustrator::` | ok (89) |
| `cargo test --workspace` | ok (exit 0; suite 2140 passed, research engine 463, none failed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `cd apps/desktop && npm test` | ok (243 files, 1786 tests) |

There were no failures, so no pre-existing failures to name.

## Manual try-out
On the work Mac, with the signed build. A Redraw costs about $0.02 (low quality) plus $0.003 for the check.
1. Open the sideboard session and press **Redraw** on its card. The handles should be cream with a dark outline, like
   the doors, and nothing should be filled dark grey. Count the drawers: the drawing should have as many as the photo.
2. Redraw an armchair or a dining chair with fabric. The seat and back should be light greige and the wooden frame cream.
3. Open Settings → Illustrator. The style text should mention "two flat fill colours", unless you edited it. Quality
   should be what you last chose.
Without spending anything: `psm-illustrate draw` on `crates/illustrate/fixtures/drawings_full/sideboard_front.v4.webp`
and `easychair_main.v4.webp`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
