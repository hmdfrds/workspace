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
  When the person changed it back in between, the same word is refused until `tasks` was asked: whoever says it again may only have lost the first answer (#639).
  The window remembers this only while it is open.
- **What could not be read is said.** The list of the open tasks names the file that nobody could read, for a box on it is in no list (#639).
- **The disk comes first.** What did not get into the file is not so on the screen either, and nothing waits to be saved. The answer is the one of the disk. Whoever got no answer says the same again and hears "already".
- **The history says who asked**: what the AI had done through the program is by the AI.
- No web server, no program in the background.

## Show, and back

- **What the AI shows covers the page and does not touch it.** It is a second window with the same pages (`app/shown.blood`): it saves nothing, marks
  nothing as seen, and stands in no history. So "Back", or Esc, has nothing to put back: words, caret, scrolling and keys are as they were.
- **It never takes the keys.** When somebody has them on the page, a line above it asks first: "The AI wants to show you ...", with the title.
- Looking around in it and following a link stay in it. "Open", or the first letter written there, goes to that page as a link does.
- An address that leads nowhere covers nothing, and whoever asked hears why. One with a heading goes to it; when the page has no such heading, the page is shown and the answer says so.
- It is a copy of that moment. When the page was changed since, a click or a letter that would change it only opens it as it is now, and a line says so.

Refused: *going to the page and back again.* Leaving a page finishes what is written on it (a half typed `@friday` becomes a date, a password is
sealed) and marks changes as seen, and each page would have to put all of that back.

## The door

`ws.exe` stands beside the program. It hands its words to the open window and prints the answer, from cmd, PowerShell and a Linux in Windows (WSL):

```mermaid
sequenceDiagram
    participant T as ws.exe (terminal, AI)
    participant W as the open window
    participant D as the files
    T->>W: tasks tick Tasks/20261224-163012.md
    Note over W: looks at the door once per turn, every 16 ms
    W->>D: between two pictures
    D-->>W: written
    W-->>T: 0 Done.
```

| Word | Answer |
|---|---|
| `ws tasks`, `ws tasks due` | the open tasks, each with its address |
| `ws tasks from Today/2026-12-24.md "Order two trays"` | Add one [linked task](tasks.md#7-what-the-ai-is-told), give its existing address or explain why it could not be added |
| `ws tasks tick ADDRESS`, `untick`, `delete`, `undo` | "Done.", "It was so already.", or why not |
| `ws about Map/PROJECT/FILE` | what is known of a place in the code: who works there, what changed last, its wiki pages, whom it asks and who asks it. The same as the small window beside a sentence, with longer lists |
| `ws show ADDRESS` | "On the screen: ...", or why not. A page that was written a moment ago is looked for again for two seconds, and git gets twenty to say whether a change or a place is there |
| `ws help` | the words. They stand in the window (`app/asked.blood`), so `ws.exe` is never too old for it |

It ends with 0: so it is. 1: refused. 2: no window is open, or too many ask at once, and nothing was said. 3 means the result is uncertain. The window could not confirm a save or no answer came within 30 seconds.

- **A named pipe of Windows** (`pkg/door`), only for the person who started the program and never from another computer. Its name is a new one at each start and stands in the second line of
  `open.lock`, the file that the window holds as long as it runs.
- **Nobody sleeps at it.** The window looks at four places each turn. A thread that waits there would take one of the program's few places for work.
- **`show` says only what is so.** When git has no such change, what lay below is back and the answer is 1. When the person went back or something newer was shown, the older question is over and covers nothing.
- A password goes out neither when it is sealed nor when it is half typed (`markdown.before_values`).
- What takes long (`about` reads all projects) has a worker for itself, so nobody at the screen waits for it.
- An answer is given after the disk has it. Whoever has gone before the window looks gives no order.
- Whatever comes through the door is by the AI in the history: a terminal cannot show who sits at it.
- Refused: a web server (every program and every page in a browser could knock), and a pipe for each question.

## What a new page costs

Counted on 29 December 2026 with a page made for it and thrown away (a number and a button): its own folder, and 20 lines in five files of the program:
its `Dep`, its row in `app/borders_tests.blood`, its line in the menu, its message and state, and its answers in `app/pages.blood`. No other page was
touched. It built, and 15 of the 18 tests of the menu, the pages and the order passed as they were; three that go through all pages by name or by the
height of the menu had to know it.

## The tool of the leading AI

One file, `.opencode/plugins/workspace.js`, that opencode loads from the folder of the workspace (`app/lead_tool.blood`). It gives `ws.exe` the operation and its arguments separately. Only `from_day` takes a line of text with its address. The tool brings the answer back to the leading AI.

```mermaid
flowchart LR
  P[you, in the chat] -->|"what is due?"| L[the leading AI] -->|"workspace: due"| J[workspace.js, inside of opencode] --> E[ws.exe] --> W[the open window]
  H[helpers] -. "do not see it" .- J
```

- **No shell and no server.** The leading AI still runs no command; this tool is all that it has more.
- The agents that opencode brings along are not offered the tool. One that you made yourself sees it and is refused.
- The program writes the file whole at each start. Its rules (`lead.md`) are yours to change, and are joined with what you changed.
- Refused: a server for tools (MCP) that would run beside the window, and a shell that may only start `ws.exe`: what a shell takes is hard to fence in.

## What the leading AI may do

Everything the program offers, through the same three doors, and it stands in the history. Changes to code go to helpers. The page of the day is only read, by every AI.

## How far it is

| Step | What | State |
|---|---|---|
| 1 | The window: one value for what fills the middle (`app/middle.blood`) and the same questions to every page (`app/pages.blood`) | built |
| | Show and back (`app/shown.blood`) | built |
| 2 | Tasks: tick, untick, delete, undo with an answer that is true (`pkg/tasks/act.blood`). To give a task to the AI comes with step 3, for its answer comes from the chat | built |
| 3 | The door and `ws.exe` for a terminal: tasks, show and what is known of a place (`pkg/door`, `pkg/ws`, `app/asked.blood`) | built |
| | The tool of the leading AI (`app/lead_tool.blood`) | built |
| | "What came in, and why" (#202) | being tried |
| 4 | Pages that the AI makes: text, answers and buttons that ask the AI ([pages-by-ai.md](pages-by-ai.md)) | built |
| | Scripts of their own, on Windows and Linux (`pkg/script`, `app/scripts.blood`) | built |
| 5 | The other areas, one at a time, what is really used first | |
