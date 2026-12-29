# Council: Changes as a picture of git

> **Decision (2026-12-26):** Firda left the choice to the council's reasoning. Built is `tree` (picture A), newest at the bottom, close and far. The timed look of section 3 was not held, so that A reads best for Firda is not proven; the week of use after it is built has to show it.

Issue #208. One round, concluded on 26 December 2026. A critic then named nine faults in the first conclusion. This is the corrected one; section 9 says what became of each fault. The words of the person it answers are in `context.md` beside this file.

Proof words: **measured** (a script on real data, in node or a browser; all scripts are in the appendix), **source** (file and line, or a page with its date), **derived** (follows from what stands beside it), **choice** (a limit that somebody had to set), **guess**. Nothing in this file was run in Blood, so "it works in the program" is said nowhere.

---

## 1. The decision

**Is a picture of git a good idea for this page? Yes, if it is a picture of changes on branches and not of commits.** On Monday 21 December the 90 days before hold 667 commits on the four living branches of DSpace. They came in 281 landings, 152 of them by people. What one has to know of them is 59 things: 51 changes and 8 later ports (measured, `head.mjs`). The picture draws these 59.

**A list, a picture, or both? Both, in one page.** The middle of the recommended picture is a list of the changes in time. The lines in front of it say which branch has each of them. The side beside it says what has not landed, what lies only on this computer, and where Firda stands. The plain list with the same lines in front (`list`) comes close and is less work. So it is not turned down on paper: it is a candidate, and a look of a quarter of an hour decides (section 3).

**A canvas to roam in, as in Figma? No.** Only time grows here. Everything else fits the width, also on the morning with the most open branches: of 26, 24 are drawn and two are a number (measured, 20 April). So one travels along time, up and down, at two distances, and a click goes to a place. The one picture that needs the second direction is the family tree taken literally (`columns`). It is 1,626 to 3,170 points wide on a screen of 1,376.

**An own renderer? Yes, in the way the Map has one**: own drawing on the program's canvas. No new engine, and no third camera beside those of the Map and the board. The page scrolls like every list in the program.

### The standard path first

Shipped programs do this job with **a graph beside a list of commits, newest first, merges folded, and a panel for the opened one**: IntelliJ, GitKraken, Fork, Sublime Merge (section 5). Git's own words for it are `git log --graph` and `--first-parent`.

That path meets nearly all that was asked for: all branches, here and on the server, with author, date and words, and how they hang together. The first version of this record said more against it than is true. Two points are taken back:

- "718 rows, 13 changes on a screen" was the graph without folding. Folded, the same 90 days are 152 rows of landings by people (measured, 21 December), and 22 instead of 13 stand on a screen (test E23).
- "Parents above are impossible" is a limit of one command: `git log` refuses `--graph` together with `--reverse`. Jujutsu ships a graph the other way round, `jj log --reversed` (clone `jj-v0.38.0`, `cli/src/commands/log.rs:233`: "if args.reversed { Box::new(reverse_graph(forward_iter, |id| id)?").

**One thing is left: nothing joins the ports.** A fix that went to four branches is four rows. Drawn from the real repository with folded merges, the first screen of eight mornings holds 13 to 27 rows of landings, and these are only 5 to 12 different changes. The recommended picture holds 11 to 13 different changes close and 19 to 25 from far (M5). On 12 October 27 rows are 9 changes. One search on the web found no program that joins the copies of a change in its graph; that is no proof that none exists.

"Where did it land? For each change: which repo and which branch has it" is what Firda put down for this page (`context.md`). There the standard path fails. Whether that costs anything in daily use is not decided on paper either: the folded graph, with the same dots in front of it, stands in the look as the control (`graph`). If it does as well there as the others, nothing speaks against it any more (section 3, step 3).

---

## 2. The chosen design: branch lines with boxes, and the open work beside them

```
10 older    8_x  9_x  10_x main   Landed                                            Not landed yet

Tue 8 Dec    O----O----o---( )----[ > Disable OAI-PMH XML ...  port of Fri 4 Dec ]
             O----O----O----O-----[ Y Fix data handling in the HAL Browser       ]
             |    |    |    |     [   nwoodward  Tue 8 Dec 16:08  fix/main-hal.. ]
Wed 16 Dec   o----o----o----|-----[ # Released dspace-10.2, dspace-9.5, 8.6      ]--+  Open on the server
Fri 18 Dec 1 |    |    |    |                                                       |  [ unified-model-11_x               ]
------------------------------------- New since Fri 18 Dec 17:30 ----------------   |  Also on this computer
Sun 20 Dec 2 |    |    |    |                                                       +--: backport-10076-to-dspace-9_x     :
            ( )  ( )  ( )   O-----[ Y Use a readonly context for some GET ...    ]  |  You are here
             |    |    |    |     [   Toni Prieto  Sun 20 Dec 01:58  4 commits   ]  +--[ backport-10076-to-dspace-10_x    ]
            ( )  ( )   O----O-----[ Y Fix code flagged by Error Prone 2.53       ]     [ o Correct authorization cache .. ]
             |    |    |    |     [   bram-atmire  Sun 20 Dec 14:10              ]     [ : 4 files not committed          ]
```

`O` it landed there that day. `o` it is there since another day. `( )` looked up in the code and not there. The number beside a day is updates by robots. `: :` is only on this computer.

### Git from the ground, and what becomes of it

| Git has | What it means | In the picture |
|---|---|---|
| A commit: all files at one moment, with words | One step of work, seldom worth a look alone | Inside the opened change. A box only when it was made straight on a line |
| Its parents. The first is where one stood, the others are what was merged in | The chain of first parents is the branch's own story; the rest is what came to it | The upright line is that chain, and each step on it is one landing |
| A merge | A change that lands, or one line tied to another | A box with all its commits inside. A merge that changed no file, or that brings one line into another, has none |
| A branch: a name for one commit, and the name moves | Git does not know on which branch a commit was made | Read from where the names stand now, along first parents (N43, N52) |
| A branch of the server, as it stood at the last fetch | True as of "fetched today 09:26" | The header says when. Here and there are one line or one box; only the difference is said: "1 commit only here" |
| A worktree: a second folder with files of its own | Work that is easily forgotten | "Also on this computer", with its folder and what is not committed |
| A copy of a commit on another branch (cherry-pick) | Git has no link between the two | One row: joined by author and time of writing, by "(cherry picked from commit ...)", or by the words of the pull request, and then looked up in the code |
| A tag | A release | A thin row, and the mark by which a release branch is known |
| Two dates: written, and committed | The second is when it came to this branch | The day of a row is the second one. What is new goes by arrival and not by a date (see The opening) |

### How it reads

| Asked | Answer |
|---|---|
| What is a box? | One change on one day: all that one merge brought, or one commit made straight on a branch. On it: the words, the author, day and hour, the branch it came from, the number of commits, the facts. Its icon says which kind it is |
| What is an upright line? | A long-lived branch, followed along its first parents. Here and on the server it is one line. Its place and its colour do not change while the page is open |
| Which branches are lines, and when does a line end? | The main line, and every branch of a release: its name begins with `release` or `support`, or a release tag stands on it. A release line ends when it had no commit for 90 days **and** three newer ones exist. What ended is a number at the head of the lines, "10 older". A click there brings a line back, and a line that nobody needs can be put there by hand; the program remembers it for the project |
| Where does time run? | Down. The lower end is now. Newest on top is the same drawing turned round (`turn`). Firda picks one in the look; it does not become a setting |
| A fix on several release branches? | One box, with a dot on every line that has it. Large dot: it landed there that day. Small dot: it is there since another day. Half dot: a part of its lines is there, look at it. Ring: looked up in the code, not there. Nothing: not known, or not looked up yet |
| And when the port comes days later? | A thin row on that day: "port of Fri 4 Dec, now on 9_x, 8_x". The header counts it as a port and not as a change: "6 changes and 2 ports since Fri 9 Oct" |
| A release? | A thin row: "Released dspace-10.2, dspace-9.5, dspace-8.6" |
| A new release branch? | Its line begins with a curve at the change it was cut from (drawn: 29 May 2026) |
| Robots? | A small number beside the day, no row. Their open branches are one row together |
| Work that has not landed? | At the side: one box for a branch, in the order of the changes they were cut from, with title or name, author, day, and "from Thu 7 May, 63 behind". A line joins it to that change whenever that change is on the screen |
| Where am I? | In the lower corner of the side, always, in yellow: the branch, the last four own commits, "4 files not committed" |
| Only on this computer? | A dashed edge, and the words: "only on this computer", "1 commit only here", "2 files not committed" |
| Work that no branch has any more? | In the same place, with its last title: ""New timeout" and 1 more", and "in no branch any more". It opens like a branch, "Ask" gives the AI the id that brings it back, and a small x takes it away. Told only when the person wrote it, its branch does not go on with other commits, and more than half of its lines were added nowhere else ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/lost-commits); `pkg/git/unheld.blood`, #194) |
| What is new? | All below the line "New since Fri 18 Dec 17:30", in bold |
| Several repositories? | One time and one set of lines for all of them. A line of the same name is one upright line, and the name of the repository stands in each row. A click in the header shows one alone |
| All branches, here and on the server? | The lines, the open work, the older lines, and the button "27 branches" with a search, for those without a commit for 90 days. Together they are always all |
| And with 300 branches? | The lines stay few where a few releases are supported: 3 to 4 beside the main one in projects with 24 to 48 branches (M4). OpenMRS goes on with 14 releases at once; that many lines were not drawn. The side holds 21 open branches; the oldest beyond that are one line, "2 more, the newest from Sat 7 Feb", and a click on it opens the search. Drawn with 26 open and 59 in all; 300 is derived |
| Far, middle, close? | Far: rows of 26 points with title and author. Middle: boxes of 52 points. Close: the opened change at the side |

### It is no longer called a family tree

A family tree shows parent and child. Here the parent of a landed change is the one above it on its line. That is an order, not a drawn connection. An open branch has a drawn connection to its parent only while that parent is on the screen: when the page opens, for 34 % of the open branches close and for 50 % from far (measured on 247 mornings, M8). For the others the words say it, "from Thu 7 May, 63 behind", and the connection appears when one travels to that day. Firda's words "something like a family tree", taken literally, are met by `columns` only. That is why it was drawn, and why it stands in the look.

### The opening

The page opens at its lower end, which is now. When more is new than the screen holds, it opens at the first new change instead, as Slack opens at the first unread message, and the header says how much more lies below. "You are here" stands in its corner either way, so the checked-out commit is always in sight.

**What is new goes by arrival, not by date.** New is every commit that no branch had when Changes was last looked at. The program keeps that already ("The time alone is not enough: a commit from Monday can arrive on Wednesday", `repo.Seen`, `pkg/repo/repo.blood:177`). A new row stands below the line even when it was committed before it, with its own day beside it. That cannot break git's order: what arrives on a line comes after all that was there [derived; only a line that somebody rewrote can]. The drawings had to take the date of the landing, because the history does not keep when something was fetched. In DSpace the two are nearly the same: 144 of the 151 landings on `main` and 9_x since 22 September were made by the server itself (measured, `git log --first-parent --format=%cn`).

How often all that is new stands on the first screen (measured, one repository each time; backend: 247 working mornings from 12 January to 22 December 2026; ui: 119 mornings in April, May and September to December):

| Away for | backend: mornings with news | close | far | ui: mornings with news | close | far |
|---|---|---|---|---|---|---|
| 1 working day | 135 | 135 | 135 | 73 | 73 | 73 |
| 3 | 205 | 205 | 205 | 110 | 106 | 110 |
| 5, a week | 229 | 217 | 229 | 115 | 102 | 115 |
| 10, a holiday | 242 | 147 | 234 | 119 | 76 | 111 |

"139 of 140" in the first version was true for one day away and one repository only.

After two weeks away (29 May, last visit 15 May) 29 changes and 8 ports are new. The first screen holds 15 of these 37 rows close and 29 from far. The header says "22 more below" and "8 with a fact"; the first goes a screen down, the second to the next change with a fact, and "Ask" answers for all of them. The list design folds that morning into one line, "55 changes by 15 people" (`changes.md`, 2.4). The picture needs no folding for it: from far these two weeks are a little more than one screen.

### Clicks and keys

A click on a box opens the change at the side; on an open branch, its commits. Pointing at a dot says it in words, with the day and the commit. "Here" goes back to the opening. The name of a line opens Compare (`changes.md`, 2.9), for "what does main have that 9_x has not". The wheel and a pull on the empty ground travel; Ctrl with the wheel, `+` and `-` change the distance (as in FigJam, M10). Up and Down go from change to change, Left and Right to the side and back, Enter opens, Esc closes, End is now.

Nothing moves by itself. A commit that arrives while the page is open waits behind "Show" (`changes.md`, section 3). A mark may appear at its place when the look-up is done; nothing changes its place.

### Colour and icons

A colour is a line, everywhere: the line, its dots, the left edge of a box, the connection of an open branch. Yellow is you. Purple is new, and buttons. Red stays for one thing, "still calls" (`changes.md`, "No red but one"). An icon says the kind of a change (merged branch, commit straight on a line, port, release) or a fact (migration, access rule, test deleted, test off, endpoint changed or gone). Close it stands with its word; from far the word comes when it is pointed at. On the light ground the program already darkens every weak colour to 4.5 to 1 (`told_apart`, `pkg/look/theme.blood:149`); orange and blue have to join its tones.

### The opened change

It takes the place of the side, for all four pictures alike:

1. **Where it is**, one line for each branch with the same dot and the words: "there since Fri 9 Oct"; "there, 61 of 69 lines"; "check, 13 of 25 lines are there" and "not there, 0 of 4 lines", these two with "Port". When somebody changed the code again later, it says that too: "there since Thu 28 May, 0 of 25 lines still stand" is what stands for "Undo partial/flawed 7.6.7 release".
2. **The commit says**, then **the facts with their proof** (file and changed line), the commits, the files (`changes.md`, section 5).
3. "Ask" and "Show on the map" at its top.

"You are here" stays in its corner as one line, with its connection.

### The parts, and what each is for

A part that serves nothing was removed.

| Part | Serves | Proof |
|---|---|---|
| **The reading**: every line walked by itself along first parents; a merge with the files of its first parent brings nothing; one row for a change and a day; rows taken from the lines in git's order | "Where did it land"; a count of what is new that is true | measured: 75,928 landings, each in exactly one row; 0 of 41,649 neighbours against git's order (M1). Today's reading follows the branches one after another (`pkg/repo/gather.blood`) and loses 7 of 76, 4 of 73 and 5 of 68 landings of the release branches (E11) |
| **Which branch is a line, and when it ends** | The right lines stand there; a quiet release that is still in use stays | measured on four projects over two years, with its price (M4); DSpace itself: "we only support the last three major releases" (groups.google.com/g/dspace-community/c/81EHHJrZgqE, 18 December 2025) |
| **The dots** | "Which branch has it", in one look | measured: 734 of 735 dots have at least a part of the change on that line, 706 have 85 % of its lines or more (M3) |
| **The look-up in the code** of empty and half places on the screen, after the page is drawn | "Which of it is not on 9_x" can be answered at all | measured: without it 143 of 622 empty places mislead, 23 % (M3); cost in M7 |
| **The box** | "a tree with a box and commit message", "the date, branch, author", "usefull icons" | drawn on 13 real mornings; 12 to 16 whole changes on a screen, 127 of 702 titles cut (M5) |
| **The thin row** of a port or a release | A port is news and must not be missed; a release is not a change | measured: 71 of 325 new rows of the year are ports (M2) |
| **Robots as a number beside the day** | They are many and nobody reads them, yet they are not hidden | measured: on 12 October they fill the first screen of the usual graph, with 0 of 19 new landings in sight (M5) |
| **The side that stays**: open on the server, also on this computer, you are here | "literally can see all branch, remote and local"; "it always zoom at our own current projects current commit"; what must not be forgotten | drawn; all 9 to 21 open branches in sight on all eight mornings, where the list shows 5 to 12 of them (M5) |
| **Connections**, only to what is on the screen | How open work hangs on what landed, without long lines through the picture | measured: 34 and 50 % at the opening (M8) |
| **The opening** at the lower end, or at the first new change | What came is the first thing one sees, also after a holiday | measured, table above (M2) |
| **"New since"** as one line across, and the count in the header, changes and ports apart | What came since the last visit, counted once | drawn; 254 changes and 71 ports in the year (M2) |
| **Two distances** | A day in detail and two weeks on a screen, without a second page | measured: 12 to 16 and 25 to 29 whole changes (M5) |
| **The opened change at the side** | All that answers with words; "Port" and "Ask" | taken over from `changes.md`, section 5; drawn in all four pictures |
| **One upright line for one name in two repositories** | Backend and ui of one release are one thing | drawn (24 June, both repositories): five lines and not ten |
| **The header**: projects, branches, Here, when it was fetched, with a fact, Ask | Quiet branches; whether "nothing new" can be believed; the one question for all of it | taken over from `changes.md`, sections 2 and 3; the menu of branches exists (`pkg/changes/menu.blood:42`) |

### What it takes from whom

- Family tree on rails (debate, established camp): lines at the left, open work at the right, two distances.
- Boxes beside the branch lines (debate, novel camp): rows, and dots that only ever say "has it".
- One reading of git, and "mend the reading first" (both camps): the ground it stands on.
- `est2-1`: colour, icons, the own place in sight at the opening. `est3-1`: a port joins a row only when the order stays right. `est2-3`: the opened change beside the picture. `nov1-1`: two fixed distances. `nov2-1`: that git reaches a commit does not mean the branch has the change.
- The standard path: folding along first parents, a panel beside the graph, one colour for a line.
- New from the conclusion, after drawing and after the critic: the side that stays, the opening at the first new change, when a line ends, one line for one name, robots as a number, the look-up drawn as rings, "still stand".

### What was left out, and why

- **A free canvas with its own camera.** Nothing needs the second direction, and people get lost in empty zoomable space (E31).
- **A distance without words** (weeks, years). Nobody showed a question that it answers. The Plastic book says of its own: "You'll never use that zoom level".
- **Connections to parents that are not on the screen.** They would be lines that go nowhere; the words say it.
- **Faces or initials.** The name stands in words.
- **"Missing" for a place that was not looked up.** It was wrong too often.
- **A setting for the direction of time**, and one for the 90 days. One of each, chosen by the look and by measurement.
- **Time drawn to scale.** Users of GitUp call it a failure (#947); Plastic dropped its calendar axis.

---
## 3. What has to be decided by looking

Three candidates and one control. One script draws all four from the same reading of the same folders (appendix), so they differ only in the picture.

1. **`tree`**, the branch lines with boxes and the open work beside them (recommended). Close, far, and turned with the newest on top.
2. **`columns`**, the family tree taken literally: every line a column of boxes, a port as a box "the same, 03:52" on its own line, open branches as columns that hang from their change, own commits as boxes.
3. **`list`**, the list with the same lines in front, newest on top, open branches among the changes, "You are here" as its first row.
4. **`graph`**, the control: the usual graph, newest on top, merges folded, with our titles, without robots, and with the same dots in front. That is more than the shipped ones in section 5 give.

### What the drawings already say

One screen of 1,376 x 1,040 points, 940 of them for the picture. Mornings in this order: 14 April, 4 August, 18 August, 3 September, 3 March, 18 May, 23 June, 12 October (M5).

| | different changes on the screen | rows of changes | open branches in sight | titles cut, on the whole sheet | width in points |
|---|---|---|---|---|---|
| `tree`, close | 12, 11, 12, 12, 12, 13, 11, 12 | 12, 15, 14, 16, 14, 15, 13, 14 | all of 21, 14, 15, 14, 10, 17, 9, 9 | 127 of 702 | 1,376 |
| `tree`, far | 25, 19, 21, 23, 24, 25, 21, 22 | 26, 25, 26, 28, 28, 29, 25, 27 | all of 21, 14, 15, 14, 10, 17, 9, 9 | 156 of 702 | 1,376 |
| `columns` | 10, 7, 9, 8, 8, 8, 7, 6 | 10, 9, 9, 9, 10, 9, 8, 8 | 2/21, 1/14, 1/15, 4/14, 1/10, 3/17, 1/9, 2/9 | 218 of 702 | 1,626 to 3,170 |
| `list` | 19, 14, 16, 16, 20, 18, 18, 20 | 19, 19, 19, 20, 22, 20, 21, 24 | 10/21, 11/14, 12/15, 11/14, 7/10, 11/17, 6/9, 5/9 | 46 of 702 | 1,376 |
| `graph` | 8, 5, 9, 5, 12, 6, 8, 9 | 15, 17, 22, 13, 21, 19, 20, 27 | 8/21, 8/14, 9/15, 8/14, 1/10, 7/17, 4/9, 4/9 | 17 of 1,427 | 1,376 |

- `tree` from far shows the most changes at once and all the open work beside them, but only title and author in a row, and it cuts most titles after `columns`.
- `list` shows fewer changes, and only about two of three open branches, because they stand between the changes. But each of its rows also has the branch and the hour, and it cuts the fewest titles. **So "it holds as many changes as the best list" is withdrawn; both can be better, each at something else.**
- `columns` looks most like a family tree. It holds the fewest changes, and of 9 to 21 open branches 1 to 4 are on the screen.
- `graph` shows the most rows and the fewest different changes.

### The look

**What is real.** Each picture reads a real folder with git, as the program would. Real are all commits, the tags, the branches on the server (as far as later merges and today's server show them), and the own branches of the person in whose place Firda stands. Staged, because git does not keep it: which of the own commits are not pushed yet, which branch lies in a second worktree, and which files are not committed (they are the files that person really committed next). `stage.mjs` makes such a folder in 2 seconds. Firda is told this before the look.

**The mornings.** Eight different ones, so that no picture is helped by memory: every picture gets a calm and a busy one. The pair of `tree` has the most new rows (14) and the most open branches (31), so the recommended picture is not favoured. The order was drawn by lot, and the second half runs the other way round:

| | picture | morning | in the place of | new, open |
|---|---|---|---|---|
| 1 | `list` | 18 August | bram-atmire | 3, 15 |
| 2 | `columns` | 4 August | Tina Schoenborn | 3, 14 |
| 3 | `tree` | 3 September | Kim Shepherd | 6, 14 |
| 4 | `graph` | 14 April | AdamF42 | 4, 21 |
| 5 | `graph` | 12 October | bram-atmire | 8, 9 |
| 6 | `tree` | 18 May | Kim Shepherd | 8, 17 |
| 7 | `columns` | 23 June | Tim Donohue | 6, 9 |
| 8 | `list` | 3 March | Quasipoint | 9, 10 |

**Three questions for each, with a clock.** The right answers come from `answers.mjs` and are written down before the look (in the appendix):

- **A.** Which of the new changes is not on the release branch that is named? (Where did it land)
- **B.** What is not on the server yet? (Only on this computer)
- **C.** Which change was your branch cut from, and how many came on its line since? (Where am I)

**Then all four side by side**, on one and the same Monday 21 December: close, far, turned round, and with an opened change. Two questions, without a clock: which one stays open all day, and shall the newest stand below or on top?

It takes about a quarter of an hour [guess].

### What the measurement must show

A picture has six answers. The steps are taken in this order; the second one only takes pictures out. The limits are [choice]: it is one person and two mornings for each picture, so only a clear difference counts. The time on A is divided by the number of new changes of that morning, because the mornings have 3 to 9 of them.

| | The look shows | Then |
|---|---|---|
| 1 | Every picture has more than two wrong answers of six | None is built. A second round starts from these errors |
| 2 | A picture has two or more wrong answers more than the best one, or takes 1.5 times as long on A as the quickest | That picture is out, `tree` like any other |
| 3 | `graph` is still in | The standard path has failed at nothing. It is built, with our dots in front, unless Firda would rather keep one of the others open all day. (Firda's rule: build what ships "unless a demo shows it fails a stated constraint") |
| 4 | `graph` is out | Of those still in, the one that Firda would keep open. If they like them alike: `list`, the least to build, with no side, no connections and no second distance |

If `columns` wins, it becomes the close distance, and `tree` from far stays for the overview; that open branches are off the screen is then a known price.

**Needed whichever wins, and first to build**: the reading of git, the rule for lines, the look-up in the code, the opened change. All four pictures stand on them.

---

## 4. What the conclusion measured itself

All scripts are in the appendix with their commands. Data: DSpace (backend, 28,184 commits up to 23 December 2026, 24 branches) and DSpace-Angular (ui), both cloned with files; for M4 also Spring Boot, Keycloak and OpenMRS. Largest run: 793 MB and 115 seconds.

**M1. Rows and order.** `mornings.mjs`, each morning with the lines as they were then.

| | backend, 247 mornings | ui, 119 mornings |
|---|---|---|
| landings of the 90 days before | 75,928 | 34,451 |
| without a row, or in two rows | 0 | 0 |
| neighbours on a line, releases counted too | 41,649 | 14,361 |
| of them against git's order | 0 | 0 |
| a later day above an earlier one | 0 | 0 |
| rows of people | 48 to 129, middle 70 | |

The test finds the fault when it is there: with rows sorted by the hour of their first landing, 72 of 2,251 neighbours are wrong (1 to 22 December). The first version said "never wrong" after it had left out robots and releases; counted, it was wrong on 26 of 62 mornings. Now a row is taken from the lines only when it is next on all of them, releases of a day are taken together, and robots are a number and have no place in the order.

**M2. The opening.** The table is in section 2. New in the year, with one working day between the visits: 254 changes and 71 ports, at most 11 rows a morning; after ten working days at most 37. Whole changes on the first screen: close 12 to 17, middle 14; far 21 to 30, middle 27.

**M3. Can a dot be believed?** `content.mjs`: 424 changes of six mornings (their 90 days overlap), each on every other line, against its lines of code there. Limits as in `docs/design/where-did-it-land.md`: 85 % of the lines or more is there, 25 to 85 is check, less is not there.

| The picture says, from the commits | there | check | not there |
|---|---|---|---|
| large dot (462) | 442 | 20 | 0 |
| small dot (273) | 264 | 8 | 1 |
| half dot (65) | 45 | 20 | 0 |
| nothing (622) | **57** | **86** | 479 |

So a dot says "it landed there", and 734 of 735 times at least a part of it still stands; for 29 of 735 (4 %) somebody changed the code again, and the opened change says how many lines still stand. "107 of 107" in the first version was one morning. An empty place cannot be believed: 143 of 622 (23 %) mislead. That is why empty and half places are looked up and then drawn as a dot, a half dot or a ring.

Known cases, read again: "Harden ORCID authentication", 4 December, had three half dots; looked up it is 69 of 69, 69 of 69 and 61 of 69 lines, three small dots. `b789bf2d` (46 commits) is a large dot on `main` and three rings on 14 April (25, 27 and 30 of 6,316 lines). "Fix XPath injection", 4 December, stays a half dot on `main` and 10_x (21 of 46 lines). `caabbb95`, another title on every branch, is one row on four lines. `244c8a06`, a merge that changes no file, has no row.

**M4. Which branch is a line, and when does it end?** `lines.mjs`: four public projects, month by month from three years ago to one year ago, 25 points each. Only commits by people count, which is stricter than in the drawings, where any commit keeps a line. "Wrong" is a line that was dropped although people worked on it again within a year. "Idle" is a line that was shown although nobody worked on it for a year.

| A line ends when | DSpace | Spring Boot | Keycloak | OpenMRS |
|---|---|---|---|---|
| 90 days without a commit | wrong 0 of 225, idle 0 of 42 | 0 of 376, 13 of 59 | 0 of 132, 20 of 79 | **29 of 272**, 3 of 74 |
| it is not one of the newest three | 0 of 192, 33 of 75 | 0 of 360, 29 of 75 | **10 of 136**, 26 of 75 | **25 of 271**, 0 of 75 |
| **both (chosen)** | 0 of 192, 33 of 75 | 0 of 359, 30 of 76 | 0 of 118, 34 of 93 | 16 of 259, 3 of 87 |
| lines beside the main one, then and today | 3, 3 | 3 to 4, 3 | 3 to 4, 4 | 3 to 5, **14** |

What the numbers say, and what they do not. The chosen rule is nowhere wrong more often than the other two, and on OpenMRS, which goes on with many old releases, clearly less. But on DSpace, Spring Boot and Keycloak the 90 days alone were never wrong either (0 of 733), and they show fewer idle lines. The price of the chosen rule is real: in DSpace `6_x` stood there for 19 of the 25 months and `5_x` for 14, although the project had ended both ("Support for DSpace 5 and 6 is ending in 2023", title of a page at wiki.lyrasis.org).

It is chosen all the same, because the two mistakes are not equal [choice]. A line too many costs 34 points of width and says nothing false. A line too few hides a release that may still be in use, and "is the fix there?" is asked of a quiet release too. DSpace counts in the same way: "we only support the last three major releases of DSpace" (18 December 2025). And the rule can be corrected by hand in both directions. If the extra lines disturb, the 90 days alone are the rule to go back to. How many releases get fixes at the same time at Firda's work is question 3 of section 12.

The line that stood still: `dspace-7_x` had its last commit on 27 May 2026, and 10.0 came a day later; from then on, says the same message, 7.6.x is "end-of-life". On 18 August it is still a line. On 12 October and 21 December it is one of "10 older" at the head. The 90 days alone give the same here.

The first version found four lines by the tag and by the last 90 days, and its own test demanded something else. That was the contradiction; there is one rule now. Names: `hotfix` leaves the rule of `changes.md`, 3.1, because `hotfix/1234-null-check` would become a line; a hotfix branch with a release of its own is found by its tag. Names that end in a version are no rule at all: on the four projects they pick 2, 7, 5 and 9 branches that are none, of robots and for work (first conclusion). Lines at some time were 13 of 24 branches, 21 of 33, 16 of 48 and 16 of 93.

**M4 again, with the names (2026-12-27, #301).** The program now knows a release by one rule for the wiki and for Changes, `is_release` in `pkg/repo/releases.blood`. The count above was repeated with it, on the same four projects and the same months. The old rule gave the last row of the table again, number by number.

| Both (chosen), a line is told by | DSpace | Spring Boot | Keycloak | OpenMRS |
|---|---|---|---|---|
| `release…`, `support…` or a tag, as above | wrong 0 of 192 | 0 of 359 | 0 of 118 | 16 of 259 |
| **the names of `is_release`, or a tag** | 0 of 200, idle 25 of 75 | 0 of 387, 27 of 76 | 0 of 118, 34 of 93 | 17 of 334, 3 of 92 |
| branches that were lines at some time, before and now | 13, 13 | 21, 23 | 16, 16 | 16, 19 |

It drops a line too early as rarely as before (17 of 334 is 5.1 %, 16 of 259 was 6.2 %), and it finds `4.2.x` in Spring Boot, which has no release tag yet. All branches that are new in it are lines of a version (`1.0.x`, `2.8.x`), none is work or a robot's. This is no return to "names that end in a version": `fix-1.2.3` is work, a word before a version counts only when the version ends with `x`.

**M5. The five pictures.** `sh shot.sh <picture> <morning>`; the table is in section 3. "Different changes" counts a change once, however many rows it has on the screen: 27 rows of `graph` on 12 October are 9 changes, 19 rows on 18 May are 6. All new rows are on the first screen everywhere, but for 1 of 20 in `graph` on 18 May; the own place too, but for `graph` on 3 March. With the updates of robots left in, as in shipped graphs, the first screen of `graph` on 12 October has 0 of 19 new landings.

Two handicaps of the yardstick were found and removed: a whole row for each name of a day (the critic) and a row for each open branch of a robot (the chair; eight rows on 4 August).

**M6. The same reading from a real folder.** `same.mjs`: on 13 mornings (14 folders) a folder that is read with git alone gives the same rows, marks and titles as the rebuilt morning. One reading takes 1.3 to 1.6 s for the backend and 0.8 s for the ui, in node.

**M7. The look-up.** One screen from far has 19 to 73 empty or half places. In the backend they take 0.1 to 1 s with two git processes for a dozen changes. In the ui 73 places took 6 s, because two changes touch 37 files of translations. So the look-up runs after the page is drawn, one change at a time, and a result is kept by the commit and the tip of the line. The cost in the first version (225 ms and 1,896 files for 12 changes) was too high: `git diff-tree --stdin -m --first-parent` compares a merge with every parent. One line "commit parent" on its input compares with that parent only (git-diff-tree, "--stdin").

**M8. Open work.** Backend: 1 to 24 open branches of people on a morning, middle 11; on 2 of 247 mornings there are more than the 21 that fit, and then the oldest are a line, "2 more, the newest from Sat 7 Feb". 2,326 of 2,688 (87 %) were cut from a change of the last 90 days. Joined to it by a line when the page opens: 917 (34 %) close, 1,354 (50 %) far. ui: up to 25 open, more than 21 on 15 of 119 mornings; 1,380 of 1,609 (86 %); joined 482 (30 %) and 803 (50 %).

**M9. Strokes.** At most 237 strokes and dots on a screen (`tree two far`, both repositories), 210 with one. Blood takes 256 in one canvas and counts the rest as dropped (`pkg/ui/canvas.blood:235`). That is close. A dot can be a rectangle with round corners instead (`radius`, `pkg/ui/gpu/paint_rect.blood:19`), and then only lines, guides and connections count [derived, not run].

**M10. The wheel.** FigJam: "Scroll to pan up and down", "Hold down ⌘ Command (Mac) or Ctrl (Windows) and scroll the mouse wheel up to zoom in, or down to zoom out." (help.figma.com, "Pan and zoom in FigJam", read 26 December 2026, no date on the page). The Map does it the other way with a mouse (`pkg/map/keys.blood:28`). Changes follows FigJam and every list in the program.

---

## 5. How shipped programs draw git, and what people say

Collected by the council and confirmed by its checkers; the rows marked * were read again or added for this conclusion.

| Program | How | What was taken or avoided |
|---|---|---|
| IntelliJ, Log tab (jetbrains.com/help/idea/log-tab.html, 8 December 2026) | Graph beside a list, "First Parent", "No Merges", "Collapse Linear Branches", long edges cut to an arrow, a stripe of colour for each repository, "Not Cherry-Picked Commits" for two branches | Folding, short connections, colour as a line. It marks what was not ported, for one pair of branches at a time |
| Sublime Merge * (changelog at sublimemerge.com/download, build 1070, 10 October 2018) | "Merge commits are now folded by default; click on their icon to unfold" | One row for a merge. This is the standard that the control `graph` is drawn after |
| Fork (fork.dev/blog/posts/collapsible-graph, 3 August 2020), GitKraken | Collapsible graph; Hide, Solo, Smart Branch Visibility. A wish at GitKraken asks to "Hide merged commits" (feedback 230452) * | A filter is needed as soon as there are many branches |
| Jujutsu * (v0.38.0, `cli/src/commands/log.rs:233`) | `jj log --reversed` draws the graph with the newest below | Parents above can be drawn; git's own command only does not do it |
| GitHub, network graph | Sideways, at most 100 branches. Users: "maybe make it vertical rather than horizontal?", "the graph only uses a tiny bit", "without having to scroll indefinitely" (github.com/orgs/community/discussions/40469) | Not sideways |
| Plastic SCM / Unity, Branch Explorer | The sideways canvas that ships, for about 280,000 changesets; has "Only relevant"; dropped its calendar axis (clone `uvcs-desktop-client-v0.3.9`, `docs/features/branch-explorer.md:12`) | A canvas works for large repositories, with a filter. Its own book on the far view: "You'll never use that zoom level" |
| Team Foundation, Track Changeset (learn.microsoft.com, "View where and when changesets have been merged", updated 7 May 2026) | One change on a picture of all branches, coloured where it was merged | The nearest thing to "where did it land", for one change at a time |
| `git show-branch`, PostgreSQL `git_changelog`, Gerrit "Cherry Picks" | A column for each branch; the same message within 24 hours is one entry; a list of the ports of one change | Joining by the message is an old practice; so are columns with marks |
| Slack * (slack.com/help/articles/360000411963) | "Start me where I left off, and mark the channel read (default)", "The initial point of focus will be the first unread message" | Where the page opens after some days away |
| Jujutsu, Sapling | Show only what concerns you. Sapling users: "ISL hides branches for no reason" (#1212) | Say how many are hidden, and where they are |

What people say fails: a lane for every branch (Git Graph #207, 58 votes for "Persistent Branches get a dedicated column"; roga #180, "in a repository with many agents working, each worktree's branch adds a lane"); all branches at once (GitHub Desktop #9452, 299 votes: "Showing all branches is confusing and overwhelming"); not finding oneself (VS Code #345145: the own commit "appeared 20th, below 19 commits"); dots without words (GitUp #355); a true scale of time (GitUp #947); diagrams that look fantastic but "get in the way of actually getting work done" (news.ycombinator.com/item?id=34492679, 23 January 2023); no mark for cherry-picks (Git Extensions #5761).

Research: people get lost in empty zoomable space (Jul and Furnas, UIST 1998; Hornbæk and others, TOCHI 2002: at least 6 of 32 people). Overviews with another form were slower (Cockburn and others, 2008). Windows, "Semantic zoom": layout and direction must not change with the distance.

Not studied from a source: SourceTree, git-cola, gitGraph, subway-map tools. One search on the web for a graph that joins the copies of a cherry-picked commit across release branches found none *.

---

## 6. Rounds

There was one round. It was not repeated; a critic read its conclusion, and the conclusion was corrected.

**What was proposed.** Six agents, half for established ways and half for new ones, made 17 proposals. Two were flawed in the check (`est1-1`, `nov1-3`), the others sound with guesses.

**What the tests did.** 97 claims were tested by agents that did not see the proposers' proofs. The heaviest loss was the common one: in every picture, both "a dot means it has it" and "a gap means it is missing" were wrong at times (E1, N1).

**What the debate changed.** Both camps came to nearly the same picture. Established: a family tree on rails. Novel: boxes beside the branch lines, with a mark that asks one way only. Both agreed that the program's reading of git has to be mended first, and both took back their numbers against the canvas, because they had drawn it badly (4 and 5 boxes; done well it shows 20 to 23).

**What the first conclusion changed, after drawing it.** Releases of a day are one row (seven of ten boxes on 16 December were words of the release tool). A day begins below the changes and not below the open work. Rows follow the order of the lines. Six and later four own commits, then a number (one branch with 60 commits filled 1,600 points). The working copy stands at the lower end (with the page centred on an old checkout, the news had been in sight on 9 of 49 mornings only). The icon tells the kind of change.

**What the critic changed.** Nine faults, one of them true only in part; section 9 has each with its proof. The big ones: the yardstick was drawn with a handicap; the order was not "never wrong"; the rule for the end of a line contradicted its own test; "family tree" promised what the picture does not show; the case against the standard path was overstated.

**What the correction itself found**, by drawing again from real folders:

| Seen or measured | Changed |
|---|---|
| Robots take the first screen on a busy day, and their rows have no true place in the order | They are a number beside the day |
| The open work stood beside its day and went off the screen with it | The side stays, and only time moves; lines go to the changes that are in sight |
| After a week away the lower end hides what came first | The page opens at the first new change when more is new than fits |
| Two repositories gave ten lines | A line of the same name is one upright line |
| "It landed there" was read as "its lines are there" (4 % are not) | The opened change says how many lines still stand |
| The look-up compared merges with every parent: slow, and wrong facts | One parent for each commit |
| The list had a row for each open branch of a robot | One row, as in the other pictures |
| An opened change hid the own place in `columns` | One line stays in the corner in every picture where it would be hidden |

**What the measurement must show before there is another round.** A second round runs only when every picture has more than two wrong answers of six in the look, or Firda rejects all of them. It then starts from those answers and times. If one picture passes, there is no second round.

---

## 7. The independent tests

One line for each claim, shortened by the chair. The scope that was claimed and the scope that was tested are both DSpace, 90 days, unless the line names another. All were run as scripts in node or a browser, none in Blood. Holds: true as claimed. Narrowed: true only as the line says. Struck: false. Nothing in the decision stands on a struck claim; a narrowed one is used only as narrowed.

### Of the established camp

| | Claim | Scope beyond DSpace, 90 days | Result |
|---|---|---|---|
| E1 | A dot means the branch has it, a gap that it has not | all pictures; 216 places tested | **Struck.** 7 false dots, 7 false gaps. `b789bf2d` had dots on 9_x and 8_x with 0 % of 6,150 lines there |
| E2 | A port is never a second box (`est2-1`) | | **Struck.** 11 rows with ports only |
| E3 | Joined ports agree in 29 of 29 cases | | **Struck.** 51 of 51 and 53 of 53, but only with "[Port ...]" cut from the title |
| E4 | The XPath fix is the breaking test (`est1-1`) | | **Struck.** Its row has 9_x and 8_x only |
| E5 | 46 named ports are found | | Narrowed: 46 of 46 in two steps, "26 by the first" not reproduced |
| E6 | Joining by title can join what is no port | | Holds |
| E7 | 176 places against 81 | | Narrowed: 181 to 188 against 95, some false |
| E8 | 45 of 145 gaps are false | | **Struck.** 5 of 135 to 163 |
| E9 | Reading the whole history is cheap | 28,184 commits | Narrowed: 0.3 s for git; Blood not tested, the program stops at 5,000 |
| E10 | "git contains" cannot be used for "has it" | whole history | Holds. 6 of 6 tag merges change no file, 40 of 43 in all history |
| E11 | Today's reading loses landings of release branches; lines first mends it | | Holds. 7 of 76, 4 of 73, 5 of 68 lost; then none |
| E12 | 24 branches become 4 lines (`est3-1`) | | **Struck.** The written rule gives 1 |
| E13 | 109 changes | | Narrowed: 106 to 119, by people 57 to 68 |
| E14 | Widths of the usual graph | | Holds |
| E15 | The newest 33 commits are 6 changes | | Narrowed: 7 by date, 17 in topological order |
| E16 | Spring Boot: 787 landings | Spring Boot | Narrowed: about 790, 649 changes; its dots not checked |
| E17 | There is room for 8, for 30 lines | derived | Narrowed: Blood has no slanted text |
| E18 | Seen "at a glance" | | Cannot be tested without Firda |
| E19 | Canvases ship for large repositories | the market | Narrowed: with a filter |
| E20 | 25 changes on a screen of the canvas (`est1-2`) | | Narrowed: 23 whole, 8 cut |
| E21 | Ports arrive within a day | | Holds. 70 of 78 |
| E22 | Reading is slower on a canvas | | Cannot be tested here |
| E23 | 121 rows become 62, 22 changes on a screen (`est1-3`) | | Holds |
| E24 | The width does not grow (`est2-1`) | | Narrowed: long lines still add width |
| E25 | 12 boxes, 25 rows on a screen | | Cannot be tested, no drawing given |
| E26 | Blood has all the drawing it needs | Blood | Not run; source only |
| E27 | 256 strokes in one canvas | Blood | Not run; source: `CTX_STROKES`, more are counted as dropped |
| E28 | The icons exist | Windows symbols | Narrowed: no cloud, laptop, shield, database, branch; they have to be drawn |
| E29 | The Map's camera can be used again | the program | Narrowed: it must move below the areas first |
| E30 | Numbers of `est2-2` | | Cannot be tested |
| E31 | People get lost in empty zoomable space | two studies | Holds |
| E32 | A canvas needs a filter | | Narrowed |
| E33 | Team Foundation colours the branches that have a change | | Holds |
| E34 | "6 on main and not on 10_x" (`est2-3`) | | **Struck.** 5 |
| E35 | 82 rows, about 3,550 points (`est3-1`) | | Holds |
| E36 | A port with its own row keeps the order | | Holds |
| E37 | The second key adds joins | | Narrowed: 8 or 17 |
| E38 | Titles fit beside 4 and 7 lines | | Narrowed |
| E39 | Two repositories stay calm | | Cannot be tested |
| E40 | Titles cut in boxes on lines (`est3-2`) | | Narrowed: 60 to 73 % with four columns |
| E41 | Sideways lanes (`est3-3`) | | Narrowed: at most 6 places, 11 to 18 screens; the complaints are real |
| E42 | The usual graph as a base | | Narrowed: fails for ports and for parents above. The chair: only the ports are left, section 1 |

### Of the novel camp

| | Claim | Scope beyond DSpace, 90 days | Result |
|---|---|---|---|
| N1 | Marks and gaps can be read as they stand | 90 to 730 days | **Struck.** Of 59 gaps 8 were there and 20 partly. With older changes false gaps grow: 0 of 95, 0 of 158, 220 of 603, 758 of 1,440 |
| N2 | 299 landings, 73 rows, 61 people | | Narrowed: 299; 74 to 77; 67 to 70 |
| N3 | Counts on a screen (`nov1`) | | Cannot be tested |
| N4 | OpenMRS as the hard case | OpenMRS | Narrowed |
| N5 | One rule finds the lines | three projects | Narrowed: taken literally it gives 35 lines in OpenMRS |
| N6 | Keys that join ports | DSpace, OpenMRS, Keycloak | Narrowed: 1,449 of 1,455, 513 of 539, 482 of 1,398; there author and title find 855 |
| N7 | The looser key is seldom wrong | | Narrowed: none shown to be wrong |
| N8 | The last landing keeps the time right | | **Struck.** 4 of 52 are more than 30 days off, up to 247 |
| N9 | Gaps, and releases "merged back" | | **Struck.** Those merges change no file |
| N10 | Columns never move | 30 months | **Struck.** 4 changes in 30 months |
| N11 | Far away, 90 days are one page | three projects | **Struck.** 12, 4.3 and 0.9 points for a row |
| N12 | Its breaking test | | Narrowed |
| N13 | Rectangles and text are enough | Blood | Narrowed |
| N14 | The text of a commit repeats its title | three projects | Narrowed: 55 % of the texts add something in DSpace; OpenMRS and Keycloak have none in 72 and 69 % |
| N15 | The far view is read at a glance | | Cannot be tested |
| N16 | A morning in `nov1-2` | | Narrowed: 8 changes by 3 people; not drawn |
| N17 | Rows can be sorted | | Derived only |
| N18 | Only the row and its heading are new code | the program | **Struck** |
| N19 | "4 boxes is the limit of that direction" (`nov1-3`) | | **Struck.** 20 whole boxes without overlap |
| N20 | 718, 295, 100 (`nov2`) | | Narrowed: 104 |
| N21 | 3.5 against 25 screens | | Cannot be tested |
| N22 | The newest 32 commits are 5 changes | | Narrowed: exact, but the local branches were made up |
| N23 | Today's reading is wrong | a copy in JavaScript | Narrowed |
| N24 | Reached by git is not the same as there | `244c8a06` | Holds |
| N25 | Marks on commits a line holds are right | | Holds; circular, said the checker |
| N26 | Joining by title is mostly right | | Holds. 17 of 19 touch the same files |
| N27 | It works for 301 branches | derived | Narrowed: `hotfix/1234-null-check` becomes a column; a branch merged as one commit and kept looks open |
| N28 | The distance "Years" | | Narrowed |
| N29 | An opened change with 20 commits | | Narrowed |
| N30 | Two repositories share columns | | Narrowed |
| N31 | Lines by a name that is only a version | | Narrowed: misses `dspace-10_x` |
| N32 | A study shows that tables beat drawings of graphs | a study | **Struck.** It does not cover this |
| N33 | Blood's parts and their time | Blood | Narrowed; not run |
| N34 | Reading is cheap, the limit of 5,000 is too low for longer times | whole history | Holds |
| N35 | Words for each row | | Narrowed |
| N36 | Boxes of `nov2-2` | | Cannot be tested |
| N37 | People get lost in empty zoomable space | two studies | Holds |
| N38 | The Map's camera has one scale for both directions | source | Holds |
| N39 | 103 changes (`nov3`) | | Holds |
| N40 | The commit key finds backports | DSpace, Angular | Holds. 748 of 753, 577 of 585 |
| N41 | Joining chains of ports joins wrongly | | Holds |
| N42 | The title is needed as a key, and is less certain | | Holds |
| N43 | Following first parents finds what a work branch is for | | Holds. 1,153 against 1,147 of 1,159 |
| N44 | Looking further back mends gaps | | Narrowed: mends at most 1 of 8, adds 3 wrong ones |
| N45 | The parts exist in Blood | source | Holds |
| N46 | A short bar is enough, no gaps between | DSpace, others | **Struck.** 4 of 81 rows have a gap between, elsewhere 373 of 590 |
| N47 | One unbroken box over its branches | | Narrowed: 6 % to 70 % of the boxes split |
| N48 | One date for a box is enough | three projects | Narrowed: 79, 52 and 19 % |
| N49 | Wide boxes fit one screen | three projects | Narrowed: 540, 1,044 and 5,082 points |
| N50 | Upright holds more words | | **Struck** |
| N51 | All branches without a tangle (`nov3-3`) | DSpace, OpenMRS | **Struck.** 11 of 24 drawn, 20 crossings; OpenMRS 255 |
| N52 | First parents, not `merge-base`; half the branches are alive | three projects | Holds. 6 of 13 differ; 46, 49 and 48 % |
| N53 | Nothing in the program shows all branches | the program | Narrowed: the Branches menu does |
| N54 | The usual graph as a base | | Narrowed |
| N55 | The proposals cover the person's added wish | | **Struck.** None drew parents above; only `est2-1` opened at the checked-out commit |

### Of the first conclusion, tested by the critic

| | Claim | Scope that was tested | Result |
|---|---|---|---|
| K1 | The picture holds as many changes as the best list | the same three mornings, the list without a row for each day | **Struck.** 19, 14, 22 against 21, 22, 23 |
| K2 | The order of the rows is never wrong | 62 mornings, robots and releases counted too | **Struck.** 304 of 10,911 neighbours, on 26 mornings |
| K3 | Open work hangs from the change it was cut from | 355 open branches of people | Narrowed: 233 have a parent that is a row, 37 a drawn connection |
| K4 | One rule finds the four lines | DSpace, the written rule without the 90 days | **Struck.** 14 lines, and a quiet release falls out |
| K5 | The usual graph needs 718 rows and shows 13 changes | the same graph, folded | **Struck.** 62 rows, 22 changes (E23) |
| K6 | The news is in sight in 139 of 140 cases | away for more than a day, several repositories | Narrowed to one working day and one repository |

---

## 8. Every idea

All from round 1. Proven means: every claim it stands on was tested in the scope claimed. Nothing here is proven for Blood.

### The seventeen proposals

| Idea | Camp | Proof | What became of it, and why |
|---|---|---|---|
| `est1-1` Lines through the list | established | partly proven, its joins struck | Part taken: a row for a change, lines in fixed places |
| `est1-2` Canvas, a column for a change | established | partly proven | Kept for later: the best free canvas (23 whole boxes, 8 cut). It runs from left to right, and Firda asked for a family tree after seeing such a drawing |
| `est1-3` The usual graph with folded merges | established | partly proven | Rejected as the first choice, because it does not join ports; "no parents above" is no longer held against it. It stays in the look as the control and is built if it does as well |
| `est2-1` Changes beside fixed lines, opens at the checked-out commit | established | partly proven, one claim struck | Part taken: colour, icons, the own place at the opening, the counts |
| `est2-2` Lines across, a canvas | established | guess | Rejected: its numbers could not be tested, and it is sideways |
| `est2-3` A list and a picture of one change | established | partly proven, one number struck | Part taken: the opened change beside the picture. Two pictures of the same thing were one too many |
| `est3-1` Lines and rows of one height | established | partly proven, its rule for lines struck | Part taken: when a port gets its own row |
| `est3-2` Boxes on upright lines | established | partly proven | Part taken: candidate `columns` |
| `est3-3` Sideways lanes | established | partly proven | Rejected: 11 to 18 screens, and users of GitHub's network graph complain of just this |
| `nov1-1` A sheet of changes, two distances | novel | partly proven, its gaps struck | Part taken: two fixed distances |
| `nov1-2` The list with the lines in front | novel | partly proven | Part taken: candidate `list` |
| `nov1-3` The sheet turned on its side | novel | struck | Rejected: its main argument, 4 boxes, was false, and it is sideways |
| `nov2-1` Branch columns with Changes, Weeks, Years | novel | partly proven | Part taken: fixed columns, "reached is not there". Weeks and Years answer nothing anybody asked |
| `nov2-2` A canvas of time | novel | guess | Rejected: not tested, and time to scale fails for users |
| `nov3-1` Rails of changes | novel | partly proven | Part taken: the keys for ports, first parents for work branches |
| `nov3-2` Wide boxes across the branches | novel | partly proven | Rejected: up to 70 % of the boxes have to be split |
| `nov3-3` A tree of all branches | novel | struck | Rejected: 11 of 24 branches drawn, 20 crossings; 255 in OpenMRS |

### From the debate

| Idea | Camp | Proof | What became of it, and why |
|---|---|---|---|
| Family tree on rails (`est-A`) | established | partly proven | **Chosen** as the shape: lines at the left, open work at the right. Its name is dropped: it does not show parent and child |
| Boxes beside the branch lines (`nov-H1`) | novel | partly proven | **Chosen**: rows and one-way dots, tested again on the files (M3) |
| One reading of git (`est-B`) | established | partly proven | **Chosen**. Without it release landings are lost (E11) |
| Mend the reading first (`nov-H4`) | novel | partly proven | **Chosen**, as the first step of the building |
| The full family tree (`est-C`, `nov-H2`) | hybrid | partly proven | Part taken: candidate `columns`. 1,626 to 3,170 points wide |
| The list with the lines in front (`est-D`) | established | partly proven | Part taken: candidate `list` |
| The canvas in its best form (`nov-H3`) | novel | partly proven | Kept for later: nothing asked so far needs its second direction |

### From the conclusion and its correction

All hybrid: they came out of drawing what both camps had agreed on.

| Idea | Proof | What became of it, and why |
|---|---|---|
| Empty and half places looked up in the code | partly proven: DSpace, 13 mornings, not in Blood | **Chosen**. 23 % of the empty places mislead without it (M3) |
| The side that stays, with "You are here" in its corner | partly proven: drawn on 13 mornings | **Chosen**. The open work and the own place are always in sight |
| Opening at the lower end, or at the first new change | partly proven: 247 and 119 mornings | **Chosen**. In sight on every morning after one day, and never past the first new change (M2) |
| A line ends after 90 days without a commit **and** with three newer ones | partly proven: four projects, today's branches only | **Chosen**. Nowhere wrong more often than the other rules, on OpenMRS clearly less. Its price is a retired line that stays too long (M4) |
| Lines of a release found by tags or by `release`, `support` | partly proven: four projects, Spring Boot `4.2.x` missed | **Chosen**. Names that end in a version pick robots' and work branches |
| One upright line for one name in two repositories | partly proven: drawn once | **Chosen**. Five lines and not ten |
| Robots as a number beside the day | partly proven: measured, drawn | **Chosen**. They have no true place in the order and nobody reads them |
| "n of m lines still stand" in the opened change | partly proven: 29 of 735 dots need it | **Chosen**. A dot says that it landed, not that it is still there |
| Newest on top (`turn`) | guess: drawn, nobody asked yet | Kept for the look: the same drawing turned round |
| The working copy at the lower end, with the open work beside its day (first conclusion) | partly proven | Part taken: the corner stays, the side no longer travels with time |
| A line that ends after 90 days without a commit (first conclusion) | partly proven: 0 of 733 wrong on three projects, 29 of 272 on OpenMRS | Rejected: it can hide a release that is still in use. It is the rule to go back to if the extra lines disturb |

---

## 9. Critiques that changed the result

**From the tests and the debate**

1. Dots and gaps are wrong in both directions. Led to dots that only say "has it", and to looking up the rest.
2. "A release was merged back into main" is false for merges of tags: they change no file. Led to: such a merge brings nothing.
3. Branch columns do move over months. "Never" became "not while the page is open".
4. "90 days on one page" is true for DSpace only. No distance promises it any more.
5. Both camps had turned down the canvas with bad drawings of it. Those numbers are not used. What speaks against it now is that nothing needs the second direction.
6. No proposal drew parents above, and only one opened at the checked-out commit. Both were drawn after that.
7. Two proposals had dropped colour and icons against the person's words. They are back, each with one meaning.
8. The written rule for lines does not find `dspace-10_x`. Led to the tags.
9. A bar without gaps is false when a line in the middle has not got the change. Led to the thin guide that stops around a ring.
10. A panel for the opened change belongs to every candidate, not to one of them.

**The nine faults the critic found in the first conclusion.** Every one was checked; each held, number 5 in part.

| | Fault | What became of it |
|---|---|---|
| 1 | "As many as the best list" rested on a list with a handicap | Withdrawn. The list has its day in the margin now, and a second handicap was found and removed (robots' branches). On eight mornings `tree` from far shows 25 to 29 changes and `list` 19 to 24; the list has branch and hour in each row, more of the title, and two of three open branches (section 3) |
| 2 | The look could not answer its own questions: nothing only on this computer, no rings, the same mornings for all | Mended. Real folders with worktrees, unpushed commits and files not committed, read by all four pictures; looked-up places drawn as dots, half dots and rings (the ORCID change is 69, 69 and 61 of 69 lines); eight different mornings |
| 3 | "Order never wrong" was false once releases and robots count | Mended and counted again: 0 of 41,649 and 0 of 14,361, releases included; robots are no rows. The test finds the fault when it is put back (M1) |
| 4 | "Family tree" though parent and child are almost never joined | The name is withdrawn. Lines to parents are drawn whenever the parent is in sight (34 % close, 50 % far at the opening); the wish itself is met by `columns` only, and the decision says so |
| 5 | The rule for lines drops a release branch when it matters, and contradicts its own test | The contradiction was real and is gone: one rule, one test (section 11, 5). A line now ends after 90 days without a commit **and** with three newer ones; measured on four projects over two years, and with `dspace-7_x`, which stood still. The fear itself is borne out by OpenMRS only (29 of 272); on the other three nobody worked again on a line that the 90 days had dropped (0 of 733). M4 says why the rule was changed all the same, and what it costs |
| 6 | The case against the standard path was overstated | Corrected in section 1. Only the ports that nothing joins remain. The folded graph with the same dots is the control in the look |
| 7 | "139 of 140" for the opening held for one day away and one repository | The scope stands beside each number now. After three, five and ten days away: the table in section 2. When it does not fit, the page opens at the first new change |
| 8 | One change was counted several times as new | The header counts "6 changes and 2 ports". A port is a thin row that names its change |
| 9 | The opened change was not drawn | Drawn in all four pictures, with Where it is, Port, the commit's words, facts, files, Ask. "You are here" stays in its corner; in `list` it is the first row |

Taken back in the debate: the study on tables and graphs does not cover this case. Agreed by both: joining only pairs of commits that prove each other, and first parents, are the safest rules (`nov3`); the evidence from three projects is the widest (`nov1`).

---

## 10. Not proven

1. **Nothing was run in Blood.** Not the drawing, not the reading, not the look-up in the code. From source only: rectangles and text (`pkg/ui/gpu/paint_rect.blood`, `paint_text.blood:160`), strokes and curves (`pkg/ui/canvas.blood:473` to `:675`), and that the Map draws 20,000 files in up to 0.4 ms of its 16 (`pkg/map/map_tests.blood:239`, optimised).
2. **Nobody but the chair has looked at the pictures.** No times, no wrong answers yet. Not known: whether the newest is wanted below, whether half dots and rings are understood without being told, whether the side is worth its 404 points on a calm day.
3. **Firda's own projects.** How release branches are named and tagged, how many are at work, how ports are made, whether merges are squashed. All numbers are from public projects.
4. **Dots on projects that merge forward** (Spring Boot, OpenMRS). The check against the code covers DSpace. The judge is the program's own rule of 85 and 25 %, whose limits were chosen on DSpace.
5. A branch that was merged as one commit and kept looks open (N27).
6. A release branch without a release yet and with another name is not found (Spring Boot `4.2.x`).
7. The rule for the end of a line was tested with the branches that exist today. Branches that a server deleted are not in the test. The drawings take the names of the release branches from a list that `lines.mjs` had found; the rule by tags itself ran only there.
8. More than five lines were not drawn. OpenMRS has 14 beside `master` today; at 34 points each they would leave about 300 points for a box [derived]. Three or more repositories were not drawn either; two were.
9. Windows narrower than 1,376 points, and the program's own width with the menu and the chat open.
10. The look-up when a change touches many large files (6 s for 73 places in the ui).
11. The glides, the change of distance, the keys, and pointing at a dot were not drawn.
12. The facts in the drawings come from five rough rules, not from the program's.
13. The open branches of past mornings are rebuilt from later merges and from what lies on the server today. Branches that were closed without a merge are missing, so the real number was higher.
14. What is not pushed, not committed or in a second worktree is staged in the drawings, and the page does not say so. What is new was taken by date and not by arrival.
15. More than 5,000 commits (`MOST`, `pkg/repo/repo.blood:68`). Enough for 90 days of DSpace; a port whose original is older may not be found.

---

## 11. The first tests

1. **Day one, the test that can break the idea: the look** of section 3. Eight pictures, three questions each, answers written down before; then all four on one Monday. The table there says what is built after which result. The tree breaks when it has two or more wrong answers more than the best picture, or takes 1.5 times as long as the quickest on "which of the new changes is not on 8_x". The whole idea of an own picture breaks when the usual graph with our dots is not out by the same rule.
2. **Day one, the demo in Blood.** The program reads the staged folder of 21 December (`node stage.mjs monday`) and paints the picture that won. Passes when: its rows, marks and titles are those of `same.mjs`; the reading takes under 3 s [choice; node takes 1.6]; a picture takes under 16 ms while travelling (the Map's limit, `pkg/map/map_tests.blood:239`); `Ctx.dropped` is 0. Until then "it works here" is not said.
3. **The reading, on cases with a known answer**, written before the code: `b789bf2d` is a ring on 9_x, 8_x and 7_x on 14 April; `244c8a06` has no row; `caabbb95` is one row on four lines; 16 December has three releases in one row; the ORCID change of 4 December is 69, 69 and 61 of 69 lines; the XPath fix is a half dot on `main` and 10_x; "Undo partial/flawed 7.6.7 release" has 0 of 25 lines standing; the 198 cases of `where-did-it-land.md` for the look-up.
4. **What must always be true**, on every morning of the 90 days: each landing stands in exactly one row; on a line the order is git's, releases counted; lines, older lines, open and quiet branches add up to `git for-each-ref`; a merge that changed no file has no row. Each of these tests has to fail when its rule is taken out.
5. **When a line ends**: `dspace-7_x` is a line on 18 August 2026 and one of "10 older" on 12 October; `dspace-8_x` is still a line after 90 days without a commit; `hotfix/1234-null-check` and `unified-model-11_x` are never one.
6. **The opening**: one day away, two weeks away (29 May since 15 May: the first new change on top, "22 more below"), nothing new, nothing fetched; a commit dated in November that arrives today stands below the line "New since".
7. **Nothing moves by itself**: a commit that comes in while the page is open, and a look-up that ends, change no place on the screen.
8. **The first morning on Firda's own projects**, by hand against git: which lines were picked, the count of new, three dots, three rings.
9. **After one week**: how often the page was opened by itself, which distance it stood at, how often a ring led to "Port".

---

## 12. Questions only Firda can answer

1. Of the four drawings: which one would stay open all day?
2. Shall the newest stand below, as in a family tree with the parents above, or on top, as in most lists?
3. At work: what are the release branches called, does a release get a tag, and how many releases get fixes at the same time? The program finds lines by the tag or by names that begin with `release` or `support`, and keeps the newest three for good.

---

## Appendix: the scripts

They read only, from clones, and write only into the folder in which they lie. Put them all into one empty folder. Node 24, git 2.54 or later, Edge for the pictures.

```
# the data, once: about 400 MB, and 41 MB more for lines.mjs
git clone --bare https://github.com/DSpace/DSpace.git backend.git
git clone --bare https://github.com/DSpace/dspace-angular.git ui.git
for r in spring-projects/spring-boot keycloak/keycloak openmrs/openmrs-core; do git clone --bare --filter=tree:0 https://github.com/$r.git lines/$(basename $r).git; done

sh shot.sh tree sep                  # tree-sep.png and its counts, 8 to 10 seconds; the mornings are in moments.mjs
sh shot.sh tree monday far           # from far; also: turn (newest on top), light, open (with an opened change), from=2026-12-01 (travelled back)
sh shot.sh columns jul               # the family tree taken literally; list and graph alike
sh shot.sh tree two far              # both repositories in one time
node head.mjs monday apr oct         # commits, landings and rows of 90 days
node --max-old-space-size=900 mornings.mjs 2026-01-12 2026-03-06 > a.json    # M1, M2, M8: two months take 1 to 2 minutes and 800 MB, so one run after the other
node mornings.mjs sum a.json b.json
node --max-old-space-size=700 content.mjs apr jul        # M3
node lines.mjs                       # M4
node --max-old-space-size=700 same.mjs monday            # M6 and M7
node answers.mjs sep                 # the right answers for the look
```

`src/dspace-all-branches` has the same commits, but without files. The look-up in the code, the facts and the staged folders need the files, therefore the two clones.

The page in the browser can be used: it scrolls, a click opens a change, Esc closes it. A clone made later knows the branches of that later day, so a past morning can have fewer open branches than here.

### model.mjs

```js
// The reading of git that every candidate stands on: lines, landings, one row for each change and day, open branches. No drawing here.
import { execFileSync } from 'node:child_process'
export const git = (repo, ...a) => execFileSync('git', ['-C', repo, ...a], { maxBuffer: 1 << 29, stdio: ['ignore', 'pipe', 'ignore'], env: { ...process.env, GIT_NO_LAZY_FETCH: '1', GIT_OPTIONAL_LOCKS: '0' } }).toString()
export const DAY = 86400
export const dayOf = t => Math.floor((t + 8 * 3600) / DAY)
export const isBot = c => /\[bot\]|^dependabot|^github-actions/i.test(c.who)
// "[Port dspace-9_x] Fix x (#123)." and "Fix x" are the same words.
export const clean = t => t.replace(/^\s*(\[(port|backport)[^\]]*\]|\[[^\]]*\d+_x\])\s*:?\s*/i, '').replace(/\s*\(#\d+\)\s*$/, '').replace(/[.\s…]+$/, '').toLowerCase()
// What a release tool writes says nothing about which change it is.
const TOOL = /^\[maven-release-plugin\]|^Start building against|^Next development version|^Merge /i
const PICKED = /cherry[- ]picked from commit ([0-9a-f]{7,40})/g
const key = c => `${c.who}|${c.at}|${c.title}`, words = c => `${c.who}|${clean(c.title)}`

export function load(repo) {
  const all = new Map()
  for (const row of git(repo, 'log', '--all', '--format=%H%x00%P%x00%T%x00%aN%x00%at%x00%ct%x00%s%x00%b%x01').split('\x01')) {
    const [sha, parents, tree, who, at, ct, title, body = ''] = row.trimStart().split('\0')
    if (sha) all.set(sha, { sha, parents: parents ? parents.split(' ') : [], tree, who, at: +at, ct: +ct, title, body })
  }
  return all
}

/** One long-lived branch, walked by itself along first parents through its whole history, as it stood at `now`. `main`: the line it was cut from. */
export function readLine(all, name, tip, now, main) {
  const chain = []
  for (let c = all.get(tip); c; c = all.get(c.parents[0])) if (c.ct <= now) chain.push(c)
  chain.reverse()
  const l = { name, tip: chain.at(-1)?.sha, chain, on: new Map(chain.map((c, i) => [c.sha, i])), reached: new Set(), has: new Map(), landings: [], empty: 0, same: new Map(), origin: new Map(), words: new Map(), pulls: new Map() }
  // Where it left the main line: what is older belongs to both.
  l.born = main ? chain.findIndex(c => !main.on.has(c.sha)) : 0
  for (const c of chain) {
    const side = [], todo = c.parents.slice(1)
    while (todo.length) { const s = todo.pop(), x = all.get(s); if (!x || l.reached.has(s) || l.on.has(s)) continue; l.reached.add(s); side.push(x); todo.push(...x.parents) }
    l.reached.add(c.sha)
    // A merge with the files of its first parent brought nothing, whatever git says it contains.
    if (c.parents.length > 1 && all.get(c.parents[0])?.tree === c.tree) { l.empty++; continue }
    for (const x of [c, ...side]) l.has.set(x.sha, c)
    const own = c.parents.length > 1 ? side.filter(x => x.parents.length < 2) : [c]
    if (own.length) l.landings.push({ line: l, c, own, merge: c.parents.length > 1, bots: own.every(isBot), tool: c.parents.length < 2 && TOOL.test(c.title) })
  }
  // By what a commit can be known again, and with which landing it came.
  for (const [sha, c] of l.has) {
    const x = all.get(sha)
    if (x.parents.length > 1) continue
    l.same.set(key(x), c)
    for (const m of x.body.matchAll(PICKED)) l.origin.set(m[1], c)
    if (TOOL.test(x.title)) continue
    const k = words(x); if (!l.words.has(k)) l.words.set(k, []); l.words.get(k).push([x.at, c])
  }
  for (const x of l.landings) if (x.merge) l.pulls.set(clean(pull(x)), x)
  return l
}
/** The words of a pull request: GitHub writes them into the first line below the title of its merge. Without them: its only commit, else the name of its branch. */
export const pull = x => (x.merge ? x.c.body.trim().split('\n')[0] : '') || (x.own.length === 1 ? x.own[0].title : x.merge ? x.c.title.match(/from [^/ ]+\/(\S+)/)?.[1] ?? x.c.title : x.c.title)

/** The landing that brought this commit to this line, however it was copied; or nothing. */
export function found(l, x) {
  if (l.has.has(x.sha)) return l.has.get(x.sha)
  if (l.same.has(key(x))) return l.same.get(key(x))
  const from = [...x.body.matchAll(PICKED)].map(m => m[1]), named = l.origin.get(x.sha) ?? from.map(s => l.has.get(s) ?? l.origin.get(s)).find(Boolean)
  if (named) return named
  if (TOOL.test(x.title)) return
  // The same words of the same person, when they stand there once in a year.
  const near = (l.words.get(words(x)) ?? []).filter(([t]) => Math.abs(t - x.at) < 365 * DAY)
  if (near.length === 1 && Math.abs(near[0][0] - x.at) < 60 * DAY) return near[0][1]
}
/** How much of a change a line has, by its commits, and since when. It asks one way only: a small fix inside a big merge does not give the merge a mark. */
export function mark(l, x) {
  const some = x.own.map(c => found(l, c)).filter(Boolean)
  if (some.length === x.own.length) return { m: 'has', since: Math.max(...some.map(c => c.ct)) }
  // The same pull request, put together otherwise: the lines of code have to say how much of it is there.
  return { m: some.length || (x.merge && l.pulls.has(clean(pull(x)))) ? 'part' : 'none' }
}
function same(a, b) {
  if (a.merge && b.merge && clean(pull(a)) === clean(pull(b))) return true
  const all = (some, others) => some.every(c => others.some(o => o.sha === c.sha || key(o) === key(c) || (!TOOL.test(c.title) && words(o) === words(c)) || [...o.body.matchAll(PICKED)].some(m => m[1] === c.sha) || [...c.body.matchAll(PICKED)].some(m => m[1] === o.sha)))
  return all(a.own, b.own) && all(b.own, a.own)
}

/**
 * One row for each change and day, in an order that is git's on every line. It takes from every line the landing that comes next: first a change that is next on all the lines
 * it came to; when there is none, everything of a release tool that is next; and when two lines took the same two changes the other way round, the earlier change gets a second row.
 * What came since the last visit is never in one row with what was there before. What robots did has no place in this order: it is one entry of the day, for a number beside its name.
 */
export function rowsOf(lines, from, now, isNew = () => false) {
  const days = new Map(), rows = []
  for (const l of lines) for (const x of l.landings) {
    if (x.c.ct <= from || x.c.ct > now || l.on.get(x.c.sha) < l.born) continue
    // A merge of one line into another carries changes that have rows of their own.
    if (x.merge && lines.some(o => o !== l && o.on.has(x.c.parents[1]) && !l.on.has(x.c.parents[1]))) continue
    const d = dayOf(x.c.ct) + (isNew(x) ? .5 : 0); if (!days.has(d)) days.set(d, new Map()); const q = days.get(d); if (!q.has(l)) q.set(l, []); q.get(l).push(x)
  }
  for (const [part, q] of [...days].sort((a, b) => a[0] - b[0])) {
    const day = Math.floor(part), bots = new Map(); let groups = []
    for (const [l, some] of q) { const b = some.filter(x => x.bots); if (b.length) bots.set(l, b); q.set(l, some.filter(x => !x.bots)) }
    for (const x of [...q.values()].flat().filter(x => !x.tool).sort((a, b) => a.c.ct - b.c.ct)) {
      const twin = groups.find(g => !g.at.has(x.line) && same(g.first, x))
      if (twin) twin.at.set(x.line, [x]); else groups.push({ kind: 'change', day, first: x, at: new Map([[x.line, [x]]]) })
    }
    const next = l => q.get(l)?.[0], put = r => { r.ct = Math.min(...[...r.at.values()].flat().map(x => x.c.ct)); r.i = rows.push(r) - 1 }
    const batch = (kind, is) => { const at = new Map(); for (const l of lines) while (next(l) && is(next(l))) { if (!at.has(l)) at.set(l, []); at.get(l).push(q.get(l).shift()) } if (at.size) put({ kind, day, first: [...at.values()][0][0], at }); return at.size }
    while (groups.length || [...q.values()].some(x => x.length)) {
      const g = groups.find(g => [...g.at].every(([l, [x]]) => next(l) === x))
      if (g) { for (const l of g.at.keys()) q.get(l).shift(); groups = groups.filter(o => o !== g); put(g); continue }
      if (batch('release', x => x.tool)) continue
      const s = groups.find(g => [...g.at].some(([l, [x]]) => next(l) === x)), here = new Map([...s.at].filter(([l, [x]]) => next(l) === x))
      groups.splice(groups.indexOf(s), 1, { ...s, at: here }, { ...s, at: new Map([...s.at].filter(([l]) => !here.has(l))) })
    }
    if (bots.size) put({ kind: 'robots', day, first: [...bots.values()][0][0], at: bots })
  }
  for (const r of rows) {
    r.marks = new Map(lines.map(l => [l, r.at.has(l) ? { m: 'now', since: r.at.get(l)[0].c.ct } : r.kind === 'change' ? mark(l, r.first) : { m: 'none' }]))
    // News about a change that another line had already: a port, not a change.
    const before = [...r.marks.values()].filter(k => k.m === 'has' && k.since < r.ct)
    r.port = r.kind === 'change' && before.length > 0
    if (r.port) r.origin = [...r.marks].filter(([, k]) => k.m === 'has' && k.since < r.ct).sort((a, b) => a[1].since - b[1].since)[0]
  }
  return rows
}

/**
 * The branches that are no line and have commits that no line has. `refs`: { name, sha, server, local }. Each says for which line it is: the one whose first parents
 * its own first parents meet first. Copies of one change for several lines are one entry, but not those that lie here. A branch made from another open branch hangs from that one.
 */
export function openOf(all, lines, refs) {
  const some = []
  for (const r of refs) {
    const own = [], seen = new Set(), todo = [r.sha]
    while (todo.length) { const s = todo.pop(), x = all.get(s); if (!x || seen.has(s) || lines.some(l => l.reached.has(s))) continue; seen.add(s); if (x.parents.length < 2) own.push(x); todo.push(...x.parents) }
    if (!own.length) continue
    let left = all.get(r.sha); while (left && !lines.some(l => l.on.has(left.sha))) left = all.get(left.parents[0])
    const line = !left || lines[0].on.has(left.sha) ? lines[0] : lines.findLast(l => l.on.has(left.sha))
    own.sort((a, b) => a.ct - b.ct)
    some.push({ ...r, own, seen, left, lines: [line], names: [r.name], refs: [r], ct: own.at(-1).ct, bots: own.every(isBot) })
  }
  const what = b => b.own.map(words).sort().join('\n'), out = []
  for (const b of some.sort((a, b) => lines.indexOf(a.lines[0]) - lines.indexOf(b.lines[0]) || a.ct - b.ct)) {
    const twin = b.local ? undefined : out.find(o => !o.local && what(o) === what(b) && !o.lines.includes(b.lines[0]))
    if (twin) { twin.lines.push(b.lines[0]); twin.names.push(b.name); twin.refs.push(b.refs[0]); twin.ct = Math.max(twin.ct, b.ct) } else out.push(b)
  }
  for (const b of out) b.on = out.filter(a => a !== b && a.sha !== b.sha && b.seen.has(a.sha)).sort((x, y) => y.own.length - x.own.length)[0]
  for (const b of out) if (b.on) b.own = b.own.filter(c => !b.on.seen.has(c.sha))
  // What its line got since it was cut, without robots and release tools.
  for (const b of out) { const l = b.lines[0], at = b.left ? l.on.get(b.left.sha) : -1; b.behind = l.landings.filter(x => !x.bots && !x.tool && l.on.get(x.c.sha) > at).length }
  return out.filter(b => b.own.length).sort((a, b) => a.ct - b.ct)
}

/** Which server branches existed at `now`, rebuilt from the merges that came later and from what lies there today. For the counts over many mornings. */
export function refsAt(all, later, refs, now) {
  const out = []
  const then = sha => { let c = all.get(sha); while (c && c.ct > now) c = all.get(c.parents[0]); return c }
  const lineHas = c => later.some(l => l.on.has(c.sha))
  for (const l of later) for (const x of l.landings) if (x.merge && x.c.ct > now && !later.some(o => o !== l && o.on.has(x.c.parents[1]))) {
    const c = then(x.c.parents[1]), [, owner, name] = x.c.title.match(/from ([^/ ]+)\/(\S+)/) ?? [, '', x.c.title]; if (c && !lineHas(c)) out.push({ name, owner, sha: c.sha })
  }
  for (const r of refs) { const c = then(r.sha); if (c && !lineHas(c)) out.push({ name: r.name, owner: '', sha: c.sha }) }
  // Two people can have a branch of the same name in their forks.
  const names = new Map()
  for (const r of out) { const o = names.get(r.name); if (!o) names.set(r.name, r); else if (o.sha !== r.sha) names.set(`${r.owner}/${r.name}`, { ...r, name: `${r.owner}/${r.name}` }) }
  return [...names.values()].map(r => ({ name: r.name, sha: r.sha, server: true, local: false }))
}
```

### picture.mjs

```js
// What stands in the picture at a moment, and where on the sheet: rows, open branches, checked-out places, the panel, the opening. No colours, no page.
import { existsSync } from 'node:fs'
import { load, git, readLine, rowsOf, openOf, refsAt, pull, DAY, dayOf } from './model.mjs'
export const END = Date.parse('2026-12-25') / 1000
// The branches that `lines.mjs` finds to be lines of a release, by their tags; `alive` says which of them still are at a moment.
const LINES = ['main', ...['10', '9', '8', '7', '6', '5', '4', '3', '1_8', '1_7', '1_6', '1_5', '1_4'].map(n => `dspace-${n}_x`)]
export const REPOS = [{ dir: 'backend.git', name: 'backend' }, { dir: 'ui.git', name: 'ui' }]
export const short = n => n.replace('dspace-', '')

/** A line of a release ends when it had no commit for 90 days and three newer ones exist; the main line never ends. */
export const NEWEST = 3, STILL = 90 * DAY
export function alive(lines, now) {
  const [main, ...rest] = lines, by = rest.filter(l => l.born >= 0).sort((a, b) => b.chain[b.born].ct - a.chain[a.born].ct)
  return [main, ...by.filter((l, i) => i < NEWEST || l.chain.at(-1).ct > now - STILL)]
}
const read = new Map()
/** One repository, read once: its commits, all its branches, its tags, and its lines at the end of the data. */
export function history(R) {
  if (read.has(R.dir)) return read.get(R.dir)
  const all = load(R.dir), each = (what, format) => git(R.dir, 'for-each-ref', '--format=' + format, what).trim().split('\n').filter(Boolean).map(x => x.split(' '))
  const heads = each('refs/heads', '%(refname:lstrip=2) %(objectname)'), tips = new Map(heads)
  const tags = new Map(each('refs/tags', '%(refname:short) %(*objectname) %(objectname)').map(([n, a, b]) => [a || b, n]))
  const later = LINES.filter(n => tips.has(n)).reduce((some, n) => [...some, readLine(all, n, tips.get(n), END, some[0])], [])
  const it = { all, tags, later, refs: heads.filter(([n]) => !LINES.includes(n)).map(([name, sha]) => ({ name, sha })) }
  read.set(R.dir, it)
  return it
}
/** The lines as they stood at `now`, main first, then the newest release. */
export const linesAt = (h, now) => alive(h.later.filter(l => l.born === 0 || l.born > 0 && l.chain[l.born].ct <= now).reduce((some, l) => [...some, readLine(h.all, l.name, l.tip, now, some[0])], []), now)

/** One repository at `now`: what the program would hold after reading it. */
export function build({ name, all, tags, lines, refs, places = [], now, last }) {
  lines.forEach(l => { l.repo = name; l.short = short(l.name) })
  const rows = rowsOf(lines, now - 90 * DAY, now, x => x.c.ct > last)
  for (const r of rows) { r.repo = name; r.fresh = [...r.at.values()].flat().every(x => x.c.ct > last); if (r.kind === 'release') r.names = [...r.at.values()].flat().map(x => tags.get(x.c.sha)).filter(Boolean) }
  const every = openOf(all, lines, refs), opens = every.filter(b => b.ct > now - 90 * DAY)
  // The row of the change a branch was cut from: the last one that is not newer than the cut and not a robot's.
  const rowOf = new Map(rows.filter(r => r.kind !== 'robots').flatMap(r => [...r.at].flatMap(([l, some]) => some.map(x => [l.name + x.c.sha, r]))))
  for (const b of [...opens, ...places]) { const l = b.lines?.[0] ?? lines[0]; if (!b.left) continue; for (let i = l.on.get(b.left.sha); i >= 0 && !b.from; i--) { b.from = rowOf.get(l.name + l.chain[i].sha); if (l.chain[i].ct < now - 90 * DAY) break } }
  for (const b of opens) { b.repo = name; b.fresh = b.ct > last && !b.local }
  return { lines, rows, opens, quiet: every.length - opens.length, places }
}
/** A morning rebuilt from the whole history: for the counts over many mornings. */
export const gatherAt = ({ now, last, repo = REPOS[0] }) => { const h = history(repo), lines = linesAt(h, now); return build({ name: repo.name, all: h.all, tags: h.tags, lines, refs: refsAt(h.all, h.later, h.refs, now), now, last }) }

/** A real folder, read with git as the program would read it: branches here and on the server, worktrees, what is not committed or not pushed. */
export function gatherFrom(folder, { name, now, last }) {
  const all = load(folder), out = (dir, ...a) => git(dir, ...a).trim().split('\n').filter(Boolean)
  const tips = new Map(), locals = new Map(), tags = new Map()
  for (const r of out(folder, 'for-each-ref', '--format=%(refname) %(objectname) %(*objectname)')) {
    const [n, sha, far] = r.split(' ')
    if (n.startsWith('refs/remotes/origin/')) tips.set(n.slice(20), sha); else if (n.startsWith('refs/heads/')) locals.set(n.slice(11), sha); else if (n.startsWith('refs/tags/')) tags.set(far || sha, n.slice(10))
  }
  const main = readLine(all, 'main', tips.get('main'), now), lines = alive([main, ...LINES.slice(1).filter(n => tips.has(n)).map(n => readLine(all, n, tips.get(n), now, main))], now)
  const refs = [...new Set([...tips.keys(), ...locals.keys()])].filter(n => !LINES.includes(n)).map(n => ({ name: n, sha: locals.get(n) ?? tips.get(n), server: tips.has(n), local: locals.has(n), ahead: tips.has(n) && locals.has(n) ? +out(folder, 'rev-list', '--count', `${tips.get(n)}..${locals.get(n)}`)[0] : 0 }))
  const places = git(folder, 'worktree', 'list', '--porcelain').trim().split('\n\n').map((w, i) => {
    const is = k => w.match(new RegExp(`^${k} (.*)$`, 'm'))?.[1], path = is('worktree'), sha = is('HEAD'), branch = is('branch')?.slice(11)
    let left = all.get(sha); while (left && !main.on.has(left.sha)) left = all.get(left.parents[0])
    return { repo: name, first: i === 0, folder: path.split('/').at(-1), sha, branch, files: out(path, 'status', '--porcelain').length, unpushed: +out(folder, 'rev-list', '--count', sha, '--not', '--remotes')[0], left, behind: left ? main.landings.filter(x => !x.bots && !x.tool && main.on.get(x.c.sha) > main.on.get(left.sha)).length : 0 }
  })
  const g = build({ name, all, tags, lines, refs, places, now, last })
  g.all = all; g.ended = LINES.filter(n => tips.has(n)).length - lines.length; g.branches = new Set([...tips.keys(), ...locals.keys()]).size
  for (const p of places) p.b = g.opens.find(b => b.names.includes(p.branch))
  return g
}
/** Several repositories in one time. */
export function together(some) {
  const g = { lines: some.flatMap(x => x.lines), rows: some.flatMap(x => x.rows), opens: some.flatMap(x => x.opens).sort((a, b) => a.ct - b.ct), places: some.flatMap(x => x.places), quiet: some.reduce((n, x) => n + x.quiet, 0), branches: some.reduce((n, x) => n + x.branches, 0), ended: some.reduce((n, x) => n + x.ended, 0) }
  // Rows of two repositories share only the time; each repository keeps its own order.
  const at = some.map(x => x.rows.slice())
  g.rows = []; while (at.some(x => x.length)) { const next = at.filter(x => x.length).sort((a, b) => a[0].day - b[0].day || a[0].fresh - b[0].fresh || a[0].ct - b[0].ct)[0]; g.rows.push(next.shift()) }
  return g
}

export const say = t => t.replace(/^\s*(\[(Port|Backport)[^\]]*\])\s*:?\s*/i, '').replace(/\s*\(#\d+\)\s*$/, '')
export const many = (n, w) => `${n} ${w}${n === 1 ? '' : 's'}`
export const titleOf = r => r.kind === 'release' ? r.names.length ? `Released ${r.names.join(', ')}` : 'A release is prepared' : r.kind === 'robots' ? 'Robots' : say(pull(r.first) || r.first.c.title)
export const local = t => new Date((t + 8 * 3600) * 1000)

/** The sheet of the picture beside the lines: every row under the one before it, down is later. `size`: heights of a box, of a thin row, and the gap. */
export const CLOSE = { big: 52, thin: 30, gap: 8, day: 6 }, FAR = { big: 26, thin: 26, gap: 2, day: 6 }
export function sheet(rows, size) {
  let y = 12, day, since
  const at = new Map(), days = [], full = new Set(rows.filter(r => r.kind !== 'robots').map(r => r.day))
  for (const r of rows) {
    // One line above everything that came since the last visit, as in a chat.
    const line = r.fresh && since === undefined; if (line) { since = y; y += 26 }
    if (r.day !== day) { if (day !== undefined && !line) y += size.day; day = r.day; days.push({ y, ct: r.ct, line, bots: 0 }) }
    // Robots are a number beside the day. A day on which only they worked is a short piece without a box.
    if (r.kind === 'robots') { days.at(-1).bots += [...r.at.values()].flat().length; at.set(r, { y, h: 0, mid: y }); if (!full.has(r.day)) days.at(-1).end = y += 20; continue }
    const h = r.kind === 'change' && !r.port ? size.big : size.thin
    at.set(r, { y, h, mid: y + h / 2 }); y += h; days.at(-1).end = y; y += size.gap
  }
  return { at, days, since, height: y + 12 }
}
/** Where the page opens: at its lower end, which is now; when more is new than a screen holds, at the first new change, as a chat does. */
export function opening(rows, { at, height, since }, V) {
  const news = rows.filter(r => r.fresh && r.kind === 'change'), end = Math.max(0, height - V), first = since === undefined ? end : since - 6
  const s = Math.min(end, first), see = r => at.get(r).y >= s && at.get(r).y + at.get(r).h <= s + V
  return { s, news: news.length, seen: news.filter(see).length, atEnd: s === end }
}
```

### look.mjs

```js
// Is a change on a line? By its lines of code, with the rule of docs/design/where-did-it-land.md: 85 % and more there, 25 to 85 check, below not there.
// Two git processes for every dozen changes. It only fills places that the commits leave empty or half.
import { execFileSync } from 'node:child_process'
const run = (dir, a, input) => execFileSync('git', ['-C', dir, ...a], { input, maxBuffer: 1 << 29, stdio: ['pipe', 'pipe', 'ignore'], env: { ...process.env, GIT_NO_LAZY_FETCH: '1' } })
// A line with fewer than 6 letters or digits proves nothing.
const counts = s => (s.match(/[\p{L}\p{N}]/gu) ?? []).length >= 6
const linesOf = s => new Set(s.split('\n').map(x => x.trim()).filter(counts))

// "commit parent" on one line: git compares with that parent only. `-m --first-parent` compares with every parent (git-diff-tree, "--stdin").
const against = (shas, parent) => shas.map(s => `${s} ${parent.get(s)}\n`).join('')
/** For every pair of a landing and a line: { found, all }, how many of the lines it added stand there and of those it removed are gone. A dozen changes at a time, so that the texts of few files are held at once. */
export function look(dir, pairs) {
  const shas = [...new Set(pairs.map(p => p.x.c.sha))], out = new Map()
  for (let i = 0; i < shas.length; i += 12) { const some = new Set(shas.slice(i, i + 12)); dozen(dir, [...some], pairs.filter(p => some.has(p.x.c.sha)), out) }
  return out
}
function dozen(dir, shas, pairs, out) {
  const files = new Map(), parent = new Map(pairs.map(p => [p.x.c.sha, p.x.c.parents[0]]))
  let cur; for (const l of run(dir, ['diff-tree', '-r', '--stdin', '--name-only', '--no-renames'], against(shas, parent)).toString().split('\n')) { if (/^[0-9a-f]{40}/.test(l)) files.set(cur = l.slice(0, 40), files.get(l.slice(0, 40)) ?? []); else if (l) files.get(cur).push(l) }
  const texts = new Map(), want = [...new Set(pairs.flatMap(({ x, l }) => (files.get(x.c.sha) ?? []).flatMap(f => [`${x.c.parents[0]}:${f}`, `${x.c.sha}:${f}`, `${l.tip}:${f}`])))]
  const buf = run(dir, ['cat-file', '--batch'], want.join('\n') + '\n')
  for (let at = 0, i = 0; i < want.length; i++) {
    const nl = buf.indexOf(10, at), head = buf.toString('utf8', at, nl).split(' '); at = nl + 1
    if (head.at(-1) === 'missing' || head[1] !== 'blob') { texts.set(want[i], new Set()); continue }
    texts.set(want[i], linesOf(buf.toString('utf8', at, at + +head[2]))); at += +head[2] + 1
  }
  for (const { x, l } of pairs) {
    let found = 0, all = 0
    for (const f of files.get(x.c.sha) ?? []) {
      const [before, after, there] = [x.c.parents[0], x.c.sha, l.tip].map(s => texts.get(`${s}:${f}`))
      for (const t of after) if (!before.has(t)) { all++; if (there.has(t)) found++ }
      for (const t of before) if (!after.has(t)) { all++; if (!there.has(t)) found++ }
    }
    out.set(x.c.sha + l.name, { found, all })
  }
}
export const judge = ({ found, all }) => !all ? 'none' : found / all >= .85 ? 'has' : found / all >= .25 ? 'check' : 'not'
/** Fills the empty and half places of these rows: `has`, `check`, `not` with the numbers, or `none` when no line of it can be compared. */
export function fill(dir, rows) {
  const some = rows.filter(r => r.kind === 'change').flatMap(r => [...r.marks].filter(([, k]) => k.m === 'none' || k.m === 'part').map(([l]) => ({ r, x: r.first, l })))
  const seen = look(dir, some)
  for (const { r, x, l } of some) { const n = seen.get(x.c.sha + l.name); Object.assign(r.marks.get(l), { was: r.marks.get(l).m, m: judge(n), ...n }) }
  return some.length
}

/** How many lines of a change still stand where it landed: a dot says that it came there, not that nobody altered it since. For the opened change. */
export function still(dir, rows) {
  const some = rows.filter(r => r.kind === 'change').flatMap(r => [...r.marks].filter(([, k]) => k.since).map(([l]) => ({ r, x: r.first, l }))), seen = look(dir, some)
  for (const { r, x, l } of some) Object.assign(r.marks.get(l), seen.get(x.c.sha + l.name))
}

// The facts that a rule can prove from the changed lines (docs/design/changes.md, section 4), roughly: enough to see where they stand on a picture.
const RULES = [
  ['migration', (f, s) => /(migrations?|flyway)\/.*\.sql$/i.test(f)], ['test deleted', (f, s) => s === 'D' && /src\/test\/.*\.java$|\.spec\.ts$|\.cy\.ts$/.test(f)],
  ['test off', (f, s, l) => s !== 'A' && /^\+\s*@(Ignore|Disabled)\b/.test(l)], ['access rule', (f, s, l) => !/src\/test/.test(f) && /^[+-]\s*@(PreAuthorize|PostAuthorize|Secured)\b/.test(l)],
  ['endpoint changed or gone', (f, s, l) => !/src\/test/.test(f) && /^-\s*@(Get|Post|Put|Patch|Delete|Request)Mapping\b/.test(l)],
]
/** Gives each of these rows its `files` and its `facts`: { kind, file, line }. One git process. */
export function facts(dir, rows) {
  // Two rows can show one landing, when a day had to be split.
  const by = new Map(); let r, f, s; for (const x of rows) if (x.kind === 'change') { if (!by.has(x.first.c.sha)) by.set(x.first.c.sha, { files: [], facts: [] }); Object.assign(x, by.get(x.first.c.sha)) }
  if (!by.size) return
  const say = l => { for (const [kind, is] of RULES) if (!r.facts.some(x => x.kind === kind) && is(f, s, l)) r.facts.push({ kind, file: f, line: l }) }
  for (const l of run(dir, ['diff-tree', '-r', '-p', '-U0', '--stdin', '--no-renames'], against([...by.keys()], new Map(rows.map(x => [x.first.c.sha, x.first.c.parents[0]])))).toString().split('\n')) {
    if (/^[0-9a-f]{40}/.test(l)) r = by.get(l.slice(0, 40)); else if (l.startsWith('diff --git ')) { f = l.slice(l.lastIndexOf(' b/') + 3); s = 'M'; r.files.push([s, f]) }
    else if (l.startsWith('new file')) { s = r.files.at(-1)[0] = 'A'; say('') } else if (l.startsWith('deleted file')) { s = r.files.at(-1)[0] = 'D'; say('') } else if (/^[+-][^+-]/.test(l)) say(l)
  }
}
```

### moments.mjs

```js
// The real mornings that are drawn, and as whom. Half past nine, eight hours before UTC; the last visit is the evening of the working day before.
const t = s => Date.parse(s + 'Z') / 1000
const day = (d, last, you, more = {}) => ({ now: t(`${d}T01:30`), last: t(`${last}T09:30`), you, ...more })
export const MOMENTS = {
  // For the questions: four calm and four busy mornings, at least two weeks apart, so none answers for another.
  apr: day('2026-04-14', '2026-04-13', 'AdamF42'), jul: day('2026-08-04', '2026-08-03', 'Tina Schoenborn'), aug: day('2026-08-18', '2026-08-17', 'bram-atmire'), sep: day('2026-09-03', '2026-09-02', 'Kim Shepherd'),
  mar: day('2026-03-03', '2026-03-02', 'Quasipoint'), may: day('2026-05-18', '2026-05-15', 'Kim Shepherd'), jun: day('2026-06-23', '2026-06-22', 'Tim Donohue'), oct: day('2026-10-12', '2026-10-09', 'bram-atmire'),
  // For the eye: the latest Monday, many open branches, a release just cut, two repositories, back after two weeks.
  monday: day('2026-12-21', '2026-12-18', 'Toni Prieto'), many: day('2026-04-20', '2026-04-17', 'bram-atmire'), cut: day('2026-06-24', '2026-06-23', 'Tim Donohue'), two: day('2026-06-24', '2026-06-22', 'Tim Donohue', { repos: 2 }), away: day('2026-05-29', '2026-05-15', 'nwoodward'),
}
```

### stage.mjs

```js
// Makes a real folder as a person of the project could have had it on a real morning: node stage.mjs <moment>. The drawings, and later the program, read it with git.
// Real: every server branch, every commit, the person's own branches, the files they changed next. Staged, because git does not keep it: which commits were
// not pushed yet, which branch lay in a second worktree, which files were not committed. Whoever looks at a drawing has to be told so.
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync, writeFileSync, readdirSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { history, linesAt, REPOS } from './picture.mjs'
import { refsAt, git } from './model.mjs'
import { MOMENTS } from './moments.mjs'
export function stage(key) {
  const M = MOMENTS[key], base = resolve('stage', key)
  if (existsSync(base)) return base
  for (const R of REPOS.slice(0, M.repos ?? 1)) {
    const h = history(R), lines = linesAt(h, M.now), refs = refsAt(h.all, h.later, h.refs, M.now), dir = `${base}/${R.name}`
    const run = (where, a, input) => execFileSync('git', ['-C', where, '-c', 'core.autocrlf=false', '-c', 'advice.detachedHead=false', ...a], { input, stdio: ['pipe', 'pipe', 'inherit'], maxBuffer: 1 << 28 })
    mkdirSync(dir, { recursive: true }); run(dir, ['init', '-q', '-b', 'main']); writeFileSync(`${dir}/.git/objects/info/alternates`, resolve(R.dir).replace(/\\/g, '/') + '/objects\n')
    const own = refs.map(r => ({ ...r, c: h.all.get(r.sha) })).filter(r => r.c.who === M.you).sort((a, b) => b.c.ct - a.c.ct)
    const onLine = c => h.later.some(l => l.on.has(c.sha)), next = r => [...h.all.values()].filter(c => c.parents[0] === r.sha && c.ct > M.now && !onLine(c) && c.who === r.c.who).sort((a, b) => a.ct - b.ct)[0]
    const files = (a, b) => git(R.dir, 'diff-tree', '-r', '--no-commit-id', '--name-only', '--no-renames', a, b).trim().split('\n').filter(Boolean)
    const count = r => { let c = r.c, n = 0; while (c && !onLine(c)) { n++; c = h.all.get(c.parents[0]) } return n }
    // The newest own branch is checked out and its last commit is not pushed; the next one lies in a second worktree; the third exists only here.
    const [here, second, third] = own, only = new Set([third?.name, here && count(here) < 2 && here.name].filter(Boolean)), set = []
    for (const l of h.later) { const tip = l.chain.findLast(c => c.ct <= M.now); if (tip && (l.born === 0 || l.chain[l.born].ct <= M.now)) set.push(['refs/remotes/origin/' + l.name, tip.sha]) }
    for (const r of refs) if (!only.has(r.name)) set.push(['refs/remotes/origin/' + r.name, r.name === here?.name ? h.all.get(r.sha).parents[0] : r.sha])
    for (const [sha, name] of h.tags) if (h.all.get(sha)?.ct <= M.now) set.push(['refs/tags/' + name, sha])
    for (const r of [here, second, third]) if (r) set.push(['refs/heads/' + r.name, r.sha])
    // The own main line stands where the checked-out branch was cut.
    let m = here ? here.c : h.all.get(lines[0].tip); while (!lines[0].on.has(m.sha)) m = h.all.get(m.parents[0])
    set.push(['refs/heads/main', m.sha])
    run(dir, ['update-ref', '--stdin'], set.map(([n, s]) => `create ${n} ${s}\n`).join(''))
    // Only the files that are needed are written, so a place costs almost nothing. What is not committed is what the person really committed next.
    const place = (where, r, most) => {
      const n = next(r), todo = (n ? files(r.sha, n.sha) : files(r.c.parents[0], r.sha)).slice(0, most)
      run(where, ['sparse-checkout', 'set', '--no-cone', ...todo.map(f => '/' + f)]); run(where, ['checkout', '-q', '-f', r.name])
      for (const f of todo) {
        let text; try { text = git(R.dir, 'show', `${n ? n.sha : r.sha}:${f}`) } catch { rmSync(`${where}/${f}`, { force: true }); continue }
        mkdirSync(dirname(`${where}/${f}`), { recursive: true }); writeFileSync(`${where}/${f}`, n ? text : text + '\n')
      }
    }
    if (here) place(dir, here, 4)
    else { run(dir, ['sparse-checkout', 'set', '--no-cone', '/README.md']); run(dir, ['checkout', '-q', '-f', 'main']) }
    if (second) { run(dir, ['worktree', 'add', '-q', '--no-checkout', `${dir}-2`, second.name]); place(`${dir}-2`, second, 2) }
  }
  return base
}
if (process.argv[1]?.endsWith('stage.mjs')) {
  const t = Date.now(), base = stage(process.argv[2]), say = (d, ...a) => execFileSync('git', ['-C', `${base}/${d}`, ...a]).toString()
  console.log(base, readdirSync(base).join(' '), Date.now() - t, 'ms')
  for (const d of readdirSync(base)) console.log(d + '\n' + say(d, 'status', '-sb'))
  console.log(say(readdirSync(base)[0], 'for-each-ref', '--format=%(refname:short) %(objectname:short)', 'refs/heads', 'refs/remotes'))
}
```

### ink.mjs

```js
// What all four pictures share: tones, icons, marks, and the page, which scrolls, opens a change on a click and counts what is on the screen.
export const W = 1376, H = 1040, HEAD = 100, V = H - HEAD, PX = 956, PW = 404
// The program's tones (pkg/look/theme.blood). The line colours of the light page are the same hues, darkened until they reach 4.5 to 1 on white.
const DARK = { page: '#1c1c1c', raised: '#232323', side: '#282828', active: '#333333', line: '#3f3f3f', quiet: '#999999', soft: '#b3b3b3', ink: '#dadada', strong: '#ffffff', accent: '#a882ff', you: '#e0de71', on: '#1c1c1c', main: '#53dfdd', '10_x': '#44cf6e', '9_x': '#e9973f', '8_x': '#fa99cd', '7_x': '#4da3ff' }
const LIGHT = { page: '#ffffff', raised: '#fafafa', side: '#f6f6f6', active: '#e4e4e4', line: '#dadada', quiet: '#707070', soft: '#5c5c5c', ink: '#222222', strong: '#000000', accent: '#7852ee', you: '#7c7a1b', on: '#ffffff', main: '#188382', '10_x': '#228640', '9_x': '#ae6414', '8_x': '#e01281', '7_x': '#1275de' }
export const C = process.argv.includes('light') ? LIGHT : DARK
export const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;')
const icon = d => `<svg class="i" viewBox="0 0 16 16">${d}</svg>`
export const ICON = {
  merge: icon('<circle cx="4" cy="3.2" r="1.8"/><circle cx="4" cy="12.8" r="1.8"/><circle cx="12" cy="3.2" r="1.8"/><path d="M4 5v6M12 5c0 4-8 2-8 6"/>'), commit: icon('<circle cx="8" cy="8" r="3"/><path d="M8 1v4M8 11v4"/>'),
  port: icon('<path d="M2 8h10M8.5 4.5L12 8l-3.5 3.5M14.5 3v10"/>'), branch: icon('<path d="M4 3v10M12 4v2c0 3-8 2-8 5"/><circle cx="4" cy="3" r="1.6"/><circle cx="4" cy="13" r="1.6"/><circle cx="12" cy="3.4" r="1.6"/>'),
  laptop: icon('<path d="M3 4h10v6H3zM1.5 12.5h13"/>'), cloud: icon('<path d="M4.5 12h7a2.7 2.7 0 0 0 .4-5.4A4 4 0 0 0 4.200 6 3 3 0 0 0 4.500 12z"/>'), pencil: icon('<path d="M3 13l.7-3L11 2.700 13.300 5 6 12.300z"/>'),
  robot: icon('<path d="M3 6h10v7H3zM8 3v3M6 9v1M10 9v1"/>'), tag: icon('<path d="M2.500 7.500v-5h5l6 6-5 5z"/><circle cx="5.400" cy="5.400" r=".8"/>'), lock: icon('<path d="M4 7h8v6H4zM5.500 7V5a2.500 2.500 0 0 1 5 0v2"/>'),
  base: icon('<path d="M3 4c0-2 10-2 10 0v8c0 2-10 2-10 0zM3 4c0 2 10 2 10 0M3 8c0 2 10 2 10 0"/>'), gone: icon('<path d="M4 4l8 8M12 4l-8 8"/>'), plug: icon('<path d="M6 2v4M10 2v4M4 6h8v2a4 4 0 0 1-8 0zM8 12v3"/>'),
}
export const stroke = (d, colour, width = 1.5, more = '') => `<path d="${d}" fill="none" stroke="${colour}" stroke-width="${width}" ${more}/>`
/** Large: it landed there that day. Small: it has it. Half: a part of it, look at it. Ring: looked up, not there. Nothing: not known. */
export function dot(x, y, m, colour) {
  if (m === 'none' || m === 'part') return ''
  if (m === 'now' || m === 'has') return `<circle cx="${x}" cy="${y}" r="${m === 'now' ? 7 : 4.5}" fill="${colour}"/>`
  return `<circle cx="${x}" cy="${y}" r="4.500" fill="${C.page}" stroke="${colour}" stroke-width="1.500"/>` + (m === 'check' ? `<path d="M${x - 4.5} ${y} A4.500 4.500 0 0 0 ${x + 4.5} ${y} Z" fill="${colour}"/>` : '')
}
/** A place on the sheet. `cls`: b = counted, thin = not a change by people, open = can be opened. `n`: number of its opened change. */
export const box = (x, y, w, h, css, inner, cls = '', more = '') => `<div class="${cls}" ${more} style="left:${x}px;top:${y}px;width:${w}px;height:${h}px;${css}">${inner}</div>`

/** The page. `sheet` moves with time, `now` stays, `opened` are the changes that a click opens, `s` is where it opens, `x` how far to the right. */
export function page({ what, moment, top, heads, svg, sheet, now = '', opened, open = -1, s, x = 0, width = W, height, days = [], low = 0, narrow = W }) {
  return `<!doctype html><meta charset="utf-8"><title>${what} ${moment}</title><style>
*{box-sizing:border-box}body{margin:0;width:${W}px;height:${H}px;overflow:hidden;background:${C.page};color:${C.ink};font:14px/20px "Segoe UI"}
#top{position:absolute;width:${W}px;height:${HEAD}px;background:${C.page};z-index:5;border-bottom:1px solid ${C.line}}#bar{position:absolute;left:16px;right:16px;top:9px;display:flex;gap:10px;align-items:center}#heads{position:absolute;top:0;height:${HEAD}px;width:${W}px;overflow:hidden}
.pill{border:1px solid ${C.line};border-radius:6px;padding:3px 10px;font-size:13px;color:${C.soft};white-space:nowrap}.pill.on{background:${C.active};color:${C.strong}}.head{position:absolute;font-size:13px;font-weight:600;white-space:nowrap}
#port{position:absolute;top:${HEAD}px;width:${W}px;height:${V}px;overflow:auto;scrollbar-width:none;cursor:default}#sheet{position:relative;width:${width}px;height:${height}px}#sheet>div,#sheet>svg,#now div[style^="left:"]{position:absolute}#now{position:absolute;top:${HEAD}px;left:0;z-index:4}#links{position:absolute;top:${HEAD}px;left:0;pointer-events:none;z-index:3}
#day{position:absolute;left:8px;top:${HEAD}px;width:94px;height:24px;z-index:4;background:${C.page};color:${C.soft};font-size:12px;padding-top:4px;display:none}#more{display:none;background:${C.accent};color:${C.on};border-radius:6px;padding:4px 10px;font-size:13px;line-height:18px;font-weight:600;cursor:pointer;white-space:nowrap}
.b{border-radius:7px;overflow:hidden}.open{cursor:pointer}.open:hover{filter:brightness(1.25)}.face{position:absolute;left:12px;top:15px;color:${C.soft}}.face .i{width:20px;height:20px}
.two{position:absolute;left:44px;right:10px;top:5px}.one{display:flex;align-items:center;gap:8px;height:100%;padding:0 8px}.two .one{padding:0;height:21px}.t{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0}.grow{flex:1}.right{margin-left:auto}
.bold{font-weight:600;color:${C.strong}}.quiet{color:${C.quiet}}.soft{color:${C.soft}}.small{font-size:12px;white-space:nowrap}.m{font-size:12px;color:${C.quiet};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;line-height:19px}.m b{color:${C.soft};font-weight:600}
.new{background:${C.accent};color:${C.on};border-radius:4px;font-size:11px;line-height:15px;padding:0 5px;font-weight:600;margin-left:auto;flex:none}.i{width:13px;height:13px;fill:none;stroke:currentColor;stroke-width:1.4;vertical-align:-2px;flex:none}.fact{color:${C.ink};margin-left:10px;white-space:nowrap}.fact .i{margin-right:3px}
.pad{padding:5px 9px}.wrap{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;font-size:13px;line-height:17px;overflow-wrap:anywhere}.c{flex:none;color:${C.quiet};font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.chip{border:1px solid currentColor;border-radius:9px;padding:0 7px;font-size:11px;line-height:16px;white-space:nowrap;flex:none}
#open{display:none;position:absolute;z-index:3;left:${PX}px;top:${HEAD}px;width:${W - PX}px;height:${V}px;background:${C.side};border-left:1px solid ${C.line};padding:14px 18px ${14 + low}px;overflow:auto}body.opened #open{display:block}body.opened .hides,.only{display:none}body.opened .only{display:block}body.opened #sheet .row{width:${narrow}px!important}body.opened .b.is{outline:2px solid ${C.accent}}
#open h3{margin:10px 0 2px;font-size:17px;line-height:23px;color:${C.strong};font-weight:600}#open h4{margin:14px 0 4px;font-size:13px;color:${C.soft};font-weight:600}#open p{margin:0;white-space:pre-wrap;overflow-wrap:anywhere}#open .row{display:flex;gap:10px;align-items:center;height:26px}#open .btn{border:1px solid ${C.line};border-radius:5px;padding:0 9px;font-size:12px;line-height:20px;margin-left:auto}#open code{font:12px/17px Consolas;display:block;white-space:pre;overflow:hidden;text-overflow:ellipsis;color:${C.quiet}}
#out{display:none}</style>
<div id="top"><div id="bar">${top}</div><div id="heads">${heads}</div></div>
<div id="port"><div id="sheet"><svg width="${width}" height="${height}">${svg}</svg>${sheet}</div></div><div id="now">${now}</div><svg id="links" width="${W}" height="${V}"></svg><div id="day"></div><div id="open"></div><pre id="out"></pre>
<script>const D=${JSON.stringify(opened).replace(/</g, '\\u003c')},DAYS=${JSON.stringify(days)},port=document.getElementById('port'),panel=document.getElementById('open'),q=(s,e=document)=>[...e.querySelectorAll(s)]
// The connections of the open work: from the change it was cut from, wherever that is on the screen now. What was cut from one change shares an upright,
// in the colour of its line, or grey when it is for several lines; the lower change takes the upright further left, so that none cross.
function link(){
const s=port.scrollTop,by=new Map(),mid=e=>e.offsetTop+ +(e.dataset.at||e.offsetHeight/2);let out='',you='',n=0
q('#now [data-from]').forEach(e=>{const y=+e.dataset.from-s;if(y>4&&y<${V - 4}&&e.offsetParent){if(!by.has(y))by.set(y,[]);by.get(y).push(e)}})
const some=[...by].sort((a,b)=>a[0]-b[0]),step=Math.min(7,34/Math.max(1,some.length)),path=(d,c,w)=>'<path fill="none" stroke="'+c+'" stroke-width="'+w+'" d="'+d+'"/>'
some.forEach(([y,es],i)=>{const x=${PX - 8}-i*step,tones=new Set(es.filter(e=>!e.dataset.wide).map(e=>e.dataset.colour));for(const e of es){const c=mid(e),d=c-y,k=Math.min(7,Math.abs(d)/2)*Math.sign(d),way='M${PX - 44} '+y+(Math.abs(d)<2?'':' H'+(x-7)+' Q'+x+' '+y+' '+x+' '+(y+k)+' V'+(c-k)+' Q'+x+' '+c+' '+(x+Math.min(7,${PX}-x))+' '+c)+' H${PX}';n++;if(e.dataset.wide)you+=path(way,e.dataset.colour,2.5);else out+=path(way,tones.size>1?'${C.soft}':e.dataset.colour,1.5)}})
document.getElementById('links').innerHTML=out+you;document.getElementById('heads').style.transform='translateX('+-port.scrollLeft+'px)'
const day=DAYS.findLast(d=>d[0]<s+4),el=document.getElementById('day'),next=DAYS.find(d=>d[0]>=s+4);el.style.display=day&&(!next||next[0]-s>52)?'block':'none';if(day)el.textContent=day[1]
const below=q('#sheet [data-fresh="1"]').filter(e=>e.offsetTop+e.offsetHeight>s+${V}).length,more=document.getElementById('more');more.style.display=below?'block':'none';more.textContent=below+' more below';return n}
function show(i){q('.b.is').forEach(e=>e.classList.remove('is'));document.body.classList.toggle('opened',i>=0);if(i>=0){panel.innerHTML=D[i];q('[data-n="'+i+'"]').forEach(e=>e.classList.add('is'))}link()}
document.addEventListener('click',e=>{if(e.target.id==='more'){port.scrollTop+=${V - 80};return}const b=e.target.closest('[data-n]');if(b)show(+b.dataset.n);else if(e.target.closest('#shut')||e.target.id==='sheet')show(-1)});document.addEventListener('keydown',e=>{if(e.key==='Escape')show(-1);if(e.key==='End')port.scrollTop=1e6});port.addEventListener('scroll',link)
port.scrollTop=${s};port.scrollLeft=${x};show(${open});const links=link()
const all=q('.b').filter(e=>e.offsetParent).map(e=>{const r=e.getBoundingClientRect();return{e,t:r.top-${HEAD},b:r.bottom-${HEAD},l:r.left,r:r.right}}),end=document.body.classList.contains('opened')?${PX}:${W},see=all.filter(a=>a.t>=-.5&&a.b<=${V}+.5&&a.l>=0&&a.r<=${W}&&(a.e.closest('#now')||a.l<end)),change=a=>a.e.matches('.change'),isNew=a=>a.e.dataset.fresh==='1'
const cut=a=>q('.t,.wrap',a.e).some(t=>t.scrollWidth>t.clientWidth+1||t.scrollHeight>t.clientHeight+2)
document.getElementById('out').textContent=JSON.stringify({what:'${what}',moment:'${moment}',changes:see.filter(change).length,different:new Set(see.filter(change).map(a=>a.e.dataset.c)).size,open:see.filter(a=>a.e.matches('.work')).length,cutByTheEdge:all.filter(a=>a.b>0&&a.t<${V}&&a.r>0&&a.l<${W}&&!see.includes(a)).length,news:all.filter(isNew).length,newsSeen:see.filter(isNew).length,titlesCut:all.filter(a=>change(a)&&cut(a)).length+' of '+all.filter(change).length,links,openOfAll:all.filter(a=>a.e.matches('.work')).length,screens:+(${height}/${V}).toFixed(1),width:${width},strokes:q('#sheet>svg>*,#links>*').filter(e=>{const r=e.getBoundingClientRect();return r.bottom>${HEAD}&&r.top<${H}}).length,you:see.some(a=>a.e.matches('.you'))})</script>`
}
```

### paint.mjs

```js
// Draws one picture of one real morning: node paint.mjs <tree|columns|list|graph> <moment> <out.html> [far] [turn] [light] [open] [from=2026-05-28]
import { writeFileSync } from 'node:fs'
import { gatherFrom, together, sheet, opening, titleOf, say, many, local, CLOSE, FAR, REPOS } from './picture.mjs'
import { dayOf, DAY, pull, clean } from './model.mjs'
import { stage } from './stage.mjs'
import { MOMENTS } from './moments.mjs'
import { fill, facts, still } from './look.mjs'
import { C, ICON, W, V, PX, PW, esc, stroke, dot, box, page } from './ink.mjs'
const [, , what, moment, out, ...how] = process.argv, M = MOMENTS[moment], base = stage(moment), is = k => how.includes(k), far = is('far')
const each = REPOS.slice(0, M.repos ?? 1).map(R => gatherFrom(`${base}/${R.name}`, { name: R.name, now: M.now, last: M.last })), g = together(each), two = each.length > 1
// Looked up in the code: what is on the first screens. The rest would be looked up when somebody goes there.
for (const e of each) { const some = e.rows.slice(-60); fill(`${base}/${e.lines[0].repo}`, some); facts(`${base}/${e.lines[0].repo}`, some); still(`${base}/${e.lines[0].repo}`, some.filter(r => r.fresh)) }

const day = x => { const d = local(x); return `${d.toUTCString().slice(0, 3)} ${d.getUTCDate()} ${d.toUTCString().slice(8, 11)}` }, clock = x => local(x).toISOString().slice(11, 16)
const news = g.rows.filter(r => r.fresh && r.kind === 'change'), ports = news.filter(r => r.port).length, known = news.filter(r => r.facts.length).length
// Lines of the same name in two repositories are one upright line: a release goes through all of them.
const names = [...new Set(g.lines.map(l => l.short))].sort((a, b) => (a === 'main') - (b === 'main') || parseFloat(a) - parseFloat(b)), colour = n => C[n] ?? C.soft
const people = own => [...new Set(own.map(c => c.who))], who = own => esc(people(own).at(-1)) + (people(own).length > 1 ? ` +${people(own).length - 1}` : '')
const branchOf = x => x.merge ? (x.c.title.match(/from ([^/ ]+\/\S+)/) ?? x.c.title.match(/branch '([^']+)'/) ?? [, 'a merge'])[1].replace(/^[^/]+\//, '') : `straight on ${x.line.short}`
const FACT = { migration: ICON.base, 'test deleted': ICON.gone, 'test off': ICON.gone, 'access rule': ICON.lock, 'endpoint changed or gone': ICON.plug }
const factsOf = (r, words = true) => (r.facts ?? []).map(f => `<span class="fact" title="${f.kind}">${FACT[f.kind]}${words ? f.kind : ''}</span>`).join('')
const forLines = b => b.lines.length === 1 && b.lines[0].short === 'main' ? '' : 'for ' + b.lines.map(l => l.short).join(', '), nameOf = b => b.own.length > 1 ? b.name : say(b.own[0].title)
const cut = b => b.left ? `from ${day(b.left.ct)}${b.behind ? `, ${b.behind} behind` : ''}` : '', kindIcon = r => r.kind === 'robots' ? ICON.robot : r.kind === 'release' ? ICON.tag : r.port ? ICON.port : r.first.merge ? ICON.merge : ICON.commit
/** The line whose colour a row wears: main when it landed there, else the newest release. */
const lead = r => names.findLast(n => [...r.at.keys()].some(l => l.short === n)), repoOf = x => two ? `<b>${x.repo}</b> &nbsp;` : ''
const portOf = r => `port of ${day(r.origin[1].since)}, now on ${[...r.at.keys()].map(l => l.short).join(', ')}`

// Where am I, what lies only here. The first place of the first repository is the current one.
const you = g.places[0], own = you.b, mine = g.places.slice(1).map(p => ({ p, b: p.b, repo: p.repo })).concat(g.opens.filter(b => b.local && !g.places.some(p => p.b === b)).map(b => ({ b, repo: b.repo }))), theirs = g.opens.filter(b => !b.local)
const state = ({ p, b }) => [p && p.folder !== p.repo && p.folder, b && !b.server ? 'only on this computer' : p?.unpushed ? `${many(p.unpushed, 'commit')} only here` : b?.ahead ? `${many(b.ahead, 'commit')} only here` : '', p?.files ? `${many(p.files, 'file')} not committed` : '', !b && !p.files && !p.unpushed ? p.behind ? `${p.behind} behind` : 'up to date' : ''].filter(Boolean)
const onlyHere = x => x.b && !x.b.server || x.p?.unpushed || x.b?.ahead || x.p?.files

// The opened change: everything that answers with words (docs/design/changes.md, 2.7 and 3.1).
const opened = [], TRAILER = /^\s*(signed-off-by|co-authored-by|change-id|reviewed-by|\(cherry[- ]picked)/i
const words = r => [r.first.c, ...r.first.own].map(c => c.body.split('\n').filter(l => l.trim() && !TRAILER.test(l)).join('\n').replace(/\n(?!\s*[-*•\d])/g, ' ').split('\n').slice(0, 5).join('\n')).find(t => t && t.trim() !== pull(r.first).trim())
const top = '<div class="row"><span class="pill" id="shut">Close</span><span class="pill" style="margin-left:auto">Show on the map</span><span class="pill">Ask</span></div>'
const spot = (m, n) => `<svg width="16" height="16">${dot(8, 8, m, colour(n))}</svg>`
const PLACE = k => k.m === 'now' || k.m === 'has' && k.since ? `there since ${day(k.since)}${k.all && k.found / k.all < .85 ? `, ${k.found} of ${k.all} lines still stand` : ''}` : k.m === 'has' ? `there, ${k.found} of ${k.all} lines` : k.m === 'check' ? `check, ${k.found} of ${k.all} lines are there` : k.m === 'not' ? `not there, ${k.found} of ${k.all} lines` : 'not looked up'
const open = r => opened.push(`${top}<h3>${esc(titleOf(r))}</h3><div class="m">${repoOf(r)}${who(r.first.own)} &nbsp;${day(r.ct)} ${clock(r.ct)} &nbsp;${esc(branchOf(r.first))} &nbsp;${r.first.c.sha.slice(0, 8)}</div>
<h4>Where it is</h4>${[...r.marks].sort((a, b) => names.indexOf(b[0].short) - names.indexOf(a[0].short)).map(([l, k]) => `<div class="row">${spot(k.m, l.short)}<span style="width:44px">${l.short}</span><span class="quiet">${PLACE(k)}</span>${k.m === 'not' || k.m === 'check' ? '<span class="btn">Port</span>' : ''}</div>`).join('')}
${words(r) ? `<h4>The commit says</h4><p>${esc(words(r))}</p>` : ''}${r.facts?.length ? r.facts.map(f => `<h4>${FACT[f.kind]} ${f.kind}</h4><div class="m">${esc(f.file.split('/').at(-1))}</div><code>${esc(f.line.trim())}</code>`).join('') : '<h4>The rules found nothing in it</h4>'}
<h4>${many(r.first.own.length, 'commit')}</h4>${r.first.own.slice(-6).reverse().map(c => `<div class="m">${esc(c.title)}</div>`).join('')}<h4>${many(r.files?.length ?? 0, 'file')}</h4>${(r.files ?? []).slice(0, 8).map(([s, f]) => `<div class="m">${s === 'A' ? 'new' : s === 'D' ? 'gone' : ''} ${esc(f.split('/').at(-1))}</div>`).join('')}`) - 1
const openBranch = (b, p) => opened.push(`${top}<h3>${esc(b.name)}</h3><div class="m">${repoOf(b)}${who(b.own)} &nbsp;${day(b.ct)} &nbsp;${forLines(b)} &nbsp;${cut(b)}</div>${state({ p, b }).length ? `<h4>${state({ p, b }).join(', ')}</h4>` : ''}<h4>${many(b.own.length, 'commit')} that no line has</h4>${b.own.slice(-12).reverse().map(c => `<div class="m">${day(c.ct)} &nbsp;${esc(c.title)}</div>`).join('')}`) - 1
const click = (n, fresh, r) => `data-n="${n}" data-fresh="${fresh ? 1 : 0}"${r ? ` data-c="${esc(clean(titleOf(r)))}"` : ''}`

const card = (edge, more = '') => `background:${C.raised};border:1px solid ${C.line};${edge ? `border-left:4px solid ${edge};` : ''}${more}`
const head = (x, y, text, tone, w = 0) => `<div class="head" style="left:${x}px;top:${y}px;color:${tone};${w ? `width:${w}px;text-align:center` : ''}">${text}</div>`
/** The name of the day in the margin, and how many updates by robots landed on it. */
const margin = (y, ct, bots, h = 20) => box(8, y, 94, h, `color:${C.quiet};font-size:12px;line-height:${h}px;white-space:nowrap`, `${day(ct)}${bots ? `<span title="${many(bots, 'update')} by robots" style="float:right;font-size:11px">${ICON.robot} ${bots}</span>` : ''}`)
const bold = r => r.fresh && r.kind === 'change' ? 'bold' : r.kind === 'change' && !r.port ? '' : 'soft'
/** The dots of a row on the upright lines, and a thin guide from its box to the last line that has it. It stops around a ring. */
function marks(r, y, X, from) {
  const some = [...r.marks].map(([l, k]) => [l.short, k]).filter(([, k]) => k.m !== 'none' && k.m !== 'part'), has = some.filter(([, k]) => k.m !== 'not').map(([n]) => X.get(n)), last = Math.min(...has), rings = some.filter(([, k]) => k.m === 'not').map(([n]) => X.get(n)).sort((a, b) => b - a)
  let s = '', x = from; for (const q of rings) if (q > last) { s += stroke(`M${x} ${y} H${q + 7}`, C.line, 1.5); x = q - 7 }
  return s + stroke(`M${x} ${y} H${last}`, C.line, 1.5) + some.map(([n, k]) => dot(X.get(n), y, r.kind === 'change' ? k.m : 'has', colour(n))).join('')
}
const rowOf = new Map(g.rows.filter(r => r.kind !== 'robots').flatMap(r => [...r.at].flatMap(([l, some]) => some.map(x => [l.repo + l.name + x.c.sha, r]))))
/** The row a line was cut from, when that lies in the 90 days. */
const bornAt = n => { for (const l of g.lines) if (l.short === n && l.born > 0) { const main = g.lines.find(o => o.repo === l.repo); for (let i = l.born - 1; i >= 0 && l.chain[i].ct > M.now - 90 * DAY; i--) { const r = rowOf.get(l.repo + main.name + l.chain[i].sha); if (r) return r } } }
/** While a change is open beside the picture, the own place is one line in the same corner. */
const corner = (top, more = '') => { D.now = (D.now ?? '') + box(PX, top, PW, 30, card('', `border:2px solid ${C.you};`), `<div class="one"><span style="color:${C.you}">${ICON.laptop}</span><b style="color:${C.you}">You are here</b><span class="t grow">${esc(you.branch ?? '')}</span><span class="c">${you.files ? `${many(you.files, 'file')} not committed` : ''}</span></div>`, 'only b work you', more); D.low = 44 }
let D = { what: what + how.filter(h => h !== 'open').map(h => ' ' + h).join(''), moment, sheet: '', svg: '', heads: '', opened }

// Release lines that ended are not in the picture; their number leads to them.
if (g.ended && what !== 'graph') D.heads += head(8, 72, `<span style="font-weight:400">${g.ended} older</span>`, C.quiet)
if (what === 'tree') {
  const sh = sheet(g.rows, far ? FAR : CLOSE), H = Math.max(sh.height, V), turn = is('turn'), Y = (y, h = 0) => turn ? H - y - h : H - sh.height + y
  const X = new Map(names.map((n, i) => [n, 114 + i * 34])), BX = X.get('main') + 26, BW = PX - 44 - BX, at = r => { const p = sh.at.get(r); return { y: Y(p.y, p.h), h: p.h, mid: Y(p.mid) } }
  const o = opening(g.rows, sh, V); Object.assign(D, { height: H, s: turn ? Math.max(0, H - V - o.s) : o.s, days: sh.days.map(d => [Y(d.y), day(d.ct)]) }); if (turn) D.days = []
  for (const n of names) {
    const from = bornAt(n), y0 = from ? at(from).mid : turn ? H : 0, x = X.get(n), end = turn ? 0 : H, k = turn ? -10 : 10
    D.svg += stroke(from ? `M${X.get('main')} ${y0} H${x + 10} Q${x} ${y0} ${x} ${y0 + k} V${end}` : `M${x} ${y0} V${end}`, colour(n), 2.5); D.heads += head(x - 30, 72, n, colour(n), 60)
  }
  D.heads += head(BX, 72, 'Landed', C.soft)
  for (const d of sh.days) { if (turn ? d.end !== sh.since - 2 : !d.line) D.svg += stroke(`M8 ${turn ? Y(d.end + 5) : Y(d.y - 5)} H${BX + BW}`, C.active, 1); D.sheet += margin(turn ? Y(d.end) : Y(d.y), d.ct, d.bots) }
  if (sh.since !== undefined) { const y = Y(sh.since + 13); D.svg += stroke(`M8 ${y} H${BX + BW}`, C.accent, 1.5); D.sheet += box(BX + BW - 214, y - 10, 200, 20, `color:${C.accent};background:${C.page};font-size:12px;font-weight:600;text-align:center`, `New since ${day(M.last)} ${clock(M.last)}`) }
  for (const r of g.rows) if (r.kind !== 'robots') {
    const p = at(r), edge = colour(lead(r)), t = `<span class="t grow ${bold(r)}">${esc(titleOf(r))}</span>`; D.svg += marks(r, p.mid, X, BX)
    if (r.kind !== 'change') { D.sheet += box(BX, p.y, BW, p.h, card(C.line), `<div class="one quiet">${kindIcon(r)}${t}</div>`, 'b thin'); continue }
    const n = open(r), cells = `<span class="c">${who(r.first.own)}</span>`
    if (far) D.sheet += box(BX, p.y, BW, p.h, card(edge), `<div class="one"><span class="soft">${kindIcon(r)}</span>${t}${r.port ? `<span class="c">port of ${day(r.origin[1].since)}</span>` : ''}${factsOf(r, false)}${two ? `<span class="c">${r.repo}</span>` : ''}${cells}</div>`, 'b change open', click(n, r.fresh, r))
    else if (r.port) D.sheet += box(BX, p.y, BW, p.h, card(edge), `<div class="one"><span class="soft">${ICON.port}</span>${t}<span class="c">${two ? r.repo + ' ' : ''}${portOf(r)}</span></div>`, 'b change open', click(n, r.fresh, r))
    else D.sheet += box(BX, p.y, BW, p.h, card(edge), `<div class="face">${kindIcon(r)}</div><div class="two"><div class="one">${t}${factsOf(r)}</div><div class="m">${repoOf(r)}${who(r.first.own)} &nbsp;${day(r.ct)} ${clock(r.ct)} &nbsp;${esc(branchOf(r.first))}${r.first.own.length > 1 ? ` &nbsp;${r.first.own.length} commits` : ''}</div></div>`, 'b change open', click(n, r.fresh, r))
  }
  // What is now: it stays while the time beside it moves. Your own place has the corner, above it what else lies here, above that what others have open.
  const shown = own ? own.own.slice(-4) : [], youH = 50 + (own ? shown.length * 24 + (own.own.length > 4 ? 18 : 0) : 0) + (you.files ? 32 : 0) + 6, line = far ? 27 : 47
  const room = V - 8 - youH - 24 - (mine.length ? mine.length * (far ? 29 : 51) + 24 : 0) - 24, bots = theirs.filter(b => b.bots), some = theirs.filter(b => !b.bots), order = (a, b) => (a.left?.ct ?? 0) - (b.left?.ct ?? 0) || a.ct - b.ct
  const lines = some.length * (line + 4) + (bots.length ? 30 : 0) <= room ? line : 26, fits = Math.floor((room - (bots.length ? 30 : 0) - 24) / (lines + 3)), left = some.length * (lines + 3) > room ? [...some].sort((a, b) => a.fresh - b.fresh || a.ct - b.ct).slice(0, some.length - fits) : []
  const from = b => { const r = b?.from; return r ? `data-from="${at(r).mid}" data-colour="${b.p === you ? C.you : colour(b.lines?.[0].short ?? 'main')}"` : '' }
  let html = '', y = 6; const put = (h, gap, css, inner, cls, more = '') => { html += box(PX, y, PW, h, css, inner, cls, more); y += h + gap }, title = (t, n = '') => put(20, 4, `color:${C.soft};font-size:13px;font-weight:600`, `<div class="one" style="padding:0">${t}<span class="right quiet small" style="font-weight:400">${n}</span></div>`, '')
  const server = () => {
    title('Open on the server', left.length ? `${left.length} more, the newest from ${day(Math.max(...left.map(b => b.ct)))}` : many(some.length, 'branch').replace('branchs', 'branches'))
    if (bots.length) put(26, 4, card(C.line), `<div class="one quiet">${ICON.robot}<span class="t">${many(bots.length, 'branch').replace('branchs', 'branches')} by robots</span></div>`, 'b thin')
    for (const b of some.filter(b => !left.includes(b)).sort(order)) {
      const n = openBranch(b), more = `${from(b)} ${click(n)}`, t = `<span class="t grow ${b.fresh ? 'bold' : ''}">${esc(nameOf(b))}</span>${b.fresh ? '<span class="new">new</span>' : ''}`, edge = colour(b.lines[0].short)
      if (lines === 26 || far) put(lines, 3, card(edge), `<div class="one"><span class="soft">${ICON.branch}</span>${t}<span class="c">${who(b.own)}</span></div>`, 'b work open', more)
      else put(lines, 4, card(edge), `<div class="two" style="left:10px;top:3px"><div class="one"><span class="soft">${ICON.branch}</span>${t}</div><div class="m">${repoOf(b)}${who(b.own)} &nbsp;${day(b.ct)} &nbsp;${[forLines(b), cut(b)].filter(Boolean).join(' &nbsp;')}</div></div>`, 'b work open', more)
    }
  }
  const here = () => {
    if (mine.length) title('Also on this computer')
    for (const x of mine) {
      const b = x.b, n = b ? openBranch(b, x.p) : -1, dash = onlyHere(x) ? `border:1.5px dashed ${C.you};` : '', t = `<span class="t grow">${esc(b?.name ?? x.p.branch ?? x.p.sha.slice(0, 8))}</span>`, more = `${b ? from(b) : ''} ${click(n)}`
      put(far ? 26 : 47, far ? 3 : 4, card('', dash), far ? `<div class="one"><span class="soft">${ICON.laptop}</span>${t}<span class="c">${state(x).at(-1) ?? ''}</span></div>` : `<div class="two" style="left:10px;top:3px"><div class="one"><span class="soft">${ICON.laptop}</span>${t}</div><div class="m">${repoOf(x)}<b>${state(x).join(', ')}</b> &nbsp;${b ? cut(b) : ''}</div></div>`, 'b work open', more)
    }
  }
  const me = () => {
    title(`<span style="color:${C.you}">You are here</span>`, `${you.folder}${two ? '' : ', the current project'}`)
    const rows = [own?.own.length > 4 ? `<div class="m" style="padding-left:8px">${own.own.length - 4} earlier commits</div>` : '', ...shown.map(c => { const only = shown.indexOf(c) >= shown.length - (own.ahead || (own.server ? 0 : 99)); return `<div class="one" style="height:24px"><svg width="11" height="11" class="i"><circle cx="5.5" cy="5.500" r="4" fill="${only ? 'none' : C.you}" stroke="${C.you}" stroke-width="1.500" ${only ? 'stroke-dasharray="2.200 1.600"' : ''}/></svg><span class="t grow">${esc(c.title)}</span><span class="c">${only ? 'only here' : day(c.ct)}</span></div>` }), you.files ? `<div class="one" style="height:26px;margin:3px 6px 0;border:1.500px dashed ${C.you};border-radius:5px">${ICON.pencil}<span class="t">${many(you.files, 'file')} not committed</span></div>` : ''].join('')
    put(youH, 0, card('', `border:2px solid ${C.you};`), `<div class="one" style="height:26px"><span style="color:${C.you}">${ICON.laptop}</span><span class="t bold grow">${esc(you.branch ?? you.sha.slice(0, 8))}</span></div><div class="m" style="padding:0 8px">${own ? [forLines(own), cut(own)].filter(Boolean).join(' &nbsp;') : you.behind ? `${you.behind} behind` : 'nothing of your own, and nothing is missing'}</div>${rows}`, 'b work you open', `${from(own ? { ...own, p: you } : { from: you.from, p: you })} data-wide="2.500" data-at="14" ${click(own ? openBranch(own, you) : -1)}`)
  }
  // "You are here" keeps its corner; what does not fill the side leaves its room free above.
  const parts = turn ? [me, here, server] : [server, here, me]
  for (const f of parts) { if (f !== parts[0]) y += 2; f() }
  if (!turn) { const down = V - 8 - y; html = html.replace(/top:(\d+)px;width:(\d+)px/g, (_, a, w) => `top:${+a + down}px;width:${w}px`) }
  D.now = `<div class="hides" style="left:0;top:0">${html.replace(/<div class="([^"]*)"/g, (m, c) => m)}</div>`
  corner(turn ? 6 : V - 36, `${from(own ? { ...own, p: you } : { from: you.from, p: you })} data-wide="2.500"`)
  D.heads += head(PX, 72, '<span class="hides">Not landed yet</span>', C.soft)
}

if (what === 'columns') {
  // Every branch a column, every change a box on it, parents above, children below: the family tree in so many words.
  const GAP = 16, X = new Map(), WIDE = new Map(names.map(n => [n, n === 'main' ? 262 : 160])); let x = 112; for (const n of names) { X.set(n, x); x += WIDE.get(n) + GAP } const OX = x + 4, OW = 212
  const free = new Map(names.map(n => [n, 14])), at = new Map(), bots = new Map(); let dayY, dayIs, last = 14
  for (const r of g.rows) if (r.kind === 'robots') bots.set(r.day, (bots.get(r.day) ?? 0) + [...r.at.values()].flat().length)
  for (const r of g.rows) if (r.kind !== 'robots') {
    const down = d => { const y = Math.max(...free.values()) + d; for (const n of names) free.set(n, y); return y }
    if (r.fresh && dayY === undefined) { dayY = down(12); D.svg += stroke(`M8 ${dayY} H${OX - GAP}`, C.accent, 1.5); D.sheet += box(X.get('main') + 40, dayY - 10, 190, 20, `color:${C.accent};background:${C.page};font-size:12px;font-weight:600;text-align:center`, `New since ${day(M.last)} ${clock(M.last)}`); down(18); dayIs = r.day === dayIs ? undefined : dayIs }
    if (r.day !== dayIs) { const first = dayIs === undefined; dayIs = r.day; last = down(first ? 0 : 8); if (!first) D.svg += stroke(`M8 ${last - 9} H${OX - GAP}`, C.active, 1); D.sheet += margin(last, r.ct, bots.get(r.day)); (D.days ??= []).push([last, day(r.ct)]) }
    const on = [...r.at.keys()].map(l => l.short), main = lead(r), y = Math.max(...free.values()), h = r.kind === 'change' ? main === 'main' ? 66 : 82 : 28; at.set(r, { y, h, mid: y + h / 2, x: X.get(main), w: WIDE.get(main), low: y + h })
    if (on.length > 1) { const xs = on.map(n => X.get(n)); D.svg += stroke(`M${Math.min(...xs) + 40} ${y + 14} H${Math.max(...xs)}`, C.line, 2) }
    if (r.kind === 'change') for (const [l, k] of r.marks) if (k.m !== 'now') D.svg += dot(X.get(l.short) + 20, y + 14, k.m, colour(l.short))
    for (const n of names) free.set(n, y + h + 14)
  }
  const bottom = Math.max(...free.values())
  // Open work: a column from the change it was cut from down to its box. Columns are used again below a box.
  const cols = [], when = b => { const r = g.rows.find(r => r.kind !== 'robots' && r.ct > b.ct); return r ? at.get(r).y : bottom }, chip = (b, icon, tone) => `<span class="chip" style="color:${tone};max-width:100%;overflow:hidden;text-overflow:ellipsis;display:inline-block">${icon} ${esc(b.name)}</span>`
  const others = [...mine.filter(m => m.b), ...theirs.filter(b => !b.bots).map(b => ({ b }))].map(o => { const p = at.get(o.b.from), y0 = p ? p.low : 0, h = 92 + (o.p?.files ? 30 : 0); return { ...o, p, y0, h, y: Math.max(when(o.b), y0 + 22) } }).sort((a, b) => a.y0 - b.y0 || a.y - b.y)
  for (const o of others) { let k = cols.findIndex(f => (o.p ? f <= o.y0 : f <= o.y - 14)); if (k < 0) k = cols.push(0) - 1; if (!o.p) o.y = Math.max(o.y, cols[k] + 14); cols[k] = o.y + o.h + 10; o.x = OX + (k + 1) * (OW + GAP) }
  const height = Math.max(bottom, ...cols, V) + 14, ownH = own ? 28 + Math.min(3, own.own.length) * 66 + (you.files ? 44 : 0) : 60, ownY = height - ownH - 14
  for (const n of names) { const from = bornAt(n), y0 = from ? at.get(from).low : 0, x = X.get(n) + 20; D.svg = stroke(from ? `M${X.get('main') + 20} ${y0} v4 q0 8 -8 8 H${x + 8} q-8 0 -8 8 V${height}` : `M${x} 0 V${height}`, colour(n), 2.5) + D.svg; D.heads += `<div class="head" style="left:${X.get(n)}px;top:72px"><span class="chip" style="color:${colour(n)};font-size:12px">${ICON.cloud} ${n}</span></div>` }
  const link = (p, x, y, tone, wide) => { D.svg += p ? stroke(`M${p.x + 20} ${p.low} v3 q0 7 7 7 H${x - 8} q8 0 8 8 V${y}`, tone, wide) : stroke(`M${x} ${y - 12} V${y}`, tone, wide) + dot(x, y - 12, 'has', tone) }
  for (const r of g.rows) if (r.kind !== 'robots') {
    const p = at.get(r), main = lead(r), n = r.kind === 'change' ? open(r) : -1
    for (const l of r.at.keys()) if (l.short !== main) D.sheet += box(X.get(l.short), p.y, WIDE.get(l.short), 28, card('', `border-top:3px solid ${colour(l.short)};`), `<div class="one quiet small">${r.kind === 'change' ? `${ICON.port}the same, ${clock(r.at.get(l)[0].c.ct)}` : ICON.tag + 'a release'}</div>`, 'b thin open', click(n))
    const css = card('', `border-top:3px solid ${colour(main)};`)
    if (r.kind !== 'change') D.sheet += box(p.x, p.y, p.w, 28, css, `<div class="one quiet small">${kindIcon(r)}<span class="t">${esc(titleOf(r))}</span></div>`, 'b thin')
    else D.sheet += box(p.x, p.y, p.w, p.h, css, `<div class="pad"><div class="wrap ${bold(r)}" style="${main === 'main' ? '' : '-webkit-line-clamp:3'}">${esc(titleOf(r))}</div><div class="m">${repoOf(r)}${r.port ? 'port, ' : ''}${who(r.first.own)} &nbsp;${clock(r.ct)}${factsOf(r, false)}</div></div>`, 'b change open', click(n, r.fresh, r))
  }
  for (const { b, p, x, y, y0, h, p: _, ...o } of others) {
    const tone = o.p ? C.you : colour(b.lines[0].short); link(p, x + 20, y, colour(b.lines[0].short), 1.5)
    D.sheet += box(x, y, OW, 20, `background:${C.page}`, chip(b, b.local ? ICON.laptop : ICON.cloud, b.local ? C.you : tone), '') + box(x, y + 24, OW, 64, card('', b.server || !b.local ? `border-top:3px solid ${tone};` : `border:1.500px dashed ${C.you};`), `<div class="pad"><div class="wrap ${b.fresh ? 'bold' : ''}">${esc(say(b.own.at(-1).title))}</div><div class="m">${b.fresh ? '<b>new</b> &nbsp;' : ''}${repoOf(b)}${who(b.own)} &nbsp;${day(b.ct)} &nbsp;${b.own.length > 1 ? many(b.own.length, 'commit') : ''}</div></div>`, 'b work open', click(openBranch(b)))
  }
  const ox = OX, p = at.get(own ? own.from : you.from); link(p, ox + 20, ownY, C.you, 2.5); let y = ownY
  D.sheet += box(ox, y - 24, 110, 20, `background:${C.you};color:${C.on};border-radius:9px;font-size:12px;font-weight:600;text-align:center`, 'You are here') + box(ox, y, OW, 22, `background:${C.page}`, chip({ name: you.branch }, ICON.laptop, C.you), 'b work you'); y += 26
  for (const c of own?.own.slice(-3) ?? []) { const only = own.own.indexOf(c) >= own.own.length - (own.ahead || (own.server ? 0 : 99)); D.svg += stroke(`M${ox + 20} ${y} v66`, C.you, 2.5); D.sheet += box(ox, y, OW, 52, card('', `border:${only ? '1.500px dashed' : '2px solid'} ${C.you};`), `<div class="pad" style="padding-top:3px"><div class="t small">${esc(c.title)}</div><div class="m">${day(c.ct)}${only ? ', only here' : ''}</div></div>`, 'b', click(openBranch(own, you))); y += 66 }
  if (you.files) D.sheet += box(ox, y, OW, 32, card('', `border:1.500px dashed ${C.you};`), `<div class="one small">${ICON.pencil}${many(you.files, 'file')} not committed</div>`, 'b')
  corner(V - 36)
  Object.assign(D, { height, width: OX + (cols.length + 1) * (OW + GAP) + 20, s: Math.min(height - V, dayY === undefined ? 1e9 : Math.max(0, height - V)), x: 0 })
}

if (what === 'list') {
  const ROW = 28, X = new Map(names.map((n, i) => [n, 114 + i * 34])), BX = X.get('main') + 22, BW = W - BX - 16; let y = 6
  for (const n of names) D.heads += head(X.get(n) - 30, 72, n, colour(n), 60)
  const cells = (icon, title, cls, b, own, ct, extra = '') => `<div class="one"><span class="soft">${icon}</span><span class="t grow ${cls}">${esc(title)}</span>${extra}<span class="c hides" style="width:220px">${b}</span><span class="c" style="width:130px">${own}</span><span class="c" style="width:38px">${ct}</span></div>`
  const places = [{ p: you, b: own, repo: you.repo }, ...mine]
  for (const x of places) { const me = x.p === you; D.sheet += box(BX, y, BW, ROW - 2, me ? card('', `border:2px solid ${C.you};`) : onlyHere(x) ? card('', `border:1.500px dashed ${C.you};`) : card(''), `<div class="one"><span style="color:${C.you}">${ICON.laptop}</span>${me ? `<b style="color:${C.you}">You are here</b>` : ''}<span class="t ${me ? 'bold' : ''}">${esc(x.b?.name ?? x.p.branch)}</span><span class="c grow">${repoOf(x)}${state(x).join(', ')}</span><span class="c hides">${x.b ? `${forLines(x.b)} ${cut(x.b)}` : x.p.behind ? `${x.p.behind} behind` : ''}</span></div>`, `b row work open ${me ? 'you' : ''}`, click(x.b ? openBranch(x.b, x.p) : -1)); y += ROW }
  const machines = theirs.filter(b => b.bots).length; if (machines) { D.sheet += box(BX, y, BW, ROW - 2, '', `<div class="one quiet">${ICON.robot}<span class="t">${many(machines, 'branch').replace('branchs', 'branches')} by robots</span></div>`, 'b thin'); y += ROW }
  y += 8; const top = y, events = [...g.rows.map(r => ({ r, ct: r.ct, day: r.day, f: r.fresh })), ...theirs.filter(b => !b.bots).map(b => ({ b, ct: b.ct, day: dayOf(b.ct), f: b.ct > M.last }))].sort((a, b) => b.day - a.day || b.f - a.f || (a.r && b.r ? g.rows.indexOf(b.r) - g.rows.indexOf(a.r) : b.ct - a.ct)); let is, since
  const bots = new Map(); for (const { r } of events) if (r?.kind === 'robots') bots.set(r.day, (bots.get(r.day) ?? 0) + [...r.at.values()].flat().length)
  for (const e of events) {
    if (!e.f && since === undefined) { since = y; if (y > top) { D.svg += stroke(`M8 ${y + 9} H${W - 16}`, C.accent, 1.5); D.sheet += box(BX, y - 1, 200, 20, `color:${C.accent};background:${C.page};font-size:12px;font-weight:600;text-align:center`, `New since ${day(M.last)} ${clock(M.last)}`); y += 20 } }
    if (e.day !== is) { is = e.day; D.svg += stroke(`M8 ${y} H${W - 16}`, C.active, 1); D.sheet += margin(y, e.ct, bots.get(e.day), ROW); (D.days ??= []).push([y, day(e.ct)]) }
    if (e.r?.kind === 'robots') { if (events.filter(o => o.day === e.day).length === 1) y += ROW; continue }
    if (e.r) { const r = e.r; D.svg += marks(r, y + 14, X, X.get('main')); D.sheet += box(BX, y, BW, ROW, '', r.kind === 'change' ? cells(kindIcon(r), titleOf(r), bold(r), r.port ? portOf(r) : repoOf(r) + esc(branchOf(r.first)), who(r.first.own), clock(r.ct), factsOf(r)) : `<div class="one quiet">${kindIcon(r)}<span class="t">${esc(titleOf(r))}</span></div>`, r.kind === 'change' ? 'b row change open' : 'b thin', r.kind === 'change' ? click(open(r), r.fresh, r) : '') }
    else D.sheet += box(BX, y, BW, ROW, '', cells(ICON.branch, nameOf(e.b), e.b.fresh ? 'bold' : '', `${repoOf(e.b)}open${forLines(e.b) ? ', ' + forLines(e.b) : ''}${e.b.behind ? `, ${e.b.behind} behind` : ''}`, who(e.b.own), clock(e.b.ct), e.b.fresh ? '<span class="new">new</span>' : ''), 'b row work open', click(openBranch(e.b)))
    y += ROW
  }
  D.svg = names.map(n => stroke(`M${X.get(n)} ${top} V${y + 12}`, colour(n), 2.5)).join('') + D.svg; Object.assign(D, { height: Math.max(V, y + 12), s: 0, narrow: PX - BX - 12 })
}

if (what === 'graph') {
  // As shipped programs draw it, merges folded, newest on top. Better than any of them by our titles, without robots, and with dots that say where else a change is.
  const ROW = 28, STEP = 15, order = [...names].reverse(), rows = [], lanes = []
  for (const r of g.rows) if (r.kind !== 'robots') for (const [l, some] of r.at) for (const x of some) rows.push({ r, l, x, ct: x.c.ct, i: l.on.get(x.c.sha) })
  const opens = g.opens.filter(b => !b.bots); for (const b of opens) b.own.forEach((c, i) => rows.push({ b, c, ct: c.ct, i, tip: i === b.own.length - 1 }))
  const heads = new Map(); for (const e of rows) { const k = e.r ? e.l.repo + e.l.name : 'b' + e.b.repo + e.b.name; if (!heads.has(k)) heads.set(k, []); heads.get(k).push(e) } for (const q of heads.values()) q.sort((a, b) => a.i - b.i)
  const list = []; while (heads.size) { const [k, q] = [...heads].sort((a, b) => b[1].at(-1).ct - a[1].at(-1).ct)[0]; list.push(q.pop()); if (!q.length) heads.delete(k) }
  let y = 6 + (you.files ? ROW : 0); for (const e of list) { e.y = y; y += ROW } const height = y + 10, H = Math.max(V, height)
  const rowY = (repo, line, c) => { for (; c; c = each.find(e => e.lines[0].repo === repo).all.get(c.parents[0])) { const e = list.find(e => e.x && e.l.repo === repo && e.l.short === line && e.x.c.sha === c.sha); if (e) return e.y + 14; if (c.ct < M.now - 90 * DAY) return H } return H }
  for (const b of opens) { const mineRows = list.filter(e => e.b === b); b.y0 = you.b === b && you.files ? 6 : mineRows[0].y; b.y1 = b.left ? rowY(b.repo, b.lines[0].short, b.left) : H }
  const used = []; for (const b of [...opens].sort((a, b) => a.y0 - b.y0)) { let k = used.findIndex(u => u < b.y0); if (k < 0) k = used.push(0) - 1; used[k] = b.y1; b.lane = order.length + k }
  const LX = k => 16 + k * STEP, DX = LX(order.length + used.length) + 6, TX = DX + names.length * 14 + 10, laneOf = n => order.indexOf(n)
  for (const n of order) { const from = bornAt(n), first = list.find(e => e.l?.short === n)?.y ?? 6; D.svg += from ? stroke(`M${LX(laneOf(n))} ${first + 14} V${rowY(from.repo, 'main', [...from.at.values()][0][0].c) - 14} L${LX(0)} ${rowY(from.repo, 'main', [...from.at.values()][0][0].c)}`, colour(n), 2) : stroke(`M${LX(laneOf(n))} ${first + 14} V${H}`, colour(n), 2) }
  for (const b of opens) D.svg += stroke(`M${LX(b.lane)} ${b.y0 + 14} V${Math.max(b.y0 + 14, b.y1 - 12)} L${LX(laneOf(b.lines[0].short))} ${b.y1}`, b === own ? C.you : C.quiet, b === own ? 2.5 : 1.5)
  names.forEach((n, i) => { D.heads += `<div class="head" style="left:${DX + i * 14 + 1}px;top:78px;color:${colour(n)};font-size:10px;transform:rotate(-55deg);transform-origin:0 100%">${n}</div>` }); D.heads += head(TX + 6, 72, 'Newest first, merges folded', C.soft)
  const chip = (t, tone, icon) => `<span class="chip" style="color:${tone}">${icon} ${esc(t)}</span>`, cells = (a, title, cls, w, ct) => `<div class="one">${a}<span class="t grow ${cls}">${esc(title)}</span><span class="c hides" style="width:130px">${w}</span><span class="c hides" style="width:104px">${day(ct)} ${clock(ct)}</span></div>`
  if (you.files) { const lane = own ? own.lane : laneOf('main'); D.svg += `<circle cx="${LX(lane)}" cy="20" r="5" fill="${C.page}" stroke="${C.you}" stroke-width="1.500" stroke-dasharray="2.200 1.600"/>`; D.sheet += box(TX, 6, W - TX - 16, ROW, '', `<div class="one"><span style="color:${C.you}">${ICON.pencil}</span><span class="t">${many(you.files, 'file')} not committed</span></div>`, 'b') }
  const tips = new Set()
  for (const e of list) {
    if (e.r) { const n = e.l.short, k = e.l.repo + n, first = !tips.has(k); tips.add(k); D.svg += dot(LX(laneOf(n)), e.y + 14, 'has', colour(n)); if (e.r.kind === 'change') for (const [l, m] of e.r.marks) D.svg += dot(DX + names.indexOf(l.short) * 14 + 7, e.y + 14, m.m === 'now' ? 'has' : m.m, colour(l.short)); D.sheet += box(TX, e.y, W - TX - 16, ROW, '', cells((first ? chip(n, colour(n), ICON.cloud) : '') + (e.r.kind === 'change' ? '' : `<span class="quiet">${kindIcon(e.r)}</span>`), say(pull(e.x) || e.x.c.title), e.x.c.ct > M.last && e.r.kind === 'change' ? 'bold' : e.r.kind === 'change' ? '' : 'quiet', who(e.x.own), e.ct), e.r.kind === 'change' ? 'b row change open' : 'b thin', e.r.kind === 'change' ? click(open(e.r), e.x.c.ct > M.last, e.r) : '') }
    else { const b = e.b, me = b === own; D.svg += dot(LX(b.lane), e.y + 14, 'has', me ? C.you : C.quiet); D.sheet += box(TX, e.y, W - TX - 16, ROW, '', cells(e.tip ? chip((me ? 'You are here: ' : '') + b.name, me || b.local ? C.you : C.soft, b.local ? ICON.laptop : ICON.cloud) : '', e.c.title, 'soft', esc(e.c.who), e.ct), `b row work open ${me && e.tip ? 'you' : ''}`, click(openBranch(b))) }
  }
  Object.assign(D, { height: H, s: 0, narrow: PX - TX - 12 })
}

const bar = `<b style="font-size:16px;margin-right:6px">Changes</b>${(two ? ['All', ...each.map(e => e.lines[0].repo)] : [each[0].lines[0].repo]).map((n, i) => `<span class="pill ${i ? '' : 'on'}">${n}</span>`).join('')}<span class="pill">${ICON.branch} ${g.branches} branches</span><span class="pill" style="color:${C.you}">Here</span>${what === 'tree' ? `<span class="pill">- &nbsp;${far ? 'rows' : 'boxes'}&nbsp; +</span>` : ''}<span class="pill" style="border:0">fetched today 09:26</span>
<span style="margin-left:auto;color:${C.accent};font-weight:600">${news.length ? `${many(news.length - ports, 'change')}${ports ? ` and ${many(ports, 'port')}` : ''} since ${day(M.last)}` : `nothing new since ${day(M.last)}`}</span><span id="more"></span>${known ? `<span class="pill">${known} with a fact</span>` : ''}<span class="pill">Ask</span>`
const much = r => 3 * r.facts.length + (words(r) ? 2 : 0) + ([...r.marks.values()].some(k => k.m === 'not' || k.m === 'check') ? 1 : 0), best = news.filter(r => !r.port).sort((a, b) => much(b) - much(a))[0], first = is('open') && best ? opened.findIndex(o => o.includes(best.first.c.sha.slice(0, 8))) : -1
// from=2026-05-28: travelled back to that day.
const back = how.find(h => h.startsWith('from='))?.slice(5); if (back) { const d = D.days.findLast(([, n]) => n === day(Date.parse(back) / 1000)); if (d) D.s = Math.max(0, d[0] - 200) }
writeFileSync(out, page({ ...D, top: bar, open: first }))
```

### shot.sh

```sh
# sh shot.sh <tree|columns|list|graph> <moment> [far] [turn] [light] [open]: a picture and its counts, from a browser without a window
EDGE="/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"; D="$(pwd -W)"; n="$(echo "$*" | tr ' ' '-')"; w=$1; m=$2; shift 2
node --max-old-space-size=700 paint.mjs $w $m $n.html "$@" || exit 1
set -- --headless=new --disable-gpu --no-first-run --user-data-dir="$D/edge" --window-size=1376,1040 --hide-scrollbars --virtual-time-budget=2000
"$EDGE" "$@" --screenshot="$D/$n.png" "file:///$D/$n.html" >/dev/null 2>&1
"$EDGE" "$@" --dump-dom "file:///$D/$n.html" 2>/dev/null | grep -o '{"what[^<]*'
```

### head.mjs

```js
// What 90 days of one morning are: commits, landings, rows: node head.mjs <moment> ...
import { gatherAt } from './picture.mjs'
import { MOMENTS } from './moments.mjs'
import { DAY } from './model.mjs'
for (const k of process.argv.slice(2)) {
  const M = MOMENTS[k], g = gatherAt(M), from = M.now - 90 * DAY, reached = new Set(), landed = [], n = {}
  for (const l of g.lines) for (const x of l.landings) if (x.c.ct > from && x.c.ct <= M.now && l.on.get(x.c.sha) >= l.born) { landed.push(x); reached.add(x.c.sha); x.own.forEach(c => reached.add(c.sha)) }
  for (const r of g.rows) { const kind = r.kind === 'change' ? r.port ? 'later port' : 'change' : r.kind; n[kind] = (n[kind] ?? 0) + 1 }
  console.log(k, g.lines.map(l => l.short).join(' '), '|', reached.size, 'commits on them,', landed.length, 'landings,', landed.filter(x => !x.bots && !x.tool).length, 'by people |', JSON.stringify(n))
}
```

### mornings.mjs

```js
// Every working morning of a period: is a landing lost, is the order on every line git's, is what came in sight, and how much of the open work is tied to its change.
// node mornings.mjs 2026-01-12 2026-03-06 [ui] > a.json (two months take about a minute and 800 MB), then node mornings.mjs sum a.json b.json ...
import { readFileSync } from 'node:fs'
import { gatherAt, sheet, opening, CLOSE, FAR, REPOS } from './picture.mjs'
import { DAY } from './model.mjs'
const [, , from, to, which = 'backend'] = process.argv, V = 940, repo = REPOS.find(r => r.name === which), AWAY = [1, 3, 5, 10]
if (from === 'sum') {
  const all = process.argv.slice(3).map(f => JSON.parse(readFileSync(f))), n = {}; for (const x of all) for (const [k, v] of Object.entries(x)) n[k] = k.startsWith('most') ? Math.max(n[k] ?? 0, v) : Array.isArray(v) ? [...(n[k] ?? []), ...v] : (n[k] ?? 0) + v
  for (const [k, v] of Object.entries(n)) if (Array.isArray(v)) { v.sort((a, b) => a - b); n[k] = `least ${v[0]}, middle ${v[v.length >> 1]}, most ${v.at(-1)}` }
  console.log(n); process.exit()
}
const work = []; for (let d = Date.parse(from) / 1000 - 21 * DAY; d <= Date.parse(to) / 1000; d += DAY) if (![0, 6].includes(new Date(d * 1000).getUTCDay())) work.push(d)
const n = {}, add = (k, v = 1) => { n[k] = (n[k] ?? 0) + v }, most = (k, v) => { n['most ' + k] = Math.max(n['most ' + k] ?? 0, v) }, put = (k, v) => { (n[k] ??= []).push(v) }
for (const [i, d] of work.entries()) {
  if (d < Date.parse(from) / 1000) continue
  const now = d + 1.5 * 3600
  for (const back of AWAY) {
    const g = gatherAt({ now, last: work[i - back] + 9.5 * 3600, repo }), news = g.rows.filter(r => r.fresh && r.kind === 'change'), k = `${back} days away, `
    if (news.length) add(k + 'mornings with news'); most(k + 'new rows', news.length)
    for (const [name, size] of [['close', CLOSE], ['far', FAR]]) {
      const sh = sheet(g.rows, size), o = opening(g.rows, sh, V); if (news.length && o.seen === o.news) add(k + 'all of it in sight ' + name); if (o.atEnd) add(k + 'opens at the lower end ' + name)
      if (back === 1) put('whole changes on the screen ' + name, g.rows.filter(r => r.kind === 'change' && sh.at.get(r).y >= o.s && sh.at.get(r).y + sh.at.get(r).h <= o.s + V).length)
    }
    if (back > 1) continue
    add('mornings'); put('lines', g.lines.length); add('new changes', news.filter(r => !r.port).length); add('new ports', news.filter(r => r.port).length)
    for (const l of g.lines) {
      // Every landing of the 90 days in exactly one row. A merge that only carries another line is none.
      const at = new Map(); for (const r of g.rows) for (const x of r.at.get(l) ?? []) { if (at.has(x)) add('landings in two rows'); at.set(x, r) }
      const want = l.landings.filter(x => x.c.ct > now - 90 * DAY && x.c.ct <= now && l.on.get(x.c.sha) >= l.born && !(x.merge && g.lines.some(o => o !== l && o.on.has(x.c.parents[1]) && !l.on.has(x.c.parents[1]))))
      add('landings', want.length); add('landings without a row', want.filter(x => !at.has(x)).length)
      const order = want.filter(x => !x.bots); for (let j = 1; j < order.length; j++) { const a = at.get(order[j - 1]), b = at.get(order[j]); if (a && b && a !== b) { add('neighbours on a line'); add('neighbours against git', g.rows.indexOf(b) < g.rows.indexOf(a) ? 1 : 0) } }
    }
    for (let j = 1; j < g.rows.length; j++) add('a later day above an earlier one', g.rows[j].day < g.rows[j - 1].day ? 1 : 0)
    put('rows of people', g.rows.filter(r => r.kind === 'change').length); add('rows, changes', g.rows.filter(r => r.kind === 'change' && !r.port).length); add('rows, ports', g.rows.filter(r => r.port).length); add('rows, releases', g.rows.filter(r => r.kind === 'release').length)
    const people = g.opens.filter(b => !b.bots); put('open branches of people', people.length); add('open branches, all', people.length); add('open branches cut from a change of the 90 days', people.filter(b => b.from).length); if (people.length > 21) add('mornings with more than 21 open branches')
    for (const [name, size] of [['close', CLOSE], ['far', FAR]]) { const sh = sheet(g.rows, size), { s } = opening(g.rows, sh, V); add('open branches joined to their change at the opening ' + name, people.filter(b => b.from && sh.at.get(b.from).mid >= s).length) }
  }
}
console.log(JSON.stringify(n)); console.error(Math.round(process.memoryUsage().rss / 1e6) + ' MB, ' + process.uptime().toFixed(0) + ' s')
```

### content.mjs

```js
// Can a dot be believed? What the commits say about every change on every other line, against its lines of code on that line: node content.mjs <moment> ...
import { gatherAt, titleOf, REPOS } from './picture.mjs'
import { MOMENTS } from './moments.mjs'
import { look, judge } from './look.mjs'
const table = {}, odd = []; let changes = 0
for (const k of process.argv.slice(2)) {
  const g = gatherAt(MOMENTS[k]), rows = g.rows.filter(r => r.kind === 'change' && !r.port), pairs = rows.flatMap(r => [...r.marks.keys()].filter(l => l !== r.first.line).map(l => ({ r, x: r.first, l }))), seen = look(REPOS[0].dir, pairs)
  changes += rows.length
  for (const { r, x, l } of pairs) {
    const n = seen.get(x.c.sha + l.name), says = judge(n), m = { now: 'large dot', has: 'small dot', part: 'half', none: 'empty' }[r.marks.get(l).m]
    if (says === 'none') continue
    table[m] ??= { has: 0, check: 0, not: 0 }; table[m][says]++
    if (m.endsWith('dot') && says !== 'has') odd.push(`${k} ${m} ${says} ${n.found} of ${n.all} on ${l.short}: ${titleOf(r).slice(0, 80)}`)
  }
}
console.log(changes, 'changes'); console.table(table); console.log(odd.join('\n'))
```

### lines.mjs

```js
// Which server branches are lines, and when does one end? Four public projects, today and month by month through three years: node lines.mjs
// Needs, in the folder lines: for r in spring-projects/spring-boot keycloak/keycloak openmrs/openmrs-core; do git clone --bare --filter=tree:0 https://github.com/$r.git lines/$(basename $r).git; done
import { execFileSync } from 'node:child_process'
const DAY = 86400, YEARS = 3, bot = w => /\[bot\]|dependabot|github-actions|^renovate/i.test(w)
const end = { '90 days without a commit': (l, i, T) => l.last(T) <= T - 90 * DAY, 'not one of the newest three': (l, i) => i >= 3, 'both': (l, i, T) => i >= 3 && l.last(T) <= T - 90 * DAY }
for (const [name, dir] of [['DSpace', 'backend.git'], ['Spring Boot', 'lines/spring-boot.git'], ['Keycloak', 'lines/keycloak.git'], ['OpenMRS core', 'lines/openmrs-core.git']]) {
  const git = (...a) => execFileSync('git', ['-C', dir, ...a], { maxBuffer: 1 << 29, env: { ...process.env, GIT_NO_LAZY_FETCH: '1' } }).toString().trim(), first = new Map(), when = new Map(), who = new Map()
  for (const l of git('log', '--all', '--format=%H%x00%ct%x00%P%x00%aN').split('\n')) { const [h, t, p, w] = l.split('\0'); first.set(h, p.split(' ')[0]); when.set(h, +t); who.set(h, w) }
  const refs = git('for-each-ref', '--format=%(refname:lstrip=2) %(objectname)', 'refs/heads').split('\n').map(x => x.split(' ')), main = refs.find(([n]) => ['develop', 'dev', 'main', 'master', 'trunk'].includes(n)), now = Math.max(...refs.map(([, s]) => when.get(s)))
  // Release tags only: the name of the tag holds a version.
  const tags = git('for-each-ref', '--format=%(refname:short) %(*objectname) %(objectname)', 'refs/tags').split('\n').map(x => x.split(' ')).filter(([n]) => /\d+[._]\d+/.test(n)).map(([, a, b]) => a || b)
  const chain = s => { const out = []; for (let h = s; h && when.has(h); h = first.get(h)) out.push(h); return out }, onMain = new Set(chain(main[1])), own = new Map(refs.map(([n, s]) => [n, chain(s).filter(h => !onMain.has(h))]))
  // A tag belongs to the branch on which, going back from it, the first commit lies. When one branch was cut from another, both hold it: it is the older one's, whose tip lies on the other, else the longer one's.
  const holds = new Map(); for (const [n, c] of own) for (const h of c) { if (!holds.has(h)) holds.set(h, []); holds.get(h).push(n) }
  const tip = new Map(refs), sets = new Map([...own].map(([n, c]) => [n, new Set(c)])), tagged = new Map()
  for (const t of tags) { let h = t; while (h && when.has(h) && !onMain.has(h) && !holds.has(h)) h = first.get(h); if (!h || !holds.has(h)) continue
    const n = [...holds.get(h)].sort((x, y) => (sets.get(y).has(tip.get(x)) ? -1 : 0) || (sets.get(x).has(tip.get(y)) ? 1 : 0) || sets.get(y).size - sets.get(x).size)[0]; tagged.set(n, Math.min(tagged.get(n) ?? Infinity, when.get(t))) }
  const lines = refs.filter(([n]) => n !== main[0] && own.get(n).length).map(([n]) => { const c = own.get(n), by = c.filter(h => !bot(who.get(h))).map(h => when.get(h)), born = when.get(c.at(-1)); return { n, born, from: /^(release|support)/.test(n) ? born : tagged.get(n) ?? Infinity, last: T => by.find(t => t <= T) ?? 0, next: T => by.findLast(t => t > T) ?? Infinity } }).filter(l => l.from < Infinity).sort((a, b) => b.born - a.born)
  const alive = T => lines.filter(l => l.from <= T).map((l, i) => ({ l, ended: end.both(l, i, T) }))
  console.log(`\n${name}: ${refs.length} branches, ${lines.length} of them were lines of a release at some time (${lines.map(l => l.n).join(', ')}). Now: ${[main[0], ...alive(now).filter(x => !x.ended).map(x => x.l.n)].join(', ')}`)
  for (const [what, is] of Object.entries(end)) {
    let shown = [], wrong = 0, idle = 0, dropped = 0; const again = new Set()
    for (let T = now - YEARS * 365 * DAY; T <= now - 365 * DAY; T += 30 * DAY) {
      const some = lines.filter(l => l.from <= T); let n = 0
      some.forEach((l, i) => { const comes = l.next(T) <= T + 365 * DAY; if (is(l, i, T)) { dropped++; if (comes) { wrong++; again.add(l.n) } } else { n++; if (!comes) idle++ } }); shown.push(n)
    }
    console.log(`  a line ends when ${what.padEnd(28)}: ${String(Math.min(...shown)).padStart(2)} to ${String(Math.max(...shown)).padStart(2)} lines beside ${main[0]}; dropped although people worked on it again within a year: ${wrong} of ${dropped} (${[...again].slice(0, 6).join(', ')}); shown without any work for a year: ${idle} of ${shown.reduce((a, b) => a + b, 0)}`)
  }
}
```

### same.mjs

```js
// Does a staged folder, read with git alone, give what the rebuilt morning gives? And what does it cost? node same.mjs <moment>
import { gatherAt, gatherFrom, REPOS, titleOf } from './picture.mjs'
import { stage } from './stage.mjs'
import { MOMENTS } from './moments.mjs'
import { fill } from './look.mjs'
const key = process.argv[2], M = MOMENTS[key], base = stage(key), text = g => g.rows.map(r => `${r.kind} ${r.day} ${r.fresh} ${titleOf(r)} ${[...r.marks].map(([l, k]) => l.name + k.m).join()}`).join('\n')
for (const R of REPOS.slice(0, M.repos ?? 1)) {
  const t = performance.now(), b = gatherFrom(`${base}/${R.name}`, { name: R.name, ...M }), read = performance.now() - t, same = text(gatherAt({ ...M, repo: R })) === text(b), t2 = performance.now(), n = fill(`${base}/${R.name}`, b.rows.filter(r => r.kind === 'change').slice(-27)), look = performance.now() - t2
  const names = b.opens.reduce((s, o) => s + o.names.length, 0)
  console.log(`${key} ${R.name}: ${same ? 'the same rows' : 'NOT THE SAME ROWS'}, read in ${read.toFixed(0)} ms; one far screen: ${n} empty or half places looked up in ${look.toFixed(0)} ms; ${b.branches} branches: ${b.lines.length} lines, ${b.ended} older, ${names} open, ${b.branches - b.lines.length - b.ended - names} quiet or landed`)
}
```

### answers.mjs

```js
// The right answers to the three questions of the look, from the same reading as the pictures: node answers.mjs <moment>
import { gatherFrom, REPOS, titleOf, many } from './picture.mjs'
import { stage } from './stage.mjs'
import { MOMENTS } from './moments.mjs'
import { fill } from './look.mjs'
const key = process.argv[2], M = MOMENTS[key], dir = `${stage(key)}/${REPOS[0].name}`, g = gatherFrom(dir, { name: REPOS[0].name, now: M.now, last: M.last }), you = g.places[0], own = you.b
fill(dir, g.rows.filter(r => r.fresh)); const news = g.rows.filter(r => r.fresh && r.kind === 'change'), on = l => r => r.marks.get(l).m
// The release line that parts the new changes most evenly, so that neither "all" nor "none" is the answer.
const missing = l => news.filter(r => ['not', 'check'].includes(on(l)(r))).length, line = g.lines.slice(1).sort((a, b) => Math.abs(2 * missing(a) - news.length) - Math.abs(2 * missing(b) - news.length))[0]
console.log(`\n${key}: you are ${M.you}. ${news.filter(r => !r.port).length} changes and ${news.filter(r => r.port).length} ports are new, ${g.opens.filter(b => !b.bots).length} branches are open`)
console.log(`A. Which of the new changes is not on ${line.short}?`); for (const r of news.filter(r => !r.port && ['not', 'check'].includes(on(line)(r)))) console.log(`   ${on(line)(r) === 'check' ? 'only a part of: ' : ''}${titleOf(r)}`)
console.log('B. What is not on the server?'); for (const p of g.places) console.log(`   ${p.folder}, ${p.branch}: ${[p.b && !p.b.server ? 'the whole branch' : p.unpushed ? many(p.unpushed, 'commit') : '', p.files ? many(p.files, 'file') + ' not committed' : ''].filter(Boolean).join(', ') || 'nothing'}`); for (const b of g.opens.filter(b => b.local && !g.places.some(p => p.b === b))) console.log(`   ${b.name}: ${b.server ? `${b.ahead} commits` : 'the whole branch'}`)
if (own) console.log(`C. Which change was your branch cut from, and how many came on ${own.lines[0].short} since?\n   ${own.from ? titleOf(own.from) : `one from ${new Date(own.left.ct * 1000).toDateString()}, older than 90 days`}; ${own.behind}`)
```

### The right answers for the look

**Not to be read by Firda before the look.**

```
apr: you are AdamF42. 4 changes and 0 ports are new, 21 branches are open
A. Which of the new changes is not on 9_x?
   fix(#9663): Add configurable limit to CSV metadata import
   Centralized IIIF checks cleanup
   test(#9611): Fix AccessConditionOptionMatcher validation logic
B. What is not on the server?
   backend, task/main/DURACOM-473: the whole branch, 3 files not committed
   backend-2, task/main/DURACOM-471: 2 files not committed
   task/main/DURACOM-468: the whole branch
C. Which change was your branch cut from, and how many came on main since?
   [Docker] Update all Docker Compose scripts to allow for environment variable overrides (Backend port); 4

jul: you are Tina Schoenborn. 3 changes and 0 ports are new, 14 branches are open
A. Which of the new changes is not on 10_x?
   Minor dependabot rule updates.
B. What is not on the server?
   backend, fix-version-history-nullpointer: the whole branch, 1 file not committed
   backend-2, set-cors-max-age-header: 2 files not committed
C. Which change was your branch cut from, and how many came on main since?
   Fix unit conversion in BitstreamStorageServiceImpl::isRecent method; 4

aug: you are bram-atmire. 3 changes and 0 ports are new, 15 branches are open
A. Which of the new changes is not on 10_x?
   Report actual target directory in batch import unzip error log
   Fix bug where workflow item would trigger a nullpointer when checked for versionhistory
B. What is not on the server?
   backend, fix/access-by-token-precheck-followup: 1 commit, 1 file not committed
   backend-2, fix-logo-permission-narrowing-12839: 2 files not committed
   hotfix-for-endless-loop-in-doi-batch-processing: the whole branch
C. Which change was your branch cut from, and how many came on main since?
   [DSpace-CRIS] Bulk Import from Excel File (Backend); 11

sep: you are Kim Shepherd. 4 changes and 2 ports are new, 14 branches are open
A. Which of the new changes is not on 8_x?
   Harden OAI ingestion crosswalk resource handling
   Harden item-request token validation
B. What is not on the server?
   backend, backport-13056-to-dspace-10_x: the whole branch, 3 files not committed
   backend-2, fix/process_endpoint_service_delete: 1 file not committed
   task/main/DURACOM-443: the whole branch
C. Which change was your branch cut from, and how many came on 10_x since?
   ItemImport process I/O improvements and better validation; 2

mar: you are Quasipoint. 7 changes and 2 ports are new, 10 branches are open
A. Which of the new changes is not on 9_x?
   [Dependabot] Update ErrorProne pin for target branches using JDK 17
   fix Solr query in FrontendUrlService: use `AND` instead of `and` as boolean operator
   Add item version to DIM and DataCite
   Support adding publisher ROR to DataCite export
B. What is not on the server?
   backend, oai-pmh-html: the whole branch, 2 files not committed
   backend-2, datacite-ror: 2 files not committed
C. Which change was your branch cut from, and how many came on main since?
   Removes BitstreamJCloudBitstoreTest; 28

may: you are Kim Shepherd. 7 changes and 1 ports are new, 17 branches are open
A. Which of the new changes is not on 8_x?
   [DSpace-CRIS] “Authors can download restricted bitstreams” should be disabled by default, fully tested, and auditable via debug logging
   Refactor ItemServiceImpl: rename findByMetadataField to findArchivedByMetadataField to improve clarity and remove unnecessary validation of the metadata schema.
   requestItemService.findbyBitstream for more efficient bitstream deletion
B. What is not on the server?
   backend, backport-12158-to-dspace-7_x: the whole branch, 4 files not committed
   backend-2, ore_fileimport_baseurl_validation: 2 files not committed
   webapp_hardening: the whole branch
C. Which change was your branch cut from, and how many came on 7_x since?
   Controlled vocabulary for accented characters; 0

jun: you are Tim Donohue. 5 changes and 1 ports are new, 9 branches are open
A. Which of the new changes is not on 9_x?
   Harden Crossref deposit response parsing to protect against corrupt/unsecured responses from Crossref API
   Update JDK version in README.md
   Add DOI mapping for PubMed imports
B. What is not on the server?
   backend, small_bug_in_xmlutils: 1 commit, 3 files not committed
   backend-2, xml_hardening: 2 files not committed
   restrict_externalsources: the whole branch
C. Which change was your branch cut from, and how many came on main since?
   Remove dependencies on jakarta.ws.rs.BadRequestException; 0

oct: you are bram-atmire. 6 changes and 2 ports are new, 9 branches are open
A. Which of the new changes is not on 8_x?
   Add ORCID IDs to OpenAire v4 OAI records
   dspace-api: restore last modified dates to sitemap
   Remove LoadLastLogin & jdbm dependency
   Fix OAI harvester timestamp formatting to exclude fractional seconds
B. What is not on the server?
   backend, 13211-remove-context-finalize-8_x: the whole branch, 2 files not committed
   backend-2, 13211-remove-context-finalize-9_x: 2 files not committed
   13212-eventservice-pool-jmx-leak: the whole branch
C. Which change was your branch cut from, and how many came on 8_x since?
   Released dspace-10.1, dspace-9.4, dspace-8.5; 3
```
