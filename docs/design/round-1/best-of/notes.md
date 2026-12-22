# The best of what exists: one mended cloth

A change is a patch, so it is drawn as one: every code file is a piece of cloth sized by its changed lines, tests are the stitching, and MUST READ is where the stitching stops and red shows through. The map, the risks, the test result and the AI's marks all share that one picture, so there is one thing to learn.

## What is borrowed, and what was dropped

| From | Kept | Dropped, and why |
|---|---|---|
| [GitHub](https://github.com/orgs/community/discussions/171253) | Size of a change at a glance | Raw line counts: "+1,346 −2,371" can be mostly noise ([diff-breakdown](https://github.com/vinnymeller/github-pr-diff-breakdown)). Here 550 of 927 lines are tests, so tests are thread, not cloth |
| [CodeSee](https://dev.to/thawkin3/7-ways-to-dramatically-reduce-your-time-in-code-review-5cb2) | A map of the touched parts | Arrows between files. The product is reported gone; I found no proof of why |
| [Gource](https://news.ycombinator.com/item?id=21558013) | A change can be nice to look at | Show without use ("more eye-candy to be honest"). Every mark here carries a fact |
| [Stage](https://stagereview.app/) | "Review Focus": two items first | AI words mixed with facts ("cannot be trusted", [thread](https://news.ycombinator.com/item?id=47796818)). Board 1 holds only facts with a proof in STORY.md |
| [Graphite](https://graphite.com/docs/review-pull-requests) | Related changes seen as one stack | The code-first page |
| [GitKraken](https://feedback.gitkraken.com/suggestions/359319/visually-collapseexpand-a-string-of-commits-like-git-squash) | Lanes, on board 3 only | Lanes all day: users ask to fold long ones away |
| [Linear](https://linear.app/now/behind-the-latest-design-refresh) | "Don't compete for attention you haven't earned" | Its look |
| [Codecov](https://docs.codecov.com/docs/coverage-percentages) | Tested means the changed lines | The percentage and the green tick |
| [Figma](https://help.figma.com/hc/en-us/articles/4502073572247-FigJam-for-iPad) | A border while someone else steers; any touch takes over | |
| [Stardew Valley](https://en.wikibooks.org/wiki/Stardew_Valley/Controls) | Date in the corner; a signal only for something new | Its look, quests |

## The four cases, drawn by the same code from real DSpace changes

- **One line** ([#5982](https://github.com/DSpace/dspace-angular/pull/5982)): one piece of cloth. The sentence does the work.
- **900 files:** tried on 1,782 ([#2750](https://github.com/DSpace/dspace-angular/pull/2750)). Folders become the pieces: 48 of them, the smallest 35 px wide, made in 26 ms.
- **One repo, nothing risky** ([#2870](https://github.com/DSpace/dspace-angular/pull/2870), 32 files): no seam, no red band, and the cloth takes the space. It touched no test files, so the cloth is bare and the line would say so.
- "Tested" in the 1,782 test was guessed from test files in the same folder. Real use needs coverage data.

## Hard to build in gpui

- About 6,000 stitches on board 1: draw once, keep as an image, redraw only when the change does. Not tried in gpui.
- Knowing what is tested. Coverage gives lines; "tried by hand" exists only in review comments.
- Frayed edges and weave need paths and a small tiled image. The weave can go; the stitches cannot.
- MUST READ is drawn by the app. The AI only gets a layer above the cloth, so it cannot cover the band.

## Proposals

1. **Two halves, one seam** (board 1). UI and backend are sewn together; if you pulled only one half, the seam hangs open. *Helps:* you see a mismatch before it bites. *Costs:* pairing. The UI description does link the backend change here, but not every team writes that.
2. **A question, ready to send** (board 2). The AI drafts it, you copy it, it never sends itself. *Helps:* the next step is one press. *Costs:* little; it must know who wrote the line.
3. **Mends stay visible** (not drawn; "Nobody has raised these yet" is its first state). Not raised, asked, answered: then the hole is sewn shut in red, with the name. *Helps:* you see what became of a worry. *Costs:* storing each risk, and someone deciding what counts as answered.
