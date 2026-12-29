# Changes: the final design

2026-12-25, after 10 rounds and two readings that looked for faults.

"[own run]" was run for this text; the scripts are in `scratchpad/chg-final/` (`days.py`, `facts.py`). "[reader]" was run by one of the two readers and not repeated. "[earlier]" was measured before, see `context.md`. "[choice]" is a number or a rule that somebody had to set. "[guess]" is a guess. Paths without a drive are in `scratchpad/repo`.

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

Menu left 208 points, chat right 336, as now. The list is at most 800 points wide [choice], and what belongs to a title stands right behind it, so that the eye does not cross the window. `>` is folded, `v` is open.

### 2.1 Morning, nobody has fetched

```
  Changes                                                      Compare

  No fetch seen today: backend (last Friday 17:35), ui (last Friday 17:36)
  Ask the AI to fetch

  > Earlier
```

"Nothing new" is not said, because nobody knows it.

### 2.2 After a fetch, nothing came

```
  Changes                                                      Compare

  Nothing new since Friday

  > Earlier
```

### 2.3 An ordinary day

```
  Changes                                                      Compare

  New since yesterday                                              Ask

    Keep drafts for 30 days    backend    Ana
      migration
    export as CSV too, both repos    backend, ui    not pushed
      endpoint changed or gone, test deleted

  v 3 changes by 2 people. The rules found nothing in them.
    Round prices per line    backend    Ben
    Wider order table    ui    Ben
    Use the new date picker    ui    Ana

  Only on this computer, in no line of yours
    Not committed    shop    4 files
    "Try a smaller image" and 2 more    chart    branch small-image

  > Earlier
```

### 2.4 The first day after a holiday

```
  New since 11 December                                            Ask

    Keep drafts for 30 days    backend    Ana
      migration

  > 55 changes by 15 people. The rules found nothing in them.

  > Earlier
```

### 2.5 Something does not work (step 2)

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

### 2.6 Something comes in while the page is open

```
  New since yesterday      More came at 10:52. Show                Ask
```

The place for these words is always kept free, so nothing moves.

### 2.7 An opened change of a colleague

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

### 2.8 An opened change that belongs to a line of yours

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

### 2.9 Compare

Two menus, first the older version, then the newer one, as now. The answer is the same list with another heading:

```
  release-2.4  ->  develop                                    Ask    x

    Keep drafts for 30 days    backend    Ana
      migration
  > 41 changes by 9 people. The rules found nothing in them.
```

### 2.10 The other states

| State | Words |
|---|---|
| no project named yet | as now, with the way to Settings |
| still reading | "Reading ..." in the place of the count, never a number that grows |
| a project cannot be read | its name and what git says, in one line on top |
| nobody could look into a commit | "In 2 of them nobody could look: the clone ends there" behind the count |
| no AI connected | "Ask" and "Ask the AI to fetch" are not there; all else is the same |
| Bitbucket, Jenkins (later) | the text of the pull request under "The commit says"; the build as one more word behind the title |

As it is built, drawn by the program on 2026-12-27. Above: no project yet, and a folder that is not there. Below: a folder without git, and a project without a commit. While it reads, "Reading the projects …" stands in the middle; `trees_tests.blood` holds that.

![Changes with no project, with a missing folder, without git and without a commit](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/app-changes-states-2026-12-27.png?raw=true)

### Sizes that carry the idea

- **A row is one line, 28 points** [choice]; a fact adds one line of 20 in grey. Now a row is a card of 64 points with a gap, and ten fill the screen (`pkg/changes/list.blood:106`, `now.png`).
- **No red but one.** Only "still calls" is red. The red box "Must read" goes.
- Files, lines, plus and minus are not in the list. "learns little from file names" (`context.md`).

## 3. The list

**What one row is.** A merge with all it brought, a commit that was made on a main line by itself, or an open branch with all its own commits. A branch has the title of its first commit and "and 2 more". Rows of several projects that name the same ticket are one row, as now, but only for keys with letters like `ABC-12`: two projects are joined today because both have a "#7", "a known fault" (`context.md`).

**What an open branch is held against.** The main line, or a branch whose name begins with `release`, `hotfix` or `support`, whichever leaves it the fewest commits of its own; on a tie the main line. Never any other branch: with B built on A, `git rev-list --count B..A` is 0, and A would look empty [reader]. Main lines are those the program finds already (`pkg/git/story.blood:96`).

**Whose words.** Your sentence stands plain. A title of a commit made on this computer stands in quotation marks. A title of a colleague stands with the name behind it. So one always sees who says it. Why not "the AI wrote": git has only the name of the person at this computer, for the AI commits in that name; the program would claim something it does not know.

**What stands where**

1. Rows with a fact, of everybody, also of your own lines. All kinds of facts of a row stand in one line, separated by commas. These rows are never folded.
2. The rest in one line with its count. **Up to seven titles stand open below it; from eight on it is folded** [choice]. On two public projects with many people 98 of 100 working days bring at most seven, and the median is one [own run, `days.py`: DSpace, 144 working days, without bots; the history of one of the two begins on 24 June]. So an ordinary day shows its titles, and a holiday shows a number. Unfolded, the rows of one person stand together, the person with the newest one first, bots last. That answers "what teammates did".
3. Your own lines without a fact are not listed. The menu has them on the same screen, with their word. "A module that repeats what another one shows is wrong" (`foundation.md`, 8).
4. "Only on this computer, in no line of yours": folders with files that are not committed, always; and branches that no server has, when a commit came since you were last here. It is a fact of git, so nobody has to guess what is work of an AI.
5. "Earlier" unfolds the last 7 days in the same form, then "30 days" at its end.

**Worktrees anywhere.** An AI makes its worktree where its tool wants it: opencode in its own data folder. So the program reads git's own list, `.git/worktrees/*/gitdir`, and shows these folders under their project like any other, never as the place of the person, and only when they have files that are not committed or a branch that stands nowhere else. Git needs 0.05 seconds for each, 0.14 for a new one: 50 worktrees of 526 files took 2.4 seconds [own run, 28 December 2026]. So each look asks all chosen folders and six of the others, those that have waited longest, and all of fifty have had their turn after three minutes. A message to the AI marks the six of each project that git wrote into last, for it waits for the marks (issue #196).

**What is new.** Every commit that no branch had, here or as last fetched, on the last earlier day on which Changes stood open. A day begins at 6:30, as on Today (`pkg/today/days.blood:5`). The program keeps the last commit of every branch already for this (`repo.Seen`, `pkg/repo/repo.blood:179`). Tried [own run]: a new worktree from an old branch of a colleague gives 0 new commits, one commit on it gives 1, and a commit dated in November that arrives today counts too. So the day of arrival is not needed, and git's log is not read for it. The heading says that day: "yesterday", "Friday", "11 December". The first time ever it is "The last 7 days".

**Nothing moves by itself.** Rows are put in when the page is entered and when "Show" is clicked, never else. Instagram did the same after "it can feel unexpected when your feed refreshes and automatically bumps you to the top" ("New Posts Button to Improve your Instagram Feed", about.instagram.com, 22 March 2018). A new word behind a title may appear; a place may not change.

**No unread mark, no count in the menu, no "seen".** What was new in the morning stays under "New" until the next day.

### 3.1 Several long-lived branches (added 2026-12-25)

Asked: how is it with many branches, for example `release/2026.11`, `release/2027.01` and `develop`? The design had no good answer. The program knows only develop, dev, main, master and trunk as main lines (`main_lines`, `pkg/git/story.blood`). A release branch would be one open branch, so all its commits would be one row, and a fix on three branches would stand there three times. This corrects it, and replaces "What an open branch is held against" above where the two differ.

![The list with release branches](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/changes-branches.png?raw=true)

- **A line** is a main line, or a branch on the server whose name begins with `release`, `hotfix` or `support`. A merge or a commit on any line is a row of its own.
- **A row names the lines that have the change**, main line first, then the newest release. It never says "not in". A missing name only means that it was not found by this key (#188: 110 of 148 known ports were found whole).
- **The same change on several lines is one row**: the same commit, or the same author, time of writing and title.
- **A work branch says for which line it is**: "branch start-page, for develop". It is the line that leaves it the fewest commits of its own; on a tie the main line.
- **The opened change has "Where it is"**, one line for each branch: there, check, or not there with "Port". It looks for the lines of the change (`docs/design/where-did-it-land.md`), says when was last fetched, and is #130. "Port" asks the AI; nothing is pushed without a yes.
- A project without release branches shows none of this.
- What one release has and another has not stays with Compare.

![Where an opened change is](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/changes-branches-opened.png?raw=true)

### 3.2 A folder with many repositories (added 2026-12-25)

A folder can hold backend, frontend and end-to-end tests, and beside them repositories that have nothing to do with them. Today the program takes all that are directly in the folder (`find`, `pkg/git/find.blood`), and none can be left out.

![Settings with projects left out](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/settings-projects.png?raw=true)

- Settings shows each repository of a folder with "Leave out" or "Show". One that is left out is gone from Changes, the Map, Search and what the AI is told. Its worktrees go with it.
- A new repository in the folder is shown until somebody leaves it out. The other way round a missing project would look like a quiet one.
- Lines are found for each repository by itself: end-to-end tests may have only develop.

## 4. The facts

| Word in the list | From | Step |
|---|---|---|
| endpoint changed or gone | `pkg/repo/must.blood`, `Address`, `Contract` | 1 |
| access rule | the same, `Rule` | 1 |
| migration | the same, `MigrationNew`, `Changed`, `Deleted` | 1 |
| test deleted | the same, `TestDeleted`, `TestLess` | 1 |
| test off | the same, `TestOff`, but not when the file of the test is new | 1 |
| **X in P still calls A** | `pkg/map/callers.blood` | 1 in the opened change, 2 in the list |
| waits for P | `pkg/calls/ahead.blood` | #191 |

- **"Test off" only when the test was on.** The only fact of the two busy weeks was a test that came switched off in a new file (`74c0e88c`, `AuthorizationCacheIT.java`, one `@Ignore`; in half a year no other test was switched off in these two projects [own run, `days.py`]). No check was lost. In the opened change it still stands.
- **No exceptions for "harmless" ones.** A new migration always says "migration", a rule that changed always "access rule". Whether a rule is stricter is a judgement, and an index can stop writing: "a standard index build locks out writes (but not reads) on the table until it's done" (postgresql.org/docs/current/sql-createindex.html, "CREATE INDEX").
- **No order of rank among the kinds.** Most rows have none or one.
- **The method stands in the sentence about a caller** (since #112, 28 December 2026): "still calls DELETE /orders/7". Before, an address was known without its method, so when `DELETE` went and `GET` stayed nobody was named. Where the code does not say with which method it asks (`const url = …`), only the address stands there, and nobody is accused as long as one method of it is left.
- **It says "what no project here answers"** (since #113, 28 December 2026), and no longer "what nothing answers now": a gateway, or a project that is not on the map, can answer it, and nobody here can know.
- **What a controller has from a class or an interface above it counts as its own** (#113, `pkg/calls/above.blood`), so an endpoint that moved into a base class is not said to be gone, and one that goes from there is. Where nobody can read what stands above, as with an interface that is generated while the server is built, nobody is accused when it is new on the controller, when the description it is made from changed in the same commit, or when the method may still answer from up there: its annotation went and it stayed, or it said `@Override` and is gone.
- **Closing a change ends the search** (#113) before the next project is read.
- **An address can change without its annotation** (#112): the constant it is made of, a part of an annotation on several lines, or a controller renamed to something no compiler reads. All three say "endpoint changed or gone" (`pkg/repo/paths.blood`). A constant that only moved to another class says nothing.

**Your own branch takes an endpoint away that somebody still calls** (step 2). The row says it in grey, before it is merged: "order-list.ts in ui still calls /orders/old". One piece of work often spans two projects, so the other project counts as its branch has it when that branch belongs to the same line, has the same name or names the same ticket; else as its main line has it. Without this the sentence would be false whenever the AI has mended the caller on the branch beside it.

**Two projects landed in the wrong order** (#191, 29 December 2026, `pkg/calls/ahead.blood`). A page is in its main line, and the endpoint it asks for is still on a branch of the server. The change that brought the page says so: "export.ts in ui asks for GET /orders/export, which only the branch order-export in backend has". The line goes when the endpoint is in the main line too.
- It is in ink and not in the menu: it mends itself with the next merge.
- The other way round: a branch on this computer begins to ask for an endpoint that the main line of the server took away in the last days (`Watch.since`). What its main line asked for already is not said there, for that is mended or red.
- Only commits are read, both sides from the main lines. When both halves are on branches nothing is said, for that is normal work. An address that no branch has says nothing either; something else may answer it.
- It goes from the branches of the server, because most of them bring no endpoint and then nothing else is read. It is asked again only when a commit that counts has moved.
- Why: in a [public pair of a UI and its server](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/not-there-yet) the page was first by a day or more in 61 pieces of work since 2023. In 55 of them the endpoint already stood outside the main line.
- Not seen: an endpoint whose annotation stayed and only a constant changed, and a change of the main line that is older than the picture.

**Red** (step 2). An address that a main line answered before and does not now, and that a main line still calls. Then it does not work for everybody.
- Both sides are read from the main lines with `git.grep_at` (`pkg/git/run.blood:101`), never from what is checked out. The present search reads the files in the folders, also those not committed (`git.grep`, `--untracked`, `pkg/map/callers.blood:57`), so a branch of an AI could make red appear or hide it.
- It is red only when the last good fetch of the calling project is later than the moment at which the commit that took the address away **arrived on this computer**, or when that project has no server. A commit can be days older than its push, so its own time proves nothing (#192). Git writes the arrival down (`logs/refs/remotes/origin/main`; what is older came with the clone, and that time stands in `logs/HEAD`). Without either it is never red. Else the same sentence is grey and ends with "as of Friday 17:35", or "as last fetched" when the time is not known.
- It is asked once per project when its main line has moved, not per commit. Every 20 seconds only the time of the branch files is looked at (`moved_at`, `pkg/git/made.blood`; the 20 seconds: `app/window.blood:324`). What a main line answers and asks is kept on the disk by its commit. One reading of a project: 0.9 s for 4,793 files, 3.1 to 3.3 s for 14,263 [reader].
- What speaks for the rule: 620 real commits of ThingsBoard and Artemis that change a line with a mapping. 202 of them took an address away, 858 calls were named, and all are right: 819 were changed in the same commit, 30 by a later one, and 9 were looked at by hand (28 December 2026, `pkg/calls/callers.blood`, head of `callers`). Before that Artemis showed 21 wrong ones in one commit: the page had `${this.resourceURL}/courses/…`, and what `resourceURL` is stands in another file. Since then nobody is accused whose address is only half known while an endpoint ends like it. This silences 118 calls of the same commit that were named rightly, and leaves 598.

**What the code of step 2 does differently** (2026-12-26, branch `92-still-calls`):
- Nothing big is kept on the disk. For each project one commit is kept, from which its main line is compared: at first the one of a week ago. What a main line answers and asks is read again when a main line has moved or somebody has fetched.
- Only the line that work arrives on first is compared (`develop` or `main`), not each release branch. A page on a release that calls what only that release lost is not found.
- What was taken away in the menu is kept by the commit that did it, not by address and file. When another file calls the same lost address later, its row does not come back; the picture still shows it.

**The last fetch.** The program never fetches (`README.md:72`). It looks at files only [all own runs, git 2.54]:

| What lies there | What is said |
|---|---|
| the newest `FETCH_HEAD` of the project and all its worktrees names the main line | its time |
| the newest one is empty | "the last one failed". A failed fetch leaves 0 bytes and a new time |
| the newest one names other branches only | "time not known" |
| there is none | the time of the first line of `logs/HEAD`, when that is "clone: from" |
| a project without a server | it is not named |

A good fetch that brings nothing still writes the names, so its time counts. A fetch in a worktree writes only the file of that worktree. The words are "No fetch seen", because a program can fetch without leaving a trace: "`--no-write-fetch-head`" (git-scm.com/docs/git-fetch). Three projects are named, then "and 4 more". "Nothing new since" stands only when every project with a server has a good fetch today.

## 5. The opened change

One page, one click away. Nothing unfolds in the list itself.

1. **Heading:** your sentence, or the title. Below it the project, who, when, where it is, the commit. A change that was opened from the picture has its title there, and when a line of your page or a task asked for it, that sentence stands on top of the rest with its day (#142). A click leads there, and "Check" gets it word for word. When helpers of two lines can have made the commit, nothing stands there.
2. **The commit says:** the first five lines of its text, without the trailers. It is a claim, and the words above it say whose. It is the cheapest answer to "why". The AI is told to write one (issue #187): what is different now, then `Why:` with the reason it was given and `Also:` with what nobody asked for (`app/assistant.blood`, "How work goes", 5). `Also:` is what the AI says about itself. When it is missing, that proves nothing.
3. **Facts with their proof:** the file and the changed line, as `pkg/changes/must.blood` draws them now, in grey. Without a fact: "The rules found nothing in it."
4. **"Also different"** (`pkg/changes/also.blood`): what is no finding and still has a name, in grey, with its file. Settings with both values and new addresses (#328), and first of all the **fields that a UI still has** (#103, 28 December 2026):

   > OrderDTO no longer has total, but order.model.ts in ui still does

   - No compiler sees it, for the two sides lie in two languages, often in two projects: the screen just shows nothing there.
   - It goes by names (`pkg/repo/fields.blood`, `pkg/calls/fields.blood`). `OrderDTO`, `OrderResponse` and `IOrder` are one thing. In doubt nothing is said: when the field moved into a class above, when another type for the same thing has it, when `@JsonIgnore` hid it anyway, or when the type of the UI has less than half of the other fields. When both sides were changed together nothing is said either.
   - It is no "Must read": 13 of the 139 found in Artemis and ThingsBoard are still in the UI today, so nobody was hurt by them. In 126 (91 %) the people took the field out of the UI too, 18 times only later.
   - Our own reader of Java stays. Held against the official grammar (tree-sitter-java) in 2,046 files of these two projects it finds the same 14,019 of 14,021 types and methods, and the `tree_sitter` that comes with Blood brings no tables for Java.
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
6. **Tests** (step 3), only for a line of yours, whose commands the program knows: "12 tests passed, npm test, 10:52", only when nothing changed after it. Else "No test seen since the last change". The card in the chat compares by project (below, "Tests on the card").
7. **Conflicts** (step 3), only on an open branch and only when it is opened: "Cannot be merged into develop without a conflict: order-list.ts". `git merge-tree --write-tree` with the objects outside of the project (`outside`, `pkg/git/draft.blood:133`): even `--quiet` only avoids "writing most objects" (git-scm.com/docs/git-merge-tree). Without git 2.38 the line is not there.

**Where it is** is said with the words of Today (`Far.say`, `pkg/repo/repo.blood:159`). A branch that was taken in as one commit says "merged into main on 12 December" (step 4). That stays true whatever comes later. "For good" is not said: a later commit can take the work out again, and git still calls it landed [reader].

### "Tell me when it is in main" (issue #189, a trial)

Work often waits for a change of somebody else. An opened branch that the server has carries one line for that; a click, and nothing else is shown until its line has it. Then one row stands in the menu, with a yellow dot, for nothing is broken:

```
Round prices per line
in develop, Ben
```

- A click opens the change that brought it, and the row is gone. The small x takes it away; "Undo" gives it back.
- It comes with a merge, a rebase or a squash, also when the branch was deleted with it (`pkg/git/awaited.blood`). Nothing ever says "not found": after a squash with a deleted branch that would be false at the very moment the work landed.
- Git is asked every 20 seconds, whatever is on the screen, and only while somebody waits. What the server has is known here after a fetch, as everywhere in Changes.
- What is waited for stands in the settings, "waited_for".
- Nobody has shown that this is needed. After a month of use it is looked at again; used once or never, it goes.

## 6. Where the other places show it

- **Waiting for you** (step 2). One order, set here: first what is red, then tasks whose date has come, then lines. All within the six rows (`FIRST`, `pkg/sent/draw.blood:16`). A red row is a third kind of `sent.Row` with a click, which opens the change, and `x`. No "Reply": a reply needs the number of a line (`pkg/chat/chat.blood:30`), and this has none. It goes when it works again. After `x` it stays red in the list and does not come back for the same address and file.
- **The card in the chat.** "Must read: ..." in red (`pkg/chat/said.blood:228`) becomes the grey words of section 4. Step 3 adds one row when others brought something since your message: "From others    12 changes    migration". A click opens Changes.
- **What the card can lack** (issue #109). It comes from what git says at the message and at the answer, so four things could be missing without a word. Now: work of the seconds between the message and git's first answer, a project whose files git may only read through a program of its own, and a round that began before the program was opened have a yellow row that says so (`pkg/git/since.blood`, `pkg/changes/since.blood`). A round survives closing the program in `round.json` (`app/round.blood`). A card whose message was taken away waits and comes back with it (`pkg/talk/talk.blood`). Refused: to hold the message back until git has answered, for writing must never wait. Not done: the cards of older messages after a restart, for what lay there before was only in the memory of the program.
- **Tests on the card** (issue #107). A run is held against the last edit of its own project. Before, any edit counted: the API was changed and tested, then the UI, and the card called the API's tests old. Which project it was is told from the folders of the command: where it began, "cd ../ui", "npm --prefix ui", and every path that it names (`pkg/opencode/ran_in.blood`); the deepest project or worktree that has them is it (`app/observed.blood`), out of those that got a mark with the message. When that is two or none, or only the shell knows it ("cd $DIR"), the row says "project unknown" and every edit counts, for a run under the wrong project would call a change tested that is not. With two projects on the card each row begins with the name. A file that was taken out has no time, only its folder has one, and that can be a later one: so the card says "A file was deleted, perhaps after 1 run began".
  - Refused: a word on whether a test touches what was changed. Without running the tests with a coverage tool only names could tell it. In five open Java projects 37 % of 22,566 changed code files have a test of their name, and of 2,721 commits that changed code and tests together 22 % had the test of every file in them ([the measurement](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/tests-by-name)). The word would be wrong more often than right.
- **How many tests** (issue #108). The number is read from what the tool prints: Maven, Karma, Jest, Vitest, Playwright, Cypress, pytest, Cargo and .NET always name it, Go only with `-v`, Gradle only after a failure; without a number the exit code says it (`pkg/opencode/counted.blood`, with the line in the source of each tool). opencode leaves out the middle of a long output. A tool that names one number for each module, and no total, then gets no number, for it would be too small. Tests in a script that the AI wrote (`execute`) are seen with their exit code, for opencode keeps nothing of what they printed.
  - Refused: tests in another program (the IDE, Claude Code, a terminal), read from their report files. Only Maven and Gradle write such files by themselves; Jest, Vitest, Karma, Playwright, Cypress, pytest, Go, Cargo and .NET do it only when a project says so. So the card would know the tests of a server and be silent about those of its screens, and that looks like "not tested". It keeps saying "No test seen", which is true.
- **The card under an answer** (issue #199). "Changed since" comes when the AI and all its helpers are quiet, and with several helpers that can take more than an hour. So the answer to a line of the page has its own card at once: "Commits found for this line", a row for each project with the number of commits and how far they are, the tests of the newest one, and what has to be read. It says "found", because a commit that no command names is not found (`pkg/git/made.blood`). A click opens the commits in Changes. One answer for several lines has one card, and a commit stands on one card only, that of the first answer. A commit keeps its answer in `lines.json`, also when a rebase writes it anew; the cards themselves are laid anew from that after everything opencode tells (`pkg/talk/found.blood`), so a lost connection can neither lose nor double one. "Changed since" then leaves out every project whose commits all stand under answers, and says of the others what stands twice. When the helpers of an answer pulled and did no work of their own, "From others" stands under that answer too, while others still work. Refused: a card for every arrival, for a pull in a terminal or a rebase would fill the chat with cards nobody asked for. Not known: a commit that the leading AI makes itself has no card, only "Changed since".
- **A link** to a change, in the chat and on every page: `Changes/backend/74c0e88c`. `app/links.blood` knows Wiki, Map, Tasks and Today only, so it is one more arm there.
- **What stands behind a link** (issue #197). The end of its line says how far the change is now: "not merged", "in develop", "still called by ui". Git says it, not the AI, so an answer of last week can be checked without opening anything (`pkg/git/linked.blood`). Git is asked when a new link comes to the screen, and again only when a branch has moved, about all links of a project in one go (`pkg/git/ask.blood`): one after the other took 87 s for 50 open changes inside a Linux, and takes 7 s now. With two links in a line each word has the short name of its commit. The words take no room of their own: nothing on the page moves when git answers, and where they do not fit they are left out. In a table they do not stand. A commit that git does not know is drawn as plain words, but only when every project of that name was asked and has all of its past; a clone without its old commits, or a project that is not here, leaves the link as it is. Of the chat the newest 50 links are followed.
- **The card over a link** (issue #197, part 3). The mouse rests on a link to a change for 0.4 s and a small card opens beside it: the title, who and when, the number of files and how far it is, what has to be read, what nobody has looked for ("callers not checked yet"), and the first three lines of the message. It has the words of the opened change, from the same answer of git, which is asked once. It lies over the window and lets the mouse through, so nothing moves and a click still opens the change; it goes when the mouse leaves (`app/preview.blood`, `pkg/changes/peek.blood`). It is on trial until 12 January 2027: when the opened change is still needed nearly every time, it goes.
- **Two projects in folders of one name** (#100, 28 December 2026). The one that is found later is called `other/api`, and which one that is changes with the folders in Settings. So a link, a note on the map and a place on a page may begin with any end of the path: `api`, `other/api`. Where several projects have it, the one that has the commit or the place is meant (`pkg/repo/called.blood`), and links from before go on working. Refused: a number or a long path in each link, for a person has to read and write them.
- **The Map** keeps what it uses: the stories, `Show on the map`, and its menus for time and person, which are drawn by `pkg/changes/menu.blood` (`pkg/map/draw.blood:54`). Changes itself no longer listens to these two: on entering it asks for all people, since the last day here.

## 7. Keys and clicks

| | |
|---|---|
| Up, Down, Page up, Page down, Home, End | move over rows and over the lines that fold |
| Enter, or a click | opens the change; on a line with `>` unfolds it, and folds it again |
| Esc, or Left | from the change back to its row |
| Ctrl+F | finds changes by file, word, person or branch ([find-in-changes.md](find-in-changes.md)) |
| Ctrl+Enter | Ask, about the chosen row or the opened change. The same key gives a line or a task to the AI (`docs/design/today.md` and `tasks.md`, section 5) |
| the small sign under the mouse, or "Write about it" | what the person writes next in the chat is about this (issue #179) |
| Ctrl+Alt+B, with the left Alt | hides the chat beside Changes, and shows it again |
| Ctrl+C on a row | the link to the change |
| in the opened change | Up, Down, Enter, Space as now (`entry_key`, `pkg/changes/entry.blood`) |

A click on "Ask" sends at once, as "Explain" does now (`pkg/changes/changes.blood`, `.Explain`). The question and what goes with it can be seen in the chat. Whoever wants something else writes it there.

**In words of one's own** (issue #179). A change or a branch of the picture, a file, a line of code and what the rules found have a small sign where the mouse is; an opened change has "Write about it" beside "Ask". A click sets "About: V42__draft.sql line 12, Keep drafts for 30 days" above the chat field and puts the caret there. So one types "why?" or "put this back". It holds for one message, a cross takes it away, and it is never set because something happens to be selected. The AI gets the folder, the commit, the file and the number of the line behind the words (`pkg/changes/about.blood`); the text of the line is not copied, for the AI can read it there. GitHub starts a comment on a line in the same way: "Hover over the line of code where you'd like to add a comment, and click the blue comment icon" ([docs.github.com, Commenting on a pull request](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/commenting-on-a-pull-request), read on 29 December 2026).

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
Fixed rules found: endpoint changed or gone (OrderController.java). They miss most things.
```

**What changed since your message is in no commit**, and `git diff HEAD` also shows the lines that were there before. So the program writes the exact difference, the one it shows, into `.changed/<sha>.diff` in the folder of the chat and names that file (#110, 28 December 2026, `pkg/git/exact.blood`): "what was changed since 14:05 in C:/work/ui, committed or not; exactly the lines in `.changed/5d1c0e88c1a2.diff`". Files like `.env` keep only their names in it. A short path, because the chat stands in that folder on Windows and in a Linux alike.

A second AI only here, because only here is there a wish to hold the work against. The line with the wish stands there only when there is one.

**"Ask" on the heading:**

```
What came from others since Friday, and what should I know?
- backend, C:/work/backend: 74c0e88c1a2b Keep drafts for 30 days (Ana)
- ui, C:/work/ui: 09ab... Wider order table (Ben)
Fixed rules found: migration in 74c0e88c1a2b. They miss most things.
```

At most 100 changes are named (`NAMED`, `pkg/changes/entry.blood:116`), then "and 20 more that are not named here". Bots are left out and counted. After Compare the first line is "What is different between release-2.4 and develop, and what should I know?"

**"Ask the AI to fetch":**

```
Fetch these projects, with `git fetch` in each folder and nothing else: no pull, no merge, no change to a branch. Say only which of them failed, and why.
- C:/work/backend
- C:/work/ui
```

**Typed instead of clicked: "What came in, and why?"** (#202). Then the AI has nothing of the above and asks the open window, `ws changes`:

```mermaid
flowchart LR
  Q["What came in, and why?"] --> L[the leading AI] -->|changes| W[the open window]
  W --> G[git: which projects, their history, merged as one commit?]
  G --> R[the rules, the newest changes first]
  R -->|all known, or 18 seconds are over| A[the answer]
  A --> L --> H[helpers read the changes] --> P[what you must know]
```

```
The program read this from git at 12:04 today. Nothing was fetched for it. When a branch stands elsewhere by now, ask git.

Project backend in C:/work/backend: `main` at 5d1c0e2f77aa, `release-2.4` at 90be11c2d3e4.
What came since Fri 18 Dec 17:30, the newest first:
- [Keep drafts for 30 days](Changes/backend/74c0e88c1a2b), Ana. Fixed rules found: A migration came (V42__draft_age.sql)
- [Wider order table](Changes/backend/09ab3f5e6d7c), Ben
Nothing came since Fri 18 Dec 17:30 in ui.
What fixed rules found stands behind a change. They miss most things: read the change itself.
The rules have not looked at these yet: 09ab3f5e6d7c.
```

- Only the program knows what the person has seen. In the trial an AI without this asked back in 4 of 8 orders, and with it in none; it then named 49 of 164 things that one must know, and 16 without
  ([what-came-in](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/what-came-in/README.md)). It does not make a sentence truer: 21 were false with it and 6 without. So every line keeps its link.
- The question is a page of its own that nobody sees: nothing on the screen moves, and nothing counts as seen.
- What is not known yet is named and never left out. What was measured stays in the window, so the next question goes on from there.
- An answer when it is asked for, and no file: a file is old exactly when it is needed, seconds after a pull.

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

## 9. What is kept, and where the code goes

Kept: for each project the last commit of every branch, by its name, on the last day here and on the day before that (replaces `Seen.tips`, which has no names); red rows that were taken away; what each main line answers and asks, by commit. Nothing else.

- `pkg/changes`: `list.blood` and `rows.blood` are written anew. The red box in `list.blood` goes. `entry.blood`, `charts.blood`, `code.blood`, `since.blood` stay with small changes.
- **Before step 2** the five files that know what an address is (`callers`, `calls`, `spring`, `texts`, `answers`, 833 lines) move from `pkg/map` into `pkg/calls`, below the areas. "No area knows the program, another area, or the world outside" (`docs/STRUCTURE.md`). The map and the worker use it; Changes gets finished sentences. It is worth it without this design: the Map is redesigned next.
- `git` gets one more job: the last fetch.

## 10. The order to build

**0. The trial of section 11**, in the terminal, before any code.

**1. The first version, useful alone.** The list of section 3 with the facts that are there now, the honest line about the fetch, Compare, the opened change without the red box, "Ask" on a row and on the heading, the links, the new part of `lead.md`.

**2. "Still calls".** `pkg/calls`, the look at the main lines, the red row in the menu, the grey sentence on an own branch.

**3. The moment after a pull.** The row "From others" in the card, tests and conflicts in the opened change.

**4. Each only after its own trial:**
- "merged into main on ..." for a branch taken in as one commit. The kept names of branches make it possible also when the server deleted the branch.
- Named facts, "deletes rows from workspaceitem" in place of "migration": 30 migrations and 20 access changes from other public projects, read by hand. More than 1 false in 10, or one missed deletion in plain SQL, and the plain words stay.
- Bitbucket's text and Jenkins' build.

## 11. The test that would prove the idea wrong on the first day

The idea stands on one question that is asked by a click. If the answer is bad, the module is a list and an opened change, and no more.

**Without the program, in the terminal.** Put the new part into `lead.md`. Take the 56 changes of the two public DSpace projects from 7 to 21 December 2026, ask the question of the heading in the form of section 8, and read the answer against the code. Do it three times.
- It has to name `7dd62bfe`, `f2b22471` and `1a00b5a5`, the three from section 1 for which no rule had a word. **One missed in two of three runs: the idea fails.**
- **More than one false sentence in the three answers together: the idea fails** for the heading. "Ask" stays on the single change, where it was measured.
- Write down how long it takes and what it uses of the subscription. Nobody has measured either. Over 5 minutes [choice], the question goes to one project at a time.

**On the first morning with the program.** Hold each fact, the count and the line about the fetch against git by hand. One false word: that rule goes.

**After one week.** Asked without looking: what did colleagues and helpers change, and what do you have to know of it? Then count: how often was the page opened by itself and how often through a link; how often "Ask" on the heading; how often was a red row taken away with `x`. Opened by itself on fewer than one day in five [choice]: the list moves under the answer in the chat, and the opened change is all that is left.

**Result, 2026-12-25: it holds.** Three runs with Sonnet, none told what to find.

| | `7dd62bfe` | `f2b22471` | `1a00b5a5` | time | tokens |
|---|---|---|---|---|---|
| run 1 | named | named | named | 50 s | 138,000 |
| run 2 | named | named | named | 60 s | 145,000 |
| run 3 | named | named | named | 59 s | 138,000 |

The sentences about login, rights, proxy, Solr, Maven, harvesting, cookie, tooltips and the tag merges were held against the diffs: none was false. Not checked: the HAL Browser. The answers are in `docs/design/rounds/changes/trial-56.md`. One question costs about 140,000 tokens for two weeks of two projects, so it is asked only by a click.

## 12. What the two readers found, and what became of it

**Taken, by taking something away**
- The rules as the answer to "is there anything to worry about". They are a small extra now, and the count says "The rules found nothing in them".
- "Nothing new since Friday" before anybody has fetched.
- The exception that hid an endpoint your own branch takes away.
- Conflicts as red, with their rules about ties and 14 days.
- "The first of" seven kinds. All words stand in one line.
- Folding rows with a fact; four per colleague; headings for each person.
- "Landed stays landed", "for good".
- A test run that is older than the change.
- Your own lines, where they repeat the menu.
- "Reply" on a red row. A second AI for a colleague's work. The promise of nine lines.
- The untouched minute. The list now moves only when you ask.
- The day of arrival from git's log, and with it the fault about clones and worktrees.
- Any branch as a base. Choosing the base by a click: Compare does that.
- The method in "still calls GET /orders/old".
- The search in checked-out files, for red.
- `merge-tree` inside the project.
- Rows for each author, stacked branches, "also in 9, 8", "in no branch any more" (built since, `changes-picture.md` and #194), "taken back", a second step of unfolding in the list, keys that jump into the chat.

**Refused, or done in another way**
- *Tell when an old test expects something else now* (#178). In a [trial on 560 changes](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/old-expectations) of 27 hits 7 mattered and 6 were false.
- *Take all rows without a fact out of the list.* On nearly every working day there are seven or fewer (section 3), and "3 changes by 2 people" would hide what three titles say. They are folded from eight on, and the honest line stands above them either way.
- *Mark a title as the AI's words.* Git cannot tell whether an AI or the person made the commit. Quotation marks are true in both cases.
- *Take all own lines out of "Here".* One with a fact stays: the menu does not say that a line takes an endpoint away, and `today.md`, section 11, keeps such things off its rows.
- *A grey word "conflicts with main" behind the title.* It would have to be asked for every open branch, again and again, for something that is solved when somebody merges. It stands in the opened change.
- *Hide migrations that only add tables and empty columns.* Hiding needs a reading of SQL that nobody has tried on other projects. The plain word costs one word.
- *Say "DELETE /orders/{id} is gone" when another method stays.* One more rule and one more sentence, for a case that the plain word covers.

## 13. Left out on purpose

- Menus for time, person and branch in Changes. Folding and the order by person do that work; Compare has the branches.
- Unread counts, a number in the menu, scores, "risky".
- A summary after every pull by itself, and stored answers of the AI. "After a pull: plain facts at once, the AI explains when asked".
- "Port", trying a change on two versions, the parts of the software a change touches: wishes that are written down, none of them needed for the one idea. The parts belong to the Map.

## 14. What is not known

- Nothing of this was built. The numbers come from public projects with many people; how it is in the person's own projects is not known.
- Whether the AI's answer to the heading is good enough for 56 changes. That is the first trial.
- The rules know Spring, Jakarta, Angular and common folders of migrations. For another language the count says the same true sentence: the rules found nothing.
- A lock on an endpoint that comes anew, without an old one going, is not told: the words of `Rule` such as `@PreAuthorize` count when they go (`Counts.Gone`, `pkg/repo/must.blood`). It can answer the UI with a 403.
- Seven titles, 800 points, 28 points, one day in five and five minutes are choices.
- When the person has changed `lead.md`, the new part is missing there (`pkg/opencode/setup.blood`), and the program has to say so once, as for the lines of Today.
- A git inside WSL older than 2.38 has no `merge-tree --write-tree`. Not looked at.
