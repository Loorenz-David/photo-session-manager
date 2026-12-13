# Session Manager — Intention (book map)

**Status: RATIFIED** (owner David Loorenz, 2026-10-24; chapter 16 entry 13)
Owner: David Loorenz. Shaper: Claude (intention-shaper doctrine). Book created 2026-10-24,
replacing the single-file draft of 2026-10-23; backend revised to Rust/Tauri the same day.

## How to read this book

The intention is split into chapters so a downstream session reads only what its task touches.
**This map is the authority on what exists; each chapter is the authority on its subject.** Nothing
is stated in two chapters. When a chapter cites another, it cites it by file name. Chapters are
never renumbered; amendments add lettered chapters (`07A_…`).

Every session reads this map, `book/01_objective_and_constraints.md`, and
`book/14_measurement_ledger.md`. Then only the rows below that match its work. A task that
touches a mechanism also reads its lettered contract chapter (05A, 07A, 10A): the chapter gives
the meaning, the contract gives the exact rule.

| Chapter | Read when your task touches… |
|---|---|
| [01 Objective and constraints](book/01_objective_and_constraints.md) | anything (always read) |
| [02 Product direction](book/02_product_direction.md) | architecture boundaries, "is this MVP?", commercial future |
| [03 Grounding](book/03_grounding.md) | the stack, the two Macs, where evidence lives |
| [04 Workflow and scenarios](book/04_workflow_and_scenarios.md) | user-facing behaviour, acceptance stories |
| [05 Domain model](book/05_domain_model.md) | tables, fields, ownership, facts vs derived |
| [05A Mechanism contracts: core](book/05A_mechanism_contracts.md) | path identity, capture arrival and session attribution, RAW hash, time, position math, dirty, status derivation, export naming, attribute value forms (MC-1…MC-9) |
| [05B SKU generation and change](book/05B_sku_generation_and_change.md) | new-item SKU proposal from a prefix, SKU edits after photos, stored folder key, identity writes at publish (MC-22, owner card 2) |
| [06 Photo review and ordering](book/06_photo_review_and_ordering.md) | capture arrival, approve/condition/delete, undo, order, Original/Adjusted, unassigned, move/copy |
| [07 Session states and publishing](book/07_session_states_and_publishing.md) | status order, ready rule, dirty state, publish steps, failures, local export |
| [07A Mechanism contracts: publish](book/07A_publish_contracts.md) | frozen confirmation, mutation token, resume and idempotency keys, gallery reconciliation, attribute writes and the Shopify type map, damage report (MC-10…MC-14) |
| [07B Retouch after publishing](book/07B_retouch_after_publish.md) | a Capture One edit to a published photo: dirty, revision upload, in-place replacement (MC-21, owner decision I1) |
| [08 Attributes and AI](book/08_attributes_and_ai.md) | attribute schema, field kinds, customize fields, AI suggestions and provenance |
| [08A Research agent](book/08A_research_agent.md) | **Ratified 2026-11-12 on branch `feature/agentic`; inventoried 2026-11-12 (contracts in 08B, amended by owner cards the same day); planned 2026-11-12 (`docs/implementation/master_plan_research.md`, phases A01–A24):** the AI agent that researches a piece and suggests form values: stages, evidence rule for attribution, what may leave the Mac, publish of unchecked suggestions, cost caps, trusted sites, the research record, export and replay (MA1–MA9) |
| [08B Mechanism contracts: research](book/08B_research_contracts.md) | **Contracts ratified 2026-11-12 (owner cards 1–5 and R-IA6…R-IA26):** what a run may write and the cleared set, model output to values, sites and reading order, confidence derivation, research images and the outbound record, run start and queue, stage units and resume, cost and the day, call record and secrets, low suggestions and conflicts in a publish (warning, held item), retention/export/replay, feedback and undo (MC-A1…MC-A12, MA10…MA18) |
| [08C Publication writer](book/08C_publication_writer.md) | **Ratified 2026-11-19 on branch `feature/agentic` (changelog A22); planning next:** the writer that drafts title, description, condition report and search texts from the form and research's product note; the typed safeguard; writing guide; settings (evidence `evidence/publication_writer_research.md`) |
| [08D Dimension illustrator](book/08D_dimension_illustrator.md) | **RATIFIED 2026-12-06 (changelog E8); planning next on branch `feature/illustrator`:** the Dimension guide per item type (dimensions, views, lines, reference drawings; the single home shared with the tape, 10I), the illustrator that draws a transparent WebP of the piece from a template shot with code-drawn dimension lines and numbers, the Dimensions strip, Place points, Send back, approval, publish to a configured metafield (amends 09A M30), detail views and aligned lines (E6–E7), MC-DI1…DI5, M-DI1…DI7; owner cards 1–2 answered |
| [08E View assistant and Settings kit](book/08E_view_assistant_and_settings_kit.md) | **RATIFIED 2026-12-09 (changelog E20–E21); planning next:** the Settings redesign's first page from the owner's Claude Design (`claude_design/settings_views/`): the shared Settings kit and shell, the app-wide assistant, Dimensions › Measurements and Views; the owner draws lines on an example drawing, a setup agent proposes or asks and writes the view's setup, new pieces are drawn by example (new rule `example`); UI by Fable |
| [09 Integrations](book/09_integrations.md) | commerce integration interface, capabilities, the Shopify adapter |
| [09A Shopify credentials and condition field](book/09A_shopify_credentials_and_condition_field.md) | client-credentials token, store switch by settings, the configured condition-photos metafield (MC-23, MC-24, owner answers 2026-10-26) |
| [09B Conversations with Pricing](book/09B_pricing_conversations.md) | **Ratified 2026-11-20 on branch `feature/agentic` (changelog A27); planning next:** the pricer's questions from Beyo Pricing in the session (header chat icon, panel, conversation view, answering), event pull sync, visit-and-back jump without moving the capture folder, sound and Mac banners (MC-C1…MC-C3) |
| [09C Price labels from Pricing](book/09C_pricing_labels.md) | **Ratified 2026-11-23 on branch `feature/agentic` (changelog A33); planning next:** a Labels box in the sessions list backed by Pricing (missing price tags by default, filters, counts, search, pages), Generate / Reprint label from every session's ⋯ and in batches, check with preview, PDFs saved and opened in Preview, label markers kept in step by the event pull (MC-L1…MC-L4) |
| [09D Manager: finding items and the photographer's time](book/09D_manager_items_and_time.md) | **RATIFIED 2026-12-11 on branch `feature/manager-integration` (changelog E31); inventoried 2026-12-11 (§10A, MC-MG8…MG16, M-MG8…MG12, E32; card I1 answered (b), R-MG1…R-MG8 ratified, E33); **built** MG1…MG9 APPROVED 2026-12-12 (`implementation/STATUS_manager.md`), merged to main 2026-12-12; owner corrections E36–E37 built (MGCa, MGCb; `implementation/corrections_manager.md`) and merged 2026-12-12; live checks against a local Manager:** Manager's items in the New session search (transitional, behind an item supplier), the photographer's current activity sent to Manager (task work vs published-item work, heartbeats, takeOver, several Macs), a durable completion outbox after every successful publish with the accurate-time mark, correcting time later, Settings → Manager; waking a sleeping Manager (one shared flow, `X-Beyo-Activity`, no timed calls); Photography never depends on Manager (MC-MG1…MG7, M-MG1…MG7). External contract: `docs/integration-manager-application/` (contract v2, story, wake addendum) |
| [10 Camera and editing providers](book/10_imaging_providers.md) | camera adapter, Capture One events and commands, live previews, rendering |
| [10A Mechanism contracts: Capture One](book/10A_capture_one_contracts.md) | hook install and delivery, render jobs, live-preview staleness, capture-folder switch, document/variant addressing and tags, original preview extraction (MC-15…MC-20) |
| [10B Shape on arrival](book/10B_shape_on_arrival.md) | **retired 2026-11-04 by 10D**; history of the Capture One crop write (MC-25) |
| [10C Capture One set up by the app](book/10C_capture_one_setup_by_the_app.md) | the app's own Capture One session document, launching/opening it, creating and repairing the recipes, next-capture style, front document; how products divide inside Capture One (MC-26, owner 2026-11-03) |
| [10D Composition and framing](book/10D_composition_and_framing.md) | the editor (Compose mode, Tools panel, gestures), the composition values and pixel rule, default shape, Split, the master and output render, outputs in export/upload/gallery/damage report, dirty on composition change (MC-27…MC-29, owner 2026-11-04) |
| [10E Direct camera adapter](book/10E_direct_camera_adapter.md) | Session Manager controlling the camera: the camera sidecar and its protocol, USB/Wi-Fi switching, the FTP receiver, Save-to-PC, the capture ledger and target folder, camera ownership against other programs, camera support packages, Capture One alongside (MC-31…MC-34, owner 2026-11-06) |
| [10F Storage and retention](book/10F_storage_and_retention.md) | **Ratified 2026-11-09, not planned yet:** duplicates after 24 h, no double preview exports, published items cleared after N days (Shopify as the archive; amends H2), a storage budget with a removal order, recipe self-repair. Q1–Q5 answered |
| [10G Shooting templates](book/10G_shooting_templates.md) | **Ratified 2026-11-16:** per item type, containers in final order + shooting order + framing presets; photos fill containers by shutter order on arrival; Condition after the last container; manual changes win (warning, Back to template); Settings as a sectioned drawer. Mechanical, no model |
| [10H Archived and shop-only items editable](book/10H_archived_items_editable.md) | **Ratified 2026-11-23 on branch `feature/agentic` (changelog A32); planning next:** pictures on every sessions-list row and search result (Shopify covers fetched small, on screen only), 25 sessions per page, archived and shop-only items open in the normal workspace, photo edits bring the published JPEGs back from Shopify, publish sends only changes (MC-H1…MC-H5; amends 10F read-only and Q3) |
| [10I Measuring tape](book/10I_measuring_tape.md) | **RATIFIED 2026-12-11 (changelog D34–D38); inventory done 2026-12-12 (D40: MC-MT4…MT14, M-MT1…MT9 in chapter 14); built** MT1, MT1A, MT2…MT5 and corrections MTC1…MTC3 APPROVED 2026-12-12 (`implementation/STATUS_tape.md`; hardware check D43–D45, corrections D46), merged to main 2026-12-13**:** a Bluetooth tape (REEKON T1M, SDK Rev 1.5 in hand) fills the Dimension guide's fields (08D) of the open item through an armed measuring run, from the Mac panel or the phone's Fill item properties page (with the set properties); readings rounded to the nearest cm (D44); list entries from a count field; contracts MC-MT1…MT14, ledger M-MT1…MT9; owner design (Mac popup + phone page), D37; no second-press rule (MT9), one order (MT10), phone keypad typing (MT11) |
| [10J Live preview](book/10J_live_preview.md) | **RATIFIED 2026-11-26 (changelog D18); planning next:** owner phone design "Shoot Companion" folded in (local design folder, git-ignored), one current shot per session (MC-LV3); camera live view on the Mac and on paired phones for matching 10G's template shot, capture and retake (MC-LV3 confirmed) from either, USB and Wi-Fi, no sleep (pausing does not rest the camera); phone app over plain HTTP now (iPhone home-screen app, Android shortcut + Full screen), HTTPS later on an owner domain; machine guidance accounted for; decisions LV-D1…LV-D13, contracts MC-LV1…LV3, ledger M-LV1…LV6; lab spikes LV-S1/S2/S4 and LV-S3/LV-S5/LV-S6 (Wi-Fi phone tap-to-focus, sharp photo, several viewers; desktop via Tauri channel, phones via WebSocket; focus from the live picture ≈ 0.4 s) done (evidence `sony_camera_lab.md` §Live view, `live_preview_lab.md`); waits for the owner's phone design, then ratification |
| [11 Architecture and packaging](book/11_architecture_and_packaging.md) | Tauri + Rust, layers, commands/events, repo layout, packaging spike, phone remote |
| [12 Operations](book/12_operations.md) | settings, logs, backup, health |
| [13 Scope ladder](book/13_scope_ladder.md) | must ship / only if cheap / deferred |
| [14 Measurement ledger](book/14_measurement_ledger.md) | any criterion or test (always read) |
| [15 Decisions](book/15_decisions.md) | resolved decisions and the open owner cards |
| [16 Changelog](book/16_changelog.md) | shaping history |

Evidence (source-contract facts, beside the book):
- `evidence/capture_one_16.8.6.md` — AppleScript dictionary findings and runtime VERIFY items.
- `evidence/design_handoff.md` — rules extracted from the Claude Design handoff in `claude_design/`.
- `evidence/sony_camera_lab.md` — Sony Camera Lab findings (A7R V, SDK 2.02) and the Capture One / camera-ownership checks V1–V6.
- `evidence/research_providers.md` — reverse image search routes, OpenAI web search and image input, probes owed (2026-11-12).
- `evidence/live_preview_lab.md` — live preview delivery and the phone app (Experiment 08: HTTP vs HTTPS on iPhone, frames to the phone; 2026-11-25).
- `evidence/dimension_illustrator_spike.md` — dimension illustrator spike: Apple Vision cut-out from Rust, line rules, resvg + WebP, image-edit request (2026-12-06).
- `evidence/reekon_t1m.md` — REEKON T1M public facts, vendor questions Q1–Q9, hardware acceptance checklist (SDK pending).
- `evidence/manager_api.md` — Manager's live answers to the read-only check (2026-12-11), shapes only; live writes owed.
- `evidence/shopify_admin.md` — written when the dev store is provided (not yet).

Stages of the brief are referred to as **S0–S8** (`M` is reserved for measurements).
