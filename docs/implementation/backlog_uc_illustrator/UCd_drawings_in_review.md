# Backlog notes — UCd_drawings_in_review (reviewer, 2026-12-16)

- **2026-12-16 r1 · the landing misses drawings that arrive after the form.** `FormBody`'s landing effect runs once,
  on the first `form` answer (`landed.current = true`). If `qk.drawings(s)` has not been read yet at that moment, the
  form lands on Details and never moves to AI review, though the badge later counts the drawing. Probed by the reviewer
  with a scratch test (drawings read resolved after the form → badge 1, AI review tab not selected; file deleted).
  Why it matters: rare in practice (the photo panel's strip and the read-ahead keep the key warm), but the landing
  rule RV.3 then depends on read order. Fix: keep landing open until the drawings key has its first answer (e.g. land
  when `form` and `view !== null`, or when the drawings read is done).
- **2026-12-16 r1 · two "Waiting…" lanes for one session.** The section's `useDimensionStage` and the strip behind the
  form each run `useDrawingNotes` on the same `drawings:<session>` subject (handoff assumption 8). Why it matters: a
  note set from one side can be replaced by the other's next change; cosmetic. Merge if the owner reports a flicker.
- **2026-12-16 r1 · `useDrawingNotes(sessionId ?? -1)`.** Without a session the hook subscribes to `drawings:-1`.
  Harmless (no session -1); worth a guard if `useDrawingNotes` ever starts a read.
