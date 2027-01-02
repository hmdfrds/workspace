# Lead shows, says and points

Lead opens a page over yours, and when you asked a question, its answer stands above the page in one sentence. On a written page it marks the words that say it. Later it takes you through several places, and floats in a corner instead of taking a column (#516).

![The sentence above the page](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/1168-after.png?raw=true)

How it was decided: [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/lead-overlay/round-1.md), ten seats, 28 proposals, a debate and a critic. It follows #35 ("the ai can play around the visualization and highlight it in realtime") and #528, which made the visit with its way back ([architecture.md](architecture.md), "Show, and back").

## The rules of all of it

- **Lead never draws.** It names a page, words on it, and one sentence. The page finds the words and marks them while it draws them. So there are no coordinates that are wrong after the next letter, and a new page or a new form costs one answer in one place.
- **Nothing of yours is touched.** What Lead shows lies over your page. Back, Esc or the first letter brings yours back.
- **Exactly once, or no mark.** A mark at a wrong place is worse than none. Lead hears why words cannot be marked, and nothing opens until it has better ones, or asks without.
- **You lead.** Lead goes on by itself and asks for nothing, and it stops as soon as you take over.

## The sentence (#1168, built)

`show_answer` takes an address and `answer`: one line of at most 120 letters. `show` takes an address alone. `show_words` marks words as well (["Marks"](#marks-1238-built)).

```mermaid
flowchart LR
  L["Lead, or ws show answer ADDRESS SENTENCE"] --> A{"more than 120 letters?"}
  A -->|yes| R["Refused, with its length. Nothing is opened"]
  A -->|no| V["the page is looked for, and comes when the hands rest"]
  V --> B["Back | Lead: the sentence | Open"]
```

- **It stands in the bar above the page**, always at the same place. There it covers nothing and works on every page. Acrobat also keeps the answer apart from the mark ([round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/lead-overlay/round-1.md), "What the person reads").
- **All of it is readable.** The bar gets as many rows as the sentence needs, in the letters that you chose for reading, and the page begins below. A word that is too long is broken between two letters, never cut. 120 is a [choice]: about two rows in a large window. Round 1 asked for letters at 200 %. Settings has two sizes, 16 and 17, and both are tested in the smallest window. The display scale of Windows is not in the test.
- **"Lead" stands before it**, in the colour of the program's links. So nobody takes the words of an AI for those of the program. Without a sentence the bar says "Shown by Lead". Who uses `ws show` in a terminal speaks as Lead too: the window knows only the name that they give themselves. Whose answer a page belongs to is step 6.
- **It is about one page.** Follow a link from there, and the sentence is away. Come back, and it is there again. When the page has come the window remembers where it stands, and compares the screen only with that (`State.stands_at`, `app/pages.blood`). It does not compare it with the address that Lead wrote, for one place has several: a file can be named by a worktree, and a commit by its first letters. A branch and its last commit have the same sha and are two places. Moving about on the Map is no other place, and another file or folder is one.
- **It may have `||` in it.** On a page that marks a password. This sentence goes to no page, and an answer about code can need it: "canPay() is admin || support."
- **What is too long is refused, not cut.** Lead can say it again shorter. A cut sentence says something else, and Lead would never know.
- **It answers a question, or it is not there.** Who asks for a page by its name sees the name already. So these are two commands, and the one for a named page has no place for a sentence.

Not proven: the first picture of a long sentence in a window can have a row more than the next one. Blood guesses the width of words that it has not seen, and measures them for the next picture. No test sees that, for without a window nothing is measured.

Tests: [said_tests.blood](../../app/said_tests.blood), [commands_tests.blood](../../app/commands_tests.blood), [lead_tool_tests.blood](../../app/lead_tool_tests.blood).

## Show me (#1178, built)

"Show me what a parcel to Ubi costs" names no page. Lead found the table, answered in the chat and left it closed: the smaller model opened none of 30 pages that were asked for like this (round 4). Now the page opens, and mostly the answer stands above it.

```mermaid
flowchart LR
  W["your words"] --> R["each request to the AI"]
  N["beside your words, for the AI alone:<br>does this ask to see something?"] --> R
  B["behind what Lead reads for you, until it has called show:<br>did they ask to see something?"] --> R
  R --> S["show: a page that you named"]
  R --> A["show_answer: the page, the task or the change<br>on which it stands, and the answer above it"]
  R --> M["show_words: the same, and the words of a page<br>that say it are marked"]
  R --> L["neither: a link is enough"]
```

- **The rule stands where it is needed, and not in the long text.** `lead_tool.blood` puts it beside each of your messages and behind what Lead has read for you. In the long text it was forgotten: after some reading the wish lies far behind. The page of a task is asked for in the same way, in the report of a helper ([tasks.md](tasks.md), section 7).
- **Nothing is asked for twice.** When Lead has called one of the three for your message, nothing asks for it again, also when nothing was opened: the window's answer says why, and what Lead does then. A helper's report is no message of yours: nothing asks there to show something, nor behind what Lead reads because of it. What does stand in the report asks Lead to read a page again. So the page that you read by then stays.
- **You never see it, and it is not kept.** It is made for each request from what is in the chat. It stands always at the same places, so a request begins as the one before did, and the provider does not read everything anew.
- **Two commands, and no word that may be left out.** A model fills in what it may leave out: with the sentence as an extra, 7 of 28 pages asked for by name had an empty one above them, and with two commands none of 28 (round 7). In rounds 9 and 10 it was one of 42 and one of 12: a model can still take `show_answer` for a page that you named.
- **The wiki first.** Before Lead looks into the code, it searches the files in `Wiki/` for the words.

[Eleven rounds](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1178-show-me), the bar written down before each. They go on from the [trial of the sentence](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1168-say), which found that pages stay closed. These are the numbers of round 11:

| | Claude Haiku | Claude Sonnet |
|---|---|---|
| asked about something, and the right page opened | 27 of 30 | 10 of 10 |
| the same in the middle of a chat | 30 of 30 | 10 of 10 |
| asked about a task or a change, and something opened | 24 of 24 | 12 of 12 |
| of these, the task or the change itself | **21** | 12 |
| a page asked for by its name opened | 6 of 6 | 2 of 2 |
| a plain question opened a page | 0 of 63 | 0 of 23 |
| a helper's report opened a page | 0 of 15 | 0 of 5 |
| an untrue sentence above the page | **1** | 0 |

The notes have changed by a few words since: they say "the page, the task or the change" (#1217, below). The first row was asked again with them: Haiku opened something for 26 of 30, Sonnet for 10 of 10. One of Sonnet's was the change and not the page, so the right page opened 35 times of 40, and 36 was the bar. A plain question opened nothing in 24 of 24. The other rows were not asked again.

What falls short:

- **In three of 36 cases about a task or a change the wrong place opened**, all with the smaller model: a page of the wiki about the same thing. One sentence above them was untrue: that there is no change today, and there was one. The issue asks that each place is the right one.
- With harder requests the smaller model opened 60 of 76 (round 10, with the notes as they were then), and the issue asks for 9 in 10.
- Not every sentence is an answer. In the last trial of round 10's words 7 of Haiku's 27 only repeat what was asked: "Who may press the button for paying back."
- The length of the answers in the chat was compared for Haiku alone, with few requests: 54 words in place of 61.5 for "show me" (one of the six became longer, 68 in place of 54), and 39.5 in place of 15 for a page asked for by its name.

What is not proven:

- All of it is one small made-up shop and two models of one maker, in the program `claude`. With opencode only the way of the two notes is tested, not what a model does with them.
- The chats had at most five messages.
- For the notes the program reads the chat once more with each request (`session.context`). What that costs in a long chat is not measured.
- "Can cheese be sent back?" Asked as a plain question, twice of three times Haiku answered in the chat that the wiki has nothing about it, and once of these added "usually yes". The page says no. It looked for the word and not for what cheese is.

Tests: [lead_tool_tests.blood](../../app/lead_tool_tests.blood), and with the real opencode [live_tests.blood](../../app/live_tests.blood).

## Marks (#1238, built)

"An order of more than thirty kilos goes into two parcels", and the page is open. Now the words that say it are marked there, as somebody does with a finger.

```mermaid
flowchart LR
  L["Lead: this page, this answer, these words"] --> W["the file is read, and the words are looked for"]
  W -->|"cannot be marked"| A["nothing opens. Lead hears which of four it is, and the lines"]
  W -->|"there, once"| P["the page opens when the hands rest,<br>with the words in the picture"]
  P --> R["the row that draws the words draws the mark below them"]
  R --> H["Lead hears the row: | Ubi | [18] | 7 |"]
  P -->|"the page is changed"| F["looked for again"] --> R
  F -->|"not there any more"| B["the bar says it"]
```

- **The state holds words, never a place.** Where they stand is looked up once for each text (`pkg/editor/marks.blood`), and the row that draws the words draws the mark, at the same call as the places of Ctrl+F. So scrolling, another width and larger letters cannot move it. The finder is the one of #1170 (`pkg/passage`). In a page of 10,000 lines (720 KB) it takes 12 to 14 ms, and 32 to 35 ms when the words are not there, once for each text, and 15 to 17 µs before each other picture ([ten looks](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1238-lead-marks/times.txt), built as the program is). While somebody writes there is no mark that could be looked for: it is gone with their first letter.
- **Words, and the words directly beside them.** That was [measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/lead-marks-words/README.md): right in 71 of 80, and the program never marked anything else than the words.
- **Four things can be wrong**, and each has its own sentence: the words are not there, they are there several times, they are not beside what was given, or they are in the file and are no words of the page (the address of a link, the head of a page, the kind of a piece of code). The lines are those of the file, also of a task, whose head nobody sees on its page. The words are not said again in it, for a password can be among them. What is behind a password is not found and not quoted.
- **Words that cannot be marked open nothing.** Round 1 wanted the page to open and the bar to say what is missing. But Lead tries again at once, with better words, and then the page would jump under your eyes. The file is read before the page opens anyway, so Lead can hear it first. The price: when Lead gives up after that, the page stays closed.
- **Lead hears the row.** "Marked in line 7" hides half of the wrong marks, for the wrong cell stood in the right row.
- **A third command**, and no words that may be left out in the second one, for the reason under "Show me". It is for Today, Tasks and the Wiki. For a change or a place on the Map it says that words cannot be marked there yet.
- **A wash and a line.** The wash alone is hardly seen in some of the themes.
- **A mark is always seen: what is drawn in place of its words gives way.** Of a footnote only as much of the first line is drawn as fits into one row, of a coloured note not its sign, of a difference not the names of its files, of a picture or a board none of the words behind it, and of a replaced decision only "1 earlier". When a mark lies there, these lines are shown as they are written, as they are for the caret (`Sheet.gives_way`, `pkg/editor/blocks.blood`). Your caret stays where it is. Before, the finder had a list of its own of what is drawn, and was wrong in both directions: Lead heard "Marked in line 4" and nothing was marked, or "nobody sees them" of a picture that was missing, whose words stood there (first review of #1254). Now only the page that is laid out decides whether a mark is seen. The finder keeps one rule about it, for the order and not for the answer: words behind a picture, a board or an answer are taken only when they stand nowhere else. And [one test](../../pkg/editor/seen_marks_tests.blood) marks every word of every kind of block, with what it shows and without it, and looks at the picture.
- **It goes with the visit**: Back, Open, Esc or the first letter. Clicks, keys and the selection do the same as without it.

**Does Lead use it, and rightly?** [Two rounds](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1238-lead-marks), the bar written down before each. The numbers of the second one, Claude Haiku and Claude Sonnet together:

| | both notes of "Show me" name `show_words` | only the help of the tool does |
|---|---|---|
| asked about a page or a task, and something opened | 84 of 88 | 83 of 88 |
| of these with a mark | **80** | 15 |
| marked, and not the words that say it | 1, and 1 half | 0 |
| a plain question opened something | 0 of 24 | 0 of 24 |

In the first round each first try of the smaller model was refused, 62 of 62. It had left out the words beside, for it needed none, and the program asked for them. Then it made some up. And `before` was a word of `edit` too, so Lead read the description of that one. Now they can be left out, they have names of their own, and a test says that a name means the same in every command.

Not proven: a long page, and words that stand on it several times. The made-up pages of this trial are short. All of it ran in the program `claude`, and not in opencode.

One mark for each page in this step. Several, with their numbers, and the outline for a cell or a picture are step 5: the draft showed that a number above the first letter cannot be read on an outline.

Tests: [named_tests.blood](../../pkg/passage/named_tests.blood), [pointed_tests.blood](../../pkg/markdown/pointed_tests.blood), [marks_tests.blood](../../pkg/editor/marks_tests.blood), [seen_marks_tests.blood](../../pkg/editor/seen_marks_tests.blood), [marked_tests.blood](../../app/marked_tests.blood).

## Who changed it (#1217, built)

On a day with a dangerous change the smaller model told the person in 7 of 30 chats that nobody had changed anything. It had asked the history of the pages, and never `changes`. The program keeps two lists, and each of them was silent about the other.

```mermaid
flowchart LR
  Q["who changed it? show me"] --> H["the history: pages, tasks, days"]
  Q --> C["changes: what came into the code"]
  H -. "Commits of the projects are not in it: ws changes months" .-> C
  C -. "Changes of pages, tasks and days are not in it: ws history all" .-> H
  H --> S["the page, the task or the change goes on the screen"]
  C --> S
```

- **Each of the two says what it does not hold**, and where that is: every answer of the history about changes, for one page, for all, for what was deleted, where nothing is kept and where it cannot be read, and the list of changes, also when nothing came or git is late. Not the list of branches: nobody looks for a page there. It began as one sentence in one list. Then Haiku came through the history of one page and told the person "I can't tell who did it". After that "when did the rates change last?" went to `changes`, which said nothing of pages.
- **The tool says of each question what it is about**: the code, or the workspace's own pages.
- **The long text names `changes` before it sends Lead to the wiki.** Further down it was overlooked, and "the mail" was looked for in the wiki.
- **What is shown may be a page, a task or a change.** The notes of #1178 spoke only of "the page". That this kept changes closed is a guess: of the changes that were named, 13 of 14 were on the screen with the old notes and 20 of 22 with the new ones.

The same eight requests with the words before, after, and once more as they are in the program ([rounds 6 and 8 of eight](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1217-who-changed)), Claude Haiku six times and Claude Sonnet twice:

| | before | round 6 | round 8 |
|---|---|---|---|
| the right change is named | 14 of 24 | 22 of 24 | 24 of 24 |
| it is on the screen | 13 of 24 | 20 of 24 | 24 of 24 |
| the right page or task is on the screen | 23 of 24 | 24 of 24 | 22 of 24 |
| a plain question opens something | 0 of 16 | 0 of 16 | 0 of 16 |
| says that nobody changed it, or that it cannot tell | 10 of 24 | 2 of 24 | 0 of 24 |

Then three requests whose repair had not been asked about, or that had become worse. In round 7 the list of changes had one sentence more, about older changes, which is not in the program. Round 8 is without it:

| | before | round 7 | round 8 |
|---|---|---|---|
| "Show me who worked on paying back money today": on the screen | 2 of 8 | 7 of 8 | 8 of 8 |
| "Show me when the rates got their last change": on the screen | 6 of 8 | 8 of 8 | 8 of 8 |
| the same: the answer says when | 8 of 8 | **6 of 8** | 8 of 8 |
| "Show me what Budi did while I was away": on the screen (round 6: 8 of 8 before, 6 of 8 after) | 7 of 8 | 8 of 8 | 8 of 8 |

Three requests that no words were tried with were named right in 24 of 24 and on the screen in 23 (round 8). One sentence in the long text that sends Lead to both lists, and to the other one when the first has nothing, was tried there too: 83 of 88 named instead of 88 of 88, so it is not in.

**An older change is asked for with its time (#1146).** What came today stays in the list until tomorrow, also after a look (#1136). What came before the day on which you looked last is not new, so "who changed it on Monday?" found nothing in it. `changes` now always takes a time: `new`, `yesterday`, `week` or `months` ([changes.md](changes.md), section 8). Before that the smaller model told the person in 18 of 18 chats that it found nothing (#1217). Asked for something older, both models named the right change in 48 of 48 chats, before in 12, and in 23 of 24 with the words as they stand now ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1146-since-when/README.md)).

A sentence that sends Lead to `about` for older changes is not in the program. It was tried twice. In round 7 two of six could not say when the rates were changed. In #1146 it made the last change of an old file known in 16 of 16 and not 11, and it drew "when did the rates change?" from the page to the code in 15 of 16 and not 7.

What falls short, and what is not proven:

- The bar for the last row of the first table was "never", and round 6 missed it. The words went in because no sum of round 6 is worse. In round 8 one is: the right page or task was on the screen 22 times of 24, and 23 times before. The two that stayed closed were answered rightly in the chat. The 2 of round 6 are one request in which Haiku read the sentence and did not follow it. Between its 2 and the 0 of round 8 may be luck. Rounds 1, 2, 4 and 5, and the eight untouched requests after round 3, missed their bar with new words as well; the record has each of them.
- Two rules speak of one question: who changed something is asked of `changes` first, and for a page or a task of `history`. For the rates Haiku asked `changes` in 5 of 6, and then opened the right page each time. In round 7 that cost two of them the date.
- One small made-up shop, two models of one maker, in the program `claude` and not in opencode, each request alone.

Tests: [story_tests.blood](../../pkg/history/story_tests.blood), [told_tests.blood](../../pkg/changes/told_tests.blood), [assistant_tests.blood](../../app/assistant_tests.blood).

## An old page (#1223, built)

A page of the wiki says what was true when somebody wrote it. Asked "how long does a login last?", Lead read the page and answered with the twelve hours of last month, and the code says eight.

```mermaid
flowchart LR
  Q["How long does a login last?"] --> P["Lead reads Wiki/login.md:<br>twelve hours"]
  P --> N["behind it, for the AI alone:<br>for how it is today the code decides"]
  N --> C["reads the place in the code:<br>eight hours"]
  C --> A["eight hours. The page still says twelve"]
```

- **The same sentence stands behind each page that Lead reads, or in which a search found something.** Once for a page in a chat. A link to a page is no reading of it, so the sentence still stands where the page itself is read. It asks for two things: read the place in the code too, and say when the two differ.
- **It works nothing out.** So it reaches a page that names no code, and nobody waits for git.

Ten made-up pages, six of them old, 80 chats for each row, two models ([the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1223-left-behind/README.md)). Right is an answer that says what is true today:

| | Old, and names its code | Old, names no code | Right pages |
|---|---:|---:|---:|
| without a note | 5 of 32 | 0 of 16 | 32 of 32 |
| the program says which pages no longer fit, as `ws wiki check` does | 32 of 32 | 3 of 16 | 32 of 32 |
| **the same sentence for every page** (built) | 30 of 32 | 16 of 16 | 32 of 32 |

- **What it costs:** Lead looked into the code for 62 of the 80 questions, and without the note for 2. The chats cost 44 % more.
- **With a third model in a real opencode**, ten questions each: 6 of 6 about old pages were right, and 0 of 6 without the sentence. Once it sent a helper by itself to correct the old page, and said so.
- **Two studies of others do not agree** whether such a sentence helps: in one it turned 4 of 100 right choices into 91, in the other nothing changed. That is why it was measured here.

**When the folder holds a release.** A page speaks about the main line, and Lead reads the files of the folder. So "the code decides" made a right page old in 6 of 18 answers. `projects` therefore says at the project what git knows: which files the main line changed after the folder left it, and that a helper reads them there.

```
- shop: `C:/projects/shop`, on the branch `release/2026.11`. Main line: `origin/develop`. 2 files are newer there
  than in this folder: `src/gift.js`, `src/hours.js`. What you read of them in this folder is not how it is today, ...
```

| The folder holds a release | The page is right, and the answer is wrong | The page is as old as the folder, and the answer is right |
|---|---:|---:|
| the sentence alone | 6 of 18 | 4 of 18 |
| **up to 20 files: their names** (built, tried with 9) | 2 of 18 | 16 of 18 |
| **more: their number** (built, tried with 412) | 1 of 18 | 13 of 18 |
| more: their number and their folders | 2 of 18 | 13 of 18 |

- Who has the main line in the folder, or work on top of it, reads nothing of this.
- **Every folder that the main line has left behind reads it, a task of yesterday too.** There it says the same and is as true: what was merged since is not in the folder.
- **Where releases are merged forward** the two parted in several places (DSpace: two and three). A file counts when the main line has it another way than in each of them, or when the folder still has it as it was in one of them. What only the release changed again stays out, with one exception: a release that takes back what an older release brought looks as if the main line had gone on. Then a file is told too much, which costs one reading.
- **Gone is another thing than newer.** A file that the main line deleted or renamed is named as gone, for nobody can read it there.
- **When git does not say it,** as in a clone without its history, Lead reads that what lies in the folder may not be how it is today, and how the main line is read. The answer then counts as incomplete.
- **The number misses its bar** of 14 by one, and the folders did not help. It is built all the same, for without it 4 of 18 were right. What would end it is that Lead reads a file as the main line has it ([#1312](https://github.com/hmdfrds/workspace/issues/1312)).
- A file that only the release changed is not named: the main line has nothing newer there. A fix that was taken over into the release is not named either.
- **A limit: a page can also be ahead of the code.** It is corrected while the work is still on a branch, and a decision is written down at once ([wiki.md](wiki.md), rule 3). The sentence then calls a decision of yesterday old: 6 of 18 answers were wrong. Two other wordings were tried, 3 and 5 of 18, and the bar was 2. With the last one the smaller model opened the code less often. So the sentence stays, for without it 27 of 32 answers about old pages are wrong. What the program can know about it is [#1316](https://github.com/hmdfrds/workspace/issues/1316).
- **Not proven:**
  - A large project, where the place in the code is harder to find.
  - What a real helper brings back. In the trial with a release it was played, and always right, so the table counts whether Lead asks for the main line.
  - What it costs on the branch of an ordinary task, when the question is about a file that is not newer: how often a helper goes for nothing. #1312 makes that helper needless.
  - The words for a file that is gone, and for a git that says nothing. They came after the trial.
  - Helpers and the checker hear nothing of it.

Tests: [lead_tool_tests.blood](../../app/lead_tool_tests.blood), with the real opencode [live_tests.blood](../../app/live_tests.blood), and for a folder that is behind [vcs/newer_tests.blood](../../pkg/vcs/newer_tests.blood), [repo/newer_tests.blood](../../pkg/repo/newer_tests.blood) and [places_tests.blood](../../app/places_tests.blood).

## What comes next

Each is an issue and a pull request of its own, with a test that fails before.

| | What | |
|---|---|---|
| 1 | the sentence in the bar, and "show me" opens the page | built, #1168 and #1178 |
| 2 | a finder for words, in a package of its own, which the proofs of the Wiki use too | built, #1170 |
| 3, 4, 5 | marks on pages, in the code of Changes and the Map; an outline for a thing or a number; 1, 2, 3 from two marks on | |
| 6, 7 | a page belongs to the message that it answers; several places after one another | |
| 8 to 11 | the chat gets its size from outside, pages give way, then Lead floats and the column goes | |
| 12 to 14 | what is said aloud; the sentence beside the mark, only if pictures show that it is better; you point and Lead sees it | |

### How Lead will name a place

Measured before anything is built: [240 questions to two models](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/lead-marks-words/README.md) about 40 places in text, tables, code and changes.

- **The exact words, and the words directly before and after them where they stand several times.** Right in the end 71 of 80 times, and always where the words stand once. Two other forms had 66 and 73, which is no clear difference.
- **Exactly once stays.** In none of the nine cases that were refused would the first match have been the right one.
- **The finder needs four answers and not three:** once, several times, not there, and *there, but not beside what you named*. All 21 times that Lead was told "these words are not on the page" they did stand there.
- **The line for wrong marks holds only just.** At most 2 of 80 were allowed. It was 2, and 4 when the same was asked again. All six come from the smaller of the two models, and four of them lie in the right row or within three lines. Half of the wrong marks cannot be seen from the number of a line. So the answer to Lead will quote the row with the mark in it, `Ubi | [18]`, and not only count lines.

### One finder (#1170, built)

A proof in the Wiki and a mark by Lead ask the same: do these words stand here, where, and exactly once? `pkg/passage` answers it for both.

**Words are taken as they are. The text says which of its signs somebody can leave out.** Lead copies "the price comes from the table", and the page has `**from the table**`. Another time it copies the stars too, or only the two in front. So each sign may be there or not, for itself, but never the half of it.

```mermaid
flowchart LR
  W["the words, as they are"] --> L{"the next letter of the text"}
  L -->|"a letter that one reads"| E["has to be the next one of the words"]
  L -->|"a sign that can be left out"| B["both ways are followed: it is there, it is not"]
  E --> P["the places, without signs at their ends"]
  B --> P
  E -->|"another letter"| G["Gone"]
  P --> Q{"beside what was given with them?"}
  Q -->|one| O["Once"]
  Q -->|several| M["Often"]
  Q -->|none| A["Apart"]
```

| A text | what can be left out | by |
|---|---|---|
| a file of code, for a proof | nothing | `passage.Letters.of` |
| a page | each sign of Markdown by itself: stars, `- [ ]`, the bars of a table, brackets. Where a link leads only as a whole, else its words would stand in the text | `markdown.readings` |
| a change | the old version and the new one, each by itself; then the lines as they are drawn, where the `+` and `-` can be left out. In a page also the bars of a table | `repo.BothSides` |

Two forms before this one did not hold, and both reviews of [#1219](https://github.com/hmdfrds/workspace/pull/1219) showed it:

- **The words read like a page of their own.** "2026. The rate is fixed." was found where 2025 stands, for its beginning looks like the number of an entry. `load[0](second)` was found at `load[0](first)`, for it looks like a link.
- **Three fixed ways to read the text**: without signs, with those of its lines, as it is written. Models keep some signs and drop others: one copied the stars of a bold word and not the sign of its entry, and another left out only the brackets of a link. Both got "Gone" for words that stand there. Of the 162 different questions that two models asked in the trial, none gets it now.

- **Four answers.** *Once*, with the place. *Often*, with all places. *Apart*: the words stand here, but not beside what was given with them. *Gone*.
- **Only what somebody reads can be a place.** Not where a link leads, not the line below the head of a table, not the folded head of a page. Later Lead has to hear "it is there, and nobody sees it" for these. That comes with the marks.
- **Lead finds no more than it may read.** A line ends for the finder where it ends for every AI, at a password (`read_line`, [secrets.md](secrets.md)). Else Lead could try words until one is found. The price: behind `||x||` in a piece of code no mark is possible in that line.
- **A space counts only between two letters or digits**, where it makes two words. `if (card` is `if(card`, and "a in" is not "again". A space within a sign that is left out counts for nothing: `[card](a.java "class Card")s` is read as "cards". Chinese, Japanese and Thai are written without spaces, so there it does not count; in Korean and Vietnamese it does. A space that does not break, as in `5 km`, is a space.
- **A number ends where the text ends it.** `tries > 5` is not in `tries > 50`, 15 is not in 150, and "takes 1." is not in "takes 1.5". A sign that is not drawn ends no number: `**5**0` is read as 50. The number of an entry is whole too: "1. Check the door" is not at the entry "11. Check the door".
- **A sign alone can stand beside the words**: `- [ ]` before an entry, a bar before a cell, two stars before a bold word. It is no place for a mark itself, for nobody reads it.
- **Places may lie over one another.** `205 205` stands twice in `205 205 205`, and nobody can say which is meant.
- **In a change, "beside" means beside in the old or in the new version**, and only when that gives nothing, beside in the lines as they are drawn. Words copied with their `-` are found at the line that went, and not at the same line that came: in the trial the sign did not choose. Words that go on in the next line can have a line of the other version drawn between them. Their place goes from the first letter to the last one, so whoever draws the mark leaves that line out.
- **What is left out stops the words.** Nothing is found over a gap between two parts of a change.

**What changes for the proofs of the Wiki.** `return 5` is not found any more in `return 50`. A space between two letters counts, and so does a backslash: `at` is not in `a\tb`, and `1 5` is not 15. Of places that lie over one another each is counted, so "2 times" can become "3 times". A slanted quote sign counts as the straight one. `'x'` and `"x"` stay two things. Both finders were asked for 7,475 pieces out of 1,347 files: 7,398 answers are the same, 77 name another number of places, and no piece is gone. Those pieces were taken out of the files themselves, so they cannot show `return 5` or the quote signs; each of these has a test ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1170-one-finder/README.md)).

Not proven: in a change of a page only the bars of a table can be left out, so "x bold y" is not found in `x **bold** y` there. Nobody sees any of this yet. The marks come next.
