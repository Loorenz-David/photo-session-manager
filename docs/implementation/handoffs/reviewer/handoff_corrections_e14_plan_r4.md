---
plan: corrections_e14
role: plan
round: 4
state: DONE
date: 2026-12-08
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — re-plan the window's data on TanStack Query: CR29 (re-planned), CR30, CR31 (changelog E14, second and third amendments)

**Summary.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24); book 11 rule 7 carries the bullets "The
window keeps its answers with TanStack Query" and "All of the window's data, one understanding"; changelog E14 carries
both amendments and names the three milestones. `master_plan_corrections.md` §5 stands in for the mechanism inventory
on this track, and v17 adds the contracts before any row uses them (§5 **QC1–QC9**, **KS** rewritten). CR28 is unchanged,
including its plan and §5 ML, OW and KV. There are three milestones, strictly after CR28 on `feature/corrections-e13`:
- `CR29_screens_kept_in_the_window` (same id, re-planned): `difficulty: high`, `depends_on: [CR28_screens_open_at_once]`.
  3 units, 12 criteria, 41 rows (5/4/3).
- `CR30_window_reads_one_client`: `difficulty: medium`, `depends_on: [CR29_screens_kept_in_the_window]`. 4 units, 14
  criteria, 39 rows (4/4/4/2).
- `CR31_phone_reads_one_client`: `difficulty: medium`, `depends_on: [CR30_window_reads_one_client]`. 2 units, 7
  criteria, 15 rows (4/3).

All three use the runner's default implementer: no `implementer:` key, no `fable`, projection off. Every unit has at
most 8 criteria. Track totals were counted with `grep` in the plan files: 31 milestones, 101 units, 396 criteria,
1,170 rows. I changed no code, committed nothing and did not edit the book.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_corrections.md` §8 (v17) and in the plans'
**Delegated choices**. Two of them belong in the narratives:
- Health reads again at each visit, but shows its last answer at once.
- Typed searches are the only kept answers that are dropped, after 10 minutes unused.

## Prompt reconciliation (for the coordinator)
The prompt's **Write** list names only CR29, "KS and the CR29 lines only", and the CR29 part of the phases comment. That
wording is carried over from round 3. The prompt's title, its body ("Plan **three milestones** … amend
`master_plan_corrections.md` to v17 (§5 KS rewritten, a new contract family … and the §3/§4.25/§6/§8/§10 lines)") and
changelog E14's third amendment ("Planned as CR29 …, CR30 …, CR31") ask for three. I followed the body. So I also
created `plans/CR30_window_reads_one_client.md` and `plans/CR31_phone_reads_one_client.md`, wrote the CR30 and CR31
rows of the master plan, and added both ids to `phases_corrections.txt`, so that `run_phase.sh all` runs them after
CR29. Reverting that is a removal of two lines from `phases_corrections.txt`; no other file depends on it.

## Write perimeter (complete)
| File | Change |
|---|---|
| `docs/implementation/plans/CR29_screens_kept_in_the_window.md` | rewritten: same id, Tracker `NOT_STARTED`, empty Review log; 3 units on the query client |
| `docs/implementation/plans/CR30_window_reads_one_client.md` | new: Tracker `NOT_STARTED`, empty Review log |
| `docs/implementation/plans/CR31_phone_reads_one_client.md` | new: Tracker `NOT_STARTED`, empty Review log |
| `docs/implementation/master_plan_corrections.md` | v17: header paragraph; §1 v17 line; §2 contracts row, a new E14 (v17) row, plans list; §3 the v16 CR29 line marked re-planned, plus a new v17 bullet (units, split reason, gates, difficulty, projection and rule-17 grounding, schema/wire, perimeter); §4.25 the `kept.ts` names and CR29 stems marked withdrawn; **§4.26** new (names, keys, stems); §5 **KS** rewritten (v17), **QC1–QC9** new, v17 notes (IA8, DS2, ML4, IA2/IA5, SY3, MC-L3.7/L1.6); §6 v17; §7 v17 tracker line; §8 v17 points; §10 CR29 row replaced, CR30 and CR31 rows, totals, sequencing and try-out lines |
| `docs/implementation/phases_corrections.txt` | the E14 comment line's CR29 part rewritten, CR30 and CR31 parts added; two ids appended |
| `docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r4.md` | this file |
**Commits:** I made none. The pipeline runner was working in this same tree at the same time, and its commit
`9f5c9f74` ("pipeline: CR27_page_view review r1") included `plans/CR29_…`, `plans/CR30_…` and `plans/CR31_…` as they
stood at that moment. My later edits are uncommitted: one line of `plans/CR31_…` (the phone guard's scope, in U2's Goal),
`master_plan_corrections.md`, `phases_corrections.txt` and this handoff. The other uncommitted files in the tree
(`crates/infra/src/sqlite/{mod.rs, store.rs, timing.rs}`, `crates/integrations/src/{instant.rs, lib.rs, views.rs}`,
`apps/desktop/src-tauri/src/{lib.rs, commands/*.rs}`) belong to the CR28 implement session now running (prompt commit
`3bb7e5a9`). They are not mine.
Not touched: code, the book, `plans/CR28_screens_open_at_once.md`, §5 ML/OW/KV, `master_plan_illustrator.md` (the DS2 v17
note is for the orchestrator to fold), any other role's prompt or handoff. No archgraph (`.archgraph/` absent). No
files outside the repository were written. An attempt to download TanStack's package for source reading was refused by
the sandbox, and nothing was written.

## CR29 in five plain lines
1. The window gets one TanStack Query client. It keeps every answer for the life of the app and never reads again on
   focus. It keeps reading when the Mac reports no network, and a refused read shows its error as today.
2. A session's photos, template and drawings live in that client, with no limit of eight. An older answer never
   replaces a newer one.
3. The Sessions page shows each search, filter and page at once, with its pills, badges, labels and covers. One
   listener for the whole window keeps it current while you are elsewhere. A hovered row is read ahead.
4. Details opens at once with the last form, AI suggestions, research and writer state. A first open shows "Loading
   the form…" in place.
5. An action's shown result is written into the client, so every part shows it at once. A refusal undoes only that
   action. Nothing is ever written from a kept answer.

## Size
CR29: 3 units, 12 criteria, 41 rows, `difficulty: high`. CR29 moves CR22's view cache under the workspace's lane and
revision rule, and the prompt allowed raising the difficulty for that. CR30: 4 units, 14 criteria, 39 rows. A
`grep` of the window found 55 files that call a data-reading service. 8 of them are CR29's screens; the CR30 plan lists
the other 47 by unit, with the reads each makes. CR31: 2 units, 7 criteria, 15 rows.
Each milestone exceeds 8 criteria because the prompt names them as milestones. Every unit has at most 8 (charter
reason recorded in §3 v17).

## Delegated choices settled (prompt §"What the re-plan must settle"; each recorded in §5 QC / §8 v17)
- **One client:** made once per webview through a holder (`windowClient()`), put in a `QueryClientProvider` in
  `main.tsx`, and passed explicitly by every hook of the client layer. With that, the 250 existing vitest files (counted with `find`)
  need no provider, and `forgetViews()` gives each test a fresh client. The settings are `staleTime: Infinity`,
  `gcTime: Infinity` (typed searches: 10 min), `retry: false`, no refetch on focus or reconnect,
  `networkMode: 'always'`.
- **KS1's bound of 100 is dropped.** A count bound would drop a session the photographer comes back to. Only typed
  searches grow without end, and those get the 10-minute rule.
- **Query keys:** §4.26. Planning found that the Sessions page's key must hold the `range` token, not
  `rangeStart(range)`, a timestamp from now that would change the key at every render.
- **Change messages → keys:** QC3's table. All 14 subscriptions of `services/events.ts`, plus the ones beside their
  services, are classified there: data goes to the bridge; notices and progress streams stay, each with its reason.
- **Revisions:** QC4. `keepNewer` and `revisioned` sit inside the client, so neither a query function nor a write can
  lower `rev`. The workspace's `RevisionedRead` stays the rule of when to read, and its reads are `fetchQuery`s that
  share one already in flight.
- **Action bridge:** QC5 puts the shown result in a key of its own (`shown(subject)`), never written over the stored
  answer (§8 v17 says why). The instant layer keeps ordering, ids and undo.
- **Replace, don't duplicate:** CR22's view cache, rows and IC4's drawings cache become keys. The bound of eight goes,
  and the v17 notes restate IA8 and DS2. `usePageData` is retired in CR30, because the guard cannot see through an
  arbitrary loader.
- **Prefetch:** the covers of each page answer are loaded ahead. Hovering or focusing a row reads that session's view,
  template and drawings, unless they are already kept and current.
- **Details:** as the prompt asks, with "Loading the form…" (§6 v16, unchanged).
- **Tests:** a fresh client per test through the shared setup. The round-2 behaviours are kept and re-derived: a
  return shows kept rows before a new answer; a change message updates a screen not on view; Details shows the last
  form at once; there is no limit of eight. No devtools.
- **Guide:** each plan names 02 §Frontend structure, 04 (change messages ↔ query keys; write ↔ keys; the guard) and
  05 §How to make an action instant.

## Findings planning made that the build must not lose
- **`networkMode`.** TanStack Query's default (`online`) pauses reads while the browser reports offline. On the Mac
  window, which reads only local commands, and on the phone, which uses a Wi-Fi often without internet, that would be
  a silent freeze. QC1 and QC9 set `always`, and CR29·C1(a) and CR31·C4(a) prove it.
- **The phone after a relaunched Mac.** A revision rule inside the client would refuse a relaunched Mac's lower
  revisions forever. QC9 (b) forgets the kept view at each socket open (SY3 rule 5), and CR31·C2(a) proves it.
- **A new item's SKU** must never be kept: CR31·C6(b).
- **Template edits** announce no session change, so today a session shows its old template view after an edit. QC7
  closes this (CR30·C10(c)).
- **Rule 17 grounding:** planning could not open TanStack's installed source. The package is not installed, and
  downloads and web fetches were refused in this session. The rows rely on v5's public contract (`master_plan` §3
  v17 lists each fact used). The implementer installs `^5.108.7` first, and a row the installed version contradicts is
  a stop-and-report.

## For the coordinator
- `master_plan_illustrator.md` §5 DS2: fold the v17 note, which replaces the v16 note.
- The CR30 inventory is the perimeter, and U4's guard finds anything it missed. CR30·U4 must come last, because a guard
  turned on before the moves would be red.
- CR31·U2 edits CR30's guard files (`lib/query/readGuard.ts` and its test) to add the phone's lists.
