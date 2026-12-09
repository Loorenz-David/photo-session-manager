# View assistant — functional brief for the design (2026-12-09)

What the screen must let the owner do and what it must show. It says nothing about layout, components or visual
style on purpose: those are the design's to decide.

## Context
- **The app:** Session Manager, a Mac app a furniture photographer uses to shoot, describe and publish second-hand
  furniture to a Shopify shop. The design must fit inside the app's existing Settings.
- **What this screen is for:** each item type (Dining Tables, Chairs, Sideboards…) has a shooting template, an
  ordered list of shots, each with a black-and-white example photo. The app makes catalogue-style **dimension
  drawings** of each piece from some of those shots and writes the measurements on them as lines with numbers in cm
  ("120 cm").
- **What a view is:** one drawing made from one shot, with its own lines. A table might have "Flat front", "Flat
  side" and "Flat front extended".
- **What this screen sets up:** once per item type, which lines each view gets and what they measure. After that,
  every new piece of that type is drawn and measured automatically.
- **What it replaces:** a settings-heavy line editor. The owner shows the lines by drawing them on an example, and
  an assistant works out the rest, asking only when unsure.
- **Who uses it:** the owner, a photographer and shop owner. Not technical; works fast; uses it rarely (when a new
  item type or a new view is added, or a drawing comes out wrong).

## What the screen works with (already in the app)
- **The item type's shots:** name, black-and-white example photo, order.
- **The item type's measurements ("dimensions"):** a list of shop fields such as Width, Depth, Height, Seat height,
  Leg gap, Floor clearance, Extensions.
  - Each has a name and an optional measuring hint.
  - Some are lists: Extensions holds one number per extension.
  - The owner can add a field to the list from the shop's fields.
- **The item type's views:** each with a source shot and its lines.
- **Sets:** a view can belong to the base setup ("Original") or to a named variation ("Set"), which stores only its
  differences from the Original.
- **Real drawings of recent pieces of this type,** when there are any, used to try the setup out.

## What the owner must be able to do

1. **Create a view.**
   - Name it and choose its source shot.
   - Choosing the shot makes the **example drawing** by itself (owner 2026-12-09), from the shot's black-and-white
     example photo, in the house style. This takes a few seconds and costs a few cents, so show that it is being
     made, then ready, or failed with a way to try again.
   - When a drawing of that shot already exists, the app offers it instead of making a new one: the view's kept
     reference drawing, or a real drawing from a recent piece of this type. This is free.
   - The example drawing can be made again later, or swapped for another existing drawing. Changing the shot's
     example photo does not remake it by itself: the view offers to make it again, because the lines drawn on it may
     need moving.
   - Several views may come from the same shot, for example a main view and a "details" view, so the main drawing
     isn't crowded.

2. **Draw a line where a measurement belongs,** directly on the example drawing: across the legs, under the apron,
   along the top, down the side. Drawing roughly is fine.

3. **Get the assistant's proposal for that line, in plain words,** for example "Leg gap, between the two front legs,
   drawn across the opening at mid-height".
   - **The proposal says:**
     - **which measurement it is,** chosen from the type's dimensions;
     - **what it is measured between,** the two ends on the piece;
     - **how it will be drawn:** across what it measures, or outside the piece on one side with short lines out to
       it.
   - **The owner can then:**
     - accept the proposal;
     - choose a different measurement;
     - move either end;
     - switch between across and outside;
     - delete the line.
   - **When the assistant is unsure, it asks one short question** with two or three choices plus a free answer, for
     example "Between the front legs or the back legs?" or "At the feet or under the apron?".
     - A line waiting for an answer is clearly marked.
     - Other lines can be drawn meanwhile.
   - **The assistant may say it cannot tell what a line measures.** The owner then picks the measurement and the
     ends by hand.
   - **It may offer to add a missing measurement:** "No Floor clearance in this type's dimensions. Add the shop
     field Floor clearance?"

4. **Special kinds of line,** proposed by the assistant when they fit and chosen by the owner otherwise:
   - **Repeated parts:** one line drawn over several similar parts (extensions, drawers, shelves, sofa modules) that
     becomes one segment per part, each with its own number, from a list field such as Extensions.
   - **Sum:** a line whose number adds several measurements, for example "Width + Extensions" for the extended
     length.

5. **See how it will look.** Show each line as it will be published, with its number from a sample value (or the
   field's name when there is no value), so the owner can judge crowding and readability.

6. **See all lines of the view at once.** For each line: its name and its state.
   - **The states are:** confirmed, waiting for an answer, or could not be placed.
   - **The owner can:** select a line to see it on the drawing, remove one, and change which lines sit closer to or
     further from the piece when several share a side.

7. **Try the setup on other pieces before relying on it.** Run the view on the drawings of one or more recent pieces
   of this type and see where each line lands.
   - Mark the lines that landed wrong.
   - A wrong landing can lead back to the line (move its ends on the example, or answer a clarifying question).
   - Trying costs about half a cent per drawing, so show that it uses the assistant.

8. **Fine corrections, rarely needed.** For one line: its side, its distance from the piece, which side its number
   sits on, and for an across line the height it is drawn at. This must be possible without getting in the way of
   the main flow.

9. **Changes save as they are made,** with a way to undo the last change. Nothing needs a final "save".

10. **Sets.** The screen shows whether the owner is editing the Original or a Set.
    - What a set changes compared with the Original is visible: lines added, left out or changed.
    - The owner can switch between them.

11. **When the assistant cannot run** (offline, no key, daily spending limit reached): everything still works by
    hand. The owner draws a line, picks the measurement and places the ends. The screen says why the assistant is
    not helping.

## What happens afterwards (not on this screen, for context only)
- **Drawing new pieces:** for each new piece of the type, the app makes its drawing and the drawing assistant
  places the view's lines on it, following the example.
- **The numbers** always come from the piece's own measurements, never from the assistant.
- **Correcting in a session:** if a line lands wrong on one piece, the photographer corrects it there with "Place
  points"; this screen is not involved.

## Things the design should not assume
- That the owner knows drawing or CAD vocabulary. Talk about legs, top, apron, opening, side.
- That every view is a straight front view. Some shots are at a 3/4 angle, and lines then follow the piece's edges.
- That one shot means one view. A shot can feed several views.
