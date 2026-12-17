# Phase UCp_writer_voice: the publisher writes in your shop's voice and uses the values you trust

## What you can do now
A research value in a field you marked **Doesn't need my approval** (country, years, wood…) is now a fact the publisher may write, at any confidence, just like a value you accepted; the check no longer flags it. An unsure value in a field you still check stays out, as before, and a value you cleared stays out even in a trusted field. When a value the texts left out becomes a fact (you accept it, or switch on its trust), AI review says "New facts since the texts were written · Write texts"; nothing is rewritten by itself, and switching the trust off again hides the line. The publisher's instruction was written again from scratch, in English and Swedish, around your own shop texts: where and when the piece was made first, then the wood, its colours and the shapes that give it character, the restoration "by our team", and one sentence on what it is good for, also for a single piece; warm and precise, never hype, with every rule that kept the texts safe still in place. Words such as "gorgeous", "perfect", "amazing" or "most beautiful" (and "underbar", "perfekt", "vackraste") are now caught by the check. If you never edited the instruction you get the new one at once; if you edited it, Settings › Writer offers "A new shipped instruction is available · Use it · Keep mine".

## Try it yourself
1. Start the app (an OpenAI key is needed to write texts):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Settings › Research: switch **Doesn't need my approval** on for Country, Years and Wood.
3. Open T1-171226 (the teak dining table of 17 December; Sd2-171226 and Chd1-171226 too). AI review says "New facts since the texts were written · Write texts". Press **Write texts**.
4. The new description opens "Made in Denmark during the 1960-1970s.", names the teak and a colour, and ends with one sentence on what the table is good for. It does not say "stunning", "gorgeous" or "perfect", and the marks are in the condition report only.
5. Switch the trust for Years off again: the "New facts" line goes away without reopening the item.
6. Write texts for items made from your four shop texts' facts (the stool, the bookshelf, the Santos rosewood table and the Mogensen table) and compare them with what you wrote.
7. Settings › Writer › **Preview what is sent**: the instruction starts "You write product texts …" and says "The shop's own texts in the examples below are the voice to follow".
8. Only if you have an edited instruction of your own: Settings › Writer shows "A new shipped instruction is available · Use it · Keep mine". **Use it** puts the new one in place and keeps yours under Earlier versions; **Keep mine** keeps yours and hides the line.

## Choices made for you
- A research value you trust is a fact for the publisher even while it is listed for review as a conflict with a shop value; the conflict still waits for you. Say so if a conflict should keep the value out of the texts.
- "New facts since the texts were written" appears for a value the texts left out while it was there; a value you type later into an empty field does not show it (Write texts as usual). Say so if typed values should show it too.
- When both your notes changed and new facts arrived, both lines show, each with Write texts.
- The offer of the new instruction has Keep mine beside Use it; Use it is Reset to default (your text kept among the earlier versions), Keep mine hides the line until the shipped instruction changes again.
- The offer line sits just under "Instruction (English)", Use it as an outlined button and Keep mine as a quiet one, both greyed out while another instruction action runs. Say so if you want it elsewhere.
- The offer stays on this Mac: it never goes into an exported writer settings file. Say so if an exported file should carry it.
- If you ever stored an instruction of your own for a language other than English or Swedish, that one is offered the new instruction too.
- The publisher may take the colours (such as the upholstery's) from what research saw in the photos; construction detail stays out.
- How much a table's leaves add may be said in the description; other measurements stay out unless they are what makes the piece distinctive.
- The check bans these superlatives: gorgeous, perfect, perfectly, amazing, breathtaking, spectacular, magnificent, superb, flawless, finest, masterpiece, "most beautiful", and in Swedish underbar, underbart, magnifik, perfekt, perfekta, makalös, vackraste (stunning, iconic, timeless, must-have and the rest were banned already). Say which word to allow again if one gets in the way.
- The three style examples stay exactly as they were (your stool, bookshelf and rosewood table); your fourth text is shortened in the notes we have, so it is used in the try-out only.

## Not yet
- Whether the texts now read like yours can only be judged by you, with real items and your OpenAI key (steps 3–6).
- Whether the publisher's check should stop treating "…, adding 52 cm" or "…, bringing out the grain" as AI-sounding (your Santos rosewood text uses both) is still your open question from 16 December; until you answer, such a sentence costs one rewrite, and the new voice invites them.
- The phone: these writer changes are on the Mac only.

## Needs you
Nothing.
