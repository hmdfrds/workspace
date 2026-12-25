# Requirements

What the workspace must do, who asked for it, and where the words come from. Quotes are Firda's own, 2026-12-22 to 2026-12-24.
"Proposed" means nobody asked for it: it may be thrown out. Change a requirement here first, then in the code.

## The job

Firda leads, the AI does the work. Firda barely reads code and does not read long text, but must stay in charge: "understand and manage it rather than blindly". The app is where Firda sees what is going on, decides, and keeps what was learned.

## Who it is for, and how good it has to be

Firda's words: "i want a software that all human will use, not quick slop just done to show progress" (2026-12-24), and in the first message: "in future i want to opensource this so other can use" (2026-12-22).

This was missing here until 2026-12-24, so everything below was designed for one person on one computer. **Nothing below is confirmed against it yet**, and neither is `ARCHITECTURE.md`. Known to contradict it: Firda's name is in 40 of 97 code files and in messages the program shows; opencode is named in 31 files, although D7 allows it in one place; only Windows was ever tried; there is no licence, version history or automatic test run.

## Built now

| Id | Requirement | Source |
|---|---|---|
| R1 | **Issues.** A simple board, private to Firda. Details in Markdown, with pictures. The AI may create and change issues. | "this is like jira, but just simple", "like our own custom generated markdown style. can add picture and stuff" (2026-12-22) |
| R2 | **Wiki.** Organised knowledge about all projects: what the parts are, how features work, decisions, how-to pages. The AI writes, Firda corrects. | "god tier wiki about the projects. with organized structure and arrangement of the wiki structure and files and everything" (2026-12-23) |
| R3 | **Daily note.** A new page for every day by itself. A day starts at 6:30 in the morning. The AI may read it and never write it. | "it will automatically create a new foot note for every new day", "my foot notes readonly is good" (2026-12-22, 6:30 am confirmed 2026-12-23) |
| R4 | **Notes become issues.** Firda asks the AI to read a note and add issues. | "i will ask ai to read it and maybe add to task if there's any" (2026-12-22) |
| R5 | **Tags** are one set for the whole workspace. | "tagging is across all workspace. centralize" (2026-12-22) |
| R6 | **Search** over everything. | feature list, 2026-12-22; kept 2026-12-23 |
| R7 | **One chat for all time**, through opencode only, on a subscription, no paid API. | "i only want single chat across all and time when i use this app. so it get all the context and memory stuff" (2026-12-23) |
| R8 | **The same chat in the app and in the opencode command line.** | answer "Both, same chat" (2026-12-23) |
| R9 | **The main AI only hands out work and checks.** Helpers do it in the background, and Firda sees what each one is doing. | "it only spawn and check. never do heavy stuff" (2026-12-23) |
| R10 | **Changes come from git**, over several repos in one root folder, with worktrees and branches. What changed, what could break, how it was tested. | "we can just leverage the git feature", "most of the time ai like to do worktress and branch" (2026-12-23) |
| R11 | **Where did it land?** For each change: which repo and which branch has it. | Firda ports fixes to several branches and trusts the AI's word (answer 2, 2026-12-23) |
| R12 | **Risky changes stop** until Firda has read them. Small ones go through. | answer "Stop me on risky ones" (2026-12-23) |
| R13 | **The AI can do in the app what Firda can**, except write the daily note and give Firda's approval. | "ai basically can do everything" (2026-12-22); the approval part follows from R12 |
| R14 | **Learning.** Ask in the chat, short lesson from a finished task, wiki. No page of its own: "for sure i will not open that" (2026-12-24). | answer, 2026-12-23 |

## Comes later, and must fit without a rewrite

| Id | Requirement | Source |
|---|---|---|
| L1 | **The codebase map** (repos, folders, files, classes, functions), with changes, issues and wiki pages shown on it. The next big part. | "literally codebase view from bird point of view" (2026-12-23); "build everything except the map first" (2026-12-24) |
| L2 | Bitbucket, Jira, Jenkins | "maybe that's for future" (2026-12-22) |
| L3 | More themes. Themes never change words. | 2026-12-22 |
| L4 | Plugins, so new features can be added by others | "maybe in future we can have like plugin ecosystem" (2026-12-22) |
| L5 | Teammates' work, merged or not | 2026-12-22 |

## Limits that do not move

| Id | Limit | Source |
|---|---|---|
| C1 | Rust and gpui-fast. App code stays compatible with plain GPUI. | "rust and gpui fast right" (2026-12-23) |
| C2 | Runs on a Windows laptop (32 GB) while repos, git and opencode live inside WSL. Reading the repos from Windows is too slow: 23 to 25 s against 70 ms for 3,325 files, and Windows sees no file events from WSL (measured 2026-12-23). | Firda's setup |
| C3 | Light: open all day on one of two screens. | "really really lightweight and use less memory and power" (2026-12-22) |
| C4 | The app keeps its own data. Nothing is lost: history, undo and a daily backup. | "no obsidian. this app should store it's own stuff" (2026-12-22); undo and backup: proposed, issues #17 and #18 |
| C5 | Easy to change and extend. | "dynamic, can adapt easily to the future changes" (2026-12-22); "deeply engineered for future extension and changes", "foundations is important" (2026-12-24) |
| C6 | Professional words only, terms a software engineer knows. | "let's be professional. enterprise" (2026-12-23) |
| C7 | Short text first, more on request. Text from the AI is marked as such; facts come from git and recorded runs. | "too lazy to read" (2026-12-22) |
| C8 | Work code and work data never leave the laptop, except through opencode to the model Firda chose. | project rule |
| C9 | No machinery without a reason. Established practice first. | Firda's standing rules |
