# History of the pages, with git

Decided on 2026-12-25: "yes sure you can use git". Part 2 of #94, and #17. Built on 2026-12-25 and 26: keeping with #212, showing on the branch `94-history-show`. What the first building changed in this text is listed at its end.

## What a person gets

"History" above a page of the wiki shows a list, the newest first: "Today 14:20, You", "Today 12:03, The AI". A click shows what was different in that version, as the block "difference" (page-blocks.md). "Put this version back" writes the old text on the page, as if it had been typed: Ctrl+Z takes it back, and it is kept as one more change. Nobody types a git command.

## The solution

A git store in the folder `History` of the workspace folder, without any folder of files: the words go in as bytes (`git fast-import`) and come out as bytes (`git cat-file`). So it can write nowhere but into this store, and nothing of the person's git (line ends, hooks, signature, attributes) can touch them. A worker does it.

- **Not called `.git`, on purpose.** opencode looks above its folder for `.git` and `.hg` and takes what it finds as another project, named after its first commit (opencode 2.6.4, `packages/core/src/project.ts:57`, `:249`, `:377`). The one lasting chat must not come to stand in another project. What would really happen to the chat was not tried; this way the question does not arise.
- **What is kept:** all `.md` and `.board` files, and the `.json` files of `Map`. Not `secrets.json`, `chat.json` or `settings.json`. Not the pictures: they are never changed, and what is deleted lies in `Deleted`.
- **It never leaves the computer.** There is no server, and the program pushes nothing.
- **Who made it:**
  - **"You"**: every place where the program writes, moves or removes a page says so, with the bytes before and after (`files.Act`). Whatever is there and was not said is by somebody else.
  - **"The AI"** only with a proof from opencode, asked in the moment in which somebody else's change is found (`opencode.wrote_since`, `history.by_ai`): a tool (`write`, `edit`, `patch`, also inside of a script) that named this page and ran while the file was written, or a command of the shell that named it and ran at that time. The conversations of the helpers are read too.
  - **"Another program"** is the honest rest. This is where it fails: a script that changes pages without naming them (`Wiki/*.md` in a command is understood since #331), a step that broke off half way, another conversation in opencode, and everything when opencode does not answer.
  - Wrong it would be when a command only reads a page in the same moment in which another program writes it.
  - What was there when the history began is by nobody ("before").
- **When it is kept:** a minute after the last letter [choice], when the program closes, and once a minute for what others wrote. What was typed waits with its bytes and its time until then, so its order is right without keeping it at once.

## The rule that matters

**Your words are kept before the words of the AI.** When the AI writes a page that you have just changed, two versions go into the history: first the text that the program saved last, as yours, then the one on the disk, as the AI's. The first one does not lie on the disk any more; the program still has its bytes. The same when the program saves over something that somebody else had written: what stood there goes in first, by its own name.

## Measured

Git 2.54 on this computer, 300 made-up pages, one run each, 2026-12-25:

| Step | Time |
|---|---|
| the first time, all 300 pages | 2,680 ms and 89 ms |
| one changed page: find it and keep it | 45 to 59 ms and 82 to 93 ms |
| the list of one page | 40 ms |
| size after five changes | 624 KB |

These were the commands of the first design (`add`, `commit`). With `fast-import`, the same day (trial `wiki-history/store.mjs`):

| Step | Time |
|---|---|
| all 300 pages | 31 ms |
| one changed page | 54 to 57 ms |
| the list of one page | 15 ms; with 10,000 entries in the store 333 ms |

The whole work of the worker in the finished program (release build, made-up pages, one run each): with 300 pages 456 ms the first time, 65 to 70 ms when nothing is new, 182 ms for one changed page; with 2,000 pages 3.2 s, 165 to 171 ms and 283 to 287 ms.

To look at it (trial `wiki-history/times.py`, git 2.54, two runs each, one page of 300): in a store of 300 entries the list takes 22 to 24 ms, a difference 18 to 19 ms and the old text 15 to 18 ms; with 10,000 entries the list takes 256 to 300 ms and the other two the same as before. Before the list, what was just typed is kept, which is the 65 to 182 ms from above.

Two versions of the same page, yours and the AI's, of which only the last lay on the disk, came out as two entries with the right names. The folder is no git project for a program that looks for one (`rev-parse` finds none).

## The options, and why this one

| Option | Why not |
|---|---|
| SQLite | a second copy of the same words, which can differ from the files, and a comparison of our own |
| `.git` in the folder | the chat, see above |
| the snapshots of opencode | only for what the AI does, and only in its own store |
| copies in `Deleted`, as today | no names, no list; many files with nearly the same words |
| **git in `History`** | taken. The price: git must be installed, which the app needs anyway for projects (`README.md`) |

## States

- **The store:** not there (it is made), ready, busy (another window was faster: `fast-import` refuses, and the next time everything is kept), broken, or the name `History` is taken by something else (said where the history is shown; writing pages goes on, and what waits is tried again every minute).
- **A page:** as kept, changed by you, changed by somebody else. Not allowed: from "changed by you" to "changed by somebody else" without keeping yours first.

## The tests that would break it

1. You type, and before the minute is over the AI writes the same page: two entries, in this order, with the right names.
2. The person's own git settings ask for a signature, a hook and other line ends: a version comes back with the same bytes all the same.
3. The program is killed while it writes into `History`: the pages are whole, and the next start goes on.
4. No git on the computer: pages are written as before, and "History" says why it is empty.

## Not in the first version

Pictures; getting rid of old versions; a copy on a server. "History" for days, tasks, boards and the map: all of them are kept, but only a page of the wiki has the button so far. The history of a page that was deleted, for there is no page left to open it from.

## What the building changed

1. **`git fast-import` in place of `add` and `commit`.** One program instead of four for each entry, no index and so no `index.lock`; several entries become visible together or not at all, and one that is killed leaves the store as it was. Tried in `docs/design/trials/wiki-history/store.mjs`.
2. **Who wrote a page** was the open question. Tried against opencode 2.6.4 with a stand-in for the AI (`docs/design/trials/wiki-history/who.mjs`): the time of the file lay between the beginning and the end of the step in all five ways that were possible (`write`, `edit`, a command, `write` in a script, `write` by a helper). opencode's own list of changed files for each step (`snapshot.files`) is no help: it exists only in a folder that is a git project (`packages/core/src/snapshot.ts`, `enabled`).
3. **"When a page is left" is gone.** Every save travels with its bytes and its time, so nothing is won by it. The price: a program that is killed, not closed, loses the name of what was typed in its last minute. The words are there, by "another program". (Solved on 2026-12-27: `written.json` keeps the names, #331.)
4. **A new list of what is different was not needed.** git says it (`diff-tree`), and `pkg/history/versions.blood` only takes away what a person does not need: names of files, the gap above the first line, and "No newline at end of file", which made the last old line look changed whenever something was written below it.
5. **"Today" is the day by the clock**, not the day of the program, which begins at 6:30: else a change at 00:46 stood above "Today" with the date of tomorrow. Seen in the first picture.
6. **Putting back replaces the whole text in one step** (`Page.put_all`). To select everything and paste over it left the sign of the first heading standing; the test found it.
