---
plan: SC7_studio_calibration
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# SC7 review r1: studio calibration

Gate: the Tracker line read `IMPLEMENTED`; checkpoint `41ae1e3b903af5f1987b0a922790ee034e51eb9c` is in `git log`
(parent `2bd0d0ac`). Passed. Working tree clean at review start; no commit since the checkpoint touches code.

## Verified correct
**Perimeter.** `git show --stat 41ae1e3b` lists 20 paths. They equal the handoff's declared files changed. The five
outside the plan's Files list (`integrations/studio/mod.rs`, `core/ports/studio.rs`, `infra/imaging/studio/finders.rs`
visibility only, `p01_storage_identity.rs`, `cr32_query_plans.rs`) are disclosed with reasons and are needed. No
extra or missing paths.

**Checks** (the plan has no Review mode section, so the default; one cargo command at a time, foreground):
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- native::sc7_calibration:: p01_storage_identity:: cr32_query_plans::` | 50 passed, 0 failed (85 s) |
| `cargo test -p psm-infra --lib imaging::studio` | 13 passed (includes the 3 `calibrate` units) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npx vitest run cr30_read_guard` | 15 passed |
The implementer's full-suite stamp stands: its 80 failures came from a detached background run (master plan §7.7's
camera/sidecar family plus one timing assertion) and all 161 tests of those 13 stems passed in the foreground.

**Rows** (production code read, then its test; each test observes the row's outcome at its boundary and fails on a
wrong one):
- **C1(a)** `measure_roller`: circular mean → median offset → 95th-percentile spread + 2°; the test asserts both
  276° and 284° inside, width ≤ 20° (a complemented band would be ~340° wide and fail), height 120 ± 2, mask 6000 px,
  outline box exactly (−25, 25, −120, 0).
- **C1(b)** service + `AppCalibration` on `TestApp`: params band holds 280° and ≤ 20° wide, outline box (−40, 40, −48,
  0), `rev` + 1, `height_mm` 60, finders and location unchanged, `StudioChanged` emitted.
- **C1(c)** bare floor (`mask_px=0`) and a roller on the left edge: `InvalidValue` with the exact sentence, kind
  struct-equal to before.
- **C1(d)** the calibrated kind on SC3's two-roller scene: exactly 2 candidates accepted, IoU ≥ 0.8 with each roller.
- **C2(a)** three synthetic shots at `1 − 0.3·g(d)`, r = 12: density ±0.02, radius ±1, six contacts.
- **C2(b)** two photos refused with the sentence and no revision row; three → revision 1.
- **C3(a)** plate with set region linear (0.82, 0.80, 0.78) and tile noise: within 1 % per channel through the
  service, set rev + 1, stored value read back.
- **C3(b)** no wide plate: refused with the sentence; white and rev unchanged.
- **C4(a)** after a roller calibration, a shadow calibration and a measured white: the following photo's key changes,
  its decision file exists and its preview render key follows the new result; the published photo's key, hash,
  decision file bytes and output (name and bytes) are unchanged, its `calibration_rev` stays None.
- **C4(b)** density 0.3 stored → linear floor one row under each foot is ×0.7 ± 0.02, status `applied`, audit passes.
- **C5** (orchestrator note) every `calibration.roller/shadow/white` field compared with the stored value
  (band, min_sat, radius, density, rgb, rev, plate, photos); `plate=typed` for the typed white; refusals write
  `calibration.refused` with the ids and no calibration line.

**Seams read.** `decide_photo`: a pinned row reads its own `calibration_rev` (none stays none), a following row the
newest; `calibration_rev` enters the decision key and the row. `decisions_of` scales the stored analysis-size radius to
full resolution (`× full_w / aw`) and applies the density only where there are contact points; the renderer's
`pixels.rs` maps it to frame size. `ContactShadow.fit` is `skip_serializing_if` none, so earlier decision files keep
their bytes. The measured white goes through the typed white's validation (0 < v ≤ 1) and revision path. The new
table comes from the idempotent ensure step and is classified in `cr32`.

**Assumptions** (handoff 1–11): none contradicts 10L MC-SR5 ("Each change is a new rev. Unpublished photos re-run;
published ones keep theirs"), 10M MC-SR10 §5 or MC-SR11 §3, §6. They go to the owner in plain words in the narrative.

**Hard constraints.** H1 no external write. H2 RAWs only read (`raw_info`, analysis rendition). H3 the pixel work is
neutral Rust in `infra/imaging/studio`, within 10L. H4 each calibration is a new revision; jobs go through the existing
durable queue. H5 n/a. H7 grep of `crates/{core,infra,integrations}/src` and `apps/desktop/src-tauri/src` for
`objc2_core_image|objc2_vision|CIRAW|VNGenerate`: no hit in the diff. H8 commands are `spawn_blocking` around one
service call. No secrets, no live services. Registries appended at the end (`collect_commands!`, `readGuard.ts`).
Guide `02_architecture.md` updated for the changed area.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
Appended to `docs/implementation/backlog.md` under "SC7_studio_calibration review r1":
1. A contact-shadow calibration with no usable floor is stored as density 0 and re-cleans following photos silently.
2. The Tauri commands rebuild the integration functions' two lines instead of calling the functions the tests drive.
3. A neutral roller clears its colour band but keeps `colour` in its finders list (SC8's page should show it).
4. "Pieces without rollers" is not checked; `per_photo_rms` is logged so an odd photo shows.

Carry-forward: notes 1, 3, 4 → SC8 (the Studio set page); note 2 → any later phase touching `commands/studio.rs`.

## Lessons for the plans
- C1(b) names "Tauri command on `TestApp`", but the suite has no IPC on `TestApp`; later plans should name the
  integration function (the command's body) as the boundary.

Write perimeter of this session: `docs/implementation/backlog.md` (appended), `docs/implementation/plans/SC7_studio_calibration.md`
(Tracker line, Review log entry), this handoff, `docs/implementation/narratives/SC7_studio_calibration.md`. No production
or test file touched; no probes.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
