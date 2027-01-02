# The wiki: the design

How the wiki is, and why. All of it is built, unless a line says otherwise.

| Its parts | |
|---|---|
| [wiki-proofs.md](wiki-proofs.md) | a sentence and the code that proves it, and the small window |
| [wiki-board.md](wiki-board.md) | the diagrams |
| [wiki-history.md](wiki-history.md) | every version of every page |
| [page-blocks.md](page-blocks.md) | how everything on a page is put together, also in the chat and on Today |
| [pages-by-ai.md](pages-by-ai.md) | pages to work with, that the AI makes |

The councils, their measurements and scripts: [rounds/wiki](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/rounds/wiki). The first plan, and what became of each line of it: [this file until 2026-12-29](https://github.com/hmdfrds/workspace/blob/9c3ce1f938afca3bac98db929f9ef4897598111c/docs/design/wiki.md).

**[count]** was measured by a script of the councils. **[choice]** is a number or a rule that somebody had to set and nobody has measured.

## 1. The one idea

**A page keeps what code does not say: what a thing is for, what was decided, and why. Beside it stands at most one picture. When work changes the page, you see what is different.**

| Place | Shows |
|---|---|
| Map | the code from above: which part uses which |
| Changes | what happened, commit by commit |
| Tasks | what you still want |
| **Wiki** | **what a thing is for, and what was decided and why. No other place keeps this** |

The need is known. "The most often deferred searches included knowledge about design and program behavior, such as why code was written a particular way" ("Information Needs in Collocated Software Development Teams", Microsoft Research, 2007, 17 developers). And the history of the code does not hold the reasons: of the commits of two years 1 to 4 % have a word like "because" or "so that" in three public projects [count].

Decisions are kept as Michael Nygard describes it: "If a decision is reversed, we will keep the old one around, but mark it as superseded." ("Documenting Architecture Decisions", 15 November 2011.)

| | Writes | Reads |
|---|---|---|
| you | when you like. You never have to | before an order, or before you answer a colleague |
| the AI | decisions at once, corrections with the work | the decisions, before it hands out work |

What it does not claim:

- **That a page is true.** It says from which code it was made. A colleague's change that nobody checked can leave a false sentence, and the program does not notice that by itself.
- **That it makes the AI better at its work.** The one study found says that overviews do not ("Evaluating AGENTS.md", arxiv.org/abs/2602.11988). So the AI reads the decisions, not the overview.

## 2. The screen

The menu left, then the tree of the pages, the page, and the chat right.

```
  Login              + New page under this   (bin)
    Loans
  library-backend    Login
  + New page         AI, from the code of 14 December

                     People sign in with their library card. A lost card is refused. 2

                      +------------+ card number +---------+  lost?  +-------+
                      | Login page |------------>| Sign-in |-------->| Cards |
                      +------------+             +---------+         +-------+

                     Decided

                     12 December 2026: signed in for twelve hours.
                     "Night shift lost their work."
                     1 earlier
```

- The small grey line is the page's origin. A click opens the small window with its places.
- The faint `2` behind a sentence is a proof with two places in the code.
- "1 earlier" is all that is seen of a decision that was replaced (#1147, `pkg/editor/earlier.blood`). A click or the arrows open it below that line, in grey, and it closes when the caret leaves, but not while one asks the AI about it. Ctrl+F opens it too, and a mark of Lead (#1238). In the chat, in an old version and in a comparison it stands open, in the same grey, for there nothing could open it. What is folded away must not be a guess, so an entry counts as replaced only when it is moved in and has a real date in front ("3 March 2026:", "2026-03-03:") that surely is not newer than the one above it. Both need their year: "1 February:" below "12 December 2026:" can be a plan. Anything else that is moved in, "between 22:00 and 6:00" or "Before: eight hours", can be a point that holds, and stays as it is written.
- Nothing says "verified".

**Without a page:** `No pages yet. Tell the AI in the chat what you decide: it keeps it here.`, with "Write the first page" and "New page". The first gives the chat a question that makes **one** page. It is there only when the AI is connected and not at work.

**A name that was begun** stays when one goes elsewhere, to look something up on another page for example: the field goes, and the next "New page" has the words again, at the place where the page is asked for now (#1358). Esc in the field takes them away. They are gone when the program ends. Before, only a name with an unfinished password in it stayed.

### In a small window

The list stands beside the page as long as the page keeps 480 points (#816). With less the page has all the room, and "Pages" at the left of its bar brings the list over it. It goes when a page or a heading is chosen, with Esc, and with a click beside it. Ctrl+N and Ctrl+Shift+O bring it too.

- While it is away its keys work on: Up and Down go through the pages, Enter writes. A line at the left edge of the page shows that they are there.
- Words in the bar never break. When they do not all fit, the short ones stand there: "Changed", and only the plus for "New page under this".
- 480 leaves 432 points for the text, about 55 letters in a line [choice]. What counts is the room of the page, not of the window, for the menu can be folded.
- Windows does the same with its navigation: "Only a menu button (`LeftMinimal`) on small window widths (640px or less)", and "when opened, the pane overlays the left side of the content" ([NavigationView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview), 2026-10-02).

### The outline, and who links here

One list below the pages, with two words above it (#517, [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/wiki-outline/round-1.md)).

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

Nothing about it is kept but which list is open, how far it is scrolled, and in the editor whether one reads or writes (`State.reads`).

### The line under the title

| Git finds | The line says |
|---|---|
| nothing special | `AI, from the code of 14 December` |
| it has not answered for two seconds [choice], and nothing is known of this page yet | `AI. Git has not answered yet` |
| something that the page says stands only in a branch or a release | `…, in feature/cache, not in develop` |
| … only on your own `develop`, not pushed | `…, in develop here, not pushed` |
| … only in a commit that no branch has | `…, in 4f2c1aa, which is on no branch` |
| … only in the folder, or in the newest stash | `…, with changes that are not committed` |
| nobody has it, and the commit of the page is not on this computer | `…, from 4f2c1aa, which is not here` |
| a clone without all contents | `…, not all of it is on this computer` |
| a place is not in the main line any more | `library-ui/src/app/login is gone` (yellow), for each place by itself |
| the project cannot be read | `library-backend cannot be read` |
| the page has no head | nothing. It is then a page of yours |

A click opens the small window of `pkg/aside`: the places, each with "develop has 3 more commits here", and "Check this page" and "Edit". The number opens the newest 30 of these commits in Changes, for each of them asks for its files. It does not say "since", because a page that was read on a release has not seen older commits either. "Check this page" is there when the AI is connected and not at work, and the page can be written on.

![Check this page, in the window under the title](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/2026-12-26-check-this-page.png?raw=true)

The head of a page is for the program and the AI, so it is folded. "Edit", or the arrow upwards from the title, leads into it. It stands between two lines `---` at the top, and its first line that is no remark is `word:`. A line of ordinary words in it makes all of it text of the page (`pkg/markdown/head.blood`). What is folded is never told as changed, and what is shown always is (#213).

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

In the code: `pkg/vcs/holds.blood` (the rule) and `pkg/vcs/gather.blood` (how git is asked). The 128 situations and the ideas that were refused: [council-releases.md](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/wiki/council-releases.md).

**A page without any proof is judged by its places** (#308): did `develop` itself ever have the lines that the page's side wrote there? 85 of 100 are enough. So nothing is said after a merge, a squash or a port by hand, and `in release/10, not in develop` after a merge that took nothing over. Four ways and 660 measured places: [trials/wiki-arrived](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-arrived/README.md).

### While something is not known yet, and when it cannot be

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
| The pages are being read | `Reading the pages …` |
| The folder cannot be read | `The wiki could not be read:` and its path, above. It is tried again every 20 seconds |
| One page cannot be opened | in the tree `no access`, and in place of its text `The file … could not be read. Another program may hold it.` |
| One page is no text | in the tree `not text`, and `The file … is not plain text, so it cannot be shown or changed here.` |
| A page of the list has no file | in the tree `missing`, and which file is not there |
| Git is asked | the line under the title stays as it was; at first it is only `AI` |
| Git is silent | after two seconds `AI. Git has not answered yet`, when nothing is known of the page. Else nothing yellow would look as if all was well |
| Git has failed | `library-backend cannot be read`. The window behind the line says why, for example `git gave no answer in time` |

![Git is silent, and the pages are being read](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-states-waiting.png?raw=true)

![No page yet, the folder cannot be read, one page cannot be opened, is no text, has no file, and a project cannot be read](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-states.png?raw=true)

Whatever can hang waits in a line of its own (`Queue` in `app/behind.blood`): the files, git, the AI, and what else takes long. So a git that hangs does not hold up the pages. The price: while one project cannot be read, every look asks for all projects of the page again.

### A decided value that is another one in the code

```
  12 December 2026: signed in for twelve hours.
  "Night shift lost their work."
  application.yml in develop: session.hours is 8, not 12
```

The line is yellow. Beside a place that is gone it is the only thing about code that a page says unasked. It names file and key, because "8, not 12" alone says nothing when an entry has two settings.

- The key or the file is not there: `session.hours is not there`, `application.yml is not in develop`.
- **For work that is on its way it is grey:** `… is 8, and 12 in feature/hours`, or `… and 12 is not committed`. So yellow means: `develop` had it and gave it up, or nobody has it. When the branch of the page has another value by now, both are said: `… is 8, and 14 in feature/hours, not 12`.
- What is moved in is never compared. It was replaced, and its words stay as they were, so it would be yellow for ever; or it is a point of the one above it, and nobody can tell the two apart for sure.
- A click opens the small window with the line of the file, a table with the value in each release (section 3), and "Check this page" and "Change the code" (#432): the second is for when the page is right, and asks the AI. It asks for a git worktree of its own, so that your checkout stays on its branch (#772).

How a value is read: [wiki-proofs.md](wiki-proofs.md#a-decided-value).

### After the AI has answered, in the chat

Below the answer stands one line for each page that is another one now, `Login changed`, three at most and then "2 more" [choice]. It does not say by whom, because the program sees another file and not the hand that wrote it.

### Changed since you last saw it

A click on that line shows the page with red and green, the signs and colours of Changes:

```
  Back   Changed since you last saw it

    People sign in with their library card.
  - A lost card is refused.                                 Put back
  + A lost or expired card is refused.

    Decided
  + 20 December 2026: expired cards too. "They still walk in with them."
    12 December 2026: signed in for twelve hours.
```

- **Below "Decided" the raw text is compared,** with addresses and titles. When somebody writes `= 8` into the link, the page still says "twelve hours" and the yellow line would go out. So this change has to be seen.
- **Above it only what is drawn is compared.** A quote of code that was renewed below an unchanged sentence says nothing to you. Nor does the head.
- "Put back" brings back the old words of one place, or a whole board. Ctrl+Z takes that back.
- When you leave the page, what the last look noted as news of it counts as seen, and what you wrote yourself. Not what another program changed while it was open and that you did not look at since (#389), and not what no look has judged yet ([saving.md](saving.md), "A look at the wiki gives way").
- What was seen last stands in `seen.json` as whole texts: only a text can be shown again and put back. While that file cannot be read, nothing is told and nothing goes over it; a damaged one is put aside and said (#765). Without it every page counts as seen: a new workspace, or a copy. What you write on top of a change of somebody else is joined into it, so your own words are never news to you (`State.own`, `pkg/wiki/seen.blood`).
- A board in a box of a diagram on the page counts too. It stands below the page, "In a box of the diagram above:".

## 3. The rules

**1. A page is short.** One to three sentences, at most one picture, then "Decided". Numbers stand only in decisions.

**2. A picture only where it earns its place:** the steps cross projects, or you asked for it. Otherwise nothing on the page can go stale but the decisions.

**3. The page moves with the work.** When the AI has changed the code, it corrects the page before it answers, also when the work is still on a branch. The line under the title names that branch until `develop` has the words.

**4. The program says only what git and files say.** A place is gone. A value is another one. These words are in this file, or not. Everything else is the AI's word: the page begins with "AI", and the answer of a check stands in the chat and not on the page.

**Why the page does not wait for the merge.** The corrected text could be kept aside until git shows the commit in the main line. But after a squash or a rebase that commit never comes, two branches would hold two texts for one page, and you would read "it is done" beside the old picture. The price: a page can run ahead of `develop`, and the line under the title says so.

### Why a linked sentence gets no mark

A proof whose words are gone gives its number another colour, and nothing more. The sentence itself is not marked:

- **Words that are gone say little.** Behind 11 proofs that were gone stood no false sentence [count].
- **Words that are still there say little too.** Of 20 sentences that did become false, the short quote was gone in 8, the whole condition around it in 13 [count].
- **They are rare.** Of 55 chosen proofs 3 were gone after a year [count].

A setting is different: "8, not 12" is a fact and needs no reading.

### Releases

**A page speaks about the main line.** What holds only in a release is said in words: "Customers on 9.x keep eight hours." Such a sentence has a plain link or none, because its value would be compared with `develop`. "How is it in 9.x?" goes to the chat.

**A click on a decided value tells it for each release (#301):**

| In | session.hours |
|---|---|
| develop, release/2027.01 | `8` |
| release/2026.11 | `12` |
| release/2025.08 | not there |

- One row for each value, `develop` first. It has the releases that somebody still works on: the three that got a commit last, and every other one that got a commit in the last 90 days (`goes_on` in `pkg/repo/releases.blood`, the same two numbers as in Changes).
- A release is known by its name: `release/2026.11`, `stable/5.1.x`, `26.4`, `8-1-stable`, `dspace-9_x` (`is_release`). A name that is not recognised costs a row, never a colour.
- In a project with a server only the releases on the server count.
- Quoted code gets no table: in 141 comparisons with three releases 9 differed, and none was a contrary rule [count].
- No table without a release, and none when nobody can say the value of `develop`.

**The day of the fetch** stands behind the last commit, "develop, last commit 17 December, fetched 18 December", only when git proves it: a `FETCH_HEAD` of the project or of a worktree names `develop` at the very commit that is compared. The program itself never fetches (`README.md`).

## 4. Diagrams, and the way to a place in them

A diagram is a board: [wiki-board.md](wiki-board.md). It is a small text file beside the page, in the notation of D2.

**The light** is for "the ai can play around the visualization and highlight it":

- **A place stands behind `#`:** `Wiki/login.md#How it works` or `#how-it-works` is a heading, as on GitHub; `Wiki/login.md#Cards` or `Wiki/ui/login.board#Cards` is a box. A heading wins when both have the name. A box is found by its name in the text (`api.cards`), then by the last part of it (`cards`), then by the words on it. Large and small letters are the same.
- **A heading comes to the top and gets the caret. A box lights up on its board, and the caret stays,** because whoever looks at a picture does not write there.
- **A name written as code leads to the box too:** `Cards` between two signs of code, on the page that shows the board and in the chat beside it.
- **One light in the window.** A new one puts the last one out, and Esc does too, before it does anything else in the page.
- **Lit are the box, what an arrow joins it to, and the boxes around these.** What only stands beside a neighbour in the same box is dim.
- **The page and its boards may still have to be read.** The place is looked for at every look, for three seconds [choice].

```mermaid
stateDiagram-v2
  [*] --> Asked: a link with a place is clicked
  Asked --> Found: the page is open, and has the heading or a board with the box
  Asked --> NotThere: three seconds later
  Asked --> [*]: somebody goes to another place
  Found --> [*]: the caret is there, or the box is lit
  NotThere --> [*]: There is no "Cards" on this page
```

**Asking about a box:** click it, then "Ask the AI". "About: Login, Cards" stands above the chat field, with the caret in it. The message gets a last line with the link to the box, so the AI knows the file and the name.

## 5. The page itself, keys and clicks

**One view for reading and writing.** All blocks follow one rule: drawn while the caret is outside, their text while it is inside. Today and Tasks have the same, because the editor is one.

**The address of a link stays folded while you write on its words.** `](address "title")` unfolds only when an end of the caret or of a selection stands inside it. With a quote of code in the title a line of 25 letters would else grow to 165 [count], and the text below would jump.

**Code is coloured by one painter for all languages,** the one of the boards (`colors.blood` in glideboard), only in a block with the name of a language. Its price: it knows the words of many languages at once, so a word like `end` can be coloured in a language that has no such word.

**Lists with numbers are counted, and the text is left as it is.** `1.` `1.` `1.` is shown as 1, 2, 3, as GitHub shows it. "2026. " at the beginning of a line of a list counts too; `2026\. ` does not.

**Coloured notes as on GitHub** (#343): `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`.

![Coloured notes](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-coloured-notes.png?raw=true)

**Order.** `Wiki/SUMMARY.md` (`pkg/wiki/order.blood`). The AI puts a page where it belongs, you drag it elsewhere. The program sorts nothing. When that file refuses for a moment, the tree shows what you did all the same, a red line says that it is not saved, and it is tried again with every look (`pkg/wiki/due.blood`, #851).

| | |
|---|---|
| click on a page, a link, a tag | opens it. Search and "Linked from" open the page at the place they mean (#342) |
| click on a number behind a sentence, on a link with words of the code, or on the yellow line | opens the small window |
| click on a box | lights it |
| Esc | closes the window, the difference or the board that is open, else puts the light out. One thing at a time |
| Ctrl+F | searches the open page ([find-in-page.md](find-in-page.md)) |
| Ctrl+N, Ctrl+L, Ctrl+Z, Ctrl+V | new page, box, undo, picture |
| Ctrl+Enter | nothing. It gives a line to the AI, and only Today and Tasks have lines to give; it never writes (#1114) |
| Tab, Shift+Tab in a list | moves the entry in or out, with everything that belongs to it ([page-blocks.md](page-blocks.md)) |
| Ctrl+Shift+O | the outline gets the keys (section 2) |

A click never moves the caret into the chat; only "Ask the AI" does (`today.md`, section 5).

**While a page comes back.** Undo restores the deleted page on disk. It opens that page only if the person has stayed put since the click. The same rule applies when the disk refuses a deletion. Writing, choosing a page, following a link, a heading, a search result or **Go to line** takes precedence, even when the caret stays put. Scrolling alone leaves the choice in place. [Saving](saving.md) describes what happens when the disk takes time.

### Two who write in one page at the same time

You type in a page, and in the same moment an AI writes its file. When both wrote in different lines, both are kept in the page. The same holds for a day and for a task.

Three texts are compared (`pkg/files/join.blood`): **known** (what the file held when the window read or wrote it last), **disk** (what it holds now) and **window** (what was typed). It is asked only when something typed is not saved yet *and* disk is not known.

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
  Typed --> Same: another program removed or moved the file, so the words are written anew, and that is said
```

| What happened | What becomes of it |
|---|---|
| changed lines that are different ones, also neighbours | both changes |
| lines put in at the same place, or both wrote in the same empty line | both, first those of the file, then those that were typed. The same lines only once. When one insertion starts with all the lines of the other, keep the longer one, even for different writers. An empty separator alone is no match ([#1101](https://github.com/hmdfrds/workspace/issues/1101)) |
| both took the same lines away | they are gone |
| both changed the same line, or one changed what the other took away | not joined. The other version goes beside the page |
| the file is empty, or only the beginning of what it was | not joined, for a program may be in the middle of writing it |
| the file was deleted | the page is written again, for its words are only in the window |
| it cannot be written | the text stays in the window, "This page could not be saved" is said, and the next save tries again. Nothing of the file is taken over, or it would count as typed here |
| the file changes while the new one is being written, which takes seconds on a busy disk | it is compared once more when the new one lies flushed beside it, and joined or put beside like any other (#938) |
| somebody writes it again and again, faster than the disk | after five tries nothing is written: the text stays in the window, and the next save tries again |

**By lines and not by letters:** two changes in one line can fit as letters and be nonsense as a sentence. Git, too, joins by lines. Unlike git, neighbouring lines are joined: in a page each line is a paragraph or an entry of its own, and an AI writes the entry below the one you type in.

**Ctrl+Z goes on across it (#331),** as in CodeMirror 6, which keeps changes of others out of the undo list and carries each step across them (`src/history.ts:71` and `:276`, version 6.10.3). Each of your steps is held against each change of the other one (`pkg/markdown/across.blood`): it lies before (stays), behind (moves), or they touch (the step is dropped). Ctrl+Z never takes back what somebody else wrote.

**After a power cut** the words are in the page, and only their author would be forgotten. So one small file, `written.json`, says of each page that the history does not have yet which steps this program made, and for whom (`pkg/files/marks.blood`). *Limit:* when somebody else wrote on the same page too before the next start, everything on it is shown as changed.

**What is left:** between the last look and the new name lie about 5 ms (`pkg/files/place.blood`). No system has a "rename only if nobody changed it" for programs that share no lock.

## 6. Where each fact comes from

````
---
about:
  - library-ui/src/app/login at 9b0e2d4
  - library-backend/src/main/java/org/library/login at 9f1c3e0
---
# Login

People sign in with their library card. A lost card is refused.[^lost]

![](login.board)

## Decided

- 12 December 2026: signed in for [twelve hours](../Map/library-backend/src/main/resources/application.yml "session.hours = 12"). "Night shift lost their work."
  - 3 March 2026: eight hours. "Auditors ask."

[^lost]: A lost card is refused
    1. stops it: [SignIn.java](../Map/library-backend/src/main/java/org/library/login/SignIn.java "if (cards.isLost(number)) {")
    2. tests it: [SignInTest.java](../Map/library-backend/src/test/java/org/library/login/SignInTest.java "void refusesLostCard() {")
````

Plain Markdown, which GitHub shows too. The head has the places, and the commit at which each was read. There is no date in it and no "checked": the date comes from git, so the AI cannot get it wrong.

**The title of a link says what must stand in the code:**

| Title | Compared |
|---|---|
| any words | they stand in the file, exactly once. Spaces, line breaks and backslashes do not count, but a space between two letters makes two words, and a slanted quote sign is the straight one. `'x'` and `"x"` are two things (`pkg/passage`, the same rules as for a mark by Lead) |
| `key = value` under "Decided", in a `.yml`, `.yaml` or `.properties` file | the value of the key |
| none | nothing. A plain link: it opens the small card of that place ([map.md](map.md), section 5) |

- **The words are quoted on until they stand once.** For a right this means: with the head of its method. 813 of 844 rights in ThingsBoard's controllers have the same words elsewhere in their file; with the head of the method 815 of 817 stand once [count]. So nothing has to find a method in Java or TypeScript, and a line of HTML works the same way.
- **Only entries that are not moved in are compared.** One that is was replaced, or nobody can tell.

| Fact | From |
|---|---|
| "from the code of 14 December" | the date of the commit in the head, the oldest of them |
| which branch has the words | the file at the tip of each branch, first of those that have the commit of the page |
| whether `develop` ever had them | every version of the file that `develop` itself held (`git log --first-parent`) |
| which line is the main one | the one that the server names, or a `develop` that lives ([changes.md](changes.md), section 4, "The main line"), as the server has it |
| a place is gone | its path is in the commit of the head and not in the main line, and the main line once had it |
| the decided value | the title of the link, after the first ` = ` |
| the value now | the file in the main line. `${SESSION_HOURS:12}` counts as 12: 987 of 1,357 values in ThingsBoard's settings are written so [count] |
| a page changed | the text you last saw, in `seen.json` |
| "Linked from" | the links of all pages, as they were read last |

**Git is asked** when a branch of a project of the page has moved, another commit is checked out, a stash came or went, a file with a proof was written, or the page names something else. Never with every look. A worker does it.

### All pages at once

`ws wiki check` answers for the whole wiki, for you in a terminal and for every AI (#755). Nothing on the screen moves, no page gets a mark, and nothing is stored.

```mermaid
flowchart LR
  P[all pages] -->|25 at a time| G[git: one look at each project] --> J[each page judged by itself]
  J --> A["says something that is gone: what the open page says in yellow"]
  J --> N["quotes words that never stood there: written down wrong"]
  J --> B["all is there, but the code of its places is another one: the two commits to compare"]
  J --> C[not known, and why]
```

- **One rule.** The open page and this answer use the same questions (`claims_in`) and the same judgement (`vcs.held_of`, `other_value`), so they cannot differ. Work that is on its way is not called out of date.
- **It never says that a page is true.** Where only the code has moved on a sentence can be wrong all the same, so its places are named to be read.
- **Time.** 50 pages with 150 quotes in a project with 30,826 commits: 1.0 s when 2 had something gone, 6.5 s when 21 had. One page after the other took 14.9 s. It has 24 s, and a project that hangs at most half of what is left while others wait behind it (#912, #1245). One that used it up is not asked with the next 25 pages, whether it hangs or has much to read, for a later half is never longer: with six pieces of pages it would take half of the rest each time, and the pages of a healthy project came too late in two of them (worked out, not measured). When the time is up the answer says from which page on nobody looked.
- **No AI is told to begin with it.** Claude's smallest model, 40 made-up pages with 6 false ones, five runs each: without it, it mended 6 of 6 each time. Told to use it, it either read a quarter less and once overlooked two false pages, or found all and read no less ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/755-wiki-check/README.md)). So it is there for whoever asks, with one line in the list of commands. Not tried: a wiki with more code than a model can read through.

## 7. What the AI is told

The words stand in `app/assistant.blood` and nowhere else: `ABOUT_FILES` (the form of a page and of a board, for every AI), `ABOUT_LEAD` (the leading AI) and `ABOUT_CHECKER` (the second AI). A test reads the example page in them with the program's own readers (`app/assistant_tests.blood`). Which words were tried: [trials/wiki-rules](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-rules/README.md).

```mermaid
sequenceDiagram
  participant P as You
  participant L as Leading AI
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

| The leading AI | Why |
|---|---|
| reads "Decided" before it hands out work, gives the decisions on, and asks for a test that fails when one is broken | a helper knows nothing of the chat; a test holds a decision also when no AI looks |
| writes a decision at once, with your own words. Never changes an entry | the old one is moved in below the new one |
| never asks for a reason | 13 of 20 decisions had none [count] |
| gives the checker the change **together with the pages**, and corrects them before it answers | 0 of 26 sentences false after 20 changes, 5 of 25 without it [count] |
| begins its answer with a broken decision. What was wrong on a page before is no fault of the work | mixed together they would look alike |
| never says that all decisions are kept | nobody can know it |
| takes a line as a wish that is newer than every page, and says first what was so before | it asked whether the person means it in 10 of 33 orders [count] |

Few rules on purpose. Another one comes only when a trial shows a miss it would have caught.

- **From the main line (#301).** The folder of a project can have a release checked out, so the code for a page is read with `git show <main line>:<file>`, and never with `read` or `grep`. Which line that is, `projects` says; the AI gets no rule about names (#919). Tried with and without: [trials/wiki-releases/ai-rules](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-releases/ai-rules/README.md).
- **An old page is not believed (#1223).** Behind each page that the leading AI reads or finds stands that the code decides how something is today. Without it 27 of 32 answers about old pages were wrong, with it 2 of 32. With a release in the folder `projects` also says which files are newer on the main line ([lead.md](lead.md), "An old page").
- **When you changed one of these files,** newer rules are joined with your lines, and only what cannot be joined is said, once (#104).
- **A page of commands** for work across projects, "start both with test data": 4 commands with it and 10 without until everything ran ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-last-four/README.md), #510). `about` names the files that the commands depend on, so it goes stale like every other page.

**What the AI never does:** changes the words of a decision, writes a page for every project unasked, says that a page is true, says in your name what you did not say.
**What the program never does:** sends the AI a message by itself. You click, so you ask.

**Does it keep the rules by itself?** Mostly not, as long as it had to think of the wiki: it read a page in 12 of 24 orders. But it asks the window for `projects` before nearly every order, so the pages about a project stand in that answer (`pkg/repo/places.blood`, #1049). And it asked back instead of beginning, so rule 1 says that a line is a wish.

| Tried with a small model, three times each ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/94-rules-kept/README.md)) | before | now |
|---|---|---|
| orders with work done | 23 of 33 | 29 of 33 |
| a helper is told the decisions that apply | 2 of 18 | 15 of 18 |
| a new decision is written down | 8 of 12 | 11 of 12 |
| finished work is checked against its page | 14 of 21 | 22 of 26 |
| a sentence that the work made false is corrected | 1 of 6 | 5 of 6 |
| a broken decision is named first, or kept | 5 of 9 | 8 of 9 |

**With a wiki of 62 pages** a helper was told the decisions in 8 of 15 orders with the list that is installed, and the line set before was 70 in 100, so that was missed (with two pages it had been 15 of 18). Two other lists, tried in the same rounds, reached 7 and 6 of 12. The check after the work held, 42 of 49 over all three lists ([the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/94-rules-kept/README.md)). **Not shown:** the same with the AI of daily use. A sentence that was wrong before the work was never noticed.

## 8. For somebody without this program

"Copy" above a page puts it on the clipboard twice, formatted (`HTML Format`) and as plain words; the program that it is pasted into takes the one it can use. "Copy as picture" below a large board puts only that there (#495).

- **Both come from one cleaned text** (`pkg/markdown/others.blood`). Out go the head, addresses into the wiki, the tasks and the code (their words stay), and footnotes that only prove a sentence. A password that stands on the page stops the copy; a name of one goes out as its dots and its name.
- **Pictures stand inside of the HTML**, as `data:` addresses. A board gives one picture for each of its scenes. One that cannot be drawn, or in which a password stands, is there by its name, and that is said.
- **A board is drawn by a window that nobody sees** (`pkg/editor/prints.blood`), in the light theme. The window of the program does it itself, 29 to 32 ms for one board, because Blood's functions of a window are not declared safe for several threads. Packing the PNG and writing the HTML is the worker's.
- **Who may write.** Windows takes a format only from the owner of the clipboard. Blood writes the plain words and is the owner then; `pkg/desktop/clipboard.blood` adds the HTML for that owner. Whatever somebody copies between the button and the end stays.
- **Not tried:** Word, Outlook and Teams, which are not on this computer (#105).
- Ctrl+C of a part of a page stays plain Markdown, for that is how words are moved between pages.

## 9. Left out on purpose

| | Why |
|---|---|
| wikis made for whole projects by themselves | overviews did not help the AI (section 1), and nobody reads them |
| marks on single sentences, review dates | wrong or too many (section 3); a date asks you to tidy up |
| fetching | the program never does |
| a second way of drawing diagrams, Mermaid | a board shows real things and is changed by one line ([wiki-board.md](wiki-board.md)) |
| typing in the cells of a drawn table | the text is one click away |
| the last run of a command, names of tests on pages | Changes and the chat show what ran |
| a dot or a number in the tree | one more thing that asks to be looked at |
| "Check this page" on a page without places | it is your own page; there is no code to hold it against |
| a row in "Waiting for you" for a lost value | about once in two years [count]; the yellow line says it |
| a reason beside a setting in the code | it would write into files that belong to a whole team |
| boxes that light up when the mouse rests on a commit | a box names no files, so most could not answer |
| old versions with a password in them, thrown away one by one | a password goes into the vault before a page is saved |
| pictures in the history | the daily copy keeps them once a folder for it is chosen in Settings, and what it has copied stays when the picture is changed or thrown away. What came and went between two copies is lost |
| changes told for a board outside of the folder `Wiki` | boards lie in `Wiki`, and every AI is told so |
| "the words of a proof are gone" on older days and in the chat | a day says what was so on that day; the window says it when one looks |
| "2026. " at the start of a line as plain words | it is a numbered list in every Markdown (CommonMark, "List items") |
| a decision for one release | no such decision exists; the table after a click shows each release |
| "what if this fails?" for a new call between projects | 2 of 20 calls were mended later for just that; the bar was 5 ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-last-four/README.md)) |
| a flow drawn from a recorded test | 1 of 10 drawn from reading was wrong; the bar was 2 (same trial) |
| real screens of the program that say when they are old | the word would come nearly always: silent for none of 28 commits that changed nothing to see (same trial) |

**What this design cannot do:** it does not mark a sentence that became false through a colleague's change until somebody clicks it, checks the page, works at that place or asks for the whole wiki (section 6). A mark that is right most of the time was not found in thirteen rounds.
