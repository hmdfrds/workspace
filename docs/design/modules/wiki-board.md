# The board: the diagram of the wiki

Decided on 2026-12-25 after a trial (`../trials/wiki-board`): "i think it look good". Part 1 of #94. The trial is the branch `trial-board`, commit 59620e5; the part of the program is in `main` since #206 (`pkg/board`, `pkg/boardview`, `app/boards.blood`).

## What it is for

A diagram that shows the real thing (a screenshot, the code, the table of the database), and that an AI changes by writing one line. Asked for: "something that ai agents can modify really really easy. like fast and easy to use. and the diagram and visual is really really helpful".

## The solution

```
name.board  ->  read  ->  Board (scenes, boxes, arrows)  ->  place  ->  areas  ->  route  ->  curves  ->  draw
     ^                                                                                                  |
     +------------------------------  write: one line changed  <-----------------  click, pull, name ---+
```

| Part | Job | Knows nothing of |
|---|---|---|
| `pkg/board/read.blood` | the text into scenes, boxes and arrows | the disk, the window |
| `pkg/board/place.blood` | columns and rows; a place set by hand wins | colours, letters: it is given sizes |
| `pkg/board/route.blood` | the curve of each arrow, and where its words stand | |
| `pkg/board/write.blood` | changes one line of the text, takes hand places out again | |
| `pkg/board/compare.blood` | two texts of one board as one board: what stands in both, what is gone, what is new | who changed it, the colours |
| `pkg/boardview` | paints, glides, answers to the mouse; small on a page and large; gives out what a hand changed as edits (`board.Edit`) | the wiki, the disk |
| `pkg/editor/album.blood` | which boards and pictures a page shows, and how large | the disk |
| `app/boards.blood` | reads the files four times a second, and puts edits into them | how a board looks |

- **The text is the only truth.** There is no second file with places. What the window changes is one line in the text, so git shows it as one line.
- **The notation is D2** (d2lang.com), read by our own reader: only the part that the board draws. AIs know it from public projects [guess, not measured].
- **A page shows it** by a line of its own, `![](name.board)`, like a picture. The board is a file beside the page.
- **Scenes** are the `scenarios` of D2: each says only what is different from the first one. Boxes with the same name glide.
- **It follows the file.** A change on the disk is read and glides in.

## Old and new in one picture

Built on 2026-12-26 (#94). It stands on the page "Changed since you last saw it" (wiki.md, section 2), small and large.

![A changed board: a gone box is red with a minus, a new one green with a plus](../pictures/wiki-changed-board-large.png)

- **Both are laid out as one board**, so what is gone has a place of its own and nothing jumps. The other way was the old picture beside the new one: refused, the reason is in wiki.md, section 4, "The difference".
- **A box is the same one as long as its name in the text is the same**, an arrow as long as it joins the same two boxes in the same way. Then its words are compared, line by line in code and tables. So a box that gets another name in the text is one that went and one that came.
- **No difference:** the place of a box, its colour, its sign, its shape and its link. The price: when an AI paints a box red to say "broken" and writes nothing, nobody is told.
- **Red and green mean only gone and new there**, so all boxes lose their own colours, and no light runs along an arrow.
- **A yellow ± on a closed box** says that something in it is another one. A yellow arrow has other words. A click shows the board large.
- **"Put back" is for the whole board**: one file, one old text. One box alone would leave arrows that lead nowhere.
- **It belongs to the pages that show it.** The chat names the page, not the board.

## The options, and why this one

| Option | Why not |
|---|---|
| Mermaid | no pictures, no code, no places by hand. "we don't want something that limited" |
| draw.io, Excalidraw, JSON Canvas | every box carries its place in numbers. An AI that adds a box has to find a free place, and one change touches many lines |
| D2's own program | draws a finished picture: nothing in it can be clicked, pulled or glide in our window |
| **D2's notation, our own drawing** | taken. The price: about 1,400 lines of our own to keep, trial window included |

## States

- **A box that is pulled:** still, pulled, let go. Only "let go" writes a line. While it is pulled, the file is not written.
- **The text in the window and on the disk:** the same; changed on the disk (it is read, and glides); changed in the window (the file is read again, the one line is put into the newest text, and that is written). Not allowed: writing the old whole text over a newer one. The trial did that. Now `State.write_board` reads the file, changes the one line and writes; if the file is empty in that moment while the board was not, it writes nothing and says so. What is left: another program that writes between this reading and this writing, less than a turn of the program apart. `files.save` compares once more and keeps both versions then.
- **Which scene a change is for:** all of them (it is written before `scenarios`), unless the box is only in this scene, or the scene already says something else about the same thing. Then it is written into the scene.
- **On a page:** coming, shown, or wrong ("not found"). With every look from each to the others. **Large:** one board in place of its page; Escape lets go of the chosen box first and of the board then; a click in the menu and a file that is gone lead back to the page.

## The tests that would break it

1. The AI adds a line, and the person pulls a box in the same moment: both must be in the file.
2. A box in a page of 100 boxes and 200 arrows: drawing must stay below the time of one picture. Measured on 2026-12-25 (release build, without a window and without real letters): 163 ms as in the trial, 5.6 ms after `near_dots` in `pkg/board/route.blood`.
3. A line that cannot be read: the rest is still drawn, and the line is named with its reason.

## Not in the first version

A board inside of a box; other shapes of D2; numbers and infographics. The repository of its own: `diagram-repo.md`.
