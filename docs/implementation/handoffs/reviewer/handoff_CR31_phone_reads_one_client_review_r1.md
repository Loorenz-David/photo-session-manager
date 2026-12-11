---
plan: CR31_phone_reads_one_client
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---
# CR31 — The phone reads one client: review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Gate: plan Tracker line `IMPLEMENTED`; checkpoints 2ee630ce (U1),
5d672cf8 (U2), 93fa5a5a (close) in `git log`. Reviewed on 778455be, `git status --porcelain` clean at entry.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Perimeter.** `git diff --stat 2ee630ce^ 5d672cf8` = exactly the 12 declared paths: `phone/{query.ts, PhoneApp.tsx,
  sync.ts, main.tsx, components/SessionsScreen.tsx, __tests__/helpers.ts, __tests__/cr31_phone_client.test.tsx,
  __tests__/cr31_sessions_kept.test.tsx}`, `lib/query/{readGuard.ts, __tests__/cr30_read_guard.test.ts}`,
  `docs/guide/{02_architecture.md, 04_change_impact.md}`. Close commit: plan file + implementer handoff only. No
  existing phone test changed (the plan allowed one re-derivation; none needed).
- **Checks (Review mode, once each, sequential):** `cd apps/desktop && npx vitest run src/phone src/lib` → 50 files,
  490 tests passed; `npm run typecheck` → clean. Implementer's closing-gate stamp (build, `cargo test --workspace`
  2208/0, clippy, fmt, typecheck, `npm test` 266 files / 1933) stands; this review changed no code.
- **QC1/QC9 settings.** `createPhoneClient()` = QC1's query and mutation defaults verbatim; search keys get
  `SEARCH_GC_MS` via `setQueryDefaults(['phone','search'])`; `pk.shown()` without structural sharing (same object);
  holder `phoneClient()`/`resetPhoneClient()`; `main.tsx` provider; `usePhoneQuery` passes the client. Keys match §4.26.
- **QC9 (a)/(b), SY3 rule 5.** `SessionSync` reads via `readPhoneSession` (`fetchQuery` of `pk.session()`, function
  through `keepNewerSession`); `SessionSync.opened()` calls `forgetPhoneSession()` then `RevisionedRead.opened()`. With
  TanStack 5.108.7 (`query.js` :150, :461), `removeQueries` destroys the query → silent cancel + abort; the old
  function's `signal.aborted` keeps nothing, and `readPhoneSession`'s catch shares the replacing read. `lib/instant/
  revisioned.ts` unchanged; `refresh`/`message` still gate on `reading`, so the dedup of `fetchQuery` changes no read
  count.
- **QC9 (c), QC5.** `PhoneApp`'s `view = publishPhoneShown(state.view) ?? null`: the client holds exactly what the
  screens get.
- **QC9 (e)–(g).** Sessions page 1 via `usePhoneQuery` with `refetchOnMount: 'always'`; SY3's one-more on `stamp`
  preserved (`again` + `fetchStatus`); "Show more" pages into `pk.sessionsPage(n)`. Searches on `pk.search(kind, q)`
  after the 75 ms debounce with TanStack's `signal` (observer removal cancels a consumed-signal fetch). `newItem`
  (PS9 path untouched), `hello` (PhoneApp untouched), `searchShop` (own `AbortController`) never go through the client.
- **QC8 (phone).** `PHONE_CLASSES` classes every exported function of `phone/api.ts` once (checked against the 33
  `export const/function` names); scope `phone/` minus `phone/query.ts` and `__tests__/`; named, aliased, namespace and
  `import()` forms; planted-source tests prove the scanner can fail; `PHONE_ALLOW` empty.
- **Capture lane and live picture untouched** (PhoneApp diff = the import, `view` line and `SessionSync.read`).
- **Rows → tests, each read for "observes the outcome at the boundary, fails if wrong":**
  C1(a) one GET, p204 docked, kept rev 11 · C1(b) both reads held, rev 11 answered first, rev 10 last → dock and kept
  stay rev 11 (held by the cancellation; see note 1) · C2(a) another `boot`, rev 3 → p205 docked and kept (without the
  forget, `keepNewerSession` returns rev 50 → fails) · C2(b) one GET, dock unchanged, kept 50 · C3(a) `pk.shown()` and
  dock show 201 in Condition while the POST is held · C3(b) refusal of 201: `pk.shown()` keeps 202 only, one notice ·
  C4(a) jsdom `offline` → `onlineManager` offline; under the default `online` mode the read would pause → fails ·
  C4(b) after reset `kept()` undefined, connecting overlay until the first GET answers · C5(a) A, B shown with the
  re-read held, one more `GET /sessions?page=1` · C5(b) A′ replaces A · C6(a) "ab" results after 75 ms with the read
  held · C6(b) two `GET /items/new`, second SKU shown (a kept SKU would show PSM-0502 → fails) · C7(a)–(c) as above.
  No test asserts call counts of internals, private helpers or mocked collaborators.
- **Assumptions (6).** None contradicts book 11 rule 7, 10J LV-D26 or §5 QC9/SY3; all six are in the narrative.
- **H1–H8.** Frontend-only change on the phone's page: no external write (H1), no file touched (H2, H3), no app
  automation (H5), no core/domain change (H7), no business logic moved into UI or transport (H8). No secrets, no live
  service in tests.
- **Guide (§7A).** 02 §Frontend structure and 04 rows added and accurate to the code.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
`docs/implementation/backlog_corrections/CR31_phone_reads_one_client.md` (the plan's named file; the prompt named
`backlog.md`, the plan's file wins as for CR30):
1. `keepNewerSession` never decides in a reachable case (dedup within a connection, cancellation across an open).
2. `pk.shown()` written during render is safe only while nothing observes it; it keeps the last view when the
   reducer's view becomes `undefined`.
3. `pk.session()` is not advanced by an action's carried view (only the reducer is).
4. Process: the closing gate ran the full Rust suite twice (declared).

## Lessons for the plans
- Review prompts and plans name different backlog files (`backlog.md` vs `backlog_corrections/<phase>.md`); the
  template for the corrections track should name the plan's file.

## Write perimeter (this session)
- `docs/implementation/plans/CR31_phone_reads_one_client.md` (Tracker line; Review log entry appended)
- `docs/implementation/backlog_corrections/CR31_phone_reads_one_client.md` (new)
- `docs/implementation/narratives/CR31_phone_reads_one_client.md` (new)
- this handoff (new)
No production or test file touched; no probe applied; no archgraph state; nothing committed.
