# Architecture

How the workspace is built, why, and what proves it. The wishes are in `REQUIREMENTS.md` (R, L, C). Every file in `crates/` names the decision (D) it implements; `crates/testing/tests/architecture.rs` fails when one does not, when a number leads nowhere, or when a part uses another that it may not use.

## In one picture

```text
Windows                       │  beside the repositories (the same PC, or inside WSL)
                              │
┌──────────┐  JSON-RPC lines  │  ┌─────────────────────┐        ┌────────────┐
│  window  │◀────────────────▶│  │ workspace-backend   │──────▶ │ git        │ read only
│ (screen) │  over its pipe   │  │  serve              │        └────────────┘
└──────────┘                  │  │                     │  HTTP  ┌────────────┐   ┌───────┐
                              │  │                     │◀──────▶│ opencode   │──▶│ model │
                              │  └──────────┬──────────┘ events └─────┬──────┘   └───────┘
                              │             ▼                         │ starts, one per folder
                              │      ┌──────────────┐        ┌────────▼────────────┐
                              │      │ workspace.db │◀───────│ workspace-backend   │
                              │      └──────▲───────┘        │  mcp   (AI's tools) │
                              │             │                └─────────────────────┘
                              │             └── workspace-backend guard ◀── git, before a push by an AI
```

Two programs. The backend has four doors (`serve`, `mcp`, `call`, `guard`), and they all lead to one table of requests.

## The parts

| Part | Job | May use | Proven by |
|---|---|---|---|
| `api` | The contract: requests, documents, who may do what. No files, no network. | nothing of ours | its own tests |
| `store` | Keeps what is written down, with its whole history. | `api` | `store/tests` |
| `git` | Reads the repositories. Never writes to one. | `api` | `git/tests` |
| `backend` | The four doors, opencode, the cache. | `api`, `store`, `git` | `backend/tests` |
| `window` | The screen. Knows only the contract. | `api` | `window/tests` |
| `testing` | Test project, stand-in model, separate opencode. Never in the app. | `api` | used by the tests |

## Decisions

| Id | Decision |
|---|---|
| D1 | Two programs: a window, and a backend beside the repositories. They talk over the pipe the window opened. |
| D2 | The data file is what the programs share. No program of ours has to run for another one to work. |
| D3 | Everything written has one shape: a document with a kind, a title, Markdown, tags and a few fields. |
| D4 | Rights come from the door a request came through. They are checked in the store and again in the file. |
| D5 | History is one table that only grows. Undo writes a new version. |
| D6 | Every request is one type in one table. The AI's tools are generated from that table. |
| D7 | Only one module knows opencode. An event says that something changed; a read says what. |
| D8 | Changes are read with the git program. What a commit did is kept in a cache that can be deleted. |
| D9 | "Landed" means that the text of the change is in the branch. |
| D10 | Fixed rules say what is risky. An approval counts for one exact commit or version. |
| D11 | The window keeps no truth: lists load themselves again, and typed text is a draft until it is saved. |
| D12 | The tests run the real programs: the real window, the real opencode, real git. Only the model is a stand-in. |
| D13 | The screen is made of the toolkit's own parts, in one place, with one theme file. |

### D1 Two programs

The repositories, git and opencode are inside WSL on the work laptop (C2). Reading 3,325 files from Windows took 23 to 25 s, inside WSL 70 ms, and Windows gets no word when a file in WSL changes. So the part that reads has to be there, and the screen has to be on Windows.

| Instead of | Why not |
|---|---|
| One program on Windows | Too slow on the laptop, see above. |
| A server with a port | Port, password, start order, and finding a dead one. VS Code moved from a socket to `wsl.exe`'s pipe for its own server for this reason (release notes v1.63). |
| One program inside WSL that draws there | Windows inside WSL look and behave foreign. |

- VS Code and Zed split in the same place. Both camps of the design council reached this layout separately.
- **States:** `Starting`, `Up`, `Down` (`window/src/backend.rs`). A request without an answer is sent again to the next backend; its id makes sure that it is done once.
- **Silence:** a backend that says nothing for 4 checks (about 40 s) is ended and started again. Checked by freezing one: replaced after 36 s, by itself.

### D2 The file is what they share

SQLite in WAL mode, opened by the window's backend and by one tool server per folder an AI works in.

- A background service would be the other way. beads, the closest shipped product, built one and took it out again: "Removed daemon/RPC subsystem (~19,663 lines)" (its changelog, 0.50.0).
- Council, independent test: 4 programs saved the same document 2,000 times, 0 lost. Without the check of the version, 844 were lost. Killed 60 times while writing: 0 confirmed saves missing.
- SQLite keeps the last saves in a second file, `workspace.db-wal`. They are moved into `workspace.db` when the app closes, so a copy of that one file is whole (`after_closing_the_one_data_file_has_everything`). While the app is open, copy a file from `backups` instead.
- **Limit:** all programs must be on the same side of the WSL border (sqlite.org/wal.html). They are: opencode and the backend both run beside the repositories.

### D3 One shape

Issue, page, day, plan, approval, tag and settings are kinds of one document. History, undo, search, links, tags and the AI's tools exist once and work for all of them. A new kind is one entry in `api/src/documents.rs`; the compiler then names the places that must decide something about it.

- **Price:** what only one kind has is a small typed `Fields`, and lists cannot be sorted by such a field in the database. With thousands of documents, not millions, that is no problem.

### D4 Rights

The AI may do what Firda can, except write the daily note, approve, and change the settings (R3, R12, R13). The door decides who is asking; a request cannot claim to be somebody else. The file has the same rule as a trigger, so a program that writes to it directly meets it too.

- **Honest limit:** an AI with a shell runs as the same Windows or Linux user. It could remove the triggers if it wanted to. This stops mistakes, not intent. Nothing on one user account can do more.

### D5 History

`revision` holds every version as a whole. The database refuses to change, delete or replace one. "Current", links and search words can be built again from it.

- Whole versions instead of differences: any version is one read, and nothing has to be replayed. 109,500 versions of 2 KB are 0.32 GB (council).
- Two people on one page: far apart, both changes stay. On the same lines Firda's text stays, the AI's is in the history, and the window says so. An AI with an old version is told to read again.
- Backup: one checked copy a day, seven kept, and a second place if one is set.

### D6 One table of requests

A request is a type with a name, its rights and one sentence about it. The window calls it typed; the AI gets the same thing as a tool with a generated schema. Nothing can be offered to the AI by accident: `Access` has to be written, and a test compares.

### D7 opencode in one place

Everything about opencode is in `backend/src/opencode`. It connects through one plugin folder below the root folder, so nothing that Firda wrote is touched, and removing the folder removes everything.

- The lead has only reading tools, `subagent`, and ours. Helpers cannot start helpers, so every helper and every question can be seen. The test compares the exact list, so a new version of opencode with another tool fails it.
- The AI can look at a picture in a page or an issue (`get_picture`), if the model takes pictures.
- **States:** `NotSetUp`, `Down`, `Loading`, `Live` (`follow.rs`). opencode does not repeat missed events, so `Live` is reached only after reading everything since the last finished message.
- **The tools come first:** opencode waits 2 s for a tool server that is starting and then asks the model without its tools. With a start that took 5 s, the first message went out with 0 of our 16 tools. So `Live` also waits for them, up to 30 s, and says so if they do not come.
- **Limit:** opencode marks these routes as experimental. `backend/tests/opencode.rs` decides whether a new version can be used.

### D8 Reading git

The git program and not a library: worktrees, shallow clones and Firda's own git settings then behave as in the terminal. What a commit did never changes, so it is kept under its id. `cache.db` holds nothing that cannot be read again.

- Unfinished work is compared with the nearest of the main branch and the releases. With main alone, a small port to a release would show everything that release has and main has not (`a_port_to_a_release_shows_only_itself`).
- **Limit:** the list has what is on main and what is unfinished. A fix that was made only on a release is not in it.

### D9 Where did it land

A port is often written again as a new commit, so commit ids are not enough: they missed 8 of 148 ports. Looking for the lines found them. Numbers and limits: `design/where-did-it-land.md`.

### D10 Risk

Database, security, interfaces, configuration and removed tests are risky (`git/src/risk.rs`). A push by an AI with one of these stops until Firda has read that exact commit. One more commit, and it stops again. A push that takes commits off the main branch or a release branch always stops, and so does one that cannot be judged.

- Rules and not an AI's opinion: they give the same answer every time and can be read.
- The check is a git hook that is set for every shell command of an AI. It works for `git -C`, scripts and worktrees, runs the repository's own hook afterwards, and is not there in Firda's terminal. It also holds after the same chat was used in the terminal, where the council's first design failed.
- **Honest limit:** a program that wants to get around it can (`--no-verify` is denied, other ways are not). **Only branch protection on the git server is a lock.**

### D11 The window

- `query.rs`: a list or page that loads itself again when an event names it. One request at a time, so a slow git cannot build up a queue.
- `document/draft.rs`: a text is clean, typed or saving, and the rules between these are tested with two writers at random times. It is saved 0.9 s after the last key, every 10 s at the latest, and before the window closes. A chat message that was not sent yet is kept too, in the window's settings.
- `clippy.toml` in the window's folder: starting a program or reading a file there is an error, except for the backend itself, the window's own settings and a picture Firda chose. Cargo alone does not prevent that (council, tested).
- `route.rs`: a place is plain data. Search, links, buttons and the AI's messages all go somewhere in the same way.

### D12 Tests with the real programs

Most faults of this kind of app are between the programs. The window's tests type and click in the real window and ask another door what was kept. The opencode test uses the installed opencode with an empty home folder and a stand-in model on localhost, so it needs no account and sends nothing out.

### D13 The screen

Only parts of the toolkit (gpui-kit on gpui-fast, C1), used in `parts.rs` and in the pages. Colours are in one theme file (`graphite.json`), and no page has one of its own. Sizes follow the text size; only the window and the panels beside each other are measured in points.

- Code is coloured by syntect and not by tree-sitter: the window shows code and does not edit it, so it needs no syntax tree. Every colour can be read on added and removed lines (`code_can_be_read_on_added_and_removed_lines`).
- Long lines in a change go on below. Scrolled sideways, a part of a risky change could be approved unseen (R12).

## How to add something

| To add | Do this |
|---|---|
| A request, and with it an AI tool | A type in `api`, one line `registry.on::<…>` in its feature |
| A kind of document | One entry in `Kind` and `Fields`; follow the compiler |
| A page | One module in `window/src/features`, one line in `PAGES` |
| A theme | One theme file |
| Another tracker (Jira) or git server (Bitbucket) | A module beside `opencode` that fills requests; issues already have a key |
| **The map (L1)** | `api`: requests for folders, files and symbols. `git`: read them from a commit, kept in the cache by blob id. `window`: one page. Issues, pages and changes already point at code (`[[ui:src/login.ts]]`, `link` table), so it can show them without a change to the data |

## Not proven

- **Nothing was run inside WSL**, and nothing with a real model or account. The first test on the laptop: start, sleep, wake, close, and no process is left over.
- The clock inside WSL after the laptop slept. The day of the daily note comes from there.
- A chat that is months long.
- Pasting a real picture from the clipboard. The code for it is tested, the clipboard was not touched.
- The two limits of D9 were chosen on the same data they were measured on.
- Power loss. Killed programs were tested, a power cut was not. SQLite is set to its safest mode for it (`synchronous = full`).

## Records

- `design/foundation-council.md`: the design council on these decisions: every idea, every independent test, and what was taken over. Its last seat did not run, so the conclusion is by the main session.
- `design/opencode-facts.md`, `design/opencode-live-test.md`: what opencode 2.6.4 does, read and tried.
- `design/where-did-it-land.md`, `design/evidence/`: the measurements for D9.
