# How the pages, the AI and a terminal use one program

Agreed on 29 December 2026 (#528). Built step by step; the table at the end says how far it is. The search for it, with everything that was tried and left out:
[the conclusion](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/architecture/conclusion.md).

![Pages stand alone, everybody comes in through the same three doors](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/528-architecture.png?raw=true)

## Three doors

Whoever wants something from the program, a person, the leading AI or a terminal, does one of three things:

| | What it does | What it never does |
|---|---|---|
| **ask** | tells something, as text with addresses | change anything |
| **show** | brings an address on the screen, with a way back | mark something as seen or done |
| **change** | does something, and says whether it is so now | say "done" when it is not so, show a page, take the keys |

- **A change names its target, its condition and the desired result.** Creation needs a free name or a checked line of Today. For an existing task, `inspect` gives the version. Even another caller reading that task cannot renew a spent version. See [changing a task](tasks.md#7-what-the-ai-is-told).
- **What could not be read is said.** The list of the open tasks names the file that nobody could read, for a box on it is in no list (#639).
- **The disk comes first.** Tasks checks what was saved. A confirmed repeat can answer `Already` without another write. After `Unknown`, check what happened and ask the person before another change.
- **Giving a task is a request.** Tasks verifies the selected page after saving. Sent has the line and message ID [on the disk](saving.md) before Chat queues it. Only a message in the conversation says that the AI [has it](conversation.md#an-order). See [the handoff](tasks.md#7-what-the-ai-is-told).
- **Delivery and work are separate.** Sent keeps [a first request](../../pkg/sent/delivery.blood) in `conversations.json` until its message stands in the conversation. [The receipt](../../pkg/talk/receipts.blood) identifies the chat and store. An older history page must also answer the current connection. A local echo cannot confirm anything, and neither can an answer 200. A missing message proves nothing before [a look](../../pkg/opencode/orders.blood) has asked for the inbox and the message. What OpenCode does not have goes out again only by hand, with the same inputs. No copy of the selection goes into the file.
- **One snapshot per send.** [The window](../../app/attachments.blood) waits for the named pastes and keeps a single send in progress. A worker [captures](../../pkg/opencode/pictures.blood) the files in order. Chat or Sent saves a fingerprint with the request before OpenCode receives those same bytes. Neither recovery file holds the bytes. The reading ticket stays in memory. A cancelled or late read has no message to send (#768).
- **One saved owner for each post.** [Chat](../../pkg/chat/sending.blood) saves typed messages before they go out. A receipt for a reply moves it to `Filing`. [Sent](../../pkg/sent/replies.blood) saves that ID on the original line. Chat retires the post after that save. If the line is missing in the fully read conversation, Workspace reports it and leaves the reply in the chat. A restart can see both copies and finishes the same steps without sending. No rollback of a line depends on memory (#763).
- **A recovery copy holds words only.** If the ordinary draft save fails, [Chat keeps a second copy when it can](agents.md#2-chat). Only a save to the main draft can let a typed message leave (#831).
- **One reader per connected chat.** A [conversation](../../pkg/sent/conversation.blood) holds the lines, the requests still waiting for a receipt, the last finished message and any disputed commits. Its key is the OpenCode store and chat ID together. The folder owns the next number. A switch replaces the reader. A result from an earlier reader cannot finish the new reader's work, even after a switch back. See the [window tests](../../app/line_owner_tests.blood) and [worker tests](../../pkg/sent/conversation_tests.blood).
- **The history says who asked**: what the AI had done through the program is by the AI.
- No web server, no program in the background.

## An address

An address is a text only where somebody reads it: on a page, in the chat, in a command of `ws.exe`. Everywhere else it is a value, with the names as the disk has them
(`pkg/addresses`, #728).

```mermaid
flowchart LR
  T["Map/C%23/src/a%20b.cs"] -->|read| V["Code: C#/src/a b.cs"] -->|text| T
  V --> F["one match in State.follow opens it"]
```

- **Read once and written once.** What the program writes leads back to the same thing, whatever it is called: a test does it with every sign that a name can have.
- **Everything that can be opened is one word of `Address`**: a page, a file, a change, a place in the code, a place on this page, the web, a button for the AI, a button of a
  script, a path outside, nowhere. `State.follow` names each of them, so the compiler asks there about a new one.
- **Whatever an AI or a person writes is read**: with `%20` or with a space, with `<>` around it, a real path of the disk. A `%` that begins no sign stays one.
- **Nothing outside of the workspace is opened by it.** `..`, `\`, `:` and their `%` forms are looked at after they were read.
- VS Code does the same, for the same reason ([vscode-uri](https://github.com/microsoft/vscode-uri#readme), read on 30 December 2026).
- Refused: more care at each of the seven places that took addresses apart. A test refuses a second one (`app/borders_tests.blood`).

## Show, and back

- **What the AI shows covers the page and does not touch it.** It is a second window with the same pages (`app/shown.blood`): it saves nothing, marks
  nothing as seen, and stands in no history. So "Back", or Esc, has nothing to put back: words, caret, scrolling and keys are as they were.
- **It comes by itself, and takes no letter from anybody** (#929). Nobody is asked first: whoever asked Lead has said yes already (30 December 2026). [The hands](../../app/hands.blood) decide when.
  - While somebody writes on the page, holds the mouse, or has Search or a quick note open, what was found waits. It comes after one second without a letter. After twenty seconds the call ends and Lead gives the link in its answer.
  - It comes at one place in the loop only, right behind the look at who has the keys (`State.look_at_keys`, #1306). What it waited for moves them: Esc in Search, a click into another field. Before, it could come in that same pass, and the next letters went to the old field or nowhere.
  - **No clock gives the keys** (#1326). Whatever opens asks for them in the same step, and has them with its first picture. Until then areas waited 20 ms for that picture, and letters typed in between were lost. [The test](../../app/promised_tests.blood) types right behind each, and [another](../../app/borders_tests.blood) knows every message that waits for a time.
  - **What has to be looked for first has the keys promised** (#1326). That is a link, or Enter in Search, to something that the window does not know yet ([clicked.blood](../../app/clicked.blood)), and the page of a new task, which is made between two pictures.
    - For half a second no key and no click is handed on. They wait in the queue of the window, in their order, and go to what opens. After that the window says what it looks for, and they count again where they go.
    - The promise ends when it opens, when it is not there, with "Stop", and when somebody writes elsewhere meanwhile. Whoever went to the chat keeps the keys there, and the page opens beside it. On a page or in a field it would cover what is written, so it does not open any more.
    - Until it ends, Lead's page waits. There is one such promise and no list: only one thing can be opened last.
    - Refused: a list of our own for the keys that wait. The words of an input method are not in what Blood hands over, so it would lose them. Refused too: to hold them until the page is there. A disk can take seconds, and a window that hears nobody looks dead.
  - The first key that writes brings the own page back, and then the same key is handed on. So it stands where the caret was. Keys that only look (PageDown, Ctrl+C) stay with Lead's page.
  - In Secrets the window takes one key at a time even when nothing covers it, so that a word from an input method is never taken for letters of a password (#1173).
  - Whoever writes to the AI is not on the page, so it comes at once and the field keeps the keys.
  - [The test](../../app/hands_tests.blood) writes a sentence without a pause in each kind of field and lets the page come in between.
  - An input method (Japanese, Chinese, Korean) is on over Lead's page too, for the field below it. So the first letter that goes home is part of the word ([how](page-blocks.md#a-word-that-is-not-finished), #949).
- **Lead's answer stands above the page in one sentence** (#1168). Marks on the page, several places after one another and a Lead that floats come after it: [lead.md](lead.md).
- **The window confirms the visit** (#779). Finding the address and reading the page are two steps. A third checks the final layout of this visit, after measuring the text. A hidden or minimized window, an overlay or too little room can prevent that confirmation.
- **What the person decides there holds** (#918). "Tell me when it is in main", the x on lost work and "Leave it" name the thing and what is to be so ([a decision](../../pkg/changes/decision.blood)), so the
  page below takes the same one, and the visit stays. Before, only the copy knew of it: the row said "You are told", and after Back nobody waited. Writing still opens the page, for there the words have to stand under the caret.
  How somebody looks at it (two columns, an old release) ends with the visit. [Tests](../../app/visit_decision_tests.blood).
- **It is complete.** What a page needs to be seen as it is (pictures, boards, proofs, git), each of the two windows asks and holds itself, through one function (`State.ask_workers`, `app/work.blood`). What is no page is there only once: the chat, the
  lines that the AI was given, the history. That is drawn from the window of the person. So a question that somebody adds to a page works in both (#707). It is there to be read, so it begins at its top.
- **Open goes where the person is reading** (#791). Following a link can lead to another file or commit. [Open and quick notes ask the page for one address](../../app/pages.blood). It can name a page, a Map box or file, or a single commit with all its known digits. A heading stays with its own document.
  - If there is no single address, Open keeps the visit and says why. This includes a comparison or two projects with the same name. A note then has no link.
  - The [destination](../../pkg/addresses/addresses.blood) also remembers the Git store. A name that now leads to another project cannot replace the one on screen. Only the address is written into a note.
  - During a lookup the visit stays on screen. Back or another choice ends that lookup. An independent click on the original page can still finish.
  - A first edit can reach the ordinary page only after it opens. The [tests](../../app/open_visit_tests.blood) also cover a second click before Git answers.
- **Everything is asked for first and opened then** (#670). A worker looks for this one page, commit or file after the question was put, so it does not matter what the page below
  has read, and an AI can write a page and show it at once. Only a day without marks needs no question: it is there from the first letter on. Nothing is covered before it is found, and the end is always one of these (`app/reach.blood`):

```mermaid
stateDiagram-v2
    [*] --> Looking: ws show Changes/shop/1a2b3c4
    Looking --> Waiting: it is there
    Waiting --> Arriving: the hands rest, the page is covered
    Waiting --> [*]: Refused, the person was busy for 20 s
    Looking --> [*]: Absent, there is no such page, commit or file
    Looking --> [*]: Unavailable, a project could not be read, or 20 s are over
    Looking --> [*]: Refused, the notes of the map are seen at their places
    Arriving --> Drawing: the area has answered
    Arriving --> [*]: Refused, the person went on
    Arriving --> [*]: Unavailable, the time is up
    Drawing --> Drawing: the host has not accepted the frame yet
    Drawing --> Arriving: a fresh read began, the same time limit holds
    Drawing --> [*]: Shown, the start of the target is in view
    Drawing --> [*]: Missing, the page is in view without the requested part
    Drawing --> [*]: Unavailable, the read failed or the target cannot be seen
    Drawing --> [*]: Refused, the person went on
```

- A page names a control and its pane (`State.landmark` in `app/pages.blood`). For a heading the editor names the row by its byte in the text, so wrapping can change. For a day it also names the date. Changes points to the title of the open change. Map points to the file after its lines arrive, or supplies a rectangle inside the map. The reader distinguishes notes (an empty file, different line endings) from failures (binary, too large or missing).
- The window checks the start against the pane, the room below Back and the size of the window (`app/visible.blood`, `pkg/look/target.blood`). The window waits while Blood has a frame to submit. The reply concerns that one layout. It promises neither the whole document nor that somebody looked at it. Another program can cover Workspace.
- "There is no such commit" is said only after a complete look: every project that the name can mean, and every commit that git has a name for (`pkg/vcs/reach.blood`, `pkg/vcs/have.blood`).
- A place is read as the map reads it, and one rule says what is there and which box shows it (`pkg/map/reach.blood`, `box_at`).
- A page is there by exactly its name (`pkg/files/named.blood`), in the folder of the Wiki or of Tasks. The page below takes it over, so both have it; what somebody typed and is not saved yet stays.
- Only the newest call is alive. An older one hears so at once, and what git still says to it covers nothing.
- What is shown has two workers of its own, so a project that hangs on the page of the person holds up no call.
- **Changes lends project facts** (#670, #701). The page reads the projects, their trees and the uncommitted work. A visit takes what is known in [one value](../../pkg/changes/facts.blood). It can [borrow more](../../pkg/changes/guest.blood) as results come in. Reading them for the visit marks nothing as seen.
- **Every question has a return address** (#811). The page and two successive visits can each ask question 1 about the same commit. The list of callers in other projects can change between those questions.
  - [The worker](../../app/behind.blood) returns files, search results, callers and comparisons to the view that asked. [The window](../../app/shown.blood) checks the visit number and the area checks its own question. Back ends the visit, even if a worker finishes later.
  - The page watches the main lines for both. Before a visit sends a batch of commit sizes or a check across branches, it compares the full question with the page’s pending one. Only identical questions share an answer. A comparison can therefore stay open under a visit that checks different branches. Measurements from `ws changes` and `ws branches` add to the page's cache and finish neither batch.
  - Before a worker starts a queued read, it checks that its visit is still open. Pasting a file still finishes. A search for callers checks again between projects whether its view still needs it. The page and visit can stop independently. [Tests](../../app/change_reply_tests.blood) return the same two questions in reverse order.
- **Its map has only the project that was found.** The worker brings it with the answer, as it is now, so nothing is copied from the map below, and that one stays as it is. The other projects are read once
  somebody goes out of this one (`pkg/map/map.blood`, `seek_rest`). One change alone brings its own projects and no other, however far somebody goes out, until all changes are shown again. When none of them is on the map it brings all, and the line below the map says why (#1237). Refused: a copy of all boxes, which held the window up for 140 ms with 534,266 of them; and boxes that both maps share, for then what is
  shown would change the map below.
- **Reading a preview keeps Back** (#802). A code card or a footnote stays with [the visit](../../app/shown.blood) that opened it. Escape closes the whole file, the preview and the visit in that order. Back returns to the original field and selection, including when a new visit replaced a file or a find bar. The chat can keep the keys throughout.
  - [The preview](../../pkg/aside/aside.blood) knows where it came from. Only the ordinary page can offer edits or checks. Ask on a card puts a link after the draft in the actual chat, even if some words were selected. It sends nothing.
  - [The worker](../../app/behind.blood) returns each proof, card and follow-up to the page or visit that asked. Its local number still has to match. A new visit can start counting at one. [Tests](../../app/visit_preview_tests.blood) reuse the same numbers.
- **Each map gets its own replies** (#789). The window puts the page or a visit number on the job. A reply or timer for a visit goes only to that visit (`Receiver.wrap`, `Within`). Back ends it. Open asks again on the page.
  A commit's files are shared when the page asked for them. The visit already copied the record of that question. Each map traces its own missing notes. A move found by a visit changes only the copy on screen. The two maps still take turns under one limit for the project.
- **An image belongs to one read** (#800). [The window](../../app/pictures.blood) gives a worker the receiver, the album for the page or for cards, and the [album’s read number](../../pkg/editor/album.blood). The worker returns all three. The window checks them just before making an image. Leaving and asking for the same file again starts a new read.
  - A retry keeps the error visible. A second look while it runs starts no other retry. Boards are drawn separately. Saving a paste still reports success or failure after the page has gone. A new read of that name waits for the paste. Other files go ahead. On close only the paste has to finish. [Tests](../../app/picture_read_tests.blood) return two real images in both orders.
- **Each visit has one identity** (#795). The window gives a visit its number before it follows the first link. The controls, Map reads, link lookups and timers use that number.
  The page below and a second visit can both be waiting for their own first click. The result and its timeout go only to the view that asked. Back ends the visit. An outside call still gets one answer when a newer one replaces it.
- **A click asks the same question** (`app/clicked.blood`). What the window knows opens at once. Anything else is looked for first, by git or on the disk, and the page stays until it is found; after half a second a line
  says "Looking for ..." with "Stop". Another click, "Stop" or going to another place ends it, and so do 20 s. A call from outside and a click do not end each other.
- An address that leads nowhere covers nothing, and whoever asked hears why. One with a heading goes to it; when the page has no such heading, the page is shown and the answer says so.
- It is a copy of that moment. When the page was changed since, a click or a letter that would change it only opens it as it is now, and a line says so.

Refused: *going to the page and back again.* Leaving a page finishes what is written on it (a half typed `@friday` becomes a date, a password is
sealed) and marks changes as seen, and each page would have to put all of that back.

## The door

`ws.exe` stands beside the program. It sends one request to the open window. A terminal gets the answer in words. Lead gets the outcome and the words separately.

```mermaid
sequenceDiagram
    participant T as ws.exe (terminal, AI)
    participant W as the open window
    participant D as the files
    T->>W: tasks inspect Tasks/20261224-163012.md
    W->>D: Read this task and its deleted copy
    W-->>T: Open, with a version
    T->>W: tasks tick Tasks/20261224-163012.md VERSION
    Note over W: looks at the door at each turn, ten times a second at rest
    W->>D: Recheck version and save between two pictures
    D-->>W: Read back the result
    W-->>T: Done, with a short explanation
```

| Word | Answer |
|---|---|
| `ws tasks`, `ws tasks due` | the open tasks, each with its address. A missing file or day makes the answer partial |
| `ws tasks from Today/2026-12-24.md "Order two trays"` | Add one [linked task](tasks.md#7-what-the-ai-is-told), give its existing address or explain why it could not be added |
| `ws tasks inspect ADDRESS` | State, short title and a version. A deleted task keeps its original address. |
| `ws tasks tick ADDRESS VERSION`, `untick`, `delete`, `undo` | The requested result, a refusal with its reason or an uncertain outcome. A list gives no permission to change a task. |
| `ws tasks create ADDRESS TEXT` | Create one task under a free timestamp name. |
| `ws tasks edit ADDRESS VERSION BEFORE TEXT` | Replace one exact passage in the body. Use an empty replacement to remove it. |
| `ws tasks append ADDRESS VERSION TEXT` | Add text as given, including line breaks. |
| `ws tasks join ADDRESS VERSION SOURCE SOURCE_VERSION` | Copy the source body into this task. Keep both pages. |
| `ws about Map/PROJECT/FILE` | what is known of a place in the code: who works there, what changed last, its wiki pages, whom it asks and who asks it. The same as the small window beside a sentence, with longer lists |
| `ws projects` | each git repository with its folder, its branch, its main line and its other checkouts, read when it is asked. When the main line went on after the folder left it: which files are newer there, and how they are read there ([why](lead.md#an-old-page-1223-built), #1223). Below it the pages of the wiki about it, with the files they speak of and how many decisions stand there ([why](wiki.md#7-what-the-ai-is-told), #1049). An AI inside a Linux gets the paths of that Linux (#734) |
| `ws wiki check` | which pages of the wiki say something that the code no longer has, on which only the code has moved on, and what could not be looked at ([wiki.md](wiki.md), section 6) |
| `ws wiki delete ADDRESS`, `ws wiki undo ADDRESS` | throws a page of the wiki away as the button does, and brings the last one back to its place. The answer names the pages that still link to it (`pkg/wiki/act.blood`, #905) |
| `ws history ADDRESS`, `ws history read ADDRESS ID` | when a page, a task or a note was changed and by whom, and what stood on it then, also of a deleted one ([wiki-history.md](wiki-history.md)) |
| `ws history all`, `ws history deleted` | the last changes of all pages, and what is gone, each with its address. Each answer about changes, that of `ws history ADDRESS` too, says that commits are not in it: a model took them for "nobody changed the code" ([lead.md](lead.md), #1217). No AI is told to read `History/` with git any more: git shows a password that was taken off a page since |
| `ws branches` | every branch that has not landed, in all projects: whose it is, for which line, how old, and what fixed rules found; and which ones have landed, also as one commit ([changes.md](changes.md), section 8) |
| `ws changes new`, `yesterday`, `week` or `months` | `new`: what came into the projects since the last day on which the person looked. Else what was made since that time (`months` is 90 days), for git does not know when it came. Each change under its day with its address and what fixed rules found; and what no rule has looked at yet ([changes.md](changes.md), section 8) |
| `ws brainstorms`, `brainstorms read` | which brainstorms there are and where each stands, and one of them whole ([brainstorming.md](brainstorming.md)) |
| `ws pages`, `pages about`, `ask`, `use`, `run`, `stop` | the small tools that agents write: what each answers, its answer, and the number of a run that takes longer than twenty seconds ([pages.md](pages.md)). Two at most wait at the door for them, so that a slow page never shuts out the other callers. What a page itself wants of Workspace goes through the same table of commands |
| `ws show ADDRESS`, `ws show answer ADDRESS SENTENCE`, `ws show words ADDRESS SENTENCE WORDS [BEFORE] [AFTER]` | "On the screen: ...", or why not. The sentence stands above the page, and the words are marked on it ([lead.md](lead.md)). The whole visit has twenty seconds, including the read and the draw |
| `ws settings`, `settings text-size`, `settings theme` | what is set in this window, and a change of it: "Done. It was Dark." ([acts.md](acts.md)) |
| `ws help` | the commands of this build, from `app/commands.blood` and `app/acts.blood` |

One table in [commands.blood](../../app/commands.blood) names the commands, arguments and handlers, and an area that has acts brings its own ([acts.md](acts.md)). It supplies `ws help` and the tool that Lead receives. One test goes through the whole table like an AI: each action has to show what it did, and none of them changes the page of the day, however its address is spelled ([whole_list_tests.blood](../../app/whole_list_tests.blood), #19). A new row without a line in that test fails.
Only the Show handler gets the controls of the screen. A live block in a page can ask about open tasks or a place on the map. It has no way to send a change through that reader.

| Exit | Outcome | What it means |
|---|---|---|
| 0 | `Read`, `Shown`, `Done`, `Already` | An answer, a target shown, a change made, or a state already true |
| 1 | `Partial` | Use the facts supplied. A missing source or a short answer can hide tasks, changes or callers. |
| 1 | `Missing` | The page opened without the requested part |
| 1 | `Refused`, `Absent`, `Unavailable` | The request was declined, a complete lookup found nothing, or the program could not check |
| 2 | `Unavailable`, `Refused` | Nothing was sent, for example when there is no open window |
| 3 | `Unknown` | A request may have taken effect. Check the result before doing anything else. |

For multiline text, `ws --stdin` takes one UTF-8 JSON array on a single line followed by end of input. For example, `["tasks","create","Tasks/20261224-163012.md","# Parcel\n\nOrder two trays"]`. The [plugin](../../app/lead_tool.blood) sends every call this way. Task text stays off the process command line. A second line, an incomplete array or a request too large for the pipe stops before delivery.

The shipped plugin checks OpenCode's edit permission for each destination. It refuses direct edits in Tasks and Today by Lead and helpers, even with an old grant in a custom profile. Other programs and commands run by a helper can still write files.

[The wire format](../../pkg/door/message.blood) is one JSON value per pipe message. A question has at most 65,536 bytes after encoding, and an answer 32 MB. Use the matching window, client and tool.
The window rejects a different protocol before acting. An answer above 32 MB keeps whole lines and says `Partial`. A missing or damaged answer after dispatch means `Unknown`.

**A long answer reaches an AI whole** (#1181). The door cuts nothing, and how much an AI reads at once is the business of its own tool. Lead gets up to 32,000 bytes as they are. Of a longer one the [plugin](../../app/lead_tool.blood) gives it the first 4,000 signs and the place of a file with all of it, which it searches with `grep` and `read`. When Workspace itself could not find out everything, Lead hears that the file is not everything either, and sees the end, where it mostly stands what is missing. A long line is broken at a blank, and the next one begins with ↪. The status is then `Partial` for an answer, and stays what it was for a change. The files lie in the temporary folder of whoever runs OpenCode, inside of a Linux too, and go after seven days, when OpenCode starts or the next one is written. Until then tasks and pages lie in them as plain text, as they do in OpenCode's own list of what was said. Whoever sets a limit below 32,000 bytes in OpenCode (`tool_output.max_bytes`) gets `Unknown` for an answer between the two. Claude Code does the same with what a command prints, by itself.

| Refused | Why |
|---|---|
| Lead asks again for the next part | 21 turns instead of 3 for 200 KB, and 35 times the cost ([240 runs with a model](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/970-custom-pages/long-answers), 1 January 2027) |
| The window writes the file | It would need a store, a worker and the paths of each Linux. The plugin is already where OpenCode reads |
| OpenCode's own file for what it cuts | The answer is one line of JSON, and `read` shows 2,000 signs of a line |
| A task of more than 32,000 bytes with its `version` | Only who has read all of it may change it (#680) |

OpenCode can still cut out the middle after the tool returns. Before a request or summary, the [plugin](../../app/lead_tool.blood) checks the Workspace results going to Lead. It replaces an unreadable result with `Unknown` in that request alone. The saved conversation, the output limit and other tools stay as they were.

- **A named pipe of Windows** (`pkg/door`), only for the person who started the program and never from another computer. Its name is a new one at each start and stands in the second line of
  `open.lock`, the file that the window holds as long as it runs.
- **Nobody sleeps at it.** The window looks at four places each turn. A thread that waits there would take one of the program's few places for work.
- **`show` says only what is so** (above). When the person went on or something newer was shown, the older question is over and covers nothing.
- A password goes out neither when it is sealed nor when it is half typed (`markdown.before_values`).
- What takes long (`about`, `branches`, `changes`, `projects` and `wiki check` read all projects) has two workers for itself, so nobody at the screen waits for it.
- **Such a question knows its end when it comes in** (`app/inquiry.blood`, #912): 24 seconds, for whoever asks waits 30. The end travels with it to every git that is started for it, as a deadline
  does in [gRPC](https://grpc.io/docs/guides/deadlines/) and in Go. A project or a step gets half of what the question has left while others wait behind it, and all of it when it is the last (`repo.Env.step`, #1245). It is half of the whole and not of the step around it, so steps within steps make no quarters. And a project that used up its half costs it once: the survey of the pages asks in pieces, and the pieces behind leave that one out (`repo.Silent`), for a later share is never longer. That list ends with the question. What nobody knows before the answer counts as waiting: whether another round of `ws changes` follows. After the end no git is started. So a project that hangs is named as the one that
  gave no answer, and the others are told. Before, it took the answer away for all, every time. Refused: to cancel the work. In Blood a git that runs goes on then, and one that is fed answers with
  nothing and calls it well (tried with 0.0.25). **The price:** the only project, when it hangs, holds one of the two workers for 24 seconds and not for 6, and of three such questions at once the third hears that its time was up. Why: a project that is only slow gets its answer.
- An answer is given after the disk has it. Whoever has gone before the window looks gives no order.
- Whatever comes through the door is by the AI in the history: a terminal cannot show who sits at it.
- Refused: a web server (every program and every page in a browser could knock), and a pipe for each question.

## What is pressed stays

Somebody comes back to the window with a click on a row, and at that moment a new row comes above it. A click counts when the button goes down and up on the same thing, so it was lost: 8 of 8 times (#990).

```mermaid
stateDiagram-v2
  free: free, everything is shown as it comes
  click: a click is under way, nothing from outside is shown
  drag: the button stays down, everything is shown as it comes
  free --> click: the button goes down
  click --> free: the button goes up, or the window loses the front
  click --> drag: half a second is over
  drag --> free: the button goes up, or the window loses the front
```

- One place decides, the loop of the window (`run` in [main.blood](../../app/main.blood), `Hands.clicks` in [hands.blood](../../app/hands.blood)). No list has to know of it, and a new one has it by itself.
- What waits: the answers of the workers, the look at the files, callers at the door, the screen of a terminal. The window goes on drawing what the person does.
- Refused: opening the row that was pressed wherever the button goes up. Pressing, moving away and letting go is how a click is taken back.
- Refused: opening at the press, for the same reason. The tree of the wiki does it, for its rows can be pulled to another place.
- Not solved: a row that moves just before the press. No program can know what was meant.

## At rest

Nobody types and nothing comes: then the window sleeps (`app/sleep.blood`, #644).

```mermaid
stateDiagram-v2
  awake: awake, looks again after 16 ms
  asleep: asleep, 0.1 s at most
  awake --> asleep: a look at which nothing came and nothing was done
  asleep --> awake: a key or the mouse
  asleep --> awake: a worker has an answer and wakes the window
  asleep --> awake: a planned moment has come
```

- Blood's own loop has the same rule. Ours stays, for it saves pages and hands out work between two looks.
- The 0.1 seconds are for a caller at the door, whom nobody announces. An open terminal in Agents keeps the window awake, for it is asked with every picture.
- What it costs: a terminal waits 54 ms for `ws tasks` in place of 15, 117 at most (40 times each). Letters are in the file as soon as before, after 0.3 seconds.

One quiet minute, Today open with 60 lines, on the same PC on 29 December 2026:

| | 0.4.0 | 0.6.2 | now |
|---|---|---|---|
| graphics chip busy | 56.8 s | 0.02 s | 0.02 s |
| processor, of one core | 10.8 % | 0.93 % | 0.13 % |
| calls to Windows for files and pipes | 1,189 | 27,590 | 3,550 |
| memory of its own | 114 MB | 174 MB | 176 MB |

**On every pull request**, `app/quiet.ps1` gives the program 15 seconds to settle and measures the next 20. The same visible window of the program it started must be there at both readings. A missing, minimised or replaced window fails the check (#692). The check cannot see a window hide and return between readings. What the program has started counts too, and the log names it. A program that is older than its "parent" is not counted: Windows had given the number of an ended program to ours (#785).

The runner draws with the processor. [Three runs before and three with the check](https://github.com/hmdfrds/workspace-evidence/blob/cf825151d07cc81acc5608d8379426267626d1b0/docs/design/trials/692-window/README.md) on 29 December 2026 stayed within the same limits.

| | Limit | 0.4.0 | 0.6.2 | Before #692 | With #692 | What it catches |
|---|---|---|---|---|---|---|
| processor, of one core | 5 % | **195 %** | 1.4 % | 0.86 to 1.71 % | 1.25 to 1.40 % | a window that draws though nothing changes (#405) |
| calls a second | 100 | 64 | **439** | 48 to 49 | 46 to 48 | a window that does not sleep (#644) |
| memory | 160 MB | 68 MB | 122 MB | 124 to 127 MB | 126 to 127 MB | what somebody adds without noticing. Whoever needs more raises it, with the reason |

The memory grew by 59 MB with Blood 0.0.25 (#556): 50 of them are a second store of letters for ClearType, which makes them sharper. Measured with `BLOOD_UI_CLEARTYPE=0`.

## How quick it is

Three limits (#20): one can write within a second after the start, also with 1,000 tasks, and in a page of 10,000 lines without a delay.

```mermaid
flowchart LR
  A[a key, or a picture] --> B["break all lines anew,<br/>keep only the rows"] --> C["cut the 40 lines that are<br/>drawn into their pieces"]
```

- **A page is laid out anew for each key and each picture.** So nothing on the screen can be out of date. A memory of the layout beside the page was refused: it is wrong as soon as one of the things it depends on is forgotten, and there are eight (#609).
- **A sheet keeps rows, and no pieces.** What is bold, a link or code in a line is cut again when it is drawn, by the function that broke the line (`Sheet.pieces`). To keep 110,000 pieces took longer than to cut them.
- **What is only read is borrowed.** `std.Map.lookup` gives a copy, `get_view` does not. Today copied the whole page about ten times for each picture.

The built program in a real window on the same PC, 30 December 2026. All the work of one letter, of which it stands on the screen after about half:

| Lines on the page | before | now |
|---|---|---|
| 1,000 | 9.9 ms | 4.9 ms |
| 2,000 | 16.1 ms | 7.3 ms |
| 5,000 | 40.9 ms | 14.8 ms |
| 10,000 | 75 to 86 ms | 27.6 ms |

A letter is in the file 0.37 to 0.65 s after the start, also with 1,000 tasks, and 0.3 s of that is the wait before a page is saved.

**On every pull request**, `app/quick.ps1` starts the built program and types into it:

| | Limit | Before #720 (0.7.0) | Since (0.8.0 to 0.14.0) |
|---|---|---|---|
| start until a letter is in the file | 2 s | 0.19 to 0.73 s | 0.21 to 1.37 s |
| what 10,000 lines add to the work of a letter, in yardsticks | 15 | **18.6 to 25.8** | 7.6 to 13.0 |

- **The yardstick** is a fixed piece of work that the same machine does just before and after: to walk through 10,000 lines and their words. GitHub gives six kinds of processors, on which the same program needs up to twice as long. In milliseconds a slow program on a quick machine looked like a quick one on a slow machine, and about once in 70 builds a program without a fault was called too slow (#837).
- **The first click goes to the left margin of Today** (#1102). `Enter-Page` in `app/window.ps1` uses the scale of the window. A fixed pixel can land in chat at 150%, and among the words a link or a tag can take the click. The first letter follows at once.
- **The work is counted in steps of the processor** (`QueryThreadCycleTime`). The times that Windows keeps for a thread go in steps of 15.6 ms.
- **The very first start does not count.** Windows loads and scans a new file then, which took 2.7 s once.
- **A start that took too long is measured once more, and the lower one counts (#1077).** Whatever else runs on the machine only adds time: in 33 runs the start with 1,000 tasks took 0.4 s in the middle and once 2.05 s. The run says when it measured again.
- **Late is not lost (#1179).** The check waits up to 60 s until exactly the typed letters are in the file (`Wait-Page` in `app/window.ps1`, also used by `app/letters.ps1`) and says after how many seconds at most the last one was there. When it is red, it says how many letters are there and from which one on the page is another. `app/late.ps1` tries this with files made by hand. Before, it slept for two seconds and counted, so on a slow disk nobody could tell a late letter from a lost one. The first letter keeps its limit of 2 s: that is how quick a start is, and a disk that slow is red twice.
- **Only the thread of the window counts, and each letter has half a second.** That machine has no graphics chip and needs about 0.2 s of its processor to draw one picture. With ten letters in a second the old program left pictures out and looked as cheap as the new one.

Measured 108 times on 23 machines on 30 December 2026: all 16 measurements of 0.7.0 were red, and none of the 92 others was over the limit for a letter. That was 13 then. In 106 builds from then to 31 December it took 7.9 to 13.0, with the same steps of the processor on the same kind of machine at the beginning and at the end, so the limit lies in the middle of the gap now: 2 above the dearest good one, 3.6 below the cheapest slow one. A new version of .NET can change the yardstick; then the limit is measured anew.

Not measured: a slower laptop, and a screen with more than 60 pictures a second.

## After three years

**On every pull request**, `app/years.ps1` opens the built program on a made-up workspace with 5,000 pages, 1,100 days, 2,000 tasks and 7,500 lines for the AI, and touches nothing (#921). What it does then for each look at the files, every 20 seconds:

| | Limit | Before #936 | Now |
|---|---|---|---|
| work of the window for one look, in million steps of the processor | 160 | **278 to 471** | 81 to 125 |
| its work in each second between two looks | 12 | 1.1 to 4.3 | 1.1 to 4.3 |
| read from the disk | 1 MB | **3.4 MB**, the file of the lines | less than 0.1 MB |

Measured on 18 of GitHub's machines with five kinds of processors on 31 December 2026. On eight of them the script itself said red for the program before #936, green for the one of today, and red for a window that looks at nothing, 24 times of 24.

- **No yardstick here.** At first the work was held against the one of a letter, above. It fits there, and not here: on a quick kind of processor the yardstick takes half the steps and the look nearly as many as anywhere, for it goes through thousands of names and texts in memory. So a good program was red there, once in 32 builds. Four measures were tried on the same machines. With the plain steps there are 2.2 times between the dearest good one and the cheapest slow one. A yardstick that looks names up in memory had 2.35, which is not worth a second piece of work.
- **One look is counted, and not 20 seconds.** What the window does all the time, look or not, differs four times from machine to machine. It has a limit of its own.
- **The first look after the start does not count**, it costs up to twice as much. Of the two behind it the cheaper one counts, for whatever else runs on the machine only adds to it.
- **The limit was 190 until 1 January 2027.** Then #1009 made each look dearer by 40 %, 155 on average, and only one of 16 builds was red. In 45 builds without that fault a look took 79 to 154, so 160 is above every one of them. It is still coarse: 5 of the 16 would be red. Above the limit two more looks are taken, and the cheapest of the four counts.
- **A window that does not look at all is red**, or it would be the cheapest.
- Refused: how much more a look takes when the workspace is twice as large. It needs no limit for a processor, but it does not tell the two programs apart: 1.4 to 1.95 times now, 2.1 to 2.9 before.

- **Times are shown and have no limit.** The disk alone can take seconds on a busy computer (#938).
- **Not in it:** the history, which looks once a minute (every five while somebody writes), and typing. The history has a test of its own, with a disk that refuses each page that did not change (`pkg/history/pages_tests.blood`).

## When words are saved

```mermaid
stateDiagram-v2
  saved --> waits: a letter
  waits --> saved: 0.3 s without another letter
  waits --> saved: 2 s after that letter
```

- **Nobody loses more than two seconds** when the power goes, also who writes without a pause (#729). One rule for Today, Wiki and Tasks (`pkg/editor/pace.blood`). The field of the chat keeps the same times (`pkg/chat/kept.blood`), looks every 0.3 s and can take 0.3 s longer.
- **A pause with a longest wait** is the usual way ([lodash, `debounce` with `maxWait`](https://lodash.com/docs/#debounce)); Obsidian saves [two seconds after a change](https://docs.obsidian.md/Reference/TypeScript+API/TextFileView/requestSave). Refused: a save with each letter, which would write a page of 10,000 lines five times in a second.
- **The window does not wait for the disk.** The wiki gives its pages to a worker, and the others follow ([saving.md](saving.md), #938).
- **A password that is half typed is not saved**, however long it takes. The rest of the page waits with it. One that ends with a sign, `||Zk1a!||`, counts as half typed until the next letter comes or the caret leaves the page or the word (#1201, [secrets.md](secrets.md)). So here a power cut takes more than two seconds: all that was typed on that page since. Taken earlier, a wrong piece of the line could go into Secrets and the password stay in the file.
- **The history has the same form with longer times** (`pkg/history/history.blood`, #1135): a minute of quiet, and five minutes at most while somebody writes. Until then whoever wrote without a pause, a person or an AI, had no version of any page. Why five, and how your words keep your name in the middle of the writing: [wiki-history.md](wiki-history.md).

## Who waits, and for what

Three faults had one look: something waited for a pause, and waited wrongly (#1122). They are three kinds of waiting, and each needs its own rule.

| What waits | Rule | Why not the other one |
|---|---|---|
| what brings words to safety: the disk, and the history | a pause **and** a longest wait; it never asks about the person | without the second one, who never pauses has nothing |
| what would move the screen because of the date: the page of the new day, "new" in Changes | until nobody is at it. **No longest wait** | after that time it would turn the page under whoever writes, and that is the fault (#1134) |
| what belongs to a date and is not on the screen: a line from Ctrl+Shift+N, the copy of the day | the calendar, at once | |

**The window shows one day** (`app/day.blood`):

```mermaid
stateDiagram-v2
  today: shows today
  before: shows the day before
  [*] --> today: start
  today --> before: midnight
  before --> today: ten minutes without a key, a click or the wheel
  before --> today: a page is chosen in the menu
```

- **Everything on the screen follows that one day:** the page that is written on, its large heading, what is due, and what is new in Changes. Two things beside each other never speak of two days.
- **Left alone is ten minutes** [choice]. Too short breaks a sentence in two, too long shows the day before a little longer. Slack uses the same ([help](https://slack.com/help/articles/201864558)). A move of the mouse does not count, a button that is down and a word of an input method that is not finished do. The time goes on while the computer sleeps, so after a night the new day is there before the first key.
- **A record of a visit to Changes knows its day** (`repo.Seen`). Seen counts from the next day on, never after some minutes away (#1136). It is written only while somebody is at the window: what came on Saturday and stood on the screen all Sunday is still new on Monday. Whoever works past midnight and closes the program finds the next morning as new.
- **The price:** whoever reads for ten minutes over midnight without touching anything is led to the new day.

Refused: one clock with two numbers for everybody (wrong for the page, not needed for the history), a shared type for waits (only one would use it), a day for each page (two days on one screen), the new day as soon as the window gets the focus (a glance at the browser at 0:01 would split the sentence), a button "New day". The round: [1122-waits](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/rounds/1122-waits).

## When the power goes in the middle of a click

One file is written whole or not at all (`files.put`, `files.save`). A click can change two, and the power can go between them. Two rules hold for that (#846):

- **What must agree is written down first.** A task and its box on the day: `Tasks/pending-boxes.json` says what is still to be done, and the next start does it (`pkg/tasks/linked.blood`). When the power goes again meanwhile, the start after that does it.
- **Everything else is written in the order in which the state between the two does no harm.** A note goes to the deleted ones before it leaves the map, so for a moment it is in both. A secret keeps its old name beside the new one before a single page is changed. A deleted page of the wiki can keep its line in the tree, which says "missing" until it is deleted there too. A tag with its new name in some files gets it in the rest when it is asked once more.

The disk can also refuse a write, because it is full or another program holds the file, and now and then it does what it says it refused. The window stays open and tries again, and there a third rule holds: **a try that is made again does the same as one that is made once** (#850). `pkg/map/notes.blood` remembers the page of its last try: when it stands on the disk, the edits in it are done. For the page of a day, a task and a page of the wiki `files.Stuck.keep` does it (#860): what stands there is ours when it is the page of the last try, and not the change of another program. Without that, going on writing gave a line twice, or a copy beside the page. A new page of the wiki is saved in the same way, from its first letter (#891).

Every save looks at once, too: when the file holds just the new bytes, the refusal was none (`files.replace`, #891). For most deeds that is all they need. It is not enough alone: a Linux whose file server stopped can have done what Windows gave up, and says nothing for a while.

Refused: a journal for all files together, as a database has. The pages are plain files that other programs change too, so it could not promise more than this, and only one kind of click needs it.

`app/power_tests.blood` lets the power go before and after every write of such a click, on a simulated disk that comes back in more than one way, and starts the program as `main` does. `pkg/wiki/power_tests.blood` does the same with the wiki alone. `app/refused_tests.blood` lets the disk refuse everything from one write on and then work again. The history is written by git: `pkg/history/begin_tests.blood` cuts the power while it is made for the first time (#867), and git was killed at 66 random moments without losing a version (#873). With a real Linux whose file server stopped eleven times while somebody typed, 777 saves were refused and every line stands on the page once (#860). Not tried: a real power cut.

## Many projects

**A quick question never waits behind a long search** (#751, `app/behind.blood`, `Job.queue`). What a click wants takes git some milliseconds; a search through all the code of a project takes up to some seconds, and the Map wants one for each. So the two stand in different lines ("Bulkhead pattern", learn.microsoft.com/azure/architecture/patterns/bulkhead).

**In both lines each project has its turn** (#751, `app/turns.blood`). A project that hangs, or a large one, holds up its own questions and no others.

```mermaid
flowchart LR
  G[a question] --> W{"room for its project<br/>and at its place?"}
  W -->|no| W2[waits] -->|one of them is over| W
  W -->|yes| D[a task of its own asks git] --> O[over]
```

- **A place** is Windows, or one Linux. When a whole Linux hangs, the others go on. A question about several projects has a place of its own, for it can hang on any of them: when they stood among the others, one silent project kept the pages waiting 10.1 s in place of 3.0. The council gave them a third line; a place does the same without one.
- **Two quick questions at once for a project, and one search.** With one, a click on a change would wait behind a long story of the same project.
- **Four at once for a place.** [`repo` of Google](https://gerrit.googlesource.com/git-repo/) asks up to eight repositories at once, the git of VS Code five.
- Refused by the [council](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/many-projects/round-1.md): rounds over all projects (each waits for the slowest one), and a list of silent projects (one that hangs has its own tasks and no more). It also refused an `sh` that stays open in the Linux, for joined questions are as quick. Since #1044 there is one: the questions of a click wait for each other and cannot be joined ([linux-line.md](linux-line.md)).
- **One task keeps the line, and starts another when there is something to ask.** The first try had 24 workers that stood ready for the worst case. A window at rest took 163 MB in place of 135, and `app/quiet.ps1` refused it. Threads that have nothing to do for 5 s go back to Windows (Blood 0.0.25, `CARRIER_IDLE_NS`).

**What does not wait for each other travels together** (#751, `vcs.ask_all`). Before, each search of a project waited for the one before it.

```mermaid
flowchart LR
  F[the files of the project] --> S["all searches for the kinds<br/>of code that it has, side by side"] --> W[the files that count, whole] --> A["Java only: the types above them,<br/>one level after the other"]
```

- **No search for a kind of code that no file is of** (`calls.Kinds`): each one walks through the whole folder.
- **Every line that names a class or an interface is asked for once** (`DECLARED`). Where a type above a controller stands is looked up in there, in place of a search for each level.
- **A search has four threads**, and not one for each core as git would take: on 32 cores that took longer and asked for three times the memory (`pkg/vcs/settings.blood`). With 32 threads only two searches of a project were let run at once; with four that rule changed nothing any more, so it is gone.

### What git is told

A person sets how git shows things to eyes; here a program reads them. With `grep.lineNumber=true` a lock that the project had made itself was not found, so nobody was told that it went (#917).

```mermaid
flowchart LR
  P["settings of the person<br/>and of the project"] --> G
  L["one list, before every command<br/>(pkg/vcs/settings.blood)"] -->|goes before them| G[git] --> A["the same answer<br/>on every computer"]
```

- **No program that a project names for showing its files is started.** Git lets a project name programs that turn its files into text, and starts them also when it shows nothing and only searches (`git log -S`). Five questions lacked the switch against it, for it was written at each question (#1174). Now the same place adds it to every `log`, `diff` and `show`. A project inside the project has settings of its own, and with `diff.submodule=diff` git starts another git in there that hears none of it; so that setting is said for every git too. What is not committed in there is not looked at, for its settings can name filters. A file is not compared where the project itself names a filter, and that is said. Two other ways are still open and wait in #401: a hook in the settings of a project, which `read-tree` starts for the draft, and a driver under `[merge.evil]`.
- **One list for every git**, and not a switch at each question, for the next question would lack it. Each of 71 settings was tried alone against 34 questions of all kinds: 12 changed answers. What is on the list has a test that fails without it.
- **Of the environment only `GIT_CONFIG…`, `GIT_EXEC_PATH` and `GIT_DEFAULT_…` are let in.** `GIT_DIFF_OPTS` would even go before the switches of the program.
- **Nothing is fetched**, by an old git neither: `GIT_NO_LAZY_FETCH` is known since 2.45, so `GIT_ALLOW_PROTOCOL=none` stands beside it. Tried with 2.54 on Windows and with 2.43 in a Linux.

| git | Answers held against those of 2.54 (31 December 2026, on Windows, all kinds of questions) |
|---|---|
| 2.40, 2.41, 2.43 | the same |
| 2.38, 2.39 | what is new in a branch since you read it cannot be told apart, and that is said |
| 2.31, 2.34, 2.36 | the same as above, and neither conflicts nor what was written by hand in a merge are shown |

A git older than 2.40 is therefore named in Changes and for the AI, with its version and with what is missing, for Windows and for each Linux (#933, `pkg/repo/gits.blood`). A new enough one is asked once, an old one at every look, so that the line goes when it was renewed.

**An answer about all projects looks at four of them side by side** (#751, `vcs.PROJECTS_AT_ONCE`, `std.tasks.for_n_bounded` of Blood, which keeps the order). It was one after the other, and before each message to the AI too.

| ten projects, seconds | in a Linux | on Windows |
|---|---|---|
| what lies in them, before a message | 2.3 to 2.7, now **0.6 to 0.7** | 0.8, now **0.3** |
| what is different after the answer | 1.3, now **0.6** | 0.5, now **0.3** |
| what colleagues brought meanwhile | 1.2, now **0.6** | 0.3, now **0.1** |

- One project that cannot be read loses its own answer and no other (`pkg/vcs/side_tests.blood`).
- The red alarm compares each main line with itself in the same way. Who still calls what is gone is looked for one after the other: it is rare, and reads all projects.

**What comes late still counts** (#881). The pages look every 20 seconds, and git may take a minute. A question about a folder is therefore out once, and its answer counts whenever it comes, as long as the folder is still there: `State.owed` in [Changes](../../pkg/changes/asking.blood) and on the [Map](../../pkg/map/map.blood). A number for each look is right only where the question itself becomes another one, as for a comparison. Before that, a project whose git needed more than 20 seconds never showed its uncommitted work, and each look asked again beside the last one. The Wiki reads all its files the same way since #887 (`State.ask` in [Wiki](../../pkg/wiki/wiki.blood)): once at a time, and once more when somebody asked or something was written here meanwhile.

**What is not known takes nothing else with it** (#881). When git does not tell what is not committed, the files stand on the Map and the branches in Changes all the same, and a line names the reason. That holds inside a Linux too, where up to four questions travel together over one line that stays open: each answer comes back alone, and what has come counts when the line is cut. Whatever still runs there ends with it ([linux-line.md](linux-line.md), #1044). It holds between projects as well (#966): one clone without the contents of its files silenced the red alarm for 205 projects, and let them all be searched again every 20 seconds. Now it is named beside the alarm. A refusal of git is an answer and holds until something moves; only a silence is asked again, and less and less often while it lasts ([broken.blood](../../pkg/calls/broken.blood)). The files of a commit on the Map follow the same rule ([nothing.md](nothing.md), #1127); there a refusal is also asked again every ten minutes, with the history, and both when the Map is opened, for a project in which nobody listens never says that something moved.

**Nothing is no "no"** (#893). Git answers yes, no, or not at all: it was not there, took too long, or was stopped. A silence that was taken for a no stayed for as long as the program ran: a merged branch in the open work, a lost access rule without its mark. So the place where every question to git passes notes a silence in what the question was asked with (`repo.Env`, [env.blood](../../pkg/repo/env.blood)), and no function in between can lose it. Each project and each question has a note of its own (`Env.apart`). [unsure.blood](../../pkg/vcs/unsure.blood) says for every kind of answer what it is worth then; a new kind does not compile without its line. Changes says it, and asks again when the person comes back (`Facts.ask_again`). [no_answer_tests.blood](../../pkg/vcs/no_answer_tests.blood) silences each git of each question once. What the others say is kept from the first time and said again ([replay.blood](../../pkg/trial/replay.blood), #1189), or a question with n gits would start about n × n; only a git that writes files runs each time. The questions who calls what and those of the map have the same test beside them (#900): `pkg/calls` names the projects in which nobody could look, or says `unsaid`; the map says `lost`, and its questions that are asked only once, where a moved file went and which files a change has, are asked again.

The same holds for files (#904). One that cannot be read at the first look is not one that is not there: Today offers no second page for a line then, the Map says that it lacks its notes, a page of the wiki is not told as new later, and a WSL that does not answer is not "no Linux" (`wsl.names`). [unread_tests.blood](../../app/unread_tests.blood) lets each read of a window that opens fail, and each one of the look after another program changed everything: a page shows what it shows else, or says what it lacks.

**Whether a change has arrived on a line is judged once** (#1117). Seven places each had a way of their own, so two pages could say different things about one commit. Now names find a copy and its code proves it, in one place ([arrival.md](arrival.md)). Its answer can only be made there, and the border test names who may ask. Compare uses it; the other pages follow.

**A picture that is still right is not made again** (#955). An open page of Changes asks every 20 seconds, and nearly always nothing moved. So each picture has a stamp for everything it was made of: where branches and tags stand, what is checked out, who looks and since when, which old releases are wanted, where a cut clone ends, and the day. The page brings the stamp along, and while it holds git reads no history and only the time of the last fetch comes back (`picture_stamp`, `pkg/vcs/tree.blood`). Whoever comes back to the page brings none and gets everything anew. An answer that git gave only in part has no stamp.

**A project in which nothing moved is not asked at all** (#979). To find out that a stamp still holds took git three to five starts for each project, and inside a Linux 69 programs and threads. So one look every 20 seconds, for all pages together, first hears whether something moved: in the files, or where git keeps the branches (`repo.Heard`). Each answer keeps the question that it answered, with what was heard in it; when the next question would be the same to the letter, none is sent (`pkg/changes/unmoved.blood`). That holds for the pictures, the lists and the open work of a project, and for the main lines of all of them, on which the red alarm and "tell me when it is in main" stand. Those are asked for behind the look, with the list of projects that it has just read (`State.watch`); before, they read all folders once more, on every page.

| | |
|---|---|
| Inside a Linux | one script for all projects of the look: the files that git finds changed or new, and the small files of git, each with its time and size (`pkg/vcs/heard.blood`) |
| On Windows | Windows tells what moves under the folders of the settings, and each place in them keeps the number of the last look at which it had moved (`pkg/listen`). When too much comes at once, everything there counts as moved |
| A folder in the network, or one that is gone | nobody listens, and git is asked as before |
| The list of projects of a folder | the last one stands while nothing moved in the folder, in the `.git` of each project and in what git knows of its worktrees; the same script, or Windows, says so |
| Something was left out, by the script or by git | asked again at the next look |
| The Map | the same question, with the place of the project on the map. Its parts file lies in the folder of the program, where nobody listens, so the worker looks at the time of that file, and starts git only when something is another one (`read_ground`, `pkg/map/ground.blood`). A project with files that git was told not to compare is always read, and so are parts that were written in the last three seconds (`Stamp.settled`, `pkg/files/changed.blood`) |
| What moves outside of a project, such as the settings of git for the whole computer | all is asked once more after ten minutes |

**A commit does not wait for the clock** (#1025). On Windows the same worker listens once a second between two looks too, and when branches moved, or what is checked out, the look comes at once (`app/listening.blood`). Files that are edited, built or staged come with the clock, for a build writes thousands of them. There are at least two seconds between two such looks. VS Code does the same with a wait of one second before it and five after it, and only while its window has the focus (`repository.ts:3302` at 1.151.1); here the window often stands beside the one that somebody works in, and only the project that moved is asked. Measured on 1 January 2027 with eight commits in two small projects, until git had read the new history: 9.6 s on average before, up to 17.3 s; now 0.4 s, at most 0.9 s. At rest it takes the program as much as before.

Inside a Linux Windows is told nothing, but the Linux tells it itself (#1037). Git writes into a small file whenever another commit is checked out or somebody has fetched, and one `tail -F` for each Linux sleeps until such a file grows (`pkg/listen/afar.blood`). So a commit, a switch, a merge, a rebase or a fetch starts the look at once; a branch or a tag made alone and changed files come with the clock. Measured on 1 January 2027 as above, with both projects in a Linux: 12.2 s on average before, up to 19.7 s; now 1.0 s, at most 1.1 s. When the program was closed, and when it was killed, no `tail` and no `wsl.exe` of it was left.

It also keeps the Linux standing while the program is open. Windows ends a Linux about 15 seconds after its last program, so when nobody else worked in it, each look every 20 seconds started it anew (kernel log of the Linux, 1 January 2027). Three minutes at rest with two projects took the Linux 8.7 s of a processor before and 0.3 s now; the program 0.4 s and 0.6 s.

```mermaid
stateDiagram-v2
  [*] --> listens: a look finds projects there
  listens --> told: a line
  told --> listens: a look comes by
  listens --> ended: it ends by itself, or ten minutes are over
  told --> ended: it ends by itself
  ended --> listens: the next look
  listens --> [*]: no project there any more, the Linux did not answer, or the program ends
```

It never says what moved, so a mistake in it can only cost a question, or show something ten minutes late.

Windows does not rename a folder that lies above a watched one while the program is open. The folder of the settings itself, and everything in it, can be renamed and removed as before.

Measured on 31 December 2026 with ten projects in a Linux and nobody at the window, processor time in three minutes: the Linux 17.8 s before and 7.6 s with the first step, the program 2.4 s and 1.1 s. A trace of the file server in the Linux then showed who else read there: the question for the main lines, which went through all folders again on every page. Without that, and with the list of projects that stands, the same evening and one after the other: the Linux 9.3 s and 4.3 s, the program 1.2 s and 0.2 s. What is left is the script that listens.

On Windows, on 1 January 2027, with three projects and nobody at the window: 135 gits in three minutes before, 7.2 s of their own time and 1.5 s of the program; now none, and 0.6 s of the program. With the Map open: 54 gits, 4.1 s and 1.5 s before; now none, and 0.7 s of the program.

**What did not change is not searched again** (#751). Who uses whom takes the Map 2 to 11 searches through all files of a project. So the answer belongs to a stamp, and the look at all projects, on each visit and every 20 seconds, brings the stamp of each one. The same holds for the tasks (#921): a look that reads no file and misses none leaves the cards as they are (`State.take` in [Tasks](../../pkg/tasks/disk.blood)). So whatever else changes what a card shows arranges the cards itself. And what the window does with all lines, tasks or days at a look goes through them once, with a map or a set and never with a search for each of them.

```mermaid
stateDiagram-v2
  [*] --> searched: first look
  searched --> known: the answer for this stamp
  known --> searched: another stamp
  searched --> lost: no answer
  lost --> searched: somebody comes to the map
  known --> searched: somebody comes, and the stamp is blind
```

- **The stamp** (`pkg/map/ground.blood`): the commit, the names of all files, and for each changed file when it was written and how long it is, or that it is gone. A file that git was told not to compare (`git update-index --assume-unchanged`, `--skip-worktree`) counts like a changed one, for `git status` never names it.
- **Blind** is a stamp that cannot say everything: more than 200 such files, or a project whose settings start a program to compare files.
- **An answer for an older stamp is dropped.** What was found before stays while a search runs, and also when it fails.

## A file of a Linux by its name

A name in Linux can have any sign but `/`. Windows allows nine of them (`" * : < > ? \ |` and those that cannot be seen) in no name, and the share of WSL shows each as another letter: U+F000 and its number. So a file that git calls `a "b".md` is not there for Windows by that name (#827).

- **The whole program uses the name that git has.** One layer in front of all files gives Windows the other one, and gives the real one back when a folder is listed (`pkg/shares/named.blood`, `pkg/wsl/signs.blood`). No area knows about it.
- **Not covered:** a new file in a folder whose own name has such a sign. The program writes into no folder of a project.
- A made history with such names is asked every question that the program has for git, on Windows and inside a Linux (`pkg/vcs/history_tests.blood`).

## When files do not answer

The files of a Linux come to Windows through a small server in that Linux. When it stops, a call ends only after 10 s, and when nothing was asked for 12 s or longer it never ends (#111, [measured](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/wsl-share-silent)). A look at a project reads hundreds of files one after the other. So one call speaks for all: a [circuit breaker](https://learn.microsoft.com/en-us/azure/architecture/patterns/circuit-breaker) for each Linux (`pkg/shares`).

```mermaid
stateDiagram-v2
  [*] --> answers
  answers --> silent: a call was given up
  silent --> asked: a minute is over
  asked --> answers: it came back
  asked --> silent: it was given up
```

- **Every call has an end.** One thread looks after all calls that are out, once a second (`pkg/shares/ended.blood`). After 20 s the Linux counts as silent, and the call is ended with the way Windows has for that ([CancelSynchronousIo](https://learn.microsoft.com/en-us/windows/win32/fileio/canceling-pending-i-o-operations)). 20 s is longer than Windows takes by itself, and longer than a Linux needs to start (2.7 s, measured).
- **While it is silent, every other call fails at once.** Other Linux systems and the files of Windows are read as always. "Not there" is an answer like any other.
- **It is one layer in front of all files**, for the workers and the window. An area only sees a call that failed with `TimedOut`.
- **The window says it** in one line, "The files of Ubuntu do not answer. They are asked again every minute.", until they do. Then the pages are read again.
- **What was read before stays**, and the page says how old it is. A file that cannot be read looks as if it were not there, so a look at a folder counts only when the folder answers before and after it (`pkg/vcs/find.blood`). Git is still asked for the list of changes, for it runs inside the Linux.
- **The program ends without what nobody will see** (`app/crew.blood`, #879). After the window is closed it waits for what is owed: a message, a new name in the pages, the history, a copy. It gives up when nothing was finished for 75 seconds, for a program that a worker has started may take a minute, and a slow disk that works is not cut off (#938). What only reads is not waited for (`Job.holds` in `app/behind.blood`), and Windows ends its git with the program. Then the last words are kept.

## On a computer with one processor core

Blood lets as many workers run at once as there are cores, and the thread that starts workers keeps one of these places until it has waited for one. The window starts all of them and then sleeps in Windows. On one core most workers never started, and `ws` hung for 20 to 30 s. So the window waits once for an empty task when all are started, and has no place from then on (`step_aside`, `app/crew.blood`, #964, [tried](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/one-core)).

The same holds for every worker and any number of cores: Blood does not see that a worker sleeps inside a call to Windows, so the worker keeps its place until the call is back. On two cores two such workers held up twelve other tasks for 8 s in that trial. So a call that can wait for long gets a thread of its own in C, and the worker asks for the answer with `std.tasks.sleep` in between, as the window for a folder does (`pkg/desktop/folder.blood`).

## When the program ends by itself

A fault in Blood cannot be caught: the whole program ends, whichever worker had it. So every function that reads a text from outside is tried with damaged texts at every pull request ([STRUCTURE.md](../STRUCTURE.md), rule 7). For the fault that nobody knows yet there is a question at the next start (#794). Without it a text that is read at the start ended the program within a second, at every start and without a word.

```mermaid
stateDiagram-v2
  [*] --> Everything
  Everything --> Question: a fault within a minute after the start
  Question --> Everything: "Read everything"
  Question --> Pages: "Only my pages"
  Question --> Question: closed without an answer
  Pages --> Question: the next start, whatever happened
```

- **The question is a window of its own, before anything is read.** So nothing that is read can end it.
- **"Only my pages" leaves out what others have written**, the projects and the chat. The settings keep the list of projects, and what was seen in Changes stays as it was.
- **The pages are read and saved as always.** Opening them unread, one at a time, was the first idea. Then an area could save what it had never read.
- Another version of the program asks nothing, for it may have the repair.
- **What it does not help against:** a page that ends the program at every start. The question then says that a page did it, and shows the report. The page has to be mended or moved away by hand.

The state is one line in `Crashes/start` (`pkg/desktop/starts.blood`), the window is `app/opening.blood`. Firefox asks in the same way after faults soon after a start ([nsAppStartup.cpp](https://github.com/mozilla-firefox/firefox/blob/main/toolkit/components/startup/nsAppStartup.cpp), read 30 December 2026).

**The report says which version it was, and where the fault lay** (#1159). The build writes its commit and the day of it into `version.txt` beside the program, and each start writes that as the first line of `Crashes/last.log`. `git tag --contains <commit>` names the releases that have it. A fault of memory leaves addresses, and Blood writes the names of the functions instead when `workspace.pdb` lies beside the program, so it goes with every copy. Lines of the code are not in it: Blood 0.0.28 writes none. Now and then the report has only numbers: 7 times of 1,920 while the program started, most likely because Windows loaded a library in the same moment, and then it gives Blood no names ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1327-names-of-a-crash/README.md)). After a stack overflow it always has only numbers, for Blood asks for no names then (`compiler/llvm/llvm_crash_unwind.blood`, `dbg_ovf_chk`, v0.0.28). With the program of that version `app/names.ps1` finds them later. `app/fault.ps1` makes the finished program die on each build of GitHub and reads the report, and tries that way too.

Kept apart, the names would need the right file for each old report, and a program to put both together. In the folder they are 6 MB, which nothing reads before a fault. The file also names the home folder of the account that built it, so only a build of GitHub is given to others.

### What a killed one leaves behind

While it runs the program has a folder of its own in the temporary folder of the computer: work that is not committed, as git keeps it, and what the scripts of pages run from and print. It goes when the program ends, or all but what a worker still has open. Whoever is killed cannot clear anything, and a password can stand in what a script printed. So the next start does it (#1195, [`room.blood`](../../pkg/files/room.blood)).

```mermaid
stateDiagram-v2
  [*] --> held: the program starts, and locks a file in it
  held --> [*]: the program ends
  held --> left: it is killed, or a worker still has a file open there. Nobody has the lock
  left --> [*]: a next start gets the lock, and clears it
```

| | Why |
|---|---|
| A lock says who lives | Two programs can run at once. A number of a process is given to another one later, and an age says nothing of a program that runs for weeks. The Rust compiler clears its own folders [in this way](https://doc.rust-lang.org/nightly/nightly-rustc/rustc_incremental/persist/fs/index.html) |
| The lock goes last, and while it is held | What could not be cleared is found again at the next start. Whoever had just made the folder and gets the lock too late sees that the file is gone, and takes a new one |
| A worker does it, beside all others | Much can be left, and no start waits for it |
| Where the disk has no locks nothing is cleared | Nobody knows there who lives |

## Whose folder it is

The program writes only into a folder that is its own. Before #1133 it took whatever was called `Workspace` in the home folder, put its files between those of a project, and deleted what was called `.changed` there.

```mermaid
flowchart TD
  N{"WORKSPACE_FOLDER<br/>names one?"} -- yes --> T["that one"]
  N -- no --> H{"does the home folder<br/>answer?"}
  H -- no --> W["a small window says it,<br/>nothing is written"]
  H -- yes --> L["look at Workspace, Workspace 2 … Workspace 9"]
  L -- "one is its own" --> T
  L -- "none is" --> F["the first that is<br/>missing or empty"]
  L -- "one gives no answer,<br/>or all nine are somebody's" --> W
  F --> S["the sign .workspace-folder,<br/>before anything else"]
  T --> S
```

- **Its own** is a folder with the file `.workspace-folder`. One from before that file is known by what the program had written: `History/HEAD`, `Crashes/start`, `Crashes/last.log` (from 0.6.0 on), or a `chat.json` as `pkg/opencode/setup.blood` writes it (at every start from 0.9.0 on, before that only once opencode was connected). None of them is always there: without git there is no history, and a copy that was unpacked has no `Crashes`. A folder of 0.5.0 or older has none of them when there was no git and opencode was never connected; it stays as it is, and the line above the page says where it lies. Names of pages say nothing; anybody can have a folder `Today`.
- **Nobody is asked.** "Use it all the same" would be the fault with a yes to it. "Take another folder" would have to be remembered outside of that folder, and when that note is lost the program opens empty. So it takes the next name, says so once above the page, and Settings always says where the pages are, beside their copies. Whoever wants another disk names it in `WORKSPACE_FOLDER`.
- **No clear answer is no "not there".** The pages can be behind a link to a disk that is away. So the program stops and writes nothing. The home folder is asked first, for Windows says of a share that does not answer that each thing on it is missing, after a wait.
- **One rule for three programs:** `ws.exe` and `secret.exe` ask the same function and make nothing (`pkg/files/home.blood`).
- A folder of somebody else that an older version has already taken counts as the program's own.

[SiYuan](https://github.com/siyuan-note/siyuan/blob/v3.9.1/kernel/api/workspace.go#L38-L49) refuses a folder that is not its own too. That a program takes the next name by itself was found nowhere else. How it was decided: `docs/design/rounds/first-start` in workspace-evidence.

**Which Linux:** `~/work` and `/home/ana/work` are in the one that Windows starts by itself. With Docker that can be one in which nobody works, and there the folder was looked for. Now it is the only other one; when there are several, the line says to write the whole path. The list of the Linux systems and this rule ask the same place (`nobodys` in `pkg/wsl/wsl.blood`).

Tests: `pkg/files/home_tests.blood`, `app/home_tests.blood`, and the finished program with a home folder of a trial: `app/first.ps1`.

## Where the window stands

The window opens where it was closed, maximised when it was (#421).

```mermaid
flowchart LR
  A["it loses the front, or ends"] --> B["`window` in settings.json,<br/>when it is another place"] --> C["next start: put there<br/>before the first picture"]
```

- **Windows keeps the count** (`GetWindowPlacement`, `SetWindowPlacement`; `pkg/desktop/stand.blood`). A maximised window knows where it goes back to, and
  one whose screen is gone is brought to a screen that is there.
- **Nobody sees it move**: Blood shows its window only with the first picture, and that is drawn in the right size at once.
- **Folded away or with F11 over the whole screen is no place.** The one before stays.
- **It is put there twice.** On the way to a screen with another scaling Windows lets a window grow by the difference, though the place says already how
  large it is there. The second time it stays as it is told. Tried with a second screen at 200 %: put there once, a window of 2400 by 1600 points came back with
  4800 by 2180; twice, it is the same to the point, normal and maximised ([the trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/105-real-hands)).
- `app/quiet.ps1` gives the built program a place, makes its window large, closes it and reads what was kept, for every pull request.

## How large the letters are

Whoever needs larger letters has told Windows so: Settings, Accessibility, Text size. The window follows it, at the start and while it is open (#1160, `State.follow_letters` in `app/main.blood`).

- **The whole window grows, not only its letters.** Every row is as high as its letters and every column as wide as its words, so letters alone would be cut off. It is the same as a larger display scale, for this one window. What fits into it gets less.
- **The window keeps its place.** Blood makes it larger together with its letters, and nobody asked for that. Maximised or snapped to a half of the screen it stays as large as it is, and it does not come in front of the window in which somebody moves the slider. What is in it is laid out anew for the points that fit now. Windows tells a window its size only when it becomes another one, so one that is maximised or fills the screen (F11) is told by the program itself (`desktop.put_back`).
- **Up to 160 percent.** Blood allows no more, and Windows goes up to 225.
- **The number is read from the registry** (`pkg/desktop/letters.blood`) at each look, as for "Animation effects". Windows gives it to other programs by WinRT, which reads the same one.
- Refused: a size of its own with `Ctrl` and `+` for the window. It would be a second place for what is set once for the whole computer. These keys change something else: the letters of the pages, 16 or 17, as the buttons in Settings do ([acts.md](acts.md)).

**On every pull request**, `app/text-size.ps1` sets Windows to 150, 200 and 100 percent while the built program is open: the window stands where it stood, a click lands on the same letter, and the line at the top is still there. It does so maximised, with F11, snapped and behind another window too. At 150 percent a window 800 pixels wide has room for the menu and the chat and none for the page, for the chat does not give way ([#502](https://github.com/hmdfrds/workspace/issues/502)).

## What a new page costs

Counted on 30 December 2026 with a page made for it and thrown away (a number and a button): its own folder, and 24 lines in nine files of `app/`. No
other page was touched.

| Lines | Where |
|---|---|
| 11 | its answers in `app/pages.blood` |
| 9 | `state`, `shown` (3 each), `window` (2), `edits` (1) |
| 4 | its `Dep`, its line in the menu, its address for a short note, its row in `app/borders_tests.blood` |

Nobody has to know these places by heart. The compiler named 18 of them, one after the other, and a test names a page that `PAGES` lacks. That holds only
as long as no `match` on a page has a rest without a name, and a test refuses one (`app/borders_tests.blood`, #724). Before that, a page that was forgotten
in `app/shown.blood` was closed by its first scroll. Two tests about the height of the menu have to know a new line in it.

## The tool of the leading AI

One file, `.opencode/plugins/workspace.js`, that opencode loads from the folder of the workspace (`app/lead_tool.blood`). The command table supplies the arguments for each operation. The plugin sends them to `ws.exe --tool` as one array on standard input and checks the returned status, exit code and protocol. Lead gets the result and explanation. A digit or a sentence cannot confirm a change.

```mermaid
flowchart LR
  P[you, in the chat] -->|"what is due?"| L[the leading AI] -->|"workspace: due"| J[workspace.js, inside of opencode] --> E[ws.exe] --> W[the open window]
  H[helpers] -. "do not see it" .- J
```

- **No shell and no server.** The leading AI still runs no command; this tool is all that it has more.
- The agents that opencode brings along are not offered the tool. One that you made yourself sees it and is refused.
- The program writes the file whole at each start. Its rules (`lead.md`) are yours to change, and are joined with what you changed.
- Refused: a server for tools (MCP) that would run beside the window, and a shell that may only start `ws.exe`: what a shell takes is hard to fence in.

## Every other AI

Claude Code, Codex or any AI that reads files and starts commands needs no connection of its own (#32).

```mermaid
flowchart LR
  A["any AI, started in the folder"] -->|"reads at its start"| M[AGENTS.md]
  A -->|"tasks, wiki, notes on the map"| F[the files] --> W[the open window]
  A -->|"what came in, who asks this code, show me"| E[ws.exe] --> W
```

- `AGENTS.md` is written at the first start and renewed at each one, also without opencode (`renew_texts` in `pkg/opencode/setup.blood`). What the person changed in it stays.
- Tried with Claude Code and its smallest model on made-up projects, with the rules loaded: a task, a correction in the wiki and a note on the map were right each time (2 of 2 each). "What came in" and "show me the page" went through `ws.exe` 6 of 6 times, and 0 of 3 times without that part of the text.
- Tasks from a day go through `ws.exe tasks from`, never through a file: the window knows which line has a task already. Of twenty made-up days that were asked for twice, 19 were right with it and 11 without ([the days](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/42-daily-tasks/any-ai.md)).
- The page of the day belongs to the person. "The page is written by the person" was not enough: all three wrote into it. "Never change it, also not when you are asked to" was kept 3 of 3 times. It is a rule, not a lock: only opencode has a lock for it.
- Refused: a server for tools (MCP). It would be a second way to the same actions, to be set up in each AI, and nothing in the trial needed it.
- Not tried: Codex and other AIs, and a Linux inside of Windows.

[The trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/32-any-ai)

## What the leading AI may do

Everything the program offers, through the same three doors, and it stands in the history. Changes to code go to helpers. The page of the day is only read, by every AI.

## How far it is

| Step | What | State |
|---|---|---|
| 1 | The window: one value for what fills the middle (`app/middle.blood`) and the same questions to every page (`app/pages.blood`) | built |
| | Show and back (`app/shown.blood`) | built |
| 2 | Tasks checks the version before a state change (`pkg/tasks/act.blood`) or text edit (`pkg/tasks/text.blood`). Creation needs a free name. | built |
| | Give a task after checking the page and saving the message ID (#696) | on screen only |
| 3 | The door and `ws.exe` for a terminal: tasks, show and what is known of a place (`pkg/door`, `pkg/ws`, `app/asked.blood`) | built |
| | The tool of the leading AI (`app/lead_tool.blood`) | built |
| | "What came in, and why" (`pkg/changes/told.blood`, `app/came.blood`, #202) | built |
| 4 | Pages that the AI makes: text, answers and buttons that ask the AI ([pages-by-ai.md](pages-by-ai.md)) | built |
| | Scripts of their own, on Windows and Linux (`pkg/script`, `app/scripts.blood`) | built |
| 5 | The other areas, one at a time, what is really used first: the history of a page (`pkg/history/story.blood`, #902), and a page thrown away and brought back (`pkg/wiki/act.blood`, #905) are built, and which branches have landed (#908). Another one comes when something that was really wanted could not be done without it. Missing, among others (#1141): settings and the theme, adding a project | begun |
