# What the workspace is for

Words in quotes are Firda's own, from the talk on 2026-12-22 and 2026-12-23. Anything marked *proposed* was suggested in that talk and can still be thrown out. When a wish changes, change it here through a pull request and quote the new words. The numbers are the issues where a wish was worked on; an issue that is closed says what was built and where the rest stands.

## The problem

AIs change the code, then explain it in a wall of text. The text is boring, so it does not get read, and then nobody knows what really happened.

> "ai just tell like wall of texts which i too lazy to read cause it's booring and not fun and not optimized. i would like when it done. do update the visualization or something. or have like MUST READ. and like summary of stuff. if i want to read more i can expand. [...] i think the problem is like understanding like what actually changed, what actually happen. is there concerns, what i should know." (2026-12-22 23:37)

So the test for it is simple: **look at the screen for a moment and know what changed, what is risky, and what to know.** (*Proposed* on top: what to do next.)

## The first screen

It updates by itself when an AI finishes. Agreed on 2026-12-23 00:04 ("yes that would be good"), it then shows four things (#34). *Proposed:* the same four after a pull (#24).

1. One sentence on what changed.
2. The parts that were touched.
3. MUST READ, only when there is something in it.
4. Whether it was tested.

That is the start, not a cage: "maybe like can make it visually like dynamically [...] it's up to that ai how they want to do it. but for initial one, i think that's good" (#37).

## What it does

| Wish | In Firda's words | Issues |
|---|---|---|
| See what changed, short first, open it for more | "like summary of stuff. if i want to read more i can expand" | #23, #24, #29 |
| Compare branches and commits | "changes between branch, between commit" | #23 |
| See the codebase as a picture | "understanding the module, basically a way to see codebase through visualization" | #25 |
| MUST READ, only when there is something | "if there's nothing MUST READ, then no need to add" | #26 |
| Separate repos and one big repo both work | "ui is separate git, backend is separate git. but ofc we don't want to limit it like that" | #22, #27 |
| See what teammates changed, merged or not | "i also would like to know like what teammate change. i can see it visually" | #28 |
| Know what an AI just did, without asking | "i want to be aware of what the ai actually doing if it modify the codebase" | #34 |
| Ask an AI what and why, and watch it point | "the ai can play around the visualization and highlight it in realtime" | #33, #35 |
| Maybe: mark up the picture, and let AIs make their own | "maybe we can annotate in the visualization or something. idk if that good or not. i think its good" | #36, #37 |
| Any AI can work with it | "any ai should allow to integrate anything i can do" | #19, #32 |
| The page of the day | "it will automatically create a new foot note for every new day" | #38 |
| The page becomes tasks | "i will ask ai to read it and maybe add to task if there's any" | #42 |
| Tasks | "this is like jira, but just simple. fun to look at, easy to work with" | #39 |
| Our own Markdown style, with pictures | "like our own custom generated markdown style. can add picture and stuff" | #40 |
| One set of tags for everything | "tagging is across all workspace. centralize" | #41 |
| A professional look | "let's be professional" (2026-12-23). It replaces the cozy look with quests and painted scenes, which was refused that day with the first designs (#3). | #43, #90 to #96 |
| A formal theme for work, more themes later | "we have like formal theme so i can show it to colleuge and in future we can also make more theme" | #43 |
| Tried out on real projects, and on a fake one | "can we test on any opensource and moving codebase?" and "what if we do fake project" | #14, #15 |
| Bitbucket, Jira, Jenkins, later | "maybe that's for future" | #47, #48, #49 |
| Plugins, later | "maybe in future we can have like plugin ecosystem" | #50 |
| Public, under the MIT licence | First "in future i want to opensource this so other can use", then "let's make this go public" (2026-12-28) and "the projects license is mit" (2027-01-01). Everybody may read, use and change it. | #51 |
| A wiki about the projects | "god tier wiki about the projects. with organized structure and arrangement" (2026-12-23) | #94 |
| Git as a picture | "literally can see all branch, remote and local" (2026-12-25) | #208 |
| Every change kept, with who made it | "this app should store it's own stuff" (2026-12-22) | #17 |
| Passwords in notes, hidden, and usable by the AI without reading them | not quoted here | #169, #173 |
| Lead floats over every page and points at things; later a page where many agents are managed | "is lead capable of like highlighting stuff on the workspace?" (2027-01-01) | #516, #1155 |
| Custom pages, which can do anything and are not wiki | "the custom page should not be part of wiki" (2026-12-31) | #970 |
| Brainstorming, each with an agent of its own | "each brainstorming session is its own agents and not the lead agent" (2027-01-01) | #1083 |
| Pictures before words | "for human, visual is more important than text" (2026-12-31) | #1083, #350 |

*Proposed* from what Firda works with, not asked for:

| Idea | Where it comes from | Issues |
|---|---|---|
| Follow an Angular call to the Spring code that answers it | "i work as software engineer, in spring boot and angular" | #44 |
| Show Helm, Kubernetes and containers | "sometimes i need to setup deployment like helm k8s container and more" | later, as a plugin: #50. It was built (#45) and taken out on 28 December 2026 (#520): "i don't think we need to put it in the workspace" |
| Start an AI on a task from inside the program | "we allow multiple ai integrations" | #46 |

## What never changes without asking Firda

- **The page of the day is read-only for AIs.** It was called "foot note" then. Everything else an AI may do. "ai basically can do everything. i think the idea of my foot notes readonly is good" (#19, #38)
- **A day goes from midnight to midnight.** "let's just follow like normal day timing" (2026-12-31, #931; it replaces 6:30 in the morning, #38)
- **The tasks are private to Firda.** "it's just for me" (#39)
- **The ordinary terms of the trade.** "let's be professional" (2026-12-23; it replaces "never formal"). *Proposed* with it: a risk is always said straight, never as a joke.
- **No points, levels or streaks.** "no game mechanics like that. just look" (#39)
- **Themes never change words.** "just like looks, colors, graphics and stuff. word stay" (#6, #43)
- **Light.** "really really lightweight and use less memory and power" (#20) It stays open all day.
- **After a pull, plain facts come by themselves, and the AI explains when asked.** "when i pull something, i would like to ask ai what is the changes" (#24, #33)
- **Easy to change.** "dynamic, can adapt easily to the future changes" (#10)

## Not clear yet

- **May the screen move?** Asked whether the program should stand still because animations are off on that PC, Firda said: "i think so. we can turn it on", which can be read both ways. Since then: "maybe like just simple ... animation, or what ever, to make me know that it's typing" (2026-12-28, #505). Taken from that by an agent: the screen may move where the movement says something. When "Animation effects" are off in Windows, everything shall stand still, and nothing may be lost by that. The Map still glides then, which is open in #93.

## Where it runs

- Windows work laptop (Lenovo E14, 32 GB), with everything else inside WSL: the repos, Claude Code and opencode.
- Always open, full screen, on one of two monitors.
- Built and tested on Firda's own PC.

## Chosen for now, still to be proven

| Choice | Why | What could still change it |
|---|---|---|
| Blood 0.0.28, and its own toolkit draws the screen | "can we write it with blood_lang", "use blood from the start" (2026-12). It replaces Rust and gpui-fast, which were chosen before. One language for the window, the files and the server, and a compiler that holds the borders between the parts (docs/STRUCTURE.md). | The language is young: the version is pinned, and what is missing is worked around in one place each. |
| A window on Windows, and the git inside WSL | Reading the DSpace UI's TypeScript files took 70 ms inside WSL and over 23 seconds from Windows (measured 2026-12-23). So the program runs the git in there; a helper of its own is not needed (#72). | Windows does not notice a file that was changed inside WSL, so the program looks again every 20 seconds: #105, #111 |
| The program keeps its own data | "no obsidian. this app should store it's own stuff" | Plain files, so that any other program can read them (README, "Your files"). Every change is kept (#17), and once a day everything is copied to another disk (#18, [backup.md](design/backup.md)) |
