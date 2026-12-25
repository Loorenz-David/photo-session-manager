# 02 — Architecture: layers, crates, flows, persistence, events, frontend

Authorities: book `11_architecture_and_packaging.md` (layers), master plan §6 (names), the code.

## Native development (NE1–NE18; NE20: native by default, Capture One out of the path, see §Runtime flows › Capture One out of the path)

`core/domain/develop.rs` holds photographic recipe values. A look, session, and photo each hold
global, Subject, and Background controls; absent controls inherit, while an explicit default is
held. `core/mechanisms/develop.rs` registers the controls, merges those three layers, resolves
every control, writes canonical JSON bytes, and hashes them. The resolved recipe includes the
matching camera baseline, engine identity, and analysis key. Look names and revision identifiers
are excluded from the hash.

`infra/sqlite/ensure.rs` installs `looks`, `look_revisions`, `camera_baselines`, and
`session_develop`; `infra/sqlite/develop.rs` implements the `DevelopStore` port. `LooksService`
validates writes. Changes insert a new numbered revision; an older revision is never rewritten.
The photo's own layer, render engine, and UI arrive in later phases. The existing Capture One
workflow continues to serve photos until the native source phase.

**The engine seam and the lane (NE2; book `10M` MC-ND15, MC-ND11, MC-ND10 §1, MC-ND12 §2).**
`core/ports/develop.rs` holds the ports every native pixel crosses: `DevelopEngine` (`identity`,
`warm_up`, `raw_info`, `develop` → a linear frame, `finish` → the purpose's pixels), `Analysis`
(rendition, Subject mask), `DevelopLane` (`request`, `render_now`, `pump`) and `NoEngine` (every
call fails `engine_unavailable`). A request is built from a `RenderSpec` alone (RAW location,
resolved recipe, clean-up ref, render purpose; no photo id), so equal render keys give equal
requests. `mechanisms/develop.rs` adds `render_key`, `analysis_key` and
`engine_identity_canonical`; `mechanisms/engine_lane.rs` holds `LaneQueue` (strict order
interactive → visible preview (display order) → arrival → studio clean-up → output →
background, FIFO within a purpose; latest wins for interactive and visible preview; durable
requests never dropped) and the memory admission (`estimate_peak_bytes`, `admits`, 4 GB).
`integrations/develop/` is the **`DevelopRuntime`**: one per process, created in
`open_with_adapter_bind` and carried in `Lanes` (so a settings rebuild keeps the bound, warm
engine; each build hands it its store and Health through `bind`). One lane thread, started at
launch when `run_startup`, warms the engine first while launch goes on; requests made meanwhile
queue. **Durable work is job rows** of kinds `develop_native`, `analyse_native`,
`studio_cleanup` (payload `{photo_id, lane_purpose, gen}`): only the runtime claims them (the
App's general runner excludes all three); each due `develop_native` row becomes a durable lane
request whose spec is read when it starts, and the row is `done`/`retry` from its result. The
`analyse_native` prefetches the one Subject mask on the lane before the render. A render needing
Subject or Background reads that stored mask and makes it on the lane if absent. `studio_cleanup`
registers the photo to the wide plate (SC2) and makes its clean-up decisions (SC4, §Studio clean-up). At `set_engine` and each `bind` the runtime
compares the engine's `os_build` with `settings`' `engine.os_build` (Health `macos_update`
when it changed) and sets Health `engine` while no engine is bound. In tests `TestApp` binds
`FakeDevelopEngine`/`FakeAnalysis` (`testkit/src/fake_develop.rs`, scenes from
`SyntheticScene`) and `tick` drains the lane (`TestDevelop::pump` steps it); with a lane thread
started `pump` is a no-op.

**The Apple engine (NE3; book `10K` NS1, `10M` MC-ND11, MC-ND12 §1, §3).** `crates/apple-engine` implements
both ports on Apple's frameworks: `raw.rs` builds one `CIRAWFilter` per develop with the decoder pinned to
`RAW_DECODER` (`"8"`), lens correction on, every float property set explicitly (scene-linear: boost, shadow
boost, local tone map, contrast, EDR all 0), exposure, white balance (absent = as shot) and the detail amounts
from the recipe (`params.rs`, pure), the camera baseline's matrix on the filter's linear-space hook
(`apply_linear_chain` is the same chain on a frame); one geometry per purpose (preview 2560 on the long edge,
output full size, never in bands). The linear frame is half-float extended linear sRGB. NE7's
`tonal.rs` builds the baseline tone curve and the fixed global → Subject / Background → sharpening
stack as one Core Image graph on the shared context (the matched transform follows in `raw::finish`,
then one render, no CPU pixel loop); local layers blend through a bilinearly sampled Subject mask,
Background its complement. Every step is a Metal colour kernel in `kernels/adjustments.metal`, compiled
at run time by `kernels.rs`, **one function per Metal string** (Core Image runs the first function of
a multi-function string for every kernel it returns). `DerivedFiles` stores one 8-bit
PNG under `derived/<pk2>/<pk>/mask-subject-<key12>.png`; absent pinned files are rebuilt at
launch and reported as Health `derived`. `finish` encodes sRGB 8-bit (preview) or 16-bit (output).
`context.rs` holds the one `CIContext`
(working space extended linear sRGB, format `RGBAh`), made lazily. `vision.rs`: the analysis rendition and the
Subject mask (`VNGenerateForegroundInstanceMaskRequest` revision 1, soft 8-bit, nothing found → zeros). The
identity is `{adapter: DEVELOP_ENGINE_VERSION, raw_decoder, vision, os_build}`; `lib.rs`'s doc comment lists
everything `DEVELOP_ENGINE_VERSION` fixes. **PC-6:** the adapter returns pixels and never writes a product
file. The desktop app's `run()` calls `bind_platform_engine(&app.develop)` after `App::open` (the lane is
already started and re-warms on `set_engine`); on an error it keeps `NoEngine`.

**The develop row and shadow previews (NE4; book `10K` migration step 1, `10M` MC-ND9 §4, MC-ND10 §1–§2, §4,
MC-ND15 §3; master plan PC-1, PC-2).** Every photo has a **`photo_develop`** row (`ensure_develop_tables`), written
in the transaction that creates the photo row by all four creation paths: `arrival_insert` (arrival, import,
quick pictures), `photo_insert_or_get`, `StoreTx::copy_photo` (the copy takes the original's `source`) and
`bring_back` (`sqlite/develop.rs::insert_photo_develop`, which also resets a leftover row under a reused id); a
photo made earlier gets it on first read (`DevelopStore::photo_develop_or_create`: `pinned` when a confirmed
publish run's frozen main/condition list holds it, else `following`). **`DevelopService`**
(`core/services/develop.rs`, one per App build, `App.develop_service`) resolves a photo with its camera's newest
baseline, its session's newest layer, its look (NE6, below) and the current engine (through
`DevelopRuntime::engine()`, which follows `set_engine`); the engine's `raw_info` is cached on the row
(`raw_info` column); a changed render key (a first resolve counts) stores the recipe with `adjusted_gen += 1`
and, while `development.shadow_previews` is on, one `develop_native` job row at lane purpose `background` in
the same transaction. A pinned row is left alone. **The shadow path:** when the switch is on and an engine is
bound, the arrival transaction also writes one `develop_native` row (`ArrivalService::with_develop`). Each App
build installs the real hooks on the runtime (`develop::shadow_hooks`): the source (`shadow_start`) reads the
photo when the row starts (switch off or photo gone → done without an engine call; RAW hash not computed yet →
retried with `hash_pending`; else resolve and render the stored recipe at preview purpose), the runtime keeps
the rendered key and the row's `adjusted_gen` (`JobStep`) and hands both to the sink (`shadow_finished`), which
writes files only while that key is still the row's: **`native-<uid12>-<render12>.jpg`** and
**`native-<uid12>-<render12>-thumb.jpg`** in `previews/<pk2>/<pk>/` (`media_store.rs::NativePreviewFiles`,
temp + rename, 640 px thumbnail, JPEG quality 90), then commits the paths and `rendered_gen = max(rendered_gen,
g)`, deletes the row's previous files when their names differ (never another row's), and emits
**`DevelopChanged { photo_id }`** (Tauri `develop_changed`). `EngineUnavailable` ends a row `failed`; other
errors retry by backoff. The missing-file check (`check_missing_previews`) runs when a build installs its hooks
with an engine bound and at every `set_engine`: a row whose preview or thumbnail file is missing (not pinned,
RAW present, session not cleared, no row waiting) is queued again. A simple settings save of `development`
(`SettingsSetContext::prepare` never rebuilds for it) sets the switch on the service. Shadow previews never feed
an output, export, research copy or the phone; nothing shows them before NE5. `TestApp` keeps the real hooks;
NE2's lane rows opt in to a stand-in (`TestDevelop::use_stand_in`).

**The comparison view (NE5; book `10K` §Design 3, §What the photographer gets 7; `10M` MC-ND10 §2, §4).** The
read **`develop_get(photo_id)`** (`commands/develop.rs`, thin over `DevelopService::view`) answers the photo's own
`source`, Capture One's Adjusted preview path, and the native preview path with its `render12` **only while
current** (`rendered_gen = adjusted_gen` and the file recorded; otherwise `stale = true` and no native path, so an
old native image is never offered). Window side: `services/develop.ts` (`developGet` READ, `onDevelopChanged`
EVENT), key **`qk.develop(photoId)`**, `reads.develop`; the bridge invalidates exactly that key on
`develop_changed`. **The shown source is window state** (`useWorkspaceState.ts`: one module value, `'own'` until a
tag is clicked, then `'native'` / `'capture_one'`; kept while the window lives, never stored, never sent to the
Mac: no command exists for it). `useShownRendering(photo)` gives the photo as Adjusted shows it (its
`adjusted_preview_path` replaced by the chosen rendering when the photo has it, else its own) and the tag;
`Stage` (stage image and `TogglePill`) and `ComposeMode` (editor picture, loupe, `EditorToolbar`) use it. The tag
(`SourceTagView`, `.source-tag`) reads the rendering shown; it is a button ("Show the native rendering" / "Show
the Capture One rendering") only when both renderings exist, plain text otherwise, dimmed while Original is shown.
The grid's thumbnails, export, publish and the phone keep each photo's own source.

**Following and pinning (NE6; book `10M` MC-ND9 §1–§4, §6, MC-ND11; `10K` ND13, ND15, R-N2).** **The look is
stamped at placement:** `place_arrival` gives the arrived photo its shot's look (`Presets.look` on the container,
or a property rule's `ShotChange.look`), else `development.main_look`; a photo placed as Condition gets
`development.condition_look`. Every other new photo row gets the main look at creation (`DevelopStore::
set_new_photo_look`, set from settings on `DevelopService::set_settings`). Reclassifying never changes a look;
Back to template re-stamps the photos it re-applies, inside its own step (`DevelopHook::pick_look_in`). **Three
states** (`photo_develop.pin_state`): `following` (the look's, baseline's and session's newest revisions),
`look_pinned` (a person wrote the photo layer: the look revision is kept, baseline and session still follow) and
`pinned` (publish confirmation of the frozen main/condition lists, `DevelopService::pin_for_confirmation` inside
`PublishService::confirm`'s transaction, no engine call; export never pins). `mechanisms/develop.rs::
next_pin_state` is the one table of what an event (person writes / Back to look / confirmation / Re-develop) does
to state, mark, overrides and the four pins; `reaches` says which state a new revision reaches (look → following;
baseline, session → following and look_pinned; an engine identity change alone → nobody); `counters_for` which
counters move (`adjusted_gen` on every hash change; `retouch_gen` and the session's `change_seq` only for a
person's change on a native photo, PC-2). **Person actions** (`write_photo_layer`, `back_to_look`, `set_look`,
`redevelop_one`, `copy_develop`) each run one transaction under the History lock and record one
`StepKind::Develop` holding the row's state before and after (recipe, hash, keys), so undo and redo restore it
exactly without an engine call. **Propagation:** `DevelopService::{save_look, put_baseline, set_session_layer}`
save through `LooksService`, then re-resolve each reached photo in its own transaction (`develop_rows_in`);
a failure is logged and never fails the save. A pinned photo renders from its stored recipe and re-resolves only
on its pins. A copy keeps the original's look, overrides and mark (`look_pinned` with the original's look
revision when by hand, else `following`; never pinned) and queues a native preview while shadow previews are on.
`develop_get` (`view`) no longer creates a row.

**The Look section's actions and interactive renders (NE8; book `10K` §What the photographer gets 2, NS7,
§Design 2; `10M` MC-ND9 §2, MC-ND10 §2, MC-ND15 §2, §6; 05A MC-30).** `commands/develop.rs` adds thin commands, each
one call into `DevelopService` inside `spawn_blocking`: `develop_controls` (the `CONTROLS` registry: id, unit,
range, default; READ `qk.developControls()`), `develop_adjust(photo_id, layer, changes, gesture_id)`,
`develop_back_to_look(photo_ids)`, `develop_set_look(photo_ids, look_id)`, `develop_copy_to(photo_id, photo_ids)`,
`develop_save_as_look(photo_id, name)`, `develop_session_layer_set(session_id, changes)` (ACTION; each answers the
new `DevelopView`s). **`changes`** maps a control id to its value in the control's unit, or `null` = the layer no
longer holds it; out of range → `control_out_of_range`, nothing stored. `DevelopView` now also carries the look
(`id`, `name`, `origin` = `template_shot` (with the shot's name) / `settings_main` / `settings_condition` /
`picked`, derived when read from the photo's template slot and Settings' looks), `by_hand`, `pin_state` and, per
layer, each control's resolved value and `held_by_photo`. **Undo:** writes with the same `gesture_id` on the same
photo and layer join one `StepKind::Develop` (`history.rs::coalesce_develop`, its `before` the first write's); an
action on several photos (Copy to selected, Back to look or the picker on a selection) is one
`StepKind::DevelopBatch`, all or none. Copy to selected copies the layer and `look_id` (never clean-up marks);
Save as look creates a look holding the photo's look revision plus its own layer (session layer and baseline
excluded), then sets the photo to it with an empty layer. **Interactive renders never cross the bridge as bytes:**
`develop_interactive(photo_id, layer, changes)` (generic over the runtime; it takes the calling `Webview`'s label)
calls `integrations/develop/interactive.rs::request`: `DevelopService::interactive_spec` computes, without storing,
the recipe `develop_adjust` would store, the lane gets it at purpose `interactive` and the command answers at once
with `{url, render12}`. When the render finishes and is still the photo's newest interactive request (the lane's
latest-wins and `is_current`), its JPEG (quality 85) goes into **`ImageCache`** (in memory, the newest 8 per window)
and **`DevelopRendered { photo_id, render12, url }`** is emitted (Tauri `develop_rendered`, EVENT; written to the
editor's picture, never a query). The **`psm-img`** scheme (`lib.rs::psm_img_response`, registered in `run()`)
answers `psm-img://photo/<photo_id>/<render12>` from the requesting window's cache (`image/jpeg`,
`Cache-Control: immutable`), 404 otherwise. `LooksChanged` (`looks_changed`) follows Save as look. The app has no
content security policy (`tauri.conf.json` `csp: null`), so the scheme needs no entry there.

**The Look section in the editor (NE9; book `10K` §Design 1–2, §What the photographer gets 2, NS7; PC-2).** The
editor's Tools panel (`features/compose/ToolsPanel.tsx`) has a second section, **Look**, after Composition; it starts
folded (`useToolsPanelState.ts` `FOLDED_BY_DEFAULT`; `tools.sections` remembers it as before) and its header shows the
photo's look name and, when `by_hand`, an amber dot ("This photo has its own changes"). Open (`LookSection.tsx`): the
look picker (`develop_set_look`) and where the look came from (from the template's shot, Settings' main or condition
look, chosen for this photo), then the disclosure **Adjust this photo…** (closed by default, remembered per window,
never stored; `AdjustPanel.tsx`): Global | Subject | Background, Light (Exposure, Contrast, Highlights, Shadows), Colour
(Temperature, Tint, Saturation), then Back to look · Copy to N selected · Save as look…. The registry
(`develop_controls`) gives every range. **A slider (`AdjustSlider.tsx`)** sends `develop_interactive` while dragged
through `useDevelop.ts::throttleLatest` (one in flight, the newest value wins) and one `develop_adjust` on release with
the drag's `gestureId()` (one undo step); arrow keys step one unit (a key-repeat run is one gesture, saved on key-up);
a typed value saves on Enter; double-click or the reset mark sends `null` (not held). **The live picture:** the window
bridge writes `develop_rendered` into `features/compose/editorPicture.ts` (`pictureRendered`), which keeps it only for
the photo the editor has open (`setEditorPhoto`); `editorPicture` then draws that `psm-img://` URL until the develop
view reports a current preview with the same `render12`. While a change leaves the native preview stale the editor
stays on Native (`useNativeShown`) and keeps drawing the last native file. A Capture One photo is adjusted through its
shadow recipe only while the tag shows Native; otherwise the section reads "Adjustments apply to the native rendering"
with **Show Native** (the tag's switch). Until NE10's `looks_list`, the picker lists only the photo's own look.

**Looks commands and Match to reference (NE10; book `10K` §Design 4, MC-ND7; `10M` MC-ND8 §1, §4, MC-ND9 §1,
MC-ND17).** `commands/looks.rs` holds Settings › Looks' commands, each one call into `DevelopService` (which reads
through `LooksService`): READ **`looks_list`** (every look not removed: newest revision, `matched` state `none` /
`fitted` / `fitted_on_earlier_version`, `where_used` = places `{kind: template_shot | rule_shot | settings, label}`
("Chair · Front", "Chair · <rule> · Front", "Settings: main look") and `photos`, the count naming it, and the
reference photo id), **`look_get(id)`** and **`baselines_list`**; ACTION `look_create(name, from)`, `look_rename` (no
revision), `look_save(id, layer, changes)` (a new revision keeping `matched` and its fit record; the following photos
re-resolve), `look_duplicate` ("<name> copy", revision 1, layers and `matched`), `look_remove` (`look_in_use` while a
template shot, a rule, Settings or any photo names it; else `looks.removed_at`, revisions kept), `look_set_reference`,
`look_match(id, approved_path)`, `look_clear_match`. Every write emits **`LooksChanged`**; the bridge invalidates
`qk.looks()` and every kept `qk.look(id)` (`services/looks.ts`: three READs, the rest ACTION). **`look_get`** asks the
lane for the reference photo's **Before** (camera baseline only) and **After** (the look's newest revision, `matched`
included) at `visible_preview`, both durable (so the second does not replace the first), answered at once with their
`psm-img://` addresses; each lands in the window's `ImageCache` and is announced by `develop_rendered` (as NE8's
interactive renders). **Match** (`mechanisms/match_look.rs`): `X` = the reference with the look's layers **without**
`matched` (`DevelopService::look_match_spec`, rendered by `render_now`), `Y` = the chosen file decoded by
`psm_infra::imaging::read_approved` (any format `image` reads, with its SHA-256); frames whose proportions differ by
more than 1 % → `not_same_photo`; both resized (area average) to 384 px on the long edge; `fit_matched` = ten-term
least squares per channel over the pixels flat (3 × 3 range ≤ 0.1) in **both** pictures (Gaussian elimination in
`f64`; fewer than 30 usable pixels → `invalid_data`). The new revision stores the 30 numbers; its `matched` column then
holds `{coefficients, fit: {fitted_on_look_rev, raw_hash, approved_sha256}}` (a bare array when no fit is recorded;
`DevelopStore::look_fit`). **The template commands** carry a shot's look: `presets.look` on every container DTO
(absent = Settings' main look) and `template_container_look_set`, `template_rule_shot_look_set(rule, container,
inherit, look_id)`, `template_rule_added_shot_look_set`; **`settings_set`** takes `development` (`source`,
`shadow_previews`, `main_look`, `condition_look`) and `settings_get` shows it. A look id named by Settings or a
template shot must exist and not be removed (`invalid_data`).

**Settings › Looks and the template look field (NE11; book `10K` §Design 4, §The adjustment set; `08E` kit).** The
category `looks` (after Shooting templates in `categories.tsx`) is a kit page of its own (`SettingsPage` hides the
old pages' slot while it shows, as Manager). `features/settings/looks/`: **`LooksPage`** (the two default-look selects,
`settings_set({development: {main_look | condition_look}})`; the list; the selected look's editor), **`LooksList`**
(where-used line from `where_used`, New look / Duplicate / Rename / Remove; Remove disabled with "Still used" while a
place or a photo names the look), **`LookEditor`** (Global | Subject | Background; Light, Colour, Detail, Lens; every
registry control once per layer, the whole-photo controls — vibrance, sharpening, noise, moiré — shown disabled on
Subject / Background; NE9's `AdjustSlider` re-used with its `onSave` / `live` props so a release is one `look_save`),
**`CurveEditor`** (`movePoint`: x strictly increasing, ≤ 5 points, 0…1000), **`ColourBalance`** (per zone a hue and an
amount → the registry's `[r, g, b]`), **`ColourRanges`** (a list of `{hue, shift, saturation, lightness}`),
**`LookPreview`** (Before / After = `look_get`'s two addresses; Change reference photo… lists the active session's
photos), **`MatchDialog`** (file picker → `look_match`; `not_same_photo` keeps the dialog open with its sentence),
**`BaselineCard`** (read-only rows of `baselines_list`). A write's answer is written into `qk.looks()` at once
(`useLooks.ts` `lookAnswered`); `looks_changed` then reads the list again. The editor's Look section shows
"Colour ranges, curves, detail ›" (`AdjustPanel`'s `onMore`), which opens Settings on Looks with the photo's look
selected (`openLookInSettings`). `TemplatesSection` gains a **Look** select on each shot ("Settings' main look" + the
looks → `template_container_look_set`), on a set's type shot ("Unchanged" + the same → `template_rule_shot_look_set`
with `inherit`) and on an added shot (`template_rule_added_shot_look_set`).
**Native development: sources per session and photo (NE12; book `10M` MC-ND14, MC-ND13 §1 and §7).** A session
has `sessions.development_source` (`capture_one` / `native`; the column default `capture_one` is never read for the
built-in Unassigned session). `StoreTx::insert_session` stamps it from the store's held value
(`SqliteStore::set_new_session_source`, set by `DevelopService::set_settings` from `development.source`), so
`SessionService::create` and `ItemsService::create_local` both stamp in the creating transaction. A photo's
`photo_develop.source` is its session's at `insert_photo_develop` (Unassigned: the setting's at that moment; a copy
keeps the original's). **A native photo never touches Capture One:** `arrival_insert` queues `analyse_native` +
`develop_native` at `arrival_develop` (whatever `shadow_previews` says) and no `render_preview` when the RAW has no
Capture One-sourced photo; `ArrivalService::accept` skips the follow (`photo_arrived`); `enqueue_mirror_tag` returns
early for it (one guard for arrival, review, undo, keep-published); every per-RAW Capture One path in `store.rs`
(`complete_preview`, `adopt_frame_tx`, `adjusted_event`, `raw_preview_state`, `preview_states_where`,
`set_missing_preview_paths`, `ensure_initial_generation`) acts on Capture One-sourced rows only. The photo read model
(`PHOTO_COLUMNS`) serves `photo_develop.preview_path` / `thumbnail_path` as a native photo's Adjusted preview and
thumbnail; `photos.adjusted_preview_path` stays Capture One's file (`develop_get.capture_one_preview`). **The native
frame:** `DevelopService::shadow_start` adopts the engine's `raw_info` size at the photo's develop start
(`Store::adopt_native_frame`): `frame_source = native`, fingerprint `native: {rawDecoder, lensCorrection}`; a
composition without a frame is completed as at arrival (pending template zoom/position), one on Capture One's frame
follows MC-ND13 §7 through `mechanisms/composition.rs::source_switch_outcome` (`Carried` / `DefaultRemade` /
`NeedsReview(geometry)`; the frame comparison is the one function `switch_frames_equal`, literal equality until the
owner's Card 1 answer); native → Capture One applies the same rows on Capture One's first preview. **Switching:**
`DevelopService::set_session_source` (`session_source_set`) switches the session's unpinned photos (Unassigned
refused); `develop_natively` switches chosen photos, pinned ones included, as a person's action (`retouch_gen` raised to
the RAW's then +1, `change_seq` +1); both queue the develop at `background`; to Capture One a photo gets a
`render_preview` and its mirror tag. **Capture One absent:** an export run waiting `Unavailable` for 10 minutes fails
with `capture_one_needed` (`ExportProgress.reason`; publish maps it to `Error::CaptureOneNeeded`). **Native outputs
(NE13):** a native photo's output is rendered from its RAW, never from a master: the export target is marked native
at the run's start (`ExportService::begin_native_target` → `DevelopService::output_start`, the photo's current
resolved recipe and its output render key `render_key(resolved_hash, "off", Output)`), the `render_output` job takes
the `native` branch (`integrations/src/develop/render.rs::NativeOutputs`: `DevelopLane::render_now` at purpose
`output`, then `imaging::render::render_frame`, the same MC-28 steps 2–8 as `render_output` on a master), and the file
is cached at `outputs/<pk2>/<pk>/<uid12>-<slot>-h<render12>-r<rev>-<format_key>.jpg`
(`media_store.rs::native_output_name`, `OutputStore::native_path`) with the engine identity in a
`<output>.engine.json` beside it (copied into the manifest entry's `engine`). The same state is copied, never rendered
again; a changed state has a new name, so a stale file is never exported. `prepare_masters` skips native photos; the
one generation reader is `DevelopService::generations` (via `ExportService::generations`; publish's staleness reads
it). Derived files (`derived/`, NE7's masks) are the storage kind `Derived`, cleared by the budget only
(`budget_derived`, before `budget_master`); a pinned photo's mask is kept. **Health** hides the
Capture One codes (`health.rs::CAPTURE_ONE_CODES`, `document*`) at report time while `development.source` is native and
no unpinned Capture One photo exists (`DevelopService::capture_one_shown`, installed with `set_capture_one_shown`).

**Four-point perspective (NE16; book `10M` MC-ND13).** A native photo's `Composition.perspective` holds four
points (fractions of the source frame before turns: top-left, top-right, bottom-right, bottom-left) and an aspect fine
tune; `compositions.perspective` stores its canonical nine-number JSON array, which is also the native fingerprint's
`perspective`. `core/mechanisms/perspective.rs` is the arithmetic, all in source pixels: `validate_points` (convex,
angles 20°…160°, area ≥ 5 %), `surface_aspect` (Zhang and He's whiteboard formula with `f` from the EXIF `f35`, else
the side ratio), `homography`, `perspective_frame` (the quadrilateral mapped onto an area-preserving rectangle; the frame
is the box of `H`(source frame) clipped to 3× the rectangle; the valid region is `H`(source frame) inside it),
`rect_in_valid_region`, `default_rect_in` (largest default shape about the rectangle's centre) and `map_rect_corners`
(a hand framing's proposal). **Order of maps:** source → `H` → perspective frame → turns/flip → straighten → rect; with
a perspective the stored `frame` is the perspective frame and `validate_in` / `refit_rect_in` check against the valid
region. `CompositionService::set_perspective` / `clear_perspective` (commands `perspective_set` / `perspective_clear`)
save a new frame, fingerprint and rect as one revision and one undo step (`CompositionChange.before_full/after_full`;
`StoreTx::save_perspective_composition`, which counts the session change so a published session turns dirty): a
default framing is made again, a hand framing becomes `needs_review` (`geometry`) with the mapped, boxed, refitted
proposal. Only native photos take one (else `invalid_value`); copy / paste / apply framing never carry it.
**Outputs only are warped:** `NativeOutputs::warp_of` gives `FinishRequest.warp` (`H`, the frame's size) through
`DevelopLane::render_now_warp`; the engine warps image and Subject mask with the same `H` before the tonal stack (Apple:
Core Image's perspective transform, bilinear, `warp.rs`, `DEVELOP_ENGINE_VERSION` 3; fake: inverse nearest-neighbour)
and `render_frame` frames the result. Previews, the analysis rendition and masks stay in the source frame, so the
analysis key and mask files never change with a perspective (the editors draw the warp themselves, NE17).

**Perspective in the editors (NE17; book `10K` §Design 1).** The editors draw the perspective themselves from the shared
case-file arithmetic: `features/compose/perspective.ts` is the TS twin of `perspective.rs` (proven on the same
`perspective_cases.json`) plus `drawnPerspective` — the map from source fractions onto the composition's stored
perspective frame, which needs neither the source size nor the focal length (they set only the frame's size, which the
composition carries; the editor's map is the Mac's to within the frame's ceiling, so framing is held
`REGION_INSET_PX` = 2 px inside the valid region). Every picture of a photo with a perspective (stage, loupe, grid tile,
stage view, page view, output and Split previews, the phone's composed picture and reframe editor) wraps its turned
`<img>` in `PerspectiveLayer` (`ComposedPicture.tsx`): a layer over the turned frame's box whose `matrix3d`
(`layerTransform` = turn · warp · turn⁻¹) is written from its measured size (a `ResizeObserver` keeps it right during
zooms); no layer, no change in markup. Placing lives in `ComposeMode`: K or Composition's **Perspective · 4 points**
(`PerspectiveRow`, last row; off for a Capture One photo) opens `PerspectivePlace` over the stage (the un-warped source
picture and the reusable `FourPointHandles`; arrows move the focused handle, `useComposeKeys`' `placing` route); Apply
sends the points ordered as seen (`orderAsSeen`) to `perspective_set`, Clear `perspective_clear`, Escape or K leaves.
The machine (`machine.ts`) keeps the valid region: drags, wheel, pinch and trims are held at its edge
(`holdInRegion`), control changes and Paste shrink into it; an answer with another perspective is adopted like a new
frame (a `needs_review` proposal shows with the Re-frame notice, worded for a native photo). The phone (`reframe.ts`)
does the same with `PhoneComposition.perspective`, and offers no way to place points (10K ND10).

**Camera baseline from a chart (NE18; book `10M` MC-ND16 §A).** The arithmetic is `core/mechanisms/chart.rs`:
`REFERENCE_LAB_D50` (the ColorChecker Classic 24, November 2014 formulation, copied from the evidence file
`docs/intention/evidence/native_develop_r0_r1.md` §ColorChecker reference — the only source of those numbers; edition
`"2014"`), `reference_linear_srgb` (Lab D50 → Bradford → D65 → linear sRGB), `patch_centres` (bilinear over the 4 × 6
grid from the **outer corners of the 24-patch area**, placed patch 1, 6, 24, 19 as seen), `sample_patches` (per-channel
median of each cell's central `(u, v) ∈ [0.3, 0.7]²`, both `LinearPixels` kinds, never clipped), `fit_matrix` (exposure
scale from patch 22's luminance, then least squares with each row summing to 1), `evaluate` and `delta_e2000` (checked on
`chart_cases.json`, Sharma–Wu–Dalal's 34 pairs). `DevelopService::chart_measure(photo, corners, edition, lane)` refuses an
unknown edition or an `UNKNOWN` camera (`invalid_data`) and corners that fail `validate_points` (`perspective_invalid`),
then develops the photo neutrally (preview size, exposure 0, as-shot white balance, no baseline, no look or layer) through
`DevelopLane::develop_now` (the engine's `develop` alone, under the lane's serial lock and memory admission) and holds the
result in memory under an opaque token (one per process; a new measure replaces it). `chart_confirm(token)` consumes it
and calls `DevelopService::put_baseline` (a new `camera_baselines` revision: matrix, edition, ΔE mean and max; the photos
it reaches re-resolve, `readiness_changed` when a pass flips), then emits `looks_changed`. Commands `chart_measure` /
`chart_confirm` (`commands/looks.rs`; the measure awaits the lane as `look_match` does); TS `chartMeasure` /
`chartConfirm` in `services/looks.ts`. NE19: the result also carries, per patch, the reference and the measured colour
after calibration (`corrected`, linear sRGB; the dialog encodes them to sRGB for its swatches), and a baseline carries
its `created_at` (the card's "Calibrated <date>"; never part of a recipe). The card (`BaselineCard`) and its dialog
(`ChartDialog`, `ChartPatches`, the NE17 `FourPointHandles`) live in `features/settings/looks/`; a confirmed baseline is
written into the window's `qk.baselines()` answer (the bridge's `looks_changed` does not re-read it). The fake's `SyntheticScene::chart` paints
the reference through a distortion as 8-bit sRGB.

**Native readiness and Re-develop (NE14).** `develop_measures` keeps the newest 5,000 render observations of each kind (so interactive renders never push a failure or an arrival out): the
first committed native preview of each photo (including a shadow preview) records photo creation to commit;
the engine lane records interactive render time, and the output path records RAW render through file encode and commit; a native job that exhausts eight render attempts
records one failure and Health names its RAW file. `ReadinessService` reads those observations, the newest
baseline of the most recent photo's camera, and the photographer's comparison mark. Its report gives M-ND1
through M-ND4 and `ready`; changes in a pass or in `ready` emit `readiness_changed` for `qk.readiness()`.
It never changes `development.source`. `DevelopService::redevelop` accepts a session or selected photo ids,
filters to native rows, applies MC-ND9's Re-develop pin and counter rule in one undo step, and queues changed
previews at `background`. A different RAW decoder remakes default framing or marks user framing for geometry
review; an engine change by itself leaves photo state and files alone.

**Source screens (NE15).** `features/settings/development/{DevelopmentCard,ReadinessCard}.tsx` sit under the Capture One
page of `LegacyPages` and save by themselves (`settingsSet({development: …})`, `readinessMarkLookApproved`); the readiness
card reads `qk.readiness()` again each time it is shown. The sessions panel's per-row ⋯ (`workspace/SourceSwitchDialog.tsx`)
reads the session's view and each photo's `qk.develop(id)` only while open: no read carries a session's own source, so
it is taken from its photos (native when every unpinned photo is native; published = `pinned`), then `sessionSourceSet`.
`PhotoMenu.tsx` adds Develop natively / Re-develop from the photos' develop views (the workspace's selection comes through
`PhotoSelectionContext`). No read carries a per-photo render error either: `PhotoTile.tsx` `useRenderErrors` marks the
session's Capture One-sourced photos `capture_one_needed` when the session's export (`export_progress` reason) or publish
run failed with it, and `RenderErrorsContext` feeds the tiles.

## Studio clean-up: sets, plates, arming (SC1; book `10L` SR17, `10M` MC-SR7, M-SR8; amended N14)

A **studio set** (`core/domain/studio.rs` `StudioSet`; table `studio_sets`, one row `active = 1` by a partial unique
index) is the photographer's physical set-up. `StudioService::active_set` (`core/services/studio.rs`, built on demand by
`integrations/studio::service_of`/`service_of_app`; no App field) creates "Studio" the first time one is needed. A
**plate** (`plates`) is a RAW copy the app owns, never a photo: only `kind = wide` is written (N14); `kind = shot` and
`shot_key` are reserved. The set's current wide plate is the newest non-superseded `wide` row by `(captured_at, id)`
(`mechanisms::studio_cleanup::current_plate`); a new one sets `superseded_by` on the older ones of its set.

**Arming.** Retake wide plate (`plate_arm(session_id)`, the phone's `POST /plates/arm`) writes one `plate_arms` row for
the active set and the active session (another id is `invalid_value`) and ends the previous open arm (`cancel`). An arm
ends at the first of: consumed (`exposure`), 10 minutes (`PLATE_ARM_MS`, judged lazily by `arm_state` on read; no row
is written), Cancel (`cancel`), the active session changed (`session`, written eagerly by the store's
`set_active_session_id`). Every change emits `StudioChanged` (`studio_changed`, `qk.studio()`) and `SessionChanged`
for the phone's feed (`PhoneSession.wide_plate {state, taken_at, armed}`, sent only for a native session, SC10).

**Which exposure, and arrival.** Direct camera: `CurrentShots::bind_exposure` gives the first exposure at or after the
open arm `kind = plate` (`camera_exposures.kind`), no shot binding, no advance, and consumes the arm; the ledger files
its delivery with outcome `plate` (`camera_deliveries.outcome` gained `plate` by a table rebuild in
`ensure_studio_tables`). A delivery completed while armed that matches no exposure is the plate itself (L1); its late
exposure takes `kind = plate`. Tether (no delivery row): the first RAW whose stability completes while armed.
`arrival_insert` decides in one transaction: a path in `plate_sources` is a plate (nothing more); a path with a
delivery row is a plate iff its outcome is `plate`; else an open arm makes it the plate. A plate writes `plates`,
`plate_sources(path, raw_hash, plate_id)` and a durable `plate_copy` job, and no `photos` row. The job
(`integrations/studio::PlateCopyJob`, the App's job runner) copies the RAW to `plates/<set_id>/<plate_id>.<ext>`
(`PlateFiles::copy_in`: temp + rename, hash checked) and fills `camera_key`/`focal_mm` best effort from the engine's
`raw_info`. `hold_times` skips plate exposures, so no incoming tile or quick picture shows for them.

**Wide-plate registration (SC2).** `plate_copy` also writes the plate's neutral analysis PNG and Subject-mask PNG
beside its RAW copy (`<plate_id>-analysis-<key12>.png`, `<plate_id>-mask-<key12>.png`). A native photo's durable
`studio_cleanup` job runs after `analyse_native`; it registers its stamped set's current wide plate (SC6 L5; a pinned
row keeps its pinned one) to the photo's
neutral analysis rendition, outside both Subject masks dilated by 2% of the long edge. `LooseFeatures` is the first
entry in the ordered `FeatureSource` list. Descriptor matches feed a seeded 2000-iteration RANSAC homography and a
least-squares fit. `mechanisms::studio_cleanup::registration_outcome` applies the configured thresholds in order:
too few features → `unregistrable`, too few or poor inliers or high RMS → `stale`, otherwise `registered` with the
plate-to-photo homography. The idempotent `(photo_id, plate_id)` row in `plate_registrations` includes both analysis
keys, source versions and `studio.registration` thresholds in its key; changing a threshold requeues following
photos. Retaking the wide plate queues following native photos for its new id, while pinned photos retain their
prior rows. `StudioService::registration` reads a row; `studio_get` continues to report the set's wide plate as
present regardless of an individual photo's registration outcome. SC5 and SC11 consume this alignment later.

**Beyond the source edge (SC11).** A registered wide plate records both analysis dimensions with its homography.
The projected plate corners give conservative coverage on each photo side. A shot's named clean-up margin grants
up to that coverage, with 15% continuation available when the plate does not cover it; a photo without applicable
clean-up or with perspective has zero allowance. The saved composition view computes these four fractions on the
turned frame. Output rendering enlarges the developed linear frame, preserves every in-frame pixel, fills outside
pixels from the developed plate where it covers and continues the frame elsewhere. If reclassification, a clean-up
switch, a margin edit, a new plate, or perspective removes space a saved framing uses, its change transaction marks
the composition `needs_review` with reason `frame` and keeps the rectangle for the photographer to fix.
The Mac composition response (`CompositionDto.allowance`) and the phone session feed (`PhoneComposition.allowance`)
both expose the current four-sided allowance, omitted when it is zero on every side (read as zero, the case file's
default); the phone reads it in the same transaction as the composition.

**The editors and the allowance (SC12; book `10L` §Owed 2, `10M` MC-SR13 §2–§4).** Both editors read that allowance
(`geometry.ts` `allowanceOf`) and extend the frame by it in every bound: on the Mac `clampRect`, `zoomAbout`, `trim`
(`TrimContext.allowance`), the straighten check and `refit` (each takes an optional allowance; none = exactly the old
rule) through the machine (`ComposeState.allowance`, `allowanceFor(state)`); on the phone `reframe.ts` `panWithin`,
`zoomWithin`, `rotateWithin`. A move past the photo's edge stops at the allowance's end, so a save the Mac would refuse
is never sent; the photo's edge stays a snap line (`snapping.ts`). The allowance belongs to the stored turn and flip
(the backend computes it that way): a framing turned or flipped in the editor gets none until the save's answer carries
its own, and a turn or flip re-fits inside the photo. A `needs_review` (`frame`) photo opens with its rect re-fitted
inside the current allowance; Return / Done saves it. `OutsideRegion` draws the allowed region as a hatched light band
beside each side (child of the moving picture box, caption "Continued from the set" on the widest band), on the Mac's
stage and the phone's reframe editor; nothing is drawn at zero allowance. Composed pictures (`ComposedPicture`, the
Split and output previews, the phone's `.ph-composed-box`) show a rect's outside part in the neutral set colour
(`composed.ts` `outsideReach`); the real continuation is only in the rendered output and its preview.

**Kinds, finders, acceptance, methods (SC3; book `10M` MC-SR9, `10L` SR8, SR11, SR17, SR18).** A set's **roller kinds**
(`domain/studio.rs` `RollerKind`; table `roller_kinds`, `ensure_studio_tables`) carry a `role` (`RemovableRole::Roller`,
the only value; `shifts_and_shadows()` is the branch a later set mark takes), a height, an ordered `finders` list
(`colour`, `shape`, `location`), per-finder `params` (hue band and least saturation; outline at analysis size;
`location.radius_px`), a `threshold` (0.8) and a `rev` (+ 1 per save). `StudioService::roller_kind_create/save/remove`
and `set_methods` (commands `roller_kind_*`, `studio_set_methods`; `studio_get` lists the kinds and the set's
`methods`) emit `StudioChanged`; `studio_set_methods` refuses an unknown or repeated name and the reserved `plate`
(N14). The ports `StudioFinder` and `StudioMethod` (`core/ports/studio.rs`, with `MethodContext`: analysis, mask,
optional plate always `None`, seed, `max_texture`) are implemented in neutral Rust in `infra/imaging/studio/`:
`finders.rs` `ColourFinder` (8-connected regions of the hue band in the lower 35 % of the Subject mask's box;
confidence = share of the region inside the band) and `ShapeFinder` (the outline slid under each bottom segment of the
mask; score = overlap over union in a widened window; reported from 0.7), `methods.rs` `SurroundMethod` (available
when `floor_texture` ≤ `studio.surround.max_texture`; a second-order surface fitted to the ring plus seeded noise of
the ring's spread, only the region's pixels written). Acceptance is pure (`mechanisms/studio_cleanup.rs`):
`merge_candidates` (IoU ≥ 0.3 per kind, ordered by foot point), `location_gate` (contact points from
`bottom_segments`), `accepted` (gate skipped for a mark and when `mask_untrusted`: two sides touched or under 2 %
coverage, `studio.mask.*`), `choose_method` (first available in the set's order, `name@version`; `None` =
`no_method`). `integrations/studio::{finders, methods, candidates}` are the build's lists. **Mark roller**
(`cleanup_mark_roller`, `cleanup_unmark`) stores boxes (fractions of the photo) in `photo_cleanup.marks` (row created
with the kind's set); `mark_candidate` turns one into an accepted candidate (confidence 1, finder `mark`). A shot's
`CleanupPreset { rollers, set_extension, margins }` sits on `Presets.cleanup` (JSON column `cleanup` on
`template_containers`, `template_rule_changes`, `template_rule_shots`; absent = all on); it is set only by the
`template_*_cleanup_set` commands (a presets edit keeps it, as the look) and a margin above 0.5 is `invalid_data`.

**Decisions vs pixels; the zone; the audit (SC4; book `10M` MC-SR10 §1–§6, MC-SR9 §8; master plan PC-3, PC-5).**
Clean-up *applies* to a photo by SC6's rule (`applies_to`, §Which photos are cleaned below; SC4's interim rule was
the row's `enabled` alone). The **decisions** are made once per `decision_key` (`mechanisms::studio_cleanup::decision_key`: SHA-256
of `DecisionKeyInputs` — analysis key, plate ids, the set's kinds and revisions, set revision, finder and method
versions, thresholds, mask trust, marks, evening, the shot's preset; never the look) by
`integrations/studio::decide_photo`, run by the lane's `studio_cleanup` step after registration: the analysis
rendition and Subject mask (`derived/…/analysis-<key12>.png`, `mask-subject-<key12>.png`, made once), finders,
merge, gate, acceptance, `choose_method` per region, `gap_per_foot` (the region's height at the foot, analysis px;
only a `roller`, never a `SetMark`), `column_shift` (full-resolution, rounded), the band and the zone
(`zone`: regions dilated by 1 % of the long edge, square, ∪ the band under the piece, rows `lowest ..= lowest + gap
+ 1 %` over the feet's columns; with an untrusted mask the regions only, no shift), contact shadow parameters
(the set's newest `studio_calibration`, SC7; density 0 until one; a pinned row keeps the revision it was decided with) and the status (first match: any reason → `check`; something rebuilt or shifted →
`applied`; else `none_found`). The shift runs only when every roller region and the strip it leaves have a method;
otherwise `no_method`. Then the **after-arrival run**: one full-resolution `develop` on the lane thread, the pixels and
the audit (a failure adds `outside_zone`), and only then the decision file `derived/…/cleanup-<key12>.json` (JSON
`Decisions`) and the row (`cleanup_decided`: `decision_key`, `result_hash` = the file's SHA-256, `found`, `methods`,
`status`, `reasons`, plate ids, `engine`). A file that exists for the key is reused, never recomputed. The photo is
then re-resolved (`DevelopJobHooks::refresh`): the render key's `cleanup` is `PhotoCleanup::effective` (the result
hash, `"off"` when not applying or dropped by an audit), read inside every resolve, `output_start`, `shadow_start`
and `interactive_spec` (Match to reference stays `"off"`).
The **pixels** are made at every render by the lane (`DevelopRuntime::render_with_cleanup`) between `develop` and
`finish`: the decision file is used only when its SHA-256 equals the spec's `studio_cleanup` (else the render fails);
`infra/imaging/studio/pixels.rs` `apply_decisions` rebuilds the regions with their methods, `shift_piece` moves each
column of the piece and its near band down by `s(c)` (values copied, never resampled; the strip left behind is rebuilt
by `strip_method`), `contact_shadow` (skipped at density 0); regions map to the frame as the methods map them
(frame `(x, y)` → analysis `(x·aw/fw, y·ah/fh)`); the seed is the render key's first 8 bytes. Decisions whose
`writes_pixels()` is false (nothing rebuilt or shifted) render through the clean-up-off path, byte-identical (PC-3).
An untrusted mask withholds the mask input (Subject and Background layers are not applied). **The audit**
(`audit.rs` `audit`, checks (i) every pixel outside the zone and the piece's old and shifted area unchanged, (ii)
the shifted piece an exact copy) runs on the job's run and on every output render: the uncleaned copy lives only
until `finish`; a failure finishes the uncleaned frame, marks the row `check` + `outside_zone`
(`cleanup_audit_failed`), re-resolves the photo (key `cleanup` → `"off"`) and `NativeOutputs` names the file with
the `"off"` key. `cleanup_get(photo_id)` (`StudioService::cleanup_get`, READ `qk.cleanup(id)`, invalidated by
`develop_changed`) shows the status, reasons, found regions (boxes in fractions, finders, confidence, method) and the
summary `{rollers, rebuilt, unresolved}`. A test replaces the lane's methods with
`DevelopRuntime::set_studio_methods`.

**Evening and set extension (SC5; MC-SR10 §2–§3, §7; MC-SR8 §5).** The set stores its remembered
`even_background` switch (off by default), linear RGB `reference_white` (initially 0.9 per
channel) and a wide-plate outline in frame fractions. A new wide plate replaces the outline with
the white, neutral component connected to its floor; `studio_set_outline` lets the person replace
that polygon. Outline and reference-white writes increment the set revision. The switch does not:
its effective value enters each decision key directly. A photo's `even_override` wins over the
switch; `cleanup_set_evening` clears it with `null` and queues a new decision job.

At decision time, `shadow_ratio` fits a second-order floor surface outside the Subject mask,
rejects dark cast-shadow samples once and stores the σ=4 blurred, clamped field as a 16-bit PNG.
The JSON records the PNG's hash. The wide plate is not an input to that ratio. A registered wide
plate carries its outline into the photo; absent registration or outline keeps set extension off
and records `set_region_unknown` when the shot requested it. Evening divides the developed floor
by its fitted surface and multiplies by reference white, preserving the shot's shadows, colour
balance and grain. Set extension replaces off-set background with a continuation from the nearest
in-set floor, with render-key-seeded grain and the boundary's dark shadow ratio. Both run after
the roller rebuild, shift and contact shadow and before `finish`. Their `background_zone` is
separate from the roller `zone`, empty when both operations are off, and joins the audit's allowed
pixels only for these operations; the Subject's 0.5% ring stays protected.

**Which photos are cleaned; jobs; pinning; Check clean-up (SC6; book `10M` MC-SR11, MC-SR12, MC-SR7 §6).**
*Applies* = `mechanisms::studio_cleanup::applies_to(source, classification, enabled, preset)` → `Parts { applies,
rollers, set_extension }`: native ∧ `main`/`unreviewed` ∧ `photo_cleanup.enabled` (∧ the shot preset's part). Otherwise
the render key's `cleanup` is `"off"` (`effective_cleanup_in` in `services/develop.rs` reads the rule in every
resolve); decisions that found nothing (`none_found`) also read as `"off"` (`PhotoCleanup::effective`), so an arrival
with nothing to clean renders once. With `rollers` off the finders and marks do not run.
*The row and the set:* a native arrival writes `photo_cleanup` in its transaction, stamped with the active set
(`sqlite/studio.rs::cleanup_row_for_native`); a copy takes the original's set, switch, marks and override but not its
pins (`copy_cleanup_row`, job `copied`); a photo that becomes native later gets a row and a `became_native` job. The
stamped set is the one registration and decisions read (`integrations/studio::set_of`); the active set only for a row
without one.
*Jobs* (`studio_cleanup`, payload `cause`): `arrival` (queued by `ArrivalService` after `place_arrival`, from the
placed classification: `DevelopService::cleanup_after_arrival`), `reclassified` (the one seam: `History::record_held`
and `reverse` call `DevelopHook::classification_changed` after the commit for each photo whose classification the
step changed; `place_arrival` returns the photos its placement reclassified), `set_changed` (`StudioService::follow_set`
on a roller kind create/save/remove, the method order, reference white, the outline, the evening switch — only rows
without an override — and `queue_following_registrations` on a new wide plate), `manual` (a person's action),
`copied`, `became_native`, `calibration` (SC7's three calibrations; the typed white stays `set_changed`). A waiting job takes a person's cause over an automatic one. The
lane's step first asks `integrations/studio::skip_reason` (`not_native`, `condition`, `deleted`, `disabled`, `pinned`
unless the cause is `manual`/`reclassified`, `no_set`); a decision file that exists for the key is reused (no measure);
a decision that ran records a `studio_cleanup` measure (`Readiness.cleanup_p95_ms`, last 200, not part of `ready`).
*Pinning:* `DevelopService::pin_for_confirmation` (publish confirmation's transaction) also sets `photo_cleanup.pinned
= 1` and `pinned_evening` (override, else the stamped set's switch); the row's decision key, file, plate ids then stay.
A person's job on a pinned row re-decides it on its pinned wide plate and pinned evening with the current kinds (L8);
a pinned row is only re-keyed (`rekey_pinned`), never re-resolved. The storage budget never clears the decision file
of a pinned row or of any row's current `decision_key` (`StorageService::pinned_derived`); plates are never candidates.
*A person's clean-up action* (`cleanup_set_enabled`, `cleanup_mark_roller`, `cleanup_unmark`, `cleanup_set_evening`)
goes through `DevelopService::cleanup_action`: one `StepKind::Cleanup` undo step (inputs and develop state before and
after), "the person writes the photo layer" (a following photo becomes `look_pinned` by hand), `retouch_gen` + the
session's `change_seq` in the same transaction when clean-up applies before or after (the later automatic re-key moves
`adjusted_gen` only), and a `manual` job. Where clean-up does not apply the action is stored, one step, no counters.
*Status* (`status_of`, first match): any reason → `check`; something rebuilt, shifted, evened or extended → `applied`;
else `none_found`. Reasons: `similar_colour` (`similar_colour`: a roller region within 1 % of the long edge of piece
pixels whose circular mean hue is within 15° of its own, both saturations ≥ 0.2), `outside_zone`, `no_method`,
`set_region_unknown`, `mask_untrusted`; `camera_moved` is reserved. *Publish* is never blocked: `PublishPreviewItem
.cleanup_check` lists `(photo_id, RAW file name, reasons)` of the sent photos clean-up applies to whose status is
`check`, and `publish_summary` appends " · Check clean-up: <file> (<reason>; …), …" last, so the frozen confirmation
text carries it (`CheckReason::wording`).
**Tracing clean-up: grep the log for `psm::studio` and the photo id.** Each job writes `cleanup.started photo= set=
key= cause=`, `cleanup.skipped photo= why=`, up to 20 `cleanup.candidate photo= kind= box= hue_share= shape= height_px=
verdict= why=` (then `cleanup.candidates_truncated`), `cleanup.method photo= region= method= mask=`, `cleanup.done
photo= status= reasons=[…] found= ms= result=`; warnings `cleanup.audit_failed photo=` and `cleanup.failed photo=`.

**Calibration and revisions (SC7; book `10L` MC-SR5, SRS3, SR17; `10M` MC-SR10 §5, MC-SR11 §3, §6; N14).** Three
actions of `StudioService`, each one Tauri command whose whole body is `integrations/studio::{roller_kind_calibrate,
contact_shadow_calibrate, reference_white_measure}` (ACTION; `services/studio.ts`). The service reads and measures through
the `CalibrationSource` port (`services/studio.rs`), implemented by `integrations/studio::AppCalibration` (a native photo's
stored analysis files via `photo_analysis`, the wide plate's analysis rendition, and the pixel work of
`infra/imaging/studio/calibrate.rs`). *Calibrate roller* (`roller_kind_calibrate(kind_id, photo_id)`): on a shot of the roller
alone (its Subject mask is the roller) `measure_roller` gives the hue band (median hue ± the spread holding 95 % of the
pixels + 2°; least saturation 0.8 × the 5th percentile; none for a neutral roller), the outline (the mask's row-by-row
contour from its bottom-centre, analysis px) and the pixel height; `params.colour` and `params.shape` are replaced through
`roller_kind_update` (`rev` + 1; `height_mm`, finders, location and threshold unchanged). An empty mask or one touching an
edge → `invalid_value` "Shoot the roller alone, fully in the frame". *Calibrate contact shadow*
(`contact_shadow_calibrate(photo_ids)`): ≥ 3 different native photos (else "Choose at least three photos of pieces without
rollers"); `fit_contact_shadow` fits `1 − density · g(d)` to the floor around each Subject-mask contact point (floor level
= the median 120–160 px away; radius grid 1–40 px at analysis size, then ± 0.5 px finer; density in closed form) → a new
`studio_calibration(set_id, rev, contact_shadow)` row (JSON `ContactShadow` with `fit {contacts, rms, per_photo_rms}`).
`decide_photo` puts the newest revision (a pinned row: its own `calibration_rev`) into the decision key and the decisions'
`contact_shadow` (radius scaled to full resolution; density only where there are feet) and writes `calibration_rev` on the
row. *Reference white* (`reference_white_measure()`): the median linear colour of the set's outline (the whole plate while
it has none) on the current wide plate → `studio_sets.reference_white` (set rev + 1); without a wide plate
"Take the wide plate first, or set the white by hand" (the typed value stays `studio_set_reference_white`). Each is a new
revision, so following rows get `calibration` jobs and are cleaned again; pinned rows keep theirs (MC-SR11 §6). Log
(`psm::studio`): `calibration.roller kind= rev= photo= hue= band= min_sat= height_px= mask_px= outline_points=`,
`calibration.shadow rev= photos=[…] contacts= radius_px= density= rms= per_photo_rms=[…]`, `calibration.white set= rev=
plate=<id|typed> rgb= spread=`, and warnings `calibration.refused what=<roller|shadow|white> reason= …`.

**Settings › Studio set (SC8; book `10L` §Design, SR17).** A kit page (`features/settings/studio/StudioSetPage.tsx`,
category `studio-set` after `looks`) over the one read `qk.studio()`: `WidePlateCard` (the set's wide plate and its
time; Take / Retake wide plate = `plateArm(open session)`, a second click while armed = `plateArmCancel`; Edit outline…
→ `OutlineDialog`, NE17's `FourPointHandles` with any number of points over the plate's picture, Save = `studioSetOutline`
fractions), `RollerKindsCard` + `RollerKindDialog` (a save sends the kind's `params` back so its calibration stays;
Calibrate = `rollerKindCalibrate` on a photo of the open session), `MethodsCard` (the set's methods, the anticipated
ones disabled with "Later"; no reorder while one method is active) + `ContactShadowDialog`, `EveningCard` (the switch,
the reference white as a swatch, Measure, Set… as a `#RRGGBB` converted to linear RGB). Every write's answer is
written to `qk.studio()` (`useStudio.ts` `studioAnswered`). The template shot editor (`TemplatesSection`) has the
**Clean-up** group: Remove rollers, Replace what is outside the set and the four margins (0…50 %, all 0 = none) through
`setShotCleanup` / `setAddedShotCleanup` / `setRuleShotCleanup` (a set's type shot: "Unchanged" or its own values).
**Advanced** (`StudioSetPage.tsx` `StudioAdvanced`, folded, over `qk.settings()`): seven number fields saved one at a
time with `saveSettings({studio: {registration | surround: {field: value}}})`, and Reset to defaults (master plan
§4.7's values). `settings_get` / `settings_set` carry `studio` (`SettingsDto.studio` read tolerantly with the defaults;
`SettingsPatchDto.studio`), and the core merge (`services/settings.rs`) takes `studio.registration.*` and
`studio.surround.max_texture` (finite, > 0), each block optional. `studio_get` also answers the wide plate's
`preview_path` (the newest `plates/<set>/<plate>-analysis-*.png` already on disk, found by
`integrations::studio::service_of_app`'s plate-preview hook; drawn under the outline with `convertFileSrc`) and
`contact_shadow` (`{radius_px, density, rev}` of the newest `studio_calibration`, or `null`).

**Clean-up in the editor and the shooting view (SC9; book `10L` §Design, SR17).** No new command or read; the screens
use `qk.cleanup(photoId)` and `qk.studio()`. `features/compose/useCleanup.ts`: `summaryText` (the summary's one
sentence; the only unit-tested function), `useCleanupView`, `cleanupAnswered` (a clean-up write's answer written to
`qk.cleanup`), and the photo's marks as the last `cleanupMarkRoller` / `cleanupUnmark` answer gave them (window memory;
no read carries the marks). `CleanupBlock` sits in `LookSection` (prop `cleanup`) between the picker and "Adjust this
photo…": the Clean-up switch (`cleanupSetEnabled`), Show changes, Mark roller, Even background (`cleanupSetEvening(id,
on | null)`); disabled for a Condition or Capture One photo. Show clean-up (toolbar, key H in `useComposeKeys`):
`ComposeStage` draws `CleanupOverlay` beside the `img` with the picture's own box and transform (inside the perspective
layer when there is one), regions in source-frame fractions; `CleanupReasons` for a `check` photo. Mark roller:
`MarkRollerLayer` covers the stage with the un-turned source picture (like NE17's placing), a dragged box is sent as
source-frame fractions; while it is open the editor's keys go to it (Escape leaves). `PhotoTile` reads each photo's
`qk.cleanup` for the Check clean-up mark. `PublishPopover` splits the summary's " · Check clean-up: …" part onto its own
line. The session's ⋯ menu (`SessionActionsMenu`) has Take / Retake wide plate for a native session (its photos'
sources, or `settings.development.source` for an empty session) → `plateArm`; `workspace/WidePlateLine` (in
`PhotoPanel`, above Main images) shows "Next shot is the wide plate…" with Cancel while the arm is this session's.

**The wide plate on the phone (SC10; book `10L` SR17, N14).** The phone's row comes from the feed only: the session
view's `wide_plate {state, taken_at, armed}` (SC1). `phone/components/WidePlateRow.tsx` sits in the item drawer (the
session's menu on the phone) after the session actions and before Guides, with the Mac's words (`state.ts` `TEXT`,
`widePlateLine`, `plateTime`): "Wide plate · 09:12" + Retake wide plate, "No wide plate yet" + Take wide plate, armed
"Next shot is the wide plate…" + Cancel. `PhoneApp` shows it only when `hello.features` has `"plates"` and the feed
carries `wide_plate`; its buttons call `plateArm(session_id)` / `plateCancel()` through `SessionSync.act` (off the
lane, nothing predicted): the row changes when the answer's session or the next read says so. The Mac's arm, cancel and
plate arrival emit `SessionChanged`, so a `session` message re-reads the feed and the row follows the Mac. While the feed
says armed, the phone's capture prediction (`predict.ts` `taking`, `capture`) binds the exposure to no shot (MC-SR7 §3).
The feed sends `wide_plate` only for a session whose stored `development_source` is `native` (`phone_view.rs`, read in
the view's transaction through `StoreTx::session_development_source`; absent = `capture_one`); a Capture One session's
feed has no `wide_plate` key, so the phone shows no row (SC10·C4(b)).

Paths below are real at P70 (§Research: after R13); names in **bold** are the registry's.

## Layers and the dependency rule (book `11` §Layers; master plan §6.1 "Layer rule")
```
frontend (apps/desktop/src)        React/TS; calls services/*.ts → generated bindings; no business rules
Tauri edge (apps/desktop/src-tauri) commands: parse → service → serialize; events; menu; lifecycle
application services (crates/core/src/services)  orchestration over ports; callable from tests with fakes
core domain + mechanisms (crates/core/src/domain, mechanisms)  pure types and rules
ports (crates/core/src/ports)       traits: Store, Clock, EditingProvider, CameraProvider, CommerceAdapter, Imaging, RawPreviews,
                                    SecretStore, EventSink, CaptureSink, DeliveryFs, ProcessList, SleepInhibitor, StorageFs …
integrations (crates/integrations)  adapters implementing ports: Capture One, Sony sidecar, Shopify; plus the App wiring
infrastructure (crates/infra)       SQLite, files, osascript, FTP, Keychain, logging, jobs, imaging
```
Rules that follow: `psm-core` has no Tauri, SQL, HTTP or osascript types; nothing device-, app- or
platform-specific in core (H7; known debts are listed in `backlog.md` as "H7 family"); Tauri commands
are thin and run off the app lock (`spawn_blocking`); business logic never depends on Tauri (H8).

The session header reads `session_row(id)` through `SessionsService::row`; it shares the list row builder and SQLite record reader with `sessions_list`. Its right action group reserves Details, arrange, output and menu slots from the first frame.

## Crates and their key modules
### `crates/illustrate` (psm-illustrate)
Standalone drawing engine with no Session Manager crate dependency. `clear` turns a white-background drawing into a transparent image and a filled silhouette; `vision` supplies a macOS cut-out, while `cutout` exposes a fake for callers and tests (`FakeCutout::by_size` answers by the input image's size); `framed` (UCk) gives the cut-out a second look on the framed area (`cut_with_second_look`, `framed_box`). `palette` snaps the drawing to the six house colours (outline, cream for every part including handles and metal, light greige for upholstery, white, and the outline's blend with each fill) before the dimension layer is added; the line-only colours stay on that layer. `lines`, `spots`, and `label` place dimensions and convert field values to centimetres; `measured` checks and completes model points against the view's measured scale (UCc). `clear::crop_to_silhouette` crops a delivered drawing to its silhouette; `frame` (UCe) frames a drawing layer like a picture (`DrawingFrame`, `frame_drawing`: turns and flip, straighten about the centre with bilinear resampling and transparent uncovered corners, the crop by 10D MC-27's pixel rule; `map_point` / `unmap_point` carry points between the unframed and the framed layer, `framed_size`); and `backstop` compares a drawing with the photo by box (IoU) and by position and fill (`placement_differs`; UCo: both masks filled with `Mask::filled`, fill measured in each silhouette's own box at the photo box's shape with `Mask::box_fill`). `layer`, `compose` (with an As drawn or fitted ratio `Frame`), and `encode` draw catalogue lines with slash ticks, gaps behind larger labels, outward row stacking, and a bottom-to-top height label, (`line_svg` takes the drawing's mask: an extension line starts a small gap past the piece's last pixel on its way out, and an Across gap is drawn between the opening's inner edges at its height), then produce a small lossless WebP. **The drawing sheet** (`sheet/`, DS3; book 08D §32, MC-DI8, MC-DI13) stands beside that old composition, which reference drawings, examples and the measuring page keep (`compose`, `layer` and `Frame` are not changed for it, PC-6): a fixed 1600 × 1600 transparent canvas (`SHEET`, `FLOOR = 1360`, `CENTRE = 800`, `MARGIN = 100`). `sheet::fit::silhouette_box` takes the box of alpha > 127 after dropping loose specks (connected parts under 0.05 % of the silhouette; `Mask::from_alpha` keeps > 0 for the old composition and the backstop); `fit` gives the target `W' = max(1, round(W·s))` × `H'` for a size in cm at the group's scale, or keeps the proportions in 1020 × 1060 for a detail view without a size, placed by `Position` (standing: centred at x = 800, feet on y = 1360; from above and detail: centred on (800, 800)), with the x and y factors (the engine does not log; the caller logs `illustrator.sheet.fit`); `place_piece` frames the cleared layer, crops it to that box, resizes it (Lanczos3, colours weighted by alpha, so no dark rim appears where the piece meets transparency) to exactly the target, snaps it to the house palette and puts it on the sheet; `to_sheet` / `from_sheet` carry a point of the unframed drawing through the framing and the box and back by the exact inverse (a point the crop removed has no place). `sheet::png::sheet_png` writes the file with the `png` crate (8-bit RGBA, not interlaced, an `sRGB` chunk, no text, time or physical-size chunk, fixed compression: the same sheet gives the same bytes). **Lines and numbers on the sheet** (DS4, MC-DI9): `sheet::lines::SheetMetrics::SHEET` fixes every size on the 1600 px sheet (numbers 68 px weight 500 so Inter Medium is drawn, lines 4, ticks 12, halo 6; first row 80 px above and below the box or 60 px left and right, aligned lines 80 px along their normal, 90 px per further row; the guide's `distance` is not used). `sheet_rows` numbers each side's placed Outside lines 0, 1, 2… from landed specs (not moved before moved, guide row, guide order; a parts line's segments share a row; a standing view keeps one bottom line and sends the others to the top after the top's own). `lines_on_sheet` carries normalised line ends through `to_sheet`; `lay_out(piece, fit, position, lines)` lays each line out with `drawn_layout` at the sheet's metrics (an `extent` line placed by its rule takes the target box's edges), then places numbers in MC-DI9's order: from the line's middle in 1 px steps (+ before −) to the first place whose box grown by 8 px touches no piece pixel (alpha > 127) and no earlier number; else an Outside number moves out 90 px at a time, an Across number goes past the end nearer the sheet's edge (the other end when that leaves the safe area). `sheet::text::number_box` is the real extent of the shaped text with its halo (usvg's stroke bounding box of the flattened text, measured once per label at 0°, turned with the line; the number is drawn centred on it). A line keeps a gap around a number in it (box length + 51 px, at most 0.8 of the line); the crossing cut of `cross` (`cross::cut`, split out of `strokes`) runs on the final positions with the turned boxes. `sheet_svg` writes the line layer, `draw_sheet` renders it over the placed piece and snaps it as `compose` does. `sheet::scale::find_scale` gives a group's scale (MC-DI10): `s0` from the views' sizes, then whole hundredths downwards to a quarter of `s0` until every drawn view `fits` (every pixel with alpha > 0 within 100…1499, nothing off the sheet); a view that fits at none is listed in `too_many` and the rest are searched again. A line stroke certainly outside the safe area skips the drawing of that try (same answer as drawing every hundredth). `psm-research::illustrator::sheet_plan` is its caller (DS7, §Dimension illustrator "The plan of a session's sheets"). `ports` holds the recorded request and answer shapes for style, check, and spots calls. The `psm-illustrate` CLI can draw, clear, or cut out a fixture image. The app wiring is in `psm-research::illustrator` (§Dimension illustrator).

### `crates/core` (psm-core)
| Module | Holds |
|---|---|
| `domain/` | `item.rs`, `session.rs` (SessionStatus, PublishStep, RowLabel), `photo.rs` (Classification, Integrity), `attribute.rs`, `composition.rs` (10D values, Frame, Rect, EditorGeometry), `template.rs` (shooting templates, containers, presets), `output.rs` (OutputFormat), `publish.rs`, `camera.rs` (CameraStatus, Link, reasons, CameraSettings, Keychain account names, ledger constants), `editing.rs` (Job, ProvisionInputs, RecipeProps…), `storage.rs` (StorageSettings, ExportSettings) |
| `mechanisms/` (pure, unit-testable; the only place plans allow unit tests) | `arrival.rs` (candidate filter, path_key), `canon.rs` (NFC canonical path), `hash.rs` (SHA-256), `position.rs`, `status.rs` (status derivation, progress %), `time.rs`, `naming.rs` (folder key, export names), `template.rs` (item type key, `expected` place, `zoomed(rect, zoom, at)` with the CR7 frame position, `preset_values`, CR8 `effective(base, rule)` and `RULE_SHOT_ID_BASE`), `property_rules.rs` (CR8 PR: `holds`, `matches`, `choose`, `condition_text`, `rule_text` — the shared "narrowest matching rule" mechanism 10I will reuse; knows nothing of templates), `shot_order.rs` (P4 shot order: slots, counter runs, holds), `values.rs` (MC-9 canonical attribute values, MC-14 selection), `attribute_write.rs` (MC-13 diff), `reconcile.rs` (MC-12 gallery diff), `publish.rs` (frozen_main, upload waves), `upload_name.rs`, `staleness.rs`, `backoff.rs` (render backoff; `editor_wait` = "Waiting for Capture One…", 10 min max), `missing.rs` (files deleted outside the app), `composition.rs` + `composition_cases.json` (shared with the TS editor), `capture_ledger.rs` (MC-33 rules), `camera_status.rs` (precedence, sentences), `secrets.rs` (FTP password), `cleanup.rs` + `retention.rs` (10F decisions), `hook_payload.rs` |
| `ports/` | `store.rs` (Store/StoreTx; one impl: SQLite), `clock.rs`, `editing.rs`, `camera.rs` (CameraProvider, CaptureSink, ArrivalSource, ArrivalFollow, CompletedNames, DeliveryFs), `commerce.rs`, `images.rs`, `raw_previews.rs`, `secrets.rs`, `system.rs`, `storage.rs`, `trash.rs` (A17: the macOS Trash), `events.rs` |
| `services/` | `arrival`, `review`, `photos`, `sessions`, `items`, `attributes`, `composition`, `templates` (local editor, each action saved immediately), `property_rules` (CR8 PR2: an item's `properties`, the `rule_fields` a rule may test), `template_rules` (CR8 `TemplateRulesService`, the rules editor's backend), `template_placement` (placement on arrival, the session's `TemplateView`, drop onto a container / retake, Back to template, Shift the rest back), `previews`, `export`, `prepare_masters`, `publish`, `history` (25 steps per session, in memory), `health`, `settings`, `integrity`, `editing_startup`, `editing_events` (hook dispatcher), `camera` (FTP address, "address changed"), `camera_ledger` (MC-33 worker), `storage` (10F clean-up/budget, denied files), `retention` (10F clearing and its guards; the archived view is `RemoteItems::view`, H4) |
| `events.rs` | `AppEvent` (below); `error.rs`: `Error` with snake_case codes carried to the UI as `{code, message, data}` |

### `crates/infra` (psm-infra)
`paths.rs` (**AppPaths**, data dir), `settings_file.rs` (**Settings**, `settings.json`), `sqlite/store.rs`
(**SqliteStore**, migrations list) + `sqlite/migrations/NNN_*.sql`, `spool.rs` + `nudge.rs` (hook delivery),
`watcher.rs` (FSEvents/notify), `osascript.rs` (**OsaRunner**, 30 s timeout, cwd = data dir),
`jobs.rs` (**JobRunner**, `JobHandler`), `logging.rs` (daily file, secret redaction), `backup.rs`,
`rawpreview.rs` (embedded JPEG out of a RAW, MC-20; `JpegSource` for a photo whose file is a JPEG, MC-H4.6), `imaging/` (the only pixel code: dimensions,
thumbnails, `render.rs` output renderer), `media_store.rs` (masters/outputs caches), `previews_store.rs`,
`export_fs.rs` (staging + swap), `storage_fs.rs`, `disk.rs`, `ftp/` (hand-written passive FTP receiver:
`server.rs`, `session.rs`, `peers.rs`, `names.rs`), `camera_files.rs` (`renamex_np(RENAME_EXCL)`, never
replaces), `keychain.rs`, `processes.rs` (`ps`, read-only), `sleep.rs` (IOKit idle-sleep assertion), `net.rs`.

### `crates/integrations` (psm-integrations)
| Module | Holds |
|---|---|
| `lib.rs` | **App** (every service, three job runners `jobs`/`publish_jobs`/`render_jobs`, background threads, `EventHub`, `Lanes`; plus the research runner `ResearchWiring`, §Research), **AppHandles** (clones for commands), `App::open` → `open_with_adapter_bind` → `build`; `apply_settings` (simple update vs full rebuild); `shutdown` |
| `editing/capture_one/` | `adapter.rs` (**CaptureOneAdapter** = EditingProvider), `scripting.rs` (**CaptureOneScripting** trait + DTOs), `jxa.rs` (**JxaScripting**: the `SCRIPTS` table, 24 entries, written to `<data>/hooks/jxa/*.js` at start, each prefixed with `jxa/lib.js`), `jxa/*.js`, `hooks.rs` + `hooks/*.applescript.tmpl` (compiled hook scripts), `gate.rs` (**GatedScripting**: user and background lanes, the one gate every script passes), `launch_gate.rs` (**LaunchGate**, held by the take-back), `follow.rs` (current collection + `sync_folder` on arrival), `mirror.rs` (colour tags), `renders.rs` (render bookkeeping), `provision.rs` (ensure sequence, error classification), `recipes.rs` (**RecipeSpec**: `PSM Preview` JPEG, `PSM Master` 8-bit TIFF uncompressed) |
| `camera/` | `runtime.rs` (**CameraRuntime**: one per process, owns supervisor, client, receiver, ledger, take-back, `tick`), `sidecar/{supervisor.rs, protocol.rs, client.rs, mod.rs (SidecarTimings, restart backoff)}`, `direct/{adapter.rs (DirectCameraAdapter), take_back.rs, ownership.rs, start_order.rs, filenames.rs}`, `support/{mod.rs, sony.rs, manifest.rs}` (support packages), `via_capture_one.rs` (fallback CameraProvider through Capture One) |
| `commerce/shopify/` | `adapter.rs` (**ShopifyAdapter** = CommerceAdapter; `ShopifyConfig`, `PollConfig`; `item_find` = exact SKU hits ∪ exact barcode hits (CR17 SH5: a second `VariantSearch` with `barcode_query`, sent after the SKU request, a variant kept when one of its barcodes equals the query after NFC; an error of that request only loses the barcode hits) ∪ title hits), `graphql.rs` (hand-written documents, one `pub const` per operation), `auth.rs` (client-credentials token, memory only), `transport.rs` (**HttpTransport**: reqwest / fake), `type_map.rs` (MC-13), `types.rs`, `errors.rs`, `fixtures/*.json` (sanitised captures replayed in tests) |
| `render_output.rs` | the `render_output` job handler (one output from a master) |

### `crates/testkit` (psm-testkit) — see `05_working.md` §Tests
`src/test_app.rs` (**TestApp**: temp data dir, real SQLite, `ManualClock`, `FakeCaptureOneScripting`
under the real adapter, `FakeCommerce`, `CollectingEventSink`, `FakeSecrets`, fake processes/sleep;
constructors `new`, `with_fake_document`, `with_fake_shop`, `with_camera*`), fakes, `fixtures/`,
`isolation.rs` (run one test in its own process), `logs.rs`, `bin/fake_sidecar.rs`.

### `apps/desktop/src-tauri` (psm-desktop)
`src/lib.rs`: `specta_builder()` (the command list), `TauriEvents` (AppEvent → Tauri event), `run()`
(opens the App, Edit menu with ⌘Z/⌘⇧Z, asset protocol scoped to the folders of `asset_scope_dirs`: `previews/`, `templates/`, `quick/`,
`illustrations/`, `dimension_guide/` and `plates/` (SC8: the wide plate's picture under the outline editor), window focus → preview
check, `camera_runtime.shutdown()` on exit), inline command tests, `export_bindings` test.
`src/state.rs`: **AppState** (`RwLock<App>`, `handles()`, `mutate()`, `settings_set`). `src/commands/*.rs`:
one file per area. `build.rs`: builds the stub sidecar if `binaries/camera-sidecar-aarch64-apple-darwin`
is missing. `tauri.conf.json`: `externalBin: binaries/camera-sidecar`, ad-hoc signing, min macOS 13.
`Info.plist`: `NSAppleEventsUsageDescription`, `NSLocalNetworkUsageDescription`.
Plugins: `tauri-plugin-dialog` (folder pickers) and `tauri-plugin-opener` (A6: web links open in the default
browser; `capabilities/default.json` allows `opener:allow-open-url` for `http://*` and `https://*` only). The
webview ignores `<a target="_blank">`: every link to a web page is `components/ExternalLink.tsx`
(`openExternal(url)`), never a bare `<a href>`.
**Search this photo window (A12).** Tauri's multiwebview (`tauri` feature `unstable`): `src/search_window.rs`
opens one window per session, `search-<session>`, holding two webviews: `search-ui-<session>` (the app's own
bundle on `#/search/<session>/<photo>`; `src/main.tsx` renders `features/search/SearchWindow.tsx` there instead of
`App`, so nothing of the main window runs in it; capability `capabilities/search.json`, local only) and
`search-web-<session>` (web pages; placed by the app's page over its browser area with `search_web_place`, hidden
while the window's own list shows). The page webview: `on_navigation` = `allowed_navigation` (every frame: public
http/https only, never the app's origins, localhost, the local network, `file:`/`asset:`/`ipc:`); new windows open
in place; downloads refused; `on_page_load` / title changes → events `search_web_page`, and the Google Lens route
(`SearchWindows`, managed state; `lens_on_page`: Google's start page → consent → post the photo with
`upload_script` (a same-site form post to `lens.google.com/v3/upload`, field `encoded_image`) → the results page
`www.google.com/search?…`) → event `search_lens`. The selected text is read by the app's page asking
(`search_web_selection`: `SELECTION_SCRIPT` evaluated in the page, the answer checked by
`parse_selection_report`). Commands `src/commands/search.rs` (`search_window_open`, `search_web_place`,
`search_web_go`, `search_web_step`, `search_lens_start`, `search_lens_give_up`, `search_lens_results`,
`search_web_selection`, `search_matches`, `search_visual`, `search_pages`, `search_page_save`,
`search_page_remove`, `search_put_text`, `search_ask`; A14 `search_put_back`, `search_open_review`); frontend
wrapper `services/search.ts`. Saved pages:
`saved_pages` (migration 018) through `crates/infra/src/sqlite/saved_pages.rs`.

**A13 corrections to that window (owner's first live test).**
- **Layout.** On macOS the window's content view runs under the title bar: probed, it is 900 pt tall with 32 pt
  of it under the title bar. A webview at y = 0 therefore hid its top behind the title bar, and the page
  webview covered the toolbar.
  - The app's page is not `auto_resize`d (Tauri scales that by the whole content size). `window::lay_out` reads
    the content view and `contentLayoutRect` natively (`objc2`, main thread) and places the page at
    `ui_bounds(width, height, title_inset)`. It runs on open and on every `Resized` / `ScaleFactorChanged`, and
    keeps the result in `SearchWindows.layout`.
  - `search_web_place` gets the browser area in the app page's CSS pixels (logical points, whole numbers via
    `browserBounds`) and places the page webview at `web_bounds(area, ui)`, offset and clamped inside the app's
    page.
  - The app's page watches every row of the browser column (`ResizeObserver`), so a bar appearing, growing or
    going above the area moves the webview. It sends a place only when it changed.
- **Browser identity.** The page webview sends `PAGE_USER_AGENT` (desktop Safari). With WebKit's default, which
  lacks `Version/… Safari/…`, Google serves basic pages, and the Lens post lands on an empty search page without
  `udm=26` (probed).
- **Lens route.** The photo stays in `LensState.photo` until results or give-up, and is posted again when the
  route, still waiting, lands on a Google page that isn't the results. That happens after the cookie page,
  which swallows the first post on a fresh profile (seen live), or after Google's home page. At most
  `MAX_POSTS` = 2 posts per search, then the window's own list. `nav_kind` names each loaded page by host and
  kind only.

**A14 corrections to that window.**
- **New windows open in place.** WebKit hands a page's new-window request to `on_new_window` with its address,
  but an empty one (`window.open('')`, then the address set on the returned window) arrives as `""`, which
  Tauri cannot parse and denies before the app sees it; `about:blank` would have loaded a blank page over the
  page (probed with wry 0.57.1 in a harness). Every frame of the page webview now runs
  `src-tauri/src/page_popups.js` at document start (`initialization_script_for_all_frames(popup_script())`):
  `window.open` with any target but `_self`/`_top`/`_parent` navigates the top page to the address (http/https
  only) and returns a stand-in window whose `location` (set, `href`, `assign`, `replace`) does the same; links,
  areas and forms aimed at a new window are re-aimed at `_top` in the capture phase. It reads and sends
  nothing; `allowed_navigation` still decides. What still reaches `on_new_window` goes through `new_window`
  (`OpenHere` for public web pages; `Ignore` for blank windows and anything else), logged by host.
  `refusal_reason` names why a navigation was refused (`empty`, `local_address`, `not_a_web_page`).
- **Selection bar** (`features/search/SelectionBar.tsx`). The page webview is a native view over the browser
  area, so nothing of the app's page can be drawn over it: the bar, its field list and the AI prompt stay in a
  fixed-height band under the area (no height change, so the page never jumps), tooltips are native `title`s
  and toasts sit bottom-left over the photo panel. "Put in" answers what the field held (`search_put_text` →
  `PutTextDto.previous`); the toast's Undo calls `search_put_back` (set it again, or clear). "Open AI review"
  calls `search_open_review`: the main window comes forward and gets `search_open_review`, which
  `features/search/useReviewFromSearch.ts` turns into the details on the AI review tab (opening that session
  first when another is shown).

**A18 corrections to that window.**
- **Search tabs.** Each search runs in its own page webview, `search-web-<session>-<tab>` (`web_label(session,
  tab)`; tab ids come from the app's page, at most `MAX_TABS` = 8, `window::ensure_tab` makes one on first use,
  `window::close_tab` / `search_tab_close` closes it). `SearchWindows.lens` is keyed by `(session, tab)`, so each
  tab has its own Lens route, posts and photo; `forget_tab` / `forget(session)`. Every command that touches a page
  takes `tab` (`search_web_place` also hides every other tab of the session, so exactly one shows), and the events
  `search_web_page` / `search_lens` carry it. The window opens with no page webview: its app page starts tab 1 on
  the photo it was opened on; a later "Search this photo" from the main window (`search_photo`) pins that photo and
  opens a new tab. Pinning another photo in the window only changes the reference picture; "Search this photo" on
  the pinned photo (hover) or "+" opens a new tab. Only the current tab's selection is read.
- **Zoom.** Page zoom per tab (`search_web_zoom(session, tab, current, action)` → `next_zoom` over `ZOOM_STEPS`
  50–300 %, applied with `Webview::set_zoom`; the app's page keeps each tab's level). The View menu has Zoom In
  (⌘+ as `CmdOrCtrl+NumpadAdd`, also ⌘=), Zoom Out (⌘−) and Actual Size (⌘0); `on_menu_event` sends `search_zoom`
  to the focused search window's app page only (`session_of_window`), which applies it to its current tab: menu key
  equivalents reach the app also while the page has the keyboard, and the page itself still talks to nothing. The
  pinned photo zooms in the app's page (`components/zoom/ZoomablePhoto.tsx`: trackpad pinch and two-finger pan, click, drag, double-click). `components/zoom/zoom.ts` holds shared photo geometry and the wheel rule. Each page webview enables native WebKit trackpad magnification immediately after creation; this grants no app command access.
  Research source links call `search_window_open_url`: an open window receives `search_open_url` and adds a page tab; a closed window starts on a reference photo with that URL as its first tab.
  The app page calls `search_source_field` and `search_keep_link` for the configured source field. Its page-address set asks once after successful field writes; only the app page can issue the write.
- **Ask AI answers in words** (`AnswerCard.tsx`). `search_ask` takes `mode`: `suggest` (A12) or `answer`
  (`browse::AskMode::Answer`: instructions `ASK_ANSWER`, input `answer: true`, the Read schema then requires
  `answer` next to `keys`; nothing is written; `AskAnswer.answer` + `found` with each value's stored JSON). A found
  value is written only from a tap, through `search_put_value`, the same path as `search_put_text` (`put`, a
  person's edit with `previous` for Undo). The selection cap is 6,000 characters (`MAX_SELECTION_CHARS`; the page
  script cuts at 6,001 and the answer limit `MAX_REPORT_BYTES` is 64 KiB); `search_window.ask_ai_sent` logs mode,
  characters and the cap.

## Runtime flows (step lists with the files involved)
### Shooting templates (book `10G`; T1–T4; contract `docs/implementation/master_plan_templates.md` §5 P1–P10)
- **Second user of the sets (IC2).** The Dimension guide follows the set the template chose for a session
  (`TemplateView.rule_id`; §Dimension illustrator "Guide sets"): a set's shots are view sources, and deleting a set
  deletes its guide differences.
- **Editor (T1).** Settings → Shooting templates (`features/settings/{SettingsNav.tsx, TemplatesSection.tsx,
  TemplateExample.tsx, PresetPreview.tsx}`) → `src/services/templates.ts` → eleven commands (incl.
  `template_container_label_set`: name + description, migration 016) → `TemplatesService`
  (`services/templates.rs`) over the `Store` port; every change is its own write (no Save). Example images
  are JPEG copies under `<data>/templates/<template id>/<uuid>.jpg` (`ImageOpsImpl::thumbnail`; the webview
  reads that folder through the asset protocol), shown black and white.
- **The editor's lane (CR22·U4; book 11 decision 3 "the template editor's saves"; IA1, IA2, IA5, IA12).**
  `TemplatesSection.tsx` keeps one `Lane` per template, subject `template:<id>`, for both stored parts (the template
  and its sets, `TemplateWrite.part`). `change` / `ruleChange` (and `SetBar`'s writes, through its `change` prop) add a
  write with an optional `predict` over the stored part and an optional IA12 `key` (one card's presets, one label, one
  order: a newer write withdraws an unsent older one); the shown template and sets are the stored ones with the pending
  predictions folded in order. Predicted: the Original's presets, labels and orders; a set's shot change (left out /
  brought back / presets, with its mark), an added shot's presets and label, a type card's label and photo reset, a
  set's shot order and the sets' priority. Unpredicted writes (add, remove, photo picks, conditions, set name, order
  reset) still go one at a time on the lane. Each answer becomes the stored part (`settle` by answer, no read); a
  refusal shows the alert, drops the write and reads the part again. The request id reaches the U1 editor commands.
- **Frame position (CR7, book 10G §3; `master_plan_corrections.md` §5 FP).** `Presets.frame_position: FramePosition
  {x, y}` (0–100 % of the room the zoom leaves in the default rect; `CENTRE` = 50/50 = the default; `> 100` is
  `InvalidValue("preset is out of range")`). Stored in `template_containers.frame_x/frame_y`, the pending one beside
  `pending_zoom` in `photo_places.pending_frame_x/pending_frame_y`; the four columns come from
  `sqlite/ensure.rs::ensure_template_columns` on every open (no numbered migration; NULL reads centred). `zoomed(rect,
  zoom, at)` places the crop; `preset_values`, `adopt_frame_tx` (pending), `history.rs::restore_composition` (redo)
  and `template_frame_unknown` all carry it. The card (`PresetPreview.tsx`: `zoomedRect`, `presetRect`) lets the
  crop be dragged while `zoom > 0`: the preview follows the pointer, the release sends one `setPresets` with the
  card's zoom draft (`TemplatesSection.tsx` `onPosition`), and a drag (≥ 3 px) never opens Replace photo. The phone
  gets it in `PhoneShot.frame_position`.
- **Property rules (CR8, book 10G §11; `master_plan_corrections.md` §5 PR, ET, RE1).** A rule belongs to one template:
  conditions on the item's properties (`domain/property_rule.rs` `Condition`, tested by `mechanisms/property_rules.rs`:
  all must hold, an empty/unknown/other-kind/incomplete one holds nothing, the most conditions wins, a tie goes to the
  higher rule) and its **differences only**. Five tables from `sqlite/ensure.rs::ensure_template_rule_tables` (every
  open, no numbered migration): `template_rules` (position, name or `NULL`, `auto_name` = `rule_text` at every
  conditions write), `template_rule_conditions`, `template_rule_changes` (one row per rule and type shot: `left_out` and
  each framing field or `NULL` = follows the type; a row with nothing different is deleted), `template_rule_shots`
  (added shots with full presets, anchored after a type shot per order + rank; ids `AUTOINCREMENT` seeded at
  `RULE_SHOT_ID_BASE` = 2^40, never a type container's id, never reused; example files in the template's folder) and
  `session_template_rules` (U3). An older build never reads them. `mechanisms/template.rs::effective(base, rule)` is the
  type template with the rule applied (added shots placed, left-out shots removed, changed fields replaced, numbers 1…n,
  `Template.rule = Some(RuleInUse)`). Removing a type container deletes its change rows and re-anchors added shots
  after its predecessor (`store.rs::template_rules_forget_container`); deleting a template deletes its rules.
  `services/template_rules.rs::TemplateRulesService` (create, name, conditions, shot changes, added shots, orders,
  delete; one transaction per call) returns `RuleView`s: marks Template/Changed/Added/LeftOut, indexes in sequences
  that keep left-out shots, condition states and stale options, the sentence "<type> where …". `TemplatesService::get`
  stays the type's template (the editor's base).
- **A set's own photo, name and description of a type shot (CR20 OP1–OP5; book 10G §15).** `template_rule_changes`
  also holds `example_file`, `name`, `description` (TEXT, `NULL` = the Original's; `ShotChange` carries them; a row with
  any of them stays, a left-out row keeps them). `mechanisms/template.rs::entry_container` is **the one place** they enter
  the effective template (a type container takes them when set), so every reader — the phone's view (`example`,
  `example_version`) and its example route, the Mac's template view / Template window / grid, the comparison, the rules
  view — shows the set's without code of its own (`example_path` is presented by each reader from `example_file` in the
  template's folder). Writes: `TemplateRulesService::rule_type_example_set` (a `copy_example`, the set's previous copy
  removed), `rule_type_example_reset` ("Use the Original's photo": cleared, copy removed), `rule_type_label_set` (trimmed,
  blank → `NULL`, RE1's limits); `rule_shot_set` keeps them. Files (OP4): the copy goes on reset, a second replace,
  `rule_delete` and the type container's removal (`template_container_remove` returns every file it orphans); deleting
  the template removes its folder. Commands `template_rule_type_example_set` / `_reset` / `template_rule_type_label_set`;
  `RuleShotView.own_example`, `own_name`, `own_description`. The editor (`TemplatesSection.tsx`, OP5): on a type card in
  an open set the picture is "Replace photo, <title>", the name input's placeholder is the Original's name and its value
  the set's own, the description button writes the set's own, "Use the Original's photo" shows while it has one; the add
  tile reads "Add shot to <set>". An older build ignores the three columns (shows the Original's) and drops them when it
  rewrites that set's rows.
- **All fields in conditions (CR11 PR v7, RE1 v7; book 10G §12 rule 5).** `property_rules::comparable` is every kind but
  `media_list`; `fits`: `any_of` for every comparable kind, numbers (integer, decimal, rating, dimension, weight) also
  `is` / `at_least` / `at_most` / `between`, booleans also the stored CR9 `yes` / `no`. `holds` for `any_of` has one rule
  per kind: string kinds (choice, text, textarea, rich text, url, colour, date) by `name_key`; multi-choice and tags one
  element by `name_key`; reference its JSON string or canonical JSON text by `name_key`; boolean `"yes"`/`"no"`; numbers
  each value as `is` (with the unit rule for measurements); money the amount only. Built-in fields are properties too:
  `services/property_rules.rs::properties` reads `product.title` from `items.title` (trimmed, non-empty; never a row) and
  every other built-in key (description, tags, search texts, "Restoration done") from its row; `rule_fields` = every
  form field but photo lists. `condition_of` stores made-up choice values (they hold only for an item whose stored value
  is valid), trims and de-duplicates texts by `name_key`, reads numbers through `number_text` (one `,` = the decimal
  sign) and refuses a boolean `any_of` value other than yes/no ("not yes or no").
  The picker (`RuleConditions.tsx`, CR11 RE3 v7): `testsOf` = numbers → is / at least / at most / between / is any of,
  every other kind → is any of; a stored `yes`/`no` shows as "is any of" with that tick (`shown`); "is any of" values are
  ticks (choice options, boolean Yes/No) plus a typed box "Value of condition <k>" adding chips "Remove <value>" (none for
  booleans); number chips and number fields go through `numberText` (dot or one comma, sent with a dot; a typed chip that
  does not parse shows "Not a number"). `SetBar.tsx` passes `fieldsFailed` when `templateRuleFields` rejects: "Fields could
  not be read", "+ condition" disabled, stored rows show their own property.
- **Units in set conditions (CR25 CU1–CU5; book 10G §16 decision 1).** A condition on a measured field (`dimension`,
  `weight`) with units shows its unit as a `ChoiceSelect` "Unit of condition <k>" (the field's units in order, labelled by
  `short`); an unavailable field or one without units keeps the unit text. Picking another unit calls
  `templateRuleConditionUnitSet(rule, index, condition, fromUnit)` (`SetBar` → command `template_rule_condition_unit_set`
  → `TemplateRulesService::rule_condition_unit_set`): the numbers typed in `fromUnit` are converted in core by
  `mechanisms::property_rules::convert_measure` (MC-A1's factors through `unit_names`; exact, else 4 places half away
  from zero; kept as typed for a unit without a factor such as `FEET`). No unit factor exists in TypeScript. A new
  condition starts in `RuleFieldDto.default_unit` (`services::property_rules::default_unit`: the type's preset default's
  unit, else the unit the type's stored values use most (`StoreTx::measured_units`), else the field's first unit).
- **Number conditions (CR19 NC1–NC8; book 10G §14).** `TestKind` gains `greater_than` and `less_than` (9 in `ALL`).
  `fits`: number kinds take `any_of` and the six number tests (is, greater than, less than, at least, at most, between);
  `choice` and `text` take `any_of` and the same six, compared as numbers (a JSON string `number_text` reads; anything
  else holds nothing; `any_of` unchanged). `condition_of` passes every number test's values through `number_text` on every
  kind ("not a number"). `TemplateRulesService::numeric_keys(item_type)` (`services/property_rules.rs`) = the `rule_fields`
  keys of number kinds, of choices whose options all parse, and of text fields / option-less choices whose P67 saved
  values are all numbers; `RuleFieldDto.numeric` = membership, and `testsOf(kind, numeric)` offers the number tests to a
  numeric choice/text (after "is any of"); a condition's own stored test is always offered. Storage (NC8):
  `template_rule_conditions.test` only ever holds CR17's seven names — `greater_than` is written `test = 'at_least'`,
  `less_than` `'at_most'`, with the exact name in `test_exact` (added by `ensure_template_rule_tables`); the read takes
  `test_exact` when present and known, else `test`. So the CR17 build reads every row (greater acts as at least there).
- **The side-by-side comparison (CR11 CP1–CP4; book 10G §12 rule 6).** An editor aid: table `template_comparisons`
  (`ensure_template_rule_tables`, no numbered migration; key `(template_id, rule_id, container_id)`, `rule_id` /
  `other_rule_id` `0` = the Original), one comparison per card per set. `services/template_comparisons.rs`
  (`TemplateComparisonsService`: `comparisons`, `comparison_set`, `comparison_remove`, one transaction each, each returning
  the template's `ComparisonView`s in `(rule_id, container_id)` order) resolves both sides live: the Original's
  container, or the set's shot from `sequences` with its effective presets (a left-out one numbered 0), `example_path`
  as `TemplatesService` presents it, `other_set_name` "Original" or the set's name; a row whose card or compared shot no
  longer resolves is skipped. The card's own shot in its own set → "compare with another shot"; another shot of the same item type is allowed; a shot not in its set →
  `NotFound("container")`. The store deletes comparison rows in the deleting transaction (CP3): `template_delete`
  (either side's template), `template_rule_rows_delete` (either side's set), `template_rules_forget_container` (a removed
  type container on either side; rowids are reused) and `template_rule_save` (added shots it drops). Commands
  `template_comparisons_list`, `template_comparison_set`, `template_comparison_remove` (`ComparisonDto`), TS wrappers in
  `src/services/templateComparisons.ts`. Nothing else reads the table (CP4). The editor (CP5): `TemplatesSection.tsx` reads
  `templateComparisonsList(template.id)` with the template (a rejection = none, no alert) and passes each card its
  comparison in the open set (`rule_id ?? null === selectedRule`), `onCompare`, `onUncompare`; `TemplateCard` shows
  "Compare <title>" (not on a left-out card), `data-comparing`, `compare-own` (its own preview, crop drag unchanged) and
  `ComparedShot` (`compare-other`: a `PresetPreview` without `onPosition`, the caption `compare-caption`, × "Remove
  comparison"). `features/settings/ComparePicker.tsx` (`ComparePicker`) is the dialog "Compare with another shot": Item
  type (the open type first, then the others from `listTemplates()`) → Set (`getTemplate` + `templateRulesList`: Original, then the sets) → Shot
  (`TemplateExample` thumbnails "<final_no> · <title>", a set's left-out shots and the card's own shot in its own set omitted), "Back" between steps. CSS
  `.template-card[data-comparing]` spans two grid columns, `.template-compare` puts the two previews side by side.
  **The crop previews together (CR12 CP5a; 10G §12 rule 6 amended).** `PresetPreview` takes `result` (default true) and
  `onShown` (`PresetShown`: the example's frame and the crop's position, a drag's draft included); the "Result" block is
  `PresetResult` (exported, drawn from a `PresetShown`). With a comparison `TemplateCardBody` renders both previews with
  `result={false}`, keeps each one's `PresetShown` in state and draws the two `PresetResult`s in `compare-results`
  (`.template-compare-results`: two `1fr` columns, `gap: 0`, `align-items: stretch`, both 76 px high, the own one pushed
  right and the compared one left so they touch) after the two pictures; without a comparison the result stays inside the
  preview as before. `.template-compare-other` has no padding or border, so both columns are the same width.
- **Order per set (CR10 ET6, RE1 amended; book 10G §12 rule 4).** A rule ("set" on screen) may keep its own final and
  shooting order: `template_rules.final_order` / `shoot_order` (JSON arrays of shot ids, `NULL` = follows the Original;
  added by `ensure_template_rule_tables` with `ALTER TABLE … ADD COLUMN` when missing), `Rule.final_order` /
  `shoot_order`. `mechanisms/template.rs::sequences` is the only order code: with an own list, the listed ids that are
  still shots of the set in its order (unknown ids and repeats dropped), then every other shot in the anchored order (a
  shot added later goes last); without one, ET2's anchors. `effective`, the editor's `RuleShotView` indexes and so every
  session reader (placement, Next, Main/publish order, the phone) follow it. `rule_shots_order_set` takes every shot of
  the set once (else "the order must list every shot of the set once"): while the set has no own list for that order
  and the type shots keep the Original's relative order only the added shots' anchors are written, otherwise the list
  becomes the set's own; `rule_order_reset(rule, order)` (command `template_rule_order_reset(rule_id, shooting)`,
  wrapper `templateRuleOrderReset`) clears it. `RuleView`/`RuleDto` carry `own_final` / `own_shooting`; a set with no
  ready condition reads "New set" (new rows store `auto_name` 'New set'). Removing a type container also takes its id out
  of every own list (`template_rules_forget_container`; container rowids are reused).
- **After-commit work (CR10 RU5 amended).** `StoreTx::after_commit(Box<dyn FnOnce() + Send>)`: `SqliteTx` queues the
  closures and `SqliteStore::transaction` (and `research_transaction`) runs them in order after `commit()` succeeded,
  once the connection lock is released; a failed operation or commit drops them. `settle` queues its `template.rule`
  line there, so a rolled-back caller logs nothing.
- **Rule editor (CR9, book 10G §11 rule 6; `master_plan_corrections.md` §4.10, §5 RE2–RE4).** Fifteen thin commands in
  `commands/templates.rs` (`template_rules_list`, `template_rule_add`, `…_delete`, `template_rules_reorder`,
  `template_rule_name_set`, `template_rule_conditions_set`, the rule-shot commands, `template_rule_fields`,
  `template_rule_keys`) build `TemplateRulesService` with the configured integration (`rules_run`) and return the
  template's whole `Vec<RuleDto>` (no client-side merge); `rule_keys(item_type)` = the condition keys of the type's
  rules, distinct, in rule then condition order. TS wrappers in `src/services/templateRules.ts` (a module of its own so
  the tests that mock `@/services/templates` stay unchanged). `TemplatesSection.tsx` holds the rules (re-read whenever
  the type's template changes, since a rule's shots follow it) and `selectedRule`; `RulesList.tsx` (CR9; replaced by `SetBar.tsx` in CR10) under the cards
  (select button = the sentence, `aria-pressed`; name input with the written name as placeholder; its own dnd-kit
  `DndContext id="template-rules"`; delete with a Keep/Delete popover; "+ Rule" adds and selects); `RuleConditions.tsx`
  shows the selected rule's conditions as three pickers (property from `templateRuleFields`, the kind's tests, the value
  by kind: option checkboxes with stale options ticked, typed chips, none for yes/no, number fields with the unit's
  short name, From/To for between). Every tick, chip and yes/no pick saves the whole condition list (unticking the
  last option saves `any_of` with no values, stored incomplete); a number condition saves only once its numbers parse (both bounds for between) (a property pick
  saves at once with the kind's first test); a failed rules read shows quietly in the Rules area; a
  failed write shows the section's alert and re-reads the rules. **The rule's shots (RE4):** with a rule selected the
  same cards show `RuleDto.shots` ordered by `final_index`/`shoot_index` (the order switch is shared; left-out shots at
  their type position), `TemplateCard` gets `mark` (`data-mark` changed/added/left_out, the word beside the name) and
  `typeInRule`: a type shot keeps split/shape/zoom/the crop drag (→ `templateRuleShotSet(rule, id, {left_out: false,
  …presets})`), has no name input, description or Replace, its × leaves it out (no confirmation), a left-out card shows
  only "Bring back"; an added shot is the full card over the rule-shot commands and (CR9) the only draggable card (a drop →
  `templateRuleShotsOrderSet(rule, shooting, every shown id)`; a drop moving a type card is ignored). The add tile reads
  "Add shot" / "Add without a photo"; "Back to the template" (or pressing the selected rule again) shows the type's cards.
  No rule selected = CR7's editor unchanged.
- **The set bar (CR10 RE5, RE4 amended; book 10G §12 rules 1–3).** `features/settings/SetBar.tsx` (`SetBar`) replaces
  `RulesList.tsx` and sits above the cards: the open set (`TemplatesSection`'s `selectedRule`, `null` = the Original) with
  its name, sentence and count (`changeCount`: shots whose mark is not `template`), "Previous set"/"Next set" over
  [Original, …sets] (disabled at the ends), "Choose set" (a Popover with the list `aria-label="Sets"`: the Original row,
  then each set with a handle "Drag set <name>" in its own `DndContext id="template-sets"`; a drop calls
  `templateRulesReorder` and shows the order at once), "+ Set"; the open set's panel ("Name of set", `RuleConditions`
  unchanged, "Delete set <name>" with Keep/Delete) or, on the Original, the hint; a failed read shows "Sets could not be
  read." with no alert and no "+ Set". The bar keeps no state but the list's open/closed; every write's returned list
  replaces the sets. With a set open `.template-cards` carries `data-set-frame` and the line `data-testid="set-line"`
  ("Editing set …: changes apply only to … · " + the button "Original", `aria-label="Show the Original"`) sits above the
  cards. × on the Original and on an added card is "Delete shot <title>" (confirmation "Delete <title> and its example
  photo?", Keep / Delete shot); on a type card in a set "Leave out <title> in this set" (no confirmation). "Back to the
  template" is gone. CSS `.set-bar`, `.set-line`, `.template-cards[data-set-frame]` (the accent token).
- **Order in a set (CR10 RE6, ZD).** With a set open every card but a left-out one has the handle "Drag <title>" in either
  order; a drop calls `templateRuleShotsOrderSet(set, order === 'shooting', moved(shownIds, active, over))` with every
  shown id (left-out ones where they are) and the service decides whether the order becomes own (RE1 amended). When the
  shown order is the set's own (`own_final` / `own_shooting`) the toolbar shows "Own order" and "Use the Original's order"
  (`templateRuleOrderReset`). `useZoomDraft` keeps the latest stored presets in a ref (the timer sends `{...latest,
  zoom}`) and returns `cancel`, which a crop drag's save calls (it already carries the draft), so a crop released right
  after the slider is kept. Wording: `TemplateInfoDialog` "Set in use: <name>" / "Set in use: Original", the phone's
  Item drawer row "Set" (the New session window's "These decide which set of the <type> template you shoot." went with its properties step, DS13).
- **Properties at session creation (CR9 NS, replaced by DS13; 10I rule 17, MC-MT15).** `features/sessions/NewSessionDialog.tsx`,
  after `createSession` resolves (existing item, adopted shop product, Manager pick or new item), calls
  `sessionSequenceBegin(session, 'new_session')` once and keeps the answer's snapshot (`measuringChanged`), then
  `onOpened` (the window closes, the session opens). The popup host (`MeasuringHost`) shows the run the Mac armed, on
  Properties or Dimensions; `page: 'session'` leaves no run. A failed sequence is a toast and the session still opens
  (`createSession` is never asked twice). The window reads no rule keys, no form and no shop (`refreshItem`): the
  sequence reads the shop first. `SessionProperties.tsx` is gone.
- **The rule in use for a session (CR8 RU; `master_plan_corrections.md` §5 RU).** Every core reader of a session's
  template goes through `current_shot::template_of(&mut tx, session)` → `template_rules::settle`: the type template
  (`template_for_session`, read elsewhere only by the store's `photo_place_mark`), its rules, the item's properties
  (`services/property_rules.rs::properties`: valid, live, accepted values of the type's form fields), `choose`,
  `effective`. Against the stored `session_template_rules` row (`rule_id` or `NULL`, `slots` = the `(final_no,
  container_id)` pairs the session's slots were written with; no row = no rule, slots read by the type's numbering): a
  **change of rule** remaps every place row with a slot (Main, Condition, Deleted) to its container's new number, a
  Main photo whose container left becomes placed by hand with slot `NULL` (it shows after the shots and differs),
  Main positions are re-derived (`renumber_main_with`), the row is written and `template.rule session= rule=<id>|none
  reason=first|changed` is logged (`psm::templates`, after the commit: `StoreTx::after_commit`); the same rule with other slots (a template or rule edit) only
  rewrites the stored slots (10G §7: no photo moves). No composition, classification or binding is written.
  `TemplateView.rule_name` / `item_type` (DTO `TemplateViewDto`) feed `TemplateInfoDialog.tsx`'s
  `data-testid="template-rule"` line. An attribute action that records an undo step announces its session
  (`AttributesService::act` → `History::announce`, `SessionChanged`; undo/redo already did), so the Mac and the phone
  re-read and the read settles the rule.
- **The current shot (LV2, book 10J MC-LV3; contract `master_plan_live.md` §5 CS1–CS8; replaces T2's shot
  index, T4's refill and the retake aim).** `services/current_shot.rs::CurrentShots` (one per process, held by
  `CameraRuntime::current_shots()`, memory only) holds `{session, Current::Shot(container) | Free}` for the active
  templated session; a session switch (`AppEvent::ActiveSessionChanged`, emitted by `SessionsService::store_target`,
  observed by `CurrentShotObserver` in `integrations/src/lib.rs`) or a relaunch forgets it. Read (`current`): a held
  shot that became taken moves on (`mechanisms::current_shot::next_untaken`: next empty after it in shooting order,
  else the first empty, else `Free`); nothing held → the default (first empty). `taken` = containers a photo is in +
  the bindings of slots held by reported shutters. A shutter keeps holding its slot while its file is pending or
  filed but not yet a photo, up to the ledger's five-minute matching window; `store.rs::hold_times` ends the hold
  only when a non-duplicate delivery's final path appears as a photo in that session. **Binding:** `LedgerService::exposure_observed` →
  `CurrentShots::bind_exposure` inserts the `camera_exposures` row with `shot_bound = 1, shot_container_id` in the
  same store transaction, under the ledger worker lock, then advances; a file that arrived before its shutter
  (`match_late_exposure`) gives the exposure its own binding and nothing advances. **The late match (CR6 LR1)** takes
  only a done, non-duplicate, unassociated delivery of the exposure's **own session** (NULL-safe), filed at most
  `LATE_REPORT_MS` (15 s, `domain/camera.rs`) before the report and, for an app capture, not before its request
  (`ExposureObserved.requested_at` = the helper's `capture.exposed` stamp − `ms_since_capture_request`, set by
  `direct/adapter.rs`); it never writes the exposure's `session_id`, and logs `ledger.late_match exposure= delivery=
  age_ms=` (target `psm::camera`). A stray file filed earlier (no session, another session, longer ago) stays
  unmatched, so a shutter's own file finds it through the FIFO rule. A file with no slot owner and an
  unbound place row (Capture One tether, a file no shutter matched) is bound at arrival on its `photo_places` row
  (`bind_arrival`, inside `place_arrival`'s transaction). Lock order everywhere: store transaction, then the held
  value. Logs `current_shot.bound session= exposure= container=` and `current_shot.set … by=phone|retake|advance|default|classify`.
- **Placement on arrival (T2, by binding since LV2).** `ArrivalService::accept` → `template_placement::place_arrival`
  (one transaction; an error is logged and the photo stays where P66 put it). `current_shot::shot_plan` sorts the
  session's unreleased shots and holds by time (`mechanisms::shot_order::slot_owners`: `order`'s counter-run
  reassignment, keeping each time slot's exposure as its owner), then each photo's binding is its place row's, else
  its slot owner's exposure's, else **unbound** (shot before LV2: never moved, still counts as taken). A binding to a
  container goes Main in that container (its presets, P8), unless a hand-placed photo or an earlier photo of the same
  binding holds it (then Condition; a photo already in its container stays); `None` (Free) → Condition in shot order.
  Only rows with `place_by_hand = 0` move; Main positions are renumbered dense by slot (`renumber_main`, P7); while the
  frame is unknown `pending_zoom` waits for `adopt_frame_tx`. No undo step.
- **Hand changes (T3).** classify, reorder, Deny (`ReviewService`, `photo_place_mark`), a Compose edit
  (`frame_by_hand`) and a move/copy (row deleted, so the photo is unbound in its new session) make a photo "by
  hand"; a hand action never changes a binding. `drop_on_container` fills an empty container or swaps two placed
  photos ("Move to container <n>"); `session_view` counts photos that differ from their binding;
  `back_to_template` re-places them (one `StepKind::Template` step "Back to template").
- **The Mac's "Next" (CS8).** `template_session_view` uses `session_view_with_current`: the `shoot_no` of the
  current shot for the active session, of the default shot for any other (`session_view_at` alone gives the default).
- **Retake and shift (T4 under CS8).** A photo without a container dropped on a filled one: the old photo is denied
  (red, undo window) and `released`; the dropped photo is template-placed there with its place row bound to that
  container and the container's presets ("Retake container <n>"). `template_placement::retake(h, session, container)`
  (the phone's Retake) denies and releases the photo in the container and makes it the current shot ("Retake shot
  <n>"). A Deny leaves the container empty and **no refill**: the next shot follows the current shot.
  `shift_back` releases the denied photos and rebinds every later template-placed photo `|gaps before it|` ranks
  earlier in shooting order (Condition-bound ones counted after the containers); `can_shift_back` = that changes a
  place. Every template step stores each photo's whole state (place, row, composition, denial); undo restores it.
- **Phone Move (LV2, card LV8).** `template_placement::move_to(h, photo, MoveTarget)` — the phone swaps (container or
  Main position), appends a new extra, swaps with or appends to Condition; never replaces; one step "Move image".
- **Phone composition save (LV10·U1, §5 PH4b; book 10J LV-D21 (6), 10D MC-27).** `CompositionService::set_at_revision(photo,
  revision, values)` and `reset_at_revision(photo, revision)` are the phone's Reframe "Done": the stored composition is
  read first and a different `revision` is `Error::CompositionChanged` (`composition_changed`, nothing saved: the Mac
  framed it meanwhile); otherwise they are `set` / `reset` (MC-27 validation, one step "Compose NN", `PhotoChanged` +
  `SessionChanged`, outputs stale by the revision, MC-28). Values equal to the stored ones (state `ok`) save nothing
  whatever the stored origin. The check and the save are two store calls (a race of one request is accepted: the next
  Done sees the new revision). The rule lives here (H8); the routes only parse, guard and call.
- **Phone classify and insert moves (LV8, §5 PH4a; book 10J LV-D20).** `template_placement::classify_to(h, photo,
  ClassifyTo::{Main, Condition})` is the phone's swipe (and its drop into the other group): to Main a Condition photo
  or a template shot's photo becomes an extra at the end, an extra stays; to Condition a Main photo goes to the end, a
  Condition photo stays ("stays" = no step, no event). `MoveTarget::ExtraInsert(i)` / `ConditionInsert(i)` take a photo
  out of its own group and put it back at place `i` (positions only, no place row changes; a source outside the group
  or an `i` outside `1..=len` is `invalid_value`). Both run `move_to`'s one transaction (`move_photo`: one model, one
  step "Move image"), never `ReviewService::reorder` (that is the Mac's container semantics). When a classify takes a
  photo out of a template container, `CurrentShots::set_after_take_out` makes that container current (as Retake's;
  log `by=classify`) **after** the commit and **before** `HandAction::finish` announces, so a phone's re-read sees
  both; undo does not restore the current shot (it is in memory).
- **Commands** (`commands/templates.rs`): T1 `templates_list`, `template_get`, `template_create`,
  `template_delete`, `template_container_add`, `template_container_remove`,
  `template_container_example_set`, `template_containers_reorder`, `template_shooting_order_set`,
  `template_container_presets_set` · T2 `template_session_view` · T3 `template_drop`, `template_back` ·
  T4 `template_shift_back`. Error codes `template_exists`, `template_image_unreadable`, `no_template`,
  `nothing_to_shift`; LV2 `shot_filled`, `session_changed`, `not_in_template`.
- **Remote products in the workspace (H4, `features/workspace/remote/`):** `useRemoteItem(sessionId)` (`getRemote`
  on mount and on `session_changed`, `picture_ready {kind: 'remote'}` paths and `bring_back_progress` merged in place,
  `reload` / `refresh` / `bringBack`; its state keyed by session id); `App.tsx` holds the instance of the session on
  screen and shares it through `RemoteItemContext` (the workspace, the header's `SessionActionsMenu` → **Refresh from
  Shopify**, the visit bar). `remotePhotos(view)` (pure) turns the pictures into photo objects with negative ids and a
  neutral composition; `WorkspacePage` hands them to `useWorkspaceState(sessionId, shown)` (stage, panel, menus,
  stepping), keeps the session view's own photos for `FormDialog`, sends no preview focus for a negative id, shows
  `RemoteNote` and gates every photo-changing action (classify, deny, drag, compose, split/normal/apply, move, copy,
  assign, template actions) behind `BringBackDialog` (question, progress, failure with Try again). `PublishPopover`
  shows the details-only line and **Publish details** when every item is `details_only`. `ArchivedView` and
  `item_archive_get` are gone.
- **Frontend** (`features/workspace/`): `useWorkspaceState.ts` reads `template_session_view` with the session view
  (CR21: at the session's `session_rev`; shown with the lane's pending actions predicted on it), `ContainerGrid.tsx` (faded numbered containers with
  their black-and-white example and "Shot n"; the container of `TemplateView.next_shot` is outlined "Next"),
  `TemplateInfoDialog.tsx` (the info button; Final order / Shooting order switch, next shot marked), `TemplateWarning.tsx` (the warning, Back to template,
  Shift the rest back), `templateDrop.ts` (`dropAction`: which drops are template drops), wired in
  `PhotoPanel.tsx`, `WorkspacePage.tsx`, `useWorkspaceState.ts`.

### Start-up (`psm_desktop_lib::run` → `open_logged` → `App::open` → `App::build`, `crates/integrations/src/lib.rs`)
1. `AppPaths::from_env_or_default` → `paths.create()` → `logging::init` (so the start is logged).
2. `JxaScripting::new` writes the 24 scripts to `<data>/hooks/jxa/`; one `LaunchGate`, one
   `StartOrder`, the two gated lanes and the one `CameraRuntime` are created for the process.
3. `Settings::open_lenient` (a bad file → defaults + health `settings_invalid`); `SqliteStore::open…`
   applies migrations; a backup is taken; `requeue_running_jobs` resets jobs left `running` by a crash.
4. Services and the three `JobRunner`s are built; `NudgeServer::start` on a loopback port; the hook
   scripts are compiled with that port (`hooks_compiled`); `spool.drain()` and `arrival.scan()`
   reconcile what arrived while the app was closed.
5. With `run_startup` (false in tests that do not want it): the `EditingStartup` thread (ensure the
   Capture One document, recipes, hooks; capture-folder switch; only while `App.editing_needed`, NE20 below), the commerce schema refresh thread,
   the camera thread (`camera_runtime.tick`), the general background loop (jobs, previews, follow,
   periodic scan/drain), the publish, render, prepare-masters and storage threads.
6. `camera_runtime.bind(AppBinding {…})` connects the runtime to this App; the Tauri `setup` installs
   `TauriEvents` as the event target and scopes the asset protocol to `previews/`.
7. A settings save that touches a runtime field builds a **new App** the same way (`App::prepare` →
   `PreparedSettings::Runtime`), transfers the event target, and shuts the old one down
   (`AppState::settings_set` in `src-tauri/src/state.rs`); the camera runtime, gate and lanes survive.

### Capture One out of the path: `editing_needed` and the capture roots (NE20; book `10M` MC-ND14 §3, §5, §6)
- **The predicate** `services::develop::editing_needed(setting_source, unpinned_capture_one_photos)` = the setting says
  `capture_one` ∨ some photo that is not pinned is Capture One-sourced (`Store::unpinned_capture_one_exists`, which also
  counts a photo without a develop row). `DevelopService::editing_needed()` reads it live; `capture_one_shown()` is the
  same call (Health hides every `is_capture_one_code` entry while it is false).
- **Snapshot at build** (`App.editing_needed`, logged `editing.needed …` / `editing.skipped reason=not_needed`): it gates
  the open-time `EditingStartup` spawn, `App::startup()`, `health_check`'s re-run of the start-up and Take the camera back's
  relaunch step (`direct/take_back.rs`). A flip while running takes effect at the next launch (plan A12).
- **Live checks**: `EditingEventsDispatcher.needed` (provider events ignored, `editing.event_ignored`), `MirrorTag.needed`
  (the job finishes without a call), `SessionService::editing_skipped` (a native session, or any session while not
  needed, only moves the target: no `ensure`, no `set_capture_folder`; `capture_one.switch_skipped`), and bring-back's
  `sync_folder` (`BringBackRoots`, only for a Capture One session while needed).
- **Capture roots** (`arrival::capture_roots(app_root, capture_one_root, capture_one_needed)`; order [app-owned, Capture
  One], deduped): the app-owned root is `capture.root` (default `~/Pictures/Session Manager/Capture`,
  `Settings::effective_capture_root`), created on first use (a filed delivery, an import), never at open. The Capture One
  root is the one remembered from the last successful inspection (`<data>/capture_one_root`, written by
  `EditingStartup.remember_root`) else the document formula; it is never asked of Capture One. While not needed it is
  listed only while a photo of an item that is not cleared has its RAW there (`arrival::raws_kept_under`). The arrival
  service scans and the watcher watches every root (a failing root is skipped with `arrival.scan_skipped` when there are
  several); a candidate is a RAW under any root, attributed by the root that holds it. While not needed the filing root
  (ledger, camera runtime `capture_folder_of`, staging `<root>/.incoming/sdk-<run>`, storage's `.duplicates` and free
  space, a remote item's new folder) is the app-owned root; existing session folders stay in the root that holds them
  (`StorageLocations::root_holding`). A RAW never moves between roots.
- **Setting** `capture.root` (`SettingsService`: an absolute path; `check_capture_root` at `settings_set` refuses a folder
  inside the data directory or one it cannot write, `Error::CaptureRootRefused`, code `capture_root_refused`); applies at
  the next launch; Settings › Storage › Capture folder (`CaptureFolderSetting`).

### Quit and process lifetime (CR18 QT1–QT5; book `11` "Updating to a new version" decision 1; `crates/integrations/src/quit.rs`)
1. ⌘Q, the window's close and a **terminate signal** (`quit::on_terminate`, installed in the desktop's `setup`: the
   handler only writes one byte to a pipe; a thread then calls `app_handle.exit(0)`, the same path as ⌘Q) all reach the
   exit hook (`RunEvent::Exit` in `psm_desktop_lib::run`).
2. The exit hook runs nothing before `quit::run` has started its **hard deadline** (a detached thread: at `QUIT_HARD_MS`
   = 6 s it logs `app.quit forced after_ms=<n>` and calls `quit::end_process` = `logging::flush()` then `libc::_exit(0)`).
3. `quit::app_steps` = `"phone"` (`PhoneServer::stop`), `"work"` (MG3, MC-MG11 §10: `WorkService::quit(WORK_QUIT_MS
   = 2000)`: retries and heartbeats are abandoned; if an activity is applied and no latch holds, one `set` nothing
   (`takeOver: false`, `user`, never waking, never retried) waits at most 2 s) and `"camera"` (`camera_runtime.shutdown()`:
   the helper gets `quit`, and is killed after `quit_grace`). The App's handles are resolved **inside** the first step
   that needs them, once (a settings save can hold the App's lock). They run side by side; `run` waits at most `QUIT_CLEAN_MS` = 4 s, logs
   `app.quit clean=<bool> ms=<n> left=<names|->` and returns; the hook flushes the log and returns to Tauri.
4. A step still running at the clean bound keeps running until the process ends (nothing waits for it); the helper then
   sees the end of its stdin. An end at any point is safe by H4.
5. The log's writer guard lives in a process-wide slot (`psm_infra::logging::init` puts it there; `logging::flush()`
   drops it, writing the buffered lines). Lines logged after a flush are lost.

### Release artefacts (CR18; book 11 "Updating to a new version" decisions 3–4; `tools/release/`)
- `release.sh --sdk <root>`: the SDK helper, the app (signed with the local identity "Session Manager Local Signing"
  when the build Mac has it, else ad hoc), the signature and helper-build checks, then the zip `Session Manager.app` +
  `Install Session Manager.command` (`--dry-run`, `--package`).
- `install_session_manager.command` (zsh; packed as `Install Session Manager.command`): checks the bundle id, copies the
  new app into Applications under a hidden name, asks the running app to quit (SIGTERM → QT4) and ends it after 10 s,
  ends our camera helper of an earlier run (LO1's rule on the data folder), swaps, opens. Overrides for tests:
  `PSM_INSTALL_APPS_DIR`, `PSM_INSTALL_DATA_DIR`, `PSM_INSTALL_BUNDLE_ID`, `PSM_INSTALL_QUIT_WAIT_S`, `PSM_INSTALL_OPEN_CMD`.
- `make_signing_identity.sh [--run]`: the one-time self-signed code-signing identity in the build Mac's login keychain.

### Capture target switches (A10)
`session_activate` / `session_deactivate` take a ticket from `CAPTURE_TARGET_ORDER`
(`services/sessions.rs`, `SwitchOrder`) when called and run one at a time; a request a newer one
has overtaken is skipped, so overlapping switches (opening sessions one after another) cannot end on
a stale session. Each Capture One step logs `capture_one.switch_step`, each switch `capture_one.switch`.
An overtaken request returns immediately from `claim`; a switch that did not claim a camera-independent target keeps the synchronous tethered path.

**A switch from the phone (CR23 SX1, SX5–SX7).** `psm_integrations::session_actions` is the one set of session
actions both sides call: the Mac's `sessions_page`, `session_activate` (`open(h, Mac, None, id)`) and
`session_deactivate` (`leave(h, Mac, None, None)`) and the phone's session routes. `open` refuses an unknown session
(`not_found`) and a remote item's session (`Error::RemoteItem`, 409 `remote_item`), then calls `session_switch::open`;
`leave` / `finish` from the phone are guarded by the active session (`session_changed`); `finish` = `arranged::arrange`
then `session_switch::leave` (not `instant::arrange`, whose memory is the Mac's). A **phone-origin** action that switched
emits `AppEvent::PhoneOpenedSession {session_id}` (open → `Some`, leave/finish → `None`); a Mac-origin one never does.
One action, one switch: the other side follows from the event or the answer, never by switching again.
**The time tracker hears both (MG3, MC-MG8 §1, §3; WR.1).** The window's `useCaptureTarget` (`App.tsx`) reports each
change of its own target with `work_target_report` (session 1 and none as `null`; the first value after mount too)
**before** the activatable gate, so an archived or shop-only item on screen is reported although it never becomes the
capture folder; the follow branch (`marked.target === target`, a phone's switch) reports nothing, because the phone's
action already told the tracker (`tell_the_mac` → `work.target(…, Cause::Phone)`).
**Starting from the phone (CR24 SX8–SX10).** The same module holds the item actions the Mac's New session dialog calls
(`items_search` → `search_items`, `items_search_shop` → `search_shop`, `items_next_sku(item_type)` → `next_sku(h, item_type)`, `item_types_list`
→ `item_types`, `item_adopt` / `item_refresh` → `adopt` / `refresh` (SH1's `item_pick`), `item_create` → `create_item`,
`session_create` → `create_session`, `template_rule_keys` → `rule_keys`; the commands map `ItemHit` back to `ItemDto`,
their answers unchanged) and the phone's `start`, `fields`, `set_field`. `start(from)`: a shop product → `adopt` (its
values read before the answer); a Mac item (remote → `remote_item`; a linked one reads the shop first when its type has
rule keys, else in a background thread after the answer); a new item → `create_item` (title = the trimmed text or the
SKU, no barcode; a taken SKU → 409 `sku_collision`). Then the item's session (reused) and the sequence (DS12, DS14:
the session becomes the active one, `PhoneOpenedSession`; the answer is `{session_id, page, measuring}`; the older page's
`open_when_no_fields` and its `opened` / `fields` / `set_in_use` answer went). **Set fields** = the type's rule keys, in order, that the item's form has
(as the Mac's properties step picks them), each a `FieldView` (`kind` folded from `kindOf`: choice, choices, boolean,
integer, decimal, text, else other); `set_in_use` = the effective template's `rule_name` (RU1). `set_field` writes as
the Mac's step (`set_value` Human, or `clear` for `null`), refuses a key that is not a set field (`invalid_value`), and
answers the field and the set read again.
**The Mac follows the phone (CR23 MF1–MF4).** `App` subscribes once to `phone_opened_session` (`usePhoneFollow`,
`features/shell/usePhoneFollow.ts`, through a promise with a `catch`, `CaptureToasts`' pattern). `useCaptureTarget`
returns `{follow, whenIdle, busy}`: `follow(T)` marks T as already switched, so the next target change to T makes no
`activateSession` / `deactivateSession`; its own unanswered switches are counted. Following T: the window's capture target
already T → nothing; an own switch answering → wait, read `activeSession()` once and follow that; else `follow(T)`, close
the New session and assign dialogs, navigate through `leaveThen` (a session → `#/session/T`, which ends a visit; `null` →
`#/` only from a session) and toast "Opened on the phone" (one id) for a session.

**A16 (owner 2026-11-18):** with a camera that does not shoot through Capture One, the request first
**claims the filing target** (`SwitchOrder::claim` + `SessionsService::claim_target`, a short lock of
its own, never behind a running Capture One switch; `arrival.target` logs every change), then waits for
its turn for the Capture One steps (`with_target_claimed` keeps an older switch finishing late from
taking the target back). **DF2 (CR12):** both commands call `psm_integrations::session_switch::{open, leave}`;
with the target claimed, the call **returns at the claim** and the Capture One steps run on their own thread
(`capture-one-switch`) through `CAPTURE_TARGET_ORDER.run` (same tickets, same skip); with a tethered camera (no
claim) it still waits. A Capture One failure shows through `editor_not_following` as before; a failed thread logs
`capture_one.switch_failed`. The switch's last step, `collection_switched`, only notes the switch: the
follow-up runs on the background loop (`CaptureOneFollow::tick` → `switch_follow_up` →
`PreviewService::session_opened`) and looks only at **the opened session's photos**
(`Store::preview_states_in_session`), logged as `capture_one.switch_follow_up`. Per-switch cost:
the Capture One calls plus one query and one preview pass over that session's photos, never the
library. A20: the Capture One calls do not grow with the number of sessions either:
`document_info.js` reads a fixed handful of properties (no collection list), `lib.js`
`collectionForFolder` reads every collection's folder in one Apple event (`doc.collections.folder()`),
and `ensure_provision` verifies the recipes and hooks once per Capture One process (pid from the
process list, `CaptureOneScripting::instance`), again after a restart, a failed ensure, a failed
render-time recipe repair, or the Health page's check (`EditingProvider::recheck_next`); the capture
style is still checked on every switch. `capture_one.switch_scripts` logs the scripts per switch. The recurring preview pass (`schedule_due`) and the focus sidecar check read
`preview_states_live` (no deleted photos, no published-and-unchanged or cleared sessions); the
library-wide missing-file check (`check_missing_files`, a file-exists check per RAW) runs only at
startup, window focus and Capture One reopening. Each preview-state read is one SQL query (it was one
query per RAW).

### Arrival (book `06` §Arrival, `10A` MC-15/MC-19/MC-20, `10E` MC-32/MC-33)
1. A RAW lands under a capture root (NE20: the app-owned root while Capture One is not needed, see above; else
   `canon(<document folder>/Capture)`):
   - **Direct camera, Wi-Fi**: camera → `psm_infra::ftp` receiver (user `sessionmanager`, port 2121,
     passive 50000–50009, private peers) → staged as `.incoming/.<name>.part`, hashed → `LedgerService`
     (`services/camera_ledger.rs`, rules in `mechanisms/capture_ledger.rs`) decides session and final
     path (`<item folder>/<name>`; same bytes again → `.duplicates/`) → `camera_files::rename_exclusive`.
   - **Direct camera, cable**: the sidecar's Save-to-PC writes into `.incoming/sdk-<run id>/`; the
     `sdk.download_completed` event reaches the same ledger.
   - **Capture One tether**: Capture One writes the file; its `capture_done` hook (an AppleScript
     compiled from `hooks/capture_done.applescript.tmpl`) writes a JSON file into `<data>/spool/` and
     nudges the loopback listener (`infra/nudge.rs`); `Spool::drain` → `EditingEventsDispatcher`.
   - Fallbacks: `FsWatcher` on the capture root; startup scan (`ArrivalService::scan`); a scan when
     the watcher reports dropped events (`WatchEvent.rescan`, FSEvents "must scan subdirs").
   - **Thread (A10):** the capture watcher and `ArrivalService::tick` run on their own thread
     (`App.arrival_background`), never behind Capture One work; stability counts looks
     (`STABILITY_CHECKS` = 120), not wall time. With the background loop running, the arrival's
     Capture One follow-up goes through `DeferredFollow` (`follow.rs`): queued, then run by the
     loop (`flush` before `CaptureOneFollow::tick`); without it (tests) it stays inline. A16: the
     cheap part (`ArrivalFollow::arrival_noted`: style eligibility, wait for the variant) runs at once
     on the arrival thread, so the photo's `render_preview` job cannot render it before its Style.
   - **Filed files at once (DF5, CR12):** `ArrivalService::observe` takes a file the capture ledger filed — a
     `done` `camera_deliveries` row whose `final_path` is the file and whose `size` is its length
     (`Store::filed_delivery_size`) — at once, with no pending entry and no 1 s look (complete by construction,
     10E R-I27); every other file keeps the stability look. `filed_to_row_ms` then measures the watcher.
2. `ArrivalService` (`services/arrival.rs`): `is_candidate` (RAW extension, no dot-prefixed folder),
   `path_key`, attribute to the active session else Unassigned; inserts the photo **approved** (P66),
   a `capture_events` row, queues `original_preview` + `hash` jobs; emits `photo_added`.
3. Original preview: `rawpreview::EmbeddedJpeg` copies the camera JPEG → `previews/<pk>/original.jpg`
   (P58: Compose works on it at once). **A photo's file may be a JPEG** (an imported JPEG, or a picture brought
   back from the shop, H3 / MC-H4.6): the `original_preview` job (`OriginalPreviewJob`, `integrations/src/lib.rs`)
   picks `rawpreview::JpegSource` for a `.jpg`/`.jpeg` target (any case): the JPEG itself when its long edge is at
   most 1600 px, else a copy scaled to 1600 px (never enlarged, pixels never rotated); `orientation` = its EXIF
   orientation; frame = its pixel size (width/height swapped for orientations 5–8) adopted as `FrameSource::Camera`,
   which Capture One's first preview replaces (P58 rule). Every other extension takes `EmbeddedJpeg`. The watcher's
   candidate rule is unchanged: **a `.jpg` written into a capture folder is never an arrival** (RAWs only).
4. `CaptureOneFollow` (`follow.rs`): sets Capture One's current collection to the folder and calls
   `sync_folder` so the variant appears in seconds (P65); applies the Style once (`raw_state.style_applied_at`).
4a. **The quick picture (CR14 QP1–QP4, QP6; `services/quick_pictures.rs`).** At every exposure the ledger
   (`LedgerService::exposure_observed`, under the worker lock, after `bind_exposure`) keeps the live hub's newest
   frame (`LiveViewHub::newest`, no pull) as `<data>/quick/<exposure id>.jpg` + a `quick_pictures` row, unless there is
   none (`quick.none reason=no_live`) or it is older than `QUICK_MAX_AGE_MS` (2 s) at the exposure (`reason=stale`).
   The binding's events are held until the row is written, so the first read after `SessionChanged` already shows it.
   A photo meets its quick picture through its delivery (`camera_deliveries.final_path = photos.raw_path`, the
   delivery's `exposure_id`); at arrival (`ArrivalService::accept`, after `place_arrival`) and at a late match (the
   ledger, after `keep`) the photo takes the quick picture's size as P58's provisional camera frame
   (`adopt_frame`, `FrameSource::Camera`), so the embedded-JPEG job's frame is skipped. What a photo shows, first
   that exists: adjusted preview → quick picture → embedded JPEG → thumbnail (`phone_view::preview_file`, Mac
   `PhotoResponse.quick_preview_path`). Removed (row first, then file; `quick.dropped reason=`): when Capture One's
   preview of the RAW is committed (`PreviewService`, `preview`), and by `QuickPictures::sweep` at each exposure and
   at each ledger bind (start) when the exposure is past CS4a's window with no photo (`never_came`) or the row is
   older than `QUICK_KEEP_MS` (24 h, `expired`). The exposure's binding, placement and files are untouched.
4b. **The held framing carried (CR16 QF5; `services/quick_framing.rs::carry`).** Right after the quick frame is adopted
   (arrival) and for each photo already filed at a late match (the ledger), a framing saved on the exposure's quick
   picture before the photo (a `held_framings` row with revision ≥ 1 and no `photo_id`) becomes the photo's composition
   (origin `user`, the place row's `frame_by_hand`, so CS3 never re-frames it; `quick.framing_carried exposure= photo=`).
   In every case the row then records `photo_id` and the photo's composition revision (`photo_revision`), which QF4 (d)
   compares a later exposure save against. Nothing else of the arrival changes.
5. `PreviewService` (`services/previews.rs`): asks Capture One to `process` the variant with `PSM Preview`;
   the `processing_done` hook returns → `adjusted-<g>.jpg` + `thumb-<g>.jpg`; stale after an edit
   (`variant_adjusted` hook or settings-sidecar fingerprint), re-render after `preview_delay_s`
   (15 s, 10–30) or on window focus. `MirrorTag` writes the colour tag once the first preview exists.

### Review and history (book `06`, `05A` MC-30)
**Instant commands (CR21, book 11 "Instant actions, one standard"; `master_plan_corrections.md` §5 IA).**
`photos_classify`, `photos_delete`, `history_undo`, `history_redo` and `session_arrange_next` take `request_id:
Option<String>` and answer `rev`; each Tauri command only calls `psm_integrations::instant::{classify, delete, undo,
redo, arrange}`, which run through `instant::act`: the id's form (1–64 of `[A-Za-z0-9_-]`, else `invalid_value`), the
memory of outcomes (`psm_core::services::requests::RequestMemory`, keyed `RequestOrigin::{Phone(pairing), Mac}`; a
remembered id answers its first outcome, a refusal too, and does nothing again), the action, `rev = of(session)` read
after it, and one `action.done` log line. `instant::{session_view, template_view}` answer `session_get` /
`template_session_view` with their `rev`. **One classify rule (IA7):** `template_placement::classify` is what both
`photos_classify` and the phone's `POST /photos/<id>/classify` reach (a shot's photo → Condition or Main empties the shot
and makes it the current shot of the active session; an unreviewed photo goes to the group's end; one step labelled by
`label_classify`, the photo named first so undo makes it active). "Arranged" (`arranged::arrange`) no longer looks for
a next session.

**The session lane and the shown view (CR21·U2; IA1, IA2, IA5, IA6, IA11).** `apps/desktop/src/lib/instant/` holds what
both apps share: `arrangement.ts` (the arrangement rules moved from the phone: `taken`, `nextUntaken`, `settleCurrent`,
`applyDrop`, the choose / retake / move / classify / delete branches, over `Arrangement`, which the phone's
`PhoneSession` is as it is), `pending.ts` (`fold`, `dropWithDependants`, `settled`), `lane.ts` (`Lane`: one action at a
time per subject, ids `<page>-<n>`, `withdraw` for an unsent one) and `revisioned.ts` (`RevisionedRead`, the phone's
`SessionSync` moved; `phone/sync.ts` re-exports it). The phone's `predict.ts`, `arrange.ts`, `state.ts` import them
(no rule changed). On the Mac, `useWorkspaceState` keeps the open session's lane: A / C / ⌫ (keys, Stage buttons,
swipe, menu, drag) add an action and return at once (the next photo opens, the delete toast shows); `view` and
`template` are the stored session view and template view (each read through a `RevisionedRead`, answers offering their
`rev` with `actRevision`) with the pending actions folded by `features/workspace/instantWorkspace.ts::predictWorkspace`
(builds the arrangement from the session view's classification and position and the template view's slots and
`next_shot`, applies the shared rule, writes back P7's positions, the slots and `next_shot`). An answered action leaves
when both stored views are at its `rev`; a refused one leaves with what the prediction now refuses and with later
actions on the same photo (it goes back where it was), `toast.error(refusalText)`. Undo / redo (IA11) go through the
lane while the workspace is open (`useHistory.ts::registerUndo`): the lane records each own action's place before and
after (`placeOf`); undo puts the photo back and makes it active at once (an unsent action is withdrawn, a sent one is
followed by `history_undo` with an id); with no own action the undo is sent unpredicted.

**Every session action on the lane (CR22·U1, U2; book 11 decision 3; IA2, IA5, IA12).** `photos_reorder`,
`photos_move`, `photos_copy`, `template_drop`, `composition_set`, `composition_reset`, `composition_apply` and the
exposure framings take `request_id` too and run through `instant::act_on` (a `Subject`: `session:<id>`; a move or
copy is on the source photo's session, an exposure framing on the active session); `composition_set` / `reset` answer
`CompositionAnswerDto {composition, rev}` (the TS service unwraps `.composition`). `predictWorkspace` predicts each:
reorder (Condition, or the extras after the slotted Main photos), move (`applyDrop` removes the photos, `settleCurrent`),
copy (nothing changes here), template drop (a free photo onto a filled container is a retake: the occupant leaves;
else a swap), and the framings (the values over the stored row, `revision + 1`; Reset to the default shape read once
from Settings, `defaultRect`). Reorder / move / copy / drop settle by `rev` like the review actions; framings settle by
their answer (the answered row becomes the stored composition, no read). A newer framing of a photo withdraws its unsent
older one (IA12); the one in flight stays. `features/compose/useCompositionSaves.ts` puts the editor's saves on the lane
(`FramingLane`); only the photo's newest end reaches the editor; a refusal toasts `Not saved: …` (Apply: `Not applied:
…`, Reset: `Not reset: …`) and the editor snaps to the stored row. Framings, reorder, move and drop clear the lane's
undo record (an undo after them is sent unpredicted). Template Back / Shift back still run outside the lane.

`commands/photos.rs` → `ReviewService`/`PhotosService` (`services/review.rs`, `photos.rs`) →
`mechanisms/position.rs` → `History` (`services/history.rs`, in memory, 25 steps, labels "Approve 02"…)
→ events `photo_changed`/`session_changed`/`history_changed` → UI `useWorkspaceState.ts`, `useHistory.ts`;
Edit-menu items via `edit_menu_set` and the `edit_menu` event. Deny (P66): `photo_denials` row; the
undo window closes at the next completed publish or after 24 h; `StorageService` then deletes the RAW,
previews, masters, outputs (rule `denied`) and `History::retire_photo` drops steps naming it.

### Compose and render (book `10D`)
Editor: `apps/desktop/src/features/compose/` (`geometry.ts` mirrors `mechanisms/composition.rs`, proven
on the same `composition_cases.json`; `machine.ts` gestures; `refit.ts`, `snapping.ts`) → commands
`composition_set/apply/reset` → `CompositionService` → `compositions` row (revision++, `origin=user`).
Render: `ExportService` asks Capture One for the **master** (`PSM Master`, once per RAW, cached at
`masters/<pk>/master-<adjusted_gen>.tif`; `PrepareMastersService` does this in the background once a
session is Ready and Capture One is idle, P69) → `render_output` job (`integrations/render_output.rs`
→ `infra/imaging/render.rs`: turn, flip, straighten, crop, resize, JPEG 4:4:4 sRGB with `output_format`
`{long_edge, quality}`) → `outputs/<pk>/<uid12>-<slot>-g<gen>-r<rev>-<format_key>.jpg`. Recipes are
checked and repaired before each render batch (10F §5).
**The provisional frame (P58, CR14 QP4).** A composition is fractions of a frame. Until Capture One's preview measures
it, the frame is a camera one (`frame_source` `camera`): the quick picture's size (1024 × 680, the live frame) when the
photo has one, else the embedded JPEG's. Capture One's frame replaces it keeping the fractions; `refit_rect` restores a
shape-constrained rect that no longer validates; the other orientation remakes a default framing and turns a framing
made by hand into `needs_review` ("Re-frame"). So a crop made on the quick picture is the real photo's crop.
**Framing before the photo row (CR16 QF1–QF6, `services/quick_framing.rs`).** A shutter on its way with a quick picture
offers a framing on the quick frame: its `held_framings` row's values, else **the start** —
`template_placement::arrival_framing` (CS3's frame plan for the binding's container presets, completed by
`mechanisms::template::first_rect`, the same function `adopt_frame` completes a frameless composition with), so the start
is exactly what the photo would get at arrival. It is shown as the phone's `QuickRef.composition`/`revision` and the
Mac's `IncomingShot.framing`. Saves (`QuickFraming::save`/`reset`; the phone's `POST /exposures/<id>/composition[/reset]`,
the Mac's `exposure_composition_set`/`_reset`): 404 unless the exposure is the active session's with a quick picture or a
held row; values validated on the quick frame (400); revision = the held one (409); no photo yet → stored on the row
(revision + 1, `SessionChanged`, `quick.framing_saved`); the photo exists (QF5 recorded it) → saved to the photo through
`CompositionService::set_at_revision`/`reset_at_revision` at the recorded `photo_revision` (409 when the photo's framing
changed after arrival), the answer's revision is the photo's. A reset stores `composition::reset_values` (the photo
reset's framing). Rows go only with QP6's sweep (never came, 24 h) and 24 h after `updated_at`, never at Capture One's
preview.
**A framing always fits its frame (CR20 FR1–FR4; 10G §15).** A stored composition with a known frame always passes
`validate(values, frame)` (the Mac's `geometry.ts` and the phone's `ReframeEditor` stop every move `validate` refuses,
so a stored rect failing it could be neither zoomed nor moved). The fit is `services::composition::fitted` →
`refit_rect` (a valid rect is returned bit-identical; else the locked ratio about the centre, shrunk until valid). It runs
where a frame changes or values cross frames: `adopt_frame_tx` (the first frame of a carried rect, Capture One's frame
replacing a camera one, **a compatible master replacing the size** — fractions of a 3:2 preview are ~1.9 px off a split
on the 9504×6336 master); QF5's `carry` (held values fitted to the photo's stored frame); QF4 (d) (a quick-picture save
after the arrival fitted to the photo's frame before `set_at_revision`). The `needs_review` branch keeps its rect for the
person to re-frame (P28). **At every App build** after `backfill_compositions`, `Store::repair_compositions` fits the
`ok` compositions stored failing `validate` (rect columns only: no revision, origin, history step or session change).
Logs: `composition.refit`, `composition.repaired` (`05_working.md`).

### Export (book `07` §Completion, `05A` MC-8)
`export_run` → `ExportService::run` (`services/export.rs`): refuses with `needs_review{photos}` if a
composition needs re-framing; stages outputs (cached or freshly rendered) in a hidden folder beside
`<export folder>/<folder key>/`, writes `item.json` + `manifest.json`, swaps in (`infra/export_fs.rs`).
Progress event `export_progress{done,total,state}`; `state=waiting` while Capture One is not ready.

### Publish (book `07`, `07A`, `09`, `09A`; narratives P64, P65, P69)
1. `publish_preview` builds the confirmation (frozen main/condition lists, attribute diff, removals);
   `publish_confirm` writes `publish_runs` + `publish_items` (H1) and queues `publish_step` jobs on
   the **publish runner** (`App.publish_jobs`, own thread).
1a. **The page view (CR27 PV1).** `publish_page_photos` → `PublishService::page_photos(session_id)` = the first
   part of `split` (`frozen_main` over the session's local photos: Main in workspace order, then unreviewed; no
   details-only short cut). It is the only rule for what the workspace's page view shows; none in TypeScript.
2. `PublishService` (`services/publish.rs`) runs the steps `prepare` (create the product for a local
   item, with stock if chosen; export = masters + outputs) → `upload` (`staged_uploads_create_many`,
   4 uploads at a time, `product_create_media_many`, `file_create_many` for condition files, poll) →
   `update` (gallery reconcile MC-12, metafields MC-13, damage report MC-14, title/type/tags/
   description/inventory read-back, then the search texts: `update_seo` in `services/publish.rs`,
   writer master plan WC8.4 — only when a frozen `product.seo_title` / `product.seo_description` is
   non-blank; reads `product_seo`, writes both fields in one `update_seo` only when one differs
   (trimmed), never clears a field without a frozen value, reads back and fails with
   `attribute_verification` naming the key) → `done` (`published_at`, backup). Each step is idempotent and
   resumes after a crash (H4); `photo_links` rows track per-photo upload state and remote ids.
   **The completion to Manager (MG7; MC-MG12 §1).** `confirm` freezes the current photographer into
   `publish_items.frozen_worker` (`PublishWork::frozen_worker`, wired by `PublishService::set_work`). The `done`
   step's `Store::complete_publish_item(…, completion)` inserts one `work_completions` row (`pending`) **in the same
   transaction** as `published_at`, and only when tracking is on with a stored key and a photographer was frozen
   (`services/work/outbox.rs::new_completion`); a failed commit writes neither.
2a. **Details-only publish (H4, MC-H3.6).** For a session whose item is `Remote(_)` (archived or shop-only;
   an `Unknown` adopted item is read first with `RemoteItems::ensure_record`, a press, wired by
   `PublishService::set_remote`) `preview` answers no photos, no thumbnails, no announced removals,
   `create_item` false and `details_only` true, with no `item_get`; `confirm` (the P62 refusal is gone)
   freezes empty photo lists, skips the in-transaction photo comparison and stores
   `publish_items.details_only = 1` (migration 021). The run reads the flag from the stored item on every
   resume: `prepare` and `upload` do nothing, `update` skips the gallery block (`update_gallery`) and leaves
   every media-list value (the condition photos) out of the writes (`update_details`); title, type, tags,
   description, metafields and search texts are written as for any publish. The item stays remote.
   **Rows (MC-H3.7):** with `with_remote`, a remote row counts its record (`RowPictures::remote_row`, from
   the one `remote_covers` read: gallery / condition counts), `unreviewed_count` 0, and its status input
   has `main_count` = gallery, `unreviewed` 0, missing previews 0 (`ready_session_ids` keeps the raw input);
   the label is the publish label while a publish is running, held, failed or cancelled, else `Archived`
   (archived rows via `cleared_sessions`, also without `with_remote`). A `Remote(ShopOnly)` row whose
   label is `Archived` has the status `Published` (MC-H3.7A, 09C §14.3; the private `row_status` in
   `services/sessions.rs`), so it counts and filters as Published in `list` and `page`; while a publish of
   it shows through, its status is `derive_status` as for any row.
2b. **Dimension drawings (ID4, master plan illustrator §5 PB).** Only while
   `integration.dimension_illustrations_key` is set (the adapter's `dimension_illustrations_key()`; the
   wiring hands `PublishService::set_drawings` the illustrator's folder; `PublishDrawings::delivered_path(sha, format)`
   gives a delivered file's path from its sha and format, `IllustrationFiles::delivered_path` behind it).
   The adapter maps that key, when it is a `list.file_reference`, to `media_list` in group
   `dimensions` (no form step; the session's Dimensions strip is its editor); health says
   `dimension_drawings_field_missing` / `_not_file_list` otherwise, and Settings → Shopify shows the
   status pill (`dimension_drawings_field_status`). `preview` counts `drawings_sent` /
   `drawings_approved_now` / `drawings_flagged_now` / `drawings_not_ready`
   (`mechanisms/illustrations.rs` `sendable` / `not_ready`, PA1), and (UCo CP.6) `drawings_lines_missing`: the sent
   drawings among `PublishDrawings::lines_missing(session)` (the illustrator's cards with a non-empty `unplaced`;
   `IllustratorPublishDrawings` gets the illustrator in a `OnceLock` once `build_research` ran), read at preview only,
   outside any store transaction (one `illustrator.listed` line per item with drawings); no illustrator or a failed list
   → 0 and one `psm::publish` warning. The confirmation never reads it. `waiting(session)` (DS6) is read by both and
   fails closed. **Before freezing (DS9, MC-DI13):** `drawing_partition` (preview and confirm) first asks
   `PublishDrawings::bring_up_to_date(session)` (`ResearchService::illustrations_bring_up_to_date`, `Purpose::Publish`):
   what differs from the present plan is composed with no call, whatever runs are open, and the ids whose file still is not
   what the plan says are held back with the waiting ones (not ready, not sent). An error stops both. Only the exported
   views are sent (`drawing_size::exported_views`); a detail view is neither sent nor counted; a published session with no
   drawing on the sheet (`PublishIllustration.on_sheet`) that did not change sends its old files as they are. `confirm`
   partitions last before its transaction and refuses with "publish preview changed; review again" when a drawing was
   replaced in between. A file named in `frozen_illustrations` of an unfinished publish is not removed
   (`research::store::sha_in_use`), so a retry sends it; a drawing replaced meanwhile counts as a session change
   (`put_illustration`), also before the first publish has ended. `confirm` approves each kept drawing
   in its transaction (`StoreTx::illustrations_approve_for_publish`, `approved_by='publish'`) and freezes
   `publish_items.frozen_illustrations` (`[{illustration_id, webp_sha, format}]`, guide view order; DS5, MC-DI13:
   `format` is the row's `illustrations.file_format`, `webp` or `png`, and an entry frozen before DS5 has none, which
   `FrozenIllustration`'s serde default reads as `webp`). After commit it emits
   `IllustrationsChanged` and logs `publish.drawings_approved`. The
   `upload` step, after the condition photos and also for a details-only item, sends each frozen drawing
   without a `ready` link one after the other: `staged_uploads_create_as(.., format)` with the frozen format
   (`UploadFormat::{Webp, Png}` from `DeliveredFormat`) and
   `upload_name::illustration_stem` (`<folder key>-dim-<NN>-<12 hex>.<webp|png>`; the stem never depends on the
   format), PUT, `file_create_many`, `poll_file`; `illustration_links` rows (role `attribute:<key>`, one per
   illustration and delivered-file SHA) make it resumable, and a staged/uploaded link is adopted by name
   (`matches_as` with the frozen format; the Shopify adapter's `list_files_by_name` also accepts an alt
   `<stem>.jpg|.webp|.png`). `update_details` writes the
   key's file list (link ids in frozen order) beside the damage report only when it differs from
   `file_list_readback`, and verifies through that readback; an empty frozen list writes nothing. A key not
   mapped in the shop skips the drawings and the done notification adds "Dimension drawings were not
   published: <health sentence>". A new `webp_sha` on a published session records one A10 change in
   `research::store::put_illustration` (PB.6, CR33 PD2): kind `drawing` for a run's delivery
   (`DrawingChange::Delivered`), `drawing_redrawn` for a no-call redraw (`DrawingChange::Redrawn`); never `app`.
3. Waiting: a Capture One "not ready" error (`mechanisms/backoff.rs::editor_wait`) requeues with
   backoff 1/2/4/8 s then 15 s, label "Waiting for Capture One…", gives up after 10 min with a plain
   sentence. `publish_cancel` stops after the request in flight; `publish_activity` feeds the popover.
4. Shopify specifics: `ShopifyAdapter` over `graphql.rs` documents; token from `auth.rs`
   (client credentials, memory only); `api_version` from settings (default `2026-10`); files found by
   name (`FILES_BY_NAME`), inventory via `LOCATIONS`/`PRODUCT_SET`/`INVENTORY_READBACK`.
5. Log line at the end: `publish.timing item=<sku> masters_ms= outputs_ms= upload_ms= shopify_ms= total_ms= masters_reused=n/m`;
   the SEO step logs `publish.seo item=<publish item id> written=<bool>` (W5).
6. Search texts (W5): `product.seo_title` (Text) and `product.seo_description` (Textarea) are built-in
   Product fields, **always present** (`ALWAYS_PRESENT` + `append_always_present` in
   `services/attributes.rs`, applied by `layout_keys`, `form_get`, `presets_get`); read from the linked
   product as `integration` rows like the description (`RemoteValues.seo_*`, Shopify `seo` through
   `adapter::seo_of`); `CommerceAdapter::product_seo` / `update_seo` (`PRODUCT_SEO_READ`,
   `PRODUCT_UPDATE_SEO`; evidence `shopify_admin.md` §SEO search texts).
7. Restoration done (W6, writer master plan WC8-R): `local.restoration` (MultiChoice, 14 fixed choices
   `RESTORATION_CHOICES`) is a built-in **Condition** field, always present at the end of the Condition
   step (`ALWAYS_PRESENT`; with no stored preset, `active_definitions` lists non-Product built-ins after
   the shop's fields). App-local: never published (`write_set` only walks the shop's definitions), never
   researched (`rules::write_table::never_written`), in `item.json`. The writer sees it as a field and
   post-check rule 11 (`HitCode::Restoration`, phrases `writer::defaults::RESTORATION_PHRASES`) requires
   each chosen step in the condition report.

### Camera runtime, sidecar protocol, FTP receiver (book `10E` MC-31…MC-33; `native/camera-sidecar/README.md`)
- **One `CameraRuntime` per process** (`camera/runtime.rs`), created in `App::open_with_adapter_bind`
  and kept across settings rebuilds (R-I18); `bind(AppBinding)` connects it to the current App's store,
  health, events, capture root, editing provider, gate.
- Support installed? (`camera/support/mod.rs::installed`: `<data>/camera/sony/<ver>/` holds the seven
  Sony dylibs matching `native/camera-sidecar/manifest/sony-2.02.00.json` plus a copy of the bundled
  sidecar, re-signed ad hoc with `disable-library-validation`) → `Supervisor` spawns
  `camera-sidecar auto --save-dir <capture root>/.incoming/sdk-<run id> --usb-product-id …` (the helper
  is restarted when the document changes, P63); restart backoff 1/2/4/8/16 s then 30 s. Not
  installed → `CameraViaCaptureOne` is the provider.
- Protocol (`sidecar/protocol.rs`): stdout one JSON event per line (`camera.discovered`,
  `transport.state`, `connection.ready`, `session.lost`, `capture.*`, `usb.*`, `sdk.download_completed`,
  `ssh.fingerprint`, …), stdin one command per line (`credentials` first, then `capture`, `props`,
  `ftp-status`, `status`, `usb-retry`, `quit`); `client.rs` correlates command ids with outcomes.
  Fixture lines: `sidecar/fixtures/*.jsonl`; the test double is `testkit/src/bin/fake_sidecar.rs`
  replaying `testkit/src/fixtures/sidecar_scripts/*.txt`.
- `DirectCameraAdapter` (`direct/adapter.rs`) turns events into `CameraStatus` and the health codes it
  owns; `camera_files_not_received` belongs to the ledger watchdog. Fingerprints: the sidecar reports
  an unpinned Wi-Fi host key → `camera_fingerprint_pending` event → Settings/header card → confirm
  pins it under `<data>/camera/fingerprints/`.
- **The reach check (DF1, CR12; `native/camera-sidecar/{include/crlab/reach.hpp, src/reach.cpp}`).** Before a cached
  (`direct-ip:`, P63) Wi-Fi connect, `SdkCameraAdapter::connect` makes one non-blocking TCP connect bounded by
  `kReachTimeoutMs` (3 s) to port 22 (SSH: `ssh_user` set, the fingerprint is fetched first) else 15740 (PTP/IP):
  no answer, `EHOSTUNREACH`, `ENETUNREACH`, `EHOSTDOWN` → `ConnectResult {ok: false, fatal: false, message: "camera
  not reachable"}` and the event `connect.unreachable {transport, port, duration_ms}` (logged by the Mac as
  `camera.event connect.unreachable …`), with no SDK call; P63's recovery then tries again. Refused or connected →
  the connect runs as before. Enumerated endpoints are not probed. Tests inject the probe (`set_reach`).
- **The helper's end (CR18 HE1).** The helper reads its stdin through one reader (`StdinGuard`,
  `native/camera-sidecar/{include/crlab/eof_guard.hpp, src/eof_guard.cpp}`), the credentials line included; at the end of
  its input it queues `quit` and ends itself `kHelperEofExitMs` (2 s) later if the orderly quit (stop live view, release
  the SDK) has not finished. So a helper outlives a quit, crashed or force-quit app by at most 2 s.
  `camera-sidecar version` names its build (`"build":"<git short 12>[-dirty]"`, HE2; the release checks it).
- **Leftovers at start (CR18 LO1–LO3, `camera/leftovers.rs`).** Once per `CameraRuntime`, just before its first helper
  spawn (`spawn_helper`, `std::sync::Once`): one `ps -axww -o pid=,ppid=,args=` listing
  (`psm_infra::process_end::listing`); every process whose argument line begins with `<data root>/camera/sony/<one
  segment>/camera-sidecar` (then the end or a space), other than this process, is ended by `process_end::end` (SIGTERM,
  1 s, SIGKILL, 1 s, else `stuck`) and logged `camera.leftover …`. In the suite a second runtime on the same data folder
  (`TestApp::kill_and_restart`) therefore ends the first runtime's helper if it is still running.
- **The held focus, the retry and the bound (CR19 FH1–FH3, NR1–NR4; `native/camera-sidecar/{include/crlab/
  shutter_control.hpp, src/shutter_control.cpp}`).** `ShutterControl` decides every half-press (S1), press, wait and
  report through `ShutterOps` (SDK build: `CameraSession`'s ops in `camera_capture.cpp`; ctest `shutter_control`: a
  scripted fake on a manual clock). A focus job with `af=1` whose verdict is `focused` keeps S1 locked (the **hold**,
  `focus.hold started`); it ends (S1 Unlocked once, `focus.hold ended reason=`) at the shutter, a new focus job, 10 s
  (`kFocusHoldMs`, the focus thread's tick ≤ 25 ms), the live view stopping (`LiveRunner::stop`), the camera's AF status
  `unlocked`, or an exposure with no capture pending. SDK callbacks (`OnWarning`, `OnWarningExt`) only mark state; every
  S1 write and press is made under `ActionLock`. A capture on a live hold presses without focusing; no exposure within
  `kRetryAfAfterMs` (1.5 s) → the hold ends and the capture is pressed again once with focusing (`capture.retry_af`,
  `skipped:true` if the first exposure came during that AF wait). A focusing press with no exposure within
  `kExposeWaitMs` (1.5 s) → `capture.not_exposed` and the pending entry is forgotten. The command loop finishes a
  capture before reading the next command. The association list lives in the control (latest release, as before); a
  retried capture's second exposure within `kRetryTailMs` (3 s) is `association: "retry_second"` with its capture id.
- FTP receiver (`infra/ftp/`): started by the runtime with the Keychain password; a port change in
  settings reopens the listener in place. The "last upload address" (P68) drives the
  `camera_address_changed` health item (`services/camera.rs`).

### Take-back of the camera from Capture One (book `10E` MC-34; P48, P54, P57, P60, P63)
`camera_take_back` (or automatic on cable plug-in, setting `camera.auto_take_back`) → `TakeBackService`
(`direct/take_back.rs`): preconditions (`camera_take_back_availability`: no arriving file, no expected
photo, no running export/publish/preview render) → hold the `LaunchGate` → save the document → ask
Capture One to **quit** (`jxa/quit.js`; never kill) → `usb-retry` to the sidecar and wait for the USB
session → relaunch Capture One (`open -g -a`) → reopen the document → release the gate (NE20: the relaunch
step only while `editing_needed`). While the gate
is held, every script in both lanes (`gate.rs`) is refused with `editor_launch_deferred`; `is_running`
is answered from the process list. At app start `StartOrder` (`direct/start_order.rs`) delays the first
Capture One launch until USB had its chance. `ownership.rs` names the holder (`ptpcamerad`, known programs).

### Storage and retention (book `10F`; P61, P62, P66)
`StorageService` (`services/storage.rs`, own thread): skips the tick while a capture, upload, render,
take-back, export or publish runs; deletes at most a batch per tick; rules in `mechanisms/cleanup.rs`
(duplicates ≥ 24 h, copied preview exports, unneeded masters, budget `storage.min_free_gb`) and
`mechanisms/retention.rs` (items published-and-clean for `retention_days_after_publish` days, after
`RetentionService` verified Shopify still holds every published image; `item_retention.keep_files` pin;
`archived_images`, the record a remote item is shown from, H4). Every deletion logs `storage.cleared rule=… path=… bytes=…`.
H1 (10H): retention never clears a shop-only item, nor an item brought back after its last completed publish
(`RetentionInput.shop_only`, `restored_at`); the verification records each picture's size (`archived_images.bytes`)
and is not started for further items of a scan while the call budget is low (`must_wait`, scan requested again).
**DF3 (CR12): blocked items.** `retention::verify` answers `ProductGone` (the shop's `media_readback` → `NotFound`)
or `Missing(MissingImages {not_uploaded, no_media_id, not_on_shop})` (per expected image of the latest Done publish:
its link not `ready`; ready without a media id; a media the shop does not list). Neither can change without a new
publish, so the item is **blocked** (`item_retention.blocked_reason` `product_gone` | `images_missing`,
`blocked_seq` = the session's `published_seq`, `blocked_missing` = the count the text names; `ensure_retention_columns`):
one `storage.not_cleared item=… reason=…` line at blocking, the health text (`storage::blocked_text`) on every scan
while it is blocked, no shop read until `published_seq` changes (then the block is lifted and the item verified
again). Persisted, so a relaunch does not ask again. Any other failed read keeps `VERIFY_RETRY` (900 s).

### Remote items (book `10H`; master plan `master_plan_archive.md` §4, §5 MC-H3, MC-H5; H1)
**The shop-pictures fact (MG3, MC-MG10 (c)).** `item_retention.shop_pictures_at` is written once, by the first-open read (`ensure_record`) that found pictures; Refresh, bring back, clearing and SKU edits never clear it. The work tracker's published? reads it (an adopted item with shop pictures is published-item work).

An item is **remote** when its pictures are only in the shop: **archived** (`item_retention.cleared_at` set) or
**shop-only** (adopted from the search, linked, its session has no photo row, and its first read found pictures).
`mechanisms::remote::remote_state(RemoteInput)` is the one rule (`Store::remote_input(session_id)` reads its input in
one query); `Unknown` = adopted and not read yet. The **record** of remote pictures is `archived_images` for both
kinds (gallery then condition, each by position, with `bytes`); `item_retention.remote_checked_at` says it was read.
`RemoteItems` (`services/remote.rs`, `App.remote`, also in `AppHandles`; always present, `Local` without an
integration): `ensure_record` (the first-open read, one `media_readback` under one lock), `refresh` (Refresh from the
shop: remote items only, else `NotRemote`; record replaced with `cleared_at` kept, stale `remote/<item>/cover-*` and
`archived/<item>/*` cache files deleted, names by `retention::archived_file_name`), `queue_record` + `run_pending`
(the background step, thread `remote_background` started with the startup work like `storage_background`; queued
reads wait while `must_wait(budget())`, logged once as `remote.budget_wait available= maximum=`). **The call budget:**
the Shopify adapter keeps the newest `extensions.cost.throttleStatus` of every answer (also throttled ones) and
`CommerceAdapter::budget()` projects it (`projected`); background work checks `must_wait` (below 25 %), a press never
does. The adapter also has `media_urls` (one `nodes(ids:)` query per 25 ids) and `fetch_original` (full size);
downloads answer `Error::ImageGone` on 403/404 (`HttpTransport::download` returns the status).
**Row pictures (H2, MC-H1).** One rule for every list and search answer, `RowPictures::row_picture` (read once per
answer by `RemoteItems::row_pictures`, `Store::remote_covers` = one query for every session): main photo 1's
adjusted preview if its file exists, else its original preview if its file exists, else, for a remote item whose
cover picture (first gallery picture of the record) is not gone, `previews/remote/<item>/cover-<12 hex>.jpg` if it
exists (`cover_pending` when it does not), else none. **No path whose file is missing is ever handed to the screen**
(M-H4); without `with_remote` `SessionsService::list` applies the preview half only (`remote::local_picture`).
**The queue:** `request_covers(CoverSource {Page, Search}, sessions)` replaces that source's not-started cover
downloads with the pending ones and returns at once; `run_pending` takes them as one batch, at most
`PARALLEL_DOWNLOADS` (4) at once (`std::thread::scope`), each `fetch_image(url, COVER_EDGE 320)` → `<name>.part` →
rename → the item's other `cover-*.jpg` deleted → `AppEvent::PictureReady {Cover {session_id}, path}` (window event
`picture_ready`). **Stale rule:** a download answering `ImageGone` is stale; after the batch, when `must_wait` allows
(else kept for the next step: `Waiting` only when nothing else ran), the stale media ids not asked for in the last 10
minutes (`REFRESH_COOLDOWN_MS`, monotonic, in memory) go to `media_urls` in chunks of 25; a found address is stored
(`update_remote_urls`) and retried once, a missing one stores the picture as **gone** (empty URL: never downloaded
again until the record is replaced) and puts the item on Health `remote_picture_gone` (`1 picture is no longer in the
shop: <SKU>`); any other download error is logged only. The item leaves that Health item when its record is replaced
(first-open read, Refresh from the shop) or its session is deleted (`forget_item`, which also removes
`previews/remote/<item>/` and `previews/archived/<item>/`; no shop call).
**Pages and search pictures (H2, MC-H2).** `SessionsService::page(filter, query, created_from, only_ids, page)` (command
`sessions_page`, the Sessions page only) filters `list`'s rows (time filter, "To review" ids), cuts them to `PAGE_SIZE`
(25) by `mechanisms::remote::page_of` (clamped, at least one page; groups keep their `total`) and requests the page's
pending covers; `sessions_list` stays unpaged for the other callers. `items_search` answers each local result's row
picture and session (`RemoteItems::item_pictures`, pending covers requested with source `Search`); `items_search_shop`
keeps the shop's `featuredMedia` address (`ItemsService::search_shop_pictures`) and answers
`previews/remote/search/<search_name(url)>` when it exists, else queues it (`search_picture`: `fetch_image(url,
SEARCH_EDGE 160)`, `PictureReady {Search {external_id}}`; a gone picture is dropped, never refreshed). **The search
cache** is one flat folder capped at `SEARCH_CACHE_LIMIT_BYTES` (200 MB): after each write the file's modified time is
set to the app clock and `evict` deletes the oldest files (name ascending on a tie) until the folder fits.

**Bring back (H3, MC-H4; `services/bring_back.rs`, `impl RemoteItems`).** `RemoteItems::bring_back(session_id)`
(`RemoteItems::new` also takes `editing`, a `capture_root` closure and `history`; `App::build` passes a closure that calls
`editing.inspect_document()` and canonicalizes its capture root, **uncached**; NE20: while Capture One is not needed, the app-owned root instead, and the pictures go into the root that already holds the item's folder): (1) preconditions in order: an
integration (`NoIntegration`), state `Remote(_)` (an `Unknown` item is read first with `ensure_record`) else `NotRemote`,
no bring back of the session running (in-memory mark with its progress, `bring_back_progress`; cleared on every exit;
`BringBackRunning`), the latest publish not in held/prepare/upload/update/describe, the capture root known, no record
picture gone (each a `BringBackFailed {reason}`); (2) names `mechanisms::remote::bring_back_names` in
`<capture root>/<folder key>/` (`taken` = a photo row of any session has that canonical path; a store error fails before
any download); (3) every picture `fetch_original(url)` → `<name>.part` → rename, at most 4 at once, 1 + `DOWNLOAD_RETRIES`
(2) tries, a body not starting with `FF D8 FF` is a failed try; `ImageGone` → one `media_urls` for the stale ids (no budget
wait), the new address stored and tried with the full tries, none found → stored gone and `<n> photos are no longer in the
shop`; `AppEvent::BringBack {Running, done, total}` after each file (window event `bring_back_progress`, `onBringBack`);
any picture missing → **every file this attempt wrote is deleted**, nothing imported, `BringBack {Failed}`; (4)
`Store::bring_back(BringBackInput)` — **one transaction**, run inside `History::retire_session`'s `act` (the session's undo
and redo lists go): the session's earlier rows retired (deleted, no position, preview paths null, `raw_missing`, links for
the item deleted, `photo_places.released = 1`), one photo per file (canonical path, SHA-256, `source import`, composition
`original` with rect (0,0,1,1) revision 0, `raw_state` row, jobs `original_preview` + `render_preview`; in a templated
session main *k* placed by hand in container *k*), one `ready` link per photo (role `gallery` or
`attribute:<condition key>`, the stored `raw_state.retouch_gen`, revision 0), `item_retention` `cleared_at` null and
`restored_at` now; **`change_seq` untouched**; (5) `editing.sync_folder(folder)` (failure → `synced = false`),
`BringBack {Done}`, `SessionChanged`. No style, no colour tag, no shop write (M-H1), no editor delete (M-H2).

**The remote view and activation (H4, MC-H3.2–5, .8; replaces P62's archived view).** `RemoteItems::view(session_id)`
(command `session_remote_get`, `commands/remote.rs`) is a read plus a queue push, never a download and never a shop
call: `None` without an item; `Local` → no pictures; `Unknown` → no pictures and the first-open read queued; `Remote(_)`
→ the record's pictures, each with `previews/archived/<item>/<role>-<NN>-<12 hex>.jpg` when that file exists (`gone`
when its URL is empty), `bring_back_bytes = estimate_bytes(record)`, `check_failed` (the last first-open read failed;
in memory, cleared by a successful read) and the running bring back's progress. Missing files are queued as `View`
downloads (a new view of a session replaces only that session's not-started ones) and run in `run_pending`'s batch
like covers: `fetch_image(url, ARCHIVED_IMAGE_EDGE 1600)`, 4 at a time, the same stale rule, `PictureReady {Remote
{session_id, role, position}, path}`; a queued download whose file already exists is skipped. A failed queued
first-open read emits `SessionChanged` only when `check_failed` turns true (the screen reloads on it and its view
queues the read again). `session_remote_refresh` = `refresh` then `view`; `session_bring_back` = `bring_back`.
`item_keep_files_set` answers the remote view (`RemoteItems::set_keep_files`). **Activation:**
`SessionsService::activate` and `claim_target(Some(id))` read the state first (`with_remote`, else the store when the
service has a commerce integration) and, for `Remote(_)`, answer at once (`Ok` / `false`) with no editing call, no
camera target and no change of the active session; `session_activate` attaches `with_remote(app.remote)`. Every other
state activates as before. **Other readers (M-H4):** `SessionsService::view` answers no photos (nor compositions or
upload states) for a remote session; the conversations' attachable photos carry a preview path only when its file
exists (`remote::local_picture`); a media-list attribute write is refused with `FilesCleared` for a remote item
(`AttributesService` reads the state from the item's session when an integration is set).

**Delete session (A17, owner 2026-11-18; Session Manager only, never Shopify).** Commands
`session_delete_preview` / `session_delete` → `psm_integrations::session_delete` (when photos are filed
into the session: `CAPTURE_TARGET_ORDER` claim + `deactivate`, so Capture One leaves it; failure only logged)
→ `StorageService::delete_preview` / `delete_session` (`services/storage/session_delete.rs`, a child module
of the storage service: it holds the clean-up worker's lock and drops the item's queued files). Under
`History::retire_session` it checks the guards again, moves the filing target off the session, sends each
path to the `ports::trash::Trash` (infra `MacTrash`: `NSFileManager trashItemAtURL`; the suite's
`FakeTrash`, registered per app by `psm_integrations::with_test_trash`), then the item's export folder and
the capture folder when only Capture One's data is left, and only when every file moved calls
`Store::delete_session_rows` (`infra/sqlite/session_delete.rs`, one transaction, research tables by name
when they exist).

**Photo files follow their session (A21, owner 2026-11-18).** `psm_integrations::photo_files` wraps every
change of a photo's session: `photos_move` → `move_photos` (refused up front with `Error::FilesBusy` while
an export or publish step of a session involved runs), `photos_assign_unassigned` → `assign_unassigned`,
`history_undo`/`history_redo` → `after_history`; each then calls `StorageService::place_files`
(`services/storage/photo_files.rs`, a child module like `session_delete`: under the clean-up lock, per
misplaced photo it moves the RAW, `CaptureOne/Settings*/<name>.*` and `CaptureOne/Cache/**/<name>.*`
through `StorageFs::rename` (never over an existing file; on failure what moved goes back), the app's
path-keyed preview/master/output folders, then `Store::relocate_raw` (one transaction: photos with
their preview paths, `raw_state` with its key, change reasons, jobs); the editor's queued renders follow
(`EditingProvider::raw_moved`), a RAW it is rendering waits (`rendering`). Capture One is then asked to
re-read both folders (`sync_folder`; the capture root's collection when the target has none yet). A RAW
another session uses (a copy) or outside the capture root stays. Commands `session_files_misplaced` /
`session_files_fix` back the ⋯ menu's **Fix photo files location** (shown only when needed). The adapter
also asks Capture One to re-read a folder (once a minute at most) when a photo on disk is not in its list
of that folder (`variant_background` → `resync_folder`).

### Conversations with Pricing (book `09B`; contract MC-C1 in `docs/implementation/master_plan_conversations.md` §5; C1)
- **Port and vocabulary:** `crates/core/src/ports/conversations.rs` (`ConversationsProvider`: `stores`, `unresolved`,
  `conversation`, `events_after`, `post_message`, `mark_answered`, pure `describe`, pure `attribute_key` (C4: a quote's
  field name → the form's key; the mapping lives in `BeyoPricingAdapter::attribute_key`, H7); `ConversationStore`, one
  transaction per method, with C4's read `form_keys(session_id, integration)` = the form's field keys of the session's
  item, over core's `services::attributes::form_keys` (`layout_keys` restricted to active definitions, as `form_get`
  shows them); `ConversationSettingsSlot`), `domain/conversation.rs`, `mechanisms/conversation_rules.rs`
  (`check_backoff`, `unread`/`has_news`, `entering_read_mark`, `notice_lines`).
- **Quote chip jump (C4):** `ConversationsService::view` fills the view-only `ConversationView.jump_keys` (message id →
  key) when the conversation's session is on this Mac and `form_keys(session, integration)` has the key `attribute_key`
  gives (`integration` = `settings.integration.kind`, handed to the service at build); never stored. The command maps
  it into `quote.jump_key`; `QuoteBlock` makes the chip a button only when the conversation's session is on screen, and
  its click (`openField` in the conversations context) opens Details at that field (`FormDialog` `field`, a counter so
  every click jumps; a field the form has wins over the A19 AI-review landing).
- **Adapter:** `crates/integrations/src/conversations/beyo_pricing/` — `BeyoPricingAdapter` over `PricingHttp`
  (`transport.rs`; `ReqwestPricing`: own worker thread and runtime, connect 10 s / total 20 s, the key only in
  `Authorization: Bearer`), wire types `types.rs` (camelCase, unknown fields ignored), fixtures `fixtures/*.json` (the
  package's examples), `checked_server`, `DEFAULT_SERVER`, every sentence that names Pricing (`describe`).
  `conversations/mod.rs`: the slot over `settings.json` (`SettingsFileSlot`), the redaction-registering secret store
  (`RedactingSecrets`), the test seam `with_test_conversations(paths, transport)`, `build_service`.
- **Service:** `crates/core/src/services/conversations.rs` (`ConversationsService`, `App.conversations`, also in
  `AppHandles`; always present). State derived at read (`no_shop` / `no_key` / shop- or server-mismatch
  `store_unmatched` are memory-only; only connect and check outcomes are written to `conversation_sync`). The key is
  read from the Keychain once per App build (first `tick` or `connection()`, on a worker thread) and held in memory.
  `test_connection` / `key_set` call `stores()` only; `tick` checks iff the state is `ready` and the check is due:
  first connection (page the log from 0, list unresolved, read the named rest, save the cursor), then one events
  page per `tick`, each event's change and the cursor in one transaction. One process-wide **lane**
  (`ConversationsLane`, carried in `Lanes` through rebuilds) is held for one request and its apply; `connection()`
  never takes it.
- **Thread:** `conversations_background` in `App::build` (only when `run_startup`): `tick` every 250 ms, at once while
  `more`; joined in `shutdown` within `BACKGROUND_JOIN_BOUND` (a request in flight is not waited for).
  `TestApp` runs without it; tests call `tick` with `ManualClock` on `TestApp::with_pricing()` (`FakePricing`,
  `crates/testkit/src/fake_pricing.rs`).
- **Commands:** `apps/desktop/src-tauri/src/commands/conversations.rs` (`conversations_settings_get`,
  `conversations_settings_save`, `conversations_key_set`, `conversations_test`; `Unreachable`/`BadReply` →
  `CommandError` code `provider` in the adapter's words); UI `features/settings/PricingSection.tsx`, wrapper
  `services/conversations.ts`. C2 adds `conversations_list(scope, tab)`, `conversations_counts(session_id)`,
  `conversations_session_badges` over `ConversationsService::{list, counts, session_badges}`: read from the copy only
  (never the lane, never a request); a conversation's session = the session of the item whose SKU is exactly its SKU
  (`ConversationStore::item_sessions`), none = "Not on this Mac"; hidden in `no_key`, `no_shop`, `store_unmatched`.
- **Replies: the outbox and the lane (C3, MC-C2).** `ConversationsService::reply` checks the reply
  (`conversation_rules::checked_reply`) and writes one `conversation_outbox` row keyed by the frontend's
  `client_mutation_id` (`sending`, or `failed` with the state's sentence when refused / store gone); the same id again
  returns that row. `tick` **flushes** the `sending` rows first (after the `ready` test, before the due test), oldest
  first, each `post_message` and its outcome in one lane turn: sent → row `sent` + the message appended once + status
  `answered`; time-out / odd answer → `Couldn't send` for it and every later row of the flush without a request; 400 →
  the provider's words; 404 → "no longer exists"; 401 / store gone → MC-C1.8. A `failed` row leaves only by `retry`
  (same id) or `discard`. `view`, `reply`, `retry`, `discard` and `attachable` are local (never the lane, never a
  request); `mark_answered` takes the lane (`PATCH`; 409 re-reads the conversation). Every outbox change emits
  `ConversationsChanged` without notices. Attachable photos come from `ConversationStore::session_links` (the
  session's item's links with each photo's place and previews), filtered and ordered in the service. Commands
  `conversation_get`, `conversation_mark_read`, `conversation_reply`, `conversation_retry`, `conversation_discard`,
  `conversation_mark_answered`, `conversation_attachable`; `ConversationError` → codes `conversations_off`
  (`data.reason` = the state; every C3 call in `no_key` / `no_shop` / `store_unmatched`, and Mark answered when not
  `ready`), `conversation_resolved`, `provider`.
- **Panel and icon (C2):** `apps/desktop/src/features/conversations/` — `useConversations` (one instance in `App.tsx`,
  provided through `ConversationsContext` to every route: panel open, selected conversation, scope, header counts),
  `ConversationsButton` (header icon on Sessions, a session, Settings, Health), `ConversationsPanel` (Open / Resolved,
  mute button = the `sound` setting), `ConversationRow`, `SessionBadge` (+ `useSessionBadges`, Sessions list),
  `ConversationToasts` (sonner toasts with Open; 8 s, or until the next window focus + 10 s when in the background).
  Everything re-reads on `conversations_changed`.
- **The visit (C4, MC-C3):** `features/conversations/visit.ts` holds route and visit as **one** state
  (`{route, visit: {origin, capture, visited} | null}`), changed only by the pure `visitStep(state, action)` (actions
  `open-session`, `back`, `shoot-here`, `route-changed`). `App.tsx`'s `useNav` keeps it in one `useReducer`: a step
  computes the next state from a ref, writes the hash, then dispatches (so `PageHeader`, which reads the hash during
  render, already sees the new route); a `hashchange` that only confirms the route does nothing, any other is an
  ordinary navigation (`route-changed`, which ends a visit). `useCaptureTarget` receives `captureTarget(state)` (the
  visit's `capture` while visiting, else the route's session) and is the only caller of `activateSession` /
  `deactivateSession`. **H4 (MC-H3.4):** it calls `activateSession(target)` only when the target's remote state
  (`useRemoteItem`, keyed by session id) is `activatable` — `local`, or `unknown` whose first read failed — and once per
  target becoming activatable (a re-read, or a second instance during a visit, never activates twice); `VisitBar` hides
  **Shoot here instead** while the visited session is not activatable. `openSession`, `visitBack`, `shootHere` and `visit` reach the panel through
  `ConversationsContext`; **Open session** runs through `lib/routes.ts` `leaveThen(target, proceed)`, so a dirty
  Settings page (whose guard receives the continuation) runs the jump itself from Discard / Save. `VisitBar.tsx` is the
  bar (capture SKU from `activeSession()` and the sessions list).
- **Chime and banner (C2, the alerts seam):** `apps/desktop/src-tauri/src/alerts.rs` (`trait Alerts {chime, banner}`,
  `SystemAlerts`, `banners(lines, more)`); `TauriEvents` holds an `Arc<dyn Alerts>` and a focus reader (an `AtomicBool`
  kept by the main window's `Focused` events). On `ConversationsChanged`: forward `conversations_changed`; `chime` →
  one `alerts.chime()`; `banner` and the window not focused → one banner per line (title "Session Manager").
  The chime is `psm_infra::chime::wav()` (generated, no sound file in the repo), written as `chime.wav` into the data
  folder when absent or different and played with `/usr/bin/afplay` on a thread of its own (never blocks the bridge).
  Banners go through `tauri-plugin-notification` (registered in `run()`, used from Rust only: no capability entry, no
  npm package); macOS asks once to allow them and never tells the app a refusal.

### Manager (work tracking and the item supplier) (book `09D`; `docs/implementation/master_plan_manager.md` §4, §5 AD; MG1)
- **Ports and vocabulary (no Manager word, id prefix or contract code in core, H7):** `crates/core/src/ports/work.rs`
  (`WorkTracker`: activity put/read, complete, mark time inaccurate, item status, workers, pause reasons, wake, wake
  status, `awake_hours`; `ItemSupplier`: search, exact `find_sku`, preview bytes; `WorkSettingsSlot`; `PublishWork` for MG7),
  `domain/work.rs` (`WorkSettings`, `ItemRef`, `Activity`, `WorkError`/`Refusal`, `WakeStatus`, `KEY_ACCOUNT =
  "work-tracker-api-key"`), `mechanisms/work.rs` (`item_ref`, `search_text`, `set_retry_delay_s`, `outbox_backoff_ms`,
  `unlinked_description`).
- **Service:** `crates/core/src/services/work/mod.rs` `WorkService` (MG1: settings, key, Test connection, the worker
  and reason lists, the photographer; MG3+ add the tracker, wake, supplier, correction, outbox). Each save emits
  `AppEvent::WorkChanged` (`work_changed`). Test connection is a `background` read of the workers; the lists are
  `user` reads and never wake; without a key nothing is called.
- **Adapter:** `crates/integrations/src/work/manager/` — `mod.rs` `ManagerAdapter` (addresses, headers: `X-API-KEY`
  only to the configured server, `X-Beyo-Activity` on every API call, none on `/system/*`), `wire.rs` (the only home
  of contract field names and codes; AD.3's answer mapping `classify`), `transport.rs` (`ManagerHttp`;
  `ReqwestManager`: one client, **no redirects** (`Policy::none()`), connect 10 s, total 15 s; started at the first
  call), `address.rs` (`checked_server`: https, or http to `localhost`/`127.0.0.1`/`[::1]`), `hours.rs` (Stockholm's
  always-awake hours with `chrono-tz`).
- **Settings and key:** the `work_tracker` slot of `settings.json` (`SettingsFileSlot` in `integrations/src/work/mod.rs`
  fills the defaults; excluded from `App::build`'s rebuild diff, so a save never rebuilds the App); the key in the
  Keychain account `work-tracker-api-key` through a second `RedactingSecrets` (registered for log redaction on set and
  first read). `Lanes.work` (`WorkRuntime`) holds the process's `instanceId` (`psm-<uuid>`) across rebuilds; `work_instance` keeps the last reconciled launch's id in SQLite.
- **Tests:** `crates/testkit/src/fake_manager.rs` (`FakeManager`, an HTTP-level fake behind `ManagerHttp` with a small
  contract model and script queues; registered per data folder by `work::with_test_manager`), `TestApp::with_manager()`;
  rows in `crates/testkit/tests/suite/manager/`. No test reaches the network or production Manager.
- **Local Manager:** `tools/manager_local/run.sh up|read|sleep|key|check` starts an isolated Manager from Manager's
  own simulator machinery (own database `psm_local_manager`, own key in `~/.psm-local-manager/key`, a wake stub),
  seeded with 09D §14.1's `PSMT-01…05`; Manager's repository is never edited.
- **The activity tracker (MG3; 09D §6.1–§6.6, MC-MG8–MC-MG11, MC-MG13 §1–§2):** `services/work/tracker.rs`. Its memory
  (`Tracker`) belongs to the process (`WorkRuntime.tracker`, shared by every `WorkService` a rebuild makes).
  - *Inputs* (each only records and recomputes D; nothing sends from a command, TK.3): `target(session, Cause::Window |
    Cause::Phone)` (the tracked session, MC-MG8: the window's own capture target or a phone `open`/`leave`/`finish`/
    `start`, in arrival order; session 1 and none track no item; never `Store::active_session_id`), `input()` (window),
    `phone_action()` (any non-read phone request, `phone/routes.rs` `action_by` and the capture route),
    `photo_committed(session)` (an `EventHub` observer on `PhotoAdded`, `work::PhotoSignal`; only for the tracked
    item), `idle_now()` (`apps/desktop/src-tauri/src/screen_lock.rs`: screen locked, Mac going to sleep),
    `continue_here()` (Continue / Track here). Idle starts true at launch; idle by `idle_minutes` against `mono`.
  - *The one activity signal* (MT1A; 09D MC-MG9 §1 (d), D41): `ports/activity.rs` `ActivitySignal::signal(ActivitySource)`,
    implemented by `WorkService` (`activity(source)`; it only records, never fails the caller). Sources: `WindowInput`
    (`work_input`), `PhoneAction` (`phone/routes.rs` `phone_signal`), `PhotoCommitted { session_id }` (`PhotoSignal`;
    only the tracked item), `Edit { session_id }` and `TapePress`. **Edits:** `History` holds the signal
    (`History::set_activity`, set in `App::build` after the work tracker) and sends `Edit` from `record`/`record_held`
    and from every undo and redo (`HistoryService`); `Fill defaults` is recorded without it (`Act.not_an_edit`). Edits
    that record no step send it beside their write: the item type (`session_actions::set_type`, Mac, phone and the
    measuring Properties) and SKU/barcode (`item_update_identity`), through `session_actions::edit_signal`. Never a
    signal: `ai_suggest`, research fills, defaults, shop/Manager reads, the bring-back. **Tape:** the measuring runtime
    sends `TapePress` for every reading with `origin = live`, whether the run uses it or not; stored readings, repeats,
    refused (negative) and malformed items do not. With Manager off a signal changes nothing observable (M-MG5).
  - *D* (`mechanisms::work::desired`): `Off(reason)` · `Nothing` · `Task` · `Published` (published? from local facts:
    `published_at`, `cleared_at`, `restored_at`, the write-once `shop_pictures_at`; `Pending` while a linked item's
    first read is queued reports nothing). A tracked session whose row is gone becomes none (`Cause::Deleted`).
  - *The sender* (MC-MG11 §2–§7): one request in flight; one sequence counter per instance from 1; coalescing without a
    timer (a change while a `set` is in flight leads to one `set` naming D when free); `takeOver` = any photographer
    cause folded since the last `set` (`Window`, `Phone`, `LeftIdle`, `Continue`, `Photographer`, `Deleted`,
    `SwitchOff`); a failed `set` (5xx other than 502–504) is retried with its stored request at +1, 2, 4, 8, 16, 30 s
    (asleep: the wake flow below); a `takeOver` `set` unanswered 60 s after it was built is replaced by a new one with
    `takeOver: false`; heartbeats 60 s after the last request while an activity is applied (a failed one is dropped).
  - *Answers* (09D §6.4, one `match`): `TrackerState` (13 kinds; `work_state`, `WorkChanged` only on a change);
    latches `StoppedInManager` (`ended · changed_in_manager`) and `Superseded` (409) hold every request until Continue,
    a target change or a photographer change; fallbacks per (item, item reference): no task → `non_task` with the pause
    reason and the item; can't tell which item → `non_task` without the item; Off answers (401, worker, reason, invalid
    request) last until the next save of Settings → Manager; accepted task work is stored in `work_items`.
  - *Launch* (§6.5): the first tick after the window's first report or 5 s swaps the id in `work_instance`, then `GET`s the activity (`user`) and sends one `set`
    of D. It takes over only a running activity owned by this Mac's previous launch; never wakes or retries. *Photographer change* (§9): `set` nothing for the old worker,
    then D for the new. *Switching off*: one `set` nothing.
  - *The activity lane* (TK.2): `work::start_activity_lane` in `App::build` (only with `run_startup`) ticks
    `WorkService::tick` every 250 ms; joined in `shutdown` within `BACKGROUND_JOIN_BOUND`. Tests tick it through
    `TestApp::tick`.
- **The wake flow (MG4; 09D §6.7, MC-MG15, wake addendum §3; master plan §5 WJ):** `services/work/wake.rs`. **One**
  `WakeFlow` per app, in the tracker's memory (`Inner.wake`); never a second instance or a flow per caller.
  - *Joiners* (`Joiner`): a `set` (`Set(seq)`), a heartbeat, Test connection (`WorkService::test` answers `waking` at
    once; its answer after `READY` lands in the settings status, `work_changed`), a search (`Search(query)`) and a
    correction (`Correction(session)`) (MG6). Never
    the launch `GET` / `set`, the quit `set`, Settings' lists or the outbox. A `set` naming nothing never joins (WJ.4):
    asleep, it is done (applied = null); while a flow runs it is not even sent.
  - *Still waiting* (`still_waiting`): a `set` while it is the pending one held `Hold::Wake` and D is not Off; a
    heartbeat while an activity is applied (it is not re-sent: the next one goes on rhythm); Test while its page is open
    (`work_test_stop` on the page's unmount). Nobody left → `work.wake end outcome=nobody`.
  - *The status machine* (`WakeFlow::answer`, over `mono`): `POST /system/wake` once at start; `STARTING` → status
    after `retry_after_seconds`; `SLEEPING` → wake again; 429 / 5xx / time-out → the same call 5 s later; `READY` →
    each waiting `set` re-sent with its stored bytes (`Hold::Resend`: up to 3 more times 3 s apart on 502/503/504, then
    MC-MG11 §6 without a new wake, `Hold::Woken`); `FAILED` → `Bar::Failed` (only `work_wake_retry`, Try again,
    starts a flow); 403/404 → `WakeRefused` (Settings' `wake_refused`), unknown → `Unavailable`, 15 min → `WakeTooLong`
    (`Bar::Other`: retries and heartbeats stay silent; the photographer's next `set` with `takeOver`, or Test
    connection, may wake again). While a flow runs or `FAILED` bars it, a new `set` waits in it (a newer one replaces
    a waiting one, WJ.5) and no heartbeat leaves.
  - *The lane's turn* (`WorkService::tick`): the tracker's request, then the flow's call, then (after `READY`) the
    re-sends (Test connection, the search, a correction); calls one after the other.
- **The item supplier's search, the fold and the pick (MG6; 09D §5, MC-MG14, MC-MG6):** `services/work/supplier.rs`.
  - *Search* (`WorkService::search`; `items_search_supplier` → `session_actions::search_supplier`, which passes the
    shop's product types for the proposal): no key → `off`; under 3 or over 128 characters (trimmed) → `hits: []`, no
    call; else one `GET …/session-manager/items/search?q=` (`user`). **One kept answer** (`Inner.search`): the last
    query, its page, the shop types read once for it, and its images; a re-ask of the same query answers from it with
    no call. Asleep → it joins the wake flow and answers `waking` at once; it waits while its query is still the last
    asked (and, for the phone, asked within 10 s); after `READY` the lane re-sends it and says `work_search_ready
    {query}` (`AppEvent::WorkSearchReady`); `items_search_supplier_stop` (the dialog closed) drops the kept answer and
    its images. 401 also turns tracking Off (`KeyRefused`); any other non-hit answer → `unavailable`. The hits handed
    out (`SupplierHitView`) never hold an address: `has_preview` only; no upholstery or swatch; `proposed_type` is the shop type
    equal to the category (trimmed, any case; `mechanisms::work::proposed_type`).
  - *SKU proposal probe* (`ItemSupplier::find_sku`, `WorkService::holds_sku`): one `sku=` lookup with the `user` header; an exact SKU ignoring case holds the candidate. A missing key, sleeping Manager or running wake skips the probe. It never joins a wake or changes the dialog's kept search.
  - *Images* (`WorkService::image`, `items_supplier_image`): fetched by the backend through `ItemSupplier::preview`
    (no key, no `X-Beyo-Activity`, the 15 s time-out), turned into a `data:` URL (`mechanisms::work::data_url`) and
    kept only in the kept answer's memory; `None` with no call once the query is no longer the kept one. Nothing is
    written to disk and the webview never gets the supplier's address.
  - *Fold* (`mechanisms::work::fold`, pure; `items_supplier_fold` maps the window's row keys): a hit folds into the
    first Mac row, else shop row, whose SKU or barcode equals its SKU or article number byte for byte, unless an
    identifier contradicts; a row takes one hit, two hits wanting one row both stay unfolded, in Manager's order.
  - *Pick* (`session_actions::pick_supplier`, `item_pick_supplier`; the phone's `start` from a hit uses it too): a
    folded Mac row → that item; a folded shop row → `adopt` (as `item_adopt`); none → `create_item` under 05B (a taken
    SKU refused, nothing created). Then `WorkService::link_pick` → `Store::link_supplier_item`: **one transaction**,
    the `item_links` row (`manager`) when the item has none (a different one is kept, `work.link_kept`) and the barcode
    when it has none. Only the item reference (`itemId`, `articleNumber`, `sku`) ever reaches the tracker (MC-MG6).
  - *Phone* (MG6·U4, master plan §11; `phone/routes.rs`): `GET /api/phone/v1/items/search/manager?q=` →
    `session_actions::search_supplier_folded` (the same search through `WorkService::search_from_phone`: a phone ask
    keeps a waking search in the flow for 10 s after the last ask; each hit folded against the same query's Mac items
    without a session and shop products) → `{state, items, truncated, phase}`, never a URL;
    `GET …/items/search/manager/image?q=&supplier_id=&which=` → `{data_url}`; `POST /sessions/start` with
    `from: {kind: "supplier", …}` (`StartFrom::Supplier`) runs `pick_supplier`, then `start`'s usual session step.
- **The correction (MG6; 09D §8, MC-MG13 §2, §4, D10):** `services/work/correction.rs`. `work_item(session)` →
  `correctable` (tracking configured: key, photographer, reason, switch on; and a stored `work_ref` for the item).
  `work_correct` sends one `mark_inaccurate` (`user`; the current photographer, the item reference now, the stored
  reference), built once and kept per session (`Inner.corrections`): `marked` / `already_marked` → `done` (a returned
  reference is stored); `NO_RECORDED_TIME` / `NO_PHOTOGRAPHY_TASK` → `no_time`; a 5xx → `idle` and retried with the same
  bytes at +1, 2, 4 … s while the dialog waits; asleep → joins the wake flow (`waking`), re-sent after `READY`; any
  other answer → `failed`, logged, no retry (401 also turns tracking Off). Background answers emit `work_changed`; the
  dialog reads `work_correction_get`; `work_correction_stop` (the dialog closed) ends it (and its wait).
- **The completion outbox (MG7; 09D §7, MC-MG12, MC-MG13 §3, master plan TK.2):** `services/work/outbox.rs`.
  - *The lane*: `work::start_outbox_lane` (thread `psm-work-outbox`, only with `run_startup`) ticks
    `WorkService::outbox_tick` every 1 s; joined in `shutdown` within `BACKGROUND_JOIN_BOUND`. Tests tick it through
    `TestApp::tick` (`pause_outbox` / `resume_outbox` hold it). It never shares the activity lane's turn.
  - *The sender*: one row at a time, the oldest due `pending` row (`Store::work_completion_due`, by id); `held` rows
    never block. For the row: a status read (`background`), then one `complete` (`background`) with
    `markTimeInaccurate` = `mechanisms::work::mark_wanted` (status `open`, stepState `pending`, the row `untracked`)
    and `photographyRef` = the status's ref when open, else the row's stored ref. A reference mismatch is re-sent
    once without the reference. **It never wakes Manager and never joins a wake.**
  - *Answers*: done / no task / step not open / item unknown → `final` (kept 30 days, pruned by
    `work_completions_prune`); 5xx / bad reply → backoff (1 s doubling, capped at 600 s); asleep inside the
    always-awake hours (`WorkTracker::awake_hours`, `integrations/src/work/manager/hours.rs`, Stockholm) → backoff, outside → the next start of the hours, or
    sooner when any non-asleep answer or a wake's `READY` says Manager is awake (`OutboxMemory::last_awake`, fed by
    the `AwakeWatch` port wrapper and `wake.rs`); 401, not deployed, worker and item refusals, any other 422 →
    `held` with a reason. Every save of Settings → Manager (and key set / clear) releases held rows
    (`work_completions_release_held`). No key → idle.
  - *Health*: held rows raise `work_completions_held` (`<n> completion(s) to Manager waiting · Settings →
    Manager`), cleared when none is held; `WorkSettingsView.held` lists them (SKU, reason). Log lines
    `work.outbox row= attempt= outcome= mark=` and `work.outbox held row= reason=`; never the key or item data.

### Price labels (book `09C`; contracts ACC, MC-L3, MC-L4 in `docs/implementation/master_plan_labels.md` §5; L1)
- **Port and vocabulary:** `crates/core/src/domain/label.rs` (label state, access, list, plan and run vocabulary,
  `LabelsError`), `crates/core/src/ports/labels.rs` (`LabelsProvider`: `products`, `status`, `templates`, `plan`,
  `preview`, `run` (**the only writing method**), `download`, pure `describe`, `product_id_of`, `commerce_id_of`;
  `LabelStore`; `LabelsLink`). No provider or platform word in core (H7).
- **Adapter:** `crates/integrations/src/conversations/beyo_pricing/labels.rs` (`impl LabelsProvider for
  BeyoPricingAdapter`, one error function `label_error` — **never** `read_error` / `write_error`, so a refused label
  call never marks the conversations connection refused), `label_types.rs` (wire types), fixtures
  `fixtures/labels_*.json`, `events_labels.json`. Preview, run and download go through `PricingHttp::fetch` (bytes
  untouched, `RawReply`); `send` turns bodies into JSON and must never carry a PDF. A download path is sent only
  under `/integration/v1/stores/<store>/labels/runs/` (MC-L2.12). One adapter instance serves both ports
  (`conversations::build_service` returns it beside the service).
- **Service:** `crates/core/src/services/labels.rs` (`LabelsService`, `App.labels`, also in `AppHandles`; built in
  `crates/integrations/src/labels.rs::build_service`, which calls `ConversationsService::set_labels_link` with a
  `Weak`). `access()` = `Off(state)` unless the connection is `Ready`, else the stored access (`unknown | allowed |
  denied`, column `conversation_sync.labels_access`, migration `022`, `crates/infra/src/sqlite/labels.rs`).
  `session_labels(ids, refresh)` reads each session's link (`LabelStore::session_products`), maps it with
  `product_id_of`, and with `refresh` asks `status` (200 ids per request) only when a product has no answer younger
  than 10 s (`mechanisms::labels::STATUS_FRESH_MS`, measured on `clock.mono()`).
- **The display copy:** `mechanisms/labels.rs` `LabelCopy` (memory only, M-L1): answers and events per product; an
  answer started before a later event for that product is not applied.
- **What the conversations service tells it:** `connect` ending `Ready` → `connected()` after the lane is left (one
  templates read sets the access, the copy is emptied, one `LabelsChanged {[], access: true}`); `key_set` →
  `key_changed()` first (access `unknown`); the pull (`pull` wraps `pull_page`) collects `EventKind::Label` changes
  (moved past like any event not for us, never a mark, never "applied") and hands them to `changed()` once on every
  way out of the page → one `LabelsChanged {product_ids, access: false}`. The first connection pages past label
  events and tells nothing.
- **Event:** `AppEvent::LabelsChanged` → window event `labels_changed {product_ids, access}` (`TauriEvents`).
- **Command:** `apps/desktop/src-tauri/src/commands/labels.rs` `labels_status(session_ids, refresh)` →
  `LabelsStatusDto {access: {state: off|unknown|allowed|denied, reason}, labels: [{session_id, product_id, marker}]}`
  (`labels_error` maps `LabelsFailure` to the `labels_*` codes; `labels_off` carries `data.reason`); the
  conversations settings answer (`settings_dto`) gains `labels`. Wrapper `apps/desktop/src/services/labels.ts`.
  L2 adds `labels_list(filter, query, cursor)` → `LabelPageDto {rows: [LabelRowDto {…, marker, session:
  SessionRowResponse | null, picture_path}], next_cursor, counts, work_from}`, `labels_summary(refresh)` →
  `{missing_price_tag}`, `labels_select_all(filter, query)` → `[{product_id, sku}]`, `labels_open(product_id)` →
  `{session_id}` (wrappers `labelsList`, `labelsSummary`, `labelsSelectAll`, `labelsOpen`).
- **Frontend:** `apps/desktop/src/features/labels/` — `labelWords.ts` (`markerText`, the words), `useSessionLabels`
  (asks after each page answer; `refresh` only when the shown id list differs from the last refreshing call; one
  `labels_changed` listener; failures leave the pills; guarded so a test's events mock without `onLabelsChanged`
  cannot crash a page), `LabelPill` (in `SessionRow`'s pill line and beside the title in `Header`),
  `LabelMenuItem` (in `SessionActionsMenu`; disabled with its hint when there is no shop product, labels are off or
  denied; from L3 enabled for access `allowed` / `unknown` — `Generate label`, or `Reprint label` when printed —
  opening `LabelDialog` for that product beside the menu; a Labels row without a session gets a ⋯ holding only this
  item). L3: `LabelDialog` (`useLabelDialog`: `checking` → `check` → `generating` → `done`, `error`; not closable while
  generating; Cancel after a failed Generate asks `labelsPartial`), `LabelCheckView` (L4, 09C §14.1: a fixed-height
  dialog; the scrolling `label-check-scroll` holds the groups with a two-line header (`groupLines`) and a `LabelCard`
  per product (picture `picture_path` through `previewUrl`, SKU, one-line title, price and outcome, warnings pills,
  `QR link` showing the note's address as an `ExternalLink`; a click selects the card via `useLabelDialog.show`) and
  the not-found lines; the pinned `label-check-footer` holds the sentences, a Generate failure and the buttons; the
  preview on a white `.label-preview` tile with ‹ › in group order beside the list), L4 (09C §14.2, MC-L2.17): whenever a result
  arrives (`labelsGenerate`, or `labelsPartial` after a failed Generate) `useLabelDialog` enters `saving` (busy line
  `Opening in Preview…`, not closable) and calls `labelsDownload` for each of its files in order, each at most once
  automatically (a ref keyed by artifact id; `labels_download` is called by the dialog, never by a button); everything
  generated (no failure, nothing not run, nothing not found, every file `opened`) → one `toast.success`
  (`generatedToast`, raised only here) and the dialog closes with the result; otherwise `LabelDoneView` (title
  `doneTitle(result, single, notFound)`, result lines, a `LabelCard` per failure, the not-found lines, a line per
  file — saved and opened, saved but not opened with its path, or the failure with Try again for a retryable code —
  and `Close`, scrolling inside the fixed height with `Close` pinned); `LabelsBatchBar`'s `Generate labels for N` opens it for the selection, and when it
  closes after a run `LabelsBox` keeps only the selected `failed_product_ids` and asks the page again. Settings → Pricing's Labels line in
  `PricingSection.tsx`. L2: the **Labels box** — `Filters` has a fourth box `labels` (its number: the last list
  answer's `missing_price_tag` inside the box, else `labelsSummary({refresh: true})`, asked when `SessionsPage` mounts,
  after leaving the box and, throttled to 2 s, on `labels_changed` outside it); in the box `SessionsPage` renders
  `LabelsBox` (sub-filters, work-from line, `LabelRow`s, Previous / Next through `labelPages.ts::pageStep`, the
  selection map and `LabelsBatchBar`, its own throttled `labels_changed` refresh of the page shown) instead of the
  session table, keeps asking `sessions_page` for the box it left, and pauses `useSessionLabels` (no `labels_status`).
- **The Labels box's list (L2, MC-L1):** `LabelsService::list(filter, query, cursor)` — calls allowed (ACC.1) or
  `Off` / `Denied`; the search trimmed, dropped when empty, cut to `QUERY_MAX` (100) characters; one
  `provider.products(…, LIST_PAGE = 25)`; every row's state goes into the copy (so a session marker reads it without
  a status request) and the counts are remembered in memory with whether the request had a search.
  **Matching** (`mechanisms::labels::match_product` over `LabelStore::linked_items`, one read of every item with its
  `shopify` link and its latest session): the item whose link's `product_id_of` equals the row's product id (the
  lowest item id when several), else the item whose SKU equals the row's SKU exactly (case-sensitive). The matched
  rows' sessions come from **one** `SessionsService::page(All, …, Some(&ids), 1)` (so name, pills and
  `cover_preview_path` follow 10H §4); none is asked when nothing matched. **Pictures** of unmatched rows:
  `RemoteItems::search_picture(commerce_id, thumb_url)` only for an `https://` address with a commerce integration
  (cached file or queued for the background, `PictureReady {Search}` when it lands); the list never downloads.
  **The box's number** `summary(refresh)`: the remembered `missing_price_tag`; with `refresh` one unsearched
  one-row request when nothing is remembered, the remembered answer had a search, or it is older than
  `COUNT_FRESH_MS`; none and no request when calls are not allowed; `connected()` / `key_changed()` forget it.
  **Select all** `select_all(filter, query)` pages `SELECT_ALL_PAGE = 500` to the end and answers the rows with a
  SKU; a repeated cursor or more than 200 pages is `BadReply`, any error is that error (never a partial selection).
  **Opening a row** `open_product(product_id)`: matched → the item's latest session (created when it has none);
  else `commerce_id_of` → the existing `ItemsService::adopt` (one shop read, no write) → `SessionsService::create`.
  The service holds `store`, `remote` and `commerce` from L2 on (`labels::ServiceParts`).
- **Check → generate → result (L3, MC-L2.1–.10):** `crates/core/src/services/label_runs.rs` (a second `impl
  LabelsService`). `check(product_ids)`: ids without repeats, `InvalidValue` when none, `Busy` while a generation
  runs, then one `provider.plan` per `RUN_CHUNK` (300) ids and one `templates` read; `mechanisms::labels::merge_plans`
  (positions renumbered over the merged items, summaries summed, sizes merged; a chunk answering `NoProducts` lists
  its ids as `Unresolved {message: "Not found"}`; all chunks `NoProducts` → `NoProducts`) and `group_check` (by template
  id, the template-less group last, product types from the templates read). **The one kept check** lives in
  `LabelsService.kept` (memory, a mutex slot): a new check replaces it and calls `LabelFiles::clear_previews`; a
  check that fails with a provider error drops it too (projection r0, D10). `generate(check_id)` is **the only
  caller of `provider.run`**: the first call builds the generation (ready items = outcome not `Fail`, chunks of 300,
  **each chunk's key `sm-<uuid v4>` made once and stored beside the chunk**), sets `running` (cleared by a drop
  guard on every way out), and sends each chunk without an outcome with its stored key and ids; `Unreachable` /
  `RendererUnavailable` are sent again at once up to `RUN_RETRIES` (2) more times; still failing → that error, and
  the next `generate` (Try again) continues at that chunk with the same key; `NoProducts` → the chunk's products
  fail with the provider's sentence; `NotAllowed` → ACC.4. After each finished chunk the copy follows the run
  (`MarkedPrinted` → printed at the run's `created_at`; `Reprinted` → printed at the check item's `printed_at`;
  `NoPrice` → not printed without a price) and one `LabelsChanged {those products}` is emitted. The result is
  `mechanisms::labels::merge_runs` (check failures first, then per chunk; a failure's SKU and title from the check
  item); a finished generation is answered again without a request; `partial(check_id)` answers the result over the
  finished chunks. Nothing of a check, a generation or a key is written to the database or kept across a quit.
- **The check's notes and pictures (L4, MC-L2.15, .16; 09C §14.1):** a plan item's `notes` are `PlanNote {kind:
  NotPublished | Other, message, link}`: the adapter (`beyo_pricing/labels.rs::plan_note`) maps Pricing's
  `url_not_published` to `NotPublished` and reads the QR address out of its sentence (the first `http(s)://` word,
  trailing `.,;)` removed; none → no link); core never names the code. `LabelCheck.pictures` (product id → a file
  on this Mac) is filled in `check` by `LabelsService::check_pictures`: the matched item's session row picture from
  **one** `SessionsService::list(All, None)` with the remote items, else the cached search picture of the `thumb_url`
  the last `list` / `select_all` answer carried (`seen`: product id → SKU and `thumb_url`, emptied by `forget`),
  through `RemoteItems::search_picture` (queued, never downloaded in `check`). No new call; a failed read leaves the
  pictures empty; nothing is stored.
- **Preview, download and the label files (L3, MC-L2.5, .11, .13):** `preview(check_id, product_id)` (a product of
  the kept check, else `NotFound`): `provider.preview` → the PDF → `LabelFiles::raster(pdf, "<check id>-<product
  id>")` → `<data>/previews/labels/<name>.png` (the one folder the webview may read, `asset_protocol_scope`); a later
  ask answers that file without a request; a picture that cannot be made is `PreviewFailed` and never blocks
  Generate. `download(check_id, artifact_id)` (a file of the kept generation's finished chunks): `provider.download`
  with the run's own `download_url` (the adapter refuses any address that is not this store's runs path, MC-L2.12)
  → `LabelFiles::save(filename, bytes)` → `LabelFiles::open(path)` (a failed open answers `opened: false`).
  **Files:** `crates/infra/src/label_files.rs` `DiskLabelFiles::new(<data>/previews, <home>/Documents/Session Manager
  Labels)`: `raster` writes `<previews>/labels/<name>.src.pdf`, runs `/usr/bin/sips -s format png -Z 1200 … --out
  <name>.png` and always removes the `.src.pdf`; `clear_previews` removes `<previews>/labels/`; `save` creates the
  folder, cleans the name (`label_file_name`), numbers a taken one (`numbered_name`: `<stem> (2).pdf` …), writes
  `<name>.part` and renames it; `open` runs `/usr/bin/open -a Preview <path>`. Built once in
  `psm_integrations::labels::files_for(paths)` (the labels folder always from `AppPaths.home`; the suite's seam
  `with_test_label_files`). Every `TestApp` installs `psm_testkit::fake_label_files::FakeLabelFiles` (saves under
  the test's own home, never runs `sips` or `open`). **Commands** (L3): `labels_check(product_ids)` →
  `LabelCheckDto`, `labels_preview(check_id, product_id)` → `{path}`, `labels_generate(check_id)` /
  `labels_partial(check_id)` → `LabelRunResultDto`, `labels_download(check_id, artifact_id)` → `{path, opened}`
  (wrappers `labelsCheck`, `labelsPreview`, `labelsGenerate`, `labelsPartial`, `labelsDownload`; error codes
  `labels_busy`, `labels_nothing`, `labels_preview_failed`, `labels_save_failed`, `not_found` added to L1's).

Batch publish opens `PublishPopover modal` directly from `SessionsPage` with all selected ids. The preview carries each product name and SKU; `PublishService::confirm` still makes one confirmed transaction.

### Attributes and the form: the shop's values (book `09` amendment 2026-12-01; CR17 SH1–SH4, PR2 v9)
- **One place a shop value meets a stored row:** `AttributesService::apply_remote` (`crates/core/src/services/attributes.rs`),
  called only by `read_integration_values` (one `product_values` request; the type and title rules of P67). SH2's
  table, per active definition with a non-empty shop value: no row, a `Default` or an earlier `Integration` row → the
  shop's value (`Integration`); a live `Human` row, a cleared row and an `Ai` `Accepted` row stay; an `Ai` `Suggested`
  row whose prior is none, `Default` or `Integration` stays open and its `ai_prior` becomes the shop's value (the
  proposal's "before"; Keep previous restores it); one whose prior is `Human` or `Ai` stays. An empty shop value: the
  type's default, or the `Integration` row deleted (as before). Nothing is written to the shop.
- **Three readers go through it:** the form (`form_read_integration`), the pick (`crates/integrations/src/item_pick.rs`
  `adopt` = `ItemsService::adopt` then the read; `refresh` = the read only; the commands `item_adopt` / `item_refresh`
  call them, so New session's step shows the shop's values; a failed read never fails the pick; line
  `item.shop_read`) and research's run start (`runs.rs::shop_read`, SH4). The phone's start (CR24 SX9) follows the same
  rule through `session_actions::adopt` / `refresh`: from a shop product the answer comes after the read; from a linked
  Mac item the read is awaited only when the type has rule keys or a guide, or the item has no type (DS12).
- **Set conditions** (`property_rules::properties`, PR2 v9): an unaccepted suggestion is not a property; its valid
  `ai_prior` is, so a set reads the shop's value under an open proposal.

## Research (book `08A`, `08B` + changelog 12–18; `docs/implementation/master_plan_research.md` §5, §6)
Names below are real after R13. The engine is one isolated crate; app code changes only at the seams
listed in the research master plan §5 "Seams".

### `crates/research` (psm-research; depends on `psm-core` and `psm-infra`, never on integrations or the desktop crate)
| Module | Holds |
|---|---|
| `api.rs`, `api_impl.rs` | **ResearchApi** (the trait app code calls: `status`, `run`, `arranged`, `session_changed`, `settings_changed`, `settings_reset`, `validate_settings`, `secrets_set`, `secrets_state`, `site_add`, `site_remove`, `sites_reorder`, `export`, `purge_expired`, A12 `browse_matches`, `browse_search`, `browse_ask`) and its shapes (`ResearchStatus`, `RunView`, `StepView`, `Reason`, `SecretsInput`, `SecretsState`, `ExportSelection`); implemented for `ResearchService` |
| `domain.rs` | `RunState`, `RunTrigger` (`Arranged`, `Manual`; `Browse` (A12) holds one call of the search window and is never queued, started or listed by `store::runs`; `Auto`/`FollowUp` are only read from old rows; W1 `Look` (**Look again**: stages 1 and 6 only, no write; left out of `store::runs`, the overview, `status` and a research run's reuse; tier 0 of the start order beside `manual`)), `Stage` (observe, find, read, compare, labels, condition, decide), `StepKind`, `CallState`, `SiteClass`, `Verdict`, `ErrorClass`, `FieldClass`, `Prerequisite`, `CallFailure` |
| `config.rs` | **ResearchSettings** (the `research` slot of `settings.json`, read tolerantly by `from_slot`, checked by `validate`), **ResearchConfig** (the per-run snapshot, `from_settings` with the shop facts), the shipped defaults (stage models and efforts, prices, the detailed-condition table), `INSTRUCTIONS_VERSION`. With `adapters/`, the only place model and vendor names are literals (HA5) |
| `ports.rs` | the three provider ports **ModelProvider** (`call(&ModelRequest)`), **VisualSearchProvider** (`search(&ResearchImage)`), **PageReader** (`read(url)`), their replies (each carries an `Exchange {request, response}` for the call record) and `Providers` (an `Option` per port) |
| `adapters/` | `mod.rs::build` (adapters chosen by `research.providers.*`; default ids `openai`, `serpapi_lens`, `page_http`; keys read from the secrets port on every call), `http.rs` (the HTTP seam: `ReqwestResearchHttp` live, a fake in tests), `openai/` (Responses API, strict schemas), `visual_search/serpapi_lens.rs` (upload, then the Lens search), `page_reader/` (plain HTTP download, address guard, pacing of slow hosts, `extract.rs::product_extract`; A9: `Retry-After` waited only up to `SHORT_RETRY_AFTER_S` = 10 s, a 403/long 429 is `PageReply.blocked` and the run skips that host (`stages::read`); `shop.rs::ShopPageReader` wraps the reader in the app wiring and reads the connected shop's product pages through `CommerceAdapter::shop_product` (Shopify `productByIdentifier`), keeping the inner reader's id) |
| `rules/` (pure, inline unit tests) | `value_map` (MC-A2), `sites` (MC-A3: hosts, trusted sites, reading order, own listing), `fingerprint` (MC-A7, `RESEARCH_FINGERPRINT_VERSION`), `confidence` (MC-A4: `field_class`, `decide_*`), `cost` (MC-A8, integer micro-USD), `calls` (MC-A9: classify, retry action, redact; `RESEARCH_CALL_ATTEMPTS`), `write_table` (MC-A1: `never_written`, `decide_write`), `run_rules` (MC-A6: `first_failing`, `may_start`, `start_order`; A19 `arranged_queues`), `derived_condition` (`derive`), `photo_plan` (`look_at`), `image_text` (MC-A11 export check: `scanned_parts`) |
| `runs.rs` | the life of a run around `execute`: when a run row is created (`arranged`, `run_again`), `tick` (start order), the start transaction, `status` for the panel |
| `stages.rs`, `decide.rs` | stages 1–6 as units (`execute` resumes at the first uncommitted unit) and the instructions each stage sends; stage 7 Decide (class, evidence, confidence, reasons, then the writes) |
| `gateway.rs` | **CallGateway::call**, the one door for every provider call: eligibility re-read, stop rule, call record and outbound rows are committed **before** the request leaves; reply, usage and cost are recorded after; retries, error classes, redaction |
| `writes.rs` | the one door for the form values research writes (MC-A1), inside the writing transaction; no undo step |
| `browse.rs` (A12) | the search window's research parts: `lens_image` (the photo framed, reduced to 1600 px, no metadata; else the camera's original preview), `browse_matches` (the session's latest answered visual search, no call), `browse_search` (one visual search of the pinned photo), `browse_ask` (Ask AI: one `read`-stage model call on the selected text, unit `browse`, writes through `writes::suggest` at `medium` with the page as source). Each call is a finished `browse` run through the gateway (record, cost, day limit, export); `store::runs` leaves browse runs out, `store::all_runs` (the export) keeps them |
| `images.rs`, `files.rs` | **ResearchImage** (no public constructor: `ResearchImages::render` makes one only from an eligible photo's adjusted preview through `Imaging::render_research`, so a RAW or a master can never reach a port, MC-A5); the file store `<data>/research/images/<sha[0..2]>/<sha>.jpg` |
| `store.rs`, `schema.rs` | the engine's SQL and `schema::ensure` (§Storage below) |
| `service.rs`, `job.rs` | **ResearchService** (gateway, renderer, snapshots; the Keychain account names) and **ResearchJob**, the `jobs` handler of kind `research` (target = run id; an offline call holds the job, back-off at most 60 s) |
| `shop.rs`, `export.rs`, `retention.rs` | shop facts through `CommerceAdapter::public_listing`; the export of the research record (folder, then zip; scanned for secrets, fail closed; an image only where text can live, by its leading bytes: JPEG header, PNG text chunks, WebP EXIF/XMP, GIF extensions, AVIF/HEIF boxes but `mdat`, `rules::image_text::scanned_parts`, A7/A8; no matching run → `Error::NothingToExport`, nothing written); deletion of call records and their images after `record_days` |
| `writer/` (book 08C; W1) | `note.rs`: the product note research's stages 1 and 6 now store (`note` in their unit outputs, WC1), `decision` / `reviewed` (the owner's standing on a key, WC2), `assemble` (`NoteView`: observations with the owner's decisions replacing what research saw, `research_saw`, `stale_main` / `stale_condition` / `missing_main`, computed at read time), `look_again` (queues a `look` run); `api.rs`: **WriterApi** (`note`, `look_again`; W2 `request`, `answer`, `dismiss`), implemented for `ResearchService` in `api_impl.rs` and handed by the wiring as `AppHandles::writer`. W2 (engine only, behind the fakes; nothing in the app runs it before W3): `config.rs` (`WriterSettings`, the `writer` slot, `ResearchDeps.writer_settings`), `defaults.rs` (the shipped guide and examples), `input.rs` (what the writer sees), `postcheck.rs` (the deterministic check of every text), `run.rs` (a `write` run: request, start order, `Stage::Write` call, one rewrite, writes, findings), `writes.rs` (the writer's write path over MC-A1's table), `safeguard.rs` (the never-re-raise filter; CR17 WR4 rule 5a: no ask about a key or text field of the item's answered findings and questions, `FilterInput.answered_keys`, read in `run.rs` beside `resolved`), `schema.rs`. **CR17 (08C §6, §7 amendments):** the report check's damage terms are `postcheck.rs` `DAMAGE_WORDS` (per label word, the usual words, near words and British spellings in English and Swedish, stems matched as substrings; the owner's `damage_terms` still replace them); a damage the report omits costs one rewrite (any hit already does) and what is still missing is a `missing_in_text` finding, a **note** by default (`SafeguardModes::default`); `WriterSettings.defaults_version` (`WRITER_DEFAULTS_VERSION` = 1) makes a slot saved before v9 follow the new defaults once on read (`from_slot`: "ask" → "note", an instruction equal to `INSTRUCTION_EN_V0` / `INSTRUCTION_SV_V0` → the shipped one); the shipped instructions hold the company's four rules and "one question per thing". **UCh (08C §7A):** `defaults::lengths_text(lengths, language)` states the target lengths from the stored `Lengths` (contract WL); `run::instructions_text` sends the instruction (shipped or edited), then `lengths_text`, then the switch sentences; the shipped `INSTRUCTION_EN` / `INSTRUCTION_SV` hold no length number (the 2026-11 texts frozen as `INSTRUCTION_EN_V1` / `INSTRUCTION_SV_V1`); `WRITER_DEFAULTS_VERSION` = 2: `from_slot` upgrades a slot below 2 once (60–120 → 40–100, 45 → 35, an instruction equal to a `_V1` text → the shipped default; WU); `postcheck::length` no longer flags a description below its minimum (D-R7); `safeguard::filter` rules N1–N4 after 5a (a question about no field; an ask on a `FilterInput.measurement_keys` key, from the item type's Dimension guide; an ask on a research value, `Unchecked`/`Accepted`; a plain question on a `condition_keys` key at `ShopDefault`), dropped before the cap; `local.writer_note` ("Notes for the publisher", `psm_core::services::attributes::LOCAL_WRITER_NOTE`, always present on Details, in `never_written`) is left out of the writer's `fields` (`input::visible_of`) and sent as input `owner_note` (trimmed, only when not blank); `run::check_context` adds it to the facts; `WriterStatus.note_changed` (contract NC: the latest `write` run that wrote a text, its stored input's `owner_note` vs the current note, both trimmed) → `WriterStatusDto.note_changed` → the hint in `features/form/WriterBlock.tsx` (texts in `writerWords.ts`). **UCp (08C §7B.1, WV.1–WV.3):** `input::is_fact(decision, trusted)`: an `Unchecked(Low)` value is a fact iff its key is in the research trust in force (`trust::trusted_keys(..).research`, read from the live research slot in `writer_input`), so the request and the post-check (`check_context` reads the `fact` flags) both state it; `WriterStatus.new_facts` (the stored input of NC's run, shared helper `api.rs` `written_input`, holds a `fact: false` field with a value whose key is a fact now) → `WriterStatusDto.new_facts` → the "New facts since the texts were written" hint (`writerWords.ts` `NEW_FACTS`); `reads.ts` `trustChanged()` also marks `['writer', 'status']` changed. **UCp (08C §7B.2–3, WV.4–WV.7):** `defaults.rs` `INSTRUCTION_EN` / `INSTRUCTION_SV` are the publisher's-voice texts (the UCh texts frozen as `INSTRUCTION_EN_V2` / `INSTRUCTION_SV_V2`), the title formulas carry a detail line; `WRITER_DEFAULTS_VERSION` = 3: `from_slot` turns a stored text equal to any `_V0`/`_V1`/`_V2` text into the shipped default and sets `Instruction.newer_shipped` on each language whose own text remains (stored only when true; kept by `saved_over` from the stored slot, cleared by `reset_instruction`, the new `keep_instruction`, `export_value` and `import_value`) → `WriterInstructionDto.newer_shipped` → the offer in `features/settings/WriterInstruction.tsx` (`NEW_SHIPPED`, `USE_IT` = `writer_instruction_reset`, `KEEP_MINE` = the new command `writer_instruction_keep`, `services/writer.ts` `writerInstructionKeep`); `postcheck.rs` `BANNED_WORDS` gains 18 superlatives (62), `BANNED_PHRASES` drops "perfect for" / "perfekt för" and gains "most beautiful" (21). W3 (in the app): `api.rs` adds `status` (`WriterStatus`: the latest `write` run, its texts with hits, attempts, rewrites, the item's open findings, steps, cost, inputs, staleness, why Write texts would refuse); `ResearchDeps.writer_settings` reads the live `writer` slot of `settings.json` (`build_research`) |
| `fakes.rs`, `fixtures/` | scripted stand-in providers for tests; sanitised provider captures written by R1 (`fixtures/<provider>/`), never by hand |

### A run, step by step
1. **Trigger.** `session_arrange_next` (`commands/sessions.rs`) → `crates/integrations/src/arranged.rs`
   `arrange_and_next`: `SessionsService::arrange` sets `sessions.arranged_at` (first press only; no
   undo step, no `change_seq` bump), then `ResearchApi::arranged` queues a run (trigger `arranged`)
   when no blocking prerequisite fails, the session has a Main photo, and none of its runs is queued,
   running, finished or stopped at the cost limit (A19 `rules::run_rules::arranged_queues`: research
   starts by itself at most once per session; a failed or cancelled run may be retried). The app
   then goes to the Sessions page with the New session dialog open (`Header.tsx`; the command's
   `next_session_id` is no longer followed). `publish_preview` marks unmarked sessions the same way
   (`arranged::preview_for_publish`) and reports `researching` per item. `research_run` (the panel's
   Research / Run again) queues a `manual` run. A photo change creates no run.
   **CR17 SH4:** at a run's start (every trigger), before the form and input snapshots, `runs.rs::shop_read` reads
   the item's shop values again through `read_integration_values` (the adapter from `CommerceShopFacts::adapter`); a
   failure starts on the local values; line `research.shop_read`. MC-A1's write then takes the shop's value as
   `ai_prior`.
2. **Prerequisites** (`rules::run_rules::first_failing`, first failing wins; the panel shows its
   sentence): no integration · no model key · no visual-search key · a price missing · nothing to
   research · no field chosen · day limit · offline; plus `WaitingForEditor` while a run waits for
   Capture One's adjusted previews (`source_wait_seconds`).
3. **Start.** The research runner (`ResearchWiring` in `crates/integrations/src/lib.rs`: its own
   thread waking every 250 ms, its own `JobRunner` limited to kind `research`, one turn at a time)
   calls `ResearchService::tick`: one run runs at a time; the start transaction sets `running`,
   freezes the settings, form and input snapshots on the run row and inserts the `jobs` row.
4. **Stages** (`stages::execute`): 1 **observe** (one call over at most `observe_max_photos` photos,
   Main first) → 2 **find** (visual search on the cover, Main position 1) → 3 **read** (pages in
   reading order: shop, trusted, untrusted; until `max_pages` are obtained) → 4 **compare** (the cover
   against each obtained page that has images and lists the same kind of piece); stages 2–4 run only
   with the research setting `web_search` on (off by default, E12), and a search that cannot be had
   (out of credit, key refused) leaves 2 without candidates and the run goes on (E11) → 5 **labels** (one
   unit per photo stage 1 saw a marking on) → 6 **condition** (one unit over the Condition photos; no
   call when no condition field is chosen) → 7 **decide**. Each unit commits its output, its steps
   and the stage reached in one transaction, under a fingerprint; a committed unit never runs again
   (crash-safe, H4), and an `arranged` run reuses an earlier run's unit with the same fingerprint (a
   `manual` run reuses nothing). The cost stop rule (`max_cost_per_run`, `max_cost_per_day`) ends a
   run as `stopped_at_cap`.
5. **Decide and write** (`decide.rs`): per layout field its class, the evidence from the committed
   outputs, the confidence rules; one model call writes the reasons; one transaction applies the
   writes through `writes.rs` (`ai` + `suggested`; with an `ai_prior` when it replaced a default or
   shop value) together with the `concluded` / `not_determined` steps. `AppEvent::ResearchChanged` →
   Tauri event `research_changed {session_id}` → the form re-reads `research_status`.
   **Status across sessions (A6, 2026-11-17).** `research_status` also carries `queue` (`QueueView`:
   place in the MC-A6 start order, the running session's id and "name · SKU", `manual`) for a queued run.
   `research_overview(session_id?)` → `ResearchService::overview` (`runs.rs`): one pass over the latest
   run per unpublished session, the suggestion counts per item (the layout is read only for items holding
   a suggestion, through `derived_counts`) and the queued line; states `researching` / `waiting` (+
   position) / `to_review` / `done` / `failed`, plus `blocked` (+ the first failing creation
   prerequisite) for an arranged session with no run. The sessions list (`useResearchOverview(null)`,
   `features/sessions/ResearchPill.tsx`) and the session header (`useResearchOverview(id)`) re-read it on
   `onSessionsChanged` (which includes `research_changed`). Never N `research_status` calls for a list.
6. **Afterwards.** The person's Looks right / Clear / edit / Accept all / conflict resolution go
   through core (`services/attributes.rs`, `services/history.rs`; commands `attribute_ai_accept`,
   `attribute_ai_accept_all`, `attribute_conflict_resolve`), are undo steps and write
   `research_feedback` rows (MC-A12). Publish splits an item's values with
   `mechanisms/publish_partition.rs` (frozen / withheld / pending) and holds an item with pending
   conflicts at `PublishStep::Held` (MC-A10).

**Photo labels and mention tokens (CR3, A35 (5); corrections master plan §5 PN, PM).** At the start of
`stages::execute` the run reads the session's PN1 labels (`psm_core::mechanisms::photo_numbers::form_labels`: Main
and unreviewed `1…n`, Condition `C1…Cn`, the numbers the form shows) into `Ctx.labels`. Observe and Condition list
each photo by its `label` only (CR4, EK1A: Observe `{label, role}`, Condition and Labels `{label}`; no `index` or other
position in any request), Labels its one photo's label, and every one of them (plus Decide and the
writer, `writer::run::instructions_text`) adds `rules::mentions::MENTION_RULE`. Model text that is stored (Observe and
Condition note texts, the Labels transcription, Decide reasons, writer findings and questions) goes through
`map_mentions` with the call's `label → id` table (for Observe and Condition the photos **sent**, after the gateway's
eligibility drop: `Ctx::table_of(&sent_ids)`; the whole session for Decide and the writer), so
`[photo 2]` is stored as `[[photo:<id>]]`; our own step texts write the token (`mentions::token`). Old step texts
(`photo <id>`) are converted at read by `legacy_step_text` (`runs.rs` status). The writer reads the note's tokens back
as `[photo <label>]` (`mentions::for_model`, `writer/input.rs`); a condition observation keeps its `photo_id`
(`writer/note.rs` `Observation`). **One numbering (CR4, A35 (10)):** every photo number the model returns is a label
mapped through that same table (`stages::photo_of_label`): a read's `photos`, Observe's `marking_photos` (the Labels
units; anything else is ignored with the Observe detail line `marking label <items> ignored: not among the photos
sent`) and a Condition note's `photo` (its `photo_id`); a number, `""` or a label not in the table names no photo. The
schema (`adapters/openai/schema.rs`) makes them strings with EK1A's descriptions. `config::INSTRUCTIONS_VERSION` is 5,
and `Ctx::reuse` copies an Observe or Condition unit only from a run whose settings snapshot has the same
`instructions_version` (the Condition identity holds none; an unreadable snapshot counts as another version).

**The evidence kind (CR3, A35 (6); corrections master plan §5 EK).** Observe (with photos) and Condition reads
answer `photos` (the PN1 labels of the photos that show it, CR4), stored as `photo_ids` on each read; a visible field's read taken from
a label statement keeps that label's photo (`PhotoRead.from_label`). Each `decide_*` sets `Decision.evidence` through
`rules::evidence::evidence_of` (EK2: `photos`, `label_photo`, `listings`; Ask AI "Fill fields" writes
`selected_page`); the value and confidence are MC-A4's and never depend on it. The Decide input gives each field
`evidence: {kind, photos: [PN1 labels]}` and `DECIDE` says a photo value must be explained as read from the photos.

### Field classes (`rules::confidence::field_class`; first match wins)
never-written (MC-A1, `rules::write_table::never_written`: the Product step or group; media-list,
reference, rich-text, money and rating types; a non-writable field; the product title) · **not
chosen** (key not in `fill_keys`; treated exactly as never-written) · **derived**
(`detailed_condition.key`) · **condition** (the Condition group) · **attribution**
(`attribution_keys`; HA2: never above `low` on looks alone) · **measured** (dimension, weight) ·
**visible** (everything else).

**The cost ledger (CR1; v2 CR4, corrections master plan §5 SP v2).** `research_call_costs (id, call_id UNIQUE, run_id,
session_id, deleted_session, source, stage, started_at, cost_micro_usd)`: one row per paid call, written by the gateway
with each cost update (`store::record_call_cost`: the call's run, the run's session, `source` = `spending::Source::of`
the run's trigger). `call_id`, `run_id`, `session_id` name a row only while it exists: retention (`store::delete_call`)
sets `call_id` NULL, and "Delete session" (`crates/infra/src/sqlite/session_delete.rs`) sets all three NULL and gives
the rows a `deleted_session` number; no row is ever deleted. `schema::ensure` backfills once when it creates this shape
(from CR1's five-column table: copied rows, orphans with source research, run remainders as stage-less rows).
`spending::report` and today's spend for the day limit (`store::ledger_costs` → `rules::cost::day_spend`) read the
ledger alone; `ResearchApi::spending` supplies Settings (a deleted session's entry has `session_id: None`).

### Storage
- Every research table is in the app database and written inside the app store's transactions
  (`SqliteStore::research_transaction` hands the closure the `StoreTx` and the raw connection).
  **Nothing is in the numbered migration list.** Two idempotent steps create the schema:
  `crates/infra/src/sqlite/ensure.rs` `ensure_research_columns` (run by the store at every open):
  `attribute_values.ai_prior`, `attribute_values.ai_evidence` (CR3: EK2 JSON `{kind, photo_ids}`, beside
  `ai_reason`; `None` on older rows), `publish_items.{frozen_attribute_origin, pending_conflicts,
  resolved_attributes, released_at}`, `sessions.arranged_at`, table `research_feedback`; and
  `psm_research::schema::ensure` (called by `build_research` in integrations `lib.rs`): tables
  `research_runs`, `research_steps`, `research_calls`, `research_call_costs`, `research_outbound`,
  `research_stage_outputs`, and (W2) `writer_findings` (the writer's findings and questions per
  item; `delete_session` removes a session's rows). Columns: research master plan §6.4, writer
  master plan §4.
- Settings: the `research` key of `settings.json` is an opaque JSON slot in `psm_infra`
  (`Settings.research`); its shape is `ResearchSettings`. The engine reads it live, so a save is a
  simple update; only a change of `research.providers` rebuilds the App.
- W3: the `writer` key of `settings.json` is the writer's opaque slot (`Settings.writer`, shape `WriterSettings`),
  validated by `WriterSettings::validate` in `SettingsSetContext::prepare`, merged field by field like `research`,
  read live by the engine; nulled in the rebuild comparison, so a save never rebuilds the App.
- Keys: Keychain only, under the app's one service, accounts `research-model-key`,
  `research-search-key`, `research-reader-key` (`crates/research/src/service.rs`).

### App-side touchpoints
Core: `domain/research.rs` (`Feedback`, `FeedbackAction`), `mechanisms/{name_key.rs, sameness.rs,
publish_partition.rs}`, `PublishStep::Held`, `RowLabel::WaitingForYou`, `AppEvent::ResearchChanged`,
`Imaging::render_research` (implemented in `crates/infra/src/imaging/research.rs`),
`CommerceAdapter::public_listing`. Commands: `apps/desktop/src-tauri/src/commands/research.rs`
(`research_status`, `research_run`, `research_run_many`, `research_trust_records` (UCi), `research_settings_reset`, `research_secrets_set`,
`research_secrets_state`, `research_site_add`, `research_site_remove`, `research_sites_reorder`,
`research_export`; each answers `research_unavailable` when the engine could not be built, and the
rest of the app works: HA4), `commands/writer.rs` (W1 `writer_note`, `writer_look_again`; W3 `writer_status`, `writer_request(session_id, origin)`, `writer_request_many(session_ids)` with origins `next_to_review` / `all_checked` / `write_texts`, `writer_finding_answer`, `writer_finding_dismiss`; W4 `writer_settings_get`, `writer_settings_save(value)` (the whole slot; the versions rule `WriterSettings::saved_over` / `push_version`), `writer_instruction_reset(language)`, `writer_preview(language)` (built by `writer::run::request_of`, the function a run's call uses, over `writer::input::assemble`); same refusal), `session_arrange_next` in `commands/sessions.rs`, `ResearchSettingsDto`
in `commands/settings.rs`, `researching` / `n_withheld` / `conflicts` in `commands/publish.rs`.
Frontend: wrapper `apps/desktop/src/services/research.ts` (W1: `services/writer.ts`; the note block
`features/form/ProductNote.tsx` under the panel's steps, re-read with the panel's status; W3: `features/form/WriterBlock.tsx`
(`useWriterStatus`, re-read with the form's research status, and the block at the top of `AiReviewTab`),
`features/form/WriterPanel.tsx` (the panel's Writer block), the **Write texts** button in `FormDialog`'s Product step,
and `requestTexts` in `features/sessions/reviewQueue.ts`, which `AiReviewTab`'s "Next to review →", `Header`'s "Next to
review" and `FormDialog` (closing Details or unmounting while AI review shows "All checked ✓") call fire-and-forget). W4: `features/settings/WriterSection.tsx` (with `WriterInstruction.tsx`, `WriterExamples.tsx`; loaded when first opened, saved whole by **Save writer settings**) and the nav entry "Writer" after "Research".
**Title suggestion and publish (W3, writer master plan WC4.7–8).** The writer writes `product.title` as an
attribute row; `form_get` shows it in place of `items.title` while it is `ai` + `suggested` (or `accepted` and equal to
`items.title`). `accept` / `accept_all` also set `items.title` in the same undo step; `keep_previous` deletes the row;
`clear` on a shown suggestion clears the row only; a human title edit deletes the row (feedback `edited`). Undo and
redo restore the row and `items.title` together (`history.rs` checks the title beside its row). `partition` skips
every `product.title` row and `partition_in` passes the built-in definitions too, so a description with a prior is a
real conflict (held). A29: a title that is only the item's SKU is no stored state for the writer
(`writer/writes.rs::sku_placeholder`), and `ItemsService::adopt` records the shop title as the link's title base. On
publish, the Shopify adapter's `update_title` reads the product's handle (`ProductHandle`) and, while it is still the
SKU's (`adapter::sku_handle`), sends the title's handle (`adapter::handleize`) with `redirectNewHandle: true` in the
same `productUpdate`; once more with `-<sku>` when Shopify says the handle is taken. There is **no `features/research`
folder**: the panel and pills are in `features/form/` (`ResearchPanel.tsx`, `AiPopover.tsx`,
`AiPill.tsx`), the settings in `features/settings/` (`ResearchSection.tsx`, `ShopFieldPicker.tsx`),
conflicts in `features/publish/ConflictList.tsx`, the button in `features/shell/Header.tsx`, the
"Arranged" pill in `features/sessions/SessionRow.tsx`.
**Trusted fields (UCi; 08A §7B, 08B MC-A10 amended; master_plan_uc_review §4.4, §5 WR, PT, TR).** One predicate,
`psm_core::mechanisms::review::waits_for_review(row, definition, &TrustedKeys)` (with `is_trusted`), decides whether
an AI suggestion waits for review: a live `ai` + `suggested` row that is not trusted, or is a conflict. Its readers:
`ResearchService::derived_counts` (so `status.to_review`, `overview` and the sessions' pills), `partition(values,
definitions, layout, trusted)` (a trusted low row with no prior is frozen, never withheld; a trusted conflict stays
pending), `AttributesService::accept_all_with(item, trusted)` (skips trusted rows; `accept_all` = nothing trusted) and
`AttributeValueDto.waits_for_review` (set by `AttributeValueDto::of` with the definition and the trust; `From<Value>`
uses the untrusted rule). Trust lives in the settings keys `research.trusted_keys` (∩ `fill_keys`) and
`writer.trusted_keys` (∩ the writer's five text keys; refused on save otherwise; carried by Export/Import), combined by
`psm_research::trust::trusted_keys`. Core reads it through the port `ports::trust::TrustSource`; the app's
implementation is `psm_integrations::trust::SettingsTrust { paths }` (reads `settings.json` at each call), wired with
`PublishService::set_trust`. A publish reads the trust **once per preview and once per confirmation** (the confirm's
preview and its `SuggestionsChanged` recheck share it); inside the confirmation transaction a trusted, non-conflict
`product.title` suggestion is accepted by `services::attributes::accept_trusted_title` (status `accepted`, prior
dropped, one `research_feedback` row with `FeedbackAction::Trusted`, `items.title` set, **no** undo step) before the
title is frozen. The record: `ResearchService::trust_records(keys)` (`TRUST_RECORD_WINDOW` = 100 latest checks per key
over all items; actions `accepted`/`edited`/`cleared`/`kept_previous`; `trusted` is not a check) → command
`research_trust_records` → `services/research.ts` `trustRecords` (read guard class `read`).
**Review queue (A19).** `features/sessions/reviewQueue.ts`: `useReviewQueue(current)` reads the sessions list's
order (`listSessions({filter: 'all'})`) and every session's research state (`useResearchOverview(null)`); a session
waits when its state is `to_review` (`waitingForReview`). `nextToReview(order, waiting, current)` is the first waiting
session after the current one, wrapping round. `App.tsx` holds the queue and `goNextToReview` (closes Details, opens
the next session's page, or the Sessions page with "All reviewed"), passed to `Header` (`reviewQueue`; the
button rule is `showsNextToReview`: arranged, research `to_review` or `done`, others waiting) and through
`WorkspacePage` (`reviewQueue`) to `FormDialog` (`reviewFirst`: opened without a position it lands on AI review once
when suggestions wait; `review` → `AiReviewTab.nextToReview`, shown as "All checked ✓"). `SessionsPage` filters its
rows with the "To review · n" toggle.

### The tool (`crates/research-tool`, package `psm-research-tool`, bin `psm-research`)
A dev-Mac CLI over the same crate (one-way: nothing in the app depends on it). `accept` opens the
real `App` headless on a scratch data folder with a stand-in read-only shop, runs the real engine
and adapters over the test pieces and exports each run; `score-accept` scores the exports against
the answer key; `report` summarises an export (or a benchmark recording); `replay` re-sends one
recorded stage of one run, optionally with another model, effort or instructions file; `probe`,
`bench-search`, `bench-models` are R1's benchmarks. Commands: `05_working.md` §Research tool.

## Dimension illustrator (book `08D`; `docs/implementation/master_plan_illustrator.md` §4–§5; ID1–ID3)

DS1 adds `Drawn at` to each Original and set view. A set's value overrides its Original only when present. `mechanisms/drawing_size.rs` answers size, missing fields, scale groups, above-view placement and the suggested fields from the effective guide. `DimensionGuideService` validates confirmations and loads the active item's values; SQLite `guide.rs` persists the confirmation in the three guide view/change tables. The command read returns stored, sizable and suggested values, while both saves notify the illustrator through `guide_save`.

**Waiting for sizes (DS6, MC-DI12).** Before anything is spent the illustrator asks `illustrator/sizes.rs` `SessionSizes`
(the guide in use, the item's values, units and counts → DS1's `view_size`) which exported views cannot be sized
(`sheet_plan.rs` `ViewWait`). A detail view never waits. The card's state is derived at read, never stored, first match:
`not_set_up`, `waiting` (no photo in the container, also for a view that has a drawing), `waiting_values` (`reason` = the
missing measurements' names, guide order), then the states below; a drawing the owner removed stays `removed`.
`scan_views` makes a photo a candidate only when one of its exported views can be drawn now, or all are detail views; a
queued run whose photo has no such view is not started (`may_start_run`). A run draws the photo once: a waiting view of it gets
the drawing and its points with `webp_sha` NULL, and the next scan composes its file with no call once
it is sized. A delivered drawing whose view waits keeps file, points and approval but is not ready and not sent
(`PublishDrawings::waiting`; an error there stops the preview and the confirm). Draw, Redraw, Send back, Tap the piece,
Use another shot and Use the other attempt answer `view_not_ready` (`data.state`, `data.names`) and store nothing; "Back to shot N"
drops the choice, and the scan starts the shot when the value comes. Exception (`SessionSizes::exempt`): a published session with no `sheet_key` on
any drawing keeps today's states for the files a finished publish has sent. The scan is noted by every value, count, guide, set and type
write; `session_actions::note_drawings` does it for the writes that send no event (item type, shop read).

**The plan of a session's sheets (DS7, MC-DI7 to MC-DI11; `illustrator/sheet_plan.rs`).** Every delivered drawing is a
1600 × 1600 PNG sheet, and the drawings of a session are planned together. `SheetPlan::new(guide, values, list keys)` is
pure: groups (`main`, `extended`, `detail:<view>`, `view:<view>` for a view without a container), each view's position and
size in tenths of a centimetre. `sheet_key` is SHA-256 over what a file depends on: `place::LAYOUT_VERSION` (4), position,
the scale as text (`w:<tenths>` / `h:<tenths>` at `s0`, `c:<hundredths>` after a search, `none`), size, the drawing's sha,
the framing, the lines (spec without `distance`, mark, printed numbers) and the geometry **as stored on the row**. A file is
composed again exactly when its key differs from `illustrations.sheet_key`: NULL = never on the sheet, `''` = asked for and
not composed yet, `too_many:<key>` = its lines fit at no scale (card state `too_many_lines`, not ready, tried again only
when an input changes).
There is one path, `ResearchService::recompose(&SheetWork)`, one session at a time (`IllustratorLive.composing`), with a
`Purpose` (DS9): `Change`, `Scan`, `Publish`, `Redo`. Its callers: `recompose_session` (the scan: values, guide, set, start-up),
`actions.rs::recompose_by_hand` (points, marks, framing) and `run.rs`'s `result` (the run's drawing, rows and end are
written by the same transaction as the recomposed siblings: the run's own views `DrawingChange::Delivered`, siblings
`Redrawn`). It reads all inputs with SQLite's `total_changes()`, composes outside every lock, and writes the whole session
in one transaction that first checks the count: another value means reading and, when an input changed, planning again
(`PLAN_TRIES`); files of a thrown-away plan are removed. While a run is open for the photo of a drawing, or a publish is
under way, nothing is composed: a hand action stores its inputs with `''` and keeps the old file, and the session is asked
again when the run ends or `PublishProgress` says Done, Failed or Cancelled (`ResearchObserver`). **Published sessions:** a
guide, setting or version change does nothing; a value change (compared with the snapshots of the last compose, where the
"Drawn at" fields stand under `size:<key>`), a point, a framing or a drawing puts the whole product on the sheet.
Cost: a group whose stored keys all equal the keys at `s0` is not searched; a searched scale is kept in
`IllustratorLive.scales`. Log: `illustrator.sheet.composed` (before the write), then `illustrator.redrawn … reason=
calls=0`, `illustrator.sheet.fit` (a warning past a ratio of 1.15) and `illustrator.sheet.shrink`.
**Redo published drawings (DS9, MC-DI11; `illustrator/redo.rs`).** `illustrator_redo_published` starts a pass (nothing while
one runs); the research runner's turns do it, one session per turn after the scan (`redo_turn`). The first turn finds the
published sessions with a drawing that differs from the plan (`sheets_differ`, nothing composed). A session is redone as a
whole (`Purpose::Redo`: no call, approvals kept, "changed after publishing") or left untouched and listed with what each view
needs: an unsized view, a line that would lose its place or not fit, "Publishing now", "Drawing now", "Could not be redone".
Progress and list (`illustrator_redo_status`, `RedoStatus`) live in `IllustratorLive.redo`, in memory only: after a restart
nothing runs and a new press goes on with the rest. Each step emits `IllustratorRedoChanged` → `illustrator_redo_changed` →
`qk.illustratorRedo()`. Nothing is sent to the shop. Log: `illustrator.redo.done redone= attention= ms=`.
On screen (DS10): `features/settings/RedoPublished.tsx`, last in `IllustratorSection`, reads that key only (progress, end, list).
**The waits on screen (DS10).** `DimensionCard.tsx` says each wait (`wordsOf`, words in `drawingWords.ts` `SIZE_WORDS`) and
`isWaiting` keeps the large view's Tap the piece off; `CardWords` makes "Set up this view…" a button for the card and the
large view. It calls `openViewInSettings(itemType, viewId)` (`settings/dimensions/useDimensionsNav.ts`), which finds the
view's set (none when the Original has it, else the set whose guide lists it; a set's view ids are never an Original's),
keeps the place for `takeRequestedView` and opens the Dimensions category; `SettingsPage` starts on that place.
**What is shown of a sheet (DS8, MC-DI8 "Points", MC-DI13).** Nothing of this is stored on a row; the PNGs lie in
`illustrations/render/`. `sheet_plan.rs::sheet_image` draws one view as it is delivered, with a highlight or without
numbers (`illustration_render`), or with lines that are only tried (Try on). `bare_sheet` is the sheet without lines for
Place points, always at the group's `s0`, so the piece stays where it is while several lines are saved one after another;
`BareSheet` carries points both ways (`ends`, `to_drawing`). Stored points and geometry keep their form (unframed
drawing). `setup.rs::example_render` (As published) plans the type's views with the sample values and takes the other
views' ready examples into the scale search. A view that cannot be sized now is shown at its drawing's own proportions.
The kept reference, the example drawing and the measuring page (`illustration_drawing_get`) keep the old composition.

**View setup (VA3a).** `crates/research/src/illustrator/setup.rs` owns the view's **example drawing** (one row per view and shot in `dimension_view_examples`: `generating` → `ready` | `failed`, a `generating` row left by a quit becomes `failed` `interrupted` at store open; made by one style call and one check in a finished `setup` run of session 0, or reused free from the view's kept reference or a recent piece's drawing; files in `GuideFiles`), and the reads on it with no call: the outline (`example_outline_for`, 512 px), the lines on the example (`lines_on_example`: stored ends, rule lines placed on the silhouette, a kept reference's geometry, or none), the rule choice for drawn ends (`rule_for`), sample values and the As published render (`example_render`). The spec keys `ends`, `distance`, `number_side` and the rule `example` are read by core's `GuideLineSpec`, handed to the engine by `place::line_spec` (`layout` offsets by `distance` rows and moves the number to `number_side`; `Rule::Example` is placed from the `SpotMap` keys `example:<line id>:a|b`; until VA5a an example line on a piece waits for points). Core's `DimensionGuideService` owns the **line drafts** (`dimension_line_drafts`: `drafts`, `draft_add`, `draft_update`, `draft_remove`, `draft_confirm`, `line_move`); confirming writes the guide line and deletes the draft in one SQLite transaction (`guide.rs::draft_commit`); readers of the guide never read drafts. `apps/desktop/src-tauri/src/commands/view_setup.rs` exposes the 13 `view_*` commands (`view_example_make` answers `generating` and finishes on a blocking task, then emits); `apps/desktop/src/services/viewSetup.ts`, `qk.view*` keys and `reads.view*` carry them to the window. VA3b:
`ViewExampleDto.drawing_path` is the ready drawing's file (`IllustratorApi::example_path`), so the window shows it
without a second command; `rule_for` takes the set (a set's shot decides the rule), and moving a confirmed line's ends
is the service's `IllustratorApi::line_move` (the command only passes it on; `part`, `direction` and `flip` are
carried); a refused Redraw (`no_key`, `day_limit`, `offline`) leaves a `ready` row as it is; a tilted Across line's
height is the mean of its two ends; As published draws a legacy Across gap at its across height, as a piece does.
**Setup turns (VA4a).** `IllustratorApi::assistant_status` checks key, day cap and connectivity. `setup_begin` marks a draft thinking; `setup_finish` makes one finished session-0 `setup` run and one gateway call with the highlighted example only. The setup picture is composed with its margin; `drawn` and answer `ends` use that same picture frame, and answer ends are converted back to example-drawing coordinates before `accept_answer` checks and snaps them through `snap_end`. The checked result is stored as a proposal, question or unplaced draft. Answers and landed-wrong corrections start later turns; only `draft_confirm` writes a guide line. The Tauri ask/answer/fix commands return thinking and finish on a blocking task. `dimension_line_drafts.last_proposal` preserves the last accepted proposal for the confirmation log.

**Drawing by example (VA5a).** A piece's `illustrate` run places rule and spots lines, then `illustrator/example.rs` makes one `example` call for its remaining example lines using the annotated view example and the new piece drawing. Accepted ends enter the spot map as `example:<line id>:a|b` before composition. `setup.rs::try_candidates` lists recent piece drawings for a view; `try_on` places its current lines on selected drawings, makes one session-0 setup run for any example calls, and puts each piece's sheet in the render cache without changing the pieces.

- **Guide** (core): `services/dimension_guide.rs` (`DimensionGuideService`) over the tables
  `dimension_guide_dimensions`, `_views`, `_lines`, `_references` (`infra/sqlite/ensure.rs`, `guide.rs`). One guide per
  item type: dimensions (each an eligible Dimension field), views (each on a template container = a shot, or a detail of
  another view), lines (a `GuideLineSpec` rule per view and dimension), references (a kept drawing per view, files in
  `<data>/dimension_guide/<sha[..2]>/<sha>.webp`, `GuideFiles`). Dev import: `psm-research guide-set`.
  `dimension_guide` chooses starting sides by meaning (height on the right, width and depth below) and the next free
  row; `suggested_place` sends a second overall width line above the piece (`08D` §32 point 8: `line_add`,
  `set_line_add`, and the assistant's first proposal in `setup.rs::accept_answer`). `line_add` creates a line; `line_set` updates the existing line for a dimension and refuses an occupied side and
  row. A view cannot hold two lines at the same side and row.
- **Lines: Beside the part** (CR39; book `08D` §23; `master_plan_corrections.md` §5 BE): an Outside, Straight line's
  spec may carry `beside` (serialized only when true; its `side` stays and is the fallback). `place::place_lines` lands
  it per piece (`place::{reach, landed_side, land}`): an `extent` line by where the piece reaches furthest (a height's
  highest point, a width's widest row), any other line from its placed ends; the middle fifth keeps the fallback; never
  a call. The landed side is stored with the ends (the geometry entry's `"side"`, read back by `placements_from` and
  `settled_placements`), and a moved line takes the lowest free row of its new side after every fixed line keeps its
  row (`layer::stacked_rows`' second pass). The example's lines (`ExampleLine.side`), As published (`published_drawn`)
  and Try on show the landed side. A switch recomposes unpublished drawings with no call (their sheet key changes), never asks
  the example call again (`place::side_free`) and, as every guide change since DS7, leaves a published session alone.
- **Lines: cut where they cross** (CR40; book `08D` §24; `master_plan_corrections.md` §5 XG): between the layout and
  the SVG, `illustrate::cross::strokes` describes every composed drawing as strokes (each line's extension lines,
  dimension segments, ticks and number box), finds the crossings (one line never crosses itself; near-parallel strokes
  and a shared guide do not count), cuts the yielding extension line with a gap of 2.5 line weights and drops stubs
  shorter than four line weights (never the piece at its own line); `layer::line_svg` draws the pieces. A drawing
  without a crossing is drawn as before. `place::LAYOUT_VERSION` (part of the sheet key) recomposes every settled unpublished drawing once
  when it is raised, with no call. `cross::pairs` names the lines that cross (the one cut more often first) with a side that would
  shorten its guide lines; `place::view_crossings` names them for Try on (not stored).
- **Settings Views: lines that cross** (CR40): under the stage, while the view's example is ready, a note
  (`role="note"`, "Lines that cross") says which lines cross on the example drawing (`view_example_crossings` →
  `ResearchService::example_crossings`, over what As published draws); Try on's results carry `crossings` and the
  panel counts them over the pieces tried (`crossingRows`). Words only: nothing is moved, nothing in sessions.
- **Settings Views: Beside the part** (CR39): the line card's Side control has a third option, `Beside the part`, for
  an Outside, Straight line (confirmed or proposed) with the hint `besideHint(side)`; a draft carries `beside`
  (`dimension_line_drafts.beside`, `DraftPatch.beside`, `last_proposal`), the setup agent's schema answers `beside`
  (`SETUP_INSTRUCTION`) and `accept_answer` keeps it only for Outside; `draft_confirm` drops it for Across or Aligned.
- **Guide sets** (IC2; master plan illustrator §4.9, §5 GS): the guide follows the shooting template's sets (the
  template's set choice is the only choice; the guide has no conditions). A set stores only its differences, keyed by
  `template_rules.id`: `dimension_guide_set_changes` (an Original row left out, a view's shot, a line's spec) and the
  rows it adds (`dimension_guide_set_dimensions`, `_views`, `_lines`; ids from `GUIDE_SET_ID_BASE` = 2^40, seeded by
  `ensure_guide_set_tables`). `mechanisms::dimension_guide::effective(original, diff)` builds a set's guide (the
  Original's entries minus left-out, changed where changed, then the added ones, positioned after the Original's) and
  `marked` its Changed / Added / Left out marks. The set edits are `DimensionGuideService::set_*` (each one write,
  answering `GuideSetView`); in the Original a view's shot may be a shot a set added, in a set only a shot of that set.
  `for_session(session_id)` = `effective(Original, diff of session_view(..).rule_id)` (`TemplateView.rule_id`, chosen
  by `template_rules::settle`): **every guide read of the illustrator and of publishing goes through it**.
  `shot_groups` feeds the shot picker (`dimension_guide_shots`). Removing an Original dimension, view or line deletes
  the set rows on it; `rule_delete` deletes the set's guide rows and its added views' illustrations in the same write.
- **Illustrations** (research crate, `illustrator/`): tables `illustration_drawings` (one per (session, source photo):
  the drawing PNG and an other attempt, check outcome) and `illustrations` (one per (session, view): state, approved,
  `approved_by` (`hand` or `publish`, read only while approved; older NULL means hand),
  geometry, human points, values snapshot, WebP, and `not_on_piece`: the Not on this piece marks, `{line id: the line's
  entry}`, CR37, `framing`: the drawing's framing as `CompositionValues` JSON, NULL = none, UCe, and (DS5, MC-DI13)
  `file_format` (`webp` | `png`, default `webp`; `Illustration.file_format: DeliveredFormat`) and `sheet_key` (NULL =
  not on the sheet; see "The plan of a session's sheets"), added by `ensure_delivered_format_columns`), files under
  `<data>/illustrations/<sha[..2]>/<sha>.{png,webp}` and renders in `<data>/illustrations/render/`. `webp_sha` keeps
  its name and means "SHA-256 of the delivered file"; its path, ending and media type follow the row's `file_format`
  (`IllustrationFiles::delivered_path(sha, format)`, the one path function; the card's `webp_path` comes from it). A
  delivered PNG and a drawing layer share the folder and the `.png` ending, so a file goes only when
  `store::sha_in_use` finds the sha in no role (delivered file, drawing layer, other attempt): `forget_files`
  (`IllustrationFiles::remove_unused`) and Delete session / retention (`delete_illustration_rows`).
- **Framing a drawing** (UCe, book `08D` §28.5, master plan uc illustrator §6 FR): every site that loads a session
  drawing to compose, show or place it goes through `place::framed_drawing` (both layers, the view's `DrawingFrame`,
  both sizes; actions use `framed_of`). Answers are accepted on the unframed layer, mapped into the framed one and
  placed once there (`place::place_framed`); `geometry` and `human_points` stay in **unframed** coordinates
  (`sheet_plan.rs` unmaps what it stores); readers of stored geometry map it first (`settled_framed`,
  `FramedDrawing::map_geometry`). The run's own style, check and spots steps and Settings' candidates keep the raw
  drawing. Commands `illustration_frame_get` / `_set` / `_clear` (`IllustratorApi::frame_*`): set validates with
  `mechanisms::composition::validate` (kind `normal` only), stores and recomposes once with no call
  (`illustrator.framed`), a published session's row a `drawing_redrawn` change; a new `drawing_id`
  (`put_illustration`) or Use other attempt (`swap_attempts`) clears it; a `place` run on the same drawing keeps it.
- **Runs**: a research run with trigger `illustrate` (`trigger.rs` queues it after the quiet time once the shot's photo
  has its adjusted preview; `runs.rs` starts it first, tier 0, ignoring research prerequisites; `run.rs` commits the
  units cutout → style:n → check:n → code → spots → result through the call gateway; a fallback draws the code drawing).
  The spots call also asks for every **Repeated parts** line's parts (CR34: `Parts: <name> — along the <side>`); the
  geometry keeps such a line as `{line_id, rule: "parts", parts: [{a, b, origin}], model_parts, unplaced}`, and a
  changed entry count drops `model_parts` and asks again (only when `may_queue`).
  Illustrate runs never show in research lists or the overview.
- **The piece** (IC4; master plan illustrator §5 PC, TP; book 08D §17 item 1): the cut-out finds every object of the
  whole photo (Vision: one scaled mask per instance, at the photo's size) and `psm_illustrate::choose` keeps one: a
  **tap** keeps the object under it (else the nearest; the tap ignores the framing); otherwise the object with the
  largest **share inside the framing** (shares within `TIE_SHARE` 0.05 tie; the tie goes to the object nearest the
  framing's centre; an object wholly outside is never kept; no framing = the whole photo, so the object nearest the
  photo's centre). The framing is mapped back to the unturned photo by `mechanisms::composition::source_box` — the only
  inverse of the renderer's turn / flip / straighten (`infra/imaging/render.rs`). The `cutout` unit's identity is
  `{photo, framing: composition revision, tap (millionths), rule: PIECE_RULE}`; its output `{mask, by, seen, error?}`
  and its step "Cut out the piece: kept the object …" say which object and how many were seen. The style input stays
  the whole photo cropped to the kept object (IMG.2). **The tap** (`illustration_tap_piece`, TP2) is stored in
  `illustration_taps` (one per photo, with the photo's composition revision), queues a `correct` run (it counts toward
  the day's corrections), is used by every later run of that photo while the revision is the same, and is deleted by
  the next cut-out after a framing save; the card carries the valid tap as `piece_tap`.
- **The cut-out's two looks** (UCk; book 08D §30.1; master plan uc_1217 §6 SL): `psm_illustrate::framed::
  cut_with_second_look` runs the first look on the whole render; when it finds nothing inside a framing smaller than
  the photo (`NothingInFrame` or `cutout::NO_FOREGROUND`, typically the owner standing at the side of the shot), it
  crops the render to `framed_box` (the research crop's pixel rule), writes it as a PNG scratch file
  (`ResearchFiles::temp_path`, removed after), looks again there by the same `choose` rule (a tap inside the framing is
  mapped into the box; one outside is dropped) and places the mask back on the whole render (`Mask::placed`). The unit's
  output gains `look: whole | framed` (and `framed_seen` on a failure); `PIECE_RULE` is 2. No paid call is added; only
  when the second look also finds nothing does the run fail with `NO_PIECE_REASON`. Tests fake it with
  `FakeCutout::by_size` (answers by the input's size; `received()` lists the sizes).
- **Settings saves reach drawings** (CR41): every successful Dimensions guide save calls `IllustratorApi::guide_saved` with its item type. `IllustratorLive.guide_saved` collects types until the next runner turn, which uses the `items_item_type` index to add every session of those types to the normal scan. This gives each session the same scan as at start-up.
- **The set in use changes** (IC2 GS.7, `sheet_plan.rs::settled`): each illustration keeps `lines_snapshot` (its
  view's effective lines at its last compose; `''` before IC2, filled at the next compose). On a scan, a view
  whose shot changed goes out of date (DI5.6); a view whose lines changed has them placed again on the stored drawing
  and recomposed with no call (`reason=lines`), unless a new named spot has no answer, then one `place` run is queued
  (and the snapshot written, so it is not queued again); with `illustrator.auto` off nothing is queued (08D §5.2):
  the view is recomposed with no call, that spot's line left unplaced (`needs_points` "Show where …", Place points on
  the card), and the snapshot written so value redraws go on. A view the set leaves out keeps its illustration, unlisted
  and never published.
- **After the run** (`actions.rs`): value redraws (no call; a value that comes later places its line: a rule line at
  once, a spots or example line by one `place` run, CR37), out of date on a source change, the card actions (Not on this
  piece and Show it again recompose with no call; CR37, book `08D` §22),
  corrections per local day, keep as guide (backend only: the cards' button is gone since MTC2), render. The wiring (`integrations/src/lib.rs`) notes a session on
  `PhotoAdded`, `PhotoChanged`, `SessionChanged`, `HistoryChanged` (a form save), `ResearchChanged`, and tells the
  engine at the runner's next turn with the time it heard it. Delete session and retention drop the session's
  illustration rows and their unreferenced files (KG.3); references stay.
- **App**: `AppHandles::illustrator` (`IllustratorApi`, `None` exactly when research is); commands in
  `commands/dimension_guide.rs` and `commands/illustrations.rs` (all answer `research_unavailable` without the engine);
  event `illustrations_changed {session_id}`; the cut-out is `VisionCutout` (tests: `ResearchTestSeams.cutout`).
- **Screens** (ID3; words and layout from `docs/intention/evidence/design/08D_dimension_illustrator.html`):
  - *Workspace* (`features/workspace/`): `DimensionsStrip.tsx` (+ `useIllustrations.ts`) below Condition holds the
    list and the Remove dialog (`RemoveDrawingDialog`); the handlers and which view is open live in
    `useDimensionStage.ts` (UCd), shared with the form's AI review section `features/form/ReviewDrawings.tsx`
    (`reviewDrawings` is the listing rule RV.1, `useReviewDrawingsCount` the form's badge/landing count; its large view
    portals into the form's `[data-drawings-stage]` layer over `MediaColumn` through `DimensionStage`'s `container`). `DimensionCard.tsx` is one view's card and owns the per-state
    tables (`pillOf`, `wordsOf`, `actionsOf`, `primaryOf`) that the large view reuses through `DimensionActions`.
    `DimensionStage.tsx` is the large view, a portal into `#dimension-stage-root` (rendered by `Stage.tsx`, over the
    photo); a photo choice closes it, including a choice of the current photo. Arrow keys reach the workspace and
    change photos; while open it holds back the workspace's other keys (A, C, ⌫, Space, F, I) and Esc closes it.
    `PlacePoints.tsx` works on the sheet without its lines (`illustration_points_get`, DS8) and maps the pointer with
    the pure `toNormalised`. `illustration_points_get` lists a part's stored human points even while its parts line is
    unplaced (CR43). The drawing, lines and handles share one `.place-frame` at `shownRect`, the same rect
    `toNormalised` maps into, measured again on resize. After a store,
    Done reads the points again and stays open once on the first line or part without a place (CR43).
    `SendBackPopover.tsx` and
    `KeepAsGuideDialog.tsx` are the two remaining actions. CR37: a Needs points card whose asked line's measurement is
    not required has a third button, Not on this piece; a left-out line shows "<name> is left out · Show it again" under
    the card's words and in the large view's notes (`LeftOutLines`). IC4: Place points lists every line of the view by name
    ("· not placed" while it has no ends), the picked line highlighted and the only one that moves (PP); the large
    view's Photo has "Tap the piece" → "Redraw from this piece", and Send back has "Tap the piece on the photo" (the
    note goes with the tap; TP4). **The drawings travel with the session** (DS): `illustrationsCache.ts` asks the list
    when `WorkspacePage` opens a session (not the Unassigned), shares a read already on its way with the strip,
    remembers the last answer of up to eight sessions for this run (a session seen before shows its cards at once; a
    session never seen shows none of another's) and loads each answer's WebPs ahead once per path; `useIllustrations`
    reads it.
  - *Settings* (`features/settings/`): the Dimensions category lives in the Settings shell (VA2; see "Settings kit and
    shell" below): `dimensions/MeasurementsPage.tsx` (what an item type is measured for; with sets, the header's "Set"
    select) and `dimensions/ViewsPage.tsx` (VA3b: one view's lines, set up by hand on its example drawing; the old
    `DimensionsSection.tsx`, `DimensionLineEditor.tsx`, `GuideSetBar.tsx` and `ShotPicker.tsx` are gone), `IllustratorSection.tsx` (the `illustrator` slot, one save per field; a patch's top-level
    field replaces the stored one, so `style` and `models` travel whole). "Dimension drawings key" sits in the
    Shopify block of `SettingsPage.tsx`. Illustrator is hidden with Research.
  - Commands added for the screens: `illustration_cancel_source` (a view's first drawing has no illustration id),
    `illustration_points_get`, `illustration_reference_render`, `illustrator_example_add` / `illustrator_examples`
    (example display copies in `<data>/dimension_guide/examples/`).
- **Runtime after the 2026-12-16 usage corrections** (UCa; book `08D` §27; `master_plan_uc_illustrator.md` §6 LF, CD,
  RT, QS, FP, FU, DL):
  - *No local drawing unless asked for:* `IllustratorSettings.local_fallback` (default off). Off, a run whose
    `style:1` gives no PNG delivers nothing: `run.rs` `draw` returns a `Delivery` with `failure =
    place::plain_failure(why)`, which `result` writes as the run's `error` and every view's `reason` (view `failed`),
    logged `illustrator.failed`. On, the code drawing as before. The trigger never retries a failed photo.
  - *Code drawings count as not drawn:* Draw (`illustration_draw`) and the trigger decide "drawn" by
    `store::latest_styled_drawing`; a `place` run still re-places whatever drawing the photo has.
  - *Refusals:* `queue_illustrate(_with)` returns `trigger::Queued` (`Queued(id)` / `Busy {running}`); Draw, Redraw,
    Send back, Tap the piece and Use other answer `Error::IllustrationBusy {state: "drawing" | "waiting"}` (code
    `illustration_busy`); the automatic paths ignore `Busy`.
  - *One queue position:* `ResearchService::illustrate_line` (`runs.rs`, from the same app-wide line as research's
    `line()`) gives every open run's `RunPlace`. The card list reads it (`queued` + `queue_before`, `drawing` = running
    only, for the card's source photo), and so does `overview`'s new `SessionResearch.illustrator`
    (`IllustratorOverview {state: drawing | waiting | needs_you | failed | done, before, needs, failed, sku}`; the open
    runs come from the line, the rows from one index-driven statement in `illustrator_overview`; a published session is listed only while it has an open drawing run; a session listed only for
    drawings has research state `none`). A queued run and a started run each emit `IllustrationsChanged` and
    `ResearchChanged`.
  - *The view follows its photo:* Redraw draws the photo now in the view's container; the scan
    queues one `draw` for a new photo in an out-of-date view's container (FP.2) unless it has a styled drawing, an open
    run, a run queued since the mark, or its latest run failed.
  - *View sources and the per-view scan (UCl, master plan uc_1217 §4.3, §6 VW):* every per-view reader asks
    `ResearchService::view_sources(session, guide)` (view → photo; today the photo in the view's container, UCm adds the
    stored choice): `views_of_photo`, `mark_out_of_date`, the scan, `illustrations_list_of`, Draw, Redraw. The scan decides
    per view: a view **without a row** whose photo is ready and has no open run gets a `place` run when the photo has a
    styled drawing in the session (once per (session, view, photo) per service life, `IllustratorLive.placed_views`,
    logged `illustrator.view_placed`), a `failed` row (no drawing, no WebP, the run's `error` as reason; written whatever
    `auto` or publishing, logged `illustrator.view_failed`) when the photo's latest illustrate run failed, a `draw` when the
    photo never had a run (DI5.2); otherwise nothing (the card is `ready`, Draw draws). `place` and `draw` go through the
    quiet timer, `auto` and PD1 as before. List states for such a view: `waiting` (empty container), `preparing` (photo
    without a ready preview, `images::source`), `ready`. A scan whose set of `preparing`/`ready` views changed emits one
    `IllustrationsChanged` (VW.6, `IllustratorLive.shot_states`). Template writes (`commands/templates.rs` `announce`) call
    `IllustratorApi::guide_saved` with the item type resolved before the write (`TemplatesService::item_type_of`,
    `TemplateRef::{Template, Container, Rule, Shot}`).
  - *The owner's shot per view (UCm, master plan uc_1217 §4.4, §6 SC):* table `illustration_shot_choices (session_id,
    view_id, photo_id, chosen_at)`, PK (session, view), made by `ensure_illustrator_tables` (store: `shot_choice_set`,
    `shot_choice_drop`, `shot_choices`). `view_sources` gives a view its stored choice while the photo is still in the
    session and not `deleted` (`chosen_shots`, `trigger::choice_out`), else its container's photo, so every per-view
    reader follows the choice. `illustration_shot_choose` (refused for a view not in the guide or a photo not in the
    session / deleted) stores the choice in the transaction that queues Draw's rule for the photo (`place` with a styled
    drawing in the session, else `draw`), regardless of `auto` and publishing; busy keeps the choice and answers
    `illustration_busy`. `illustration_shot_follow` (refused without a choice) drops it and queues Draw's rule for the
    container's photo, nothing for an empty container. Each scan first drops choices no longer in force (`shot_dropped`,
    `IllustrationsChanged`). The card carries `chosen_photo_id` (the choice in force) and shows `queued`/`drawing` for a
    run of the chosen photo too. Commands `illustration_shot_choose` / `illustration_shot_follow` (ACTION in
    `readGuard.ts`); the window's picker is `features/workspace/ShotPicker.tsx` (reads the kept `reads.sessionView`), its
    open state lives in `useDimensionStage` (`picking`), shared by the strip and the AI review's Drawings section.
  - *Follow-up placing run:* `result` compares the values its questions were asked with (`go`'s snapshot) with the
    values at the end; a line that gained a value and is still unplaced queues one `place` run (`auto` on, session not
    published), logged `illustrator.follow_up`.
  - *Log line per drawing:* `illustrator.drawing` (size, `Mask::stats` of the cleared silhouette, the cut-out box and
    `style_rect`), `crates/illustrate/src/mask.rs` `SilhouetteStats`.
- **Accuracy after the 2026-12-16 usage corrections** (UCc; book `08D` §28.1–§28.4; `master_plan_uc_illustrator.md` §6
  PM, MV, CS):
  - *Parts matched and told how many:* the spots question says `… — <n> expected` (`ports::spots_input_text`,
    `PartsQuestion.count` = `place::part_count`); `spots::accept_parts` keys an answer by its name (trimmed, lower case)
    and `side_word(side)` (the side's first word), as `place::model_parts_of` looks it up. One accepted span where
    `n ≥ 2` parts are expected is split by the entries' cm (`spots::split_span`, in `place::place_lines_measured`).
  - *Measured values (engine `crates/illustrate/src/measured.rs`):* `scale_of` takes px per cm from the view's lines
    placed by rule (`extent`, `gap`, straight, a decimal value in cm); `correct` moves one end of a model `spots`/`example`
    line more than `MEASURED_TOLERANCE` (8 %) off its value (keeping a floor end, else the end farther from the piece's
    centre, a tie keeping `a`); `complete` adds the missing end of a straight `spots` line with one named end found.
    Research runs them in `place::measure_lines` after every placement (`place_lines`, `settled_placements`), never on
    a line with human points; a run logs `illustrator.measured`.
  - *The cut-out comes first:* no mask → no style call, the run and its views fail with `place::NO_PIECE_REASON`
    ("Could not find the piece in the photo"); the whole photo is never sent.
  - *Backstop on position and fill:* the check unit compares the raw drawing's silhouette with the cut-out mask cropped
    to `run::style_box` (the pixel box of `style_rect`) by `backstop::placement_differs` (`POSITION_MAX` 0.10,
    `FILL_RATIO_MAX` 1.5) before the IoU: outcome `backstop`, reason `place::PLACEMENT_REASON`, no check call, no retry.
    The size check (UCo CP.2, 08D §31.2) compares the piece, not the AI canvas: both sides are filled first
    (`Mask::filled`: open spaces enclosed in the piece, such as an X table's triangle under its top, count as the
    piece on the photo as `clear_white` already counts them on the drawing), then each side's fill is measured in its
    own box brought to the photo box's shape (`Mask::box_fill(aspect)`); one more than 1.5 times the other is `fill`.
    The IoU backstop (`iou_by_box`, `IOU_MIN` 0.5) compares the drawing's silhouette with the filled cut-out
    (`mask.filled()`, CP.3). A drawing flagged before keeps its warning until its next check (Redraw, Send back).
  - *A drawing cropped to its silhouette:* each delivered attempt is stored as `clear::crop_to_silhouette(png,
    SILHOUETTE_BORDER_SHARE)` (the silhouette's box plus 4 % of its longer side each side, white past the canvas) and
    that PNG is `drawing_sha` / `other_sha`; check and backstop used the raw answer. Older drawings keep their canvas.
  - *Setup advice:* `SETUP_INSTRUCTION` (`setup.rs`) asks for the extent rule for a chair's width, both named ends of a
    seat depth and parts named as parts; `illustrator/advice.rs` `spec_advice` gives the same advice per stored line,
    printed by the tool's `psm-research guide-advice --data-dir <dir>` (nothing is written).

## Persistence
The SQLite store has one shared connection. Every acquisition records wait and hold time through `StoreGuard`; `store.slow` names the caller and current scope when either takes at least 50 ms. Session and template screen views each use one acquisition. Provider calls to Capture One, the camera, the shop, Pricing and research mark `store.held_across` if a store transaction still holds the connection at their entry; move such calls between read and write transactions.

**The kept views (CR28 KV; `crates/integrations/src/kept.rs`).** `AppHandles.kept` (`KeptViews`) holds, for every
session that exists and is not published (the Unassigned included), its session view, template view, drawings list and
phone view, each with the revision it was read at, plus the phone's open-sessions pages (page 1 built at start, others
as asked). The thread `kept-views` (started by `App::build` when `run_startup` is on: production start-up and the
rebuild after a settings save; tests call `kept::start` and `kept::wait_idle`) builds them one session at a time with
the commands' own builders, writes `kept.ready sessions=<n> ms=<n>` once, then rebuilds what the hub marks stale. A part
is served (`session_get`, `template_session_view`, `illustrations_list`, the phone's `/sessions` and session view) only
when fresh at the session's revision now, and never a template view with something on its way or a phone view with
`holds_until`; otherwise the read is built from the store as before and offered back. Nothing writes from it (KV6):
actions, saves, publish and export read the store. Views only, never image bytes.

**The database's housekeeping (CR32 DB4; `crates/integrations/src/housekeeping.rs`).** The thread `db-housekeeping`
(started by `App::build` right after `kept::start` when `run_startup` is on; joined by `App::shutdown`) runs its first
pass once `KeptViews::is_ready` (after `kept.ready`) or two minutes after its start, then one a day while the app runs
(`HOUSEKEEPING_EVERY_MS`, by the App's clock; it looks at the App's stop flag every `HOUSEKEEPING_POLL`). A pass writes
`db.size`, runs `SqliteStore::clear_finished` (finished and failed jobs and hook-log rows older than two weeks, keep
rules K1–K4, batches of 500 rows examined, one acquisition each, stopping between batches when the App stops), runs
`PRAGMA optimize` and writes `db.cleared`. The store opens with `synchronous=NORMAL` and, after the migrations and
ensure steps, `PRAGMA analysis_limit=1000; PRAGMA optimize=0x10002`. The job claim (`Store::job_due`, two statements
served by `jobs_kind_due` / `jobs_due`) runs inside `timing::scope_slow("job_claim", 5 ms)`.

| Where | What |
|---|---|
| `~/Library/Application Support/com.loorenz.sessionmanager/` (`PSM_DATA_DIR` overrides; `AppPaths`, master plan §6.3) | `session_manager.db` (SQLite, WAL) · `settings.json` (0600) · `previews/<pk[0..2]>/<pk>/{original.jpg, adjusted-<g>.jpg, thumb-<g>.jpg}` · `masters/…/master-<g>.tif` · `outputs/…` · `hooks/*.scpt` + `hooks/jxa/*.js` · `spool/`, `spool/bad/` · `logs/psm.<yyyy-mm-dd>.log` · `backup/session_manager-<stamp>.db` (last 30) · `camera/sony/<ver>/` (support package + sidecar copy) · `camera/fingerprints/` · `camera/staging/` · `research/images/<sha[0..2]>/<sha>.jpg` (research copies of photos, listing images) · `templates/<template id>/<uuid>.jpg` (shooting-template examples) · `quick/<exposure id>.jpg` (CR14: the live frame
kept at an exposure, at most 24 h) · `previews/remote/<item id>/cover-<12 hex of sha256(media id)>.jpg` (H2: a remote item's row picture, 320 px, one per item) · `previews/remote/search/<16 hex of sha256(url without query)>.jpg` (H2: shop search pictures, 160 px, at most 200 MB, oldest first) · `previews/archived/<item id>/<role>-<NN>-<12 hex>.jpg` (P62: 1600 px remote pictures) |
| Under a capture root (the app-owned `capture.root`, default `~/Pictures/Session Manager/Capture`; the Capture One root `<document folder>/Capture`; NE20) | item folders by `folder_key`; `.incoming/` (FTP parts, `sdk-<run>/`); `.duplicates/`; Capture One's own `CaptureOne/` and `Output/_session_manager/` |
| SQLite schema | `crates/infra/src/sqlite/migrations/001_init.sql … 020_remote_items.sql`, applied by `rusqlite_migration` at `App::open`, then the idempotent `ensure` steps
(`sqlite/ensure.rs`: `ensure_research_columns`; LV2 `ensure_live_columns` — `camera_exposures` and
`photo_places` gain `shot_bound`, `shot_container_id`; table `phone_pairings`; CR14 `ensure_quick_pictures` — table
`quick_pictures (exposure_id PK, file, width, height, seq, age_ms, created_at)`, its files in `<data>/quick/`; CR16
`ensure_held_framings` — table `held_framings (exposure_id PK, values_json, revision, photo_id, photo_revision,
updated_at)`, QF1) (`SqliteStore::migrations()`); numbering is sequential, files are append-only (a new change = `014_*.sql` + a new `M::up(include_str!)` line in `sqlite/store.rs`). Tables: master plan §6.5 (+ 008 `raw_state.settings_fingerprint`, 009 `publish_items.frozen_item_type`/`item_links.item_type_base`, 010 `item_retention`/`archived_images`, 011 `item_stock`/`publish_item_stock`, 012 `photo_denials`, 013 `attribute_saved_values`/`item_remote_titles`, 014 `shooting_templates`/`template_containers`, 015 `photo_places`, 016 container labels, 017 `session_changes` (A10: one row per counted change with its `kind` arrival/editor/app/auto and the `seq` it produced; read by `published_changes` for "Changed after publishing", pruned when a publish completes), 018 `saved_pages`, 019 `conversation_sync`/`conversations`/`conversation_messages`/`conversation_outbox` (C1; no session, item or photo column, so Delete session never touches them), 020 `item_retention.restored_at`/`remote_checked_at` and `archived_images.bytes` (H1: the record of remote pictures; `ALTER TABLE … ADD COLUMN`, so the `p27` rewind test drops them); MG3's ensure step `ensure_work_tables` (`sqlite/ensure.rs`): `item_retention.shop_pictures_at` (the write-once shop-pictures fact, set only by the first-open read that found pictures, `set_remote_record(…, first_read: true)`; backfilled once from `remote_checked_at` when the column is added) and `work_items(item_id, task_first_at, task_last_at, work_ref, work_ref_at)` (accepted task work, MC-MG13; deleted with the session by `session_delete`); MG7 adds `publish_items.frozen_worker`
(the photographer frozen at confirmation) and `work_completions(id, session_id, item_id, session_ref, worker_id,
item_ref, work_ref, untracked, state pending/held/final, attempts, next_at, held_reason, result, final_at,
created_at)` (the completion outbox, MC-MG12; `session_delete` detaches pending and held rows — `session_id` and
`item_id` set to NULL — and deletes final ones); 014, 015, 017 and 019 use `CREATE TABLE IF NOT EXISTS`, names in `master_plan_templates.md` §4) |
| `settings.json` (`psm_infra::settings_file::Settings`; keys master plan §6.8) | `camera {receiver_port, passive_port_start, passive_port_end, auto_take_back}`, `document_id`, `preview_recipe`, `master_recipe`, `output_format {long_edge, quality}`, `style_name`, `default_shape`, `export_folder`, `preview_delay_s`, `theme`, `sku_prefix`, `integration {kind, shop_domain, api_version, client_id, client_secret, condition_photos_key}`, `storage {min_free_gb, retention_days_after_publish}`, `export {prepare_masters}`, `commerce {inventory_default}`, `research` (an opaque slot; shape in §Research), `conversations {server, sound, banner}` (C1; read live through `ConversationSettingsSlot`, the default server stored as none, never rebuilds the App), `phone {enabled, port}` (LV2; never rebuilds the App). A file that does not parse never stops the app (health `settings_invalid`) |
| Keychain (`infra/keychain.rs`; names in `domain/camera.rs::secrets`) | service `com.loorenz.sessionmanager.camera`, accounts `access-auth-user`, `access-auth-password`, `ftp-password`, the three `research-*-key` accounts (§Research), and `conversations-api-key` (C1: the Pricing key, registered for log redaction on `set` and on the first read). What research redacts and the export looks for (`integrations::research_secret_values`): the three `research-*-key` accounts plus the client secret, nothing of the camera's (A9: the short FTP code turned up by chance in records and image headers). Shopify client id/secret: `settings.json` only; access token: memory only |
| `settings` table | app state, not user config (`mechanisms_version`, `active_session_id`, spool dedupe keys) |

## Events: Rust → UI
**The kept views observe the hub (CR28 KV3).** `SessionChanged`, `PhotoAdded`, `PhotoChanged` of a session make all
its kept parts stale (and the open-sessions pages); `IllustrationsChanged` its drawings; `ActiveSessionChanged` gives the
new active session's fresh parts its new revision (their content is what it shows after CS7) and makes the previous
active session's template and phone views stale. Template edits emit no session message, so the 28 write commands of
`commands/templates.rs` call `h.kept.templates_changed()`; a deleted session (A17, no message) is forgotten by
`session_delete::delete` (`kept.session_deleted`). The observer only marks: it never touches the store.

**The session revision (CR21 IA4).** One counter in core (`psm_core::services::revisions::Revisions`, seeded
`max(1, now_ms) × 1000` at the App's build, carried by the `EventHub` across rebuilds with the request memory). The hub
bumps it **before** its observers hear `SessionChanged`, `PhotoAdded`, `PhotoChanged` (their session) or
`ActiveSessionChanged` (the new active session; a cleared one advances the counter), then calls its target's
`EventSink::revision(session_id, rev)`: `TauriEvents` emits **`session_rev {session_id, rev}`**. `of(session)` = that
session's last change. Events are synchronous, so a command's answer that reads `of(session)` after the action counts
what it announced; `session_get` and `template_session_view` read it **before** they build (SY1's reading rule). The
phone's `rev` is the same counter (`Feed::rev` = `of(active)`).

**Told once, read once (CR21·U3, IA8).** `apps/desktop/src/lib/instant/changes.ts` is the window's one `session_rev`
listener (`services/events.ts::onSessionRev`): it keeps each session's highest `rev` and tells the views that follow one
session (`onSessionRevision`: the workspace's session view and template view in `useWorkspaceState`, the remote item
`useRemoteItem`, the header's session row) or any session (`onAnyRevision`, through `onSessionsChanged`, which also
passes `publish_progress` and `research_changed` without a revision: the Sessions page, `SessionsPanel`, the review
queue, `usePublish`, `useResearchOverview`, the visit bar). Each reads through `RevisionedRead` (the phone's SY3 rules):
a signal it already holds starts nothing; one read in flight at most and one more after it, whenever a signal newer than
what is shown arrived (even when the read in flight brought nothing newer: CR21 fix 1). This never loops because every
read answers at a `rev` ≥ every signal sent before it; a test's fake Mac must do the same. A view without its own revision (the lists, a session's row) uses `revisionedLoad`: its revision
is the highest it was offered when its read started. No view re-reads on `session_changed`, `photo_added`,
`photo_changed` or `history_changed` any more (they stay emitted: arrival toasts, the new capture becoming active, the
history labels, publish state). "Arranged — next" (`Header.tsx::arrangeAtTap`) opens `#/` and the New session dialog at
the tap and sends `session_arrange_next` on the session's lane (`laneOf`, after what was made before it), toasting
its end.

**The view cache (CR22·U3, IA8; book 11 decision 3 "opening and switching sessions").** `changes.ts` also remembers,
for this run only, the last stored session view and template view (each with its `rev`) of up to eight sessions
(`rememberView` / `rememberedView`; the least recently stored is forgotten), and the rows the Sessions page and the
side panel last showed (`rememberRows` / `rememberedRow`). `useWorkspaceState` shows a remembered session's parts at
once; each part's reader takes the remembered view as its first "read" (so it holds that `rev`), then
`message(revisionOf(session))` reads the Mac only when a higher revision was signalled while the session was closed.
The header shows a never-opened session's name and SKU from its remembered row while `session_row` is on its way.
`forgetViews()` clears views, rows and the signalled revisions; `src/test/setup.ts` calls it after every test (each
test is a fresh app run with its own fake Mac). Starting a session (`NewSessionDialog`) awaits only local steps: the
rule keys are asked alongside `createSession`; a linked item's `refresh_item` runs alongside and is awaited only when
the properties step shows (SH1, card 1 of CR22), otherwise its values land in the background (SH2); a shop hit is
adopted first (its local id is needed).

`psm_core::events::AppEvent` → `EventHub` (integrations `lib.rs`) → `TauriEvents::emit` (desktop
`lib.rs`) → Tauri event names: `session_changed`, `photo_added`, `photo_changed`, `publish_progress`,
`export_progress`, `health_changed`, `camera_status_changed` (payload `CameraStatusResponse`),
`camera_fingerprint_pending`, `history_changed`, `active_session_changed` (LV2, payload the session id or null), `research_changed`, `picture_ready {kind: 'cover' | 'search', session_id?, external_id?, path}` (H2; listener `onPictureReady`), `conversations_changed {toasts: [{conversation_id, text}], more}` (C1; built by `conversation_rules::notice_lines`, listener `onConversationsChanged`; C2: the same arm plays the chime and shows the Mac banners through `alerts.rs`); `labels_changed {product_ids, access}` (L1; listener `onLabelsChanged`); `phone_opened_session {session_id}` (CR23 MF1: a phone opened (`number`) or left (`null`) the active session; listener `onPhoneOpenedSession`, used by `usePhoneFollow`); `illustrations_changed {session_id}` (ID2; UCa QS.3: also when a drawing run is queued and when it starts; listener `onIllustrationsChanged`, defined in `services/illustrations.ts`, re-exported by `events.ts`); `guide_example_changed {view_id, container_id}` (VA3a; emitted by `view_example_make` after the drawing is finished or failed and by `view_example_use`; listener `onGuideExampleChanged` in `services/viewSetup.ts`; the bridge invalidates `qk.viewExample`, `qk.viewOutline` of that view and shot, every `qk.viewExampleSources` of the shot and `qk.viewLines` of the view); `guide_drafts_changed {view_id}` (VA3a; every draft command, confirm and `view_line_move`; listener `onGuideDraftsChanged`; the bridge invalidates `qk.viewDrafts(view, *)` and `qk.viewLines(view, *)`); plus `edit_menu` emitted by the menu handler. The UI
subscribes in `apps/desktop/src/services/events.ts` (and `history.ts`). Events are **not** in the
specta builder: adding one means a new `AppEvent` variant, a new match arm in `TauriEvents`, and a
listener in `events.ts`.

## Generated TypeScript bindings
`apps/desktop/src/services/bindings.ts` is generated by `tauri-specta` from `specta_builder()` (every
command in `collect_commands![…]`, `#[tauri::command] #[specta::specta]`). Regenerate with
`cargo test -p psm-desktop export_bindings`; the committed file must equal the regenerated one; never
hand-edit. Components never import `bindings.ts` directly: `services/*.ts` wrap `commands.*` and
`unwrap` the `Result` into `ServiceError {code, message, data}` (`services/sessions.ts`).

## Frontend structure (`apps/desktop/src`)
- `App.tsx`: hash routes `#/` (sessions), `#/session/:id` (workspace), `#/health`, `#/settings`;
  opening a session activates it (`session_activate` switches Capture One's capture folder); back on
  the list deactivates (captures → Unassigned). `lib/routes.ts`: `goTo` + leave guard (Settings
  unsaved-changes prompt). `lib/keyboard.ts`, `lib/pending.ts` (`useAction` lock; CR30: `usePageData` is gone, a page's data is a key of the client), `lib/format.ts`, `lib/instant/` (the instant standard shared by the Mac and the phone, §Review and history).
- **`lib/query/` — the window's one TanStack Query client (CR29, `master_plan_corrections.md` §5 QC, KS; book 11
  rule 7).** `client.ts`: `windowClient()` is the one client per webview (the main window; each search window has its
  own), made and mounted at the first call, put in a `QueryClientProvider` by `main.tsx`; `resetWindowClient()` (tests,
  through `forgetViews()`) replaces it. Its settings (QC1): `staleTime`/`gcTime` `Infinity` (kept for the life of the
  app; a typed search's keys `SEARCH_GC_MS` = 10 min unobserved), `retry: false`, no refetch on focus or reconnect,
  `networkMode: 'always'` (the window's reads are local commands). `useWindowQuery(options)` = `useQuery(options,
  windowClient())` (no provider needed in tests) and starts the bridge. `keys.ts`: `qk`, one builder per read (§4.26).
  `revisions.ts` (QC4): `keepNewer(key, answer)` (an older `rev` never replaces a newer one) and `revisioned(key,
  load)` (the query function of a revisioned key). `bridge.ts` (QC3): `ensureWindowBridge()` subscribes to the change
  messages once per window and updates the keys they affect, mounted or not (guide 04 "change messages ↔ query keys").
  `shown.ts` (QC5): `publishShown(subject, value)` / `useShown(subject)` on `qk.shown(subject)`: a lane's owner writes
  `fold(stored, pending)` there (the workspace for `session:<id>`); the stored keys hold only stored answers. CR22's
  views (`qk.sessionView`, `qk.templateView`, with their `rev`), the rows a list showed (`qk.sessionRow`, which the
  header shows first) and IC4's drawings (`qk.drawings`) are keys of the client, kept with **no bound** (the bound of
  eight is gone). The workspace still decides when to read (`RevisionedRead`, `revisionOf`: a kept part is read again
  only when a higher revision was signalled or its key was marked stale); its reads are `fetchQuery`s of the key.
  **CR30: every read of the window goes through `lib/query`.** `reads.ts` holds each read as the query options of its
  key (`reads.settings()`, `reads.sessionsList(filter, q)`, `reads.conversations(scope, tab)`, `reads.template(type)`, …,
  the key families of `master_plan_corrections.md` §4.26: sessions and rows, the active session, camera and phone
  status, history, the remote item, the page view, conversations, labels, research spending, publish, settings,
  templates, health, the search window's reads); a screen reads with `useWindowQuery(reads.x(…))` (shown at once when
  kept), `keptOrRead(reads.x(…))` (the kept answer or a read) or `freshRead(reads.x(…))` (a read that must be fresh,
  QC7), and never imports a data-reading service (`readGuard.ts`, `cr30_read_guard.test.ts`, QC8: every service export
  classified READ / ON_DEMAND / ACTION / HELPER / EVENT; an exception needs an `ALLOW` entry with its reason). A write's
  answer updates what it changed (QC7): `writeAnswer(key, answer)` when it has the key's shape (`saveSettings` →
  `qk.settings()`), else `writeChanged(key)` (`invalidateQueries`, `refetchType: 'active'`); a template write also calls
  `templateWritten()` (every kept `templateView(*)` stale, so the next open of a session reads it). The template
  editor publishes its shown template to `qk.shown('template:<id>')` (QC5). The search window, which loads the same
  bundle in its own webview, reads through its own `windowClient()`.
  **UCj (trusted fields, 08A §7B):** the form's review selectors (`FormDialog.tsx` `toReview`, the AI review list,
  its badge, landing and "All checked", `acceptAllKeys`, the Research panel's Accept-all count) read the server's
  `AttributeValueDto.waits_for_review` through one helper, `useReviewDecisions.ts` `waitsForReview` (with
  `acceptedByAll` for Accept all and `trustedSuggestion` for the AI review tab's trusted line); an optimistic accept
  sets `waits_for_review: false`. Settings › Research and › Writer show `TrustList` (`features/settings/TrustList.tsx`)
  with one read `reads.trustRecords(keys)` (`qk.trustRecords`); a saved switch calls `trustChanged()` (`reads.ts`),
  which marks `['form']`, `['research','status']` and `['research','overview']` changed (read again where shown).
- **`phone/query.ts` — the phone's own TanStack Query client (CR31, `master_plan_corrections.md` §5 QC9).** The
  phone's page runs in Safari and cannot share the Mac window's memory; it has its own client with QC1's settings
  (`networkMode: 'always'` matters here: the phone reaches the Mac over a Wi-Fi often without internet, and TanStack's
  default would pause reads while the phone reports offline). `phoneClient()` (made per page load; `main.tsx` puts it
  in a `QueryClientProvider`), `resetPhoneClient()` (tests, `__tests__/helpers.ts` after each test), `usePhoneQuery`.
  Keys `pk`: `pk.session()` (the session view, kept under QC4: `readPhoneSession` is `SessionSync`'s read, a
  `fetchQuery` whose answer goes through `keepNewerSession`; `SessionSync.opened()` first calls `forgetPhoneSession()`,
  so a relaunched Mac's lower revisions are kept), `pk.shown()` (the reducer's fold of the view and the pending actions,
  written by `PhoneApp` at each change and read back as the one `view` the screens get, QC5), `pk.sessionsPage(n)` (the
  Sessions screen's page, shown at once and read again at each opening), `pk.search(kind, q)` (`sessions` / `items`,
  kept `SEARCH_GC_MS` unobserved, read again when typed again), `pk.fields(s)`. `phoneReads` holds the query options.
  `hello`, `searchShop` and `newItem` are never kept (a kept `newItem` would give two new items one SKU). The read guard
  (`lib/query/readGuard.ts` `PHONE_CLASSES`, `phoneReadsAround`, `classifyPhone`) refuses an import of a phone READ
  of `phone/api.ts` in any `phone/` file but `phone/query.ts`. The Mac keeps both clients' answers in step through its
  kept views (KV) and the change messages; nothing changed on the wire.
- `features/`: `shell` (Header, CameraDot/CameraCard, NotificationsBell, ArrivalToasts, ThemeToggle),
  `sessions` (list, filters, batch bar, NewSessionDialog), `workspace` (Stage, PhotoGrid, PhotoPanel,
  SessionsPanel, review buttons/keys/swipe, ArchivedView, `useWorkspaceState.ts`, `order.ts`,
  `outputs.ts`; shooting templates: ContainerGrid, TemplateInfoDialog, TemplateWarning, `templateDrop.ts`), `compose` (editor; see above), `form` (FormDialog, StepTabs, MetafieldInput, kinds,
  ItemTypePicker, StockFields, AI pills, AiReviewTab, ResearchPanel; CR17 IR: `useReviewDecisions.ts` holds the AI
  review's pending decisions: `FormBody` shows `predictForm(stored form, pending)` everywhere (list, counts, fields,
  "checked" state); review buttons are plain buttons, never busy. CR22·U5: the calls go on the item's lane
  `form:<item>` (one module-level `Lane` per item that outlives the dialog, IR4; the mounted dialog is its owner), one
  at a time with request ids, together with the dialog's other writes (`act`: Save as default, saved values, a
  conflict's Edit; the form is read after each, as before). A decision's answer row is laid over the stored form as
  the field (Clear and Accept all answer no row: the field as the decision leaves it) until the next read of the
  form; no `getForm` follows a decision. A refusal drops that decision only, toasts `<failure>: <message>` (IR3) and
  reads the form once. The page-local action queue is gone), `publish` (PublishPopover, PublishProgress,
  FailurePopover, NotificationsDrawer, `usePublish.ts`), `settings` (SettingsPage, CameraSection,
  FingerprintBox, StorageSection, StockSection, ResearchSection, ShopFieldPicker, `cameraSteps.ts`; the shell and drawer: see "Settings kit and shell" below (`categories.tsx`, `LegacyPages.tsx`; `SettingsNav.tsx` keeps the helpers); TemplatesSection, TemplateExample; the Dimensions screens: see §Dimension illustrator), `health`, `history`, `pending`.
- **Settings kit and shell (VA1; book `08E` VA-D1–VA-D4, MC-VA5, MC-VA6; `docs/implementation/master_plan_settings.md`
  §4.1, §5 KT, SH, LY, AS, UD).** `components/settings-kit/` is the one set of parts every Settings page is composed
  from, re-exported by its `index.ts` (which imports `kit.css` once; every class starts with `sk-`, values from
  `tokens.css`): `SettingsShell`, `SettingsNav`, `PageHeader` (+ `PageHeader.Divider`; not the app's header
  `features/shell/PageHeader`, imported as `AppHeader` where both are needed), `UndoButton`, `SaveStatus`, `QuietButton`,
  `PrimaryButton`, `DangerTextButton`, `QuietSelect`, `FieldSelect`, `Segmented`, `Switch`, `Menu`, `Disclosure`,
  `FormGrid`, `ItemList`, `CanvasStage`, `Dialog`, `Assistant`, and (MG2; book `09D` card 7) the two generic parts
  `StatusPill` (`tone: neutral | ok | warn | error | busy`, the pill is the `role="status"` element, `busy` shows the
  small `.sk-spinner`, optional `action` button and `detail` line) and `SecretField` (a secret kept outside the
  window: `stored` draws eight dots with `Replace key` / `Remove key`, else a `type="password"` input; it never
  receives or keeps a stored value), and (MGCa; book `09D` §6.4, E37; `master_plan_manager.md` §12 KT-A) `Avatar`
  (`{ name, dot? }`: a round `aria-hidden` mark with the name's first character upper-cased, a person mark while
  there is no name, and one `.sk-avatar-dot` when `dot`) and the `Menu`'s optional additions: `header` (a block above
  the items that is not an item), an item's `checked` (a checkbox item; the check is drawn by `kit.css`, so the item's
  text stays its label), `heading` (a label before the item, after a separator unless it is first),
  `separatorBefore`, and `bare` (the trigger is only its content, and its `aria-label` is its tooltip). Callers that
  pass none of them render as before. They wrap `components/ui/*` or Radix (`radix-ui`).
  `features/settings/SettingsPage.tsx` renders the app header, then `SettingsShell` with the kit's `SettingsNav`:
  **Level 1** = `levelOne(showResearch)` from `features/settings/categories.tsx` (`CATEGORIES`, the 14 in order;
  Research, Writer, AI spending and Illustrator only when research is set up); **Level 2** = `levelTwo(category, ctx)`,
  a small config (`{title, onBack, scope?, items: link | group | rich | add}`) the drawer slides to; Dimensions has
  the first (VA2, below), every other category has `null`. A category without a Level 2 shows its old page in the slot:
  `features/settings/LegacyPages.tsx` holds the old sections unchanged, all mounted, the active one shown by
  `data-active` (`.settings-panes [data-active="false"]`, `globals.css`), with the shared form over `settings.json`,
  its Save footer (Capture One, Camera, Export and previews, Shopify) and the unsaved-changes leave guard.
  `features/settings/SettingsNav.tsx` keeps only `openSettingsSection`, `SETTINGS_SECTION_EVENT`,
  `takeRequestedSection` and the type `SettingsSection` (its old component is gone).
  **Settings → Manager and "Who's shooting?" (MG2; book `09D` §4, cards 1 and 7; `master_plan_manager.md` §4.6, §4.9).**
  `features/manager/` holds the window's Manager screens. `ManagerPage.tsx` is the `manager` category's page (after
  Pricing; `SettingsPage` hides `LegacyPages` while it shows, as for Dimensions; no Level 2): kit parts only
  (`PageHeader` with the connection `StatusPill` and `Test connection`, `FormGrid`, `SecretField`, `ItemList`,
  `QuietSelect`, `FieldSelect`, `Switch`, `SaveStatus`; `manager.css` is layout only), **always saved**: each change is
  one `workSettingsSave` of that field (addresses and idle minutes on Enter or on leaving the field), its answer
  written to the kept settings (`writeAnswer(qk.workSettings(), …)`). It reads `reads.workSettings()` (key
  `['work','settings']`); `work_changed` (`services/events.ts` `onWorkChanged`) makes the bridge mark every
  `['work']` key changed. The key goes in through `workKeySet` and never comes back (the page learns only
  `key_stored`). Manager's lists are ON_DEMAND and asked only at a person's step: the pause reasons when the page
  opens (and again when the photographer they belong to changes, or after a Test connection that connected), the
  workers when `Add photographer` is pressed; a list that cannot be read shows the Mac's text and is not asked again
  by itself (never a timer: a list never wakes Manager). The Time tracking switch is disabled until a key, a
  photographer **chosen as shooting** and a pause reason exist (`WorkService::save` refuses otherwise); a sole listed photographer is chosen automatically by `shooting` on reads and saves; its note, which
  is also its `title`, names what is missing (`switchNote` in `texts.ts`, §12 SN: `Needs a key, a photographer and a
  pause reason` down to one part, and `Choose who's shooting in the header` when photographers are listed and nobody
  is chosen). `texts.ts` holds §4.9's page texts and the pill's state → text map.
  **The header avatar (MGCa; book `09D` §6.4, E37; `master_plan_manager.md` §12 AV, DOT, D16–D24; it replaced MG2's
  `PhotographerPicker` and MG5's `TimeIndicator`).** `features/manager/ManagerAvatar.tsx` is the header's **only**
  Manager element, mounted once per variant of `features/shell/Header.tsx` as the **last** child of the header's
  action area (the Sessions page after `New session`; a session after the ⋯ menu slot; Unassigned after `Assign
  product`). It renders nothing without a stored key (`key_stored`); otherwise the kit's `Menu` (`bare`) whose trigger
  is the kit's `Avatar` with the initial of the photographer shooting (the person mark when nobody is), named
  `Who's shooting: <username>` / `Who's shooting?`. **The dot** shows only when `needsAttention(state, held)`
  (`texts.ts`) is true: tracking off by a refusal, `wake_refused`, `offline`, `wake_failed`, `wake_too_long`,
  `unavailable`, or at least one held completion; then the name ends in ` · Time tracking needs attention`. Never for
  off by choice, `waking`, `idle`, `superseded`, `tracking` (any note), `resumed`, `stopped_in_manager`, `not_ready`.
  **The panel**, top to bottom: the state block (the kit's `StatusPill`, `role="status"`, `aria-live="polite"`, with
  `stateView`'s words, tone and detail, and `<n> completion(s) waiting` when completions are held; no block when idle
  and none wait); the state's action as the first item (`Continue` / `Track here` → `workContinue`, `Try again` →
  `workWakeRetry`); `Who's shooting?` over Settings' photographers, the current one checked, then `Nobody` when two or
  more are listed (`workPhotographerSet`, its answer written to `qk.workSettings()`); `Manager settings` →
  `openSettingsSection('manager')`. It reads `reads.workSettings()` and, through `features/manager/useTrackerView.ts`,
  `reads.workState()` (`work_state`, key `['work','state']`); `work_changed` reads both again. The words, the tone and
  the action of every state come from one pure mapping, `stateView` in `texts.ts` (`INDICATOR`); the panel offers its
  `continue` and `retry` actions as items, and `Manager settings` stands for its `settings` and `link` actions.
  **The window computes and shows no time**: no `Date`, no interval, no duration in `features/manager/`; the only
  timer is `useTrackerView`'s, which keeps `Tracking resumed` for 4 s (D5; one effect starts and clears it).
  **Manager in the New session search, the correction and held completions (MG8; book `09D` §5, §7, §8, cards 5 and
  7; `master_plan_manager.md` §4.6, §4.9, D10, D11).** `features/manager/ManagerGroup.tsx` holds `useManagerSearch` and
  `ManagerGroup`, both used by `features/sessions/NewSessionDialog.tsx`: Manager is asked (`searchItemsSupplier`) at the
  shop search's debounce once the trimmed text has 3…128 characters; only the answer for the box's current text is
  shown or folded; **the fold is asked of the Mac** (`foldItemsSupplier`, with the dialog's Mac rows under `mac:<item
  id>` and shop rows under `shop:<external id>`) whenever the Mac, shop or Manager answer changes, and the window never
  compares identifiers itself. A folded row reads `… · in Manager`; the group (heading `In Manager`) lists the hits left, each
  on **the same card as every other result** (MGCa, E36: `features/sessions/ResultCard.tsx`, which the dialog's Mac
  and shop rows render through too; title = the hit's SKU, else its article number; line = `resultLine`: SKU, proposed
  type, `in Manager`, and `barcode <b>` when the typed text is its barcode; picture = `Thumb` with Manager's preview,
  else the first letter of the type or the title; no category, upholstery or swatch is read), `More in Manager: type more`, `Nothing in Manager`, `Starting Manager…` (it listens
  to `work_search_ready` only while it waits and asks again for the box's text), or a `Manager unavailable` note in
  place of the group; `off` (and a failed ask) shows nothing. **Images only as data:** the preview (the only image
  asked for, and only when the hit has one) comes from `itemsSupplierImage` and is put in an `<img>` only when the
  answer starts with `data:`; anything else leaves the tile's letter. Picking an unfolded hit opens the dialog's new-item step prefilled (its own SKU, else the house SKU of
  its type; the type proposed; the article number shown as the barcode). **The SKU box follows the type (MGC5, master
  plan manager §13 FT):** while the photographer has not changed the box (a `skuTyped` flag, reset on open, on a hit and
  on the Create row) and the start has no SKU of its own, one effect asks `nextSku(type)` once the type has been
  unchanged for `SKU_CHECK_DEBOUNCE_MS` (250 ms; `''` at open) and applies only that run's answer (`null` → empty); a
  failed ask keeps the box and Create session calls `itemPickSupplier` (`folded: null`,
  `title: ''`: the Mac names the item by its SKU); picking a folded row calls `itemPickSupplier` with `folded: {kind:
  'item', item_id}` or `{kind: 'shop', external_id}` (the Mac adopts; the window does not call `adoptItem`) and then
  opens the session as for that row. Closing the dialog calls `searchItemsSupplierStop` when Manager was asked.
  `features/manager/CorrectionDialog.tsx` (the kit's `Dialog`, buttons and `StatusPill`) opens from
  `SessionActionsMenu` (`features/sessions/DeleteSession.tsx`), which shows `Time on this item was wrong…` only when
  `reads.workItem(sessionId)` (`work_item`, key `['work','item',sessionId]`, asked fresh each time the menu opens)
  answers `correctable`; nothing is sent before `Mark time as wrong` (`workCorrect`, once); while the answer is `waking`
  or `idle` it reads `workCorrectionGet` at each `work_changed`; closing after sending calls `workCorrectionStop`.
  `features/manager/HeldList.tsx` (the kit's `ItemList`) lists `work_settings_get().held` on `ManagerPage` as
  `Completions waiting` (`heldLine` in `texts.ts`); Health names the item `work_completions_held` `Manager completions`
  (`names` in `features/health/HealthPage.tsx`).
  **The phone's group (MG8·U3; master plan §11).** `phone/components/ManagerGroup.tsx` (`useManagerSearch`,
  `ManagerGroup`) in `SessionsScreen.tsx`'s start list: `searchManager` (`GET /items/search/manager`, ON_DEMAND in
  `PHONE_CLASSES`) at `SHOP_SEARCH_MS` for 3…128 characters, the older text's request aborted; while the answer is
  `waking` the same route is asked again every 3 s for as long as the box holds that text. The fold comes with each hit
  (`folded`, decided by the Mac): the phone only looks it up to mark the Mac or shop row `· in Manager` and to start it
  as `{kind: 'supplier', folded}`; an unfolded hit opens `NewItemSheet` prefilled (`barcode`, `proposedType`; the SKU is
  the hit's, else `newItem`'s) and starts `{kind: 'supplier', folded: null, title: ''}`. A hit is the start list's own
  row (MGCa, E36: `phone/components/ItemRow.tsx`, which the Mac-item and shop rows use too): its SKU (else its article
  number) as SKU and title, `in Manager` (`TEXT.managerWhere`), and Manager's preview as a `ph-session-cover` before the
  text; no category, upholstery or swatch. The preview comes through `managerImage` (`which=preview` only), shown only
  when `data:`. Texts in `phone/state.ts` `TEXT`; look from `phone.css` only.
  **The Dimensions category (VA2; book `08E` VA-D3, VA-D5, VA-D6; master plan settings §5 SH.3, SH.6, UD).**
  `SettingsPage` holds where Dimensions is (SH.1: `{itemType, subPage: 'measurements' | 'views', viewId, setId}`) and
  hides `LegacyPages` while Dimensions is shown (`LegacyPages` has no dimensions section any more).
  `features/settings/dimensions/useDimensionsNav.ts` builds the Level 2: the `Item type` scope (the types with a
  shooting template, from the kept template list; the first one when none is chosen), `Measurements` with the
  guide's count, the `Views` group (one row per view, "Shot n · name") and `+ New view`; it reads the guide and the
  shots again at each choice of a type (`staleTime: 0`) and follows the page's writes through the kept guide
  (`writeAnswer(qk.dimensionGuide(type), …)`); with a set chosen it lists the set's views (the set's effective guide;
  the Measurements count stays the Original's). A Views row shows the Views page of that view in the slot; `+ New view`
  asks the page to open its New view dialog (`newView` + `onNewViewOpened`) and keeps the view shown.
  `dimensions/MeasurementsPage.tsx` is the first redesigned page: only kit parts (`PageHeader`, `ItemList` with its
  ↑/↓ `order`, `Menu` "+ Add from the shop", `FormGrid`, `Switch`, `FieldSelect`, `Dialog`), a 560 px column
  (`.sk-page-column`), **always saved**: each change is one existing guide command run in turn (a queue, built from
  the guide the Mac last answered) and tracked by `useSaveStatus`; texts save on Enter, on leaving the field and
  600 ms after the last keystroke (UD.6). **Undo** (`useUndoStack`, ⌘Z, not while a dialog is open): each change
  pushes its inverse from `dimensions/guideUndo.ts` (`inverseOf` for the Original, `inverseOfSet` for a set): the
  inverse is the existing commands computed from the guide before the change, measurements addressed by their field
  key and resolved to ids when the undo runs (an undone removal re-adds under a new id). The stack is cleared by a
  removal confirmed in the dialog (its lines cannot come back), by another item type and by another set (UD.5). With
  sets, the page's "Set" select (`reads.rules` of the type's template) shows a set's guide (`reads.dimensionSet`):
  rows marked "Added in this set" / "Changed in this set", the left-out ones faded with Restore; in a set only the
  set's commands run (add, the field of a measurement it added, leave out, restore) and name, hint, Required and
  the order are the Original's.
  Views reads a view’s guide through `DimensionGuideService::view_guide` and the shot’s photo through the effective template of its home set (CR38).
  **The Views page (VA3b; book `08E` VA-D7–VA-D12, VA-D14, VA-D16–VA-D19; master plan settings §4.9, §5 EX, OE, RC,
  SN, SV, DR, LX, LY, UD.4–UD.5).** `dimensions/ViewsPage.tsx` shows one view of the item type the drawer chose and is
  the only module that writes: its header (the name as the title, renamed in place; `ShotSelect.tsx`, the shot chosen
  by its photo; the "Set" select when the template has sets; "⋯": move, remove, forget the kept drawing; Undo and
  the save status), `ViewCanvas.tsx` in a kit `CanvasStage` and the "Lines" `ItemList` beside it
  (`clamp(290px, 26vw, 340px)`). `ViewCanvas` shows the example's states (no shot · the shot's photo with "Make the
  example drawing (about 3¢)" and "Use a drawing from a recent piece" · making · failed with Try again · ready) and,
  when ready, the drawing with an SVG layer of the lines: each line lies between its two ends (normalised 0–1 of the
  drawing; the outside offset is only seen with "As published"), the selected one has a handle per end. A drag on
  the drawing makes a line, a drag on a handle moves an end; ends snap to the piece's outline with `snap.ts`
  `snapEnd` (radius 9 display px, ⌥ = free; the outline is `reads.viewOutline`); a drag under 16 px is a click.
  `lineModel.ts` (`pageLines`) merges the guide's lines, where the Mac places them on the example
  (`reads.viewLines`) and the view's line drafts (`reads.viewDrafts`) into the list's rows; `words.ts` holds the
  page's texts (§4.9) and `useStageSize.ts` the stage's size. A line drawn with no measurement armed is a **draft**
  ("Pick measurement"); picking its measurement in the card confirms it at once (`viewDraftUpdate` then
  `viewDraftConfirm`); with a measurement armed from "+ Add line" the drawn line is added and confirmed in one go.
  The selected line's card is `LineCard.tsx`, registered with the window's Assistant
  (`useAssistantRegistration('views', …)`): Measures (a measurement, "Sum of…", "Add from shop: <field>"), Between,
  Drawn (Across / Outside), Kind, then "Fine placement" (Side, Distance, Number, and "Drawn at" for a gap drawn
  Across) and "Delete line" (in a set "Leave out of this set"). `NewViewDialog.tsx` creates a view (name, detail of,
  the shot by its photo, and a free drawing to use when the shot has one). **Always saved and undoable:** every
  change goes through the page's `change(label, step)` (one at a time, built from the guide the Mac last answered);
  the step answers a `ViewsChange`, whose inverse `guideUndo.ts` `inverseOfViews` builds from the page's
  `GuideCommands` (the Original's commands, or the open set's: an undo in a set never calls an Original command),
  or `'clear'` for what cannot be put back (a made example drawing, a removed view, the kept drawing). The stack
  is also cleared by another item type, set or view; a change still waiting its turn when the page moved on is not
  made and not followed by the save status at all (it answers the kit's `NOT_MADE`; UD.1 v5: no "Not saved", no Retry). Two Outside lines swap rows through a free row (`swapRows`: the Mac refuses a taken
  side and row). **In a set** a banner counts the view's differences, rows carry "Added / Changed in this set", the
  Original lines the set leaves out are listed faded with "↺". **As published** (a kit `Switch` in the canvas tools)
  shows `viewExampleRender(view, set, null)` instead of the drawing and its lines, asked again when the view's lines
  change while it is on. The example drawing is only ever made by `makeExample` (New view's Create without a free
  source, a shot change to a shot with no drawing, Redraw, Make, Try again).
  **Drawn at (DS2; book `08D` §32B points 1, 2, 7).** Under the header `dimensions/DrawnAtRow.tsx` shows the view's
  **Drawn at: [horizontal] × [vertical]** from `reads.dimensionDrawnAt(type, set)` (`dimension_guide_drawn_at`: stored,
  sizable, follows the Original, suggestion). Each side's kit `Menu` offers "One measurement" or "A sum" ("+ Extensions"
  adds or takes out a member). Not sizable (none stored, or a key the guide lacks, PC-3): the sides hold the
  suggestion, the row says "Confirm this view's size" and **Confirm** saves; choices before Confirm are the row's own
  state. Sizable: a choice saves at once. In a set the row says "Same as the Original" while the view follows, then
  "Changed in this set" with "Use the Original's size" (the set's command with `null`). Saves go through `change` and
  the page's `GuideCommands.drawnAtSet` (Original: `dimension_guide_view_drawn_at_set`; set:
  `dimension_guide_set_view_drawn_at_set`); the `ViewsChange` `drawn_at` is undone to the Drawn at before (in a set a
  view that followed is made to follow again). Every guide or set answer the page shows invalidates the `drawnAt`
  reads. The row never changes a line. The drawer (`useDimensionsNav`) reads the same key and adds "Size to confirm" to
  the sub line of an exported view (on a shot, not a detail) that is not sizable.
  **The assistant on the Views page (VA4b; book `08E` VA-D4, VA-D10, VA-D11, VA-D17; master plan settings §4.6, §4.9,
  §5 AS, AV, SC, DR, UD.5).** The page reads `reads.viewAssistant()` (AV: `{available, reason}`; read at open, again
  after every turn through the bridge's `guide_drafts_changed`). **Available:** a drawn line, armed or not, is a draft
  that is asked at once (`viewDraftAdd` then `viewSetupAsk(id)`; an armed line's draft carries its measurement and is
  not confirmed); the turn is paid, so the undo stack is cleared (UD.5); a refused ask leaves the draft to be set up
  by hand. The Mac answers later by itself: the bridge invalidates `qk.viewDrafts(view, *)`, the page's lines follow
  the read, nothing is polled and nothing opens. `LineCard` shows one card per draft state: `thinking` → "Assistant
  is reading the line…" and no control (a line being read cannot be deleted); `proposed` → the assistant's sentence,
  the card's one `PrimaryButton` "Accept" (`viewDraftConfirm`, undoable as `line_confirmed`), then the by-hand
  controls, which only change the draft (`viewDraftUpdate`; it stays a proposal) and a "Fine placement" with the
  Side; `question` → the question (`LineDraft.question` is JSON `{text, choices}`, `words.ts` `questionOf`), one
  `QuietButton` per choice (`viewSetupAnswer(id, {choice})`), a text field answered with Enter (`{text}`; absent for
  the offer to add a shop field, `add_field`), "Set it by hand instead" (`viewSetupByHand`); `unplaced` whose last
  history turn is the assistant's (`words.ts` `assistantTurn`: not `by_hand`) → the "I can't tell…" sentence over the
  by-hand controls (picking a measurement confirms). `ViewCanvas` draws `thinking` and `unplaced` lines dashed and a
  "?" at the middle of a `question` line (`data-testid="line-question-badge"`). **The registration:** `pending` = the
  drafts the assistant answered (`question`, `proposed`, `unplaced` with an assistant turn), each `{id, name (the
  measurement, or "Line"), state, at (the last turn's time)}`; `select` selects the line on the page; `unavailable` =
  "Assistant is off · <reason>. Everything still works by hand." **Unavailable (VA-D17):** no line is asked (by hand
  as VA3b), the canvas hint says why, "Redraw example" and "Make the example drawing" are disabled with the reason
  as their title (free drawings stay on offer).
  **Try on recent pieces (VA5b; book `08E` VA-D15, VA-D17, VA-D18; master plan settings §4.9, §5 TO, UD.5).** The
  header's text action "Try on recent pieces" ↔ "← Back to the drawing" (disabled with "Assistant is off · <reason>"
  as its title while the assistant is off) puts `dimensions/TryOnPanel.tsx` in the stage's place; Esc closes it before
  the armed measurement and the selection. **Page state only (TO.3):** the panel's ticks, results and marks are its
  own React state; `ViewsPage` keeps it mounted (it renders nothing while closed) under `key` = the page's scope (item
  type, set, view), so they survive "Back to the drawing" and are gone when the page is left or shows another view.
  The pick reads `reads.viewTryCandidates(view, set)` (checkbox cards: the drawing, SKU, name); the panel's one
  `PrimaryButton` "Try on <n> drawings" with the cost note beside it calls the page's `tryOn` → `viewTryOn(view, set,
  ids in the candidates' order)` in the page's turn queue, then clears the undo stack (paid, UD.5); a refusal is shown
  in words (`words.ts` `refusalWords`: `invalid_value: day_limit` → "Assistant is off · today's spending limit is
  reached") and keeps the ticks. **Results** (`repeat(auto-fill, minmax(340px, 1fr))`): each card shows the piece's own
  drawing (`TryCandidate.drawing`) with the result's lines drawn between their ends (`TryResult.lines[].a/b` are
  shares of **the drawing**, not of the framed render, so the click targets are exact on the drawing only); the
  panel's "As published" switch shows `TryResult.path` (the composed render) instead, with no marking. A click on a
  line marks it (`data-marked="true"`, red) with the clicked point as a share of the drawing (4 decimals); a second
  click unmarks; a new run drops the marks. Each mark is a row "<line> landed wrong on <piece name, else SKU>" with
  "Fix on the example": the page closes the panel, selects the line and runs one change `viewSetupFix(view, set, the
  line's dimension, illustration, {x, y})`; the answered revision draft (`line_id` = the line) is written into
  `qk.viewDrafts` and selected, the stack is cleared (a paid turn). The panel calls no write command itself.
  **Backend rules carried from the VA5a review (VA5b):** `try_on` names a line by the measurement's label, else its
  field's label, else the key (a sum by its members); the lines rule of `sheet_plan.rs::settled` (GS.7 (b), XC.4) queues a `place` run for an
  `example` line only when **that line's** spec changed since the piece's last compose: a line an earlier example
  call did not find stays "needs points" through edits of the view's other lines; `LineCard` words an `unplaced`
  draft's reason that is one of AV's codes ("Assistant is off · <reason>. Pick what this line measures, …").
  **Backend rules the page relies on (VA4b, carried from the VA4a review):** a draft never stays `thinking` across a
  start (`ensure_view_setup_tables` turns it `unplaced` with the reason "The app closed while the assistant was
  reading this line."); `setup_by_hand` on a `thinking` draft is refused (`this line is not waiting for the
  assistant`), which is why the card offers nothing while a line is read; a turn's unit key `setup:<draft>:<turn>`
  numbers turns by the assistant's earlier replies + 1 (an answer, and asking again after "by hand", are new
  numbers); `GuideDraftsChanged` arrives more than once per finished turn (never count on exactly one).
  **The Assistant** is mounted once per window: `App.tsx` `withConversations` wraps each route in `AssistantProvider`
  and renders `<Assistant />` (fixed bottom right, z-index 40: above pages, below dialogs and toasts; the Toaster's
  `offset` keeps toasts above its circle). It renders nothing until a page registers with
  `useAssistantRegistration(page, registration)` (or `registerAssistant`; `Registration = {contextLabel, emptyText,
  unavailable, pending, selection, select, renderSubject, renderBody, layer?}`; `layer: true` says the page has a
  selection of its own that Esc should leave first, so the card does not take Esc; Esc typed in a field never
  closes the card); folded it shows the circle, the badge (all
  waiting items) and the pill (the newest); the card opens when the shown page's selection changes or the pill/circle
  is clicked, never because something waits. The Views page is the first page that registers (VA3b: the selected
  line's card; VA4b: the setup agent's proposals and questions as `pending`, and `unavailable`).
  **Always saved:** `useSaveStatus()` (`track(promise, retry)` → Saving… / Saved / Undone / Not saved + Retry) and
  `useUndoStack(save)` (entries are inverse commands, at most 40, ⌘Z outside fields) are the helpers of redesigned
  pages; their callers are the Measurements page (VA2) and the Views page (VA3b). Kit parts the Views page added to:
  `Menu` (`aria-label`, `open` / `onOpenChange`), `CanvasStage` (`aspect`: the frame follows the picture's shape). VA4b added
  `ShotChoice` (the New view dialog's shot tile: a photo with `aria-pressed`), `ItemList`'s `action.name` (the
  accessible name of a glyph action: "↺" is "Bring back <line>") and `NOT_MADE`.
- **What a photo shows on the Mac (CR14 QP4, QP8):** `Thumb` (`PhotoTile.tsx`) and `StageImage` take Capture One's
  thumbnail/adjusted preview, else `quick_preview_path` (the live frame, no EXIF orientation), else the embedded JPEG;
  while the quick picture shows, `PhotoWait` (`.photo-wait[data-over]`, `workspace.css`) runs the sweep over it with no
  base; the stage keeps the quick picture it showed under the adjusted layer until that one has loaded. Shutters on
  their way come in `TemplateView.incoming`: `ContainerGrid`'s placeholder shows the quick picture (or `.photo-wait`
  alone) instead of the example; `PhotoGrid`'s `WaitingTile`s sit at the end of Main (untemplated) or Condition
  (templated, Free); they take no click unless they have a framing (CR16, below). The Mac has no white token: the sweep's base is `--color-accent-600`, its
  band `--color-bg`.
- **Compose on the quick picture (CR16 QF8, QP4 v9).** `services/compositions.ts`: `canCompose` admits the quick
  picture like the embedded JPEG (a camera frame); `composePreview` is adjusted → quick (`camera`, `quick`: shown
  unturned, `editorPicture` applies `orientationTransform` to the embedded JPEG only) → embedded. A click on a waiting
  container (`ContainerGrid` placeholder) or `WaitingTile` whose `IncomingShot.framing` is given (`TileHandlers.
  onOpenIncoming`) opens Compose with a **stand-in** subject (`WorkspacePage.tsx::standInOf`: `id` −exposure, its quick
  picture, the held framing's frame, values and revision, `frame_source` camera), held in the workspace's own state and
  in no photo list, count or number. `ComposeMode` saves a stand-in through `useCompositionSaves`' `save` option to
  `setExposureComposition(exposure, revision, values)` (latest-wins; the next revision from each answer) and resets it
  with `resetExposureComposition` (then reads the template view's framing back). When `state.photos` holds the photo whose
  `exposure_id` is the stand-in's, the workspace makes it the active photo and drops the stand-in: the editor switches
  to it (`SwitchPhoto`, its stored values) and saves go to `setComposition`.
- **The page view (CR27 PV2–PV6).** `features/workspace/PageView.tsx` replaces the photo panel's sections while on:
  `data-testid="page-view"`, two columns (inline `grid-template-columns`), one cell (`data-photo-id`) per picture of
  `publishPagePhotos(session)` in its order, a split photo as two cells (`data-half` 1, 2: `splitHalves(pixelRect(…))`
  back to fractions), each through `ComposedPicture` like the tile; read when shown and when the photos' ids,
  classifications or positions change. A click makes the photo active; nothing else (no drag, no selection). The
  choice is `usePhotosView.ts` (`localStorage` `photos.view` = `'page'`, absent = normal; every access in `try`);
  toggled by the panel's "Page view" button and the key **G** (the D key's conditions), neither in Unassigned. While it
  shows, `.workspace[data-photos-view="page"]` doubles `--photo-panel-width` (`workspace.css`: 680 px, 560 px under 1000 px).
- `components/ui/` shadcn primitives; `components/pending/` skeletons; `styles/tokens.css` from the
  design handoff. **Drop-downs** are `components/ui/select.tsx` (Radix Select; `ChoiceSelect` for plain
  value/label lists, "" = none), never a native `<select>` (owner 2026-11-16). A typed field with
  suggestions (the item type, `features/form/ItemTypePicker.tsx`) is a combobox: an input plus the app's
  own list in a Popover (chevron, arrows, Return, `hints` per option), never a `<datalist>`. Tests pick options with
  `src/test/select.ts` (`choose`, `chooseValue`, `optionsOf`); `src/test/setup.ts` adds the jsdom no-ops Radix needs.
- `components/photo/` (CR3, A35 (5)): `PhotoMention.tsx` (`MentionText` turns each stored `[[photo:<id>]]` into a
  `PhotoChip` with the photo's current form number, or "a removed photo"), `PhotoPeek.tsx` (radix HoverCard, 350/80 ms,
  with a `ZoomablePhoto`; `PhotoPreviewImage` is also the form's large view image). The form's photos reach them through
  `features/form/FormPhotos.tsx` (`FormPhotosProvider` in `FormBody`, `useFormPhotos()`). `features/form/EvidenceLine.tsx`
  leads the AI popover (`SuggestionBody`) and the AI review tab's entry with EK4's line ("From photos 2, C1", "also on n
  listings").
- State: React hooks per feature; no global store. Preview files are loaded through the Tauri asset
  protocol (`convertFileSrc`), scoped to the `previews/` folder in `lib.rs`.
- Tests: vitest + jsdom + Testing Library, `features/<f>/__tests__/<phase>_<slug>.test.tsx`,
  services mocked with `vi.mock`; pure-TS mechanisms (`geometry.ts`, `machine.ts`, `refit.ts`,
  `snapping.ts`, `workspace/outputs.ts`, `workspace/PlacePoints.tsx` `toNormalised`) have unit tests.

## Logging
`psm_infra::logging::init` (called by `open_logged` before `App::open`): one file per day,
`<data>/logs/psm.<date>.log`, `tracing` text format, every registered secret replaced by `[REDACTED]`
(`add_secret`: the Shopify client secret, tokens, camera credentials). Provider calls log their script
name and `duration_ms` (`osascript.rs`); camera lines use target `psm::camera` (`ftp.upload …`,
`camera.event …`); storage lines `storage.cleared` / `storage.item_cleared` / `storage.not_cleared`;
publish `publish.timing`; Capture One sync `capture_one.sync` / `capture_one.variant_seen after_ms=`.
The quit (CR18) logs `app.quit …` (target `psm::app`) and flushes the file (`logging::flush`, the guard is held
process-wide because `tauri::App::run` never returns on macOS).
The camera helper's own stderr is kept in memory for the Health page (`camera_helper_log`).
CR28: targets `psm::store` (`store.slow`, `store.held_across`), `psm::views` (`view.read`, `kept.ready`) and
`psm::screens` (`screen.shown`); `guide 05` says what each field means.

## Live camera frames (LV1; book 10J, master_plan_live §5 FC/HB)
`camera-sidecar auto --frame-socket <path>` connects to a private Unix socket before the camera
session. Its SDK pull thread paces and de-duplicates JPEG frames; a latest-only sender writes the
24-byte `PSLV` record and JPEG on the socket, never stdout. The focus worker reads camera focus
frames and exposure properties and accepts point + half-press jobs. The command loop keeps capture;
the action lock gives a waiting capture priority over a new focus. The transport adapter stops and
joins the runner before disconnecting the SDK session.

**Live measurements (CR5 LM1, LM2).** The pull loop feeds `LiveStats` (`liveview.hpp`, beside `LivePacer`; the pacer
is not touched) once per pull with the pacer's decision and the pull's time (`LiveViewFrame.pull_us`: a steady clock
around `GetLiveViewImageInfo` + `GetLiveViewImage`; no SDK call was added). Every 10 s `liveview.stats` carries,
besides the cumulative `frames`/`repeats`/`errors`/`fps`, the window since the last line: pulls by result,
`error_codes` (`0x%08X:n`), `pull_ms_avg/max` (one decimal, `Fields::dec1`), JPEG sizes, `frame_gaps`, `final`.
`LiveRunner::stop` of a streaming epoch writes one more `final: true` line (the partial window) after joining the pull
thread and before `liveview.stopped`; `liveview.frame_size` is written when a forwarded frame's size changes. The Mac's
parser reads none of these fields (they reach the log through the generic `camera.event` line), so an older helper
still parses. The direct adapter keeps the camera's last Wi-Fi `camera.discovered` address and the live link and adds
`via=` to `live.source` (`usb`, else `phone::link::via` over `psm_infra::net::interfaces()`).
**CR6 LM1a, HC.** `LiveRunner::emit_stats` builds the event through `stats_event_fields(epoch, pacer, fps, window)`
(`liveview.hpp`) with the window bound to a named local (`Fields window = stats.window(now, final)`): before CR6 a
range-for over the temporary's `items()` lost every window field (C++17); the `final` line goes through the same
function. The SDK helper's `sdk.init` carries `build=<CRLAB_BUILD_ID>` (CMake cache string, default `unknown`;
`tools/sidecar/build.sh` passes `git rev-parse --short=12 HEAD`, `-dirty` when `native/camera-sidecar` has uncommitted
changes). Before each helper start `CameraRuntime` logs `camera.helper_copy state=<refreshed|current|not_installed|
test|no_bundle|failed> bundle=<first 12 hex of the bundled helper's SHA-256|->` from `support::sony::refresh_sidecar_copy`
(now returns `HelperCopy {state: CopyState, bundle}`).

`camera/sidecar/frames.rs::FrameListener` reads that socket into `CameraFrame`s. The direct adapter
maps sidecar events into neutral focus, exposure, capture and state events. `CameraRuntime` owns one
`LiveViewHub` and the `CurrentShots` holder (LV2) across app rebuilds. Core `services/live_view.rs`
keeps one newest frame, increments a process-wide sequence and offers frames only to outlets whose
Live demand is visible; each outlet owns a one-frame slot. The newest frame is stored whatever the demand, and the
ledger reads it at each exposure as that shot's quick picture (CR14 QP1, §Arrival 4a). The phone's WebSocket viewer is the first
outlet (LV2, below); the Mac outlet waits for its own design. The `CameraProvider` port declares `live_view` and
`focus_point` capabilities, and focus accepts normalized 0..1 points; Sony's 640×480 grid lives in
the direct adapter only.
**The held focus decides `af` (CR19 FH4, replaces CR15 SF4; `direct/adapter.rs::FocusMemory`).** The direct adapter
remembers the newest focus request (a tap, or the clear) and the helper's **held focus**: set at `focus.hold started`
whose `cmd_id` is the newest request (the App's clock), forgotten at `focus.hold ended` for it, a new focus request,
`liveview.stopped`, `session.closed`/`session.lost`, and when a capture uses it (once). Every `capture` through the
adapter (the phone's, the Mac's "Take photo", any `CameraService::capture`) sends `af=0` iff a hold is remembered and at
most `FOCUS_FRESH_MS` (10 s) old, else `af=1`; `focus.result focused` alone no longer gives `af=0`. Lines:
`capture.request capture= af=<0|1> focus_age_ms=<n|->`, `focus.hold state= focus= [reason=]`.
**Not taken, and a second exposure (CR19 NR5, NR6, AX1).** The helper's `capture.retry_af` is logged
(`capture.retry_af capture= skipped=`). `capture.not_exposed` → the hub's `LiveEvent::Capture {Failed}` (the phone's
`capture` message `failed`), `CaptureSink::capture_not_taken` (every delegating sink forwards it: `RoutingSink` in
`camera/runtime.rs`; `LedgerService` emits `AppEvent::CaptureNotTaken` → window event `capture_not_taken {capture_id}`
→ `features/shell/CaptureToasts.tsx` shows "The camera did not take the picture") and `capture.not_taken capture=
retried=`; no exposure row, no binding, no advance. `CurrentShots` remembers every app exposure it binds (capture id →
session, binding; `NAMED_SHOT_MS`, `NAMED_SHOT_COUNT`, cleared by `clear`): a second exposure of that capture (the
helper's `retry_second`, or any repeat) takes the same binding and does not advance (`current_shot.repeat capture=
exposure= container=`); its photo goes where CS3 puts a later photo of one binding (Condition). The Mac's current shot
moves only at an exposure's binding (CS5) or the person's choice (CS7).

## The phone server (LV2; book 11 §Phone remote, 10J; `master_plan_live.md` §5 PH)
- **Kept answers (CR28 KV4).** `GET /sessions` answers the kept page when fresh (`screen.shown … from=kept`), and
  `session_at` (every answer that carries the session) asks the kept phone view first (`phone.request … view=kept`, then
  put into SA2's one-entry cache), then the cache (`cached`), then builds (`built`, offered back to the kept set). The
  pairing check (`verify` → `phone_pairing_seen`) and `ensure_fed` still read the store before every route body.
- **Session routes (CR23 §4.22, SX2–SX6; feature `sessions`).** `GET /sessions?page=<n>` → `{rows, page, pages}` (the
  Mac's Sessions page with its Open filter, `PAGE_SIZE` 25), `GET /sessions/search?q=` → `{rows}` (SKU, title or the
  item's barcode, any status, newest created first, ≤ 25), `GET /sessions/{id}/cover?v=` (Main photo 1's
  `thumbnail_path` only, never a full preview; SY4's cache rule; no thumbnail → 404), and three action POSTs through
  `action_by` (the pairing's turn and request memory, SY2's `rev` and `session`): `/sessions/{id}/open`,
  `/session/leave {session_id}`, `/session/finish {session_id}` (+ `research_queued`). A row: `{id, sku, title,
  item_type, photos, published, arranged, cover}` (`cover` = `phone_view::preview_token` of the thumbnail, `null` for a
  remote item). No new socket message: the phone reads the list when it shows it.
- **Item routes and start (CR24 §4.22, SX8–SX10; feature `start_session`).** `GET /items/search?q=` → `{items}` (the
  Mac's items **without** a session: `{kind: "item", item_id, sku, title, item_type, barcode}`), `GET
  /items/search/shop?q=` → `{items}` (shop products not yet linked: `{kind: "shop", external_id, …}`; by SKU, title or
  exact barcode, SH5), `GET /items/new` → `{sku, types, types_failed}` (the no-type SKU; `types: []`, `types_failed: true`
  without a shop or on its error), `GET /items/sku?item_type=` → `{sku}` (the type's house proposal), `GET /sessions/{id}/fields` → `{fields, set_in_use}`, and two action POSTs through
  `action_by`: `/sessions/start {from}` → `{session_id, page, measuring}` (DS12, DS14, "New session's sequence") + `rev`,
  `session`, and `/sessions/{id}/fields/{key} {value}` → `{field, set_in_use}` + `rev`, `session`. `wire::error_code`
  maps `SkuCollision` / `SkuInShop` → 409 `sku_collision`; `wire::content_type` serves `.wasm` as `application/wasm`
  (the barcode decoder's file under `/assets/`).
- **The phone's sessions (CR23 PS1–PS6; only with `sessions` in `hello.features`).** `phone/sessions.ts::targetOf(macId,
  pending)` is where the phone is going: the last session action in `pending` decides (`open(id)` → id, `leave` /
  `finish` → none), else the Mac's active session. None → `SessionsScreen` replaces the stage, dock and control bar (the
  box; empty: `GET /sessions?page=1` once per showing plus once per `session` message with a new `rev`, "Show more";
  text: `GET /sessions/search` 75 ms after the last keystroke, the one before aborted, a stale answer dropped). A target
  the Mac has not opened shows its last view (`ViewCache`, 8, memory only) or a skeleton dock, with the shutter and the
  dock's actions off. The session actions (`open`, `leave`, `finish`, `predict.ts::SessionAction`) go on the phone's one
  lane after what was made before them, are never predicted on `shownOf`, wait for a pending capture of the session they
  leave, and on a refusal leave with every later session action (one `GET /session`, the §6 v13 notice). "‹ <SKU>"
  (`aria-label` "Sessions") sits left in `Stage`'s `.ph-top-row` (not in simplified view) and sends `leave`.
  **Done (PS7)** is `state.ts::nextStep(view, sessions)`: with the feature, a templated session whose every shot is
  taken in what is shown (a capture still being taken does not count) reads "Done" on the control bar's same next
  button; its tap sends `finish` and shows the Sessions screen with the box focused in the same tap (`flushSync`, so
  the phone's keyboard opens). **The Menu (PS8)**: `ItemDrawer`'s first two buttons, "Arranged — next" (`finish`) and
  "Sessions" (`leave`).
- **Starting on the phone (CR24 PS9–PS11; only with `start_session` too).** With text in the box `SessionsScreen` also
  reads `GET /items/search` (75 ms) and `GET /items/search/shop` (300 ms), each aborted when the text changes, and
  `GET /items/new` once per showing: groups "Sessions", "Start a new session" (Mac items, then shop products "in the
  shop"; "Searching the shop…", "Shop unavailable") and "New item · <SKU>" (just "New item" without a proposal; offered once the facts are answered,
  and a refused facts read gives `NO_FACTS`: no SKU, a typed type) opens `NewItemSheet`: an editable, required SKU box,
  the shop's types or a text box, Start shooting. MGC5: every "In Manager" row can be tapped (its sheet starts from the
  hit's SKU, else the facts' SKU); while the box is untouched and the start has no SKU of its own, the sheet asks
  `proposeSku` (`GET /items/sku?item_type=`) once the type is unchanged for `SKU_FOLLOW_MS` (250 ms), applies only the
  latest answer and keeps the box on a failed or malformed one; Start sends the box's trimmed value. A tap is a `start` session action on the one lane (`predict.ts::SessionAction`
  `start`, `session_id` `STARTING` until answered): `targetOf` gives `STARTING` (the skeleton with "‹ <SKU>"; ‹ does
  nothing until the answer), then the answer's session. **DS14 (10I MC-MT15):** `PhoneApp`'s `sessionAnswer` → `goOn`
  keeps the answer's snapshot (`keepMeasuring`) and, for `page` `properties` / `dimensions`, opens the measuring page
  (`PropertiesPage`) over the session with `run` = the answered run (it does not call `measuring/open`: the sequence
  attached this phone's view); `session` opens nothing more. (The set-fields step `StartStep`, the `field` action and
  `sessionFields` / `setField` went.) A refused start drops with the later session actions (`sku_collision` → "That SKU is taken.
  Try again."). **The scan (PS11):** the box's right-end button opens `<input type="file" accept="image/*"
  capture="environment">` (the page is plain HTTP, no live camera stream); `phone/barcode.ts::loadDecoder` imports
  `zxing-wasm/reader` and its `.wasm` (`?url`) at the first scan only, points `locateFile` at the bundled file (never
  jsDelivr) and reads EAN-13, EAN-8, UPC-A, UPC-E, Code 128; the text goes into the box as if typed.
- **Memory and revision in core (CR21 IA3, IA4).** The phone's memory of request outcomes is the App's
  `RequestMemory` (origin `Phone(pairing)`; `phone/requests.rs` keeps only the turns and the capture locks) and its
  `rev` is the App's `Revisions` (`Feed` reads `of(active)`; set from the handles at each request by `ensure_fed`).
  The wire is unchanged; the counter now also moves on changes of sessions that are not active (no message is sent).
- **The phone's send loop on the shared lane (CR22·U6).** `PhoneApp.tsx` keeps its reducer (`state.ts`) as the one
  pending list and takes from `lib/instant/lane.ts` its request ids (`requestIds()`, one page per page load) and the
  one-at-a-time rule (`nextToSend`, which `Lane.pump` uses too, skipping its captures and an accepted capture), and from
  `lib/instant/pending.ts` the settle rule (`settled`, the view case) and `dropWithDependants`; the answered-without-`rev`
  marker is the lane's `ANSWERED_WITHOUT_REV`. The phone's transport stays in `PhoneApp.tsx`: HTTP with
  `X-PSM-Request`, the capture lane beside the queue, resend after 1 s without an HTTP answer, the 8 s bound, `boot`.
  Nothing it shows or sends changed (`src/phone/__tests__/` and `prediction_cases.json` are as they were).
- **Pairing (PH1).** `crates/integrations/src/phone/pairing.rs::PhonePairings` over the `Store` port: a token of 32
  random bytes (unpadded base64url, 43 characters) is returned once; only its lowercase hex SHA-256 is stored in
  `phone_pairings` (created by `ensure_live_columns`). `verify` updates `last_seen_at` only when it is unset or older
  than a minute (CR12 SY5, `wire::SEEN_WRITE_MS`; the store's conditional `UPDATE`): a picture request no longer writes
  the database and Settings' "last seen" is at most a minute old; `revoke` sets `revoked_at`
  and the server closes that phone's sockets (4401). `phone/host.rs` gives the Mac's Bonjour name
  (`scutil --get LocalHostName`), the first private IPv4 and the QR codes (`qrcode` SVG).
- **Settings → Phone.** `features/settings/PhoneSection.tsx` → `services/phone.ts` → `commands/phone.rs`
  (`phone_pairing_create`, `phone_pairings_list`, `phone_pairing_rename`, `phone_pairing_revoke`,
  `phone_server_status`). `settings.phone {enabled, port}` (default on, 8686; refused below 1024, on the FTP control
  port and in the FTP passive range: `phone_port_invalid`) never rebuilds the App; the open list re-reads pairings
  every five seconds and labels a live pairing "Connected now"; `settings_set` calls
  `PhoneServer::apply` (rebind or stop/start).
- **Server (PH2).** `phone/server.rs::PhoneServer`: one per process, started in the desktop setup with a closure that
  resolves the current `AppHandles` per request (App rebuilds are invisible) and the runtime's hub; its own thread and
  tokio runtime; `0.0.0.0:<port>`, peers outside the private ranges get 403; a bind error is the status, the app runs
  on. Listening socket send buffer fixed at 256 KB (`SEND_BUFFER_BYTES`, HB4: a phone that stops reading holds about
  one frame in the network stack). Web root (`phone/web_root.rs`): `PSM_PHONE_WEB`, else
  `<Resources>/phone-web` (packaged: `tauri.conf.json` `bundle.resources` maps `../dist/`), else `apps/desktop/dist`
  in debug builds.
- **The Mac's link (CR5 LM3; `phone/link.rs`).** `PhoneConfig.link: Arc<dyn LinkProbe>` (`SystemLink` in the desktop
  setup: CoreWLAN through `psm_infra::wifi::wifi_reading` — interface name, RSSI, noise, transmit rate, channel; never
  SSID, BSSID or hardware address, so no Location prompt — and `psm_infra::net::interfaces()`; tests use
  `psm_testkit::phone::FakeLink`). One task per server (`server.rs::link_reports`) writes `live.link …` every
  `PhoneTimings.report` (10 s) while the hub is Live or a socket is open, reading the probe off the runtime threads.
  `link::via(peer, interfaces)` names the interface whose network holds an address (only names are logged).
- **Routes (PH3, PH4; `phone/routes.rs`, wire in `phone/wire.rs`).** Static `/phone/`, `/assets/*`, `/phone/icon.png`
  (no token); token (`Authorization: Bearer` or `?pair=`) for `/phone/manifest.webmanifest` and `/api/phone/v1/*`:
  `hello`, `session` (`core/services/phone_view.rs::phone_view`), POST `capture`, `focus`, `focus/clear`,
  `current`, `retake`, `photos/<id>/move` (LV8: also the kinds `extra_insert {index}`, `condition_insert {index}`),
  `photos/<id>/classify {to: "main" | "condition"}` (LV8), `photos/<id>/delete`, `photos/<id>/composition {revision,
  values}` and `photos/<id>/composition/reset {revision}` (LV10, PH4b: both answer `{revision}`; 400 `composition_invalid`,
  409 `composition_changed`, 409 `frame_unknown`), CR16 QF4 `exposures/<id>/composition {revision, values}` and
  `exposures/<id>/composition/reset {revision}` (a framing on a shot's quick picture, `QuickFraming`: `{revision}` the
  held one or, once the photo arrived, the photo's; 404 `not_found` without a quick picture or held row, 400, 409 as the
  photo routes) (each with the session guard: a non-active
  `session_id` is 409 `session_changed`), GET `photos/<id>/preview`, `containers/<id>/example`. Handlers only parse,
  check auth and the guard, call core services on a blocking thread and serialize (H8). Log
  `phone.request route= status= pairing= ms= request= repeat= view=` (never the token; `ms` = the handler's start to its
  response, CR12 SY6; `request` = the action's request id or `-`, `repeat=true` when a remembered id was answered, CR13
  RQ5; `view=built|cached|-`, CR15 SA2).
- **One view per revision (CR15 SA1–SA4; `routes.rs::session_at`, `phone/view_cache.rs::ViewCache`).** An action's turn
  ends once its outcome is stored, before its answer's view is built (SA1). Every answer and `GET /session` that read
  revision `r` while session `s` is active reuse the one kept view iff it is of `s` at `r` and still valid, else build it
  and keep it (a failed build keeps nothing). Valid until the earliest of: a shutter the view shows on its way reaching the
  end of its window (`ViewBuild.holds_until` = min over `hold_times` of `exposed_at + FIFO_WINDOW_MS + 1`) and
  `VIEW_CACHE_MS` (2 s) after the build, which bounds changes that announce no `session` message (a template or settings
  edit). Every announced change raises `rev`, so the entry no longer matches. A quick picture's 24 h is never earlier than
  the 2 s and is not computed. `phone_view_build` (core) reads everything in **one** store transaction with **one**
  `settle` of the effective template (the current shot is resolved inside it, `CurrentShots::current_in`; the session's
  compositions, place rows and quick pictures in one query each, `StoreTx::session_*`), and makes the file-system calls
  (`metadata` per shown picture) after the store's lock is released; each build logs `phone.view` (SA4). `ensure` adds the
  indexes `camera_exposures(session_id, exposed_at)` and `camera_deliveries(exposure_id)` (`ensure_view_indexes`): CS4a's
  "on the way" read no longer scans every exposure ever recorded.
- **Request ids and one action at a time (CR13 RQ1–RQ4; `routes.rs::action`, `phone/requests.rs::RecentRequests`).** Every
  action POST (`capture`, `current`, `retake`, `move`, `classify`, `delete`, the two composition routes) may carry
  `X-PSM-Request: <id>` (`wire::REQUEST_HEADER`; 1–64 of `[A-Za-z0-9_-]`, `wire::request_id`, else 400 `invalid_value`,
  nothing done; the bodies are unchanged; `focus` takes none). A phone's action POSTs take its **turn** first (a fair
  `tokio::sync::Mutex` per token, so they run one at a time in arrival order) and release it after the outcome is stored.
  Inside the turn a remembered id answers its first outcome — the result fields (`ok`, `capture_id`, `revision`) with
  `rev` and `session` read now, or the same refusal — and nothing is done again. Per pairing, in memory: the last
  `REQUEST_MEMORY_COUNT` (64) ids for `REQUEST_MEMORY_MS` (10 min, the App's clock); two pairings never share one.
  `GET /hello` carries `boot` (16 lowercase hex characters drawn with `getrandom` when the `PhoneServer` is created):
  a different `boot` tells the phone the Mac relaunched and forgot its ids.
- **The shutter lane (CR15 SF1–SF5; `routes.rs::capture`, `fire`).** `POST /capture` takes **no turn**: it never waits
  behind another phone action and never holds one (`PhoneServer::hold_turn(token)` holds a turn for tests and diagnostics
  only). Before the camera command it does only the pairing check, the session guard, the request-id lookup and the named
  shot's record; with `X-PSM-Request` a per-pairing **capture lock** (`RecentRequests::capture_lock`, not the turn) covers
  recall → command → store, so one id fires the camera once while remembered (RQ2's memory). The answer is
  `{capture_id, rev}` with no session view (SF2); the capture ends on the phone with the socket's `capture` message. The
  body (`wire::CaptureBody`) may carry `shot: {container_id: <id> | null}` (SF3: the shot the person saw as current),
  `tapped_at` (the press in the Mac's clock, `null` without the phone's clock offset) and `wait_ms`. **The named shot:**
  `CurrentShots::capture_named` sends the command while holding the named-shot lock and records `(capture id → session,
  shot)` before releasing it; `bind_exposure` takes that lock first, so the record exists before the exposure can be bound
  (by construction). The exposure binds to the named shot (a container outside the effective template → none; `null` →
  none, Free), then CS5's advance runs from it; without `shot` (an older phone, the Mac, the camera body) it binds to the
  current shot as before. A record is used once and forgotten at use, at a session switch (`CurrentShots::clear`) or
  after `NAMED_SHOT_MS` (60 s); at most `NAMED_SHOT_COUNT` (32). Log `capture.tap capture= request= tap_to_mac_ms=
  phone_wait_ms=` once per capture handled (not for a repeat): `tap_to_mac_ms` = the handler's start on the App's clock −
  `tapped_at`.
- **Revision and answers (CR12 SY1, SY2).** `ws.rs::Feed.rev` is the session revision: seeded at
  `max(1, clock.now_ms()) × 1000` when the `PhoneServer` is created (the App's clock through the handles, so a relaunched
  Mac counts higher), +1 per `session` message. `GET /session` → `{session, rev}`; `current`, `retake`, `move`,
  `classify`, `delete` → `{ok, rev, session}`; `capture` → `{capture_id, rev}` (CR15 SF2: no view); the two composition routes →
  `{revision, rev, session}` (`routes.rs::with_session`; `focus` unchanged). **Reading rule:** `rev` is read before the
  view is built; the App's events reach the socket bridge synchronously, so a view tagged `r` holds every change announced
  up to `r`. A view that fails after the action committed → the answer without `session`. Refusals keep
  `{error: {code, message}}`. The socket's `capture` message carries `rev` too (the direct adapter hands an exposure to
  the ledger, whose binding announces `SessionChanged`, before the hub reports `Exposed`).
- **Cache headers (CR12 SY4; `wire::CacheRule`, `cache_control`, `etag`).** `/assets/*` `public, max-age=31536000,
  immutable` (Vite hashes the names); `/phone/` `no-cache` with `ETag: "<len>-<modified ms>"` and `304` on a matching
  `If-None-Match`; `/phone/icon.png` `public, max-age=86400`; the manifest `no-store` (it carries the token); a preview
  or an example `private, max-age=31536000, immutable` when the URL's `v` is the served file's current token
  (`phone_view::preview_version`; `PhoneShot.example_version` = `phone_view::example_version(template id, file)`: an
  example file is written once under a new name), else `no-store`; every error `no-store`. `phone_view::image` makes
  one `metadata` call per shown photo (it gives the token and PH6c's "adjusted preview on disk").
- **The composition on the wire (PH6c, LV10·U1).** `phone_view.rs::image` gives `PhoneImage.composition` (`{kind, shape,
  orientation, quarter_turns, flip, straighten, rect, frame: {w, h}, state, allowance?}`, core's serde spellings; `allowance` only when non-zero, SC11, so the phone hands
  them to the Mac's TypeScript geometry unchanged) only when the stored composition has a rect and a frame **and** the
  photo's `adjusted_preview_path` is set and on disk: the picture the preview route serves is then the full frame MC-27
  measures in. Otherwise `null` (the camera's own preview: shown as it is, not reframable). `PhoneSession.default_shape`
  is the setting (what the phone's Reset frames with). CR8 RU7: `PhoneSession.rule` (the rule in use's display name,
  `null` for the type's template or untemplated) and `PhoneItem.item_type` (`""` for Unassigned); the shots are the
  effective template's (added shots carry ids ≥ 2^40; their examples are served from the template's folder). The
  phone's Item drawer (`state.ts::itemRows`) shows the row "Set" (the set's name or "Original"; CR10) for a templated
  session.
- **What is on its way (PH6b, LV9·U1).** `phone_view` reads CS4a's "on the way" set once, at `now`, inside its
  transaction (`current_shot::shot_plan`: the reported shutters of the session within `FIFO_WINDOW_MS` whose photo
  does not exist yet, `StoreTx::hold_times`): a shot's `incoming` is true iff it has no photo and such a shutter is
  bound to its container (`ShotPlan::held`); the session's `incoming {extras, condition}` counts the ones that will
  join a group instead — bound to no container in a templated session (`ShotPlan::held_free` → Condition), every one
  in an untemplated session (→ Main at the end, P66). Read-only: the rule lives in core, the route and the events are
  unchanged (CS5's `SessionChanged` at the binding and the arrival's `PhotoAdded` already make the phone re-read). A
  Capture One tether capture has no reported shutter, so it is never `incoming`.
- **WebSocket (PH5; `phone/ws.rs`).** `/api/phone/v1/ws?pair=` (401 before upgrade). Each socket is a hub viewer
  (`PhoneOutlet`: a `LatestSlot` for frames, a queue of ≤ 64 text messages); the writer task drops frames of an
  older demand `gen`, writes the 32-byte `PSMF` header + JPEG, pings every 5 s, closes 4408 (idle 15 s or a write
  stalled for 15 s), 4409 (event queue full), 4401 (pairing removed). A write in flight is polled alongside revoke,
  reader close and the stall timer; newer live frames replace the waiting frame in the one-slot mailbox. Text: `hello`, `demand_ack`, `focus`,
  `focus_frames`, `capture` (hub events), `camera` (hub state/exposure and `CameraStatusChanged`; one snapshot after
  `hello`), `session {session_id, rev}` (App events of the active session; `rev` = CR12's session revision; the server's one observer is registered
  with `EventHub::observe_carried`, so `apply_settings` hands it to a rebuilt App's hub with the target and open
  sockets stay fed, LV3·C28). Logs `phone.viewer opened|closed`, `live.viewer`.
  **Measurements (CR5 LM4–LM6).** Each ping carries its number on the socket (8 bytes little-endian; at most 8 wait in
  `ViewerWindow.outstanding`) and the reader times the pong that answers it. `PhoneOutlet.window` (one small mutex)
  holds the window the periodic `live.viewer` line reports and restarts every `PhoneTimings.report`: bytes and send
  time of each completed binary write, pings, pongs and their round trip, rejected texts. The open line adds `via=`
  (the upgrade's `ConnectInfo` peer through `link.interfaces()`); the close line adds `heard_ms_ago` (since the last
  message of any kind), `life_ms`, `frames`, `bytes`. A text that is not a demand goes to `phone/client_stats.rs::parse`
  (LM6 rules R1–R11, ≤ 2 048 bytes, known keys, numbers in range): accepted → one `phone.client_stats` line; anything
  else is counted in `client_rejected_10s`, never logged and never closes the socket. Close rules and timings are
  unchanged (a `client_stats` counts as heard like any message). **CR6 CK1, LM6a:** the reader's order is demand →
  `clock` → `client_stats` → rejected; a `clock` text (`phone/clock.rs::parse`: ≤ 128 bytes, exactly `type` = `"clock"`
  and an integer `t` in 0…2^53 − 1) is answered at once through `outlet.push` with `{"type":"clock","t":<t>,
  "mac_ms":<SystemClock ms>}` (the clock that stamps `captured_at_ms`); `client_stats` accepts two optional keys
  `age_ms_avg`, `age_ms_max` (R8 range; `v` stays 1), logged at the end of the line (`-` when absent or `null`).
- **Events the phones depend on (LV3·U0).** A phone Delete goes through `ReviewService::delete_announced` (Deny, then
  `PhotoChanged` + `SessionChanged`, so the Mac and other phones reload). Mac review actions now announce from
  `ReviewService` through `History` after commit; undo and redo announce every touched session. A photo's phone
  view carries a `preview` version only when the served file exists; it changes with the file path or modification
  time, and the preview step's `PhotoChanged` makes the socket send `session`. `session_delete::delete` builds
  `SessionsService` `with_events` (and announces `ActiveSessionChanged {None}` itself when Capture One could not be
  left), so phones get `{type: "session", session_id: null}`. Error bodies: every `500 internal` and every `404
  not_found` carries a fixed `message` (`wire::INTERNAL_MESSAGE`, `NOT_FOUND_MESSAGE`): no store text, no local path.
- **Phone app (LV3; `apps/desktop/phone.html` + `apps/desktop/src/phone/`, its own entry in `vite.config.ts`, built
  into the same `dist/`).** It uses only relative URLs and no secure-context API (no service worker, wake lock,
  `crypto.subtle`, clipboard): the same build runs on `http://` now and `https://` later (card LV3).
  - `api.ts` — the PH4 routes (`Authorization: Bearer`; `?pair=` for images, the manifest and the socket), the token
    in `localStorage["psm.phone.token"]` (taken from `?pair=` once, then removed from the address), `ApiError` with
    the wire's code, `Unpaired` on 401 (the token is forgotten and the pairing text shows).
  - `socket.ts` — `PhoneSocket`: text messages in; the demand `{gen, live, visible}` out on every change of showing
    Live or of visibility (`gen` in memory, +1 each time, re-sent under a new `gen` on reconnect); a binary frame is
    accepted only if its `gen` is the current one and its `seq` is above the last accepted (`decodeFrame`); reconnect
    after 500, 1000, 2000, 4000, 4000… ms while visible (`reconnectDelay`), at once when the screen comes back; close
    4401 = removed. CR5: it owns a `ClientStatsCollector` (`stats.ts`) and feeds it (frames that decode, opens, closes
    other than `stop()` and 4401, visibility); on each open a `REPORT_MS` (10 s) timer sends one `client_stats` text per
    tick while that socket is open (nothing while closed; the counts carry to the next report). `LiveCanvas` reports
    every drawn frame with its decode + draw ms (`onFrameDrawn`, through `Stage` and `PhoneApp` to
    `PhoneSocket.frameDrawn`). **CR6:** an accepted frame goes through a `Playout` (`playout.ts`, PB) before
    `onFrame` (one timer for the next due frame; `reset` on every new demand generation and every open); the socket
    sends `{"type":"clock","t":Date.now()}` on each open and at each report tick and hands the replies to a `ClockSync`
    (`clock.ts`, CK2: last 4 samples, offset of the smallest round trip; replies not asked for or slower than 5 s are
    ignored), so `frameDrawn(drawMs, capturedAtMs)` records each frame's age (`Date.now() + offset − capturedAtMs`,
    0…600 000) for `age_ms_avg/max`. **RV1:** shown again over an `OPEN` socket it sends a `clock` probe; no message
    of any kind within `PROBE_MS` (3 s) → it abandons that socket (`close(4000, "stale")`, the close recorded by the
    phone itself) and connects at once (attempt 0); a `CONNECTING` socket is left alone.
  - `playout.ts` (CR6 PB) — `Playout`: `transit = now − capturedAtMs`; `base` = the smallest transit of the arrivals in
    the last `PLAYOUT_WINDOW_MS` (2 s); a frame is due at `capturedAtMs + base + PLAYOUT_DELAY_MS` (150), or at once
    when the window was empty (the first frame of a generation, or after 2 s without frames); `take(now)` returns the
    newest due frame and drops every older one (after a stall the burst is not replayed). No frame waits more than
    150 ms after its arrival; the delay is a constant.
  - `stats.ts` (CR5 LM7) — `ClientStatsCollector`: frames received and drawn, gaps between draws, decode + draw ms (one
    decimal), time hidden, the last 8 reconnects (`code`, the reason with characters outside `[A-Za-z0-9_.-]` as `_`,
    ms down), `navigator.connection` type and downlink where offered; values past the Mac's LM6 limits are sent at the
    limit.
  - `state.ts` — one reducer and the pure selectors every component reads (`dockTiles`, `nextStep`,
    `previewSubject`, `previewHeader`, `itemRows`, the texts in `TEXT`; LV9 removed `moveTiles` and `backLabel`). The Mac's
    session is only ever a view no older than the one shown; the phone never decides for the Mac (MC-LV3).
    **The pending layer (CR13 PL1):** the reducer keeps `mac` (the Mac's last view applied by SY3, with `macRev`) and
    `pending: PendingAction[]` (`{request_id, action, sent, first_sent_at, answered_rev}`, in the order made), and
    `view = shownOf(mac, pending)` (`predict.ts`: the actions folded over `mac`, one the prediction refuses skipped),
    recomputed only by `view` and the `pending-*` actions (`pending-add`, `-sent`, `-unsent`, `-answered`, `-drop` with
    what was stacked on it, `-drop-session`, `-drop-unanswered`), never per live frame. Every reader reads `state.view`:
    `Stage`/`TemplateLayer`, `ControlBar` (`nextStep`), both `Dock`s, `previewSubject` (Preview, `PhotoDrawer`,
    `ReframeEditor`, the Move confirmation), `itemRows`, `landedToast` and the capture `reconcile` (its known photos
    only grow within a session, so a photo a refusal puts back is not taken for a new one). An answered action leaves
    once `mac.rev ≥` its answer's `rev` (an answer without `rev`: at the next view applied). `refusalNotice(code)` gives
    §6 v8's notice.
  - `predict.ts` (CR13 PL2, a core mechanism) — `predict(view, action)` with the Mac's rules (CS7 `set`, Retake,
    `move_photo` via `arrange.ts::applyDrop`, `classify_to`, delete, the composition saves; `settleCurrent` = CS1
    `resolve` + the counts; `taken` = a photo or `incoming`; `nextUntaken` = CS4 `next_untaken`), each branch citing its
    rule; checked against the Mac by `__tests__/fixtures/prediction_cases.json` (PL3, written by the suite).
  - **The send queue (CR13 PL4, PL5; `PhoneApp.tsx`).** `act(action)` refuses at once what the prediction refuses on
    the view shown (notice), else `pending-add`. An effect sends the first unanswered action when nothing is in flight:
    predicted again on the view without it (refused → dropped unsent, notice), then `post` with the request id
    `<page>-<n>` (`page` 8 base-36 characters from `Math.random()` at load) through `SessionSync.act`. Ends: answered →
    `pending-answered`; refused (`ApiError`) → `pending-drop` (or `-drop-session` for `session_changed`), notice, one
    read; no HTTP answer (a rejected fetch) → `pending-unsent`, sent again with the same id 1 s later while
    `PhoneSocket.open`, or at the next socket open once `hello.boot` is the same; 8 s (`DRAG.pendingMs`) after the
    first send without an answer → dropped, one read, no notice; another `boot` at a socket open →
    `pending-drop-unanswered`. While anything is pending nothing lifts (`Dock` `pending`); swipes and taps stay.
  - **The shutter lane (CR15 SF5, SF6, PL2/PL4/PL5 (b)/SY3 (4) v9; `PhoneApp.tsx` `onCapture`, `sendCapture`).** A
    capture is **sent at once when made**, outside the one-at-a-time queue (the queue skips `capture` actions; the
    others keep their order among themselves): `onCapture` names `shot` = the current shot of the view shown (the
    pending actions applied; `{container_id: null}` for Free), `tapped_at` = the press + `PhoneSocket.clockOffset()`
    (CK2; `null` before the first `clock` answer) and `pressed_at`; `capture-add` (reducer) drops the **unsent** shot
    choices (`current` actions) before it (the capture carries the choice), then `sendCapture` posts it at once with
    `wait_ms` = the request's start − the press. Its answer `{capture_id, rev}` starts no read (`SessionSync.act` with
    `sessionless`: only `wanted > shown` reads); it ends on the `capture` message as before. No HTTP answer → it waits
    beside the queue (`captureWaiting`) and goes again with its id 1 s later while the socket is open, or at the next
    open. A `shot_filled` refusal of a shot choice whose shot a pending capture names is dropped without its notice.
    `predict` binds a capture to `action.shot` when given (a container not among the shots → none), else the current
    shot (case 28 `capture_named_shot` of the case file).
  - **Reframe on a quick picture (CR16 QF7; `Dock.tsx` `onReframeQuick`, `state.ts::framedQuick`, `PhoneApp.tsx`
    `reframeQuick`).** A tap on a waiting tile whose `QuickRef` (the Mac's, not the phone's `{local}`) has a
    `composition` opens `ReframeEditor` on a stand-in image (`photo_id` −exposure, the `QuickRef`'s composition and
    revision) with `src` = the quick route's URL; the editor keeps it while open, also when the photo arrives. Done makes
    the pending action `compose_quick {exposure_id, revision, values}` (Reset then Done: `compose_quick_reset`), posted
    to the exposure routes whatever the prediction aimed at. `predict`: the image whose `exposure_id` is that exposure
    takes the values as a photo save (same values → nothing; revision + 1); else the `QuickRef` with that exposure takes
    them (revision + 1); else `not_found` (cases 29 `compose_quick`, 30 `compose_quick_reset`).
  - **The shutter (CR14 QP7).** `onCapture` makes a `capture` pending action: `predict` binds the current shot (it
    becomes `incoming`, CS5) and moves the current shot as `advance_after_binding` does; in Free one more waiting tile
    (Condition, or the end of Main untemplated) and the first shot not taken. Its `local` is an object URL of
    `LiveCanvasHandle.lastFrame()` (the JPEG of the last frame drawn, kept until the next) when `liveShown` and that
    frame is at most `QUICK_LOCAL_MS` (1 000 ms, `state.ts`) old. Its HTTP answer `{capture_id}` does not end it
    (`pending-accepted` sets `awaiting`; the queue skips it); the socket's `capture` message does: `exposed` → answered
    at its `rev`, `failed` → dropped with "The camera did not take the picture" and one read; else the 8 s bound (the
    same notice, one read). **CR19 AX2:** before its `exposed` report (`answered_rev === null`) `shownOf` folds a
    capture with `taking(view, action)`, not `predict`: the named shot (among the shots, no photo) gets the phone-only
    `taking: true` with the local picture and stays current; in Free (or a named shot not among the shots or holding a
    photo) one more waiting tile; the current shot moves on only once `exposed` came. `taken` ignores `taking`;
    `isWaiting` = no photo and (`incoming` or `taking`). `predict` and the case file are unchanged. The dock's waiting
    tiles show `shot.quick` / `incoming_quick` (the Mac's `QuickRef` via `quickUrl`, or the phone's `{local}`) in a
    `WaitingImage` (`PhotoImage.tsx`) under `.ph-photo-wait[data-over]`; the same `<img>` keeps the phone's frame until
    the Mac's picture has loaded, then revokes the object URL. `PhotoImage` keeps the sweep over a photo whose
    `PhoneImage.quick` is true, and after it until the next picture has loaded (QP8).
  - `sync.ts` (CR12 SY3) — `SessionSync`, the phone's reading rules on the Mac's revision (`rev`): a view is applied
    iff it has no `rev` or `rev ≥ shown` (`shown` = the `rev` on screen, forgotten at every socket open, so a relaunched
    Mac is never ignored); a `session` message with `rev ≤ shown` starts nothing, others raise `wanted` and start a read
    only when no read or action is in flight; after a read, one more iff `wanted > shown`; an action's answer
    (`sync.act`: `choose`, `retakeShot`, `saveFraming`, `drop`, `swipe`) offers its own `session` and reads only when the
    answer had none (an older Mac) or a message announced something newer (CR13: every action goes through it from the
    send queue). A refusal reads once (`sync.refresh`). So a
    burst of messages costs at most one more read and the phone's own actions cost none. The example picture's URL
    carries `&v=<example_version>` (`api.ts::exampleUrl`). The preview is held by photo id, so it follows a moved image.
  - `geometry.ts` — `viewportBox`, `isRotated` (> 1.2), `localPoint` (image-local coordinates in a rotated viewport),
    `tapToFrame` (undo the zoom about the crop's origin — CR7 FP4: the point at `frame_position` % of the viewport,
    `CENTRE` by default — then the cover crop → 0…1 of the full live frame for `POST
    /focus`), `ratioLabel`. `gestures.ts` — the design's thresholds as pure rules (`touchMode`, `lockProgress`,
    `overlayValue`, `isDoubleTap`; CR7 DT: `Stage`'s `up` treats every release without a slide mode as a tap, locked
    or not, and two taps with `isDoubleTap` are "basic" — overlay `DEFAULT_OVERLAY`, `HAPTIC.unlock`, and while locked
    the unlock; a slide forgets the last tap; only a single locked tap focuses after `TAP_FOCUS_MS`), the dock's tap rule (`DOCK`: a touch within 8 px is a tap, the nearest tile within
    32 px; LV6 removed `tileScale` and the hold gestures) and the haptic patterns (`HAPTIC`, `buzz`).
  - `arrange.ts` (LV8; §5 PH9) — the pure rules of sort and arrange: `swipeAction` (what a Preview swipe does, by
    subject and direction), `nextPhoto` (the photo shown after a swipe), `dropTarget` (the target under a lifted
    photo, from the tiles' **homes measured once at lift**, never from where sliding tiles are drawn), `applyDrop`
    (the arrangement the strips show while the Mac answers a drop), `arrangementKey` (which photo is where; a change
    cancels a drag, a new preview picture does not). The thresholds are `SWIPE` and `DRAG` in `gestures.ts`.
    `components/Dock.tsx` is both strips (`dock` on the live screen, `preview-strip` in the Preview) and runs the
    drag as one state machine (pressing → tap | scrolling | moved | lifted → dragging → drop or cancel) on pointer
    events with pointer capture; **no HTML5 drag and drop**. Every cancel cause reaches one function. The phone
    never decides a placement.
  - **One visual step per move (LV9; §5 PH9.5a, book 10J LV-D21 (2); CR13 replaced the pending chain by the pending
    layer above).** *Tiles follow their photos:*
    `state.ts::dockTiles` keys a tile `p<photo_id>` wherever its photo stands (a template shot included), an empty
    shot `s<container_id>`, the Free shot `free`, a waiting tile `w<group><n>`, and `Dock` renders one **flat** keyed
    list, so React moves a moved photo's element and its `<img>`; nothing is drawn anew or fetched again. *The
    pending chain* lives in `PhoneApp` (it outlives the Preview; `Chain`, `ask` / `answered` / `refusedAhead`): a
    drop **or a swipe** is shown in both strips at once as `applyDrop` of what the strips show (a swipe's Deny is the
    kind `remove`, Main / Condition are `to_main` / `to_condition`), several stack, and the Preview's next photo is
    `nextPhoto` of that arrangement. The chain ends exactly four ways, each back to the Mac's last view: every
    request answered and a view with `rev` ≥ the last answer's `rev` applied (that answer's own session counts; CR12;
    from an older Mac without `rev`, a session read started after the **last** answer returned); a refusal (toast by code,
    re-read); a request without an answer 8 s after it was sent (re-read, no toast; a successful answer stops its
    own bound); the read after the last answer not back in 8 s. While anything is pending nothing lifts; swipes stay
    allowed. The Preview's subject is still resolved from the Mac's view. *The lift home:* while a template shot's
    photo is lifted, `Dock` draws that shot as when empty (grey template picture, number) at the tile's measured
    place (`data-testid="lift-home"`, last child of the row, no `data-dock-k`); extras and Condition images leave
    the gap. Tests read the strip's frames with `helpers.ts::stripFrames` (a blink is an extra frame).
  - `components/` — `Stage` (the image viewport, its layers and one-finger gestures; `ImageFrame` sizes it from the
    stage and the shot's ratio and is reused by `Preview`; CR5 NH1: no hint row — `state.ts::hintText` is gone — and
    the camera notice `data-testid="camera-notice"`, absolutely placed over the picture, is rendered only while
    `cameraNotice(state)` is non-null; **CR7 SV:** with `simple` (the phone setting `simpleView`, `state.ts`
    `SIMPLE_VIEW_KEY` = `psm.phone.simpleView`, `"on"`/`"off"`, read by `readSimpleView`, chosen in `ItemDrawer`'s
    `simple-view-row`) it leaves out the exposure label, the split pills, the top row (mode pill, AF chip), the
    template layer's name label (`TemplateLayer` `labelled`), shows the reticle only while `!focus.confirmed`, and
    gives `OverlayBar` `label={null}` (text `"<n>%"`); `Preview`'s `simple` drops the hold's `preview-pill` and the
    bar's word), `LiveCanvas` (the JPEG drawn as it arrived with
    `createImageBitmap`; always mounted, shown by opacity only once a frame of the current `gen` is drawn),
    `TemplateLayer` (the example `<img>`, `filter: grayscale(1)`: display only, H3; CR7 FP4: it and `LiveCanvas` take
    `origin` = `geometry.ts::cropOrigin(shot.frame_position)` as `transform-origin` beside `scale(zoomScale(zoom))`), `LockControl`, `OverlayBar`,
    `ControlBar`, `Dock`, `Preview` (LV8: the swipe's state machine; LV9, §5 PH10: only the photo, the strip, ⋯ and ×, its root named by the kicker, no gesture while the photo drawer is open), `PhotoDrawer` (LV9: the photo's kicker, title, ratio chip (CR5 removed the hold hint) and the actions column — Retake now, LV10 adds Reframe), `ConfirmSheet` (LV8), `ItemDrawer`, `PropertiesPage`, `Toast`, `ConnectingOverlay` (LV9 removed `MoveDrawer`),
    `FullscreenButton`. `phone.css` holds the design tokens as CSS variables; values that change with state are
    inline styles. IBM Plex Mono is bundled (`@fontsource/ibm-plex-mono`, latin 400/500), never fetched at runtime.
  - **The image rule (LV6; §5 PH6a, finding F7).** Every photo preview on the phone is drawn by
    `components/PhotoImage.tsx` (dock, Preview), never by a bare `<img>`: it asks for
    `photos/<id>/preview?pair=…&v=<preview>` (`api.ts::previewUrl`; LV9, PH7 v1.3: the composition `revision` is
    **not** in the URL and not in `PhotoImage`'s key, so a revision raised by a container's presets never refetches
    an unchanged picture) only while the session view's
    `preview` token is a string; while it is null, or after a load error, it shows a grey placeholder (`.ph-photo-wait`;
    "Preparing preview…" in the Preview) with a light sweep (`ph-photo-sweep` in `phone.css`, off under
    `prefers-reduced-motion: reduce`; it takes no pointer events). **CR6 SW2:** the placeholder (without text) also
    covers the picture while it downloads, until the `<img>`'s `load` for the current preview and attempt (plain and
    composed path alike); a later preview of a photo that already loaded in that `PhotoImage` instance shows none (the
    old picture stays until the new one loads). **SW3 look:** base `var(--ph-divider)` (#cfcfcc, luminance ≈ 0.62), a
    full-white `linear-gradient` band, 1.4 s ease-in-out, `infinite`; only the two rules `.ph-photo-wait` and
    `::before`. A failed load is asked again three times, 2 s apart (`&try=<n>`, which the
    Mac ignores), then the placeholder is `data-gave-up` (plain grey, no sweep; LV9); a new `preview` starts over.
    The same placeholder is the waiting look of a photo on its way (LV9·U2: `state.ts::isWaiting`, the shot's
    `incoming` and the group tiles of `incoming {extras, condition}`): such a tile is outside taps, lifts, homes,
    drop targets and `arrangementKey`.
  - **Two fingers and the composition on the phone (LV10; master_plan_live §5 PH11, PH12).** `pinch.ts` is the one
    two-finger module: `track` (the finger tracker `idle → one → two`; a third finger is ignored, a cancel ends
    everything, a lifted finger leaves the other going on from where it is), `twoFinger` (scale, signed rotation,
    start and current midpoints), and the Preview's zoom maths (`pinchView`, `clampPan`, `settleZoom`; `ZOOM` in
    `gestures.ts`). `components/Preview.tsx` keeps one `Gesture` per touch sequence (the viewport's rectangle is
    measured once, at the first finger; the zoom layer `.ph-zoom` inside it is never measured) and adds `panning`
    and `waiting` to PH9.1's one-finger phases. `PhotoImage` draws an image that has a `composition` with the Mac's
    `composedLayout` (`.ph-composed*` in `phone.css`), and `state.ts::previewRatio` takes the Preview's shape from it.
    **The reframe editor** (`components/ReframeEditor.tsx`, opened from the photo drawer, state in `PhoneApp`'s
    `reframing`) reuses the Mac's pure composition modules — `features/compose/{geometry, refit, overlays, composed}.ts`
    and the constants of `useComposePrefs.ts` — and copies none of them; `reframe.ts` adds only the bounded moves
    (`panWithin`, `zoomWithin`, `rotateWithin`, `straightenFromTwist`, `resetValues`), each stopping where the Mac's own
    `validate` would refuse, on every move. Its values live in the editor until Done. Nothing in `src/phone` imports
    `@/services/bindings` or `@tauri-apps/*` (type-only imports of `@/services/compositions` are fine).
  - Capture feedback: flash and haptic at the tap; the toast waits for the socket's `capture exposed` for that
    capture id and then for the session re-read that shows a new photo (its place decides the text).
  - Tests: `src/phone/__tests__/lv3_*.test.ts(x)` and `lv6_*.test.tsx` render `PhoneApp` against `helpers.ts`'s fake Mac (a `fetch` and a
    `WebSocket` the test plays), so the request bodies and demand messages asserted are the real ones; the helper also
    supplies what jsdom lacks (pointer events with coordinates, `vibrate`, Fullscreen, `createImageBitmap`, a canvas
    drawer spy, a layout for the stage, viewport and dock).

## Measuring tape (MT1)

**REEKON adapter (MT5).** `measuring/reekon/` holds the T1M adapter behind `TapePort`: `decode.rs` (Comm bytes → item / ignored / malformed), `advert.rs` (scan result → `TapeCandidate`, keyboard mode, firmware text), `link.rs` (`BleLink`, our seam over btleplug 0.13.5, and `BtleplugLink`), `adapter.rs` (`ReekonTape`: the connect sequence, notifications, Bluetooth state, battery). `measuring/reconnect.rs` is the pure reconnect policy (fast phase, 5 attempts, slow scans) the adapter feeds with `clock.mono()`. Port commands are queued under their own lock and applied by `step()`, so a 10 s connect never blocks a command; production runs `step()` every 50 ms on a worker thread whose current-thread tokio runtime also drives btleplug's spawned tasks between steps (`ReekonTape::started` / `new`); tests step `ReekonTape::manual` on `ScriptedLink` (`testkit/src/fake_ble.rs`). The Bluetooth link (and so the macOS prompt) is made only when a tape is chosen or Settings › Tape scans. Production subscribes and emits Connected directly, with no memory sync window. The explicit memory-request mode still emits `SyncRequested`, so the service's stored-reading guard stays available. `run()` binds the port through `measuring::bind_port(port_kind(...), btleplug_factory(), clock)`: the development tape in a debug build with `PSM_DEV_TAPE=1`, else the REEKON adapter. `psm-tape-check` (`src/bin/psm_tape_check.rs`, formatting and arguments in `reekon/check.rs`) runs the same adapter and `TapeService` for the owner's hardware probes; `build.rs` embeds `tape_check_Info.plist` into that binary only.

**The tape attends while a run is open (UCg, 10I §Corrections 14–15, master plan uc_review §5 AT/AW).**
`MeasuringRuntime::follow_runs` runs after every action (inside `with_ctx`) and `wake`: when "a run is open"
(`MeasuringService::run_id().is_some()`) differs from what it last told the port, it calls `TapePort::attend(open)` and
holds / releases its own idle-sleep assertion ("Measuring with the tape"; `set_sleep_inhibitor` is the test seam, `manual`
binds a no-op inhibitor, `start` binds `psm_infra::sleep::IokitSleepInhibitor`; logs `measuring.sleep hold|release`). A
rearm (one run closes and the next opens in one action) calls nothing. `DevTape`/`NoTape` ignore `attend`; `FakeTape`
records `TapeCall::Attend`. In `ReekonTape`, `Command::Attend(on)` sets `ReconnectPolicy::set_attending` (the flag
survives `stop()`); with a chosen tape not connected, not stopped, not already attending and not in a fast phase still
searching, it first does Retry's re-read (`BleLink::power`, then `forget`, `target` cleared). While attending
`on_reconnect`/`on_disconnect` enter the policy's **attend phase**: `PolicyAction::Retrieve` first (the adapter calls
`BleLink::retrieve_connected([SYNC])`, btleplug's `retrieve_peripherals` with a services selector; the first returned
peer not ignored becomes the target as a sighting, matched by the Serial Number check), `Status(Searching)`, a continuous
scan; failed attempts retry after `ATTEND_RETRY_MS` (1, 2, 4, 8 s) then every `ATTEND_RETRY_EVERY_MS` (8 s); never
away / not_found / connect_failed. `set_attending(false)` → the slow phase anchored at that instant. Every link call of
the connect sequence, every `disconnect` (and scan, retrieve, power, forget) is bounded by `STEP_TIMEOUT_MS` (10 s,
`tokio::time::timeout`; elapsed → `LinkError::TimedOut`, log `tape.step_timeout step=<name>`); tests shorten it with
`ReekonTape::set_step_timeout_ms`. Retry and a `PoweredOn` after `PoweredOff` call `power()` first (its answer replaces
the last event) and `forget()` (`clear_peripherals`) unless a peer is connected. `ScriptedLink` scripts `retrieved`,
`power` and `hang` (a call that never completes).

**Phone API (MT3).** `phone/measuring.rs` serves paired GETs of the full measuring snapshot and tape state, action routes that call the same `MeasuringRuntime` methods as the Mac, and the run's view drawings (MTC1: one read per run, the files by view; the old per-line drawing and lines reads are gone). Action answers nest the snapshot under `measuring` because the phone action wrapper adds the session feed's own `rev` at the top level. `phone/ws.rs` forwards full `measuring` and `tape` events. The server holds one measuring runtime across App rebuilds; open socket counts feed the run's 60 second per pairing grace deadline. The phone page itself is MT4.

`TapePort` receives status, candidate, sync, battery and measurement events. `TapeService` owns duplicate memory and the sync window, and produces live or stored readings. `MeasuringRuntime` lives outside `App`, so its run survives an `App` rebuild. Each action resolves the current `AppHandles`; its observer only queues session events for the next pump. The runtime's pump handles tape and session events, and wake closes deadlines and reapplies Health after a rebuild. `MeasuringService` owns the run's page, position, notices and revisioned whole snapshot. Tauri emits whole `measuring_changed`, `tape_changed` and `tape_candidates_changed` payloads; the window bridge keeps the highest measuring revision.

A list count with no valid count field comes from the answer held for that field in the open run (it survives the field leaving the list and coming back), then the stored list length when it has entries (10I §Corrections 4). The current step freezes its count for that visit.

**Steps by field, the set chosen again (DS11, 10I MC-MT17, MC-MT18).** A step **is its attribute key**: `Position`,
`last_write`, the kept count answers and `choose` / `type` / `count` (Mac commands, phone routes, `RunAction`) all name
the key; `StepView.index` is display only. `mechanisms::measuring::measuring_fields` gives one step per writable field of
the Original and every set's additions, `ordered_steps` puts the fields the sets' conditions read (or whose count field
they read) first, in guide order, then the rest; a condition field the set in use leaves out keeps its step, without a
drawing highlight. `MeasuringService::build` reads the guide, the sets and the set in use (`current_shot::template_of`,
the one resolver) from the stored values; `relist` runs it at the start of every action, reading and wake and again after
each write (`write`, `answer_count`, `start_over`), so `rule_id`, steps and position in one snapshot come from one
rebuild. `Run.built` / `Run.shown` are kept only to compare: `drawings_rev` rises once per handled input when the set, the
effective guide or the order changed (log `measuring.steps_changed`). A step that joins the list above the run's place is
marked `late` and visited after the steps ahead (`next_empty`); one skipped by hand is not. When a rebuild moves what
comes next, the run is held 500 ms (`steps_changed_until`): a press inside it writes nothing and gives the notice
`steps_changed`. A key that is not listed is refused `step_gone` (409 on the phone; also an old page's message with only a
number). `StepView.chooses_set` tells the screens that a value there may change the list. `KeptViews::item_changed` emits
the internal `AppEvent::ItemValuesChanged { item_id }` for every value written outside the run (the product form, an
accepted suggestion); the run's `Observer` queues it, `ResearchChanged` and `SessionChanged` (an undo), and the worker
rebuilds the list.

**New session's sequence (DS12, 10I MC-MT15, MC-MT16, MC-MT19, MC-MT20).** `session_actions::sequence` is the one
function behind the Mac's `session_sequence_begin(session_id, from)`, the phone's `POST /sessions/{id}/sequence {from}` and
its `POST /sessions/start`; `from` is `new_session` or `dimensions_to_take`, the answer `{page, measuring}` with `page` =
`properties` | `dimensions` | `session` (nothing to ask, no run). Its order: the session is made active; a linked item whose
type has set conditions or a guide (or that has no type yet) reads its shop values (`read_shop_first`; a read that fails or
times out leaves the stored values; other types read in the background); then `MeasuringRuntime::begin` →
`MeasuringService::begin` decides the page (`mechanisms::measuring::sequence_page`) and arms or joins the run under the run
lock. `dimensions_to_take` always opens Dimensions. A run already open for the item is joined where it stands.
`RunView.origin` (`new_session` | `tool`) only rises.
- **Properties** has one list, `session_actions::property_fields`: the type's rule keys that are not measuring fields
  (`MeasureRead::measuring_keys`), then the count fields of the guide in use. `fields`, `set_field` (phone),
  `properties::{fields, set}` and `needs_properties` all read it; `needs_properties` looks at the conditions only.
- **Required and blocking.** `required_keys` = the measuring fields the sets ask for, and every field that the Drawn at of
  an exported, sizable view of the guide in use names; `blocking` = those not filled whose step is available. "Filled" for a
  size is `drawing_size::size_filled` (one function with the illustrator). `StepView.required` also holds the guide's own
  mark; `StepView.blocks` is per step; `RunView.blocking` has the labels. `MeasuringService::done` refuses a `new_session`
  run while there are any (`Error::ValuesMissing { labels }`, `values_missing`, 409); a `tool` run never, and closing never.
  Next empty returns at the end to a step that blocks (its `late` mark then says the run returned to it).
- **Dimensions to take.** `MeasureRead::dimensions_to_take` gives the same labels without a run, for a session that is not
  published. It is derived at every build of the session view (`session_get`'s `dimensions_to_take`) and of the phone's feed
  (`kept::phone_view`), never stored. When a rebuilt session part has other ones than before, `KeptViews::offer_session`
  emits one `SessionChanged`, so both screens read again after a value written anywhere.
- **The Mac's screens (DS13).** The popup's last button is `lastButton(run.origin)` (`lib/measuring/words.ts`):
  **Open session** on a `new_session` run, **Done** otherwise. On Dimensions it is disabled while `run.blocking` is not
  empty (`new_session` only), its note `stillNeeded(run.blocking)`; a `values_missing` refusal (`refusedNames`,
  `features/measuring/runAction.ts`) keeps the popup and shows the refusal's labels until the next snapshot (state in
  `MeasuringPopup`). Properties ends in Open session (`measuringDone`) on a `new_session` run with `empty_count` 0 and no
  blocking, else Continue to measure. `StepView.required` shows "Required" on the row and the card.
  `features/workspace/DimensionsToTake.tsx` sits in the photo panel's header (`PhotoPanel.tsx`): it follows the kept
  `sessionView(s).dimensions_to_take` (no read of its own), shows while it is not empty, and calls
  `sessionSequenceBegin(s, 'dimensions_to_take')`, keeping the snapshot as above.
- **The phone's screens (DS14).** The same words (`lib/measuring/words.ts`) and the same rules on `PhoneDimensions` (last
  button `lastButton(run.origin)`, disabled with `stillNeeded(run.blocking)` on a `new_session` run, "Required" on the
  row and the card) and `PhoneProperties` (Open session = `done` on the run's lane when `new_session`, `empty_count` 0,
  no blocking). A `values_missing` refusal of `done` keeps the page and shows the names (the wire's `message`, read
  through `ApiError.text`) until the next snapshot (state in `PropertiesPage`'s `MeasuringPage`). ‹ on either page leaves
  the run (`measuring/leave`) and closes to the session's photos. `ItemDrawer`'s measuring row follows the feed's
  `dimensions_to_take`: while not empty it reads "Dimensions to take" (dot, `title` "Still needed: …") and posts
  `/sessions/{id}/sequence {from: dimensions_to_take}` (`sync.act`), whose answer opens the page like a start's.

**Opening page, the item's drawing, drawings refresh, run ids (UCf, 10I §Corrections 11–13).** Only arming reads the
page: `MeasureCtx.needs_properties` (was `has_properties`) is the closure `with_ctx` builds over
`measuring/properties.rs` `needs_properties(h, session)`: true when the item's type is blank or some key of
`session_actions::property_fields`' conditions (the set fields that are no measuring field, DS12; **not** the count fields) has a form
value that is not `psm_core::mechanisms::measuring::property_filled` (live, valid, not null/blank/`[]`; provenance and
confidence never matter); a read error opens Properties. Joining keeps the run's page. `AppHandles::measuring_drawings`
calls `IllustratorApi::list(session)` once and, per guide view in order, reads the view's illustration (a card with an
`illustration_id`, state not `removed`/`failed`) with `drawing_get` (the drawing layer as
`illustrations/render/<sha256>.webp`, its stem is the `sha`; each line's placed ends as fractions, a parts line folded to
one line from part 1's `a` to the last part's `b` when every part is placed, else unplaced); any `drawing_get` refusal or
no card → the view's example branch unchanged (views mix). The phone's `view_drawing` serves the view's current drawing
from `measuring_drawings` when the query `sha` matches it (one path for both sources), else 404 `not_found`.
`RunView.drawings_rev` is 0 at arming; the runtime's `Observer` also queues `IllustrationsChanged { session_id }`
(→ `MeasuringService::drawings_changed(Some(session))`, only the run of that session), `GuideExampleChanged` and
`AppEvent::GuideSaved { item_type }` (→ `drawings_changed(None)`); each bump emits one whole snapshot (log
`measuring.drawings_changed run=<id> rev=<n>`), no run → nothing. `GuideSaved` is raised by
`ResearchService::illustrator_guide_saved` (every Settings › Dimensions/Views save that tells the illustrator) and is
internal: the Tauri event match forwards nothing. The window keys the drawings
`qk.measuringDrawings(runId, ruleId, drawingsRev)` and the phone `pk.measuringDrawings(…)`, both with
`placeholderData: keepPreviousData` so the old drawing stays while the new key loads. `MeasuringService::new(seed_ms)`
seeds the first run id at `max(1, seed_ms) × 1000` like `rev` (+1 per run), so a restart never reuses an id or a kept
drawings key.

### The Mac measuring popup (MT2)

`features/measuring/MeasuringHost` is mounted once in `App` (inside every route's tree). It shows `MeasuringPopup` while the
window's kept snapshot (`qk.measuring()`) has a run whose `views.mac` is true, so **the popup follows the Mac view the
backend holds**: the tape button (`TapeButton`, in the product form's header and the Dimensions strip's heading) calls
`measuring_open`, × and Escape call `measuring_close`, Done calls `measuring_done`, and any close (session switch, the
phone's Done, an item change) empties `run` and hides it. Every action's answer is written through the bridge's
`measuringChanged`, so the screen keeps the **highest `rev`** whether the answer or the `measuring_changed` message comes
first. `App` calls `measuring_window_loaded` once per load of the window's script (`measuringWindowLoadedOnce`, safe under
StrictMode). The popup draws only the snapshot: Properties (`measuring_properties`, its field writes answer the page,
`writeAnswer(qk.measuringProperties(s))`), then Dimensions (`DimensionsStep`: the list, the current `StepCard`, the
`CountQuestion` while `asking_count`, Done; a row of a step with `measured = false` that is not current shows "Not
measured" with a warning dot, MTC2), the drawing (`StepDrawing`, MTC2: the **view's example drawing** from the run's one
read `measuring_drawings_get` → `qk.measuringDrawings(runId, ruleId, drawingsRev)` (UCf: the item's own drawing per view, else the example), every file preloaded with `new Image()`, the previous
drawing kept until the next has loaded; all the view's placed lines drawn over it as SVG, the current one highlighted
with its value; a step with no line and Done show the first view's drawing whole; a view with no ready example says
"No drawing for this view yet — make one in Settings › Views"; zoomed with `lib/measuring/zoom.ts` `zoomToLine`, the
design's context box, shared with the phone), the ⋯ menu (`TapeMenu`, `qk.tape()`; on Dimensions "Start over…", a
confirm, then `measuring_start_over`: `MeasuringService::start_over` clears every dimension listed at that moment and their
kept count answers (a field the set in use hides keeps its value, DS11) as one "Start over" history step through `AttributesService::clear_values`, the run on its first
step; the phone's route is `POST /measuring/start_over`). Keep as guide is gone from the dimension cards (MTC2, 10I
§Corrections 1); kept reference drawings stay in the database. `lib/measuring/typing.ts` types `last_write` in at 60 ms
a digit once per `rev`, shared by the card and the drawing's line; `useNotice` shows each `notice.id` once for 1.6 s where
the value would be. `lib/measuring/words.ts` holds the screens' words (MT4's phone page reuses `lib/measuring/`).
Settings › Tape (`features/settings/TapePage`, category `tape` after Dimensions) scans only while shown (`tape_scan`);
Settings › Dimensions › Measurements shows a list measurement's **Count field** (`dimension_guide_count_field_set`, or
the set's `dimension_guide_set_count_field_set`), offering the type's whole-number form fields (`template_rule_fields`).

### The phone's measuring page (MT4)
MTC1 gives the measuring run a separate `measuring_drawings_get` read on the Mac and
`GET /measuring/drawings` on the phone. It returns each guide view in order, its ready example
PNG and the lines placed on that example for the run's guide set. The phone loads the PNG through
`GET /measuring/view_drawing` with its sha for immutable caching. Step snapshots name the view and
line to highlight and carry `measured` from the same rule as the run's empty count. The old
per-step `/measuring/drawing` and `/measuring/lines` routes are retired; MTC2/MTC3 update the screens.

`phone/components/PropertiesPage.tsx` is the item drawer's **Fill item properties** page. When the Mac's `hello.features`
has `measuring` it is the measuring page (`MeasuringPage`); an older Mac gets the empty LV-D17 container. At open it
attaches this phone's view (`POST /measuring/open`, with an `X-PSM-Request` id) and shows only the run that answer names;
it **follows the snapshot**: when the kept snapshot no longer holds that run it closes, to the session's photos after
`closed.why = done`, else to the item drawer (`PhoneApp`'s `closeMeasuring`). Back on Properties sends `leave` and closes at
once. The phone's client keeps the run under `['measuring']` (`phone/query.ts` `keepMeasuring`: the **highest `rev`**
wins, whether a socket `measuring` message, a `GET /measuring` or an action's nested `measuring` answer comes first), the
tape under `['tape']` (`keepTape`, whole state) and Properties under `['measuring','properties',s]` (read at each page open,
re-read on a `session` message for `s`; a write is shown at once and replaced by its `properties` answer). `PhoneApp`
counts socket opens (`socketOpens`); the page reads `GET /measuring` and `GET /tape` at open and at each reopen. Parts
under `components/measuring/`: `PhoneProperties` (fields by kind, full width; "cm" on a decimal field the run's steps
measure), `PhoneDimensions` (the list, Done and its note), `PhoneCard` (the value types in with `lib/measuring/typing.ts`;
tapping it opens an `inputmode="decimal"` field, Enter sends `type`; the count question sends 800 ms after the last
− / +), `PhoneDrawing` (MTC3 moves its image and line read to the MTC1 example drawing routes) and `TapeDrawer`. The
measuring actions are sent directly with their own request ids (not on the shooting send queue); a refusal is a toast,
`run_changed` reads the snapshot again, `invalid_number` shows in the card's notice slot (`useNotice`, shared with the Mac).

**Measuring tidy-up after MTC3 (orchestrator, 2026-12-12).** The run's lane (`lib/measuring/useRunLane.ts`) sends its
actions one after the other (at once when nothing waits for an answer), so a typed value and the row tapped right after
it reach the Mac in that order; the "Not measured" mark shows only on rows already passed and, at Done, on every empty
row (`passedRow`, `lib/measuring/words.ts`); a missing or damaged example file leaves only its own view without a drawing
(`png_size`, unplaced lines) and a frame with no drawing at all says so.

Research export (`crates/research/src/export.rs`) writes each item run under `<item id>-<folder key>/run-<id>/`, a setup run with no item under `setup/run-<id>/`, and a run whose item row is gone under `<item id>/run-<id>/`. The zip keeps these folders; `psm-research-tool` walks `run.json` files at either depth.
