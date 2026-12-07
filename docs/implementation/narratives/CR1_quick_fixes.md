# Phase CR1_quick_fixes: a steady session header, publish a selection in one step, and what the AI has cost

## What you can do now
When you open a session, the buttons on the right of the header stay where they are. **Details**, the arrange button, Export/Publish and the menu each have a fixed place from the first moment. The header now reads only that one session instead of the whole sessions list, so it fills in quickly, and a click aimed at Details lands on Details. Until the session is known, the arrange place is empty, so you cannot press it by mistake.

In the sessions list, ticking several sessions and pressing **Review & publish N** opens the publish confirmation for all of them at once. Each product is headed by its name and SKU. You no longer go through the forms one by one. Cancel keeps your ticks.

**Settings → AI spending** shows what the AI has cost today, this month and in total. It splits that by research, writer and search window, by stage, and lists the five costliest sessions; click one to open it. Every AI cost is now kept for good, even after the detailed call records are cleaned up. The research panel in a session's form shows that run's cost.

## Try it yourself
1. Start the app from this branch, on your real data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Open a session from the sessions list. At once, move the pointer onto **Details** and click: the form opens. Watch the right side of the header while it opens. Nothing moves; "Arranged — next" or "Next to review" fills a place that was already there.
3. Open an archived session. The header's buttons stand where they stand for any other session.
4. In the sessions list, tick three sessions and press **Review & publish 3**. The confirmation opens with the three products named and their photos, detail counts, and any held-back suggestions or conflicts. Press **Cancel**: the three stay ticked. Open it again and confirm when you are ready.
5. Open **Settings → AI spending**. Check Today, This month and Total, the research / writer / search-window split, the stages, and the costliest sessions. Click one to open it.
6. Open a researched session's form and look at the research panel: "Cost $…" sits under the run.
7. To run the automated checks for this phase:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   cargo test -p psm-testkit --test suite -- cr1_session_row:: cr1_batch_preview::
   cargo test -p psm-research --test engine cr1_spending::
   cargo test -p psm-research --lib spending::
   cd apps/desktop && npx vitest run src/features/shell src/features/sessions src/features/publish src/features/settings src/features/form
   ```

## Choices made for you
- The first build showed three stage names in AI spending as "Find", "Read" and "Write". The fix changed them to the agreed texts: "Visual search", "Read pages" and "Write texts".
- The fix also tightened the check that the header's places have a fixed width. Before, a place that could grow with its label would also have passed.
- The arrange place is 230 points wide and the Export/Publish place is 110, sized to fit "Next to review (99 left)" and "Publish". Say "make the header places wider" if a label ever gets cut.
- While a session is loading, the arrange place is empty rather than showing a grey placeholder.
- AI spending uses the same simple section layout as the Writer settings. Say so if you want it laid out differently.
- A costliest session with no item type and no title is shown by its SKU.
- AI spending is read each time you open the section. It does not update live while it is open.
- Runs from before this version, whose detailed call records were already cleaned up, count in the totals as "Earlier runs (not split by stage)".

## Not yet
- If you delete a researched session, its AI cost drops out of the totals, even though the money was spent. This needs a decision on how it should count, so it is noted for later.
- The session's name and photo on the left of the header can still fill in a moment late. Only the right side was promised to stay still.
- The search window and the form's photos, mentions and evidence come in the next two correction phases.
- No live publish or live AI call was made in this phase's checks. Your first real check is steps 2–6 above.

## Needs you
Nothing.
