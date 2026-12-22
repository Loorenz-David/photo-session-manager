# 10M — Mechanism contracts: native development and studio clean-up

**Status: RATIFIED 2026-12-19 (owner approved resolutions R-N1…R-N15, changelog N13; R52); planning next. Written by the mechanism inventory 2026-12-19 (changelog N11)** against `feature/native-development` at
`b0ef5ad7`. It deepens 10K MC-ND1…MC-ND7 and 10L MC-SR1…MC-SR6 into MC-ND8…MC-ND17 and MC-SR7…MC-SR13. Owner card
**D1** (dust spots and the zoom) closed by the owner (N12): no dust removal; MC-ND16 §B withdrawn. **Amended by the
owner 2026-12-20 (N14, 10L SR17):** no clean plate per template shot in the first build; one wide plate per set,
re-taken from a session's three-dot menu or Settings › Studio set; rollers removed from the surrounding floor on every
shot. The per-shot plate clauses of MC-SR7…MC-SR12 are struck through and marked anticipated; planning card OD-1
closed.

**Authority.** 10K and 10L stay the authority for what the photographer gets; this chapter is the authority for how the
mechanisms work. Where a sentence here and one in 10K or 10L differ about a mechanism, **this chapter wins**; every such
difference is listed in §0 as a resolution (R-N1…R-N15), ratified by the owner (N13). Conventions as in 05A: "canonical"
means the one form stored and compared, byte for byte. Runtime facts come from `evidence/native_develop_r0_r1.md`
§Inventory probes (IP1…IP11). Invariants are registered in chapter 14 as M-ND8…M-ND17 and M-SR8…M-SR14.

**Scope words.** A *photo* is a `photos` row; two rows on one RAW (a copy, 05A MC-2) are two photos. *Native* = the
photo's development source is `native` (MC-ND14). Everything below applies to native photos only; Capture One-sourced
photos keep 10A, 10D MC-27/28 and 07B exactly as they are.

## 0. Resolutions for ratification

| # | What the ratified text left open or said twice | Resolution (contract) |
|---|---|---|
| R-N1 | MC-ND1 §2 says a look change reaches every unpublished photo; ND13 (card K5) says photos adjusted by hand keep their values | A photo the person has adjusted stops following its **look** (the look's revision is pinned, MC-ND9); baseline and session changes still reach it until it is published. "Back to look" makes it follow again. |
| R-N2 | "Published photos keep their recipe": when does a photo become published? | At the **confirmation** of a publish run that includes it (07A MC-10 frozen lists). A cancelled or failed run leaves it pinned. A local export does not pin. |
| R-N3 | NS6 keeps the per-RAW counters; 10K keeps recipes per photo (`photo_develop(photo_id)`) | For native photos the three counters live on the photo row with the same meanings; the RAW's counters keep serving Capture One photos. A native adjustment dirties only its own session, never another session holding a copy of the RAW. |
| R-N4 | MC-ND1 §2: a change not caused by "this photo's layer" bumps only `adjusted_gen`; M-ND5 demands 07B's dirty for any person-caused change of a published photo | Every action of the person **on that photo** (adjust, Back to look, look picker, clean-up switch, Mark roller, evening override, Re-develop, undo/redo of these) is a retouch. Re-developing a published photo therefore makes its session dirty and replaces it at the next publish. |
| R-N5 | MC-ND1 §3 "an engine upgrade never changes output": macOS ships the RAW engine, so it cannot be pinned fully | The app pins what it controls (decoder version, Vision revision, its own engine version), records the rest (macOS build), never re-renders or re-dirties anything because the engine changed, and tells the person on Health after a macOS update. |
| R-N6 | MC-ND2 puts exposure and white balance in the develop stage before clean-up; MC-SR4 says a look change never re-runs clean-up; MC-SR1 develops plates "with the shot's" values | Clean-up **decisions** are cached and never re-run by a look change; clean-up **pixels** are made again at every render from those decisions, with the plate developed with the photo's own current values. |
| R-N7 | 10L: "outputs with clean-up only for `Main`"; changelog 44: unreviewed photos are published as main photos | Clean-up applies to every native photo that is not Condition or Deleted, so an unreviewed photo is never published with its rollers showing. |
| R-N8 | MC-SR1 "the plate is not an item photo"; 05A MC-2/M9: every accepted RAW gets exactly one row | A RAW registered as a plate creates no `photos` row (amends M9), and its exposure is not counted as a shot (10G §4, 10J MC-LV3). |
| R-N9 | MC-ND7 fits Match to reference on "the native neutral rendering", but applies it after the look's own stack | The fit is made on the reference rendered with the look **without** its matched transform, so nothing is applied twice. |
| R-N10 | MC-ND3 does not say how big the perspective frame is or where the default framing goes | Area-preserving rectified frame, its bounding box clipped to 3× the surface; framing must stay inside the warped image; the default framing is centred on the surface. The perspective is not carried by Copy/Paste framing, and beyond-the-frame framing is not offered on a photo with a perspective. |
| R-N11 | MC-SR6b does not say what happens to a framing that reaches past the edge when it loses its allowance (reclassified to Condition, clean-up off) | The framing becomes `needs_review` (reason `frame`) and is never clamped silently. |
| R-N12 | MC-ND3/MC-ND4 do not say what happens to framings when a session switches from Capture One to native | Kept as they are when Capture One's geometry was untouched and the frame size is equal; otherwise treated like a geometry change. |
| R-N13 | 10K: looks per template shot; silent on reclassification and on Unassigned | The look is stamped on the photo when it is placed; reclassifying never changes it. Unassigned takes the setting's source at each arrival. |
| R-N14 | MC-SR2 knows only "registered" or "stale"; a plain white set may have no features at all | A third outcome, **unregistrable**: no plate fill for that photo, and the shooting view never claims the camera moved. |
| R-N15 | MC-ND2: masks are computed on a "fixed neutral rendering", size not given (IP7: masks depend on size) | One analysis rendition per RAW: 2560 px long edge, neutral settings, **no** camera calibration. |

## 1. Names (for the planner's registry)

- 10L's clean-up is `studio_cleanup` in code. `crates/core/src/mechanisms/cleanup.rs` and `CleanupKind` are 10F's
  storage clearing (P61) and keep their name; the two are never merged.
- 10K's step is `develop`. Core ports: `DevelopEngine` (develop, render), `Analysis` (masks), `StudioFinder`,
  `StudioMethod`. Every Core Image, Vision and Metal name stays in the Apple adapter crate (H7).

---

## MC-ND8 — Recipe layers, canonical form and hash (deepens MC-ND1 §1)

1. **Layers are immutable revisions.** `camera_baselines`, `looks` and `session_develop` keep one row per `(id, rev)`;
   a change inserts `rev + 1` and never updates or deletes an older row while a photo pins it (MC-ND9). Settings shows
   the newest revision. The photo layer is the photo's own `overrides`.
2. **Controls.** Every adjustable value is a control with a declared **integer unit**, range and default, registered
   once in code (`develop::CONTROLS`, schema `RECIPE_SCHEMA = 1`). A write outside the range is refused, never clamped.
   Units: exposure 1/100 EV; temperature K and tint 1/10 (absent = as shot); slider controls (contrast, brightness,
   highlights, shadows, black, white, saturation, vibrance) whole steps −100…100; curve points `(x, y)` in 0…1000,
   at most 5 per curve, strictly increasing `x`; hue in whole degrees 0…359; sharpening amount 0…1000, radius 1/100 px,
   threshold 1/10; noise reduction, detail and moiré 0…100. Subject and Background carry the same tonal controls,
   **and also colour balance and the colour editor** (owner N15). **Colour editor range** (owner N15): `{hue, shift,
   saturation, lightness}`: `hue` 0…359 whole degrees picks the colour the range acts on; `shift` −180…180 whole
   degrees turns that colour's hue (Capture One's editor does this); `saturation`, `lightness` −100…100.
   **Colour balance**: per zone (shadows, midtones, highlights) an `[r, g, b]` shift −100…100.
3. **Merge.** Per control: the value from the latest layer that **holds** it, in the order look < session < photo; a
   layer that holds a control at its default value still sets it (a photo's explicit exposure 0 overrides the look's
   +0.31). A curve, the colour-balance wheel and the colour-editor range list are each one value (a layer that sets the
   R curve replaces the whole R curve). Held nowhere → the default. The baseline is not merged; it is its own section.
4. **The resolved recipe** is one JSON object with every control present (fully expanded): `schema`, `camera_key`,
   `baseline` (its matrix, optional LUT digest and tone curve, or `null`), `develop`, `subject`,
   `background`, `matched` (coefficients or `null`), `lens_correction: true`, `engine` (MC-ND11 identity),
   `analysis_key` (MC-ND12, which includes the RAW's hash). Look names, look ids and revisions are **not** in it (they
   are the photo's pins), so renaming a look changes no hash and two layerings with equal effective values give the
   same hash.
5. **Canonical bytes.** UTF-8 JSON, object keys sorted by byte value, no whitespace, integers in plain decimal, `null`
   for absent optionals, arrays in their stored order. Real numbers occur only in the baseline matrix/LUT and the
   matched coefficients: they are written in shortest round-trip form (as `serde_json` writes `f64`), `-0` as `0`;
   NaN and infinities are refused at write.
6. **Hash.** `resolved_hash` = lowercase hex SHA-256 of the canonical bytes; `hash12` (its first 12 characters) is used
   only in file names, every comparison uses the full hash.
7. **Camera key.** `normalise(Make) + "|" + normalise(Model)` from the RAW's EXIF, where normalise = drop trailing NULs,
   trim ASCII whitespace, collapse inner whitespace to one space, ASCII upper-case (the A7R V → `SONY|ILCE-7RM5`). A
   missing Make or Model gives `UNKNOWN`, which no baseline matches.
8. **No baseline for the camera** → `baseline: null`: the engine's own defaults are used, never another camera's
   baseline. The Look section header and Health name the camera ("No camera baseline for SONY|ILCE-7RM5"); arrival is
   not blocked.
9. **Version.** A change to the canonical form bumps `RECIPE_SCHEMA` with a migration (05A `MECHANISMS_VERSION` rule).
   Stored canonical bytes of pinned photos are never rewritten: for a pinned photo the stored `resolved_json` is the
   authority (MC-ND9 §6).

**Invariant (M-ND8).** For the enumerated layer table (each control held by none, one or several layers, explicit
defaults included) the merged value is the one of the latest holding layer; the canonical bytes do not depend on input
key order, whitespace or `-0`; equal effective values give equal hashes; changing any one control changes the hash;
renaming a look does not; an out-of-range write is refused and stores nothing.

---

## MC-ND9 — Following, pinning, generations and retouch per photo (deepens MC-ND1 §2–3, redefines 07B for native photos)

Per native photo: `photo_develop(photo_id, look_id, overrides, by_hand, pin_state, pins{baseline_rev, look_rev,
session_rev}, engine, resolved_json, resolved_hash, adjusted_gen, rendered_gen, retouch_gen, source)`.

1. **The look is stamped when the photo is placed** (R-N13): on template placement from the shot's `Presets.look` (a
   rule's shot change wins as in 10G §11; `ShotChange.look` is `Option<Option<LookId>>` like `shape`: outer `None` =
   unchanged), else Settings' main look; a photo placed as Condition by 10G §4 rule 4 gets Settings' condition look.
   Changing which look a template shot names applies to later arrivals only (10G §7); Back to template re-stamps it as
   part of its step. Reclassification never changes `look_id`. The look picker on the photo is a person's action.
2. **Pin states**, total over these events (R-N1, R-N2):

| Event | from `following` | from `look_pinned` | from `pinned` |
|---|---|---|---|
| Person writes the photo layer (slider, Copy to selected onto it, look picker, per-photo clean-up control) | `look_pinned`, `by_hand = true`, `look_rev` = current | unchanged state | unchanged state (re-resolved on its pins) |
| Back to look | no change | `following`, overrides cleared, `by_hand = false` | overrides cleared, `by_hand = false`, stays `pinned` |
| Confirmation of a publish run whose frozen main or condition list holds the photo | `pinned`, all pins = current revisions | `pinned`, baseline and session pinned at current, look keeps its pinned revision | no change |
| Re-develop (explicit, per session or selection) | re-resolved with the current engine | `look_rev` = current, current engine | all pins and the engine = current |
| Copy to another session | the copy is `following` (or `look_pinned` with the same `look_rev` when `by_hand`); overrides, `look_id` and `by_hand` copied; published pins are never copied | | |
| Undo / redo of a photo-layer step (05A MC-30) | restores overrides, `by_hand`, `look_id`, pin state and pins exactly as before/after the step | | |

3. **What reaches whom.** A new revision of the photo's look re-resolves `following` photos only; a new baseline or
   session revision re-resolves `following` and `look_pinned` photos; nothing automatic re-resolves a `pinned` photo; an
   engine identity change re-resolves nobody (MC-ND11). Automatic clean-up changes follow MC-SR11 §6.
4. **Generations (per photo row; R-N3).** In the transaction that changes a photo's `resolved_hash` or its render key
   (MC-ND10): `adjusted_gen += 1`; the preview is stale ⇔ `adjusted_gen > rendered_gen` and a render completion sets
   `rendered_gen = max(rendered_gen, g)` (10A MC-17's rule, per photo). When, and only when, the change comes from a
   **person's action on this photo** (§2's rows "person writes the photo layer", "Back to look", "Re-develop" and
   "undo / redo"; R-N4): also `retouch_gen += 1` and `change_seq += 1` on **this photo's
   session only** (05A MC-6). An action that leaves the hash and render key unchanged bumps nothing.
5. **07B for native photos.** The replacement rule is unchanged in form: a ready link whose `retouch_gen` is below the
   photo's is replaced (`replacement_candidates`, `crates/core/src/mechanisms/publish.rs`, already keyed by photo id),
   with the generation read from `photo_develop` for native photos and from `raw_state` for Capture One photos. A
   native change never writes `raw_state` and never dirties another session holding a row on the same RAW.
6. **Rendering a pinned photo** uses its stored `resolved_json`, never the current layers; after a person's action it
   is re-resolved on its pins (the pinned baseline, look and session revisions plus the new photo layer) and on the
   current engine identity, which is the one that renders it.
7. **Export does not pin** (R-N2): an export renders the current state; only publish confirmation pins.

**Invariant (M-ND9).** For every row of the enumerated table (pin state × event: look, baseline, session revision,
engine change, person's photo action, Back to look, confirmation, Re-develop, copy, undo/redo) the outcome is that
row's single one: whether `resolved_hash` changes, which counters move, and on which sessions `change_seq` moves. A
pinned photo's `resolved_json` is byte-identical after any change that is not a person's action on it; a person's
action on a pinned photo makes its session dirty and the next publish replaces exactly that photo; a change to one copy
of a RAW never dirties the session of the other copy.

---

## MC-ND10 — Render keys, previews and outputs per photo (deepens MC-ND2 caches, 10D MC-28 cache key)

1. **Render key** = SHA-256 of the canonical `{resolved_hash, cleanup, purpose}`, where `cleanup` is the effective
   clean-up result hash or `"off"` (MC-SR11 §1) and `purpose` is `preview` or `output`. The output cache key adds, as
   today, the slot, the composition revision (which includes the perspective) and `format_key`.
2. **Files.** Preview `previews/<pk2>/<pk>/native-<uid12>-<render12>.jpg` and thumbnail likewise (`uid12` is the photo
   row's uid, so two rows on one RAW never share a file); the previous generation is deleted after the new path is
   committed (10F rule 2). Output `outputs/<pk2>/<pk>/<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg` (replaces
   `g<adjusted_gen>` for native photos). Interactive images are served at `psm-img://photo/<photo_id>/<render12>`: any
   address an image can be cached under contains its render key, so an old image is never shown under an unchanged URL.
3. **Output render.** 10D MC-28 steps 2–8 (turns, flip, pixel rect, straighten, Lanczos3, one encode, metadata
   allowlist) run unchanged on the engine's full-resolution result (develop, clean-up, perspective, tonal stack) held
   in memory; metadata comes from the RAW's EXIF with the same allowlist. No master file is written for a native photo.
   A stale output is never exported or uploaded (MC-28).
4. **Shadow previews** (10K migration step 1): a native preview made for a Capture One photo is kept beside its Capture
   One preview for the comparison view and never feeds an output.

**Invariant (M-ND10).** Two rows on one RAW with different recipes show and output different files, each its own; any
change of resolved hash, effective clean-up, composition revision or output format changes the file name; for a pinned
photo, changes elsewhere (look, baseline, session, other photos) leave its output file and name unchanged.

---

## MC-ND11 — Engine identity and determinism (deepens MC-ND1 §3–4; R-N5)

1. **Engine identity** = canonical `{adapter: DEVELOP_ENGINE_VERSION, raw_decoder, vision, os_build}`:
   `DEVELOP_ENGINE_VERSION` is an integer constant of the Apple adapter crate, bumped by any change to a kernel, filter
   chain, stage order, interpolation, the neutral settings (MC-ND12) or a clean-up method; `raw_decoder` is the
   `CIRAWFilter` `decoderVersion`, **set explicitly on every filter** (today `"8"`; IP4: 7 and 8 differ by up to 155
   levels); `vision` = the request name and its `revision`, set explicitly (today
   `VNGenerateForegroundInstanceMaskRequest`, 1); `os_build` = the macOS build string.
2. **Pinning is what the app controls; the rest is recorded.** A photo stores the identity it was last resolved with. A
   change of identity alone never re-resolves a photo, never moves a counter, never dirties a session and never starts
   a render. When a render is needed anyway (a person's action, a missing cache file, an export), it runs on the
   current engine, and the identity used is recorded with the file. After a launch whose `os_build` differs from the
   previous launch, Health shows: "macOS was updated. Published photos are unchanged on the shop; a photo you re-frame
   or re-develop may differ slightly." Re-develop (MC-ND9 §2) is the only action that moves a photo to the current
   identity on purpose.
3. **Rules that make repeats byte-identical** (IP1–IP3, IP8): the `CIContext` working colour space (extended linear
   sRGB) and working format (`RGBAh`) are set explicitly; each purpose has **one render geometry**: preview and
   interactive renders are the whole image at `scaleFactor = 2560 / long edge`, outputs the whole image at full size,
   never split into bands (a band differs from the whole render by up to 2 levels, IP8); masks and clean-up decisions
   are read from their stored files, never recomputed for a render (MC-ND12, MC-SR10); any random choice (noise in a
   fill) is seeded from the render key.

**Invariant (M-ND11).** The same render key on the same engine identity gives the same 8-bit pixels (a difference of at
most 1 per channel accepted; IP1/IP2 measured 0). Proven twice: in core, the request the fake engine receives is a pure
function of the render key (equal keys, equal requests; different keys, different requests); in the Apple adapter, a
test gated on `PSM_TEST_RAW` (a RAW outside the repo; skipped when unset) renders one recipe twice and compares. An
engine identity change alone leaves every counter, session and file unchanged.

---

## MC-ND12 — Analysis rendition and masks (deepens MC-ND2 step 2, MC-ND6; R-N15)

1. **Analysis rendition.** One per RAW: `CIRAWFilter` with the pinned decoder, lens correction on, as-shot white
   balance, exposure 0 and the adapter's fixed neutral settings (part of `DEVELOP_ENGINE_VERSION`); **no** camera
   calibration, look or clean-up; `scaleFactor = 2560 / long edge` (9504 × 6336 → 2560 × 1707, IP5). It
   is in the source frame (MC-ND13 §1).
2. **Key.** `analysis_key` = SHA-256 of canonical `{raw_hash, DEVELOP_ENGINE_VERSION, raw_decoder, lens_correction:
   true, size: [w, h], vision}`. Tonal values, the perspective and the baseline are not in it.
3. **Masks.** The Subject mask is Vision's foreground mask of all instances on the analysis rendition, 8-bit, stored
   `derived/<pk2>/<pk>/mask-subject-<key12>.png`; Background = 255 − Subject (not stored). "Refined" in MC-ND6 is a
   fixed operation list inside `DEVELOP_ENGINE_VERSION` (the first build may have none).
4. **Use.** Every render, at any size, samples the stored mask bilinearly through its own geometry (scale, then the
   perspective of MC-ND13). A mask is never computed at another size (IP7: masks from other input sizes differ at
   edges).
5. **Keeping.** A pinned photo references its `analysis_key`; mask files referenced by a pinned photo are kept until
   its item is cleared (10F rule 3); other derived files may be removed by the storage budget before masters. A missing
   file for a pinned key is recomputed on the current engine and Health counts it.

**Invariant (M-ND12).** Equal analysis keys give byte-equal masks (IP7); a tonal change, a look change or a perspective
change leaves the analysis key and the mask file unchanged; the preview and the output of one photo use the same mask
file.

---

## MC-ND13 — Frames, the four-point perspective and the fingerprint (deepens MC-ND3; R-N10, R-N12)

1. **Source frame.** The develop with lens correction on and the RAW's orientation applied (as `CIRAWFilter` does by
   default; orientation 6/8 not yet probed, IP6). Its size is the oriented `nativeSize` (lens correction keeps
   9504 × 6336, IP5). The composition stores this size as `frame_w × frame_h` with `frame_source = native`, never a
   preview's size; a preview is this frame scaled (2560 × 1707 rounds 1706.67) and the editors map fractions on the
   preview's own pixels.
2. **Perspective values.** `points[4]`: fractions (0…1) of the source frame before turns, in the order top-left,
   top-right, bottom-right, bottom-left of the rectangle as seen; `aspect`: a fine-tune factor `t` in 0.5…2.0 (default
   1). Saved only when the four points form a convex quadrilateral with every interior angle in 20°…160° and an area of
   at least 5 % of the frame; anything else is refused and the previous composition stays.
3. **Surface aspect.** With `f35` = EXIF `FocalLengthIn35mmFormat`, the focal length in pixels is
   `f = f35 · hypot(W, H) / hypot(36, 24)` and the principal point is the frame centre; the rectangle's aspect `a0`
   follows from the four points by the whiteboard-rectification formula (Zhang and He, 2007). When that formula is
   undefined (a pair of opposite sides parallel within 0.5°, or it yields `f² ≤ 0`) or `f35` is missing, `a0` = the
   mean length of the top and bottom sides divided by the mean length of the left and right sides. Aspect `a = a0 · t`.
4. **Perspective frame.** The homography `H` maps the quadrilateral onto an axis-aligned rectangle of aspect `a` and
   the quadrilateral's area (in source pixels). The perspective frame is the bounding box of `H`(source frame),
   clipped to a box three times the rectangle's width and height centred on it, with integer size (ceiling). The
   **valid region** is `H`(source frame) inside that box. For a photo with a perspective, 10D's validation "the rect
   lies inside the rotated image" becomes "inside the valid region after straighten" (polygon containment, tolerance
   1e-6 of the long side).
5. **Order of maps.** source frame → `H` → perspective frame → quarter turns and flip → straighten → rect (10D MC-27
   unchanged after the frame). Masks follow the same `H` (MC-ND12).
6. **Default framing with a perspective**: the largest rect of the default shape centred on the rectangle's centre that
   lies in the valid region (bisection on scale to 1e-4).
7. **Fingerprint (native)** = `{frame_source: native, frame size, raw_decoder, lens_correction: on, perspective
   (canonical) or null}`; compatible iff equal. Changes:

| Change | composition `origin = default` | `origin = user` |
|---|---|---|
| Perspective set, changed or removed | default re-made in the new frame | `needs_review` (`geometry`); the proposal is the old rect's corners mapped into the new frame, boxed, then refitted (`refit_rect`) |
| Source switched Capture One → native, Capture One's stored geometry at defaults (rotation 0, keystones 0) and equal frame size | carried over, state unchanged | carried over, state unchanged |
| Source switched Capture One → native, anything else | default re-made | `needs_review` (`geometry`) |
| Re-develop with a different `raw_decoder` | default re-made | `needs_review` (`geometry`) |

8. **Perspective stays with its photo.** Copy framing, Paste framing and Apply composition to selected never carry the
   perspective, and template presets hold none. A perspective change is a saved composition change (revision + 1, one
   undo step, dirty on a published photo as 10D MC-29).

**Invariant (M-ND13).** A synthetic rectangle of known aspect, projected with a known focal length and tilt, is
recovered within 0.5 % of its aspect; the enumerated point sets are accepted or refused as §2 says; each row of §7's
table gives its single outcome; a rect outside the valid region is refused.

---

## MC-ND14 — Development source per session and photo (deepens MC-ND4)

1. **Stamping.** A new session stores `development_source` from the setting `development.source` at creation (missing →
   `capture_one` until the owner switches, ND12; **switched by N18, 2026-12-21: missing → `native`**). A photo stores the source of its session at arrival; the built-in
   Unassigned bucket has none, and each arrival there takes the setting's value at that moment (R-N13). Move and copy
   keep the photo's source.
2. **Switching a session** (a person's action): every photo of it that is not `pinned` takes the new source (framings
   per MC-ND13 §7); pinned photos keep theirs. A published photo changes source only through **Develop natively** on
   that photo or selection, which is a person's action on it (retouch, MC-ND9 §4).
3. **Native photos never call the editing provider:** no hook wait, style, render, master or colour tag in arrival,
   preview, export or publish.
4. **Capture One needed.** A Capture One photo whose render needs the editing provider while it is absent fails with
   the reason `capture_one_needed` and offers Develop natively; it is never developed natively without that action.
5. **Health** shows Capture One while some photo that is not pinned is Capture One-sourced.
6. **Retirement (10K migration step 5).** Capture roots become a list: new session folders go to the app-owned root;
   the Capture One root is still scanned at startup (05A MC-2) while a photo that is not cleared has its RAW there.

**Invariant (M-ND14).** Every enumerated row (setting × session creation, Unassigned arrival, move, copy, session
switch with pinned and unpinned photos, Develop natively) gives its single source outcome; with an editing provider
that fails every call, a native session's arrival, preview, export and publish complete and the provider receives no
call (this is M-ND7's behaviour test).

---

## MC-ND15 — The engine lane (deepens MC-ND5)

1. **One serial lane.** Requests `(photo_id, purpose, render_key)`. Purposes in strict order: `interactive` >
   `visible_preview` > `arrival_develop` > `studio_cleanup` > `output` (export and publish) > `background` (shadow
   previews, Re-develop batches, retention re-renders). Within a purpose: `visible_preview` in the active session's
   display order, all others first-in first-out by enqueue time.
2. **Latest wins** for `interactive` and `visible_preview`: a queued request is dropped when a newer one for the same
   `(photo_id, purpose)` is queued. A finished result whose render key is no longer the photo's current one is
   discarded, never shown or committed.
3. **Durable work** (`arrival_develop`, `studio_cleanup`, `output`) comes from job rows (H4), is never dropped, and
   reads the photo's current state when it starts; the generation in its payload is for logs only.
4. **Memory.** At most one full-resolution render in flight. The lane admits a request only when its estimated peak
   (pixels × bytes per pixel × buffers) keeps the engine within M-ND6's 4 GB; the output path holds at most one
   full-resolution 16-bit copy besides Core Image's render (IP11: two RGBA16 encode copies already reach 3.95 GB).
5. **Warm-up.** The lane starts at app launch on its own thread and warms the RAW engine and the Vision request; launch
   and every command proceed without waiting; requests made meanwhile queue.
6. **Never on the UI's path.** No Tauri command awaits a render; results arrive as events and `psm-img://` addresses.

**Invariant (M-ND15).** For each enumerated queue (mixed purposes and photos) the next request taken is the table's;
a superseded interactive or preview request is dropped and a stale result is never committed; durable requests are
never dropped.

---

## MC-ND16 — Camera baseline from a chart (deepens 10K §Domain model, M-ND2)

**A. Calibrate from chart.**
1. The chart is a ColorChecker Classic (24 patches). The person places its four outer corners (the four-point control),
   with patch 1 "dark skin" top-left and patch 19 "white" bottom-left as seen; patch centres come from the 4 × 6 grid by
   bilinear interpolation of the corners.
2. Each patch is sampled as the per-channel median of its central 40 % × 40 %, on the native develop in linear light
   with lens correction on, as-shot white balance, exposure 0, no baseline, no look.
3. Reference values: the chart maker's published L*a*b* (D50) for the chart edition chosen on the card (default: the
   formulation sold since November 2014), adapted to D65 with Bradford and converted to linear sRGB. The table is
   grounded in the evidence before the phase is planned (charter rule 17).
4. Fit: exposure is first scaled so patch 22 (neutral 5) matches its reference luminance; then a 3 × 3 matrix by least
   squares over the 24 patches, constrained so that the six neutral patches stay neutral (each row sums to 1 after the
   exposure scale). The optional 3D LUT is not in the first build. The tone curve stays identity until the person sets
   one.
5. Evaluation (M-ND2): ΔE2000 per patch after calibration, sampled the same way; the card shows mean and maximum and
   the result is saved as a new baseline revision only when the person confirms.

**B. Dust spots: withdrawn (owner N12).** No dust removal: the photographer keeps the sensor clean. Card D1 is
closed; the engine has no dust stage.

**Invariant (M-ND16).** A synthetic chart rendered from the reference values through a known 3 × 3 colour distortion is
recovered with mean ΔE2000 ≤ 0.5; the corner order of §A.1 is honoured for the chart in any rotation the person places
it; a photo of a camera without a baseline is developed with `baseline: null`, never another camera's.

---

## MC-ND17 — Match to reference (deepens MC-ND7; R-N9)

1. **Inputs.** `X` = the chosen reference photo rendered with the look's current revision **without** `matched`;
   `Y` = the approved rendering the person chooses, which must be of the same RAW (frames within 1 % of each other,
   else refused: "This picture is not of the same photo"). Both resized to 384 px on the long edge (the R1 method),
   sRGB-encoded values in 0…1.
2. **Model.** Per output channel, the ten terms `1, r, g, b, r², g², b², rg, rb, gb`; least squares over the pixels
   whose 3 × 3 neighbourhood varies by at most 0.1 in every channel (edges and small misalignments left out). Stored in
   the look as 30 numbers plus `fitted_on_look_rev`, the reference's `raw_hash` and the SHA-256 of `Y`'s file.
3. **Apply.** After Subject and Background (MC-ND2 step 4), on sRGB-encoded values, each channel clamped to 0…1, as one
   colour kernel in the engine. No model runs.
4. Editing other controls of the look keeps `matched`; Settings › Looks shows "Fitted on an earlier version of this
   look" until it is fitted again.

**Invariant (M-ND17).** A synthetic pair related by a known ten-term polynomial is fitted back within 1e-6 per
coefficient; applying a look with `matched` renders the same pixels whether the look was saved before or after a
relaunch.

---

## MC-SR7 — Plates: arming, the plate exposure, arrival and storage (deepens MC-SR1; R-N8)

1. **Arming.** ~~Take clean plate (Mac or phone) on a shot of the active set writes one arm `(set_id, shot_key,
   armed_at)`; `shot_key` is the type shot's container id or a rule's added-shot id (10G §11).~~ **N14:** **Retake wide
   plate** (**Take wide plate** while the set has none), in a session's three-dot menu (Mac and phone) or in Settings ›
   Studio set, writes one arm `(set_id, session_id, armed_at)` for the active set's wide plate. A new arm replaces the
   previous one. An arm ends at the first of: an exposure consumed it, 10 minutes passed, Cancel, the active session
   changed. While armed the session shows "Next shot is the wide plate…". *(Arming per shot, with a `shot_key` of
   10G §11, is anticipated with per-shot plates, 10L SR17; not in the first build.)*
2. **Which exposure.** With the direct camera adapter: the first `camera_exposures` row (10E) with `exposed_at ≥
   armed_at` while armed is marked `kind = plate` when it is recorded, and the delivery matched to it is the plate's RAW.
   With the Capture One tether (no exposure ledger): the first RAW passing MC-2's filter whose stability completes after
   `armed_at`.
3. **Not a shot.** A plate exposure is excluded from the shot count, from the current shot (10J MC-LV3), from the "Next"
   outline and from template placement (10G §4).
4. **Arrival.** The RAW is recorded in `plate_sources(canonical path, raw_hash, plate_id)` in the same transaction that
   would create its row, and **no `photos` row is created**, then or at any later scan or event (amends 05A MC-2 and
   M9). It is hashed (MC-3), copied into app storage `plates/<set_id>/<plate_id>.<ext>` (temp + rename, hash checked)
   and left where it arrived (H2).
5. **Current plate.** ~~For `(set, shot)`: the newest non-superseded `plates` row of kind `shot` (by capture time, then
   id); a new plate sets `superseded_by` on the one before. The wide plate is kind `wide`, newest per set.~~ **N14:** the
   set's current wide plate is the newest non-superseded `plates` row of kind `wide` (by capture time, then id); a new
   wide plate sets `superseded_by` on the one before. Kind `shot` is reserved for the anticipated per-shot plate (10L
   SR17): the first build never writes it.
6. **Kept.** A plate file is never removed while a `photo_cleanup` row references it.

**Invariant (M-SR8).** An armed exposure yields exactly one plate and zero `photos` rows, whatever the order of hook,
watcher and scan; the session's shot count and current shot are unchanged by it; an arm that expires or is cancelled
turns no later exposure into a plate.

---

## MC-SR8 — Registration and the plate state (deepens MC-SR2; R-N14; amended N14)

1. **Registration** of a plate to a photo runs on both analysis renditions (MC-ND12) (N14: the first build registers
   only the set's current wide plate): features outside both Subject masks dilated by 2 % of the long edge; RANSAC
   homography with a 2.0 px reprojection threshold (analysis size), 2000 iterations, seed from the two analysis keys;
   least-squares refinement on the inliers.
2. **Outcome, first match:** `unregistrable` when fewer than 40 features are found on either image (a plain white set);
   `stale` when inliers < 40, or inliers / matches < 0.5, or the inliers' RMS error > 1.0 px; else `registered` with `H`
   and the RMS. The thresholds are settings (`studio.registration.*`) with these defaults, tuned on the studio's first
   day, and are part of the clean-up decision key.
3. **Effects.** ~~`registered`: the plate method is available. `stale`: it is not, and the shot's plate state reads
   "camera moved". `unregistrable`: it is not, and nothing claims the camera moved.~~ **N14:** the outcome serves the
   wide plate's two uses only. `registered` carries the set's outline into the photo (§5) and gives the coverage past
   the edge (MC-SR13 §1). `stale` and `unregistrable` both mean "not registered": the set region is unknown (§5) and the
   coverage is 0 (so the set is continued for at most 15 % per side). Nothing claims the camera moved. *(The plate
   method's effects return with per-shot plates, 10L SR17.)*
4. **Plate state per shot** ~~(shooting view): `missing` (no current plate); else `stale` when the newest photo of that
   shot registered after the plate was taken returned `stale`; else `unchecked` when it returned `unregistrable`; else
   `present`.~~ **N14:** not in the first build (anticipated with per-shot plates). The set's wide plate is `missing` or
   `present` (with its capture time), shown in the session's three-dot menu and in Settings › Studio set.
5. **Set region.** The wide plate's outline is carried to a photo by the wide plate's registration to it. When that is
   not `registered`, set extension does not run for the photo; if the shot has set extension on and the set has a wide
   plate, the photo is marked `check` (`set_region_unknown`).

6. **Set marks (anticipated, owner N12, 10L SR16; not in the first build).** A later build may add a set's marks (guide
   lines, coloured lines) as an extra feature source for registration, preferred over loose features. The first
   build keeps registration's feature sources a list (today: one, the loose features of §1), so that source is added
   without changing §2–§5; marks then make `unregistrable` rarer, they never weaken §2's thresholds.

**Invariant (M-SR9).** A plate that is the photo warped by a known homography (up to 3 % shift and 2° rotation)
registers with RMS ≤ 0.5 px; a different scene is `stale`; a featureless white field is `unregistrable`, ~~and the plate
state never reads "camera moved" for it~~ and nothing reports "camera moved" for it (N14: no plate state per shot).

---

## MC-SR9 — Finders, acceptance and methods (deepens MC-SR3)

1. **Candidates** come from each finder in the roller kind's `finders` list except `location`: `{region (mask at
   analysis size), foot_point, confidence 0…1, finder}`.
2. **Merge.** Candidates of one kind whose regions overlap with IoU ≥ 0.3 become one: union of regions, highest
   confidence, all finders listed; the result is ordered by foot point (x, then y).
3. **Location gate** (only when the kind lists `location`): the contact points are the lowest points of each separate
   bottom segment of the Subject mask; a candidate passes when its foot point lies within the kind's
   `location.radius_px` of one. Without `location`, every candidate passes.
4. **Accepted** = passes the gate and confidence ≥ the kind's threshold (default 0.8). None accepted → `none_found` for
   rollers: no rebuild, no shift, no contact shadow (evening and set extension are their own decisions).
5. **Mark roller.** Each box the person draws is an accepted candidate of the chosen kind, confidence 1, finder `mark`,
   gate not applied; it is used only on that photo.
6. **Methods** per accepted region, in the set's order. ~~`plate` is available when the plate is `registered` (MC-SR8)
   and its registered image covers the whole region;~~ *(N14: `plate` is a reserved method id, anticipated with
   per-shot plates, 10L SR17, with this rule; the first build's order is `[surround]`, and the port keeps its optional
   plate)* `surround` is available when the floor's texture in a ring 3 % of the long edge wide around the region
   (outside the Subject mask) has a high-pass luminance standard deviation at most `studio.surround.max_texture`;
   later methods by their own rule. The first available wins and is recorded as `name@version`. None → the roller
   stays and the photo is `check` (`no_method`).

7. **Kinds of thing to remove (anticipated, owner N12, 10L SR16; not in the first build).** Finders, acceptance and
   methods work on a removable *kind* with a `role`. The first build has one role, `roller`. A later `set_mark` role
   uses the same finders (colour, shape, location, AI) and the same methods and audit, with three differences fixed now
   so the first build does not close them off: a mark has no gap, so it never causes the shift or a contact shadow; it
   is accepted only outside the Subject mask; and its region joins the zone like a roller's. Code in the first build
   carries `role` on the kind and branches the shift and shadow on `role == roller`.

**Invariant (M-SR10).** Every row of the enumerated merge, gate and threshold table gives its single accepted set; with
nothing accepted and evening and set extension off, the render is byte-identical to clean-up off; the method chosen
for each enumerated availability row is the first available in the set's order.

---

8. **Untrusted Subject mask (owner N16, 10L SR18).** A photo's mask is *untrusted* when it cannot stand for the piece
   (the rule is planned in SC3/SC4: e.g. the piece fills the frame, or the mask covers too little of it). Then: finders
   still run and accepted roller regions are still rebuilt (`surround`); the location gate (§3) is skipped; the shift and
   the contact shadow (MC-SR10 §4–§5) do not run; the audit protects only what lies outside the roller regions; Subject
   and Background layers are not applied (MC-ND8); the status gains the reason `mask_untrusted` (Check clean-up).

## MC-SR10 — Decisions and pixels; the zone; the audit; the shift and the shadow (deepens MC-SR4; R-N6)

1. **Decisions are cached.** `decision_key` = SHA-256 of canonical `{photo analysis_key, plate id and its analysis key
   or null (always null in the first build: no per-shot plates, N14), wide plate id or null, the set's roller kinds
   and their revisions, calibration revision, set revision (outline, reference white), finder and method versions,
   registration and texture thresholds, the photo's marks, effective evening (MC-SR11 §5), the shot's
   CleanupPreset}`. A decision file
   (`derived/<pk2>/<pk>/cleanup-<key12>.*`) holds: accepted regions, chosen methods, registrations, gap per foot (the
   roller region's height in pixels at that foot: the roller is its own ruler, SRS3), the shift per column, the contact
   shadow parameters, the shadow ratio field, the set outline in this photo, the zone, the status and reasons. A look
   change never changes `decision_key`.
2. **Pixels are made at every render** from the decisions, on the photo's develop with its own resolved white balance,
   exposure and develop controls, with the plate developed with **the same** values (N14: in the first build, the wide
   plate wherever its pixels fill past the edge, MC-SR13 §3); then, inside the zone only:
   rebuild regions; shift; contact shadow; evening; set extension; beyond-the-frame fill (MC-SR13). Deterministic
   (seeds from the render key).
3. **The zone** = accepted roller regions dilated by 1 % of the long edge ∪ the band under the piece from its lowest
   Subject row down by the largest gap + 1 %, across the feet's span ∪ (for evening and set extension only) the
   background outside the Subject mask dilated by 0.5 % ∪ the outside of the frame. The piece is the Subject mask
   minus the roller regions. **N17:** evening also writes the rest of the zone that is not the piece as it now stands
   (the rebuilt roller regions and the vacated strip under the feet), so no un-evened patch shows at the feet; the
   0.5 % ring around the piece stays protected.
4. **The shift (SRS2).** Each column `c` of the piece and of its near shadow (a band of the largest gap below it) moves
   down by `s(c)` = the gap interpolated linearly between the feet, rounded to whole full-resolution pixels (columns
   beyond the outer feet take the nearest foot's gap). Pixel values are copied exactly, never resampled. The strip the
   piece leaves above itself is rebuilt like a roller region.
5. **Contact shadow.** The floor in the zone is multiplied by `1 − density · g(d)` around each foot's contact point,
   `g` a Gaussian of the calibrated radius.
6. **The audit**, on the full-resolution result of the after-arrival run and of every output render: (i) every pixel
   outside the zone, the piece's old area and its shifted area equals the clean-up-off render exactly; (ii) every pixel
   of the shifted piece equals the source pixel at `(x, y − s(x))`. "Above the noise floor" of MC-SR4 is exactly zero
   here, because the clean-up writes only through the zone. A failure marks the photo `check` (`outside_zone`) and the
   clean-up-off render is used everywhere for that photo.
7. **Shadow ratio** `S` = luminance of photo ÷ ~~luminance of the registered plate~~ (analysis size, Gaussian σ = 4 px,
   clamped 0…1.2); ~~without a registered plate,~~ ÷ a second-order surface fitted to the floor outside the masks.
   **N14:** the fitted surface is the first build's only path; the wide plate is not used for `S`. Dividing by a
   registered per-shot plate returns with per-shot plates (10L SR17).

**Invariant (M-SR11).** On enumerated synthetic scenes (one roller kind, two kinds, no roller, ~~a plate, no plate~~
with and without a wide plate; N14) the audit's two checks hold on every cleaned output; a planted change outside the
zone is caught and drops the clean-up; a look change leaves the decision key and file unchanged while the cleaned
pixels follow the new exposure.

---

## MC-SR11 — Which photos are cleaned; evening; the set; published photos (deepens MC-SR4–MC-SR5, SRS7; R-N7)

1. **Applies** to a photo exactly when it is native, its classification is `main` or `unreviewed` (unreviewed photos
   are published as main photos, changelog 44), its `photo_cleanup.enabled` is true and the shot's CleanupPreset allows
   that part. Condition and Deleted photos never get clean-up, in previews or outputs. Otherwise the render key's
   `cleanup` is `"off"` (MC-ND10).
2. **Reclassification** changes the effective value and so the render key (previews re-render; outputs are re-made at
   the next run). Into `main` or `unreviewed` with no decisions for the current key → a clean-up job is queued.
3. **Jobs** are queued at arrival for every native photo not placed as Condition, on reclassification as in §2, and
   when a following photo's decision key changes (plate, calibration, roller kinds, set, evening switch).
4. **The set** is stamped on `photo_cleanup.set_id` at arrival (the active set) and never changes by itself; its
   plates, calibration and switches are the ones used.
5. **Evening (SR14).** Effective value = the photo's `even_override` when set; else, for a pinned photo, the value
   pinned at confirmation; else the set's `even_background` now. Turning the set's switch changes the decision key of
   every following photo without an override, and only theirs.
6. **Published photos (SRS7).** At confirmation (MC-ND9 §2) the photo's decision key, decision file, plate ids and
   effective evening are pinned with its recipe. A new plate, calibration, roller kind, finder, method, set outline or
   evening switch never reaches a pinned photo. The person's clean-up actions on one photo (its switch, Mark roller, its
   evening override) are actions on that photo: retouch, dirty, replacement (MC-ND9 §4). 10L's automatic clean-up is
   never a retouch.

**Invariant (M-SR12)** (deepens M-SR5). For every enumerated row (source × classification × enabled × preset part),
clean-up applies exactly as §1 says; Condition, Deleted and clean-up-off photos render byte-identical to the 10K
rendering, also after reclassification either way; an unreviewed photo in a publish is output cleaned; a studio change
leaves every pinned photo's output unchanged.

---

## MC-SR12 — "Check clean-up" and the publish warning (deepens MC-SR3–MC-SR4, SR10)

1. **Status, first match:** `check` when any reason is recorded; `applied` when a region was rebuilt, the piece
   shifted, the background evened or the set extended; else `none_found`. Photos clean-up does not apply to carry no
   status.
2. **Reasons** (closed list): `camera_moved` (~~the plate was needed and registration was `stale`~~ N14: reserved for
   the anticipated per-shot plate method, 10L SR17; never produced in the first build), `similar_colour` (an
   accepted roller region within 1 % of the long edge of a piece part whose hue is within 15° of it, both saturations
   ≥ 0.2), `outside_zone` (MC-SR10 §6), `no_method` (MC-SR9 §6), `set_region_unknown` (MC-SR8 §5).
3. **Publishing** is never blocked by it (SR10). The confirmation lists the photos marked Check clean-up by name with
   their reasons, and that line is part of the frozen confirmation text (07A MC-10).

**Invariant (M-SR13).** Each enumerated combination of results gives its single status and reason set; a publish whose
photos include a `check` one confirms, uploads it as shown and its frozen confirmation names it.

---

## MC-SR13 — Framing beyond the edge (deepens MC-SR6b, amends 10D MC-27 validation; R-N10, R-N11)

1. **Allowance per side** (fractions of the turned frame): 0, unless clean-up applies to the photo (MC-SR11 §1), the
   shot's `CleanupPreset.margins` names that side, and the photo has no perspective. Then allowance = min(margin,
   max(coverage, 0.15)), where coverage is how far the registered wide plate reaches past the frame on that side (0 when
   not registered) and margins are at most 0.5.
2. **Validation** (`validate` in `crates/core/src/mechanisms/composition.rs`) takes the allowance: each edge of the rect
   may lie up to its side's allowance outside 0…1; the straighten check uses the extended rectangle. With zero
   allowance it is exactly today's rule; `composition_cases.json` keeps its rows and gains the extended ones (shared
   with both editors).
3. **Pixels.** The pixel rule is unchanged and may give a negative `left` or `top`; the renderer cuts from the source
   frame extended by the allowance (mapped back through turns, flip and straighten), filled by MC-SR10 §2. The original
   frame's pixels are unchanged.
4. **Losing the allowance.** When a saved rect needs more than the current allowance (reclassified to Condition,
   clean-up switched off, margins reduced, the wide plate no longer registered, a perspective added), the composition
   becomes `needs_review` (reason `frame`): export and publish refuse it until it is re-framed (10D). It is never
   clamped silently.

**Invariant (M-SR14).** Every enumerated validation row is accepted or refused as §1–§2 say; a reclassification to
Condition of a photo framed beyond the edge makes it `needs_review`, and no Condition output ever contains extended
pixels.
- **N12 (2026-12-19, owner).** No dust removal: the photographer keeps the sensor clean (ND14 withdrawn; card D1
  closed). Set marks anticipated: guide lines or coloured lines for aligning and straightening, later used by
  registration and removed like rollers (10L SR16; 10M MC-SR8 §6, MC-SR9 §7). Resolutions R-N1…R-N15 still await
  the owner's approval.
- **N13 (2026-12-19, owner).** "Yes, I approve them": resolutions R-N1…R-N15 ratified (R52). Planning next.
- **N14 (2026-12-20, owner).** "Yes": no clean plate per template shot in the first build; one wide plate per set,
  re-taken from a session's three-dot menu or Settings › Studio set; rollers removed from the surrounding floor on
  every shot (10L SR17). Struck through and marked anticipated: per-shot arming and the current plate per shot (MC-SR7
  §1, §5), the plate state per shot and the plate method's registration effects (MC-SR8 §3–§4), the `plate` method
  (MC-SR9 §6), the plate branch of the shadow ratio (MC-SR10 §7), the `camera_moved` reason (MC-SR12 §2). Kept: the
  wide plate, its registration for the set's outline and past the edge (MC-SR8 §5, MC-SR13), the method port with its
  optional plate, `plates.kind` with `shot` reserved. Ledger wording of M-SR9 adjusted in 14; R53. Card OD-1 closed.
- **N15 (2026-12-20, owner).** Colour-editor ranges can turn a colour's hue (`shift` −180…180, beside `hue`,
  `saturation`, `lightness`); Subject and Background also carry colour balance and the colour editor (MC-ND8 §2;
  answers NE7 projection cards 1 and 2; R54).
- **N16 (2026-12-20, owner).** Rollers removed in any scene; the untrusted-mask rule MC-SR9 §8 (R55).
