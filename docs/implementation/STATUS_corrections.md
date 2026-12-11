# STATUS — corrections of 28 November (changelog A35)

Running log of the corrections track on branch `feature/corrections`, worktree
`~/Desktop/Developer/Photo-Session-Manager-corrections` (made from `origin/main` at `3428c782`, after PR #33). The main
tracker `STATUS.md` and other tracks' files are not edited by this track. Wake prompt:
`docs/process/prompts/wake_orchestrator_corrections.md`.

## Where things stand
- **2026-11-28:** owner's notes after real use, organised into nine corrections and answered (source link = list or
  single by shop type; asked once per page; no Claude Design). Recorded as changelog **A35** with amendments in 08A,
  08B MC-A4, 07, 07A MC-10, 04 S-H. Planning prompt written:
  `docs/implementation/prompts/reviewer/corrections_plan_r1.md`. Not started: CR1–CR3.
- **2026-11-28 planner done** (Opus, handoff `handoffs/reviewer/handoff_corrections_plan_r1.md`, 0 owner cards): master plan
  + CR1 (3 units, 9 criteria, 37 rows), CR2 (4 units, 11, 53), CR3 (4 units, 14, 59); projection off. Findings: cost
  records deleted by retention after 30 days → permanent cost ledger; Shopify `list.url` not writable → mapped to Tags;
  three late header items (arrange, export/publish, progress); internal ids in two step texts. To fold into the book
  when landed: 07A MC-13 (`list.url`), 08B MC-A8/MC-A11 (cost ledger). Map relayed.
- **Owner go (2026-11-28):** Codex at 100 %; the owner has resets to use, so when Codex runs out **stop and tell the
  owner** (no Opus fallback): runner switch `PSM_CODEX_OUT=stop` (flow log v1.8). Every launch of this track sets it.
- **Owner away (2026-11-28):** "i will leave you running … you can resolve any questions or clarifications with the plan
  and intention" → run CR1 → CR2 → CR3 without waiting between milestones; answer blocked sessions from A35, the book
  and the plan; stop only for Codex out of usage or a material semantic change (card).

- **CR1 implement r1 (15:35–16:05, Codex Sol medium): BLOCKED on file lists only.** U1 header (`f0d3395e`), U2 batch
  publish (`b6230099`), U3 spending except C9 run cost (`d68047a1`). Blocks: `RunView` initialiser in `writer/api.rs`
  outside U3's list; `p01_storage_identity` exact table list and `p09_export_action` mock broken by declared additions;
  HD1 still reads remote pictures/cleared over all sessions. Resolved by the orchestrator from the plan's contracts:
  master plan §3 **Perimeter rule** (for CR1–CR3) and a Continuation block in CR1 (finish C9, HD1 one-session reads,
  the two tests, full gate). Attempt archived; CR1 relaunched.
- **CR1 APPROVED (2026-11-28 17:27).** Continuation implement 17:01–17:14 (Codex Sol, `6e991530`); review r1
  CHANGES_REQUESTED (two small: stage names in AI spending, a too-loose width test); fix r2 (Luna) done but its commit was
  refused by the sandbox's git lock (implement sessions commit fine; fix sessions did not) — orchestrator committed it
  (`599d216a`), handoff DONE, `RESUME=1`; re-review r2 APPROVED. Narrative relayed. Notes in `backlog_corrections/`.
  Open note for later: a deleted session's AI cost drops out of totals.
- **CR2 APPROVED_WITH_NOTES (2026-11-28 18:04).** Implement 17:28–17:58 (Codex Sol), review r1, no fix. Page pinch via
  WKWebView magnification wired (log `allowed=true`), not yet tried on a real trackpad (owner try-out step 2). Notes:
  Keep link hover wording, settings hint, google country domains. Narrative relayed.

- **CR3 APPROVED_WITH_NOTES (2026-11-28 19:55).** First attempt (Codex Sol) cut by Codex usage at 18:07; owner: "you
  can continue using claude" → archived, relaunched with `PSM_IMPLEMENTER=claude` (Opus). Implement 19:00–19:47 (four
  units, `87ffd546`…`601f6732`), review r1, no fix. Notes in `backlog_corrections/CR3_photos_while_checking.md`; the
  first one matters: **the Observe/Condition instructions never say a read's `photos` holds call indexes** (while the
  mention rule says labels) → "From photos" chips can name the wrong photos; one sentence + `INSTRUCTIONS_VERSION` 5.
  Owner told; first item of the next correction round. Narrative relayed.
- **Wrap-up (2026-11-28):** book folded: 07A MC-13 row `list.url` → `tags`; 08B MC-A8/MC-A11 cost ledger
  `research_call_costs` kept by retention (deleted-session gap stated as open). Guide 01 pending rows for both
  removed. Branch pushed; PR #34 to `main` opened; waiting for the owner.

- **Owner 2026-11-29:** will test only when complete; two more before the work Mac: (10) the "From photos" numbering,
  (11) "deleting a session takes its AI cost out of the totals — this shouldn't because that cost has been paid".
  Recorded as **A35 follow-up (10), (11)** (changelog; 08B MC-A4, MC-A8, MC-A11). Cause of (10): contract EK1 asked for
  call indexes while PM2's mention rule asks for form labels. Planning prompt
  `prompts/reviewer/corrections_plan_r2.md` → milestone CR4, then run on Claude. PR #34 stays open; it gets CR4.

- **CR4 planned (2026-11-29, Opus planner, handoff `handoff_corrections_plan_r2.md`, 0 owner cards):** 2 units, 10
  criteria, 22 rows. Found beyond the prompt: marking photos and condition-note photo also came back as positions
  (→ labels); Condition units were reusable across instruction versions (→ same-version precondition; book row 08B
  MC-A7 to fold); SQLite reuses deleted ids, so the CR1 ledger keyed by `call_id` could overwrite a paid row (→
  surrogate key, detached rows); "earlier runs" of a deleted session also dropped (→ backfilled once as ledger rows).

- **CR4 APPROVED_WITH_NOTES (2026-11-29 08:33).** Implement 08:00–08:27 (Opus), review r1, no fix. Notes: the
  schema `description` keyword not yet seen live by OpenAI (owner's first run is the check); nothing rebuilds a run's
  remainder after the one-time backfill (guide 04 row names the rule); plan totals not derived from the fixture
  (lesson for planners). Book folded: 08B MC-A7 same-version reuse; guide 01 pending row removed. Narrative relayed;
  PR #34 updated. Owner tests the whole branch, then the work Mac.

- **Work-Mac build (2026-11-29 10:00):** owner: the Desktop zip (25 Nov) predates the phone integration. Sidecar
  rebuilt against the Sony SDK (`tools/sidecar/build.sh --sdk …/CrSDK_v2.02.00_Mac`; the worktree's copy was a stub and
  the sidecar changed for LV1/LV5), `npm run tauri -- build --bundles app` from `feature/corrections` @ `5543feb9`,
  zipped to `~/Desktop/Session Manager.zip`; old zip kept as `Session Manager (before corrections).zip`.

- **Owner on the work Mac (2026-11-29):** live preview lags over time, missing for long stretches, few frames; help
  texts over the preview take space ("i need a smooth experience and reliable"). Log read (owner's copy
  `~/Downloads/logs 2/psm.2026-11-29.log`): camera Wi-Fi dropped at 09:19 and 10:17 (`NetworkErrorOccurred`, 0x8207,
  not found; owner power-cycled ~09:50), camera fps 20 → 7–12 while phones watched, up to ~900 skipped/min to phones,
  9 `idle` closes, pairings 1 and 3 at once. Owner: "if you place the correct logs to find the culprits i can run a
  fresh real work test"; alternative to weigh: keep the phone's picture off the shared Wi-Fi. Recorded as changelog
  **D22**; planning prompt `prompts/reviewer/corrections_plan_r3.md` → CR5 (measurements + no help texts), then a new
  work-Mac build (sidecar `--sdk`).

- **Owner (2026-11-29):** "wireless is the way to go" — no cables while moving around (camera USB exists but is not
  used); a Wi-Fi travel router only if the measured session shows Wi-Fi overload; otherwise keep the setup as is.
  → CR5's try-out drops the Ethernet stretch (amend the plan when the planner returns); keep the one-phone stretch.

- **CR5 planned (2026-11-29, Opus planner, handoff r3, 0 owner cards):** 2 units, 9 criteria, 29 rows. Found: a
  "repeat" is a local SDK copy (lab: ≤ 1 ms, no air time), so repeats do not explain the fps drop; the sidecar measured
  pull time and dropped it, and the window before a stop was lost (→ a `final` stats line); pings get numbers for
  round trip; Mac Wi-Fi via CoreWLAN (objc2 already in the lock; not probed live). Try-out cable stretches removed by
  the orchestrator (owner: wireless only).

- **CR5 APPROVED_WITH_NOTES (2026-11-29 13:07).** Implement 12:24, review r1 CHANGES_REQUESTED (the phone's reconnect
  report kept the last failed attempt instead of the original drop), fix r2, re-review APPROVED. Notes: the Mac does not
  rate-limit `client_stats`; a doubled stop writes `final` twice (pre-existing). Narrative relayed. Work-Mac build:
  sidecar `--sdk` rebuilt 13:08, app build running; morning zip kept as `Session Manager (29 Nov morning).zip`.

- **Measured session (owner, 2026-11-29 12:33–12:49Z; log `~/Downloads/psm.2026-11-29.log`).** "a bit better … still
  lags"; a photo landed on the next template shot; wants a visible gradient loading on photo containers. Two
  investigations (orchestrator-spawned agents, verified): (1) wrong shot = `match_late_exposure` runs on every exposure,
  any session, 300 s window → claimed stray files filed with no session → chain of arrivals bound at arrival (P57
  backlog note predicted it); (2) lag = camera fps 19 → 14 (low 9) while each ~50 MB RAW uploads over the camera's
  Wi-Fi; Mac Wi-Fi strong; Mac→phone 0.5 % skipped; one hidden-page drop; helper LM1 fields empty from a C++
  dangling-temporary bug (`live_runner.cpp:46`), not a stale helper. Recorded as changelog **D23**; planning prompt
  `prompts/reviewer/corrections_plan_r4.md` → CR6.

- **Owner (2026-11-29):** switches the camera from RAW size M to **RAW S** ("not much difference for what I'm doing");
  will also try a stretch **with the cable** to compare. → CR6 try-out: note the RAW S change and a cable stretch
  (owner's own test; the app stays wireless-first). Amend the plan's try-out when the planner returns.

- **CR6 planned (2026-11-29, Opus planner, handoff r4, 0 owner cards):** 3 units, 12 criteria, 30 rows; contracts LR
  (late-report match), SW (sweep), PB (playout buffer), CK, LM6a, RV, HC, LM1a. Bounds chosen: 15 s late report,
  150 ms playout delay, 3 s probe. Try-out amended by the orchestrator with the owner's RAW S switch and a cable stretch.

- **CR6 APPROVED_WITH_NOTES (2026-11-29 15:12).** Implement 14:35–15:06 (Opus), review r1, no fix. Orchestrator checked
  the helper fix (`live_runner.cpp:45` names the window) and the build id (`--sdk` build reports `6e4f272f` = HEAD).
  Notes: `emit_stats` reached by no automated test (the next real log is the check); helper copy maybe refreshed at
  every start (the new log line will show). Work-Mac build running; previous zip kept as `Session Manager (29 Nov
  afternoon).zip`.

- **Zip delivered (2026-11-29 ~15:15):** `~/Desktop/Session Manager.zip` (CR6, sidecar build `6e4f272f`).

- **Owner (2026-11-29, after trying the previous version again):** iPhone did not lag, an Android phone struggled
  (read the next log per phone). New decisions, asked and answered in chat: (1) **simplified view** setting on the
  phone (no text on live; guides, split line, opacity % while sliding, camera notice while it lasts, focus point until
  focused stay); (2) **double-tap returns to basic**, opacity reset to 35 % (locked or not); (3) **move a template
  shot's crop** (frame position); (4) **property rules** for templates: a rule changes framing and which shots,
  narrowest wins, stores only differences, equals + number ranges, properties from the Mac/Shopify/session creation;
  a shared mechanism reused later by the wireless measurement recording. Recorded as 10J **LV-D22**, 10G §3 frame
  position and **§11**, changelog **D24**, **D25**. CR7 = (1)–(3) (prompt `corrections_plan_r5.md`); property rules
  planned after the owner says whether the rule editor gets a Claude Design first.

- **CR7 planned (2026-11-29, Opus planner, handoff r5, 0 owner cards):** 3 units, 11 criteria, 30 rows. Preview hold
  shows the template over the photo (not live) → book LV-D22 wording corrected by the orchestrator. Owner: rule editor
  built from the description in the simple style (no Claude Design); condition = property → condition → value pickers
  (10G §11 rule 6). Property rules planned after CR7 (not concurrently: same worktree).

- **CR7 APPROVED_WITH_NOTES (2026-11-29 21:29).** Implement 20:57–21:21 (Opus), review r1, no fix. Notes: a crop drag
  released within 300 ms of moving the zoom slider can be lost (backlog); planner survey slips (lesson folded into the
  r6 prompt). Not yet: the Mac session view and Template window show examples uncropped.

- **Property rules planned (2026-11-30, Opus planner, handoff r6, 0 owner cards):** CR8 (3 units, 23 criteria, 70 rows)
  + CR9 (3 units, 13 criteria, 32 rows). Found: a photo's place is stored as a position, so a rule change mid-session
  re-numbers placed photos by their own shot (nothing moves); a left-out shot's photo stays in Main after the shots,
  marked differing; a field change on the Mac now refreshes the phone. Delegated (accepted by the orchestrator under
  the owner's overnight authorisation, all within 10G §11): an AI suggestion picks no rule until accepted; a removed
  field or unconvertible unit makes the rule not apply (type template, shown in the Template window); read-back
  "Table where Extensions is 2"; the New session step shows only for types whose rules use fields, prefilled.

- **CR8 APPROVED_WITH_NOTES (2026-11-30 01:29).** Implement 00:50–01:24 (Opus, effort high), review r1 (thorough: 70
  rows checked, perimeter clean), no fix. Notes: `template.rule` line logged before commit (backlog); RE1 stale option
  rule → folded into the master plan RE1 by the orchestrator before CR9.

- **CR9 APPROVED (2026-11-30 02:03).** Implement 01:2x–01:52, review r1 → one fix (unticking the last option/removing
  the last word saved nothing, so the rule kept matching the old value; now kept as unfinished "Pick a value" and not
  applied), re-review r2 APPROVED. Backlog: comma decimals not taken; empty property picker without a reason.
  Work-Mac zip built for the morning.

- **Owner (2026-11-30 morning), after first use of the rule editor:** could not find how to edit the template again once
  a rule was open (cards identical, Rules list below). Decided (10G **§12**, changelog **D26**): rules shown as **sets**,
  Original first (empty, permanent); a set bar above the cards (prev/next + list); × = Delete shot vs Leave out in this
  set; **own final and shooting order per set**; property picker = **every field** of the type's form, **is any of** for
  all with the field's values loaded and made-up values allowed; **side-by-side comparison** with any shot of another
  item type's template (editor aid). Planning prompt `corrections_plan_r7.md` (with CR7/CR8/CR9 carry-overs).

- **Rule sets planned (2026-11-30, Opus planner, handoff r7, 0 owner cards):** CR10 + CR11. Reading accepted by the
  orchestrator: "own order" starts when the Original's shots are reordered inside the set (placing an added shot keeps
  following the Original); reordering a set with a session open moves no placed photo.

- **CR10 APPROVED_WITH_NOTES (2026-11-30 10:09).** Implement 09:30–10:03, review r1, no fix. Notes: set-priority drag in
  the popover list only tested via onDragEnd (owner try-out A18 is the check); planner lessons (phone shots list in
  shooting order since PH6; carry over CR9 name-clear row).

- **CR11 APPROVED_WITH_NOTES (2026-11-30 10:42).** Implement 10:10–10:36, review r1, no fix. Notes: money typed values
  not checked in the editor; compared picture ~12 px narrower (CSS; owner try-out A22); dedupe rules differ (harmless).

- **Owner, after a real work day with CR11 (2026-11-30 evening; 10J LV-D23, 10G §12 rule 6 amendment, changelog D27).**
  Phone feels slow in workflows → instant actions settled in the background; the live frame at the exposure as the
  photo's **quick picture** on phone and Mac (croppable; owner dropped the RAW built-in JPEG step); fewer trips; fixes
  (first reconnect after a drop, session open without waiting for Capture One, storage warning told once, live-freeze
  measurement); compare crop previews together. Log read on the Mac (not copied): ≈13 s shutter → photo on phone, 952
  session reads (235 duplicates), photos all in the right shot, live ≈17 fps / ≈165 ms. Owner: no Shopify store
  locations needed; checks the deferred Shopify picture tomorrow. Planning prompt `corrections_plan_r8.md`.

- **Instant phone planned (2026-11-30, Opus planner, handoff r8, 0 owner cards):** CR12_fewer_trips_and_fixes,
  CR13_instant_actions, CR14_quick_picture. Readings accepted by the orchestrator: framing on the quick picture opens
  once the photo's file reached the Mac (≈1–5 s); "missing images" treated as unchangeable like a deleted product; the
  embedded-JPEG job keeps running (its `original.jpg` feeds the AI photo reads) but is no longer shown in between — the
  owner's "no need of the small jpeg" is read as "not shown", the extraction is a cheap byte copy. Found by the planner:
  the 75 s is macOS's connect timeout to a camera that is off (a 3 s check first); session open already filed at once
  (only the screen waited); a fixed 1 s look before each filed photo (skipped for ledger-filed files).

- **CR12 APPROVED_WITH_NOTES (2026-12-01 06:45).** Implement 2026-11-30 19:10–19:48 (U1–U4; cut off by the usage
  limit in U5), resumed 2026-12-01 with a resume note (`.pipeline/runs/CR12_resume_note.md`) → U5 + close 06:38; review r1
  via `RESUME=1`, no fix. Notes folded: DF3 `blocked_missing`, DF4 gap window wording (master plan), phone capture not
  yet through `SessionSync.act` → CR14 carry-over; C12(c) test reads the last op early (re-check when
  `CAPTURE_TARGET_ORDER` changes); planner lesson: list earlier tests that time arrivals or compare whole messages.

- **CR13 APPROVED_WITH_NOTES (2026-12-01 07:31).** Implement 06:45–07:25, review r1, no fix. Notes: capture holds the
  pairing's turn, composition revision +1 on re-apply, parity case 23 starts from the default → CR14 carry-over; plan
  lessons (list earlier tests reading a changed shared reader/sending order; check each row's input against PL1/SY3).

- **CR14 APPROVED_WITH_NOTES (2026-12-01 08:17).** Implement 07:32–08:12, review r1, no fix. Notes: an orphan quick
  file after a crash between file and row; the phone's own frame leaves early when the Mac kept none; **the shutter waits
  behind an action already on its way** (owner try-out: if felt, let `capture` skip the queue); the Mac's sweep inverts in
  the dark theme; `previews.rs` `?` after commit can skip events.

- **D28 (2026-12-01 midday).** Owner tried CR14 in real work (log `psm.2026-12-01.log`, cut at 3 MB at 10:31 local, and
  research export of 19 runs, both read on the Mac, not copied). Causes: Mac asset scope lacks the quick folder; framing
  opened only on arrival (≈10 s); shutter queued behind pending actions + pairing turn + full-session answers (0.6 s avg,
  >1 s 134×, max 3.1 s) + capture autofocus ≈0.33 s; picked product keeps only sku/barcode/type/title (shop values read
  only by FormDialog; AI rows skip the shop's value); writer check missed "nick"/"discolouration". Owner answers: no
  second focus after tap-to-focus ("yes"); photos show the piece as sold; new upholstery has no marks; "Completely
  restored" = usual work; writer decides upholstery material from photos until a shop field exists. Book: 10J LV-D24,
  10G §13, 08A §7, 08C §6/§7, 09 amendment, changelog D28. Planning prompt r9 → CR15–CR17; planner started.

- **CR15, CR16, CR17 APPROVED_WITH_NOTES (2026-12-01 13:16, 13:59, 14:42).** Chain run on Claude, review r1 each, no fix.
  Notes: a phone view takes the store lock ≈5×, the build itself ≈1 ms (0.6 s answers likely store waits; read
  `phone.view` lines next); Mac Compose may refuse one save (409) while the photo lands mid-edit; carry-over in its own
  transaction; Reset on a quick picture = default framing; short damage stems ("ring", "mark", "slag", "lös") match
  inside words (follow-up: word-start for ≤4 letters); barcode search unconfirmed + one extra Shopify request per search.

- **CR18 APPROVED_WITH_NOTES (2026-12-01 15:48, fix r2).** Quit bounded (4 s clean, 6 s forced), helper ends with the
  app, leftovers ended, installer, `tools/release/release.sh`, signing identity script (owner runs it once).
- **D30 (2026-12-01 ~16:00).** Owner: shutter after tap-to-focus did not fire, yet the shot moved on (CR15 af=false =
  35 ms full press with the tap's focus already released). Also: greater/less/equal for set conditions (Quantity and
  Extension Quantity are choice fields with numeric options). Book 10J LV-D25, 10G §14; prompt r11 → CR19 (planner +
  run chained).

- **CR19 APPROVED_WITH_NOTES (2026-12-01 16:58).** Focus held after tap (≤10 s), retry with AF after no exposure,
  shot advances only on exposure, "The camera did not take the picture"; number tests on numeric choice fields.
  Notes: an SDK-refused press gives no Mac toast/retry; retry tail test not discriminating. **Release:** owner made the
  signing identity; `release.sh --sdk` failed at step 4 (runs the bundled helper, which cannot load libCr_Core outside
  its installed copy) → orchestrator checked signer (`Authority=Session Manager Local Signing`) and helper build
  (`strings` = HEAD 2fc6b1099189) by hand and packed with `--package`. Follow-up: step 4 must read the build id
  without running the helper.

## Milestones
| Id | What it changes | State |
|---|---|---|
| CR1_quick_fixes | header that does not move; publish a selection straight to the photo confirmation; AI spending in Settings | APPROVED |
| CR2_search_window | trackpad zoom (shared); research links open in the search window; source-link field with Keep link and ask-once | APPROVED |
| CR3_photos_while_checking | large photo view in the form, right-click Search, photo numbers; AI photo mentions with hover preview; evidence kind per value | APPROVED |
| CR4_photo_numbers_and_paid_cost | one photo numbering for "From photos"; a deleted session's paid AI cost stays counted | APPROVED |
| CR5_live_measurements | each hop of the live picture measured every 10 s (camera, Mac Wi-Fi, each phone, the phone's own view); no help texts over the phone preview | APPROVED |
| CR6_right_shot_and_smooth_live | every photo in the shot current when the camera fired; gradient loading sweep; steady live pacing, reconnect on show, frame age, helper summary fixed | APPROVED |
| CR7_simple_view_and_frame_position | simplified live view setting; double-tap back to basic (opacity 35 %); a template shot's crop can be moved | APPROVED |
| CR8_property_rules | rules on item properties choose a template's framing and shots (narrowest wins, differences only) | APPROVED |
| CR9_rule_editor_and_session_fields | rule editor (property → condition → value), New session shows the rules' fields | APPROVED |
| CR10_rule_sets_and_order_per_set | rules are sets (Original first) with a set bar; own order per set | APPROVED |
| CR11_all_fields_and_comparison | every field with "is any of"; Compare side by side | APPROVED |
| CR12_fewer_trips_and_fixes | session revision, answers with state, one read per burst, cache headers; reconnect check, session open, storage told once, freeze measure; compare previews together | APPROVED |
| CR13_instant_actions | every phone action shows at once, settles in the background, refusal undoes quietly | APPROVED |
| CR14_quick_picture | the live frame at the exposure is the photo's quick picture on phone and Mac, croppable | APPROVED |
| CR15_shutter_first | Mac shows the quick picture; shutter sent at once naming its shot; no re-focus after a tap-to-focus within 10 s; session view reused; tap time logged | APPROVED |
| CR16_framing_on_the_quick_picture | crop on the quick picture on phone and Mac, carried to the photo on arrival | APPROVED |
| CR18_smooth_updates | bounded quit, helper ends with the app, installer, release script, one signature | APPROVED |
| CR19_shutter_always_fires_and_number_conditions | tap focus held, retry with AF, advance only on exposure; greater/less/equal on numeric choices | APPROVED |
| CR17_shop_values_review_and_writer | picked product brings shop values; research re-reads them; barcode search; instant AI review; publisher rules; template arrow keys | APPROVED |

## Round E13 (2026-12-08, branch `feature/corrections-e13` from origin/main df9b7e0d, main checkout)
- Before it: E11/E12 (PR #38, merged df9b7e0d): research goes on without SerpApi; automatic web search off by default.
  Signed zip on Desktop = build df9b7e0db6e7 (release.sh step 4 still fails on the signed helper: checked with
  `strings`, packed with `--package`; `npm ci` was needed in apps/desktop first).
- Owner corrections (book E13: 07 batch actions, 08D §17, 10G §12 rule 6, 06 §Page view): batch ⋯ Research again /
  Write texts again (11 sessions stopped 5–7 Dec by SerpApi credit); illustrator piece by framing + tap the piece
  (T1-051226 stool); drawings open with the session; Place points picks the dimension; Compare same item type; page
  view (2 columns, G, remembered, panel ×2). No Claude Design. Codex out → continue on Opus (owner).
- Planning prompt `prompts/reviewer/corrections_e13_plan_r1.md` → CR26_batch_and_compare, IC4_piece_and_points,
  CR27_page_view (sequential).
- Planner r1 DONE, 0 owner cards (CR26 3 units/8 criteria, IC4 3/12 high, CR27 2/5); plans committed 14a0d0f2.
- Chain launched 2026-12-08 ~15:40: `run_phase.sh phase` CR26 → IC4 → CR27, stop at first non-zero; runner logs
  `.pipeline/runs/e13_<id>.runner.log`. Don't use DRY_RUN in the real tree: it writes prompts and an APPROVED state file.

## Run in flight
None. CR25 APPROVED_WITH_NOTES (no fix round). Zip `~/Desktop/Session Manager.zip` = CR25 (build `2ecdf16c`, signed Session Manager Local Signing); CR24, CR22, CR19, CR17, CR14, CR11 zips kept.

## Next
000. Owner tries CR20–CR25 (narratives' try-outs) on the work Mac and the phone; first real scan of a barcode label with the phone; brings the zipped log (split warning day too). Owner will check whether Add shot / Leave out in sets were missed. Follow-up candidates: release.sh step 4 (read build id without running the helper); CR22 notes N1 (adopt the session lane on remount), N2 (review overlay vs earlier read); CR21 N1 (Mac undo vs phone step); CR20 N3/N4 cosmetics; CR23 N1 (cover read per row), N2 (guarded leave inside the claim), N3 (Mac log of archived open), N4 (Menu while opening); CR25 N2 (phone save fits twice), N3 (tracker actor says codex under PSM_IMPLEMENTER=claude); CR24 N1 (shop link by integration kind), N2 (phone item search requests covers), N3 (‹ during a start). After each release, clear `apps/desktop/src-tauri/target/debug` (reached 82 GB).
00. Owner tries CR15–CR17 (narratives' try-outs) and brings the log from the work Mac's logs folder (not a 3 MB copy). Small follow-up candidates: short damage stems at word start; Compose 409 on arrival; barcode request only for no-space queries.
0. Owner tries CR12–CR14 together (narratives' try-outs; shutter from phone and camera body, crop on the quick picture,
   change shots fast, camera off/on, open a session, storage text, Compare previews) and brings the log.
1. Owner tries CR10/CR11 from the real "Sets" set on Armchairs (A17–A22; set-priority drag in Choose set; Compare width),
   and CR6/CR7 in work; brings the log (per phone).
2. Backlog for a small settings polish round if wanted: money typed values; Compare width; set-priority drag if it fails.
3. PR #34 open (body to update for CR10/CR11); the owner merges.

### Paused by the owner (2026-12-08 ~17:15)
- **Approved:** CR26_batch_and_compare (5611fd17), IC4_piece_and_points (17:06; narrative `narratives/IC4_piece_and_points.md`, not yet relayed to the owner).
- **CR27_page_view:** stopped mid-run. U1 (c384023a) and U2 (05779530) are `CHECKPOINT (not approved)` commits; the implementer (Opus fallback, Codex out of usage) was in its closing (guide/handoff) when stopped; no review yet. Resume: `tools/pipeline/run_phase.sh phase CR27_page_view` (the implementer continues from the checkpoints), then relay both narratives.
- **E14 (book 11 rule 7, three amendments; changelog E14):** CR28_screens_open_at_once planned (984b80d1, unchanged). CR29 must be re-planned with CR30/CR31: run `claude -p --agent pipeline-planner --model opus < docs/implementation/prompts/reviewer/corrections_e14_plan_r4.md` (r3 and r4 were stopped before writing anything). Then CR28 → CR29 → CR30 → CR31.
- After all: push `feature/corrections-e13`, PR to main, signed release zip (release.sh; step 4 workaround).

### Done overnight (2026-12-09 ~02:10)
- Resumed after the pause: CR27 APPROVED (4fa8730b); CR28 implement r1 BLOCKED on C11(a)'s bound under a held store → orchestrator amended the row (bound dropped; pairing check from memory → `backlog_corrections/CR28_…`), RESUME=1 → APPROVED (r2); CR29 APPROVED; CR30 re-review r2 MUST (test-only race CR30-R2-B4) → FIX2_AUTHORISED → APPROVED (r3); CR31 APPROVED (3ab1dcc4).
- All seven E13/E14 milestones approved. Branch pushed; **PR #39** to main (not merged; waits for the owner). Signed release built for the work Mac (see the zip on the Desktop).
- Narratives of IC4 and CR27 relayed in the conversation; CR28–CR31 relayed in the morning report.

### E15/E16 (2026-12-09 morning)
- **E15 (book 11 "The app's database stays fast as it grows"):** the jobs table had no index and was never cleared; three
  job workers poll it every 50 ms under the store mutex (8 ms an ask at a year's 400k rows). CR32_database_stays_fast
  APPROVED (76c65275; review r1 B1 → fix r2 → APPROVED_WITH_NOTES; notes in `backlog_corrections/CR32_…`).
- **E16 (08D §18):** the work Mac's start-up (07:33 UTC) drew eight drawings for four older sessions of newly set-up
  types; three published ones showed "changed after publishing · edited in the app" (T2-201126, T3-201126,
  Ch9-011226). CR33_published_not_drawn APPROVED (fd8f90ff; r1 APPROVED_WITH_NOTES).
- Zip `~/Desktop/Session Manager.zip` = build fd8f90ff5f6e (step 4 dyld workaround: build id via `strings`, codesign
  verified, `--package`). Owner to try on the work Mac: `db.size` / `db.cleared` lines; `illustrator.skipped … reason=published`.

### E17 (2026-12-09 afternoon)
- **E17 (08D §19):** the owner moved the shop's measurements to `measurements.*` (`number_decimal`, cm) and keeps
  extensions as `measurements.extensions` (`list.number_decimal`, 1 294 products, up to six entries); values already
  moved in the shop. Owner asked for a general rule instead of numbered extension lines → the **repeated parts** line
  (rule `parts`). CR34_lengths_in_cm planned (master plan v20, LC1–LC9), built on Claude Opus (Codex out of usage at
  13:16; owner redeemed Codex later), APPROVED r1 (4d886402, APPROVED_WITH_NOTES; notes in `backlog_corrections/CR34_…`).
- Owner found after approval: the shop's Extensions list never reached the form (apply_remote skipped `takes_no_default`
  kinds, LC1 added decimal_list) → fixed aaaafef6 with regression test `cr34_shop_read`; suite 2289 green.
- Zip `~/Desktop/Session Manager.zip` = build aaaafef62c3b (step 4 dyld workaround again).
- Not observed yet: what the shop stores after the app writes `["25","25"]` (narrative step 10, one test product).

### E18 (2026-12-09 late afternoon)
- **E18 (08D §20):** the exported drawing's shape is a setting (1:1 default). The first planner run stopped at the
  monthly spend limit (partial files discarded); re-run → CR35_export_shape planned (v21), built on Codex, APPROVED
  r1 (15ecf476, APPROVED_WITH_NOTES; notes in `backlog_corrections/CR35_…`). Zip = build 15ecf476c69f.
- Owner's next request (not yet decided): gap lines placed across the opening, extension lines that never cross the
  piece, sum lines (Width + Extensions) — proposed as E19 — and a view-setup assistant (the owner draws on the example,
  an agent asks and builds the view's setup; drawing by example) as a new chapter, with a live test first.

### E19 and E20–E21 (2026-12-09 evening)
- **E19 (08D §21):** gap lines Across at the middle of the opening, extension lines that stop at the piece, sum lines
  replacing the parts total. CR36_lines_across_and_sums planned (v22), built on Codex then Claude Opus (Codex out of
  usage at 18:19), APPROVED r1 (a7268bea, APPROVED_WITH_NOTES; four notes in `backlog_corrections/CR36_…`).
- Zip `~/Desktop/Session Manager.zip` = build a7268bea9e35 (step 4 dyld workaround again).
- **E20–E21:** chapter 08E (view assistant and Settings kit, from the owner's Claude Design) RATIFIED; planned as track
  `settings` (master_plan_settings.md, phases_settings.txt: VA1 … VA5b), to run on `feature/settings-kit`.
- Drive: 23 GB free, 72 GB of `target/debug`. Runner now tidies before each phase (`tidy_space`); dev profile debug
  info reduced (line tables only for our crates, none for dependencies).

### Settings track (2026-12-09 night, branch `feature/settings-kit`)
- Drive: owner removed `target/debug` → 91 GB free; the runner's tidy step kept the new debug build.
- **VA1_kit_and_shell:** first run stopped at Fable's monthly spend limit (afa14725); re-run after the reset, built by
  Fable, APPROVED r1 (ccbbc116, APPROVED_WITH_NOTES; five notes in `backlog_settings/VA1_kit_and_shell.md`).
  Folded before VA2 (master plan v2, b57032ed): SH.1 shell is a frame (state in `SettingsPage`); UD.1/UD.2 built
  signatures; ⌘Z inside a dialog → VA2 task 6; Assistant registration loop and Esc order → VA3b tasks 1 and 4.
- Zip `~/Desktop/Session Manager.zip` = build b57032eda731 (VA1 + folds; step 4 dyld workaround again).
- **VA2_measurements:** built by Fable, APPROVED r1 (aef00220, APPROVED_WITH_NOTES; seven notes in
  `backlog_settings/VA2_measurements.md`). Folded (master plan v3, 20a94f3a): UD.4 set row; candidate tests accepted;
  notes 3, 4, 6, 7 → VA3b "Carried from VA2". **For the owner:** in a set, leaving out a measurement the set added and
  its lines draw deletes those lines without a question (as before); say "ask first in a set too" to change it.
- Zip `~/Desktop/Session Manager.zip` = build 20a94f3af561 (VA2; step 4 dyld workaround).
- **VA3a_views_backend:** Codex at capacity then out of usage (23:04) → built by Claude Opus; r1 CHANGES (F1: a drawn
  line on a side that already has one could not be confirmed) → fix r2 → APPROVED (eea2286c, APPROVED_WITH_NOTES;
  twelve notes in `backlog_settings/VA3a_views_backend.md`). Folded (master plan v4, 866b4f0d): five small fixes →
  VA3b "Carried from VA3a"; a legacy `parts` line's place on the example deferred to VA5a planning (until then it opens
  as "Place it on the drawing"). No zip: nothing visible until VA3b.
- **VA3b_views_by_hand:** stopped at 00:10 — Fable's implementer exited 1 after 5 minutes (state MISSING; most likely
  the spend limit again, as on VA1's first run). Nothing built. Next: rerun `run_phase.sh phase VA3b_views_by_hand`
  when Fable is available (or set the plan's implementer to opus), then VA4a, VA4b; stop before VA5a.
- **VA3b_views_by_hand:** rerun at 02:11 after the usage reset; built by Fable, APPROVED r1 (b9b6f7d8,
  APPROVED_WITH_NOTES; seven notes in `backlog_settings/VA3b_views_by_hand.md`). Folded (master plan v5, eed392fd):
  UD.1 dropped change untracked; As published keeps editing (owner can say "no editing while As published is on");
  notes 1, 3, 4, 5 → VA4b "Carried from VA3b". Try-out costs about 10¢ (example drawings, ~3¢ each).
- Zip `~/Desktop/Session Manager.zip` = build eed392fd19b3 (VA3b; step 4 dyld workaround).
- **VA4a_setup_agent:** built by Codex; r1 implementer BLOCKED on a plan conflict (AV `no_research` vs §4.6
  `research_unavailable`) → orchestrator resolved it (master plan v6: the status answers, the rest refuse; fix
  c6125803) and resumed at review; r1 CHANGES (F1 the picture marked the line off its place, F2 two red tests, F3 C11(a)
  bypassed the confirm command) → Codex fix r2 → APPROVED (APPROVED_WITH_NOTES). Vision ANE failures were environmental
  (re-run green). Folded (v7): SC.3 mixed answers refused; VA4b "Carried from VA4a". No zip: nothing visible until VA4b.
- **VA4b_assistant_on_views:** stopped at 04:59 — Fable's implementer exited 1 after 47 s (state MISSING; usage limit
  again). Nothing built. Next: rerun `run_phase.sh phase VA4b_assistant_on_views` when usage resets; then stop before
  VA5a (record the paid example call's answers first).
- **VA4b_assistant_on_views:** rerun 07:11 after the usage reset; built by Fable, APPROVED r1 (c5c29025,
  APPROVED_WITH_NOTES; four notes). Folded (v8, 97ffc939): failed turn's reason and `thinking` freed on error → VA5a.
  Try-out costs about 5¢ (½¢ per line read).
- Zip `~/Desktop/Session Manager.zip` = build c5c290252f7f (VA4b; step 4 dyld workaround).
- **Stopped before VA5a** as planned: the example call's answers must be recorded first (paid, about $0.02, master
  plan §9) — waiting for the owner.
- **Example call recorded** (owner-approved 2026-12-10, ≈ $0.02, 29acecf1): three pairs, all lines found; table gap at
  0.30 (v9).
- **VA5a_drawing_by_example:** built by Codex, APPROVED r1 (APPROVED_WITH_NOTES; six notes). Folded (v10): re-ask only
  when that line changes, card words, Try on names → VA5b. No zip (final zip after VA5b). Owner waits for the whole
  track before installing on the work Mac.
- **VA5b_try_on_pieces:** built by Fable, APPROVED r1 (7a375482, APPROVED_WITH_NOTES; four small notes in
  `backlog_settings/VA5b_try_on_pieces.md`). Carried VA5a fixes done (XC.4 re-ask per line, card words, names).
- **Track complete (08E).** Zip `~/Desktop/Session Manager.zip` = build 7a375482 (VA1–VA5b; step 4 dyld workaround).
  One try-out list and every choice: `narratives/settings_track_summary.md`. Owner installs on the work Mac after
  trying it. Next: PR `feature/settings-kit` → main only when the owner asks; the owner merges.
- **E22 (2026-12-10, owner testing side tables):** a stool with no shelf stayed Needs points for Shelf height. 08D §22:
  no value → no line, no call, never Needs points; "Not on this piece" for not-required measurements (kept like hand
  points, "Show it again"). Planned CR37 (corrections v23), Codex at capacity/out → Claude Opus, APPROVED r1 (e143ec8c,
  APPROVED_WITH_NOTES; four notes in `backlog_corrections/CR37_…`, incl. a run finishing can overwrite a left-out mark
  made during it).
- **CR38 (2026-12-10, owner's Bedside Tables report):** a view a set adds ("Quantity is 1" › flat front) could not get
  its example drawing (lookups read only `dimension_guide_views`; set views live in `dimension_guide_set_views`).
  Planned with CR39 (corrections v24), Codex built it; its closing suite was BLOCKED by the sandbox refusing `/bin/ps`
  (installer tests) — rerun outside: 19/19 + 10/10, clippy clean; APPROVED r1 (5d994ea3, four test notes in
  `backlog_corrections/CR38_…`).
- **E23 / CR39 (2026-12-10, owner testing seating benches):** 08D §23 "Beside the part" side (decided from the ends, no
  call, fallback = the drawn side, middle fifth dead zone). Corrections v25; Codex U1–U2, then out of usage → Claude Opus
  U3; APPROVED r1 (eb854a1f, notes in `backlog_corrections/CR39_…`, main one: a Beside line switched off on a published
  session keeps its old extension-line start until redrawn).
- **E24 / CR40 (2026-12-10, owner testing coffee tables):** 08D §24 where lines cross, the guide line is cut (plain gap,
  no mark; the longer guide line is cut; the owner places lines, the app never moves them; Settings names crossings with a
  suggested side, shooting never asks; LAYOUT_VERSION 3 recomposes unpublished drawings once, no call). Planned as master
  plan v26 (XG); Codex out of usage → Opus built U1+U2; paused before review at the owner's request, resumed with RESUME=1;
  APPROVED r1 (e43123e0, notes in `backlog_corrections/CR40_…`: crossings computed on every compose but read only by Try
  on; one 20 ms absence wait in a window test). Stale cross-references folded (08D §16 rule 2, master_plan_illustrator
  §4.1, master_plan_settings SV/TO).
- **CR41 (2026-12-11, defect found answering the owner):** a view's lines saved in Settings reached existing drawings
  only after a restart or a session change; now a save notes its item type and the next runner turn scans its sessions
  (same outcome as the start-up scan, no call). APPROVED r1 (notes in `backlog_corrections/CR41_…`).
- **E25 / CR42 (2026-12-11, owner: no time to approve each drawing):** 08D §25 confirming the Publish window approves
  every to-check / needs-check drawing and sends it (amends HD2, M-DI2); `approved_by` hand / publish; the window counts
  what it will approve and what the check flagged. Codex out of usage → Opus; first review lost the network (ENOTFOUND),
  resumed with RESUME=1; APPROVED r1 (notes in `backlog_corrections/CR42_…`).
- **E26 / CR43 (2026-12-11, owner placing an extending table's leaves):** 08D §26 defects: Place points handles drawn
  in the drawing's own box; a stored part shows placed; Done stays open on what is missing; line names, never field
  keys, in Settings. APPROVED r1 (notes in `backlog_corrections/CR43_…`: the card's `Show where "…" goes` reason can
  still show a field key; after Done stays open the next click places the start).
- Zip `~/Desktop/Session Manager.zip` = build 1a43d2b500ee (settings track + CR37–CR43; step 4 dyld workaround).
- Overnight plan (owner away): VA2 → VA3a → VA3b → VA4a → VA4b in order, a zip and a push after each approval; stop
  before VA5a (the paid example call's answers must be recorded first, master plan §9) or at any owner decision.
