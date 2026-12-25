# Trial: the board, the diagram of the wiki (2026-12-25)

`Open the board.cmd` starts it. It draws the text file `try.board`, and follows it: whoever changes the text, by hand or an AI, sees the picture glide there. What is pulled, coloured or named in the window is written back into the same text, one line for each.

| Picture | What it shows |
|---|---|
| `board-0.png`, `board-1.png`, `board-2.png` | the three scenes that are in the one file |
| `board-live.png` | the same board after two lines were added to the text while it ran |
| `board-chosen.png` | a card is chosen: what belongs to it stays strong |
| `board-bright.png` | in the light theme |

The text is [D2](https://d2lang.com), read and drawn by our own code. A box, an arrow and a scene:

```
mail: Mail { style.fill: pink }
api.signin -> mail: a new card
scenarios: { down: Cards is down { db.cards.style.fill: red } }
```

The source is on the branch `trial-board` (`pkg/board`, `boardapp`), commit 59620e5. `board.exe` is not kept by git: `blood build boardapp --release` makes it, with Blood 0.0.21.

## Checked

- 13 of 13 tests of `pkg/board` and `boardapp`.
- The finished program without a window (`--headless-render`): all pictures here, and the text changed on the disk while it ran.

## Not checked, or missing

- A real mouse: pulling, zooming and choosing are only tested with made-up events.
- Large boards. This one has 9 boxes and 6 arrows.
- When the window and an AI write the file in the same quarter of a second, the window wins and the other change is lost.
- An icon with a name that is not known shows a dot.
- It is a window of its own, not yet a part of a wiki page.

## In the program (2026-12-25)

| Picture | What it shows |
|---|---|
| `on-a-page.png` | a made-up page of the wiki (`page/`) with the same board, drawn by the program without a window |
| `large.png` | the board after a click. Drawn with one temporary line in `app/main.blood` that opened it; that line is not in the program |

It is in `main` since #206. Two faults of the list above are gone there: a change of an AI is not lost any more, and an unknown icon draws nothing. A large board (100 boxes, 200 arrows) took 163 ms for one picture and takes 5.6 ms now (release build, without a window and without real letters).
