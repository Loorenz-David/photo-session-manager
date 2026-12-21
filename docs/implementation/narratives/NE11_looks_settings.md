# Phase NE11_looks_settings: making and tuning looks in Settings

## What you can do now
Settings has a new page, **Looks**, just under Shooting templates. On it you can:
- make, rename, duplicate and remove looks. Each look says where it is used, and a look that is still used cannot be removed.
- pick a reference photo for a look and compare **Before / After**.
- tune every control: Light, Colour (including colour balance, colour ranges and curves) and Detail, for the whole photo, the subject or the background.
- match a look to an export you already approved.

At the top of the page you choose which look main shots and condition photos get when nothing else names one. In Shooting templates, every shot now has a **Look** select. In the photo editor, **Colour ranges, curves, detail ›** takes you straight to the photo's look.

## Try it yourself
1. Start the app on your test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. Open a session with photos, then open Settings › **Looks**.
3. Click **New look**, type "Main shot" and press Enter.
4. Click **Change reference photo…** and pick a typical piece. Switch between **Before** and **After**.
5. Under Light, raise Contrast and let go. Under Colour, lower Saturation a little. In Curves, press inside the square and drag. After each release the After picture updates.
6. Click **Subject** and raise Exposure slightly. Click **Background** and lower Saturation.
7. At the top, set "Main shots without a look" to "Main shot". The look's line now says it is Settings' main look.
8. Go to Settings › Shooting templates, pick a type, and set a shot's **Look**. Open a set: its shots offer "Unchanged" or a look.
9. Back in Looks, click **Match to an approved photo…** → **Choose picture…** and pick an export of the same photo that you liked. The page reads "Matched to an approved photo". A picture of a different photo is refused with "This picture is not of the same photo".
10. In the photo editor, open the Look section → **Adjust this photo…** → **Colour ranges, curves, detail ›**. Settings opens on that photo's look.

## Choices made for you
- **Colour balance:** each zone (shadows, midtones, highlights) is a hue plus an amount. Say "make colour balance three colour wheels" if you prefer wheels.
- **Colour ranges:** each range has a hue, a hue shift, saturation and lightness, and there is no width setting. Say "add a width to colour ranges" if you need one.
- **Saving:** each change is saved the moment you let go of a slider or a curve point, and there is no Save button. Say "add a Save button to looks" to change that.
- **Reference photo:** you choose it from the photos of the session that is open in the workspace. Say "let me pick the reference from any session" to widen it.
- **Vibrance** appears after Saturation, because the engine supports it. Say "hide Vibrance" to drop it.
- **Subject and Background tabs:** sharpening, noise, moiré and vibrance are shown but greyed out there, because they always apply to the whole photo. Say "hide whole-photo controls on Subject and Background" to remove them.
- **Sets:** in a set, a shot shows "Unchanged" whenever its look is the same as the Original's, even if you once picked that same look on purpose. Say "show a set's own look even when it matches" to change that.
- **Default looks:** each default-look select offers "No look" as well as your looks. Say "no 'No look' option" to remove it.
- **Match:** the button stays disabled until the look has a reference photo, and it accepts JPEG, PNG and TIFF exports.

## Not yet
- **The photo editor's own look picker still offers only the photo's current look.** For now, switch looks through templates or the default looks; this is queued for a later phase.
- **The reference picture can stay on "Developing the reference photo…"** if that photo cannot be developed (for example its RAW was cleared after publishing). If that happens, pick another reference photo.
- **Colour balance:** set a zone's amount before its hue. If the amount is 0, the hue slider jumps back to 0.
- **Camera baseline:** the card is read-only. Calibrating from a colour chart comes in a later phase.
- **Studio set:** the Studio set page comes in a later phase.
- **Judging the result:** comparing the look against Capture One on about 30 items is your judgement, recorded when the native source switch arrives.

## Needs you
Nothing.
