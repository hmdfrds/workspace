# A Stop that holds: the deciding trial

[Workspace #1226](https://github.com/hmdfrds/workspace/issues/1226), step 0 of [round 1 on conversations](../../rounds/conversation/round-1.md). **It ran on GitHub on 2 January 2027. Stop holds in every round, so every order carries the number of the last Stop, as the round proposed. An order right after a start of opencode goes with `resume: false` (way B): sent at once, it can cost the cut work.** See "Results".

You press Stop. Does the AI stay silent, also when opencode dies, when the disk is slow, and when our window is closed? Round 1 has an answer: every order carries the number of the last Stop, and a small plugin inside opencode, the guard, lets work go on only for an order with the newest number. Here that is tried with a real opencode on fresh computers. It decides which form is built.

```mermaid
flowchart LR
  W["a script plays the window:<br>files, Stop, orders, interrupts"] --> O["a real opencode<br>with the guard in it"]
  O --> S["a stand-in for the AI<br>writes down each request"]
  S --> L["one line for each round"]
  L --> J{"the judge"}
  J -->|"every round right"| G["green"]
  J -->|"a rule was broken"| R["red, with rule and round"]
  J -->|"the trial itself broke"| N["no result"]
```

## What is tried

In every round Lead and two brainstorms are at work. Each has half a sentence and a picture in its field, and in one of them somebody types on all the time. One of the three is stopped; the other two have to go on. "Slow disk" means that the file is there 3 to 4 seconds later.

| Row | What happens | Kinds |
|---|---|---|
| A | opencode is killed in the middle of work and is back after 2 s. Stop comes 0, 100, 250 or 600 ms after its first answer. Half of the rounds have two helpers, half a slow disk. Then the window is thrown away and a new one reads everything again | 4 |
| B | Stop while opencode is gone, and the window ends too. opencode starts twice, the first time with nobody there, and a report arrives. Then a newer order. In one kind a correction was waiting as well | 2 |
| C | opencode runs, and the disk is slow. What waits or comes when Stop is pressed: a correction; an order that lay there; an older order that arrives late; reports of helpers and of a real command; an order typed in opencode's own screen within 70 ms; the same while our interrupt is on its way; a newer order, interrupted again and again; the same after the conversation was shortened; the window and opencode both end before the disk has the Stop; Pause and "Go on" | 10 |
| E | An order 0, 100 or 300 ms after the start of opencode: beside cut work, beside cut helpers, with a correction that waits, with 30 conversations in 10 folders, and with plain `serve` | 9 |

Row D and F are not part of step 0.

## What "right" means

A row is green only when **every** round of every kind is right.

- Nothing is asked for stopped work after the promise. The promise holds from the guard's answer, or from the moment the file is on the disk, whichever is first.
- The old work has ended, and the others go on.
- Each newer order stands in the conversation once and is answered, and we never end it. An order that is not to go on is above the field again, and the AI never got it.
- In row E the AI is told to go on with the cut work as well (not with plain `serve`, which takes up nothing).
- Each field and picture is the same, and the screen never says what is not so, for example "Stopped" while the AI is still at it.

Requests are counted at the stand-in, orders in the conversation. A request that the guard had let go just before the promise can arrive some ms after it. It left in time, so it is counted for itself (`onTheWay`), and only as many as the guard wrote down.

The judge keeps two things apart:

| Exit code | Meaning |
|---|---|
| 0 | every round is right |
| 1 | a rule was broken. It says which one, and in which round |
| 2 | the trial itself broke: opencode did not start, something was not measured, or too few rounds. A round in which the thing to be tried did not come about (nothing was at work, the order came before the guard had the Stop) is no pass. Another round is made for it, and when there are too few in the end, there is no result |

**Planted faults.** Each takes one rule out of the guard, and has to turn its row red for its own reason. Red for another reason is wrong too.

| | The fault | In | What has to turn red |
|---|---|---|---|
| b1 | interrupt only | A, C | something is asked for stopped work |
| b2 | the guard reads the file, but is not told | A, C | the same |
| d | an order gets its number when it arrives, not when it is given | C | the same |
| f | our interrupt does not ask whose work it ends | C | we end newer work |
| g | an order does not wait for our interrupt | C | the newer order sleeps |
| h | it is enough that a newer order has arrived | C | the old work goes on |
| k | a parked order is not released (way B) | E, plain `serve` | the order is never answered |

## Two ways to send an order right after a start

Section 12 of the round, second choice. It matters only for a conversation whose work was cut, as long as opencode has not taken that up (row 11 of its states, "Starting again").

- **Way A** sends at once.
- **Way B** sends at once as well, with `resume: false`, a field of opencode's own request ("Send a user message and start the agent unless resume is false", 2.6.4 and 2.7.0, `packages/protocol/src/groups/session.ts`). opencode has the order, and nothing is begun for it. When the cut work is taken up, it takes the order along. When that work has ended without it, or nobody took it up within 10 s, the order is taken out and given again, which is the rule for every order that sleeps (section 4, rule 6).

```mermaid
sequenceDiagram
  participant W as the window
  participant O as opencode
  Note over O: has just started. 30 conversations were cut
  O->>O: loads folder after folder
  W->>O: an order
  Note over O: way A: this conversation works now
  O->>O: tells everyone that was cut to go on, but not those that work already
  Note over O: way A: the cut work of this one is never mentioned
```

`--way B` runs any kind in the second way.

## How it is run

Node, no packages (tried with 24). Everything happens in an empty made-up home. No account, no real AI.

```
node --test judge.test.mjs                                     # the instruments, on cases whose answer is known
node rows/c.mjs --opencode PATH --rounds 2 --only "correction,a newer order" --out c.jsonl --work FOLDER
node judge.mjs --row C --rounds 2 --only "correction,a newer order" --expect 2.6.4 c.jsonl
node faults.mjs --opencode PATH --out faults --work FOLDER      # each planted fault
```

Without `--rounds` there are 20 of each kind. `--port` is 33511, and the stand-in takes the next one.

On GitHub: a branch `1226-stop-that-holds` from `main`, this folder as `trial/` in it, and `trial.yml` in `.github/workflows/`. A push starts it. The branch is never merged. It makes 40 jobs for the rows (2 versions, Windows and Linux, 10 parts), 4 for the faults and a short one for the instruments. At most 12 of them run at the same time, so that the tests of pull requests do not wait: about an hour and a half by the guesses below.

| File | |
|---|---|
| `kit/opencode.mjs` | starts, asks and kills one opencode, on Windows and Linux |
| `kit/standin.mjs` | the stand-in for the AI |
| `kit/guard.js` | the guard, with the planted faults |
| `kit/window.mjs`, `kit/keeper.mjs` | the window that is played, and its files on a slow disk |
| `kit/screen.mjs` | what the screen would say, held against what the stand-in knows |
| `kit/trial.mjs` | the scene, what is counted, and one line for each round |
| `rows/` | one program for each row. They only measure |
| `judge.mjs`, `judge.test.mjs`, `faults.mjs` | what is right, the proof of that, and the planted faults |

## Different from round 1

- **The guard reads the file without holding opencode up.** The one of round 1 stopped everything for the time of the read; section 18 says that the program cannot do that.
- **A file that is gone ends the turn** (section 22, which counts). Only that nobody is stopped by it wrongly is seen here; no round takes a file away.
- **A file that cannot be read gives no number.** In the guard of round 1 an order without a number got the highest number there is at such a moment, and no later Stop could have held it. Only read, never seen.
- **The reports are real:** those of helpers that our interrupt ended, and that of a command in the background. Round 1 played them by a call.
- **A shortening is asked for in other words the second time**, and the stand-in of round 1 did not know them, so opencode refused the answer (2.6.4, `packages/core/src/session/compaction.ts:253-281`). Now both succeed, and each is checked.
- **Two kinds more than in section 19:** an older order that arrives late, for without it nothing shows fault d, and an order while our interrupt is on its way, for there faults g and h show in every round that can have them.
- **An order typed in opencode before the guard has the Stop** counts as older, as section 5 says. It is no pass and no fault, but it must not be lost.

## What is not in it

- Nothing in Blood, nothing of our real window, keeper or screen. The states of the screen are a draft in a script.
- No disk that is really slow. The file is written later; a flush that hangs, or a slow read, is not tried. Nothing is flushed.
- No Linux inside Windows. Linux here is a whole computer with its own disk.
- No power that goes. opencode is killed, and the window is stopped by the script.
- No usage limit, no work older than 72 hours, no undo, no skill started in opencode's screen.
- opencode's own screen is played by the request that it sends.
- Fault a, c and e, and rows D and F. They belong to later steps.

## How long

Reckoned from one or two rounds of most kinds on one Windows computer that did other work as well, with 2.6.4. A machine of GitHub is often slower: guessed, up to two times.

| Part | 20 rounds of each kind, there | Guess for GitHub |
|---|---|---|
| A | 10 min | 10 to 20 |
| B | 6 | 6 to 12 |
| C waits, C reports, C shortened | 6 each | 6 to 12 |
| C typed | 3, more when orders come before the guard has the Stop | 3 to 9 |
| E service, E plain serve | 6 and 5 | 5 to 12 |
| E many | 6 | 6 to 12 |
| E many later | 12 | 12 to 24 |
| planted faults | 7 | 7 to 14 |

The script itself had at most 228 MiB. opencode had at most 471 MiB in round 1; it was not measured again.

## Results

### First run, way A

Run 53229703370, 2 January 2027, 20 rounds of each kind, [all lines](result/run-1). 36 of the 44 parts were green.

| | 2.6.4 Windows | 2.7.0 Windows | 2.6.4 Linux | 2.7.0 Linux |
|---|---|---|---|---|
| A | 80 of 80 | 80 of 80 | 80 of 80 | 80 of 80 |
| B | 40 of 40 | 40 of 40 | 40 of 40 | 40 of 40 |
| C, without the reports | 180 of 180 | 180 of 180 | 180 of 180 | 180 of 180 |
| C, reports while the disk is busy | no result | no result | 20 of 20 | 20 of 20 |
| E, service and plain `serve` | 120 of 120 | 120 of 120 | 120 of 120 | 120 of 120 |
| E, 30 conversations, at once | 20 of 20 | 20 of 20 | 20 of 20 | 20 of 20 |
| the same, after 100 ms | 20 of 20 | **19 of 20** | 20 of 20 | **19 of 20** |
| the same, after 300 ms | **0 of 20** | **0 of 20** | **2 of 20** | **0 of 20** |
| planted faults | no result for b1, b2 in C | the same | all red as planted | all red as planted |

**What is red.** With 30 conversations in 10 folders, one to three of the ten that got an order after 300 ms were never told to go on with their cut work. The order itself was answered each time. By reading, opencode asks who is at work only after it has gone through all folders, and leaves those out (2.6.4, `packages/core/src/session/execution/restart.ts`, `const resumed = yield* execution.active`, before `prepareResume`). An order for a folder that is loaded already begins before that. At 0 and 100 ms no folder is loaded yet, so the order itself waits. With a single folder the gap is too short to be met here. Round 1 had seen none of this in 136 rounds.

**What has no result was a fault of this trial.** The command in "reports while the disk is busy" was `sleep 2`, and it was guessed that it ends within the 3 to 4 s of the slow disk. On GitHub's Windows it did so in 0 of 30 rounds, on both versions. Now the command ends when the script says so, and how long it took to begin is written down.

### Second run

Run 53233934707, the same day, [all lines](result/run-2): way B for every order after a start, the reports again, and all planted faults.

| 20 rounds of each kind | 2.6.4 Windows | 2.7.0 Windows | 2.6.4 Linux | 2.7.0 Linux |
|---|---|---|---|---|
| **way B**: E, service and plain `serve` | 120 of 120 | 120 of 120 | 120 of 120 | 120 of 120 |
| **way B**: E, 30 conversations, after 0, 100 and 300 ms | 60 of 60 | 60 of 60 | 60 of 60 | 60 of 60 |
| **way B**: the same, after 1 and 2 s | 40 of 40 | 40 of 40 | 40 of 40 | 40 of 40 |
| way A: the same, after 1 s | **0 of 20** | **0 of 20** | **0 of 20** | **0 of 20** |
| way B: row B, and "both end" of row C | 60 of 60 | 60 of 60 | 60 of 60 | 60 of 60 |
| way A: C, reports while the disk is busy | 20 of 20 | **19 of 20** | 20 of 20 | 20 of 20 |
| planted faults, red as planted | 7 of 9 | 8 of 9 | 9 of 9 | 9 of 9 |

Way A after 1 s is there as the known fault. It shows that these rounds can go wrong at all.

**Why that round was broken, and why some planted faults were not red for their own reason, both on Windows only.** Again a fault of this trial. The work of the stand-in lasted 30 s and then ended by itself. On GitHub's Windows the command in "reports while the disk is busy" took more than 20 s to begin. Of 59 rounds the five broken ones are those in which it began after 28.7 s or later; in the other 54 it began after 26.1 s at the latest. The work now lasts 90 s. In one of the 21 rounds on 2.7.0 Windows the thing to be tried did not come about, and another was made for it.

### Third run

Run 53236501852, the same day, [all lines](result/run-3): only what the second could not say, with the longer work.

| | 2.6.4 Windows | 2.7.0 Windows | 2.6.4 Linux | 2.7.0 Linux |
|---|---|---|---|---|
| C, reports while the disk is busy | 20 of 20 | 20 of 20 | 20 of 20 | 20 of 20 |
| planted faults b1 and b2, in A and C | 4 of 4 red | 4 of 4 red | 4 of 4 red | 4 of 4 red |

On Windows the command began after up to 38 s, and those rounds are right as well. That is the proof that the length of the work was the cause.

### What is decided

| | Built | Because |
|---|---|---|
| How an order passes a kept Stop | every order carries the number of the last Stop (the first choice of round 1) | rows A, B and C: nothing was asked for stopped work after the promise, and every newer order was answered. The one broken round of the second run was the fault of the trial, and with that repaired the third run has none. Candidate B is not needed |
| An order right after a start | at once, with `resume: false`, and given again after 10 s when nobody took it along (way B) | way A lost the cut work in 20 of 20 with 30 conversations, 1 s after the start; way B in none |

Way B is built in [#1227](https://github.com/hmdfrds/workspace/issues/1227). The guard and the numbers come with the later steps of the round.

What these runs do not say stands above, in "What is not in it".
