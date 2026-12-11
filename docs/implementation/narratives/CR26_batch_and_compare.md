# Phase CR26_batch_and_compare: research and texts again for many sessions at once, and Compare within the same item type

## What you can do now
In the sessions list you can now tick every session that is not published yet, including ones still in progress. "Review & publish N" on the dark bar counts only the ticked sessions that are ready (or failed) to publish, and opens them in the order you ticked them. A white ⋯ on the same bar offers **Research again (n)** and **Write texts again (n)** for everything ticked. Each session is queued or skipped by exactly the same rules as pressing the button on that one session. A short message then says how many were queued and how many were skipped, for example "Research again: 4 queued · 2 skipped". Your selection stays ticked afterwards. In Settings → Shooting templates, Compare on a card now also offers the other shots of the same item type (its Original and its other sets). The type you are editing is listed first, and the card's own shot is left out.

## Try it yourself
On the work Mac (Shopify connected, the model key set). Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Tick several sessions.** In the sessions list, tick several sessions whose research stopped (5–7 Dec, when the search ran out of credit). In-progress sessions can be ticked now. The dark bar shows "Review & publish N", counting only the ready ones.
2. **Research again for all of them.** Press the white ⋯ on the bar, then **Research again (n)**. The message says how many were queued and how many skipped. A session that is already researching, or has no photos, is skipped. Their research pills show "Queued", then run one by one.
3. **Texts again.** When some have finished, tick them, press ⋯ → **Write texts again (n)**. The message says how many were queued. A session whose research has not finished is skipped.
4. **Publish order.** Tick two ready sessions, the lower one first, and press Review & publish. The confirmation lists them in the order you ticked them.
5. **Compare within the type.** Settings → Shooting templates → Sideboards. On a card press Compare: Sideboards is listed first. Pick a shot from another Sideboards set, or one of the Original's other shots. It shows beside the card, as comparisons with other types did.

## Choices made for you
- **Publish order (changed in the fix round).** The first build opened Review & publish with the sessions in list order. It now uses the order you ticked them, as the book says. The same sessions are published either way.
- **A session that no longer exists** in a batch is skipped as "no item", the same as the Unassigned session.
- **"Has photos"** counts photos still waiting for their preview, so a session whose photos are still arriving is not skipped for having none. To change this, say "skip sessions whose previews are not ready yet".
- **A session asked for twice** in one batch counts once.
- **The item type you are editing** has no extra mark in the Compare list; being first is the only sign. To change this, say "mark my own type in the Compare list".

## Not yet
- Nothing in the ⋯ menu publishes; publishing stays behind Review & publish.
- No batch for other actions (archive, delete, labels).
- A failed research run still never restarts on its own; only your click queues it.
- Comparing with a photo from a real session, or Compare on the phone.
- Small things noted for later; none leaves anything wrong for you:
  - One test does not yet check that a batch Research again queues exactly one run per session (the code does queue one).
  - One photo-cutout test fails on this Mac because macOS cannot load its built-in model; it has nothing to do with this phase.
  - The build record called a failing test "old" without checking. The prompt that starts a build should ask for that check.

## Needs you
Nothing.
