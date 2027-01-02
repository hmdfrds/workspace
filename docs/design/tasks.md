# Tasks

## 1. The one idea

Write `- [ ] Call the hall` on a [daily page](today.md). It appears in Tasks. Open the card to go straight to that line, or choose **Make a page** when you need room for details.

You can also start with a task page. Its first line is its title. Boxes inside a task or wiki page stay on that page. Only boxes on days make cards.

## 2. The screen

The title field comes first. **Ctrl+V** with a picture puts it beside the title ("1 picture ×"), and Enter puts it on the page below. Each part of a request keeps its own. Without a few words there is no task, and the picture waits ([#1286](https://github.com/hmdfrds/workspace/issues/1286)). Filter the cards by tag. Open **Done** for finished work. Tick, delete or give a task to the AI and its card stays grey in place until you leave. **Undo** is there for a tick or deletion. Taking a tick away opens the boxes that this tick closed, whatever happened to its card in between and also where a box has moved on its day or got a date or a reason. A box whose words are others by now, or that several pages share, stays as it is. Was the task ticked elsewhere or before Workspace started, its newest box opens, for an older one with the same words can be older work (#1186).

Cards run left to right. Those you can work on come first, then those with a reason to wait. Each group starts with undated tasks, newest day first. On the same day, pages precede boxes. Boxes follow their order on the day. Future tasks follow, nearest date first.

`pkg/tasks/board.blood` fits up to four cards across, allowing 264 points per card. A title takes up to three lines. The title and hint share four. A picture takes up to 150 points. A reason replaces the hint and the card grows to fit it. A task page has **History**, **Give to the AI**, **Done** and a bin above the text. If the labels would wrap, the actions move together to a second row.

### Earlier words

Open **History** on a task page, choose an older version and press **Put words back**. Ctrl+Z undoes that one edit. The title, text, date and any `@blocked(reason)` come back together. The tick, the link to the day and other header lines stay as they are.

[History](wiki-history.md) records the edit as yours. The page must still be open and unchanged since History opened. The words stand there at once and are [saved like typed ones](#who-writes-the-files): what another program wrote in other lines meanwhile stays (`pkg/tasks/version.blood`, #699, #938).

### While Tasks reads

| View | Empty | Waiting for a read | Failed read |
|---|---|---|---|
| Cards | [The title field is ready](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-board-empty.png?raw=true) | [At first](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-board-first.png?raw=true), then [the previous cards](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-board-wait.png?raw=true) | [Keep the cards and name the folder or file](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-folder.png?raw=true) |
| Open page | [Write here](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-blank.png?raw=true) | [Keep the text and the caret](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-open-wait.png?raw=true) | [Warn above this page](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-after.png?raw=true) |
| Parts of a request | [No more missing parts](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-parts-empty.png?raw=true) | [Keep the last result](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-parts-wait.png?raw=true) | [Keep the filter and show the error](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-parts-error.png?raw=true) |

A page warns about its own file or the whole folder. A [save error](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-unsaved.png?raw=true) comes first. A successful current read clears the read warning and keeps the draft and selection.

## 3. The rules

`pkg/tasks/card.blood` puts each open task in one place.

- A task with the AI appears in **Waiting for you**. An open card that says “not sent” could not leave Workspace, or OpenCode does not have it. “Delivery unconfirmed” means the chat may have received it. Workspace [asks](conversation.md#an-order) with the next connection. Check the chat before giving a new order.
- Remove the row with ×, or read its ordinary answer, and the open card returns. **Reply** continues the same request.
- A tick or a change that Git finds in the main line puts the task under **Done**. Git leaves the box itself untouched. You judge whether the work meets the request.
- A date brings the task to the menu until you finish it, give it away, move the date or remove it with ×. The earliest reminder comes first.

### One request, several parts

**Make a page** links the page to its box by day and words. It is not offered while the tasks cannot be read, for the box may have a page (#904). A new page title keeps that link. Changing a date keeps it too. Changing the words on the day can break it. On one day two identical open boxes share one card. A tick changes the first open one.

**Add part** opens the cards of this request. Type a title and press Enter for another page with its own reply. All parts carry the first page's number. A reply stays with its page. While several pages share a box, ticking or deleting one leaves the box alone.

| On Today | What opens |
|---|---|
| **3 not there yet** | The three parts whose commits Git found outside the main lines. Two parts can share a commit. |
| **Not checked** | Parts where the latest answer has no known surviving commit, or where the answer is still missing. A new assignment can put a part here again. |
| **All landed** | Git found the changes of every remaining part in the main lines. |

When some parts are missing and others unchecked, the missing parts open first. **Show all** includes the rest. Delete withdraws a part and Undo brings it back. A tick alone says nothing about delivery.

A page made separately can stand for a box with the same title. `pkg/tasks/homes.blood` takes the nearest page dated on or after that day. A file without a date comes last. Explicit links take precedence. The same words written on two days can be two requests.

### When you have to wait

Press **Block** on an open card. Type one line and press Enter. **Esc** leaves it alone. The card says **Blocked · Waiting for test data**. Click the reason to edit it. **Go on** removes it. You can also type the field in a box or in the first line of a task page.

```md
- [ ] Check the table #orders @blocked(Waiting for test data) @friday
```

The mark `@blocked(reason)` holds the entire state. `#blocked` is an ordinary tag. A date inside the reason is text. The Friday outside it still brings the task back. Ticking hides the reason. Unticking shows it again. A card that you tick, delete or give away stays in its place at the end until you leave Tasks (#1186).

- Leave a space on either side, or end the line there. Parentheses can be nested. Write `\)` for a lone closing parenthesis, `\(` for a lone opening one and `\\` for a backslash. The card writes those signs for you. Keep passwords in Secrets.
- Code, links and words under the title cannot block the task. A blank or unfinished field, two fields on one line or a field with no task name needs a correction on the page. Go on cannot guess which words to erase.
- A new reason goes on the page title when the task has a page. Otherwise it goes on its box. **Make a page** leaves the original reason in its box. A task with reasons in more than one place shows each with its source. Go on changes just that source. The first part of a split request keeps the reason of the original box.
- A click changes exactly the box or the title that the card shows. If that line is another one by now, it needs a fresh click. A reason in a title stands there at once and is [saved like typed words](#who-writes-the-files). A reason on a box is on its day at once and [saved with it](today.md#saving-a-day). **Undo** on the board restores the previous spelling.

## 4. Dates

Write `@today`, `@tomorrow`, a weekday or its first three letters. A weekday means the next such day from now, even on an earlier page. Space, Enter or leaving the word or page turns it into a date such as `@2026-12-25`. You can type that directly.

On a daily action line this also adds a box. Ctrl+Z undoes the conversion in one step. A date counts on a box or in a task title. The last date on the line wins. A date on a linked box reaches the first page. Removing the reminder takes the date from both.

## 5. Keys and clicks

| Key | What happens |
|---|---|
| Ctrl+N | New task. Enter or Esc returns to where you were. In the Wiki this makes a page. |
| Ctrl+V in the title | Put the copied picture on the page that Enter makes (Windows only so far). What it asks of the clipboard is done before the next key counts (`State.settle_clipboard`). |
| Ctrl+F on a page | [Find in this page](find-in-page.md) |
| Ctrl+L | Add or remove the box on the selected lines. Ticks stay a separate action. |
| `[]` then Space at the start of a line | Make an empty box |
| Arrows, Home, End, Page Up and Page Down | Move between cards. Up from the first row reaches the field. |
| Enter on a card | Open its page or go to its box |
| Space | Tick or untick |
| B | Enter or edit a reason. Enter saves and Esc cancels. |
| Ctrl+Z on the cards | Undo the last change of reason |
| Delete | Move a page to `Tasks/Deleted` or remove a box and keep its words |
| Esc | Return from a page to its card or from the parts to all tasks |
| Ctrl+Enter or the arrow on a card | Give the task to the AI |

## 6. Where each fact comes from

| Fact | From |
|---|---|
| Boxes | `Today/*.md` and the text in the open editor |
| Pages | `Tasks/*.md`. The name records when it was made. |
| Done | `- [x]` or a header line of `done: yes` or `done: yes (AI)` |
| Waiting | `@blocked(reason)` on a box or title |
| Delivery and replies | The [word on the line](today.md#3-the-words) from `pkg/sent` |

An open page can have just its title and text. A linked page keeps its source in the header, even if two pages were created in one second. Workspace assigns the page ID locally. The chat assigns a separate number when the page is sent.

```md
---
from: {"id":"20260307-120201","day":"2026-03-05","words":"Explain the changes"}
---
# Show a call to a removed address
```

The worker lists the names, then looks at one file a step and reads those that are new or changed (`pkg/files/changed.blood`; [what may happen between two steps](saving.md)). A file is known by its time and length. It retries a failed read even at the same timestamp. A file that was written less than 3 seconds before the look is read once more at the next one, for some disks count time in steps of two seconds and a second change would look like the first (#951). [Reading and listing 1,000 files](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/tasks/design.md#6-where-each-fact-comes-from). When you change a box, Today finds the exact line again. The open editor handles its own undo. If the line is gone, the card follows the page.

Days and tasks share `Pictures/`. A card can show the first picture on its page. The board asks for up to 60 distinct pictures (`pkg/tasks/card.blood`).

### Who writes the files

The window writes no task. What you do stands on the card at once and goes to [one keeper](saving.md), which does one wish after the other and is the only one that knows what the files hold (`pkg/tasks/keeper.blood`, #938).

```mermaid
flowchart LR
  P[you type, tick, delete] --> W[the card changes at once]
  A[an AI asks] --> W
  O[another program writes] --> F[(Tasks/*.md)]
  W -- "wish 7" --> K[the keeper, in the worker for files]
  K <--> F
  K -- "receipt 7: what became of it, and every file that is another one now" --> W
```

- **Two pictures of a task, each with one owner.** The keeper has what the files hold, the window what stands on the screen. Whatever another program or an AI changed comes with the next receipt. A task with newer words here keeps them, and they go over it with the next save.
- **What the disk refuses.** Typed words stay, with a line that says so, and every look tries again. A task that could not be deleted is on the board again, and one that could not come back is among the deleted ones. If that is because another task has its place by now, the board shows that one at once. If you clicked once more meanwhile, only the last click counts.
- **An AI asks the keeper too.** Its request stands behind everything that you did until then. So it never works with a file that is older than what you see. A card that it deletes while you look at the board stays in its place, as after your own click, and says “deleted (AI)” with **Undo** (#1180).

### A tick on the day

The box changes on screen at once. [Today](../../pkg/today/boxes.blood) compares the previous day with what you are saving. A click or a typed tick can close the task. Undo before saving cancels it. If the same request appears twice on one day, both copies must be ticked. Adding or removing a copy, moving a line or reloading a file gives no order to change a task.

1. [Tasks](../../pkg/tasks/from_box.blood) records the day, a fingerprint of the words, the number of copies, the tick, the file and its version in `Tasks/pending-boxes.json`. If Tasks has yet to load, the page cannot be identified or the list cannot be saved, you get a warning. You can still save the day.
2. When the day is saved, [the window](../../app/boxes.blood) says so to the keeper. It reads the task again, and then the tick can go there. If you close the window first, the next start can finish the check.
3. A draft still waiting on either file holds the change. Only the named day counts. A copy saved beside it cannot tick a task. A line above the box can move it. The same words must still belong to the same single page.
4. An agreeing task needs no write. Otherwise Tasks checks its contents, file identity and last write time before changing the tick. A replacement, a new part or different words can stop the change. A busy file gets another try.

If another program replaces the pending list, Workspace stops using the old one and asks you to open it again. An editor outside Workspace can still change a link after the worker reads it, or write between the last check and the save. A change that leaves the same identity, time and text looks the same. [Tests on disk](../../app/saved_day_tests.blood) cover the order of saves and restarts. [Task tests](../../pkg/tasks/from_box_tests.blood) cover a late reply and a second part.

### When one click changes several files

**Delete**, **Undo**, a tick and removing a reminder can change a task and boxes on several days. A box without a task file stays entirely with Today. A command from the AI changes the task alone.

1. The card shows the click at once. [The keeper](../../pkg/tasks/linked.blood) records it in `Tasks/pending-boxes.json` before it changes the task. If it cannot be recorded, the card is what it was, and what you typed since stays. A refused move leaves the day alone. A save still waiting on the disk keeps its boxes waiting too. An unreadable list stops a linked click. You can still type and save.
2. It checks the saved bytes and, for a move, both locations. It records that answer before releasing any day. A later edit of the body keeps the outstanding work. A second click on the same task waits. If a box is still open because a deletion is unfinished, it does not make a second card.
3. [The window](../../app/boxes.blood) groups the confirmed clicks by day. [Today](../../pkg/today/linked.blood) checks the line, its words and the code fences in one copy of that page. A click remembers no row, for a line can come above it, and after **Delete** it is no box any more that Tasks could look for. It remembers [which of the lines with these words](../../pkg/markdown/boxes.blood) it was: "the second of two" (#1204). A tick, a date and the box itself do not count as words. With more or fewer such lines than at the click nobody knows which one was meant, and then that task's edits on the day stop, as they do when the line changed. Two claims on the same line cancel both. Other tasks can still share one save. The click stands on the day at once and counts as done when the day is saved.
4. The window checks again on a refresh, at close and when opening the folder. A busy day stays on the list. A finished day drops out. Already correct rows need no second write. After a restart a newer day may mean you undid the change yourself. Workspace leaves it alone and asks you to check it.

If the disk refuses a [list write](../../pkg/tasks/pending.blood), Tasks reads it back. The exact new text counts as saved. If even the check fails, the next look compares the file with both versions. A different list belongs to someone else and stays untouched.

A click that could not be recorded needs another click. For a task already accepted, changes to the list stay in memory and get another try. Its warning goes when the check or save succeeds. A refused move still says why it failed. [The window test](../../app/refused_tests.blood) tries both kinds of refusal at each write.

The record keeps the file name, operation, dates, which of the equal lines it was, and fingerprints of the expected text. Undo of a reminder also keeps the removed dates, spaces and positions. The task body and the lines themselves stay out of the record.

These are separate file saves. You can see one finish before another. The checks cannot distinguish a file replaced with identical words and the same modification time. Nor can they tell equal lines apart: when ours was moved past another one, or was changed while an equal one came elsewhere, their number stays the same and the box goes to the other one (#1204). A newer unrelated edit can also stop a recovered change. [Tests on disk](../../app/linked_box_tests.blood) cover a refused move, a delayed save and restarts.

## 7. What the AI is told

Only you ask for work. Creating a task leaves the work itself for later. When you tell the lead in the chat to keep something for later, it makes a task with your own words and your reason, and writes out what "the second one" was. A month later nobody has that chat in mind ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1138-sentences/README.md), #1138). Sending a box gives its words. A page goes with its address so that a new title keeps the same conversation.

**Give a page.** From the card, the open page or its line in Today, Workspace [checks the saved words](../../pkg/tasks/give.blood) against the page you chose. A changed, missing or unsaved page stops the request. The same goes for a password still in the text. For a line of Today the whole day has to be saved and readable too, and without such a password. What was typed there since is no reason to stop, for the AI reads it there. Check the page and try again. The AI reads the file later, so it can still see an edit made after this check.

**Add to the page while the AI works** (#1137), or below a line of Today (#1250). Just write. When a helper is done, its report asks Lead to read the page again before it answers, and what came in meanwhile belongs to the wish.

```mermaid
sequenceDiagram
  You->>Lead: The mail has the number. The page: Tasks/...
  Lead->>Helper: 47: number in the mail
  You->>Page: Also in the subject.
  Helper->>Lead: done
  Note over Lead: the program, beside the report:<br>read Tasks/... again before you answer
  Lead->>Page: reads it again
  Lead->>Helper: 47: number in the subject
  Lead->>You: 47: In the text and in the subject.
```

- **The program says it where it is needed**, and no rule in the long text for Lead does. [Measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1137-added-meanwhile/README.md) with two models, real helpers and a made-up shop:

| | a later wish is kept |
|---|---|
| before | 0 of 10 |
| one sentence among the rules for Lead | 5 of 16 |
| **the same sentence in the report of the helper** | **17 of 17** |

- **Nobody is sent to work for a mended word or a private note**: 0 of 7. In one of them the answer says that the note asks for nothing.
- **The program reads nothing and keeps nothing for it.** The number in front of the helper's order names the line, and the message of the line names the page ([lead_tool.blood](../../app/lead_tool.blood)). So the window may be closed, and the note is the same whether something came or not. Lead reads the page with its own tool, and what stands there by then goes to the AI provider, as it did at the beginning. Nobody looks for a password a second time.
- **The lines that changed do not stand in the report themselves.** They were kept as well as with the note (16 of 16). But the program would have to keep each page as Lead got it and compare it in every request, and be open for that.
- **A line of Today goes with its day**, `The line: Today/2026-12-24.md` ([giving.blood](../../app/giving.blood)). Lead reads there what is set in below the line: points that you did not select, and those that you add while it works. The other lines of the day are none of the wish. When one helper did several lines of a day, its report speaks of all of them: 25 of 26 later points were kept, and Haiku lost one. [Measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1250-below-a-line/README.md) in the same shop:

| | added while it works | there already, not selected | works on another line of the day |
|---|---|---|---|
| before | 0 of 5 | 0 of 2 | 0 of 11 |
| **the message names the day, and the report asks for it again** | **20 of 20** | **10 of 10** | **0 of 46** |

- **A line that has a page goes with both**, the page and below it the day (#1270), and the report asks for both again. Each place is named for itself, so there is no second rule for such a line. Until then it named the page alone, and what stood below the line on the day was missed. [Measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1270-page-and-day/README.md) in the same shop: of the points that came below the line on the day 15 of 15 are in the code (before 0 of 5), of those that stood there unselected 8 of 9 (before 1 of 3), of those on the page 15 of 15, and nobody worked on another line of the day.
- **The price:** Lead reads the whole day for each line of it, with a page or without, so the AI provider gets its other lines too (Firda said yes on 2 January 2027). Before, it read a day when you asked about it, and seldom by itself. So a line stops for the same reasons as the page of a task: a password without a name anywhere on that day, one that you are still typing, or a day that could not be saved or read. Workspace looks at the file once more before it says so.
- **You see nothing of it.** It is made anew for each request and not stored in the chat.
- **Not covered:** a helper whose order has no number in front gets no note in its report. Haiku wrote 7 of 49 orders like that, most of them for a last check ("Check csv export change"). So what you add while that check runs is not asked for. What you add after the answer needs "Reply". A task that you give from Tasks goes with its page alone, also when it stands on a day. When OpenCode has shortened a long chat and the message of the line is gone, there is no note.

Tests: [lead_tool_tests.blood](../../app/lead_tool_tests.blood), and with the real OpenCode [live_tests.blood](../../app/live_tests.blood).

**Stop** in the chat interrupts the [current work and its helpers](agents.md#pause-go-on-and-stop). It applies to the whole chat. Changes already made stay in place. You can give a different task next. Its answer belongs to its own line. An answer alone leaves the task open.

Workspace saves the line number and the message ID together before [asking the chat to send](../../app/giving.blood). If that save fails, nothing goes out. A reply that could not be saved leaves the earlier answer in place. The copy of open lines for the AI can be made again. Its failure alone does not stop the request.

**Try again.** Give the same task in the same chat to reuse its message ID. Workspace compares the saved request, selected text, [picture contents in the message](agents.md#sending-pictures) and the task revision. OpenCode receives those pictures with the message. It still reads the task page later. If the request changed, check the chat before dismissing the unconfirmed row. A new order can start a second run. Dismissing a row cannot cancel either run.

**Make tasks from Today.** The leading AI picks the actions. Its `from_day` tool sends the address and one exact line to the [open window](architecture.md#the-door). The task has the line's words as its title. Its `from:` holds the day, the words the line is known by, and the page ID. A click on “From 4 January” goes to that line. Alt+Left comes back. If the line has changed or occurs twice, Today says so.

On a retry, only a clear `from:` link can give “Already in”, even after a title change or a tick. A matching title under the [box rule](#one-request-several-parts) is a possible match. Workspace tells you to check Tasks and leaves the files alone. It reports a deletion, a damaged link or a read failure before a possible match (`pkg/tasks/from_day.blood`).

The window takes one request at a time. It writes a complete new file under a free name (`pkg/files/create.blood`). A save it cannot confirm is reported as uncertain. The AI asks before trying again. [History](wiki-history.md#the-rule-that-matters) can still identify a confirmed change as the AI’s without changing that answer.

**Change a task.** Lead and the terminal send the same commands to [Tasks](../../pkg/tasks/act.blood). For an existing task, first ask `tasks inspect Tasks/x.md`. It gives the state, a short title and a version. You keep the keys. A request cannot delete a task you have open or dismiss a reason you are typing.

| Request | What happens |
|---|---|
| `create` | Give a free name such as `Tasks/20261224-163012.md` and text beginning with `# Title`. An identical page there can answer `Already`. A different page, a surviving part of a split task, or a copy in Deleted keeps the name. |
| `edit` | Give one exact passage and its replacement. Zero or several matches stop the edit. Windows and Unix line ends match. |
| `append` | Add the given words, including any line breaks. Works on an empty page too. |
| `join` | Give both versions. Copy the source body after the destination text once. One Undo in the destination takes that edit back. Both addresses keep working. Deleting the source takes a separate request. |
| `tick`, `untick` | Change only the state. An AI tick says `done: yes (AI)`. |
| `delete`, `undo` | Move the task to Deleted or bring it back. Use its original address for either. |

[Text edits](../../pkg/tasks/text.blood) keep the whole header. The window owns `done:` and sets `from:` when it makes a linked task. Other header fields belong to the person. Dates, tags and reasons are words on the page. No task command writes to Today.

[The version](../../pkg/tasks/version.blood) covers the saved words, the deleted copy and any words that the disk refused. What you typed is saved before each request, with your name in the history (`State.ask`, `pkg/tasks/given.blood`). If the AI had not seen those words, the request stops and changes nothing. It also stops while the disk refuses them. Tasks checks the result on disk before saying `Done`.

- Repeating a confirmed tick, untick, delete or undo can say `Already` while the result still holds. It cannot write. An edit spends its version. Bringing a task back through Workspace retires the old version even with identical words.
- Each window keeps versions for up to 128 tasks. Closing it or losing an entry means you must inspect again. A list never gives a new version.
- A version proves which task was read. It cannot prove a person's intent. After a refusal or a lost answer, the AI checks what happened and asks before making a fresh change.
- Other programs can write between the check and the save. An identical replacement entirely between reads can go unseen. If the outcome cannot be confirmed, the window returns `Unknown`.

**A lesson on request** ([#148](https://github.com/hmdfrds/workspace/issues/148)). Ask about a finished task in the chat. The answer gives the problem, the fix and a check for next time in up to three sentences. Open its change to see what happened then. Open a file link to see what the [Map](map.md) knows about that place now. The code may have changed since.

A tick alone cannot identify a change. If the title fits two tasks, the lead asks which one. It says what it could not verify. The lesson stays in the answer.

[Decisions and trials](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/tasks/design.md)
