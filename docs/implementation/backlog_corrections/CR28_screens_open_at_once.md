# Backlog — CR28_screens_open_at_once

## Pairing check from memory (orchestrator, 2026-12-08)
Every phone request checks its pairing in the store first (`routes::verify` → `PhonePairings::verify` →
`SqliteStore::phone_pairing_seen`: an UPDATE + a SELECT), so a phone answer waits for any holder of the store even when
its page is kept. A pairing table kept in memory (revocation clears it at once, PH1; the `seen` time written in the
background or at most once a minute, SY5) would remove that wait and one write per phone request. A security-touching
change: plan it as its own correction with the PH1/SY5 contracts, and only if the work Mac's log shows
`screen.shown screen=phone_*` slow behind `store.slow`.

