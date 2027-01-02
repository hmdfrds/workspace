# Saving without waiting

Issue [#938](https://github.com/hmdfrds/workspace/issues/938). Built in every place; the last table names them.

## What was wrong

The window wrote the pages itself, between two pictures. A page is on the disk when the disk says so (a flush), and on a busy disk that took up to four seconds. So long the window stood still, and letters typed in that time were lost: 18 of 395 on a disk that takes three seconds for every tenth write.

Measured in the finished program ([all runs](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/938-disk)), the longest time without an answer while somebody types:

| The disk | on the wiki, before | with the keeper | on a day, before | with the keeper |
|---|---|---|---|---|
| as it is | 24 ms | 2 ms | 30 ms | 2 ms |
| every third write takes 3 s | 3,031 ms | 8 ms | 3,032 ms | 2 ms |
| every write takes 3 s | 6,029 ms | 3 ms | 6,026 ms | 6 ms |

Worse than a letter that is lost is one on another page: whoever went to another day while the window stood still had 17 of 36 letters on the wrong one. Now none.

## How it works now

```mermaid
flowchart LR
  P[somebody types, moves, deletes] --> W[the window shows it at once]
  W -- "wish 7, with the words" --> L[one line]
  L --> K["the keeper: the only one that writes these files"]
  K -- "receipt 7" --> W
```

- **The window writes no page of the wiki, no day and no task.** What somebody does stands on the screen at once. It goes away as a wish with a number, together with everything that is needed to do it (`pkg/wiki/given.blood`, `pkg/today/change.blood`, `pkg/tasks/given.blood`).
- **One keeper for each area does its wishes, one after the other** (`pkg/wiki/keeper.blood`, `pkg/today/keeper.blood`, `pkg/tasks/keeper.blood`). They live with the worker for files (`Keepers` in `app/behind.blood`), and the window has none: a function that writes says `needs { std.sys.Fs }`, and `State.on` does not.
- **A receipt says what became of it.** Is the page still as it was sent, then it is saved. Was more typed, then the rest goes next.

```mermaid
stateDiagram-v2
  saved --> unsaved: typed
  unsaved --> out: a pause, or something needs the words
  out --> saved: the disk took them, nothing was typed since
  out --> unsaved: the disk took them, more was typed
  out --> unsaved: the disk did not take them. A line says so, every look tries again
```

Eight rules hold it together. Each has a test in `pkg/wiki/given_tests.blood`, `pkg/today/keeper_tests.blood` and `pkg/tasks/keeper_tests.blood`, the one about passwords in `app/secrets_tests.blood`, the one about the screen also in `app/sleep_tests.blood`.

| Rule | Why |
|---|---|
| While words are out, `known` is what was **sent** | Two saves can follow each other without waiting. If the first was refused, the keeper still knows what the file held (`files.Stuck`) |
| A pause sends nothing while words of this page are out, and neither does a look at the files. Only what reads the file does, as a message to the AI (`pkg/files/why.blood`) | However slow the disk is, one save for each page waits, with the newest words |
| In the wiki, what was touched here since a look was asked for stays as it is here, and the rest of its answer counts (`State.since`). For a day and the tasks the whole answer from before a change is thrown away | There is one line, so whatever stands behind a wish finds it done. An answer that is thrown away as a whole never comes for somebody who writes more often than a look takes (#1158) |
| An answer that changes nothing on the screen draws nothing (`State.unseen` in `app/front.blood`) | Each message lays the whole page out again, and one comes after every save: a letter on a long page cost a quarter more |
| What a click changed on the cards is told to the menu in the next turn (`State.arrange` in `pkg/tasks/card.blood`), and who wrote a page is noted in every turn (`State.gather_acts`) | Both hung on the answer of the disk before. Now that a quiet answer draws nothing, the menu showed a task that was done until the next look, and the history took a change for one of another program |
| What needs the words waits for the flag behind them, never for a clean page | Somebody who types on would hold it up for ever (`app/kept.blood`) |
| Words leave the window only after the passwords are out of them | What a message wants is noted (`Want`), then the program puts passwords into the vault (`State.seal`), those on the open page and those on every page that is still to be saved: it can have been left in the same turn. Only then `State.work` makes the wishes |
| What the disk refused is said with the reason when it is full, and else with the page as the person knows it, never with the file that is made beside it (`files.reason`, `pkg/files/reason_tests.blood`) | On a full disk the line named a file with a number for a name, and nobody could know what to do (#1062) |

**A look at the wiki gives way, and so does the reading for Search.** With 5,000 pages that nobody has read since the computer started, one look takes half a minute, and a save behind it waited so long ([#1158](https://github.com/hmdfrds/workspace/issues/1158)). So a look is no job that runs to its end. The worker holds it open and reads one folder or one file between two jobs (`files.Reading`, `work_behind` in `app/behind.blood`):

```mermaid
stateDiagram-v2
  quiet --> open: the window asks
  open --> open: a job, if one waits. Then the next file
  open --> quiet: the last file. Only now the answer goes
  open --> [*]: the window is gone
```

- A save waits for one file, or for one of two jobs of the wiki that are no row of files and stay whole: `seen.json`, and a change of the order. With 5,000 pages each takes about 45 ms, at most 53 ([measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1158-search-and-saves/README.md)); over 100 ms they would be cut too. And as one file follows each job, a line that is never empty cannot keep the look from its end.
- **Nobody sees the folder in one moment.** So the window keeps a list, `since`: filled by each wish, by each file that another job of the line wrote (`files.Act`), and by a page that was read alone. Each entry has a number that counts up, and each question keeps the number at which it was asked. What was touched after the question stays as it is here: its words, a board, the order, a page that was deleted or is new. A page that the window does not have yet is taken all the same, unless it was deleted here: from the click on, whatever the window hears about it in between. The next question reads these files once more. A page that Lead shows is read alone, in another line than the saves, and its answer follows the same rule with its own question (`State.take_page`).
- **The news waits for the same look.** Whether a file on the list is another one than you saw last is judged with the next look, and until then nothing is told about it. The window can hold words that the answer does not know, or the other way round. So leaving a page takes as seen what the last look noted as news of it, word for word (`Told`, `pkg/wiki/seen.blood`), and not what stands there by then.
- **The answer names only what is different**: pages with other words, and what is gone. The times of the files stay with the keeper. A look in which nothing changed builds no list and goes through no page. Behind something that was done here the next look goes through all pages in the window, for a save can have taken words of somebody else in; what that costs with 5,000 pages is not measured (`app/years.ps1` measures a program at rest).
- **What was seen the last time comes first, as an answer of its own** (`wiki.Msg.Past`). A window that closes before the first look is over has it then, and waits for no reading of all pages. Otherwise the own words of the last minute would be told as somebody else's at the next start.
- **Search reads behind the look at the wiki** (`SearchReading` in `app/finding.blood`): a file for each step, then the order of the pages in one step, then one page made ready for each step. What is typed goes to the disk before it, also behind a save that is still on its way, or a word of the page that one comes from would not be found. Two kinds of pages are found with the words that the disk has: one that is held back because it may hold a password that is half typed, and one whose new words the disk refused. The message that opens Search only notes this wish: the save comes in `State.work`, when the passwords are out of the words. When Search is opened once more, the new reading takes the place of the old one: nobody waits for that. The pages come from the disk and not from what the window holds. The council left that to a measurement: with 5,000 pages all was there 1.6 s after the letter on one core, in the middle of five, and the limit for the other way was 1.9 s. Right at a start it took 2.5 s, once.
- Everything that can happen, before each step of a look and with its answer in time or late, is one test: `pkg/wiki/between_tests.blood`.

Zed lets what a person does go before the next folder of its scan (`worktree.rs`:5451), SQLite copies a database in steps between which others write ([Online Backup API](https://www.sqlite.org/backup.html)), and a snapshot of Debezium lets the log win over what was read ([incremental snapshots](https://debezium.io/documentation/reference/stable/connectors/postgresql.html#postgresql-incremental-snapshots)). Days and tasks still read in one go.

**The flag.** Several areas write files, and all of it goes through one line with one worker. So nobody counts receipts for each area. Behind each batch in which somebody did something goes a flag, and when the flag is back, everything before it is over, whether it worked or not (`app/kept.blood`). A PostgreSQL client knows the end of a pipeline in the same way: it counts the answers to its Syncs, and "counting command completion responses is unreliable" ([protocol flow, "Pipelining"](https://www.postgresql.org/docs/18/protocol-flow.html), read on 31 December 2026). What the program only remembers for itself, as who wrote a page and what was seen, gets no flag: nobody has to wait for it. An area that is moved later only says which of its jobs a person waits for.

```mermaid
flowchart LR
  A["words"] --> L
  B["tag gets a new name"] --> L
  C["passwords go out"] --> L
  L["one line, one worker"] --> F["flag 7"]
  F -- "7 is back" --> G["the message to the AI goes, or the window closes"]
```

**What waits:** the history of a page, an old version that goes back, and a message to the AI, for the AI reads the files. It waits for the flag, and that comes back after a refusal too: a page that another program holds open does not keep the AI waiting, and the page says that it is not saved. If the window closes first, the message is back in its field.

**What needs no wait:** a tag that gets another name, and old passwords that go out of the notes. They stand in the same line, so they find the words.

**A changed board** is shown at once and goes the same way (`app/boards.blood`): the worker puts the change into the newest text of the file, for an AI may have written in it. Until the answer comes the window does not look at the file, or the board would jump back.

**An old version that goes back** goes over whatever the file holds by then, also when an AI wrote it a second ago and the window has not read that yet. The history keeps both, so no copy is put beside it. **Put words back** on a task is different: it changes the page that is open, so it is saved like typed words, and what another program wrote in the same line meanwhile is kept beside it.

**Two edits to the same line.** The other version gets a name such as `24 (2).md` before the page changes. If another program got there first, Workspace takes the next name. After the slow part of the save it checks both files again. It starts over if either changed, and removes a spare copy only while it still holds exactly the bytes put there. A writer can still come between the last check and a rename or removal ([#1075](../../pkg/files/place_tests.blood)).

A new task and a copy both get their names as complete files. On Windows a hard link gives the finished file its name. When the volume cannot make links, the program asks for a copy that refuses an occupied name. On the [Windows share of a Linux](../../pkg/shares/copies_tests.blood), `pkg/shares` does this with `MoveFileExW` on a file in the same folder. It leaves out `MOVEFILE_REPLACE_EXISTING`. The page waits for the copy to be flushed.

**Who gets a spare name.** [The same rule](../../pkg/files/spare.blood) gives a name to a recovered page, a damaged file, an older deleted task and an older picture. If another writer got `plan (2).png` first, even for an empty file, Workspace tries `plan (3).png`. A notice or a history entry names the file that was made.

[Deleting a second task with the same name](../../pkg/tasks/deleted_tests.blood) leaves the older task in place until its copy is safe. The new one then takes its place in one move. A refusal can leave an extra copy. There is no step that moves the older task back over a new arrival. When putting a damaged file aside, the original moves over its own checked copy, so even a last write to the original goes with it. The same short gap between checking and renaming applies here.

[Recovery](../../pkg/files/spare_tests.blood) keeps each refused entry in its own list, including the last attempt. A spare whose final flush failed can go only if the list still holds the entry and the spare still holds exactly those words.

An old day, an old task or old notes of the map go back in the same line (`write_again` in `app/past.blood`), and every area reads its files again when the answer is there. Before that a look would still find the new text.

**The end.** The window stays until the disk has every word (`app/leaving.blood`). On a disk that works nobody sees it: a save takes 3 to 5 ms in the middle.

```mermaid
stateDiagram-v2
  open --> checking: the cross
  checking --> open: Keep editing
  checking --> leaving: the vault has all passwords
  leaving --> gone: the last flag is back
  leaving --> gone: "Close anyway"
  gone --> [*]: the workers finish without a window
```

- Once the passwords have names, and the vault has what was decided in Secrets ([secrets.md](secrets.md)), a save still waiting after 1.2 seconds says "Saving 2 pages", with the button "Close anyway". Enter and Esc are not the button: whoever is still typing must not press it. Both are from VS Code (`nativeTextFileService.ts`:64-76, `window.ts`:512-535).
- **Somebody signs out or switches the computer off.** Windows asks each window first. Workspace says no, with the reason "Saving your pages", and closes as after the cross; Windows then goes on by itself (`pkg/desktop/session.blood`). When it takes about a second or longer, Windows shows the reason with "Sign out anyway" and "Cancel". Before, the window said yes and was ended at once: in a real sign-out 3 of 20 letters were lost on a quick disk and all 20 on a slow one, and now none (workspace-evidence, `docs/design/trials/938-session-end`). To say yes and to hold the next answer until all is saved, as Chromium does (`BrowserProcessImpl::EndSession`), was tried too: the thread of the window stands still meanwhile, and ours is the one that gives the last words away. Whoever ends the session by force still loses what was typed since the last save.
- It waits for what a person did to the pages, not for all work: a copy for the backup or a project that hangs needs no window. For that the program waits afterwards, and gives up when nothing was finished for 75 seconds (`app/crew.blood`).
- Words that the disk refused hold nobody up when they stand in the list: the next start saves them. When the disk refused the list too, as a full one does, the window says that they are not saved, stays, and tries again every two seconds.
- What was confirmed in the same moment as the cross is done too: a note for Today, the reason of a task, a new name for a tag, an old version that goes back. A turn of the window and its end call the same two functions for it (`State.take_in` and `State.change_files` in `app/work.blood`). With a list of its own the end forgot the note: Enter and the cross in one picture lost it, 3 times of 3. A password in the note itself still keeps the window open. A plain note can wait in memory with the rest of its day.
- After "Close anyway" the workers go on with what they were given. An old version that still waited to go back does not go back; it stays in the history.

**Words that the disk refused** stay on screen. Each keeper tries to put its words for each page in a separate file such as `unsaved-…-Wiki.json`. Two writers can have different words for the same page. History cannot recover what has never reached a page, so putting back an old version must wait.

**A picture** has no lock and gives out no address. After [the scene is set](../../app/scenes.blood) the window only draws. It [ends](../../app/main.blood) when the renderer finishes, without saving or waiting for someone to finish the entry shown in the picture. The [Windows test](../../app/picture-exit.ps1) draws a page with unsaved words, one with an unfinished password and the prompt at Close. Its [file worker](../../app/picture_files.blood) can read the pages and answer every request, including the reads that usually put a damaged file aside. It cannot repair a draft, save a visit or publish a list of lines. History and backup stay off. This is a rule for the file worker. A program started by a demo script has its own access.

**When typing comes first** ([#1102](https://github.com/hmdfrds/workspace/issues/1102)). One worker takes the waiting files and then reads the day that was current at startup. The editor can already take letters. After half a second a line above the page says so; said at once it would push the page down and up again at each start. When the day comes, its words go in front in [one insertion](../../pkg/markdown/page.blood) that moves the caret, the selection, Undo and Redo. A word still being composed or a password that needs a name waits in that editor. The combined page passes the same checks before saving. Undo stops at a step that could expose an earlier password as plain text in the new context. A late reply belongs to the opening day, even past midnight.

Typing and Close answer during that read. All other work waits for it: Tasks, the Wiki, Search, the chat and calls from a terminal get their data afterwards, for recovery has to be through before anybody reads.

The [list of days](../../pkg/today/boxes.blood) waits for that first answer. A list arriving before the first save can still mention the old page. While only the new words are visible, a box cannot make a task and Ctrl+Enter sends nothing. Enter in a quick note leaves it editable and asks you to try again. Esc still closes the note. Once the page is whole, these actions use its actual lines.

| What the keeper knows | What it may write |
| --- | --- |
| The first read is still out | Nothing yet for this day. Close waits. After 1.2 seconds it offers Keep editing and Close anyway, which leaves out what was typed since the start, and says so. A password that was decided in Secrets goes to the vault meanwhile; refused, it holds the window as always. |
| The read failed | Only the new words, marked `after` in the recovery file. Another start can add to them. |
| The day is missing from the list | Check its exact name before treating it as a new page. If that check fails, keep the new words separate. |
| The original is now known | Write the original and the complete safe edit to the recovery file first, if it held only new words. Then save the day. |

An [example and comparison](https://github.com/hmdfrds/workspace-evidence/blob/44fe3c969069e63d4b3276ac683dbc2e9ba1935b/docs/design/trials/1102-first-day/debate.md) show why the order matters. Five letters already there and five equal ones typed at startup must make ten. [The earlier program](https://github.com/hmdfrds/workspace-evidence/blob/926b8745b665f7578b8febc351fc296782c7393c/docs/design/trials/1102-first-day/refused.md) recovered five in all three trials. If the program stops after saving the day, recovery must keep ten. [Tests](../../pkg/today/first_tests.blood) stop it between writes.

**Who takes the file** ([#1101](https://github.com/hmdfrds/workspace/issues/1101)). Only the window holding `open.lock` recovers pages and linked boxes at startup. A [second start](today.md#6-where-each-fact-comes-from) waits before reading any of them. Even a [later click](https://github.com/hmdfrds/workspace/issues/1197) on an unrelated task could otherwise take a waiting box. If the folder cannot be read at startup, the window says to reopen it. A later look cannot safely replay recovery over an open editor. Each time a keeper changes or retires a recovery file, and before startup reads the first page, [one move](../../pkg/files/unsaved.blood) takes the file under a fresh name beside it. Another writer can use the old name immediately. Even a second file with the same bytes must stay. Reading again just before removal [lost all five replacements](https://github.com/hmdfrds/workspace-evidence/blob/506d2b68d199a7cf6e1a629d67c249c1a39b7659/docs/design/trials/1101-recovery/comparison.md).

The keeper remembers the bytes it published and the last attempt the disk may have taken. It leaves other bytes for the next start. A cut can leave an empty reservation. A taken file still has a recovery name, so a later start finds it. A list with several pages keeps the rows that failed, including every earlier attempt. A linked box waits when the list of files moves or cannot be read.

If a completed list cannot be removed, the keeper tries to leave it empty. This prevents a second copy at the next start. If the disk refuses both changes, the old list stays and a conflict can leave an extra copy. Two lists for the same page do not tell who wrote last. The [same rules as for the wiki](wiki.md) keep the words of both. An insertion repeated with more lines at the same place appears once.

The fresh name is private during the move and cleanup. A program that finds it and edits it between a final check and the system call can still win that race. Blood’s directory sync does nothing on Windows. The simulated power cuts in [claim_tests](../../pkg/files/claim_tests.blood) cannot prove what survives a real power cut on Windows.

**A disk that did it and says no.** The server of a Linux stops in the middle, and nobody can look. So each try is remembered, and when the page can be read again it is found there, line by line, also when another program wrote in other lines meanwhile (`Unsaved.known_in` in `pkg/files/unsaved.blood`). Without that a tick that somebody had taken back came again, and nothing was said. The random test found it: 3,000 orders each for the wiki, the days and the tasks, and now no page is put beside another in any of them.

**A write with no answer** ([#1235](https://github.com/hmdfrds/workspace/issues/1235), [#1288](https://github.com/hmdfrds/workspace/issues/1288)). Whoever wrote knows whose the change is, and the disk says later whether it came. So it is told at once and in its place among the others, with the exact bytes on both sides, and marked as not sure (`files.Act.sure`). Nobody keeps it back until somebody can look. The [history](wiki-history.md#the-rule-that-matters) and the news of the wiki settle it with what is read next, by one function (`files.arrived`).

```mermaid
stateDiagram-v2
  state "not sure" as open
  state "came" as came
  state "never came" as never
  [*] --> came: the disk took it, or a look finds it
  [*] --> open: the disk said no after it was asked for the name
  [*] --> [*]: refused before that
  open --> open: nobody can look, or the old bytes stand there
  open --> came: our bytes, or every line that we changed
  open --> never: anything else, or the next change is made on the old bytes
```

- **The old bytes prove nothing.** A Linux whose disk stood still for ten seconds said no, showed the old words, and did then what it had been asked for ([measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1288-who-wrote/late.md)).
- **Only a name that was asked for can still come.** The new page is made and flushed beside the old one before that, and a disk that stands still refuses already there. So at most one change of a page is on its way, and of many tries in an hour one page waits in the memory.
- **Nothing is made equal before it is compared.** Another mark or other line ends are other bytes, and another program put them there ([why](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1235-next-look/debate.md)). Only the wiki, which has no bytes, compares the texts that it shows.
- No try is made again because of this. The same try once more, every 20 seconds, is nothing new: nobody wrote, and no mark and no page is read or written for it.
- **History does not wait for it.** It opens with what git has, and the change comes when it is decided.
- **When the program ends before it is settled**, `written.json` says by its name what the page would be (`files.Mark`). It holds one step for each place where git or the page can stop: a change of hands, a refused write, and what git is given. The next start walks from what git has to what stands there. When it lands later it is known whose it was, and when it never comes the mark fits nothing. The steps stay until git has them, also over several starts (the limit stands below), and that of a refused write as long as the page is as it was before. The marks are written after every save, as the last thing before the window goes, for a worker can take a minute longer, and once more when an answer came after that. While the window waits for a disk that refuses they are written too. A file of refused words tells the history nothing any more.
- **The person and the AI by turns.** Whoever writes second goes over the words of the first, and then they stand nowhere. So the second step has them too (`files.Mark.words`), and the next start makes two versions, each under its writer, as it would have been without the end. Those who cannot be told apart, because the bytes are no text, are nobody's of this program ([the rule](wiki-history.md#the-rule-that-matters)). Considered: all of it to the last writer (then the words of the AI have the person's name) and to nobody (then a change is another program's that no other program made). The price: until git has them, mostly one to five minutes, `written.json` holds a copy of the page for each change of hands. It lies beside the page itself. Where there is no git, or its store is damaged, nobody ever takes them. So the copies go after ten refused looks, and a password that left the page does not stay in them. The step keeps its names, for a git that comes back after an hour still needs them: whoever wrote alone keeps their name, and two by turns are another program's, as bytes that are no text. After 1,000 refused looks, two days of work, the step goes too, so that the file stays small (`COPIES` and `TRIES`, `pkg/history/history.blood`). Starts alone do not count, for a program that is closed at once asked nobody.

[Two designs, a critic and 115,680 orders of events](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1288-who-wrote/critic.md): a change that is told once it is decided came behind newer ones of other pages in 1,920 of 44,064 orders, one that is told at once in none.

**A move with no answer** ([#1328](https://github.com/hmdfrds/workspace/issues/1328)): a page or a task goes into `Deleted` or comes back out of it, and the disk says no. It is told at once like a write, as its two halves, each with the other name (`files.Act.to`, `from`). One name alone proves nothing, for another program can take the page away, or put the same words somewhere. So both are looked at, and both halves are decided by the same look at both names (`files.landed`):

| At the old name | At the new name | The move |
|---|---|---|
| the page | anything | can still come |
| nothing, or other words | the page | came: it is by whoever asked for it |
| nothing, or other words | something else, or nothing | never came: whatever is different is another program's |
| nothing, or other words | the page, and the same words lay there before | nobody can tell, so it is another program's |

- **What this program did later counts before the disk.** Whoever writes at one of the two names has read what stood there (`files.moved_by`). So it is known whose the move was also when the page was written anew at its free name, or was brought back, before anybody looked.
- **A move can stay open for hours,** and another program can write at the new name meanwhile. Each look gives that to git, and then the move begins there: it would find what lies there now (`undecided`, `pkg/history/plan.blood`). Else every look would say again that somebody took it away and put it back.
- Two moves of one page, there and back, are two moves. Only the step right behind a half is its other half, for both are told at once.
- The history has both names in its reading, but it goes through one folder after the other, and the disk can do the move in between. Then the page would be at neither name, or at both. So the names of each open move are read once more behind the reading, the old one first: what is gone there and not at the new one never came. When both have the page, the old one is read again (`look_again`, `pkg/history/pages.blood`).
- The wiki does not read `Deleted`, so its keeper looks at the two names behind each reading (`Files.moved`).
- At the next start `written.json` has both names too (`files.Mark.other`), and a step that was not done leads nowhere.
- **One case decides them apart.** Somebody wrote at one name since the pages were read, so what the reading found at the other one is older than that and does not count. The newer version cannot wait, so the half before it is another program's at once. The other half is decided by the next look and can then be yours. Considered: to close both at once. Then the history would be wrong twice instead of once.
- **When nobody can tell, it is not ours.** That is so when somebody wrote at the old name while the new one could not be read. The news of the wiki then only say that the page "was taken away, and is back with your words", which is true either way.
- Considered: one record for the whole move. Then everything that asks for a page by its path (the history, the marks, the news) would have to know of moves, now only what decides does. And: to ask the disk again and tell the move only once it came. Then it stands behind what was written meanwhile, as above.
- A move that is refused before the disk was asked for the new name tells nothing, for nothing can come. When an older page of the same name lay in `Deleted` and the move lands late, it lies over that one. Its words are in the history, as before.

**Tasks.** A task is changed by the person, by an AI, by the box on its day and by other programs. So the keeper alone knows what the files hold, and each receipt brings every file that is another one since the last receipt (`pkg/tasks/keeper.blood`, [tasks.md](tasks.md#who-writes-the-files)).

- What an AI asks stands in the same line, behind what the person did. Its answer comes back with a receipt, and its change is one step on the open page, so Ctrl+Z takes it back.
- A task is given to the AI only after a look behind its words: the file has to hold what the person saw.
- What the AI shows is a copy that gives no wishes. It hears the news of the files, and no answer that belongs to somebody at the door.

**A click on a card** changes a task and the box on its day. The card shows it at once. The keeper first writes down which boxes wait, then it changes the task, then the day gets the click (`pkg/tasks/linked.blood`, `pkg/today/linked.blood`). If the list cannot be written, the click goes and what was typed since stays.

**A note on the map** is one line of a page in which an AI writes too. So the window gives away the changed line and not the page (`pkg/map/keeper.blood`), and the answer is the page as it is by then. Changes that are still on their way are laid over it, or a note that was just written would be gone for a moment. A look asks the same keeper in the same line, with no change. A note that the disk refuses can wait in `unsaved-…-Map.json` for the next start.

**The draft of the chat** goes away as a whole, with everything that was sent and is not confirmed (`pkg/chat/keeper.blood`). [Each conversation has a keeper and a file of its own](conversation.md#one-file-for-each). One draft waits for a slow disk, the newest.

- What the last time left comes back with a receipt. Only the window can put it together with what was typed meanwhile, so until it has heard of these words nothing goes over the file. A draft that was given before that says so itself (`Keep.heard`).
- When the disk refuses, the keeper puts the draft into the file beside it, `Chats/lead.recovery.json` ([agents.md](agents.md#2-chat)).

**A message to the AI** must be in the file of its conversation with its ID before anybody sends it, or it could be lost or go twice. So Enter puts it into the same line, behind the pages, and the flag behind it says that both are through (`pkg/chat/sending.blood`):

```mermaid
sequenceDiagram
  participant P as somebody
  participant W as window
  participant K as keeper
  participant O as opencode
  P->>W: Enter
  W->>P: the message stands in the conversation, the field is empty
  W->>K: the pages, the draft with the message, a flag
  K->>W: receipt: the file has it
  K->>W: the flag
  W->>O: the message
```

Refused, disconnected, paused or closed before the last arrow: the words are back in the field, or above it when something else stands there, and nothing went out. An outbox does the same between a database and a message broker: first the message is saved with the change, then somebody sends it ([Transactional outbox](https://microservices.io/patterns/data/transactional-outbox.html), read on 31 December 2026).

**Which chat it is** stands in `chat.json`, beside the texts that this program wrote for the AI. At the start and after a click on "Connect opencode" the worker reads the file and writes these texts, up to six files with a flush for each (`prepare` in `pkg/opencode/setup.blood`). Until it answers, the chat says "Connecting to opencode". Each question has a number, and only the answer to the last one connects (`app/host.blood`): a click can come while a look has asked already, and following one chat twice would begin it anew.

**What is only read** can keep the window waiting too. The PATH of a person can name a drive that is gone, and Windows then waits 21 s (measured on 30 December 2026). So a worker looks for opencode before its screen is started (`app/terminal.blood`), and reads the photos on the boards that are copied (`app/sending.blood`). A pasted file keeps its name when that is free. For that a worker lists the folder `Pictures` with each look (`app/pictures.blood`), for the link has to stand on the page at once. What came there since the last look is never overwritten: the picture then says that it could not be saved.

**The boards in sight** are looked at four times in a second, for an AI may draw in one of them at any moment. The window asks for all of them at once, and asks again a quarter of a second after the answer, never before it (`app/boards.blood`). So a slow disk gets fewer questions, not a line of them. An answer that was read before a hand changed the board is dropped, for the change is still on its way to the file. An answer in which nothing is another one draws nothing.

**Settings** are one file that everybody may write in: an editor, Workspace, the AI. So a click goes away as what is to be changed ("this folder too"), and the worker makes it in the text that it read a moment before (`pkg/settings/keeper.blood`). The page shows it at once.

- A theme and the sizes replace what somebody saw as they chose. So they go with that, and are refused when the file holds something else by then. One of each is out at a time, and the next choice waits for its answer: else our own writing would look like that of somebody else.
- A click that the disk refuses is dropped and said, unlike words. It can be made again, and nobody wrote it.
- Only the first reading, before there is a window, still waits for the disk. It shall not open dark and turn bright.

**Secrets.** Every click goes to the worker, also the reading ones (`pkg/secrets/keeper.blood`). Its answer brings all names and details as they are by then.

- The value for "Show" and for the clipboard comes with the answer. Whoever pressed "Hide", went to another place or asked for another one meanwhile does not get to see it.
- A new name goes into the vault first, and only then into the notes. When the vault refuses it, no note is changed.
- What was typed into the form of a secret is there again when the disk refuses it. For a new password the form opens with a click and not by itself ([why](secrets.md#when-an-agent-needs-a-new-secret)).
- Looking through notes for old passwords does not stand in the line: it can take long, and any folder can be typed for it.

**A password still being written** ([#1110](https://github.com/hmdfrds/workspace/issues/1110)) holds the whole edit in memory. Enter, leaving the page and closing the window all keep it there. Only the affected page waits. A different day can save while this one is off screen. No new version of the held edit reaches History, a recovery file or a message.

- The [Markdown reader](../../pkg/markdown/reader.blood) checks each line with the rules for opening a password. A code block, an inline code sample, a SQL join like `a || b` and a heading like `||Name||Role||` keep their meaning. Opening an existing page to read it asks for no edit.
- **Go to line** looks up the edit again and puts the caret at the place that needs the missing bars. Esc at the cross returns to the place you left. The same choice works for a title, a note on the Map and the chat. If the person finishes one of two entries, the other still waits. A Wiki title set aside by **Go to line** comes back with Ctrl+N. If the title itself has an unfinished password, a click on another page leaves the title under its original parent. Esc in the title still cancels it.
- Ctrl+Enter checks the selected lines in their original page and again as one message. Dropping a heading sign or reading a code fence in two pieces can change which words count as code.
- When the [line for Today](today.md) is in front, **Back to note** keeps its words. Enter adds a plain line to the day, including one that is waiting in memory. The field still refuses a password of its own.
- The window checks the text again before it becomes a title, a copy, a message or a restored version. A save already on the way can finish. Its reply cannot release a newer edit. A crash can lose changes made since the last safe save. Versions made before this rule stay as they were.

**A password between bars** must have a name before a page, a recovery file, a history entry or a message can leave the window ([#1095](https://github.com/hmdfrds/workspace/issues/1095)). The [file worker](../../app/sealing.blood) takes one value at a time. Between two pictures and at the cross the window asks the same question.

```mermaid
stateDiagram-v2
  ready --> keeping: a password stands in the text
  keeping --> ready: replace the value with its name
  keeping --> waiting: the vault refused it
  waiting --> keeping: two seconds have passed
  waiting --> ready: the value was removed
```

- The window still draws, takes keys and hears the workers. Copy and Paste use the clipboard in the turn of the key, even while the vault refuses. Saves and messages wait. A message that the vault refused goes back to the chat, above the field if a later draft has taken its place. A retry never sends it. A [copied password](../../app/clipboard.blood) still expires after 90 seconds, also while the window waits to close.
- At the first reading, including a paste, each recognised password gets [its own place](../../pkg/markdown/pending.blood). Keystrokes, Undo and Redo carry that place with the words. A letter beside the bars leaves the value protected. Removing it releases the wait. A delayed answer needs the same place and the same words. A replacement keeps the retry time. A new wiki page and a new task get the name in the title before it becomes a page. Editing a title during the wait takes back that Enter. Each field keeps the positions through the edit, including the title of a part of a task. A late answer has no place in the next title. The Wiki gives the keys to the new page and Ctrl+N gives them back to the previous page only while the title still has them. F6 to the chat keeps the next letter there. In a run of bars, the last two close the word. A new bar can make a name that arrives a moment later belong to the wrong word, so the answer checks the end again.
- **Copy** checks the places the editor still knows before it takes a copy of a wiki page, also on a card the AI showed. If one still needs a name, the person can copy again once it has one. Waiting with the old text would send the value.
- The positions stay with unsaved pages even after the editor forgets their undo steps. Leaving a task and deleting it both retire the previous editor, even if it had the same words. The positions stay with the file through Delete and Undo, including between two replies. Each queued save has its own positions after the task header. In a Map note, Enter waits for the names before the words can become a single line.
- A [draft](../../pkg/chat/posted.blood) keeps its own number in memory as it moves from the field to the queue and back. A name goes only to that draft. A table heading with the same letters in another draft stays as it was. Nothing changes the words of a post that may already have reached the host.
- **Keep editing** takes back the close while the vault is busy or has refused the value. The connection and the terminals stay open. The button has the keys wherever it stands. Enter or Esc returns to the editor at the same place. Only Tab or the mouse reaches "Close anyway" beside it. While the panel is up, the hands reach only the panel. What the program [planned by itself](../../app/front.blood) goes on, the timers for saving too: everything it plans is marked where it leaves `on`, so no list has to know it. If the vault accepts all the passwords while the window is still closing, the last saves go out. Only then can **Close anyway** appear here. During the first read of the day it appears earlier (“When typing comes first”, above), for nothing may be written yet.
- Until the vault accepts the value the newest words can be in memory alone. A crash or a forced shutdown can lose them.

[Tests of the editor](../../app/secrets_tests.blood) · [closing and cancelling](../../app/leaving_tests.blood) · [the second draft](../../pkg/chat/kept_tests.blood).

**What was allowed.** Which scripts may run (`app/scripts.blood`) and which projects may push (`app/branches.blood`) are two files that only this person can open. Each is written by the worker, one version after the other.

- A script that was allowed or taken back is so at once. The file is for the next start.
- A push needs the version of the file that holds its choice, so nothing is sent while a choice is on its way. A line that was given after the click goes with it all the same: it waits in the same line.
- When a choice cannot be written, all projects wait, as before.

**What the program only remembers** is what somebody saw last of each page (`seen.json`, `pkg/wiki/seen.blood`) and who wrote the last words (`written.json`, `pkg/files/marks.blood`). Nobody waits for these.

- The worker reads both before the pages, the first time, and they come as an answer of their own. So the answer that brings the pages says what is new in them, the window has read nothing, and one that closes meanwhile loses nothing of it.
- What is done to the pages before that is laid aside, and taken in with it.
- Nothing goes over `written.json` before it was read: it says whose the words of a killed program are.
- Each of the two is whole every time, and one of it is on its way at a time. The next one has everything that came meanwhile. Before, each look sent one more, and a slow disk still wrote them when the window was long closed. The notes on the map that the disk refused are tried again by the same rule.

**The lines that the AI was given** (`conversations.json`) go away as a whole, one version after the other (`pkg/sent/keeper.blood`). Before, the window wrote them, and the list for the chat (`open-today.json`) after that.

- A line goes to the AI only when the disk has its number and its ID. So Ctrl+Enter waits twice: for the pages, then for that (`app/giving.blood`).

```mermaid
sequenceDiagram
  participant P as somebody
  participant W as window
  participant K as keeper
  participant O as opencode
  P->>W: Ctrl+Enter on a line
  W->>K: the pages, a flag
  K->>W: the flag
  W->>K: the lines, with number 7 and its ID, a flag
  K->>W: receipt: conversations.json has it
  K->>W: the flag
  W->>O: the line
```

- Refused, or the chat is another one by then, or the window closes: nothing goes out, the line says "not sent", and number 7 is kept for the next try.
- The same when the window closes, or the chat stops, while the page or its pictures are still on their way: then the line has no number yet, and says "not sent" too.
- The file keeps what did not go. So the line still says "not sent" after a restart, as a message does above the field of the chat. Nothing of it goes out by itself: only Ctrl+Enter gives it again (#1020). When the window closes before the file was ever read, it waits for that one answer, and then writes the line beside the others.
- A line that was sent and never confirmed, and a reply, ask the disk first whether it still has what they belong to.
- Another window can write this file too. The worker says what it found, and the window decides: it takes these lines in, or, when something happened here meanwhile, writes its own and keeps the others beside them.
- What the disk refused goes along with whatever is given to it next: a reply, a line once more, the look after 20 seconds at the latest, and the end. So nobody is turned away by a disk that is well again (#1017).
- Before the file was read, no number is given and nothing is written.

**When the disk refuses to delete a page**, the page is there again, with the words that were typed on it, and on the screen if nobody went elsewhere.

## What else was considered

| Idea | Why not |
|---|---|
| A layer below everything that says "written" and writes later | A refused save would count as saved, and the history would be told of words that are nowhere |
| Wait 50 ms, then say "not yet" and try again | Built and tried by the council: with a disk that stays slow nothing is saved at all, 5 of 487 letters in 482 turns, and each try leaves a file behind |
| Every save on a thread of its own | Two saves of one page can cross: the words were there twice |
| The disk side of an area travels with each job and comes back | Works, but then everything has to ask whether it is at home. The line gives the same order for nothing |
| One wait for everything, until all is saved | Going to another day would wait, and what is typed meanwhile lands on the old one |

The council of 31 December 2026 (round 1, in workspace-evidence under `docs/design/rounds/saving`) came to the same design from both sides. Four gaps that it found are closed here: the time limit at the end, the message that did not wait, the two other writers of wiki files (boards, old passwords), and the one list for refused words of all areas. The council wanted a second answer from the worker for every job, and a count of them. One flag for each batch says the same, and every job keeps exactly one answer.

In one thing this differs from the council: when the disk refuses a page, a message to the AI goes all the same. The council would put it back into its field. Then a page that another program holds for an hour would keep the AI away for an hour. Firda decides.

Others do it like this too: VS Code runs one save of a file at a time and keeps it marked as changed when somebody typed meanwhile (`textFileEditorModel.ts`, 1.151.1), and Zed takes a snapshot, writes it in the background and compares versions (`did_save`).

## Where it is used

| Area | State |
|---|---|
| Wiki: pages, order, boards put back | built |
| Boards that a hand changes, old passwords that go out of the notes | built |
| What was seen last and who wrote the last words (`seen.json`, `written.json`), also reading them | built |
| Today: typing, clicks, lines from other places | built |
| Reading the days | [One worker](../../pkg/today/first.blood) reads the opening day too. The window takes letters while it waits. |
| Notes on the map, also reading them | built |
| The last comparison of Changes (`round.json`), also reading it | built |
| An old version of a day, a task or the map that goes back | built |
| The draft of the chat, a message to the AI before it goes | built |
| Which chat it is (`chat.json`) and the texts for the AI, also reading them | built |
| Where opencode is, the photos on a board that is copied, what lies in `Pictures`: only read | built |
| Settings and themes, also reading them | built |
| The page Secrets, and a password for the clipboard | built |
| Which scripts may run, and which projects may push | built |
| Passwords that are typed between bars | built |
| Tasks: typing, clicks, new ones, what an AI changes, also reading them | built |
| Reading the boards in sight | built |
| The lines that the AI was given (`conversations.json`), and which of them stand open on Today (`open-today.json`) | built |

So the loop of the window (`run` in `app/main.blood`) has no right to the disk, and nothing that it calls has it. Whoever reads or writes a file there gets no program: the compiler refuses it ("this call needs `std.sys.Fs`, which the enclosing definition does not hold").
