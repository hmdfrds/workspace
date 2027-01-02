# Lead shows, says and points

Lead opens a page over yours, and when you asked a question, its answer stands above the page in one sentence. Later it also marks what it means, takes you through several places, and floats in a corner instead of taking a column (#516).

![The sentence above the page](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/1168-after.png?raw=true)

How it was decided: [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/lead-overlay/round-1.md), ten seats, 28 proposals, a debate and a critic. It follows #35 ("the ai can play around the visualization and highlight it in realtime") and #528, which made the visit with its way back ([architecture.md](architecture.md), "Show, and back").

## The rules of all of it

- **Lead never draws.** It names a page, words on it, and one sentence. The page finds the words and marks them while it draws them. So there are no coordinates that are wrong after the next letter, and a new page or a new form costs one answer in one place.
- **Nothing of yours is touched.** What Lead shows lies over your page. Back, Esc or the first letter brings yours back.
- **Exactly once, or no mark.** A mark at a wrong place is worse than none. Lead hears which words were not found, and you see it in the bar.
- **You lead.** Lead goes on by itself and asks for nothing, and it stops as soon as you take over.

## The sentence (#1168, built)

`show_answer` takes an address and `answer`: one line of at most 120 letters. `show` takes an address alone.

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
  R --> L["neither: a link is enough"]
```

- **The rule stands where it is needed, and not in the long text.** `lead_tool.blood` puts it beside each of your messages and behind what Lead has read for you. In the long text it was forgotten: after some reading the wish lies far behind.
- **Nothing is asked for twice.** When Lead has called `show` or `show_answer` for your message, nothing asks for it again, also when nothing was opened: the window's answer says why, and what Lead does then. A helper's report is no message of yours: nothing stands behind it, nor behind what Lead reads because of it. So the page that you read by then stays.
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

## Who changed it (#1217, built)

On a day with a dangerous change the smaller model told the person in 7 of 30 chats that nobody had changed anything. It had asked the history of the pages, and never `changes`. The program keeps two lists, and each of them was silent about the other.

```mermaid
flowchart LR
  Q["who changed it? show me"] --> H["the history: pages, tasks, days"]
  Q --> C["changes: what came into the code"]
  H -. "Commits of the projects are not in it: ws changes" .-> C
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

**An older change is asked for with its time (#1146).** What came today stays in the list until tomorrow, also after a look (#1136). What came before the day on which you looked last is not new, so "who changed it on Monday?" found nothing in it. `changes` now always takes a time: `new`, `yesterday`, `week` or `months` ([changes.md](changes.md), section 8). Before that the smaller model told the person in 18 of 18 chats that it found nothing (#1217). Asked for something older, both models now named the right change in 48 of 48 chats, before in 12 ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1146-since-when/README.md)).

A sentence that sends Lead to `about` for older changes is not in the program. It was tried twice. In round 7 two of six could not say when the rates were changed. In #1146 it made the last change of an old file known in 16 of 16 and not 11, and it drew "when did the rates change?" from the page to the code in 15 of 16 and not 7.

What falls short, and what is not proven:

- The bar for the last row of the first table was "never", and round 6 missed it. The words went in because no sum of round 6 is worse. In round 8 one is: the right page or task was on the screen 22 times of 24, and 23 times before. The two that stayed closed were answered rightly in the chat. The 2 of round 6 are one request in which Haiku read the sentence and did not follow it. Between its 2 and the 0 of round 8 may be luck. Rounds 1, 2, 4 and 5, and the eight untouched requests after round 3, missed their bar with new words as well; the record has each of them.
- Two rules speak of one question: who changed something is asked of `changes` first, and for a page or a task of `history`. For the rates Haiku asked `changes` in 5 of 6, and then opened the right page each time. In round 7 that cost two of them the date.
- Lead believes an old page of the wiki ([#1223](https://github.com/hmdfrds/workspace/issues/1223)).
- One small made-up shop, two models of one maker, in the program `claude` and not in opencode, each request alone.

Tests: [story_tests.blood](../../pkg/history/story_tests.blood), [told_tests.blood](../../pkg/changes/told_tests.blood), [assistant_tests.blood](../../app/assistant_tests.blood).

## What comes next

Each is an issue and a pull request of its own, with a test that fails before.

| | What | |
|---|---|---|
| 1 | the sentence in the bar, and "show me" opens the page | built, #1168 and #1178 |
| 2 | a finder for words, in a package of its own, which the proofs of the Wiki use too | |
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
