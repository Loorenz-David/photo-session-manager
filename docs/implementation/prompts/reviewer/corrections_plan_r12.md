---
plan: corrections
role: plan
round: 12
date: 2026-12-06
---
# Plan the split reframe defect, a set's own photos, and one instant standard for the photographer's flow (changelog D31) — three milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR19 are APPROVED (`docs/implementation/STATUS_corrections.md`). The owner tried the CR19 build. Read the book
entries, they are the contract: `docs/intention/book/11_architecture_and_packaging.md` **"Instant actions, one
standard"** (decisions 1–6), `06_photo_review_and_ordering.md` Classification **amendment 2026-12-06**,
`10G_shooting_templates.md` **§15**, changelog **D31**. Earlier plans to build on: `plans/CR13_instant_actions.md`
(PL, RQ, SY contracts — the phone's pending layer), `CR14_quick_picture.md`, `CR16_framing_on_the_quick_picture.md`
(QF contracts), `CR17_shop_values_review_and_writer.md` (IR: the Mac's instant review page), `CR9_…`, `CR10_…`
(RE contracts: sets, added / left-out shots). Process: `docs/process/flow.md` §10, §4, §7A.

## Causes and facts (orchestrator; verify each before writing rows)
1. **Split reframe refused.** `crates/core/src/mechanisms/composition.rs` `validate` (~:122–160) refuses a split whose
   rect is not 2:1 in pixels within 1 px (`split_ratio`); the Mac's `apps/desktop/src/features/compose/geometry.ts`
   ~:101–116 mirrors it. Suspect: `crates/core/src/services/quick_framing.rs` `carry` (~:54–90) saves the held framing
   (validated on the **quick frame**, the live-view frame) to the photo with `save_composition` and no refit to the
   photo's frame; the P58 refit in `crates/infra/src/sqlite/store.rs` ~:715–760 (`refit_rect`) runs only when Capture
   One's frame replaces a camera-preview frame, and the pending-zoom path above it (`zoomed(rect, zoom, position)`) may
   also leave a split rect off by >1 px. Also check the template's arrival framing on the quick frame
   (`arrival_framing`, quick_framing.rs ~:30–48) and any path where the Mac's editor validates against a different
   frame than the stored one. Reproduce with a test (template with split + zoom + frame position; a quick frame whose
   aspect differs from the photo's; with and without a framing set on the quick picture), state the cause with
   evidence, and fix at the source: a stored or carried framing is always refit to the photo's frame (never left
   invalid); add a repair for photos already stored invalid (on read or a one-time pass; additive only). The owner's
   words: the warning is "invalid split framing or something like that"; making the photo Normal and Split again
   cleared it.
2. **A set's own photo.** `apps/desktop/src/features/settings/TemplatesSection.tsx` `TemplateCard` (~:114–158):
   a type shot in a set (`typeInRule`) keeps split/shape/zoom/crop but not name, description or photo; `ruleCard`
   (~:360–372) passes `onReplace={() => {}}`. Storage: `template_rule_changes` (store.rs ~:330, ~:1389) has
   left_out + presets only; added shots live in `template_rule_shots` (example_file, name, description). Add the set's
   own example/name/description for a type shot (additive columns in `ensure.rs`), "Use the Original's photo", the
   Changed mark, cleanup of the copied example file when reset/deleted (as added shots do), and make every reader of
   the effective template (phone shot list / guide, Mac template view, `TemplateInfoDialog`, placement if it reads the
   example) take the set's photo. Search every component that renders a shot's example. The Add-shot tile in a set
   names the set. Older builds reading the new columns: say what they show (they ignore them).
3. **Instant standard — what exists** (survey 2026-12-06, verify):
   - Phone PL: `apps/desktop/src/phone/predict.ts` (`predict`, `apply` ~:160–298, `shownOf` ~:342–349),
     `state.ts` (`withPending` ~:228, `dropWithDependants` ~:233, settle by `answered_rev`), `PhoneApp.tsx` (queue
     ~:265–285, `send` ~:180–252, resend 1 s, 8 s bound, capture lane), request ids in `X-PSM-Request`, server
     `crates/integrations/src/phone/routes.rs` ~:326–410 + `requests.rs`; revision `ws.rs` ~:103–175; parity fixtures
     `prediction_cases.json` recorded by `crates/testkit/tests/suite/cr13_prediction_cases.rs`.
   - Mac IR: `apps/desktop/src/features/form/useReviewDecisions.ts` (page-local, settles by "re-read when the queue is
     empty", no ids/revision).
   - Ad-hoc: `useWorkspaceState.ts` `run(command, next, optimistic)` ~:151–171 (optimistic only for drag classify /
     reorder; no undo on refusal; full reload after), `patchPhoto`; `TemplatesSection` / `SetBar` drag; `useFormState`
     debounce; `apps/desktop/src/lib/pending.ts` (`usePageData`, `useAction`).
   - **Mac classify / delete is not instant:** keys A / C / ⌫, Stage buttons/swipe → `review()` (WorkspacePage.tsx
     ~:260–271) → `photosClassify` / `photosDelete` → `commands/photos.rs` ~:67–111 → `ReviewService::classify` /
     `delete` (`crates/core/src/services/review.rs` ~:49–112, ~:164–210; Capture One tag is a background job). The UI
     awaits the command, then `setActiveId(next)`, then a full `session_get` (`SessionsService::view`, sessions.rs
     ~:393–473, per-photo queries + `is_file`). Events after each action make `useTemplateView` re-read ~3×, Header
     `sessionRow`, `useReviewQueue` → `listSessions('all')`, research overview, publish refresh, SessionsPanel.
   - Classify runs through two services: phone `template_placement::classify_to` (~:1065), Mac
     `ReviewService::classify` — state whether the shown results can differ and unify the rule (D31 decision 2).
   - **"Arranged — next"** (`Header.tsx` ~:234–243) awaits `session_arrange_next` → `arranged::arrange_and_next`
     (`crates/integrations/src/arranged.rs` ~:37–43): `arrange`, `research.arranged`, `next_unarranged` (N+1 over all
     sessions, result unused by the Header since A19). Then navigation, `deactivateSession` (may wait on Capture One,
     not awaited), the Sessions page's many loads (`sessionsPage`, `researchOverview`, `labelsSummary({refresh:true})`
     which may call the shop, badges, labels, covers), `NewSessionDialog` (`nextSku`, item types).
   - Data loading: no store library; each page/hook holds state; Tauri events (`src-tauri/src/lib.rs` ~:3111–3155,
     `services/events.ts`) make every listener re-read in full with no revision and no dedup.

## What to plan
**Design first (in the plan of the instant milestone, before its rows):** one instant mechanism, a written contract
(name it, e.g. IA1–IAn) that both the Mac and the phone follow: a pending list over the stored view; ordered lanes
(one per session; the capture lane stays separate; say whether the Mac needs more than one); request ids end to end
(Tauri commands accept the id; the store of outcomes is shared with the phone's `requests.rs` or the same idea in
core — say which, keeping the phone's wire contract); settle by a revision (the session revision the phone already
uses, extended to the Mac's commands' answers), refusal drops the action and its dependants with a reason; one shared
prediction module (the phone's `predict.ts` rules made the shared source for both apps, parity fixtures still recorded
from Rust); "told once, read once" (one revisioned change signal per session, coalesced, each view re-reading at most
once per revision; say how the list views and the header use it); the background time per action logged
(`action.done kind=… ms=… request=…`). Keep it as small as the owner's style allows: reuse the phone's code by moving
it to a shared place, not a second framework. Say what is NOT made instant (book decision 6).

Milestones (adjust split if a milestone gets too big; ≤ 8 criteria per unit):
- **CR20_split_reframe_and_set_photos** (`depends_on: [CR19_shutter_always_fires_and_number_conditions]`): cause 1
  fixed and repaired; cause 2 (10G §15).
- **CR21_instant_standard** (`depends_on: [CR20_…]`): the shared mechanism (contract above) and its first users on the
  Mac: Main / Condition / Delete with the next photo opening at once, undo / redo while actions are pending, the delete
  toast at once; "Arranged — next" opens the Sessions page with the New session search at the tap (arrange + research
  queue in the background; drop the unused `next_unarranged` from the path; a failure says so without navigating
  back); "told once, read once" for the session's views, header and lists; the action timing log.
- **CR22_instant_everywhere** (`depends_on: [CR21_…]`): the remaining first-wave actions (book decision 3): move,
  reorder, copy / assign, Split / Normal, framing save / reset / apply, opening and switching sessions, starting a new
  session, the template editor's saves (Original and sets), the AI review page moved onto the standard (retire the
  page-local queue), the phone moved onto the shared module (no behaviour change; parity cases unchanged or
  re-recorded); a short guide section "How to make an action instant" so later actions follow it by default.

## Constraints
- Projection off; ordered units; Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Additive schema only (`crates/infra/src/sqlite/ensure.rs`, no numbered migration; older zips must still open the
  data).
- Behaviour tests at boundaries: Rust testkit (split repro and repair; set photo storage, reset, effective template
  readers; request-id idempotency on Mac commands; revisions; classify rule parity between the phone and Mac paths;
  arrange without the next-session scan); vitest Mac (a classify shows at once before the command resolves — a
  never-resolving fake command proves it; three quick classifies keep order; a refusal puts the photo back with the
  reason; undo while pending; Arranged — next navigates before the command resolves; a revisioned change makes each
  view read once — count the calls; set photo Replace / Use the Original's photo); vitest phone (unchanged behaviour
  after the move to the shared module). No camera, phone, Capture One, Shopify, OpenAI or network in the suite.
- Planner lessons: search every component that renders a changed element (shot example readers; every listener of
  the change events); write rules a predictor depends on into the contract before the rows that use them; count
  fixtures by type.
- Keep it simple, the owner's style; no design prototype; no new visible UI beyond what the book says.
- Format as `plans/CR19_shutter_always_fires_and_number_conditions.md`. Manual try-out in owner words per milestone:
  shoot with a split template, then zoom / move the crop on the Mac and the phone (with and without framing on the
  quick picture first); a set with its own photo for shot 2 and an added shot; classify twenty photos fast with A / C
  / ⌫ and undo two; "Arranged — next" and type the next SKU at once; open another session from the list; drag a
  template card in a set.
- Guide updates (flow §7A): `02_architecture.md` (the instant mechanism, change signal), `03_rules_and_principles.md`
  (the instant rule as a principle: "every photographer-flow action is instant by the standard"),
  `04_change_impact.md` (shared prediction ↔ Mac services ↔ phone parity; change signal ↔ every view that listens;
  composition frames ↔ refit), `05_working.md` (new log lines; "How to make an action instant"). Amend master plan
  contracts (dated, citing D31): the new IA contract, PL/IR folded into it (say what of PL and IR stays), QF (refit on
  carry), RE (set photo).

## Write
- `docs/implementation/plans/CR20_….md`, `CR21_….md`, `CR22_….md`; append to `docs/implementation/phases_corrections.txt`;
  amend `docs/implementation/master_plan_corrections.md` (names, contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r12.md` (as r11), the milestones in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap the book leaves open.
Commit nothing. Change no code. Do not edit the book.
