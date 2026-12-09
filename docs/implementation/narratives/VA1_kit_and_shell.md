# Phase VA1_kit_and_shell: Settings in its new frame, with the shared parts every page will use

> Draft written at planning (2026-12-09) from `plans/VA1_kit_and_shell.md`. The reviewer replaces it at approval with
> what was actually built.

## What you can do now
Settings opens in the new frame of the design: a left column with every category, sliding to a second level for the
categories that will have one, and the page on the right. Every page is still the one you know, unchanged, with the Save
button where it was. Behind it, the shared parts of the design are built once (buttons, quiet selects, switches, menus,
lists, the page header with undo and "Saved", the canvas, dialogs) and the round Assistant is mounted for the whole
window, hidden until a page uses it.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app: `cd ~/Desktop/Developer/Photo-Session-Manager` then `tools/release/release.sh --sdk <Sony SDK folder>`.
2. Open Settings: every category is listed as before and each opens its page as before. Capture One, Camera, Export and
   previews and Shopify keep the Save button at the bottom.
3. Make the window as small as it goes: nothing is cut off at the right.
4. From a price label, "Pricing settings" still opens Settings on Pricing.
5. Change a Shopify value and click Health: the "unsaved changes" question still appears.

## Choices made for you
- The small arrow beside each category is drawn by the style, so the category's name is exactly its label. Nothing to change here.
- Text fields on the new pages save when you press Enter, leave the field, or pause typing. Say "save only on Enter" to change it.
- Undo keeps the last 40 changes of a page. Nothing to change here.
- Toasts appear just above the round Assistant button so they never cover it. Nothing to change here.

## Not yet
- No page is redesigned yet: Dimensions › Measurements comes next (VA2), then Views.
- The Assistant shows nothing until the Views page uses it (VA4b).

## Needs you
Nothing.
