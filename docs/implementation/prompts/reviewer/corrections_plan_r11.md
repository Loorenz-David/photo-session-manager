---
plan: corrections
role: plan
round: 11
date: 2026-12-01
---
# Plan "a shutter after tap-to-focus always takes the photo" and number conditions on numeric choice fields (changelog D30) — one milestone

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR18 are APPROVED (`docs/implementation/STATUS_corrections.md`). The owner tried the CR17 build. Read the book
entries, they are the contract: `docs/intention/book/10J_live_preview.md` row **LV-D25** (amends LV-D24 (2)),
`10G_shooting_templates.md` **§14**, changelog **D30**. Earlier plans: `plans/CR15_shutter_first.md` (SF contracts:
no-refocus after a recent tap-to-focus, named shot, capture lane), `CR14_quick_picture.md`, `CR13_instant_actions.md`
(PL bounds), `CR11_all_fields_and_comparison.md` and `CR9_…` (RE, PR contracts). Process: `docs/process/flow.md` §10.

## Causes (orchestrator; verify)
1. **The no-refocus shutter.** `native/camera-sidecar/src/camera_capture.cpp` ~:132–175: with `af=false` there is no
   S1 half-press; the release is a 35 ms full press (`ShutterRelease` 1 → 35 ms → 0). The tap-to-focus
   (`native/camera-sidecar/src/live_runner.cpp`, focus path) presses S1 and lets go (log: `camera.af_status
   status=focused` then `status=unlocked` within ≈0.1–0.4 s). On a camera whose AF-S release priority is "AF" a full
   press without a held focus makes the camera focus again and not fire. The Rust side remembers the last focus success
   (`crates/integrations/src/camera/direct/adapter.rs` ~:1082–1105 `locked(&self.focus)`, SF4) and sends `af=false`.
2. **The shot moves on without a photo.** CR15 (named shot) and CR14 (QP7: the phone keeps a capture pending until the
   camera's report, 8 s bound) — find where the Mac's current shot moves on for a phone capture (`current_shot.rs`
   `advance_after_binding`, the named-shot memory, the capture route) and where the phone advances; state with evidence
   whether the advance happens at acceptance or at exposure, on each side.
3. **Numeric choice fields.** The owner's `custom.quantity` (choice "1"…"10") and `custom.extension_quantity` (choice
   "1"…"8") are `choice` kind; `apps/desktop/src/features/settings/RuleConditions.tsx` ~:15–22 offers number tests only
   for `NUMBER_KINDS`; `crates/core/src/mechanisms/property_rules.rs` ~:43–52 allows number tests only for number
   kinds, compares at ~:166–200, describes at ~:288–296.

## What to plan
1. **No photo lost (LV-D25 (1)):** a capture sent without focusing that gets no `capture.exposed` within ≈1.5 s is
   pressed again once with the normal half-press path (same capture id or a linked one — say how exposure association
   and the QP/named-shot binding stay right, and that a late exposure of the first press does not make two photos'
   worth of bindings); log it (`capture.retry_af …`).
2. **Focus held (LV-D25 (2)):** after a successful tap-to-focus the helper keeps S1 locked until: the shutter (full
   press while S1 is held, then S1 released), a new tap, clear focus, 10 s, the live view stopping, the session or
   transport ending, or the helper exiting (CR18's parent watch must still release it). The Rust "remembered success"
   becomes "held focus" (the helper reports hold start/end). The camera's own shutter button and the Mac's Capture
   button follow the same rule (say). A hold the SDK refuses = no hold → normal focusing. This cannot be proven in the
   suite: stub-mode ctest for the state machine; the try-out on the real camera is the proof. Keep (1) in any case.
3. **Shot moves on only when the camera fired (LV-D25 (3)):** the Mac and the phone advance the current shot at the
   exposure report (or keep today's at-exposure path) — a shutter with no exposure in its bound leaves/puts back the
   current shot on both sides and shows "The camera did not take the picture" (phone notice; Mac toast); the quick
   picture / waiting tile for it goes. Keep the instant feel for the press itself (the shutter's pending state shows at
   once). Update prediction parity cases if the phone's predictor changes.
4. **Number conditions on numeric choice fields (10G §14):** a choice/text field whose choices (or, with none, whose
   values in use) are all numbers offers is / greater than / less than / at least / at most / between / is any of;
   number fields gain greater than / less than (`TestKind::GreaterThan`, `LessThan`, additive in storage — stored rules
   keep working; older zips: say what an older build does with a stored new test kind, it must not crash or lose the
   set); comma decimals as today; read-back sentences; a non-number value never matches a number test; narrowest-wins
   counting unchanged.
5. **Carry-over:** CR18 backlog note 1 — fix `master_plan_corrections.md` §5 RS3 text to `codesign -dv --verbose=2`.

## Constraints
- **One milestone** `CR19_shutter_always_fires_and_number_conditions` (`depends_on: [CR18_smooth_updates]`).
  Projection off; ordered units; ≤ 8 criteria per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Additive schema only (`ensure.rs`, no numbered migration).
- Behaviour tests at boundaries: the helper's ctest in stub mode (hold/release state machine, retry-with-AF after no
  exposure); Rust testkit with the stub helper (retry once, no double binding, a late first exposure, no advance
  without an exposure, the notice event, named shot kept); phone vitest (shot stays/comes back, notice); Mac vitest
  (toast, current shot); property_rules unit tests (numeric choice detection, each new test, non-number values,
  read-back), editor vitest (the offered list for Quantity-like choices). No camera, phone, Capture One, Shopify or
  network in the suite.
- Keep it simple; no design prototype.
- Format as `plans/CR18_smooth_updates.md`. Manual try-out in owner words: tap to focus then shoot at once (phone and
  Mac); tap, wait 12 s, shoot; shoot with the lens cap on / pointing at a plain wall (no focus) to see the retry and the
  notice; a table set "Extension Quantity greater than 2".
- Guide updates (flow §7A): `02_architecture.md` (focus hold), `04_change_impact.md` (capture AF ↔ focus hold ↔ current
  shot advance; rule test kinds ↔ older builds), `05_working.md` (new log lines). Amend master plan contracts SF (dated,
  citing LV-D25), PR/RE (§14).

## Write
- `docs/implementation/plans/CR19_….md`; append to `docs/implementation/phases_corrections.txt`; amend
  `docs/implementation/master_plan_corrections.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r11.md` (as r10), the milestone in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap the book leaves open.
Commit nothing. Change no code. Do not edit the book.
