# How the program is put together

```
app/            the program: the window, the menu, the way from one area to another, the workers
pkg/
  today/        the page of the day                         \
  tasks/        the board, and the page of a task            |
  wiki/         pages as a tree                              |
  search/       one field that finds everything              |  areas: what a person sees
  changes/      what happened in all projects                |
  map/          all projects from above                      |
  chat/         the one conversation with the AI             |
  settings/     the projects, and settings.json             /
  editor/       the area a page is written in               \
  look/         colours, letter sizes, buttons, notices      |  what the areas stand on
  markdown/     the text of a page, its links and tags      |
  talk/         the conversation with the AI, as data       |
  repo/         what is known about a project, as data      /
  files/        saving without losing what others wrote     \
  git/          asks the installed git about projects        |  the world outside
  opencode/     the server that runs the AI                 /
  desk/         works an area with keys and mouse, for tests only
  trial/        small git repositories, for tests only
docs/           what is built and why
```

Dependencies go downwards only, and `package.blood` names them. The program knows every area. No area knows the program,
and no area knows another one, with one exception: `map` shows what `changes` found, in the same frame.

`talk` and `repo` are why no area can start a program or reach the network: they say what can be asked and answered, as
data. An area asks with a `Job` of theirs, the program gives it to a worker, and `opencode` or `git` does it. Another AI
server or another version control would be another package beside these two, and no area would notice. (`map` is the
exception here too: it reads the lines of a file with `git`, in its own `do_job`.)

`app/borders_tests.blood` holds this order: Blood 0.0.21 itself lets a package use any other one of the workspace, also in a
circle (tried in #68).

## An area

Every area has the same outside, so that whoever knows one knows all of them:

| Name | What it is |
|---|---|
| `State` | everything it remembers. `home` (where it stands in the window) and `folder` come from the program |
| `Msg` | everything that can happen to it. Messages from outside stand first and say so |
| `draw(mut v, state, room)` | what it looks like, in the room it is given |
| `State.on(mut s, msg, mut cmds) -> Option<Out>` | how it answers. `Out` is what only the program can do: open a link, use the clipboard, ask the AI |
| `State.wants` and `State.work()` | short work on the disk, done between two pictures |
| `State.jobs` and `do_job(job)` | slow work, done by a worker behind the window; the answer comes back as a `Msg` |

So drawing and answering never touch the disk, the network or the clipboard, and an area is tested without any of them.
This is `ui.App` of Blood's own toolkit (`pkg/ui/step.blood`, 0.0.21) with one thing added: `Out`. An area keeps its own
messages through `ui.View.scope` and `ui.Cmds.scope`.

## Rules

1. **One reason to change.** What changes together stands together: the drawing, the answers, the files and the tests of
   the wiki are in `pkg/wiki`. What another system decides (git, opencode, the disk) has a package of its own.
2. **A new area is a new folder** and one line in each of these places of `app/`: `Msg`, `State`, `draw`, `on`, and the work loop.
3. **Rights are named.** A function that touches the disk, the network, the clock or another program says so in its
   signature (`needs { std.sys.Fs }`), and only a caller that has this right can call it. `caps` in `package.blood` says
   which rights a package may take by itself, and must cover the packages it stands on. The compiler refuses the rest.
   It does not refuse a `needs` in a package with `caps: []`; there the review has to look.
4. **No prefixes.** The package gives the name: `wiki.State`, `wiki.Page`, not `WikiState`, `wiki_page`. What works on a
   type is a method of it.
5. **Small outside.** `priv` for everything that no other file needs. Without it a name is public in Blood 0.0.21
   (`docs/blood-style.md`, "Visibility").
6. **Files by concept**, about 100 to 500 lines. The file named like the package holds `State`, `Msg` and `on` and is the
   one to read first. No `utils`, no `common`.
7. **Tests stand beside the code** as `*_tests.blood`, and every file says in its first lines which tests prove it.

Where this comes from: Blood's own guide (`docs/guide/packages.md`, `docs/guide/style.md`, `docs/blood-style.md`, tag
v0.0.21). Decided in issue #68.
