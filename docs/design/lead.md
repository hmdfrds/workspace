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

`show` takes an address and, if Lead has something to say, `say`: one line of at most 120 letters.

```mermaid
flowchart LR
  L["Lead, or ws show ADDRESS SENTENCE"] --> A{"more than 120 letters?"}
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
- **It answers a question, or it is not there.** Who asks for a page by its name sees the name already. Lead is told so in the description of the tool, and the long text for Lead stays as it was.

These words are the fifth ones. They were [tried with two models](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1168-say), the bar written before each round:

| What Lead was told | What came of it |
|---|---|
| "why you show it, or what to see there" | half of the smaller model's sentences: "The logins page, as you asked." |
| "Not which page it is, that they see" | the same, and two sentences that were not true |
| "Leave it out when they only asked for the page by its name" | right with Claude Sonnet, not with Haiku |
| an example of a useless sentence | Haiku took it for a model |
| **"Only when they asked a question: its answer …"** | on ten new requests 35 questions opened 14 pages, and 12 of these had a sentence. None was untrue, and 11 said more than the title. None of 14 pages asked for by name had one |

In these rounds the models got the rules for Lead without `AGENTS.md`, which opencode gives to every agent too. Asked again with both, on all 22 requests and 8 plain questions: all 11 pages for a question had a sentence, none of 20 asked for by name, the longest had 109 letters, and no plain question (0 of 24) opened a page.

What is not proven:

- Haiku opens hardly any page for a question (3 of 21, #1178), so almost all that is known about a sentence above an answer is known from Sonnet.
- Two of Sonnet's sentences say that the code does not do what the page above which they stand says. Both are right, and useful.
- All of it is one small made-up shop.
- The first picture of a long sentence in a window can have a row more than the next one: Blood guesses the width of words that it has not seen, and measures them for the next picture. No test sees that, for without a window nothing is measured.

Tests: [said_tests.blood](../../app/said_tests.blood), [commands_tests.blood](../../app/commands_tests.blood), [lead_tool_tests.blood](../../app/lead_tool_tests.blood).

## What comes next

Each is an issue and a pull request of its own, with a test that fails before.

| | What | |
|---|---|---|
| 1 | the sentence in the bar | built, #1168 |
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

A proof in the Wiki and a mark by Lead ask the same: do these words stand here, where, and exactly once? `pkg/passage` answers it for both, so the two can never disagree.

| It gets | from |
|---|---|
| the letters of a file, as code is read | `passage.Letters.of` |
| the letters of a page, without the stars and bars of Markdown | `markdown.letters_copied`, with the footnotes of the page |
| the letters of a change, once as the old version has them and once as the new one | `repo.BothSides` |

- **Four answers.** *Once*, with the place. *Often*, with all places. *Apart*: the words stand here, but not beside what was given with them. *Gone*.
- **A space counts only between two letters or digits**, where it makes two words. `if (card` is `if(card`, and "a in" is not "again". The proofs counted no space and the finder of the trial counted each. This one rule gives both the answers that they had ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1170-one-finder): 3,009 of 3,009 and 1,260 of 1,260 pieces of code, 4,541 of 4,560 phrases).
- **A number ends where the text ends it.** `tries > 5` is not in `tries > 50`, and 15 is not in 150.
- **Words that lie over one another are each a place.** `205 205` stands twice in `205 205 205`, and nobody can say which is meant.
- **In a change, "beside" means beside in the old or in the new version.** A new line that is drawn below an old one never stood beside it.
- **What is left out stops the words.** Nothing is found over a gap between two parts of a change.

Nobody sees any of this yet. The marks come next, and they use the same answers. Not proven: the numbers are from stand-ins in Python and from the texts of this project.
