---
plan: MG6_manager_search
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MG6 — Manager search, pick and correction (backend): review r1

**Verdict: APPROVED_WITH_NOTES.** All 4 units (49 rows) hold at their boundaries, and Review mode is green. There are no
B1–B4 findings and six notes. The tracker row is set to APPROVED, and the narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker read `IMPLEMENTED (2026-12-12, codex)`.
- Checkpoints `1837e9f4` (U1), `02932a22` (U2), `7058cdfd` (U3), `c202023b` (U4) and close `ac3cf369` are in
  `git log`.
- The worktree was clean, and the code tree equals `c202023b`.

## Perimeter
- `git diff --stat 1837e9f4^ c202023b` gives 25 paths, and they equal the handoff's "Files changed" exactly:
  - production 17;
  - tests 5;
  - guide 3.
- The close commit holds the guide, the handoff and the plan.
- The plan-listed adapter files (`integrations/src/work/manager/{mod.rs, wire.rs}`) are unchanged, because MG1 had
  already built `search` and `preview`.
- `services/work/tracker.rs` is edited; it is not listed in the plan, but the handoff discloses it.
- Declared additions (`lib.rs` `collect_commands!`, `readGuard.ts` `CLASSES`) are as declared.

## Checks run (once each, foreground, one cargo at a time)
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- manager::` | 166 passed, 0 failed (42.9 s) |
| `cargo test -p psm-core --lib work` | 16 passed, 0 failed |

The implementer's full-suite stamp stands (build, `cargo test --workspace`, clippy `-D warnings`, fmt, typecheck,
`npm test` 303 files/2173). Nothing contradicts it.

## Verified correct
- **C1–C5, search** (`services/work/supplier.rs`):
  - Off without a key, before any call.
  - `search_text` gates 3…128 trimmed characters.
  - The adapter's `GET …/session-manager/items/search?q=` carries `user` and the key.
  - The kept answer per query means a re-ask makes no call.
  - Asleep: `Joiner::Search(query)` joins only for the current kept query and is barred after `FAILED`. After `READY`,
    `search_turn` re-sends the same query (3 more re-sends, 3 s apart), keeps the page and emits exactly one
    `WorkSearchReady`.
  - A flow ended without `READY` makes the search unavailable and tells it.
  - `search_stop`, or a new text, drops the memory and its images, and the flow ends `nobody`.
  - A 401 latches Off(KeyRefused).
  - The Mac and shop searches never take the work lock (C4(c) with a 2 s blocking transport).
  - The type proposal is trimmed, case-insensitive and exact.
  - C5(b): the next `set` carries only `{itemId, articleNumber, sku}`. No hit text or image address is in any file of
    the data folder.
- **No URL leaves the backend:**
  - `SupplierHitView`/`SupplierHitDto` and the phone JSON carry `has_preview`/`has_swatch` only. The phone carries
    neither.
  - `ItemSupplier::preview` sends with an empty header list (no key, no `X-Beyo-Activity`) and to https only.
  - `data_url` detects the type from magic bytes and encodes with base64 (RFC 4648, unit test).
  - Bytes live only in `SearchMemory.images`.
  - There is no fs call in `supplier.rs` or `correction.rs`. C10(b) and C16(a) scan the data folder and the temp
    folder.
- **C6, fold** (`mechanisms::work::fold`): MC-MG14 §2 exactly.
  - Byte-for-byte SKU or barcode equality.
  - Neither pair may contradict.
  - Mac before shop.
  - A row wanted by two hits folds neither.
  - `left` stays in Manager's order.
  - The command maps the window's row keys only.
- **C7–C9, pick** (`session_actions::pick_supplier`):
  - Mac row → reused; shop row → `adopt`; none → `create_item` with 05B's refusals, the same texts as `item_create`.
  - Then `Store::link_supplier_item`, in one SQLite transaction:
    - the link is inserted only when the item has none;
    - a different link is kept, and `work.link_kept` is logged;
    - the barcode is set only when it is empty after trimming.
  - C7(a) proves the rollback: a `BEFORE UPDATE OF barcode` trigger aborts the barcode write, and neither the link nor
    the barcode remains.
- **C11–C14, correction** (`services/work/correction.rs`):
  - Offered iff key + photographer + reason + switch on, and a stored `work_ref`.
  - One `MarkRequest` is built and kept per session and sent with `user`. The body is
    `{"workerId","item","photographyRef"}`.
  - `marked`/`already_marked` → `done`, and the returned ref is stored (`tsp_2`).
  - `NO_RECORDED_TIME`/`NO_PHOTOGRAPHY_TASK` → `no_time`.
  - 5xx → retried with the same request on `set_retry_delay_s` (sent at +1 s, then +2 s more) until `correction_stop`.
  - Asleep → joins `Joiner::Correction`, the same body once after `READY`, `done`, exactly one `work_changed`.
  - Stop while waking → the flow ends `nobody`.
  - Other answers (422 `INVALID_REQUEST`, 409 `PHOTOGRAPHY_REF_MISMATCH`) → `failed`, logged, no retry over 40 s.
- **C15–C19, phone:**
  - The routes call `WorkService::search_from_phone` and `image`, the same search and memory as the Mac.
  - The fold runs against the same query's Mac items without a session and the shop products.
  - `StartFrom::Supplier` runs the same `pick_supplier`. C18(b) compares the item row and links field by field against
    the Mac pick.
  - A phone search waits 10 s after its last ask. C19(b) ends the flow at 12 s, not at 9 s, so a wrong window fails it.
  - The phone's start sends one `set` with `takeOver: true`.
- **Tests:** every row has a test at the boundary it names:
  - the fake's call log (query, header, key, body);
  - the service, command or route answer;
  - stored rows, events and `work.*` log lines.

  Each asserts exact values and would fail on a wrong outcome. None is coupled to internals, so the over-engineering
  test passes.
- **H1–H8:**
  - No Manager word or contract code in core. `WORK_SUPPLIER_LINK = "manager"` lives in infra, and `mg1_c4c` is green
    (H7).
  - Commands and phone routes are thin over `WorkService`/`session_actions` (H8).
  - A pick writes only local rows (H1).
  - Photography and the Mac/shop searches are unaffected without a key (H6, M-MG5).
  - Nothing touches RAW files (H2), and no pixel work is done (H3, only base64 of fetched bytes).
- **Guide:** `02_architecture.md` §Manager (search, images, fold, pick, phone, correction, joiners), `03` (the preview
  rule) and `04` (the item-supplier row, the wake-flow joiners) are current.

## Assumptions (handoff) — none contradicts 09D
- **The core shape is `Hits{hits, truncated}` with URL-free views.** The DTO matches master plan §4.6.
- **Base64 is a small local encoder; the shop types are read once per kept answer; empty strings are unset in the
  fold.** All three are fine.
- **A failed preview gives `null`; a search 401 turns tracking Off.** The second follows 09D §4 ("a 401 at any time").
- **A correction reads `idle` during 5xx retries, and one still asleep after its re-sends goes on the retry
  schedule.** Fine, and MG8's dialog decides the wording.
- **C3(b): a heartbeat is not re-sent after `READY`.** This follows MC-MG15 §2, which wins over the row's "both
  re-sent" wording.
- **Phone:** the fold uses the same query's Mac items without a session and the shop products. Both 05B refusals are
  `sku_collision` on the wire, which is today's `start` behaviour. `phase` is snake_case.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
These are in `docs/implementation/backlog_manager/MG6_manager_search.md`, with a pointer line in
`docs/implementation/backlog.md`:
1. **One kept search is shared by the Mac dialog and the phone.** A phone search with another text can leave the Mac's
   box on "Starting Manager…". A phone ask on the same text cuts the Mac's wait to 10 s. Route: MG8 or production.
2. **A text answered "unavailable" is not retried until the text changes or the dialog closes.** Route: MG8.
3. **Phone hits lack `has_preview`/`has_swatch`.** Route: MG8·U3 planning.
4. **Master plan §11 names `sku_in_shop` as a phone code, but the wire answers `sku_collision` with the message naming
   it.** Route: coordinator fold-back; MG8·U3 must read the message.
5. **An unfolded pick creates the item and links it in two transactions.** A crash between them is recoverable by
   picking the folded Mac row. Route: none unless MG9 shows it.
6. **Plan lesson.** The header says 3 units, but there are 4. The file lists name the adapter, which needed no change,
   and omit `tracker.rs`. C3(b)'s wording contradicts MC-MG15 §2.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1, 2, 3 | MG8_search_and_correction_screens (planning/implementation) |
| 4 | coordinator: master plan §11 wording; MG8·U3 |
| 5 | MG9_live_check (observe only) |
| 6 | coordinator: MG7/MG8 plan authoring |

## Lessons for the plans
- A unit added after planning must update the plan header and the master plan §7 counts. MG6 says 3 units/36 rows;
  the real numbers are 4 units/49 rows.
- When a phase adds a wake joiner or a lane turn, list `services/work/tracker.rs` (`Inner`, `tick`).
- Rows about heartbeats in a wake should cite MC-MG15 §2 ("not re-sent; next on rhythm").

## Mutation-probe declaration
No probes were applied, and no production or test file was edited (flow.md §4: no mutation regime). No database,
settings or Keychain state was touched. Files written by this review:
- `docs/implementation/plans/MG6_manager_search.md` (Tracker line, Review log entry);
- `docs/implementation/narratives/MG6_manager_search.md`;
- `docs/implementation/backlog_manager/MG6_manager_search.md` (new);
- `docs/implementation/backlog.md` (one line);
- this handoff.

No commits were made; the runner commits.
