# Workspace, the program with the window

Written in Blood 0.0.21. Build and test from this folder:

```sh
blood pkg lock   # once
blood test
blood build      # makes workspace.exe
```

`workspace.exe` opens today's page. Pages are Markdown files in `Workspace/Today` in your home folder; another folder can
be named in `WORKSPACE_FOLDER`. `workspace.exe map` (or `today`, `tasks`, `changes`, `inside`, `wiki`, `search`,
`settings`) draws that place with made-up content. That look is a draft and not agreed on.

A picture without opening a window: `workspace.exe map --headless-render map.png --frames 3`.
