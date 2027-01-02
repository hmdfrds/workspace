# Pages that the AI makes

Step 4 of the architecture (#528, [architecture.md](architecture.md)): text, answers, buttons, and scripts of their own.

## The idea

"Make me a page for the morning." The page is **a page of the wiki** and nothing else: a text file that you can change, with its history, found by Search. Four things in it are new.

| You see | In the text | What it does |
|---|---|---|
| an answer, always as it is now | a block of code with the name `live` and one question in it | the program asks itself and shows the answer in its place |
| a button | `[Write the release notes](<ask:Write the release notes for 1.4>)` | puts these words into the chat; you send them |
| an entry in the menu | `menu: yes` in the head | one click opens the page |
| what a script prints, with its own buttons | `run servers.ts` in a `live` block | starts and stops things, once you have allowed it |

```mermaid
flowchart LR
  T[the text of the page] -->|"tasks due"| P[app/live.blood] -->|the same functions as the door| A[the answer, on the screen only]
  T -->|a button| C[the field of the chat] -->|you press Enter| L[the leading AI]
```

## The questions

`tasks`, `tasks due` and `about Map/PROJECT/PATH`, as at the [door](architecture.md). They only ask: a page that is looked at changes nothing. The fourth, `run FILE`, is a script and has its own part below.

- **An answer is never written into the page.** So it cannot go stale there, and the history has no change that nobody made.
- **Tasks** are said anew when a file changed. **A place in the code** is asked again 30 seconds after its last answer, one at a time, and only while the page is open. While you work in another program it is 5 minutes, and at once when you come back.
- An answer has 40 lines at most, and says how many more there are.
- With the caret in the block you see the question, as with a table. A question that the program does not know says so, with the ones it knows.
- When an answer above the line you read gets longer, that line stays where it is (`pkg/editor/still.blood`).
- Not in the chat: its answers stay for days, and each would go on asking.
- "Copy" for somebody without this program takes the answers along and leaves the buttons as words.

## The button

It writes into the chat and never sends. What a button says can be another thing than what it does, and a page can come from anybody. In the field you read the words before anything happens. For the same reason there is no button that ticks or deletes: Tasks has those, and there you see what you tick.

## The menu

Under "Pages the AI made", below the places. In the strip of icons it is the sign of a page, and its name stands beside it under the mouse. Eight at most together with the custom pages, which come first ([pages.md](pages.md#its-entry-in-the-menu)), and fewer in a low window; the others are in the wiki. Delete the page and the entry is gone; bring it back and it is there again.

## Scripts

"Make me a page to start and stop the server." The AI writes a file beside the page, `servers.ts`, and the question `run servers.ts` into the page. What the script prints stands there.

```mermaid
stateDiagram-v2
  [*] --> Asks: the page is opened
  Asks --> Allowed: you read it and press Allow
  Allowed --> Asks: the file was changed
  Allowed --> Runs: Start
  Runs --> Allowed: Stop, or it ends by itself
  Runs --> [*]: Workspace is closed
```

- **You allow each script once, and again after every change.** The whole script stands on the page until then, with the button below its last line and a warning when it has signs that hide or turn text. One longer than 64 KB is refused: nobody reads that. "Allow" counts only for the text that you read; the AI cannot press it. What you allowed is kept sealed for you on this computer (`scripts.allowed`), so a workspace that somebody gives you brings no permission along. While another program holds that file nothing is written over it: each script asks, and what you decide then is joined with it when it is free (#838).
- **Settings lists every script that you allowed**, with what it runs now. "Take back" ends that, and its page asks again. A server whose page is gone is stopped there.
- **It prints Markdown.** 10 seconds and 256 KB at most, anew every 30 seconds while the page is open, 5 minutes while you work in another program, and at once when something began or ended.
- **It says what it can do** in its first lines, `// start <name>: Start a server`. A printed link `[Start](run:start shop)` becomes a button. A word that is not said there is no button.
- **A server is up for as long as its word runs.** So the program knows what is up without asking, shows "Stop" and "Log" in place of "Start", and ends the server with everything it has started: at "Stop", when Workspace is closed, and when it crashes. On Windows that is a job object. In a Linux it is a namespace of processes ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/architecture/linux-end): without it, a child stayed alive 2 times of 2).
- **It runs where opencode runs**, on Windows or in your Linux, with the engine that opencode has in it (Bun). So nothing has to be installed. It runs from a folder in which nothing else lies: a settings file of the engine beside the page, `bunfig.toml`, once ran code that nobody had allowed (found in the review of #607).
- Only a button that the program wrote does something. Its address has a word in it that is new with every start, so no page, task or print can bring a button of its own.

What it is not: **a wall.** A script that you allowed can do everything that you can do. The permission keeps away what you have not read.

## What came after it

On 31 December 2026 Firda decided otherwise in two points that stood here as refused: a tool that an AI makes is **HTML, CSS and TypeScript, with a place of its own beside the wiki**, and its scripts run without a question. That is
[pages.md](pages.md), built step by step (#970). What this page describes is in the program until those have a face, and then the scripts here go. Answers and the buttons for the chat stay.

## What was refused

| | Why |
|---|---|
| A button that does something at once, in the text of a page | its label can lie |
| Scripts that put a server into the background, and a file that says which one runs | the file goes stale; after a restart its number can belong to another program |
| A web server for the pages | a second program that listens, for something that a file and a click can do |
| Answers saved in the page | they go stale, and each would be a change in the history |

## Where it is

`pkg/markdown/live.blood` reads the block and the button, `pkg/editor/live.blood` draws them, `app/live.blood` answers. Tests: `live_tests.blood` beside the first two, `app/live_block_tests.blood` and `app/made_tests.blood`.

Scripts: `pkg/script` reads and runs them and knows no window, `app/scripts.blood` has the permission, the buttons and the worker. Tests: `script_tests.blood`, `run_tests.blood`, `live_tests.blood` (the real engine, only on a computer that has opencode), `app/scripts_tests.blood` and `app/allowed_tests.blood`.
