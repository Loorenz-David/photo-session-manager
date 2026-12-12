# Backlog: MGCb_relaunch_and_hit_shape (reviewer notes; none of them blocks)

- **MGCb reviewer r1 (note, comments): three stale mentions of the swatch and upholstery in the window.**
  - `apps/desktop/src/services/work.ts` ~92 ("`has_preview` / `has_swatch` only") and ~109 ("preview or swatch") still
    describe the old hit. `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx` ~4 and ~15 say the Mac "still
    sends a hit's upholstery (until MGCb)", and its `sent(hit, upholstery)` fixture adds a key the Mac no longer sends
    (harmless: the phone ignores unknown keys). The implementer flagged these; they were outside the plan's perimeter.
  - Why it matters: the next developer reading the window's service layer is told about a field that no longer exists.
    Route: the next phase that touches `services/work.ts` or the phone cards' tests (comment-only edits; the fixture
    can drop its `upholstery` argument).
- **MGCb reviewer r1 (note, robustness): a launch interrupted after its swap gives up the claim for the next launch.**
  - `launch()` records the new instance first (plan task 4, C2(f)). If the read fails, or the app dies in the moment
    between the swap and the launch `set`, the next launch's "previous" is that interrupted instance, not the one that
    still owns Manager's activity, so it sends `takeOver: false` and meets the old "Continued on another device" latch.
  - Why it matters: rare (a second crash within seconds of a relaunch, or Manager unreachable at exactly that launch;
    an asleep Manager has already swept the time). The fallback is today's behaviour (press Track here), never a wrong
    takeover, so the fail-closed rule holds. Route: none unless the owner sees it in use.
- **MGCb reviewer r1 (note, plan lesson): the live evidence cannot be "dated after the last commit" when a unit runs it.**
  - The Review mode asked for `manager_live_check.md` dated after the implementer's last commit; the implementer ran the
    live check inside U1 (17:44, "with uncommitted changes"), before U2's commit (17:45) and the close. Production did
    not change after `b33203af`, and the reviewer re-ran `tools/manager_local/run.sh live` on the clean committed tree
    `85035f40`: 31 passed, 0 failed (both MGCb·C5 rows PASS); the evidence file now names that commit.
  - Why it matters: future plans with a live row should either put the live run in the closing gate or have the
    reviewer run it (about a minute). Route: the coordinator (plan template lesson).
