# Today: the final design

2026-12-25, after 10 rounds and two readings that looked for faults.

Issue #90. "[own run]" was measured for this text, on the opencode data of one computer (11 conversations, 213 helpers), "[earlier]" by somebody before and not repeated, and "[guess]" is a guess. `opencode/…` is the source of opencode 2.6.4.

## 1. The one idea

**Today is your page. You give a line away with one key, and it comes back to you only when it is your move.**

The page takes everything you write and asks nothing. A line you give to the AI is remembered by the program, in your words. The menu shows your sentence again, in every place, when something waits for you. When nothing waits, nothing is there.

Why this is a module of its own: Changes is ordered by project, Tasks by stage, the chat by time. Only here is the order **what you wanted**. No other module knows which commits belong to which sentence of yours.

What it does not claim: that the AI did what you meant. Git knows where commits are, not whether they are right.

## 2. The screen

Menu left (208 points, as now), page in the middle, chat right (336 points, as now). `*` is a yellow dot.

### Empty morning, nothing waits

```
  Search
                          Monday 28 December
  Today                   |Write here
  Tasks
  Changes                 Friday 25 December
  Map                     release notes: mention the export
  Wiki                    order export fails on an empty list   in develop
                          [ ] ask about the staging password
  Tags                    tell Ben about the chart
  #bug
  #deploy                 Tuesday 22 December
                          ...
  Settings
```

Until Ctrl+Enter was used once, the hint is "Write here. Ctrl+Enter gives a line to the AI." After that it is "Write here", as now.

### Morning, something waits

```
  Wiki                    Monday 28 December
                          |Write here
  Waiting for you
  * order export fails    Friday 25 December
    on an empty list      order export fails on an empty list   not pushed
    not pushed            login: say why it was refused   asks you
  * login: say why it     rename the orders route   in develop
    was refused           show cancelled orders too   pushed
    asks you              why does the start take 9 seconds?   with the AI
    1 with the AI, 1 pushed

  Tags
  #bug
```

### Middle of a day

```
  Waiting for you         Monday 28 December
  * export as CSV too,    call: staging timeout has to go up
    both repos            export as CSV too, both repos   not pushed
    not pushed            new timeout in the chart   with the AI
    1 with the AI         update the wiki page on login   in Tasks
                          tell Ben about the chart|
```

### The mouse on a row

```
  * export as CSV too,
    both repos
    not pushed     <- x
```

`<-` is "Reply", `x` takes the row away. They stand in the line of the word, so they cover nothing.

### A row was clicked, and there are commits

Middle: the opened entry of Changes, the one that is there today. Only the heading is new.

```
  < Changes                    Explain  Check  Show on the map
  export as CSV too, both repos
  Commits of the helpers the AI started for this line

  orders-ui        Export button in the order list      not merged
    (files and lines, "Must read" when there is something:
     as in Changes today)
  orders-backend   Export for the order list            not merged
    ...
```

At the same moment the chat on the right goes to the AI's answer for this line. So facts stand in the middle, and what the AI says stands on the right.

### A row was clicked, and a file matches a completed edit

The answer opens in chat. Today checks the file again. If it still matches, Changes shows just that edit. **Staged only** means the working file is back to the last commit. **Staged · file differs** means there is other work on disk. The other two labels are **In the file** and **Staged and in the file**.

If the match went away, the answer stays in sight. If you have started typing or gone elsewhere, you keep your place. Alt+Left takes you back from the edit.

### A row was clicked, and there is only an answer

The page stays. The chat goes to the answer, to the question, or to your own message when nothing came.

```
  chat:
    export as CSV too, both repos          (small, grey: which line this is about)
    Both lists have a button now. An order without an address
    is left out; tell me if it should not be.
```

### After "Reply"

```
  chat, at the bottom:
    About: export as CSV too, both repos   x
    [ push it, and port it to release-2|      ]
```

It holds for one message. After Enter it is gone.

### More rows

Six rows stand there, the one that waits longest first. Then:

```
    4 more
    3 with the AI, 2 pushed
```

A click on "4 more" shows them in place. The tags then get the room that is left. A click on the last line lists the sentences behind it in place, in grey, without a dot, each with its word. A second click folds it.

### Old day

In the same scroll, or reached from Search:

```
  Tuesday 8 December
  two replicas are enough
  two replicas in the chart   in develop
```

### Without an AI

Ctrl+Enter: behind the line stands "not sent", and the chat says why, as it does today. Nothing is queued. Press again later. When only the connection is lost, words that come from opencode are left out until it is back. Words from git stay.

### Sizes that carry the idea

- **The menu keeps 208 points**, or is folded to a strip of icons ([menu.md](menu.md)). A sentence gets two lines of 160 points, then "…". Drawn at real size: six rows, the grey line and five tags end at 788 of 900 points; "Settings" stands at 868 [own run]. That is why the limit is six.
- **The word stands 12 points behind the end of the line**, exactly where "in Tasks" stands today (`pkg/editor/editor.blood:209`, `box_words`). No new column.
- **Your move is bright.** The lead’s reason uses the accent colour. Other information is grey.

## 3. The words

A line you gave away has exactly one word.

| Word | Means | From |
|---|---|---|
| **asks you** (dot) | a helper of this line needs a yes. Since #150 only where the rules of a company want a person, or where the yes of the program did not arrive | `talk.Question.session` (`pkg/talk/talk.blood:59`) |
| **needs you** or **put off** (dot) | the lead says why it cannot go on or chose to wait | the numbered answer |
| **not pushed** (dot) | the AI is through, and commits are only on this computer | git |
| **2 files not committed** (dot) | two files or their staged copies still match the edits | the completed edits and git |
| **answered** (dot) | the AI is through and the answer is in the chat | the chat |
| **no answer** (dot) | the AI is quiet, and nothing came for this line: cut off, failed, forgotten, never begun | the chat |
| with the AI | the AI works, and is not through with this line | the chat |
| idle since 15:34 | this line has no answer, active work or known commit after an hour | this line’s own activity |
| pushed | all of it is on the server, not yet in a main line | git |
| **conflicts with develop** (dot) | pushed, and the branch no longer fits into the line it was cut from. "Reply" asks the AI to bring it up to date (#132) | git merges the two for a trial, outside of the project (`pkg/git/stuck.blood`) |
| **taken back** (dot) | it had landed, and a revert took it out of every main line (#132) | "This reverts commit ..." in the line, and its lines are not there (`pkg/git/back.blood`) |
| in develop | landed; names the main lines that have all of it: "in develop, main" | git |

Two more that are no state: "in Tasks" (a task has these words, as today) and "not sent".

A project without a server says "not merged" instead of "not pushed". It has landed when it is in the main line on this computer.

**When does a row leave?**
- "asks you", "not pushed", "no answer": when that is no longer so, or by `x`. Opening changes nothing. The move is still yours.
- A file count stays while the match holds, even after you read the answer. A tick on the task or taking the line away ends the wait.
- “answered” leaves when you read it.
- “needs you” and “put off” stay until a helper resumes, a reply goes through or you take the line away.
- By `x`: the row and the word go, and the line is plain text again. Under the mouse the row says "taken away" and keeps its place until the mouse leaves the menu, so that a second click does not hit the next one. The commits stay, and Changes shows them as "not merged, on …" (`pkg/changes/list.blood:126`). A "pushed" line has an `x` too, in the list behind the grey line: a branch that nobody will merge must not stay for ever. A line the AI is working on has none; there the chat has "Stop".

**The AI is through with a line** when one of these holds, and no helper of the line runs:
1. a paragraph of the lead's answer begins with the number of the line, outside a block of code (#98), or
2. the lead is quiet, it wrote something after your message, and no other message of yours lies between.

While a command that a helper started still runs in the background, only an answer with the number counts. A server can run for ever.

After two quiet looks the program checks one such helper per look. If opencode finds no running command and no activity in the helper or its children, the wait ends. An earlier “Tests started” still leaves the line at “no answer”. If the check fails, the word stays. A helper cut off before it reported holds no line once it is quiet.

A new message with the number, by "Reply", opens the line again: it is "with the AI" until the next such answer.

Why the answer has to say it, and not only the clock:
- "When the lead is quiet" comes hours late. From the end of a helper to the next quiet moment of the **lead alone** the median is 85 minutes; 158 of 213 waited over 30 minutes [own run]. One reader proposed this as the repair. The number shows that it repairs nothing.
- "When no helper of the line runs", the proposal of the other reader, comes too early. After a helper the next one on the same matter often follows, a checker for example: 99 times, after 4.6 minutes in the median [own run]. The word would jump to "not pushed" and back.
- "The AI wrote something after my message" is not enough alone: 51 of 95 messages shared a busy stretch with another one [own run].

So the AI says when it is through, and nothing more. Where the work is, git says.

**A main line** is what the program calls so already: develop, dev, the server's main one, main, master, trunk (`pkg/git/story.blood:96`). The branch an AI cut from is never one. Work that is only for a release branch stays "pushed" until `x`. That is the weaker word, and it is true.

**Conflicts and work that was taken back** (issue #132). git says a branch is merged for ever, also after a revert. So for 30 days after a commit the program still looks whether it was taken back, whenever a branch of the project has moved. When the taking back is itself taken back, or the lines are there again, the line says "in develop" again. Something newer that was made for the line in that project counts more than what was taken back. Both are only as new as the last fetch. Nothing is said when git is older than 2.38, when a project names a program for its merges, and when a server writes a message that names no commit ("Reverts shop#12"). Refused: that the AI merges the main line into waiting branches by itself, for that costs tokens each time and can disturb a review.

Rows come, go and move only while the mouse is not over the menu.

### A request can outlast its answer

[See the same lines before and after opening them](https://github.com/hmdfrds/workspace-evidence/blob/34ce0ccf36019d6a85a9634f5134ec7a51550dc9/docs/design/trials/136-waiting/results.md).

**Needs you** means that the person has to do something. **Put off** means that the lead set the work aside. Both use the same yellow dot. The words of the lead appear in the AI's colour, with the action above a reason of up to six words. The page shows them together. When both lists are open, each gets room for a whole row. In a shorter window the compact menu names the action and Next reaches the other rows. Open the row for the full answer.

Opening or preparing a reply keeps the row. A reply takes the reason away. If sending fails it comes back. A helper taking up the work ends the request. The person can take it away and use Undo. A real question still comes first. A few words from a model cannot grant permission, create a task or prove a commit.

Only a complete answer by the lead, with one explicit number at the start of its own paragraph, can give a reason. It has to follow that line's last message and belong to the current assignment. The fallback for an answer without a number never supplies a reason. Code examples and ambiguous paragraphs stay in the chat. [Ten requests](https://github.com/hmdfrds/workspace-evidence/blob/73c62546af21501ba578e8636488e9d62eb2f6db/docs/design/trials/136-waiting/README.md) tested the wording before the change. [The proposal](https://github.com/hmdfrds/workspace-evidence/blob/73c62546af21501ba578e8636488e9d62eb2f6db/docs/design/trials/136-waiting/proposal.md) compares it with other programs.

### One quiet line

A helper on the first line can wake the lead, so a second line does not immediately ask for attention. An unrelated chat has no say. After an hour without activity on the second line, **idle since 15:34** gives its own last time. It sits with the grey rows, without a dot, even while the lead works elsewhere. When the turn is quiet, the usual two looks can still show **no answer** before the hour.

The first message getting an id, replying, a new assignment and a helper starting or finishing count. An old label alone cannot establish that the line was sent. Opening, rereading and the 20-second checks leave that time alone. An active helper or work left running prevents an idle label. With a helper, the program first checks for its commits. It retries a failed check. A surviving commit, a missing connection or a gap in the chat cannot establish an idle line.

The program saves the time separately from the date of the current label. An older file starts from the latest recorded order, report or change of label. With none of these, the clock begins at the first look.

### When a line has its own branch

[The project choice](https://github.com/hmdfrds/workspace/issues/134)

**Local trial only.** Keep real projects at **Wait for me**. If another writer takes the name between the
check and the push, Git can still [advance that branch](https://github.com/hmdfrds/workspace-evidence/blob/5716abe1696438887401518330df713daca475e4/docs/design/trials/134-branch-choice/race.md).

**Wait for me** is the starting point for every project. In Settings, open the choice by the project name.
Check its GitHub address and the branch you start from. **Push its branch** allows a new branch for a new line.
**Push and remind me** also keeps a dot with “pushed · merge pending” until the change has landed or you dismiss it.
Merge the pull request yourself. Workspace cannot bind a GitHub merge to the exact starting branch and commit
at the last moment ([GitHub merge API](https://docs.github.com/en/rest/pulls/pulls#merge-a-pull-request), checked 29 December 2026).
Neither choice grants permission to merge, now or later.

- **Allow for new lines** saves the choice for this Windows user, this workspace and this repository. A copy of a
  workspace or a line, a retry, a late answer or an earlier chat cannot grant it. **Stop for this project** also
  works with a missing folder. It cancels pending permission. A push already on its way may still arrive.
- Only the window holding the workspace's existing `open.lock` can read or change branch permissions.
  A second window opened after a timeout, a picture or a window without that file cannot use a saved choice.
  It stays that way until the next start.
- Windows protects `branches.allowed` for the signed-in user. The choice names its purpose, the workspace,
  project, server and starting branch. The worker checks the same saved bytes again. A program running as
  that user can write a new choice. The file cannot keep such a program out.
- Workspace records the starting commit and the names of existing branches before giving the line to the AI.
  The helper uses a separate `git -c core.abbrev=no commit -m 'Subject'` for each commit. In `cmd.exe` use a
  single word such as `Update-parcels` without quotes. Finish with `git status --porcelain=v2 --branch`.
  Each command names the checkout. A partial reply, a dirty checkout at that last look, a guessed line or
  an extra commit leaves the work here. A time in Git's log alone cannot send it.
- A checkout can come first in a folder listing even if it was created last. Git's common directory identifies
  the repository. The helper must use the checkout of this branch. A third checkout in the commit list must
  also appear in [Git's list of worktrees](https://git-scm.com/docs/git-worktree) (checked 29 December 2026).
- A project in WSL uses Git and a temporary folder in that same Linux. The choice checks the directory's
  device, inode and birth time. A missing or changed identity makes the work wait. The [WSL trial](https://github.com/hmdfrds/workspace-evidence/blob/1d0aecdea1420d19adba300ab1374135dc2d4dc3/docs/design/trials/134-branch-choice/linux.md)
  used a local server. For HTTPS the draft accepts `cache`, `libsecret`, `manager` or `manager-core` when
  Git names it directly in the Linux user's own settings for that address. Other helpers, including commands,
  leave the work here. A Windows project uses Git Credential Manager.
- The program compares the branch, checkout, project, parent of every commit and destination again. It sends
  a single commit id to one named branch on the chosen HTTPS server. No force, tag, follow-up push or automatic retry.
  The server may keep the commits even if it refuses the branch. Only choose a server that may receive the work.
  The helper gets no new right. What a separate shell can do is [#135](https://github.com/hmdfrds/workspace/issues/135).
- A fresh reading of the server decides “pushed”. A refusal keeps the dot. A lost reply without a fresh reading
  says “check the server”. A later conflict or reversion takes precedence over “pushed”. The same commit at another branch tip is red, with the branch name. It says nothing
  about who sent it. A later answer or new commits invalidate the old notice. Once a fetch has shown a
  commit on the server, seeing it only here again also clears the old result.

The choice and the worker are in `app/branches.blood` and `pkg/publish`. The line's own answer and commits
are checked in `pkg/sent/finished.blood`. Only the result is saved with the line.

## 4. The page

- One file a day, `Today/2026-12-28.md`, saved while typing, new at 6:30. All as now (`pkg/today/days.blood`).
- Below today stand the earlier days you wrote on, the newest first. Days without a word are not there. The bar with the arrows and the large weekday go.
- Only the day with the caret is an editor. The others are drawn as text, and only those in sight. A click saves the first and puts the caret into the other. Selecting, Ctrl+A and undo end at the border of a day. Arrow down at the end of a day goes to the next one. Boxes can be ticked in every day, and the caret stays where it is. "Today" in the menu goes to the page of today, Esc back to the caret. Where one is, is kept as the day at the upper edge of the window, so nothing moves when days above it are read or change. Why: the whole page is broken into rows for every picture, 0.9 ms for 1,000 lines and 8.2 ms for 10,000 (`pkg/editor/sheet.blood:2`), and the editor holds one text (`pkg/editor/editor.blood`, `State`).
- The program and the AI add nothing to the text.
- A line shows its word as long as the day and the words are those that were sent. A date is not one of the words, so a line that gets one, or another one, stays the same (#404). A line that was changed in any other way is a new line. The sent words stay the wish. The comparison is the one that finds "in Tasks" today (`pkg/editor/editor.blood:211`).
- "in Tasks" now stands behind a plain line too, when a task with a page has its words. So the tasks the AI made from your page show at once.
- A box is a task: it stands in Tasks until it is ticked, here or there ([tasks.md](tasks.md)). "Make a page" behind it, where "Add to Tasks" stood, gives it a page of its own.
- When the task has several pages, **3 not there yet** opens the parts still missing. Ctrl+Enter opens the same list so you can choose one. A part without a current result from git says **not checked** ([Tasks](tasks.md), #133).

### A line from here ([#128](https://github.com/hmdfrds/workspace/issues/128))

**Ctrl+Shift+N** opens one line over the current place. **Enter** adds it to Today. **Esc** cancels. Both return the keys, selection and scroll to the place below. A second press keeps your words. Finish a drag first. In Agents the terminal keeps the shortcut.

The line shows a link to the open task, wiki page, place on the map or single commit. Click **×** or press **Tab** and **Enter** to remove it. Without a clear destination the line has no link. No selected words are copied. A link such as `[shop/ship.ts](../Map/shop/ship.ts#map)` returns straight to the file. Only the exact `#map` without a proof title does that.

Enter uses the writing day at that moment. Midnight still belongs to yesterday. A new day starts at 06:30. Today keeps the open draft and carries its undo steps past the new line, also when that day was left earlier. A box on the new line appears in Tasks.

A failed save leaves the field open. If the answer was lost, Enter checks the original day against the bytes before and after the write. When neither matches, the line stays in the field and nothing is added again. This check belongs to this field alone. You can write the same line twice on purpose.

The window lends the keys in `app/front.blood`. `app/quick.blood` keeps the link you saw. `pkg/today/notes.blood` saves through the same path as typing.

### A picture of the result ([#122](https://github.com/hmdfrds/workspace/issues/122))

Open the line, then **See result · taken by the AI** in its answer. The computer opens the local PNG. It shows one checked moment. A change made later needs a fresh picture. When the helper cannot get a safe, checked picture the answer stands on its own.

[Ten requests on Workspace](https://github.com/hmdfrds/workspace-evidence/blob/d2646327254e935fc0c124d1832e3be5d22f0bcc/docs/design/trials/122-result-picture/README.md) gave ten first pictures with the intended state. Saving took 35 ms at the median. The trial chose the views in advance. The person judging an answer needs to see what the helper chose, so the link stays with that answer. The page gets no extra sign.

## 5. Keys and clicks

| | |
|---|---|
| Enter | next line |
| Ctrl+Enter | gives the line to the AI, without the marks of a list or a box. Of selected lines the first is the sentence, the rest goes along |
| Ctrl+Enter on a line that was given | nothing; say more with "Reply" |
| click on a row, or on a word on the page | opens the answer in chat and the commits or matching edits in the middle |
| `<-` on a row | the same, and "About: …" stands above the chat field with the caret in it |
| `x` on a row | takes it away |
| F6 | from the page to the chat field and back. Both keep the selection and the draft stays unsent |
| Esc | from a change opened from a line back to the page, from an ordinary change to the list. On Today back to your letter |
| Alt+Left | back one jump after following a link, opening a search result or going somewhere from the chat |
| Ctrl+F | searches all days that stand here ([find-in-page.md](find-in-page.md)) |
| Ctrl+L | puts a box before the line, or takes it away |
| `[]` then Space at the start of a line | puts an empty box there. Code and pasted text stay as written |
| Ctrl+V, tags, links | as now |
| Ctrl+Shift+N | Add a line to Today from here. In Agents the terminal keeps the key. |
| Ctrl+Shift+F | Search, above the page ([search.md](search.md)) |

Ctrl+Enter is "Send" in software people know: "Send: ⌘/Ctrl + Enter" (support.google.com/mail/answer/6594, "Keyboard shortcuts for Gmail"). In the page it is free: Enter ignores Ctrl now (`pkg/editor/editor.blood:288`).

Alt+Left remembers the page, the selection and the scroll. It skips pages that are gone. Search is no place, so there is nothing to go back to: it keeps its words and its chosen row until it is opened again. In its field Alt+Left moves by a word. The menu shows the key when the mouse is over the place it would lead to. A click in the menu leaves no step. Agents keeps both keys for the terminal (#140).

A click never moves the caret into the chat; only "Reply" does, and only for one message. Why: "Same input, different results", and slips happen when "the user is not aware of the currently active mode" (nngroup.com/articles/modes, "Modes in User Interfaces", 14 April 2019).

## 6. Where each fact comes from

**The number.** The program counts the lines it sent. It is the only counter, because only lines from the page are wishes. The message to the AI is your words, an empty line, and `(line 47)`. The person sees the number only in the terminal; the chat here shows the sentence in its place. A field that only the program reads does not help: "Stored on the message. The model doesn't see it." (`opencode/protocol/src/groups/session.ts`, `session.prompt`, `metadata`).

If `lines.json` is lost, the program reads back to the start of the chat before giving out a number. An old line can have a higher number than the newest reply. Until then a line says “not sent” and waits for another Ctrl+Enter.

**Which helper works on it.** The lead's order says so. Its short label begins with the number, and opencode keeps the helper's conversation beside it (`opencode/core/src/tool/plugin/subagent.ts:41`, `:165` and `:217`). In the store 243 of 250 orders name that conversation, the other 7 failed [own run]. Read the order, not the title of the helper: 30 orders went to a helper that was there already, under its old title. Ask for exactly these conversations whether they run. The present list ends at 30 (`pkg/opencode/opencode.blood:181`).

When a helper of a helper asks, the order tells which line says “asks you”. The answer goes to the helper that asked. When an order named no line and can mean several, a test it left running keeps them open too.

**Which edits still wait for a commit** ([#274](https://github.com/hmdfrds/workspace/issues/274)). Count files only on an answered line without a known commit. A question or a request for you comes first.

1. Read the result of a completed `edit` during this helper’s order. One replacement has to explain the whole patch, including the counts and the unchanged lines around it. A path, a command, a `write` input or an extra change by a formatter cannot do that. Leave out a change that could belong to two lines.
2. In that checkout compare the last commit, the index and the file on disk. The whole change between two versions must be the recorded replacement. If only the staged copy matches, a change on disk stays out of view. Count each matching file once.
3. Look again with the other checks and when you open the line. Forget the result on a new answer, order, connection, folder or dismissal. Patches stay in memory. On restart ask again. A failed check gives no count. An open change stays as you saw it.

[Why these three versions matter](https://github.com/hmdfrds/workspace-evidence/blob/33174cd996b2ddb4289b66dc78a16d2400254530/docs/design/trials/274-uncommitted/worktree.md). The [drawing and checks](https://github.com/hmdfrds/workspace-evidence/blob/1b17286731bc0ef05ab1ea25565e91583df1427f/docs/design/trials/274-uncommitted/proposal.md) use a fictional timetable. See `pkg/opencode/edited.blood`, `pkg/sent/edits.blood`, `pkg/git/matching.blood` and `app/line_tests.blood`.

**Which commits it made.** The clock says so. No plugin, no log of its own.
1. When a helper of the line is quiet, read its shell commands. The program does this for the tests already (`pkg/opencode/read.blood:142`, `read_runs`; `pkg/opencode/opencode.blood:196`).
2. Take each command that commits, merges, cherry-picks, rebases or reverts, with its start and end.
3. In git's own log of the projects (`logs/HEAD`, read already in `pkg/git/since.blood:113`) take the lines of these seconds, when the command, its folder or the folder of the conversation names that project.
4. When two helpers fit, leave the commit out. If a single `git commit` fits two commits, even in one folder, leave both out. When a helper takes a new order while tests for another line still run, leave out commits that could be for either line.

Tried on every commit command in the store [own run]:

| 118 commands | |
|---|---|
| found, folder agrees | 80 |
| found, folder does not agree: a throwaway repository, and rule 3 refuses it | 1 |
| throwaway repositories, told by words such as "temp" | 16 |
| only named inside a text | 8 |
| real commit, but the log was deleted since; with the program running it would be there | 5 |
| not explained | 8 |

So at worst 8 of 93 are missed. A line then says "answered" where "not pushed" would be right; the answer in the chat is still there. 106 of 107 found commits belonged to one conversation only. Reading the commit from what the command printed fails: 0 of 118, for they all commit quietly [own run].

**Where a commit is.** `git for-each-ref --contains <sha>` for branches here and on the server: 0.06 to 0.08 s each in three clones [own run]. Asked at the start, when the AI is through with a line, when Today opens, and in the look every 20 seconds (`app/window.blood:264`) when the branches of that project have changed. Only for lines that have commits and have not landed. A commit that no branch holds any more does not count, except when it was seen on the server before: then the word stays "pushed" (a squash that removed the branch).

When a rebase writes a commit anew, a change still waiting for its files follows the new commit. Whoever is already reading keeps the file and their place. “Written anew” beside the old commit tells them to open the line again.

**No fetching.** The program promises "It never fetches" (README.md:66), and it stays so. "Pushed" is as old as the last fetch somebody made. That is the weaker word again.

**What is kept.** The history of a line lives in `lines.json` beside `chat.json`. Only Workspace writes this file. It holds the number, day, words, message IDs, orders, helpers, commits and whether the line is finished, opened or taken away. The lead can write in only four folders (`app/assistant.blood`, `ABOUT_LEAD`).

**What is still open** (#138, #568). When you ask, the lead reads `open-today.json` once, even after a summary. It holds the number, day, words and status of each open Today line in the saved menu. Tasks with pages of their own, reminders, sessions, issues and failed tests stay out. Nothing is added to an ordinary message.

Workspace makes this list from the saved lines. It checks the list at startup, every 20 seconds and whenever a tick or a connection changes the menu. It never restores a line from this copy. A failed save marks the list unavailable when the disk allows it. If only the list fails to save, Workspace keeps the history and retries the list.

The count at the end belongs to the same save. A missing or incomplete list, or one too large for one read, gives no answer. Even an empty list describes only the save the lead could read. A later save may have failed.

**One window for one folder** (#97). Two would each write what they know over what the other one knows. So the first window holds `open.lock` in the folder, and a second start brings that window to the front and ends, as VS Code and Obsidian do it. Windows gives the file free when the program ends, also after a crash (`pkg/desktop/alone.blood`). Another folder (`WORKSPACE_FOLDER`) has a window of its own.

**Where the code goes.** A package `pkg/sent` without rights, beside `talk` and `repo`: the lines, the rules of section 3, no disk, no network. `opencode` brings orders, answers and commands; `git` brings commits and where they are; `app/menu.blood` draws the rows; `today` gets the words like the titles of tasks today. "No area knows the program, another area, or the world outside" (`docs/STRUCTURE.md:31`). The entry is opened with `State.open_parts` (`pkg/changes/changes.blood:503`), one part for each commit, as for commits that share an issue.

## 7. What the AI is asked, word for word

New part of `lead.md`:

```
# Lines from the page

A message that ends with `(line 47)` is a line the person gave you from their page. A later message with the same number is about the same line.

1. The short label (`description`) of every order to a helper for it begins with the number: `47: csv export`. One helper for two lines: `47, 48: csv export`. Do the same when you write again to a helper that is there already.
2. When the work is done, begin the answer with the number, for example `47: Both lists have an export button now.` As long as a helper works on it, write nothing that begins with the number.
   If only the person can take the next step, give the line its own paragraph, for example `47: Needs you — Log in to the server`. If you set it aside yourself, use `47: Put off — Waiting for local test results`. Use the actual number and a plain reason in six words at most. One line, no link, code or secret. Neither form replaces a permission request.
3. Before that answer, hold the commits against the words of the line and of every later message with its number. What is missing is finished first, or it is the first thing you say. Then say what you decided yourself. Three sentences at most.
4. The number stays in this chat. It is never in a branch name, a commit, a file or a pull request.
5. `The page: Tasks/20261224-163012.md` below the line: read that page first, with its pictures. All of it belongs to the wish. A helper cannot see it: tell it what the page says, and the full paths of the pictures.
6. For a visible change, ask the helper testing it for one picture. Give it the full path to an unused name under `Pictures/` in this workspace. Use only a separate test window with made-up data. Never capture the desktop, private data or secrets. Never upload the picture.
   Have the helper check the exact checkout, the running build and the state this line asked for before saving a fresh PNG. A branch name alone is not enough. Check again after any change. Look at the picture. Only if it passes those checks, put a link on the next line of the numbered answer, for example `[See result · taken by the AI](Pictures/export-7fa31b2-example.png)`. Otherwise leave it out without comment.
```

Rule 1 of "How work goes" (`app/assistant.blood:124`) becomes:

```
1. The page of the day is read only when you are asked to. When the person wants tasks from it, write one file for each plain line that is something to do, titled with the words of the line, and say how many. A line with a box is a task already: make no file for it. Do not write on the page.
```

Why without a list first: "then i will ask ai to read it and maybe add to task if there's any". The order is given; a second yes is one question too many. A wrong task goes to `Tasks/Deleted`.

`Today/*` changes from `ask` to `deny` (`app/assistant.blood:79`). "An AI never changes the person's words" is fixed.

Rule 4 keeps “Nobody pushes or merges without a clear yes of the person.” A choice in Settings is for Workspace alone. It gives no permission to the lead or a helper. Rule 5 still says “do not take its word” (`app/assistant.blood`, “How work goes”).

**The AI never:** writes on the page, ticks a box, sets a word, pushes or merges without a yes, reads the page unasked. The program never sends the AI a message by itself.

## 8. The order to build

**0. Before any code: the trial of section 9.** It needs the text of section 7 and the terminal.

**1. First version, useful alone.** On the page as it is now, with its arrows: Ctrl+Enter, the number, the word behind the line, "Waiting for you" with click and `x`, the click opening the entry and the answer. The chat shows the sentence in place of the number.

**2. "Reply".**

**3. The days in one scroll.** The largest piece, and nothing before it needs it. **Built** (`pkg/today/scroll.blood`).

**4. Later, each only after its own trial:**
- "conflicts" behind a pushed line. 12 of 57 left branches conflict [earlier]. It needs git 2.38 and writes objects, so into the folder outside the project (`pkg/git/draft.blood`). **Built** (#132), with "taken back".
- A squash that landed, by the share of lines. The limit of 85 % was "chosen on this same data, not on a fresh set".
- Reviews and merges of colleagues, when Bitbucket is connected.
- A task made from a box keeps its number through a change of title. **Built** (#133).

## 9. The test that would prove the idea wrong

**On the first day, without the program.** Put section 7 into `lead.md`. Send ten real lines in the terminal, each ending with `(line 1)` to `(line 10)`, four of them while the AI is still at work. Then read in the store which orders and answers begin with which number.
- One order or one answer with a **wrong** number: the idea fails, for the program would say something false.
- More than one line without its number: the tie is too weak. Then try a plugin that refuses an order without a number, and test again.

What speaks for it: 209 of 250 orders had an issue number in the short label [own run]. Those were other rules and other numbers, so it proves the habit, not this case.

**On the first evening with the program.** Compare each word with git and the chat by hand. One false word: that rule goes.

**After one week.** Of all your messages that led to a helper, how many were lines from the page? Under one in five: people give work in the chat, and "Waiting for you" is taken out again. The page stays. (One in five is my choice, not a measurement.) This is the weakest point: people who work with AIs write far more messages than dated notes [earlier].

Count in the same week: how often a row was opened; how many rows stood there at once; how many "answered" rows had been read in the chat already. If most were, "answered" goes to the grey line.

## 10. What the readers found, and what became of it

**Taken, by taking something away:**
- Opening a row no longer takes the dot away. The rows "older", "17 merged" and "4 no sentence" are gone.
- Sentences typed in the chat are no wishes. 193 of 250 orders followed one steering message [earlier].
- "The whole AI is quiet" is gone.
- "Landed" means a main line, never the branch it was cut from. 23 of 26 open branches of this program lie whole inside another open one [earlier].
- The first version replaced “idle” with “no answer”. [#136](https://github.com/hmdfrds/workspace/issues/136) distinguishes an hour without work on one line.
- What landed stands behind your sentence on the page, not in a count.
- A pushed branch has no dot: at work it waits for a colleague.
- Gone: your boxes in the menu, the second entry with its own "Must read" and map, the 300 points, the automatic check message, the plugin, git's trace log, the shared file, fetching, the waiting queue after a limit, merging alone, pushing without a yes, the caret that jumps, the manual on the empty page, the false "Must read: new endpoint".
- "Never from an AI's opinion" is no longer said. The entry says "Commits of the helpers the AI started for this line". One order can name several lines.
- "Ctrl+Enter again" is gone. A changed line is a new line, unless only its date changed (#404).

**Refused:**
- *"Opened is settled" must go for every word.* Not for "answered". Reading is the whole move there, and an `x` after each answer would be a second confirming.
- *The dot depends on the lead being idle, or only on no helper running.* The fault is true, both repairs are not: one is 85 minutes late, the other too early (section 3).
- *No word in the row, only in a tooltip.* The word decides which row you open first. It fits. Shipped software keeps the reason with the item: GitHub's answers "return a `reason` key" for each notification ("REST API endpoints for notifications", docs.github.com).
- *Mark commits without a number as "not asked for" in Changes.* Most work starts in the chat and has no number. The mark would be false most of the time.
- *No counter, use the message id.* The two counters came from chat sentences. They are gone, so one counter is left. A short number is easier to copy than 30 signs [guess].
- *Fetch one branch, or without moving `origin/*`.* Both still need the network and the person's keys. The weaker word costs nothing.
- *The page in one scroll belongs to the first version.* It is the largest piece, and the test of the idea does not need it.

## 11. Left out on purpose

- Morning brief, numbers per day, commits of others: Changes has them.
- Test results, minutes, helpers, "Must read" on the row: the chat and Changes show them.
- Going on by itself after a limit: a real need, but it concerns the whole chat, not this page.
- Dates, priorities, "later", percent done, age: deciding and guilt.
- A key from other programs: not proven on Windows here.
- A general note or picture from the AI beside a line. Only the short request in section 3 has a place there.

## 12. What is not known

- The first plan was tried on old data. Later changes and their limits are recorded with each issue above.
- The clock was tried on projects in Windows. For a project in a Linux, opencode and git run in the same Linux, so they share a clock; not tried.
- When the person has changed `lead.md`, the program does not renew it (`pkg/opencode/setup.blood:38`), and the new part is missing. The lines then say "no answer" more often. The program has to say so once.
- “Answered” can still hide an edit the program could not verify. Undo followed by an identical edit counts as a match. The program cannot say who typed it last.
- The work laptop was not looked at. That colleagues review by pull request there is a guess.
