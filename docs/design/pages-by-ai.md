# Pages that the AI makes

Step 4 of the architecture (#528, [architecture.md](architecture.md)). The first half is built: text, answers and buttons. The second half, scripts of their own, comes next and is not built.

## The idea

"Make me a page for the morning." The page is **a page of the wiki** and nothing else: a text file that you can change, with its history, found by Search. Three things in it are new.

| You see | In the text | What it does |
|---|---|---|
| an answer, always as it is now | a block of code with the name `live` and one question in it | the program asks itself and shows the answer in its place |
| a button | `[Write the release notes](<ask:Write the release notes for 1.4>)` | puts these words into the chat; you send them |
| an entry in the menu | `menu: yes` in the head | one click opens the page |

```mermaid
flowchart LR
  T[the text of the page] -->|"tasks due"| P[app/live.blood] -->|the same functions as the door| A[the answer, on the screen only]
  T -->|a button| C[the field of the chat] -->|you press Enter| L[the leading AI]
```

## The questions

`tasks`, `tasks due` and `about Map/PROJECT/PATH`, as at the [door](architecture.md). They only ask: a page that is looked at changes nothing.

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

Under "Pages the AI made", below the places. In the strip of icons it is the sign of a page, and its name stands beside it under the mouse. Eight at most, fewer in a low window; the others are in the wiki. Delete the page and the entry is gone; bring it back and it is there again.

## What was refused

| | Why |
|---|---|
| Pages in HTML | a second kind of page with its own letters, colours, search and history; a browser engine in a light program |
| An area of its own beside the wiki | it would need its own editor, history, search and bin: the wiki has them |
| A button that does something at once | its label can lie |
| Answers saved in the page | they go stale, and each would be a change in the history |

## Where it is

`pkg/markdown/live.blood` reads the block and the button, `pkg/editor/live.blood` draws them, `app/live.blood` answers. Tests: `live_tests.blood` beside the first two, `app/live_block_tests.blood` and `app/made_tests.blood`.

## Next: scripts

A script beside the page prints Markdown, and with a word it does something: start a server, stop it. You allow each script once, and again after every change of it. The rules and the trial of who owns a started server are in #528.
