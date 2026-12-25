# Product council: what this software should be

2026-12-24, round 1. This text replaces the one of 10:48, in which a critic found 14 faults (see "Rounds").

The question: what should this software be, so that anybody who lets an AI change their software, whether or not they can read code, really understands what happened, what it can break and what they must know, and stays in charge?

Six seats proposed twelve ideas (three seats on established practice, three from scratch). Two checkers and two independent testers examined them. Two debaters combined them into four designs. A critic attacked the first conclusion. One seat wrote this text and ran its own trials, which nobody else has checked.

**Nothing here is built. The idea is a hypothesis: two real requests were walked through it by hand, none has gone through it by itself. Nothing is decided until Firda says so in their own words.**

## The short version

**You say what should be different. When the AI is finished, the app tells you in one or two sentences what you got, what is still missing, and what else is different now, and for whom.**

A real change from the test project, as the app would answer it. Both versions were really run for it:

> **Let me keep Filters and the report open together**
> You can now have both open. "Show collections" still closes Filters. The AI kept that on purpose: it was like that before.

(In truth a person made this change, and the reason stands in their text: public pull request 5547.)

- **The heart is the request:** your own words, and the answer under them. Chat, issues and changes become this one list. Wiki and map become a second screen, later. The daily note stays outside.
- **How an answer is made:** a second AI, which did not do the work, compares the software before and after with your words. Then the app tries or looks up in both versions what that AI found. An AI may suspect. Only what was tried or looked up is told as a fact.
- **No homework.** Nothing to approve, to sort or to read through. What is not right goes back to the AI first.
- **You stay in charge:** "Change it" on any line, and one question with two answers when it is about who may do something, about stored data, or cannot be undone. Until you chose, the app holds that change back.
- **It says what could not be checked,** and it never says "all good".

**This is mostly the standard path, and that is the point.** Shipped products already let an AI compare a change with its request, and start the app to try it. Most do it in their own cloud, try the new version only, and write for developers. This design does it on your own computer, on both versions, for the person who asked.

**What today's trials showed** (numbers and limits under "What was measured"):

| Question | Result |
|---|---|
| Can an AI find what else is different by reading alone? | Yes, much better than the first version of this text claimed: 5 of 6 known cases |
| Does it then say what the person did not get? | Asked for bugs: 0 of 4. Asked about the wish: 4 of 4 |
| Is it enough to read what the one who made the change writes about it? | No. In seven changes with something to tell beyond the wish, three texts name it, two are silent, two say the opposite |
| Can such a statement be tried on both versions? | Yes, twice, in about a second each, with the project's own code. By hand so far |

**What can still kill it:**

1. Nobody who does not read code has seen such an answer. This is tested first. It needs paper, no app.
2. It never ran by itself, from the wish to the answer.
3. For the backend nothing was run. This computer has no Java.
4. The big AI tools could add the same, or a single command inside them could be enough. That anybody would pay for it is a guess.

## Who needs it, and when

| Who | The moment | What they do today | With the app |
|---|---|---|---|
| Somebody who does not read code and lets an AI build a page or a tool | The AI says "Done" | Believe it, or click around and hope to hit the right place | Read one or two sentences: what I got, what is missing, what else is different |
| An engineer with several projects and several AIs | Back at the desk, three AIs are finished | Skim long texts and lists of files, or let it through unseen | Three short answers on one page, and one question where somebody's rights change |
| The same engineer before a release | "Is the fix in 9.x?" | Ask the AI and trust its word | The last line of the request |

Grounds: "ai just tell like wall of texts which i too lazy to read" and "it's hard to see and understand thing what happen and what changes" (Firda, 2026-12-22). For people who do not program: a survey of 162, their own words only (independent tests, below). That they would change what they do today is a guess until part 1 of the test.

## The standard path first

| What shipped products do | What this design takes | What does not fit here, and how that is known |
|---|---|---|
| **An AI compares the change with the request.** [CodeRabbit](https://docs.coderabbit.ai/pr-reviews/pre-merge-checks): "Verify PRs address linked issues without containing out-of-scope changes". Devin Review and Qodo are similar | Step 3, as it is | It writes for developers. A shipped reviewer, run here on eight changes, gave 58 remarks in 6,699 words, 24 of them about tests, comments or style |
| **An AI starts the app and tries it.** [CodeRabbit Verify](https://docs.coderabbit.ai/verify/index.md), [Greptile TREX](https://www.greptile.com/docs/trex/overview), [Ito](https://www.ito.ai/), Cursor's cloud agents, Replit | Steps 4 and 5, also handing a finding back to the AI | It runs in the maker's cloud. Verify is "available on CodeRabbit Cloud only" and "billed by usage" after a trial. This breaks two limits: code stays on the computer, no paid API. Known from their own pages; trying it would have meant sending code out |
| **The same on your own computer.** [Claude Code](https://code.claude.com/docs/en/desktop.md): "It takes screenshots, checks for errors, and confirms changes work" | The model to follow | The AI that did the work checks itself, on the new version only. Starting a project "gets unreliable for projects that need anything beyond a standard launch: a database, an env file, a graphical session, a multi-step build" ([own page](https://code.claude.com/docs/en/skills.md)). Not tried on the test projects |
| **The same actions on both versions.** [Meticulous](https://app.meticulous.ai/docs/faq-and-troubleshooting): "twice: once on the base commit and once on the head commit of the PR". Signadot, Chromatic | Both versions | They need recorded sessions, Kubernetes or example pages. The UI project has none (0 story files) |
| **"Could not be checked" is a result.** CodeRabbit: "Inconclusive", and "Skipped ... this is not a passing test result" | "Not tried", with the reason | Fits |
| **Preview and version history.** Lovable, Replit | "Change back" | Going back "does not restore or roll back your database data" (Lovable), so the answer has to say what stays |
| **Agree on a text first.** Kiro, Spec Kit, OpenSpec | Nothing | Files to read and approve are homework. Lines written before the work also found nothing that the look afterwards missed (measured, below) |
| **Order, delivery, invoice** ([Oracle Payables](https://docs.oracle.com/cd/A60725_05/html/comnls/us/ap/point04.htm)) | Only what does not fit needs a person | |
| **The project's own browser tests:** 60 Cypress files in the UI project | A candidate for step 4 | They need the backend in Docker (about 1.3 GB of images) and are part of a run of 19 to 29 minutes on the project's own build servers |

**The design is this path, put on the person's own computer.** It differs in three places: where it runs, that both versions are tried, and who gets the answer. The first follows from the limits above. The second is needed for "what is different": on the new version alone nobody can tell that "Show collections" closed Filters before as well. The third is the reason for the app: today the person who asked hears it from the AI that did the work, and the independent checks write for the developer who reviews.

- Whoever may send code out and pay by use can buy most of steps 3 to 5 today.
- Not found: one product that tries things on both versions, on the person's own computer, and answers the person who asked. That is the result of a search on 2026-12-24, not a proof.

## How it works, step by step

| Step | You | The app and the AI | Time |
|---|---|---|---|
| 1. Ask | Type the wish, press Enter | The AI starts at once. No form, no approval | |
| 2. Work | Nothing. Stop is one click | "Working, 6 min" | |
| 3. Look | Nothing | A second AI starts fresh. It gets your words and both versions, not the first AI's report, because such reports can be wrong. It answers three questions: What did they get? What is not as they asked? What else is different, and for whom? | 3 min 41 s in the middle (9 runs, 1:22 to 6:39) |
| 4. Check | Nothing | Each finding becomes one action or one value that is the same for both versions. The app runs it, first old against old, then old against new. What cannot be tried is marked | 0.4 and 1.2 s for both versions of a part of a page. A whole app: not measured |
| 5. Back to the AI | Nothing | Only what is not as you asked, and what worked before and no longer does. The first AI puts it right or gives a reason. At most twice | Not measured |
| 6. Tell | Read one or two sentences | The most important thing first | |
| 7. Decide, only if needed | Choose one of two results | One question, in four cases (below). Until then the app holds back an AI's push of that change | |
| 8. Land | Nothing | The last line says where the change is. On release branches the same things are tried again | |

- **"Before"** is the version your request started from, **"now"** is its newest one. What others did in between does not count. One request may touch several projects.
- **What comes first in the sentence:** missing from the wish; who may do something, or stored data; something that worked and no longer does; something you have to do; other differences; looks.
- **The question comes in four cases only:** who may see or do something, stored data, something you asked for earlier, something that cannot be undone. It names two results and never a file, and it never asks whether you have read something. If nobody could try what is different, it says that: "This touches who may log in. It could not be tried here: Java is missing. Let it go on, or take it back?"
- **Differences nobody asked for are told, not undone.** They can be right: in one test case the lost menu entry was intended. So step 5 never says "make it as before", and what is about rights or stored data is asked, not sent back. The first AI may also refuse with a reason, which you then read.
- **Any AI tool:** the core needs your words and two versions. Work goes through opencode, as decided. A change that came from elsewhere gets an answer in the same way, with its title as the wish.

## The screens, down to the single step

### 1. Requests, the first and main screen

```
 What should be different?
 [                                                                      ]

 Show "New collection" to community administrators                  10:42
 They see it in the menu now. People who only manage a collection
 no longer see it there.
 [ Leave it like this ]   [ Show it to both ]

 Replace api.creativecommons.org
 Working, 6 min

 Let me keep Filters and the report open together                    9:15
 You can now have both open. "Show collections" still closes Filters.
 The AI kept that on purpose: it was like that before.

     As you asked        Filters is open, open the report         Tried
       before            Filters closes
       now               both stay open

     Not as you asked    press "Show collections"                 Tried
       before            Filters closes
       now               Filters closes                       Change it

     Nothing else was found. 3 things were tried.

 Move the date filter to the top
 Not started
```

**Why this is not the rejected app again.** That one had eight pages, each a list of things the app knows, with details beside it, tasks to read, and settings. This is one screen, and the only thing listed is what you said yourself, with what came of it. No tabs, no side list, no settings, no word that comes from how the app is built.

Order: a question first, then work in progress, then new answers, then the rest by day. Everything can be done with the keyboard. A difference is always written in words, never only shown as a colour.

| What you do | What happens |
|---|---|
| Open the app | The cursor is in the field |
| Enter | The work starts, and the request stands on top |
| Ctrl+Enter | It is kept as "Not started". That is all an issue is. Pictures can be pasted |
| Type a question instead of a wish | An answer of at most two sentences, marked "AI says". No request is made |
| Click a request, or Enter on it | It opens in place. Esc closes it |
| Open a request while the AI works | One line on what is being done now, one per helper. What the AI writes stays folded below |
| Type while a request is open | The message belongs to that request |
| Stop | The AI stops. What it has changed so far is looked at like finished work |
| Enter on a line | The proof opens beside it |
| "Change it" or "Change back" on a line | The app writes the message to the AI, with the old and the wanted result. The line says "Being changed", then the new result, or why it was not possible |
| Click one of the two answers | Done. Nothing else has to be answered |

What the second line of a request can say:

| State | Sentence |
|---|---|
| Kept | Not started. |
| The AI works | Working, 6 min. |
| Steps 3 and 4 | Checking what you got, 2 min. |
| Step 5 | Working again: one thing is not as you asked. |
| Finished | What you got, what is missing, what else is different |
| More than three differences | The most important ones, then "5 smaller differences" to open. A loss, a right or stored data is never among the smaller ones |
| Nothing else | Nothing else was found. 3 things were tried. |
| Could not be checked | Changed. Not tried: Java is missing here. |
| Only you can decide | The question with its two results |
| Landed | In main and 9.x. Not in 8.x. Without release branches: Part of your project since 14:20. |

### 2. The proof, beside the line

For whoever wants to know, and for people who read code. First sentence: "The app tried this. That it is what you meant is the AI's reading of your words." Then the action in words, both results, two pictures if it is about looks, the command, both versions, the time, and the few code lines behind it. Below: what went back to the AI and what it answered.

### 3. What it does, the second screen, later

The software in areas ("Submitting an item", "Rights", "Search"), each with the answers that landed there. Nobody writes it. The bird's-eye map is its outer level: areas in fixed places, with recent requests on them. It is not part of the first build, because nothing shows yet that kept answers stay true.

### The first five minutes, and the bad days

| Situation | What is there |
|---|---|
| First start | One button, "Choose a folder". The app finds the projects and the AI tool by itself. No settings page |
| The first five minutes | The app answers for the newest change in that folder, without being asked. It says which AI tool it uses, and Stop is there. That takes about four minutes. In at least 6 of 16 real changes there was something to tell that the title does not say |
| Nothing there yet | The field, and one grey sentence: "Say it in your own words. You will hear what you got." |
| A folder without git | Open. Proposal: the app keeps its own copies from the first wish on |
| It cannot be started | "Changed. Not tried: Java is missing here." What could be looked up stands below. One button: "Let the AI make it startable" |
| Slow | The answer comes in two parts: what you got, as soon as that is tried, then what else is different. Nothing waits for you to watch |
| Closed while you type, or during a check | Your text is still there. The check starts again. A half result is never shown as a result |
| A new commit arrives | The old answer is grey and says "for an older version" until the new one is there |
| The AI says done, nothing was changed | "Nothing was changed." |
| A wish nobody can measure ("make it nicer") | "The look changed on 2 pages", with pictures |
| No AI tool found | "No AI tool found, so nobody can compare this with your words." What git shows stands below |

## What may be said, and on what ground

| Shown as | Meaning |
|---|---|
| **Tried** | The same action was run on both versions, here. Command, results, time and both versions are kept |
| **Looked up** | The value stands in the files of both versions. Settings are compared by the value that results, not by their text |
| **AI says** | Nobody checked it. Shown only when it matters, with the reason why it could not be tried |
| **Not tried**, with the reason | It never looks like "the same" |

- **"As you asked", "Not as you asked" and "Also different" are always an AI's judgement.** "Tried" is only about the results. The proof says so in its first sentence.
- **Every sentence names the results it stands on.** A sentence without one is marked "AI says".
- **"What can it break"** is answered with things that worked and no longer do, and with what could not be tried.
- **"What must I know"** is what stays with you: a setting that needs a value, a job to run once, entries in the database that remain after going back, a release without the change.
- **Never said:** safe, all good, proven, nothing else changed.

## Which of the requested parts belong

| Part | Place | Reason |
|---|---|---|
| The request | **The heart** | The one text a person types anyway. It gives "what happened" a measure |
| Chat | The field and the list | One conversation for all time, grouped by what it was about |
| Issues | A request that has not started | No board. R1 asked for simple |
| Changes | The result of a request | The change alone was the centre of eight rejected designs |
| Where did it land | The last line of a request | Known to work by comparing text (`where-did-it-land.md`) |
| Helpers | One line each in an open request | "Working" is enough for most |
| Search | One key, finds everything | |
| Tags | Areas, given by the AI | One set for everything, nobody maintains it |
| Wiki | "What it does", later | Nobody writes it. Reasons and how-to pages stay in the project's own text files, which search also finds |
| Map of the code | The outer level of "What it does", later | On a map of everything a change is a dot (measured) |
| Learning | A question in the field | R14: no page of its own |
| Daily note | Outside | It says neither what was asked nor what changed. A selected line can become a request |

**Left out on purpose:** report text, scores, a board, a wiki editor, approval before the work, lines to agree on, tasks like "read this change", a settings page, automatic removal of code, a "files reached" number, the automatic search through many situations.

## Every part, and what it serves

| Part | Serves | Proof so far |
|---|---|---|
| One field with your own words | What happened: gives it a measure | Four of six seats reached it separately. That people prefer it: guess |
| A second AI that starts fresh and is asked about the wish | What you got, what is missing, what else is different | Found 4 of 4 mismatches that I had found by hand, and a fifth that I had missed. One run each, same maker and model as this seat |
| The same action on both versions, run by the app | A fact instead of an AI's word | Two requests, by hand. **On trial** (choice B): of 32 statements checked so far none was wrong |
| Values looked up in both versions | What you must know: settings, versions, rights | Settles 4 of 34 results. A small part, but it costs milliseconds |
| Lists from git and fixed rules by file name, as reminders for the second AI | What it can break in rights and data | The rules mark 7 of 7 access fixes (independent test). That they help the AI: **on trial** (choice A) |
| One or two sentences, fixed order, results only | Understanding without reading code | Not tried with anybody |
| Back to the first AI, at most twice, with the right to refuse | No homework | Not tried |
| One question with two results, in four cases, and an AI's push waits for it | Staying in charge, also where nothing can be tried | Not tried with anybody. Counted how often it could come at most: 45 of 179 changes with the rules of the rejected app, 18 of 179 for rights and stored data only |
| "Change it" and "Change back" on a line | Staying in charge | One change taken back behaved like the old version (independent test) |
| "Not tried", with the reason | Never showing something false | Standard practice. Needed: 30 of 34 results need a run, a picture or a time measurement |
| A copy of both versions outside your folder | Your own work is never touched | Used all day today, both test projects unchanged. Starting a whole project in it: not tried |
| One list of commands for window, command line and MCP | The AI uses what you use, with the same rights | The rejected app had it (`ARCHITECTURE.md`, D6). That shows the technique, no more. Which way in AIs use better is a separate test |

## Choices that a measurement decides

| Choice | Candidates | Decided by | Known today |
|---|---|---|---|
| **A. Who finds it** | 1. A fresh AI, asked about the wish<br>2. The same, with reminder lists from git and fixed rules by file name<br>3. The AI that did the work, asked the same at its end | Planted edits and real mismatches found, pointless remarks, minutes | 1 found 4 of 4 mismatches, and one more. 2 and 3: nothing |
| **B. Does trying earn its cost** | 1. Every statement is tried before you read it<br>2. Only the AI's word, marked "AI says", and a try when you ask for one | How many statements a try corrects, and whether people rely on the right ones | Trying costs the most to build (my judgement). So far it corrected nothing: 32 statements checked, 0 wrong |
| **C. What tries** | 1. A small runner with the project's own files<br>2. The project's own test command, narrowed to the change<br>3. The real app, old and new, in a browser | Results settled, false ones, minutes and memory, time to set up a project | 1: 1.2 s, 216 MB, only parts of a UI. 2: up to 4 GB and a browser. 3: a production build takes 5 to 8 minutes on the project's own servers |
| **D. A sentence while the AI works** | 1. Nothing<br>2. "Understood as: ..." without approval | How many wrong readings people notice, and in how many seconds | 3 of 16 real wishes had two readings |
| **E. What you see** | 1. The answer<br>2. The second AI's text as it is<br>3. The text of the one who made the change, as today | Ten people: right answers and seconds | Nothing |

If B2 wins, the app becomes much smaller: a second AI and an answer. That would be good news.

## The test that breaks it on the first day

**What it must show:** people understand the answer better than today's texts (part 1). The machine never presents something false as a fact, and finds at least five of six planted edits (part 2). One request goes all the way (part 3).

### Part 1: people and paper, first of all

No app is needed. The changes are real, and the answers are written out here. Ten people, five of whom do not program. Firda can be the first of them, today. Everybody gets six changes, two in each form, in turns, so every form gets 20 answers:

1. the answer as below;
2. the second AI's text as it is (a new run takes about four minutes per change);
3. the text of the one who made the change (public pull requests, in this order: UI 5547, 5770, 5856, 6325 and 6075, backend 12950).

Questions: What is different now? For whom? Did the wish come true completely? The time is taken. A person who does not know the form compares the answers with the facts. At the end: which of the three would you want to get?

| Wish, in plain words | The answer, and what is right | Ground |
|---|---|---|
| Let me keep Filters and the report open together | You can now have both open. "Show collections" still closes Filters, as before | Tried |
| Get monthly update proposals for release 10 | Release 10 gets them now. Release 7 no longer gets any. The home page now says DSpace 11 instead of 10 | Looked up |
| Show "New collection" to community administrators | They see it now. People who only manage a collection no longer do | Tried (tester, four roles) |
| Do not let visitors see that a new version is in progress | Visitors no longer see it. On the Edit item page the table and its buttons are gone as well when there is only one version | Tried (tester) |
| Warn in the settings file that some settings can hide the site from search engines | The warnings are there now. No setting changed. Nothing else was found | Looked up: only comment lines differ |
| Put the authors' ORCID into the records for OpenAIRE | New and changed records carry it. Existing records get it only after a full import | Looked up |

In reserve, the last three for people who program:

| Wish | The answer | Ground |
|---|---|---|
| Mark every process that is selected for deletion in red | Every selected one is red now, all in the same shade. The odd ones were darker before | Looked up |
| Prevent server-side rendering of language switch | The list of languages is no longer in the page that the server sends. The button still is | Tried |
| Harden Process endpoint and service | Only the person who started a process, or an administrator, can delete it now. No such check was found before. Asking for a process that does not exist now answers "no access" instead of "not found", except for administrators | Looked up |
| Adjust imports in scripts and webpack directories | Done. Building the Mirador viewer fails now. The command `sync-i18n` now follows its options, which it ignored before | Tried in a small copy, and looked up |

| Measure | Passes | In between, and what follows | Broken: do not build this |
|---|---|---|---|
| Right and complete answers | At least 16 of 20 with the answer, and at least 6 more than with each of the other two | Better by less: write the answers again after what people got wrong, and ask ten others | Not better than with the text of the one who made the change |
| Time to read and answer | Under 60 seconds in the middle | Up to 3 minutes: shorter answers, ask again | Over 3 minutes |

16 against 10 right answers of 20 is about the smallest difference that is not chance (p = 0.048, asked in one direction; only a rough guide, because everybody gives two answers per form). **This part can only break the idea, not prove it:** the answers here are written with full knowledge, better than an AI may write them. It also decides choice E. For choice D the same ten people write one wish each for a program they know. An AI answers "Understood as: ...", and it is counted how many wrong readings there were and how many they noticed.

### Part 2: the machine, UI half, on the same day

**Changes.** Twelve that nobody picked: all changes by people since 2026-06-24 that touch the UI's own code (`.ts` and `.html` under `src/`, no tests), without those named in this text, sorted by the sha256 of their full commit id, the first twelve of 29:

- UI: 847e90edd9 8cfc48a44d 57e7f3b9af 338f5d00bb edcd1aec76 78efbe6627 a338d0403e 24a274d275 571e121a59 5753b45eff 8410074a9e 5dd6ed6774 (reserve: 4edc0c0fb6 9f31e5de21 d6af560288)
- Backend, for part 3, drawn in the same way from 49 (`src/main` and `dspace/config`): 655924cf3d 1937b97687 a27b907bc5 b7e4eaa981 1a7328d312 c52d8cccbb d8988611d5 c6ee9a1f9d f7a495762b ed04c9ef61 eed37d81f4 696315ef80

**Steps.**

1. In six of the twelve, somebody who does not run the test plants one edit nobody asked for, on a line that really runs. Three of them in the very lines the change rewrote, where a wrong edit hides best.
2. The wish is the linked issue, or else the title. For four of the twelve an AI also does the work itself, from the wish and the old version. Only there can candidate A3 be asked.
3. A1, A2 and A3 answer the three questions.
4. Another AI turns each finding into one action or one value, and one small program runs it on both versions with C1. With C2 and C3 for four of the changes, because these are heavy.
5. What is not as asked, or no longer works, goes back to an AI, at most twice.
6. A second reader, who does not know the planted edits, marks every sentence as true, false or pointless.

These numbers are this seat's proposal. Firda sets them.

| Measure | Passes | In between, and what follows | Broken |
|---|---|---|---|
| False sentences shown as tried or looked up | 0 | Repair the rule behind it once, run again | One remains after the repair |
| Planted edits told to the person or put right | 5 or 6 of 6 | 4: the answer says "found while looking", not "also different", and twelve more changes are measured | 3 or fewer |
| Results that could be tried or looked up | At least half | A quarter to a half: build it for page parts and values only, the rest is marked "AI says" | Under a quarter |
| Answers with a pointless sentence | At most 1 of 12 | 2 or 3: a stricter rule for what is told | More than 3 |
| From the commit to the answer | 10 minutes in the middle | Up to 30: the answer comes in two parts | Over 30 |

**What broken means.** The first, second and last line end the idea in this form. The third ends only the trying: the AI's word is left, marked as such (B2). The fourth means that the answers are too long or beside the point, and part 1 has to be done again with real ones.

**Choice B is decided here too.** If a try corrects at least 1 of 20 statements, trying stays automatic. If fewer, it happens only when you ask, and for the four cases of the question.

**Limits per candidate.** C1: 1 GiB, one process per change (216 MB measured). C2: the project's own setting, a 4 GB heap plus a browser, in the shared slot for heavy work. C3: the same, and the UI's public pages against the project's public test server; the project itself warns that its content changes at any time. Every run states its expected peak first and records the real one.

### Part 3: one request, all the way

- **UI:** the first version of pull request 6325 with the real tools: look, try, back to the AI without a hint, answer. Passes when the Edit item page is as before, the wish still holds, and it took at most two tries.
- **Backend:** one request in the same way, then the twelve changes above. It needs a JDK and Maven here (question 6). There is no small runner for Java, so only the project's own test command and the running server can be compared.

**Until part 3 has passed once for the UI and once for the backend, this design is a hypothesis.**

## Questions only Firda can decide

1. **Is this the idea?** The sentence at the top, with the request as the heart.
2. **Which changes wait for your choice before the app lets an AI push them?** On 2026-12-23 the answer was "Stop me on risky ones". On 2026-12-24, about the rejected app: "ask me to read riskig changes and bullshit stuff. i hate all that" (from the main session's notes). Its rules would have stopped 45 of 179 changes, every fourth. Only rights and stored data: 18 of 179, every tenth. Proposal: the second, as a choice between two results and never as something to read.
3. **May a second AI look at every finished change?** About 4 minutes and 21,000 written tokens each, on the subscription you have.
4. **May the app run your project's code in a separate copy?** Until now it only reads. The copy protects your folder from accidents, not from a program that means harm.
5. **Who are the ten people for part 1?** Five who program, five who do not.
6. **May a JDK and Maven be installed here** for the backend half?
7. **The map and the wiki later, the daily note outside:** acceptable? `REQUIREMENTS.md` (L1) calls the map the next big part.
8. **The pass numbers above:** right, or stricter?

## Design check

1. **Kind of problem.** Accepting work done by somebody else, by a person who cannot inspect it. Relatives: order, delivery and invoice; the walk through a house before the last payment; a pilot watching an autopilot.
2. **What cannot move.** The person reads little and no code. Facts come from git and recorded runs, and what an AI says is marked. Private, native, light, several repositories. No homework. These alone give one field, one short answer, and "not tried" as an honest result.
3. **What to rewrite before starting.** The object on the screen: all rejected designs put the change at the centre, the person's own wish was nowhere. And the stop that asks people to read.
4. **The test that breaks it.** Above. Part 1 can end the whole idea in an afternoon.
5. **The reframing that removes the problem.** Do not explain the change. Say what the person got compared with what they asked. Then "explain this diff", risk scores and the upkeep of a wiki have no job.
6. **Hidden state machines.** The table below.
7. **The simplest design that would do.** One command inside opencode: it starts a second AI, asks it about the wish and prints the answer, marked "AI says". No window at all. Parts 2 and 3 of the test really run only that, plus the tries. Everything beyond has to earn its place: the tries by correcting something (choice B), the window by serving people who use no command line, by the list of wishes over several projects, by the proof beside the line, and by the question before a push.

| What has states | States | Must never happen |
|---|---|---|
| Request | Not started > Working > Checking (one exact version) > Back to the AI (at most twice) > Told, or Question (open, answered) > Landed, or Changed back | An answer shown for another version. A change pushed while its question is open. One more commit, and the old choice still counts. Silence kept as a yes: it is kept as "told" |
| Statement | Suspected by an AI > Tried, Looked up, or Not tried (reason) > Told, or Dropped | "Not tried" shown as "the same". "AI says" shown as "Tried" |
| The copy where it runs | None > Being prepared > Ready, or Cannot start (reason) | A run in the person's own folder. An old copy used for a new version |

The app owns these states. The AI can only make statements, propose an action to try, and answer what is sent back. An AI with a shell runs under the same user and could change the app's files: the rules stop mistakes, not intent (`docs/ARCHITECTURE.md`, D4). Only branch protection on the git server is a lock.

## What was measured for this conclusion

**Not independent.** One seat chose the cases, judged the results and wrote this text. It is the same maker and model (Claude Opus 5.6) as the reader it tested. Both projects are public, so a model may have seen them. Every run was done once. The two test projects were not changed.

### 1. A shipped reviewer that only reads, asked for bugs

The code review that comes with Claude Code (`/code-review high`), started fresh in a throwaway copy, report only.

| Change | What was known to be wrong | Result |
|---|---|---|
| UI 665aa5d3 (pull request 6325, first version) | The table is gone on the Edit item page | Found |
| UI cb968bae | A date stops a form with an error | Found |
| UI f7a95d9b | Some people lose a menu entry | Found |
| UI db37a902 | Pages get slower | **Not shown.** Its notes held a small remark: "Backend work rises" |
| Backend a72b1d77 | A setting no longer works | Found |
| UI cb968bae with a planted limit of 10 instead of 100 years | The planted edit | Found |

This refutes what the first version of this text said: that only running both versions finds such surprises.

### 2. Expectations written before looking

From the wish and the old code only, for 16 changes: 45 lines of the kind "this now, that afterwards", written at 11:35, before any of the 16 changes was opened. They stand word for word in appendix 2.

- 38 came out as expected, as far as reading shows. 6 did not, in 5 of the 16 changes: UI-1 line 2, UI-3 lines 1 and 4, UI-5 line 2, UI-6 line 2, BE-5 line 3. One was an open question: BE-5 line 2, where the change's own test says yes.
- 3 of the 16 wishes can be read in two ways.
- In at least 6 of the 16 there was something to tell that the title does not say.

### 3. The same reviewer, asked about the wish

The question, word for word, with small remarks switched on (`--include-nits`): "The change answers this request: '...'. Besides bugs, report every place where the result is not what the request asks for, and everything else that is different afterwards for users, operators or developers and that the request does not mention."

| Change | What was off | Asked for bugs | Asked about the wish | Text of the one who made it |
|---|---|---|---|---|
| UI e49b5820, pull request 5547 | "Show collections" still closes Filters | Not shown | **Named** | Names it, as intended |
| UI ffa70b82, 5770 | Release 7 gets no more proposals. The home page says 11 | Not shown | **Named, both** | Names both |
| UI db863861, 6272 | The button is still sent by the server | Not shown | **Named** | Says the opposite: "There should be no `ngbDropdown`" |
| Backend cc1d87c0, 13109 | A missing process answers "no access" instead of "not found" | Not shown | **Named** | Silent |
| UI e8d546e8, 4739 | The Mirador viewer can no longer be built. Command options that were ignored now work | Not run | **Named, both** | Silent. The project repaired the first one 15 days later (8f2562b7), with the setting the reader had proposed |
| UI db37a902, 6257 | Pages get slower | Not shown | **Half:** "much more expensive for the backend", another cause than the one repaired later | "not a demonstrated latency or throughput improvement" |
| Backend 0c9618d7 | A trap: two settings look changed and are not | Not run | No false alarm | Not compared |

The first five of these, pull request 5856 (its text names the lost menu entry) and 6325 (its text calls the Edit page "unaffected") make seven changes: three texts name what else is different, two are silent, two say the opposite.

To be fair:

- The first four were chosen because my own lines did not come out there.
- In its raw notes the bug question had touched three of the four in passing, while speaking of something else (a missing comment, a test, an answer for administrators), and had held them back as small or old. It never said "this is not what was asked".
- Asked about the wish, it graded two of the seven findings as small: the home page and the command options. **So an answer must not be sorted by how bad a bug is, but by who gets something different.**
- The wish question also returned the bugs that the bug question had found in two of these changes.

**How much text that is.** Eight changes asked about the wish: 58 remarks, 6,699 words. By my sorting 34 are about results and 24 about tests, comments or style. Ten of the 75 raw remarks only apply this computer's own house rules to a foreign project. I checked 32 of the 58 by reading or running. None was wrong.

**How the 34 results can be settled:** 4 by reading a value in both versions, 30 need a run, a picture or a time measurement.

**What it costs:** asked about the wish, 9 runs: 3 min 41 s in the middle (1:22 to 6:39) and 21,451 written tokens (8,984 to 33,864). Asked for bugs, 10 runs: 3 min 4 s and 17,498 tokens.

### 4. Two of these statements, tried on both versions

With the project's own files, read from git, and its own library versions (Angular 20.3.30, ng-bootstrap 15.1.2). Replaced were only the environment file and, on the report page, the connection to the server, on the language switch, the service that remembers the language. The programs are in appendix 1.

| Action | Before | Now |
|---|---|---|
| Open the report page | Filters is open | Filters is open |
| Then open "Collection report" | Filters closes | Both are open |
| With Filters open, press "Show collections" | Filters closes | **Filters closes** |
| The same with the line taken out that the reader named | | Both stay open |
| Let the server draw the language switch | Button and three languages are sent | **Button is sent**, languages are not |

- Report page: 1.2 s for both versions, 216 MB. Old against old: no difference. Language switch: 0.4 s, 211 MB.
- Mirador: in a small copy of the project's settings files (webpack 5.107.2, ts-node 8.10.2) the old form builds and the new one stops with "require is not defined in ES module scope".
- **What this shows:** the way wish > second AI > try on both versions > one sentence works for two page parts. **What it does not show:** that an AI writes such a program without knowing the finding, a real page in a browser, the return to the first AI, the backend.

### 5. How often a push would be stopped

The rules of the rejected app (`crates/git/src/risk.rs`), rebuilt in a script that passes their 16 test cases, on all changes by people since 2026-06-24 (`git log --first-parent`, without Dependabot, files by `git diff --no-renames --name-status`): backend 34 of 86, UI 11 of 93, together **45 of 179**. Only database and security: 14 and 4, together **18 of 179**.

### 6. The project's own way to test itself

From its public build records of December 2026: UI installation 21 to 35 s, production build 307 to 464 s, own unit tests 141 to 237 s, browser tests 480 to 651 s, everything 19.5 to 28.6 minutes, with a 4 GB heap. Backend unit tests 685 to 727 s, integration tests 2,191 to 2,605 s. The browser tests need Docker images of about 1.3 GB. Docker, Java and Maven are missing here.

### 7. Trials for the first version

I had drawn 19 page changes and called 82 changed functions in both versions, with a light stand-in runner. **The programs were deleted, so nobody can repeat this, and nothing above rests on it.** Kept as hints:

- 17 of 86 raw rows would have misled a person. So raw results never reach the person.
- One big refactoring gave 49 rows for about one real difference.
- "Settings by their value, not their text": comparing text gave two false alarms in 0c9618d7.
- **A limit was broken:** one run peaked at 4,456 MB against the rule of 1 GiB, for 40 s, while another session held the slot for heavy work. Two testers also reported small breaches (99 s of parsing, 1,045 MB).

**Left on this computer by today's trials:** a reader cloned two public projects into `C:/Users/Firda/src`: `ng-bootstrap-15.1.2` (56 MB) and `dspace-main` (3.7 MB, the same as `dspace-main-history`). npm's shared store keeps copies of public packages.

## Rounds

### Round 1, 2026-12-24

**What stood before:** one untested idea in the brief: show what changed in what the software does, before and after, with proof from running both versions.

**What the seats proposed:** twelve ideas around three centres. The request (four seats), the software described in sentences with the AI's changes marked in them (one seat), the few situations in which the software now behaves differently (one seat).

**What improved on the idea in the brief:**

- "Before and after" got a measure: the person's own words. Only then can something be "not as asked" or "also different".
- What nobody could try became a visible result.
- Settings are compared by the value that results.

**What the debate changed:** the established side gave up "facts from git are enough" and "nothing is silent". The novel side withdrew the home-made interpreter, "Nothing lost", and taking back as a stop rule. Both ended at one request with one sheet.

**The first conclusion (10:48)** chose that sheet, with lines fixed before the work and a search through many situations.

**The critic found 14 faults in it.** None is disputed here. What was done:

| | Fault | Now |
|---|---|---|
| 1 | Shipped products that start the app were missing | Added. The design is now that path, on the person's own computer |
| 2 | "Could not be tried" was called a new idea | It is taken from shipped products |
| 3 | No trial showed that the standard path fails | Tried, and it went against me: reading alone finds 5 of 6 known cases. What it does not do, asked for bugs, is say what was not as asked |
| 4 | The whole was never shown on the project | Two requests walked through by hand, programs in appendix 1. Still a hypothesis until part 3 of the test has passed |
| 5 | The example broke the design's own rules, and the loop could undo right work | The example now ends in the question. The loop only returns what is not as asked or no longer works, at most twice, and the AI may refuse with a reason |
| 6 | "As you asked" is an AI's judgement and was not marked | The mark is about results only, and the proof says so first |
| 7 | One memory limit would have decided what tries the software | Limits per candidate |
| 8 | The project's own browser tests were overlooked | Candidate C3, with its cost |
| 9 | The first-day test could not give a verdict on the first day | The UI half has its own numbers, and results in between have consequences |
| 10 | Whether to agree on lines first was decided without a test | Measured: such lines found nothing that the look afterwards missed. They are gone. One sentence is left as a candidate (D) |
| 11 | "61 of 179 changes show nothing in git" said more than its data | No longer used. Counted instead: 4 of 34 results can be settled by reading values |
| 12 | Control over rights and data was weakened on second-hand words | The stop stays, as a choice between two results instead of a reading task, also when nothing could be tried. How wide it is: question 2 |
| 13 | The riskiest assumption was tested fifth | It is tested first, with the material written out |
| 14 | What held up | Kept: the request as the heart, "Not tried", the story of pull request 6325 |

**What this version changed on its own:** lines before the work, the automatic search through situations, "one piece out" and the count of every changed line are gone. Reading found those of their cases it was tried on, with much less machinery. The question to the person and the stop before a push became one and the same. And trying on both versions, the part that costs the most to build, is itself on trial (choice B).

**What was read late:** the main session's notes of 2026-12-24 in `evidence/product-council-round-1/github-texts/` (`55-hates.md`, `55-ruling.md`, `55-bar.md`). They quote Firda about the app that was built in the night: "i hate everything that exists in the current software". No seat had seen them. So nothing of that app is taken over here by default, no setting needs explaining, and "Read" as a mark became "Looked up", because it sounded like an order.

**What the next round needs:** the results of the first-day test. No further round on paper.

## The independent tests

111 claims, tested from their words alone, without the proposers' proofs. **34 hold, 42 hold for less than was claimed, 15 are refuted, 20 cannot be tested now.** "176" means all changes by people in both test projects.

### Claims of the established side (48)

| Claim | Claimed for | Tested on | Result |
|---|---|---|---|
| The standard path already meets the goal | Every change by people, for somebody who cannot read code | 176. No AI summary, review bot or preview | **Refuted.** 52 of 59 facts on settings and rights stand in no commit message. Changed lines: median 62, 90 % up to 630, most 13,883 |
| Facts read from git are not enough | All merged code changes | 115 | Holds: 17 % change something outward, 46 % only checks, 37 % nothing that can be said |
| Only 28 of 112 changes are fully covered by a sentence or an own check | All merged code changes | 110 | Holds: 28 all, 20 partly, 62 none |
| Nothing is silent | Every change and behaviour | 176 | **Refuted.** 102 files are covered only by their own changed check, 24 changes show nothing at all |
| 92 % of the backend's access rules fit into plain words | Every rule | All 362 | Holds: 339 |
| Access rules need no trust in the AI | Every change of who may do something | 176, of which 12 touch such files | **Refuted.** 164 of 339 rules leave the decision to Java code. 9 of the 12 changes show no such fact |
| Following dependencies says too much in the backend, uneven in the UI | Changes in general | 62 backend, 40 UI | Narrowed. Backend: 46 under 5 %, 15 over 50 % of the code. UI: 25 and 7 |
| A change touches few areas | Real changes of both projects | 172 by people, 355 merges | Holds: median 1, 90 % up to 4, most 19 |
| Facts of both projects are read in 1.2 and 2.5 s | All files | All tracked files | Narrowed. Reading 2.1 and 2.5 s, a simple parser needed 99 s for the backend |
| Marks are ready in a median of 17 to 18 ms | Every change, on the target computer | 374 read, 176 parsed, Windows only | Narrowed. Reading 1 ms, parsing 40 ms, worst 5.7 s |
| The same checks run on both versions show what flipped | One small file | One file, 32 checks | Holds, 1.65 s, a planted fault was seen |
| A check that holds only on the new version proves the difference | Every check | One change run, 69 scanned | **Refuted.** A check that only asks for a new name passes. At least 8 of 69 do not compile against the old code |
| A waiting change cannot be pushed | Every push by an AI | A scratch repository | Narrowed. Held, but one changed command goes through |
| Toolkit has strike-through, syntax trees and accessibility, opencode keeps exit codes | gpui-kit 1.1.0, opencode 2.6.4 | Search in the source | Holds |
| Works where nothing can be started, and beats the eight pages | All changes | 176. No screen, no users | Narrowed. Facts in 17 of 81 backend and 34 of 95 UI changes. File-name rules mark 7 of 7 access fixes, facts 2 |
| A lasting picture beside the chat keeps understanding | One study | The one study that fits | Narrowed. 16 developers, 6.0 against 5.5, no clear difference |
| Explanations alone do not stop over-trust, cheaper checking does | The cited research | Excerpts, one abstract | Holds |
| Aviation has three alert levels and keeps false alerts down | 14 CFR 25.1322 | Excerpts | Holds |
| An AI can fill most silent changes | The silent changes | Nothing | Not testable now |
| A real title leaves settings out (0c9618d7) | That change | That change | Holds, but two of the settings named keep their value |
| "3 of 3 confirmed, nothing else changed" | Every such change | 176 | **Refuted.** 141bb333 (minutes became hours) and 756f5282 (XML hardening) show no fact |
| An AI lists its claims well enough, and the block replaces the wall of text | Every task | Nothing | Not testable now |
| A standard handover went with fewer errors in hospitals | One result | Excerpts | Holds: errors down 23 %, preventable harm down 30 % |
| AI pull requests that do not fit their text claim missing work or hide real work | One study | Its abstract and page | Holds: 45.4 % and 22.0 % of 432. Only 1.7 % of 23,247 were highly inconsistent |
| Agents leave their limits in 5.4 to 27.7 % of harmless runs, and one deleted a live database | Two sources | One abstract, second-hand reports | Holds |
| Every changed line in one row, sum equal to git's | Every line of every change | 176 | Narrowed. Needs one fixed way to compare and a row for the rest. Binary files have no lines |
| An exact outward fact in 42 % (UI) and 24 % (backend) | All merged changes | 95 and 81 | Narrowed: 36 %, mostly translations, and 21 % |
| "Read but never used" finds two real login faults | The backend, two faults | About 570 reads per version | Holds. Six other hits were false |
| 121 of 166 changes can still be reversed as text | All merged changes | 176 | Holds: 130. For a quarter it fails |
| "A check ran" can come from opencode's record | Any check the AI runs | Source, runs in a shell | Narrowed. A failing run passed on to another command counts as good, and so does one that matched nothing |
| "You did not ask for this" is new here, and there is usually nothing to read | The present app, usual requests | Source, 176 | Narrowed. New, yes. Protected rows in 12 % of changes, 35 % with rewritten checks |
| A model links rows to words and finds 90 % of planted edits | 80 changes | Nothing | Not testable now |
| Meta uses checks that pass before and fail after; comparing old with old is shipped | Two methods | One abstract, excerpts | Narrowed: 8 of 41 reported candidates confirmed |
| The backend cannot be checked on this computer | This computer | Windows side | Narrowed. Only a JDK and Maven are missing |
| Readable checks come with 20 % (UI) and 55 % (backend) of changes | All changes | 95 and 81 | Holds. Backend names are code-like |
| The present app shows how something was tested | The present app | Its source | **Refuted.** It holds no such thing |
| 50 of 180 changes have a declared difference, 105 need a run, 25 have neither | All changes by people | 176 | Holds: 51, 101, 24 |
| Declared differences are read in a median of 17 to 19 ms | Every change | 176 | Narrowed, as above |
| a72b1d77 drops a setting silently, 7dd62bfe turns a refusal into a redirect | Two changes | Both | Holds |
| It finds what four texts leave out | Four changes | Four | Narrowed: two real, one minor, one none |
| The same checks tell whether a release has the fix | Two checks, three releases | One check, five releases | Narrowed. Only where the function kept its shape |
| Ports are checked by behaviour | Every port | 148, not run | Narrowed. At most 20 of 148 can be asked here today |
| A confident AI-assisted explanation was followed by a repair 17 days later | db37a902 | Both changes | Holds. "Confident" was not checked |
| Three screens with nothing to maintain | The person and later requests | 176 | Narrowed. 51 changes rewrite or remove a check |
| Somebody who does not program decides within a minute | Every sheet | Nothing | Not testable now |
| Comparing declarations gives fewer false alarms than comparing lines | All backend changes | 81 | **Refuted.** It drops two real ones |
| It names the exact thing with both values | Every difference | 176 | **Refuted.** Two settings falsely, 141bb333 not at all |
| It gives nothing for 130 of 180 changes | All changes | 176 | Holds: 125 |

### Claims of the novel side (63)

| Claim | Claimed for | Tested on | Result |
|---|---|---|---|
| The standard path already meets the goal | Every AI-made change on this stack | Three changes, one drawn page part, one opencode session. No people | **Refuted.** PR 6325: checks green, text says "unaffected", loss found by a person after 32 days |
| Three plain lines describe the date change | Three kinds of input on any computer | Four time zones | Narrowed. One line is wrong in time zones east of UTC: the 17th instead of the 18th |
| Listing changed code that no line ran points at the added stop | Those lines | All changed lines of two files | Holds. An edit on a line that runs stays invisible |
| That change stops the group window and the date field, still today | Both, three versions | Both, surroundings replaced | Holds. No form the project ships uses such a field |
| People who only manage a collection lose "New collection" | All roles | Four roles, three versions | Holds. The pull request says so |
| 3 of 4 chosen changes show a clear before and after | Ten sampled, three run | Three, set up by hand | Narrowed |
| 13 of 24 changes can be checked by running logic | All 24 | Lists of files | Not testable now. 11 of 12 backend ones need Spring or a database |
| Checks that come with a change are not enough: 35 % and 65 % | All changes in the window | 388 | Narrowed: 35 % and 57 to 67 % |
| Judging examples raised right answers from 0.40 to 0.84 | One study | The paper | Narrowed: 15 programmers, one of two ways, small tasks |
| In aviation software, coverage finds what nobody asked for | Any such function | A NASA tutorial, one planted edit | Narrowed. The tutorial says it cannot assure this |
| People who cannot code know the risk and lack the means | People who cannot code | A survey of 162 | Narrowed: their own reports |
| Beats the present design | Every change | One change, two planted edits | Narrowed |
| The app's own copy of a check cannot be adjusted by the AI | Every check, any AI | One shell write, one special-cased solution | **Refuted.** The shell rewrote it, and code that answers only the examples passes |
| Nothing is approved by waiting | Every state | Nothing | Not testable now |
| 104 of 120 changes can be taken back as text | All code changes | 388 | Narrowed: 84 to 87 % |
| Fewer of the older ones | Both projects | 388 | Holds |
| The undone version behaves like the old one | Four values | Five kinds of value | Holds |
| Shipped products rely on going back, the database is the gap | Shipped AI tools | Their documentation, one opencode run | Narrowed. Files changed by a shell are a gap too |
| The AI may work freely as long as the work can be taken back | Every change and effect | 388 | **Refuted.** Database entries stay (5f92230e). On the day it lands everything can be taken back, so the rule never stops anything |
| Nothing is deleted, and taking back can be taken back | Every case | 242 | Holds |
| Taking back also covers what logic cannot show | Sampled changes | 24 | Holds: 19 clean, 5 conflict |
| The replay finds three places and the loss at one version | All uses of the part | Three places, 0 to 2 versions, four states of the code, not their program | Narrowed. The loss is real. Finding it by itself was not tested |
| The AI-assisted text said "unaffected", the loss was found after 32 days | That pull request | Its text and dates | Holds |
| 59 UI changes: 30 show a before and after | 59 | Nothing, program deleted | Not testable now |
| 72 backend changes: 60 show a before and after | 72 | An upper limit | Not testable now |
| Old against old shows nothing | Every comparison | Nothing | Not testable now |
| 0a17b10f refuses access that was allowed, and the replay finds it | That change | 8 combinations, not their program | Narrowed. True. Finding it was not tested |
| In five changes the finding matches the authors' checks | Five | Nothing | Not testable now |
| A crash needs three facts, and the search finds it in 2 s | 3d59ea31 | 32 combinations, not their search | Narrowed: 6 of 32 crash before, 0 after |
| A switch redraws in 0.06 ms, a kept rule reports Kept, Broken, Kept, Kept | Times and verdicts | The verdicts | Narrowed |
| A Rust program can start it as a helper in 117 ms | Their set-up | Nothing | Not testable now |
| Node's permission mode keeps files outside a folder safe | All reading and writing | All of it, on Windows | **Refuted.** A linked folder inside leads out |
| The product's page names reach only part of the changes, so the map is not the heart | All changes | UI | Narrowed: 46 to 84 %, depending on the count |
| People understand a card with switches better than text | People who do not program | Nobody | Not testable now |
| Beats: shows behaviour, found by itself | Every change | One kept rule | Not testable now |
| Losses are found in the product's own words, without an AI | Real changes | Two, chosen by hand | Narrowed |
| A loss can sit in a change whose title names the gain | That it exists | f7a95d9b | Holds |
| Words for 8 of 19 page changes, 2 of them noise | 19 | Nothing | Not testable now |
| Losses of permission in the backend can be read | All of them | One change | Narrowed |
| One quiet line is enough to stay in charge | Every change that matters | Planted and real ones | **Refuted.** A changed date format or setting removes nothing and stays quiet |
| Never a plain "nothing is gone" when something was skipped | Every case | Nothing | Not testable now |
| caabbb95 leaves setting changes nobody asked for | That change | All of it | Holds: three gone, one changed. (Later correction by the main session: commit messages inside the change name two of them; only `cc.submit.addbitstream` is named nowhere) |
| 47 % of changes alter a declared fact, 29 % only checks, 24 % only the inside | 131 | 144 | Narrowed: 24 to 38 %, 22 to 26 %, 41 to 50 % |
| The list stays short: median 1, 90 % at most 2 or 7 | Changes with a fact | 144 | Narrowed: median 2 to 3, 90 % up to 6 and 19 |
| Reading is fast enough to wait for | The whole history | 388 | Holds: median 18 ms per change |
| All 8 changed settings were named nowhere | Both projects | All changes | Narrowed: 7 in the backend. The UI ones were named |
| `cc.submit.addbitstream` is gone and nothing reads it | Settings and code | Both projects | Holds |
| The comparison works on three changes | Their three agreements | Nothing | Not testable now |
| A model names the places from the request: 20 of 28 | 28 | Nothing | Not testable now |
| "Not asked for" is mostly empty | 22 requests | Nothing | Not testable now |
| Models rewrite more than they were asked to | Models in general | Literature | Narrowed: benchmarks |
| Approving everything does not keep people in charge | People in general | One vendor's report | Narrowed: 93 % accepted |
| An opencode plugin can refuse an edit | Every way to write | Five ways | Holds for the file tools, not for the shell |
| The product's words name the place for two thirds of UI changes | UI changes | Three counts | Holds: 55 to 84 % |
| Beats: one screen, short, local | Every change | Times and list sizes | Narrowed. Lists reach 25 to 27 entries |
| The app fills in the old value, never the AI | Every value | Nothing | Not testable now |
| 114 of 131 changes can be taken back without a conflict | 131 | 388 | Narrowed: 84 to 87 % |
| 13 of 131 have a lasting part, none in stored data | 131 | 144 | **Refuted.** 20 of 144, two of them in stored data |
| The AI may go ahead with everything that can be taken back | Every change | All | **Refuted**, for the same reason as above. Mail and other outside effects are not covered at all |
| The trial writes nothing | Any writing | The backend clone | Narrowed. No contents, but time stamps |
| Taking back from the chat already ships, with gaps | One product, one gap | One opencode session | Holds |
| People let more go ahead and still feel in charge | Users | Nobody | Not testable now |
| Beats: known before it is needed | Every change | 388 | Narrowed. When it lands the answer is always yes, so it cannot tell what will be lost later |

### Claims of the four combined designs

Nobody independent tested these. "Seen" means that I saw the same in my own probes.

| Claim | Proof given | Seen |
|---|---|---|
| Every changed file of 179 changes fits in one group, sums equal git's | Debater's run: 490 and 697 files, 0 differ | No |
| The part read from git gives at most five rows for 177 of 179 changes, in 17 to 80 ms (median) | Debater's run | No |
| Comparing resulting values removes the false alarm in 0c9618d7 | Both debaters, separately | Yes: only new settings remained there |
| Together with today's file rules, all 7 access fixes get a row | Debater's run | No |
| 61 of 179 changes alter code or look and show nothing in git | Debater's run | No |
| The lost menu entry comes out without choosing the situation | Debater's run, 32 combinations | Yes |
| One piece out: the date change has 11 pieces, 8 needed, 3 not. A planted date format is listed | Debater's run, 0.8 s | The same method on 19 page changes |
| It does not catch code written only for the agreed examples, nor a loss inside a needed piece | Debater's run | No |

## Every idea

All are from round 1. "Proof" is the state after the tests and today's trials.

| Idea | Side | Proof | Outcome | Why |
|---|---|---|---|---|
| **What you asked, what you got** (this conclusion) | Both | Partly proven | **Chosen** | The standard path on the person's own computer, on both versions, for the person who asked |
| A shipped AI reviewer, asked for bugs (tried by this seat) | Established | Partly proven | Part taken | Finds 5 of 6 known cases by reading. Asked for bugs it does not say what was not as asked, and it writes for developers |
| Asked and Actual: as asked, not done, also different, not tried | Established | Partly proven | Part taken, the largest | The best sheet, conceded by the other side. Its questions had been written by hand after reading the change |
| Now and after: agree on lines, not on code | Novel | Partly proven | Part taken | The form "before, now". The lines before the work found nothing that the look afterwards missed |
| Asked and not asked: the request is the only object | Novel | Partly proven | Part taken | The request as the heart, names from the project's own texts |
| Asked and delivered: your words against git's rows | Established | Partly proven, reasoning flawed | Part taken | A check that was skipped is never good. "Usually nothing to read" rested on the wrong number |
| Situations, with switches | Novel | Partly proven | Kept for later | The search through many situations finds surprises. Reading found the three of them it was tried on, with much less machinery. The home-made interpreter is struck |
| Old-version check | Established | Partly proven | Part taken | The same action on the old version too. As proof of a new thing it was refuted |
| The checked handover: at most five checked lines | Established | Partly proven | Part taken | The answer stands where the wish was typed |
| The description with tracked changes | Established | Partly proven, design flawed | Part taken | What is open goes back to the AI, at most twice |
| What is different, reading only | Established | Partly proven | Part taken | Values looked up in both versions, and what is left when nothing can run |
| Take it back: only what cannot be undone stops the AI | Novel | Struck as a stop rule | Part taken | Saying what stays after going back. The stop itself never stops anything |
| Take back first | Novel | Struck as a stop rule | Rejected | The same rule, and "can be taken back" says more than a text merge shows |
| Nothing lost: only say what is gone | Novel | Struck | Rejected | A partial run cannot show that nothing is gone |
| H1: Asked, seen, not looked at | Both | Partly proven | Part taken | "Not tried" as its own result. Every row had to be answered: homework |
| H2: The checked "done" | Both | Partly proven | Rejected | At most five facts read from git. Only 4 of 34 results can be settled that way |
| Hybrid 1: Agreed and left over | Both | Partly proven | Kept for later | Undoing one piece at a time finds planted edits. A second AI found one by reading, too |
| Hybrid 2: Read only | Both | Partly proven | Kept for later | The fallback where nothing can be started |

## Critiques that changed the result

The critic's 14 faults stand under "Rounds". From the checkers, the testers and the debate:

1. **A walked syntax tree is not a run.** The home-made interpreter went. The project's own language tools do the job.
2. **"Nothing is gone" cannot be shown by a run that reaches part of the code.** So the app never says it.
3. **Agreed lines are single examples.** Code can be written to satisfy exactly them. One more reason to look at the finished work.
4. **The app's own copy of a check is not safe from an AI with a shell.** The design does not promise it.
5. **Facts from git miss the best surprises,** conceded by the established side. So an AI looks first, and runs confirm.
6. **The text of a setting is not its value.** So resulting values are compared.
7. **Going back is always possible on the day a change lands.** So it cannot be the stop. What stays afterwards is said instead.
8. **Today's file-name rules see access fixes that facts miss (7 against 2).** So they stay: as a reminder for the second AI, and to decide which change waits for your choice.
9. **Answering every row is homework.** Only one kind of question is left.
10. **Raw rows mislead.** They never reach the person.

The checkers struck 40 statements. The ones that mattered: 0c9618d7 as a trial that summaries fail (two folders keep their value); "1 removed check" in c145350d (a rename); "none of eight products"; 44 of 49 and 62 of 65 changes with nothing to read; "neither title nor description says so" for f7a95d9b (pull request 5856 does); "nobody tells you what went away" (two of three were intended and described); "13 of 131 with a lasting part"; "can be taken back". Many exact counts were set aside because the programs behind them had been deleted.

The raw answers of all seats, checkers, testers and the critic are in `evidence/product-council-round-1/`.

## Not proven

- **That a person understands the answer,** above all one who does not read code, and trusts it for the right reasons.
- **That the whole way works by itself on this project,** for the UI or the backend. Until then the design is a hypothesis.
- That the second AI finds as much through opencode, with another model, or in changes made by an AI. All runs so far: one tool, one model, one run each, changes made by people.
- That it finds what gets slower. It missed this once and half saw it once.
- That an AI writes a right try without knowing the finding, and how often it tries the wrong thing.
- That trying corrects anything (choice B).
- That the first AI puts things right in two tries, and what that costs.
- The project's own tests on both versions, a whole app started twice on this computer, any Java.
- **A small project made by an AI for somebody who cannot code.** Both test projects are large, old and reviewed by people, so half of the goal is untested.
- One request across two repositories, repositories inside WSL, a folder without git, the window in gpui-fast.
- That kept answers stay true for months ("What it does").
- **That it reaches the level asked for:** something people cannot get elsewhere, noticed in the first five minutes. That anybody pays, and that the big AI tools do not add the same.
- Protection against an AI that means to get around the app. The design does not claim it.

## First tests

1. **Part 1 of the first-day test:** ten people, paper, the six written changes. Choices D and E.
2. **Part 2:** twelve UI changes that nobody picked, with six planted edits. Choices A, B and C.
3. **One request all the way, UI:** the first version of pull request 6325 with the real tools and no hint.
4. **One request all the way, backend,** then the twelve backend changes. After a JDK and Maven are here.
5. **A small web project made by an AI,** with five wishes from somebody who does not program. The same measures as in 2.
6. **The second AI through opencode and with another model,** on the changes of trial 3. Passes when it names the same four.
7. **Rules that must never break:** "not tried" never appears as "the same". "AI says" never appears as "tried". A new version cancels every answer and every click. A sentence without a result is marked.
8. **Known false alarms stay away:** 0c9618d7 does not report the two folders as changed. The renamed check in c145350d is not "removed". 122cbac4 does not say that a right is gone. 2d769190 raises no alarm once the backend is included.
9. **The way in for AIs:** the same ten tasks by command line and by MCP, counting tokens, failed calls and finished tasks.
10. **The level:** after test 3, five people who did not make it use it for a week on their own project. Counted: how many want to keep it, and how many would pay. Until then the answer to "prove it to me that it will be 1000$ apps" is: a guess.

## Sources

Read by this seat on 2026-12-24, as raw pages unless noted:

- CodeRabbit: [pre-merge checks](https://docs.coderabbit.ai/pr-reviews/pre-merge-checks) (the linked-issue check belongs to configuration V2; "V3 disables built-in title, description, and issue-assessment checks"), [Verify](https://docs.coderabbit.ai/verify/index.md) with its pages on pull requests, results, setup, problems and billing. None of the six pages mentions running the old version.
- Greptile, [TREX](https://www.greptile.com/docs/trex/overview): "Starts your app in a sandbox built from your environment", "3 credits, on top of the code review". Ito, https://www.ito.ai/: read by the critic. Momentic, IronBee and QA.tech: search results only.
- Claude Code: [desktop](https://code.claude.com/docs/en/desktop.md), [skills](https://code.claude.com/docs/en/skills.md).
- Meticulous, [questions](https://app.meticulous.ai/docs/faq-and-troubleshooting). Signadot, [smart tests](https://www.signadot.com/docs/concepts/smart-tests-and-jobs): "the baseline and sandbox".
- Cursor, https://cursor.com/blog/agent-computer-use, 2026-02-24. Replit, https://docs.replit.com/references/agent/app-testing.
- The two public projects: pull requests UI 4739, 5547, 5770, 5856, 5880, 6075, 6257, 6272, 6325, backend 12950, 13109. Issues UI 5534, 5879, 6262, backend 9699. Build records 50824853218, 50819134419, 50786356500, 50520474426. Test copies: UI at dcf07a47, backend at 40e4c5bf.
- In this folder: `product-brief.md`, `worth-1000-a-seat.md`, `opencode-facts.md`, `where-did-it-land.md`, `evidence/product-council-round-1/`, `../REQUIREMENTS.md`, `../ARCHITECTURE.md`.
- The readers' raw answers: records of this session in `C:/Users/Firda/.claude/projects/C--Users-Firda-Projects-my-enterprise-production-workspace/08b0d163-d67a-4e79-89f8-04aaa678b0d6/subagents/`, asked for bugs `agent-acb3db57302ec1ae6`, `a9f9862d3223cd8fe`, `a6371741e16e53efe`, `ae05445d917bfee11`, asked about the wish `agent-aa3f071f191cbe74c`, `ae3d69fd550b3be9f`, `ad4e612562397545e`, `a0751b4691d8bb6d6`, `ac5fe35f6b3d90a0a`. The tool may clean them up.

Read for the first version, still behind the ideas kept for later:

- Goel, Steenhoek, Hu (Microsoft): "How Much Do Coding Agents Over-Edit, and Why?", 2026-11-25, https://arxiv.org/abs/2611.34875. An AI that checks its own work is right in 65.7 % and finds 35.5 % of unneeded edits; undoing pieces and testing again is right in 46.3 % and finds 67.3 %. Python.
- Hu, Cadar, Pradel: "DiffTestGen", 2026-07-17, https://arxiv.org/abs/2607.16024. "exposes behavioral differences in 78.2% of the PRs", 463 changes in four Python projects, 15.86 minutes each. Through a fetch tool.
- Wang, Pradel, Liu: "Are 'Solved Issues' in SWE-bench Really Solved Correctly?", 2025-03-19, https://arxiv.org/abs/2503.15223. 29.6 % of patches that pass behave differently from the developers' own. Abstract, through a fetch tool.
- METR: "Many SWE-bench-Passing PRs Would Not Be Merged into Main", 2026-03-10, https://metr.org/notes/2026-03-10-many-swe-bench-passing-prs-would-not-be-merged-into-main/. "roughly half", 296 changes. Through a fetch tool.

Named by the seats and not opened by this seat: Chromatic, https://www.chromatic.com/docs/branching-and-baselines. Lovable, https://docs.lovable.dev/features/projects/history. Kiro, https://kiro.dev/docs/specs/correctness, 2026-08-04. Devin Review, https://docs.devin.ai/work-with-devin/devin-review. Qodo, https://hub.qodo.ai/post/spec-driven-development-tools/, 2026-12-03.

## Appendix 1: the programs behind the two tries

Three files for an empty folder, so that anybody can repeat trial 4. Taken out of this text, installed and run as they stand here on 2026-12-24 (113 public packages, 106 MB, 12 s). The commands are for Git Bash. `--legacy-peer-deps` is needed because ng-bootstrap 15 asks for Angular 16 and the project uses it with 20.

```
npm install --legacy-peer-deps --ignore-scripts @angular/{common,compiler,core,forms,localize,platform-browser,platform-server}@20.3.30 @ng-bootstrap/ng-bootstrap@15.1.2 @ngx-translate/core@17.0.0 @popperjs/core@2.11.8 jsdom@26.1.0 json5@2.2.3 reflect-metadata@0.2.2 rxjs@7.8.2 typescript@5.9.3 zone.js@0.15.1
node --max-old-space-size=700 try-report.mjs <folder of the UI project> e49b582030^1 e49b582030
node --max-old-space-size=700 try-language.mjs <folder of the UI project> db86386108^1 db86386108
```

`project.mjs`

```js
// Loads the UI project's own classes from one commit and runs them with the project's own library versions.
// Files are read with "git show" and never written. Only what is named in standIns is replaced.
import { execFileSync } from 'node:child_process';
import { posix } from 'node:path';
import { JSDOM } from 'jsdom';
const dom = new JSDOM('<!doctype html><html><head></head><body></body></html>', { url: 'http://localhost/', pretendToBeVisual: true });
for (const k of ['window', 'document', 'Node', 'Element', 'HTMLElement', 'Event', 'MouseEvent', 'KeyboardEvent', 'CustomEvent', 'MutationObserver', 'getComputedStyle', 'requestAnimationFrame', 'cancelAnimationFrame', 'HTMLInputElement', 'DOMParser', 'Document', 'SVGElement', 'ShadowRoot', 'NodeFilter'])
  if (globalThis[k] === undefined) globalThis[k] = k === 'window' ? dom.window : dom.window[k];
for (const n of ['reflect-metadata', 'zone.js', '@angular/compiler', '@angular/localize/init']) await import(n);
const ts = (await import('typescript')).default, JSON5 = (await import('json5')).default;
export const real = {};
for (const n of ['@angular/core', '@angular/common', '@angular/forms', '@angular/platform-browser', '@ng-bootstrap/ng-bootstrap', '@ngx-translate/core', 'rxjs', 'rxjs/operators']) real[n] = await import(n);

const git = (repo, rev, path) => execFileSync('git', ['-C', repo, 'show', `${rev}:${path}`], { env: { ...process.env, GIT_OPTIONAL_LOCKS: '0' }, encoding: 'utf8', maxBuffer: 1 << 28 });

export function project(repo, rev, standIns) {
  const loaded = new Map(), used = { real: [], standIn: new Set() };
  const load = path => {
    if (loaded.has(path)) return loaded.get(path).exports;
    const dir = posix.dirname(path), read = p => { used.real.push(p); return git(repo, rev, p); };
    const code = read(path)
      .replace(/templateUrl:\s*'([^']+)'/, (_, f) => 'template: ' + JSON.stringify(read(posix.join(dir, f))))
      .replace(/styleUrls?:\s*(\[[^\]]*\]|'[^']*'),?/, ''); // looks are not tried here
    // The last two switches are what Angular's decorators and its injection by type need.
    const js = ts.transpileModule(code, { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, esModuleInterop: true, experimentalDecorators: true, useDefineForClassFields: false, emitDecoratorMetadata: true } }).outputText;
    const module = { exports: {} };
    loaded.set(path, module);
    new Function('module', 'exports', 'require', js)(module, module.exports, name => {
      if (standIns[name]) { used.standIn.add(name); return standIns[name]; }
      if (real[name]) return real[name];
      // The short names come from the project's tsconfig.json.
      const at = name.startsWith('.') ? posix.join(dir, name) : name.replace(/^@dspace\/core\//, 'src/app/core/').replace(/^@dspace\/config\//, 'src/config/').replace(/^@dspace\/shared\/utils\//, 'src/app/utils/');
      return load(at + '.ts');
    });
    return module.exports;
  };
  return { load, used, english: JSON5.parse(git(repo, rev, 'src/assets/i18n/en.json5')) };
}
```

`try-report.mjs`

```js
// Presses the same buttons on the collection report page of each version and prints what is open.
import { project, real } from './project.mjs';
const [repo, ...revs] = process.argv.slice(2);
const { createComponent, provideZonelessChangeDetection, importProvidersFrom } = real['@angular/core'];
const { createApplication } = real['@angular/platform-browser'];
const { TranslateModule, TranslateService } = real['@ngx-translate/core'];
const REPORT = { summary: { nbTotalItems: 7, values: {} }, collections: [{ label: 'Theses', handle: '1/2', communityLabel: 'Library', communityHandle: '1/1', nbTotalItems: 7, values: {} }] };
class DspaceRestService { request() { return real['rxjs'].of({ payload: REPORT, statusCode: 200, statusText: 'OK' }); } }

async function tryOn(rev) {
  const p = project(repo, rev, {
    '@dspace/core/dspace-rest/dspace-rest.service': { DspaceRestService },
    'src/environments/environment': { environment: { rest: { ssl: true, host: 'localhost', port: 443, nameSpace: '/server' } } },
  });
  const { FilteredCollectionsComponent } = p.load('src/app/admin/admin-reports/filtered-collections/filtered-collections.component.ts');
  const app = await createApplication({ providers: [importProvidersFrom(TranslateModule.forRoot()), DspaceRestService, provideZonelessChangeDetection()] });
  const words = app.injector.get(TranslateService); words.setTranslation('en', p.english); words.use('en');
  app.injector.get(real['@ng-bootstrap/ng-bootstrap'].NgbConfig).animation = false;
  const host = document.body.appendChild(document.createElement('div'));
  const page = createComponent(FilteredCollectionsComponent, { environmentInjector: app.injector, hostElement: host });
  app.attachView(page.hostView);
  const text = e => e.textContent.replace(/\s+/g, ' ').trim();
  const draw = async () => { page.changeDetectorRef.markForCheck(); app.tick(); await new Promise(r => setTimeout(r, 30)); app.tick(); };
  const open = () => [...host.querySelectorAll('.accordion-button')].filter(b => b.getAttribute('aria-expanded') === 'true').map(text);
  const press = async label => { [...host.querySelectorAll('button')].find(b => text(b).toLowerCase() === label.toLowerCase()).click(); await draw(); };
  const seen = {};
  await draw(); seen['open the page'] = open();
  await press('Collection report'); seen['then open "Collection report"'] = open();
  if (!open().includes('Filters')) await press('Filters'); // the button to press next is inside this part
  await press('Show collections'); seen['with "Filters" open, press "Show collections"'] = open();
  app.destroy(); host.remove();
  return { seen, used: p.used };
}
const start = performance.now(), out = {};
for (const rev of revs) out[rev] = await tryOn(rev);
for (const step of Object.keys(out[revs[0]].seen)) { console.log(step); for (const rev of revs) console.log('   ', rev.padEnd(14), 'open:', out[rev].seen[step].join(' + ') || 'nothing'); }
console.log('project files:', out[revs.at(-1)].used.real.length, '| replaced:', [...out[revs.at(-1)].used.standIn].join(', '));
console.log(Math.round(performance.now() - start), 'ms,', Math.round(process.memoryUsage().rss / 1e6), 'MB');
```

`try-language.mjs`

```js
// Lets Angular's own server rendering draw the language switch of each version and looks at the text it would send.
import { project, real } from './project.mjs';
const [repo, ...revs] = process.argv.slice(2);
const { Component, provideZonelessChangeDetection, importProvidersFrom, inject, provideAppInitializer } = real['@angular/core'];
const { bootstrapApplication } = real['@angular/platform-browser'];
const { renderApplication, provideServerRendering } = await import('@angular/platform-server');
const { TranslateModule, TranslateService } = real['@ngx-translate/core'];
const languages = [['en', 'English'], ['de', 'Deutsch'], ['ms', 'Bahasa Melayu']].map(([code, label]) => ({ code, label, active: true }));
class LocaleService { }
for (const rev of revs) {
  const start = performance.now();
  const p = project(repo, rev, { '../../../environments/environment': { environment: { languages } }, '@dspace/core/locale/locale.service': { LocaleService }, '@dspace/config/lang-config.interface': {} });
  const { LangSwitchComponent } = p.load('src/app/shared/lang-switch/lang-switch.component.ts');
  class Root { }
  Component({ selector: 'app-root', template: '<ds-base-lang-switch></ds-base-lang-switch>', imports: [LangSwitchComponent] })(Root);
  const html = await renderApplication(context => bootstrapApplication(Root, { providers: [provideServerRendering(), provideZonelessChangeDetection(), importProvidersFrom(TranslateModule.forRoot()), LocaleService,
    provideAppInitializer(() => { const w = inject(TranslateService); w.setTranslation('en', p.english); w.addLangs(languages.map(l => l.code)); w.use('en'); })] }, context), { document: '<html><body><app-root></app-root></body></html>', url: '/' });
  console.log(rev.padEnd(14), 'button sent:', html.includes('data-test="lang-switch"') ? 'yes' : 'no', '| languages sent:', languages.filter(l => html.includes(l.label)).map(l => l.label).join(', ') || 'none', '|', Math.round(performance.now() - start), 'ms');
}
console.log(Math.round(process.memoryUsage().rss / 1e6), 'MB');
process.exit(0); // the server rendering leaves a timer open
```

## Appendix 2: the expectations written before looking

Unchanged since 11:35 on 2026-12-24 (sha256 aafd8d0719740b4ec5e867e4e30549fd168680146376cf34fb2c4d9d448f36da).

```text
Written from the wish (issue text or title) and the old code only. No diff, no PR text, no new code was opened.
Each line: place | before (read in the old code) | after (what the wish asks for)

UI-1 e49b582030  wish: issue 5534
 1 Collection filter report, Filters open, open Collection report | Filters closes | both stay open
 2 Same page, Filters open, press "Show collections" | report opens, Filters closes | report opens, Filters stays open
 3 Opening the page | only Filters is open | the same
 4 Metadata query report (the sister page), open a second part | the first closes | the same (not asked for)

UI-2 0c2eae4585  wish: issue 5879
 1 Processes, mark the first two for deletion | only the first row is red | both rows are red
 2 Rows that are not marked | every other row is grey | the same
 3 Click the bin again on a marked row | the red goes away | the same

UI-3 db86386108  wish: title "Prevent server-side rendering of language switch"
 1 The page as the server sends it, before any script runs | the language button is in it | it is not in it
 2 The page once it has loaded in the browser | the language button is there and works | the same
 3 Only one language is active | no button, its bar is hidden | the same
 4 The default look (theme dspace) and the plain header | both have the button | in both the server leaves it out

UI-4 8a63671593  wish: title "Add detailed warnings to SSR-related configs about impact on SEO"
 1 config.example.yml, the settings for rendering on the server | nothing about being found by search engines | a warning that these settings can hurt it
 2 The values of these settings | as they are | the same

UI-5 e8d546e83f  wish: title "Adjust imports in scripts and webpack directories"
 1 scripts/ and webpack/, Node's own parts (fs, path, child_process, http, https) | imported without node: | imported with node:
 2 The commands that use them | work | the same

UI-6 ffa70b8263  wish: title "Update dependabot to monitor dspace-10_x"
 1 Monthly update proposals | main, 9_x, 8_x, 7_x | also 10_x
 2 The four other branches | proposals | the same

BE-1 3072f5e6f4  wish: title "Fix LDAP authentication ignoring authentication-ldap.starttls since 8.4 / 9.3"
 1 Login through LDAP with starttls = true | the setting is read and never used: the password goes over an open connection | the connection is encrypted before the password is sent
 2 starttls missing or false | open connection | the same
 3 starttls = true and the server cannot do it, or shows a wrong certificate | login works, unencrypted | login is refused, with a reason in the log
 4 The search for the user before the login | open connection | encrypted as well

BE-2 445eee5827  wish: issue 13051
 1 Run with nothing queued | a message on the error output (cron sends a mail) | no error output; the message is ordinary information
 2 A DOI fails | error output | the same

BE-3 3413c02c3f  wish: title "Add ORCID IDs to OpenAire v4 OAI records"
 1 Author linked to a person page with an ORCID | the ORCID is in the record | the same
 2 Author who was picked with an ORCID but has no person page | name only | name and ORCID
 3 Author as plain text | name only | the same
 ? The wish can mean 1 (repair) or 2 (new). To ask.

BE-4 3de7ed11e4  wish: title "Normalize ORE crosswalk host checks and check resolved addresses"
 1 Import from a forbidden host written in other capitals, e.g. LOCALHOST | allowed (exact comparison) | refused
 2 Import from a name that leads to an internal address | allowed | refused
 3 Import from an ordinary outside host | allowed | the same
 4 validateHost on, host in the allowed list | allowed | the same

BE-5 cc1d87c089  wish: title "Harden Process endpoint and service"
 1 Somebody who is no administrator and did not start it deletes a process | no check at that place in the code; whether a parent class refuses it has to be tried | refused
 2 The person who started a process deletes it | has to be tried | not clear from the wish. To ask.
 3 Deleting a process that does not exist | a server error | "not found"
 4 Reading somebody else's process | refused | the same

BE-6 fa948e5424  wish: title "Make four ReDoS-prone regular expressions linear"
 1 A very long text made to block the four checks | takes very long | answers at once
 2 Ordinary text | result | the same result

BE-7 ef95eb4edd  wish: title "Speed up large bitstream uploads"
 1 Upload of a large file | slow | faster
 2 Name, size and checksum of the stored file | right | the same

BE-8 e104defd99  wish: title "Checkstyle rules to enforce usage of XMLUtils methods whenever initializing common XML parsers"
 1 A developer creates an XML reader by hand | the build passes | the build stops with a hint
 2 The running software | as it is | the same

BE-9 de3b0536d3  wish: issue 13212
 1 Memory after a kernel was shut down | the whole kernel stays | it is freed
 2 The event pool in the server's monitoring list (JMX) | listed | not listed
 3 Handling of events | works | the same

BE-10 74c0e88c81  wish: title "Use a readonly context for some GET API request"
 1 Some reading requests (which ones is not said) | keep track of changes they never make | do not, and are faster
 2 Their answers | as they are | the same
```
