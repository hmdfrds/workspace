# Find in Changes (Ctrl+F)

2026-12-29, issue #181. "Who changed the timeout, and when?"

```
  Changes   All projects                    2 changes since Friday   27 branches   Compare
                                                       [ timeout        1 of 3   ^  v  x ]
  3 changes of the last 90 days     Further back
  | Wait longer for the bank                              backend   Budi    Tue 14:10  |
  |   src/main/resources/application.yml                                               |
  |   − timeout: 30                                                                    |
  |   + timeout: 60                                                                    |
    Timeout of the login                                  ui        Ana     8 Dec
    Clean up                                              backend   Citra   2 Dec
      src/main/java/shop/TimeoutFilter.java, before: src/main/java/shop/Waits.java
```

## What one sees

- The bar is the one of a page ([find-in-page.md](find-in-page.md)). The list of what was found stands where the picture was, the newest first, and each change says why it is there.
- One field for all: a title, the name of a file, a person, a branch that has not landed, a word in changed lines. Nobody has to say which of them is meant.
- The words count as one piece, as they stand. Capital and small letters are the same.
- A file that got another name is found by each of its names.
- The row that Enter takes has a bar at its side. The one below the mouse has a weaker ground and no bar, and takes a click. The grounds alone would not do: in Porcelain they are nearly the same. The rows are the shared ones ([parts.md](parts.md)), here and in the menus of Changes and the Map (#1131).
- One row at a time is chosen: when Tab brings the keys to another one, the bar goes along, and an arrow goes on from there with the keys back in the field. Search does the same. The first of a new list is chosen without any key. What is found later takes neither the bar nor the keys from it, nor its place on the screen: nothing moves below the mouse. When newer ones came above the edge, the line above the list says how many, "120 changes of the last 90 days, 60 newer ones above", until they were in sight. That holds too when the projects have other commits and git is asked the same again: the list stays until both answers are there. When the chosen change is in neither, nothing takes its place, as in Search and the menus (#825): no row has the bar, the line above says so, and Enter waits until an arrow, a click or other words choose again. An answer gives the keys to nobody, for by then somebody can write in the chat or in a menu. When they were on the row that is gone, nothing has them, and the next arrow brings them back to the field.
- It looks as far back as the picture goes, 90 days, and says so. "Further back" goes to 12 months, and then to everything.

| Key | |
|---|---|
| Ctrl+F while nothing is open | opens the bar, with the last words marked |
| Ctrl+F in an opened change | searches its lines and closes nothing, see below |
| Ctrl+F in the list of two compared versions, while nothing is open | nothing yet. The one table of keys gives it an answer (#1121) |
| Up, Down, Page up, Page down, the arrows of the bar | choose. The keys stay in the bar and the caret where it is, so one can type on |
| Enter, or a click | opens the change beside the list |
| Esc | from the change to the list, and from the list to the picture |

The last row of Search (Ctrl+Shift+F) leads here with its words: `Look for "timeout" in Changes`. It is no result, so it is not counted, and Enter takes it by itself only when nothing was found. Esc closes the bar, and then Alt+Left goes back.

## In the lines of an opened change

Issue #1132. Ctrl+F in an opened change opens the same bar above its lines, and in an open file of the Map too: "Find in these lines", "2 of 7". Before, it closed the file and searched the history of all projects.

```
  Wait longer for the bank                                   backend   Budi   Tue 14:10
                                                       [ timeout        2 of 7   ^  v  x ]
   30  30    bank:
   31      −   timeout: 30
       31  +   timeout: 60
```

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: Ctrl+F, with the words of the last time in this change, or those of the search over all changes
    Open --> Open: a letter, Enter, Shift+Enter, the arrows
    Open --> Closed: Esc, from the bar or from the lines
    Open --> [*]: the button with the way back
    Closed --> [*]: Esc leaves the change, as before
```

- **All code that is unfolded is searched, also lines that went.** What is folded is not seen, and counts again when it is unfolded. A file that is folded opens by its own row and not by the search.
- **Side by side a line that stayed is one place**, with a mark on both sides.
- Opening the bar moves nothing: until the first step it says "? of 7". Enter goes to the first place from there, and after the last one comes the first.
- A place that is in sight moves nothing either. Any other comes into the upper third.
- Esc closes the bar, and what was found stays where it is, with the keys in the lines. The button above the lines goes where it says at once: "Back to timeline" is no word for closing a bar.
- Beside the picture too the key belongs to the opened change, also while the list of the search over all changes stands there. That one has the key again when the change is closed.
- In what Lead shows it is the same, and the chat below keeps its draft.
- A letter more stays at its place while that still fits, side by side on its own side. Another file begins without a place.
- Which letters are the same is the rule of every search ([search.md](search.md)).

`pkg/changes/within.blood`, once for the two places that show code. As on a page ([find-in-page.md](find-in-page.md)) only the words are held, and the place one is at: line and bytes. Where the words stand is found anew for every picture, so a file that is unfolded, lines that arrive or two columns correct nothing.

**Before the table of keys, and not after it** ([council on acts](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/acts/round-1.md), where the table is step 2 and this is step 3). What was missing is the search, and the table needs something that it can name. The key itself is asked what the council asks: is a change open? Each place binds it in one line, as all keys are bound today (`pkg/changes/entry.blood`, `pkg/map/file.blood`), and neither falls through to the search over all changes any more. Step 2 turns these two lines and the one in Settings into rows, with all others. The chosen row of a list (#1131) has no part in it: this bar has no list.

### What it costs

Every picture looks for the words anew. One step of the wheel with its picture, on a Windows machine of GitHub, 2027-01-02 ([run](https://github.com/hmdfrds/workspace/actions/runs/53296393337), `blood bench -k bench_scroll pkg/changes`):

| | median | 95 of 100 below |
|---|---|---|
| 5,000 lines, without the bar | 1.41 ms | 1.51 ms |
| the same, the words twice in each line: 10,000 places | 3.71 ms | 5.88 ms |
| the same, one letter that stands everywhere: 25,000 places | 5.51 ms | 5.84 ms |
| 50 lines of a packed file, 2,000 letters each, without the bar | 0.74 ms | 0.78 ms |
| the same, one letter that stands everywhere | 7.76 ms | 8.06 ms |

A picture has 16 ms. So nothing is kept between two pictures that could be behind. *Known limit:* each such line of a packed file costs 0.14 ms more with one letter that stands everywhere, so by calculation about 110 of them in one change take longer than a picture. With a word nobody gets there.

A place that was found covers the mark of a changed word below it, and the letters of a grey heading are as strong as all others while something is found in it. The colours on top of each other left too little to read in Dark, Light and Slate (`look.found_on`, measured in `app/find_tests.blood`).

GitHub Desktop 4.0.1 does it so: one bar above the lines, both sides searched, "Result 2 of 7" for a screen reader, round after the last one, Esc closes it (`app/src/ui/diff/side-by-side-diff.tsx:1630-1706`, `diff-search-input.tsx:60-67`). It begins anew with other words, and here a letter more stays at its place.

## How it works

Git is asked, and nothing is kept: no index that could be behind. In ThingsBoard (14,263 files, 30,826 commits), "timeout", git and the reading of its answer together, 2026-12-29:

| | 90 days, 2,095 commits | 12 months, 4,840 commits |
|---|---|---|
| titles, people, names of files (`git log --name-status`) | 6 changes, 0.3 s | 21 changes, 0.9 s |
| changed lines (`git log -G`) | 181 changes, 5.8 s | 252 changes, 9 s: here it stops after 64 MB and says so |

So these are two questions (`pkg/vcs/sought.blood`). The first is asked with the first letters, and the second one after a pause of 0.4 s; what it finds comes between the others, and what one reads stays where it is. Of each kind one is under way at a time, and typing never waits. The slow one runs where no click waits for it (`Queue.Outside`).

`State.seek` (`pkg/changes/seek.blood`) holds what the last question was about: words, how far back, project, and where the branches stand. A letter, another project or a pull changes it, and then it is asked again. An answer to an older question is never shown.

It has the same commits as `git log --branches --remotes` (`pkg/vcs/sought_tests.blood` holds them against each other). So what somebody only wrote in a merge is not found, and a merged branch is found by the title of its merge.

## How others do it

GitLens searches commits by message, author, file or change, with a sign before the words (`author:`, `file:`, `change:`), and shows a list ([help.gitkraken.com](https://help.gitkraken.com/gitlens/side-bar/), "Search & Compare", read on 2026-12-29). The log of IntelliJ IDEA has a field for titles and a filter each for branch, person, time and folder ([jetbrains.com](https://www.jetbrains.com/help/idea/log-tab.html), "Log tab", read on the same day); its page names none for words in changed lines. Here no sign has to be known, for the reason stands beside every change.

## Refused

- *A second place for it in Search.* Search has one line that leads here, so there is one list and not two.
- *Marking the places in the picture.* What is older than 90 days has no place there, and between 70 others the few that matter are not seen.
- *An index.* It would make the second question fast, and has to be built, kept and mended for each project. Seconds beside the work are bearable, as long as the first answer is there at once.
