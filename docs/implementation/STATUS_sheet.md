# STATUS — drawing sheet and dimensions at session creation (08D §32–§32B, 10I rules 17–22)

Running log of the track on branch `feature/drawing-sheet`. The main `STATUS.md` and other tracks' files are not edited
by it. Master plan: `master_plan_sheet.md`; run order: `phases_sheet.txt`.

## Where things stand
- **2026-12-24:** plan written (`handoffs/reviewer/handoff_master_plan_sheet_r1.md`, DONE, no owner card): 14 phases, 104
  criteria, 114 criterion rows. Nothing built yet.
- Counts come from the plan files:
  `ls docs/implementation/plans | grep -cE '^DS[0-9]+_'` → 14;
  `grep -hE '^\| DS[0-9]+·C[0-9]+' docs/implementation/plans/DS*.md | wc -l` → 114;
  `for f in docs/implementation/plans/DS*.md; do grep -oE '^\| DS[0-9]+·C[0-9]+' "$f" | sort -u | wc -l; done | paste -sd+ - | bc` → 104.

## Remember
- **The full testkit suite is red on this Mac before any phase** (103, then 98 failures; in the logged run all in the camera
  modules and `ucn_settings_log`, which pass when run alone). The rule for the closing gate is in `master_plan_sheet.md` §7.
- **Install nothing on the work Mac between DS6 and DS10.** On the day of the install the owner confirms the views' sizes first.
- **Owed once, with DS9's build:** a PNG's transparency on the test store. Result: not tried yet.

## Phases
The tracker is each plan file's **Tracker** line. All NOT_STARTED.
