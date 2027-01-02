# Today

## 1. The one idea

Write on the day. Give a line to the AI with Ctrl+Enter. Keep writing while it works. The words at the end of the line and the rows in **Waiting for you** tell you what came back. The note stays yours.

## 2. The screen

The newest day comes first. Only the day with the caret takes keys. [The menu](menu.md) can fold to a strip. Open **Waiting for you** to see what needs a decision and expand the quieter rows to check work in progress.

A dot marks a row that needs your attention. The words explain why. Moving over a row shows **Reply** and **×**, and so does **Tab**, which goes on to them. The rows stay put under the mouse and under the keys. Take one away and it says “taken away” until the pointer and the keys have left; after **×** with the keys they are on **Undo**.

### A row was clicked, and there are commits

[Changes](changes.md) opens in the middle and [chat](agents.md) shows the answer. Reply keeps the same request and puts the caret in the chat field. With only an answer, the page stays in view.

### A row was clicked, and a file matches a completed edit

The answer opens in chat. Today checks the file again. If it still matches, Changes shows just that edit. **Staged only** means the working file is back to the last commit. **Staged · file differs** means there is other work on disk. The other two labels are **In the file** and **Staged and in the file**.

If the match went away, the answer stays in sight. If you have started typing or gone elsewhere, you keep your place. Alt+Left takes you back from the edit.

## 3. The words

`pkg/sent/sent.blood` chooses the state. `pkg/sent/line.blood` gives it words.

| On the line | What Workspace knows |
|---|---|
| in another chat, in Windows or in a named Linux | Return to that conversation to read the answer or reply. |
| not sent | The line never left Workspace, or opencode does not have it. Give it again with Ctrl+Enter. |
| delivery unconfirmed | Workspace saved the request and is waiting for confirmation from the chat. |
| waits for the AI | OpenCode has the request. The AI gets it with its next step. |
| with the AI | The request stands in the conversation. There is work left to do. |
| asks you | A helper needs a decision. Open the actual question, even if a helper of a helper asked. |
| needs you · … | The lead says what it needs you to do. |
| put off · … | The lead says why it set this aside. |
| answered | An answer arrived. Read it to clear the row. |
| no answer | The conversation went quiet without an answer for this line. |
| stopped | You pressed Stop, or the server stopped the work after more than three days away. |
| idle since 15:34 | An hour has passed without work on this line. Another line may still be busy. |
| 2 files not committed | Two files match completed edits. Open the row to check them. |
| not pushed | At least one commit is still local. |
| not merged | A project without a server still has work outside its main line. |
| pushed | The known commits reached the server, and some are in no line yet. |
| its lines are in develop | All its lines stand there, but no commit is known that brought them. This finishes no work. |
| in part in develop | A commit there names it, and brought only a part. |
| conflicts with develop | The pushed branch no longer fits. Reply to ask for an update. |
| pushed · tests failed | Workspace saw tests fail on the newest commit of a project that has not landed yet. Each command counts as it went the last time, so a small run that passed does not hide a whole one that failed. A merge counts when tests ran on it. It stands beside "not pushed", "not merged", "pushed" and "conflicts with …". Without it nobody saw a test fail: they passed, none was seen, or the command ended with an error that names no failed test. |
| taken back | A revert removed work that had landed. |
| in develop, release/2026.11 | The work landed: each commit is in a main line, or in the release that it was made for ([how that is known](arrival.md#today-tasks-the-chat-and-links)). |

**In Tasks** opens the task.

The same words twice on one day are one request, as they are [one card in Tasks](tasks.md): the AI gets the words and the day, and not which of the two lines it was, so both have the same mark and the second is not sent again (#1012). On another day, or with other words, it is another request.

**Delivery unconfirmed** can mean the message arrived but the connection failed before the reply. With the next connection Workspace [asks OpenCode](conversation.md#an-order), and the line says what became of it. Until then click its row in the menu to look in the original chat. Only you can retry. Give the same line again with the same selection and [picture contents](agents.md#sending-pictures) to reuse the saved message ID. The ID stays with a line that opencode does not have, too. If it comes after all, it is the same line, and nothing is there twice. If an unconfirmed request changed, first check the chat. Dismissing the row lets you give a new order. It cannot stop the earlier one.

Reading an ordinary answer removes its row. Reading a request, a matched edit or a branch that needs work leaves it in the list. A tick ends a task. Work still running and questions still open can stay. A line that was not sent keeps its words and loses the colour, until the tick is taken back (#1028). **×** takes the line out of this list. It leaves the words on the day.

### A request can outlast its answer

The lead starts a paragraph with the number of the line, outside fenced code. When the lead is quiet a reply without a number can count if no other message of yours intervened. An unfinished command needs a numbered answer.

A read can split an example between messages. Only a paragraph outside the example can name a line. A tool step or the rest of the example alone cannot answer a line when the chat goes quiet. If the saved message starts partway through a numbered answer, Today asks for its beginning first.

Only an explicit number in a finished answer to the current assignment can supply a reason. **Needs you** and **Put off** show what the lead wrote. They grant no permission. Opening a request keeps it. New work on the line or a dismissal retires that request.

A reply clears the reason when the host confirms its ID in the same chat and store. Until then the earlier answer stays available. A copy drawn when you press Enter cannot confirm delivery. A [reply awaiting confirmation](agents.md) can arrive after a restart.

Give and Reply carry a line number. If the last paragraph of a plain message looks like `(line 1)`, Workspace preserves the paragraph and adds `(plain chat)` for the host. The window hides this extra line ([lines.blood](../../pkg/talk/lines.blood)).

**Reply** gets its own ID and keeps the first message ID as its address. If another task uses the same number, [its helpers and answers](../../pkg/sent/hear_tests.blood) stay off the first line. A [saved reply](../../pkg/sent/replies.blood) to a missing line stays in the field, even if the same number and title appear again.

### Coming back after three days

[The chat](agents.md#coming-back-after-three-days) tells Today which message or helper it stopped. The line gets a dot and says **stopped**. The same line appears in **Waiting for you**. It keeps that word when other lines get busy or the chat falls quiet. A partial reply cannot become the answer by waiting.

Only the latest message on a line and its current helpers count. A question still takes precedence. While [the chat](agents.md#pause-go-on-and-stop) lists that message as stopped, an answer to another task cannot finish this line by mentioning its number. See [the two tasks together](../../app/tasks_live_tests.blood).

### One quiet line

The clock starts when the first message arrives. A confirmed reply, a new assignment and a helper starting or finishing count as activity. Opening the line, changing its label, polling and replaying the chat leave that time alone. Without a recorded activity time, the program cannot say how long the line has been idle.

An active helper, a running command, a missing connection or a gap in the chat prevents a new idle verdict. A line with helpers also needs a current commit check with no surviving commits. A failed check is tried again.

During a [usage limit](agents.md#a-usage-limit), the affected lines stay **with the AI** without a dot. The wait covers their latest message or the report from a helper still assigned to them. A question still asks for attention. The wait leaves the activity clock alone.

The normal quiet checks can show **no answer** before the hour. After two quiet checks, Workspace checks one helper at a time for commands it left running. Both its jobs and its activity, including descendants, must have stopped. A failed check leaves the wait in place. An empty job list proves nothing about success.

## 4. The page

Today takes the first keys while a worker reads the day (#1102). A long day opens at the top with the caret at the end. Typing brings the caret into view, even when the first letter got there before the day did. Scrolling to read elsewhere stops that. [Saving](saving.md) describes what happens if the day cannot be read.

A day goes from midnight to midnight, local time. Nobody is torn out of a sentence by it: the page stays over midnight, and the new day is open after ten minutes without a touch, or when you choose Today in the menu (#1134; [architecture.md](architecture.md), "Who waits, and for what"). `@tomorrow` counts from the day that the page shows. `Today/2026-12-28.md` holds one page. Typing is saved after a pause of a third of a second, and at the latest two seconds after the first letter that is not saved yet (`pkg/editor/pace.blood`, #729). A failed save keeps the draft and shows the error.

Another version of a day, `2026-12-28 (2).md` from here or `2026-12-28-LAPTOP.md` from a program that syncs the folder, is no page. A line at the top names the file as long as it is there (`is_beside`, `pkg/today/boxes.blood`).

Click another day to write there. Selection, Ctrl+A and undo stay within one day. A tick on another day leaves the caret where you were writing. The other days only need drawing while they are in sight.

A line keeps its word while its day and request match. Changing its date or reason to wait keeps the link. Editing the request can break it. The words already sent stay with the answer.

A box is a [task](tasks.md). When you tick an existing box, the linked page [follows the saved day](tasks.md#a-tick-on-the-day). If the day is busy you can keep typing. A tick you undo before saving leaves the task alone.

**Make a page** gives it room for details. For a request with several parts, **3 not there yet** opens the missing ones. Ctrl+Enter offers the parts so you can pick one.

### A line from here

When Workspace has the keyboard, **Ctrl+Shift+N** opens one line over the current place. In Agents the terminal keeps the shortcut. Other programs keep their keys too. In the [Windows trial](https://github.com/hmdfrds/workspace-evidence/blob/985aa86284d381eb2706e77b56a51fe9fba584d8/docs/design/trials/127-global-key/foreground.md) the first letter could end up in the other program.

**Enter** adds the line to Today. **Esc** cancels. Both return the keys, selection and scroll to the place below. A second press keeps your words. Finish a drag first.

The line shows a link to the open task, wiki page, place on the map or single commit. Click **×** or press **Tab** and **Enter** to remove it. Without a clear destination the line has no link. No selected words are copied. A link such as `[shop/ship.ts](../Map/shop/ship.ts#map)` returns straight to the file. Only the exact `#map` without a proof title does that.

Enter uses the day of that moment. Today keeps the open draft and carries its undo steps past the new line, also when that day was left earlier. A box on the new line appears in Tasks.

The line stands on its day at once and is [saved like typed words](#saving-a-day). If the disk refuses it, a line says so on every page, and there is nothing to enter again. The field stays open only for a line that cannot go there: a password, or a day that nobody can read.

The window lends the keys in `app/front.blood`. `app/quick.blood` keeps the link you saw. `pkg/today/notes.blood` adds the line.

### Saving a day

Seven things change a day: typing, a tick on another day, a line that Tasks turns, a linked box, a reason, a line from another place, and going to another day. All go one way (`pkg/today/change.blood`, #938). It is on the screen at once, and nobody waits for the disk: [Saving without waiting](saving.md) has the rules, which are the same as for the wiki. Only an old version that goes back is written by the worker itself (`write_again`, `app/past.blood`).

```mermaid
stateDiagram-v2
  [*] --> file: as its file
  file --> unsaved: typed, clicked or added
  unsaved --> out: given to the keeper of the days (keeper.blood)
  out --> file: the disk took it, nothing was done since
  out --> unsaved: taken, and more was done. Or refused: a line says so, each look tries again
  out --> file: only clicks, and another program wrote in that line. The click gives way
```

- **A day that cannot be saved can be left.** The [keeper](saving.md) also tries to leave its words in an `unsaved-…-Today.json` file for the next start. If even that fails, they are still on screen.
- **Typed words never give way.** Did another program write in the same line, both versions stay. A click can be made again, and it was meant for the line you saw. So it gives way, and Today says so. In other lines both changes are kept.
- **A day that cannot be read keeps its words.** You can already type while [Today opens](saving.md). When the page comes, your letters go after the saved words. If the read fails, [the keeper](../../pkg/today/first.blood) tries to keep your new words separately until the day can be read.
- **A click on a card counts when the disk has it.** Until then the card waits, and nobody clicks twice (`pkg/today/linked.blood`).

The test that holds this together does 3,000 random orders of typing, clicking, going to another day, saving, refusing and another program that writes (`pkg/today/keeper_tests.blood`). It found a case that no one had thought of: the disk takes a tick and says no, another program writes elsewhere on the page, and the person takes the tick back. The tick stayed, for it was taken for one of the other program. Now the page remembers what it tried, line by line (`pkg/files/unsaved.blood`).

### A picture of the result

Open the line, then **See result · taken by the AI** in its answer. The computer opens the local PNG. It shows one checked moment. A change made later needs a fresh picture. When the helper cannot get a safe, checked picture the answer stands on its own.

## 5. Keys and clicks

| Key | What happens |
|---|---|
| Enter | Next line |
| Ctrl+Enter | Send the line without a list or box mark. For a selection, the first line names the request and the rest goes along. What is set in below the line belongs to it, also when you did not select it or write it later ([how](tasks.md#7-what-the-ai-is-told), #1250). A line that has a page in Tasks takes the page along as well (#1270). Use Reply on a sent line. |
| F6 | Switch between the page and the chat field. Both selections and the unsent draft stay. |
| Esc | Back out of a change in stages. On Today reveal the caret, and the next Tab leads on to the next part of the window, also out of a list (#1096). |
| Alt+Left | Return from a link or a result with the selection and scroll in place. Skip pages that are gone. |
| Ctrl+F | [Find in the days](find-in-page.md) |
| Ctrl+L | Add or remove a box |
| `[]` then Space | Make an empty box at the start of a line |
| Tab, Shift+Tab in a list | Move the entry in or out. One in another entry is no task. |
| Ctrl+Shift+N | Write a line from the current place |
| Ctrl+Shift+F | Open [Search](search.md) above this page |

A menu click starts a new route. Search keeps its query and chosen result. In its field Alt+Left moves by a word.

## 6. Where each fact comes from

**One window for one folder.** The first start holds `open.lock` until Windows ends the process, also after a crash. Only that start can edit or recover pages and put its window and the door for `ws` into the file. Windows can grant the handle even when there is no room to write the address ([full disk trial](https://github.com/hmdfrds/workspace-evidence/blob/6f6da8f7808ba278ba7220f8817c004aa32a8ecc/docs/design/trials/105-saving/1197.md)).

A second start on the same computer [checks the folder](../../app/entrance.blood) before it reads any pages. A [sharing violation](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) means the file is busy. The [open call](../../pkg/desktop/alone_win.c) checks that answer immediately, since the file can disappear or outlive its owner.

| What happens | What you see |
|---|---|
| The first window is ready | It comes to the front ([first trial](https://github.com/hmdfrds/workspace/pull/542)). |
| The file is busy and there is no window to show yet | After two seconds a small window explains the wait. You can close it. Otherwise it keeps trying until it can show the first window or take the lock and open your pages. |
| [Windows keeps the first window in the background](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow) | Workspace points to the taskbar. You can choose **Try again** or **Close**. |
| The folder cannot be locked | Check the folder, then choose **Try again** or **Close**. |

Another program can hold the file too. The [one-core test](../../app/one-core.ps1) also waits and tries again. The [notice](../../app/entrance_tests.blood) must fit at one and two pixels per point. Without a display, the first layout uses the size the window asked for in points. A copy of the folder on another computer has its own lock.

**Messages.** Workspace reserves a number in [the lines file](../../pkg/sent/kept.blood) before sending. [A pending first request](../../pkg/sent/delivery.blood) has a recipient and a message ID. Until the host confirms it, it cannot take an answer, own work or appear in the open list for the AI. Neither opening Workspace nor connecting to the chat sends it again.

Each number belongs to one line across the folder. Windows and a Linux can have the same chat ID. Only the conversation in the store that received the line can answer it or attach a helper to it. Switching back restores its own place in history. If `conversations.json` is lost, Workspace checks the connected chat for numbers before giving out another one. Until it can do so, the line says “not sent”. The file notes when the numbers were counted, for it can also hold nothing but lines that were not sent (#1020). An order begins with the number and identifies the helper. A later order can reuse that helper.

**Commits.** The helper's command, its project and the time in the Git log have to agree (`pkg/vcs/made.blood`). If several helpers fit or a single commit command could mean two commits, Workspace leaves the uncertain matches out. A new ID after a rebase updates a pending read. A file already open stays where you were reading and says “written anew · reopen the line”. [Matching trials](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/today/design.md#6-where-each-fact-comes-from).

The commit and its tests stay in Changes when you switch chats. Git can still report where that commit landed. Only the connected chat can associate a new commit with a line. Two chats can use the same name for different helpers. If both claim a commit, it counts for neither, even after a known rebase (`pkg/sent/claims.blood`).

**Edits.** On an answered line without a known commit, a completed edit must explain the whole patch. A file name, a write command or an extra change by a formatter is insufficient. A match that could belong to two lines is left out.

Compare the last commit, the index and the file in that checkout. Count each file once. Check again on opening. A new answer, order, connection, folder or dismissal invalidates the result. Patches stay in memory. A restart asks again. A failed check gives no count.

**Saved state.** `conversations.json` keeps the next number and groups requests and received lines by store and chat. Each line keeps its number, day, words, messages, orders, commits, activity and state. Lines that were not sent stand there too, outside every chat (#1020). A damaged file stays untouched. With 7,500 lines the file has 4 MB, so the look every 20 seconds [reads it only](../../pkg/sent/keeper.blood) when its time or size is another one (#921). An older file that is put back with its old time is read all the same. The worker for the files writes both, and the window waits for neither ([saving.md](saving.md)). It writes `open-today.json` separately, after the saved lines. The copy lists confirmed Today lines in the menu, including the location of those in other chats. Unconfirmed requests stay out. A failed save marks the list unavailable where possible. If only the list fails, Workspace retries it separately.

## 7. What the AI is asked

`app/assistant.blood` gives the lead the rules. The line number identifies the request within chat. It stays out of files, commits, branch names and pull requests. The number of an issue is a separate thing.

For choices inside a request, the lead is asked to follow the existing design and make reversible decisions. The answer starts with what it chose, unless danger or missing work comes first. Separate numbered answers need a blank line between them. Pushing, merging, deleting, publishing, spending money and expanding the request still need permission.

For a large order the lead is asked to start one helper, check its report and show one useful piece before starting the rest. The preview gives the result and its link, without a line number. It comes before the next helper calls in the same response, so it leaves the line open. If the same fault comes back twice, the lead should prove the cause and try one repair there. It asks for help if it cannot prove the cause or that repair fails. These are instructions, and a model can miss them ([#137](https://github.com/hmdfrds/workspace/issues/137)).

Only when you ask what remains does the lead read `open-today.json` once, even after a summary. The count at the end must match. A missing, incomplete or oversized list gives no answer. An empty list means only that the save the lead read was empty. A later save may have failed.

**Tasks from a day** ([#42](https://github.com/hmdfrds/workspace/issues/42)). Ask in the chat. The leading AI reads the day and gives the window one exact line per action. A box is already a task. The AI reports what was added, what was there and what it could not add. It starts none of the work.

Today checks the line in the saved page and, if open, in the editor (`pkg/today/source.blood`). A changed, repeated or protected line stops. Examples in fenced code do not count. The window leaves the note, selection and unsaved words alone. The [task page](tasks.md#7-what-the-ai-is-told) keeps the way back.

## 8. Branches and reversions

The program reads local and remote-tracking branches without fetching. For work sent by hand, “pushed” is only as recent as the last fetch. On a change of branches it checks whether a pushed branch still fits in its base. The trial merge runs outside the project. An unavailable check gives no conflict label.

For 30 days after a commit, Workspace checks for a revert when the project's branches move. If the work comes back, the label can show it landed again. Newer work on that line in the same project takes precedence. A revert names the commit by its number, or quotes its title. After that the lines have the last word.

### When a line has its own branch

Each project starts at **Wait for me**. In Settings, check the project, GitHub address and starting branch.
**Push its branch** lets Workspace create one new branch for a finished line. **Push and remind me** also
keeps a dot until the work lands or you dismiss it. Merges stay in [pull requests](https://docs.github.com/en/get-started/using-github/github-flow).

- **Allow for new lines** applies to new assignments from this window. The lead and its helpers gain no
  permission. **Stop for this project** works even with the drive unplugged.
  Stop, Leave out and Remove take permission away, even on the last click before closing.
  A push already in progress may still arrive. A server can keep uploaded commits even if it refuses the name.
- The tick stands at what is allowed for the server and branch that are shown, the bar at what is only looked at (#969).
- Only the window holding `open.lock` can use the choice. Windows protects `branches.allowed` for the
  signed-in user. The choice names its purpose, workspace, project, server and starting branch.
  A copy in another workspace does nothing. A program running as this user can write another choice.
  If saving fails, all projects wait in this window. Check the choice on restart.
- Workspace records the starting commit before handing over the request, and the names of the branches here
  and of those last fetched from `origin`. It does not ask the server at that moment. The
  full message including selected text, a numbered order to one helper, its commits and the numbered answer must agree.
  A retry, a time in Git's log or an unnumbered answer cannot give permission.
- Workspace knows the work by what git says, and no command has to be typed in one exact way
  ([#1067](https://github.com/hmdfrds/workspace/issues/1067)):

  ```mermaid
  flowchart LR
    P["git printed it:<br>[branch id] title"] --> S{"the same commits?"}
    L["git's own log<br>of these seconds"] --> S
    S -- yes --> W["the worker asks git: where the branch ends,<br>where it is checked out, is all committed?"]
    S -- no --> H["stays here"]
    W -- "exactly these commits on the start" --> G["pushed"]
    W -- no --> H
  ```

- So the work stays here when one commit was made quietly (`-q`), amended, or made on a second branch or on none. The same
  when the line is not in what opencode kept: behind `| tail -3`, in the middle of a very long output, or with fewer than seven
  letters of the id (`core.abbrev`). Lead tells its helpers to commit without `-q`.
- A helper may go back to the main line behind its commit (`git switch main`), and its branch is checked out nowhere then. So Workspace
  looks into the project's own checkout: it has to stand on the main line that the work began from, with nothing changed and left
  uncommitted, for git takes that along. A checkout of its own in which one of the commits was made keeps the work here
  until `git worktree remove`, wherever it stands by now: something can lie open in it, and git's log of it names the commit. One that
  was deleted by hand counts until `git worktree prune`, and one without a log keeps every such branch here. What was
  stashed, or thrown away with a checkout of its own, nobody sees. Firda said yes to that on 2 January 2027
  ([#1067](https://github.com/hmdfrds/workspace/issues/1067)).
- [Tried](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1067-what-git-printed/README.md) with Claude
  Haiku and Sonnet in a made-up shop: 44 of 46 pieces of work arrived on the server, each with exactly its commits, and nothing else
  did. For 32 of them the rule was made afterwards. Of the 14 new ones 12 arrived, one fewer than asked for. Both that stayed were
  committed with `-q`, for Lead had not handed on that sentence.
- A command that went on in the background (`git commit … && npm test`) ends in a message of its own, and the line is read there.
  Git's log is searched for the first two minutes of it. A commit that comes later, behind long tests, stays here. So does one
  whose command still runs when Lead gives its numbered answer: by then its end was not there to be read.
- A changed file that is not committed keeps the work here too: “not all of it is committed”. Files that git does not know are
  no reason, for every run of tests leaves some behind. Git is asked with the settings of the person: with others it calls clean
  files changed (`core.autocrlf`), or does not look at all (`safe.directory`). When the project's own settings name a program to
  compare files (a `filter`), Workspace does not start it, and the line says “cannot check its files”. One that the person
  installed for all projects runs, as in Changes.
- A project inside the project (a submodule) counts by its commit. A changed file in there is no reason: to see it, git would start
  the programs that its settings name.
- Any program can print such a line. So a helper that only prints one, for a branch that fits everything else, would count as its maker.
- The worker checks the saved choice, the repository, the branch, its checkout and every parent again.
  Only the named branch can be created. [Git's empty lease](https://git-scm.com/docs/git-push)
  (`--force-with-lease=refs/heads/<name>:`) prevents an update if somebody has taken the name.
- A project needs a single direct GitHub HTTPS address for reading and pushing. Git runs where the project
  lives. On Windows it uses Git Credential Manager. In WSL the temporary
  folder and Git are in that Linux. Its Git must name `cache`, `libsecret`, `manager` or `manager-core`
  directly for the address. If Workspace cannot confirm the project identity, the work waits.
- A fresh reading of the server decides “pushed”. A refusal keeps the dot. If the answer is lost and
  the server cannot be read, the line says “check the server”. Another branch with one of these commits
  at its tip appears in red. That observation cannot say who sent it.

See [#134](https://github.com/hmdfrds/workspace/issues/134), `app/branches.blood` and `pkg/publish`.
`pkg/sent/finished.blood` checks the assignment. Only the observed result stays with the saved line.

[Branch measurements](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/today/design.md#8-the-order-to-build) · [Decisions and observations](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/today/design.md)
