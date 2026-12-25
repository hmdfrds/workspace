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
