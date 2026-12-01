---
plan: corrections
role: plan
round: 10
date: 2026-12-01
---
# Plan "installing a new version just works" (book 11 "Updating to a new version", changelog D29) — one milestone

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR17 are APPROVED (`docs/implementation/STATUS_corrections.md`). Read `docs/intention/book/11_architecture_and_packaging.md`
section **"Updating to a new version"** (decisions 1–4, the contract) and changelog **D29**. Process: `docs/process/flow.md`
§10, §4, §7A.

How a release is made today (orchestrator, on the build Mac): `tools/sidecar/build.sh --sdk <sdk root>` →
`cd apps/desktop && npm run tauri -- build --bundles app` → `codesign --verify --deep` → `ditto -c -k --keepParent
"…/bundle/macos/Session Manager.app" ~/Desktop/"Session Manager.zip"`. The owner copies the zip to the work Mac,
unpacks it and moves the app over the old one in Applications.

Evidence (work Mac log 2026-12-01, read by the orchestrator, not copied): the old version logged its last line at
07:24:28 with no exit line, the new one logged `app open … start=true` at 07:32:50 after a restart (two `sdk.init` lines
9 s apart at its start; `camera.helper_copy state=refreshed`). The owner force-quit the bouncing new app and had to
restart; then the keychain asked again for the saved keys.

## Where to look (verify before writing rows)
- Exit: `apps/desktop/src-tauri/src/lib.rs` ~:3627–3635 (`RunEvent::Exit` → `server.stop()`, `camera_runtime.shutdown()`),
  `crates/integrations/src/camera/runtime.rs` `shutdown` and `Drop` (~:1419), the sidecar supervisor
  `crates/integrations/src/camera/sidecar/supervisor.rs` (~:54–60 spawn; how the child is stopped and waited for), the
  phone server stop, any thread joins, the Capture One take-back (`camera/direct/take_back.rs`, it waits for Capture One:
  must not run on quit unless already so). Find what can block quit (a join on a thread sleeping in a 30 s retry, an SDK
  call in discovery, a blocking stdin/stdout read, a lock held by a background loop) — state it with evidence; a test
  must reproduce a blocking helper/loop and prove quit ends within the bound.
- The helper ending with the app: does the camera helper (C++ in `tools/sidecar/`, built by `build.sh`) notice its
  parent is gone (stdin EOF, parent pid watch)? If not, add it (and test it in the sidecar's ctest stub mode if that
  harness exists, else from Rust with the stub helper).
- Leftovers at start: a helper (or an older helper copy, `camera.helper_copy`) from an earlier run still running → ended
  at start before anything waits on it (only processes that are ours: match the helper's path/bundle, never other apps;
  never Capture One).
- Signing: `apps/desktop/src-tauri/tauri.conf.json` `"signingIdentity": "-"`; `crates/integrations/src/camera/support/sony.rs`
  ~:40–55 re-signs copied SDK support files ad hoc (say whether that matters for the keychain — the helper gets
  credentials from the app, `cmd=credentials` — and for the Local Network permission). Keychain access:
  `crates/infra/src/keychain.rs` (`security-framework` generic passwords). Decision 4: one local self-signed code-signing
  identity made once on the build Mac (a script the owner runs once; adding trust needs the owner's password, so the
  script prints what it will do and the owner runs it as `! …` in the orchestrator's session); the release build uses it
  when present (environment or config, keep the repo generic — no personal names in committed files) and falls back to
  ad hoc with a clear warning. State the designated-requirement reasoning (ad hoc = cdhash, changes every build;
  certificate leaf = stable) and the one last "Always Allow".
- Release tooling: one script `tools/release/…` that does the whole release (helper build with the SDK path as an
  argument, app build, signature check incl. the helper's build id = HEAD, zip with the installer step at the zip's top
  level beside the app) so the orchestrator runs one command.
- The installer step (decision 3): e.g. `Install Session Manager.command` (zsh) or a tiny AppleScript app; it asks the
  running Session Manager to quit (by bundle id `com.loorenz.sessionmanager`), waits a bounded time, ends it and our
  helper if they are still there, replaces `/Applications/Session Manager.app` (atomic: copy beside then swap; keep the
  old one until the new one is in place), clears the download quarantine on the new app, opens it, and says in plain
  words what it did. Consider Gatekeeper: a script or app from a quarantined zip may need right-click → Open the first
  time; say which and how the try-out tells the owner. Never touches data in Application Support.

## Constraints
- **One milestone** `CR18_smooth_updates` (`depends_on: [CR17_shop_values_review_and_writer]`). Projection off; ordered
  units; ≤ 8 criteria per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Behaviour tests at boundaries: quit with a helper/loop that blocks ends within the bound (Rust, stub helper, no camera);
  the helper ends when its parent goes; leftovers ended at start and never a foreign process; the installer against a
  temporary Applications folder and a fake running app (env overrides for paths and the bundle id), including "the new
  app is in place before the old one is gone"; the release script in a dry-run mode that checks its steps without
  building. No camera, phone, Capture One, Shopify, keychain prompts or network in the suite (keychain and real signing
  are manual try-out steps).
- Keep it simple, the owner's style; no new UI in the app.
- Format as `plans/CR17_shop_values_review_and_writer.md`. Manual try-out in owner words: with the old version running,
  open the installer → the new version opens; quit with the camera searching → closes in a few seconds; after the first
  signed version, the next version opens without keychain questions.
- Guide updates (flow §7A): `02_architecture.md` (process lifetime: app, helper), `04_change_impact.md` (signing ↔
  keychain and Local Network permissions; helper path ↔ leftover cleanup), `05_working.md` (release recipe: the new
  script; new log lines on quit and leftover cleanup), and `docs/process/` release notes if one exists. Amend the master
  plan with a short contract for quit, leftovers, the installer and signing (dated, citing D29).

## Write
- `docs/implementation/plans/CR18_smooth_updates.md`; append to `docs/implementation/phases_corrections.txt`; amend
  `docs/implementation/master_plan_corrections.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r10.md` (as r9), the milestone in plain words,
  `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap the book leaves open.
Commit nothing. Change no code. Do not edit the book.
