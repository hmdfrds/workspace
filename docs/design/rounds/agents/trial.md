# Trial: opencode's own screen inside Blood's terminal (2026-12-26, #214)

Question: does `opencode --yolo` with its tabs run in a window like ours? **Yes, as far as a picture can show it.**

How: `apps/bterm` of Blood 0.0.21 (it stands on `pkg/ui/terminal`, `pkg/pty`, `pkg/vt`), changed by `bterm-wait.mjs` (waits longer for the picture) and
`bterm-without-desktop.mjs`. Built with `blood build --dev`: 175 s, 1.6 GiB. opencode 2.6.4 for Windows with a home of its own, a stand-in for the AI
(`model.mjs`) and three made-up sessions. No window was opened: `bterm --screenshot`.

| Tried | Result |
|---|---|
| start screen, 130 x 45 | drawn right |
| three sessions as tabs (`cli.json`: `"tabs": {"mode": "on"}`) | names, a moving sign on the busy one, a dot on the others |
| tabs at the side (`"layout": "vertical"`), 156 x 58 | a list with the name and the project of each session |
| a message sent over HTTP while the screen is open | it and the answer appear by themselves |

Found: `ui.desktop` of Blood 0.0.21 (opens links, notifications) does not build here: "inline assembly keyword `__asm__` is not allowed on MSVC x86 targets".
It is not needed for the terminal.

Not tried: typing and the mouse, copying, changing the size while it runs, opencode inside WSL, long output and speed, a session that waits for an answer,
the terminal inside our own program.

# Second trial: working in it (2026-12-26)

The same terminal of Blood, driven by a small program of ours (keys, mouse, sizes and pastes as a window would send them) and read as text.
opencode 2.6.4 on Windows and in a test Linux (WSL 2), each with a home of its own, a stand-in for the AI and made-up sessions.

| Tried | Result |
|---|---|
| start on Windows | the screen stands after 0.3 to 0.4 s |
| first start in the Linux | 7.1 s |
| typing, a paste of several lines, another size, a click on a tab, the wheel | work |
| `--session <id>` | opens that session, in a tab |
| the screen without the keyboard focus | a session that ends there stays "not seen", as wanted |
| copying in the Linux | opencode copies as soon as something is marked, with the escape code OSC 52. Blood's terminal passes that over, so the program reads it itself (`app/copies.blood`) |
| the server in the Linux without any window | goes on, and the agents with it |

Changed in the design because of it, and because of reading the source of 2.6.4:

- `--server <address>` is always given, not only when versions differ. With it a screen never replaces a server, and the tabs are the same ones.
- A running screen cannot be told to show another session: it hears an event for that (`tui.session.select`, `tui/src/app.tsx:1420`), but no route
  of the server sends it. So a click on another session starts the screen anew. The agents do not notice, they run in the server.

Not tried: a picture in the clipboard, the right mouse button.

# Third trial: in our own program (2026-12-26)

The program itself with opencode 2.6.4 on Windows, the made-up AI and four made-up sessions, without a window (`--headless-render`).

![A session that asks, opened from the menu](../../pictures/agents-open.png)

| Tried | Result |
|---|---|
| a session that asks | stands under "Waiting for you" with its question; a click opens it, and the question can be answered there |
| a session that ended | "answered"; opened, it counts as seen in opencode, and the row goes away |
| opened without saying again that it has the keys | never counted as seen: the first word came before opencode listened. So it is said every second |
| the light theme | opencode stays dark: the console of Windows says for itself that the background is black, and passes no other answer on |
| one request to the server | 0.8 to 1.3 ms, so a look at everything with 6 sessions and 18 helpers (92 requests) is about 0.1 s |
