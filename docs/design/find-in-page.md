# Search in the open page (Ctrl+F)

2026-12-28, the second half of issue #521. The search over everything (Ctrl+Shift+F, [search.md](search.md)) is the first half.

## What one sees

Ctrl+F opens a small bar in the upper right corner of the page: the words, "2 of 3", two arrows and a cross. Every place is marked, and the one that one is at looks like a selection.

| Key | |
|---|---|
| Ctrl+F | opens the bar. Words that are marked stand in it at once. When it is open, the keys go back to it, and its words are marked, so that the next letter begins anew |
| Enter, Shift+Enter | the next place, the one before. After the last one comes the first |
| Esc | closes the bar, from the page too. The words that were found stay marked, with the caret behind them |

It works on a day, on the page of a task and on a page of the wiki. In the field of the chat Ctrl+F searches the page beside it. In Agents the key stays with opencode.

## What is searched

- **What one reads.** "bold words" is found in `**bold** words`. A link counts once, although its address says the same as its words.
- **A line in which nothing is found like that, as it is written.** So an address is found too. When one comes to such a place it is shown as it is written, because nothing would be marked otherwise. The same holds for the lines of a board. The search over all pages has the same rule (`read_as` in `pkg/search/words.blood`).
- Capital and small letters are the same. "cafe" does not find "café": Blood's `std` has no table that takes accents off, and the search over all pages makes the same difference.
- **On Today, all days.** They stand below each other in one scroll, and a word that one sees in the day of yesterday must not be "0 of 0". Enter goes from one day into the next.

## How it is built

`pkg/editor/find.blood`, once for every place that writes with the editor.

- **The state is the words in the bar, and nothing else.** Where they stand is found anew for every picture (`markdown.found`). The place that one is at is the selection of the page. So nothing can be out of date while the page changes below the bar, by the person or by another program.
- **VS Code does it so:** the place found becomes the selection of the editor (`_setCurrentFindMatch` in [findModel.ts](https://github.com/microsoft/vscode/blob/1.107.0/src/vs/editor/contrib/find/browser/findModel.ts), 1.107.0). When the selection is no place, because somebody clicked on the page, the number is "?".
- The jump is the one of a link to a heading (`State.look_at`).
- The bar has a row of its own above the page. A bar over the text would hide a place in the first lines, where a page cannot be scrolled any further. When the page was scrolled, its text stays where it is while the bar comes and goes.
- An area does nothing for it but pass its `cmds` to `editor.State.on`. Only Today says more: which day follows (`pkg/today/find.blood`).

## How long it takes

Measured on 2026-12-29 with the bar open and the words in every line, which is the worst case. One letter typed, with the picture that shows it, in a release build. The limit is 16 ms, one picture of a screen with 60 of them in a second.

| | in the middle | the slowest 5 % begin at |
|---|---|---|
| a page of 2,000 lines, without the bar (`blood bench -k typing pkg/editor`, `typing_pieces`) | 7.1 ms | 8.7 ms |
| the same with the bar (`typing_searched`) | 11.5 ms | 15.3 ms |
| 1,000 days of 20 lines with the bar (`blood bench -k searched_days pkg/today`) | 14.4 ms | 18.5 ms |

Without the bar nothing is searched. After about three years of days one letter in twenty takes a little more than one picture while the bar is open. That is left so: remembering places for each day would be a second truth.
