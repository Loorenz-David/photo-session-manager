# Session Manager — build flow (v1, 2026-10-24)

This file is the project's process authority. The global pipeline doctrine in `~/agent-skills/`
still applies, **except where this file says otherwise; here, this file wins.** The master plan
imports it as standing rules, so every role session reads it. It will change as we learn; every
change is a dated entry in the log at the end.

## 1. Goal of the flow
Ship the MVP in days, not weeks, with the owner involved only at phase ends. Each phase runs
unattended from first prompt to approval. Questions that come up during a phase are answered
from the intention book or decided by the implementer and recorded, never asked. The owner reads
one plain-language narrative per phase and can try the result by hand.

## 2. Roles, runners, models
| Role | How it runs | Model |
|---|---|---|
| Orchestrator | this Claude session; starts runs, reads results, answers blocked sessions from the book | Opus 5.5 (owner 2026-11-26; was Fable) |
| Mechanism inventory | `claude -p --agent pipeline-inventory` | Opus 5.5 |
| Planner | `claude -p --agent pipeline-planner` | Fable |
| Implementer | `codex exec -m gpt-6-sol`, effort `medium`, or `high` when the plan marks the phase `difficulty: high` (`PSM_IMPLEMENTER=claude` → `claude -p --agent pipeline-implementer --model opus`, used 2026-10-25/26 while Codex was rate-limited; when Sol answers "at capacity" the runner retries with `gpt-5.6-terra`, effort `high`, owner 2026-10-26). **A plan with frontmatter `implementer: fable` runs implement and fix with `claude -p --agent pipeline-implementer --model fable`** (owner 2026-11-04: frontend logic and interactions are written and fixed by Fable) | Codex 6 Sol; Fable for `implementer: fable` phases |
| Fix | `codex exec -m gpt-6-luna`, effort `high` (`PSM_IMPLEMENTER=claude` → Sonnet; `implementer: fable` phases → Fable) | Codex 6 Luna |
| Reviewer, re-reviewer | `claude -p --agent pipeline-reviewer` | Opus 5.5 |
| Projection | off by default; `projection: yes` in a plan's frontmatter turns it on (`pipeline-projectionist`, Opus) | Opus 5.5 |
| Tester | **not declared.** The implementer writes the behaviour tests; the reviewer audits them. | — |

The orchestrator never polls. It starts `tools/pipeline/run_phase.sh` in the background and is
woken once, when the runner exits.

## 2A. The orchestrator
A fresh Claude session woken by the owner with `docs/process/prompts/wake_orchestrator.md`. Its
standing instructions are `docs/process/orchestrator.md`; its memory between sessions is
`docs/implementation/STATUS.md`.

## 3. The mechanical bridge
`tools/pipeline/run_phase.sh` is a shell state machine. It spends no tokens between sessions.
For one phase it: fills a prompt template from the plan file, commits the prompt, launches the
session, waits, reads the handoff's frontmatter (the chat line is the fallback), and moves on:

```
implement (Sol) → review (Opus) → APPROVED? done
                               → CHANGES_REQUESTED → fix 1 (Luna) → re-review (Opus)
                                                       → APPROVED / APPROVED_WITH_NOTES → done
                                                       → CHANGES_REQUESTED with MUST items → stop, orchestrator
```
Exit codes: `0` approved (approval commit made), `10` the orchestrator must look (blocked
session, owner cards, MUST findings after fix 1, projection amendments), `20` runner error.
`run_phase.sh all` runs `docs/implementation/phases.txt` in order and stops at the first
non-zero exit. Logs and raw session output live in `.pipeline/runs/` (not committed); prompts,
handoffs, narratives and state live in `docs/implementation/` (committed by the runner).

## 4. Tests: inputs and outcomes
This section corrects the most expensive part of earlier projects.
- **One behavioural test per criterion row**, at the boundary the row names: a service call, a
  command handler, a produced file, stored state, the calls a fake adapter received. It asserts
  the exact outcome for a given input. That is the whole proof.
- **Granular unit tests only for core mechanisms the plan lists by name** (status derivation
  order, idempotency keys, RAW hash, position math, gallery reconciliation diff, attribute type
  mapping). Still input → output, on the real function.
- **Never:** internal call counts, private helpers, generated query text, mocks of internal
  collaborators, snapshot of internals, "tests for confidence".
- **The named-mutation regime is off.** No mutation ledgers, no arming, no `executed == declared`
  gates, and reviewers never edit production code, not even temporarily, to see a test fail. A
  reviewer judges a test by reading the code it exercises and, if in doubt, by running the test
  with a changed input.
- **The over-engineering test:** if a developer changing this behaviour would have to change
  this test for any reason other than the behaviour changing, the test is the defect.

## 5. Review verdicts and the fix budget
Blocking (CHANGES_REQUESTED) **only** for:
- **B1** behaviour contradicts the intention or the plan at a boundary a user or an integration can observe;
- **B2** a criterion row has no test at its boundary, or its test cannot fail on a wrong outcome (asserts nothing, asserts the fixture, accepts several outcomes);
- **B3** a hard constraint H1–H8 or the secrets / no-live-services rules are violated;
- **B4** the build, suite, lint or typecheck is red.
Everything else is a **note** written to `docs/implementation/backlog.md`. Notes never trigger a
fix cycle. Verdicts: `APPROVED`, `APPROVED_WITH_NOTES`, `CHANGES_REQUESTED`.

**Fix budget: one automatic fix per phase.** If the re-review still finds blocking items, the
re-reviewer triages each: **MUST** (user-visible wrong outcome, hard constraint, red suite) or
**DROP** (style, more tests, refactor, speculative robustness). No MUST left → the verdict is
`APPROVED_WITH_NOTES`. Any MUST → the runner stops and the orchestrator decides: one more fix,
authorised by writing `FIX2_AUTHORISED: <reason>` in the plan's Review log and relaunching, or a
card for the owner. Never more than two fixes.

## 6. No questions during a phase
- The implementer never asks. A judgment call the plan leaves open is decided as the smallest
  option consistent with the intention chapter the plan cites, and recorded under
  **Assumptions** in the handoff. Only a contradiction between plan and intention, or a task that
  cannot be done as written, is `BLOCKED`.
- A blocked session or an owner card goes to the orchestrator, who answers from the book when the
  book answers it, and otherwise puts a decision card in the phase narrative. Owner decisions are
  batched at phase ends.
- The reviewer reads the assumptions: one that contradicts the intention is a B1 finding; the
  rest are reported to the owner in plain words.

## 6A. Hardware in sessions
Sessions may fire the shutter themselves through Capture One's `capture` command (the same
channel the adapter uses) to produce real captures for probes and manual checks. Preconditions
the owner sets once: camera tethered and awake (auto power-off disabled), a Capture One session
document open. Scripted frames land in the active capture folder and are never deleted (H2).
**The automated suite never depends on the camera or on Capture One being present**; live
behaviour is checked by probes whose results are recorded in the evidence doc and the Review log.

## 7. What the owner receives
At approval the reviewer writes `docs/implementation/narratives/<phase>.md`:
**What you can do now** · **Try it yourself** (numbered steps on this Mac) · **Choices made for
you** (each assumption in one sentence, and what to say to change it) · **Not yet** · **Needs you**
(cards verbatim, or "Nothing"). No plan references, no finding ids, no file paths outside the
steps. The orchestrator relays it verbatim. The owner reviews phases at their own pace; the
runner does not wait for them unless started with `--pause`.

## 7A. The agent guide (owner 2026-11-15)
`docs/guide/` orients any new agent or developer (start: `docs/guide/README.md`). A phase or session that
changes the architecture (a crate, service, flow, table, event), a hard rule, a coupling or a command
updates the matching guide file in the same change; the reviewer treats a stale guide row for the
changed area as a note. The orchestrator folds the book-pending list in `01_product.md` as the book
is updated.

## 8. Commits
Implementer and fix sessions make `CHECKPOINT (not approved):` commits of their perimeter only.
The runner commits prompts, handoffs, narratives and state, and makes the `APPROVED <phase>`
commit on exit 0. Pushing is the orchestrator's act at the end of a run.

## 9. Planning rules that make unattended phases possible
Phases ≤ 8 criteria; ordered so the **local workflow** (shoot, sort, live previews, export) is
usable before Shopify; each plan file carries frontmatter `phase`, `title`, `difficulty`,
`projection`, `depends_on`, a **Core mechanisms** list (the only place unit tests are allowed), a
**Delegated choices** section, and a **Manual try-out** section the narrative is built from.
Criteria rows name boundary, input, exact outcome and trace (M1–M7 or a mechanism contract).

## 4A. Test runs (owner 2026-11-11: changes can't take this long)
The full Rust suite took over an hour on the dev Mac (P70 measured why: macOS checks every newly
built program at its first start, 45–170 s each, and there were 63 test programs); since P70 it is
one test program and takes about 9 minutes warm (`cargo test --workspace`, second run; the first
run after a rebuild adds a few minutes of that check). The model's own time is under a tenth of a
phase, so test runs are still budgeted:
- **Implementer:** while working, only the phase's test module (`cargo test -p psm-testkit --test suite
  <stem>::`; P70 made the behaviour tests one test program, `crates/testkit/tests/suite/`), the changed
  module's unit tests and the touched UI test files (`cargo check -p <crate>` for compile errors). The full closing gate
  runs **once**, at the end; a failure there is fixed and only the failing files re-run.
- **Fix:** the named test files and the touched crates/features; the full suite only when shared
  code changed.
- **Reviewer:** the plan's Review mode; by default no full suite (the implementer's stamp stands).
- **Always:** one cargo command at a time, never in the background, never piped into `head`
  (two cargo processes, or a cut pipe, leave one waiting on the build lock; the P66 review lost
  most of an hour to this).
- **Timings are logged.** The runner writes `<session>.timeline` next to each session log;
  `tools/pipeline/timeline.sh <log>` prints wall-clock vs. command time and the slowest commands.

## 10. Research track: milestones on an isolated crate (owner 2026-11-12, branch `feature/agentic`)
The research agent (book 08A, 08B) is built under these rules; where they differ from §3–§9 and
§4A, this section wins for research phases only. Reason, recorded as the charter requires for
phases above 8 criteria: 24 separate phase cycles cost more in fixed overhead and test runs than
the work itself; the contracts of 08B are enumerated tables, so the risk of a bad row is low.
- **Isolation.** The engine lives in its own crate, `crates/research` (rules, stages, run engine,
  provider ports and fakes), with its own tests in that crate. The benchmark and replay tool is a
  separate crate. App code changes only at named seams (what research may write, undo, the publish
  hold, storage, commands, UI).
- **Milestone = one runner phase.** A milestone has one plan file made of **units**; each unit is
  what a phase was (≤ 8 criteria, its own rows, core mechanisms and try-out). One implementer
  session works the units in order and makes a `CHECKPOINT (not approved):` commit after each. One
  review, one fix budget (§5) and one narrative per milestone.
- **Tests.** A unit that changes no file outside `crates/research` or the tool crate runs that
  crate's tests, lint, and `cargo check --workspace`; **the app suite is not run** (no app file
  changed, so no app test can change). A unit that changes app files runs the app tests of the
  area it touches (`--test suite <stem>::`, the touched UI test files). The full app suite
  (`cargo test --workspace`) runs **once, at the end of a milestone that changed app files**, and
  never for a milestone that did not.
- **Projection** only where a plan says `projection: yes`: the publish hold and the real adapters.
- **Parallel tracks.** Milestones without a dependency between them may run at the same time,
  each in its own git worktree with its own build folder; at most two at once on the dev Mac.
- **Planner model:** Fable for this track (owner 2026-11-12), notwithstanding log v1.3.
  Implementation stays on Opus / Codex as §2 says; no plan sets `implementer: fable`.

## Log
- **2026-12-12 v1.9 (owner, measuring-tape track).** No Fable for UI milestones: a plan may carry `implementer: opus`, which runs
  implement and fix with Claude Opus 5.5 whatever the runner default (Fable uses too much of the owner's allowance).
- **2026-11-28 v1.8 (owner, corrections track).** The owner has Codex resets to use: with `PSM_CODEX_OUT=stop` the runner
  stops (exit 10, marker `.pipeline/runs/CODEX_OUT`) when Codex is out of usage instead of continuing on Opus; the
  orchestrator tells the owner, who resets Codex, then relaunches (`RESUME=1` where a handoff is DONE).
- **2026-11-26 v1.7 (owner, live preview track).** When Codex is out of usage entirely, the runner continues the
  implement and fix sessions on Claude Opus by itself (`run_phase.sh` `run_codex`), and `PSM_IMPLEMENTER=claude` now runs
  fixes on Opus too (was Sonnet; `PSM_CLAUDE_FIX_MODEL` overrides). The owner leaves the build unattended: the orchestrator
  answers blocked sessions from the book and the plan, and runs LV1→LV3 without waiting between milestones.
- **2026-11-26 v1.6 (owner).** §2: the orchestrator runs on **Opus 5.5** by default (was Fable). The models of the
  sessions it launches are unchanged (planner/reviewer Opus, implementer per plan, Fable for `implementer: fable`).
- **2026-11-15 v1.5 (owner).** §7A: the agent guide `docs/guide/` (written by Fable at the owner's request,
  verified by the orchestrator) and the rule to keep it current; `CLAUDE.md` points to it first.
- **2026-11-12 v1.5 (P70).** §4A: the behaviour tests are one test program (`--test suite <stem>::`);
  measured suite time before/after (65 min → 8 min 43 s warm).
- **2026-11-11 v1.4 (owner).** §4A test-run budget; the runner logs stream-json with timestamps
  (`.timeline`) and `tools/pipeline/timeline.sh` reads them. P66 measured: implementer 4 h 20 min
  wall-clock, 17 min model time; review 58 min, 5 min model time.
- **2026-11-08 v1.3 (owner).** No Fable for now (the owner's Fable allowance is running out): the planner runs on Opus 5.5 (`run_phase.sh` planner session `--model opus`); plans and fix plans written by the orchestrator are written on Opus; no new plan may carry `implementer: fable` (owner standing rule: never Fable for implementation). The table in §2 still names Fable for the orchestrator and planner roles; read it as Opus until the owner says otherwise.
- **2026-10-24 v1.2.** Orchestrator entry point (§2A), `archive` command, second fix by explicit authorisation.
- **2026-10-24 v1.1.** §6A: sessions may trigger captures through Capture One; suite stays hardware-free.
- **2026-10-24 v1.** Created from the owner's brief: Rust/Tauri stack, no tester role, no
  mutation regime, behaviour tests at boundaries, one automatic fix then triage, mechanical
  bridge, narratives for the owner, models per role.
