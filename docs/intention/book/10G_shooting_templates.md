# 10G — Shooting templates (mechanical photo arrangement)

> **Amended 2026-12-19 by 10K and 10L (changelog N10).** A template shot's presets gain a look (`Presets.look`, 10K §Domain model) and clean-up switches (10L `CleanupPreset`).

**Status: RATIFIED** (owner David Loorenz, 2026-11-16 00:20, in chat; owner answers to four questions recorded in
§9). Written by the orchestrator from the owner's own description; this chapter is the authority for the feature.
Branch `feature/agentic` (synced with `main` at `23cd3c6`). Deadline: usable on the work Mac on the morning of
2026-11-16.

This is **mechanical**, not an assistant: no model call, no network, no cost. A later assistant (adjustments,
automatic recovery) builds on it and is a non-goal here. It is the "shot template" that 08A §12 deferred, and the
"existing ordered shot template" the raw idea assumed.

## 1. Outcome (the owner's words, condensed)

For each item type the person keeps a **shooting template**: the angles of that type, in **final order** (the
order of the session's Main photos and of the upload), each angle a **container**. The person also records the
**order in which they physically shoot** those angles, which differs from the final order. When a session of that
type is open, its photo area shows the containers **faded and numbered, in final order, waiting to be filled**. As
photos arrive, each fills **the container of its place in the shooting order, by when it was shot, not when it
arrived**: if the third shot arrives before the second, it still goes to the third shot's container, and the second
fills its own container seconds later. A container can carry **framing presets** (for example split frame, and a
zoom-in crop of some amount); a photo that fills it gets them automatically. After the last Main container's shot,
the following photos are **classified Condition automatically**. **Manual changes always win**: the app never
moves a photo back or undoes an edit by itself; it shows a **warning** with a way back to the template ("Back to
template"). Everything in the template editor **saves on every change**.

The owner's example (the acceptance story, §8): a dining-chair template made from uploaded example photos (shown in
black and white so they read as a template, not as the person's photos); container 3 set to split and zoom; the
shooting order set; a new dining-chair session shows the faded containers; shots 1–3 fill 1–3 although shot 3
arrives before shot 2; shot 3 gets split and zoom; after the last Main shot the photos become Condition; the person
moves four condition photos to Main on purpose, sees the warning, ignores it. On the next chair the person
mistakenly puts the split third photo in second place, sees the warning, taps Back to template, and it returns.

> **Amended by 08D (ratified 2026-12-06):** a container may be the **source of dimension views** (08D §4–§5): the photo
> that fills it is also drawn by the dimension illustrator. Placement, presets and the Main order are unchanged; its
> template description carries "Dimension view — straight on gives the clearest lines".

## 2. Vocabulary

- **Shooting template** — per item type (the session's `item_type`, 05 / changelog 42): an ordered list of
  **containers** (final order 1…n), a **shooting order** (a permutation of the containers), and per container an
  optional example image, optional **framing presets**, and an optional **name** and **description** (owner
  2026-11-16: "instead of … 'container #' i can give it a name", the description "of the shot angle" behind an info
  button). At most one template per item type.
- **Container** — one slot of the final Main order. Shown by number only in the session (the example image is not
  shown there; §5). Its presets are values of the existing composition model (10D MC-27…MC-29): split, shape, a
  centred zoom-in crop amount; nothing outside 10D.
- **Shot index** — the place of a photo among the session's shots in shutter order (§4).
- **Placed by template / placed by hand** — whether a photo's current place (classification, position) and
  composition are the template's; any person action on it makes it "by hand" (§6).

> **Amended 2026-11-29 (owner, changelog D25):** a container's zoom-in crop can also be **moved** (frame position,
> §3), and a template can carry **property rules** (§11) that change its shots for items with given properties.

## 3. Settings

- **Settings becomes sectioned**: a side drawer (list of sections) with one page per section; the existing settings
  keep their content and move into sections unchanged. A new section **Shooting templates**. (Owner: "start
  organizing settings into a drawer like domain"; tonight only the drawer and the moves, no redesign of the pages.)
- **Shooting templates section**: choose an item type (the existing item-type list); create its template; **upload
  example photos** (one per container; any image file; stored in the app's data folder, never in the repo; shown in
  black and white everywhere); **drag the containers into final order**; per container set presets (split on/off,
  shape, zoom-in amount); **set the shooting order** by switching to "Shooting order" and **dragging the containers
  into the order they are shot** (owner 2026-11-16, replacing tap-in-order: "allow drag and drop behaviour for
  arranging also"); the number of containers is the number of Main containers. Editor layout (owner 2026-11-16): a
  dashed **add tile** with a plus at the end of the cards (choose photos, or add without a photo); per card the
  remove control is an **×** in the top-right corner (with a confirmation), a name field and an **info** button for
  the description; the card shows the example with the **crop the presets give it** (zoom shown as % and as
  magnification) and the **result** as the session shows it (a Split as its two square halves); no move buttons. **Every change is saved immediately** (no Save button; a failure is shown and nothing
  already saved is lost). A template can be deleted. Templates are local settings of this Mac (not in Shopify).

**Frame position (owner 2026-11-29, changelog D25):** "not only i need the capability of setting the zoom
reframing … but also the capability of moving the frame around". A container's zoom-in crop is no longer always
centred: on the card the person **drags the crop** over the example to where the shot is framed (the crop stays
inside the picture; a zoom of 0 has nothing to move). The position is part of the container's presets: the photo that
fills the container gets the moved crop (§4 rule 3, as a composition the person could have set in Compose mode; 10D
MC-27), and the phone shows the shot the same way — the template picture and the live picture are cut to the moved
crop, and a tap to focus lands where the person tapped in that crop. A template saved before has every crop centred
(unchanged).

## 4. Placement on arrival (the rule)

> **Amended by 10J MC-LV3 (ratified 2026-11-26):** rule 2 (shot index → container) and §6's refill and retake are
> replaced, for templated sessions, by **one current shot**: every exposure goes to the container that was current
> when the camera fired; the current shot then moves to the next empty container in shooting order (else the first
> empty, else none → Condition, rule 4 unchanged); the phone can choose it; Retake denies the old photo at once and
> makes that container current. Rules 1 (shot order), 3 (presets), 4 (Condition), 5 and 6 and §6 rules 1, 2 and 5
> still apply. On the Mac, dropping a photo onto a filled container still replaces it (§6 rule 3, card LV8).

Applies only to a session whose item type has a template; every other session behaves exactly as today (P66:
arrives Main, end of list).

1. **Shot order.** The session's shots are ordered by shutter moment: `captured_at` per 05A MC-4 (direct camera:
   the matched exposure's `exposed_at`; Capture One tether: file mtime, which is sequential there). Where the
   direct camera's file numbering (the camera's filename counter, which increases with every shot) is available
   for the session's deliveries, it decides the order among received files, because an out-of-order Wi-Fi
   delivery can be matched to the wrong exposure by the ledger's FIFO rule (10E). Exposures the direct camera has
   reported for the session whose file has not arrived yet **hold their place**: a later shot that arrives first
   goes to its own container, and the container of the missing shot stays empty until its file arrives. The planner
   verifies which of these signals exist in code and states the exact order key; the outcome above is the contract.
2. **Container.** The photo with shot index *k* (1-based, counting only shots of this session that are not deleted
   by a hand action described in §6 rule 4) goes to the container that is *k*-th in the **shooting order**; its Main
   position is that container's final-order number, with empty containers skipped when the Main list is read (the
   publish/export order is the Main list as today).
3. **Presets.** On filling a container the photo's composition is set to the container's presets (as if the person
   had set them in Compose mode; 10D rules apply, including "needs_review" if a preset no longer fits).
4. **Condition.** A shot whose index is greater than the number of containers is classified **Condition**,
   appended in shot order (as if the person pressed C; 06).
5. **Late earlier shot.** When a shot arrives that belongs before photos already placed by template, those photos
   move to their correct containers (they were placed by the rule, so moving them is not "fighting back"). A photo
   placed by hand is never moved by this rule.
6. Arrival, previews, Capture One, retention, research and publish are otherwise unchanged. Placement is one
   transaction per arrival and emits the existing photo events so the UI updates live.

## 5. The session view

- In a templated session the Main area shows the containers **faded, numbered, in final order**; a filled container
  shows the photo as today. Empty containers are visible placeholders only (not photos; never exported/published).
- An **info button** opens the template (the black-and-white examples with their numbers and presets) so the person
  can check the placement. It shows the containers **two per row, like products in a web shop**: the example on
  top with its number, then the name, the shot (or image) number, the presets and the description.
- **Shooting guidance (owner, 2026-11-16 morning):** each empty container also shows its example (black and white)
  and its place in the shooting order ("Shot n"); the container the **next shot** goes to is outlined ("Next") and
  the outline moves on as photos arrive (the same shot count as §4: denied shots and reported shutters count; none
  once every container has had its shot). The info window can list the containers in **final order** or in
  **shooting order**, the next shot marked. Display only: placement is unchanged.
- Untemplated sessions look exactly as today.

## 6. Manual changes win; warnings and recovery

1. Any person action on a templated photo — drag to another place, move between Main/Condition, Deny, compose edit,
   move/copy to another session — marks it **placed by hand**. The app never reverts it.
2. A session with photos placed by hand that differ from the template shows a **warning** (unobtrusive, on the
   session's photo area; also a small mark on each differing photo) with **Back to template**: it re-applies §4 to
   those photos (place and presets) as one undoable step (05A MC-30). Ignoring the warning is fine; it stays visible
   until the photos match again or Back to template is used.
3. **Retake (owner answer 2):** dropping a photo onto a filled container puts it there and marks the photo that was
   there **deleted** (red, undoable as today).
4. **Bad shot (owner answer 1, "both happen"):** deleting (Deny) a templated photo **leaves its container empty**
   (later photos do not move), and shows a **"Shift the rest back"** button on that session: pressing it moves
   every later templated photo back one container in shooting order (for the case where the person reshot at
   once), as one undoable step. The button disappears when there is nothing to shift.
   **Refill (owner, 2026-11-16 evening):** the next shot that arrives **fills the empty container** instead of going
   to Condition: it takes the deleted shot's place in the shot order (the deleted photo is released, as Shift the
   rest back and a retake release it), so it gets that container and its presets and no other photo moves. With
   several empty containers the shots fill them **in shooting order**. Only the latest shot refills: a file that
   arrives late, with later shots already in, keeps its own place (taking an earlier one would move the photos
   after it). The "Next" outline (§5) points at the first empty container, after any reported shutters whose
   files are still on the way. A container emptied by hand (a drag or a move to Condition) is not refilled.
5. Undo/redo (05A MC-30) covers the person's actions and Back to template / Shift the rest back; automatic
   placement on arrival is not an undo step (like arrival today).

## 7. Non-goals (tonight)

Any model or image analysis (matching a photo's content to an angle, auto-straighten, duplicate detection) — the
later assistant; per-container shape for Condition photos; templates shared between Macs or stored in Shopify;
editing a template moving photos already placed (a changed template applies to new arrivals; Back to template uses
the current template); a graph editor for the shooting order (owner chose tap-in-order, then dragging, 2026-11-16).

## 8. Acceptance (the owner's story as checks)

A1 template editor: create a dining-chair template from uploaded examples (shown B/W), reorder, set container 3 to
split + zoom, set the shooting order by tapping; quit and reopen: all kept. A2 session: a new dining-chair session
shows the faded numbered containers and the info button. A3 arrival: shots 1, 3, 2 arriving in that order end in
containers by shooting order, shot 3 with split + zoom. A4 after the last Main container's shot, photos arrive as
Condition. A5 moving four Condition photos to Main shows the warning and nothing reverts. A6 dragging the split photo
to place 2 shows the warning; Back to template returns it (and undo restores the hand placement). A7 Deny leaves the
container empty and outlined as next; the next shot fills it (§6 rule 4, refill). A8 retake dropped onto a filled container: the old
one is deleted (red). A9 a session whose item type has no template behaves exactly as before (P66).

## 9. Owner answers (2026-11-16 00:20)

1. Bad shot: **both happen** → §6 rule 4. 2. Retake onto a filled container: **old one deleted** → §6 rule 3.
3. Shooting order editor: **tap in order** → §3 (now **drag into order**, owner 2026-11-16). 4. Delivery: when built and all checks pass, **join into `main` on
GitHub** for the work Mac, as with research.

## 10. Process for this chapter (owner: "open for you to modify the flow")

No inventory gate and no projection; the planner writes the plans straight from this chapter; Codex implements,
Opus reviews, one fix round; the orchestrator chains the phases overnight and joins into `main` when all are
approved and the full checks pass.

## 11. Property rules (owner 2026-11-29, changelog D25)

**Outcome (owner's words, condensed).** The template of an item type stays the **wide set-up**; some items need
a different shot set: "tables where it has 2 extensions have a different framing zoom for some shot templates than
tables with 1 or none extension boards; chairs that have quantity of 12 have a different shot framing than 6". The
photographer finds the right distance to the wall and focal length once; the templates then adjust to the furniture
type (as today) **and its properties**. "This system should not become tedious to set up: the per item property rule
is a narrow one, but if the item doesn't match that narrow one it falls into the wide set-up of the item type
template." The same way of choosing by item properties will be reused later (the wireless measurement recording,
10I), so it is a **shared mechanism**, not a template-only feature.

**Owner answers (2026-11-29):** a rule may change framing **and which shots** there are; when two rules match, the
**narrowest wins**; a rule stores **only its differences**; conditions are **equals and number ranges**; the
properties may already be filled on the Mac or from Shopify, or entered when the session is created ("it can be a
mix").

1. **A rule** belongs to one template (one item type). It has a **name** (shown wherever the rule is in use, e.g.
   "2 extensions") and one or more **conditions** on the item's properties (the attributes of the item type, 05/08):
   a choice, yes/no or text property **equals one of** the values given; a number property **equals**, is **at
   least**, **at most**, or **between** two values (inclusive). All conditions of a rule must hold. A property that
   is empty matches no condition. Several values in one condition give "or" ("extensions is 1 or 2"); other "or"s are
   two rules.
2. **What a rule changes, stored as differences only.** Opening a rule shows the type's shots. Per shot the rule can
   **change its framing** (split, shape, zoom, frame position — the §3 presets) or **leave it out**; it can **add
   shots** (example, name, description, presets) and place them in the final order and the shooting order among the
   type's shots. Only these changes are stored: a type shot the rule does not change follows the type's template,
   including later edits to it; a type shot deleted from the template is gone from its rules too.
3. **Which rule applies.** Among the rules whose conditions all hold, the one with the **most conditions** wins; on a
   tie, the one **higher in the template's rule list** (the person orders rules by dragging). No rule matches → the
   type's template exactly as today. Only one rule applies at a time; rules never stack.
4. **When it is chosen.** From the item's current properties when the session is shown and at each placement (§4).
   The properties come from wherever they were filled: the Mac's item form, Shopify, or the session-creation step,
   which shows the properties the type's rules use so the person can fill them there. If a property changes while
   the session is open, the rule is chosen again: **shots not yet taken follow the new rule**; a photo already placed
   keeps its place and framing (§7 "editing a template moves no placed photo" applies to rules too), and a shot the
   new rule leaves out keeps its photo until the person moves it.
5. **Where it shows.** The session's template info (§5) and the phone's Item drawer name the rule in use, or say the
   type's template is in use. The phone and the Mac show the shots of the rule in use (dock, Next, live view crop).
6. **Editing (Settings → Shooting templates).** Under the type's cards a **Rules** list: add a rule, name it, set its
   conditions from the type's properties, then edit its shots on the same cards as the template (a changed or added
   card is marked; a left-out card shows as left out and can be brought back). Rules are ordered by dragging, can be
   deleted (with a confirmation), and every change saves at once (as §3).
   **Built from the description, no design prototype** (owner 2026-11-29: "you can build it yourself, follow the
   simplify style i'm after, simple, easy to use and understand, no pain to make up templates and narrow them with
   the product properties"). **A condition is three pickers in a row: property → condition → value.** The property
   picker lists only the fields of that item type's form (its attribute preset, i.e. the shop metafields the person
   already uses for that type) whose kind can be compared; the condition and value pickers follow the property's
   kind: a choice (or list of choices) → "is any of" with the shop's own options to tick; yes/no → "is yes"/"is no";
   a number, dimension, weight or rating → "is", "at least", "at most", "between" with number fields (the unit shown);
   text → "is any of" with typed values. Other kinds (long text, links, media, dates, colours) are not offered. "+
   condition" adds another row (all must hold). The rule's name is written from its conditions ("Extensions is 2")
   until the person renames it, and the rule reads back as one sentence ("Tables where Extensions is 2").
7. **The shared mechanism.** "Conditions on item properties, narrowest wins, empty matches nothing" is one mechanism
   that knows nothing about templates; templates are its first user and the wireless measurement recording (10I)
   will be the next.

**Non-goals (for now):** rules shared between item types; conditions on anything other than the item's properties
(session, date, camera); several rules applying at once.

**Acceptance.** A10 frame position: a container zoomed 30 % with its crop dragged to the left: the filling photo gets
that crop and the phone's live view shows the same crop; a template from before shows centred crops. A11 a table
template with rule "2 extensions" (extensions equals 2) zooming shot 2 out and adding a top view: a table with 2
extensions gets the rule's shots; a table with 1 or an empty value gets the type's template. A12 two matching rules
("2 extensions"; "2 extensions + round") → the narrower one; equal narrowness → the higher one. A13 a chair rule
"quantity 7–12" applies at 12, not at 6. A14 the type's shot 1 edited after the rule was made: the rule shows the new
shot 1 (it did not change it). A15 extensions set from empty to 2 mid-session: the next shots follow the rule; photos
already placed do not move. A16 the session-creation step shows the extensions field for a table and the rule follows
what is entered.

## 12. Rule sets, all fields, order per set, side-by-side comparison (owner 2026-11-30, changelog D26)

> **Amends §11** rules 1, 2 and 6 (the editor) after the owner's first use of the CR9 editor. §11 rules 3, 4, 5 and 7
> (narrowest wins, when a rule is chosen, where it shows, the shared mechanism) are unchanged.

**What happened (owner's words).** The owner made a rule ("Sets": Armchairs where Quantity is 1–5) and could not find
how to change the template again: the cards look the same whether the template or a rule is being edited, and the
rule list sits far below them. A switch between "template" and each rule "will turn up to be a mess to find that
combination"; "we should treat rules as sets, so i can move through the rule set and that shows what that rule set
modifies from the original shot template; the original shot template ever created is the first rule set, created
empty". "Right now the condition property i can only select very few fields from the product, i need all options we
can see for now; the 'is any of' makes it easy to experiment with the predefined values and made-up values also; we
should always load the option values coming from the field." "The shooting order and the publishing order might also
change given the properties rule set." And: "for some shot templates i want to compare the framing to other shot
templates (coming from other item types) … select any shot template of another item type, then select one of those
shots and place it side by side the shot i want of the shooting template i'm currently editing."

1. **Rule sets.** What §11 calls a rule is shown and named a **set**. Every template has its **Original** set first:
   the type's own shots, with no conditions, always present, never deleted (it is the template of §2–§10). Every
   other set has conditions (§11 rule 1) and stores only what it changes from the Original (§11 rule 2).
2. **Moving through the sets.** At the top of the template, above the cards, a **set bar**: the Original, then every
   set in priority order (the order that decides a tie, §11 rule 3), each showing its name, its condition sentence
   ("Armchairs where Quantity is 1–5") and how many shots it changes; arrows step to the previous/next set and a list
   jumps to any set (so a template with many combinations stays easy to search). The set being edited is always
   visible and highlighted; **+ Set** adds one. The cards below show **that set**: in a set other than the Original
   the cards are framed in a set colour and a line says "Editing set *Sets*: changes apply only to Armchairs where
   Quantity is 1–5 · Original", and each changed, added or left-out shot is marked (Changed / Added / Left out with
   Bring back). The set's conditions, name, priority (drag in the list) and delete are edited in the set bar's open
   set, next to the cards, not far below them.
3. **× says what it does.** On the Original a card's × is **Delete shot** (with a confirmation, as §3); in a set it is
   **Leave out in this set** (no confirmation, Bring back undoes it).
4. **Order per set.** In a set, the person can drag the cards into another **final (publishing) order** and another
   **shooting order** (the same Final order / Shooting order switch as §3). Until dragged, a set follows the
   Original's orders (with its added shots where the person placed them, §11 rule 2); once dragged in a set, that
   set keeps **its own order**, marked "Own order" with **Use the Original's order** to go back. A shot added to the
   Original later goes at the end of a set's own orders. Placement, Next, the Main/publish order and the phone follow
   the order of the set in use (§11 rule 5).
5. **All fields, "is any of" for everything.** The property picker offers **every field of the item type's form**
   (built-in and shop fields), not only some kinds; only photo lists are not offered. Every field offers **is any
   of**: the field's own predefined values (its choices, yes/no) are always loaded as ticks, and the person can also
   **type made-up values** (for experimenting). Numbers, measurements and weights keep is / at least / at most /
   between in addition. A typed number accepts a comma or a dot as the decimal sign ("1,5" = 1.5). If the fields
   cannot be read, the picker says so ("Fields could not be read") instead of being empty.
6. **Side-by-side comparison (editor aid).** On any card, **Compare** opens a picker: choose **any other item type**
   that has a template, then one of its sets (the Original first), then one of its shots (thumbnails). That shot
   appears **beside** the card's own shot, the same size, each with its own crop and presets, so the framing can be
   matched while the zoom and crop of the own shot are adjusted. The comparison is remembered on that card (in that
   set) until removed with ×, and it is only a view: it changes nothing in either template and is not shown in
   sessions or on the phone.
   *Amended 2026-11-30 (owner, after first use; changelog D27):* the two **crop previews** (the small pictures of
   what each shot's crop gives) sit **together, side by side and touching, at the same size**, in one place under the
   two shots, not each under its own shot: "it is hard for me to align things correctly when they are that separate".
   *Amended 2026-12-08 (owner, changelog E13):* the picker also offers **the same item type**: any shot of its
   Original or of one of its sets, except the card's own shot in the set being edited ("i can select a shooting
   template from the same item type, with the same rule to compare the shot"). The item type being edited is listed
   first.

**Non-goals (for now):** comparing with a photo from a real session; comparisons on the phone; editing the compared
template from the comparison.

**Acceptance.** A17 a template with sets: the Original is first in the set bar; stepping to "Sets" frames the cards
and names the set; stepping back shows the Original with no marks. A18 with five sets the list jumps to the fourth.
A19 × on the Original asks and deletes the shot; × in a set leaves it out, Bring back returns it. A20 in a set, drag
shot 4 before shot 2 in the final order and the last shot first in the shooting order: a session matching the set
asks for and publishes in those orders; the Original and other sets are unchanged; "Use the Original's order"
returns. A21 the property picker lists a text field and a built-in field of the type's form; a choice field shows its
options as ticks and accepts a typed value; "1,5" is saved as 1.5. A22 Compare on the Armchairs shot 2 → Dining chair
→ Original → shot 3: both show side by side; quit and reopen: still there; × removes it; the dining-chair template is
unchanged.


## 13. Moving a zoomed crop with the arrow keys (owner 2026-12-01, changelog D28)

Owner: "in the shoot template setting where I edit the shoot templates sometimes I move the frame that I have zoomed in
and I require precision also, so I need the capability of moving the frame with the arrows like I can do on an open
session re-framing something." Decided: on a template card (Original or a set), the zoomed crop moves with the arrow
keys exactly as re-framing a photo in an open session does (the same keys, the same steps, the same limits), on the
card being edited; each move is saved like a drag. Nothing else in the editor changes.

## 14. Greater than, less than, equal to (owner 2026-12-01, changelog D30)

Owner: "on the shooting template I can choose 'is any of' condition which is great, but I also need greater than, less
than, equal to condition when doing that." The owner's Quantity (choices 1–10) and Extension Quantity (choices 1–8)
are shop choice fields whose options are numbers, so the set editor offered only "is any of". Decided: (1) a choice or
text field whose choices (or values) are all numbers is compared **as a number**: it offers **is** (equal to),
**greater than**, **less than**, **at least**, **at most** and **between**, and still **is any of**; (2) number fields
gain **greater than** and **less than** beside the conditions they have; (3) the read-back sentence says it in words
("Tables where Extension Quantity is greater than 2"); (4) a stored condition keeps working unchanged; an item whose
value is not a number (empty, or a made-up text) does not match a number condition. §11 rules (narrowest wins: a
number condition counts as one condition) are unchanged.

## 15. A set's own photos, added and left-out shots; reframing a split photo (owner 2026-12-06, changelog D31)

Owner: "in those rules I can change the framing for the shot, but I can't change the image; I need to be able to
change the image; I should be able to also remove or add extra shots on rules." Decided (amends §11 rule 2, §12 rules
2–3):
1. **A set can change a shot's photo.** On a type shot's card in a set, **Replace photo** gives that shot another
   example photo in that set only; its name and description can be changed there too. The card is marked Changed;
   **Use the Original's photo** brings the Original's back. The Original and other sets keep theirs. Wherever the
   shot's example photo shows for a session using that set (the phone's shot list and guide, the Mac's template
   view), the set's photo shows.
2. **Adding and leaving out shots in a set** (built in CR9/CR10: the Add shot tile after the cards, × "Leave out in
   this set" with Bring back) stay, and are easy to find: the add tile names the set ("Add shot to *Sets*").

Also from the same try-out (a defect, not a new decision): "when I take a picture which shoot template is split it
does the split correctly, but then if I want to correct something on the image, framing or zooming, it doesn't let
me; it shows some warning of invalid split framing; I have to change the style to not split to then split again."
**A photo framed by a template or on the quick picture can always be reframed** like any other photo; a framing whose
shape no longer fits the photo's real size is fitted to it, never refused.

## 16. Units in set conditions; reframing a split photo after the full photo arrives (owner 2026-12-06, changelog D33)

Owner, trying the CR24 build: "the reframing of the split view [is] still there"; "I have created a template for
sideboards where width is bigger than 180 cm it should display other shot template rule but it doesn't (first the rule
should register values in cm also not mm)". Screenshots: the Sideboards set "Height Dimension is less than 700 mm and
Width Dimension is greater than 1800 mm"; the item's values from Shopify are Height 76, Width 190, Depth 42 in
CENTIMETERS. The work Mac's log (orchestrator's reading): two framing saves refused as invalid at 15:15:57–58, seconds
after Capture One's full photo (9504×6336) replaced the camera's preview (2560×1707) of the session's photos; later
saves went through.

Orchestrator's reading of the set: both conditions must hold; the height (76 cm = 760 mm) is not less than 700 mm, so
the Original is correctly in use. Units already convert (190 cm is read as 1900 mm). Told to the owner.

Decided:
1. **A condition's unit is chosen.** A measured field's condition shows its unit as a small picker of the field's
   units (as the item form does); a new condition starts in the unit the field's values use by default (the item
   form's preselected unit), else the field's first unit; changing the unit converts the numbers already typed, so
   the condition keeps its meaning. Existing conditions keep their unit and numbers.
2. **A split (or a fixed shape) is never refused because the photo's frame changed.** A framing made on the photo as
   the person saw it is fitted to the photo as stored (the preview, the full photo, or a full photo of another size);
   the person never has to make the photo Normal and Split again. The refusal reason, the photo and both frames are
   logged when a framing is still refused.

> **Note (2026-12-07, changelog E9).** The Dimension guide (08D §16 item 6) is the second user of the sets: a set can
> add or leave out dimensions, views and lines, and change a view's shot to one of its own shots, stored as
> differences like everything else in a set.

> **Note (2026-12-24, changelog E49).** Set fields that are dimensions are filled on the measuring sequence's Dimensions
> page when the session is created, before the first shot (10I §Dimensions when the session is created). They are
> measured first, and the set is chosen again live after each value, so a dimension-based set is in use from the first
> shot. §11 rule 3 (later changes: shots not yet taken follow, placed photos stay) is unchanged.
