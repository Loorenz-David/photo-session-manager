---
plan: SC3_finders_and_methods
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# SC3 — Finders and methods: review r1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `afa0fcfd` (and the first half's WIP `542b9c25`) are in `git log`.
Passed. Process authority: `docs/process/flow.md` (no mutation probes; B1–B4 only block). Reviewed tree `b08cfee3`,
working tree clean before review.

## Verified correct
- **Perimeter.** `git diff --stat 542b9c25^ afa0fcfd` = 50 paths = the handoff's Files changed. Paths outside the
  plan's list are disclosed and needed: the `cleanup` field forces `core/{mechanisms/template.rs,
  services/template_rules.rs, services/phone_view.rs}` and 18 suite constructors; `ports/store.rs` carries
  `template_container_cleanup_set`; `p01_storage_identity` / `cr32_query_plans` enumerate the new tables;
  `ne_tests.rs` hosts the Tauri rows (master plan §4.9). `settings_file.rs` unchanged is correct: `Settings.studio`
  is `StudioSettings`, which gained `surround.max_texture` and `mask.*`.
- **Checks (reviewer run, one cargo command at a time, foreground):** `cargo test -p psm-testkit --test suite --
  native::sc3_finders::` 7/7; `cargo test -p psm-desktop --lib -- ne_tests::sc3` 2/2; `cargo test -p psm-core --lib --
  studio_cleanup mechanisms::template` 33/33; `cargo test -p psm-infra --lib -- studio sqlite` 4/4; suite modules
  t1–t4, cr8 ×2, cr11, p01, cr32, `native::sc*` 201/201; `cargo clippy --workspace --all-targets -- -D warnings` clean;
  `cargo fmt --all -- --check` clean; `npm run typecheck` clean; vitest `src/services src/lib/query` 29/29. The
  implementer's full-workspace stamp stands (46 failures = the known camera-module load flake, 118/118 alone).
- **Rows, read code → test:**
  - C1(a): `StudioService::roller_kind_create/_save` check the draft, insert with role `roller`, threshold 0.8, rev 1;
    save bumps rev; `StudioChanged` each time; `studio_get` lists kinds. IPC test asserts role, threshold, rev 1→2,
    event count 1→2, the saved band read back.
  - C2: `merge_candidates` only joins one kind's candidates at IoU ≥ 0.3, union / higher confidence / finders once,
    to a fixpoint, sorted foot x then y. Four tests with exact IoU fixtures (0.30, 0.29, 0.9 cross-kind, ordering).
  - C3: `location_gate` / `accepted` (mark and untrusted mask skip the gate; threshold inclusive). Tests at 29/31 px,
    500 px without `location`, 0.80/0.79, a far mark accepted while the same region as a found candidate is refused.
  - C4(a)/(c): finders on `SyntheticScene` through `FakeAnalysis`; IoU ≥ 0.8 per drawn roller, confidence ≥ 0.8, foot
    on the base row; shape finder 2 / none. C4(b): none without rollers; nothing accepted with the cushion (see note 2).
    C4(d) (orchestrator note N16): `mask_untrusted` true on a three-side close-up, roller accepted with the gate
    skipped and refused with it.
  - C5: `choose_method` first available in order, `name@version`; surround on plain / textured floors; m1/m2 test
    methods both orders.
  - C6(a): `set_methods` refuses `plate` (message names it reserved), repeats, unknown names before any write or event
    (test checks stored row + rev + event count), then stores (rev 2); a new set reads `["surround"]`.
  - C6(b)/(c): `SurroundMethod` — texture from a high-pass luminance ring 3 % wide outside the mask; fill is a fitted
    quadratic surface + noise hashed from (seed, pixel, channel); only region pixels written. Tests: plain floor
    available, region mean within 1 % of the ring per channel, every outside pixel bit-equal; wood grain unavailable;
    same seed bit-equal, other seed differs.
  - C7(a): `mark_roller` creates the `photo_cleanup` row with the kind's set; test reads the stored JSON on photo 1,
    no row on photo 2, unmark → `[]`.
  - C8(a)/(b): `CleanupPreset` on `Presets`, `ShotChange` (`Option<Option<…>>`; `change_of` and preset edits keep the
    stored clean-up), `AddedShot`; `checked()` refuses margins > 0.5. Tests: round-trip with exact JSON, the rule change
    keeps the shot's preset, an unedited shot is `None` = all on; 0.6 → `invalid_data`, nothing stored.
- **Assumptions.** None contradicts 10L / 10M (MC-SR9 §1–§8 read). All are delegated choices or the orchestrator note's
  recommended values; they are in the narrative in plain words.
- **H1–H8.** Hold. H7 grep (`objc2_core_image|objc2_vision|CIRAW|VNGenerate`) over the diff is clean; finders and
  methods are neutral Rust in infra; no external call, no RAW write, no new process; Tauri commands are thin DTO maps
  over core services (H8); tables come from idempotent ensure steps.
- **Guide.** `02_architecture.md` §Studio clean-up and the `04_change_impact.md` versions row (PC-5) are present.

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog.md`, entry "SC3_finders_and_methods reviewer r1":
1. The colour finder searches only the lower 35 % of the mask's box: an empty or tiny untrusted mask yields no
   candidate, and a roller high in a close-up is missed. N16 says rollers are removed in any scene → SC4.
2. C4(b)'s cushion is outside that window, so the gate assertion runs over an empty list (outcome still right).
3. C8(a)'s "clean-up unchanged" input carries the shot's own preset, so it does not distinguish copy-from-input.
4. C8 rows are asserted at the services, not through the three new Tauri template commands.

Files written by this review: the plan's Tracker line and Review log entry, `docs/implementation/backlog.md` (one
entry), `docs/implementation/narratives/SC3_finders_and_methods.md`, this handoff. No production or test file touched;
no probes applied. Nothing committed (the runner commits).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
