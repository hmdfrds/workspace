# Tasks: the final design

For the one who builds it. 2026-12-25, after 10 rounds and two readings that looked for faults.

How to read the proofs (`scratchpad` is `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/08b0d163-d67a-4e79-89f8-04aaa678b0d6/scratchpad`):
- `app/…`, `pkg/…`, `README.md` are files of the program in `scratchpad/w-today`, commit a73ec00. Read for this text.
- `foundation.md` and `today/design.md` are in `scratchpad/council`, `context.md` is in `scratchpad/council/tasks`.
- `opencode/…` is `C:/Users/Firda/src/opencode-v2.6.4/packages/…`.
- **[own run]** was run for this text. **[reader]** was run by one of the two readers and not repeated.
- **[guess]** is a guess, **[choice]** a number or a rule that somebody has to set and nobody has measured.

Nothing of this has been built or run.

## 1. The one idea

**A box is a task, wherever you write it. Tasks shows all of them in one place, and a date brings one back to you.**

You write `[ ] table is cut off` on the page of the day and go on. That is all. Nobody files it, copies it or moves it to a column. It is on Tasks, together with every other box that is still open, from all days, and with the tasks that have a page of their own. When it carries a date, it stands in "Waiting for you" from that day on, until it is done.

Why this is a module of its own:

| Place | Shows |
|---|---|
| Today | what you wrote, day by day. An open box of 10 December lies three weeks down the page |
| "Waiting for you" | what the AI has, and where the next move is yours |
| **Tasks** | **what you still want and nobody works on** |

No other place shows the third. What it does for the mission: the person leads, and leading needs "knowing what is, deciding, and having it done" (foundation.md, principle 1). Here one decides what is given away next.

How shipped software does it: the plugin Tasks of Obsidian does this job. "Track tasks across your entire Obsidian vault. Query them and mark them as done wherever you want." "You can toggle the task status in any view or query and it will update the source file." (publish.obsidian.md/tasks/Introduction, "Introduction - Tasks User Guide"). We build that way, without queries to write. The person named the model: "basically like obsidian" (context.md).

What it does not claim:
- That something without a date comes back by itself. It does not. It is a list you find when you look.
- That a task is done because an AI said so.

The person's words, and what answers them:

| Words (context.md) | Answer |
|---|---|
| "like jira, but just simple" | cards, no stages, no form |
| "a jira card and markdown as the body" | a card shows title, first line, tags, picture. Its page is Markdown |
| "fun to look at" | cards over the whole room, with pictures large enough to see |
| "can add picture and stuff" | Ctrl+V on the page of the task, as now |
| "i will ask ai to read it and maybe add to task" | works by asking in the chat (section 7) |
| "The AI may do everything with it" | the AI may tick, change and add when asked |

## 2. The screen

Menu left (208 points), chat right (336 points), as now. `*` is a yellow dot.

### Empty

```
  Tasks
  | What has to be done

  A box on any day stands here too. Ctrl+L makes one.
```

The second line goes away with the first task and does not come back.

### Middle of a Monday

```
  Wiki                 Tasks
                       | What has to be done
  Waiting for you
  * renew the          +------------------+ +------------------+ +------------------+
    certificate        | table is cut off | | Sort the order   | | ABC-12 Discount  |
    for 25 December    | only at 1280     | | list by date     | | codes            |
  * export as CSV      | wide             | |                  | | The server has   |
    too, both repos    | [  picture    ]  | |                  | | to know the code |
    not pushed         | [             ]  | | 21 December      | | first.           |
    1 with the AI      | #bug             | |                  | | #orders          |
                       +------------------+ +------------------+ +------------------+
  Tags                 +------------------+ +------------------+
  #bug                 | set CODE_KEY on  | | raise the memory |
  #deploy              | the server       | | limit            |
  #orders              |                  | |                  |
                       | 10 December      | | for 4 January    |
  Settings             +------------------+ +------------------+

                       Done
```

- "renew the certificate" and "export as CSV" stand in the menu, so they do not stand here. **What the menu shows, Tasks leaves out.**
- A card with "10 December" is a box on that day. A card without a day has its own page.
- Newest day first. Tasks with a date that has not come stand last, the nearest date first.
- "Done" is one grey word below the last card.

### The mouse on a card

```
  +------------------+
  | [ ] table is cut |
  |     off          |
  | only at 1280     |
  | wide             |
  | [  picture    ]  |
  | #bug          -> |
  +------------------+
```

The box ticks. `->` is "Give to the AI". Nothing else appears. The box has its room at all times, so no word moves when the mouse comes.

### Ticked, given, deleted

```
  +------------------+ +------------------+ +------------------+
  | [x] table is cut | | Sort the order   | | set CODE_KEY on  |
  |     off          | | list by date     | | the server       |
  | done        Undo | | with the AI      | | deleted     Undo |
  +------------------+ +------------------+ +------------------+
```

All grey, in their old places, until you leave Tasks. So nothing moves under the mouse. The menu does the same with its rows ("taken away", `pkg/sent/draw.blood:80`).

### A card was clicked

A box of a day: Today opens on that day, with the caret at the end of this line.

A task with a page:

```
  < Tasks                             [ ] Done    ->    (bin)

        Table is cut off  #bug
        only at 1280 wide
        [ picture, up to 640 wide and 480 high ]
        [ ] look at the other list too
        |
```

As now, without the three stages. Boxes on this page are steps of this task. They are no tasks of their own.

### A card that the AI has answered

```
  | Why does the     |
  | start take 9 s?  |
  | answered      <- |
```

You gave it away, read the answer, and the box is still open. So it is here again. A click on "answered" goes to the answer, `<-` is "Reply", as in the menu.

### Done, after a click on it

```
  Done
  [x] Show the total with tax
  [ ] rename the orders route    in develop
  [x] ask about the staging password    22 December
```

Rows, not cards, grey, newest first. A click on the box takes the tick away and the task is back above. Nobody has to open this. It is there for the wrong click, and for "what became of it".

### On the page of the day

```
  Friday 25 December
  [ ] renew the certificate @2026-12-25
  [ ] table is cut off|             Make a page
  tell Ben about the chart
```

"Make a page" stands behind the box of the line with the caret, where "Add to Tasks" stands now (`pkg/today/today.blood:50`).

### Without an AI, or without a connection

Everything here works. `->` answers "not sent", as on Today. What the menu does not show for want of a connection stands here again, as an open task without a word. That is true: it is open, and nobody is known to work on it.

### Sizes that carry the idea

- **The card stays as wide as now:** 271 points in a window of 1440. Side by side stand as many as fit with at least 264 points each, four at most: 2 at 1280, 3 at 1440 and 1600, 4 from 1920 on [own run, arithmetic from `MENU` 208, chat 336, padding 24, gap 16; the limits 264 and 4 are a choice].
- **Rows with one upper edge.** The order is read like text, and the arrow keys mean what they show. A wall with shifting columns would save room and lose the order.
- **The picture:** the first one of the page, over the width of the card, at most 160 high [choice].
- Title 15 points, first line 13, day and word 12 (`look.MEDIUM`, `SMALL`, `TINY`). Title at most three lines, first line at most two [choice].

Why cards and not lines: "Seeing beats reading" (foundation.md, principle 4), and the person asked for a card. A grid of cards with pictures is known software: "By default, your Keep home page is set to Grid view, which arranges your notes in a grid layout." "Images you add to notes appear at the top." (computerworld.com/article/1714705, "Google Keep cheat sheet: How to get started", 24 April 2026).

## 3. The rules

There are four.

**1. What is a task.** An open box at the start of a line on the page of a day, or a file in `Tasks` that is not done. One line is one task. What stands below a box is not part of it.

**2. When it stands in Tasks.** When it is open and the menu does not show it.
- Given to the AI: the menu has it, with its word. It leaves Tasks.
- Taken away in the menu with `x`: the word goes, and since the box is still open, it stands in Tasks again. A given line **without** a box is plain text again and stands nowhere. So `x` stays as built: "taken away" (`pkg/sent/sent.blood:75`, `:100`).
- "answered" and opened: the row leaves the menu, the open box is back here.

**3. When it is over.** When you tick it, or when git says that it landed ("in develop"). Landed is what Today calls so: the same commits are in a main line (today/design.md, section 3). A tick always ends a task, whatever git says.
- The box on the page is not ticked by the program. The word behind it says why it is not in Tasks.
- Landed, but half of it is missing? "Reply" on the word opens it again (`pkg/sent/hear.blood:95`, `State.asked`), or you write the rest as a new box.

**4. A date brings it back.** From its date on it stands in "Waiting for you" until it is ticked, given away, gets another date, or loses it by `x`.
- It has a row of its own, with its own words. Tasks with a date stand above the other rows, so that "4 more" hides one only when more than six are due.
- `x` takes the date out of the line. The task stays in Tasks. Nothing is asked.
- The word is "for 25 December", also when that day is over. No "late", no red, no count.

The day begins at 6:30, as on Today (`pkg/today/days.blood:6`).

Shipped software does rule 4 the same way. Users of Things say: "once a task's "when" date is "today" it will always show until you remove that date or set it into the future" (talk.macpowerusers.com, "Q for Things 3 Users / The When/Start Date", 11 October 2020; a forum, not the maker).

### One case with two homes

"Make a page" and the AI both make a file with the words of a line. Then the box and the file say the same. **A file stands for the boxes with its words on its own day and before.** They get "in Tasks" behind them, as now, and no card. A box with the same words written later is a new wish: "run the tests" of next week is not hidden by the one of today. The day of a file is in its name.

## 4. Dates

- You type `@friday` and a space or Enter. At once it becomes `@2026-12-25`. Ctrl+Z brings back what you typed.
- Known words: `@tomorrow`, and the days of the week, whole or with three letters. It is always the next such day after the day it is now, never after the date of the page. `@2026-12-25` can be typed as it is.
- Text that says all of it needs nothing beside it. This repairs the fault that "@friday" on an old page means no certain day.
- A date on a line without a box gives the line its box, in the same step back. Without this, `call Ben @friday` would silently never return.
- The date counts in a box line and in the title of a task, nowhere else.
- Any other word after `@` stays as it is.

## 5. Keys and clicks

| | |
|---|---|
| Ctrl+N, everywhere but in the Wiki | the line on top of Tasks. Enter makes the task. When you came from another place, you are back there. On Tasks the line stays for the next one, as now |
| Ctrl+L on Today | puts a box before the line, or takes it away |
| Ctrl+Enter on Today | gives the line, as built |
| Arrow keys on Tasks | go from the line to the cards, and between them |
| Enter on a card | opens it |
| Space on a card | ticks it, or takes the tick away |
| Ctrl+Enter on a card, or on the page of a task | gives it to the AI |
| Delete on a card | a file goes to `Tasks/Deleted`. Of a box on a day only the box goes, the words stay. "Undo" on the card |
| Esc | from the page of a task to Tasks, as now. On Tasks to the line on top |
| click | card: opens. Box: ticks. `->`: gives. Tag in the menu: only tasks with it, as now |
| dated row in the menu | click: opens it where it stands. With the mouse on it: a box to tick, and `x` |

- **Ctrl+L** is what the model uses: "The default hotkey for "Toggle checkbox status" has been changed to CtrlL" (forum.obsidian.md/t/shortcut-for-checkbox/47335, 9 November 2022, quoting the release notes). It is free here: no file of `app` or `pkg` uses it. It is needed: today a box is made only by typing `- [ ] ` (`pkg/markdown/page.blood:29`). Ours does not tick, because a key with two results is guessed wrong. The tick is a click.
- **Enter in a box line** makes the next box, as built (`pkg/markdown/page.blood:116-127`). Three things typed below each other are three tasks.
- **One meaning for each key.** Ctrl+L makes a box. Ctrl+Enter gives. Ctrl+N writes a new one.

## 6. Where each fact comes from

| Fact | From |
|---|---|
| open boxes of all days | the files `Today/*.md`. The page on the screen comes from memory, for it is newer, as in Search (`app/window.blood:235`) |
| tasks with a page | the files `Tasks/*.md` |
| done | `- [x]` on the day, `done: yes` in the head of a file |
| when written | the date of the page, the name of the file |
| the word (with the AI, not pushed, in develop …) | `sent`, unchanged: chat and git (today/design.md, section 6) |
| date | the text |

**The file of a task**

```
# Table is cut off #bug

only at 1280 wide
![](../Pictures/20261210-141500.png)
```

No head. Once ticked, it begins with `---`, `done: yes`, `---`. `stage` goes. Old files need not stay readable (context.md, "What cannot move").

**Giving a task**
- A box of a day: `sent.State.give` with that day and those words, exactly as Ctrl+Enter does on Today (`pkg/sent/sent.blood:125`).
- A file: the field `day` of the line holds `Tasks/20261210-141500.md` in place of a day, and for such a line only this path is compared. So its title can change while the AI works. The message has the title, and below it `The page: Tasks/20261210-141500.md`. The AI reads the page itself, with its pictures, whose addresses are seen from the folder of the page.
- Words that were given already and not taken away are not given twice (`pkg/sent/sent.blood:126`). There the card has "Reply".

**One folder for pictures.** Now a picture is put into `Today/Pictures` or `Tasks/Pictures` (`app/pictures.blood:67`), and a line that is cut out of Today and pasted into a task loses it. From now on every new picture goes to `Pictures/` in the folder of the workspace. `markdown.way` (`pkg/markdown/pictures.blood:39-48`) then writes `../Pictures/a.png` both from `Today` and from `Tasks`, so cutting and pasting between them needs no rule. Read in the code, not run. Old pictures stay where they are and are still found.

**Reading.** In a worker, never between two pictures. All days once at the start, then only files whose time of change is another one. A reader measured with Python on this computer: 1,000 files of 40 lines took 451 ms the first time and about 60 ms after that, listing them with their times 2 ms [reader]. No index, no database. Today all task files are read again with every look, on the thread that draws (`pkg/tasks/disk.blood:87`). That goes too.

**Pictures on cards.** The window holds 256 at most (`app/pictures.blood:5`). So only cards in sight have theirs, asked for in the size of the card.

**Ticking a box on a day from here.** The line is looked for by its words in the file as it is now. If that day is open on Today, the tick goes through its editor, so that Ctrl+Z knows it. If the line is not there any more, nothing is written and the card goes. Two equal boxes on one day: the first open one.

**Where the code goes**
- `pkg/tasks`: `board.blood` draws the cards, `task.blood` loses `Stage`, a new `boxes.blood` finds the boxes in a text and changes one line of it. No rights.
- `pkg/today` reads the days, as for Search (`today.read_all`, `pkg/today/days.blood:90`). `app` hands them to `tasks`. No area knows another one (`docs/STRUCTURE.md`).
- `pkg/markdown`: dates in a line, beside `tags.blood`.
- `pkg/sent`: rows with a date come from outside, as data (`due`), and are drawn by the same `row`.
- Each piece with a test beside it that fails when the rule of section 3 or 4 is broken.

## 7. What the AI is asked, word for word

In `AGENTS.md` the part about `Tasks/…` becomes:

````
- An open box (`- [ ] `) on the page of a day is a task. So is every file in `Tasks`.
- `Tasks/20261224-163012.md`: a task with a page of its own. The name is the time it was made (year, month, day, hour, minute, second). Its form:

  ```
  # Short title #tag

  What has to be done, and why.
  ```

  A task that is done begins with three more lines: `---`, `done: yes`, `---`.
- `@2026-12-28` in a title or behind a box brings the task back to the person on that day.
- `Pictures/`: pictures for all pages. A page shows one where a line holds nothing but `![](../Pictures/name.png)`, seen from the folder of the page.
````

In `lead.md`, below "Lines from the page", rule 5 is new:

```
5. `The page: Tasks/20261224-163012.md` below the line: read that page first, with its pictures. All of it belongs to the wish. A helper cannot see it: tell it what the page says, and the full paths of the pictures.
```

In "How work goes", rules 1 and 3 become:

```
1. The page of the day is read only when you are asked to. When the person wants tasks from it, write one file for each plain line that is something to do, titled with the words of the line, and say how many. A line with a box is a task already: make no file for it. Do not write on the page.
3. The tasks belong to the person. When they ask you in this chat, you make, change, join or tick them; to tick a file, write `done: yes (AI)` in its head. What you add to a task that the person wrote ends with ` (AI)`. Never do any of this unasked, and never begin a task because it is there: the person gives it to you. When they want something kept for later, write it as a task in their words and do nothing else.
```

Rule 3 of today, "Work that takes longer than a question has a task. Keep its stage true." (`app/assistant.blood:141`), goes. It would let the AI fill the list, and there is no stage any more.

**What the AI may do:** everything with the files in `Tasks`, when it is asked: "The AI may do everything with it" (context.md). Its rights allow it already (`app/assistant.blood:73`). A task that it ticked says "done (AI)" in the list of what is done.

**What it never does:**
- writes on the page of a day. `Today/*` stays denied (`app/assistant.blood:85-86`). So it cannot tick a box there, and says so.
- makes, ticks or begins a task unasked, or puts what it left open on the list
- says what has landed. Git does.

## 8. The order to build

**1. First version, useful alone, without any AI.** Cards of all open boxes and files, the menu's lines left out. Click, tick, Delete, Undo. Ctrl+L. "Make a page". Ctrl+N with the way back. "Done". One folder for pictures. The stages go.

**2. Dates**, and their rows in "Waiting for you". Small, and the only part that prevents forgetting without a look. So it follows at once.

**3. Giving from a card**, the answered ones back, the texts of section 7.

**4. Later, each only after its own trial or its own need:**
- `@2026-12-25` drawn as "25 December" while the caret is not in it, as links do now.
- The AI knows the open tasks, so that "do the one with the table" in the chat gets a number and a word. There is a way: `PUT /api/experimental/session/:sessionID/instructions/entries/:key` (`opencode/protocol/src/groups/session.ts:768`), at most 256 KB (`opencode/schema/src/instruction-entry.ts:30`). It is marked experimental and was not tried.
- **Jira.** A ticket is a task whose title begins with its key: `ABC-12 Discount codes`. That works from the first version, written by hand. When Jira is connected, the title comes from there, and a part "From Jira" on the page of the task shows its text, read only. Nothing goes back. Git knows such keys already, so commits of colleagues could be shown.

## 9. The test that would prove the idea wrong

**The first day, without the program, two parts.**

*Part A, the AI.* Put section 7 into `lead.md` and `AGENTS.md`. Write a page with ten lines: four plain ones to do, three plain ones that are only notes, three with a box. Ask: "make tasks from my page". Expected: four files with the words of the lines.
- A file for a box, or for a note: count it. **More than one wrong of ten**: the AI is not asked to choose. The person marks lines with Ctrl+L, and that part goes.
- One change on the page of the day, or one task begun: the text fails as it is.

*Part B, the boxes.* For one working day write `- [ ] ` before each thing you want and do not give away. In the evening go through the day and the chat, and count what you put off and what has a box.
- **Fewer than half have a box**: people do not mark what they put off, and a list of boxes misses most of it. Then build step 2 first, and Tasks stays a small list.

**After the first week with the program**, count:

| Count | When it is bad | Then |
|---|---|---|
| tasks made by the person | fewer than five | Tasks goes out of the menu. Boxes, dates and task pages stay, found by Search |
| cards ticked, given or opened from Tasks | fewer than one in four of them | the same |
| dated rows, and how each ended | more than half by `x` | the date does not help; ask why before anything else |
| "in develop" and yet not done | one in ten | landed no longer ends a task; the card stays, with its word, until the tick |
| words changed after giving, so that the task lost its word | two | see 10, refused, first point |

All limits here are choices. **This is the weakest point:** "4,110 messages to AIs against 5 dated notes. The person talks more than they write down" (context.md). An empty Tasks is the likely way to fail. That is why "keep that for later" in the chat makes a task too.

## 10. What the two readers found, and what became of it

29 points. **Taken, nearly all by taking something away:**
- *A date came back for one day only.* It stays until the thing is done.
- *"It comes back by itself" was false without a date.* The rule with the Monday and the two weeks is gone, and so is the claim.
- *`x` meant "not now".* It stays as built.
- *Equal words carried the old state to other days.* Gone. The word belongs to the day and the words, as built.
- *"Left": the AI filled the list with what it left open.* Gone, also the return when a task lands.
- *The AI may not tick or change.* The ban is gone for `Tasks`, when asked. It stays for the page of the day.
- *"It stands in one place" was not true, and Search was a second list.* The claim is gone. Search finds tasks as it does now. Tasks leaves out what the menu shows.
- *Release lines*, found wrong by both. Gone. Such work stays "pushed", as Today decided.
- *"Git alone says it" promised too much after a squash.* The promise is gone. "Landed" is as old as the last fetch somebody made ("It never fetches", `README.md:68`). A tick always ends a task.
- *An answer with "?" at its end said "asks you".* Gone.
- *A pile of rules.* Of five ways in, three are left: a box, Ctrl+N, asking the AI. Of three ways back, one: the date. Gone too: Ctrl+L in the chat, the rules for pasted lines, "From the chat", extra lines under an old number, the row for lines cut off by a stop.
- *The screen was a narrow list of grey words.* Cards are back, with pictures. One grey word at most, for the day or for the state.
- *Number and first two words in every order.* The two words are gone. The number stays, as Today has it.
- *Enter after a box was unclear.* It makes the next box.
- *Numbers without a reason.* The two weeks, the Monday, the three things and the two words are gone. What is left is marked as a choice.
- *"You ask in the chat, the AI has the numbers": nothing carries them.* Put off to step 4. Chat stays chat.
- *"next" had no data behind it.* Gone.
- *Cutting a line lost its picture.* One folder for pictures.
- *"@friday" had no fixed day.* It becomes a date while you type.
- *Two spaces below a box had no key and no look.* Gone. One line is one task; what needs more gets a page.
- *Reading all days on the drawing thread.* A worker, and only what changed.
- *Ctrl+N should link to what was open.* Gone. Many places have no address (`app/links.blood:6-22`).

**Refused:**
- *The word follows the line while its words are corrected.* The fault is true: correct "tabel" after giving it, and the box stands in Tasks without a word while the menu goes on with the old words. But Today decided "A changed line is a new line. The sent words stay the wish" (today/design.md, section 4), and following a line through every kind of change is new machinery in the editor. For tasks with a page it is solved. It is counted in the first week; at two cases it is built.
- *Tick and day of a file go into `lines.json`, closed to the AI.* Then the AI could not tick when asked, which the person wants. The file says "(AI)" instead. If the AI ever leaves that out, or ticks unasked, the reader was right and it moves.
- *Ctrl+Enter puts a box before the line.* The box is what tells a wish that must be kept from a question given away. With it, every question to the AI would become a task that has to be ticked. "The program and the AI add nothing to the text" stays true for giving.
- *What stands directly below a box belongs to it, with Shift+Enter.* The page is free: "i just randomly write it". The next line is often another matter, and it would be sent to the AI as part of this one. Whoever wants more to go along selects the lines, as built.
- *A tick on the "pushed" row in the menu.* `x` there and the tick here do it. How often a squash makes this needed is not known; if often, it comes.
- *Cut "Make a page".* Nobody asked for that aloud, but the paste of a picture needs a place that is not the day, and the person asked for "markdown as the body".

**For Today, found on the way:** when several lines are given at once and the AI begins with the first, a line that has no order yet can say "no answer" as soon as the AI is quiet, though its turn is still to come (`pkg/sent/sent.blood`, `State.word_of`: `.Silent` when nobody of this line is at work). Read in the code, not run. It belongs into an issue of its own.

## 11. What changes on Today

- "Add to Tasks" becomes "Make a page". It opens the new page.
- Ctrl+L, and dates that are typed.
- The sentence "A box you tick yourself stays on its page. It is not in the menu" becomes: it is in Tasks, and in the menu once its date has come.
- "in Tasks" follows the rule at the end of section 3, no longer equal words alone.
- The idea of Today stays as it is.

## 12. Left out on purpose

- **Columns and stages.** They go false when nobody moves the cards, and moving them is a chore ("whatever needs discipline from the person will not be done", foundation.md, principle 6). What "Doing" was, the menu says from facts.
- **Priorities, estimates, assignees, reminders with a time, repeating tasks.** Deciding and guilt. Nobody asked.
- **Counts** beside "Tasks" or "Done", digests, "late" in red. The person does not want to be nagged.
- **Pulling cards** into an order of one's own. The order comes from the day. If the list grows long, a date or Delete helps.
- **A filter in the line on top.** Search is one key away. Trial: with 30 real tasks, look for ten from memory. Only if Search is felt to be too far is it worth it.
- **A row for work that was committed and never pushed** and began in the chat. The judge of the rounds counted 43 such branches on this computer, not repeated here. The row would always stand there, and a commit title is not the person's wish. Changes has them.
- **Files that a helper left without a commit.** Changes shows them under "Not committed yet".
- **Sending the AI a task at a set time.** The program sends nothing by itself.

## 13. What is not known

- Nothing was built, drawn at real size, or run. The cards with pictures have to be looked at first; "fun to look at" cannot be proven on paper.
- Whether the person writes boxes at all (section 9, part B).
- Whether a landed task is a done task. Git knows where commits are, not whether they are all.
- Two boxes with the same words on two days are two cards. Whoever copies open boxes from day to day sees them twice. Tasks makes the copying needless; whether it stops is not known.
- A new title of a page made from a box makes the box appear again beside it.
- The names of the days are English. Other languages come with the language of the program.
- Whether the AI can put a file into `Tasks/Deleted` with the rights it has. Not tried. It can mark it as done.
