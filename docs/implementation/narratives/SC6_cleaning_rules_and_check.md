# Phase SC6_cleaning_rules_and_check: which photos get cleaned, and the "check clean-up" warning at publish

## What you can do now
Clean-up now runs by itself. Every natively developed photo that arrives as a main or unreviewed photo is cleaned in
the background; a photo placed as a condition photo is left exactly as developed, rollers and all. Move a photo to
Condition and its clean-up comes off; move it back and it is clean again at once, without being analysed again. Undo
does the same. Each photo remembers the studio set it was shot in. A change to the studio (a new wide plate, a roller
kind, the outline, the reference white, the Even background switch) redoes only the photos not yet published;
published photos keep exactly the clean-up they were published with. When you change one photo's clean-up yourself
(switch it off, mark a roller, change its evening), that counts as a change to that photo: one undo step, and the next
publish replaces exactly that photo. Photos the app is unsure about are marked "check clean-up" with the reason, and
the publish confirmation names them on its last line ("Check clean-up: <file> (reason; reason)"). Publishing is never
blocked by it.

## Try it yourself
About 2 minutes. The controls come in later phases, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc6_rules::
   ```
   Every line should end in `ok` (22 tests, about a minute). Among them: a main shot cleaned and a condition shot left
   alone, byte for byte; condition and back reusing the saved clean-up; a published photo untouched by later studio
   changes; marking a roller on a published photo replacing just that photo at the next publish; and the publish
   naming a "check clean-up" photo while still going through.
2. To follow one photo's clean-up in the app's log later, search the log for `psm::studio` and the photo's number:
   every step (started, each candidate the finders saw, the method, done, or why it was skipped) is a line there.

## Choices made for you
- **A clean-up that found nothing counts as "off".** Such a photo keeps its plain developed image and is not rendered
  a second time on arrival; the pictures are identical either way. Say so if you want every analysed photo to carry
  its own clean-up result instead.
- **Studio changes reach photos when you save them**, not in a later sweep. Say so if you prefer a periodic sweep.
- **Renaming a studio set redoes nothing.** Say so if a rename should count as a change.
- **The log shows each candidate's colour and shape scores** when that finder found it, and why it was kept or
  rejected (a mark, an unsure piece outline, its position, or its score).
- **A clean-up already worked out for a photo is reused** and is not timed again; only fresh runs count toward the
  clean-up speed figure.
- **Your own action always wins over an automatic redo waiting in line**, so a change you make on a published photo is
  never dropped.
- **A published photo's evening is the one it had at publish**: its own setting, else its set's switch at that time.
- **The "check clean-up" list reaches the screen only as the confirmation's last line for now**; the publish screen
  and the readiness view get their own fields when those screens are built.
- **The wording of the reasons:** "roller near a part of similar colour", "change outside the zone", "no method
  available", "set outline unknown", "piece outline unsure". Say which words you would rather see.

## Not yet
- No switches or marks on screen yet: the per-photo clean-up switch, Mark roller and the studio panel arrive in later
  phases. Until a roller kind exists, nothing is found and nothing changes.
- Calibration changes redoing following photos comes with the calibration phase.
- Whether the "similar colour" warning fires at the right moments on real pieces is your judgement on the first studio
  day.

## Needs you
Nothing.
