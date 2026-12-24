# Workspace, the program with the window

Written in Blood 0.0.21. Build and test from this folder:

```sh
blood pkg lock   # once
blood test
blood build      # makes workspace.exe
```

`install.ps1` builds it, puts it into `tools\workspace` of the home folder and makes an entry in the Start menu.

`workspace.exe` opens today's page. Pages are Markdown files in `Workspace/Today` in your home folder, tasks are in
`Workspace/Tasks`, deleted tasks in `Workspace/Tasks/Deleted`. Another folder can be named in `WORKSPACE_FOLDER`. Other
programs may change these files while it runs: it reads them again every 20 seconds, and when both changed the same file,
it keeps both versions.

Changes shows what happened in the git projects that are named in Settings. It runs the installed `git` and only reads;
it never fetches. The projects, and up to where the changes were seen, are kept in `Workspace/settings.json`.

`workspace.exe map` (or `today`, `tasks`, `changes`, `inside`, `wiki`, `search`,
`settings`) draws that place with made-up content. That look is a draft and not agreed on.

A picture without opening a window: `workspace.exe map --headless-render map.png --frames 3`.
