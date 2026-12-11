# Phase MG7_completion_outbox: Every successful publish tells Manager the photography is done

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
When a publish succeeds (first publish, republish, changes only, each piece of a selection, details only, an archived
piece), Session Manager notes, in the same save, that Manager must be told the Photography work is done, for the
photographer chosen when you confirmed the publish. A background sender delivers these notes one by one, survives a
crash, a restart or a lost network, and never wakes Manager: if Manager sleeps at night, it waits for Manager's
morning (07:00 weekdays, 10:00 weekends, Stockholm time) or for your next work. Manager is told the time is not real
only for a step nobody ever worked on, when this Mac never tracked the piece; time that was really recorded is never
marked wrong by a publish. Notes Manager refuses (for example a wrong key) wait in Settings → Manager and in Health
until you save the Manager settings again.

## Try it yourself
With the local Manager running, the dev app set up as in MG2, and a Shopify dev store connected on the scratch data.
1. Switch Time tracking off, shoot `PSMT-05`, switch it back on, publish. `tools/manager_local/run.sh read PSMT-05`:
   the step is **completed** and its time **marked inaccurate**.
2. Shoot and publish `PSMT-01` with tracking on: `read PSMT-01` shows it completed with real minutes, **not** marked;
   the header shows **Tracking · PSMT-01 · published**.
3. `tools/manager_local/run.sh sleep`, then republish `PSMT-01`: the launcher's log shows no wake. Open a session
   again: Manager wakes for your work, and the note is delivered.
4. Replace the key with `wrong` and publish `PSMT-02`: Health shows a waiting completion. Paste the right key back and
   save: it is delivered.

## Choices made for you
- If no photographer is chosen when you confirm a publish, no note is made (no time was tracked for anyone). Nothing
  to change here.
- Delivered notes are kept 30 days for support, then removed. Nothing to change here.
- Deleting a session keeps its undelivered notes: Manager is still owed them. Nothing to change here.
- If Manager rejects the step reference twice, the note waits in Settings → Manager as "Manager refused the request".
  Nothing to change here.

## Not yet
- The waiting notes are listed on Settings → Manager in MG8 (Health shows them now).
- Pieces published before this version are not reported (a later republish reports them).

## Needs you
Nothing.
