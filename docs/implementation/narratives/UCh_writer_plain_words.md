# Phase UCh_writer_plain_words: The writer uses plain words, asks less, and reads your notes

*(Draft by the planner, 2026-12-16. The reviewer rewrites it from the built result at approval.)*

## What you can do now
- **Lengths from one place.** The writer takes its lengths only from Settings › Writer › Target lengths, and checks its
  texts against the same numbers. If your settings still had the old 60–120 words (description) and 45 words (condition
  report), they are now 40–100 and 35, once. Lengths you set yourself are kept.
- **Short is fine.** A description shorter than the target is no longer rewritten to fill it up, so no more padding
  with screws and joints.
- **Plain buyer words.** The shipped instruction now asks for everyday words and short sentences. It never names hidden
  hardware, never lists what is missing, and never repeats your answers. Words like "comprises", "provides",
  "fasteners", "stretchers" and "traces of use" are now banned. Your own shop texts are the style examples.
- **Fewer questions.** The writer no longer asks about the item type, measurements, values research found, or
  condition fields left at the shop's default. It still asks how many chairs are sold when several are photographed
  and Quantity is empty.
- **Notes for the publisher.** The Details step has a new box, **Notes for the publisher**, for what you found yourself
  (a maker, a model name, how to call the piece). The writer uses it, and never copies it word for word. The note
  stays on this Mac: it is never published and never researched. If you change it after the texts were written, the
  writer block says "Notes changed since the texts were written · Write texts". Nothing rewrites until you choose it.

## Try it yourself
1. Start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
2. Open Settings › Writer and check Target lengths: 40–100 words for the description and 35 for the condition report.
3. Write texts for an item. The description reads like your shop texts, and a short one stays short.
4. Look at the questions: none about the type, measurements or research values.
5. Type a maker and model into "Notes for the publisher", then choose Write texts. The title and description use them.
   Change the note: the hint appears, and nothing rewrites by itself.
6. Publish: the note is not on the shop.

## Choices made for you
- **The lengths are added to every instruction, including one you edited.** Your edited text itself is never changed.
  Nothing to change.
- **The Swedish examples are translations of your three shop texts**, and they add no fact. Say "use my own Swedish
  texts as examples" to change this.
- **The stool, the bookshelf and the Santos rosewood table are the three examples.** The Mogensen text is not used,
  because it is shortened in the evidence. Say "add the Mogensen text" and paste it in full to use it.
- **"Never ask" applies to findings set to "ask" too.** A finding set to "note" stays a note. Nothing to change.
- **Measurement fields are the fields of the item type's Dimension guide.** Condition fields are the fields of the
  form's Condition step. Nothing to change.

## Not yet
- **Texts that don't need your approval** come with the trusted fields (UCi, UCj).

## Needs you
- **If you edited the writer instruction**, it was left as you wrote it. By hand:
  - remove any word or character counts you typed into it (the lengths are now added from Settings);
  - add the plain-word rules: write for a buyer in everyday words; never name screws, fasteners, joints or hidden parts
    unless a field names them; never list what is missing; use the photo note only to confirm what the piece is;
  - add the defaults: the item type as set is right; condition fields at the shop's default are your assessment;
    "Outside extension" means leaves stored outside the table; take research values as they are; never ask about
    measurements;
  - say that your notes for the publisher are your own research, to use but not copy.
  If you never edited it, there is nothing to do.
