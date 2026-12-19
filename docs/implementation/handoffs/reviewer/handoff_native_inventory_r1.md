---
plan: native
role: inventory
round: 1
state: OWNER_DECISIONS_PENDING
owner_cards: 1
date: 2026-12-19
actor: pipeline-inventory (Claude Opus 5.5)
---
# Mechanism inventory of 10K Native development and 10L Studio clean-up — handoff, round 1

**Summary.** Gate passed: `docs/process/flow.md` read; 10K, 10L and the map read **RATIFIED 2026-12-19 (N10)**. Read the
map, 01, 14, 10K, 10L, 05, 05A (conventions, MC-2, MC-6, MC-30), 07B, 10, 10A (MC-16/17), 10D, 10F, 10G (§4, §6, §7, §11),
the evidence and the assessment (§8–§10), and the code the contracts touch (`ports/editing.rs`, `domain/photo.rs`,
`domain/template.rs`, `domain/composition.rs`, `mechanisms/composition.rs`, `mechanisms/publish.rs`,
`mechanisms/staleness.rs`, `raw_state` in `migrations/002_domain.sql` and `sqlite/store.rs::adjusted_event`,
`services/previews.rs::on_variant_adjusted`, the output cache in `ports/images.rs` + `infra/media_store.rs`,
`integrations/render_output.rs`, `infra/imaging/render.rs`). Ran 11 read-only probes with Apple's RAW engine
(JXA/CIRAWFilter, Vision). Wrote a new lettered chapter **`book/10M_native_contracts.md`** (MC-ND8…MC-ND17,
MC-SR7…MC-SR13; **10M wins over 10K/10L on mechanisms**, chapters stay the authority for meaning), ledger rows
M-ND8…M-ND17 and M-SR8…M-SR14, a pointer in 05A MC-2, the map row, N11 in 16 and in both chapters. Fifteen
contradictions/gaps resolved by contract (R-N1…R-N15) for ratification; one owner card (D1). No material semantic
change: 10K and 10L stay RATIFIED. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card D1 — Mark sensor dust once, or once per zoom setting?**
*Question.* Should sensor dust spots be marked once per camera for all zoom settings, or once for each zoom setting you shoot at?
*Story.* A speck of dust sits on the sensor. You mark it on a 28 mm photo and the app removes it from every photo, condition photos too. On a 70 mm shot the lens correction moves that speck by up to about 20 pixels, so the app smooths a bit of clean wall beside it and the speck stays visible on the listing.
*Branches.* (a) Once for all zooms: one quick marking; at other zooms a speck may stay, with a small smudge beside it. (b) Once per zoom you use (say 28, 50, 70 mm): a minute more when you check the sensor; specks are removed where they are; other zooms use the nearest marking.
*Recommendation.* (b): a speck that stays shows on every listing until someone notices, and the extra minute is rare.
*On silence.* The gate holds for dust removal only; everything else can be planned.
*Trace.* 10K ND14 (K6); 10M MC-ND16 §B; evidence IP9–IP10.

## Inventory (ranked by silent-failure risk)

| # | Mechanism | Risk | Contract status |
|---|---|---|---|
| 1 | Following vs pinned photos; who a look/baseline/session/engine change reaches; when a photo becomes "published" | **Silent, high**: a published photo re-renders with a new look and the app no longer shows what is live, or a person's change never dirties (MC-ND1 §2 only bumped `adjusted_gen` for non-photo-layer causes, so an explicit Re-develop of a published photo would never reach the shop) | **Defined** MC-ND9 (R-N1, R-N2, R-N4) |
| 2 | Unreviewed photos and clean-up | **Silent, high, customer-facing**: 10L allows clean-up in outputs only for `Main`, but unreviewed photos are published as main photos (changelog 44) → rollers published while the preview showed them removed | **Defined** MC-SR11 §1 (R-N7) |
| 3 | Generations per RAW vs recipes per photo row | **Silent, high**: `raw_state` and previews are per RAW (`adjusted-<gen>.jpg`, `store.rs::adjusted_event` dirties every session holding the RAW); native recipes are per photo → a copy in another session shows the wrong look, a sibling session goes dirty for nothing | **Defined** MC-ND9 §4–§5, MC-ND10 (R-N3) |
| 4 | A plate RAW lands in the capture folder | **Silent, high**: 05A M9 makes every accepted RAW a photo row (startup scan included) → plates reappear as item photos; a plate exposure also counts as a shot and shifts template placement / the current shot | **Defined** MC-SR7 (R-N8; 05A pointer) |
| 5 | Engine identity and decoder pinning | **Silent, high** (IP4: decoder 7 vs 8 differ by up to 155 levels on 58 % of pixels): a macOS default change re-renders every photo differently | **Defined** MC-ND11 (R-N5) |
| 6 | Clean-up vs exposure/WB in the develop stage | **Silent, high**: MC-ND2 puts exposure/WB before clean-up while MC-SR4 says a look change never re-runs clean-up → stale patches of the wrong brightness | **Defined** MC-SR10 §1–§2 (R-N6) |
| 7 | Resolved recipe canonical form and hash | Silent, high: float formatting, explicit default vs absent, look names in the hash | **Defined** MC-ND8 |
| 8 | Analysis rendition size and masks | Silent, medium-high (IP7: masks differ by input size) → preview and output disagree at edges | **Defined** MC-ND12 (R-N15) |
| 9 | Render geometry (banded vs whole) | Silent, medium (IP8: up to 2 levels) → "same recipe, same pixels" fails depending on the code path | **Defined** MC-ND11 §3 |
| 10 | Output/preview cache key and file names per photo row | Silent, medium-high: stale outputs or another row's preview | **Defined** MC-ND10 |
| 11 | Source frame, perspective frame, mapping, fingerprint, `needs_review` table, Capture One → native switch | Silent, medium-high: shifted or stretched framings; mass `needs_review` on a source switch | **Defined** MC-ND13 (R-N10, R-N12) |
| 12 | The zone, the audit, the per-column shift, the contact shadow | Silent, medium-high (M-SR3) | **Defined** MC-SR10 §3–§7 |
| 13 | Framing beyond the edge, `validate` allowance, losing it | Silent, medium: invented background on a condition photo, silent clamping | **Defined** MC-SR13 (R-N11) |
| 14 | Effective evening switch with override and pinning; set binding | Silent, medium | **Defined** MC-SR11 §4–§6 |
| 15 | Finder merge, location gate, acceptance threshold (M-SR2 false rollers) | Silent, medium | **Defined** MC-SR9 |
| 16 | Registration metric; featureless white set | Silent, medium: plates never usable and endless "camera moved" on a white set | **Defined** MC-SR8 (R-N14) |
| 17 | Match to reference fit input and space | Silent, medium: matched transform fitted on neutral but applied after the look stack → applied twice | **Defined** MC-ND17 (R-N9) |
| 18 | Camera key normalisation; no baseline for a camera | Silent, medium: the ZV-E10 failure kind | **Defined** MC-ND8 §7–§8, MC-ND16 |
| 19 | Dust spots vs focal length | Silent, medium (IP9, IP10) | **Partly defined** MC-ND16 §B; choice → **card D1** |
| 20 | Look stamped per photo; reclassification; Unassigned source; move/copy | Silent, medium-low | **Defined** MC-ND9 §1, MC-ND14 (R-N13) |
| 21 | Engine lane: total priority order, latest-wins key, durable never dropped, memory admission | Medium (visible lag); IP11 shows encode copies near 4 GB | **Defined** MC-ND15 |
| 22 | Chart calibration: patch order, sampling, reference table, fit, evaluation | Silent, medium | **Defined** MC-ND16 §A; reference table owed in evidence before planning (rule 17) |
| 23 | Check clean-up status order and reasons; publish warning in the frozen text | Medium-low | **Defined** MC-SR12 |
| 24 | Derived files kept while a published photo needs them | Silent, low-medium (recompute drifts after an OS update) | **Defined** MC-ND12 §5, MC-SR7 §6 |
| 25 | Development source and no editing-provider calls (M-ND7) | Medium (crashy if wrong) | **Defined** MC-ND14 |
| 26 | Code name collision "cleanup" (10F `mechanisms/cleanup.rs`) | Naming | **Defined** 10M §1 (`studio_cleanup`) |
| 27 | Retirement: capture roots as a list | Low now (step 5) | **Defined in outline** MC-ND14 §6; planner details at step 5 |

## Probes

All on the dev Mac (M4 Pro, macOS 26.5.2), read-only on A7R V RAWs from the work-Mac reference packages (outside the
repo; **the session capture root does not exist on the dev Mac**, so the packages already used by the evidence were
used instead). Outputs went to this session's scratch folder and were deleted. Scripts:
`tools/spikes/native_develop/inventory/` (README lists the exact commands).

| ID | Result | Evidence |
|---|---|---|
| IP1 | Same recipe twice in one process: byte-identical (full-res RGBA16 TIFF, 2560 PNG, 2560 JPEG) | evidence §Inventory probes |
| IP2 | Two processes: byte-identical | same |
| IP3 | Software vs default renderer with a CI chain: identical bytes | same |
| IP4 | Decoder 7 vs 8: max 155 levels, 58 % of pixels > 1 | same |
| IP5 | Lens correction keeps 9504 × 6336 (= native, = LC off); preview 2560 × 1707; preview = full frame scaled (shift 0, mean 1.15 levels) | same |
| IP6 | 60/60 RAWs orientation 1; portrait **UNPROBED** (`osascript -l JavaScript info.js <portrait.ARW>`) | same |
| IP7 | Vision mask repeatable (4 runs, 2 processes), revision 1, 46 ms warm at 2560; size-dependent (0.21 % px > 8 levels) | same |
| IP8 | Band render vs whole: max 2 levels, 1e-7 of pixels | same |
| IP9 | `linearSpaceFilter` runs after lens correction | same |
| IP10 | LC moves edge content ~60–80 px; ~10–20 px apart between 26 and 70 mm (rough) | same |
| IP11 | Two full-res RGBA16 TIFF writes: peak footprint 3.95 GB | same |
| — | M1 Pro vs M4 Pro byte equality: **UNPROBED** (command in evidence); OS-update drift of decoder 8: **UNPROBED** (re-run IP1 after the next update); registration on the white set: **UNPROBED** (needs day-1 plates) | same |

## What I added to the book

- **`book/10M_native_contracts.md`** (new lettered chapter): §0 resolutions R-N1…R-N15; §1 names; MC-ND8 (recipe
  layers, canonical form, hash, camera key), MC-ND9 (following/pinning, per-photo generations, retouch, 07B for native),
  MC-ND10 (render keys, file names, output render), MC-ND11 (engine identity, determinism rules), MC-ND12 (analysis
  rendition, masks), MC-ND13 (frames, perspective, fingerprint table), MC-ND14 (source), MC-ND15 (lane), MC-ND16 (chart
  calibration; dust → D1), MC-ND17 (Match to reference), MC-SR7 (plates and their arrival), MC-SR8 (registration),
  MC-SR9 (finders, methods), MC-SR10 (decisions vs pixels, zone, audit, shift, shadow), MC-SR11 (which photos, evening,
  set, pinning), MC-SR12 (Check clean-up), MC-SR13 (beyond the edge).
- **14:** two new sections, M-ND8…M-ND17 (10 rows) and M-SR8…M-SR14 (7 rows).
- **05A MC-2:** a pointer after M9 (a plate source creates no row).
- **intention.md:** 10M map row; 10K/10L rows say the inventory is done; 10M added to the "read the contract chapter" list.
- **10K, 10L:** status lines and N11 changelog entries. **15:** D1 under open owner cards. **16:** N11.
- **evidence/native_develop_r0_r1.md:** §Inventory probes (IP1…IP11, UNPROBED commands).

## Resolved contradictions (for the owner's ratification, plain language)

1. **R-N1** A photo you adjusted by hand stops following later edits of its look (as a hand-placed photo ignores
   template edits); camera and session trims still reach it until it is published. "Back to look" makes it follow again.
2. **R-N2** A photo counts as published from the moment you confirm a publish that includes it; a local export does
   not freeze it. A cancelled publish leaves it frozen; Re-develop brings it up to the current look, camera and
   session settings.
3. **R-N3** Adjustments are kept per photo, so a copy of the same RAW in another session is never marked "needs
   publishing" by a change to the first copy.
4. **R-N4** Any change you make to a published photo, including "Re-develop", marks it for republishing and replaces
   it on the shop.
5. **R-N5** After a macOS update nothing re-renders by itself; Health tells you photos may differ slightly when re-made.
6. **R-N6** Clean-up decisions (where the rollers are, which method) are kept; the cleaned pixels are made again at
   each render so they always match the photo's current exposure. Cost: the plate is developed alongside the photo at
   render time (measured develop 0.9 s on the work Mac; within the 3 s output budget, to be confirmed in the build).
7. **R-N7** Unreviewed photos, which you publish as main photos, get the clean-up too.
8. **R-N8** A clean-plate shot never becomes an item photo and never takes a template place.
9. **R-N9** Match to reference is fitted on top of the look's other settings, so it is never applied twice.
10. **R-N10** The four-point perspective keeps the surface's pixel density, framing stays inside the corrected picture,
    the default framing is centred on the surface; the perspective is not copied by Copy/Paste framing; framing beyond
    the edge is not offered with a perspective.
11. **R-N11** A framing that reaches past the edge and loses that right (e.g. the photo becomes a condition photo) asks
    to be re-framed instead of being cut silently.
12. **R-N12** Switching a session from Capture One to native keeps framings when Capture One's straighten/keystone were
    untouched; otherwise hand framings ask for a check.
13. **R-N13** A photo keeps the look it got when it was placed, also when reclassified; photos arriving with no session
    use the current development setting.
14. **R-N14** On a plain white set with nothing to align on, the app skips the plate fill for that photo and does not
    claim the camera moved.
15. **R-N15** Masks are computed once per photo on a 2560 px neutral rendering without the camera calibration.

## Notes for the planner and orchestrator

- **White-set registration risk (not a contract gap):** an all-white floor and wall may give too few features for plate
  registration (MC-SR8 → `unregistrable`), so the surround method may do most of the work on day 1. Worth checking with
  the first plates; small non-white marks at the set's edges are a physical option (SR2).
- **Rule 17 owed:** the ColorChecker reference table (MC-ND16 §A.3) must be grounded in the evidence before its phase.
- **Phases touching** MC-ND9/ND10/ND11, MC-SR7, MC-SR10/SR11 are silent-failure phases: projection recommended.
- The agent guide (`docs/guide/`) is not changed (no code changed); the orchestrator folds 10M into its book-pending
  list.
- Clean-up costs, M-SR7 and M-ND4: the plate develop at output time (R-N6) roughly doubles the develop part of an output
  render; measure in the build.

## Write perimeter

- New: `docs/intention/book/10M_native_contracts.md`; `tools/spikes/native_develop/inventory/` (README.md, info.js,
  det.js, det2.js, mask.js, band.js, hook.js, lc.js, disp2.py); this handoff.
- Modified: `docs/intention/intention.md`; `docs/intention/book/05A_mechanism_contracts.md`;
  `docs/intention/book/10K_native_development.md`; `docs/intention/book/10L_studio_cleanup.md`;
  `docs/intention/book/14_measurement_ledger.md`; `docs/intention/book/15_decisions.md`;
  `docs/intention/book/16_changelog.md`; `docs/intention/evidence/native_develop_r0_r1.md`.
- No code, no database, no archgraph, no commit. RAWs only read; scratch outputs deleted.
