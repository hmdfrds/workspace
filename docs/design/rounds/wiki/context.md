# The module "Wiki": what is asked, what is there, what cannot move

## The program

"Workspace": a desktop program (Windows, projects also inside WSL) for one software engineer and their AI. One window that stays open all day,
full screen on one of two monitors. Places on the left: Today, Tasks, Changes, Map, Wiki, Search, Settings. On the right the one chat with the
AI, always the same conversation, through opencode with the person's own subscription.

The person: Spring Boot and Angular in separate git repositories next to each other, sometimes Helm and Kubernetes. Several AIs do most of the
coding, the person leads and "barely looks at code". There are colleagues.

## What the person said (own words)

About this module:
- 2026-12-23: "something like wiki. it's like god tier wiki about the projects. with organized structure and arrangement of the wiki structure and
  files and everything"
- 2026-12-25: "do research, study, deep reasoning, enterprise and production smart brilliant novel genius groundbraking. see what can be improved,
  modified, changed, removed. i want this to be god tier feature. maybe we do like this. we have like our ultimate markdown rendered, maybe also a
  way for ai agents to make diagram that dynamically can easilly be modified and easy to use. like se research all ways and everythign like how to
  make this god tier and perfect. the goal is to be the best and ultimate wikis for projects. maybe like with ultimate diagram rendered. maybe a
  way to automate, or maybe animate, idk. research it."
- 2026-12-22, about pages in general: "like our own custom generated markdown style. can add picture and stuff. basically like obsidian"
- 2026-12-22, about explanations: "the ai can play around the visualization and highlight it in realtime"; "maybe like can make it visually like
  dynamically [...] it's up to that ai how they want to do it"
- For every module: "nuke the existing one if there's better approach and soltuion, never think of backward compatibility."

- 2026-12-25, about what is missing in the language: "if it not exists, we can write our own one. that's why we can run the council round by round
  and find the ultimate solution"

So a missing package is no reason to give up a better design: our own parser, layout, form for diagrams or drawing may be built. Say what it costs, what
it gives over what exists, and what a first small version of it is. What exists and is good enough is still taken first.

"Maybe" and "idk" are the person's: rendering, diagrams, automation and animation are directions to examine, not orders. Each has to earn its place.
But an answer without excellent pages and excellent diagrams does not answer the wish.

## What a feature is measured by

1. The person knows what really happened (here also: how the software really is) without reading much.
2. The person gets something done with fewer steps. For the wiki the AI counts too: a helper that finds the right page has to find out less.
3. Something is not forgotten that is forgotten today.

A part that does none of the three is out, however clever it is. Every part costs attention, learning and code. More parts is not better.

## The questions the design has to answer

1. What is the wiki for that Map (the code from above), Changes (what happened), Tasks, Search and the chat do not do? Who writes it, who reads it, when?
2. How does it stay true? The test written down for it earlier: one page for one part of a real project, then twenty later changes to that part. It
   fails when a sentence is no longer true and nothing marks it. What can plain facts (git, files, addresses, settings) find without an AI, what
   needs an AI, and what does that cost? Marks that are wrong or too many are ignored after a week.
3. What does a page look like, and how is it read by somebody who does not like to read? How is it written on: one view for reading and writing as
   now, or two?
4. Diagrams: which form does the AI write (an existing text form such as Mermaid or D2, our own data, a mix, or a picture made from the code without
   an AI)? Hold them against each other with proof: how often AIs write it correctly, how well a small change stays a small change (in the text and
   on the screen), what layout gives, who else reads it (GitHub, colleagues, other AIs). How does a person change a diagram with the mouse, and what
   happens to the text then? What happens with a broken diagram?
5. Which kinds of diagram does such a wiki really need, in which order? Count in real repositories where you can.
6. Movement: where does research show that it helps to understand, and where does it harm? Then say where it is used, or that it is not.
7. The order of the pages: fixed, free, or made by itself?

## What is there now (picture: now.png beside this file, drawn with the real program)

A tree of pages on the left in an order the person chooses (`Wiki/SUMMARY.md`, the form of mdBook), the open page beside it, written on where it is
read, "Linked from" below it. Pages are Markdown files in the workspace folder, not in the repositories. The AI writes the same files. Everything
may go. As the picture shows, a page draws headings, bold, code, links, tags, dots, boxes and pictures. It does NOT draw tables, quotes, italics,
colours in code or diagrams: they stand there as raw signs. Nothing marks a page that no longer fits the code. What the AI is told about the wiki:
`C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws/app/assistant.blood`, lines 37, 97 and the last rule.

Code (reading only): `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws/pkg/wiki` (about 1,000 lines without tests), `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws/pkg/markdown` and `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws/pkg/editor` (shared with Today and Tasks), rules of the
code `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws/docs/STRUCTURE.md`.

## What the language brings (Blood 0.0.21, source in C:/Users/Firda/src/blood-v0.0.21/pkg; read, not yet tried by us)

- `mermaid`: reads Mermaid flowcharts only (sequence, state, class and ER are refused), all 14 classic shapes, subgraphs, styles; lays them out in
  layers with few crossings; gives a `Scene` with nodes (each with key and place), edges with their points, labels, strokes. The part that joins it to
  `ui` is "planned", not there; the README names how each piece maps. No click, no link.
- `md`: CommonMark and GitHub's dialect, streaming; `EventStream` gives blocks with their place in the source (tables too). `syntax`: colours for ten
  languages; Java, YAML, HTML and CSS are not among them (`WebScript` is TypeScript/JavaScript). `math/tex`: formulas, needs a font with maths.
  `graph`, `svg`, `tree_sitter` (few languages checked).
- `ui`: lines, curves, arcs, pulses along a curve, triangles, text, pictures, springs and tracks for movement, scrolling, pointer events. At most 256
  strokes for one canvas. No web view, no JavaScript: Mermaid's or D2's own program cannot run inside.
- Our own editor exists because letters typed on Windows did not reach Blood's `ui.SharedDocument` (tried 2026-12-24).

Cloned for reading: `C:/Users/Firda/src/mermaid-mermaid-13.0.0`, `C:/Users/Firda/src/d2-v0.12.0` (see `d2oracle`: changes a diagram's text by command),
`C:/Users/Firda/src/likec4-v1.62.0` (one model, many views). Real projects with history to count in: `C:/Users/Firda/src/thingsboard-master-history`,
`C:/Users/Firda/src/dspace-main-history`, `C:/Users/Firda/src/dspace-angular-main-history`, `C:/Users/Firda/src/prometheus-charts-main-history`. Reading them with `git` is allowed.

## What the program knows already, without any AI (code in `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws/pkg`)

- `git`, `repo`, `changes`: every commit of every project (who, when, branch, files, lines, ticket keys), what is not committed, "Must read" by fixed rules
- `map`: parts of a project with their paths (`Map/<project>.json`, named by the AI), which file uses which, which Angular file calls which Spring
  endpoint, who still asks for an endpoint that is gone; notes and arrows of the person
- `helm`: what a chart really makes. `search`: everything. `sent`, `talk`, `chat`: lines given to the AI, its helpers, which tests ran
- The AI can write files when asked, costs the person's subscription, takes seconds to minutes, and can say something false.

## What has just been decided for the neighbours

- Today: every day has a page; Ctrl+Enter gives a line to the AI; "Waiting for you" in the menu shows where the next move is the person's.
  `C:/Users/Firda/Projects/my-enterprise-production-workspace/docs/design/modules/today.md`
- Tasks: a box is a task wherever it is written; one folder `Pictures/` for all pages; Ctrl+L makes a box; Ctrl+N makes a task everywhere but in the
  Wiki. Being built now. `C:/Users/Firda/Projects/my-enterprise-production-workspace/docs/design/modules/tasks.md`
- Built for Tasks and in the code since 2026-12-25 (b8e27a4), in the parts all pages share, so take it as fixed: Ctrl+L puts or takes a box on every page; new pictures go to
  `Pictures/` of the workspace folder; changed files are read by a worker; later `@friday` becomes a date in boxes and titles.
- One live view (written on where it is read) is how it works now. The person has not ruled on it.
- Changes and Map get their own redesign after this. This design may say what it needs from them, but does not redesign them.

## What cannot move

- The AI may write and change wiki pages. An AI never changes the person's page of the day.
- Nothing that was written is ever lost. What the person wrote is never silently replaced by an AI.
- Nothing is shown as a fact that only an AI said. Facts come from git, files, test output.
- Works without internet and without an AI; with an AI it is better. No work by an AI starts without the person having asked for it, once or as a rule.
- Pages stay plain files that other programs, people and AIs can read.
- Desktop, keyboard and mouse, Blood 0.0.21 with its `ui`; no web view. No paid service, no account, no server of our own. The program must stay light.
- The look is that of the program (now.png); no new style. Professional, common words, no game mechanics, no wall of text, no panels full of small things.
- The person never tidies up, files, or keeps something true by hand.
- Security and hardening come last and are no topic here. Old files need not be kept readable.

## What was only read, and has to be tried before anything stands on it

Say in the design which of these it needs, and put the trial first: that Blood's `mermaid`, `md`, `syntax` and `math` work on Windows inside this program;
that a `Scene` of `mermaid` can be drawn with `ui` sharply and quickly enough; that typed letters reach Blood's own editor document.
