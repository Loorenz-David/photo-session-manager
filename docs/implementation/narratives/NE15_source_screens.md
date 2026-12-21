# Phase NE15_source_screens: choose who develops your photos, on screen

## What you can do now
Settings › Capture One has a new **Development** section with two cards.

**The first card** chooses who develops new sessions: Capture One or Session Manager. It stays on Capture One until you
change it. It also has the switch that makes a native preview of Capture One photos, so you can compare the two.

**The second card is the readiness card.** It shows the four checks for leaving Capture One, with their figures:
- every photo develops
- colour from the chart
- speed on this Mac
- your own approval of the look

Under the checks, a summary says "Ready to switch" or lists what has not passed yet. The card never switches anything
by itself.

**In the sessions list and on photos:**
- Each session's menu can move that session to the other developer. A confirm step first tells you how many photos
  will change and how many published photos keep their look.
- A photo, or a selection, can be **developed natively**, or **re-developed** if it is already native.
- A photo that cannot be shown without Capture One says so and offers **Develop natively**.

## Try it yourself
About 10 minutes. This is the first full native run.
1. Start the app on your test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. Open Settings › **Capture One** and scroll past the page's "Save settings" to the **Development** section. Leave
   "New sessions are developed by" on **Capture One**.
3. Read the readiness card. The colour row will say "Not calibrated yet" until the chart day.
4. In the sessions list, open a test session's **⋯** menu, choose **Develop this session natively**, read the sentence
   and press Confirm.
5. Its photos come back developed by the app. With Capture One closed, adjust and frame one item, then **export** and
   **publish** it.
6. In another session, right-click a published Capture One photo and choose **Develop natively**. The menu warns that
   published photos will show as changed, and Publish then offers to replace that photo.
7. Only after the chart day and your own comparison, set "New sessions are developed by" to **Session Manager**. Until
   then your routine does not change.

## Choices made for you
- **A photo counts as "published" when it is held from its last publish** (pinned). Those photos keep their look when
  you switch a session.
- **The app works out a session's developer from its photos,** because it does not read the session's own setting yet.
  - A session that is native but has no photos, or only published ones, still offers "Develop this session natively".
    Confirming then does nothing.
  - Say so if you want the app to read the session's own setting. That is a small backend change.
- **The "Capture One is needed" message comes from the session's last failed export or publish.** It then marks every
  Capture One photo in that session, and it is forgotten when you reopen the app. Say so if you want this tracked per
  photo.
- **Your approval of the look is an on/off switch, not a checkbox.** Settings uses only its own set of parts, and that
  set has no checkbox.
- **Session rows show no "Native" label,** because adding it would cost a read for every row. The session menu tells you
  the source when you open it. Say so if you want the label.
- **Each readiness row shows "Passed" or "Not yet".**
- **The two cards sit below the Capture One page's form,** under its Save bar. Placing them inside the form broke other
  Settings screens. Say so if you would rather they had their own page in Settings.
- **The review's fix:** the photo grid listens for export results to learn when a run needed Capture One. Outside the
  app window there is nothing to listen to, and this made the automatic checks fail. Now that case is quietly ignored.
  Nothing you see in the app changes.

## Not yet
- Retiring Capture One and setting the capture folder in the app come in a later phase.
- The colour row stays open until the chart calibration and the chart day.
- These smaller items from earlier phases are still open:
  - The photo editor's look list still shows only the photo's own look.
  - The reference picture can keep saying "Developing the reference photo…" after a failure.
  - A colour-balance hue chosen at amount 0 is lost.

## Needs you
Nothing.
