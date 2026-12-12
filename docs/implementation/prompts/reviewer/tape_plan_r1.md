---
plan: tape
role: plan
round: 1
date: 2026-12-11
---
# Plan the measuring-tape track (book 10I) — the tape port and run, the Mac measuring popup, the phone page, the REEKON T1M adapter

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-tape` (a git worktree, branch
`feature/measuring-tape`; the build runs here). Write documents only. **The build runs unattended overnight after you
(the owner is asleep and wants it ready to try in the morning):** every plan must be executable without a question;
anything the book leaves open is a **Delegated choice** or an implementer **Assumption**, never a card, unless it is a
material semantic change.

## Gate and read order
Gate: `docs/intention/book/10I_measuring_tape.md` reads **RATIFIED** (owner 2026-12-11, D38–D39) with its mechanism
inventory done and ratified (its "Inventory additions", changelog D40, ratified 2026-12-12 by the orchestrator under the owner’s delegation; no open card). Its contracts
MC-MT1…MC-MT14 are contract grade: plans implement them verbatim and cite them; do not restate product semantics.

Read, in order:
1. `docs/process/flow.md` (process authority; **§10 milestones of units** applies to this track), `docs/guide/README.md`,
   `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`, `05_working.md`.
2. `docs/intention/book/10I_measuring_tape.md`, **all of it**; `01_objective_and_constraints.md`,
   `14_measurement_ledger.md` (M-MT rows). The inventory handoff
   `docs/implementation/handoffs/reviewer/handoff_tape_inventory_r1.md`.
3. **The owner's design — the screens to build, faithfully** (layout, states, texts, sizes):
   `docs/intention/evidence/design/10I_measuring_mac.dc.html` (Mac popup over the dimmed session: header with item type
   and SKU, Properties → Dimensions, the square drawing zoomed to the line, the Type field, the tape menu) and
   `10I_measuring_phone.dc.html` (phone page: drawer menu, Properties with touch-size fields, Dimensions with the
   keypad). Open them as text; they are HTML/JSX-like markup.
4. What 10I builds on: `08D` (Dimension guide, its drawing and lines; §5.1 the Dimensions list and order and the count
   field; §19 lists), `08E` (Settings kit and shell), `05A`, `07` (publish), `10J` (phone page served by the Mac, its
   socket), `11` (E14: every window read through the one TanStack Query client), `12`. Evidence
   `docs/intention/evidence/reekon_t1m.md` (the SDK PDF is in the owner's Downloads; never copy it into the repo).
5. Code to read before writing a row that touches it: `crates/core/src/services/{attributes,dimension_guide,
   property_rules,template_rules,items,phone_view,health,settings}.rs`, `crates/core/src/domain/`, `crates/core/src/ports/`,
   `crates/integrations/src/{lib.rs,phone/}`, `crates/infra/src/sqlite/`, `crates/testkit/` (fakes, `TestApp`,
   `tests/suite/`), `apps/desktop/src-tauri/src/{lib.rs,state.rs,commands/}`, `apps/desktop/src-tauri/tauri.conf.json`
   and Info.plist handling, `apps/desktop/src/App.tsx`, `apps/desktop/src/features/{form,settings,shell,health}/`
   (the illustrator drawing component of 08D), `apps/desktop/src/components/settings-kit/`, `apps/desktop/src/lib/query/`,
   `apps/desktop/src/phone/`.

## Owner constraints for this plan
- **Milestones** (flow §10): each one runner phase made of units ≤ 8 criteria, a `CHECKPOINT (not approved):` commit
  per unit, one review and one fix budget per milestone, one narrative each; strictly sequential; ordered so a run that
  stops part-way leaves something usable, and typed entry with no tape always works. A suggested cut, yours to change
  with a reason: (1) backend: tape port, MC-MT1 readings, the fake tape, the tape service and status, the measuring run
  service (MC-MT2, MC-MT3, the write path, lists and counts, order changes), the count-field setting, Tauri commands and
  events, the debug-only injection seam; (2) the Mac screens: the tape button, the measuring popup (Properties →
  Dimensions) built to the design, Settings › Dimensions count field, Settings › Tape, the Health entry; (3) the phone
  API over the same run (backend); (4) the phone page built to the design; (5) the REEKON T1M BLE adapter (library,
  protocol decoding from the SDK facts, scan/pick, connect, sync window, dedupe, reconnect backoff, battery, keyboard
  mode, Info.plist usage string) and a **hardware check** the owner can run in the morning for M-MT5 (a debug screen
  or a small command that connects, counts readings and prints them; plain steps in the try-out).
- **Implementers:** `implementer: fable` on milestones that are mainly screens (owner: Fable builds the UI and its
  interactions); the runner's default (Codex; Claude Opus when Codex is out) on backend milestones. A milestone that
  mixes both is split into a backend and a screen milestone.
- **UI:** the owner's design is the authority for the measuring popup and the phone page; Settings pages are composed
  from `components/settings-kit/` (a part the kit lacks is added to the kit, generic, with its own test). No
  explanation line under the reading on either screen (owner). No Save/Skip/Retake/Confirm buttons.
- **Projection off, except `projection: yes` on the milestone holding the REEKON byte decoder** (its fixtures come
  from the SDK's figures; the inventory asks for it). **`difficulty: high`** on the run-service milestone and the BLE
  adapter milestone. Ledger rows to trace: M-MT1…M-MT9 (chapter 14, section "Measuring tape").
- **Time:** the owner wants to try this as soon as possible. Keep the number of milestones small (5–6), units lean,
  and put the Mac popup with typed entry and the debug injection early, so a part-way stop still gives a usable screen.
- **Tests (flow §4):** one behaviour test per criterion row at its boundary. The fake tape in `crates/testkit` drives
  every run row (live/stored readings, repeats, a sync burst of 1000, malformed items, disconnect/reconnect, sleep);
  the review pause and the sync window through the clock port. The BLE adapter's message decoding is a named core
  mechanism (unit tests on byte fixtures built from the SDK's documented layout). **No test needs Bluetooth, a tape,
  Shopify or Capture One.** No session may start a Bluetooth scan (a macOS permission prompt would block the night).
- **Guide:** each milestone updates `docs/guide/` for what it changes (02, 04, 05; 03 if a rule is added).
- **Manual try-out** per milestone in plain steps on this Mac (with the debug injection before the adapter; with the
  real tape for the last).
- Run in parallel tonight: the Manager track builds in another worktree. Do not plan anything that touches files of
  09D's milestones beyond what 10I needs; keep new code in new modules where the choice is free, so the two branches
  merge cleanly.

## Write
- `docs/implementation/master_plan_tape.md` (thin: goal, sources of truth, standing rules by reference to flow §10 with
  the deltas above, naming registry (port, adapter, services, tables/settings keys, commands, events, socket messages,
  log lines, test stems, exact UI texts from the book and the design), contract resolution (MC-MT* → milestone/unit),
  environment topology verified by running the commands, tracker, sequencing).
- `docs/implementation/phases_tape.txt` (header comments in the style of `phases_settings.txt`, then the milestone ids
  in order, prefix `MT`).
- One plan per milestone `docs/implementation/plans/MT<n>_*.md` with frontmatter `phase`, `title`, `difficulty`,
  `projection: no`, `depends_on`, `implementer: fable` where it applies; units with criteria tables (row id, boundary,
  input, exact outcome, trace to MC-MT*/M-MT*), Core mechanisms, Files expected to change, Delegated choices, Manual
  try-out, Closing gate, empty Review log.
- One narrative draft per milestone in `docs/implementation/narratives/` in the style of
  `narratives/CR35_export_shape.md`.
- `docs/implementation/STATUS_tape.md` (empty tracker in the style of the other STATUS files).
- The handoff `docs/implementation/handoffs/reviewer/handoff_tape_plan_r1.md` (frontmatter `plan: tape`, `role: plan`,
  `round: 1`, `state`, `date`, `actor`): files written, the phase map in five plain lines per milestone (what it builds,
  what the owner can try after it), estimated size, process deltas, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do
not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_tape_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
