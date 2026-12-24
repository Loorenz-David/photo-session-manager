# Phase DS1_drawn_at: each view knows which measurements give its width and height

## What you can do now
Nothing new appears on screen yet. Behind the scenes, every view in a dimension guide (front, side, top and so on) can
now store which of the item's measurements give its drawn width and drawn height. For example, a sideboard's front is
drawn at width × height, and an extending table's front is drawn at width plus its extensions × height. From that, the
app works out one size for each view in centimetres. It also groups views that must be drawn at the same scale and tells
which views are seen from above. When a view has no confirmed choice yet, it proposes one. A set (template) can choose
differently from the Original guide, and renaming a measurement renames it everywhere. The Settings screen that shows
all this comes in the next phase. The illustrator and the measuring flow will use this same size, so all three always
agree.

## Try it yourself
Nothing to click yet; the next phase (Settings › Dimensions › Views) shows it. To see that the build is healthy on this
Mac:

```
cd ~/Desktop/Developer/Photo-Session-Manager
cargo test -p psm-testkit --test suite -- sheet::
```

1. Run the command above. It should end with `test result: ok`. These are the tests of this phase: storing the choice,
   computing sizes, scale groups, views seen from above, and the suggestion.
2. Open the app as usual. Your guides and sets look and behave exactly as before. No view is marked as confirmed until
   you confirm it yourself.

## Choices made for you
- **Your current guides are not touched.** No view is confirmed until you confirm it, so nothing is guessed for you. Say
  "pre-fill the suggestions" if you would rather start from the app's proposals.
- **A measurement that does not belong to the item type is refused**, and the message names that measurement. Say so if
  you want a different message.
- **When the app proposes a Drawn at, it also returns the one you stored**, even if a measurement has since been removed.
  That way Settings can show what is wrong instead of hiding it.
- **The item you are working on only steers the proposal when it is of the type shown.** A sofa you are measuring never
  changes the suggestion for tables.
- **A list measurement such as table extensions is only treated as a list when the guide says it is one.** The app does
  not infer that from today's values.
- **Restoring a view in a set to the Original also drops that set's own Drawn at choice**, so the view follows the
  Original fully again. Say "keep the set's choice on restore" to change this.
- **Fix round:** the first build broke three older checks. They expected the database tables without the new field, and
  a query check did not yet know the two new statements used when a measurement is renamed. The fix updated those checks
  to the new shape and changed none of the app's behaviour.

## Not yet
- The Settings screen where you see, accept or change a view's Drawn at (next phase).
- The illustrator drawing at these sizes and scale groups, and the measuring flow using them to decide when an item is
  fully measured (later phases).
- Small items noted for later: a damaged stored value would stop the guide from loading instead of being reported, and a
  set's view can stay marked "Changed" in one rare sequence of edits even when it matches the Original again.

## Needs you
Nothing.
