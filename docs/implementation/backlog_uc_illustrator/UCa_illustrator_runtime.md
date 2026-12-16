# Backlog — UCa_illustrator_runtime (reviewer notes; none blocks)

- **2026-12-16 r1 · Redraw on an out-of-date card never shows `queued` on that card (for UCb).** The card's queue state
  follows the drawing's source photo (QS.2, and row C6(b) keeps the card `out_of_date` while the new photo's run
  waits), while Redraw now queues the photo in the slot (FP.1). So book 08D §27.4 "every action shows its new state on
  the card the moment it is accepted" is not met by the data for that case: after Redraw the card reads Out of date,
  and a second tap is refused "Already waiting". Matters for UCb: RT.4's "Waiting…" must also end on the next
  `illustrations_changed` (or 4 s), and the orchestrator may want the card to show the slot photo's run when its row
  is `out_of_date` (a plan question between §27.4/§27.7 and C6(b), not an implementer defect).
- **2026-12-16 r1 · a refused Tap the piece still emits `IllustrationsChanged` (for UCb).** TP2 stores the tap before
  queueing, so the refusal is followed by a drawings-changed event. With RT.3 ("refusal words until the next
  `illustrations_changed` or 4 s") the Tap's "Already drawing/waiting" words may be cleared at once. UCb should
  ignore the event that arrives with the refusal, or order the words after it.
- **2026-12-16 r1 · an out-of-credit 429 is still retried three times.** MC-A9 treats 429 as transient, so "No AI
  credit left" arrives after three failed attempts (C2(b) pins the three rows). No cost (failed calls), only a delay;
  a `quota` classification in the OpenAI adapter (R8 note 1) would stop it.
- **2026-12-16 r1 · plan slip in C11(c)'s bullet.** The bullet says offset "(−0.30, −0.70 …)"; from the definition
  (block rows 5..=14, centre 10, canvas height 50) dy = (10 − 25) ÷ 50 = −0.30. The test computes from the definition;
  plan lesson: give computed values only after computing them.
- **2026-12-16 r1 · FP.2's "latest run failed" exclusion is not what C6(e) exercises.** In C6(e) the failed follow
  run was queued after the out-of-date mark, so the "no run since the mark" rule already ends the follow; the
  `latest_failed` branch (a photo whose earlier run failed, then moved into another slot) has no test. Correct by
  reading (LF.3); low risk.
- **2026-12-16 r1 · one checkpoint for two units.** The interrupted Codex session left U1 and U2 interleaved; one
  commit was made (disclosed). No effect on the result; the per-unit checkpoint rule could say what to do after an
  interrupted session.
- **2026-12-16 r1 · the implementer's full app suite predates the overview query rewrite.** The reviewer re-ran it
  on the checkpoint tree: app suite 2743/0, research engine 732/0. Process lesson: after a fix at the closing gate,
  re-run the programs the fix touches in full, not only the failing module.
