# Phase MTC1_corrections_backend: The measuring drawing comes from your views, counts stick, and the tape is ready at once

## What you can do now
This phase changes what happens behind the screens. You will not see it yet. The Mac and phone screens use it in the
next two phases.
- **Drawings come from your views.** The measuring form now gets its drawings from the views you set up in
  Settings › Views. Each view comes with its example drawing and the lines exactly where you placed them, including
  where a guide set moves a line. The form reads them once, when it opens. Nothing is drawn while you measure, so no
  screen waits 2–3 seconds for a picture. A step whose dimension has no line on any view simply has no drawing.
- **List counts work without a count field.** A list such as Extensions takes its count from:
  - the count field, if it has one;
  - otherwise your "How many?" answer, which is kept for the whole form so the question does not come back when you
    return to that step;
  - otherwise the number of entries already stored.

  The form asks "How many?" only when none of the three exists. Two stored extensions therefore count as measured, so
  "6 of 7" no longer appears with every row filled in.
- **Every step knows whether it is measured.** This goes to both the Mac and the phone, so the screens can mark the
  one that is missing.
- **The tape is ready at once.** Your T1M is ready as soon as it connects. A press right after connecting fills the
  current measurement, and "Tape memory still loading" no longer appears.

## Try it yourself
There is nothing to click yet: the Mac screen arrives in the next phase, and the phone screen in the one after. To see
these rules pass on this Mac, run the measuring tests:
1. Open Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape
   cargo test -p psm-testkit --test suite tape::
   ```
2. The last line should read `test result: ok. 131 passed`.

## Choices made for you
- **The drawings are one read per form.** They are not part of every live update, because they do not change while
  you measure. Say "send the drawings with every update" to change it.
- **The phone gets the original drawing file.** It does not get a smaller copy. The phone keeps the file until the
  drawing changes. Say "make a smaller copy for the phone" if it loads slowly.
- **The app does not save your "How many?" answers.** They last while the form is open. If you close the form and
  reopen it, the stored entries give the count. Say "save the answers" to change it.
- **The view's name stays on each step for now.** This keeps today's screens working until the next two phases
  replace them.
- **Fixed during review.** While the form is asking "How many?" for a list, that list now counts as not measured. It
  is included in "k not measured", and the question no longer starts at 0. Before the fix, the step being asked was
  wrongly counted as measured. Say "count a list being asked as done" if you want the old behaviour.

## Not yet
- The Mac screen (zoom on the line, the not-measured mark, the new drawing) comes in the next phase. The phone screen
  comes in the phase after.
- Until those phases land, the current measuring screens may show no drawing. That is expected between phases.
- A missing or damaged example drawing currently blanks the drawings of every view, not only its own. This is
  recorded for the next phase.

## Needs you
Nothing.
