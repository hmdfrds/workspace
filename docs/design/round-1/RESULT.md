# Design round 1: what came out

Eight designers drew the same real change ([STORY.md](../example/STORY.md)) with eight different ideas, three screens each. Two AI readers per design saw only the pictures. Two AI judges compared all of them, one for living with it every day and one for building it. A critic then checked the summary, and its corrections are in here.

All 24 screens are on one private canvas, one row per design: https://claude.ai/artifact/T21j1nQ9rvvcp82fQPhEC5

Firda has not chosen yet. That happens in issue #4.

## Scores

| Design | Readers (of 44) | Living with it (of 10) | Building it (of 10) |
|---|---|---|---|
| [The village](village/notes.md) | 44 | 9 | 3 |
| [The mended cloth](best-of/notes.md) | 42 | 8 | 7 |
| [The green journal](journal/notes.md) | 40 | 6 | 8 |
| [The innkeeper](innkeeper/notes.md) | 41 | 7 | 6 |
| [Before and after](before-after/notes.md) | 42 | 3 | 6 |
| [The comic](panels/notes.md) | 43 | 4 | 4 |
| [The snowy road](road/notes.md) | 42 | 5 | 2 |
| [One line](one-line/notes.md) | 37 | 2 | 5 |

The readers' numbers from 40 to 44 mean nothing against each other: two AI readers per design is too few. Only "One line" fell behind. The grades are two opinions, not measurements.

## What we learned

- With the full screens, all 16 readers understood both risks and what to do next. What separates the designs is how they feel and whether they can be built.
- **Put the name to ask on the first screen.** The six readers who saw "Ask FrancescoMolinaro" there knew the next step at a glance. Of the other ten, none got full marks.
- **MUST READ has to be drawn by the app on every screen.** Four of the eight lost it once the AI started talking.
- "Off by default" has to travel with its risk. No design repeats it on the "why?" screen.
- If a thing on the picture means something, label it. If not, leave it out. Readers puzzled over moths, carts and stitches.
- None of the 24 screens shows an ordinary day: nothing red, a second pull while the first risk is open, or five changes after a day off. That is the main question for round 2.

## Recommendation

**Take the village as the place, and put parts of the others in it.**

- Only the village can also be the picture of the whole codebase (#25) and show where teammates work (#28), because the same house stays in the same spot. The cloth is drawn anew for every change.
- From the innkeeper: one short line at the bottom, with a label that says who is talking.
- From the cloth and the journal: one MUST READ band that never leaves, instead of two signs over the map.
- From before and after: the window cut in half, when a risk is opened.

The agents' own summary picked the cloth, as a compromise. Neither judge would start from it: the living judge starts from the village and keeps the cloth as the fallback, the building judge starts from the journal.

**Not proven:** the houses were placed by hand. Before round 2 builds on it, code has to place the parts of both DSpace repos, then add one and remove one. No other house may move, and it must still look like a village. If that fails, the cloth is the base.

## Proposed features

Firda says yes, later or no in #4. The version is where it would fit.

| Feature | Advice | Version |
|---|---|---|
| Only Firda can settle a MUST READ. It goes from open, to asked, to settled, and comes back if that code changes | yes | v0.1 |
| MUST READ is big when new, and one line once that risk was opened. It never leaves by itself | yes | v0.1 |
| "Tested, but not this": by hand, by automatic tests, by nobody. Matching tests to a risk needs the AI | yes | v0.1, matching in v0.2 |
| Both halves in one picture, UI and backend (#27) | yes, planned | v0.1 |
| Teammates' unmerged work, with their name (#28). Needs a map that stays put | yes, planned | v0.1 |
| One short line at a time, about 25 words, enforced by the app | yes | v0.2 |
| A drafted question for the right teammate. Firda copies and sends it | yes | v0.2 |
| A "Left out" line that says what the short version hides | yes | v0.2 |
| Click a thing to ask about it, and later draw a circle around it (#36) | click yes, circle later | v0.2 |
| See what became of a risk, with name and date | later | v0.3 |
| Start an AI that writes the missing test | later | v0.6 |
| Teammates' replies update a risk by themselves | later | not planned |
| Copy the question together with the picture. A picture can carry private code | later | not planned |
| Walk back through a change day by day | no | none |

## Open question

May an AI read every pull by itself? The vision says it explains only when asked. But the big sentence and both risks in these pictures were found by reading the code, so without an AI the first screen would only have the parts, the names and the number of tests.

## How it was made and checked

- The brief is [BRIEF.md](BRIEF.md), the run is `.claude/workflows/design-round-1.js` (29 agents, 28 minutes), and the canvas is built from [canvas-plan.json](canvas-plan.json) by `tools/design/canvas.mjs`.
- `tools/design/look.mjs` was run again on all 24 screens afterwards: no broken rules, small text, low contrast, cut-off text or overlaps reported. 20 pictures are identical to the judged ones, and 4 differ by an invisible amount (PSNR above 100 dB). Where text sits on a drawing, the tool can't measure contrast and says "unknown".
- Not checked: movement, anything in gpui, and the quotes against GitHub after the drawing.
- `/items/étude` on "Before and after" is a made-up example address, and "I'll ask Adam" is a made-up note.
