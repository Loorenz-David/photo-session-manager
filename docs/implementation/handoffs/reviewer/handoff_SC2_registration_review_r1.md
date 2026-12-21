---
plan: SC2_registration
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# SC2_registration — review r1

**Gate.** Tracker read `IMPLEMENTED` (2026-12-21, codex); checkpoint `9cd41cee` is in `git log`. Passed.

## Verified correct

**Perimeter.** `git show --stat 9cd41cee` = the handoff's 24 declared paths exactly. Four of them are outside the plan's
Files list, and all four are disclosed deviations the perimeter rule allows: `integrations/src/lib.rs` (paths into the
develop runtime's bind, the `develop` handle for `PlateCopyJob`, the settings re-queue, `studio` among the non-rebuilding
keys) and `infra/src/sqlite/develop.rs` (queues `studio_cleanup` at native arrival) are wiring; `cr32_query_plans.rs` and
`p01_storage_identity.rs` are table-list tests that failed only because of the new table. The develop job is in
`develop/mod.rs`, not `develop/jobs.rs` (disclosed).

**Checks (reviewer run, code tree `9cd41cee`).**
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- native::sc2_registration:: p01_storage_identity:: cr32_query_plans::` | 51 passed |
| `cargo test --workspace --no-fail-fast` | every crate green; the suite 2,995 passed / 42 failed. All 42 are in the known camera and isolated-process load-flake modules (p48, p49, p50, p51b, p53, p54, p55, p57, p60, p63, ucn_settings_log), and no SC2 file is on their path |
| same 11 modules alone | 118/118 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
No UI file changed, so `npm test` was not re-run. The implementer's UI stamp stands.

**Rows (code read, then test read).**
- **C1(a)–(c).** `studio::register_photo` → `register::register`: features from each source on both analysis renditions; `matches` (the closest descriptor, a 0.75 ratio test, one-to-one); `ransac_homography` (4-point samples, `reproj_px` inliers, `iterations`, xorshift seeded by FNV over the two analysis keys), then `refine` (normalised least squares on the inliers); then `registration_outcome`. `h` maps plate → photo, as the domain doc says. The C1(a) test maps all four plate corners and compares each with the known 2°/3 % warp within 1 px, with RMS ≤ 0.5, so a wrong `h` fails. C1(b) and C1(c) assert the exact enum.
- **C2.** `registration_outcome` follows MC-SR8 §2's first-match order. The five unit cases sit at the plan's exact boundaries (39 features; 39 inliers; 40/81; RMS 1.01; RMS 1.0 registers).
- **C3(a).** The seed comes from the keys, not from time or a random source. The test compares the serialised outcome (h + RMS) and the inlier count across two `TestApp`s.
- **C3(b).** `LooseFeatures::find` skips any point whose box of radius ⌈2 % long edge⌉ touches the mask (summed-area table). The test shows ≥ 40 features with an empty mask and < 40 with the texture masked, on the same image.
- **C4(a).** The row key = plate analysis key : photo analysis key : source ids/versions : thresholds JSON. A changed threshold re-queues `following` photos from the App's settings apply. The test asserts `stale` and a different key.
- **C5(a)/(b).** There is one PK row per (photo, current wide plate), and no plate means no row. `WidePlate::of` reads only the plate, so `studio_get` stays `present` with its time whatever the outcome. The tests assert both cases.
- **C6(a).** `register` takes `&[Box<dyn FeatureSource>]`, and the configured list is `[LooseFeatures]`. It is held structurally, as the plan says.
- **C7(a).** `queue_following_registrations` selects `source='native' AND pin_state='following'` and skips photos that already have a queued or running job. The test asserts rows for the two following photos, none for the pinned one, and an unchanged old row for the pinned one.

**Storage and files.** `plate_registrations` is made by an idempotent ensure (outcome CHECK, plate index) and passes cr32. The plate analysis and mask PNGs (`<plate_id>-analysis-<key12>.png`, `-mask-`) are written by temp file + rename, as master plan §4.5 asks.

**Assumptions.** None contradicts the book. Descriptor and solver written in-tree, and the photo analysis re-rendered: both are delegated choices. The active set supplies the wide plate: SC1 has no photo-to-set link, and with one set this matches MC-SR8. It goes to the owner in plain words and to the backlog for SC6. No-engine plate analysis deferred to registration: a fallback, harmless.

**Hard constraints.** H1 (no external write), H2 (the plate RAW copy is untouched; only PNGs beside it), H3 (pixel work is the app's own, behind ports), H4 (keyed, idempotent rows; durable jobs with retry), H5, H6, H7 (grep for `objc2_core_image|objc2_vision|CIRAW|VNGenerate` in core/infra/integrations/src-tauri finds nothing; core gains only generic `FeatureSource`/`RegistrationOutcome`), H8 (no Tauri in the logic). No secrets, no live services. The guide's §Studio paragraph was updated.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
Under `SC2_registration reviewer r1` in `docs/implementation/backlog.md`:
1. Re-registration (a new plate, or a threshold change) is library-wide, not per set. SC6 should filter by `photo_cleanup.set_id`.
2. The plate is the one of the set active at job run time, not the photo's own set.
3. The photo's analysis and mask are re-made at every registration, which is extra lane time.
4. `LooseFeatures::find` (a dense scan) and RANSAC are not yet timed at production size. Fold them into SC4/NE14 timing.
5. The full suite is again red only on the camera-module load flake (42 tests, 11 modules; 118/118 alone).

## Write perimeter (this session)
`docs/implementation/plans/SC2_registration.md` (the Tracker line and a Review log entry), `docs/implementation/backlog.md`
(appended), `docs/implementation/narratives/SC2_registration.md` (new), this handoff. No production or test file was
touched and no probe was applied. Logs in `/tmp/sc2_*.log` (not in the repo).

## ⚠ OWNER DECISIONS REQUIRED (0)
none
