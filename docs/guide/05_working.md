# 05 — Working: run, test, debug, ship, pipeline, keep the guide current

Exact commands come from master plan §7.2 and `docs/process/flow.md` §4A; this file repeats the
current form and adds the practical recipes. Repo root unless noted. Node 22 / npm 10 (master plan
§7.1: a Homebrew Node 23 in `apps/desktop` broke `npm install`; prefix the Node 22 bin dir if needed).

## Run the app in development
```
cd apps/desktop && npm ci                       # once
cd apps/desktop && npm run tauri -- dev         # Vite on :1420 inside the Tauri window
PSM_DATA_DIR=/tmp/psm-dev npm run tauri -- dev  # scratch data dir (from apps/desktop)
```
First run: `build.rs` builds the stub camera sidecar (needs CMake and Apple clang). Without a support
package installed the camera goes through Capture One; Settings → Camera installs Sony support from
a zip. The Capture One document defaults to `<home>/Pictures/Session Manager` and is created by the
app. Hash routes: `#/`, `#/session/<id>`, `#/health`, `#/settings`.

Research in the dev app: connect a shop, enter the two keys in Settings → Research (they go to the
Keychain), tick fields under "Fields research fills" (empty on a fresh install: research does nothing
until then), then press "Arranged — next" in a session with a Main photo. Runs spend real money up
to the Settings → Research cost limits. The research narratives' try-outs use a scratch folder,
`PSM_DATA_DIR=$HOME/psm-research-dev npm run tauri -- dev`. That was a **rule only until research
was merged into `main`** (research master plan §3 "Scratch data only"; merged 2026-11-15, PR #1), so
it is no longer required; its reason still holds for any build made *before* the merge: such a build
does not know the publish step `held` or the research columns, so never point it at a data dir a
research build has written. A scratch folder stays the sensible choice for try-outs.

Phone in the dev app (LV2, LV3): `cd apps/desktop && npm run build` once (the server serves `apps/desktop/dist`, or
`PSM_PHONE_WEB=<dir>`; rebuild after changing anything under `src/phone/`), then run the app; Settings → Phone shows
"Phone server on port 8686". **Pair a phone**, scan the QR code with the phone (same Wi-Fi): the Shoot Companion
opens on the active session (with no session open it says "Open a session in Session Manager to start shooting.").
iPhone: Share → Add to Home Screen, then open it from the home screen; Android: tap **Full screen**. If the phone
cannot resolve the `.local` name, use **Show the address instead**. Remove the pairing: the phone says it was
removed. To look at the phone page without a phone, `npm run dev` and open `http://localhost:1420/phone.html` in a
phone-sized browser window (it shows the pairing text: the dev server is not the Mac's phone server; for the full app
open `http://localhost:8686/phone/?pair=<token>` from a pairing link while the app runs). Phone tests:
`npx vitest run src/phone` (from `apps/desktop`); server rows `cargo test -p psm-testkit --test suite -- lv2_phone_http::
lv2_phone_ws:: lv3_server_carry::`. Log lines: `phone.server listening port=… addresses=…`, `phone.request route=… status=… pairing=… ms=… request=… repeat=… view=…` (CR12: `ms` the handler's time; a slow `GET /session` shows here; CR13: `request` the action's `X-PSM-Request` id or `-`, `repeat=true` = a resend the Mac answered from memory without acting again; CR15 SA2: `view=built` the answer built the session view, `cached` it reused the view of the same revision, `-` no view: a capture, a refusal, a picture), `phone.view session= rev= ms= current_ms= build_ms= files_ms= photos=` (CR15 SA4: one per view built: total, the current shot's part, the store transaction (it includes waiting for the store), the file look-ups after it, how many Main + Condition photos; a large `ms` with a small `build_ms` + `files_ms` is time spent elsewhere),
`phone.viewer opened … via=` / `phone.viewer closed … reason= heard_ms_ago= life_ms= frames= bytes=`, `live.viewer …`
(every 10 s per phone), `live.link …`, `phone.client_stats …` (CR5, the table below), `current_shot.bound …`. `psm-desktop` builds only when `apps/desktop/dist/` exists
(`tauri.conf.json` bundles it as `phone-web/`).

## Tests, lint, typecheck (flow §4A; one cargo command at a time, never two, never piped into `head`)
| Purpose | Command |
|---|---|
| One phase's behaviour tests | `cargo test -p psm-testkit --test suite <stem>::` (e.g. `p66_approve_on_arrival_and_session_order::`); one test: `… <stem>::<test_name>` |
| One core mechanism | `cargo test -p psm-core <module>::tests` |
| One crate compiles | `cargo check -p <crate>` (also `--tests`) |
| Full Rust suite (the closing gate, once) | `cargo test --workspace` (≈ 8 min warm; 15–17 min right after a relink) |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` |
| Bindings | `cargo test -p psm-desktop export_bindings` (writes `apps/desktop/src/services/bindings.ts`) |
| Frontend | `cd apps/desktop && npm run typecheck` · `npm test` (vitest, ≈ 20 s) · one file: `npx vitest run src/features/<f>/__tests__/<file>` |
| Research rules (inline unit tests) | `cargo test -p psm-research --lib rules::<module>` (e.g. `rules::confidence`) |
| Research engine, one test file | `cargo test -p psm-research --test engine <stem>::` (stems = files in `crates/research/tests/engine/`, e.g. `chosen_fields::`, `stages::`, `resume::`) |
| Whole research crate | `cargo test -p psm-research` |
| Research tool crate | `cargo test -p psm-research-tool` (one file: `… <stem>::`, e.g. `u4_accept::`; stems in `crates/research-tool/tests/tool/`) |
| Research app seams | `cargo test -p psm-testkit --test suite research::<stem>::` (stems in `crates/testkit/tests/suite/research/`, e.g. `research::r11_arranged::`); harness `TestApp::with_research()` + `research_test_settings()`; W3 writer seams `research::w3_title::`, `research::w3_writer_wiring::` (the writer's default model `gpt-6.1-sol` needs a price for `FakeModel::ID` added to the research settings) |
| Research UI | `npx vitest run src/features/form/__tests__/r6_research_panel.test.tsx` · `src/features/settings/__tests__/r13_research_fills.test.tsx` · `src/features/publish/__tests__/r6_research_publish.test.tsx` (from `apps/desktop`) |
| Research-only lint | `cargo clippy -p psm-research --all-targets -- -D warnings` (same with `-p psm-research-tool`) · `cargo check --workspace` |
| Apple engine (NE3; master plan native §7.4) | `cargo test -p psm-apple-engine` runs class A only (pure mappings, identity); `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine` adds class B (Core Image and Vision on drawn images); with `PSM_TEST_RAW=<a RAW outside the repo>` also class C (decode, sizes, repeat renders, mask repeat). An unset gate prints `skipped: …` and passes. Nothing in the app suite depends on these |
| Apple engine on a real RAW | `cargo run -p psm-apple-engine --example develop_check -- <RAW> <out dir> [--full]`: prints the identity, the RAW's facts and each step's milliseconds; writes `preview.jpg`, `mask.png` (and `full.jpg`) |
| Sidecar (C++) | `tools/sidecar/build.sh --stub --test` (ctest; build dir `target/camera-sidecar/stub`) |
| Timings of a runner session | `tools/pipeline/timeline.sh <.pipeline/runs/…log>` |
"Green" for a phase (flow §5 B4) = suite, clippy, fmt, typecheck, `npm test` all exit 0.
Test naming: `c<criterion><row>_<slug>` per criterion row; harness `psm_testkit::TestApp` (fakes for
Capture One, commerce, secrets, processes, sleep, direct camera; `ManualClock`, `tick(ms)`). The
suite never needs the camera, Capture One, Shopify or the network.
Research (flow §10; research master plan §7.2): a change inside `crates/research` or the tool crate
only runs that crate's tests, its lint and `cargo check --workspace`, **not** the app suite; a change
to app files runs the touched `research::` / `p…::` stems and the full gate once at the end. Research
tests are named after their criterion row (`a27_c3a_<slug>`); no research test reaches a provider
(engine: `psm_research::fakes`; tool: the `Stub` HTTP seam in `tests/tool/main.rs`).

**Local Manager (MG1·U4):** `tools/manager_local/run.sh up` starts an isolated Manager on `http://127.0.0.1:8765` (wake stub on `:8766`) from Manager's own simulator machinery, seeded with `PSMT-01…05` and the photographers `psm-test`, `psm-test-2`; `run.sh key` copies its key to the clipboard, `run.sh read [SKU…]` prints Manager's own records, `run.sh sleep` stops its server (the stub then answers `SLEEPING`), `run.sh check` runs its self-check. Ctrl-C stops it and drops its database. Needs Manager's Docker Postgres and Redis up. See `tools/manager_local/README.md`.

**Manager live check (MG9):** `tools/manager_local/run.sh live` starts an isolated local Manager on free loopback ports, drives the scripted day through the real Manager adapter with fake capture and shop, reads Manager's booked time and step states, then stops it and drops its database. It writes one PASS/FAIL line per check to `docs/intention/evidence/manager_live_check.md`. The run refuses a non-loopback Manager host. It needs Manager's local Postgres and Redis, and access to `~/.psm-local-manager` for the local test key and state file.

## Where the logs are and what the key lines mean
Log file: `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<yyyy-mm-dd>.log`
(or `<PSM_DATA_DIR>/logs/`). Secrets are redacted. Useful greps:
| Line | Meaning |
|---|---|
| `work.call <route> kind=<user\|background> status=<code\|asleep\|net> ms=<n>` (`psm::work`, MG1) | one Manager API call ended; `route` is the path template (never ids, the query or a body). `status=asleep` = 502/503/504, a time-out or no connection; `401` = the key was refused |
| `settings.saved blocks=<sorted keys> outcome=saved\|refused code=<code>` (`psm::settings`, UCn) | One settings save finished or was refused; the log names the changed top-level blocks and an error code, never a setting value. |
| `work.settings saved enabled=<bool> photographers=<n>` · `work.key set` · `work.key cleared` (`psm::work`, MG1) | Settings → Manager was saved, or its key was stored / removed (the key itself never appears) |
| `store.slow at=<file>:<line> scope=<label> thread=<name> wait_ms=<n> work_ms=<n>` (`psm::store`) | A store connection acquisition waited or held the one connection for at least 50 ms. `at` names its caller. With `scope=job_claim` (CR32 DB5): a job worker's claim of its next job **worked** 5 ms or more (`timing::scope_slow`; its wait keeps 50 ms) — the jobs table has grown or lost its index (`cr32_query_plans`). |
| `db.size jobs=<n> photos=<n>` (`psm::store`, CR32 DB4) | The housekeeping pass's start (first after `kept.ready`, then daily): the rows of the jobs and photos tables before the clearing. |
| `db.cleared jobs=<n> capture_events=<n> ms=<n>` (`psm::store`, CR32 DB4) | What the pass removed (finished/failed jobs and hook-log rows older than two weeks, minus the kept ones) and how long the clearing took, in batches of 500 rows. |
| `db.housekeeping_failed error=<text>` (`psm::store`, warn) | A step of the pass failed (or its thread did not start); the next pass is a day later. |
| `store.held_across step=<kind> scope=<label> thread=<name>` (`psm::store`) | A slow provider call began while this thread held the store connection. The `step` names Capture One, camera, shop, Pricing or research; this site needs a transaction split. |
| `view.read kind=<kind> id=<id> from=store\|kept ms=<n> wait_ms=<n> work_ms=<n> locks=<n>` (`psm::views`) | A read feeding a screen ended, including failed reads. `locks` counts connection acquisitions made by that read on its thread. `from=kept` means no store read. |
| `screen.shown screen=<screen> id=<id> ms=<n> from=read\|kept` (`psm::screens`) | A Mac or phone screen first showed its data. `from=kept` means its first data was remembered. The phone measurement ends at the route response. |
| `kept.ready sessions=<n> ms=<n>` (`psm::views`, CR28 KV2) | The kept views of every unpublished session (and the phone's first Sessions page) were built after start-up (or after a settings save rebuilt the App), `n` sessions in `ms`. Before it, reads are built from the store as before. **A screen is slow:** read its `screen.shown` (`from=kept` or `read`, `ms`), then the `view.read` lines just before it (`from=kept … locks=0` = no store; `from=store` with high `wait_ms` = it queued for the connection), then the `store.slow` / `store.held_across` lines around it (who held the connection, where, for how long). |
| `action.done kind=session_open\|session_leave\|session_finish\|session_start\|session_field_set subject=sessions request=<id>\|- ms=<n> outcome=ok\|refused:<code>[ repeat=true] by=mac\|phone` (`psm::instant`, CR23 SX7) | one session action ended, from the Mac (`by=mac`, `request=-`) or the phone (`by=phone`, its `X-PSM-Request` id; the phone's routes `GET /sessions`, `/sessions/search`, `/sessions/{id}/cover`, `POST /sessions/{id}/open`, `/session/leave`, `/session/finish`; CR24: `POST /sessions/start` → `session_start`, `POST /sessions/{id}/fields/{key}` → `session_field_set`, and the reads `GET /items/search`, `/items/search/shop`, `/items/new`, `/sessions/{id}/fields`). **The phone switched a session and the Mac did not follow:** find this line with `by=phone`. **A start from the phone made no item:** its `session_start` line ends `outcome=refused:sku_collision` (the SKU was taken meanwhile) or `refused:remote_item` |
| `action.done kind=<command> subject=session:<id> request=<id>\|- ms=<n> outcome=ok\|refused:<code>[ repeat=true]` (`psm::instant`, CR21 IA9) | one Mac instant command ended (`photos_classify`, `photos_delete`, `history_undo`, `history_redo`, `session_arrange_next`): `ms` is its time in the background from the command's start; `repeat=true` = a remembered id answered again without acting. **An action felt slow:** find its `action.done` line and read `ms` |
| `illustrator.shape_changed shape=<shape>` | the Exported shape setting changed; unpublished drawings are recomposed now, each with an `illustrator.redrawn … reason=shape calls=0` line |
| `illustrator.reshape_skipped illustration=<id> error=<e>` | a drawing could not be recomposed in the new shape, usually because its drawing file is missing; Redraw on its card draws it again |
| `guide.lines_switched sums=<n> views=<v>` (`psm::guide`, CR36 LA6) | once, at the first start of this version: parts totals became sum lines (`n` sum lines added, on `v` views); no line when there was nothing to switch |
| `view_setup.example view=<id> shot=<container> source=<style\|reference\|piece> state=<ready\|failed> calls=<n>` (VA3a) | a view's example drawing ended: made by the style and check calls (`source=style`, `calls` 2, or 1 when the style call failed) or reused free from the kept reference or a piece (`calls=0`). A refusal before any call (no key, day limit) writes `failed` with no line. |
| `view_setup.asked draft=<id> state=<proposed\|question\|unplaced> calls=<0\|1>` (VA4a; `calls` VA4b) | one setup turn ended; `calls=1` when its call was sent, `calls=0` when the turn ended before any call (no ready example drawing); a refusal at the start of a turn (no key, day limit, offline) has no line |
| `view_setup.confirmed view=<id> line=<id> rule=<rule> proposed=<bool> changed=<bool>` (VA4a) | a draft was accepted into the guide; `proposed` says the assistant last proposed it, `changed` says the confirmed measurement, sum, kind, placement or ends differed from that proposal (M-VA1) |
| `illustrator.example lines=<n> found=<k> illustration=<id>` (VA5a, M-VA2) | the example call for this piece ended; `found` counts lines whose returned ends were accepted on its outline |
| `view_setup.tried view=<id> drawings=<n> calls=<n>` (VA5a) | Try on completed for the selected piece drawings; `calls` counts example calls, and rule-only placement costs nothing |
| `illustrator.redrawn illustration=<id> reason=layout calls=0` (CR36 LA6) | a drawing of an unpublished session recomposed once in the new line layout (extension lines outside the piece, gap lines Across, sum lines), no AI call, approval kept; published sessions keep theirs |
| `illustrator.redrawn illustration=<id> reason=not_on_piece calls=0` / `reason=shown calls=0` (CR37 NV4) | Not on this piece left a line out of one piece's drawing, or Show it again put it back; recomposed with no AI call |
| `illustrator.skipped session=<id> reason=published` (`psm::illustrator`, E16, CR33 PD1) | a published session had a view ready and never drawn (or a changed line needing the model), and the app did not draw it on its own; press Draw or Redraw on the card to draw it. Once per session per app run (again after a settings save rebuilds the service) |
| `illustrator.listed session=<id> cards=<n> ms=<integer>` (`psm::illustrator`, IC4 DS4) | one read of a session's drawings (`illustrations_list`) and how long it took. **The drawings appear late:** find the session's lines and read `ms` (measured on fixtures: about 1 ms). The cut-out's choice is in the run's trace, step "Cut out the piece: kept the object inside the framing \| nearest the photo's centre \| you tapped (<n> seen)" or "…: no object inside the framing (<n> seen)"; since UCk a piece found by the second look on the framed area reads "Cut out the piece: kept the object inside the framing, found on the framed area (<n> seen)" and a failure of both looks "…: no object inside the framing (<n> seen), nor on the framed area (<m> seen)"; the log line `illustrator.stage run=<id> stage=cutout outcome=ok\|failed` is unchanged |
| `illustrator.second_look run=<id> photo=<id> outcome=found\|nothing seen=<n>` (`psm::illustrator`, UCk SL.5) | one line per second look of the cut-out on the framed area (only when the first look found nothing inside the framing). **"Could not find the piece in the photo":** no line = no second look ran (no framing, or the first look failed otherwise); `outcome=nothing seen=0` = the framed area held no object either; `outcome=found` = the piece came from the framed area (the run's cut-out output has `look: framed`) |
| `illustrator.failed run=<id> session=<id> reason=<plain words>` (`psm::illustrator`, UCa LF) | a drawing run ended with no drawing; `reason` is what the card says ("No AI key is set", "No AI credit left", "Offline", "The AI drawing failed: …"). With Settings › Illustrator's local drawing off (the default) nothing retries by itself: Redraw draws again |
| `illustrator.view_placed session=<id> view=<id> photo=<id> run=<id>` (`psm::illustrator`, UCl VW.3) | a view without a drawing whose photo already has an AI drawing in the session got a placing run (no new AI call); once per view and photo per app run. A view that still has no drawing after its run: look for the run's `illustrator.failed` / `illustrator.delivered` line |
| `illustrator.view_failed session=<id> view=<id> photo=<id> run=<id>` (`psm::illustrator`, UCl VW.2) | a view without a drawing (added after its photo's drawing failed) was given that failure at once; `run` is the failed run whose reason the card shows. Nothing retries it: Redraw (or Draw) on the card draws again |
| `illustrator.shot_chosen session=<id> view=<id> photo=<id>` (`psm::illustrator`, UCm SC.1) | the owner pressed **Use another shot** and picked a photo for a view; a run for it follows (`illustrator.queued`) or the action answered busy (`illustrator.queue_refused … reason=busy`; the choice stays and the view is placed after that run) |
| `illustrator.shot_followed session=<id> view=<id>` (`psm::illustrator`, UCm SC.3) | **Back to shot N**: the view's chosen shot was dropped; it follows its container again (a run for the container's photo is queued when the container holds one) |
| `illustrator.shot_dropped session=<id> view=<id> photo=<id> reason=deleted\|moved` (`psm::illustrator`, UCm SC.4) | a view's chosen photo was deleted or moved to another session; the scan dropped the choice and the view follows its container (its drawing goes out of date) |
| `illustrator.drawing run=<id> session=<id> drawing=<sha> size=<w>x<h> silhouette=<x0>,<y0>,<x1>,<y1> fill=<0.000> offset=<dx>,<dy> mask=<box>\|none crop=<x>,<y>,<w>,<h>\|none` (UCa DL) | one per delivered drawing (draw, correct, place): the stored PNG's size, its cleared silhouette's box, fill (silhouette ÷ canvas) and centre offset (fractions of the canvas, signed), the cut-out's box and the crop sent to the style call (`none` for a place run). **A drawing looks off-centre:** compare `offset` with the photo's `crop` |
| `illustrator.follow_up run=<id> session=<id> photo=<id> lines=<n>` (UCa FU) | a value arrived while run `<id>` was asking where its lines go (a measurement during placing); one more placing run was queued for the photo so those `n` lines are placed by themselves |
| `illustrator.measured run=<id> line=<id> kind=corrected\|completed model_px=<n> measured_px=<n>` (`psm::illustrator`, UCc MV) | a run moved a line's model points by its measured value: `corrected` = the model's pair was more than 8 % off the value × the view's scale (from a rule line with a value, e.g. Width by Extent), `completed` = one named end was found and the other placed at the measured length. **A line sits where the tape says but not where the AI put it:** this line says why. No line = no scale (no rule line with a value in the view) or human points |
| `illustrator.framed illustration=<id> calls=0` (`psm::illustrator`, UCe FR) | a drawing's framing was set or cleared (Frame in the large view): the drawing was recomposed once on the framed layer with no AI call; approval kept unless a line's end was cropped away (then it needs points) |
| `illustrator.stage run=<id> stage=backstop outcome=position\|fill` (`psm::illustrator`, UCc CS.2) | the drawing's silhouette was off the photo's crop by more than 10 % of the canvas (`position`) or its fill, in its own box at the photo box's shape (enclosed open spaces counted on both sides), is more than 1.5 times the other's (`fill`, UCo CP.2): the view needs a check with "The drawing's position or size differs from the photo"; no check call was made |
| `app.quit clean=<true\|false> ms=<n> left=<names\|->` (`psm::app`, CR18 QT2) | the app quit: whether every stop (`phone`, `camera`) finished within 4 s, how long it took, and which were still running (the process ended anyway). No line at all means the quit did not reach the exit hook (a crash or a force quit) |
| `app.quit forced after_ms=<n>` (`psm::app`, CR18 QT2) | the hard bound (6 s) ended the process while something was still running; the line is flushed before the end |
| `app.quit terminate signal` (`psm::app`, CR18 QT4) | a terminate signal (the installer's polite ask) started the quit, as ⌘Q would |
| `template.rule session= rule=<id>\|none reason=first\|changed` (`psm::templates`, CR8 RU5) | the property rule (a "set" on screen) in use for a session changed (`first` = the session had no rule recorded): the next shots follow it; placed photos keep their shot. Written once the change is saved (CR10): an action that fails writes none, and the next read logs the change |
| `item.shop_read item=<sku> outcome=read\|failed\|not_linked ms=<n> [reason=<code>]` (`psm::items`, CR17 SH1) | a shop product was picked in New session (or a linked item refreshed): its shop values were read into the item before the step showed; `failed` = the step showed what the Mac had (the pick itself went through) |
| `research.shop_read run=<id> outcome=read\|failed\|not_linked` (`psm::research`, CR17 SH4) | a research run read the item's shop values again before it started; `failed` = it started on the local values |
| `publish.timing item=<sku> masters_ms= outputs_ms= upload_ms= shopify_ms= total_ms= masters_reused=n/m` | one per finished publish item: wait for Capture One masters, the app's own render, upload, Shopify calls (P69) |
| `publish.seo item=<publish item id> written=<bool>` | the publish's search-texts step (W5): `written=false` when the shop already held the frozen texts (or none were frozen, then no line); `verified=false` added when the read-back differed |
| `capture_one.sync …` / `capture_one.variant_seen … after_ms=` | the app asked Capture One to look at the folder; how long until the variant existed (P65) |
| `preview render deferred … attempts=n next_s=` / `variant poll deferred` | Capture One not ready yet; retrying with backoff. A16: logged on attempt 1, 2, 4, 8…; a photo Capture One does not list is asked again after up to 10 minutes |
| `export failed` / `export stopped waiting for Capture One` | an export (or the export step of a publish) failed or gave up after the 10 min wait |
| `master asked for in advance` / `master prepared in advance` | background master preparation (P69) |
| `ftp.upload started|completed|filed|failed name=… reason=transfer|hash|delivery` (target `psm::camera`) | the FTP receiver's view of one camera upload |
| `arrival.photo_added file= folder= session= photo= source=capture|import filed_to_row_ms=` (target `psm::arrival`, A10) | a file became a photo; ms from the file's last write (≈ "filed") to the photo row. More than a few seconds means arrival waited |
| `arrival.preview_ready file= folder= session= photo= row_to_preview_ms=` (`psm::arrival`, A10) | the photo's first adjusted preview from Capture One; ms since its row. Long values: Capture One had no variant (wrong collection, busy) |
| `arrival.given_up reason=stability_timeout event_id=` (warn, `psm::arrival`, A10) | a seen file kept changing or stayed missing for 120 looks; it is not added (a launch scan may add it later) |
| `arrival.rescan reason=watcher_dropped_events` (`psm::arrival`, A10) | macOS dropped folder events; the capture folders were scanned instead |
| `capture_one.switch reason=open_session|leave_session|photo_arrived from= to= folder= ms= result=ok|error: …` (`psm::capture_one`, A10) | one Capture One collection switch (opening a session, back to the list, a photo arriving in another folder) and its outcome |
| `capture_one.switch_step reason= to= folder= step=ensure|bring_document_to_front|inspect_document|set_capture_folder|set_current_collection|collection_switched ms= result=` (`psm::capture_one`, A10) | each Capture One call of a switch; the failing step and its error text |
| `capture_one.switch_scripts reason= to= scripts=` (`psm::capture_one`, A20) | how many scripts one switch sent to Capture One (interactive lane); it should stay flat however many sessions exist (~9 once verified) |
| `capture_one.ensure checks=cached|full instance=` (`psm::capture_one`, A20) | whether this ensure skipped the recipe and hook checks (already verified for this Capture One process) or ran them all |
| `capture_one.switch_skipped request= reason=a_newer_request_follows` (`psm::capture_one`, A10) | a switch the person had already overtaken by opening another session; not applied |
| `arrival.target session= folder= from=` (`psm::arrival`, A16) | where the camera's photos are filed changed (a session opened or left); written at the request, before Capture One switches |
| `capture_one.switch_follow_up session= photos= waited_ms= ms= result=` (`psm::capture_one`, A16) | after a switch, the opened session's previews looked at again on the background loop: how many photos, how long after the switch, how long it took |
| `capture_one.style applied\|skipped\|failed raw=<folder>/<file> style= reason=` (`psm::capture_one`, A16) | the Capture One Style for a new photo: applied, skipped (`style_not_listed`) or failed (the error) |
| `photos.moved|copied file= from_session= from_folder= to_session= to_folder= files=follow|shared` (`psm::capture_one`, A10, A21) | one photo moved or copied between sessions (the rows); a moved photo's files follow (next line), a copy shares the RAW, which stays |
| `photos.files_moved file= session= from_folder= to_folder= sidecars= caches=` (`psm::capture_one`, A21) | a photo's RAW, Capture One's files of it (settings, masks, proxies, thumbnails) and the app's caches of it moved into its session's folder (after a move, undo/redo, Assign product, or "Fix photo files location") |
| `photos.files_not_moved file= session= to_folder= reason=` (warn, `psm::capture_one`, A21) | a photo left where it is: a same-named file in the target, a file that could not be moved (what moved was moved back), its record not updated |
| `photos.files_fixed session= moved= sidecars= left=` (`psm::capture_one`, A21) | "Fix photo files location" ran for a session |
| `capture_one.folder_synced folder= reason=photo_files_moved|photo_not_listed result=` (`psm::capture_one`, A21) | Capture One asked to re-read a folder: files moved in or out, or a photo on disk it did not list (its list of a folder it is not showing is stale; at most once a minute per folder) |
| `session.kept_as_published session= denied_late_photos=` (`psm::arrival`, A10) | "Keep as published" on a session that changed after publishing |
| `session.deleted session= sku= photos= files_trashed= files_missing= folder_trashed= research_runs= capture_one_result=left_session\|not_needed\|not_reached (…)` (`psm::session`, A17) | "Delete session": files moved to the macOS Trash, files already gone, whether the capture folder went too, and what Capture One did first. `session.delete … kept` lines say why a RAW or folder stayed (another session uses it, outside the capture folder, other files in the folder) |
| `search_window.opened session= photo=` (`psm::search`, A12) | the "Search this photo" window opened |
| `search_window.lens_route step=start\|photo_posted …` / `result=consent\|uploading\|ok\|fallback why=` (`psm::search`, A12) | the Google Lens route: photo prepared, posted from Google's page, and its outcome; `fallback` = the window showed its own list (why: no results in 30 s, Google's page did not open, a "confirm you are a person" page) |
| `search_window.navigation session= host= kind=google_consent\|google_sorry\|google_results\|lens_upload\|google_other\|other` (`psm::search`, A13) | every page the window's browser finished loading, by host and kind only (no path details, query or text) |
| `search_window.lens_route step=photo_posted_again attempt=2 session=` (`psm::search`, A13) | Google lost the first post (cookie page, home page) and the photo was posted once more; `why="Google showed a page without results for the photo"` = it was lost twice |
| `search_window.navigation_refused session= scheme= host= why=empty\|local_address\|not_a_web_page` (`psm::search`, A12; host and why A14) | the page webview was kept from loading something that is not a public web page |
| `search_window.new_window session= host= result=opened_here\|ignored why=` (`psm::search`, A14) | a page asked for a new window (a link or form aimed at one that the page script did not catch); `opened_here` = loaded in the same browser area. Pop-ups opened from script never reach the app: the page script loads them in place, so they show as an ordinary `search_window.navigation` |
| `search_window.text_to_field_undone session= key=` (`psm::search`, A14) | the toast's Undo after "Put in" gave the field back what it held |
| `search_window.page_saved item= host=` / `search_window.text_to_field session= key= chars=` (`psm::search`, A12) | a page saved; selected text put in a field (no text in the log) |
| `search_window.ask_ai session= run= result=ok suggested=n\|failed cost_micro_usd=` / `search_window.serpapi_search …` (`psm::search`, A12) | Ask AI on selected text, or the window's own visual search, with its cost; the call itself is in the research record (`browse` run) |
| `writer.requested session= origin=next_to_review\|all_checked\|write_texts\|answer queued= reason=` (`psm::writer`, W2/W3) | a request for the session's texts and whether it queued a `write` run (reason = the `WriterBlock` code when refused; empty when an automatic origin did nothing) |
| `writer.started run= session=` / `writer.post_check run= attempt= hits=` / `writer.finished run= written= flagged= regenerated= findings= questions= cost_micro_usd=` (`psm::writer`) | one writer run: its start, each post-check, its end with what it wrote and what it cost. CR17: a condition the report omits is a hit of attempt 1 and sends the texts back once; attempt 2 without it (`hits=` lower) means the rewrite named it, else it is stored as a `missing_in_text` note |
| `ledger.late_match exposure= delivery= age_ms=` (`psm::camera`, CR6 LR1) | a shutter reported after its file was filed took that file ("the file came first"): `age_ms` = report time − filing time (≤ 15 000; the same session only) |
| `camera.event <name> {fields}` | every sidecar event, redacted |
| `camera.event liveview.stats epoch= frames= repeats= errors= fps= window_ms= pulls= new_frames= same_frames= not_updated= empty= failed= error_codes= pull_ms_avg= pull_ms_max= jpeg_bytes_avg= jpeg_bytes_max= frame_gaps= new_gap_ms_max= new_gaps_400= final=` (CR5 LM1; `new_gap*` CR12 DF4) | the camera → Mac pulls every 10 s: `frames`/`repeats`/`errors` cumulative per live-view start; the rest over the window: every pull by result (a new frame, the same frame again, "not updated", an empty answer, an SDK error), the SDK error codes with counts (`0x00008207:2`, `-` when none), how long a pull took, the JPEG sizes, how many frame numbers the camera skipped (`frame_gaps` > 0 = the camera numbered frames we never got), the longest time between two new frames (`new_gap_ms_max`, `"-"` before the second one) and how many of those gaps were ≥ 400 ms (`new_gaps_400`). `final=true` = the last, partial window, written just before `liveview.stopped` |
| `camera.event liveview.frame_size epoch= width= height=` (CR5 LM1) | the live frame's size at the first frame and whenever it changes |
| `live.source start= link= frames_10s= repeats_10s= errors_10s= via= gap_ms_max= gaps_400=` (LV1; `via=` CR5 LM2; `gap*` CR12 DF4) | the Mac's view of the camera's live stream every 10 s; `via=usb` over the cable, else the Mac interface the camera's Wi-Fi address belongs to (`en0`), `unknown` when not known; the longest time between two frames the Mac's hub passed on since the last line, and how many of those gaps were ≥ 400 ms (`-` / 0 without a gap) |
| `live.link wifi= rssi= noise= tx_mbps= channel= band= width_mhz= wired= camera=` (`psm::live`, CR5 LM3) | the Mac's own network every 10 s while live view runs or a phone is open: its Wi-Fi interface (`none`), signal and noise in dBm, transmit rate, channel, band (2.4/5/6 GHz), width; `wired=` the Ethernet links up (`en7+en8`, `none`); `camera=usb\|wifi\|off`. A value macOS does not give is `-` |
| `live.viewer viewer= pairing= sent_10s= skipped_10s= bytes_10s= send_ms_avg= send_ms_max= pings_10s= pongs_10s= ping_ms_avg= ping_ms_max= client_rejected_10s= gap_ms_max= gaps_400=` (`psm::live`; window fields CR5 LM4; `gap*` CR12 DF4) | Mac → one phone every 10 s: frames sent, frames skipped because the phone was still busy with the previous one, bytes, how long a frame took to hand over, keep-alive pings and their round trip, phone texts that were not understood, the longest time between two frames written to that phone and how many of those gaps were ≥ 400 ms. The line with `live= visible=` is the phone's demand (unchanged) |
| `phone.viewer opened viewer= pairing= reason=open via=` / `phone.viewer closed viewer= pairing= reason= heard_ms_ago= life_ms= frames= bytes=` (`psm::phone`, CR5 LM5) | a phone's socket: through which Mac interface it came; why it closed (`idle` = nothing heard for 15 s, `stalled`, `closed` by the phone, `revoked`, `overflow`, `write`), how long the Mac had heard nothing before, how long it lived, frames and bytes sent in its life |
| `phone.client_stats viewer= pairing= window_ms= rx= drawn= gap_ms_avg= gap_ms_max= draw_ms_avg= draw_ms_max= hidden_ms= reconnects= closes= net= downlink_mbps= age_ms_avg= age_ms_max= rx_gap_ms_max= rx_gaps_400= gaps_400=` (`psm::phone`, CR5 LM6/LM7; `age_ms_*` CR6 LM6a; the last three CR12 DF4) | the phone's own view every 10 s: frames received and drawn, time between drawn frames, decode + draw time, time its screen was hidden, its reconnects (`code:down_ms:reason`, e.g. `1006:3200:-`; `4000:…:stale` = the phone replaced a socket that stayed silent after the screen came back, CR6 RV1), its connection type and downlink where the browser tells (Chrome on Android; Safari: `-`), and how old the drawn pictures were by the Mac's clock (`-` from an older page or before the first `clock` answer); the longest time between two frames **received** and how many received gaps and how many **drawn** gaps were ≥ 400 ms (`-` from an older page) |
| `camera.helper_copy state=refreshed\|current\|not_installed\|test\|no_bundle\|failed bundle=<12 hex\|->` (`psm::camera`, CR6 HC1) | once per camera helper start: whether the installed helper copy was replaced by the app's bundled helper (`refreshed`), already matched it (`current`), or why nothing was compared; `bundle` = the first 12 hex digits of the bundled helper's SHA-256 |
| `quick.kept exposure=<id> seq=<frame seq> age_ms=<n> bytes=<n>` (`psm::camera`, CR14 QP2) | the live frame was kept as that shot's quick picture; `age_ms` = how old the frame was when the Mac heard of the exposure (a dark quick picture with a small `age_ms` means the camera blanked its live view at the shutter) |
| `quick.none exposure=<id> reason=no_live\|stale` (CR14 QP1) | no quick picture: no live frame at that moment (live off, Capture One's tether, a stopped source), or the newest was older than 2 s; the shot shows the sweep alone |
| `quick.dropped exposure=<id> reason=preview\|never_came\|expired` (CR14 QP6) | a quick picture was removed: Capture One's preview is there, the file never came (5 min after the shutter), or it was a day old |
| `quick.framing_saved exposure=<id> revision=<n>` (`psm::camera`, CR16 QF4 (c)) | a framing was saved on a shot's quick picture before its photo arrived (the phone's Reframe or the Mac's Compose on the waiting tile) |
| `quick.framing_carried exposure=<id> photo=<id>` (CR16 QF5) | that framing became the arrived photo's framing (by hand; the template's framing is not applied over it) |
| `composition.refit photo=<id> reason=<split_ratio\|off_shape\|…> from=<w>x<h>\|- to=<w>x<h>` (`psm::composition`, CR20 FR2/FR3, CR25 FM2) | a framing's rect was fitted to the photo's frame because it failed `validate` there: a new frame (Capture One's preview, the master), a framing carried from the quick picture, or a framing save made on another frame (`from=` is then the frame the save was made on). `from=-` = made before the photo had a frame |
| `composition.refused photo=<id> reason=<reason> frame=<w>x<h> made_on=<w>x<h>\|-` (`psm::composition`, CR25 FM4) | a framing was refused: find this line (next to the command's own `action.done … outcome=refused:composition_invalid` or `phone.request` line). `made_on` ≠ `frame` means the save was made on another frame and could not be fitted; `made_on=-` = the caller did not say which frame it framed on |
| `composition.repaired count=<n>` (`psm::composition`, CR20 FR4) | at the start, n stored framings that failed `validate` on their own frame (made by an older build) were fitted; only their rect changed. No line when none failed |
| `capture.request capture=<id> af=<0\|1> focus_age_ms=<n\|->` (CR15 SF4; CR19 FH4) | every app capture sent to the camera: `af=0` = the helper holds a tap's focus (`focus.hold started` `focus_age_ms` ago, at most 10 s, not used yet) and fires without focusing again; `af=1` = it focuses first; `-` = no hold remembered |
| `camera.event focus.hold state=started\|ended cmd_id= [reason=shutter\|new_focus\|timeout\|live_stopped\|camera_unlocked\|exposure held_ms=]` (helper, CR19 FH1–FH2) | the helper kept a tap's focus (the half-press held after `focus.result af=focused`) and when it let go, and why |
| `camera.event capture.retry_af capture_id= skipped= waited_ms= af_result=` (helper, CR19 NR2) | a press without focusing brought no exposure within 1.5 s: the helper focused and pressed again (`skipped=true`: the first press's exposure came during that focusing, so it did not press again) |
| `camera.event capture.not_exposed capture_id= retried= waited_ms=` (helper, CR19 NR3) | a focusing press brought no exposure within 1.5 s: the camera did not take the picture (`retried=true` after the retry) |
| `camera.event capture.exposed … association=retry_second` (helper, CR19 NR4) | both presses of a retried capture fired: the second photo is named with the same capture id |
| `focus.hold state=started\|ended focus=<id>[ reason=<r>]` (`psm::camera`, CR19 FH4) | the app saw the helper keep (or let go of) a tap's focus; the next shutter within 10 s of `started` sends `af=0` once |
| `capture.retry_af capture=<id> skipped=<0\|1>` (CR19 NR5) | the helper pressed again with focusing (`skipped=1`: the first press had fired after all) |
| `capture.not_taken capture=<id> retried=<0\|1>` (CR19 NR5) | the camera did not take the picture of that capture: the phone said so and kept its shot; the Mac showed the toast; nothing was recorded |
| `current_shot.repeat capture=<id> exposure=<id> container=<c\|none>` (`psm::current_shot`, CR19 NR6) | a second exposure of one capture (both presses of a retry fired, or a camera press within 3 s): bound to the same shot, the current shot did not move; its photo goes to Condition |
| `capture.tap capture=<id> request=<id\|-> tap_to_mac_ms=<n\|-> phone_wait_ms=<n\|->` (`psm::phone`, CR15 SF5) | once per phone shutter handled (not for a resend): `tap_to_mac_ms` = from the person's press on the phone to the Mac starting to handle it (phone wait + network + the Mac's queue; its error is the phone's clock-offset error), `-` while the phone knows no offset; `phone_wait_ms` = the phone's own part, press → request sent |
| `camera.leftover ended pid=<pid> signal=term\|kill` / `camera.leftover stuck pid=<pid>` (`psm::camera`, CR18 LO2) | before the first camera helper of this run started, a helper of an earlier run (same data folder) was ended: asked (`term`) or, after 1 s, killed (`kill`); `stuck` = still there 1 s after the kill (the start went on). No line = there was none |
| `camera.event sdk.init success= duration_ms= sdk_version= build=` (CR6 HC2) | the helper's SDK start and which helper build it is (`git` revision, `-dirty` = built from uncommitted helper sources, `unknown` = built outside git) |
| `camera helper restarted for the new Capture One session` / `camera helper waits: the Capture One session is missing` | P63 document handling |
| `storage.cleared rule=<rule> path=… bytes=…` / `storage.item_cleared item=<sku> …` | 10F clean-up, retention clearing |
| `storage.not_cleared item=<sku> reason=product_gone` / `storage.not_cleared item=<sku> reason=images_missing missing=<n> not_uploaded=<a> no_media_id=<b> not_on_shop=<c>` (CR12 DF3) | written **once**, when the item is blocked: the shop no longer has the product, or `n` images of the latest publish are missing — `not_uploaded` (its link never became ready), `no_media_id` (ready but no media id was recorded), `not_on_shop` (the shop does not list that media). Not read again until the item is published again; the storage health item names it meanwhile |
| `storage.not_cleared item=<sku> read failed` (with `error=`) | the shop could not be read (network, a 5xx): tried again after 15 minutes |
| `camera.event connect.unreachable transport=wifi port=<22\|15740> duration_ms=` (CR12 DF1) | a cached Wi-Fi reconnect found no camera at its address within 3 s (the camera off or out of range); no SDK call was made and the helper tries again. A row of these while the camera was off is expected; the camera should be back within seconds of being switched on |
| `recipe repaired before rendering` / `render refused: recipe missing; repairing once` | 10F §5 self-repair of `PSM Preview`/`PSM Master` |
| `settings.json invalid; using defaults` / `integration settings invalid; using Export mode` | the file did not parse; health `settings_invalid` |
| `osascript` debug lines with `duration_ms` | every Capture One script call and its time (30 s timeout) |
| `research call failed run_id= stage= class= attempt= error=` | one failed provider call of a run (class: offline, transient, key, quota, request, schema, refusal); the text is redacted |
| `research not available` / `research turn deferred` | the engine could not be built at start (the app runs without research, commands answer `research_unavailable`) / one runner turn failed and is retried |
| `a secret value was found in a research call record and redacted` (error) | a key value appeared in a provider exchange; the record has `redaction_hit` set |
The research record itself is not in the log: runs, steps and calls are rows (`research_runs`,
`research_steps`, `research_calls`), shown in the form's research panel, and leave the app through
Settings → Research → "Export research" (a zip the tool's `report` and `replay` read).
The Health page (`#/health`) lists every health item with its code and detail; the header dots show
the first failing one. `camera_helper_log` shows the sidecar's recent stderr.

### How to read a drop (CR5 LM8)
1. **Find the time**: the owner's note, a `phone.viewer closed`, a `camera.event sdk.on_warning`.
2. **Camera → Mac**: the `camera.event liveview.stats` lines before it. `new_frames`/`fps` falling with `frame_gaps=0`
   and small `pull_ms_*` = the camera sent fewer frames (camera Wi-Fi, a RAW upload: book 10J §Shared Wi-Fi); `failed`
   with its `error_codes`, `sdk.on_warning`/`sdk.on_disconnected` = the camera link dropped; the `final=true` line = the
   last window before live view stopped; a large `pull_ms_max` = the Mac or the SDK waited. A repeat (`same_frames`)
   moves no image over the air (the SDK buffers the camera's stream; a pull copies it on the Mac).
3. **The Mac**: `live.link` before it. RSSI falling (below about −70), noise rising, `tx_mbps` dropping, a channel or
   band change, `wired=` (was a cable carrying it), and `via=` of the camera (`live.source`) and of each phone
   (`phone.viewer opened`).
4. **Mac → phone**: `live.viewer` of that viewer. `skipped_10s` high with `send_ms_max` and `ping_ms_*` rising = that
   phone's link is slow; then `phone.viewer closed … reason=idle heard_ms_ago=` (silent that long).
5. **The phone**: `phone.client_stats`. `rx` well below the Mac's `sent_10s` = frames still in flight (the link);
   `drawn` well below `rx` with high `draw_ms_*` = the phone itself cannot keep up; high `gap_ms_max` with normal `rx` =
   drawing stalls; `hidden_ms` > 0 = screen off or app switched; `closes` with 1006 and a long `down_ms`, or
   `net=cellular` = the phone lost the Wi-Fi. `age_ms_*` = how old the picture was when drawn (Mac → phone + ≤ 150 ms
   playout + decode; CR6); it does not include camera → Mac (that is `pull_ms_*` and `frame_gaps` in step 2).
6. **Compare the stretches** (one phone vs two; Ethernet vs Wi-Fi).

### The phone's prediction case file (CR13 PL3)
`apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` holds 27 phone actions (CR14 added the two shutter
cases) with the Mac's view before and
its answer after, recorded from the Mac's routes. After changing a Mac rule the phone predicts (`04_change_impact.md`),
rewrite it with `PSM_WRITE_CASES=1 cargo test -p psm-testkit --test suite -- cr13_prediction_cases::`, check the diff,
run the same command without the variable (it must pass), then make the phone pass `cd apps/desktop && npx vitest run
src/phone/__tests__/cr13_predict.test.ts`. Picture tokens (`preview`, `example_version`, a quick picture's `v`) are
written as `"<token>"`.

### The Mac's prediction case file (CR21 IA6; CR22)
`apps/desktop/src/features/workspace/__tests__/fixtures/mac_prediction_cases.json` holds 18 Mac actions (classify,
delete, undo, redo; CR22: reorder in Main and in Condition, move to another session, a template drop onto a filled
container, Split → Normal, a framing Reset) with the session view and template view before and after, recorded through
`psm_integrations::instant`. After changing a Mac rule the workspace predicts, rewrite it with `PSM_WRITE_CASES=1 cargo
test -p psm-testkit --test suite -- cr21_mac_prediction_cases::`, check the diff, then make `predictWorkspace` pass (`cd
apps/desktop && npx vitest run src/lib/instant`).

### How to make an action instant (CR22; book 11 "Instant actions, one standard"; `master_plan_corrections.md` §5 IA)
A new action the photographer makes follows the standard by default:
1. **The Rust command goes through `psm_integrations::instant`** (`act`, or `act_on` with its `Subject`): it takes
   `request_id: Option<String>`, answers its `rev` (or its own row / view, as `composition_set` does), a repeated id
   answers the first outcome and does nothing again, and one `action.done kind=… subject=… request=… ms=… outcome=…`
   line is logged. The Tauri command stays thin.
2. **If it changes a session's arrangement, add a parity case** in `crates/testkit/tests/suite/cr21_mac_prediction_cases.rs`
   and re-record `mac_prediction_cases.json` (above).
3. **A prediction**: in `features/workspace/instantWorkspace.ts::predictWorkspace` for a session action, or the
   subject's own fold (the template editor's `predict`, the review page's `predictForm`), using the shared rules of
   `lib/instant/arrangement.ts` where the arrangement moves.
4. **The UI adds it to the subject's lane and never awaits it** (`session:<id>` in `useWorkspaceState`,
   `template:<id>` in `TemplatesSection`, `form:<item>` in `useReviewDecisions`; another part of the window finds a lane
   with `laneOf`). A newer action that replaces an unsent older one (one card's presets, one photo's framing) withdraws
   it (IA12).
5. **A refusal text**: `refusalText` (workspace) or the subject's own (the alert, `<failure>: <message>`); the action
   leaves with what the prediction now refuses, and the subject is read again where the stored view may have moved.
6. **A vitest with a never-resolving command**: the result shows at once, the call is made once with a request id,
   and a refusal puts the stored state back.
7. **Reads and actions meet in the window's one client (CR29 KS2, QC5).** A screen reads its data with
   `useWindowQuery` and a key of `lib/query/keys.ts` (`qk`), never its own cache; a change message refreshes that key
   through `lib/query/bridge.ts` only. An action never writes the client from the UI: the lane's fold publishes the
   shown result with `publishShown('<lane>', value)`, a part beside it reads it with `useShown('<lane>')`, and a
   decision's answer lays itself over the kept read (`keepNewer` for a revisioned view). The template editor (CR30,
   `TemplatesSection.tsx`, lane `template:<id>`) publishes `fold(stored template, pending)` to
   `qk.shown('template:<id>')` whenever either changes; a part that shows the template being edited reads
   `useShown('template:<id>')` (an "Add without a photo" shows the new container there before its answer).

**A screen reads through `lib/query`; `cr30_read_guard` refuses any other read (CR30, QC8).** A screen (any file of
`apps/desktop/src` outside `lib/query/`, `services/`, `phone/`, `test/`, `__tests__/`) reads the app's data only through
`lib/query` (`useWindowQuery(reads.x(…))`, `keptOrRead`, `freshRead`); it never imports a READ function of `services/`
(named, aliased, through `import * as`, or an `import()`) nor `commands` from `services/bindings`. A new read is a key
in `keys.ts`, its options in `reads.ts`, and its service function filed READ in `readGuard.ts`'s `CLASSES`; a new
service export of any kind is filed in exactly one class (READ, ON_DEMAND, ACTION, HELPER, EVENT) or the guard fails.
A real exception is an `ALLOW` entry `(file, name, reason)`; an entry with no reason, or whose import is gone, fails too.
Check: `npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts`.
**Never instant (IA10):** publishing and its steps; export; research runs and their progress; the camera's capture
(the phone keeps `taking` until the exposure; the Mac's "Take photo"); Capture One's own work (session switch, tags,
renders, masters); the shop's reads and writes (SH1's read before the properties step); AI calls; deleting a session;
Settings saves other than the template editor. They keep showing their real progress.

### How to add a capability on the fast system (E14; CR28–CR31; rules: `03_rules_and_principles.md` §Fast data)
A new screen, panel or piece of data uses the same system; do not build a cache, a poll or a store of its own.
1. **Rust — the read.** A command (`apps/desktop/src-tauri/src/commands/`, thin, `spawn_blocking`) over a service in
   `psm_integrations` / `psm_core`. Build the answer under **one** connection use (a store transaction, OW1); never call
   Capture One, the camera, the shop, the network or an AI while holding it (OW4). Log it through `views.rs`
   (`view.read kind=<new kind>`) if a screen opens on it.
   **Index the read** (CR32 DB1): its statement must pass the plan check (`cargo test -p psm-testkit --test suite --
   --nocapture cr32_query_plans::`); a missing index goes in the next numbered migration (023's successor) when a
   numbered migration made the table, else in the ensure step that makes it (named `<table>_<column>`); the check names
   the statement that reads a whole growing table.
2. **Rust — the change.** Whatever changes the data emits an `AppEvent` (or raises the session's revision, IA4) that
   `TauriEvents` forwards; per-session data the screens open on joins the kept views (`kept.rs`, marked stale by the
   hub; KV), so the Mac and the phone answer from memory.
3. **Bindings:** `cargo test -p psm-desktop export_bindings`; the service function in `apps/desktop/src/services/<area>.ts`.
4. **Client — key and read:** a builder in `lib/query/keys.ts` (`qk.<name>(…)`), its query options in `lib/query/reads.ts`
   (`reads.<name>(…)`: a revisioned view uses `revisioned`), and the service function filed `READ` in
   `lib/query/readGuard.ts` `CLASSES` (every new service export gets exactly one class).
5. **Client — the change:** one entry in `lib/query/bridge.ts` mapping the message to the keys it refreshes
   (`setQueryData` when the message carries the data, else invalidate). If the Mac cannot announce it, say so in
   `bridge.ts` and read again when the screen opens.
6. **The screen:** `const { data } = useWindowQuery(reads.<name>(…))` — shows the kept answer at once and refreshes
   in the background; `keptOrRead` / `freshRead` outside React; `prefetchSession`-style prefetch where the next screen is
   likely. First visit: show what you have in place ("Loading …"), never an empty dialog.
7. **Writes:** a photographer action goes through its lane and the instant layer (§How to make an action instant),
   publishing its shown result with `publishShown`; a save's answer goes in with `writeAnswer(key, answer)` or
   `writeChanged(key)`.
8. **The screen's time:** report `screen.shown` (command `screen_shown`) when its data shows.
9. **Tests (vitest):** each test gets a fresh client (`resetWindowClient()` through the shared setup); assert the kept
   answer shows before a new read, and that the change message updates a screen not on view. Run
   `npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts`.
On the phone: the same steps with `phone/query.ts` (its keys, its reads, its guard list `PHONE_CLASSES`) and the phone's
change channel; never keep what must be fresh per request (a new item's SKU).

### How to read a freeze (CR12 DF4)
Every hop reports, per 10-s window, its longest gap between two frames and how many gaps were ≥ 400 ms. A gap counts in
the window of the frame that ends it (the frame before may be in the previous window), so a freeze across two windows
is still counted once.
1. **Take the window of the freeze** (the owner's clock time; the lines carry their own time).
2. **Read the hops in order** and stop at the first whose window has a gap ≥ 400 ms — that is where the picture stopped:
   camera → helper `camera.event liveview.stats new_gaps_400`; helper → Mac `live.source gaps_400`; Mac → phone
   `live.viewer gaps_400` (that phone's viewer); the phone receiving `phone.client_stats rx_gaps_400`; the phone drawing
   `phone.client_stats gaps_400`.
3. **What each means**: the camera stopped sending (`liveview.stats`, with `new_frames` and `error_codes` of that
   window); the helper's frame channel to the Mac stalled (`live.source` only); the Mac's write to that phone stalled
   (`live.viewer`, with `send_ms_max`, `ping_ms_max`); frames stopped arriving at the phone (`rx_gaps_400`: the phone's
   Wi-Fi); the phone received but did not draw (`gaps_400` only: the phone itself — `draw_ms_max`, `hidden_ms`).
4. A whole window without frames at a hop shows `-` there and the long gap in the next window that has frames.

## Debugging recipes
| Symptom | Where to look | What it usually is |
|---|---|---|
| Publish failed `variant_not_found` | log `capture_one.variant_seen`; Capture One shows the photo? | Since P65 the publish waits ("Waiting for Capture One…", up to 10 min) instead of failing; a hard failure now means Capture One never registered the variant: the document is not the one in Settings, or the folder was not synced. Check Health `document_*` items; Retry |
| `export failed: timeout` / publish stuck at Preparing | `publish.timing masters_ms`, `export stopped waiting` | Capture One took too long to render masters (P69 pipelines batches one item ahead and prepares masters when Ready). Free space < `storage.min_free_gb` also blocks master renders. Retry re-runs the failed step only |
| Publish `needs_review` | the row's "Re-frame first: Main 02 …" | a photo's frame changed in Capture One and its composition no longer fits; open Compose, re-frame |
| Camera dot red / `camera_held` | Health detail names the holder; `ownership.rs` | Capture One (through `ptpcamerad`) holds the cable: "Take the camera back" or plug in with auto take-back on; Imaging Edge/Lightroom must be quit |
| The shutter did not fire / "The camera did not take the picture" (CR19) | the day's log around the press: `capture.request … af=`, then the helper's `camera.event focus.hold`, `camera.event capture.retry_af`, `camera.event capture.not_exposed`, the app's `capture.not_taken` | `af=0` without a `focus.hold state=started` before it is a bug (FH4). A `capture.retry_af skipped=0` followed by an exposure = the held focus did not fire and the retry did; a `capture.not_exposed retried=…` = the camera could not focus (lens cap, plain wall, AF-S "AF" priority) or the exposure is longer than about 1 s |
| Camera never connects over Wi-Fi | Health `camera_auth_refused`, `camera_fingerprint_unconfirmed`/`_mismatch`, `camera_support_not_installed`, `camera_phone_connected` | wrong Access Authentication login (Settings → Camera, saved to Keychain with Save settings); fingerprint pending (confirm in the header card); support not installed; a phone app connected |
| The shutter was late (CR15) | `capture.tap … tap_to_mac_ms=` (phone → Mac), then `phone.request route=/api/phone/v1/capture ms=` (the Mac's handling), `capture.request … af=` (whether the camera focused again), then the helper's `camera.event capture.exposed` | a long `tap_to_mac_ms` with a small `phone_wait_ms` is the network (Wi-Fi); a long `phone_wait_ms` is the phone; `af=1` adds the camera's focusing (≈ 0.3 s, ≈ 1 s when it cannot find focus). The capture no longer waits behind another phone action on either side (SF1, SF6) |
| A photo in the wrong shot (CR6) | `current_shot.bound session= exposure= container=` after each shutter; `ledger.late_match`; `current_shot.bound … exposure=none photo=` (bound at arrival) | Since CR6 a late camera report takes only a file of its own session filed ≤ 15 s before it. `exposure=none` lines in a row mean the files found no shutter (a report later than 15 s, or a session switch between the file and the report): they take the shot current at arrival. A shutter whose file never comes takes the session's next file within 5 min (the FIFO rule, known limit) |
| Photos taken but not received (`camera_files_not_received`) | `ftp.upload …` lines; Health detail with `camera FTP: …` | the camera's FTP server points at the wrong host (P68: Settings → Camera step 3 shows this Mac's address; "This Mac's address changed to … — set Host Name on the camera"), wrong password (Show password re-reads the Keychain), user must be `sessionmanager`, port 2121, passive 50000–50009 reachable |
| Fingerprint card keeps coming back | `camera_fingerprint_reject` only declines to pin; the sidecar retries (backlog P51) | confirm it if the camera is yours; rejection is not a block |
| `The shop domain looks wrong: …` / old `http: builder error` | Settings → Shopify | P68 normalises `https://<shop>.myshopify.com/admin/` and `admin.shopify.com/store/<x>` to `<shop>.myshopify.com`; re-save |
| `The Shopify client ID or secret is wrong` / health `integration_token_invalid` | Settings → Shopify; the custom app's credentials | client-credentials grant refused (`09A` MC-23); stray spaces are trimmed on save (P68) |
| Products created without stock tracking | log `item created without stock tracking`, `STOCK_ACCESS_MISSING` text | the custom app lacks `read_locations`/`write_inventory`; add them and reinstall the app |
| `condition_field_missing` | Health detail names the key | the shop has no `custom.damage_report` file-list metafield definition, or the schema was not read yet |
| App starts but nothing arrives | Health `document_not_front`, `capture_folder_not_set`, `hooks_not_installed`; `spool/bad/` | Capture One shows another document; hooks not compiled; a hook payload failed to parse |
| Files deleted by hand in Finder | `RAW missing` / `RAW back` lines | P60: the photo leaves the views and comes back when the file does; nothing breaks |
| Item shows "Archived in Shopify" | `storage.item_cleared` | retention cleared its files (default 4 days after publish); read-only by design (`10F`); pin "Keep files" beforehand to prevent it |
| Research does not run | the research panel's sentence (`rules::run_rules::first_failing`, `runs.rs::status`) | first failing prerequisite: no shop connected · model key or visual-search key missing · "No price is set for …" (a stage model without a price row) · no fillable field · **"Choose the fields research fills in Settings → Research"** (`fill_keys` empty: the fresh-install state) · day limit · offline; "Waiting for Capture One" = adjusted previews not there yet. "Arranged — next" also queues nothing when the session has no Main photo or nothing changed since the last run |
| Research ran but a field stayed empty | the panel's steps (`not_determined`), the field's class | the key is not in "Fields research fills", is a never-written type (Product step, money, rich text, …), the person cleared that value before, or the evidence did not reach a decision |
| The phone's scan says "No barcode found" (CR24) | the label in the photo; the phone's network tab for `/assets/zxing_reader-*.wasm` (`application/wasm`) | the decoder (`zxing-wasm` 3.1.8, MIT; reader script ≈ 39 kB and wasm ≈ 946 kB, loaded once at the first scan and kept by the phone as a versioned asset, never from a CDN) reads EAN-13, EAN-8, UPC-A, UPC-E and Code 128 only; a blurred or tilted label reads nothing: take the photo closer and straight |
| Item stuck at "Waiting for you · n conflicts" | the publish popover's conflict list | a confirmed item with unresolved conflicts is `held` by design (MC-A10): resolve each (Keep previous / Use suggestion / Edit) or cancel |

## Release build with the SDK sidecar and distribution to the other Mac
Since CR18 (book 11 "Updating to a new version", D29) one command builds, checks and packs a release; nothing from the SDK
is ever committed or bundled.
1. **Once per build Mac: the local signature.** `tools/release/make_signing_identity.sh` prints what it will do;
   `tools/release/make_signing_identity.sh --run` makes the self-signed code-signing identity "Session Manager Local
   Signing" (`PSM_SIGNING_IDENTITY` overrides the name) in the login keychain. macOS asks for the password (trust for code
   signing) and whether codesign may use the key (choose "Always Allow"). It ends with "Signing identity ready: <name>".
   Every build signed with it has the same designated requirement, so the keychain's saved keys stop asking after the
   first signed version (that one asks once per key: "Always Allow"). Re-making it brings the questions back once.
2. **The release.** Build from a clean tree, ideally a **detached worktree with its own target dir** (the suite's `p45`
   test puts the stub helper back into `binaries/`): `tools/release/release.sh --sdk <extracted Sony SDK root> [--out
   <zip>]` (default `~/Desktop/Session Manager.zip`; an older zip there becomes `Session Manager (previous).zip`). Its
   five steps, each printed before it runs: (1) `tools/sidecar/build.sh --sdk <root>`; (2) `npm run tauri -- build
   --bundles app`, with `--config '{"bundle":{"macOS":{"signingIdentity":"<name>"}}}'` when the identity is on this Mac
   (else ad hoc with a warning; `tauri.conf.json` keeps `"-"`); (3) `codesign --verify --deep --strict` and
   `Authority=<name>` (or `Signature=adhoc`); (4) the bundled helper's `version` build = `git rev-parse --short=12 HEAD`
   (commit the helper's sources first: a `-dirty` build stops here); (5) the zip with `Session Manager.app` and
   `Install Session Manager.command`. Last line: "Release ready: <zip> (build <id>, signed by <name>|ad hoc, <size>)".
   `--dry-run` prints the steps and checks only the SDK folder; `--package <app> --out <zip>` runs step 5 alone. Run
   `npm ci` in `apps/desktop` first on a fresh worktree.
   *Two traps (2026-12-17 build):* "its own target dir" means the worktree's own `apps/desktop/src-tauri/target`; do
   **not** set `CARGO_TARGET_DIR`, because steps 3–5 look for the app under `src-tauri/target` and stop with "No such file
   or directory". And on a Mac without the Sony runtime installed next to the app, step 4 stops with `dyld: Library not
   loaded: @rpath/libCr_Core.dylib` (the installed app's helper fails the same way there). The signed helper also refuses
   the build folder's SDK copies (`different Team IDs`). Check it by hand instead: `dwarfdump --uuid` of the bundled
   `Contents/MacOS/camera-sidecar` equals that of `target/camera-sidecar/sdk/camera-sidecar`, and the latter's `version`
   prints `"build":"<git rev-parse --short=12 HEAD>"`. Then pack with `--package <app> --out <zip>`.
3. **The work Mac.** Copy the zip, unpack it, open "Install Session Manager". A `.command` from a downloaded zip asks once
   (macOS 15 and later: System Settings → Privacy & Security → "Open Anyway"; earlier: right-click → Open); a zip copied
   by USB stick or a network folder carries no download mark. The installer copies the new app into Applications under a
   hidden name (`.Session Manager.app.installing-<pid>`) and clears the download mark, asks a running Session Manager to
   quit (terminate signal = ⌘Q, waits up to 10 s, then ends it), ends a camera helper left from an earlier run, swaps the
   new app in (the old one is kept until the new one is in place), opens it and says what it did. A failure before the
   swap changes nothing. Moving the app by hand still works.
4. On the work Mac, once: Settings → Camera → install Sony support from a zip that holds the seven runtime dylibs at top
   level (Sony's own download nests them in `RemoteCli.zip` and is refused); generate the FTP password and type it, the
   user `sessionmanager`, and this Mac's address into the camera's FTP server entry; confirm the camera's fingerprint when
   the card appears; enter the Access Authentication login; choose the Capture One session; enter the shop domain and
   client id/secret. After the first camera connection the log's `camera.event sdk.init … build=` is the commit built.
5. Afterwards put the repo back on the stub (`tools/sidecar/build.sh --stub`) if you built in the main tree. Never commit
   `binaries/`.

## Research tool (`crates/research-tool`; usage text: `USAGE` in `crates/research-tool/src/lib.rs`)
```
cargo run -p psm-research-tool -- <command> …            # or the built binary:
apps/desktop/src-tauri/target/debug/psm-research <command> …
```
| Purpose | Command (after `--`) |
|---|---|
| Acceptance measurement: the real engine and real providers over the test pieces, each run exported | `accept --pieces docs/test-items/beyo_test_samples_1.json --data <scratch dir outside the repo> --ceiling-usd <n> [--only 6,12,28,33] [--settings docs/test-items/accept_settings_owner.json]` |
| Score those runs against the answer key | `score-accept --data <the same dir>` → `<data>/scores.json` (`--pieces <file>` for another pieces file) |
| Summarise an export (from `accept`'s `<data>/exports/`, or the app's "Export research" zip) | `report <export folder or zip> [--json]` |
| Re-send one recorded stage of one run, optionally changed | `replay <export> --run <id> --stage <stage> [--model <m>] [--effort <e>] [--instructions <file>] [--out <dir>]` |
| The guides' setup advice (UCc MV.5): per item type, view and line, lines that would place better as suggested (Width by Extent, seat depth's two named ends, parts named as parts) — read only, nothing is written | `guide-advice --data-dir <data dir, e.g. $HOME/psm-tape-dev>` → lines `<item type> · <view> · <line>: <advice>`, or "No advice: every line already follows the suggestions." |
| R1's probes and benchmarks | `probe <id>`, `bench-search`, `bench-models` (each needs `--out <dir> --ceiling-usd <n>`); `score-search`, `score-models`, `recost`, `fixtures <dest>` (each needs `--out <dir>`) |
- **`accept`, `replay`, `probe` and the two `bench-*` commands spend money on the owner's accounts**
  (`report`, `score-*`, `recost`, `fixtures` send nothing). Run them only
  when a plan or the owner says so, with the ceiling the plan names (research master plan §3
  "Spending ceilings"). `accept` refuses without `--ceiling-usd`; its ceiling counts per data folder;
  **`replay` has no ceiling**.
- **Keys.** The tool reads `OPENAI_API_KEY` and `SERPAPI_API_KEY` from its environment only, hands
  them to an in-memory store (never the Keychain); recordings and exports are scanned for them
  before they are written. They come from
  the owner's env file outside the repo (research master plan §7.6), which a launching script loads
  into the environment; a session never reads that file, prints a value or writes one anywhere.
  `report` and `score-accept` need no key.
- `--settings <file>` replaces keys of the tool's scratch research settings
  (`accept::scratch_settings`, which chooses every field of its stand-in shop);
  `docs/test-items/accept_settings_owner.json` is the owner's set-up (22 `fill_keys`, extra shop
  addresses, the detailed-condition table). `--only` takes piece numbers.
- `accept` writes only under `--data` and never to a shop (its shop is a read-only stand-in). Past
  runs and their findings: `docs/intention/evidence/research_providers.md`; how they were launched:
  `docs/implementation/STATUS_research.md`.

## The pipeline in ten lines (authority: `docs/process/flow.md`, `docs/process/orchestrator.md`)
1. The owner wakes an **orchestrator** Claude session (`docs/process/prompts/wake_orchestrator.md`);
   it reads `STATUS.md`, `flow.md`, `git status`, and never implements itself.
2. A phase is a plan file `docs/implementation/plans/P<nn>_<slug>.md` (frontmatter: phase, title,
   difficulty, projection, depends_on; Core mechanisms; criteria rows with boundary/input/outcome/trace).
3. `tools/pipeline/run_phase.sh phase <ID>` (background, never polled) renders the prompts from
   `tools/pipeline/templates/`, commits them, launches the sessions and reads the handoff frontmatter.
4. Sequence: implement (Codex `gpt-6-sol`, or Claude Opus with `PSM_IMPLEMENTER=claude`) → review
   (Claude Opus, `pipeline-reviewer`) → APPROVED, or CHANGES_REQUESTED → one fix → re-review →
   MUST items left → stop, orchestrator decides (`FIX2_AUTHORISED:` or an owner card).
5. Exit codes: 0 approved (the runner makes the `APPROVED <phase>` commit), 10 orchestrator must look,
   20 runner error. Logs in `.pipeline/runs/` (not committed), `.timeline` per session.
6. Blocking only B1–B4; everything else is a note in `docs/implementation/backlog.md`.
7. The approving reviewer writes `docs/implementation/narratives/<phase>.md` for the owner; the
   orchestrator relays it verbatim and logs the stop in `STATUS.md` (newest first).
8. No questions during a phase: assumptions are recorded in the handoff; `BLOCKED` only for a
   plan/book contradiction.
9. Fold-back: semantics → book chapter + changelog; skeleton → master plan; phase-local → plan file.
10. Sessions commit only their perimeter as `CHECKPOINT (not approved):`; only the orchestrator pushes.

## Research phases (authority: `docs/process/flow.md` §10; `docs/implementation/master_plan_research.md` §0, §5, §7)
- A research **milestone is one runner phase**: `tools/pipeline/run_phase.sh phase R13_research_chosen_fields`
  (ids in `docs/implementation/phases_research.txt`, R1–R13, all approved). `run_phase.sh all` reads
  `phases.txt` only, so research milestones are started one by one.
- Runner switches (`tools/pipeline/run_phase.sh` header): `PSM_IMPLEMENTER=claude` (Claude instead of
  the default Codex implementer), `RESUME=1` (skip the implement and first review sessions whose
  handoffs already say `state: DONE`, e.g. after a usage limit cut a later session), `DRY_RUN=1`.
- The plan `docs/implementation/plans/R<n>_<slug>.md` is made of `## Unit` sections worked in order,
  one `CHECKPOINT (not approved):` commit per unit; its **Tracker line** is the milestone's state and
  its **Closing gate** names the commands (they replace the template's). One review, one fix budget,
  one narrative (`narratives/R<n>_<slug>.md`) per milestone.
- Criterion rows keep the id of the plan they were first written in (`A07·C1(a)`; R11 `A25·…`, R12
  `A26·…`, R13 `A27·…`); `docs/implementation/research_row_mapping.md` says where each row is.
- Reviewer notes go to `docs/implementation/backlog_research/<milestone id>.md`; the stop log is
  `docs/implementation/STATUS_research.md`. Semantics decided after ratification are recorded in the
  08B changelog and, until the chapters are rewritten, in the plan's "What this plan supersedes in
  the book" section: a new research plan that changes behaviour needs both.
- `[manual]` measurement rows (paid, real providers) are the orchestrator's or the owner's, never an
  implementer session's and never a suite's.

## Keeping this guide current
- A phase that changes architecture (a crate, module, flow, table, event, settings key), a rule, or a
  coupling updates the matching file in `docs/guide/` **in the same change**: new flow or module →
  `02_architecture.md`; new or amended rule → `03_rules_and_principles.md`; new coupling or fragile
  spot → `04_change_impact.md`; new command, log line or recipe → `05_working.md`; a product decision
  → `01_product.md` (and its "Book pending updates" table when the book lags).
- Research changes update the research sections: `01_product.md` §Research assistant, `02_architecture.md`
  §Research, `03_rules_and_principles.md` §Research hard rules, `04_change_impact.md` §Research,
  this file's §Research tool and §Research phases. When 08A/08B are rewritten to absorb the
  changelog and the "supersedes" sections, delete the three research rows from `01_product.md`
  §Book pending updates and the "later wins" wording in `README.md`.
- Every path written in the guide must exist; prefer pointing to the authority over copying it.
- When the book catches up with the code, delete the row from `01_product.md` §Book pending updates.
- The reviewer checks the guide like the registry: a phase that moves something the guide names
  without updating the guide gets a backlog note.

## LV1 live-view checks
The sidecar accepts `--frame-socket <path>` in `auto`; the first stdin line is still credentials.
A focus line is `focus x=<0..639> y=<0..479> af=<0|1> cmd_id=<id>` and its result is a JSON
`focus.result`. Binary frames use `PSLV` version 1, a 24-byte little-endian header and the
camera's JPEG unchanged. For fake-sidecar scripts, `frame <epoch> <number> <width> <height> <len>`
writes one deterministic record over the channel the fake connects to at process start;
`frames <epoch> <first> <count> <interval_ms>` writes a run of
640×424 records; `badframe` writes wrong magic. `{focus_cmd_id}` substitutes the last focus
command id. `cargo test -p psm-testkit --test suite lv1_frame_channel::` checks the wired path;
`lv1_live_hub::` checks viewer demand and focus independently of the SDK. `PSM_LOG=debug` shows
`liveview.started`, `live.source … frames_10s= … via=`, the `liveview.stats` window (CR5) with its `final=true` line
before `liveview.stopped`, `focus.request` and `focus.result` when an SDK
helper and a camera are present.

## Measuring tape checks (MT1)

**Phone API (MT3).** `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` exercises paired reads, actions, socket messages and the 60 second view grace with the fake tape and manual clock. With MT2's development app running, a paired phone can call `GET /api/phone/v1/measuring` and `GET /api/phone/v1/tape`; MT4 adds the visible phone page.

`PSM_DEV_TAPE=1` starts the development tape in debug builds (otherwise the app binds the REEKON adapter); the debug-only command `tape_dev_press(lengthUm, stored)` sends a live or a stored press. The backend test stem is `cargo test -p psm-testkit --test suite -- tape::`.

**Hardware check (MT5, owner only).** With the T1M in APP mode, run `cargo run -p psm-integrations --bin psm-tape-check -- --seconds 30` from the repository root. Allow Terminal's Bluetooth request. If several tapes are listed, rerun with `--device <16 lowercase hex>`. Use `--seconds 300` for sleep and reconnect checks; `--no-request --seconds 60` checks live notifications without asking for saved readings. Record results in `docs/intention/evidence/reekon_t1m.md` §Probes. Automated tests and pipeline sessions do not run the binary beyond `--help`.

**The development tape on screen (MT2).** `cd apps/desktop && PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri
-- dev` (a scratch library). Settings › Tape lists **Development tape**; **Use this tape** connects it (100%). In the
measuring popup's drawing, a dashed **Press tape** button (shown only when `import.meta.env.DEV`, so never in a release
build) presses 1 203 500, 455 000, 760 000 and 600 000 µm in turn; ⇧-click sends a stored reading (ignored by the run:
"Tape memory still loading"). Typed values work without any tape. UI tests: `npx vitest run src/features/measuring
src/lib/measuring`.

**The phone page with the development tape (MT4).** With the development app above running, pair the phone (Settings ›
Phone), open a session of a type with measurements, open the phone's item drawer and tap **Fill item properties**. Set a
property, **Continue to measure**, then press the dashed **Press tape** on the Mac: both screens show the value typing in
on the same step. Tap the value on the phone to type one with the keypad (`45,5`). **Done** on the phone closes the Mac
popup too and returns the phone to the session's photos. An older Mac (no `measuring` feature) still shows the empty
page. UI tests: `npx vitest run src/phone/__tests__/mt4_*`.

**The measuring lane on both screens (MTC3).** The run's actions — choose a row, a typed value, a count answer, Back,
Done, Start over — go through one lane per run, `measuring:<run_id>` (`lib/measuring/useRunLane.ts`), on the phone page
and in the Mac popup: the screen shows `fold(kept run, pending)` with `predictRun` (`lib/measuring/run.ts`, the run's own
rules) at the tap, and the Mac's snapshot replaces the prediction; a refusal puts the kept run back and says why
(`refusalText` on the phone, the toast on the Mac). Each action is sent at once in the order made (not held behind an
unanswered one: a phone request the Mac never answers must not stop later taps), the phone's with its request id. On
the phone a typed value is sent when the field loses focus and before another row is chosen (iOS's decimal keypad has
no Return key); the count question has an **OK**. The phone's drawing reads `GET /measuring/drawings` once per run and
zooms with the Mac's `zoomToLine`. **A tap that shows one thing and then jumps:** the Rust rule and `run.ts` disagree —
compare `predictRun` with `MeasuringService`. UI tests: `npx vitest run src/phone/__tests__/mtc3_*
src/features/measuring/__tests__/mtc3_mac_lane.test.tsx`.
