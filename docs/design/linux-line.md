# One open line into a Linux

Issue [#1044](https://github.com/hmdfrds/workspace/issues/1044). The program runs on Windows and asks programs inside a Linux of WSL, git above all. Until now every question started `wsl.exe` anew.

## What was wrong

A click on a change asks 3 to 7 questions, one after the other, and each waits for a start of about 0.1 s. Counted on 1 January 2027 with the real questions of 20 clicks ([counter](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/rounds/linux-line/starts)):

| A click on | Time | Starts, one after the other | So much of the time is starts |
|---|---|---|---|
| a merge without files | 0.32 to 0.38 s | 3 | nearly all |
| a small change | 0.41 to 0.52 s | 4 | nearly all |
| a change with Java | 0.73 to 0.94 s | 6 or 7 | two thirds |

**What it is now**, measured on the same day with the same 20 clicks in one large open-source project (DSpace), old and new program in turn, three rounds, all cores:

| A click on | In a Linux before | In a Linux now | The same on Windows |
|---|---|---|---|
| a merge without files | 0.34 s | **0.03 s** | 0.10 s |
| a small change | 0.48 s | **0.07 s** | 0.16 s |
| a change with Java | 0.85 s | **0.25 s** | 0.40 s |

Middle values, without the window. On Windows nothing changed. In the built program, with two such projects, until everything stood (twice each, in turn):

| | Before | Now |
|---|---|---|
| an opened change | 5.7 and 5.6 s | **4.0 and 4.1 s** |
| Changes | 4.0 and 3.9 s | **3.4 and 3.3 s** |
| the Map | 2.3 and 2.7 s | **1.8 and 1.7 s** |

What is left there is the work of git and of the program, no start.

**What it costs.** The look goes over a line every 20 seconds, so one line for each Linux with projects stands as long as the window is open, beside the one that listens: 5.4 MB on Windows (two `wsl.exe` and one `wslhost.exe`, private) and about 4 in the Linux. After a busy moment there are as many as were used at once, four at most for a minute. Three minutes at rest with ten projects, old and new program one after the other:

| Processor time in three minutes | Before | Now |
|---|---|---|
| the program | 0.47 s | 0.53 s |
| the whole Linux, with the work of others in it (without the program it took 5.0 and 4.6 s) | 8.1 s | 8.0 s |

One run each, so the small differences say nothing. The readings: [measured](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/rounds/linux-line/measured).

## How it works

```mermaid
flowchart LR
  Q["a worker with up to four questions"] -- "takes the line" --> L["one wsl.exe with an sh that stays open"]
  L --> G["git, git, git"]
  G --> F["files in the memory of the Linux, without a name"]
  F -- "number, lengths, bytes" --> Q
  Q -- "everything fitted" --> R["the line rests, a minute at most"]
  Q -- "any doubt" --> X["the line is cut, and with it all that runs in it"]
  R -- "the next question" --> Q
```

- **A line belongs to one asker at a time.** In the program it is a value that can exist only once, and the compiler watches over that. So an answer cannot reach the wrong question, and nobody waits behind the question of somebody else. Who finds no line starts one, and pays what every question paid before.
- **Git never writes into the line.** Its answer and its complaint go into two files, whose names are removed before git begins. When git has ended, the `sh` tells their lengths and then their bytes. What a program writes later goes nowhere.
- **Up to four questions run side by side, and each one is told as soon as it is answered.** One that hangs takes nothing away from the others.
- **There is one way to end anything: the line is cut.** Windows ends `wsl.exe`, the Linux sends a HUP to the `sh`, and that one ends its whole group, also those that refuse a HUP. Too late, half an answer, a wrong number, a word too many, cancelled: always the same. A line is never repaired.
- **Nothing is installed in the Linux**: no program, no folder. Each file loses its name as soon as it is made. A line that is cut in just that moment can leave an empty `workspace-…` in `/dev/shm`, which is gone when the Linux restarts.
- **Who only says something is ended when it says more than 128 MB**, for the answer lies in the memory of the Linux. Git may write files of its own in the other questions (objects, or the copy of a file by a filter like git-lfs), and the same limit would hold for these. So those go on to their end.

```mermaid
stateDiagram-v2
  [*] --> opening: a question finds no line
  opening --> lent: it says ready
  opening --> cut: the time of the question is over
  lent --> resting: every answer fitted
  resting --> lent: the next question, and the line says go within 2 s
  resting --> cut: a minute without a question, or the program ends
  lent --> cut: any doubt, or cancelled
  cut --> [*]
```

Up to four lines of one Linux rest, as many as the projects that are asked side by side. The one that was used last is lent first, so those that only a busy moment needed go after a minute.

| What happens | What the person sees |
|---|---|
| The Linux slept, or the resting line died | the question goes once more, over a new line: one start, as before. Only a line that had rested gets this second chance, and only before it has said `go`. The question is written after that, so nobody has asked it yet |
| The Linux is frozen | the question ends when its time is over, and the page says that git gave no answer, as before |
| A question without a line gets no answer (`wsl.answer`: where opencode keeps its address, how a folder is called in there) | it fails with the reason, and nobody takes that for a "no": not with the path of Windows in place of its own, not with "its settings hide the drives". Where no place is chosen and WSL names no Linux, the chat says that beside "opencode is not installed in Windows". `wsl.exe` ends with 1 too when the Linux goes away in the middle, so a program that may say "no" says it as a word (#1231) |
| The line ends in the middle of an answer | it is not asked again; what is missing is said, as before |
| The window closes | whoever still reads is cancelled, and every line is cut |
| The program is killed | Windows ends `wsl.exe` with it (job object), the Linux ends the rest. Tried with the built program, killed 1.5, 2.5 and 3.5 s after its start while up to three gits ran: a second later nothing of it was left |

## The rules of the text between both

The program writes a few lines of `sh`, and reads only lines of these six kinds. Anything else is a doubt.

```
ready                 once: the sh has what it needs
go 7                  the sh is there and begins with trip 7
a 7 0 128 0 57        answer 0 of trip 7: git ended with 128, 0 bytes of answer, 57 of complaint. "128+": there was more than the question may bring
… the bytes …
z 7 0                 behind the bytes, or they are not what they seem
more 7                the next piece may come
end 7 0               nothing of trip 7 is left
```

- `go` is asked for alone, and the question is written when it has come. So a line that had died while it rested was never asked, and the second try cannot do something twice. That costs 0.36 ms for each trip (3.6 in place of 3.2 ms, 1,000 trips, both in turn and twice, on one core: [readings](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/linux-line/measured/go-alone.txt); the tables above are from before it).
- What a question reads goes in first, as it is: the `sh` is told the length, and says `more 7` before each piece of 32,000 bytes. So a write never waits for an `sh` that does not read, for the pipe holds 64 KB, and no byte of an input is taken for an order. A text of orders that is longer than that goes the same way.
- A full disk ends the line before the question begins, so no program gets half of its input. When it is full behind the complaint of a program, a part of that may be missing, and the question gets no answer: a `git grep` that could not read a file would else look like one that found nothing. One case stays open: when the place comes back between the lost complaint and the telling of the answer, nobody sees that it was lost.
- The text knows only what POSIX has, and `mktemp`, `head -c` and `/proc`. It was tried in dash, `bash --posix` and busybox, and by the council with the coreutils in Rust.

## Where it stands in the code

| Part | What it does |
|---|---|
| `pkg/wsl/frame.blood` | the text of a trip, and the reader of what comes back; no process, so every cut and every mistake can be tried without a Linux |
| `pkg/wsl/line.blood` | one line: open, ask, cut |
| `pkg/wsl/lines.blood` | the lines that rest, behind a service; `main` has them, and they end with it. The same service says what is done with a program on this computer (`way`): it is always started, but for the tests that let a git say nothing (`pkg/trial/replay.blood`, #1189). It stands here and not in a layer over `std.sys.Process`, because such a layer cannot answer for a program in Blood 0.0.28: `run_bytes` asks it only whether anything may be started (std/sys/process/spawn.blood:71), and nobody outside can make the `PipeChild` that `spawn_stdin` gives back (process/capture.blood:14) |
| `pkg/vcs/run.blood`, `ask.blood` | every question to git passes here, and goes over a line when its project lies in a Linux |
| `app/listening.blood` | wakes every second anyway, and ends the lines that nobody needed for a minute |

A function that asks says `needs { wsl.Programs }` where it said `needs { std.sys.Process }`: starting a program, or asking over a line. `wsl.command` stays for what runs long or on its own: the one that listens to git (`pkg/listen/afar.blood`), opencode, scripts, the history, sending a branch.

**What this line is not for.** It answers questions that end. A program that stays open and is fed again and again, as a custom page needs it (#1151), is no question: it would hold its line for ever. It gets a `wsl.exe` of its own. Both share only how something in a Linux is started and ended (`pkg/wsl`).

## Why this way

| Who does this job already | How | Here |
|---|---|---|
| VS Code, Zed, JetBrains | a program of their own inside the Linux | not possible: nothing is installed on the computers of a company |
| Emacs (TRAMP 2.8.2) | an `sh` that stays, a mark behind each answer, a file for the complaint, a new connection at a fault | **the standard way, and the base.** Two things failed when it was tried: a quick question waited 3 s behind one that hung, and the words of a late program stood in the next answer with exit code 0. And its way to write long inputs as text took 211 ms in a bash for 339 KB, in place of 19 |
| HTTP/1.1, and the connections of a database | one question at a time on a connection, which rests, is used again and is dropped at the first doubt | the rules for the life of a line |

**An earlier council had refused this.** The one about many projects ([round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/many-projects/round-1.md), section on how a trip gets into the Linux) allowed an open `sh` only if the Map with ten projects took more than 7.4 s and the open `sh` were 1.5 times as quick in the program. It had looked at the Map, whose questions do not wait for each other and travel together in one trip, so a start counts once. In a click each question needs the answer of the one before, so nothing can be joined and every start is waited for: there it is 3 to 11 times as quick.

| Turned down | Why |
|---|---|
| one line for everybody, with numbers and an owner | a question that hangs holds up all others; two who write mix their words (10 times of 10) |
| lines that are started ahead and used once | the start is only hidden: each costs 0.1 s of work all the same, and a burst finds none |
| no line, only fewer starts | the fastest start took 79 ms |
| `timeout` inside the Linux, for every question | not every Linux has the same one; the one of GNU takes git out of reach of the cut; and the cut is needed anyway. One place keeps it: the look asks about all projects in one script (`pkg/vcs/heard.blood`), and one that hangs may take 5 s from the others. There it runs with `--foreground`, and the cut reaches git |
| git writes straight into the line, a mark behind it | a late writer gives a wrong answer |
| a folder for the answers, and traps that remove it | a killed `sh` left its folder in 5 of 6 |
| the pool that comes with Blood | it has no limit for how many rest, only for how many there are, and then one more asker would be refused (`pkg/pool/keyed.blood`:292 and :381). What is needed is a short list |

The whole council: [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/linux-line/round-1.md).

## The questions of a design, answered

1. **What kind of problem is it?** A connection to a server that is dear to open: lend, use, give back or drop.
2. **What cannot move?** The same bytes, complaint and exit code as today; a time limit for each question; one that hangs takes no other with it; no answer for another question; nothing installed or left behind; no more work at rest. Everything else was habit, above all that a question is a start.
3. **What would be rewritten first?** That five functions each started a git in their own way, and that a trip had a program of its own for folders, time and traps. Now there is one way, and the cut does the rest.
4. **The test that breaks it on day one.** In a real Linux: a question that hangs and takes no signal, between two quick ones. Both answers must come, and two seconds after the cut nothing of it may run or lie there. Passed in three kinds of `sh`. In Blood: a line opened by one task, asked by a second, cancelled in a third. Passed: a small question takes 0.2 ms, and the cancelled one is back after 19 ms.
5. **What would make the problem disappear?** The program in the Linux itself. That is the trial of a Linux build (#121), and no help for a window on Windows.
6. **Hidden states.** One: whether a line can still be trusted. It is no flag. A line that exists can be trusted, and one in doubt does not exist any more.
7. **The simplest design.** One kind of text, one way in, one way out, and a short list of lines that rest.
