# Phase CR32_database_stays_fast: the app's database stays fast as it grows

## What you can do now
Nothing on screen changes. Every question the app asks its database often, such as when a photo arrives, when a preview is made, when a screen shows a list or when you press a button, now has an index to look it up, so it stays quick after a year of sessions. A check in the test suite asks the database how it would answer each of these questions, on a year's worth of made-up data, so a future change that would make one slow is caught before it ships. Finished and failed background jobs, and the Capture One hook log, are now cleared after two weeks, in small batches, while the app runs. Anything still needed is kept: the export of a session that is not yet published, a publish that can still resume, and the newest preview job of a photo in a session not yet published. A preview that fails and is tried again now reuses its job row instead of adding a new one each time. The log says how big the jobs table is, how much was cleared, and when picking the next job was slow.

## Try it yourself
On the work Mac, with its real data. The backup the app makes at start is the safety net.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
   It opens on your data and the Sessions page looks the same as before.
2. After the first screen shows, open today's log:
   ```
   open ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/
   ```
   Look for a line starting `db.size jobs=… photos=…`, then a line starting `db.cleared jobs=… capture_events=… ms=…`.
3. Work a session: take shots, let previews come in, publish. The log has no line with `store.slow` and `scope=job_claim`, and the screens are as quick as before or quicker.
4. A publish that was held or had failed before this update still resumes, because its export was kept. "Export" of an open session still works.

## Choices made for you
- A session counts as finished for clearing when it is published and has not changed since. Say "keep jobs of published sessions longer" to change it.
- For a photo of a session still being worked on, only its newest preview job is kept and older ones go. Say "keep every preview job of open sessions" to change it.
- The two weeks are counted from a job's last change and from when a hook event arrived. Say "count from when the job was created" to change it.
- Clearing looks at 500 rows at a time and lets other work through between batches. Nothing to change unless you notice a pause.
- The first clearing waits for the app's screens to be ready, but never more than two minutes, so it never holds up opening the app. Say "clear later after start" to change it.
- A database tidy-up command runs only on SQLite 3.46 or newer. The app ships with 3.53, so it always runs. Nothing to change here.
- Only the slow-work warning for picking the next job is made stricter. The warning for waiting on the database stays as it was. Nothing to change here.
- The test suite's check includes a made-up question that has to show up as slow, to prove the check really notices one. Nothing to change here.
- After the first review, the drawing helper's checks now ask for one item's drawing runs only, with an index. Before, they read every research and drawing run ever made and kept one item's. These checks are: is a drawing already under way, should a photo be drawn, and how many corrections today. They give the same answers, and they no longer get slower as your history grows. Nothing to change here.

## Not yet
- The database file does not get smaller. Space freed by clearing is reused for new rows instead.
- The list of changes waiting to publish is not cleared, because it only holds sessions that are not yet published.
- There is no setting for the two weeks.

## Needs you
Nothing.
