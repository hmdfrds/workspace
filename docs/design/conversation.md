# Conversations

A conversation is a name, one small file, and what opencode says of it. That is the agreed design of [#516](https://github.com/hmdfrds/workspace/issues/516), worked out in [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/conversation/round-1.md) by ten seats, their testers and a critic. It is built in steps. This page says what stands, and the round says why.

| Step | | State |
|---|---|---|
| [#1227](https://github.com/hmdfrds/workspace/issues/1227) | An order stays until it has begun | built, for Lead |
| [#1323](https://github.com/hmdfrds/workspace/issues/1323) | One file for each conversation | built: the words and the orders |
| [#1228](https://github.com/hmdfrds/workspace/issues/1228) and on | Its state from one function, Stop with a number, several at once | open |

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
- **It holds** the field with its subject, and the orders that have not begun. Which session it is, the numbers of Stop and the word of the owner (`given`) come into it with #1229. Until then `chat.json` names the session.
- **It is no page.** The history of the pages leaves `Chats` out, as it left out `draft.json`, and so does the search for old passwords, which reads notes. An unfinished password never gets into such a file ([saving.md](saving.md)). Once the words of whole conversations are kept there too, the search has to read them ([round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/conversation/round-1.md), section 8, "Passwords").
- **No screen opens a second conversation yet.** The brainstorming page (#1083) is the first that will.

**The two files from before.** Lead's words lay in `draft.json` and `draft-recovery.json`. Each is moved, not copied, just before it is read for the first time, so it lies in one place whenever the power goes (tried on Blood's simulated disk). A file of today counts for more: then the one from before goes aside as `draft (2).json`, and the chat says so. When somebody holds it, that is tried again with each save, and holds nothing back. Left where it was, it would come back long after, when the draft is empty and its file gone. When there is no newer draft and another program holds one, the chat names that file and asks for it again. Until then nothing is sent. What you type meanwhile goes into the second file; when it is that one which cannot be read, it stays on the screen only, and the chat says so ([agents.md](agents.md#2-chat)). Nobody but Lead takes them.

Tests: `pkg/chat/apart_tests.blood` (two at the same time, the move with the power cut before and after every step, a file that cannot be read or not be moved, a newer draft), `app/confirmed_reply_tests.blood` (a whole start with a file from before), `pkg/talk/whose_tests.blood`.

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

- Cut work that nobody takes up again stays cut, and the next order begins a new turn after it. "Cut off" in [#1228](https://github.com/hmdfrds/workspace/issues/1228) will say so.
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
