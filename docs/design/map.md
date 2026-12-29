# Map: the final design

The issues: #93 the module, #311 the card, #312 the drawing. The scripts named below are in `docs/design/evidence/map`; the other folders of the council were not kept.

![The card, over the council's drawing](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/design-map-card-2026-12-27.png?raw=true)

*Names from a public project; the works, the answer and the card are made up.*

2026-12-27, after 10 rounds and two readings that looked for faults. For the one who builds it. Nothing of it is built, and nothing of it was run in Blood.

How to read the proofs:

- **[own run]** was run for this text. Scripts: `council/map/final/m.py`, `rel.py`, `fit.py`; single commands stand beside their number.
- **[reader]** was run by one of the two readers and not repeated. **[earlier]** was measured in a round before.
- **[choice]** is a number or a rule that somebody had to set. **[guess]** is a guess.
- `pkg/…`, `app/…`, `README.md`, `docs/STRUCTURE.md` are in `council/map/repo`. `foundation.md` is in `council`, `context.md` in `council/map`. Studies are texts in `council/map/dl`. Public projects are clones in `the folder of reference clones`.
- "TB" is ThingsBoard, "DSpace" is its UI and its server together.

## 1. The one idea

**The Map answers "where". It is one still drawing of all screens, controllers, entities and code folders. One set of places lights on it at a time: the work that is not finished, one change, or the steps of an answer. Behind every name is one small card: what happened here, who asks for it, what was decided.**

What no other module does:

| Place | Its question |
|---|---|
| Today, Tasks | what the person wanted, what is still to do |
| Changes | what happened, over time |
| Wiki | what a thing is for, and why |
| **Map** | **where: which parts of the product does this touch, and does it meet other work there?** |

Why a drawing, and not only a list:

- The person asked for it first: "basically a way to see codebase through visualization", "from bird point of view", "structured, irganized" (`context.md`). "No map" needs a very strong proof.
- In a controlled experiment with 41 people a picture won where the question was spread: "CodeCity significantly outperformed Eclipse by 29–38%", because the list gave no "context provided by an overview (i.e., How many other packages are there in the system?)" (`cc.txt:1398`, Wettel, Lanza, Robbes, "Software Systems as Cities: A Controlled Experiment").
- In another study the map in the IDE was used most for "search results and call graphs"; people saw "whether it is all one place or scattered all over the place" (`km.txt`, Observation 6.2, Kuhn, Erni, Nierstrasz, "Embedding Spatial Software Visualization in the IDE: an Exploratory Study", arxiv.org/abs/1007.4303).
- The same study says what fails: a layout that does not follow the structure was "surprising and often confusing" (`km.txt:212`). So places stand by kind and by name, never by size or by likeness.

These studies tested other pictures. That this drawing beats a good list is **a guess**. Section 8 tests it before it is built.

## 2. Words

- **Place**: a screen, a controller, an entity, or a code folder. Every file belongs to one place, or to "Also".
- **Work**: something that is not finished, in a folder of this computer. See section 3.1.
- **Lit**: in the accent colour with a frame. All else is grey text. All lit places look alike.

## 3. The screen

Menu on the left, chat on the right, as now. `[ ]` is lit.

### 3.1 Opened from the menu: what is in work

```
 Map    In work                                                          Note   Arrow

   1  export as CSV too      shop-ui, shop-api                  now
   2  keep-filter            shop-ui                            12:40
   3  Not committed          shop-api, 4 files                  Friday

 +- shop-ui, main of 13:01 ---------+- shop-api, main of 13:01 ------------------------+
 |  Screens 36       UI code 59     |  Controllers 46    Entities 53    Server code 66 |
 |  account          [1 core/auth]  |  Account           Account        [3 mail]       |
 |  customer                        |  Customer          Customer                      |
 |  login                           |  [1 Order]         [1 Order]                     |
 |  [1 2 orders]                    |  Session           Session                       |
 |  settings                        |                                                  |
 |                                  |                                                  |
 |  Not on main yet: [1 returns]    |                                                  |
 |  Also: 1 package.json            |                                                  |
 +----------------------------------+--------------------------------------------------+
  Branches of others are in Changes.
```

- The numbers on the drawing are the numbers of the rows above. **Two numbers on one name: two works change the same place.** That is the warning, and there is no other sign to learn.
- Pointing at a row keeps only its places lit. A click holds that. A second click opens the work in Changes.
- Pointing at a name with two numbers says in the bottom line: `orders: 1 export as CSV too, 2 keep-filter. Both change order-list.ts`. Else: `No file in common`.
- **A work** is a folder (the main one or a worktree) that has files not committed, or a branch with commits that its main line has not. Folders with the same branch name in two projects are one work. When the program knows that a line of Today made the commits, the work has the words of that line. Else it has the name of its branch. Else "Not committed".
- "now": a file of it was written, or a commit made, in the last five minutes [choice]. Else the time of the newest change. "now" does not claim that an AI did it. Git has only one name for both (`git log --format=%an` gives one name for all 563 commits of the program itself [reader]).
- The newest work stands first. Six rows, then "4 more" [choice]. A work without a change for seven days [choice] lights nothing and stands in one last row, `2 older`, which a click unfolds. So forgotten worktrees do not fill the drawing.
- The rows and lights renew every 20 seconds, the clock that the program has (`app/window.blood:455`). Only the lights and rows change; no name moves for it. While a card is open nothing changes; the line then says "Changed at 13:07. Show".

Why this is the opening: "i want to be aware of what the ai actually doing if it modify the codebase" (`foundation.md`), "where each helper works at the moment" (`context.md`). It replaces "Since your last day here". That set was empty on 189 of 250 weekdays for DSpace [reader], and it repeated Changes. That "In work" is seldom empty for this person is **[guess]**: at the moment of writing the program's own repository had three folders, two of them with files not committed, and both changed `app` [own run, `git worktree list`, `git status`]. The third stands on a branch that is never merged, only for records. It would be a row for as long as it gets commits, and light nothing but the foot line.

Known limit: two AIs in one folder on one branch are one work. The AI is told to use a worktree "when others work in the same project" (`app/assistant.blood`, "How work goes", 4).

### 3.2 Nothing in work

```
 Map    Nothing in work
```

The drawing is there in grey, and every name still opens its card. No other words.

### 3.3 One change, a branch, a release

From "Show on the map" in Changes, as today (`pkg/changes/entry.blood`, "map").

```
 < Changes    Where: Keep drafts for 30 days    Ben, merged yesterday        x
```

- Its places are lit, without numbers. Pointing at a place says which files changed there.
- A change also says it in words, in Changes itself: `Where: orders, Order, core/auth`. "Show on the map" stands there from two places on. One place needs no picture: 55 of 74 landings of the DSpace UI that light something light one place, 73 of 197 of TB's UI [own run, `m.py`].
- A deleted place: in the foot line, `Deleted: [coupon]`.
- When more than half of all names are lit, the head says so: `298 of 302 places`. That is TB from 3.4 to 4.4. DSpace from 10.1 to 10.2 lights 41 of 260 [own run, `rel.py`].
- **Nothing is held back**, not even an edit that is the same in many files. See section 10.

### 3.4 An answer of the AI

```
 Map    Answer: how does a login work?      said by AI                       x
```
```
 |  [1 login]        [2 core/auth]  |  [3 Account]                      [4 auth]       |
```

- The numbers are those of the links in the answer, in their order. Pointing at a link in the chat frames its place, and the reverse.
- When the Map is on the screen and no card is open, the places light while the answer is written: "highlight it in realtime" (`context.md`). Elsewhere the answer has one button at its end, "Show on the map", from two places on.
- A path that is not there: `1 place not found`.
- `x` or Esc leads back to "In work".

### 3.5 Words in the code

Search looks through pages, tasks, days and notes, not through code (`app/finding.blood:1`). Its last row becomes:

```
   "customerId" in the code        Show on the map
```
```
 < Search    "customerId"    14 files in 5 places                            x
```

The bottom line names the files of the place that is pointed at. This is the last step to build (section 7).

### 3.6 Other states

| State | Words |
|---|---|
| no project named | as Changes, with the way to Settings |
| reading | the names stand as soon as they are read; the head says `Reading shop-api`; lights come when all of a set is read |
| git fails | the name of the project and what git says, in one line |
| no fetch today | nothing here. Changes says it. The frame has the time: `main of Friday 17:35` |
| lit places outside of the window | bottom line, `Lit further down: Customer, 3 more`; a click goes there |
| no AI | "Ask" is not there, all else is the same |
| not Angular or Spring | one column, `Folders 24`: the first folders that branch |

## 4. The drawing

**Frames.** One for each project: UI left, servers right, others below. Files are read at the main line as last fetched, else at the own one. When not all frames fit, those with a lit place are drawn. The others are one line: `Not drawn: billing-api, e2e, 26 more`. A click draws one. Reason: thirty projects, even folded, need about 460 rows where 400 fit [reader, derived].

**Columns.** Each is named after what is really read:

| Heading | What is in it |
|---|---|
| Screens | the folder of a component that a route loads: `component:`, `loadComponent`, or `loadChildren` that leads to one. No screen: a route that only redirects or only loads others |
| Controllers | classes with `@Controller` or `@RestController` |
| Entities | classes with `@Entity` |
| UI code, Server code | the other folders, folded |

- Not "API". 148 classes of DSpace answer requests without a controller annotation, 44 files have one [reader]. The heading claims only what was read.
- The screens come from the route and not from a route file in the folder: `loadComponent: () => import('./login/login')` stands in one file for the whole program (`jhipster-sample-app-main/src/main/webapp/app/app.routes.ts:33`).
- Migrations, charts, settings and all else stand in the foot line, `Also:`, only when they are lit.

**Names.** Alphabetical, one row each, without "-page", "Controller", "Entity". Type 12 points or more, rows 18 [choice]. Screens, controllers and entities are always written out in grey. That is 135 names for DSpace and 277 for TB, and both fit at 1,290 × 960: DSpace with columns of 205 points, TB with 123 [own run, `fit.py`; the screens are counted there by route files, so the rule above gives other numbers]. A long grey name is cut; a lit one covers a grey neighbour, and is cut only beside a lit one.

**Code folders are folded.** Heading, number, and only the lit names below it, then "and 4 more" where the column ends. A click on the heading shows all. A folder of more than 150 files [choice] is named one step deeper: `core/auth`.

**What may move.** Nothing moves because of what is lit. A new screen, controller or entity on the main line moves the names below it by one row. That happens after a fetch, never while a card is open.

**Not on main yet.** A place that exists only in a work, on a branch or in a folder, stands in the foot line of its frame, with its number. 6 of 435 changes of TB, 1 of 150 and 2 of 240 of DSpace's two projects bring one [reader]. Rare, but it is the work the person wants to see. Its card reads the files where they are, not on main.

**Lines.** None at rest. After 0.15 seconds on a screen (`REST`, `pkg/map/map.blood:133`) a line goes to each controller it asks, and the reverse. No other lines.

**Zoom.** It opens so that all fits, if type stays at 12 points. The wheel enlarges, drag moves. It never gets so small that names are lost.

**Never more boxes than a picture holds.** Blood 0.0.21 paints 4,096 boxes in one picture on Windows and leaves out the rest without a word (`pkg/ui/win/d3d12_win.c:43`). So the map takes 3,000 at most [choice]: when more would be in sight, the smallest folders stay closed until zooming in makes room for what is in them (`Glass.calmed`, `pkg/map/view.blood`). Counted on 28 December 2026 at 2,560 × 1,400: the rest of the window needs 349 with a chat of 400 messages, the canvas of Changes 1,032 with a thousand boxes on seven lines (issue #508).

**Notes and arrows.** A note is a small mark behind the name; its text stands in the bottom line and in the card. An arrow is drawn when one of its two ends is pointed at or held. Both stay lines in `Map/Notes.md` (`pkg/map/notes.blood:1`). What the AI wrote ends with "(AI)", as now.

## 5. The card

It is the same everywhere: beside a link in an answer, a page, a task or in Changes, and beside a name on the Map. It has the form and the place of the small window of the wiki (`pkg/aside/window.blood`).

```
  customer                 screen in shop-ui, controller and entity in shop-api

  In work
    export as CSV too                              now
  Last on main
    Keep the user after a restart      Ben         4 Nov

  Asked by   signup, orders, 3 more                /api/customer
  Wiki       Customer numbers

  More                                    Ask      On the map
```

- **One name, one card.** A screen, a controller and an entity with the same name are one card. In TB 57 of 198 names are shared so, in DSpace 6 of 129 [own run, `m.py`]. Names that differ are not joined, and nothing is said about a link. Code folders are never joined. Two servers with the same name: the head names both.
- **On the drawing only the touched one lights.** Pointing at it frames the others. To light all three would say that a screen changed when only its table did.
- **What happened**: first what is lit now, else the newest change on the main line. A row opens it in Changes. `No change in the past year`, when that is so.
- **Asks** (a screen) or **Asked by** (a controller): names and the address, never the function. The reader of addresses keeps no function. It knows the method since #112, so of two controllers with one address only the one that takes the method gets a line; both get one where the page does not say with which method it asks (`pkg/calls/answers.blood`). A controller whose interface is generated has its addresses from the `openapi.yml` of the project, by the name of the method (`pkg/calls/described.blood`, #117). In TB 293 of 934 controller functions share their address with another one of their class [reader].
- When nothing is found: `Nobody found who asks. Requests of shop-ui cannot be read.` or `Nobody found who asks. The reading is incomplete.` Never "nobody asks".
- It never says that a caller is affected. A change in a service behind a controller is not seen: 151 changes of TB reach a request although no controller function changed [earlier, `r8rival/out.json`].
- **Wiki**: pages whose `about` names this place or a folder around it. The row is there only when there is one.
- **More** opens in place: up to five older changes, `Uses`, `Used by`, the changed files. `Used by 61 places` when there are more than ten [choice]. `No use found. The reading is incomplete.`
  - Whoever uses an interface uses its class, when there is only one (issue #117, `pkg/map/by_type.blood`). In Spring a controller names `OrderService` and gets `OrderServiceImpl`, which no file names; of ThingsBoard 282 files had no user on the map because of that. With two classes, or one that is written on the spot, the text does not say which one it is, and there is no line.
- A row that has nothing is not there. Rows fill as git answers; their room is kept, so nothing jumps.

**As built (#311, 2026-12-27).** The card has: In work, Last on the main line, Wiki, Asks, Asked by, and the links "On the map" and "Ask". Three things came from trying it on 20 evenly picked places of public projects ([the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/evidence/card-trial.blood)):

- A long title is cut at a word after 80 bytes; some projects write a paragraph.
- A commit that changed over 500 files ("Update license header") is only counted, below the others. Ordinary ones at these places changed 1 to 420 files, the others 653 to 12,985 ([how it was counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/evidence/card-wide.mjs)). Without this they stood in the first three rows at 10 of 12 places of ThingsBoard.
- A copy with a cut history (`git clone --depth`) shows its oldest commits as if they had made every file. The card leaves them out and says `This copy of shop begins on 24 June 2026.`

Not built yet, and left to #312: one card for a screen, a controller and an entity of one name; "More"; callers by the names of their places instead of files.

**Which click opens it.** A link whose address lies in `Map/`, and one with the real path of a file that lies in a project, for that is how a model often writes it: `/home/ana/work/shop/orders.py`, or `../work/shop/orders.py` from the folder of the workspace (`State.follow_real`, `app/links.blood`, #275). The path has to begin with the folder of the project; anything else leads out of the workspace, as before. Plain words are never turned into links. A link with a title that holds words of the code stays what it is, a proof, and opens the window with the code (`pkg/editor/footnotes.blood:67`). A link to a file opens the card of its place, with the file as the first row.

## 6. Mouse and keys

| | |
|---|---|
| Point | the bottom line; for a screen or controller the lines |
| Click, Enter | the card; then Up, Down, Enter for its rows |
| Arrow keys | the next lit name; when none is lit, the next name |
| Wheel, `+` `-` `0` | larger, smaller, all |
| Drag | move |
| `N`, `A` | note, arrow |
| `Q`, or "Ask" | puts a link to the place, unsent, into the field of the chat |
| Esc, empty ground | one step back: card, held row, set, and then to where one came from |

Everything works without animation. The lights change at once.

## 7. Where each fact comes from, and the order to build

| Fact | Source | State |
|---|---|---|
| folders in work, their files | `git status` in every worktree, and the files a branch has that its main line has not (`Files.against`, `pkg/repo/repo.blood:229`) | both exist; the Map asks only the first folder of a project now (`pkg/map/map.blood:142`) |
| "now" | the time of the changed files, read already for `stamp` (`pkg/map/ground.blood:78`), and of the newest commit | exists for one folder |
| words of a work | `Made.number` and `sha` (`pkg/repo/repo.blood:188`), `sent.State.sentences` (`pkg/sent/sent.blood:256`); the program hands them over | exists |
| files by change, one year | `git log --first-parent -m --no-renames --name-only`; 0.7 s for TB [own run] | new, names only |
| places | file lists, routes, three annotations | new, about one `git grep` per project |
| who asks whom | `pkg/calls` | exists |
| uses | `pkg/map/uses.blood` | exists |
| wiki pages | `about` (`markdown.about_in`) | exists |

`git status` took 0.1 to 0.2 s for each of three large projects [own run]. It is asked only while the Map is open.

**Step 0. The test of section 8**, with pictures made by a script. No code of the program.

**Step 1. The card, small.** Its three rows from readings that exist: changes, asks, wiki. It is useful alone: a name in an answer says at once what happened there, and one does not leave the page. Structure: `aside` may not know `map`, for they stand in one row of the borders (`app/borders_tests.blood:11`). So:

- the rule "which place is this file" goes as data into `pkg/repo`, its reading into `pkg/calls`, and `uses.blood` moves there too;
- a new area `pkg/card` draws the card and knows neither `map` nor `aside`;
- the program opens it from `State.follow` (`app/links.blood`), where `Map/` leads to the Map today;
- `editor.Msg.Link` gets the same `at` that `Foot` has, so that the card knows where it belongs.

The first card must read the projects: a grep for addresses took 0.8 to 2.3 s each for three large ones [reader]. The answer is kept until a commit or a file is another one.

**Step 2. The drawing**, when step 0 was passed: columns, "In work", one change, the answer of the AI. The nested boxes, the Map's own menus of time and person, its file view and the named parts go.

**Step 3.** "More" in the card, notes and arrows on the new drawing, `Where:` in Changes.

**Step 4.** Words in the code from Search, when the question about spread was won.

## 8. The test on the first day

Two people. A script draws the pictures from the real history of a public project that they do not know, and from one of their own. On the other side stands **a good list**: the same names, grouped by project and kind, with the numbers ("Screens, 2 of 49"), and with the same rows of work above. A weak list would prove nothing.

Three questions, for each four tasks with the drawing and four with the list, other material each time. The second person has the two sides swapped.

1. Which of these pieces of work meet, and where? (material: real branches that were open at the same time)
2. Which parts of the product does this answer pass?
3. Are these hits in one part, or spread over the product?

**The pass line, set before.** A question is won by a person when more answers are right with the drawing, or when as many are right in a third less time. **The drawing passes when both people win the same two of the three questions.** If drawing and list were equal and each win were a toss of a coin, it would still pass in 16 of 100 cases (3·(1/4)²·(3/4) + (1/4)³ = 0.156). With the old line, "one of four", it was 94 [reader].

**When it fails**, the drawing is not built and step 1 stays. The nested boxes then have no reason either: they were never tested against a list (`context.md`). The numbers go to the person, for the map was their first wish. They decide.

Three things to ask after it, no part of the pass line:

- Is the picture with grey names calm, or a wall of text? Show it beside the same picture with headings and numbers only. 12 points must be readable from the usual distance.
- In a week of use: how often was "In work" empty, and how often did two numbers on one name matter?
- Of 20 opened cards, how many said something that the page before did not? With fewer than 6, its rows are the wrong ones.

## 9. What the AI is told

In `app/assistant.blood:196` the sentence about places becomes, word for word:

> - When you name a place in the code, link to it: `[the login service](Map/library-ui/src/app/core/auth/auth.service.ts)`, with the name of the project (its own folder, not the one around it; a space is `%20`) and the path below it. The map gives these places the numbers 1, 2, 3 in the order of your links, so name them in the order in which things happen. Link only to what you or a helper read for this answer, and say which step nobody looked at.

The form of `Map/<project>.json` (line 100) and "When you are asked to name the parts of a project" (line 250) go, with the named parts. The form of `Map/Notes.md` stays as it is.

"Ask" on a place puts only this into the field, and the person writes the rest:

> [orders](Map/shop-ui/src/app/orders)

The Map itself sends nothing. The AI never moves the view, never names a place or a column, never lights anything that nobody asked for, and never writes that a part is safe. What it lights is marked "said by AI"; that the path exists is checked by the program, that the step is true is not.

## 10. What the two readers found, and what became of it

| Fault | Answer |
|---|---|
| "Since" as the opening is empty or repeats Changes | **Taken.** Gone, with its own mark of time. "In work" opens |
| The test cannot fail | **Taken.** Pass line above, first question gone |
| "The same edit everywhere" hides real changes | **Taken, further.** The rule is gone. The commit `74c0e88c` of DSpace, "readonly-context-for-slow-get-request", puts `obtainReadOnlyContext()` in place of `obtainContext()` 12 times in ten files. That changes how requests are answered [own run, `git show -m --first-parent`] |
| The same rule costs seconds and up to 140 MB | **Taken** with it |
| In its place, leave out changes of more than 100 files | **Refused.** Of 434 landings of TB in 2026, 24 have more. Of the first 14, 12 are merges of the release branch, so real work [own run, `m.py`]. The rule would hide the largest news |
| It does not say what the AIs did | **Taken.** Every light has the number of its work. The menu of persons is gone |
| "now" hides "2 open" | **Taken.** All five words are gone from the drawing |
| "2 open" is false for fixes carried to release branches | **Taken.** Only folders in work count, not every open branch. Reading all branches is not needed |
| One subject on several cards | **Taken**, one name, one card. **Refused:** to light all of them together. It would show a change that did not happen |
| Silent about a change behind the controller | **Taken.** "Changed" is gone from "Asked by" |
| Function names cannot be known | **Taken.** Controller and address only |
| The card is a stack of panels | **Taken.** Two things and "More". **Refused:** to put the wiki row behind "More". It is one line, seldom there, and holds what the person decided |
| The drawing is a table of names | **Half taken.** Code folders are folded. **Refused:** to hide the grey names of screens, controllers and entities. Without the rest nobody sees the spread, and that is what the study above found. "Most boxes have no name at the first look" is the weakness of today (`context.md`). The question after the test checks it |
| "API" misses most of an API | **Taken.** "Controllers" |
| Too much after a holiday | **Taken.** Changes does that |
| What moves, and when | **Taken.** Said in section 4 |
| Limits without a source | **Taken.** Most are gone. Those left are marked |
| Notes and arrows have no place | **Taken** for notes. **Refused:** to leave arrows out. The person asked to draw on the map (`context.md`), and they exist. They show only on pointing |
| Thirty repositories do not fit | **Taken.** Only frames with a lit place |
| No row for what is not on main | **Taken.** The foot line |
| Screens in the present Angular style | **Taken.** From the route |
| The card is the large part | **Taken.** Three rows first, a package of its own, and the test before it |
| "now" has no full data | **Taken.** Every folder is asked, and a commit counts too |
| A click on a link has two meanings | **Taken.** Section 5 |

## 11. Left out, and why

- **Settings with old and new values in the card.** Changes opens the file, and the facts of a change belong there.
- **Size by files, counts of changes, colours by age.** "Size by files says nothing useful" (`context.md`).
- **Frames named after parts of the product ("Account and login").** The trials gave 65 of 72 with rules written after the failures, and 76 % on a second product [earlier]. When 16 of 20 new changes are sorted right, it can come back. An AI would have to name them, so they would be marked as its words.
- **Paths through the server.** Too often wrong or silent [earlier].
- **Open branches of colleagues on the drawing.** They are in Changes. A study at Microsoft found that people rate warnings about edits at the same time as useful in over 70 % of 775 cases (`cone.txt`, "ConE: A Concurrent Edit Detection Tool for Large Scale Software Development", arxiv.org/abs/2101.06542). So this is the first thing to add, once release branches can be told apart.
- **Replay of time, summary of the day, tasks on the map, tests on the map.** Nobody's question in the test needs them.
- **Three candidates with a place elsewhere:** the rule for helpers "before changing a controller, search the other repositories for its address" belongs to the rules for the AI; the list of files that the AI opened belongs to the chat; both need their own trial.

## 12. What nobody has proven

- That the drawing beats a good list. Section 8.
- That "In work" is mostly not empty, and that two numbers on a name matter. A shared place is often a shared file: in 535 of 659 pairs of the DSpace UI and 527 of 563 of its server [reader], for merged branches that were open at the same time. In the program's own two folders today it was not: both changed `app`, and no file in common [own run]. So the bottom line says which it is.
- How many controllers of the person's own projects have no known caller. DSpace hands out its addresses while it runs, so there it is all of them (`pkg/calls/calls.blood`, head). If it is most, the row goes for that project.
- That it is smooth in the real window, and how long the reading takes in Blood. All times here are those of git.

## 13. The second candidate for the drawing

![Two candidates: only what counts, with arrows](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/design-map-answer-boxes-2026-12-27.png?raw=true)

Drawn after the council, when its own drawing was put on a picture with real names (`docs/design/evidence/map-pictures.mjs`). Section 10 had refused the fault "the drawing is a table of names". On the picture the fault is plain: the five steps of a login lie scattered in alphabetical columns, and nothing joins them.

| | A: the council's drawing | B: only what counts |
|---|---|---|
| At rest | about 135 to 277 grey names | the headings, each with a number |
| Lit | a name in its row | a large box in its column |
| Steps of an answer | numbers | numbers, joined by arrows |
| All names | always there | after zooming in, or a click on "35 more" |
| Its risk | a wall of words | a box has no fixed place, so nobody learns where "login" is |

Both have the same places, sets, card and keys, so only the last step of drawing differs. B joins three ideas that held: "Names that are not lit fold into a number" (round 3), "Lines only inside the lit set" (round 2) and "A place too big to say something names its lit parts" (round 4). The recommendation is B. Which of the two is built is for the person to say, since the map is their first wish; neither was tested with people.

The card (section 5) does not depend on this and is built first.

## 14. What became of every idea that held

72 ideas held in ten rounds. "Section" is the one of this text.

| Round | Idea | What became of it |
|---|---|---|
| 1 | System map: Screens, API, Server, Data | sections 3 and 4 |
| 1 | Reach: where will I notice this change? | the lines from a screen to its controllers (4), "Used by" in the card (5). Pages for a change in the server: left out, too often wrong (11) |
| 1 | Open work on the map: two branches in one place | the opening, "In work" (3.1). A conflict itself is said in Changes (built, #280) |
| 1 | One lit set, and the set comes to it | the base of the design (1, 3) |
| 1 | From a change to the screens | "Where:" in Changes (3.3) |
| 1 | The place is a part of the wish | "Ask" puts a link into the chat (6, 9) |
| 1 | The checked picture under an answer | 3.4 |
| 1 | The system diagram (from power grids) | joined with the system map |
| 1 | Two works on one course (from air traffic control) | two numbers on one name (3.1) |
| 1 | Compared with last time (from radiology) | left out: "Since" was empty on most days or repeated Changes (3.1, 10) |
| 1 | The answer is pinned to the diagram (from radiology reports) | 3.4 |
| 1 | A small picture inside each opened change | words instead, "Where:", for most changes touch one place (3.3) |
| 1 | The Map shows what you are already looking at | 3.3 to 3.5 |
| 2 | Paste it: a text becomes the lit set | left out: the chat takes the text, and its answer lights the places |
| 2 | Screens carry the words the users see | left out: needs the texts of each project's translations; the card has the wiki page instead |
| 2 | It says which version it draws, and draws what is still on a branch | the time in each frame, "Not on main yet" (3.1, 4) |
| 2 | Every screen as a picture | left out: the software would have to run for it |
| 2 | Open work under the person's own sentences | the words of a work (3.1) |
| 2 | Lines only inside the lit set | the arrows of candidate B (13) |
| 3 | One picture engine for the Map and the boards | left out: a board is written by hand and the Map is read from git; they already share the drawing of boxes |
| 3 | Names that are not lit fold into a number | code folders (4); all names in candidate B (13) |
| 3 | New and open are one set | "In work" (3.1) |
| 3 | Files and lines leave the Map: one file view | step 2 (7) |
| 3 | Space shows the Map over the list you are in | the card does this without leaving the page (5) |
| 3 | A place opens beside itself, no zoom | the card (5) |
| 3 | Arrow keys stop only at lit places | 6 |
| 3 | A calm pointer, and the same wheel as in Changes | 6 |
| 3 | The Map can draw the version that runs | left out for now: belongs to Jenkins and Kubernetes (#49) |
| 3 | Wide changes stand apart | the count in the head (3.3) |
| 3 | The first day back lasts all day | went with "Since" |
| 4 | The box is a part of the product, both repositories in it | left out until 16 of 20 changes are sorted right (11) |
| 4 | A lit place shows how much of it is different | left out: one mark only, the number of the work (10) |
| 4 | A place too big to say something names its lit parts | `core/auth` (4) |
| 5 | Every place answers for its own past | "Last on main" and "More" in the card (5) |
| 5 | Bright is new, pale is the rest of the day | left out by round 6: a second set existed on 5 of 45 days |
| 5 | A note on the Map is a task that knows its place | left out: a task can hold a link to the place already |
| 5 | The opened place says what is newly checked | left out: Changes shows the tests of a change (built, #284) |
| 5 | A screen and the addresses it asks, joined by the function | the address yes, the function no: it cannot be known (10) |
| 6 | Pointing and opening become one | replaced by "Pointing reads, a click holds" |
| 6 | One kind of line: screen to controller | 4 |
| 6 | The Map keeps no clock of its own | 3.1 |
| 6 | The type size is fixed first | 12 points (4) |
| 6 | Pointing reads, a click holds | 6 |
| 6 | One way back out of everything | Esc (6) |
| 6 | The mouse sleeps until it is moved | step 2 (7) |
| 6 | Do these two versions fit? | left out for now: a question for the release day, belongs to Changes (#313) |
| 6 | The same edit in many files lights nothing | refused at the end: it hid a real change (10) |
| 7 | First change since half a year | the time of the last change in the card says it |
| 7 | A place also says why | the wiki row of the card (5) |
| 7 | A changed controller names its functions and who asks | names and address only (5, 10) |
| 8 | Merged is not new | went with "Since" |
| 8 | The address in the browser finds the place | the address stands in the card (5); typing one leads there in Search, step 4 |
| 8 | Open work says where hands are now | "now" (3.1) |
| 8 | A page lights its places, as an answer does | step 3, with "Show on the map" |
| 8 | "Everybody else" in the person menu | the menu goes (7); Changes has one (`pkg/changes/menu.blood`) |
| 8 | The way through the server | left out: too often wrong or silent (11) |
| 9 | A meeting is news once | two numbers stand as long as both are not finished (3.1) |
| 9 | "Leave out" one change | not needed, for nothing is held back (3.3) |
| 9 | A digit means one thing at a time | 3.1, 3.4 |
| 9 | The sentence speaks only when the drawing cannot | the bottom line (3) |
| 9 | Names never move | 4; given up in candidate B, see its risk (13) |
| 9 | The held list is a card | 5 |
| 9 | The words are handles | pointing at a link frames its place (3.4) |
| 9 | The first picture is the finished one | "Reading shop-api" (3.6) |
| 9 | Setup gets its own names | the foot line "Also:" (4) |
| 9 | An answer says which of its places changed lately | the card says it for each (5) |
| 10 | "No caller found" says what was read | the words of the card (5) |
| 10 | A place says what it is, in the words of its code | kind and project in the head of the card (5) |
| 10 | The frames are the parts of the product | as in round 4 |
| 10 | The card opens where the name stands | 5, built first |
| 10 | What the AI opened for this answer | belongs to the chat (#314) |
| 10 | The AI gets the same card | the sentence for helpers first (#315); the card as a command later (#32) |

8 more ideas were struck and are not listed.
