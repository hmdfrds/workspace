# Brainstorming

A person and an agent work out the solution to a software problem together. One sentence is enough to begin, and there can be many brainstorms side by side, each left for weeks (#1083, Firda's yes of 1 January 2027). This page says how it is built and changes with the code.

What the screen shows is decided: [the drawing, and where each part of it comes from](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/drawings/brainstorming/proven-parts).
Why it is built this way, with everything that was tried and left out: [council 2](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/brainstorming/council-2.md). Where each earlier finding went: [what we know](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/brainstorming/what-we-know.md).

**In one sentence:** a brainstorm is one file that holds only what was said and what was handed in, and everything else is worked out from it at each look.

**Built so far: the record with its rules and its keeper, the tools of its agent, the page for everybody else, and the first screen with its questions, its answers and what was shown.** The program has no way to it yet, for it comes with the agent. No agent has the tools yet. [The order](#the-order) says what comes next.

```mermaid
flowchart TB
  P["the person, in the window"] -->|"what a person can do · person.blood"| K
  A["the agent of this brainstorm"] -->|"its tools · tools.blood"| H["what an agent can hand in · hand_in.blood"]
  H --> K
  K["keeper.blood<br>the only one that writes"] <--> F[("Brainstorms/20270101-101500.json")]
  F --> R["record.blood<br>what was said and handed in"]
  R --> W["rests · table · stand<br>worked out at each look, never kept"]
  W --> S["what the person sees"]
  W --> T["told.blood<br>the page, for its agent and for others"]
  T -->|"with what it is asked"| A
  T -->|"ws brainstorms"| L["Lead, other AIs, a terminal"]
```

## The file

`Brainstorms/20270101-101500.json`. Its name is the time at which it was begun, as with a task, and never changes.

- **What the person said is only added to**, never written over: the problem, each answer, each decision with its reason.
- **Eight kinds of entries:** a question, a word from a larger brainstorm, a cause, a way, a line of the table, an advice, a shown piece, a part. Each line of the AI names in `on` the words of the person that it rests on, and in `free` those that it does not.
- **Each entry has two numbers:** the change that gave it its words (`made`), and the last change that its author had read (`seen`). Every change of the file has the next number, and a number is never used twice.
- **The first line is a seal over the text below it.** So a file that another program wrote in, a damaged one and one of a later version are each known for what they are. Nothing is taken from them as the person's word, and nothing is written over them.
- **A file from last month is always read.** From the day on which a person can begin one in the program, every key that comes later has a default, `first.json` is never written again, and every later version has to read it.

## What has to be looked at again

*A line is marked when a word of the person that it rests on, or a line directly below it, is no longer as its author knew it.*

```mermaid
flowchart BT
  A["a1 advice: take w1"] --> W1["w1 ask the server"]
  A --> R["r1 a lost card works for …"]
  R --> W1
  W1 --> C["c1 a cause"]
  R -.->|"said by the agent"| Q["q1 how soon? <b>the person's words</b>"]
  A & R & W1 & C --> P["the problem <b>the person's words</b>"]
```

- **What its kind says, nobody has to say** (the solid lines): a way stands on the causes, a line of the table on its ways, an advice on its way and on the table, a shown piece on its way, and everything on the problem.
- **Which answers a line rests on, the agent says** (the dotted one), and it is asked in one way only: behind the finished page, from the side of the answers ("which lines rest on q1?"), for all at once.
- **What nobody has said yet counts as resting on it,** and stands on the page of the agent like that: each new line rests on every answer until the agent has said on which. So an answer that the agent does not speak of makes a mark too many and never one too few, and a small model takes out of a full list better than it fills an empty one. A line that is missing in the list of an answer it does speak of is another thing: that is a no, and can be a wrong one (the weakest place, below).
- A later list adds reasons and takes none away. It says nothing of a line or a question that was written after its author had read the page.
- A line that is written anew has to say all of it anew. When a question is asked otherwise, a line that was free of it has to say that anew, and every other line that was there stands on it and is marked.
- It goes one step up at a time. When an answer changes, its lines are looked at. Only when one of them is written anew, the lines above that one are.
- It is worked out from two numbers and never kept. So nobody has to clear a mark, and after a crash there is nothing to repair. Put the answer back, and the mark is gone.
- A question that waits counts as what the agent said it takes meanwhile. When the person answers otherwise, the lines that were written on that guess are marked.
- A word of which every line was said not to rest on it marks every line when it changes, for that can hardly be right of something that the person said.

**Where this is another rule than council 2 had, and why**

| Council 2 | Now | What was measured |
|---|---|---|
| each line names its reasons in its own hand-in | nobody asks there; all are asked for at once, behind the finished page | Claude Haiku named 70 of 138 the first way, and 177 of 207 the second |
| a reason that is missing is silent | what nobody has said counts as resting on it | it stays marked until somebody says so |
| a mark goes through every line down to the words of the person | one step: the line's own answers, and the lines directly below it | of the lines that the change does not touch the long way marked 52 %, one step 29 %. It lost 2 of 117 that are due |

The council refused one step for a good reason: a line then named only some answers and reached the others through the line below it. Now every line is asked about every answer, so nothing has to be reached through another one. When the line below "still holds", it reads as it did, and so does what stands on it; the core of rust-analyzer stops there in the same way ([Salsa, "Backdating"](https://salsa-rs.github.io/salsa/reference/algorithm.html)). When it is written anew, what stands on it is marked. So the box "over several steps" of #1083 holds, one step at a time.

**What a small model makes of it.** The model worked with this very core through a door of the trial, and not yet through opencode as council 2 had asked; that comes with step 2. In 24 conversations of Claude Haiku one answer was changed afterwards: 108 lines were due, 96 were marked by the rule, 7 more were found by the agent that looked at every line, and 5 were missed, in 3 conversations. Claude Sonnet, 8 conversations, missed both bars of the end: of 36 due lines 31 were marked, 1 more was found and 4 were missed, in 3 of the 8. That is a small number of conversations, but it says that a larger model does not make up for a mark that is missing. Sonnet also named too few reasons, 63 of 69 (91 %). The bars were written down before the first run ([the trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/brainstorm-language)):

| Bar | Came out with Haiku |
|---|---|
| 19 of 20 reasons named | **missed**: 17 of 20. The other forms that council 2 had named, lists in one call and one flat text, were not built, so whether one of them does better is not known. What was seen: how and when the page asks moved Haiku from 51 to 86 of 100, and Sonnet stayed at about 90 in each way it was tried |
| no more than 1 in 20 due lines missed at the end | kept: 5 of 108. Without the order to look at every line it is 9, so the order stays, at the end of the page |
| in no more than 1 of 10 conversations | **missed**: 3 of 24. So step 4 puts the sentence beside the warning that council 2 set for this case: "lines that do not name it may be wrong too" |

**Its weakest place:** a reason that the agent denies, also by leaving the line out of the list. Then the line stays quiet when that answer changes. No rule can find that. So the page tells the agent to look at every line whenever something is new, and shows the person below each line which of their answers it rests on. An answer that nobody gave yet has no words to show; when a mark comes because of it, the warning names it (4).

## Two doors

The person and the agent have two sets of commands that share no word. What the agent can hand in has **no field for an answer or a decision**, so none can speak for the person.

- One call gives one entry. A bad one is refused with a sentence that says what to do, and takes no other one with it.
- The same call twice is one entry, for a server takes broken work up again by itself. The same press twice is one too, for the disk cannot always say whether it has the first.
- **Each press of the person says which page stood on the screen.** It counts for that and for nothing that came after it: a way that was written anew meanwhile is not chosen, a reason of the AI that the person has not read is not theirs, and "It stands" settles no line that nobody had seen. What it is about it brings along: an answer the words of its question, for it can take minutes to type, a reason and a task their way, and "Put the answer back" what the warning said.
- **A question says first whether it is one of fact or a choice** (`kind`), and only then what happens when the person leaves it to the agent (`left`): for a fact what would show the answer, for a choice what the agent takes. See "Fact or choice".
- Every answer carries the number of the page, what is still marked, and what the person said meanwhile. That is so for a call that cannot be read, too: it goes the same way as the others.
- **The agent gets the page whole,** as Lead gets a long answer (#1181, [architecture.md](architecture.md), "The door"). Above 32,000 bytes the plugin puts it into a file, which the agent reads with the tools that it has for the projects, and shows the end of the page beside its beginning: what the agent has to do stands there. The files of the ten problems have at most 13.7 KB (council 2, 3.1), so a page above the limit is tried by itself. Council 2 cut it into pieces, for an answer of the door had 8,192 bytes then. That limit is gone, and to find one fact in a page of 200 KB parts cost 35 times as much as a file. What it costs to go through every line was not measured, in neither way. Such a file is as old as the page in a conversation is: what the person says meanwhile comes back with the next hand-in, for each names the number of the page that was read.
- After Stop nothing is taken until the person wants something new: a word to the agent, or the last answer to what it had asked before. From then on it works until the next Stop, also while a new question of its own waits.
- When an old version goes back, no name such as `q3` is ever given to another entry, for a part names the entries of its whole.

### Fact or choice

How the import of last night ended is so already, whatever anybody would like. An agent that says "I take: it stopped" there writes an invented fact onto the page as soon as the person presses "You decide". Council 2 had two keys for the two cases, `finds` and `takes`, one of them empty. A real model (DeepSeek V4.1 Flash through opencode, 2 January 2027) filled in `takes` each time. So other forms were tried with the first turn of the same three problems, and a judge that saw neither the form nor the two keys said of each question what it is ([the trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/brainstorm-real-model)):

| What the model is asked for | Questions of fact that it guessed | that have ready answers |
|---|---|---|
| `finds` and `takes`, as council 2 had it | 10 of 10 | 10 of 10 |
| the same two keys, which say what a fact is and that none is guessed | 5 of 17 | 9 of 17 |
| `kind` first, then the ready answers, then `left` | 0 of 22 | 0 of 22 |
| the same, and words that ask for one thing and for ready answers | 3 of 22 | 22 of 22 |
| the same, and for a fact "nothing that you assume until then" | 3 of 34 | 30 of 34 |
| **the same, and no ready answers while nobody knows why**, as the program has it now | **1 of 31** | **25 of 31** |

A model writes the keys in their order, so what it has said first binds what it says next. The bars were written before each run. The last two forms were also tried with three problems that no form was written with. For the last one:

| Bar | Came out |
|---|---|
| no more than 1 in 10 facts is guessed | 1 of 31 |
| no more than 1 in 10 choices is called a fact | 1 of 12 |
| 9 of 10 calls are taken | 67 of 68 |
| 2 of 3 facts have ready answers, where the cause is not the question | 16 of 17 |
| 3 of 4 questions ask one thing | **missed**, 30 of 44 |
| 2 of 3 facts have no ready answers while nobody knows why | **missed**, 5 of 14 |

These are few questions of one model. **The two misses are about how to ask well**, and words at a key do not carry that: they go into the file of the agent, with these two bars for its trial ("The order", 2). **What the program cannot see:** a question of fact that the model calls a choice. It takes a ready answer there, and the page shows it as what the AI takes, before anybody presses. Two of the guesses before came after a refusal that named only ready answers; now it also says that the question may be one of fact. What is refused: a question that leaves `left` empty, a choice that would take something that is none of its ready answers, and a fact that has one of them in `left`, as all ten guesses of the first form had.

The same model went through a page of 34,860 bytes three times and named 12 of 12 lines that rest on the answer, and none of the 48 others.

`first.json` was written anew for this, and for the last time: nobody can begin a brainstorm in the program yet, so no file of a person has the old keys.

## Who writes

One keeper. It reads the newest file, applies one deed of the person or everything that waits from the agent, and writes only while the file is still the one it read (`files.replace_seen`). When somebody was quicker it reads and applies again. No two texts are ever joined. What was handed in together is one write and one line in the history, which hears whether the person or the AI did it. It hears of each change once, also when the disk would not say whether it has it: that one is told as not sure, and the next look at the file settles it ([saving.md](saving.md#how-it-works-now)).

**A look at all of them reads one file a step, and a press goes in between** ([saving.md](saving.md), #1158). Two answers come of it. The first comes at once: the open page, and after a start the words that were typed and not given. So nobody waits for the files of the others. Whoever opens another one while a look goes on gets its page by itself, also at once. The second has the list. What the keeper itself wrote meanwhile it reads once more at the end, for the look may have read those files before that, and its answer comes behind theirs: an older state never goes over a newer one.

A part is a file of its own and holds a copy of each word of the person that it is said to rest on. Of a word of which nobody has said it yet it hears nothing: the part is marked in the whole meanwhile. A word that the whole takes back, also because an old version of it went back, is taken back in the part. The keeper compares them after each write of the whole and once at the start, so a loss of power between two files only makes a word arrive later.

## A press, before the disk has answered

One flush can take seconds ([saving.md](saving.md)), and the window never waits for one. So a press on a brainstorm stands on the screen at once: the window applies it with the same function as the keeper (`did` in `person.blood`), to the page as it has it. Then the keeper applies it to the newest file, and what the file says counts.

```mermaid
sequenceDiagram
  participant P as the person
  participant W as the window
  participant K as the keeper
  P->>W: answers question 1, and then question 2
  W->>W: shows the page with both
  W->>K: answer 1, with the page that the person saw
  Note over K: the agent has handed in meanwhile
  K->>W: the page as the file holds it
  W->>K: answer 2, and the same again
  W->>W: shows it, with every press that still has no answer
```

- **Each press says which page the person saw**, and that is always the last one from the disk. A number that the window makes up for its own page can belong to a change of the agent. The words carry it from the moment of the press (`Press` in `given.blood`), and so does the name of their brainstorm. So a press that waits for the vault goes where it was made, whichever brainstorm is open by then.
- **The presses of a brainstorm stand in one line, and one is out at a time** (`State.sent`). The next one goes when the disk has answered. So they come to the file in the order in which they were made, and an older answer never goes over a newer one.
- **The words are saved before the press goes,** and the press stands beside them in `unsent.json`. What nobody heard of before the power was lost goes into the line again at the next start. "You decide", "Put away" and Stop have no words and are not kept, so the window waits for them before it closes (`State.saving`).
- **A press that is refused gives its words back** into their field, with the reason. When the question reads otherwise by now, the person sees the new words first and presses once more.
- **Only the beginning of a brainstorm waits.** Until the file is there the button is busy, and the sentence stands there to be read.
- **Each press has a moment of its own, and the record keeps those that it has taken** (`presses` in `record.blood`, `pressed` in `person.blood`). It is the time in milliseconds, and always later than every one before it in that brainstorm. So a press that is given twice counts once, whatever was said in between, and the same words pressed twice are two. Stripe does it with a key for each request: "if a connection error occurs, you can safely repeat the request without risk of creating a second object or performing the update twice" ([Idempotent requests](https://docs.stripe.com/api/idempotent_requests), read on 2 January 2027).
- **When the disk cannot say whether it has a press,** the very same press is given again with the next look, by itself, and everything behind it waits. Its words stay on the page and do not go back into their field, and a line says that the disk is asked again. As long as nobody can read the file, nobody says that nothing was taken.
- **A new brainstorm is known by the moment of its press too.** Begun once more it is the one that is there, also when the agent has written in it since.
- **An older press never goes over a newer one.** In the line they stand in their order. Only what was pressed the last time can be too late, when `unsent.json` could not be read at the start. An answer and the problem are refused then ("You have said something else here since"), and the words wait.
- **A number that only the window gave is used for nothing.** A decision of their own can be changed as soon as the disk has it, for by then its number can belong to another one.

  Two other rules were built first, and went. At first the words went back into the field at once, and the person was asked to press once more. That put one press into two places. Then a press was known by the page that was seen and its words, and "yes, no, yes" in one go ended as "no". Three reviews of #1274 found words that were lost or stood there twice because of that. So this rule was not chosen by several agents beforehand, as a new kind of data usually is: two others were built and broken by readers who had not written them, and a fifth reader followed this one through the keeper, the line, a restart, a clock that was set back and an old version, and found no press that is lost or counts twice.
- **What has just come under the hand takes no press for half a second** (`came.blood`). After an answer the next question stands where the last one stood, and after "Throw away" and "Put away" the next text or piece comes up to the same place. A second click or Enter would answer, throw away or put away what nobody has read. A press that comes soon after such a one counts as little, for somebody clicks on. Whoever types in the field has read the question, and their words go at once. Chromium holds its own questions back in the same way, for as long as a double click may take, and with keys too: "Unintended if the user has been interacting with short intervals" ([default_input_protection_policy.cc](https://chromium.googlesource.com/chromium/src/+/main/ui/views/input_protection/default_input_protection_policy.cc), read on 2 January 2027). It counts for each question that comes into sight: the next one, one that somebody opened with little room, one whose words the agent changed, and one that comes back because its answer does not fit any more. It is worked out from the time of the turn, for a timer can get lost.
- **A key that is held is one press** (`State.held`, and for the fields `pkg/editor/editor.blood`). By its first repeat the next question stands there, and Windows gives that one after a quarter of a second to a whole one ([SystemParametersInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfoa), SPI_GETKEYBOARDDELAY), so no wait would be right for it. Windows marks each repeat. The program says it to the page with every input, as it says the time, and then no digit, no Enter on a button and no Esc does anything there. Chromium counts a repeat as no press of its own there too.
- **Which question stands at the side is worked out at each look** and kept nowhere (`asked` in `brainstorm.blood`). Only what the person did is kept: opened this one, or closed the side. So the side never says that nothing is open while new questions wait.
- **Words that come back never take the keys from somebody who is typing.** They are in their field again, and the reason says for which question they are.
- **Why something was not done stands above every part of the screen.** With little room only one part is there, and the reason belongs to whichever it is. Each reason is kept by itself where it comes from, that of refused words with the words, and all that are so now are worked out into that one line (`State.report`). So none writes over another or hides in it, and each goes with what it is about: when its words are pressed once more, deleted or thrown away, and when its question is left to the AI. When it is about something that is not on the screen, it says what.
- Figma shows a change before its server has it in the same way: "Property changes on the client are always applied immediately instead of waiting for acknowledgement from the server" ([figma.com, "How Figma's multiplayer technology works", 16 October 2019](https://www.figma.com/blog/how-figmas-multiplayer-technology-works/)).

## The screen and the drawing

Each part of the screen has its source in [the drawing](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/drawings/brainstorming/proven-parts). On 2 January 2027 a reader who had not built it held the first screen against its 93 parts and against every finding of the research. Of these parts 19 were as drawn, 48 belong to a later step that names them, 4 had a reason here, and **22 were otherwise without one**. So they were built as drawn, and what stays otherwise stands here with its reason.

| Otherwise than drawn | Why |
|---|---|
| Ctrl+Enter also gives the first sentence and a changed problem, and the spoken name of the button says so | They are fields for several lines too, and one rule for all of them is easier to keep. GitHub does it at every comment ([keyboard shortcuts](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts), read on 2 January 2027) |
| "Answer" is not off while the field is empty. A press leads to the field, as "Start" does in the drawing | "Disabled buttons have poor contrast and can confuse some users, so avoid them if possible" ([GOV.UK Design System](https://design-system.service.gov.uk/components/button/), read on 2 January 2027) |
| 1 to 5 and not 1 to 4 | A question can have five ready answers |
| After a button the side has the keys, so the digits go on. After typed words the next field has them | In the drawing nobody gives the keys to a field, and whoever works without a mouse would have to look for it |
| What the words are about stands above the field with "Remove", and not in it | The record keeps which piece is meant. A name inside the words could be changed or cut by a letter, and then it means nothing |
| What was told last scrolls from the sixth row on | A long remark would take the page away, which stands above it |
| Words that can be pressed begin 4 points after the text above them | Under the mouse every part has a ground (parts.md), and it must not begin at the first letter (`look.LINE_PAD`). Blood lets nothing stand out of its column: it takes negative spacing away (`pkg/ui/view_ergonomics_tests.blood:535`, 0.0.28) |
| A title takes two lines in the list | The drawing ends one after 60 letters, which are two lines here. The line above the page has more of it, and the page all of a title |
| "Nothing is drawn yet" in place of "The AI is drawing" | No agent is at work before the second half of 2. Then the words of the drawing come |
| "Found" beside You, AI and Open | The agent can look up what was left open (`found`, council 2), and that is neither a choice of the AI nor open |
| "Taken back" at an answer, "From" and the name of the larger one, without a number | The record knows both (`from_above`), and the drawing has no example. The numbers belong to the questions of this one |
| "This brainstorm is not there any more.", "The AI took question 2 back.", "Cannot be read" | Something the person had before their eyes is gone, and it says so: "Communicate System Status" ([NN/g, empty states](https://www.nngroup.com/articles/empty-state-interface-design/), as in the drawing at "Nothing here yet") |

## Typed, and not given yet

Every field of every brainstorm can hold half a sentence, and all of them are there after a restart. They lie in `unsent.json` in the folder of the workspace. Not in `Brainstorms`: nobody gave these words yet, so the history and other programs hear nothing of them, as with `draft.json` of the chat.

- **One file for all fields.** A page has up to six kinds of them, and the last of them, "Tell the AI", is no other than the rest. The conversation (#516, its council, section 7) gives each conversation a file for its field. A brainstorm leaves that one empty, for two places would be two sets of rules for the fields of one page. What the council learnt about such a file holds here too:
- **One save is on its way at a time,** and the next one has the newest words. So a slow disk never has a row of old ones to write. A press leaves its words in the file until the disk has it.
- **Two halves of a password never come together.** Words that hold an unfinished one cannot be put behind others that hold one too. The person finishes or removes one first.
- **Words whose field is gone stay** (`left_over.blood`). Somebody writes half an answer and then lets the AI decide, or the AI takes the question back, or the whole brainstorm is thrown away by another program. They stand under "Typed and not sent", right below the problem, and go on into "Tell the AI" or begin a brainstorm, or are thrown away by a press. Slack keeps each message that was begun in such a list ("Drafts & sent", [Send, schedule, and draft messages](https://slack.com/help/articles/201457107)).
- **Esc closes what is open and never drops a word.** A problem or an answer that somebody began to change is open again after a restart. Only "Cancel" there takes the words away.
- **What the disk refuses goes into a second file** beside it, `unsent-copy.json` (#831). Both say when they were written, and the newer one counts. When the first could not even be read, the second says that too, and the next start puts both together.
- **Words that were not read yet are never written over.** The keeper writes nothing until the window has heard of them. What was typed meanwhile comes behind them.
- **What another program wrote there** goes beside (#864), and so does a damaged file.
- **No part of a password is in it** (#387): a half typed one leaves the words before it there. A press with one waits until the vault has given it a name.
- Pictures cannot be put into these fields yet. Council 2 (3.4, point 6) wants them. They come with the second half of step 3 ("The order"), for the window is who reads a picture from the clipboard.

## Files

```
pkg/brainstorm/
  record.blood     what a brainstorm is, and how it is written and read      \
  rests.blood      what rests on what, what has to be looked at again         |
  table.blood      good and bad, musts, causes, the advice, by today's answers|  the core: no disk, no network,
  stand.blood      where it stands, and whether its agent is wanted           |  no clock. A test holds it to that
  person.blood     what the person does                                       |  (app/borders_tests.blood)
  hand_in.blood    what an agent hands in, and every refusal                  |
  tools.blood      the tools of the agent, and what one request of it wants    |
  told.blood       the page for its agent and for others, and what comes back /

  brainstorm.blood what the window holds of it, and what each press and key does   \
  given.blood      what goes to the keeper and comes back, and the page meanwhile  |
  typed.blood      every text that is typed and not given                          |  the area, as every other one
  came.blood       what has just come under the hand, and takes no press yet       |
  draw.blood       what stands where by how much room there is                     |  (docs/STRUCTURE.md)
  list.blood, page.blood, questions.blood, decided.blood, shown.blood, left_over.blood
                   one part of the screen each                                     /
  keeper.blood     the only file with a right: it reads and writes the files, and knows the time
```

No part of the screen is built here: the button, the row and the card are those of `pkg/look/control.blood` ([parts.md](parts.md)), and the field with several lines is that of `pkg/editor/boxed.blood`, for every area (#969).

Arrows go downwards only: the area stands on the core, and the keeper does what its jobs say. In the core `told` and `tools` stand on the two doors, which do not know each other; these on `stand`, `table`, `rests`; and all on `record`.

| In plain words | Here |
|---|---|
| One reason to change for each file (S) | another rule for signs and musts changes `table.blood`, another word to the agent `told.blood`. The marks are in two places: `rests.blood` works them out, `hand_in.blood` keeps what the agent said of its reasons |
| Something new is added and not squeezed in (O) | a new kind is one more case in `Body`, and the compiler names every place that has to know it |
| Whoever works with an entry need not ask what it is (L) | every kind answers the same few questions: its letter, who spoke there, which ways and answers it speaks of, its name |
| Nobody is given more than it needs (I) | the agent's door does not know one deed of the person |
| The rules stand on nothing, and the outside stands on them (D) | the time comes in as a word, so the rules are tried in thousands of worlds without a disk or a clock |

**Where something new goes**

| New | One more | Who tells you what is missing |
|---|---|---|
| a kind of entry | case in `Body` and in `Give` | the compiler |
| a key in a kind | the key, **with a default** | `first.json`, and the test that takes each key away |
| something the person can do | case in `Deed` | the compiler |
| a way to show something | block in `pkg/editor/blocks.blood` | nothing changes here, for a shown piece is Markdown |
| a field to write in | case in `Field` | the compiler: what a press of it gives (`Typed.deed`), and where it lies (`State.field_id`) |
| a part of the page | a file with one function, and a line in `page` of `page.blood` | nobody: `draw_tests.blood` goes through the ten brainstorms of the drawing and looks for its words, and `parts_tests.blood` with Tab through everything that can be pressed (`desk.walked`) |

## The order

```mermaid
flowchart LR
  P1["1 the record<br>and its keeper"] --> P2["2 the agent's side"] --> P3["3 the first screen"]
  K["the conversation (#516)"] --> P3
  P3 --> P4["4 ways and decision"] --> P5["5 causes"]
  P4 --> P6["6 parts"] --> P7["7 the whole design"]
```

Each is whole by itself. Each tool of the agent comes with its part of the screen, so an agent cannot lead a brainstorm to a place where the person has nothing to press.

- **2** comes in two pull requests. The first has the tools, what the keeper answers to them, and reading for everybody. The second gives the tools to an agent in opencode, and needs to know whose each conversation is (#1228). The file of that agent says how to ask, and the two bars that the words at the keys missed are tried again with it ("Fact or choice").
- **Reading for everybody:** `ws brainstorms` and `ws brainstorms read NAME`, for a terminal, Lead and custom pages. They get every line that the agent gets, and none of what the agent is told to do: behind a Stop its page says "end your turn", and Lead would take that for itself. For the same reason "left to you" is "left to its agent" there, and what nobody has said yet is told as that and not as a reason. This is another way than council 2 had, which gave them the page of the agent.
- **2** also keeps every password out of the file, for everybody can read it: what an agent hands in with one in it is refused, with the words before it and never the password (council 2, 3.3). What the person types is emptied of them by the window, in 3.
- **2** has one tool more than council 2 had: `rests`, with which the agent says on which answers its lines rest.
- **3** comes in two pull requests. The first has the whole screen with its presses and typed words, tried by a hand and the keyboard in its tests, and nobody can come to it yet. The second brings it into the program and is the first that Firda can use. With it come files at the start, pictures in the fields, the menu, the history, a link, Search, and deleting as with a task. So does what needs an agent that is at work: the button Stop, and "The AI is working" where no question is open.
- **With that second half of 3 come also,** each found missing here on 2 January 2027:
  - **Sources open.** A place in the code opens there, another brainstorm opens here, and other words are only words. The same for material, which says what it is under the mouse. Only the program can open a file (`Out`), and checking a claim must not mean searching by hand.
  - **An agent that ended without an answer, or was cut off.** The page says which, and offers "Go on" (council 2, 3.4). Nobody waits for something that does not come.
  - **A file that somebody else wrote in** offers the last one that this program wrote, which the history keeps.
  - **Material that is no file:** a page, a task, a place on the Map.
- **Screens and diagrams as pieces.** A piece is Markdown and holds whatever a page of the wiki can show, so each new form comes to both at once. Diagrams take `.glide` with #350, and screens a page made by the AI, with #1153. Until then a diagram is a `board`. It goes with #350, and what was shown as one has to be turned into the new form there.
- **4** brings the warning, and beside it the sentence that other lines may be wrong too ("What has to be looked at again"). "Changed since you last saw it" stands in that warning, and "3 ways are ready. Nothing is chosen yet." comes with the ways, so both are of step 4 too. So is "It shows a way that is not taken." below a piece, which needs a decision first.
- **The conversation** with the agent is the one of #516. There is no second form of it here.
- **6** also lets a line rest on an answer in another brainstorm: the entry `taken` then names the address of that answer. What a whole no longer says is taken back in its part (`from_above`), and a word from a third one is not the whole's to take back.

## The seven questions of a design

1. **What kind of problem is it?** Keeping track of what a decision rests on, as requirements tools do with suspect links and build tools with what has to be built anew. It is no chat, and not two people in one document.
2. **What cannot move?** No AI ever changes a word of the person, whatever changes marks what rests on it, and a small model can do the agent's part.
3. **What would somebody throw out who did not know how we got here?** A page in Markdown that both write in. It was tried twice, and the agent's second write changed the person's answer without anybody noticing.
4. **What breaks it on the first day?** A model that does not name what its lines rest on. It was measured, and it did: see "What a small model makes of it".
5. **What would make it unnecessary?** A chat with one list of what the AI decided alone. One real problem is worked out both ways when the page is there, and that decides.
6. **Which states are hidden?** None is kept: each is one value that the record answers (`stand.blood`).
7. **What is the simplest that does it?** One file, two numbers for each entry, two sets of commands, one package. What was simpler failed one of the three things in 2.
