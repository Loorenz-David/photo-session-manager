# UCn_settings_and_export — reviewer notes (r1, 2026-12-17, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — two quick switches then a refusal can show an unsaved switch as on.** `ResearchSection.saveTrust` captures
  `before` at click time, outside the queue. Country on (save 1 in flight), Wood on (queued, `before = ['country']`).
  If save 1 is refused, the catch restores `trusted_keys: []`, but queued save 2 still sends its closure's
  `['country','wood']`; if that is refused too, the catch restores `['country']`, so Country shows on although nothing
  was saved (reopen shows the truth: the kept answer is unchanged). Narrow (two switches inside one save's latency and
  a refusal), contradicts TS.3 "the switch shows its previous state" only in that race. Fix: build the queued save's
  keys and its restore point from the section state at send time (toggle the one key), not from click-time closures.
  → next Settings › Research phase.
- **N2 — `ucn_c7` hardcodes `from/to: 19700101` against the ManualClock at 0 ms.** The setup run's local date is
  1970-01-01 only in time zones at or east of UTC; west of UTC the range misses, the export answers "nothing to export"
  and the test goes red (not silent). The plan asked for `<today>`: derive the date from `a.clock.now_ms()` as the
  export does. → test hygiene, any later phase touching `apps/desktop/src-tauri/src/lib.rs` tests.
- **N3 — the reader row (C6) runs on a hand-built zip, not on C5(a)'s export.** The tool test writes its own two
  `run.json` entries in the expected layout (assumption 3: the tool crate has no engine harness). It proves the reader,
  not the engine ↔ reader coupling; that coupling is now only guarded by the new `04_change_impact.md` row. If
  `psm-research-tool` can take `psm-research` as a dev-dependency, an end-to-end row is cheap. → research tool backlog.
- **N4 — `settings.saved outcome=saved` is logged before `apply_settings`.** The line is emitted in
  `SettingsSetContext::prepare` (after the file write and rebuild); `App::apply_settings` / `AppState::mutate` can still
  return `Err` afterwards (poisoned lock, apply failure), and then the log says saved while the caller sees an error.
  Within the delegated choice and recorded as an assumption; reported to the owner. → backlog, logging.
- **N5 — reviewer notes path.** The review prompt names `docs/implementation/backlog.md`; the plan names this file
  (new). The plan's lane file was used so parallel lanes do not edit one shared file.
