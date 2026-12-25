# The whole app: every wish and its place

Written 2026-12-24, after the check that found only 1 of 16 wishes properly placed in the drawings before. **Status: the look was refused by
Firda the same day ("i hate it", "i hate everything in that design", "slop").** Do not draw on from `drawings/whole/`.
The list of wishes stays valid; their places have to be found again.

**Rule:** no screen is shown to Firda before every line of this table has a place that can be pointed at in a drawing.

## The idea in one sentence

One window with a menu on the left (Map, Tasks, Wiki, Notes), the content in the middle and one chat that is always on
the right. The map is a board of cards: one card for each part of the software, with its name and what it is for.

## Every wish and where it is

| | Wish (date Firda said it) | Place | Drawing |
|---|---|---|---|
| 1 | The code from above, zoom in (12-22, 12-23) | Map: a board of cards; zooming into a card shows its files and then its code | 1 (the zoomed view is not drawn yet) |
| 2 | What changed and why (12-22) | Small window on a changed card: what, why, more on request | 1 |
| 3 | MUST READ, only when there is one (12-22) | Red part of that card; without one the card has no such part | 1 |
| 4 | Compare branches and commits (12-22) | Two buttons above the map: "Changes since..." and "Compare" | 1 |
| 5 | What teammates changed (12-22) | People above the map, or ask in the chat; the changed cards light up | 1 |
| 6 | The AI lights up the map while it explains (12-22) | Numbers in the chat's answer are the same numbers on the map | 1 |
| 7 | Draw and write on the map (12-22, "maybe") | Pen and note tool on the map | 1 |
| 8 | One chat, always the same (12-23) | Right side of every place | 1 |
| 9 | What the AI and its helpers are doing (12-23) | "Working now" at the top of the chat, with the part each one works on | 1 |
| 10 | Tasks with text and pictures (12-22) | Tasks | not drawn yet |
| 11 | Daily note, new page every day; the AI reads it only when asked and makes tasks (12-22) | Notes | not drawn yet |
| 12 | Wiki with its own order (12-23) | Wiki: a tree of pages, also opened from a card on the map | not drawn yet |
| 13 | Tags across everything (12-22) | In the menu; the same tags on tasks, pages, notes and cards | 1 |
| 14 | Themes (12-22) | Settings, one choice: light, dark, more later | only the button, 1 |
| 15 | The AI can use the app itself (12-22) | No screen: a command line program, later also MCP (tavern#56) | none |
| 16 | Plugins, Jira, Bitbucket, Jenkins, Kubernetes (12-22, "in future") | Later; Settings gets a page for them then | none |
| + | Search (proposed here) | First line of the menu | 1 |
| + | A second AI checks the first (proposed; tavern#62) | One line on the card | 1 |

## Why this shape

- **Four places on the left, content in the middle, chat on the right** is the layout of the tools people already work in
  all day (editors, chat and issue programs). It has to be learned by nobody. A new shape would have to earn that cost.
- **The chat never moves or closes.** Firda asked for one chat forever; a chat that is a page would be left whenever
  somebody looks at something else, and could not point at it.
- **Changes are not a place.** A change is always somewhere (a card) and at some time ("Changes since..."). A fifth place
  with a list of changes would be the list of words that was refused.
- **Colour means one thing.** Blue: changed in the chosen time. Red: must be read. Everything else is grey or black.
- **Words under the icons.** An icon alone has to be guessed.

## Design system

Firda, 2026-12-24: "what kind of design system you follow to get this shit". Until then: none. Now the one of the toolkit
the app is built with, gpui-kit 1.1.0, "UI design based on shadcn/ui" (its README.md:287). Own colours, distances and
corners are not allowed.

| What | Value | Where it comes from |
|---|---|---|
| Colours | neutral greys, blue-600, red-600 | `crates/component/src/theme/default-theme.json` |
| Distances | 4, 8, 12, 16, 24, 32 px | `website/docs/design-guides.md:215-221` |
| Rows in the menu | 28 px | `crates/component/src/sidebar/menu.rs:839` |
| Buttons | 24 and 32 px high | `website/docs/design-guides.md:376` |
| Icons | the set it ships | `crates/assets/assets/icons` |

Drawn at 1536 by 960, a 1920 by 1200 laptop screen at 125 %. That Firda's laptop is set so is a guess.

**Thrown out the same day:** boxes sized by lines of code. Nobody asked for the size of code, and no software Firda
uses looks like that ("when in the fcking software you see ui/ux like this").

## Not known yet

- Whether the map runs without stutter with a real program (tavern#63, paused; it was written for the boxes and has to be asked again for cards).
- Whether anybody understands it at first sight. Only a person can say that.
- How the wiki stays true when the code changes; the test of tavern#62 is about changes, not about pages.
