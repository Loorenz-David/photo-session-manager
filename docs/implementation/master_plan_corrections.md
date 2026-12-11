# Corrections of 28 November — master plan (v1, 2026-11-28)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7) and wins
over it on a name listed here. Process: `docs/process/flow.md` §10 (milestones of units) with the deltas of §3.
Planner: Claude Opus 5.5 (`pipeline-planner`), from book changelog **A35** (`docs/intention/book/16_changelog.md`; the
book is RATIFIED 2026-10-24, A35 recorded with the owner's answers of 28 Nov) and the amendments that point to it
(`08A` §7, §8, §9; `08B` MC-A4; `07` §Publish; `07A` MC-10; `04` S-H). Branch `feature/corrections`, worktree
`~/Desktop/Developer/Photo-Session-Manager-corrections` (from `origin/main` at `3428c782`). Running log:
`docs/implementation/STATUS_corrections.md` (the orchestrator's).
**v2 (2026-11-29, planner Opus 5.5, plan round 2):** the fourth milestone `CR4_photo_numbers_and_paid_cost` from the
**A35 follow-up (10), (11)** (owner 2026-11-29, after the CR3 review); amends §5 EK1 and SP, adds EK1A, §4.5, and the
CR4 rows of §3, §4.4, §6, §7, §8, §10.
**v3 (2026-11-29, planner Opus 5.5, plan round 3):** the fifth milestone `CR5_live_measurements` from changelog **D22**
(owner 2026-11-29, after the first real work session with the phone): measure every hop of the live picture, change
nothing else in it; no standing help texts over the phone's live preview. Adds §4.6, §5 **LM** and **NH**, and the CR5
rows of §1, §2, §3, §4.4, §6, §7, §8, §9, §10.
**v4 (2026-11-29, planner Opus 5.5, plan round 4):** the sixth milestone `CR6_right_shot_and_smooth_live` from changelog
**D23** (owner 2026-11-29, after the measured work session with the CR5 build):
- every photo lands in the shot that was current when the camera fired;
- a visible loading sweep on every photo container until its picture has loaded;
- the live picture paced on the phone, reconnected at once when shown, and its age measured;
- the helper's summary fixed, and the helper copy and build visible in the log.

Adds §4.7, §5 **LR, SW, PB, CK, RV, HC, LM1a, LM6a**, and the CR6 rows of §1, §2, §3, §4.4, §6, §7, §8, §10.
**v5 (2026-11-29, planner Opus 5.5, plan round 5):** the seventh milestone `CR7_simple_view_and_frame_position` from
changelog **D24** (book 10J LV-D22) and the first part of **D25** (book 10G §3 "Frame position"):
- a simplified view on the phone (no text on the live picture), remembered on the phone;
- a double-tap on the live screen goes back to basic (opacity 35 %, unlocked, template at full);
- a template shot's zoomed crop can be moved on the editor card; the photo and the phone get the same crop.

10G §11 property rules (the rest of D25) are not in this track yet. Adds §4.8, §5 **SV, DT, FP**, and the CR7 rows of
§1, §2, §3, §4.4, §6, §7, §8, §10.
**v6 (2026-11-30, planner Opus 5.5, plan round 6):** the eighth and ninth milestones, from the rest of changelog **D25**
(book 10G §11, property rules):
- `CR8_property_rules`: the shared mechanism (conditions on an item's properties, narrowest wins), rules stored on a
  template as differences, the effective template, and every reader of a session's template reading it (the rule chosen
  again when a property changes; placed photos keep their shot and framing; a log line; the rule named on the Mac and
  the phone);
- `CR9_rule_editor_and_session_fields`: the Rules editor under the type's cards (three pickers per condition, the
  rule's shots on the same cards) and the New session dialog's properties step.

Adds §4.9, §4.10, §5 **PR, ET, RU, RE, NS**, and the CR8/CR9 rows of §1, §2, §3, §4.4, §6, §7, §8, §10.
**v7 (2026-11-30, planner Opus 5.5, plan round 7):** the tenth and eleventh milestones, from changelog **D26** (book 10G
§12, after the owner's first use of the CR9 editor):
- `CR10_rule_sets_and_order_per_set`: rules shown and named as **sets** with the Original first; a set bar above the cards;
  the set frame and line; × that says what it does; a set's own final and shooting order that sessions and the phone
  follow; "Set in use"; the `template.rule` line after commit (CR8 backlog); a quick crop drag after the zoom slider kept
  (CR7 backlog);
- `CR11_all_fields_and_comparison`: every field of the type's form in set conditions with "is any of" for every kind
  (made-up values, comma decimals, "Fields could not be read"), and the side-by-side comparison of a card with a shot of
  another item type's template.

Adds §4.11, §4.12, §5 **ET6, RE5, RE6, ZD, CP**, dated v7 amendments of **PR, ET4, RU5, RU7, RE1, RE3, RE4**, and the
CR10/CR11 rows of §1, §2, §3, §4.4, §6, §7, §8, §10.
**v8 (2026-11-30, planner Opus 5.5, plan round 8):** the twelfth to fourteenth milestones, from changelog **D27** (book
10J **LV-D23**, 10G §12 rule 6 amendment, after a real work day with the CR11 build):
- `CR12_fewer_trips_and_fixes`: the session revision in every answer, the phone's own actions answered with the new state,
  one read for several changes, pictures and app files kept by the phone, no database write per picture; a camera that
  dropped reconnects without the 75 s hang; opening a session without waiting for Capture One; an unchangeable storage
  warning told once; files the ledger filed taken without the 1 s look; one measurement locating the live freezes; the
  comparison's two crop previews together;
- `CR13_instant_actions`: request ids, and one pending layer on the phone showing every action at once by the Mac's own
  rules (choose, Next, retake, move, delete, Main/Condition, reframe), undone quietly with a reason when refused;
- `CR14_quick_picture`: the live frame at the exposure as the photo's picture on the Mac and the phone, under the sweep,
  croppable, until Capture One's preview; the phone's shutter showing its own frame and moving on at once.

Adds §4.13–§4.15, §5 **CP5a, SY, RQ, PL, QP, DF** and the v8 notes on CS, PB, LM, SW, PH, and the CR12–CR14 rows of §1,
§2, §3, §4.4, §6, §7, §8, §10.
**v9 (2026-12-01, planner Opus 5.5, plan round 9):** the fifteenth to seventeenth milestones, from changelog **D28** (book
10J **LV-D24**, 10G §13, 08A §7 amendment, 08C §6 and §7 amendments, 09 Shopify adapter amendment; the owner tried the
CR14 build in real work):
- `CR15_shutter_first`: the Mac shows the quick picture (its window may read the quick folder); the phone's shutter is
  sent at once and names its shot; on the Mac it never waits for the pairing's turn or a session view; no capture
  autofocus after a tap-to-focus that succeeded in the last 10 s; one session view per revision and its cost logged; the
  tap time logged;
- `CR16_framing_on_the_quick_picture`: framing on the quick picture at once on the phone and the Mac, held on the exposure
  and carried to the photo at arrival;
- `CR17_shop_values_review_and_writer`: a picked product brings its shop values (and their precedence over stored rows,
  set conditions, research's re-read), barcode search, the instant AI review page, the publisher's rules, arrow keys on
  a template card.

Adds §4.16–§4.18, §5 **SF, SA, QF, SH, IR, WR, TK**, the dated v9 amendments of **SY2, SY3, RQ3, PL2, PL4, PL5, QP4, QP5,
QP6, PR2**, and the CR15–CR17 rows of §1, §2, §3, §6, §7, §8, §10.
**v10 (2026-12-01, planner Opus 5.5, plan round 10):** the eighteenth milestone `CR18_smooth_updates` from changelog
**D29** (book 11 "Updating to a new version", decisions 1–4; the work Mac's update of that morning left the new app
bouncing until a restart, then the keychain asked again for every saved key):
- quitting always ends within a few seconds (a hard deadline, the stops side by side, the quit logged and flushed; a
  terminate signal quits like ⌘Q); the camera helper ends within 2 s of the app going; a helper of an earlier run is
  ended at start, nothing else;
- an installer step in the zip (quits the running app, asking first; puts the new one in Applications, keeping the old
  one until the new one is in place; opens it); one release command; one local signing identity so the keychain stops
  asking.

Adds §4.19, §5 **QT, HE, LO, IN, RS, SG** and the M39 reading, and the CR18 rows of §1, §2, §3, §6, §7, §8, §9, §10.
**v11 (2026-12-01, planner Opus 5.5, plan round 11):** the nineteenth milestone
`CR19_shutter_always_fires_and_number_conditions` from changelog **D30** (book 10J **LV-D25**, amending LV-D24 (2); 10G
**§14**; the owner tried the CR17 build: a shutter right after a tap-to-focus did not fire, yet the phone moved to the
next shot):
- the helper holds the tap's focus (the half-press) until the shutter, a new tap or clear, 10 s, the live view stopping
  or the camera letting go; a press made without focusing that brings no exposure within 1.5 s is pressed again once with
  focusing; a press with no exposure in its bound is reported; the app sends a capture without focusing only on a held
  focus;
- the shot moves on only when the camera fired: the phone keeps the shot current until the camera's report, and a capture
  the camera did not take says "The camera did not take the picture" on the phone and the Mac;
- set conditions on fields whose choices are numbers compare as numbers; number fields gain greater than and less than.

Adds §4.20, §5 **FH, NR, AX, NC**, the dated v11 amendments of **SF4, SF6, QP7, PL5 (d), PR1, PR3, PR4, PR6, RE1, RE3**,
the carry-over fix of **RS3** (CR18 backlog note 1), and the CR19 rows of §1, §2, §3, §6, §7, §8, §10.
**v12 (2026-12-06, planner Opus 5.5, plan round 12):** the twentieth to twenty-second milestones from changelog **D31**
(book 11 **"Instant actions, one standard"** decisions 1–6; 06 Classification amendment 2026-12-06; 10G **§15**; the owner
tried the CR19 build: the Mac's Main / Condition / Delete and "Arranged — next" wait; a split photo refused reframing; a
set could not change a shot's photo):
- `CR20_split_reframe_and_set_photos`: every framing is fitted to the photo's frame when that frame changes or a framing
  made on another frame is carried to it, and photos stored unfitted are repaired at start (§5 **FR**); a set's own
  example photo, name and description for a type shot (§5 **OP**);
- `CR21_instant_standard`: one instant mechanism for the Mac and the phone (§5 **IA**, written before the rows that use it:
  subjects and lanes, the pending list, request ids end to end, revisions in core, one shared set of rules, one classify
  rule, told once / read once, the timing log, what is never instant) and its first users: Main / Condition / Delete,
  undo / redo, "Arranged — next", the views that listen;
- `CR22_instant_everywhere`: the rest of decision 3's first wave on IA, the AI review page and the phone moved onto it.

Adds §4.21, §5 **FR, OP, IA**, the dated v12 amendments of **QF4 (d), QF5, ET1, ET2, RE1, RE4, PL, RQ, SY1, IR, SH1**,
and the CR20–CR22 rows of §1, §2, §3, §6, §7, §8, §10.
**v13 (2026-12-06, planner Opus 5.5, plan round 13):** the twenty-third and twenty-fourth milestones from changelog
**D32** (book 10J **LV-D26** "Sessions from the phone", (1)–(8): the owner wants to move from item to item on the phone
without walking back to the Mac):
- `CR23_phone_sessions`: one set of session actions the Mac and the phone both call (§5 **SX1–SX7**: search, the open
  sessions, covers, open, leave, finish); the Mac window following the phone (§5 **MF**); the phone's Sessions screen,
  ‹ SKU, Done and the Menu's rows (§5 **PS1–PS8**);
- `CR24_phone_start_session`: starting a session from the phone (a Mac item, a shop product, a New item), the set-fields
  step and the barcode scan (§5 **SX8–SX10, PS9–PS11**), with the Mac's item commands moved onto the same actions.

Adds §4.22, §5 **SX, MF, PS**, the dated v13 notes on **IA1, IA9, PH4, SY, SH1, LV-D18**, and the CR23–CR24 rows of §1,
§2, §3, §6, §7, §8, §10. **Contract first:** the rules the phone predicts for a session action (PS2–PS4) and the Mac's
following rule (MF2) are written here before any row uses them. **IA amendment:** the phone's session actions are on its
one lane under the subject `sessions` (v13 note on IA1).
**v14 (2026-12-06, planner Opus 5.5, plan round 14):** the twenty-fifth milestone `CR25_split_frame_and_rule_units` from
changelog **D33** (book 10G **§16**: the owner, trying the CR24 build, still saw a split photo refuse reframing seconds
after Capture One's full photo replaced the preview; and a set condition could only be typed in mm):
- the cause, verified in code: the master's frame is stored without a revision or an event (so neither app learns it),
  and the Mac's editor never changes the frame it opened with; every save then sends a rect made on the preview's frame
  and the core validates it on the master's;
- a framing save carries the frame it was made on (`made_on`, additive) and the core fits it before validating; the
  master sites announce the photos whose frame changed; the Mac's editor follows the frame; a refusal logs its photo,
  reason and both frames (§5 **FM**);
- a unit picker on measured set conditions, a default unit from the type's own values, the conversion in core (§5 **CU**).

Adds §4.23, §5 **FM, CU**, the dated v14 notes on **QF4, QF8, IA12, FR1, FR3, PH4b, RE1, RE3, PR6, NC3, NC7**, and the CR25 rows of
§1, §2, §3, §6, §7, §8, §10. **Contract first:** the fit rule (FM2) and the unit rule (CU2–CU3) are written here before
any row uses them.
**v15 (2026-12-08, planner Opus 5.5, plan round 15; changelog E13):** two milestones of this track on branch
`feature/corrections-e13` (from `origin/main` df9b7e0d), with the illustrator's `IC4_piece_and_points` between them
(`master_plan_illustrator.md` v3):
- `CR26_batch_and_compare` (E13 (1), (5); book 07 §Publish amendment, 10G §12 rule 6 amended 2026-12-08): every
  unpublished session can be ticked, "Review & publish N" counts only the publishable ones, a ⋯ on the selection bar
  queues Research again and Write texts again for the selection with exact queued/skipped counts (§5 **BA**, BP v15);
  Compare also offers the shots of the same item type (§5 CP v15).
- `CR27_page_view` (E13 (6); book 06 §Page view): the photo panel's page view — the photos the shop page will show, in
  publish order, framed, two columns, the panel twice as wide; G and a button switch; remembered (§5 **PV**).

Adds §4.24, §5 **BA, PV**, the dated v15 amendments of **CP** and **BP**, the v15 notes, and the CR26/CR27 rows of §1, §2,
§3, §6, §7, §8, §10. **Contract first:** the batch rules (BA2–BA3: what is skipped and why) and the page's photo list
(PV1: the publish rule's own derivation) are written here before any row uses them.
**v16 (2026-12-08, planner Opus 5.5, plan round 16; changelog E14):** two more milestones on `feature/corrections-e13`,
after `CR27_page_view` (book 11 "Instant actions, one standard" **rule 7**, "Screens open with what was last seen", and
its amendment of the same day after the work Mac's log):
- `CR28_screens_open_at_once` (the Mac side): every acquisition of the store's one connection timed, a line per read that
  feeds a screen and per screen open on the Mac and the phone (§5 **ML**); a session view built under one acquisition, the
  window and an overtaken switch never waiting, nothing holding the connection across Capture One, the camera or the
  network, the session's pictures loaded ahead (§5 **OW**); every unpublished session's views kept ready from start-up,
  current by the change messages, answering the Mac's open and the phone's Sessions screen and open (§5 **KV**).
- `CR29_screens_kept_in_the_window`: one place in the window keeps each screen's last answer (§5 **KS**): the Sessions
  page per question and page, Details and its AI review, the session views and drawings without the bound of eight.

Adds §4.25, §5 **ML, OW, KV, KS**, the v16 notes on **IA8, SA2, DS2, DF2**, and the CR28/CR29 rows of §1, §2, §3, §6, §7,
§8, §10. **Contract first:** what is kept, when it is stale and when it is served (KV3–KV4, KS2–KS3), and where the
connection may be held (OW4), are written here before any row uses them.
**v17 (2026-12-08, planner Opus 5.5, plan round 17 (prompt `corrections_e14_plan_r4`); changelog E14, second and third
amendments; book 11 rule 7 bullets "The window keeps its answers with TanStack Query" and "All of the window's data, one
understanding"; `CLAUDE.md` Frontend line):** the window's kept answers live in **one TanStack Query client**
(`@tanstack/react-query` v5), not a homemade `kept.ts`; every read of the window's data goes through it; the phone's page
gets its own. CR28 is unchanged (§5 ML, OW, KV untouched). Three milestones, strictly after CR28:
- `CR29_screens_kept_in_the_window` (re-planned, same id): the foundation (the client, its keys, the revision rule inside
  it, the one event bridge, the action bridge, the test reset) and the screens of rule 7 (the Sessions page with its
  pills, badges, labels and covers; a session's views and drawings; Details and its AI review).
- `CR30_window_reads_one_client`: every other read of the window, `usePageData` retired, and the read guard.
- `CR31_phone_reads_one_client`: the phone's page on its own client.

Adds §4.26, §5 **QC** (QC1–QC9), rewrites §5 **KS** (v17), adds the v17 notes (IA8, DS2, ML4, KS1's bound), and the
CR29–CR31 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:** the client's settings (QC1), the revision rule inside
it (QC4), the bridge's table (QC3), what an action writes into it (QC5) and what the guard counts as a read (QC8) are
written here before any row uses them.
**v18 (2026-12-09, planner Opus 5.5, plan round 18 (prompt `corrections_e15_plan_r1`); changelog E15; book 11 "The
app's database stays fast as it grows", rules 1–5):** one more milestone on `feature/corrections-e13`, after
`CR31_phone_reads_one_client`:
- `CR32_database_stays_fast`: the indexes every frequent question needs (one numbered migration `023_query_indexes.sql`
  and the ensure steps of the tables they make) and a suite check that asks SQLite for the plan of every query the app
  runs on a year-sized database (§5 **DB1**); finished and failed jobs and the Capture One hook log cleared after two
  weeks in small batches, keeping what is still needed, the hash question read from the result (**DB2**); a render retry
  reusing its row (**DB3**); `synchronous=NORMAL`, `PRAGMA optimize`, a housekeeping thread once after the kept views
  are ready and then daily (**DB4**); the jobs table's size, the clearing and a slow job claim logged (**DB5**).

Adds §4.27, §5 **DB** (DB1–DB5) and the v18 notes, and the CR32 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
what the plan check counts as a finding and what it may allow (DB1 (d)–(g)), the clearing's keep rules (DB2 (c)) and
which render row a retry reuses (DB3) are written here before any row uses them.
**v19 (2026-12-09, planner Opus 5.5, plan round 19 (prompt `corrections_e16_plan_r1`); changelog E16; book `08D` §18
rules 1–2):** one more milestone on `feature/corrections-e13`, after `CR32_database_stays_fast`:
- `CR33_published_not_drawn`: the illustrator's automatic trigger (the start-up scan, a photo's arrival, the quiet
  timer, the `place` run of a line change) never starts a run for a session whose `published_at` is set, and says so once
  per session in the log; the no-call line and value redraws go on; a person's Draw, Redraw, Send back still run (§5
  **PD1**). A drawing's session change gets its own kinds, `drawing` (a run's delivery) and `drawing_redrawn` (a no-call
  redraw), in place of `app` (**PD2**), counted in `PublishedChanges` and named in the "Changed after publishing" note
  (**PD3**, §6 v19).

Adds §4.28, §5 **PD** (PD1–PD3) and the v19 notes, and the CR33 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
what counts as published and which paths are automatic (PD1 (a)–(d)), and which write path gives which kind (PD2) are
written here before any row uses them.
**v20 (2026-12-09, planner Opus 5.5, plan round 20 (prompt `corrections_e17_plan_r1`); changelog E17; book `08D` §19
rules 1–5, MC-DI1 amended, `05A` MC-9 and `07A` type map rows `decimal_list`):** one more milestone on
`feature/corrections-e13`, after `CR33_published_not_drawn`:
- `CR34_lengths_in_cm`: the shop's `list.number_decimal` becomes the editable core type `decimal_list` (type map both
  ways, canonical form, per-entry minimum, any-entry number conditions, the publish round trip, no defaults) (§5
  **LC1**, **LC2**); a decimal or decimal-list field in a Dimensions guide is a length in centimetres: the guide offers
  it, the form marks it, its line shows "120 cm" without a unit lookup (**LC3**, **LC5**); a guide dimension's field can
  be changed keeping its id and every line, re-baselining the drawings' value snapshots so nothing is redrawn by the
  change itself (**LC4**); a list dimension is drawn by one **repeated parts** line: a part name, a side, one segment per
  entry on one row, an optional total, the ends asked in the spots call, a count mismatch never guessed, Place points per
  part, count changes asking again (**LC6**, **LC7**); the form, the phone and the AI filters (**LC8**); research
  converts a guide length to cm, never fills a list, and the writer states lengths with cm (**LC9**).

Adds §4.29, §5 **LC** (LC1–LC9) and the v20 notes, and the CR34 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
the list's canonical form and comparison (LC1 (e), (g)), what counts as a guide length (LC3 (b)), the field change's
snapshot rewrite (LC4 (e)), the parts spec, question, answer and placement (LC6 (a)–(h)) and when a count change asks
again (LC7 (c)) are written here before any row uses them.
**v21 (2026-12-09, planner Opus 5.5, plan round 21 (prompt `corrections_e18_plan_r1`); changelog E18; book `08D` §20
rules 1–5):** one more milestone on `feature/corrections-e13`, after `CR34_lengths_in_cm`:
- `CR35_export_shape`: the engine fits the whole composed drawing (piece, lines, numbers, border) inside a frame at the
  1600 px long edge, centred, the rest transparent, never cropped (§5 **ES1**); Settings → Illustrator → "Exported shape"
  (`illustrator.export.shape`: `1:1` shipped default, `4:5`, `3:4`, `2:3`, `4:3`, `3:2`, `as_drawn`), read live (**ES2**);
  every composition of a delivered drawing uses the setting and records it in `illustrations.export_shape`, while the
  highlight and reference renders stay as drawn (**ES3**); a change of the setting recomposes the drawings of unpublished
  sessions with no call, approval kept, never a published session or one being published (**ES4**); the card and the
  large view show the frame (**ES5**).

Adds §4.30, §5 **ES** (ES1–ES5) and the v21 notes, and the CR35 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
the frame's size and the fitted composition (ES1 (b)–(c)), where the shape is recorded and who writes it (ES3 (c)), how
a change is noticed and which drawings it recomposes (ES4 (a)–(h)) are written here before any row uses them.
**v22 (2026-12-09, planner Opus 5.5, plan round 22 (prompt `corrections_e19_plan_r1`); changelog E19; book `08D` §21
rules 1–4):** one more milestone on `feature/corrections-e13`, after `CR35_export_shape`:
- `CR36_lines_across_and_sums`: extension lines start a small gap outside the drawing's outline and never cross the
  piece, the measured ends unchanged (§5 **LA1**); each line is drawn Outside (today) or Across (on what it measures, no
  extension lines), a gap line Across by default at a height in the opening chosen in the editor, the middle by default
  (**LA2**); a sum line draws the sum in cm of two or more dimensions, named "A + B", in a slot of its own beside its
  members' lines, not drawn while a member has no value (the card says which), redrawn with no call when a member changes
  (**LA3**); the parts total is retired (**LA4**); the line editor (**LA5**); at the update, parts totals become sum lines
  (Original and sets), every gap line reads Across with no write, and every unpublished settled drawing is recomposed once
  without a call through CR35's path (**LA6**).

Adds §4.31, §5 **LA** (LA1–LA6) and the v22 notes, and the CR36 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
the extension start (LA1 (a)–(c)), the opening height (LA2 (d)–(e)), the stored keys and their defaults (LA2 (a)–(c)),
the sum line's slot, value and caption (LA3 (a), (e)–(f)), which keys redraw a sum (LA3 (g)–(h)), the switch (LA6
(a)–(e)) and the layout version (LA6 (f)–(h)) are written here before any row uses them.
**v23 (2026-12-10, planner Opus 5.5, plan round 23 (prompt `corrections_e22_plan_r1`); changelog E22; book `08D` §22
rules 1–3):** one more milestone, on branch `feature/settings-kit` (the Settings track VA1–VA5b is approved on it; CR36
is on it too), after `CR36_lines_across_and_sums` and `VA5b_try_on_pieces`:
- `CR37_nothing_to_draw`: a line **counts** only when its measurement has a value on the piece (a sum: every member) and
  it is not left out; only counted lines decide Needs points, its reason and the card's unplaced list, are drawn and
  are asked in a spots or example call (§5 **NV1**, **NV2**); a value that comes later places its line, a rule line at
  once with no call, a named-spot or example line by one `place` run, or Needs points when no run may start (**NV3**);
  "Not on this piece" for a measurement that is not required, stored per illustration as `{line id: the line's entry}`,
  kept through Redraw, every recompose, a value change and a new photo, dropped at the first composition after its guide
  line changes, undone by "Show it again" (**NV4**); a line that becomes Needs points asks for approval again (**NV5**);
  unpublished drawings that were Needs points are recomposed once with no call (layout version 2, **NV6**); the card's
  data, two commands and the window (**NV7**).

Adds §4.32, §5 **NV** (NV1–NV7) and the v23 notes, and the CR37 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
what "has a value" is (NV1 (a)), which line the reason and the offer name (NV1 (f)), which callers ask only counted lines
(NV2 (a)), what a newly counted call line is (NV3 (a)), the mark's shape, when it applies and when it is dropped (NV4
(a)–(b), (f)), the approval transition (NV5) and which drawings version 2 recomposes (NV6 (b)) are written here before
any row uses them.
**v24 (2026-12-10, planner Opus 5.5, plan round 24 (prompt `corrections_e23_plan_r1`); a defect against
`master_plan_settings.md` §5 EX.2, EX.4 and `master_plan_illustrator.md` GS, no book change):** one milestone on branch
`feature/settings-kit`, after `CR37_nothing_to_draw`:
- `CR38_set_view_examples`: a view a set adds (stored in `dimension_guide_set_views`, ids from 2^40) is resolved like an
  Original view everywhere the Settings Views page and its assistant read it: its guide is its set's effective guide (§5
  **VS1**); its shot's photo is the photo that set shows for the shot (a type shot: the set's own photo, else the
  Original's; a shot the set added: that shot's photo), and an Original view on a shot a set added finds that shot too
  (**VS2**); making, using and offering example drawings, the lines on the example, As published, Try on, a drawn line's
  confirmation and the assistant all go through them (**VS3**, **VS4**); a shot with no photo says so in words (**VS5**).

Adds §4.33, §5 **VS** (VS1–VS5) and the v24 notes, and the CR38 rows of §1, §2, §3, §6, §7, §8, §10. **Contract first:**
the view's home and guide (VS1 (a)–(d)), the shot's photo (VS2 (a)–(f)), which callers use them (VS3) and what the
sources offer (VS4) are written here before any row uses them.
**v25 (2026-12-10, planner Opus 5.5, plan round 24 (prompt `corrections_e23_plan_r1`); changelog E23; book `08D` §23
rules 1–5):** one more milestone, after `CR38_set_view_examples`:
- `CR39_beside_the_part`: a line's side can be **Beside the part**, stored as `beside: true` beside the line's side,
  which stays its fallback (§5 **BE1**); on each piece the side is decided from where the line's ends landed (a whole-piece
  line from where the piece reaches furthest), with a dead zone in the middle of the piece where the fallback is used,
  and never with a call (**BE2**, **BE3**); the side it landed on is stored with its ends (**BE4**); a line that landed on
  the other side takes that side's next free row after the lines already there (**BE5**); the example drawing in
  Settings, As published and Try on show where it lands (**BE6**); a switch costs no call, recomposes unpublished
  drawings and leaves published ones untouched (**BE7**); sets change it like any part of a line (**BE8**); the setup
  agent proposes it (**BE9**); the line card offers it with a one-line hint (**BE10**).

Adds §4.34, §5 **BE** (BE1–BE10) and the v25 notes, and the CR39 rows of §1, §2, §3, §6, §7, §8, §10. **Contract
first:** how Beside is stored and how old rows read (BE1), what "nearer" is and the dead zone (BE2), where the side is
decided and stored (BE3, BE4), the rows (BE5), what a switch does on published sessions and to the example call (BE7)
and the texts (§6 v25) are written here before any row uses them.
**v26 (2026-12-10, planner Opus 5.5, plan round 25 (prompt `corrections_e24_plan_r1`); changelog E24; book `08D` §24
rules 1–4):** one milestone on branch `feature/settings-kit`, after `CR39_beside_the_part`:
- `CR40_cut_at_crossings`: every drawing the engine composes is described as strokes (extension lines, dimension line,
  ticks, number box) before it is drawn (§5 **XG1**); a crossing is an extension line meeting another line's extension
  line, dimension line, tick or number, or two dimension lines meeting, never strokes of one line nor a guide two lines
  share (**XG2**); the longer of two crossing extension lines is cut, an extension line always yields to a dimension line,
  tick or number, and dimension lines, ticks and numbers are never cut (**XG3**); the cut is a gap of two line weights on
  each side of the crossed stroke, with stubs shorter than four line weights dropped except the one that meets its own
  dimension line (**XG4**); the line layer draws the pieces, nothing else changes, and a drawing with no crossing is
  drawn exactly as before (**XG5**); unpublished drawings are recomposed once at layout version 3, published ones are
  not touched (**XG6**); Settings names the lines that cross and suggests the other side when it would shorten the cut
  line's guide lines (**XG7**), on the example drawing and over the pieces Try on tried, never while shooting, with no
  call (**XG8**, **XG9**).

Adds §4.35, §5 **XG** (XG1–XG9) and the v26 notes, and the CR40 rows of §1, §2, §3, §6, §7, §8, §10. **Contract
first:** the strokes (XG1), what counts as a crossing (XG2), which line is cut (XG3), the gap and the stubs with their
numbers (XG4), the layout version (XG6), the pairs and the suggested side (XG7) and the texts (§6 v26) are written here
before any row uses them.
**v27 (2026-12-11, planner Opus 5.5, plan round 26 (prompt `corrections_e25_plan_r1`); changelog E25; book `08D` §25
rules 1–5, and a defect found the same day):** two milestones on branch `feature/settings-kit`, after
`CR40_cut_at_crossings`:
- `CR41_lines_reach_drawings` (the defect): a view's lines saved in Settings reached existing drawings only after a
  restart or a change to that session; every Settings save of a Dimensions guide now tells the illustrator the guide's
  item type, and the next runner turn scans that type's sessions exactly as the start-up scan does (§5 **LN1–LN5**).
- `CR42_publish_approves_drawings` (E25): what a publish sends no longer waits for a hand Approve (**PA1**); the
  preview counts the drawings sent, approved by this publish, flagged by the check and not ready (**PA2**); the
  confirmation approves in its own transaction exactly what it freezes (**PA3**), with an event and a log line (**PA4**);
  a resumed publish sends them without asking again (**PA5**); who approved is stored and the card says "Approved by
  publishing" (**PA6**); the Publish window's line, Check and the bridge (**PA7**).

Adds §4.36–§4.37, §5 **LN** (LN1–LN5), **PA** (PA1–PA8) and the v27 notes, and the CR41/CR42 rows of §1, §2, §3, §6,
§7, §8, §10. **Contract first:** which saves notify (LN1 (a)), what a turn scans (LN2), why by item type (LN4), what is
sent and not ready (PA1), the counts (PA2), the per-entry approval rule and its transaction (PA3 (a)–(c)), who
approved and how long it means anything (PA6 (a)) and the texts (§6 v27) are written here before any row uses them.
**v28 (2026-12-11, planner Opus 5.5, plan round 27 (prompt `corrections_e26_plan_r1`); changelog E26; book `08D` §26
rules 1–4, defects):** one milestone on branch `feature/settings-kit`, after `CR42_publish_approves_drawings`:
`CR43_place_points_parts`.
- **PX2:** a part's stored points are listed while its line is still unplaced.
- **PX4:** one helper names every line Settings shows with the fields' labels. The example drawing's crossing note
  and As published stop showing field keys.
- **PX1:** Place points draws the drawing, its lines and its handles in one box, where the drawing is shown, measured
  again on every resize.
- **PX3:** a Done that stored something reads the points again, and stays open once on the first line or part still
  without a place, saying so.

Adds §4.38, §5 **PX** (PX1–PX5) and the v28 notes, and the CR43 rows of §1, §2, §3, §6, §7, §8, §10. **Contract
first:** these are written here before any row uses them:
- the frame and its measurement (PX1 (a)–(c));
- what the points view lists for an unplaced parts line (PX2 (a));
- when Done reads again, stays open and closes (PX3 (a)–(c));
- the one naming helper and its readers (PX4 (a)–(c));
- the texts (§6 v28).

## 1. Goal
Build A35 (1)–(9): the owner's corrections after daily use of research, the search window and publishing. Semantics live
in A35 and the chapters it amends; §5 below is what A35 leaves to planning: the exact rules of the mechanisms that can
fail silently. Where A35 and this file differ, A35 wins and this file is amended. **v2:** also the A35 follow-up
(10) one numbering for photos and (11) paid AI cost stays counted (milestone CR4). **v3:** also D22 (1) the live
picture measured end to end and (2) no help texts over the phone's live preview (milestone CR5). **v4:** also D23 (1)
the right shot (the late-exposure match narrowed, §5 LR), (2) the loading sweep (§5 SW), (3) the live picture made
smoother (phone playout, reconnect when shown, frame age, helper summary fix, helper copy and build lines; §5 PB, RV, CK,
LM6a, LM1a, HC) (milestone CR6). **v5:** also D24 (1) the phone's simplified view (§5 SV), (2) the double-tap back to
basic (§5 DT), and D25's frame position (10G §3; §5 FP) (milestone CR7). **v6:** also D25's property rules (10G §11):
the shared mechanism, rules as differences, the effective template and its readers (§5 PR, ET, RU; milestone CR8), the
editor and the session-creation properties (§5 RE, NS; milestone CR9). **v7:** also D26 (10G §12): sets, the set bar,
order per set, the word "set", and two carry-overs (§5 ET6, RE5, RE6, RU5, RU7, ZD; milestone CR10); every field and
"is any of" for every kind, and the side-by-side comparison (§5 PR v7, RE1, RE3, CP; milestone CR11). **v8:** also D27
(10J LV-D23 (1)–(4) and its three fixes, 10G §12 rule 6 amended): fewer trips, the day's fixes and the crop previews
together (§5 SY, DF, CP5a; milestone CR12); instant actions on the phone (§5 RQ, PL; milestone CR13); the quick picture on
both apps (§5 QP; milestone CR14). LV-D23 opens the phone's sync, its pending chain (PH9.5a), the live hub's newest frame
(read, never changed) and the preview order to this track; the hub's delivery, `LatestSlot`s, `PhoneTimings`, the
playout (PB), the sidecar's pacing and the camera-side items stay unchanged. **v9:** also D28 (10J LV-D24 (1)–(6), 10G
§13, 08A §7 (a)(b), 08C §6 and §7 amendments, 09 amendment): the shutter first, faster answers and the Mac's quick picture
(§5 SF, SA; milestone CR15); framing on the quick picture (§5 QF; milestone CR16); the shop's values at pick and their
precedence, barcode, the instant review page, the publisher's rules, arrow keys on a template card (§5 SH, IR, WR, TK;
milestone CR17). LV-D24 opens to this track the capture's autofocus flag (the adapter's `af`; the helper unchanged) and
the phone server's turn and answers; the live picture's delivery stays unchanged. **v10:** also D29 (book 11 "Updating
to a new version", decisions 1–4): the quit's bound, the helper's end, leftovers at start, the installer, the release
command and the local signature (§5 QT, HE, LO, IN, RS, SG; milestone CR18). D29 opens to this track the app's exit hook,
the helper's stdin reader and `version` line, the camera runtime's first spawn, and new release tooling under
`tools/release/`; the helper's camera work, the phone server and the camera runtime's other paths stay unchanged.
**v11:** also D30 (10J LV-D25 (1)–(3), 10G §14): the focus held until the shutter, the retry with focusing and the
capture's bound, the shot moving on at the exposure on the phone, the "did not take the picture" notice (§5 FH, NR, AX;
milestone CR19, U1–U3), and number conditions on numeric choice and text fields (§5 NC; CR19·U4). D30 opens to this
track the helper's capture, focus job and exposure association (the SDK-facing camera work: S1, the press, the waits),
the phone's `shownOf`, and the rule tests' storage; the live picture's delivery, `predict`, the prediction case file and
the Mac's binding rule (CS5) stay unchanged.
**v12:** also D31 (book 11 "Instant actions, one standard" decisions 1–6, 06 amendment 2026-12-06, 10G §15): framings
fitted to the photo's frame and the repair at start (§5 FR), a set's own photo for a type shot (§5 OP; milestone CR20);
the instant standard and its first users on the Mac (§5 IA; milestone CR21); the rest of the first wave, the AI review
page and the phone on the standard (§5 IA; milestone CR22). D31 opens to this track the composition frame adoption
(`adopt_frame_tx`) and QF's carry, the rule-change storage, the phone's revision counter and request memory (moved to
core, the phone's wire unchanged), the phone's prediction rules and pending fold (moved to `apps/desktop/src/lib/instant/`
with no change in what the phone does), the Mac's review, history, arranged, composition, template-editor and AI-decision
commands (request ids, revisions), and every Mac view that listens to the change events. Publishing, export, research
runs, the camera's capture, Capture One's own work and the shop's reads and writes stay as they are (IA10).
**v13:** also D32 (10J LV-D26 (1)–(8)): sessions from the phone — search and open any session, the open sessions with
small covers, ‹ SKU, Done after the last shot, the Menu's Arranged — next and Sessions, the Mac following (§5 SX1–SX7,
MF, PS1–PS8; milestone CR23); starting a session from the phone with the set-fields step and the barcode scan (§5
SX8–SX10, PS9–PS11; milestone CR24). D32 opens to this track the phone's screens and wire (append only, LV-D18), the
session switch's callers (`session_switch` itself unchanged), the Mac's session and item commands' Rust bodies (moved
into `session_actions`, their answers unchanged) and the Mac's route following a phone switch. The live picture, the
capture path, Capture One's switch and the Mac's New session dialog's TypeScript stay as they are.
**v14:** also D33 (10G §16 decisions 1–2): a framing made on the frame the person saw is fitted to the photo as stored,
never refused because the frame changed, the change of frame announced and the refusal logged (§5 FM), and a unit picker
with a default unit and conversion in set conditions (§5 CU; milestone CR25). D33 opens to this track the composition
save path (`CompositionService::set_unrecorded` and its callers), the master sites of `ExportService`, the Mac's editor
machine and framing saves, the phone's Reframe save, and the set editor's conditions. The 1 px tolerance, the quick
picture's routes, resets and the phone's set-fields step stay as they are.
**v15:** also E13 (1), (5), (6) (07 §Publish amendment, 10G §12 rule 6 amended, 06 §Page view): batch Research again and
Write texts again on the sessions list and the selection of every unpublished session (§5 BA, BP v15), Compare within the
item type (§5 CP v15; milestone CR26); the photo panel's page view (§5 PV; milestone CR27). E13 opens to this track the
sessions list's selection and bar, two batch entries on the research engine (`run_many`, `request_many`, over the
existing per-session paths), `TemplateComparisonsService::comparison_set`'s refusal and the Compare picker, one read on
`PublishService` and the workspace's photo panel. A single session's Run again, writer request and publish, the
publish rule (`frozen_main`), comparison storage and display, and the panel's normal view stay as they are. E13 (2)–(4)
are the illustrator's (`IC4`).
**v16:** also E14 (book 11 rule 7 and its 2026-12-08 amendment): measured screens and store (§5 ML), the open that never
waits (§5 OW), the kept views of every unpublished session for the Mac and the phone (§5 KV; milestone CR28), and the
window's kept screens (§5 KS; milestone CR29). E14 opens to this track every acquisition of the store's connection
(`SqliteStore::locked`), the session and template view builds (one transaction), `SwitchOrder::claim`'s answer, the
slow-step funnels (Capture One's `GatedScripting::call`, the HTTP transports, the camera providers, their testkit fakes)
and any code the detector finds holding the connection across them, a new kept set on `AppHandles` with its start-up
thread and hub observer, the serve points of `session_get`, `template_session_view`, `illustrations_list` and the phone's
`/sessions` and open, the template commands' announcement, and in the window `lib/instant/`, the Sessions page and its
side reads, Details' reads and the workspace's pictures. What is stored, published or exported, the instant actions
(IA), the phone's wire and screens, Capture One's switch steps (A10, A16), and Settings, Health and the publish
confirmation stay as they are.
**v17:** also E14's second and third amendments (book 11 rule 7, last two bullets): the window's kept answers in one
TanStack Query client, its change messages listened to once, an action's shown result written into it, a hovered
session read ahead (§5 QC, KS v17; milestone CR29); every other read of the window through it, `usePageData` retired, a
suite check refusing reads around it (§5 QC; milestone CR30); the phone's page on its own client (§5 QC9; milestone
CR31). E14 (v17) opens to this track `apps/desktop/package.json` (one dependency), `main.tsx`, a new `lib/query/`, every
window file that reads a service (the inventory of the CR30 plan) and, in CR31, the phone's `main.tsx`, `PhoneApp.tsx`,
`sync.ts`, `query.ts` and Sessions screen. What is stored, published or written, the instant layer's ordering, ids,
undo and predictions (IA), the phone's wire and Rust stay as they are.
**v18:** also E15 (book 11 "The app's database stays fast as it grows", rules 1–5): every frequent question answered by
an index and a suite check on every query's plan (§5 DB1), finished jobs and the hook log cleared after two weeks keeping
what is still needed (DB2), a render retry reusing its row (DB3), SQLite kept in shape (DB4), measured (DB5); milestone
CR32. E15 opens to this track the store's open (pragmas), a new numbered migration (indexes only) and the ensure steps'
index lines (research's `TABLES`, the illustrator's tables, `research_feedback`), `job_due`'s statement,
`new_render_job`, `arrival_insert`'s hash question, `timing.rs` (a per-scope work threshold), a new housekeeping thread on
the App, `KeptViews::is_ready`, and the suite's new check (with `syn` as a test dependency). What the app shows, stores
for an item or publishes, the job runners, the kept views' content and every screen stay as they are.
**v19:** also E16 (book `08D` §18 rules 1–2): no automatic drawing run for a published session (§5 PD1) and the drawing's
own reasons in "Changed after publishing" (PD2, PD3; milestone CR33). E16 opens to this track the illustrator's trigger
(`scan_session`, `redraw_lines`' place run, `IllustratorLive`), `research::store::put_illustration` and its callers,
`published_changes`, `PublishedChanges` and its response, and `changeReasons`. What is published, the person's illustrator
actions, the drawings and `app` rows already written, the phone and the Sessions page's reads stay as they are.
**v20:** also E17 (book `08D` §19 rules 1–5): the shop's `list.number_decimal` becomes the editable core type
`decimal_list` (§5 LC1, LC2); a decimal or decimal-list field in a Dimensions guide is a length in cm (LC3, LC5); a guide
dimension's field can be changed keeping its lines (LC4); a list is drawn by one repeated-parts line (LC6, LC7); the
form, the phone, the filters, research and the writer follow (LC8, LC9); milestone CR34. E17 opens to this track
`CoreType` and every exhaustive match on it, the Shopify type map and `core_definition`'s validations, `canonicalize`,
`sameness`, `property_rules`, `takes_no_default`, `form_get`'s definitions, the guide's eligible fields and a new field
change, `place.rs` (values, labels, drawn lines), the engine's `lines`, `spots`, `layer` and `ports`, the spots call, the
human points' key, `redraw_values`, `IllustrationCard`, the line editor, Place points, the form's inputs, the phone's
StartStep and `kind_of`, research's `field_class`, `value_schema`, `descriptor` and `map_output`, and the writer's values.
What Dimension fields do, the drawings already delivered, the publish flow and every other line rule stay as they are.
**v21:** also E18 (book `08D` §20 rules 1–5): the engine's frame (§5 ES1), the Exported shape setting (ES2), every
composition in its shape and recorded (ES3), recomposed without a call on a change for unpublished sessions (ES4), the
frame shown on the card and the large view (ES5); milestone CR35. E18 opens to this track the engine's `compose` and
`ComposeOptions`, the illustrator settings slot and its Settings row, `place::{webp, compose_view}`, the run's result,
`recomposed` / `store_redrawn`, the two renders, the `illustrations` table (one ensure-step column), the turn's scan
(`IllustratorLive`, `illustrator_scan`, `scan_session`) and the card's and large view's markup and CSS. The style call,
the long edge, Place points, Keep as guide, the publish flow, the phone and the drawings already in the shop stay as they
are.
**v22:** also E19 (book `08D` §21 rules 1–4): extension lines that stop at the piece (§5 LA1), Outside / Across with the
height in the opening (LA2), sum lines (LA3), the parts total retired (LA4), the line editor (LA5), the update-time
switch and the one recompose (LA6); milestone CR36. E19 opens to this track the engine's `lines` (`LineSpec`, a new
`drawn_layout`), `layer` (`stacked_rows`, `canvas_margin`, `line_svg`) and `compose`, `GuideLineSpec` and its reader,
`effective` / `marked`, the guide service's line API (a sum add, the place rule), `guide.rs` (`replace`, `set_replace`,
`dimension_field`), the ensure steps (one column, one once-only switch), `place.rs` (`line_spec`, a line's keys, labels,
drawn lines), `actions.rs` (`captions`, `line_name`, `redraw_shape`, `store_redrawn`), the run's result, two commands and
the bindings, and the line editor. The spots call, the measured ends, the publish flow, the phone and the drawings
already in the shop stay as they are.
**v23:** also E22 (book `08D` §22 rules 1–3): lines that count (§5 NV1), no call for the others (NV2), the value that
comes later (NV3), Not on this piece and Show it again (NV4), approval asked again (NV5), the one recompose of drawings
that were Needs points (NV6), the card and the window (NV7); milestone CR37. E22 opens to this track `place.rs`
(`compose_view`'s marks, the state's and reason's lines, `LAYOUT_VERSION`, the mark's storage), the run's `go` and
`result`, `actions.rs` (`recomposed`, `store_redrawn`, `redraw_lines`, `redraw_values`, `redraw_shape`, the list's card,
two new actions), Try on's one `compose_view` call (no marks), one ensure-step column, `IllustratorApi`, two commands and
the bindings, `DimensionCard.tsx` and `DimensionStage.tsx`. Placement itself (`place_lines`), the spots and example
calls' shapes, Place points, Keep as guide, the Settings Views page and Try on's behaviour, the publish flow and the
phone stay as they are.
**v24:** also the defect the owner found on 2026-12-10 (a set's own view could not get its example drawing): a set's view
resolved like an Original view on every Settings read (§5 VS1), its shot's photo as its set shows it (VS2), the example
reads and the draft confirmation through them (VS3), the free sources (VS4), the words for a shot with no photo (VS5);
milestone CR38. It opens to this track `setup.rs` (`example_guide`, `example_photo`, `example_sources`, `example_use`),
one new store read (`dimension_guide_set_of_view`), `DimensionGuideService::draft_guide` (made public as `view_guide`),
`view_draft_confirm`, and in the window `ViewsPage.tsx`'s `makeExample` and `words.ts`. The example call, its prices,
the piece's drawings, the guide's storage and the shooting templates stay as they are.
**v25:** also E23 (book `08D` §23 rules 1–5): Beside the part stored beside the fallback side (§5 BE1), the side decided
per piece from the ends with no call (BE2, BE3), stored with the ends (BE4), the rows on the side it lands (BE5), the
example drawing, As published and Try on (BE6), a switch (BE7), sets (BE8), the setup agent (BE9), the line card (BE10);
milestone CR39. E23 opens to this track `GuideLineSpec` and every literal of it, the engine's `LineSpec` (two fields) and
`stacked_rows`, `place.rs` (`place_lines`, `settled_placements`, `geometry_json`, `placements_from`), `actions.rs`
(`redraw_lines`' example re-ask and its published skip), `setup.rs` (`lines_on_example`, `published_drawn`, `line_move`,
the setup schema, answer and instruction), the drafts (one ensure-step column, `DraftPatch`, `DraftProposal`,
`draft_confirm`), their commands and bindings, and `LineCard.tsx` / `ViewsPage.tsx`. The calls, their prices, the
spots call's parts question, Place points, the publish flow, the phone and every existing line and drawing stay as they
are.
**v26:** also E24 (book `08D` §24 rules 1–4): the strokes of a composed drawing (§5 XG1), crossings (XG2), which line is
cut (XG3), the gap (XG4), the line layer draws the pieces (XG5), the one recompose at layout version 3 (XG6), the pairs
and the suggested side (XG7), the crossings of the example drawing and of Try on (XG8), the notes in Settings (XG9);
milestone CR40. E24 opens to this track a new engine module `crates/illustrate/src/cross.rs`, `layer::line_svg`'s
extension strokes, `place.rs` (`LAYOUT_VERSION`, `layout_outdated`, `Composed`), `setup.rs` (`TryResult`, Try on, a new
`example_crossings`), `IllustratorApi`, one new command and one DTO field with the bindings, and in the window
`ViewsPage.tsx`, `TryOnPanel.tsx`, `words.ts` and the query layer (`keys.ts`, `reads.ts`, `readGuard.ts`,
`services/viewSetup.ts`). Sides, rows, placement, the calls, values, publishing, the session's cards and the phone stay
as they are; no line is moved for a crossing.
**v27:** also a defect against `08D` §6 step 5 / GS.7 (a Settings save reaches drawings at the next turn: §5 LN;
milestone CR41) and E25 (book `08D` §25 rules 1–5, amending HD2 and M-DI2: confirming the publish approves the drawings,
§5 PA; milestone CR42). They open to this track `illustrator/trigger.rs` (`IllustratorLive`, `illustrator_scan`; never
`scan_session` or the redraws), `IllustratorApi`, the commands of `commands/dimension_guide.rs` and two of
`view_setup.rs`; `mechanisms/illustrations.rs`, the publish service's partition, preview and confirm, `StoreTx`, the
`illustrations` table's ensure step, research's `set_approved` and card, the preview and card DTOs with the bindings,
`PublishPopover.tsx`, the bridge and `DimensionCard.tsx`. The upload and update steps, the damage report, condition
photos, the calls, the hand Approve and the phone stay as they are.
**v28:** E26, defects against book `08D` §7.2, §17 item 3, §19 rule 4 and §24 rule 3 (book `08D` §26 rules 1–4: Place
points with parts and the crossing note's names; §5 PX; milestone CR43). It opens to this track:
- in research: `illustration_points_get`'s parts branch, `place::line_name` (moved from `actions.rs`), a
  `field_labels` helper, and the names of `lines_on_example` and `try_on`;
- in the window: `PlacePoints.tsx` and `workspace.css`'s `.place-*` rules.

These stay as they are: placement and its precedence, `place_parts`, the drawing's states and reasons, how points are
stored, the card, the large view, the Views page's own names, the notes' wording, the commands and DTOs, and the
phone.

**Not in this track:** live preview (10J untouched) and the phone, **except** CR5's measurements and hint removal (D22;
nothing in the live picture's pacing, frames, hub, timings or reconnect rules changes, §5 LM0) and CR6's D23 changes
(the phone's pacing, its reconnect when shown, the `clock` text, the loading sweep; still unchanged: the Mac's hub,
`LatestSlot`s, `PhoneTimings`, PH5a, the PH7 delays after a close, the camera-side pacing and frame bytes; and the
camera-side items D23 leaves to the owner's word: RAW size, pull rate during uploads, re-encoding), and CR7's D24
changes (the live screen's text in simplified view, the basic double-tap; the dock, control bar, Preview gestures and the
live picture's delivery unchanged); shooting templates (10G), **except** CR7's frame position (D25 first part) and CR8/CR9's property
rules (v6, 10G §11; their non-goals stay out: rules shared between types, conditions on anything but the item's
properties, several rules at once, the measuring tape reusing the mechanism; v7, CR10/CR11's 10G §12: its non-goals stay
out: comparing with a photo from a real session, comparisons on the phone, editing the compared template from the
comparison); a Claude Design prototype (owner: "a simple and straight
forward design using what we already have": existing components and tokens only, `docs/intention/evidence/design_handoff.md`);
the export of research files (MC-A11) does not gain the evidence kind; the measuring tape (10I, parked).

## 2. Sources of truth (additions to `master_plan.md` §2)
| Content | Where |
|---|---|
| What each correction means | changelog A35 (1)–(9) and the amended chapters named above |
| Exact rules of this track's silent-failure mechanisms | §5 of this file (HD, BP, SP, ZM, RL, SL, PN, PM, EK; v3: LM, NH; v4: LR, SW, PB, CK, LM6a, RV, HC, LM1a; v5: SV, DT, FP; v6: PR, ET, RU, RE, NS; v7: ET6, RE5, RE6, ZD, CP and the dated v7 amendments of PR, ET4, RU5, RU7, RE1, RE3, RE4; v8: CP5a, SY, RQ, PL, QP, DF and the v8 notes; v9: SF, SA, QF, SH, IR, WR, TK and the dated v9 amendments; v10: QT, HE, LO, IN, RS, SG and the M39 reading; v11: FH, NR, AX, NC and the dated v11 amendments; v12: FR, OP, IA and the dated v12 amendments; v13: SX, MF, PS and the v13 notes; v14: FM, CU and the v14 notes; v15: BA, PV, the v15 amendments of CP and BP, the v15 notes; v16: ML, OW, KV, KS and the v16 notes; v17: QC, KS rewritten, the v17 notes; v18: DB and the v18 notes; v19: PD and the v19 notes; v20: LC and the v20 notes; v21: ES and the v21 notes; v22: LA and the v22 notes; v23: NV and the v23 notes; v24: VS and the v24 notes; v25: BE and the v25 notes; v26: XG and the v26 notes; v27: LN, PA and the v27 notes; v28: PX and the v28 notes) |
| What E26 decides (CR43; v28; defects) | changelog E26 (2026-12-11); book `08D` §26 (rules 1–4), read with §7.2 (Place points), §17 item 3 (the lines by name), §19 rule 4 (a parts line: each part listed, the drawing waits until every part has a place), §24 rule 3 (the crossing notes); `master_plan_illustrator.md` §5 DI2.7, PP; §5 PX and the v28 notes of this file; §5 QC (QC2, QC7), LC (LC7), XG (XG8, XG9) |
| What E25 decides (CR42; v27) | changelog E25 (2026-12-11); book `08D` §25 (rules 1–5, amending HD2 and M-DI2), read with §6 step 4, §7.1 (Approve / Unapprove), §10 (publishing), §14 (M-DI2, M-DI5); `07A` MC-10 (the frozen confirmation), MC-H3.6 / `10H` (details only), `01` H4 (resume); `master_plan_illustrator.md` §5 PB (PB.1–PB.6), IS (IS1, IS2), DI3; §5 PA and the v27 notes of this file; §5 QC (QC3), PD (PD2) |
| What CR41 fixes (v27; no book change) | changelog E25's last sentence (2026-12-11: a view's lines saved in Settings reached drawings only after a restart or a session change); book `08D` §6 step 5, §20 rule 4, §24 rule 4; `08E` (the Views page saves at once); `master_plan_illustrator.md` §5 DI5.2, DI5.6, DI5.7, GS.7; §5 LN and the v27 notes of this file; §5 PD (PD1), DB (DB1) |
| What E24 decides (CR40; v26) | changelog E24 (2026-12-10); book `08D` §24 (rules 1–4), read with §16 rule 2 (catalogue lines: slash ticks, the number in a gap, light lines), §16 rule 4 (rows), §20 (export size, rule 4: recompose unpublished, published untouched), §21 (Outside / Across, extension lines that stop a gap outside the piece, sum lines), §23 (Beside the part lands per piece); `08E` VA-D14 (As published), VA-D15 (Try on); `master_plan_settings.md` §5 EX (SV.2, As published), TO (Try on); `master_plan_illustrator.md` §4.1 (`layer.rs`, `compose.rs`), DI2, LS.7; §5 XG and the v26 notes of this file; §5 LA (LA1, LA6 (f)–(h)), NV (NV6), BE (BE5, BE6), ES (ES4) |
| What E23 decides (CR39; v25) | changelog E23 (2026-12-10); book `08D` §23 (rules 1–5), read with §3 "Line", §5.3 (rules, placement, rows), §16 rule 4 (no two lines share a side and row; next free row), §20 rule 4 (recompose unpublished, published untouched), §21 (Outside / Across, extension lines, sum lines), §22 (lines that count); `08E` VA-D11, VA-D12 (the setup agent's proposal, the line card); `master_plan_settings.md` §5 EX, XC (XC.4), TO, DR, SC, RC; `master_plan_illustrator.md` §5 DI2, GS (GS.3, GS.7), LS.7; §5 BE and the v25 notes of this file; §5 LA (LA1, LA2), NV (NV1, NV4), PD (PD1 (e)) |
| What CR38 fixes (v24; no book change) | the owner's report of 2026-12-10 (Bedside Tables, set "Quantity is 1", view "flat front" on Shot 3: "Make the example drawing" did nothing, no `view_setup.example` line); `master_plan_settings.md` §5 EX (EX.2 (a)–(b), EX.4 "`example_path` of the effective template's container"), TO, DR, SC; `master_plan_illustrator.md` §5 GS (GS.2–GS.4: a set's own views, GS.4 a view may use a shot a set added); §5 OP (CR20: a set's own photo of a type shot); §5 VS and the v24 notes of this file |
| What E22 decides (CR37; v23) | changelog E22 (2026-12-10); book `08D` §22 (rules 1–3), read with §6 steps 5–6 (no-call redraws keep approval; hand points and a new photo), §7.1 (the card's actions), §19 rule 3 (Required), §21 rule 3 (a sum with a member without value); `master_plan_illustrator.md` §5 DI3.7, DI4, DI5.6, DI5.7, IS1, IS5, GS.7 (as amended by the v23 notes); `master_plan_settings.md` §5 XC, TO; §5 NV and the v23 notes of this file; §5 ES (ES4's guards), LA (LA3 (e)–(f), LA6 (f)–(h)), LC (LC7 (c)), PD (`may_queue`); the owner's screenshots of 2026-12-10 (Side Tables › "side flat": Shelf height not required, Depth; a stool's drawing with only 46.5 cm, "Needs points", "Show where "Shelf height" goes", Place points, Remove) |
| What E19 decides (CR36; v22) | changelog E19 (2026-12-09); book `08D` §21 (rules 1–4), read with §5.1 (one dimension per view), §5.3 (line rules, halo), §5.4 (numbers), §6 (no-call redraws keep approval), §19 rules 1 and 4 (cm, parts lines), §20 rule 4 (recompose unpublished only) and MC-DI1 (a Dimension's conversion); `master_plan_illustrator.md` §4.1, DI2, DI5.7, GS.7 (as amended by the v22 notes); §5 LA and the v22 notes of this file; §5 ES (CR35's recompose, extended), LC (CR34: LC4 (e), LC6, LC7), PD (CR33); the owner's screenshots of 2026-12-09 (front gap under the piece, side clearance across the leg, extended view's total) |
| What E18 decides (CR35; v21) | changelog E18 (2026-12-09); book `08D` §20 (rules 1–5), read with §5.2 (settings read live), §6 step 5 (a value redraw keeps approval), §8 (reference drawings), §18 (published sessions) and §10's last bullet; `master_plan_illustrator.md` §4.1 (`compose.rs`), §4.5 (the settings slot), DI5.7, GS.7, §8 "Output size" (as amended by the v21 notes); §5 ES and the v21 notes of this file; §5 PD (CR33: what "published" is, the `session_changes` kinds) |
| What E17 decides (CR34; v20) | changelog E17 (2026-12-09); book `08D` §19 (rules 1–5 and its last paragraph), MC-DI1 (amended), read with §5.1, §5.3, §5.4, §6 step 5, §7.1, §7.2, MC-DI2, MC-DI4; `05A` MC-9 (row `decimal_list`); `07A` type map (row `list.number_decimal`) and M20; `10G` §11, §14; `08B` MC-A2, MC-A4; `master_plan_illustrator.md` §5 DI1, DI2, DI4, DI5.7, GS, PP (as amended by the v20 notes); §5 LC and the v20 notes of this file; the owner's shop read of 2026-12-09 (the planning prompt: `list.number_decimal` value `["25.0","25.0","25.0"]`, validation `min` `0.0`) |
| What E16 decides (CR33; v19) | changelog E16 (2026-12-09); book `08D` §18 (rules 1–2 and its last paragraph), read with §6 steps 1, 5, 6 and §10's last bullet, and book `07` "Dirty" (A10: `ChangedPill`, `published_changes`); `master_plan_illustrator.md` §5 DI5.2, DI5.6, DI5.7, PB.6 (as amended by the v19 notes); §5 PD and the v19 notes of this file |
| What E15 decides (CR32; v18) | changelog E15 (2026-12-09); book `11` "The app's database stays fast as it grows" (rules 1–5; with rule 7's "the app's data is one shared connection" and "Measured"); guide `03` §Persistence rules, §Fast data, one understanding; §5 DB and the v18 notes of this file; SQLite's public documentation for `EXPLAIN QUERY PLAN` (eqp.html), `PRAGMA optimize` / `analysis_limit` / `synchronous` (pragma.html) and WAL (wal.html) |
| What E14's second and third amendments decide (CR29 re-planned, CR30, CR31; v17) | changelog E14, second and third amendments (2026-12-08); book `11` rule 7 bullets "The window keeps its answers with TanStack Query" and "All of the window's data, one understanding"; `CLAUDE.md` Frontend line (TanStack Query, E14); §5 QC, KS (v17) and the v17 notes of this file; TanStack Query v5's public guides (Important Defaults, Network Mode, Query Invalidation, Updates from Mutation Responses) |
| What E14 decides (CR28, CR29) | changelog E14 and its amendment (2026-12-08); book `11` "Instant actions, one standard" rule 7 (with rules 1–6 it extends: rule 4 "told once, read once", rule 5 "measured"); read with `10E` (A16: the filing target follows the request at once), `10J` LV-D26 (the phone's Sessions screen and open), `08D` §17 item 2 (drawings with the session); §5 ML, OW, KV, KS and the v16 notes of this file (IA8, SA2, DS2, DF2) |
| What E13 decides (CR26, CR27) | changelog E13 (1), (5), (6); book `07` §Publish (the 2026-12-08 amendment: select every unpublished session, ⋯ Research again / Write texts again, exact counts, Publish N), `10G` §12 rule 6 (amended 2026-12-08: the same item type), `06` §Page view; read with `08B` "Run again" and its prerequisites, A19, `08C` (writer requests), `07A` MC-10 `frozen_main` and changelog 44 (1) (unreviewed photos published after the Main photos), `10D` ("every shortcut has a control"); §5 BA, PV, CP v15, BP v15 and the v15 notes of this file. E13 (2)–(4): `master_plan_illustrator.md` (IC4) |
| What D33 decides (CR25) | changelog D33; book `10G` §16 (decisions 1–2; read with §11 rule 6, the editor's unit, and §15's last paragraph, a framing fitted, never refused), `10D` MC-27 (geometry and the 1 px rule, unchanged), `08B` MC-A1 (the unit factors, unchanged); §5 FM, CU and the v14 notes of this file (QF4, QF8, IA12, FR1, FR3, PH4b, RE1, RE3, PR6, NC3, NC7) |
| What D32 decides (CR23, CR24) | changelog D32; book `10J` LV-D26 (1)–(8) (amends LV-D18's phone screens; append-only wire), `11` "Instant actions, one standard" (the phone's one lane), `04` S-B / S-E (where captures go with no session), `10H` §6 (a remote item is never the capture folder), `09` amendment (the shop's values at pick); §5 SX, MF, PS and the v13 notes of this file (IA1, IA9, PH4, SY, SH1, LV-D18) |
| What D31 decides (CR20, CR21, CR22) | changelog D31; book `11_architecture_and_packaging.md` "Instant actions, one standard" (decisions 1–6), `06_photo_review_and_ordering.md` Classification amendment 2026-12-06, `10G` §15 (amends §11 rule 2, §12 rules 2–3); `10D` MC-27 (geometry, unchanged); §5 FR, OP, IA and the v12 amendments of this file (PL, RQ, SY1, IR, QF4 (d), QF5, ET1, ET2, RE1, RE4, SH1) |
| What D30 decides (CR19) | changelog D30; book `10J` LV-D25 (amends LV-D24 (2)), `10G` §14 (§11 rules unchanged); `master_plan_live.md` §5 CS2–CS5 (unchanged: the Mac binds at the exposure; a second photo of one binding goes to Condition), PH5; §5 FH, NR, AX, NC and the v11 amendments of this file |
| What D29 decides (CR18) | changelog D29; book `11_architecture_and_packaging.md` "Updating to a new version" (decisions 1–4) and "Not in the MVP"; `14_measurement_ledger.md` M39; `10E` MC-31; `01` H4; §5 QT, HE, LO, IN, RS, SG of this file |
| What D28 decides (CR15, CR16, CR17) | changelog D28; book `10J` LV-D24, `10G` §13, `08A` §7 amendment, `08C` §6 and §7 amendments, `09_integrations.md` Shopify adapter amendment; §5 SF, SA, QF, SH, IR, WR, TK and the v9 amendments of this file; `master_plan_writer.md` §5 WC5.7, WC6; `master_plan_research.md` MC-A1's write table |
| What D27 decides (CR12, CR13, CR14) | changelog D27; book `10J` LV-D23 (it touches LV-D21 (1), D23 (2)'s sweep and PH9.5a), MC-LV1–LV3, `10G` §12 rule 6 (amended); `master_plan_live.md` §5 CS1, CS4, CS4a, CS5, CS7, PH4–PH7, PH9, PH12, HB; `master_plan_corrections.md` §5 SW, PB, LM, LR; §5 SY, RQ, PL, QP, DF, CP5a of this file |
| What D26 decides (CR10, CR11) | changelog D26; book `10G` §12 (rules 1–6, non-goals, A17–A22; it amends §11 rules 1, 2, 6, and leaves rules 3, 4, 5, 7 unchanged); §5 PR (v7), ET4, ET6, RU5, RU7, RE1, RE3–RE6, ZD, CP of this file |
| What D25's property rules decide (CR8, CR9) | changelog D25; book `10G` §11 (rules 1–7, non-goals, A11–A16), §3 amendment note, §4 as amended by `10J` MC-LV3, §5–§7; `master_plan_live.md` §5 CS1–CS8, PH6 (the current shot and the phone view now read the effective template); `master_plan_templates.md` §5 P1–P10 (placement unchanged, on the effective template); §5 PR, ET, RU, RE, NS of this file |
| What D24 and D25 decide (CR7) | changelog D24, D25; book `10J` LV-D22 (amends LV-D15's double-tap), `10G` §3 "Frame position" and acceptance A10; `master_plan_live.md` §5 PH6 (+ `frame_position`), HB6 (tap about the crop's origin); `master_plan_templates.md` §5 P8 (`zoomed` with the position, the pending position); §5 SV, DT, FP of this file |
| What D22 decides (CR5) | changelog D22; the live picture itself: book `10J`, `master_plan_live.md` §5 FC, HB, PH (unchanged by CR5) |
| What D23 decides (CR6) | changelog D23; book `10J` MC-LV3 / M-LV4, `10E` R-I25/R-I26; `master_plan_live.md` §5 CS5 (narrowed by LR), PH5 (+ `clock`, CK), PH6a (placeholder until `load`, SW), PH7 (+ playout PB, probe RV); §5 LR, SW, PB, CK, RV, HC, LM1a, LM6a of this file |
| Names (commands, DTOs, settings keys, tables, files, test stems) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/CR1_quick_fixes.md`, `plans/CR2_search_window.md`, `plans/CR3_photos_while_checking.md`, `plans/CR4_photo_numbers_and_paid_cost.md`, `plans/CR5_live_measurements.md`, `plans/CR6_right_shot_and_smooth_live.md`, `plans/CR7_simple_view_and_frame_position.md`, `plans/CR8_property_rules.md`, `plans/CR9_rule_editor_and_session_fields.md`, `plans/CR10_rule_sets_and_order_per_set.md`, `plans/CR11_all_fields_and_comparison.md`, `plans/CR12_fewer_trips_and_fixes.md`, `plans/CR13_instant_actions.md`, `plans/CR14_quick_picture.md`, `plans/CR15_shutter_first.md`, `plans/CR16_framing_on_the_quick_picture.md`, `plans/CR17_shop_values_review_and_writer.md`, `plans/CR18_smooth_updates.md`, `plans/CR19_shutter_always_fires_and_number_conditions.md`, `plans/CR20_split_reframe_and_set_photos.md`, `plans/CR21_instant_standard.md`, `plans/CR22_instant_everywhere.md`, `plans/CR23_phone_sessions.md`, `plans/CR24_phone_start_session.md`, `plans/CR25_split_frame_and_rule_units.md`, `plans/CR26_batch_and_compare.md`, `plans/CR27_page_view.md`, `plans/CR28_screens_open_at_once.md`, `plans/CR29_screens_kept_in_the_window.md`, `plans/CR30_window_reads_one_client.md`, `plans/CR31_phone_reads_one_client.md`, `plans/CR32_database_stays_fast.md`, `plans/CR33_published_not_drawn.md`, `plans/CR34_lengths_in_cm.md`, `plans/CR35_export_shape.md`, `plans/CR36_lines_across_and_sums.md`, `plans/CR37_nothing_to_draw.md`, `plans/CR38_set_view_examples.md`, `plans/CR39_beside_the_part.md`, `plans/CR40_cut_at_crossings.md`, `plans/CR41_lines_reach_drawings.md`, `plans/CR42_publish_approves_drawings.md`, `plans/CR43_place_points_parts.md` |
| Run order | `docs/implementation/phases_corrections.txt` |
Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or contract change amends
this file; a phase plan is never patched into divergence. Two book rows this track makes stale are listed in §8 (the
orchestrator folds them).

## 3. Process deltas (flow §10 applies; these add to it)
- **Perimeter rule (orchestrator 2026-11-28, after CR1 implement r1 BLOCKED on file lists; applies to CR1–CR3).** A unit's
  **Files** list is the expected perimeter, not a fence. An implementer may also edit (a) a constructor, `impl`, `mod`
  line, registration or re-export elsewhere that the compiler requires because of a declared change (e.g. a new struct
  field's other initialisers), and (b) an existing test or mock outside the list that fails **only** because of a
  declared addition (a new table in an exact table list, a new export missing from a module mock, a new DTO field in a
  fixture), without changing what it asserts about behaviour. Each such file is listed under **Deviations** with one
  line why. BLOCKED stays for a contradiction with A35/the book/§5, or a change of behaviour outside the milestone.
- **No mechanism-inventory session** (owner, planning prompt). §5 stands in for it, as `master_plan_live.md` §5 did: one
  contract per silent-failure mechanism, each with its invariant. Trace cells cite A35 (n), the contracts of §5, the
  book's contracts (`MC-A4`, `MC-A8`, `MC-A9`, `MC-A10`, `MC-A11`, `MC-10`, `MC-13`, `MC-30`, `MC-5`, `MC-4`), and
  `[rule]` only for rendering rows (design handoff).
- **Three milestones of units** (owner): `CR1_quick_fixes`, `CR2_search_window`, `CR3_photos_while_checking`. One
  implementer session works the units in order with a `CHECKPOINT (not approved):` commit after each, then **one**
  review, one fix budget, one narrative per milestone. Recorded reason for more than 8 criteria per milestone (charter):
  the owner asked for three build milestones; every unit stays ≤ 8 criteria.
- **Implementer: Codex, the runner default, for all three.** No plan carries `implementer: fable` (owner: "we use codex
  for implementing"). CR3 is `difficulty: high` (the runner gives Codex effort `high`).
- **CR4 (v2, 2026-11-29).** A fourth milestone of two units (A35 follow-up (10), (11); the owner: "after those two we
  will be ready"), `depends_on: [CR3_photos_while_checking]`, `difficulty: medium`, projection off (every fixture is
  our own shape: our requests, our output schema answered by the fake model, our ledger; the one external fact, OpenAI
  strict schemas accepting `description`, has no row and is stated in the plan's Notes). **Implementer: Claude**: the
  orchestrator launches with `PSM_IMPLEMENTER=claude` (owner 2026-11-28 "you can continue using claude"); the plan sets
  no `implementer:` key. CR4 needs no other backlog item.
- **CR5 (v3, 2026-11-29).** A fifth milestone of two units (D22 (1), (2)), `depends_on: [CR4_photo_numbers_and_paid_cost]`
  (same worktree and guide files; no code overlap), `difficulty: medium`, **implementer Claude** (`PSM_IMPLEMENTER=claude`,
  no `implementer:` key). **Projection off.** Reason: every fixture is this repo's own shape (our sidecar's events, our
  log lines, our `client_stats` message, the fake `LinkProbe`); the externally owned shapes at a test boundary are
  grounded, not invented: a WebSocket peer answers a ping with its payload (installed `tungstenite-0.29.0`
  `src/protocol/mod.rs:668–674`; RFC 6455 §5.5.2–5.5.3 for browsers) and axum 0.8.9 hands the pong to our reader
  (`src/extract/ws.rs:829–834`); a browser `CloseEvent` has `code` and `reason`; `navigator.connection` has `type` (the
  Network Information API's `ConnectionType`) and `downlink` (Mbps) where offered (Chrome on Android), nothing on Safari.
  The one native API (CoreWLAN) has **no criterion row** (the fake probe stands in): CR5·U1 task 0 checks it on this Mac
  and its absence only turns values into `-`. **Log rows** read lines written on the phone server's own thread, so their
  test bodies run in `psm_testkit::isolation::in_own_process` with a process-wide subscriber (p53 precedent). The
  sidecar part builds and tests in stub mode (`tools/sidecar/build.sh --stub --test`); **the work-Mac app must be built
  with `--sdk`** (the stub helper has no live view).
- **CR6 (v4, 2026-11-29).** A sixth milestone of three units in the order U1 → U2 → U3: the right shot first,
  because it is correctness (D23 (1), (2), (3)).
  - **Gate and settings.** `depends_on: [CR5_live_measurements]` (U3 extends CR5's `client_stats` and the helper's
    stats line). `difficulty: high` (the ledger's association runs in one transaction; the phone's playout runs on
    timing). **Implementer: Claude** (`PSM_IMPLEMENTER=claude`, no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every fixture is this repo's own shape: our ledger rows and fake clock, our helper's
    `capture.exposed` with its `ms_since_capture_request` (`native/camera-sidecar/src/camera_connection.cpp:150–153`),
    our phone messages and `FakeSocket`, our CSS. The externally owned shapes a row depends on are public contracts:
    - React's `onLoad` on `<img>`, driven in jsdom by `fireEvent.load`.
    - The WebSocket close codes a page may send (3000–4999). The phone records its own stale close, so no row
      depends on a browser's close event.
    - The HTML rule that an `<img>` whose `src` changes keeps showing the old picture until the new one is available
      ("pending request"). This is only in a note: no row asserts it.
  - **Log rows.** The one log row is written on the test's own thread (thread-scoped capture, `lv2_current_shot.rs`
    `logged`).
  - **Build.** The sidecar part builds and tests in stub mode. The work-Mac app is built with `--sdk` (the
    orchestrator), and `tools/sidecar/build.sh` now passes the helper's build id.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: every `ExposureObserved` literal
    gains `requested_at: None`, in 11 test files counted with `grep -c "ExposureObserved {"`.
- **CR7 (v5, 2026-11-29).** A seventh milestone of three units in the order U1 (simplified view) → U2 (basic
  double-tap) → U3 (frame position). The two phone units come first because they touch only the phone's TypeScript.
  - **Gate and settings.** `depends_on: [CR6_right_shot_and_smooth_live]`: the same worktree and guide files, and U1/U2
    edit `Stage.tsx`, which CR6 touched. `difficulty: medium`. **Implementer: Claude** (`PSM_IMPLEMENTER=claude`, no
    `implementer:` key). **Projection off.**
  - **Why projection is off.** Every fixture is this repo's own shape: the phone's `FakeSocket`, the fake Mac and
    `localStorage` (helpers), our store and services, our commands, the template editor's service mock. The externally
    owned facts a row depends on are public and already used in this suite:
    - SQLite's `ALTER TABLE … DROP COLUMN` (bundled with `rusqlite 0.40`), used only to build the older database.
      Precedent: `p27_retire_shape_on_arrival.rs` `c4a`.
    - jsdom keeps the inline style strings React sets (`transform`, `transformOrigin`). The rows assert those strings,
      never rendering.
    - jsdom's `getBoundingClientRect` returns zeros unless a test stubs it. C11 stubs it.
    - React pointer events driven by `fireEvent`, as every phone test and `t1_templates_editor.test.tsx` already
      drive them.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected:
    - `Presets { … }` literals gain `frame_position: FramePosition::CENTRE`. That is 15 lines matching `Presets {` in 7
      suite files, counted with `grep -c`, plus the production literals named in the plan.
    - The TS template and phone fixtures gain `frame_position`.
    - `p01_storage_identity.rs`'s column lists gain the four `ensure_template_columns` columns.
- **CR8, CR9 (v6, 2026-11-30).** Two milestones of three units each, in the order CR8 (U1 mechanism → U2 storage,
  effective template, rules service → U3 applying it) → CR9 (U1 commands, Rules list, conditions → U2 the rule's shots
  on the cards → U3 the New session properties step). Split where the contract is stable: CR8 closes green with the
  rules usable through its service and every session reading the effective template; CR9 adds only callers (commands,
  UI). Recorded reason for more than 8 criteria per milestone (charter): the owner asked for one or two milestones;
  every unit stays ≤ 8 criteria (CR8 7/8/8, CR9 7/4/2).
  - **Gate and settings.** CR8 `depends_on: [CR7_simple_view_and_frame_position]` (FP is a `Presets` field a rule
    overrides; same worktree and guide files), `difficulty: high` (a change of rule remaps placed photos inside the
    reading transaction; silent misplacement is the failure mode). CR9 `depends_on: [CR8_property_rules]`, `difficulty:
    medium`. **Implementer: Claude** for both (`PSM_IMPLEMENTER=claude`, no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every fixture is this repo's own shape: our definitions and canonical values (`values.rs`),
    our store, services and commands, the editor's and the dialog's service mocks. The externally owned facts a row
    depends on are public contracts already used here: SQLite `AUTOINCREMENT` and its writable `sqlite_sequence` (the
    added-shot id seed, ET3; documented SQLite behaviour; the rows assert our ids, never SQLite); `DROP TABLE` to build the
    older database (CR7 precedent `c8a`); dnd-kit's `onDragEnd {active, over}` played as `t1_templates_editor.test.tsx`
    plays it; `ChoiceSelect` driven by `@/test/select`.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: `p01_storage_identity.rs`'s exact
    table list gains the five ET1 tables; the two production `Template { … }` literals gain `rule: None`; the TS
    template-view and phone fixtures gain `rule_name`/`item_type` and `rule`/`item.item_type` (counted in the CR8 plan);
    a `vi.mock` of the new `services/templateRules.ts` in an existing settings test only when needed (CR9 plan).
- **CR10, CR11 (v7, 2026-11-30).** Two milestones, CR10 of three units (U1 order per set and the service side → U2 the set
  bar → U3 order in a set, the word "set", the zoom fix), CR11 of four (U1 all fields in the mechanism and service → U2
  the picker → U3 comparison storage and service → U4 Compare on the card). Split where the contract is stable: CR10
  closes green with sets usable and their orders in every session reader; CR11 widens the conditions and adds the
  comparison, a separate table and a view only. Recorded reason for more than 8 criteria per milestone (charter): the
  owner asked for one or two milestones; every unit stays ≤ 8 criteria (CR10 7/6/3, CR11 8/5/4/2).
  - **Gate and settings.** CR10 `depends_on: [CR9_rule_editor_and_session_fields]` (it replaces CR9's Rules list and
    extends CR8's `sequences`), `difficulty: high` (a set's own order changes every reader's numbering; silent
    misplacement is the failure mode). CR11 `depends_on: [CR10_rule_sets_and_order_per_set]` (its picker lives in CR10's
    set bar; a comparison is per set), `difficulty: medium`. **Implementer: Claude** for both (`PSM_IMPLEMENTER=claude`,
    no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every fixture is this repo's own shape: our definitions and canonical values
    (`values.rs`), our store, services and commands, the editor's service mocks. The externally owned facts a row depends
    on are public contracts already used here: SQLite `ALTER TABLE … DROP COLUMN` and `DROP TABLE` to build the older
    database (CR7 precedent `c8a`, CR8 `c14a`); SQLite's rowid choice for an `INTEGER PRIMARY KEY` without `AUTOINCREMENT`
    (the largest rowid + 1, documented SQLite behaviour; the rows that rely on it assert the reuse as a precondition before
    asserting our outcome); dnd-kit's `onDragEnd {active, over}` played as CR9 plays it; `ChoiceSelect` driven by
    `@/test/select`; jsdom's `getBoundingClientRect` stubbed as `cr7_frame_position.test.tsx` does.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: the 2 Rust `Rule {` literals gain
    `final_order`/`shoot_order` (CR10); `p01_storage_identity.rs` gains the two `template_rules` columns (CR10) and the
    `template_comparisons` table (CR11); the 2 TS `@/services/templateRules` mocks gain `templateRuleOrderReset` and the 6
    TS `Rule` fixtures gain `own_final`/`own_shooting` (CR10). The earlier tests whose behaviour §12 changes are listed per
    unit in the plans (CR8/CR9 rows on the Rules list, the type-shot order refusal, boolean and number pickers, stale
    options, the wording rows).
- **CR12, CR13, CR14 (v8, 2026-11-30).** Three milestones ordered by risk, each closing green on its own:
  - `CR12_fewer_trips_and_fixes`, five units: U1 sync on the Mac (SY1, SY2, SY4–SY6) → U2 sync on the phone (SY3, SY4's
    example version) → U3 the day's fixes (DF1, DF2, DF3, DF5) → U4 the freeze measurement (DF4) → U5 the crop previews
    together (CP5a). It changes no rule the phone shows; it removes trips and waits.
  - `CR13_instant_actions`, three units: U1 request ids on the Mac (RQ1–RQ5, SY2's `capture` `rev`) → U2 the prediction
    rules and their parity file (PL2, PL3) → U3 the pending layer and every action on it (PL1, PL4–PL6). The seam: CR12
    already answers with the session and its revision, so the layer only adds prediction on top.
  - `CR14_quick_picture`, three units: U1 kept, stored, passed on and served (QP1–QP4, QP6) → U2 the Mac shows it (QP3,
    QP4, QP5, QP8) → U3 the phone shows it, frames on it, and the shutter's own frame and advance (QP3–QP5, QP7, QP8; on
    CR13's layer).
  - Recorded reason for more than 8 criteria per milestone (charter): the owner's planning prompt asks for two or three
    milestones; every unit stays ≤ 8 criteria (counts in §10).
  - **Gates and settings.** CR12 `depends_on: [CR11_all_fields_and_comparison]` (U5 edits CR11's comparison; same worktree
    and guide files), `difficulty: high` (a revision rule that drops the wrong view, or an answer read before its change,
    shows stale state silently). CR13 `depends_on: [CR12_fewer_trips_and_fixes]` (the layer stands on SY's revision and
    answers), `difficulty: high` (prediction must equal the Mac's rules; a repeat must not act twice). CR14 `depends_on:
    [CR13_instant_actions]` (QP7's advance is a pending action), `difficulty: high` (geometry carried from the quick frame to
    the real photo; files kept and removed by rule). **Implementer: Claude** for all three (`PSM_IMPLEMENTER=claude`, no
    `implementer:` key). **Projection off.**
  - **Why projection is off.** Every row's fixture is this repo's own shape: our phone wire, `TestPhone`, `FakeMac`,
    `FakeSocket`, our store, ledger, hub (`source_started` / `publish` are public and already driven by
    `lv5_phone_socket.rs`), our fake Capture One (`call_delay_ms`) and fake commerce (`media_readback` of an unknown product
    errs as the real adapter's null product, `shopify/adapter.rs:1784–1787`). The externally owned facts are public
    contracts, and no row asserts them: HTTP caching (RFC 9111, 8246, 9110: the rows assert our headers only); POSIX
    non-blocking `connect`/`poll` with `ECONNREFUSED` on a closed local port (used on loopback only; the timeout branch is
    proven through the injected probe and `reach_outcome`); the Fetch standard's rejected promise on a network error
    (`FakeMac` rejects); `URL.createObjectURL` (jsdom: stubbed in the CR14 phone tests as `helpers.ts` stubs
    `createImageBitmap`). The 75 s of DF1 is macOS's unanswered-connect time and is in no row (the probe bounds it
    whatever it is).
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: the phone `FakeMac` (helpers) gains the
    `boot` in `hello` (CR13) and keeps answering without `rev`/`session` unless a test sets them (SY3 (1), (4)); the two
    `LedgerService` literals in `camera/runtime.rs` gain the hub and folder (CR14); `p01_storage_identity.rs` gains the
    `item_retention` columns (CR12) and the `quick_pictures` table (CR14). The earlier tests whose asserted answer gains
    fields are listed per unit (CR12·U1).
- **CR15, CR16, CR17 (v9, 2026-12-01).** Three milestones in the owner's order of priority ("it is priority": the shutter),
  each closing green on its own:
  - `CR15_shutter_first`, four units: U1 the Mac shows the quick picture (the asset scope; QP4 v9's two other readers) →
    U2 the shutter lane on the Mac (SF1–SF5) → U3 faster answers (SA1–SA4) → U4 the shutter lane on the phone (SF6).
  - `CR16_framing_on_the_quick_picture`, three units: U1 held on the exposure (QF1–QF6) → U2 the phone frames on it (QF7)
    → U3 the Mac frames on it (QF8). Split from CR15 where the contract is stable: CR15 changes no framing; QF stands on
    CR15's answers and its named shot only through PL.
  - `CR17_shop_values_review_and_writer`, five units: U1 the shop's values at pick, their precedence, research's re-read
    (SH1–SH4, PR2 v9) → U2 barcode (SH5) → U3 the instant review page (IR) → U4 the publisher's rules (WR; crate
    `psm-research` only) → U5 arrow keys on a template card (TK).
  - Recorded reason for more than 8 criteria per milestone (charter): the owner's planning prompt asks for two or three
    milestones; every unit stays ≤ 8 criteria (counts in §10).
  - **Gates and settings.** CR15 `depends_on: [CR14_quick_picture]` (it reworks CR14's capture path and the Mac's quick
    readers), CR16 `depends_on: [CR15_shutter_first]` (QF7's pending action stands on SF6's lane and SA1's turn), CR17
    `depends_on: [CR16_framing_on_the_quick_picture]` (same worktree and guide files; no code overlap). All three
    `difficulty: high` (CR15: a shutter that overtakes a shot choice must still land in the right shot; CR16: geometry
    carried across the arrival and a save racing it; CR17: a value precedence that must never overwrite a person's
    decision). **Implementer: Claude** for all three (`PSM_IMPLEMENTER=claude`, no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every row's fixture is this repo's own shape: our phone wire, `TestPhone`, `FakeMac`,
    `FakeSocket` with `clock` replies, our store, ledger, hub, the fake helper's recorded stdin (`capture id=<id> af=<0|1>`,
    our own serialization, `camera/sidecar/protocol.rs:625–627`) and its injected `focus.result` (our protocol), our fake
    commerce, our research harness and fake model. Externally owned facts and how each is held:
    - the camera honouring `af=0` (the helper's `capture(…, af=false, …)` skips the half-press,
      `native/camera-sidecar/src/camera_capture.cpp:114–161`): our helper's code, unchanged; no row asserts the camera;
    - Shopify's `productVariants(query: "barcode:…")` filter: **not in the pinned evidence** (SV-6 captured `sku:` only;
      no network in planning). CR17·C6 replays a synthetic reply in SV-6's **captured** shape (`barcodes.nodes[].value`,
      evidence `shopify_admin.md:9–12`) and asserts only our filtering and merging; the request's text is ours and no
      row asserts it; the request is best effort (an error loses only barcode hits); the try-out confirms the filter;
    - jsdom: `getBoundingClientRect` stubbed (CR7 precedent), fake timers (CR10 ZD precedent).
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: `p01_storage_identity.rs` gains the
    `held_framings` table (CR16); `TemplateView`/`IncomingShot` and `PhotoResponse` TS fixtures gain `framing: null` and
    `exposure_id: null` where the generated types require them (CR16); `prediction_cases.json` is rewritten by the suite
    in each milestone that adds cases (CR15 case 28, CR16 cases 29–30). The earlier tests whose behaviour changes are listed
    per unit (`cr12_c3c`, `lv3_c14a` in CR15; the writer default and instruction tests in CR17).
- **CR18 (v10, 2026-12-01).** One milestone, `CR18_smooth_updates`, three units: U1 quitting always finishes (QT1–QT5) →
  U2 the helper's end and leftovers at start (HE1–HE2, LO1–LO3) → U3 the installer, the release command, the local
  signature (IN, RS, SG; scripts only). 8 criteria, 21 rows; every unit ≤ 8 criteria (4/2/2).
  - **Gate and settings.** `depends_on: [CR17_shop_values_review_and_writer]` (same worktree and guide files; no code
    overlap), `difficulty: high` (code that ends processes: a wrong match ends someone else's program; a quit that must
    end whatever runs). **Implementer: Claude** (`PSM_IMPLEMENTER=claude`, no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every row's observable is our own: our quit report and log line, a child process's exit
    status, our fake helper and its recording, our scripts' output and the files they move. The shapes owned outside our
    code, and how each is held:
    - `ps -axww -o pid=,ppid=,args=` (macOS) and a process's first argument = the path it was started by: the suite
      starts its fakes by that path (`CommandExt::arg0`, or the per-test link for the fake helper), so the row's fixture
      is produced by the same OS call production meets; `processes.rs`'s `a20` fixture shows full paths in `ps` output;
    - `lsappinfo info -only pid -app <id>`: run on this Mac (`"pid"=690` for Finder; empty for an unknown id); the suite
      only uses an unknown id, so no row asserts it;
    - `xattr` (quarantine), `ditto`, `zipinfo`, `codesign --verify`/`-dv`, `security find-identity`: standard macOS tools;
      rows assert our scripts' results (an attribute absent, a zip's listing), never the tools; no row runs `codesign`
      with an identity or touches a keychain item;
    - Tauri 2.12.4's `--config` merge and hardened-runtime default: the installed CLI's `--help` and `config.schema.json`;
      no row asserts them (the try-out's "signed by …" line and RS3's `codesign -dv` check do);
    - the keychain's access list and the designated requirement (SG): Apple's code-signing model; manual try-out steps
      5–6 only.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: callers of `open_logged` (if its
    return changes), `testkit/src/bin/fake_sidecar.rs` (`ignore_term`), the helper's CMake lists.
- **CR19 (v11, 2026-12-01).** One milestone, `CR19_shutter_always_fires_and_number_conditions`, four units: U1 the
  helper holds the focus and never loses a press (FH1–FH3, NR1–NR4; C++, stub ctest) → U2 the app follows the hold and
  says when no photo came (FH4, NR5–NR6, AX1) → U3 the phone moves on at the exposure (AX2–AX4) → U4 number conditions
  (NC1–NC8). 12 criteria, 49 rows; every unit ≤ 8 criteria (3/4/1/4).
  - **Gate and settings.** `depends_on: [CR18_smooth_updates]` (CR18 changed the helper's `main.cpp` and CMake lists U1
    edits; the same guide files), `difficulty: high` (camera timing that cannot run in the suite; a binding rule).
    **Implementer: Claude** (`PSM_IMPLEMENTER=claude`, no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every row's observable is our own: `ShutterControl`'s calls on a fake `ShutterOps` and its
    events; our helper's event lines injected into our runtime; our phone and Mac components; our mechanism and store.
    The shapes owned outside our code, and how each is held:
    - the Sony SDK's S1 (`CrDeviceProperty_S1`, Locked/Unlocked), the Release command, `CrNotify_Captured_Event` and
      `CrWarningExt_AFStatus` (1 unlocked, 2 focused, 3 not focused): used exactly as the existing code uses them
      (`camera_capture.cpp`, `live_view.cpp`, `camera_connection.cpp`); no row asserts the SDK, and the ctest drives the
      decisions through an interface the SDK build implements. Whether the a7R V keeps a remote S1 lock for 10 s, and
      whether it drops it when the connection ends, is the try-out's (FH2's last line);
    - SQLite `ALTER TABLE … ADD COLUMN` (NC8): the existing `has_column` + `ALTER` pattern of `ensure.rs`;
    - sonner's toast in jsdom: as `ArrivalToasts` and the existing toast tests use it.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: `p45_sidecar_and_protocol.rs:202`
    (`out of 4` → `out of 5`); `cr15_shutter_first.rs`'s `F::focus("focused")` also injects `focus.hold started`;
    exhaustive `match`es on `AppEvent`; `RuleFieldDto` fixtures (`FIELDS`) of `cr9_rules_editor`, `cr10_set_bar`,
    `cr11_picker` gain `numeric`; the `TestKind::ALL` walk; generated `bindings.ts`. Earlier tests whose behaviour changes
    are listed per unit (`cr14_c11a`, `cr14_c11b`, `cr14_c11c`, `lv3_c14e`, `cr15_c11b` in U3).
- **CR20, CR21, CR22 (v12, 2026-12-06).** Three milestones in the order the owner's prompt gives, each closing green on its
  own:
  - `CR20_split_reframe_and_set_photos`, two units: U1 framings fit the photo's frame (FR1–FR4) → U2 a set's own photo,
    name and description for a type shot (OP1–OP5). 10 criteria, 28 rows (5/5).
  - `CR21_instant_standard`, three units: U1 the Mac's commands on the standard (IA3, IA4, IA7, IA9; the Mac's parity
    file) → U2 the shared rules and the Mac's session lane (IA1, IA2, IA5, IA6, IA11) → U3 told once, read once and
    Arranged — next (IA8). 16 criteria, 41 rows (7/6/3).
  - `CR22_instant_everywhere`, six units: U1 ids, revisions and the log for the remaining commands → U2 the open session's
    other actions → U3 opening, switching and starting sessions → U4 the template editor → U5 the AI review page → U6 the
    phone on the shared lane and the guide's recipe. 16 criteria, 39 rows (3/6/2/2/2/1).
  - Split where the contract is stable: CR20 touches no instant code; CR21 closes green with the mechanism, its Rust
    seam and its first Mac users while the phone only imports the moved rules; CR22 adds callers and moves the phone's
    own send loop last. Recorded reason for more than 8 criteria per milestone (charter): the owner's prompt asks for these
    three milestones; every unit stays ≤ 8 criteria.
  - **Gates and settings.** CR20 `depends_on: [CR19_shutter_always_fires_and_number_conditions]` (same worktree and guide
    files; U1 edits QF's carry from CR16), CR21 `depends_on: [CR20_split_reframe_and_set_photos]` (U1 edits the phone
    server CR20's rows drive; same guide files), CR22 `depends_on: [CR21_instant_standard]` (it builds on CR21's seam,
    lanes and signal). All three `difficulty: high` (CR20: geometry carried across frames and file cleanup; CR21: a
    prediction that must equal the Mac's stored result and an id that must act once; CR22: the phone's lane replaced under
    an unchanged wire). **Implementer: Claude** for all three (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
    **Projection off.**
  - **Why projection is off.** Every row's observable is this repo's own shape: our compositions, frames and
    `refit_rect`; our store, ensure steps and template files; our phone wire (`TestPhone`, `FakeMac`), our seam
    functions, our Tauri command answers mocked in vitest, our log lines. The externally owned facts a row depends on are
    public contracts already used here and no row asserts them: SQLite `ALTER TABLE … ADD COLUMN` / `DROP COLUMN` (the
    `ensure.rs` pattern, CR7 `c8a` precedent); Tauri's `listen`/`invoke` mocked as the existing vitest suites mock them;
    a never-resolving `Promise` in jsdom; dnd-kit's `onDragEnd` as CR10 plays it. The frame sizes of the U1 rows
    (1024×683, 1616×1080, 2560×1707, 9504×6336) are inputs we choose; no row asserts what a camera or Capture One
    produces.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: `ShotChange { … }` literals gain three
    fields (CR20; counted by the implementer with `grep -c "ShotChange {"`); `p01_storage_identity.rs`'s column list of
    `template_rule_changes` gains three columns (CR20); TS `RuleShot` fixtures gain `own_*` (CR20); command call sites and
    mocks gain `request_id` / `rev` where the generated types require them (CR21, CR22); tests that fired
    `session_changed` to make a view re-read fire `session_rev` (CR21·U3); `mac_prediction_cases.json` is written by the
    suite in CR21 (12 cases) and rewritten in CR22 (18). **No file under `apps/desktop/src/phone/__tests__/` changes in
    either milestone**, and `prediction_cases.json` stays as it is. The earlier tests whose behaviour changes are listed per
    unit.
- **CR23, CR24 (v13, 2026-12-06).** Two milestones, in the order the owner's prompt gives, each closing green on its own:
  - `CR23_phone_sessions`, four units: U1 the shared session actions and the phone's session routes (SX1–SX7) → U2 the Mac
    follows (MF1–MF4) → U3 the phone's Sessions screen and ‹ SKU (PS1–PS6) → U4 Done and the Menu (PS7–PS8). 16
    criteria, 51 rows (7/2/5/2).
  - `CR24_phone_start_session`, two units: U1 starting on the shared actions, the Mac's item commands moved (SX8–SX10) →
    U2 starting on the phone, the set-fields step, New item, the scan (PS9–PS11). 11 criteria, 27 rows (7/4).
  - Split where the contract is stable: CR23 is useful alone (move between existing sessions from the phone, finish
    with Done) and leaves the Mac's item search and New session commands as they are; CR24 adds starting, which needs
    the shop's read (SH1), the item commands and the decoder. Recorded reason for more than 8 criteria per milestone
    (charter): the owner's prompt asks for these two milestones; every unit stays ≤ 8 criteria.
  - **Gates and settings.** CR23 `depends_on: [CR22_instant_everywhere]` (it puts the phone's session actions on the lane
    CR22·U6 moved to `lib/instant/`, and calls `instant`'s seam and memory); CR24 `depends_on: [CR23_phone_sessions]`
    (it extends `session_actions`, the routes and the Sessions screen CR23 makes). Both `difficulty: high` (a switch that
    must happen once while two windows ask for it; a phone that shows the target before the Mac answers). **Implementer:
    Claude** for both (`PSM_IMPLEMENTER=claude`, no `implementer:` key). **Projection off.**
  - **Why projection is off.** Every row's observable is this repo's own shape: our phone wire (`TestPhone`, `FakeMac`),
    our `session_actions` and `AppEvent`, the `FakeCommerce` shop, our Tauri events mocked in vitest as the App tests
    mock them, our log lines, and a fake `loadDecoder` module. The one externally owned API, `zxing-wasm` 3.1.8's
    `prepareZXingModule` / `readBarcodes`, is grounded in its installed type declarations (read 2026-12-06, CR24 "What
    planning found") and **no row asserts it**: the decoder never runs in the suite, and the build check (CR24·U2 task 5)
    is recorded in the handoff, not a row.
  - **Schema.** **None needed.** `SessionListRecord.barcode` is read from the existing `items.barcode` column through the
    existing join (no column, table or `ensure` step).
  - **Wire.** Additive only (LV-D18): new routes (§4.22), `FEATURES` gains `"sessions"` (CR23) and `"start_session"`
    (CR24) at its end, existing routes and messages unchanged. A new phone page on an older Mac sees neither feature and
    behaves as today (PS1); an older phone page on a newer Mac never calls the new routes.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: `lv2_phone_http.rs:260` (the features
    list, in each milestone); the one `SessionListRecord { … }` construction (`infra/sqlite/store.rs:2679`) and any test
    literal of it (counted with `grep -rn "SessionListRecord {"`); the Tauri bridge's exhaustive `match` on `AppEvent`
    (`src-tauri/src/lib.rs`, one arm); `@/services/events` mocks are **not** edited (MF1's promise-with-catch
    subscription, the `CaptureToasts.tsx` precedent). **No file under `apps/desktop/src/phone/__tests__/` changes except
    the new CR23 / CR24 files**; no file under `apps/desktop/src/features/sessions/` changes in CR24; `prediction_cases.json`
    and `mac_prediction_cases.json` stay as they are.
- **CR25 (v14, 2026-12-06).** One milestone, as the owner's prompt asks:
  - `CR25_split_frame_and_rule_units`, three units: U1 the core fits a framing made on another frame, the refusal line,
    the master sites announce (FM1–FM5) → U2 the Mac's editor follows the frame and every Mac and phone save carries
    `made_on` (FM6–FM7) → U3 units in set conditions (CU1–CU5). 13 criteria, 35 rows (5/3/5). U2 needs U1's command
    argument; U3 is independent of both and comes last so the framing fix lands first. Recorded reason for more than 8
    criteria per milestone (charter): the owner's prompt asks for one milestone; every unit stays ≤ 8 criteria.
  - **Gates and settings.** `depends_on: [CR24_phone_start_session]` (the same worktree and guide files; C12 drives
    CR24's `session_actions::start` and `fields`). `difficulty: high` (a framing carried across frames on two apps; a
    conversion that must keep a condition's meaning). **Implementer: Claude** (`PSM_IMPLEMENTER=claude`, no
    `implementer:` key). **Projection off.**
  - **Why projection is off.** Every row's observable is this repo's own shape: our compositions, frames, `refit_rect`
    and log lines; our phone wire (`TestPhone`, `FakeMac`); our Tauri commands mocked at `@/services/*` as the existing
    suites mock them; our rule service and `session_actions`. The two externally owned shapes the rows use are grounded
    in this repo, not invented: the Shopify adapter's dimension definition (`validations.units` =
    `type_map::DIMENSION_UNITS` with `unit_names`, `adapter.rs` :641–646) and its dimension value
    (`type_map::from_platform_string`, `type_map.rs` :195–203, the string form from SV-1, `shopify_admin.md` :100); the
    rows build them with those very functions. The frame sizes are inputs we choose.
  - **Schema.** **None.** `made_on` is a request field only; the default unit is read from existing tables
    (`attribute_presets`, `attribute_values` joined to `items`); a condition's unit is the existing column.
  - **Wire.** Additive only (LV-D18): `POST /photos/{id}/composition` accepts an optional `made_on {w, h}`; without it the
    route behaves as before (an older phone page), and an older Mac ignores it (serde skips unknown fields). No new route,
    message or `FEATURES` entry.
  - **Perimeter.** §3's Perimeter rule names the construction-only edits expected: the three `instant::composition_set(`
    calls in the suite (`cr21_mac_prediction_cases.rs`, `cr22_instant_commands.rs`) gain `None`; vitest assertions of
    every argument of `setComposition` / `applyComposition` gain the frame; the `FIELDS` fixtures of `cr9_rules_editor`,
    `cr10_set_bar`, `cr11_picker`, `cr19_number_conditions` gain `default_unit: null`; generated `bindings.ts`. **No file
    under `apps/desktop/src/phone/__tests__/` changes except the new CR25 file and `lv10_save_and_guides.test.tsx`
    (`lv10_c14a`'s body gains `made_on`)**; `prediction_cases.json` and `mac_prediction_cases.json` stay as they are.
- **CR26, CR27 (v15, 2026-12-08, changelog E13).** Two milestones on `feature/corrections-e13` (main checkout, from
  `origin/main` df9b7e0d), with `IC4_piece_and_points` (illustrator track) between them, strictly in order:
  `CR26_batch_and_compare` → `IC4_piece_and_points` → `CR27_page_view`.
  - `CR26_batch_and_compare`, three units: U1 the batch entries in the engine (BA1–BA4) → U2 the sessions list (BA5–BA7,
    BP v15) → U3 Compare within the item type (CP v15). 8 criteria, 29 rows (3/3/2). U2 needs U1's commands; U3 is
    independent and comes last.
  - `CR27_page_view`, two units: U1 the page's photos from the publish rule (PV1) → U2 the page view (PV2–PV6).
    5 criteria, 19 rows (1/4).
  - **Gates and settings.** CR26 `depends_on: []` (the first milestone of the branch; CR25 is APPROVED and merged);
    CR27 `depends_on: [IC4_piece_and_points]` (one branch, one worktree; IC4·U3 and CR27·U2 both edit
    `PhotoPanel.tsx` and `workspace.css`). `difficulty: medium` each. **Implementer:** the runner default (Codex; the
    runner continues on Claude Opus when Codex is out, owner 2026-12-08); no `implementer:` key, no `fable`.
    **Projection off.**
  - **Why projection is off.** Every row's observable is this repo's own shape: the research engine's runs and the
    writer's requests through `TestApp::with_research()` and its fakes; our sessions list, templates editor and
    workspace mocked at `@/services/*` as their suites mock them; `PublishService`'s own preview. No row reads an
    externally owned shape (no Shopify, model, search, Capture One, camera or phone payload).
  - **Schema.** **None** (BA and PV read existing tables; CP v15 changes a refusal; the page view's choice is a
    `localStorage` key). **Wire.** None (no phone change).
  - **Perimeter.** Generated `bindings.ts`; the re-derived rows each plan names (`cr11_c14d`, `cr11_c18c`;
    `cr1_batch_publish.test.tsx` only if it relies on in-progress rows having no checkbox). No file under
    `apps/desktop/src/phone/` changes.
- **CR28, CR29 (v16, 2026-12-08, changelog E14).** Two milestones on the same branch, after CR27, strictly in order:
  `CR27_page_view` → `CR28_screens_open_at_once` → `CR29_screens_kept_in_the_window`.
  - `CR28_screens_open_at_once`, three units: U1 measured (ML1–ML4) → U2 the open never waits (OW1–OW5) → U3 kept ready
    for the Mac and the phone (KV1–KV6). 11 criteria, 46 rows (3/4/4). Measurement comes first so U2's detector and the
    owner's log both have numbers; U3's serve points write the lines U1 made.
  - `CR29_screens_kept_in_the_window`, two units: U1 the one place and the Sessions page (KS1–KS4) → U2 Details, its AI
    review, and the views and drawings beyond eight (KS1, KS3, KS5). 7 criteria, 18 rows (4/3). **(Re-planned in v17,
    below: the CR29 lines of this bullet, its gates and its perimeter line are replaced by the v17 bullet.)**
  - Split where the contract is stable: CR28 is the Mac's data side (Rust, plus the window's three `screen.shown` calls,
    its wait-free open and its picture preload) and closes green with every read fast and kept; CR29 is the window's
    memory only (TypeScript) and uses CR28's reads unchanged. Recorded reason for more than 8 criteria per milestone
    (charter): the planning prompt asks for one milestone or two; every unit stays ≤ 8 criteria.
  - **Gates and settings.** CR28 `depends_on: [CR27_page_view]` (the same branch and worktree; both edit the workspace's
    tests and guide files); CR29 `depends_on: [CR28_screens_open_at_once]` (it relies on CR28's `screen_shown` and on
    the kept reads). CR28 `difficulty: high` (a stale kept part served silently, a lock held across a step, a test that
    times threads); CR29 `difficulty: medium`. **Implementer:** the runner default (Codex; Claude Opus when Codex is
    out); no `implementer:` key, no `fable`. **Projection off.**
  - **Why projection is off.** Every row's observable is this repo's own shape: our store and its guard, our log lines,
    our hub events and revisions, our phone routes through `TestPhone`, our fakes (`FakeCaptureOneScripting` with
    `call_delay_ms`, `FakeDirectProvider`, `FakeCommerce`, `FakeTransport`, `FakePricing`, the research fakes), the
    window's services mocked at `@/services/*`. The externally owned facts the rows rely on are public contracts:
    `std::sync::Mutex` blocks a second locker until the guard drops; `#[track_caller]` gives the caller's location, and
    through a `dyn` call the impl's own line (no row asserts a line number); jsdom's `HTMLImageElement` records `src`
    without fetching (the preload rows replace `globalThis.Image` with a recording stub anyway); `performance.now()` in
    jsdom (rows assert "a number", never a value).
  - **Schema.** **None.** **Wire.** **None** (the phone's routes answer the same shapes; `phone.request`'s existing
    `view=` field gains the value `kept`, a log value). **Threads.** One more: `kept-views` (KV2), started only with
    `run_startup` (production and the rebuild after a settings save); tests start it with `kept::start`.
  - **Perimeter.** Expected construction-only edits: `AppHandles { … }` literals gain `kept`; every `conn.lock()` in
    `store.rs` becomes `locked()`; generated `bindings.ts` (`screen_shown`); CR29: tests that asserted the bound of eight
    (CR22's view cache, IC4's DS2) re-derived to the bound of 100. No file under `apps/desktop/src/phone/` changes in
    either milestone; `prediction_cases.json` and `mac_prediction_cases.json` stay as they are.
- **CR29 (re-planned), CR30, CR31 (v17, 2026-12-08, changelog E14 second and third amendments).** Three milestones on
  the same branch, after CR28, strictly in order: `CR28_screens_open_at_once` → `CR29_screens_kept_in_the_window` →
  `CR30_window_reads_one_client` → `CR31_phone_reads_one_client`.
  - `CR29_screens_kept_in_the_window`, three units: U1 the one client (QC1–QC5, KS1) → U2 the Sessions page (KS2–KS4,
    QC3, QC6) → U3 Details and its AI review (KS5, QC3, QC5). 12 criteria, 41 rows (5/4/3).
  - `CR30_window_reads_one_client`, four units: U1 lists, rows, the active session, camera status, per-session reads →
    U2 conversations, labels, research spending, publish → U3 settings, templates, health, the search window,
    `usePageData` retired → U4 the read guard (QC2, QC3, QC5, QC7, QC8). 14 criteria, 39 rows (4/4/4/2).
  - `CR31_phone_reads_one_client`, two units: U1 the phone's client and session view → U2 the Sessions screen, searches,
    a new item, the phone's guard (QC9, QC1, QC4, QC5, QC8). 7 criteria, 15 rows (4/3).
  - **Split where the contract is stable:** CR29 closes green with the client, its bridge and the screens of rule 7;
    CR30 moves the rest of the window onto it and only then turns the guard on (a guard before the moves would be
    red); CR31 is the phone's page alone (its own client, no shared code path with the Mac window but the guard and
    `lib/instant/`). Recorded reason for more than 8 criteria per milestone (charter): the planning prompt names the
    three milestones; every unit stays ≤ 8 criteria.
  - **Gates and settings.** CR29 `depends_on: [CR28_screens_open_at_once]` (unchanged: CR28's `screen_shown`,
    `preloadSession` and kept reads); CR30 `depends_on: [CR29_screens_kept_in_the_window]` (the client, keys and
    bridge); CR31 `depends_on: [CR30_window_reads_one_client]` (the guard it extends). CR29 **`difficulty: high`** (it
    moves CR22's view cache under the workspace's lane and revision rule: a lowered revision or a stale part would show
    silently); CR30, CR31 `difficulty: medium`. **Implementer:** the runner default (Codex; Claude Opus when Codex is
    out); no `implementer:` key. **Projection off** for the three.
  - **Why projection is off (rule 17).** The rows' externally owned shapes are TanStack Query v5's public contract:
    `useQuery(options, queryClient)`, `setQueryData`, `fetchQuery` (a fetch of a key already fetching shares it),
    `invalidateQueries({ refetchType })`, `refetchQueries({ type })`, `clear`, `removeQueries`, `gcTime` (an unobserved
    query is removed after it; `Infinity` never), `networkMode` (`online`, the default, pauses while `onlineManager`
    reports offline; `always` never does; `onlineManager` follows `window`'s `online`/`offline` events and starts online
    in v5), `refetchOnWindowFocus` (`focusManager` follows `visibilitychange`). Planning could not open the installed
    source (no network for files in this session; the package is not yet installed): the implementer's first task
    installs it, and a row whose outcome contradicts the installed version is a stop-and-report (flow §6), not a
    rewrite. Every other row's observable is this repo's own shape (services mocked at `@/services/*`, the phone's
    `helpers.ts`).
  - **Schema.** None. **Wire.** None. **Rust.** None (the closing gate still runs the Rust commands, §9).
  - **Perimeter.** One dependency (`@tanstack/react-query`, lock file); `src/test/setup.ts` (the reset); tests that
    asserted the bound of eight, a read at every mount, or an empty screen at a return, re-derived (each plan names its
    expected ones). No devtools package.
- **CR32 (v18, 2026-12-09, changelog E15).** One milestone on the same branch, after CR31: `CR32_database_stays_fast`,
  three units: U1 the indexes and the plan check (DB1) → U2 the clearing, the hash question, the render retry's row
  (DB2, DB3) → U3 the housekeeping thread, pragmas, log lines, the slow claim (DB4, DB5). 13 criteria, 59 rows (5/5/3).
  - **Split where the contract is stable:** U1 closes green with every query indexed and the check on (nothing is
    deleted yet); U2 adds the store calls whose statements the check already judges; U3 only wires them and the pragmas.
    `023_query_indexes.sql` is complete in U1's checkpoint (it is never rewritten once committed).
  - **Gates and settings.** `depends_on: [CR31_phone_reads_one_client]` (no shared code: the same branch, worktree and
    guide files `01`–`05`). **`difficulty: high`** (the prompt allowed it): the clearing deletes rows that publishing
    reads back by id (an export run, `store.job(export_id)`), and the retry reuse changes which row the render queue's
    tracking id names; a wrong keep rule or a reused held row fails silently weeks later. **Implementer:** the runner
    default (Codex; Claude Opus when Codex is out); no `implementer:` key. **Projection off.**
  - **Why projection is off (rule 17).** The one externally owned shape is SQLite's `EXPLAIN QUERY PLAN` detail text.
    No row invents it: the check judges the plans the bundled SQLite (rusqlite 0.40 `bundled`, `libsqlite3-sys` 0.38.2)
    answers for the repo's own statements, and C2's probes are planted statements run through the same SQLite, so each
    detector branch (a scan, a scan behind an alias, an automatic index) is proven on a plan SQLite really printed.
    `synchronous` and `optimize` are SQLite's public pragma contract (one row reads `synchronous` back; no row asserts
    what `optimize` analyzes). Planning could not run SQLite in its session (no approval for the CLI): index shapes are
    predicted from SQLite's documented planner rules (an equality prefix plus a range, `ORDER BY` served by index order
    with the rowid last) and the check is the arbiter; a statement the predicted index does not serve is rewritten or
    gets another index by §4.27's rule, recorded in the handoff.
  - **Schema.** One numbered migration, **`023_query_indexes.sql`** (indexes only, `CREATE INDEX IF NOT EXISTS`), as the
    book says ("the missing indexes in one migration"); this amends the **Data** line below for CR32 (that line kept
    numbered migrations off the A35 worktree while `main` moved; today `origin/main` and this branch both end at 022 and
    no other branch exists, verified 2026-12-09). Tables made by an ensure step get their indexes in that step (they do
    not exist when 023 runs on a fresh database). **Wire.** None. **Texts.** None. **Threads.** One more:
    `db-housekeeping` (DB4), started only with `run_startup`, after `kept::start`; joined in `App::shutdown`.
  - **Perimeter.** Expected beyond the plan's files: statements rewritten or indexes added because the check found them
    (each named in the handoff, §4.27's naming rule); `crates/testkit/Cargo.toml` (two dev-dependencies already in
    `Cargo.lock`). No file under `apps/desktop/src/` changes.
- **CR33 (v19, 2026-12-09, changelog E16).** One milestone on the same branch, after CR32: `CR33_published_not_drawn`,
  two units: U1 the trigger's skip, the log line, the drawing kinds written and counted (PD1–PD3; Rust) → U2 the
  response, bindings, the note's texts and the guide (PD3, §6 v19; window). 6 criteria, 16 rows (4/2).
  - **Split where the contract is stable:** U1 closes green on its own (the core fields are added and counted; the
    desktop response does not have to map them yet); U2 maps them, regenerates `bindings.ts` and changes the window, so
    the window's typecheck and tests move once.
  - **Gates and settings.** `depends_on: [CR32_database_stays_fast]` (CR32 edits `crates/research/src/store.rs` and
    `crates/infra/src/sqlite/store.rs` in the same tree, and its plan check judges CR33's new statements). **`difficulty:
    medium`** (the prompt allowed low or medium): a missed automatic path fails silently (a published session is drawn
    again at the next start), and the kind is written in one crate and read in another. **Implementer:** the runner
    default (Codex; Claude Opus when Codex is out); no `implementer:` key. **Projection off.**
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the trigger, the runs, the
    `session_changes` rows, `PublishedChanges`, the log line (`tracing`'s formatter prints our own text, captured as
    `id2_after.rs`'s `logged` already captures it) and `changeReasons` are all ours; the illustrator's providers are the
    harness's fakes.
  - **Schema.** None (new values in `session_changes.kind`, a free text column, `017_session_changes.sql`). **Wire.**
    None (the phone shows no reasons). **Texts.** §6 v19. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: none. The re-derived tests are named in the plan (`id4_c12a`; the
    `none` constant of `a10_changed_after_publish.test.tsx`).
- **CR34 (v20, 2026-12-09, changelog E17).** One milestone on the same branch, after CR33: `CR34_lengths_in_cm`, six
  units: U1 the `decimal_list` type (LC1, LC2; Rust, bindings) → U2 lengths in cm and the field change (LC3–LC5;
  Rust, Settings) → U3 the `parts` rule (LC6, LC7 (a)–(d); engine, research, one command) → U4 the parts screens (LC7
  (e), LC8 (b)–(c)) → U5 the form, the phone and the AI filters (LC8 (d)–(i)) → U6 research and the writer, and the
  guide (LC9). 28 criteria, 94 rows (24/17/22/7/14/10).
  - **Why six units, not the prompt's three.** The prompt allowed U2 and U3 to split. Its U2 (cm, the guide, the field
    change, the `parts` rule) holds three contracts of their own (LC3–LC5, LC6, LC7) and would carry about 17
    criteria; split where each closes green: U2 (cm and the field change) needs nothing of `parts`; U3 (the rule in Rust)
    changes no screen except a command's argument; U4 (its screens) reads U3's DTOs. The prompt's U3 splits the same way:
    U5 (screens and the phone) and U6 (research and the writer, which read LC3 (c)'s mark). Each unit ≤ 8 criteria.
  - **Gates and settings.** `depends_on: [CR33_published_not_drawn]` (CR33 adds `may_queue` to the trigger that LC7
    (c)'s new automatic run must pass, and edits `actions.rs` / `trigger.rs` in the same tree). **`difficulty: high`**:
    the type's comparison and the field change's snapshot rewrite fail silently (a needless publish write; every
    drawing redrawn at the next start), the spots call's schema is strict and shared with existing drawings, and the
    change crosses five crates and both apps. **Implementer:** the runner default (Codex; Claude Opus when Codex is
    out); no `implementer:` key. **Projection off** (below).
  - **Why projection is off (rule 17).** Two shapes at a test boundary are owned outside this repo. (1) The shop's
    `list.number_decimal` value and validation: **grounded**, read from the owner's shop by the orchestrator on
    2026-12-09 (read-only Admin API; the planning prompt): value `["25.0","25.0","25.0"]`, validation
    `[{"name":"min","value":"0.0"}]`, access `PUBLIC_READ_WRITE`; the fixtures use exactly that. What the shop stores
    after a write of `["25","25"]` is not observed; LC1 (g) compares canonical forms so the answer does not matter to
    any row, and the try-out's last step publishes one test product (a refusal is loud: `metafieldsSet` userErrors fail
    the publish step naming the key, `07A`). (2) The model's answer to the spots call: our own strict schema
    (`spots_schema()`), held to OpenAI's strict-mode rules as the existing `points` schema is (every property required,
    `additionalProperties: false`); the harness's fake answers it. Everything else is ours. The evidence fold (the shop's
    shapes into `docs/intention/evidence/`) is the orchestrator's (§8 v20).
  - **Schema.** No numbered migration and no ensure step: `core_type` is free text, the guide tables key by dimension id
    and keep specs as JSON text, a part's human points live in `illustrations.human_points` (JSON text). **Wire.** The
    phone's `FieldView.kind` gains the value `"decimal_list"` (append-only: an older phone shows it read-only as
    "other" did). **Texts.** §6 v20. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: the exhaustive `CoreType` matches the compiler names (each listed in
    the handoff with its arm); the mechanical test literals the plan names.
- **CR35 (v21, 2026-12-09, changelog E18).** One milestone on the same branch, after CR34: `CR35_export_shape`, two
  units: U1 the engine's frame, the setting and its Settings row, every composition in the setting's shape and recorded,
  the renders as drawn (ES1–ES3; engine, research, ensure step, Settings) → U2 the recompose on a change, the card and the
  large view, the guide (ES4, ES5). 10 criteria, 31 rows (6/4).
  - **Split where the contract is stable:** U1 closes green on its own (every new composition is framed and recorded;
    nothing yet notices a change); U2 adds the one new automatic path and the window's markup. U1's composition rows use
    a published session so that U2's recompose can never be the reason they pass.
  - **Gates and settings.** `depends_on: [CR34_lengths_in_cm]` (CR34 rewrote `place.rs`'s `drawn_view`, `redraw_values`'
    signature and `actions.rs` / `trigger.rs` in the same tree, and both edit the same guide rows). **`difficulty:
    medium`** (the prompt's): the record of the shape and the recompose fail silently (every drawing recomposed at every
    start, a published session marked changed, a frozen upload's file deleted), but each is one function on paths CR33
    and CR34 already shaped. **Implementer:** the runner default (Codex; Claude Opus when Codex is out); no `implementer:`
    key. **Projection off.**
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the engine's output pixels are
    our own composition (the `image` crate's Lanczos3 and `resvg` run inside `compose` exactly as today; the rows compare
    our framed output with our own As drawn output, never with a third-party rendering), the settings slot, the runs, the
    call record, the stored rows, the log lines (`tracing`'s formatter prints our text, captured as `id2_after.rs`'s
    `logged` captures it) and the window's markup (jsdom, as `id3_strip` renders it). The style, check and spots calls are
    the harness's fakes.
  - **Schema.** One ensure-step column, `illustrations.export_shape TEXT NOT NULL DEFAULT 'as_drawn'`, beside
    `lines_snapshot` (`ensure_guide_set_tables`); no numbered migration (§3 Data). **Wire.** None (the phone shows no
    drawings; the window's slot is JSON text, not a generated DTO, so `bindings.ts` does not change). **Texts.** §6 v21.
    **Threads.** None (the recompose runs in the runner's turn, as the value redraws do).
  - **Perimeter.** Expected beyond the plan's files: the `ComposeOptions` literals (`cli.rs`, `id1_render.rs`) and the two
    exact column lists of `illustrations` (`p01_storage_identity.rs`, `id2_guide.rs`) the plan names.
- **CR36 (v22, 2026-12-09, changelog E19).** One milestone on the same branch, after CR35: `CR36_lines_across_and_sums`,
  five units: U1 the engine's extension lines and Across (LA1, LA2 (d)–(g)) → U2 the stored placement in core, the
  service and research (LA2 (a)–(c), (h)–(k)) → U3 sum lines and the parts total retired (LA3, LA4) → U4 the line editor
  (LA5) → U5 the update-time switch, the one recompose and the guide (LA6). 21 criteria, 63 rows (5/4/4/4/4).
  - **Split where the contract is stable:** U1 is the engine alone (its default Outside keeps every caller's output, so
    it closes green with nothing above it changed); U2 makes the app ask for Across (gap lines change their look from
    here); U3 adds the one new kind of line and its keys; U4 the window over U2–U3's commands; U5 the once-only data
    step and the recompose that brings old drawings to the new layout, last, so its rows judge the finished layout.
  - **Gates and settings.** `depends_on: [CR35_export_shape]` (U5 extends CR35's `redraw_shape` and `store_redrawn`, and
    both edit `place.rs`, `actions.rs`, `run.rs` and `ensure_guide_set_tables` in the same tree). **`difficulty: high`**
    (the prompt's): a sum line not redrawn on a member's change, an extension line still crossing the piece, a once-only
    switch that runs twice or rewrites a set wrongly, or every drawing recomposed at every start all fail silently.
    **Implementer:** the runner default (Codex; Claude Opus when Codex is out); no `implementer:` key. **Projection off.**
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the engine's masks are
    synthetic and built in the tests, its outputs are our own layout, SVG and composition; the stored specs are our JSON;
    the service, the runs, the call record, the log lines (captured as `cr34_parts.rs` `logged` captures them) and the
    window's markup (jsdom, as `cr34_parts_editor.test.tsx` renders it) are ours. The style, check and spots calls are
    the harness's fakes.
  - **Schema.** One ensure-step column, `illustrations.layout_version INTEGER NOT NULL DEFAULT 0` (beside
    `export_shape`), and one once-only ensure step, `ensure_lines_across_and_sums` (flag `guide_lines_e19` in `settings`,
    as `mark_previews_stale_once` keeps its flag); no numbered migration (§3 Data). **Wire.** Two commands
    (`dimension_guide_line_sum_add`, `dimension_guide_set_line_sum_add`) and regenerated bindings; the line spec stays
    JSON text. **Texts.** §6 v22. **Threads.** None (the recompose runs in the runner's turn, as CR35's does).
  - **Perimeter.** Expected beyond the plan's files: the engine `LineSpec` and core `GuideLineSpec` literals, the three
    `line_svg` calls of `ic1_look.rs`, the two exact column lists of `illustrations`, and the re-derived `cr34_c15b`,
    `cr34_c19a–c` the plan names.
- **CR37 (v23, 2026-12-10, changelog E22).** One milestone on branch `feature/settings-kit`, after CR36 and VA5b:
  `CR37_nothing_to_draw`, two units: U1 the rules in the research service (NV1–NV6: lines that count, no call for the
  others, the value that comes later, Not on this piece / Show it again with their storage, lifetime and reset, approval
  asked again, version 2 of the layout) → U2 the card's data, the two commands and bindings, the card and the large view,
  the guide (NV7). 11 criteria, 36 rows (7/4).
  - **Split where the contract is stable:** U1 closes green on its own (every rule is true at the research service and
    the two actions exist there; nothing in the window yet); U2 adds the card's fields, the command layer and the window
    over U1's service.
  - **Gates and settings.** `depends_on: [CR36_lines_across_and_sums, VA5b_try_on_pieces]`: U1 edits `place.rs`,
    `run.rs` and `actions.rs` where CR36 (the layout version, `settled_placements`, sums) and VA5a/VA5b (the example call,
    `example::lines_for`, XC.4's `changed_examples`, Try on) wrote last, in the same tree. **`difficulty: high`:** every
    NV rule must hold on every composition path, and each failure is silent (a paid call for a line with nothing to
    draw, a mark lost at a Redraw or kept after its line changed, every drawing recomposed at every start).
    **Implementer:** the runner default (Codex; Claude Opus when Codex is out); no `implementer:` key. The window part
    (one button and one line of words in two components that already share `DimensionActions`) is small beside U1,
    so not `fable`.
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the values snapshot, the
    geometry, the marks and the card are our JSON; the runs, the call record and the log lines (captured as
    `cr34_parts.rs` `logged` captures them) are ours; the window's markup is jsdom as `id3_strip.test.tsx` renders it.
    The style, check, spots and example calls are the harness's fakes, answered with VA5a's recorded example answer
    (`crates/illustrate/fixtures/responses/example/table_main__table_extended.json`, `master_plan_settings.md` §10 v9).
  - **Schema.** One ensure-step column, `illustrations.not_on_piece TEXT NOT NULL DEFAULT '{}'` (beside
    `layout_version`); no numbered migration (§3 Data). **Wire.** Two commands (`illustration_not_on_piece`,
    `illustration_show_again`), two optional DTO fields, regenerated bindings. **Texts.** §6 v23. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: the two exact column lists of `illustrations`, the test calls of
    `compose_view`, `cr36_lines.rs`'s literal `LAYOUT_VERSION` assertion, `BlockingFinish` and the command table in
    `lib.rs`, the module mocks of `@/services/illustrations`, and any test asserting approval kept on a transition into
    `needs_points` (NV5), each named in the handoff.
- **CR38 (v24, 2026-12-10, a defect; no book change).** One milestone on branch `feature/settings-kit`, after CR37:
  `CR38_set_view_examples`, one unit: a set's own view resolved like an Original view (VS1), its shot's photo (VS2), the
  example reads, sources and the draft confirmation through them (VS3, VS4), the words for a shot without a photo (VS5).
  6 criteria, 20 rows.
  - **Gates and settings.** `depends_on: [CR37_nothing_to_draw]` (approved): both edit `setup.rs` in the same tree, and
    the guide files. **`difficulty: medium`:** the change is a lookup used in eight places; each place fails loudly
    today (`not_found`, "no example photo") and the risk is a silent wrong photo (VS2 (c)–(d)), which the rows pin.
    **Implementer:** the runner default (Codex; Claude Opus when Codex is out); no `implementer:` key: the window part is
    one refusal's words in `makeExample`.
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the views, sets, templates,
    shot files and example rows are our tables and files; the style and check calls are the research harness's fakes
    (`va3a_example.rs` `ready`), answered with fixture drawings; the window's alert is jsdom as `va3b_new_view.test.tsx`
    renders it. The template folder layout (`<data>/templates/<template id>/<file>`) is our own
    (`TemplateRulesService::file_path`, `core/src/services/template_rules.rs` ~260).
  - **Schema.** None. **Wire.** None (the commands keep their signatures). **Texts.** §6 v24. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: none; `va3a_c8b`'s pinned refusal text is unchanged (VS2 (f)).
- **CR39 (v25, 2026-12-10, changelog E23).** One milestone on branch `feature/settings-kit`, after CR38:
  `CR39_beside_the_part`, three units: U1 the spec, the side decided per piece, the rows (BE1–BE5) → U2 switches,
  published drawings, sets, the example in Settings and Try on (BE6–BE8) → U3 the setup agent, drafts and the line card,
  the guide (BE9–BE10). 12 criteria (5/4/3), 46 rows (20/13/13).
  - **Split where the contract is stable:** U1 closes green on its own (a Beside line is drawn on its side on every
    piece; nothing switches it yet but `line_set`); U2 adds what a switch does to existing drawings and to the Settings
    previews over U1's placement; U3 adds the agent's and the window's way of setting it.
  - **Gates and settings.** `depends_on: [CR38_set_view_examples]`: both edit `setup.rs` (`example_guide`,
    `lines_on_example`, `published_drawn`) in the same tree, and U2's set rows use CR38's set views. **`difficulty:
    high`:** every failure is silent: a line on the wrong side of a piece, two lines on one row, a paid example call on
    a side change, a published drawing recomposed by a switch, an existing drawing that changes at the update.
    **Implementer:** the runner default (Codex; Claude Opus when Codex is out); no `implementer:` key: U1 and U2 are Rust
    (engine, research, core) and carry the risk; U3's window part is one more option, a hint and two patches in the
    line card that already sends `side` and `row`.
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the spec JSON, the geometry, the
    rows and the drafts are ours; the drawings are PNGs the tests build (the style fake answers them, as `id2_runs.rs`
    `style` does); the setup call's answer is our strict schema (`setup_schema`, `setup.rs` ~90: every property listed
    in `required`, `additionalProperties: false`, the shape OpenAI's strict structured outputs accept and the existing
    VA4a answers follow), answered by the model fake.
  - **Schema.** One ensure-step column, `dimension_line_drafts.beside INTEGER NOT NULL DEFAULT 0`; no numbered
    migration; the line spec stays JSON text (`beside` only when true). **Wire.** `LineDraftDto.beside`,
    `NewDraftDto.beside`, `DraftPatchDto.beside`, regenerated bindings. **Texts.** §6 v25. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: every struct literal of `GuideLineSpec` (`Self { … }` in
    `GuideLineSpec::extent` and the deserializer, `new_line_spec` ~1531 in `core/src/services/dimension_guide.rs`,
    `ic2_sets.rs` ~1206) and of the engine's `LineSpec` (`layer.rs` ~258, `place.rs` ~63 and its test ~1312, `setup.rs`
    ~974, and the engine tests `ic1_look.rs`, `cr35_frame.rs`, `cr36_lines.rs`, `id1_lines.rs`, `id1_render.rs`,
    `va3a_lines.rs`) gains the new fields (`beside: false`; the engine's also `moved: false`), and every literal of
    `LineDraft` / `NewDraft` / `DraftPatch` / `DraftProposal` gains `beside`; each file named in the handoff.
- **CR40 (v26, 2026-12-10, changelog E24).** One milestone on branch `feature/settings-kit`, after CR39:
  `CR40_cut_at_crossings`, two units: U1 the engine's strokes, crossings, cuts and gaps, the line layer, the one
  recompose (XG1–XG6) → U2 the pairs and the suggested side, the example's and Try on's crossings, the command, the
  notes in Settings, the guide (XG7–XG9). 9 criteria (5/4), 35 rows (18/17).
  - **Split where the contract is stable:** U1 closes green on its own (every composed drawing is cut where lines cross;
    nothing in Settings says so yet); U2 reads U1's crossings and adds the side suggestion, the backend reads and the
    window's words.
  - **Gates and settings.** `depends_on: [CR39_beside_the_part]` (approved): CR39 changed `layer.rs` (`stacked_rows`),
    `place.rs` and `setup.rs` (`published_drawn`, `lines_on_example`, Try on) in the same tree, and a Beside line's
    landed side is the side the strokes use (BE5, BE6). **`difficulty: high`:** every failure is silent and lands on every
    drawing: the wrong line cut, a gap left in a dimension line or a number, a stub, a drawing without crossings
    changed, a published drawing recomposed, a paid call for a note. **Implementer:** the runner default (Codex; Claude
    Opus when Codex is out); no `implementer:` key: the risk is in Rust geometry (the engine and research); the window
    part is two short notes and one count over Try on's results.
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the strokes, crossings and pairs
    are our geometry on masks the tests build; Try on's and the example's drawings are the research harness's fakes;
    the window's notes are jsdom renders with the services mocked (`va3b_mocks.ts`). The one dependency at a row's
    boundary is resvg drawing the SVG in C4(c): an SVG `<path>` without `stroke-linecap` ends flat at its end point (the
    SVG default `butt`, a public contract), which is all the row needs.
  - **Schema.** None (`illustrations.layout_version` exists, LA6 (f)). **Wire.** One command
    (`view_example_crossings`), `CrossingDto`, `TryResultDto.crossings`, regenerated bindings. **Texts.** §6 v26.
    **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: the `TryResult` literal in `setup.rs` and every `TryResult`
    fixture of the window's tests (`va5b_try_on.test.tsx` `result`, `crossings: []`); `BlockingFinish` in
    `apps/desktop/src-tauri/src/lib.rs` (`example_crossings`) and the two command lists there; `va3b_mocks.ts`
    (`viewExampleCrossings` resolving `[]`); `cr37_nothing_to_draw.rs` `cr37_c7a` (the literal `2` becomes
    `place::LAYOUT_VERSION`) and `cr37_c7c` (its fixture's `layout_version=1` becomes `place::LAYOUT_VERSION`: a version-1
    settled drawing is now recomposed, XG6 (b)); each named in the handoff.
- **CR41 (v27, 2026-12-11, a defect found while answering the owner's E25; no book change).** One milestone on branch
  `feature/settings-kit`, after CR40: `CR41_lines_reach_drawings`, one unit: the Settings saves call
  `IllustratorApi::guide_saved`, the next turn scans the saved types' sessions as the start-up scan does (LN1–LN5).
  2 criteria, 10 rows.
  - **Gates and settings.** `depends_on: [CR40_cut_at_crossings]` (approved; the same tree, `trigger.rs` and the
    commands CR38–CR40 changed). **`difficulty: medium`:** the failure is silent (old lines on a drawing, a command that
    forgets the call), the mechanism reuses the start-up scan unchanged, and C2 enumerates every saving command.
    **Implementer:** the runner default (Codex; Claude Opus when Codex is out); no `implementer:` key: Rust only.
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the research turn and its
    fakes, our commands through Tauri's mock IPC as `va3a_command_tests` already drives them (`tauri::test`
    `get_ipc_response`), a fake illustrator our own trait defines.
  - **Schema.** One ensure-step index (`items_item_type`). **Wire.** None (a trait method; no command, DTO or binding).
    **Texts.** One log line (§6 v27). **Threads.** None (the runner's turn).
  - **Perimeter.** Expected beyond the plan's files: `BlockingFinish` and its literals (the recording field, the
    `line_move` answer); each named in the handoff.
- **CR42 (v27, 2026-12-11, changelog E25).** One milestone on branch `feature/settings-kit`, after CR41:
  `CR42_publish_approves_drawings`, two units: U1 what is sent and counted, the approval inside the confirming
  transaction, the event and log, resume, `approved_by` written, the preview's wire, the Publish window's line and the
  bridge (PA1–PA5, PA6 (a), PA7) → U2 the card's `approved_by_publish` and its pill, the guide (PA6 (b)). 9 criteria
  (7/2), 34 rows (28/6).
  - **Split where the contract is stable:** U1 closes green on its own (the publish approves and sends; the card still
    says "Approved"); U2 only reads what U1 stored. The preview's wire and the window's line are in U1 because the
    retired `drawings_not_checked` would leave the window's typecheck red between units.
  - **Gates and settings.** `depends_on: [CR41_lines_reach_drawings]` (the same tree; both edit research's illustrator
    and `apps/desktop/src-tauri/src/lib.rs`). **`difficulty: high`:** every failure is silent and reaches the shop or
    the owner's trust (a needs-points drawing sent, approvals left by a refused publish, a frozen drawing shown
    unapproved, a resume that sends nothing). **Implementer:** the runner default (Codex; Claude Opus when Codex is
    out); no `implementer:` key: the risk is in Rust; the window part is one line's words, a condition, one bridge
    entry and a pill.
  - **Why projection is off (rule 17).** Every fixture is this repo's: the testkit's fake shop (`FakeCommerce`), the
    research fakes, our SQLite store, jsdom renders with our services mocked. Nothing at a row's boundary is owned by an
    SDK or the shop.
  - **Schema.** One ensure-step column (`illustrations.approved_by`). **Wire.** `PreviewItemDto` (three fields in, one
    out), `IllustrationCardDto.approved_by_publish`, regenerated bindings. **Texts.** §6 v27. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files: the declared re-derived tests (`id4_c6a`; `id4_publish.rs` `c7a`,
    `c7b`, `c8a`, `c9a`, `c9b`, `c9c`, `c10a`, `c10c`, `c11b`, `c12b`, `c12c`; `ic2_sets.rs` ~1430, ~1490;
    `id4_publish_line.test.tsx`; `cr30_conversations_labels_publish.test.tsx`'s fixture), every `IllustrationCard`
    literal, `IllustratorPublishDrawings`; each named in the handoff with its old and new outcome.
- **CR43 (v28, 2026-12-11, changelog E26, defects).** One milestone on branch `feature/settings-kit`, after CR42:
  `CR43_place_points_parts`, two units. 4 criteria (2/2), 19 rows (7/12).
  - **U1:** the points view lists a part's stored points; one naming helper for example and Try on lines; the guide
    (PX2, PX4).
  - **U2:** Place points' frame and its measurement; Done says what is still missing; the guide (PX1, PX3).
  - **Split where the contract is stable:** U1 is research only and closes green on its own (the window reads the
    same `PlaceView` shape). U2 is the window only, with the bridge faked.
  - **Gates and settings.** `depends_on: [CR42_publish_approves_drawings]`: the same tree, and both edit
    `actions.rs`. **`difficulty: medium`:** each defect is local and owner-visible, and each row compares a click with
    a drawn position or a store with what is listed. **Implementer:** the runner default (Codex; Claude Opus when
    Codex is out); no `implementer:` key.
  - **Why projection is off (rule 17).** No row's observable is owned outside this repo: the research harness and its
    fakes, and jsdom renders with our bridge mocked. Layout is stubbed at our own seam (`getBoundingClientRect`, a
    `ResizeObserver` whose callback the test runs), as `id3_place_send_keep.test.tsx` already stubs the box. No row
    depends on how WebKit lays out a page; PX1 makes the drawn position a function of the measured box.
  - **Schema.** None. **Wire.** None (`PlaceView`, `ExampleLine`, `Crossing` keep their shapes; only names change).
    **Texts.** §6 v28. **Threads.** None.
  - **Perimeter.** Expected beyond the plan's files, each named in the handoff with its old and new outcome:
    - the declared re-derivations: `cr38_c3b`'s name, `id3_c23b`'s later fake answer, and
      `cr40_cut_at_crossings.rs` `ready_table_example` made `pub(crate)`;
    - any test that pinned a field key as a line's name (PX4 (c));
    - any window test whose Done-then-close needs a later fake answer with the stored ends.
- **Projection off for all three.** Reason: every criterion fixture is this repo's own shape (our commands and DTOs, our
  structured-output schema for the model, which the fake model answers; the research harness's fakes). The externally
  owned shapes at a test boundary are grounded, not invented: WebKit's trackpad events as this app already receives them
  (pinch = `wheel` with `ctrlKey` **and** `gesturestart/gesturechange/gestureend` with `scale`, "WebKit sends both",
  `features/compose/machine.ts` rules 7 and 11, proven on this Mac in P31/P32); radix HoverCard / ContextMenu in jsdom as
  `features/sessions/HoverPreview.tsx` and `features/workspace/PhotoMenu.tsx` tests already drive them. The one native
  API (WKWebView magnification through Tauri's `with_webview`) has **no criterion row**: CR2·U1 grounds it in the
  installed source and proves it by a probe (§5 ZM2), with a fallback that changes nothing else.
- **Test runs** (flow §4, §4A, §10). While working: the unit's **Unit test commands** only. The full closing gate runs
  **once, at the end of each milestone** (all three change app files). Several testkit stems go after `--`:
  `cargo test -p psm-testkit --test suite -- <stem>:: <stem>::`.
- **Row ids** `CR<n>·C<k>(<row>)`, numbered once per milestone across its units; tests named after their row
  (`cr1_c4a_<slug>`, Rust and TypeScript alike). Reviewer notes: `docs/implementation/backlog_corrections/<milestone>.md`
  (new folder).
- **Data.** No numbered migration on this branch: new columns and tables are idempotent `ensure` steps (precedent
  `ensure_research_columns`, `psm_research::schema::ensure`), so a build of this branch opens the owner's real data and
  `main`'s migration numbers cannot collide. (v18: CR32's indexes are the one numbered migration `023_query_indexes.sql`
  the book asks for; see the CR32 bullet above.)
- **Guide** (flow §7A): every milestone updates `docs/guide/` in the same change; each plan names the files. Where the
  code now leads the book, a row is added to `01_product.md` §Book pending updates (§8 lists the two known rows).
- **Changed earlier tests** are listed in each plan (behaviour that A35 changed). Any other changed test is a declared
  deviation in the handoff.

## 4. Names (registry; exact)

### 4.1 CR1 — header, batch publish, spending
- **Core** `crates/core/src/services/sessions.rs`: `SessionsService::row(&self, session_id: i64) -> Result<Option<SessionRow>>`
  (HD1); the per-record body of `list` moves into one private function both call. `crates/core/src/ports/store.rs`:
  `Store::session_list_record(&self, id: i64) -> Result<Option<SessionListRecord>>`; `crates/infra/src/sqlite/store.rs`
  implements it with the same per-row reads as `session_list_records` (one shared private function, so the two never
  drift).
- **Command** `session_row(session_id) -> Option<SessionRowResponse>` (`apps/desktop/src-tauri/src/commands/sessions.rs`,
  the same row type `sessions_list` returns per row; registered in `specta_builder()`); TS wrapper
  `sessionRow(sessionId: number): Promise<SessionRow | null>` in `apps/desktop/src/services/sessions.ts`.
- **Header** `apps/desktop/src/features/shell/Header.tsx`: `useSessionIdentity` reads `sessionRow`; slots
  `data-header-slot` = `details`, `arrange`, `output`, `menu`; CSS classes `header-slot-arrange`, `header-slot-output`
  in `apps/desktop/src/styles/globals.css`. `usePublish(sessionId)` takes the open session's label from `sessionRow`
  (its full-list read stays only for the bell's count).
- **Publish preview** `crates/core/src/domain/publish.rs` `PublishPreviewItem` + `name: String` (item type, else title),
  `sku: String`; the command DTO and bindings follow.
- **Batch** `apps/desktop/src/features/sessions/SessionsPage.tsx`: "Review & publish N" opens `PublishPopover` with
  `modal` and the selected ids. **Removed:** `apps/desktop/src/features/publish/BatchQueue.tsx`; `FormDialog` props
  `queueStrip`, `queueConfirm`, `publishSlot` (only BatchQueue used them; removed with it).
- **Spending** (research crate, SP): table `research_call_costs` (§5 SP1) in `crates/research/src/store.rs` `TABLES`;
  backfill in `crates/research/src/schema.rs::ensure`; `store::record_call_cost(conn, call_id)` (copies the call row's
  `run_id, stage, started_at, cost_micro_usd`; upsert), called in every transaction that sets a call's cost (beside each
  `store::add_run_cost`, `crates/research/src/gateway.rs`). New `crates/research/src/spending.rs`: `SpendingReport
  {today: Period, month: Period, total: Period, sessions: Vec<SessionSpend>}`, `Period {total_micro_usd: i64,
  by_source: [SourceSpend; 3], by_stage: Vec<StageSpend>, earlier_micro_usd: i64}`, `SourceSpend {source: Source,
  micro_usd}`, `Source {Research, Writer, SearchWindow}` (serialized `research`, `writer`, `search_window`),
  `StageSpend {stage: Stage, micro_usd}`, `SessionSpend {session_id, name, sku, micro_usd}`; pure `fn report(calls:
  &[LedgerCall], runs: &[RunCost], sessions: &[(i64, String, String)], now_ms: i64, tz: &impl TimeZone) ->
  SpendingReport` (core mechanism). `ResearchApi::spending(&self) -> Result<SpendingReport>`.
  `crates/research/src/api.rs` `RunView` + `cost_micro_usd: i64`.
- **Command** `research_spending() -> SpendingDto` (`apps/desktop/src-tauri/src/commands/research.rs`; answers
  `research_unavailable` as the other research commands); TS `researchSpending()` in `apps/desktop/src/services/research.ts`.
- **UI** new `apps/desktop/src/features/settings/SpendingSection.tsx`; `SettingsNav.tsx` section id `ai-spending`,
  label "AI spending", after Writer, shown only with research (as Research and Writer). `money()` moves from
  `features/form/WriterPanel.tsx` to `apps/desktop/src/lib/money.ts` (WriterPanel imports it; text unchanged).
  `ResearchPanel.tsx` shows the run's cost (`data-run-cost`).

### 4.2 CR2 — zoom, links, source link
- **Page magnification** `apps/desktop/src-tauri/src/search_window.rs`: `fn allow_magnification<R: Runtime>(web:
  &tauri::Webview<R>, session_id: i64, tab: i64)` (ZM2), called once for every page webview right after it is added
  (`ensure_tab`); log line `search_window.magnification session= tab= allowed=true|false|unavailable`.
- **Shared photo zoom** new `apps/desktop/src/components/zoom/zoom.ts` (pure: `View`, `FIT`, `PHOTO_MIN_ZOOM`,
  `PHOTO_MAX_ZOOM`, `PHOTO_CLICK_ZOOM`, `PINCH_PER_PX = 0.01`, `zoomAround`, `keepInside`, `panBy`, `wheelAction`) and
  `apps/desktop/src/components/zoom/ZoomablePhoto.tsx` (moved from `features/search/ZoomablePhoto.tsx`, which is
  removed; `onSearch` becomes optional; the root keeps `data-testid="zoomable-photo"`, `data-zoom`, and gains
  `data-view="<scale>,<x>,<y>"`, each to 2 decimals).
- **Links** command `search_window_open_url(session_id, url)` (`apps/desktop/src-tauri/src/commands/search.rs`); pure
  `pin_for_url(photos: &[Photo]) -> Option<i64>` and `search_route(session_id, photo_id, url: Option<&str>) -> String`
  in `search_window.rs`; window event `search_open_url {session_id, url}`; UI route `#/search/<sid>/<photo>?url=<enc>`.
  TS `openSearchWindowOnUrl(sessionId, url)` in `services/search.ts`; new `apps/desktop/src/components/ResearchLink.tsx`
  (`ResearchLink {sessionId?: number, href, className?, children?}`) used by `AiPopover.tsx`, `AiReviewTab.tsx`,
  `ResearchPanel.tsx`. `ExternalLink.tsx` stays (LabelCard and the ⌘-click path use `openExternal`).
- **Source link** settings key `research.source_link_key: String` (default `""` = none; `ResearchSettings`,
  `crates/research/src/config.rs`; `validate` refuses a non-string). Core pure `crates/core/src/mechanisms/source_link.rs`:
  `eligible(definition: &Definition) -> bool`, `page_address(url: &str) -> String`, `keep_link(core_type: CoreType,
  current: Option<&serde_json::Value>, url: &str) -> Result<Kept, NotEligible>`, `Kept {Write {value, outcome:
  Added|Replaced}, Already}`. Service `AttributesService::keep_link(item_id, key: &str, url: &str) ->
  Result<KeepLinkResult {outcome, stored: Option<Value>, previous: Option<String>}>` (`crates/core/src/services/attributes.rs`);
  error `Error::SourceLinkUnavailable` (code `source_link_unavailable`, added where the desktop maps codes,
  `apps/desktop/src-tauri/src/commands/items.rs`).
  Commands `search_source_field(session_id) -> Option<SourceFieldDto {key, label, kind: "list" | "single"}>` and
  `search_keep_link(session_id, url) -> KeepLinkDto {outcome: "added" | "replaced" | "already", stored:
  Option<AttributeValueDto>, previous: Option<String>}`; TS `sourceField`, `keepLink` in `services/search.ts`; the
  window's undo is the existing `search_put_back`. UI: `SearchWindow.tsx` (Keep link in the address bar; ask-once state),
  `ResearchSection.tsx` row "Source link field" (`ChoiceSelect`, id `source-link-field`).
- **Type map** `crates/integrations/src/commerce/shopify/type_map.rs` `to_core`: `"list.url" => CoreType::Tags`
  (SL5).

### 4.3 CR3 — form photos, mentions, evidence
- **Photo numbers** TS `apps/desktop/src/features/form/photoNumbers.ts` `photoNumbers(photos) -> Map<number, string>`;
  Rust `crates/core/src/mechanisms/photo_numbers.rs` `form_labels(photos: &[Photo]) -> Vec<(i64, String)>` (PN1).
- **Form** `features/form/MediaColumn.tsx` (badges, context menu), new `features/form/LargePhoto.tsx` (the large view),
  `FormDialog.tsx` (state of the large view; Esc).
- **Mentions** Rust new `crates/research/src/rules/mentions.rs`: `map_mentions(text: &str, table: &[(String, i64)]) ->
  String`, `legacy_step_text(text: &str, photo_ids: &[i64]) -> String`, `token(photo_id) -> String`; instruction
  sentence constant `MENTION_RULE`; `config::INSTRUCTIONS_VERSION` 3 → 4. `writer/note.rs` `Observation` + `photo_id:
  Option<i64>`. TS new `apps/desktop/src/components/photo/PhotoMention.tsx` (`MentionText {text, photos}`, `PhotoChip
  {photoId, photos}`) and `components/photo/PhotoPeek.tsx` (HoverCard with `ZoomablePhoto`); the form's photos reach
  them through new `features/form/FormPhotos.tsx` (`FormPhotosProvider`, `useFormPhotos()`).
- **Evidence** Rust `crates/core/src/domain/attribute.rs`: `AiEvidence {kind: EvidenceKind, photo_ids: Vec<i64>}`,
  `EvidenceKind {Photos, LabelPhoto, Listings, SelectedPage}` (serialized `photos`, `label_photo`, `listings`,
  `selected_page`); `Value` + `ai_evidence: Option<AiEvidence>`; `PriorReview` + `ai_evidence: Option<AiEvidence>`
  (`#[serde(default)]`). Column `attribute_values.ai_evidence TEXT` (JSON; added in `ensure_research_columns`). Research
  `crates/research/src/rules/evidence.rs` `evidence_of(…) -> Option<AiEvidence>` (EK2, core mechanism); `Decision` +
  `evidence: Option<AiEvidence>`; photo reads gain `photos` (EK1). DTO `AttributeValueDto` + `ai_evidence`. TS
  `features/form/EvidenceLine.tsx`.

### 4.4 Tests (stems; each Rust stem with its `mod` line)
- **CR1:** `crates/testkit/tests/suite/cr1_session_row.rs`, `cr1_batch_preview.rs`; `crates/research/tests/engine/cr1_spending.rs`;
  UI `apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx`,
  `features/sessions/__tests__/cr1_batch_publish.test.tsx`, `features/settings/__tests__/cr1_spending.test.tsx`,
  `features/form/__tests__/cr1_run_cost.test.tsx`; unit tests of `spending::report` inline (`spending.rs`).
- **CR2:** inline `#[cfg(test)]` rows in `search_window.rs` and `commands/search.rs` (`cr2_…`); `crates/core` inline in
  `mechanisms/source_link.rs`; `crates/testkit/tests/suite/cr2_source_link.rs`; inline in `type_map.rs`; UI
  `apps/desktop/src/components/zoom/__tests__/{cr2_core.test.ts, cr2_zoom.test.tsx}`,
  `features/form/__tests__/cr2_research_links.test.tsx`, `features/search/__tests__/{cr2_open_url.test.tsx,
  cr2_keep_link.test.tsx}`, `features/settings/__tests__/cr2_source_link_setting.test.tsx`.
- **CR3:** inline in `mechanisms/photo_numbers.rs`, `rules/mentions.rs`, `rules/evidence.rs`;
  `crates/research/tests/engine/{cr3_mentions.rs, cr3_evidence.rs}`; `crates/testkit/tests/suite/research/cr3_evidence_seam.rs`
  (listed in `research/mod.rs`); UI `features/form/__tests__/{cr3_core.test.ts, cr3_form_photos.test.tsx,
  cr3_mentions_ui.test.tsx, cr3_evidence_ui.test.tsx}`.
- **CR4 (v2):** `crates/research/tests/engine/{cr4_photo_numbers.rs, cr4_ledger.rs}`; inline in `spending.rs`;
  `crates/testkit/tests/suite/research/cr4_paid_cost.rs` (listed in `research/mod.rs`); UI
  `apps/desktop/src/features/settings/__tests__/cr4_deleted_session.test.tsx`.
- **CR5 (v3):** C++ `native/camera-sidecar/tests/test_liveview.cpp` (`cr5_c1…` cases); inline in
  `crates/integrations/src/phone/{client_stats.rs, link.rs}`; `crates/testkit/tests/suite/cr5_live_measurements.rs` (+
  its `mod` line); UI `apps/desktop/src/phone/__tests__/{cr5_client_stats.test.tsx, cr5_no_help_texts.test.tsx}`.
- **CR6 (v4):**
  - U1: rows `cr6_c1…`, `cr6_c3…`, `cr6_c4…` in `crates/testkit/tests/suite/lv2_current_shot.rs` (beside LV2·C7),
    and `cr6_c2a…` in `crates/testkit/tests/suite/lv5_current_shot.rs` (fixture4, the fake helper).
  - U2: UI `apps/desktop/src/phone/__tests__/cr6_loading_sweep.test.tsx`.
  - U3, C++: `native/camera-sidecar/tests/test_liveview.cpp` (`cr6_c7…` cases).
  - U3, Rust: inline in `crates/integrations/src/phone/{clock.rs, client_stats.rs}`, and
    `crates/testkit/tests/suite/cr6_live.rs` (+ its `mod` line).
  - U3, UI: `apps/desktop/src/phone/__tests__/{cr6_core.test.ts, cr6_live.test.tsx}`.
- **CR7 (v5):**
  - U1: UI `apps/desktop/src/phone/__tests__/cr7_simple_view.test.tsx`.
  - U2: UI `apps/desktop/src/phone/__tests__/cr7_basic_double_tap.test.tsx`.
  - U3, Rust: `crates/testkit/tests/suite/cr7_frame_position.rs` (+ its `mod` line); the inline rows of
    `crates/core/src/mechanisms/template.rs` stay (with `FramePosition::CENTRE`).
  - U3, UI: `apps/desktop/src/phone/__tests__/cr7_frame_position.test.tsx`,
    `apps/desktop/src/features/settings/__tests__/cr7_frame_position.test.tsx`.
- **CR8 (v6):**
  - U1: inline `#[cfg(test)]` rows `cr8_c1…`–`cr8_c7…` in `crates/core/src/mechanisms/property_rules.rs`.
  - U2: inline rows `cr8_c8…` in `crates/core/src/mechanisms/template.rs`; `crates/testkit/tests/suite/cr8_template_rules.rs`
    (+ its `mod` line).
  - U3: `crates/testkit/tests/suite/cr8_rules_in_session.rs` (+ its `mod` line); UI
    `apps/desktop/src/features/workspace/__tests__/cr8_rule_in_use.test.tsx`, `apps/desktop/src/phone/__tests__/cr8_rule_in_use.test.tsx`.
- **CR9 (v6):**
  - U1: `crates/testkit/tests/suite/cr9_rule_fields.rs` (+ its `mod` line); UI
    `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx`.
  - U2: UI `apps/desktop/src/features/settings/__tests__/cr9_rule_shots.test.tsx`.
  - U3: UI `apps/desktop/src/features/sessions/__tests__/cr9_new_session_properties.test.tsx`.
- **CR10 (v7):**
  - U1: inline rows `cr10_c1…` in `crates/core/src/mechanisms/template.rs`; `crates/testkit/tests/suite/cr10_set_orders.rs`
    (+ its `mod` line).
  - U2: UI `apps/desktop/src/features/settings/__tests__/cr10_set_bar.test.tsx`.
  - U3: UI `apps/desktop/src/features/settings/__tests__/{cr10_set_orders.test.tsx, cr10_zoom_then_drag.test.tsx}`; the
    `cr10_c15…` rows in `features/workspace/__tests__/cr8_rule_in_use.test.tsx`, `phone/__tests__/cr8_rule_in_use.test.tsx`
    and `features/sessions/__tests__/cr9_new_session_properties.test.tsx`.
- **CR11 (v7):**
  - U1: inline rows `cr11_c1…`–`cr11_c4…`, `cr11_c8…` in `crates/core/src/mechanisms/property_rules.rs`;
    `crates/testkit/tests/suite/cr11_all_fields.rs` (+ its `mod` line).
  - U2: UI `apps/desktop/src/features/settings/__tests__/cr11_picker.test.tsx`.
  - U3: `crates/testkit/tests/suite/cr11_comparisons.rs` (+ its `mod` line).
  - U4: UI `apps/desktop/src/features/settings/__tests__/cr11_compare.test.tsx`.
- **CR12 (v8):**
  - U1: `crates/testkit/tests/suite/cr12_sync.rs` (+ its `mod` line).
  - U2: UI `apps/desktop/src/phone/__tests__/cr12_sync.test.tsx`.
  - U3: C++ `native/camera-sidecar/tests/test_reach.cpp` (`cr12_c…` cases, in `camera_sidecar_tests`);
    `crates/testkit/tests/suite/cr12_fixes.rs` (+ its `mod` line).
  - U4: C++ `native/camera-sidecar/tests/test_liveview.cpp` (`cr12_c…` cases); `crates/testkit/tests/suite/cr12_freezes.rs`
    (+ its `mod` line); inline in `crates/integrations/src/phone/client_stats.rs`; UI
    `apps/desktop/src/phone/__tests__/cr12_freezes.test.tsx`.
  - U5: UI `apps/desktop/src/features/settings/__tests__/cr12_compare_results.test.tsx`.
- **CR13 (v8):**
  - U1: `crates/testkit/tests/suite/cr13_requests.rs` (+ its `mod` line).
  - U2: `crates/testkit/tests/suite/cr13_prediction_cases.rs` (+ its `mod` line); UI
    `apps/desktop/src/phone/__tests__/cr13_predict.test.ts`; the fixture `__tests__/fixtures/prediction_cases.json`.
  - U3: UI `apps/desktop/src/phone/__tests__/cr13_instant.test.tsx`.
- **CR14 (v8):**
  - U1: `crates/testkit/tests/suite/cr14_quick_picture.rs` (+ its `mod` line).
  - U2: UI `apps/desktop/src/features/workspace/__tests__/cr14_quick_picture.test.tsx`.
  - U3: UI `apps/desktop/src/phone/__tests__/cr14_quick_picture.test.tsx`.

### 4.5 CR4 — photo numbers, paid cost (v2, 2026-11-29)
- **Photo numbers** (research crate, `stages.rs`): `OBSERVE`, `CONDITION` texts of EK1A; request `photos` entries
  without `index`; `config::INSTRUCTIONS_VERSION` 4 → **5**; `adapters/openai/schema.rs`: read `photos` and
  `marking_photos` `[string]`, Condition note `photo` `string`, each with EK1A's `description`. No new public name.
- **Ledger** (research crate): table `research_call_costs` in its SP1 v2 shape (columns `id`, `call_id`, `run_id`,
  `session_id`, `deleted_session`, `source`, `stage`, `started_at`, `cost_micro_usd`); `source` values `research`,
  `writer`, `search_window` (the serialisation of `spending::Source`; one mapping `Source::of(trigger)` = SP3);
  backfill in `schema::ensure`; `store::record_call_cost(conn, call_id)` (same name, fills the new columns);
  `store::delete_call` detaches; today's spend reads the ledger (one store function, replacing `store::call_costs`).
  `spending::LedgerCall` gains `run_id: Option<i64>`, `session_id: Option<i64>`, `deleted_session: Option<i64>`,
  `source: Source`, `stage: Option<Stage>`; `report` reads ledger rows and sessions only (no runs);
  `SessionSpend.session_id: Option<i64>` (`None` = a deleted session, `name`/`sku` `""`).
- **Delete** (infra `crates/infra/src/sqlite/session_delete.rs`): detaches the session's ledger rows (SP2A) and its
  header comment says why the ledger is detached, not deleted.
- **Desktop:** `SessionSpendDto.session_id: Option<i64>` (TS `number | null`), bindings regenerated;
  `SpendingSection.tsx` shows a `null` id as the text "Deleted session".

### 4.6 CR5 — live measurements, no help texts (v3, 2026-11-29)
- **Sidecar** (`native/camera-sidecar/`): `LiveViewFrame.pull_us: int64_t` (`include/crlab/camera.hpp`; `pull_ms` stays);
  `class LiveStats` in `include/crlab/liveview.hpp` (header-only, beside `LivePacer`): `reset(uint32_t epoch, int64_t
  now_ms)`, `on_pull(PullKind kind, uint32_t sdk_error, int64_t pull_us, bool forwarded, uint32_t frame_no, size_t
  jpeg_bytes)`, `bool size_changed(uint16_t width, uint16_t height)`, `bool due(int64_t now_ms) const` (≥ 10 000 ms since
  the window start), `Fields window(int64_t now_ms, bool final)` (the LM1 window fields; restarts the window); a
  1-decimal number in `Fields` (`json_log.hpp/.cpp`; name delegated). Events: `liveview.stats` (fields LM1),
  `liveview.frame_size {epoch, width, height}`.
- **Integrations** `crates/integrations/src/phone/link.rs`: `pub trait LinkProbe: Send + Sync { fn sample(&self) ->
  LinkSample; fn interfaces(&self) -> Vec<Interface>; }`, `LinkSample {wifi: Option<WifiSample>, wired: Vec<String>}`,
  `WifiSample {interface: String, rssi_dbm: Option<i32>, noise_dbm: Option<i32>, tx_mbps: Option<f64>, channel:
  Option<u32>, band: Option<Band>, width_mhz: Option<u32>}`, `enum Band {Ghz2_4, Ghz5, Ghz6}`, `pub use
  psm_infra::net::Interface` (below), `pub struct SystemLink`
  (`psm_infra::wifi`, `psm_infra::net::interfaces`), `pub fn via(peer: IpAddr, interfaces: &[Interface]) -> String`,
  `pub fn link_line(sample: &LinkSample, camera: &str) -> String`. `crates/integrations/src/phone/client_stats.rs`:
  `ClientStats` (the LM6 fields), `Reconnect {code: u16, reason: String, down_ms: u64}`, `Net {kind: Option<String>,
  downlink_mbps: Option<f64>}`, `pub fn parse(text: &str) -> Result<ClientStats, Rejected>`, `pub fn line(viewer: ViewerId,
  pairing: i64, stats: &ClientStats) -> String`, `pub const CLIENT_STATS_MAX_BYTES: usize = 2048`. `PhoneTimings` +
  `report: Duration` (default 10 s). `PhoneConfig` + `link: Arc<dyn LinkProbe>`; `PhoneConfig::for_settings(settings,
  web_root, host, link)`.
- **Infra** `crates/infra/src/net.rs`: `pub struct Interface {name: String, ipv4: Ipv4Addr, netmask: Ipv4Addr,
  loopback: bool, ethernet: bool, running: bool}` and `pub fn interfaces() -> Vec<Interface>` (every interface that is up
  with an IPv4, in `getifaddrs` order; `ethernet` = its `AF_LINK` entry has `sdl_type == IFT_ETHER`); new
  `crates/infra/src/wifi.rs`: `pub struct WifiReading {interface: String, rssi: i64, noise: i64, transmit_rate: f64,
  channel: Option<(i64 /*number*/, i64 /*band code*/, i64 /*width code*/)>}` (CoreWLAN's raw values) and `pub fn
  wifi_reading() -> Option<WifiReading>` (macOS; `None` elsewhere); `SystemLink` maps it to `WifiSample` (LM3).
  `crates/infra/Cargo.toml` + `objc2 = "0.6"` (already in `Cargo.lock`).
- **Testkit** `crates/testkit/src/phone.rs`: `pub struct FakeLink` (a settable `LinkSample` and interface list),
  `TestPhone::start_with_link(a, timings, link)`; `TestPhone::start` timings gain `report`.
- **Phone** `apps/desktop/src/phone/stats.ts`: `export const REPORT_MS = 10_000`, `export class ClientStatsCollector`
  (`received()`, `drawn(drawMs, at)`, `hidden(at)`, `visible(at)`, `closed(code, reason, at)`, `opened(at)`,
  `report(at, connection) → ClientStatsMessage`), `export type ClientStatsMessage` (LM6). `LiveCanvas` gains a per-frame
  draw callback (`onFrameDrawn(drawMs)`).
- **No help texts** (U2): removed `hintText` (`state.ts`), `HOLD_HINT` (`PhotoDrawer.tsx`), `.ph-hint-row`,
  `.ph-photo-hint` (`phone.css`); the notice element `data-testid="camera-notice"` (`Stage.tsx`).
- **Log lines (never an address, SSID, BSSID, token or path):** `camera.event liveview.stats …` (LM1 fields),
  `camera.event liveview.frame_size epoch= width= height=`, `live.source start= link= frames_10s= repeats_10s=
  errors_10s= via=`, `live.link wifi= rssi= noise= tx_mbps= channel= band= width_mhz= wired= camera=`, `live.viewer
  viewer= pairing= sent_10s= skipped_10s= bytes_10s= send_ms_avg= send_ms_max= pings_10s= pongs_10s= ping_ms_avg=
  ping_ms_max= client_rejected_10s=`, `phone.viewer opened viewer= pairing= reason=open via=`, `phone.viewer closed
  viewer= pairing= reason= heard_ms_ago= life_ms= frames= bytes=`, `phone.client_stats viewer= pairing= window_ms= rx=
  drawn= gap_ms_avg= gap_ms_max= draw_ms_avg= draw_ms_max= hidden_ms= reconnects= closes= net= downlink_mbps=`. The
  demand line `live.viewer viewer= pairing= live= visible= sent_10s= skipped_10s=` is unchanged.

### 4.7 CR6 — the right shot, the loading sweep, the live picture (v4, 2026-11-29)
- **Core** (`crates/core/src/domain/camera.rs`):
  - `pub const LATE_REPORT_MS: i64 = 15_000;` (`FIFO_WINDOW_MS` stays 300 000).
  - `ExposureObserved` gains `requested_at: Option<i64>` (ms, the helper's clock; not stored).
- **Core ports and services:**
  - `crates/core/src/ports/store.rs`: `StoreTx::match_late_exposure(&mut self, exposure_id: i64, session_id:
    Option<i64>, from: i64, to: i64)`. It returns the binding plus the matched delivery's id and `completed_at` for the
    log (shape delegated).
  - **Removed:** `Store::match_late_exposure` and its SQLite implementation (no caller).
  - `CurrentShots::bind_exposure(store, events, exposure, requested_at: Option<i64>)`.
- **Integrations, camera:**
  - `crates/integrations/src/camera/sidecar/protocol.rs`: `SidecarEvent::CaptureExposed` gains
    `ms_since_capture_request: Option<i64>`.
  - `crates/integrations/src/camera/support/sony.rs`: `refresh_sidecar_copy(paths, bundled) -> Result<HelperCopy>`,
    with `pub struct HelperCopy {pub state: CopyState, pub bundle: String}` and
    `pub enum CopyState {Refreshed, Current, NotInstalled}`.
- **Integrations, phone:**
  - New `crates/integrations/src/phone/clock.rs`: `pub fn parse(text: &str) -> Option<i64>`, `pub fn reply(t: i64,
    mac_ms: i64) -> String`, and `pub const CLOCK_MAX_BYTES: usize = 128`.
  - `client_stats::ClientStats` gains `age_ms_avg: Option<f64>`, `age_ms_max: Option<f64>`.
- **Sidecar** (`native/camera-sidecar/`):
  - `Fields stats_event_fields(uint32_t epoch, const LivePacer& pacer, double fps, const Fields& window)`, inline in
    `include/crlab/liveview.hpp`.
  - Compile definition `CRLAB_BUILD_ID` (CMake cache string, default `"unknown"`), set by `tools/sidecar/build.sh`.
- **Phone:**
  - `apps/desktop/src/phone/playout.ts`:
    - `export const PLAYOUT_DELAY_MS = 150`, `export const PLAYOUT_WINDOW_MS = 2_000`.
    - `export class Playout`, with `push(frame: Frame, now: number): void`, `take(now: number): Frame | null`,
      `nextDue(): number | null` and `reset(): void`.
  - `apps/desktop/src/phone/clock.ts`: `export class ClockSync` (`request(now) → {type: 'clock', t}`,
    `reply(t, macMs, now)`, `offset(): number | null`).
  - `socket.ts`: `export const PROBE_MS = 3_000`.
  - `ClientStatsMessage` gains `age_ms_avg: number | null`, `age_ms_max: number | null`.
  - `LiveCanvas` `onFrameDrawn(drawMs, capturedAtMs)`.
  - The stale close is code `4000`, reason `"stale"`.
- **CSS:** `.ph-photo-wait` and `.ph-photo-wait::before` (SW3); no new class.
- **Log lines (never an address, token or path):**
  - `ledger.late_match exposure= delivery= age_ms=` (target `psm::camera`).
  - `camera.helper_copy state=<refreshed|current|not_installed|test|no_bundle|failed> bundle=<12 hex|->`.
  - `camera.event sdk.init … build=<id>`.
  - `phone.client_stats …` gains `age_ms_avg= age_ms_max=` at its end.
  - `camera.event liveview.stats …` now carries every LM1 field (LM1a).

### 4.8 CR7 — simplified view, basic double-tap, frame position (v5, 2026-11-29)
- **Phone, simplified view** (`apps/desktop/src/phone/`):
  - `state.ts`: `export const SIMPLE_VIEW_KEY = 'psm.phone.simpleView'` (values `"on"` / `"off"`),
    `readSimpleView(): boolean`, `writeSimpleView(on: boolean): void`.
  - `PhoneApp.tsx` state `simpleView`.
  - `Stage` prop `simple: boolean`; `Preview` prop `simple: boolean`.
  - `ItemDrawer` props `simpleView: boolean`, `onSimpleView(on: boolean)`. Its row: caption id `ph-simple-view`, group
    `data-testid="simple-view-row"` with the buttons "Off" / "On" (`aria-pressed`).
  - `OverlayBar` `label: 'TEMPLATE' | 'PHOTO' | null` (`null` → the text `"<n>%"`).
- **Phone, basic double-tap:** no new name. `Stage.tsx` `up` applies `isDoubleTap` locked or not, and `HAPTIC.unlock`
  is the basic's haptic.
- **Core** (`crates/core/src/domain/template.rs`):
  - `pub struct FramePosition { pub x: u8, pub y: u8 }`, with `FramePosition::CENTRE` = `{50, 50}` = `Default`.
  - `Presets` + `#[serde(default)] frame_position: FramePosition`.
  - `PlaceRow` + `pending_frame_position: Option<FramePosition>`.
- **Core mechanism and ports:**
  - `mechanisms/template.rs` `zoomed(rect: Rect, zoom: u8, at: FramePosition) -> Rect` (was two arguments).
  - `ports/store.rs` `StoreTx::template_frame_unknown(…, zoom: Option<u8>, position: Option<FramePosition>, at)`.
  - `services/phone_view.rs` `PhoneShot` + `frame_position: FramePosition` (JSON `{"x": n, "y": n}`).
- **Infra:**
  - `crates/infra/src/sqlite/ensure.rs` `pub fn ensure_template_columns(conn: &Connection) -> rusqlite::Result<()>`.
    It adds `template_containers.frame_x INTEGER`, `template_containers.frame_y INTEGER`,
    `photo_places.pending_frame_x INTEGER` and `photo_places.pending_frame_y INTEGER` when absent.
  - It is called in `store.rs` after `ensure_live_columns`.
- **Desktop** (`apps/desktop/src-tauri/src/commands/templates.rs`): `FramePositionDto {x: u8, y: u8}`; `PresetsDto` and
  `PresetsInput` + `frame_position: FramePositionDto`; `bindings.ts` regenerated.
- **Mac TS:**
  - `services/templates.ts` `Presets` + `frame_position: {x: number; y: number}`.
  - `features/settings/PresetPreview.tsx` `zoomedRect(rect, zoom, at)`, `presetRect(presets, frame)` (uses
    `frame_position`), and the `PresetPreview` prop `onPosition?(p)`.
- **Phone TS:**
  - `api.ts` `PhoneShot.frame_position: {x: number; y: number}`.
  - `geometry.ts` `export const CENTRE = {x: 50, y: 50}`, `export function cropOrigin(p: {x: number; y: number}): string`
    (`"<x>% <y>%"`), `tapToFrame(local, viewport, frame, zoom, position = CENTRE)`.
  - `TemplateLayer` and `LiveCanvas` prop `origin: string`.
- **Error:** none new. `InvalidValue("preset is out of range")` also covers a position above 100.

### 4.9 CR8 — property rules: mechanism, storage, effective template, applying it (v6, 2026-11-30)
- **Core domain, the shared mechanism** (new `crates/core/src/domain/property_rule.rs`):
  - `pub enum TestKind { AnyOf, Yes, No, Is, AtLeast, AtMost, Between }`, serde `snake_case` (`any_of`, `yes`, `no`,
    `is`, `at_least`, `at_most`, `between`).
  - `pub struct Condition { pub integration: String, pub key: String, pub kind: CoreType, pub test: TestKind, pub values:
    Vec<String>, pub unit: Option<String> }`.
  - `pub struct Field { pub definition: Definition, pub value: Option<serde_json::Value> }`;
    `pub type Properties = BTreeMap<String, Field>` (key → field).
  - `pub enum ConditionState { Ready, Incomplete, Unavailable }`, serde `snake_case`.
- **Core mechanism** (new `crates/core/src/mechanisms/property_rules.rs`): `comparable(kind: CoreType) -> bool`,
  `fits(kind: CoreType, test: TestKind) -> bool`, `state(c: &Condition, p: &Properties) -> ConditionState`, `holds(c,
  p) -> bool`, `matches(conditions: &[Condition], p) -> bool`, `choose(candidates: &[&[Condition]], p) ->
  Option<usize>`, `condition_text(c, field: Option<&Field>) -> Option<String>`, `rule_text(conditions, p) -> String`.
  `sameness.rs` `decimal` and `factor` become `pub(crate)` (reused, unchanged).
- **Core service, properties** (new `crates/core/src/services/property_rules.rs`): `pub fn properties(tx: &dyn StoreTx,
  item_id: i64, integrations: &[&str]) -> Result<Properties>`; `pub fn rule_fields(tx: &dyn StoreTx, item_type: &str,
  integration: Option<&str>) -> Result<Vec<Definition>>`. `attributes.rs`: `pub(crate) fn form_fields(tx, item_type,
  integration) -> Result<Vec<Definition>>`.
- **Core domain, rules on a template** (`crates/core/src/domain/template.rs`):
  - `pub struct ShotChange { pub container_id: i64, pub left_out: bool, pub split: Option<bool>, pub shape:
    Option<Option<Shape>>, pub zoom: Option<u8>, pub frame_position: Option<FramePosition> }`.
  - `pub struct AddedShot { pub id: i64, pub example_file: Option<String>, pub example_path: Option<String>, pub name:
    Option<String>, pub description: Option<String>, pub presets: Presets, pub final_after: Option<i64>, pub final_rank:
    i64, pub shoot_after: Option<i64>, pub shoot_rank: i64 }`.
  - `pub struct Rule { pub id: i64, pub template_id: i64, pub position: i64, pub name: Option<String>, pub auto_name:
    String, pub conditions: Vec<Condition>, pub changes: Vec<ShotChange>, pub added: Vec<AddedShot> }`.
  - `pub struct RuleInUse { pub id: i64, pub name: String }`; `Template` + `#[serde(default)] pub rule:
    Option<RuleInUse>` (`None` for a type template).
  - `pub struct SessionRule { pub session_id: i64, pub rule_id: Option<i64>, pub slots: Vec<(i64, i64)> }`
    (`(final_no, container_id)` of the effective template the slots were written with).
  - `pub enum ShotMark { Template, Changed, Added, LeftOut }`, serde `snake_case`.
  - `pub struct RuleShotView { pub container: Container, pub mark: ShotMark, pub final_index: i64, pub shoot_index: i64 }`.
  - `pub struct ConditionView { pub condition: Condition, pub label: String, pub state: ConditionState, pub
    stale_values: Vec<String> }`.
  - `pub struct RuleView { pub id: i64, pub position: i64, pub name: Option<String>, pub display_name: String, pub
    sentence: String, pub usable: bool, pub conditions: Vec<ConditionView>, pub shots: Vec<RuleShotView> }`.
  - `pub enum OrderKind { Final, Shooting }`.
  - `TemplateView` + `rule_name: Option<String>`, `item_type: String`.
- **Core mechanism** (`mechanisms/template.rs`): `pub const RULE_SHOT_ID_BASE: i64 = 1 << 40;` and `pub fn
  effective(base: &Template, rule: Option<&Rule>) -> Template`.
- **Core service** (new `crates/core/src/services/template_rules.rs`): `pub struct TemplateRulesService<'a>`, `new(store:
  &'a dyn Store, clock: &'a dyn Clock, imaging: &'a dyn Imaging, folder: PathBuf, integration: Option<&'a str>)`.
  Methods returning `Result<Vec<RuleView>>` (the template's rules in list order): `rules(template_id)`,
  `rule_add(template_id)`, `rule_delete(rule_id)`, `rules_reorder(template_id, ids: &[i64])`, `rule_name_set(rule_id,
  name: &str)`, `rule_conditions_set(rule_id, conditions: Vec<ConditionInput>)`, `rule_shot_set(rule_id, container_id,
  change: ShotChangeInput)`, `rule_shot_add(rule_id, source: Option<&Path>)`, `rule_shot_remove(shot_id)`,
  `rule_shot_example_set(shot_id, source: &Path)`, `rule_shot_presets_set(shot_id, presets: Presets)`,
  `rule_shot_label_set(shot_id, name: &str, description: &str)`, `rule_shots_order_set(rule_id, order: OrderKind, ids:
  &[i64])`; and `rule_fields(item_type) -> Result<Vec<Definition>>`. Inputs: `pub struct ConditionInput { pub key:
  String, pub test: TestKind, pub values: Vec<String>, pub unit: Option<String> }`, `pub struct ShotChangeInput { pub
  left_out: bool, pub presets: Presets }`. Crate-internal: `pub(crate) fn settle(tx: &mut dyn StoreTx, session_id: i64)
  -> Result<Option<Template>>`; `current_shot::template_of(tx: &mut dyn StoreTx, session_id)` calls it;
  `template_placement::main_positions` becomes `pub(crate)`.
- **Ports** (`ports/store.rs`, StoreTx): `template_rules(&self, template_id) -> Result<Vec<Rule>>`,
  `template_rule_insert(&mut self, template_id, at) -> Result<i64>`, `template_rule_save(&mut self, rule: &Rule, at) ->
  Result<()>`, `template_rule_shot_insert(&mut self, rule_id) -> Result<i64>`, `template_rule_delete(&mut self, rule_id)
  -> Result<()>`, `session_rule(&self, session_id) -> Result<Option<SessionRule>>`, `session_rule_put(&mut self, row:
  &SessionRule) -> Result<()>`. Exact shapes may differ (CR8 plan, Delegated choices) as long as ET1's tables are the
  storage and each service call is one transaction.
- **Infra:** `crates/infra/src/sqlite/ensure.rs` `pub fn ensure_template_rule_tables(conn: &Connection) ->
  rusqlite::Result<()>` (ET1, ET3), called in `store.rs` after `ensure_template_columns`; `store.rs`
  `template_container_remove` and `template_delete` clean rules (ET4); `session_delete.rs` deletes the session's
  `session_template_rules` row.
- **Tables** (ET1; exact):
  - `template_rules (id INTEGER PRIMARY KEY AUTOINCREMENT, template_id INTEGER NOT NULL, position INTEGER NOT NULL,
    name TEXT, auto_name TEXT NOT NULL DEFAULT '', created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL)`;
  - `template_rule_conditions (id INTEGER PRIMARY KEY, rule_id INTEGER NOT NULL, position INTEGER NOT NULL, integration
    TEXT NOT NULL, key TEXT NOT NULL, kind TEXT NOT NULL, test TEXT NOT NULL, rule_values TEXT NOT NULL DEFAULT '[]',
    unit TEXT)`;
  - `template_rule_changes (rule_id INTEGER NOT NULL, container_id INTEGER NOT NULL, left_out INTEGER NOT NULL DEFAULT
    0, split INTEGER, shape TEXT, zoom INTEGER, frame_x INTEGER, frame_y INTEGER, PRIMARY KEY (rule_id, container_id))`;
  - `template_rule_shots (id INTEGER PRIMARY KEY AUTOINCREMENT, rule_id INTEGER NOT NULL, example_file TEXT, name TEXT,
    description TEXT, split INTEGER NOT NULL DEFAULT 0, shape TEXT, zoom INTEGER NOT NULL DEFAULT 0, frame_x INTEGER,
    frame_y INTEGER, final_after INTEGER, final_rank INTEGER NOT NULL DEFAULT 0, shoot_after INTEGER, shoot_rank INTEGER
    NOT NULL DEFAULT 0)`;
  - `session_template_rules (session_id INTEGER PRIMARY KEY, rule_id INTEGER, slots TEXT NOT NULL)`.
- **Phone view** (`services/phone_view.rs`): `PhoneSession.rule: Option<String>` (JSON `rule`, the rule's display name;
  `null` = the type's template or untemplated); `PhoneItem.item_type: String` (`""` for Unassigned).
- **Desktop** (`commands/templates.rs`): `TemplateViewDto` + `rule_name: Option<String>`, `item_type: String`;
  `bindings.ts` regenerated.
- **Mac TS:** `features/workspace/TemplateInfoDialog.tsx` line `data-testid="template-rule"`.
- **Phone TS:** `api.ts` `PhoneSession.rule: string | null`, `PhoneSession.item.item_type: string`; `state.ts`
  `itemRows` gains `{label: 'Template', value}` for a templated session.
- **Log line** (target `psm::templates`): `template.rule session=<id> rule=<id>|none reason=first|changed`.
- **Errors:** `Error::InvalidValue` with RE1's messages; `Error::NotFound("rule")`, `NotFound("rule shot")`,
  `NotFound("container")`. No new error code.

### 4.10 CR9 — the rule editor and the session-creation properties (v6, 2026-11-30)
- **Core:** `TemplateRulesService::rule_keys(item_type: &str) -> Result<Vec<String>>` (RE2).
- **Commands** (`apps/desktop/src-tauri/src/commands/templates.rs`, registered in `specta_builder()`), each returning
  `Vec<RuleDto>` (the template's rules) unless stated: `template_rules_list(template_id)`, `template_rule_add(template_id)`,
  `template_rule_delete(rule_id)`, `template_rules_reorder(template_id, ids)`, `template_rule_name_set(rule_id, name)`,
  `template_rule_conditions_set(rule_id, conditions: Vec<ConditionInputDto>)`, `template_rule_shot_set(rule_id,
  container_id, change: ShotChangeInputDto)`, `template_rule_shot_add(rule_id, source: Option<String>)`,
  `template_rule_shot_remove(shot_id)`, `template_rule_shot_example_set(shot_id, source: String)`,
  `template_rule_shot_presets_set(shot_id, presets: PresetsInput)`, `template_rule_shot_label_set(shot_id, name,
  description)`, `template_rule_shots_order_set(rule_id, shooting: bool, ids)`; `template_rule_fields(item_type) ->
  Vec<RuleFieldDto>`; `template_rule_keys(item_type) -> Vec<String>`. Ids are `CommandId`/`specta_typescript::Number`
  as the existing template commands.
- **DTOs:** `RuleDto {id, position, name: Option<String>, display_name, sentence, usable, conditions:
  Vec<RuleConditionDto>, shots: Vec<RuleShotDto>}`; `RuleConditionDto {key, label, kind, test, values, unit:
  Option<String>, state, stale_values}` (`kind` = `CoreType::as_str`, `test` and `state` their serde names);
  `RuleShotDto {container: ContainerDto, mark, final_index, shoot_index}`; `RuleFieldDto {key, label, kind, choices,
  units: Vec<RuleUnitDto>}`, `RuleUnitDto {code, short}` (`short` = the neutral name from `unit_names`, else the code);
  `ConditionInputDto {key, test, values, unit}`; `ShotChangeInputDto {left_out, split, shape, zoom, frame_position:
  FramePositionDto}`.
- **TS wrappers** (new `apps/desktop/src/services/templateRules.ts`; the camelCase of each command): `templateRulesList`,
  `templateRuleAdd`, `templateRuleDelete`, `templateRulesReorder`, `templateRuleNameSet`, `templateRuleConditionsSet`,
  `templateRuleShotSet(ruleId, containerId, change: {left_out: boolean} & Presets)`, `templateRuleShotAdd`,
  `templateRuleShotRemove`, `templateRuleShotExampleSet`, `templateRuleShotPresetsSet`, `templateRuleShotLabelSet`,
  `templateRuleShotsOrderSet(ruleId, shooting, ids)`, `templateRuleFields`, `templateRuleKeys`; types `Rule`,
  `RuleCondition`, `RuleShot`, `RuleField`.
- **Mac UI:** new `features/settings/RulesList.tsx` (`RulesList`), `features/settings/RuleConditions.tsx`
  (`RuleConditions`); `TemplatesSection.tsx` holds `selectedRule`; `TemplateCard` + prop `mark?: 'changed' | 'added' |
  'left_out'` (`data-mark`). New `features/sessions/SessionProperties.tsx` (`SessionProperties`), used by
  `NewSessionDialog.tsx`.
- **Accessible names** (exact, used by tests): "Name of rule <n>", "Drag rule <display name>", "Delete rule <display
  name>", "Property of condition <k>", "Condition <k>", "Value of condition <k>", "From", "To", "Remove condition <k>",
  "Leave out <title>", "Bring back <title>"; buttons "+ Rule", "+ condition", "Keep", "Delete", "Bring back", "Add shot",
  "Add without a photo", "Back to the template", "Open session". (v7: CR10 replaces the Rules list's names with §4.11's.)

### 4.11 CR10 — sets, the set bar, order per set (v7, 2026-11-30)
- **Core domain** (`domain/template.rs`): `Rule` + `#[serde(default)] pub final_order: Option<Vec<i64>>`, `#[serde(default)]
  pub shoot_order: Option<Vec<i64>>` (ET6); `RuleView` + `pub own_final: bool`, `pub own_shooting: bool`.
- **Core mechanism** (`mechanisms/template.rs`): `sequences` honours the own lists (ET6); `effective` unchanged otherwise.
  `mechanisms/property_rules.rs::rule_text` → "New set" with no ready condition (PR6 v7).
- **Core service** (`services/template_rules.rs`): `TemplateRulesService::rule_order_reset(&self, rule_id: i64, order:
  OrderKind) -> Result<Vec<RuleView>>`; `rule_shots_order_set` per RE1 (v7); `settle` queues its log line (RU5 v7).
- **Ports** (`ports/store.rs`, StoreTx): `fn after_commit(&mut self, run: Box<dyn FnOnce() + Send>)`.
- **Infra:** `ensure.rs::ensure_template_rule_tables` adds `template_rules.final_order TEXT` and
  `template_rules.shoot_order TEXT` when missing; `store.rs` reads/writes them (`template_rules_read`,
  `template_rule_save`), `template_rule_insert` writes auto name `'New set'`, `template_rules_forget_container` removes the
  container id from both lists (ET4 v7), `SqliteTx` holds the after-commit queue and `SqliteStore::transaction` runs it
  after `commit()` succeeds.
- **Command** (`commands/templates.rs`): `template_rule_order_reset(rule_id, shooting: bool) -> Vec<RuleDto>`; `RuleDto` +
  `own_final: bool`, `own_shooting: bool`; bindings regenerated. **TS:** `templateRuleOrderReset(ruleId, shooting)` in
  `services/templateRules.ts`.
- **Mac UI:** new `features/settings/SetBar.tsx` (`SetBar`); `features/settings/RulesList.tsx` removed; `TemplatesSection.tsx`
  holds the open set (`null` = the Original), `.template-cards[data-set-frame]`, the line `data-testid="set-line"`;
  CSS `.set-bar`, `.set-line`, `.template-cards[data-set-frame]` (`styles/globals.css`, existing tokens). The set list's
  `DndContext id="template-sets"`.
- **Accessible names** (exact, used by tests): "Previous set", "Next set", "Choose set", list `aria-label="Sets"`, a row
  button = the set's name ("Original" first), "Drag set <name>", "+ Set", "Name of set", "Delete set <name>", "Keep",
  "Delete", "Show the Original" (the line's "Original" button), "Delete shot <title>" (+ confirmation button "Delete
  shot"), "Leave out <title> in this set", "Bring back <title>", "Drag <title>", "Use the Original's order".
- **Wording:** `features/workspace/TemplateInfoDialog.tsx` (`template-rule`), `phone/state.ts` `itemRows` (label "Set"),
  `features/sessions/SessionProperties.tsx` (hint): texts in §6 (v7). The log line keeps its name `template.rule`.

### 4.12 CR11 — all fields, the comparison (v7, 2026-11-30)
- **Core mechanism** (`mechanisms/property_rules.rs`): `comparable`, `fits`, `holds`, `state`, `condition_text` per PR (v7);
  `pub fn number_text(text: &str) -> Option<String>` (trimmed; one `,` read as `.`; then `canonical_decimal`).
- **Core service** (`services/property_rules.rs`): `properties` reads `product.title` from the item (PR2 v7); `rule_fields`
  = every form field but `media_list`. `services/template_rules.rs::condition_of` per RE1 (v7).
- **Core domain** (`domain/template.rs`): `pub struct CardRef { pub template_id: i64, pub rule_id: Option<i64>, pub
  container_id: i64 }`; `pub struct ComparisonView { pub card: CardRef, pub other: CardRef, pub other_item_type: String,
  pub other_set_name: String, pub other_shot: Container }`.
- **Core service** (new `services/template_comparisons.rs`): `pub struct TemplateComparisonsService<'a>`, `new(store: &'a dyn
  Store, clock: &'a dyn Clock, folder: PathBuf)`; `comparisons(template_id)`, `comparison_set(card: CardRef, other:
  CardRef)`, `comparison_remove(card: CardRef)`, each `-> Result<Vec<ComparisonView>>` (the template's comparisons).
- **Ports** (StoreTx; exact shapes delegated): read the template's comparison rows, put one, delete one.
- **Infra:** table `template_comparisons` (CP1) in `ensure_template_rule_tables`; CP3's deletions in `template_delete`,
  `template_rule_rows_delete`, `template_container_remove` (`template_rules_forget_container`) and `template_rule_save`
  (added shots it drops).
- **Commands** (`commands/templates.rs`): `template_comparisons_list(template_id)`, `template_comparison_set(template_id,
  rule_id: Option<CommandId>, container_id, other_template_id, other_rule_id: Option<CommandId>, other_container_id)`,
  `template_comparison_remove(template_id, rule_id: Option<CommandId>, container_id)`, each `-> Vec<ComparisonDto>`;
  `ComparisonDto {rule_id: Option<Number>, container_id, other_template_id, other_item_type, other_rule_id:
  Option<Number>, other_set_name, other_shot: ContainerDto}`.
- **TS** (new `services/templateComparisons.ts`): `templateComparisonsList(templateId)`, `templateComparisonSet(templateId,
  ruleId: number | null, containerId, otherTemplateId, otherRuleId: number | null, otherContainerId)`,
  `templateComparisonRemove(templateId, ruleId: number | null, containerId)`; type `Comparison`.
- **Mac UI:** `RuleConditions.tsx` per RE3 (v7); new `features/settings/ComparePicker.tsx` (`ComparePicker`);
  `TemplateCard` + `comparison?: Comparison`, `onCompare`, `onUncompare`; `data-comparing` on the card; test ids
  `compare-own`, `compare-other`, `compare-caption`; `TemplateExample` for the thumbnails.
- **Accessible names:** "Compare <title>", dialog title "Compare with another shot", type buttons by item type, set
  buttons "Original" / the set's name, shot thumbnails "<final_no> · <title>", "Back", "Remove comparison"; picker ticks
  "Yes" / "No"; chips' "Remove <value>".

### 4.13 CR12 — fewer trips, the day's fixes, compare previews (v8, 2026-11-30)
- **Phone server** (`crates/integrations/src/phone/`): `ws.rs` `Feed::new(seed: u64)` and `pub(crate) fn rev(&self) -> u64`
  (SY1); `PhoneServer` seeds it from its clock at creation. `wire.rs`: `pub const SEEN_WRITE_MS: i64 = 60_000`; `pub fn
  etag(len: u64, modified_ms: i64) -> String`; `pub enum CacheRule { Immutable, Revalidate, Day, NoStore }` and `pub fn
  cache_control(rule) -> &'static str` (SY4's four strings). `routes.rs`: the answers of SY2 (one helper that reads `rev`
  then `phone_view`; name delegated); `phone.request … ms=`.
- **Core** (`services/phone_view.rs`): `PhoneShot` + `pub example_version: Option<String>`; one `metadata` per image
  (SY6). **Store:** `phone_pairing_seen` writes per SY5 (signature unchanged).
- **Phone** (`apps/desktop/src/phone/`): new `sync.ts` (`SessionSync`, SY3); `api.ts` `PhoneSessionView` + `rev?: number`,
  `ActionAnswer = { rev?: number; session?: PhoneSession | null }` (the action wrappers return it), `PhoneShot` +
  `example_version?: string | null`, `exampleUrl(token, container_id, version?)`; `socket.ts` `ServerMessage` `session`
  carries `rev` (already sent).
- **Sidecar** (`native/camera-sidecar/`): new `include/crlab/reach.hpp` + `src/reach.cpp`: `enum class Reach { Reachable,
  Unreachable }`, `Reach reach(const std::string& ip, uint16_t port, int timeout_ms)`, `Reach reach_outcome(int err)`,
  `constexpr int kReachTimeoutMs = 3000`, `constexpr uint16_t kSshPort = 22, kPtpIpPort = 15740`;
  `SdkCameraAdapter::set_reach(std::function<Reach(const std::string&, uint16_t, int)>)` (default `reach`); event
  `connect.unreachable {transport, port, duration_ms}`. `LiveStats::on_pull` + `int64_t at_ms`; `liveview.stats` +
  `new_gap_ms_max`, `new_gaps_400`. CMake: `src/reach.cpp` in the CLI sources and `camera_sidecar_tests`; new
  `tests/test_reach.cpp` in `camera_sidecar_tests`.
- **Sessions** (new `crates/integrations/src/session_switch.rs`): `pub fn open(h: &AppHandles, session_id: i64) ->
  Result<()>`, `pub fn leave(h: &AppHandles) -> Result<()>` (DF2); `commands/sessions.rs` `session_activate` /
  `session_deactivate` call them. Testkit: `TestApp::handles(&self) -> AppHandles` if missing.
- **Retention** (DF3): `retention::Verification` + `ProductGone`, `Missing(MissingImages {not_uploaded: u32, no_media_id:
  u32, not_on_shop: u32})` (replacing `Missing(n)`); `item_retention` + `blocked_reason`, `blocked_seq` (`ensure.rs`);
  `ItemRetention` (`ports/store.rs:556`) + `blocked: Option<(RetentionBlock, i64)>`, `enum RetentionBlock { ProductGone,
  ImagesMissing }`; store
  write `item_retention_block(item_id, Option<(RetentionBlock, i64)>)` (exact port shape delegated).
- **Arrival** (DF5): `ArrivalService::observe` asks the store for a done delivery by `final_path` with its size (existing
  `delivery_for_path` extended or a sibling; delegated).
- **Live measurements** (DF4): `live.source … gap_ms_max= gaps_400=`; `live.viewer … gap_ms_max= gaps_400=`;
  `client_stats.rs` `ClientStats` + `rx_gap_ms_max: Option<f64>`, `rx_gaps_400: Option<u32>`, `gaps_400: Option<u32>`;
  `stats.ts` `ClientStatsMessage` + the same optional keys.
- **Mac UI** (CP5a): `PresetPreview` + `result?: boolean` (default `true`); new export `PresetResult` (the "Result" block);
  `TemplateCardBody`'s comparison renders `compare-results` (`aria-label="Results"`); CSS `.template-compare-results`
  (`styles/globals.css`, existing tokens).
- **Log lines:** `phone.request route= status= pairing= ms=`; `connect.unreachable transport=wifi port= duration_ms=`
  (through `camera.event`); `storage.not_cleared item= reason=product_gone`, `storage.not_cleared item=
  reason=images_missing missing= not_uploaded= no_media_id= not_on_shop=`; the DF4 fields.

### 4.14 CR13 — instant actions (v8, 2026-11-30)
- **Phone server:** `wire.rs` `pub const REQUEST_HEADER: &str = "x-psm-request"`, `pub fn request_id(value: &str) ->
  Result<String>` (RQ1); new `crates/integrations/src/phone/requests.rs`: `pub(crate) struct RecentRequests` (per pairing:
  the lock of RQ3 and the memory of RQ2), `pub const REQUEST_MEMORY_COUNT: usize = 64`, `pub const REQUEST_MEMORY_MS: i64
  = 600_000`; `Hello` + `boot: String` (RQ4); `phone.request … request= repeat=` (RQ5); PH5 `capture` + `rev` (SY2).
- **Phone:** new `predict.ts` (`predict`, `taken`, `nextUntaken`, `settleCurrent`, `shownOf`, `type PendingAction`,
  `type PhoneAction`); `state.ts` `PhoneState` + `mac`, `pending` (and `view` derived, PL1), actions `pending-add`,
  `pending-sent`, `pending-answered`, `pending-drop`; `nextStep` uses `taken`; `TEXT` + the §6 v8 notices; `api.ts` every
  action wrapper takes the request id and sends `X-PSM-Request`; `Hello` + `boot`. PH9.5a's `Chain` goes from
  `PhoneApp.tsx`.
- **Fixture file:** `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (PL3), written by the suite with
  `PSM_WRITE_CASES=1`.

### 4.15 CR14 — the quick picture (v8, 2026-11-30)
- **Core:** `domain/camera.rs` `pub const QUICK_MAX_AGE_MS: i64 = 2_000`, `pub const QUICK_KEEP_MS: i64 = 86_400_000`;
  new `services/quick_pictures.rs` (`QuickPictures`, given the quick folder as a `PathBuf` by the caller: `keep(exposure_id,
  frame)`, `for_photo(photo_id)`,
  `for_exposure(exposure_id)`, `sweep(now)`, `drop_for_photo(photo_id)`); `LedgerService` + `live: Option<Arc<LiveViewHub>>`
  and the quick folder (constructed in `camera/runtime.rs`, both literals); `phone_view.rs` `PhoneShot` + `quick:
  Option<QuickRef>`, `PhoneSession` + `incoming_quick: IncomingQuick {extras, condition}`, `PhoneImage` + `quick: bool`,
  `pub struct QuickRef { exposure_id: i64, v: String }`; `domain/template.rs` `TemplateView` + `incoming:
  Vec<IncomingShot>`, `pub struct IncomingShot { exposure_id: i64, container_id: Option<i64>, quick_preview_path:
  Option<String> }`.
- **Ports/infra:** table `quick_pictures` (QP2) in new `ensure.rs::ensure_quick_pictures`; store reads/writes (shapes
  delegated); `AppPaths` + the `quick` folder.
- **Phone server:** route `GET /api/phone/v1/exposures/{id}/quick`.
- **Desktop:** `PhotoResponse` + `quick_preview_path: Option<String>` (as `upload_state` was added); `TemplateViewDto` +
  `incoming`; bindings regenerated.
- **Mac UI:** `Thumb`, `StageImage`, `ContainerGrid`, `PhotoGrid` show the quick picture; `.photo-wait`,
  `.photo-wait[data-over]` (`features/workspace/workspace.css`, existing tokens).
- **Phone:** `LiveCanvasHandle` + `lastFrame(): { jpeg: Blob; at: number } | null`; `QUICK_LOCAL_MS = 1000`
  (`gestures.ts` or `state.ts`, delegated); `api.ts` `quickUrl(token, ref)`, `PhoneImage` + `quick?: boolean`, `PhoneShot`
  + `quick?: QuickRef | null`, `PhoneSession` + `incoming_quick?`; `.ph-photo-wait[data-over]` (`phone.css`).
- **Log lines:** `quick.kept exposure= seq= age_ms= bytes=`, `quick.none exposure= reason=no_live|stale`, `quick.dropped
  exposure= reason=preview|never_came|expired`.

### 4.16 CR15 — the shutter first (v9, 2026-12-01)
- **Desktop:** `apps/desktop/src-tauri/src/lib.rs` `fn asset_scope_dirs(paths: &AppPaths) -> Vec<PathBuf>` (previews,
  templates, quick); the setup allows each.
- **Core:** `domain/camera.rs` `pub const FOCUS_FRESH_MS: i64 = 10_000`; `CurrentShots` named shots (SF3; the method
  names delegated).
- **Phone server:** the capture body `CaptureBody {session_id, shot: Option<NamedShot {container_id: Option<i64>}>,
  tapped_at: Option<i64>, wait_ms: Option<i64>}`; `PhoneServer::hold_turn(&self, token) -> guard` (tests, diagnostics);
  new `phone/view_cache.rs` `ViewCache`, `pub const VIEW_CACHE_MS: i64 = 2_000`.
- **Phone:** `api.ts` `capture(token, session_id, shot, tapped_at, wait_ms, requestId)`; the capture lane in
  `PhoneApp.tsx` (SF6).
- **Log lines:** `capture.request capture= af=<0|1> focus_age_ms=<n|->`; `capture.tap capture= request= tap_to_mac_ms=
  phone_wait_ms=`; `phone.view session= rev= ms= current_ms= build_ms= files_ms= photos=`; `phone.request … view=built|
  cached|-`.
- **Test stems:** `cr15_shutter_first` (suite), `cr15_shutter_first.test.tsx` (phone), `cr15_quick_readers.test.tsx` (Mac).

### 4.17 CR16 — framing on the quick picture (v9)
- **Storage:** table `held_framings` (QF1), `ensure.rs::ensure_held_framings`.
- **Core:** new `services/quick_framing.rs` (`QuickFraming`: `start(exposure)`, `save(exposure, revision, values)`,
  `reset(exposure, revision)`, `carry(exposure, photo)`; exact names delegated); `phone_view.rs` `QuickRef` + `revision:
  i64`, `composition: Option<PhoneComposition>`; `PhoneImage` + `exposure_id: Option<i64>`; `domain/template.rs`
  `IncomingShot` + `framing: Option<HeldFraming {frame: Frame, values: CompositionValues, revision: i64}>`.
- **Phone server:** `POST /api/phone/v1/exposures/{id}/composition`, `POST /api/phone/v1/exposures/{id}/composition/reset`.
- **Desktop:** commands `exposure_composition_set(exposure_id, revision, values)`, `exposure_composition_reset(exposure_id,
  revision)` → `{revision}`; `PhotoResponse` + `exposure_id: Option<i64>`; `TemplateViewDto.incoming[].framing`; bindings.
- **Phone:** `PhoneAction` + `compose_quick {exposure_id, revision, values}`, `compose_quick_reset {exposure_id,
  revision}`; `api.ts` `exposureCompositionSave`, `exposureCompositionReset`.
- **Mac:** `services/compositions.ts` `setExposureComposition(exposureId, revision, values)`; `canCompose`,
  `composePreview` (QP4 v9 order).
- **Log lines:** `quick.framing_saved exposure= revision=`, `quick.framing_carried exposure= photo=`.
- **Test stems:** `cr16_quick_framing` (suite, phone, Mac compose).

### 4.18 CR17 — the shop's values, review, writer, template keys (v9)
- **Integrations:** new `crates/integrations/src/item_pick.rs` `pub fn adopt(h: &AppHandles, external_id: &str) ->
  Result<Item>`, `pub fn refresh(h: &AppHandles, item_id: i64) -> Result<Item>`; Shopify adapter `barcode_query(value)`
  beside `search_query`.
- **Research:** `writer::config` `pub const WRITER_DEFAULTS_VERSION: u32 = 1`, `WriterSettings.defaults_version: u32`
  (serde default 0); `writer::defaults` `INSTRUCTION_EN_V0`, `INSTRUCTION_SV_V0` (the texts shipped before v9);
  `writer::safeguard::FilterInput` + `answered_keys: &[String]`.
- **Mac:** `features/form/useReviewDecisions.ts`; `NewSessionDialog` texts (§6 v9).
- **Fixture:** `crates/integrations/src/commerce/shopify/fixtures/cr17_search_barcode.json` (synthetic, SV-6's shape).
- **Log lines:** `item.shop_read item=<sku> outcome=read|failed|not_linked ms=<n> [reason=<code>]`, `research.shop_read
  run=<id> outcome=read|failed|not_linked`.
- **Test stems:** `cr17_shop_values` (suite), `cr17_shop_read`, `cr17_writer_rules` (research engine),
  `cr17_barcode.test.tsx`, `cr17_instant_review.test.tsx`, `cr17_template_keys.test.tsx`.

### 4.19 CR18 — quit, the helper's end, leftovers, installer, release, signature (v10, 2026-12-01)
- **Integrations:** new `crates/integrations/src/quit.rs`: `pub const QUIT_CLEAN_MS: u64 = 4000`, `pub const
  QUIT_HARD_MS: u64 = 6000`; `pub struct QuitBounds { pub clean: Duration, pub hard: Duration }` (`Default` = the two
  constants); `pub struct QuitStep { pub name: &'static str, pub run: Box<dyn FnOnce() + Send> }`; `pub struct QuitReport
  { pub clean: bool, pub elapsed_ms: u64, pub left: Vec<&'static str> }`; `pub fn run(steps: Vec<QuitStep>, bounds:
  QuitBounds, end_process: impl FnOnce() + Send + 'static) -> QuitReport`; `pub fn app_steps(handles: impl FnOnce() ->
  Option<AppHandles> + Send + 'static, phone: Option<Arc<PhoneServer>>) -> Vec<QuitStep>` (names `"phone"`, `"camera"`);
  `pub fn end_process() -> !` (flush the log, `libc::_exit(0)`); `pub fn on_terminate(f: impl Fn() + Send + Sync +
  'static)`. New `crates/integrations/src/camera/leftovers.rs`: `pub fn pick(listing: &str, data_root: &Path, own_pid:
  u32) -> Vec<u32>`, `pub fn end_leftovers(paths: &AppPaths)`.
- **Infra:** `psm_infra::logging::flush()` (drops the log's `WorkerGuard`, flushing it; later lines are lost); new
  `crates/infra/src/process_end.rs`: `pub fn listing() -> Result<String>` (`ps -axww -o pid=,ppid=,args=`), `pub fn
  end(pid: u32) -> Ended` (`Ended::{Term, Kill, Stuck}`).
- **Helper:** `native/camera-sidecar/include/crlab/eof_guard.hpp` + `src/eof_guard.cpp` (the reader with its guard);
  `HELPER_EOF_EXIT_MS = 2000`; `crlab.version` field `build`. CMake test names `eof_guard`, `version_build`.
- **Testkit:** fake helper behaviour `"ignore_term": true` (SIGTERM ignored).
- **Scripts:** `tools/release/install_session_manager.command` (packed as `Install Session Manager.command`),
  `tools/release/release.sh` (`--sdk <root>`, `--out <zip>` (default `~/Desktop/Session Manager.zip`), `--dry-run`,
  `--package <app>`), `tools/release/make_signing_identity.sh` (`--run`).
- **Environment variables:** installer `PSM_INSTALL_APPS_DIR` (default `/Applications`), `PSM_INSTALL_DATA_DIR` (default
  `~/Library/Application Support/com.loorenz.sessionmanager`), `PSM_INSTALL_BUNDLE_ID` (default
  `com.loorenz.sessionmanager`), `PSM_INSTALL_QUIT_WAIT_S` (default 10), `PSM_INSTALL_OPEN_CMD` (default `open`); both
  release scripts `PSM_SIGNING_IDENTITY` (default `Session Manager Local Signing`).
- **Log lines:** `app.quit clean=<true|false> ms=<n> left=<names comma-separated|->`; `app.quit forced after_ms=<n>`;
  `camera.leftover ended pid=<pid> signal=<term|kill>`; `camera.leftover stuck pid=<pid>`.
- **Test stems:** `cr18_smooth_updates` (suite); `test_eof_guard.cpp` (helper).

### 4.20 CR19 — the shutter always fires, number conditions (v11, 2026-12-01)
- **Helper:** new `native/camera-sidecar/include/crlab/shutter_control.hpp` + `src/shutter_control.cpp`: `struct
  ShutterOps` (an abstract interface: the S1 write `s1(bool lock) -> uint32_t` (SDK error, 0 = ok), the press `press() ->
  uint32_t` (Release down, 35 ms, up), the AF verdict wait, the exposure wait, the clock; exact signatures delegated, no
  SDK type), `class ShutterControl` (the hold, the focus job's S1 part, the capture, the exposure association and its
  tail, the tick). Constants (in the header): `kFocusHoldMs = 10000`, `kRetryAfAfterMs = 1500`, `kExposeWaitMs = 1500`,
  `kRetryTailMs = 3000`; existing `af_timeout_ms` 3000 and the S1 release 1 000 ms after an AF press's release. Test
  `tests/test_shutter_control.cpp`, CMake test `shutter_control`.
- **Helper events (new):** `focus.hold {"state":"started"|"ended","cmd_id","reason"?: "shutter"|"new_focus"|"timeout"|
  "live_stopped"|"camera_unlocked"|"exposure","held_ms"?}`; `capture.retry_af {"capture_id","skipped":bool,"waited_ms"}`;
  `capture.not_exposed {"capture_id","retried":bool,"waited_ms"}`; `capture.exposed` association value `"retry_second"`;
  `capture.af` field `"reason":"no_hold"`; `capture.requested` field `"held":bool`.
- **Integrations:** `protocol.rs` `SidecarEvent::FocusHold {state, cmd_id, reason: Option<String>}`,
  `CaptureRetryAf {capture_id, skipped}`, `CaptureNotExposed {capture_id, retried}`; `adapter.rs` `FocusMemory` held focus
  (FH4).
- **Core:** `ports/camera.rs` `CaptureSink::capture_not_taken(&self, capture_id: &CaptureId)` (default no-op);
  `events.rs` `AppEvent::CaptureNotTaken { capture_id: String }` (serde kind `capture_not_taken`); `CurrentShots` bound
  captures (NR6; limits `NAMED_SHOT_MS`, `NAMED_SHOT_COUNT`); `domain/property_rule.rs` `TestKind::GreaterThan`
  (`"greater_than"`), `TestKind::LessThan` (`"less_than"`), `ALL` of 9; `mechanisms/property_rules.rs` a public
  all-numbers check over texts (name delegated); `TemplateRulesService::numeric_keys(&self, item_type: &str) ->
  Result<Vec<String>>`.
- **Storage:** column `template_rule_conditions.test_exact TEXT` (NULL = `test` is exact), added by
  `ensure_template_rule_tables` (NC8).
- **Desktop:** Tauri event `capture_not_taken` `{capture_id}`; `RuleFieldDto.numeric: bool`.
- **Mac:** `services/events.ts` `onCaptureNotTaken(handler: (event: {capture_id: string}) => void)`;
  `features/shell/CaptureToasts.tsx`; `services/templateRules.ts` `RuleTest` + `'greater_than' | 'less_than'`.
- **Phone:** `PhoneShot` phone-only `taking?: true`; `predict.ts` `taking(view, action)`; `TEXT.notTaken` (§6 v11).
- **Log lines:** `focus.hold state=<started|ended> focus=<id>[ reason=<r>]`; `capture.retry_af capture=<id>
  skipped=<0|1>`; `capture.not_taken capture=<id> retried=<0|1>`; `current_shot.repeat capture=<id> exposure=<id>
  container=<c|none>`; `capture.request` keeps its form (`focus_age_ms` = the held focus's age).
- **Test stems:** `cr19_shutter_always_fires`, `cr19_number_conditions` (suite); `test_shutter_control.cpp` (helper);
  `cr19_capture_not_taken.test.tsx` (Mac shell), `cr19_advance_at_exposure.test.tsx` (phone),
  `cr19_number_conditions.test.tsx` (Settings).

### 4.21 CR20–CR22 — frames fit, a set's own photos, the instant standard (v12, 2026-12-06)
- **FR (CR20·U1):** `Store::repair_compositions(&self) -> Result<usize>` (store; called by the App build after
  `backfill_compositions`, `crates/integrations/src/lib.rs`); no new mechanism (`refit_rect` as is). Log lines
  `composition.refit photo=<id> reason=<validate's reason> from=<w>x<h> to=<w>x<h>` (only when a rect changed) and
  `composition.repaired count=<n>` (at open, only when n ≥ 1). Stem `cr20_split_reframe`.
- **OP (CR20·U2):** columns `template_rule_changes.example_file TEXT`, `.name TEXT`, `.description TEXT` (NULL = follows
  the Original), added by `ensure_template_rule_tables`; `ShotChange` + `example_file: Option<String>`, `name:
  Option<String>`, `description: Option<String>`; `RuleShotView` + `own_example: bool`, `own_name: Option<String>`,
  `own_description: Option<String>`; `TemplateRulesService::{rule_type_example_set(rule_id, container_id, source: &Path),
  rule_type_example_reset(rule_id, container_id), rule_type_label_set(rule_id, container_id, name: &str, description:
  &str)}` (each returns the template's `RuleView`s); Tauri commands `template_rule_type_example_set`,
  `template_rule_type_example_reset`, `template_rule_type_label_set`; TS `templateRuleTypeExampleSet`,
  `templateRuleTypeExampleReset`, `templateRuleTypeLabelSet` (`services/templateRules.ts`). Stems `cr20_set_photos`
  (suite), `cr20_set_photos.test.tsx` (Settings).
- **IA, core (CR21·U1):** `crates/core/src/services/revisions.rs` `Revisions` (`new(seed: u64)`, `bump(session_id: i64)
  -> u64`, `of(session_id: i64) -> u64`); `crates/core/src/services/requests.rs` `RequestMemory`, `RequestOrigin::{Phone(i64),
  Mac}`, `Outcome`, `REQUEST_MEMORY_COUNT` (64), `REQUEST_MEMORY_MS` (600 000) (moved from `phone/requests.rs`, which keeps
  `RecentRequests`' turns and capture locks).
- **IA, integrations (CR21·U1, CR22·U1):** `crates/integrations/src/instant.rs`: `Answered<T> {value: T, rev: Option<u64>,
  repeat: bool}`; `act(…)` (request id, the action, the revision, `action.done`); CR21: `classify(h, request_id, photo_id,
  to)`, `delete(h, request_id, photo_id)`, `undo(h, request_id, session_id)`, `redo(h, request_id, session_id)`,
  `arrange(h, request_id, session_id)`, `session_view(h, session_id) -> (SessionView, u64)`, `template_view(h,
  session_id)`; CR22: `reorder`, `move_photos`, `copy_photos`, `template_drop`, `composition_set`, `composition_reset`,
  `composition_apply`, `exposure_composition_set`, `exposure_composition_reset`, and `editor(…)` / `decision(…)` wrappers
  for the template editor's predicted commands (`template_container_presets_set`, `template_container_label_set`,
  `template_containers_reorder`, `template_shooting_order_set`, `template_rule_shot_set`, `template_rule_shot_presets_set`,
  `template_rule_shot_label_set`, `template_rule_shots_order_set`, `template_rule_order_reset`,
  `template_rule_type_label_set`, `template_rule_type_example_reset`; the existing names where they differ, recorded by
  the implementer) and the AI decision commands (`attribute_ai_accept`, `attribute_ai_keep_previous`, `attribute_ai_clear`,
  `attribute_ai_accept_all`, existing names).
- **IA, Tauri (CR21, CR22):** the commands above take `request_id: Option<String>`; `ReviewResponse`,
  `HistoryOutcomeDto`, `SessionViewResponse`, `TemplateViewDto`, the composition answers and the move/copy answers gain
  `rev: number`; `ArrangeNextResponse` = `{research_queued, rev}` (`next_session_id` removed). Event `session_rev`
  `{session_id, rev}`.
- **IA, TypeScript (CR21·U2–U3, CR22):** `apps/desktop/src/lib/instant/arrangement.ts` (`Arrangement`, `taken`,
  `nextUntaken`, `settleCurrent`, `applyDrop` and the arrangement branches), `pending.ts` (`Pending<A>`, `fold`,
  `dropWithDependants`, `settled`), `lane.ts` (`createLane(subject, transport)`, `requestId()` = `<page>-<n>`), `revisioned.ts`
  (`RevisionedRead`, the phone's `SessionSync` moved), `changes.ts` (`onSessionRev`, `useSessionRevision`, the view cache),
  `index.ts`; `features/workspace/instantWorkspace.ts` (`predictWorkspace`, `WorkspaceShown`, `WorkspaceAction`);
  `features/history/useHistory.ts` `registerUndo(sessionId, handlers)`; `services/events.ts` `onSessionRev`. Parity file
  `apps/desktop/src/features/workspace/__tests__/fixtures/mac_prediction_cases.json`.
- **Subjects:** `session:<id>`, `template:<id>`, `form:<item id>` (the lanes' keys and the log's `subject=`).
- **Log line:** `action.done kind=<command name> subject=<subject> request=<id>|- ms=<integer> outcome=ok|refused:<code>[
  repeat=true]` (target `psm::instant`).
- **Test stems:** `cr21_instant_commands`, `cr21_mac_prediction_cases`, `cr22_instant_commands` (suite);
  `cr21_instant_review.test.tsx`, `cr21_mac_prediction.test.ts`, `cr21_read_once.test.tsx`, `cr22_session_actions.test.tsx`,
  `cr22_open_and_start.test.tsx`, `cr22_editor_instant.test.tsx`, `cr22_review_lane.test.tsx` (vitest).

### 4.22 CR23–CR24 — sessions from the phone (v13, 2026-12-06)
- **The module (CR23·U1, CR24·U1):** `crates/integrations/src/session_actions.rs` (Tauri-free; `pub mod session_actions;`).
  CR23: `search_sessions(h, query) -> Vec<SessionRow>`, `session_page(h, filter, query, page)` (moved unchanged from
  `commands/sessions.rs`), `open_sessions(h, page) -> SessionsPage`, `cover(h, session_id) -> Option<(PathBuf, String)>`
  (file, version token), `open(h, origin, request_id, session_id)`, `leave(h, origin, request_id, session_id:
  Option<i64>)`, `finish(h, origin, request_id, session_id)`. CR24: `search_items(h, query) -> Vec<ItemHit>`,
  `search_shop(h, query) -> Vec<ItemHit>`, `next_sku(h)`, `item_types(h)`, `adopt`, `refresh`, `create_item`,
  `create_session`, `rule_keys(h, session_id)` (the Mac's command bodies, moved), `start(h, origin, request_id, from:
  StartFrom, open_when_no_fields: bool) -> Started`, `fields(h, session_id) -> Fields`, `set_field(h, origin, request_id,
  session_id, key, value: Option<serde_json::Value>) -> FieldSet`. `origin` is `RequestOrigin` (core, IA3): `Mac` with
  `request_id: None` for the Mac's commands; the phone's routes call inside `action()` (its pairing's memory and turn).
- **Types:** `SessionRow {id, sku, title, item_type, photos: u32, published: bool, arranged: bool, cover: Option<String>}`
  (`cover` = the version token, `None` when there is no thumbnail and no remote picture); `SessionsPage {rows, page,
  pages}`; `StartFrom::{Shop {external_id}, Item {item_id}, New {sku, title, item_type}}` (serde tag `kind`: `"shop"`,
  `"item"`, `"new"`); `ItemHit {kind: "item"|"shop", item_id: Option<i64>, external_id: Option<String>, sku, title,
  item_type, barcode: Option<String>, picture: Option<String>, session_id: Option<i64>}` (the phone's wire omits
  `picture` and `session_id`); `FieldView {key, label, kind: "choice"|"choices"|
  "boolean"|"integer"|"decimal"|"text"|"other", choices: Vec<String>, unit: Option<String>, value: Option<Value>}`;
  `Started {session_id, opened: bool, fields: Vec<FieldView>, set_in_use: Option<String>}`; `Fields {fields,
  set_in_use}`; `FieldSet {field: FieldView, set_in_use}`.
- **Core:** `SessionListRecord.barcode: Option<String>` (`domain/session.rs`; filled from `items.barcode`, no schema
  change); `Error::RemoteItem` (code `remote_item`); `AppEvent::PhoneOpenedSession {session_id: Option<i64>}`.
- **Tauri:** event `phone_opened_session` `{session_id: number | null}`. No command, answer or `bindings.ts` change.
- **TypeScript, Mac (CR23·U2):** `services/events.ts` `onPhoneOpenedSession(cb)`; `features/shell/usePhoneFollow.ts`
  `usePhoneFollow(…)`; `useCaptureTarget` gains `follow(target)` and its in-flight count (`App.tsx`).
- **TypeScript, phone:** `phone/sessions.ts` (`targetOf(macId, pending)`, the view cache), `phone/components/
  SessionsScreen.tsx` (CR23); `phone/barcode.ts` (`loadDecoder()`), `phone/components/{StartStep.tsx, NewItemSheet.tsx}`
  (CR24); `api.ts`: `sessionsPage`, `searchSessions`, `coverUrl`, `openSession`, `leaveSession`, `finishSession` (CR23),
  `searchItems`, `searchShop`, `newItem`, `startSession`, `sessionFields`, `setField` (CR24). Package `zxing-wasm`
  pinned `3.1.8` (MIT; CR24).
- **Routes** (under `/api/phone/v1`, paired as every route): CR23 `GET /sessions?page=<n>`, `GET /sessions/search?q=`,
  `GET /sessions/{id}/cover?v=` (the thumbnail, SY4's cache rules), `POST /sessions/{id}/open`, `POST /session/leave
  {session_id}`, `POST /session/finish {session_id}`; CR24 `GET /items/search?q=`, `GET /items/search/shop?q=`, `GET
  /items/new` → `{sku, types, types_failed}`, `POST /sessions/start {from, open_when_no_fields}` → `Started` + `rev`,
  `session`, `GET /sessions/{id}/fields`, `POST /sessions/{id}/fields/{key} {value}`. GETs answer `{rows}` / `{items}`
  / `{rows, page, pages}`; POSTs answer as SY2 (`rev`, `session`) with their own fields beside (`research_queued` for
  finish).
- **`FEATURES`:** `[…, "sessions"]` (CR23), `[…, "sessions", "start_session"]` (CR24); always appended.
- **Static files:** `wire::content_type` `wasm` → `application/wasm` (CR24).
- **Log line:** `action.done kind=<session_open|session_leave|session_finish|session_start|session_field_set>
  subject=sessions request=<id>|- ms=<integer> outcome=ok|refused:<code>[ repeat=true] by=<mac|phone>` (target
  `psm::instant`).
- **Test stems:** `cr23_session_actions`, `cr24_phone_start` (suite); `cr23_mac_follows.test.tsx` (shell),
  `cr23_sessions_screen.test.tsx`, `cr23_done_and_menu.test.tsx`, `cr24_start_session.test.tsx`, `cr24_scan.test.tsx`
  (phone).

### 4.23 CR25 — the frame a framing was made on, units in set conditions (v14, 2026-12-06)
- **Core (CR25·U1):** `CompositionService::set_made_on(photo_id, values, made_on: Option<Frame>)`,
  `set_at_revision_made_on(photo_id, revision, values, made_on: Option<Frame>)`, `apply_made_on(items: Vec<(i64,
  CompositionValues, Option<Frame>)>)`; `set`, `set_at_revision`, `apply` keep their signatures (= `made_on` `None`).
  `FrameCommit.changed: Vec<(i64, i64)>` (`(photo_id, session_id)`, `ports/store.rs`).
- **Integrations (CR25·U1):** `instant::composition_set(h, request_id, photo_id, values, made_on: Option<Frame>)`;
  `instant::composition_apply(h, request_id, items: Vec<(i64, CompositionValues, Option<Frame>)>, refused)`; phone
  `wire::CompositionBody.made_on: Option<Frame>` (`#[serde(default)]`, core `Frame {w, h}`).
- **Tauri (CR25·U1):** `composition_set(photo_id, values, request_id, made_on: Option<FrameDto>)`;
  `CompositionApplyItemDto.made_on: Option<FrameDto>`. TS `setComposition(photoId, values, requestId?, madeOn?)`,
  `CompositionApplyItem.made_on?: Frame` (`services/compositions.ts`).
- **TypeScript, Mac (CR25·U2):** `useComposeGesture`'s `onSave(photoId, values, frame)`; `FramingLane.frame(photoId, values,
  ends, madeOn)`; the lane's `composition` action and `composition_apply` items carry `made_on`. **Phone:**
  `ReframeResult` `{kind: 'save', values, frame}`; `PhoneAction` `composition` + `made_on?`; `saveComposition(…,
  madeOn?)`.
- **Core (CR25·U3):** `mechanisms::property_rules::convert_measure(kind: CoreType, definition: &Definition, text: &str,
  from: &str, to: &str) -> Option<String>`; `services::property_rules::default_unit(tx, item_type, definition) ->
  Result<Option<String>>`; `TemplateRulesService::default_units(item_type) -> Result<BTreeMap<String, String>>` (key →
  unit, measured fields only), `TemplateRulesService::rule_condition_unit_set(rule_id, index: usize, input:
  ConditionInput, from_unit: &str) -> Result<Vec<RuleView>>`; `StoreTx::measured_units(item_type, key) ->
  Result<Vec<String>>` (the `unit` of each valid, not-cleared stored value of `key` of the items whose `item_type` is
  `item_type`).
- **Tauri (CR25·U3):** command `template_rule_condition_unit_set(rule_id: CommandId, index: u32, condition:
  ConditionInputDto, from_unit: String) -> Vec<RuleDto>`; `RuleFieldDto.default_unit: Option<String>`. TS
  `templateRuleConditionUnitSet(ruleId, index, condition, fromUnit)` (`services/templateRules.ts`); `RuleConditions`
  prop `onUnit(index, condition, fromUnit)`.
- **Log line:** `composition.refused photo=<id> reason=<reason> frame=<w>x<h> made_on=<w>x<h>|-` (target
  `psm::composition`).
- **Test stems:** `cr25_frame_change`, `cr25_rule_units` (suite); `cr25_frame_follow.test.tsx` (compose),
  `cr25_made_on.test.tsx` (workspace), `cr25_reframe_made_on.test.tsx` (phone), `cr25_unit_picker.test.tsx` (settings).

### 4.24 CR26–CR27 — batch actions, Compare within the type, the page view (v15, 2026-12-08, changelog E13)
- **Research (CR26·U1):** `psm_research::BatchQueued { queued: Vec<i64>, skipped: Vec<BatchSkip> }`, `BatchSkip {
  session_id: i64, reason: String }` (`reason` = a code of BA2/BA3); `ResearchApi::run_many(&self, session_ids: &[i64]) ->
  Result<BatchQueued>`; `WriterApi::request_many(&self, session_ids: &[i64]) -> Result<BatchQueued>`. Skip codes added by
  this track: `NoItem`, `NoPhotos`, `ResearchBusy`, `ResearchNotFinished`; the others are the existing
  `Prerequisite::code` / `WriterBlock::code` values (PascalCase).
- **Tauri (CR26·U1):** commands `research_run_many(session_ids: Vec<CommandId>) -> BatchQueuedDto`,
  `writer_request_many(session_ids: Vec<CommandId>) -> BatchQueuedDto`; `BatchQueuedDto { queued: Vec<CommandId>,
  skipped: Vec<BatchSkipDto> }`, `BatchSkipDto { session_id: CommandId, reason: String }`. TS `researchRunMany(sessionIds)`
  (`services/research.ts`), `writerRequestMany(sessionIds)` (`services/writer.ts`).
- **TypeScript (CR26·U2):** `isSelectable(row)` = `status !== 'published'`, `isPublishable(row)` = `ready` or `failed`
  (`features/sessions/SessionRow.tsx`); `BatchBar` props `publishable: number`, `onResearchAgain()`, `onWriteAgain()`.
- **Core (CR26·U3):** `TemplateComparisonsService::comparison_set` refusal text `"compare with another shot"`. TS
  `ComparePicker` props gain `ruleId: number | null`, `containerId: number` (the card).
- **Core (CR27·U1):** `PublishService::page_photos(session_id: i64) -> Result<Vec<i64>>`. **Tauri:** command
  `publish_page_photos(session_id: CommandId) -> Vec<CommandId>`; TS `publishPagePhotos(sessionId)` (`services/publish.ts`).
- **TypeScript (CR27·U2):** `features/workspace/PageView.tsx`, `features/workspace/usePhotosView.ts`
  (`{view: 'normal' | 'page', toggle()}`); `localStorage` key `photos.view` (value `'page'`, absent = normal);
  `.workspace[data-photos-view="page"]`; `data-testid="page-view"`, cells `data-photo-id`, split halves `data-half`.
- **Test stems:** `research/cr26_batch_actions` (suite), `cr26_compare_same_type` (suite, if a new file is made, else rows
  `cr26_c7*` in `cr11_comparisons`), `cr27_page_view` (suite); `cr26_batch_actions.test.tsx` (sessions),
  `cr26_compare_same_type.test.tsx` (settings), `cr27_page_view.test.tsx` (workspace).

### 4.25 CR28–CR29 — measured, never waiting, kept (v16, 2026-12-08, changelog E14)
- **Infra (CR28·U1–U2):** `crates/infra/src/sqlite/timing.rs` (re-exported as `psm_infra::sqlite::timing`):
  `StoreGuard<'a>` (derefs to `rusqlite::Connection`), `STORE_SLOW_MS: u64 = 50`, `Tally { locks: u32, wait_us: u64,
  work_us: u64 }`, `scope<T>(label: &'static str, f: impl FnOnce() -> T) -> T`, `measured<T>(f: impl FnOnce() -> T) ->
  (T, Tally)`, `held_here() -> bool`, `slow_step(kind: &'static str)`, `held_across_count() -> u64`;
  `SqliteStore::locked(&self) -> Result<StoreGuard<'_>>` (`#[track_caller]`; the only way to the connection).
  Slow-step kinds: `capture_one`, `camera`, `shop`, `pricing`, `research_http`.
- **Core (CR28·U2):** `psm_core::services::sessions::Claim { Claimed, NotClaimed, Overtaken }`; `SwitchOrder::claim(&self,
  ticket: u64, claim: impl FnOnce() -> Result<bool>) -> Result<Claim>`. `StoreTx` gains the reads `SessionsService::view`
  and `session_view_with_current` need (the `Store` names where they exist).
- **Integrations (CR28):** `crates/integrations/src/views.rs` (`pub mod views;`): `drawings(h, session_id) ->
  Result<IllustrationsView>`, `sessions_page(h, filter, query, created_from, only_ids, page) -> Result<SessionPage>`,
  `form(h, item_id) -> Result<Form>` (the bodies of `illustrations_list`, `sessions_page`, `form_get`, moved),
  `screen_shown(screen: &str, id: Option<i64>, ms: u32, from: &str) -> Result<()>`. `crates/integrations/src/kept.rs`
  (`pub mod kept;`): `KeptViews` (`AppHandles.kept: Arc<KeptViews>`), `start(h: &AppHandles)`, `wait_idle(h, timeout:
  Duration) -> bool`, `KeptViews::templates_changed(&self)`; parts `Session`, `Template`, `Drawings`, `Phone`; thread name
  `kept-views`.
- **Tauri (CR28·U1):** command `screen_shown(screen: String, id: Option<CommandId>, ms: u32, from: String) -> ()`;
  TS `screenShown(screen: 'sessions' | 'session' | 'details', id: number | null, ms: number, from: 'kept' | 'read')`
  (`services/screens.ts`; never throws).
- **TypeScript (CR28·U2, CR29):** `features/workspace/preload.ts` `preloadSession(view)`; `lib/instant/kept.ts`: `keep(key,
  value)`, `kept<T>(key)`, `useKept<T>({ key, load })` → `{ data, from: 'kept' | 'read' | null, loading, error, reload }`,
  `KEPT_PER_KIND = 100`; kinds and keys `sessions:<question>:<page>` (question = the page's JSON of `[filter, query,
  range, onlyIds]`), `overview`, `badges`, `labels:<ids>`, `covers`, `form:<item>`, `research:<session>`,
  `writer:<session>`, `types`, `view:<session>:<session|template>`, `rows`, `drawings:<session>`. **(v17: the
  `kept.ts` names are withdrawn; CR29's names are §4.26's.)**
- **Log lines** (each documented in guide 05):
  `store.slow at=<file>:<line> scope=<label>|- thread=<name>|- wait_ms=<int> work_ms=<int>` (target `psm::store`, info);
  `store.held_across step=<kind> scope=<label>|- thread=<name>|-` (`psm::store`, warn);
  `view.read kind=<session|template|drawings|sessions_page|form> id=<id>|- from=kept|store ms=<int> wait_ms=<int>
  work_ms=<int> locks=<int>` (`psm::views`, info);
  `screen.shown screen=<sessions|session|details|phone_sessions|phone_session> id=<id>|- ms=<int> from=kept|read`
  (`psm::screens`, info); `kept.ready sessions=<int> ms=<int>` (`psm::views`, info, once per start).
  `phone.request … view=` gains the value `kept`.
- **Texts:** §6 v16.
- **Test stems:** `cr28_measured`, `cr28_open_never_waits`, `cr28_kept_views` (suite); `cr28_screen_lines.test.tsx`,
  `cr28_open_and_preload.test.tsx` (workspace); `cr29_kept.test.ts` (lib/instant), `cr29_sessions_kept.test.tsx`
  (sessions), `cr29_details_kept.test.tsx` (form), `cr29_beyond_eight.test.tsx` (workspace); desktop inline tests named
  `cr28_*`. **(v17: CR29's stems are §4.26's.)**

### 4.26 CR29–CR31 — one query client for the window and one for the phone (v17, 2026-12-08, changelog E14 second and third amendments)
- **Dependency:** `@tanstack/react-query` `^5.108.7` (npm `latest` on 2026-12-08) in `apps/desktop/package.json`
  `dependencies`, with the lock file. No `@tanstack/react-query-devtools`.
- **The window's client (CR29·U1):** `apps/desktop/src/lib/query/client.ts`: `createWindowClient(): QueryClient`,
  `windowClient(): QueryClient` (the holder; one per webview), `resetWindowClient(): void` (clears and replaces it; called
  by `forgetViews()`), `useWindowQuery<T>(options)` (= `useQuery(options, windowClient())`), `SEARCH_GC_MS = 600_000`.
  `lib/query/keys.ts`: `qk` (the key builders below). `lib/query/revisions.ts`: `keepNewer<V extends { rev?: number |
  null }>(key, answer: V): V` (writes and answers what is kept), `revisioned<V>(key, load: () => Promise<V>) => () =>
  Promise<V>`. `lib/query/bridge.ts`: `ensureWindowBridge(): void`, `stopWindowBridge(): void`, `setShownSessionsPage(key)`.
  `lib/query/shown.ts`: `publishShown<T>(subject: string, value: T): void`, `useShown<T>(subject: string): T |
  undefined`. `lib/query/prefetch.ts` (CR29·U2): `prefetchSession(sessionId: number): void`, `preloadCovers(rows):
  void`. `lib/query/index.ts` re-exports. `lib/query/readGuard.ts` (CR30·U4): `classify(services: SourceFile[]) →
  findings`, `readsAround(files: SourceFile[], classes, allow) → findings` (`SourceFile = { path: string; text: string
  }`); the classes `READ`, `ON_DEMAND`, `ACTION`, `HELPER`, `EVENT`; `ALLOW: { file, name, reason }[]`.
- **Window keys (`qk`; arrays, first element the family):** `sessionsPage(filter, query, range, onlyIds, page)` →
  `['sessions','page',filter,query,range,onlyIds,page]` (`range` the `TimeRange` token, never its timestamp);
  `sessionsList(filter, query)` → `['sessions','list',filter,query]`; `sessionRow(s)` → `['session',s,'row']`;
  `sessionView(s)` → `['session',s,'view']`; `templateView(s)` → `['session',s,'template']`; `drawings(s)` →
  `['session',s,'drawings']`; `activeSession()` → `['session','active']`; `researchOverview(s|null)` →
  `['research','overview',s]`; `researchStatus(s)` → `['research','status',s]`; `writerStatus(s)` →
  `['writer','status',s]`; `form(item)` → `['form',item]` (query `meta: { session }`); `itemTypes(active)` →
  `['items','types',active]`; `itemSearch(q)` → `['items','search',q]`; `conversationBadges()` →
  `['conversations','badges']`; `labelsStatus(ids)` → `['labels','status',ids.join(',')]`; `covers()` → `['covers']`;
  `shown(subject)` → `['shown',subject]`. CR30 adds, in the same form, the families its plan names (`conversations`,
  `labels`, `publish`, `camera`, `settings`, `templates`, `health`, `search`, …), one builder per read of its inventory.
- **The phone's client (CR31):** `apps/desktop/src/phone/query.ts`: `createPhoneClient()`, `phoneClient()`,
  `resetPhoneClient()`, `usePhoneQuery`; keys `pk.session()` → `['phone','session']`, `pk.shown()` →
  `['phone','shown']`, `pk.sessionsPage(n)` → `['phone','sessions',n]`, `pk.search(kind, q)` →
  `['phone','search',kind,q]`, `pk.fields(s)` → `['phone','fields',s]`.
- **Texts:** §6 v17.
- **Test stems:** `cr29_client.test.tsx` (lib/query), `cr29_views_in_client.test.tsx` (workspace),
  `cr29_sessions_kept.test.tsx` (sessions), `cr29_details_kept.test.tsx` (form); `cr30_lists_and_status.test.tsx`
  (workspace), `cr30_conversations_labels_publish.test.tsx` (conversations), `cr30_settings_templates_health.test.tsx`
  (settings), `cr30_read_guard.test.ts` (lib/query); `cr31_phone_client.test.tsx`, `cr31_sessions_kept.test.tsx`
  (phone).

### 4.27 CR32 — the database stays fast (v18, 2026-12-09, changelog E15)
- **Migration (CR32·U1):** `crates/infra/src/sqlite/migrations/023_query_indexes.sql` (its `M::up` line after 022's).
  Its indexes, each `CREATE INDEX IF NOT EXISTS`, named for the question they answer:
  `jobs_due ON jobs(status, next_attempt_at)` (the claim of any kind but some; `requeue_running_jobs`);
  `jobs_kind_due ON jobs(kind, status, next_attempt_at)` (the claim of one kind; `count_jobs`, `requeue_failed_jobs`);
  `jobs_target ON jobs(target, kind)` (a file's or a session's jobs: the mirror-tag dedupe, the hash question, the
  publish-step and export-waiting checks, the RAW rename, the session delete, the render reuse, DB2's newest row);
  `photos_raw_path ON photos(raw_path)` (a photo by its file: arrival, render, hash, previews, the camera's deliveries);
  `sessions_item ON sessions(item_id)`; `publish_items_session ON publish_items(session_id)`;
  `publish_items_step ON publish_items(step)` (the active publish items at start); `photo_links_item ON
  photo_links(item_id)`; `notifications_session ON notifications(session_id)`; `attribute_values_key ON
  attribute_values(key)` (the writer's values of one field); and, moved from `ensure_view_indexes` (deleted with its
  call), `camera_exposures_session ON camera_exposures(session_id, exposed_at)`, `camera_deliveries_exposure ON
  camera_deliveries(exposure_id)`.
- **Ensure-step indexes (CR32·U1),** beside the `CREATE TABLE IF NOT EXISTS` that makes their table: research's
  `TABLES` (`crates/research/src/store.rs`): `research_runs_session ON research_runs(session_id, id)`,
  `research_runs_state ON research_runs(state, id)`, `writer_findings_session ON writer_findings(session_id)`;
  `ensure_illustrator_tables`: `illustrations_view ON illustrations(view_id)`, `illustrations_webp ON
  illustrations(webp_sha)`, `illustration_drawings_session ON illustration_drawings(session_id)`,
  `illustration_drawings_sha ON illustration_drawings(drawing_sha)`; `ensure_research_columns`: `research_feedback_step
  ON research_feedback(step_token)`.
- **Naming rule for an index the check finds missing:** `<table>_<column>[_<column>]`, or `<table>_<role>` where a role
  word is clearer (`jobs_due`); in 023 when a numbered migration made the table, else in the ensure step that makes it.
  Each is listed in the handoff; the coordinator folds it into this list.
- **Infra (CR32·U2–U3):** `SqliteStore::clear_finished(&self, now_ms: i64, keep_going: impl Fn() -> bool) ->
  Result<Cleared>`; `pub struct Cleared { pub jobs: u64, pub capture_events: u64, pub batches: u32 }`;
  `pub const CLEAR_AFTER_MS: i64 = 14 * 86_400_000`; `pub const CLEAR_BATCH: i64 = 500`;
  `SqliteStore::db_size(&self) -> Result<DbSize>`, `pub struct DbSize { pub jobs: i64, pub photos: i64 }`;
  `SqliteStore::optimize(&self) -> Result<()>` (`PRAGMA optimize`); `SqliteStore::synchronous(&self) -> Result<i64>`
  (all in `psm_infra::sqlite::store`). `timing::scope_slow<T>(label: &'static str, work_ms: u64, f: impl FnOnce() -> T)
  -> T`; `timing::JOB_CLAIM_SLOW_MS: u64 = 5`; scope label `job_claim`.
- **Integrations (CR32·U3):** `crates/integrations/src/housekeeping.rs` (`pub mod housekeeping;`):
  `start(store: Arc<SqliteStore>, clock: Arc<dyn Clock>, stop: Arc<AtomicBool>, ready: Box<dyn Fn() -> bool + Send>) ->
  std::io::Result<thread::JoinHandle<()>>`, `pass(store: &SqliteStore, now_ms: i64, keep_going: impl Fn() -> bool) ->
  Result<Cleared>`; `HOUSEKEEPING_EVERY_MS: i64 = 86_400_000`, `HOUSEKEEPING_READY_WAIT_MS: i64 = 120_000`,
  `HOUSEKEEPING_POLL: Duration = Duration::from_millis(200)`; thread name `db-housekeeping`. `KeptViews::is_ready(&self)
  -> bool` (`kept.rs`). The App's field `housekeeping_background: Option<thread::JoinHandle<()>>`.
- **Log lines** (each documented in guide 05): `db.size jobs=<int> photos=<int>` (target `psm::store`, info);
  `db.cleared jobs=<int> capture_events=<int> ms=<int>` (`psm::store`, info); `db.housekeeping_failed error=<text>`
  (`psm::store`, warn); `store.slow` (§4.25's format) gains the scope value `job_claim`.
- **The check (CR32·U1):** in `crates/testkit/tests/suite/cr32_query_plans.rs`: the lists `GROWING: &[(&str, &str)]`
  (table, reason), `SETTLED: &[(&str, &str)]`, `ALLOWED: &[(&str, &str, AllowKind, &str)]` (file, contains, kind,
  reason), `UNEXPLAINED: &[(&str, &str, &str)]` (file, contains, reason); `enum AllowKind { List, Start, Housekeeping,
  Report }`; the report line `query_plans collected=<n> explained=<n> allowed=<n> unexplained=<n> findings=<n>` (stdout).
  Test dev-dependencies of `psm-testkit`: `syn = { version = "2", features = ["full", "visit"] }`, `proc-macro2 = "1"`.
- **Test stems:** `cr32_query_plans`, `cr32_indexes`, `cr32_clearing`, `cr32_housekeeping` (suite; one `mod` line each).

### 4.28 CR33 — published sessions are not drawn on their own (v19, 2026-12-09, changelog E16)
- **Core (CR33·U1):** in `crates/core/src/domain/session.rs`: `pub const SESSION_CHANGE_DRAWING: &str = "drawing";`
  `pub const SESSION_CHANGE_DRAWING_REDRAWN: &str = "drawing_redrawn";`; `PublishedChanges` gains `pub new_drawings:
  i64` (drawings a run delivered since the publish) and `pub drawings_redrawn: bool` (a drawing redrawn without a call
  since the publish), after `editor_edits`.
- **Research store (CR33·U1):** `pub enum DrawingChange { Delivered, Redrawn }` and `pub fn put_illustration(conn:
  &Connection, row: &Illustration, change: DrawingChange) -> Result<i64>` (in `psm_research::store`; `Delivered` →
  kind `drawing`, `Redrawn` → `drawing_redrawn`).
- **Illustrator (CR33·U1):** `IllustratorLive` gains `pub skipped_published: BTreeSet<i64>`;
  `ResearchService::session_published(&self, session_id: i64) -> Result<bool>` (`pub(crate)`, in `trigger.rs`);
  `redraw_lines(&self, session_id: i64, item_id: i64, guide: &DimensionGuide, may_queue: bool) -> Result<(bool, bool)>`
  (changed, withheld: a `place` run it would have queued with `may_queue`).
- **Log line (CR33·U1):** `illustrator.skipped session=<id> reason=published` (target `psm::illustrator`, info; PD1 (f));
  documented in `docs/guide/05_working.md` §Where the logs are.
- **Desktop (CR33·U2):** `PublishedChangesResponse` gains `new_drawings: i64` (`#[specta(type =
  specta_typescript::Number)]`) and `drawings_redrawn: bool`; TS `new_drawings: number`, `drawings_redrawn: boolean`
  (regenerated `bindings.ts`).
- **Tests:** `crates/research/tests/engine/cr33_published.rs` (`mod cr33_published;` in `engine/main.rs`; C1, C2(a),
  C2(c), C3, C4); the C2(b) test `cr33_c2b_…` in `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (beside
  `ic2_c7c_auto_off_new_named_spot_queues_nothing`); `apps/desktop/src/features/sessions/__tests__/
  cr33_drawing_reasons.test.tsx` (C5, C6).

### 4.29 CR34 — lengths are decimal fields in centimetres; extensions are a list (v20, 2026-12-09, changelog E17)
- **Core type (CR34·U1):** `CoreType::DecimalList`, `as_str` `"decimal_list"`, appended last to `CoreType::ALL`
  (`[CoreType; 19]`). The definition's validations for it: `"min"`, `"max"` (canonical decimal strings, each optional).
- **Shopify (CR34·U1):** `type_map::to_core("list.number_decimal", …)` → `CoreType::DecimalList`; `core_definition`
  writes `validations {"min": …, "max": …}` for `list.number_decimal` only (from the shop's `min` / `max` validations,
  through `canonical_decimal`).
- **Guide (CR34·U2):** `EligibleDimensionField` gains `pub core_type: CoreType` (after `unit_names`); `Store::
  guide_length_keys(&self) -> Result<BTreeSet<String>>`; `Definition::is_length_cm(&self) -> bool` (reads
  `validations["length_cm"] == true`); the form mark `definition.validations["length_cm"] = true` (set by `form_get`, never
  stored); `DimensionGuideService::dimension_field(&self, id: i64, attribute_key: &str) -> Result<DimensionGuide>` and
  `set_dimension_field(&self, set_id: i64, id: i64, attribute_key: &str) -> Result<DimensionGuideSet>` (return types as
  `dimension_update` / `set_dimension_update` return today); store calls `Store::guide_dimension_field(&self, id: i64,
  attribute_key: &str)` and `Store::guide_set_dimension_field(&self, set_id: i64, id: i64, attribute_key: &str)` (one
  transaction each, LC4 (e)). `crates/core/src/mechanisms/lengths.rs`: `pub fn snapshot_value(core_type: CoreType, value:
  &Json) -> Option<Json>` (LC5 (a)), `pub fn entries_cm(value: &Json) -> Vec<f64>` (a decimal → one entry, a list → its
  entries, anything else → none).
- **Desktop (CR34·U2):** `DimensionFieldDto` gains `core_type: String`; commands `dimension_guide_dimension_field(id:
  i64, attribute_key: String) -> DimensionGuideDto` and `dimension_guide_set_dimension_field(set_id: i64, id: i64,
  attribute_key: String) -> DimensionGuideSetDto` (the DTOs `dimension_guide_dimension_update` and its set variant return);
  TS services `dimensionGuideDimensionField`, `dimensionGuideSetDimensionField` in `services/dimensionGuide.ts`.
- **Line rule (CR34·U3):** core `LineRule::Parts { part: String, total: bool }` (serde tag `rule` = `"parts"`); engine
  `lines::Rule::Parts { part: String, total: bool }`; `lines::PartEnds { start: (f64, f64), end: (f64, f64) }`
  (normalised); `lines::PartsPlacement { Placed(Vec<Ends>), Unplaced(PartsUnplaced) }`; `lines::PartsUnplaced { Count {
  found: usize, wanted: usize }, NotFound, NoOutline }`; `lines::place_parts(mask: &Mask, spec: &LineSpec, model:
  Option<&[PartEnds]>, human: &[Option<NormEnds>], count: usize) -> PartsPlacement` (the mask type `place` takes).
- **Spots (CR34·U3):** `spots::PartsQuestion { name: String, side: LineSide }`; `spots::PartAnswer { start_x, start_y,
  end_x, end_y: f64 }`; `spots::PartsAnswer { name: String, side: String, found: Vec<PartAnswer> }`;
  `spots::accept_parts(mask: &Mask, answers: &[PartsAnswer]) -> BTreeMap<(String, String), Vec<PartEnds>>` (keyed by
  `(name, side)`; LC6 (e)); `ports::spots_input_text(names: &[String], parts: &[PartsQuestion]) -> String`;
  `ports::spots_schema()` gains `parts` (LC6 (d)).
- **Drawn lines (CR34·U3):** `layer::DrawnLine` gains `pub group: Option<String>` and `pub total: bool` (after
  `highlight`); research `place::drawn_view(guide: &DimensionGuide, lines: &[&GuideLine], geometry: &Json, values: &Json,
  lengths: &Json) -> Vec<DrawnLine>` (the drawn lines of one view with rows stacked, used by `compose_view` and every
  recompose); `place::plural(part: &str, n: usize) -> String` (LC6 (j)).
- **Points (CR34·U3):** the human points key of a part `"<line_id>:<i>"` (1-based); `illustration_points_set(&self, id:
  i64, line_id: i64, part: Option<u32>, a: (f64, f64), b: (f64, f64))` and `illustration_points_reset(&self, id: i64,
  line_id: i64, part: Option<u32>)` (the existing methods gain `part`); the desktop commands gain `part: Option<u32>`
  (after `line_id`); `PlaceLine` gains `pub part: Option<u32>`, `PlaceLineDto` gains `part: Option<u32>`.
- **Redraw (CR34·U3):** `redraw_values(&self, session_id: i64, item_id: i64, guide: &DimensionGuide, may_queue: bool) ->
  Result<(bool, bool)>` (changed, withheld; the arguments it takes today plus `may_queue`).
- **Card (CR34·U4):** `IllustrationCard` gains `pub captions: Vec<String>`; `IllustrationCardDto` gains `captions:
  Vec<String>`.
- **Form (CR34·U5):** kind `'decimal_list'` in `features/form/kinds.ts`; `apps/desktop/src/features/form/inputs/
  DecimalListInput.tsx` (`INPUTS.decimal_list`); phone kind `"decimal_list"` (`session_actions::kind_of`).
- **Research (CR34·U6):** descriptor key `"length_cm": true` (only on a guide length).
- **Tests:** suite `crates/testkit/tests/suite/cr34_decimal_list.rs`, `cr34_guide_fields.rs` (one `mod` line each);
  research engine `crates/research/tests/engine/cr34_lengths.rs`, `cr34_parts.rs`, `cr34_research.rs` (one `mod` line
  each); vitest `features/settings/__tests__/cr34_guide_fields.test.tsx`, `cr34_parts_editor.test.tsx`,
  `cr34_ai_filters.test.tsx`; `features/workspace/__tests__/cr34_parts_points.test.tsx`; `features/form/__tests__/
  cr34_decimal_list.test.tsx`; `phone/__tests__/cr34_list_step.test.tsx`; inline tests in `type_map.rs`, `values.rs`,
  `property_rules.rs`.

### 4.30 CR35 — the exported drawing's shape (v21, 2026-12-09, changelog E18)
- **Engine (CR35·U1):** in `crates/illustrate/src/compose.rs`: `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum
  Frame { AsDrawn, Ratio { width: u32, height: u32 } }`; `ComposeOptions` gains `pub frame: Frame` (after `max_edge`;
  `Default` = `Frame::AsDrawn`); `pub fn frame_size(width: u32, height: u32, max_edge: u32) -> (u32, u32)` (ES1 (b)).
- **Settings (CR35·U1):** in `crates/research/src/illustrator/config.rs`: `#[derive(Debug, Clone, Copy, PartialEq, Eq,
  Serialize, Deserialize, Default)] pub enum ExportShape` with variants and serde names `OneOne` `"1:1"` (`#[default]`),
  `FourFive` `"4:5"`, `TwoThree` `"2:3"`, `ThreeFour` `"3:4"`, `FourThree` `"4:3"`, `ThreeTwo` `"3:2"`, `AsDrawn`
  `"as_drawn"`; `ExportShape::ALL: [ExportShape; 7]` (that order), `as_str(self) -> &'static str`, `from_name(&str) ->
  Option<Self>`, `frame(self) -> psm_illustrate::compose::Frame`; `#[serde(default)] pub struct ExportSettings { pub
  shape: ExportShape }`; `IllustratorSettings` gains `pub export: ExportSettings` (after `max_corrections`). Slot key
  `illustrator.export.shape`.
- **Research (CR35·U1):** `place::webp(drawing: &RgbaImage, lines: &[DrawnLine], numbers: bool, frame: Frame) -> Vec<u8>`;
  `place::compose_view(guide, lines, drawing, cleared, placed, values, lengths, shape: ExportShape) -> Composed`;
  `Composed` gains `pub shape: ExportShape`; `place::store_export_shape(conn: &rusqlite::Connection, session_id: i64,
  view_id: i64, shape: ExportShape) -> Result<()>` and `place::stored_export_shape(conn: &rusqlite::Connection,
  session_id: i64, view_id: i64) -> Result<Option<ExportShape>>` (`None` when there is no row; an unknown stored name
  reads `AsDrawn`); `ResearchService::recomposed(…) -> Result<(Illustration, ExportShape)>`; `store_redrawn(&self, row,
  lines, shape: ExportShape, old_webp, reason)`.
- **Column (CR35·U1):** `illustrations.export_shape TEXT NOT NULL DEFAULT 'as_drawn'` (ensure step in
  `crates/infra/src/sqlite/ensure.rs` `ensure_guide_set_tables`, beside `lines_snapshot`).
- **Recompose (CR35·U2):** `IllustratorLive` gains `pub shape_seen: Option<ExportShape>`; `ResearchService::redraw_shape(
  &self, session_id: i64, guide: &DimensionGuide, shape: ExportShape) -> Result<bool>` (`pub(crate)`, in `actions.rs`;
  whether any illustration changed); `ResearchService::publish_under_way(&self, session_id: i64) -> Result<bool>`
  (`pub(crate)`, in `trigger.rs`).
- **Log lines (target `psm::illustrator`):** `illustrator.redrawn illustration=<id> reason=shape calls=0` (the existing
  `store_redrawn` line with reason `shape`; info); `illustrator.shape_changed shape=<shape>` (info, once per noticed
  change, never on a service's first turn); `illustrator.reshape_skipped illustration=<id> error=<e>` (warn). Documented in
  `docs/guide/05_working.md` §Where the logs are.
- **Window (CR35·U1):** `IllustratorSettings` (TS, `IllustratorSection.tsx`) gains `export: { shape: string }`; the
  select's `aria-label` `Exported shape`; constant `EXPORT_SHAPES` (value, label) in the order of §6 v21.
- **Tests:** engine `crates/illustrate/tests/engine/cr35_frame.rs` (`mod cr35_frame;`; C1, C2); research
  `crates/research/tests/engine/cr35_shape.rs` (`mod cr35_shape;`; C3 (or inline in `config.rs`), C4, C5, C7–C9); vitest
  `apps/desktop/src/features/settings/__tests__/cr35_exported_shape.test.tsx` (C6),
  `apps/desktop/src/features/workspace/__tests__/cr35_frame_shown.test.tsx` (C10).

### 4.31 CR36 — lines across what they measure, extension lines at the piece, sum lines (v22, 2026-12-09, changelog E19)
- **Engine (CR36·U1):** in `crates/illustrate/src/lines.rs`: `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default,
  Serialize, Deserialize)] #[serde(rename_all = "snake_case")] pub enum LinePlacement { #[default] Outside, Across }`;
  `LineSpec` gains `#[serde(default)] pub placement: LinePlacement` and `#[serde(default = "default_across_height")] pub
  across_height: f64` (0.5); `pub const EXTENSION_GAP: f64 = 0.25` (in ticks); `#[derive(Debug, Clone, PartialEq)] pub
  struct DrawnLayout { pub line: ((f64, f64), (f64, f64)), pub extensions: Vec<((f64, f64), (f64, f64))>, pub label_at:
  (f64, f64), pub label_deg: f64 }`; `pub fn drawn_layout(ends: &Ends, spec: &LineSpec, outline: PxBox, metrics:
  &Metrics, mask: Option<&Mask>) -> DrawnLayout` (`layout` unchanged). In `mask.rs`: `Mask::from_alpha(img: &RgbaImage)
  -> Mask` (alpha > 0). In `layer.rs`: `line_svg(width, height, margin, lines, numbers, outline, mask: Option<&Mask>)`.
- **Core (CR36·U2, U3):** in `crates/core/src/domain/dimension_guide.rs`: `#[derive(Debug, Clone, Copy, PartialEq, Eq,
  Serialize, Deserialize)] #[serde(rename_all = "snake_case")] pub enum LinePlacement { Outside, Across }`;
  `GuideLineSpec` gains `pub placement: Option<LinePlacement>`, `pub across_height: Option<f64>`, `pub sum_of: Vec<i64>`
  (serde: `placement`, `across_height` skipped when `None`, `sum_of` skipped when empty; all read through `Raw`);
  `GuideLineSpec::{placement(&self) -> LinePlacement, across_height(&self) -> f64, is_sum(&self) -> bool}`; `pub const
  DEFAULT_ACROSS_HEIGHT: f64 = 0.5`. In `crates/core/src/mechanisms/dimension_guide.rs`: `pub const SUM_SLOT_BASE: i64 =
  1 << 50` (above `GUIDE_SET_ID_BASE`, below 2^53 so the window's numbers stay exact).
- **Service (CR36·U3):** `DimensionGuideService::line_sum_add(&self, view_id: i64, dimension_ids: &[i64]) ->
  Result<DimensionGuide>`; `set_line_sum_add(&self, set_id: i64, view_id: i64, dimension_ids: &[i64]) -> Result<…>` (the
  type `set_line_add` returns). Edited with `line_set` / `set_line_set` at `(view_id, slot)`.
- **Commands (CR36·U3):** `dimension_guide_line_sum_add(view_id: CommandId, dimension_ids: Vec<CommandId>) ->
  DimensionGuideDto`; `dimension_guide_set_line_sum_add(set_id: CommandId, view_id: CommandId, dimension_ids:
  Vec<CommandId>) -> GuideSetViewDto`; bindings `dimensionGuideLineSumAdd`, `dimensionGuideSetLineSumAdd`.
- **Research (CR36·U2, U3, U5):** in `place.rs`: `pub fn line_keys(guide: &DimensionGuide, line: &GuideLine) ->
  Vec<String>` (a sum's members' keys in `sum_of` order, else `line_key`'s one); `pub enum SumValue { Missing(Vec<String>),
  UnknownUnit, Cm(f64) }` and `pub fn sum_value(guide, line, values: &ValuesSnapshot, lengths: &HashMap<String, Json>,
  labels: &HashMap<String, String>) -> SumValue` (`Missing` holds the missing members' names); `pub fn
  dimension_name(guide, dimension_id: i64, labels: &HashMap<String, String>) -> String` (label, else field label, else
  key); `pub fn sum_name(guide, line, labels) -> String`; `pub const LAYOUT_VERSION: i64 = 1`; `pub fn
  store_layout_version(conn, session_id: i64, view_id: i64, version: i64) -> Result<()>`; `pub fn
  stored_layout_version(conn, session_id: i64, view_id: i64) -> Result<Option<i64>>`; `pub fn settled_placements(…)`
  (stored geometry for lines that have it, `place_lines` with no answer for the others).
- **Column (CR36·U5):** `illustrations.layout_version INTEGER NOT NULL DEFAULT 0` (ensure step in
  `ensure_guide_set_tables`, beside `export_shape`).
- **Switch (CR36·U5):** `pub fn ensure_lines_across_and_sums(conn: &Connection) -> Result<()>` in
  `crates/infra/src/sqlite/ensure.rs`, called by `open_with_default_shape` after `ensure_guide_set_tables`; flag key
  `guide_lines_e19` in `settings` (value `done`).
- **Log lines:** `guide.lines_switched sums=<n> views=<v>` (target `psm::guide`, info, once ever, only when the switch
  wrote something); `illustrator.redrawn illustration=<id> reason=layout calls=0` (the existing `store_redrawn` line with
  reason `layout`). Documented in `docs/guide/05_working.md` §Where the logs are.
- **Window (CR36·U4):** `LineSpec` (TS) gains `placement?: 'outside' | 'across'`, `across_height?: number`, `sum_of?:
  number[]`; `placementOf(spec: LineSpec): 'outside' | 'across'`; `LineOps` gains `sumAdd: (viewId: number, dimensionIds:
  number[]) => Promise<DimensionGuide>`; test ids `guide-across-line`, `guide-extension`.
- **Tests:** engine `crates/illustrate/tests/engine/cr36_lines.rs` (`mod cr36_lines;`; C1–C5); inline in
  `crates/core/src/domain/dimension_guide.rs` (C6); suite `crates/testkit/tests/suite/illustrator/cr36_guide_lines.rs`
  (`mod cr36_guide_lines;` in `illustrator/mod.rs`; C7, C10, C18, C19); research `crates/research/tests/engine/
  cr36_lines.rs` (`mod cr36_lines;`; C8, C9, C11–C13, C20, C21); vitest `apps/desktop/src/features/settings/__tests__/
  cr36_line_editor.test.tsx` (C14–C17).

### 4.32 CR37 — a line with nothing to draw never blocks a drawing (v23, 2026-12-10, changelog E22)
- **Research `place.rs` (CR37·U1):** `pub fn has_value(guide: &DimensionGuide, line: &GuideLine, values:
  &ValuesSnapshot) -> bool`; `pub fn counts(guide: &DimensionGuide, line: &GuideLine, values: &ValuesSnapshot, marked:
  &HashSet<i64>) -> bool` (`has_value && !marked.contains(&line.id)`); `pub fn line_entry(line: &GuideLine) -> Json`
  (`{"line_id", "dimension_id", "spec"}`; `lines_snapshot` is the array of these, its text unchanged); `pub fn
  asked_line(lines: &[GuideLine], placed: &[(LineSpec, Placed)], counted: &[bool]) -> Option<usize>`; `compose_view(…,
  shape, marked: &HashSet<i64>)` (the marks last); `pub const LAYOUT_VERSION: i64 = 2`; `pub fn layout_outdated(version:
  i64, state: IllustrationState) -> bool`; `pub fn stored_not_on_piece(conn, session_id: i64, view_id: i64) ->
  Result<String>` (`'{}'` without a row); `pub fn store_not_on_piece(conn, session_id: i64, view_id: i64, text: &str) ->
  Result<()>`; `pub fn not_on_piece_lines(text: &str, guide: &DimensionGuide, lines: &[GuideLine]) -> HashSet<i64>` (the
  marks that apply, NV4 (b)); `pub fn kept_not_on_piece(text: &str, lines: &[GuideLine]) -> String` (NV4 (f)).
- **Column (CR37·U1):** `illustrations.not_on_piece TEXT NOT NULL DEFAULT '{}'` (ensure step in `ensure_guide_set_tables`,
  beside `layout_version`).
- **Service (CR37·U1):** `ResearchService::illustration_not_on_piece(&self, id: i64, line_id: i64) -> Result<()>`,
  `ResearchService::illustration_show_again(&self, id: i64, line_id: i64) -> Result<()>` (in `actions.rs`, beside
  `illustration_points_reset`).
- **Card (CR37·U2):** in `illustrator/api.rs`: `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct
  CardLine { pub line_id: i64, pub name: String }`; `IllustrationCard` gains `pub offer_not_on_piece: Option<CardLine>`,
  `pub left_out: Vec<CardLine>`; `IllustratorApi` gains `fn not_on_piece(&self, id: i64, line_id: i64) -> Result<()>` and
  `fn show_again(&self, id: i64, line_id: i64) -> Result<()>`.
- **Commands (CR37·U2):** `illustration_not_on_piece(id: CommandId, line_id: CommandId) -> ()`,
  `illustration_show_again(id: CommandId, line_id: CommandId) -> ()` (`commands/illustrations.rs`); `CardLineDto {
  line_id: Number, name: String }`; `IllustrationCardDto` gains `offer_not_on_piece` (skipped when `None`, specta
  optional) and `left_out` (skipped when empty, specta optional), as `captions`; bindings `illustrationNotOnPiece`,
  `illustrationShowAgain`; services `illustrationNotOnPiece(id, lineId)`, `illustrationShowAgain(id, lineId)` in
  `services/illustrations.ts`.
- **Window (CR37·U2):** `DimensionAction` gains `'not_on_piece'` (label `Not on this piece`); the left-out line's class
  `dimension-left-out` (card and large view).
- **Log lines:** `illustrator.redrawn illustration=<id> reason=not_on_piece calls=0` and `… reason=shown calls=0` (the
  existing `store_redrawn` line). Documented in `docs/guide/05_working.md` §Where the logs are.
- **Tests:** inline in `crates/research/src/illustrator/place.rs` (C1); research `crates/research/tests/engine/
  cr37_nothing_to_draw.rs` (`mod cr37_nothing_to_draw;`; C2–C8); inline in `apps/desktop/src-tauri/src/commands/
  illustrations.rs` and the command table of `lib.rs` `id2_c29c` (C9); vitest `apps/desktop/src/features/workspace/
  __tests__/cr37_not_on_this_piece.test.tsx` (C10, C11).

### 4.33 CR38 — a set's own views get their example drawing (v24, 2026-12-10, a defect)
- **Store port (CR38):** `Store::dimension_guide_set_of_view(&self, view_id: i64) -> Result<Option<i64>>` (the
  `set_id` of a `dimension_guide_set_views` row; `None` for any other id) in `crates/core/src/ports/store.rs` beside
  `dimension_guide_owner`; infra `guide::set_of_view(conn, view_id)` (`crates/infra/src/sqlite/guide.rs`, beside
  `owner`) and its `SqliteStore` impl.
- **Core service (CR38):** `DimensionGuideService::view_guide(&self, view_id: i64, set_id: Option<i64>) ->
  Result<DimensionGuide>` (public; today's private `draft_guide` renamed and widened by VS1; `drafts`, `draft_add` and the
  other `draft_guide` callers call it).
- **Research `setup.rs` (CR38):** `example_guide` calls `view_guide` (VS1); `example_photo(view_id, container_id) ->
  Result<Option<PathBuf>>` keeps its name and signature and follows VS2; `example_sources` and `example_use` follow VS4.
- **Desktop (CR38):** `view_draft_confirm` (`commands/view_setup.rs` ~710) reads its guide with `view_guide`.
- **Window (CR38):** `words.ts`: `export const NO_SHOT_PHOTO = 'invalid_value: the shot has no example photo'` (the
  refusal as the command reports it) and `exampleReason(NO_SHOT_PHOTO)` = §6 v24's words; `ViewsPage.tsx` `makeExample`
  turns that refusal into the page alert (VS5).
- **Log lines:** none new (the `view_setup.example` line of `master_plan_settings.md` §4.7, now also for a set's view).
- **Tests:** research `crates/research/tests/engine/cr38_set_view_examples.rs` (`mod cr38_set_view_examples;`; C1–C5);
  vitest `apps/desktop/src/features/settings/__tests__/cr38_set_view_example.test.tsx` (C6).

### 4.34 CR39 — a line beside the part it measures (v25, 2026-12-10, changelog E23)
- **Core `GuideLineSpec` (CR39·U1):** `#[serde(default, skip_serializing_if = "std::ops::Not::not")] pub beside: bool`
  (the deserializer's `Raw` gains `#[serde(default)] beside: bool`); `GuideLineSpec::is_beside(&self) -> bool` (`beside
  && placement() == Outside && direction == Straight`, BE1 (c)).
- **Engine `LineSpec` (CR39·U1, `crates/illustrate/src/lines.rs`):** `#[serde(default)] pub beside: bool`,
  `#[serde(default)] pub moved: bool`; `pub fn other_side(side: Side) -> Side` (Left↔Right, Top↔Bottom);
  `stacked_rows` (`layer.rs`) per BE5.
- **Research `place.rs` (CR39·U1):** `pub const DEAD_ZONE_TENTHS: (u32, u32) = (4, 6)` (BE2 (d)); `pub fn reach(silhouette: &Mask, side: Side) ->
  Option<f64>` (BE2 (c), the cross-axis position of where the piece reaches furthest); `pub fn landed_side(silhouette:
  &Mask, spec: &LineSpec, placed: &Placed) -> Side` (BE2); `pub fn land(spec: &mut LineSpec, side: Side)` (BE3 (c));
  `place_lines`, `settled_placements`, `geometry_json`, `placements_from` per BE3–BE4.
- **Research `setup.rs` (CR39·U2, U3):** `ExampleLine` gains `pub side: LineSide` (the side the line is drawn on on the
  example drawing, BE6); `published_drawn` draws on it and becomes `pub` (its lines are what As published draws; C9 reads them); `line_move` keeps `beside` (BE9 (f)); `SETUP_INSTRUCTION`
  (the constant of §6 v25, replacing the literal at ~1488); `SetupAnswer` gains `#[serde(default)] pub beside: bool`;
  `setup_schema()` gains `"beside": {"type": "boolean"}`, listed in `required` (BE9).
- **Research `actions.rs` (CR39·U2):** `place::side_free(spec: &serde_json::Value) -> serde_json::Value` (the spec JSON
  without `beside`, `side`, `row`, `number_side`); `redraw_lines` uses it for XC.4's re-ask and BE7 (c)'s published skip,
  and gains a `published: bool` parameter (`trigger.rs` `scan_session` passes its `published`).
- **Drafts (CR39·U3):** `LineDraft.beside: bool`, `NewDraft.beside: bool` (serde default false), `DraftPatch.beside:
  Option<bool>`, `DraftProposal.beside: bool` (serde default false); column `dimension_line_drafts.beside INTEGER NOT
  NULL DEFAULT 0` (ensure step in `ensure_view_setup_tables`, as `last_proposal`); `draft_confirm` per BE9 (e).
- **Commands (CR39·U3):** `LineDraftDto.beside: bool`, `NewDraftDto.beside` (optional, default false), `DraftPatchDto.beside:
  Option<bool>`; bindings regenerated.
- **Window (CR39·U3):** `lineModel.ts` `PageLine.beside: boolean`; `type SideChoice = Side | 'beside'`; `LineCard`'s
  `onSide: (side: SideChoice) => void`; `words.ts` `besideHint(fallback: Side): string` (§6 v25).
- **Log lines:** none new; a switch's recompose is the existing `illustrator.redrawn … reason=lines calls=0`.
- **Tests:** inline in `crates/core/src/domain/dimension_guide.rs` (C1); inline in `crates/research/src/illustrator/
  place.rs` (C2); engine `crates/illustrate/tests/engine/cr39_rows.rs` (`mod cr39_rows;`; C3); research
  `crates/research/tests/engine/cr39_beside_the_part.rs` (`mod cr39_beside_the_part;`; C4–C10); vitest
  `apps/desktop/src/features/settings/__tests__/cr39_beside_the_part.test.tsx` (C11–C12).

### 4.35 CR40 — where lines cross, the guide line is cut (v26, 2026-12-10, changelog E24)
- **Engine module (CR40·U1, new `crates/illustrate/src/cross.rs`, `pub mod cross;` in `lib.rs`):**
  `pub const CROSSING_CLEARANCE: f64 = 2.0` (line weights each side of the crossed stroke, XG4 (a));
  `pub const MIN_PIECE: f64 = 4.0` (line weights, XG4 (d)); `pub const MIN_CROSSING_SIN: f64 = 0.17` (XG2 (b));
  `pub const SAME_LENGTH: f64 = 1.0` (px, XG3 (a)); `pub type Seg = ((f64, f64), (f64, f64))`;
  `pub struct NumberBox { pub centre: (f64, f64), pub half: (f64, f64) }`;
  `pub struct Extension { pub whole: Seg, pub pieces: Vec<Seg> }`;
  `pub struct LineStrokes { pub extensions: Vec<Extension>, pub dimension: Vec<Seg>, pub ticks: Vec<Seg>, pub number:
  Option<NumberBox> }`; `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum CrossingKind { ExtensionExtension,
  ExtensionDimension, ExtensionNumber, DimensionDimension }`; `pub struct Crossing { pub kind: CrossingKind, pub lines:
  (usize, usize), pub cut: Option<usize>, pub at: (f64, f64) }` (`lines` = input indices, smaller first; `cut` = the
  index whose extension is cut); `pub struct Strokes { pub lines: Vec<LineStrokes>, pub crossings: Vec<Crossing> }`
  (one `LineStrokes` per input line, empty for an unplaced one); `pub fn strokes(width: u32, height: u32, lines:
  &[DrawnLine], numbers: bool, outline: PxBox, mask: Option<&Mask>) -> Strokes` (XG1–XG4).
- **Engine `layer.rs` (CR40·U1):** `line_svg` draws each extension's `pieces` from `cross::strokes` (XG5); nothing else
  of its output changes.
- **Engine `cross.rs` (CR40·U2):** `#[derive(Debug, Clone, PartialEq, Eq)] pub struct LinePair { pub first: String, pub
  second: String, pub side: Option<Side> }` (`first`/`second` = `spec.id`s); `pub fn pairs(width: u32, height: u32,
  lines: &[DrawnLine], numbers: bool, outline: PxBox, mask: Option<&Mask>) -> Vec<LinePair>` (XG7).
- **Research `place.rs` (CR40·U1, U2):** `LAYOUT_VERSION` = 3; `layout_outdated(version, state)` = `version < 3` (XG6);
  `Composed` gains `pub crossings: Vec<psm_illustrate::cross::LinePair>` (filled by `compose_view`, XG8 (a)).
- **Research `setup.rs` (CR40·U2):** `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)] pub struct Crossing {
  pub first: i64, pub second: i64, pub first_name: String, pub second_name: String, pub side: Option<psm_illustrate::
  lines::Side> }`; `TryResult` gains `pub crossings: Vec<Crossing>`; `ResearchService::example_crossings(&self, view_id:
  i64, set_id: Option<i64>) -> Result<Vec<Crossing>>` (XG8).
- **API (CR40·U2):** `IllustratorApi::example_crossings(&self, view_id: i64, set_id: Option<i64>) ->
  Result<Vec<Crossing>>` (`api_impl.rs` forwards; `BlockingFinish` in `lib.rs` answers `Ok(vec![])`).
- **Commands (CR40·U2, `commands/view_setup.rs`):** `#[derive(Serialize, Type)] pub struct CrossingDto { first: Number,
  second: Number, first_name: String, second_name: String, side: Option<String> }` (`"top"`, `"bottom"`, `"left"`,
  `"right"`); `TryResultDto.crossings: Vec<CrossingDto>`; `view_example_crossings(view_id: CommandId, set_id:
  Option<CommandId>) -> Result<Vec<CrossingDto>, CommandError>` (registered in both command lists of `lib.rs`);
  bindings regenerated.
- **Window (CR40·U2):** `services/viewSetup.ts` `viewExampleCrossings(viewId, setId)` and `type Crossing =
  CrossingDto`; `readGuard.ts` lists `viewExampleCrossings` under READ; `keys.ts` `qk.viewCrossings(viewId, setId) =
  ['view', 'lines', viewId, setId, 'crossings']` (under the `['view', 'lines', viewId]` prefix every line change already
  invalidates); `reads.ts` `reads.viewCrossings(viewId, setId)`; `words.ts` `crossingSide(side): string`,
  `exampleCrossingNote(c: Crossing): string`, `tryCrossingNote(c: Crossing, n: number, m: number): string` (§6 v26);
  `TryOnPanel.tsx` `crossingRows(tried: readonly TryResult[]): { crossing: Crossing; n: number }[]` (XG9 (c)).
- **Log lines:** none new; the recompose is the existing `illustrator.redrawn … reason=layout calls=0`.
- **Tests:** engine `crates/illustrate/tests/engine/cr40_crossings.rs` (`mod cr40_crossings;`; C1–C4, C6); research
  `crates/research/tests/engine/cr40_cut_at_crossings.rs` (`mod cr40_cut_at_crossings;`; C5, C7); vitest
  `apps/desktop/src/features/settings/__tests__/cr40_crossings.test.tsx` (C8–C9).

### 4.36 CR41 — saved lines reach drawings without a restart (v27, 2026-12-11, a defect; changelog E25's last sentence)
- **Research (`illustrator/trigger.rs`):** `IllustratorLive.guide_saved: BTreeSet<String>`; `ResearchService::
  illustrator_guide_saved(&self, item_type: &str)` (LN2); `illustrator_scan` adds the saved types' sessions.
- **API:** `IllustratorApi::guide_saved(&self, item_type: &str)` (`api_impl.rs` forwards to
  `illustrator_guide_saved`; `BlockingFinish` in `apps/desktop/src-tauri/src/lib.rs` records it).
- **Commands:** `commands/dimension_guide.rs` `guide_save` (the 23 saves; the 5 reads keep `guide`);
  `view_draft_confirm`, `view_line_move` call `guide_saved` (LN1). No new command, DTO or binding.
- **Infra:** index `items_item_type ON items(item_type)` in `ensure_illustrator_tables` (LN4).
- **Log line:** `illustrator.guide_saved item_type=<Debug> sessions=<n>` (§6 v27).
- **Tests:** testkit `crates/testkit/tests/suite/illustrator/cr41_lines_reach_drawings.rs` (`mod
  cr41_lines_reach_drawings;`; C1); desktop inline `mod va3a_command_tests` in `apps/desktop/src-tauri/src/lib.rs`
  (`cr41_c2*`; C2).

### 4.37 CR42 — confirming the publish approves the drawings (v27, 2026-12-11, changelog E25)
- **Core mechanism (`mechanisms/illustrations.rs`):** `pub fn sendable(state: Option<IllustrationState>, has_webp:
  bool) -> bool`; `pub fn not_ready(state: Option<IllustrationState>, has_webp: bool) -> bool` (PA1; `not_checked`
  retired).
- **Core domain (`domain/publish.rs`):** `PublishPreviewItem.drawings_approved_now: usize`, `drawings_flagged_now:
  usize`, `drawings_not_ready: usize` (`drawings_not_checked` retired); `#[derive(Debug, Clone, PartialEq, Eq,
  Default)] pub struct PublishApprovals { pub kept: Vec<FrozenIllustration>, pub approved_now: Vec<i64>, pub
  flagged_now: usize }`.
- **Core port:** `StoreTx::illustrations_approve_for_publish(&mut self, sent: &[FrozenIllustration], at: i64) ->
  Result<PublishApprovals>` (PA3; implemented by `SqliteTx`); `PublishDrawings` keeps `webp_path` only.
- **Core service (`services/publish.rs`):** `drawing_partition` returns the sent list and the three counts; `confirm`
  freezes `PublishApprovals.kept`, then emits `IllustrationsChanged` and logs (PA4).
- **Infra:** ensure-step column `illustrations.approved_by TEXT` (`ensure_illustrator_tables`, `has_column` guard).
- **Research:** `set_approved(true)` writes `approved_by='hand'`; `IllustrationCard.approved_by_publish: bool` (U2).
- **Integrations:** `IllustratorPublishDrawings::needs_approval` removed.
- **Commands:** `PreviewItemDto.drawings_approved_now`, `drawings_flagged_now`, `drawings_not_ready` (each
  `skip_serializing_if = "is_zero"`, `#[serde(default)]`, specta `Number`), `drawings_not_checked` removed;
  `IllustrationCardDto.approved_by_publish: bool` (U2); bindings regenerated.
- **Window:** `PublishPopover.tsx` `drawingsLine`, the Check condition; `lib/query/bridge.ts` `illustrations_changed`
  entry (also the kept `publishPreview` keys holding the session) and its header table; `DimensionCard.tsx` `pillOf`.
- **Log line:** `publish.drawings_approved session=<id> approved=<n> flagged=<m>` (§6 v27).
- **Tests:** core inline `mechanisms::illustrations` (C1, the re-derived `id4_c6a`); testkit
  `crates/testkit/tests/suite/illustrator/cr42_publish_approves.rs` (`mod cr42_publish_approves;`; C2–C6 new rows, C8)
  and the re-derived `id4_publish.rs` tests; vitest `features/publish/__tests__/id4_publish_line.test.tsx`
  (re-derived, C7(a)–(e)), `features/publish/__tests__/cr42_publish_bridge.test.tsx` (C7(f)),
  `features/workspace/__tests__/cr42_card.test.tsx` (C9).

### 4.38 CR43 — Place points with parts, and the crossing note's names (v28, 2026-12-11, changelog E26, defects)
- **Research (`illustrator/place.rs`):** `pub fn line_name(guide: &DimensionGuide, line: &GuideLine, labels:
  &HashMap<String, String>) -> String` (moved from `actions.rs`'s private `line_name`, body unchanged; PX4 (a)).
- **Research (`ResearchService`):** `fn field_labels(&self) -> Result<HashMap<String, String>>`
  (`DimensionGuideService::fields()`, key → label). It is used by `illustration_points_get`, `lines_on_example` and
  `try_on`, and visible within the crate.
- **Research (`illustrator/actions.rs`):** `illustration_points_get`'s `Placed::Parts` branch (PX2).
- **Research (`illustrator/setup.rs`):** `lines_on_example` and `try_on` name lines with `place::line_name` and
  `field_labels()` (PX4 (b)).
- **Window (`features/workspace/PlacePoints.tsx`):**
  - `export function shownRect(box: { width: number; height: number }, natural: { width: number; height: number }):
    Box` (PX1 (a));
  - the element `.place-frame` (PX1 (b)), with a `ResizeObserver` on `.place-surface` (PX1 (c));
  - a `told` state and a `status` line (`role="status"`, in `.dimension-stage-notes`; PX3).
- **Window (`features/workspace/workspace.css`):** the `.place-surface` size rules, plus `.place-frame { position:
  absolute }` holding the `img` (100% × 100%), `svg.place-lines` and `.place-handle`.
- **No command, DTO, binding, schema or log line.**
- **Tests:**
  - research `crates/research/tests/engine/cr43_place_points_parts.rs` (`mod cr43_place_points_parts;`; C1–C2);
  - vitest `apps/desktop/src/features/workspace/__tests__/cr43_place_points.test.tsx` (C3–C4).

## 5. Contracts (stand in for the mechanism inventory; plans implement them verbatim)

### HD — The session header does not move (A35 (9))
**HD1 One session's row.** `SessionsService::row(id)` returns exactly the `SessionRow` that `list(ListFilter::All, None)`
returns for `id` (every field: counts, `status`, `label` incl. the remote-item and cleared rules MC-H3.7/MC-H3.7A and
`WaitingForEditor`, `progress`, `arranged`, cover, `publish`, `changes`), computed from that session's own records:
`Store::session_list_record(id)`, the remote inputs of that one row, and whether it is cleared. `None` for the
Unassigned session (1) and for an unknown id. The header reads its identity (name = item type, else title; SKU;
arranged; archived = label `archived`; `changes`) and the open session's publish label from `session_row` only, on open
and again on `sessions_changed` and publish progress; nothing in the header waits on `sessions_list`.
**HD2 Slots.** For a session ≠ 1 the header's action group (`.header-actions`) renders, **from the first frame**, the
same sequence of children whatever has or has not arrived: … `HistoryButtons`, `ConversationsButton`, bell, Settings,
Details (`data-header-slot="details"`), the **arrange slot** (`data-header-slot="arrange"`, class
`header-slot-arrange`), the **output slot** (`data-header-slot="output"`, class `header-slot-output`: Export when no
integration, Publish when one; empty while `integrationKind` is unknown), the ⋯ menu (`data-header-slot="menu"`). The two
slot classes have a fixed CSS `width` and `flex: none`; their content never changes their width (text truncates with an
ellipsis). The arrange slot holds "Arranged — next" / "Arranged ✓ — next" / "Next to review (n left)" once the row and
the research overview are known; before that, and for an archived session, it is empty (the button is not rendered;
the slot keeps its width). `PublishProgress` moves to the **first** child of `.header-actions` (left of the disk
warning), so its appearance moves nothing to its right. The Unassigned session's header is unchanged (known from the id
at once).
**Invariant HD.** For a session ≠ 1, the list of `data-header-slot` values of `.header-actions`'s children, and the
number of children after Details, are the same at the first render and after every read has answered; no read of the
whole sessions list decides what the header shows.

### BP — Publishing a selection (A35 (8); amends 07 §Publish, 07A MC-10, 04 S-H)
**BP1 Path.** "Review & publish N" (`BatchBar`) opens `PublishPopover` with `modal` and the N selected session ids in
the order of the selection (as today's `[...selected]`). No form opens; `getForm` and `getSessionView` are not called
for it. The popover is the safeguard (H1): it shows, per item, its heading (BP2), photos, details count, withheld
suggestions, conflicts and "Research is still running…", exactly as it does for one session; Confirm calls
`publishConfirm(ids, summary, shown)` once for all N (MC-10's one transaction, unchanged). After a confirmed publish
the dialog closes, the selection is cleared and the list reloads. **Cancel** (or Esc) closes the dialog with no call
and **keeps the selection**. The single-session Publish (header, row) is unchanged.
**BP2 Heading.** Each preview item carries `name` (item type, else title) and `sku`; the popover heads each item block
"<name> · <sku>" (`data-session=<id>` as today). Order of items = the order asked.
**BP v15 (2026-12-08, changelog E13 (1)).** "Review & publish N" counts and opens only the publishable selected rows
(BA5–BA6). See "v15 notes on other contracts".

### SP — AI spending (A35 (7); MC-A8, MC-A9, MC-A11)
**Amended v2 (2026-11-29, changelog A35 follow-up (11) "paid AI cost stays counted"; CR4·U2):** SP1, SP2, SP4, SP5,
SP6 and the invariant below are replaced by their **v2** paragraphs that follow SP6; SP3 stands. The v1 text stays for
the record of what CR1 built. Cause (backlog `CR1_quick_fixes.md`, first note): deleting a session deleted the runs the
v1 report joined every ledger row to, and today's spend read `research_calls`, so both dropped; and `sessions`,
`research_runs`, `research_calls` reuse the newest deleted ids (no `AUTOINCREMENT`), so a ledger row keyed only by ids
can be overwritten or adopted.

**SP1 Ledger.** `CREATE TABLE IF NOT EXISTS research_call_costs (call_id INTEGER PRIMARY KEY, run_id INTEGER NOT NULL,
stage TEXT NOT NULL, started_at INTEGER NOT NULL, cost_micro_usd INTEGER NOT NULL)`. Retention (MC-A11) never deletes
from it (it holds no request, response or image). `schema::ensure` backfills it after creating it: `INSERT OR IGNORE
INTO research_call_costs SELECT id, run_id, stage, started_at, cost_micro_usd FROM research_calls` (idempotent: a
second run adds nothing).
**SP2 Write rule.** Every transaction that sets or changes a call's `cost_micro_usd` (today: the three
`add_run_cost` sites of `gateway.rs`) also upserts that call's ledger row from the call row (`ON CONFLICT(call_id) DO
UPDATE SET cost_micro_usd = excluded.cost_micro_usd`). **Invariant SP.** For every `research_calls` row the ledger row
has the same `run_id, stage, started_at, cost_micro_usd`; for every run, Σ ledger(run) ≤ `research_runs.cost_micro_usd`,
equal for every run whose calls all still exist.
**SP3 Sources.** By the run's trigger: `auto`, `manual`, `follow_up`, `arranged`, `look` → **Research**; `write` →
**Writer**; `browse` (Ask AI, visual search) → **Search window**. (`look` = "Look again", photo looks of stages 1 and 6:
research stages, shown in "What research saw".)
**SP4 Periods.** A ledger row belongs to **today** when the local calendar date of `started_at` (the Mac's time zone at
evaluation, `chrono::Local`; MC-4 calendar dates, never "now − 24 h") is today's; to **this month** when its local year
and month are today's; to **total** always. So `today.total` equals MC-A8's today's spend over the same calls.
**Earlier runs:** `earlier(run) = run.cost − Σ ledger(run)` when > 0 (only runs whose calls the retention deleted before
this version); dated by the run's `started_at`, else `queued_at`, with the same rule; counted in that period's
`total_micro_usd`, in its source, and in `earlier_micro_usd`, never in a stage.
**SP5 Report.** Per period: `total_micro_usd` = Σ sources = Σ stages + `earlier_micro_usd`; `by_source` always the three
sources in the order Research, Writer, Search window (zeros kept); `by_stage` the stages with a non-zero sum, in the
order of `Stage` (observe, find, read, compare, labels, condition, decide, write). `sessions` = the 5 sessions with the
greatest total (ledger + earlier, every source), greater first, ties by session id ascending, zero totals left out,
sessions whose row no longer exists left out; `name` = item type, else title. Money is integer micro-USD (MA15).
**SP6 Display.** `money()` (moved, unchanged): "$<USD with 2 decimals>", and "< $0.01" for 1–9 999 micro-USD. The
research panel shows "Cost <money>" for the latest research run (`RunView.cost_micro_usd` = `research_runs.cost`).

**SP1 v2 Ledger.** `research_call_costs (id INTEGER PRIMARY KEY, call_id INTEGER UNIQUE, run_id INTEGER, session_id
INTEGER, deleted_session INTEGER, source TEXT NOT NULL, stage TEXT, started_at INTEGER NOT NULL, cost_micro_usd INTEGER
NOT NULL)`. `call_id`, `run_id`, `session_id` name a call, run, session **only while that row exists** (NULL after);
`deleted_session` is a number given when the session was deleted (SP2A), never an id; `stage` NULL = an earlier run's
remainder. Retention never deletes a row (MC-A11). **Backfill, once**, inside the `schema::ensure` that creates this
shape (the table absent, or in the v1 shape: rebuilt in one transaction, guarded by the absence of the `source`
column); a later ensure changes nothing:
1. each v1 row is copied: its run is **kept** when `research_runs` has that id and the row's `started_at` ≥ the run's
   `queued_at` (a run id reused after a delete is newer than the row), giving `run_id`, `session_id` = the run's,
   `source` = SP3 of the run's trigger; otherwise `run_id`, `session_id` NULL and `source` `research` (an orphan: its
   run is gone, so its source and session cannot be known; it counts in every period and stage, in no session entry);
   `call_id` is kept when `research_calls` has that id with the same `run_id`, else NULL; `stage`, `started_at`, cost
   copied;
2. each `research_calls` row with no ledger row gets one as SP2 v2 writes it (the path of a database that never had the
   ledger);
3. each run whose `cost_micro_usd` exceeds the sum of its rows gets one row `(call_id NULL, run_id, session_id, source
   SP3, stage NULL, started_at = the run's started_at, else queued_at, cost = the difference)` (v1's "earlier runs").
**SP2 v2 Write rule.** Every transaction that sets or changes a call's cost (the gateway's `record_call_cost` sites,
unchanged) upserts its row from the call **and its run**: `(call_id, run_id, session_id = the run's, source = SP3 of the
run's trigger, stage, started_at, cost)`, `ON CONFLICT(call_id) DO UPDATE SET cost_micro_usd`. The source is fixed when
written (a run's trigger only ever changes among Research triggers: `run_again` → `manual`).
**SP2A v2 Detaching** (nothing else deletes a ledger row or changes its source, stage, date or cost):
(a) **retention**: `store::delete_call` sets the row's `call_id` NULL in the transaction that deletes the call;
(b) **Delete session** (`session_delete.rs`, inside its transaction, when the table has the `deleted_session` column):
`n` = 1 + the greatest `deleted_session` (0 when none), read in that transaction; `UPDATE research_call_costs SET
call_id = NULL, run_id = NULL, session_id = NULL, deleted_session = n WHERE run_id IN (<the session's runs>) OR
session_id = <the session>`. Why the ledger is detached, not deleted: it holds money only (no photo, request, response,
text or image), A35 (11) says that cost has been paid, and once detached no column names the deleted session, its runs
or its calls, so A17's rule "nothing left pointing at a session that no longer exists" and its schema check hold
unchanged; the header comment of `session_delete.rs` says this.
**SP4 v2 Periods.** The report **and today's spend for the day limit** read **all** ledger rows (detached included),
nothing else: a row belongs to today / this month / total by the local calendar date of its `started_at` (unchanged
rule, `chrono::Local`, MC-4). A row with `stage` NULL counts in its period's `total_micro_usd`, its source and
`earlier_micro_usd`, never in a stage. MC-A8's today's spend = Σ cost of the ledger rows whose local date is today = the
report's `today.total_micro_usd` (the same rows).
**SP5 v2 Report.** Per period as v1 (Σ sources = Σ stages + `earlier_micro_usd`; three sources in order, zeros kept;
non-zero stages in `Stage` order). `sessions`: one entry per live `session_id` that is a row of `sessions` (name = item
type, else title; sku) and one per `deleted_session` number (`session_id: None`, `name` `""`, `sku` `""`); total = Σ the
entry's rows; zero totals left out; rows with neither column, and a `session_id` not among the sessions rows, count in
the periods only; the 5 greatest, greater first, ties: live entries by session id ascending, then deleted entries by
deletion number ascending.
**SP6 v2 Display.** As v1, plus: a `sessions` entry with `session_id` null shows the text "Deleted session <money>" and
is not a button (nothing opens); a live entry stays the button that opens the session.
**Invariant SP v2.** Every non-NULL `call_id`, `run_id`, `session_id` of the ledger names an existing row; for every
existing call the row with its `call_id` has the same `run_id`, `stage`, `started_at`, cost; for every run, Σ the rows
with its `run_id` = its `cost_micro_usd`; deleting a session or expiring calls never changes the total, any source or
any stage of any period, nor today's spend.

### ZM — Zoom with the trackpad (A35 (3); trust rule guide 03)
**ZM1 Photos** (`components/zoom/zoom.ts`; every zoomable photo: the search window's side photo, the form's large view,
a mention's preview). `wheelAction(event {dx, dy, ctrlKey, metaKey}, view, gestureActive) ->` the first that holds:
(1) `gestureActive` → `swallow` (prevent default, no change; WebKit sends wheel and gesture events for one pinch, the
gesture wins); (2) `ctrlKey || metaKey` → `zoom` by `exp(−dy · PINCH_PER_PX)` around the pointer (`zoomAround`), prevent
default; (3) `view.scale > 1.001` → `pan`: `keepInside({scale, x: x − dx, y: y − dy})` (two fingers move the zoomed
photo), prevent default; (4) else `pass`: no change and **no** `preventDefault` (the form or panel under it scrolls).
`gesturestart` (point p) → gesture starts from the current view, anchor p; `gesturechange {scale s}` →
`zoomAround(start view, start.scale · s, p)`; `gestureend` ends it; all three prevent default. Listeners are on the
photo's own element only, so a gesture acts on the container under the pointer only. Unchanged from A18: click zooms to
2.5× on the spot, double-click fits, drag pans, `PHOTO_MAX_ZOOM` 6, a new photo starts fitted, `keepInside` bounds.
A plain mouse wheel no longer zooms (it scrolls, or pans a zoomed photo); ⌘/ctrl + wheel zooms.
**ZM2 Pages.** Each page webview gets WebKit's own trackpad magnification (pinch around the pointer; two-finger scroll
moves the magnified page): `allow_magnification` calls `Webview::with_webview` and, on macOS, sends
`setAllowsMagnification: YES` to the `WKWebView` that `PlatformWebview::inner()` returns, then reads
`allowsMagnification` back and logs it. No script is injected for it, no capability changes, no IPC: the page stays
unable to call any command. The toolbar/menu zoom (`search_web_zoom` → page zoom) is unchanged. CR2·U1 task 0 grounds
the two API facts in the installed source (`~/.cargo/registry/src/*/tauri-2.12.5/src/webview/mod.rs`: `with_webview`,
`PlatformWebview::inner` on macOS) and records the citation in the handoff. **Fallback** (the API is absent or
`inner()` is not a `WKWebView`): `allow_magnification` logs `allowed=unavailable` and does nothing; pages keep the
toolbar zoom; nothing else is added (no script, no `postMessage`, no capability); the handoff says so and the owner is
told in the narrative.
**Invariant ZM.** No capability names `search-web-*` or a remote URL; the only script a page frame runs is
`page_popups.js` (reads nothing, calls nothing in the app); a photo gesture changes only the photo under the pointer.

### RL — Research links open in the search window (A35 (2); replaces A6's "open in the default browser")
**RL1 Click.** A research source link (AI popover, AI review tab, research panel step) is a `ResearchLink`: a plain
click calls `search_window_open_url(sessionId, url)`; a click with ⌘ (`metaKey`) calls `openExternal(url)` (default
browser, as before). A non-web address is plain text (as `ExternalLink`). A refusal `no_photo` falls back to
`openExternal(url)` with no toast; any other refusal shows the toast "Could not open the link: <message>". Without a
`sessionId` (none in scope) it behaves as `ExternalLink`.
**RL2 Command.** `search_window_open_url(session_id, url)`: the URL must pass the command's `web_url` check (http/https
and `allowed_navigation`), else refusal `not_a_web_page`; nothing opens. Window **open** → it is brought forward
(unminimised, focused) and the event `search_open_url {session_id, url}` is emitted; the pinned photo is unchanged.
Window **closed** → it opens on `pin_for_url(photos)` (the first Main photo by MC-5 order, else the first unreviewed
photo, else the first Condition photo; none → refusal `no_photo`) with the route
`index.html#/search/<sid>/<photo>?url=<encodeURIComponent(url)>`. The window: a route `url` → its first tab is a page tab
navigated to the URL (`search_web_go`, TS `goTo`), **no** Lens search starts (`startLens` not called); the event → a new tab, current, navigated to the URL;
an event for another session is ignored. The page loads under the same navigation rule as any page (trust rule).

### SL — The source link of what was taken from a page (A35 (1))
**SL1 Setting and eligibility.** `research.source_link_key` names one shop field (`""` = none). `eligible(d)` = `d` is a
shop field (integration ≠ `core`), `writable`, and `core_type ∈ {Text, Url, Tags}` (Text = a single line without
choices; Url = a link; Tags = a list of single-line text **or of links**, SL5). `search_source_field(sid)` returns the
field with `kind` `list` (Tags) or `single` (Text, Url), or `None` when the key is empty, not a definition of the
session's item, or not eligible. No field → no Keep link and no question.
**SL2 Rule** (`keep_link`, total over eligible types; `u = page_address(url)` = the URL with its `#fragment` removed,
otherwise verbatim):
| Field type | Current value | Result |
|---|---|---|
| Tags | none | write `[u]`, `added` |
| Tags | list without an element equal to `u` (compared after `page_address` of each element) | write list + `u` at the end, `added` |
| Tags | list with such an element | `already`, nothing written |
| Text / Url | none | write `u`, `added` |
| Text / Url | a value whose `page_address` ≠ `u` | write `u`, `replaced` |
| Text / Url | a value whose `page_address` = `u` | `already`, nothing written |
| any other type | — | `NotEligible` |
**SL3 Write.** `AttributesService::keep_link` writes through `set_value(…, Provenance::Human)`: a person's edit, one undo
step of the session's history (MC-30). It answers `previous` (the stored JSON text the field held, `None` when empty) so
the window's toast Undo uses `search_put_back` as Put in does. Refusal `source_link_unavailable` (no setting, unknown
key, not eligible) writes nothing.
**SL4 Ask once per page.** Scope: one search window (its React state; closing the window forgets it). Key:
`page_address(tab URL)` (so two tabs on one page share it; a different page, or the same page with another query, is
another key). A page is **asked** once any of these happened for its key: the question was answered (Keep link or No) or
dismissed, or Keep link was pressed. The question shows when, on a **keepable** page (`nav_kind` = `Other`: not Google's
search, Lens, consent or sorry pages), a Put in (selected text, or a value from an Ask AI answer) succeeded, or an Ask AI
"Fill fields" call wrote ≥ 1 suggestion, and the key is not asked, and a source field exists, and the field does not
already hold the address (Tags: an element equal to it; single: equal). Keep link is enabled only on a keepable page.
**SL5 Lists of links.** Shopify `list.url` maps to `CoreType::Tags` (was `Reference`, never written): its value is a
JSON array of strings both ways (`from_platform_string` and `to_platform_string` of Tags), and the write keeps the
definition's own `platform_type` (`adapter.rs` metafield `type`), so Shopify receives a `list.url` value. Amends the
`list.url` row of 07A MC-13 in effect (§8).

### PN — Photo numbers (A35 (4))
**PN1.** A session's photos numbered in the MC-5 display order (`displayOrder`): Main by position, then unreviewed by
`captured_at` then id (both numbered `1`…`n` together, as they publish in Main), then Condition by position numbered
`C1`…`Cn`; null positions last by id; Deleted photos get no number. The TS `photoNumbers` and the Rust `form_labels`
give the same labels for the same photos (the same fixture in both test rows). Numbers are computed from the current
photos each time they are shown; nothing stores a number.

### PM — Photos the AI mentions (A35 (5); 08A §9 amendment, 08B MC-A4 amendment)
**PM1 Storage.** A mention of a photo in any stored text research or the writer produces (step summaries and details,
`ai_reason`, product-note observations, writer findings and questions) is the token `[[photo:<photo id>]]`. Nothing
stored names a photo by a position, a call index or a bare id.
**PM2 Labels in calls.** Every model call that lists photos gives each its `label` = its PN1 label at the run's start
(Observe and Condition: `photos[i].label` beside today's `index`; Labels: the one photo's label; Decide: the labels of
each field's evidence photos, EK3; the writer: an observation's photo as `[photo C<n>]`). Each stage's instructions
include `MENTION_RULE` = "Refer to a photo only as [photo <label>], with the label given in `photos`." The call's table
`label → photo id` is built from the same list for Observe, Condition and Labels; for Decide and the writer (whose texts
may name any photo of the piece) it is the PN1 labels of every photo of the session at the run's start.
`INSTRUCTIONS_VERSION` becomes 4 (so units are not reused across the
change, MC-A7).
**PM3 Model output.** On commit, `map_mentions(text, table)` replaces each `[photo <label>]` (the word `photo` in any
case, one space, a label of the table; brackets required) by `[[photo:<id>]]`; a bracketed label not in the table becomes
the words "a photo"; text outside brackets is unchanged; an existing token is left as it is. Our own step texts write the
token directly (e.g. "Read the marking on [[photo:<id>]]", "[[photo:<id>]]: <PHOTO_REMOVED>").
**PM4 Old runs.** At read (`StepView`), `legacy_step_text(text, step.photo_ids)` turns `photo <id>` into the token when
`<id>` is one of the step's `photo_ids` (the only form our earlier code wrote). Old `ai_reason` and writer texts are
shown as stored.
**PM5 Rendering.** `MentionText` shows each token as a `PhotoChip` with the photo's **current** PN1 label; a token whose
photo is not among the form's photos (deleted, moved to another session) shows the words "a removed photo", no chip. A
chip never shows the id. Hovering a chip (radix HoverCard, `openDelay` 350, `closeDelay` 80, side right, 400 px, as
`HoverPreview`) shows the photo's preview in a `ZoomablePhoto` (ZM1), the chip's text staying visible beside it.

### EK — Where a value came from (A35 (6); 08B MC-A4 amendment)
**EK1 Inputs.** Photo reads name their photos: the Observe (with photos) and Condition schemas give each read `photos:
[integer]` (the indexes, from 1, of the listed photos that show it), mapped to ids through the call's sent list; an
index outside it is ignored. A visible field's read taken from a stage 5 label statement (today's fallback in
`Evidence::photo_read`) keeps that label's `photo_id`.
**EK1 amended (2026-11-29, changelog A35 follow-up (10) "one numbering for photos"; CR4·U1; replaces the paragraph
above).** Photo reads name their photos by their **PN1 labels**: the Observe (with photos) and Condition schemas give
each read `photos: [string]` = the labels, as listed in the call's `photos`, of the photos that show it (the property
carries EK1A's description and the instructions say it); each label is mapped to a photo id through the call's table
(EK1A); an element that is not a string, or a string that is not a label of that table, names no photo; a repeat counts
once; ids in the order given. A visible field's read taken from a stage 5 label statement keeps that label's
`photo_id` (unchanged). Cause: the CR3 text asked for indexes here while `MENTION_RULE` (PM2), in the same
instructions, asked for labels; with the order sent ≠ the form order (CR3·C6(a): index 3 = label "4") a model
following either numbering could point "From photos" at the wrong photos (backlog `CR3_photos_while_checking.md`, first
note).
**EK1A One numbering (2026-11-29, A35 follow-up (10); CR4·U1).**
- **In.** Every request that lists photos lists each by its label only, in the order the images are given: Observe
  `{label, role}`, Condition `{label}`, Labels `{label}`; no `index` or other position anywhere in a request.
- **The call's table** = `label → photo id` of the photos **sent**: those rendered and not dropped by the gateway's
  eligibility check (MC-A5). It maps every photo number the reply returns (a read's `photos`, `marking_photos`, a
  Condition note's `photo`) and every `[photo <label>]` in the reply's texts (PM3). (Narrows PM2's "built from the same
  list" for Observe and Condition to the list actually sent; Labels has one photo, Decide and the writer keep the
  session table: they return no photo number.)
- **Out.** Observe `marking_photos: [string]`: labels mapped through the table give the Labels units; any other item is
  ignored and the Observe step's detail gets the line `marking label <the ignored items, joined ", "> ignored: not
  among the photos sent` (a string as given, anything else as its JSON text). A Condition note's `photo: string`: its
  label's id as `photo_id`; `""`, a label not in the table or a non-string → `photo_id` null.
- **Texts (exact).** `OBSERVE` = "The photos show one piece. Each photo is listed in `photos`, in the order the images
  are given, with its label (its number on the item's form, such as "2" or "C1") and its role. The wide photo says what
  the piece is and how many there are; read wood, material, colour and surface from the closer photos. Give one answer
  per listed field, from the photo that shows it best, with the field's own choice string when one names the same
  thing, and mark it sure or unsure; in its `photos`, give the labels of the photos that show it. In `marking_photos`,
  give the labels of the photos that show a label, stamp or marking. Also write `note`: short factual observations of
  what the piece is, its form, construction, materials and visible details, each tagged with the keys from
  `note_fields` it bears on (none when it bears on no field)." `CONDITION` = "For each listed condition field, read the
  wear the condition photos show. Each photo is listed in `photos`, in the order the images are given, with its label
  (such as "C1"). Mark each read sure or unsure, and in its `photos` give the labels of the photos that show it. Also
  write `note`: per photo, named in `photo` by its label, the wear it shows and where, tagged with the condition keys
  from `note_fields` it bears on." (`MENTION_RULE` is appended as before; `LABELS` unchanged.) Schema descriptions: read
  `photos` "The labels of the photos that show this value, as listed in `photos` (for example "2" or "C1")."; 
  `marking_photos` "The labels of the photos that show a label, stamp or marking, as listed in `photos`."; Condition
  note `photo` "The label of the photo this observation is about, as listed in `photos`."
- **Version.** `INSTRUCTIONS_VERSION` 5.
- **Reuse.** An Observe or Condition unit is copied from an earlier run (MC-A7 reuse) only when that run's settings
  snapshot has the same `instructions_version` as this run's; otherwise it is looked at again (as W1 does for a look
  without a note). Reason: the Condition identity (MC-A7 table) holds no instructions version, so the bump alone would
  let a version-4 Condition look, its photos read as positions, be copied.
- **Invariant EK1A.** No request gives a photo a position; every photo id derived from a model's answer is the id of a
  photo sent in that call whose label the answer gave; no photo look committed under another instructions version is
  reused.
**EK2 Derivation** (`evidence_of`, total; value and confidence are MC-A4's and never change here):
| Field class | Decision | Evidence |
|---|---|---|
| Visible | written from a stage 1 read | `photos`, the read's photo ids |
| Visible | written from a label statement (stage 5 fallback) | `label_photo`, that label's photo |
| Visible | no read; written from listings (`w`) | `listings`, no photos |
| Attribution | written value has ≥ 1 label item stating it | `label_photo`, the distinct photos of those label items, in label order |
| Attribution | written from listing items only | `listings` |
| Measured | written | `listings` |
| Condition | written from the stage 6 read | `photos`, the read's photo ids |
| Ask AI "Fill fields" (A12 suggest) | suggestion written | `selected_page`, no photos |
| any | not determined | none |
Stored as `attribute_values.ai_evidence` JSON `{"kind": "...", "photo_ids": [...]}`, written and cleared exactly where
`ai_reason` is (MC-A12 writes, Keep previous restores it through `PriorReview`, a human edit clears it). Rows written
before this track read `None` (shown as today).
**EK3 Decide input.** Each decided field's entry carries `evidence: {"kind", "photos": [labels]}` (PN1 labels of its
photo ids). `DECIDE` adds: "`evidence` says where the value comes from. A value whose evidence is `photos` or
`label_photo` was read from those photos: say so, and treat `sources` only as agreeing listings; never say such a value
was found on the web or in the listings." plus `MENTION_RULE`.
**EK4 Display** (AI popover and AI review tab lead with it; texts exact): `photos` with photos → "From photo" (one) /
"From photos" (several) followed by their chips in PN1 order; `photos` with none → "From the photos"; `label_photo` →
"From the label in photo" + chip; `listings` → "From 1 listing" / "From <n> listings" (n = `ai_sources` count; the links
listed as today); `selected_page` → "From the page you selected". For `photos` and `label_photo` with `ai_sources`
non-empty, a secondary button "also on 1 listing" / "also on <n> listings" that shows the source links (`ResearchLink`)
when pressed. `None` → no lead (as today).

### LM — Live measurements (v3, 2026-11-29; changelog D22 (1); CR5·U1)
**LM0 Scope and cost.** Each hop of the live picture writes **one summary line per 10 s per source** (the sidecar's
pull loop, the Mac's link, each phone viewer, each phone) plus one line per viewer open, viewer close, frame-size change
and live-view stop; **never a line per frame**. No SDK call is added (the existing pulls are timed and counted). No line
holds an IP address, SSID, BSSID, MAC address, token or path; interfaces are named (`en0`). Values are integers or one
decimal (rounded half away from zero); an absent value is `-`. Unchanged: `LivePacer` and FC2's table, FC3, `FrameRecord`,
HB1–HB5, `PhoneTimings` defaults (ping 5 s, idle close 15 s, stall close 15 s; the new `report` 10 s = today's hard-coded
period), PH5/PH5a close rules, PH7 demand and reconnect rules. Cost: sidecar = two clock reads and a few additions per
pull; link = a few CoreWLAN reads and one `getifaddrs` per 10 s (passive: nothing is sent); viewer = one clock read per
write, an 8-byte ping payload on the pings already sent every 5 s; phone = counters per frame and one text of ≤ 2 048
bytes (typically ~300) per 10 s against 1–3 MB/s of frames.
**LM1 Sidecar window** (`liveview.stats`, the pull thread, every 10 s of its monotonic clock as today, and once more with
`final: true` in `LiveRunner::stop` of a streaming epoch, after the pull thread is joined and before
`liveview.stopped`). Kept as today: `epoch`, `frames`, `repeats`, `errors` (cumulative per epoch), `fps`. Added, over the
window since the previous line (or the epoch's start): `window_ms`; `pulls` = calls of `pull_live_view_frame`; by result
(FC2 table): `new_frames` (Ok, forwarded), `same_frames` (Ok, not forwarded: a repeat), `not_updated` (NotUpdated),
`empty` (Error with `sdk_error` 0: buffer size 0, no data, not connected), `failed` (Error with `sdk_error` ≠ 0);
`pulls` = their sum (Unsupported ends the loop and is not counted); `error_codes` = the `failed` pulls by code,
`"0x%08X:<n>"` joined by `,` in ascending code order, `"-"` when none; `pull_ms_avg`, `pull_ms_max` = the time of
`GetLiveViewImageInfo` + `GetLiveViewImage` of every pull (`pull_us`, steady clock), in ms with one decimal, `0.0` when
no pull; `jpeg_bytes_avg` (integer, rounded), `jpeg_bytes_max` over `new_frames`, `0` when none; `frame_gaps` = Σ over
new frames with `frame_no ≠ 0` whose previous new numbered frame of the epoch exists of `frame_no − previous − 1` when
positive; `final` (bool). **`liveview.frame_size {epoch, width, height}`** when a forwarded frame's SOF size (`FrameRecord::jpeg_size`) differs from the
previous forwarded frame's in the epoch, the first forwarded frame included. Every field reaches the Mac's log through
the generic `camera.event` line (`sidecar/client.rs:94–111`); the Mac's parser reads none of the added fields, so an
older helper's line still parses.
**LM2 `live.source … via=`.** The adapter's existing line gains `via=`: `usb` for a Cable link; for a Wireless link
`via(camera address, psm_infra::net::interfaces())` with the address of the camera's last `camera.discovered` over Wi-Fi;
no address → `unknown`.
**LM3 The Mac's link.** `live.link wifi=<interface|none> rssi=<dBm> noise=<dBm> tx_mbps=<integer> channel=<n>
band=<2.4|5|6> width_mhz=<20|40|80|160> wired=<names joined "+"|none> camera=<usb|wifi|off>` (`link_line`). Written by the
phone server at every `report` tick while `hub.state()` is `Live` **or** at least one socket is open (`camera` = `usb`
for `Live{Cable}`, `wifi` for `Live{Wireless}`, else `off`); never otherwise. `SystemLink::sample`: CoreWLAN
`[[CWWiFiClient sharedWiFiClient] interface]`; none → `wifi: None`; else `interface` = `interfaceName`, `rssi_dbm` =
`rssiValue` and `noise_dbm` = `noiseMeasurement` (0 → absent), `tx_mbps` = `transmitRate` (0 → absent; logged rounded to
an integer), from `wlanChannel` (nil → all three absent): `channel` = `channelNumber` (0 → absent), `band` = `channelBand`
1 → 2.4, 2 → 5, 3 → 6, else absent, `width_mhz` = `channelWidth` 1 → 20, 2 → 40, 3 → 80, 4 → 160, else absent. **Never
read:** `ssid`, `bssid`, `hardwareAddress`, `countryCode`, any address. `wired` = the interfaces that are up and running,
of `AF_LINK` type Ethernet, not loopback, with a private IPv4, other than the Wi-Fi interface, in `getifaddrs` order,
each once. `via(peer, interfaces)`: an IPv4 peer (or IPv4-mapped IPv6) → the first interface (list order) with `peer &
netmask == ipv4 & netmask`; no match or another IPv6 → `unknown`.
**LM4 Per-viewer window** (each socket at each `report` tick, the existing periodic line extended; window = since its
previous line): `live.viewer viewer= pairing= sent_10s=` (binary frame writes completed, as today) `skipped_10s=`
(offered − sent, as today, HB4) `bytes_10s=` (Σ lengths of those binary messages: 32-byte header + JPEG; text messages
not counted) `send_ms_avg= send_ms_max=` (per completed binary write: from handing it to `sink.send` to its completion,
one decimal; `-` when none) `pings_10s=` (pings written) `pongs_10s=` (pongs read that answer a ping of this socket)
`ping_ms_avg= ping_ms_max=` (from handing the ping to `sink.send` to reading its pong, one decimal; `-` when none)
`client_rejected_10s=` (texts that are neither a valid demand nor a valid `client_stats`). Each ping's payload = its
number on the socket (from 1) as 8 bytes little-endian; a pong whose payload is not an outstanding number is not
counted (it still counts as heard, as every message does today).
**LM5 Open and close.** `phone.viewer opened viewer= pairing= reason=open via=<via(peer, link.interfaces())>` (peer =
the upgrade request's connect info). `phone.viewer closed viewer= pairing= reason=<unchanged set> heard_ms_ago=<ms from
the last message read from the phone, of any kind, to the close> life_ms=<ms since open> frames=<binary frames
written in the socket's life> bytes=<their bytes>`.
**LM6 `client_stats`** (phone → Mac text on the existing socket; PH5 amended in effect). Shape, every key required:
`{"type":"client_stats","v":1,"window_ms":int,"frames_rx":int,"frames_drawn":int,"gap_ms_avg":num|null,
"gap_ms_max":num|null,"draw_ms_avg":num|null,"draw_ms_max":num|null,"hidden_ms":int,"reconnects":[{"code":int,
"reason":string,"down_ms":int}],"net":{"type":string|null,"downlink_mbps":num|null}|null}`. The Mac (`parse`; a text
that is not a demand) **rejects** — ignores, counts in `client_rejected_10s`, never logs its content — when: **R1** it is
longer than 2 048 bytes; **R2** it is not a JSON object; **R3** `type` ≠ `"client_stats"` or `v` ≠ 1; **R4** it has a key
outside the shape (at the top, in an entry of `reconnects`, or in `net`); **R5** a key of the shape is missing; **R6**
`window_ms`, `frames_rx`, `frames_drawn`, `hidden_ms`, `code` or `down_ms` is not a non-negative integer; **R7**
`window_ms` or `hidden_ms` > 600 000, `frames_rx` or `frames_drawn` > 100 000, `code` > 4 999, `down_ms` > 86 400 000;
**R8** a ms field is neither `null` nor a finite number in 0…600 000; **R9** `reconnects` is not an array or has more than
8 entries; **R10** a `reason` is longer than 32 characters or has a character outside `[A-Za-z0-9_.-]`; **R11** `net` is
neither `null` nor an object whose `type` is `null` or one of `bluetooth cellular ethernet mixed none other unknown
wifi wimax` and whose `downlink_mbps` is `null` or a number in 0…10 000. Accepted → one line `phone.client_stats
viewer= pairing= window_ms= rx=<frames_rx> drawn=<frames_drawn> gap_ms_avg= gap_ms_max= draw_ms_avg= draw_ms_max=
hidden_ms= reconnects=<entries> closes=<code:down_ms:reason ("-" when empty) joined by ",", "-" when none>
net=<type|-> downlink_mbps=<one decimal|->` (ms values one decimal, `null` → `-`). A `client_stats` counts as heard
(PH5: any message). A phone page without it sends nothing; nothing else changes.
**LM7 The phone's report** (`ClientStatsCollector`, clock `Date.now()`). The window runs from the last report **sent**
(before the first report, from the socket's first open). `frames_rx` = binary messages that decode as a frame (before the gen/seq filter); `frames_drawn`
= frames drawn on the canvas; `gap_ms` = between consecutive draws (the first draw after a report pairs with the last
draw before it); `draw_ms` = from `createImageBitmap` called to `drawImage` done, per drawn frame; avg and max with one
decimal, `null` with no value (gap needs two draws); `hidden_ms` = time with `document.visibilityState === 'hidden'`
in the window; `reconnects` = each close of the socket that was followed by an open, in order, `{code, reason (each
character outside [A-Za-z0-9_.-] replaced by "_", cut to 32), down_ms (close → next open)}`, the last 8 kept; `net` =
`navigator.connection` → `{type: its type or null, downlink_mbps: its downlink to one decimal or null}`, absent →
`null`. Sending: on each open a timer of `REPORT_MS` (10 000) starts; at each tick, if the socket is open, one message is
sent and the counters restart; on close the timer stops (nothing is sent while closed; the counts carry to the next
report). A close by `stop()` or a revoke (4401) is not a reconnect.
**LM8 The guide.** `docs/guide/05_working.md` §Where the logs are gets a row per LM line (what it means) and a recipe
**"How to read a drop"**: (1) find the time (the owner's note, a `phone.viewer closed`, a `sdk.on_warning`); (2) camera →
Mac: the `camera.event liveview.stats` lines before it — `new_frames`/`fps` falling with `frame_gaps` 0 and small
`pull_ms_*` = the camera sent fewer frames (camera Wi-Fi, a RAW upload: 10J §Shared Wi-Fi); `failed` and its
`error_codes`, `sdk.on_warning`/`sdk.on_disconnected` = the camera link dropped; the `final=true` line = the last window
before live view stopped; a large `pull_ms_max` = the Mac or the SDK waited; (3) the Mac: `live.link` before it — RSSI
falling (below about −70), noise rising, `tx_mbps` dropping, a channel or band change, `wired=` (was the cable carrying
it), and `via=` of the camera (`live.source`) and of each phone (`phone.viewer opened`); (4) Mac → phone: `live.viewer`
of that viewer — `skipped_10s` high with `send_ms_max` and `ping_ms_*` rising = that phone's link is slow; then
`phone.viewer closed … reason=idle heard_ms_ago=` (silent that long); (5) the phone: `phone.client_stats` — `rx` well
below the Mac's `sent_10s` = frames still in flight (the link); `drawn` well below `rx` with high `draw_ms_*` = the phone
itself cannot keep up; high `gap_ms_max` with normal `rx` = drawing stalls; `hidden_ms` > 0 = screen off or app switched;
`closes` with 1006 and long `down_ms`, or `net=cellular` = the phone lost the Wi-Fi; (6) compare the stretches (one
phone vs two; Ethernet vs Wi-Fi).
**Invariant LM.** For the same inputs the live picture behaves exactly as before CR5 (frames forwarded, offered, skipped,
sent and drawn; demand, pings every `ping`, close reasons and timings, reconnect delays); every new line is a summary at
the LM0 cadence; no new line or message holds an address, SSID, BSSID, token or path; a phone message that breaks LM6 is
counted and dropped, never logged and never closes the socket.

### NH — No help texts over the live preview (v3, 2026-11-29; changelog D22 (2); CR5·U2)
**NH1.** The phone's live screen shows **no** hint line in any state (template, holding, locked, Free shot, untemplated):
`hintText` and the hint row go. The camera notice keeps its rule (`cameraNotice`: only while Live is wanted and the camera
is busy, not connected, or has live unavailable; texts unchanged) and shows in an overlay element `data-testid=
"camera-notice"` inside the viewport, absolutely placed (it takes none of the picture's space), rendered only while the
rule holds. The photo drawer's "Hold to view template · slide sideways for overlay" goes (ratio chip, Retake, Reframe
stay). **Kept (gesture feedback and state, not standing help):** the Preview's swipe feedback (`swipe-hint`, only while a
finger has moved past `SWIPE.hintPx`), the TEMPLATE pill and overlay readout during a hold, the mode pill, the AF LOCKED
chip, the exposure readout, the split pills.

### LR — A late camera report takes only its own late file (v4, 2026-11-29; changelog D23 (1); CR6·U1)
**Narrows `master_plan_live.md` CS5's `match_late_exposure`; book 10J MC-LV3 / M-LV4 is the rule it serves.**

**LR1 The late match.** `bind_exposure` runs the late match for every new exposure (as today), inside its
transaction. The match takes the oldest delivery (by `completed_at`, then `id`) for which **all** of these hold:
1. `exposure_id IS NULL`, `state = 'done'`, `outcome != 'duplicate'` (unchanged).
2. **Same session:** `d.session_id IS e.session_id` (NULL-safe: both NULL means no session at either moment).
3. **Late-report window:** `e.exposed_at − LATE_REPORT_MS ≤ d.completed_at ≤ e.exposed_at`, with
   `LATE_REPORT_MS = 15 000`. Evidence F16/F20: helper reports up to ~12 s after the file.
4. **Not before the shutter's own request:** when `requested_at` is given, `d.completed_at ≥ requested_at`.

So the query's lower bound is `max(e.exposed_at − LATE_REPORT_MS, requested_at)`.

On a match:
- The delivery gets `exposure_id = e`, `association = 'fifo'`. The exposure gets `status = 'received'`.
- The exposure's `session_id` is **never** written; it stays the active session at its report.
- The binding follows CS5 unchanged: a matched file whose place row is bound gives the exposure that binding and no
  advance; otherwise the exposure keeps its own binding and the current shot advances.
- After the commit, the line `ledger.late_match exposure=<e> delivery=<d> age_ms=<e.exposed_at − d.completed_at>`
  is logged.

The non-transaction `Store::match_late_exposure` is removed.

What stays unchanged: `FIFO_WINDOW_MS` (300 000) and every use of it: 10E R-I26 (3)'s FIFO association, the
ledger's candidates, `hold_times`, CS4a on the way, and `shot_order`'s counter runs.

**LR2 Request time.** `ExposureObserved.requested_at` is `Some(stamped.timestamp_ms − ms_since_capture_request)` when
the direct adapter receives a `capture.exposed` that is not camera-initiated (`association` not starting with
`"none"`), has a `capture_id` and has `ms_since_capture_request`. It is `None` otherwise: camera-initiated exposures,
other providers, tests. Both times are the helper's own line stamps (one clock). It is not stored.

**Invariant LR.** A delivery is claimed late only by an exposure that meets all three:
- it is of the delivery's own session;
- it was reported at most 15 s after the file was filed;
- for an app capture, it was requested before the file was filed.

An exposure's session is the active session at its report and is never changed. A file filed earlier with another
session, with no session, or longer ago never takes a shutter away from its own file. So that file finds its exposure
through the FIFO rule, and its photo lands in the shot bound at the exposure (M-LV4).

### SW — The loading sweep (v4, 2026-11-29; changelog D23 (2); CR6·U2; replaces LV-D21 (1)'s quiet band)
**SW1 Where.** Every photo container of the phone:
- the dock tiles: one `Dock` serves the live screen's strip **and** the Preview's photo row;
- the Preview's picture.

Not the reframe editor: it opens on a picture already loaded.

**SW2 When.** The placeholder `.ph-photo-wait` (`data-testid="photo-wait"`) shows in four states:
- from the shutter, on a waiting tile (`isWaiting`, PH6b);
- while the photo has no preview (`preview` null);
- **while its picture downloads**, until the `load` event of the `<img>` it rendered for the current
  `(photo_id, preview, attempt)`. This covers both the plain and the composed (PH6c) path. During the download the
  placeholder covers the picture's box (opaque base) and carries no text;
- after a failed load, during its retries (as today).

A later `preview` of a photo whose picture has already loaded in that component instance shows **no** placeholder:
the same `<img>` keeps the old picture until the new one is available. A picture that failed every retry is still
(`data-gave-up`, no motion, as today). The placeholder's text ("Preparing preview…" in the Preview) shows only while
`preview` is null or after a failure (as today).

**SW3 Look.** Tokens only (design handoff).
- **Base:** the placeholder's `background` is `var(--ph-<token>)` whose `:root` value has a relative luminance
  ≤ 0.65 (WCAG formula). That is `--ph-divider` #cfcfcc or darker. Today's `--ph-chip-border` #e2e2e0 ≈ 0.76 is too
  light.
- **Band:** the `::before` band is a `linear-gradient` from transparent through `var(--ph-white)` to transparent.
  Its `opacity` is absent or ≥ 0.9. It crosses the container every 1.2–1.6 s, `infinite` (linear or ease-in-out).
- **One rule everywhere:** exactly the two rules `.ph-photo-wait` and `.ph-photo-wait::before`, with
  `pointer-events: none`.
- **Still states:** the gave-up rule and the `prefers-reduced-motion` rule stop the band (unchanged).

**Invariant SW.** Between the shutter and its picture's first `load`, a photo container on the phone always shows the
moving sweep, never blank and never a half-loaded picture. After that `load` it shows the picture only.

### PB — The phone's playout buffer (v4, 2026-11-29; changelog D23 (3); CR6·U3; amends PH7 in effect)
**PB1 Input.** Each frame the PH7 filter accepted (current `gen`, `seq` above the last) goes to `Playout.push(frame,
now)`, with `now = Date.now()` on the phone and `c = frame.capturedAtMs` (the Mac's stamp, `live_view.rs:137`).
- `transit = now − c` (it includes the unknown clock difference; only differences matter).
- The window holds `(arrival, transit)` of the frames pushed in the last `PLAYOUT_WINDOW_MS` (2 000 ms). A sample with
  `arrival < now − 2 000` is dropped at each push.
- `base` = the smallest `transit` in the window, this frame included.
- `due(frame)` = `now` when the window held no other sample (the first frame of a generation, or the first after
  2 s without frames). Otherwise `due = c + base + PLAYOUT_DELAY_MS` (150).
- `due` is fixed at push.

**PB2 Bound.** `transit ≥ base` at push, so every frame is released at most `PLAYOUT_DELAY_MS` (150 ms) after its
arrival. The delay is a constant, never adapted: when the network gets slower, `base` follows once the faster samples
leave the window, and the hold stays ≤ 150 ms. Frames are not capped in number: at most ~150 ms of frames wait.

**PB3 Release.**
- `take(now)` returns the **newest** buffered frame whose `due ≤ now`, and removes it and every older buffered frame.
  Those older frames are never drawn: after a stall the newest wins, and the burst is not replayed.
- `null` when none is due.
- A frame pushed already past its due time is released at once.
- After each push, the caller takes at once when `nextDue() ≤ now`, with no timer. Otherwise it arms one timer for
  `nextDue()` and takes when it fires.
- The released frame goes to `LiveCanvas.draw` (its decode/replace rule unchanged).

**PB4 Reset.** `reset()` on every new demand generation (hold, lock, unlock, release, visibility) and on every socket
open. It empties the buffer and the window. So a released hold never shows a buffered Live frame, and the new
generation's first frame shows at once.

**Invariant PB.** For every accepted frame, its release is at most 150 ms after its arrival. Released frames are in
`seq` order. No frame is drawn after a newer one of the same generation was drawn. Nothing on the Mac changes (hub,
`LatestSlot`, skips).

### CK — The phone's clock and the frame's age (v4, 2026-11-29; changelog D23 (3); CR6·U3; amends PH5 in effect)
**CK1 The `clock` text.**
- Phone → Mac: `{"type":"clock","t":<int>}`. The Mac (`clock::parse`) accepts it only when all of these hold: the
  text is ≤ 128 bytes; it is a JSON object with exactly the keys `type` and `t`; `type` is `"clock"`; `t` is an
  integer in 0…9 007 199 254 740 991.
- An accepted request is answered through the socket's text queue (`outlet.push`) with
  `{"type":"clock","t":<t>,"mac_ms":<the Mac's SystemTime in ms>}`. That is the clock `SystemClock` uses, which stamps
  `captured_at_ms`.
- A text that is neither a demand, a valid `clock` nor a valid `client_stats` is counted in `client_rejected_10s` and
  never logged (LM6, unchanged).
- A `clock` text counts as heard (PH5). The Mac's reader order is demand → clock → `client_stats` → rejected.

**CK2 The phone.**
- **Requests.** The phone sends a `clock` request on each socket open, at each `REPORT_MS` tick and as RV1's probe.
- **Samples.** `ClockSync` keeps the last 4 answered samples. A reply whose `t` was not requested, or whose round
  trip `now − t` exceeds 5 000 ms, is ignored.
- **Offset.** `offset = mac_ms − (t + rtt / 2)`, taken from the sample with the smallest round trip.
- **Age.** At each drawn frame (`drawImage` done), when an offset exists, `age = Date.now() + offset − capturedAtMs`,
  clamped to 0…600 000.
- **Report.** `age_ms_avg` and `age_ms_max` over the window are reported with one decimal, `null` without values.
- **What the age covers.** Mac → phone delivery + the playout hold (≤ 150 ms) + decode. It does not cover
  camera → Mac (the Mac stamps on arrival from the helper; that hop is in LM1's `pull_ms_*`, `frame_gaps`).

### LM6a — `client_stats` age keys (v4, 2026-11-29; CR6·U3; amends LM6)
LM6's shape gains two **optional** keys, `"age_ms_avg":num|null` and `"age_ms_max":num|null`.
- They are inside the shape for R4, so they are not rejected as unknown keys.
- They are not required for R5, so an older page still validates. `v` stays 1.
- R8 applies to them: `null`, or a finite number in 0…600 000.

The accepted line gains, at its end, `age_ms_avg=<one decimal|-> age_ms_max=<one decimal|->` (absent or `null` → `-`).

### RV — Reconnect when the screen is shown again (v4, 2026-11-29; changelog D23 (3); CR6·U3; amends PH7 in effect)
**RV1.** On `visibilitychange` → visible:
- **No socket:** connect now, with attempt 0 (as today).
- **A `CONNECTING` socket:** nothing.
- **An `OPEN` socket:** send a `clock` probe (CK1). If no message of any kind arrives on that socket within
  `PROBE_MS` (3 000 ms) of the probe, the phone abandons it: it stops listening to it, calls
  `socket.close(4000, "stale")`, records the close `(4000, "stale")` in its `ClientStatsCollector` at that moment, and
  connects at once (attempt 0). Any message within `PROBE_MS` keeps the socket.

What stays unchanged: the PH7 delays after a close while visible (500, 1 000, 2 000, 4 000 ms…), no attempt while
hidden, and stop and revoke.

### HC — The helper copy and the helper's build (v4, 2026-11-29; changelog D23 (3); CR6·U3)
**HC1.** `refresh_sidecar_copy` keeps its rule and returns `HelperCopy {state, bundle}`:
- `bundle` = the first 12 hex digits of the SHA-256 of the bundled helper.
- `Refreshed` when it copied (and signed) the bundle over the installed copy.
- `Current` when the hashes were equal.
- `NotInstalled` when no support is installed.

`runtime.rs` logs once per helper start, where it calls the function today:
`camera.helper_copy state=<refreshed|current|not_installed|test|no_bundle|failed> bundle=<12 hex|->`. Here `test` is
an installed version `"test"` (the function is not called), `no_bundle` means `bundled_for` gave none, and `failed`
is an error (the existing warning stays).

**HC2.** The helper's `sdk.init` gains `build=<CRLAB_BUILD_ID>`.
- `tools/sidecar/build.sh` sets it to `git rev-parse --short=12 HEAD`, plus `-dirty` when
  `git status --porcelain -- native/camera-sidecar` is not empty.
- Outside git it is `unknown`, the CMake default.
- The Mac logs it through the generic `camera.event` line (no parser change).

### LM1a — The helper's summary reaches the log (v4, 2026-11-29; changelog D23 (c); CR6·U3; fixes LM1's emission)
`emit_stats` builds the event through `stats_event_fields(epoch, pacer, fps, window)`, with the window bound to a
named local (`Fields window = stats.window(now, final);`).
- The function returns the cumulative `epoch`, `frames`, `repeats`, `errors` and `fps` (today's computation), then
  every field of `window` in its order.
- The `final` line of `LiveRunner::stop` uses the same path.
- Cause: the range-for over `stats.window(now, final).items()` iterated a reference into a destroyed temporary
  (C++17). Every LM1 field was lost in the 29 Nov session.

### SV — The simplified view (v5, 2026-11-29; changelog D24 (1), book 10J LV-D22 (1); CR7·U1)
**SV1 The setting.**
- It is kept on the phone in `localStorage` under `psm.phone.simpleView`. Only a stored `"on"` reads as on. Absent,
  any other value, or a storage failure reads as off, which is the default.
- It is chosen in the Item drawer, below Guides, with the buttons "Off" / "On". The choice writes `"on"`/`"off"` and
  applies at once.
- Nothing is sent to the Mac.

**SV2 What goes** while on, in `Stage` in every state (template, holding, locked, Free shot, split):
- the mode pill;
- the exposure readout;
- the split labels "Left · 1:1" / "Right · 1:1";
- the AF LOCKED chip, and with it its ×.

**SV3 What stays, unchanged:**
- the live and template layers;
- the guides chosen (`LiveGuides`) and the split's centre line;
- the lock control and the capture flash;
- the camera notice (its CR5 rule: only while the camera problem lasts);
- the overlay bar while a finger slides sideways, its text `"<n>%"` (the word goes);
- the reticle **only while** `focus && live && !focus.confirmed` (it disappears when the camera reports focus).

Outside `Stage` nothing changes: the dock, the control bar, toasts and the drawers.

**SV4 The Preview's hold.** The Preview's hold shows the template through the photo (it shows no live frames). While on,
it shows no "TEMPLATE" pill, and its overlay bar reads `"<n>%"`. Swipes, the swipe hint and the zoom are unchanged.

**SV5 Focus without the ×.** No new control:
- a new tap while locked replaces the focus point, as today;
- a change of shot from the phone and Retake clear it, as today.

**Invariant SV.** While on, no text is drawn over the live picture except a camera problem while it lasts and the
percentage while sliding. While off, the phone's screens are exactly as before CR7.

### DT — Double-tap back to basic (v5, 2026-11-29; changelog D24 (2), book 10J LV-D22 (2); CR7·U2; amends LV-D15's double-tap)
**DT1.** On the live screen (`Stage`), a touch released with no slide mode is a **tap**, locked or not.

A touch with a slide mode (lock or overlay) is never a tap and forgets an earlier tap.

When a tap and the tap before it satisfy `isDoubleTap` (unchanged: < 300 ms between the two releases, < 50 px apart,
image-local), the gesture is **basic**:
- the overlay becomes `DEFAULT_OVERLAY` (35);
- `HAPTIC.unlock` sounds once;
- a pending locked-focus timer is cancelled;
- when locked, live unlocks, with today's unlock animation and demand.

Unlocked, the two taps are two short holds, as today. Each ends at its release, so live is not shown after a basic and
the template is at full opacity (`showing` false → opacity 1).

Otherwise the tap is remembered:
- locked, it schedules the focus after `TAP_FOCUS_MS`, as today;
- unlocked, it does nothing else.

Basic keeps the focus point, the guides and the simplified-view setting.

**DT2.** The Preview's double-tap is unchanged (3× zoom or back to 1×, PH11).

### FP — The frame position of a template shot (v5, 2026-11-29; changelog D25, book 10G §3 "Frame position"; CR7·U3; amends `master_plan_templates.md` P8 and `master_plan_live.md` PH6, HB6 in effect)
**FP1 Value.** `Presets.frame_position = FramePosition {x, y}`, each an integer 0–100.
- **Meaning:** the zoomed crop's place inside the room the zoom leaves in the default rect, as % from the left and
  from the top. `CENTRE` = 50/50 is today's crop and the default.
- **Storage:** `template_containers.frame_x` and `frame_y`. NULL reads as 50.
- **Validation:** `container_presets_set` refuses `x > 100` or `y > 100` with `InvalidValue("preset is out of range")`,
  and nothing is stored.
- **At zoom 0** the value is kept, and it changes nothing (FP2).

Why this form: it means the same for every split, shape and zoom, and it can never put the crop outside the picture. So
a 10G §11 rule can change a shot's shape or zoom and keep the position, or change the position as a difference of its
own.

**FP2 The crop.** `zoomed(rect, zoom, at)`, with `f = 1 − zoom/100`:
- `w = rect.w·f` and `h = rect.h·f`;
- `x = rect.x + (rect.w − w)·at.x/100` and `y = rect.y + (rect.h − h)·at.y/100`.

With `CENTRE` this is today's function exactly, and for every `at` the crop lies inside `rect`.

`preset_values` uses `zoomed(default_rect(kind, shape, Named, turned_frame(frame, turns)), zoom, presets.frame_position)`,
and is otherwise unchanged. The TS copy `zoomedRect` / `presetRect` (`PresetPreview.tsx`) computes the same numbers.

**FP3 The pending crop.** When placement finds the frame unknown, `template_frame_unknown` stores `pending_zoom` and the
position (`photo_places.pending_frame_x`, `pending_frame_y`) together.

`PlaceRow.pending_frame_position` is `Some` only when `pending_zoom` is set and both columns are non-NULL. An older
build clears `pending_zoom` but not the new columns.

Where the pending crop is applied, each site uses `zoomed(rect, pending_zoom, pending_frame_position or CENTRE)`:
- `adopt_frame_tx`'s first rect, which then clears all three columns;
- undo/redo's `restore_composition`, when a recorded composition without values meets a frame now known (and it passes
  the position on when the frame is still unknown).

A frame marked by hand clears all three columns.

**FP4 The phone.** The phone session view's `PhoneShot` carries `frame_position` (`{"x", "y"}`) from the container's
presets.
- **Pictures.** The template picture and the live picture keep `transform: scale(zoomScale(zoom))` and gain
  `transform-origin: <x>% <y>%` (`cropOrigin`). Scaling about the point at p·V shows exactly the crop at p of the room,
  the same crop the photo gets.
- **Taps.** `tapToFrame` undoes the zoom about the same point:
  `unzoomed = O + (local − O)/scale`, with `O = (x/100·W, y/100·H)`. Then it undoes the cover crop as today.
- **The focus marker** stays at the tapped screen point.

**FP5 The editor card.**
- While `zoom > 0`, the person drags the crop (`.preset-crop`) over the example.
- For each axis, `% = position at the drag's start + Δpx / room_px · 100`, rounded and clamped to 0…100. Here
  `room_px` = the example box's size × (default rect side − crop side) on that axis.
- The crop and the result pictures follow at once.
- At release, one `setPresets(container, {…presets, zoom: <the card's zoom>, frame_position})` is sent, when the value
  changed (10G §3 "every change is saved immediately": a drag is one change).
- A drag (movement ≥ 3 px) never opens Replace photo. A press and release without movement still does.
- At zoom 0 the crop does not move.

**FP6 Older data.** An older database is opened by `ensure_template_columns`. It has no numbered migration, so the
owner's older zips still open the data:
- every container reads `CENTRE`;
- a pending crop reads centred.

An older build opening a newer database ignores the four columns, because every read names its columns.

**Invariant FP.** For every container and photo frame, three crops are the same rect,
`zoomed(default_rect(…), zoom, frame_position)`:
- the crop the card draws;
- the composition the filling photo gets (presets path, pending path, Back to template, redo);
- the crop the phone shows for the shot (template and live).

A template saved before CR7 gives every one of them centred.

### PR — Property rules, the shared mechanism (v6, 2026-11-30; changelog D25, book 10G §11 rules 1, 3, 7; CR8·U1)
A contract other features reuse (10I's measurement recording next): it knows nothing of templates, sessions or the store.
**PR1 A condition.** `Condition {integration, key, kind, test, values, unit}`: the property is the definition `key` of
`integration` (the definition's own `integration`, kept so readers without settings can find it); `kind` is the
definition's `CoreType` when the condition was written. Kinds and tests (`fits`):
| Kind | Tests | Values | Unit |
|---|---|---|---|
| `choice`, `multi_choice` | `any_of` | ≥ 1 of the definition's `choices` | none |
| `text` | `any_of` | ≥ 1 typed text, trimmed, non-empty | none |
| `boolean` | `yes`, `no` | none | none |
| `integer`, `decimal`, `rating` | `is`, `at_least`, `at_most` (1 value); `between` (2 values) | canonical decimal strings (`canonical_decimal`) | none |
| `dimension`, `weight` | the same four | the same | one of the definition's `units()` (its unit codes) |
`comparable(kind)` is true exactly for these nine kinds. Every other kind (textarea, rich text, url, date, color, money,
tags, media list, reference) is never offered and never holds.
**PR2 The properties.** `Properties` = the item type's **form fields** (`form_keys(tx, item_type, Some(integration))`, the
fields `form_get` shows) for each integration the conditions name, each with the item's value: the row of
`attribute_values` with that key when `valid`, live (`ai_status != cleared`) and not an unaccepted suggestion
(`ai_status != suggested`), as its canonical JSON; else `None`. `rule_fields(item_type, integration)` (the editor's
picker) = the form fields of the configured integration whose kind is comparable, in `active_definitions` order; the
built-in fields (`integration "core"`: title, search title, description, tags, "Restoration done") are not offered
(10G §11 rule 6: "the shop metafields the person already uses for that type").
**PR3 Holding** (`holds`), exact, no floating point (rationals of i128, cross-multiplied; an overflow holds nothing):
- `any_of`: a choice or text value holds when it equals one of the values (choice: exactly; text: by `name_key`); a
  multi-choice value (a list) holds when one of its elements is among the values (exactly).
- `yes` / `no`: the boolean is `true` / `false`.
- numbers: the value's number (integer: the JSON integer; decimal: its string; rating: its `value`; dimension/weight:
  its `value`) compared with the bound(s): `is` =, `at_least` ≥, `at_most` ≤, `between` min(a, b) ≤ v ≤ max(a, b).
- **Unit rule** (dimension, weight): a value in the condition's unit compares as is; a value in another unit is
  converted through the definition's `validations.unit_names` with MC-A1's exact factors (`sameness.rs` `factor`: mm, cm,
  m, in; g, kg, lb); either unit without a factor → the condition does not hold. Never a guess, never a silent
  conversion by name.
**PR4 Nothing holds by default.** `state` and `holds`:
- the key is not in `Properties` (not a field of the type's form any more, or its definition is gone) → `Unavailable`,
  false;
- the field's `definition.core_type ≠ kind` → `Unavailable`, false;
- the test does not fit the kind, a value count is wrong (`any_of` with none, `between` with one), a number is not a
  canonical decimal, or a dimension/weight condition has no unit → `Incomplete`, false;
- otherwise `Ready`; it holds per PR3, and an empty value (`None`) holds nothing ("a property that is empty matches no
  condition").
**PR5 Matching and choosing.** `matches(conditions)` = at least one condition and every one holds (a rule without a
condition matches nothing). `choose(candidates)` = among the candidates that match, the one with the **most conditions**;
on a tie, the **lowest index** (the higher in the list); none → `None`. Only one is ever chosen.
**PR6 Text** (the written name, 10G §11 rule 6). `condition_text` of a `Ready` condition, with `L` = the definition's
`label`: `any_of` "L is v1" / "L is v1 or v2 [or v3 …]"; `yes` "L is yes"; `no` "L is no"; `is` "L is n"; `at_least` "L at
least n"; `at_most` "L at most n"; `between` "L a–b" (as stored, en dash); a dimension/weight number is followed by " "
and the unit's neutral name from `unit_names` (else the unit code). `rule_text` = the texts of the ready conditions
joined by " and ", or "New rule" when none is ready.
**Invariant PR.** For any properties and candidates, `choose` returns a matching candidate with no other matching
candidate having more conditions or the same number at a lower index; a condition whose property is empty, unknown,
of another kind or incomplete never holds.

*Amended 2026-11-30 (v7, planner; book 10G §12 rule 5, changelog D26; CR11·U1). PR1's table, PR2's field list, PR3's
`any_of` and PR4/PR6 below replace the CR8 text where they differ; PR5 and Invariant PR are unchanged.*
**PR1 (v7) Kinds and tests.** `comparable(kind)` = every kind except `media_list` (17 of 18). `fits`:
| Kind | Tests | `any_of` values | Unit |
|---|---|---|---|
| `choice`, `multi_choice` | `any_of` | ≥ 1 trimmed non-empty text: the definition's `choices` and/or typed (made-up) values | none |
| `text`, `textarea`, `rich_text`, `url`, `color`, `date`, `reference`, `tags` | `any_of` | ≥ 1 typed trimmed non-empty text | none |
| `boolean` | `any_of`; `yes`, `no` (kept for stored CR9 conditions; never offered by the editor) | `"yes"` and/or `"no"` | none |
| `integer`, `decimal`, `rating` | `is`, `at_least`, `at_most` (1 value); `between` (2); `any_of` (≥ 1) | canonical decimals | none |
| `dimension`, `weight` | the same five | canonical decimals | one of the definition's `units()` |
| `money` | `any_of` | canonical decimals (the amount) | none |
| `media_list` | none | — | — |
**PR2 (v7) The properties.** `Properties` are built from `form_fields(tx, item_type, Some(integration))` for each
integration the conditions name, so built-in fields (`integration "core"`) are included. The value of `product.title` is
the item's own title (`items.title`, trimmed, non-empty, as a JSON string; an unaccepted AI title is not a property),
never an attribute row; every other key reads its row as before (valid, live, not `suggested`). `rule_fields(item_type,
integration)` = every form field of the configured integration's form (built-in and shop) except `media_list`, in
`active_definitions` order (built-in Product fields, the integration's in import order, then "Restoration done").
**PR3 (v7) `any_of` holds** when, per kind:
- `choice`, `text`, `textarea`, `rich_text`, `url`, `color`, `date` (a JSON string): its `name_key` equals the `name_key`
  of one of the values (choice was exact in CR8; `name_key` is a superset for real option lists);
- `multi_choice`, `tags` (a list of strings): one element's `name_key` equals one value's;
- `reference`: its text (the JSON string itself, else its canonical JSON text) by `name_key`;
- `boolean`: `true` when `"yes"` is among the values, `false` when `"no"` is;
- `integer`, `decimal`, `rating`, `dimension`, `weight`: the number equals one value (each value compared as `is`, with
  PR3's unit rule for measurements);
- `money`: the amount equals one value exactly (rationals); the currency is not compared (one shop currency, §8 v7).
**PR4 (v7)** `Incomplete` also when an `any_of` has no value, a boolean `any_of` value is not `"yes"`/`"no"`, or a
number/money `any_of` value is not a canonical decimal.
**PR6 (v7) Text.** `any_of` on any kind reads "L is v1 or v2 [or …]"; a measurement's unit follows once at the end ("Width
is 120 or 140 cm"); booleans read "yes"/"no" ("Folding is yes"). `rule_text` with no ready condition = **"New set"**
(CR10; was "New rule").

### ET — Rules stored as differences and the effective template (v6; 10G §11 rule 2; CR8·U2)
**ET1 Storage** (the five tables of §4.9, created by `ensure_template_rule_tables`, `IF NOT EXISTS`, on every open):
- a rule: its template, list `position` (1…n), `name` (`NULL` = written from its conditions), `auto_name` (PR6's
  `rule_text`, recomputed at every conditions write), its conditions in order (`test` = serde name, `rule_values` = JSON
  array of strings, `kind` = `CoreType::as_str`);
- **a change of a type shot** (`template_rule_changes`, one row per rule and container): `left_out`, and per framing
  field a value or `NULL` = "follows the type": `split`, `shape` (`NULL` follows; `'none'` = no shape preset; else
  `Shape::as_str`), `zoom`, `frame_x`/`frame_y` (both or neither). **Only differences are stored:** a write
  (`rule_shot_set`) stores a field only when it differs from the type shot's current value, and deletes the row when no
  field differs and `left_out` is false. A left-out row keeps its fields (bringing it back restores them);
- **an added shot** (`template_rule_shots`): example file (in the template's folder, as type examples), name,
  description, its full presets, and its place: `final_after` / `shoot_after` = the type container it follows in that
  order (`NULL` = before the first type shot), `final_rank` / `shoot_rank` = its order among the added shots of the same
  anchor. A new added shot goes after the last type shot of each order, after the added shots already there.
**ET2 The effective template** `effective(base, rule)` (pure):
1. `rule` `None` → `base` unchanged (`rule: None`).
2. Final sequence: the base's containers by `final_no`; after each type container (and before the first, for anchor
   `None`) the added shots anchored there by `(final_rank, id)`; an anchor not in the base → after the last. Shooting
   sequence: the same with `shoot_no`, `shoot_after`, `shoot_rank`.
3. A type container with a `left_out` change is removed from both sequences (after anchors are placed); its other
   changes replace the base presets field by field (a `None` field keeps the base's). Changes naming a container not in
   the base are ignored.
4. `final_no` = 1…n along the final sequence, `shoot_no` = 1…n along the shooting sequence. Type containers keep their
   ids, names, descriptions and examples; an added shot is a `Container` with its own id, example, name, description
   and presets.
5. `rule` = `Some(RuleInUse {id, name: name ?? auto_name})`.
**ET3 Ids.** An added shot's container id is its `template_rule_shots.id`. The table is `AUTOINCREMENT` and
`ensure_template_rule_tables` seeds `sqlite_sequence` with `('template_rule_shots', RULE_SHOT_ID_BASE − 1)` when it has
no row for it, so ids start at 2^40, are never reused after a delete, and never equal a type container's id (rowids far
below 2^40). JSON and TypeScript carry them exactly (< 2^53).
**ET4 The type template edited.** A type shot the rule does not change follows the type, including later edits, field
by field (10G A14). Removing a type container deletes its change rows in the same transaction, and re-anchors each added
shot anchored to it (per order) to that container's predecessor in that order (`NULL` when it was first), after the
added shots already anchored there, so it keeps its place. A container added later appears in every rule (no row).
Deleting a template deletes its rules, their conditions, changes and shots.
*Amended 2026-11-30 (v7; 10G §12 rule 4; CR10·U1):* removing a type container also removes its id from every
`final_order`/`shoot_order` of the template's rules, in the same transaction. Container rowids are reused
(`template_containers.id` has no `AUTOINCREMENT`), so without this a container added later could take the removed one's
place in a set's own order instead of going last. *(v7, CR11·U3):* the same transactions delete the comparisons that name
the removed container, rule or template (CP3).
**ET5 Older data.** No numbered migration (§3 Data). An older database opens and gains the empty tables. An older build
opening a newer database never reads them: it shows and places by the type's template (a session placed under a rule
reads its slots by the type's numbering there; accepted for a fallback).
**Invariant ET.** For every template and rule: the effective containers' `final_no` and `shoot_no` are each 1…n without
gaps; type shots appear in the base's relative order in both orders; every effective container id is either a base id
or an added shot's id ≥ 2^40; a field a rule does not store equals the base's current value.

**ET6 Order per set** (v7, 2026-11-30; book 10G §12 rule 4, changelog D26; CR10·U1). A set may keep its own final order and
its own shooting order:
- **Storage:** `Rule.final_order`, `Rule.shoot_order` (`Option<Vec<i64>>`); columns `template_rules.final_order TEXT` and
  `template_rules.shoot_order TEXT` (a JSON array of shot ids, type and added, left-out ones included; `NULL` = the set
  follows the Original in that order), added by `ensure_template_rule_tables` when missing (`ALTER TABLE … ADD COLUMN`,
  as `ensure_template_columns`; no numbered migration, §3 Data).
- **Sequence of an order with an own list `L`** (replaces ET2 step 2 for that order): the ids of `L` that are still shots
  of the set (a base container id, or an added shot of this rule), in `L`'s order, each once (repeats and unknown ids are
  dropped); then every shot of the set not in `L`, in the order ET2 step 2's anchored sequence gives them. So a shot added
  to the Original later, or added to the set later, goes **at the end**; a shot removed is gone (ET4 v7). Left-out shots
  stay in the sequence and ET2 step 3 removes them from the numbering. **Without an own list:** ET2 step 2 unchanged.
- **Readers:** `effective` and the editor view (`RuleShotView.final_index`/`shoot_index`) use these sequences; every reader
  of a session's template goes through `effective` (RU1), so placement, Next, Main renumbering (P7; the publish/export
  order), the Mac's views and the phone follow the set's own order.
- **The view:** `RuleView.own_final` / `own_shooting` = the list is not `NULL`.
- **Writes:** RE1 (v7) `rule_shots_order_set` and `rule_order_reset`.
**Invariant ET6.** For every set and order: the effective numbers are 1…n without gaps; with an own list, the shots that
are in it keep its relative order and every other shot follows them; without one, ET2's anchored order holds; a set's own
list never changes the Original's or another set's orders.

### RU — The rule in use for a session (v6; 10G §11 rules 3–5; CR8·U3)
**RU1 Every reader.** `current_shot::template_of(tx, session_id)` returns the **effective template** of the session's
item (`settle`), filtered to non-empty as before. Every reader of a session's template goes through it: the Mac's
session view and Template window, placement on arrival, the current shot (default, advance, held, Next), presets on
fill, "differs" and the warning, Back to template, Shift the rest back, retake, drops, moves and classifications, Main
renumbering, the phone's session view and its example route. `template_for_session` (the type template) is read only by
`settle` and by the store's `photo_place_mark`. The rule is chosen from the item's **current** properties at every read
(`choose` over the template's rules in list order, PR2's properties).
**RU2 The stored rule.** `session_template_rules` holds, per session, the rule in use (`NULL` = none) and `slots`: the
`(final_no, container_id)` pairs of the effective template the session's slots were written with. No row = no rule, and
the slots are read by the type's current numbering. At each `settle`, with `E` the effective template just chosen:
- the chosen rule differs from the stored one (no row counts as none) → **a change of rule**: RU3, RU4, then the row is
  written `{chosen, slots(E)}` and RU5's line logged;
- the same rule, and `slots(E)` differs from the stored slots (a template or rule edit) → the stored slots are replaced,
  nothing else (10G §7: editing a template moves no placed photo);
- otherwise nothing is written. A session with no rule and no row writes nothing.
**RU3 Remap on a change of rule.** For every place row of the session with a slot `s` (Main, Condition and Deleted rows
alike): `c` = the container the stored slots give `s` (the type's current numbering when no row); when `c` is in `E` the
slot becomes `c`'s new `final_no`; otherwise the slot becomes `NULL` (RU4). Then Main positions are re-derived from the
slots (`main_positions`, as P7), in the same transaction. No composition, classification or binding is written: a placed
photo keeps its shot and its framing ("a photo already placed keeps its place and framing"; 10G A15). The current shot
needs nothing: a held shot still in `E` and untaken stays, any other moves on (CS1).
**RU4 A shot the new rule leaves out.** A Main photo whose container is not in `E` keeps its classification and gets
`place_by_hand = 1` with slot `NULL`: placement never moves it, it shows after the shots (Mac grid: the Main photos
without a container; phone: `extras`), it **differs** (marked; the warning counts it), and Back to template (the
person's action) moves it to its binding's place in the current template (Condition when the shot is still left out).
If the rule changes back, the photo stays where it is until Back to template.
**RU5 Log line** (target `psm::templates`), once per change of rule, after the writes: `template.rule session=<id>
rule=<rule id>|none reason=first|changed` (`first` = the session had no row). Only ids, never names.
*Amended 2026-11-30 (v7; CR8 backlog note; CR10·U1):* the line is written **after the transaction commits**. `StoreTx`
gains `after_commit(run: Box<dyn FnOnce() + Send>)`; `SqliteTx` queues the closures and `SqliteStore::transaction` runs
them in order, on the same thread, after `commit()` returns `Ok`, and drops them when the operation or the commit fails.
`settle` queues its `tracing::info!` (target and text unchanged). A transaction that rolls back after `settle` writes no
line; the next read logs the change once.
**RU6 Refresh.** An attribute action that records an undo step (`AttributesService::act` with fields) announces its
session (`History::announce(&[], &[session])` → `SessionChanged`), as does undo/redo of such a step; the Mac's session
view and the phone re-read, and the read settles the rule. A value written without an undo step (a Shopify read) takes
effect at the next read or placement.
**RU7 Where it shows.** `TemplateView.rule_name` (the rule's display name, `None` for the type's template) and
`item_type`; the Mac's Template window shows "Rule in use: <name>" or "<item type> template (no rule applies)".
`PhoneSession.rule` and `PhoneItem.item_type`; the phone's Item drawer shows the row "Template" with the rule's name or
"<item type> template" (templated sessions only). The phone's shots, dock, Next and live crop are the effective shots.
*Amended 2026-11-30 (v7; 10G §12 rule 1 "what §11 calls a rule is shown and named a set"; CR10·U3):* the Mac's Template
window shows "Set in use: <name>" or "Set in use: Original"; the phone's Item drawer row is labelled "Set" with the set's
name or "Original" (templated sessions only). `rule_name`, `PhoneSession.rule` and the log line keep their names.
**Invariant RU.** After any read or placement of a session, every Main photo with a slot sits in the container of `E`
that has that `final_no`, and is the photo of the same container it was in before the last change of rule, unless that
container left (then slot `NULL`, placed by hand); no change of rule writes a composition.

### RE — The rule editor and its service (v6; 10G §11 rule 6; RE1 CR8·U2, RE2–RE4 CR9)
**RE1 Service and errors** (`TemplateRulesService`, one transaction per call; each returns the template's `RuleView`s).
Validation (`Error::InvalidValue(<message>)`; nothing stored):
*Amended 2026-11-30 (orchestrator, CR8 review r1 lesson; as built in CR8, handoff Assumption 4):* an `any_of` value
not among `choices` is refused **unless the rule already stores that value for that key** (a stale option, RE3 shows it
ticked "(no longer an option)"); saving the condition list again with it is accepted; a new unknown value is refused.
| Case | Message |
|---|---|
| a condition key not among `rule_fields(item type)` | `not a property of <item type>` |
| a test that does not fit the kind (PR1) | `the condition does not fit the property` |
| a number value that is not a decimal | `not a number` |
| an `any_of` value of a choice / multi-choice not among `choices` | `not one of the property's options` |
| a dimension/weight unit missing or not among `units()` | `not one of the property's units` |
| an order list whose type ids are not exactly the base's in the base's order, or which misses or adds an added shot | `a rule cannot reorder the type's shots` |
| a rule name over 60 characters / an added shot's name over 60 or description over 1000 | `name is too long` / `name or description is too long` |
| added-shot presets out of range | `preset is out of range` (as `container_presets_set`) |
Conditions may be stored incomplete (a value count still short): the editor saves each pick. Text values are trimmed,
empty ones dropped, duplicates (by `name_key`) dropped; numbers are stored canonical. `rule_name_set` with blank text
stores `NULL`. `rule_shot_set` normalises (ET1). An added shot's example is copied like a type example (`copy_example`);
removing the shot or its rule removes its file.
**The view** (`rules(template_id)`): per rule `display_name` = `name ?? auto_name`; `sentence` = "<item type> where
<rule_text>", or "<item type>: add a condition" when no condition is ready; when a condition is not ready and at least one
is, the sentence ends with " — not used until every condition is complete"; `usable` = at least one condition and all
`Ready`. Conditions carry `label` (the definition's, else the key), `state` (PR4, read with the configured
integration's fields) and `stale_values` (an `any_of` value of a choice/multi-choice no longer among the definition's
choices). Shots = the type's containers and the rule's added shots in the effective final order **including left-out
shots at their type position**, each with its effective presets, `mark` (`added`; `left_out` for a left-out row;
`changed` when its row stores any field; else `template`), `final_index` / `shoot_index` (1-based positions in the
sequences that include left-out shots), and `final_no` / `shoot_no` as in `effective` (`0` for a left-out shot).
*Amended 2026-11-30 (v7; book 10G §12 rules 1, 4, 5, changelog D26; CR10·U1 for the order and the name, CR11·U1 for the
values). These rules come before the editor rows that rely on them (RE3–RE6):*
- **Order writes (CR10).** `rule_shots_order_set(rule_id, order, ids)`: `ids` must list every shot of the set exactly once
  (every base container, left-out ones included, and every added shot), else `InvalidValue("the order must list every
  shot of the set once")` (replaces "a rule cannot reorder the type's shots"). Then: when the set has **no own list** for
  that order **and** the base ids appear in `ids` in the Original's relative order for that order, only the added shots'
  anchors are written (ET1; the set keeps following the Original); otherwise `ids` becomes the set's own list for that
  order (ET6), and it stays own (a later write replaces the list) until `rule_order_reset(rule_id, order)` sets it `NULL`.
- **The name (CR10).** The view's `display_name` = `name`, else **"New set"** when no condition is ready, else
  `auto_name`; `template_rule_insert` writes `auto_name = 'New set'` (older rows' `'New rule'` therefore read "New set"
  without any data rewrite).
- **Values (CR11).** Per PR1 (v7): choice and multi-choice values need not be among `choices` (made-up values are stored;
  CR8's stale-option amendment above is folded in: nothing is refused for it); text-like and choice values are trimmed,
  empty ones dropped, duplicates by `name_key` dropped; number and money values go through `number_text` (one `,` read as
  the decimal sign, then `canonical_decimal`); a boolean `any_of` value must be `"yes"` or `"no"`. The table's rows
  become:

| Case | Message |
|---|---|
| a condition key not among `rule_fields(item type)` (now: not a field of the form, or a photo list) | `not a property of <item type>` |
| a test that does not fit the kind (PR1 v7) | `the condition does not fit the property` |
| a number or money value that is not a decimal after `number_text` | `not a number` |
| a boolean `any_of` value other than `yes` / `no` | `not yes or no` |
| a dimension/weight unit missing or not among `units()` | `not one of the property's units` |
| an order list that misses, repeats or adds a shot | `the order must list every shot of the set once` |
| names, presets | unchanged |
The row "an `any_of` value of a choice / multi-choice not among `choices`" is retired. `stale_values` stays in the view
(the values not among the field's current choices); the editor shows them as typed values (RE3 v7).
**RE2 Commands** (§4.10) are thin: they build the service with the configured integration and map DTOs.
`rule_keys(item_type)` = the condition keys of the type's rules, distinct, in rule order then condition order (`[]`
without a template or rules).
**RE3 The Rules list and the conditions** (`RulesList`, `RuleConditions`; existing components and tokens):
- under the cards, heading "Rules", the hint (§6), one row per rule in list order: a select button (`aria-pressed`), the
  name input (placeholder = `display_name`, value = `name ?? ""`; saves on blur or Enter, Escape restores), the sentence,
  a drag handle (reorders: `templateRulesReorder`), × with a confirmation (Keep / Delete); "+ Rule" adds and selects the
  new rule;
- the selected rule shows its conditions, one row each: **property** (`ChoiceSelect` of `templateRuleFields`, labels),
  **condition** (`ChoiceSelect` of the kind's tests: "is any of"; "is yes" / "is no"; "is" / "at least" / "at most" /
  "between"), **value** by kind (one checkbox per option, stale values ticked with "(no longer an option)"; typed values
  as removable chips; none for yes/no; one number field, two ("From", "To") for between, the unit's short name shown
  after it; dimension/weight conditions use the field's first unit); "+ condition" adds a local row (a new rule shows one
  at once) that is saved when its property is chosen (with the kind's first test and no values); × removes a row;
- every pick, tick, chip and number (on blur or Enter, when it parses) saves the whole condition list
  (`templateRuleConditionsSet`); the returned rules replace the list; a failure shows its message (`role="alert"`) and
  re-reads the rules;
- states: `incomplete` → "Pick a value"; `unavailable` → "No longer in the <item type> form"; a failed rules read →
  "Rules could not be read." inside the Rules area (no alert; the template stays usable).
*Amended 2026-11-30 (v7; 10G §12 rules 2 and 5):* the list part (heading, rows, name, drag, delete, "+ Rule", the failed
read) moves into the set bar (RE5, CR10). The conditions part (`RuleConditions`) changes in CR11:
- **Property picker:** every field `templateRuleFields` returns (built-in and shop; PR2 v7). When that read fails the open
  set's conditions show "Fields could not be read", "+ condition" is disabled, and stored rows still show their own
  property (CR9 backlog).
- **Condition picker:** number kinds (integer, decimal, rating, dimension, weight) → "is", "at least", "at most",
  "between", "is any of" (a new condition starts with "is", as CR9); every other kind → "is any of" only. A stored
  `yes`/`no` condition shows as "is any of" with Yes / No ticked; the next tick saves it as `any_of`.
- **Value for "is any of":** the field's own values as ticks (choice / multi-choice: its `choices`; boolean: "Yes" →
  `yes`, "No" → `no`); except for booleans, a typed box adds a chip on Enter or blur; chips are removable; a choice
  condition's values not among the choices (made-up or stale) are chips ("(no longer an option)" is retired). For number
  kinds a typed chip is added only when it parses (a dot or a comma as the decimal sign; sent with a dot), else the row
  shows "Not a number" and nothing is saved; a dimension/weight shows the unit's short name after the chips.
- **Number fields** (is / at least / at most / between) accept a comma and send a dot (CR9 backlog).
- Every tick and chip change still saves the whole list (CR9 R1-1); numbers save once they parse.
**RE4 The rule's shots on the same cards.** With a rule selected the cards show its `shots` ordered by `final_index` or
`shoot_index` (the order switch is shared); the number is `final_no` / `shoot_no`; marks "Changed", "Added", "Left out"
(`data-mark`). A type card in a rule keeps split, shape, zoom and the crop drag, which save through
`templateRuleShotSet(rule, id, {left_out: false, …presets})`; its name, description and photo are the type's (no name
input, no Replace); its × (no confirmation) leaves it out. A left-out card shows "Left out" and "Bring back". An added
card is a full card (name, description, photo, presets, × with today's confirmation) over the rule-shot commands, and is
the only card with a drag handle; a drop calls `templateRuleShotsOrderSet(rule, shooting, ids)` with every shown id
(left-out included) after `moved`; a drop that would move a type card is ignored. The add tile reads "Add shot" / "Add
without a photo". Pressing the selected rule again (or "Back to the template") shows the type's cards. With no rule
selected the editor is exactly CR7's.
*Amended 2026-11-30 (v7; 10G §12 rules 2–4; CR10):* selecting is done in the set bar (RE5); "Back to the template" goes
(the line's "Original" and the bar replace it). **× says what it does:** on the Original (and on an added card in a set,
which exists only there) the × is "Delete shot" (`aria-label` "Delete shot <title>"; confirmation "Delete <title> and its
example photo?" with "Keep" / "Delete shot"); on a type card in a set it is "Leave out in this set" (`aria-label` "Leave
out <title> in this set"; no confirmation; "Bring back" undoes it). In a set **every card but a left-out one** has a drag
handle (RE6). With the Original open the editor is CR7's except for the × wording.

**RE5 The set bar** (v7, 2026-11-30; book 10G §12 rules 1–2; CR10·U2). `SetBar`, above the cards, replaces the Rules list:
- **The open set:** its name, its sentence (the Original: "Used when no set matches") and how many shots it changes
  (shots whose `mark` is `changed`, `added` or `left_out`: "No changes" / "1 shot changed" / "<n> shots changed"; none
  for the Original). The Original is open when a template is shown.
- **Moving:** "Previous set" / "Next set" step through Original, then the sets in list (priority) order, disabled at the
  ends; "Choose set" opens the list (`aria-label="Sets"`): the Original first (no handle), then each set with its name,
  sentence, count and a handle "Drag set <name>" (its own `DndContext id="template-sets"`; a drop calls
  `templateRulesReorder` and shows the new order at once); pressing a row opens that set and closes the list.
- **"+ Set"** adds a set (`templateRuleAdd`) and opens it (a new set shows one empty condition row, as CR9).
- **The open set's panel** (not for the Original): "Name of set" (as CR9's name input: placeholder `display_name`, value
  `name ?? ""`, saves on blur or Enter, Escape restores), its conditions (`RuleConditions`), "Delete set <name>" with the
  confirmation "Delete the set “<name>”?" ("Keep" / "Delete"); after a delete the Original is open. The Original's panel
  shows the hint (§6).
- **A failed read:** "Sets could not be read." in the bar (no alert); no "+ Set"; the Original stays usable.
- **In a set:** `.template-cards` carries `data-set-frame` (a set colour from the existing tokens) and the line
  `data-testid="set-line"` above the cards reads "Editing set <name>: changes apply only to <sentence> · " followed by the
  button "Original" (`aria-label="Show the Original"`); for a set that is not `usable`: "Editing set <name>: not used until
  its conditions are complete · Original". Marks as RE4. On the Original: no frame, no line, no marks.
- Every write's returned list replaces the sets; a failure shows its message (`role="alert"`) and re-reads (as CR9).

**RE6 Order in a set** (v7; book 10G §12 rule 4; CR10·U3). With a set open, in either order (the shared switch), every
shown card except a left-out one has a drag handle ("Drag <title>"); a drop calls `templateRuleShotsOrderSet(set, order
=== 'shooting', moved(shownIds, active, over))` with every shown id (left-out ids where they are). When the shown order is
the set's own (`own_final` in Final order, `own_shooting` in Shooting order) the toolbar shows "Own order" and the button
"Use the Original's order" → `templateRuleOrderReset(set, order === 'shooting')`. Whether a drop makes the order own is
the service's rule (RE1 v7): a drop that only moves an added shot among the Original's shots, in their Original order,
keeps the set following the Original.

**ZD The zoom draft and a quick crop drag** (v7; CR7 backlog note; CR10·U3). `useZoomDraft` (`TemplatesSection.tsx`): the
timer, when it fires `ZOOM_SAVE_MS` after the slider rests, sends `{...latest stored presets, zoom: draft}` (the latest
presets kept in a ref, not those captured when the slider moved); a crop drag's save (`onPosition`, which already carries
the zoom draft) cancels a pending zoom timer. So a crop released within 300 ms of the slider is kept, and a preset changed
meanwhile is not undone.

### NS — The properties at session creation (v6; 10G §11 rule 4, A16; CR9·U3)
After `createSession` resolves (an existing item or a new one), the dialog reads `templateRuleKeys(item.item_type)`.
`[]`, an empty type or a failed read → `onOpened(session)` at once (never blocks a session). Otherwise it reads
`getForm(item.id)` and shows a step with the item's title, the hint (§6) and, in rule-key order, each form field whose key
is a rule key (only those), rendered with the form's own input (`INPUTS[kindOf(definition)]`), prefilled with the field's
value (preset defaults included: `createSession` wrote them). A choice, yes/no or option input saves on change, a typed
input on blur, each with `setAttributeValue(item.id, key, value)` (an undo step of the new session, which announces it,
RU6); a failure shows its message and keeps the step. "Open session" (or Enter) → `onOpened(session)`. A key without a
form field is skipped.
*Amended 2026-11-30 (v7; 10G §12 rule 1; CR10·U3):* the hint reads "These decide which set of the <item type> template you
shoot." (§6). With CR11 a rule key may be a built-in field (e.g. `product.title`); the step shows it with the form's own
input like any other key (nothing else changes).

### CP — The side-by-side comparison (v7, 2026-11-30; book 10G §12 rule 6, changelog D26; CR11·U3–U4)
An editor aid: a shot of another item type's template shown beside a card's own shot. It knows nothing of sessions.
**CP1 Storage.** Table `template_comparisons (template_id INTEGER NOT NULL, rule_id INTEGER NOT NULL DEFAULT 0, container_id
INTEGER NOT NULL, other_template_id INTEGER NOT NULL, other_rule_id INTEGER NOT NULL DEFAULT 0, other_container_id INTEGER
NOT NULL, created_at INTEGER NOT NULL, PRIMARY KEY (template_id, rule_id, container_id))`, created by
`ensure_template_rule_tables` (`IF NOT EXISTS`; no numbered migration). `rule_id` / `other_rule_id` `0` = the Original
(`CardRef.rule_id = None`). One comparison per card per set: a new one for the same `(template, set, shot)` replaces it.
**CP2 Service** (`TemplateComparisonsService`, one transaction per call; each returns the template's comparisons in
`(rule_id, container_id)` order):
- `comparison_set(card, other)`: the card's shot must be a shot of its set (a base container of `card.template_id`, or an
  added shot of `card.rule_id`, which belongs to that template), and the same for `other` in its template, else
  `NotFound("container")` (or `NotFound("rule")` for an unknown set); `other.template_id == card.template_id` →
  `InvalidValue("compare with a shot of another item type")`. Nothing is stored on a refusal.
- `comparison_remove(card)`: deletes the card's comparison in that set (none → nothing).
- `comparisons(template_id)`: each row as a `ComparisonView`: `other_item_type` (the other template's item type),
  `other_set_name` ("Original", or the set's `display_name`), `other_shot` = the compared shot **as its set has it**: the
  Original's container, or the set's shot from `sequences`/`entry_container` with its effective presets (a left-out shot
  included, with its changed presets), `example_path` presented as `TemplatesService` does, `final_no` its number in that
  set (`0` when left out). A row whose card or compared shot, set or template no longer resolves is not returned.
- Reading and writing a comparison never touches either template (no `updated_at` change, no rule or container write).
**CP3 Quiet removal.** In the same transaction as the deletion, the store deletes every comparison row naming, on either
side: a deleted template (`template_delete`: `template_id` or `other_template_id`), a deleted set (`template_rule_rows_delete`:
`rule_id` or `other_rule_id`), a removed type container (`template_container_remove`: `container_id` with `template_id`, or
`other_container_id` with `other_template_id`), an added shot dropped by `template_rule_save` (`container_id` or
`other_container_id` among the dropped ids). Container rowids are reused, so a later container never inherits a
comparison. No message is shown (10G §12 rule 6, stated by planning: the comparison is a view only).
**CP4 A view only.** Nothing but the editor's commands reads `template_comparisons`: sessions, placement, the current shot,
the phone and the Template window are unchanged by any comparison.
**CP5 The editor** (`ComparePicker`, `TemplateCard`): each shown card that is not left out has "Compare <title>"; the
dialog "Compare with another shot" steps through **Item type** (`listTemplates()` minus the open type; none → "No other
item type has a template yet."), **Set** (`getTemplate(type)` and `templateRulesList(id)`: "Original", then the sets by
name in list order), **Shot** (thumbnails with `TemplateExample`, labelled "<final_no> · <title>": the Original's
containers by `final_no`; a set's shots without left-out ones by `final_index`), with "Back" between steps; choosing a
shot calls `templateComparisonSet(…)`, the returned list replaces the comparisons, and the dialog closes. The editor reads
`templateComparisonsList(template.id)` with the template (a rejection = no comparisons, no alert). A card whose `(open
set, container)` has a comparison carries `data-comparing` and shows `compare-own` (its own `PresetPreview`, crop drag
unchanged) and `compare-other` (a `PresetPreview` of the compared path and presets, no `onPosition`), the same size, with
the caption `compare-caption` "<item type> · <set name> · <shot title>" and × "Remove comparison" →
`templateComparisonRemove`. The compared shot is read by reference: its later edits show.
**Invariant CP.** Every returned comparison names a card and a shot that exist in their sets now; no comparison changes a
template, a session or the phone.
**CP5a The crop previews together (v8, 2026-11-30; 10G §12 rule 6 amended, changelog D27; CR12·U5).** A card with a
comparison shows two rows: the two pictures with their crop frames (`compare-own`, `compare-other`, as CP5), then **one**
row `data-testid="compare-results"` holding the two crop previews (`PresetPreview`'s "Result" block, `.preset-result`):
the own one first, the compared one second, side by side and touching (no gap, no border between them), both the same
height. Neither `compare-own` nor `compare-other` holds a `.preset-result` then. A card without a comparison is unchanged
(its result under its picture). The two columns are the same width: `.template-compare-other` loses its `padding-left:
10px` and `border-left: 2px` (the "about 12 px narrower" of the CR11 backlog); the compared column is marked by its
caption only. The crop of the own picture still drags (CP5); the compared one still does not.
**CP v15 (2026-12-08, changelog E13 (5)).** CP2's refusal and CP5's Item type and Shot steps are amended: a shot of the
same item type may be compared (the card's own shot excepted). See "v15 notes on other contracts".

### SY — Fewer trips between the phone and the Mac (v8, 2026-11-30; book 10J LV-D23 (4), changelog D27; CR12·U1–U2; amends `master_plan_live.md` PH4, PH5, PH6, PH7 in effect)
**SY1 The session revision.** The phone server's existing counter `Feed.rev` (PH5's `rev`, `phone/ws.rs:103–159`) is the
session revision. It starts at `seed = max(1, clock.now_ms()) × 1000` when the `PhoneServer` is created (so a relaunched
Mac counts above its previous run unless its wall clock went back further than its events ÷ 1000 ms; SY3 (5) covers that
case) and grows by one at every `session` message (unchanged triggers: `ActiveSessionChanged`, and `SessionChanged` /
`PhotoAdded` / `PhotoChanged` of the active session). The App's events reach the bridge synchronously (`EventHub::emit`
calls each observer on the emitting thread, `crates/integrations/src/lib.rs:1619–1635`), so when a service call returns,
the revision already counts the changes it announced. **Reading rule:** an answer that carries a session reads `rev`
**before** it builds the view; a view tagged `r` therefore holds every change announced with a `rev ≤ r` (it may hold
later, unannounced ones too).
**SY2 Answers.** `GET /session` → `{session, rev}`. Action POSTs answer their present fields plus `rev` and `session` (the
active session's `PhoneSession` read after the action as SY1 says; `null` when no session is active):
`/current`, `/retake`, `/photos/<id>/move`, `/photos/<id>/classify`, `/photos/<id>/delete` → `{ok: true, rev, session}`;
`/capture` → `{capture_id, rev, session}`; `/photos/<id>/composition`, `/photos/<id>/composition/reset` → `{revision,
rev, session}`. `/focus`, `/focus/clear` are unchanged. A view that fails to build after the action committed → the
answer without `session` (status 200; the phone then reads once, SY3 (4)). A refusal keeps `{error: {code, message}}`.
PH5's `capture` message gains `rev` (the Feed's `rev` when it is written; the adapter reports the exposure to the ledger,
whose CS5 binding announces `SessionChanged`, before the hub reports `Exposed`, so that `rev` counts the binding).
**SY3 The phone's reading rules** (`phone/sync.ts`, `SessionSync`; a core mechanism). State: `shown` (the `rev` of the
view on screen; `null` before the first view and after each socket open), `wanted` (the highest `rev` a message
announced), `reading` (a session read in flight), `acting` (an action request in flight, PL4).
1. A view with a `rev` is applied iff `shown` is `null` or `rev ≥ shown`; then `shown = rev`. A view without `rev` is
   applied and leaves `shown` as it was (an older Mac; in practice only the tests' `FakeMac`).
2. A `session` message whose `rev ≤ shown` starts nothing. Otherwise `wanted = max(wanted, rev)`, and a read starts now
   iff neither `reading` nor `acting`.
3. When a read returns: (1) applies; then one more read iff `wanted > shown`.
4. When an action answer returns: its `session`, if present, is offered to (1); then one read iff `wanted > shown` or the
   answer had no `session` (or was a refusal, PL5).
5. A socket open → `shown = null`, then one read (PH7's "read the session again", kept).
So a burst of `session` messages during a read costs at most one more read, and the phone's own actions cost none.
**SY4 Cache headers** (RFC 9111 `Cache-Control`, RFC 8246 `immutable`, RFC 9110 §8.8.3 `ETag` and §13.1.2
`If-None-Match`; the rows assert our headers, never a browser's cache):

| Route | When | `Cache-Control` | Also |
|---|---|---|---|
| `/assets/<file>` | 200 | `public, max-age=31536000, immutable` | Vite gives a changed file a new hashed name |
| `/phone`, `/phone/` | 200 | `no-cache` | `ETag: "<byte length>-<modified ms>"`; a request whose `If-None-Match` equals it → `304`, empty body |
| `/phone/icon.png` | 200 | `public, max-age=86400` | |
| `/phone/manifest.webmanifest` | 200 | `no-store` | (it carries the token) |
| `/photos/<id>/preview`, `/containers/<id>/example`, (CR14) `/exposures/<id>/quick` | 200 and the request's `v` equals the served file's current token | `private, max-age=31536000, immutable` | |
| the same | 200 and `v` absent or not the current token | `no-store` | |
| any error answer | | `no-store` | |

`PhoneShot` + `example_version: string | null`: the PH6a token rule applied to the example file (`null` when the shot has
no example). The phone's `exampleUrl(token, container_id, version)` adds `&v=<version>` when it is a string.
**SY5 Pairing writes.** `verify` reads the pairing on every request as today; it writes `last_seen_at` only when the
stored value is `NULL` or older than `SEEN_WRITE_MS` (60 000 ms) at `now` (one conditional `UPDATE … AND (last_seen_at IS
NULL OR last_seen_at < ?now − 60000)` inside `phone_pairing_seen`, then the read). Settings → Phone's "last seen" is at
most a minute old; a picture request no longer writes the database.
**SY6 The cost of a read, stated, and the request time.** Today one `phone_view` makes two store transactions
(`CurrentShots::current`, then the view's), each running `template_of` (CR8's `settle`), reads one place row per Main
photo (in `taken` and again in the view), one composition per shown photo, and per shown photo **two** file-system calls
(`is_file` of the adjusted preview for PH6c, `metadata` of the served file for PH6a). Changed: **one** `metadata` of the
served file per photo (it says both that the file is there and when it changed; PH6c's "adjusted preview on disk" = the
served file is the adjusted path and that call succeeded). The rest stays (in-process SQLite reads, no network); the
saving that matters is SY2–SY3 (≈ 3–5 full reads per action → 0–1). `phone.request` gains `ms=<integer>` (the handler's
start to its response, rounded) on every line it writes.
**Invariant SY.** The phone never replaces a view with one of a lower revision; every change the Mac announces reaches the
phone through an answer or at most one read after the read in flight; a pairing's picture requests write the database at
most once a minute; a file served under a versioned URL with `immutable` is the file that token names.

### RQ — Request ids (v8, 2026-11-30; book 10J LV-D23 (1) "each with its own id so a resend after a Wi-Fi hiccup happens once"; CR13·U1)
**RQ1 Shape.** Every action POST (`/capture`, `/current`, `/retake`, `/photos/<id>/move`, `/photos/<id>/classify`,
`/photos/<id>/delete`, `/photos/<id>/composition`, `/photos/<id>/composition/reset`) may carry the header
`X-PSM-Request: <id>`, 1–64 characters of `[A-Za-z0-9_-]`; any other value → `400 invalid_value`, nothing done. No header →
handled as today (done each time). The request bodies are unchanged. `/focus` and `/focus/clear` take none.
**RQ2 Memory.** Per pairing, in memory (`RecentRequests`): the last `REQUEST_MEMORY_COUNT` (64) ids handled, each with its
outcome — the status and `{error}` body of a refusal, or the result fields of a success (`ok`, `capture_id`, `revision`);
never the session. An entry is forgotten `REQUEST_MEMORY_MS` (600 000 ms, the App's clock) after it was stored, or when a
65th newer one is stored. A relaunch forgets every entry (RQ4).
**RQ3 Order and repeats.** A pairing's action POSTs are handled one at a time in the order they reach the server: a
per-pairing lock is taken before the id is looked up and released after the outcome is stored. A request whose id is
remembered gets that outcome back, with `rev` and `session` read now (SY2), and nothing is done again. Two pairings never
share an entry.
**RQ4 The server's start.** `GET /hello` + `boot`: 16 lowercase hex characters drawn at the `PhoneServer`'s creation
(`getrandom`). The phone reads `hello` at load and at each socket open; a `boot` other than the last one it saw means the
Mac forgot its ids: PL5 (e).
**RQ5 Log.** `phone.request route= status= pairing= ms= request=<id>|- repeat=<true|false>` (never the token).
**Invariant RQ.** While remembered, a pairing's request id is acted on at most once, and every repeat answers the first
outcome.

### PL — The pending layer (v8, 2026-11-30; book 10J LV-D23 (1)(2); CR13·U2–U3; replaces `master_plan_live.md` PH9.5 and PH9.5a's scope)
**PL1 State** (the phone's reducer, `phone/state.ts`). `mac` (the last view applied by SY3, with its `rev`), `pending:
PendingAction[]` (in the order made: `{request_id, action, sent, first_sent_at, answered_rev: number | null}`), and
`view` = `shownOf(mac, pending)`: the pending actions folded over `mac` with `predict` (PL2), an action the prediction
refuses being skipped. `view` is computed only when `mac` or `pending` changes, never per live frame (`drawn` is dispatched
only when a frame's generation or size is new, `Stage.tsx:238`). **Every reader of the session reads `state.view`**, so all
of them show the pending actions: `Stage` and `TemplateLayer` (`currentShot`, `inFreeShot`, `stageRatio`, the Free shot
part of `wantsLive`), `ControlBar` (`nextStep`), both `Dock`s (live screen and Preview), `previewSubject` (Preview,
`PhotoDrawer`, `ReframeEditor`'s image, the Move confirmation), `itemRows`, `landedToast` and the capture `reconcile`.
PH9.5a's `pending` / `arranged` / `chain` state goes; "while anything is pending nothing lifts" reads `pending.length > 0`.
**PL2 Prediction** (`phone/predict.ts`, a core mechanism; the Mac's rules as cited). `predict(view, action) → {view} |
{refused: code}`. `order` = `view.shots` (shooting order, PH6). `taken(view)` = the shots with a photo or `incoming`
(the Mac's `taken` counts the containers held by shutters on the way, `current_shot.rs:162–180`, CS4a). `nextUntaken(order,
taken, from)` = `mechanisms/current_shot.rs::next_untaken` (the first after `from` not taken, wrapping to the start, else
none). After every predicted action `settleCurrent`: when `current` is a shot `c ∈ taken` → `nextUntaken(order, taken, c)`
(none → Free) (CS1's `resolve`, `current_shot.rs:243–256`); `counts = {main: shots with a photo + extras, condition:
condition.length}`. An action whose `session_id` ≠ `view.id` → `session_changed`.

| Action (phone) | Refused (code) when | Predicted view (then `settleCurrent`) |
|---|---|---|
| choose a shot `c` (tap, Next) | untemplated → `no_template`; `c` not among the shots → `not_in_template`; `c ∈ taken` → `shot_filled` | `current = c` (CS7 `set`, `current_shot.rs:303–334`) |
| choose Free | untemplated → `no_template` | `current = Free` |
| retake `c` (drawer, swipe left) | `c` has no photo → `not_in_template` | `c`'s photo → none, `incoming` false; `current = c` (CS7 Retake, `template_placement.rs:650–711`) |
| move `p` onto shot `t` (drop) | untemplated → `no_template`; `p` not in the view → `not_found` | `applyDrop` swap (`move_photo`'s swap arms, `template_placement.rs:1100–1112`) |
| move `p` `extra_insert i` / `condition_insert i` | `p` not in that group, or `i` outside `1..group length` → `invalid_value` | `applyDrop` insert |
| classify `p` to Main | — | from a shot: the shot empties, `p` at the extras' end, `current` = that shot (`set_after_take_out`); from Condition: to the extras' end; an extra: unchanged (`classify_to`, :975–987) |
| classify `p` to Condition | — | from a shot: the shot empties, `p` at Condition's end, `current` = that shot; an extra: to Condition's end; a Condition photo: unchanged |
| delete `p` (swipe left on an extra or a Condition photo) | `p` not in the view → `not_found` | `p` leaves its group (`ReviewService::delete`) |
| reframe Done `p` with `values` | `p` has no `composition` → `frame_unknown` | `p`'s composition = `values`, `revision + 1` (`set_at_revision`) |
| reframe Reset then Done `p` | the same | `values = resetValues(frame, default_shape)` (PH12), `revision + 1` |
| capture (CR14) | — | QP7 |

Not predicted (the Mac's alone): presets, the set in use, other shutters' `incoming`, previews and their tokens.
**PL3 Parity.** The Mac's rules live in `crates/core/src/services/current_shot.rs` (`set`, `taken`, `resolve`),
`crates/core/src/mechanisms/current_shot.rs` (`next_untaken`), `crates/core/src/services/template_placement.rs` (`retake`,
`move_photo`, `classify_to`), `ReviewService::delete` and `CompositionService::{set_at_revision, reset_at_revision}`; the
phone's in `apps/desktop/src/phone/predict.ts` (with `arrange.ts`'s `applyDrop`). One committed file holds the expected
outcomes both sides are checked against: `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json`, an array of
`{name, before: PhoneSession, action, after: PhoneSession | {refused: code}}`. The suite (`cr13_prediction_cases.rs`)
builds each case through the real services, takes `before` from `phone_view`, runs the action through the phone server's
route (`TestPhone`), takes `after` (the answer's `session`, or the refusal's code), and compares the whole list with the
committed file (equal, else it fails); with `PSM_WRITE_CASES=1` it writes the file instead. Tokens that hold file times
(`preview`, `example_version`, and from CR14 `quick.v`) are written as `"<token>"` when non-null. Vitest (`cr13_predict.test.ts`)
runs `predict(before, action)` on every case and compares the fields the prediction owns (each shot's photo id and
`incoming`, `current`, the extras' and Condition's ids in order, `counts`, each image's composition values) with `after`.
A rule changed on the Mac changes the file, so the suite fails until it is rewritten, and the rewritten file fails the
phone until `predict` follows.
**PL4 Sending.** Each action gets a request id `<page>-<n>` (`page` = 8 base-36 characters from `Math.random()` at page load,
no secure-context API, card LV3; `n` counts from 1) and goes out **in order, one at a time**: the next is sent when the
one before has its answer or has left `pending`. Just before it is sent, an action is predicted again on the view without
it; refused → it leaves `pending` unsent (PL5 (b)'s notice).
**PL5 Ends** (per action):
- (a) **answered** → `answered_rev = answer.rev` (its `session` offered to SY3); the action stays applied until `mac.rev ≥
  answered_rev` (the Mac's view includes it), then leaves `pending`. An answer without `rev` (an older Mac; the tests'
  `FakeMac`) → the action leaves `pending` at the next view applied after the answer;
- (b) **refused** (an `{error}` answer) → it leaves `pending`, and so does every later action the prediction now refuses
  on what remains ("what was stacked on it": unsent ones are not sent); the notice for its code (§6 v8); one read (SY3 (4)).
  Actions that still predict stay. A refused `session_changed` drops every action of that session;
- (c) **no HTTP answer** (the request rejected: network) → it stays applied, unsent; sent again with the **same** id at
  the next socket open, or 1 000 ms later while the socket is open;
- (d) `PENDING_MS` (8 000 ms, `DRAG.pendingMs`) after its **first** send without an answer → it leaves `pending` (and what
  was stacked on it, as (b)), one read, no notice;
- (e) a socket open whose `hello.boot` differs from the last seen (RQ4) → every action not yet answered leaves `pending`
  unsent; one read.
PH9.5a's 8 s bounds (per request, and on the read after the last answer) are replaced by (d); the follow-up read is no
longer needed (SY2).
**PL6 Unchanged.** PH9.1–PH9.4 decide which action a gesture makes; `applyDrop` stays the arrangement rule; tiles keyed by
photo (LV9); PH12's editor (Done sends one request; it no longer waits for the answer to close).
**Invariant PL.** What the phone shows is the Mac's last view with the person's unconfirmed actions applied by the Mac's
rules; an action leaves the screen only when the Mac's view includes it, the Mac refuses it, or 8 s pass without an answer;
a refusal changes nothing but that action and what depended on it.

### QP — The quick picture (v8, 2026-11-30; book 10J LV-D23 (3), changelog D27; CR14; amends SW2/SW3 and PH6c in effect)
**QP1 When.** At every `exposure_observed` (CS5; the phone's, the Mac's or the camera body's shutter alike, any
`capture.exposed` association), inside the ledger's worker lock, after the exposure row is bound: `frame =
hub.newest()` (`LiveViewHub::newest`, `live_view.rs:200`). The Mac holds a frame whenever the camera is connected with live
view, viewer or not: the helper starts its live runner as soon as a link is up (`native/camera-sidecar/src/main.cpp:
576–578`) and the hub stores `newest` on every publish whatever the demand (`live_view.rs:143`; MC-LV2's no-sleep rule).
No pull is added and no rate changes; the cost is one file write of the frame as received (≈ 60–110 KB, H3) per exposure.
Not used: no `newest` (live off or unavailable, a Capture One tether, a stopped source: HB1 clears it) → `quick.none
exposure=<id> reason=no_live`; a frame whose `captured_at_ms` (the hub's stamp, the App's clock) is more than
`QUICK_MAX_AGE_MS` (2 000 ms) before the exposure's `created_at` (the same clock) → `quick.none exposure=<id>
reason=stale`. Then the shot shows the sweep alone, as today.
**QP2 Storage** (additive: `ensure.rs::ensure_quick_pictures`, no numbered migration). Table `quick_pictures (exposure_id
INTEGER PRIMARY KEY, file TEXT NOT NULL, width INTEGER NOT NULL, height INTEGER NOT NULL, seq INTEGER NOT NULL, age_ms
INTEGER NOT NULL, created_at INTEGER NOT NULL)`; the file `<data root>/quick/<exposure_id>.jpg` (`AppPaths.root`), written
before its row. Log `quick.kept exposure=<id> seq=<frame seq> age_ms=<exposure created_at − frame captured_at_ms>
bytes=<n>`. A
failed write → no row, a warning; the exposure, its binding and its file are unaffected.
**QP3 Before the photo row** (the exposure is on the way, CS4a). Phone: `PhoneShot` + `quick: {exposure_id, v} | null`
(non-null only while `incoming`; `v` = the PH6a token rule on the quick file); `PhoneSession` + `incoming_quick: {extras:
(QuickRef | null)[], condition: (QuickRef | null)[]}` (one per waiting tile of PH6b, in exposure order, the same lengths
as PH6b's counts); route `GET /api/phone/v1/exposures/<id>/quick?pair=&v=` serves the file of an exposure of the active
session (else 404; SY4's cache rule). Mac: `TemplateView` + `incoming: Vec<IncomingShot {exposure_id, container_id:
Option<i64>, quick_preview_path: Option<String>}>` (the CS4a set at the read; `container_id` = its binding; `None` →
Condition in a templated session, the end of Main in an untemplated one).
**QP4 At arrival** (the photo row of a delivery whose exposure has a quick picture; for a late match (LR1), at the match):
- the photo's quick picture is its exposure's;
- its frame: `adopt_frame(raw, Fingerprint {frame: the quick picture's width × height, source: Camera})`, P58's provisional
  camera frame (`crates/infra/src/sqlite/store.rs:649–733`): the composition is fractions of it; Capture One's frame
  replaces it later keeping the fractions (re-fitted only if the rect no longer validates: `refit_rect` restores the
  shape's ratio about its centre, `mechanisms/composition.rs:165–196`); a Capture One frame of the other orientation
  makes a default framing again and turns a framing made by hand into `needs_review` ("Re-frame", visible). The
  embedded-JPEG job (`OriginalPreviewJob`) is unchanged; its camera frame is skipped once one exists (P58);
- what a photo shows, first that exists: Capture One's adjusted preview → **the quick picture** → the camera's embedded
  JPEG → the thumbnail. Phone: `preview_file` and its token follow that order; `PhoneImage` + `quick: bool` (the served file
  is the quick picture); PH6c's `composition` is given when the served file is the adjusted preview **or the quick
  picture**. Mac: `PhotoResponse` + `quick_preview_path: Option<String>` (while the file exists); `Thumb` and `StageImage`
  show adjusted → quick → original.
- **Geometry.** The live frame is 1024×680 (LV-S1, High quality; aspect 1.506) and the a7R V's RAW 3:2 (1.5). A crop is
  stored as fractions of the quick frame and means the same fractions of the real photo; a shape-constrained rect that no
  longer validates on the real frame (here ≤ 0.4 % off) is restored to its exact shape by `refit_rect`.
**QP5 Framing on the quick picture.** Reframe (the phone's PH12, the Mac's compose) works on a photo whose picture is the
quick picture (it has a frame by QP4), saved as any composition (MC-27), and kept when Capture One's preview arrives (QP4).
Before the photo row exists (its file still on its way, ≈ 1–5 s on Wi-Fi) there is no photo to frame: the waiting tile
takes no tap (PH6b, unchanged).
**QP6 Retention.** A quick picture (file and row) is deleted:
- after the photo's first Capture One preview is committed (`PreviewService`, beside `arrival.preview_ready`,
  `previews.rs:479–495`), so the adjusted preview is served before the quick file goes;
- at each new exposure and at start, when its exposure is no longer on the way and has no photo (the file never came:
  CS4a's `FIFO_WINDOW_MS`), or when it is older than `QUICK_KEEP_MS` (24 h: a photo Capture One never rendered then shows
  its embedded JPEG).
A Retake or Deny of a photo showing its quick picture denies it as today; its quick picture goes by these rules.
**QP7 The phone's own frame, and the advance** (the phone's shutter; CR14·U3 on CR13's layer). `LiveCanvas` keeps the last
drawn frame's JPEG and when it was drawn (`lastFrame(): {jpeg: Blob, at: number} | null`). The shutter makes a `capture`
pending action. Its prediction: the current shot `c` becomes `incoming` (with Free: one more Condition waiting tile in a
templated session, one more at the end of Main in an untemplated one), showing the local picture (an object URL of that
Blob) iff live is shown (`liveShown`) and that frame was drawn within `QUICK_LOCAL_MS` (1 000 ms), else the sweep alone;
then `current = nextUntaken(order, taken ∪ {c}, c)` (CS5's `advance_after_binding`, `current_shot.rs:212–226`). Its ends:
(a) the `capture` message `exposed` with `rev` r → `answered_rev = r` (PL5 (a)); (b) `failed` → it leaves, notice "Not
taken. Try again."; (c) PL5 (d). The local picture stays on its tile until the Mac's picture for that tile has loaded (the
same `<img>` keeps the old picture until the new one is available); its object URL is then revoked.
**QP8 The sweep over a quick picture** (amends SW2, SW3; Mac and phone). While a shown picture is a quick picture (the
Mac's or the phone's own), the sweep runs over it: SW3's band, `pointer-events: none`, no base (`background:
transparent`), so the picture shows under the band: phone `.ph-photo-wait[data-over]`, Mac `.photo-wait[data-over]`. The
Mac's waiting tile without a picture uses `.photo-wait` with SW3's rules in Mac tokens. The sweep goes when the real
picture has loaded; reduced motion stops the band (SW3).
**Invariant QP.** From the camera's exposure until Capture One's preview, a photo whose exposure had a live frame shows
that frame wherever it shows, on the Mac and the phone, under the sweep; a crop made on it is the crop of the real photo;
no quick picture is kept past 24 h; the photo's binding, placement and files are exactly as without it.

### DF — The day's fixes (v8, 2026-11-30; changelog D27; CR12·U3–U4)
**DF1 Reach before a cached Wi-Fi connect.** In `SdkCameraAdapter::connect` for a `direct-ip:` endpoint (P63's cached
endpoint, `native/camera-sidecar/src/sdk_adapter.cpp:50–52`), before `session_.connect`: `reach(ip, port,
REACH_TIMEOUT_MS)` with port 22 when SSH is used (`ssh_user` set: the fingerprint is fetched over SSH,
`camera_connection.cpp:452–476`) else 15740 (PTP/IP). `reach` is a non-blocking TCP connect bounded by `poll`: connected,
or refused (`ECONNREFUSED`: the camera answered) → `Reachable`; no answer within the bound, `EHOSTUNREACH`, `ENETUNREACH`,
`EHOSTDOWN`, `ETIMEDOUT` → `Unreachable`; any other error → `Reachable` (the SDK decides). `Unreachable` → `ConnectResult
{ok: false, fatal: false, sdk_error: 0, message: "camera not reachable"}` and `connect.unreachable transport=wifi port=<p>
duration_ms=<n>`, with no SDK call; P63's recovery branch then tries again at once (unchanged,
`transport_manager.cpp:410–423`). `REACH_TIMEOUT_MS` = 3 000. Why: after a drop the first attempt fetched the fingerprint
from a camera that was off and waited for the Mac's own TCP connect timeout (75 s on macOS: the log's `duration_ms=75001`);
a camera that is on answers in milliseconds on the LAN, so a slow but good connect passes the probe and then runs exactly
as today (`connect_timeout_s` 20 for `OnConnected`). Enumerated discovery endpoints are not probed.
**DF2 Opening a session does not wait for Capture One.** With a camera that does not shoot through Capture One (A16:
`claim_target` returns true), `session_activate` and `session_deactivate` return once the filing target is stored (the
active session changed, `ActiveSessionChanged` emitted, photos filed there from that moment); the Capture One part
(`activate` / `deactivate` with the target claimed) then runs on its own thread through `CAPTURE_TARGET_ORDER.run`
(tickets in request order; a newer request skips an older one not yet started: A10, unchanged). With a tethered camera
(`claim_target` false: Capture One's folder is where photos land) the command still waits. A Capture One failure reaches
the person as today, through the health item `editor_not_following`. **Ordering guarantee:** a photo whose file arrives
during the switch belongs to the session its delivery names (A16; `arrival.rs:304–313`), whatever Capture One shows; the
switch's `collection_switched` follow-up catches Capture One up. The commands' bodies move to
`psm_integrations::session_switch::{open, leave}` so the suite calls the same code.
**DF3 A "not cleared" that cannot change is told once.** `retention::verify` tells apart `ProductGone` (`media_readback` →
`Error::NotFound`, the Shopify adapter's answer for a null product, `crates/integrations/src/commerce/shopify/adapter.rs:
1784–1787`) and `ImagesMissing {not_uploaded, no_media_id, not_on_shop}` (per missing image of the latest Done publish,
`retention.rs:66–146`: its photo link is not `ready`; it is ready without a media id; the shop does not list that media).
Neither can change without a new publish (the expected images are that publish's links), so the item is **blocked**:
`item_retention` + `blocked_reason TEXT` (`product_gone` | `images_missing`) and `blocked_seq INTEGER` (the session's
`published_seq` then), plus `blocked_missing INTEGER` (the missing count, so the health text reads the same after a
relaunch; amended 2026-12-01 from the CR12 review), added by `ensure`. A blocked item is not verified again (no shop read, no line) while its session's
`published_seq` is unchanged; a new publish unblocks it at the next scan. Told once: one line at blocking,
`storage.not_cleared item=<sku> reason=product_gone` or `… reason=images_missing missing=<n> not_uploaded=<a>
no_media_id=<b> not_on_shop=<c>`; the storage health text names it while it is blocked (§6 v8). Any other failed read
(network, a 5xx) keeps today's `VERIFY_RETRY` (900 s). Persisted, so a relaunch does not ask again.
**DF4 One measurement for the live freezes** (amends LM1, LM4, LM6, LM8). The same two numbers at every hop, per 10-s
window: `gap_ms_max` (the longest time between two consecutive frames at that hop, one decimal; a gap counts in the window of the frame that ends it, so a single-frame window shows the gap back
to the previous window's last frame; `-` / `null` only after a (re)start with fewer than two frames; amended 2026-12-01
from the CR12 review) and `gaps_400` (how many of those gaps were ≥ 400 ms):
- camera → helper: `liveview.stats` + `new_gap_ms_max`, `new_gaps_400` between consecutive new (forwarded) frames, steady
  clock (`LiveStats::on_pull` gains the pull's time);
- helper → Mac: `live.source` + `gap_ms_max`, `gaps_400` between consecutive `Forwarded` publishes of the hub;
- Mac → phone: `live.viewer` + `gap_ms_max`, `gaps_400` between consecutive completed binary writes of that socket;
- the phone: `client_stats` + `rx_gap_ms_max` (between frames received, before the gen/seq filter), `rx_gaps_400`,
  `gaps_400` (draw gaps; `gap_ms_max` exists): optional keys as LM6a (inside the shape for R4, not required for R5; R8 for
  `rx_gap_ms_max`; the two counts integers 0…100 000); the Mac's line + `rx_gap_ms_max= rx_gaps_400= gaps_400=`.
A freeze is located at the first hop (in that order) whose window has `gaps_400 > 0`. LM8 gains "How to read a freeze".
Nothing else of the live picture changes (LM0).
**DF5 Filed files are taken at once.** A file the capture ledger filed — a `camera_deliveries` row with `state = 'done'`
whose `final_path` is the file and whose `size` equals its length — is complete by construction (received, size-checked
and renamed into place without replacing, 10E R-I27): `ArrivalService::observe` accepts it at once (no pending entry, no
1 s look, `arrival.rs:203–233`). Every other file keeps the stability look. `filed_to_row_ms` then measures the watcher's
latency, not the 1 s look.

### v8 notes on other contracts (2026-11-30, LV-D23)
- **CS** (`master_plan_live.md` §5): CS1's `resolve`, CS4's `next_untaken`, CS7's `set` and Retake and PH4a's classify are
  also predicted on the phone (PL2); a change to them changes `prediction_cases.json` (PL3). PH5's `capture` + `rev` (SY2).
- **PB**: unchanged. The quick picture takes the Mac's hub frame (QP1), not the playout; the phone's own frame is the one
  `LiveCanvas` last drew after the playout (QP7).
- **LM**: DF4 extends LM1, LM4, LM6 (optional keys) and LM8.
- **SW**: QP8 adds the sweep over a quick picture (phone and Mac).
- **PH**: PH4 answers + `rev`/`session` (SY2), `hello` + `boot` (RQ4), `X-PSM-Request` (RQ1); PH6 + `example_version`
  (SY4), `quick` / `incoming_quick` (QP3), `PhoneImage.quick` (QP4); PH6c's `composition` also on a quick picture (QP4);
  PH7's "read after every action" → SY3; PH9.5 / PH9.5a → PL.

### SF — The shutter first (v9, 2026-12-01; book 10J LV-D24 (1), (2), (6), changelog D28; CR15·U2, U4)
**SF1 The capture lane (Mac).** `POST /capture` is not one of RQ3's turn-taking actions: it never waits for the pairing's
turn and never holds it. Before the camera command it does only: the pairing check (`verify`), the session guard, the
request-id lookup, and SF3's record. Repeats: with `X-PSM-Request`, a per-pairing **capture lock** (not the turn) covers
recall → command → store, so one id fires the camera at most once while remembered (RQ2's memory and limits); a repeat
answers the first `capture_id` with the current `rev`. `PhoneServer::hold_turn(token)` holds a pairing's action turn
(tests and diagnostics only; nothing in the app calls it).
**SF2 The answer.** `{capture_id, rev}` (`rev` = the Feed's revision at the answer). No session view is built (amends SY2).
The capture still ends on the phone by PH5's `capture` message (`exposed` with its `rev`, PL5 (a); `failed`; QP7).
**SF3 The named shot.** The capture body: `{session_id, shot?: {container_id: <int> | null}, tapped_at?: <int> | null,
wait_ms?: <int>}`. With `shot`, the exposure of that capture is bound to the named shot instead of the shot current at the
camera's report: `container_id` → that container when it is a container of the session's effective template (RU1), else
none; `null` → none (Free). Then CS5's `advance_after_binding` runs from the named binding. Without `shot` (an older
phone, the Mac's shutter, the camera body) the binding is as today (CS5). The record (capture id → session, shot) exists
before that capture's exposure can be bound — **by construction, not by timing** (e.g. written under `CurrentShots`' lock
around the command, or with an id chosen before the command; delegated). A record is used once, and forgotten at use, at
a change of active session, or 60 000 ms (the App's clock) after it was made; at most 32 are kept (the oldest goes). A
late match (LR1) keeps the earlier binding, as today.
**SF4 No second focus.** `DirectCameraAdapter` remembers `focused_at`: set to the App's clock (the runtime's) when a
`focus.result` maps to `FocusOutcome::Focused`; forgotten by any new focus request (a tap, and the clear, which is a focus
request with `af = false`, `live_view::focus_clear`), and by any other outcome (`NotFocused`, `Failed`, `Refused`,
`Superseded`, `NoReport`). Every `capture` through the adapter (the phone's, the Mac's command, any `CameraService::capture`)
sends `af = 0` iff `focused_at` is remembered and `now − focused_at ≤ FOCUS_FRESH_MS` (10 000), else `af = 1`; one line
`capture.request capture=<id> af=<0|1> focus_age_ms=<now − focused_at, or - when none is remembered>`. The camera body's own
shutter is the camera's (not ours). The helper's `capture(id, af, …)` is unchanged.
**SF5 The tap time.** The phone sends `tapped_at` = `round(Date.now() + offset)` at the press, CK2's offset (the Mac's clock),
`null` while no offset is known; `wait_ms` = the phone's time from the press to the request's start. The Mac writes once per
capture handled (not for a repeat) `capture.tap capture=<id> request=<id|-> tap_to_mac_ms=<handler start on the App's
clock − tapped_at, or -> phone_wait_ms=<wait_ms, or ->`. Clock rule: `tap_to_mac_ms` covers the phone's wait, the network
and the Mac's queue; its error is CK2's offset error (at most half the best round trip of the last four samples).
**SF6 The phone.** A `capture` pending action (PL1, QP7) is **sent at once when made**, outside PL4's one-at-a-time order
(the other actions keep that order among themselves), with `shot` = the current shot of `shownOf(mac, pending before
it)` (`{container_id: <id>}`, or `{container_id: null}` for Free) and SF5's fields. Pending actions made before it that are
**unsent** and only choose the current shot (choose a shot, Free, Next) leave `pending` without being sent (the capture
carries the choice); every other pending action is sent as PL4 says. A refusal `shot_filled` of a shot choice whose shot is
the named shot of a capture still pending is dropped **without** its notice (PL5 (b) otherwise unchanged). The capture's
answer starts no read (SY3 (4) v9).
**Invariant SF.** A shutter's camera command never waits for another phone action or for a session view; its photo lands
in the shot the person saw as current when pressing; the camera does not focus again within 10 s of a tap-to-focus that
succeeded with no focus request since.

### SA — Session answers (v9; book 10J LV-D24 (5); CR15·U3; amends SY2, RQ3 in effect)
**SA1 The turn ends at the outcome.** In an action POST the pairing's turn is released once the outcome is stored (RQ2),
before the answer's view is built; the answer reads `rev` before it builds (SY1). RQ3's "one at a time" is the decision.
**SA2 One view per revision.** `ViewCache` (one entry: `session_id`, `rev`, the built `PhoneSession`, `built_at`,
`valid_until`). An action's answer or `GET /session` that reads revision `r` while session `s` is active uses the entry iff
`entry.session_id = s`, `entry.rev = r` and `now < valid_until`; otherwise it builds the view and stores it (a build that
fails stores nothing). `phone.request` gains `view=built|cached|-` (`-`: no view, e.g. a capture, a refusal, a picture).
**SA3 Validity.** `valid_until` = the earliest of: (b) the first moment a shutter held in the view stops being on its way
by CS4a's own rule (its exposure's window end), or a quick picture in the view reaches QP6's 24 h; (c) `built_at +
VIEW_CACHE_MS` (2 000), which bounds changes that announce no `session` message (a template or settings edit). (a) Every
announced change raises `rev` (SY1), so the entry no longer matches.
**SA4 The cost.** Every build logs `phone.view session=<id> rev=<r> ms=<total> current_ms=<CurrentShots::current>
build_ms=<the view's transaction> files_ms=<file-system calls> photos=<Main + Condition photos>`. CR15·U3 measures on a
scaled fixture before changing anything, records the numbers in its Review log and removes the largest cost found; after
it, whatever the cause: one effective-template `settle` per build, and no file-system call while the store's lock is held.
**Invariant SA.** An answer at revision `r` shows every change announced up to `r`; a pairing's next action never waits for
the previous action's view.

### QF — Framing on the quick picture before the photo (v9; book 10J LV-D24 (4), changelog D28; CR16; replaces QP5's "Before the photo row exists … the waiting tile takes no tap")
**QF1 Storage** (additive, `ensure.rs::ensure_held_framings`, no numbered migration). `held_framings (exposure_id INTEGER
PRIMARY KEY, values_json TEXT NOT NULL, revision INTEGER NOT NULL, photo_id INTEGER, photo_revision INTEGER, updated_at
INTEGER NOT NULL)`; `values_json` = the serde form of `CompositionValues`. Rows are written by QF4 (c) and QF5.
**QF2 The start.** An exposure of the active session with a quick picture (QP1, its file present) and no photo has a framing
on the frame `quick width × height`: its stored values if a row exists, else **the start** = the composition its photo would
have right after arrival with no save: CS3's `apply_frame` for its binding's container presets (no container, or no active
preset → the default framing: kind normal, the default shape, named, `default_rect`), completed on the quick frame as P58's
`adopt_frame` completes it (`default_rect`, then `zoomed` with the shot's zoom and frame position). **One function gives the
start and arrival's result**, so they are equal by construction (CR16·C1(b)). Revision 0 while no row exists.
**QF3 Views.** Phone: `QuickRef` + `revision: i64`, `composition: PhoneComposition | null` (non-null while QF2 applies; the
same shape and frame as `PhoneImage.composition`); `PhoneImage` + `exposure_id: i64 | null` (its delivery's exposure). Mac:
`IncomingShot` + `framing: Option<{frame, values, revision}>` (same rule); `PhotoResponse` + `exposure_id: Option<i64>`.
**QF4 Saving.** Phone: `POST /exposures/<id>/composition {session_id, revision, values}`, `POST
/exposures/<id>/composition/reset {session_id, revision}` (action POSTs: RQ1–RQ3, SA1; SY2's answer `{revision, rev,
session}`). Mac: `exposure_composition_set(exposure_id, revision, values)`, `exposure_composition_reset(exposure_id,
revision)` → `{revision}`. Rules, in order:
- (a) the exposure belongs to the active session and has a quick picture **or** a held row, else `404 not_found`;
- (b) the values validate on the quick frame (`validate`), else `400 composition_invalid` (a reset uses the start);
- (c) **no photo yet:** `revision` = the held revision (0 without a row), else `409 composition_changed`; the values are
  stored with revision + 1; `SessionChanged`; `quick.framing_saved exposure=<id> revision=<n>`;
- (d) **the photo exists** (QF5 recorded `photo_id`): allowed iff `revision` = the held revision **and** the photo's
  composition revision = the row's `photo_revision`, else `409 composition_changed`; then the photo's framing is set by
  `CompositionService::set` (or `reset`) as a photo save is (origin user, history step, events); the row's revision + 1 and
  `photo_revision` = the photo's new revision; the answer's `revision` is the photo's.
**QF5 Carry-over.** At arrival, right after QP4's quick frame is adopted (and at a late match, LR1, for the photos already
filed): when a held row has revision ≥ 1 and no `photo_id`, the photo's composition := its values (origin user,
`frame_by_hand`, as a save), one line `quick.framing_carried exposure=<id> photo=<id>`; in every case (the exposure has a
quick picture) the row is written or updated with `photo_id` and `photo_revision` = the photo's composition revision after
this step. Nothing else of the arrival changes.
**QF6 Retention.** A held row is deleted by QP6's sweep with its exposure's quick picture (never came, 24 h), and in any case
24 h after `updated_at`; **not** when Capture One's preview drops the quick picture (QP6's first rule), so an editor still
open can save (QF4 (a), (d)). A retake makes a new exposure with its own start (QF2); the old row stays with the old
exposure until the sweep.
**QF7 The phone.** A waiting tile (dock, Preview strip; a shot, or an `incoming_quick` entry) whose `QuickRef` has a
`composition` opens the Reframe editor on the quick picture (the quick route's URL) at a tap; Done makes a pending action
`compose_quick {exposure_id, revision, values}` (Reset then Done: `compose_quick_reset {exposure_id, revision}`) with the
revision the editor opened with. Prediction (PL2 v9): an image with `exposure_id` = e in the view → that image's
composition := values (reset: `resetValues(frame, default_shape)`), its revision + 1; else the `QuickRef` with that
`exposure_id` → `composition` values := values, `revision` + 1; else refused `not_found`. Sent to QF4's exposure route
whatever the prediction aimed at; ends by PL5.
**QF8 The Mac.** A click on a waiting container (or the untemplated waiting tile) whose `IncomingShot.framing` is given
opens Compose with the exposure as its subject: the picture `quick_preview_path`, the frame and values of `framing`; each
save → `exposure_composition_set(e, revision, values)` (latest-wins per subject, as `useCompositionSaves`). When the
workspace's photos hold a photo with `exposure_id` = e, the editor's subject becomes that photo (the values kept) and saves
go to `composition_set`. The stand-in is never a photo of any list, count or number.
**Invariant QF.** A framing made on a quick picture, before or after its photo arrives, becomes that photo's framing unless
the photo's framing was changed after the arrival; the binding, placement and files are exactly as without it.

### SH — The shop's values at pick and their precedence (v9; book 09 amendment, 08A §7 (b), changelog D28; CR17·U1–U2)
**SH1 The pick.** `psm_integrations::item_pick::adopt(h, external_id)` = `ItemsService::adopt`, then
`AttributesService::read_integration_values(commerce, item)`; `item_pick::refresh(h, item_id)` = `read_integration_values`
(its type rule is `refresh`'s). The commands `item_adopt`, `item_refresh` call them and answer the item as today. A read
that fails (`RemoteRead::Failed` or an error) does not fail the pick. One line `item.shop_read item=<sku>
outcome=read|failed|not_linked ms=<n>` (+ ` reason=<error code>` when failed). Nothing is written to the shop.
**SH2 Precedence** (`apply_remote`, the only place a shop value meets a stored row; per active definition that takes a
value, `takes_no_default` excluded as today). With a **non-empty** shop value:

| Row | Stored row | Outcome |
|---|---|---|
| 1 | none | an `Integration` row with the shop's value |
| 2 | `Default` | replaced by the shop's value (`Integration`) |
| 3 | `Integration` | replaced when the content differs |
| 4 | `Human`, live | unchanged (a person's value wins) |
| 5 | not live (cleared) | unchanged |
| 6 | `Ai` `Accepted` | unchanged (a review decision is final, HW3) |
| 7 | `Ai` `Suggested`, prior none, `Default` or `Integration` | the row unchanged except `ai_prior` := `{value: <shop's, stored form>, valid, provenance: integration, review: none}` (the proposal's "before") |
| 8 | `Ai` `Suggested`, prior `Human` or `Ai` | unchanged |

With an **empty** shop value: rows 1–3 as today (the type's default, or the `Integration` row deleted when there is none);
rows 4–8 unchanged. (Before v9 rows 6–8 were all skipped, so row 7 never got the shop's value.)
**SH3** = PR2 v9 (below).
**SH4 Research's re-read.** At a run's start (every trigger), before its form and input snapshots, for an item with a shop
link and a configured shop: `read_integration_values` once; a failure starts the run on the local values. One line
`research.shop_read run=<id> outcome=read|failed|not_linked`. MC-A1's write then takes the shop's value as `ai_prior`.
**SH5 Barcode.** `search_local(q)` also matches an item whose barcode contains `q` (trimmed, case-insensitive). The Shopify
adapter's `item_find(q)` = exact SKU hits (today) ∪ **exact barcode hits** ∪ title hits, one entry per product: a
`VariantSearch` with `barcode:"<q escaped as search_query>"` sent after the SKU request; a variant is kept when one of its
`barcodes.nodes[].value` equals `q` after NFC (MC-11's rule); an error of that request → no barcode hits, the rest as
today. The dialog: §6 v9.
**Invariant SH.** A person's value and a review decision are never replaced by the shop; after a pick, a form read or a
research start whose read succeeded, every other field of a linked item holds the shop's value, and an open proposal shows
the shop's value as its "before".

### IR — The review page answers at the tap (v9; book 08A §7 (a); CR17·U3)
**IR1 Decisions.** Looks right / Use the suggestion (accept), Keep previous, Dismiss (an AI suggestion without a prior), a
conflict's Use suggestion and Keep previous, Accept all, and the AI popover's accept and clear in the steps. At the tap
each becomes a pending decision applied to the shown form: accept → the row's `ai_status` accepted; keep previous → the row
is its `ai_prior` (value, validity, provenance), no longer `Suggested`; dismiss / clear → `ai_status` cleared; Accept all →
accept on every `Suggested` row whose confidence is not low and that has no conflict, at the tap. Everything that reads the
form (the review list, the step tabs' counts, the fields, "Every AI suggestion on this item has been checked.", Next to
review) reads the shown form. The handlers return at once (no busy button).
**IR2 Work.** The decisions go to the backend in the order made, one at a time (`FormDialog`'s queue); the form is read
again **once, when the queue is empty**; a decision leaves `pending` when that read is applied.
**IR3 Refusal.** A rejected call drops that decision only (later decisions still go); the toast "<failure>: <message>" with
today's failure texts; the read as IR2.
**IR4 Moving on.** Next to review and closing never wait for the queue; queued calls still run.
**Invariant IR.** The review page shows the stored form with the person's unconfirmed decisions applied; a decision leaves
the screen only when stored or refused.

### WR — The writer's safeguard and instruction (v9; book 08C §6 and §7 amendments, changelog D28; CR17·U4)
**WR1 Words.** When the owner set no terms for the field and language (`damage_terms`, unchanged), the report check's terms
are: for each word of the field's label (as today: after "Condition.", alphabetic words of ≥ 4 letters, plural stripped)
the words of its group below in the report's language; a label word with no group is itself a term in English and none in
Swedish. Terms are stems, lowercase, matched as substrings of the lowercased report (as today).

| Label word | English | Swedish |
|---|---|---|
| dent | dent, ding, nick, knock, bump | buckl, intryck, slag, hack |
| chip | chip, nick, flake, notch | nagg, flis, hack, kantskad |
| stain | stain, spot, mark, blot | fläck, märk |
| discoloration, discolouration | discolor, discolour, colour change, color change, fading, faded, bleach | missfärg, blekt, blekn, färgförändr |
| scratch | scratch, scuff, scrape, mark | rep, skrap, märk |
| crack | crack, split, fissure | spric, spräck |
| water | water, moisture, ring | vatten, fukt, ring |
| veneer | veneer | fanér, faner |
| damage | damage | skad |
| stability, wobble | stabil, wobbl, loose, unstable | stadig, glapp, vingl, lös |
| missing | missing | saknas, fattas |
| part | part | del |
| upholstery | upholster, fabric, leather, cushion | klädsel, stoppning, tyg, läder, dyna |
| odor, odour | odor, odour, smell | lukt |
| mold, mould | mold, mould | mögel |
| function | function, working | funktion, fungerar |
| wear | wear, worn | slit |

(Every Swedish word of the earlier 17-entry table is in its group; "spricka" is covered by "spric".)
**WR2 Back to the writer, then a note.** A `Damage` hit sends the report back to the writer once with the other hits (WC5
"Regenerate once", unchanged: `run.rs` already rewrites on any hit); a hit left after the rewrite is a `missing_in_text`
candidate whose mode is the setting (WR3: `note` by default), never a question while the mode is `note`.
**WR3 Defaults that follow.** `SafeguardModes::default().missing_in_text` = `"note"`. `WriterSettings.defaults_version: u32`
(serde default 0; the current `WRITER_DEFAULTS_VERSION` = 1). `from_slot`: a slot whose `defaults_version` < 1 is upgraded
once, in memory, before use: `safeguard.missing_in_text` `"ask"` → `"note"`; an instruction whose `text` equals the
pre-v9 shipped text of its language (`INSTRUCTION_EN_V0` / `INSTRUCTION_SV_V0`, after trimming trailing whitespace) →
`text: None` (the shipped default, WR5); `defaults_version` = 1. The next save of the writer settings stores it. A slot
already at 1 is read as stored (an owner's later "ask" is kept). Reason: the owner never changed these settings, but any
save of the writer section stored the whole slot, including the old default.
**WR4 One question per thing.** `FilterInput` + `answered_keys` = the union of the `keys` (and `text_field`) of the item's
findings and questions in state `answered`. Rule 5a, after rule 5: a candidate whose mode is `ask` (every question, and a
finding of an `ask` type) whose keys or `text_field` meet `answered_keys` is not kept.
**WR5 The instruction.** The shipped English and Swedish instructions gain the paragraph of §6 v9 "Writer rules" (before the
paragraph "Follow the style of the examples…" / its Swedish counterpart), and that paragraph's example list loses "an
upholstery whose type is not given" (and its Swedish counterpart). An owner whose instruction is `None` gets them (§9,
unchanged); WR3 covers a stored copy of the old default.
**Invariant WR.** A condition the report states in usual, near or British words is never a finding; a missing one costs one
rewrite and at most a note; a field the owner answered about is never asked about again; the four company rules are in the
shipped instruction.

### TK — Arrow keys on a template card (v9; book 10G §13, changelog D28; CR17·U5; amends FP5 in effect)
**TK1.** On a template card (the Original or a set) whose crop is zoomed (zoom > 0, FP5's drag condition), with the card's
crop focused (a press or click on it focuses it; only that card reacts): ArrowLeft / Right / Up / Down move the crop in the
arrow's direction, as the session's re-framing (`useComposeKeys`: one screen pixel, Shift ten). In FP1's unit: `step% =
max(1, round(px × 100 / room_px))` on the axis's room in screen pixels (FP5's `room`; an axis with no room does not move),
`px` = 1 or 10; the position is clamped to 0–100 (whole %). The shown position follows each press at once; the save is made
when no arrow was pressed for `ZOOM_SAVE_MS` (300), through the same call as a drag's end (CR10 ZD: it carries the zoom
draft and cancels the slider's pending save); no save when the position equals the stored one. A key that moves nothing
(zoom 0, no focus) is not swallowed.

### v9 amendments of other contracts (2026-12-01, D28)
- **QP4 v9 (readers).** "What a photo shows" (adjusted → quick → embedded JPEG → thumbnail) also holds for the Mac's hover
  peek (`PhotoPeek`) and the search window's pinned photo (CR15·U1), and for Compose's picture (`composePreview`, CR16·U3).
  The Mac's window may read `<data>/quick`: the asset scope is one list, `asset_scope_dirs` (CR15·U1).
- **QP5 v9.** Its last two sentences are replaced by QF (framing before the photo row).
- **QP6 v9.** QF6 adds the held framings to the sweep.
- **SY2 v9.** `/capture` → `{capture_id, rev}` (SF2); the exposure routes of QF4 answer `{revision, rev, session}`.
- **SY3 (4) v9.** "…or the answer had no `session`" excludes the capture's answer: its state arrives with its `capture`
  message (SF6).
- **RQ3 v9.** `/capture` takes no turn (SF1, its own lock for repeats); every other action's turn ends at its stored
  outcome (SA1).
- **PL2 v9.** `capture` predicts with `action.shot` when given (SF3), else `view.current` (QP7 unchanged otherwise);
  `compose_quick`, `compose_quick_reset` (QF7). Cases appended to `prediction_cases.json`: 28 `capture_named_shot`
  (CR15), 29 `compose_quick`, 30 `compose_quick_reset` (CR16; 30 starts from 29's saved framing).
- **PL4 v9.** A capture is sent at once, outside the one-at-a-time order (SF6).
- **PL5 (b) v9.** A `shot_filled` refusal of a shot choice carried by a later pending capture shows no notice (SF6).
- **PR2 v9** (`property_rules::properties`, CR8). A `Suggested` row's property value is its `ai_prior`'s value when that
  prior is valid, else none; a cleared row none (unchanged). An unaccepted suggestion is still not a property; what it
  would replace is (book 09 amendment: "a set's conditions … see the shop's values").
- **CS5 v9.** The binding of a phone capture that named its shot is that shot (SF3); everything else of CS5 unchanged.

### QT — The quit always finishes (v10, 2026-12-01; book 11 "Updating to a new version" decision 1, changelog D29; CR18·U1)
**QT1 (bounds).** From the moment the quit begins, the clean stop gets `QUIT_CLEAN_MS` (4000) and the process ends no
later than `QUIT_HARD_MS` (6000), whatever is still running. (Today's slowest clean part, the helper's `quit_grace` of
3 s, fits inside the clean bound.)
**QT2 (`quit::run`).** In this order: (1) start the hard deadline: a detached thread that sleeps `hard` from the call,
then logs `app.quit forced after_ms=<n>` and calls `end_process`; (2) start every step at once, each on its own thread
(no step waits for another); (3) wait until every step has returned or `clean` has passed since the call, whichever is
first; (4) log `app.quit clean=<bool> ms=<n> left=<names>` (`left` = the steps not returned, in step order; `-` when
none) and return `QuitReport`. A step that panics counts as returned. The deadline is never cancelled: after a clean
stop the process normally ends long before it (QT3).
**QT3 (the desktop's quit).** The exit hook (`RunEvent::Exit`) does nothing before `quit::run` starts:
`quit::run(quit::app_steps(<the App's handles, resolved inside the step>, commands::phone::server()),
QuitBounds::default(), quit::end_process)`; then `psm_infra::logging::flush()`; then returns to Tauri. Steps: `"phone"` =
`PhoneServer::stop`; `"camera"` = `handles().camera_runtime.shutdown()` (unchanged: the helper gets `quit`, then is
killed after `quit_grace`). `end_process` = `logging::flush()`, then `libc::_exit(0)`.
**QT4 (a terminate signal).** `quit::on_terminate(f)` installs a SIGTERM handler once per process; the handler only wakes
a thread, which calls `f` (never work inside the handler). The desktop's `setup` passes `move || app_handle.exit(0)`, the
same path as ⌘Q, so the installer's polite ask (IN3) runs QT2.
**QT5 (what is left behind).** A step still running at the clean bound keeps running until the process ends; nothing
waits for it. The helper, if still there, sees the end of its stdin when the app is gone (HE1). An end at any point is
safe by H4 (as after a crash: the next start resumes).

### HE — The helper ends with the app (v10; book 11 decision 1; CR18·U2)
**HE1.** One reader reads the helper's stdin, the credentials line included (no second reader, never `std::cin` mixed with
the raw descriptor). Each line is queued in order; at the end of stdin it queues `quit` (as today) and, `HELPER_EOF_EXIT_MS`
(2000) later, ends the process (`_exit(0)`) if it is still there. The orderly quit (the loop sees `quit`, stops live view,
releases the SDK) runs first and normally ends the process well before.
**HE2.** `camera-sidecar version`'s `crlab.version` line gains `"build":"<CRLAB_BUILD_ID>"` (the value `build.sh` configured,
as `sdk.init`'s `build`), in the stub and the SDK build.

### LO — Leftovers ended at start (v10; book 11 decision 2; CR18·U2; M39 as read below)
**LO1 (which).** Once per `CameraRuntime`, before its first helper spawn: one process listing (`ps -axww -o
pid=,ppid=,args=`); a process is a leftover when its argument line begins with `<data root>/camera/sony/` (the root
exactly as `AppPaths.root` spells it, then `/camera/sony/`), followed by one path segment (any version folder, `.old-…`
included), then `/camera-sidecar`, then the end of the line or a space; and its pid is not this process's. (The parent
is not looked at: this runtime has started no helper yet, and the data root alone separates apps and tests; the suite's
leftovers are children of the test process.)
**LO2 (how).** Each leftover: SIGTERM; still alive 1 s later → SIGKILL; still alive 1 s after that → `camera.leftover
stuck pid=<pid>` and the start goes on. Otherwise `camera.leftover ended pid=<pid> signal=<term|kill>`. No line when there
is none.
**LO3 (never).** No other process is ever signalled: not by name, not a helper under another data folder (a sibling folder
whose name begins with ours included), not the copy inside an app bundle, not Capture One, not any other app.
**M39 read with D29.** M39's "no other process is ever killed" stands. A helper of an earlier run of this app, on this data
folder, is ours (MC-31: one sidecar per app process; D29 decision 2 orders it ended); the installer (IN) ends only
Session Manager and our helper. One data folder serves one app at a time (§8 v10).

### IN — The installer step (v10; book 11 decision 3; CR18·U3)
In `Install Session Manager.command` (zsh), beside `Session Manager.app` in the unpacked zip. `$APPS` = `PSM_INSTALL_APPS_DIR`,
`$DATA` = `PSM_INSTALL_DATA_DIR`, `$ID` = `PSM_INSTALL_BUNDLE_ID` (§4.19 defaults). Texts in §6 v10.
**IN1 (check).** The new app = `<script folder>/Session Manager.app`; missing → stop. Its `CFBundleIdentifier` ≠ `$ID` →
stop. A stop changes nothing.
**IN2 (find the running app).** The pids whose argument line begins with `$APPS/Session Manager.app/Contents/MacOS/`, plus
the pid `lsappinfo info -only pid -app "$ID"` names (an app with this bundle id run from elsewhere).
**IN3 (ask, then end).** Only after IN5's copy is complete: SIGTERM to each (the app quits as with ⌘Q, QT4; an app from
before CR18 ends at once, safe by H4); wait up to `PSM_INSTALL_QUIT_WAIT_S` (10) for all to be gone; any still there →
SIGKILL, wait up to 2 s; any still there → stop (remove the copy; the old app stays).
**IN4 (our helper).** Then the processes whose argument line begins with `$DATA/camera/sony/` and whose program is
`…/camera-sidecar` (LO1's rule on `$DATA`): SIGTERM, 1 s, SIGKILL. Nothing else is ever signalled. `$DATA` is only read.
**IN5 (copy beside, then swap).** First `ditto` the new app to `$APPS/.Session Manager.app.installing-<pid>` and remove
`com.apple.quarantine` from it recursively; a failure → remove the partial copy, stop. After IN3–IN4: move the old app (if
any) to `$APPS/.Session Manager.app.previous-<pid>`, move the copy to `$APPS/Session Manager.app`; if that move fails,
move the previous one back and stop; then remove the previous one. At no moment is the old app gone before the new copy
is complete.
**IN6 (open).** `$PSM_INSTALL_OPEN_CMD "$APPS/Session Manager.app"` (default `open`), once.
**IN7 (say it).** One plain line per thing done (§6 v10), ending with "Done. You can close this window."
**IN8 (outcome).** Exit 0 after IN6; ≠ 0 after a stop, whose last line is "Nothing was changed." (or, for the swap,
"The previous version was kept.").

### RS — The release command (v10; book 11 decisions 3–4; CR18·U3)
**RS1.** `tools/release/release.sh --sdk <root> [--out <zip>]`: the SDK folder must exist (else stop, "SDK folder not
found: <path>"); five steps, each printed as `step <k>/5 <what>: <command>` (§6 v10) before it runs; a failing step stops
the script with no zip written.
**RS2 (signing).** The identity = `PSM_SIGNING_IDENTITY` or `Session Manager Local Signing`. Present in `security
find-identity -v -p codesigning` → the app build gets `--config '{"bundle":{"macOS":{"signingIdentity":"<name>"}}}'`
(`tauri.conf.json` keeps `"-"`); absent → the build stays ad hoc and the script prints §6 v10's warning first.
**RS3 (checks).** Step 3: `codesign --verify --deep --strict` on the built app, and `codesign -dv --verbose=2` shows
`Authority=<name>` when RS2 chose the identity (`Signature=adhoc` otherwise), else stop. Step 4: the bundled helper's
`version` `build` equals `git rev-parse --short=12 HEAD` (no `-dirty`), else stop.
*Corrected 2026-12-01 (v11, planner; CR18 backlog note 1, review r1 R1-B1): the text said `codesign -dv`, which prints
no `Authority=` line; `tools/release/release.sh` already reads `-dv --verbose=2` (CR18 fix r2).*
**RS4 (pack).** Step 5: a zip whose top level holds exactly `Session Manager.app/` and `Install Session Manager.command`
(mode 755, from `tools/release/install_session_manager.command`); an existing zip at `--out` is first renamed
`<stem> (previous).zip` (replacing an older one of that name). `--dry-run` prints "Dry run: nothing is built, signed or
written." and the five step lines (and the warning when it applies), checks RS1's folder, and runs nothing else.
`--package <app> --out <zip>` runs step 5 only, on that app. The last line of a real run: "Release ready: <zip> (build
<id>, signed by <name>|ad hoc, <size>)".

### SG — One local signature (v10; book 11 decision 4; CR18·U3)
**SG1 (made once).** `tools/release/make_signing_identity.sh` without `--run` prints what it will do and changes nothing.
With `--run`, on the build Mac, once: if the identity exists (`security find-identity -v -p codesigning`) it says so and
stops; else it makes a self-signed code-signing certificate and key with `/usr/bin/openssl` (LibreSSL: its PKCS#12 imports
into the keychain; CN = the identity's name, extended key usage `codeSigning`, 10 years), imports them into the login
keychain with `security import … -T /usr/bin/codesign`, trusts the certificate for code signing (`security add-trusted-cert
-r trustRoot -p codeSign`, which shows macOS's password dialog), signs a temporary copy of `/usr/bin/true` once with it (so
macOS's "codesign wants to use the key" question, answered "Always Allow", comes now and not inside a background build),
checks `find-identity` lists it, removes its temporary files, and ends with "Signing identity ready: <name>". No personal
name, path or password is in the repo; nothing is written but the keychain.
**SG2 (why it stops the questions).** An ad hoc signature's designated requirement is its code hash, new with every build;
the keychain's saved keys list the requirement of the app that may read them, so each build is a stranger. A certificate
signature's requirement is `identifier "com.loorenz.sessionmanager" and certificate leaf = H"<certificate hash>"`, the
same for every build signed by that certificate. The first such build asks once per saved key ("Always Allow" adds it);
later builds ask nothing. The work Mac needs neither the certificate nor its trust (the installer removes the download
mark, so Gatekeeper does not judge the app). Re-making the certificate brings the questions back once. The same identity
is expected to keep macOS's Local Network permission and the Capture One Automation permission across versions (the
try-out confirms).
**SG3 (fallback).** Without the identity a release is still made, ad hoc, with the warning (RS2): nothing breaks, the
keychain asks as before.

### FH — The tap's focus is held until the shutter (v11, 2026-12-01; book 10J LV-D25 (2), changelog D30; CR19·U1–U2; amends SF4)
**FH1 Start (helper).** A focus job with `af=1` whose AF verdict is `focused` leaves S1 **locked** (today's `autofocus`
unlocks it in every case) and starts the hold `{cmd_id, since = now}`; the helper emits `focus.result` (unchanged) and
then `focus.hold {"state":"started","cmd_id"}`. Any other verdict (`not_focused`, no report within the 3 000 ms wait, a
cancelled wait) → S1 unlocked at once, as today, and no hold. An S1 lock the SDK refuses (an error) → no hold. There is
at most one hold.
**FH2 Ends.** Each end writes S1 Unlocked **exactly once** and emits `focus.hold {"state":"ended","cmd_id","reason",
"held_ms"}`:

| What happens | `reason` |
|---|---|
| the shutter (FH3) | `shutter` |
| a new focus job (a tap, or the clear: a focus job with `af=0`), before its point is set | `new_focus` |
| `now − since ≥ kFocusHoldMs` (10 000), checked at every tick of the focus thread (≤ 25 ms) | `timeout` |
| the live runner stops (every path: session closed, transport switch, quit, the end of stdin through `quit`) | `live_stopped` |
| an AF-status notification `unlocked` (1) while held: the camera let go | `camera_unlocked` |
| an exposure notification matched to no pending capture while held: the camera's own shutter | `exposure` |

No SDK call is made inside an SDK callback: a callback only marks the end; the unlock is written at the next tick (or by
the capture that holds `ActionLock`). Every S1 write of the hold happens under `ActionLock`; a capture that took the lock
while the hold was live owns it until FH3 ends it. A helper ended by CR18's forced end (HE1) ends its SDK connection with
the process; the camera drops a remote half-press with the connection (expected; the try-out confirms, nothing else can
run then).
**FH3 The shutter on a held focus.** A capture (whatever its `af`) while held: no S1 lock and no AF wait; the press
(Release down, 35 ms, up) under the held S1; then the exposure is awaited until `kRetryAfAfterMs` (1 500) after the
release (ending early at the exposure); then S1 Unlocked, the hold ended `reason=shutter`; then NR2 when no exposure came.
**FH4 The app (amends SF4).** `DirectCameraAdapter`'s focus memory holds `held: Option<{focus id, since}>` (`since` = the
App's clock): set at `focus.hold started` whose `cmd_id` is the newest focus request; forgotten at `focus.hold ended` for
it, at any new focus request (a tap, the clear), at `liveview.stopped`, `session.closed` or `session.lost`, and when a
capture is sent with `af=0` (a hold is used once). A capture sends `af=0` iff `held` is set and `now − since ≤
FOCUS_FRESH_MS` (10 000: a guard against a lost end line), else `af=1`. `focus.result focused` alone no longer gives
`af=0`. The line keeps its form: `capture.request capture=<id> af=<0|1> focus_age_ms=<now − since, or ->`. One line per
hold event: `focus.hold state=<started|ended> focus=<id>[ reason=<r>]`. Every capture through the adapter follows it: the
phone's, the Mac's "Take photo", any `CameraService::capture`. The camera body's own shutter is the camera's; it ends the
hold in the helper (FH2 `exposure`).
**Invariant FH.** After a tap-to-focus that found focus, the camera keeps that focus until one of FH2's ends; a shutter
in that time fires without focusing again; the app never sends a capture without focusing unless the helper reported a
hold that has not ended or been used.

### NR — No photo lost (v11; book 10J LV-D25 (1), changelog D30; CR19·U1–U2)
**NR1 Which path (helper, stdin `capture`).** (i) a hold is live → FH3; (ii) `af=0` and no hold (the hold ended while the
command was on its way) → the focusing path, `capture.af` with `"reason":"no_hold"`; (iii) `af=1` → the focusing path
(today's: S1 lock, the AF verdict wait ≤ 3 000 ms, the press, S1 unlock 1 000 ms after the release).
**NR2 Pressed again once.** A capture pressed without focusing (FH3) whose exposure is not reported within
`kRetryAfAfterMs` of its release → `capture.retry_af {"capture_id","skipped","waited_ms"}` and the focusing path once,
with the **same** capture id: S1 lock, the AF wait; then, if the first press's exposure was reported meanwhile → no press,
S1 unlock, `"skipped":true`; else the press and S1 unlock 1 000 ms after its release (`"skipped":false`). Never more than
two presses per capture.
**NR3 The bound.** A focusing press (NR1 (ii), (iii), or NR2's) whose exposure is not reported within `kExposeWaitMs`
(1 500) of its release → `capture.not_exposed {"capture_id","retried","waited_ms"}`, and the capture's pending entry is
dropped (no later notification is ever associated with it). The command loop finishes a capture (its exposure or
`not_exposed`) before the next command: a second shutter waits for the first's exposure (≈ 0.2–0.5 s; ≤ ≈ 6 s with a
retry and a failed focus).
**NR4 Association.** The latest-release rule is unchanged (`camera_connection.cpp` `OnWarning`). A retried capture keeps
its one pending entry (its release time moved to the second press), so the first notification after either press names
the capture (`latest_release_provisional`, as today). Then, within `kRetryTailMs` (3 000) of a **retried** capture's
exposure, one further notification with no pending capture → `capture.exposed {"capture_id": <that id>, "association":
"retry_second"}` (both presses fired); after that, or later, the camera-initiated `none` as today.
**NR5 The app.** `capture.retry_af` → log `capture.retry_af capture=<id> skipped=<0|1>`; nothing is sent. `capture.not_exposed`
→ the hub's `LiveEvent::Capture { state: Failed }` (the phone's `capture` message `failed`, PH5), `CaptureSink::
capture_not_taken(&CaptureId)` (`LedgerService` emits `AppEvent::CaptureNotTaken {capture_id}`; **every delegating
`CaptureSink` forwards it**, `camera/runtime.rs`), log `capture.not_taken capture=<id> retried=<0|1>`. No exposure row, no
binding, no advance.
**NR6 A second exposure of one capture (Mac).** `CurrentShots` remembers every app exposure it binds (named or not):
capture id → (session, binding), for `NAMED_SHOT_MS`, at most `NAMED_SHOT_COUNT` (the oldest goes), forgotten by `clear`.
An exposure whose capture id and session match a remembered one gets **the same binding** and does **not** advance; log
`current_shot.repeat capture=<id> exposure=<id> container=<c|none>`; its photo goes where CS3 puts a later photo of one
binding (Condition). SF3's named-shot record is still used once; this memory is separate.
**Invariant NR.** A press that did not fire is pressed again with focusing at most once; every capture ends with an
exposure or a `not_exposed` report within its bound; one capture never takes two shots.

### AX — The shot moves on when the camera fired (v11; book 10J LV-D25 (3), changelog D30; CR19·U2–U3; amends QP7, PL5 (d) in effect)
**AX1 The Mac.** Unchanged rule, stated: the Mac's current shot moves only at an exposure's binding (CS5) or at the
person's choice (CS7); a capture accepted (`POST /capture`, `camera_capture`) and a `not_exposed` report move nothing. At
`capture_not_taken` (any capture: the phone's or the Mac's) the Mac shows the toast "The camera did not take the picture"
(§6 v11). A not-taken capture never had an exposure, so the Mac has no waiting tile or quick picture for it (QP3).
**AX2 The phone before the report.** `shownOf` folds a pending `capture` with `predict` (QP7, unchanged) only once its
`exposed` report came (`answered_rev !== null`); before that with `taking(view, action)`: the named shot `c` (SF6), when
it is among the shots and has no photo, gets `taking: true` and `quick` = QP7's local picture (the phone's own frame when
live is shown and drawn within `QUICK_LOCAL_MS`, else none); in Free, or for a named shot not among the shots or holding a
photo, one more waiting tile as QP7 (Condition's end templated, Main's end untemplated); `current` is unchanged. `taken`
ignores `taking`; `isWaiting` = no photo and (`incoming` or `taking`). `predict`, `prediction_cases.json` and PL3 are
unchanged (the Mac's rule is unchanged).
**AX3 The ends.** (a) `exposed` with `rev` → as QP7 (a): `predict` now applies, the shot moves on at once; (b) `failed` →
it leaves (with what was stacked on it, PL5 (b)), the notice "The camera did not take the picture" (§6 v11), one read;
(c) PL5 (d)'s bound (8 000 ms from the first send) with no report → it leaves, the same notice, one read.
**AX4 A press while one is taking** names the shot shown as current (the same shot) and is sent at once (SF6); if both
fire, the second photo of that shot goes to Condition (CS3).
**Invariant AX.** On the phone and the Mac, a shot is shown as taken, and the current shot moves on, only after the
camera reported the exposure; a capture with no exposure in its bound leaves the shot current, says so, and leaves no
waiting tile.

### NC — Number conditions (v11; book 10G §14, changelog D30; CR19·U4; amends PR1, PR3, PR4, PR6, RE1, RE3)
**NC1 Tests.** `TestKind` gains `GreaterThan` (`"greater_than"`) and `LessThan` (`"less_than"`); `ALL` has 9.
**NC2 `fits`.** `integer`, `decimal`, `rating`, `dimension`, `weight`: `is`, `greater_than`, `less_than`, `at_least`,
`at_most`, `between`, `any_of`. `choice`, `text`: `any_of` and the six number tests. Every other kind unchanged (PR1 v7).
**NC3 Complete (PR4).** The number tests need canonical decimals (`between` 2, the others 1); measurements need a unit as
today; on `choice`/`text` there is no unit. The service (`condition_of`, RE1) passes a number test's values through
`number_text` on every kind (one `,` = the decimal sign); a value that does not parse → "not a number".
**NC4 Holding (PR3).** `greater_than` v > n, `less_than` v < n (exact rationals, as PR3). On `choice`/`text` the value must
be a JSON string whose `number_text` parses; its number is compared; anything else (no value, empty, not a number, not a
string) holds nothing. `any_of` on `choice`/`text` is unchanged (`name_key`).
**NC5 Numeric fields (what the editor offers; never what holds).** `numeric_keys(item_type)` = the `rule_fields` keys, in
their order, whose field is: a number kind; or a `choice` with non-empty `choices`, every one parsing with `number_text`;
or a `text` field, or a `choice` without choices, whose `saved_attribute_values(item_type, key)` is non-empty and every
value is a JSON string parsing with `number_text`. `RuleFieldDto.numeric` = membership.
**NC6 The editor (RE3).** `testsOf(kind, numeric)`: number kinds → `is, greater_than, less_than, at_least, at_most,
between, any_of` (a new condition starts with `is`, as today); `choice`/`text` with `numeric` → `any_of, is,
greater_than, less_than, at_least, at_most, between` (starts with `any_of`, as today); otherwise `any_of`. The
condition's own stored test is always in the list (a field that stopped being numeric still shows it). Labels §6 v11.
A number test's value on a `choice`/`text` field is a typed number (the number input of number kinds).
**NC7 Text (PR6).** `greater_than` "L is greater than n", `less_than` "L is less than n" (measurements: the unit after n,
as PR6); `is`/`at_least`/`at_most`/`between` on `choice`/`text` read as on number kinds ("Quantity is 2").
**NC8 Storage and older builds.** `template_rule_conditions` gains `test_exact TEXT` (NULL = `test` is exact), added by
`ensure_template_rule_tables` (`has_column` + `ALTER TABLE … ADD COLUMN`, idempotent). Write: `greater_than` → `test =
'at_least'`, `test_exact = 'greater_than'`; `less_than` → `'at_most'` / `'less_than'`; every other test → `test` = its
name, `test_exact` NULL. Read: `test_exact` when present and known, else `test`. So `test` only ever holds CR17's seven
names, and an older build (the CR17 zip) reads every row without an error: there `greater_than` acts as at least and
`less_than` as at most (the bound itself also matches), and a number test on a `choice`/`text` field is incomplete (its
set matches no item); the set, its shots and orders are kept. Editing that set's conditions in an older build rewrites
them without `test_exact`.
**Invariant NC.** A condition compares numbers only as numbers; a value that is not a number never matches a number
test; narrowest-wins counting (PR5) is unchanged; every stored condition is readable by this build and by the CR17
build.

### v11 amendments of other contracts (2026-12-01, D30)
- **SF4** is replaced by FH4 (the hold, not a remembered success, decides `af`); its log line keeps its form.
- **SF6** gains AX2: the capture still names the shot shown as current, which now stays current until the report.
- **QP7**: its prediction applies from the `exposed` report (AX2); before it the shot is `taking`; its (b) notice is
  §6 v11's; its (c) (PL5 (d)) now shows the same notice for a capture.
- **PL5 (d)** for a `capture`: the notice of §6 v11 (other actions: none, as before).
- **PR1, PR3, PR4, PR6, RE1, RE3**: NC2, NC4, NC3, NC7, NC3, NC6 respectively; PR5 and Invariant PR unchanged.

### FR — A framing always fits its photo's frame (v12, 2026-12-06; book 10G §15 last paragraph, changelog D31; CR20·U1; amends QF4 (d), QF5)
**FR1 The rule.** A stored composition with a known frame always passes `validate(values, its frame)`. Where a write would
leave it failing, the rect is replaced by `refit_rect(values, frame)` (`mechanisms/composition.rs`: unchanged when valid;
else the locked ratio re-applied about the centre, shrunk until valid, the default rect as the last resort). Kind, shape,
orientation, turns, flip, straighten and origin are kept; only the rect changes.
**FR2 Frame changes** (`adopt_frame_tx`): every branch that writes `frame_w`/`frame_h` writes a rect valid on that frame —
the first frame (`first_rect`, then the pending zoom), a camera frame replaced by Capture One's (P58, as today), and **a
compatible master replacing the frame's size** (new: today it keeps the fractions). A frame that only confirms the size
changes nothing.
**FR3 Values carried across frames.** QF5's carry fits the held values to the photo's stored frame before it saves them
(when the photo has no frame yet it carries as today and FR2 fits at the first frame); QF4 (d) fits the values (validated on
the quick frame by QF4 (b)) to the photo's frame before `set_at_revision` (a reset uses the photo's own frame, as today).
`composition.refit` is logged when a rect changed.
**FR4 Repair at start.** At every App build, after `backfill_compositions`: each composition with state `ok`, a known frame
and values failing `validate` on it gets `rect := refit_rect(values, frame)` — the rect columns only (no revision, origin,
history step or session change, so nothing becomes "changed" or renders again because of it). `composition.repaired
count=<n>` when n ≥ 1.
**Invariant FR.** No stored composition with a known frame fails `validate` on it after a frame adoption, a carry, a
quick-picture save or the start; a rect that was valid is never moved by FR.

### OP — A set's own photo, name and description for a type shot (v12; book 10G §15 (1), (2), changelog D31; CR20·U2; amends ET1, ET2 step 4, RE1, RE4)
**OP1 Storage** (additive, `ensure_template_rule_tables`, `has_column` + `ALTER`): `template_rule_changes.example_file`,
`.name`, `.description` (TEXT, NULL = follows the Original). `ShotChange` carries them. ET1's "only differences": a row
stays while `left_out` or any framing field **or any of the three** is set; a left-out row keeps them (Bring back
restores them).
**OP2 The effective template** (`entry_container`, the one place): a type container takes the change's `example_file`
(and `example_path` as presented in the template's folder), `name` and `description` when set, else the Original's. Every
reader of a session's template (phone view `example` / `example_version` and the example route; the Mac's template view,
Template window and grid; the comparison) therefore shows the set's.
**OP3 Writes** (`TemplateRulesService`, one transaction, each returns the template's `RuleView`s): `rule_type_example_set
(rule, container, source)` copies the file (`copy_example`, a new name per copy) and stores it, removing the set's previous
copy; `rule_type_example_reset` clears it and removes the copy ("Use the Original's photo"); `rule_type_label_set` stores
trimmed name and description (blank → NULL; RE1's length limits). `rule_shot_set` keeps the three stored values. The view:
`RuleShotView.own_example`, `own_name`, `own_description`; `mark` = `changed` when the row stores any field (the three
included).
**OP4 Files.** A set's copy is removed when it is reset or replaced, when the set is deleted (with its added shots' files,
as today), and when the type container is removed from the Original (ET4's transaction; the file after commit). Deleting
the template removes its folder (as today).
**OP5 The editor** (RE4 v12, §6 v12): on a type card in an open set the picture is the Replace button ("Replace photo,
<title>"); the name input (placeholder = the Original's name, value = `own_name ?? ""`, blur / Enter saves, Escape
restores) and the description button (placeholder = the Original's) write OP3; "Use the Original's photo" shows when
`own_example`; the mark "Changed" as RE4. The add tile in a set reads "Add shot to <set display name>".
**Invariant OP.** A set's own photo, name or description shows exactly where that set's effective template is read and
nowhere else; no path that drops a set's own photo leaves its copy on disk.

### IA — Instant actions, one standard (v12; book 11 "Instant actions, one standard" decisions 1–6, 06 amendment 2026-12-06, changelog D31; CR21–CR22; folds in PL and IR)
The rules below come before every row that relies on them; a predictor depends on IA6–IA7 and IA11.
**IA1 Subjects and lanes.** Every instant action belongs to one subject: `session:<id>` (an open session's photos, their
framing, its arranged mark, its undo/redo; a move or copy goes on the source session's subject), `template:<id>` (the
template editor, the Original and its sets), `form:<item id>` (the AI review page). Each subject has **one lane**: its
actions are sent in the order made, **one at a time** (the next when the one before is answered or has left pending).
Lanes of different subjects do not wait for each other. The phone keeps one lane (its active session) and its separate
capture lane (SF6); the Mac has a lane per subject in use and no capture lane (its "Take photo" is not an instant action,
IA10).
**IA2 What is shown.** Per subject: `stored` (the last stored view applied, with its `rev` where the subject has
revisions), `pending` (`{request_id, action, sent, answered_rev | null}` in the order made) and `shown = fold(stored,
pending, predict)` — each pending action predicted on the result of the ones before it, an action the prediction refuses
skipped. **Every reader of the subject reads `shown`.** The person never waits: an action returns at once.
**IA3 Request ids, end to end.** An action's id is `<page>-<n>` (PL4's form: `page` drawn at load, `n` from 1). The Mac's
instant commands take `request_id: Option<String>` (1–64 of `[A-Za-z0-9_-]`, else `invalid_value`, nothing done; none →
done each time). **One memory of outcomes in core** (`RequestMemory`, moved from the phone's `requests.rs`; RQ2's limits),
keyed by origin: `Phone(pairing)` and `Mac` never share an entry. A remembered id answers its first outcome (a refusal
too) with the revision read now, and does nothing again. The phone's wire (RQ1–RQ5: header, answers, log) is unchanged;
its turns and capture locks stay in `requests.rs`. Every Mac instant command goes through `psm_integrations::instant`.
**IA4 Revisions.** **One counter in core** (`Revisions`, moved from the phone's `Feed.rev`; SY1's seed `max(1, now_ms) ×
1000`). The event hub bumps it before calling its observers, for `SessionChanged`, `PhotoAdded`, `PhotoChanged` (their
session) and `ActiveSessionChanged` (the new active session); `of(session)` = the value of that session's last change (the
seed for none). The phone's `rev` is this counter (its `session` messages carry `of(active)`); it stays monotonic, so SY3
holds unchanged. A Mac instant command on a session answers `rev = of(session)` read after the action (events are
synchronous, so it counts what the action announced); `session_get` and the template view answer `rev` read **before**
they build (SY1's reading rule). Subjects `template:` and `form:` have no revision: their answers carry their stored part
(IA5 (a)).
**IA5 Ends** (per action):
- (a) **answered** — *by revision* (`session:`): `answered_rev = rev`; the action stays shown until every stored part it
  folds over (the session view and the template view) is at `rev ≥ answered_rev`, then leaves. *By answer* (`template:`,
  `form:`): the answer's view (template / rules) or row (the decided field) becomes the stored part and the action leaves
  at once; later pending actions stay applied on top;
- (b) **refused** — it leaves, with every later action of its lane that the prediction now refuses on what remains
  (unsent ones are never sent); actions that still predict stay. A short reason: the Mac's `refusalText` (`toast.error`),
  the editor's alert, the review page's IR3 toast, the phone's notice (PL5 (b)). One read of the subject (session: one
  `RevisionedRead` want; template/form: one read of the view, as today);
- (c) **phone only** — PL5 (c) resend, (d) the 8 s bound, (e) a new `boot`: unchanged. The Mac has no network between
  its window and its commands: no resend and no bound.
**IA6 One set of rules for the shown result** (decision 2). The arrangement rules live once, in `apps/desktop/src/lib/
instant/arrangement.ts`, moved from the phone (`taken`, `nextUntaken`, `settleCurrent`, `applyDrop`, the choose / retake /
move / classify / delete branches; PL2's table is their contract). The phone's `predict` and the Mac's `predictWorkspace`
both call them; the Mac's adapter builds the arrangement from the session view (classification, position) and the
template view (slots), and writes back photo classification and positions (P7: slotted Main photos by final number, then
the extras; Condition 1…n), the template view's slots and `next_shot`. Each app's prediction is kept equal to the Mac's
services by a case file recorded from Rust: the phone's `prediction_cases.json` (PL3, unchanged) and the Mac's
`mac_prediction_cases.json` (`cr21_mac_prediction_cases.rs`, `PSM_WRITE_CASES=1` writes; 12 cases in CR21, 18 after
CR22; vitest compares the fields the prediction owns). A rule changed on the Mac changes a file, so the suite fails until
it is rewritten, and the rewritten file fails the prediction until it follows.
**IA7 One classify rule** (decision 2; the phone's route and the Mac's `photos_classify` reach the same core function;
`delete` is `ReviewService::delete` on both, as today):

| The photo is | → Main | → Condition |
|---|---|---|
| unreviewed | Main's end, no slot | Condition's end |
| in a shot (Main with a slot) | the extras' end; the shot empties and becomes the current shot (active session) | Condition's end; the shot empties and becomes the current shot (active session) |
| an extra | unchanged | Condition's end |
| in Condition | the extras' end | unchanged |

One history step labelled by `label_classify`; one mirror-tag job. Before v12 the Mac's path left the current shot and
did nothing for "a shot's photo → Main"; the phone's refused unreviewed photos and labelled the step "Move image". The
Mac never sends "→ Main" for a photo in Main (A on a Main photo only opens the next one), so no Mac screen changes by it.
**IA8 Told once, read once** (decision 4). The Tauri bridge emits `session_rev {session_id, rev}` at each bump.
`lib/instant/changes.ts` listens once and keeps each session's highest `rev`. A view reads through `RevisionedRead` (the
phone's SY3 rules, moved from `sync.ts`): a signal with `rev ≤ shown` starts nothing; else `wanted = max(wanted, rev)`
and a read starts iff none is in flight; when a read returns, one more iff `wanted > shown`; an action's answer offers
its `rev`. Per-session views (the workspace, its template view, the remote item, the header's session row) take their
session's signals only; lists (Sessions page, side panel, review queue, publish state, research pill, visit bar) use the
highest `rev` of any session, and count a `research_changed` or `publish_progress` event as wanted (their own progress,
IA10). No view re-reads on `session_changed`, `photo_added`, `photo_changed` or `history_changed` any more (those events
stay emitted for their other listeners: arrival toasts, the new capture becoming active). **View cache** (CR22): the last
stored views of up to eight sessions (session view and template view with their `rev`) stay in memory; opening or
switching to one shows it at once and reads only if `changes.ts` holds a higher `rev` for it.
**IA9 Measured** (decision 5). Every Mac instant command logs one line when it ends: `action.done kind=<command>
subject=<subject> request=<id>|- ms=<integer> outcome=ok|refused:<code>[ repeat=true]` (`ms` from the handler's start).
The phone's actions keep `phone.request … ms=` (RQ5, SY6).
**IA10 Not made instant** (decision 6): publishing and its steps; export; research runs and their progress; the camera's
capture (the phone keeps AX's `taking` until the exposure; the Mac's "Take photo"); Capture One's own work (session
switch, tags, renders, masters); the shop's reads and writes (SH1's read at pick, card 1 of handoff r12); AI calls;
deleting a session (A17's confirmation); Settings saves other than the template editor. They keep showing their real
progress.
**IA11 Undo and redo in a lane.** Undo and redo are actions of the session's lane (`history_undo` / `history_redo` with an
id, answered by revision). The lane keeps, per subject, the record of its own actions with what each changed (the photo's
place before and after, from the shown view at the tap). Shown result: undo restores the newest own action not yet undone
(its photo back to its place before, and active, 06); redo re-applies the newest undone. An undo of an action still unsent
removes it unsent (nothing is sent for either); of a sent one, the undo is sent after it. With no own action to undo (the
history's top came from elsewhere) the undo is sent unpredicted and shows at its answer's revision. The Mac's prediction of
undo/redo is held to the Mac's history by the parity cases `undo_classify_condition_from_shot` and `redo_after_undo`.
**IA12 The newest save wins.** For framing saves of one photo (or quick picture) and preset saves of one template card: a
newer save replaces an **unsent** older one in the lane (the one in flight stays); the shown value is the newest.
(`useCompositionSaves` and `useZoomDraft` already behave so; IA12 keeps it on the lane.)
**Invariant IA.** What each app shows is the Mac's last stored view with the person's unconfirmed actions applied by the
Mac's rules; an action leaves the screen only when the stored view includes it, the Mac refuses it (with a reason), or (the
phone only) its bound passes; while remembered, a request id is acted on at most once; a change is announced once and
each view reads at most once more per burst of changes.

### v12 notes on other contracts (2026-12-06, D31)
- **PL (folded into IA).** What stays: PL1's state as IA2 for the phone's one subject (`mac`, `pending`, `view`), PL2's
  table as the contract of IA6's moved rules, PL3's parity file unchanged, PL4's id form and one-at-a-time sending (IA1,
  IA3), PL5 (a)–(b) as IA5 (a)–(b), PL5 (c)–(e) phone-only (IA5 (c)), PL6 unchanged. What changes: the code of PL1/PL2/PL4/
  PL5 lives in `lib/instant/` (CR21 the rules and fold, CR22 the send loop), with no change in what the phone does.
- **RQ.** RQ2's memory moves to core (IA3), keyed by origin; RQ1, RQ3–RQ5 unchanged.
- **SY1.** The counter moves to core (IA4) and also moves on changes of sessions that are not active (no message is sent
  for them); its seed, monotony and reading rule are unchanged.
- **IR (folded into IA).** What stays: IR1 (decisions and `predictForm`), IR3's text, IR4. What changes (CR22·U5): IR2's
  queue and "read once when the queue is empty" are retired; decisions go on the lane `form:<item>` and settle by their
  answers (IA5 (a)); a refusal drops that decision with the decisions the prediction now refuses (IA5 (b)).
- **QF4 (d), QF5.** FR3 (the values fitted to the photo's frame).
- **ET1, ET2 step 4, RE1, RE4.** OP1–OP5: a type shot in a set may carry its own example, name and description; RE4's "its
  name, description and photo are the type's (no name input, no Replace)" is replaced by OP5; RE1's limits apply to OP3.
- **SH1.** Unchanged by default: a picked shop product's values are read before the properties step shows (card 1 of
  handoff r12 asks the owner whether to show the step at once instead). Where no properties step follows (the type has no
  rule keys), the read runs after the session opened (CR22·U3), which SH1 allows ("before the session-creation step
  shows": there is none).

### SX — One set of session actions (v13, 2026-12-06; book 10J LV-D26 (1)–(8), changelog D32; CR23·U1 SX1–SX7, CR24·U1 SX8–SX10)
**SX1 One set.** `psm_integrations::session_actions` (Tauri-free) holds every session action the phone can make and
the Mac's matching commands call it: CR23 `sessions_page`, `session_activate`, `session_deactivate`; CR24 the item
search, shop search, next SKU, types, adopt, refresh, create item, create session and rule keys commands (their Tauri
signatures and answers unchanged, no `bindings.ts` change). Neither side keeps a copy of a rule. `origin` is
`RequestOrigin::Mac` (request id `None`: done each time, as today) or the phone's (inside the route's `action()`:
the pairing's turn, its request memory, RQ1–RQ3).
**SX2 Search sessions.** The query is trimmed; empty → `[]`. A session matches when its item's SKU, title or **barcode**
contains the query (case-insensitive, as `SessionsService::list` matches today). Any status (open, arranged,
published), never a deleted one; newest created first; at most `PAGE_SIZE` (25). The barcode match is in core's `list`
(`SessionListRecord.barcode`), so the Mac's Sessions page finds by barcode too (§8 v13).
**SX3 The open sessions.** `open_sessions(page)` = the Mac's Sessions page with its **Open** filter and no query
(`session_page`, the same rows, the same order: newest created first), `PAGE_SIZE` rows per page, pages from 1, `pages`
≥ 1.
**SX4 Covers.** A row's `cover` is a version token iff its cover photo (Main, position 1, as `cover_*_preview_path`)
has a `thumbnail_path` file on disk: the token is `phone_view::preview_token` of that file; else `null` (also for a
remote item's session: the Mac does not fetch the shop's picture for the phone). The route serves that thumbnail only,
never a full preview: with `v` → `CacheRule::Versioned`, without → `NoStore` (SY4); no thumbnail → 404 `not_found`.
**SX5 Open.** `open(origin, id, session_id)`: unknown session → `not_found` (404); a session whose item is remote
(`Remote(_)`) → `Error::RemoteItem` (409 `remote_item`), nothing changes (10H §6); else `session_switch::open` (A16's
claim, CAPTURE_TARGET_ORDER, Capture One as today). Not guarded by the active session (it chooses it; v13 note on PH4).
**SX6 Leave and finish.** `leave(origin, id, session_id)`: from the phone `session_id` is required and must be the
active session, else `session_changed` (409) and nothing done; from the Mac `None` (no guard, as `session_deactivate`
today). Then `session_switch::leave`. `finish(origin, id, session_id)`: the same guard, then `arranged::arrange(session)`
(mark arranged, queue research; the answer's `research_queued`), then `session_switch::leave`; if the arrange fails
nothing is left. `finish` does **not** go through `instant::arrange` (its memory is the Mac's, IA3).
**SX7 Told once, logged once.** Each executed action logs one line (§4.22) with `ms` from the handler's start and
`by=mac|phone`; a remembered id answers its first outcome, logs `repeat=true` and does nothing again (no event).
`AppEvent::PhoneOpenedSession {session_id}` is emitted **only** for a phone-origin action, **after** its switch returned
`Ok`: open → `Some(id)`; leave and finish → `None`; start that opened → `Some(id)`. **No new broadcast**: the phone
socket's `session` message is sent only when the active session changes (as today); a change in a session that is not
active sends nothing; the phone reads the Sessions list when it shows it (PS5).
**SX8 Items (CR24).** `search_items(q)` = the Mac's `search_local` moved (SKU, title or barcode; each hit with its
session if any); the phone's `/items/search` answers only hits **without** a session (an item with one is found as a
session, SX2). `search_shop(q)` = the Mac's `search_shop` moved (SH5). `next_sku` = `ItemsService::next_sku(settings
.sku_prefix)`; `item_types` = the shop's types; `/items/new` answers `types: []`, `types_failed: true` when they cannot
be read (no integration, or the shop's error). `adopt`, `refresh`, `create_item`, `create_session`, `rule_keys` are the
Mac's command bodies, moved unchanged.
**SX9 Start (CR24).** `start(origin, id, from, open_when_no_fields)`:
1. The item: `Shop {external_id}` → `adopt` (SH1's read before it returns; IA10, not instant); `Item {item_id}` → that
   item (unknown → `not_found`; remote → `remote_item`); if it is linked to a shop product, `refresh` is awaited when the
   type has rule keys, else run after step 3 (CR22·U3's rule, SH1 v12 note); `New {sku, title, item_type}` →
   `create_item` with title = the trimmed `title`, or the SKU when empty, and no barcode; a taken SKU (local or shop,
   as `create_local` checks: `Error::SkuCollision` or `Error::SkuInShop`) → `sku_collision` (409; `wire::error_code`
   maps both), nothing created.
2. The session: `create_session` (one per item: an existing one is reused).
3. If the session's rule keys are empty and `open_when_no_fields` → `open` (SX5) → `opened: true`; else `opened:
   false` with `fields` and `set_in_use` (SX10) and nothing switched.
**SX10 The set fields (CR24).** `fields(session_id)` = the session's rule keys (`rule_keys`, the Mac's properties step's
keys and order), each as `FieldView` with the item's current value (`form_get`), its label, choices and unit; `kind`
from the definition (`kindOf`'s mapping: choice, choices, boolean, integer, decimal, text; anything else `other`).
`set_in_use` = the display name of the set the session's effective template uses (RU1), `null` for the Original.
`set_field(…, key, value)`: `key` not among the rule keys → `invalid_value` (400), nothing written; a value → the Mac's
`attribute_values_set` path (validated as there, provenance Human); `null` → cleared as the Mac's properties step clears;
the answer's `field` and `set_in_use` are read after the write (RU6 chose the set again). Not guarded by the active
session (the step's session is not active yet); the session must exist.
**Invariant SX.** One action, one switch: a session is switched once per executed action, by whichever side asked, and
the other side follows from the event or the answer, never by switching again.

### MF — The Mac follows the phone (v13; book 10J LV-D26 (6); CR23·U2)
**MF1 The signal.** The Tauri bridge forwards `PhoneOpenedSession` as `phone_opened_session {session_id}`. `App`
subscribes once (`usePhoneFollow`) through a promise with a `catch` (`CaptureToasts.tsx`'s pattern).
**MF2 Following** an event with target T (a session id or `null`):
- (a) the window's capture target already is T → nothing (no navigation, no toast);
- (b) one of the window's own switches (`activateSession` / `deactivateSession`) is unanswered → wait until none is,
  then read `activeSession()` once and follow **that** (the last switch the Mac made wins);
- (c) else `follow(T)`: T counts as already switched for `useCaptureTarget` (no second activate or deactivate), then
  navigate through `leaveThen` (P63): T a session → `#/session/T` (an ordinary navigation: a visit ends); T `null` → `#/`
  only if the window's target is a session (else nothing);
- (d) "Opened on the phone" (one toast id) for a session T only.
**MF3 The Mac's own switches are unchanged**: its navigation calls `activateSession` / `deactivateSession` as today; a
Mac-origin action emits no `PhoneOpenedSession`.
**MF4 What the window had open.** Following closes the New session dialog and the assign dialog (they act on the target
being left). Saved work stays saved; a page with unsaved work (Compose, a draft) keeps its leave guard (P63): the
navigation waits for its `proceed`; if the person stays, the window stays, T stays marked as switched, and the next
navigation switches as usual.

### PS — The phone's sessions (v13; book 10J LV-D26 (1)–(8); CR23·U3–U4 PS1–PS8, CR24·U2 PS9–PS11)
**PS1 Features.** The phone's session screens exist only when `hello.features` holds `"sessions"`; starting (PS9–PS11)
only with `"start_session"`. Without them the phone is as today (`TEXT.noSession`, Next / Free shot, the Menu, no ‹).
**PS2 The target** (predicted, `targetOf(macId, pending)`): the last session action in `pending` decides — `open(id)` →
`id`; `leave`, `finish` → none; `start` before its answer → *starting* (its SKU); `start` answered `opened: false` →
none (the step shows); else `macId` (the Mac's active session in the last stored view). What shows: target none → the
Sessions screen (or the set-fields step); target = `macId` → the Mac's view as today (IA2's `shown`); else the target's
cached view (the last stored view per session, up to 8, memory only) or a skeleton ("‹ <SKU>", the dock empty with the
loading sweep). **While target ≠ `macId` the shutter and the dock's actions are disabled** (nothing is predicted on a
session the Mac has not opened).
**PS3 One lane.** Session actions (`open`, `leave`, `finish`, `start`, `field`) go on the phone's one lane (IA1) in the
order made, after the actions made before them. They are **not** predicted on `shownOf` (the send loop's and `act`'s
view checks do not apply to them), only on the target (PS2). **A session action is not sent while a capture of the
session it leaves is pending** (accepted, its `exposed` report not in, AX): it waits, then is sent, so that photo is
filed to its session. Ends: answered (IA5 (a) by answer: the answer's `session` and `rev` are offered to SY3 and the
action leaves at once); refused (IA5 (b), PS4); PL5 (c)–(e) unchanged.
**PS4 Refusals.** The action leaves with every later session action of the lane; one read (`GET /session`); the phone
shows what the Mac says (its active session, or the Sessions screen); the notice for the code (§6 v13): `remote_item`,
`not_found`, `sku_collision`, `session_changed` (the existing text), others the existing PL5 notice.
**PS5 The Sessions screen.** The search box at the top (focused after Done or Arranged — next), a scan button at its
right end (CR24). Box empty → "Open sessions": `GET /sessions?page=1` **once per showing**, and once more for a
`session` message with a higher `rev` that arrives while it shows (SY3's rules: one read in flight, at most one more;
a message with a `rev` already seen reads nothing); "Show more" while `page < pages`, "No open sessions" when there
are none. Box with text → after **75 ms** without typing `GET /sessions/search`
(and, with `start_session`, `GET /items/search` at 75 ms and `GET /items/search/shop` at **300 ms**), each aborted when
the text changes; an answer for a text that is no longer the box's is dropped. Groups in order: "Sessions" (rows),
"Start a new session" (Mac items, then shop products marked "in the shop"; "Searching the shop…" while pending, "Shop
unavailable" on an error), "New item · <SKU>". "Searching…" before the first answer, "Nothing found" when every answer
is in and empty. A row: the cover (≤ 56 px; none without a token), the SKU in mono, the title, "<n> photos" / "1 photo",
"Published" or "Arranged" when so. Nothing reads on a timer. The Mac sends no message for sessions that are not
active (SX7), so a session made on the Mac without opening it shows at the next showing or search.
**PS6 ‹ SKU.** On the live screen, the left of `.ph-top-row`: "‹ <SKU>" (`aria-label` "Sessions"), its own
`pointer-events: auto`, the pointer stopped before the stage (no tap-to-focus). Tap → `leave` (PS3). Not in simplified
view (SV2).
**PS7 Done.** `nextStep` answers Done iff the feature is present, the session has a template with at least one shot, and
every shot is taken in `shown` (a shot filled by a pending capture counts only after its `exposed` report, AX). The same
element, class, style and place as Next; label and `aria-label` "Done"; a check icon in the arrow's 20 px box. Tap →
`finish` (PS3) and at once the Sessions screen with the box focused. Done replaces the "Free shot" step in that state;
the dock's Free tile stays.
**PS8 The Menu.** With the feature, the Menu's first two buttons, before Guides: "Arranged — next" (= Done's `finish`)
and "Sessions" (= ‹'s `leave`).
**PS9 Starting (CR24).** A tap on a Mac item or a shop product sends `start {from, open_when_no_fields: true}` on the
lane; at once the skeleton with "‹ <SKU>". "New item · <SKU>" (the SKU from `GET /items/new`, read once per showing
when the box first has text) opens the New item sheet: the SKU, the types (a text input when `types_failed`), Start
shooting → `start {from: {kind: "new", sku, title: <the box's text, trimmed>, item_type}}`. The answer `opened: true` →
target = its session; `opened: false` → the set-fields step.
**PS10 The set-fields step (CR24).** The item's SKU and title; each field by kind (choice → a picker, choices → toggles,
boolean → a switch, integer / decimal → a number box (comma decimals as CR11), text → a text box, other → its value
read-only and "Change this on the Mac"); "Set in use: <name>" or "Set in use: Original". A change is sent as a `field`
action when the box is left or a choice is made; its answer's `set_in_use` replaces the line. "Start shooting" → `open`
(after the field actions before it, PS3). ‹ on the step → the Sessions screen (the session stays made, not active).
**PS11 The scan (CR24).** The scan button (`aria-label` "Scan a barcode") opens `<input type="file" accept="image/*"
capture="environment">` (a photo, not a live stream: the page is plain HTTP, not a secure context). On a file:
`loadDecoder()` (a dynamic import at the first scan only, never at load; the wasm served by the Mac from `/assets/` as
`application/wasm`, never a CDN), decode EAN-13, EAN-8, UPC-A, UPC-E, Code 128; the first valid text goes into the box
as if typed (PS5's searches run); none → "No barcode found", the box unchanged.
**Invariant PS.** The phone shows the session it is going to at the tap; it never files a photo to a session the Mac
has not opened, and no photo taken before a session action is filed after it.

### v13 notes on other contracts (2026-12-06, D32)
- **IA1.** The phone's one lane also carries its session actions; their log subject is `sessions`; a session action
  waits for the pending captures of the session it leaves (PS3). The Mac's session switches stay route-driven, outside
  the lanes (MF3).
- **IA9.** The session actions' `action.done` lines end with ` by=mac|phone` (SX7); the other commands' lines are
  unchanged.
- **PH4** (`master_plan_live.md`). The session guard applies to `leave` and `finish` (SX6); `open`, `start` and the field
  writes are not guarded by the active session (they choose it, or act on a session not yet active).
- **SY.** No new message and no polling (SX7, PS5): the socket's `session` message is unchanged; the new POSTs answer as
  SY2 (`rev`, `session`).
- **SH1.** The phone's `start` follows SH1 and card 1 of handoff r12 as the owner answered it (the step waits for the
  shop's values; CR22·U3): from a shop product the answer comes after `adopt`'s read; from a linked item the read is
  awaited only when the type has rule keys.
- **LV-D18.** The wire stays append-only: new routes and two `FEATURES` entries; nothing existing changes. A new phone
  page and an older Mac, or the reverse, work together (PS1).

### FM — A framing made on one frame, saved on another (v14, 2026-12-06; book 10G §16 decision 2, changelog D33; CR25·U1–U2; amends QF8, IA12, FR3, PH4b in effect)
The rules below come before every row that relies on them. Frames are the unturned full frame `{w, h}` in px, as
`CompositionDto.frame` / `PhoneComposition.frame` give them; a rect is fractions of that frame turned (MC-27).
**FM1 The frame a framing was made on.** A photo framing save may carry `made_on` = the frame its values were made on:
the Mac's `composition_set(…, made_on)`, each `composition_apply` item's `made_on`, the phone's `POST
/photos/{id}/composition {…, made_on}`. **Absent = today's behaviour** (older callers, an older phone page). Resets
(`composition_reset`, the phone's reset) carry none: they are made on the stored frame. The exposure routes (QF4) carry
none: a quick picture's frame never changes, and QF4 (d) already fits to the photo (FR3).
**FM2 Fit, then validate** (in `CompositionService::set_unrecorded`, the one place the Mac's set, apply and the phone's
set reach). When `made_on` is given and differs from the stored frame (`w` or `h`): `values := fitted(photo_id, values,
Some(made_on), stored)` (FR1's `refit_rect`: a valid rect stays bit-identical; otherwise the locked ratio re-applied about
the centre, shrunk until valid; `composition.refit … from=<made_on> to=<stored>` when the rect changed). Then `validate`
on the stored frame, as today. When `made_on` is absent or equals the stored frame, nothing is fitted. Only the rect
changes (kind, shape, orientation, turns, flip, straighten as sent). `set_at_revision`'s "same values save nothing"
compares the fitted values; the history step, origin `user` and events are a save's.
**FM3 The tolerance stays.** `validate`'s 1 px rule (MC-27; `composition.rs` :122–160, `geometry.ts` :101–117) is what
keeps a split's halves square and a locked ratio exact in the render. FM2 makes every carried rect pass it; nothing
widens it.
**FM4 The refusal line.** Every `Err(reason)` of `validate` in `set_unrecorded` logs once, before the refusal:
`composition.refused photo=<id> reason=<reason> frame=<w>x<h> made_on=<w>x<h>|-` (target `psm::composition`; `-` = no
`made_on`). Apply: one line per refused photo. The command's own line stays as it is (IA9's `action.done … outcome=
refused:composition_invalid` on the Mac; RQ5's `phone.request` on the phone): the two lines sit together in time.
**FM5 A frame change is announced.** `adopt_frame_tx` returns, beside `needs_review`, `changed`: the `(photo_id,
session_id)` of each photo whose stored frame size or rect this observation changed and that did not become
`needs_review`. `ExportService`'s two master sites (`commit_prepared`, `master_ready`) emit `PhotoChanged {photo_id,
session_id}` once for each photo of `needs_review ∪ changed`. The other `adopt_frame` callers already announce (arrival:
`PhotoAdded`; the late match: `camera_ledger.rs` :634; previews: `integrations/src/lib.rs` :1783, every photo of the RAW).
**Which signal carries it:** `PhotoChanged` bumps the session's revision (IA4, the hub, `integrations/src/lib.rs`
:1681–1693) → the Mac's `session_rev` (IA8) → each view of that session reads once → the photo's `composition.frame` is
the new one; the phone's `session` message (SY, PH6c) carries the same. A master of the same size changes nothing and
announces nothing (FR2).
**FM6 The Mac's editor follows the frame.** `ComposeMode` hands the machine a `Saved` when the active photo's composition
revision **or** frame changes (no framing of that photo on the lane, as today). The machine's `Saved`, when idle and the
composition's frame differs from `state.frame`, takes that frame and the stored values (view recomputed); during a
gesture it keeps its frame (the gesture's save carries it, FM7).
**FM7 Every photo framing save says its frame.** Mac: the editor's saves (gestures, keys, Split / Normal, shape, turn,
flip, straighten, paste, a confirmed re-frame) → the frame of the machine state the `Save` came from; QF8's stand-in
switched to the arrived photo → the editor's frame (the quick frame); the grid's and menu's Split / Normal → the photo's
view frame `refit` used; Apply framing → each photo's view frame `refitClipboard` used. Phone: Reframe's Done → the
editor's frame at Done.
**Invariant FM.** A framing made on any frame the photo had is saved fitted to the stored frame and is never refused
because the frame changed; a framing made on the stored frame (or saved without `made_on`) is saved or refused exactly
as before; every refusal names the photo, the reason and both frames.

### CU — Units in set conditions (v14; book 10G §16 decision 1, changelog D33; CR25·U3; amends RE1, RE3, PR6 in effect)
**CU1 The picker.** In the set editor, a condition on a measured field (`dimension`, `weight`) whose field has units
shows its unit as a picker (`ChoiceSelect`, `aria-label` "Unit of condition <k>") of the field's units in
`RuleFieldDto.units` order, labelled by `short`, its value the condition's stored unit. It replaces the unit text after
the numbers (RE3). A condition whose field is unavailable, or a field without units, keeps the text.
**CU2 The default unit.** `RuleFieldDto.default_unit` for a measured field `d` of item type `t`, the first that applies:
(1) the unit of `d`'s default in `t`'s attribute preset (P67), when it is one of `d`'s units — what the item form
preselects for a new item of `t`; (2) the unit most used among the stored, valid, not-cleared values of `d.key` of the
items whose `item_type` is `t`, counting only `d`'s units, a tie going to the one earlier in `d`'s units — what the item
form shows for `t`'s items (`DimensionInput.tsx` :11 shows a value's own unit); (3) `d`'s first unit. `None` for other
fields. A new condition ("+ condition", or a property changed in the picker) starts with `default_unit`, else the first
unit (as today).
**CU3 Conversion, in core.** `rule_condition_unit_set(rule, index, input, from_unit)` replaces the rule's condition at
`index` (`InvalidValue` when there is none) with `input` whose values were typed in `from_unit` and are converted to
`input.unit`, in one transaction (auto name and views as `rule_conditions_set`). For a measured kind: `from_unit` must be
one of the field's units (else `InvalidValue("not one of the property's units")`, nothing written); each value that
parses (`number_text`) becomes `convert_measure(kind, d, v, from_unit, unit)`: v × factor(from) ÷ factor(to), with
MC-A1's factors (`sameness::factor`) found through `validations.unit_names`' neutral names, as an exact rational,
written as a canonical decimal — exact when it ends within 4 fraction digits, else rounded half away from zero at 4,
trailing zeros dropped. When either unit has no factor (no neutral name: `FEET`, `YARDS`, `OUNCES` …) the values are kept
as typed. `from_unit` equal to `unit`, or a kind that is not measured: no conversion. Then `condition_of` as today. The
editor's picker sends the condition's values (those that parse) with the chosen `unit` and the previous one as
`from_unit`. **No unit factor exists in TypeScript.**
**CU4 Text.** The set's auto name and sentence, `set_in_use`, the session's template info, the phone's Item drawer and
every other reader of a condition's words read PR6's `condition_text`, which writes the stored unit's neutral name: no
code change, the chosen unit shows everywhere.
**CU5 Existing conditions.** Unchanged: no migration, no schema; a stored condition keeps its unit and numbers.
**Invariant CU.** A unit change keeps the condition's meaning (exactly for factors with a terminating decimal ratio,
within 0.00005 of the new unit otherwise; kept as typed where MC-A1 has no factor); the conversion lives only in core.

### v14 notes on other contracts (2026-12-06, D33)
- **QF4.** Unchanged: the exposure routes carry no `made_on` (FM1); QF4 (d) still fits to the photo's frame (FR3).
- **QF8.** When the stand-in's editor switches to the arrived photo, its saves to `composition_set` carry `made_on` = the
  editor's frame (the quick frame) (FM7); the core fits them (FM2).
- **IA12.** Unchanged: the newest framing save of a photo replaces an unsent older one; the lane's `composition` action
  and `composition_apply` items now carry `made_on` (FM7). The prediction ignores it (the answer's row is the stored
  part, IA5 (a)).
- **FR1, FR3.** FM2 is FR1 applied at a save whose frame differs; FR's invariant extends to every photo framing save that
  names its frame.
- **PH4b** (`master_plan_live.md`). The photo composition route accepts an optional `made_on` (FM1); its revision check
  is unchanged.
- **RE1, RE3.** CU1 (the picker replaces the unit text), CU2 (a new condition's unit), CU3 (the unit change command).
- **PR6, NC3, NC7.** Unchanged: the text and completeness rules read the stored unit; CU4.

### BA — Batch actions on the selected sessions (v15, 2026-12-08; book 07 §Publish amendment, changelog E13 (1); CR26·U1–U2)
**BA1 Scope.** A batch only asks: it queues research or writer runs, or says why it did not; it never publishes, never
starts a run itself (the existing ticks start queued runs, `may_start` unchanged) and touches no session it was not
asked about (A19: a failed run never restarts by itself). Each asked session is decided on its own, in the asked order;
one session's skip or refusal never stops the others; an id asked twice counts once (its first place). A **research
run** of a session is a run whose trigger is not `browse`, `look`, `write` or `illustrate` (the runs `runs.rs::overview`
counts as the session's research); its **latest** is the one with the highest id. The answer is `BatchQueued`
(§4.24): `queued` and `skipped` each in the asked order.
**BA2 `ResearchApi::run_many(session_ids)`.** For each session, the first that holds:
1. the session does not exist, is the Unassigned session (1), or has no item → skip `NoItem`;
2. a research run of the session is `queued` or `running` → skip `ResearchBusy` (nothing changes: a queued `auto` run
   stays `auto`; this is the book's "research queued or running", which a single Run again does not refuse);
3. the session has no research photo (`ResearchService::session_photos` empty) → skip `NoPhotos`;
4. the first failing prerequisite that blocks creation (`first_failing`, `Prerequisite::blocks_creation`) → skip with
   its `Prerequisite::code` (`NoIntegration`, `NoModelKey`, `NoSearchKey`, `PriceMissing`, `NothingToResearch`,
   `NoFieldChosen`);
5. otherwise exactly what a single Run again does (`run_again`): one `manual` research run `queued` → `queued`. The day
   limit and offline do not skip: the run waits at start, as a single Run again's does (07 amendment).
**BA3 `WriterApi::request_many(session_ids)`.** For each session, the first that holds:
1. as BA2 step 1 → `NoItem`;
2. the session's latest research run is not `finished` or `stopped_at_cap` (none, or `queued`, `running`, `failed`,
   `stopped`, any other state) → skip `ResearchNotFinished` ("whose research has finished", 07 amendment);
3. otherwise the writer's single request with origin `write_texts` (`writer_request`'s own path, `request_decision`
   unchanged): a refusal → skip with its code (`ResearchBusy` or the `WriterBlock::code`: `NoIntegration`, `NoModelKey`,
   `PriceMissing`, `NothingToWrite`, …); a request accepted (a new queued `write` run, or the queued one taking the
   origin as a single deliberate request does, A24) → `queued`.
**BA4 Commands.** `research_run_many`, `writer_request_many` (§4.24) call BA2 / BA3 through the research engine's
handle, as `research_run` and `writer_request` do; without the engine each answers `research_unavailable` (HA4). The
call fails as a whole only on a store error (the per-session outcomes are in the answer, never an `Err`).
**BA5 Selection** (`SessionsPage`, `SessionRow`). A row can be ticked when its status is not `published`
(`in_progress`, `ready`, `publishing`, `failed`); the header box "Select all unpublished sessions" ticks every visible
selectable row, and clears them when all are ticked; the selection keeps only visible selectable rows when the page
changes (today's rule, the new predicate). A row is **publishable** when its status is `ready` or `failed` (P15,
unchanged).
**BA6 The bar** (`BatchBar`, dark). "<n> selected" as today. "Review & publish <p>", p = the publishable selected rows,
opens BP1's confirmation with those ids in selection order; disabled (no popover) at p = 0. A white ⋯ button
(`aria-label` "More actions for the selected sessions") opens a menu (Radix `DropdownMenu`, class `photo-menu`, as the
row's ⋯) with exactly two items: "Research again (<n>)" and "Write texts again (<n>)", n = the selected count (every
selected row is asked; the engine says which it skipped).
**BA7 Calls and toasts.** A menu item calls `researchRunMany` / `writerRequestMany` once with the selected ids in
selection order; on the answer, `toast` "<action>: <q> queued · <s> skipped", or "<action>: <q> queued" when s = 0
(<action> = "Research again" / "Write texts again"); on a rejection `toast.error` "Could not queue: <message>". The
selection is kept either way; nothing opens. The rows' research pills follow through the existing overview reads and
events (no new reading).
**Invariant BA.** A batch queues for a session exactly what a single request would, skips exactly the sessions BA2–BA3
name with their reason, and publishes nothing; the counts in the toast are the engine's.

### PV — The page view (v15, 2026-12-08; book 06 §Page view, changelog E13 (6); CR27)
**PV1 The page's photos.** `PublishService::page_photos(session_id)` = the first part of `split(session_id)`:
`frozen_main` over the session's photos (the Main photos in the workspace's order — position, capture time, id — then
the unreviewed ones in the same order; changelog 44 (1)); never condition, deleted or other photos. It reads the
session's local photos (not the details-only short cut `preview` takes for a remote-only session); for a session with
the same inputs it equals `preview`'s item `main`. No other rule computes it, in Rust or TypeScript. Command
`publish_page_photos` (§4.24).
**PV2 The toggle.** In the photo panel's tools (`panel-tools`, after "Import photos", before "Fold panel"): a button
`aria-label` "Page view", `aria-pressed` = page view on, with `Hint` {name "Page view", key "G", description §6 v15}.
The key **G** (no ⌘, Ctrl, Alt; not while typing in a field; not while a dialog is open or a framing is being made —
the D key's conditions) toggles it. Neither is shown or active in the Unassigned session (no page there).
**PV3 The grid.** In page view the panel shows only `data-testid="page-view"`: a grid with inline style
`grid-template-columns: repeat(2, minmax(0, 1fr))` and one cell per published picture, in PV1's order, as many rows as
needed; a split photo is two cells, its first half then its second (`data-half` "1", "2"), as the shop gets them. Each
cell (`data-photo-id`) shows the picture as it will be published: a composed photo through the framed thumbnail
(`ComposedPicture`, as `TileComposition`), a half through the same with that half's rect, else the plain thumbnail. No
headings, numbers, "Cover", badges, statuses, marks, checkboxes, buttons or Dimensions strip. The list is read when the
view is shown and again when the session's photos change; a rejected read shows "The page could not be read."; an
empty list shows "Nothing will be published yet."
**PV4 The width.** While the page view shows, `.workspace` carries `data-photos-view="page"` and the CSS doubles
`--photo-panel-width` (340px → 680px; under 1000px, 280px → 560px). Folding the panel (F) works as today; unfolded, the
remembered view returns.
**PV5 Remembered.** `localStorage['photos.view']` = `'page'` while on, the key removed when off; read at the workspace's
mount, so the choice holds across sessions and restarts. Every access is inside `try`: storage that throws means the
normal view at start and a toggle that still works for this run, no error shown.
**PV6 View only.** A click on a cell makes that photo the active photo (the stage shows it), as a click on its tile does.
Nothing else: no drag, no ⌘-click selection, no menu; the keys (A, C, ⌫, arrows, Space, F, I, D, R) act as in the normal
view. Reordering, classifying and framing stay in the normal view.
**Invariant PV.** The page view shows exactly the pictures publishing would send to the gallery, in that order, and
changes nothing.

### v15 notes on other contracts (2026-12-08, E13)
- **CP (v15; 10G §12 rule 6 amended 2026-12-08; CR26·U3).** CP2: `comparison_set`'s refusal "another item type" becomes
  **`other == card`** (same template, same set — `None` ≡ 0 — and same shot) → `InvalidValue("compare with another
  shot")`; any other shot of the same template, in the same or another set, is stored like a shot of another type.
  CP5: the picker receives the card (`ruleId`, `containerId`); the Item type step lists the open template's item type
  **first**, then the others in `listTemplates()` order (each once); the Shot step, in the card's own set of the open
  type, leaves out the card's own shot; the description reads §6 v15. CP1, CP3, CP4, CP5a and Invariant CP are unchanged.
- **BP (v15; 07 §Publish amendment; CR26·U2).** BP1's "the N selected session ids" becomes **the publishable selected
  ids** (BA5), in selection order; the button counts only them and is disabled at 0. Everything else in BP1–BP2 is
  unchanged (Cancel keeps the whole selection, publishable or not).
- **MC-A6 / 08B Run again.** Unchanged for one session: `run_again` still makes a queued run `manual` or queues one beside
  a running one; only the batch skips busy sessions (BA2 step 2).
- **WC3 (`master_plan_writer.md`).** Unchanged: `request_decision` does not ask whether research finished; only the batch
  does (BA3 step 2).
- **07A MC-10, changelog 44 (1).** Unchanged and read, not re-implemented: PV1 calls the same derivation.

### ML — Measured (v16, 2026-12-08; book 11 rule 7 "Measured", changelog E14 and its amendment; CR28·U1)
**ML1 The store's connection, timed.** Every acquisition of `SqliteStore`'s connection goes through
`SqliteStore::locked()` (`#[track_caller]`), which returns a `StoreGuard`. The guard measures **wait** (from the call to
the acquisition) and **work** (from the acquisition to the guard's drop) and knows **at** (the caller's location),
**scope** (the label of the innermost `timing::scope` on this thread, else `-`) and **thread** (the thread's name, else
`-`). When wait ≥ `STORE_SLOW_MS` or work ≥ `STORE_SLOW_MS`, the drop writes one `store.slow` line (§4.25). Below it, it
writes nothing. The cost of a quick acquisition is two clock reads and a thread-local addition: no allocation, no line.
The loops that use the store set a scope at their entry, at least the camera runtime's step, the arrival tick, the
research runner's turn, the conversations sync, the labels refresh, each phone route (its route) and the kept thread.
**ML2 Tally.** `timing::measured(f)` returns f's value with the sum of the acquisitions made **on this thread** while f
ran: `locks`, `wait_us`, `work_us`. Nested `measured` scopes each count their own.
**ML3 One line per read that feeds a screen.** `instant::session_view` (`session_get`), `instant::template_view`
(`template_session_view`), `views::drawings` (`illustrations_list`), `views::sessions_page` (`sessions_page`) and
`views::form` (`form_get`) each write one `view.read` line per call: `kind`, `id` (the session, or the item for `form`,
`-` for the page), `from` (`kept` when KV4 served it, then `locks=0`; else `store`), `ms` (the body's time), and the
tally's `wait_ms`, `work_ms` and `locks`. A failing read writes its line too.
**ML4 One line per screen open.** `screen.shown` (§4.25). **The window's screens** (`sessions`, `session`, `details`)
are measured in the window, from the screen's start to its first render that holds its data — the Sessions page from its
mount to rows or its empty state; a session from the moment the route's session id became that session to the first
render of its view's photos (or its empty state); Details from the dialog body's mount to its first render of fields —
with `from=kept` when that data came from the window's kept answer (CR22's remembered view, CR29's `useKept`), else
`read`; sent once per open through `screen_shown` (fire and forget; the screen never waits for it). `screen_shown`
refuses an unknown `screen` or `from` with `invalid_value` and writes nothing. **The phone's screens** are logged by the
Mac at their routes: `/api/phone/v1/sessions` → `phone_sessions` (id `-`), `/api/phone/v1/sessions/{id}/open` →
`phone_session` (that id); `ms` is the route body's time, `from=kept` when KV4 served the page or the session view, else
`read`. (The phone's own drawing time is not measured here; its `client_stats` stay as they are.)
**Invariant ML.** Every screen open of rule 7 leaves one `screen.shown` line, every read that fed it a `view.read` line,
and every acquisition that waited or worked 50 ms or more a `store.slow` line naming where, in which scope and on which
thread.

### OW — The open never waits (v16; book 11 rule 7 bullet 2 "A session opens without waiting for anything else"; CR28·U2)
**OW1 One acquisition per view.** `SessionsService::view(id)` reads the session, its item, its remote input, its
photos, its latest publish, each shown photo's composition, photo link and quick picture, the exposures and the
compositions inside **one** `store.transaction`, then checks the quick pictures' files outside it.
`template_placement::session_view_with_current` does the same for its reads and the current shot. Their answers are
unchanged. (`view.read … locks=1` when built from the store.)
**OW2 The window shows a session from its views, never from the open action.** The workspace reads `session_get` and
`template_session_view` (or shows what it kept) when the session becomes the route's, whatever `activateSession` is doing;
no screen waits for `activateSession`'s answer.
**OW3 An overtaken switch returns at once.** `SwitchOrder::claim` answers `Claim::Overtaken` (the closure not called)
when a newer ticket exists, `Claimed` / `NotClaimed` per the closure's `true` / `false`. `session_switch::switch`: on
`Overtaken` it returns `Ok(())` without calling `run` (the newer request switches Capture One); on `NotClaimed` (a
tethered camera, A16) it runs the Capture One part synchronously as today; on `Claimed`, on its thread as today.
**OW4 Never across a slow step.** `timing::held_here()` is true while the current thread holds a `StoreGuard`.
`timing::slow_step(kind)` is called at the entry of every **slow-step funnel**: `GatedScripting::call` (every Capture One
script, `capture_one`); every method of the `HttpTransport` impls `ReqwestTransport` and `FakeTransport` (`shop`); of the
`PricingHttp` impls `ReqwestPricing` and `FakePricing` (`pricing`); of the `ResearchHttp` impls `ReqwestResearchHttp`
and `FakeResearchHttp` (`research_http`); every `CommerceAdapter` method of `FakeCommerce` (`shop`; the real adapter is
covered by its transport); every `CameraProvider` method of `DirectCameraAdapter`, `CameraViaCaptureOne` and
`FakeDirectProvider` that waits on the camera or Capture One (`camera`). When `held_here()`, it writes one
`store.held_across` line and adds one to a process-wide count (`held_across_count()`). **No code may hold the
connection across a slow step:** a site found (by the suite's flows or the work Mac's log) is fixed by reading what the
step needs before it and writing its result after it, each in its own transaction; a step is never moved into a wider
transaction.
**OW5 Pictures ahead.** When the window first applies a session's view in this run (kept or read), it loads ahead
(`new Image().src`) the picture each tile shows (`PhotoTile`'s `Thumb` URL: the 640 px `thumbnail_path`, or its
existing fallbacks) in display order, then the stage's picture of the active photo and of the next photo in display
order; each URL at most once per run. No new files, sizes or copies.
**Invariant OW.** A session's view is answered without waiting for the open action, Capture One or the shop, and under
at most one acquisition of the connection; no thread holds the connection while it waits on Capture One, the camera or
the network.

### KV — Kept views on the Mac (v16; book 11 rule 7 bullets 1–3 and "Nothing here changes what is stored…"; CR28·U3)
**KV1 What is kept.** `KeptViews` (one per App, `AppHandles.kept`) holds, for every session that exists and is not
published — the Unassigned included — four **parts**, each with the revision it was read at and a `fresh` flag:
`Session` (`SessionsService::view`, as `session_get` answers it), `Template` (`session_view_with_current` with the
examples' paths, as `template_session_view` answers it), `Drawings` (the illustrator's `list`, as `illustrations_list`
answers it; absent without an illustrator) and `Phone` (`phone_view_build(…, Some(id), now)`'s serialized session and its
`holds_until`); and the phone's open-sessions pages (`session_actions::open_sessions(h, page)` per page asked). Views
only: paths, numbers and text, never image bytes. A published session is not kept (read on demand as today).
**KV2 Filled at start.** `kept::start(h)` starts the thread `kept-views`, which queues every kept-eligible session (newest
created first) and builds its parts with the same builders as the commands, one session at a time, each part under one
acquisition (OW1), inside `timing::scope("kept")`; when the queue first empties it writes `kept.ready sessions=<n>
ms=<n>` once. `App::open_with_adapter_bind` calls `kept::start` when `run_startup` is true (production start-up and the
App rebuilt after a settings save); tests call it themselves. Without `start` the set stays empty and every read is built
as today.
**KV3 Kept current.** `KeptViews` observes the App's event hub (the hub has already bumped the revision when it calls the
observer, IA4). The observer only marks parts and queues sessions: it never touches the store (an event may be emitted
on a thread that holds the connection):
- `SessionChanged`, `PhotoAdded`, `PhotoChanged` of s → every part of s stale; the open-sessions pages stale;
- `IllustrationsChanged` of s → s's `Drawings` stale;
- `ActiveSessionChanged { Some(s) }` → s's fresh parts **keep their content** and take `revisions.of(s)` as their revision
  (CS7 forgets the current shot on every switch, so a part built while s was not active is what s shows right after it
  becomes active); the previously active session's `Template` and `Phone` parts stale. `ActiveSessionChanged { None }`
  → the previously active session's `Template` and `Phone` stale;
- `KeptViews::templates_changed()` (KV5) → every `Template` and `Phone` part stale.
A stale part is rebuilt by `kept-views` (each session queued once however many events; the revision read **before** the
build, SY1's rule); its result is stored only if no event made that part stale again during the build (then it is built
again). A rebuild that finds the session published or gone removes its entry; an event of a session not in the set adds
it when it is kept-eligible. The pages are rebuilt after the sessions in the queue.
**KV4 Served.** A part is served iff it is fresh and, for `Template`, its `incoming` is empty, and, for `Phone`, its
`holds_until` is `None` (a shutter on its way ends by time without an event, SA3 (b)). Served parts answer with their own
revision. Serve points: `instant::session_view` (`Session`), `instant::template_view` (`Template`), `views::drawings`
(`Drawings`), the phone's `session_at` (`Phone`, before the one-entry cache of SA2; `phone.request … view=kept`; the
served value is also put into that cache) and `/api/phone/v1/sessions` (the page). A served read writes its `view.read`
/ `screen.shown` line with `from=kept` (`locks=0`). Otherwise the read is built from the store as today (OW1) and, for a
kept-eligible session, stored as its fresh part when no event made it stale meanwhile.
**KV5 Template writes announced.** Every command of `commands/templates.rs` that writes — all but `templates_list`,
`template_get`, `template_session_view`, `template_rules_list`, `template_rule_fields`, `template_rule_keys`,
`template_comparisons_list` (reads) and `template_drop`, `template_back`, `template_shift_back` (session actions, already
announced): 28 of the 38 — calls `h.kept.templates_changed()` once it succeeded.
**KV6 Never written from.** Only the serve points of KV4 read `KeptViews`. No action, save, publish, export, research or
phone action reads it; their answers (revision, view, refusal) come from the store as today (IA).
**Invariant KV.** A part served from the kept set equals what a build from the store would answer at the revision it
carries; a published or deleted session is never served from it; nothing writes from it.

### KS — Kept screens in the window (v16; **rewritten v17**, 2026-12-08, on the query client: changelog E14 second and third amendments; book 11 rule 7 bullets 1, 4, 5 and 6; CR29)
(v16's `kept.ts`, `useKept`, followers and `KEPT_PER_KIND` are withdrawn; the client and its bridge are §5 QC.)
**KS1 Kept for the life of the app.** The window's answers are kept in its query client (QC1) under their keys (QC2):
nothing is dropped while the window lives (`gcTime: Infinity`), except a typed search's answers left unobserved for
`SEARCH_GC_MS` (QC1); a reload of the window forgets (`forgetViews()` → `resetWindowClient()` in tests). CR22's view
cache (the session view and template view with their `rev`), its remembered rows and IC4's drawings cache are keys of
the client (`sessionView`, `templateView`, `sessionRow`, `drawings`); `VIEW_CACHE_SIZE`, `rememberView`, `rememberedView`,
`rememberRows`, `rememberedRow` and DS2's eight go. (v16's bound of 100 per kind is dropped: §8 v17 says why.)
**KS2 Shown at once, then read.** A screen of rule 7 shows its key's kept answer at the first render (`from=kept` in its
`screen.shown`, ML4) and then: the Sessions page and Details read again at each mount (`refetchOnMount: 'always'`); a
session's view and template view read iff nothing is kept, `revisionOf(s)` is higher than the kept part's `rev`, or the
key is invalidated (CR22's rule, plus QC7); the drawings are read at each open (DS1). An answer replaces the kept one;
TanStack's structural sharing keeps the unchanged parts the same objects, so only what changed moves. With nothing kept
the screen shows its loading state of today (`from=read` when the answer comes). A failed read keeps what is shown and
reports as the screen does today.
**KS3 Current while away.** The bridge (QC3) keeps these screens' kept answers current whether the screen is mounted or
not: the last shown Sessions page and the research overview on any session's change (one read in flight, one after);
badges on the conversations' change; the last shown page's label markers on `labels_changed` without refresh (no Pricing
call while away; a return asks as today, MC-L3.7); covers on `picture_ready`; a kept item's form, research status and
writer status on `research_changed` of its session and on its session's revision; drawings on `illustrations_changed`;
the session views by revision (KS2).
**KS4 The Sessions page.** It starts with today's question (Open, no search, any time, not "To review") and page 1; every
question and page shows its own kept answer at once when asked; its research pills, conversation badges, label markers
and covers come from their keys. Each `sessionsPage` answer (shown or in the background) writes its rows to their
`sessionRow` keys and loads the covers of its rows not yet loaded this run ahead (`new Image().src`). Hovering or
focusing a row reads that session ahead (QC6).
**KS5 Details.** The form (`form(item)`, the stored part the review lane folds over, IA2), the research status, the
writer state and the item types show their kept answers at the first render; each stored answer (a read, a save's
answer, a decision's answer row) replaces the kept form. With no kept form, the dialog shows its title, item type and
steps, and "Loading the form…" where the fields go, until the form arrives. A kept answer is never the input of a write:
saves and decisions go on the lane and commands over the stored form as today.
**Invariant KS.** Going back to a screen shows its last answer at the first render and then the newest; a screen not on
view is brought up to date by the change messages; nothing is written from a kept answer.

### QC — The window's one query client (v17, 2026-12-08; book 11 rule 7 bullets "The window keeps its answers with TanStack Query" and "All of the window's data, one understanding"; changelog E14 second and third amendments; CR29 QC1–QC6, CR30 QC2–QC3, QC5, QC7–QC8, CR31 QC9)
**QC1 One client per webview, its settings.** `createWindowClient()` sets `defaultOptions.queries` = `{ staleTime:
Infinity, gcTime: Infinity, retry: false, refetchOnWindowFocus: false, refetchOnReconnect: false, networkMode: 'always'
}` and `defaultOptions.mutations` = `{ retry: false, networkMode: 'always' }` (no screen uses `useMutation`: writes stay
on the commands, lanes and `useAction`). Why each: an answer changes only through the change messages and the window's
own writes, which update the client (QC3, QC7), so it is never stale by age (keys that must be read again at a mount say
so, KS2); the window's reads are local commands, so TanStack's default `online` mode must not pause them when macOS
reports no network; a refused read is the Mac's answer, shown as today, never a fault worth retrying; the app has never
read again on focus. **Search keys** (a typed text: `sessionsPage` with a non-empty query, `itemSearch`, CR30's search
keys, the phone's `search`) set `gcTime: SEARCH_GC_MS` (10 min unobserved). The holder `windowClient()` gives one client
per webview (the main window; each search window, which loads the same bundle, has its own); `main.tsx` wraps both
branches in a `QueryClientProvider`; every hook of the client layer passes the client explicitly (`useQuery(options,
windowClient())`), so components render without a provider in tests; `resetWindowClient()` (tests, through
`forgetViews()`) clears it and makes a fresh one. No devtools in the bundle.
**QC2 Keys.** One builder per read in `lib/query/keys.ts` (§4.26). A key holds exactly the read's arguments that change
its answer, never a value computed from the clock (the Sessions page's `range` token, not `rangeStart(range)`). Two
parts of the window that show the same thing use the same key, so they show the same answer and the second reads
nothing ("opening a panel or dialog that shows data already brought reads nothing again").
**QC3 The event bridge.** `lib/query/bridge.ts` subscribes to the window's change messages **once per window**
(`ensureWindowBridge()`, called by the first hook of the client layer and kept; `stopWindowBridge()` only in tests); no
screen subscribes to a message for its data any more. Each entry updates the keys it affects, mounted or not:

| Message | Keys | What |
|---|---|---|
| any session's change (`onSessionsChanged`: `session_rev`, `publish_progress`, `research_changed`) | the last shown `sessionsPage` key; `researchOverview(null)`; (CR30) every kept `sessionsList` key, `activeSession()` | refetch through one `revisionedLoad` per key (one read in flight, one after, IA8); every other `sessionsPage` key `invalidateQueries({ refetchType: 'none' })` (read when shown) |
| `session_rev {s, rev}` | the kept `form` keys with `meta.session = s`, `researchStatus(s)`, `writerStatus(s)`; (CR30) `publishPage(s)`, `remote(s)`, the kept `publishPreview` keys holding s | refetch through `revisionedLoad`. `sessionView(s)` / `templateView(s)`: no entry (the workspace's `RevisionedRead` and `revisionOf`, KS2) |
| `research_changed {s}` | the kept `form` keys with `meta.session = s`, `researchStatus(s)`, `writerStatus(s)`; (CR30) `spending()` | refetch through `revisionedLoad` (`spending()`: `refetchType: 'active'`) |
| `conversations_changed` | `conversationBadges()`; (CR30) every kept conversations, counts and thread key | refetch |
| `labels_changed {product_ids, access}` | the last shown page's `labelsStatus` key, without refresh; (CR30) `labelsSummary()` (MC-L1.6's throttle), the kept `labelsList` keys | refetch |
| `picture_ready` | kind `cover` → `covers()` (`setQueryData`: the map gains the path); kind `search` → the search pictures map; (CR30) kind `remote` → `remote(s)` | write / refetch |
| `illustrations_changed {s}` | `drawings(s)` | `invalidateQueries({ refetchType: 'active' })` |
| (CR30) `camera_status_changed` | `cameraStatus()` | `setQueryData` (the message is the whole status) |
| (CR30) `history_changed {s}` | `history(s)` | refetch when kept |
| (CR30) `camera_fingerprint_pending` | `fingerprint()` | refetch |
| (CR30) `publish_progress` | `publishActivity()`, `notifications()` | refetch through `revisionedLoad` |

**Stay at their consumers** (a notice, a progress stream or the revision channel itself, not a kept answer; each keeps a
one-line comment saying so): `onCaptureNotTaken` (a toast), `onPhoneOpenedSession` (the route follows the phone, MF),
`onPhotoAdded` and `onWorkspaceEvents`' `photo_added` (the arrival toast; the new capture becomes active),
`onWorkspaceEvents`' `publish_progress` (the open session's publish state: a `RevisionedRead` message, IA10),
`onFileDrop` (a drag on the window), `onBringBack` and `onExportProgress` (an action's progress, IA10), the publish
progress bar (IA10; its data keys are the bridge's), `onEditMenu`, `onSearchEvents`, `onOpenAiReview` (menus,
navigation, the search window's own stream), `onSessionRev` / `onSessionRevision` / `onAnyRevision` (`changes.ts`, the
revision channel the bridge and the workspace read).
**QC4 Revisions inside the client.** A key whose answer carries `rev` (`sessionView`, `templateView`; the phone's
`session`) never holds an older answer after a newer one: `keepNewer(key, answer)` keeps `answer` iff nothing is kept,
the kept value or the answer has no `rev`, or `answer.rev ≥ kept.rev` (SY3 rule 1, IA8), and returns what is kept; the
query function of such a key is `revisioned(key, load)`, which returns `keepNewer`'s result (so TanStack's own write of
the function's result never lowers the revision); every other write to such a key goes through `keepNewer`. Lists
without a revision of their own follow IA8 through `revisionedLoad` (QC3). The workspace's `RevisionedRead` stays the
rule of when to read (signals, actions in flight, IA8 rules 2–4); its reads are `fetchQuery`s of the key (a read already
in flight for the key, e.g. a hover's, is shared).
**QC5 An action's shown result in the client.** For each subject with a lane (`session:<id>`, `form:<item>`; CR30
`template:<id>`; CR31 the phone's session), the lane's owner writes `fold(stored, pending)` (IA2: `foldShown`,
`predictForm`, the editor's and the phone's folds) to `shown(subject)` whenever the stored part or the pending list
changes, while its view is mounted; every part that shows the subject reads `useShown(subject)`. With nothing pending
the value written is the stored one (the same object). A refusal leaves the lane as IA5 (b) says, and the new fold rolls
back only that action and its dependants. Ordering, ids, undo, settling and predictions stay in `lib/instant/` (IA1–IA12);
the stored keys hold only stored answers (QC4).
**QC6 Read ahead.** Hovering or focusing a session row on the Sessions page calls `prefetchSession(id)`: its
`sessionView`, `templateView` and `drawings` are fetched into their keys unless the view is kept and `revisionOf(id)` is
not higher than its `rev` (then nothing is read). The covers of each `sessionsPage` answer are loaded ahead (KS4). CR28's
kept set answers these reads on the Mac.
**QC7 A write's answer.** A write never takes a kept answer as its input (KS5). When it answers, what it changed is
updated in the client: its answer is written with `setQueryData` when it has the key's shape (`saveSettings` →
`settings()`; a decision's answer row → `form(item)`; a framing's row → `sessionView(s)` through `keepNewer`), else the
keys it changed are invalidated with `refetchType: 'active'` (a `reload()` after a write becomes that). A template write
(every command KV5 counts) also invalidates every kept `templateView(*)` with `refetchType: 'none'`, and the workspace
reads a part whose key is invalidated when its session opens (template edits announce no session change).
**QC8 The read guard (CR30·U4; the phone in CR31).** `cr30_read_guard.test.ts` classifies every exported function of
`apps/desktop/src/services/*.ts` (CR31: and of `phone/api.ts`) in exactly one of READ, ON_DEMAND, ACTION, HELPER, EVENT,
and refuses, in any `.ts`/`.tsx` file under `apps/desktop/src` outside `lib/query/`, `services/`, `test/` and
`__tests__/` (the Mac's list: also outside `phone/`; the phone's list: only inside `phone/`, outside `phone/query.ts`),
an import of a READ function (named, aliased, through a namespace import or an `import()`), or of
`commands` from `services/bindings`, unless `(file, name)` is in `ALLOW` with a non-empty reason; an `ALLOW` entry whose
import no longer exists fails too. The scanner is proven on planted sources in the same test (a guard ships with proof
that it can fail).
- **READ (the Mac):** `getForm`, `listDefinitions`, `getPreset`, `cameraStatus`, `cameraTakeBackAvailability`,
  `cameraSupportGet`, `cameraFtpPasswordGet`, `cameraFtpAddress`, `cameraFingerprintPending`, `cameraHelperLog`,
  `integrationKind`, `dimensionGuideGet`, `dimensionGuideFields`, `dimensionGuideDimensionUsage`, `dimensionGuideSetGet`,
  `dimensionGuideShots`, `searchItems`, `listItemTypes`, `conversationsSettingsGet`, `conversationsList`,
  `conversationsCounts`, `conversationsSessionBadges`, `conversationGet`, `conversationThread`, `conversationAttachable`,
  `illustrationsList`, `illustrationPointsGet`, `illustratorExamples`, `illustratorSettingsGet`, `getHealth`,
  `getAppPaths`, `historyGet`, `getRetentionDays`, `getSessionView`, `phonePairingsList`, `phoneServerStatus`,
  `labelsStatus`, `labelsList`, `labelsSummary`, `stockLocations`, `stockDefaultGet`, `itemStockGet`, `researchSpending`,
  `researchStatus`, `researchOverview`, `researchSecretsState`, `getRemote`, `publishPreview`, `publishPagePhotos`,
  `publishActivity`, `notificationsList`, `getSettings`, `templateRulesList`, `templateRuleFields`, `templateRuleKeys`,
  `sessionRow`, `listSessions`, `sessionsPage`, `activeSession`, `templateComparisonsList`, `getStorage`, `listStyles`,
  `writerStatus`, `writerSettingsGet`, `getTemplateView`, `listTemplates`, `getTemplate`, `savedPages`, `sourceField`,
  `researchMatches`, `lensResults`. **READ (the phone, CR31):** `session`, `sessionsPage`, `searchSessions`,
  `searchItems`, `sessionFields`.
- **ON_DEMAND** (an answer to a person's request that only the asking dialog shows, or one that must be fresh each time;
  never kept): `sessionDeletePreview`, `sessionFilesMisplaced`, `nextSku`, `searchItemsShop`, `readShopValues`,
  `labelsCheck`, `labelsPreview`, `writerPreview`, `cameraTestConnection`, `conversationsTest`, `illustrationRender`,
  `illustrationReferenceRender`; the phone's `hello`, `searchShop`, `newItem`. Every other export is ACTION, HELPER or
  EVENT (the implementer files each; the test enforces completeness).
- **ALLOW (starting entry):** `features/compose/ComposeMode.tsx` `getTemplateView` — the incoming framing is read as the
  input of a framing save (QC7: a write never takes a kept answer). Every other entry carries its reason.
**QC9 The phone's client (CR31).** `phone/query.ts`, QC1's settings (`networkMode: 'always'`: the phone reaches the Mac
over a Wi-Fi often without internet), its holder reset per page load and per test. (a) The phone's session view is
`pk.session()` under QC4, read by `SessionSync` through the client on the socket's `session` messages (SY3); (b) a socket
open (`sync.opened()`, SY3 rule 5) removes the kept view before its read, so a relaunched Mac's lower revisions are
taken; (c) the phone's shown session (its pending fold, PL, IA) is written to `pk.shown()` (QC5); (d) reads continue
while the phone reports offline; (e) the Sessions screen reads `pk.sessionsPage(n)`, shown at once and read again at
each open; (f) searches per text, kept `SEARCH_GC_MS`; (g) `hello`, `searchShop` and `newItem` are never kept (a kept
`newItem` would give two new items one SKU). The Mac answers these reads from its kept views (KV, CR28); nothing changes
on the wire.
**Invariant QC.** Every read of the window's data goes through one client per webview (the phone's page: its own), keyed
by what changes its answer; an answer that carries a revision is never replaced by an older one; the change messages are
listened to once per window and update every kept answer they affect, shown or not; an action's shown result is in the
client while it is pending; nothing is written from a kept answer.

### v16 notes on other contracts (2026-12-08, E14)
- **IA8 (view cache).** "Up to eight sessions" becomes KS1's bound of 100 per kind (CR29); the reading rule (show the
  remembered parts, read only when `revisionOf` holds a higher revision) is unchanged. The Mac's reads behind it are now
  served from KV when fresh (CR28).
- **SA2 (the phone's view cache).** Unchanged as a one-entry cache; `session_at` asks KV4 first (`view=kept`) and keeps
  the served view in the entry. SA3's bounds are unchanged; KV4 never serves a `Phone` part with `holds_until`.
- **DS2 (`master_plan_illustrator.md`, IC4).** "Up to 8 sessions" becomes KS1's bound (CR29); DS1, DS3–DS5 unchanged.
  The orchestrator folds the line into `master_plan_illustrator.md` (this round does not edit it).
- **DF2 (CR12).** Unchanged for a request that holds: the open returns once the target is stored; an overtaken request
  now returns at once too (OW3), where it waited for the switch in progress only to be skipped.

### v17 notes on other contracts (2026-12-08, E14 second and third amendments)
- **IA8 (view cache; replaces the v16 note).** The view cache is the client's `sessionView` / `templateView` keys (KS1),
  kept for the life of the window with no bound; the reading rule (show the kept parts, read only when `revisionOf`
  holds a higher revision) is unchanged, and a part whose key was invalidated by a template write is read too (QC7). The
  remembered rows are the `sessionRow` keys.
- **DS2 (`master_plan_illustrator.md`, IC4; replaces the v16 note).** "Up to 8 sessions" becomes "kept for the life of
  the window in the client (`drawings(s)`, KS1)"; DS1 (one read per open, shared by the open and the strip; the newest
  read wins) and DS3 (drawings loaded ahead once per path) unchanged. The orchestrator folds the line into
  `master_plan_illustrator.md` (this round does not edit it).
- **ML4.** "CR29's `useKept`" reads "the window's query client" (`from=kept` when a screen's first data came from a key
  the client kept, KS2). ML4 is otherwise unchanged (CR28 is not re-planned).
- **IA2 / IA5.** Unchanged; QC5 adds only where the shown result is put (the client), not how it is made.
- **SY3 (the phone).** Unchanged; QC9 (b) makes rule 5 (a socket open starts over) also forget the kept view's revision.
- **MC-L3.7, MC-L1.6 (labels).** Unchanged rules; their reads go through the client (KS3, QC3).

### DB — The app's database stays fast as it grows (v18, 2026-12-09; book 11 "The app's database stays fast as it grows", rules 1–5; changelog E15; CR32)
**DB1 Every frequent question answered by an index (rule 1; CR32·U1).**
(a) **The indexes** are §4.27's: 023 for tables a numbered migration made, the ensure step for a table an ensure step
makes (on a fresh database those tables do not exist when the numbered migrations run). `ensure_view_indexes` is
deleted with its call; its two indexes are in 023 (`IF NOT EXISTS`: a database that has them opens unchanged).
(b) **`023_query_indexes.sql`** holds only `CREATE INDEX IF NOT EXISTS` lines; no table, column or row changes; 001–022
are not edited.
(c) **The claim's two forms.** `job_due(now, Some(k), excluded)`: when `k` is in `excluded` it answers `None` without a
query (today's answer); else `SELECT id FROM jobs WHERE kind=?2 AND status='queued' AND next_attempt_at<=?1 ORDER BY
next_attempt_at,id LIMIT 1`. `job_due(now, None, excluded)`: `SELECT id FROM jobs WHERE status='queued' AND
next_attempt_at<=?1 AND kind NOT IN (SELECT value FROM json_each(?2)) ORDER BY next_attempt_at,id LIMIT 1`. Then, in the
same transaction, the row becomes `running` and is read, as today. The job picked is today's for every input.
(d) **What the check collects.** Roots: `crates/core/src`, `crates/infra/src`, `crates/integrations/src`,
`crates/research/src`, `apps/desktop/src-tauri/src` (not `crates/research-tool`: a dev tool that reads an export, never
the app's database; not `crates/illustrate`: no SQL; not `crates/testkit`: tests). Every string literal, in code and
inside macro token streams (parsed with `syn`), whose text, trimmed, starts with `SELECT `, `INSERT `, `UPDATE `,
`DELETE `, `WITH ` or `REPLACE ` (upper case, as the code writes SQL), except inside an item carrying `#[cfg(test)]`. A
format string's `{NAME}` (a bare identifier) is replaced by the text of a `const NAME: &str = "…"` of the same file;
`{{` / `}}` become braces; any other placeholder leaves the statement **unresolved**. A literal is split at `;` outside
quotes; each non-empty part is one statement. A statement is identified by (its file relative to the repository root,
its text). A statement unresolved or that SQLite refuses to prepare is **unexplained**: it passes only when
`UNEXPLAINED` lists it with a reason; nothing is skipped silently.
(e) **The database.** `SqliteStore::open` plus `psm_research::schema::ensure` in a TempDir, then seeded in one
transaction with recursive CTEs to a year's size: `sessions` 3,000, `items` 3,000, `photos` 60,000, `jobs` 400,000
(queued and running ≤ 1 %, the rest `done` / `failed` over the job kinds), every other `GROWING` table ≥ 1,000 rows; then
`ANALYZE`; plans asked on a second connection. Every table of the schema is in exactly one list, with a reason:
`GROWING` (grows with work; starting list: `jobs`, `photos`, `sessions`, `items`, `item_links`, `photo_links`,
`compositions`, `raw_state`, `photo_places`, `photo_denials`, `attribute_values`, `publish_runs`, `publish_items`,
`publish_item_stock`, `notifications`, `item_retention`, `archived_images`, `item_stock`, `item_remote_titles`,
`camera_exposures`, `camera_deliveries`, `quick_pictures`, `held_framings`, `capture_events`, `saved_pages`,
`conversations`, `conversation_messages`, `research_runs`, `research_steps`, `research_calls`, `research_call_costs`,
`research_outbound`, `research_stage_outputs`, `research_feedback`, `writer_findings`, `illustration_drawings`,
`illustrations`, `illustration_links`, `illustration_taps`, `session_template_rules`) or `SETTLED` (bounded: `settings`,
the attribute schema and saved values, shooting templates and their rules, the dimension guides, `phone_pairings`,
`conversation_sync`, `session_changes` (deleted at publish: bounded by the open sessions)). The implementer completes the
lists (e.g. `conversation_outbox`) with a reason each.
(f) **A finding.** For each explained statement, every row of `EXPLAIN QUERY PLAN`: a detail that starts with `SCAN `
whose object, after the statement's aliases are resolved (`FROM` / `JOIN <table> [AS] <alias>`), is a `GROWING` table,
whatever follows (`USING [COVERING] INDEX …` included: a full index walk reads every row) → kind `scan`; a detail that
contains `AUTOMATIC` (any table) → kind `automatic`. A `SCAN` of a CTE, a subquery, `json_each` or a `SETTLED` table is
no finding.
(g) **Allowed on purpose.** `ALLOWED` entries carry a kind: `List` (a list shown on purpose; the screen named, e.g. the
Sessions page's sessions), `Start` (runs once per start, or once ever behind a flag, e.g. `mark_previews_stale_once`),
`Housekeeping` (DB4's size line and DB2's own walk, in the housekeeping thread), `Report` (a total over every row shown
on purpose, e.g. the spending's Total). Nothing the app asks during work (an arrival, a render, a job claim, a screen's
view, an action, a phone route) is allowed: it gets an index, or a rewrite where no index can serve it as written. Every
`ALLOWED` and `UNEXPLAINED` entry matches exactly one collected statement (a stale entry fails).
(h) **The report** (stdout): the counts of (§4.27's line), then each finding (file, kind, table, the detail), each allowed
and unexplained statement with its reason.
**Invariant DB1.** On a year-sized database, no statement the app's code holds reads a whole growing table or builds an
automatic index, except the listed ones with their reasons; a new statement or table that breaks this turns the suite red.

**DB2 Jobs kept only as long as they are useful (rule 2; CR32·U2).**
(a) **Removable:** a `jobs` row with `status` `done` or `failed`, `updated_at < now − CLEAR_AFTER_MS` (two weeks; a row
exactly two weeks old stays), and no keep rule of (c).
(b) `queued` and `running` rows are never removed.
(c) **Keep rules.** A session is **settled** when `published_at IS NOT NULL AND change_seq <= published_seq` (published
and unchanged since; the Unassigned never is). **K1** a `render_export` row whose target `session:<id>` names an
existing session that is not settled (looked up by `id = CAST(substr(target, 9) AS INTEGER)`, so the primary key
answers). **K2** a `render_export` row whose id is the value of a setting `publish_export:<item>` (publishing reads it
by id). **K3** a `publish_step` row whose target names a publish item at a step other than `done` and `cancelled`.
**K4** the newest row (highest id) of its (kind, target) when the target is the `raw_path` of a photo of a session that
is not settled.
(d) **Small batches.** The walk goes by id: each acquisition (one transaction) examines the next `CLEAR_BATCH` (500) rows
after the last examined id, whatever their status, deletes the removable ones among them, commits and releases the
connection; `keep_going()` is asked before each next batch (`false` ends the walk); the walk ends after the highest id.
`capture_events` is walked the same way after `jobs`; its removable rows are those with `received_at < now −
CLEAR_AFTER_MS` (no reader needs an old hook row). The answer is `Cleared { jobs, capture_events, batches }`.
(e) **Nothing else is cleared** (no `VACUUM`: the file keeps its size and SQLite reuses the freed pages).
(f) **The hash question at an arrival** (`arrival_insert`): a `hash` job is queued for file F unless a photo of F has a
`raw_hash` or a `hash` job of F is `queued` or `running`. No reader asks whether a job ever existed.
(g) **`requeue_failed_jobs`** is unchanged and has no production caller. A failed row it could still find for a photo of
an open session is that photo's newest of its kind (K4); a cleared one belonged to a settled session or was an older
attempt, so nothing it would retry is lost.
**Invariant DB2.** Every reader of a job row (by id, or by kind and target) reads a `queued` or `running` row, a row at
most two weeks old, or a row K1–K4 keep; nothing the clearing removes is read again.

**DB3 A retry does not add a row (rule 3; CR32·U2).** `new_render_job(raw, now)`, in one transaction: the newest
`render_preview` row of `raw` whose status is `done` or `failed`, if any, becomes `status='running', error=NULL,
updated_at=now` (other columns as they are) and its id is answered; otherwise a new `running` row is inserted as today.
A `queued` row (a worker's order) and a `running` row (held by the job runner, or an attempt in flight) are never reused:
the runner would mark a held row `done` while its render is still out. The answer travels as today
(`RenderCompletion.tracking_job_id`; `finish_render_job`, `expire_renders`, `refused_renders`). `render_master`,
`render_output` and `render_export` rows are unchanged (each belongs to one export run).
**Invariant DB3.** A file's retried renders add no `render_preview` row once one of its attempts has finished.

**DB4 SQLite kept in shape (rule 4; CR32·U3).**
(a) **At open** (`open_with_default_shape`): after `journal_mode=WAL`, `synchronous=NORMAL`; after the migrations and
the ensure steps, `PRAGMA analysis_limit=1000` and `PRAGMA optimize=0x10002` (SQLite's advice for a connection that
lives long; the meaning of `0x10002` needs SQLite ≥ 3.46: the implementer reads `rusqlite::version_number()` once and
stops and reports if it is older).
(b) **The housekeeping thread** `db-housekeeping` (`housekeeping::start`), started by the App when `run_startup`, after
`kept::start`: it looks every `HOUSEKEEPING_POLL` at its stop flag; its first pass runs once `ready()` answers `true`
(the App passes `KeptViews::is_ready`, true once `kept.ready` was written) or `HOUSEKEEPING_READY_WAIT_MS` after its
start by the clock, whichever is first; then a pass whenever `clock.now_ms()` reaches the previous pass's start +
`HOUSEKEEPING_EVERY_MS`. Its passes ask `keep_going = !stop`; it ends when the stop flag is set; `App::shutdown` joins
it.
(c) **A pass** (`housekeeping::pass`): `db.size jobs=<n> photos=<n>` (`db_size`, before), `clear_finished(now,
keep_going)`, `optimize()` (`PRAGMA optimize`), `db.cleared jobs=<n> capture_events=<n> ms=<n>` (`ms` = the clearing's
time). A failing step writes `db.housekeeping_failed error=<text>` and ends the pass; the next one is a day later.
**Invariant DB4.** The clearing never runs before the kept views are ready (or two minutes have passed), never on a
screen's or a job runner's thread, and never holds the connection for more than one batch.

**DB5 Measured (rule 5; CR32·U3).**
(a) The lines of DB4 (c).
(b) **A slow claim.** `timing::scope_slow(label, work_ms, f)` is `scope(label, f)` with a work threshold: a guard dropped
inside it writes `store.slow` when its work ≥ `work_ms`, or its wait ≥ `STORE_SLOW_MS` (the wait threshold is
unchanged: a claim queued behind a view build is not the claim's cost). The innermost `scope_slow` wins; outside any,
work keeps `STORE_SLOW_MS`. `job_due`'s acquisition runs inside `scope_slow("job_claim", JOB_CLAIM_SLOW_MS, …)`. The
line's format is ML1's.
**Invariant DB5.** A job claim that works 5 ms or more leaves one `store.slow … scope=job_claim` line; every pass leaves a
`db.size` and a `db.cleared` line (or `db.housekeeping_failed`).

### v18 notes on other contracts (2026-12-09, E15)
- **ML1.** Unchanged, except a scope may lower the work threshold (`scope_slow`, DB5 (b)); only `job_claim` does.
- **KV2.** Unchanged; `KeptViews::is_ready()` reads the flag that `kept.ready` is written with (DB4 (b)).
- **§3 Data.** CR32's indexes are the one numbered migration the book asks for (§3, CR32 bullet).
- **`master_plan_research.md` (research tables) and `master_plan_illustrator.md` (its tables).** Each gains the
  ensure-step indexes of §4.27; the orchestrator folds the lines (this round does not edit them).

### PD — Published sessions are not drawn on their own (v19, 2026-12-09; book `08D` §18 rules 1–2; changelog E16; CR33)
**PD1 The automatic trigger skips a published session (rule 1; CR33·U1).**
(a) **Published** = the session's `published_at IS NOT NULL` (its last publish confirmed, whatever changed since; the only
writer is the publish's completion, `crates/infra/src/sqlite/store.rs` `SET published_at=…`). `scan_session` reads it
once per scan of the session (`session_published`: `StoreTx::session(id).published_at.is_some()`), after
`session_guide` and before the redraws.
(b) **Automatic** = what the scan does without a person's request: the `draw` run of a candidate (DI5.2) whatever
brought the session into the scan (noted after an arrival or a change, a pending quiet timer, or the first turn of a
service, which scans every session with an item: the start-up scan), and the `place` run `redraw_lines` queues for a
changed spots line (GS.7 (b)). These are the only two automatic `queue_illustrate` callers (inventory: CR33 plan "What
planning found"). For a published session: no candidate is queued; its quiet timers are dropped
(`clear_timers(session_id, &[])`), so a timer started before the publish never fires; nothing is kept for later (a
session that is published stays published).
(c) `redraw_lines` gets `may_queue` = `illustrator.auto` **and** not published. Without it, a spots line with no answer
is handled exactly as with `auto` off today (08D §5.2): no `place` run, no spots call, the view recomposed with that line
unplaced (`needs_points`, "Show where …"), its lines snapshot written. It returns `withheld` = true when `auto` was on and
only publishing stopped the run.
(d) **A person's request is never stopped by PD1:** `illustration_draw`, `illustration_redraw`,
`illustration_use_other`, `illustration_send_back`, `illustration_tap_piece` queue as today on a published session,
and their runs deliver as today.
(e) **The no-call paths run as today on a published session:** `mark_out_of_date` (a view whose source photo changed
becomes `out_of_date` and, being automatic, is not redrawn: it waits for Redraw), `redraw_lines` without a run,
`redraw_values`, and Place points.
(f) **Logged once.** The first time in a service's life (`IllustratorLive.skipped_published`, in memory; an app run, or
until a settings save rebuilds the service) that a scan of a published session finds at least one candidate, or
`redraw_lines` returns `withheld`, one line `illustrator.skipped session=<id> reason=published` is written. Later scans of
that session write nothing. `auto` off writes nothing (nothing is withheld for being published).
**Invariant PD1.** No `illustrate` run is ever inserted for a session with `published_at` set except by one of (d)'s
actions; the no-call redraws of (e) are unchanged.

**PD2 A drawing's session change has its own kind (rule 2; CR33·U1).**
(a) `put_illustration(conn, row, change)` writes, exactly when today's condition holds (the row's `webp_sha` is a new
`Some` and the session's `published_at IS NOT NULL`), `change_seq+1` and one `session_changes` row whose kind is
`drawing` for `DrawingChange::Delivered` and `drawing_redrawn` for `DrawingChange::Redrawn` (the constants of §4.28,
bound as parameters), `raw_path` NULL, `at` = the row's `changed_at`. It never writes `app` any more.
(b) **The write path decides the kind, never an inference:** the result unit of a run (`run.rs`: `draw`, `correct`,
`place`, so Use other attempt and Draw on a drawn photo are new drawings too) passes `Delivered`; `store_redrawn` (the
value, line and points redraws, no call) passes `Redrawn`; the four callers that never write a new WebP
(`set_approved`, `illustration_remove`, `mark_out_of_date`, `illustration_use_other`'s approval clear) pass `Redrawn`,
which writes nothing for them. The argument is required so a future WebP writer must choose (fail closed: no default).
(c) Unpublished sessions: unchanged (no row, no `change_seq` change).
(d) Existing rows are never rewritten: `app` rows written by earlier builds (the three sessions of 2026-12-09) keep
saying "edited in the app" until their session is published again (book §18 last paragraph).
**Invariant PD2.** A drawing written to a published session leaves exactly one row of kind `drawing` or
`drawing_redrawn`, never `app`; `app` rows are written only by `record_change`'s app edits.

**PD3 The reasons counted (rule 2; CR33·U1–U2).** `published_changes` adds, over the rows with `seq > published_seq`:
`new_drawings` = `COUNT(*)` of kind `drawing`; `drawings_redrawn` = `EXISTS` of kind `drawing_redrawn`. `app_edits`
reads only `app` rows (unchanged), so a drawing no longer sets it; `unrecorded` unchanged (any row past the publish is a
recorded reason). Both reads are served by `session_changes_session (session_id, seq)`. `PublishedChangesResponse` carries
both fields; `changeReasons` words them (§6 v19).
**Invariant PD3.** A published session changed only by drawings shows only the drawing reasons; one changed by an
earlier build's drawing `app` row still shows "edited in the app".

### v19 notes on other contracts (2026-12-09, E16)
- **`master_plan_illustrator.md` DI5.2** (trigger): "and the session is not published (PD1)" joins the conditions of
  the `draw` run; the scan of a published session drops its quiet timers. **DI5.6:** "with `auto` the new photo follows
  DI5.2" — so not for a published session (it stays `out_of_date` until Redraw). **GS.7 (b):** the `place` run needs
  `auto` and an unpublished session. **PB.6:** the kind is `drawing` / `drawing_redrawn` (PD2), not `app`. **§4.8:** the
  line `illustrator.skipped session=<id> reason=published`. The orchestrator folds these lines (this round does not edit
  that file).
- **A10 (book `07` "Dirty"; guide 01's Session row).** Two more reasons beside new photos, Capture One edits and app
  edits; "Keep as published" and the republish are unchanged (they remove rows by `seq`, whatever the kind).
- **DB1 (CR32's plan check).** `session_changes` stays `SETTLED`; PD3's two reads use its existing index. Nothing is
  added to the check's lists.

### LC — Lengths are decimal fields in centimetres; extensions are a list (v20, 2026-12-09; book `08D` §19 rules 1–5; changelog E17; CR34)
Book §19 decides what the owner sees; this section fixes what fails silently: the list's canonical form and comparison,
what counts as a guide length, the field change's snapshot rewrite, the parts question and placement, and when a count
change asks again.

**LC1 The `decimal_list` core type (rule 3; CR34·U1).**
(a) `CoreType::DecimalList`, stored as `"decimal_list"` in `attribute_definitions.core_type` (free text). It is a form
field of the group the type map gives today (Details). Nothing else about existing types changes.
(b) **Type map.** `list.number_decimal` → `DecimalList`, `writable` = the access rule every writable type uses today.
`list.number_integer`, `list.dimension` and every other `list.*` not mapped today stay `Reference` (read-only).
(c) **Validations.** `core_definition` gives `list.number_decimal` `{"min": canonical_decimal(min), "max":
canonical_decimal(max)}`, each key present only when the shop has it (the shop's `"0.0"` → `"0"`). `number_decimal`
keeps `{}` (a minimum on single decimals is not part of E17).
(d) **From the shop** (`from_platform_string`): the string is parsed as JSON. An array → each element: a JSON string kept
as it is, a JSON number → its decimal text (`25.5` → `"25.5"`, `30` → `"30"`), anything else makes the whole value
`{"verbatim": s}`; not an array → `{"verbatim": s}`. The result then goes through `canonicalize` like every value.
(e) **Canonical form** (`canonicalize(DecimalList, definition, raw)`): `raw` must be a JSON array of JSON strings; each
string must be a decimal (`canonical_decimal` accepts it: digits, one optional dot, an optional leading minus; no comma,
no exponent); each entry becomes `canonical_decimal(entry)`; order and duplicates are kept. `[]` → `[]` (stored as an
empty value: `is_empty_json` is true, so it is "no value"). Bounds: an entry below `min` or above `max` (inclusive,
compared as decimals) makes the value `Invalid`. Not an array, an entry that is a JSON number, or an entry that is not a
decimal → `Invalid`. An invalid value is stored verbatim with `valid` false (MC-9, as every type).
(f) **To the shop** (`to_platform_string`): `canonical.to_string()`, a JSON array of decimal strings (`["25","25"]`).
(g) **Comparison.** `sameness` and `write_set` compare canonical forms: the shop's `["50.0","50.0"]` and the local
`["50","50"]` are the same value (no write). A list differs from another when the canonical arrays differ (order and
count count).
(h) **Clearing** follows tags: emptying the field clears the local value (the form's existing rule); with no local value
`write_set` sends nothing for the key and the shop keeps its list (M20: never clear a key without a local value).
(i) **No defaults.** `takes_no_default` includes `DecimalList`: no template default value, no saved value
(`saved_value_add` refuses with `InvalidValue`), no preset in the form.
(j) **Exhaustive matches.** Every exhaustive `match` on `CoreType` gets a deliberate `DecimalList` arm; where a
wildcard `_` already covers it, the implementer checks that the wildcard's behaviour is what LC names, and adds an arm
where it is not.
(k) **Never filled by AI** (rule 3): research's `map_output` fails it with `research does not fill this kind of field`;
the search window and research's fill picker never offer it (LC8 (g)).
**Invariant LC1.** A shop list read, stored and published back unchanged is never written (canonical forms equal); a
list is never sent when the local value is absent.

**LC2 Conditions on a list (rule 3; CR34·U1).**
(a) `fits(DecimalList, t)` is true for `any_of` and the six number tests (`is`, `at_least`, `at_most`, `between`,
`greater_than`, `less_than`) and false for every other test.
(b) `holds` on a list: a number test holds when **any** entry passes it (each entry tested with today's per-number rule);
`any_of` holds when any entry equals any of the condition's values **as numbers** (`50` = `50.0`); an empty list or no
value passes none.
(c) The template-rule validation treats `decimal_list` as a number kind without a unit (as `decimal` is); TS
`NUMBER_KINDS` gains `'decimal_list'` (so `testsOf` offers the number tests and `any_of`).
**Invariant LC2.** A condition on a list is true exactly when one entry satisfies it.

**LC3 Which fields are guide lengths (rules 1–2; CR34·U2).**
(a) **Eligible fields** of a guide (`fields()`, every add path and the field change) = `dimension` fields with
`unit_lengths_dmm` (as today) **plus** every `decimal` and `decimal_list` field. `EligibleDimensionField` carries the
`core_type`.
(b) **A guide length** = a `decimal` or `decimal_list` field whose key is the `attribute_key` of a dimension of **any**
guide: any item type, the Original (`dimension_guide_dimensions`) or a set's own dimension
(`dimension_guide_set_dimensions`). One read, `guide_length_keys()`, a `UNION` of the two tables joined to
`attribute_definitions` on `core_type IN ('decimal','decimal_list')`.
(c) **The mark.** `form_get` sets `definition.validations["length_cm"] = true` on each guide length's definition in the
form it returns (never stored; a Dimension field is never marked). This one seam feeds the form's `cm` (LC8 (d)–(e)),
research's field class and descriptor (LC9) and the writer (LC9 (e)), which read the form's definitions.
**Invariant LC3.** A decimal field no guide uses stays an ordinary number everywhere.

**LC4 Changing a dimension's field (rule 2; CR34·U2).**
(a) `dimension_field(id, key)` (Original) and `set_dimension_field(set_id, id, key)` (a set's own dimension) change the
dimension's `attribute_key` only.
(b) **Kept:** the dimension's id, position, hint, required flag and every line keyed by its id: the Original's lines, set
lines and set changes (all key by the dimension id, never its field).
(c) **The label:** when the stored label equals the old field's label (or is `None`), it becomes `None` (the row then
shows the new field's name); any other label is kept.
(d) **Refusals** (nothing changes): the key is already another dimension's of the same guide (the Original's, or for a
set, the effective guide's) → `InvalidValue("duplicate dimension <key>")`; the key is not eligible (LC3 (a)) →
`NotADimensionField(<key>)`; the same key → Ok, no change.
(e) **No redraw by itself.** In the same store transaction, every `illustrations` row whose view has a line of this
dimension (`view_id` in the guide's views with such a line, for every set; read through `illustrations_view`) has its
`values_snapshot` rewritten: the old key's entry removed, and an entry for the new key = `lengths::snapshot_value` of the
item's current value of the new field (no entry when it has none). Nothing else of the row changes (`webp_sha`, `state`,
`approved`, `geometry`, `human_points`, `changed_at`), no `session_changes` row and no `change_seq` change are written,
and nothing is queued. So the next scan's `redraw_values` finds shown = stored and leaves the drawing as it is; the next
change of the new field's value redraws it (DI5.7) with the new number.
**Invariant LC4.** A field change alone never changes a delivered drawing, its approval, or a published session's
reasons.

**LC5 The number on a line (rule 1; CR34·U2).**
(a) **Snapshot shapes** (`snapshot_value`): a Dimension field `{value, unit}` (as today); a `decimal` its canonical
string; a `decimal_list` its canonical array when it has at least one entry (`[]` → no entry).
(b) `values_now` keeps these shapes for the dimension keys of the view.
(c) **Label.** A decimal is centimetres: `cm_label(value × 100 tenths-of-mm per cm, …)` gives "120 cm", "45.5 cm" (08D
§5.4: one decimal, a trailing `.0` dropped); `label_for` never answers "unknown unit" for it and never reads the
field's unit lengths.
(d) A non-parts line of a list dimension (an existing line kept by LC6 (b)) shows the **sum** of the entries; a parts
line of a single-decimal field draws one segment (its one entry).
**Invariant LC5.** No guide length is drawn in another unit or with a unit looked up.

**LC6 The repeated-parts line (rule 4; CR34·U3).**
(a) **Spec.** `{"rule":"parts","part":<name>,"total":<bool>,"side":…,"row":…,"direction":"straight","flip":false}`.
Validation: `part` trimmed, not empty (`a part needs a name`), at most 40 characters (`a part name is at most 40
characters`); `direction` must be `straight` (`repeated parts are straight`).
(b) **Which dimensions.** `parts` only on a `decimal_list` dimension (`repeated parts need a list field`); a
`decimal_list` dimension's new line or changed spec must be `parts` (`a list field is drawn as repeated parts`). Lines
that exist are never rewritten. `line_add` of a list dimension makes `parts` with `part` = its shown name lower-cased,
one trailing `s` dropped ("Extensions" → `extension`), `total` false, side top, the next free row on top.
(c) **Entries.** `m` = the entries of the item's list (LC5 (a)); `m` = 0 → the line is not drawn and the view does not
wait for it (no question, not "needs points").
(d) **The question** (one spots call per drawing, MC-DI4): when some parts line of the drawing has `m ≥ 1` and some part
has no human points, the input text gains one line per such line, `Parts: <part> — along the <side>, <order>` (`<order>`
= `left to right` for top/bottom, `top to bottom` for left/right), after the spots names; the instruction gains one
sentence (§6 v20). The count is **not** sent (the answer is an independent check). The schema `spots_schema()` becomes
`{points: [...as today], parts: [{name, side, found: [{start_x, start_y, end_x, end_y}]}]}`, strict, every property
required. A call is made when there are spots names **or** parts questions. The committed unit stores `{"answers":
<points>, "parts": <parts>}`; a unit without `parts` (earlier runs, the fakes' recorded answers) reads as no parts found.
(e) **Accepting.** Each found part's two points pass the existing point acceptance (inside the drawing with the 0.02
tolerance); a part with a rejected point is dropped. The kept parts are sorted by their start along the side's axis (x
for top/bottom, y for left/right); a part whose end is before its start on that axis has its ends swapped.
(f) **Placement** (`place_parts`): with human points for **every** part 1..m → placed from them (each part `i` from its
human key); otherwise with model parts: found `n` = m → placed, part `i` from the `i`th sorted part unless part `i` has
human points (humans win per part); `n` ≠ m → `Count{found: n, wanted: m}`; none found or the call could not run →
`NotFound`; no outline → `NoOutline`. Each part's segment lies on the line's side at its row (the engine's offset rule
for a straight line), from the part's start to its end projected on the side's axis.
(g) **Drawing.** Every segment of a line is one `DrawnLine` with `group` = the line id (text) and its entry's label;
`stacked_rows` treats a group as one line (its segments share a row and never push each other). With `total` on, one more
`DrawnLine` with `total` true, label = `cm_label` of the sum of the entries, from the first segment's start to the last
segment's end, on the group's row + 1.
(h) **Geometry.** A parts line's entry in the drawing's geometry: `{"line_id", "rule": "parts", "parts": [{"a", "b",
"origin"}...], "model_parts": [{"start", "end"}...] | null}`; unplaced: `"unplaced": "parts_count:<n>:<m>"` or
`"parts_not_found"` (or the existing no-outline value).
(i) **The card.** A drawing with a parts line in `Count` → `needs_points`, reason `Found <n> <plural(part, n)>, the field
has <m>`; in `NotFound` → `needs_points`, reason `Show where each <part> starts and ends`. Other lines are drawn as
today; a view's first unplaced line (in line order) gives the reason, as today.
(j) **Plural** (`plural(part, n)`): `n` = 1 → the part as it is; otherwise: ends in `s`, `x`, `z`, `ch`, `sh` → + `es`;
a consonant + `y` → `y` → `ies`; ends in `fe` → `ves`; ends in `f` → `ves`; else + `s`.
**Invariant LC6.** A count mismatch never draws a guessed part; every segment's number comes from the field (HD1).

**LC7 Points, redraws and the strip (rule 4; CR34·U3–U4).**
(a) **Human points per part**, key `"<line_id>:<i>"` (1-based); a non-parts line keeps the key `"<line_id>"`. Set and
reset take `part: Option<u32>` (`None` for a non-parts line; `Some(i)` with `i` in 1..=m, else `InvalidValue`).
Humans are never removed by a redraw (HD3); stale part keys (i > m) are ignored, not deleted.
(b) **Place points** lists a parts line once per part, `part` = `i`, name `<Part> <i>` (the part name with its first letter
upper-cased), its ends as `a` (start) and `b` (end), origin as the geometry says.
(c) **Value changes** (`redraw_values`): when only the entries' values changed (same `m`) → recompose with the stored
parts, no call. When `m` changed → the stored `model_parts` of that line are dropped (set to null) and, if `may_queue`
(CR33's: `auto` **and** not published), one `place` run is queued (the spots call with the parts question); otherwise the
view is recomposed with the line unplaced (`NotFound`, unless humans cover every part) and `withheld` = true when `auto`
was on and only publishing stopped it (PD1 (c), (f): the log line). `scan_session` passes its `may_queue`.
(d) A `place` run's delivery follows DI2.7 (human > model) and PD2 (`Delivered`).
(e) **The strip's caption** (`IllustrationCard.captions`): one text per parts line of the view whose list has entries,
`<dimension name>: <cm_label(e1)>, <cm_label(e2)>, …` in entry order; none otherwise.
**Invariant LC7.** A changed count never keeps a model part from the old count; a value-only change never calls the model.

**LC8 Screens (rules 1–4; CR34·U2, U4, U5).**
(a) **Settings → Dimensions:** the "Add dimension" picker offers every eligible field (LC3 (a)); each dimension row has a
"Field" select (`aria-label` `Field of <name>`) listing its current field and every eligible field not used by another
dimension of that guide; choosing one calls the field change (LC4).
(b) **The line editor** of a list dimension offers the one rule "Repeated parts" with "Part name", "Side", "Show the
total" (no direction, no flip); the preview draws three segments (and a total). Summary `Repeated parts · <part> ·
<side> · row <r+1>` + ` · total` when on.
(c) **Place points** lists the parts by name; a part's handles are `<Part> <i> · start` and `<Part> <i> · end`; Done
saves the moved part only (`illustrationPointsSet(id, line_id, i, a, b)`).
(d) **The form's list editor** (`DecimalListInput`): one box per entry, in order (`<label> entry <i>`), "Add" at the end
(`Add an entry to <label>`), a remove button per entry (`Remove entry <i> of <label>`); a comma typed is read as a dot;
an entry below `min` / above `max` shows `At least <min>` / `At most <max>` and is not written; `cm` beside each box when
`length_cm`; removing the last entry clears the field (as `TagsInput` does).
(e) `DecimalInput` shows `cm` after the box when `length_cm`.
(f) `takesPresets` and Customize's `NO_DEFAULT` exclude `decimal_list`.
(g) The search window's `NOT_FILLABLE` and research's fill picker (`researchFillable`) exclude `decimal_list`; the
writer's field list keeps it.
(h) The rule editor's `NUMBER_KINDS` includes `decimal_list` (LC2 (c)).
(i) **The phone:** `kind_of(DecimalList)` = `"decimal_list"`; StartStep shows one decimal box per entry with Add and
remove, comma read as a dot, and sends the array (canonical text entries) or `null` when no entry is left.

**LC9 Research and the writer (rules 3, 5; CR34·U6).**
(a) `field_class`: a guide length (`definition.is_length_cm()`) of kind `decimal` is `Measured`; a `decimal_list` is never
offered (LC1 (k)).
(b) **Request.** Its descriptor gains `"length_cm": true` (only for guide lengths, so other fields' descriptors are
byte-for-byte as before); its value schema is the measurement object (`value` number or string, `unit` in `mm`, `cm`,
`m`, `in`), as a Dimension's is.
(c) **Answer.** `map_output` for a guide length takes only a measurement and converts it to cm by MC-A2's factors in
tenths of a centimetre, half-even, then `canonical_decimal` (47 in → `"119.4"`, 1.2 m → `"120"`, 455 mm → `"45.5"`); a
bare number or another unit fails (`expected a measurement`, as a Dimension's does).
(d) A `decimal_list` always fails (`research does not fill this kind of field`).
(e) **The writer's facts:** a guide length's value is written with `cm` (`120 cm`); a guide-length list its entries
joined `, `, each with `cm` (`50 cm, 50 cm`); any other list its entries joined `, ` (`1, 2`). The label is the field's.
**Invariant LC9.** A length is never stored as found in another unit; the writer never states a guide length without
`cm`.

### v20 notes on other contracts (2026-12-09, E17)
- **`master_plan_illustrator.md` DI1** (the guide): eligible fields per LC3 (a); a dimension's field may be changed
  (LC4); the rule `parts` joins `extent`, `gap`, `spots` (LC6 (a)–(b)). **DI2** (placement and geometry): LC6 (f)–(h);
  human points key per part (LC7 (a)). **DI4** (spots): the parts question in the same call (LC6 (d)–(e)). **GS** (guide
  screens): LC8 (a)–(b). **PP** (Place points): LC7 (b), LC8 (c). **DI5.7** (value redraw): LC7 (c). The orchestrator
  folds these lines (this round does not edit that file).
- **Evidence.** The shop's `list.number_decimal` shapes (value and validation, the read of 2026-12-09) belong in
  `docs/intention/evidence/`; the orchestrator folds them.
- **CR11's NC / CR19's number conditions.** Unchanged for every existing kind; LC2 adds the list.
- **PD (CR33).** LC7 (c)'s run is automatic and passes `may_queue`; PD1's invariant holds.
- **DB1 (CR32's plan check).** LC3 (b) and LC4 (e)'s statements read `SETTLED` tables or use existing indexes
  (`illustrations_view`; `attribute_values`' key). Nothing is added to the check's lists.

### ES — The exported drawing's shape (v21, 2026-12-09; book `08D` §20 rules 1–5; changelog E18; CR35)
Book §20 decides what the owner sees; this section fixes what fails silently: the frame's arithmetic, where the shape a
drawing was composed with is recorded, how a change is noticed, and which drawings a change may recompose.

**ES1 The frame (rules 1–2; CR35·U1).**
(a) `ComposeOptions.frame` (`Frame::AsDrawn` by default, so the engine's CLI and its other callers compose exactly as
today; HD7: the engine knows ratios, never the setting). `AsDrawn` is today's `compose`, unchanged.
(b) **The frame's size** for `Ratio { width: w, height: h }` at `max_edge` E: `w ≥ h` → (E, round(E·h/w)); `w < h` →
(round(E·w/h), E); `round` = `f64::round` (half away from zero), at least 1. At E = 1600: 1:1 → 1600 × 1600, 4:5 →
1280 × 1600, 2:3 → 1067 × 1600, 3:4 → 1200 × 1600, 4:3 → 1600 × 1200, 3:2 → 1600 × 1067.
(c) **The fit.** The canvas is today's (drawing + `canvas_margin` on every side: w_c × h_c). With (F_w, F_h) the frame's
size, `s = min(F_w / w_c, F_h / h_c)` and the fitted long edge `L = floor(max(w_c, h_c) · s + 1e-9)` (at least 1). The
composition is made **exactly as `AsDrawn` makes it with `max_edge = L`** (resize, palette snap, line layer at the same
scale, labels and halo; size i_w × i_h, each ≤ the frame's side) and placed at (`(F_w − i_w) / 2`, `(F_h − i_h) / 2`),
integer division, on a fully transparent F_w × F_h image. Nothing is cropped; the piece, its lines and its numbers move
together (one image), so no label leaves its line; their size relative to the piece is today's.
**Invariant ES1.** A framed output is a transparent frame of exactly the frame's size holding the As drawn composition
at the fitted edge, centred, pixel for pixel.

**ES2 The setting (rule 1; CR35·U1).**
(a) `illustrator.export.shape`, one of `1:1` (shipped default), `4:5`, `2:3`, `3:4`, `4:3`, `3:2`, `as_drawn`; read live
through `illustrator_settings()` like every illustrator field (book §5.2); the slot stays in the no-rebuild list.
(b) `ExportShape::frame`: `1:1` → `Ratio{1,1}`, `4:5` → `Ratio{4,5}`, `2:3` → `Ratio{2,3}`, `3:4` → `Ratio{3,4}`, `4:3` →
`Ratio{4,3}`, `3:2` → `Ratio{3,2}`, `as_drawn` → `AsDrawn`. The long edge stays 1600.
(c) **Validation** (`IllustratorSettings::validate`): `export`, when present, must be an object (`export must be an
object`); `export.shape`, when present, must be one of the seven names (`export.shape must be one of 1:1, 4:5, 2:3, 3:4,
4:3, 3:2, as_drawn`).
(d) **Tolerant read** (`from_slot`): `export` is read per field like `style`; a damaged `export.shape` reads as `1:1` and
every other saved field is kept. No `DEFAULTS_VERSION` change and no `migrate_patch` change: a slot without `export`
reads `1:1`, which is the intended upgrade (ES4 recomposes the unpublished drawings once).
(e) **Settings → Illustrator** gets the row "Exported shape" after "Numbers" (§6 v21): a select of the seven choices; a
choice saves `{ "export": { "shape": <name> } }` through `illustrator_settings_save`; the select shows what the answer
holds; a refusal is shown and put back as the other fields' are.

**ES3 Every composition of a delivered drawing (rules 1, 3, 4, 5; CR35·U1).**
(a) `place::webp` and `place::compose_view` take the frame / shape as a **required** argument: no default in the research
crate, so a new composer must choose.
(b) The two composers of a delivered WebP read `illustrator_settings().export.shape` at compose time and pass it: the
run's result (`run.rs`; every run kind: Draw, Redraw, Send back, tap the piece, Use other attempt, a line change's `place`
run, a count change's `place` run) and `recomposed` (value redraws, line redraws, Place points, ES4).
(c) **The record.** `illustrations.export_shape` holds the shape the stored WebP was composed with. Every write of a
composed WebP writes it **in the same transaction** (`place::store_export_shape`: the run's result beside
`store_lines_snapshot`, and `store_redrawn`). A row written before CR35 reads `as_drawn` (the column default), which is
true: every earlier drawing was composed as drawn. A row without a WebP keeps whatever it has (it is never compared).
(d) **Not exports, never framed** (rule 5): `illustration_render` (KG.2's highlight render, for the tape later) and
`reference_render` (the guide's reference in Settings → Dimensions) pass `Frame::AsDrawn`. Keep as guide stores the
cleared drawing as today (no composition).
(e) **Published sessions** get the current shape at their next composition for another reason (a value change, Place
points, a person's Draw / Redraw / Send back, a line change), written with PD2's kinds as today (`drawing_redrawn`,
`drawing`). Nothing else of PD changes.
**Invariant ES3.** The stored `export_shape` always names the shape of the stored WebP; only the two renders compose as
drawn regardless of the setting.

**ES4 A change recomposes unpublished sessions without a call (rule 4; CR35·U2).**
(a) **Noticing.** The slot never rebuilds the service, so each `illustrator_scan` reads the shape once; when it differs
from `IllustratorLive.shape_seen` (`None` on a service's first turn), every session with an item joins this turn's scan
(the first turn's query), and `shape_seen` is set. When `shape_seen` was `Some`, one line `illustrator.shape_changed
shape=<new>`.
(b) **Which drawings.** In `scan_session`, after `redraw_values`, when the session is **not published** (PD1 (a)) and has
**no publish under way** (`publish_under_way`: its `latest_publish` exists and its step is `held`, `prepare`, `upload`,
`update` or `describe`), `redraw_shape` recomposes each illustration of the session that has a WebP, a state `to_check`,
`needs_check` or `needs_points`, a view in the session's effective guide, a drawing row, lines equal to its lines
snapshot (GS.7: a differing one waits for its `place` run), no queued or running run of its photo (that run composes in
the current shape), and a recorded shape (ES3 (c)) different from the setting. It runs whatever `illustrator.auto` says
(it makes no call, like the value redraws).
(c) **The recompose** places nothing again: the stored geometry (`placements_from_geometry`), the values of now,
`recomposed`, `store_redrawn(…, "shape")`. No call, no run, no spots question; `approved` and `human_points` kept; state
and reason as the compose gives (the same inputs as the last compose, so the same).
(d) **Unpublished sessions record nothing**: `put_illustration` writes no `session_changes` row and no `change_seq` for a
session with `published_at` NULL (PD2 (c)).
(e) **Idempotent**: a drawing whose recorded shape equals the setting is never recomposed; a later turn, a relaunch or a
rebuilt service with the same setting recomposes nothing.
(f) **A drawing that cannot be recomposed** (its drawing file missing or unreadable, or the compose fails) is skipped with
`illustrator.reshape_skipped illustration=<id> error=<e>` (warn); the next drawings and the rest of the session's scan
(the candidates) go on. It is tried again at the next scan of the session.
(g) **Never a published session** (rule 4): `redraw_shape` is not called for it, so the setting alone never writes its
WebP, a `session_changes` row or "Changed after publishing".
(h) **Not recomposed:** `out_of_date` (it would read as current), `failed`, `removed` and `drawing` rows; their next
drawing composes in the current shape (ES3 (b)).
**Invariant ES4.** After a turn that saw the setting, every `to_check` / `needs_check` / `needs_points` drawing of an
unpublished session with no publish under way, whose lines and photo are settled, has the setting's shape; no published
session's WebP or `session_changes` changed because of the setting.

**ES5 The card and the large view show the frame (rule 3; CR35·U2).**
(a) The transparency pattern (`checker`) is drawn on the drawing image's own box, never on its container: the card's
image `<name> drawing` and the large view's image `<name> drawing, large` carry `checker`; `.dimension-card-open` and
`.dimension-stage-body` (drawing shown) do not.
(b) CSS: `.dimension-card-open` centres its image (flex, `align-items` / `justify-content: center`), keeps
`aspect-ratio: 1` and a plain background; `.dimension-card-image` is `max-width: 100%; max-height: 100%; width: auto;
height: auto` (the image keeps its own ratio, so the pattern outlines exactly the exported frame); the large view's image
already sizes by its ratio (`max-width` / `max-height: 100%`).
(c) Unchanged: the faded look of `out_of_date` and `drawing` cards, Place points (it shows the drawing, not the export)
and the Keep as guide dialog.

### v21 notes on other contracts (2026-12-09, E18)
- **`master_plan_illustrator.md` §4.1** (`compose.rs`): `ComposeOptions` gains `frame` (ES1). **§4.5** (settings slot):
  `export.shape` (ES2). **DI5.7** (value redraw) and **GS.7** (line redraw): they compose in the current shape and record
  it (ES3). **§8 "Output size"**: the long edge stays 1600 px; the short edge follows the frame. The orchestrator folds
  these lines (this round does not edit that file).
- **PD (CR33).** ES4 is a no-call path like PD1 (e)'s; it never runs for a published session, so PD1's invariant and
  PD2's kinds are unchanged; a published session's later composition writes `drawing_redrawn` / `drawing` as today.
- **LC (CR34).** `drawn_view` and the parts segments are composed inside the frame like any line (ES1 (c)); LC7 (c)'s
  count-change path keeps its `place` run; a value-only change composes in the current shape.
- **DB1 (CR32's plan check).** `export_shape`'s read and write key by `(session_id, view_id)` (the table's unique index),
  as `lines_snapshot`'s do; `publish_under_way` uses the existing `latest_publish`. Nothing is added to the check's
  lists.

### LA — Lines across what they measure, extension lines at the piece, sum lines (v22, 2026-12-09; book `08D` §21 rules 1–4; changelog E19; CR36)
Book §21 decides what the owner sees; this section fixes what fails silently: where an extension line starts, where an
Across gap sits, what is stored and what an absent key means, a sum line's identity, value and redraws, and the
once-only switch with its recompose.

**LA1 Extension lines stop at the piece (rule 1; CR36·U1).**
(a) **The start.** For each end p of a placed Outside line with its point u on the dimension line (today's extension
`(p, u)`), with `len = |u − p|` and `dir = (u − p) / len`: sample s = 0, 1, …, floor(len); a sample is the pixel
(round(p.x + s·dir.x), round(p.y + s·dir.y)) of the drawing's mask (`round` half away from zero; outside the mask counts
as transparent). With s* the largest sample that is opaque, the extension starts at `p + dir·(s* + g)`; with no opaque
sample, at `p + dir·g`. When `s* + g ≥ len` the end has no extension line.
(b) So an end outside the outline starts at end + gap, and an end inside starts at the last piece pixel on its way out
plus the gap: nothing is drawn across the piece between the end and the line.
(c) **The gap** `g = EXTENSION_GAP · metrics.tick` = 0.25 tick = 0.0025 × the drawing's longer side: today's start offset,
so an end already outside draws exactly as today. No setting.
(d) The measured ends, the dimension line, its ticks and its label are unchanged (`drawn_layout(…).line`, `.label_at`,
`.label_deg` = `layout`'s): only where the extension lines begin moves.
(e) With no mask (`mask: None`) the start is `p + dir·g` (today's); the app's composition always passes the drawing's
mask (`Mask::from_alpha`, alpha > 0, the same pixels the outline is taken from).
(f) The extension's outer end is unchanged: `u + dir·0.4·tick`.
**Invariant LA1.** No extension line of a composed drawing starts on or crosses an opaque pixel of the drawing between
its measured end and its dimension line.

**LA2 Outside and Across (rule 2; CR36·U1, U2).**
(a) **Values and defaults.** A line is `outside` (today's: beside the outline at its side and row, with extension lines)
or `across` (on what it measures). Absent, a gap line is Across and every other rule Outside; `across_height` absent is
0.5.
(b) **The stored shape.** In the spec JSON: `"placement": "outside" | "across"`, `"across_height": <number>` (a share of
the opening, measured up from the floor); both written only when they differ from the default (`skip_serializing_if`), so
every stored spec reads and writes byte-equal to today, every stored gap line reads Across with **no write**, and every
lines snapshot (GS.7) stays equal at the update.
(c) **`trimmed()`** drops a `placement` equal to the rule's default, an `across_height` of 0.5, an `across_height` on a
line that is not a gap Across, and both keys on a parts line.
(d) **An Across gap whose ends were found by the rule** (`Origin::Rule`; the measured ends at row y_g = a.y): x_m =
round((a.x + b.x) / 2); scanning up from y_g − 1 at x_m, the first opaque pixel's row + 1 is the **underside** (none:
the outline's top y0); the **floor** is the outline's bottom y1; the line's row is y = round(floor − h·(floor −
underside)), h = `across_height`; scanning left from x_m on row y, the first opaque pixel + 1 is the left end, scanning
right the first opaque pixel − 1 the right end. The line is drawn between them, its number on it with its halo.
(e) **Fallback:** when (x_m, y_g) or (x_m, y) is opaque, or no opaque pixel lies on a side of row y, the line is drawn
between the measured ends (`a`, `b`).
(f) **Any other Across line** (spots, or a gap placed by hand: `Origin::Human`) is drawn between its ends. An Across line
has no extension lines; its label sits at the line's middle, its angle and slash ticks as today, the line split around
the number as today.
(g) **An Across line takes no row:** `stacked_rows` returns its row unchanged and occupies nothing; `canvas_margin`,
the service's place rule (`LinePlaceTaken`) and `next_free_row` ignore it.
(h) **Validation:** extent and parts lines are always Outside (`extent and repeated parts lines are drawn outside`);
`across_height` must satisfy 0 < h < 1 (`the height in the opening must be between 0 and 1`).
(i) **Back to Outside on a taken row:** a `line_set` / `set_line_set` that makes a line Outside at a side and row another
Outside line of the view (the set's effective view in a set) holds stores the next free row on that side instead (no
refusal); the answer shows it.
(j) **Research → engine:** `place::line_spec` writes the resolved `placement` and `across_height` into the engine's
`LineSpec`. The engine's own default is Outside for every rule (HD7: its callers and its CLI keep today's output).
(k) **Redraws:** a placement or height change changes the spec, so GS.7's line redraw recomposes the view with no call
(gap and extent lines are placed by rule; a spots line keeps its answered ends). Nothing new.
**Invariant LA2.** A stored spec without the new keys draws a gap line Across and every other line as today; no
Across line moves another line's row.

**LA3 Sum lines (rule 3; CR36·U3).**
(a) **Identity.** A sum line is a guide line whose `dimension_id` is a **slot** `SUM_SLOT_BASE + k` (no dimension has
such an id) and whose spec has `sum_of` (two or more member dimension ids at its add, stored in the guide's dimension
order). k = 1 + the largest slot offset on that view in the Original and every set (0 when none), so a slot is never
reused within a view. "One dimension per view" (book §5.1, `UNIQUE(view_id, dimension_id)`) therefore holds unchanged
for single lines, and a sum may sit beside its members' lines. Added by `line_sum_add` / `set_line_sum_add` with the
spec `{"rule":"extent","side":"bottom","row":<next free Outside row on the bottom>,"sum_of":[…]}` (direction straight,
flip false); edited by `line_set` / `set_line_set` at `(view_id, slot)`; removed by `line_remove` as any line.
(b) **Refusals:** the same member set (any order) already summed on the view → `this sum is already on the view`; fewer
than two at the add → `a sum needs two or more dimensions`; an edit with no member → `a sum needs a dimension` (an edit
may leave one: the switch's sums have one); a member twice → `a dimension is in the sum once`; an id not a dimension of
the guide (the set's effective guide in a set) → `NotFound`; a sum with the parts rule → `a sum line cannot be repeated
parts`. Any other rule and either placement are allowed.
(c) **The effective guide** (`effective`) keeps a sum line only while every member is a dimension of it (a set that
leaves a member out shows no sum); `marked` marks it by its line id as any line.
(d) **A member removed** (`dimension_remove`) removes the sum lines naming it, in the Original and in every set, in the
same write; `dimension_usage` lists the views of those sum lines too; `replace` / `set_replace` (and infra's
`guide::replace`, `set_replace`) pass a slot's `dimension_id` through untouched.
(e) **The value and the name** (`place::sum_value`): each member's value as research reads it today (`label_for`'s
rules: a decimal is cm; a list is the sum of its entries; a Dimension converted with its unit lengths, MC-DI1); all
present → `Cm(sum)`, drawn as `cm_text(sum)` (one decimal, `.0` dropped); a Dimension member whose unit has no length →
`UnknownUnit` (drawn without a number, the view's unknown-unit reason as for a single line). The name (`sum_name`) is
the members' names joined ` + `, each its dimension's label, else its field's label, else its key (`dimension_name`);
`line_name` of a sum line (Place points, the card's unplaced list) uses the same joining over `line_name`'s own rule
(label, else key).
(f) **A member without a value** (`Missing`): the sum line is not drawn, and the card's `captions` gains `<sum name>:
<missing> has no value` (one) or `<sum name>: <a> and <b> have no value`, `<a>, <b> and <c> have no value` (members in
`sum_of` order). Captions keep line order (LC7 (e)'s parts captions and these, as the view's lines come).
(g) **Redraws:** `place::line_keys` gives a sum line all its members' keys, and every caller that reads a line's value
uses it (`shown_values`, `recomposed`, the run's result), so a change of any member's value differs from the drawing's
`values_snapshot` and DI5.7's value redraw recomposes the view with no call. A list member's count change re-asks only
for its own parts line (LC7 (c)); the sum has no parts.
(h) **A member's field changed** (LC4 (e)): `guide::dimension_field` re-keys the `values_snapshot` of the views whose sum
lines name the dimension too, so the change alone redraws nothing.
(i) **Placement** as any line of its rule (extent and gap by the mask; a spots sum line asks its two spots as any spots
line does, under the sum's name).
**Invariant LA3.** A drawn sum line's number is the sum of its members' current values in cm; a sum with a member
missing is never drawn and the card names the missing members; any member's change redraws it with no call.

**LA4 The parts total retired (rule 4; CR36·U3, U4).**
(a) `validate` refuses a parts spec with `total` true (`the total is now a sum line`). The key stays in stored parts
specs as `false` (serialized as today, so their snapshots stay equal).
(b) Research never draws a total (the branch of `drawn_lines` goes); the engine keeps `DrawnLine.total` and its stacking
(HD7: a package capability the app no longer uses).
(c) The editor has no "Show the total" (LA5 (g)).

**LA5 The line editor (rules 2–4; CR36·U4).**
(a) The line form shows the group **Placement** (`Outside`, `Across`) for gap and named-spot lines only (extent and parts
are always Outside); its pressed button is `placementOf(spec)` (the rule's default when absent).
(b) A choice saves the spec with `placement` set (`trimmed` on the service drops a default).
(c) A gap Across shows **Height in the opening**: a slider (`role=slider`, 5–95, step 5, arrow keys ±5) whose value is
round(h·100); a change saves `across_height` = value / 100. Side and Row are hidden for any Across line.
(d) The example picture's preview draws an Across gap across at its height (`guide-across-line`) and no extension
strokes for an Across line; Outside lines as today, their extension strokes marked `guide-extension`.
(e) **Add line** offers `Sum of…` (last, after the dimensions without a line): a checklist of the view's guide dimensions
and **Add sum line**, enabled at two ticks, calling `ops.sumAdd(view, ids)` (the Original's `dimensionGuideLineSumAdd`, a
set's `dimensionGuideSetLineSumAdd`).
(f) A sum line's name in the list and its form's title is the members' names joined ` + `; its form shows the group
**Sum of** (a tick per guide dimension; ticking or unticking saves `sum_of`; the last ticked member is disabled); its
"Placed by" offers `Outer edges`, `Gap`, `Named spot` (never `Repeated parts`).
(g) A parts line has no "Show the total"; its saves keep `total: false`.
(h) A rule change drops `placement` and `across_height` (the new rule's default applies).

**LA6 The update-time switch and the one recompose (rules 2, 4; CR36·U5).**
(a) **The switch** (`ensure_lines_across_and_sums`), in one transaction:
  - each Original parts line L with `total` true → its spec `total` false, and a new Original sum line S on L's view:
    slot (LA3 (a)), `{"rule":"extent","side":<L's side>,"row":<r>,"sum_of":[<L's dimension>]}`, position = the view's
    largest + 1; every set whose change of L sets `total` false, or that leaves L (or its dimension, or its view) out,
    gets a `left_out` change of S (so no set's view changes);
  - each set change of an Original parts line L with `total` true → that change's `total` false; when the Original L has
    `total` false, the set gets its own sum line (`dimension_guide_set_lines`) on L's view as above;
  - each set's own parts line with `total` true → `total` false and a set sum line beside it.
  r = the smallest row ≥ L's row + 1 not held by an Outside line on L's side in that view (the set's effective view for
  a set line).
(b) **Gap lines are not written** (LA2 (b) makes them Across); no other spec is touched.
(c) For each view it changed, `UPDATE illustrations SET lines_snapshot='' WHERE view_id=?1`, so GS.7 never redraws them
for the switch (a stored `''` reads as equal); nothing else of `illustrations`, no WebP, geometry, `values_snapshot`,
`session_changes` or `change_seq`.
(d) **Once:** the flag `guide_lines_e19` is inserted in the same transaction; with it present the step reads nothing
else. A failed step rolls back and fails the store's open as any ensure step does. When it wrote anything, one line
`guide.lines_switched sums=<n> views=<v>`.
(e) The switch writes no guide row a service would refuse: S's row is free, its slot new, its `sum_of` one existing
dimension (LA3 (b) allows one at an edit).
(f) **The layout version.** `illustrations.layout_version` holds the layout a stored WebP was composed with; every write
of a composed WebP writes `LAYOUT_VERSION` (1) in the same transaction (the run's result beside `store_export_shape`,
and `store_redrawn`). Rows from before read 0. Raise `LAYOUT_VERSION` when a change to the drawn layout must reach
unpublished drawings.
(g) **The recompose** is CR35's `redraw_shape` (ES4 (b)–(h) unchanged: unpublished, no publish under way, the states,
settled lines and photo, no call, approval kept, `session_changes` untouched for an unpublished session), taking a
drawing whose recorded shape differs from the setting **or** whose `layout_version` < `LAYOUT_VERSION`; its log reason is
`shape` when the shape differs, else `layout`. It places with `settled_placements`: stored geometry for lines that have
it, `place_lines` with no answer (no call) for the rest, so a sum line added by the switch is placed by its rule; the
row's stored geometry then includes it. `redraw_values` and Place points use `settled_placements` too, so a published
converted view draws its sum line at its next value redraw.
(h) **Idempotent:** a drawing at the current version and shape is never recomposed; the first start after the update
recomposes each unpublished settled drawing once (the first turn scans every session, ES4 (a)); published ones keep their
WebP until a composition for another reason.
**Invariant LA6.** After the first start of this version, every parts total is a sum line in each guide where it was
shown, no set's view changed, no published session's WebP or `session_changes` changed, and every settled drawing of an
unpublished session is composed at `LAYOUT_VERSION`.

### v22 notes on other contracts (2026-12-09, E19)
- **`master_plan_illustrator.md` §4.1** (`lines.rs`, `layer.rs`): `LineSpec.placement`, `across_height`, `drawn_layout`,
  `line_svg`'s mask. **DI2** (line rules): extension lines start at the outline + gap (LA1); Outside / Across (LA2); sum
  lines (LA3). **DI5.7**: a sum line's members all count (LA3 (g)). **GS** (GS.3, GS.7): sum lines in sets, slots passed
  through, the switch's blanked snapshots. The orchestrator folds these lines (this round does not edit that file).
- **ES (CR35).** ES4 gains the layout version (LA6 (f)–(h)); its guards are unchanged; `store_redrawn` writes
  `layout_version` beside `export_shape`.
- **LC (CR34).** LC6 (g)'s total is retired (LA4); LC4 (e) re-keys sum views (LA3 (h)); LC7 (e)'s captions are joined by
  the missing-member text (LA3 (f)).
- **PD (CR33).** The recompose never runs for a published session; a published converted view writes `drawing_redrawn`
  at its next value redraw as today.
- **DB1 (CR32's plan check).** The switch scans SETTLED guide tables and writes `illustrations` by `view_id`
  (`illustrations_view`); `layout_version` keys by `(session_id, view_id)`. If the check flags a switch statement, an
  `AllowKind::Start` entry (once ever), named in the handoff.

### NV — A line with nothing to draw never blocks a drawing (v23, 2026-12-10; book `08D` §22 rules 1–3; changelog E22; CR37)
Book §22 decides what the owner sees; this section fixes what fails silently: which lines decide a drawing's state, which
lines a call asks for, when a value that comes later costs a call, where the "Not on this piece" mark lives and when it
is dropped, and which drawings from before are recomposed.

**NV1 Lines that count (rule 1; CR37·U1).**
(a) **Has a value.** A line has a value on a piece when its field key is in the piece's values snapshot (`values_now`:
absent for no row, a cleared row, an invalid row, and a value `lengths::snapshot_value` refuses: a Dimension without
value and unit, a decimal that is not a number, a list with no entries). A sum line has a value when **every** member's
key is in it (book §21 rule 3; `sum_value` is not `Missing`). A parts line is a single line (its list has at least one
entry). Zero is a value; a Dimension whose unit has no length is a value (drawn without a number, DI1.5).
`place::has_value`.
(b) **Counts.** A line counts when it has a value and no mark applies to it (NV4 (b)). `place::counts`.
(c) **Only counted lines decide the state.** `view_outcome`'s "a line is unplaced → `needs_points`" (DI3.7) looks at
counted lines only; so do the reason, the card's `unplaced` names (NV7 (a)) and the asked line (f). A line that does not
count is never "unplaced", whatever its stored geometry says.
(d) **Only counted lines are drawn** (a line without a value never was, 08D §5.4; a marked line with a value is not
drawn either), and only they can add "unknown unit" to the reason.
(e) **Placement is unchanged.** `place_lines` places every line as today (a rule line by its rule, no call; a call line
from the answers at hand, which a line that does not count never has, NV2). The stored geometry keeps an entry for every
line, so a line placed before its value was cleared is drawn at once when the value comes back, and a marked line's ends
are there for Show it again. The values snapshot keeps every line's value as today (a marked line's value change
recomposes; nothing visible changes).
(f) **The asked line** (`place::asked_line`): among the counted lines that are not placed, in line order, the first
`example` line; else the first line `first_unplaced_reason` has a text for; else the first. The `needs_points` reason is
that line's text: `Show where "<name>" goes` for an `example` line, `first_unplaced_reason`'s text for the others, else
`Place the points of a line`. `<name>` is the dimension's label, else its field's label, else its key, in **every**
composition (`recomposed` fills missing labels from the fields as the run's `go` does, `run.rs` ~660–667). When every
line counts, the reason is today's.
**Invariant NV1.** A view is `needs_points` only for a counted line that is not placed; a line with no value or with a
mark that applies is never drawn and never named by the card.

**NV2 No call for a line that does not count (rule 1; CR37·U1).**
(a) Every session caller asks only counted lines: the run's `go` (`run.rs`: `needed_spots`, `parts_questions` and
`example::lines_for`'s lines), the GS.7 line redraw's `unanswered` (`redraw_lines`: `needed_spots`, `parts_questions`
and `changed_examples`), and the value redraw's newly counted call lines (NV3). The human-points filter stays.
(b) So a view whose only call lines do not count makes no spots call (the unit commits "no spots to find") and no
example call (`example` returns before the gate), and a guide edit never queues a `place` run for a line that does not
count (XC.4 re-asks only a line that counts).
(c) Try on (TO.2) and the Settings example (EX) are unchanged: they ask every example line of the view and pass no marks
(book §22 rule 3).

**NV3 The value comes later (rule 1; CR37·U1).** In `redraw_values` (DI5.7), for a view whose shown values changed:
(a) A **newly counted call line** is a line L of the view that counts now, has no value in the row's stored
`values_snapshot` (NV1 (a) read on it), whose stored geometry entry is absent or not placed, and that needs a call: a
`spots` line with a named spot and no human points, or an `example` line that `example::lines_for` returns (a ready
example, its ends, no human points). A parts line's 0 → m entries is LC7 (c)'s count change, unchanged.
(b) With one or more and `may_queue`: one `place` run for the drawing's source photo is queued and the view is not
recomposed now (as LC7 (c)); the run asks every counted call line without human points (DI4, XC.2) and composes the view.
(c) Without `may_queue` (auto off, or a published session, PD1): the view is recomposed now with no call, L unplaced, so
`needs_points` with L's reason; `withheld` as LC7 (c) when auto is on.
(d) Rule lines (extent, gap; a sum line by its rule) need nothing: their stored rule ends, or `settled_placements`' rule
placement when they have no entry, are drawn in this recompose, with no call.
(e) A marked line whose value comes is not newly counted (it does not count): no run, no call.

**NV4 Not on this piece (rule 2; CR37·U1 service, U2 card and commands).**
(a) **Storage.** `illustrations.not_on_piece TEXT NOT NULL DEFAULT '{}'` (ensure step beside `layout_version`; no
migration; rows from before read `{}`): a JSON object `{"<line id>": <line_entry of that line when it was marked>}`,
`line_entry` = `{"line_id", "dimension_id", "spec"}`, the element `lines_snapshot` writes. Read and written by
`(session_id, view_id)` (`stored_not_on_piece`, `store_not_on_piece`). `put_illustration` does not name the column, so no
row write (run results, recomposes, approve, unapprove, remove, out of date) touches it. It is not in `human_points`:
`place::human_points` drops the whole map on a parse error.
(b) **Applies.** A mark applies to line L when the object has L's id with an entry equal (as JSON) to `line_entry(L)` of
the view's effective line now, and L's measurement is **not required** in the session's effective guide (a sum line:
none of its members is required). `not_on_piece_lines`.
(c) **Not on this piece** (`illustration_not_on_piece(id, line_id)`). Refused `IllustrationActionRefused`: the row is
`removed`, has no drawing or no WebP, or its state is not `needs_points`, `to_check` or `needs_check`; L's measurement is
required; a mark already applies to L. `NotFound("line <id>")`: L is not a line of the row's view in the effective
guide. Otherwise, in this order: L's entry written into the object; the view recomposed with no call (`settled_placements`
on the stored geometry, the values of now), approval kept; `store_redrawn(…, "not_on_piece")` (log `illustrator.redrawn
illustration=<id> reason=not_on_piece calls=0`); one `IllustrationsChanged`.
(d) **Show it again** (`illustration_show_again(id, line_id)`). Refused `IllustrationActionRefused` as (c) for the row,
and when no mark applies to L (none, stale, or L required); `NotFound` as (c). Otherwise: L's entry removed; the view
recomposed with no call: L's stored ends drawn when placed, else by its rule (`settled_placements` for a line with no
entry), else L unplaced → `needs_points`; never a call or a run. Approval per NV5. `reason=shown`.
(e) **Kept.** Redraw, Send back, tap the piece, Use other attempt, every `place` run, the value, line, shape and layout
recomposes, Place points, approve and remove keep the object, and so does a source change (a new photo of the same
piece): book §22 rule 2 "reset only when the guide line itself changes" (unlike hand points, DI5.6).
(f) **Reset.** Every write of a composed WebP (the run's result transaction beside `lines_snapshot`; `store_redrawn`)
writes the object kept to the entries that still equal their line's `line_entry` in the view's effective lines
(`kept_not_on_piece`): a mark whose line changed or was removed is dropped at the first composition after the change
(GS.7 (b) composes, or queues a `place` run that composes, every view whose lines changed). A mark whose measurement
became required is kept but does not apply (b); it applies again if Required is switched off with the line unchanged.
(g) A marked line is not asked (NV2), not drawn and not counted (NV1); publishing is unchanged (book §22 rule 3: the
shop receives the measurement's value; PB.1 unchanged).
**Invariant NV4.** A mark changes only by Not on this piece, Show it again, or the first composition after its line
changed; while it applies, its line costs no call and never makes the drawing `needs_points`.

**NV5 Approval asked again (rule 1 "a line that becomes Needs points asks again"; CR37·U1).** In `redraw_values`, in Show
it again, and in the result of a `place` run: when the row's stored state was not `needs_points` and the new state is
`needs_points`, `approved` is stored false. Every other composition keeps `approved` as today: a value change, a line,
shape or layout recompose, Place points, Not on this piece, a `place` run that ends `to_check` or `needs_check` (08D §6
step 5, ES4, DI3.7).

**NV6 Drawings from before (rule 1; CR37·U1).**
(a) `LAYOUT_VERSION` becomes 2; every composition writes it (LA6 (f), unchanged).
(b) `redraw_shape`'s layout reason is taken when `place::layout_outdated(version, state)`: `version < 1 || (version < 2
&& state == needs_points)`. Version 2 matters only to a drawing that was `needs_points`: NV changes no other drawing's
state, lines or pixels (a line that does not count was never drawn).
(c) So the first start after the update recomposes once, with no call and approval kept, each settled `needs_points`
drawing of an unpublished session (ES4 (b)–(h)'s guards unchanged; log reason `layout`); one blocked only by lines that
do not count becomes `to_check`. A published session's drawings keep theirs until composed for another reason (as book
§20 rule 4).
(d) Idempotent: the recompose writes version 2; a drawing still `needs_points` after it is not recomposed again; a
settled drawing at version 1 that is not `needs_points` stays at version 1 until its next composition.

**NV7 The card and the window (rules 1–2; CR37·U2).**
(a) `IllustrationCard.unplaced`: the names of the counted lines whose stored geometry is not placed (the values of now,
the marks of now).
(b) `IllustrationCard.offer_not_on_piece`: `Some(CardLine)` when the card's state is `needs_points`, the asked line (NV1
(f), on the stored geometry) exists and its measurement is not required; else `None`.
(c) `IllustrationCard.left_out`: the lines whose mark applies, in line order. A `CardLine`'s name is
`place::dimension_name` (label, else the field's label, else the key), a sum line's `place::sum_name`.
(d) The DTO carries both as optional fields (absent when `None` / empty, as `captions`).
(e) Commands `illustration_not_on_piece`, `illustration_show_again` → `IllustratorApi::{not_on_piece, show_again}` →
NV4 (c), (d); `research_unavailable` without the engine, as every illustrator command.
(f) **The third button.** `actionsOf` of `needs_points`: `['place', 'not_on_piece', 'remove']` when
`offer_not_on_piece` is set, else `['place', 'remove']`; `Not on this piece` runs `illustrationNotOnPiece(id,
offer_not_on_piece.line_id)` through `handlers.run` (the strip reloads). The large view gets it through
`DimensionActions`.
(g) **The left-out line.** On the card (under its words) and in the large view's notes, for each `left_out` entry while
the state is `to_check`, `needs_check` or `needs_points`: a paragraph `<name> is left out · ` followed by the button `Show
it again`, which runs `illustrationShowAgain(id, line_id)` through `handlers.run`. Nothing in other states.

### v23 notes on other contracts (2026-12-10, E22)
- **`master_plan_illustrator.md` DI3.7** (a view's state): "a line is unplaced" reads "a counted line is unplaced" (NV1
  (c)). **DI4** (the spots call) and **`master_plan_settings.md` XC.1–XC.2** (the example call): their lines are the
  counted ones (NV2). **DI5.7** (value redraws): a newly counted call line queues one `place` run (NV3); approval per
  NV5. **IS1** (the card): `unplaced` counted only, `offer_not_on_piece`, `left_out` (NV7). **IS5** (Place points):
  Not on this piece and Show it again beside it (NV4); Place points itself unchanged. **GS.7** (b): `unanswered` over
  counted lines; a composition drops stale marks (NV4 (f)). **DI5.6**: a source change keeps the marks (NV4 (e)). The
  orchestrator folds these lines (this round does not edit those files).
- **ES / LA (CR35, CR36).** LA6 (f)'s `LAYOUT_VERSION` is 2 and `redraw_shape`'s layout test is NV6 (b); ES4's guards are
  unchanged. LA3 (f)'s missing-member caption of a sum line stays (it is a caption, not an unplaced name).
- **LC (CR34).** LC7 (c) (a parts line's count change) is how a list's first entry asks for its parts; NV3 adds nothing
  for parts lines.
- **PD (CR33).** NV3's `place` run needs `may_queue`; a published session's value that comes later recomposes with no
  call (NV3 (c)).
- **DB1 (CR32's plan check).** `not_on_piece`'s read and write key by `(session_id, view_id)` (the table's
  `UNIQUE(session_id, view_id)`); nothing is added to the check's lists.

### VS — A set's own view is resolved like an Original view (v24, 2026-12-10; a defect against EX.2, EX.4 and GS; CR38)
The defect (owner, 2026-12-10, Bedside Tables, set "Quantity is 1", a view the set added on Shot 3): "Make the example
drawing" did nothing. Every Settings read of a view went through `Store::dimension_guide_owner(View, id)`, which reads
`dimension_guide_views` only, so a set's own view (a `dimension_guide_set_views` row, ids from `GUIDE_SET_ID_BASE` =
2^40) was `not_found`; `example_photo` joined `dimension_guide_views` with `template_containers`, so it found no photo for
a set's view, nor for a shot a set added (`template_rule_shots`). Nothing here changes what an Original view on an
Original shot does.

**VS1 The view's guide (CR38·U1).**
(a) **Home.** A view's home is the set that added it (`Store::dimension_guide_set_of_view(view_id)` = the `set_id` of its
`dimension_guide_set_views` row) or, with none, the Original.
(b) `DimensionGuideService::view_guide(view_id, set_id)`: with `set_id = Some(s)`, set `s`'s effective guide (`set_context`
then `set_get`, as `draft_guide` does today); with `None`, the home set's effective guide when the view has one, else the
Original guide of `owner(View, view_id)`. In every case the view must be among the guide's views, else
`NotFound("view")` (so a set's view asked with another set is `NotFound`; an Original view asked with a set is found
when the set keeps it, as today).
(c) `example_guide(view_id, set_id)` (research) is `view_guide`; so is the guide of `view_draft_confirm` (`commands/
view_setup.rs`), of `drafts`, `draft_add`, `draft_update` and `draft_confirm` (they call `draft_guide` today).
(d) An unknown view id: `NotFound` as today (the `owner` text `guide View <id>`).
**Invariant VS1.** A view id the Views page shows always resolves to the guide it is shown in.

**VS2 The shot's photo (CR38·U1).** `example_photo(view_id, container_id) -> Option<PathBuf>` is the photo the view's
guide shows for that shot:
(a) the item type is `view_guide(view_id, None)`'s; the template is `template_get(type_key(item_type))`; no template →
`None`.
(b) **A set's view** (home set `s`): the shots are `mechanisms::template::effective(template, Some(rule s))`'s containers
(OP: a type shot with the set's own photo shows it, else the Original's; a shot the set added shows its own file).
(c) **An Original view:** the template's own containers first (the Original's photo, unchanged); a container id no
template container has is looked up among every rule's added shots (`Rule::added`), so an Original view a set keeps on a
shot it added (GS.4) finds that shot's file.
(d) The path is `<data>/templates/<template id>/<file>` (`TemplateRulesService::file_path`'s layout) whether or not the
file is on disk (a missing file fails in `example_finish` as today).
(e) A view that is not found (`view_guide` `NotFound`), a shot that is not found, or a shot found with no file →
`None` (so an unknown view gets today's refusal, not a new error).
(f) `example_begin` and `example_finish` refuse `None` with today's `InvalidValue("the shot has no example photo")`
(the command's text `invalid_value: the shot has no example photo`, pinned by `va3a_c8b`): no row, no run, no call.
**Invariant VS2.** The example drawing of a view is made from the photo that view's guide shows for its shot, never
another set's and never the Original's when the set has its own.

**VS3 Every reader goes through VS1–VS2 (CR38·U1).** `lines_on_example`, `rule_for`, `line_move`, `published`,
`example_render`, `setup_render`, `example_view_mask`, `example_outline`, the setup agent (`setup_finish_inner`,
`setup_fix`), `try_candidates` and `try_on` read the guide with `example_guide` (VS1); `example_begin` and
`example_finish` read the photo with VS2; `view_draft_confirm` reads the guide with `view_guide`. No reader looks a
view up in `dimension_guide_views` alone. `reference_render` (not used by the window) is left as it is.

**VS4 The free sources of a set's view (EX.2 (b); CR38·U1).**
(a) **The reference.** `example_sources` offers the view's `dimension_guide_references` row (by `view_id`) when the
view's shot in its home table (`dimension_guide_views.container_id` for an Original view,
`dimension_guide_set_views.container_id` for a set's) equals the asked container.
(b) **The pieces.** The illustrations of the view's item type (`items.item_type`) whose view (in either table) has the
asked container, newest first, as today.
(c) `example_use` reads the item type through `view_guide` (VS1), so "Use a drawing" works on a set's view: `Ready`,
`source = piece` (or `reference`), no call (`calls=0` on the `view_setup.example` line).
(d) An Original view whose shot a set changed to its own photo is offered the pieces of that shot as today (noted, not
changed: the pieces' photos are the sessions', not the template's).

**VS5 A shot with no photo says so (CR38·U1).**
(a) `words.ts` `exampleReason` maps `invalid_value: the shot has no example photo` to §6 v24's words.
(b) `ViewsPage.tsx` `makeExample` catches that refusal (from `viewExampleMake`) and sets the page alert to `The example
drawing could not be made: <words>` (the existing prefix of line 356) and returns `null`; every other failure as today.
(c) The create flow (`create`: add the view, move to it, make the example) shows the alert **after** the move, so the
move's `leave()` does not clear it; the Make button on a view shows the same alert.
**Invariant VS5.** A refused example is never silent: the page says why in words.

### v24 notes on other contracts (2026-12-10, CR38)
- **`master_plan_settings.md` EX.4** ("`example_path` of the effective template's container") reads VS2 for a set's
  view and an Original view on a set-added shot; **EX.2 (b)** (sources) reads VS4. **TO.1** (Try on's candidates),
  **DR.4–DR.5** (drafts, `line_move`) and **SC** (the setup agent) take a set's view through VS1. The orchestrator folds
  these lines (this round does not edit those files).
- **`master_plan_illustrator.md` GS.2–GS.4** (a set's own views): unchanged; VS1 is how Settings reads them.
- **DB1 (CR32's plan check).** `set_of_view` reads `dimension_guide_set_views` by its primary key; `example_sources`'
  queries read the two view tables by `container_id`. The check judges them (no list is edited by planning).

### BE — A line can stand beside the part it measures (v25, 2026-12-10; book `08D` §23 rules 1–5; changelog E23; CR39)
Book §23 decides what the owner sees; this section fixes what fails silently: how Beside is stored and how old rows read,
what "nearer" is, the dead zone, where the side is decided and kept, which row a moved line takes, and what a switch does
to existing drawings and to the example call.

**BE1 Storage (rule 1, rule 4; CR39·U1).**
(a) `GuideLineSpec.beside: bool`: Beside the part when true; `side` stays and is the **fallback** (the side it was
drawn on in Settings, book rule 1). Serialized only when true (`skip_serializing_if`); read as false when absent. So every
stored spec, `lines_snapshot`, `line_entry` (NV4's marks) and set diff written before CR39 reads and writes back
byte-identically, and no drawing is recomposed by the update (rule 4).
(b) `validate` refuses `beside` with `placement = across` (`a line drawn across has no side to choose`) and with
`direction = aligned` (`an aligned line has no side to choose`); `trimmed` keeps `beside`.
(c) `is_beside()` = `beside && placement() == Outside && direction == Straight` (after (b), the same as `beside` for a
valid spec).
(d) The engine `LineSpec` gains `beside` (copied by `place::line_spec`'s JSON round-trip) and `moved` (never stored in a
guide; set by BE3); both serde default false.
**Invariant BE1.** A spec without `beside` is today's spec, byte for byte.

**BE2 "Nearer" (rule 1; CR39·U1).** `place::landed_side(silhouette, spec, placed) -> Side` for an engine spec with
`beside`:
(a) **Axis.** A fallback of Left or Right is an up-down line: its two sides are Left (low) and Right (high) and the
cross axis is x. A fallback of Top or Bottom is a left-right line: Top (low), Bottom (high), cross axis y. `lo`, `hi` are
the silhouette's bbox on the cross axis (`x0`, `x1` or `y0`, `y1`).
(b) **Where it measures** (`p`, a cross-axis coordinate in drawing pixels):
  - a line whose rule is `extent` and whose ends came from the rule (not human points; a sum line whose rule is extent
    too): `reach(silhouette, fallback)` (c);
  - a parts line placed: the midpoint of its first segment's `a` and its last segment's `b`;
  - every other placed line (gap, spots, example, a sum line by another rule, any line with human points): the midpoint
    of its ends `a`, `b`;
  - an unplaced line: none → the fallback.
(c) **Reach.** Up-down line (a height): the mean x of the solid pixels in the rows `y0 ..= y0 + k`, `k = max(0,
round(0.02 · (y1 − y0)))` (the piece's highest point). Left-right line (a width): the mean y of the rows whose solid
span (last solid x − first solid x of the row) is at least `maxspan − max(1, round(0.02 · (x1 − x0)))` (the widest row).
No solid pixel → none → the fallback.
(d) **The dead zone.** With `d = p − lo` and `w = hi − lo`: `10·d < 4·w` → the low side; `10·d > 6·w` → the high side;
otherwise (the middle fifth, `0.4 ≤ d/w ≤ 0.6`) the fallback. `w = 0` → the fallback. Compared in these integer
multiples (`DEAD_ZONE_TENTHS = (4, 6)`) so the boundaries are exact.
(e) **Why this zone.** A part that decides the side must sit at least a tenth of the piece away from its middle; a
symmetric piece's reach (a table's top, a cabinet's widest row) sits in the middle, so noise of a few pixels never flips
it, and a line measuring a part at one end (the bench's cabinet) sits in an outer two fifths.
**Invariant BE2.** The side is a function of the silhouette and the line's ends alone: no call, no randomness, the same
answer on every composition of the same drawing.

**BE3 Where the side is decided (rule 1; CR39·U1).** In `place::place_lines`, for each line with `is_beside`:
(a) an `extent` line without human points: `side = landed_side` from its reach first, then `place` with that side (its
ends on that bbox edge);
(b) every other line: `place` / `place_parts` with the fallback (its ends do not depend on the side), then `side =
landed_side` from the ends;
(c) `land(spec, side)`: when `side` differs from the fallback, `spec.side = side`, `spec.moved = true`, and a
`number_side` on the cross axis is mirrored (Left ↔ Right for an up-down line, Above ↔ Below for a left-right line);
else the spec is unchanged (`moved` false).
(d) Every caller of `place_lines` (the run, `redraw_lines`, Place points, Try on, `settled_placements`' fresh
placements) gets the landed spec; the spots call's parts question (`parts_questions`, `spots_input_text`) and the XC
example question keep the fallback side (the measured ends do not depend on it).
**Invariant BE3.** No call is ever made to decide a side.

**BE4 The side is kept with the ends (rule 1; CR39·U1).**
(a) `geometry_json` writes `"side": "<side>"` into the entry of each line whose spec has `beside` (placed or not; a
parts entry too); no other entry changes (a drawing of fixed-side lines stores byte-identical geometry).
(b) `placements_from` (so `drawn_view`, `settled_placements`' kept entries, `illustration_render`) gives a line with
`is_beside` and a stored `"side"` on its fallback's axis that side through `land` (BE3 (c)); a stored side on the other
axis, or on a line without `is_beside`, is ignored.
(c) `settled_placements`: a kept entry of a line with `is_beside` and no `"side"` (stored before the switch) is decided
now: an `extent` rule line with origin `rule` is placed again by its rule with the landed side (BE3 (a)); any other with
`landed_side` from its stored ends.
**Invariant BE4.** A recompose with no call draws each line on the side it landed on when it was placed.

**BE5 Rows follow the side (rule 2; CR39·U1; extends LS.7).** `layer::stacked_rows` runs in two passes over the drawn
lines (order kept in the result): first every line with `moved = false`, exactly as today; then each line with `moved =
true`, in line order, starting at row 0 and taking the first row of its side no line holds (a parts line's segments share
the row of its first segment and its total the next row out, as today, inside the pass of its line). Extension lines,
ticks and the number follow the row (`layout`, unchanged). With no moved line the rows are today's for every input, so
no `LAYOUT_VERSION` change (NV6) and no drawing changes.
**Invariant BE5.** Two drawn Outside lines never share a side and row on a piece.

**BE6 The example drawing in Settings, As published and Try on (rule 1, rule 4; CR39·U2).**
(a) `lines_on_example`: an `extent` line with `is_beside` and no stored ends is placed on the example's silhouette with
the side landed by reach (BE3 (a)); `ExampleLine.side` (new) is the side the line is drawn on on the example (the landed
side, or the line's `side` for every other line). The DTO (`ExampleLineDto`) is unchanged: the window draws lines
between their ends.
(b) `published_drawn` (As published, `example_render`, `setup_render`) draws each line with `land(spec,
example.side)`; its rows stack by BE5. A line whose ends sit in the dead zone is drawn on its fallback (book rule 1).
(c) Try on (`try_on`) places through `place_lines` (BE3), so its drawing and its `TryLine` ends show where the line lands
on each recent piece.

**BE7 Switching (rule 4; CR39·U2).** A switch is any guide or set change that sets or clears `beside` on a line.
(a) **The example call.** XC.4's re-ask (`redraw_lines`' `changed_examples`) compares `side_free(spec)`: the spec JSON
without `beside`, `side`, `row` and `number_side` (where the line is drawn, not what it measures). A side change never
asks again; a change of the ends or their words does, as today.
(b) **Unpublished sessions.** `redraw_lines` places the view's lines again and recomposes with no call (`illustrator.
redrawn … reason=lines calls=0`), approval kept, as GS.7 (b) does for any line change.
(c) **Published sessions.** `redraw_lines` gains `published: bool` (the scan's `session_published`). For a published
session, a view whose changed lines (old snapshot entry vs new, by line id) all have equal `side_free` specs and at least
one changed `beside` is skipped: no recompose, no snapshot write, no event for it (book rule 4, as §20 rule 4). The next
composition of that view for another reason draws the switch (BE4 (c)).
(d) Every other change, on any session, is handled as today.
**Invariant BE7.** A switch never costs a call and never changes a published drawing.

**BE8 Sets (rule 5; CR39·U2).** A set's line change (GS.3, `set_line_set`) stores the whole spec, so `beside` is set,
cleared and overridden per set like `side`; `marked` (the set view's change marks) shows a changed line when `beside`
differs from the Original. A set's view (VS1) behaves as an Original view in BE6.

**BE9 The setup agent and the drafts (rule 3; CR39·U3; extends `master_plan_settings.md` SC and DR).**
(a) `setup_schema()`'s proposal gains `"beside": {"type": "boolean"}`, listed in `required` (strict: every property
required; `additionalProperties: false` unchanged); `SetupAnswer` reads it with `#[serde(default)]` (an answer from
before reads false).
(b) The instruction is `SETUP_INSTRUCTION` (§6 v25): today's text followed by the Beside sentence.
(c) `accept_answer`: `draft.beside = answer.beside && placement == Outside` (an Across proposal never carries it).
(d) `LineDraft.beside` (stored in `dimension_line_drafts.beside`, ensure step, `DEFAULT 0`), `NewDraft.beside`,
`DraftPatch.beside` (`draft_update` sets it), `DraftProposal.beside` (`last_proposal`, so Undo restores it; serde
default false for proposals stored before).
(e) `draft_confirm` sets `spec.beside = draft.beside && spec.placement() == Outside && spec.direction == Straight`
before `validate` (a draft switched to Across or Aligned drops it, never refuses); the row is taken on the fallback side
as today (DR.4).
(f) `line_move` (DR.5) keeps `beside` with the row, sum, distance, number side, direction and flip.

**BE10 The line card (rule 3; CR39·U3).**
(a) The Side control of an Outside, Straight line (confirmed or proposed) has three options: `Left`, `Right`, `Beside
the part` for an up-down line (`Top`, `Bottom`, `Beside the part` for a left-right line); its value is `beside` when the
line has `beside`, else its side. Across and Aligned lines show no `Beside the part` (as they show no side today).
(b) Under the control while `beside` is on: the hint `besideHint(side)` (§6 v25).
(c) Choosing `Beside the part` on a confirmed line sends `{beside: true}` merged into its spec (side and row
unchanged; the old side is the fallback). Choosing a fixed side on a Beside line sends `{side, row: firstFree(side),
number_side: undefined, beside: undefined}` (`beside` dropped, so the stored spec is a fixed-side spec again).
Choosing the other fixed side on a fixed line: as today.
(d) On a draft (a proposal or an unconfirmed line) the choice goes through `draftUpdate(id, {beside})` (and `{side,
beside: false}` for a fixed side).
(e) In a set the change goes through the set's line change, as every line edit there.
(f) Choosing `Across` clears `beside` (the spec sent has no `beside`).

### v25 notes on other contracts (2026-12-10, E23)
- **`master_plan_illustrator.md` DI2** (placing a line): a Beside line's side per BE2–BE3; **LS.7** (rows): BE5; **GS.3**
  (set line changes): carries `beside` (BE8); **GS.7** (b): a switch on a published session per BE7 (c). The
  orchestrator folds these lines (this round does not edit those files).
- **`master_plan_settings.md` EX** (the example's lines, As published): BE6; **XC.4** (asked again only when its spec
  changed): "its spec apart from where it is drawn" (BE7 (a)); **TO** (Try on): BE6 (c); **SC**, **DR** (the setup
  agent, drafts): BE9; **RC**: unchanged (the rule's ends do not depend on the side; RC's `side` is the fallback).
- **Book `08D` §3 "Line"** (a line's side is one of four) and **§5.3**: a line's side may be Beside the part with a
  fallback (book §23). Stale until the orchestrator folds it.
- **LA (CR36).** An Across line has no Beside (BE1 (b)); a sum line follows its rule (BE2 (b)). **NV (CR37).** A
  marked line is not drawn, so it takes no row; NV4's `line_entry` of a line without `beside` is unchanged (BE1 (a)).
  **PD (CR33).** BE7 (c) is PD1 (e)'s one exception: a side switch does not recompose a published drawing.
- **DB1 (CR32's plan check).** One ensure-step column; no new query shape.

### XG — Where lines cross, the guide line is cut (v26, 2026-12-10; book `08D` §24 rules 1–4; changelog E24; CR40)
Book §24 decides what the owner sees; this section fixes what fails silently: what the drawn strokes are, what counts as
a crossing, which stroke yields, how big the gap is and what a short leftover does, which drawings are recomposed, and
what Settings counts and suggests. Everything is pure geometry in the drawing's own pixels (the long side `d`, before
the export scaling of §20), on the lines one composition draws, after sides (§23, BE3) and rows (`stacked_rows`, BE5)
are known: the same input always gives the same strokes. "Extension line" is the book's guide line.

**XG1 The strokes (rule 1; CR40·U1).** `cross::strokes(width, height, lines, numbers, outline, mask)` describes what
`line_svg` draws today, per input line (index `i`), with `metrics = Metrics::for_drawing(width, height)`, `lw =
metrics.line_width`, `tick = metrics.tick`, `font = metrics.font`:
(a) A line whose placement is not `Placed` has empty strokes. Otherwise its row is `stacked_rows(lines)[i]` and `l =
drawn_layout(ends, spec with that row, outline, &metrics, mask)`.
(b) **Extensions:** for each `(start, to)` of `l.extensions`, with `dir = (to − start) / max(|to − start|, 1)`: the
drawn start is `start` (with a mask) or `start + dir·0.25·tick` (no mask, today's `line_svg`); the drawn end is `to +
dir·0.4·tick`. `whole` = (drawn start, drawn end); `pieces` = XG4's.
(c) **Dimension line:** `(a, b) = l.line`; when `|b − a| ≤ 1` the line has no dimension, ticks or number (today's
`continue`). Else the number gap is today's (`numbers`, no `number_side`, a label: `min(chars·font·0.70 + font·0.75,
0.8·|b − a|)`, else 0); `dimension` = `[(a, left), (right, b)]` around the middle when the gap is above 0, else `[(a,
b)]` (one segment where today's SVG draws two halves that meet).
(d) **Ticks:** for each end `e` of `(a, b)`, with `u = (b − a)/|b − a|`, `v = ((u.x − u.y)·tick, (u.y + u.x)·tick)`: the
segment `((e.x − v.x, e.y + v.y), (e.x + v.x, e.y − v.y))` (today's slash).
(e) **Number box:** when `numbers` and the label has a character that is not whitespace: centre `l.label_at`, `half =
(n·font·0.42 + font·0.15, font·0.55)` with `n` the label's characters, swapped to `(font·0.55, n·font·0.42 + font·0.15)`
when `|l.label_deg| > 45` (the halo box `compose` already uses, in drawing pixels).
**Invariant XG1.** With no crossing, each extension has one piece equal to `whole`, which is the stroke `line_svg` drew
before CR40.

**XG2 What counts as a crossing (rule 1; CR40·U1).** Found on the whole strokes of two lines `i < j`:
(a) **One line never crosses itself.** Lines with the same `spec.id` (a parts line's segments, LC6 (g)) are one line:
nothing between their strokes counts.
(b) **Two segments cross** when they meet in exactly one point `X` (closed segments; parallel or overlapping segments do
not cross) and `|sin θ| ≥ MIN_CROSSING_SIN` (0.17, about 10°), θ the angle between them.
(c) **An extension crosses a number** when it meets that line's closed number box.
(d) **The kinds:** an extension of one × an extension of the other (`ExtensionExtension`); an extension × the other's
dimension segment or tick (`ExtensionDimension`); an extension × the other's number box (`ExtensionNumber`); a dimension
segment × the other's dimension segment (`DimensionDimension`). Nothing else is a crossing (a tick or a number against a
dimension line, tick or number).
(e) **A shared guide is not a crossing.** An extension E of one line is not crossed by the other line's dimension
segments or ticks when E passes within `tick` of an end of that dimension line (`a` or `b`; point-to-segment distance)
and runs across it (`|cos θ| < MIN_CROSSING_SIN` between E and `b − a`): E is that end's guide too, as a sum line's
extension through a parts line's end on the row inside it (§21 rule 3).
(f) Each pair of strokes gives at most one crossing; `Crossing.at` is `X` (for a number, the middle of E's stretch inside
the box). `Strokes.crossings` lists them by `(i, j)`, then E's stroke order (extensions of `i`, then of `j`, as in
`l.extensions`), then the other stroke's order (extensions, dimension segments, ticks, number).
**Invariant XG2.** Strokes of one line, a near-parallel pair and a shared guide never count; every other meeting does.

**XG3 Which is cut (rule 1; CR40·U1).**
(a) `ExtensionExtension`: the extension whose `whole` is longer is cut; when their lengths differ by `SAME_LENGTH` (1
px) or less, the extension of the later line (larger index) is cut.
(b) `ExtensionDimension`, `ExtensionNumber`: the extension is cut, whatever the lengths (an extension line always yields
to a dimension line, its ticks and its number).
(c) `DimensionDimension`: nothing is cut (book rule 1: dimension lines, ticks and numbers are never cut); `cut` is
`None`. It still counts for Settings (XG7).
(d) Crossings are found on whole strokes before any cut, so the order of the lines never changes which strokes cross.
**Invariant XG3.** Only extension lines are ever cut.

**XG4 The gap and the pieces (rule 1; CR40·U1).** For an extension E with `L = |whole|`, measured by `t` (distance from
its drawn start):
(a) `H = (0.5 + CROSSING_CLEARANCE)·lw` = 2.5 line weights: half the crossed stroke's weight plus two line weights of
clear space on each side of it (book rule 1, "about twice the line's weight on each side").
(b) A crossing with a segment at `X = E(tX)` and angle θ removes `[tX − H/|sin θ|, tX + H/|sin θ|]` (so the clear
space measured square to the crossed stroke is the same at any angle).
(c) A crossing with a number box removes E's stretch inside that box grown by `CROSSING_CLEARANCE·lw` on every side.
(d) The removed stretches are clipped to `[0, L]` and merged where they overlap or touch; `pieces` are what is left, in
order from the drawn start. A piece shorter than `MIN_PIECE·lw` (4 line weights) is dropped, **except** the piece that
reaches `t = L` (it ties the guide to its own dimension line), which is kept whatever its length.
(e) **The sizes.** `lw = max(0.0025·d, 1.5)` (§16), so on a drawing of 1024–1536 px the gap is 2.5·lw = 6.4–9.6 px each
side of the crossed line's middle, about 15 px of opening around a 3 px line at the 1600 px export (§20: the canvas
and its border are scaled together), the same share of the stroke on every drawing. No setting.
**Invariant XG4.** A cut extension is its whole stroke less the gaps; no piece but its last is shorter than four line
weights.

**XG5 Drawing it (rule 1; CR40·U1).** `line_svg` draws each extension as one `<path>` per piece (the colour, width and
highlight of today); dimension lines, ticks and numbers exactly as today. No circle or other mark. Every WebP the engine
composes goes through it (pieces, Try on, As published, the example panels, the assistant's picture, the CLI); the
measured ends, rows, `canvas_margin` and the halo are unchanged.
**Invariant XG5.** A drawing with no crossing is drawn byte for byte as before.

**XG6 Drawings from before (rule 4; CR40·U1).**
(a) `LAYOUT_VERSION` becomes 3; every composition writes it (LA6 (f), unchanged).
(b) `layout_outdated(version, state)` is `version < 3` (whatever the state; NV6's narrower test is superseded: any
settled drawing may have a crossing).
(c) So the first start after the update recomposes once, with no call and approval kept, each settled drawing of an
unpublished session (ES4 (b)–(h)'s guards unchanged; log reason `layout`); a published session's drawings keep their
WebP and version until composed for another reason (book rule 4, §20 rule 4).
(d) Idempotent: a drawing at version 3 is not recomposed for the layout.
**Invariant XG6.** No published drawing and no call change at the update; every settled unpublished drawing is composed
at version 3 once.

**XG7 The pairs and the suggested side (rule 3; CR40·U2).** `cross::pairs(…)` (same arguments as `strokes`):
(a) **A pair** is two lines (by `spec.id`) with at least one crossing of any kind. **First** is the line whose extensions
are cut at more of the pair's crossings; on a tie (none cut included), the line that comes first in `lines`. Pairs are
listed by the first index of `first`, then of `second`.
(b) **The side.** Only when `first` is Outside and Straight (else `None`). With `S` its drawn side (the landed side for
a Beside line) and `S'` the other side of the same axis (Top ↔ Bottom, Left ↔ Right): `r'` = the lowest row of `S'` that
no other drawn Outside line holds after `stacked_rows`; `total(side, row)` = the sum of the `whole` lengths (XG1 (b))
of every extension of `first`'s drawn lines (all its segments) laid out at that side and row; for an `extent` line
whose ends came from its rule (origin `Rule`), the ends are placed again on `S'` with `lines::place` first (as BE3 (a)).
`side = Some(S')` when `total(S', r') < total(S, its row) − tick`; else `None`.
(c) Nothing is moved: the suggestion is words for the owner (book rule 2).
**Invariant XG7.** The side is a function of the drawing and its lines alone; no call.

**XG8 Where Settings reads them (rule 3; CR40·U2).**
(a) **Composed.** `compose_view` fills `Composed.crossings` with `cross::pairs` over the `drawn` lines it composes (the
cleared drawing's size and mask, its bbox as outline, `numbers` true). No other caller reads it; nothing is stored.
(b) **Try on.** Each `TryResult.crossings` is its `Composed.crossings` as `Crossing`s: `first`/`second` the line ids
(`spec.id` parsed), names as that result's `TryLine.name`s (§21 sum names included), `side` as given.
(c) **The example drawing.** `example_crossings(view_id, set_id)`: the guide as `example_guide` reads it (VS1); when the
view has no shot or its example is not `ready`, `Ok(vec![])`; else `cross::pairs` over `published_drawn(view_id, set_id,
w, h, None)` on the example drawing (its size, its alpha mask, the mask's bbox), names as `lines_on_example` names the
lines. What As published draws is what is counted.
(d) **No call.** Neither adds a call, a run or a write: Try on's calls are unchanged (TO.2); `example_crossings` reads
only.
(e) **Not while shooting.** No card, DTO, event or phone read of a session gains crossings (book rule 3).
**Invariant XG8.** A crossing is reported to Settings only, at no cost.

**XG9 The notes (rule 3; CR40·U2).**
(a) **The example drawing.** On the Views page, while a view is shown (not Try on) and its example is `ready` (Drawing,
Shot or As published), under the stage: a `role="note"` with `aria-label="Lines that cross"` holding one paragraph per
pair of `viewExampleCrossings`, in its order, `exampleCrossingNote(pair)` (§6 v26). No pair, or no ready example: no
note. Read with `reads.viewCrossings(viewId, setId)` (`staleTime: 0`), whose key every line change already invalidates.
(b) **Try on.** Above the results grid, while results are shown: the same `role="note"` with one paragraph per row of
`crossingRows(results)`, `tryCrossingNote(row.crossing, row.n, m)`, `m` = the number of results.
(c) **`crossingRows`:** a pair is the unordered `{first, second}`; `n` = the results whose `crossings` hold it; its names
and order (`first`, `second`) are the ones it has on the most of those results (a tie: the earliest result's); its side
is the one every one of those results gives with that same `first`, else `null`. Rows by `n` descending, then by first
appearance (result order, then place in that result's list).
(d) Nothing is shown or asked in sessions, the large view or on the phone; no button moves a line (book rules 2–3).
**Invariant XG9.** The notes say only what XG7–XG8 computed.

### v26 notes on other contracts (2026-12-10, E24)
- **`master_plan_illustrator.md` §4.1** (`layer.rs` `line_svg`, `compose.rs`): extension strokes are drawn in pieces
  (XG1–XG5, new module `cross.rs`); **DI2 / LS.7**: placement and rows unchanged. **`master_plan_settings.md` EX** (SV.2,
  As published) and **TO** (Try on, TO.2): their drawings show the cuts; `TryResult.crossings`; the Views page's note.
  The orchestrator folds these lines (this round does not edit those files).
- **LA (CR36).** LA1's extension start is XG1 (b)'s drawn start; LA6 (f)'s `LAYOUT_VERSION` is 3. **NV (CR37).** NV6
  (b)'s layout test is XG6 (b) (`cr37_c7a`, `cr37_c7c` re-derived, §3 CR40). **ES (CR35).** ES4's guards unchanged.
  **BE (CR39).** The strokes use the landed side and the stacked rows (BE3, BE5); a Beside line's suggested side is the
  other side of where it landed.
- **Book `08D` §16 rule 2** (catalogue lines): an extension line is cut where it crosses (book §24). Stale until the
  orchestrator folds it.
- **QC8 (CR30's read guard).** `viewExampleCrossings` is a READ, read through `lib/query` only.
- **DB1 (CR32's plan check).** No new statement (the recompose reuses `redraw_shape`'s reads and writes).

### LN — Saved lines reach drawings at the next turn (v27, 2026-12-11; a defect against book `08D` §6 step 5, §20 rule 4, §24 rule 4, `08E` (the Views page saves at once) and `master_plan_illustrator.md` GS.7; changelog E25's last sentence; CR41)
A save in Settings → Dimensions changes a view's effective lines at once, but the illustrator scans a session only when
it is noted (a session event) or on its first turn, so unpublished drawings kept the old lines until a restart. LN makes
every save do, within a runner turn, what the start-up scan does, and nothing more.

**LN1 Which saves tell the illustrator (CR41·U1).**
(a) After a Settings save of a Dimensions guide returned `Ok`, the command calls `IllustratorApi::guide_saved(&self,
item_type: &str)` with the item type of the guide the save returned, then returns as today. The saves are the 23
saving commands of `commands/dimension_guide.rs` (`dimension_guide_dimension_add`, `_dimension_update`,
`_dimension_field`, `_set_dimension_field`, `_dimension_remove`, `_dimensions_reorder`, `_view_add`, `_view_update`,
`_view_remove`, `_views_reorder`, `_line_add`, `_line_sum_add`, `_line_set`, `_line_remove`, `_reference_remove`,
`_set_leave_out`, `_set_restore`, `_set_dimension_add`, `_set_view_add`, `_set_view_update`, `_set_line_add`,
`_set_line_sum_add`, `_set_line_set`), all through one helper `guide_save` (item type = `DimensionGuide.item_type`, a
set's save `GuideSetView.guide.item_type`), and `view_draft_confirm`, `view_line_move` of `commands/view_setup.rs`
(`Confirmed.guide.item_type`). The 5 reads (`dimension_guide_get`, `_fields`, `_dimension_usage`, `_set_get`,
`_shots`) and a save that returned `Err` call nothing. The command decides nothing else (thin): which sessions, when
and what happens to them is research's.
(b) Every save, not only line saves: a dimension's label or Required, a view's shot, a set's leave-out or restore also
change a view's effective lines or its source; the scan decides what changed, and a save that changed nothing costs one
scan of the type's sessions and recomposes nothing (LN4).
(c) Not covered (§8 v27): a set's conditions changed in Shooting templates (RU's path: the set is chosen again per
session, which reaches the drawing when that session changes or at the next start, as today); the guide import
(`guide-set`, another process: the next start's scan); research's setup paths write drafts, never the guide.

**LN2 What research does (CR41·U1).** `ResearchService::illustrator_guide_saved(&self, item_type: &str)`: in memory,
never fails, inserts `item_type` into `IllustratorLive.guide_saved: BTreeSet<String>`. `illustrator_scan` takes it
(leaving it empty) under the same lock as `noted`; for each type, `SELECT s.id FROM sessions s JOIN items i ON
i.id=s.item_id WHERE i.item_type=?1 ORDER BY s.id`; those sessions join the turn's session set with `noted_at` = now (as
the first-turn scan's do); one log line per type, `illustrator.guide_saved item_type=<the type, Debug-quoted>
sessions=<n>` (§6 v27). Each session is scanned by `scan_session`, unchanged.

**LN3 Coalescing (CR41·U1).** Saves between two turns note a type once (the set); a session noted by a type, an event
and a timer is scanned once in the turn (the turn's `BTreeSet`). No timer or debounce beyond the turn. A drag in the
Views page saves at release (one save).

**LN4 By item type, and its cost (CR41·U1).** The sessions of the saved item type, not exactly those whose guide uses
the view: `scan_session` reads each session's effective guide itself (`for_session`, the set in use), so a set's change
reaches exactly the sessions it applies to, and an exact list would repeat RU's choice outside it. A session whose lines
did not change costs the scan's reads only (`redraw_lines`' `lines_differ`) and recomposes nothing. The lookup gets an
index, `CREATE INDEX IF NOT EXISTS items_item_type ON items(item_type)`, in `ensure_illustrator_tables`, so it passes
CR32's plan check without an `ALLOWED` entry.

**LN5 The outcome is the start-up scan's (CR41·U1).** For each noted session: a view whose source changed goes out of
date (DI5.6); a view whose effective lines differ from its last compose is placed again and recomposed with **no call**,
approval kept, `reason=lines calls=0` (GS.7 (b)); a named spot without an answer queues one `place` run only when
`may_queue` (PD1 (c)); values and the layout version as `redraw_values` / `redraw_shape` do; a published session gets
exactly what the start-up scan gives it today (CR41 changes none of these functions); a view that gained a shot whose
photo is ready and never had a run starts its quiet timer and is drawn (DI5.2, as after a restart today: a paid call;
§8 v27).
**Invariant LN.** After a save and one runner turn, every session of the save's item type is as the start-up scan would
leave it.

### PA — Confirming the publish approves the drawings (v27, 2026-12-11; book `08D` §25 rules 1–5; changelog E25; CR42; amends `master_plan_illustrator.md` PB.1, PB.3, IS2 and, with the book, HD2 / M-DI2)
**PA1 What a publish sends (CR42·U1; amends PB.1).** `mechanisms::illustrations::sendable(state:
Option<IllustrationState>, has_webp: bool) -> bool` = state ∈ {`to_check`, `needs_check`} and `has_webp`, whatever
`approved` and `illustrator.needs_approval`. `not_ready(state, has_webp) -> bool` = not `sendable` and state ∉
{`removed`, `None`}: `drawing`, `needs_points`, `out_of_date`, `failed`, and `to_check` / `needs_check` without a WebP.
A view with no illustration row (waiting) and a `removed` row are neither. Only rows of the session's effective guide
are read (PB.1 as amended by IC2, unchanged). `PublishDrawings::needs_approval` is removed (no reader is left); the port
keeps `webp_path`.

**PA2 The preview's counts (CR42·U1; amends PB.3).** Per item: `drawings_sent` = the sendable rows;
`drawings_approved_now` = the sendable rows with `approved` false; `drawings_flagged_now` = of those, state
`needs_check`; `drawings_not_ready` = the `not_ready` rows. `drawings_not_checked` is retired (domain, DTO, bindings).
All four are 0 while no drawings key is set (as today).

**PA3 The approval at confirmation (CR42·U1; book rules 2, 5).**
(a) `confirm` reads the partition before its transaction, as today. Inside the confirming transaction, for each item,
`tx.illustrations_approve_for_publish(&sent, at)` (`at` = the confirmation's clock time); its `kept` is the item's
`frozen_illustrations`, in the partition's order (guide view order).
(b) Per entry, in order: read the row by `id` (`state`, `approved`, `webp_sha`). No row, another `webp_sha`, or a state
outside {`to_check`, `needs_check`} → dropped (not approved, not frozen). `approved` = 1 → kept, row unchanged (its
`approved_by` stays). Else `UPDATE illustrations SET approved=1, approved_by='publish', changed_at=?at WHERE id=?` →
kept, its id in `approved_now`, counted in `flagged_now` when `needs_check`. Returns `PublishApprovals { kept:
Vec<FrozenIllustration>, approved_now: Vec<i64>, flagged_now: usize }`.
(c) A refused confirmation (`NeedsReview`, `SuggestionsChanged`, "publish preview changed", any error before the
commit) writes no approval (the transaction).
(d) Approvals = the frozen list, also when the shop's drawings field is missing or not a file list: the drawings are
frozen and approved, not uploaded, and the run's notification says so (PB.2, unchanged).
(e) What is approved is what the confirmation reads at the click. A drawing that became ready after the window was
drawn is approved and sent too; PA7's bridge entry keeps the window's counts current, so the gap is a click's length.
**Invariant PA3.** A row is in `frozen_illustrations` iff, at the commit, it is `to_check` / `needs_check` with that
WebP and `approved` = 1.

**PA4 After the commit (CR42·U1).** Per session whose `approved_now` is not empty: `AppEvent::IllustrationsChanged
{session_id}` (the strip shows the approval) and the log line `publish.drawings_approved session=<id> approved=<n>
flagged=<m>` (§6 v27). No session change is recorded (the WebP did not change; PB.6 and PD2 untouched).

**PA5 Resume (CR42·U1; H4).** Unchanged: the upload and update steps read `frozen_illustrations` only; the approvals
written at the confirmation stand; a resumed or retried publish neither confirms nor approves again.

**PA6 Who approved (CR42·U1 storage, U2 reading).**
(a) `illustrations.approved_by TEXT` (ensure-step column in `ensure_illustrator_tables`, NULL by default). It means
something only while `approved` = 1: `publish` (PA3) or `hand`. Research's `set_approved(id, true)` writes
`approved_by='hand'` in the same research transaction. Unapprove and every reset of `approved` (Redraw, out of date, a
change into Needs points NV5, Remove, Use other attempt) leave it; no reader reads it while `approved` = 0. A no-call
redraw keeps `approved` and `approved_by` (`put_illustration` never names the column). A row from before: NULL = by
hand.
(b) The card: `IllustrationCard.approved_by_publish: bool` = `approved` and `approved_by` = `publish`;
`IllustrationCardDto.approved_by_publish`. The pill reads "Approved by publishing" (§6 v27). Unapprove is offered and
works as for a hand approval (IS2 unchanged). After Unapprove the next confirmation approves it again (book rule 2:
every `to_check` / `needs_check` drawing); Remove is how a drawing stays out of a publish.

**PA7 The window (CR42·U1).** The Publish window's drawings line and the Check button (§6 v27); the publish button's
count stays `drawings_sent`. The bridge: `illustrations_changed {s}` also re-reads the kept `publishPreview` keys
holding `s` (now while shown, else marked stale), as `research_changed` does (QC3's table, one row amended).

**PA8 What does not change.** Approve by hand and its states (IS2); a `needs_points` drawing is never approved by
publishing (nor by hand); the upload, the update, the damage report, condition photos and texts; no provider call; a
details-only publish (10H, MC-H3.6) goes through the same `confirm` and approves and sends the same way.
**Invariant PA.** A drawing reaches the shop only through a confirmation that froze it approved: by hand before, or
by that confirmation.

### v27 notes on other contracts (2026-12-11, E25 and the CR41 defect)
- **`master_plan_illustrator.md` DI5.2** (the trigger): a turn also scans the sessions of the item types saved in
  Settings since the last turn (LN2). **GS.7**: "checked on every scan" now includes the scan a Settings save asks for
  (LN5). **PB.1**: sendable no longer depends on `approved` or `needs_approval` (PA1); `not_checked` → `not_ready`.
  **PB.3**: the four counts (PA2); `publish_confirm` approves what it freezes (PA3). **IS2**: "the only way a
  `needs_check` drawing can ever be published" → Approve, or the publish confirmation (PA3). **§4.1**:
  `mechanisms/illustrations.rs` `sendable(state, has_webp)`, `not_ready(state, has_webp)`. The orchestrator folds these
  lines (this round does not edit that file).
- **Book `14_measurement_ledger.md`** M-DI2 and M-DI5 if mirrored there: "never published without an approval" reads
  "without an approval, by hand or by the publish confirmation" (book `08D` §14 is already amended). Stale until the
  orchestrator folds it.
- **QC3 (CR29's bridge table).** One row amended: `illustrations_changed {s}` → `drawings(s)` and the kept
  `publishPreview` keys holding `s`. **QC8.** No new read.
- **PD (CR33).** PD1 unchanged (LN5); PD2 unchanged (an approval records no session change, PA4).
- **DB1 (CR32's plan check).** New statements: LN2's lookup (on `items_item_type`), PA3's read and update by
  `illustrations.id`, PA6's read by `session_id`; none in `ALLOWED`.

### PX — Place points with parts, and the crossing note's names (v28, 2026-12-11; book `08D` §26 rules 1–4; changelog E26; defects against §7.2, §17 item 3, §19 rule 4, §24 rule 3; CR43)
The owner placed an extending table's leaves by hand and saw four defects:
- the handles were drawn away from the taps;
- a stored part read "not placed";
- Done said nothing;
- Settings' crossing note printed field keys.

What is stored, how a drawing is placed and when it waits stay as they are. PX changes what is drawn, listed, said and
named.

**PX1 One box for the drawing, its lines and its handles (CR43·U2; rule 1).**
(a) `shownRect(box, natural)` is the rect the drawing occupies when shown whole and centred inside `box`, relative to
the box's top-left corner:
- `scale = min(box.width / natural.width, box.height / natural.height)`;
- `width = natural.width × scale`, `height = natural.height × scale`;
- `left = (box.width − width) / 2`, `top = (box.height − height) / 2`;
- `{0, 0, 0, 0}` when any side is ≤ 0.

`toNormalised(x, y, box, natural)` maps into `box.left + shownRect.left`, `box.top + shownRect.top`. Its results are
exactly today's.
(b) `.place-surface` fills the stage body and keeps the click handler. Inside it, one `.place-frame` is absolutely
positioned, with inline `left`, `top`, `width` and `height` in px equal to `shownRect(surface.getBoundingClientRect(),
{ width: view.width, height: view.height })`. The frame holds:
- the drawing's `<img>`, filling it;
- `svg.place-lines` (`viewBox="0 0 1 1"`, `preserveAspectRatio="none"`, filling it);
- every `.place-handle` (`left` / `top` = the point × 100 %, of the frame).

The photo toggle hides the surface as today.
(c) The frame is measured in a layout effect once the view is there, and again on every `ResizeObserver` callback on
the surface. The observer is created on mount and disconnected on unmount. No other trigger, and no polling.
**Invariant PX1.** For any surface box and any drawing size, a point `p` of the drawing's frame is drawn at client
`(box.left + frame.left + p.x × frame.width, box.top + frame.top + p.y × frame.height)`, and a click there maps back to
`p` (`toNormalised`). The click and the drawing agree for every window shape.

**PX2 The points view lists stored parts (CR43·U1; rule 2).**
(a) In `illustration_points_get`, for a parts line whose placement is `PartsPlacement::Unplaced(_)` (none found, the
count differs, no outline), part `i` (1..=m) is listed:
- with the stored human points of `place::part_key(<line id>, i)` when there are any, as stored (`a`, `b`, clamped
  0..1 as every listed end is), with origin `"human"`;
- otherwise with no ends (`a`, `b`, `origin` all absent), as today.

`PartsPlacement::Placed(segments)` is listed as today (each segment with its own origin). Single lines are unchanged.
(b) A part listed with origin `human` can be reset. `illustration_points_reset(id, line, Some(i))` is unchanged: it
removes the key, and the part is listed with no ends again.
(c) Unchanged: `place_parts` (`Placed` only when every part has a place, the model's parts otherwise), the drawing's
state and reason (Needs points until every part has a place, §19 rule 4), the card's `unplaced`, the geometry, and how
points are stored (`illustration_points_set`, `replace_points`, the `<line>:<i>` keys).

**PX3 Done says what is still missing (CR43·U2; rule 3).**
(a) Done stores every changed complete line or part as today (one `illustration_points_set` each, in list order).
- When **nothing** was stored, it closes as today (`onDone()`), with no read.
- When something was stored, it reads the points again: `windowClient().fetchQuery({ ...reads.points(id), staleTime:
  0 })`. This puts the answer in the kept `points(id)` key (QC7) and replaces today's `invalidateQueries(…,
  refetchType: 'none')`.
(b) `missing` is the lines of that answer with no `a` or no `b`, in the answer's order.
- If `missing` is empty, Done closes (`onDone()`).
- Otherwise, the first time in this opening, Place points stays open:
  - `told` becomes true;
  - the picked line is `missing[0]`, and the next click places its first missing end;
  - the drafts of the lines just stored are dropped, and every other draft, a half-placed part's included, is kept;
  - the status line shows §6 v28's text;
  - Done is enabled again.
(c) Once `told`, the next Done stores what changed and closes, whatever is still missing (book: "a second Done (or
Cancel) closes it"). Cancel closes at any time; what was stored stays stored. The status line disappears when Place
points closes; it is not shown again in a later opening.
(d) A store or the read that fails shows the error as today (`role="alert"`) and stays open, with `told` unchanged.
Reset points is unchanged (its own `refetchType: 'active'` read).

**PX4 One name for a line (CR43·U1; rule 4).**
(a) A line's name for the owner is `place::line_name(guide, line, labels)`. For a sum line it is `sum_name` (the
members' names joined ` + `). Otherwise it is `dimension_name`: the guide dimension's own label, else its field's label,
else the field key. `labels` is always `field_labels()`, the shop fields' key → label, and never an empty map.
(b) Every `ExampleLine.name` (`lines_on_example`) and every `TryLine.name` (`try_on`, keeping its fallback that turns
an empty name into the line id) is that name. `PlaceLine.name` already is (`illustration_points_get`, unchanged
outcome).
(c) The readers follow, each with that name and nothing else changed:
- `example_crossings` (the Views page note, XG9 (a));
- `published`' fallback label for a line with no number to show (As published and the example drawing, SV.2), and
  `published_labels`;
- the setup call's `lines[].name` (`setup.rs` ~1559 keeps its own label lookup; a sum line now gets the members'
  labels joined instead of their keys).

The window's Views page keeps its own names (`lineModel.ts` `lineName`; it reads `ExampleLine` for ends only), and they
agree with (a). The notes' wording (§6 v26) is unchanged.

**PX5 What stays.** Placement precedence (MC-DI2, DI2.7), `place_parts`, §19 rule 4, the drawing's states and reasons,
how points are stored, the calls (no call anywhere in PX), and the large view's own picture. Place points for single
lines behaves as today except PX1's alignment and PX3's status line.

### v28 notes on other contracts (2026-12-11, E26)
- **`master_plan_illustrator.md` PP (IC4's Place points), §4.1:**
  - PP's Done "stores every line that changed" now also reads the points again and may stay open once (PX3).
  - `PlaceLine` of a part may carry human ends while its line is unplaced (PX2).
  - `place::line_name` is the naming helper (PX4).

  The orchestrator folds these lines; this round does not edit that file.
- **`master_plan_settings.md` EX / SV / TO** (the example drawing's lines, As published, Try on): `ExampleLine.name`
  is the field-labelled name (PX4). The orchestrator folds it.
- **QC7 (a write's answer).** Place points' Done now reads `points(id)` at once (`fetchQuery`, `staleTime: 0`)
  instead of invalidating it with `refetchType: 'none'`, since it may stay open on the answer. Reset points is
  unchanged. **QC8.** No new READ import (`reads.points` and `windowClient` are the query layer's).
- **XG8 / XG9 (CR40).** `cr40_c7b` compared `example_crossings` with `lines_on_example`'s own names, which is circular.
  CR43·C2(a) pins the names. `cr40_c7b` stays as it is.
- **LC7 (CR34, points per part).** LC7 (b) "one entry per part" now lists stored human ends on an unplaced line too
  (PX2 (a)).

## 6. Texts (exact; UI)
- Header: unchanged labels ("Arranged — next", "Arranged ✓ — next", "Next to review (n left)").
- Spending: section title "AI spending"; period headings "Today", "This month", "Total"; sources "Research", "Writer",
  "Search window"; stages "Look at photos" (observe), "Visual search" (find), "Read pages" (read), "Compare" (compare),
  "Labels" (labels), "Condition" (condition), "Decide" (decide), "Write texts" (write); "Earlier runs (not split by
  stage)" (only when non-zero); "Costliest sessions"; empty report "No AI costs yet". Research panel "Cost <money>".
- Search window: button "Keep link" (title "Keep this page's address in <field label>"; disabled title "Open a page to
  keep its link"); toasts "Link kept in <field label>" (action "Undo"), "Already in <field label>"; question toast "Keep
  this page's link in <field label>?" with actions "Keep link" and "No". Settings → Research: label "Source link field",
  first option "None", others "<label> (<key>)", hint "Keep link in the search window saves the page's address here."
- Form: badges "1"…, "C1"…; thumbnail `aria-label` "Photo <label>"; context menu "View larger", "Search this photo";
  large view `aria-label="Large photo"`, title "Photo <label>", buttons `aria-label` "Previous photo", "Next photo",
  "Close large photo".
- Mentions: "a removed photo"; evidence texts as EK4.
- Spending (v2, CR4): a deleted session among the costliest: "Deleted session" (then its money; not a button). Observe
  step detail: `marking label <items> ignored: not among the photos sent` (EK1A).
- Phone (v3, CR5): removed "Hold for live · slide up to lock · slide sideways for overlay", "Tap to focus · double-tap
  to unlock", "No template · each capture adds a condition image", "No template · each capture adds an extra image",
  "Hold to view template · slide sideways for overlay"; unchanged "Camera busy", "Camera not connected", "Live
  unavailable on this camera" (now in the `camera-notice` element). Log lines: §4.6.
- Phone (v4, CR6): no new or changed text. "Preparing preview…" shows as before (not during a download, SW2). The
  stale close's reason is `"stale"` (code 4000; it is not shown). Log lines: §4.7.
- Phone (v5, CR7):
  - The Item drawer's new row: caption "Simplified view", buttons "Off" and "On".
  - The overlay bar in simplified view: `"<n>%"` (no "TEMPLATE" / "PHOTO").
  - No other text changes. The editor card has no new text: the crop is dragged, and the zoom output is unchanged.
- Property rules (v6, CR8):
  - Rule names written from conditions (PR6): "Extensions is 2", "Shape is Round or Oval", "Quantity 7–12", "Width at
    least 120 cm", "Folding is yes", joined " and "; "New rule" with no ready condition.
  - Mac Template window (`template-rule`): "Rule in use: <name>" / "<item type> template (no rule applies)".
  - Phone Item drawer row: label "Template", value "<name>" / "<item type> template".
  - Service messages: RE1's table.
- Property rules (v6, CR9):
  - Rules list: heading "Rules"; hint "A rule changes the shots for items with given properties. Items that match no
    rule use the template above."; "+ Rule"; the sentence (RE1: "<item type> where …", "<item type>: add a condition",
    suffix " — not used until every condition is complete"); delete confirmation "Delete the rule “<display name>”?"
    with "Keep" / "Delete"; "Rules could not be read.".
  - Conditions: tests "is any of", "is yes", "is no", "is", "at least", "at most", "between"; number fields "From" /
    "To" (between); "+ condition"; "Pick a value"; "No longer in the <item type> form"; "<value> (no longer an option)".
  - Cards in a rule: marks "Changed", "Added", "Left out"; "Bring back"; add tile "Add shot" / "Add without a photo";
    "Back to the template"; the added card's remove confirmation as today ("Remove <title> and its example photo?").
  - New session step: heading "Properties for the shots"; hint "These decide which of the <item type> template's shots
    you take."; button "Open session".
- Sets (v7, CR10; replaces the CR9 Rules list texts and "Back to the template"):
  - Set bar: "Original"; the Original's sentence "Used when no set matches"; counts "No changes", "1 shot changed", "<n>
    shots changed"; buttons "Previous set", "Next set", "Choose set", "+ Set"; the Original's hint "A set changes the shots
    for items with given properties. Items that match no set use the Original."; "Name of set"; delete confirmation
    "Delete the set “<name>”?" with "Keep" / "Delete"; "Sets could not be read."; a new set's name "New set".
  - Line in a set: "Editing set <name>: changes apply only to <sentence> · Original" ("Original" is the button); not usable:
    "Editing set <name>: not used until its conditions are complete · Original".
  - Cards: × "Delete shot" (confirmation "Delete <title> and its example photo?", "Keep" / "Delete shot") on the Original
    and on a set's added card; × "Leave out in this set" on a type card in a set; marks "Changed", "Added", "Left out",
    "Bring back" unchanged; add tile in a set "Add shot" / "Add without a photo" unchanged.
  - Order in a set: "Own order"; button "Use the Original's order".
  - Mac Template window (`template-rule`): "Set in use: <name>" / "Set in use: Original".
  - Phone Item drawer row: label "Set", value "<name>" / "Original".
  - New session step hint: "These decide which set of the <item type> template you shoot." (heading "Properties for the
    shots" and "Open session" unchanged).
  - Log line unchanged: `template.rule session=<id> rule=<id>|none reason=first|changed` (the code name stays).
- All fields and Compare (v7, CR11):
  - Conditions: "Fields could not be read"; "Not a number"; boolean ticks "Yes" / "No"; chip remove "Remove <value>";
    "(no longer an option)" retired; test labels unchanged.
  - Rule names written from conditions add: "Extensions is 1 or 2", "Folding is yes", "Width is 120 or 140 cm", "Price is
    1500", "Title is Oak table".
  - Compare: card button "Compare" (`aria-label` "Compare <title>"); dialog title "Compare with another shot"; step
    headings "Item type", "Set", "Shot"; "Back"; "No other item type has a template yet."; shot thumbnails "<n> · <title>";
    caption "<item type> · <set name> · <shot title>"; × `aria-label` "Remove comparison". Service message "compare with a
    shot of another item type".
- Fewer trips, fixes, compare (v8, CR12):
  - Compare: no new text (the results row has `aria-label` "Results" on its container; each result keeps "Result" /
    "Result: Left and Right").
  - Storage health (DF3): "Not cleared: <sku> — the product is no longer on Shopify; its files are kept"; "Not cleared:
    <sku> — Shopify is missing <n> images; publish it again to replace them" (`<n>` = 1 → "1 image"). "Not cleared: <sku>
    — Shopify could not be read" unchanged.
  - Log lines: §4.13.
- Instant actions (v8, CR13). The phone's notice for a refused action, by the answer's `code` (PL5 (b)); the action is
  undone quietly and this shows as the usual toast:

  | `code` | Notice |
  |---|---|
  | `session_changed` | "Session changed on the Mac" (unchanged) |
  | `shot_filled` | "That shot already has a photo" |
  | `not_in_template` | "That shot changed on the Mac" |
  | `no_template` | "This session has no template" |
  | `not_found` | "That photo is no longer in the session" |
  | `invalid_value` | "That move is not possible" |
  | `frame_unknown` | "The photo's picture is not ready yet" |
  | `composition_changed` | "Framing changed on the Mac. Open Reframe again." (unchanged) |
  | `composition_invalid` | "That framing could not be saved." (unchanged) |
  | `camera_not_connected` | "Camera not connected" (unchanged) |
  | any other code, or no code | "That did not work. Try again." (unchanged) |

  The same table answers a refusal the phone's own prediction makes before sending (PL4). A refused or failed capture
  keeps "Not taken. Try again." (except `camera_not_connected`). The success toasts ("Shot NN reopened", "Moved to main
  images", "Sent to condition images", "Image deleted", "Framing saved") now show at the action, not after the answer.
- Quick picture (v8, CR14): no new text. The waiting tile keeps "Photo on its way"; the Mac's tile "Processing" badge
  stays while the picture is not Capture One's.
- **v9 (D28).**
  - Shutter (CR15): no new text. Framing (CR16): no new text (the phone's Reframe and the Mac's Compose keep theirs; a
    refused exposure save shows §6 v8's "Framing changed on the Mac. Open Reframe again." on the phone and "Not saved:
    <message>" on the Mac, as a photo save).
  - New session (CR17·U2): the search box's placeholder "Title, SKU or barcode", its `aria-label` "Search items by title,
    SKU or barcode"; a hit whose barcode equals the typed text (trimmed) ends its line with " · barcode <barcode>"
    (e.g. "T-100 · Tables · in the shop · barcode 7350000000017").
  - AI review (CR17·U3): no new text; refusals keep today's failure texts ("Could not accept", "Could not clear", "Could
    not keep the previous value", "Could not use the suggestion") as "<failure>: <message>".
  - **Writer rules** (CR17·U4, WR5), English, the paragraph added to the shipped instruction:
    "The photos are always taken after the restoration, so damage you see in them is still there unless a field says it
    was repaired: write it as remaining and never ask whether it was repaired. When Damage details says Reupholstered and
    Condition.Upholstery is None, the fabric is new: shading, texture, specks or fibres in the photos are the fabric's
    look, never a mark, and never something to ask about. \"Completely restored\" means the usual work was done: small marks
    in the condition fields or in the photos may remain, which is never a contradiction and never a question. Decide the
    upholstery material yourself from the photos and the photo note (a smooth leather-like surface is leather, a woven one
    is fabric, bouclé when it looks like bouclé) unless a field gives it, and do not ask about it. Ask at most one question
    per field, and never again about a field the owner has already answered: use the answer as given, in its most
    cautious reading."
    Swedish:
    "Bilderna tas alltid efter renoveringen, så skador som syns på dem finns kvar om inget fält säger att de har lagats:
    skriv dem som kvarvarande och fråga aldrig om de har lagats. När Damage details säger Reupholstered och
    Condition.Upholstery är None är tyget nytt: skuggningar, struktur, prickar eller fibrer på bilderna är tygets utseende,
    aldrig ett märke, och aldrig något att fråga om. \"Completely restored\" betyder att det vanliga arbetet är gjort: små
    märken i skickfälten eller på bilderna kan finnas kvar, och det är aldrig en motsägelse eller en fråga. Avgör själv
    klädselns material utifrån bilderna och bildanteckningen (en slät läderliknande yta är läder, en vävd yta är tyg,
    bouclé när den ser ut som bouclé) om inget fält anger det, och fråga inte om det. Ställ högst en fråga per fält och
    aldrig igen om ett fält som ägaren redan har svarat på: använd svaret som det står, i dess försiktigaste läsning."
    (Field names and stored values stay as the fields store them, in both languages, as the instruction already does.)
  - Template card (CR17·U5): no new text.
- **v10 (2026-12-01, CR18; no text in the app).**
  - Installer (IN7, English, one line each, in this order as they apply): "Installing the new Session Manager." ·
    "Session Manager.app was not found next to this installer. Unpack the whole zip and open the installer from that
    folder. Nothing was changed." · "The app next to this installer is not Session Manager. Nothing was changed." · "The
    new version could not be copied into Applications (<reason>). Nothing was changed." · "Session Manager is open;
    asking it to quit…" · "Session Manager quit." · "Session Manager did not quit in time (<n> s), so it was ended." ·
    "Session Manager could not be ended. Quit it yourself (or restart the Mac) and open the installer again. Nothing was
    changed." · "Ended a camera helper left from an earlier run." · "The new version could not be put in place
    (<reason>). The previous version was kept." · "The new version is in Applications." · "Opening Session Manager." ·
    "Done. You can close this window."
  - Release (RS): "Dry run: nothing is built, signed or written." · "SDK folder not found: <path>" · step lines
    `step 1/5 build the camera helper: tools/sidecar/build.sh --sdk <absolute path>` · `step 2/5 build the app (signing:
    <name>|ad hoc): npm run tauri -- build --bundles app[ --config …]` · `step 3/5 check the signature: codesign --verify
    --deep --strict <app>` · `step 4/5 check the helper's build: <app>/Contents/MacOS/camera-sidecar version → build
    <git short 12>` · `step 5/5 pack <zip>: Session Manager.app + Install Session Manager.command` · warning "Warning: no
    local signing identity \"<name>\" on this Mac. This build is signed ad hoc, so the work Mac will ask again for the
    saved keys. Run tools/release/make_signing_identity.sh once to fix this." · "Release ready: <zip> (build <id>, signed
    by <name>|ad hoc, <size>)".
  - Signing identity (SG1): "Signing identity ready: <name>"; "Signing identity \"<name>\" already exists; nothing to do.";
    without `--run` its first line is "This is what --run will do (nothing has been changed):".
- **v11 (2026-12-01, CR19).**
  - Phone notice (AX3; replaces "Not taken. Try again."): "The camera did not take the picture"
  - Mac toast (AX1, `toast.error`): "The camera did not take the picture"
  - Set editor test labels (NC6): `greater_than` "greater than", `less_than` "less than" (the others unchanged: "is any
    of", "is", "at least", "at most", "between").
  - Read-back (NC7): "<label> is greater than <n>[ <unit>]", "<label> is less than <n>[ <unit>]".
- **v12 (2026-12-06, CR20–CR22).**
  - Set editor (OP5, on a type card in an open set): the picture's button `aria-label` "Replace photo, <title>"; the link
    "Use the Original's photo"; the name input's placeholder = the Original's name; the add tile "Add shot to <set
    display name>" (the Original keeps "Add shot").
  - Arranged — next (CR21·U3): "Arranged · AI research queued" / "Arranged" (kept, now after the navigation);
    `toast.error` "Could not mark the session arranged: <message>".
  - The delete toast "Photo denied · Undo ⌘Z" (kept; now shown at the tap).
  - Refusals (IA5 (b)): the Mac's `refusalText(code)`, the phone's PL5 notices and IR3's toast (all kept as they are).
- **v13 (2026-12-06, CR23–CR24).**
  - Phone, Sessions screen (PS5): the box's placeholder "SKU, title or barcode"; "Open sessions"; "No open sessions";
    "Show more"; group headings "Sessions", "Start a new session", "New item · <SKU>"; "in the shop" (a shop product's
    mark); "Searching…"; "Nothing found"; "Searching the shop…"; "Shop unavailable"; "<n> photos" / "1 photo";
    "Published"; "Arranged".
  - Phone, shooting (PS6–PS8): "‹ <SKU>" (`aria-label` "Sessions"); "Done"; the Menu's "Arranged — next" and "Sessions".
  - Phone notices (PS4, PS11): `remote_item` "Bring this item back on the Mac to shoot it"; `not_found` (a session
    action) "That session is no longer on the Mac"; `sku_collision` "That SKU is taken. Try again."; `session_changed`
    "Session changed on the Mac" (kept); "No barcode found". The scan button's `aria-label` "Scan a barcode".
  - Phone, set-fields step (PS10): "Set in use: <name>" / "Set in use: Original"; "Start shooting"; "Change this on the
    Mac".
  - Phone, New item sheet (PS9): "New item"; "SKU"; "Type"; "Start shooting".
  - Mac toast (MF2 (d)): "Opened on the phone".
- **v14 (2026-12-06, CR25).**
  - Set editor (CU1): the unit picker's `aria-label` "Unit of condition <k>"; its options are the units' short names
    ("mm", "cm", "m", "in", "kg", "lb", "g"; a unit without a short name shows its code). No other new text: the set's
    title and sentence keep PR6 / NC7's words with the chosen unit.
  - Framing (FM): no new text; a refusal still reads "Not saved: <message>" (Mac) and the PL5 notice (phone).
- **v15 (2026-12-08, CR26–CR27, changelog E13).**
  - Sessions list (BA5–BA7): the header box's `aria-label` "Select all unpublished sessions" (was "Select all
    publishable sessions"); the bar "Review & publish <p>"; the ⋯ `aria-label` "More actions for the selected
    sessions"; menu items "Research again (<n>)", "Write texts again (<n>)"; toasts "Research again: <q> queued · <s>
    skipped" / "Research again: <q> queued", "Write texts again: <q> queued · <s> skipped" / "Write texts again: <q>
    queued"; `toast.error` "Could not queue: <message>".
  - Compare (CP v15): the description "Show another shot beside this one, of this item type or another. It changes
    neither template." The title "Compare with another shot", the steps and "Back" unchanged. The service's refusal
    text "compare with another shot".
  - Page view (PV): the button `aria-label` "Page view"; its `Hint` name "Page view", key "G", description "Shows the
    photos as the shop page will: two per row, in publish order"; "The page could not be read."; "Nothing will be
    published yet."
- **v16 (2026-12-08, CR28–CR29, changelog E14).**
  - Details (KS5): "Loading the form…" where the fields go on a first open. No other new text: the Sessions page keeps
    its loading state and messages of today; the log lines are §4.25's.
- **v17 (2026-12-08, CR29–CR31, changelog E14 second and third amendments).** No new text. Details' "Loading the form…"
  (v16) stands; every other screen keeps its loading state, errors and toasts of today (shown only when nothing is kept).
- **v18 (2026-12-09, CR32, changelog E15).** None. No screen, setting or message changes; the log lines are §4.27's.
- **v19 (2026-12-09, CR33, changelog E16).** "Changed after publishing" reasons (`changeReasons`, PD3), words as book
  `08D` §18 rule 2 writes them: `new_drawings` = 1 → "New dimension drawing"; `new_drawings` = n ≥ 2 → "<n> new
  dimension drawings"; `drawings_redrawn` → "Dimension drawing redrawn". Order of the reasons: new photos · Capture One
  edits · new dimension drawings · Dimension drawing redrawn · "edited in the app"; the fallback ("changed before this
  version noted why" / "changed") only when there is no reason. The pill reads "Changed after publishing · <reasons
  joined by ' · '>" as today. No other text; the log line is §4.28's.
- **v20 (2026-12-09, CR34, changelog E17).**
  - **The drawing's card** (LC6 (i)): `Found <n> <plural>, the field has <m>` (n = 1: `Found 1 extension, the field has
    2`); `Show where each <part> starts and ends`.
  - **The spots instruction** gains, after its existing text: "For each Parts line, find every separate <part> of the
    piece along the named side and give where each one starts and ends, in the order given. Return none if you cannot
    see them." The input line: `Parts: <part> — along the <side>, <left to right | top to bottom>`.
  - **The line editor** (LC8 (b)): rule label `Repeated parts`; fields `Part name`, `Side`, `Show the total`; summary
    `Repeated parts · <part> · <side> · row <r+1>` and ` · total` when on. Refusals shown as today (the service's
    texts, LC6 (a)–(b)).
  - **Settings → Dimensions** (LC8 (a)): the row's select `Field` (`aria-label` `Field of <name>`); the duplicate refusal
    `duplicate dimension <key>` shown as today's add refusal is.
  - **Place points** (LC8 (c)): `<Part> <i>` (`Extension 2`), `· not placed` as today, handles `<Part> <i> · start`,
    `<Part> <i> · end`.
  - **The Dimensions strip** (LC7 (e)): `<dimension name>: 50 cm, 50 cm` under the view's drawing.
  - **The form** (LC8 (d)–(e)): `cm` after a length's box; the list's `Add` (`Add an entry to <label>`), remove
    (`Remove entry <i> of <label>`), boxes `<label> entry <i>`; `At least <min>`, `At most <max>`. **The phone:** the same
    `Add` and remove, no "Change this on the Mac" for a list.
  - **The writer's facts** (LC9 (e)): `120 cm`; `50 cm, 50 cm`.
- **v21 (2026-12-09, CR35, changelog E18).**
  - **Settings → Illustrator** (ES2 (e)): the row title `Exported shape`, its line `The drawing's frame in the shop.
    Nothing is cropped; the space around the drawing stays transparent.`; the select (`aria-label` `Exported shape`)
    with, in this order: `Square (1:1)` (`1:1`), `Portrait (4:5)` (`4:5`), `Portrait (3:4)` (`3:4`), `Portrait (2:3)`
    (`2:3`), `Landscape (4:3)` (`4:3`), `Landscape (3:2)` (`3:2`), `As drawn` (`as_drawn`). A refusal: `Not saved:
    <the service's text>` as the other fields (ES2 (c)'s texts).
  - No other text: the card, the large view and the strip keep theirs; the log lines are §4.30's.
- **v22 (2026-12-09, CR36, changelog E19).**
  - **The line form** (LA5): the group `Placement` with `Outside`, `Across`; the slider `Height in the opening` (its
    value shown as `<n> %`, its line `From the floor up; 50 % is the middle of the opening.`). `lineSummary` of an Across
    line: `Gap · across · <n> %`, `Named spot · across`; Outside lines as today (`Outer edges · bottom · row 1`).
  - **Sum lines** (LA5 (e)–(f)): the "Add line" choice `Sum of…`; its panel `Sum of` with a checkbox per dimension
    (`aria-label` = the dimension's name) and the button `Add sum line`; a sum line's name `<A> + <B>`; its form `Line <A>
    + <B>` with the group `Sum of`.
  - **The card** (LA3 (f)): `<A> + <B>: <A> has no value`; `<A> + <B>: <A> and <B> have no value`; `<A> + <B> + <C>: <A>,
    <B> and <C> have no value`.
  - **Refusals** (LA2 (h), LA3 (b), LA4 (a)), shown as the editor shows a refusal today: `extent and repeated parts lines
    are drawn outside`; `the height in the opening must be between 0 and 1`; `this sum is already on the view`; `a sum
    needs two or more dimensions`; `a sum needs a dimension`; `a dimension is in the sum once`; `a sum line cannot be
    repeated parts`; `the total is now a sum line`.
  - **Removed:** the checkbox `Show the total` and the summary's ` · total`.
  - The log lines are §4.31's.
- **v23 (2026-12-10, CR37, changelog E22).**
  - **The Needs points card and the large view** (NV7 (f)): the button `Not on this piece`, between `Place points` and
    `Remove`.
  - **The left-out line** (NV7 (g)): `<name> is left out · ` and the button `Show it again` (`Shelf height is left out ·
    Show it again`).
  - **The reason** (NV1 (f)): unchanged texts (`Show where "<name>" goes`, `Show where "<spot>" is`, the parts texts,
    `Place the points of a line`); `<name>` is the label, else the field's label, else the key, in every composition.
  - Refusals are the existing codes (`illustration_action_refused`, `not_found`), shown as the card shows a refused
    action today. The log lines are §4.32's.
- **v24 (2026-12-10, CR38, a defect).**
  - **A shot with no photo** (VS5): `exampleReason('invalid_value: the shot has no example photo')` = `this shot has no
    photo yet; add it in Shooting templates`; the page alert `The example drawing could not be made: this shot has no
    photo yet; add it in Shooting templates`.
  - The service's refusal text is unchanged (`the shot has no example photo`, `va3a_c8b`). No other text; the log line
    is the existing `view_setup.example`.
- **v25 (2026-12-10, CR39, changelog E23).**
  - **The line card's Side** (BE10 (a)): `Left`, `Right`, `Beside the part` (an up-down line); `Top`, `Bottom`, `Beside
    the part` (a left-right line); `aria-label` `Side` as today.
  - **The hint** (BE10 (b)), `besideHint(side)`: `Stands beside the part it measures on each piece; otherwise <side>.`
    with `<side>` the fallback in lower case (`Stands beside the part it measures on each piece; otherwise right.`).
  - **Refusals** (BE1 (b)), shown as the editor shows a refusal today: `a line drawn across has no side to choose`; `an
    aligned line has no side to choose`.
  - **The setup agent's instruction** (BE9 (b)), `SETUP_INSTRUCTION`, exactly: `Identify the drawn measurement line.
    Give one proposal, one question, or say you cannot tell. Use only the supplied fields and answer the strict schema.
    Set beside to true when the line measures one part of the piece that stands away from the piece's middle (its ends
    lie on that part, for example the height of a cabinet at one end of a bench) or when the person's words name a part
    ("the cabinet", "the drawer unit"), and then say in the sentence that the line will stand beside that part on each
    piece, whichever side it is on; otherwise false.` The proposal's sentence is the model's (no fixed text).
  - No other text; no new log line (a switch's recompose is `illustrator.redrawn … reason=lines calls=0`).
- **v26 (2026-12-10, CR40, changelog E24).**
  - **Where** (`crossingSide(side)`): `top` → `on top`; `bottom` → `at the bottom`; `left` → `on the left`; `right` →
    `on the right`.
  - **The example drawing** (XG9 (a)), `exampleCrossingNote(c)`: `<first> and <second> cross on the example drawing.
    Put <first> <where>?` when `c.side` is set; else `<first> and <second> cross on the example drawing. Try <first> on
    another side or row?` (`Width and Shelf height cross on the example drawing. Put Width on top?`).
  - **Try on** (XG9 (b)), `tryCrossingNote(c, n, m)`: `<first> and <second> cross on <n> of <m> pieces. Put <first>
    <where>?`, else `… Try <first> on another side or row?`; `piece` instead of `pieces` when `m` is 1 (`Width and
    Shelf height cross on 4 of 5 pieces. Put Width on top?`; `Leg gap and Width cross on 1 of 1 piece. Put Leg gap on
    top?`).
  - The note's `aria-label`: `Lines that cross`. `<first>`, `<second>` are the names the Mac sends (a sum line's
    `A + B`). No other text; no log line.
- **v27 (2026-12-11, CR41 and CR42, changelog E25).**
  - **CR41** log line, once per saved item type per runner turn (LN2): `illustrator.guide_saved item_type="<item
    type>" sessions=<n>` (the type Debug-quoted, e.g. `item_type="Coffee Tables" sessions=12`). No window text.
  - **CR42, the Publish window's drawings line** (PA7, `drawingsLine(item)`; `sent` = `drawings_sent`, `now` =
    `drawings_approved_now`, `flagged` = `drawings_flagged_now`, `notReady` = `drawings_not_ready`, each 0 when absent):
    no line when `sent` and `notReady` are both 0; else `Dimension drawings: <sent> sent`, then, when `now` > 0,
    `, <now> approved by this publish`, then, when `flagged` > 0, ` (<flagged> flagged by the check)`, then, when
    `notReady` > 0, ` · <notReady> not ready, not sent`. Examples: `Dimension drawings: 2 sent, 1 approved by this
    publish (1 flagged by the check)`; `Dimension drawings: 2 sent`; `Dimension drawings: 1 sent, 1 approved by this
    publish · 1 not ready, not sent`; `Dimension drawings: 0 sent · 1 not ready, not sent`. The numbers are written as
    digits, no plural forms change.
  - **The Check button** (unchanged label `Check`, unchanged action: opens the session and closes the window) is shown
    when `now` > 0 or `notReady` > 0.
  - **The card's pill** (PA6 (b), `pillOf`): `Approved by publishing` (tone `ok`) for an approved `to_check` /
    `needs_check` card with `approved_by_publish`; `Approved` otherwise, as today.
  - **CR42 log line**, once per session after the confirmation's commit when it approved any (PA4):
    `publish.drawings_approved session=<session id> approved=<n> flagged=<m>`. No other text.
- **v28 (2026-12-11, CR43, changelog E26).**
  - **Place points' status line after Done** (PX3 (b); `<name>` is the first missing `PlaceLine.name`, e.g.
    `Extension 2`, `Depth`; `<n>` is the number of the other missing lines, in digits):
    - one missing: `Saved. <name> still needs its points.` (`Saved. Extension 2 still needs its points.`);
    - more: `Saved. <name> and <n> more still need their points.` (`Saved. Extension 2 and 1 more still need their
      points.`).

    In `.dimension-stage-notes`, `role="status"`, above the error line.
  - **The crossing notes** (§6 v26) keep their words; `<first>` and `<second>` are now always PX4's names (`Extensions
    and Width + Extensions cross on the example drawing. …`).
  - No other text; no log line.

## 7. Tracker
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current (2026-11-28): all
three `NOT_STARTED`. (2026-11-29, v2: CR1–CR3 APPROVED per their Tracker lines; `CR4_photo_numbers_and_paid_cost`
`NOT_STARTED`.) (2026-11-29, v3: CR1–CR4 APPROVED per their Tracker lines; `CR5_live_measurements` `NOT_STARTED`.)
(2026-11-29, v4: CR1–CR5 APPROVED per their Tracker lines; `CR6_right_shot_and_smooth_live` `NOT_STARTED`.)
(2026-11-29, v5: CR1–CR6 APPROVED per their Tracker lines; `CR7_simple_view_and_frame_position` `NOT_STARTED`.)
(2026-11-30, v6: CR1–CR7 APPROVED per their Tracker lines; `CR8_property_rules` and `CR9_rule_editor_and_session_fields`
`NOT_STARTED`.) (2026-11-30, v7: CR1–CR9 APPROVED per their Tracker lines; `CR10_rule_sets_and_order_per_set` and
`CR11_all_fields_and_comparison` `NOT_STARTED`.) (2026-11-30, v8: CR1–CR11 APPROVED per their Tracker lines;
`CR12_fewer_trips_and_fixes`, `CR13_instant_actions` and `CR14_quick_picture` `NOT_STARTED`.) (2026-12-01, v9: CR1–CR14
APPROVED per their Tracker lines; `CR15_shutter_first`, `CR16_framing_on_the_quick_picture` and
`CR17_shop_values_review_and_writer` `NOT_STARTED`.) (2026-12-01, v10: CR1–CR17 APPROVED per their Tracker lines;
`CR18_smooth_updates` `NOT_STARTED`.) (2026-12-01, v11: CR1–CR18 APPROVED per their Tracker lines;
`CR19_shutter_always_fires_and_number_conditions` `NOT_STARTED`.) (2026-12-06, v12: CR1–CR19 APPROVED per their Tracker
lines; `CR20_split_reframe_and_set_photos`, `CR21_instant_standard` and `CR22_instant_everywhere` `NOT_STARTED`.)
(2026-12-06, v13: CR1–CR22 APPROVED per their Tracker lines; `CR23_phone_sessions` and `CR24_phone_start_session`
`NOT_STARTED`.)
(2026-12-06, v14: CR1–CR24 APPROVED per their Tracker lines; `CR25_split_frame_and_rule_units` `NOT_STARTED`.)
(2026-12-08, v15: CR1–CR25 APPROVED per their Tracker lines; `CR26_batch_and_compare` and `CR27_page_view` `NOT_STARTED`.)
(2026-12-08, v16: `CR28_screens_open_at_once` and `CR29_screens_kept_in_the_window` `NOT_STARTED`; CR26–CR27 per their
Tracker lines.)
(2026-12-08, v17: `CR29_screens_kept_in_the_window` (re-planned), `CR30_window_reads_one_client` and
`CR31_phone_reads_one_client` `NOT_STARTED`; CR26–CR28 per their Tracker lines.)
(2026-12-09, v18: CR26–CR31 APPROVED per their Tracker lines; `CR32_database_stays_fast` `NOT_STARTED`.)
(2026-12-09, v19: `CR33_published_not_drawn` `NOT_STARTED`; CR32 per its Tracker line.)
(2026-12-09, v20: CR32–CR33 APPROVED per their Tracker lines; `CR34_lengths_in_cm` `NOT_STARTED`.)
(2026-12-09, v21: CR32–CR34 APPROVED per their Tracker lines; `CR35_export_shape` `NOT_STARTED`.)
(2026-12-09, v22: CR32–CR35 APPROVED per their Tracker lines; `CR36_lines_across_and_sums` `NOT_STARTED`.)
(2026-12-10, v23: CR32–CR36 APPROVED per their Tracker lines; `CR37_nothing_to_draw` `NOT_STARTED`.)
(2026-12-10, v24/v25: CR37 APPROVED per its Tracker line; `CR38_set_view_examples` and `CR39_beside_the_part`
`NOT_STARTED`.)
(2026-12-10, v26: CR38–CR39 APPROVED per their Tracker lines; `CR40_cut_at_crossings` `NOT_STARTED`.)
(2026-12-11, v27: CR40 APPROVED per its Tracker line; `CR41_lines_reach_drawings` and `CR42_publish_approves_drawings`
`NOT_STARTED`.)
(2026-12-11, v28: CR41–CR42 APPROVED per their Tracker lines; `CR43_place_points_parts` `NOT_STARTED`.)

## 8. Points recorded by planning (no card; each is a delegated choice the narratives state)
- **Book rows the code will lead** (added to `docs/guide/01_product.md` §Book pending updates by the milestone that
  makes them true; folded into the book by the orchestrator): 07A MC-13 `list.url` → Tags (CR2·U4, SL5); 08B MC-A8 /
  MC-A11 the cost ledger that retention keeps (CR1·U3, SP1).
- **"Look again" counts as Research** (SP3), not Writer.
- **A plain mouse wheel no longer zooms a photo** (ZM1: A35 makes two fingers move the zoomed photo); ⌘/ctrl + wheel
  and the click still zoom.
- **Cancel in the batch confirmation keeps the selection** (BP1), so a form can be fixed and the batch reopened.
- **Keep link is off on Google's own pages** (SL4: a search page is not where information came from).
- **The arrange slot keeps its width for an archived session** (HD2): a blank space rather than a moving header.
- **Earlier runs' costs** (before the ledger existed and already past the record period) are in the totals and by
  source, not by stage (SP4).
- **(v2, CR4) Costs orphaned before CR4** (a session deleted under CR1–CR3) count in every period and stage as source
  Research, in no session entry (SP1 v2 step 1): their run is gone, so neither can be known.
- **(v2, CR4) Two deleted sessions are two "Deleted session" entries** (one per deletion, SP5 v2), not one merged line.
- **(v2, CR4) Book row the code will lead** (CR4 adds it to `docs/guide/01_product.md` §Book pending updates): 08B MC-A7
  reuse — a photo look is reused only from a run of the same instructions version (EK1A).
- **(v3, CR5) A repeat pull costs no air time** (finding of the plan, from lab Exp. 07: every pull ≤ 1 ms over Wi-Fi at
  ~400 a second while all frames arrived): the SDK buffers the camera's stream and a pull copies it on the Mac. Repeats
  are not changed (no pacing change in CR5); the measured session confirms it through `pull_ms_*`.
- **(v3, CR5) The swipe feedback in the Preview stays** (NH1): D22 removes standing help texts, not feedback shown while
  a finger moves; the same for the TEMPLATE pill, mode pill, AF chip, exposure and split labels.
- **(v3, CR5) The Mac's Wi-Fi values come from CoreWLAN** (no admin, no new crate, no SSID/BSSID so no Location
  prompt); whatever macOS does not give shows as `-`.
- **(v3, CR5) Other tracks' documents CR5 makes stale** (the orchestrator folds them; CR5 does not edit them):
  `master_plan_live.md` §4.6 (log lines: `live.source … via=`, the extended `live.viewer`, `phone.viewer` fields, the new
  lines) and §5 PH5 (phone → Mac text now also `client_stats`, LM6; pings carry a number), §6 (the photo drawer's hold
  hint text, line 784, removed by NH1).
- **(v4, CR6) The late-report window is 15 s** (LR1 (3)). It is taken from F16/F20's ~12 s, with a small margin. A
  helper report later than that, or one after a session switch between the file and the report, does not match: the
  file stays bound at arrival (CS6), the exposure waits, and the "taken but not received" notice shows after 60 s.
  Visible, never a silent misplacement.
- **(v4, CR6) A known limit that stays** (10E R-I26 (3), the FIFO rule, not changed by D23). A shutter whose file
  never comes (a cancelled shot, a lost upload) stays `expecting`. Within 300 s it takes the **next** file of its
  session, and the files after it shift by one until the window closes. The notice after 60 s shows it, and
  CS2's counter runs correct what the camera's numbering can tell. Changing this needs a new association idea (e.g.
  the camera's file number at the exposure). It is recorded for a later entry, not built.
- **(v4, CR6) Strays filed with no session stay Unassigned files** (10E R-I28). They are never matched to a shutter
  of a session.
- **(v4, CR6) The sweep covers the download; a refresh does not sweep** (SW2). A newer version of a picture already
  shown replaces it when loaded. The reframe editor is unchanged.
- **(v4, CR6) The paced picture adds at most 0.15 s** (PB2: `PLAYOUT_DELAY_MS` 150; the prompt's example). The first
  frame after a hold shows at once. After a stall the newest frame shows and the burst is skipped. The new
  `age_ms_*` measures what the owner sees, so a later entry can trade more smoothness for more delay on evidence.
- **(v4, CR6) The probe waits 3 s** (RV1 `PROBE_MS`), because the hidden phone's pongs took up to 3.5 s in the 29 Nov
  log while its radio slept. A false "stale" costs one quick reconnect.
- **(v4, CR6) Not verified, made visible:** the installed helper copy may be re-signed at every start, so its hash
  never equals the bundle's. The new `camera.helper_copy` line shows it. It is harmless and not changed.
- **(v4, CR6) Other tracks' documents CR6 makes stale** (the orchestrator folds them; CR6 does not edit them):
  - `master_plan_live.md` §5 CS5 (the late match, LR1), PH5 (the `clock` text, CK1), PH6a and its LV-D21 (1) look
    (SW), PH7 (playout PB, probe RV), §4.6 (log lines §4.7).
  - `docs/implementation/backlog.md` "P57 reviewer r1, late-exposure match runs on every exposure" (resolved by LR).
  - Book rows the code will lead (CR6 adds them to `docs/guide/01_product.md` §Book pending updates): 10E R-I25's
    late match (LR); 10J's phone playout ≤ 150 ms and the `clock` text (PB, CK).
- **(v5, CR7) "Holding live in the Preview" is the Preview's hold** (SV4). The Preview never shows live frames: its hold
  shows the template through the photo. Simplified view removes that hold's "TEMPLATE" pill and the overlay bar's word,
  as on the live screen. CR7 adds a Book-pending row to `01_product.md` so the orchestrator can fold the wording into
  LV-D22.
- **(v5, CR7) No "Clear focus" control in simplified view** (SV5). A new tap replaces the focus point, and a change of
  shot or Retake clears it, as today. The narrative offers a "Clear focus" button in the ⋯ drawer if the owner wants
  one.
- **(v5, CR7) Toasts stay in simplified view** (SV3). They are the app's short messages under the top edge, gone after
  1.4 s, not text on the live picture.
- **(v5, CR7) Basic is the live screen's double-tap only** (DT2). The Preview's double-tap keeps zooming. Basic keeps the
  focus point and the guides. A hold released and tapped again within 300 ms also counts as basic (harmless: the
  opacity goes back to 35 %).
- **(v5, CR7) The frame position is % of the room the zoom leaves** (FP1), saved when the drag ends. At zoom 0 nothing
  moves. A position chosen at one zoom is kept when the zoom changes.
- **(v5, CR7) Other tracks' documents CR7 makes stale** (the orchestrator folds them; CR7 does not edit them):
  - `master_plan_live.md` §5 PH6 (`PhoneShot` + `frame_position`) and HB6 (`tapToFrame` about the crop's origin).
  - `master_plan_templates.md` §5 P8 (`zoomed` with the position; the pending position beside `pending_zoom`).
  - Book 10J LV-D22's "holding live in the Preview" (Book-pending row above).
- **(v6, CR8) "Keeps its place" means its shot** (RU3). A placed photo's slot is a final number; a change of rule that
  inserts or removes a shot renumbers, so the slot is remapped to the same container's new number. Its Main position
  follows the new final order; its framing is untouched. Reading "place" as the number would put the photo of shot 2 into
  the rule's new shot 2 and ask for shot 2 again (A15 would fail). Template edits keep 10G §7 as today (no remap).
- **(v6, CR8) A photo whose shot the new rule leaves out** stays in Main after the shots, counted and marked as
  differing; Back to template moves it (to Condition while the shot stays left out). If the rule changes back, it stays
  until Back to template (RU4).
- **(v6, CR8) An unaccepted AI suggestion is not a property yet** (PR2): it does not choose a rule until accepted. Values
  from the item form, Shopify, preset defaults and the session-creation step count.
- **(v6, CR8) Units are converted only by the shop's own unit names** (PR3: mm, cm, m, in; g, kg, lb, MC-A1's exact
  factors). A value in a unit without a known factor matches no number condition, so that item falls back to the type's
  template (visible: the Template window says so).
- **(v6, CR8) A field removed from the type's form** (Customize) or from the shop makes conditions on it hold for no item:
  the rule stops applying until fixed, and the editor shows it (PR4, RE3). A choice option the shop removed stays in the
  condition as a stale value, because an item can still hold it.
- **(v6, CR8) Built-in fields are not offered as properties** (title, search title, tags, description, "Restoration
  done"): 10G §11 rule 6 lists the shop metafields of the type's form.
- **(v6, CR8) A rule with no condition, or an incomplete one, never applies** (PR5); it is kept while the person edits it.
- **(v6, CR8) Known limit: undo across a change of rule.** A history step recorded before the change restores its
  recorded slot number, which now names the rule's container at that number. The same class as a template edit
  mid-session today; recorded, not built.
- **(v6, CR8) A shutter already fired for a shot the new rule leaves out** goes to Condition when its file arrives (CS3).
  Rare and visible.
- **(v6, CR9) The read-back sentence is "<item type> where …"** ("Table where Extensions is 2"), not the book's plural
  "Tables where …": item types are the shop's words (Swedish, compound names), so no plural is made up.
- **(v6, CR9) The New session dialog shows the step for every session of a type whose rules use properties**, prefilled
  (one press of Enter when nothing needs changing). The narrative offers "only when one of them is empty".
- **(v6, CR9) A type shot in a rule keeps the type's name, description and photo** (a rule changes framing or leaves a
  shot out, 10G §11 rule 2); its × leaves it out without a confirmation (Bring back undoes it).
- **(v6) Other tracks' documents CR8 makes stale** (the orchestrator folds them; CR8 does not edit them):
  `master_plan_live.md` §5 CS1–CS8 and PH6 (they read "the session's template": now the effective template, RU1;
  `PhoneSession.rule`, `PhoneItem.item_type`), `master_plan_templates.md` §5 P1 ("templated" = the effective template
  non-empty) and the vocabulary of 10G §2 (a rule, the effective template). Book row the code will lead (CR8 adds it to
  `docs/guide/01_product.md` §Book pending updates): 10G §11 rule 4's "keeps its place" read as "keeps its shot" (RU3).
- **(v7, CR10) "Once dragged in a set" = once the Original's shots are reordered in that set** (RE1 v7). A drag that only
  moves an added shot among the Original's shots keeps the set following the Original (§11 rule 2's "added shots where the
  person placed them"), so later reorders of the Original still reach it. Once own, an order stays own until "Use the
  Original's order". Book row the code will lead (CR10 adds it to `01_product.md` §Book pending updates).
- **(v7, CR10) Each order is its own:** a set can have its own final order and follow the Original's shooting order, or the
  reverse; "Own order" and the reset button show for the order on screen and reset only that one.
- **(v7, CR10) A left-out shot does not drag** and keeps its place in a set's own order (it returns there when brought
  back).
- **(v7, CR10) Reordering a set while one of its sessions is open moves no placed photo by number** (RU2 "the same rule,
  other slots", 10G §7, as for the Original today); new shots follow the new order. A **change of set** (a property
  changed) keeps every photo in its own shot (RU3, proven with differing orders, CR10·C4).
- **(v7, CR10) "Rule" stays in code and storage names** (`template_rules`, `RuleDto`, `TemplateRulesService`, the log line
  `template.rule`); every text the person reads says "set" (§6 v7). A set with no complete condition reads "New set";
  older rows stored as "New rule" read "New set" without a data rewrite.
- **(v7, CR10) "Original" in the line is a button** back to the Original; "Previous set"/"Next set" stop at the ends.
- **(v7, CR11) A typed (made-up) value of a choice field matches only items that really hold it** (PR2 reads valid rows; a
  value outside the shop's options is stored invalid at write, `values.rs`). It is useful for an option the shop adds
  later or a stale one; it never matches by a guess.
- **(v7, CR11) Choice values compare by the name rule** (case, accents form, punctuation and spaces folded, `name_key`),
  like text; "round" ticks the same items as "Round".
- **(v7, CR11) A yes/no field offers two ticks and no typed box** (nothing else can be made up for yes/no); conditions stored
  as "is yes"/"is no" keep working and show as the matching tick.
- **(v7, CR11) Money compares the amount only** (one shop currency); dates, colours, links and references compare as text
  by the name rule (so "2024/02/29" equals "2024-02-29").
- **(v7, CR11) Numbers keep "is" as the first test** of a new condition; "is any of" is the last option of the five.
- **(v7, CR11) The title is read from the item itself**; an AI title not yet accepted does not choose a set (as PR2).
- **(v7, CR11) One comparison per card per set**, read live (the compared shot's later edits show; a left-out compared
  shot still shows with its set's framing); it travels with the database like the templates. Deleting the compared
  template, set or shot, or the card itself, removes it without a message.
- **(v7) Other tracks' documents CR10/CR11 make stale** (the orchestrator folds them; these milestones do not edit them):
  `master_plan_live.md` §5 PH (the phone drawer's row "Template" is now "Set"); book 10G §2 vocabulary (a set, the
  Original) and §11 rule 5's "names the rule in use" (now "Set in use", by §12 rule 1).
- **(v8, CR12) The phone's own actions cost no read** (SY3): their answers carry the session; `session` messages that arrive
  while an action is in flight only raise `wanted`. Other changes (the Mac, a photo arriving, a preview) cost one read,
  plus at most one more when messages keep coming during it.
- **(v8, CR12) A view with the same revision as the one shown is applied** (SY3 (1)); it holds the same announced changes
  and possibly later ones. The revision starts at the Mac's wall time × 1000, and the phone forgets the shown revision at
  every reconnect, so a relaunched Mac is never ignored.
- **(v8, CR12) "Last seen" in Settings → Phone is up to a minute old** (SY5).
- **(v8, CR12) The camera check before a cached reconnect waits 3 s at most** (DF1) and, while the camera stays off, is
  tried again at once within P63's recovery window (one small TCP connect every ~3 s, nothing else); a camera that is on
  answers it in milliseconds.
- **(v8, CR12) "Missing images" are treated like a deleted product** (DF3): both come from what the latest publish
  recorded, so neither can change until the item is published again. The line now says which kind each missing image is,
  so the cause of the owner's four `missing=n` items shows in the next log (planning could not read the day's log from its
  session; the causes the code allows are those three).
- **(v8, CR12) Only files the ledger filed skip the 1 s look** (DF5); a file copied into a capture folder by hand still
  waits until it stops changing.
- **(v8, CR13) Actions go to the Mac one at a time, in order** (PL4). At ≈ 20–50 ms per answer on the studio Wi-Fi this is
  invisible, and it makes "undo that action and what was stacked on it" exact.
- **(v8, CR13) Next skips a shot whose photo is on its way** (PL2's `taken`): today's `nextStep` counts only shots with a
  photo, so Next could aim at a shot the Mac then refuses ("shot filled"). Found by planning.
- **(v8, CR13) An action the Mac never answers is dropped after 8 s** (PL5 (d)) and the phone shows what the Mac has; one
  that could not be sent is sent again with the same id when the phone is back (PL5 (c)); after a Mac relaunch unanswered
  actions are dropped, not resent (PL5 (e)).
- **(v8, CR14) The quick picture is the newest live frame when the Mac hears of the exposure** (QP1): ≈ 0.1–0.2 s around
  the moment the camera fired. If the camera's live view goes dark at the shutter, that dark frame could be kept; the
  `quick.kept … age_ms=` line measures it and the try-out looks for it. Choosing an earlier frame needs the hub to keep
  more than one frame (not built).
- **(v8, CR14) The quick picture outranks the camera's embedded JPEG** (QP4): with a quick picture there is no in-between
  picture (owner: no built-in JPEG step); the embedded-JPEG job still runs (it gives the camera frame and is the fallback
  when there was no live picture: then the shot shows the sweep and then that JPEG, as today).
- **(v8, CR14) Framing on the quick picture opens once the photo's file has reached the Mac** (QP5), ≈ 1–5 s after the
  shutter on Wi-Fi; before that the waiting tile shows the quick picture and takes no tap. Book row the code will lead
  (CR14 adds it to `01_product.md` §Book pending updates): 10J LV-D23 (3) "crop and frame on the quick picture".
- **(v8, CR14) A framing made on the quick picture of a photo the camera took upright** (portrait) shows "Re-frame" when
  Capture One's preview arrives (QP4, P58): live view is always the sensor's way round. Visible, never silent.
- **(v8, CR14) Quick pictures are kept at most 24 h** (QP6) in `<data>/quick/`; usually they go seconds after the shutter,
  when Capture One's preview is ready.
- **(v8) Other tracks' documents CR12–CR14 make stale** (the orchestrator folds them; these milestones do not edit them):
  `master_plan_live.md` §5 PH4 (answers, `boot`, `X-PSM-Request`), PH5 (`capture` + `rev`), PH6 (`example_version`, quick
  fields), PH6c (composition on a quick picture), PH7 (reads, SY3), PH9.5 / PH9.5a (replaced by PL), §4.6 (log lines);
  CS (the phone predicts CS1/CS4/CS7, PL3); SW (QP8). Book 10J PH-level wording of "the phone re-reads".
- **(v9, CR15) A shutter names its shot** (SF3, SF6). Sent at once, it may reach the Mac before the shot choice made just
  before it; so it carries the shot the person saw as current, and the photo lands there. A shot choice not yet sent is
  not sent at all (the shutter carries it). Found by planning: without it, "the shutter goes first" would misplace the
  photo of "tap a shot, then shoot at once".
- **(v9, CR15) "No second focus" also holds for the Mac's own shutter** (SF4: it lives where every app capture passes).
  The camera body's own button is the camera's. A new tap (or "clear focus") forgets the earlier success; a focus that
  failed or was not reported never skips the camera's focusing. Book row the code will lead (CR15 adds it to
  `01_product.md` §Book pending updates).
- **(v9, CR15) A session read is reused for up to 2 s** while nothing announced a change (SA3): a template or settings
  edit that announces nothing shows on the phone within 2 s of the next read, as before at the next read.
- **(v9, CR15) The cause of the 0.6 s answers is measured by the implementer on a scaled copy-like fixture** (SA4);
  planning could not read the owner's data. The `phone.view` line then shows the real cost in the owner's next log; the
  cache and the shutter lane do not depend on what the cause was.
- **(v9, CR16) A framing made after the photo arrived still counts** (QF4 (d)): the editor may have opened on the quick
  picture before the arrival; its save goes to the photo unless someone changed the photo's framing after the arrival
  (then "Framing changed on the Mac. Open Reframe again."). Book row the code will lead (CR16 adds it to `01_product.md`).
- **(v9, CR16) On the phone a tap on the waiting tile opens Reframe directly** (QF7); there is no Preview for a photo that
  does not exist yet. On the Mac a click on the waiting container opens Compose (QF8).
- **(v9, CR16) A shot with no quick picture still has nothing to frame until its photo arrives** (QF2 needs the quick
  frame; the sweep alone, as today).
- **(v9, CR17) The shop's value fills every field the person has not decided** (SH2). A value the person typed (the form,
  the New session step) and a review decision (accepted, cleared) stay; an open AI proposal stays open and shows the
  shop's value as its "before" ("Keep previous" restores it). Set conditions read that "before" (PR2 v9).
- **(v9, CR17) Research reads the shop again before every run** (SH4; one extra shop request per run; a failure never
  stops the run).
- **(v9, CR17) The shop's barcode search is new and unconfirmed** (SH5): the filter is Shopify's documented
  `productVariants` search field, but no capture of it exists here; a failure costs only the barcode hits. The try-out
  confirms it; if it finds nothing, the SKU and title search are unchanged.
- **(v9, CR17) Missing in text is a note by default** (WR3); the setting still offers Ask (08C §6's modes are the owner's
  experiments), and an owner who picks Ask after this change keeps it. Book row the code will lead (CR17 adds it).
- **(v9, CR17) The writer has no instruction version to bump** (`INSTRUCTIONS_VERSION` is research's, EK1A); WR3's
  `defaults_version` makes an unchanged stored copy follow the new defaults.
- **(v9, CR17) Arrow keys save once they rest 0.3 s** (TK1), one save per burst of presses, like the zoom slider; a single
  press saves 0.3 s later.
- **(v9) Not folded from the CR14 backlog** (they stay notes): a quick file left by a crash between file and row; the
  phone's own frame leaving early when the Mac kept none; the Mac's sweep in the dark theme; `previews.rs`'s `?`.
- **(v9) Other tracks' documents CR15–CR17 make stale** (the orchestrator folds them; these milestones do not edit them):
  `master_plan_live.md` §5 PH4 (the capture body and answer), PH5, CS5 (the named shot), PH6 (`QuickRef`, `PhoneImage`
  fields), §4.6 (log lines); `master_plan_writer.md` §5 WC5.7 (WR1's words), WC6 (rule 5a), §4 Settings (the
  `missing_in_text` default, `defaults_version`); `master_plan_research.md` MC-A1 (the shop's value as `ai_prior` at a
  run's start); `master_plan_templates.md` FP5 (TK1).
- **(v10, CR18) The quit gives the clean stop 4 s and ends the app by 6 s** (QT1), "a few seconds" of book 11 decision 1.
  A normal quit (the helper answers `quit`) closes in about a second, as before.
- **(v10, CR18) The installer asks with the standard terminate signal** (IN3, QT4), which the app treats like ⌘Q. Not an
  Apple Event: that would add a macOS "Terminal wants to control Session Manager" question. The version before CR18 has
  no such handling and ends at once on the first install (safe by H4, as after a crash).
- **(v10, CR18) The installer copies the new app first, then asks the running one to quit** (IN5): a failed copy changes
  nothing and leaves the open app open.
- **(v10, CR18) One data folder serves one app at a time** (LO1): a development build started on the real data folder
  while the installed app runs would end the other's helper at its start. Development uses `PSM_DATA_DIR` scratch
  (guide `05_working.md`), so this does not arise.
- **(v10, CR18) The installer's first open may need "Open Anyway"** (Gatekeeper, a `.command` from a downloaded zip); the
  app itself then opens without it (IN5 removes the mark). Unsigned scripts cannot avoid this short of notarisation (book
  11: not in the MVP).
- **(v10, CR18) The keychain asks one last time with the first signed version** (SG2, book 11 decision 4); re-making the
  signing identity (a new certificate) would bring the questions back once. Keep the build Mac's login keychain.
- **(v10, CR18) Found by planning, left as they are (the quit's bound covers them):** `App::reopen` (a settings save)
  joins five background threads without a bound while it holds the App's lock; the FTP receiver's runtime is dropped
  without `shutdown_timeout`; the helper copy is refreshed (copied and re-signed) under the supervisor lock, probably at
  every start (CR6 note). Each can still slow a settings save or a start; none can hold up a quit beyond QT1.
- **(v10) The orchestrator's release recipe changes**: after CR18 it is `tools/release/release.sh --sdk <root>` (guide
  `05_working.md`, updated by CR18). The orchestrator's own files (`STATUS_corrections.md`, `docs/process/orchestrator.md`)
  are not edited by this milestone.
- **(v11, CR19) Where the shot moved on, found in code.** The Mac already moved its current shot only at the exposure
  (CS5); the phone moved it at the press (QP7's prediction) and kept it moved until the camera's report or 8 s, and a
  second press in that time named the shot after the missing one. AX changes the phone; the Mac's rule is stated, not
  changed.
- **(v11, CR19) The shutter waits for the camera's answer to the previous one** (NR3): the helper finishes a capture
  (its exposure, or 1.5 s without) before taking the next, so two presses in quick succession are ≈ 0.2–0.5 s apart on
  a held focus, and up to ≈ 6 s apart when the first needed its retry and the camera could not focus.
- **(v11, CR19) Two quick presses before the first report name the same shot** (AX4): if both fire, the second photo goes
  to Condition (CS3), never to the next shot; the person deletes or moves it.
- **(v11, CR19) If both presses of a retry fire** (the first was only late), the second photo also goes to that shot's
  Condition (NR4, NR6); nothing moves on twice. A camera-body press within 3 s of such a capture's exposure is taken as
  that second photo (NR4's tail), the same outcome.
- **(v11, CR19) Long exposures** (a shutter speed over about 1 s) can reach the 1.5 s bound before the camera reports:
  on a held focus that means a second press (its photo to Condition) and, with focusing, a "did not take the picture"
  notice while the photo still arrives. The owner's product shots use short exposures; the try-out says if this shows.
- **(v11, CR19) `af=0` without a hold focuses anyway** (NR1 (ii)): the hold can end (10 s) while the command is on its
  way; the helper then focuses rather than pressing blind. The `capture.af` line says `reason=no_hold`.
- **(v11, CR19) Text fields count as numbers by their saved values** (NC5): the values the person saved for that field
  and type (P67), since a text field has no choices. A field with no saved value offers only "is any of".
- **(v11, CR19) Older builds and the new tests** (NC8): installing an older zip after this one keeps every set; there a
  "greater than 2" acts as "at least 2" and a number test on a choice field matches nothing until the newer build is back.
- **(v11) Carry-over:** RS3's text now names `codesign -dv --verbose=2` (CR18 backlog note 1). The CR18 backlog's other
  five notes stay notes.
- **(v11) Other tracks' documents CR19 makes stale** (the orchestrator folds them; this milestone does not edit them):
  `master_plan_live.md` §5 PH5 (the `capture` message's `failed` now also at `not_exposed`), PH9/QP7's advance on the
  phone, §4.6 (log lines).
- **(v12) D31's book text was not yet committed at planning** (book 11 "Instant actions, one standard", 06 amendment
  2026-12-06, 10G §15, changelog D31 in the working tree of `feature/corrections`). The plans cite it as read on
  2026-12-06; the orchestrator commits the book.
- **(v12, CR20) The split cause, measured in code and arithmetic, confirmed by CR20·U1 task 1.** `adopt_frame_tx`'s
  compatible-master branch replaces the frame's size and keeps the rect's fractions; the fractions of a 3:2 preview are
  ≈ 1.85 px off a split ratio on the 9504×6336 master (≈ 1.6 px for a square), past `validate`'s 1 px. QF5's carry at a
  late match writes values validated on the quick frame onto the preview's frame. `zoomed` keeps the ratio and is not a
  cause alone. If task 1's test finds another path, the unit fixes that path too under FR1 and says so.
- **(v12, CR20) The repair changes the rect only** (FR4): no revision, history step, origin or session change, so an
  exported photo is not marked changed and Capture One is not asked to render again. The next reframe saves as usual.
- **(v12, CR20) Older builds and a set's own photo** (OP1): an older build ignores the three columns and shows the
  Original's photo, name and description for that shot; editing that set's rules in an older build drops the own values
  (its `rule_shot_set` rewrites the row) and leaves the copied file unused in the template's folder until the template
  is deleted.
- **(v12, CR21) Two changes the person may notice from the one classify rule** (IA7): on the Mac, a photo taken off a
  shot to Condition now makes that shot the current shot (as on the phone); on the phone, an unreviewed photo can now be
  classified (as on the Mac). Both follow the book's 06 amendment; the history label is `label_classify`'s on both.
- **(v12, CR21) Which photo opens next is unchanged** (`nextAfterAction`, P7): it is now computed on the shown result
  instead of after the answer.
- **(v12, CR21) The Mac's lane has no time bound** (IA5 (c)): a command always answers (ok or an error); a command that
  never returned would leave its action shown as pending, which the bound exists to catch only on the phone's network.
- **(v12, CR22) The view cache keeps eight sessions** (IA8): enough for a day's switching; older ones read again on open.
- **(v12) Book rows the code leads:** none.
- **(v12) Other tracks' documents CR21–CR22 make stale** (the orchestrator folds them; these milestones do not edit
  them): `master_plan_live.md` PH9 / PL / SY1 / RQ notes (the counter and the memory now live in core; the rules in
  `lib/instant/`), §4.6 (the `action.done` log).
- **(v13) ‹ SKU, Menu → Sessions, Done and Arranged — next all leave the active session** (SX6). The book (LV-D26 (8))
  says camera photos on the Sessions screen go to Unassigned, so the Sessions screen means no session; "back" is a tap
  on the session in the list (it opens again at once from the view cache).
- **(v13) The Mac's Sessions page now finds a session by its item's barcode** (SX2: one search for both apps).
- **(v13) Done replaces the "Free shot" step after the last shot** (PS7); the dock's Free tile still takes a free shot.
- **(v13) ‹ SKU is hidden in simplified view** (SV2 keeps the live screen to the picture and the guides); the Menu's
  "Sessions" is the way out there.
- **(v13) A remote item's session cannot be opened from the phone** (10H §6): the notice says to bring it back on the
  Mac. Its row shows no cover (the Mac does not fetch the shop's picture for the phone).
- **(v13, CR24) New item:** the title is the typed text, or the SKU when nothing is typed; no barcode (the scan fills the
  search box, not the item).
- **(v13) The search box after Done may need a tap on iOS** to bring up the keyboard: Safari shows it only for a focus
  made inside a tap. The focus is set in Done's tap handler; if iOS still holds it back, the box is focused and one tap
  opens the keyboard.
- **(v13, CR24) The barcode decoder** (`zxing-wasm` 3.1.8, MIT): about 45 kB of script and 950 kB of wasm, loaded once at
  the first scan and then cached by the phone (versioned asset). No CDN; the Mac serves it.
- **(v13) The Mac's New session dialog's TypeScript is unchanged** (CR24 moves only its commands' Rust bodies); its look
  and behaviour stay as they are.
- **(v13) The Mac's Header "Arranged — next" stays as CR21 made it** (`instant::arrange` on the session's lane with the
  Mac's ids, then the route's leave). The phone's `finish` composes the same two functions (`arranged::arrange`,
  `session_switch::leave`), so the rule is shared without moving the Mac's lane action off the session's subject.
- **(v13) A Mac click and a phone tap at the same moment:** each side switches once for its own action (SX invariant);
  the Mac follows the phone's last event unless one of its own switches is still answering, in which case it reads the
  active session once afterwards and shows that (MF2 (b)). The phone shows what the Mac's next `session` message says.
- **(v13) A session action on a tethered camera** waits for Capture One's switch (SX5, `session_switch` as today); past
  PL5 (d)'s 8 s the phone drops the pending action and shows what the Mac has (one read). The owner's wireless camera
  returns as soon as the filing target is stored (A16).
- **(v13) Schema:** none. **Book rows the code leads:** none.
- **(v13) Other tracks' documents CR23–CR24 make stale** (the orchestrator folds them; these milestones do not edit
  them): `master_plan_live.md` PH4 (the guard's scope, v13 note), LV-D18's screen list (the Sessions screen, ‹ SKU, Done,
  the set-fields step), §4.6 (the `by=` field of the session actions' lines).
- **(v14) Why the owner's split still refused after CR20** (CR25 "What planning found"): CR20 fitted the stored rect when
  the master's frame was adopted, but nothing told either app the frame had changed (no revision, no event), and the
  Mac's editor keeps the frame it opened with; so the next save was a rect made on the preview's frame, validated on the
  master's. FM fixes both ends: the save names its frame and the core fits it (FM2), the change is announced (FM5) and the
  editor follows it (FM6). Either alone would leave a window (a save in flight at the change; an older phone page).
- **(v14) The 1 px tolerance stays** (FM3): it keeps a split's two halves square and a locked ratio exact in the output.
- **(v14) The refusal is a line of its own**, `composition.refused` (FM4), not more fields on `action.done`: the core's
  save is the one place the Mac's set, Apply framing and the phone's save all reach, and IA9's `action.done` shape (read
  by the guide's recipes) stays as it is. The two lines are logged within the same millisecond range.
- **(v14) The master sites announce the photos they changed** (FM5): one `PhotoChanged` per photo whose frame or rect
  changed, as previews already do. Research's observer notes it as "a change" (MC-A6), as it already does for each
  preview; its own inputs (previews, values) did not change, so it re-runs nothing because of it.
- **(v14) A new condition's unit** (CU2): the book's "the unit the field's values use by default (the item form's
  preselected unit)" read against the code: the item form shows a value's own unit and, for an empty field, the field's
  first unit — which for Shopify is MILLIMETERS (`type_map.rs` :13). So the default is the type's preset default's unit,
  else the unit most of the type's items use (cm for the owner's Sideboards, whose values come from the shop in cm), else
  the first. Each condition's picker changes it in one click. To change: "start every new condition in cm".
- **(v14) Unit changes round at 4 decimals** where the ratio does not end (mm → in: 1800 → 70.8661); units the shop offers
  without a factor in MC-A1 (feet, yards, ounces) keep the typed numbers when chosen. Holding is unchanged (it already
  converts by the same factors, and a value in a unit without a factor matches no number condition, CR8 C4(b)).
- **(v14) The phone's set-fields step shows a measured value with the shop's code** ("190 CENTIMETERS", CR24 PS10's
  read-only line). Not changed here (no new visible UI beyond the picker, owner's prompt); a backlog candidate for a
  small polish round (show the short name, as the set's text does).
- **(v14) The owner's Sideboards set did not apply because its height condition was false** (76 cm is not under 700 mm;
  D33). CR25·C12 proves it, and the converse, with the shop's own value and definition shapes.
- **(v14) Schema:** none. **Wire:** one optional request field. **Book rows the code leads:** 10G §16 decision 1's
  default unit as CU2 states it (the type's preset default, else the unit most of the type's items use, else the first);
  the orchestrator folds it if the owner agrees.
- **(v14) Other tracks' documents CR25 makes stale** (the orchestrator folds them; this milestone does not edit them):
  `master_plan_live.md` PH4b (the optional `made_on`), §4.6 (the `composition.refused` line).
- **(v15) One engine call per batch, not a loop in the UI** (the planning prompt left it open): a single Run again never
  refuses a busy session (it makes a queued run `manual`, or queues one beside a running one), and the writer's request
  never asks whether research finished; a UI loop could not report the skips the book names without copying those rules
  into TypeScript. BA2–BA3 apply them once, in the engine, over the existing per-session paths.
- **(v15) The planning prompt's "unreviewed photos excluded (N2)" is the older rule.** Changelog 44 (1) replaced it for
  publishing: unreviewed photos are published after the Main photos, and `frozen_main` does that; so the page view shows
  them after the Main photos (PV1), as the shop page will.
- **(v15) "Research again (n)" and "Write texts again (n)" count every selected row**; the toast then says how many were
  queued and skipped. Counting ahead would need the engine's rules in the UI.
- **(v15) "Research has finished"** = the latest research run is `finished` or `stopped_at_cap` (a run that stopped at
  its spending cap delivered its results); `failed`, `stopped` and never-researched sessions are skipped
  (`ResearchNotFinished`). **Write texts again uses origin `write_texts`** (the session's own "Write texts" button), so
  no new writer origin.
- **(v15) The day limit and offline are not skips:** the queued run waits at start, as a single Run again's does (07
  amendment's "the day limit as a single Run again does").
- **(v15) Compare lists the own item type first, unmarked**; the card's own shot is left out only in its own set (the
  same shot in another set can be compared: its presets may differ).
- **(v15) The page view shows a split photo as two cells** (the shop gets two pictures) and hides the Dimensions strip
  (book: "no headings, statuses, badges or buttons"); the drawings stay in the normal view.
- **(v15) The page view's choice is kept in `localStorage`** (`photos.view`), the pattern of the Tools panel
  (`tools.hidden`) and the theme: per Mac user and webview, across sessions and restarts; not a setting in the database.
- **(v15) No page view in the Unassigned session** (nothing there is published).
- **(v15) Schema:** none. **Wire:** none. **Book rows the code leads:** none.
- **(v16) Two milestones, not one** (the planning prompt allowed the split): CR28 is the Mac's data side and closes
  green with every read fast, measured and kept; CR29 is the window's memory and only uses CR28's reads.
- **(v16) Two layers keep views, each for its reader:** the window keeps what it showed (first render on a return); the
  Mac keeps every unpublished session's views (an answer in milliseconds for a session the window has not seen this run,
  and for the phone). Both are refreshed by the same change messages; neither is written from.
- **(v16) The Unassigned is kept** (it is never published, and the Mac opens it).
- **(v16) Store timing logs only what is slow** (an acquisition that waited or worked 50 ms or more), plus one
  `view.read` line per screen read and one `screen.shown` line per screen open; a line per acquisition would outnumber
  the camera's lines that already fill the log.
- **(v16) The phone's time to show is the Mac's route time**; the phone's own drawing time is not measured in this
  round (its `client_stats` stay as they are), and the phone loads its pictures as today (no preload on the phone).
- **(v16) "Find what holds the connection"** is two instruments: `store.slow` (who waited and who worked, where, on
  which thread) and `store.held_across` (a lock held while Capture One, the camera or the network is asked). The suite's
  flows must report no `held_across`; a site seen only on the work Mac is fixed in a follow-up from the owner's log.
- **(v16) An overtaken open returns at once** (OW3): before, when two opens raced, the older one could wait for the
  Capture One switch in progress only to be skipped.
- **(v16) A template write refreshes every kept template view**, not only those of the template's sessions (at most ~60
  quick rebuilds in the background; no store read to find which sessions use the template).
- **(v16) A settings save refills the kept set** (the App is rebuilt): one more `kept.ready` line.
- **(v16) The Sessions page opens on its starting question** (Open, no search, page 1), as today, and shows its kept
  answer; another filter, search or page shows its own kept answer at once when chosen. It does not reopen on the last
  filter used.
- **(v16) Kept for the life of the window, 100 per kind** (KS1): more than a week's ~60 open sessions; the oldest is
  dropped beyond it. A reload of the window forgets (the Mac's kept set does not).
- **(v16) Labels in the background are asked without refresh** (no Pricing call while the Sessions page is away); a
  return asks as today.
- **(v16) Settings, Health and the publish confirmation still read on every visit** (rule 7 names the Sessions page, an
  open session and Details).
- **(v16) Other tracks' documents CR29 makes stale** (the orchestrator folds them; these milestones do not edit them):
  `master_plan_illustrator.md` §5 DS2 (the bound of eight, v16 note).
- **(v16) Schema:** none. **Wire:** none (the phone's answers keep their shapes). **Book rows the code leads:** none.
- **(v17) The v16 points "Kept for the life of the window, 100 per kind" and "Settings, Health and the publish
  confirmation still read on every visit" are replaced** by the two points below (E14's second and third amendments).
- **(v17) Kept for the life of the app, without a count bound** (`gcTime: Infinity`), except typed searches (10 minutes
  unobserved). Why: a working day's answers are small (≤ ~60 open sessions' views, a few dozen pages and forms, tens of
  kilobytes each); a bound by count would drop a session the photographer comes back to, which rule 7 forbids; the only
  answers that grow without end are one key per typed text, and those are rarely asked again.
- **(v17) Every read of the window through the client, including Settings, Health and the publish confirmation**
  (third amendment). `usePageData` is retired (CR30): an arbitrary loader is a read the guard cannot see. Health reads
  again at each visit (its numbers move without a message) but shows the last answer at once; the others read nothing
  again until a change message or a write marks them.
- **(v17) An answer is never stale by age** (`staleTime: Infinity`): it changes only by a change message or the window's
  own write, and both update the client. The rule-7 screens (Sessions page, Details) still read again at each visit, as
  the owner asked ("brought up to date in the background"); a session reads again only when its revision moved (CR22).
- **(v17) No refetch on focus or reconnect, no retry, reads never paused offline** (QC1): the app never re-read on focus;
  a refused read is shown as today; the window's reads are local, and TanStack's default would stop them whenever macOS
  reports no network.
- **(v17) The action's shown result is a key of its own** (`shown(subject)`), next to the stored answer, not written over
  it: writing a prediction over the stored answer would let a background read erase a pending action, and a refusal
  could only roll back to a snapshot (dropping later actions too). The fold stays the one rule (IA2); every reader reads
  the shown key, so all parts show the action at once and a refusal rolls back only it.
- **(v17) No `useMutation`.** Writes stay on the commands, the instant layer's lanes and `useAction`; QC7 says what a
  write's answer updates. Adopting TanStack's mutations would duplicate the lanes' ordering, ids and undo.
- **(v17) No React provider needed in tests:** the client layer passes its client explicitly; the shared test setup
  replaces it after each test. The app still puts the client in a `QueryClientProvider` (`main.tsx`).
- **(v17) The search window and the phone each have their own client** (separate webviews / a separate page; they
  cannot share the main window's memory). The Mac keeps all in step (change messages, KV).
- **(v17) A template edit now refreshes a session's kept template view** (QC7): before, the window showed the old template
  view after an edit until the session's revision moved (a pre-existing staleness the CR28 plan records).
- **(v17) Hovering a session row reads it ahead** (QC6); a row already kept and current reads nothing.
- **(v17) CR29 is `difficulty: high`** (the prompt allowed it): it moves CR22's view cache under the workspace's lane and
  revision rule, where a lowered revision or a stale part would show silently.
- **(v17) A new item's SKU and the phone's handshake are never kept** (QC9 (g)): a kept answer would give two items one SKU,
  or hide a relaunched Mac.
- **(v17) Planning could not read TanStack Query's installed source** (not installed yet; no file downloads in the
  planning session). The rows rely on v5's public contract (§3 v17); the implementer installs `^5.108.7` first and
  stops and reports a row the installed version contradicts.
- **(v17) Schema:** none. **Wire:** none. **Rust:** none. **Book rows the code leads:** none. **Other tracks' documents
  made stale:** `master_plan_illustrator.md` §5 DS2 (v17 note; the orchestrator folds it).
- **(v18) One milestone of three units** (the prompt's order): U1 closes green with every query indexed and the check on;
  U2 adds the deletions under a check that already judges their statements; U3 wires them. `difficulty: high` (§3 CR32).
- **(v18) A numbered migration, as the book says** (`023_query_indexes.sql`, indexes only). Consequence for the owner,
  the same as for each of 018–022: **a build from before CR32 no longer opens a database a CR32 build has opened**
  (rusqlite_migration refuses a database whose version is ahead of the build's migrations; from its public contract,
  planning could not open the installed source); going back to an older build means restoring the copy made at start
  (ch12 §Backup). Tables made by ensure steps get their indexes in those steps (they do not exist when 023 runs on a fresh
  database).
- **(v18) The check reads the sources, not a registry.** A registry would need every one of ~400 call sites to register
  its statement, and a statement someone forgot would escape the check, the exact failure rule 1 forbids. Reading the
  sources finds a new statement without anyone's help; what it cannot read (a placeholder, a refused statement) must be
  listed with a reason. SQL is recognised by its upper-case first keyword, as the code writes it.
- **(v18) The claim is split into its two forms** (one kind; every kind but some): an index cannot use `kind` through
  `(?2 IS NULL OR kind=?2)`. The job picked is unchanged (C4). Three job indexes, not partial ones: `count_jobs` and
  `requeue_failed_jobs` take the status as a parameter, which a partial index on a written status cannot serve.
- **(v18) Kept rows (DB2 (c)), and why each:** an export publishing still reads by id (K2) or of a session still open
  (K1, the book's "export of a session not yet published"); a step of a publish not finished (K3, wider than "not yet
  confirmed": a failed item can be retried); the last row of each kind for a photo of an open session (K4, the book's
  "retry failed renders"). **The app's own retry of a failed preview reads no job row** (it is in the previews
  service's memory and the Health line); `requeue_failed_jobs` has no production caller (DB2 (g)). K4 is kept anyway, as
  the book says: it is cheap and keeps the record a person would look at. **"Not yet published" is read as "not
  settled"** (published and unchanged since); a session changed after publishing keeps its rows.
- **(v18) Age is counted from `updated_at`** (when the job finished), two weeks inclusive.
- **(v18) The clearing walks the table by id, 500 rows examined per hold** (not "500 deletions"): each hold is bounded
  whatever the mix of kept and removable rows; a job claim waits at most one batch.
- **(v18) The Capture One hook log is cleared too** (`capture_events`, two weeks): it grows by about 15 rows per photo
  (1,549 for 99 photos in dev, about 900,000 a year) and nothing reads an old row (only `event_rows`, with no production
  caller, and the row's own update right after its insert). The planning prompt asked to include it if it grows per
  photo. **Book row the code leads:** book 11 rule 2 names jobs; the hook log cleared after two weeks is added to
  `docs/guide/01_product.md` §Book pending updates by CR32·U2 (the orchestrator folds it into the book).
- **(v18) `session_changes` is not cleared** and is `SETTLED`: its rows are deleted when their session is published, so
  it holds only the open sessions' changes. Its RAW-rename update is not indexed for the same reason.
- **(v18) The hash question reads the photo's hash or a waiting hash job.** Today's rule ("a hash job ever existed")
  answers the same in every reachable case (a hash job never ends failed, and a done one has hashed every photo of its
  file), so the change is the book's reading, not a new behaviour.
- **(v18) A render retry reuses the file's newest finished row**, never a waiting or held one (DB3): the file's first
  attempt, made while the runner holds the order row, still adds one tracking row; later attempts add none.
- **(v18) A thread of its own** (`db-housekeeping`), not the background loop: a first clearing of a year's table takes
  seconds of batches and would delay the job claims of that loop. It starts after the kept views are ready (or two
  minutes), so never before the first screen; it also runs after a settings save (the App is rebuilt, as the kept views
  are refilled); daily by the clock while the app runs (a Mac asleep through the hour clears at the next look).
- **(v18) `optimize` at open with `analysis_limit=1000` and `0x10002`** (SQLite's advice for a long-lived connection:
  bounded work at open, every table looked at), plain `PRAGMA optimize` after each pass. `synchronous=NORMAL` in WAL mode
  keeps the file intact if the app stops; a power cut can lose the last moments of writes (the book's words).
- **(v18) A slow claim is 5 ms of work** ("longer than a few milliseconds"); its wait keeps the 50 ms threshold, else
  every claim queued behind a view build would write a line three times a second.
- **(v18) No `VACUUM`:** the file does not shrink after the first clearing; SQLite reuses the freed pages, so it stops
  growing.
- **(v18) Schema:** one migration (indexes only) and ensure-step indexes. **Wire:** none. **Texts:** none. **Book rows the
  code leads:** the hook log (above). **Other tracks' documents made stale:** `master_plan_research.md` and
  `master_plan_illustrator.md` (their tables' indexes; v18 notes; the orchestrator folds them).
- **(v19) One milestone of two units** (Rust, then the window), `difficulty: medium`, projection off (§3 CR33).
- **(v19) Two kinds, not one kind plus a flag:** `drawing` (a run delivered a drawing) and `drawing_redrawn` (a drawing
  redrawn without a call). The kind column already is the reason; a flag would need a new column.
- **(v19) The write path decides the kind** (PD2 (b)), passed to `put_illustration` as a required argument. It cannot be
  inferred from the stored row: Use other attempt keeps the drawing's id and changes its picture.
- **(v19) A run's delivery is a "New dimension drawing" whatever the run** (`draw`, `correct`, `place`): the buyer sees
  another picture. Value, line and points redraws are "Dimension drawing redrawn": the same drawing with other lines.
- **(v19) "n new dimension drawings" counts deliveries since the publish:** a view drawn, then redrawn by a person before
  the next publish, counts twice (`session_changes` has no view column; counting views would need one). The start-up
  case of 2026-12-09 (two views per session) reads "2 new dimension drawings".
- **(v19) "Dimension drawing redrawn" is a flag, not a count** (the book gives one text; a width typed in steps would
  count each step).
- **(v19) The words are the book's, with its capitals** ("New dimension drawing", "Dimension drawing redrawn") beside the
  existing lower-case reasons ("1 new photo", "edited in the app"). Order: after Capture One edits, before "edited in the
  app".
- **(v19) Published = `published_at` set** (book: "its last publish confirmed, whatever changed since"); a session changed
  after publishing is still published, so it is not drawn on its own either.
- **(v19) A run queued before the publish is not cancelled by it.** The book's rule is about starting a run; a run already
  queued while the session was unpublished runs, and its drawing reads "New dimension drawing". (The job does not record
  who queued it; a publish takes minutes and drawing runs seconds, so this is rare.)
- **(v19) An out-of-date drawing of a published session waits for Redraw** (PD1 (e)): §6 step 6's "with `auto` redrawn" is
  an automatic run.
- **(v19) The skip is logged once per session per service life** (in memory); a settings save rebuilds the service, so a
  published session may be logged again after one. No line when `auto` is off.
- **(v19) The first turn still visits published sessions** (their no-call redraws run as today); only the queueing is
  skipped, so the start-up stays as quick as today.
- **(v19) The phone is unchanged:** it shows no reasons (nothing under `apps/desktop/src/phone/` reads `changes`).
- **(v19) Schema:** none (new values in a free-text column). **Wire:** none. **Book rows the code leads:** none (book §18
  is the authority). **Other tracks' documents made stale:** `master_plan_illustrator.md` DI5.2, DI5.6, GS.7 (b), PB.6,
  §4.8 (v19 notes; the orchestrator folds them).
- **(v20) One milestone of six units**, `difficulty: high`, projection off (§3 CR34). The prompt's three units became six
  where each closes green on its own (§3 CR34, "Why six units").
- **(v20) The list's minimum and maximum are checked per entry**, from the shop's validations; the single decimal keeps
  `{}` (book §19 rule 3 names the list's minimum only; adding one to every decimal would change today's behaviour).
- **(v20) A comma is converted by the screens, never by the core** (LC1 (e)): the core rejects `12,5`, so a value written
  by any other path (research, the phone's older build) is never misread.
- **(v20) Entries are canonical decimal strings with the trailing zeros dropped** (`25.0` → `25`), like every decimal
  in the app; the comparison with the shop uses canonical forms, so the shop's own spelling never causes a write.
- **(v20) A list condition holds when any entry passes** (book: "true when any entry passes"); `any_of` compares numbers,
  not text, so `50` matches `50.0`.
- **(v20) A guide length is a field used by any guide**, of any item type, the Original or a set (book: "a decimal field
  in a Dimensions guide"): a field is one field everywhere, so its unit cannot depend on the item. The mark is computed
  when the form is read (`form_get`), never stored, so adding or removing a guide dimension changes it at once.
- **(v20) The field change keeps the label when it was a person's** (LC4 (c)) and re-baselines the drawings' snapshots in
  the same transaction (LC4 (e)), so the change itself never redraws a delivered drawing (book: "never redraws a delivered
  drawing by itself"): without the rewrite the start-up scan would recompose every drawing whose field changed and mark
  every published session "Dimension drawing redrawn". The value under the new key is the item's current value of the
  new field: the drawing shows the old field's number until the next change of the new field (the owner moved the
  values, so they are equal).
- **(v20) A list dimension takes only repeated parts for new lines**, and existing lines are kept (book: "the field change
  keeps every line"): a line kept from a Dimension field shows the sum of the entries (LC5 (d)) until the owner changes
  its rule.
- **(v20) The default part name** is the dimension's shown name, lower-cased, one trailing `s` dropped ("Extensions" →
  `extension`); the default side is the top (an extended table's leaves are seen from the front along the top edge),
  total off.
- **(v20) The model is not told the count** (LC6 (d)): it reports what it sees, and the count check against the field is
  what catches a wrong reading (book: "if the call's count differs, nothing is guessed").
- **(v20) Parts are numbered left to right** (or top to bottom) by their start, whatever order the model gives (book:
  "counted left to right").
- **(v20) Humans win per part, and humans for every part settle a mismatch**: the owner placing each extension by hand is
  the book's way out of "Found 3 extensions" (Place points), so a count mismatch with every part placed by hand draws.
- **(v20) The total is optional and drawn one row further out**, from the first part's start to the last part's end (book:
  "and the total"; the owner switches it on per line).
- **(v20) A count change drops the model's parts and asks again**, through CR33's `may_queue` (auto and not published);
  with `auto` off or a published session the line waits for Place points or Redraw. A value-only change never calls the
  model (book rule 4).
- **(v20) The strip states the entries** under the drawing (`Extensions: 50 cm, 50 cm`): the book's "the entries are shown
  in order" on the strip; the segments already show each one.
- **(v20) The phone edits the list** (it edits decimals today; a read-only list would be a step back on the session's
  own phone screen). Older phones show the new kind read-only, as any unknown kind.
- **(v20) Research treats a guide length like a Dimension** (Measured, a measurement answer, converted to cm in tenths,
  half-even, MC-A2): book rule 5 ("converted to centimetres … never copied as found"). The descriptor gains `length_cm`
  only for those fields, so no other field's request identity changes (no needless re-research).
- **(v20) The writer states lengths with cm** (book: "Extensions: 50 cm, 50 cm"); a list that is not a guide length is
  its entries joined by commas.
- **(v20) Inches on the drawing, other list types, a single decimal's minimum, a new template shot:** not here (book §19
  and its last paragraph).
- **(v20) Schema:** none. **Wire:** the phone's `FieldView.kind` value `"decimal_list"` (append-only). **Book rows the
  code leads:** none (book §19 is the authority). **Other tracks' documents made stale:** `master_plan_illustrator.md`
  DI1, DI2, DI4, DI5.7, GS, PP (v20 notes); the shop's shapes into `docs/intention/evidence/` (the orchestrator folds
  them).
- **(v21) One milestone of two units**, `difficulty: medium`, projection off (§3 CR35).
- **(v21) The labels** are the prompt's: "Square (1:1)", "Portrait (4:5)", "Portrait (3:4)", "Portrait (2:3)",
  "Landscape (4:3)", "Landscape (3:2)", "As drawn". **Their order** goes from square outward (4:5, 3:4, 2:3 are ever
  taller; 4:3, 3:2 ever wider) instead of the book's list order, so the choices read as a scale; the stored names and the
  refusal text keep the book's order.
- **(v21) 2:3 and 3:2 give 1067 px** (1066.67 rounded half away from zero), as the book writes (1600 × 1067).
- **(v21) The frame is applied after today's composition** (ES1 (c)): the whole composed drawing (piece, lines,
  numbers, the even border) is scaled to fit and centred. The border is kept, so the frame adds transparent space only on
  the two sides the shape needs; a drawing whose composed shape already matches gets none. Lines and numbers keep their
  size relative to the piece (book rule 2); when the fit is by the short side (a tall drawing in a wide frame) the
  whole drawing, numbers included, is drawn smaller in pixels.
- **(v21) The engine's default is As drawn; the app's is 1:1.** The engine is a package for other apps (HD7): its callers
  and its CLI keep today's output unless they ask for a frame. Inside the app no default exists: every composer passes
  the shape (ES3 (a)).
- **(v21) The renders are not exports** (ES3 (d)): the highlight render (KG.2, for the tape's help page later) and the
  reference render (Settings → Dimensions) stay as drawn, like the reference drawing itself (book rule 5). Keep as guide
  already stores the bare drawing.
- **(v21) The shape is recorded per drawing, not read from the WebP's size** (ES3 (c)): a chair's drawing as drawn is
  already 1600 × 1600, so the size cannot tell a square frame from a square drawing; the record makes "needs a
  recompose" exact and idempotent. Drawings from before CR35 read `as_drawn`.
- **(v21) How a change is noticed** (ES4 (a)): the slot is read live and never rebuilds the service, so the runner's turn
  compares the setting with the last one it saw; on a change every session is visited once, as at start-up. No settings
  hook and no new thread.
- **(v21) The first start after this update recomposes every unpublished drawing to 1:1** (the shipped default reaching
  old drawings): no call, no cost, a few seconds of the runner's time once, each drawing logged `reason=shape`. Published
  sessions, the 2026-12-09 drawings in the shop among them, keep their shape (book rule 4).
- **(v21) The recompose runs whether "Draw automatically" is on or off**: it makes no call, like a value redraw.
- **(v21) A session with a publish under way is left until it ends** (ES4 (b)): its upload reads the frozen WebP by its
  sha, and a recompose deletes the replaced file. When the publish completes the session is published and keeps its
  shape; when it fails or is cancelled the session's next scan (any change, or the next start) recomposes it. A held
  publish counts as under way (it froze its drawings).
- **(v21) Out-of-date, failed, removed and in-progress drawings are not recomposed** (ES4 (h)): a recomposed out-of-date
  drawing would read as current. A drawing whose lines changed, or whose photo has a run under way, is left to that run,
  which composes in the current shape.
- **(v21) A drawing that cannot be read is skipped with a line** (ES4 (f)), and the scan goes on; without that, a missing
  file would stop the session's scan (and its automatic drawing) at every start.
- **(v21) The card and the large view draw the transparency pattern on the drawing's own box** (ES5): today the pattern
  fills the card's square, so a 4:5 drawing inside it would look the same as a square one. Place points (it shows the
  drawing, not the export) and the Keep as guide dialog are unchanged.
- **(v21) No new size target:** the frame's transparent space compresses to almost nothing in a lossless WebP; the
  ≤ 16-colour reduction and the 1600 px edge are unchanged.
- **(v21) Not changed, noted for the orchestrator:** a value redraw during a session's first publish can already delete
  the frozen WebP today (`forget_files` / `sha_in_use` do not look at publish items); CR35 guards only its own path
  (ES4 (b)). A backlog row, not this milestone.
- **(v21) Schema:** one ensure-step column (`illustrations.export_shape`). **Wire:** none. **Book rows the code leads:**
  none (book §20 is the authority). **Other tracks' documents made stale:** `master_plan_illustrator.md` §4.1, §4.5,
  DI5.7, GS.7, §8 "Output size" (v21 notes; the orchestrator folds them).
- **(v22) One milestone of five units**, `difficulty: high`, projection off (§3 CR36).
- **(v22) The gap of rule 1 is 0.25 tick** (0.0025 × the drawing's longer side, about 3 px at 1254 px): today's start
  offset, so lines whose ends are already outside the piece look exactly as before; only ends inside the piece move out
  (LA1 (c)). No setting, as the book says.
- **(v22) "Outside the outline" is measured on the extension's own path** (the last piece pixel between the end and the
  line, LA1 (a)), not on the outline's box: the side view's upper clearance line starts just past the leg it would have
  crossed, and an end under an overhang does not jump to the box's edge.
- **(v22) The opening's height** (LA2 (d)): measured in the gap's middle column, from the floor (the outline's bottom)
  up to the underside of the part above the gap; stored as `across_height`, a share 0–1 from the floor, default 0.5 (the
  middle). The editor's slider runs 5–95 % in steps of 5. When the opening is not clear in its middle (a centre leg), the
  line stays at the measured ends (LA2 (e)) rather than guessing.
- **(v22) Across is a drawing-time placement**: the measured ends and the stored geometry do not change, so a switch
  between Outside and Across, or a new height, recomposes with no call (LA2 (k)), and the spots question is unchanged.
- **(v22) Absent means the rule's default** (LA2 (a)–(b)): every stored gap line becomes Across at the update with no
  data write, and nothing else's stored text changes. The engine's own default is Outside (HD7).
- **(v22) An Across line takes no row** (LA2 (g)); a line switched back to Outside on a taken row moves to the next free
  row instead of being refused (LA2 (i)), since the person did not pick that row.
- **(v22) A sum line has a slot of its own** (LA3 (a)): the rule "one dimension per view" is a database key today
  (`UNIQUE(view_id, dimension_id)`), and every line command is addressed by (view, dimension). A slot id no dimension can
  have keeps the key, the commands and the sets' changes as they are, and lets a sum sit beside its members' lines (the
  book allows it). The same members twice on one view are refused.
- **(v22) The JSON** is `"placement"`, `"across_height"`, `"sum_of": [dimension ids]` (members in the guide's order).
- **(v22) The missing-member text is a caption** (LA3 (f)): captions show in every state of the card, while the reason
  line shows only for needs points / needs check / failed. With two or more missing: "Width and Extensions have no value".
- **(v22) The name** uses each dimension's label, else its field's label (the book's "Width + Extensions").
- **(v22) An edit may leave a sum of one** (LA3 (b)): the update's converted totals are sums of one list, and the book
  keeps them; a new sum needs two.
- **(v22) The converted total is an `extent` line**, as the book says: it spans the whole piece, not only from the first
  part's start to the last part's end as the old total did. The owner can make it a Width + Extensions sum, or remove it.
- **(v22) Sets keep their look at the update** (LA6 (a)): a set that had turned the total off, or left the line out,
  leaves the new sum line out; a set that had turned it on gets its own sum line.
- **(v22) The recompose reuses CR35's path** (LA6 (g)): a stored layout version beside the export shape tells which
  drawings are from before, so the first start recomposes each unpublished settled drawing once (no call, approval
  kept), and never again. Published drawings keep theirs until a composition for another reason, as rule 2 says.
- **(v22) Residual, noted for the orchestrator:** the switch blanks the lines snapshot of the views it converted, so a
  published converted drawing ignores a later line edit until its next composition (any value change, Place points or a
  person's Redraw composes it with the current lines). Unpublished drawings are recomposed at once, so they are not
  affected.
- **(v22) Schema:** one ensure-step column (`illustrations.layout_version`) and one once-only ensure step (flag
  `guide_lines_e19`). **Wire:** two commands and regenerated bindings. **Book rows the code leads:** none (book §21 is the
  authority). **Other tracks' documents made stale:** `master_plan_illustrator.md` §4.1, DI2, DI5.7, GS (v22 notes; the
  orchestrator folds them).
- **(v23) One milestone of two units**, `difficulty: high`, projection off (§3 CR37): U1 the service (which lines count,
  no call for the others, the value that comes later, the marks, approval, the one recompose), U2 the card, the commands
  and the window.
- **(v23) "Not placed" read as not asked and not counted** (NV1 (e)): rule lines keep being placed by their rule (no
  call, no cost), so a value that comes later draws them at once; only call lines wait for a call. Nothing a line without
  a value had placed is ever drawn.
- **(v23) A mark is kept through a new photo** (NV4 (e)): book §22 rule 2 says "reset only when the guide line itself
  changes"; its parenthetical "(as hand points are, §6)" does not hold in the code (hand points are cleared by a source
  change, DI5.6, and kept through a guide-line change). The rule's "only" wins. **Book row for the orchestrator:** §22
  rule 2's parenthetical reads as if hand points reset on a line change; they do not.
- **(v23) Required switched on keeps the mark but ignores it** (NV4 (b), (f)): the line counts again (a required
  measurement is never left out); switching Required off with the line unchanged makes the mark apply again. Dropping it
  would make a toggle back and forth lose the person's choice.
- **(v23) The asked line** (NV1 (f)): the reason and the third button name the same line, the first counted unplaced
  `example` line, else the line today's reason names; so "Not on this piece" always leaves out the line the card asks
  about, and a second unplaced line is asked next.
- **(v23) Approval is asked again only on the transition into Needs points** (NV5): a drawing that already was Needs
  points and stays so keeps its (false) approval; a place run that ends To check or Needs check keeps approval as today.
- **(v23) Version 2 recomposes only Needs points drawings** (NV6): no other drawing's state, lines or pixels change, so
  the one-time recompose touches only drawings that may unblock. A published one blocked only by lines without a value
  stays Needs points until its next composition (book §20 rule 4); its card then names no unplaced line and offers no
  third button (the asked line is computed over counted lines only, NV7 (a)–(b)), and Redraw or a value change composes
  it.
- **(v23) Place points, Keep as guide, the highlight render and Try on are unchanged**: Place points draws over the
  counted lines' stored geometry; Try on asks every example line (book §22 rule 3, the Settings preview is not a piece).
- **(v23) The sum caption stays** (LA3 (f)): "Width + Extensions: Width has no value" explains a sum not drawn; it is a
  caption, never an unplaced name, so it does not block.
- **(v23) A place run asks every counted call line** (NV3 (b)), one call per kind (spots, example), as today: a value
  that comes later costs one run for the view, not one call per line.
- **(v23) Button order on Needs points:** `Place points`, `Not on this piece`, `Remove` (the main action first, the
  destructive one last).
- **(v23) Schema:** one ensure-step column (`illustrations.not_on_piece`), no flag. **Wire:** two commands, two card
  fields, regenerated bindings. **Other tracks' documents made stale:** `master_plan_illustrator.md` DI3.7, DI4, DI5.6,
  DI5.7, IS1, IS5, GS.7 and `master_plan_settings.md` XC.1–XC.2 (v23 notes; the orchestrator folds them).
- **(v24) The fix covers the whole family, not only the button.** The prompt names make, finish, use and sources; the
  same lookup broke the lines on the example, As published, Try on, Fix a rule, the assistant and a drawn line's
  confirmation on a set's view (each `not_found` today). VS3 lists them all and CR38·C3, C5 pin them; nothing outside
  the Views page changes.
- **(v24) An Original view on a shot a set added** (GS.4 allows it) takes that shot's own file (VS2 (c)): the only file
  there is. Rule shots' ids are unique across rules (`RULE_SHOT_ID_BASE`), so the lookup is unambiguous.
- **(v24) The refusal text stays the service's** (`the shot has no example photo`, pinned by `va3a_c8b`); the owner's
  words are made in the window (VS5), as `exampleReason` does for the AV codes.
- **(v24) Schema / wire:** none (one store read added; the commands keep their signatures).
- **(v25) A sum line follows its rule** (BE2 (b)): the prompt lists sum lines with those that use their ends; a sum line
  whose rule is `extent` measures the whole piece (book rule 1's "a line that measures the whole piece"), and its rule
  ends sit on the fallback's edge, so its ends would always say "fallback". It lands by reach; a sum line by any other
  rule uses its ends.
- **(v25) The dead zone is the middle fifth** (`0.4 ≤ d/w ≤ 0.6`) and the reach band 2 % of the piece (BE2 (c)–(e)):
  a part that decides the side sits at least a tenth of the piece's width from its middle; the band smooths a top
  with a few stray pixels. Both are constants in `place.rs`, tuned by the owner's try-out if needed (the rows pin the
  rule, not the number's wisdom).
- **(v25) A moved line's number side is mirrored** (BE3 (c)): "number right" on a right-side line reads "outside"; on
  the left side it stays outside (left). A line without a number side is unchanged.
- **(v25) A moved line takes the lowest free row of its new side** (BE5) after every line that did not move has its
  rows as today: with no moved line nothing changes (no layout version), and the order is fixed (line order).
- **(v25) XC.4 ignores where a line is drawn** (BE7 (a)): `side`, `row`, `number_side` and `beside` are left out of the
  "spec changed" test. This also stops a paid re-ask when a fixed side is changed (Left → Right) on an example line:
  the example question asks for the measured ends, which do not depend on the side.
- **(v25) Published drawings skip only a pure side switch** (BE7 (c)): a change that also changes what a line measures
  redraws as today (PD1 (e)); a fixed side change that is not a switch (Left → Right) is redrawn as today.
- **(v25) Across and Aligned lines have no Beside** (BE1 (b), BE10 (a)): an Across line is inside the piece; an Aligned
  line already chooses its side from the piece's middle (`layout`).
- **(v25) The window keeps drawing lines between their ends** (BE6 (a)): the example's Beside extent line shows its
  ends on the landed edge; the side itself is drawn in As published and Try on, which are engine renders.
- **(v25) Schema / wire:** one ensure-step column (`dimension_line_drafts.beside`); `LineDraftDto.beside`,
  `NewDraftDto.beside`, `DraftPatchDto.beside`, regenerated bindings. **Other tracks' documents made stale:**
  `master_plan_illustrator.md` DI2, LS.7, GS.3, GS.7; `master_plan_settings.md` EX, XC.4, TO, SC, DR; book `08D` §3
  "Line" and §5.3 (v25 notes; the orchestrator folds them).
- **(v26) Two dimension lines that cross are both drawn whole** (XG3 (c)): the prompt offered "the line nearer the
  piece stays whole"; the book's rule 1 says dimension lines, ticks and numbers are never cut, so neither is. It happens
  only with Across or Aligned lines; Settings still names the pair, so the owner can move one.
- **(v26) The gap is 2.5 line weights from the crossed stroke's middle** (XG4 (a)): its half weight plus the book's "about
  twice the line's weight on each side"; at an angle the gap grows by `1/|sin θ|` so the clear space square to the
  crossed line stays the same. About 15 px of opening at the 1600 px export. A constant in `cross.rs`.
- **(v26) Stubs shorter than four line weights are dropped, the last piece never** (XG4 (d)): a 3–10 px dash reads as a
  dot, so it goes and two gaps merge; the piece that meets its own dimension line stays whatever its length, so a
  guide is never cut off from its line.
- **(v26) Near-parallel strokes do not cross** (XG2 (b), under about 10°): cutting along a near-parallel line would remove
  a long stretch; it only happens with Aligned or Across lines.
- **(v26) A shared guide is not a crossing** (XG2 (e)): a sum line's extension running through a parts line's end on
  the row inside it (Width + Extensions over the extended table's leaves, §21 rule 3) is that end's guide too; without
  this rule the outer guide would get a gap at every leaf's tick.
- **(v26) Equal lengths: the later line's extension is cut** (XG3 (a)): within 1 px the lengths are equal; line order is
  the tie-break the owner controls.
- **(v26) The suggestion names the other side only when the cut line's guides get shorter by more than a tick there**
  (XG7 (b)); else it asks to try another side or row. It is computed per drawing; Try on names a side only when every
  piece where the two cross agrees (XG9 (c)). Nothing is moved (book rule 2).
- **(v26) Every settled unpublished drawing is recomposed once** (XG6 (b)), not only those with a crossing: which ones
  cross is known only by composing; a drawing without one comes out byte-identical (XG5), at no cost and with approval
  kept.
- **(v26) The Settings editing canvas is unchanged** (XG9 (a)): it draws each line between its measured ends (no guide
  lines), so there is nothing to cut there; the cuts show in As published and Try on, which are engine renders. The
  assistant's picture (`setup_render`) is composed by the engine too and shows the cuts.
- **(v26) Schema / wire:** no schema; one command (`view_example_crossings`), `CrossingDto`, `TryResultDto.crossings`,
  regenerated bindings. **Other tracks' documents made stale:** `master_plan_illustrator.md` §4.1;
  `master_plan_settings.md` EX, TO; book `08D` §16 rule 2 (v26 notes; the orchestrator folds them).
- **(v27) A save tells the illustrator the item type, not the sessions** (LN4): the scan already resolves each
  session's set and skips views whose lines did not change, so noting the whole type is exact in outcome and simple; its
  cost is one start-up-like scan of that type's sessions per runner turn in which something was saved.
- **(v27) Every guide save notes, not only line saves** (LN1 (b)): a label, Required, a view's shot or a set's
  leave-out can change what a drawing shows; the rule "every save but the 5 reads" is one a reviewer can check.
- **(v27) Adding a view, or giving one a shot, draws it for unpublished sessions within seconds** (LN5): a ready photo
  in that shot with no earlier run starts the quiet timer and is drawn, a paid style call per piece, exactly what the
  next restart does today (DI5.2). Published sessions are never drawn on their own (PD1). The narrative says so.
- **(v27) Not covered by CR41** (LN1 (c)): a set's conditions changed in Shooting templates (the set is chosen again
  per session by RU; its drawings follow when that session changes or at the next start, as today) and the `guide-set`
  import (another process). Say so if either should follow at once too.
- **(v27) Not ready = what was drawn and cannot be sent** (PA1): drawing, needs points, out of date, failed, and a
  drawing without its WebP. A view never drawn (waiting) and a removed drawing are not counted: a view whose shot is
  never taken would otherwise say "1 not ready" on every publish.
- **(v27) The approval is written in the confirmation's own transaction** (PA3), as an approval of exactly what it
  freezes; a drawing that changed in between (a redraw, a new WebP, out of date) is neither approved nor sent. Through
  the store port (`StoreTx`), not through the illustrator: the core already reads and deletes `illustrations` rows, and
  only the shared transaction makes "frozen ⇔ approved" true when a confirmation is refused.
- **(v27) Unapprove does not keep a drawing out** (PA6 (b)): book §25 rule 2 approves every to check / needs check
  drawing at the confirmation, so an unapproved one is approved again by the next publish (the window counts it among
  "approved by this publish"). Remove keeps a drawing out. The narrative says so.
- **(v27) A missing drawings field still approves** (PA3 (d)): approvals follow the frozen list, which the missing-field
  notification already relies on; the drawings are sent by the next publish once the field is fixed.
- **(v27) Who approved is shown on the card** ("Approved by publishing", PA6), stored as `illustrations.approved_by`
  beside `approved`, the only place approvals are recorded today (no history or log for a hand approval; none added).
  One log line per publish that approved any (`publish.drawings_approved`).
- **(v27) A lost update stays possible, as today for a hand Approve**: a no-call redraw that read a row before the
  confirmation and writes it after can write `approved` back to 0; the frozen drawing is still sent (the frozen list
  holds its WebP). Rare (a value or line change during the click); not guarded.
- **(v27) Schema / wire:** one ensure-step index (`items_item_type`), one ensure-step column
  (`illustrations.approved_by`); `PreviewItemDto` gains `drawings_approved_now`, `drawings_flagged_now`,
  `drawings_not_ready` and loses `drawings_not_checked`; `IllustrationCardDto.approved_by_publish`; regenerated
  bindings; no new command. **Other tracks' documents made stale:** `master_plan_illustrator.md` DI5.2, GS.7, PB.1,
  PB.3, IS2, §4.1; book `14` M-DI2 / M-DI5 if mirrored (v27 notes; the orchestrator folds them).
- **(v28) The overlay is placed by measuring, not by CSS alone** (PX1).
  - A CSS-only box (container units) would also line up on screen, but jsdom has no layout, so no test could tell a
    right box from a wrong one.
  - With the frame placed at `shownRect` of the measured box, the drawn position is a function of the box, which a test
    can stub. It is the same function the click mapping already uses.
  - Re-measured on `ResizeObserver` (the window, the side panel or the strip changing size), never polled.
- **(v28) A second Done closes, even if something is still missing** (PX3 (c)), as the book's rule 3 says. The brief's
  "a second Done with nothing changed closes" is the common case of it: a second Done that placed something more stores
  it and closes too, so Place points never holds the photographer in a loop.
- **(v28) Done that stored nothing closes as today** (PX3 (a)): the message answers "did my points count?", which only
  arises after a store. Opening Place points and pressing Done at once is how the photographer leaves.
- **(v28) The message names the first missing line and counts the rest** (§6 v28). Naming every missing part would make
  a long line on a chest of drawers.
- **(v28) As published's label for a line with no number becomes its name too** (PX4 (c)). It is the same field-key
  defect on the example drawing (SV.2 says "the measurement's name"). The setup call's name for a sum line becomes the
  members' labels for the same reason. Neither is a wire change.
- **(v28) Schema / wire:** none. **Other tracks' documents made stale:** `master_plan_illustrator.md` PP, §4.1;
  `master_plan_settings.md` EX / SV / TO (v28 notes; the orchestrator folds them).

## 9. Environment (verified in this worktree, 2026-11-28)
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Frontend deps | `apps/desktop/node_modules` present | no `npm ci` needed |
| Typecheck | `cd apps/desktop && npm run typecheck` | clean |
| UI tests, folders | `cd apps/desktop && npx vitest run src/features/shell src/features/publish src/features/search` | 20 files, 116 tests, 9.9 s, all passed |
| Rust build | no `target/` in this worktree yet | the first cargo command builds cold (several minutes); not run by planning |
| Behaviour tests, some stems | `cargo test -p psm-testkit --test suite -- <stem>:: <stem>::` | `master_plan_live.md` §8 (two filters before `--` are refused) |
| Research crate | `cargo test -p psm-research --test engine <stem>::`; `cargo test -p psm-research --lib <module>::` | `master_plan_research.md` §7.2 |
| Desktop crate (inline command tests, bindings) | `cd apps/desktop && npm run build` once (the crate needs `dist/`), then `cargo test -p psm-desktop --lib <filter>`; bindings `cargo test -p psm-desktop export_bindings` | guide `02_architecture.md` §Generated TypeScript bindings |
| Core inline tests | `cargo test -p psm-core --lib <module>::` | — |
| Integrations inline tests | `cargo test -p psm-integrations --lib <module>::` | — |
| Dev app on scratch data (manual try-out) | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev` | — |
| Sidecar (v3, CR5) | `tools/sidecar/build.sh --stub --test` (CMake tests `transport_manager`, `liveview` = `tests/test_liveview.cpp`) | the work-Mac build uses `--sdk <CrSDK_v2.02.00_Mac>` (STATUS_corrections, work-Mac build) |
| Phone tests (v3, CR5) | `cd apps/desktop && npx vitest run src/phone` | `__tests__/helpers.ts` fakes the socket, timers and `createImageBitmap` |
| Log rows on another thread (v3, CR5) | body in `psm_testkit::isolation::in_own_process(module_path!(), "<test name>", …)` + `tracing_subscriber::fmt().with_writer(…).try_init()` | `p53_camera_upload_and_log.rs:235–273` |
| Build Mac facts (v10, CR18; read 2026-12-01) | `sw_vers -productVersion` · `/usr/bin/openssl version` · `security find-identity -v -p codesigning` · `lsappinfo info -only pid -app com.apple.finder` | 26.5.2 · LibreSSL 3.3.6 · "0 valid identities found" · `"pid"=690` (an unknown id prints nothing); `@tauri-apps/cli` 2.12.4 (`--config` merges JSON over `tauri.conf.json`) |
| Release (v10, CR18) | `tools/release/release.sh --sdk <CrSDK root> [--out <zip>]`; `--dry-run`; `--package <app> --out <zip>`; once per build Mac `tools/release/make_signing_identity.sh --run` | replaces the four manual commands of the guide's §Release build |
Closing gate of every milestone, once, one command after the other: `cd apps/desktop && npm run build` (first) ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run typecheck` · `npm test`. If reality disagrees with
this table, the session updates it.

## 10. Sequencing
| Id | Builds | Units | Criteria | Rows | Implementer | Projection | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `CR1_quick_fixes` | A35 (9) header, (8) publish a selection, (7) AI spending | 3 | 9 | 37 | default (Codex) | no | — | the header stays put; a batch goes straight to the confirmation; Settings shows AI costs |
| `CR2_search_window` | A35 (3) trackpad zoom (shared), (2) links in the search window, (1) the source-link field | 4 | 11 | 53 | default (Codex) | no | CR1 | pages and photos zoom with the trackpad; research links open beside the photos; Keep link |
| `CR3_photos_while_checking` | A35 (4) the form's photos, (5) photo mentions, (6) evidence kind | 4 | 14 | 59 | default (Codex), `difficulty: high` | no | CR2 | photos large beside the form; chips with a preview; "From photos 2, 5" |
| `CR4_photo_numbers_and_paid_cost` (v2) | A35 follow-up (10) one numbering for photos, (11) paid AI cost stays counted | 2 | 10 | 22 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: medium` | no | CR3 | "From photos" names the photos that show the value; deleting a session leaves AI spending and the day limit unchanged ("Deleted session") |
| `CR5_live_measurements` (v3) | D22 (1) every hop of the live picture measured every 10 s, (2) no help texts over the phone's live preview | 2 | 9 | 29 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: medium` | no | CR4 | the next real work session's log shows where the picture is lost (camera, Mac Wi-Fi, a phone's link, the phone itself); the live screen shows only the picture |
| `CR6_right_shot_and_smooth_live` (v4) | D23 (1) the right shot, (2) the loading sweep, (3) the live picture made smoother (playout, reconnect when shown, frame age, helper summary fix, helper copy and build lines) | 3 | 12 | 30 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR5 | a photo lands in the shot it was taken on, whatever was filed before; every photo tile sweeps until its picture is there; the live picture moves evenly, returns at once after the phone was locked, and the log says how old it was |
| `CR7_simple_view_and_frame_position` (v5) | D24 (1) the phone's simplified view, (2) the double-tap back to basic; D25 the frame position of a template shot (10G §3) | 3 | 11 | 30 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: medium` | no | CR6 | the live screen shows only the picture and the guides; a double-tap resets the opacity and goes back to the template; a shot's crop can be dragged and the photo and the phone get the same crop |
| `CR8_property_rules` (v6) | D25 / 10G §11: the shared mechanism (narrowest matching rule), rules as differences, the effective template, every reader of a session's template on it (rule chosen again on a property change, placed photos keep their shot and framing, log line, rule named on the Mac and phone) | 3 | 23 | 70 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR7 | rules made through the service apply to sessions everywhere; templates without rules behave exactly as before and the Template window and phone say "<type> template" |
| `CR9_rule_editor_and_session_fields` (v6) | D25 / 10G §11 rule 6 and rule 4: the Rules editor (three pickers per condition, the rule's shots on the cards) and the New session properties step | 3 | 13 | 32 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: medium` | no | CR8 | rules are made in Settings without pain; a new table session asks for Extensions before it opens (A11–A16 by hand) |
| `CR10_rule_sets_and_order_per_set` (v7) | D26 / 10G §12 rules 1–4: sets with the Original first, the set bar, the frame and line, × wording, order per set followed by sessions and the phone, "Set in use"; carry-overs: `template.rule` after commit, the zoom-then-drag fix | 3 | 16 | 45 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR9 | the owner always sees which set is being edited and steps through sets above the cards; a set can shoot and publish in its own order (A17–A20 by hand) |
| `CR11_all_fields_and_comparison` (v7) | D26 / 10G §12 rules 5–6: every form field and "is any of" for every kind (typed values, comma decimals, "Fields could not be read"), and the side-by-side comparison with another item type's shot | 4 | 19 | 55 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: medium` | no | CR10 | any field narrows a set, with the field's values as ticks; framing is matched against another type's shot side by side (A21, A22 by hand) |
| `CR12_fewer_trips_and_fixes` (v8) | D27 / 10J LV-D23 (4) and the day's fixes, 10G §12 rule 6 amended: the session revision and answers with the session, one read for several changes, cache headers, no write per picture; the reach check before a cached reconnect, opening a session without waiting for Capture One, a storage warning that cannot change told once, filed files at once; the freeze measurement; the crop previews together | 5 | 18 | 51 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR11 | a phone action shows as soon as the Mac answers with no second step; the camera is back seconds after it is switched on; a session opens at once; the storage warning is quiet; a freeze in the log says where it happened; the two crop previews sit together |
| `CR13_instant_actions` (v8) | D27 / 10J LV-D23 (1)(2): request ids, the prediction rules and their case file, one pending layer on the phone for every action | 3 | 14 | 37 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR12 | every phone action shows at the tap and settles in the background; a refusal goes back quietly with a reason |
| `CR14_quick_picture` (v8) | D27 / 10J LV-D23 (3): the live frame at the exposure as the photo's picture on the Mac and the phone, under the sweep, croppable, until Capture One's preview; the phone's shutter shows its own frame and moves on | 3 | 14 | 30 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR13 | a shot shows its picture at the shutter on both apps; the crop made on it is the real photo's |
| `CR15_shutter_first` (v9) | D28 / 10J LV-D24 (1), (2), (3), (5), (6): the Mac shows the quick picture; the shutter lane on the Mac (no turn, no session, the named shot, no second focus, the tap time); one view per revision and its cost; the shutter lane on the phone | 4 | 14 | 35 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR14 | the camera fires at the tap, in the shot chosen, without a second focus after tap-to-focus; the Mac shows the quick picture; the log says where a late shutter's time went |
| `CR16_framing_on_the_quick_picture` (v9) | D28 / 10J LV-D24 (4): framing on the quick picture before the photo, held on the exposure and carried at arrival, on the phone and the Mac | 3 | 14 | 29 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR15 | a crop made seconds after the shutter, on either app, is the real photo's crop |
| `CR17_shop_values_review_and_writer` (v9) | D28 / 09 amendment, 08A §7 (a)(b), 08C §6 and §7 amendments, 10G §13: the shop's values at pick and their precedence, research's re-read, barcode, the instant review page, the publisher's rules, arrow keys on a template card | 5 | 16 | 46 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR16 | a picked table brings its extension quantity (and its set); research starts from the shop's values; a barcode finds the product; review buttons answer at once; the writer stops repeating questions; template crops move with the arrows |
| `CR18_smooth_updates` (v10) | D29 / book 11 "Updating to a new version" decisions 1–4: the quit's bound and forced end, a terminate signal as ⌘Q, the helper's end with its input, leftovers ended at start; the installer step, the release command, the local signing identity | 3 | 8 | 21 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR17 | quitting closes the app within seconds whatever the camera does; a new version installs from the zip with one step and opens; after the first signed version the keychain stops asking |
| `CR19_shutter_always_fires_and_number_conditions` (v11) | D30 / 10J LV-D25 (1)–(3), 10G §14: the tap's focus held until the shutter, a missed press pressed again once with focusing, the capture's bound and its report, the shot moving on at the exposure on the phone with the notice, a second exposure of one capture kept on its shot; number conditions on numeric choice and text fields, greater/less than for number fields, stored and readable by older builds | 4 | 12 | 49 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR18 | a shutter right after a tap fires at once; no shot is skipped; a shutter that did not fire says so and stays on its shot; "Extension Quantity is greater than 2" chooses a table set |
| `CR20_split_reframe_and_set_photos` (v12) | D31 / 10G §15: every framing fits its photo's frame (frame changes, the carry, the quick picture's save) and a repair of the stored ones at start; a type shot in a set gets its own photo, name and description, read everywhere the set is | 2 | 10 | 28 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR19 | a split shot reframes on both apps without "make it Normal and Split again"; a set shows its own photo for a shot |
| `CR21_instant_standard` (v12) | D31 / book 11 "Instant actions, one standard", 06 amendment: request ids, one revision and one memory in core, one classify rule, the shared rules and the Mac's case file; Main / Condition / Delete, undo and redo shown at the tap; told once, read once; "Arranged — next" at the tap; the `action.done` log | 3 | 16 | 41 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR20 | twenty photos classified as fast as the keys are pressed; ⌘Z at once; the next session opens at "Arranged — next" |
| `CR22_instant_everywhere` (v12) | D31: move, reorder, copy, Split / Normal and framing on the lane; opening, switching and starting sessions with the view cache; the template editor; the AI review page; the phone on the shared lane; the guide's recipe | 6 | 16 | 39 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR21 | nothing in the session, the template editor or the review page waits for the Mac; a session seen before opens at once |
| `CR23_phone_sessions` (v13) | D32 / 10J LV-D26: one set of session actions for both apps; the Mac follows the phone; the phone's Sessions screen (search by SKU, title or barcode, open sessions with covers), ‹ SKU, Done after the last shot, the Menu's Arranged — next and Sessions | 4 | 16 | 51 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR22 | the owner finishes a session and opens the next one from the phone; the Mac window follows |
| `CR24_phone_start_session` (v13) | D32 / 10J LV-D26: starting a session from the phone (a Mac item, a shop product, a New item), the set-fields step with "Set in use", the photo barcode scan; the Mac's item commands on the same actions | 2 | 11 | 27 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR23 | a new item's session is started at the item, from the phone, with its set chosen |
| `CR25_split_frame_and_rule_units` (v14) | D33 / 10G §16: a framing made on the frame the person saw is fitted to the photo as stored, never refused for a frame change; the change announced and followed by the Mac's editor; the refusal logged with photo, reason and both frames; a unit picker, a default unit and the conversion in set conditions | 3 | 13 | 35 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: high` | no | CR24 | a split photo reframes on both apps right after the full photo arrives; set conditions in cm; the Sideboards set applies to a 190 cm sideboard |
| `CR26_batch_and_compare` (v15) | E13 (1), (5) / 07 §Publish amendment, 10G §12 rule 6 amended: every unpublished session can be ticked; Review & publish counts the publishable ones; ⋯ Research again / Write texts again for the selection with exact queued/skipped counts; Compare with shots of the same item type | 3 | 8 | 29 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | — (first of `feature/corrections-e13`) | stopped sessions are researched again in one go; a Sideboards shot is compared with another Sideboards set's shot |
| `CR27_page_view` (v15) | E13 (6) / 06 §Page view: the photos the shop page will show, in publish order, framed, two columns, the panel twice as wide; G and a button switch; remembered across sessions and restarts; a click shows the photo | 2 | 5 | 19 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | IC4 (`master_plan_illustrator.md`) | the owner checks a session's page before publishing |
| `CR28_screens_open_at_once` (v16) | E14 / book 11 rule 7 (the Mac side): the store's connection timed, a line per screen read and per screen open on the Mac and the phone; a session view under one acquisition, the open never waiting for the open action, Capture One or the shop, nothing held across a slow step, the session's pictures ahead; every unpublished session kept ready from start-up for the Mac and the phone | 3 | 11 | 46 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR27 | a session shows at the tap, before Capture One switches, on the Mac and from the phone; the log says which screen took how long and who held the app's data |
| `CR29_screens_kept_in_the_window` (v16; re-planned v17) | E14 / book 11 rule 7 (the window), second and third amendments: one TanStack Query client for the window (settings, keys, the revision rule, the one event bridge, an action's shown result in it); the Sessions page per question and page with its pills, badges, labels and covers, a session's views and drawings beyond eight, Details with its AI review, shown at once, current while away; a hovered row read ahead | 3 | 12 | 41 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR28 | going back to the list, to a session and pressing D show what was there at once |
| `CR30_window_reads_one_client` (v17) | E14 third amendment: every other read of the window through the client (lists and rows, the active session, camera status, history, the remote item, the page view, conversations, labels, research spending, publish, settings, templates and the editor's shown result, health, the search window); writes update what they changed; `usePageData` retired; the read guard | 4 | 14 | 39 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR29 | panels and Settings open at once; two parts never disagree; a template edit shows in its sessions |
| `CR31_phone_reads_one_client` (v17) | E14 third amendment: the phone's page on its own client (its session view under the revision rule, reset on reconnect; its shown result; the Sessions screen and searches kept; a new item's SKU never kept; the phone's guard) | 2 | 7 | 15 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR30 | the phone's Sessions screen and searches show at once |
| `CR32_database_stays_fast` (v18) | E15 / book 11 "The app's database stays fast as it grows" rules 1–5: the missing indexes (023 and the ensure steps), the claim in two forms, a suite check on every query's plan at a year's size; finished jobs and the hook log cleared after two weeks in small batches keeping what is still needed, the hash question on the result, a render retry reusing its row; `synchronous=NORMAL`, `PRAGMA optimize`, the housekeeping thread; `db.size`, `db.cleared` and a slow claim logged | 3 | 13 | 59 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR31 | a year of work answers as fast as today; the log says how big the jobs table is and what was cleared |
| `CR33_published_not_drawn` (v19) | E16 / book `08D` §18 rules 1–2: the illustrator's automatic trigger (start-up scan, arrival, quiet timer, a line change's place run) skips a published session, logged once; the no-call redraws go on; a drawing's session change of kind `drawing` / `drawing_redrawn`, counted and named "New dimension drawing", "n new dimension drawings", "Dimension drawing redrawn" | 2 | 6 | 16 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR32 | opening the app no longer draws published sessions; a drawing made on a published session says so in its own words |
| `CR34_lengths_in_cm` (v20) | E17 / book `08D` §19 rules 1–5: the shop's `list.number_decimal` as the editable type `decimal_list` (type map, canonical form, per-entry minimum, any-entry conditions, publish round trip, no defaults); a decimal or decimal-list field in a guide is a length in cm (drawn "120 cm", `cm` in the form); a dimension's field changed keeping its lines, without a redraw; the repeated-parts line (part name, side, one segment per entry, optional total, ends from the spots call, count mismatch never guessed, Place points per part); the form's and the phone's list editor; research converts a guide length to cm, never fills a list; the writer's "50 cm, 50 cm" | 6 | 28 | 94 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR33 | the guides point at the shop's `measurements` fields and draw in cm; an extended table's leaves are typed as a list and drawn one segment each; the list publishes back |
| `CR35_export_shape` (v21) | E18 / book `08D` §20 rules 1–5: the engine's frame (fitted, centred, transparent, never cropped, long edge 1600); Settings → Illustrator → Exported shape (1:1 default, 4:5, 3:4, 2:3, 4:3, 3:2, As drawn); every composition of a delivered drawing in the setting's shape, recorded per drawing; the renders and reference drawings as drawn; a change recomposes unpublished sessions' drawings with no call, approval kept, never a published session or one being published; the frame shown on the card and the large view | 2 | 10 | 31 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR34 | the shop gets square drawings; the owner can pick another frame and see it on the card at once, at no cost |
| `CR36_lines_across_and_sums` (v22) | E19 / book `08D` §21 rules 1–4: extension lines start a small gap outside the outline (never across the piece; measured ends unchanged); Outside / Across, gap lines Across by default at a height in the opening (the middle by default, a slider in the editor); sum lines ("Sum of…", the sum in cm, "A + B", not drawn with a member missing and the card says which, redrawn with no call on a member's change); the parts total becomes a sum line; at the update gap lines read Across and every unpublished drawing is recomposed once with no call | 5 | 21 | 63 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR35 | the table's leg gap is drawn across the legs, the side clearance's lines stay outside the legs, and the extended view reads Width + Extensions |
| `CR37_nothing_to_draw` (v23) | E22 / book `08D` §22 rules 1–3: only lines with a value (and not left out) decide a drawing's state and are asked of the AI; a value that comes later costs one place run (or Needs points with no call); "Not on this piece" on a Needs points card for a measurement that is not required, kept per piece until the line changes, "<name> is left out · Show it again"; approval asked again on a change into Needs points; Needs points drawings from before recomposed once with no call (unpublished only) | 2 | 11 | 36 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR36, VA5b | a stool without a shelf is drawn and approved without placing points; a shelf the piece does not have is left out with one click |
| `CR38_set_view_examples` (v24) | a defect (owner 2026-12-10): a set's own view resolved like an Original view (its set's guide; its shot's photo as the set shows it: the set's own photo of a type shot, else the Original's, or a set-added shot's file; an Original view on a set-added shot too); making, using and offering example drawings, the example's lines, As published, Try on, Fix a rule, the assistant and a drawn line's confirmation on it; a shot with no photo says so in words | 1 | 6 | 20 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR37 | Make the example drawing works on a set's own view (Bedside Tables, "Quantity is 1", "flat front") |
| `CR39_beside_the_part` (v25) | E23 / book `08D` §23 rules 1–5: Beside the part as a line side with its fallback; the side decided per piece from the ends (a whole-piece line from where the piece reaches furthest) with a dead zone, never with a call, kept with the ends; a moved line's row on its side; the example drawing, As published and Try on; a switch recomposes unpublished drawings with no call, leaves published ones untouched, never re-asks the example call; sets; the setup agent's proposal and the line card's third option with its hint | 3 | 12 | 46 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR38 | a bench's height stands beside its cabinet on every bench, left or right, at no cost |
| `CR40_cut_at_crossings` (v26) | E24 / book `08D` §24 rules 1–4: every composed drawing described as strokes; a guide line crossing another line's guide line, dimension line, tick or number drawn with a gap of 2.5 line weights, no mark; the longer guide line yields (the later line on a tie), a guide line always yields to a dimension line, tick or number; dimension lines, ticks and numbers never cut; stubs dropped but never the piece at the line; a drawing without a crossing unchanged; unpublished drawings recomposed once with no call (layout version 3), published ones untouched; Settings names the lines that cross on the example drawing and over Try on's pieces, with a side when it shortens the cut line's guides; nothing moved, nothing while shooting | 2 | 9 | 35 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR39 | the coffee table's Width guide line has a gap where Shelf height's guide lines cross it; Settings says "Width and Shelf height cross on n of m pieces. Put Width on top?" |
| `CR41_lines_reach_drawings` (v27) | a defect (E25's last sentence): every Settings save of a Dimensions guide (23 commands, Accept, a line moved on the example) tells the illustrator the item type; the next runner turn scans that type's sessions exactly as the start-up scan does (unpublished drawings with changed lines recomposed with no call, approval kept; published ones as at start-up); saves between two turns are one scan; one index | 1 | 2 | 10 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR40 | a line changed in Settings shows on the session's drawing within seconds, without a restart |
| `CR42_publish_approves_drawings` (v27) | E25 / book `08D` §25 rules 1–5: every to check and needs check drawing with its WebP is sent and approved by the confirmation in its own transaction (approval setting or not); needs points, drawing, out of date, failed, removed and waiting never approved by publishing, counted as not ready; the window says how many it approves, how many the check flagged, how many are not ready, Check one click away; a resumed publish sends without asking; "Approved by publishing" on the card, Unapprove on both | 2 | 9 | 34 | default (Codex; Claude Opus when Codex is out), `difficulty: high` | no | CR41 | the owner publishes without approving each drawing by hand; the window says what the publish will approve |
| `CR43_place_points_parts` (v28) | E26 / book `08D` §26 rules 1–4 (defects): Place points draws its handles and lines in the drawing's own box whatever the window's shape, measured again on resize; a part placed by hand is listed and drawn as placed while another part has no points (the drawing still waits); Done that stored something and leaves a line or part without a place stays open on it and says so, a second Done or Cancel closes; every name Settings gives a line (the example drawing's crossing note, As published) is the Lines list's, never a field key | 2 | 4 | 19 | default (Codex; Claude Opus when Codex is out), `difficulty: medium` | no | CR42 | the owner places an extending table's leaves by hand and sees each one land where tapped, stay placed and be counted; Settings names lines as the Lines list does |
Totals (counted with `grep` in the plan files: rows = lines matching `^| CR<n>·C<k>(<row>)`, criteria = the distinct
`CR<n>·C<k>`, units = the distinct `` `CR<n>·U<k>` ``): 43 milestones, 132 units, 527 criteria, 1,633 rows (v28;
v27 was 42, 130, 523, 1,614; v26 was 40, 127, 512, 1,570); every unit ≤ 8 criteria (CR1 3/2/4, CR2 1/2/3/5, CR3 4/3/4/3, CR4 4/6, CR5 7/2, CR6 4/2/6, CR7 3/2/6,
CR8 7/8/8, CR9 7/4/2, CR10 7/6/3, CR11 8/5/4/2, CR12 6/4/4/3/1, CR13 3/3/8, CR14 6/3/5, CR15 2/5/3/4, CR16 7/4/3, CR17
4/3/3/5/1, CR18 4/2/2, CR19 3/4/1/4, CR20 5/5, CR21 7/6/3, CR22 3/6/2/2/2/1, CR23 7/2/5/2, CR24 7/4, CR25 5/3/5, CR26
3/3/2, CR27 1/4, CR28 3/4/4, CR29 5/4/3, CR30 4/4/4/2, CR31 4/3, CR32 5/5/3, CR33 4/2, CR34 6/6/6/3/4/3, CR35 6/4, CR36
5/4/4/4/4, CR37 7/4, CR38 6, CR39 5/4/3, CR40 5/4, CR41 2, CR42 7/2, CR43 2/2).

`CR1_quick_fixes` → `CR2_search_window` → `CR3_photos_while_checking`, strictly (each needs the previous APPROVED, gate =
the Tracker line of the plan named in `depends_on`). CR2 needs CR1 because both edit `features/form/ResearchPanel.tsx`
(CR1 the run's cost, CR2 its links), the research settings screen area and the same guide files, in one worktree. CR3
needs CR2's shared `ZoomablePhoto` (`components/zoom/`) for the form's large view and the mention preview, and its
`ResearchLink` for the evidence line's listings. **CR4 (v2)** needs CR3 APPROVED: U1 rewrites the EK1 mapping, the
labels and the tests CR3 built (`stages.rs`, `cr3_mentions.rs`, `cr3_evidence.rs`); U2 rewrites CR1's ledger and report
in the same worktree. **CR5 (v3)** needs CR4 APPROVED: the same worktree, branch and guide files (`02`, `03`, `04`,
`05`); no code is shared. **CR6 (v4)** needs CR5 APPROVED: U3 extends CR5's `client_stats` (LM6a), the helper's
stats line (LM1a) and the phone socket CR5 changed; the same worktree and guide files. **CR7 (v5)** needs CR6
APPROVED: U1/U2 edit the phone's `Stage.tsx` and `PhoneApp.tsx` that CR6 changed, U3 the guide files CR6 changed; the
same worktree. **CR8 (v6)** needs CR7 APPROVED: a rule overrides FP's `frame_position` as one of its framing fields,
and CR8 edits the template storage, placement and phone view CR7 changed. **CR9 (v6)** needs CR8 APPROVED: its commands
and editor call CR8's service, and its session step relies on RU6's refresh. **CR10 (v7)** needs CR9 APPROVED: it
replaces CR9's Rules list and changes the order code CR8 wrote (`sequences`), in the same worktree and guide files.
**CR11 (v7)** needs CR10 APPROVED: its picker lives in CR10's set bar, and a comparison is stored per set. **CR12 (v8)**
needs CR11 APPROVED: U5 changes CR11's comparison, and U2 moves PH9.5a's end onto revisions in the phone CR6–CR10
changed. **CR13 (v8)** needs CR12 APPROVED: the pending layer stands on CR12's revision, answers and reading rules.
**CR14 (v8)** needs CR13 APPROVED: the phone's shutter advance is a pending action and its prediction joins CR13's case
file. **CR15 (v9)** needs CR14 APPROVED: it reworks CR14's capture path (QP7's lane) and the Mac's quick readers.
**CR16 (v9)** needs CR15 APPROVED: QF7's pending save stands on SF6's lane and SA1's turn, and both rewrite the case
file. **CR17 (v9)** needs CR16 APPROVED: no code overlap, but the same worktree and guide files (`02`, `03`, `04`, `05`).
**CR18 (v10)** needs CR17 APPROVED: no code overlap, but the same worktree and guide files (`02`, `03`, `04`, `05`); its
U2 changes the helper, so the work-Mac build after it needs the helper built with `--sdk` (`release.sh` does that).
**CR19 (v11)** needs CR18 APPROVED: U1 edits the helper's `main.cpp`, CMake lists and stdin path CR18 changed, and the
same guide files; its try-out needs a release made with `tools/release/release.sh --sdk` (U1 changes the helper's camera
work, which only the SDK build runs).
**CR20 (v12)** needs CR19 APPROVED: the same worktree and guide files; U1 changes the framing paths CR14–CR16 built
(`adopt_frame_tx`, QF5's carry, QF4 (d)) and U2 the rules storage and editor CR8–CR11 built. **CR21 (v12)** needs CR20
APPROVED: its parity file records the classify path CR20 leaves (the frame fits), its `instant.rs` wraps commands whose
template views carry OP's fields, and both edit `WorkspacePage.tsx`'s and the template view's readers. **CR22 (v12)**
needs CR21 APPROVED: every unit puts more actions on CR21's lane, ids, revisions and `changes.ts`; U6 moves the phone's
send loop onto the module CR21 made.
**CR23 (v13)** needs CR22 APPROVED: its phone session actions go on the lane CR22·U6 moved to `lib/instant/`, and its
module sits beside `instant`'s seam and memory. **CR24 (v13)** needs CR23 APPROVED: it extends CR23's `session_actions`,
routes and Sessions screen.
**CR25 (v14)** needs CR24 APPROVED: the same worktree and guide files (`02`, `04`, `05`); C12 drives CR24's
`session_actions::start` and `fields`; U1 edits the composition paths CR20 and CR22 changed.
**CR26 (v15)** has no gate inside the track (CR25 is APPROVED and merged to `main`); it opens branch
`feature/corrections-e13`. **IC4** (`master_plan_illustrator.md`) needs CR26 APPROVED: the same branch and guide files.
**CR27 (v15)** needs IC4 APPROVED: both edit `PhotoPanel.tsx`, `workspace.css` and the workspace's tests, and IC4·U3's
read at open sits in the same session effect.
**CR28 (v16)** needs CR27 APPROVED: the same branch, worktree and guide files; U2 edits the workspace's session effect
and tests CR27 and IC4 changed. **CR29 (v16)** needs CR28 APPROVED: it uses CR28's `screen_shown` and kept reads, and
stores IC4's drawings cache in `kept.ts` (v17: in the query client). **CR30 (v17)** needs CR29 APPROVED: it moves the
rest of the window onto CR29's client, keys and bridge, and its guard is green only once every read has moved. **CR31
(v17)** needs CR30 APPROVED: it extends CR30's guard to the phone and reuses QC1/QC4's helpers.
**CR32 (v18)** needs CR31 APPROVED: no shared code, but the same branch, worktree and guide files (`01`–`05`); its
housekeeping thread waits on CR28's kept views (`KeptViews::is_ready`) and its slow-claim line extends CR28's
`store.slow`.
**CR33 (v19)** needs CR32 APPROVED: both edit `crates/research/src/store.rs` and `crates/infra/src/sqlite/store.rs` in the
same worktree (CR32 rewrites research's run reads and indexes the illustrator's tables), CR32's plan check judges CR33's
new statements, and the same guide files (`01`–`05`).
**CR34 (v20)** needs CR33 APPROVED: LC7 (c)'s new automatic run passes CR33's `may_queue` and joins its log line, both
edit `crates/research/src/illustrator/{actions.rs, trigger.rs}` in the same worktree, CR32's plan check judges CR34's new
statements, and the same guide files (`01`–`04`).
**CR35 (v21)** needs CR34 APPROVED: both edit `crates/research/src/illustrator/{place.rs, actions.rs, trigger.rs}` in the
same worktree (CR34 changed `drawn_view`, `redraw_values`' signature and the parts segments that ES1 now frames), CR32's
plan check judges CR35's new statements, and the same guide files (`01`–`05`).
**CR36 (v22)** needs CR35 APPROVED: U5 extends CR35's `redraw_shape`, `store_redrawn` and the run's result write (the
layout version beside the export shape) and its ensure step, all units edit `crates/research/src/illustrator/{place.rs,
actions.rs}` and the engine's `layer.rs` / `compose.rs` CR35 changed, CR32's plan check judges CR36's new statements,
and the same guide files (`01`–`05`).
**CR37 (v23)** needs CR36 and VA5b APPROVED (`master_plan_settings.md`): U1 edits `crates/research/src/illustrator/
{place.rs, run.rs, actions.rs}` where CR36 put the layout version, `settled_placements` and sum lines and VA5a/VA5b the
example call and Try on; U2 edits the card (`DimensionCard.tsx`, `DimensionStage.tsx`) VA5b and CR36 changed; branch
`feature/settings-kit`; CR32's plan check judges CR37's new statements; the same guide files (`02`–`05`).
**CR38 (v24)** needs CR37 APPROVED: both edit `crates/research/src/illustrator/setup.rs` (CR37 Try on's marks; CR38
`example_guide`, `example_photo`, the sources) in the same tree on `feature/settings-kit`; CR32's plan check judges
CR38's new statements; the same guide files (`02`–`04`).
**CR39 (v25)** needs CR38 APPROVED: both edit `setup.rs` (`example_guide`, `lines_on_example`, `published_drawn`) and
U2's set rows use CR38's set views; U1 edits `place.rs`, `actions.rs` and the engine's `layer.rs` CR36–CR37 changed;
CR32's plan check judges CR39's new statements; the same guide files (`02`–`04`).
**CR40 (v26)** needs CR39 APPROVED: U1 edits the engine's `layer.rs` (`line_svg`, beside CR39's `stacked_rows`) and `place.rs`'s layout version CR36 made and CR39 used; U2 edits `setup.rs` (`try_on`, `published_drawn`'s users) and the Views page and Try on CR38–CR39 changed; branch `feature/settings-kit`; no new statement for CR32's plan check; the same guide files (`02`–`04`).
**CR41 (v27)** needs CR40 APPROVED: the same tree; it edits `trigger.rs` (the scan CR33, CR35 and CR40's layout version
use) and `apps/desktop/src-tauri/src/lib.rs` (`BlockingFinish`, which CR40 extended); one new statement for CR32's plan
check (on its new index); the same guide files (`02`–`04`).
**CR42 (v27)** needs CR41 APPROVED: both edit research's illustrator (`trigger.rs` / `actions.rs`), the illustrator API
and `lib.rs`'s test module; U1 re-derives ID4's publish tests and edits the publish service, `StoreTx` and the window's
bridge CR29–CR30 made; new statements for CR32's plan check (by primary key and `session_id`); the same guide files.
**CR43 (v28)** needs CR42 APPROVED: both edit `crates/research/src/illustrator/actions.rs` (CR42 the card, CR43 the points
view) in the same tree on `feature/settings-kit`; U1 edits `setup.rs` (`lines_on_example`, `try_on`) CR38–CR40 changed;
U2 edits `PlacePoints.tsx` IC4 and CR34 changed; no new statement for CR32's plan check; the same guide files (`02`–`04`).
Runner: `tools/pipeline/run_phase.sh phase CR1_quick_fixes`, then the same for CR2, CR3, CR4, CR5, CR6, CR7, CR8,
CR9, CR10, CR11, CR12, CR13, CR14, CR15, CR16, CR17, CR18 and CR19 (CR4–CR19 launched with `PSM_IMPLEMENTER=claude`). Then CR20, CR21 and CR22 (v12), also with `PSM_IMPLEMENTER=claude`. CR20's try-out is a real session with a split
template on the work Mac and the phone (a build made with `tools/release/release.sh --sdk <root>`) and a set's own photo
in Settings; CR21's is twenty photos classified fast on the work Mac, ⌘Z, "Arranged — next", and the phone unchanged;
CR22's is moving, reordering, switching sessions, starting one, the template editor and the review page at speed, and
the phone unchanged.
Then CR23 and CR24 (v13), also with `PSM_IMPLEMENTER=claude`. Their try-outs are on the work Mac and the phone: CR23
finishing with Done, opening sessions from the phone (the Mac follows), ‹ SKU and the Menu, and the Mac as before;
CR24 (Shopify connected) starting a shop product's session with the set-fields step, a New item, a barcode label
scanned, and the Mac's New session as before.
Then CR25 (v14), also with `PSM_IMPLEMENTER=claude`. Its try-out is on the work Mac and the phone (Shopify connected):
reframing a split shot on both apps right after the full photo arrives, a Sideboards set condition in cm, a unit switched
from mm to cm, and the Sideboards set applying to a 190 cm sideboard.
Then (v15, E13) `tools/pipeline/run_phase.sh phase CR26_batch_and_compare`, then `IC4_piece_and_points` (illustrator
track), then `CR27_page_view`, with the runner's default implementer (Codex; Claude Opus when Codex is out). CR26's
try-out is on the work Mac: several stopped sessions ticked → ⋯ → Research again, seen to queue; a Sideboards shot
compared with another Sideboards set's shot. CR27's: G in a session shows the two-column page, G again the normal view;
after a restart the choice is kept.
Then (v16, E14) `CR28_screens_open_at_once`, then `CR29_screens_kept_in_the_window`, with the same default implementer.
CR28's try-out is on the work Mac and the phone: a session opened from the list shows before Capture One switches, quick
opens one after another, a session opened from the phone, and the day's log read for `screen.shown`, `view.read`,
`store.slow` and `store.held_across`. CR29's: back to the Sessions page (and its other filters and pages) at once, D at
once, the first of a dozen sessions opened again at once.
Then (v17) `CR30_window_reads_one_client`, then `CR31_phone_reads_one_client`, with the same default implementer. CR29's
try-out adds a hovered row opening at once and the Mac's Wi-Fi off; CR30's: Settings, the conversations panel and the
page view at once on a return, a template edit seen in its session, the camera dot and Settings → Camera agreeing;
CR31's: the phone's Sessions screen and a repeated search at once, two New items with two SKUs, the phone after the Mac
is relaunched.
Then (v18, E15) `CR32_database_stays_fast`, with the same default implementer. Its try-out is on the work Mac with its
real data: the app opens (the migration runs) and shows the Sessions page as before; the log then has `db.size` and
`db.cleared`; a working session with previews and a publish leaves no `store.slow … scope=job_claim` line; a held or
failed publish from before still resumes.
Then (v19, E16) `CR33_published_not_drawn`, with the same default implementer. Its try-out is on the work Mac with its
real data: a restart leaves published sessions undrawn (one `illustrator.skipped … reason=published` line each, no new
"Changed after publishing" mark); Draw on a published session's card gives "Changed after publishing · New dimension
drawing"; a width changed on a published drawing gives "Dimension drawing redrawn"; an unpublished session is drawn on
its own as before.
Then (v20, E17) `CR34_lengths_in_cm`, with the same default implementer. Its try-out is on the work Mac with its real
data and the shop connected: the shop's fields refreshed (Extensions editable); every guide's Width, Height, Depth and
Seat height changed to the `measurements` fields with no drawing changing; a width changed by a centimetre redrawn in
cm; a Tables view from the extended shot with an Extensions repeated-parts line; a table with `50`, `50` drawn as two
segments (Place points per extension if the count differs); one test product published, its Extensions reading 50, 50.
Then (v21, E18) `CR35_export_shape`, with the same default implementer. Its try-out is on the work Mac with its real
data: Settings → Illustrator shows Exported shape = Square (1:1); an unpublished session's earlier drawing is square a
few seconds after the start, still approved, with no AI cost; a published session's drawing keeps its shape and no
"Changed after publishing" mark; Portrait (4:5) and back to Square recompose the unpublished drawings within seconds; a
width changed on the published session redraws it square ("Dimension drawing redrawn"); a publish sends a square
drawing.
Then (v22, E19) `CR36_lines_across_and_sums`, with the same default implementer. Its try-out is on the work Mac with its
real data, on the table of the owner's 9 December screenshots: a few seconds after the start its unpublished drawings
are recomposed (no AI cost, approval kept); the front view's leg gap is drawn across the legs at mid-height; the side
view's floor clearance has its extension lines outside the legs; the extended view's old total is a sum line, and a
"Sum of…" Width + Extensions line reads the extended length; a gap line's height moved in the editor; a cleared width
gives "Width + Extensions: Width has no value" and no sum line, and typing it back redraws at once; a published session
keeps its drawings with no new "Changed after publishing" mark.
Then (v23, E22) `CR37_nothing_to_draw` on `feature/settings-kit`, with the same default implementer. Its try-out is on the
work Mac with its real data: a few seconds after the start, an unpublished stool's drawing that was Needs points only for
an empty Shelf height reads To check (no AI cost); approved, then the shelf height typed gives one AI run and Needs points
or To check; "Not on this piece" on that card gives To check and "Shelf height is left out · Show it again"; Show it
again brings the line back; a guide line edited drops the mark; Required on the measurement removes the third button.
Then (v24) `CR38_set_view_examples`, then (v25, E23) `CR39_beside_the_part`, on `feature/settings-kit`, with the same
default implementer. CR38's try-out is on the work Mac with its real data: Bedside Tables → set "Quantity is 1" → the
view "flat front" on Shot 3 → Make the example drawing gives the drawing; a line drawn and confirmed there stays in the
set; As published and Try on open; a view on a shot without a photo says so in words; an Original view as before.
CR39's: Seating Benches → the Height line → Side → Beside the part (the hint); Try on shows the height beside the
cabinet, left or right; an unpublished bench session redrawn at no cost; a published one unchanged; the assistant
proposing Beside the part for "the cabinet's height"; switching back to Right.
Then (v26, E24) `CR40_cut_at_crossings` on `feature/settings-kit`, with the same default implementer. Its try-out is on the work Mac with its real data, on the owner's coffee tables: a few seconds after the start an unpublished "front side" drawing shows Width's guide line with a small gap where each Shelf height guide line crosses it (no mark, no AI cost); a published session's drawing unchanged; Settings → Dimensions → Coffee Tables → "front side" says "Width and Shelf height cross on the example drawing. Put Width on top?" and As published shows the gaps; Try on recent pieces says "… on n of 5 pieces. Put Width on top?"; Width put on top: the note goes and the drawings are redrawn at no cost; nothing about crossings in a session.
Then (v27) `CR41_lines_reach_drawings` and (E25) `CR42_publish_approves_drawings` on `feature/settings-kit`, with the
same default implementer. CR41's try-out is on the work Mac with its real data: a coffee table's Width set to Top in
Settings shows on an unpublished session's drawing within seconds, no restart, no AI cost, approval kept; back to the
bottom the same; the log's `illustrator.guide_saved`. CR42's is on the work Mac with Shopify connected: a session with a
To check and a Needs check drawing, neither approved: the window says "Dimension drawings: 2 sent, 2 approved by this
publish (1 flagged by the check)" with Check; after confirming both say "Approved by publishing" and the shop's field
has both; a drawing that needs points is "not ready, not sent" and stays unapproved; Unapprove and a hand Approve;
Remove keeps a drawing out.
Then (v28, E26) `CR43_place_points_parts` on `feature/settings-kit`, with the same default implementer. Its try-out is on
the work Mac with its real data, on the extending table whose "flat front extended" drawing needs points: in a narrow,
tall window Place points draws Extension 1's handles exactly where they were tapped and keeps them there on a resize;
Done stays open on Extension 2 with "Saved. Extension 2 still needs its points.", a second Done closes; reopened,
Extension 1 reads placed and Reset points works on it; Extension 2 placed and Done closes and the drawing leaves Needs
points; Settings' crossing note on that view names "Extensions" and "Width + Extensions", never `measurements.…`.
CR19's try-out is a real wireless session on the work Mac and the phone (tap then shoot, wait 12 s, the lens cap) and a
table set in Settings. CR18's
try-out starts on the build Mac (the signing identity, once; the release command) and ends on the work Mac (install over
the running old version; quit while the camera searches; the next version opens without keychain questions). CR15's and
CR16's try-outs are real wireless sessions on the work Mac and the phone (helper built with `--sdk`); CR17's is on the
work Mac with Shopify connected. CR12–CR14's try-outs are real
wireless sessions on the work Mac and the phone, on a build whose camera helper is built with `--sdk`. CR10's try-out is A17–A20 on the work Mac and the phone,
starting from the owner's real "Sets" set on Armchairs; CR11's is A21–A22 in Settings. CR8's try-out is short (nothing changes without rules); CR9's
try-out is the owner's A11–A16 on the work Mac and the phone. CR7's try-out is on the phone and the work Mac (Settings → Shooting templates,
then a shoot). CR6's try-out is a real work session on the work Mac, on a build whose camera
helper is built with `--sdk`. CR5's try-out is the owner's real
work session on the work Mac, on a build whose camera helper is built with `--sdk`. Each closes with the owner's try-out on this Mac (no trackpad, Shopify or browser row is
automated; the suite never needs a network, Shopify, Capture One or the camera).
