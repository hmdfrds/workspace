# History of the pages, with git

"yes sure you can use git" (Firda, 2026-12-25; #17).

## What a person gets

**History** above an open wiki page or [task](tasks.md#earlier-words) lists changes, newest first. Pick a version to see [what changed](page-blocks.md). **Whole page** shows it as it was, with the proofs from that time.

A wiki page offers **Put this version back**. A task offers **Put words back** and keeps its current header. Either makes one edit by you. Ctrl+Z undoes it.

While the next version loads, the last difference stays visible. The restore button is there for every version, and where it can do nothing it says why, and the same words stand under it, over the text: it is how the page is now, it has no words, it is not deleted, it came back, it was deleted later, or the history does not work now (#969). What lasts is asked first, so such a reason does not go away while something is read. That a version is still being read is over in a moment, so it is only said to a screen reader: on the screen it would flicker with every arrow. They stand there and not beside the button, for in a window of 1200 the line above has no room for them (tried on 2 January 2027: the buttons fell into a second row and the path of the page went). Before, it came and went, and took the keys from whoever went through the list with the arrows. A click must still match the file, the chosen older version and the edit offered when the button was drawn (`pkg/history/view.blood`, #699).

### Old versions

**Old versions** below the tree of the wiki is one list of everything that was changed, newest first: pages, days, tasks, boards, the map and the order of the wiki (`pkg/history/every.blood`, #17). Each row says the name and when, and below it who, and whether the file was deleted or moved. Beside it stands what was different.

![Old versions](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/1055-after.png?raw=true)

- **All versions** opens the history of that one file, the same view as above. "Back" leads to the list again. A task opens on its own page, for only there its words come back without its tick.
- **Deleted only** leaves what is gone and did not come back (#340). A page is shown as it was last. **Put it back** makes the file again. A page of the wiki stands in the tree where it was (#1010): the worker brings the last `SUMMARY.md` that named it along with the version (`order_with`, `pkg/history/versions.blood`), and only this one line goes back, under the same page and behind the nearest one above it that is still there (`Order.put_back`, `pkg/wiki/order.blood`). What was moved since stays. When nothing around it is left it stands last. Git looks for that order for 1.1 s in a made-up store with 20,000 changes and a tree of 800 pages (2027-01-01, `trials/wiki-history/where-it-was.py` in workspace-evidence), in the worker and only for a page that is not there.
- The newest 200 are listed. **Show older ones** below the last row brings 200 more, here and in the history of one file.
- Measured on 2026-12-30 in a made-up store with 20,000 changes of 4,800 files: git needs 0.2 s for the list and 1.7 s for "Deleted only", which looks through all of them. A worker does it, so the window stays free.

**Putting back works for every file** (`app/past.blood`). What is typed anywhere and not saved is kept first, as a version of its own by your name: nothing is joined to it (`State.end_change`). A wiki page that is open gets one edit, and Ctrl+Z undoes it. Any other file is written like every other change and kept as one more version, so the way back is the list itself. The list then stands on that change. Until git has answered no row is chosen, and "Put it back" is not there: this is the one time that it goes away, on purpose. A button that kept the keys would stand at the next deleted page, and the next Enter would put that one back too (#969). The order of the wiki keeps pages that were made since, at the end (`Order.whole`).

**Why one list, and not a button in five places:** the map and the order of the wiki have no place for a button, and often nobody knows which file the AI wrote. JetBrains shows a folder in the same view as a file ([Local History](https://www.jetbrains.com/help/idea/local-history.html)).

## The solution

A git store in the folder `History` of the workspace folder, without any folder of files: the words go in as bytes (`git fast-import`) and come out as bytes (`git cat-file`). So it can write nowhere but into this store, and nothing of the person's git (line ends, hooks, signature, attributes) can touch them. A worker does it.

- **Not called `.git`, on purpose.** opencode looks above its folder for `.git` and `.hg` and takes what it finds as another project, named after its first commit (opencode 2.6.4, `packages/core/src/project.ts:57`, `:249`, `:377`). The one lasting chat must not come to stand in another project. What would really happen to the chat was not tried; this way the question does not arise.
- **Made in one step.** `git init` does not wait for the disk: a power cut in the first moment leaves a `HEAD` that is missing or full of zeros, and git never takes such a folder again. So the store is made in `History.new`, put on the disk, and then renamed (`pkg/history/begin.blood`, #867). A lock keeps a second window out meanwhile. Windows has no locks for a folder inside a Linux, so there it goes on without one, as Cargo does (`pkg/files/alone.blood`, #1050).
- **What is kept:** all `.md` and `.board` files, and the `.json` files of `Map`. Not `secrets.json`, `chat.json` or `settings.json`. What an AI changes in Settings is kept too, as a version of the thing and without its file ([acts.md](acts.md)). Not the pictures: the daily copy keeps them once a folder for the backup is chosen in Settings, and what it has copied stays when the picture is changed or deleted. What came and went between two copies, or without such a folder, cannot be brought back.
- **It never leaves the computer.** There is no server, and the program pushes nothing.
- **Who made it:**
  - **"You"**: every place where the program writes, moves or removes a page says so, with the bytes before and after (`files.Act`). Whatever is there and was not said is by somebody else. The names of what the history does not have yet lie in `written.json`, so a power cut does not lose them (#331).
  - **"The AI"** only with a proof from opencode, asked in the moment in which somebody else's change is found (`opencode.wrote_since`, `history.by_ai`): a tool (`write`, `edit`, `patch`, also inside of a script) that named this page and ran while the file was written, or a command of the shell that named it and ran at that time. The conversations of the helpers are read too.
  - **"Another program"** is the honest rest. This is where it fails: a script that changes pages without naming them (`Wiki/*.md` in a command is understood since #331), a step that broke off half way, another conversation in opencode, and everything when opencode, or the Linux it runs in, does not answer.
  - Wrong it would be when a command only reads a page in the same moment in which another program writes it.
  - **Two clocks** (#930): Windows dates the files, and an opencode in a Linux dates its steps. Awake they were 0.3 to 0.7 ms apart. After sleep the Linux can be behind: 8 seconds were put right after 3.5 seconds, but 4 seconds stayed for more than two minutes and were gone after three, for its kernel steps the clock only from 5 seconds on. So a file counts for a step up to 5 seconds before and after it (`SLACK`, `pkg/history/plan.blood`). [Measured on 31 December 2026](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/930-two-clocks) by setting the clock back; a real sleep was not seen.
  - What was there when the history began is by nobody ("before"). That is the first thing seen of each page and nothing after it: whoever writes over a page during the first look is named like at any other time (#1235).
- **When it is kept:** a minute after the last letter [choice], five minutes after the last look at the latest, and when the program closes. What others wrote comes in with the same looks: once a minute, and every five minutes while you write. A page that somebody else deleted gets the time of the look, for nothing else says when it went. What was typed waits with its bytes and its time until then, so its order is right without keeping it at once.
- **Five minutes at most** (#1135, `LATEST`) [choice]: without it a file that was saved every 50 seconds had no version in an hour. SilverBullet does the same with 30 seconds and five minutes ([`engine.rs`, 3.0.1](https://github.com/silverbulletmd/silverbullet/blob/3.0.1/server/src/revisions/engine.rs)). Five in place of ten, for that is what is lost when a page has to go back; a working day of eight hours makes 96 versions of one page then. An hour of writing without a pause is twelve.
- **First read, then enter** (#1135). What the program saves is on the disk before the history hears of it, and a new name for a tag says what it did only behind the last of hundreds of pages. A look in the middle of that would enter the person's own words as another program's, for ever (#388). No time is long enough to wait for that, so it is an order (`pkg/history/history.blood`, `app/kept.blood`):

  ```mermaid
  sequenceDiagram
    participant W as Window
    participant F as Worker of the files
    participant H as Worker of the history
    F->>F: writes pages
    W->>H: Read
    H->>W: the pages and the store as they are
    W->>F: a flag behind everything that was given until now
    F->>W: what it wrote, for each page
    F->>W: the flag
    W->>H: Enter, with everything the program did
  ```

  A page that the program wrote since the reading was asked for is taken from what the program did, and not from the reading (`own`, `pkg/history/plan.blood`). What somebody else wrote there in between is seen at the next look. While a save hangs the history waits behind it, for nobody can say whose the words are until it has answered.

  Refused:
  - Times, built first and taken out again: a page younger than ten seconds was left for the next look. A new name in many pages takes longer, and a page that the AI writes every eight seconds never got a version.
  - To ask only the pages that this program changed: the AI has no versions then, as long as the person writes.
  - To let the worker that saves keep the history too: a letter would wait for git then (#1158).
  - One clock for everything that waits: the saving of a page counts changes and not time, so only the history would use it ([the attack on #1122](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/1122-waits/3-attack.md), 8).
- **Which pages are read:** only those that changed since the last look (#921), as git does with its index: a page with the same time and size as at the last look, whose words the store holds, is not read again. Each start reads all of them once. A page that was written less than three seconds before the look is read once more, for some disks count time in steps of two seconds. Not found before the next start: a program that writes other words of the same length and sets the old time back.
- **Which git:** the one of Windows, and only when there is none the one in the Linux of the projects (#338). Git 2.43 there and 2.54 here take turns in one store. A command takes 170 ms in place of 70 then.
- **What is different** git says itself (`diff-tree`). `pkg/history/versions.blood` takes away what a person does not need: names of files, the gap above the first line, and "No newline at end of file".

## The rule that matters

**Your words are kept before the words of the AI.** When the AI writes a page that you have just changed, two versions go into the history: first the text that the program saved last, as yours, then the one on the disk, as the AI's. The first one does not lie on the disk any more; the program still has its bytes. The same when the program saves over something that somebody else had written: what stood there goes in first, by its own name.

A change can still be [not sure](saving.md#how-it-works-now) when its worker answers. The window keeps the replies in the order they arrived, even at Close. Whoever made the next change had read the file, and a whole reading has too: when our bytes stand there, or every line that we changed, it came, and is kept as its writer's. A line that somebody else put directly below ours before anybody looked hides it: nobody can tell then who wrote both (`has_change`, #1101), and both are another program's. The old bytes decide nothing in a reading, for it can still come. Anything else ends our claim, but not what we had read before that write: those words did stand there and are kept as nobody's of this program. Keep the two changes separate.

A reading already under way may have seen either version. The [rule for a save during a reading](https://github.com/hmdfrds/workspace/issues/1135) leaves that page for the next look. Once a whole reading can answer, it settles what is not sure before the versions go into Git. A failed read settles nothing. If Git then refuses the versions, keep the answer for the next try. What was written meanwhile is then put behind the refused changes once more, and the borders between them stay: a confirmed write without a receipt is joined to no typing on either side, and typing that was ended, because an old version goes back, is joined to nothing after it, also when Git had it at that moment (`Stage` in `pkg/history/plan.blood`).

[Why this order](https://github.com/hmdfrds/workspace-evidence/blob/49def77e82459d717311b153760199dc034b3f3c/docs/design/trials/1235-next-look/earlier.md). When the program ends before the answer, `written.json` still has the names of the bytes before and after, so a page that holds just those is known as ours at the next start (#1288). When the person and the AI wrote by turns, it has the words in between as well, and the rule holds after a kill too. A version overwritten before we could see it may be lost to History. Identical bytes left by somebody else look the same.

## Measured

The whole work of the worker in the finished program (release build, made-up pages, one run each, 2026-12-25), and looking at one page of 300:

| | 300 pages | 2,000 pages |
|---|---|---|
| the first time | 456 ms | 3.2 s |
| nothing is new | 65 to 70 ms | 165 to 171 ms |
| one changed page | 182 ms | 283 to 287 ms |

| | 300 entries in the store | 10,000 |
|---|---|---|
| the list of a page | 22 to 24 ms | 256 to 300 ms |
| a difference, an old text | 15 to 19 ms | the same |

The scripts: [trials/wiki-history](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/wiki-history).

## The options, and why this one

| Option | Why not |
|---|---|
| SQLite | a second copy of the same words, which can differ from the files, and a comparison of our own |
| `.git` in the folder | the chat, see above |
| the snapshots of opencode | only for what the AI does, and only in a folder that is a git project |
| copies in `Deleted` | no names, no list; many files with nearly the same words |
| `git add` and `git commit` | four programs for each entry, and an `index.lock` that stays when one is killed. With `fast-import` several entries become visible together or not at all |
| **git in `History`** | taken. The price: git must be installed, which the app needs anyway for projects (`README.md`) |

## States

- **The store:** not there (it is made), being made by another window (tried again at the next look), ready, busy (another window was faster: `fast-import` refuses, and the next time everything is kept), broken, or the name `History` is taken by something else (said where the history is shown; writing pages goes on, and what waits is tried again at each look).
- **What is known of a page** (`pages.blood`): nothing (at the start, or it is too young), or its time, its size and the name of its words. Known only counts while the store holds these very words: a store that was lost gets every page again.
- **A page:** as kept, changed by you, changed by somebody else. Not allowed: from "changed by you" to "changed by somebody else" without keeping yours first.

## The tests that would break it

1. You type, and before the minute is over the AI writes the same page: two entries, in this order, with the right names.
2. A tag gets another name in many pages while the history reads them: every one of them is by you (`app/history_tests.blood`).
3. The person's own git settings ask for a signature, a hook and other line ends: a version comes back with the same bytes all the same.
4. The program is killed while it writes into `History`: the pages are whole, and the next start goes on.
5. The power goes while `History` is made for the first time: it is whole or not there, and the next try makes it (`begin_tests.blood`).
6. No git on the computer: pages are written as before, and "History" says why it is empty.

The others are in `pkg/history/history_tests.blood`.

For "Old versions": the AI writes a board that is not open while you type on a page. The old board comes back, your words stay, and the list shows three changes with the right names (`app/past_tests.blood`).

## Not in it

- Pictures: the daily copy keeps them ([backup.md](backup.md)), and they would make the history large.
- Getting rid of old versions, a copy on a server. Passwords are taken out before a page is saved (#169).
- Ctrl+Z for a file that is not open in the wiki. Its version before is one click away in the list.
