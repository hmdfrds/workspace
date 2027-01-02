# Changes: the final design

What the page tells. How its picture is drawn: [changes-picture.md](changes-picture.md).
The record of the council of 25 December 2026, with the first drawings of the list, the trials and what two readers found: [design.md](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/changes/design.md).

"[own run]", "[reader]", "[earlier]": measured, the scripts are named there. "[choice]": a number or a rule that somebody had to set. "[guess]" is a guess.

## 1. The one idea

**Changes tells you what came since you were last here, in the shortest form that is still true. What a rule can prove stands there as a fact. For everything else it says that no rule knows, and one click asks the AI.**

Three things that no other module does:

1. **What others brought.** Today has your sentences, Tasks your open wishes, the chat the AI's words. None of them shows what a colleague pushed.
2. **The opened change.** Every other place links to it: a row of "Waiting for you" opens it (`docs/design/today.md`, section 2, "A row was clicked, and there are commits").
3. **What lies only on this computer and belongs to no line of yours**, so that it is not forgotten.

What it does not claim, and says on the screen: that a change without a fact is harmless. The rules find little. On three public projects they have a word for 17 of 594 rows, half a year of work [own run, `facts.py`; upper bound for the words, and the script reads only the migrations of one project]. In the two busiest weeks of the two DSpace projects it was 1 of 56 [reader's script, run again]. In the same two weeks three changes that matter had no word:

| Commit of DSpace | What it does, read in the code [own run] |
|---|---|
| `7dd62bfe` | adds a check for a verified email to the login; a setting turns it off, "Default: false" |
| `f2b22471` | moving an item into a collection now throws `AuthorizeException` without the right to add there |
| `1a00b5a5` | the check of rights was passed by when the id was given as `--uuid` in place of `-u`; now it is not |

So the rules are not the answer to "is there anything I should know". The question to the AI is, and the design says so. A second AI found 6 of 6 hidden changes; 3 of its 79 sentences were false [earlier]. So it speaks only when asked, and only in the chat.

How shipped software does this job: the "Update Info" tab of IntelliJ IDEA "shows a list of all commits performed since you last synced with the remote" (jetbrains.com/help/idea/version-control-tool-window-update-info-tab.html, "Update Info tab"). We build that list, over all projects at once, folded when it is long, with the facts and the question on top.

## 2. The screen

In the drawings below `>` is folded and `v` is open.

![The page, drawn by the program, with a made-up project](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/changes-page-2026-12-29.png?raw=true)

"Nothing new" is said only when somebody has fetched: before that nobody knows it. What comes in while the page is open waits behind "More came, show", and nothing moves.

### Something does not work

```
  Changes                                                      Compare

  New since yesterday                                              Ask

    Remove the old order routes    backend    Ben
      order-list.ts in ui still calls /orders/old                (red)
```

And in the menu, in every place:

```
  Waiting for you
  * order-list.ts still
    calls /orders/old
    ui, backend            x
  * export as CSV too,
    both repos
    not pushed
```

### An opened change of a colleague

```
  < Changes                                     Ask    Show on the map

  Keep drafts for 30 days
  backend    Ana    yesterday 16:20    in develop    74c0e88c

  The commit says
    Drafts were deleted after 7 days. Support asked for more time.

  migration
    V42__draft_age.sql                                               >
    + ALTER TABLE draft ADD COLUMN keep_until date

  > 3 commits
  v 14 files                                                 +212  -40
  > V42__draft_age.sql     src/main/resources/db/migration     +1
  > DraftResource.java     src/main/java/shop/web              +9   -2
    ... at most seven, then "30 more files"
  > In 10 files  obtainContext -> obtainReadOnlyContext        +10  -10
  > Tests  2 files, 12 new                                     +96
      rejects an order without lines
      and 6 more
  > Translations  25 files                                     +50
```

### An opened change that belongs to a line of yours

```
  < Changes                                     Ask    Show on the map

  export as CSV too, both repos
  Commits of the helpers the AI started for this line

  ui    not pushed
    The commit says: Export button in the order list
    The rules found nothing in it.
    > 1 commit
    > 5 files

  backend    not pushed
    The commit says: Export for the order list
    endpoint changed or gone
      OrderController.java                                           >
      - @GetMapping("/old")
      order-list.ts in ui still calls /orders/old                    >
    > 3 commits
    > 9 files
```

A chart shows its lines like any other file. What Helm makes of it was shown until 28 December 2026 and comes back as a plugin (#520, #50).

### Compare

Two menus, first the older version, then the newer one. The answer is a list of what the older version lacks. What it has already, also as a copy with another number, is one click away ([arrival.md](arrival.md), #1124):

```
  release-2.4  ->  develop                                    Ask    x

  Of 41 changes in develop: 12 are not in release-2.4, 2 only in part      Show the 27 that are there

    Keep drafts for 30 days    backend    Ana
      migration                not in release-2.4, 0 of 40 lines are there
```

The sentence is never cut, for its last number matters as much as its first. It takes as many rows as it needs, and where little room is left beside the button it stands above it, as the words of Lead do above what it shows.

In the second row of a card no word breaks either. What has no room goes, one after the other: the size, whose it is, when, the project. What the older version has of the change stays to its last letter, for it is why the row is here. The opened change has all of it.

### A small window

No word in the bar breaks. What has no room goes, one after the other, into a menu "…" at its end ([#1046](https://github.com/hmdfrds/workspace/issues/1046)):

1. further away and closer (they have keys, `-` and `+`), then how old the last fetch is
2. whose work, Compare, what is older, the branches, the project, Now
3. "Ask the AI to fetch" and "Ask", then the word "Changes"; in a comparison the way out of it
4. at last what is new, "3 to read" and "More came, show"

The menu has exactly what the bar left out, and above its rows what only tells something. This is how the command bar of Windows does it: "add commands in order of their importance so that the most important commands are always visible" ([Command bar](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/command-bar), 14 October 2026). The bar above the Map keeps all its parts and shortens them (#1041), for it has fewer. In a small room every menu of Changes and of the Map takes the width that is there.

In the picture below it **the title of a change gives way last** ([#1058](https://github.com/hmdfrds/workspace/issues/1058)). A box needs 260 points [choice]. Where it has less:

1. The upright lines come closer, but never so close that two dots touch: 16 points. Their names then stand side by side above, in their colours, and a click still chooses the version to compare. What has no room there is in the menu "Compare", and the mouse on a dot names its line. VS Code draws its lines 11 points apart without names, and the title has the rest (`SWIMLANE_WIDTH`, `src/vs/workbench/contrib/scm/browser/scmHistory.ts:22`, 1.151.1).
2. Then the days lose the weekday, and the robots their number: "1 Jan".

Where there is room for one half only, "Landed" and "Not landed yet" have a row of their own, at the same place in both halves. In a box of one row a title has all it needs up to 180 points [choice], and a longer one at least half of the box. Behind it stands what still fits, in this order: what must be read, the lines of a port, the project, who it was. The sign that something must be read always stands there.

The bar of an opened change loses first the word behind the arrow, then the copy and the two arrows, which have keys, then "Write" and "Map". "Ask" and "Read latest" stay. At the first and the last change the arrow that leads nowhere stays too and says so, and the same goes for the sign of the distance in use: the other one does not move, and the keys stay where they are (#969).

This holds down to 355 points, which the middle has in a window of 900 with the menu and the chat beside it. Drawn by the program on 1 January 2027, with four lines, from far, with one line, an opened change, and the search:

![Changes in a room of 355 points](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/changes-small-window-after.png?raw=true)

### The other states

| State | Words |
|---|---|
| no project named yet | as now, with the way to Settings |
| still reading | "Reading ..." in the place of the count, never a number that grows |
| a project cannot be read | its name and what git says, on top, in as many rows as it needs, four at most, and two where many such lines would take the page its room. Together they take two fifths of the page at most: of more lines the first ones stand there and "and 3 more", in red when a failure is among them (#1241) |
| nobody could look into a commit | "In 2 of them nobody could look: the clone ends there" behind the count |
| no AI connected | "Ask" and "Ask the AI to fetch" are not there; all else is the same |
| Bitbucket, Jenkins (later) | the text of the pull request under "The commit says"; the build as one more word behind the title |

As it is built, drawn by the program on 2026-12-27. Above: no project yet, and a folder that is not there. Below: a folder without git, and a project without a commit. While it reads, "Reading the projects …" stands in the middle; `trees_tests.blood` holds that.

![Changes with no project, with a missing folder, without git and without a commit](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/app-changes-states-2026-12-27.png?raw=true)

## 3. What counts as one change, and what is new

**What one row is.** A merge with all it brought, a commit that was made on a main line by itself, or an open branch with all its own commits. A branch has the title of its first commit and "and 2 more". Rows of several projects that name the same ticket are one row, as now, but only for keys with letters like `ABC-12`: two projects are joined today because both have a "#7", "a known fault" (`context.md`).

**Whose words.** Your sentence stands plain. A title of a commit made on this computer stands in quotation marks. A title of a colleague stands with the name behind it. So one always sees who says it. Why not "the AI wrote": git has only the name of the person at this computer, for the AI commits in that name; the program would claim something it does not know.

**Worktrees anywhere.** An AI makes its worktree where its tool wants it: opencode in its own data folder. So the program reads git's own list, `.git/worktrees/*/gitdir`, and shows these folders under their project like any other, never as the place of the person, and only when they have files that are not committed or a branch that stands nowhere else. Git needs 0.05 seconds for each, 0.14 for a new one: 50 worktrees of 526 files took 2.4 seconds [own run, 28 December 2026]. So each look asks all chosen folders and six of the others, those that have waited longest, and all of fifty have had their turn after three minutes. A message to the AI marks the six of each project that git wrote into last, for it waits for the marks (issue #196).

**What is new.** Every commit that no branch had, here or as last fetched, on the last earlier day on which Changes stood open. It is the day that the window shows, so whoever works past midnight keeps what is new ([architecture.md](architecture.md), "Who waits, and for what"; `State.end_visit` in `pkg/changes/asking.blood`, #1136). The program keeps the last commit of every branch already for this (`repo.Seen`, `pkg/repo/repo.blood:179`). Tried [own run]: a new worktree from an old branch of a colleague gives 0 new commits, one commit on it gives 1, and a commit dated in November that arrives today counts too. So the day of arrival is not needed, and git's log is not read for it. The heading says that day: "yesterday", "Friday", "11 December". The first time ever it is "The last 7 days".

**Nothing moves by itself.** Rows are put in when the page is entered and when "Show" is clicked, never else. Instagram did the same after "it can feel unexpected when your feed refreshes and automatically bumps you to the top" ("New Posts Button to Improve your Instagram Feed", about.instagram.com, 22 March 2018). A new word behind a title may appear; a place may not change.

**No unread mark, no count in the menu, no "seen".** What was new in the morning stays under "New" until the next day.

### 3.1 Several long-lived branches (added 2026-12-25)

Asked: how is it with many branches, for example `release/2026.11`, `release/2027.01` and `develop`? The design had no good answer. The program knows only the line that the server names, develop, dev, main, master and trunk as main lines ("The main line", section 4). A release branch would be one open branch, so all its commits would be one row, and a fix on three branches would stand there three times. This is the answer.

![The list with release branches](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/changes-branches.png?raw=true)

- **A line** is a main line, or a branch on the server whose name begins with `release`, `hotfix` or `support`. A merge or a commit on any line is a row of its own.
- **A row names the lines that have the change**, main line first, then the newest release. It never says "not in". A missing name only means that it was not found by this key (#188: 110 of 148 known ports were found whole).
- **The same change on several lines is one row**: the same commit, or the same author, time of writing and title.
- **A work branch says for which line it is**: "branch start-page, for develop". It is the line that leaves it the fewest commits of its own; on a tie the main line.
- **The opened change has "Where it is"**, one line for each branch: there, check, or not there with "Port". It looks for the lines of the change ([the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/where-did-it-land.md)), says when was last fetched, and is #130. "Port" asks the AI; nothing is pushed without a yes.
- A project without release branches shows none of this.
- What one release has and another has not stays with Compare.

![Where an opened change is](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/changes-branches-opened.png?raw=true)

### 3.2 A folder with many repositories (added 2026-12-25)

A folder can hold backend, frontend and end-to-end tests, and beside them repositories that have nothing to do with them. The program takes all that are directly in the folder (`find`, `pkg/vcs/find.blood`), and each can be left out.

![Settings with projects left out](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/settings-projects.png?raw=true)

- Settings shows each repository of a folder with "Leave out" or "Show". One that is left out is gone from Changes, the Map, Search and what the AI is told. Its worktrees go with it, and so do the words behind links to it. The folders and what is left out are one value (`repo.Roots`): Settings makes it, everybody else hands it on, and a test holds that (#737).
- A new repository in the folder is shown until somebody leaves it out. The other way round a missing project would look like a quiet one.
- **Only what lies directly in the folder counts** (#1128). Deeper folders often hold clones that nobody works in. But the third project, in `work/team`, was missing everywhere, and nothing said so. So the page says "directly in it", and whoever adds `work` reads once "team holds 1 more project", with the button **Add team** (`below`, `pkg/vcs/find.blood`, and `pkg/settings/below.blood`).
  - It looks one folder deeper, and only then: at every look it would be slow inside a Linux (#515).
  - It comes behind the folder itself, which is in the list at once.
  - A folder that was refused, for it holds no project itself, gets the same lines.
  - Each folder is read as if it were added, and the number is how many projects come with it. Its row in the list can count more afterwards: one that is shown already, through a link or as another worktree, is none more. A project that cannot be read is named: "team: At least 1 more project. Not read: bills (its git repository is damaged)". When a Linux falls silent, the page says that what lies deeper is not known.
  - Not counted: another worktree of a project that is there, a project that is there through a link, a folder whose name begins with a dot, a folder behind a link, and what lies deeper still. Whoever adds `team` is told what lies in that one.
- **A project that cannot be read is named beside the number** ([nothing.md](nothing.md)): "At least 2 projects. Not read: billing (its git repository is damaged)". It said "2 projects" before. A folder that nobody may look into is not named: it may be no project at all (`repo.unread_of`). The round on "nothing" wanted it named here too.
- Lines are found for each repository by itself: end-to-end tests may have only develop.

## 4. The facts

| Word in the list | From | Step |
|---|---|---|
| endpoint changed or gone | `pkg/repo/must.blood`, `Address`, `Contract` | 1 |
| access rule | the same, `Rule` | 1 |
| migration | the same, `MigrationNew`, `Changed`, `Deleted` | 1 |
| test deleted | the same, `TestDeleted`, `TestLess` | 1 |
| test off | the same, `TestOff`, but not when the file of the test is new | 1 |
| **X in P still calls A** | `pkg/calls/callers.blood` | 1 in the opened change, 2 in the list |
| waits for P | `pkg/calls/ahead.blood` | #191 |

- **"Test off" only when the test was on.** The only fact of the two busy weeks was a test that came switched off in a new file (`74c0e88c`, `AuthorizationCacheIT.java`, one `@Ignore`; in half a year no other test was switched off in these two projects [own run, `days.py`]). No check was lost. In the opened change it still stands.
- **A test that is skipped under a condition is not off** (#648): `test.skip(browserName === 'webkit', …)` runs everywhere else, so nothing is said. With a title, or with nothing in the brackets, it is off. Not seen: a `test.skip()` that stands inside an `if` is said all the same.
- **No exceptions for "harmless" ones.** A new migration always says "migration", a rule that changed always "access rule". Whether a rule is stricter is a judgement, and an index can stop writing: "a standard index build locks out writes (but not reads) on the table until it's done" (postgresql.org/docs/current/sql-createindex.html, "CREATE INDEX").
- **No order of rank among the kinds.** Most rows have none or one.
- **The method stands in the sentence about a caller** (since #112, 28 December 2026): "still calls DELETE /orders/7". Before, an address was known without its method, so when `DELETE` went and `GET` stayed nobody was named. Where the code does not say with which method it asks (`const url = …`), only the address stands there, and nobody is accused as long as one method of it is left.
- **It says "what no project here answers"** (since #113, 28 December 2026), and no longer "what nothing answers now": a gateway, or a project that is not on the map, can answer it, and nobody here can know.
- **What a controller has from a class or an interface above it counts as its own** (#113, `pkg/calls/above.blood`), so an endpoint that moved into a base class is not said to be gone, and one that goes from there is. Where nobody can read what stands above, as with an interface that is generated while the server is built, nobody is accused when it is new on the controller, when the description it is made from changed in the same commit, or when the method may still answer from up there: its annotation went and it stayed, or it said `@Override` and is gone.
- **Closing a change ends the search** (#113) before the next project is read.
- **An address can change without its annotation** (#112): the constant it is made of, a part of an annotation on several lines, or a controller renamed to something no compiler reads. All three say "endpoint changed or gone" (`pkg/repo/paths.blood`). A constant that only moved to another class says nothing.

**Your own branch takes an endpoint away that somebody still calls**. The row says it in grey, before it is merged: "order-list.ts in ui still calls /orders/old". One piece of work often spans two projects, so the other project counts as its branch has it when that branch belongs to the same line, has the same name or names the same ticket; else as its main line has it. Without this the sentence would be false whenever the AI has mended the caller on the branch beside it.

**Two projects landed in the wrong order** (#191, 29 December 2026, `pkg/calls/ahead.blood`). A page is in its main line, and the endpoint it asks for is still on a branch of the server. The change that brought the page says so: "export.ts in ui asks for GET /orders/export, which only the branch order-export in backend has". The line goes when the endpoint is in the main line too. When git did not answer all of it, what waited before stays, and it is asked again when the person comes back (#900).
- It is in ink and not in the menu: it mends itself with the next merge.
- The other way round: a branch on this computer begins to ask for an endpoint that the main line of the server took away in the last days (`Watch.since`). What its main line asked for already is not said there, for that is mended or red.
- Only commits are read, both sides from the main lines. When both halves are on branches nothing is said, for that is normal work. An address that no branch has says nothing either; something else may answer it.
- It goes from the branches of the server, because most of them bring no endpoint and then nothing else is read. It is asked again only when a commit that counts has moved.
- Why: in a [public pair of a UI and its server](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/not-there-yet) the page was first by a day or more in 61 pieces of work since 2023. In 55 of them the endpoint already stood outside the main line.
- Not seen: an endpoint whose annotation stayed and only a constant changed, and a change of the main line that is older than the picture.

**Red**. An address that a main line answered before and does not now, and that a main line still calls. Then it does not work for everybody.
- Both sides are read from the main lines with `vcs.grep_at` (`pkg/vcs/run.blood`), never from what is checked out. The search for the callers of an opened change that is not committed reads the files in the folders (`vcs.grep`, `--untracked`); here a branch of an AI could make red appear with it, or hide it.
- It is red only when the last good fetch of the calling project is later than the moment at which the commit that took the address away **arrived on this computer**, or when that project has no server. A commit can be days older than its push, so its own time proves nothing (#192). Git writes the arrival down (`git log -g refs/remotes/origin/main`; what is older came with the clone, and that time stands in `logs/HEAD`). Without either it is never red. Else the same sentence is grey and ends with "as of Friday 17:35", or "as last fetched" when the time is not known.
- It is asked when a main line has moved or somebody has fetched, not per commit. Every 20 seconds, on every page, and at once after a commit (#1025, #1037), one look hears whether something moved (`LOOK` in `app/window.blood`). Only then, or when nobody could listen, is the time of the branch files looked at (`State.watch`, `pkg/changes/broken.blood`; `moved_at`, `pkg/vcs/refs.blood`; #979). What was found about a commit is not looked for again: that nothing is gone in it, and which words do not stand in it (`Main.whole`, `Main.without` in `pkg/repo/broken.blood`, #966).
- **A project that git cannot read costs only itself** (#966), for example a clone without the contents of its files. Who asks in the others is found. That project may answer the address now, so the sentence is grey and names it: "still called by ui (old-shop could not be read)". What was known of it stays. A refusal of git holds until something moves; after a silence the next look asks again, and each further one doubles the wait, up to 21 minutes. A project whose folder or Linux does not answer is one that cannot be read, for as long as that lasts (#971); one that is not in its folder any more is gone. One reading of a project: 0.9 s for 4,793 files, 3.1 to 3.3 s for 14,263 [reader].
- What speaks for the rule: 620 real commits of ThingsBoard and Artemis that change a line with a mapping. 202 of them took an address away, 858 calls were named, and all are right: 819 were changed in the same commit, 30 by a later one, and 9 were looked at by hand (28 December 2026, `pkg/calls/callers.blood`, head of `callers`). Before that Artemis showed 21 wrong ones in one commit: the page had `${this.resourceURL}/courses/…`, and what `resourceURL` is stands in another file. Since then nobody is accused whose address is only half known while an endpoint ends like it. This silences 118 calls of the same commit that were named rightly, and leaves 598.

**What is kept for it, and what is not seen:**
- Nothing big is kept on the disk. For each project one commit is kept, from which its main line is compared: at first the one of a week ago. What a main line answers and asks is read again when a main line has moved or somebody has fetched.
- Only the line that work arrives on first is compared (`develop` or `main`), not each release branch. A page on a release that calls what only that release lost is not found.
- What was taken away in the menu is kept by the commit that did it, not by address and file. When another file calls the same lost address later, its row does not come back; the picture still shows it.

**The main line** (#919, 31 December 2026, `pkg/vcs/main_line.blood`). One place decides it, for the pages, the picture, the calls, the chat and `ws projects`:

1. **The server.** One is taken as it is. With several it is `origin`; but `upstream` when `origin` has no commit of its own beside it, for then `origin` is a fork that is only a copy. GitHub's own command line puts `upstream` first too ([context/remote.go](https://github.com/cli/cli/blob/v2.94.0/context/remote.go#L60)). A fork with commits of its own stays: a team can keep it as its project. Without both names it is the one where something came last.
2. **The line that this server names**, or else `main`, `master`, `trunk`.
3. **`develop` or `dev` stands before it while it lives**: its last commit is at most 30 days older than that of the line of the server. One that does not live is a branch like any other.
4. **A branch of the other server** with the name of one of the project is called with its server, "origin/main".

Measured on GitHub: 2,100 projects have 177 branches `develop` or `dev` that the server does not name. Where did the last 30 merged pull requests go?

| Rule | wrong of 49 that work goes to | wrong of 107 that nobody uses |
|---|---|---|
| `develop` always first (until now) | 0 | 107 |
| only what the server names | 49 | 0 |
| at most 7, 30, 60, 90 days older | 6, 6, 6, 5 | 8, **12**, 19, 23 |

The other 21 get both and are not counted. Not seen: a fork that is a copy when the project has another name than `upstream`; and after a fetch of the fork alone, the time of the last fetch counts for the project too, because git writes down only the address of the server. The numbers and scripts: [trials/919-main-line](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/919-main-line).

**The last fetch.** The program never fetches (`README.md:72`). It only looks at what git wrote down [all own runs, git 2.54]:

| What lies there | What is said |
|---|---|
| the newest `FETCH_HEAD` of the project and all its worktrees names the main line | its time |
| the newest one is empty | "the last one failed". A failed fetch leaves 0 bytes and a new time |
| the newest one names other branches only | "time not known" |
| there is none | the time of the first move of `HEAD` that git wrote down, when that is "clone: from" |
| a project without a server | it is not named |

A good fetch that brings nothing still writes the names, so its time counts. A fetch in a worktree writes only the file of that worktree. The words are "No fetch seen", because a program can fetch without leaving a trace: "`--no-write-fetch-head`" (git-scm.com/docs/git-fetch). Three projects are named, then "and 4 more". "Nothing new since" stands only when every project with a server has a good fetch today.

## 5. The opened change

**A read belongs to one opening** (#817). A person opens a change, goes back and opens it again. Even an error for the first read cannot finish the second one. [Changes](../../pkg/changes/opened.blood) numbers each part’s file list, each file read and the [preview of a link](../../pkg/changes/peek.blood) with the same counter it uses for callers. [Git](../../pkg/vcs/git.blood) returns the number on success and failure. A direct read without a view has number zero and can finish no opening.

[Back](../../pkg/changes/steps.blood) keeps an answer already on the screen. If the old file was still being read, Back asks again with a fresh number. The same goes for returning from [a finding](../../pkg/changes/review.blood). This is separate from [which view](architecture.md#show-and-back) asked. [Tests](../../pkg/changes/opening_tests.blood) deliver old successes and failures for the same commit and file.

One page, one click away. Nothing unfolds in the list itself.

1. **Heading:** your sentence, or the title. Below it the project, who, when, where it is, the commit. A change that was opened from the picture has its title there, and when a line of your page or a task asked for it, that sentence stands on top of the rest with its day (#142). A click leads there, and "Check" gets it word for word. When helpers of two lines can have made the commit, nothing stands there.
2. **The commit says:** the first five lines of its text, without the trailers. It is a claim, and the words above it say whose. It is the cheapest answer to "why". The AI is told to write one (issue #187): what is different now, then `Why:` with the reason it was given and `Also:` with what nobody asked for (`app/assistant.blood`, "How work goes", 5). `Also:` is what the AI says about itself. When it is missing, that proves nothing.
3. **Facts with their proof:** the file and the changed line, as `pkg/changes/must.blood` draws them now, in grey. Without a fact, and without a lock, a setting or an address in 4: "The rules found nothing in it."
4. **"Also different"** (`pkg/changes/also.blood`): what is no finding and still has a name, in grey, with its file. Settings with both values and new addresses (#328), and first of all the **fields that a UI still has** (#103, 28 December 2026):

   > OrderDTO no longer has total, but order.model.ts in ui still does

   - No compiler sees it, for the two sides lie in two languages, often in two projects: the screen just shows nothing there.
   - It goes by names (`pkg/repo/fields.blood`, `pkg/calls/fields.blood`). `OrderDTO`, `OrderResponse` and `IOrder` are one thing. In doubt nothing is said: when the field moved into a class above, when another type for the same thing has it, when `@JsonIgnore` hid it anyway, or when the type of the UI has less than half of the other fields. When both sides were changed together nothing is said either.
   - Below them stands in yellow in which projects nobody could look, because git gave no answer or the project cannot be read (#900).
   - It is no "Must read": 13 of the 139 found in Artemis and ThingsBoard are still in the UI today, so nobody was hurt by them. In 126 (91 %) the people took the field out of the UI too, 18 times only later.
   - Our own reader of Java stays. Held against the official grammar (tree-sitter-java) in 2,046 files of these two projects it finds the same 14,019 of 14,021 types and methods, and the `tree_sitter` that comes with Blood brings no tables for Java.

   **What only got a lock** (#1126, 3 January 2027, `new_locks` in `pkg/repo/guards.blood`) stands first among the rest:

   > New access rule on Orders.all: @PreAuthorize("hasRole('SHOP')")

   - It is no fact and no alarm, for no rule went. But something more is asked from then on, and the change looked calm: "The rules found nothing in it." stood above it. Above "Also different" that sentence is gone. Only when nothing but fields stands there it stays: they come later, and the rows above must not move for them. Once more methods of one class than three got one, they are one line with each right once.
   - Why: [36 first locks of eight public projects](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1126-new-lock/README.md) were read by hand. 11 could stop a screen. Others closed a hole: until then anybody signed in could take any role, or have money paid back. In six of the 11 the lock, the button and the table of rights did not have the same name for the right, so the name has to stand in the line.
   - In Java the line would have been right in 30 of 31. Of the five routes of Angular it was right in one: the guard had stood in the page before, or in the file that the route loads, or it only leads elsewhere. So routes get no line.
   - Only what came is said, and always with its name, however long. What stands there beside it is for Spring to decide: two kinds of lock hold together, and one over a method takes the place of the same kind over its class ([Method Security](https://docs.spring.io/spring-security/reference/servlet/authorization/method-security.html)). A line with a rule on the left said the wrong thing there. When the class had the same rule already, nothing is different and nothing is said.
   - `permitAll()` in a lock opens something, so it is a fact, as `@PermitAll` is.

   **"Words on the screen"** (#204, 29 December 2026, `pkg/changes/screen.blood`) stands above it: up to three texts of the base language that were reworded, came or went, the old one above the new one, then "and 6 more". A click opens the line.

   - It is compared key by key (`pkg/repo/screen.blood`), in English, for JSON and `.properties`. A text that only moved to another key is no change. When the old words still stand under another key, the line says so. A long pair begins shortly before the first word that is another one, for three rows can be the same on both sides.
   - It says what the texts are, never what the program does. Beside each one stands where it belongs ("widgets.home"), for a text of another page misled a reader once.
   - Why: in a [trial on twenty public changes](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/screen-texts) a reader was right in 13 with these words and in 7 with the title alone, and was misled once. Readers and judge were AI models.
5. **The code** (#175, 29 December 2026). With 40 changed lines or fewer all of them stand there at once. With more: at most seven files, one line each, then "30 more files"; no code before a click. An opened change has half of the room beside the picture, for its code needs that.
   - The order is: API, database and security, then the other code. What a rule or a word of the rules of "Must read" names comes first.
   - One line stands for all files of a kind that says little: tests, translations (English stays, for that is what the program says), only imports, generated files, lock files. They do not count as lines.
   - The same edit in three files or more stands once: "In 10 files: obtainContext -> obtainReadOnlyContext". An edit of a plain value, "0" to "1", is only the same when the whole lines are.
   - New tests whose name is a sentence of four words or more show it, three of them and then "and 9 more". The others are only counted.
   - Nothing is left out: every file is in exactly one place (`pkg/repo/short.blood`).

   "3 commits" stay folded. Since 2026-12-27 (#185) each commit is a row with who made it and when, and a click opens that one alone, with its files; Esc leads back to the row. Seven stand there; the rest, and those that are only called "wip" or "fix", wait behind "and 3 more commits". What is not committed on the branch has the first row. A merge that only brought the branch up to date has none.

   ![The commits of a branch, and one of them opened](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/app-commits-of-a-change-2026-12-27.png?raw=true)
6. **Tests**, only for a line of yours, whose commands the program knows: "12 tests passed, npm test, 10:52", only when nothing changed after it. Else "No test seen since the last change". The card in the chat compares by project (below, "Tests on the card").
7. **Conflicts**, only on an open branch and only when it is opened: "Cannot be merged into develop without a conflict: order-list.ts". `git merge-tree --write-tree` with the objects outside of the project (`outside`, `pkg/vcs/draft.blood:133`): even `--quiet` only avoids "writing most objects" (git-scm.com/docs/git-merge-tree). Without git 2.38 the line is not there.

**Where it is** is said with the words of Today (`Far.say`, `pkg/repo/repo.blood:159`). A branch that was taken in as one commit says "merged into main on 12 December". That stays true whatever comes later. "For good" is not said: a later commit can take the work out again, and git still calls it landed [reader].

### "Tell me when it is in main" (issue #189, a trial)

Work often waits for a change of somebody else. An opened branch that the server has carries one line for that; a click, and nothing else is shown until its line has it. Then one row stands in the menu, with a yellow dot, for nothing is broken:

```
Round prices per line
in develop, Ben
```

- A click opens the change that brought it, and the row is gone. The small x takes it away; "Undo" gives it back.
- It comes with a merge, a rebase or a squash, also when the branch was deleted with it (`pkg/vcs/awaited.blood`). Nothing ever says "not found": after a squash with a deleted branch that would be false at the very moment the work landed.
- Git is asked when something moved in a project, whatever is on the screen, and only while somebody waits. When it did not answer, the next look asks again. What the server has is known here after a fetch, as everywhere in Changes.
- What is waited for stands in the settings, "waited_for".
- Nobody has shown that this is needed. After a month of use it is looked at again; used once or never, it goes.

## 6. Where the other places show it

- **Waiting for you**. One order, set here: first what is red, then tasks whose date has come, then lines. All within the six rows (`FIRST`, `pkg/sent/draw.blood:16`). A red row is a third kind of `sent.Row` with a click, which opens the change, and `x`. No "Reply": a reply needs the number of a line (`pkg/chat/chat.blood:30`), and this has none. It goes when it works again. After `x` it stays red in the list and does not come back for the same address and file.
- **The card in the chat.** "Must read: ..." in red (`pkg/chat/said.blood:228`) becomes the grey words of section 4. Step 3 adds one row when others brought something since your message: "From others    12 changes    migration". A click opens Changes.
- **What the card can lack** (issue #109). It comes from what git says at the message and at the answer, so four things could be missing without a word. Now: work of the seconds between the message and git's first answer, a project whose files git may only read through a program of its own, and a round that began before the program was opened have a yellow row that says so (`pkg/vcs/since.blood`, `pkg/changes/since.blood`). The last comparison is kept in `round.json` (`app/round.blood`). A card whose message was taken away waits and comes back with it (`pkg/talk/talk.blood`). Refused: to hold the message back until git has answered, for writing must never wait. Not done: the cards of older messages after a restart, for what lay there before was only in the memory of the program.
- **Picking up one comparison** (#845). If you write again while the AI works, the first question still says when to start counting changes and tests. The file also keeps the newest message ID. Only the same chat in the same store with that last question can use it on the next start. A different question or an unreadable record gives no card.
- **If the file is busy.** Changes hands the window a complete record when the marks arrive or the question changes. The window tries again on its usual look and on closing. A newer record replaces one still waiting. A fresh comparison can be saved even if reading the old one is refused. When an answer is in progress during a refused read, the window remembers which question it heard first. It can match that question after a follow-up in the same answer. It stops joining questions when the AI goes quiet or the chat disconnects. If the file stays busy through closing, this card may be lost. The messages stay in the chat. Only Workspace writes this file (`app/round.blood`, `app/round_tests.blood`).
- **Tests on the card** (issue #107). A run is held against the last edit of its own project. Before, any edit counted: the API was changed and tested, then the UI, and the card called the API's tests old. Which project it was is told from the folders of the command: where it began, "cd ../ui", "npm --prefix ui", and every path that it names (`pkg/opencode/ran_in.blood`); the deepest project or worktree that has them is it (`app/observed.blood`), out of those that got a mark with the message. When that is two or none, or only the shell knows it ("cd $DIR"), the row says "project unknown" and every edit counts, for a run under the wrong project would call a change tested that is not. With two projects on the card each row begins with the name. A file that was taken out has no time, only its folder has one, and that can be a later one: so the card says "A file was deleted, perhaps after 1 run began".
- **A second look at the tests** (#855). When the AI grows quiet, the same files can have new test results. Each look names its comparison and has a number in the order it was asked. The card and the review use the highest number that answered, even after another edit. They compare those runs with the new edit times. If a newer one has yet to answer, both say "Earlier results · latest unknown". An empty list counts as an answer. A new starting message or set of project folders starts afresh (`pkg/talk/cards.blood`).
- **A complete check** (#858). A failure may be on another page, or in the work of a helper. [One reader](../../pkg/opencode/history.blood) follows both lists. Messages are in delivery order. It stops at the question itself, at an answer of the AI from before it, or at the end. A message that you typed while the AI worked keeps the time when you typed it, so its date ends nothing. A long chat is therefore read as far back as the question and no further. Helpers come in order of last update. One older than the question ends that search.
  - A missing page, a broken command or a check that reached its limit leaves the latest result unknown. Only an empty result from a completed check means that no test was seen. The same rule covers the commits of a line and saying that helpers only pulled, for one missing piece could turn those around. What was found stays true, so the history of a page still says that the AI wrote it when something else cannot be read. When looking for commits, an ordered helper that has gone does not hide commits found for the others.
  - Each conversation and its helpers may cover 100 conversations in all. Each list has up to 20 pages of 100 entries. OpenCode gives even its last full page a way to ask for more. At the limit the program asks for one row to see whether anything is left. The requests of one check share a minute. A change to the history while it is being read can still wait until the next look. So does the work of a helper's own helper that goes on in the background after the helper itself went quiet: opencode renews the time of a session only for what happens in it. [Tests](../../pkg/opencode/history_tests.blood).
- **A late report of a pull** (#855). The first question of this comparison must still stand before the answer in the chat. Git must answer while the same comparison is current. Otherwise the ordinary comparison covers what came in (`pkg/talk/found.blood`, `pkg/changes/since.blood`).
  - Refused: a word on whether a test touches what was changed. Without running the tests with a coverage tool only names could tell it. In five open Java projects 37 % of 22,566 changed code files have a test of their name, and of 2,721 commits that changed code and tests together 22 % had the test of every file in them ([the measurement](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/tests-by-name)). The word would be wrong more often than right.
- **How many tests** (issue #108). The number is read from what the tool prints: Maven, Karma, Jest, Vitest, Playwright, Cypress, pytest, Cargo and .NET always name it, Go only with `-v`, Gradle only after a failure; without a number the exit code says it (`pkg/opencode/counted.blood`, with the line in the source of each tool). opencode leaves out the middle of a long output. A tool that names one number for each module, and no total, then gets no number, for it would be too small. Tests in a script that the AI wrote (`execute`) are seen with their exit code, for opencode keeps nothing of what they printed.
  - Refused: tests in another program (the IDE, Claude Code, a terminal), read from their report files. Only Maven and Gradle write such files by themselves; Jest, Vitest, Karma, Playwright, Cypress, pytest, Go, Cargo and .NET do it only when a project says so. So the card would know the tests of a server and be silent about those of its screens, and that looks like "not tested". It keeps saying "No test seen", which is true.
- **Which chat owns the card** (#842). The number on a Git answer names a comparison in one store and chat. Switching stores puts that chat’s cards and starting marks aside. Coming back puts the cards back with their messages. A comparison that finished while away is read again when its chat is back and quiet. Changing the setting from Automatic to Windows can lead to the same chat. Only the connection tells which one it is. If the question is older than the first page of messages, the comparison waits for it. It asks for one older page on connection and on each usual look until the question or the beginning is there. A new question typed meanwhile starts its own comparison.
- **After a restart** the store, chat and message must all match the saved start. Older files without a store and chat cannot restore a comparison. The messages and project files stay where they are.
- **The card under an answer** (issue #199). "Changed since" comes when the AI and all its helpers are quiet, and with several helpers that can take more than an hour. So the answer to a line of the page has its own card at once: "Commits found for this line", a row for each project with the number of commits and how far they are, the tests of the newest one, and what has to be read. It says "found", because a commit that no command names is not found (`pkg/vcs/made.blood`). A click opens the commits in Changes. One answer for several lines has one card, and a commit stands on one card only, that of the first answer. A commit keeps its answer in `conversations.json`, also when a rebase writes it anew; the cards themselves are laid anew from that after everything opencode tells (`pkg/talk/found.blood`), so a lost connection can neither lose nor double one. "Changed since" then leaves out every project whose commits all stand under answers, and says of the others what stands twice. When the helpers of an answer pulled and did no work of their own, "From others" stands under that answer too, while others still work. Refused: a card for every arrival, for a pull in a terminal or a rebase would fill the chat with cards nobody asked for. Not known: a commit that the leading AI makes itself has no card, only "Changed since".
- **A link** to a change, in the chat and on every page: `Changes/backend/74c0e88c`. `app/links.blood` knows Wiki, Map, Tasks and Today only, so it is one more arm there.
- **What stands behind a link** (issue #197). The end of its line says how far the change is now: "not merged", "in develop", "still called by ui". Git says it, not the AI, so an answer of last week can be checked without opening anything (`pkg/vcs/linked.blood`). Git is asked when a new link comes to the screen, and again only when a branch has moved, about all links of a project in one go (`pkg/vcs/ask.blood`): one after the other took 87 s for 50 open changes inside a Linux, and takes 7 s now. With two links in a line each word has the short name of its commit. The words take no room of their own: nothing on the page moves when git answers, and where they do not fit they are left out. In a table they do not stand. A commit that git does not know is drawn as plain words, but only when every project of that name was asked and has all of its past; a clone without its old commits, a damaged project, a folder that cannot be read, or a project that is not here, leaves the link as it is (`pkg/vcs/have.blood`, #670). Of the chat the newest 50 links are followed.
- **The card over a link** (issue #197, part 3). The mouse rests on a link to a change for 0.4 s and a small card opens beside it: the title, who and when, the number of files and how far it is, what has to be read, what nobody has looked for ("callers not checked yet"), and the first three lines of the message. It uses the words of the opened change. While the mouse rests there Git is asked once, even on failure. Leaving the link keeps a finished card. An unfinished or failed read ends with that look. Returning to the link asks afresh (#817). It lies over the window and lets the mouse through, so nothing moves and a click still opens the change; it goes when the mouse leaves (`app/preview.blood`, `pkg/changes/peek.blood`). It is on trial until 12 January 2027: when the opened change is still needed nearly every time, it goes.
- **Two projects in folders of one name** (#100, 28 December 2026). The one that is found later is called `other/api`, and which one that is changes with the folders in Settings. So a link, a note on the map and a place on a page may begin with any end of the path: `api`, `other/api`. Where several projects have it, the one that has the commit or the place is meant (`pkg/repo/called.blood`), and links from before go on working. Refused: a number or a long path in each link, for a person has to read and write them.
- **A project and its worktrees** (#740, 30 December 2026). The repository itself is the project, wherever it stands among the chosen folders: git puts it first in its own list ("The main worktree is listed first", [git-worktree](https://git-scm.com/docs/git-worktree)). Only when it lies in none of them the first worktree stands for it. Before, the first folder by the alphabet was the project, so `a-notes` beside `notes` took its place. A link with the folder of a worktree means the project, in Changes, on the map and on a page, for a helper works in one and knows no other name; a project that is called so itself goes before.
- **How git keeps its branches** (#745, 30 December 2026). `HEAD`, the branches and their logs were files, and seven places read them. Git 3.0 puts them into tables in every new repository and gives commits longer numbers ([BreakingChanges](https://git-scm.com/docs/BreakingChanges)). Then 39 of 192 tests failed: no commit of a helper was found, and a folder without a branch was not known as one. Now `pkg/vcs/refs.blood` alone knows it, and asks git: `git log -g` for what moved when, `git rev-parse` for what is checked out in all worktrees at once.
  - A start of git takes 60 ms, so files count where they say the same: `HEAD` of an old repository, and the times that say whether anything moved at all.
  - Refused: reading the tables ourselves, for their form is git's own matter; and `git worktree list` for the branches, for it names a worktree by its folder, and one folder can be written in several ways (`subst`, WSL).
  - GitHub runs all tests with real repositories a second time in this way ("test as git 3.0").
- **The Map** keeps what it uses: the stories, `Show on the map`, and its menus for time and person, which are drawn by `pkg/changes/menu.blood` (`pkg/map/draw.blood:54`). Changes itself no longer listens to these two: on entering it asks for all people, since the last day here.

## 7. Keys and clicks

**The shared menu (#825).** Changes owns the panel in both places. Map can open Time or Person, use the panel and stop a comparison. It passes a `changes.Filter` to the window. The menu asks Blood for the keys when it opens a field. Escape closes the menu first, also during a visit.

Each opening of Person asks Git for names in the current projects. Only its own reply counts. Until then the menu has the authors in the stories and any names read for the same folders. In every menu the mark follows the chosen value, even the first match before an arrow key. If that value goes away the mark goes too. Enter waits for a new choice. Git looks at up to 2,000 commits per project (`pkg/vcs/work.blood`, `read_people`). The menu is a filter over known names.

| | |
|---|---|
| Up, Down, Page up, Page down, Home, End | move over rows and over the lines that fold |
| Enter, or a click | opens the change; on a line with `>` unfolds it, and folds it again |
| Esc, or Left | from the change back to its row. Esc closes the bar of Ctrl+F first |
| Ctrl+F | finds changes by file, word, person or branch; in an opened change it searches its lines ([find-in-changes.md](find-in-changes.md)) |
| Ctrl+Enter | Ask, about the chosen row or the opened change. The same key gives a line or a task to the AI (`docs/design/today.md` and `tasks.md`, section 5) |
| the small sign under the mouse or beside what the keys have chosen, or "Write about it". Tab goes from the list into the chosen change, branch or file, and again Tab to its sign | what the person writes next in the chat is about this (issue #179) |
| Ctrl+Alt+B, with the left Alt | hides the chat beside Changes, and shows it again |
| Ctrl+C on a row | the link to the change |
| in the opened change | Up, Down, Enter, Space as now (`entry_key`, `pkg/changes/entry.blood`) |

A click on "Ask" sends at once, as "Explain" does now (`pkg/changes/changes.blood`, `.Explain`). The question and what goes with it can be seen in the chat. Whoever wants something else writes it there.

**In words of one's own** (issue #179). A change or a branch of the picture, a file, a line of code and what the rules found have a small sign where the mouse is. A change, a branch and a file, which the keys can choose, have it there too: Tab goes from the list straight into the chosen one, and again Tab to its sign (#1098, `pkg/look/keys.blood`). The branch under "You are here" has none. An opened change has "Write about it" beside "Ask". A click sets "About: V42__draft.sql line 12, Keep drafts for 30 days" above the chat field and puts the caret there. So one types "why?" or "put this back". It holds for one message, a cross takes it away, and it is never set because something happens to be selected. The AI gets the folder, the commit, the file and the number of the line behind the words (`pkg/changes/about.blood`); the text of the line is not copied, for the AI can read it there. GitHub starts a comment on a line in the same way: "Hover over the line of code where you'd like to add a comment, and click the blue comment icon" ([docs.github.com, Commenting on a pull request](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/commenting-on-a-pull-request), read on 29 December 2026).

## 8. What the AI is asked, word for word

One button in place of "Explain" and "Check". Nothing is sent without a click.

**"Ask" on a change of a colleague** (the question of today, with one line more):

```
Explain this change:
- Keep drafts for 30 days: commit 74c0e88c1a2b in C:/work/backend
Fixed rules found: migration (V42__draft_age.sql). They miss most things.
```

**"Ask" on a change that belongs to a line, or lies only on this computer:**

```
Check this change with `checker`:
- Export for the order list: commit 5d1c... in C:/work/backend
The person asked for it with this line, word for word: export as CSV too, both repos
The page: Tasks/20261224-163012.md
Fixed rules found: endpoint changed or gone (OrderController.java). They miss most things.
```

**Why it was made** stands in every explanation, with "they wrote" and a link to the place where it is written (#33). The AI looks at five places before it says that no reason is written: the message of the commit, for a merge those of the commits it brought, the comments beside the code, the task, and "Decided" in the wiki. With the places named, 30 of 30 answers had the true reason and its link; before, 12 of 18 did when "Ask" was clicked. In 30 answers about changes without a written reason none was made up ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/33-why/README.md), one small model).

**What changed since your message is in no commit**, and `git diff HEAD` also shows the lines that were there before. So the program writes the exact difference, the one it shows, into `.changed/<sha>.diff` in the folder of the chat and names that file (#110, 28 December 2026, `pkg/vcs/exact.blood`): "what was changed since 14:05 in C:/work/ui, committed or not; exactly the lines in `.changed/5d1c0e88c1a2.diff`". Files like `.env` keep only their names in it. A short path, because the chat stands in that folder on Windows and in a Linux alike.

A second AI only here, because only here is there a wish to hold the work against. The commits that git finds for a place in the code are explained, for their heading names the place and no wish. When a line is known for some of them the question says for which ("The person asked for 5d1c0e88c1a2 with this line"), and only when each of them has one are they checked. The parts of one ticket in several projects are one change, so there one of them is enough (#1279). The line with the wish stands there only when there is one, and below it what belongs to it: for a line of a day "It stands in `Today/2026-12-24.md`. What is set in below it there belongs to the wish.", and below that, when it has a page in Tasks, the page in the same words as then, as for a task (`rest_of`, `app/told.blood`, #1146). Lead reads both places, also for what was not selected or came later (#1250, #1270). A card of the chat for several lines names each of them with its own page. The program keeps no copy of those words, so the AI reads them where they stand now. So the question waits until your pages are saved, and the files are looked at once more. When one of these places has a password without a name, or cannot be saved or read, it goes back to the field of the chat and says why (`State.cannot_look`, `app/told.blood`). What is done by now can still be checked.

**What it may call "not as asked".** Only a wish that is not met, not what nobody promised. Before it says what an edit does, it follows the value through the code around it. On 17 real changes of an open source project it told 20 of 20 hidden edits, and 41 of 48 answers about a change without a fault had nothing there, before 31 ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/64-checker/README.md), one small model, #64).

**"Ask" on the heading:**

```
What came from others since Friday, and what should I know?
- backend, C:/work/backend: 74c0e88c1a2b Keep drafts for 30 days (Ana)
- ui, C:/work/ui: 09ab... Wider order table (Ben)
Fixed rules found: migration in 74c0e88c1a2b. They miss most things.
```

At most 100 changes are named (`NAMED`, `pkg/changes/entry.blood:116`), then "and 20 more that are not named here". Bots are left out and counted. After Compare the first line is "What is different between release-2.4 and develop, and what should I know?" Then come the numbers of both halves, and behind each change what the older version has of it. What is there already stands last.

**"Ask the AI to fetch":**

```
Fetch these projects, with `git fetch` in each folder and nothing else: no pull, no merge, no change to a branch. Say only which of them failed, and why.
- C:/work/backend
- C:/work/ui
```

**Typed instead of clicked: "What came in, and why?"** (#202). Then the AI has nothing of the above and asks the open window, `ws changes new`:

```mermaid
flowchart LR
  Q["What came in, and why?"] --> L[the leading AI] -->|changes new| W[the open window]
  W --> G[git: which projects, their history, merged as one commit?]
  G --> R[the rules, the newest changes first]
  R -->|all known, or its 24 seconds are over| A[the answer]
  A --> L --> H[helpers read the changes] --> P[what you must know]
```

```
The program read this from git at 12:04 today. Nothing was fetched for it. When a branch stands elsewhere by now, ask git.
Changes of pages, tasks and days are not in it: ws history all.

Project backend in C:/work/backend: `main` at 5d1c0e2f77aa, `release-2.4` at 90be11c2d3e4.
What came since Fri 18 Dec 17:30, the newest first:
Today, Mon 21 Dec:
- [Keep drafts for 30 days](Changes/backend/74c0e88c1a2b), Ana, 09:12. Fixed rules found: A migration came (V42__draft_age.sql). Tests: 2 of 14 tests failed (./mvnw test)
Yesterday, Sun 20 Dec:
- [Wider order table](Changes/backend/09ab3f5e6d7c), Ben, 16:40
Nothing came since Fri 18 Dec 17:30 in ui.
What fixed rules found stands behind a change. They miss most things: read the change itself. Tests are named only where this program saw them run for the same commit.
In backend the rules have not looked at these yet: 09ab3f5e6d7c.
```

- Only the program knows what the person has seen. In the trial an AI without this asked back in 4 of 8 orders, and with it in none; it then named 49 of 164 things that one must know, and 16 without
  ([what-came-in](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/what-came-in/README.md)). It does not make a sentence truer: 21 were false with it and 6 without. So every line keeps its link.
- **From when is always said** (#1146): `new` is what the person had not seen before today (section 3), `yesterday` begins at midnight, `week` is seven days and `months` is 90, all that the picture has. Without the word an AI that was asked about last week got what is new, and told the person the wrong change or none: 12 of 48 right, and 48 of 48 with it. As a second command for older changes it was 37: where no time is in the question ("who changed the login last?") nobody thought of it. A word that may be left out was not tried, for a model fills it in (#1178).
- **Each change stands under its day.** With the day only in its row a small model called today's changes yesterday's in 3 of 24 answers, and in 1 with the headings ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1146-since-when/README.md), two small models, a made-up shop).
- **The tests that the program saw** stand behind a change and behind a branch, in the words of the opened change, also "No test seen since the last change" (#1146). Here each commit answers for itself. The opened change leaves that sentence out where a later commit of the same line was tested, for there they stand together. They are known for the exact commit of a helper. Of a merge that brought it, and of what somebody else made, nothing is said, and the last sentence says that.
- **Not solved:** who changed a file last that nobody touched in 90 days. `about` knows it, and the smaller model does not think of it in 5 of 12 chats ([why no sentence says so](lead.md#who-changed-it-1217-built)).
- The question is a page of its own that nobody sees: nothing on the screen moves, and nothing counts as seen.
- **With a time the answer says "was made" and not "came".** Git knows when a commit was made and not when it arrived here. One that was made on Monday and pushed today is in `new`, whose tips the program knows, and not in `yesterday`. So the answer then begins with: "A change stands here by the time it was made. One that was made before that time and came later is not in this list."
- "Nothing came" is said only of a project where nothing came. With more than 100 changes the rest stands below as a sentence, "Not named here: 4 changes more. `git log` has them.", and so does "Of robots: 12 updates.", for they belong to no day.
- **`months` of large projects is not looked through to its end**, and the answer says so. Measured on 2 January 2027 on one core with DSpace, dspace-angular and keycloak, 2,470 commits in 90 days: after the 24 seconds the newest 100 changes stand there with who and when, the others are counted, and of what no rule has looked at yet 20 are named for each project, with how many more there are. Without a limit the rules were not done after 10 minutes either, so more time is no way; whoever wants the rules on an old change opens that one. `yesterday` and `week`, in which nothing was made there, took 1.4 seconds ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1146-months/README.md)).
- Whoever leaves the word out reads in a terminal too which ones there are: "Write ws changes new|yesterday|week|months." The menu for the time on the page has the same list (`TIMES`, `pkg/changes/words.blood`).
- What is not known yet is named and never left out. What was measured stays in the window, so the next question goes on from there. On three real projects with 7 to 12 changes it took 0.4 to 1.3 seconds
  the first time and 0.12 to 0.17 the second. Claude Haiku, given only the question, asked `ws changes` first in 3 of 3 orders (before it took a time).
- An answer when it is asked for, and no file: a file is old exactly when it is needed, seconds after a pull.

**"Which branches are open, whose are they, and is any of them risky?"** (#908). The same way, with `ws branches`: the open work of the picture, however old it is.

```
Project shop in C:/work/shop: `main` at 218780f4cd59, `release/2026.11` at cecc8663f54f.
Not landed, the last commit first:
- [A discount never goes below zero](Changes/shop/46323acbb94b), Citra, `112-discount` for `main`, 1 commit, the last yesterday 16:20, 1 change behind. Fixed rules found: A security rule was changed (RefundResource.java)
- [107-csv-export](Changes/shop/801a1b5ef706), Budi, `107-csv-export` for `main`, 2 commits, the last yesterday 11:05, 1 change behind
Landed, and the branch is still there: `98-login-message` with [aabbd9b1c2d3](Changes/shop/aabbd9b1c2d3).
What fixed rules found stands behind a branch. They miss most things: read all of a branch with `git diff LINE...COMMIT`. A branch with nothing behind it is not known to be safe. Tests are named only where this program saw them run for the same commit.
```

- Without it an AI let a helper look with git: 4 of 4 answers called the landed branch open, and none saw the lost rule ([open-branches](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/908-open-branches/README.md)).
- A branch without a commit for 90 days is only named, and those of robots are only counted. Nobody looks into them, and the answer says so.
- Where git gave no answer, or the time was up, it says "In shop nobody knows whether these landed as one commit". `ws changes` says it too.
- Two branches at the same commit share a line. The same change for two releases has a line for each branch, here and in `ws changes`: one of them can have lost what the other kept, so the rules look at both (#1182).
- A branch that only has main merged into it again has no place in the picture. It is named: "With only merges of their own, and nobody looked whether they landed". The question for one that was merged as one commit does not fit here: when its work then comes with a merge, such a branch has several commits in common with main, and in a trial the answer was the commit of somebody else. A wrong "landed" is worse than a missing one (#294).
- What could not be found out is said at the end for each project, with up to 20 names and how many more: what no rule has looked at, what the rules could not look into, where the clone ends, and what may have landed as one commit.
- A custom page gets the same two answers as rows, one for each branch and each change, and all of them, not only a hundred ([pages.md](pages.md#what-a-page-asks-of-workspace), #1182). The sentences, and what they call missing, are made from these rows alone (`pkg/changes/data.blood`).

**New part of `lead.md`:**

```
# When you are asked what came

Let helpers read the difference of every change that is named, not only its title: `git -C <folder> show <commit>`, for a merge `git -C <folder> diff <commit>^1 <commit>`. Changes that only touch lock files or translations need no reading. Then answer:

1. First what the person must know: it breaks something, it changes who may do what, it changes or deletes data, somebody has to do a step by hand, or a setting is needed. One line each: what was before and what is now.
2. Then in one or two sentences what else is different. Do not list the changes, the person has the list.
3. Every line links to its change: `[Keep drafts for 30 days](Changes/backend/74c0e88c1a2b)`.
4. A reason only when the commit says it, and then with "they wrote". No guesses.
5. When some could not be read, say how many. Never say that the rest is safe.

Seven lines at most.
```

In the part about checking, point 1 becomes: "One sentence that says what is different now. Then, when something is not as it was asked, what." Today the answer has only the second half (`app/assistant.blood:161`), so a change that is as asked for would get no answer to "what changed".

That the AI keeps to seven lines and links each one is a request, not a property of the program. Its answer stands in the chat and nowhere else.

**The AI never** decides what is listed, where it stands, its colour or a fact; writes into Changes; is asked by itself after a pull; fetches, pulls or pushes without a click or a word of the person.

## 9. What is kept

Kept: for each project the last commit of every branch, by its name, on the last day here and on the day before that (replaces `Seen.tips`, which has no names); red rows that were taken away; what each main line answers and asks, by commit. Nothing else.

## 10. Left out on purpose

- Menus for time, person and branch in Changes. Folding and the order by person do that work; Compare has the branches.
- Unread counts, a number in the menu, scores, "risky".
- A summary after every pull by itself, and stored answers of the AI. "After a pull: plain facts at once, the AI explains when asked".

## 11. What is not known

- The rules know Spring, Jakarta, Angular and common folders of migrations. Code in another language is named: "No rule reads .py files. In the rest the rules found nothing." (`pkg/repo/unruled.blood`, #916). It stands in the opened change, in `ws changes` and `ws branches`, and in what the AI and a colleague get. Before, such a change looked like one that was read and found calm. In a project of such a language it stands behind every change; that is so [choice: true before quiet].
- A guard on a route of Angular that comes anew is not told, and the same goes for a lock in Kotlin, which nobody reads here. A method that gets another name or other parameters in the same change looks like a new one, so its new lock is not told either.
- Seven titles, 800 points, 28 points, one day in five and five minutes are choices.
- When the person has changed `lead.md`, the new part is missing there (`pkg/opencode/setup.blood`), and the program has to say so once, as for the lines of Today.
- What an older git lacks stands in [architecture.md](architecture.md#what-git-is-told): below 2.38 no conflicts and nothing written by hand in a merge, and the program does not say so.
