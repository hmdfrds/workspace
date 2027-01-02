<img src="pkg/logo/logo.svg" width="96" alt="The logo: a W drawn as one line, whose last stroke branches off in blue and ends in a point">

# Workspace

One desktop program for the people who build software together with AIs: the page of the day, tasks, a wiki, what changed
in all projects, a map of the code, search, passwords, one conversation with the AI, and a page for sessions of
[opencode](https://opencode.ai) of your own. Written in [Blood](https://github.com/anomalyco/blood) 0.0.28.

```
app/        the program: the window, the menu, the way from one area to another
pkg/        its parts, one folder each: the areas you see, what they stand on, and the world outside (docs/STRUCTURE.md names each)
docs/       why it is built this way: STRUCTURE (how the parts fit), VISION, ROADMAP, and the designs
evidence/   not part of this repository: a checkout of hmdfrds/workspace-evidence with pictures, council rounds, trials and measurements
```

**Working on it?** Read [docs/STRUCTURE.md](docs/STRUCTURE.md) first. It is one page.

[Review a screen locally](docs/UI-REVIEW.md) with made-up data and all five themes.

## Build

```sh
blood pkg fetch                            # once
blood check && blood test
blood build workspace.main -o workspace.exe
```

The diagrams come from [glideboard](https://github.com/hmdfrds/glideboard).

GitHub runs every test and builds the program for each pull request and for `main`, on seven computers at once
([tests.yml](.github/workflows/tests.yml)). The finished program hangs on each run as `Workspace`, for seven days.

`app/build.ps1` builds it for Windows into `target\Workspace`, a folder that can lie anywhere. `version.txt` in it says which commit it is.
`app/pack.ps1` makes `target\Workspace.zip` of it for another computer. Finished ones are on the [page of the releases](https://github.com/hmdfrds/workspace/releases).

The logo is drawn in `pkg/logo`. After a change there, `blood run logo.main` makes the icon of the program, `app/workspace.ico`, again.

## Licence

[MIT](LICENSE).

## On another computer

Windows 10 or 11, nothing to install first. Unpack `Workspace.zip` anywhere and start `workspace.exe`. Windows does not know who
made the program and asks once: "More info", then "Run anyway". A newer version is unpacked over the old one while the program is
closed; your files lie somewhere else and stay as they are. Git 2.40 or newer has to be there, in Windows or in WSL, wherever your projects are
([what an older one lacks](docs/design/architecture.md#what-git-is-told)),
and [opencode](https://opencode.ai) for the chat.

## Your files

Everything is a plain file in the folder `Workspace` of your home folder (or the one named in `WORKSPACE_FOLDER`), so any
other program may read and change it. If you already have a folder `Workspace` with other things in it, that one stays as it is and
your pages are in `Workspace 2`; Settings says where they are. The program reads it again every 20 seconds; when both changed the same file, it
keeps both versions. One folder belongs to one computer: `History` in it is a git store, and two computers that share it through
OneDrive, Dropbox or the like can [damage it](https://git-scm.com/docs/gitfaq). For a copy somewhere else there is "Backup" in Settings. Nothing is ever erased: what is deleted lies in a folder `Deleted`, and
"Old versions" below the wiki shows every change of every page, day, task and board and brings the old words
back, also of what the AI took away.

| File | What it is |
|---|---|
| `Today/2026-12-24.md` | the page of a day; a new one starts at midnight |
| `conversations.json` | requests and answers grouped by OpenCode store and chat, with one sequence of line numbers for the folder |
| `open-today.json` | the last saved list of open Today lines for the chat, made from `conversations.json` and the menu |
| `arrived.json` | which commit brought a change whose own commit git may throw away, so that "in develop" stays true after its branch is deleted |
| `Chats/lead.json` | the chat draft, its subject and messages that still need confirmation. Until January 2027 it was `draft.json`, which the first start moves here |
| `Chats/lead.recovery.json` | the last safe edit when Chat could not read or replace its draft. [How it comes back](docs/design/agents.md#2-chat) |
| `round.json` | the start of the last comparison, with the store, chat, first and latest message IDs, time and Git marks |
| `seen.json` | every page and every board of the wiki as you saw it last, so that the program can show what changed since; without it every page counts as seen |
| `written.json` | what the program wrote into the pages and the history does not have yet, so that your words stay yours when the power goes: by check sums, and with the whole text of a page where you and the AI wrote by turns. Most of the time it is not there |
| `unsaved-…-Wiki.json`, `-Today`, `-Tasks`, `-Map` | Each file keeps one writer’s words for one page. Keep these files with the folder. The next start saves what it can. If even the copy does not fit, Workspace tells you when you close it. |
| `Tasks/20261224-163012.md` | a task with a page of its own, named after the moment it was made |
| `Wiki/…`, `Wiki/SUMMARY.md` | the pages, and their order as [mdBook](https://rust-lang.github.io/mdBook/format/summary.html) reads it |
| `Pictures/…` | the pictures on all pages: `![](../Pictures/name.png)` in a line of its own |
| `Wiki/….board` | a diagram, in a part of [D2](https://d2lang.com): `![](name.board)` in a line of its own shows it |
| `Map/<project>.json` | the named parts of a project, written by the AI when it is asked to |
| `Map/Notes.md` | notes and arrows on the map, a line each, by the person or by the AI |
| `Themes/<name>.json` | a theme of your own, see below |
| `History` | every change of the pages, the boards and the map, with who made it: a git store of its own, which never leaves this computer |
| `secrets.json` | your passwords and keys, encrypted by Windows for your login: another person or another computer cannot open them. Their names and details are plain words |
| `settings.json` | the folders of your projects, which projects in them are left out, up to where you saw their changes, from which commit on they are searched for calls to addresses that are gone, the theme, whether the menu is folded, and where the copies of each day go |
| `.changed` | the exact lines of what changed since your message, for the second AI that checks them. Emptied at each start |
| `chat.json` | which conversation of opencode is the one on the right, and what the AI was last told of its instructions. The words themselves are kept by opencode, in its own folder, so a copy of this folder does not hold them |
| `AGENTS.md`, `.opencode/agents/lead.md`, `…/checker.md` | what the AI is told. Change them and it follows; what you did not change is renewed with a new version |

- **The menu** folds to a strip of icons with the button at its lower end or Ctrl+Shift+B. A number there says how much waits for you. A click on it brings the words back.
- **Today**: one page for each day, a new one at midnight. The days before stand below it in the same scroll, the newest first. Click into one, or go there with the arrow keys, and write. "Today" in the menu brings you back to the page of today.
- **Tasks**: a box (`- [ ] `) on any day is a task, and stands in Tasks until you tick it, here or there. Ctrl+L makes one of a line, Ctrl+N writes a new one from everywhere and brings you back. One that needs more words or a picture gets a page: "Make a page" behind the box. Ctrl+Enter on a card, or on its page, gives the task to the AI, with all that stands on its page. What the AI is at stands in the menu and not in Tasks. Type `@friday` behind it, and it stands under "Waiting for you" from that day on; until then it is the last among the cards.
- **Tables and quotes**: a Markdown table on a page is drawn as a table, and `> ` starts a quote. Put the caret into a table and its lines are there to
  write on. `*slanted*`, `**bold**`, `~~struck~~`. A quote whose first line is `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` or `[!CAUTION]` is a coloured note, as on GitHub.
- **Tags**: a word like `#login` on a page, in a task, in the wiki or in a note on the map. A click on it shows everything that has
  it. `#` in Search lists all tags, and "Rename" gives one another name in all of these places.
- **Search**: Ctrl+Shift+F opens a window above whatever you do, with your marked words in it. Enter opens what was found at its line. Esc closes it, and your caret is where it was.
- **A line for the AI**: Ctrl+Enter on the page of the day gives the line to the AI, word for word. Behind it stands where the work is: with the AI, asks you, not pushed, pushed, in develop, answered or no answer. When the next move is yours, the line stands in the menu under "Waiting for you", in every place. A click shows its commits, and the chat goes to the answer. What the small cross or a tick took away there comes back with "Undo", which stands in the row until the mouse leaves the menu. The sign beside it is "Reply": what you write next, such as "push it", belongs to that line. The program adds nothing to the page.
- **Pictures**: Ctrl+V puts a copied picture or picture file on the page, or with the title of a new task (Windows only so far). A double click opens it large.
- **Diagrams**: ask the AI for one, on a page of the wiki or of a day. It is a small text file that the AI changes by one line, and
  the diagram on the screen follows at once. A click opens it large: there you pull boxes, colour and rename them. Boxes can hold
  code, tables and pictures, and the buttons above it show other cases of the same diagram.
- **Secrets**: write `password ||hunter2||` on any page or in the chat. With the second `||` the password goes into `secrets.json`, encrypted, and the text keeps `||•••• password||`, named after the words before it. If you leave the closing `||` off, the page waits in memory. **Go to line** brings you back to finish or remove it. Other pages can save. A crash can lose the waiting changes. A click on the name copies the password. In **Secrets** you can type a new password privately or add one from the clipboard, including a key with many lines. An agent can [ask for a new secret](docs/design/secrets.md#when-an-agent-needs-a-new-secret) with visible details. You decide whether to save it. Enter the value yourself or let Secrets generate it here. The agent receives only the name and the outcome. "Edit" there gives one a list of details that are not hidden: host, user, port, website or whatever you call it. "SSH", "Database" and "Login" put the usual ones there, a click on a detail copies it, and one that looks like a password is pointed out. A password that is a whole address (`postgres://user:password@host/orders`) can be taken apart there with one button. The AI writes a detail when you ask it to. "Edit" also gives a secret another name, in every note too; deleted pages and old versions keep the old name, and it still works. "Find old passwords in notes" there looks through the `.md` and `.txt` files of any folder, for example an Obsidian vault, for what looks like a password, a key or a token. It shows each line with dots, and a note changes only when you press "Move". It does not find a password without a word like `password` or `token` near it, and old versions of a note (git, a sync service, a backup) still hold what was moved. The AI reads names and details, never a password, and may use every one: `secret.exe`, beside the program, runs a command with the password in it and shows dots where the command prints it. `PGHOST=orders-db.host` gives a command a detail. ssh, scp and git over ssh get it the moment they ask for a password or for the passphrase of a key. Other programs that run under your login can ask Windows for them as well, and after a move to another computer they have to be written once more: keep the ones you cannot get again in a second place.
- **Themes**: Settings has Dark, Light, Porcelain, Slate and Shadow Gate. A file `Themes/Paper.json` adds "Paper", at the latest 20 seconds later:

  ```json
  { "base": "light", "page": "#fdf6e3", "side": "#f3ead3", "active": "#e6dcc0", "accent": "#268bd2" }
  ```

  Names: `page`, `raised`, `side`, `active`, `line`, `quiet`, `soft`, `ink`, `accent`, `red`, `green`, `cyan`, `pink`, `yellow`, `orange`, `blue`.
  What is missing is as in its `base`, `dark` or `light`. Words that would be hard to read get a stronger shade by themselves.
  The first five are grounds: all of them dark or all bright, or no words could be read on them, and Settings says so.
  A file named like one of the five, such as `Themes/Slate.json`, takes its place. A theme changes colours and never a word.
- **History**: every change of a page, a board, a day, a task and the map is kept, with who made it, by the installed `git` (the one in WSL where Windows has none) in a store of its own
  (`History` in the folder of the workspace). A minute after the last letter, every five minutes while you write on, and when the program closes, a worker keeps what is new; writing
  never waits for it, and without git everything else works as before. "The AI" stands there only when a step of the AI or of a helper
  shows it: a tool that named the page, or a command that named it and ran in that moment. A script that changes pages without naming them
  is "another program". "History" above a page of the wiki shows its versions, the newest first, with what was different in each, and "Put this
  version back" writes the old text on the page, where Ctrl+Z takes it away again. Nothing is ever taken out of the store. So a password that stood in a page as plain text, from before Secrets knew it,
  stays in the old versions after it was moved out of the page.
- **Backup**: choose a folder in Settings, best on another disk, and once a day everything in your workspace is copied there as one zip. The newest seven stay, and the first
  of each of the last three months; pictures lie once beside them, and none is ever taken away. "How to get it back.txt" beside the copies says what to do on a new computer, without this program.
  Not in it: what was said in the chat. Passwords are in it, but only the Windows login on the computer where they were kept can open them. When no copy could be made, the program says so once a day.
- **Agents**: opencode itself, with its tabs, for work that you lead. A session in it that waits for you stands in the
  menu under "Waiting for you", in every place, and a click goes there.
- **Changes** is a picture. Each branch that lives long (the main one, and the newest releases) is an upright line, and each change a box
  beside them, the newest below. A full dot says on which branch it landed, a small one that the branch had it when it was cut. No
  dot means that no commit there tells of it; the same code can still be there. At the right stands what has not landed: open branches
  on the server, those on this computer, and where you are. The wheel travels, `+` and `-` or Ctrl with the wheel show it from close
  and from far, a click opens a change beside it, and Esc closes it. "Nothing new" stands there only when all projects were fetched today; otherwise a
  button asks the AI to fetch, because the program itself never does. A release branch is known by its name (`release`, `support`) or by
  the tag of a release on it.
- **Projects** use the installed `git`, and your own settings of it change nothing in what is found. Workspace never fetches. A folder can hold several projects. “Leave out” in Settings
  hides one from Changes and the map, with all its worktrees. Each project starts at **Wait for me**. You can
  [allow a new branch](docs/design/today.md#when-a-line-has-its-own-branch) for finished lines in one project on GitHub.
  Workspace leaves existing branches alone. Merge through a pull request.
- **The commits of a change**: "5 commits" unfolds to a row for each, with who made it and when. A click opens that one alone, with its files and
  lines, and Esc leads back. After seven of them stands "and 3 more commits", and there wait also those that are only called "wip" or "fix". Work on
  the branch that is not committed yet has the first row. Below "A test was switched off", and every other fact that one commit alone brought,
  stands that commit, and a click opens it.
- **Ask**: beside what is new in Changes. The AI reads every change that came and says in a few lines what you should know, each with a
  link that opens the change. On an opened change it explains that one.
- **A second AI**: when the opened change is your own or that of your AI, "Ask" gives it to one that did not do the work (`checker.md`).
  It says what is different now, what is not as it was asked, and what else changed. It only reads, and it can be wrong. With `model:` in that file it is another model.
- **Not committed yet**: what you or an AI wrote and nobody has committed stands under "You are here" in Changes and opens like a commit, with
  everything that belongs to one. Git makes a commit of it in a temporary folder of the program, and the project stays as it is.
  Files of more than 5 MB are left out, and it says so.
- **Changed since your message**: when the AI and its helpers have finished, the chat shows below the answer what is different in
  the projects since you wrote, committed or not: the files and lines of each project, and "Must read" when there is something. A
  click opens it like a commit. Git is asked for it, not the AI, so what you or another program changed meanwhile is in it too. When a fetch
  or a pull brought changes of colleagues, one row says how many and what of them has to be read: "From others   12 changes   migration".
  Others are all who do not commit with the name that this project has here; the AI uses that name too.
- **Was it tested**: the same place says how many tests passed or failed after your message, with the command, and in red when files
  changed after that. It is read from what the commands of the AI and its helpers printed (Maven, Karma, Jest, Vitest), so an AI
  that only says "all tests pass" changes nothing there. Tests that ran in another program are not seen. An opened change that your AI made says
  it too: only the tests that ran in its project with no change between them and the commit, and else "No test seen since the last change". When
  another command ran between the two, it says that files can have changed.
- **Still calls**: when the main line of a server stopped to answer an address and the main line of another project still calls it, the
  change that did it says so in red, and it stands first under "Waiting for you": "order-list.ts in ui still calls /api/orders/old". It goes
  when it is mended. When the other project was not fetched since the change arrived on this computer, it can be mended there already; then it is not red and says as of when. A branch
  on this computer that would do the same says so before it is merged. It is read from the text: the endpoints of Spring, and what
  TypeScript and Feign clients ask for. An address that is put together only while the program runs is not seen, so silence proves nothing. Compared is the first main
  line of each project (the one that its server names, or a `develop` where work still arrives), not the lines of releases.
- **Conflicts with main**: an opened branch that cannot be merged as it is names the files in which its line has something else by now, before anybody tries the
  merge. It is asked each time the branch is opened, with a trial merge of git 2.38 or newer that writes nothing into the project. Nothing is
  said when it fits, when git is older, or when the project names filters or merge programs of its own, for those would be started.
- **Merged under other numbers**: a branch that was merged with "Squash and merge" or "Rebase and merge" is no open work any more, though git finds none of its commits in the main line. Changes
  leaves it out and opens the commit that brought it, of several the last, and a line of your day whose work went in that way says "in main", also when the branch is deleted.
  It is compared by content: the difference of the whole branch with that of one commit, then each commit with its copy. When somebody changed the same lines while
  merging, or only a part of it came in, it still looks open.
- **Must read**: a change that touches a database migration, an API endpoint, a security rule, or that deletes or switches
  off tests is marked in Changes, "to read" above it goes from one to the next, and it says why, with the lines that prove it, when it is opened. Fixed rules decide that
  (`pkg/repo/must.blood`), no AI. They know Spring, Flyway, Liquibase and Angular. A test that comes switched off in a new file marks nothing, for no check was lost; the opened change has it. With nothing to read there is no such button, and an opened change says that the rules found nothing.
  When a Spring endpoint is gone, it names the files that still ask for it, also in another project, and a click leads there.
  It knows the method too: when `DELETE` goes and `GET` stays, only who sends `DELETE` is named. Silence proves nothing, for an address can be put together in ways
  that nobody can read from the text. And a named file can still be right, when a gateway answers it.
- **From a UI to its server**: the map joins an Angular file to the Spring controller that answers it, also when they are two
  projects. An open file names what it uses and what uses it; a click leads there. It is read from the text, so a missing line
  proves nothing: addresses from generated interfaces (OpenAPI), or that the server hands out while it runs, are not seen. And
  where two servers have the same addresses, a line can lead to the wrong one.
- **Projects in WSL**: "Choose in Ubuntu" in Settings opens the folder window of Windows in your home folder there. Typing `~/work` or
  `\\wsl.localhost\Ubuntu\home\ana\work` does the same. The program stays in Windows and
  uses the git in that Linux, which reads such projects several times faster. The AI is then the opencode in there as well.
- **The AI** runs in [opencode](https://opencode.ai) 2.6.4 with the subscriptions it has. Nothing starts before the click
  on "Connect opencode". The main AI can change [tasks through the open window](docs/design/tasks.md#7-what-the-ai-is-told).
  It can write wiki pages, the map and themes. The page of a day stays read-only for the AI. It gets
  every permission without a question, as with `opencode --yolo`: what the rules in `.opencode/agents` and in the settings of
  opencode forbid stays forbidden, and only what the rules of a company want a person for still comes to you.
