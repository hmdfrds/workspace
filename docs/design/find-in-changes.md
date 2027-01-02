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
| Ctrl+F | opens the bar, with the last words marked |
| Up, Down, Page up, Page down, the arrows of the bar | choose. The keys stay in the bar and the caret where it is, so one can type on |
| Enter, or a click | opens the change beside the list |
| Esc | from the change to the list, and from the list to the picture |

The last row of Search (Ctrl+Shift+F) leads here with its words: `Look for "timeout" in Changes`. It is no result, so it is not counted, and Enter takes it by itself only when nothing was found. Esc closes the bar, and then Alt+Left goes back.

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
