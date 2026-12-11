# Phase MG2_settings_page: Settings → Manager, and "Who's shooting?" in the header

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
Settings has a new page, **Manager**, right after Pricing. There you set Manager's address and its wake address, paste
the API key (shown only as dots), press **Test connection**, choose which Manager photographers may shoot on this Mac,
choose the pause reason that published-item work is booked under, set the idle pause (10 minutes by default) and
switch **Time tracking** on. The page is built from the same parts as the other new Settings pages. Two parts were
missing and were added to the shared kit so other pages can reuse them: a small status pill and a key field that never
shows the key. The header has a **Who's shooting?** button: pick the photographer once; it stays picked after a
restart.

## Try it yourself
1. Terminal: `tools/manager_local/run.sh up`. In a second Terminal: `tools/manager_local/run.sh key` (the test key is
   now on the clipboard).
2. Start the dev app on its own scratch data:
   ```
   cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
3. Settings → Manager: **Server address** `http://127.0.0.1:8765`, **Wake address** `http://127.0.0.1:8766` (while
   testing locally, never leave the real wake address there). Paste the key. **Test connection** says **Connected**.
4. **Add photographer**: `psm-test`, then `psm-test-2`. Choose **Product photos**. Switch **Time tracking** on.
5. On the Sessions page, **Who's shooting?** → `psm-test`. Quit and reopen: it still says `psm-test`.
6. Replace the key with `wrong`, press **Test connection**: **Key refused**. Paste the right key back.

## Choices made for you
- Time tracking can only be switched on once a key, a photographer and a pause reason are set. Nothing to change here.
- The photographer and reason lists are asked from Manager only when you open the page or add someone, never on a
  timer, so Settings never keeps Manager awake. Nothing to change here.
- Changing the photographer in the header counts as saving the Manager settings (it clears a "refused" state, so the
  new photographer is tried at once). Nothing to change here.
- With no photographers chosen, the header shows no picker. Nothing to change here.

## Not yet
- Nothing is sent to Manager about your work yet (MG3).

## Needs you
Nothing.
