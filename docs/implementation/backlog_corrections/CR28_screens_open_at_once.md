# Backlog — CR28_screens_open_at_once

## Pairing check from memory (orchestrator, 2026-12-08)
Every phone request checks its pairing in the store first (`routes::verify` → `PhonePairings::verify` →
`SqliteStore::phone_pairing_seen`: an UPDATE + a SELECT), so a phone answer waits for any holder of the store even when
its page is kept. A pairing table kept in memory (revocation clears it at once, PH1; the `seen` time written in the
background or at most once a minute, SY5) would remove that wait and one write per phone request. A security-touching
change: plan it as its own correction with the PH1/SY5 contracts, and only if the work Mac's log shows
`screen.shown screen=phone_*` slow behind `store.slow`.


## Review r1 notes (opus, 2026-12-08)
- **Kept thread load while shooting.** Every change burst of a session re-reads its four parts and page 1 of the phone's
  open sessions (one cover read per row) on the shared connection. Why it matters: it is new contention on the
  connection CR28 measures; check `store.slow scope=kept` lines in the work Mac's log before tuning (e.g. pages only
  when a phone is connected).
- **U1 tests compare answers loosely.** C2(a) checks the session view by id, C2(c) drawings by card count, C2(d) the page
  by row count; C3(b)/(c) do not assert `from=read`. Why it matters: little (C8(b) proves kept = store; `from=` is taken
  from the serve branch), but the handoff's "as the row" was generous.
- **`compositions` built from a map by photo order** in `SessionsService::view` (was `compositions_in_session`'s order).
  The orders are the same today (same ORDER BY); why it matters: a future change to one ORDER BY changes the other silently.

## Re-review r2 notes (opus, 2026-12-08)
- **Research's writes do not tell the kept set.** `ResearchRuns::shop_read` (`crates/research/src/runs.rs` :530, SH4)
  runs `read_integration_values` at a run's start without `kept.item_changed`, and the research service announces only
  `ResearchChanged`, which `KeptViews::heard` ignores. Why it matters: when the shop's product type or title changed
  since the item was adopted, or a research result changes a value a property set tests, the kept session, template and
  phone views keep the old item or set until the session's next change message. Not seen in a flow; same family as review
  r1 B1-1 (the inverse table "write → announcement"). A fix is one call in the research wiring, or `heard` treating
  `ResearchChanged` as a session change.
- **`item_changed` on a failed read.** `item_pick::read_values` and `form_read_integration` mark the kept parts stale
  also when the shop read failed (nothing written). Harmless (one extra rebuild); recorded so nobody "fixes" it into a
  missed mark.
