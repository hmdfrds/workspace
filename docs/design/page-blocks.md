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

And one rule for all: **the text is the truth.** With the caret in it, a block shows its text; without, it is drawn. It shows its text too while Lead marks words there that it does not draw (#1238, [lead.md](lead.md), "Marks").

**A place** (page, chat, small window) calls `Sheet.of(text, width)`, which says how high a text is, and `show`, which draws the part in sight. It never asks which kind a block is.

**A shell** exists once too: one small floating window (`pkg/aside`: Esc, a click beside it, stays inside the screen) and one large view. What is in them is a text, shown by `show`.

## What that gives

| Built once | Works in |
|---|---|
| the board | page, chat, small window, history |
| the difference, a block of code named `diff` (`pkg/editor/differences.blood`) | history, "Changed since you last saw it", a proof whose words are gone, an answer |
| lines of code with colours and numbers, as [Expressive Code](https://expressive-code.com/key-features/text-markers/) writes them (`excerpts.blood`) | code on a page, proof, difference |
| the small window | proof, more info, a look at a linked page |
| decisions that were replaced, "1 earlier" (`earlier.blood`) | a page; everywhere else they stand open and grey |
| an answer of the program, a block named `live` (`live.blood`, [pages-by-ai.md](pages-by-ai.md)) | page, chat |

A new kind of block is one word in `Block`, one arm in each answer, and one file with its tests.

## In Blood

A closed list, `enum Block`, and one file that asks which kind it is: `pkg/editor/blocks.blood`. Not a trait and not a plug-in system: nobody outside adds blocks, and with a closed list the compiler names every kind that was forgotten.

A few others do ask, for a reason, and the test names them as the only exceptions: where the files are read (`app/pictures.blood` once by a worker, `app/boards.blood` four times in a second), where the wiki looks which boards are other ones (`pkg/wiki/boards.blood`), and the card of a task, which has room for one picture.

Lines of words are no blocks: caret, selection and breaking of lines are the editor's.

CodeMirror 6 does it this way: a piece of the text is replaced by a widget with a few fixed questions (`toDOM`, `eq`, `estimatedHeight`; `src/decoration.ts:106` to `:135`, version 6.43.15).

## A table keeps its words whole

When the cells of a table do not fit beside each other, something gives way, in this order (#784, `Sheet.lay_table` in `pkg/editor/tables.blood`):

| | What gives way |
|---|---|
| 1 | long cells break between their words; each column gets its share of what it wants more |
| 2 | the free space beside the words, 6 in place of 12 |
| 3 | the table leaves the column of text and stands in the middle of the page: up to 1,088 wide, and wider only when a word would break otherwise |
| 4 | the words of the widest columns: a path or an address breaks, "Fee" does not |

- A place says two widths (`editor.Width`): that of the text, and the most that a table may take. In the chat both are the same, so step 3 is left out there.
- Browsers break no word at all ("auto" layout of [CSS Tables](https://www.w3.org/TR/css-tables-3/#computing-column-measures)), and GitHub scrolls sideways instead. A page here has one way to move.
- [Counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wide-tables/README.md) in 6,416 real tables: 682 come to step 3. Giving the narrow columns all they want already in step 1 was tried and made more lines, not fewer.

## A list in a list

An entry can stand in another one, as deep as one likes (#793). 7 to 25 % of the documents of four projects have that ([counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/lists-in-lists/README.md)).

- **Two questions in place of one.** "Is this a task, a heading, the end of a list?" is `kind_of`, and only a line at the edge of the page can be one. "Which sign does this line show, and where do its words begin?" is `kind_shown` (`pkg/markdown/entries.blood`): the drawing, the caret and whoever wants the words of a line ask it. So a box in an entry is drawn and can be ticked, and is still no task (#374).
- **What belongs to what** is known by `OpenEntries` alone: the entries that are open while one goes through the lines. An entry moved in by two spaces and more stands in the one before it, and its sign stands below the words of that one. So 2, 3 and 4 spaces look the same. The drawing and the keys ask the same one.
- **Tab and Shift+Tab** move an entry in and out with everything that belongs to it, in one step for Ctrl+Z. It takes the sign of the list it comes into: a dot goes on with the numbers. A box stays a box, and none comes by itself. Enter on an empty entry and Backspace before its first letter move it out too.
- In a list Tab always belongs to the entry, also when that cannot go further: one Tab too many must not lead to a button. With the keys alone Escape is the way out: a task and a wiki page give the keys to their list, and on Today the Tab directly after it goes on (#1096, as [CodeMirror](https://codemirror.net/examples/tab/) does it). Everywhere else it goes to the next part of the window.
- Never more than half of the width goes to the steps, for the chat is narrow.

**Left out:** a list or a quote inside a quote: 44 lines in 4,312 documents.

## A word that is not finished

Whoever writes Japanese, Chinese or Korean types letters and then chooses the word (#1036). Until then it belongs to the caret and not to the page: [the editor keeps it beside the text](../../pkg/editor/word.blood), and what is drawn is the text with the word put in, underlined.

```mermaid
stateDiagram-v2
    [*] --> None
    None --> Word: the input method has letters
    Word --> Word: more letters, another choice
    Word --> None: chosen, the page writes what was chosen
    Word --> None: Escape, nothing was written and a selection is back
    Word --> None: anything else is done, the page writes it as it stands
```

- So the file, the history, the search and Ctrl+Z cannot see half a word, and none of them has to know about it. When another program writes on the page meanwhile, the word stays with its line.
- What is drawn is the same text as after the word is written. So a click lands where it was seen.
- **One rule:** the input method has a word exactly when the page has it. When the page wrote it because of a click, the input method is told to forget it, or it would come twice.
- Blood has the input method on only for its own fields of one line. [The hands](../../app/hands.blood) say where the next letter is written in all other places, and the words to choose from stand below it.
- Blood's own field does it the same way (0.0.28, `pkg/ui/slab/field.blood:342`). **Refused:** the word in the text with a mark around it, as in a browser (CodeMirror 6.43.15, `src/docview.ts:79`). There whoever saves, joins or searches has to leave it out, and one that forgets writes half a word on the disk.

## The tests that would break it

1. One text with every kind of block goes through every place: each kind is drawn in each place, with the same height at the same width (`pkg/editor/blocks_tests.blood`).
2. A search in the code: outside of the one file, nobody asks whether something is a table, a picture or a board (`app/blocks_tests.blood`).
3. A click, the search and the lines beside it in a table that is wider than the text (`pkg/editor/tables_tests.blood`).
4. The caret goes letter by letter through a list with 2, 3 and 4 spaces, numbers, boxes, a further line and code, and stands in no sign (`pkg/markdown/entries_tests.blood`).
5. A page of 2,000 lines with 50 blocks: a letter typed takes 3.5 ms (`pkg/editor/typing_tests.blood`).

## Limits

- An old version of a page and "Changed since you last saw it" show their tables in the column of text: step 3 is left out there too.
- The chat asks for the 20 newest pictures and boards; older ones are links. The window holds 1,024 pictures at most (Blood 0.0.28).
