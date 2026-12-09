---
plan: CR31_phone_reads_one_client
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: claude-opus-5.5 (codex slot)
---
# CR31 — The phone reads one client: implement r1

## What was built
- **The phone remembers what it has read, the same way the Mac window does.** The phone's page has its own TanStack
  Query client (`apps/desktop/src/phone/query.ts`). The settings match the window's: answers are kept until the page
  reloads, nothing is retried or re-read on focus, and **reads keep going when the phone says it is offline**. The phone
  reaches the Mac over a Wi-Fi network that often has no internet.
- **The session on the phone** (`pk.session()`) follows the revision rule: an older answer never replaces a newer one.
  When the socket reconnects, the kept view is forgotten first. After the Mac app is quit and reopened, it counts
  revisions from 1 again, and the phone now accepts those lower numbers.
- **What the phone shows** (`pk.shown()`): the Mac's view plus the person's pending actions is written into the client
  at each change. The screens get that same value. If an action is refused, only that action is rolled back.
- **The Sessions screen** shows the list it already has as soon as it opens, and reads it again in the background
  (`pk.sessionsPage(n)`). Searching for a text that was searched before shows its earlier results right after the
  75 ms debounce, while a new read is out (`pk.search(kind, q)`). The shop search, the handshake (`hello`) and the
  **new item's SKU are never kept**, so two new items never get the same SKU.
- **The guard** (`lib/query/readGuard.ts`) now also covers the phone. Every export of `phone/api.ts` has a class, and no
  `phone/` file other than `phone/query.ts` may import a phone read.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR31·C1(a) | `phone/__tests__/cr31_phone_client.test.tsx` `cr31_c1a_a_session_message_reads_once_and_the_newer_view_is_shown_and_kept` |
| CR31·C1(b) | `cr31_c1b_an_older_answer_arriving_last_never_replaces_the_newer_view` |
| CR31·C2(a) | `cr31_c2a_after_a_relaunched_mac_its_lower_revision_is_shown_and_kept` |
| CR31·C2(b) | `cr31_c2b_after_a_reconnect_to_the_same_mac_one_read_and_the_view_unchanged` |
| CR31·C3(a) | `cr31_c3a_a_pending_classify_is_in_the_shown_session_before_the_answer` |
| CR31·C3(b) | `cr31_c3b_a_refusal_rolls_back_only_its_action_in_the_shown_session` |
| CR31·C4(a) | `cr31_c4a_a_read_goes_out_while_the_phone_reports_offline` (fails when `networkMode: 'always'` is removed; checked once by hand and restored) |
| CR31·C4(b) | `cr31_c4b_a_page_load_forgets_and_reads_the_session_as_before` |
| CR31·C5(a) | `phone/__tests__/cr31_sessions_kept.test.tsx` `cr31_c5a_the_sessions_screen_again_shows_the_kept_page_at_once_and_reads_it_once_more` |
| CR31·C5(b) | `cr31_c5b_the_page_read_again_replaces_what_differs` |
| CR31·C6(a) | `cr31_c6a_a_text_searched_before_shows_its_answers_after_the_debounce` |
| CR31·C6(b) | `cr31_c6b_each_new_item_reads_its_own_sku` |
| CR31·C7(a) | `lib/query/__tests__/cr30_read_guard.test.ts` `cr31_c7a_the_phone_as_built_reads_only_through_its_client` |
| CR31·C7(b) | `cr31_c7b_a_planted_phone_read_is_found` (+ `cr31_c7b_an_aliased_or_namespace_phone_read_is_found_and_query_ts_may_read`) |
| CR31·C7(c) | `cr31_c7c_every_phone_api_export_is_in_exactly_one_class` (+ `cr31_c7c_a_new_phone_export_is_unclassified`) |

Core mechanism (C7): the phone's read list `PHONE_CLASSES` in `readGuard.ts`, unit-tested in the guard test above.

## Assumptions
1. When a text is searched again, its kept answer shows at once and a new read goes out (`staleTime: 0` on the search
   hooks). This follows row C6(a), "with the read pending", and keeps search results from getting stale.
2. If a socket open forgets the kept view while a read is still out, that read writes nothing to the client. It
   answers whatever the read that replaced it answers, so no extra read happens and an answer from the old connection
   is never kept.
3. "Show more" pages are fetched into `pk.sessionsPage(n)`, but they are added to the list in the screen's own state.
   They are dropped when page 1's answer changes. A new opening shows page 1 only, as before.
4. `phoneReads.fields` (for `pk.fields(s)`) is there for completeness. No screen calls it, just as no screen called
   `sessionFields` before.
5. `PhoneApp` writes the shown session to `pk.shown()` while it renders (only when it changed) and uses the value
   it reads back. Nothing observes that key, so no React update fires during render. No screen is ever one render
   behind the reducer.
6. `SessionSync` in `phone/sync.ts` is now a small subclass of `RevisionedRead`. It overrides `opened()` to forget
   the kept view first. The shared `lib/instant/revisioned.ts` is unchanged, so the workspace is not affected.

## Deviations
- None from the plan. No existing phone test had to change. The plan expected that a Sessions-screen test might need
  re-deriving, but it passes unchanged.
- Process: I ran the full Rust suite twice in the closing gate. The second run only listed result lines that were not
  ok, because the first output had been filtered too much. Both runs were green.

## Files changed
Unit 1 (2ee630ce): `apps/desktop/src/phone/query.ts` (new), `apps/desktop/src/phone/PhoneApp.tsx`,
`apps/desktop/src/phone/sync.ts`, `apps/desktop/src/phone/main.tsx`, `apps/desktop/src/phone/__tests__/helpers.ts`,
`apps/desktop/src/phone/__tests__/cr31_phone_client.test.tsx` (new).
Unit 2 (5d672cf8): `apps/desktop/src/phone/components/SessionsScreen.tsx`, `apps/desktop/src/phone/query.ts`,
`apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`,
`apps/desktop/src/phone/__tests__/cr31_sessions_kept.test.tsx` (new), `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`.
Close: `docs/implementation/plans/CR31_phone_reads_one_client.md` (tracker line, Review log), this handoff.
No Rust, wire, route, capture-lane or live-picture file changed.

## Checkpoint SHA
- U1: `2ee630ce`
- U2: `5d672cf8`
- Close (tracker, Review log, handoff): the `CHECKPOINT (not approved): CR31 close` commit that follows these.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (phone bundle: `grep -c __TAURI dist/assets/phone-*.js` = 0) |
| `cargo test --workspace` | ok: 2208 passed, 0 failed (suite program); every other result line ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `cd apps/desktop && npm test` | ok: 266 files, 1933 tests passed |
| Unit commands: `npx vitest run src/phone` (U1), `npx vitest run src/phone src/lib` (U2) | ok: 45 files / 461 tests; 50 files / 490 tests |

## Manual try-out
On the work Mac and the phone (paired, the Mac's phone server on):
1. On the phone, open Sessions, open a session, then go back to Sessions. The list is there at once and refreshes
   quietly.
2. Type "ab" in the box, clear it, and type "ab" again. The results show as soon as the short pause after typing ends.
3. Start two New items in a row (type a text, tap "New item · …", start; come back to Sessions and do it again). Each
   one shows its own SKU.
4. Leave the phone on a session. Quit Session Manager on the Mac and open it again. When the phone reconnects, it
   shows the session again, and later changes on the Mac still reach it.
5. Optional: turn off the phone's mobile data while it stays on the studio Wi-Fi. Changes on the Mac still show on the
   phone.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
