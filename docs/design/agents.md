# Chat and Agents

## 1. The two places

Chat follows you from page to page on the right. It is one conversation with the lead. In **Agents**, OpenCode takes the middle of the window, with its own tabs. The chat makes room for it. [Today](today.md) and **Waiting for you** link to both.

| Click | Opens |
|---|---|
| A line you gave to the AI | Its answer in chat and any [changes](changes.md) found for it |
| A helper in chat | The helper's session in Agents |
| A session in the menu | That session in Agents |
| **Agents** | OpenCode in the current terminal or its start screen |

### Why opencode

Firda, 2026-12-23: "the ai that i will use here in this app is only opencode", without a paid API (#516). Asked again on 2027-01-01 whether our own wrappers around Claude Code, Codex and others would be better, an agent recommended to stay; Firda has not answered that. The reasons:

- One server over HTTP gives the chat, the helpers and the sessions, with many providers and without a paid API. Each wrapper of our own would speak another language and have to be looked after.
- Other AIs are not shut out: they read the files and use `ws.exe` (#32).
- What would change it: opencode blocks something that is needed. Then the common protocol ACP is looked at first, which opencode 2.6.4 has (#32).

## 2. Chat

Before the first connection Chat says in one sentence what OpenCode is. **What is opencode?** opens its own page, and only **Connect opencode** starts anything. If OpenCode is missing, Chat says where to get it and keeps trying. Each try [looks for it again](../../pkg/opencode/installed.blood), also behind the script that npm installs, so nobody has to restart Workspace after installing it (#920).

Enter sends. Shift+Enter starts a new line. An [unfinished password](saving.md) stays in the field. An existing draft can still be edited while disconnected. Enter there keeps the words and queues nothing, even when the connection comes back. If the subject contains a password, **Go to reply** leads back to the field. **Remove subject** keeps the reply and lets it save. **Reply** puts the subject above the field for one message. Remove the subject with × and keep what you wrote. F6 moves the keys between the field and the page without sending.

The field and its subject live in `Chats/lead.json`; [each conversation has such a file](conversation.md#one-file-for-each). Clearing the field saves an empty draft before removing the file. Even if the removal is lost, the earlier words stay gone. A half-written or open password holds up a save. On startup Workspace tries to set a damaged draft aside and reports where the copy went ([keeper.blood](../../pkg/chat/keeper.blood)).

If that file cannot be read or replaced, [Chat](../../pkg/chat/recovery.blood) keeps the latest safe edit in `Chats/lead.recovery.json` when it can. This includes clearing the field. Both files leave out open and half-typed passwords.

A disk can take a file and say no all the same. So what was given to either file last is ours, and Chat goes on from it. Any other version there is of another program and is never written over ([late_tests.blood](../../pkg/chat/late_tests.blood), #864).

- Words begun before the first read go below the earlier words. A different subject or a retry stays separate, even if the words are identical. During password entry Chat keeps the last safe field with its retry ID. A receipt retires that retry without disturbing newer typing.
- After a good read, the edit replaces that version. If another program changed it, Workspace keeps that program’s copy beside it and names the file.
- Chat saves the resolved draft in the recovery file before replacing the file itself. A restart between the two writes cannot append the same words twice. Once the draft is saved, Chat removes the recovery file. Nothing is sent.
- If neither file can be written, copy the words before closing the window. A warning appears when the save fails while the window is open.

**Send** saves the words, subject, message ID, chat and store before contacting OpenCode. The message stands in the conversation at once, and the window [does not wait for the disk](saving.md) (#938). If the file cannot be read or written, or a recovery is unfinished, the words stay with you. A refused message returns to an empty field. Newer typing and its selection stay intact. If an earlier draft becomes readable while you type, a different subject or an earlier retry stays above the field.

**Not confirmed** means the message may have arrived. After every connection Workspace asks opencode where it is ([how](conversation.md#an-order)). What opencode has and lets lie is begun. What it does not have stands above the field as **Not sent**, and goes out only by your click. **Send again** uses that row's ID in the original chat, even if another row has the same words. Editing the words or clearing the subject makes a new message. Dismissing the row cannot stop work already under way.

For a [reply to a line](today.md#a-request-can-outlast-its-answer), Chat keeps a post that stands in the conversation until the line has its ID on disk. If the program stops between the saves, it finishes on the next start without sending again ([posted.blood](../../pkg/chat/posted.blood)). If the original line is gone, the reply stays in the chat and Workspace tells you.

A question is the yes for all the reading that its answer needs. When the wiki has nothing about it, the Lead reads the code and lets a helper ask git, and does not offer to do so ([tried](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/952-look-by-itself), #952).

What the branch of a line changes and nobody asked for goes back, and nobody is asked about it. Lead sees it by itself: it asks the window for `branches`, where the facts of the fixed rules stand (#908). So there is no file with these facts, and nothing is sent to the AI ([tried](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/182-goes-back), #182).

### Choosing a model

Click the model below the field. **Choosing…** stays there until OpenCode answers. You can send a message right away. Chat saves it, then waits for the answer to that choice. A refused choice, a pause, a limit, a lost connection or closing the window keeps the words for you. A confirmation that the message already arrived prevents a second send. [How the field works](../../pkg/chat/models.blood) · [Waiting messages](../../pkg/chat/posted.blood)

Without a model set for the chat or an available one for the Lead, Workspace asks for the most recent assistant message. A change of agent or an idle marker can come after it. [Which model answers](../../pkg/opencode/accounts.blood)

When connecting an account, a service can offer presets and allow a value of your own. Type in the field or click a preset to fill it. With a fixed list you can only pick from the list. [Account forms](../../pkg/chat/choose.blood)

### Sending pictures

**Preparing pictures** keeps the message above the field. **Cancel** takes it back. A second message waits for you to press Enter again. Editing the waiting message, closing the window or losing the connection cancels the send.

Workspace waits for a paste, then [reads the pictures](../../pkg/opencode/pictures.blood) in the message once. They can total up to 20 MiB. A missing ordinary link stays text. A failed paste, a folder, an unreadable file or a symbolic link in place of the picture stops the send. So does a file that holds none of the five kinds that opencode hands on (PNG, JPEG, GIF, WebP, BMP): the bytes say it, not the name.

**Pictures changed** means a retry would send different pictures, even though the words stayed the same. Check the chat first. Put back the original pictures and choose **Send again**, or choose **Edit as new** to put the words and subject in the field. Sending them starts a new request. The earlier one might already have arrived.

### While the AI works

The line above the field says what is happening, such as **Thinking**, **Reading**, **Writing**, a running command, helpers at work or **Waiting for you**. Elapsed time appears after five seconds. Ten seconds of silence turns it yellow. The moving dots pause for a question and disappear at rest (`pkg/chat/doing.blood`).

If the provider cannot be reached, the last answer says when OpenCode will try again and why. The dots stop. When the time scrolls out of sight, the line above the field shows it until you scroll back. A question still comes first.

Each helper report takes one line. **Failed** and **Left running** say how the helper reported. Click the arrow or press Enter or Space to read or close that report. A live question still has its own place above the field.

One line counts the steps and any failures. Open it to see the details. A short update can share the count when the whole update fits. It must be plain text marked `commentary` just before completed steps. Text with a question mark (`?`, `？` or `؟`), a line number or formatting stays separate. A request without a question mark can share the line, so every word must stay visible. An [unlabelled answer](https://github.com/hmdfrds/workspace-evidence/blob/567922302902b243d158eee4de0598274cccbabe/docs/design/trials/139-still-chat/phases.md) keeps its own space.

The lead's numbered paragraphs show the words of the original [line](today.md#3-the-words). The paragraph stays in the answer. A change card opens the files. It can show missing information, test results and whether later edits make those results stale. A list of changed pages shows three first. Click to see the rest.

### Pause, Go on and Stop

**Pause** is available while the Lead or a helper is working. A step already under way can finish. Helpers can report and ask you a question. The Lead makes no new model request and nobody in this chat can start another helper. You can type. **Go on** asks the Lead to read the reports and your last instructions. Your unsent words stay in the field.

**Stop** ends the helpers first and the Lead last. A correction you already sent while the Lead was writing can continue once. If you paused first, **Go on** is needed for that correction. A message queued in opencode for another turn stays there. **Check** reads the decision again. It can finish an interrupted Stop. It never sends a second Go on.

The chat keeps the words and the work already done. When you give something else, the next request leaves out the interrupted order and the steps that went with it. The same rule applies when opencode summarises the chat. **Reply** on the stopped line brings that order back if it is still in the conversation the model can see.

[The server control](../../pkg/opencode/policy.blood) runs in `.opencode/plugins/workspace-chat.js`. Workspace writes that file in full when it sets up the chat. Each server keeps its own decision for this folder and chat, even when the window closes. It remembers which message IDs were interrupted. Only [Reply](../../pkg/opencode/opencode.blood) carries the first message ID of the line. A new task can have the same number and title. A new connection or Check invalidates older clicks. Before showing that a message is still waiting after Stop, the window checks whether the new turn has already started. Each server numbers its replies so a late report from the middle of a Stop cannot undo its result. Replies from different servers need a fresh check. [Stop](../../pkg/opencode/stop.blood) checks both the running jobs and the active sessions. Each interrupt also checks the current decision and parent chain at the server. A missing or unconfirmed control leaves the chat open for reading.

The [two releases tested](https://github.com/hmdfrds/workspace-evidence/blob/d4607e80670a27926fad56f0e2cbe90354979366/docs/design/trials/123-stop/corrections.md) handle a separate next-turn queue differently. The checks coordinate the window and opencode. They cannot undo a tool's work or protect against another program changing the plugin.

### Coming back after three days

Yesterday’s interrupted work can go on. After more than 72 hours the [server control](../../pkg/opencode/policy.blood) stops the old turn before a model request. It uses the time of the last user or assistant message, or of the last order, whichever is later: the plugin writes down when each conversation was last given something. An order that had just begun when the computer went off lies in the inbox and is no message yet, so before [#1301](https://github.com/hmdfrds/workspace/issues/1301) it was taken for old work. It checks the Lead and each helper separately. A cancelled helper alone cannot wake the Lead to send a waiting correction. Another helper can still finish and report.

[Today](today.md#coming-back-after-three-days) shows **stopped**. Write a new instruction when you are ready. If a correction is still waiting, **Go on** releases it. A separate next-turn message stays in OpenCode’s queue. A [usage limit](#a-usage-limit) keeps its own deadline.

The plugin checks before the first step takes words from the inbox and at a model request, including compaction. The [window](../../pkg/opencode/control.blood) waits for that decision. If it cannot confirm the decision, use **Check**. A server already running without this control may have started work before Workspace connects. The control cannot cancel a command that has already run or prevent a script restored separately by the server.

### A usage limit

**Usage limit · 3 Jan 09:15** gives the local time of the next attempt. If the clock cannot give a local time the line says UTC. Keep writing in the field. A picture still being read goes back to the unsent messages. Nothing you type during the wait goes out by itself.

When opencode reports a timed usage limit on the Lead's first attempt, [the server](../../pkg/opencode/policy.blood) lets that step try once more. A new login can take effect in the meantime. **Go on** before the time keeps the original wait. **Pause** through that time prevents the retry. **Stop** cancels it. Questions from helpers still come through.

A restart keeps the deadline. The server checks the same order or helper report, agent and model and records the attempt before it goes out. If the server ends during that attempt, delivery is uncertain and the program waits for you. Another refusal, a missing or unusable delay, a spending cap or a sign-in problem stays visible.

### Reading an answer

A file read can interrupt a code example. Chat keeps numbers, links, pictures and footnotes inside it as text, even across messages. **Copy** adds no fence or line title. If the first message could continue an earlier example, it stays literal until the earlier page arrives (`pkg/talk/lines.blood`).

When an answer breaks a web address just before `#login`, chat keeps the address and its fragment together. Leave a blank line before a separate tag. **Copy** keeps the line break (`pkg/chat/said.blood`).

`pkg/chat/place.blood` keeps the message, part and letter being read. The place survives a change of width, a growing answer and loading earlier messages.

| Place | What moves |
|---|---|
| End | New words stay in view. |
| First | The message just sent or opened goes towards the top. A long answer grows below. |
| Reveal | When you open a report or steps at the end, the last words stay in view if they fit. A long list opens from its first row. |
| Here | Scrolling holds the words you chose in place. **To the end** returns to the newest words. **New below** says more has arrived. |

Only nearby messages need layout. Moving to the start asks for older ones. Following a line also asks for earlier messages until it finds its answer or reaches the limit of what OpenCode can supply.

### The scroll bar

A bar gets the height of the content, the visible height and the distance scrolled. The page keeps its own place as a letter, a row or a distance. The wheel, keys and handle use the same limits. The handle widens under the mouse. Dragging it leaves the keys in the field or page where they were.

`pkg/look/bar.blood` keeps precise movement in points. For the Windows wheel it takes what the toolkit says: 100 points for a notch of the usual three lines, as in Chromium, up to one visible height per event. Today estimates the days outside the view and chat estimates messages outside it. The bar can change size when more is measured.

Each area keeps the bar held by the mouse in `look.Hand`. Leaving a page releases the bar and any held selection. `app/navigation.blood` checks what the mouse holds before a jump. A hidden page cannot keep pulling the text when you return.

Settings and Secrets measure content that wraps as it is drawn (`pkg/look/roll.blood`). Tab can reach controls beyond the visible area. Arrows, Home, End, Page Up and Page Down scroll when the list has the keys. History and deleted pages know their row heights in advance (`pkg/history/sides.blood`).

## 3. Sessions in the menu

The list has the 100 unarchived top-level sessions of the server that changed last, and each other one that is at work (`State.beside`, `pkg/talk/rows.blood`; [whose it is](conversation.md#whose-it-is)). It excludes the Workspace chat. An active descendant counts as activity on its parent. A session without a title is **New session**.

| Label | Meaning |
|---|---|
| **asks** followed by the question | The session needs an answer. These rows stand above dated tasks. A request for permission gets time to clear on the next check. |
| **answered** | A session ended normally and has yet to be seen. |
| **no answer** | It failed or was interrupted and has yet to be seen. |
| with the AI | The session or a helper is working. It goes with the quieter rows. |
| nothing | Its last turn was cut, for example by a restart. How an earlier turn ended is no news then. |

An end counts as seen when OpenCode's viewing time reaches its idle time. Ends that predate the Workspace chat are left out. A click on × marks that end seen. A new end can appear again. Losing the connection removes session rows. When the server cannot report what its sessions ask, Workspace says so. The program keeps no second history of these sessions (`pkg/sent/sessions.blood`).

## 4. Keys and clicks

| Key in Agents | What happens |
|---|---|
| Ctrl+grave accent | Go to Agents and back to the previous place |
| Ctrl+Shift+F | Open [Search](search.md) above the terminal |
| Ctrl+Shift+B | Fold or restore the menu |
| Ctrl+V | Paste text. With no text OpenCode can look for a picture. |
| Ctrl+C, Ctrl+N, Ctrl+Shift+N, Ctrl+F, Alt with a letter and other terminal keys | Pass through to OpenCode |
| All three mouse buttons and the wheel | Pass through to OpenCode |

Ctrl+Alt+B hides or restores chat beside Changes. Ctrl+Shift+N outside Agents [adds a line to Today](today.md#a-line-from-here).

## 5. Questions

Click **asks you** on a [line](today.md#3-the-words) to open the question of that line. The order tells Workspace which direct helper owns the line. A helper further down may have asked. Its own session and question IDs select the answer. An earlier poll cannot bring an answered question back while OpenCode catches up.

The Workspace conversation and its helpers can ask for permission or for words. `pkg/opencode/opencode.blood` answers non-required permissions once. A required permission or a failed reply stays for you. OpenCode handles forms that need words. For separate sessions Workspace reads the questions and opens OpenCode to answer them.

Another version of OpenCode can give answers of another shape. Such an answer is never read as an empty list, for a helper would wait and the window would show nobody waiting (#920). [Which rule holds](../../pkg/opencode/read.blood) depends on what the list is for:

- **Questions, forms and sessions:** each row counts. One that cannot be read is enough for Chat to say "opencode 3.0.0 does not say what its sessions ask". What could be read stays, and the chat goes on.
- **Messages, models and services:** a row of an unknown kind is left out. An answer without a list shows "opencode gave an answer that this program does not understand".
- **Who is at work:** nothing else can be known without it, so Chat shows that sentence and tries again.

## 6. Opening a session

The chat ID lives in `chat.json`. A worker reads it, and until it answers the chat says "Connecting to opencode"; the button **Connect opencode** comes only when there is no chat ([saving.md](saving.md)). If another program holds that file at the start, Workspace reads it again every 20 seconds and connects when it can. A damaged one is left alone, and the chat says what to do (#838). A change of store can keep the same ID. [Numbered lines](today.md) stay with their original conversation. The menu shows where to find them. Dismissal and Undo work here. Reply works only in the original chat. `pkg/opencode/opencode.blood` connects to the configured server and asks for this conversation. It reads recent messages and outstanding submissions, then follows events. A connection failure is shown in the window.

**The chat can be read before it takes words.** The messages come as soon as opencode answers. Words can go out only when it has loaded our part of it, `.opencode/plugins/workspace-chat.js`, and until then "opencode is still loading" stands under the chat and your words stay in the field. How long that takes is a matter of the computer and of the other plugins that somebody has, so it has no time limit. opencode lists the plugins that lie on the disk (`GET /api/plugin`) only when all of them are there or have failed, and tells it at that moment (`plugin.updated`).

Our part says too that it is there, each time opencode has set it up (`rpc.workspaceChat.loaded`, `pkg/opencode/policy.blood`). That is needed because opencode tells of a loading only when its list of plugins reads differently (`core/src/state.ts:142`, v2.6.4 and v2.7.0), and it reads the same when a new Workspace has written our file anew. The window would keep the ticket of the part that is gone, and the first Stop would be refused.

After either notice our part is asked who it is now (`greets_again`, `pkg/opencode/control.blood`). Is it not the one that the window knows, the whole chat is asked for once more, and is open. That is one rule for every way in: a slow first loading, a folder that opencode let go after an hour at rest, our file written anew, and a folder that opencode had open before Workspace put the file there.

Our part names itself in its notice too, which spares the question when the window knows it. But the name alone proves nothing: on a busy computer the notice of a part that was replaced since came behind the greeting by the new one (11 of 84 runs on GitHub, #1307), and the same part was greeted twice ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1307-greetings)).

The messages are told after one question to our part. What it cannot say at once follows by itself. Only that first question takes a new ticket. The later ones just look, so a Check that somebody presses in the meantime keeps a ticket that is good.

| What opencode says of our part | What stands under the chat | Buttons |
|---|---|---|
| it lists nothing yet | opencode is still loading | Check |
| it lists others, not ours | opencode is still loading, for up to six seconds: a file that was just written is taken up in that time. Then Chat controls unavailable | Check |
| ours failed | Chat controls unavailable. opencode says: and its reason | Check |
| ours is there and still checks an interrupted order | opencode is still loading, for up to six seconds, then Chat controls unavailable | Check |

Check asks the same questions again. It is there while opencode loads, because a loading that breaks as a whole is only written into the log of opencode (`supervisor.ts`, v2.6.4) and told to nobody. Until #1255 all of this waited for six seconds, and on a busy computer the chat then took no words until somebody pressed Check.

`app/terminal.blood` owns a single terminal. It starts OpenCode against that server, in the first project folder or the workspace folder if none is set. `pkg/opencode/screen.blood` supplies the platform, server, `--yolo` and any requested session. Windows and WSL use their own programs.

Moving to another page takes focus away from the terminal. Returning can reuse the screen and its tabs. Opening a different session or reconnecting to a different server can replace the screen. After a reconnection it opens the session that was looked at last. When the terminal ends, **Open again** starts another. A failure can leave its last words in view.

**Light and dark.** OpenCode asks the terminal whether its background is light, and the console of Windows always answers "black". So in a light window Workspace starts it with the setting for light (`OPENCODE_CLI_CONFIG_CONTENT`, for this one start). No file of OpenCode is written, and a colour that you chose in OpenCode yourself wins. A theme that changes from light to dark, or back, reaches OpenCode when it starts the next time (#228).

## 7. What the AI is told

`app/assistant.blood` supplies the lead's rules. The [workspace tool](architecture.md#the-tool-of-the-leading-ai) asks the open window what it knows and can show a place on request. The window decides when a jump would disturb somebody writing. A helper gets the task and its constraints from the lead. A reply, a permission and a helper's report each belong to the conversation that produced them.

[Decisions and trials](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/agents/design.md) · [Scroll comparisons](https://github.com/hmdfrds/workspace-evidence/blob/5a75dcef924a61bd19d84cc2d3470fc4469248e2/docs/design/rounds/agents/design.md#the-scroll-bar-507)
