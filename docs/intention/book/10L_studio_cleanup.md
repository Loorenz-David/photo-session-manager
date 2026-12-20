# 10L — Studio clean-up (rollers, the wide plate, natural shadows, background, set extension)

**Status: RATIFIED 2026-12-19 (owner, "approved"; changelog N10); mechanism inventory done 2026-12-19 (N11):** the
contracts MC-SR7…MC-SR13 are in `10M_native_contracts.md`, which wins over this chapter on any mechanism (resolutions
R-N1…R-N15 ratified by the owner, N13); planned. **Amended by the owner 2026-12-20 (N14, SR17):** one wide plate per
set, no clean plate per shot in the first build, rollers removed from the surrounding floor on every shot. Shaped
2026-12-19 (changelog N1, N3–N9): cards L1–L7 answered (N5, N6), the shaper's design accepted as a start (N9). The
readings of answers 2, 3, 4 and 6 (SR10–SR13) were on the ratification surface and approved with it. The amendments
listed below were applied to their chapters on ratification (N10).

**Not owed:** the white studio. Its first day tunes and measures what is built (owner, N3).

**Words (N5):**
- **"Clean-up"** in this chapter = changes to the picture's content: rollers removed, floor rebuilt, background
  evened, set extended.
- **"Adjustments"** (10K's looks) = light and colour.
- **"Retouch"** keeps its 07B meaning: a person's own adjustment to one photo.

**Sources:**
- the owner's brief (2026-12-19);
- the assessment `improved-session-manager/native_image_engine_assessment.md`: §11–§13, §15, §17 and §0A;
- the owner's answers N3 and N5.

**Builds on 10K Native development:**
- engine, baseline, recipes and generations (MC-ND1);
- the pipeline order (MC-ND2, extended here);
- masks (MC-ND6);
- the development source (MC-ND4): **clean-up exists only for natively developed photos.**

**Amends (applied on ratification, N10):**
- 10G: shot presets gain clean-up switches;
- 10D: the composition rect may go beyond the frame (MC-SR6b);
- 10F: plates are a stored kind;
- 13: studio clean-up moves into scope.

## Why

Heavy furniture has to be moved and turned between shots. Rollers or sliders make that one person's work, but they
must never show in a published photo. The piece must stand on the floor with its real contact shadow, never float,
and never gain or lose a part. **Not every piece is on rollers**, so finding none is normal.

The white studio makes the background part of the product's look. Big pieces don't fit inside the white set: their
photos also catch the lights, stands and the room's other walls. Those should become the same white studio.

## Owner decisions recorded (2026-12-19)

| # | Decision |
|---|---|
| SR1 | **Rollers or sliders are used under furniture and removed in software.** The floor is rebuilt, the piece never floats, and no part is invented or hidden. |
| SR2 | **Physical and software co-design:** rollers are chosen for the software (§Rollers). |
| SR3 | ~~**A clean plate per template shot is accepted.** A clean plate is a photo of the empty set from the shot's position.~~ **Withdrawn by the owner (N14):** no plate per shot in the first build; one wide plate per set (SR17). |
| SR4 | **White studio (floor and wall) from about 2026-12-26.** Main shots on a tripod at ISO 100. The floor material is to be checked. |
| SR5 | **The white studio does not gate this chapter** (N3). |
| SR6 | **Natural shadows are kept**; only the contact shadow at each foot is rebuilt. |
| SR7 | **Condition photos never get clean-up.** Sensor dust removal is not clean-up, and was dropped altogether (owner N12). |
| SR8 | **Rollers are found by interchangeable finders** (owner, N5): a colour key (any colour the studio chooses; violet ≈ 280° is one option), shape, location under the feet, an AI detector. More can be added; several can work together. **Not all furniture is on rollers:** no roller found means nothing is changed and nothing is marked. |
| SR9 | ~~**L1: one clean plate per template shot per set-up.** The app asks for a new one when it detects the camera moved, or when the person marks the set changed.~~ **Withdrawn by the owner (N14):** no plate per shot, no plate state per shot, no "camera moved, take a new plate" prompt (SR17). The planning card OD-1 (a "hand-held" switch per shot) is closed with it: no switch. |
| SR10 | **L2: a photo marked "Check clean-up" can be published.** As read by the shaper (N5): it publishes as shown, and Publish lists the warning. *(To be confirmed.)* |
| SR11 | **L3: rollers are removed by interchangeable methods** (owner, N5). In order: ~~(1) the clean plate; (2) rebuilding from the surrounding floor, for plain floors such as the white studio's (no plate needed, hand-held too); (3) an AI inpainting method, added later.~~ **Amended by the owner (N14):** (1) rebuilding from the surrounding floor, for plain floors such as the white studio's, on every shot, tripod or hand-held, close-ups included; (2) an AI inpainting method, added later. The per-shot clean plate is anticipated, not built (SR17). Each result records the method that made it. Every method is bound by the same zone and audit (MC-SR4), so none can touch the piece. *(Reading to be confirmed.)* |
| SR12 | **L4: clean-up runs on every photo that arrives, condition photos excepted** (owner, N5). It acts only where it finds something: rollers, an uneven background, or what lies outside the set. Looks (10K) also apply to every arrival. *(Reading to be confirmed.)* |
| SR14 | **L5: evening the background is a remembered switch** (owner, N6: "an option I can toggle on and be remembered", to experiment with an uneven background). It is a setting of the active studio set and is **off until the person turns it on**. Its state is kept across sessions and launches. A photo may override it in the editor. Turning it on or off re-cleans the unpublished photos that have no override. Published photos keep theirs (SRS7). | 
| SR16 | **Set marks (owner N12; built later, anticipated now).** The studio may carry marks for aligning and straightening the shots: guide lines at the sides, or lines in a chosen colour. They (1) give the wide plate's alignment (registration; N14) something to hold on to on a plain white set, and (2) are themselves removed from the photos by the same finders and methods as rollers. Not in the first build, but the first build must not prevent it (10M MC-SR9 §7, MC-SR8 §6). |
| SR15 | **L7: set extension is automatic** (owner, N6): whenever a photo shows something outside the set's outline, it is replaced. The piece is never touched, and the audit applies. | 
| SR17 | **One wide plate per set; no clean plate per shot in the first build** (owner N14, 2026-12-20). (1) A **wide plate** (a zoomed-out photo of the empty set) is taken once per set. It gives the set's outline (set region, MC-SR6a) and the floor for set extension past a photo's edge (MC-SR6b). It can be re-taken from a session's three-dot menu (**Retake wide plate**: the next exposure becomes the active set's wide plate, for example after the lights or the paper changed) and from Settings › Studio set. (2) **Rollers are removed from the surrounding floor on every shot**, tripod or hand-held, close-ups included. (3) No **Take clean plate** per shot, no plate state per shot, no "camera moved, take a new plate" prompt; `CleanupPreset` does not change. (4) **The per-shot plate method is anticipated, not built** (like set marks, SR16): `plates.kind` keeps `shot` as a reserved value the first build never writes; `plate` stays a reserved method id; the method port keeps its optional plate (MC-SR3). Trigger to build it: a textured (non-plain) floor that the surround method cannot fill (it already reports `unavailable` there). |
| SR18 | **Rollers are removed in any scene; the photographer keeps roller-coloured things out of shot** (owner N16, 2026-12-20). Rollers are found by their kind's own finders (colour, shape), not by the piece detection, so removal also runs on hand-held shots, close-ups and scenes with other objects, like a green screen whose crew avoids green clothes. When the piece detection (Subject mask) cannot be trusted on a photo (e.g. the piece fills the frame and the mask picks a hand or a tool): the found roller regions are still rebuilt from the surrounding floor; the location gate, the shift-down and the contact shadow, which need the piece's outline, do not run; Subject and Background adjustments are not applied; the photo is marked Check clean-up so the person sees it. |
| SR13 | **L6: set extension** (owner, N5): for big pieces, what the photo catches outside the white set (lights, stands, other walls) is replaced by a continuation of the white set. Extending the frame beyond the photo's edge stays as a second, optional use. *(Reading to be confirmed.)* |

## Shaper's resolutions (ratified with the chapter, N10)

| # | Resolution | Why |
|---|---|---|
| SRS1 | **Deterministic methods first.** Plate fill and surrounding-floor fill only re-use real floor; AI methods are adapters added later and labelled. | The owner's guarantees stay checkable |
| SRS2 | **The gap is closed by moving the piece down, never by stretching it.** The piece and its near shadow move by the roller's measured height at each foot (a per-column shift between feet; no free warp). Only when rollers were found. | Every furniture pixel stays real |
| SRS3 | **The roller is its own ruler:** each roller kind's known height gives the gap from its pixel height. | No depth model |
| SRS4 | **Clean-up changes only pixels in the "clean-up zone":** below the piece's lowest structure plus a margin, the background outside the dilated furniture mask, and an extended frame's outside region. | Makes "no invented or hidden parts" a machine check |
| SRS5 | **Evening the background (L5) is a flat-field division, not a replacement:** background = reference white × the shot's shadow ratio. | Shadows kept (SR6) |
| SRS6 | **Analysis and clean-up run in the source frame** (lens-corrected, before the four-point perspective). Masks are then warped (10K MC-ND2). | Floor and wall are true planes there |
| SRS7 | **Results are pinned like recipes:** a new plate, calibration, finder or method never changes a published photo without the person's action. | Same rule as looks |
| SRS8 | **First build: Apple Vision + ~~the plate difference +~~ colour, shape and location finders + ~~plate and~~ surrounding fill.** *(N14: the plate difference and the plate fill are anticipated with per-shot plates, SR17.)* AI finders and inpainting come later, permissive licences only (assessment §15), each pinned by hash. | Nothing to download in the first build |

## What the photographer gets

1. **Set-up:**
   - ~~**Take clean plate** on a template shot (Mac or phone) marks the next exposure as that shot's plate.~~
     *(withdrawn N14: no plate per shot, SR17)*
   - A **wide plate** once per set (zoomed out) shows the whole set and its edges. **Retake wide plate** in a
     session's three-dot menu (Mac and phone) or in Settings › Studio set marks the next exposure as the active set's
     new wide plate, for example after the lights or the paper changed (N14).
   - ~~The shooting view shows each shot's plate state: present, missing, or stale (the camera moved).~~
     *(withdrawn N14)*
2. **Shoot as usual, with or without rollers, tripod or hand-held, close-ups included (N14).** Every arriving photo
   (condition excepted) is cleaned within seconds, where something is found:
   - rollers removed and the floor rebuilt from the surrounding floor;
   - the piece standing with its contact shadow;
   - the background evened, when the remembered switch is on (SR14);
   - the lights and walls outside the set replaced by the white set (SR13).
3. **Check clean-up:** an unsure result is marked with its reason (~~camera moved,~~ roller near a part of similar
   colour, change outside the zone, no method for that floor, the set's outline unknown; N14). It does not block
   publishing (SR10).
4. **In the editor:**
   - a **Clean-up** switch per photo, and a view of the changed region with the method that made it;
   - **Mark roller:** draw a box on a roller that was missed, and it is removed. Each mark trains nothing; it is
     used only on that photo.
   - Off returns exactly the 10K rendering.
5. **Frame beyond the edge (optional):** where the framing needs more room than the photo holds, the outside is
   continued from the wide plate.
6. **Condition photos** are never cleaned. On reclassification, clean-up is dropped from outputs.

## Rollers: what to buy (recommendations given the software)

Finders and methods are interchangeable, but some rollers make every finder more reliable. In order:
1. **Height:** as low as the floor allows. Sliders 3–6 mm (felt on hard floors, PTFE on soft), then low 360° pads
   2–3 cm with a cupped top; a corner dolly (5–8 cm) only as the worst case.
2. **Matte finish:** coloured reflections show on white floors, lacquer and chrome.
3. **A distinct colour that isn't in the catalogue:** violet ≈ 280° measured best (0 of 1856 photos). Never black,
   white or glossy. The colour is a setting of the roller kind, not fixed.
4. **One standard shape and size per kind.** Its height is the gap ruler, and its shape feeds the shape finder.
5. **The same placement under each foot** (feeds the location finder).
6. **Soft, non-marking** faces, so the white floor stays clean.

## Constraints

- **H3 as rewritten by 10K:** content changes exist only as this chapter defines them, inside the zone (SRS4).
- **H2:** RAWs and plates are never modified.
- **H7:** core speaks of finders, methods, plates, zones and shadow ratios. Vision, Core ML and Metal stay in the
  Apple adapter.
- **Outputs with clean-up only for `Classification::Main`** (`crates/core/src/domain/photo.rs`). Unreviewed photos
  may show a cleaned preview.

## Domain model

Ownership: **U** = the person, **S** = the system, **C** = calibration.

| Entity / field | Meaning | Written by | Never overwritten by |
|---|---|---|---|
| `studio_sets(id, name, active, set_region?, reference_white, even_background, created_at)` | A physical set-up. `set_region` = the white set's outline on the wide plate (MC-SR6a). `even_background` = the remembered switch (SR14), default off. | U, C | a photo |
| `plates(id, set_id, container_id?, kind, file, camera_key, focal_mm, captured_at, superseded_by?)` | `kind` = `wide` \| `shot`; an app-owned RAW copy (10F kind `plates`). N14: the first build writes only `wide`; `shot` (with `container_id`) is reserved for the anticipated per-shot plate (SR17) and never written. | S on a marked arrival; U | a photo's clean-up |
| `roller_kinds(id, set_id, name, role, height_mm, finders, params, rev)` | Each kind the studio uses. `role` = `roller` (the first build's only value) \| later `set_mark` (SR16). `finders` = ordered list of finder ids (`colour`, `shape`, `location`, later `ai:<model>`); `params` = per finder (hue band, template outline, placement). | C (Calibrate roller), U | a photo |
| `studio_calibration(set_id, rev, contact_shadow)` | (radius, density) fitted from roller-free reference shots | C | a photo |
| Template shot `Presets.cleanup: Option<CleanupPreset>`; same on `ShotChange` and `AddedShot` | `CleanupPreset { rollers, set_extension: bool, margins: Option<Margins> }`. Default all on (SR12). Evening is not per shot (SR14). `None` = follow (10G pattern). | U | arrival |
| `photo_cleanup(photo_id, rev, enabled, plate_id?, calibration_rev, found, methods, status, reasons, marks, result_hash, engine_version)` | `found` = the rollers and off-set regions found (finder and confidence each). `methods` = the method used per region. `marks` = the person's Mark roller boxes. `even_override: Option<bool>` = the photo's own evening choice. `status` = `none_found` \| `applied` \| `check`. `plate_id` stays optional: it names a per-shot plate and is empty in the first build (N14, SR17). | U (enabled, marks); S (rest) | a plate, calibration, finder or method change on a **published** photo |
| Derived `derived/<pk2>/<pk>/cleanup-<hash12>.*` | Masks, shadow ratio, zone, shift field, the cleaned linear image | S | — |

## Mechanism contracts (ratified; the mechanism inventory deepens them)

### MC-SR1 — Plates

- ~~**Take clean plate** arms the next arrival (10E capture ledger).~~ **Retake wide plate** (a session's three-dot
  menu, or Settings › Studio set) arms the next arrival (10E capture ledger) as the active set's wide plate (N14). It
  becomes a plate, not an item photo.
- ~~**The newest plate per (active set, shot) is current.**~~ **The newest wide plate per set is current** (N14).
- **Plates are developed with the shot's baseline, white balance and exposure.**

### MC-SR2 — Registration

- A homography on floor and wall features outside the furniture mask aligns the plate. N14: the first build aligns
  only the wide plate, to place the set's outline (MC-SR6a) and the floor past the edge (MC-SR6b).
- **Above the residual threshold**, the plate is stale for that photo:
  - ~~the plate method is skipped (the next method is tried);~~
  - ~~the shooting view asks for a new plate.~~
  - N14: the set's outline is unknown for that photo (MC-SR6a), and past the edge the set is continued for at most
    15 % per side (MC-SR6b). Nothing asks for a new plate.

### MC-SR3 — Finders and methods (ports)

- **Finder** (port): `find(analysis, roller_kind) → [candidate {region, foot_point, confidence}]`.
  - First build: `colour` (hue band of the kind), `shape` (the kind's outline matched in the strip under each
    foot), `location` (contact points at the bottom of the furniture mask, used to accept or reject the others).
  - Later: `ai:<model>`.
  - Candidates from several finders are merged.
  - **A candidate is accepted only above the kind's threshold.** None accepted → `none_found`, and nothing
    changes.
- **Method** (port): `rebuild(region, analysis, plate?) → pixels | unavailable`.
  - Tried in the set's order: ~~`plate` (needs a current plate), then~~ `surround` (plain floor only: the floor's
    texture is measured as low, otherwise unavailable), then later `ai_inpaint:<model>`. N14: `plate` is a reserved
    method id, anticipated with per-shot plates (SR17); the port keeps its optional `plate` argument.
  - The first one available wins and is recorded.
  - None available → the roller stays, and the photo is marked `check` (reason `no method`).

### MC-SR4 — Pipeline order (extends 10K MC-ND2)

1. Develop.
2. **Analysis in the source frame** (neutral rendering):
   - the Vision subject mask;
   - ~~the plate difference;~~ *(anticipated with per-shot plates, N14)*
   - the shadow ratio S = shot ÷ a fitted floor model (N14: ~~÷ plate~~ comes with per-shot plates);
   - the set region;
   - the finders.
3. **Clean-up in linear light, inside the zone only:**
   1. rebuild the roller regions (MC-SR3);
   2. shift the piece by the measured gap (SRS2);
   3. add the contact shadow;
   4. even the background, if the set's switch or the photo's override says so (SR14);
   5. extend the set over off-set regions (MC-SR6a);
   6. fill outside the frame (MC-SR6b).
4. Perspective, applied to the image and the masks.
5. Tonal stack, composition, encode (10K).

**The audit:** any change outside the zone above the noise floor → the clean-up is dropped, the photo is `check`
(reason `outside zone`), and the uncleaned rendering is used. The shift must match a pure translation of the
furniture's pixels.

**Caches:** analysis is keyed by (RAW hash, plate id, roller kinds rev, calibration rev, engine version). A look
change never re-runs clean-up.

### MC-SR5 — Calibration

- **Calibrate roller** (per kind): shoot the roller alone on the floor. This stores its hue band, outline and
  height (mm).
- **Calibrate contact shadow:** three or more roller-free shots of pieces on the floor.
- **Reference white:** measured from the wide plate (N14) or set by the person.
- **Each change is a new rev.** Unpublished photos re-run; published ones keep theirs.

### MC-SR6 — Set extension

- **a. Inside the frame:**
  - The set region is found on the wide plate (white, neutral, connected to the floor) and adjusted by the person
    once per set. For each shot, it is carried over by registration.
  - Background pixels outside the set region and outside the furniture mask are replaced by the set's
    continuation: floor and wall extended by a fitted gradient plus matched noise, with the shot's shadow ratio
    where it reaches.
  - The furniture is never touched; its edge is protected by the dilated mask, and the audit applies.
- **b. Beyond the frame (optional):**
  - `validate` (`crates/core/src/mechanisms/composition.rs`) accepts a rect beyond 0…1 only where the shot
    allows it, filled from the wide plate, else by continuation for at most 15 % per side.
  - The original frame's pixels are unchanged.
  - Both editors draw the outside region; `composition_cases.json` gains the cases.

## Measurement ledger entries (in chapter 14 since ratification, N10)

| ID | Observable outcome | Defect family it guards |
|---|---|---|
| M-SR1 | White-studio acceptance set (≥ 40 items on rollers across legs, sofas, plinths, recessed feet, thin metal legs, white pieces): ≥ 95 % of rollers found, and ≥ 90 % of cleaned photos accepted without a touch | Clean-up that costs more work than it saves |
| M-SR2 | ≥ 40 photos of pieces **not** on rollers: 0 rollers falsely found, 0 furniture pixels changed | Damage to pieces that had no rollers |
| M-SR3 | 0 pixels changed outside the zone on every cleaned photo (the audit), and 0 invented or removed parts in the owner's review, whatever the method | Hidden damage or invented parts |
| M-SR4 | 0 floating pieces in the owner's judgement; gap left after the shift ≤ 2 px against roller-free shots of the same pieces | Floating furniture |
| M-SR5 | Condition photos and photos with clean-up off render byte-identical to the 10K rendering, also after reclassification (behaviour test) | Clean-up leaking onto condition or unchosen photos |
| M-SR6 | On big-piece shots: after set extension, no light, stand or other wall remains visible in the background, as judged by the owner on ≥ 15 shots; the piece is pixel-identical | Studio leftovers in listings |
| M-SR7 | Clean-up adds ≤ 3 s per photo on the work Mac (M1 Pro), off the interactive path; no UI stall > 100 ms in a capture burst | A slower shoot |

## Design (shaper's MVP, 2026-12-19, N8; accepted by the owner as a start, N9)

Canvas: https://claude.ai/artifact/6ypUXJR68a5g9ws882NRoF. Text copies for builders (read as text; photos not
included): `evidence/design/10L_studio_set.dc.html`, `evidence/design/10L_plates.dc.html`; the editor's clean-up
controls are in `evidence/design/10K_editor.dc.html`.
- **Editor (inside 10K's Look section):**
  - the clean-up summary ("2 rollers removed (surrounding floor) · 1 thing outside the set replaced"; N14), its
    switch, Show changes and Mark roller;
  - the toolbar's **Show clean-up** (H) outlines each changed region with the method that made it.
- **Settings › Studio set:**
  - ~~the plates per template shot (state: plate and time / camera moved / none yet);~~ *(withdrawn N14)*
  - the wide plate with its time, **Retake wide plate** (N14) and **Edit outline…**;
  - roller kinds (height, "Found by" chips, calibration), **Add roller kind (shoot it alone)**;
  - the removal methods in order (~~Clean plate,~~ Surrounding floor, AI fill later; N14: the per-shot clean plate
    later too), Calibrate contact shadow;
  - the **Even background** switch with the reference white.
- **Shooting view (Mac and phone):**
  - ~~each shot row shows its plate state, with **Take clean plate** or **Retake plate**, which arms the next
    exposure ("Next shot is the plate…");~~
  - ~~hand-held shots read "No plate needed: surrounding floor".~~
  - N14: no plate row per shot. The session's three-dot menu holds **Retake wide plate** (**Take wide plate** while
    the set has none), which arms the next exposure ("Next shot is the wide plate…"). The board
    `evidence/design/10L_plates.dc.html` still draws the per-shot rows; they are not built.

## Owed before ratification (all met by N9)

1. ~~Cards~~: answered (N5, N6).
2. **The owner's design** (existing screens only):
   - **Take clean plate** and the plate state on the shooting view (Mac and phone);
   - the **Check clean-up** mark;
   - the **Clean-up** switch, the changed-region view and **Mark roller** in the editor;
   - the beyond-the-edge region in Compose (Mac and phone);
   - a **Studio set** page in Settings: plates, the set's outline, roller kinds and their finders, the order of
     methods, calibration, reference white, and the **Even background** switch (also reachable from the editor).

## White studio, day 1 (tuning and acceptance, not a gate)

- **Plates:** ~~one per template shot, plus~~ a wide plate per set (N14).
- **The calibration shots:**
  - each roller kind alone;
  - three or more pieces without rollers;
  - a ColorChecker shot.
- **The roller test** across geometries, with roller-free references, and a big piece that reaches past the set.
- The floor's material.
- The collector package of that day.

**Until then, development uses** synthetic scenes, the current studio's files and any test shoot.

## Non-goals (this chapter)

- AI finders and AI inpainting in the first build (adapters later).
- Clean plates per template shot in the first build (anticipated, SR17; N14).
- Healing or object removal on the product.
- Relighting.
- Generating shadows where none exist.
- Changing a published photo without the person's action.

## ⚠ OWNER DECISIONS REQUIRED

**None open.** L1–L7 were answered on 2026-12-19 (SR9–SR15). The planning card OD-1 was closed by N14 (SR9, SR17).

## Shaping changelog

- **N1 (2026-12-19).** Stub split from 10K.
- **N3 (2026-12-19, owner).** Not gated on the white studio.
- **N4 (2026-12-19, shaper).** First full draft (MC-SR1…6, M-SR1…7, cards L1–L6).
- **N5 (2026-12-19, owner).**
  - Finders are interchangeable; violet is one option; not all furniture is on rollers (SR8).
  - Answers: L1 yes (SR9); L2 publishable (SR10); L3 several removal methods (SR11); L4 every arrival (SR12); L6 set
    extension over what lies outside the set (SR13).
  - The shaper renamed the chapter's term to "clean-up" (the owner read "retouch" as light and colour). The file
    became `10L_studio_cleanup.md`.
  - Added: Mark roller, surrounding-floor fill, the set region, M-SR2 (no false rollers), M-SR6 (set extension).
  - Re-asked: L5 with "evening" explained. New: L7. Status COLLABORATING.
- **N6 (2026-12-19, owner).**
  - L5: evening is a remembered switch, off until turned on, to experiment with (SR14). It is a setting of the
    studio set, with a per-photo override; no longer a per-shot preset.
  - L7: set extension is automatic (SR15).
  - The readings in SR10–SR13 were not corrected; they are confirmed again at ratification.
  - No decision open.
- **N8 (2026-12-19).** Shaper's MVP design (§Design), canvas https://claude.ai/artifact/6ypUXJR68a5g9ws882NRoF. It awaits the owner's review.
- **N9 (2026-12-19, owner).** "That is a good start; as I use it I will probably change it." The design is accepted as
  the starting point. Changes after use come as corrections, as on earlier chapters. Status
  READY_FOR_RATIFICATION; the ratification surface has been presented.
- **N10 (2026-12-19, owner).** RATIFIED. The owner answered the ratification surface (outcome, ledgers
  M-ND1…7 and M-SR1…7 verbatim, scope, non-goals, the readings SR10–SR13, no decision open) with "approved".
  Amendments applied: 01 H3; 07B, 10, 10A, 10C, 10D, 10F, 10G and 13 (pointer notes); ledgers into 14; R49 and R50
  into 15. Next: the mechanism inventory.
- **N11 (2026-12-19, mechanism inventory).** Contracts MC-SR7…MC-SR13 written into `10M_native_contracts.md` (plates
  and their arrival, registration, finders and methods, decisions vs pixels with the zone and audit, which photos are
  cleaned and pinning, Check clean-up, framing beyond the edge), ledger M-SR8…M-SR14 in 14. Notable resolutions:
  unreviewed photos are cleaned in outputs too (R-N7), a plate is never a photo row (R-N8), clean-up pixels are made
  at every render from cached decisions (R-N6), "unregistrable" for a featureless set (R-N14). No material semantic
  change: status stays RATIFIED.
- **N12 (2026-12-19, owner).** No dust removal: the photographer keeps the sensor clean (ND14 withdrawn; card D1
  closed). Set marks anticipated: guide lines or coloured lines for aligning and straightening, later used by
  registration and removed like rollers (10L SR16; 10M MC-SR8 §6, MC-SR9 §7). Resolutions R-N1…R-N15 still await
  the owner's approval.
- **N13 (2026-12-19, owner).** "Yes, I approve them": resolutions R-N1…R-N15 ratified (R52). Planning next.
- **N14 (2026-12-20, owner).** "Yes": no clean plate per template shot in the first build. One wide plate per set,
  used for the set's outline and for set extension past the edge, re-taken from a session's three-dot menu (Retake
  wide plate) or from Settings › Studio set. Rollers are removed from the surrounding floor on every shot, tripod or
  hand-held, close-ups included. The per-shot plate method is anticipated, not built (SR17; trigger: a textured floor
  the surround method cannot fill). SR3 and SR9 withdrawn, SR11 and SRS8 amended; card OD-1 closed (no hand-held
  switch; `CleanupPreset` unchanged). Contracts follow in 10M (MC-SR7…MC-SR12); R53. Status stays RATIFIED.
- **N16 (2026-12-20, owner).** Rollers are removed in any scene (hand-held, close-ups, other objects); the
  photographer keeps roller-coloured things out of shot. An untrusted Subject mask does not stop removal; it stops the
  shift, the contact shadow and Subject/Background adjustments and marks the photo Check clean-up (SR18; R55).
