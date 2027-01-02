# Conversations

A conversation is a name, one small file, and what opencode says of it. That is the agreed design of [#516](https://github.com/hmdfrds/workspace/issues/516), worked out in [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/conversation/round-1.md) by ten seats, their testers and a critic. It is built in steps. This page says what stands, and the round says why.

| Step | | State |
|---|---|---|
| [#1227](https://github.com/hmdfrds/workspace/issues/1227) | An order stays until it has begun | built, for Lead |
| [#1323](https://github.com/hmdfrds/workspace/issues/1323) | One file for each conversation | built: the words and the orders |
| [#1228](https://github.com/hmdfrds/workspace/issues/1228) | What opencode says is heard for each conversation, and how one stands comes from one function | built. Nobody follows a second one yet |
| [#1229](https://github.com/hmdfrds/workspace/issues/1229) and on | Its session and the numbers of Stop in that file, and a Stop that holds | built, for Lead |
| [#1230](https://github.com/hmdfrds/workspace/issues/1230) | Several at once on the screen | open |

## One file for each

The unsent words of a conversation and its orders lie in one file, and its name follows from whose conversation it is (`talk.Whose`). Nothing else names it.

```mermaid
flowchart LR
  W["the window"] -->|"words and orders, and whose"| K["a keeper for each conversation<br/>(pkg/chat/keeper.blood)"]
  K --> L["Chats/lead.json"]
  K --> B["Chats/brainstorm-ID.json"]
  K -.->|"the disk says no"| R["the same name, .recovery.json"]
```

- **A disk that refuses the file of one does not touch the others.** One worker saves them all, one after the other, so a slow save does hold up the next. Each answer says whose it is, and only that conversation takes it.
- **It holds** the field with its subject, and the orders that have not begun. Besides them which session it is in which opencode, with the numbers of [Stop and Pause](#stop-and-pause) (`at`), and one word of its owner (`given`): a screen that gives an order together with something of its own, such as the card that it was about, has both in one write or none.
- **It is no page.** The history of the pages leaves `Chats` out, as it left out `draft.json`, and so does the search for old passwords, which reads notes. An unfinished password never gets into such a file ([saving.md](saving.md)). Once the words of whole conversations are kept there too, the search has to read them ([round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/conversation/round-1.md), section 8, "Passwords").
- **Nothing connects before it was read.** Otherwise a second session would be made beside the one that it names. `chat.json` named the session until #1229. It keeps only what the AI was last told of its instructions, and its old name goes as soon as the file of the conversation has one (`pkg/opencode/setup.blood`).
- **A conversation that was deleted in opencode is not made again by itself** (`Following.session`, `pkg/opencode/opencode.blood`). Its session gets into the file only when opencode has confirmed it, so one that stands there and that opencode does not know can only be gone. The chat says so and the program connects nobody, until you press "Begin a new chat". Before, each connection made the session anew under its old id, and you would have found an empty chat without a word about the one before. What you had not sent goes with you into the new one. "Bring back" of [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/conversation/round-1.md) (section 3) is not there yet, for it needs the words of the whole conversation in a file of ours (its step 5).
- **opencode is asked before a session is made** (`Following.found`). A file that is damaged, empty or gone names no session, and neither does one for an opencode that the chat is connected to for the first time. Each session of ours carries the name of its file, so it is looked for there: the first one with this name in this folder, and no copy of it. Before #1229 one id stood for the chat in Windows and in every Linux, so the ids that we know are tried first. An error is no answer: then no session is made, the chat says what opencode answered, and the window tries again. When the file cannot be used, the reason stands at the button "Connect opencode" until the click finds the conversation again. `chat.json` knows from the second start on that there was one (`talked`).
- **No screen opens a second conversation yet.** The brainstorming page (#1083) is the first that will.

**The two files from before.** Lead's words lay in `draft.json` and `draft-recovery.json`. Each is moved, not copied, just before it is read for the first time, so it lies in one place whenever the power goes (tried on Blood's simulated disk). A file of today counts for more: then the one from before goes aside as `draft (2).json`, and the chat says so. When somebody holds it, that is tried again with each save and after each start, and holds nothing back; until it is done an empty draft leaves an empty file, so that no start takes the old one for the newest. Left where it was, it would come back long after, when the draft is empty and its file gone. When there is no newer draft and another program holds one, the chat names that file and asks for it again. Until then nothing is sent. What you type meanwhile goes into the second file; when it is that one which cannot be read, it stays on the screen only, and the chat says so ([agents.md](agents.md#2-chat)). Nobody but Lead takes them.

Tests: `pkg/chat/apart_tests.blood` (two at the same time, the move with the power cut before and after every step, a file that cannot be read or not be moved, a newer draft), `app/confirmed_reply_tests.blood` (a whole start with a file from before), `pkg/talk/whose_tests.blood`, `pkg/opencode/session_tests.blood` (which session it has, and one that is gone; `live_tests.blood` deletes one in a real opencode).

## Whose it is

opencode tells everything on one stream: of Lead, its helpers, each brainstorm, and the sessions that you opened yourself. **Everything told carries the conversation that it is about** (`talk.Told`). Before, the program knew one conversation, and nine kinds of what was told had no name.

```mermaid
flowchart LR
  O["opencode, one stream"] --> R["one reader<br/>(pkg/opencode)"]
  F["whose child is it?<br/>(family.blood)"] --- R
  R -->|"the line: up, down, all rows"| A["everybody"]
  R -->|"words, with their name"| L["each conversation on the screen<br/>(today one: Lead)"]
```

1. **Two things can be told**: something about the line to opencode, or something of one conversation. The second has no default value, so the compiler finds the place that forgets the name.
2. **A helper belongs to the conversation at the top of its parents.** opencode says the parent when a session is made, and it never changes. So it is asked once for each session, and not at every look (`pkg/opencode/family.blood`).
3. **Each conversation has one row** (`talk.Row`): who works in it, what they ask, when its last turn began and ended. All rows come together, after each event that can change one.
4. **Words come only for what is on the screen.** Of every other conversation the row comes, also of one that this program made: 87 % of all events are pieces of words, and opencode throws a reader out that falls 4,096 events behind (round 1, tests n3 and e13). Whoever opens one reads its newest page, which takes 3 to 16 ms.
5. **The program says yes only in the chat and its helpers.** Your own sessions are answered by you. Brainstorms and agents that this program makes come with their files ([#1229](https://github.com/hmdfrds/workspace/issues/1229)): one is ours when its id stands in such a file, for a word in the metadata proves nothing.

**Everything is read once, and then the newest hundred.** A brainstorm can rest for weeks, and behind a hundred newer sessions it had no row (council 2 on brainstorming, E14). So the first look of each connection reads the whole list: 500 take 23 to 32 ms. Later looks would pay that again with every event, and opencode does nothing else meanwhile. They read the newest hundred, for whatever works or changes is among them, and the other rows stay as they were. Looking at an old one, or taking it out of the archive, does not make it new, so an event about such a one reads that one alone (`Family.read_tops`, `pkg/opencode/sessions.blood`). What this costs the program itself is [measured](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1228-rows).

One session that opencode cannot read is enough for an error instead of the whole list, and it can be an old one. Then the newest hundred are asked for at once, and everything again at the second, fourth, eighth look and so on. So an error that passes costs one look, and one that stays costs few requests. **While it stays, no conversation behind the newest hundred has a row, unless it is at work**, and a helper that was cut is not known. Nothing on today's screen needs those rows. What [#1229](https://github.com/hmdfrds/workspace/issues/1229) needs has its name in a file, and can be read alone. **An error about one session takes nobody else away.** Only when nothing comes back at all, the connection begins anew.

**The lists on the screen show the newest hundred, as before, and each other one at work.** How an old one ended is no news, and its title can be that of a newer one (`State.beside`, `pkg/talk/rows.blood`).

**Who asks nothing is not asked again before an event about its questions.** Before, it was two requests for each session at work, at every look. Who does ask is still read each time: each new question has an event, but a permission goes without one when the tool that waits for it is interrupted (`packages/core/src/permission.ts:373`, v2.6.4), and then nobody asks any more while the work goes on. Round 1 wanted one list for each folder. But that list leaves out who works in an environment, and opencode tells nobody who does (`PublicRef`, `packages/schema/src/location.ts:14`, v2.6.4): such a question would be lost without a word.

### How one stands

`talk.stand` works it out each time, and nobody keeps it. The first line that fits:

| | | |
|---|---|---|
| Unknown | the line is not ready, or opencode did not name it | |
| Asks | somebody in it has a question | |
| Works, Helps | itself is at work, or only a helper | |
| Starting | its last turn has a beginning and no end, or that of a helper has none, and the line has stood for less than ten seconds | opencode may still take it up |
| Cut | the same after ten seconds | nobody takes it up |
| Fresh | it never had a turn | |
| Failed, Ended | how the last turn ended | |

**"Not in the list of those at work" is no end.** Right after a start of opencode that list is empty, also for work that it takes up again a second later. Only the two times tell.

**A helper that was cut counts for its conversation until that begins a newer turn.** Otherwise one cut helper of January would say "Cut" for ever. Which helpers were cut is known from the first list of a connection, for only the death of opencode cuts one, and that ends the connection too. An event that a helper has begun anew takes it off.

| Left for later | Why |
|---|---|
| Gone, new, paused, stopped, a usage limit | They are said now for the one conversation that is on the screen: [gone](#one-file-for-each) and new by its file and opencode, the others by its file and the guard ([Stop and Pause](#stop-and-pause)). They come to the rows with a screen that shows several (#1230) |
| The name of a conversation (`talk.Whose`) beside its session | It names the file already, and the file names the session. A row finds its name that way once a second one is followed (#1230) |
| The state of Lead itself | The chat still says it in its own words (`pkg/chat/doing.blood`), for half of them are about Stop, Pause and the limit. They move to `stand` with the rows above (#1230). Nothing on the screen says "Starting" or "Cut" yet |
| Which opencode a line leads to | There is one line at a time. With "Auto" nobody knows the Linux before the door is found. A second line will bring it |

**What is different now, besides the names.** A session of yours that works is in the list on the page also when it is archived or older than the newest hundred. One whose last turn was cut, or whose helper was, no longer shows the end before that as news. When opencode refuses to say what is asked, the page says so.

Tests: `pkg/talk/rows_tests.blood` (the table, each line with its neighbours), `pkg/opencode/sessions_tests.blood` (two conversations on one stream, who gets a yes, belongs asked once, the whole list only once, who asks nothing is asked once, an error about one session, a helper that was cut), `pkg/talk/receipts_tests.blood` (what of another conversation is not believed).

## An order

An **order** is what you send to the AI. opencode answers it with 200 and puts it into its **inbox**. It has **begun** when it stands as a message in the conversation.

**What was wrong.** The program took the 200 as the receipt and forgot the order. When opencode died just then, the order lay asleep in the inbox: 18 of 80, and 12 of 12 when the conversation was at rest ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1226-stop-that-holds), opencode 2.6.4). No start woke it. The chat said "Stopped", though nobody had stopped.

```mermaid
stateDiagram-v2
  [*] --> Sent: Enter, once it is on the disk
  Sent --> Waits: 200, or a look finds it in the inbox
  Waits --> Begun: it stands in the conversation
  Sent --> Begun: a look finds the message
  Waits --> Waits: it sleeps. Taken out, and given again
  Sent --> Back: the line is lost, or opencode does not have it
  Waits --> Back: somebody took it back in opencode's own screen
  Back --> Sent: Send again, after one more look
  Begun --> [*]
```

1. **Only the message itself takes the order away from us.** Until then its words stay in [the file of its conversation](#one-file-for-each), or its line in `conversations.json` (`pkg/chat/posted.blood`, `pkg/sent/delivery.blood`). What we tell the window of it are two different things: `Waits` and `Begun` (`pkg/opencode` says them, `pkg/talk/receipts.blood` says what they count for).
2. **After every connection each open order is looked up** (`pkg/chat/looked.blood`), one look at a time, and not before opencode has loaded our part of it. A look can have an order in its hand, and in that moment the order is nowhere. So the next look waits until the worker with the first one has ended, whatever becomes of the connection. First the inbox is asked and then the message, because an order goes from the one to the other in one step. A look that gets no answer proves nothing, and after ten seconds the same is asked again; for orders that lie there (`Cut`) their own ten seconds begin anew after that. An order that goes out once more begins anew too: it is looked up like a new one, and a look that began before it left says nothing about it. A look also brings the words of what it finds in the inbox, so nothing lies there unseen.
3. **What sleeps is taken out and given again under the same id** (`pkg/opencode/orders.blood`): all that is ours is taken out, each is looked up once more, and then they go in their order. This happens in a look and nowhere else. If a request in the middle gets no answer, what may be out is given all the same, for the same id makes no second one; if that fails too, the order says "Not confirmed", its line in Sent "delivery unconfirmed", and the next look asks after it.
4. **Nothing is given again** in a pause, after a Stop, beside work that goes on, or when it is older than three days. That one waits for "Go on". What opencode takes up by itself after a start is asked for its age by our plugin ([Coming back after three days](agents.md#coming-back-after-three-days), #1301).
5. **That an order was taken out says nothing by itself.** We do it, and so can you in opencode's own screen. opencode's word for it only asks for one more look, and only a look says that an order is gone. That look gives nothing again, so nothing goes round in a circle.
6. **While our own request is under way nobody asks where the order is.** It could still arrive behind the answer.
7. **opencode does not have it**: the words are above the field again, and the line in Sent says "not sent". **It keeps its id until it begins.** So it does no harm when a look was wrong, for example because opencode was still busy with the request: what comes after all is the same order, and sending it again makes no second one. Only other words, another selection or another chat make it a new order.

### Right after opencode has died at work

opencode takes cut work up again by itself, but leaves out a conversation in which something has already begun. With thirty conversations an order that left at that moment cost the cut work, 20 of 20. So when nobody is at work and the last turn has no end, the order goes with `resume: false`: it waits, and the work that is taken up carries it along.

opencode has ten seconds for that. Then the window asks for a look, which takes out all orders that lie there and gives them again in their order, unless you stopped or paused meanwhile, or somebody is at work after all. No worker waits meanwhile, so Stop and everything else goes its way. The same rule holds for every order that lies there with nobody at work, whatever the reason: opencode as a plain `serve`, which never takes work up again, or one that gave up after ten tries.

| A look | because | gives again |
|---|---|---|
| `Sleeping` | of a new connection | what sleeps behind a turn with an end |
| `Nothing` | an order was taken out | nothing |
| `Cut` | orders lie there for ten seconds, and nobody is at work | also beside cut work |

| An order right after a start | Cut work with one conversation | With thirty, one second or more after the start |
|---|---|---|
| leaves at once | goes on | lost, on Windows and Linux, with 2.6.4 and 2.7.0 |
| leaves with `resume: false` (built) | goes on | goes on, 20 of 20 on each |

### What was not taken

| | Why not |
|---|---|
| Wake what sleeps with one call (`interrupt` with `resume`, as "Go on" does) | In the first moment after a start it loses the cut work, 10 of 10. A moment too late it ends the order that has just begun, 12 of 12 |
| Demand opencode 2.7.0, which begins accepted orders by itself | What waits at a Stop sleeps there too, and every computer would need the update |
| Hold an order back for ten seconds after each start | You would wait for nothing nearly every time |

### What is left

- Cut work that nobody takes up again stays cut, and the next order begins a new turn after it. The program knows it now (`Cut` in "How one stands"), and the screen of [#1230](https://github.com/hmdfrds/workspace/issues/1230) will say it.
- An order that you send in the few milliseconds in which earlier ones are taken out and given again stands before them.
- An order older than three days beside cut work is not given again, and nothing offers "Go on" for it there. Where the turn of the old order itself had begun, "Go on" is there (#1301).
- "Not sent" can be wrong, when opencode was still busy with the request. The same words keep their id, and make no second order. Another selection or another chat gets a new id, so then the AI can have both, each with the number of the line, and Sent knows only the second.
- An order typed into opencode's own screen is not ours, and stays where it is.
- Ten seconds are a choice. In the trial the latest cut work was taken up 2 s after the start. On a very busy computer opencode can need longer than ten, and then an order that waits costs the cut work, as it did before.
- The look after ten seconds was tried with an opencode that is played, and never with a real one: no test here starts a plain `serve`, or cuts the work of helpers.
- A Stop in the few milliseconds between the last question and giving again comes too late for that order. It begins, and a second Stop ends it.

### Tests

| | |
|---|---|
| `pkg/opencode/orders_tests.blood` | every step against an opencode that is played: lost answers, an order that begins in the very moment, two orders, a turn that ends while we ask |
| `pkg/chat/looked_tests.blood`, `app/orders_tests.blood` | when the window asks and what it may give, what it keeps and what it says, one that is sent twice, one that is taken out and not given again |
| `app/orders_live_tests.blood` | the whole window with a real opencode, 2.6.4 and 2.7.0, that is killed: twelve times around an order, once after it took an order and before it began (the test holds it there, for no death can be timed that well), six times at work, three times together with the program. Twice opencode dies after it began the turn and before it took the order out of the inbox, in a new chat and in one that rested for four days, and the order goes on (#1301). Once the order itself is four days old, and it waits for "Go on" |
| `pkg/opencode/policy_tests.blood` | how old the work is that opencode takes up after a start: of Lead and of a helper, after "Go on", and after one that was refused |
| `pkg/opencode/live_tests.blood`, "killing at work: " | an order right after a start, new or waiting there, while opencode still loads nine other folders with cut work |

With one folder the cut work is taken up before the window is connected, so a wake that comes too early does no harm there, and the six deaths do not notice it. Ten folders are needed for that.

## Stop and Pause

**What was wrong.** opencode forgets a Stop. A report of a helper wakes the conversation, and after a start it takes up what was cut. Our guard in opencode knew one chat, and it and the window shared a ticket: whoever held the last one had pressed last. Was an answer lost, nobody knew who that was, and you had to press "Check".

**A number, and it only goes up.** Stop, Pause and "Go on" are each the time of the last click. An order carries the number of the last Stop that it came after. Work goes on only when an order with the newest Stop stands in its conversation. So nobody ever lifts a Stop, and of two answers that pass each other the later click counts. Storage that several write to refuses a late writer in the same way, with a [fencing token](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) (Martin Kleppmann, "How to do distributed locking", 8 February 2016).

```mermaid
flowchart LR
  C["a click"] --> N["its number"]
  N --> F["the file of the conversation"]
  N --> G["our guard in opencode<br/>(pkg/opencode/policy.blood)"]
  F -->|"read before every step"| G
  G --> Q{"stands an order here<br/>with the last Stop?"}
  Q -->|yes| W["work goes on"]
  Q -->|no| E["the turn ends"]
```

1. **The guard decides, also when no window is open.** It runs in opencode, as one file for all conversations of ours. Whose a session is it learns from the name of the file in its metadata, and only the id in that file proves it: a copy made in opencode carries the same name. Your own sessions have no guard. The metadata also says which place this opencode is, Windows or the name of a Linux. A chat from before #1229 has the same id in all of them, and each has its own Stop.
2. **It asks twice**: before a step takes words out of the inbox, and before each request to the model. That an order has arrived is enough for the first, and for the second it has to stand there. opencode has to confirm each time that it ends the turn. When it did not, the old work still reached the AI (measured in [#125](https://github.com/hmdfrds/workspace/issues/125)), so then the turn fails and nothing goes out. So in a pause and after a Stop what arrives stays in the inbox. The chat shows it all the same, when it arrives: the report of a helper, and what you write in opencode's own screen (`read_waiting`, `pkg/opencode/read.blood`).
3. **Two places know the number**, the guard's own store and the file, and the later one counts. So a Stop holds when one of them was out of reach. While the disk refuses the file, the copy beside it (`lead.recovery.json`) has the newest number, and the guard reads that too. A file that is gone or cannot be read counts as a Stop, and the chat says which of the two it is. But another program can hold it for a moment, and work that is ended for that is lost: so the work waits for the file, five seconds [choice], and a Stop meanwhile ends the wait.
   **That counts from the moment that the file named the conversation once.** After an update the new guard is there before the window has written the file, and work of before goes on meanwhile. A pause or a Stop of before the update holds.
4. **The window tells the same again until it is so** (`State.next`, `pkg/talk/control.blood`): a second after a click that did not get through, ten seconds while the guard is away. Nothing of that can come too late, for the guard ends nobody whose work is newer than that Stop.
5. **After a Stop each order that had not begun is looked up once.** A correction that you gave while the AI was writing goes on with the new number. Every other one is taken out of the inbox, and its words are above the field. What a Stop ended is worked out from the conversation. Orders whose turn was interrupted are open until a turn comes to its end: the one that a pause cut, its "Go on", a correction and what it corrects. A later number ends them all, also when that order comes into the very turn that was stopped, and the AI reads none of them again. Nobody keeps a list of it.
6. **"Go on" is an order like any other**, "Go on with the work I paused", and wakes the AI the way every order does. It is no line in Sent, and it stands in the chat as a note. It has no words of yours, so when it gets lost nothing comes back above the field. Instead the button is there again: **whenever the last turn was interrupted, no Stop ended it and nobody is at work, the chat says so and offers "Go on"** (`Run.Unfinished`, `pkg/talk/control.blood`). opencode itself says how the last turn ended, so it does not matter why: a lost "Go on", a file that could not be read, work that was too old, or Esc in opencode's own screen. An order of this program that waits there is given again by itself, so then there is no button (`ours_waits`, `pkg/chat/looked.blood`). What you typed in opencode's own screen is not, and the report of a helper that came in a pause begins nothing either: the button stays, and takes them along. opencode says it with a message in the conversation, and the chat reads it there (`Said.leaves_off`, `pkg/talk/talk.blood`): who is at work is asked for after each event and comes a moment later, and "Go on" would stand beside an order that has begun.

| What the chat says | When | What can be pressed |
|---|---|---|
| nothing | work may go on | Pause and Stop while somebody works |
| Paused | the last click was Pause | Go on, Stop |
| Stopping | work from before the Stop is still seen | nothing, and you can write |
| Stopped, a message is waiting | nobody works, and only you can let it go on | Go on |
| Stopped before it was done | nobody works, and the last turn was interrupted without a Stop | Go on |
| Still loading | opencode has not loaded the guard yet | Stop, for what runs at this moment |
| The guard does not answer | with the whole reason above the field, and the window asks again every ten seconds. Nothing is sent | Stop, for what runs at this moment |
| The file is gone, or cannot be read | nothing goes on. With a file that is gone the next order writes it anew | Stop, for what runs at this moment |

**Measured** with opencode 2.6.4 and 2.7.0. Without the guard a stopped conversation was at work again, and the order after the Stop was lost in some of the same rounds ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1226-stop-that-holds)). With our guard each of 1,280 rounds was right, and each mistake made on purpose was seen ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1229-guard)). Why it is built this way, and what was refused, stands in [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/conversation/round-1.md), sections 13, 19 and 22.

| What was not taken | Why not |
|---|---|
| A flag "stopped" that somebody lifts | Who lifts it, and when, is the ticket of before |
| Only the file, or only the guard's own store | The disk can take seconds and another program can hold the file. opencode can be gone for three seconds, or be another one |
| A guard for each conversation | Each new one would load all plugins of the folder anew |

What is left: an order that a Stop ended before the update, with newer ones behind it, is read by the AI once more, for the old guard kept a list of those and the numbers do not know it. A Stop ends what runs, and cannot undo what a tool has done. A command that opencode itself leaves running goes on.

Tests: `pkg/talk/control_tests.blood` (the numbers, and what can be pressed), `pkg/opencode/policy_tests.blood` (the guard in an opencode that is played), `pkg/opencode/control_tests.blood` and `live_tests.blood` (the same over the line, and with a real one), `pkg/chat/stop_tests.blood` (numbers and `given` in the file, with the power cut at every step), `pkg/chat/looked_tests.blood` (what becomes of orders after a Stop), `app/host_tests.blood` (the file is read before anything connects), and with the whole window and a real opencode `app/stop_live_tests.blood` (it dies at work, the program ends too, the disk takes three seconds, a helper reports, something is typed in opencode's own screen, and a newer order comes right after the click).
