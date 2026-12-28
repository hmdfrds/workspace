# The rest of the wiki: what is built, and what is not

2026-12-27, after "just build it [...] just finish it. no need to wait for me". It decides every open line of #213. The council of the wiki ran thirteen rounds and one more about releases; by its own rule a new round needs a new measurement, so this text uses its results and starts none.

```mermaid
flowchart LR
  L[open lines of 213] --> A[1. Two who write in one page]
  L --> B[2. The history]
  L --> C[3. Small things on a page]
  L --> D[4. The page where the code is]
  L --> E[5. For a colleague]
  L --> T[6. Trials]
  L --> G[glideboard]
  L --> N[not built, with the reason]
```

## The causes, not the lines

Many lines are the same fault seen from different places:

| What is seen | The cause | What is done |
|---|---|---|
| Ctrl+Z ends where another program wrote; and after a join | `Page.now` makes a new page, and the steps are gone (`pkg/markdown/page.blood`) | the steps are carried across the change of the other one |
| own typing is shown as "changed" until the page is left; the same change is told twice | the text "as seen" stays as it was when the person writes on top of somebody else's change (`State.own` in `pkg/wiki/seen.blood`) | what the person writes is joined into the text "as seen", with the join that is there already (`pkg/files/join.blood`) |
| after a crash or a power cut the last words are told as a change, and count as "another program" in the history | who wrote is only in memory for up to a minute | one small file says what this program wrote last to each page |

## 1. Two who write in one page

**Undo is the standard one.** CodeMirror 6 keeps changes of others out of the undo list and carries each step across them (`src/history.ts:71`: `tr.changes.empty ? state.addMapping(tr.changes.desc)`; `:276` `addMappingToBranch`, version 6.10.3). A step whose words the other one changed is dropped, and the older ones stay. We do the same:

- The change of the other program is a list of single replacements, found by lines and then cut down to what really differs.
- Each step is held against each of them: it lies before (stays), behind (moves), or they touch (the step is dropped, and counts as a foreign change for the older ones).
- Ctrl+Z never takes back what somebody else wrote.

*The test that breaks it on day one:* type three words in three places, let another program write above, between, and into the second one; three times Ctrl+Z has to give the first text with all of the other's words and the second word.

**"As seen":** `joined(before my typing, as seen, after my typing)`. When both are in one line nothing is joined, and the place is shown as changed, with both.

**What this program wrote last** stands in one small file beside `seen.json`: for each page of the last minute the check sum before and after. At the start a page with exactly this sum is the person's. Not a journal with texts: the words are in the page already, only the name was missing.

**"Put back" of a board** is a step of the view "Changed": Ctrl+Z there takes back the last "Put back", of a page or of a board.

**Built on 2026-12-27 (#331).** 1,484 of 1,484 tests, and 20 of 20 deliberate faults are noticed. Three things came out only while building:

- After a power cut only the names of the bytes are known, not the words. So when somebody else wrote on the same page too before the next start, everything on it is shown as changed, also your own words. The other way would be a file with texts, and that is not worth it.
- A star all by itself in a command (`echo 2 * 3`) names no page. The first version took it for every page and would have named the AI without a proof; its test found that.
- A step of yours that lies *beside* the words of the other one, not across them, can still be taken back.

![Before: after a power cut your own words are shown as a change of somebody else](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-own-words-before.png?raw=true)
![Now: they are your page](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-own-words-now.png?raw=true)

## 2. The history

- **Git only inside of WSL.** On the work laptop there is no git for Windows, so there is no history at all. The store stays where it is, and git is started in the Linux, as for projects that lie there. **Built on 2026-12-27 (#338):** each command tries the git of Windows first, and only when there is none the one in the Linux. Tried live: git 2.43 in the Linux and git 2.54 of Windows take turns in one store. 170 ms for a command in place of 70.
- **A page that was deleted:** "Deleted pages" below the tree, only when there are some. A click shows the history of the page, and "Put back" brings it back. **Built on 2026-12-27 (#340, PR #345):** the click shows the page as it was last, for that is what comes back, and not its whole history; the newest 200 at most. 1,524 tests pass and eleven deliberate faults were noticed, three of them only after their tests were made sharper. ![Deleted pages](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-deleted-pages.png?raw=true)
- **The AI is named** also when its command says `Wiki/*.md`.

## 3. Small things on a page

- Coloured notes as on GitHub: `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`. **Built on 2026-12-27 (#343, PR #366):** the lines are the ones GitHub reads, and the bar has the colour of the note. ![Coloured notes](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-coloured-notes.png?raw=true)
- Search and "Linked from" open the page at the place they mean. **Built on 2026-12-27 (#342, PR #352)**; Search did it before.
- A page says "changed" also when only a board inside of a box is another one.
- "until ..." behind a reason: two sentences in what the main AI is told. **Built on 2026-12-27 (#367, PR #434)**; whether an AI keeps them was not tried.
- In an answer that changes a diagram, a line that cannot be read has the number that it has in the answer; and a diagram that is not there is named as the reason. **Built on 2026-12-27 (#367, PR #434).** ![Line 3, and not found](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-answer-lines-now.png?raw=true)
- The AI's texts that the person changed: the newer rules are joined with them, and only what cannot be joined is said, once. **Built on 2026-12-27 (#104, PR #440).**

## 4. The page where the code is

- **Changes and Map show the page that speaks about this commit or this part.** From the places in the head of each page and from its proofs; nothing new is written down. **In Changes built on 2026-12-28 (#486, PR #490)**; beside a name on the Map it belongs to the new drawing (#312). ![The pages of a change](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/486-pages-after.png?raw=true)
- **"Change the code"** beside "8, not 12", for when the page is right: it asks the AI. **Built on 2026-12-28 (#432, PR #476)**; not tried with a real AI yet.
- **A value that another profile sets:** after the click, the window names the other files that set the same key. **Built on 2026-12-28 (#492)**; the rule for which files: `wiki-proofs.md`, "Known limits". ![Also set in](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/492-also-set-in-after.png?raw=true)

## 5. For a colleague

A page is copied so that it can be pasted into a mail or a chat: words, tables, and boards as pictures.

**Built on 2026-12-28 (#495).** "Copy" above a page puts it on the clipboard twice, formatted (`HTML Format`) and as plain words; the program that it is pasted into takes the one it can use. "Copy as picture" below a large board puts only that there.

- **Both come from one cleaned text** (`for_others`, `pkg/markdown/others.blood`), so what is left out of one is left out of the other. Out go the head, addresses into the wiki, the tasks and the code (their words stay), and footnotes that only prove a sentence. A password that stands on the page stops the copy; a name of one goes out as its dots and its name. The HTML (`pkg/markdown/html.blood`) asks the same functions as the page on the screen what a line is, and has no fonts and colours of its own.
- **Pictures stand inside of the HTML**, as `data:` addresses. A board gives one picture for each of its scenes, for a button on a picture does nothing. One that cannot be drawn, or in which a password stands, is there by its name, and that is said.
- **A board is drawn by a window that nobody sees** (`ui.SurfaceMode.Headless` of Blood, `pkg/editor/prints.blood`), in the light theme, as on a page. First planned was a second process of the program; it is not needed. A worker cannot do it, for Blood's functions of a window are not declared safe for several threads and the compiler refuses that. So the window does it itself: 29 to 32 ms for one board [own run]. Packing the PNG and writing the HTML is the worker's.
- **Who may write.** Windows takes a format only from the owner of the clipboard, and that is the window that wrote last. Blood writes the plain words and is the owner then; `pkg/desktop/clipboard.blood` adds the HTML for that owner, when it belongs to this process. Whatever somebody copies between the button and the end stays.
- **Not tried:** Word, Outlook and Teams, which are not on this computer. That Word takes pictures given in this way is what others say (Telerik, "Copying Images from RadFixedDocument to Windows Clipboard"; the table in Ameyanagi/ReShiki#1146). For Outlook with Word inside of it nothing certain was found. #105 has it for the laptop.
- **Not in it:** Ctrl+C of a part of a page stays plain Markdown, for that is how words are moved between pages.

## 6. Trials first

Four ideas were only worth it when a trial says so. The bars stood in #499 before the first run; all four were tried on 2026-12-28. One passed. [Numbers, how, and what the trials do not show](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/wiki-last-four/README.md)

| Idea | Bar | Measured | |
|---|---|---|---|
| a page of commands for work across projects | a third fewer commands until UI and server run, and no order ends worse | 4 with, 10 without (median of five orders); all ten answers right | **built, #510** |
| "what if this fails?" for a new call between projects | 5 of 20 calls were mended later for just that | 2 of 20 | not built |
| a flow drawn from a recorded test | 2 of 10 drawn from reading are wrong | 1 of 10 | not built: reading is enough |
| real screens of the program, with a word when they are old | silent for half of the commits that change nothing to see | silent for none of 28 | not built: the word would come nearly always |

**A page of commands stays true without new machinery.** `about` names the files that the commands depend on, so the page gets the yellow line of every page when one of them changes. Its last command shows that it works and the page says what it prints, so every use checks it. What fails is corrected. It is only for test data on this computer, because the AI runs the commands without asking. Not tried: a page that has gone stale.

## From the study of 42 wiki projects (#353)

Five faults that it found in the wiki are mended since 2026-12-27: diagrams that nobody sees are not read any more (#355), a warning of one page on another one (#358), deleted pages that were missing in their list (#359), the AI named for pages that it only read (#360), links in examples (#361). The other ones that the wiki takes are named in a comment of #353.

## In glideboard

**Since 2026-12-27 the board comes from there by tag, v0.1.1 (#335, PR #349).** `pkg/board` and `pkg/boardview` are gone here; eight pictures before and after are the same to the byte. The new drawings (`.glide`) are not on a page yet: #350.

`pkg/board` and `pkg/boardview` are not changed here any more: only a new colour on a board; screenshots in a board that lies in a box; names cut off in the narrow chat.

## Not built

| Line | Why |
|---|---|
| get rid of old versions with a password | "tbh for this i don't care if password keep in git" (2026-12-25). Passwords are taken out before a page is saved since #169 |
| pictures in the history | they are never changed, and nothing deletes them |
| `seen.json` gone or damaged | then nobody knows what was seen. A crash of the program cannot do it, for the file is written whole or not at all. A power cut could until #370, which makes the disk write the words before the new name counts; a real power cut was never tried |
| a board outside of `Wiki` | the AI is told to put boards beside the page; none lies elsewhere |
| "2026. " as an entry of a list | that is Markdown, and GitHub shows it in the same way. `2026\. ` is the way to write it |
| a value of a YAML file in one line, `{ a: 1 }`, without its line | the value is right, only the line is missing, and Blood's `yaml` does not tell it |
| "Check this page" on a page without places | it is the person's own page; there is no code to hold it against |
| a row in "Waiting for you" for a lost value | about once in two years by the count of the council; the yellow line says it |
| a plugin that gives decisions to every AI | only if the check of finished work misses too much; in the trial it missed 0 of 26 |
| a reason beside a setting in the code | it would write into files that belong to a whole team, for a reader who has the page |
| boxes light up when the mouse rests on a commit | a box names no files, so most boxes could not answer |
| a decision for one release; a page as it was when a release was cut | no such decision exists, and the history begins on 2026-12-26. The table after a click shows each release already |
| a day above the window that moves, on Today | belongs to Today (#90), see there |
