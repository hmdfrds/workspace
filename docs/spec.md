# Workspace: requirements and specification

Written 2026-12-24. Status: first version, not agreed by Firda. **(choice)** marks what the author decided and Firda has not said.
The wishes with their dates are in `design/whole-app.md`; this document says what each one has to do.

## The app

One window that stays open all day. It keeps what you have to do, talks to your AI, and tells you what really changed, in few words.
It runs on Windows and works with projects inside WSL. Written in Blood 0.0.21. It works without internet, except for the AI.

**Rules for every screen**

1. The first thing you see is short. More opens only when you ask for it.
2. Red means "you have to look at this", and nothing else is red.
3. Standard words only: task, note, change, branch. The same words in every theme.
4. Everything works with the keyboard and with the mouse.
5. Nothing you wrote is ever lost: it is saved while you type, and deleting can be undone.
6. The AI has the same functions as you, except that it can only read your daily notes.

**The window (choice).** Left: the list of places (Today, Tasks, later Changes, Map, Wiki). Middle: the open thing. Right: the chat, always the
same one. Looks: colours, letters and distances of Obsidian's published list, because Firda named Obsidian for notes and tasks. No own values.

## Version 0.1: notes and tasks

First because it needs no connection to anything, so it can be used on the day it is finished.

### Today (daily note)

- **For:** writing down anything, at once, without deciding where it belongs.
- **You see:** today's page, empty or as you left it, with the cursor in it. Above it the date and arrows to earlier days.
- **You can:** write text with Markdown (headings, lists, check boxes, links, bold); paste a picture; go to any day; turn a line into a task with
  one key. The line then shows that it is a task, and leads to it.
- **Rules:** a new page starts every day at 6:30 in the morning. Before that you are still on yesterday's page. Days without text are not kept.
- **When something goes wrong:** if a page cannot be saved, a red line says so and why, and the text stays in the window. If the PC dies, at most
  the last second is lost.
- **Done when:** you open the app and can write within one second; a text of 10,000 lines can be typed in without delay; text survives when the
  program is killed; the page changes at 6:30 and not at midnight.

### Tasks

- **For:** not forgetting what has to be done. Like Jira, but simple. Only for you.
- **You see:** three columns: To do, Doing, Done **(choice)**. A card shows the title, the tags, and the first picture if there is one.
- **You can:** add a task by typing a title and Enter; open it and write a text with Markdown and pictures; drag it to another column or move it
  with the keyboard; add tags; search in all tasks; delete, and undo that.
- **Rules:** a title is enough, nothing else has to be filled in. A task remembers the note it came from. Done tasks leave the board after
  14 days **(choice)** and stay findable.
- **When something goes wrong:** the same as for notes. A picture that is missing shows its name, not an error.
- **Done when:** a new task takes one key, a title and Enter; 1,000 tasks open within one second; nothing is lost when the program is killed.

### Tags

Written as `#name` in a note or task. The same tag means the same everywhere. A click shows everything that has it.

### Where it is stored

Every note and task is a Markdown file in the app's own folder, pictures beside it **(choice)**. So the data can be read without the app, and the AI
can read it later without a special way.

## Version 0.2: the chat

- **For:** one conversation with your AI that never has to be started again.
- **You see:** the chat on the right, in every place. Above it one line for each helper that is working: what it does and for how long.
- **You can:** write; stop the AI; answer its questions with a click; open a helper to see more; scroll back to the beginning; search.
- **Rules:** it goes through opencode, with the subscriptions you already have, no paid API. The main AI only hands out work and checks it; helpers do
  it. "Make tasks from today's note" works; the AI shows the tasks before they are added.
- **When something goes wrong:** no connection, no login, or limit reached: one line says which, and what you typed is kept.
- **Done when:** the chat is the same after a restart; a message written in the terminal appears here too; nothing is shown twice or missing after a
  lost connection.
- **Known so far:** tried with a stand-in for the AI (`design/opencode-live-test.md`), never with a real one, and not yet from Windows into WSL.

## Version 0.3: what changed

- **For:** knowing what the AI or a teammate really did, without reading code.
- **You see:** one line for each change: what is different now, against what was asked. Red only when something is missing or something else changed too.
- **You can:** open a line for the details and the lines of code behind it; choose a time ("since yesterday"), a person, a branch, or two versions to
  compare; ask the AI about it.
- **Rules:** the line comes from a second AI that did not do the work, and a program checks that every sentence rests on a real line of code. After a pull
  you see facts from git at once; the AI only runs when you ask.
- **When something goes wrong:** what cannot be confirmed is shown as "look at it yourself", never as fine.
- **Done when:** ten changes with known answers: every hidden mistake shown, no false sentence, and no red without a reason.
- **Known so far:** the terminal part (`told`) works. It found 6 of 6 hidden mistakes, but was red for 5 of 6 changes without a planted one. The rule was
  changed after that and not tested again.

## Version 0.4: search everything

One field, one key. Finds notes, tasks, tags, chat and changes while you type. Done when an answer appears within 0.1 seconds with one year of data.

## After that, each one only if it proves useful

| Feature | What it has to do | Question to answer first |
|---|---|---|
| Map | The code from above, like Figma: move and zoom from the whole project to one file. Shows changes on it; the AI can point at places | Does it help more than the list of changes? |
| Drawing on the map | Pen and notes on the map | Comes only with the map |
| Wiki | Pages about each project with a fixed order. A page that no longer fits the code is marked | Can it stay true without your work? |
| Themes | A theme is one list of colours. Dark and light come with 0.1 | Which third one? |
| Jira, Bitbucket, Jenkins, Kubernetes | Show and link what is there | Which one first? |
| Plugins | Others can add features | Later, when it is open source |

## Last

Sign-in, rights, hardening, checks of the supply chain, and bigger test machinery. Until then only what protects your own data from being lost.

## Not decided

- Firda said the work laptop can run self-built programs. Whether it blocks an unsigned one is not known.
- Whether Blood's window works well enough for long texts. A small window with buttons works on this PC (drawn into a picture, 2026-12-24).
