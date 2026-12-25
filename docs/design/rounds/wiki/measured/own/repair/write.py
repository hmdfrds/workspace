"""Makes design-2.md from design.md: every change is one replacement that must fit exactly once, so nothing is lost by accident."""
import sys, io
src, dst = sys.argv[1:3]
t = open(src, encoding="utf8").read()
def r(old, new):
    global t
    n = t.count(old)
    if n != 1: raise SystemExit(f"{n} times: {old[:90]!r}")
    t = t.replace(old, new)

# ---------- head
r("For the one who builds it. 2026-12-25, after 12 rounds and two readings that looked for faults.",
  "For the one who builds it. 2026-12-25, after 12 rounds, two readings that looked for faults, and one more round about proofs, releases and movement, again with two such readings. It replaces `design.md`.")
r("are files of the program in `scratchpad/ws`, commit b8e27a4. Read for this text, not run.",
  "are files of the program in `scratchpad/ws`, commit d0e4c9c. Read for this text, not run. All line numbers were checked at that commit.")
r("- **[guess]** is a guess.", "- **[count]** was run, or run again, for this second text. The scripts are in `scratchpad/council/wiki/own`. **[round]** is a number of the extra round that was not repeated.\n- **[guess]** is a guess.")

# ---------- 1
r("The picture is a retelling of code. It is here for two other reasons:",
  "A sentence that would mislead if it were false links to its code. One click shows the code as it is now.\n\nThe picture is a retelling of code. It is here for two other reasons:")
r("- **That a page is true.** It says from which code it was made. A change by a colleague that nobody checked can leave a false sentence, and only the date hints at it. How often is what the test in section 9 measures.",
  "- **That a page is true.** It says from which code it was made. A change by a colleague that nobody checked can leave a false sentence, and the program does not notice that by itself. The date hints at it. A click on a linked sentence shows whether its words are still in the code, and \"Check this page\" lets the AI look. How often it happens is what the test in section 9 measures.")
r("| 2. how it stays true | the work that changes the code corrects the page. Git says three hard facts. \"Check this page\" does the rest, on a click | 3, 6 |",
  "| 2. how it stays true | the work that changes the code corrects the page. Git says three hard facts. A click on a linked sentence shows its code. \"Check this page\" does the rest | 3, 6 |")
r("| 6. movement | none | 4 |", "| 6. movement | none. Stepping through a picture by hand is a trial for later | 4, 8 |")
r("| 7. order of the pages | as now: the AI files a page, you may move it | 5 |",
  "| 7. order of the pages | as now: the AI files a page, you may move it | 5 |\n| a statement names its code (extra round) | the link carries the exact words. Seen on a click | 2, 6 |\n| releases (extra round) | a page speaks about the main line. A release is named in words | 3 |")

# ---------- 2 good page
r("""                     12 December 2026: signed in for twelve hours.
                     "Night shift lost their work." session.hours in application.yml
                     1 earlier
""", """                     12 December 2026: signed in for twelve hours.
                                                     ~~~~~~~~~~~~
                     "Night shift lost their work."
                     1 earlier
""")
r("""                     People sign in with their library card. A lost card is refused.

                      Login page          Sign-in            Cards   <-""",
"""                     People sign in with their library card. A lost card is refused.
                                                                            ~~~~~~~
                      Login page          Sign-in            Cards   <-""")
r("- \"1 earlier\" unfolds the decision that was replaced.",
  "- \"1 earlier\" unfolds the decision that was replaced.\n- `~~~` is the colour that every link has. It is not a new sign. Nothing says \"verified\".")
r("""    develop as fetched on 18 December          Check this page
  ```""" if False else """    develop as fetched on 18 December          Check this page
```""", """    develop, last commit 17 December           Check this page
```""")
r("| nothing special | `AI, from the code of 14 December` |\n", "| nothing special | `AI, from the code of 14 December` |\n")
r("| the page has no head | nothing. It is then a page of yours |",
  "| the page has no head | nothing. It is then a page of yours |\n\n**While the second line of this table is true, nothing on the page is yellow.** The work is not in `develop` yet, so of course a new folder or a new value is missing there. The first design would have called a new folder \"gone\".")
a = t.index("### A decided value that is another one in the code")
b = t.index("### After the AI has answered, in the chat")
t = t[:a] + """### A linked sentence, clicked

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
- While the page is ahead of `develop`, the view shows the commit that the page was made from: `feature/cache, not in develop yet`. Otherwise each new proof would be "not in this file" on the day it was written.
- "Open on the Map" stands there only when the words were found. The Map shows the files on the disk, on whatever branch lies there (`pkg/map/ground.blood:65` `ls-files`, `:91` `read_lines`), so it could contradict the line above.
- A link without a title does what it does today: a place in the code opens on the Map.

### A decided value that is another one in the code

```
  12 December 2026: signed in for twelve hours.
  "Night shift lost their work."
             application.yml in develop: session.hours is 8, not 12
```

The last line is yellow. Beside a place that is gone, it is the only thing about code that a page says unasked. It names file and key, because "8, not 12" alone says nothing when an entry has two settings or a value is `false`. A click opens the file, as above.
- The key is not there: `application.yml in develop: session.hours is not there`. The file is not there: `application.yml is not in develop`.
- The value fits: nothing is added.
- **It does not come for work that is on its way.** The AI writes the value into the link with the work, not with the decision (section 7), and nothing is yellow while the page is ahead. So yellow means: it was built, or its branch is gone, and `develop` says something else.
- An entry that was replaced is never compared. Its words stay as they were, so it would be yellow for ever.

""" + t[b:]
r("""    Decided
  + 20 December 2026: expired cards too. "They still walk in with them."
```""", """    Decided
  + 20 December 2026: expired cards too. "They still walk in with them."
    12 December 2026: signed in for twelve hours.
  - session.hours = 12                                      Put back
  + session.hours = 8
```""")
r("- \"Put back\" brings back the old words of that place. Ctrl+Z undoes it.",
  "- **Below \"Decided\" the raw text is compared,** with addresses and titles. The page still says \"twelve hours\" when somebody writes `= 8` into the link, and the yellow line would go out. So this change has to be seen, and it is: \"Login changed\", red and green. The value that is written for the first time, with the work, is a green line too.\n- **Above it only what is drawn is compared.** A quote of code that was renewed below an unchanged sentence says nothing to you, so there is no \"Login changed\" for it. Nor for the head of the page.\n- \"Put back\" brings back the old words of that place. Ctrl+Z undoes it.")
r("Everything here works, but \"Write the first page\", \"Check this page\" and `<-`.", "Everything here works, also the click on a linked sentence and the yellow line, but not \"Write the first page\", \"Check this page\" and `<-`.")
r("`pkg/editor/editor.blood:91`", "`pkg/editor/editor.blood:94`")

# ---------- 3
r("There are four.", "There are four, and they are the same as before.")
r("A place is gone. A value is another one. A commit is not in develop. Everything else is the AI's word:",
  "A place is gone. A value is another one. A commit is not in develop. And on a click: these words are in this file, or not. Everything else is the AI's word:")
r("## 4. Diagrams\n", """### Why a linked sentence gets no mark

The wish was: "maybe we also can know that the fact might be wrong and need to revalidate again", and "we need to think so it doesn't clutter the ui/ux" (wiki/extra.md). The first half is met on a click and in each check of the AI. It is not met at rest. This is the price, and the reasons are numbers:

- **Words that are gone say little.** Before one very large commit 11 chosen proofs were marked, and behind none of them stood a false sentence [round; a judge read them].
- **Words that are still there say little too.** Of 20 sentences that did become false, the short quote was gone in 8, the whole condition around it in 13 [count: `q1first/recall.py`]. Seven false sentences would have looked fine even with the whole condition.
- **They are rare.** Of 55 chosen proofs 3 were gone after a year [count: `q1first/replay.py`, ThingsBoard, December 2024 to December 2025].
- "Marks that are wrong or too many are ignored after a week" (wiki/context.md).

A setting is different. "8, not 12" is a fact and needs no reading. In a year 32 of 1,913 settings of ThingsBoard's programs got another value, and 294 were gone, 290 of them with four kinds of queue that were taken out [count: `repair/keys.py`, `repair/gone.py`].

A row "its words are not there" behind the line under the title was proposed. It is left out: it has the same weakness as a mark, and the person "does not visit places out of duty" (foundation.md), so nobody would see it.

### Releases

**A page speaks about the main line.** What holds only in a release is said in words: "Customers on 9.x keep eight hours." Such a sentence has a plain link or none, because its value would be compared with `develop`. "How is it in 9.x?" goes to the chat.

There are no rows and no marks for releases. In 141 comparisons of chosen proofs with three releases 9 differed [count: `releases.out`, part D]; five of them were only other wording, four were missing there, and none was a contrary rule [round]. Nobody has counted how often a decision is made for one release only. If it is often, this comes back.

## 4. Diagrams
""")

# ---------- 4
a = t.index("**It stands still.**"); b = t.index("**The light** is the answer")
t = t[:a] + """**It stands still.** "the research on the efficacy of animated over static graphics is not encouraging" and "Animations are often too complex or too fast to be accurately perceived" (faculty.washington.edu/aragon/classes/hcde411/a15/readings/Tversky_AnimationFacilitate_IJHCS02.pdf, "Animation: can it facilitate?", 2002, abstract). That paper is about learning from moving pictures. Two others are for movement, and they were looked at for what they cover:
- Charts: a change that glides was followed better than one that jumps (`scratchpad/heer.txt`, "Animated Transitions in Statistical Data Graphics", Heer and Robertson; bars, points and rings, 1.25 seconds).
- Diagrams: when boxes had moved, people found the differences in 15 seconds with movement and in 28.9 with coloured differences alone, and liked both together best (`wiki/own/dl/gi.txt`, "The Effect of Animation, Dual View, Difference Layers and Relative Re-Layout in Hierarchical Diagram Differencing", Zaman, Kalra, Stuerzlinger, second study, 12 people; two pictures side by side).

The gain comes where things have moved to another place. Our difference is one picture that holds old and new together, so nothing has another place to glide to. **Gliding is out: unproven for this picture, not disproved.** It would cost about 135 lines [guess of the round]. When you type a line and the picture follows, it jumps. That is accepted.

**Stepping by hand is not in the first version.** All steps are visible and numbered, and no gain is shown. It is a small trial for later (section 8, step 4).

""" + t[b:]
r("""- Enter or a double click: the text opens below the picture with the caret in that line, and the picture follows. This is how a picture line works today: "The words of a picture come back below it while they are covered" (`pkg/editor/sheet.blood:87`).""",
"""- Enter or a double click: the text opens below the picture with the caret in that line, and the picture follows. This is how a picture line works today: "The words of a picture come back below it while they are covered" (`pkg/editor/sheet.blood:87`). You add a step by writing a line, take one out by deleting its line, and move one by moving its line.
- In a flowchart the caret goes to the first line that has the key of the box as a whole word. Blood does not say where a box stands in the text: `FlowNode` has key, label and shape, but no place (`blood/mermaid/types.blood:199`).
- To give a box another name, use `<-`. The words are not selected for you: in 23 real step diagrams 18 of 73 parties are drawn by their key and stand on several lines [count: `build_parties.py`]. Changing one line would make a second party.""")
r("In step diagrams the order of the text is the place.", "In step diagrams the order of the text is the place. There is no Delete on a lit box either: in flowcharts 1,004 of 1,262 boxes are first written inside the line of an arrow [round], so taking one out would take other lines apart.")

# ---------- 5
r("Today and Tasks get the same, because the editor is one.\n", """Today and Tasks get the same, because the editor is one.

**The address of a link stays folded while you write on its words.** Today the caret in a link unfolds all of it (`pkg/markdown/marks.blood:75`). With a quote of code inside, "Only staff delete a loan." with its right quoted would grow from 25 letters to 165, on a line that holds about 96, and the text below would jump [count: `repair/fold.py`, with the guess of 6.6 points for a letter]. New rule for every link: `](address "title")` unfolds only when an end of the caret or of a selection stands inside it, that is behind the last letter of the words. The caret then still never stands in something that cannot be seen. The words themselves are edited as plain words.
""")
r("| click on a page, a link, a tag | opens it, as now |", "| click on a page, a link, a tag | opens it, as now |\n| click on a link that has a title, or on the yellow line | opens its code over the page |")
r("| Esc | closes the difference or the picture from the chat,", "| Esc | closes the difference, the code or the picture over the page,")

# ---------- 6
r("People sign in with their library card. A lost card is refused.\n\n```mermaid",
  "People sign in with their library card. A lost card is [refused](../Map/library-backend/src/main/java/org/library/login/SignIn.java \"if (cards.isLost(number)) {\").\n\n```mermaid")
r("""- 12 December 2026: signed in for twelve hours. "Night shift lost their work." [session.hours = 12](../Map/library-backend/src/main/resources/application.yml)""",
  """- 12 December 2026: signed in for [twelve hours](../Map/library-backend/src/main/resources/application.yml "session.hours = 12"). "Night shift lost their work.\"""")
r("Plain Markdown. GitHub shows all of it.", "Plain Markdown. GitHub shows all of it; the quotes were sent through its public Markdown service with both kinds of quote signs and came back whole [round].")
r("| Fact | From |\n", """**The title of a link says what must stand in the code.** Titles are part of Markdown: "a sequence of zero or more characters between straight double-quote characters, including a " character only if it is backslash-escaped" (spec.commonmark.org/0.31.2, "Links").

| Title | Compared |
|---|---|
| any words | they stand in the file, exactly once. Spaces, line breaks and backslashes do not count. Seen only on a click |
| `key = value` under "Decided", in a `.yml`, `.yaml` or `.properties` file | the value of the key. Seen on a click, and unasked when it is another one |
| none | nothing. A plain link |

- **The words are quoted on until they stand once.** For a right this means: with the head of its method, `"@PreAuthorize(\\"hasRole('STAFF')\\") public void deleteLoan("`. Rights need it: 813 of 844 in ThingsBoard's controllers have the same words elsewhere in their file [count: `attack/rights.py`]. With the head of the method 815 of 817 and, in DSpace, 168 of 168 stand once. Conditions stand once with at most five lines around them in 4,279 of 4,343 and 3,373 of 3,514 [count: `build_longer.py`]. So nothing has to find a method in Java or TypeScript, and a route of Angular or a line of HTML works the same way. The price: a longer quote is gone a little more often. As it is seen only on a click, this costs little.
- **A template is no YAML.** A file with `{{` in it, a file that cannot be read, and one with several documents are not compared as settings, and nothing is yellow. 579 of 1,065 YAML files in the Prometheus charts have a line that begins with `{{` [count: `repair/profiles.py`]. In a template the title holds exact words, such as `replicas: 3`.
- **Only entries that are not indented are compared.** An indented one was replaced.

| Fact | From |
""")
r("| the decided value | the text of the link, after ` = ` |", "| the decided value | the title of the link, after the first ` = ` |")
r("| the value now | the file in the main line. YAML with Blood's `yaml`, `.properties` line by line. Quotes are ignored |",
  "| the value now | the file in the main line. YAML with Blood's `yaml`, which `helm` uses already (`pkg/helm/package.blood:12`), `.properties` line by line. Quotes are ignored. A key may be nested or written with dots |\n| whether the words are there | the file in the main line, or in the commit of the head while that is ahead. Read on a click, `git show` |\n| whether a page is ahead | a commit of that project in the head has `repo.Far` `Alone`, `Here` or `Server` (`pkg/repo/repo.blood:156`). `Main` and `Gone` are not ahead: after a squash whose branch was deleted the values are compared again. A project without a commit in the head is not ahead |")
r("| \"as fetched on\" | the time of the file `FETCH_HEAD`. A new clone has none [own run]; then nothing is said |",
  "| \"last commit 17 December\" | the date of the commit at the head of the main line, as it is on this computer |")
r("| a page changed | the text you last saw, kept in the program's own folder beside `chat.json` |",
  "| a page changed | the text you last saw, kept in the program's own folder beside `chat.json`. Without the head. Above \"Decided\" without addresses and titles, below it with them |")
r("A server can still have another value, and that is why the file is named.", "A server can still have another value, and that is why the yellow line names the file.")
r("- **The program never fetches** (`README.md:69`). So it says \"develop\", and with it from when.",
  "- **The program never fetches** (`README.md:70`). So it says \"develop\", and with it the date of its last commit here. The day of the fetch is not used: git keeps `FETCH_HEAD` for each worktree (\"all pseudo refs are per-worktree\", `git help worktree`, \"REFS\", git 2.54), and with AIs that work in worktrees the file in the main folder can be old or missing.")
r("which comes each 20 seconds (`app/window.blood:296`). All values and places of one project go into one `git cat-file --batch`. In a worker.",
  "which comes each 20 seconds (`app/window.blood:294`). All values and places of one project go into one `git cat-file --batch`. The words of a proof are read only on a click. In a worker.")
r("(`pkg/tasks/task.blood:53` and `:71`)", "(`pkg/tasks/task.blood:56` and `:74`)")
r("- **Measuring letters.**", """- **Titles.** `link_at` gives words and address and drops the title, and the reader ends the link right behind the address (`pkg/markdown/links.blood:16`, `marks.blood:73`). So a link with a title would show its title as raw signs today. `link_at` learns the title and the true end, `Marks` keeps it beside the address, and `Msg.Link` and `Out.Link` carry it (`pkg/editor/editor.blood:36` and `:52`). Because the editor is one, such a link works on every page and in the chat.
- **The view over the page** belongs to `app`: it shows a file or a picture, and may use the rows of code that Changes draws (`pkg/changes/code.blood:17`), which `wiki` may not (`app/borders_tests.blood:21`).
- **Measuring letters.**""")
r("`pkg/wiki`: head, decisions, the difference. `pkg/git`: the questions above, as a new `repo.Job`.", "`pkg/wiki`: head, decisions, the comparing of words and values, the difference. `pkg/git`: the questions above, as a new `repo.Job`.")

r("`pkg/git/made.blood:82`","`pkg/git/made.blood:83`")
r("the page can measure only","the page can measure only")
r("  - 3 March 2026: eight hours. \"Auditors ask.\"", "  - 3 March 2026: [eight hours](../Map/library-backend/src/main/resources/application.yml \"session.hours = 8\"). \"Auditors ask.\"")
r("Both readers found that the step after the merge", "The first two readers found that the step after the merge")
# ---------- 7
r("`app/assistant.blood:142`", "`app/assistant.blood:144`")
r("Nine rules became four; another one comes only when a trial shows a miss it would have caught.", "Nine rules became four; another one comes only when a trial shows a miss it would have caught. The extra round adds sentences to rule 3, to `checker` and to the form of a page, and no rule.")
r("`checker` finds them; give it the pages together with the change. Then write the new commit behind each place in `about`.",
  "`checker` finds them; give it the pages together with the change. Then write the new commit behind each place in `about`, and renew the title of a link only when its sentence was checked. As soon as the code has a decision that is a setting, write `key = value` as the title of the link in its entry. Never change that title later: another value is a new entry.")
r("Say nothing about those that agree. When you are asked", "Say nothing about those that agree. Look first for the title of each link in its file. When it is not there, read the whole method before you judge the sentence. When you are asked")
r("\"The steps first, the page after\" is there so", "The titles come first because they are the cheapest hint: in 8 to 13 of 20 false sentences they are gone (section 3). A title that is still there proves nothing, so all sentences are read. Whether titles help at all is part E of the test.\n\n\"The steps first, the page after\" is there so")
r("A decision that is a setting links to its file, with the value: `[session.hours = 12](../Map/…)`. Any other links to the file it is about.",
  "Each decision links to the file it is about. A right, a limit or a refusal that would mislead if it were false links to its code: at most three on a page, besides the decisions. The title of such a link holds the exact words from the file: the whole condition, not the `throw` below it, and so many words that they stand only once in the file; a right together with the head of its method. Write `\\\"` for a quote sign and a space for a new line. Give no title to a sentence that says what the code does not do, or that speaks about one release; name that release in the sentence.")
r("**The buttons** give the chat", "The number three is a [choice]. The program cannot see whether a sentence was checked before its title was renewed. So words that are found never mean \"checked\", and nothing on the screen says so.\n\n**The buttons** give the chat")

# ---------- 8
r("**1. First version, useful alone, without any AI: pages that are drawn.** Tables, quotes, italics, struck words.",
  "**1. First version, useful alone, without any AI: pages that are drawn.** Tables, quotes, italics, struck words. Titles of links are read and stay folded (section 5).")
r("**3. Facts and explaining.** The decided value from the main line. \"Login: picture\" in the chat.",
  "**3. Facts and explaining.** The view over the page, first with the code of a linked sentence, then with \"Login: picture\" from the chat. The decided value from the main line, and its yellow line.")
r("Joining lines of two writers.\n", """Joining lines of two writers.

What the extra round adds: titles and folding (step 1), one question to git, the comparing, the view with a file (step 3). About 230 lines and as many of tests [guess; for comparison, one set of questions to git is `pkg/git/since.blood` with 129 lines and 143 of tests]. The size is said again after the first question to git is built.

Tests that must fail when it is broken: a title with `\\"` and with `)` in it; words over two lines; words that stand twice; an indented entry with an old value gives no yellow line; a page ahead of `develop` gives none; a file with `{{` gives none; `= 12` changed to `= 8` gives "Login changed"; a renewed quote above "Decided" gives none; the caret in the words of a link does not unfold it.
""")
r("So it helps in half to nine of ten cases. Only if the person's projects squash.",
  "So it helps in half to nine of ten cases. Only if the person's projects squash. Until then a squashed branch that was not deleted keeps its page \"not in develop yet\", and its values are not compared.")
r("- **Pages of commands**", """- **Stepping through a picture.** While a box or a step is lit, Up and Down move the light to the next step, and leave the picture after the last one. About 15 lines [guess]. Shipped tools step by hand (IcePanel, Ilograph, Structurizr; wiki/extra.md). If it is hardly used in two weeks, it goes.
- **Pages of commands**""")

# ---------- 9
r("**The first day, without the program, four parts.**", "**The first day, without the program, five parts.**")
r("**After two weeks with the program**, count:", """*E. Do the quotes help the AI?* Take 20 sentences that are known to have become false (`wiki/own/q1first/known.txt` has them, with their commits) and 20 that stayed true (`claims.txt`, those whose words are still there and that somebody has read again). At the commit before, an AI that knows nothing of the later change writes the title for each. Then `checker` reads the 40 sentences at the later commit, once with titles and once without.
- Fewer than three more of the 20 found with titles: the sentence about titles in `checker.md` goes. The link that opens the code stays.
- More than two of the 20 true ones called false because their words were gone: the same.

This replaces the test that the round had planned, ten pages over a year. It could not have decided anything: at 3 of 55 a year (section 3), 30 proofs give one or two cases.

**After two weeks with the program**, count:""")
r("| \"develop: 8, not 12\" | never seen, or wrong once | never: the row of step 4 is dropped for good. Wrong: the comparison goes |",
  "| linked sentences you clicked | fewer than three | the AI links only decisions. The three other links on a page go |\n| \"session.hours is 8, not 12\" | never seen, or wrong once | never: the row of step 4 is dropped for good. Wrong: the comparison goes |")

# ---------- 10
r("## 10. What the two readers found, and what became of it", "## 10. What the first two readers found, and what became of it")
r("| \"Main line\" is only as fresh as the last fetch | \"develop\", with \"as fetched on\" |", "| \"Main line\" is only as fresh as the last fetch | \"develop\", with the date of its last commit here |")
r("| gone. A decision without a setting links to its file and is watched by its test |", "| gone as a tie that speaks by itself. A decision without a setting is watched by its test. The words came back only as something to open (section 6) |")
r("it does not mark a sentence that became false through a colleague's change until somebody checks the page or works at that place. A mark that is right most of the time was not found in 12 rounds,",
  "it does not mark a sentence that became false through a colleague's change until somebody clicks it, checks the page or works at that place. A mark that is right most of the time was not found in 13 rounds,")

# ---------- 11, 12
r("| marks on single sentences, review dates | wrong or too many; a date asks the person to tidy up |",
  "| marks on single sentences, review dates | wrong or too many (section 3); a date asks the person to tidy up |\n| rows and marks for releases | 9 of 141 differed, none was a contrary rule (section 3) |\n| looking inside one method only, following renamed files, fuzzy search, search in other files | longer words do it, or the checker does |")
r("| movement, stepping, autoplay | section 4 |", "| gliding, autoplay | section 4. Stepping is a trial for later |")
r("| fetching | \"It never fetches\" (`README.md:69`) |", "| fetching | \"It never fetches\" (`README.md:70`) |")
r("- **Today and Tasks:** tables, quotes, italics and diagrams are drawn there too.", "- **Today and Tasks:** tables, quotes, italics and diagrams are drawn there too. The address of a link stays folded there too, and a link with a title opens its code.")
r("It has to learn the part behind `#`.", "It has to learn the part behind `#`. A link with a title into `Map/` opens the view over the page and not the Map (`app/links.blood:13`).")
t = t.rstrip("\n") + """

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
- *Marks on sentences, rows for releases, gliding, changing with the mouse.* Sections 3 and 4.

**What stays unproven:** that the AI quotes words that stand once and says enough with them; that quotes help it to check (part E); that Blood's `yaml` reads the person's files as expected; all sizes in lines; how often a decision is for one release only.
"""
open(dst, "w", encoding="utf8", newline="\n").write(t)
print(len(t.split()), "words,", t.count("\n"), "lines")
