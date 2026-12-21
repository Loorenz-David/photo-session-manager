# Phase SC8_studio_set_page: the Studio set page in Settings, where you set up your white set

## What you can do now
Settings now has a **Studio set** page after Looks. It has four cards. **Wide plate** shows when your set's one wide
plate was taken. Take (or Retake) wide plate makes the next shot in the open session the wide plate, and **Edit
outline…** lets you drag the set's outline over the plate's picture. **Rollers** lists your roller kinds with their
height, how each is found and whether it is calibrated, and lets you add, edit and calibrate them from a photo.
**Removing rollers** shows Surrounding floor as the method and lets you calibrate the little shadow under a foot from
three photos. **Background** has the Even background switch and your set's white (measured from the wide plate, or
typed). Under the cards, a folded **Advanced** section holds the first-day tuning numbers. In Shooting templates, every
shot now has a **Clean-up** group: remove rollers, replace what is outside the set, and frame beyond the edge.

## Try it yourself
About 10 minutes, best on the studio's first day with the camera tethered.
1. Open Terminal and start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. Open a session, then Settings › **Studio set**.
3. **Rollers → Add roller kind (shoot it alone)…**: name it, type its height, shoot the roller alone on the floor and
   choose that photo. The row reads "Calibrated".
4. **Removing rollers**: Surrounding floor is the method. Clean plate per shot and AI fill read "Later".
5. **Wide plate**: zoom out, empty the set, click **Take wide plate** and shoot once. The card reads
   "Wide plate · <time>".
6. **Background**: leave Even background off and click **Measure from the wide plate**.
7. Back on **Wide plate**, click **Edit outline…**. The plate's picture is under the points. Drag a corner, click an
   edge to add a point, and Save.
8. Settings › Shooting templates → a shot → **Clean-up**: leave both switches on.

## Choices made for you
- **The outline editor's picture is the one the app makes when it first analyses the plate** (Measure from the wide
  plate, or the first photo aligned to it). Straight after Take wide plate it may show a plain area until then, which is
  why step 6 comes before step 7. Say so if you want the picture made right away.
- **After review, the plate's picture is now allowed to load in the window.** It was blocked because its folder was not
  on the list of folders the window may read. It is now on that list.
- **A new outline starts as the whole frame.** Say so if you want a smaller starting shape.
- **"Calibrated" means the app has the roller's outline or its colour band.**
- **Set… takes a colour as `#RRGGBB`.**
- **The photo choosers list the open session's photos.**
- **Add roller kind goes straight to choosing its photo.**
- **Margins are typed in %, 0 to 50.** A template's type shot reads "Unchanged" or "Own values".
- **Times are shown in 24-hour form.**
- **Each Advanced number is saved on its own, when you leave the field or press Enter.** A wrong value shows a sentence
  and is not saved.
- **Reset to defaults also resets the floor texture limit**, not only the alignment numbers, because the button sits
  under all of them. Say so if you want it to leave the texture limit alone.
- **The contact shadow line reads "Contact shadow: <strength> % · <width> px".**

## Not yet
- The session's three-dot menu entry for the wide plate, and the clean-up controls in the editor, come in the next
  phases.
- If you calibrate the contact shadow somewhere else while this page is open, the page shows the new values only after
  you reopen Settings.
- Reordering the removal methods comes when there is a second method.

## Needs you
Nothing.
