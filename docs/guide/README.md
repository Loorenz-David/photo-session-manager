# Session Manager — agent guide (START HERE)

Written 2026-11-15 at P70; the research assistant was added the same day, after R13 (research joined
`main` as PR #1). This folder re-orients a new agent without a repo-wide search. It
summarises and points; it never replaces the authorities below. Keep it current (`05_working.md`
§Keeping this guide current).

## What the app is, in six lines
1. A macOS desktop app (Tauri shell, **Rust backend**, React UI) for one photographer who lists
   second-hand items on Shopify: shoot an item, sort and frame the photos, fill the product form,
   publish. Two Macs: a studio/dev Mac and a work Mac; no server, no accounts.
2. A **Sony camera** delivers RAWs over Wi-Fi FTP or USB-C through a C++ helper process (the
   *camera sidecar*, Sony SDK never in the repo) into the app's own capture folder (`capture.root`,
   default `~/Pictures/Session Manager/Capture`), or through Capture One's tether.
3. The app **develops RAWs itself** (book `10K`, from NE3) through its own engine behind ports: Apple's
   RAW engine and Vision live only in `crates/apple-engine`; native is the default source (N18, NE20).
   **Capture One** is an optional external editor for older sessions (driven only through its
   AppleScript dictionary, `osascript`, JXA): it is started, provisioned and addressed only while
   `editing_needed` holds (the setting says Capture One, or an unpinned photo is Capture One-sourced).
4. **Shopify** (Admin GraphQL, custom app) receives product, gallery, metafields, damage report,
   inventory. Nothing is written without a recorded confirmation (H1).
5. Everything platform-specific lives behind ports in adapters; core knows Item, Session, Photo,
   Attribute only (H7, H8).
6. A **research assistant** (its own crate, `crates/research`) looks at an arranged session's photos,
   finds and reads matching listings on the web, and writes **suggested** form values with a
   confidence and sources, only into the fields the person chose; the person checks them (HA1–HA6).

## Authority order
| Question | Authority |
|---|---|
| What must the app do (semantics, contracts MC-n, constraints H1–H8, measurements M-n) | `docs/intention/intention.md` → `docs/intention/book/*.md` |
| Names, tables, commands, settings keys, environment, exact commands | `docs/implementation/master_plan.md` (§6 registry, §7 environment) |
| Process (roles, tests, verdicts, commits) | `docs/process/flow.md` (research phases: §10 first) |
| Research: what it must do (HA1–HA6, stages, contracts MC-A1…MC-A12, measurements MA-n) | `docs/intention/book/08A_research_agent.md`, `08B_research_contracts.md`. **Later wins:** 08B's changelog entries 12–18 and the sections "What this plan supersedes in the book" of the plans `R11`, `R12`, `R13` override the older chapter text until the chapters are rewritten (08B changelog 14, 18) |
| Research: names, tables, settings keys, seams, commands, test commands | `docs/implementation/master_plan_research.md` (§6 registry, §7 environment); it wins over `master_plan.md` on a research name |
| Research: what was built, measured and decided, newest state | `docs/implementation/STATUS_research.md`; `narratives/R*.md`; `backlog_research/R*.md`; measurements in `docs/intention/evidence/research_providers.md` |
| Shooting templates: what they must do; names, tables, commands and the placement contract (P1–P10) | `docs/intention/book/10G_shooting_templates.md`; `docs/implementation/master_plan_templates.md` (wins over `master_plan.md` on a template name); plans `T1`–`T4` |
| Publication writer: what it must do; names, settings, commands | `docs/intention/book/08C_publication_writer.md`; `docs/implementation/master_plan_writer.md`; `STATUS_writer.md` |
| Conversations with Pricing: what they must do; names, contracts MC-C1…MC-C3 | `docs/intention/book/09B_pricing_conversations.md`; `docs/implementation/master_plan_conversations.md`; `STATUS_conversations.md` |
| Price labels: what they must do (incl. owner corrections §14); names, contracts ACC, MC-L1…MC-L4 | `docs/intention/book/09C_pricing_labels.md`; `docs/implementation/master_plan_labels.md`; `STATUS_labels.md`; Pricing's package `pricing-app/docs/integrations/session-manager/` (read-only) |
| Archived and shop-only items: what they must do; names, contracts MC-H1…MC-H5 | `docs/intention/book/10H_archived_items_editable.md`; `docs/implementation/master_plan_archive.md`; `STATUS_archive.md` |
| Manager (operations app): finding items there, the photographer's time, completion after publish, waking it; names, contracts MC-MG1…MC-MG16 | `docs/intention/book/09D_manager_items_and_time.md` (RATIFIED 2026-12-11; built MG1…MG9 and corrections MGCa/MGCb, merged 2026-12-12); `docs/implementation/master_plan_manager.md`; `STATUS_manager.md`; corrections list `corrections_manager.md`; local Manager for checks `tools/manager_local/` (README); Manager's contract `docs/integration-manager-application/` (Manager-owned, never edited); live answers `docs/intention/evidence/manager_api.md` |
| Measuring tape (Bluetooth tape fills the Dimension guide's fields, Mac popup and phone page; the central activity signal for Manager); names, contracts MC-MT1…MC-MT14 | `docs/intention/book/10I_measuring_tape.md` (RATIFIED 2026-12-11; built MT1, MT1A, MT2…MT5, MTC1…MTC3, merged 2026-12-13); `docs/implementation/master_plan_tape.md`; `STATUS_tape.md`; reviewer notes `backlog_tape/`; tape device facts and the hardware check `docs/intention/evidence/reekon_t1m.md`; code `crates/core/src/services/measuring.rs`, `crates/integrations/src/measuring/`, hardware probe `crates/integrations/src/bin/psm_tape_check.rs` |
| What exists and how it behaves today | **the code**; then `docs/implementation/narratives/P*.md` (plain-language result per phase), `STATUS.md`, `backlog.md` |
| Orientation | this guide |

Book > plan > guide for semantics. Code is the truth for what exists. If this guide disagrees with
either, **the guide is wrong: fix it in the same change.** The book is itself behind the code in a
few places (listed in `01_product.md` §Book pending updates).

## Reading order by task
| Task | Read, in order |
|---|---|
| Any task | this file; `CLAUDE.md`; `03_rules_and_principles.md`; `04_change_impact.md` rows for what you touch |
| Debug a publish failure | `05_working.md` §Debugging recipes; `02_architecture.md` §Publish; `crates/core/src/services/publish.rs`; `crates/integrations/src/commerce/shopify/adapter.rs`; book `07`, `07A`, `09A`; narratives P64, P65, P69 |
| Add a screen, panel or piece of data (fast-data system) | `03_rules_and_principles.md` §Fast data, one understanding; `05_working.md` §How to add a capability on the fast system; `02_architecture.md` `lib/query/` and §The kept views; `04_change_impact.md` rows "A change message", "A write the window makes", "A new data-reading service function" |
| Change the UI | `02_architecture.md` §Frontend; `docs/intention/evidence/design_handoff.md`; the feature folder under `apps/desktop/src/features/`; `04_change_impact.md` rows "Tauri command/DTO", "AppEvent", "settings field" |
| Touch the camera (sidecar, FTP, ledger, take-back) | `02_architecture.md` §Camera runtime and §Take-back; book `10E` (MC-31…MC-34); `native/camera-sidecar/README.md`; `crates/integrations/src/camera/`; narratives P53–P57, P60, P63, P68; `03_rules_and_principles.md` §Camera hard rules |
| Touch Capture One | `02_architecture.md` §Arrival, §Compose/render; book `10A`, `10C`, `10D`; `docs/intention/evidence/capture_one_16.8.6.md`; `crates/integrations/src/editing/capture_one/`; `docs/reference/capture_one_16.8.6.sdef` for property names |
| Add a DB field or table | `02_architecture.md` §Persistence; `04_change_impact.md` row "DB change"; master plan §6.5; `crates/infra/src/sqlite/` |
| Run a pipeline phase | `docs/process/flow.md`; `docs/process/orchestrator.md`; `05_working.md` §Pipeline in ten lines; `docs/implementation/STATUS.md` (top entries) |
| Ship a build to the work Mac | `05_working.md` §Release build with the SDK sidecar |
| Touch research (engine, rules, adapters, its settings or UI) | `01_product.md` §Research assistant; `02_architecture.md` §Research; `03_rules_and_principles.md` §Research hard rules; `04_change_impact.md` §Research; book `08A`, then the `08B` contract you touch **and** its changelog 12–18; the "supersedes" sections of plans `R11`–`R13`; `master_plan_research.md` §5 Seams, §6; `crates/research/src/`; narratives R11–R13 |
| Run a research measurement or replay a stage | `05_working.md` §Research tool; `crates/research-tool/src/lib.rs` (`USAGE`); `master_plan_research.md` §3 (Rule 9, Keys, Spending ceilings); `docs/intention/evidence/research_providers.md` (how the earlier measurements were run and what they found) |
| Touch shooting templates (editor, placement, hand changes, retake, shift) | `01_product.md` workflow row "Shooting template"; `02_architecture.md` §Shooting templates; `04_change_impact.md` §Shooting templates; book `10G`; `master_plan_templates.md` §4, §5; `crates/core/src/services/template_placement.rs`; tests `crates/testkit/tests/suite/t1_templates.rs`…`t4_template_retake_shift.rs` |
| Touch conversations or price labels (Pricing adapter, pull, Labels box, check dialog) | `01_product.md` §Conversations with Pricing, §Price labels; `02_architecture.md` §Conversations with Pricing, §Price labels; `03_rules_and_principles.md` §Price labels invariants; `04_change_impact.md` §Price labels |
| Touch archived / shop-only items (covers, pages, bring back, remote workspace) | `01_product.md` workflow rows "Archived in Shopify", "Bring back"; `02_architecture.md` §Remote items; `master_plan_archive.md` |
| Run a research phase | `docs/process/flow.md` §10; `master_plan_research.md` §0, §5 Driver loop, §7.2; `docs/implementation/STATUS_research.md`; `docs/implementation/phases_research.txt`; the plan `docs/implementation/plans/R<n>_<slug>.md` (its Tracker line and Closing gate); `05_working.md` §Research phases |

## Repo map (one screen)
```
CLAUDE.md                         build decisions, auto-loaded by Claude Code
Cargo.toml, .cargo/config.toml    workspace (edition 2024); target dir = apps/desktop/src-tauri/target
crates/core/        psm-core      domain, mechanisms (pure rules), ports (traits), services, events, errors. No Tauri/SQL/HTTP/osascript.
crates/infra/       psm-infra     SQLite store + migrations/, settings.json, paths, spool, nudge, watcher, osascript runner,
                                  jobs runner, logging (redacting), backup, imaging (the only pixel code), media caches,
                                  FTP receiver, Keychain, process list, sleep assertion, disk/net helpers
crates/integrations/ psm-integrations  App wiring (lib.rs); editing/capture_one (adapter, JXA scripts, hooks, gates, follow),
                                  camera (runtime, sidecar supervisor+protocol, direct adapter, take-back, support packages),
                                  commerce/shopify (adapter, graphql documents, auth, type map, fixtures), render_output job
crates/research/    psm-research  the research engine, isolated: domain, config, ports, rules/ (pure), stages, decide, gateway, store,
                                  adapters/ (OpenAI, SerpApi Lens, page reader), fakes, fixtures/ (sanitised captures); own tests in
                                  tests/engine/. App code reaches it through api.rs (ResearchApi) and the wiring in crates/integrations/src/lib.rs
crates/research-tool/ psm-research-tool  dev-Mac CLI, bin `psm-research`: probes, benchmarks, accept, score-accept, report, replay;
                                  tests in tests/tool/. Nothing in the app depends on it
crates/apple-engine/ psm-apple-engine  the Apple adapter (NE3): AppleEngine (DevelopEngine) and AppleAnalysis (Analysis)
                                  on Core Image's RAW filter and Vision; every Core Image/Vision/Metal call (H7); returns pixels,
                                  writes no product file (PC-6); own tests tests/engine/ (classes A/B/C); example develop_check
crates/testkit/     psm-testkit   TestApp harness, fakes (Capture One, commerce, transport, secrets, processes, sleep, direct camera),
                                  fake_sidecar binary, fixtures; tests/suite/ = ALL behaviour tests (one program, one module per phase)
apps/desktop/src-tauri/           Tauri app psm-desktop: commands/, state.rs, lib.rs (specta builder, event bridge, run()), build.rs
                                  (builds the stub sidecar if binaries/ is empty), tauri.conf.json, Info.plist, binaries/ (gitignored)
apps/desktop/src/                 React + TS: services/ (bindings.ts GENERATED + wrappers), features/<feature>/, components/ui (shadcn),
                                  lib/ (routes, keyboard, pending), styles/
native/camera-sidecar/            C++ sidecar (CMake): SDK build on the build machine, stub build everywhere; manifest/sony-<ver>.json
tools/sidecar/                    build.sh (--stub | --sdk <root> [--test]), manifest.sh
tools/pipeline/                   run_phase.sh (the runner), templates/, wrappers/, timeline.sh
docs/intention/                   intention.md (map) + book/ (chapters) + evidence/ (source facts)
docs/implementation/              master_plan.md, plans/, narratives/, backlog.md, STATUS.md, handoffs/, prompts/, state/, phases.txt
                                  (handoffs/ and prompts/ hold only phases after 2026-12-19; earlier ones are in docs/archive/)
                                  research track: master_plan_research.md, phases_research.txt (R1–R13), plans/R*.md, narratives/R*.md,
                                  backlog_research/, STATUS_research.md, research_row_mapping.md (where each criterion row went)
                                  other tracks, same shape: writer (W*), conversations (C*), templates (T*), archive (H*), labels (L*):
                                  master_plan_<track>.md, phases_<track>.txt, STATUS_<track>.md
docs/test-items/                  research test pieces + answer key, accept_settings_owner.json (the owner's research set-up for `accept`)
docs/process/                     flow.md (process authority), orchestrator.md, prompts/
docs/reference/                   capture_one_16.8.6.sdef
docs/guide/                       this guide
docs/archive/                     compacted finished material (zip + README saying what is in it and how to read a file)
claude_design/                    design handoff (read-only reference)
```
Runtime data never lives in the repo: `~/Library/Application Support/com.loorenz.sessionmanager/`
(`PSM_DATA_DIR` overrides it). Layout in `02_architecture.md` §Persistence.

## The six files
| File | Read it for |
|---|---|
| `01_product.md` | who uses it, the end-to-end workflow, vocabulary and states, standing decisions, where the book lags the code |
| `02_architecture.md` | layers, crates and modules, the runtime flows step by step, persistence, events, bindings, frontend, logging |
| `03_rules_and_principles.md` | every hard rule with its source |
| `04_change_impact.md` | if you change X you must also change Y, otherwise Z breaks; fragile spots and known flaky tests |
| `05_working.md` | run, test, lint, logs, debugging recipes, release build, pipeline, keeping the guide current |
