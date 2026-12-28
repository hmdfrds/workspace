# Wiki: the final design

For the one who builds it. 2026-12-25, after 12 rounds, two readings that looked for faults, and one more round about proofs, releases and movement, again with two such readings. It replaces `design.md`.

How to read the proofs (`scratchpad` is the scratch folder of the session that wrote it):
- `app/…`, `pkg/…`, `docs/…`, `README.md` are files of the program in `scratchpad/ws`, commit d0e4c9c. Read for this text, not run. All line numbers were checked at that commit.
- `foundation.md` and `wiki/context.md` are in `scratchpad/council`. `today.md` and `tasks.md` are in `docs/design`.
- `blood/…` is `src/blood-v0.0.21/pkg/…`, `opencode/…` is `src/opencode-v2.6.4/packages/…`.
- **[own run]** was run for this text. The scripts are in `scratchpad/final`, unless another place is named. **[reader]** was run by one of the two readers and not repeated.
- **[count]** was run, or run again, for this second text. The scripts are in `scratchpad/council/wiki/own`. **[round]** is a number of the extra round that was not repeated.
- **[guess]** is a guess. **[choice]** is a number or a rule that somebody has to set and nobody has measured.

The council's inputs, results and measuring scripts are kept in `docs/design/rounds/wiki` (scripts under `measured`). The downloaded papers are not kept there, only their titles and addresses here.

Nothing of this is built into the program. The diagrams were tried in a program of their own (section 4).

## 0. What the person decided after the rounds (2026-12-25)

This part wins where it says something else than the parts below. What is built already is ticked in #94.

1. **"yes sure you can build it".** The wiki is built, beginning with drawn pages (section 8, step 1).
2. **The proof is a small icon behind its sentence.** "how about the proof is just like float? like maybe icon to that sentense so it doesn't clutter the wiki", "the float icon we can click and maybe a window come out". So: a faint icon; a click opens a small window that floats beside the sentence and shows the code. When the words are gone from the code, only the icon has another colour. This replaces "It is not a new sign" and "Nothing opens inside the page" in section 2.
3. **Diagrams must not be limited.** "is it possible to also add colors? like maybe picture? or stuff? like we don't want something that limited", "can agents do like draw io? or more than that?", "something that ai agents can modify really really easy. like fast and easy to use. and the diagram and visual is really really helpful". Two kinds of Mermaid are not enough. This replaces "Two kinds" and "Mermaid, not a form of our own" in section 4.
   **Decided: a board.** "i think it look good", after the trial `docs/design/trials/wiki-board`. Each box holds something real: a picture, code, a table of the database, a note, an icon, or a smaller board to zoom into. Colours, groups, arrows with something flowing along them, places set by hand, scenes ("now", "with a cache", "when it fails") that glide. It is one small text file in the notation of D2, drawn by our own renderer. The window watches the file, so one line changed by an AI moves the picture at once. The trial is the branch `trial-board`.
4. **History: git.** "yes sure you can use git". Pages stay text files, each line has its history, and there is no second copy; the program does all of it, nobody types a git command (#17).
5. **A proof can be several places** in one window, written as a footnote: `wiki-proofs.md`. "yeah it look good".
6. **One framework under all of it**, before history, window and proofs: `page-blocks.md`. "so it's not squigly and we can just reuse like stuff".
7. **All of it is built.** "ok then let's finish all of this". The order and what is done stand in the first text of #94.

## 1. The one idea

**A page keeps what code does not say: what a thing is for, what was decided, and why. Beside it stands one picture of the steps, made from the code by the AI. When work changes the page, you see the difference in the picture you know.**

Why this is a module of its own:

| Place | Shows |
|---|---|
| Map | the code from above: which part uses which |
| Changes | what happened, commit by commit |
| Tasks | what you still want |
| **Wiki** | **what a thing is for, and what was decided and why. No other place keeps this** |

A sentence that would mislead if it were false links to its code. One click shows the code as it is now.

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
- **That a page is true.** It says from which code it was made. A change by a colleague that nobody checked can leave a false sentence, and the program does not notice that by itself. The date hints at it. A click on a linked sentence shows whether its words are still in the code, and "Check this page" lets the AI look. How often it happens is what the test in section 9 measures.
- **That it makes the AI better at its work.** The one study found says otherwise about overviews: "providing context files does not generally improve task success rates, while increasing inference cost by over 20% on average"; "instructions in the context files are well followed by coding agents, repository overviews [...] are not helpful" (arxiv.org/abs/2602.11988, "Evaluating AGENTS.md: Are Repository-Level Context Files Helpful for Coding Agents?", version of 29 September 2026). So the AI reads the decisions, not the overview.

### The seven questions of context.md, in short

| Question | Answer | Section |
|---|---|---|
| 1. what for, who, when | above | 1 |
| 2. how it stays true | the work that changes the code corrects the page. Git says three hard facts. A click on a linked sentence shows its code. "Check this page" does the rest | 3, 6 |
| 3. how it looks and is written on | short, picture first. One view, as now | 2, 4 |
| 4. which form for diagrams | Mermaid. Changed by words, in its text, or by a click on a step, which changes that line of the text | 4 |
| 5. which kinds | steps first, then flowcharts. No others | 4 |
| 6. movement | a changed picture glides from old to new. You can walk through the steps. Nothing plays by itself | 4 |
| 7. order of the pages | as now: the AI files a page, you may move it | 5 |
| a statement names its code (extra round) | the link carries the exact words. Seen on a click | 2, 6 |
| releases (extra round) | a page speaks about the main line. A release is named in words | 3 |

## 2. The screen

Menu left (208 points), tree, page, chat right (336 points, `pkg/chat/panel.blood:6`), as now. No new column and no new panel. Below the tree stands a small list: how the page is built, and who links to it (see "The outline").

### Empty

```
  Wiki           No pages yet.
  + New page
                 Tell the AI in the chat what you decide: it keeps it here.

                 [Write the first page]  [New page]
```

"Write the first page" gives the chat the question of section 7. It makes **one** page. Without a connection to the AI, and while the AI is at work, that button is not there: the question would only wait behind the other work. "New page" is always there, for pages can be written by hand. "And why" went out of the words, for nobody is asked for a reason (section 7).

### A good page ("Cards" was clicked and is lit, the rest is dim)

```
  Login              + New page under this   (bin)
    Loans
  library-backend    Login
  + New page         AI, from the code of 14 December

                     People sign in with their library card. A lost card is refused.
                                                                            ~~~~~~~
                      Login page          Sign-in            Cards   <-
                          |                  |                 |
                          |--1 card number-->|                 |
                          |                  |--2 lost?------->|
                          |                  |<-3 no-----------|
                          |<-4 pass----------|                 |

                     Decided

                     12 December 2026: signed in for twelve hours.
                                                     ~~~~~~~~~~~~
                     "Night shift lost their work."
                     1 earlier
```

- "AI, from the code of 14 December" is small and grey. A click on it opens the lines below it, another click closes them.
- "1 earlier" unfolds the decision that was replaced.
- `~~~` is the colour that every link has. It is not a new sign. Nothing says "verified".

### The outline, and who links here

Built in #517, after a council ([round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/wiki-outline/round-1.md)). One list below the pages, with two words above it. The strip below the text is gone, so the text goes to the bottom of the window.

```
  Payments                |   Payments
  Accounts                |
  Login                   |   With the number ...
  + New page      Ctrl N  |
  ----------------------- |   How an order is paid
  Contents  Linked from 7 |
  Payments                |   ...
  What it is for          |
 |How an order is paid    |
    The page asks         |
```

| | |
|---|---|
| Rows | the lines that the page itself draws as headings (`markdown.headings_in`), in at most two lines each. A `#` in a block of code is none. The same size always stands equally far in, counted from the largest below the title |
| A click | the heading comes to the top, or as high as the end of the page allows. The caret stands in it, and the page has the keys |
| The mark, one row | while one writes: the heading at or above the caret. After the wheel: the last one at or above a line 48 points below the top, and at the end of the page the last one. It is worked out from the layout of the same picture (`editor.State.place`) |
| `Linked from 7` | the pages that link here, one on a row. A click opens one at its link. Without links the word is not there. Another page begins with `Contents` again |
| Room | the pages get what they need, at most half of the column; the list has the rest. This is the same for every page, so a click on a page never moves the row below the mouse |
| Closing | a click on the word of the open list. The pages have the whole column, also on the next page, while the program runs |
| Keys | Ctrl+Shift+O goes to the headings. Up and Down take the page along, Enter and Esc give the keys back to it |
| While versions are compared | no rows, for another text stands in the window |

Nothing about it is kept but which list is open, how far it is scrolled, and in the editor whether one reads or writes (`State.reads`): a click in the text and a turn of the wheel look the same without that.

Not built: the list in the free margin of a window from 1,840 on. The person has not chosen it.

### The line under the title, clicked

```
  AI, from the code of 14 December
    library-ui/src/app/login                   3 commits since
    library-backend/src/main/java/org/library/login
    develop, last commit 17 December           Check this page
```

A place opens on the Map. "3 commits since" opens them in Changes. This is the only place where that number stands.

### What the line can say

| Git finds | The line says |
|---|---|
| nothing special | `AI, from the code of 14 December` |
| it has not answered for two seconds, and nothing is known of this page yet | `AI. Git has not answered yet` |
| something that the page says stands only in a branch or a release | `AI, from the code of 14 December, in feature/cache, not in develop` |
| … only on your own `develop`, not pushed | `…, in develop here, not pushed` |
| … only in a commit that no branch has | `…, in 4f2c1aa, which is on no branch` |
| … only in the folder, or in the newest stash | `…, with changes that are not committed` |
| nobody has it, and the commit of the page is not on this computer | `…, from 4f2c1aa, which is not here` |
| a clone without all contents | `…, not all of it is on this computer` |
| a place is not in the main line any more | `library-ui/src/app/login is gone` (yellow), for each place by itself |
| the project cannot be read | `library-backend cannot be read` |
| the page has no head | nothing. It is then a page of yours |

**Each sentence is judged by itself (#301).** For each proof and each decided value the first line that is true decides:

| | Git finds | The page says |
|---|---|---|
| 1 | `develop` has it | nothing |
| 2 | `develop` itself had it since it and the commit of the page went apart | **yellow**: old |
| 3 | a branch with the commit of the page has it | grey, with that branch |
| 4 | it stands in a folder or in the newest stash, and is not committed | grey |
| 5 | any other branch has it | grey, with that branch. Yellow when `develop` had it long ago and the page's own commit has it not |
| 6 | the commit of the page, or a file, is not on this computer | grey, and it says that |
| 7 | nobody has it | **yellow** |

The reasons, 128 situations and the ideas that were refused: [`council-releases.md`](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/wiki/council-releases.md). Until 2026-12-27 a page was judged by its commit: while that was "ahead", nothing on it could be yellow. A release is ahead for ever, so a page that was read on a release never became old. In the code: `pkg/git/holds.blood` (the rule) and `pkg/git/gather.blood` (how git is asked).

**Built on 2026-12-26**, with these differences:

- **A click opens the small window that a proof opens too** (`pkg/aside`), and does not unfold lines in the page. That window was built after this text (#220). It has the places, "3 commits since", the main line with its last commit, and "Edit". A second way to unfold something in a page would have been one more thing to learn and to build.
- **The head itself is folded.** Its three to five lines of numbers are for the program and the AI. "Edit" in the small window and the arrow upwards from the title lead into it, and its words are there while the caret is in it, like those of a table.
- **A page without any proof is judged by its places,** and since #308 by the same question as a proof: did `develop` itself ever have it? "It" are the lines that the page's side wrote in that place, and 85 of 100 are enough. So nothing is said after a merge, a squash or a port by hand, and `in release/10, not in develop` after a merge that took nothing over. Whether `develop` has the *number* of the commit is not asked any more: such a merge brings the number alone, and the page said of a folder that `develop` never had that it "is gone". Four ways and 660 measured places: [trials/wiki-arrived](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-arrived/README.md). A page with proofs is judged by them alone: a place has other work in it, too.
- **It says "`develop` has 3 more commits here" and not "3 commits since"**: a page that was read on a release has not seen older commits either.
- **At most the 30 newest commits are opened in Changes**, because each of them asks for its files. The number in the window is always that of all, and the words above the list say "The newest 30 of 214 commits".
- **"Check this page" stands beside "Edit"**, when the AI is connected and not at work, and the page can be written on: not on an old version and not from the chat. In the window of a proof it stands only when the page may be wrong: words are gone, the file is gone, or a value is another one. Under every proof it would be one line too many. A page without a head has no line under its title, so nothing leads to the check there; you ask in the chat.

![Check this page, in the window under the title](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/2026-12-26-check-this-page.png?raw=true)

### While something is not known yet, and when it cannot be

Built in #319. Before that a git that failed once left "cannot be read" on the page until a branch moved, and two projects that hung held up the pages, too.

```mermaid
stateDiagram-v2
  [*] --> Asking: a page is opened
  Asking --> Known: git answers
  Asking --> Waiting: 2 seconds without an answer
  Waiting --> Known: git answers
  Asking --> Failed: git fails
  Waiting --> Failed: git fails, or a minute is over
  Failed --> Asking: the next look, every 20 seconds
  Known --> Asking: a branch moved, or the page names something else
```

| State | On the screen |
|---|---|
| The pages are being read | `Reading the pages …`. On the disk of this computer nobody sees it, for it takes some milliseconds |
| No page yet | `No pages yet. Tell the AI in the chat what you decide: it keeps it here.`, and the buttons |
| The folder cannot be read | `The wiki could not be read:` and its path, above. It is tried again every 20 seconds |
| One page cannot be opened | in the tree `no access`, and in place of its text `The file … could not be read. Another program may hold it.` |
| One page is no text | in the tree `not text`, and `The file … is not plain text, so it cannot be shown or changed here.` |
| A page of the list has no file | in the tree `missing`, and which file is not there |
| Git is asked | the line under the title stays as it was; at first it is only `AI` |
| Git is silent | after two seconds `AI. Git has not answered yet`, when nothing is known of the page. What is known stays |
| Git has failed | `library-backend cannot be read`. The window behind the line says why, for example `git gave no answer for a minute` |

![Git is silent, and the pages are being read](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-states-waiting.png?raw=true)

*Left: git has not answered for two seconds. Right: the pages are still being read. For this picture the answers were held back in a local build.*

![No page yet, the folder cannot be read, one page cannot be opened, is no text, has no file, and a project cannot be read](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-states.png?raw=true)

*No page yet, the folder cannot be read; one page cannot be opened, one is no text; one has no file, and a project cannot be read.*

- **Two seconds** [choice]: most answers come within one, and words that come and go are worse than none.
- **Why it is said at all:** as long as git is silent nothing on the page is yellow, and that looks as if all was well.
- **Files, git and the AI wait in three lines** (`Queue` in `app/behind.blood`). The pages are plain files, so nothing that hangs in the other two can hold them up.
- **The price:** while one project cannot be read, every look asks for all projects of the page again.

### A linked sentence, clicked

The file opens large in the middle, over the page, at the place of the words. It is the same view that shows a picture from the chat. Nothing opens inside the page.

```
  LoanController.java       develop, last commit 17 December        Esc closes

     83
  |  84    @PreAuthorize("hasRole('STAFF')")
  |  85    public void deleteLoan(@PathVariable UUID id) {
     86        loans.delete(id);
     87    }
                                                              Open on the Map
```

When the words are not found, one line stands above the file, and the file begins at its top:

```
  LoanController.java       develop, last commit 17 December        Esc closes
  Not in this file:  @PreAuthorize("hasRole('STAFF')") public void deleteLoan(
                                                              Check this page

      1    package org.library.loans;
```

| Found | The line above the file |
|---|---|
| once | none. The words are marked at the side |
| not at all | `Not in this file:` and the words |
| several times | `These words stand 14 times in this file`. It never picks one of them |
| the file is not there | `SignIn.java is not in develop`, and the words. No file below |
| a setting under "Decided" | `session.hours is 8 here, not 12`, or nothing when it fits |

- It never says "wrong" or "changed". It says what is in the file.
- When only a branch has the words, the view shows the file of that branch, and says `Only in feature/cache`. Otherwise each new proof would be "not in this file" on the day it was written.
- "Open on the Map" stands there only when the words were found. The Map shows the files on the disk, on whatever branch lies there (`pkg/map/ground.blood:65` `ls-files`, `:91` `read_lines`), so it could contradict the line above.
- A link without a title that leads to a place in the code opens the small card of that place in the same window (#311, [map.md](map.md) section 5). "On the map" in it leads to the Map.

### A decided value that is another one in the code

```
  12 December 2026: signed in for twelve hours.
  "Night shift lost their work."
             application.yml in develop: session.hours is 8, not 12
```

The last line is yellow. Beside a place that is gone, it is the only thing about code that a page says unasked. It names file and key, because "8, not 12" alone says nothing when an entry has two settings or a value is `false`. A click opens the file, as above. **Built in #222, with small differences: `wiki-proofs.md`, "What became different".**
- The key is not there: `application.yml in develop: session.hours is not there`. The file is not there: `application.yml is not in develop`.
- The value fits: nothing is added.
- **For work that is on its way it is grey:** `application.yml in develop: session.hours is 8, and 12 in feature/hours`, or `… and 12 is not committed`. So yellow means: `develop` had it and gave it up, or nobody has it. When the branch of the page has another value by now, both are said: `… is 8, and 14 in feature/hours, not 12` (#301).
- An entry that was replaced is never compared. Its words stay as they were, so it would be yellow for ever.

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
    12 December 2026: signed in for twelve hours.
  - session.hours = 12                                      Put back
  + session.hours = 8
```

- Red with "−" is gone, green with "+" is new. These are the signs and colours of Changes (`pkg/changes/code.blood:24`), so there is nothing to learn.
- **Below "Decided" the raw text is compared,** with addresses and titles. The page still says "twelve hours" when somebody writes `= 8` into the link, and the yellow line would go out. So this change has to be seen, and it is: "Login changed", red and green. The value that is written for the first time, with the work, is a green line too.
- **Above it only what is drawn is compared.** A quote of code that was renewed below an unchanged sentence says nothing to you, so there is no "Login changed" for it. Nor for the head of the page.
- "Put back" brings back the old words of that place. Ctrl+Z undoes it.
- Esc shows the page as it is. Opened from the tree, the page shows itself normally, and `changed since you last saw it` stands behind the line under the title.
- When you leave the page, it counts as seen. Not one that another program changed while it was open and that you did not look at since: it stays news until you compare it or say that you have seen it (#389).
- **Built on 2026-12-26** (#217, #218, and the board after them). What was seen last stands in `seen.json` as whole texts, and not as times or check sums: only a text can be shown again and put back. The last version in the history is no answer, for it is what was written last and not what was seen last. What this program writes itself is no news; it knows that from the list that the history uses (`files.Act`).

### The AI explains with a picture

**Built with boards** in place of Mermaid, as everything drawn here: [wiki-board.md, "A picture in an answer"](wiki-board.md#a-picture-in-an-answer). Other than in the text below, it stands small in the chat like every board (#211), and what it is compared with is the board that the answer names, not whatever page is linked. What follows is the first design.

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

Everything here works, also the click on a linked sentence and the yellow line, but not "Write the first page", "Check this page" and `<-`. You write pages by hand, as now.

### Sizes that carry the idea

- **Text 640 wide, as now** (`pkg/editor/editor.blood:94`). It is not touched.
- **A diagram** may use the whole room between tree and chat. Three parties in 640 points have 213 points between two columns, about 32 letters of 13 points; six have 107, about 16 [own run: `labels.py`, arithmetic with 6.6 points for a letter, a guess].
- **Labels break into rows.** In 23 real step diagrams with 175 labels the middle one has 25 letters, 34 % have more than 32, 4 % more than 64 [own run: `seqs.py`; Markdown of the clones in `src` without diagram software; a small sample, mostly tools]. So with three parties nearly all fit into two rows. Columns with long labels stand further apart than others.

## 3. The rules

There are four, and they are the same as before.

**1. A page is short.** One or two sentences, at most one picture, then "Decided". Numbers stand only in decisions. "too lazy to read" (foundation.md) is the reason for all three.

**2. A picture only where it earns its place:** the steps cross projects, or you asked for it. Otherwise the page has none, and nothing in it can go stale but the decisions.

**3. The page moves with the work.** When the AI has changed the code, it corrects the page before it answers, also when the work is still on a branch. The program says so in the line under the title until git has the commit in a main line. Nobody has to wake up after a merge.

**4. The program says only what git and files say.** A place is gone. A value is another one. A commit is not in develop. And on a click: these words are in this file, or not. Everything else is the AI's word: the page begins with "AI", and an answer of a check stands in the chat, not on the page.

### Why the page does not wait for the merge

The first two readers found that the step after the merge had nothing to start it. That is true and it is gone. They proposed to keep the corrected text aside and put it in place when git shows the commit in the main line. This is refused:
- The text would never come after a squash, and after a rebase the commit has another name. Today's design says it already: a squash is not seen (`today.md`, section 6; `pkg/git/made.blood:61`).
- Two branches would hold two texts for one page.
- You read "it is done" in the chat and see the old picture in the wiki.

The price: a page can run ahead of `develop`. The line under the title names the branch, and git takes it away. If the work is dropped, "Put back" stands in the difference as long as you have not left the page; after that the old text lies in `Wiki/Deleted`.

### Why a linked sentence gets no mark

The wish was: "maybe we also can know that the fact might be wrong and need to revalidate again", and "we need to think so it doesn't clutter the ui/ux" (wiki/extra.md). The first half is met on a click and in each check of the AI. It is not met at rest. This is the price, and the reasons are numbers:

- **Words that are gone say little.** Before one very large commit 11 chosen proofs were marked, and behind none of them stood a false sentence [round; a judge read them].
- **Words that are still there say little too.** Of 20 sentences that did become false, the short quote was gone in 8, the whole condition around it in 13 [count: `q1first/recall.py`]. Seven false sentences would have looked fine even with the whole condition.
- **They are rare.** Of 55 chosen proofs 3 were gone after a year [count: `q1first/replay.py`, ThingsBoard, December 2024 to December 2025].
- "Marks that are wrong or too many are ignored after a week" (wiki/context.md).

A setting is different. "8, not 12" is a fact and needs no reading. In a year 32 of 1,913 settings of ThingsBoard's programs got another value, and 294 were gone, 290 of them with four kinds of queue that were taken out [count: `repair/keys.py`, `repair/gone.py`].

A row "its words are not there" behind the line under the title was proposed. It is left out: it has the same weakness as a mark, and the person "does not visit places out of duty" (foundation.md), so nobody would see it.

### Releases

**A page speaks about the main line.** What holds only in a release is said in words: "Customers on 9.x keep eight hours." Such a sentence has a plain link or none, because its value would be compared with `develop`. "How is it in 9.x?" goes to the chat.

**A click on a decided value tells it for each release (#301, step 2).** Below the places in the small window stands a table:

| In | session.hours |
|---|---|
| develop, release/2027.01 | `8` |
| release/2026.11 | `12` |
| release/2025.08 | not there |

- One row for each value, `develop` first. It has the releases that somebody still works on: the three that got a commit last, and every other one that got a commit in the last 90 days (`goes_on` in `pkg/repo/releases.blood`, the same two numbers as in Changes).
- A release is known by its name: `release/2026.11`, `stable/5.1.x`, `26.4`, `8-1-stable`, `dspace-9_x` (`is_release`, one function for the wiki and for Changes). A name that is not recognised costs a row, never a colour.
- In a project with a server only the releases on the server count: one that is only on this computer was not made yet.
- Quoted code gets no table. In 141 comparisons of chosen proofs with three releases 9 differed [count: `releases.out`, part D]; five of them were only other wording, four were missing there, and none was a contrary rule [round].
- No table without a release, and none when nobody can say the value of `develop` (a template, a file that git cannot show).
- There are still **no marks** for releases on the page itself: a release at rest is not a fault of the page.

**The day of the fetch** stands behind the last commit, "develop, last commit 17 December, fetched 18 December", only when git proves it: a `FETCH_HEAD` of the project or of a worktree names `develop` at the very commit that is compared. After a fetch of one release only, nothing is said.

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

**It glides when it changes, and you can walk through it.** Changed on 2026-12-25 after the round, on the person's word: "we want diagram, visual, animation the really really useful and dynamic where can change just like that". The round had left gliding out as "unproven for this picture, not disproved". It was then tried (`docs/design/trials/wiki-diagram`, Blood 0.0.21, five tests, two with simulated clicks and typing):
- **Gliding.** Each place goes through `v.spring` (`blood/ui/view.blood:2592`), so there is no second code for movement: the text is read again, the places are computed, and the picture moves there in 0.4 seconds. A step keeps who it is when it moves, gets other words, or goes to another name. A new step fades in. It follows the wish for less movement: `MotionPref.Reduced` goes "straight to `target`" (same file, above that line).
- **Where it helps** by the studies: when things change their place. Charts that glide were followed better than charts that jump (`scratchpad/heer.txt`, Heer and Robertson, 1.25 seconds). In diagrams whose boxes had moved, differences were found in 15 seconds with movement and in 28.9 with coloured differences alone (`wiki/own/dl/gi.txt`, second study, 12 people). So: while you type, when you change a step, and when the AI has changed the page that is open.
- **Where it does not:** the difference with red and green holds old and new in one picture, and stands still. The study against movement (Tversky, "Animation: can it facilitate?", 2002) is about learning from pictures that play by themselves. Nothing here does.
- **Walking through:** "Walk through", then Next, Back or the arrow keys. The step that is told is lit and a light runs along it, those to come are dim.

**The light** is the answer to "the ai can play around the visualization and highlight it" (wiki/context.md). A click on a box or a step, or on a link in the chat such as `Wiki/login.md#Cards`, lights it, its arrows and their other ends. The rest is dim. Esc puts it out.

**Built on 2026-12-26, with these rules:**
- **A place stands behind `#`:** `Wiki/login.md#How it works` or `#how-it-works` is a heading, as on GitHub; `Wiki/login.md#Cards` or `Wiki/ui/login.board#Cards` is a box. A heading wins when both have the name. A box is found by its name in the text (`api.cards`), then by the last part of it (`cards`), then by the words on it. Large and small letters are the same.
- **A heading comes to the top and gets the caret. A box lights up on its board, and the caret stays,** because whoever looks at a picture does not write there.
- **A name written as code leads to the box too:** `Cards` between two signs of code, on the page that shows the board and in the chat beside it. It has the colour of a link then. Other words do not: a click in a plain word puts the caret there.
- **One light in the window.** A new one puts the last one out, and Esc does too, before it does anything else in the page.
- **Lit are the box, what an arrow joins it to, and the boxes around these.** What only stands beside a neighbour in the same box is dim.
- **The page and its boards may still have to be read.** The place is looked for in every turn, for three seconds [choice]. Then the line below says `There is no "Cards" on this page.`

```mermaid
stateDiagram-v2
  [*] --> Asked: a link with a place is clicked
  Asked --> Found: the page is open, and has the heading or a board with the box
  Asked --> NotThere: three seconds later
  Asked --> [*]: somebody goes to another place
  Found --> [*]: the caret is there, or the box is lit
  NotThere --> [*]: it is said below
```

**The difference** is drawn into one picture, not beside it. A study of such pictures: fewer errors when judging how many lines came or went (0.08 against 0.25), no difference over all questions, and liked better (`scratchpad/dm.txt`, lines 6, 140 and 141: "Difference Map Readability for Dynamic Graphs", Archambault, Purchase, Pinaud).
- Steps: two lists of (from, to, label), compared as lists of lines. Gone rows stay between their neighbours, without a number.
- Flowcharts: the union of both is laid out as one flowchart. Blood does that work too.

**Changing one.**
- Click a box, then "Ask the AI" (built on 2026-12-26; the round had a sign, `<-`, which nobody could read): "About: Login, Cards" stands above the chat field, the caret is in it. The message gets a last line with the link to the box, so the AI knows the file and the name, and the box can be lit again from the chat later. You say "there is a cache in between". The AI changes only the lines it needs.
- Enter or a double click: the text opens below the picture with the caret in that line, and the picture follows. This is how a picture line works today: "The words of a picture come back below it while they are covered" (`pkg/editor/sheet.blood:87`). You add a step by writing a line, take one out by deleting its line, and move one by moving its line.
- In a flowchart the caret goes to the first line that has the key of the box as a whole word. Blood does not say where a box stands in the text: `FlowNode` has key, label and shape, but no place (`blood/mermaid/types.blood:199`).
- To give a box another name, use `<-`. The words are not selected for you: in 23 real step diagrams 18 of 73 parties are drawn by their key and stand on several lines [count: `build_parties.py`]. Changing one line would make a second party.
- **A click on a step** (tried, as above): its words become a field in place, and beside the picture stand Up, Down, Turn round, New step after it, Remove. Each changes that line of the text, or swaps it with the next one; Ctrl+Z takes it back. Inside and out of a frame is only a line up or down.
- **Boxes of a flowchart by a click: wanted, not tried.** Another name for a box and a new or removed arrow are changes of one line. Taking out a box is harder: 1,004 of 1,262 boxes are first written inside the line of an arrow [round], so the arrows left over have to be written again.
- **Boxes are not placed by hand.** Mermaid has no places for them, so a place made by hand would need a second form that GitHub and the AI do not know. In step diagrams the order of the text is the place.
- **A syntax of our own: not now.** What Mermaid cannot say is added as a line that others skip (`%%`), when it is needed for the first time.

## 5. The page itself, keys and clicks

**One view for reading and writing, as now.** The person has not ruled on it (wiki/context.md), and no fault was found in it. New is what is drawn: tables, quotes, italics, struck words, diagrams. Today they stand there as raw signs (wiki/now.png). All blocks follow one rule, the one that pictures have: drawn while the caret is outside, their text while it is inside. Today and Tasks get the same, because the editor is one.

**The address of a link stays folded while you write on its words.** Today the caret in a link unfolds all of it (`pkg/markdown/marks.blood:75`). With a quote of code inside, "Only staff delete a loan." with its right quoted would grow from 25 letters to 165, on a line that holds about 96, and the text below would jump [count: `repair/fold.py`, with the guess of 6.6 points for a letter]. New rule for every link: `](address "title")` unfolds only when an end of the caret or of a selection stands inside it, that is behind the last letter of the words. The caret then still never stands in something that cannot be seen. The words themselves are edited as plain words.

Colours in code: TypeScript, JSON, Shell and SQL from Blood (`blood/syntax/README.md`). Java and YAML are missing there and are what this person reads. A small one of our own colours words, strings, numbers and comments, later (section 8).

**Built on 2026-12-26, in another way:**
- **One painter for all languages, and not the one of Blood.** Boards and the small window of a proof had it already (`pkg/boardview/colors.blood`). A second one would give the same line two looks. Its price: it knows the words of many languages at once, so a word like `end` can be coloured in a language that has no such word.
- **Only a block with the name of a language is coloured.** One without a name, and `text`, `md`, `log` and their like, are words.
- **Lists with numbers are counted, and the text is left as it is.** `1.` `1.` `1.` is shown as 1, 2, 3, as GitHub shows it, so an entry can be put in between without touching the others. Enter goes on with the next number. A list goes on over empty lines and over what is moved in below its entry.
- *Limit:* a line of a paragraph that begins with "2026. " counts as a list. CommonMark lets only a "1." begin one there.

**Order.** `Wiki/SUMMARY.md`, as built (`pkg/wiki/order.blood:1`). The AI puts a page where it belongs, you drag it elsewhere. The program sorts nothing.

| | |
|---|---|
| click on a page, a link, a tag | opens it, as now |
| click on a link that has a title, or on the yellow line | opens its code over the page |
| click on a box or a step | lights it |
| Enter, or double click on it | opens its text |
| "Ask the AI" on a chosen box | "About: Login, Cards" above the chat field, with the caret in it |
| Esc | closes the difference, the code or the picture over the page, else puts the light out. One thing at a time |
| arrows Up and Down | go through a diagram as through one line |
| Ctrl+F | searches the open page ([find-in-page.md](find-in-page.md)) |
| Ctrl+N, Ctrl+L, Ctrl+Z, Ctrl+V | new page, box, undo, picture, as now |
| Ctrl+Shift+O | the outline gets the keys (section 2) |

Not there: typing on a lit box does not jump to the chat. "A click never moves the caret into the chat; only "Reply" does" (`today.md`, section 5). "Ask the AI" is that Reply.

### Two who write in one page at the same time

You type in a page, and in the same moment an AI writes its file. Until now the file of the AI was put beside the page, as "sign-in (2).md", with a line that says so. Nothing was lost, but somebody had to put both together by hand. Now both are kept in the page when they wrote in different lines. The same holds for a day and for a task.

Three texts are compared: **known** (what the file held when the window read or wrote it last), **disk** (what it holds now) and **window** (what was typed). It is asked only when something typed is not saved yet *and* disk is not known. Else nothing changes: saving writes as before, and a page in which nothing was typed takes over the file as before.

```mermaid
stateDiagram-v2
  [*] --> Same: the file was read or written
  Same --> Typed: a letter
  Typed --> Same: saved, disk is still known
  Typed --> Compared: saving finds that disk is another one
  Compared --> Joined: they wrote in different lines
  Compared --> Beside: both changed the same line, or the file is empty, cut off or no text
  Joined --> Same: written, and only then shown in the window
  Joined --> Typed: it could not be written
  Beside --> Same: the other version is moved to "sign-in (2).md", and that is said
  Beside --> Typed: it could not be moved or written
  Typed --> Same: the file is gone, so the words are written anew
```

| What happened | What becomes of it |
|---|---|
| changed lines that are different ones, also neighbours | both changes |
| lines put in at the same place | both, first those of the file, then those that were typed. The same lines only once |
| both wrote in the same empty line | both, in the same order: there was nothing in it that could be lost |
| both took the same lines away | they are gone |
| both changed the same line, or one changed what the other took away | not joined. The other version goes beside the page, as before |
| the file is empty, or only the beginning of what it was | not joined, for a program may be in the middle of writing it. As before |
| the file was deleted | the page is written again, for its words are only in the window. As before |
| it cannot be written | the text stays in the window as it was typed, "This page could not be saved" is said, and the next save tries again. Nothing of the file is taken over, or it would count as typed here |
| the file changes once more between reading and writing | that version goes beside the page, for it was in no comparison |

**Why by lines and not by letters:** two changes in one line can fit as letters and be nonsense as a sentence. Git, too, joins by lines. Unlike git, neighbouring lines are joined: in a page each line is a paragraph or an entry of its own, and an AI writes the entry below the one you type in.

**Why no line says it:** what the AI wrote shows up in the page as it does when nobody types, and the history has both with their names, because the program notes what the file held before it wrote (`pkg/files/acts.blood`).

*Limit:* what could be taken back with Ctrl+Z in this page before is not there any more after a join, as after every change from outside.

## 6. Where each fact comes from

**The file**

````
---
about:
  - library-ui/src/app/login at 9b0e2d4
  - library-backend/src/main/java/org/library/login at 9f1c3e0
---
# Login

People sign in with their library card. A lost card is [refused](../Map/library-backend/src/main/java/org/library/login/SignIn.java "if (cards.isLost(number)) {").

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

- 12 December 2026: signed in for [twelve hours](../Map/library-backend/src/main/resources/application.yml "session.hours = 12"). "Night shift lost their work."
  - 3 March 2026: [eight hours](../Map/library-backend/src/main/resources/application.yml "session.hours = 8"). "Auditors ask."
````

Plain Markdown. GitHub shows all of it; the quotes were sent through its public Markdown service with both kinds of quote signs and came back whole [round]. The head has one list: the place, and the commit at which it was read. There is no date in it and no "checked": the date comes from git, so the AI cannot get it wrong.

**The title of a link says what must stand in the code.** Titles are part of Markdown: "a sequence of zero or more characters between straight double-quote characters, including a " character only if it is backslash-escaped" (spec.commonmark.org/0.31.2, "Links").

| Title | Compared |
|---|---|
| any words | they stand in the file, exactly once. Spaces, line breaks and backslashes do not count. Seen only on a click |
| `key = value` under "Decided", in a `.yml`, `.yaml` or `.properties` file | the value of the key. Seen on a click, and unasked when it is another one |
| none | nothing. A plain link |

- **The words are quoted on until they stand once.** For a right this means: with the head of its method, `"@PreAuthorize(\"hasRole('STAFF')\") public void deleteLoan("`. Rights need it: 813 of 844 in ThingsBoard's controllers have the same words elsewhere in their file [count: `attack/rights.py`]. With the head of the method 815 of 817 and, in DSpace, 168 of 168 stand once. Conditions stand once with at most five lines around them in 4,279 of 4,343 and 3,373 of 3,514 [count: `build_longer.py`]. So nothing has to find a method in Java or TypeScript, and a route of Angular or a line of HTML works the same way. The price: a longer quote is gone a little more often. As it is seen only on a click, this costs little.
- **A template is no YAML.** A file with `{{` in it, a file that cannot be read, and one with several documents are not compared as settings, and nothing is yellow. 579 of 1,065 YAML files in the Prometheus charts have a line that begins with `{{` [count: `repair/profiles.py`]. In a template the title holds exact words, such as `replicas: 3`.
- **Only entries that are not indented are compared.** An indented one was replaced.

| Fact | From |
|---|---|
| "from the code of 14 December" | the date of the commit in the head, the oldest of them |
| which branch has the words | the file at the tip of each branch, first of those that have the commit of the page (`git for-each-ref --contains`) |
| whether `develop` ever had them | `git log --first-parent --sparse --raw` over the file: every version that `develop` itself held |
| which line is the main one | `develop`, `dev`, the server's own, `main`, `master`, `trunk` (`pkg/git/story.blood:98`), as the server has it |
| a place is gone | its path is in the commit of the head and not in the main line, and the main line once had it |
| commits since | `git log`, only when the line under the title is opened. About 0.05 s for three months of one folder [own run: `scratchpad/wksince/folder.py`] |
| the decided value | the title of the link, after the first ` = ` |
| the value now | the file in the main line. YAML with Blood's `yaml`, which `helm` uses already (`pkg/helm/package.blood:12`), `.properties` line by line. Quotes are ignored. A key may be nested or written with dots |
| whether the words are there | the file in the main line, and when it has them not, the seven lines above |
| "last commit 17 December" | the date of the commit at the head of the main line, as it is on this computer |
| a page changed | the text you last saw, kept in the program's own folder beside `chat.json`. Without the head. Above "Decided" without addresses and titles, below it with them |
| "Linked from" | the links of all pages, as they were read last |

- **`${SESSION_HOURS:12}` counts as 12.** This one form is needed: 987 of 1,357 values in ThingsBoard's settings file are written so [own run: `yml.py`]. A server can still have another value, and that is why the yellow line names the file.
- **The program never fetches** (`README.md:70`). So it says "develop", and with it the date of its last commit here. The day of the fetch is not used: git keeps `FETCH_HEAD` for each worktree ("all pseudo refs are per-worktree", `git help worktree`, "REFS", git 2.54), and with AIs that work in worktrees the file in the main folder can be old or missing.
- **The date is no proof of freshness**, only of age. Of folders with 10 to 80 files 17 or 18 % had a commit within 30 days and 30 to 60 % within 90, in three projects [own run: `scratchpad/wksince/folder.py`; commits with more than 100 files left out].

**When git is asked.** Only when a branch of that project has moved (`moved_at`, `pkg/git/made.blood`), another commit is checked out, a stash came or went, a file with a proof was written, or the page names something else. Never with every look, which comes each 20 seconds (`app/window.blood:294`). All values and places of one project go into one `git cat-file --batch`. The words of a proof are read only on a click. In a worker.

**Reading the wiki.** With every look, also when the Wiki is not on the screen; today it is read only when it is (`pkg/wiki/wiki.blood:241`). Only files with another time or length, as `files.changed` does it (`pkg/files/changed.blood:15`); that function has to learn folders below the first.

**The head is kept out of the editor.** `Task.of` takes it off and `Task.raw` puts it back (`pkg/tasks/task.blood:56` and `:74`). Otherwise the first letter typed at the top would stand before `---`: a page opens with the caret at 0 (`pkg/wiki/wiki.blood:163`).

**Nothing is lost.** When you type while somebody writes the same file, their version is kept beside it, as built (`pkg/files/files.blood:9`). Later, lines that do not touch each other are joined with `blood/diff/merge3.blood`; on the same line yours stays and the other goes to `Wiki/Deleted`. The text you had seen goes to `Wiki/Deleted` when you leave a page that others changed.

**Where the code goes**
- A new package `diagram`, without rights: reads steps, lays them out, turns Blood's `Scene` into strokes and words, compares two diagrams. Wiki and chat both need it, and areas must not use each other (`app/borders_tests.blood:8`). `editor` draws it, so it gets a row of its own between `editor` and `look`.
- **Titles.** `link_at` gives words and address and drops the title, and the reader ends the link right behind the address (`pkg/markdown/links.blood:16`, `marks.blood:73`). So a link with a title would show its title as raw signs today. `link_at` learns the title and the true end, `Marks` keeps it beside the address, and `Msg.Link` and `Out.Link` carry it (`pkg/editor/editor.blood:36` and `:52`). Because the editor is one, such a link works on every page and in the chat.
- **The view over the page** belongs to `app`: it shows a file or a picture, and may use the rows of code that Changes draws (`pkg/changes/code.blood:17`), which `wiki` may not (`app/borders_tests.blood:21`).
- **Measuring letters.** Blood's layout wants a measure that changes nothing (`blood/mermaid/types.blood:427`), and the page can measure only through its view, which it changes (`blood/ui/view.blood:376`). So: first learn the width of each letter in the labels with the `Ruler` that exists (`pkg/editor/sheet.blood:38`), then give the layout that finished table. `Ruler` moves down to `look`.
- **Lay out once.** Blood keeps nothing: "each `layout` call lays out the whole diagram", and our page is broken anew for every picture on the screen (`pkg/editor/sheet.blood:2`). So the finished drawing is kept by its text, width and theme, like a picture in `editor.Album`.
- At most 256 strokes in one canvas (`blood/mermaid/README.md`): a large drawing is cut into several.
- `pkg/wiki`: head, decisions, the comparing of words and values, the difference. `pkg/git`: the questions above, as a new `repo.Job`. `pkg/chat`: "Login changed" and "Login: picture". `app` hands them on.
- Each piece with a test beside it that fails when its rule is broken.

## 7. What the AI is asked

**Built on 2026-12-26.** The words themselves stand in `app/assistant.blood` and nowhere else, so that there is one truth: `ABOUT_FILES` (the form of a page and of a board, for every AI), `ABOUT_LEAD` ("The wiki", four rules for the main AI) and `ABOUT_CHECKER` (the second AI). Here is what each is for. Which words were tried: [trials/wiki-rules](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-rules/README.md).

```mermaid
sequenceDiagram
  participant P as You
  participant L as Main AI
  participant H as Helper
  participant C as Checker
  P->>L: an order
  L->>L: reads "Decided" on the pages of these folders
  L->>H: the order, and the decisions word for word
  H-->>L: done, on a branch
  L->>C: the change, the wish and the pages
  C-->>L: what broke a decision, what is not true any more, what was wrong before
  L->>L: corrects the pages
  L-->>P: first the broken decision, then the answer
```

Few rules on purpose. "even the best frontier models only achieve 68% accuracy at the max density of 500 instructions" with a "bias towards earlier instructions" (arxiv.org/abs/2507.11538, "How Many Instructions Can LLMs Follow at Once?"). We are far below 500, so this only shows the direction. Another rule comes only when a trial shows a miss it would have caught.

| The main AI | Why |
|---|---|
| reads "Decided" before it hands out work, gives the decisions on, and asks for a test that fails when one is broken | a helper knows nothing of the chat; a test holds a decision also when no AI looks |
| writes a decision at once: the date, the decision, the person's own words. Never changes an entry; one that is replaced is moved in below the new one | "If a decision is reversed, we will keep the old one around" (section 1) |
| never asks for a reason | 13 of 20 decisions had none (trial, part A) |
| gives `checker` the change **together with the pages**, and corrects them before it answers, also on a branch | 0 of 26 sentences false after 20 changes, 5 of 25 without it (part B) |
| begins its answer with a broken decision. What was wrong on a page before is corrected, and not told as a fault of the work | all three side remarks of part C were of the second kind; mixed together they would look like broken decisions |
| never says that all decisions are kept | nobody can know it |

| The checker | Why |
|---|---|
| a fourth question: what on these pages does the code not agree with, each with file and line, and the commit it read | the main AI needs the commit for `about`, and has no git of its own |
| says whether **this change** made it false or whether it was wrong before | as above |
| a page without a change: first from the code what happens there, then the page | so that the page does not lead the reader [guess] |

**What went out of the first text:** "Look first for the title of each link in its file" (17 of 17 found with and without, part E). In `lead.md` the rule "What the next person would have to find out again belongs into the wiki", for it asks for a retelling of code, and "look into `Wiki` before you start", which rule 1 says better.

**The form of a page** is shown by one example and not described. A test reads that example with the program's own readers, so it cannot say something that the program does not understand (`app/assistant_tests.blood`). In place of the Mermaid of the first text stand boards, and in place of titles on linked words the footnotes of `wiki-proofs.md`. "At most three sentences with a proof" is a [choice].

**From which branch the code is read (#301, step 3).** The folder of a project can have a release checked out, and the pages speak about the main line. So every AI is told to read the code for a page with `git show origin/develop:<file>`, the checker never to use `read` or `grep` for a page, and the main AI to send a helper to the branch of a release when it is asked about one. What holds for one release only gets no `key = value`. Tried with and without these rules: [trials/wiki-releases/ai-rules](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-releases/ai-rules/README.md).

**Told since then too:** a place behind `#` in a link, a board in a box (instead of more than twelve boxes), and what makes a line of a board unreadable.

**Folders that are there already.** With every start the program compares each of the three files with the sum of what it wrote there last (`chat.json`, `pkg/opencode/setup.blood`). Is it the same, the new text takes its place. Did the person change it, it stays as it is, with the old rules or none about the wiki.

The program cannot see whether a sentence was checked before its title was renewed. So words that are found never mean "checked", and nothing on the screen says so.

**Not shown yet:** that an AI keeps these rules by itself. In the trial a script called the checker each time. It is counted in use (section 9).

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
- Blood's `mermaid` on Windows: **done on 2026-12-25** (`docs/design/trials/wiki-diagram`). It builds and draws. Six boxes are read and placed in 12 to 22 microseconds, the middle of 21 runs. Not tried: 100 % beside 150 %, memory, a real window with a real mouse. Sixty boxes went far beyond the window, which fits the limit of twelve.
- The trial's words for flowcharts have to be painted after the filled shapes, dashes need `CAP_DASH`, and a removed step vanishes at once instead of fading.
- `md`, `syntax`: only if step 1 uses them. Our own cutting of a line (`pkg/markdown/marks.blood:40`) already does bold, code and links with their places, so tables, quotes and italics are first added there.

**1. First version, useful alone, without any AI: pages that are drawn.** Tables, quotes, italics, struck words. Titles of links are read and stay folded (section 5). Steps, then flowcharts. The light. Text below the picture. Broken text. Every page that is there today looks better on the same day, and so do Today and Tasks.

**2. The page moves with the work.** The texts of section 7, the head, the line under the title, "Login changed", the difference with "Put back", `<-`, the first page, "Check this page".

**3. Facts and explaining.** The view over the page, first with the code of a linked sentence, then with "Login: picture" from the chat. The decided value from the main line, and its yellow line. Colours for Java and YAML. Joining lines of two writers.

What the extra round adds: titles and folding (step 1), one question to git, the comparing, the view with a file (step 3). About 230 lines and as many of tests [guess; for comparison, one set of questions to git is `pkg/git/since.blood` with 129 lines and 143 of tests]. The size is said again after the first question to git is built.

Tests that must fail when it is broken: a title with `\"` and with `)` in it; words over two lines; words that stand twice; an indented entry with an old value gives no yellow line; a page ahead of `develop` gives none; a file with `{{` gives none; `= 12` changed to `= 8` gives "Login changed"; a renewed quote above "Decided" gives none; the caret in the words of a link does not unfold it.

**4. Later, each only after its own trial or need:**
- **Not needed any more since #301**, because the words themselves are looked for in `develop`: **A squash that landed.** When the files of the commit are the same in the main line, it is there, whatever git says about the commit. In merges of 2026, where the answer is known, the changed files were the same right after the merge in 178 of 195 (ThingsBoard), 92 of 136 (DSpace) and 111 of 215 (DSpace Angular) [own run: `landed.py`]. So it helps in half to nine of ten cases. Only if the person's projects squash. Until then a squashed branch that was not deleted keeps its page "not in develop yet", and its values are not compared.
- **A row in "Waiting for you" for a decided value that was lost.** See section 10.
- **Boxes of a flowchart changed by a click, and flowcharts that glide.** Section 4. After its own trial.
- **Pages of commands** for work across repositories ("start both with test data"): the trial passed on 2026-12-28, 4 commands with the page and 10 without until it ran, and one point in `AGENTS.md` allows them (#510). See `wiki-rest.md`, section 6.

## 9. The test that would prove the idea wrong

**Done on 2026-12-26, parts A, B, C and E: the idea holds.** Numbers, limits and what it does not show: [trials/wiki-rules](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-rules/README.md). Three things change in section 7: the two sentences about titles in `checker.md` go; `checker` says whether this change made a sentence false or whether it was wrong before; a decision without a reason is written without one, and nobody is asked for it. Part D waits for the boards.

**The first day, without the program, five parts.** All limits are choices.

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

*E. Do the quotes help the AI?* Take 20 sentences that are known to have become false (`wiki/own/q1first/known.txt` has them, with their commits) and 20 that stayed true (`claims.txt`, those whose words are still there and that somebody has read again). At the commit before, an AI that knows nothing of the later change writes the title for each. Then `checker` reads the 40 sentences at the later commit, once with titles and once without.
- Fewer than three more of the 20 found with titles: the sentence about titles in `checker.md` goes. The link that opens the code stays.
- More than two of the 20 true ones called false because their words were gone: the same.

This replaces the test that the round had planned, ten pages over a year. It could not have decided anything: at 3 of 55 a year (section 3), 30 proofs give one or two cases.

**After two weeks with the program**, count:

| Count | When it is bad | Then |
|---|---|---|
| pages you opened by yourself, not from the chat | fewer than three | Wiki goes out of the menu. Pages stay, reached from the chat and Search |
| "Login changed": how many were clicked | fewer than one in four | the line goes, the tree shows it |
| of the four rules, how often each was kept in ten orders | one kept fewer than seven times | it is rewritten or goes |
| linked sentences you clicked | fewer than three | the AI links only decisions. The three other links on a page go |
| "session.hours is 8, not 12" | never seen, or wrong once | never: the row of step 4 is dropped for good. Wrong: the comparison goes |
| the line under the title says "not in develop yet" though it is | two | the squash check of step 4 |

**The weakest point** is part A together with the first count. The person "barely looks" (foundation.md) and does not visit places out of duty. So everything the Wiki has to say comes to the chat first, and the page is where a click leads.

## 10. What the first two readers found, and what became of it

23 points, some of them the same.

**Taken, nearly all by taking something away**

| Fault | Now |
|---|---|
| Nothing starts the step after the merge | gone. The page is corrected with the work. Their own repair is refused, see section 3 |
| "3 commits since" says nothing about the page | out of the title, behind the click |
| "Main line" is only as fresh as the last fetch | "develop", with the date of its last commit here |
| Much machinery for values that rarely change (about 3 % of 801 keys in two years [reader]) | one comparison, no states. Gone: "not yet", "had it and lost it", following moved keys, one tie for each chart, the row in the menu |
| Links by words break when code is tidied up (10 % after two years [reader]) | gone as a tie that speaks by itself. A decision without a setting is watched by its test. The words came back only as something to open (section 6) |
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

**What this design itself cannot do**, and says so: it does not mark a sentence that became false through a colleague's change until somebody clicks it, checks the page or works at that place. A mark that is right most of the time was not found in 13 rounds, and "Marks that are wrong or too many are ignored after a week" (wiki/context.md).

## 11. Left out on purpose

| | Why |
|---|---|
| wikis made for whole projects by themselves | overviews did not help the AI (section 1), and the person does not read them |
| marks on single sentences, review dates | wrong or too many (section 3); a date asks the person to tidy up |
| marks for releases on the page, rows for quoted code | 9 of 141 differed, none was a contrary rule (section 3). A decided value has its rows after a click since #301 |
| looking inside one method only, following renamed files, fuzzy search, search in other files | longer words do it, or the checker does |
| pictures that play by themselves | section 4 |
| places set by hand | section 4 |
| typing in the cells of a drawn table | the text is one click away; a second editor inside the editor |
| state, class, ER and other diagrams | 17 of 161 in the count, 11 of them states. States come next if they are missed |
| the last run of a command, names of tests on pages | Changes and the chat show what ran |
| a dot or a number in the tree | one more thing that asks to be looked at |
| fetching | "It never fetches" (`README.md:70`) |

### What the wiki of before could do, and this one cannot

Nothing was lost. Looked at on 2026-12-27:

| Before | How it was compared | Not there any more |
|---|---|---|
| the wiki before this design (commit d0e4c9c, 2026-12-25) | its tests, messages, keys and words on the screen, against `main` | of 160 tests of the wiki, the writing and the window 158 are there under the same name; the other two are about themes. Every message and key is there. One sentence is another one: an empty wiki says what to do, and not only that there is none |
| the first program, refused on 2026-12-24 (tag `archive/rust-app-2026-12-24`) | its file `wiki.rs` was read | nothing: a tree by title, a new page, a new page below another, links in both directions |

Its drawing had two things that are done in another way now. "Not true any more since 14:20" above a paragraph is a number of another colour, or a yellow line below a decided value: the program says what it found, and not what is true. "Show on the map" and "Changes to this part" below each paragraph stand in the small window.

## 12. What changes elsewhere

- **Today and Tasks:** tables, quotes, italics and diagrams are drawn there too. The address of a link stays folded there too, and a link with a title opens its code.
- **Chat:** two kinds of line, "Login changed" and "Login: picture". `About` holds a line number today (`pkg/chat/chat.blood:30`) and has to hold a place too.
- **Map and Changes:** nothing is asked of them. Links to them exist (`app/links.blood`).
- **Links:** an address with a box, `Wiki/login.md#Cards`, opens nothing today, because it has to end with `.md` (`app/links.blood:12`). It has to learn the part behind `#`. A link with a title into `Map/` opens the view over the page and not the Map (`app/links.blood:13`).
- **`docs/STRUCTURE.md` and `app/borders_tests.blood`:** one row more, for `diagram`.

## 13. What the extra round changed

**Changed, and why**

| | |
|---|---|
| A sentence can name the code that proves it: in the title of its link, in plain Markdown | the person's wish of 2026-12-25 (wiki/extra.md). Quiet until it is clicked |
| `session.hours = 12` moved from the visible words into the title | the sentence reads like a sentence |
| So a changed title under "Decided" counts as a change of the page | both readers: else the one alarm could be switched off without a trace |
| Replaced entries are never compared | both readers: else they are yellow for ever |
| Nothing is yellow while the page is ahead of `develop`, and the AI writes the value with the work | a reader: else yellow would mostly mean "not built yet" |
| The yellow line names file and key | a reader: "8, not 12" alone says too little |
| "last commit 17 December" in place of "as fetched on" | a reader: git keeps the day of a fetch for each worktree |
| The address of a link stays folded while its words are written on | both readers: the line would grow sixfold and jump |

**Taken out of the round's own proposal, because the readers were right**

- *`#deleteLoan`, a member to look in.* It would have needed a reader for Java and one for TypeScript. Longer words do the same.
- *The code opens between the lines of the page.* A row of the page can hold words or a picture and nothing else (`pkg/editor/sheet.blood:10`). The view over the page exists in this design anyway.
- *The grey row behind the line under the title, and "now:".* Section 3.
- *A form by the ending of the file alone.* Templates of Helm end in `.yaml` too.
- *A double click that selects the drawn words.* Section 4.
- *The test over a year.* Section 9, part E.

**Refused, or only half taken**

- *Compare titles above "Decided" as well.* Every tidied line of code would give a "Login changed" for a sentence that is the same. No alarm hangs on these titles, so nothing can be switched off.
- *Leave "Open on the Map" out altogether.* It stays when the words were found, because the Map shows who uses the file.
- *Marks on sentences, rows of releases for quoted code.* Section 3.
- *Gliding, walking through and changing a step by a click* were refused by the round, and taken in afterwards: the person asked for them, and a trial shows them. Section 4.

**What stays unproven:** that the AI quotes words that stand once and says enough with them; that quotes help it to check (part E); that Blood's `yaml` reads the person's files as expected; all sizes in lines; how often a decision is for one release only.
