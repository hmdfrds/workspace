# Product brief for the design council, round 1

2026-12-24. Task: find out what this software should **be**, before any more code. Think in depth, down to single
interactions. Quality counts, not the number of features.

## The goal, in Firda's words

- "i want a software that all human will use, not quick slop just done to show progress" (2026-12-24)
- "enterprise and production, smart, brilliant, genius and groundbreaking" (2026-12-24)
- "each atomic level of ui/ux, feature, solution, approach" is to be thought through (2026-12-24)
- "in future i want to opensource this so other can use" (2026-12-22)
- "usually when i use ai. it's hard to see and understand thing what happen and what changes" (2026-12-22)
- "these days i barely look at code. ai just tell like wall of texts which i too lazy to read" (2026-12-22)
- "is there concerns, what i should know" (2026-12-22); "understand and manage it rather than blindly" (2026-12-23)
- The codebase "from bird point of view", "organized, structured. not all lines", "like a diagram but we invent our own"
  (2026-12-23)

Firda is the first user, not the only one: a software engineer (Spring Boot and Angular, UI and backend in separate
repositories, AIs that work in branches and worktrees, fixes that are ported to several release branches).

## What was asked for as a whole

One workspace for a person and their AI: understanding code and changes, issues, a wiki, a daily note, tags, search,
one chat, a map of the code. `docs/REQUIREMENTS.md` has each one with its source. **Which of these belong together, which
one is the heart, and which should go is part of the question.**

## What was tried and rejected. Do not propose it again without a new reason

1. A report page about one change, in eight designs: "none of it".
2. A cozy or game-like look and wording: "let's be professional".
3. A picture made with an image generator (left navigation, folder cards with small boxes, changed ones blue, a side
   panel, a timeline): "the picture is just example", "i also hate that picture".
4. The app in this folder, eight pages built in one night: "it's slop". It is a usual list-and-detail app. It was designed
   for one person on one computer. Read `docs/ARCHITECTURE.md` and the code as evidence of what is possible, not as the base.
5. A page that keeps sentences Firda has to write: "for sure i will not open that". Nobody wants homework.

## What was measured, on two real open-source repositories (a Java backend and an Angular UI, `C:/Users/Firda/src/dspace-main-history`, `C:/Users/Firda/src/dspace-angular-main-history`)

- 9,644 files, 5,158 of them code without tests, 30,743 links between them. Listing all files takes 0.2 s per repository.
- Of 81 merged changes, half touch one code file and 90 % at most seven. On a map of everything a change is a dot.
- Files that use the changed ones directly: half of the changes have at most 2, 90 % at most 62, the worst 1,397.
- Simple name rules that sort files into screen, API, logic, database and data leave 10 % of the UI and 38 % of the
  backend without a place.
- Folders two levels deep keep 22 % (UI) and 49 % (backend) of the links inside a group; chance would give 2 % and 13 %.
- 62 of 72 API names found in the UI also exist in the backend, so the two sides can probably be connected.
- Looking for a change's lines finds rewritten ports that commit ids miss: `docs/design/where-did-it-land.md`.

## What a first search found (search excerpts only, not checked against the papers)

- Sonar 2026, 1,100+ developers: 96 % do not fully trust AI code, 48 % always check it before they commit. The company
  sells code checking. https://www.sonarsource.com/company/press-releases/sonar-data-reveals-critical-verification-gap-in-ai-coding/
- Papers on lost understanding: arXiv 2603.22106, 2607.26375, 2611.08456 ("Cognitive Tours"), 2601.20245, 2605.02273.
- Tools that run several AIs: https://agentpedia.codes/blog/best-parallel-coding-agent-orchestrators-2026

## One idea on the table, untested. Attack it like any other

Show what changed in what the software **does**, before and after ("People stayed logged in for 60 minutes, now 15"), with
proof from running the old and the new version, and the code one click away. Then people who cannot read code can use it.
Open: can that proof be made automatically, for any project, in time that somebody waits for?

## What does not move

- Native desktop app in Rust with gpui-fast (Firda's choice), light enough to be open all day.
- Works with several repositories at once and with a single one. Repositories may be inside WSL.
- Facts come from git and from recorded runs. What an AI says is marked as such.
- Private: code does not leave the computer except to the model the user chose. No paid API needed.
- Professional words that a normal person understands. Short text first.

Everything else may be questioned, also "the chat runs only through opencode" and "Windows first", if everybody is to use it.

## What each proposal has to contain

1. The core idea in one sentence that a person who does not program understands.
2. Who uses it, at which moment of the day, what they do today instead, and why they would change.
3. That moment step by step: what is on the screen, what the person does, what answers, how long it takes. No vague words.
4. How every fact on the screen is made and proven, automatically, and what is shown when it cannot be.
5. What exists already (name the products, look at them) and what is really new.
6. What is left out on purpose.
7. The one test on the two repositories above that would break the idea on the first day.

## Rules for the agents

- Never put Firda's name, this project's name or anything from this folder into a web search or any request.
- Read only. Never start, stop or restart WSL. Never open settings, login or token files. No heavy builds or runs: the
  computer has a known power problem; anything over one minute or 1 GiB is described, not run.
- Copy nothing from other products. Learn from them.
