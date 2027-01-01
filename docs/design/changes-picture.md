# Changes: a picture of git

What came, and where it landed: branch lines with a box for each change, the newest at the bottom, and the open work beside them. Firda left the choice to the council's reasoning on 26 December 2026 (#208).

The record of that council, with every idea, every measurement (M1 to M10), source (E) and note (N) that is named here and in the code, and the scripts: [council.md](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/changes-canvas/council.md).
Not proven: that this picture reads best. Nobody timed it against the other three.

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
| Work that no branch has any more? | In the same place, with its last title: ""New timeout" and 1 more", and "in no branch any more". It opens like a branch, "Ask" gives the AI the id that brings it back, and a small x takes it away. Told only when the person wrote it, its branch does not go on with other commits, and more than half of its lines were added nowhere else ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/lost-commits); `pkg/vcs/unheld.blood`, #194) |
| What is new? | All below the line "New since Fri 18 Dec 17:30", in bold |
| Several repositories? | One time and one set of lines for all of them. A line of the same name is one upright line, and the name of the repository stands in each row. A click in the header shows one alone |
| All branches, here and on the server? | The lines, the open work, the older lines, and the button "27 branches" with a search, for those without a commit for 90 days. Together they are always all |
| And with 300 branches? | The lines stay few where a few releases are supported: 3 to 4 beside the main one in projects with 24 to 48 branches (M4). OpenMRS goes on with 14 releases at once; that many lines were not drawn. The side holds 21 open branches; the oldest beyond that are one line, "2 more, the newest from Sat 7 Feb", and a click on it opens the search. Drawn with 26 open and 59 in all; 300 is derived |
| Far, middle, close? | Far: rows of 26 points with title and author. Middle: boxes of 52 points. Close: the opened change at the side |

### It is no longer called a family tree

A family tree shows parent and child. Here the parent of a landed change is the one above it on its line. That is an order, not a drawn connection. An open branch has a drawn connection to its parent only while that parent is on the screen: when the page opens, for 34 % of the open branches close and for 50 % from far (measured on 247 mornings, M8). For the others the words say it, "from Thu 7 May, 63 behind", and the connection appears when one travels to that day. Firda's words "something like a family tree", taken literally, are met by `columns` only. That is why it was drawn, and why it stands in the look.

### The opening

The page opens at its lower end, which is now. When more is new than the screen holds, it opens at the first new change instead, as Slack opens at the first unread message, and the header says how much more lies below. "You are here" stands in its corner either way, so the checked-out commit is always in sight.

**What is new goes by arrival, not by date.** New is every commit that no branch had on the last earlier day on which Changes was looked at ([changes.md](changes.md), section 3). The program keeps that already ("The time alone is not enough: a commit from Monday can arrive on Wednesday", `repo.Seen`, `pkg/repo/repo.blood:177`). A new row stands below the line even when it was committed before it, with its own day beside it. That cannot break git's order: what arrives on a line comes after all that was there [derived; only a line that somebody rewrote can]. The drawings had to take the date of the landing, because the history does not keep when something was fetched. In DSpace the two are nearly the same: 144 of the 151 landings on `main` and 9_x since 22 September were made by the server itself (measured, `git log --first-parent --format=%cn`).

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
| **The reading**: every line walked by itself along first parents; a merge with the files of its first parent brings nothing; one row for a change and a day; rows taken from the lines in git's order | "Where did it land"; a count of what is new that is true | measured: 75,928 landings, each in exactly one row; 0 of 41,649 neighbours against git's order (M1). The older reading follows the branches one after another (`pkg/repo/gather.blood`) and keeps only 7 of 76, 4 of 73 and 5 of 68 landings of the release branches (E11). The Map, Compare and the count of what colleagues brought (`pkg/vcs/came.blood`) still use it (#1117) |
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

### What was left out, and why

- **A free canvas with its own camera.** Nothing needs the second direction, and people get lost in empty zoomable space (E31).
- **A distance without words** (weeks, years). Nobody showed a question that it answers. The Plastic book says of its own: "You'll never use that zoom level".
- **Connections to parents that are not on the screen.** They would be lines that go nowhere; the words say it.
- **Faces or initials.** The name stands in words.
- **"Missing" for a place that was not looked up.** It was wrong too often.
- **A setting for the direction of time**, and one for the 90 days. One of each, chosen by the look and by measurement.
- **Time drawn to scale.** Users of GitUp call it a failure (#947); Plastic dropped its calendar axis.
