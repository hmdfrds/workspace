# Custom pages

An agent writes a small tool, and whoever works here uses it: you, Lead, another agent. Agreed on 1 January 2027 (#970), built step by step. How it was found, with everything that was tried and left out:
[the rounds](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/design.md). This page says what is built, and changes with the code.

**In one sentence:** everything that a page does is a call with a name, so whatever you can do on it, an agent can do too.

**Built so far: questions** (#1057), **acts** (#1076), **data that stays** (#1089), **what a page asks of Workspace and of other pages** (#1182), **programs that stay up** (#1195), **the page in the window** (#1153) **and its entry in the menu** (#1352). An agent calls a page through `ws pages`, and a person opens it in the menu.

## A page

```ts
// Custom/branches/actions.ts
import { rows } from './rows'
export default {
  about: 'Which branches can go',
  icon: 'branch',
  asks: {
    merged: {
      about: 'Branches that are in the main line already',
      takes: { project: 'text', most: 'number?' },
      async run({ project, most }, ws) {
        const r = await ws.run(['git', 'branch', '--merged', 'main'], { in: project })
        if (r.code !== 0) throw new Error(r.errors)
        return rows(r.text).slice(0, most ?? 20).join('\n')
      },
    },
  },
  acts: {
    delete: {
      about: 'Deletes a branch that is in the main line',
      takes: { project: 'text', name: 'text' },
      async run({ project, name }, ws) {
        const r = await ws.run(['git', 'branch', '-d', name], { in: project })
        if (r.code !== 0) throw new Error(r.errors)
        return `Deleted ${name}`
      },
    },
  },
}
```

- **Ordinary TypeScript.** All of Node is there. What opencode brings runs it, so nothing has to be installed. `ws.run` starts a program ([how](#how-a-page-starts-a-program)), `ws.folder(PROJECT)` says where a project lies, `ws.projects` names them, `ws.here` is the folder of the page. `ws.read` and `ws.change` are [what it remembers](#what-a-page-remembers), `ws.ask` and `ws.do` [what it wants of Workspace](#what-a-page-asks-of-workspace).
- **An ask only looks, and an act changes something.** Both are written the same way. The page says which is which, and whoever wrote it answers for that too.
- **Nobody is asked for permission** (Firda, 31 December 2026). A page may do whatever you may do. Whoever wrote it tries it and answers for it.
- **How one is written stands in the answer to `ws pages`**, where somebody looks who wants one. So no AI reads it in every conversation.

| You say | It does |
|---|---|
| `ws pages` | every page, how to ask it, and how to write one |
| `ws pages about branches` | the same for one, and who did what with it last |
| `ws pages ask branches merged project=shop` | the answer |
| `ws pages do branches 4 delete project=shop name=old` | does it, when the page is still version 4 |
| `ws pages use branches "list what can go"` | puts it to use as its files are now |
| `ws pages run 482113` | the answer of a run that took longer |
| `ws pages stop 482113` | ends it |
| `ws pages menu branches no` | takes its entry out of the menu, and `yes` brings it back |

Lead has the same eight in its tool, with the values as names and values. All of it comes from one table ([commands.blood](../../app/commands.blood)).

**Whoever wrote a page checks it once more before it is put to use**, and the guide says so. A program that does it for them was tried with 413 faults planted in 46 pages, and is not built ([#1152](https://github.com/hmdfrds/workspace/issues/1152),
[the trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1152-press-trial), 2 January 2027):

| Tried | The bar | What came out |
|---|---|---|
| The program presses every act of the old and the new version, and shows what came out differently | 1 fault in 10 more than what the agent tries by itself | The same page with and without a fault: 290 of 413 against 215. In use, with a wished change beside the fault: 43 of 207 against 96, for most faults sit in what the change has added, and no old version has that |
| The agent names its tries, and gets a table of what they gave in both versions | 10 more of 40 faults repaired than by checking once more | 36 against 34. Only 6 were left to gain |
| The program presses, and only for a rule that was lost with the change, such as "never delete a branch that is not merged". There it shows more than the agent's tries, 13 of 26 against 7 | 3 of the 26 that it shows and an agent that checks once more does not repair | 0. Checking once more repaired 25 of 26. 17 more faults in old lines, such as a wrong number, were not asked. The program shows 11 of them |

The numbers in use were measured when the first ones were known already, and the last row after the review of this answer. Not shown: the faults were planted, one at a time. The agent was asked afresh, with the world of the page beside it. Neither the line in the guide was tried, nor an agent that has just written the page.

## What runs is what was put to use

```mermaid
stateDiagram-v2
    [*] --> Written: an agent writes the files
    Written --> Sealed: ws pages use
    Sealed --> InUse: the disk has it
    Sealed --> Written: it does not load, offers nothing, or a password stands in it, and it says why
    InUse --> Sealed: ws pages use, again
```

`use` puts `actions.ts` and everything that it imports into one piece, loads it once and asks what it offers. All of that is **one file**, `used.json`, which is there whole or not at all. So a file that is half
written changes nothing, a version never has the code of one and the questions of another, and the version before stays in use when something is wrong.

What `actions.ts` imports from the internet is refused: it would be another thing tomorrow, and it would run on this computer with all rights.

**A page with a password in its code is not put to use** (#1171), for everybody and every copy of the day can read `used.json`. Each file is asked as the agent wrote
it, line by line, with its comments and with code that nobody uses. An "or" with a space behind it is no password.

| Rule | Why |
|---|---|
| A value counts when both of its signs are there | `\|\|` is an ordinary sign in the texts of code: SQL joins with it, `split` separates with it. 163 texts in 16 packages from npm have it. The rule for words of a person took 105 of them for a password, and this one none ([measured](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/970-custom-pages/texts-in-code), 1 January 2027). `a\|\|b\|\|c` is no value either, for letters stand right behind its end. Two signs in one line with words between them look like a password of several words, so `id \|\|x from t where c\|\| y` is refused, and the answer says to write a space behind each |
| It is refused, and not put into Secrets by itself | Nobody knows what a text in code belongs to, so nobody could find it there by its name. The [name that it has in Secrets](secrets.md) may stand there |
| A page that is put to use again unchanged is asked too. It keeps its number, and the reason that is given now takes the place of the old one | What counts as a password can be another rule than on the day when it was put to use. And a password in the old reason could else never be taken out |
| No text is taken out of the code first | Until #1153 a walk of our own found the texts in what the engine had made. Each way of writing code that it read wrongly was a way past it |
| Each file is asked twice: as it is written, and as somebody reads it who sees only its texts | The rule knows one text by itself. A `\|\|` right behind a letter or behind a closing quote is an "or" there, and in code a sign of the code can stand in that place: the `t` of `\t`, the quote that begins the text, the `}` of `${name}`. So in the second reading an escape is a space, such a sign has a space between itself and the `\|\|` (not where that ends a password), a quote has one before an option such as `-p`, and `${` ends the line. Of 1,107 files by AIs 6 are refused, three of them tests of this rule, and 7 of 2,688 in three public projects ([measured](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-page-html)) |
| What the engine made of the files is not asked, and no file that is called `….min.js` or `….min.mjs` | It is the same once more, with the code of strangers in it, and made small that is full of `a\|\|b`: of 293 such files 53 would be refused. Whoever published one has no password of ours in it. One that the agent made small itself is not asked either: given up, for the file that it was made from belongs beside the page |
| A package in `node_modules` and what comes from the web are not asked, and they are not among the files of the version either | Somebody else has published them, so it is no password of ours, and they can be had again. A library that is copied beside the page under another name than `….min.js` or `….min.mjs` is asked like a file of the agent: better is its address, or `node_modules` |

## What a person sees

`page.html` beside `actions.ts` is what a person sees: plain HTML, CSS and JavaScript or TypeScript, with any number of files and nothing of our own to learn (#1153). "Pages" in the menu shows it ([below](#the-page-in-the-window)). `use` takes it together with `actions.ts`, so what
is seen and what answers it are always of one version. A page with a `page.html` may offer nothing else.

The browser part runs only code that lies in a file of the page, so that words which somebody else wrote, such as the title of an issue, can never become code on it
([J9](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/round-1.md)). Nobody has to write a page that way. `use` does it, and changes nothing but addresses ([view.blood](../../pkg/script/view.blood)):

| In `page.html` | In the version |
|---|---|
| `<script>…</script>` | a file of its own, `page.html?1.js`, with the lines that it had, so a fault says `page.html:12`. No file of the folder can have such a name |
| a module of the folder | stays a file of its own under its own name. In it the addresses of what it imports are the ones that the browser asks for, and TypeScript has lost its types. Its map names the lines |
| `import data from "./data.json"` | `data.json?import`, a module. The file itself is still there for `fetch` |
| `<script src="https://…">`, or an import from there | fetched and kept as `page.html?….js`: what was tried is what runs tomorrow, also without the internet. Its `integrity` is checked now |
| `<script type="importmap">` | worked in, and gone |
| `<link rel="stylesheet" href="look.css">` | kept. One from the web stays where it is |
| `onclick="…"`, `href="javascript:…"`, an import or TypeScript in a script without `type="module"`, `<base>`, a `content-security-policy`, `scopes` in an import map | refused, each with its line. The browser would say nothing until somebody presses it, or do something else than here |
| a file that is not there or not in the folder, a part of Node, a name that nobody exports, a fault in the code | refused, and the answer names the file, and the line where the engine tells one |
| a text in a script that says the same as one of its imports, such as `'import "./more.ts"'` | gets the new address too. The engine lists what is imported and not where it stands |
| everything else | as it was written, sign by sign |

**The page runs as the browser would have run its files.** Two other ways were built first, and a review found both wrong (#1300):

| Tried | What was wrong |
|---|---|
| A script with an import or TypeScript in it is made a module | A second script no longer saw what the first had named, and it ran later than before. Now the page is told to write `type="module"`, which is what the browser would want |
| `Bun.build` puts all modules together, with what two of them share in a file of its own | The shared files ran before their turn. A library that is written for everywhere found the `module.exports` of the bundler around it, and no longer set its name for the page |
| **Each module stays a file** | As [Vite](https://vite.dev/guide/why) serves a page while somebody works on it. 18 pages did the same in Microsoft Edge as folder and as version, with React, three.js, d3, Chart.js, Lit and Preact among them ([the kit](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-page-html)) |

One thing is another one, for that is the aim: a script that stood in the page has an address (`document.currentScript.src`).

**Code from the internet may come in here and not in `actions.ts`, for the two run at different places.** In `page.html` it runs in the browser part, where it can do what the page itself can, and no more. On this computer it is only read:
the engine lists what it imports, and nothing builds or runs it.

| A stranger's script could | Why it cannot |
|---|---|
| name a file of this computer (`file:`), and `fetch` of the engine would read it into the page | Code from the web can only bring code from the web, unless the import map of the page leads it to a file of the page. Its own address for such a file is refused |
| import JSON from a service that only this computer reaches | As in a browser: another place has to allow it, with [`access-control-allow-origin`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS). A little stricter than there: an address that hands on to another place needs that place's yes for a plain script too |

It is fetched under the name of the browser. esm.sh looks who asks and gave the engine a build for Node, which cannot run in a page (2 January 2027).

**A macro of Bun is refused, in `actions.ts` too** (`with { type: 'macro' }`). It runs while the code is put together, and the engine does not tell of its file. So nobody would ask that file for a password, and an old version could not come back.

`HTMLRewriter` of the engine reads the HTML as a browser does, and its own reader of code says what is imported. After a change of an address it is asked again, so an import that is written in a strange way is refused and not missed. Tried on
[249 public pages](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-page-html) of one collection: 215 went through as they are. 33 were refused for an `onclick` of their own and went through without it, and one for
its own `content-security-policy`. Half of them took under 25 ms, the slowest 1.7 s. Those pages were not opened in a browser: clones of other projects are only read here.

## The page in the window

"Pages" in the menu has the list, and a press opens one. The page is drawn by the browser part of Windows ([browser.md](browser.md)), in a hole of our own picture, and around it everything is as it was.

```mermaid
stateDiagram-v2
  [*] --> Reading: open
  Reading --> Opening: its version is there
  Reading --> Bare: nobody has put it to use, or it has no page.html
  Opening --> Shown: it has drawn, or is ready while the window is small
  Opening --> Failed: nothing for 30 s, or no browser part
  Shown --> Failed: its process is gone, it said too much, or it took more than 1 GB
  Failed --> Reading: open again
  Shown --> [*]: somebody goes elsewhere
```

**A page on the screen holds nothing that somebody would miss.** So there is one cure for everything: close it and open it again. What was typed is kept by the window, and what was done by the book.

| What | How | Why |
|---|---|---|
| Its address | `http://NAME.localhost/`, and every file of it comes out of the version in the memory of the window, or from the folder when it is a picture, a film or data | Nothing listens on the network. `http`, because a page from `https` may load nothing from an older server in the house |
| A script that lies in the folder and is in no version | has no address, and the answer says what to do | It would run, and nobody has put it to use |
| It lives as long as it is seen | Whoever goes to another place closes it. Coming back takes about half a second | One that lived on would go on working unseen |
| What was typed | The window has it by the name or id of the field, and gives it back when the page opens again. A word goes when the act that took it along has worked. Fields for passwords are never kept | Somebody looks something up in the wiki in the middle of a sentence. The words are not on the disk yet: they end with the program |
| `ws.live(draw)` | draws at the start, and again when an act of the page or one of its servers has ended, whoever began it. Never while somebody presses or is in the middle of an open word | One line does what each page would do in its own way, and mostly wrongly |
| Whose hand it was | A call in the task of a real press is by "You", any other one "by itself", and the list of acts says which | 20 of 20 cases in [the trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-window) |
| The line above the page | What goes on, with a button that stops it, and what did not work, until it works or somebody has read it. An act that was not done is told also when its page is closed by then: there when it opens again, in the list, and as "Pages (1)" in the menu | A page that forgets to show an error would say nothing. Nobody has to build this |
| A link | to a place of Workspace opens there, one to the web opens in the browser of Windows, both only after a press | No page sends anybody anywhere by itself |
| The keys | The page has them exactly while its place in our picture has them. The keys that work everywhere stay with the window (`OURS` in [page_view.blood](../../app/page_view.blood)): a test walks all places and compares, so a new one is not forgotten | One truth. Whatever gives the keys back after Search gives them back to the page too, and knows nothing of it |
| Memory | The process of the page is ended when it takes more than 1 GB, as a script is | One script had 20 GB within a minute. A strange page in a frame has a process of its own, and nobody looks at that one |
| Its look | Elements that the page gives no look of its own have the colours and letters of the window. Each rule of the page is stronger | A page of ten lines looks as if it belonged here |

What an AI shows is a second window without a place for a page, so there is none in it.

## Its entry in the menu

Each page that is in use and has a `page.html` has an entry of its own, with its icon, below the places (#1352). One press opens it, and "Pages" always leads to the list.

| | Why |
|---|---|
| Nobody has to ask for the entry. Kept is only that somebody took it out: `Custom/NAME/menu-entry.json`, `{"shown":false}`. Missing or damaged means shown | Who builds a page wants to use it. The file stays over new versions and goes with its folder. One list of all pages would have left out those that are in use already, and two windows would write into one file |
| By name, eight at most, and as many as the window has room for. All of them are in "Pages" | What waits for you and Settings keep their places. With an order of their own somebody would have to keep it |
| "In the menu" in the list and `ws pages menu NAME no` do the same thing: one job of the worker of the files. It is no act of the page, and the book knows nothing of it | Nothing is started for it, and nothing that runs depends on it. When the disk refuses it, whoever wanted it is told |
| `icon: 'chart'` stands beside `about`, one of 51 plain words ([icons.blood](../../pkg/pages/icons.blood)). Without one it is a small window | They are signs of the toolkit that the icon fonts of Windows 10 and 11 both have, and four of our own, so they have the style and the colours of the window |
| Only `use` asks whether the word is there, and its no lists them all | A version is checked at each read. A word that goes from the list one day would make the old ones unreadable. They get the small window |
| The list is asked for after each change in the folder of the workspace, and a version is read again only when the time or the size of its file is another one (`files.Stamp`) | The menu is there in every place, and a version holds all its code. Thirty pages with a library each, 26 MB together, took 0.2 to 0.9 s of one core once after the start, in a worker that nobody waits for, and then at most 37 ms for each second in which a file changed ([four times](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1352-pages-in-the-menu/README.md) on a machine of GitHub with 4 cores, against a workspace without pages) |
| When the folder `Custom` cannot be read the entries stay as they were | A disk that does not answer for a moment takes no page away |

VS Code shares the work the same way: who makes an extension gives its view ["an identifier, title, and an icon"](https://code.visualstudio.com/api/references/contribution-points), and who uses it can ["show or hide views by right-clicking the Activity Bar"](https://code.visualstudio.com/docs/getstarted/userinterface) (read on 3 January 2027).

Left out: an order of one's own, a number at each page ("Pages (1)" has it), and a picture of one's own as icon. That an AI took an entry out is not in the history of the workspace, like all that happens with a page so far ([not yet](#not-yet)).

## The way of a question

```mermaid
sequenceDiagram
    participant A as Agent
    participant W as Window
    participant B as Book (pkg/pages)
    participant P as Process (pkg/script)
    A->>W: ws pages ask branches merged
    W->>B: Asked
    B->>P: Begin, unless one is free
    P->>B: ready
    B->>P: the question
    alt within 20 seconds
        P->>B: the answer
        B->>A: Read
    else it takes longer
        B->>A: Running, with its number
        A->>B: ws pages run NUMBER
        B->>A: Read
    end
```

**The book decides and touches nothing.** It hears what happened and says what is to be done; it has no right to the disk, the clock or a process. So a test goes through 3,000 small worlds in which processes hang, die and talk nonsense and the
disk refuses, and holds after each step that every caller hears one answer, from the right script, that nobody waits while there is room, no limit is passed and everything ends ([orders_tests.blood](../../pkg/pages/orders_tests.blood)).

| Rule | Why |
|---|---|
| Each question has a process for itself while it is answered | A script that hangs holds up nobody else, and `stop` ends just that one with all that it has started |
| Four at once for a page, twelve for all. What another page has called does not count ([below](#what-a-page-asks-of-another-page)) | One process takes about 60 MB |
| A script gets 1 GB of memory. A program that it starts may take more | One that grew without an end had 20 GB within a minute, and a script takes 1 GB in 0.3 s. So a thread looks 40 times a second and ends it, and the caller hears that it was the memory. It is a guard against a fault in a loop and no wall: one that asks for 6 GB in one piece had 5.7 GB for a moment. The process of the script says itself which one it is, for the program on the PATH can be a small one of Scoop or Chocolatey that only starts the engine. Then it waits for one sign, so nothing of a page runs before somebody looks. A job object of Windows holds the started programs too, for node and Bun put all that they start into one of their own: [measured](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/970-custom-pages/memory-limit) |
| In the process of a question git goes by [the settings of the program's own questions](../../pkg/vcs/settings.blood), from its start, and writes the rest as git does by itself. What a person has decided about the work stays theirs: which files and submodules are ignored, whose name is which, which commits `blame` passes over, and which branches `log` does not name. `diff.external` and `textconv` no setting can switch off, so the guide names the two words for it. And it says to ask `git status --porcelain` for the files that are changed: as nothing is written down, `git diff --name-only` names a file too that only has another time (#571). What an act does with git is done as the person has set it | `git diff` writes `.git/index` when a file only has another time, also with `GIT_OPTIONAL_LOCKS=0`, and a question leaves nothing behind. With `grep.lineNumber` of the person an answer would be read wrongly. It has to be there from the start: Bun 1.4.4 does not hand on to `Bun.spawn` what is put into the environment later (measured 1 January 2027). A git in a Linux that a page asks through `wsl` does not hear of it (#1151) |
| A further process starts only after 60 ms | Most answers are there by then, and the next question takes the free process |
| A free process stays for 30 seconds, or until its place is needed | The next question needs no start, and after a new version those with the old one hold up nobody |
| A process belongs to a script, not to a number | Numbers begin anew when somebody deletes `used.json`, and then version 1 would be answered by the version 1 of before |
| After a fault that nobody caught a process is not used again | Something of an earlier question still went on there, and nobody knows what else does. [Node says the same](https://nodejs.org/api/process.html#warning-using-uncaughtexception-correctly) |
| Two at most wait at the door for pages | The door has four places. With all of them taken nobody could say `stop`: [measured](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/970-custom-pages/full-door/README.md). With a third one the oldest hears its number at once |
| After 20 seconds a caller hears the number | Whoever asks through the door gives up after 30 |
| What nobody waited for in 5 minutes is ended | An AI that went on does not come back. An act that has begun goes on, and so does one that was pressed on a page ([below](#what-a-page-on-the-screen-asks)) |
| An answer is kept for 10 minutes | It can be fetched again, and more than once |
| Nothing is flushed in the loop that runs the calls | A flush can take four seconds ([saving.md](saving.md)), and every other question would wait for it |
| A long question goes in pieces of 16 KB, the next one when the last was read | Blood has no time limit for writing to a process, and a full pipe would hold up everybody |

What a page prints with `console.log` is no answer. It is told beside the fault when a question fails, for whoever looks for the mistake. When the fault came from another page, what that one printed stands there too, each line with its name before it, as [`docker compose logs`](https://docs.docker.com/reference/cli/docker/compose/logs/) writes them. It is a part of the fault, `e.printed`, as `stderr` is with a [program that fails in Node](https://nodejs.org/api/child_process.html#child_processexecfilefile-args-options-callback): so of several that fail it is told of the one that ended the run, and of none that the page has taken care of. One that is thrown anew with the old one as its `cause` keeps it, and one without loses it. When the page that asked is stopped or dies first, there is no such fault, and nothing of the other page is told. A fault names the line of the agent's own file: `no luck (actions.ts:6)`.
When there is no room for everything, the fault stays and the print is cut.

A question can leave something behind: it answers, and a timer of it fails while the next question runs in the same process. That next one is not to blame and gets its answer. For a promise the engine of
opencode 2.6.4 (Bun 1.4.4) cannot say whose it was, and then the question that runs is told the fault, with its line.

Git is started so that it takes no lock only to look, and asks for no password in a window that nobody expects.

## An act

```mermaid
stateDiagram-v2
    [*] --> Waits: ws pages do branches 4 delete
    Waits --> Begins: a process is free
    Begins --> Works: the list has the first line
    Begins --> NothingDone: the disk refuses the line
    Works --> Done: it says so
    Works --> Failed: it throws
    Works --> Unknown: stopped, died, Workspace closed, no power
```

**First the list, then the deed.** Before an act begins, a line in `Custom/NAME/acts.jsonl` says who wants what, and when it has ended a second one says how. A line without its second one means: nobody
knows how far it came. That is what the caller hears too, with a status of its own (`Unknown`, `ws.exe` ends with 3), and **nothing is done a second time by itself**. Only whoever looks at the thing itself can say what is there.
[Stripe](https://docs.stripe.com/error-low-level) treats a payment whose end is unknown the same way.

```
What was done with it last:
2027-01-01 10:14  branches 4 delete project=shop name=pay, by Lead: it runs, as run 482115.
2027-01-01 10:12  branches 4 delete project=shop name=old, by claude-code: done. Deleted old
```

| Rule | Why |
|---|---|
| An act names the version in which it was read | Somebody can put another one to use meanwhile, in which `delete` does something else. Then nothing is done, and the answer says what it does now |
| No time limit breaks off an act that has begun. Only `ws pages stop` does, for it or for the act that has called it, a fault of its own that it does not catch, and the end of Workspace | Half a deed is worse than one that takes long. `ws pages about` shows it with its number as long as it runs |
| Whoever stops it hears that nobody knows how far it came | They have most likely stopped to wait for it, and would hear it nowhere else |
| Each act has a new process, which ends with its answer | What an act has left behind can fail later, and the engine cannot say whose fault it was: it would break off the next one. So an act has to `await` everything |
| One that still waits for its turn when nobody waits for it any more does not begin. What was pressed on a page does ([below](#what-a-page-on-the-screen-asks)) | After five minutes nobody expects it |
| One that still waits for its turn when another version is put to use does not begin either, whoever asked | It was asked for in the version before, and the new one may be there because of a fault in just this act. One that names the new version already does begin. What has begun goes on with the script that it began with. A `used.json` that somebody changes by hand meanwhile is not noticed |
| The same act of a page is done by one at a time, in the order of the calls. What another page has called goes first (below) | Two presses on "start the server" would start two. Other acts and all questions go on beside it. Whoever waits hears behind which run, and can stop that one. The values make no difference: two that delete different branches of one project would still meet at the same lock of git. So an act that goes on for ever keeps the next one out, and that one is ended after five minutes as above, or waits until somebody stops the first when it was pressed on a page. What has to keep running has [a way of its own](#a-program-that-stays-up) |
| Acts have places of their own: four for a page, eight for all. What another page has called takes none (below) | One may take an hour. At least four places stay for questions. Whoever waits hears behind which runs |
| One that throws is told as "could not do all of it" | It may have done a part before |
| The list does not wait for the disk to flush | A flush takes up to seconds on a busy disk ([saving.md](saving.md)), a line without one [0.3 ms](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/970-custom-pages/began/README.md). It survives that the program is killed. A loss of the power can take the last seconds of the list along |
| When only the second line cannot be written, the caller hears the answer and that. A page that has called it gets the answer alone | The deed is done, and the list tells that nobody knows how it ended |
| Values and answers are short in the list, and [hidden values](secrets.md) (`\|\|…\|\|`) are not in it | It is for finding out what happened, and everybody can read the file |
| A list that cannot be read is told as that, and a broken line spoils only itself | Whoever looks whether something was done must not think that nothing was |
| At 1 MB the list moves to `acts.old.jsonl`, and the one that was there goes | That is more than a thousand acts |

**Who it was** says the caller: `ws.exe` tells `Lead` for Lead's tool, the name in `AI_AGENT` for an AI in a terminal (Claude Code and opencode set it), and else "a terminal". It is for the reader and gives no right to anything, for everybody may do
everything here.

## What a page remembers

```ts
asks: { all: { about: 'The notes', run: async (_, ws) => (await ws.read()).notes ?? [] } },
acts: { add: { about: 'Adds a note', takes: { text: 'text' },
  run: ({ text }, ws) => ws.change(d => { (d.notes ??= []).push(text); return `${d.notes.length} notes` }) } },
```

It lies in `Custom/NAME/data.json`, as text that a person can read. **The fingerprint decides**: a change is saved only over what it was made from, else it is done again with the newest. So nothing is lost,
whoever wrote meanwhile. The turns only spare work, for of two that calculate at once one would do it for nothing:

```mermaid
sequenceDiagram
    participant A as Act 1
    participant B as Act 2
    participant K as Book (pkg/pages)
    participant D as data.json
    A->>K: I want to change it
    B->>K: me too
    K->>A: your turn
    D->>A: it reads the newest
    A->>K: this is what I made of it, and the fingerprint of what I read
    K->>D: saved and flushed, if it is still that file
    K->>A: saved
    K->>B: your turn
```

| Rule | Why |
|---|---|
| One after the other, in the order in which they came | The saves of a page wait for the disk one after the other anyway. To calculate at once would win nothing |
| Whoever has the turn for a second while another act waits gives it up. What it sends later is taken all the same when nobody has changed the data meanwhile | An act that hangs costs the others one second, once. One that is only slow is not sent away for it: two slow ones would send each other away for ever |
| Whoever was beaten by a faster one gets twice the time at the next turn | So a slow change comes to its end also while others change the data without a pause, and holds them up for about twice as long as it needs |
| When somebody has changed the file meanwhile, nothing is written over and the function runs again. When that was no act, five times at most | So it has to do nothing but change the data. [Firestore](https://firebase.google.com/docs/firestore/manage-data/transactions) says the same of its own: it "might run more than once" |
| `ws.change` is back when the disk has it | Then "done" is true after a loss of the power too, as [PostgreSQL](https://www.postgresql.org/docs/current/runtime-config-wal.html) does it unless somebody tells it not to. The worker of the files does it, so no question waits for it |
| Only acts change it | A question that changes something would stand in no list |
| The function cannot be `async`, and has to change the object that it gets. It gives back text, a number, yes or no, nothing, or something out of that object | What it does after its first `await` would be lost, and so would a list or an object that it has made and only gives back. Whether that was meant to be saved nobody can know, so it is a fault whatever the data is |
| A `Set`, a `Map`, a `Buffer`, `NaN`, a function, a date that is none, a promise that nobody awaited, or an object of a class of your own is a fault | JSON makes `{}` or `null` of them, or another thing, without a word. A `Date` becomes its text |
| An act ends when none of its changes is open, also when it does not await them, or has failed | Else the answer would say "done", and the change would be gone with the process |
| One that is stopped or dies while it saves is over when the disk has said something | Whoever hears that it is over looks what is there. Before that they would see the old, do it again, and have it twice |
| When nobody can see whether the disk has it, the act says that | "Not saved" would make somebody do it twice |
| Data that is no JSON object in UTF-8 is never written over. Questions and acts say so, and name `data.before.json`, which is how it was before the last change | Nothing is put back by itself: that would lose a change without a word. Where the disk knows no second names for a file (exFAT is one), there is no such file |
| Between the last look at the file and the new name lie some ms. Who replaces the file by hand just then is written over | No system replaces a file only if it is still the same. Whoever writes *into* the file then finds it in `data.before.json` |
| A password between `\|\|` is held back, in any text or name of the data, and nothing is saved. The [name that it has in Secrets](secrets.md) is kept | Everybody and every copy of the day can read the file. The rule is that of Tasks for words from outside, so a value counts in code too, and outside of code also when nobody has closed it. That can be one too many, such as `x \|\|y` in a command: the no shows the words before it, and a space behind the sign says that it is none. What a script writes itself, into a database or another file, nobody sees: there the guide says it, and the agent answers for it |
| It is refused, and not put into Secrets by itself as on a page that somebody writes ([the study](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/study/13-gap.md), 9) | Of a value in the data of a script nobody knows what it belongs to, so nobody could find it there by its name. And as no change lets one in, the search for old passwords does not read it (the study, 8) |
| 4 MB at most | It is written whole each time. What is more has a better place, below |

The script reads the file itself, so the data goes through the pipe once. The file is replaced whole: 4,319 looks in the 8 seconds in which it was replaced 1,534 times, and none failed or found a half
(opencode 2.6.4, Windows 11, 1 January 2027).

**Everything of a page lies in its folder**, and it picks what suits it:

| What | Where | Why there |
|---|---|---|
| Choices, a list, up to some thousand things | `data.json`, with `ws.change` | A person and every AI can read it, and two at once lose nothing |
| Many rows, or rows to search in | `data.db`, a SQLite file. The engine brings `node:sqlite`, so nothing is installed, and it is a part of Node and not of one engine | With 100,000 rows one is found in 0.4 ms, in a JSON file in 23 ms. A new one takes 7 ms, and 55 ms there |
| A CSV, pictures, reports | any file in `ws.here` | They are what other programs want |

The [copy of the day](backup.md#a-database-while-it-is-written) has it whole, also while it is written, up to 64 MB. One that is never still for a moment, or that a program holds for itself (`locking_mode=exclusive`), is named there and tried again. SQLite needs nothing from us: eight processes that wrote at once lost none of 800 changes, and of 20 that were killed while they wrote each file was whole. SQLite says itself that
[it is made for this](https://www.sqlite.org/whentouse.html). Measured with opencode 2.6.4 on Windows 11, 1 January 2027: [the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/970-custom-pages/store/README.md).

## What a page asks of Workspace

```ts
const { tasks, missing } = await ws.ask('tasks due')
const { address } = tasks.find(t => t.address.startsWith('Tasks/'))   // one in Today/ is a box on a day
const { version } = await ws.ask('tasks inspect', { address })
await ws.do('tasks tick', { address, version })   // in an act
```

A page does what an AI does at the door: the same names, the same checks, the same table ([commands.blood](../../app/commands.blood)). What is added there tomorrow, a page can do tomorrow too. The few things that are not for a page stand with their reason in the table below.

```mermaid
sequenceDiagram
    participant S as The script
    participant B as Book (pkg/pages)
    participant W as Window
    S->>B: ws.do('tasks tick', { address, version })
    B->>W: as if it came from the door
    W->>B: done, or why not
    B->>S: an object, or a fault with its kind
    Note over B: an act that is stopped meanwhile is over when this answer is there
```

| Rule | Why |
|---|---|
| The values have names | Of four texts in a row two are soon in the wrong place, and nobody hears it. After a guide with such names Claude Haiku wrote 18 of 18 pages right at the first try ([the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/page-asks/models/README.md), 1 January 2027; a smaller free model is still to be asked) |
| `ws.ask` only looks, `ws.do` changes something and is only there in an act. The wrong one of the two is refused, and names the right one | A question that changes something would stand in no list |
| The answer is an object. `text` is what `ws` prints, and a list of tasks, branches or changes has them beside it, as rows. The words have room for a hundred, the rows are all | A page that takes sentences apart breaks when somebody makes a sentence better. The sentences are made from the rows, so the two cannot differ |
| `missing` says what could not be read, and what was left out behind a hidden value. It is there always | A page that counts would call half a list complete |
| A box on a day is a row too, and only the person ticks it | The page of a day belongs to the person. Its address begins with `Today/`, and `tasks inspect` takes only `Tasks/` |
| A row of a branch is one name, and its `not_checked` says what nobody knows of it. What could not be found out this time stands in `missing` too. What nobody ever looks at, such as the work of robots, stands in the row alone. A number that nobody looked for is `null` | "Nothing found" and "0 behind" would read as facts. By groups, as the picture shows them, two branches at one commit were four rows |
| A row of a task has all its text and its tags, up to the first [hidden value](secrets.md). Then `missing` names the task | The value must not go to a script by itself, and a text that ends there without a word looks whole |
| What is refused throws. The fault has a `status`: `Refused`, `Absent`, `Unavailable` or `Unknown` | After `Unknown` nobody knows whether it was done, so the script has to look and must not do it again |
| A refusal that the script does not await is a fault of the whole act | Else the list of what was done would say done for something that Workspace refused |
| One call of a script after the other | The second often needs what the first has changed. A script that writes them at once gets them one by one |
| What another worker has to look for (`branches`, `changes`, `projects`, `wiki check`, the history) goes out one at a time, for all pages together. Tasks and pages of the wiki go at once | Two workers answer that. So one stays for the terminal and for the AI, however many pages ask |
| `show`, `help` and `pages` are not for a page | The screen belongs to the person. Another page is asked by its name, as below |
| `secrets request` and `secrets status` are not for a page either | It is a question to the person, and only one waits at a time. An AI asks it in a conversation, where it can say what the password is for. A page that runs by itself each hour would stand there each hour and take that one place. It loses nothing: the AI that writes the page asks for the password first, and the page holds its [name](secrets.md) |

## What a page asks of another page

```ts
const gone = await ws.ask('branches/merged', { project: 'shop' })   // what its run gives back: a list is a list
await ws.do('branches/delete@4', { name: 'old' })                   // in an act. 4 is the version that somebody has read
```

```mermaid
flowchart LR
  A["cleanup/week<br/>run 7, waits"] -->|"ws.ask('branches/merged')"| B["branches/merged<br/>run 8, called by 7"]
  B -->|its answer, whole| A
  B -.->|"ws.ask('cleanup/week')"| X["refused: cleanup/week → branches/merged → cleanup/week"]
```

It is a run of its own, with its own process, and the same checks as at the door.

| Rule | Why |
|---|---|
| The other page gets a process of its own, and not a place inside of the one that asks | When both ran in one process, a folder that one changed was changed for the other, a fault that it left behind broke off the act that had asked, and memory that it ate killed both. The price is a start of 0.1 to 0.4 s; the next call finds the process there and took 4 ms ([six cases](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/page-asks/critic.md), part 2) |
| What is called takes no place while it is at work | Whoever waits keeps its own. If the one below needed one too, twelve pages that each ask another would wait for ever. When it has answered, its process counts like all others: a page that goes through twenty others leaves no twenty processes |
| What is called is served before those at the door | Else a question that waits for a place would end the process that has just started for a called run, each time anew, and with twelve at work none of their calls would ever begin |
| Refused is only an ask that is being answered further up already, also with other values. The page hears the whole way | Each call starts a run, so a circle would start one after the other until the memory is full, and nobody can see from outside whether its values come to an end. What a page wants to repeat is a function in its own script. To refuse whenever something is busy would fail by chance |
| An ask lives no longer than the run that asked. When that is stopped or dies, everything below ends | Nobody is there any more to hear the answer |
| When the one below fails or is stopped, the page that asked gets a fault with its `status`, and can catch it | It may have another way |
| The answer is whole, a list as a list | At the door it is for somebody who reads, here for code |
| `ws pages run 7` says "waits for run 8 (branches merged)" | Else nobody knows which of them hangs |
| Its answer is gone when it was handed on. Whoever looks at it hears which run gets it | An ask in a loop would push out the answers that somebody at the door still wants to fetch |

An act of another page is a run like that too, and stands in the list of its own page: "delete name=old, by Lead, through cleanup finish". What is more:

```mermaid
flowchart LR
  F["cleanup/finish<br/>run 7, at work"] -->|"ws.do('branches/delete@4')"| D["branches/delete<br/>run 9, called by 7"]
  O["somebody at the door<br/>run 8, the same act"] -.->|waits behind run 9| D
  D -.->|"ws.do('cleanup/finish@2')"| X["refused: nobody could go on"]
```

| Rule | Why |
|---|---|
| The version stands behind the name. When the page is another one now, nothing is done | As at the door: whoever wrote the call has read what that version does |
| Of the same act, first comes the one that is at it, then what pages have called, then who waits at the door | Who waits at the door waits for a place too, and the page that calls holds one. In a model 122 of 1,000 worlds stood still with the other order. The price: pages that call the same act one after the other without a pause keep the door waiting as long as they do |
| Whether a call closes a circle is asked once, when it is made | Who waits already waits for nobody new: what comes later goes behind it, or before somebody for whom nobody waits. Nothing has to be looked for again and again, and no time limit guesses it |
| Who is stopped stops all below. The answer names each act that had begun. `ws pages run` is back when their lists have it | Somebody who stops "cleanup finish" does not know that it is just deleting a branch |
| Who ends by itself does not. An act below that has begun comes to its end. The answer of the one above names its run, and there its answer can be fetched. One that has not begun does not begin | Half a deed is worse than one that takes long |

## What a page on the screen asks

A page that somebody sees asks and acts with `ws.ask` and `ws.do`, as one at the door does (#1153). It is a caller of its own kind, as a run above is, for what is right at the door is wrong here. The book has the rules
([`sight.blood`](../../pkg/pages/sight.blood)), and [page_view.blood](../../app/page_view.blood) hands such a call over.

```mermaid
sequenceDiagram
    participant V as the page, version 4
    participant B as the book
    participant P as the process
    V->>B: ask "merged" (call 1)
    B-->>V: it is run 100000
    B->>P: give
    P->>B: a list
    B-->>V: the same list
    V->>B: do "delete" (call 2)
    Note over V: closed
    P->>B: done
    B-->>V: done, for the window, which keeps the typed words
```

| Rule | Why |
|---|---|
| Nobody puts it off after 20 seconds, and it takes no place at the door | Whoever asks through the door gives up after 30, and a page waits as long as it is there. An act of a minute would show "Running, run 100000" in place of its answer, and three questions at once would drive each other out |
| It hears the number of its run first, also when that still waits for its turn | With that it can be stopped |
| Its answer is whole, a list as a list. What the book adds for a reader, such as an act further down that is not over, comes beside it | The answer is for code, and the line above the page is for the person |
| It names its version, also with an ask, and the fingerprint of its script. When another one is in use now, it gets a no | The new one may answer in another shape, and nobody has tried the two together. The page is opened anew then. The number alone would not do: numbers begin anew when somebody deletes `used.json` |
| An ask waits as long as its page is open. One that hangs is ended by nobody else, and four of them take all places of that page until it is closed or somebody stops one | Somebody sees it and can close it. At the door nobody would |
| It only asks and acts. To put a page to use or to stop a run is refused | That is for the window and for the door |
| When it is closed, its asks end | Nobody hears the answer, and its process is free for others |
| When it is closed, its acts go on, also one that still waits for its turn, however long. Only when another version is put to use meanwhile it does not begin (above), and then the window shows the no (above), for the page is gone | Whoever pressed "Delete" and went on to the next page wants it deleted, and nobody would be told that it was not. The window still hears how it ends: it keeps the words that the act has taken along, and forgets them when it has worked. Else they would stand there again at the next opening, and who presses once more does it twice |
| The answer to an ask is gone when it was handed on, that of an act stays for 10 minutes | It looks again every few seconds, and that would push out what somebody at the door still wants to fetch |

## How a page starts a program

`ws.run(words, { in: PROJECT })` takes a list of words and never a line, so no space and no quote of a name has a meaning. One function in `pkg/script/hand.blood` finds the program and hands the words on (#1195).

- **`./mvnw` lies in the folder of the project**, and `mvnw.cmd`, which stands beside it, is taken. A name alone is only looked for in `PATH`: a `git.cmd` in a project is not taken for git.
- **Every word arrives as it was, or nothing is started.** What Maven, npm and Angular bring for Windows are scripts of `cmd.exe`. It reads `" % ! & | < > ^` and the end of a line as its own, also between quotes when the script unpacks a word.
  So these are refused with a sentence, for such a script only. Node starts no `.cmd` by itself [for the same reason](https://nodejs.org/en/blog/vulnerability/april-2024-security-releases-2) (CVE-2024-27980).
- **In a folder of the network such a script is refused too.** `cmd.exe` cannot stand there: it goes to the folder of Windows, does its work in that and ends with 0. A program that is no script runs there.

**Where it ends.** A line for `cmd.exe` has room for 8,191 signs. A longer one ends with 1 or 255 and says so. And what such a script starts itself is its own matter: when it calls `node`, `cmd.exe` looks in the project first, as in a terminal. To forbid that would
break the scripts of a project that call each other by name.

| | Why not |
|---|---|
| To leave it to the engine, as before | It took a `git.cmd` in the project for git. It looked for `./mvnw` nowhere, refused the whole path of a `.cmd`, and ran `npm` for a folder of the network in the folder of Windows |
| A line for a shell (`shell: true`) | Then every page has to quote, and each one that forgets it starts something else |

Decided in [the round on servers](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/page-servers/critic.md) (part 3, row 4), for a server is started the same way. Tried in the engine: [the trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/970-custom-pages/programs/README.md).

## A program that stays up

`ws.run` waits for the end of a program, and a server has none. So an act starts it with a name, and it stays when the act is over and the page is closed (#1195):

```js
await ws.start('api', ['./mvnw', 'spring-boot:run'], { in: 'shop', ready: 8080 })   // is back when somebody listens at 8080
await ws.stop('api')                                                                // is back when the port is free
const { state, since, ended, said } = await ws.up('api')                            // also in a question
```

```mermaid
stateDiagram-v2
    [*] --> starting: ws.start
    starting --> up: it was seen
    up --> starting: nobody listens any more
    starting --> ending: 5 minutes, its port was taken, or nobody waits for it
    starting --> ending: ws.stop
    up --> ending: ws.stop
    ending --> down: all of it is gone
    starting --> down: it ended by itself
    up --> down: it ended by itself
    down --> [*]: the next ws.start of this name
```

| Rule | Why |
|---|---|
| The page says how to see that it is up: a port, a text that it prints, or `true` when it only has to run | "Started" has to be what was seen. Docker Compose does the same with `healthcheck`, VS Code with the pattern of a task in the background |
| Who listens is asked of Windows, and nobody knocks | A server of Node on `localhost` listens on `::1` alone, and a knock at `127.0.0.1` says no |
| Whose port it is tells the time at which a process began, and not whether it is our child | With Gradle a daemon that was there before starts the server. Whoever was there before the start is told with its name, and is left alone |
| One name of a page is one program. Who starts it once more gets "is up", or waits with the first. Another command is refused | Nothing would say "up" of something else, and a new start would end what somebody uses |
| An act that is stopped while it waits takes the program along only when it was never up and nobody else waits for it | Nobody would know of it any more |
| It is down when its port is free. That was 2 to 4 ms after its last process was gone | Who starts it again at once would hear that the port is taken |
| When one does not come up, `ws.start` throws and says why. Its last lines are in `e.printed`, and stand at the end of the answer when that fault ends the act, as with [a page that was called](#the-way-of-a-question) | In the text of the fault the engine wrote the line of the script behind the last thing that the server had said. Kept with the run and not with the fault, a second one that fails pushed them out |
| It is not started again by itself | Whoever looks sees that it is down, and why, with its last lines. A page that wants more can do it |
| What it prints goes into a file, 10 MB at most, of which the last 64 KB stay when it is full ([`printed.blood`](../../pkg/script/printed.blood)) | A pipe that nobody empties holds the program up. logrotate empties a file in its place too (`copytruncate`) |
| One look reads 4 MB at most of what is new, ten times a second until its text has come. What was not searched is not thrown away, up to 64 MB | One that prints without end would hold up everything else |
| It ends with Workspace | Nobody would see it or end it any more. What it printed goes too, for a password can stand in it. After a crash the next start clears it ([`room.blood`](../../pkg/files/room.blood)) |

`ws pages` and `ws pages about` list what is up with a number, `ws pages run NUMBER` shows what it printed last, and `ws pages stop NUMBER` ends it. So an AI or a person can do what the page can.

```
482120  shop api: up for 12 minutes at port 8080, started by Lead. 1.0 cores over a minute and 412 MB, counted 20 seconds ago.
```

What it takes is counted once a minute with all that it has started, and there is no limit: a build may take what it needs. A job object of Windows around it, which is there only for that, does the counting ([`count_win.c`](../../pkg/script/count_win.c)). The memory is what it has asked for, also what lies on the disk just now. In its first minute, and where not all of it can be counted, the line ends before that.

The list says "up for 12 minutes" and no time of day, for the book knows only how long something takes. `since` of `ws.up` is a time, which the script makes out of that.

**Where it ends.** What a daemon from before has started goes on when the program ends, and the answer says who still listens. What such a daemon takes is not counted either, nor a process whose parent ended in the first milliseconds. A program that goes into the background by itself counts as ended: take the command that stays. One in a Linux is refused until #1151.
A program that prints more than 10 MB can lose the lines of some microseconds when its file is shortened, and one that prints more than 40 MB in a second can lose its text.
Somebody else who starts after our program and takes its port counts as ours. So does every server that leaves its port to Windows itself (http.sys, as `HttpListener` of .NET does): there Windows listens for all of them. The port was free before the start, so it is nearly always right.

Decided in [the round on servers](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/page-servers/critic.md) (parts 1 to 5, with every measurement named here). The sentences for the AI that writes a page were tried with Claude Haiku in a made-up Workspace, on
[72 pages](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1195-servers-guide/README.md), 24 of them with another word for `ready`, and with DeepSeek V4.1 Flash on 16. All of them started, ended and looked at their server rightly, at the first try.

## Where it is in the code

| | |
|---|---|
| [`pkg/pages`](../../pkg/pages/pages.blood) | what a page is, and every rule about questions and acts. `acts.blood` is the list, `data.blood` the turns, `calls.blood` what a script wants of Workspace and of other pages, `sight.blood` what a page on the screen asks, `servers.blood` the programs that stay up, `icons.blood` the icons. Only `keeper.blood` has a right to the disk |
| [`pkg/script`](../../pkg/script/process.blood) | `process.blood` starts, feeds and ends the processes; `serve.blood` does it for the programs that stay up; `hand.blood` is the script's side, and `view.blood` makes `page.html` ready |
| [`pkg/custom`](../../pkg/custom/custom.blood) | what a person sees: the list, the page that is open as states, the words that were typed, and our script inside of each page. It touches no disk but in `shelf.blood`, and knows no browser |
| [`pkg/browser`](../../pkg/browser/browser.blood) | Microsoft's browser part. It knows no pages |
| [`app/page_view.blood`](../../app/page_view.blood) | joins the two with the book: where the page lies, who has the keys, and what goes where |
| [`app/custom.blood`](../../app/custom.blood) | the worker that owns both, and the way from the door and back. [`page_calls.blood`](../../app/page_calls.blood) is the way of `ws.ask` and `ws.do` |

Like the chat: `talk` is the thing itself as data, `opencode` does the work outside, and the program wires them.

## Not yet

- What was typed ends with the program. It comes onto the disk with the next step (#1153). Links to a page come after it.
- An AI cannot see or press in an open page (#1153).
- `@import` in a style and an `import()` whose address is only known while it runs were not tried in the window.
- A page knows the name of a secret and has no short way yet to run a program with it, as `secret.exe` does for an AI (#970).
- Pages run with the opencode of Windows. In a Linux they need something of their own that starts and ends them (#1151); the [open line](linux-line.md) is only for questions that end.
- The scripts on pages of the wiki ([pages-by-ai.md](pages-by-ai.md)) go when custom pages have a face.
- The history of the workspace does not show the versions of a page, nor what acts did. It comes with the step that brings an old version back, out of `used.json` alone, which holds the files that it was made from as they were written (`source`; in the map of the engine JSON and plain text were missing). A file of `actions.ts` that is imported and not used can be missing. That is why `Custom` is no folder with pages for
  tags and the history (`app/folders_tests.blood`, [the round](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/folders/README.md), #1123).
