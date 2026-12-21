# 10K — Native development (Session Manager develops the photos; Capture One leaves the standard workflow)

**Status: RATIFIED 2026-12-19 (owner, "approved"; changelog N10); mechanism inventory done 2026-12-19 (N11):** the
contracts MC-ND8…MC-ND17 are in `10M_native_contracts.md`, which wins over this chapter on any mechanism (resolutions
R-N1…R-N15 ratified by the owner, N13); planning next; card D1 closed by the owner (N12: no dust removal). Shaped 2026-12-19
(changelog N1–N9): cards K1–K7 answered (N2), the work Mac timing met M-ND4 (N7), the shaper's design accepted
as a start (N9; later changes come as corrections after use). The amendments listed below were applied to their
chapters on ratification (N10).

**Sources:**
- the owner's brief "Native Image Processing and Intelligent Retouching" (2026-12-19);
- the assessment `improved-session-manager/native_image_engine_assessment.md`, which answers the brief point by
  point, with the owner's four rounds of answers in its §0A;
- the evidence `evidence/native_develop_r0_r1.md`: real A7R V files from the work Mac decoded natively, timings,
  colour fit, the real `BEYO 2026` Style, the four-point keystone sample.

**Companion chapter:** **10L Studio clean-up** (`10L_studio_cleanup.md`). It covers rollers, clean plates, shadows, background
evening and set extension. It is shaped and built before the white studio opens; the studio's first day tunes and measures it (owner, N3). This chapter
builds the engine 10L will use.

**Amends (applied on ratification, N10):**
- 01 H3, rewritten (§Constraints);
- 10, 10A and 10C: retired in steps (§Migration);
- 10D: the source frame redefined, and a perspective tool added (MC-ND3);
- 07B: "retouch" redefined (MC-ND1);
- 10F: a storage kind added; masters retired;
- 10G: shot presets gain a look (§Domain model (template shot look));
- 13: native development moves from "deferred" to scope.

## Why

Capture One does three things for the business today:
1. It develops every RAW with the `BEYO 2026` Style: Sony profile, tone, colour, sharpening, AI denoise, dust
   spots, and AI Subject / Background / Match Look layers.
2. It hosts the four-point keystone for top-down surface shots.
3. It renders the previews and the full-size masters that Session Manager frames and publishes.

Every other step is already Session Manager's own (R37, 10D).

Keeping Capture One costs:
- a second application to provision and keep alive (launch, document, recipes, hooks, Automation permission);
- AppleScript round trips with timeouts;
- 15 s preview debounces;
- "Waiting for Capture One…" states;
- 180 MB master TIFFs per photo;
- 270 GB of Capture One backups on the work Mac;
- a colour baseline that silently carried the previous camera's profile (ZV-E10) into the A7R V's photos.

The owner wants a specialised, local, fast development step inside Session Manager. Not a general photo editor.

## Owner decisions recorded (2026-12-19)

| # | Decision | Amends |
|---|---|---|
| ND1 | **Session Manager becomes independent of Capture One for development.** Specialised for the house workflow, not a general editor. Local-first; no cloud service for standard development. | 01 H3; 10, 10A, 10C |
| ND2 | **The colour baseline is the A7R V's own** (owner, round 4). The ZV-E10 profile the Style carried is a mistake and is never reproduced. The target is a ColorChecker-measured A7R V baseline with the owner's look on top, re-tuned in the white studio, not "whatever Capture One outputs today". | — |
| ND3 | **Professional adjustment controls are required**, global and per Subject / Background mask (owner, round 3). In the white studio the effort moves to furniture colour, not the background. | — |
| ND4 | **Main shots at ISO 100**, with more studio light if needed (owner, round 4). AI denoise is not a requirement. | — |
| ND5 | **A four-point perspective tool is required** for top-down surface shots (owner, round 2). It works from the four points, not from Capture One's undocumented parameters (shaper's proposal, round 3). | 10D |
| ND6 | **Facts the design relies on:** A7R V (ILCE-7RM5, firmware 4.00); FE 20-70 mm F4 G only; RAW lossless compressed, size L (9504 × 6336, ~77 MB); tripod main shots framed by the templates; work Mac M1 Pro 16 GB (macOS 26.6), dev Mac M4 Pro 24 GB. | — |
| ND7 | **Pixel Shift and exposure brackets stay out**, "for a long time". | 13 unchanged |
| ND8 | **New studio from about 2026-12-26: all-white floor and wall.** The look is re-made there. | — |
| ND9 | **K1 Yes:** Session Manager decodes and develops RAWs itself; H3 is rewritten as proposed (§Constraints) | 01 H3 |
| ND10 | **K2 Compose:** the four-point perspective lives in Compose with the framing (NS8 confirmed) | 10D |
| ND11 | **K3 New sessions only:** switching the development source affects new sessions; open sessions keep their source until switched one by one; published photos never change without the person's action | — |
| ND12 | **K4 The owner's flip:** native becomes the default only when the owner switches it; the app reports when M-ND1…M-ND4 pass. **Switched by the owner (N18, 2026-12-21):** native is the default from the first build and Capture One leaves the default path with it (§Migration step 5 runs with the rest); the owner tests on their own sessions, no production overlap | — |
| ND13 | **K5 The hand wins:** a look change reaches untouched unpublished photos; photos adjusted by hand keep their values ("Back to look" offered); published photos never follow | — |
| ND14 | ~~**K6 Yes:** sensor dust spots (per camera) are removed on every photo, condition photos included~~ **Withdrawn by the owner (N12):** no dust removal; keeping the sensor clean is the photographer's job. | 10L condition rule (dust excepted) |
| ND15 | **K7 Per shot:** looks are chosen per template shot, with Settings' default for shots without one; property rules may switch them | 10G |

## Shaper's resolutions (ratified with the chapter, N10)

| # | Resolution | Why |
|---|---|---|
| NS1 | **A new engine port family, not a second editing provider.** The `EditingProvider` port (`crates/core/src/ports/editing.rs`) is shaped around Capture One: documents, capture folders, hooks, an asynchronous render queue, a settings-sidecar fingerprint, colour tags. The native engine is in-process and owns its recipes. Core gets neutral ports: develop, analyse (masks), and later retouch (10L). An Apple adapter crate holds every Core Image, Vision and Metal call. | H7: no Core Image or Vision name in core. Keeps 10L and any later engine on the same seam. |
| NS2 | **Recipes are app-owned declarative data:** a camera baseline + a look + a session layer + a photo layer, resolved to one canonical recipe whose hash drives generations and caches. | Reproducible, undoable, copyable, and nothing lives in a foreign file format |
| NS3 | **The camera baseline is chosen by the RAW's camera model and never lives inside a look.** | Exactly the failure ND2 found: a camera profile hidden inside a Style survived a camera change |
| NS4 | **A fixed pipeline order, not a general operation graph.** Masks are computed on a fixed neutral rendering, so tonal edits never re-run a model. Each stage caches by the hash of its inputs. | Dependency-aware invalidation without building a graph engine |
| NS5 | **The full-size master TIFF is retired.** Outputs are rendered from the RAW in memory. | Measured: a 61 MP develop takes 0.61–0.67 s on the M4 Pro. Removes 180 MB per photo and the master wait. |
| NS6 | **The existing generation counters stay and change feeder.** `raw_state.adjusted_gen` / `rendered_gen` / `retouch_gen`, the output cache key and 07B's republish-on-change are kept; they are fed by recipe changes instead of Capture One hooks. | Reuse; publish and 07B semantics unchanged |
| NS7 | **Pixels never cross the Tauri bridge as bytes.** Thumbnails and previews stay files on the asset protocol. Interactive updates come from a custom URI scheme served from memory. A native Metal view only if that misses the latency target. | Measured 2560 px preview ~50 ms (M4 Pro) |
| NS8 | **The four-point perspective belongs to the composition** (Compose's Tools panel), not to the look. It is per photo, undone with the framing, and drawn where framing happens. **Card K2 asks the owner.** | It changes the frame the framing is measured in |

## What the photographer gets

1. **Shoot as today.** Within about 2 s of arrival the photo shows developed natively with its look: the A7R V
   baseline, the look of its template shot, and Subject / Background adjustments. It is already framed by the
   template. No "Waiting for Capture One".
2. **Adjustment sections in the existing editor** (owner, N3: the framing editor was built for this). The editor's left
   Tools panel (`ToolsPanel.tsx`, collapsible sections; Composition is the first) gains the adjustment sections. No new
   screen. The layout comes from the owner's design:
   - global controls, plus the same controls for **Subject** and **Background** (automatic masks);
   - before/after;
   - **Copy to selected**, and **Back to look** (drops this photo's own changes).
   - Every change is one undo step; a slider drag is one step.
3. **Four-point perspective in Compose:**
   - place four points on a surface's corners or edges, and the surface becomes a true rectangle;
   - proportions come from the lens's focal length;
   - an aspect fine-tune corrects the rest;
   - straighten, crop and Split work on the result as today.
4. **Looks:**
   - kept in Settings;
   - referenced by template shots (a main shot's look, a detail look, a condition look);
   - a property rule can switch a shot's look, exactly as rules switch framing today.
   - **Match to reference** makes a look from a photo the owner approves (the method R1 measured).
5. **Camera baseline:** set once per camera model from a ColorChecker shot (**Calibrate from chart**). No dust removal (N12).
6. **Publish and export** render each output once from the RAW (develop → look → perspective → framing → encode
   once). Nothing waits on another application.
7. **During the transition:** a third view, Original · Capture One · Native, on every photo, and a setting that
   chooses the development source (MC-ND4). Capture One keeps working until it is retired.

## Constraints (applied to chapter 01 on ratification, N10)

- **H3, rewritten:** *"Pixel processing is Session Manager's own, through the native image engine of 10K (and
  10L's studio clean-up), behind ports: RAW decoding, development, masks, perspective, composition and a single
  encode per output. Content-changing edits exist only as 10L defines them. Copying an embedded JPEG out of a
  RAW stays allowed. The editing provider (Capture One) is an optional external editor until 10K's retirement
  step."*
- **H2 unchanged:** RAWs are never modified. The engine only reads them.
- **H5 unchanged:** no UI automation.
- **H7 applies:** core holds recipes in photographic terms (exposure, white balance, mask, curve), never filter
  names. Apple-specific code lives in one adapter crate.
- **H8 unchanged:** Tauri commands stay thin. The engine lane is application infrastructure, not UI.

## The adjustment set

Mapped from the real `BEYO 2026` Style; a native build for each is in the assessment §5A.

| Rank | Controls | Native basis |
|---|---|---|
| **Must ship** | Exposure; white balance (Kelvin, tint); contrast, brightness; highlight and shadow recovery; black and white levels; curves (RGB, R, G, B, luma; up to 5 points); three-way colour balance; colour editor (hue ranges: hue / hue shift / saturation / lightness; owner N15); saturation; sharpening (amount, radius, threshold); noise reduction (luma, colour, detail) and moiré; lens corrections (always on); camera baseline (matrix + calibration + tone curve); Subject / Background masks with their own stack of the controls above | `CIRAWFilter` parameters and its linear-light hook; Core Image filters; three small Metal kernels (colour balance, hue-range editor, curve LUT); Apple Vision subject mask |
| **Must ship** | Match to reference (a look fitted from an approved photo) | Fitted colour transform (R1 method) |
| **Must ship** | Four-point perspective (Compose) | Homography with focal length from EXIF |
| Only if cheap | Vibrance; hand-drawn mask (brush) on a layer | `CIVibrance`; mask raster |
| Deferred | Clarity, dehaze, film grain, black and white, skin/portrait tools, AI denoise, healing/object removal (10L), HDR/brackets, Pixel Shift | — |

## Domain model

Ownership: **U** = the person, **S** = the system, **C** = calibration (a person's action that the system
computes).

| Entity / field | Meaning | Written by | Never overwritten by |
|---|---|---|---|
| `camera_baselines(camera_key, rev, calibration, tone_curve)` | One per camera model (`camera_key` = EXIF make + model, normalised). `calibration` = a 3×3 matrix and an optional 3D LUT, from a chart shot. | C (Calibrate from chart) | a look, a session or a photo layer |
| `looks(id, name, rev, global, subject, background, matched)` | Look adjustments only. `matched` = an optional fitted transform. **No camera data** (NS3). | U | the system (no auto-tuning) |
| Template shot `Presets.look: Option<LookId>`; `ShotChange.look`, `AddedShot.look` | `None` = follow the type's shot (10G pattern); the free / condition shot uses Settings' condition look | U | arrival |
| `session_develop(session_id, rev, overrides)` | Session-wide trims (for example the day's light) | U | — |
| `photo_develop(photo_id, rev, overrides, by_hand, resolved_hash, engine_version, source)` | The photo's own changes; `by_hand` = the person changed this photo; `source` = `native` \| `capture_one` (MC-ND4) | U (overrides, source); S (hash, version) | a look change when `by_hand` (card K5) |
| Composition gains `perspective: Option<{points[4], aspect}>` | The four points as fractions of the lens-corrected frame, before turns | U (Compose) | a look change |
| Derived files `derived/<pk2>/<pk>/<stage>-<hash12>.<ext>` | Masks, analysis rendition; content-addressed | S | — |

Facts versus derived:
- The RAW, the person's values and the calibration are facts.
- Resolved recipes, masks, previews and outputs are derived. They are rebuilt from facts and never edited by
  hand.

## Mechanism contracts (ratified; the mechanism inventory deepens them)

### MC-ND1 — Resolved recipe and generations

1. **The resolved recipe** = `baseline(camera_key)@rev ⊕ look@rev ⊕ session layer ⊕ photo layer`. The later layer
   wins per control. It carries `engine_version` and each model's id and hash. `resolved_hash` = SHA-256 of its
   canonical form.
2. **When the resolved hash changes:**
   - **if anything other than this photo's own layer caused it:** `adjusted_gen += 1`;
   - **if this photo's own layer caused it (a person's action on this photo):** also `retouch_gen += 1` and the
     07B dirty and replace rules. This is 07B's "retouch", redefined.
   - A look, baseline or session change reaches only photos **not yet published**. Published photos keep their
     resolved recipe until the person asks to re-develop them (card K5).
3. **Pinning:** an engine or model upgrade never changes a stored recipe's output silently. Re-developing with a
   new engine is an explicit action per session or batch.
4. **Reproducibility:** the same resolved recipe and engine version render the same pixels within 1 LSB.

### MC-ND2 — Pipeline order and caches

**Order:**
1. RAW → develop in linear light: baseline, white balance, exposure, lens correction, noise reduction.
2. **Analysis** (Subject / Background masks) in the source frame, computed on a **fixed neutral rendering**: its
   inputs are the RAW hash, the lens correction and the model version, never tonal values. (10L adds its analysis
   and the studio clean-up here; 10L MC-SR4.)
3. Perspective (MC-ND3), applied to the image and to the masks.
4. Tonal stack: global, then Subject and Background through their masks, then the matched look.
5. Composition: turns, flip, straighten, crop, Split.
6. Resize and encode once (MC-28's renderer rules).

**Caches:** every cached stage is keyed by the hash of exactly its inputs. A tonal change never re-runs a mask; a
perspective change only re-warps the masks.

### MC-ND3 — Frame and geometry

- **Lens correction is part of the baseline and always on.** The **source frame** is the lens-corrected developed
  image (it replaces 10D MC-27's "Capture One's export").
- **The perspective** maps that frame through the four-point homography into a **perspective frame**. Its size
  follows the corrected surface's proportions, from the focal length and then the aspect fine-tune. The
  composition's `rect` is measured in the perspective frame when a perspective exists.
- **Changing or removing the perspective:**
  - a default framing is re-made;
  - a hand framing becomes `needs_review` (reason `geometry`), as today.
- **Every preview is the full-resolution frame scaled.** The phone's and the Mac's framing editors measure in it.
- **The fingerprint** holds the lens-correction identity, the perspective values and the frame size. It replaces
  Capture One's geometry read-back.

### MC-ND4 — Development source and coexistence

- **Setting** `development.source` = `capture_one` (today) | `native`.
- **Each photo records the source it was developed with.** The comparison view shows both when both exist.
- **Switching the setting affects new sessions only.** An open session keeps its source until the person
  switches that session. A published photo never changes source without the person's action (card K3).
- **Native-sourced photos** never wait on Capture One. Health shows Capture One only while some open session uses
  it.
- **Retirement** (§Migration, step 5): an app-owned capture root replaces `<Capture One document>/Capture`, and
  the Capture One adapter leaves the default path.

### MC-ND5 — The engine lane

- One lane owns the GPU context and the warm models. **It starts and warms up at app launch**, not on the first arrival (the work Mac pays ~5 s once).
- **Priority:** the interactive photo, then visible previews, then after-arrival development, then export
  renders, then background re-development.
- **Latest wins:** a request for generation g is dropped when g + 1 is queued.
- **At most one full-resolution develop at a time.** A memory budget gates admission.
- Durable work (after-arrival, export) is a job row as today (H4: resumes after a crash). Interactive work is
  not.

### MC-ND6 — Masks

- **Subject and Background masks** come from Apple Vision's subject mask, refined. They are cached per (RAW hash,
  lens correction, model version) in the source frame and warped by the perspective, and the background is their complement.
- **A mask never decides content:** it only weights tonal adjustments. Content edits are 10L's.

### MC-ND7 — Match to reference

- A look's `matched` transform is fitted from an approved reference photo: its native neutral rendering against
  the approved rendering. It is stored as numbers in the look and applied deterministically. There is no model
  at runtime.

## Measurement ledger entries (in chapter 14 since ratification, N10)

| ID | Observable outcome | Defect family it guards |
|---|---|---|
| M-ND1 | 100 % of production RAWs over two weeks (≥ 500 files) develop natively; 0 failures | Photos the app cannot show or publish |
| M-ND2 | After calibration, ColorChecker mean ΔE2000 ≤ 2.0 and max ≤ 4.0 against the chart's reference values under the studio light | Wrong product colours (the ZV-E10 kind of error) |
| M-ND3 | In a blind A/B on 30 white-studio items, native with the owner's look against Capture One with the re-tuned A7R V Style: native rated equal or better in ≥ 90 %, never "unacceptable" for wood, fabric or white lacquer | A look that is technically accurate but worse to sell with |
| M-ND4 | On the work Mac (M1 Pro): native preview ≤ 2 s after arrival (p95); interactive update ≤ 150 ms (p95, 2560 px); full output ≤ 3 s; a 9-item publish no slower than today | A slower app than with Capture One |
| M-ND5 | The same resolved recipe and engine render within 1 LSB; a look or engine change never alters a published photo without the person's action and 07B's dirty | Silent changes to live listings |
| M-ND6 | During a capture burst with development running: no UI stall > 100 ms; engine peak memory ≤ 4 GB | A frozen app while shooting |
| M-ND7 | Arrival, previews, export and publish work with Capture One not installed (behaviour test with no editing provider), and two production weeks pass without Capture One opened for a routine item | Hidden remaining dependency |

## Migration (steps; the planner turns them into phases)

1. **Engine and shadow previews:**
   - ports, the Apple adapter crate, recipes and baselines;
   - native previews made beside Capture One's, with the comparison view;
   - publish untouched.
2. **Develop panel, looks and templates:** the adjustment set, Subject / Background, Copy to selected, Back to
   look, looks referenced from shots, Match to reference, Calibrate from chart.
3. **Native as a source:**
   - `development.source`;
   - outputs rendered from the RAW; masters retired;
   - recipe-fed generations and 07B.
4. **Four-point perspective in Compose.**
5. **Retirement:** app-owned capture root; Capture One adapter, hooks, provisioning and colour tags out of the
   default path; later deleted.

**Exit:** M-ND1…M-ND7. Steps 1–4 can ship before the white studio's chart day. Turning native on by default waits
for M-ND2 and M-ND3.
**N18 (owner, 2026-12-21):** native is on by default from the first build, without waiting for M-ND2 and M-ND3. M-ND2
is still measured on the chart day; M-ND3 (the A/B against Capture One) no longer gates anything, since Capture One is
not kept as a comparison; the owner's test sessions decide when real sessions start.

## Design (shaper's MVP, 2026-12-19, N8; accepted by the owner as a start, N9)

The owner asked the shaper to design it under one brief: well organised, intuitive, simple and minimal. An
adjustment, once made, almost never changes per photo. What happens on every photo is rotation, re-framing and
Split. Canvas: https://claude.ai/artifact/6ypUXJR68a5g9ws882NRoF (private to the owner; four boards). Text copies for builders
(read as text; photos not included): `evidence/design/10K_editor.dc.html`, `evidence/design/10K_looks.dc.html`.

1. **Composition stays first, open and unchanged.** Its only addition is a **Perspective** row: a "4 points"
   button (key K). While placing, four handles show on the stage, with an Aspect slider and Clear / Apply. Nothing
   else moves.
2. **A Look section, folded by default**, below Composition. Folded, its header shows only the photo's look
   ("Main shot"), plus a dot when this photo has its own changes. Open, it shows:
   - the look picker, with where the look came from ("From the template's Front shot");
   - the clean-up summary with its switch, Show changes and Mark roller, and the Even background switch (a studio
     setting, overridable here);
   - **Adjust this photo…**, a disclosure. Behind it: Global | Subject | Background, then Light (Exposure,
     Contrast, Highlights, Shadows), Colour (Temperature, Tint, Saturation), a link to colour ranges, curves and
     detail, and Back to look · Copy to selected · Save as look.
3. **The toolbar** keeps its buttons and gains **Show clean-up** (key H). The Original / Adjusted pill gains a
   **source tag** (Native, or Capture One during the transition). When a photo has both sources, clicking the tag
   switches which one is shown. This replaces a separate three-way switch.
4. **Settings › Looks**, where looks are really edited:
   - the looks list, each with where it is used;
   - a reference photo with Before / After;
   - the same controls as the editor, plus colour ranges, curves and lens;
   - Change reference photo, **Match to an approved photo**, Duplicate;
   - the **Camera baseline** card (per camera, Calibrate from chart; never inside a look).

## Owed before ratification (all met by N9)

1. **The owner's design** (owner, N3). It covers how the adjustment controls are shown, used, separated and reached
   inside the **existing editor**. It is not new screens:
   - **(main) The Tools panel's adjustment sections:**
     - which sections there are and in what order (light, colour, detail, lens);
     - how Global / Subject / Background is chosen;
     - which controls show at once and which fold away.
   - **The editor's stage and toolbar:**
     - the four points of the perspective on the image;
     - before/after;
     - showing the mask;
     - a picker for white balance and colour ranges.
   - **Look actions:**
     - where Copy to selected, Back to look and Save as look sit;
     - where looks are kept (a Settings page in the shared kit);
     - the look field in the shot editor.
   - **The source switch:** Original · Capture One · Native, where today's Original / Adjusted switch lives.
2. ~~The decision cards~~: answered (N2).
3. ~~Timing on the work Mac~~: done (N7, `evidence/native_develop_r0_r1.md` §Work Mac timing). Engine start-up
   (~5 s) is paid at launch by warming the engine lane (MC-ND5).

**Not owed before ratification:** the ColorChecker shot. It is a runtime calibration, measured by M-ND2 after
build.

## Non-goals (this chapter)

- Sensor dust removal (owner N12: the photographer keeps the sensor clean).
- A general photo editor.
- Healing, object removal, rollers, plates, shadows, background replacement, scene extension (all 10L).
- AI denoise.
- Clarity, dehaze, grain, black and white, portrait tools.
- Pixel Shift and brackets.
- 16-bit or wide-gamut outputs (shops get sRGB JPEG).
- Reproducing Capture One's rendering or its keystone formula.
- Converting old Capture One edits: published photos are already outputs.
- Windows.

## ⚠ OWNER DECISIONS REQUIRED

**None open.** Cards K1–K7 were answered on 2026-12-19: "Yes about your planned approach" = every recommendation
(ND9–ND15). The cards' full text is kept in changelog N1's draft in git history.

Nothing was owed at ratification: the timing was met (N7) and the design accepted as a start (N9).

## Shaping changelog

- **N1 (2026-12-19, shaper).** First draft from:
  - the owner's brief and the assessment's four rounds of answers;
  - the evidence file (decode, timing and colour fit on real work-Mac files; `BEYO 2026` contents; the
    four-point keystone sample).

  Split from 10L (studio clean-up). Resolutions NS1–NS8 proposed; cards K1–K7 open. Status DRAFT.
- **N2 (2026-12-19, owner).** "Yes about your planned approach": cards K1–K7 answered with every recommendation.
  - Recorded as ND9–ND15; NS8 confirmed.
  - The H3 rewrite is approved in principle; it is applied to chapter 01 on ratification.
  - Status COLLABORATING. Owed: the UI design and the work Mac timing.
- **N3 (2026-12-19, owner).**
  - The design is not new screens. The framing editor was built for this, so the work is how the adjustment inputs
    are displayed, used, separated and reached in its Tools panel, stage and toolbar (§Owed reworded; "Develop panel"
    becomes the Tools panel's adjustment sections).
  - The work Mac timing script is written (no installs: Apple's RAW engine through `osascript`).
  - 10L's tools are built without waiting for the white studio.
- **N4 (2026-12-19, shaper).** With 10L shaped, analysis moves before the perspective: masks are computed in the
  source frame and warped. This keeps them valid when only the perspective changes, and gives 10L's plate
  registration true floor planes.
- **N7 (2026-12-19).** Work Mac (M1 Pro) timing:
  - preview 0.6 s, slider 12 ms, full output 0.9 s, peak 1.4 GB, all inside M-ND4/M-ND6;
  - engine start-up ~5 s, so the engine lane warms at launch (MC-ND5).

  10K now waits only for the owner's design.
- **N8 (2026-12-19, shaper's design at the owner's request).** MVP design canvas https://claude.ai/artifact/6ypUXJR68a5g9ws882NRoF (§Design).
  - Composition first and unchanged.
  - The Look section folded, with "Adjust this photo" behind a disclosure.
  - Perspective as a row in Composition.
  - A source tag instead of a three-way switch.
  - Looks are edited in Settings.

  It awaits the owner's review: approve, or comment on the canvas.
- **N9 (2026-12-19, owner).** "That is a good start; as I use it I will probably change it." The design is accepted as
  the starting point. Changes after use come as corrections, as on earlier chapters. Status
  READY_FOR_RATIFICATION; the ratification surface has been presented.
- **N10 (2026-12-19, owner).** RATIFIED. The owner answered the ratification surface (outcome, ledgers
  M-ND1…7 and M-SR1…7 verbatim, scope, non-goals, the readings SR10–SR13, no decision open) with "approved".
  Amendments applied: 01 H3; 07B, 10, 10A, 10C, 10D, 10F, 10G and 13 (pointer notes); ledgers into 14; R49 and R50
  into 15. Next: the mechanism inventory.
- **N11 (2026-12-19, mechanism inventory).** Contracts MC-ND8…MC-ND17 written into `10M_native_contracts.md` (recipe
  canonical form and hash; following and pinning per photo; per-photo generations and retouch; render keys; engine
  identity; analysis rendition; frames and perspective; source; lane; chart and dust; Match to reference), ledger
  M-ND8…M-ND17 in 14, probes IP1…IP11 in the evidence. Resolutions R-N1…R-N15 await ratification; card D1 open. No
  material semantic change: status stays RATIFIED.
- **N12 (2026-12-19, owner).** No dust removal: the photographer keeps the sensor clean (ND14 withdrawn; card D1
  closed). Set marks anticipated: guide lines or coloured lines for aligning and straightening, later used by
  registration and removed like rollers (10L SR16; 10M MC-SR8 §6, MC-SR9 §7). Resolutions R-N1…R-N15 still await
  the owner's approval.
- **N13 (2026-12-19, owner).** "Yes, I approve them": resolutions R-N1…R-N15 ratified (R52). Planning next.
- **N15 (2026-12-20, owner).** The colour editor can turn a colour's hue, as Capture One's does; Subject and
  Background get colour balance and the colour editor too (10M MC-ND8 §2; R54).
