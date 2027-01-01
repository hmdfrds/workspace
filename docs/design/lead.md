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

"Show me what a parcel to Ubi costs" names no page. Lead found the table, answered in the chat and left it closed: 16 of 16 times with the smaller model. Now the page opens, with the answer above it.

```mermaid
flowchart LR
  W["your words"] --> R["each request to the AI"]
  N["beside your words, for the AI alone:<br>does this ask to see something?"] --> R
  B["behind what Lead has read:<br>did they ask to see something?"] --> R
  R --> S["show: a page that you named"]
  R --> A["show_answer: the page on which it stands,<br>and the answer above it"]
  R --> L["neither: a link is enough"]
```

- **The rule stands where it is needed, and not in the long text.** `lead_tool.blood` puts it beside each of your messages and behind what Lead has read. In the long text it was forgotten: after some reading the wish lies far behind.
- **You never see it, and it is not kept.** It is made for each request from what is in the chat. It stands always at the same places, so a request begins as the one before did, and the provider does not read everything anew.
- **Two commands, and no word that may be left out.** A model fills in what it may leave out: with the sentence as an extra, 7 of 28 pages asked for by name had an empty one above them, and with two commands none (round 7).
- **The wiki first.** Before Lead looks into the code, it searches the files in `Wiki/` for the words.

[Ten rounds and a last one](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1178-show-me), the bar written before each:

| The last one: 17 new requests | Claude Haiku | Claude Sonnet |
|---|---|---|
| asked about something, and the right page opened | 27 of 30 | 20 of 20 |
| asked for a page by its name: opened, with nothing above it | 3 of 3 | 2 of 2 |
| a plain question opened a page | 0 of 18 | 0 of 12 |
| an untrue sentence | 0 | 0 |

With the smaller model and harder requests 60 of 76 opened (round 10), which is less than the 9 in 10 that was asked for. The answers in the chat became shorter, 54 words in place of 61.5. For a page asked for by its name they became longer, 39.5 in place of 15.

What is not proven:

- All of it is one small made-up shop and two models of one maker, in the program `claude`. With opencode only the way of the two notes is tested, not what a model does with them.
- "Can cheese be sent back?" Twice of three times Haiku said that the wiki has nothing about it. It looked for the word and not for what cheese is.
- A helper's report is no message of yours, and nothing stands behind it.

Tests: [lead_tool_tests.blood](../../app/lead_tool_tests.blood), and with the real opencode [live_tests.blood](../../app/live_tests.blood).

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
