# Phase UCh_writer_plain_words: The writer uses plain words, asks less, and reads your notes

## What you can do now
The writer now takes its target lengths only from Settings › Writer and checks its texts against the same numbers. If
your saved settings still had the old 60–120 words for the description or 45 words for the condition report, they move
once to 40–100 and 35; lengths you set yourself stay. A short description is no longer rewritten to fill it up. The
shipped instruction asks for everyday buyer words, never names hidden hardware or lists what is missing, and your own
three shop texts (the stool, the bookshelf, the Santos rosewood table) are its style examples. The writer no longer asks
about the item type, measurements, values research found, or condition fields left at the shop's default, but it still
asks how many chairs are sold when Quantity is empty. The Details step has a new box, **Notes for the publisher**: the
writer uses it as your own research, it never goes to the shop, and when you change it the writer block offers "Notes
changed since the texts were written · Write texts" without rewriting by itself.

## Try it yourself
1. Start the app on scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
2. Open Settings › Writer › Target lengths: the description reads 40–100 words and the condition report 35 (if they read
   60–120 and 45 before).
3. Open an item with a few fields set and choose Write texts. The description uses everyday words, with no screws or
   stretchers and no list of what is missing. A short one stays short.
4. Look at the questions in AI review: none about the item type, measurements or values research found. With several
   chairs photographed and Quantity empty, the "how many are sold" question still comes.
5. On the Details step, type a maker and model you found yourself into "Notes for the publisher", then choose Write
   texts: the title and description use them, in the writer's own words.
6. Change the note. In AI review the writer block says "Notes changed since the texts were written · Write texts".
   Nothing rewrites until you press Write texts.
7. Publish the item: the note is not on the shop.

## Choices made for you
- The lengths are added to every instruction, including one you edited; your edited text itself is never changed. Say
  "don't add the lengths to my own instruction" to change this.
- The Swedish examples are translations of your three shop texts and add no fact. Say "use my own Swedish texts as
  examples" and paste them to change this.
- The shortened Mogensen text is not an example. Say "add the Mogensen text" and paste it in full to use it.
- "Never ask" also covers findings set to "ask"; a finding set to "note" stays a note. Say so if a kind should still be
  asked.
- Measurement fields are the fields of the item type's Dimension guide, and condition fields are those of the Condition
  step. A dimension that only a line set adds for one session is not counted. Say so if you use line sets that add
  dimensions.
- Rewriting with a new note that gives the same texts counts as written, so the hint goes away. Nothing to change.
- The hint is hidden while the writer is writing and comes back afterwards if it still applies. Nothing to change.
- "Notes for the publisher" also appears in the photo-note step's list of fields and in the measuring tape's field list,
  like "Restoration done". Its text is never sent to research, and research can never fill it. Say so if you want it
  removed from those lists.

## Not yet
- Texts that don't need your approval arrive with the trusted fields phases.
- With the "send the title formula" switch on, the formula still says 70 characters even if you change the title length
  in Settings. The switch is off by default.

## Needs you
**Card 1 — Your Santos rosewood text as a writer example: keep it word for word, or adjust two phrases?**
- **Question:** Should the third style example stay exactly as you wrote it, or lose its two ", adding…" / ", bringing…"
  phrases?
- **Story:** The writer copies the style of your three shop texts. Your rosewood table text says "…one at each end,
  adding 52 cm on each side…" and "…by our team, bringing out the deep, striped grain…". The writer's own checker flags
  that comma-plus-"-ing" shape as AI-sounding and rewrites it. So the example teaches a habit the checker then punishes:
  some descriptions get an extra rewrite (a small extra model cost) or a "Check:" note.
- **Branches:** *Keep verbatim* → nothing changes; the occasional extra rewrite stays. *Adjust* → the example becomes
  "…one at each end, and add 52 cm on each side…" / "…by our team, which brings out…"; the checker and the examples
  agree. *Allow the shape* → the checker stops flagging ", adding"-type phrases everywhere.
- **Recommendation:** Adjust the two phrases: one small edit keeps your voice and makes example and checker agree.
- **On silence:** the text stays verbatim as shipped now; nothing else waits on it.
- **Trace:** plan UCh rows C6(a), C6(c); book 08C §7A.2; `EXAMPLES_EN[2]`, `EXAMPLES_SV[2]`; post-check pattern rule.

**If you edited the writer instruction yourself**, it was left as you wrote it. By hand:
- remove any word or character counts you typed into it (the lengths are now added from Settings);
- add the plain-word rules: write for a buyer in everyday words; never name screws, fasteners, joints or hidden parts
  unless a field names them; never list what is missing; use the photo note only to confirm what the piece is;
- add the defaults: the item type as set is right; condition fields at the shop's default are your assessment;
  "Outside extension" means leaves stored outside the table, "Inside extension" leaves stored in it; take research
  values as they are; never ask about measurements;
- say that your notes for the publisher are your own research, to use but not copy.
If you never edited it, there is nothing to do.
