# Workspace, the program with the window

Written in Blood 0.0.21. Build and test from this folder:

```sh
blood pkg lock   # once
blood test
blood build      # makes workspace.exe
```

`install.ps1` builds it, puts it into `tools\workspace` of the home folder and makes an entry in the Start menu.

`workspace.exe` opens today's page. Pages are Markdown files in `Workspace/Today` in your home folder, tasks are in
`Workspace/Tasks`, deleted tasks in `Workspace/Tasks/Deleted`. The pages of the wiki are in `Workspace/Wiki`, their order
and nesting in `Workspace/Wiki/SUMMARY.md` (a nested list of links, as mdBook reads it), deleted ones in
`Workspace/Wiki/Deleted`. Another folder can be named in `WORKSPACE_FOLDER`. Other programs may change these files while
it runs: it reads them again every 20 seconds, and when both changed the same file, it keeps both versions.

Ctrl+K searches all of it. A link in a page opens with a click, unless the caret is in it.

The chat on the right is one conversation that never changes, run by [opencode](https://opencode.ai) 2.6.4 with the
subscriptions it has. Nothing is started before the click on "Connect opencode". Then the program writes `chat.json` (which
conversation), `AGENTS.md` and `.opencode/agents/lead.md` (what the AI is told) into the folder, if they are not there.
Change the last two and the AI follows. The AI may write tasks and wiki pages, and asks before it writes on a day's page.

Changes shows what happened in the git projects that are named in Settings. It runs the installed `git` and only reads;
it never fetches. The projects, and up to where the changes were seen, are kept in `Workspace/settings.json`.

Map shows the same projects from above: every box is a folder or a named part, and what changed is coloured. The wheel
goes closer, dragging moves, a click goes into a box or opens a file, Escape goes back. The names of the parts are in
`Workspace/Map/<project>.json`, which the AI writes when it is asked to. Places that the AI links to in its answer carry
the numbers 1, 2, 3 on the map.
