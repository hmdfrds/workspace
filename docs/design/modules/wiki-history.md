# History of the pages, with git

Decided on 2026-12-25: "yes sure you can use git". Part 2 of #94, and #17. Not built yet. The design below is a proposal on paper, except where a measurement is named.

## What a person gets

"History" on a page shows a list: "Today 14:20, you", "Today 12:03, the AI". A click shows what was different, in the same view as "Login changed". "Put back" brings the old text back, as a new change, so that it can be undone too. Nobody types a git command.

## The solution

A git store in the folder `History` of the workspace folder, with the workspace as its files (`git --git-dir=History --work-tree=.`). The program writes into it, in a worker.

- **Not called `.git`, on purpose.** opencode looks above its folder for `.git` and `.hg` and takes what it finds as another project, named after its first commit (opencode 2.6.4, `packages/core/src/project.ts:57`, `:249`, `:377`). The one lasting chat must not come to stand in another project. What would really happen to the chat was not tried; this way the question does not arise.
- **What is kept:** all `.md` and `.board` files, and the `.json` files of `Map`. Not `secrets.json`, `chat.json` or `settings.json`. Not the pictures: they are never changed, and what is deleted lies in `Deleted`.
- **It never leaves the computer.** There is no server, and the program pushes nothing.
- **Who made it:** a text that the program saved is by "you". A change that was found on the disk is by "the AI", when a step of the chat names this file: a step has the name of the tool and what it is about, for a file its path (`talk.Bit.Step`, `pkg/talk/talk.blood:26`; read in `pkg/opencode/read.blood:63` to `:82`, commit c605ef3). Else it is by "another program". Open: a file that the AI wrote with a command of the shell, or that one of its helpers wrote, is named by no step of the chat. To be tried first when this is built.
- **When it is kept:** when a page is left, a minute after the last letter [choice], when the program closes, and before anything foreign is taken in.

## The rule that matters

**Your words are kept before the words of the AI.** When the AI writes a page that you have just changed, two versions go into the history: first the text that the program saved last, as yours, then the one on the disk, as the AI's. The first one does not lie on the disk any more; git takes it from the text itself (`hash-object -w`, `update-index --cacheinfo`).

## Measured

Git 2.54 on this computer, 300 made-up pages, one run each, 2026-12-25:

| Step | Time |
|---|---|
| the first time, all 300 pages | 2,680 ms and 89 ms |
| one changed page: find it and keep it | 45 to 59 ms and 82 to 93 ms |
| the list of one page | 40 ms |
| size after five changes | 624 KB |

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

- **The store:** not there (it is made), ready, busy (another window or a git that was killed holds `index.lock`: tried again later, nothing is lost, because the next time takes the newest text), broken (said in Settings; writing pages goes on).
- **A page:** as kept, changed by you, changed by somebody else. Not allowed: from "changed by you" to "changed by somebody else" without keeping yours first.

## The tests that would break it

1. You type, and before the minute is over the AI writes the same page: two entries, in this order, with the right names.
2. The person's own git settings ask for a signature, a hook and other line ends: a version comes back with the same bytes all the same.
3. The program is killed while it writes into `History`: the pages are whole, and the next start goes on.
4. No git on the computer: pages are written as before, and "History" says why it is empty.

## Not in the first version

Pictures; getting rid of old versions; a copy on a server.
