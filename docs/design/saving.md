# Saving without waiting

Issue [#938](https://github.com/hmdfrds/workspace/issues/938). Built for the wiki first; the last table says what is still to come.

## What was wrong

The window wrote the pages itself, between two pictures. A page is on the disk when the disk says so (a flush), and on a busy disk that took up to four seconds. So long the window stood still, and letters typed in that time were lost: 18 of 395 on a disk that takes three seconds for every tenth write.

## How it works now

```mermaid
flowchart LR
  P[somebody types, moves, deletes] --> W[the window shows it at once]
  W -- "wish 7, with the words" --> L[one line]
  L --> K["the keeper: the only one that writes these files"]
  K -- "receipt 7" --> W
```

- **The window writes nothing of the wiki.** What somebody does stands on the screen at once. It goes away as a wish with a number, together with everything that is needed to do it (`pkg/wiki/given.blood`).
- **One keeper does the wishes, one after the other** (`pkg/wiki/keeper.blood`). It lives with the worker for files (`work_behind` in `app/behind.blood`), and the window has none: a function that writes says `needs { std.sys.Fs }`, and `State.on` does not.
- **A receipt says what became of it.** Is the page still as it was sent, then it is saved. Was more typed, then the rest goes next.

```mermaid
stateDiagram-v2
  saved --> unsaved: typed
  unsaved --> out: a pause, or something needs the words
  out --> saved: the disk took them, nothing was typed since
  out --> unsaved: the disk took them, more was typed
  out --> unsaved: the disk did not take them. A line says so, every look tries again
```

Five rules hold it together. Each has a test in `pkg/wiki/given_tests.blood`, the last one in `app/secrets_tests.blood`.

| Rule | Why |
|---|---|
| While words are out, `known` is what was **sent** | Two saves can follow each other without waiting. If the first was refused, the keeper still knows what the file held (`files.Stuck`) |
| A pause sends nothing while words of this page are out | However slow the disk is, one save for each page waits, with the newest words |
| A reading from before a change is thrown away, one from after it is right | There is one line, so whatever stands behind a wish finds it done |
| What needs the words waits for the receipts, never for a clean page | Somebody who types on would hold it up for ever (`app/kept.blood`) |
| Words leave the window only after the passwords are out of them | What a message wants is noted (`Want`), then the program puts passwords into the vault (`State.seal`), those on the open page and those on every page that is still to be saved: it can have been left in the same turn, then `State.work` makes the wishes. All in one turn |

**What waits:** the history of a page, an old version that goes back, moving passwords out of the notes. A tag that gets another name needs no wait: it stands in the same line.

**An old version that goes back** goes over whatever the file holds by then, also when an AI wrote it a second ago and the window has not read that yet. The history keeps both, so no copy is put beside it.

**The end.** The window closes at once. The program stays until the line is empty, at most 75 seconds (`app/crew.blood`), then does what still waited for the words, and only then writes what was seen and the history.

**When the disk refuses to delete a page**, the page is there again, with the words that were typed on it, and on the screen if nobody went elsewhere.

## What else was considered

| Idea | Why not |
|---|---|
| A layer below everything that says "written" and writes later | A refused save would count as saved, and the history would be told of words that are nowhere |
| Wait 50 ms, then say "not yet" and try again | Built and tried by the council: with a disk that stays slow nothing is saved at all, 5 of 487 letters in 482 turns, and each try leaves a file behind |
| Every save on a thread of its own | Two saves of one page can cross: the words were there twice |
| The disk side of an area travels with each job and comes back | Works, but then everything has to ask whether it is at home. The line gives the same order for nothing |
| One wait for everything, until all is saved | Going to another day would wait, and what is typed meanwhile lands on the old one |

Others do it like this too: VS Code runs one save of a file at a time and keeps it marked as changed when somebody typed meanwhile (`textFileEditorModel.ts`, 1.151.1), and Zed takes a snapshot, writes it in the background and compares versions (`did_save`).

## Where it is used

| Area | State |
|---|---|
| Wiki: pages, order, boards put back, `seen.json` | built |
| Who wrote the last words (`written.json`) | built |
| Today, Tasks, notes on the map, the chat, settings, passwords | still written by the window |
| Reading `chat.json`, boards, settings | still done by the window |

When the last one is moved, the loop of the window (`run` in `app/main.blood`) loses its right to the disk, and the compiler keeps it so.
