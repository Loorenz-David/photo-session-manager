# 03 — Rules and principles (never break these)

Each rule names its source. When a rule here and the source disagree, the source wins; fix this file.

## Hard constraints H1–H8 (`docs/intention/book/01_objective_and_constraints.md`; a violation is a blocking B3 finding, `docs/process/flow.md` §5)
| # | Rule | Where it bites in code |
|---|---|---|
| H1 | Nothing is written to an external platform without an explicit, recorded confirmation | every mutating `CommerceAdapter` method takes a `ConfirmedRun`; `publish_confirm` writes `publish_runs`/`publish_items` first |
| H2 | RAW files are never modified, moved or deleted. **Exceptions the owner made:** published, clean items are cleared after retention (`10F`, M41: only after Shopify is verified to hold every published image); a **denied** photo's RAW is deleted when its undo window closes (changelog 46, P66); the owner's **"Delete session"** moves the session's RAWs (only those no other session uses, only inside the capture root) to the macOS **Trash**, never a permanent delete (changelog A17); a photo's RAW (with Capture One's files of it) is **moved into its own session's capture folder** when it is elsewhere (after a move, its undo/redo, Assign product, or "Fix photo files location"), never over an existing file and never when another session uses it (changelog A21); a **failed bring back** deletes only the files that attempt itself downloaded into the session folder (10H §7, MC-H4.3; a brought-back JPEG is a published picture, not a RAW). "Delete" before P66 only hid the photo | `services/storage.rs`, `services/storage/session_delete.rs`, `services/storage/photo_files.rs`, `ports/trash.rs`, `mechanisms/retention.rs`, `photo_denials`; the capture ledger never replaces a file (`camera_files::rename_exclusive`) |
| H3 | **Rewritten on ratifying 10K (owner 2026-12-19, N10):** pixel processing is the app's own, through the native image engine of 10K (and 10L's studio clean-up) behind ports: RAW decoding, development, masks, perspective, composition, one encode per output. Content changes exist only as 10L defines them. Copying an embedded JPEG out of a RAW stays allowed. While a photo's development source is Capture One, the earlier rule holds for it: 10D MC-28's renderer and 08A's research copies work from the provider's master and preview | `core/ports/develop.rs` (`DevelopEngine`, `Analysis`, `DevelopLane`), `integrations/develop/` (the lane), `crates/apple-engine` (NE3: `AppleEngine`, `AppleAnalysis`, bound in `run()`); Capture One photos: `crates/infra/src/imaging/`. NE20 (10K's retirement step, N18): native is the default source and Capture One is an optional external editor for older sessions, started and addressed only while `editing_needed` holds (`services::develop::editing_needed`; 02 §Capture One out of the path) |
| H4 | Every step is idempotent; resuming after a crash yields the same end state, no duplicate uploads | publish steps, `photo_links` upload states, export staging + swap, ledger `pending`/`done` rows |
| H5 | No UI automation of other apps; Capture One only through its AppleScript dictionary (`docs/reference/capture_one_16.8.6.sdef`) | all Capture One access goes through `CaptureOneScripting` → `jxa/*.js` → `osascript`; `launch()` uses `open -g -a`, `quit` is the dictionary's quit |
| H6 | The core workflow runs with no commerce integration configured; publishing is optional and last | `App.commerce: Option<…>`; header action "Export" without an integration |
| H7 | Device-, app- and platform-specific concepts never appear in core modules or core tables; they live in adapters and link tables | `item_links`, `photo_links`, `attribute_definition_links`; known debts listed in `backlog.md` ("H7 family": `"shopify"` literals, Capture One error-number heuristics, Sony sentences in core) — do not add more |
| H8 | Business logic is independent of Tauri, of any HTTP server and of the UI; commands and events are thin | `psm-core` has no Tauri dependency; commands call services inside `spawn_blocking`; the phone remote (post-MVP) reuses the services |

**Native engine boundary (10K NS1, MC-ND15; master plan native §3 H7; NE2).** Core holds controls in
photographic terms and the ports only; no Core Image, Vision, Metal, `CIRAWFilter` or filter name outside
`crates/apple-engine`. The reviewer's check: `grep -rnE 'objc2_core_image|objc2_vision|CIRAW|VNGenerate'
crates/core/src crates/infra/src crates/integrations/src apps/desktop/src-tauri/src` finds nothing (true at NE3: the
desktop app names only `psm_apple_engine`'s types and constants). **No Tauri
command awaits a render** (MC-ND15 §6): results arrive as events and `psm-img://` addresses; `render_now` is for
durable job work only and is never called from the lane thread. Native renders run on the one process lane
(`DevelopRuntime` in `Lanes`); `develop_native`, `analyse_native` and `studio_cleanup` rows are claimed by that
lane only, never by the general job runner (`excluding_kinds`). **Pixels never cross the bridge** (10K NS7, NE8):
previews and thumbnails are files on the asset protocol; an interactive image is served from memory at
`psm-img://photo/<photo_id>/<render12>` and announced by `develop_rendered`, never returned by a command. **An image
address contains its render key** (MC-ND10 §2): the same recipe gives the same address and a different recipe a
different one, so an old image is never shown under an unchanged URL (and the scheme may answer `immutable`).

**Studio clean-up writes only through the zone, proven by the audit (10L SR4, SRS2; book `10M` MC-SR10 §2–§6; SC4).**
A clean-up changes content only inside its zone (the accepted roller regions dilated by 1 % of the long edge and the
band under the piece) and moves the piece only by whole-pixel copies (`s(c)` per column, never resampled). Every
pixel the clean-up writes goes through `infra/imaging/studio/pixels.rs` (`apply_decisions`), on the developed linear
frame between the engine's `develop` and `finish`, never inside the engine. Every output render (and the job's
after-arrival run) is audited by `audit.rs` `audit` against the same render's uncleaned frame: a pixel changed outside
the zone, or a shifted piece pixel that is not an exact copy, drops the clean-up for that photo (`check` +
`outside_zone`, render key `cleanup` = `"off"`) and the uncleaned frame is used. A new clean-up step (evening, set
extension, beyond-the-frame fill) widens the zone in `mechanisms::studio_cleanup::zone` and the audit's exemptions
(`FramePlan::exempt`) together, or its output is dropped. **Decisions are made once, pixels at every render:** a render
never runs a finder, a registration or the analysis (it reads the decision file whose SHA-256 is the render key's
`cleanup`); a look change never changes `decision_key`. With nothing to apply the render is byte-identical to
clean-up off (PC-3).

**Manager (book `09D` MC-MG16, H7; MG1):** Manager's key is sent only as `X-API-KEY`, only to the configured server address (never to the wake address, never with a redirect: the transport uses `Policy::none()`), and never appears in `settings.json`, a log, an event, an error text or the window. Contract words (`itemId`, `articleNumber`, `photography_task`, the refusal codes, `X-Beyo-Activity`) live only in `crates/integrations/src/work/manager/` (`wire.rs`; headers in `mod.rs`); core holds none (`mg1_c4c`). Tests run on `FakeManager` and never call production Manager or its wake service; live checks go to the local Manager (`tools/manager_local/`). **The item supplier (MG6, MC-MG14 §4, MC-MG6):** a hit carries a preview only, no swatch or upholstery; its preview never reaches the disk or the webview as a URL (the backend fetches the bytes and hands out a `data:` URL from memory; no DTO field holds a supplier address), and only the item reference (`itemId` as the `manager` link, `articleNumber` as the barcode, `sku`) crosses from the supplier into the tracker: no other hit field is stored on a session or an item.

**The photographer's time (book `09D` §6, MC-MG8–MC-MG11; M-MG1, M-MG3, M-MG5, M-MG9, M-MG10; MG3):**
- **Time follows the screen, not the camera target.** The tracked session is the window's own capture target or the
  phone's last switch (in arrival order); the tracker never reads `Store::active_session_id` (an archived item on screen
  is tracked although Capture One never switches to it).
- **One activity sender, no debounce timer.** One request in flight; changes made meanwhile end in one `set` naming the
  state current when the sender is free; nothing in `services/work/` sleeps or owns a timer (waits are instants compared
  at tick time).
- **`takeOver` from photographer actions** (window target, phone action, leaving idle, Continue / Track here, a new
  photographer, deleting the tracked session, switching off) and from a launch reconciling this Mac's own running leftover; publish, idle, first reads, recoveries and
  settings saves never take over. A latch (stopped in Manager, continued on another device) holds every request until a
  photographer acts.
- **Launch and quit never wake Manager** (no wake call, no retry); quit sends at most one `set` nothing and waits at most
  2 s.
- **No timed calls to Manager** (09D §6.7, wake §2.3; MG4): the only repeating calls are heartbeats while an activity is
  applied, status checks while a wake flow runs, and the outbox's backoff (MG7). No keep-alive, refresh, prefetch or
  scheduled check.
- **Who may wake** (MC-MG15 §1, MC-MG16): a `set`, a heartbeat, Test connection (search and correction in MG6), all
  through the one `WakeFlow`; never the launch, the quit, Settings' lists or the outbox; a `set` naming nothing never
  waits for a wake.
- **A failed wake never wakes again by itself** (R-MG6, MC-MG15 §4): after `FAILED` only Try again; after 15 minutes,
  a refused wake address or an unknown answer only the photographer's next call; retries and heartbeats stay silent.
- **A completion is written in the publish success commit or not at all** (MC-MG12 §1; MG7): the `work_completions`
  row is inserted inside `complete_publish_item`'s transaction, only with tracking on, a stored key and a photographer
  frozen at confirmation; nothing else creates one. Deleting a session detaches its waiting rows, never deletes them.
- **The outbox never wakes Manager and never joins a wake** (MC-MG12 §5; MG7): asleep outside the always-awake hours it
  waits for their next start (or for Manager to show itself awake); it never knocks at night.
- **`markTimeInaccurate` only for an open, pending step this Mac never tracked** (MC-MG13 §3,
  `mechanisms::work::mark_wanted`): status `open` + stepState `pending` and the row `untracked`; never otherwise.
- **The shop-pictures fact is write-once** (`item_retention.shop_pictures_at`): only the first-open read sets it, nothing
  clears it.
- **Manager off changes nothing else** (M-MG5): no key, a refused key, an undeployed route or no network never alters
  capture, search or publish, and no command waits on Manager (the input commands only record; the activity lane sends).

## 10H invariants M-H1–M-H5 (book `10H` §9; `docs/implementation/master_plan_archive.md` §5)
| # | Rule | Where it bites in code |
|---|---|---|
| M-H1 | No shop write outside a confirmed Publish: bring back, refresh, covers and search pictures only read | `services/remote.rs`, `services/bring_back.rs` call only read methods of `CommerceAdapter` (none takes a `ConfirmedRun`) |
| M-H2 | Bring back imports all of an item's pictures or none, and never deletes anything in the shop or in Capture One's catalogue | `services/bring_back.rs`: `Store::bring_back` (one transaction) runs only after every file is on disk; a failure removes only that attempt's files; the editor is only asked `inspect_document` and `sync_folder` |
| M-H3 | A publish after bring back uploads only photos whose composition, rotation or Capture One edit changed since, plus new ones | the links `Store::bring_back` writes (`ready`, revision 0, `composition_rev` 0, the stored `retouch_gen`) feed `mechanisms/publish.rs::replacement_candidates` and Upload's `ready` skip; no publish code knows about bring back |
| M-H4 | The screen is never given a local image path whose file is missing | `RowPictures::row_picture`; `Store::bring_back` nulls the retired rows' preview paths |
| M-H1 (H4) | A details-only run never touches media | `publish_items.details_only` (decided at confirmation, read on every resume): `prepare`/`upload` do nothing, `update` skips `update_gallery` and every media-list write (`services/publish.rs`) |
| M-H5 | "Delete session" never touches the shop or Pricing | `services/storage/session_delete.rs` (no adapter call); `RemoteItems::forget_item` removes only cache folders |

## Conversations rules CR1–CR6 (book `09B` §10 rules 1–6; `docs/implementation/master_plan_conversations.md` §3)
| # | Rule | Where it bites in code |
|---|---|---|
| CR1 | Session Manager writes to Pricing only the photographer's replies and "Mark answered" | the port has two writing methods (`post_message`, `mark_answered`); the adapter issues only `POST …/messages` and `PATCH … {"status":"answered"}`; `post_message` is called only by the flush inside `tick`, `mark_answered` only by `ConversationsService::mark_answered`; `reply`, `retry`, `discard`, `view` and `attachable` never call the provider |
| CR2 | The API key lives only in the Keychain; never printed, logged, exported, or sent anywhere but the configured server | `KEY_ACCOUNT` through `SecretStore`; `RedactingSecrets` registers it with `add_secret`; DTOs carry `key_saved` only; `PricingRequest`'s `Debug` hides the bearer; `FakePricing` records `authorized`, never the value |
| CR3 | Deleting a session never touches Pricing nor the local copy (conversations are keyed by SKU) | migration 019 has no session/item/photo column; `session_delete` makes no provider call |
| CR4 | Opening a conversation never moves the capture folder (C4) | `features/conversations/visit.ts`: route and visit are one state changed only by `visitStep`; `App.tsx` hands `useCaptureTarget` (the only caller of `activateSession` / `deactivateSession`) `captureTarget(state)` = the visit's capture while visiting; no backend read of a visit (`session_get`, `conversation_get`, `conversation_attachable`) touches the active session (`c4_conversations_visit::c4_c8*`) |
| CR5 | Pricing down or the key missing never blocks or slows another screen | the pull runs on `conversations_background`; `connection()` never takes the lane; commands run in `spawn_blocking`; no request without `ready` (MC-C1.1) |
| CR6 | No duplicate replies: every send carries its `clientMutationId`, every retry reuses it (C3) | the composer makes the id once per press (`crypto.randomUUID()`); it is the `conversation_outbox` primary key and nothing in the backend makes another; `checked_reply` (1–80 characters) and `reply` (same id → the stored row, nothing written); the flush sends exactly the stored id; a `failed` row is sent again only through `retry`, with the same id, never by a `tick` |
| — | No test, session or tool ever calls Pricing or Shopify; sessions never launch the built app in C1–C4 | the adapter is tested over a recording `PricingHttp` and `FakePricing` |

## Price labels invariants M-L1–M-L6 (book `09C` §9; `docs/implementation/master_plan_labels.md` §5; L1–L3)
| # | Invariant | Where it bites in code |
|---|---|---|
| M-L1 | Label state is never stored: markers come from the provider's latest answer or event | `LabelCopy` (memory) in `LabelsService`; the only stored fact is `conversation_sync.labels_access` (whether the key may read labels); `l1_labels_markers::l1_c13f` lists every `label` column |
| M-L2 | Only a run changes anything at the provider, and only from Generate PDF for the products the check just showed | `LabelsProvider::run` is the one writing method and the adapter's only `POST …/labels/runs`; `LabelsService::generate` (`services/label_runs.rs`) is its only caller and takes a **check id**, never product ids: it sends only the kept check's ready items; no command takes product ids for a run |
| M-L3 | One key per chunk, reused on every retry; a double press makes no second run | `generate` makes each chunk's key once (`sm-<uuid v4>`) and stores it with the chunk's ids in the kept check's generation; retries (`RUN_RETRIES`) and Try again send the stored key and ids; a finished chunk keeps its outcome and is skipped; the `running` flag (cleared by a drop guard) makes a second `generate` and a `check` answer `Busy` before any request; keys are never logged (`labels.run chunk= of= items= attempt= outcome=`) |
| M-L4 | A run with a failure is never reported fully generated | `mechanisms::labels::merge_runs`: `total` counts the check's items (check failures included), every product not rendered is in `failures` (with its message) or `not_run`, and `failed_product_ids` lists them; `RunItem.rendered` / `result` are read per item and `lifecycleResult` tolerantly, so a run that marked products is never a `BadReply` |
| M-L5 | Labels never write to Shopify; the key is never logged | label calls use the conversations key closure and bearer header (CR2); log lines `labels.access`, `labels.status asked= answered=`, `labels.events changed=` carry no key, URL query, SKU or title |
| M-L6 | Without a key, a matched store and `labels:read`, no label call is made | `LabelsService::allowed_store` (connection `Ready` with a store, access not `denied`); `connected()` is the only call that ignores a remembered `denied` (one templates read per Test connection / Save key) |

## Public repository: what must never be committed (`CLAUDE.md`; master plan §3 "Camera hard rules" and "Secrets"; `native/camera-sidecar/README.md` §Never commit; `.gitignore`)
- Any Sony SDK file: headers, `*.dylib`, `CrAdapter/`, the `CrSDK_*` archive or folder, the lab's
  hand-written `sdk_shim` headers. The SDK lives only on the build machine, outside the repo.
- `.env` files, credentials, tokens, Keychain contents, the Shopify client id/secret, the shop
  domain, IP addresses, camera serials/ids, SSH/camera fingerprints (`*.fingerprint`).
- Runtime data: databases, logs, previews, photos (`data/`, `*.db`, `*.log`).
- Generated artefacts: `apps/desktop/src-tauri/binaries/` (the sidecar), `target/`, `node_modules`,
  `.pipeline/`, `vendor/`, `CrSDK*`.
- Secrets never appear in logs, fixtures, handoffs or narratives either (master plan §3; `12`
  rule 8). Register every new secret with `psm_infra::logging::add_secret` so the log redacts it.
  Use placeholders such as `<shop>.myshopify.com` in docs.
- **Live measurement lines (CR5 LM0):** each hop of the live picture logs a **summary every 10 s** (`liveview.stats`,
  `live.source`, `live.link`, `live.viewer`, `phone.client_stats`) plus one line per viewer open/close, frame-size
  change and live-view stop; **never a line per frame**. No such line holds an IP address, SSID, BSSID, MAC address,
  token or path (interfaces by name, `en0`); CoreWLAN's `ssid`, `bssid`, `hardwareAddress` are never called. A phone
  text that breaks LM6 is counted (`client_rejected_10s`) and dropped, never logged verbatim. Measuring never changes
  the live picture (pacing, hub, phone timings and reconnects are untouched).

## Camera hard rules (owner 2026-11-06; master plan §3; book `10E`; narratives P52–P57)
- Never change the camera's network or FTP settings; the app only reads/verifies the store
  destination the sidecar sets for a session (`10E` MC-31).
- Never delete a file on the camera.
- Never kill `ptpcamerad` or any other process. `infra/processes.rs` is read-only by design (M39).
  **M39 read with D29 (CR18 LO, IN4):** the one exception is **our own camera helper of an earlier run**: before a camera
  runtime starts its first helper, every process whose argument line begins with `<data root>/camera/sony/<one
  segment>/camera-sidecar` (then the end or a space) and is not this process is ended (SIGTERM, 1 s, SIGKILL;
  `camera/leftovers.rs` + `infra/process_end.rs`). Never by a name alone, never a helper under another data folder (a
  sibling whose name begins with ours included), never the copy inside an app bundle, never Capture One or any other
  app. The installer (`tools/release/install_session_manager.command`) ends only Session Manager (the process started
  from `<Applications>/Session Manager.app/Contents/MacOS/`, or the bundle id's pid) and our helper by the same rule.
- Capture One is quit only by the take-back sequence (`direct/take_back.rs`: ask it to quit through
  the dictionary, wait, never kill), and only when the preconditions hold. Nothing else quits it.
- Live view is in scope (book `10J`, ratified 2026-11-26). The app may write only the settings live view needs
  (none on the a7R V) and the focus point from a tap (`AF_Area_Position`); **never exposure mode**, network or FTP.
  Focus runs on its worker and capture on the command loop, never on the live-pull loop. A camera session is always ended
  cleanly (quit/disconnect), never cut off: an abrupt stop left the camera's USB session half-open in the lab.
- The sidecar's one camera-write entry takes only StoreDestination, FocusPoint, HalfPress or
  ShutterRelease intent. Focus never changes Focus Area; a non-movable area is reported and no
  write follows. The sidecar reads Focus Area: only Flexible Spot sizes, Expanded Flexible Spot
  and their tracking variants permit a phone point; Wide, Zone and Center refuse it even if the
  position property reports writable. An active focus is cancelled on quit; workers join before
  the SDK disconnects.
- The automated suite never needs the camera, Capture One, Shopify or the network (flow §6A;
  master plan §3 "Hardware"); the sidecar in tests is `testkit/src/bin/fake_sidecar.rs`.
- No `implementer: fable` on camera phases (owner).

## Research hard rules (book `08A` §2 HA1–HA6, same standing as H1–H8; `08B` MC-A1…MC-A12 with changelog 12–18; `docs/implementation/master_plan_research.md` §3; `docs/process/flow.md` §10)
| Rule | Source | Where it bites in code |
|---|---|---|
| Research never writes a field holding a `human` value or an `ai` + `accepted` value, and never suggests again a value the person cleared | HA1, MC-A1 | `crates/research/src/writes.rs` (the one door), `rules/write_table.rs::decide_write` |
| Never-written fields are never asked for, suggested or paid for: the Product step/group, media-list, reference, rich-text, money and rating types, non-writable fields, the product title; **and every key not in `research.fill_keys`** (empty by default) | MC-A1; 08B changelog 17, 18; R13 plan "supersedes" | `rules/write_table.rs::never_written`, `rules/confidence.rs::field_class` |
| A designer, maker or other attribution value is never above `low` on visual similarity alone; for an attribution field **no page of the owner's own shop is evidence** at any level | HA2, MC-A4; R11 plan "supersedes" (08B changelog 12, 14) | `rules/confidence.rs::decide_attribution`; `attribution_keys`, `extra_shop_hosts` |
| No RAW and no `deleted` photo ever leaves the Mac; every image sent is recorded against a run **before** the request leaves | HA3, MC-A5 | `images.rs` (`ResearchImage` has no public constructor), `gateway.rs` (`research_outbound` rows) |
| Without a key, a network or an integration every other part of the app works as before; research says why it does not run | HA4, MC-A6 | `App.research: Option<…>`, commands answer `research_unavailable`, `rules/run_rules.rs::first_failing` |
| No model name, vendor name or reseller domain as a literal in `crates/core` (or a core table); literals live in `crates/research/src/{adapters, config.rs}` and the tool | HA5 (H7); research master plan §3 | every provider/model/effort string is opaque in `ports.rs` |
| A run never spends more than its cap; a day limit stops new calls. Money is integer micro-USD, never floating point | HA6, MC-A8 | `rules/cost.rs` (`next_call`, `day_spend`), `gateway.rs`; settings `max_cost_per_run`, `max_cost_per_day` |
| An unchecked suggestion reaches the shop only at `medium` or `high` confidence and only inside a confirmed publish (H1); a `low` one never, **unless its field or text is trusted** (UCi: a trusted suggestion is sent at any confidence; a writer text still `low` is not trusted); a conflict holds its item at `held` until resolved, trusted or not, without blocking Confirm or other items | `08A` §7, §7B, MC-A10 (amended E41) | `crates/core/src/mechanisms/publish_partition.rs`, `services/publish.rs` |
| Whether a suggestion waits for review is decided only by `mechanisms::review::waits_for_review` (UCi): every count and list (research `to_review`, the publish withheld list, Accept all, `AttributeValueDto.waits_for_review`) reads it; no second rule in Rust or TypeScript | `08A` §7B "one predicate"; master_plan_uc_review §5 WR | `crates/core/src/mechanisms/review.rs` |
| Research writes are not undo steps; the person's actions on them are, and each writes a feedback row | MC-A12 (05A MC-30) | `services/attributes.rs`, `services/history.rs`, `research_feedback` |
| Runs are created only by "Arranged — next" (and the publish preview's marking) and by Research / Run again; never by a photo change, a settings save or entering keys. A19: arranging starts research at most once per session (only while no run is queued, running, finished or stopped at the cap; a failed or cancelled one may be retried) | 08B changelog 7, 13; R11 plan "supersedes"; changelog A19 | `runs.rs` (`arranged`, `run_again`; `session_changed` creates nothing) |
| App keys live only in the Keychain (through `ports::secrets`); the tool's keys only in the owner's env file outside the repo, read from the environment. No key, and no URL carrying one, in a log, fixture, evidence doc, handoff, recording, export or commit; recordings and exports are scanned before they are written (fail closed) | research master plan §3 "Keys"; MC-A9, MC-A11 | `rules/calls.rs::redact`, `gateway.rs`, `export.rs`; tool `recording.rs` |
| The search window's page webview (A12) is untrusted: it may load only public http/https pages in any frame (never the app's origins, localhost, the local network, `file:`/`asset:`/`ipc:`), no capability names a remote URL, so a page can call no command; the app's page only *asks* it what is selected and checks the answer. A field write or an AI call happens only from a click in the app's own page; Ask AI only suggests (A12) or answers in words (A18, nothing written: a value it found is written only when the owner taps it, as a person's edit). Menu zoom keys reach the page only through the app (A18 `search_zoom`). Native WebKit magnification adds no script or capability (CR2). The script every page frame runs (A14 `page_popups.js`) may only turn "open in a new window" into a navigation of the page itself: it reads nothing and calls nothing in the app | owner corrections A12, A14, A35 (changelog A12, A14, A35) | `src-tauri/src/search_window.rs` (`allowed_navigation`, `parse_selection_report`, `new_window`, `popup_script`, `allow_magnification`), `src-tauri/src/page_popups.js`, `capabilities/search.json`, `commands/search.rs` |

The source-link write is triggered only by a click in the app's own search page. A remote page cannot call `search_keep_link`.
| No stored text names a photo by its id, a position or a call index: a mention is the token `[[photo:<id>]]` (every model text we store passes `map_mentions`; our own step texts write `mentions::token`), shown in the UI as a chip with the photo's current number | changelog A35 (5); corrections master plan §5 PM1–PM5 | `crates/research/src/rules/mentions.rs`, `stages.rs`, `decide.rs`, `writer/run.rs`, `writer/note.rs` |
| Paid AI cost is never lowered (CR4, A35 (11)): the cost ledger `research_call_costs` is never deleted from; retention and "Delete session" only detach its rows (NULL `call_id`/`run_id`/`session_id`, a `deleted_session` number). Settings → AI spending and today's spend for the day limit read the same ledger rows and nothing else | changelog A35 follow-up (11); corrections master plan §5 SP v2 | `crates/research/src/{store.rs, schema.rs, spending.rs, runs.rs}`, `crates/infra/src/sqlite/session_delete.rs` |
| One numbering (CR4, A35 (10)): a request lists photos by their PN1 label only (no `index` or position), and every photo the model names in its answer (a read's `photos`, `marking_photos`, a Condition note's `photo`) is a label mapped through the call's table of the photos **sent**; a number or a label not in that table names no photo. A photo look (Observe, Condition) is reused only from a run of the same `INSTRUCTIONS_VERSION` | changelog A35 follow-up (10); corrections master plan §5 EK1 (amended), EK1A | `crates/research/src/stages.rs` (`photo_of_label`, `reads`, `parse_note`, `Ctx::reuse`), `adapters/openai/schema.rs` |
| The evidence kind of a research value (`ai_evidence`: photos, label in a photo, listings, selected page) only says where the value came from: it never changes a written value or its confidence (MC-A4's tables are unchanged), and it is written and cleared exactly where `ai_reason` is | changelog A35 (6); corrections master plan §5 EK2; 08B MC-A4 amendment | `crates/research/src/rules/evidence.rs`, `rules/confidence.rs`, `writes.rs` |
| No suite calls OpenAI, a search vendor, a listing site or the shop. Real calls happen only from the tool, run by the orchestrator or owner, under a `--ceiling-usd` the plan names | research master plan §3 "Rule 9", "Spending ceilings" | adapters are tested over `fakes::FakeResearchHttp`; the tool tests over their `Stub` |
| A fixture whose shape a provider owns is a sanitised capture written by the tool (`crates/research/fixtures/<provider>/`), never typed by hand | research master plan §3 "Rule 17" | `crates/research/fixtures/README.md` |
| Isolation: the research crate never depends on `psm-integrations` or the desktop crate; app code uses it through `ResearchApi` and the wiring in `crates/integrations/src/lib.rs` | flow §10; research master plan §3 "Isolation" | `crates/research/Cargo.toml` |
| The research schema is never a numbered migration: `SqliteStore::migrations()` is not edited for research. A later numbered migration that recreates `attribute_values`, `publish_items` or `sessions` must carry the research columns | research master plan §0, §6.4 | `crates/infra/src/sqlite/ensure.rs`, `crates/research/src/schema.rs` |
| Research tests: rules as inline unit tests in `crates/research/src/rules/`; engine behaviour in `crates/research/tests/engine/<stem>.rs` and tool behaviour in `crates/research-tool/tests/tool/<stem>.rs` (**both `autotests = false`: a file needs its `mod` line in that folder's `main.rs`**); app-seam behaviour in `crates/testkit/tests/suite/research/<stem>.rs` (listed in `research/mod.rs`). Tests are named after their criterion row (`a07_c1a_<slug>`) | research master plan §0, §6.1; flow §10 | — |
| Research track documents stay apart: `STATUS_research.md`, `backlog_research/<milestone>.md`, `phases_research.txt`, the Tracker line in each `plans/R*.md`. No `implementer: fable`; projection only where a plan says so | research master plan §0, §3; flow §10 | — |

## The shop's values (CR17 SH2; book `09` amendment 2026-12-01, `08A` §7 (b))
- A person's value (typed in the form or the New session step) and a review decision (accepted, cleared) are never
  replaced by a shop read. A shop value fills every other field of a linked item, and an open AI proposal keeps the
  person's review and shows the shop's value as its "before". The only code where this happens is
  `AttributesService::apply_remote`; the pick, the form and research's run start all reach it through
  `read_integration_values`. Nothing is written to the shop by a read.

## Writer hard rules (book `08C` §2 HW1–HW7, same standing as H1–H8; `docs/implementation/master_plan_writer.md` §5 WC1–WC8)
| Rule | Source | Where it bites in code |
|---|---|---|
| The writer never overwrites a `human` or accepted `ai` text and never re-suggests a text the owner cleared or kept the previous over; it writes only its requestable text keys (research still refuses all of them) | HW1, WC4 | `crates/research/src/writer/writes.rs::write_text` over `rules/write_table.rs::decide_write` |
| `items.title` changes only by the owner's action: a title suggestion is an attribute row until accepted; the publish partition never freezes a `product.title` row (the title sent is `items.title` frozen at confirmation) | WC4.7, WC4.8 | `crates/core/src/services/attributes.rs` (`accept`, `accept_all`, `keep_previous`, `clear_title`, `write_title`), `mechanisms/publish_partition.rs::partition` |
| Every claim comes from a `fact` field or the note; the post-check flags names, years and models absent from them | HW2, WC2, WC5 | `writer/input.rs::build`, `writer/postcheck.rs::check` |
| What the owner decided is never questioned again; a dismissed or answered finding never comes back | HW3, WC6 | `writer/safeguard.rs::filter`, `writer/note.rs::reviewed` |
| A writer request carries no image | HW4, WC7 | `writer/run.rs::call` (`images` empty) |
| Texts never mention AI, the writing process or the shop's values | HW5 | the shipped instruction (`writer/defaults.rs`) |
| Writer calls are recorded, costed and day-capped like research calls, and exported | HW6, WC7 | `gateway.rs` with `Stage::Write`, `export.rs` |
| Without a key, network or integration the writer says why and everything else works; an automatic request ("Next to review", "All checked") never shows a toast and never holds up the owner | HW7, WC3, A19 | `writer/run.rs::writer_block`, commands answer `research_unavailable`, `requestTexts` in `features/sessions/reviewQueue.ts` |
| At most one `write` run queued per session; none while research or a look runs on the session; automatic origins create at most one per session | WC3 | `writer/run.rs::request_decision` |
| The lengths are never typed into the instruction: they come from the stored `Lengths`, sent after any instruction, and the post-check reads the same numbers | 08C §7A.1, WL | `writer/defaults.rs::lengths_text`, `writer/run.rs::instructions_text`, `writer/postcheck.rs::length` |
| The retry never pads: a description below its minimum is no hit | 08C §7A.1, D-R7 | `writer/postcheck.rs::length` |
| Never ask about the item type, measurements or research values (nor a question about no field, nor a condition field at its shop default) | 08C §7A.3, NA | `writer/safeguard.rs::filter` N1–N4, keys from `writer/run.rs::execute` |
| "Notes for the publisher" (`local.writer_note`) is never published, never researched and never a writer field; it reaches the writer as `owner_note` and its facts | 08C §7A.4 | `rules/write_table.rs::never_written`, `writer/input.rs::visible_of`, `writer/run.rs::check_context` |

## Current shot and phone rules (book 10J MC-LV3, 11 §Phone remote; `docs/implementation/master_plan_live.md` §5 CS, PH)
- Every exposure of a templated session is bound **once**, when the camera reports it, to the shot current then,
  inside the ledger worker lock and the same store transaction as its row; a later run never re-binds. A file is
  placed by its binding whenever it arrives (a late Wi-Fi file still goes to its shot).
- Photos without a binding (shot before LV2, moved or copied in) are never moved by placement; they still count as
  taken. A hand action never changes a binding. There is no refill after a Deny: Retake or a tap chooses the shot.
- The current shot lives in memory only; a session switch or a relaunch starts from the default. Untemplated
  sessions are exactly as P66 (Main, end of the list).
- A reported shutter's container stays taken until its delivered file has become a photo, or five minutes have
  elapsed since the shutter. Filing a file alone never makes that container available to the next shutter.
- Lock order: the store transaction first, then `CurrentShots`' held value — never the other way round.
- Phone: no request without a live pairing reaches a service; every POST names the active session (else 409
  `session_changed`, nothing happens); handlers decide nothing (H8). The token is never logged and never stored
  (only its SHA-256). The phone app uses relative URLs only and no secure-context API (no service worker, no wake
  lock): it runs over plain HTTP on the LAN (card LV3).
- The Mac decides, the phone predicts (CR13 PL2, PL3; book 10J LV-D23). The phone shows its own actions at once,
  worked out by `apps/desktop/src/phone/predict.ts`, which follows the Mac's rules (CS1 `resolve`, CS4 `taken` with
  shots on their way, CS7 `set` and Retake, `move_photo`, `classify_to`, `ReviewService::delete`, the composition
  saves) branch by branch, each citing its rule. It never decides a placement or a refusal for the Mac: the Mac's answer
  and its next views replace the prediction. The committed case file
  `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` is recorded from the Mac's routes by the suite
  (`cr13_prediction_cases.rs`, the only writer) and checked against `predict` by Vitest (`cr13_predict.test.ts`): never
  edit it by hand; a rule changed on the Mac is rewritten there with `PSM_WRITE_CASES=1`, then the phone follows.
- A phone action carries a request id (`X-PSM-Request`) and is acted on at most once per pairing while the Mac
  remembers the id (CR13 RQ); a phone's actions are handled one at a time in arrival order.
- Property rules (CR8 PR4, PR5): a condition that cannot be evaluated (empty, not in the form, kind changed,
  incomplete) holds for no item; a rule never applies by default (a rule without a condition matches nothing). Only
  one rule applies at a time, chosen from the item's current properties at every read (`template_of`), and a change of
  rule never moves a placed photo out of its shot nor rewrites its framing.
- Live logs and the phone's picture (CR6 PB): the phone's picture is paced, never delayed more than 150 ms after a
  frame arrives (`PLAYOUT_DELAY_MS`, a constant); after a stall the newest frame shows. No frame is re-encoded (H3).

## Instant actions, one standard (book `11` "Instant actions, one standard"; `master_plan_corrections.md` §5 IA; CR21)
- Every photographer-flow action is instant by the standard: the result shows at the tap (the Mac's rules, shared
  with the phone), the work runs in the background in the order made, each action once (its request id), a refusal
  undoes only that action with a short reason, and nothing re-reads a whole page per change. Every Mac instant
  command goes through `psm_integrations::instant::act` (one `action.done` line each). Not made instant (IA10):
  publishing, export, research runs, the camera's capture, Capture One's own work, the shop's reads and writes, AI
  calls, deleting a session, Settings saves other than the template editor.
- **One lane per subject (CR22).** `session:<id>` (review actions, reorder, move, copy, template drop, framings),
  `template:<id>` (the template editor and its sets), `form:<item>` (the AI review decisions and the form dialog's other
  writes): one action at a time per subject, in the order made, each with its request id; never awaited by the UI. A
  newer action replacing an unsent older one on the same thing (a photo's framing, a card's presets, a label, an
  order) withdraws it (IA12). A new photographer action follows `05_working.md` "How to make an action instant".
- **Opening a session reads only what changed (CR22 IA8; since CR29 through the window's client).** A session read
  before in this run shows its kept views at once and is read only when a higher revision was signalled for it;
  starting a session awaits only local steps (a linked item's shop read only where the properties step needs it, SH1).

## Fast data, one understanding (book `11` "Instant actions, one standard" rule 7; changelog E14; `master_plan_corrections.md` §5 ML, OW, KV, KS, QC; CR28–CR31)
Reads are the other half of the instant standard: actions show at the tap (above), data shows at once.
- **The window reads only through `apps/desktop/src/lib/query`** (`useWindowQuery(reads.x(…))`, `keptOrRead`,
  `freshRead`); the phone page only through `phone/query.ts`. No screen keeps its own copy of the app's data, calls a
  READ service in a `useEffect`, or uses `usePageData` (retired). Two parts showing the same thing read the same key, so
  they cannot disagree. `cr30_read_guard` (and its phone half) fails the suite otherwise; an exception is an `ALLOW`
  entry with its reason.
- **A change reaches the screens only through the change messages** (`AppEvent` → `lib/query/bridge.ts`, subscribed
  once per window): a new piece of data that can change has a message (or rides a session's revision) and a bridge
  entry for its keys. A screen never polls for something the Mac can announce; what the Mac cannot announce (listed in
  `bridge.ts`) is read again when its screen opens.
- **An older answer never replaces a newer one** (`lib/query/revisions.ts`: `keepNewer`, `revisioned`); the phone starts
  over on a reconnect to a relaunched Mac (QC9).
- **An action's shown result is published, never written over a kept answer** (`publishShown` / `useShown`, QC5);
  a write's own answer updates its keys (`writeAnswer`) or invalidates them (`writeChanged`). Nothing read from the
  client is used to write (KS5).
- **Never hold the app's data across a slow step** (Capture One, the camera, the shop, the network, an AI call): read
  what you need, release the connection, then do the slow step. `store.held_across` in the log is a defect (OW4); a
  screen's view is built under one connection use (OW1).
- **Every unpublished session is kept ready in Rust** (`crates/integrations/src/kept.rs`, `AppHandles.kept`): the Mac's
  open and the phone answer from it; a new per-session view the screens open on joins it (KV) and is marked stale by
  the hub's change messages. Nothing kept is used to write (KV6).
- **Measured:** a new screen writes `screen.shown` and its reads `view.read` (`05_working.md` log table), so a slow one is
  found from the log, not guessed.
- Never instant (IA10) still holds: publishing, research runs, the capture, Capture One's own work, the shop, AI calls
  keep showing their real progress.
- **One set of actions for the Mac and the phone (book 10J LV-D26 (7), changelog D32; CR23–CR24).** An action both
  screens offer lives once, Tauri-free, in `psm_integrations` (sessions: `session_actions` — search, open, leave,
  finish, start); the Mac's Tauri command and the phone's route are thin callers of the same function, with the same
  `action.done` line and the same refusals. Never write a second copy of an action for one screen. An action one side
  takes moves the other side by an event or an answer, never by switching again; a new phone capability is a new
  route plus a `FEATURES` entry (older phones and Macs keep working).
- A SKU proposal never waits for Manager. Its lookup skips an unavailable or waking Manager and leaves the dialog search untouched (05B MC-22 amended).
- **A framing is made on a frame and fitted to the stored one (changelog D33, 10G §16; CR25).** The photo's frame
  changes under the person (preview → Capture One's full photo, of varying size): a framing save carries the frame it
  was made on (`made_on`) and the server refits it to the stored frame before validating; a frame change is announced
  so open editors follow it. A shape or split is never refused because the frame changed; a refusal logs
  `composition.refused` with the photo and both frames.

## Dimension illustrator rules (book `08D`; `docs/implementation/master_plan_illustrator.md` §5)

- **One size function (DS1).** A view's confirmed `Drawn at` fields are interpreted only by `mechanisms/drawing_size.rs`. Each side is summed in centimetres before rounding once to tenths. An absent, invalid or zero scalar field is missing; a list with a valid zero count contributes zero. A side whose total is zero is missing. A field left out of the effective set guide makes that view not set up for sizing while its stored confirmation remains.
- **A line's name for the owner is the Lines list's** (CR43): `place::line_name` uses the fields' labels from `ResearchService::field_labels`, never an empty labels map. Every new place that names a line uses it.
- **Lines (CR36, `08D` §21).** Extension lines never cross the piece: they start a small gap outside the drawing's outline, and the measured ends never move. A line is drawn Outside (beside the outline, with extension lines) or Across (on what it measures, no extension lines, no row taken); gap lines are Across by default, at a height in the opening. A sum line is never drawn while a member has no value (the card names it), and any member's change redraws it with no call.
- **A delivered drawing changes exactly when its sheet key does** (DS7, book `08D` MC-DI11, M-DI13): the key holds everything the 1600 × 1600 PNG depends on, and only `sheet_plan.rs` composes and stores one. The drawings of a session are planned together and change in one transaction, or none does; it costs no call and approval stays. A published session never follows a guide, setting or version change; a value, point, framing or drawing change puts all its drawings on the sheet together, never one of them, and never while a publish is under way. What the app shows of a delivered drawing (the large view, its highlight, Place points, As published and Try on) is that sheet (DS8); reference drawings, example drawings and the measuring page keep the drawing's own shape. The `illustrator.export` setting is read past, never refused, and no save keeps it.
- **On the sheet, sizes and positions are fixed** (DS4, book `08D` §32 points 8–10, MC-DI9, MC-DI10): numbers 68 px Inter Medium, lines 4 px and rows 80 / 60 + 90 px whatever the piece's size; the guide's `distance` is stored but not used there. A standing view has one bottom line; further bottom lines go to the top. Numbers are measured from the shaped text (never the old 0.42, 0.55, 0.70 estimates) and never touch the piece or another number; a group's scale is lowered in whole hundredths, one by one (never by halving), until every drawn view keeps 100 px from the edges. The old composition (`compose`, `layer`) keeps its own sizes; changing a helper it shares with the sheet must leave its output byte-identical (`cr36`, `cr39`, `cr40`).
- **Numbers come only from fields.** A drawing's numbers are the item's Dimension values at the time it is composed
  (`values_snapshot`); the illustrator never reads a number from an image or a model answer and **never writes a value**
  (`attribute_values` is read only to it). A changed value redraws the sheets it is on, or sizes, without a call (DI5.7, MC-DI11).
- **Nothing is paid before a view can be sized** (DS6, book `08D` MC-DI12, M-DI14): every path that queues an illustrator run or composes a delivered file asks `SessionSizes` first; the state is derived when read, never stored. A drawing whose view waits is kept but never sent, and an error while asking stops the publish.
- **A line with nothing to draw never blocks a drawing** (E22, book `08D` §22; since DS6 only for a line that is not the view's size: a missing "Drawn at" value makes the view wait): a line whose measurement has no value (a sum: any member) or that is left out is not asked, not drawn and never makes a drawing Needs points; its value coming later places it (rule lines with no call, a call line by one place run); "Not on this piece" is only for a measurement that is not required, kept until its guide line changes; publishing never looks at it.
- **Example lines (VA5a).** A ready view example lets the `example` call place its lines on a new piece after spots. Human points take precedence over model points, then rule placement. Model ends are accepted only on the piece outline; an unusable answer leaves the line asking for points. A line the call did not find is asked again only when that line's own spec (its ends or their words) changes, never because another line of its view was edited (XC.4, VA5b). Try on writes its result only to the render cache, never to the piece's drawing or illustration row.
- Every illustrator call goes through the call gateway (`CallGateway::call`), never a provider directly; no run writes or
  removes `human` points (DI2.7). A drawing reaches the shop only through an approval: by hand, or by the publish
  confirmation, which approves in its own transaction exactly what it freezes (E25, book `08D` §25; CR42). Needs points,
  drawing, out of date, failed and removed are never approved by publishing.
- **A line's side may be Beside the part** (E23, book `08D` §23; CR39): decided per piece by the app from where the
  line's ends landed (a whole-piece line from where the piece reaches furthest), the fallback in the middle fifth,
  never with a call; kept with the ends; a switch never asks again and never touches a published drawing.
- **Where lines cross, the guide line is cut** (E24, book `08D` §24; CR40): a gap of 2.5 line weights each side of the
  crossed stroke's middle, no mark; the longer of two crossing guide lines yields (the later line on a tie), a guide
  line always yields to a dimension line, tick or number; dimension lines, ticks and numbers are never cut; the app
  never moves a line for a crossing; Settings says which lines cross (the example drawing, Try on), shooting never does;
  no call.
- Two lines of a view never share a side and row; the drawing stacks older rows outward. A move onto an occupied
  place is refused instead of replacing either line.
- **A published session is never drawn on its own** (E16, book `08D` §18 rule 1; CR33 PD1): automatic illustrator work
  (the start-up scan, a photo's arrival, the quiet timer, a line change's `place` run) never starts a run for a session
  with `published_at` set; only a person's Draw, Redraw, Send back, tap the piece or Use other attempt does. The no-call
  line and value redraws (and Place points) go on.
- **Lengths are centimetres** (E17, book `08D` §19): a `decimal` or `decimal_list` field in a Dimensions guide is a
  length in cm (no unit is looked up); research converts a found length to cm, never stores it as found. A list is
  drawn by one repeated-parts line whose part count must match the entries; a count is never guessed (a mismatch asks
  for points), and AI never fills a list.
- **View setup (VA3a, `master_plan_settings.md` §5 EX, SR, DR).** A view's example drawing is made only when the owner starts it (`view_example_make`: New view's Create, the shot change, Redraw example, Make the example drawing, Try again); changing a shot's example photo, a set or a guide line never makes or remakes one, and a made one is never retried by itself (the check's findings are kept as its reason). Settings' AI calls are `setup` runs of session 0, finished, through the gateway: they count in the day's, the month's and the total spending and in the day limit, and are never listed among the costliest sessions. The example's input is the owner's file (`EditSource::File`, no `research_outbound` row). Line drafts are never read by research, publish, sets or `illustrations_list`; only `draft_confirm` turns one into a guide line.
- **A Settings save of a guide tells the illustrator** (CR41): every saving command in `commands/dimension_guide.rs` uses `guide_save`; a new command that writes a guide or its lines calls `guide_saved` with the guide’s item type after success. Reads never do.
- **A view is read through its home (CR38).** Resolve its guide with `view_guide`, including a set’s own views; resolve its shot’s photo through the set’s effective template. Looking only in `dimension_guide_views` misses set views.
- **Setup answers (VA4a).** The assistant proposes or asks on a draft only; Accept confirms into the guide. `setup_schema()` and `accept_answer` must agree. A field, sum, repeat kind, question, offered shop field or end outside the drawing that fails its check leaves the draft unplaced with “The assistant’s answer could not be used”; it is never guessed. The Rust `snap_end` and the page’s `snapEnd` share `snap_cases.json`.
- **The Views page (VA3b, book `08E` VA-D9–VA-D11, `master_plan_settings.md` §5 EX.6, DR, UD).** In the window the
  example drawing is made from exactly five places, all through `ViewsPage.tsx` `makeExample`: New view's Create
  (when no free drawing was chosen), a shot change to a shot the view has no drawing of (or a failed one), Redraw
  example, Make the example drawing, Try again. Opening a view, choosing a set, drawing or changing a line, "As
  published" and undo never make one. **Settings lines are drawn on the example, never typed:** a line's place is
  its two ends on the drawing (a drag, or its dots), its measurement is picked from the guide's measurements; there
  is no form for a line's rule. Every write of the page goes through `change` with an inverse or clears the undo
  stack (UD.4, UD.5); in a set only the set's commands run.

## Stack and boundaries (`CLAUDE.md`; book `11`; master plan §6.1)
- The reusable dimension illustrator engine (`crates/illustrate`) knows no Session Manager type and depends on no `psm-*` crate (HD7, book `08D`).
- Rust is the backend. **No Python in the product** (`11` §Processes: a Python sidecar only for a
  demonstrated need; none exists). `python3` is used only by the pipeline runner's template rendering
  (`tools/pipeline/run_phase.sh`), never by a build or by the app.
- `psm-core` depends on nothing above it; services depend on ports only; `infra` and `integrations`
  implement ports; `psm-desktop` commands are thin.
- No Tauri `invoke` from components: `services/*.ts` over the generated `bindings.ts`, which is
  never hand-edited (master plan §6.1, §6.7).
- Capture One Pro 16.8.6.25 is the only tested version; property names come from the sdef and the
  VERIFY items in `docs/intention/evidence/capture_one_16.8.6.md`.

## Persistence rules (master plan §3, §6.5, §7.3)
- Migrations are never rewritten once a checkpoint commit contains them: add the next numbered file
  and its `M::up` line (`crates/infra/src/sqlite/store.rs`).
- Tests open SQLite only inside a `TempDir`; the configured database is never touched by tests.
- `settings.json` stays user configuration; app state goes to the `settings` table. Secrets other
  than the Shopify client pair are Keychain only (`12`; `10E` R-I21).
- Derived values (session status, counts, fill counts, the publish summary) are never stored
  except as frozen into a confirmed run (`05` §Facts vs derived).
- **Every query the app runs passes the plan check** (book `11` "The app's database stays fast as it
  grows" rule 1; CR32 DB1): `cr32_query_plans` asks the bundled SQLite for the plan of every SQL
  literal in `crates/{core,infra,integrations,research}/src` and `apps/desktop/src-tauri/src` on a
  year-sized database (3,000 sessions, 60,000 photos, 400,000 jobs). A read of a whole growing table
  (`SCAN <table>`, whatever follows) or an automatic index fails it, unless `ALLOWED` names the
  statement with its kind (`List` a list shown on purpose, `Start` once per start, `Housekeeping`
  the housekeeping thread, `Report` a total over every row) and reason. Nothing asked during work
  (an arrival, a render, a job claim, a screen's view, an action, a phone route) is allowed: it gets
  an index (`023_query_indexes.sql`'s successor, or the ensure step that makes its table) or a
  rewrite. A statement the check cannot plan (a runtime `{table}` / `{filter}`) is listed in
  `UNEXPLAINED` with its reason; nothing is skipped silently.
- **Jobs are kept only as long as they are useful** (rule 2; CR32 DB2): `SqliteStore::clear_finished`
  removes `done` / `failed` rows older than two weeks (`CLEAR_AFTER_MS`) and hook-log rows
  (`capture_events`) of the same age, in batches of `CLEAR_BATCH` rows examined, one transaction
  each. `queued` and `running` rows are never removed. Kept: K1 the export of a session not settled
  (settled = published and unchanged since), K2 an export a `publish_export:<item>` setting names,
  K3 a `publish_step` of a publish item not `done` / `cancelled`, K4 the newest row of its (kind,
  target) for a file of a photo of a session not settled.
- **A question about the past reads the result, never a job row** (rule 2): the photo's hash, the
  preview's file. A job row is read only while `queued` / `running`, by id while two weeks old, or
  when K1–K4 keep it (e.g. the arrival's hash question asks for a hash waiting or under way; a
  finished one shows in `photos.raw_hash`).
- **A retry reuses its row** (rule 3; DB3): `new_render_job` takes the file's newest `done` /
  `failed` `render_preview` row back (`running`, error cleared); a `queued` or `running` row is never
  taken.

## The naming registry is binding (master plan §6)
Crate, module, table, column, enum, error code, health code, command, event, settings key and test
names are those of master plan §6.4–§6.11. A new name is added to the registry in the same change
(fold-back rule, master plan §2: semantics → book + changelog; skeleton/environment → master plan;
phase-local → plan file). Known registry gaps are recorded in `backlog.md` ("book and registry drift").

## Tests (`docs/process/flow.md` §4, §4A; master plan §3, §6.9)
- One behaviour test per criterion row, at the boundary the row names (service call, command
  handler, produced file, stored state, calls a fake adapter received), asserting the exact outcome.
- Unit tests only for core mechanisms a plan lists by name, inline in
  `crates/core/src/mechanisms/<m>.rs`, named `mc<n>_<slug>`.
- Never: internal call counts, private helpers, generated SQL, mocks of internal collaborators,
  snapshots of internals, "tests for confidence". The over-engineering test: a test that must change
  for a reason other than the behaviour changing is the defect.
- No mutation regime; reviewers never edit production code to see a test fail.
- Behaviour tests live in `crates/testkit/tests/suite/<phase>_<slug>.rs` **and must be listed as
  `mod <stem>;` in `crates/testkit/tests/suite/main.rs`** (`autotests = false`): an unlisted file never
  runs and nothing warns (P70). Tests share one process: no environment variables, current
  directory, global subscriber, fixed ports or fixed temp paths; a test that needs process-wide state
  wraps its body in `psm_testkit::isolation::in_own_process`.
- Test runs: while working, only the phase module (`cargo test -p psm-testkit --test suite <stem>::`),
  the changed module's unit tests, the touched UI test files; the full gate **once** at the end.
  **One cargo command at a time, never two in parallel, never piped into `head`** (a cut pipe leaves
  cargo holding the build lock). The reviewer by default runs no full suite.
- `FakeEditing` is the real Capture One adapter over `FakeCaptureOneScripting`; never a second
  `EditingProvider` implementation (master plan §7.5).

## Commits and pushes (`docs/process/flow.md` §8; STATUS 2026-11-11 11:00 and 11:40)
- Implementer and fix sessions commit `CHECKPOINT (not approved):` of their perimeter only; the
  runner commits prompts, handoffs, narratives, state and the `APPROVED <phase>` commit.
- **Commit only named paths** (`git commit -- <paths>`); never `git add -A` or `git commit -a` while
  a phase runs (two orchestrator commits swept in-progress code and do not build).
- Nobody pushes but the orchestrator, at the end of a run. Never push from a phase session.
- Phase perimeter: touch only the files the plan lists (plus its named test files); a new file is
  declared under **Deviations** in the handoff (master plan §3).
- No questions during a phase: an open choice is the smallest option consistent with the cited
  chapter, recorded under **Assumptions**; `BLOCKED` only for a plan/book contradiction or an
  impossible task (flow §6).

## Design and UX rules (`docs/intention/evidence/design_handoff.md`; `claude_design/`)
Field kinds, timings (undo toast 4.5 s, crossfade 700 ms), keyboard map, component set and tokens
come from the handoff; `styles/tokens.css` is copied from `claude_design/tokens/tokens.css`. Owner
2026-11-04/05: frontend implementation is not run on Fable; the Tools panel is a left collapsible
panel, the browser stays on the right (`10D`).

**The Settings kit (VA1; book `08E` VA-D1–VA-D4; `claude_design/settings_views/…/SETTINGS_KIT.md`;
`master_plan_settings.md` §5 KT, AS, UD).**
- A Settings page **composes the kit** (`components/settings-kit/`) and defines no variant of its parts: no second
  button, select, list row, floating card, segmented control, switch or menu in a page module. A new need extends the
  kit part.
- **A part the kit lacks is added to the kit** (book `09D` card 7, MG2): generic, named for what it is and not for
  the page that needed it, exported from `index.ts`, styled in `kit.css` with tokens, with its own test in
  `components/settings-kit/__tests__/`; never page-local (`StatusPill` and `SecretField` name nothing of Manager).
- **One primary per context:** a page or a card shows at most one `PrimaryButton` at a time.
- **Redesigned pages have no Save button:** every change saves by itself, `SaveStatus` says so, ⌘Z undoes the last
  change (`useSaveStatus`, `useUndoStack`; a failed save stays on screen with Retry). Pages not redesigned yet
  (`LegacyPages`) keep their behaviour, including the shared form's Save footer and the leave guard.
- **The Assistant is mounted once** (`App.tsx`) and only pages that register show it; it never opens because
  something waits (badge and pill instead). Slate blue (`--ai*`) only for what the assistant did or asks; red only
  for failure.
- A navigation row's `›` is CSS, so the row's name is the category's label (tests and screen readers read it).
- Nothing overflows sideways at 924 × 640: the nav is `clamp(190px, 17vw, 230px)`, the page column
  `flex: 1; min-width: 0`, the page header wraps (LY; checked by reading the CSS and by hand, jsdom has no layout).

## Measuring tape rules (MT1)

Tests and sessions never start a Bluetooth scan or create a BLE manager. Only the tape Settings action starts a scan. The run holder's event observer queues and wakes; it never takes the run lock from an event callback. Every run action resolves the current App handles, including after a settings rebuild.

**A step is its field (DS11, 10I MC-MT17, MC-MT18).** Nothing in the measuring run, its commands, its phone routes or its
screens addresses a step by its place in the list: the attribute key is the address, so a list that moves can never put a
value into another field. The set in use is **chosen again from the stored values** for every action and after every write,
never kept in the run as the truth. Only the Mac says what the list is; the screens never compute it, and where a value may
change it (`chooses_set`) their prediction waits for the answer.

MT5's protocol fixtures are constructed byte by byte from the REEKON SDK facts recorded in `docs/intention/evidence/reekon_t1m.md` (S1–S33). Automated tests exercise `ScriptedLink`; only the owner's hardware check creates a real Bluetooth manager.

**Every Bluetooth step is time-bounded** (UCg, 10I §Corrections 14): a link call of the connect sequence and every
disconnect go through the adapter's `bounded` (`STEP_TIMEOUT_MS`); a new link call does too, or a CoreBluetooth call
without a reply holds the engine and the status hangs. **The adapter never gives up while a run is open**: in the attend
phase no status but `searching` (and `keyboard_mode`, a fault, `bluetooth_off`) is shown and the retries never end; the
60 s fast phase and its end statuses apply only with no run open. `forget` (CoreBluetooth `clear_peripherals`) is never
called while a peer is connected (it would disconnect it silently).
