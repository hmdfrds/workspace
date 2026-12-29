# Chat and Agents: the final design

> **Decision after the council (2026-12-26):** Agents opens inside the app from the first version, as Firda asked for. Section 8 puts a window of Windows Terminal first; that stays only as the way out when opencode does not run well inside. The test on the work computer in section 9 is not a condition: "most of the time. i have multiple sessions agent running" is the answer to it.
>
> **Changed while building (2026-12-26):** `--server <address>` is always given (section 6 gave it only when versions differ), and a click on another session starts the screen anew, because a running one cannot be told to show it. What was tried: [trial.md](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/agents/trial.md).

2026-12-26, after 10 rounds and two readings that looked for faults.

How to read the proofs. `opencode/...` is `src/opencode-v2.6.4/packages/...`, tag v2.6.4. `blood/...` is `src/blood-v0.0.21/...`. A path that begins with `pkg/`, `app/` or `docs/` is in the present program (scratchpad `w-tasks`), except `docs/design/modules/`, which is in the main checkout. "[read]" means read in the source for this text, not run. "[guess]" is a guess. "[choice]" is a rule or a number that somebody had to set. **Nothing of this was built or run.**

## 1. The one idea

**A session of an agent that waits for you is a row in the list "Waiting for you" that is there already. A click on it, and you are in that session, in opencode itself.**

What it does that no other module does: it says which of your sessions waits. The person's normal case is "most of the time. i have multiple sessions agent running doing different and multiple tasks" (context.md:69-71).

- Today knows only the lines that were given to the chat (`pkg/sent/sent.blood:1`).
- Changes knows only git.
- The chat knows only itself. A session that is not its own helper is looked up and then dropped: "Others that run belong to other chats of the person" (`pkg/opencode/opencode.blood:186`, `helper_of` at `:196`).
- opencode shows it on its tabs, but only while you look at opencode (`opencode/tui/src/context/session-tabs.tsx:176-182`).

Shipped software does the same job in the same shape. Claude Code: "Agent view groups sessions so the ones that need input are at the top", and Enter on a row opens the full session ("Manage multiple agents with agent view", code.claude.com/docs/en/agent-view). VS Code: a list in the side bar to "Start and switch between sessions across projects" ("Use the Agents window", 12/15/2026, code.visualstudio.com/docs/agents/run/agents-window). Both quotes came through a page reader, not from the raw page.

What the list does not promise: that nothing is left open. It says which session asks, works or has stopped. What lies in git is in Changes.

## 2. The answer to the question

**Yes: the chat stays as it is, and Agents becomes a place of its own. But the list comes first, because the list is what helps. The place follows when the terminal has passed its trial.**

One day with three to six agents:

| | What happens on that day | |
|---|---|---|
| (a) chat stays, Agents is a place with opencode's screen | Two clear jobs: in the chat you hand out and get cards, links and "line 47"; in Agents you watch and steer one session. Without the list you still have to go there to see who waits | **taken, with the list in front** |
| (b) opencode's screen on the right everywhere | 336 points are about 40 columns [guess]. Lines from Today, cards, links and passwords as dots are gone; opencode knows none of them | no |
| (c) only our chat, opencode in a terminal outside | With the list this is already most of the use: you see who waits, and one click brings you there. What is missing is that it is another window | **the first version** |
| (d) only the list, never a place | The person named an agents module, and "one workspace, not eight programs" (foundation.md:36) speaks for one window. But this is a wish about comfort, not about knowing | decided by the week of use, section 9 |

"i only want single chat" (2026-12-23) still holds: there is one chat that leads. The sessions in Agents are the person's own, and the chat does not know them.

## 3. The screen

Menu 208 points, chat 336, as now. `*` is the yellow dot that exists. No new colour, sign, number, sound or pop-up.

### 3.1 An ordinary day, in Today

```
  Search                | Friday 25 December                 | (the chat,
  Today                 |                                    |  as now)
  Tasks                 | order export fails ...  not pushed |
  Agents                | why does the login ...  answered   |
  Changes               |                                    |
  Map                   |                                    |
  Wiki                  |                                    |
  Secrets               |                                    |
                        |                                    |
  Waiting for you       |                                    |
  * CSV export for      |                                    |
    orders              |                                    |
    asks: Which date    |                                    |
    format for the file?|                                    |
  * ask Ben for the     |                                    |
    staging password    |                                    |
    for today           |                                    |
  * order export fails  |                                    |
    when the list is... |                                    |
    not pushed          |                                    |
  * Login 500           |                                    |
    answered            |                                    |
    3 with the AI       |                                    |
                        |                                    |
  Tags                  |                                    |
```

"CSV export for orders" and "Login 500" are sessions. The other two are what stands there today: a task whose date has come, and a line of the page.

### 3.2 The words of a session

All four words exist (`pkg/sent/line.blood:52-63`). Only the text of the question behind "asks" is new.

| Word | Means | Where | Leaves |
|---|---|---|---|
| **asks: ...** `*` | it stands still until you answer | on top | when it is answered |
| **no answer** `*` | it ended with an error, or was stopped, and nobody has looked | in the list | when you have looked, or by `x` |
| **answered** `*` | it ended by itself, and nobody has looked | in the list | when you have looked, or by `x` |
| with the AI | it works, or a helper of it does | grey line, folded | by itself |

- The question takes two lines at most, then "...". The word "asks:" marks it as the agent's words.
- "You have looked" is opencode's own mark. It is set when the session is on a screen that has the focus, in any terminal. So a session that you read in your own terminal never becomes a row, or leaves at once.
- Never "done": nobody has checked the work.
- A session without a name is called "New session", as in opencode.

### 3.3 The mouse on a row

```
  * Login 500
    answered           x
```

`x` tells opencode that you have seen it. "taken away" stands there until the mouse leaves the menu, as with lines today (`pkg/sent/sent.blood:107`, `:122`). A row that asks has no `x`: only an answer helps. There is no "Reply" sign: the answer is written in the session.

### 3.4 The grey line, opened by a click

```
    3 with the AI, 1 pushed
    Flyway fix
    with the AI
    ...
```

A click on such a row opens the session, to watch it. The line counts lines and sessions together.

### 3.5 Nothing waits

No heading, no row, as today (`pkg/sent/draw.blood:20`).

### 3.6 No connection

The rows of sessions go away, for nobody knows whether they are still true. The chat says so in red, in every place, as today: "... Trying again." (`pkg/chat/panel.blood:31`). Same rule as for lines (`pkg/sent/line.blood:12`).

When a new opencode cannot answer the question for forms or sessions, the same red line says: "opencode 2.8.0 does not say what its sessions ask". The rest goes on.

### 3.7 After three weeks away

The same rows. What asked before the computer was shut down does not ask any more: opencode goes on by itself after a restart (section 5). It then asks again, or it ends and stands there as "answered".

### 3.8 The chat, with its three small changes

```
  +------------------------------+
  | o csv export          4 min  |   a click opens this helper in opencode
  +------------------------------+
  You: ...
  ...
  +------------------------------+
  | Changed since 10:12        > |
  | shop-api     2 files +40 -3  |
  | shop-ui      5 files +90     |
  | 2 other agents worked too    |   new, grey
  +------------------------------+
  +------------------------------+
  | A helper asks:               |
  | Which date format?           |   only for a question that needs words
  | [Answer in opencode]         |
  +------------------------------+
  Ask or tell the AI
```

1. **A row of a helper can be clicked.** Today a click does nothing (context.md:34). It opens the session of that helper.
2. **The card says when others worked too.** The card shows what is different in the projects, "whoever changed it" (`pkg/talk/talk.blood:30`). Beside three working sessions it reads as if the chat had done all of it. One line repairs that. It does not try to sort the files: which session changed what by a shell command nobody can read for sure.
3. **A question of a helper is seen.** Today the program reads only requests for a yes, never forms (`pkg/opencode/opencode.blood:185`, `:190`). opencode's own helpers may not ask (`opencode/core/src/plugin/agent.ts:75`), but a helper that the person has written may, for the default allows everything (`opencode/schema/src/agent.ts:56`). It would then wait unseen.

#### What the AI is at (#505)

One line between the conversation and the field, always 28 points high, so that nothing jumps:

```
  Running npm test  o o o                              40 s
```

It stands there from sending until the answer is finished, also between two steps. One pure function computes it from what the chat knows (`State.doing`, `pkg/chat/doing.blood`), so no second state can say something else. The first of these that is true counts:

| It is | The line says |
|---|---|
| a yes or an answer is wanted | Waiting for you (yellow, without dots) |
| the provider failed, and opencode tries again | Trying again in 4 min: ... |
| a step runs | Running npm test, Reading orders.ts, Changing orders.ts, Searching orders |
| helpers are at work | A helper is at work, 2 helpers are at work |
| words come | Writing |
| none of these, and it is not finished | Thinking |

- Without a connection there is no line: the red one says it already.
- A step is named here only. In the conversation stands how many there were: "4 steps, 1 failed". Unfolded, every one has its line (#507).
- A command that is too long is cut. Then the dots that move are the only ones (#507).
- The dots change twice a second, and only while something is at work (#405). Where Windows has its animations turned off they stand still, and only the time counts.
- The time comes after 5 seconds. When the AI writes or thinks and nothing came for 10 seconds, it turns yellow. A command and a helper say nothing until they are done, so there it stays grey.

#### The place where one reads (#512)

The chat keeps "this message, this letter of it, so far below the edge", and no height (`Place`, `pkg/chat/place.blood`). So nothing that comes above or below moves the words, and no other width.

```mermaid
stateDiagram-v2
  [*] --> End
  End --> Here: the wheel up
  Here --> End: down to the end, or the button
  End --> First: a message is sent, or one is looked for
  Here --> First: the same
  First --> Here: the wheel
```

- **End**: new words stay in sight.
- **First**: the message stands at the top and the answer grows below it. When it is longer than the window it goes on out of sight, so it can be read from its first line.
- **Here**: nothing moves.

When the end is out of sight, a button stands at the right of the line above: "To the end", or in colour "New below" when something came since.

#### The scroll bar (#507)

One bar for every part that scrolls (`pkg/look/bar.blood`). It gets three numbers (how far, how high, how much is in sight) and says where to go. Only the part knows how it remembers its place: a height, a row, a letter.

- It is there only when not everything is in sight, gets thicker under the mouse and can be pulled. In a field and on a page the keys stay where they were.
- At rest it is quieter than under the mouse, and still 3 to 1 against its ground in every theme (WCAG 2.2, 1.4.11).
- The wheel, the keys and the bar go one way (`Bar.turn`, `Bar.key`), so none of them can go further than another.
- One `Hand` in each area knows which of its bars the mouse has.

Who has it: the chat and its field, the small window and the file at the side, a file on the map, the board, the results of Search, every part of Changes, every page of the editor, Today with all its days, in the wiki the pages, the outline and what is another one since it was seen, Settings, both lists of Secrets, History and the deleted pages with their list and their text, the choice of models and of services, and both lists of what was sent. Nothing is left that the toolkit scrolls by itself (`v.scroll`).

In Today only the days in sight are broken into lines. The others are guessed from their lines and letters, as in the conversation, so the handle can grow or shrink a little on the way.

In the conversation the messages that are not laid out are guessed from their length, for measuring thousands of them would make every key slow (#425). A thin line at its lower end shows that it goes on below.

**How far the wheel goes** (`look.wheel`): a line of the setting in Windows is a line of text, 24 points. With the usual three lines that is 72 points for a notch, and never more than what is in sight. The toolkit alone takes a line for 8 points (Blood 0.0.25, `pkg/ui/win/shell_win.c:1808`), so three lines moved the text by one.

| | one notch, with three lines set | source, read on 2026-12-29 |
|---|---|---|
| Here | 72 points, three lines | `pkg/look/bar.blood` |
| Chromium 162 | 100 px, 33 for each line that is set | `ui/events/blink/web_input_event_builders_win.cc:331` |
| VS Code 1.151.1 | 50 px, 2.6 of its lines | `src/vs/base/browser/ui/scrollbar/scrollableElement.ts:23` |
| Firefox | three times the height of the line | a comment in the same file of Chromium, not its own source |

Blood 0.0.25 never says on Windows that something comes from a touchpad (`precise`). What a touchpad sends are small parts of a notch, so it goes three times as far as before too, as in Chromium. It was not tried on a real touchpad.

**What the mouse holds is let go when its page goes away.** Press the bar or mark words, go to another page with a key, and let the button go there: the page that was left never hears of it. The toolkit takes the mouse from a part that goes away and tells nobody (Blood 0.0.25, `pkg/ui/routing/authority.blood:623`). Back on that page it would scroll, mark or pull with no button down, in every place that was tried.

So after every picture, before the next key, one look (`State.let_go` in `app/navigation.blood`): when a part believes that it holds something and the toolkit knows of nothing, all let go. It goes by what is true at that moment and not by which page was left, so no way of leaving can be forgotten.

- Every area says what it holds and lets go of it in two functions that stand side by side, `State.holds` and `State.let_go`. A new thing that can be pulled goes into both.
- What the AI shows above a page is asked too, for it begins as a copy of what lies below.
- A result of Search that is pressed is left out: it stays there until its button comes up, and hears it.
- When nothing was left behind, nothing is drawn.

**A part whose height nobody knows before it is drawn** (`look.Roll`, `pkg/look/roll.blood`). The cards of Settings are as high as their texts, so nobody can add up their heights while drawing. The program looks at the finished picture (`Roll.measure`): how high all of it is, and how much is in sight. When that is new, it is drawn once more before anybody sees it, so nothing jumps, and there is no picture without a bar in between. When nothing was drawn, nothing is measured.

- **Tab goes to every control, also out of sight.** The toolkit goes only through what is in sight (Blood 0.0.25, `pkg/ui/step.blood:3776`): with 30 projects Tab came to the first five and began again at the top. The picture says which control is next and where it lies. When it is not all in sight, Tab scrolls just as far as needed and gives it the keys. It makes no difference how far away it is, and Shift+Tab does the same upwards.
- A click scrolls nothing, also on a button that is half in sight.
- The part is a stop for Tab itself, before its first control. There the arrows, Page Up, Page Down, Home and End scroll it.
- The field keeps the keys while the bar is pulled.
- From below, Shift+Tab comes back to the last control in sight, not to the very last one.
- Settings begins at its top when it is opened, for its field takes the keys.
- In a narrow window the buttons of a secret stand below its name, so the name stays readable.

- Beside the lists of what was sent the bar stands in the edge of the menu, and beside the models in the space around the page. So it covers no row and no cross.
- The choice of models shows 60 at most, and Tab goes through all of them. Whoever types a part of the name comes there sooner.

**History and the deleted pages** (`pkg/history/sides.blood`) know all heights before they are drawn, so they need no `look.Roll` and draw only what is in sight. Two hundred versions with a stop for Tab each would stand between a person and the text. So the list is one stop and the text another one, and a ring shows which of them has the keys.

- Up and Down go through the versions from everywhere, and the chosen one comes into sight. In the list Page Up, Page Down, Home and End do the same in larger steps.
- Only while the text has the keys do all of these scroll the text. Escape closes from there too.
- A click moves nothing. Another text begins at its top, and until it is there the one before stays where it is.
- Tab does not reach the signs of the proofs in the text (as on a page of the wiki). The mouse does.
- A step of the wheel over a page of 2000 lines takes 20 ms, and 18 ms over the same page in the wiki; with 100 lines 2 ms (measured on 2026-12-29 in the build of the tests). Every picture lays out the whole text anew, here as there.

The toolkit has `Scene.scroll_of` (`pkg/ui/step.blood:423`) and `Ephemera.scroll_by` (`pkg/ui/routing/ephemera.blood:570`), but nothing that brings what has the keys into sight, and a view cannot ask for the position while it draws. A bar on top of its scrolling would need a copy of the position, and two places would own one number. So the part keeps its own position, as every other list here.

What it costs, measured on 2026-12-29 with 200 rows, a wheel step at a time: a picture takes 5.0 ms in Secrets and 3.6 ms in Settings. With the scrolling of the toolkit, which moves a finished picture, it was 2.0 and 0.9 ms. Looking at the picture is 0.004 ms of it. At 60 pictures a second there are 16.7 ms for each.

Everything else in the chat stays.

### 3.9 The place Agents, second step

```
  Today      | 1 CSV export | 2 Login 500 | 3 Flyway fix | +          |
  Tasks      |                                                         |
  Agents <   |                                                         |
  Changes    |      opencode's own screen, not touched by us           |
  ...        |                                                         |
             |                                                         |
  Waiting    |                                                         |
  * CSV ...  |                                                         |
             |  > _                                                    |
```

The chat is **not** there. The terminal has the whole width right of the menu, about 1,230 of 1,440 points. So nobody has to think which of two fields belongs to whom, and there is room for opencode's side bar, which needs more than 120 columns (context.md:45; that this width gives them is a [guess]). With every other place the chat comes back.

When opencode was closed inside:

```
             |          opencode was closed.   [Open again]            |
```

## 4. Keys and clicks

First version:

| | |
|---|---|
| click on a row of a session | the session, in opencode |
| click on a helper in the chat | its session, in opencode |
| "Agents" in the menu | opencode with its start screen and its tabs, in the first project folder of Settings |
| `x` on a row | seen; the row goes |

No new key. The rows of today have none either, and no key leads into the menu.

Second step, only in the place Agents: every key and the mouse go to opencode, also Ctrl+C, Ctrl+V, Ctrl+N and Ctrl+K. Two exceptions: Ctrl+Shift+F opens Search above it ([search.md](search.md)), and Ctrl+` goes there and back, as VS Code does with its terminal; opencode 2.6.4 does not use it (`opencode/tui/src/config/keybind.ts`, searched).

Ctrl+C is passed on. On Windows opencode copies with it what is marked (`opencode/tui/src/app.tsx:606` and below). With an empty field it may close opencode (`keybind.ts:48`; read, not tried). Then the one line of 3.9 stands there. The agents go on, for they run in the server.

## 5. Where each fact comes from

All [read] in 2.6.4. opencode calls its session routes "Experimental session routes" (`opencode/protocol/src/groups/session.ts`, end of the group), so all of it stays in `pkg/opencode`.

| Fact | From |
|---|---|
| The sessions, without helpers and archived ones | `GET /api/session?parentID=null&archived=false&limit=100` (`protocol/src/groups/session.ts:147`; filters in `schema/src/session.ts`, `ListFilterFields`). The last changed come first (`core/src/session/store.ts:175`). 100 is the limit the program uses for helpers already (`opencode.blood:226`) |
| It works | `GET /api/session/active` (`session.ts:267`), asked today. A session works when it or one of its helpers is in there; opencode counts the same way (`tui/src/context/session-tabs.tsx:182`). The way up to the parent exists: `helper_of` |
| It asks | `GET /api/session/:id/form` (`session.ts:901`) for those at work. The words are `fields[0].description` (`core/src/tool/plugin/question.ts:124`). Events `form.created`, `form.replied`, `form.cancelled` (`schema/src/form.ts:173-175`) |
| It wants a yes | `GET /api/session/:id/permission`, asked today for helpers |
| It ended, and how | `outcome` and `time.idle` (`schema/src/session.ts:45`, `:52`) |
| You have looked | `time.viewed` is not older than `time.idle` (`session.ts:53`); opencode compares the same two (`session-tabs.tsx`, `isUnread`). Set by its screen only with the focus (`:264-271`). `x` sends `POST /api/session/:id/view` with `idle` (`protocol/src/groups/session.ts:997`) |
| Old ends count as seen | everything that ended before our chat was made: `time.created` of the chat's own session |
| Others worked too | sessions, not the chat's, whose work overlapped the time since your last message: `time.busy`, `time.idle` |

**The program keeps nothing of its own.** No file, no list, no second truth.

It reads again after `session.execution.*`, `permission.*` and `session.created`, as today (`opencode.blood:141`), and new after `form.*`, `session.viewed`, `session.renamed`, `session.archived` and `session.deleted`, and after each new connection.

**Order.** What asks stands on top, above tasks whose date has come, because only there somebody stands still [choice]. Then as today: tasks, then the longest wait first. So the fold after six rows (`draw.blood:16`) hides a question only when more than six ask. Nothing moves while the mouse is in the menu, as today.

**A yes for a session that no screen shows.** Agents run with `--yolo`, but there it is the open screen that says yes, and only for the session it shows (`tui/src/routes/session/index.tsx:234-238`, `:328-345`). A session in a tab behind can stand still. By default this happens only when an agent reads an `.env` file (`schema/src/agent.ts:56-59`) or a company rule wants a person. The program does **not** say yes for these sessions: a person may have opened one without `--yolo` on purpose. The row says "asks: read .env"; a click opens it with `--yolo`, and that screen says yes by itself. A request gets a row only when it is still open at the next look, 20 seconds later at most, so that nothing flickers.

**After a restart of the server.** Open questions live only in memory (`core/src/form.ts`, `Cache`; `core/src/permission.ts:204`). The next start resumes each session with "The server restarted while you were working. Continue from where you left off" (`core/src/session/execution/restart.ts:49`), and the cut question is told to the AI as "Tool execution interrupted" (`core/src/session/runner/step.ts:70`; that it is this message in this case is a [guess]). **So an agent can go on without your answer.** The list still shows how it ended. Whether it asks again was not tried: trial 3.

## 6. How a session is opened

**First version, in Windows Terminal, one window for all:**

    wt -w workspace new-tab wsl.exe -d <Linux> -- sh -c 'exec "$SHELL" -lic "opencode --yolo --session <id>"'

- `-w` with a name: "If no window exists with the given window-id, then a new window will be created with that id/name" ("Windows Terminal command line arguments", learn.microsoft.com/en-us/windows/terminal/command-line-arguments, updated 2025-11-12).
- The shell of the person finds opencode, as the program does it already (`opencode.blood:76`). Without WSL: `opencode --yolo --session <id>`. "Agents" in the menu: without `--session`, with the folder.
- `--session` is in `opencode/cli/src/commands/commands.ts`. The session also becomes one of opencode's tabs by itself (`session-tabs.tsx`, the effect on `route.data.sessionID`).
- Two clicks on the same session give two terminal tabs. Nothing is lost, one is closed by hand. This is the price of not guessing which tab is which.
- When `wt` is not there: "Windows Terminal is not installed", in the line that `Note` has today.

**A trap found for this text.** opencode's screen replaces a running server of another version: `mismatch: "replace"` (`cli/src/commands/handlers/default.ts:52`). After an update, one click would restart the server under all working agents, and their open questions would be gone. So: when the version of the server (`GET /api/info`, `protocol/src/groups/server.ts:6`) differs from `opencode --version`, **and** a session is working, the screen is started with `--server <address>` and `OPENCODE_PASSWORD` (`cli/src/env.ts:10`). Then opencode only prints a warning (`cli/src/services/server-connection.ts:45`) and has the same tabs (`cli/src/services/service-config.ts:65`). The person's own terminal has the same trap; that is not ours to repair.

**Second step, in the middle.** The program holds one screen, on a `pty`, drawn by `blood/pkg/ui/terminal`. Going to another place leaves it running. A click on a row starts a new one with `--session` and then closes the old one. A half-written message in the old one is lost, for opencode keeps drafts in memory only (`tui/src/component/prompt/draft-stash.ts:10`). Trial 2 decides whether that hurts.

For the builder of the second step:
- It lives in `app/`, not in an area: `ui.terminal` needs Clock, Fs, Net, Process, Random and Scheduler (`blood/pkg/ui/terminal/package.blood:8`), and no area may start a program (`docs/STRUCTURE.md:41`).
- `app/main.blood:104` gives every event of the window to the drawing. The loop has to be split: an event in the middle goes to `translate_host_event`, all others as now. The example is `blood/apps/bterm/main.blood:590-735`.
- Tell the terminal `Focus(false)` whenever Agents is not on the screen. It starts with `focused: true` (`blood/pkg/ui/terminal/session.blood:338`), and opencode would go on marking the hidden session as seen.
- On Windows only the left button arrives (`blood/pkg/ui/AGENTS.md:46`), so opencode's menus on the right button stay shut.

## 7. What the AI is told

The agents in the person's own sessions are told nothing. Their rules are the person's.

The chat's lead gets one paragraph at the end of `ABOUT_LEAD` (`app/assistant.blood`), word for word:

> # Other agents
>
> The person also runs agents of their own in the same projects. You do not see their work, and they do not see yours. Do not write to them. A change that none of your helpers made is theirs or the person's: leave it as it is, do not undo it, and never report it as your work. Tell a helper that works in such a project to use a git worktree of its own.

Why: the lead checks what its helpers did, and beside other sessions it finds changes that nobody told it about. Not tried.

**What the AI never does here:** sum up what the agents do, say which row is important, call something done, answer another session, start or stop one, or write a word in this list except the question, which is marked.

## 8. The order

**0. Before any code:** the test of section 9, "first day", and beside it trial 2 in Blood's terminal.

**1. First version, useful alone.** Rows of sessions; click, `x`; "Agents" in the menu opens Windows Terminal; the trap of section 6. That a menu entry opens another window is odd beside the others. It is named here as the cost of the first version.
- `pkg/talk`: `Round` also carries the sessions: id, title, word, question, idle.
- `pkg/opencode`: `look_at` and `read.blood` read them. `heard` knows the new events. One new `Ask` for "seen".
- `pkg/sent`: `Row` gets `session`. `show_rows` puts them in. No new state on the disk.
- `app`: one `Out` that opens a session, one `Job` that starts the terminal, one entry in `app/menu.blood` (one entry less room for the tags).

**2. The three changes in the chat** (3.8), and the paragraph of section 7. They use the same click.

**3. After a week of use:** the place Agents in the middle, when trial 2 is good and the person misses it.

**4. Only if the week shows it:** answering in the list.

Tests that must fail when the code is wrong: a helper's question belongs to its parent; a session that was looked at has no row; an end before the first connection has no row; a question stands above six other rows; the chat's own session is never a row; versions differ and one works: the command holds `--server`.

## 9. The test that would prove the idea wrong

**On the first day, without the program.** On the work computer, with the person's yes, a small script asks opencode for times only, no words: for the last two weeks, each question asked (`time` of the question step), when it was answered, each end of a session, and when it was looked at (`GET /api/experimental/session/:id/log`, `protocol/src/groups/session.ts:826`; that all these times are in there is a [guess]).
- **Fewer than five waits longer than ten minutes in two weeks: the idea is wrong** [choice]. The person sees it early enough without us. Then only the entry "Agents" is worth building.
- It also tells how many rows there would have been on the fullest day.

**On the first evening with the program.** Compare every row with opencode's tabs by hand. One false word, and that rule goes.

**After a week,** count:
- "answered" rows taken away by `x` or left for over a day: more than half, and "answered" goes into the grey line without a dot.
- Clicks that ended after one short answer: more than half, and answering in the list is worth a try.
- Did the other window hurt? Ask the person. That decides step 3.

**Trials, small, before the part they decide:**
1. The `wt` line, with WSL, from a click. How long until one can type? Over about two seconds is too slow [choice].
2. opencode in Blood's terminal: typing, marking, copy and paste of text and of a picture, wheel, changing the size while it runs, WSL. Drawing was tried, nothing else (context.md:75-77).
3. Stop the server while a session asks, and start it. Does the agent ask again, or go on without the answer?
4. Close Workspace while agents work inside WSL. Do they go on?
5. One session in a tab behind reads an `.env` file. Is there a row, and does a click free it?

## 10. The faults that were found, and what became of them

**Taken, by taking something away**
- *Finished work becomes an inbox.* "ended, pushed", "ended, in develop" and five more wordings are gone. Questions stand on top.
- *"No work leaves it in silence" is not true.* Both sentences are gone. Section 1 says what the list does not know.
- *"One work, one session, one row" is false.* Gone. A line keeps its row, a session of its own has its own, a helper of the chat has none. The lead starts no sessions, so no work has two rows.
- *Keys only when the title matches; the tab's key pressed for you.* Both gone.
- *The list repeats Changes.* All words of git are gone from sessions, and with them "Gone", "Bring back", undo and "Older".
- *A wall of rules.* About 20 wordings are now four, and all four exist already.
- *The card, resting, numbers to choose, keys of the list.* Gone. The question stands in the row, the answer is given in the session.
- *Chat beside Agents.* In Agents the chat is not there.
- *The smallest answer was not weighed.* It is now the first version, and the place has to earn its coming.
- *`open-work.md`, `made-by.md`, pasted builds and errors, one file for all agents, no sleep for Windows, left-over processes.* Gone.
- *An end can count as seen when nobody saw it.* The terminal is told when it is not on the screen (section 6).
- *No proofs.* Section 5.

**Taken in part, or refused**
- *"answered" should be in the grey line too.* Refused for now. An agent often ends with its question in plain words, "shall I push?" [guess], and the program cannot tell that from a plain end. Then the next move is the person's. The word waits for lines too (`line.blood:10`), and it leaves by itself as soon as you have looked, anywhere. The week decides.
- *Keep "not pushed" behind an ended session.* Refused, less is truer. Which session made a commit can be found only for part of them (`docs/design/modules/today.md:254`: "at worst 8 of 93 are missed", for helpers). Changes shows what is not pushed, whoever made it. Lines of the page keep their word.
- *A row "asked, then cut off".* The fault is true, the word is not needed: opencode goes on by itself, and the end gets a row. The program would have to remember questions for it. Trial 3 decides.
- *Take Ctrl+C away from opencode by its settings.* Refused. It changes the person's keys, for one click on "Open again".
- *Keep only the undo case of "Gone".* Refused. Nobody asked for it, and it is Changes' matter if it happens.
- *Give the rules in the first message of a session.* Refused. The program writes nothing in the person's name (foundation.md:38).

## 11. Left out, and why

- **A right side that can be made wider.** The person said "maybe we should make window resizable" about the terminal on the right (context.md:15). The terminal is now in the middle with the whole width, so the reason went with it. If it was meant for the chat too, it is a small thing of its own: ask.
- **A session for one line of the page.** Ctrl+Enter gives it to the chat, as now. Wanted later, it is one more way to send, not another list.
- **The folder or project behind a title.** Many sessions start in the folder above all projects, and then it says nothing. opencode's tabs at the side show it.
- **The chat that forgets when it is long.** Not solved. Large work in its own session keeps the chat shorter [guess].
- **Older cards after a restart.** Changes has what they showed. The card of the last message comes back (issue #109).
- **Boards, a list of all sessions, search in them, stop all, limits, costs.** opencode has its own list (`keybind.ts:111`), and nobody asked.
- **Passwords as dots in the person's own sessions.** They are typed in opencode, not here.

## 12. What is not known

- How often an agent waits unseen today. The whole module stands on it, and the first day tells.
- Whether opencode's screen is good to work in inside of Blood's terminal.
- Whether two kinds of rows that look the same confuse: a line opens its commits, a session opens opencode.
- The next opencode can change every route in section 5.
