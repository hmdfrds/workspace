# Blocks: how everything on a page is put together

"this is why i think we need some kind of framework, architecture, design pattern, so it's not squigly and we can just reuse like stuff." (Firda, 2026-12-25; #211)

Three layers. Each knows only the one below it.

```
 WHERE it is shown    page     chat     small window     history     large view
                        \        \           |             /           /
 ONE way to show        show(text, width)  ->  blocks below each other
                                             |
 WHAT can be shown    words   table   code   picture   board   proof   difference   ...
```

**A block** is a piece of the text that is drawn as one thing. Every kind of block answers the same questions, and nothing else is asked of it:

| Question | Table, for example |
|---|---|
| `put_block`: does one begin at this line, where does it end, and how high is it at this width? | a line with `|` and one with `---` below; columns, broken words |
| `draw`: paint it here | lines, words |
| does this point lie on it, which letter is under it, what does a second click mean? | a link opens |

And one rule for all: **the text is the truth.** With the caret in it, a block shows its text; without, it is drawn.

**A place** (page, chat, small window) calls `Sheet.of(text, width)`, which says how high a text is, and `show`, which draws the part in sight. It never asks which kind a block is.

**A shell** exists once too: one small floating window (`pkg/aside`: Esc, a click beside it, stays inside the screen) and one large view. What is in them is a text, shown by `show`.

## What that gives

| Built once | Works in |
|---|---|
| the board | page, chat, small window, history |
| the difference, a block of code named `diff` (`pkg/editor/differences.blood`) | history, "Changed since you last saw it", a proof whose words are gone, an answer |
| lines of code with colours and numbers, as [Expressive Code](https://expressive-code.com/key-features/text-markers/) writes them (`excerpts.blood`) | code on a page, proof, difference |
| the small window | proof, more info, a look at a linked page |
| an answer of the program, a block named `live` (`live.blood`, [pages-by-ai.md](pages-by-ai.md)) | page, chat |

A new kind of block is one word in `Block`, one arm in each answer, and one file with its tests.

## In Blood

A closed list, `enum Block`, and one file that asks which kind it is: `pkg/editor/blocks.blood`. Not a trait and not a plug-in system: nobody outside adds blocks, and with a closed list the compiler names every kind that was forgotten.

A few others do ask, for a reason, and the test names them as the only exceptions: where the files are read (`app/pictures.blood` once by a worker, `app/boards.blood` four times in a second), where the wiki looks which boards are other ones (`pkg/wiki/boards.blood`), and the card of a task, which has room for one picture.

Lines of words are no blocks: caret, selection and breaking of lines are the editor's.

CodeMirror 6 does it this way: a piece of the text is replaced by a widget with a few fixed questions (`toDOM`, `eq`, `estimatedHeight`; `src/decoration.ts:106` to `:135`, version 6.43.15).

## The tests that would break it

1. One text with every kind of block goes through every place: each kind is drawn in each place, with the same height at the same width (`pkg/editor/blocks_tests.blood`).
2. A search in the code: outside of the one file, nobody asks whether something is a table, a picture or a board (`app/blocks_tests.blood`).
3. A page of 2,000 lines with 50 blocks: a letter typed takes 3.5 ms (`pkg/editor/typing_tests.blood`).

## Limits

- The chat asks for the 20 newest pictures and boards; older ones are links. The window holds 256 pictures at most.
