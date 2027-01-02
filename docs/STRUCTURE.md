# How the program is put together

```
app/            the program: the window, the menu, the way from one area to another, the workers
pkg/
  today/        the page of the day                         \
  tasks/        open boxes of all days as cards, their pages |
  wiki/         pages as a tree                              |
  custom/       the custom pages: their list, and the open one |
  search/       a window: one field over all pages and tags  |  areas: what a person sees
  changes/      what happened in all projects                |
  map/          all projects from above                      |
  chat/         a conversation with an AI                    |
  secrets/      all passwords and keys, and their details    |
  settings/     the projects, the theme, settings.json       |
  sent/         the lines the AI was given, in the menu      |
  aside/        the small window beside a sentence           |
  card/         what is known of a place in the code         |
  brainstorm/   a problem and its solution, worked out with an agent: so far its record, rules and tools /
  vcs/          asks the installed git about projects       \
  publish/      sends a new branch with permission for one project |
  calls/        who asks which server for what, from the code |
  listen/       whether something moved in a project         |
  opencode/     the server that runs the AI                  |  the world outside: only the program uses them,
  history/      keeps every change of a page, and by whom    |  and `map` reads files with `vcs`
  backup/       copies the whole workspace once a day        |
  shares/       the files of a Linux: their names, and silence|
  pictures/     picture files, and their pixels              |
  desktop/      the clipboard, files and folders, crashes    |
  script/       runs the scripts of pages and the processes of custom pages, and ends them |
  browser/      a page of the web inside of the window, with the browser part of Windows ([design/browser.md](design/browser.md)) /
  editor/       a text on the screen, to read and to write  \
  vault/        keeps passwords, encrypted by Windows        |
  look/         themes, letter sizes, buttons, notices       |
  markdown/     the text of a page, its links and tags       |  what all of these stand on
  talk/         the conversation with the AI, its models and accounts, as data  |
  pages/        the custom pages, as data: what each offers, and every rule about the questions to it |
  repo/         what is known about a project, as data       |
  files/        saving without losing what others wrote      |
  wsl/          paths and programs of a Linux in Windows    /
  addresses/    where a link leads, and how it is written: below all of them
  reading/      what an answer does not have, and the one sentence that says so: below all of them too ([design/nothing.md](design/nothing.md))
  passage/      whether words stand in a text, where, and whether exactly once: for a proof in the wiki and for a mark by Lead, below `markdown` and `repo`
  door/         the local pipe, request format and outcomes shared by the window and ws.exe
  command/      a small program of its own, secret.exe: an AI uses a password without seeing it
  ws/           a small program of its own, ws.exe: hands a word to the open window and prints the answer
  desk/         works an area with keys and mouse, for tests only
  trial/        small git repositories, the place for a folder in a Linux and the end of a started opencode, for tests only; it stands on `wsl`
  odd/          texts damaged at random, for the tests of whatever reads text from outside
  front/        one window in front at a time, for the tests that open one which a person sees
  refused/      a disk that says no to one file, for the tests of whatever saves something
  samples/      every shared button and row of `look` in every state and theme, a page to look at and the tests of them; it stands on `settings` for the themes ([design/parts.md](design/parts.md))
  logo/         the drawings of the logo, and the small program that makes `app/workspace.ico` of them
docs/           what is built and why; docs/design has the agreed design of each area, and it changes in the same pull request as the code
```

Dependencies go downwards only, and `package.blood` names them. The program knows every area. No area knows the program,
another area, or the world outside. The exceptions: `map` shows what `changes` found in the same frame. Their menu speaks `changes.Filter`.
Only the window passes those actions to `changes.Msg` (#825, `app/borders_tests.blood`). The map reads the lines
of a file with `vcs` in its own `do_job`. On the map `calls` supplies who asks whom and itself reads commits with `vcs`.

`pages` is built like `talk` and is not the pages of the wiki: its `Book` hears what happened and says what is to be done, `script` does it, and `app/custom.blood` owns both
([design/pages.md](design/pages.md)). Only its `keeper.blood` touches the disk, which a test holds (`app/borders_tests.blood`).

`brainstorm` decides everything in files without a right, and only its `keeper.blood` touches the disk; the same test holds it
([design/brainstorming.md](design/brainstorming.md)).

`talk` and `repo` are why no area can start a program or reach the network: they say what can be asked and answered, as
data (`talk` knows `repo`, for a helper works in a project). An area asks with a `Job` of theirs, the program gives it to a worker, and `opencode` or `vcs` does it; who
still asks for an endpoint that is gone is found by `calls`, which knows what an address is.

`vcs` stays read-only. Only the window can combine a live line with a saved permission for one project.
It gives `publish` one branch and a way to check whether that permission still holds. `settings` and `sent`
can neither run the command nor supply another destination ([#134](design/today.md#when-a-line-has-its-own-branch)).

A diagram is read, placed and drawn by `board` and `boardview` of [glideboard](https://github.com/hmdfrds/glideboard), a repository of its own
(#335). They know no page, no file and no theme: `app/boards.blood` reads the files and says how a worker writes them, and `board_style` in `pkg/editor/blocks.blood` hands
in the colours and letter sizes. Every `package.blood` that names them names the same tag, and a fault of theirs is mended there.

Every text on the screen goes through `editor`: `Sheet.of` breaks it into rows and `show` draws those in sight, for a page, for the
chat, and for a picture or a board seen large. What stands in a text and is drawn (a table, a difference, code from a place, a footnote, a picture, a board) is a block:
`pkg/editor/blocks.blood` has the one list of them, and only this file asks which one something is
(`app/blocks_tests.blood`). Another kind of block is one more word in that list, and then every place shows it.

`files` creates, writes, moves and removes pages. Its calls `create`, `write`, `move_to` and `remove` record what was there
before and after (`files.Act`), and `history` keeps it in a git store of its own, `History` in the folder of the workspace,
by a worker. Whatever that store finds on the disk and nobody said is by somebody else: by the AI when one of its steps shows it
(`opencode.wrote_since`, `history.by_ai`), or else by another program (#94, #17). `history` also shows the versions of a page, and the
list of everything that was changed, in the middle of the window like what is seen large. An old text goes back through the page itself
when it is open, so that Ctrl+Z takes it back, and else through `files.write` (`app/past.blood`, #17).

The place Agents is no area but a part of the program (`app/agents.blood`, `app/terminal.blood`), for it runs a program in the
terminal of Blood and no area may start one. The sessions in it belong to opencode: `opencode/sessions.blood` reads which of them
ask, work or have ended, `talk` holds that as data, and `sent` makes the rows of the menu from it (#214).

The mouse gets its shape from one rule, `shape` in `app/cursor.blood` (#504): a hand where a click does something, a beam where one writes, an arrow
everywhere else. It reads that from what `v.on_click` and a field say anyway, so a new button needs no word about it. Only a control with many
things in it says more, with `look.opens` or `look.writes`: a page, the tree of the wiki, the map. `app/cursor_tests.blood` points at every
part of every place, clicks it and compares. What is under the mouse gets `look.pointed`, the ink of the theme over what lies below, as strong in
every theme.

`app/borders_tests.blood` holds this order. The compiler itself refuses a package that `package.blood` does not name, and a circle
(Blood 0.0.28, tried in #877).

What covers the page has one fixed order, and `State.middle` in `app/middle.blood` knows it (#528): the older words of a page, a picture or a board
seen large, a file of a project, what the AI shows. Whoever goes somewhere else calls `State.uncover`. What floats above all that and leaves the page in sight is in
`app/front.blood`: the small window beside a sentence, and Search above it (#521). It also decides who has the keys, for every message, so an area
just asks for them ([design/search.md](design/search.md)).

What the window asks every page (draw yourself, take the keys again, which text is open, where do pasted words go, what is wrong with you) stands in
`app/pages.blood`, one function for each question, without a `_`. So a page that lacks an answer does not build.

What one can do with the things of an area that has acts comes from that area ([acts.md](design/acts.md), `app/acts.blood`). For all others the operations in `app/commands.blood` supply the terminal help, Lead's tool, the reads allowed on a page and what a custom page can ask and do (`app/page_calls.blood`). The window dispatches
a checked request in `app/asked.blood`. Only the owning area decides what happened. The terminal prints words and Lead reads the outcome as data.

What the AI shows is a second window state with the same pages, made for that one look (`app/shown.blood`), so no area has to know that it is shown.
An area whose `State` can save or mark something as seen says in `to_show` how a copy of it looks that does neither.

## An area

Every area has the same outside, so that whoever knows one knows all of them:

| Name | What it is |
|---|---|
| `State` | everything it remembers. `home` (where it stands in the window) and `folder` come from the program |
| `Msg` | everything that can happen to it. Messages from outside stand first and say so |
| `draw(mut v, state, room)` | what it looks like, in the room it is given |
| `State.on(mut s, msg, mut cmds) -> Option<Out>` | how it answers. `Out` is what only the program can do: open a link, use the clipboard, ask the AI |
| `State.jobs` and `do_job(job)` | all work on the disk and everything slow, done by a worker behind the window; the answer comes back as a `Msg`. Who writes files has a keeper that lives with the worker ([saving.md](design/saving.md)) |
| `State.wants` and `State.work()` | what was clicked, made into jobs once in every turn, after the passwords are out of the words. It has no right to the disk |

An area whose acts have moved to [acts.md](design/acts.md) has two more. Settings is the first one (#1120):

| Name | What it is |
|---|---|
| `Change` | everything that one can do with its things, as a closed list with values. Each is a button, a key, and a command at the door |
| `State.act(change, asked)` | the only way in, for a click and for the door. It asks `can` once more, and the answer comes back by the number of who asked |

So drawing and answering never touch the disk, the network or the clipboard, and an area is tested without any of them.
This is `ui.App` of Blood's own toolkit (`pkg/ui/step.blood`, 0.0.21) with one thing added: `Out`. An area has its own
messages: the program wraps them with `ui.View.scope` when it draws, and with `pass` (`app/window.blood`) when it answers.

An area says in its own place what went wrong and what to know (`said`, a `look.Notice`). The program repeats it above every
other area until somebody read it (`State.lines` in `app/lines.blood`). What could not be read is said only by its area.

## Rules

1. **One reason to change.** What changes together stands together: the drawing, the answers, the files and the tests of
   the wiki are in `pkg/wiki`. What another system decides (git, opencode, the disk) has a package of its own.
2. **A new area is a new folder**, a `Dep` in `app/package.blood`, a row in `app/borders_tests.blood`, an entry in the menu
   (`app/menu.blood`), in `app/state.blood` a `Place`, a `Msg` and a part of `State`, in `app/window.blood` an arm in `answer`, in
   `app/outs.blood` what it wants from the others, and an answer to every
   question of `app/pages.blood`, with its place in `PAGES`. The compiler names every arm and every answer that is missing, for no `match` on a
   page has a `_`; a test holds that, and names a page that `PAGES` lacks. `Place.written` says whether somebody writes a text on it, and what is about a text
   asks only that. A new folder of the workspace stands in `files.PAGES`, which tags, the history and the search for old passwords read, or with its reason in
   `app/folders_tests.blood`; a test names one that stands in neither. Nobody names these: if the area works on the disk, a line in `State.work`, `look`, `keep_all` and `end_writing` of
   `app/work.blood` and in the lists of `app/kept.blood` and `app/leaving.blood`; if it writes pages, one in `State.take_acts`; if it has slow work, one in `State.hand_out` and a `Job`.
3. **Rights are named.** A function that touches the disk, the network, the clock or another program says so in its
   signature (`needs { std.sys.Fs }`), and only a caller that has this right can call it. `caps` in `package.blood` says
   which rights a package may take by itself, and must cover the packages it stands on. The compiler refuses the rest.
   It does not refuse a `needs` in a package with `caps: []`; there the review has to look.
4. **No prefixes.** The package gives the name: `wiki.State`, `wiki.Page`, not `WikiState`, `wiki_page`. What works on a
   type is a method of it.
5. **Small outside.** `priv` for everything that no other file needs. Without it a name is public in Blood
   (`docs/style.md` of Blood 0.0.28, "Visibility").
6. **Files by concept**, about 100 to 500 lines. The file named like the package holds `State`, `Msg` and `on` and is the
   one to read first. No `utils`, no `common`.
7. **Tests stand beside the code** as `*_tests.blood`, and every file says in its first lines which tests prove it.
   `look` has tests for its colours; the rest of it is drawn in the tests of every area.
   A package that reads text from outside (code, a message of git, a page, an answer of the AI) gives each of its readers to `odd_tests.blood`, which damages
   texts at random: a fault cannot be caught in Blood, so one odd file would end the whole program (#794). A new reader is one more line there.
   `app/odd_tests.blood` draws the whole window with such texts and works it with random keys and clicks (#809): a new place is one more line in `random_place`.
   `Odd.history` makes a real git repository with odd names (#815): a new question to git is one more line in `pkg/vcs/history_tests.blood`,
   which asks it on Windows and inside a Linux (#827).
   `app/power_tests.blood` lets the power go at every write of a click and starts the program again (#846): a new deed that changes two files is one more
   line in `do_deed`. `app/refused_tests.blood` lets the disk refuse those writes and work again (#850), and `app/unread_tests.blood` the reads of the start and of a look (#904).
   A test that needs what is not on every computer says so with `std.test.skip(reason)`, never with `return`: that would count as passed. One that
   needs a real Linux in Windows begins with "linux: " and asks for its name in `WORKSPACE_WSL`; GitHub runs all of those in a job of their own (#636).
   A folder that it makes through the share goes into `trial.room`, for Ubuntu empties its `/tmp` when its services start (#1220).
8. **No warning of `blood lint`** (job `lint` of `.github/workflows/tests.yml`, #972). Above all, a `catch`
   names the failures it expects (`std.sys.IoError { .. } | std.Malformed { .. }`) and never says `_`: a kind that comes later is then refused by
   the compiler and not hidden. What is only advice stops nobody. Blood can switch off a kind (`blood-lint.json`) and not a single place, so two are off:
   - `empty_catch_swallow`: it also warns when the failure is named and the empty answer is meant, as "no file yet, so no text". `silent_catch` stays on.
   - `sleep_in_test`: it stood at 13 places, and each waits for something real (another program, a worker, a slow disk that is acted), where a clock that is
     acted would never let it come. It does not see a wait inside a helper either.

Where this comes from: Blood's own guide (`docs/guide/packages.md`, `docs/guide/style.md`, `docs/style.md`, tag
v0.0.28). Decided in issue #68.

## A new Blood

Whoever takes in a new version looks at two things (Firda, 2026-12-31):

- **What broke**: the pull request with the new version.
- **What our own code can do better with it**: one issue with a table, as #972. Each row names the new thing, our place (`file:line`), and whether it is
  worth it and why; what is not worth it stands there too. What is worth it becomes a small pull request, and nothing changes only because it is new.

To look at: the release pages, what we build by hand and Blood has by now (`blood pkg search`), our comments that name a limit of an older version
(`git grep "Blood 0.0"`), `blood lint` and `blood lint --dead`.
