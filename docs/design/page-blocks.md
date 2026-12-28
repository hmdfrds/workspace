# Blocks: how everything on a page is put together

Firda, 2026-12-25: "this is why i think we need some kind of framework, architecture, design pattern, so it's not squigly and we can just reuse like stuff."
Built on 2026-12-25 (#211), the small window on 2026-12-26 (#220); where the code is another than planned here, the section "What became different" says why. Lines are of commit c605ef3, before it.

## What was wrong

- **One new thing touches everything.** The table (#174) had to be named in four files: `pkg/markdown/page.blood` (the list of kinds), `pkg/editor/sheet.blood` (nine places), `pkg/editor/editor.blood:276` and `:306`, `pkg/chat/said.blood:261`.
- **The chat draws with a loop of its own** (`pkg/chat/said.blood:240`), beside the one of the page (`pkg/editor/editor.blood`, `row`). What one learns, the other does not: the chat lays out its text without the pictures (`said.blood:96`), so a picture in an answer stands there as raw text.
- The small window, the history and "Login changed" would be the third, fourth and fifth copy.

## The pattern

Three layers. Each knows only the one below it.

```
 WHERE it is shown    page     chat     small window     history     large view
                        \        \           |             /           /
 ONE way to show        show(text, width)  ->  blocks below each other
                                             |
 WHAT can be shown    words   table   code   picture   board   proof   difference   ...
```

**A block** is a piece of the text that is drawn as one thing. Every kind of block answers the same four questions, and nothing else is asked of it:

| Question | Table, for example |
|---|---|
| `find`: does one begin at this line, and where does it end? | a line with `|` and one with `---` below |
| `lay`: how high is it at this width? | columns, broken words |
| `draw`: paint it here | lines, words |
| `on`: what does a click or a key do? | a link opens |

And one rule for all: **the text is the truth.** With the caret in it, a block shows its text; without, it is drawn.

**A place** (page, chat, small window) calls `show` and never asks which kind a block is.

**A shell** exists once too: one small floating window (Esc, a click beside it, stays inside the screen) and one large view. What is in them is a text, shown by `show`.

## What that gives

| Built once | Works at once in |
|---|---|
| the board | page, chat ("explains with a picture"), small window, history |
| the difference (old red, new green) | history, "Login changed", a proof whose words are gone |
| lines of code with colours and numbers | code on a page, proof, difference |
| the small window | proof, more info, a look at a linked page |

A new kind of block is then one new file with its tests and one line in the list.

## In Blood

A closed list, `enum Block`, and one file that asks which kind it is. Not a trait and not a plug-in system: nobody outside adds blocks, and with a closed list the compiler names every kind that was forgotten. The drawn blocks lie in files or packages of their own; `boardview` is the first.

## Who does it this way

CodeMirror 6: a piece of the text is replaced by a widget with a few fixed questions (`toDOM`, `eq`, `estimatedHeight`; `src/decoration.ts:106` to `:135`, version 6.43.15). It is the usual way of editors where text is the truth. So there is no other way of equal weight here to hold a council about.

## What stays as it is

Lines of words keep the editor that is there: caret, selection and breaking of lines are tested and work. Only the things that are drawn as one piece become blocks: table, picture, board first; blocks of code when they get colours.

## The tests that would break it

1. One text with every kind of block goes through every place: each kind is drawn in each place, with the same height at the same width. **Fails today**: a picture in the chat.
2. A search in the code: outside of the one file, nobody asks whether something is a table, a picture or a board. Fails today, see above.
3. A page of 2,000 lines with 50 blocks: a letter typed must not take longer than now. The time now is measured first. Measured in turns, three runs each: 3.88 to 4.47 ms before, 3.88 to 3.95 ms after (`pkg/editor/typing_tests.blood`).

## What became different

- **`find` and `lay` are one answer** (`put_block` in `pkg/editor/blocks.blood`). Finding a table already reads its cells, and laying it needs exactly these. Two questions would read it twice in every picture of the window.
- **`show` has two steps**: `Sheet.of(text, width)` says how high a text is, and `show` draws the part in sight. The chat and Today have to know the height of all texts before they draw the first one.
- **`on` is three small answers**: does this point lie on a block, which letter is under it, what does a second click mean. A click on a link, a box or a board is told by the thing itself, as everywhere in Blood's toolkit.
- **The files of pictures and boards are still told apart where they are read** (`app/pictures.blood`, `app/boards.blood`): a picture is read once by a worker, a board four times in a second. The card of a task also asks, for it has room for one picture. The test names these files as the only exceptions.
- **A click on a picture in the chat opens it large in the middle.** That is new: 304 points are too few to read a picture of a screen. So the large view has two things to show from the first day. On a page a double click still opens the program of the computer.
- **The small floating window came later**, on 2026-12-26 with the footnotes and the proofs (#220): `pkg/aside`. Page, chat and history open the same one. It has two kinds of block of its own making that every place can show: a piece of code with numbers, and the quiet line of a footnote.
- **The chat asks for the 20 newest pictures and boards**; older ones are links. The window holds 256 pictures at most.
- **The fourth kind, the difference, was work in one place**, as promised: one word in `Block`, one arm in five answers, and a file for its lines (`pkg/editor/differences.blood`). It is written like everywhere, as a block of code named `diff`, so an AI can show one in an answer too. Outside of that file one thing had to change: `Sheet.of` now asks for a block also at a line that opens a fence. The view of the history is only a list beside such a text.

- **An answer of the program is a block, too** (`pkg/editor/live.blood`, [pages-by-ai.md](pages-by-ai.md)): one more word in `Block`, and its own text inside is shown by the same `show`.

## The order

1. Measure the time now (test 3). 2. `show` for the page, with table, picture and board as blocks. 3. The chat uses it, and its own loop goes. 4. The small window and the large view as shells. After that the history begins.
