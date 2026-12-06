# Backlog: CR23_phone_sessions (reviewer notes; none of them blocks)

- **CR23 reviewer r1 N1 (note, route: production; destination: CR24 or the next phase touching `session_actions`): a
  row's cover is looked up with two store reads per row.** `session_actions::row_of` → `cover` reads the session's
  remote state and then **every** photo of the session (`photos_in_session`) to find Main position 1's
  `thumbnail_path`; a page or a search of 25 rows is 50 extra store reads, and the search runs at each pause in typing.
  Why it matters: D32 / LV-D26 (7) "nothing that slows either side"; sessions with hundreds of photos make each
  keystroke's answer slower on the Mac. Fix: carry the cover photo's `thumbnail_path` in `SessionListRecord` beside
  `cover_*_preview_path` (the record already joins the cover photo) and read the remote state the list already has.
- **CR23 reviewer r1 N2 (note, route: production; destination: next phase on the session switch): the phone's guard is
  read before the switch takes its place in line.** `session_actions::leave` / `finish` check `active_session_id ==
  session_id`, then `session_switch::leave` takes its `CAPTURE_TARGET_ORDER` ticket. A Mac open of another session
  whose ticket lands between the two is applied first and then left by the phone's leave: the Mac's window shows the
  session it opened, captures go to Unassigned. Needs a Mac click and a phone tap within the same moment (the §8 v13
  case); the phone's `PhoneOpenedSession {None}` then moves the Mac window to the list, so what the person sees is
  consistent, but the Mac's open is undone. Fix: check the guard inside the claim (`claim_target`'s lock) for a guarded
  leave.
- **CR23 reviewer r1 N3 (note, route: production; destination: any phase touching the log lines): the Mac's open of an
  archived item logs a refusal while answering `Ok`.** `session_activate` maps `RemoteItem` back to `Ok(())` (MF3, the
  Mac's answer unchanged), but `session_actions::open` already logged `action.done kind=session_open … outcome=
  refused:remote_item by=mac`. Correct for the phone, confusing for someone reading the Mac's log ("the open failed"
  while nothing on screen did). Either document it in guide 05's row or log `outcome=ok` for the Mac's skip.
- **CR23 reviewer r1 N4 (note, route: production; destination: CR24 (the phone's Sessions/start screens)): while the
  phone is going to a session, the Menu button does nothing.** Assumption 13: with the target not the Mac's session
  (`away`), `onMenu` returns at once. With a tethered camera the open waits for Capture One (up to PL5 (d)'s 8 s); in
  that time LV-D26 (2)'s "the Menu always has Arranged — next and Sessions" is not reachable (‹ SKU still works, so the
  person is never stuck). Consider opening the drawer with only "Sessions" enabled while away.
- **CR23 reviewer r1 N5 (plan lesson, route: plan; destination: coordinator, CR24 and later phone plans): C15(b) and
  C15(d) state the labels the wrong way round.** Today's `nextStep` reads "Free shot" when the last template shot is
  current and untaken, and "Next shot" (dimmed) when every shot is taken; the rows say the opposite "(as today)". The
  implementer asserted the real labels plus the absence of Done (Deviation 6). A row that says "as today" should quote
  today's output from the code, or say only "not Done".
