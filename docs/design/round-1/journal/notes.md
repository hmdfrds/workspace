# The quest journal

A journal of dyed cloth: every change is one page, with what was asked, what is done, what is only half done, and the parts touched sewn on as patches. One yellow band is strapped round the book, and it stays on every board until you have read what it says.

**Remember one thing:** the band. **Thread carries meaning, not only colour:** full tick is done, half-sewn tick is half done, empty ring is yours to do. Sewn white label: a person's own words, nothing else. Loose pink tacking: the AI. White chalk: you. Yellow belongs to MUST READ only. No quest words are on screen, so the words also fit a formal theme.

**Drawn from data:** patch size is file count, dye is the repo, yellow hems are the parts with a risk, each moth is a bug report, each upright stitch is a new test, each empty yellow ring is a MUST READ item without one. The five "Requests" files are "all new on 17 April" because they first appear in commit `4e9b2a6` (`gh api repos/DSpace/dspace-angular/commits/4e9b2a6…`).

## The four awkward days

Checked by running the same drawing code on made-up counts (pictures in the scratch folder, not kept here).

- **One line:** one small patch, one tick, a lot of empty cloth.
- **900 files:** the first try failed, because names spilled out of thin patches. Now the smallest parts fold together until every name fits ("10 smaller"). Above about 40 new tests, one stitch has to stand for several. That part is not drawn.
- **One repo:** one dye, no gap. Works as it is.
- **Nothing risky:** no band, no yellow hems, and the lower row moves up. Three risks or more would need a taller band. Not drawn.

## Hard to build with gpui 0.3.0

- **Easy:** stitches are dashed paths (`path_builder.rs:149`, `dash_array`). The cloth can be baked once as an image.
- **Text cannot tilt or curve** (`window.rs:5728`, glyphs always get `TransformationMatrix::unit()`). So only the patches are crooked, never the words.
- **Chalk** is an SVG filter here. A live stroke would need a rough brush image stamped along the path.
- **Not measured:** the cost of drawing this many dashes in every frame.

## Proposals

1. **The band waits for you** (boards 1 to 3). "I've read it" takes one item off the band, and nothing else does, least of all an AI. *Helps:* a risk cannot scroll away. *Costs:* remembering read or unread per item, and putting it back when that code changes.
2. **A guess asks for its answer** (board 3). "Ask" drafts a question to the one person who knows, and sends nothing until you do. Their reply replaces the guess, on a sewn label. *Costs:* matching a reply to a guess.
3. **Your chalk steers the AI** (board 3). Circle something and the AI stops, then answers about that. *Costs:* everything drawn must know what it stands for.

## Doubts

The band is a quarter of board 1, which may be tiring until you have read it. Both "Open" buttons lead to the first item, because the round has one board for it.
