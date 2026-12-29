# Tasks

The decision for issue #91, accepted on 2026-12-25. All three steps are built. **[choice]** marks a number or a rule that somebody had to set and nobody has measured.

## 1. The one idea

**A box is a task, wherever you write it. Tasks shows all of them in one place, and a date brings one back to you.**

You write `[ ] table is cut off` on the page of the day and go on. That is all. Nobody files it, copies it or moves it to a column. It stands in Tasks, together with every other box that is still open, from all days, and with the tasks that have a page of their own.

| Place | Shows |
|---|---|
| Today | what you wrote, day by day |
| "Waiting for you" | what the AI has, and where the next move is yours |
| **Tasks** | **what you still want and nobody works on** |

The plugin Tasks of Obsidian does this job: "You can toggle the task status in any view or query and it will update the source file." (publish.obsidian.md/tasks/Introduction). We build that way, without queries to write.

It does not claim that something without a date comes back by itself, nor that a task is done because an AI said so.

## 2. The screen

```
  Tasks
  | What has to be done

  +------------------+ +------------------+ +------------------+
  | [ ] table is cut | | [ ] Sort the     | | [ ] ABC-12       |
  |     off          | |     order list   | |     Discount     |
  |     only at 1280 | |     by date      | |     codes        |
  | [  picture    ]  | |                  | |     The server … |
  | #bug             | | 21 December      | | #orders          |
  +------------------+ +------------------+ +------------------+

  Done >
```

- A card is at least 264 points wide and at most four stand side by side [choice]: 2 in a window of 1280, 3 at 1440 and 1600, 4 at 1920.
- Rows with one upper edge. The order is read like text, and the arrow keys mean what one sees.
- Title at most three lines, title and first line together at most four, the first picture of the page at most 150 high [choice].
- On a blocked task the reason takes the place of that first line. The card grows until the whole reason fits. Block and Go on stand beside the title so the date, tags and Reply have their usual space below.
- A card with a day is a box on that day. A card without one has a page of its own.
- Newest day first. On one day the pages stand before the boxes, and the boxes stand as on their page.
- What was ticked, deleted or given to the AI stays grey in its place until one leaves Tasks, the first two with "Undo". So nothing moves under the mouse.
- "Done" folds open rows, newest first. Nobody has to open it. It is there for the wrong click, and for "what became of it".
- The page of a task is a page like any other, with "Give to the AI", "Done" and the bin above it. Boxes on it are steps of this task and no tasks of their own.

The box to tick is always drawn, not only under the mouse as first planned: a card shows what it is, and the keys can use it.

### While Tasks reads

| View | Empty | Waiting for a read | Failed read |
|---|---|---|---|
| Cards | [The title field is ready](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-board-empty.png?raw=true) | [At first](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-board-first.png?raw=true), then [the previous cards](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-board-wait.png?raw=true) | [Keep the cards and name the folder or file](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-folder.png?raw=true) |
| Open page | [Write here](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-blank.png?raw=true) | [Keep the text and the caret](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-open-wait.png?raw=true) | [Warn above this page](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-after.png?raw=true) |
| Parts of a request | [No more missing parts](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-parts-empty.png?raw=true) | [Keep the last result](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-parts-wait.png?raw=true) | [Keep the filter and show the error](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-parts-error.png?raw=true) |

The reader checks a failed file again even if its timestamp stayed the same. A page shows a warning only for its own file or the whole folder. A [save error](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/pictures/91-unsaved.png?raw=true) comes first. A current successful read clears the read warning. [Pictures and checks](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/trials/91-task-states/after.md) · [Where the 72 ideas from the review went](https://github.com/hmdfrds/workspace-evidence/blob/4ea53679fa390bf2679a8444d81e204973894b71/docs/design/trials/91-task-states/ideas.md)

## 3. The rules

**1. What is a task.** An open box at the start of a line on the page of a day, or a file in `Tasks` that is not done. One line is one task. What stands below a box is not part of it.

**2. When it stands in Tasks.** When it is open and the menu does not show it.
- Given to the AI: the menu has it, with its word. It leaves Tasks. When the AI cannot be reached, it stays and says "not sent"; nothing is kept to be sent later.
- Taken away in the menu with `x`: the box is still open, so it stands in Tasks again.
- "answered" and opened: the row leaves the menu, the open box is back here with that word, and with "Reply": the next message is about it.

**3. When it is over.** When you tick it, or when git says that it landed ("in develop"). A tick always ends a task, whatever git says. The program never ticks a box by itself: the word behind it says why it is under "Done".

**4. A date brings it back.** From its date on it stands in "Waiting for you" until it is ticked, given away, gets another date, or loses it by `x`.
- It has a row of its own there, above the other rows, the oldest date first. A click opens it where it stands. With the mouse on it there is a box to tick, and `x`, which takes the date out of the line.
- As long as the menu shows it, it is no card. After `x` it is one again.
- The word is "for 25 December", also when that day is over. No "late", no red, no count.
- Tasks that can go ahead stand first, then those with a reason to wait. Within each group the undated tasks come before the future ones, the nearest date first.

**A page made from a box** (#133). The day and the original words still lead to it after a change of title. The same words on a different day start a different task. The menu shows the original request when work begins. A different page title has its own line below it. Reply stays with that page.

**Add part** on a linked page opens the cards of this request. Write a title and press Enter to give another part its own page. Each has its own reply. While several pages share a box, ticking or deleting one leaves the box alone. The first page keeps the original reply even if the other pages came later. Withdrawing it never moves that reply to a sibling.

- **3 not there yet** on Today opens the three pages whose linked work git last saw outside the main lines. A tick says nothing about delivery. Two pages can share a commit.
- **Not checked** means there is no current result with a surviving commit. A new order can put a page back here. With both kinds present the first click shows the missing ones. **Show all** includes unchecked and landed pages.
- **All landed** needs evidence for every remaining page. Delete withdraws a part and Undo brings it back. No total is kept.

**Older pages and tasks made without a link.** A file stands for boxes with its title on its own day and before. Of two pages with the same title the nearer one on or after the day wins (#357). A file whose name gives no day stands for all days. A tick says "done" or "done (AI)" (#404).

A date can change without breaking the link. A date typed behind a linked box brings back its first page, and `x` takes the date from both. When the date is the only word, it identifies the box.

Two equal boxes on one day are one card, and the first open one is ticked.

### When you have to wait

[Why a separate field](https://github.com/hmdfrds/workspace-evidence/blob/b730d5ee0c3c2da83caad86f8f470cdf9219341b/docs/design/rounds/tasks/552-blocked.md) · [Try it in a note](https://github.com/hmdfrds/workspace-evidence/tree/b730d5ee0c3c2da83caad86f8f470cdf9219341b/docs/design/trials/552-blocked)

Press **Block** on an open card. Type one line and press Enter. **Esc** leaves it alone. The card says **Blocked · Waiting for test data**. Click the reason to edit it. **Go on** removes it. You can also type the field in a box or in the first line of a task page.

```md
- [ ] Check the table #orders @blocked(Waiting for test data) @friday
```

A reason is the whole mark. There is no second switch to keep in step. A tag such as `#blocked` is an ordinary tag. A date in the reason is just a word. The Friday outside it still brings this task back. Ticking hides the reason. Taking the tick away brings it back.

- Leave a space on either side, or end the line there. Parentheses can be nested. Write `\)` for a lone closing parenthesis, `\(` for a lone opening one and `\\` for a backslash. The card writes those signs for you. Keep passwords in Secrets.
- Code, links and words under the title cannot block the task. A blank or unfinished field, two fields on one line or a field with no task name needs a correction on the page. Go on cannot guess which words to erase.
- A new reason goes on the page title when the task has a page. Otherwise it goes on its box. **Make a page** leaves the original reason in its box. A task with reasons in more than one place shows each with its source. Go on changes just that source. The first part of a split request keeps the reason of the original box.
- Each click checks the page, box and task again before writing. A newer title or a box that belongs to another task now needs a fresh click. A refused save leaves the draft in the field. **Undo** on the board restores the previous spelling.

[The comparison and typing trial](https://github.com/hmdfrds/workspace-evidence/blob/b730d5ee0c3c2da83caad86f8f470cdf9219341b/docs/design/rounds/tasks/552-blocked.md) led to [#552](https://github.com/hmdfrds/workspace/issues/552). The reader and edit are in `pkg/markdown/blocked.blood`. The board finds the sources in `pkg/tasks/blocked.blood`. The owner of each page saves it and keeps its undo history.

## 4. Dates

- You type `@friday` and a space or Enter. At once it becomes `@2026-12-25`. Ctrl+Z brings back what you typed.
- Known: `@today`, `@tomorrow`, and the days of the week, whole or with three letters. It is the next such day after the day it is now, never after the date of the page. `@2026-12-25` can be typed as it is.
- Without a space behind it, it becomes a date when the caret leaves the word or the page. Otherwise a day typed last would be forgotten without a word.
- A date on a line without a box gives the line its box, in the same step back.
- The date counts in a box line and in the title of a task, nowhere else, and only there a typed word becomes one. Of two dates in a line the last one counts.

## 5. Keys and clicks

| | |
|---|---|
| Ctrl+N, everywhere but in the Wiki | the line on top of Tasks. After Enter or Esc one is back where one was. On Tasks the line stays for the next one |
| Ctrl+F on a page | searches it ([find-in-page.md](find-in-page.md)) |
| Ctrl+L on a page | puts a box before the line, or takes it away. It never ticks: a key with two results is guessed wrong |
| `[]` then Space at the start of a line | makes an empty box on a day, task or wiki page. Only the boxes on days become cards |
| arrow keys, Home, End, Page up, Page down | between the cards; from the first row up to the line on top |
| Enter on a card | opens it: the page of the task, or the day with the caret at the end of the line |
| Space on a card | ticks it, or takes the tick away |
| B on a card | write or edit the reason. Enter saves and Esc cancels |
| Ctrl+Z on the cards | undo the last change of reason |
| Delete on a card | a file goes to `Tasks/Deleted`. Of a box only the box goes, the words stay |
| Esc | from the page of a task to its card, from the parts to all tasks, from the cards to the line on top |
| Ctrl+Enter on a card or on the page of a task, or a click on the arrow of the card | gives it to the AI. What it has already gets a reply |

Ctrl+L is the key of Obsidian for "Toggle checkbox status" (forum.obsidian.md/t/shortcut-for-checkbox/47335).

## 6. Where each fact comes from

| Fact | From |
|---|---|
| open boxes of all days | the files `Today/*.md`; the page on the screen comes from memory, for it is newer |
| tasks with a page | the files `Tasks/*.md` |
| done | `- [x]` on the day; `done: yes` in the head of a file, `done: yes (AI)` when the AI ticked it |
| reason for waiting | `@blocked(reason)` on the open box or task title |
| when written | the date of the page, the name of the file |
| the word (with the AI, not pushed, in develop …) | `sent`, from the chat and git ([today.md](today.md), section 6) |

**What is given.** A box is given as Ctrl+Enter on its day gives it: its words. A task with a page is given whole: its title, and below it `The page: Tasks/20261224-163012.md`. In `lines.json` that address stands in place of the day, so the task is still the same one when its title changes. A line on a day whose task has a page takes the page along.

**The file of a task.** An ordinary task needs no head until it is ticked. Make a page and `from_day` record where the request began. Each part carries the first page's number, including the suffix if two files were made in one second.

```md
---
from: {"id":"20260307-120201","day":"2026-03-05","words":"Explain the changes"}
---
# Show a call to a removed address
```

The number comes from Workspace and works offline. The chat assigns a separate number only when a page is given. Keep `from:` and unknown lines like `stage:` when editing the head. Two numbers claiming one box, or one number claiming different requests, leave the box separate. [Ten examples](https://github.com/hmdfrds/workspace-evidence/blob/baa29e2d557bed7080c2dcdd3fe1e64a45e5ce7f/docs/design/trials/133-ten-orders/links.md) show what can and cannot be inferred.

**Reading** happens in a worker. All files once at the start, then only those whose time or length changed (`pkg/files/changed.blood`). 1,000 files of 40 lines take about 60 ms to read, listing them with their times 2 ms (measured with Python on the PC of this project, 2026-12-25). An answer that is older than what the program wrote meanwhile is thrown away and asked for again.

**Changing a box on a day from here.** The line is looked for by its words in the file as it is now. If that day is open, the change goes through its editor, so that Ctrl+Z knows it. If the line is not there any more, nothing is written and the card is again what the page says.

**One folder for pictures.** Every new picture goes to `Pictures/`. `Today` and `Tasks` write the same address for it, so a line that is moved between them keeps its picture. Older pictures stay where they are and are still found.

**Pictures on cards.** The window holds 256 at most (`app/pictures.blood`), so the first 60 cards with a picture have theirs [choice], in the size of a card.

**Where the code goes.** `pkg/tasks` has the rules (`card.blood`), the linked requests (`parts.blood`), the cards (`board.blood`), the page (`page.blood`) and the files. `pkg/today` reads the boxes of the days, `pkg/sent` says what became of them, and `app/boxes.blood` brings the three together. No area knows another one.

## 7. What the AI is told

Only the person asks for work. The AI can make a task without starting it. It never writes on a day.

**Make tasks from Today.** The leading AI picks the actions. Its `from_day` tool sends the address and one exact line to the [open window](architecture.md#the-door). The task has the line's words as its title. Its `from:` holds the day, the words the line is known by, and the page number. A click on “From 4 January” goes to that line. Alt+Left comes back. If the line has changed or occurs twice, Today says so.

A retry checks the files, including finished and deleted pages (`pkg/tasks/from_day.blood`). It keeps a changed title, says when a task was deleted and stops if a page could not be read. The window takes one request at a time. It writes a complete new file under a free name (`pkg/files/create.blood`). A save it cannot confirm is reported as uncertain. The AI asks before trying again.

**Change a task.** The window ticks, unticks, deletes and restores a page by its address (`pkg/tasks/act.blood`). It checks the disk first. A task that somebody has open cannot be deleted. A tick by the AI says `done: yes (AI)` in the head. The link and all other fields stay.

**A lesson on request** ([#148](https://github.com/hmdfrds/workspace/issues/148)). Ask about a finished task in the chat. The answer gives the problem, the fix and a check for next time in up to three sentences. Open its change to see what happened then. Open a file link to see what the [Map](map.md) knows about that place now. The code may have changed since.

A tick alone cannot identify a change. If the title fits two tasks, the lead asks which one. It says what it could not verify. The lesson stays in the answer. [Three finished tasks and nine sentences checked](https://github.com/hmdfrds/workspace-evidence/blob/f53176119e1a91de649049545aab48f9fa67c77a/docs/design/trials/148-lessons/README.md).

## 8. The order

1. Cards of all open boxes and files, tick, Delete, Undo, Ctrl+L, "Make a page", Ctrl+N with the way back, "Done", one folder for pictures. The stages go. **Built.**
2. Dates, and their rows in "Waiting for you". **Built.**
3. Giving from a card and from the page of a task, the answered ones with "Reply". **Built.**
4. A task made from a box keeps its number. A request can have several parts (#133). **Built.**

Later, each only after its own trial: a date drawn as "25 December"; the AI knows the open tasks; tickets of Jira.

## 9. Left out on purpose

- **Columns and stages.** They go false when nobody moves the cards, and moving them is a chore. What "Doing" was, the menu says from facts.
- **Priorities, estimates, assignees, reminders with a time, repeating tasks.** Nobody asked.
- **Counts** beside "Tasks" or "Done", "late" in red. Nobody wants to be nagged.
- **Pulling cards** into an order of one's own. The order comes from the day.
- **A filter in the line on top.** Search is one key away.

## 10. Known weak points

- Correct a word of a box after it was given to the AI, and the box stands here without its word while the menu goes on with the old words.
- Two boxes with the same words on two days are two cards.
- Changing the words of the box itself can still break the link. An older page without a link can lose its box on a rename.
- Git can show where a commit landed. It cannot say whether the work met the request. Reply or a new part can keep the rest in view.
