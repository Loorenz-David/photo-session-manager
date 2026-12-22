# Native development and studio clean-up — master plan (v1.1, 2026-12-20: amended by N14)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, registry §6, environment
§7), `master_plan_templates.md` (template names), `master_plan_settings.md` (the Settings kit §4.1, §5 KT/SH/UD) and
`master_plan_live.md` (the phone server §5), and wins over them on a name listed here. Process: `docs/process/flow.md`
(§4, §4A, §5, §9) with the deltas of §3. Planner: Claude Fable (`pipeline-planner`), from books
`docs/intention/book/10K_native_development.md`, `10L_studio_cleanup.md` and `10M_native_contracts.md` (RATIFIED
2026-12-19, changelog N10, N13; decisions R49–R52; amended N14, R53: one wide plate per set, no plate per shot). Branch `feature/native-development`. Running log:
`docs/implementation/STATUS_native.md`. Run order: `docs/implementation/phases_native.txt`.

## 1. Goal
Build books `10K` and `10L` under the contracts of `10M`: Session Manager develops the RAWs itself through an engine
behind ports (Apple's RAW engine in one adapter crate), with looks per template shot, adjustments in the existing editor,
the four-point perspective in Compose, outputs rendered from the RAW, then the studio clean-up (the wide plate, rollers, evening,
set extension), and last the retirement of Capture One from the default path. Semantics live in 10K and 10L; mechanisms
in 10M (**10M wins on any mechanism**); measurements in chapter 14 (§Native development, §Studio clean-up and the two
invariant sections). Plans implement them **verbatim and cite them**; this file only names things and orders the work.
**Where the book and this file differ, the book wins and this file is amended** (charter fold-back rule; a phase plan is
never patched into divergence).

**The owner's workflow does not change until the owner flips the switch** (10K ND12, MC-ND14 §1): every phase before
`NE12_native_source` leaves arrival, previews, export and publish on Capture One exactly as today; from NE12 on, a
session is native only when the setting says so at its creation or the person switches it.

**Not in this track:** sensor dust removal (owner N12, R51); set marks (10L SR16: only the anticipation of 10M MC-SR8 §6
and MC-SR9 §7 is built: a `role` on removable kinds and a list of registration feature sources); AI finders, AI
inpainting, AI denoise; the optional 3D LUT of a camera baseline (MC-ND16 §A.4); vibrance and a hand-drawn mask ("only
if cheap", 10K §The adjustment set: not planned); a native Metal view (10K NS7: only if the latency target is missed);
deleting the Capture One adapter's code (10K step 5 "later deleted"); converting old Capture One edits; Windows; pixel
polish of the design boards beyond a faithful first build (owner N9: "as I use it I will probably change it").

## 2. Sources of truth
| Content | Where |
|---|---|
| What the photographer gets; decisions ND1–ND15, SR1–SR16; resolutions NS1–NS8, SRS1–SRS8 | books `10K_native_development.md`, `10L_studio_cleanup.md` |
| Mechanisms MC-ND8…MC-ND17, MC-SR7…MC-SR13; resolutions R-N1…R-N15 | book `10M_native_contracts.md` (wins over 10K/10L on a mechanism) |
| Measurements M-ND1…M-ND17, M-SR1…M-SR14 | book `14_measurement_ledger.md` |
| Constraints H1–H8 (H3 rewritten at N10) | book `01_objective_and_constraints.md` |
| Runtime facts of Apple's RAW engine and Vision (IP1…IP11), work-Mac timing | `docs/intention/evidence/native_develop_r0_r1.md`; scripts `tools/spikes/native_develop/` |
| The screens (layout, states, texts; a start, N9) | `docs/intention/evidence/design/10K_editor.dc.html`, `10K_looks.dc.html`, `10L_studio_set.dc.html`, `10L_plates.dc.html` (read as text; "Lens and dust spots" is built as "Lens": no dust, N12; the per-shot plate rows of `10L_plates` and the per-shot plates of `10L_studio_set` are not built, N14) |
| Composition, the render contract, undo | books `10D` (MC-27…MC-29), `05A` (MC-2, MC-6, MC-30), `07A` (MC-10), `07B` (MC-21) |
| Templates, presets, rules, placement | book `10G` (§4, §6, §7, §11); `master_plan_templates.md` |
| Settings kit and shell | book `08E`; `master_plan_settings.md` §4.1, §5 KT/SH/UD; `apps/desktop/src/components/settings-kit/` |
| One query client per window / phone; read guard | book `11` E14 rule 7; `apps/desktop/src/lib/query/` (`readGuard.ts` `CLASSES`, `PHONE_CLASSES`) |
| Names (crates, modules, types, tables, commands, events, settings keys, files, test stems) | §4 of this file |
| Planner contracts PC-1…PC-9 (how the pieces fit; each cites the book it serves) | §5 of this file |
| Phase-local tasks, criteria, Review log | `plans/NE*.md`, `plans/SC*.md` |
| Run order | `docs/implementation/phases_native.txt` |

Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or planner-contract change
amends this file; a phase plan is never patched into divergence.

## 3. Standing rules (flow.md applies; these add to it)
- **Phases, not milestones.** One plan file per phase, at most 8 criteria each (flow §9); one implementer session, one
  review, one fix budget (flow §5), one narrative per phase (flow §7). A phase starts only when every phase in its
  `depends_on` is APPROVED; the gate is the **Tracker** line of that plan file.
- **Tests** (flow §4, §4A). One behaviour test per criterion row at the boundary the row names. Unit tests only for the
  functions a plan lists under **Core mechanisms**. No tester role, no named mutations, no mocks of internal
  collaborators. Row ids `NE<n>·C<k>(<row>)` / `SC<n>·C<k>(<row>)`; tests named after their row (`ne6_c4b_<slug>`).
- **No test needs Capture One, the camera, Shopify, a RAW file or Apple's frameworks**, except the gated classes of §7.4.
  App behaviour runs on `TestApp` with the fake engine (§4.9): the real services, lane, jobs, SQLite and renderer over
  `FakeDevelopEngine` and `FakeAnalysis`.
- **H7.** No Core Image, Vision, Metal, `CIRAWFilter` or filter name outside `crates/apple-engine`. Core holds controls
  in photographic terms and the ports of §4.2. The reviewer greps `crates/{core,infra,integrations}/src` and
  `apps/desktop/src-tauri/src` for `objc2_core_image`, `objc2_vision`, `CIRAW`, `VNGenerate`.
- **Two words, never merged** (10M §1): 10L's clean-up is `studio_cleanup` / `StudioCleanup…` in code; 10F's storage
  clearing keeps `crates/core/src/mechanisms/cleanup.rs` and `CleanupKind`. A new symbol named bare `cleanup` or
  `Cleanup` is a naming finding, except the book's own type `CleanupPreset` and table `photo_cleanup`.
- **UI words** (10L §Words): "clean-up" for content changes, "adjustments" for light and colour, "retouch" only in 07B's
  meaning; never call a content change "retouch" on screen or in a narrative.
- **Data:** no numbered migration; every new table or column comes from an idempotent `ensure` step (§4.4), as the
  tape, illustrator and settings tracks did. Every SQL literal passes `cr32_query_plans` (an index in the same ensure
  step, or an `ALLOWED` row with its reason).
- **Registries are edited append-only, at the end** (`AppEvent`, `Error` and its code tables, `collect_commands!`,
  `TauriEvents`, `store.rs`'s ensure calls, `crates/testkit/tests/suite/main.rs`, `testkit/src/lib.rs`, `readGuard.ts`,
  `keys.ts`, `reads.ts`, `bridge.ts`, the Health `names` table, the phone `FEATURES`, `wire::error_code`).
- **Read guard.** Every new export of `apps/desktop/src/services/*.ts` goes into exactly one class of `readGuard.ts`
  `CLASSES` in the same phase; every new export of `apps/desktop/src/phone/api.ts` into `PHONE_CLASSES`.
  `cr30_read_guard.test.ts` stays green unchanged.
- **Layout is not a criterion** (jsdom has no layout engine; `master_plan_settings.md` §3 "Layout rows"). The reviewer
  reads the CSS against the design file; the owner checks it in the Manual try-out.
- **Screens** use the app's tokens (`apps/desktop/src/styles/tokens.css`), the editor's existing classes
  (`features/compose/compose.css`) and, in Settings, only the Settings kit's parts (KT.1). Built faithfully to the design
  boards, without pixel polish (N9).
- **Implementers** (flow §2): `implementer: opus` on the screen phases (owner 2026-12-12: no Fable for UI, flow log v1.9); the runner's
  default elsewhere. If the owner's Fable allowance is short, the orchestrator may change a screen phase to
  `implementer: opus` (flow log v1.9) without a plan change.
- **Projection** on the phases marked `projection: yes` (§8): the contracts the inventory flagged as silent-failure
  (MC-ND9, ND10, ND11, MC-SR7, SR10, SR11) and the phases whose fixtures are owned outside our code (rule 17: Apple's
  frameworks in NE3 and NE7, the chart maker's table in NE18). Anything but a clean projection stops the runner for
  the orchestrator.
- **Perimeter** (`master_plan_corrections.md` §3 Perimeter rule): a plan's Files list is the expected perimeter;
  compiler-required construction edits and tests that fail only because of a declared addition are allowed and listed
  under **Deviations** in the handoff.
- **Guide** (flow §7A): each phase updates `docs/guide/` for what it changes, named in its plan's **Guide files**. NE3
  rewrites line 3 of the guide README's "six lines" (the app's own pixel work).
- **Public repository:** no RAW, photo, personal path, user name or chart shot is committed. Fixtures are synthetic and
  made by the tests at run time. `PSM_TEST_RAW` names a file outside the repo.
- **Day-1 measurements are owner try-outs, never phase blockers** (§9): M-ND1, M-ND2, M-ND3, M-ND4, M-ND6, the two
  production weeks of M-ND7, M-SR1, M-SR2, M-SR4 (owner's judgement), M-SR6, M-SR7 and registration on the white set.
- **Closing gate.** A phase that changes Rust: §7.3 once, at the end. A screen phase that changes no Rust file:
  `cd apps/desktop && npm run build` · `npm run typecheck` · `npm test`.
- **Reviewer notes:** appended to `docs/implementation/backlog.md` under the phase's heading (the review prompt's rule and
  NE1's practice; orchestrator 2026-12-20). A plan that adds tables names `p01_storage_identity` in its Files and test run.

## 4. Names (registry; exact)

### 4.1 Crates
- **`crates/apple-engine`** (new; package `psm-apple-engine`, lib `psm_apple_engine`; appended to the workspace
  `members`). The Apple adapter of 10K NS1: every Core Image, Vision and Metal call. Depends on `psm-core` only, plus,
  under `[target.'cfg(target_os = "macos")'.dependencies]`, `objc2 = "0.6"`, `objc2-foundation = "0.3"`,
  `objc2-core-image = "0.3.2"`, `objc2-core-graphics = "0.3.2"`, `objc2-core-video = "0.3.2"`, `objc2-vision = "0.3.2"`,
  `objc2-image-io = "0.3.2"`, `objc2-metal = "0.3.2"` (all already in `Cargo.lock`, §7.5). Constant
  `pub const DEVELOP_ENGINE_VERSION: u32 = 1;` (MC-ND11 §1). Types `AppleEngine` (implements `DevelopEngine`) and
  `AppleAnalysis` (implements `Analysis`). Modules: `raw.rs` (the RAW stage), `tonal.rs` (the adjustment stack),
  `kernels.rs` + `kernels/` (kernel sources), `warp.rs` (the perspective), `vision.rs` (the Subject mask), `context.rs`
  (the one `CIContext`), `params.rs` (recipe units → engine values; pure, no framework call), `info.rs` (EXIF and sizes).
  Own tests: `crates/apple-engine/tests/engine/main.rs` (`[[test]] name = "engine"`, one program). Example binary
  `crates/apple-engine/examples/develop_check.rs` (the owner's and the orchestrator's check on a real RAW, §7.4).
- **`psm-testkit`** gains `src/fake_develop.rs` (`FakeDevelopEngine`, `FakeAnalysis`, `SyntheticScene`) and
  `src/develop.rs` (`TestDevelop`: drives the lane by `pump()`).
- No other crate is added. Studio pixel code is platform-neutral Rust in `crates/infra/src/imaging/studio/` (PC-5).

### 4.2 Core ports (`crates/core/src/ports/`)
- `develop.rs` (new; `pub mod develop;`): `trait DevelopEngine: Send + Sync` — `identity()`, `warm_up()`, `raw_info(raw)`,
  `develop(&DevelopRequest) -> Result<LinearFrame>`, `finish(LinearFrame, &FinishRequest) -> Result<Finished>`;
  `trait Analysis: Send + Sync` — `rendition(raw) -> Result<AnalysisRendition>`, `subject_mask(&AnalysisRendition) ->
  Result<Mask>`; `trait DevelopStore` (the tables of §4.4; implemented for `SqliteStore`); `trait DevelopLane` —
  `request(LaneRequest)`, `render_now(photo_id, LanePurpose, …) -> Result<Finished>` (durable callers; amended NE2
  projection L4), `develop_now(photo_id, LanePurpose, DevelopRequest) -> Result<LinearFrame>` (same lock and admission;
  the chart's neutral linear frame, NE18 projection L2), `pump()`;
  `NoEngine` (every call fails with `Error::EngineUnavailable`).
- `studio.rs` (new): `trait StudioFinder` (`id()`, `version()`, `find(&AnalysisRendition, &Mask, &RollerKind) ->
  Vec<Candidate>`), `trait StudioMethod` (`name()`, `version()`, `available(&MethodContext, &Region) -> bool`,
  `rebuild(&mut LinearFrame, &MethodContext, &Region)`), `trait FeatureSource` (registration's feature sources, a list;
  first build: one, `LooseFeatures`; MC-SR8 §6), `trait StudioStore`.
- Exact signatures beyond these names are the implementer's, fixed by the first phase that adds each trait and listed in
  its handoff; later phases extend a trait only with methods their plan names.

### 4.3 Core domain, mechanisms and services (`crates/core/src/`)
- **Registry meanings fixed 2026-12-20 (NE7 projection L17, L18; owner N15).** `matched` = 30 numbers, channel-major
  `[R: 1,r,g,b,r²,g²,b²,rg,rb,gb][G: …][B: …]` (MC-ND17 §2's term order); any other length is `InvalidData`.
  `colour_balance` = per zone (shadows, midtones, highlights) an `[r, g, b]` shift −100…100. `colour_editor` range =
  `{hue 0…359, shift −180…180, saturation −100…100, lightness −100…100}` (N15). Subject and Background hold the tonal
  controls plus `colour_balance` and `colour_editor` (N15).
| Module (new unless said) | Holds | Phase |
|---|---|---|
| `domain/develop.rs` | `ControlId`, `ControlSpec { unit, min, max, default }`, `Layer` (held controls), `LookId`, `Look`, `CameraBaseline`, `ResolvedRecipe`, `EngineIdentity`, `PinState { Following, LookPinned, Pinned }`, `Pins`, `DevelopSource { CaptureOne, Native }` (serde and stored `capture_one` / `native`, the book's literals, MC-ND14), `PhotoDevelop`, `RenderPurpose { Preview, Output }`, `LanePurpose { Interactive, VisiblePreview, ArrivalDevelop, StudioCleanup, Output, Background }`, `LaneRequest`, `RawInfo`, `LinearFrame`, `Finished`, `AnalysisRendition`, `Mask`, `DevelopView` (the Look section's DTO), `DevelopSettings`; consts `RECIPE_SCHEMA: u32 = 1`, `PREVIEW_LONG_EDGE: u32 = 2560` | NE1, NE2, NE6, NE8 |
| `mechanisms/develop.rs` | `CONTROLS` (the registry of MC-ND8 §2), `merge`, `resolve`, `canonical_bytes`, `resolved_hash`, `hash12`, `camera_key`, `render_key`, `analysis_key`, `engine_identity_canonical`, `next_pin_state` (MC-ND9 §2), `reaches` (§3), `counters_for` (§4) | NE1, NE2, NE6 |
| `mechanisms/engine_lane.rs` | `LaneQueue` (`push`, `take_next`, `is_current`): MC-ND15 §1–§4, `estimate_peak_bytes` | NE2 |
| `mechanisms/perspective.rs` | `validate_points`, `surface_aspect`, `homography`, `perspective_frame`, `valid_region`, `rect_in_valid_region`, `default_rect_in`, `map_rect_corners` (MC-ND13 §2–§7) | NE16 |
| `mechanisms/chart.rs` | `patch_centres`, `sample_patches`, `fit_matrix`, `delta_e2000`, `reference_linear_srgb`, `evaluate`, `REFERENCE_LAB_D50` (from the evidence, §7.6); test cases in `chart_cases.json` | NE18 |
| `mechanisms/match_look.rs` | `fit_matched`, `apply_matched` (MC-ND17) | NE10 |
| `mechanisms/studio_cleanup.rs` | `arm_state`, `current_plate`, `registration_outcome`, `merge_candidates`, `location_gate`, `accepted`, `choose_method`, `decision_key`, `zone`, `gap_per_foot`, `column_shift`, `status_of`, `similar_colour`, `applies_to`, `effective_evening`, `allowance` (MC-SR7…MC-SR13; the pixel audit itself is `imaging/studio/audit.rs`) | SC1–SC6, SC11 |
| `domain/studio.rs` | `StudioSet`, `Plate`, `PlateKind { Wide, Shot }` (`Shot` reserved, never written: N14), `PlateArm`, `RegistrationOutcome { Registered { h, rms }, Stale, Unregistrable }`, `RollerKind`, `RemovableRole { Roller, SetMark }` (`SetMark` reserved, never stored: MC-SR9 §7; SC4 projection L8), `StudioCandidate` (not `Candidate`: `mechanisms/cleanup.rs` has one), `Region`, `CleanupPreset { rollers, set_extension, margins }`, `Margins`, `PhotoCleanup`, `CleanupStatus { NoneFound, Applied, Check }`, `CheckReason { CameraMoved, SimilarColour, OutsideZone, NoMethod, SetRegionUnknown, MaskUntrusted }` (`CameraMoved` reserved, never recorded: N14; `MaskUntrusted` N16, MC-SR9 §8), `StudioSettings` | SC1–SC6 |
| `services/looks.rs` | `LooksService`: looks, baselines and the session layer as immutable revisions (MC-ND8 §1) | NE1, NE10 |
| `services/develop.rs` | `DevelopService`: resolve, stamp, the person's actions (adjust, Back to look, look picker, Copy to selected, Save as look, Re-develop, Develop natively), pinning at confirmation, propagation of revisions, chart measure and confirm (NE18 projection L1) | NE4, NE6, NE8, NE12–NE14, NE18 |
| `services/studio.rs` | `StudioService`: sets, the wide plate, arming, roller kinds, calibration, clean-up decisions and jobs | SC1–SC7 |
| `services/readiness.rs` | `ReadinessService`: the report of 10K ND12 (PC-9) | NE14 |
Edits to existing modules are named in each plan (`domain/composition.rs`: `FrameSource::Native`,
`Composition.perspective`; `domain/template.rs`: `Presets.look`, `Presets.cleanup` and the same on `ShotChange`,
`AddedShot`; `mechanisms/composition.rs`: `source_switch_outcome` (NE12), `validate` takes the allowance (SC11); `mechanisms/publish.rs`:
`replacement_candidates` unchanged in form, fed per PC-4).

### 4.4 Storage (`crates/infra/src/sqlite/`)
`ensure.rs` gains `ensure_develop_tables` (NE1; extended by NE4, NE6, NE12, NE16) and `ensure_studio_tables` (SC1;
extended by SC3, SC4, SC6), both called at the end of `store.rs` `open_with_default_shape`'s ensure list. SQL in new
modules `sqlite/develop.rs` and `sqlite/studio.rs` (as `sqlite/guide.rs`).
| Table (new) | Columns | Phase |
|---|---|---|
| `camera_baselines` | `camera_key TEXT`, `rev INTEGER`, `calibration TEXT` (JSON: the 3 × 3 matrix), `tone_curve TEXT`, `chart_edition TEXT`, `delta_e_mean REAL`, `delta_e_max REAL`, `created_at INTEGER`; PK `(camera_key, rev)` | NE1 |
| `looks` | `id INTEGER PRIMARY KEY`, `name TEXT`, `reference_photo_id INTEGER`, `removed_at INTEGER`, `created_at INTEGER` | NE1 |
| `look_revisions` | `look_id`, `rev`, `global TEXT`, `subject TEXT`, `background TEXT`, `matched TEXT`, `created_at`; PK `(look_id, rev)` (the book's `looks(id, name, rev, …)` split so a rename writes no revision, MC-ND8 §4) | NE1 |
| `session_develop` | `session_id`, `rev`, `overrides TEXT`, `created_at`; PK `(session_id, rev)` | NE1 |
| `photo_develop` | `photo_id INTEGER PRIMARY KEY`, `source TEXT`, `look_id`, `overrides TEXT`, `by_hand INTEGER`, `pin_state TEXT`, `baseline_rev`, `look_rev`, `session_rev`, `engine TEXT`, `resolved_json TEXT`, `resolved_hash TEXT`, `analysis_key TEXT`, `adjusted_gen INTEGER`, `rendered_gen INTEGER`, `retouch_gen INTEGER`, `render_key TEXT`, `preview_path TEXT`, `thumbnail_path TEXT`, `updated_at INTEGER` | NE4 (row, files), NE6 (pins, counters) |
| `develop_measures` | `id`, `kind TEXT` (`arrival_preview` / `interactive` / `output` / `studio_cleanup` / `develop_failed`), `ms INTEGER`, `at INTEGER`; index `(kind, at)` | NE14 |
| `studio_sets` | `id`, `name`, `active INTEGER`, `rev INTEGER`, `set_region TEXT`, `reference_white TEXT`, `even_background INTEGER DEFAULT 0`, `methods TEXT` (ordered names; default `["surround"]`, `plate` reserved: N14), `created_at` | SC1 |
| `plates` | `id`, `set_id`, `shot_key TEXT` (NULL; reserved with `kind = shot`, N14), `kind TEXT` (`wide`; `shot` reserved, never written: N14), `file TEXT`, `raw_hash TEXT`, `camera_key TEXT`, `focal_mm REAL`, `captured_at`, `superseded_by` | SC1 |
| `plate_sources` | `path TEXT PRIMARY KEY` (canonical, MC-1), `raw_hash TEXT`, `plate_id INTEGER` | SC1 |
| `plate_arms` | `id`, `set_id`, `session_id`, `armed_at`, `ended_at`, `ended_by TEXT` (`exposure` / `expired` / `cancel` / `session`) | SC1 |
| `plate_registrations` | `photo_id`, `plate_id`, `key TEXT`, `outcome TEXT`, `h TEXT`, `rms REAL`, `inliers INTEGER`, `matches INTEGER`, `at INTEGER`; PK `(photo_id, plate_id)` | SC2 |
| `roller_kinds` | `id`, `set_id`, `name`, `role TEXT DEFAULT 'roller'`, `height_mm REAL`, `finders TEXT`, `params TEXT`, `threshold REAL DEFAULT 0.8`, `rev INTEGER` | SC3 |
| `studio_calibration` | `set_id`, `rev`, `contact_shadow TEXT`; PK `(set_id, rev)` | SC7 |
| `photo_cleanup` | `photo_id INTEGER PRIMARY KEY`, `set_id`, `enabled INTEGER DEFAULT 1`, `even_override INTEGER`, `marks TEXT`, `decision_key TEXT`, `result_hash TEXT`, `status TEXT`, `reasons TEXT`, `found TEXT`, `methods TEXT`, `plate_id`, `wide_plate_id`, `calibration_rev`, `pinned INTEGER DEFAULT 0`, `pinned_evening INTEGER`, `engine TEXT`, `rev INTEGER`, `updated_at` | SC3 (row, marks), SC4 (decisions), SC5 (evening override), SC6 (stamped at arrival, pinning) |
New columns: `sessions.development_source TEXT` (NE12); `compositions.perspective TEXT` (JSON, NE16);
`template_containers.look_id INTEGER` and the rule tables' look columns (NE6); the same tables' `cleanup TEXT` (JSON
`CleanupPreset`, SC6); `camera_exposures.kind TEXT` (`plate` or NULL, SC1).
`crates/infra/src/settings_file.rs` `Settings` gains `#[serde(default)] development: DevelopSettings` and
`#[serde(default)] studio: StudioSettings` (§4.7).

### 4.5 Files on disk (`crates/infra/src/media_store.rs`, `paths.rs`; MC-ND10 §2, MC-ND12 §3, MC-SR7 §4, MC-SR10 §1)
`<pk2>/<pk>` is the RAW's path key as the existing stores use it.
- Native preview `previews/<pk2>/<pk>/native-<uid12>-<render12>.jpg`; thumbnail `…/native-<uid12>-<render12>-thumb.jpg`.
- Native output `outputs/<pk2>/<pk>/<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg` (Capture One photos keep `g<gen>`).
- Derived `derived/<pk2>/<pk>/analysis-<key12>.png`, `mask-subject-<key12>.png`, `cleanup-<key12>.json` (+ `cleanup-<key12>-*.png` fields).
- Plates `plates/<set_id>/<plate_id>.<ext>`; a plate's own analysis files beside it: `<plate_id>-analysis-<key12>.png`, `<plate_id>-mask-<key12>.png`.
- Interactive images `psm-img://photo/<photo_id>/<render12>` (served from memory; never a file).
- New stores in `media_store.rs`: `NativePreviewFiles`, `DerivedFiles`, `PlateFiles`; `OutputFiles` gains the native
  name. `AppPaths::create` adds `derived`, `plates`.

### 4.6 Integrations (`crates/integrations/src/`)
- **Lane threading contract (NE2 projection L2, L5, L16; wins over the text below where they differ).** The runtime
  claims due job rows of its kinds at each lane step and pushes each as a durable `LaneRequest`, so the order is the
  queue's (MC-ND15 §1); a row is `done` / `retry` from its request's completion. `render_now` pushes a durable request
  and waits for its completion; with no lane thread started it serves the queue on the caller's thread, in order, up
  to and including its own request; it is never called from the lane thread. The lane thread belongs to the process
  (`Lanes`, its own stop), is started at launch when `run_startup`, and `pump()` is a no-op once it runs. The runtime
  gets each build's store, Health and events through a per-build `bind` (the `camera_runtime.bind` precedent); the
  identity check and Health `engine` run at `set_engine` and at each bind.
- `develop/mod.rs` (new; `pub mod develop;`): `DevelopRuntime` — one per process, created in
  `open_with_adapter_bind` and carried in `Lanes` (`lib.rs`, the struct the launch gate and the work runtime live in), so
  a settings save never loses the warm engine (MC-ND15 §5). `set_engine(Arc<dyn DevelopEngine>, Arc<dyn Analysis>)`
  (production: `AppleEngine`; `TestApp`: the fakes; unset: `NoEngine`), `start_lane()` (production thread; warms the
  engine), `pump()` (tests), and the `DevelopLane` port. `develop/jobs.rs`: job kinds `develop_native`,
  `analyse_native`, `studio_cleanup` (durable, H4; claimed only by the runtime: the App's general runner excludes them
  with `excluding_kinds`). `develop/render.rs`: the native branch of `RenderOutputJob` (`render_output.rs`).
  `develop/interactive.rs`: the in-memory image cache behind `psm-img://`.
- `studio/mod.rs` (new): wiring of `StudioService`, the plate diversion at arrival, the finders and methods list.
- `crates/infra/src/imaging/studio/` (new): `features.rs` (`LooseFeatures`), `register.rs` (RANSAC homography),
  `finders.rs` (`ColourFinder`, `ShapeFinder`; `location` is the gate, not a finder), `methods.rs` (`SurroundMethod`;
  no `PlateMethod`: anticipated, N14), `pixels.rs` (shift, contact shadow, shadow ratio, evening, set extension, outside fill),
  `set_region.rs`, `calibrate.rs`, `audit.rs`.
  `crates/infra/src/imaging/render.rs` gains `render_frame` (MC-28 steps 2–8 on pixels held in memory; `render_output`
  becomes decode + `render_frame`).
- `phone/studio.rs` (new, SC1): the phone routes of §4.8.

### 4.7 Settings keys (`settings.json`)
- `development.source`: `"native"` (default, also when missing; N18, 2026-12-21) | `"capture_one"` (MC-ND14 §1). A file that
  already says `"capture_one"` keeps it until the person switches.
- `development.shadow_previews`: bool, default `true` (PC-2).
- `development.main_look`, `development.condition_look`: look id or `null` (MC-ND9 §1).
- `studio.registration.{min_features: 40, min_inliers: 40, min_inlier_ratio: 0.5, max_rms_px: 1.0, reproj_px: 2.0,
  iterations: 2000}` (MC-SR8 §2 defaults).
- `studio.surround.max_texture`: `0.015` of full scale (a first value; tuned on the studio's first day, 10L §White
  studio, day 1; no criterion asserts this literal).
- `capture.root`: path, default `~/Pictures/Session Manager/Capture` (NE20; PC-8).
- `SettingsService::set` accepts `development`, `studio`, `capture`; `SettingsSetContext::prepare` lists them among the
  keys that never rebuild the App. The app's table `settings` keeps state: `engine.os_build` (MC-ND11 §2).

### 4.8 Commands, events, routes
Tauri commands in new files `apps/desktop/src-tauri/src/commands/{develop.rs, looks.rs, studio.rs}`; TS wrappers in new
`apps/desktop/src/services/{develop.ts, looks.ts, studio.ts}`; keys in `lib/query/keys.ts`, reads in `reads.ts`.
| Command (Rust) | TS export · class · key | Phase |
|---|---|---|
| `develop_get(photo_id) -> DevelopView` | `developGet` · READ · `qk.develop(photoId)` | NE5 (source, both previews), NE8 (controls) |
| `develop_controls() -> Vec<ControlSpec>` (the registry, for the sliders) | `developControls` · READ · `qk.developControls()` | NE8 |
| `develop_adjust(photo_id, layer, changes, gesture_id)` · `develop_back_to_look(photo_ids)` · `develop_set_look(photo_ids, look_id)` · `develop_copy_to(photo_id, photo_ids)` · `develop_save_as_look(photo_id, name)` · `develop_session_layer_set(session_id, changes)` | `developAdjust` … · ACTION | NE8 |
| `develop_interactive(photo_id, layer, changes) -> { url, render12 }` (not saved; MC-ND15 `interactive`) | `developInteractive` · ACTION | NE8 |
| `looks_list() -> Vec<LookView>` · `look_get(id)` · `baselines_list()` | `looksList` · `lookGet` · `baselinesList` · READ · `qk.looks()`, `qk.look(id)`, `qk.baselines()` | NE10 |
| `look_create(name, from)` · `look_rename` · `look_save(id, layer, changes)` · `look_duplicate` · `look_remove` · `look_set_reference(id, photo_id)` · `look_match(id, approved_path)` · `look_clear_match(id)` | `lookCreate` … · ACTION | NE10 |
| `session_source_set(session_id, source)` · `develop_natively(photo_ids)` · `redevelop(session_id | photo_ids)` · `readiness_get()` · `readiness_mark_look_approved(on)` | `sessionSourceSet` · `developNatively` · `redevelop` · ACTION; `readinessGet` · READ · `qk.readiness()` | NE12, NE14 |
| `perspective_set(photo_id, points, aspect, revision)` · `perspective_clear(photo_id, revision)` (in `commands/compositions.rs`, append) | `perspectiveSet` · `perspectiveClear` · ACTION (`services/compositions.ts`) | NE16 |
| `chart_measure(photo_id, corners, edition) -> ChartResult` · `chart_confirm(token)` | `chartMeasure` · `chartConfirm` · ACTION | NE18 |
| `studio_get() -> StudioView` (with the set's wide plate and the open arm; N14: no `plates_state`, no per-shot read) · `cleanup_get(photo_id) -> CleanupView` | `studioGet` · `cleanupGet` · READ · `qk.studio()`, `qk.cleanup(photoId)` | SC1, SC4 |
| `plate_arm(session_id)` (arms the active set's wide plate; N14: no shot key, no kind) · `plate_arm_cancel()` · `studio_set_name` · `studio_set_active` (SC1) · `studio_set_methods(order)` · `roller_kind_create` · `roller_kind_save` · `roller_kind_remove` · `cleanup_mark_roller(photo_id, kind_id, box)` · `cleanup_unmark(photo_id, index)` (SC3) · `studio_set_even_background(on)` · `studio_set_reference_white(value)` · `studio_set_outline(points)` · `cleanup_set_evening(photo_id, on | null)` (SC5) · `cleanup_set_enabled(photo_id, on)` (SC6) · `roller_kind_calibrate(kind_id, photo_id)` · `contact_shadow_calibrate(photo_ids)` · `reference_white_measure()` (SC7) | same names camelCase · ACTION | SC1, SC3, SC5–SC7 |
Events (`AppEvent`, appended; Tauri names snake_case; class EVENT): `DevelopChanged { photo_id }` → `develop_changed`
(invalidates `qk.develop(id)`); `DevelopRendered { photo_id, render12, url }` → `develop_rendered` (an interactive
result; written to the editor's picture, never a query); `LooksChanged` → `looks_changed`; `StudioChanged` →
`studio_changed` (invalidates `qk.studio()`); `ReadinessChanged` → `readiness_changed`.
`PhotoChanged` and `SessionChanged` keep announcing preview and dirty changes as today.
Errors (`Error`, appended; code · text): `EngineUnavailable` · `engine_unavailable` · "This Mac cannot develop photos";
`ControlOutOfRange { control }` · `control_out_of_range` · "<control> is outside its range"; `CaptureOneNeeded` ·
`capture_one_needed` · "Capture One is needed to render this photo" (MC-ND14 §4); `PerspectiveInvalid` ·
`perspective_invalid` · "Those four points do not form a usable rectangle"; `NotSamePhoto` · `not_same_photo` · "This
picture is not of the same photo" (MC-ND17 §1); `LookInUse` · `look_in_use` · "This look is still used"; `NoActiveSet` ·
`no_active_set` · "No studio set is active".
Phone (`/api/phone/v1`, paired token; actions through `routes.rs` `action`): `POST /plates/arm {session_id}` (the wide
plate, N14), `POST /plates/cancel`; the session feed gains `wide_plate: {state, taken_at, armed}`; `hello.features` gains
`"plates"` (last). Phone `api.ts`: `plateArm`, `plateCancel` (ACTION).
Health codes: `engine` ("Photo engine"), `baseline` ("Camera baseline"), `macos_update` ("macOS update"), `derived`
("Rebuilt files"); the existing Capture One codes follow MC-ND14 §5.
`psm-img` URI scheme: registered once in `apps/desktop/src-tauri/src/lib.rs` `run()`
(`register_asynchronous_uri_scheme_protocol`); answers from `develop/interactive.rs`; 404 for a key it does not hold.

### 4.9 Test layout and the fake engine
- Rust behaviour tests: `crates/testkit/tests/suite/native/{mod.rs, ne1_recipes.rs, …, sc11_beyond_edge.rs}` (one
  `mod native;` line appended to `suite/main.rs`); run one stem with
  `cargo test -p psm-testkit --test suite -- native::ne6_pinning::`.
- Core mechanism unit tests inline in their module (`crates/core/src/mechanisms/<m>.rs`), named `mc_nd<n>_<slug>` /
  `mc_sr<n>_<slug>`. Studio pixel unit tests inline in `crates/infra/src/imaging/studio/*.rs`.
- Adapter tests: `crates/apple-engine/tests/engine/` (§7.4 classes). Tauri command rows:
  `apps/desktop/src-tauri/src/ne_tests.rs` (new, `#[cfg(test)] mod ne_tests;`).
- UI tests: `apps/desktop/src/features/compose/__tests__/ne*_*.test.tsx`, `features/settings/__tests__/ne*_*.test.tsx`
  and `sc*_*.test.tsx`, `features/workspace/__tests__/…`, `phone/__tests__/sc10_*.test.tsx`,
  `lib/query/__tests__/ne*_bridge.test.ts`; services mocked with `vi.mock('@/services/<module>')`.
- **`FakeDevelopEngine`** (`crates/testkit/src/fake_develop.rs`): a deterministic engine over files the tests write. A
  test "RAW" is a PNG saved under a RAW extension by `SyntheticScene` (solid fields, a piece, rollers of a given hue and
  height, a plate of the same scene, a known homography); `raw_info` reads its size and a small JSON trailer (camera
  make and model, `f35`, orientation); `develop` returns its pixels in linear light scaled by the recipe's exposure and
  white balance; `finish` applies a fixed, documented arithmetic per control (so a different recipe gives different
  pixels and equal recipes equal pixels); its identity is `{adapter: 1, raw_decoder: "fake-1", vision: "fake-1",
  os_build: <settable>}`. It records every request (`calls()`), can fail the next call, and can hold a call until
  released (lane order rows). **`FakeAnalysis`**: rendition = the scene scaled to 2560 on the long edge; Subject mask =
  every pixel that differs from the scene's declared background colour (so rollers are inside it, as Vision's mask
  includes them). Fakes only produce shapes the real adapter can produce (the grounded shapes of §7.5).
- `TestApp` binds the fakes through `DevelopRuntime::set_engine` and pumps the lane inside `tick`; a test that needs
  "no engine" leaves `NoEngine`. `FakeCaptureOneScripting` gains the fault `fail_all` (every script fails; calls are
  still recorded) for M-ND7's rows (NE12, NE13); `TestApp::without_editing()` (NE20) starts the app in that state.

## 5. Planner contracts (how the pieces fit; each serves the book section named)
- **PC-1 Every photo has a `photo_develop` row** from NE4 on, created in the transaction that creates the photo row
  (`source` = its session's, MC-ND14 §1; before NE12 always `capture_one`). An older photo gets its row the first time
  it is read (`source = capture_one`; `pin_state = pinned` when a confirmed publish run holds it, else `following`).
- **PC-2 Shadow recipes** (10K step 1, MC-ND10 §4). A Capture One-sourced photo may have a native rendering beside its
  Capture One preview when `development.shadow_previews` is on: made at lane purpose `background`, shown only through
  the source tag, never fed to an output, an export, a research copy or the phone. A change to a shadow recipe moves
  only `photo_develop.adjusted_gen` (so its native preview re-renders); it never moves `retouch_gen` or `change_seq`
  and never dirties a session (it is not the photo's published rendering; 07B's retouch for such a photo is still
  Capture One's hook). The pin-state table of MC-ND9 §2 runs on it unchanged.
- **PC-3 One path, equal bytes** (M-ND11, M-SR5, M-SR10). A render whose effective clean-up performs no pixel operation
  (off, or decisions with nothing to apply) goes through exactly the same engine calls and buffers as a render with
  clean-up `"off"`, so the two are byte-identical; only the render key (and so the file name) may differ.
- **PC-4 One generation reader** (MC-ND9 §5). Every caller that asks "is this output or link stale" asks
  `DevelopService::generations(photo_id)`, which answers from `photo_develop` for a native photo and from `raw_state`
  for a Capture One photo. `replacement_candidates` keeps its signature; its `raw_retouch_gens` map is filled by that
  reader.
- **PC-5 Clean-up pixels are neutral Rust between two engine calls** (MC-ND2 order, MC-SR10 §2, H7). The engine's
  `develop` returns the lens-corrected linear frame; `crates/infra/src/imaging/studio/` changes it inside the zone and
  audits it; the engine's `finish` applies the perspective, the adjustment stack through the masks and hands back the
  pixels the MC-28 renderer frames and encodes. A change to a method or finder bumps its own `version()` **and**
  `DEVELOP_ENGINE_VERSION` (MC-ND11 §1 lists clean-up methods).
- **PC-6 The engine never writes a product file.** Previews, thumbnails, outputs, masks and decisions are written by
  `psm-infra` stores (temp + rename), from pixels the engine returned; the adapter crate has no path of the data
  directory in it.
- **PC-7 Kernels need no build-time Metal compiler.** The dev Mac has only the Command Line Tools (`xcrun -f metal`
  fails, §7.1). The adapter's kernels are either Metal source strings compiled at warm-up
  (`CIKernel::kernelsWithMetalString_error`, §7.5) or look-up tables computed in Rust and applied with Core Image's
  built-in colour-cube filter; NE7's projection settles which, and the criteria hold for either.
- **PC-8 The app-owned capture root** (MC-ND14 §6) is the setting `capture.root`, default
  `~/Pictures/Session Manager/Capture`, shown and changeable in Settings › Storage; the Capture One root stays scanned
  while a photo that is not cleared has its RAW there.
- **PC-9 Readiness report** (10K ND12 "the app reports when M-ND1…M-ND4 pass"). `ReadinessService` reads
  `develop_measures` and the newest baseline: M-ND1 = native develops since the first one (count, failures, days
  covered; passes at ≥ 500 files over ≥ 14 days with 0 failures); M-ND2 = the active camera's `delta_e_mean ≤ 2.0` and
  `delta_e_max ≤ 4.0`; M-ND3 = the owner's own mark ("I compared 30 items and approve the look"); M-ND4 = p95 of
  `arrival_preview ≤ 2000 ms`, `interactive ≤ 150 ms`, `output ≤ 3000 ms` over the last 200 of each (the publish
  comparison of M-ND4 stays the owner's observation). The report never flips the setting.

## 6. Delegated choices decided once (each one sentence in a narrative's "Choices made for you")
- Shadow native previews are on from the first phase and can be switched off in Settings › Capture One (they cost
  background engine time only).
- A look's name is kept apart from its values, so renaming a look re-renders nothing.
- "Colour ranges, curves, detail ›" in the editor opens Settings › Looks on the photo's look (where looks are really
  edited, 10K §Design 4); the editor's own disclosure keeps Light and Colour.
- The chart shot is an ordinary photo in any session; Calibrate from chart asks which photo to use.
- The app-owned capture folder is `~/Pictures/Session Manager/Capture`, changeable in Settings › Storage.
- The readiness card lives in Settings › Capture One beside the development source switch.
- ~~Take clean plate on the Mac sits on each shot of the workspace's template grid. Every template shot can have a plate;
  a shot without one reads "No plate yet · the surrounding floor is used"; a session without template shots reads "No
  plate needed: surrounding floor" (owner card OD-1 in the planning handoff asks whether a shot should be markable as
  hand-held; this is what is built on silence).~~ **Card OD-1 closed by the owner (N14, R53):** no plate per shot and no
  hand-held switch. Take / Retake wide plate sits in the session's ⋯ menu (`SessionActionsMenu`) on the Mac, in the
  item drawer (the session's menu) on the phone, and on Settings › Studio set; while armed the workspace reads "Next
  shot is the wide plate…" with Cancel.
- A studio set is created the first time Settings › Studio set is opened ("Studio", active).

## 7. Environment (verified on this Mac by running the commands, 2026-12-19, branch `feature/native-development` at `c16b1754`)
### 7.1 Tools and commands
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Machine | `sw_vers`; `sysctl -n machdep.cpu.brand_string` | macOS 26.5.2 (build 25F84), Apple M4 Pro |
| Node, Rust | `node --version`; `cargo --version`; `rustc --version` | v22.22.3; cargo 1.99.1; rustc 1.99.1 |
| Build dir | `.cargo/config.toml` `target-dir = "apps/desktop/src-tauri/target"` | **absent at the start (cleaned 2026-12-19); cold build of the test program 1 m 17 s** |
| Frontend deps, web build | `apps/desktop/node_modules` (341 entries), `apps/desktop/dist` present | no `npm ci` needed |
| One behaviour stem, cold | `cargo test -p psm-testkit --test suite -- p01_storage_identity::` | 20 passed; 79 s wall including the build |
| One behaviour stem, warm | `cargo test -p psm-testkit --test suite -- p29_master_and_output_render::` | 26 passed; 9.6 s wall |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; 97 s (cold for the non-test targets) |
| Format | `cargo fmt --all -- --check` | exit 0; 2 s |
| Full Rust suite | `cargo test --workspace --no-fail-fast` | 4 965 tests in 26 result lines; 660 s wall; see §7.7 |
| Typecheck | `cd apps/desktop && npm run typecheck` | clean; 7 s |
| UI tests, one folder | `cd apps/desktop && npx vitest run src/features/compose` | 27 files, 210 tests passed; 7 s |
| UI tests, all | `cd apps/desktop && npm test` | 351 files, 2 457 tests passed; 85 s |
| Metal compiler | `xcrun -f metal`; `xcrun -f metallib`; `xcode-select -p` | **both missing**; `/Library/Developer/CommandLineTools` (PC-7) |
| Bindings | `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| Dev app on scratch data | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev` | — |

### 7.2 How a test gets its data directory
`TestApp::new()` (`crates/testkit/src/test_app.rs`) makes a `tempfile::TempDir`, builds `AppPaths::for_dir` on it and
opens a real SQLite file inside; the configured data directory is never touched. Tests share one process: no
environment variables, current directory or fixed temp paths (`psm_testkit::isolation::in_own_process` for the rare
process-wide need). The dev app uses `PSM_DATA_DIR` (`crates/infra/src/paths.rs` `from_env_or_default`).

### 7.3 Closing gate (Rust phases), once, one command after the other
`cd apps/desktop && npm run build` · `cargo test --workspace --no-fail-fast` ·
`cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. One cargo command at a time, never in the background, never piped
into `head` (flow §4A). If reality disagrees with §7, the session updates this section.

### 7.4 Tests that need Apple's frameworks or a real RAW (only in `crates/apple-engine/tests/engine/`)
| Class | Runs when | What | Who runs it |
|---|---|---|---|
| A — pure | always (`cargo test --workspace`) | `params.rs` mappings, kernel source or table generation, the identity's canonical form: no framework call | everyone |
| B — frameworks, synthetic input | `PSM_APPLE_TESTS=1` | Core Image and Vision on images the test draws (the adjustment stack, the warp, the mask of a drawn shape, repeat renders) | the implementer (`PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine`); if its sandbox refuses the frameworks (seen before: Vision model loads failed in the Codex sandbox, MT3 Review log), it reports that line and the orchestrator runs the command outside the sandbox before review |
| C — a real RAW | `PSM_APPLE_TESTS=1` and `PSM_TEST_RAW=<file outside the repo>` | decode, pinned decoder, sizes (IP5), two renders equal (M-ND11), mask repeatable (IP7) | the orchestrator on the dev Mac, and the owner's try-out through `cargo run -p psm-apple-engine --example develop_check -- <RAW> <out dir>` |
An unset gate prints `skipped: PSM_APPLE_TESTS not set` (or `PSM_TEST_RAW`) and passes; a criterion row proven only by
class B or C says so in its Boundary cell, and its phase's Review log records the command and its result. Nothing in
`crates/testkit` or the app suite depends on these classes.

### 7.5 External shapes grounded for this track (charter rule 17)
- **`objc2-core-image` 0.3.2** (`~/.cargo/registry/src/*/objc2-core-image-0.3.2`, read 2026-12-19; in `Cargo.lock`
  with `objc2-core-graphics`, `objc2-core-video`, `objc2-image-io`, `objc2-io-surface`, `objc2-metal`, `objc2-vision`
  0.3.2 and `block2` 0.6.2, so the new crate resolves offline): `src/generated/CIRAWFilter.rs` —
  `filterWithImageURL` (425), `nativeSize` (112), `properties` (116), `orientation` (121), `supportedDecoderVersions`
  (107), `decoderVersion` / `setDecoderVersion` (140, 145), `scaleFactor` / `setScaleFactor` (149, 154), `exposure` (158,
  163), `neutralTemperature` / `neutralTint` (363–377), `isLensCorrectionSupported` / `setLensCorrectionEnabled` (225,
  234), the noise, sharpness, contrast, detail and moiré amounts (238–315), `linearSpaceFilter` /
  `setLinearSpaceFilter` (381, 386); `CIContext.rs` — `contextWithOptions` (319), `kCIContextWorkingColorSpace` (74),
  `kCIContextWorkingFormat` (94), `render_toBitmap_rowBytes_bounds_format_colorSpace` (456); `CIKernel.rs` —
  `kernelsWithMetalString_error` (42), `kernelWithFunctionName_fromMetalLibraryData_error` (53). Every method is
  `unsafe`.
- **Runtime facts** (evidence §Inventory probes): decoder `"8"` is today's default and 7 differs (IP4); lens correction
  keeps 9504 × 6336 and a preview at `2560 / long edge` is 2560 × 1707 (IP5); equal recipes give equal bytes in one and
  in two processes (IP1, IP2); `linearSpaceFilter` runs after lens correction (IP9); the Vision mask is repeatable and
  size-dependent (IP7); a band differs from a whole render (IP8); two full-size 16-bit copies reach 3.95 GB (IP11).
  **UNPROBED:** orientation 6/8 (IP6); a kernel compiled from a Metal string at run time is **probed 2026-12-20** (NE7 projection: compiles and renders with
  Command Line Tools only; the function must be `[[stitchable]]` inside `extern "C" { namespace coreimage { … } }`; the
  colour-cube fallback is dropped, PC-7).
- **Vision from Rust** is already in the repository: `crates/illustrate/src/vision.rs`
  (`VNGenerateForegroundInstanceMaskRequest` through `objc2-vision`), the shape `AppleAnalysis` follows.
- **The existing renderer** the native output re-uses: `crates/infra/src/imaging/render.rs` `render_output` (decode,
  sRGB → linear 16-bit, turns, pixel rect, straighten, Lanczos3, one JPEG encode with the metadata allowlist of
  `imaging/metadata.rs`).

### 7.6 Owed before NE18 is dispatched (rule 17; 10M MC-ND16 §A.3)
The ColorChecker Classic reference table (24 patches, L\*a\*b\* D50, the formulation sold since November 2014) is **not
yet in the evidence**: the maker's page refused an automated read on 2026-12-19. Before `NE18_chart_calibration` is
dispatched, the orchestrator adds a section "ColorChecker reference" to
`docs/intention/evidence/native_develop_r0_r1.md` with the 24 rows, the source's name and date, and a second table "ΔE2000 check pairs" (the published test pairs
of Sharma, Wu and Dalal, 2005, with their expected values), also with its source. NE18's plan reads both from there;
its projection checks them value by value. No other phase waits for it.

### 7.7 Baseline (this branch before any phase)
`cargo test --workspace --no-fail-fast` on 2026-12-19: **4 962 passed, 3 failed**. The three failures are
`ucn_settings_log::ucn_c4a…`, `ucn_c4b…`, `ucn_c4c…` in the suite program, each with "start the isolated test process:
Bad file descriptor" (`crates/testkit/src/isolation.rs`): the planner ran this one command detached from a terminal, and
the tests that start a child test process need the terminal's file descriptors. Run in the foreground
(`cargo test -p psm-testkit --test suite -- ucn_settings_log::`) the same three **pass** (3 passed, 0.4 s). So the
baseline is green when the gate is run as flow §4A says (foreground, one command at a time); a session that sees these
three fail has run cargo in the background. The suite program alone holds 2 845 tests (254 s); `psm-illustrate`'s
engine tests take 83 s (they load Vision).

## 8. Tracker and phases
Each plan file's **Tracker** line is that phase's row (sessions change only that line). Current: all `NOT_STARTED`
(2026-12-19). Criteria and row counts are derived from the plan files (the commands are in `STATUS_native.md`).
| # | Id | Builds | Impl. | Diff. | Proj. | depends_on | The owner can try |
|---|---|---|---|---|---|---|---|
| 1 | `NE1_recipes` | controls, layers, the resolved recipe and its hash, looks/baselines/session layer as revisions | default | high | no | — | nothing on screen |
| 2 | `NE2_engine_ports_and_lane` | the engine ports, engine identity, render and analysis keys, the lane, the fake engine | default | high | yes | NE1 | nothing on screen |
| 3 | `NE3_apple_engine` | the Apple adapter crate: RAW stage, baseline, geometry, analysis rendition, Subject mask | default | high | yes | NE2 | develop one RAW from the terminal |
| 4 | `NE4_shadow_previews` | native previews made beside Capture One's on every arrival; files per photo | default | high | yes | NE3 | — (shown by NE5) |
| 5 | `NE5_source_tag` | the source tag on the Original / Adjusted pill; switching Native ↔ Capture One | fable | normal | no | NE4 | **compare Native and Capture One on every photo** |
| 6 | `NE6_following_and_pinning` | look stamped at placement, pin states, per-photo generations, undo | default | high | yes | NE4 | nothing new on screen |
| 7 | `NE7_adjustment_stack` | the full adjustment set in the adapter, masks stored and used | default | high | yes | NE3, NE6 | the terminal check with a look file |
| 8 | `NE8_adjust_actions` | adjust, Back to look, Copy to selected, look picker, Save as look; interactive renders | default | high | no | NE6, NE7 | — (shown by NE9) |
| 9 | `NE9_look_section` | the Look section in the editor's Tools panel | fable | normal | no | NE5, NE8 | **adjust a photo natively in the editor** |
| 10 | `NE10_looks_and_match` | looks commands, where used, looks on template shots and rules, Match to reference | default | normal | no | NE8 | — (shown by NE11) |
| 11 | `NE11_looks_settings` | Settings › Looks; the look field of a template shot | fable | normal | no | NE9, NE10 | **make and tune looks; match one to an approved photo** |
| 12 | `NE12_native_source` | `development.source`, sessions and photos stamped, switching a session, native arrival without Capture One | default | high | yes | NE8 | — (switch shown by NE15) |
| 13 | `NE13_native_outputs` | outputs from the RAW, no masters, export and publish, 07B for native photos, storage kinds | default | high | yes | NE12 | — |
| 14 | `NE14_readiness_and_redevelop` | timings, the readiness report, Re-develop, Health | default | normal | no | NE13 | — |
| 15 | `NE15_source_screens` | the source switch and readiness card in Settings; per-session switch; Develop natively; Re-develop | fable | normal | no | NE11, NE14 | **shoot, export and publish a native session; Capture One closed** |
| 16 | `NE16_perspective_core` | four-point perspective: mechanisms, storage, engine warp, framing rules | default | high | no | NE13 | — (shown by NE17) |
| 17 | `NE17_perspective_compose` | the Perspective row in Composition, four handles, Aspect, K | fable | high | no | NE15, NE16 | **square up a top-down surface** |
| 18 | `NE18_chart_calibration` | Calibrate from chart: sampling, fit, ΔE, baseline revisions | default | high | yes | NE13, NE16 (+ §7.6) | — (shown by NE19) |
| 19 | `NE19_chart_card` | the Camera baseline card and the chart dialog | fable | normal | no | NE17, NE18 | **calibrate the camera from a chart shot** (M-ND2 on day 1) |
| 20 | `SC1_sets_and_plates` | studio sets, the wide plate, arming, the plate exposure's arrival | default | high | yes | NE13 | nothing on screen |
| 21 | `SC2_registration` | registration of the wide plate to each photo | default | high | no | SC1 | nothing on screen |
| 22 | `SC3_finders_and_methods` | roller kinds, finders, acceptance, Mark roller, the surround method (`plate` reserved) | default | high | no | SC2 | nothing on screen |
| 23 | `SC4_decisions_and_audit` | decisions vs pixels, the zone, the shift, the contact shadow, the audit | default | high | yes | SC3 | nothing on screen |
| 24 | `SC5_evening_and_set_extension` | shadow ratio, evening, the set outline, set extension | default | high | yes | SC4 | nothing on screen |
| 25 | `SC6_cleaning_rules_and_check` | which photos are cleaned, jobs, pinning, Check clean-up, the publish warning | default | high | yes | SC5 | cleaned previews arrive (no controls yet) |
| 26 | `SC7_studio_calibration` | Calibrate roller, contact shadow, reference white | default | normal | no | SC6 | — (shown by SC8) |
| 27 | `SC8_studio_set_page` | Settings › Studio set | fable | normal | no | NE19, SC7 | **set up the studio set, rollers, methods, evening** |
| 28 | `SC9_cleanup_in_editor_and_shooting` | clean-up in the Look section, Show clean-up, Mark roller, Take / Retake wide plate in the session's ⋯ menu, the Check clean-up mark | fable | normal | no | SC8 | **take the wide plate, shoot on rollers, see and correct the clean-up** |
| 29 | `SC10_plates_on_phone` | the wide plate in the phone's session menu (N14; was per-shot plates) | fable | normal | no | SC9 | **retake the wide plate from the phone** |
| 30 | `SC11_beyond_the_edge` | the allowance in `validate`, the fill, losing the allowance | default | high | no | SC6 | — (shown by SC12) |
| 31 | `SC12_beyond_the_edge_editors` | both editors draw and allow the outside region | fable | normal | no | SC10, SC11 | **frame past the photo's edge on allowed shots** |
| 32 | `NE20_retirement` | capture roots as a list, the app-owned root, Capture One out of the default path | default | high | yes | SC12 | **two weeks without Capture One** (M-ND7) |

## 9. Sequencing
The run order of `phases_native.txt` is the table's. It follows 10K §Migration: step 1 = NE1–NE5 (engine and shadow
previews; publish untouched), step 2 = NE6–NE11 (adjustments, looks, templates, Match to reference), step 3 = NE12–NE15
(native as a source), step 4 = NE16–NE17 (perspective); Calibrate from chart (book step 2) is NE18–NE19, placed after
the perspective because its card re-uses the four-point handles NE17 builds (MC-ND16 §A.1 "the four-point control");
10L = SC1–SC12 after the native source and outputs it applies to (10L "clean-up exists only for natively developed
photos"); step 5, the retirement, is NE20, last.

**Before the white studio's first day (about 2026-12-26):** everything through SC12 can be approved without the
studio. NE20 is not needed for day 1 and should wait until the owner has flipped the switch and used it.
**Parallel option** (flow §10 "Parallel tracks", at most two worktrees): once NE13 is approved, NE14–NE19 and SC1–SC7
touch different modules and may run side by side; SC8 needs NE19 (it re-uses the Settings › Looks shell entries), so the
two lines join there. The `depends_on` cells already say this; the orchestrator decides.

**What only day 1 can measure (owner try-outs, never blockers):** the chart shot and M-ND2 (NE19); the look the owner
approves and M-ND3 (NE11, NE15's readiness mark); the wide plate and its registration on the white set, whether
`unregistrable` is the common outcome (SC2, SC5, SC9; the inventory's note on a featureless white set); roller calibration and the acceptance
sets M-SR1, M-SR2, M-SR4, M-SR6 (SC8, SC9); `studio.surround.max_texture` and the registration thresholds (SC8);
clean-up time on the work Mac, M-SR7, and M-ND4/M-ND6 there (NE14's report). Native as the default waits for M-ND2 and
M-ND3 (10K §Migration "Exit"); the app reports, the owner switches (PC-9).

**A run that stops** leaves the owner's workflow as it was: before NE12 nothing but an extra tag and background
renders; from NE12 to NE15 native exists only for sessions made native on purpose.

## 10. Ledger coverage (chapter 14 → phases)
| Ledger | Served by | Kind |
|---|---|---|
| M-ND1 | NE14 (count and failures), NE15 try-out | operational (two weeks); the report's arithmetic is a row |
| M-ND2 | NE18 (ΔE arithmetic rows), NE19 try-out | measured on day 1 |
| M-ND3 | NE15 (the owner's mark) | owner's judgement, day 1 onwards |
| M-ND4 | NE14 (timings recorded and summed), try-out on the work Mac | measured on the work Mac |
| M-ND5 | NE3·C6 (class C), NE6, NE13 | rows |
| M-ND6 | NE2 (admission), NE14 try-out | rows for admission; the burst is measured |
| M-ND7 | NE13·C7 (behaviour test), NE20; two weeks operational | rows + operational |
| M-ND8 | NE1 | rows |
| M-ND9 | NE6, NE13 | rows |
| M-ND10 | NE4, NE13 | rows |
| M-ND11 | NE2, NE3, NE14 | rows |
| M-ND12 | NE7 | rows |
| M-ND13 | NE16, NE12 (source rows), NE14 (decoder row) | rows |
| M-ND14 | NE12, NE13, NE20 | rows |
| M-ND15 | NE2 | rows |
| M-ND16 | NE18, NE1 (no baseline) | rows |
| M-ND17 | NE10, NE7 (apply) | rows |
| M-SR1, M-SR2 | SC3, SC4 (synthetic guards); SC9 try-out | measured on day 1 |
| M-SR3 | SC4 | rows + owner's review |
| M-SR4 | SC4 (shift rows); SC9 try-out | rows + owner's judgement |
| M-SR5 | SC6 | rows |
| M-SR6 | SC5 (synthetic), SC9 try-out | rows + owner's judgement |
| M-SR7 | SC6 (time recorded), try-out on the work Mac | measured |
| M-SR8 | SC1 | rows |
| M-SR9 | SC2 | rows |
| M-SR10 | SC3 | rows |
| M-SR11 | SC4, SC5 | rows |
| M-SR12 | SC6 | rows |
| M-SR13 | SC6 | rows |
| M-SR14 | SC11, SC12 | rows |
Structurally held (no row until its trigger): a second removable role (`set_mark`: never shifts, accepted only outside
the Subject mask, MC-SR9 §7) — trigger: the build that adds set marks; a second registration feature source (MC-SR8
§6) — same trigger; a second finder or method family (`ai:<model>`, `ai_inpaint:<model>`) — trigger: the first AI
adapter; the per-shot clean plate (N14, 10L SR17: `plates.kind = shot`, the `plate` method, the shadow ratio's plate
branch, the plate difference, the `camera_moved` reason, a plate state per shot) — trigger: a textured floor that the
surround method cannot fill (SC3·C6(b), SC4·C2(c)); a baseline with a 3D LUT (MC-ND8 §4 "optional LUT digest") — trigger: the build that adds it; orientation 6/8
RAWs (IP6 unprobed) — trigger: the first portrait RAW probed (NE3's try-out asks for one).

## 11. Tool protocols
No architecture contract system and no architecture graph in this repository (`architecture/`, `.archgraph/` absent):
the charter's standing rules and flow §4 are the baseline; nothing is recorded at session end beyond the handoff, the
Review log and the guide.

## 12. Log
- **v1 (2026-12-19, planner).** Created from 10K, 10L, 10M (RATIFIED, N10, N13) and the planning prompt. Planning
  findings beyond the book: the lane and the engine live beside the App in `Lanes` so a settings save keeps the warm
  engine; a `photo_develop` row for every photo (PC-1) so "pinned" is known for Capture One photos too (MC-ND14 §2,
  §5); shadow recipes never dirty (PC-2); clean-up pixels as neutral Rust between two engine calls (PC-5), which makes
  M-SR9…M-SR11 testable without Apple's frameworks; looks split into a name row and revision rows; the dev Mac has no
  Metal compiler (PC-7); the chart's reference table is still owed in the evidence (§7.6); Calibrate from chart is
  sequenced after the perspective for the shared four-point handles; the stored source value keeps the book's literal
  `capture_one` (MC-ND14), a label, not a provider concept (H7).
- **v1.1 (2026-12-20, owner decision N14, R53).** No clean plate per template shot in the first build; one wide plate per
  set, re-taken from the session's ⋯ menu (Mac), the item drawer (phone) and Settings › Studio set; rollers removed from
  the surrounding floor on every shot. Card OD-1 closed (§6). Registry: `plates_state`, `qk.plates`, `PlateState`,
  `plate_state` and `PlateMethod` removed; `plate_arm(session_id)` loses `shot_key` and `kind`; `plate_arms.shot_key`
  dropped; `plates.kind = shot` and `CheckReason::CameraMoved` kept as reserved values; the methods default is
  `["surround"]`. Plans SC1–SC11 re-scoped (SC12 unchanged); SC10 keeps its id and becomes the wide plate on the phone.
  Criteria 226 → 226 (every phase still ≤ 8); criterion rows 460 → 463 (SC2 −1; SC4, SC7, SC8, SC11 +1 each).

- **2026-12-20 orchestrator (owner N16, R55):** SC3, SC4 and SC6 must carry 10M MC-SR9 §8 (untrusted Subject mask:
  removal still runs on found rollers; no location gate, shift, contact shadow or Subject/Background; reason
  `mask_untrusted`, Check clean-up). The untrusted test itself is SC3's to define (evidence: backlog NE3 close-up check).
  NE7's Subject/Background application honours the same flag once SC3 defines it.
