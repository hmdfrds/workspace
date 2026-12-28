# How the pages, the AI and a terminal use one program

Agreed on 29 December 2026 (#528). Built step by step; the table at the end says how far it is. The search for it, with everything that was tried and left out:
[the conclusion](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/architecture/conclusion.md).

![Pages stand alone, everybody comes in through the same three doors](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/528-architecture.png?raw=true)

## Three doors

Whoever wants something from the program, a person, the leading AI or a terminal, does one of three things:

| | What it does | What it never does |
|---|---|---|
| **ask** | tells something, as text with addresses | change anything |
| **show** | brings an address on the screen, with a way back | mark something as seen or done |
| **change** | does something, and says whether it is so now | say "done" when it is not so, show a page, take the keys |

- **A change names its thing and how it shall be afterwards**: `Tick Tasks/20261224-163012.md`, never "turn the third one round". So whoever says it twice undoes nothing.
- **The disk comes first.** What did not get into the file is not so on the screen either, and nothing waits to be saved. The answer is the one of the disk. Whoever got no answer says the same again and hears "already".
- **The history says who asked**: what the AI had done through the program is by the AI.
- No web server, no program in the background.

## Show, and back

- **What the AI shows covers the page and does not touch it.** It is a second window with the same pages (`app/shown.blood`): it saves nothing, marks
  nothing as seen, and stands in no history. So "Back", or Esc, has nothing to put back: words, caret, scrolling and keys are as they were.
- **It never takes the keys.** When somebody has them on the page, a line above it asks first: "The AI wants to show you ...", with the title.
- Looking around in it and following a link stay in it. "Open", or the first letter written there, goes to that page as a link does.
- An address that leads nowhere covers nothing, and whoever asked hears why. One with a heading goes to it.
- It is a copy of that moment. When the page was changed since, a click or a letter that would change it only opens it as it is now, and a line says so.

Refused: *going to the page and back again.* Leaving a page finishes what is written on it (a half typed `@friday` becomes a date, a password is
sealed) and marks changes as seen, and each page would have to put all of that back.

## What a new page costs

Counted on 29 December 2026 with a page made for it and thrown away (a number and a button): its own folder, and 20 lines in five files of the program:
its `Dep`, its row in `app/borders_tests.blood`, its line in the menu, its message and state, and its answers in `app/pages.blood`. No other page was
touched. It built, and 15 of the 18 tests of the menu, the pages and the order passed as they were; three that go through all pages by name or by the
height of the menu had to know it.

## What the leading AI may do

Everything the program offers, through the same three doors, and it stands in the history. Changes to code go to helpers. The page of the day is only read, by every AI.

## How far it is

| Step | What | State |
|---|---|---|
| 1 | The window: one value for what fills the middle (`app/middle.blood`) and the same questions to every page (`app/pages.blood`) | built |
| | Show and back (`app/shown.blood`). Nothing asks for it yet: the door for the AI is step 3 | built |
| 2 | Tasks: tick, untick, delete, undo with an answer that is true (`pkg/tasks/act.blood`). To give a task to the AI comes with step 3, for its answer comes from the chat | built |
| 3 | "What came in, and why" (#202), "who calls this"; the narrow tool of the leading AI (#516); `ws.exe` for a terminal | |
| 4 | Pages that the AI makes: text, values and known buttons, then scripts of their own on Windows and Linux | |
| 5 | The other areas, one at a time, what is really used first | |
