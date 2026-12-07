# Phase CR4_photo_numbers_and_paid_cost: one set of photo numbers for the AI, and AI costs that stay counted

## What you can do now
The AI now uses only the numbers you see on the form: 1, 2, 3… for the main photos and C1, C2… for the condition photos. That holds both when it is given the photos and when it answers. Before, it was asked for a photo's place in the list it had been sent, and that place is not always the photo's number. So "From photos 2 4" could point at the wrong photo. Now the chips under "From photos", the photos research reads labels from, and the photo each note under "What research saw" sits on are the photos the AI actually named. A number that is not among the photos it was sent points at no photo. Research also looks at the photos again once, rather than copying an earlier look made under the old numbering.

Deleting a session no longer lowers what Settings → AI spending shows. Today, This month, Total, the sources and the stages stay as they were. The day limit still counts that money too. Among the costliest sessions, a deleted one reads "Deleted session" with its amount, and clicking it does nothing.

## Try it yourself
1. Start the app from this branch, on your real data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Open Settings → AI spending and note Today, This month and Total.
3. Open a session with several photos and choose Research → Run again. When it finishes, open the AI popup of a value you can see in the photos. Hover each chip after "From photos": each photo should really show the value. Under "What research saw", each condition note should sit on the right condition photo. (This first run is also the first time OpenAI sees the new wording of the answer form. If it refused that form, the "Look at photos" step would fail. Tell me if it does.)
4. Go back to Settings → AI spending. The totals should have grown by the run's cost, which the research panel shows as "Cost …".
5. Delete a test session that was researched (⋯ → Delete session). In Settings → AI spending, Today, This month, Total, the sources and the stages should be unchanged. Under "Costliest sessions" it should read "Deleted session $…", and it cannot be clicked.
6. (Optional) In Settings → Research, set the day limit just below today's total, then press "Arranged — next" on another session. Research should wait with "Day limit reached", even though the session that spent the money is gone. Put the limit back afterwards.
7. To run the automated checks for this phase:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   cargo test -p psm-research --test engine -- cr4_photo_numbers:: cr4_ledger::
   cargo test -p psm-research --lib spending::
   cargo test -p psm-testkit --test suite -- research::cr4_paid_cost:: a17_delete_session::
   cd apps/desktop && npx vitest run src/features/settings
   ```

## Choices made for you
- If an older research run does not say which version of the AI instructions it used, research treats it as a different version. It looks at the photos again rather than copying that run's look. Say "copy looks from runs that don't say their version" to change it.
- When the cost list is converted the first time the app starts, an old cost entry keeps its link to a specific AI call only if that call matches by number, run and start time. Otherwise the cost is still counted, just without the link to that call. This protects against numbers the database handed out again after an earlier delete. Say "match calls by number and run only" to change it.
- That first conversion also adds a zero-cost entry for any AI call that had none. No total changes.
- The AI step that transcribes a label gives no photo numbers back, so its one photo is known in advance and nothing changed there.
- The internal "costs per run" helper that the spending report no longer needs was removed. You see no difference.
- Two deleted sessions show as two separate "Deleted session" lines, not one combined line. Costs from sessions deleted before this change, whose session can no longer be known, count in every total but in no session line.

Say what you would like different and it goes into the next correction.

## Not yet
- Nobody has run the new AI wording against OpenAI yet. Step 3 is the first live check.
- Old suggestions keep the "From photos" chips their run gave them. Run research again on an item to get chips built from the new numbering.
- The tool that replays recorded research runs still re-sends old recordings with the old wording. It compares values, not photos, so nothing it reports changes.

## Needs you
Nothing.
