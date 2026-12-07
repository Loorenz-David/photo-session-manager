# Phase CR13_instant_actions: every phone action shows at once, and a resend never acts twice

## What you can do now
Everything you do on the phone now shows the moment you do it. That covers tapping a shot, Next, Retake (from the
photo drawer or by swiping left), dragging a photo, swiping to Main or Condition, deleting, and Done or Reset in
Reframe. The phone works out the result with the Mac's own rules, so the current shot moves on exactly where the Mac
would move it. Next now skips a shot whose photo is still on its way, instead of choosing a shot the Mac would refuse.
The success messages ("Shot 01 reopened", "Image deleted", "Framing saved") appear at once too.

Your actions still go to the Mac in the background, in order, one at a time. If the Mac refuses one, only that action
goes back, together with anything you did on top of it that is now impossible. A short message says why, for example
"That shot already has a photo". If the Wi-Fi drops right after an action, the phone sends it again when the connection
returns, and the Mac does it only once. The Reframe editor now closes as soon as you press Done. If the Mac refuses the
framing, the photo goes back to its earlier framing and you open Reframe again.

## Try it yourself
1. Build and start this branch on the work Mac, with the camera helper built for the real camera (replace
   `<sdk root>` with where the Sony Camera Remote SDK is installed; the orchestrator can also make this build for you):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/sidecar/build.sh --sdk <sdk root>
   cd apps/desktop && npm run tauri -- dev
   ```
2. **Change shots fast.** Open a real session over Wi-Fi with the phone connected. Tap empty shots one after another
   and press Next several times quickly. Each change should show at the tap, with no pause and no jump back.
3. **Sort.** Drag photos between shots, swipe up to Condition, swipe left to retake or delete, and open the photo
   drawer and press Retake. Each result and its message should show at once. The current shot should move on where
   the Mac moves it.
4. **Reframe.** Open Reframe on a photo, change the crop and press Done. The editor should close and the new crop should
   show at once.
5. **A refusal.** On the Mac, fill a shot. Then quickly tap that same shot on the phone, before the phone updates. The
   phone should go back to the shot that was current and say "That shot already has a photo". Nothing else should move.
6. **Wi-Fi hiccup.** Right after an action, walk the phone out of Wi-Fi range for a few seconds, then come back. On
   the Mac the action should be done once (one move, one retake). In the log, a resend shows as `repeat=true`.
7. Note the clock time of anything that looks wrong, and bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```

## Choices made for you
- **Every action waits its turn on the Mac**, with or without an id, and the Mac remembers refusals as well as
  successes for a resend. Say "only order actions that carry an id" to change this.
- **Every phone request line in the log** now ends with `request=… repeat=…`; requests without an id show
  `request=-`. Say "only log ids on actions" to change this.
- **An action the phone already knows the Mac would refuse is not sent at all.** For example, tapping a shot whose
  photo is on its way shows "That shot already has a photo" at once. Say "always send and let the Mac refuse" to
  change this.
- **An action that got no answer at all is sent again** 1 second later if the phone is still connected, or as soon as
  the connection returns, but only if the Mac was not restarted in between. Say "resend sooner" or "resend later" to
  change this.
- **A few rare cases follow what the Mac does today.** Sorting a photo that is no longer there says "That photo is no
  longer in the session", and Retake in a session without a template says "This session has no template". Say
  "change the refusal for <case>" to change one.
- **The "photo taken" message cannot fire twice.** If a refused action puts a photo back where it was, the phone does
  not mistake it for a new picture. Say "recheck the capture message" if you ever see a wrong one.
- **Some test set-ups differ slightly from the plan's wording**, where the wording could not be made on a real phone
  (for example, nothing can be dragged while an action is still on its way). The outcome each test proves is the one
  asked for. Nothing to decide here.

## Not yet
- The shutter itself does not show its picture at once yet. The quick picture right after a capture comes in the next
  phase.
- Instant results are a phone feature. The Mac's own screen still shows each change when the Mac has made it, as
  before.
- Instant results have only been checked by the automated tests. Steps 2–6 above, on real Wi-Fi with the real camera,
  are the first real check.

## Needs you
Nothing.
