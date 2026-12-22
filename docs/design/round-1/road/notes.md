# The road

A change is a walk over days: two roads for two repos, joined today, and you stand where they meet. Behind you is trodden and tested, ahead is snow nobody has stepped on, and that is where MUST READ stands. Asking "why?" means turning round and looking back.

## What each thing is drawn from

| Drawn | Data behind it |
|---|---|
| A road, left to right, ending at today | One repo's change, by date |
| A pile of stones, one stone per file | A part touched, standing on the day it was first touched (13 April: UI commit `f369ead`, 17 April: `4e9b2a6`, 10 April: backend `67be37f`) |
| Boot prints | A person tried it by hand (T1) |
| Snow stakes | New automatic tests, one each: 13 and 12 |
| A crack in fresh snow, no prints, no stakes | A concern no test covers (T2) |
| A barrier across a side road | It only matters if something is switched on (R2) |
| On the ground / in the air | What people did and wrote / what the AI says. The AI's drawing is a kite, tied by a string to the spot it is about |
| Neat pegged string and flags / a rough thick stroke tagged "you" | The AI's mark / your mark |

## The four cases

I fed made-up data for these into the same drawing code as board 1 and looked at the pictures. That covers board 1 only.

- **One line:** one road, one stone, a lot of quiet snow. "Not tested" shows as a road without prints.
- **900 files:** one stone stands for more files (I used about 45), the number is written, and small parts share one pile ("9 other parts 86"). At most five piles a road.
- **One repo:** one road. Nothing joins, nothing looks missing.
- **Nothing risky:** no red sign at all. The road just goes on to the hills.

## Hard to build in gpui

- Roads, stones, prints, cracks and the string are filled or dashed paths, which gpui 0.3.0 has (`path_builder.rs:137`, `:149`, `window.rs:5605`). The landscape can be one finished SVG shown as an image (`img.rs:227`). Read in the source, not built.
- **Placing the labels** is the real work: names must not land on a road or on each other. Board 1 was placed by hand. It needs fixed slots.
- Boards 2 and 3 are harder. Board 2 fits a concern that has causes, one shared result and outcomes. A concern of another shape needs another drawing, and someone has to write those templates.
- Dates of reviews and hand tests come from GitHub, not from git. Without a pull request there are no prints, and the board must say "no record", not "not tested".

## Proposals

1. **Tests as footprints** (board 1). You see where nobody has walked, instead of reading a "tested" tick that misleads. Cost: "tried by hand" has to be read out of review comments, so an AI can get it wrong. Each print needs a link to the comment.
2. **The sign stays until you take it down** (board 2, top). No AI can close a MUST READ. Once you take it down, it becomes a dated stone behind you. Cost: a little stored state per concern, and signs pile up if you never answer.
3. **Walk the road yourself** (board 3, "Take over"). Drag along the road to any day and see the change as it was then. Cost: the biggest of the three. It needs every commit of the pull request and its comments saved by date.

## Movement

After a pull the prints walk in once. The kite sways only while the AI talks. Both are off with reduced motion, and every board is complete standing still.
