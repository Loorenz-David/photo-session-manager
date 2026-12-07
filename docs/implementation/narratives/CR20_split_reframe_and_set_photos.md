# Phase CR20_split_reframe_and_set_photos: split photos can always be reframed, and a set can have its own photo for a shot

## What you can do now
A photo taken with a split template, or framed first on the quick picture, can now be zoomed and moved in Compose on the Mac and in Reframe on the phone, like any other photo. The "invalid split framing" warning no longer blocks you, and you no longer have to switch to Normal and back to Split. The cause: when Capture One made the full-size master, the framing kept the measurements from the smaller preview, which has a slightly different shape. That left the split a few pixels off its exact 2:1 shape, and both editors refused every change. Now the framing is fitted to the photo's real size whenever that size changes. Framings that already fit are never moved, and photos stored wrongly by older versions are fixed once when the app starts.

In Settings → Shooting templates, a set can now give one of the template's shots its own example photo, name and description. The card shows "Changed", and "Use the Original's photo" brings the Original's photo back. Sessions that use the set show the set's photo and name on the phone (shot list, guide) and on the Mac (template view, Template window). Sessions of the Original and of other sets keep the Original's. The add tile in a set now reads "Add shot to" followed by the set's name.

## Try it yourself
On the work Mac with the camera and the phone. Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Shoot with a split template.** In a session whose template has a split shot (with a zoom), shoot that shot from the phone. On the Mac open the photo in Compose (R), zoom in and move the crop. It moves and saves, with no warning about the split. Do the same on the phone (Reframe): pinch and drag, then Done saves.
2. **Framing on the quick picture first.** Shoot the split shot again. Before the photo arrives, reframe the quick picture on the phone. When the photo arrives, open it in Compose and zoom again. It works.
3. **An older photo.** Open a split photo that showed the warning in the previous version. It now reframes without making it Normal and Split again. The day's log has a line `composition.repaired count=` with a number from the first start.
4. **A set with its own photo.** Settings → Shooting templates → Armchairs → the set "Sets". On shot 2's card click the picture ("Replace photo") and choose another photo, then type a new name. The card says "Changed". Add a shot with "Add shot to Sets". Open a session that uses the set: the phone's shot list and guide show the new photo and name for shot 2 and the added shot, and so does the Mac's Template window. A session of the Original still shows the Original's photo.
5. **Back to the Original's photo.** On that card click "Use the Original's photo". The Original's photo is back, and "Changed" goes away if nothing else on that shot was changed.

## Choices made for you
- **A photo that Capture One changed in a way that needs your review** (amber corner, "Re-frame") keeps its old framing until you confirm it, as before. It is not fitted silently. Say "fit those too" to change this.
- **The test for a framing carried at a late match** puts the phone's framing in place by hand, because in the real app a late match never has a phone framing yet.
- **The log line about a fitted framing** says `from=-` when the framing was made before the photo had any size.
- **The set's own photo is stored as a file name**, and each screen builds the full path from it, the same way it does for the Original's photos.
- **The phone's shot list has no description,** so the set's own description shows on the Mac, and the phone shows the set's name.
- **A shot left out in a set keeps a fixed name** (you can't rename it until you bring it back). A type card's picture button says "Replace photo" or "Add photo", like the Original's.
- **Clearing a set's name and description** goes back to the Original's. The set's other changes to that shot stay. If nothing else was changed, the shot is no longer marked "Changed".

## Not yet
- A new way to frame photos, or other reframing rules: the Compose and Reframe gestures are unchanged.
- If you edit a set's shots in an older version of the app, that version drops the set's own photo, name and description, and the copied photo stays unused in the template's folder until the template is deleted.
- Small things noted for later: on a set's card the description button looks filled whenever the Original has a description, and typing exactly the Original's name into a set's name field marks the shot "Changed".

## Needs you
Nothing.
