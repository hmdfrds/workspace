# Design council: the foundation

2026-12-23 and 24. The question: what are the workspace's processes, parts, contract, storage and extension points, so that everything can be built now and the map, Jira, Bitbucket and plugins later, without a rewrite?

Six proposers (three on established practice, three from scratch), two checkers, two independent testers and two debaters, on this PC with the real opencode 2.6.4 and a stand-in model. **The run stopped before its last step:** the seat that writes the conclusion hit the usage limit, and so did the critic after it. The conclusion below was written by the main session from the saved results. It is not an independent view.

## Conclusion

**Both sides arrived at the same design without seeing each other:** a window that only draws, one program beside the repositories, one SQLite file where they meet, and a history that only grows. That is what was built (`docs/ARCHITECTURE.md`, D1 to D13).

What the council found wrong or missing, and what became of it:

| Finding | Now |
|---|---|
| `REPLACE` got around the protection of the history | Fixed in `store/src/schema.sql`, with a test |
| An AI could write a note under another kind | Fixed there, with a test |
| Programs that open a new file at once can fail (175 of 2,400) | A lock around opening (`store/src/file.rs`), with a test |
| A frozen program looks like a quiet one | A sign of life every 10 s (`window/src/backend.rs`), tried by freezing it |
| After a lost connection, an answer that was cut off stayed "being written" | Read again from the oldest open message (`backend/src/opencode/follow.rs`), with a test |
| The lead AI had tools it must not have | An exact list, compared by a test |
| Deleting or overwriting a shared branch passed the push check | Stopped, with a test |
| A push that could not be judged passed | Stopped, with a test (2026-12-24) |
| Cargo alone does not keep files and programs out of the window | A lint (`window/clippy.toml`) |
| 14 full backups are too many, as each has the whole history | 7 |

Decided differently from the council:

- **git's own setting for hooks (2.54) instead of ours.** Not taken: the laptop's git version is not known, and it would change Firda's git settings. The present way was tested with the real opencode, also after the chat was used in a terminal.
- **A stop by size of a change.** Not taken: Firda asked to be stopped on risky ones, and how large is risky is Firda's to say. It is one more rule in `git/src/risk.rs`.
- **An SQLite authorizer on the AI's connection, and a notice for approvals made outside the window.** Not taken. Both help only against a program that means to cheat, and that can also open the file by itself. Branch protection on the server is the lock.
- **Three parts instead of six.** Not taken: the borders `api`, `store` and `git` are what the compiler checks.

What only the laptop can decide: whether the pipe through `wsl.exe` survives sleep, and how fast the first start is. If it does not, the second candidate is the data on the Windows side ("Hybrid C" below). The contract and the file stay the same in both.

## Every idea

In the proposers' own words, in the order they came.

### Idea 1: One headless program beside the repos, SQLite as the meeting point, no service of our own

A thin window on Windows starts one program, `workspace serve`, where the repos are (through wsl.exe on the laptop, directly on an all-Windows PC) and talks to it over that child's stdin and stdout. opencode starts the same program as `workspace mcp`, its documented local tool server. The command line is `workspace call`. All three use the same request types and the same single write function on one SQLite file. There is no port, token, daemon or discovery of our own. I built and ran it against the real opencode 2.6.4.

**Risks it names:** - NOT ENFORCEABLE: the AI has a shell on Firda's account. It can edit the database file, start `workspace serve` and speak as the window, or read opencode's password from its registration file (packages/client/src/service.ts:61 "Private service password") and answer its own permission request. My test script answered one with only that password. The guards stop mistakes, not intent. The real stop for pushes is branch protection on the git server. - An old tool process can outlive an app update. …

### Idea 2: One resident server that alone owns the database (fallback)

The same crates, contract, tables and rights as P1, but one long-lived `workspace` server in WSL is the only program that opens the database. The window connects to it, and opencode reaches it as a remote MCP server on localhost. Choose it only if a measurement shows that several short-lived programs on one file are not good enough, most likely when the map needs a large index kept in memory.

**Risks it names:** - The AI's tools disappear when the server is down, also in the terminal. - Start order matters, because of the retry limit above. - An update must restart a server that others are using. - The token sits in a file the AI can read, so it adds no real protection against the AI.

### Idea 3: One process that dials out

The app is one Windows process holding the window, the data and the AI's tools. It opens every connection itself, to the one shared opencode service, and runs git inside WSL through wsl.exe. We write no server, no wire protocol and no WSL program. The all-Windows layout is the same program with git run directly. This is the layout opencode's own desktop app ships, changed only so the terminal and the app share one server.

**Risks it names:** - The tool route and most chat routes are marked experimental. Contained by the pin, the one crate and the contract suite, not removed. - Company policy or a VPN could block Windows-to-WSL localhost, and the layout then fails. A fallback is to carry the same bytes over the held wsl.exe child; that is not built. - WHAT CANNOT BE ENFORCED: any AI with a shell runs as Firda's user. It can answer permission prompts, open the data file under /mnt/c, or start the app's command line. The app can refuse …

### Idea 4: Whole-document revisions, with the rules inside the file

Everything the app keeps (issue, wiki page, note, decision, approval, tag) is an item. Every save adds one full copy of the item to an append-only table, with who, when, which command and which revision it was based on. History, undo, edit conflicts, live refresh and backup all come from that table. Rights and append-only are SQLite triggers, so they hold for every command written later. It works under any process layout.

**Risks it names:** - Raw SQL by an AI with a shell can forge new rows. The app can protect the past, not prove the author of a new row. A real approval therefore belongs on the git server. - Schema changes to the two history tables themselves would be costly, so they must stay this small. - Large pictures would swell the file if stored inside it; hence files by hash. - A bug in one trigger affects every feature at once.

### Idea 5: Two programs, one file, one pipe (recommended)

A window program that knows nothing but its own drawing, and one console program (`tool`) that does everything else and lives where git and opencode live. The data is one SQLite file next to `tool`. The window starts `tool pipe` and exchanges JSON lines with it; opencode starts `tool mcp`; a later command line is `tool <command>`. All use the same calls. No server, port, password or start order of our own. `tool` running on Windows or inside WSL differs only in the command the window starts.

**Risks it names:** - A pipe through wsl.exe may hang instead of ending after sleep or a WSL restart. Then the window shows old data. Test first; add a ping only if needed. - opencode changes its API: contained in one module, but the chat panel would be down until fixed. Pin the version and test before each upgrade. - The standing note is rewritten only while the window is open. In the terminal alone it can be out of date; the AI can still search. - Generic documents with free fields can become untidy. The `KINDS` …

### Idea 6: Data on Windows, opencode starts the Windows program (fallback candidate)

The same three crates, calls and file, but `tool` is only ever a Windows program and the file sits on the Windows disk. opencode in WSL starts `/mnt/c/.../tool.exe mcp` through WSL's ability to run Windows programs. Git runs as `wsl.exe --exec git ...`. If the laptop blocks that, the app hosts the same tools over a connection it opens to opencode. No Linux build at all.

**Risks it names:** - The stale interop link: the AI's tools vanish mid-day while the chat still works. A reported workaround is pointing WSL_INTEROP at /run/WSL/1_interop, which the MCP `environment` setting could do. Not tested. - Company policy may switch interop off. - The map would read every file through a wsl.exe pipe whose speed is not known.

### Idea 7: The workspace is one more git repository

Issues, wiki pages, daily notes and the AI's memory are Markdown files in a git repository the app owns. The AI works on them with the file tools it already has. A small host program commits every change under the right author, puts back what is not allowed, and keeps a search index that can be deleted. History, undo, merge, authorship and backup come from git, which the app must read anyway for code changes.

**Risks it names:** - CANNOT BE ENFORCED: an AI shell running as the same user can edit the host's own marker files or start the host and send requests itself. The restore covers mistakes and ordinary tool use, not a determined attempt. The window should keep its own copy of the last commit id on the Windows side to notice tampering; that copy was not built. - While the app is closed nothing is restored or committed. The next start does it, but steps in between become one change and the daily note may be wrong …

### Idea 8: Outbox: approval is a place, not a prompt

One git setting sends every push to a local holding repository, the outbox, instead of the real server. The host sends small changes on by itself. Risky ones wait until Firda approves, and approving means pushing that exact commit. Nothing has to recognise push commands, and there is no 'approved' flag to forge.

**Risks it names:** - It is a guard rail while the AI's user account can push to the server. Bypasses are quoted above. Only server branch protection, or credentials the AI cannot reach, makes it a lock. - The host accepts 'approve' from whoever starts it, so an AI shell could in principle call it. The same hardening applies. - Firda's own pushes from a terminal using the same git config also go to the outbox. Firda has to agree to that or use a separate config. - Tools that expect the server's reply to a push, such …

### Idea 9: One data program beside the repositories, one SQLite file, a thin window (recommended)

The window (Windows) knows only the contract. One small program, `workspace-backend`, runs where the repositories are: in WSL on the laptop, on Windows here. It has separate doors to the same rules: `serve` (the window's pipe, Firda's rights), `mcp` (started by opencode, the AI's rights) and `may-push` (called by git before a push). There is no service, no port and no password of ours. The SQLite file is where the doors meet.

**Risks it names:** - The wsl.exe pipe may stall or die after sleep. The window keeps unsaved text and starts the program again, but only the native case was tested. - The file lives inside the distro's virtual disk: `wsl --unregister` deletes it. Only the daily copy on the Windows side survives, so up to one day of work can be lost. A copy every hour with changes would reduce that. - opencode moves fast: 2.6.5, 2.6.6 and 2.6.7 were released from 19 to 22 December, after the version tested here. - After an update, …

### Idea 10: The window program owns the data on Windows; WSL runs only a helper for git

The same contract, store and AI door, but the file lives on Windows and the window program opens it directly. Fewer moving parts for notes, issues and wiki, which then work without WSL. The price is that the AI, which lives in WSL, must reach across to Windows for every tool call.

**Risks it names:** - If company settings block starting Windows programs from WSL, the AI has no tools while the window is closed, and R8 and R9 fail. - Localhost forwarding may drop after sleep. - A slow store call on the wrong thread freezes the window. In proposal 1 it cannot. - The AI in WSL can still reach the file through /mnt/c, so the daily note is no better protected.

### Idea 11: One data file, one library, no daemon: the window talks to its own child process over a pipe

Two programs. `tavern-window` (gpui-fast, on Windows) starts `tavern serve` as a child and speaks JSON lines over its stdin and stdout. The launch command is the only difference between the layouts: `tavern.exe serve`, or `wsl.exe -d <distro> --exec tavern serve`. `tavern` is one program with several entries: `serve` (window), `mcp` (started by opencode), `gate` (started by git before a push), later `issue`, `wiki` and so on for a command line. All of them link the same `core` crate and open the same SQLite file, on the same side as the repos. Nothing runs when nobody is connected.

**Risks it names:** - Several programs share one file, so a long write in one makes the others wait. Rule: no write transaction does anything slow; reading git or opencode happens before it. opencode shows what happens otherwise: #73011 (2026-12-18, open), turns aborted after a fixed 5 s wait. - After an upgrade, an old `tavern mcp` started by opencode may still run. It refuses every write to a newer file, so the AI's tools stop until opencode reconnects. The window must say so. - The instruction entry and most …

### Idea 12: One owner service that outlives the window (the VS Code and Zed shape), kept as the fallback

The same crates, contract and data as proposal 1, but only one long-running `tavern` service opens the file. The window, `tavern mcp`, `tavern gate` and the command line are thin clients of its local socket. The first client starts it; it stops after a while without clients.

**Risks it names:** - The AI's tools depend on the service being up; a start race or a stale lock leaves the AI without tools. - State kept in the service's memory drifts from the file, and later features start to depend on it. - A fallback 'if the service is not there, open the file directly' would bring back two code paths, where beads fixed many daemon-only bugs. It must not be added.

## The independent tests

Each claim was tested by somebody who did not see the proposer's proof. `Holds`: as claimed. `Narrowed`: true for less than was claimed. `Refuted`: wrong. `Open`: needs the laptop or WSL.

| Result | Claim |
|---|---|
| **Refuted** | Running the test rig in an isolated home leaves the user's system unchanged. |
| **Refuted** | The store refuses the AI on the daily note through every normal route, and refuses changes to history. |
| **Refuted** | The window crate can be kept free of storage and network code by Cargo alone. |
| **Refuted** | The database refuses UPDATE and DELETE on history, so the rules hold for every command written later. |
| **Refuted** | In opencode 2.6.4 a main agent set up by config alone can write an issue, cannot edit the daily note, cannot edit code, and has no shell tool. |
| **Refuted** | With the final save order, no outside line was lost in two stress runs on fresh repositories. |
| **Refuted** | One git setting sends every push to a local holding repository. |
| **Refuted** | Database triggers refuse deletes and refuse changes to history (mechanism). |
| **Refuted** | Git's own hook, set through the environment of the opencode process, stops AI pushes made with git -C, bash -c and a script file until Firda approves that exact commit, and leaves Firda's own terminal alone. |
| **Refuted** | History cannot be edited by a normal statement. |
| **Refuted** | The AI's connections cannot write the daily note or change the history, even if our own handler has a bug. |
| Narrowed | On native Windows it meets process split, data with opencode stopped, AI tools with refusals, history, undo, search, backup, live chat follow and login-free testing. It does not stop an AI shell acting as Firda. It needs PRAGMA recursive_triggers=ON, a rights rule that checks the stored kind, and a re-read of unfinished chat … |
| Narrowed | AI changes on lines far from Firda's are merged; same line keeps Firda's. Adjacent-line edits, two appends, and CRLF against LF also conflict, so 'Firda'"'"'s wins' drops the AI's non-overlapping change from the page (still in history). Field rules are unspecified. |
| Narrowed | Tool calls made through opencode carry the calling session id. Changes made from a shell carry no trustworthy label. |
| Narrowed | 13 of 19 forms were stopped. Got through: subcommand built by python or a variable, script files whose name lacks 'push', a preconfigured git alias, and pu''sh. `sh push.sh` was stopped only because of its name. |
| Narrowed | Self-approval is possible. The app can notice it only if it is connected when the reply happens; afterwards there is no record of who approved, or that anyone did. |
| Narrowed | True on native Windows up to about 18k files; not measured inside WSL. |
| Narrowed | Write, edit, undo and title/body search need no code; extra fields are not searched unless indexed generically, and the proposal's own KINDS entry and any Firda-only trigger rule are still code. |
| Narrowed | True for WAL mode. Rollback mode may be shared over a network filesystem with limits and is advised against. |
| Narrowed | Data works with opencode stopped and we add no server of our own; the chat link still needs opencode's port and password. |
| Narrowed | An idle folder is unloaded after 60 minutes by default and the stdio tool program is restarted on next use. Whether that hits a stale WSL link was not tested. |
| Narrowed | Works on gpui-fast 0.1.13. 0.1.24 does not compile on stable 1.100.1, the pinned and newest installed toolchain. |
| Narrowed | New messages are recovered; changes to an already-seen message (a tool that finished) are not, unless the app re-reads from the oldest unfinished message. |
| Narrowed | True only if the trigger also checks the stored kind of the item and the caller rolls the transaction back. |
| Narrowed | History, undo, backup and title/body search come free; fields are not searched unless indexed. |
| Narrowed | Plain writes, deletes, commits and amends are put back. Index flags, ignore rules and a lost or moved 'last commit' marker defeat it unless the host hashes files and keeps the marker outside the AI's reach (impossible to fully secure under one account). |
| Narrowed | Merge and line authorship work; undo is automatic only when Firda's later change is not next to the AI's lines. |
| Narrowed | Authorship and working without the app hold, but the daily-note guard is off while the host is closed, and line safety also depends on a check-then-write that can lose lines. |
| Narrowed | Every `git push` form that uses the same address string went to the outbox; `git send-pack` reached the server. |
| Narrowed | Pushing the viewed sha lands only that commit and its ancestors. The lease must be the server commit the review was made against, the host must record what it received, and a size rule can be passed in pieces. |
| Narrowed | Much better than a deny rule and better than ask on the common forms, but not zero. |
| Narrowed | On Windows native it meets: one file behind two doors, cross-process updates in about 0.2 s, no loss under kill or concurrent writes, backup during writes, per-session attribution, config-file tools, a gpui entity following with no SQLite, fast at 10,000 items. It does not by itself give a push stop or a lock on the daily note. … |
| Narrowed | The guards stop another program's row writes. They do not stop schema statements or file deletion made by mistake, and do not stop forgery. |
| Narrowed | Live following works and no stored message is lost. After a kill the app must itself mark interrupted work: a helper's tool stays 'running' and partial reply text is gone. |
| Narrowed | A native child exits on closed input. That killing wsl.exe leaves the Linux process is unproven here. |
| Narrowed | Unhandled first opens fail. A cross-process lock is one fix; retrying the journal_mode pragma is enough. |
| Narrowed | Create and edit are refused by a storage guard; tag is not covered by it and needs its own rule and test. |
| Narrowed | It recovers what the server stored, provided the reread includes every message that was still unfinished, not only newer ids. Text streamed before a server kill is not recovered. |
| Narrowed | In repos that do not set core.hooksPath, git push, -C, bash -c, script and worktree pushes are stopped. In a repo that sets it (husky does) the gate never runs, and the repo's .git/hooks stop running unless chained. |
| Narrowed | Hardly felt at a few AI writes per second (p50 unchanged, rare stalls near 1 s). With any continuous writer the window waits seconds and can fail. |
| Narrowed | Shared only if the tool server speaks MCP 2026-07-28 (the Rust SDK 3.17 does). A hand-written initialize-only server gets one process per folder. |
| Narrowed | 0.34 ms holds only with NORMAL; with FULL it is about 2.5 ms. Selective search is about 1 ms; broad search 36-40 ms. Size is still no concern. |
| Narrowed | A tool list derived from one enum picks up a new variant, and an additive migration keeps version 1 data; the line counts are unverified. |
| Narrowed | git cherry finds only ports whose patch applied unchanged. |
| Narrowed | Holds only when prompts keep arriving during the outage (7 attempts, last at +47 min, then none). An idle opencode does not retry on a timer and connects at the first prompt after the server is up. |
| Open | The day starts at 06:30. |
| Open | Only the start command differs between layouts, as far as this PC can show. |
| Open | Breaking test: with tool in WSL, after sleep, wsl --shutdown, VPN change and 8 h idle the window shows an AI change within 5 s. |
| Open | Each separate wsl.exe start costs roughly 0.1 to 0.2 s, so git must be batched. |
| Open | Links must be opened from Windows to work with default WSL networking. |
| Open | Starting a Windows program from WSL as the tool child is a weaker base than dialling out. |
| Open | The data file must not be opened from both Windows and WSL. |
| Open | The same pipe design will work through wsl.exe on the laptop. |
| Open | The AI's door cannot run inside WSL and open the file on the Windows side. |
| Open | Form A (opencode in WSL starts the Windows program by its /mnt/c path) works on the work laptop. |
| Open | Beats proposal 1 on start time with WSL cold and safety of the file against losing the distro. |
| Open | One data file must never be opened from Windows and WSL at the same time. |
| Open | The pipe is the safer crossing than localhost forwarding. |
| Open | The note's day should be calculated on Windows, not in WSL. |
| Open | Moving from P1 to P2 would leave api, core and window unchanged. |
| Holds | Four processes writing the same document at once lose nothing, with every write flushed to disk. |
| Holds | Killing the writer in the middle of writing loses no acknowledged write. |
| Holds | The same refusal reaches the model through the real opencode 2.6.4. |
| Holds | The store is fast enough for years of use. |
| Holds | A real gpui-fast window fed only by the pipe shows another process's write within about 0.17 s, with opencode stopped. |
| Holds | The window sends a prompt, draws the reply, draws another client's turn in the same chat, and recovers when `tool` is killed. |
| Holds | It is light at rest. |
| Holds | A standing note in the endless chat survives compaction. |
| Holds | opencode's replay log cannot be used to follow the chat in 2.6.4; reload plus live events can. |
| Holds | Starting a Windows program from WSL with piped input and output is a documented, shipped pattern. |
| Holds | That pattern is reported to fail for programs that outlive the terminal that started them. |
| Holds | The fallback works on Windows: the same tool program can serve opencode over a connection the app opens. |
| Holds | Running each opencode call through its own command line is a poor bridge; use it only to find the server. |
| Holds | On Windows with opencode 2.6.4, tools hosted by our Rust process over a WebSocket it opened reach the model, run, write to SQLite and return their result to the chat. |
| Holds | The app can tell the main AI from a helper without trusting what the AI says, for tool calls made through opencode. |
| Holds | Two clients on one opencode server see the same turn live; two servers on the same database do not. |
| Holds | The 'durable session log' route cannot be used to catch up in the normal 2.6.4 server. |
| Holds | The app can give the endless chat a short, current brief without a plugin, and it is added to the conversation instead of rewriting earlier text. |
| Holds | Tools hosted by the app are visible only to sessions in the attached folder, so the app must attach once per folder in use. |
| Holds | An opencode permission prompt is a guard rail: an AI shell can answer it when the server password is in its environment. |
| Holds | The same tools also work as a standard stdio MCP child with no window running. |
| Holds | Breaking test: quit while a helper works; nothing is reported saved when it was not; tools return on the next prompt after restart. |
| Holds | A save based on an old revision is refused, and undo never overwrites a later edit. |
| Holds | It is fast enough at 10,000 items of about 3 KB with 50,001 revisions on this PC. |
| Holds | Three writer processes and one reader can share the file on Windows without losing or reordering a change. |
| Holds | The daily backup adds only new rows and detects edits to rows already backed up. |
| Holds | A new row written with raw SQL that claims to be Firda is NOT detected. |
| Holds | All derived tables can be rebuilt from history alone. |
| Holds | One link table serves tags and map pins at 10,000 items with 6 links each. |
| Holds | When both rewrite the same line, nothing is written and a conflict is returned. |
| Holds | The AI's edit tool refuses text that is no longer in the file, but its write tool overwrites from an old read. The host detects that Firda's line was removed. |
| Holds | A change to memory.md reaches the running chat by itself and is still there after compaction. |
| Holds | The main agent can start a helper that uses the shell and files an issue, its result returns to the main chat, and the app can list the helper from sessions. |
| Holds | After a dropped connection the chat can be caught up from the message list. |
| Holds | The route /api/experimental/session/:id/log looks like a replay log but replays nothing on the installed server. |
| Holds | 5,000 documents (7.2 MB) and 20,003 commits stay usable on Windows. |
| Holds | The host is small and stdio is fast enough, on Windows. |
| Holds | An opencode rule that denies 'git push *' stops only some ways of pushing. |
| Holds | The outbox can be bypassed on purpose while the AI can reach push credentials. |
| Holds | After a push into the outbox the AI's local origin/main claims the change has landed until the next fetch. |
| Holds | Tying approval to exact commits is established practice. |
| Holds | opencode 2.6.4 starts the data program as an MCP server from its config file; the store records different session ids for main chat and helper. |
| Holds | The AI cannot change the daily note through its tools, including the generic edit command. |
| Holds | An AI change reaches the data program's output pipe within about 0.2 s, and waiting costs no measurable processor time. |
| Holds | The data program is fast enough over a pipe with 5,000 pages and 10,000 saved revisions of about 2 KB. |
| Holds | No answered change was lost and no change was doubled when the data process was killed 20 times during writes and unanswered commands were sent again. |
| Holds | Four connections editing one page 200 times lost no edit and left no gap in the revisions. |
| Holds | A gpui-fast entity follows its own change, a change by the AI's door in another program, and the loss of the data process, while its crate has no SQLite dependency. |
| Holds | gpui-fast 0.1.24 does not compile with Rust 1.96.0, this PC's default, and compiles with 1.100.1. |
| Holds | opencode's session log route cannot be used to catch up in the installed 2.6.4. |
| Holds | A brief can be put into the main chat without a plugin, and the model receives it. |
| Holds | After the AI's door dies, opencode starts it again by itself, and no door is left when opencode is killed. |
| Holds | A new command does not compile until its right is decided. |
| Holds | A backup taken while another connection writes is complete and passes SQLite's check, and is fast at this size. |
| Holds | Keeping every saved revision costs roughly 0.5 GB a year at 300 saves a day of 2 KB pages. |
| Holds | Beats current: config-file tools are back after a server restart without the app, exist with the window closed, and the caller's session is known. |
| Holds | A gpui-fast entity can hold the store in its own program and still see a change made by the AI's door in another program. |
| Holds | Form B (window hosts tools over the client MCP socket) works with opencode 2.6.4 only while the window is open. |
| Holds | Reaching opencode from Windows through localhost is documented, but VS Code moved away from such a connection for its own server. |
| Holds | A daemon between AI agents and an issue store was built and then removed by the closest shipped product. |
| Holds | On Windows, four processes writing the same item while the window's child reads lose nothing. |
| Holds | Killing a writer left no item that disagrees with its history. |
| Holds | The window's side of the pipe hears of another process's write within about 0.1 s, and this waiting costs almost nothing. |
| Holds | The pipe client works inside gpui-fast 0.1.24, and the window does not need SQLite. |
| Holds | The Linux program can be built on this PC without WSL. |
| Holds | opencode 2.6.4 starts our MCP program, offers the generated tools without the approval decision, and an AI's issue reaches the window's child process. |
| Holds | A tool call from the main chat carries the chat id, which would tell main AI and helper apart. |
| Holds | opencode's durable session log cannot be used to catch up in the shipped build. |
| Holds | A memory entry attached to the chat survives opencode's summary. |
| Holds | opencode's permission question is not proof that Firda approved. |
| Holds | Search and backup are fast enough at 10,000 items. |
| Holds | A new command cannot be added without deciding who may use it. |
| Holds | This is the established shape for editors that work in WSL. |
| Holds | Finding, checking and replacing such a service is where shipped teams had failures. |
| Holds | opencode 2.6.4, empty home and scripted model, starts our Rust tool program; a tool call is stored with the calling session's id; a child's write carries the child's id. |
| Holds | When the tool process was killed by force, opencode started it again and a later write arrived. |
| Holds | A second client in the same session (opencode run --session) got its reply, and the adapter saw that text live. |
| Holds | A brief attached through the session instruction entry reached the model without a plugin and was still in the prompt after a compaction. |
| Holds | opencode's durable session log returns no past events in the 2.6.4 release program. |
| Holds | After the opencode server was killed and restarted, the adapter reconnected, reloaded the messages and the next write worked; a permission request waiting at the kill was gone. |
| Holds | `git push origin main` from the model waited as a permission request that the adapter showed and the pending list returned. |
| Holds | An agent with edit, shell and execute denied is not offered those tools but is offered subagent and our issue tool; the owner-only note tool is offered to neither agent. |
| Holds | This is a guard, not a lock: a program with a shell on the same account can still change the note. |
| Holds | Four programs editing the same issue at the same time lost no edit, and a backup taken meanwhile was complete and valid. |
| Holds | Noticing other programs' writes by asking SQLite is cheap and quick enough. |
| Holds | Beats proposal 2: fewer states, and tools that do not depend on the window or on a start order. |
| Holds | opencode itself runs one shared server that owns the state. |

## The combined designs after the debate

### Hybrid A (recommended foundation): one headless program, one file, everything but history derived

PROCESSES. The window (Windows, gpui-fast) starts `workspace serve` beside the repositories and exchanges JSON lines: `workspace.exe serve`, or `wsl.exe -d <distro> --cd ~ --exec <absolute path> serve`. opencode starts `workspace mcp` from its config file (local, `pool: true`, fixed cwd, Rust SDK). git calls `workspace gate` (Hybrid B). No daemon and no port of ours. The pipe carries a heartbeat from day one, as Zed does. After a loss the window asks for changes after its last number.

CRATES (3).
- `contract`: requests, documents, the rights function. No I/O.
- `workspace`: modules store, git, opencode, mcp, serve, gate, jobs. Only `opencode` knows its routes. The map later becomes a module `codemap`; split it into a crate only when build time or a second user asks for it.
- `window`: depends on contract only. Cargo keeps the store out of it, not std::fs or std::process, so a clippy disallowed-methods rule covers those with one allowed place that starts the child.

CONTRACT. One command enum, one query enum, one notice, 'changed up to number N'. The rights match has one arm per command and no wildcard. The actor comes from the door: serve = Firda; mcp = AI, labelled main or helper by opencode's session id (a label, never an authorization); command line = AI. `serve` refuses to start when OPENCODE_TERMINAL=1 is in its environment, which stops an AI shell from using the Firda door by accident.

STORAGE.
- `change` (number, command id, time, actor, session) and `revision` (item, base, full document) are the truth.
- `item`, `link` and full-text search are derived and rebuilt on a format change, after a backup.
- Tags, item links and code places are rows in `link` (`tag:`, `issue:`, `code:<repo>/<path>#<symbol>`).
- Every connection sets `recursive_triggers=ON`, `synchronous=FULL` and BEGIN IMMEDIATE. First open and migrations run under a lock file.
- Guards check the stored kind as well as the new kind, the actor written in the history row, and tag rows on a protected item.
- Firda's save merges three ways on Firda's draft. If lines overlap or touch, both versions are shown; the AI's text is never dropped silently.
- Backup: checked `VACUUM INTO` daily to the Windows disk. Keep 3 full copies instead of 14, because each copy already contains every earlier version.
- `cache.db` holds chat text, git facts and later the map. It is disposable.

CHAT. Subscribe, then re-read from the OLDEST UNFINISHED message, not from the last id, then go live. After a server kill mark unfinished replies and tools as interrupted. A prompt with no answer after a pipe loss is looked up in the message list before it is sent again.

MEMORY. Search and read tools over the app's data, plus one short instruction entry on the chat, rewritten only when its text changes.

EXTENSION POINTS (3). A command, query or kind in `contract`; a source that fills `cache.db`; a page in the window's list. The map uses the last two and joins on links that start with `code:`. An outside plugin is one more MCP caller.

MAIN AGENT. An allow list with no edit, shell or execute, and with opencode's own session, worktree and automation tools reviewed one by one.

**Why:** Both camps arrived at this layout separately, and it is the VS Code/Zed split without the long-running server that those editors need for reconnecting. Each addition answers a failure someone measured: resend after a kill, first-open race, REPLACE hole, unfinished messages, silent pipe. It drops the second and third data shapes, the extra crates and most of the backup volume.

### Hybrid B: push gate that judges only AI pushes, by result and by risk

Git's config holds `hook.workspace.event=pre-push` and `hook.workspace.command=workspace gate`. The gate reads the commit and target branch that git passes it. No OPENCODE_TERMINAL marker: the push is Firda's; log it and let it through. With the marker: a pure function risk(branch, paths, size) decides. Small goes through. Risky stops, creates an approval item with the reason, and passes only for that exact commit and branch once Firda approves in the window. Size is counted against what the server has, over all unapproved AI pushes to that branch, because five small pushes passed a size rule in the test.

NOTICE. The gate logs every push it sees. The app compares git's own 'update by push' entries with that log and shows any push without an entry as 'pushed without the gate'.

HELPERS. opencode deny rules on `*--no-verify*` and `*send-pack*` are a second guard against habit.

REAL LOCK. Branch protection on the git server for main and the release branches. The app states whether it is on.

FALLBACK. If the laptop's git is older than 2.54, install a newer git in WSL or add one line to each repository's existing pre-push hook. The outbox is not built. It stays the next step if the notice shows that AI pushes really do skip the hook.

**Why:** It meets R12 as written ('stop me on risky ones', small ones go through), leaves Firda's own pushes alone, survives the case that broke est1's gate, and needs no second repository per project. It also closes the husky gap that narrowed the global core.hooksPath form.

### Hybrid C (measured alternative, not to be built now): Hybrid A's contract with the data in the Windows window

Same contract, store and file format, but the window process owns the file on the Windows disk, reaches opencode over localhost and hosts the AI's tools over opencode's client MCP socket. In the WSL layout only a git helper runs in WSL. It is kept as the second candidate so one laptop measurement can decide.

DECISION RULE. Take it only if, on the laptop, the wsl.exe pipe fails after sleep even with the heartbeat, or a cold start to an editable daily note takes over 5 s (est1's proposed line, not Firda's), AND Firda accepts that the AI has no workspace tools in the terminal while the app is not running.

**Why:** It is the closest to what opencode's own desktop app ships, notes open without WSL, and the data does not sit inside the distro's disk. It loses today because tools that exist only while the app runs weaken R8 and R13, which are requirements, while its gains are unmeasured.

### One program beside the repositories, one history table that is the only truth (recommended foundation)

PROCESSES. The window on Windows starts `backend serve` where the repositories are and speaks JSON lines with it; only the start command differs between layouts. opencode starts `backend mcp` from its configuration. A command line is a third door with the AI's rights. No service or port of our own.

SIGN OF LIFE. The window sends a ping every few seconds. Connection states [owner: window]: Starting, Live, Not answering, Ended, Starting. 'Not answering' only changes what the screen says and keeps drafts. The program is replaced only when it has ended or stayed silent for a long time, never after one missed answer.

CONTRACT. One enum of commands and queries, one signal 'changed after number N'. Every write carries a command id chosen by the sender and, for edits, the version it started from. The door decides who is asking.

STORAGE. One table `rev`: number, command id, document, kind, version, who, session, whole document including tags and links. Current state, links and search are filled only by a trigger on that table. Two guards:
- A BEFORE INSERT trigger refuses an existing number, command id or version, a stale version, a wrong author, and any AI write where the new OR the stored kind belongs to Firda.
- On AI connections the SQLite authorizer allows inserts into `rev` only. Derived tables can be written only from inside the trigger.

BACKUP. `VACUUM INTO` once a day, checked, then compared with the previous copy. If no old row is missing or changed, a few copies are enough; if one is, keep both and tell Firda.

FORGERY. The window keeps the ids of the commands it sent. A daily page, approval or setting signed as Firda with an unknown id is shown as 'not made in this window'. This detects, it does not prevent.

CHAT. Subscribe, then reread from the oldest message that was unfinished, then live. After a server restart, tools still marked running in a session that is not active are shown as interrupted.

MAP. A module in `backend` that fills cache.db, one query for the visible children, one page. Issues and pages already hold the links to draw on it.

FIT WITH THE PROJECT. The main session has already begun this shape in `crates/`: request ids, first-open lock, one writer thread, a guard against REPLACE. Three gaps found by reading it:
- crates/store/src/schema.sql, `revision_belongs_to_the_owner`, checks only NEW.kind. The app derives the kind from the id, so this matters only for a handler bug or raw SQL.
- My search of crates/window/src/backend.rs found no ping, and its state table has no 'not answering' state.
- crates/store/src/backup.rs keeps 14 full copies.

FALLBACKS, decided by measurement on the laptop: if several programs waiting for the file is felt, est2 P2 (one owner service); if the wsl.exe pipe does not survive sleep, only the transport changes.

**Why:** Both camps arrived at nearly the same layout, and the independent tests confirmed its parts on Windows. What failed in both camps was the guard around the history, and that is now repaired and demonstrated. It adds no process, crate or service to est1 P1: one trigger, one authorizer rule, one ping and one comparison.

### Push stop: judged at the push, only for the AI, approved for one commit on one starting point

One hook script, the program's `guard` door. If OPENCODE_TERMINAL is not 1 it lets the push pass, so Firda's terminal is untouched. Otherwise it judges every branch in the push:
- Goes to main or a release branch, deletes a branch, rewrites a branch, touches build or migration files, or is over the size limit: it waits for Firda.
- Size and files are counted from where the branch left main, not from the last push, so a large change cannot pass in small pieces.
- An approval is the triple (branch, server commit it was read against, new commit). A newer commit, or a teammate's push in between, needs a new approval.

TWO WAYS TO INSTALL IT, decided by the git version inside the laptop's WSL:
- A: git 2.54 or newer: `hook.workspace.event/command` in the global git configuration. It runs beside the repository's own hooks, so no pass-through files are needed. It changes Firda's global git configuration, so Firda must agree.
- B: what the project's plugin does now (crates/backend/src/opencode/plugin.js, `ctx.shell.hook("create.before")` setting core.hooksPath per command). It works with older git and leaves Firda's configuration alone, but needs 14 pass-through files and depends on opencode's plugin API.
The judging part is the same for both.

GAPS IN THE PROJECT'S CURRENT GUARD, found by reading: crates/backend/src/doors/guard.rs skips a branch deletion (`if is_none(local) { continue; }`). `unread` in crates/backend/src/features/repos.rs judges only what is new since the last push (`known.clone_into(&mut change.base)`), so pieces are judged one by one. It also lets everything pass when no main branch is found (`return Ok(Vec::new())`).

HONEST LIMIT. This stops mistakes and ordinary use. An AI that sets out to pass it can. Branch protection on the git server is the only lock.

**Why:** It is the only version in either camp that meets all of R12's words, 'risky ones stop, small ones go through', without stopping Firda herself. By source it also survives the environment replacement that broke est1's gate. It needs no extra repository per repository and keeps origin/main truthful, unlike our outbox.
