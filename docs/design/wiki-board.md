# The board: the diagram of the wiki

A diagram that shows the real thing (a screenshot, the code, the table of the database), and that an AI changes by writing one line. Asked for: "something that ai agents can modify really really easy. like fast and easy to use. and the diagram and visual is really really helpful".

The board itself, its reader, its layout and how it is drawn, is a project of its own: [glideboard](https://github.com/hmdfrds/glideboard), packages `board` and `boardview`, named by commit in our `package.blood` files. A fault of the board goes to its issues. Here stands what Workspace does with it.

```
name.board  ->  read, place, draw (glideboard)  ->  page, chat, small window, large view
     ^                                                          |
     +-------  one line changed (app/boards.blood)  <-----  click, pull, name
```

- **The text is the only truth.** There is no second file with places. What the window changes is one line in the text, so git shows it as one line. Beside words that end with a `\` it can be one more, an empty one or a space, for D2 joins such a line with the next ([glideboard#219](https://github.com/hmdfrds/glideboard/issues/219)), and "Tidy up" keeps an empty line there.
- **The notation is D2** (d2lang.com), only the part that the board draws.
- **A page shows it** by a line of its own, `![](name.board)`, like a picture. The board is a file beside the page.
- **Scenes** are the `scenarios` of D2: each says only what is different from the first one. Boxes with the same name glide.
- **It follows the file.** A worker reads the files of the boards in sight four times a second (`app/boards.blood`), and a change glides in.
- **It holds real things:** a picture, code, a table, a note, a sign, or a smaller board. Boxes can be placed by hand, and those lines stay.

## Old and new in one picture

It stands on the page "Changed since you last saw it" ([wiki.md](wiki.md), section 2), small and large.

![A changed board: a gone box is red with a minus, a new one green with a plus](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-changed-board-large.png?raw=true)

- **Both are laid out as one board**, so what is gone has a place of its own and nothing jumps. In a study of such pictures people made fewer errors when they judged how many lines came or went, 0.08 against 0.25, and liked them better than two pictures side by side ("Difference Map Readability for Dynamic Graphs", Archambault, Purchase, Pinaud).
- **A box is the same one as long as its name in the text is the same**, an arrow as long as it joins the same two boxes in the same way. Then its words are compared, line by line in code and tables. So a box that gets another name in the text is one that went and one that came.
- **No difference:** the place of a box, its colour, its sign, its shape and its link. The price: when an AI paints a box red to say "broken" and writes nothing, nobody is told.
- **Red and green mean only gone and new there**, so all boxes lose their own colours, and no light runs along an arrow.
- **A yellow ± on a closed box** says that something in it is another one. A yellow arrow has other words. A click shows the board large.
- **"Put back" is for the whole board**: one file, one old text. One box alone would leave arrows that lead nowhere.
- **It belongs to the pages that show it.** The chat names the page, not the board.

## What comes first

An arrow shows what leads where, and not what comes first. **Only numbers show an order**, as the first thing in the words of each arrow:

```mermaid
flowchart LR
  web[Browser] -->|1. card number| api[Shop]
  api -->|2. asks for the money| bank[Bank]
  api -->|3. mail| person[Customer]
```

- The program draws the number as it stands in the text. It counts nothing by itself.
- **A step that comes in between later gets a letter**, `2a.` between 2 and 3, as a paragraph that comes into a law later does. All other numbers stay, so the board is changed by one line, and "old and new" shows one green arrow.

![Above: the step 2a is one green arrow. Below: the same counted anew, and every later arrow is yellow with two numbers](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/1138-a-step-in-between.png?raw=true)

| Option | Why not |
|---|---|
| count anew | An arrow with other words is a second arrow. So each later one needs two lines, `a -> b: null` and the new one, and `null` takes away every arrow between the two. Told to do so, Claude Haiku drew none of five right, and Claude Sonnet wrote every later arrow anew |
| the program counts | The order would have to be told to it in some other way, and D2 has no word for it |
| **a letter** | chosen. After many changes the numbers look patched. Then somebody draws the board anew |

- One single chain without a fork needs no numbers. It can be read in one way only.
- The AI is told so, because it does not do it by itself: without the sentence 5 of 20 drawings of steps showed their order, with it 18 of 20, and 18 of 20 after a step was added. A step that came into a board of the wiki was one new arrow at the right place in 9 of 10 ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1138-sentences/README.md), #1138).
- `sequence_diagram` is not drawn, so it does not help here.

## A picture in an answer

You ask "what if a cache came in between?", and see it before anything is built.

The AI writes a block of code with the name `board`, the file that it speaks about, and only the lines that it would add there:

````
```board Wiki/login.board
cache: Cache
api -> cache: first
api -> cards: null
```
````

```mermaid
flowchart LR
  A[lines in the answer] --> J[file as it is now + lines]
  F[login.board on the disk] --> J
  F --> B[old and new in one picture]
  J --> B
  B --> C[small in the chat] -->|click| L[large in the middle]
```

![What would come is green, what would go is red](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/2026-12-26-answer-with-a-board.png?raw=true)

![In the chat, beside the page](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/2026-12-26-answer-with-a-board-chat.png?raw=true)

- **The same lines as in the file.** A board is changed by lines at its end, so the AI has nothing new to learn, and a proposal that is accepted is these lines put into the file.
- **Drawn as "Old and new in one picture"**: green comes, red goes. It is held against the file as it is at this moment. When the file changes, the picture follows.
- **The chat is narrow, so a group closes there to a box with its name.** The letters of that name get smaller until it fits, down to 8 points. A name too long even for that is cut.
- **It is no file, and changes none.** Nothing on it can be pulled, painted or asked about. Large it says what it is: `From the chat (AI), compared with Login as it is now`. It never says "proposed" or "built", for on a later day nobody knows that.
- **Without a file behind the name** it is a board of its own, without signs: `From the chat (AI)`.
- **What cannot be shown stays code:** a block that is still being written, one without lines, or one that names no board. A diagram that is not there is named as the reason, and a line that cannot be read has the number that it has in the answer (#367).

| Option | Why not |
|---|---|
| the AI writes a second file, `login-cache.board` | files that nobody removes, and the program would have to know which two belong together |
| the whole new board in the answer | thirty lines for one new box, and what changed in the file since then would look like part of the idea |
| the page that is linked in the same answer is what is compared | a page can show several boards, and an answer can link several pages: the program would guess |
| **the lines, with the name of the file** | chosen |

**How it fits in:** such a block gets an address like every other board, `Wiki/login.board?` and its lines as numbers (`pkg/markdown/drawn.blood`). Windows allows no `?` in the name of a file, so it can never be mistaken for one. Everything that shows boards by their address (chat, page, small window, large view) shows it without a second way. The address holds the lines, so there is nothing beside it that could get out of step.

**What breaks it:** a file that changes between answer and click; a block without its end; a name with `..` that leaves the folder; letters of several bytes; the page that shows the board not being on the screen. Each has a test.

## A line that cannot be read

An AI writes the file, so a wrong line has to be seen by the person and be easy to name.

- **Over the board stand the line, its words and the reason:** `Line 14  api.cards.left: a bit  "left" needs a number`. On a page three of them, large eight, and then "and 4 more". They have a place of their own, so the board is not covered. The rest is drawn.
- **What is said:** a `{` or `}` without the other one, a name that is missing, an arrow with one side, a block without its end, a place that is no number, a shape that D2 does not have, and `sequence_diagram`, which is not drawn here.
- **What is not said:** a word that D2 knows and the board does not draw, like `tooltip`. It is no mistake.

## A board inside of a box

`cards: Cards { link: parts/cards.board }`.

![The board in the box "Cards", and what a zoom leads to](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/2026-12-26-board-in-a-box.png?raw=true)

| Option | Why, why not |
|---|---|
| `layers` of D2: all boards in one file | the text grows with each of them, and an AI that corrects one has to read all. The same part cannot stand on two pages |
| a word of our own | D2 would refuse the file |
| **`link`, as D2 has it, to a file of its own** | taken. Reading, watching, writing and the history of a file work as they are, and the same board can stand in a page by itself too |

- **The box shows the board small**, one deep: a board in that one is only a box with its name. So two boards that show each other come to an end.
- **Three ways in:** two clicks, "Zoom in" above, or the wheel until the box fills the room. "Back" and Esc lead one board out, and from the outermost one to the page. What is changed in there goes into its own file.
- **A box can lead to a page too** (`link: ../login.md`): the button says "Open the page".
- **At most 24 boards of a page are read** [choice], for each file is looked at four times a second.
- *Limits:* screenshots in the inner board are seen when one is in it, not from outside; nothing glides from the box to the room.

```mermaid
stateDiagram-v2
  Page --> Outer: a click on the board
  Outer --> Inner: two clicks, Zoom in, or the wheel
  Inner --> Outer: Back, Esc
  Outer --> Page: Back, Esc
  Inner --> Page: the menu
```

## Less movement

When "Animation effects" is off in the settings of Windows, a card stands at its new place at once, and the lights on arrows stand still in the middle of them. Blood does not ask Windows for it, so `pkg/desktop/calm.blood` does, at every look.

## The options, and why this one

| Option | Why not |
|---|---|
| Mermaid | no pictures, no code, no places by hand. "we don't want something that limited" |
| draw.io, Excalidraw, JSON Canvas | every box carries its place in numbers. An AI that adds a box has to find a free place, and one change touches many lines |
| D2's own program | draws a finished picture: nothing in it can be clicked, pulled or glide in our window |
| **D2's notation, our own drawing** | taken. The price: a renderer of our own to keep, glideboard |

## States

- **A box that is pulled:** still, pulled, let go. Only "let go" writes a line. While it is pulled, the file is not written.
- **The text in the window and on the disk:** the same; changed on the disk (it is read, and glides); changed in the window (the file is read again, the one line is put into the newest text, and that is written). Never is the old whole text written over a newer one: `State.write_board` reads the file, changes the one line and writes. If the file is empty in that moment while the board was not, it writes nothing and says so. When another program writes between this reading and this writing, `files.save` keeps both versions.
- **Which scene a change is for:** all of them (it is written before `scenarios`), unless the box is only in this scene, or the scene already says something else about the same thing. Then it is written into the scene.
- **On a page:** coming, shown, or wrong ("not found"). **Large:** one board in place of its page; Escape lets go of the chosen box first and of the board then; a click in the menu and a file that is gone lead back to the page.

## The tests that would break it

1. The AI adds a line, and the person pulls a box in the same moment: both must be in the file.
2. A line that cannot be read: the rest is still drawn, and the line is named with its reason.
3. Two boards that show each other: drawing ends, and the way back is as long as the way in.

They are in `app/boards_tests.blood`. How fast a large board is drawn is measured in glideboard.

Not built: a page does not show glideboard's own notation, `.glide` (#350).
