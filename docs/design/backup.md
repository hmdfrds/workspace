# A copy of everything, once a day

2026-12-29, issue #18. Built in `pkg/backup`; the choice of the folder is `pkg/settings/backup.blood`.

```mermaid
flowchart LR
  W["Workspace<br/>pages, tasks, days, map,<br/>settings, History"] -->|"once a day, behind the window"| Z["2026-12-29.zip"]
  P["Pictures"] -->|"only what is not there yet"| Q["Pictures"]
  subgraph B["the folder you choose / Workspace of WORK-PC"]
    Z
    Q
    H["How to get it back.txt"]
  end
  Z --> K["the newest 7 stay,<br/>and the first of each of 3 months"]
```

## What one sees

![Settings before a folder is chosen, with the copy of today, and with a drive that is not there](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/backup-settings-18.png?raw=true)

"Backup" in Settings has one button, "Choose folder". From then on it says whether the copy of today is there and how large it is, or in red why not. When the folder lies on the disk of
the workspace, it says what that helps against and what not. When no copy could be made, a line above every page says so: from the second try on, and once a day. It is tried again
every ten minutes, so a drive that is plugged in later gets its copy.

Nothing is copied before a folder is chosen: the program cannot know which place is safe, and a copy that nobody knows of helps nobody.

## What has to hold

| | How | Test |
|---|---|---|
| A page that was damaged yesterday is whole in an older copy. This computer has lost its power, and files were full of zeros afterwards | one file for each day, never written over | "a page that was damaged since is whole in the copy of the day before" |
| Half a copy never counts as one | written beside its name, on the disk, and only then renamed (`std.sys.Fs.write`). Older ones go after that | "when a copy cannot be written no file has its name, and no older one goes" |
| A copy that lacks a page never counts as whole, also after a restart | "2026-12-29 is not whole.txt" lies beside it and names what is missing. It is on the disk before the zip. Every ten minutes the program looks whether one of these can be read now; only a copy that lacks less takes the place of the first | "a copy that lacks a page says so after every start, …", "a copy never takes the place of one that has more, …" |
| It can be brought back without this program | a zip, and a text beside it that says how, with the folder the pages were in; the program knows an unpacked copy as its own (#1133) | "the copy brings everything back into an empty folder, …" |
| The history is whole, although the program goes on writing | the order below | "the history is whole after …" and "a version that is kept, and a tidying up, …", with the installed git |
| A database is whole, although a program writes into it | it is read twice, with what belongs to it (below) | "a database that somebody is changing is whole in the copy, …", "a database that a program holds and that has no journal, …" and "what is copied of a database lay there like this at one moment, …" |
| What nobody thought of is in it too | everything is copied but a short list (`skips` in `pack.blood`) | the third one again: a file that nobody here has heard of |
| A drive that is not there makes no folder on another disk | the chosen folder is never made | "a drive that is not there is said and never made as a folder" |

## The history while it is written

`History` is a git store, and its files have to fit together. git adds what a mark points to before it moves the mark. So the copy reads the marks first, and everything else after them: what
they point to is there then. Two things follow from how git tidies up. The marks may lie in one file, `packed-refs`, so this one is read right after them. And a single object can go into a
pack while the copy is made. When something of the store was listed and is gone, all is read once more, at most three times.

This needs no lock and no word between the two workers. The first idea was that the worker of the history copies its own store; then one hanging network drive would stop the history.

## A database while it is written

A custom page may keep its data in an SQLite database ([pages.md](pages.md)). SQLite writes into the middle of its file, so the file as it lies there is often half a change: 3 of 12 such copies were whole (#1184).

But a program can be killed at every moment, and SQLite is made for that: what it is just changing lies in a second file (`data.db-journal`, or `data.db-wal`), and whoever opens the database next puts it right from there. So the copy
has both files, as they lay there at one moment.

```mermaid
flowchart LR
  A["read the database<br/>and its journal"] --> B["read both again"]
  B -->|nothing has changed| C["into the zip, both"]
  B -->|something has, or somebody holds it<br/>and there is no journal| B
  B -->|for 5 seconds| D["named, and tried again<br/>after ten minutes"]
```

- **Two equal looks are one moment**: what was read lay there like this after the first look and before the second. This is a known way to copy something that others change without a lock
  ([Afek and others, 1993](https://doi.org/10.1145/153724.153741), "double collect").
- **Not everybody keeps a second file**, and then nothing puts half a change right: with `journal_mode=memory` or `off`, and with `locking_mode=exclusive`. But SQLite locks some bytes behind the end of the file while it writes, and
  Windows does not let others read what is locked. So each look asks for these bytes first. When somebody holds them and there is no journal of a change, the look does not count.
  A change can also begin right after that question and be taken back before the next one, and when the same one comes again both looks are equal. So without a journal the time of the last write has to be the same too.
- **With a journal it does not matter who holds the database.** What is written over stands in the journal before, and each change has another random number in it. So two equal looks saw the same change, and it is taken back whole. To
  wait for the lock as well would leave out databases that are written without a pause: SQLite holds it while it waits for the disk.
- **One change in several databases at once** has a third file that says whether it is done, and the journal names it with its whole path. Beside a copy that file is missing, so such a look does not count either.
- **The file of the person is only read**, and nobody is held up.
- **A database is known by how it begins**, whatever its name is. What lies beside it comes with it or not at all: a journal alone, or one of another moment, would damage what it is put beside. `-shm` is left out, SQLite makes it anew.
- **Each of the files may have 64 MB**, as any file. Both looks lie in memory, so a database with a long `-wal` can take up to 256 MB for that moment.
- **To get one page back, take its whole folder** out of the zip. The text beside the copies says so.

[Measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/970-custom-pages/database-copy/README.md) with writers that never rest. In 14 less common ways, those of the list above among them, two equal looks alone gave 479 damaged copies of 8,044, and with the question for the lock and the third file none of 7,109. That the time of the last write counts came later, and it only takes fewer. In the ordinary ways, with two equal looks alone, 370 tries of 5 seconds each with databases of 0.7 to 91 MB gave no damaged copy. A database of 2 MB was always whole, mostly within 0.2 s and
at worst after 2.1 s. Of those that the program takes, up to 64 MB, 247 of 280 were whole; the others had 17 MB or more, and a tenth of a second or less between two changes. They stand in the note, and ten minutes later they are tried again.
That costs up to 5 seconds of reading for each of them, every ten minutes, until it was still once that day.

**Where it ends:**

| | What happens |
|---|---|
| A program has its database for itself all day (`locking_mode=exclusive`) | it is in no copy while that program runs, and the note names it |
| A program that keeps no second file is killed in the middle of a change | the person's own file is damaged then, and the copy is too. SQLite [says so itself](https://sqlite.org/pragma.html#pragma_journal_mode) |
| The lock cannot be seen, as it may be with a program in a Linux, and there is no second file | half a change can get into the copy. With a second file it cannot. Nobody has measured what Windows sees of such a lock |

| | Why not |
|---|---|
| To let SQLite give the bytes (`sqlite3_serialize`, `backup()`, `VACUUM INTO`) | it has to open the person's file for writing. When it does not see that somebody writes just now, it takes that one's journal for the rest of a dead program and writes it back: 4 of 4 databases were damaged in a trial in which the locks could not be seen. Whether a program in a Linux is seen from Windows nobody has measured, and this way does not need to know. It was built first, and a fresh reviewer found this |
| To hold the writers up with SQLite's own lock | the same: a lock that somebody does not see |
| To copy it when no page runs | a server of a page, or another program, writes too |

## The other ways

| | Why not |
|---|---|
| A folder for each day | about a thousand files each time, slow over a network, and "is it whole?" has no answer |
| `git bundle`, or a push to a second store | only what git keeps: no settings, no passwords, no pictures, and nobody without git can open it |
| `tar.exe` or `Compress-Archive` of Windows | cannot read the history in an order, and does not say which file it left out |
| Windows File History, OneDrive | they copy files and not a moment, so the history may not fit together. As a second step they are good: the folder of the copies may lie in OneDrive |

[Trilium](https://github.com/TriliumNext/Trilium/blob/v0.109.0/packages/trilium-core/src/services/backup.ts) copies its database daily, weekly and monthly in the same way (read in v0.109.0).

## Choices and what they cost

- **7 days and 3 months** (`stays.blood`). They are counted by what is there, so after a holiday the seven from before it are still there. A copy with a date that has not come yet, from a
  clock that ran ahead, stays and counts for nothing.
- **Pictures lie once beside the days.** The name has the picture the pages show now. Before it changes, the older picture gets [a free name](../../pkg/backup/pictures.blood) such as "plan (2).png". The old one stays in place until that copy is safe.
- **The zip has no times of files** (`pkg/zip` of Blood writes the same one for all). After a restore every page says it was changed then. The history still has the real times.
- **A file over 64 MB is not in it**, and Settings names it. The copy is made in memory. The history stays below that by itself: git makes one pack out of more than 50, and is told
  to cut it at 32 MB (`pack.packSizeLimit`). Without it 54 packs became one of 109 MB, and no copy would have had the old versions any more (#914).
- **One folder for each computer**, by its name: two of them on one drive would each take the other's copy for its own.
- **It takes about as long as it takes to write it:** 0.6 s for 30 MB on this computer (1,500 pages, 3,000 objects of the history, release build, 2026-12-29), and 7 ms when the copy of the day is there.
- **When the program ends**, it stops between two files. A file that is just being written to a slow drive is waited for, after the window is gone.
- **Not in it: the chat.** opencode keeps it. #516 decides what a conversation is and where it lies.
- **Passwords** (`secrets.json`) are in it, but only the Windows login of the computer where they were kept opens them.

## The states

| | goes to |
|---|---|
| no folder | *due*, when one is chosen |
| due | *being made*, at the next look (every 20 seconds) |
| being made | *there*, or *failed* with the reason |
| failed | *being made*, after ten minutes, or at once with another folder |
| there, but something could not be read | *being made*, after ten minutes. A file over 64 MB does not count: another try would not bring it |
| there | *due*, when a new day begins, by the calendar |

Nothing of this is on the disk but the copy and its note. "Is there a file with the name of today, and no note beside it?" is asked anew at every start, so there is no date that a wrong clock could spoil. An answer that belongs to the
folder of before is dropped (`State.on`).
