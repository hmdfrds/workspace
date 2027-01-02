# Search

One field over daily pages, tasks, wiki pages, notes on the map and tags (#67, #41). Since #521 it is no place but a window above everything: Firda
wants to look something up without leaving the page.

```
  Today      | Friday 25 December                          | (chat)
  Tasks   +--------------------------------------------------+
  Agents  |  [ paid                                       ]  |
  Changes |  3 found                                         |
  Map     |  How an order is paid                      Wiki  |
  Wiki    |  so nothing is paid twice                        |
          |  Orders that were paid twice               Task  |
          |  ----------------------------------------------- |
          |  ↑↓ choose   Enter open   Esc close              |
          +--------------------------------------------------+
```

## Keys and clicks

| | |
|---|---|
| Ctrl+Shift+F | opens it, in every place, also over the small window beside a sentence and over opencode in Agents |
| marked words of one line | stand in the field at once, as in VS Code |
| without marked words | the last words, the list and the chosen row are there again (#398). The words are marked, so the next letter begins anew |
| a click on a tag, "Find" in Secrets | opens it with these words |
| Enter, or a click on a result | closes it and opens the result at its line. Alt+Left leads back |
| the last row, `Look for "paid" in Changes` | looks for the same words in the changes of the projects ([find-in-changes.md](find-in-changes.md)). It is not counted, and Enter takes it by itself only when nothing was found. Changes looks for the words as they stand, so one phrase goes there without its quotes, and `key="12"` with them (#1129) |
| Esc, or a click beside it | closes it. Below nothing has moved: words, caret, marked words, scrolling and keys |
| Ctrl+K | nothing. Ctrl+F alone is for the open page |

The keys that lead from one part of the window to another stand in Settings, under "Keys" (`pkg/settings/keys.blood`).

## Which line is shown

One place in the code answers this (`spot_of` in `pkg/search/words.blood`), and the row, the marks in it, Enter and a click all read that answer: the
first heading among the lines with the most of the words, and without one the first of these lines. A passing "session timeout" above the heading
"Session timeout" does not take the page there (#95). It decides within a page only: in the list an old page with a fitting heading does not stand
above the day of this week.

- On the right stands where the page is: "Shop", or "Shop / Api" for the topmost page and the nearest one, for "Api" alone can be of two projects (#397, #1129). It is cut when
  it is too long, in the middle, for its end says the most, and the title keeps its room. Two results with the same title could
  be the same when it is cut or has no room at all. Then it stands below the title, in the whole width, in place of the words that were found.
  When that is too little room as well, the near page that another one of them has too goes first: "Library backend / …", "Library frontend / …".
- A tag is a whole tag. `#login` is not found in `#login-page`, and not in a sample in a block of code (#362). What is no tag on any page, as `#12`, is
  looked for as it is written.
- When several lines say exactly the same, the one that was shown is opened: its number among them goes along. When the page was changed since and has
  fewer of them, the page opens and the caret goes nowhere.

## Which letters are the same

One place in the code answers this for both searches, this one and the one in the open page (`pkg/markdown/letters.blood`, #973): capital and small
letters are the same, and a letter that is typed without an accent finds those with one too.

| Typed | café | cafe |
|---|---|---|
| cafe | found | found |
| café | found | not found |

- **That is "asymmetric search" of Unicode** ([UTS #10](https://www.unicode.org/reports/tr10/)), letter by letter: "résume" finds "résumé", not "resume".
  Whoever types the accent means it.
- **"é" is one letter**, written as one character or as "e" with a sign behind it. It is marked whole.
- **Only Latin and Greek letters lose their accents.** In Thai and Hindi such signs are vowels, and the Russian "й" is another letter than "и".
- "ø" and "ł" are not found by "o" and "l": Unicode does not take them apart, and a list of our own would never be complete.
- A tag stays a name: "#cafe" is not the tag "#café".

## Lines with a last word

A line of a day that the AI was given is a result of its own (#126, `pkg/search/lines.blood`): its words, below them the day, on the right the last word
and since when it holds. "Is that in develop already?" is answered in the list.

```
  export the orders                 in develop, 14 December
  Friday 11 December
```

- **Two such lines of one day are two results.** The day itself stands there only when it says more: another of its lines, together with the title, has
  all the words. That other line is the one it shows.
- **All other lines are found by their page**, as ever.
- **The date is that of the word, not of today.** Git is not asked again for a result: later changes to the same lines make old work look as if it had
  never arrived. The program keeps both already (`State.fates` in `pkg/sent/sent.blood`).
- A line that was made into several tasks has no word of its own; its tasks have theirs.
- A line stays the chosen one when its word changes.

## Words in a diagram

A page is found by what stands in the diagrams that it shows (#95): the boxes, notes, columns and arrows, also of a diagram that lies in a box.

```
  Paying                                         Wiki
  In a diagram: Ledger Service
```

- **The row says that it is a diagram**, and Enter opens the page at the line that shows it. When a line of the page has as many of the words, that line
  is shown.
- **Only what a person reads there.** An id, a colour or a place would match words that nobody sees.
- **No result of its own.** A diagram is part of its page. One that no page shows is not found.
- **A `#core` in a box is no tag.** Renaming a tag does not change diagrams, so the list of tags does not count them.

Refused: *searching the text of the file.* It finds the page for every name of a box and every colour, and has no line to show.

## Empty, reading, and what could not be read

One sentence below the field says how it stands (`State.told` in `pkg/search/results.blood`). It never claims more than was read, by the rule of [nothing.md](nothing.md).

| When | It says |
|---|---|
| nothing is typed | "Type to find daily pages, tasks, wiki pages, and notes on the map. # lists all tags." |
| the disk is still being read | what is in memory is found at once, with "3 found. Still reading your pages." What arrives later does not take the chosen row away |
| nothing was found | "Nothing found". With projects, the last row looks for the words in Changes |
| one of several words is nowhere | `"timeuot" is in no page, task or note` |
| a file is not plain text, or could not be read | in yellow "At least 3 found. Not read: Wiki/pay.board (not plain text) and 2 more", and beside nothing "Not read: Wiki/pay.board (not plain text). In the rest: Nothing found", for the word may be in there (#95, #1129). The same for a diagram. All others are found, and the next opening tries again |
| a task, or the notes of the map, could not be read | the same sentence: "Not read: Tasks/20261224-163012.md (could not be read)", "Not read: Map/Notes.md (could not be read)". Notes that are not plain text are shown damaged on the map, so they are named too. Search has both from memory, so the two areas hand on what their last look could not take in. An older text of such a file is still found (#1129) |
| another program left a second version of a day, `2026-12-31 (2).md` | no page can open it, so it is not searched. The same for the notes of the map, `Notes (2).md`. Beside nothing it is named: "Not read: Today/2026-12-31 (2).md (another version of that day). In the rest: Nothing found". Beside results the number says "At least 3 found" and no more, for such a file can lie there for weeks |
| the window is too low for one row | "More space needed to show a result.", and Enter opens nothing that nobody sees |

The sentence takes as many rows as it needs, four at most (then its middle goes), and the results get the room that is left. Its room follows from the results and the gaps, and not from which sentence stands there at the moment: "Enter shows result 1 of 30." is shorter than the number, and with a room of its own the results moved under a button that was going down. They move by a row when the reading ends and what was not read needs one more, or when "Results changed" comes before it, and a click on its way is refused then. What was not read stays behind such a word too.

The day on the screen is newer than its file, so the file is passed over. But not while Today has nothing of that day because it could not read it: then the words come from the file (#1129).

Until #1129 there were up to three lines, each cut at the edge of the window: the count, what was no plain text, what could not be read.

**There is no index.** Everything is read when Search opens, behind the window, and a save waits for one step of it: a file, a page that is made ready, or once the order of all pages ([saving](saving.md)). With 5,000 pages the answer comes 1.1 s after the last letter before it, and 1.6 s when the program has one core, in the middle of five ([measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1158-search-and-saves/README.md) on 2 January 2027). With a year of days, 300 pages and 40 diagrams it took 79 to 93 ms while all was read in one go (release build,
29 December 2026), and 1.2 seconds the first time after the files were written. In steps that was not measured again. An index is a second truth that can be out of date. It is looked at again when
the first letter takes more than 100 ms (`pkg/search/search_tests.blood`, "one year of data").

## What lies in front

One order, from below: the page with the menu and the chat, the small window beside a sentence, Search. It is written once
(`Front` in `app/front.blood`) and answers for everything.

- **At most one of each, and the order is fixed.** What comes later in time does not come to the front. A small window that opens below Search waits
  there. Esc closes the uppermost.
- **Keys and clicks stop at the uppermost.** Blood's toolkit does that (`pkg/ui/step.blood:4610-4659`, 0.0.30).
- **Who asks for the keys from below does not get them now**, but when what lies above is closed. Every message passes one function (`on`), so no area
  has to know of Search. Before, each news about a line gave the keys to opencode.
- **Who loses the keys to something above is not told**, for they come back. A page takes it for the end of the writing: a half typed `@friday` became
  a date and a half typed password was sealed. A click on a button takes the keys before anybody knows what it opens, so a page hears it only when the
  button of the mouse is up again and the keys did not come back.
- **The keys go back to the control that had them**, and the caret in a field of one line to its letter. Nothing is opened, read or scrolled again.
  With the mouse it is what had them before the button went down, for the sign that is pressed takes them. A sign in the chat gives them to its field.
- **When the control with the keys is gone, Tab goes on from there** (#1100): a secret is deleted, a folder is taken out. Tab leads behind the last control before it
  that is still there, Shift+Tab before the first one behind it, as browsers do it
  ([Chrome](https://developer.chrome.com/blog/focus-start-point)). Nothing gets the keys by itself: whoever holds Enter would delete the next one too. `Trail` in
  `app/front.blood`, for the whole window, so no list has to care.

Another window is one more word in `Front`, between the small window and Search, and one line in each of the functions that ask for it. What the AI
shows is none: it covers the middle ([architecture.md](architecture.md), "Show, and back").

Refused: *a list of windows that anything can push itself on.* There are two, and the order would depend on what came last. *Going back through the
place* (`go_on`), as before #521: it opens the page again and scrolls to the caret.

## Not in it

- **More than one line of a page** that the AI was never given. The list would be full of one long page. Ctrl+F shows every place in the page that was
  opened ([find-in-page.md](find-in-page.md)).
- **The words of the chat.** The chat on the right is replaced by the new design of the agents (#516), and with it what a conversation is and where it is
  kept. What was thought about it stands there.
