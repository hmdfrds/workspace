# What Tavern is for

Words in quotes are Firda's own, from the talk on 2026-12-22 and 2026-12-23. Anything marked *proposed* was suggested in that talk and can still be thrown out. When a wish changes, change it here through a pull request and quote the new words.

## The problem

AIs change the code, then explain it in a wall of text. The text is boring, so it does not get read, and then nobody knows what really happened.

> "ai just tell like wall of texts which i too lazy to read cause it's booring and not fun and not optimized. i would like when it done. do update the visualization or something. or have like MUST READ. and like summary of stuff. if i want to read more i can expand. [...] i think the problem is like understanding like what actually changed, what actually happen. is there concerns, what i should know." (2026-12-22 23:37)

So the test for Tavern is simple: **look at the screen for a moment and know what changed, what is risky, and what to know.** (*Proposed* on top: what to do next.)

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
| A daily foot note | "it will automatically create a new foot note for every new day" | #38 |
| Foot notes become quests | "i will ask ai to read it and maybe add to task if there's any" | #42 |
| A quest board | "this is like jira, but just simple. fun to look at, easy to work with" | #39 |
| Our own Markdown style, with pictures | "like our own custom generated markdown style. can add picture and stuff" | #40 |
| One set of tags for everything | "tagging is across all workspace. centralize" | #41 |
| A cozy look | "i like the anime, fantasy, solo levelling, omniscient reader, farming life in another world, cozy, chill, stardey valley vibe, Frieren" [...] "those cute, cozy, chill, relax style" | #3, #6, #7 |
| A formal theme for work, more themes later | "we have like formal theme so i can show it to colleuge and in future we can also make more theme" | #43 |
| Tried out on real projects, and on a fake one | "can we test on any opensource and moving codebase?" and "what if we do fake project" | #14, #15 |
| Bitbucket, Jira, Jenkins, later | "maybe that's for future" | #47, #48, #49 |
| Plugins, later | "maybe in future we can have like plugin ecosystem" | #50 |
| Open source, maybe | First "in future i want to opensource this so other can use", later "this will be private. and i don't make anything from this" | #51 |

*Proposed* from what Firda works with, not asked for:

| Idea | Where it comes from | Issues |
|---|---|---|
| Follow an Angular call to the Spring code that answers it | "i work as software engineer, in spring boot and angular" | #44 |
| Show Helm, Kubernetes and containers | "sometimes i need to setup deployment like helm k8s container and more" | #45 |
| Start an AI on a quest from inside Tavern | "we allow multiple ai integrations" | #46 |

## What never changes without asking Firda

- **Foot notes are read-only for AIs.** Everything else an AI may do. "ai basically can do everything. i think the idea of my foot notes readonly is good" (#19, #38)
- **A new day starts at 6:30 in the morning.** Confirmed 2026-12-23 00:24. (#38)
- **The quest board is private to Firda.** "it's just for me" (#39)
- **Cozy, chill, a little dry humour, never formal.** "but don't try hard" (#8) *Proposed* with it: a risk is always said straight, never as a joke.
- **No points, levels or streaks.** "no game mechanics like that. just look" (#39)
- **Themes never change words.** "just like looks, colors, graphics and stuff. word stay" (#6, #43)
- **Light.** "really really lightweight and use less memory and power" (#20) It stays open all day.
- **After a pull, plain facts come by themselves, and the AI explains when asked.** "when i pull something, i would like to ask ai what is the changes" (#24, #33)
- **Easy to change.** "dynamic, can adapt easily to the future changes" (#10)

## Not clear yet

- **May Tavern move?** Windows animations are off on Firda's PC. Asked "Did you turn off Windows animations on purpose? They're off on this PC, so should our app stay still too?", Firda said: "i think so. we can turn it on". That can be read both ways, so it is a question in #6. Until then, every design must also work standing still.

## Where it runs

- Windows work laptop (Lenovo E14, 32 GB), with everything else inside WSL: the repos, Claude Code and opencode.
- Always open, full screen, on one of two monitors.
- Built and tested on Firda's own PC.

## Chosen for now, still to be proven

| Choice | Why | What could still change it |
|---|---|---|
| Rust | "let's use rust to build this" | "if you already research and study, and you find better tools, you can use that". Nothing better found so far. |
| gpui-fast draws the screen | *Proposed*, and Firda agreed: "whatever the winner. we take those. ofc you can go with gpui-fast if you eant". It is a fork of the toolkit Zed is built on, not the one Zed itself uses. It was the only one of five toolkits to pass every test on 2026-11-09, but those tests were made for another app and ran on a strong graphics card. | #11, #12. The code stays compatible with plain GPUI, and Rune is the *proposed* backup. |
| A window on Windows, a helper inside WSL | *Proposed.* Reading the DSpace UI's TypeScript files took 70 ms inside WSL and over 23 seconds from Windows, and Windows did not notice a file changed inside WSL (measured 2026-12-23). | #10, #13 |
| Tavern keeps its own data | "no obsidian. this app should store it's own stuff" | How it is stored: #10, #17, #18 |
