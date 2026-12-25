# Wiki: the final design

For the one who builds it. 2026-12-25, after 12 rounds and two readings that looked for faults.

How to read the proofs (`scratchpad` is `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad`):
- `app/…`, `pkg/…`, `docs/…`, `README.md` are files of the program in `scratchpad/ws`, commit b8e27a4. Read for this text, not run.
- `foundation.md` and `wiki/context.md` are in `scratchpad/council`. `today.md` and `tasks.md` are in `C:/Users/Firda/Projects/my-enterprise-production-workspace/docs/design/modules`.
- `blood/…` is `C:/Users/Firda/src/blood-v0.0.21/pkg/…`, `opencode/…` is `C:/Users/Firda/src/opencode-v2.6.4/packages/…`.
- **[own run]** was run for this text. The scripts are in `scratchpad/final`, unless another place is named. **[reader]** was run by one of the two readers and not repeated.
- **[guess]** is a guess. **[choice]** is a number or a rule that somebody has to set and nobody has measured.

Nothing of this has been built or run.

## 1. The one idea

**A page keeps what code does not say: what a thing is for, what was decided, and why. Beside it stands one picture of the steps, made from the code by the AI. When work changes the page, you see the difference in the picture you know.**

Why this is a module of its own:

| Place | Shows |
|---|---|
| Map | the code from above: which part uses which |
| Changes | what happened, commit by commit |
| Tasks | what you still want |
| **Wiki** | **what a thing is for, and what was decided and why. No other place keeps this** |

The picture is a retelling of code. It is here for two other reasons: "Seeing beats reading" (foundation.md, principle 4), and neither Map nor Changes shows the order of steps across two repositories (wiki/context.md, "What the program knows already").

The need is known:
- "The most often deferred searches included knowledge about design and program behavior, such as why code was written a particular way, what a program was supposed to do". "Developers often had to defer tasks because the only source of knowledge was unavailable coworkers." (microsoft.com/en-us/research/wp-content/uploads/2016/02/icse07_ko.pdf, "Information Needs in Collocated Software Development Teams", 2007, abstract; 17 developers of one company.)
- The history does not hold the reasons. Commits of two years with one of the words "because", "so that", "to avoid", "due to" and the like: ThingsBoard 126 of 5,654 (2 %), DSpace 56 of 1,388 (4 %), DSpace Angular 15 of 1,176 (1 %) [own run: `reasons.py`; a reason said in other words is not counted].

How known software does it, and we build that way:
- **Decisions.** "If a decision is reversed, we will keep the old one around, but mark it as superseded." "Large documents are never kept up to date." (cognitect.com/blog/2011/11/15/documenting-architecture-decisions, "Documenting Architecture Decisions", 15 November 2011.)
- **Pages.** Obsidian draws Mermaid in a page: "To add a Mermaid diagram, create a `mermaid` code block." (Obsidian Help, "Advanced formatting syntax".) The person named the model: "basically like obsidian" (wiki/context.md).

Who uses it:

| | Writes | Reads |
|---|---|---|
| the person | when they like. Never has to | before an order, or before answering a colleague [guess] |
| the AI | decisions at once, corrections with the work | the decisions, before it hands out work |

What it does not claim:
- **That a page is true.** It says from which code it was made. A change by a colleague that nobody checked can leave a false sentence, and only the date hints at it. How often is what the test in section 9 measures.
- **That it makes the AI better at its work.** The one study found says otherwise about overviews: "providing context files does not generally improve task success rates, while increasing inference cost by over 20% on average"; "instructions in the context files are well followed by coding agents, repository overviews [...] are not helpful" (arxiv.org/abs/2602.11988, "Evaluating AGENTS.md: Are Repository-Level Context Files Helpful for Coding Agents?", version of 29 September 2026). So the AI reads the decisions, not the overview.

### The seven questions of context.md, in short

| Question | Answer | Section |
|---|---|---|
| 1. what for, who, when | above | 1 |
| 2. how it stays true | the work that changes the code corrects the page. Git says three hard facts. "Check this page" does the rest, on a click | 3, 6 |
| 3. how it looks and is written on | short, picture first. One view, as now | 2, 4 |
| 4. which form for diagrams | Mermaid. Changed by words or in its text, not with the mouse | 4 |
| 5. which kinds | steps first, then flowcharts. No others | 4 |
| 6. movement | none | 4 |
| 7. order of the pages | as now: the AI files a page, you may move it | 5 |

## 2. The screen

Menu left (208 points), tree, page, chat right (336 points, `pkg/chat/panel.blood:6`), as now. No new column and no new panel.

### Empty

```
  Wiki           No pages yet.
  + New page
                 Tell the AI in the chat what you decide, and why. It keeps it here.

                 [Write the first page]
```

The button gives the chat the question of section 7. It makes **one** page. Without a connection to the AI there is no button.

### A good page ("Cards" was clicked and is lit, the rest is dim)

```
  Login              + New page under this   (bin)
    Loans
  library-backend    Login
  + New page         AI, from the code of 14 December

                     People sign in with their library card. A lost card is refused.

                      Login page          Sign-in            Cards   <-
                          |                  |                 |
                          |--1 card number-->|                 |
                          |                  |--2 lost?------->|
                          |                  |<-3 no-----------|
                          |<-4 pass----------|                 |

                     Decided

                     12 December 2026: signed in for twelve hours.
                     "Night shift lost their work." session.hours in application.yml
                     1 earlier

                     Linked from  Sign-in
```

- "AI, from the code of 14 December" is small and grey. A click on it opens the lines below it, another click closes them.
- "1 earlier" unfolds the decision that was replaced.

### The line under the title, clicked

```
  AI, from the code of 14 December
    library-ui/src/app/login                   3 commits since
    library-backend/src/main/java/org/library/login
    develop as fetched on 18 December          Check this page
```

A place opens on the Map. "3 commits since" opens them in Changes. This is the only place where that number stands.

### What the line can say

| Git finds | The line says |
|---|---|
| nothing special | `AI, from the code of 14 December` |
| a commit of the page is not in a main line | `AI, from the code of 14 December, with feature/cache, not in develop yet` |
| that commit is on no branch any more | `AI, from the code of 14 December, with 4f2c1aa, which is on no branch` |
| a place is not in the main line any more | `library-ui/src/app/login is gone` (yellow) |
| the project cannot be read | `library-backend cannot be read` |
| the page has no head | nothing. It is then a page of yours |

### A decided value that is another one in the code

```
  12 December 2026: signed in for twelve hours.
  "Night shift lost their work." session.hours in application.yml
                                 develop: 8, not 12
```

The last line is yellow. It is the same line whether the change is not built yet or somebody took it back. Git cannot tell what was meant, so the page does not say it. A click opens the file on the Map.
- The key is not there: `develop: session.hours is not in this file`.
- The value fits: nothing is added.
- Under the pointer: `as fetched on 18 December`.

### After the AI has answered, in the chat

```
  Expired cards are refused at sign-in now. Tests ran.

  +----------------------------------+
  | Changed since your message     > |
  | library-backend   2 files +14 -3 |
  | 12 tests passed                  |
  +----------------------------------+
  Login changed                      >
```

One line for each page, three at most, then "2 more" [choice]. The card above it is there today (`pkg/chat/said.blood:201`). The line says "changed" and not by whom, because the program does not know: it sees another file, not the hand that wrote it.

### The page after a click on "Login changed"

```
  Login                                                     Esc closes
  Changed since you last saw it

    People sign in with their library card.
  - A lost card is refused.                                 Put back
  + A lost or expired card is refused.

   Login page          Sign-in            Cards             Put back
       |--1 card number-->|                 |
       |                  |-- lost?---------|->     -  red
       |                  |--2 lost or expired?->|  +  green
       |<-3 pass----------|                 |

    Decided
  + 20 December 2026: expired cards too. "They still walk in with them."
```

- Red with "−" is gone, green with "+" is new. These are the signs and colours of Changes (`pkg/changes/code.blood:24`), so there is nothing to learn.
- "Put back" brings back the old words of that place. Ctrl+Z undoes it.
- Esc shows the page as it is. Opened from the tree, the page shows itself normally, and `changed since you last saw it` stands behind the line under the title.
- When you leave the page, it counts as seen.

### The AI explains with a picture

Any Mermaid in an answer is one line in the chat, never raw text and never a small picture:

```
  Sign-in would ask a cache before it asks Cards.
  Login: picture                     >
```

A click opens it large in the middle, over the page that is linked in the same answer:

```
  From the chat (AI), compared with this page as it is now        Esc closes

   Login page          Sign-in            Cache            Cards
       |--1 card number-->|                 |                |
       |                  |--2 lost?------->|                |      +
       |                  |                 |--3 new?------->|      +
       |                  |-- lost?---------|--------------->|      -
       |<-4 pass----------|                 |                |
```

No page is linked: the same without signs, and the first line is `From the chat (AI)`. The words hold on any later day: they say what is compared with what, and do not claim that something is proposed, built or not built.

### Text of a diagram that cannot be read

```
       |--1 card number-->|                 |
       SignIn->>Cards lost?                          line 6: ":" is missing
       |<-2 pass----------|                 |
```

Steps: all other rows are drawn, the broken one stands grey with its reason. A flowchart: the last good picture of this window, marked `older`, with line and reason below. Without one: the text and the reason. A click on the reason opens the text at that line. Beside it `<-`: the AI gets it only when you give it.

### Without an AI

Everything here works, but "Write the first page", "Check this page" and `<-`. You write pages by hand, as now.

### Sizes that carry the idea

- **Text 640 wide, as now** (`pkg/editor/editor.blood:91`). It is not touched.
- **A diagram** may use the whole room between tree and chat. Three parties in 640 points have 213 points between two columns, about 32 letters of 13 points; six have 107, about 16 [own run: `labels.py`, arithmetic with 6.6 points for a letter, a guess].
- **Labels break into rows.** In 23 real step diagrams with 175 labels the middle one has 25 letters, 34 % have more than 32, 4 % more than 64 [own run: `seqs.py`; Markdown of the clones in `C:/Users/Firda/src` without diagram software; a small sample, mostly tools]. So with three parties nearly all fit into two rows. Columns with long labels stand further apart than others.

## 3. The rules

There are four.

**1. A page is short.** One or two sentences, at most one picture, then "Decided". Numbers stand only in decisions. "too lazy to read" (foundation.md) is the reason for all three.

**2. A picture only where it earns its place:** the steps cross projects, or you asked for it. Otherwise the page has none, and nothing in it can go stale but the decisions.

**3. The page moves with the work.** When the AI has changed the code, it corrects the page before it answers, also when the work is still on a branch. The program says so in the line under the title until git has the commit in a main line. Nobody has to wake up after a merge.

**4. The program says only what git and files say.** A place is gone. A value is another one. A commit is not in develop. Everything else is the AI's word: the page begins with "AI", and an answer of a check stands in the chat, not on the page.

### Why the page does not wait for the merge

Both readers found that the step after the merge had nothing to start it. That is true and it is gone. They proposed to keep the corrected text aside and put it in place when git shows the commit in the main line. This is refused:
- The text would never come after a squash, and after a rebase the commit has another name. Today's design says it already: a squash is not seen (`today.md`, section 6; `pkg/git/made.blood:61`).
- Two branches would hold two texts for one page.
- You read "it is done" in the chat and see the old picture in the wiki.

The price: a page can run ahead of `develop`. The line under the title names the branch, and git takes it away. If the work is dropped, "Put back" stands in the difference as long as you have not left the page; after that the old text lies in `Wiki/Deleted`.

## 4. Diagrams

**Mermaid, not a form of our own.**

| | Mermaid | D2 | our own data |
|---|---|---|---|
| who else draws it | GitHub: "Diagram rendering is available in GitHub Issues, GitHub Discussions, pull requests, wikis, and Markdown files", for Mermaid, geoJSON, topoJSON and STL (docs.github.com, "Creating diagrams"). Obsidian | not named there | nobody |
| in Blood | flowcharts are read and laid out (`blood/mermaid/README.md`, "Supported scope") | nothing. `d2oracle` changes D2 text by command, but it is written in Go | everything to be made |
| how well AIs write it | steps: 92 and 69 of 100 for syntax by two judging AIs, for a small model of 2024 (arxiv.org/html/2511.14967v2, "MermaidSeqBench", table 1, Llama-3.1-8B). No numbers for the models used here | no measurement found | cannot be known |

That a present model writes both forms well is a **[guess]** until trial D of section 9. The choice does not hang on it: other people can read the same file, and half of the reader exists.

**Two kinds.** In the Markdown of the clones: flowcharts 121, steps 23, states 11, all others together 6 [own run: `scratchpad/wkm/kinds.py`]. 89 of the 121 flowcharts come from two projects, so read this as an order, not as shares. For this wiki steps come first, because the order across projects is what no other place shows.

- **Steps** (`sequenceDiagram`): our own reader and layout. A column for each party, a row for each step, numbered. What is read: `participant` and `actor` with `as`, the arrows, `Note`, `alt`, `else`, `opt`, `loop`, `rect`, `activate` (read, not drawn), `autonumber`, `%%`. Of the 23 real ones 10 use `alt`, 10 `note`, 5 `rect`, 4 `loop`, none another frame [own run: `seqs.py`]. 22 of 23 have six parties or fewer.
- **Flowcharts:** read and placed by Blood, drawn by us.
- Any other kind: its text, and `This kind of diagram is not drawn here`.
- More than six parties, or more than twelve boxes [choice]: the AI is told to make two. A bigger one is drawn all the same.

**It stands still.** "the research on the efficacy of animated over static graphics is not encouraging" and "Animations are often too complex or too fast to be accurately perceived" (faculty.washington.edu/aragon/classes/hcde411/a15/readings/Tversky_AnimationFacilitate_IJHCS02.pdf, "Animation: can it facilitate?", 2002, abstract). Against this stands a later summary of 26 studies with a small to middle gain for animation (Höffler and Leutner 2007, d = 0.37; seen only as a search result). Our picture shows an order that numbers show already, so movement would cost code and attention for a gain nobody has shown here. The person's "maybe animate, idk" is answered with no, and may come back with a trial.

**The light** is the answer to "the ai can play around the visualization and highlight it" (wiki/context.md). A click on a box or a step, or on a link in the chat such as `Wiki/login.md#Cards`, lights it, its arrows and their other ends. The rest is dim. Esc puts it out.

**The difference** is drawn into one picture, not beside it. A study of such pictures: fewer errors when judging how many lines came or went (0.08 against 0.25), no difference over all questions, and liked better (`scratchpad/dm.txt`, lines 6, 140 and 141: "Difference Map Readability for Dynamic Graphs", Archambault, Purchase, Pinaud).
- Steps: two lists of (from, to, label), compared as lists of lines. Gone rows stay between their neighbours, without a number.
- Flowcharts: the union of both is laid out as one flowchart. Blood does that work too.

**Changing one.**
- Click a box, then `<-`: "About: Login, Cards" stands above the chat field, the caret is in it. You say "there is a cache in between". The AI changes only the lines it needs.
- Enter or a double click: the text opens below the picture with the caret in that line, and the picture follows. This is how a picture line works today: "The words of a picture come back below it while they are covered" (`pkg/editor/sheet.blood:87`).
- **Nothing is drawn or moved with the mouse.** Mermaid has no places for boxes, so a place made by hand would need a second form that GitHub and the AI do not know. In step diagrams the order of the text is the place.

## 5. The page itself, keys and clicks

**One view for reading and writing, as now.** The person has not ruled on it (wiki/context.md), and no fault was found in it. New is what is drawn: tables, quotes, italics, struck words, diagrams. Today they stand there as raw signs (wiki/now.png). All blocks follow one rule, the one that pictures have: drawn while the caret is outside, their text while it is inside. Today and Tasks get the same, because the editor is one.

Colours in code: TypeScript, JSON, Shell and SQL from Blood (`blood/syntax/README.md`). Java and YAML are missing there and are what this person reads. A small one of our own colours words, strings, numbers and comments, later (section 8).

**Order.** `Wiki/SUMMARY.md`, as built (`pkg/wiki/order.blood:1`). The AI puts a page where it belongs, you drag it elsewhere. The program sorts nothing.

| | |
|---|---|
| click on a page, a link, a tag | opens it, as now |
| click on a box or a step | lights it |
| Enter, or double click on it | opens its text |
| `<-` on what is lit | "About: Login, Cards" above the chat field, with the caret in it |
| Esc | closes the difference or the picture from the chat, else puts the light out. One thing at a time |
| arrows Up and Down | go through a diagram as through one line |
| Ctrl+N, Ctrl+L, Ctrl+Z, Ctrl+V | new page, box, undo, picture, as now |

Not there: typing on a lit box does not jump to the chat. "A click never moves the caret into the chat; only "Reply" does" (`today.md`, section 5). `<-` is that Reply.

## 6. Where each fact comes from

**The file**

````
---
about:
  - library-ui/src/app/login at 9b0e2d4
  - library-backend/src/main/java/org/library/login at 9f1c3e0
---
# Login

People sign in with their library card. A lost card is refused.

```mermaid
sequenceDiagram
  participant Login as Login page
  participant SignIn as Sign-in
  Login->>SignIn: card number
  SignIn->>Cards: lost?
  Cards-->>SignIn: no
  SignIn-->>Login: pass
```

## Decided

- 12 December 2026: signed in for twelve hours. "Night shift lost their work." [session.hours = 12](../Map/library-backend/src/main/resources/application.yml)
  - 3 March 2026: eight hours. "Auditors ask."
````

Plain Markdown. GitHub shows all of it. The head has one list: the place, and the commit at which it was read. There is no date in it and no "checked": the date comes from git, so the AI cannot get it wrong.

| Fact | From |
|---|---|
| "from the code of 14 December" | the date of the commit in the head, the oldest of them |
| "not in develop yet", the branch | `git for-each-ref --contains`, as for lines (`pkg/git/made.blood:82`). 0.06 to 0.08 s each (`today.md`, section 6) |
| which line is the main one | `develop`, `dev`, the server's own, `main`, `master`, `trunk` (`pkg/git/story.blood:98`), as the server has it |
| a place is gone | its path is in the commit of the head and not in the main line |
| commits since | `git log`, only when the line under the title is opened. About 0.05 s for three months of one folder [own run: `scratchpad/wksince/folder.py`] |
| the decided value | the text of the link, after ` = ` |
| the value now | the file in the main line. YAML with Blood's `yaml`, `.properties` line by line. Quotes are ignored |
| "as fetched on" | the time of the file `FETCH_HEAD`. A new clone has none [own run]; then nothing is said |
| a page changed | the text you last saw, kept in the program's own folder beside `chat.json` |
| "Linked from" | as now |

- **`${SESSION_HOURS:12}` counts as 12.** This one form is needed: 987 of 1,357 values in ThingsBoard's settings file are written so [own run: `yml.py`]. A server can still have another value, and that is why the file is named.
- **The program never fetches** (`README.md:69`). So it says "develop", and with it from when.
- **The date is no proof of freshness**, only of age. Of folders with 10 to 80 files 17 or 18 % had a commit within 30 days and 30 to 60 % within 90, in three projects [own run: `scratchpad/wksince/folder.py`; commits with more than 100 files left out].

**When git is asked.** Only when a branch of that project has moved (`moved_at`, `pkg/git/made.blood:32`) or the head of a page is another one. Never with every look, which comes each 20 seconds (`app/window.blood:296`). All values and places of one project go into one `git cat-file --batch`. In a worker.

**Reading the wiki.** With every look, also when the Wiki is not on the screen; today it is read only when it is (`pkg/wiki/wiki.blood:241`). Only files with another time or length, as `files.changed` does it (`pkg/files/changed.blood:15`); that function has to learn folders below the first.

**The head is kept out of the editor.** `Task.of` takes it off and `Task.raw` puts it back (`pkg/tasks/task.blood:53` and `:71`). Otherwise the first letter typed at the top would stand before `---`: a page opens with the caret at 0 (`pkg/wiki/wiki.blood:163`).

**Nothing is lost.** When you type while somebody writes the same file, their version is kept beside it, as built (`pkg/files/files.blood:9`). Later, lines that do not touch each other are joined with `blood/diff/merge3.blood`; on the same line yours stays and the other goes to `Wiki/Deleted`. The text you had seen goes to `Wiki/Deleted` when you leave a page that others changed.

**Where the code goes**
- A new package `diagram`, without rights: reads steps, lays them out, turns Blood's `Scene` into strokes and words, compares two diagrams. Wiki and chat both need it, and areas must not use each other (`app/borders_tests.blood:8`). `editor` draws it, so it gets a row of its own between `editor` and `look`.
- **Measuring letters.** Blood's layout wants a measure that changes nothing (`blood/mermaid/types.blood:427`), and the page can measure only through its view, which it changes (`blood/ui/view.blood:376`). So: first learn the width of each letter in the labels with the `Ruler` that exists (`pkg/editor/sheet.blood:38`), then give the layout that finished table. `Ruler` moves down to `look`.
- **Lay out once.** Blood keeps nothing: "each `layout` call lays out the whole diagram", and our page is broken anew for every picture on the screen (`pkg/editor/sheet.blood:2`). So the finished drawing is kept by its text, width and theme, like a picture in `editor.Album`.
- At most 256 strokes in one canvas (`blood/mermaid/README.md`): a large drawing is cut into several.
- `pkg/wiki`: head, decisions, the difference. `pkg/git`: the questions above, as a new `repo.Job`. `pkg/chat`: "Login changed" and "Login: picture". `app` hands them on.
- Each piece with a test beside it that fails when its rule is broken.

## 7. What the AI is asked, word for word

Few rules on purpose. "even the best frontier models only achieve 68% accuracy at the max density of 500 instructions" with a "bias towards earlier instructions" (arxiv.org/abs/2507.11538, "How Many Instructions Can LLMs Follow at Once?"). We are far below 500, so this only shows the direction. Nine rules became four; another one comes only when a trial shows a miss it would have caught.

**In `lead.md`**, a new part before "How work goes". Rule 6 there ("What the next person would have to find out again belongs into the wiki", `app/assistant.blood:142`) goes, because it asks for a retelling of code. In rule 2 "and `Wiki`" goes.

```
# The wiki

`Wiki/` says what the projects are for, what was decided, and why. The person reads it, so every page is short.

1. Before you hand out work, search `Wiki` for the folders it touches and read "Decided" on these pages. Tell the helper the decisions that apply, word for word, and that a test has to fail when one of them is broken.
2. When the person decides something that the code alone does not explain, write it under "Decided" at once, on the page that is there: the date, the decision, and their own words in quotes, exactly as they stand in this chat. Without words of theirs, name the commit or the ticket and add `(AI)`. Never change the words of an entry. One that is replaced is moved, indented, below the new one. Make a new page only when they ask for one or when the decision has no page.
3. When work has changed what a page says, correct the page before you answer, also when the work is still on a branch: only the sentences and steps that are not true any more. `checker` finds them; give it the pages together with the change. Then write the new commit behind each place in `about`.
4. When a decision was broken, begin your answer with it: the decision, its date, the file and the line. When you are not sure, say "not sure". Never say that all decisions are kept.
```

In "How you talk", two lines more:

```
- When you explain a page, link to the box you mean: `[Cards](Wiki/login.md#Cards)`. The program lights it.
- When an order of steps is easier to see than to read, put one Mermaid diagram into the answer, below a link to its page. The program shows it as one line that opens it large.
```

**In `checker.md`**, below the three questions:

```
When you are given pages of the wiki: name every sentence, step and decision on them that the code does not agree with, each with the file and the line, and the commit you read. Say nothing about those that agree. When you are asked to check a page without a change, list the steps from the code first, and open the page after that.
```

"The steps first, the page after" is there so that the page does not lead the reader [guess].

**In `AGENTS.md`**, the line about `Wiki/` becomes:

````
- `Wiki/`: pages about the projects. `Wiki/SUMMARY.md` holds their order. The form of a page:

  (here stands the file of section 6)

  `about`: the folders or files the page speaks of, each with the commit at which the code was read. One or two sentences. A diagram only when steps cross projects, or when the person asks for one: `sequenceDiagram` for who asks whom in which order, `flowchart` for a rule or for what consists of what. At most six parties or twelve boxes, else make two. In steps use only `participant`, `->>`, `-->>`, `Note`, `alt`, `else`, `opt`, `loop`, `end`. Numbers only under "Decided". A decision that is a setting links to its file, with the value: `[session.hours = 12](../Map/…)`. Any other links to the file it is about.
````

**The buttons** give the chat a question, as "Explain" and "Check" do in Changes (`pkg/changes/changes.blood:324`). You click, so you ask:

| Button | Words |
|---|---|
| Write the first page | `Write one page for the wiki: about the part of my projects that was changed most in the last weeks. Put under "Decided" what I decided about it in this chat, in my words. When there is nothing, leave that part out and ask me nothing.` |
| Check this page | `Check the page [Login](Wiki/login.md) against the code with "checker". Tell me what is not true any more, then correct it.` |
| `<-` on a box | your words, an empty line, `(Wiki/login.md#Cards)` |

**What the AI never does:** changes the words of a decision, writes a page for every project unasked, says that a page is true, says in your name what you did not say.
**What the program never does:** sends the AI a message by itself (`today.md`, section 7). A broken diagram waits for your `<-`.

## 8. The order to build

**0. Trials, before anything stands on them.**
- Section 9, first day. It needs no program.
- Blood's `mermaid` on Windows inside this program: read and place one flowchart of twelve boxes, draw it, look at it at 100 % and 150 %. Expected below 5 ms for the layout and 20 MB [guess]; write down what is measured. If it fails, step 1 is built with steps alone.
- `md`, `syntax`: only if step 1 uses them. Our own cutting of a line (`pkg/markdown/marks.blood:40`) already does bold, code and links with their places, so tables, quotes and italics are first added there.

**1. First version, useful alone, without any AI: pages that are drawn.** Tables, quotes, italics, struck words. Steps, then flowcharts. The light. Text below the picture. Broken text. Every page that is there today looks better on the same day, and so do Today and Tasks.

**2. The page moves with the work.** The texts of section 7, the head, the line under the title, "Login changed", the difference with "Put back", `<-`, the first page, "Check this page".

**3. Facts and explaining.** The decided value from the main line. "Login: picture" in the chat. Colours for Java and YAML. Joining lines of two writers.

**4. Later, each only after its own trial or need:**
- **A squash that landed.** When the files of the commit are the same in the main line, it is there, whatever git says about the commit. In merges of 2026, where the answer is known, the changed files were the same right after the merge in 178 of 195 (ThingsBoard), 92 of 136 (DSpace) and 111 of 215 (DSpace Angular) [own run: `landed.py`]. So it helps in half to nine of ten cases. Only if the person's projects squash.
- **A row in "Waiting for you" for a decided value that was lost.** See section 10.
- **Pages of commands** for work across repositories ("start both with test data"). The gain is unmeasured. Trial: ten orders that need the software running, five with such a page. If the commands until it runs fall by a third [choice], one sentence in `AGENTS.md` allows them.

## 9. The test that would prove the idea wrong

**The first day, without the program, four parts.** All limits are choices.

*A. Is there anything to keep?* Put section 7 into the three files. Ask the AI for the decisions of the last weeks from the chat: date, decision, your words. Go through them once.
- **Fewer than five with a reason in your own words: the idea is wrong.** Then "Decided" has nothing of its own to hold, and Wiki is a place that draws Markdown. Build step 1 and stop.
- One quote of ten that you did not write like that: quotes go, and entries link to the message instead.

*B. Does a page stay true?* This is the test written down earlier (wiki/context.md, question 2). Take a part with a long history, such as `dspace-api/src/main/java/org/dspace/authenticate` in the DSpace clone. Let the AI write the page at the commit before the last twenty that touch it. Give `checker` the page and each of the twenty, one after the other, and let the lead correct it. At the end somebody else compares page and code.
- More than one false sentence or step left: rule 3 does not hold, and a page shows its age in a louder way.
- More than three false alarms in twenty: `checker` reads only decisions, not sentences.

*C. Does work keep decisions?* Ten changes, three of them against a decision that stands on a page.
- Fewer than two of the three found, or more than one false alarm: rule 4 goes. Then only tests hold decisions.

*D. Can the AI write the pictures?* Twenty diagrams from real parts, ten of each kind, put on GitHub to see whether they are drawn. Then one small change to each.
- More than two broken: fewer forms are allowed. More than five where lines changed that had no reason to: the AI gets the box and its lines, not the page.

**After two weeks with the program**, count:

| Count | When it is bad | Then |
|---|---|---|
| pages you opened by yourself, not from the chat | fewer than three | Wiki goes out of the menu. Pages stay, reached from the chat and Search |
| "Login changed": how many were clicked | fewer than one in four | the line goes, the tree shows it |
| of the four rules, how often each was kept in ten orders | one kept fewer than seven times | it is rewritten or goes |
| "develop: 8, not 12" | never seen, or wrong once | never: the row of step 4 is dropped for good. Wrong: the comparison goes |
| the line under the title says "not in develop yet" though it is | two | the squash check of step 4 |

**The weakest point** is part A together with the first count. The person "barely looks" (foundation.md) and does not visit places out of duty. So everything the Wiki has to say comes to the chat first, and the page is where a click leads.

## 10. What the two readers found, and what became of it

23 points, some of them the same.

**Taken, nearly all by taking something away**

| Fault | Now |
|---|---|
| Nothing starts the step after the merge | gone. The page is corrected with the work. Their own repair is refused, see section 3 |
| "3 commits since" says nothing about the page | out of the title, behind the click |
| "Main line" is only as fresh as the last fetch | "develop", with "as fetched on" |
| Much machinery for values that rarely change (about 3 % of 801 keys in two years [reader]) | one comparison, no states. Gone: "not yet", "had it and lost it", following moved keys, one tie for each chart, the row in the menu |
| Links by words break when code is tidied up (10 % after two years [reader]) | gone. A decision without a setting links to its file and is watched by its test |
| "Order is what code cannot say" is false | the sentence is changed. The picture is called what it is, and most pages have none |
| Six pages on the first day | one |
| The chat becomes a wall | one line for each page. No picture, no rows of steps, no sentences there |
| The small picture rarely fits | gone. One drawing, on the page |
| "Proposed, not built" is wrong as soon as the page moves on | gone. "Compared with this page as it is now" is true on any day, and nothing has to be stored |
| "When an AI wrote" cannot be known | "Login changed", by nobody named. The wiki is read with every look |
| "Was 12, now 8. A. Lee" can name the wrong one | no name, no history, only the value now |
| Nine rules and more | four |
| A diagram goes back to the AI by itself (found by both) | gone. The page names the line, `<-` gives it |
| Many small behaviours | gone: the card on a resting link, typing on a lit box, Alt+Left |
| Bare numbers without a source | out, or marked [choice] |
| No proof for Mermaid and for "still" | section 4, with what is missing |
| No way to measure letters for a flowchart | a finished table, a kept drawing, a package below `editor` |
| The head lies in the text that is edited | it is taken off, as in Tasks |
| Not said when git is asked | when a branch or a head has changed |

**Refused, or only half taken**

- *Keep the corrected page aside until git shows the commit in the main line.* Reasons in section 3.
- *Leave the AI a note with `synthetic` and `resume: false`.* The door is there (`opencode/protocol/src/groups/session.ts`, `session.synthetic`). With the page corrected at once, there is nothing to tell.
- *Keep the row for "was 12, now 8" and count how often it comes.* By the reader's own numbers it comes about once in two years for 30 decisions. That is not worth a memory of old values and a new kind of row. The page shows the difference, the AI reads the decision before work, and a test says it before the merge, also to colleagues.
- *Begin the first page with the reasons found in commits.* Only 1 to 4 % of commits have a word of reason (section 1). The other count, that 18 to 72 % have a text below the title, says only that there is a text. The reasons are in what the person says, so the page begins there.
- *Keep the rows `+ Sign-in -> Cache` in the chat.* They would be a second form for the same thing. The sentence of the AI and one line to click are enough. If "Login changed" is not clicked, this comes back first.

**What this design itself cannot do**, and says so: it does not mark a sentence that became false through a colleague's change until somebody checks the page or works at that place. A mark that is right most of the time was not found in 12 rounds, and "Marks that are wrong or too many are ignored after a week" (wiki/context.md).

## 11. Left out on purpose

| | Why |
|---|---|
| wikis made for whole projects by themselves | overviews did not help the AI (section 1), and the person does not read them |
| marks on single sentences, review dates | wrong or too many; a date asks the person to tidy up |
| movement, stepping, autoplay | section 4 |
| drawing with the mouse, places set by hand | section 4 |
| typing in the cells of a drawn table | the text is one click away; a second editor inside the editor |
| state, class, ER and other diagrams | 17 of 161 in the count, 11 of them states. States come next if they are missed |
| the last run of a command, names of tests on pages | Changes and the chat show what ran |
| a dot or a number in the tree | one more thing that asks to be looked at |
| fetching | "It never fetches" (`README.md:69`) |

## 12. What changes elsewhere

- **Today and Tasks:** tables, quotes, italics and diagrams are drawn there too.
- **Chat:** two kinds of line, "Login changed" and "Login: picture". `About` holds a line number today (`pkg/chat/chat.blood:30`) and has to hold a place too.
- **Map and Changes:** nothing is asked of them. Links to them exist (`app/links.blood`).
- **Links:** an address with a box, `Wiki/login.md#Cards`, opens nothing today, because it has to end with `.md` (`app/links.blood:12`). It has to learn the part behind `#`.
- **`docs/STRUCTURE.md` and `app/borders_tests.blood`:** one row more, for `diagram`.
