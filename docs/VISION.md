# What Tavern is for

Everything here comes from Firda's own words on 2026-12-22 and 2026-12-23. When a wish changes, change it here through a pull request and quote the new words.

## The problem

AIs change the code, then explain it in a wall of text. The text is boring, so it does not get read, and then nobody knows what really happened.

> "ai just tell like wall of texts which i too lazy to read cause it's booring and not fun and not optimized [...] i think the problem is like understanding like what actually changed, what actually happen. is there concerns, what i should know." (2026-12-22 23:37)

So the test for Tavern is simple: **look at the screen for a moment and know what changed, what is risky, and what to do next.**

## What it does

| Wish | In Firda's words | Issues |
|---|---|---|
| See what changed, short first, open it for more | "like summary of stuff. if i want to read more i can expand" | #23, #24, #29 |
| See the codebase as a picture | "understanding the module, basically a way to see codebase through visualization" | #25 |
| MUST READ, only when there is something | "if there's nothing MUST READ, then no need to add" | #26 |
| Separate repos and one big repo both work | "ui is separate git, backend is separate git. but ofc we don't want to limit it like that" | #22, #27 |
| See what teammates changed | "i also would like to know like what teammate change. i can see it visually" | #28 |
| Know what an AI just did | "i want to be aware of what the ai actually doing if it modify the codebase" | #34 |
| Ask an AI what and why, and watch it point | "the ai can play around the visualization and highlight it in realtime" | #33, #35 |
| Mark up the picture, and let AIs make their own | "maybe we can annotate in the visualization or something" | #36, #37 |
| Any AI can work with it | "any ai should allow to integrate anything i can do" | #19, #32, #46 |
| A daily foot note | "it will automatically create a new foot note for every new day" | #38, #42 |
| A quest board | "this is like jira, but just simple. fun to look at, easy to work with" | #39, #40 |
| One set of tags for everything | "tagging is across all workspace. centralize" | #41 |
| Themes | "just like looks, colors, graphics and stuff. word stay" | #7, #43 |
| Deployments | "sometimes i need to setup deployment like helm k8s container and more" | #45 |
| Bitbucket, Jira, Jenkins, later | "maybe that's for future" | #47, #48, #49 |
| Plugins, and maybe open source, later | "maybe in future we can have like plugin ecosystem" | #50, #51 |

## What never changes without asking Firda

- **Foot notes are read-only for AIs.** Everything else an AI may do. (2026-12-22 23:37)
- **A new day starts at 6:30 in the morning.** (2026-12-23 00:24)
- **The quest board is private to Firda.** (2026-12-22 23:37)
- **Cozy, chill, a little dry humour, never formal.** "but don't try hard". (2026-12-22 23:37) Risks are still said straight.
- **No points, levels or streaks.** "no game mechanics like that. just look". (2026-12-22 23:37)
- **Themes never change words.** (2026-12-23 00:04)
- **Light.** "really really lightweight and use less memory and power". (2026-12-22 23:37) It stays open all day.
- **After a pull, plain facts appear by themselves. An AI explains only when asked.** (agreed 2026-12-23 00:24)
- **Easy to change.** "dynamic, can adapt easily to the future changes". (2026-12-22 23:48)

## Where it runs

- Windows work laptop (Lenovo E14, 32 GB), with everything else inside WSL: the repos, Claude Code and opencode.
- Always open, full screen, on one of two monitors.
- Built and tested on Firda's own PC.

## Settled so far

| Choice | Why | Record |
|---|---|---|
| Rust, with gpui-fast for the screen | Firda chose it on 2026-12-23: "ofc you can go with gpui-fast if you eant since zed is already proven". It was the only one of five toolkits to pass every test on 2026-11-09. The code stays compatible with plain GPUI. Rune is the backup if the big map fails. | #11, #12 |
| A window on Windows, a helper inside WSL | Reading the DSpace UI's TypeScript files took 70 ms inside WSL and over 23 seconds from Windows, and Windows noticed none of the changes made inside WSL (measured 2026-12-23). | #13 |
| Tavern keeps its own data | "no obsidian. this app should store it's own stuff" | #17, #18 |

How the parts fit together is not settled. That is issue #10, after the look is chosen.
