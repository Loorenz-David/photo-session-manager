# Backlog: CR5_live_measurements (reviewer notes; none of them blocks)

- **CR5 reviewer r1 (note): the Mac does not enforce the phone's report rate.**
  - LM0 allows one `phone.client_stats` line per 10 s per phone. Only the phone's timer enforces this
    (`stats.ts` `REPORT_MS`). `ws.rs` logs every valid report it receives.
  - Why it matters: a paired phone with a bug (or a replayed page) that sends valid reports in a loop would flood the
    day's log and hide the lines the recipe "How to read a drop" reads. Only a paired device can do this, so the risk
    is low. Route: the cure phase that follows the measured session (a per-viewer minimum gap, or counting extra
    reports as `client_rejected_10s`).
- **CR5 reviewer r1 (note): if stop runs twice, `final` and `liveview.stopped` are written twice.**
  - `LiveRunner::stop` writes the `final: true` window and `liveview.stopped` under the existing `streaming` flag, and
    `stop` never resets that flag. This pre-dates CR5 and is recorded as assumption 3 of the implementer's handoff.
  - Why it matters: it is harmless today. But the recipe reads "the `final=true` line = the last window before live
    view stopped" as one line per stop, and a doubled stop would show a second, near-empty window. Route: backlog;
    look at it only if a measured log shows doubled stop lines.
