# Blocks: how everything on a page is put together

Firda, 2026-12-25: "this is why i think we need some kind of framework, architecture, design pattern, so it's not squigly and we can just reuse like stuff."
Not built yet. It comes after the board is merged and before history, the small window and the proofs, because all three stand on it. Lines are of commit c605ef3.

## What is wrong today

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
3. A page of 2,000 lines with 50 blocks: a letter typed must not take longer than now. The time now is measured first.

## The order

1. Measure the time now (test 3). 2. `show` for the page, with table, picture and board as blocks. 3. The chat uses it, and its own loop goes. 4. The small window and the large view as shells. After that the history begins.
