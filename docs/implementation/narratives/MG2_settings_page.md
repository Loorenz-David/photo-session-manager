# Phase MG2_settings_page: Settings → Manager, and "Who's shooting?" in the header

## What you can do now
Settings has a new page, **Manager**, right after Pricing. There you set Manager's address and its wake address, paste the API key (after that it only ever shows eight dots), press **Test connection**, add the Manager photographers who may shoot on this Mac, choose the pause reason that published-item work is booked under, set the idle pause in minutes and switch **Time tracking** on. Every change saves by itself; the top of the page says "Saved", or "Not saved" with Retry, and a refused value shows its reason under the field. The header now has a **Who's shooting?** button on the Sessions page and inside a session: pick the photographer once and it stays picked after a restart. Two parts the page needed, a status pill and a key field that never shows the key, were added to the shared Settings kit so later pages can reuse them. Nothing is booked in Manager yet.

## Try it yourself
The page has only been checked by automatic tests so far, not by eye, so this is the first time anyone sees it.
1. In Terminal, start the local Manager, and in a second Terminal copy its key to the clipboard:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh up
   ```
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh key
   ```
2. In a third Terminal, start the app on its own scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
3. Open Settings → **Manager**. Set **Server address** to `http://127.0.0.1:8765` and **Wake address** to `http://127.0.0.1:8766`, pressing Enter after each (while testing locally, never leave the real wake address there). Paste the key into **API key** and press Enter: it turns into eight dots and the pill says **Not tested yet**. Press **Test connection**: **Connected**.
4. Press **Add photographer** and choose `psm-test`; again, `psm-test-2`. Choose **Product photos** as the pause reason. The Time tracking switch is still grey: it also needs someone picked as shooting (next step).
5. Go back to the Sessions page. The header shows **Who's shooting?**; pick `psm-test`.
6. Back in Settings → Manager, switch **Time tracking** on.
7. Quit the app and start it again (step 2): the header still says `psm-test`.
8. In Settings → Manager, press **Replace key**, type `wrong`, Enter, then **Test connection**: **Key refused**. Paste the right key back the same way.
9. Type `0` in **Idle pause after** and press Enter: "Idle pause after must be 1 to 120 minutes" appears and nothing is saved.
10. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **Time tracking can only be switched on once someone is picked in the header**, not just added to the list, because that is who Manager books the time to. Adding a photographer does not pick them, and the hint under the switch still reads "Needs a key, a photographer and a pause reason" until you do. Say "make the first photographer I add the one shooting" or "make the hint point to the header" if you want this smoother.
- **Picking "Nobody" in the header switches time tracking off**, and picking a photographer again does not switch it back on; you turn it on again in Settings → Manager. Say "picking a photographer again should resume tracking" if you want the switch to keep your setting (this belongs to the next phase, so say it before then).
- Two pill texts were added that the book did not name: "Not tested yet" (a key is stored, no test since) and "Testing…" while a test runs.
- Why tracking is off shows as a line under the pill ("Manager refused the key", "Manager does not know this photographer", and so on). Say so if you want it inside the pill instead.
- Manager's lists are asked only when you do something: the pause reasons when the page opens, when the photographer they belong to changes, when a key is added and after a test that connected; the photographers when you press Add photographer. Never on a timer, so Settings never keeps Manager awake. If Manager is asleep the page says "Manager is asleep · Test connection wakes it".
- Addresses and idle minutes save when you press Enter or leave the field, not while you type.
- Test connection sits beside the pill at the top of the page and is greyed until a key is stored.
- Removing the key asks first ("Remove the API key?").
- A failed pick in the header shows a message "Could not change who's shooting: …".
- With no photographers added, the header shows no picker at all, so a Mac that does not use Manager looks as before.

## Not yet
- Nothing is sent to Manager about your work: no time tracking yet, even with the switch on. That is the next phase.
- Test connection against a sleeping Manager says "Manager did not answer" until waking arrives.
- No time indicator in the header, no Manager search, no held completions on this page.
- The pill can forget the last test answer after you save another Settings page, and later it could disagree with the reason shown under it; both are noted for the time-tracking phase.

## Needs you
Nothing.
