# Phase MG9_live_check: One real run against a private Manager, with Manager's own records read back

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
One command runs Session Manager's real Manager connection against the private local Manager through a whole studio
day: open, switch, come back, publish, keep working, leave, quit; a piece with no task; a piece Manager does not know;
a piece whose SKU and barcode disagree; a manager pausing the time in Manager; a second Mac taking over; the
completion that marks a never-worked step and does not mark a worked one; the time correction; and the search and
pick. After each step it reads Manager's own records to check what Manager booked. The result is saved as evidence.
The real Manager is never called (the run stops at once if anything points elsewhere).

## Try it yourself
1. Make sure Docker is running (Manager's database and Redis).
2. `tools/manager_local/run.sh live` — about two minutes; it ends with `… passed, 0 failed`.
3. Open `docs/intention/evidence/manager_live_check.md`: one line per check, in words.

## Choices made for you
- The run uses a pretend shop, so nothing is published to Shopify. Nothing to change here.
- The evidence file records no key and no Manager ids. Nothing to change here.

## Not yet
- A run on a staging Manager, if you set one up, is optional and yours.

## Needs you
Nothing.
