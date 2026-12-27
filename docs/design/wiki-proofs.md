# A sentence and the code that proves it, in several places

Asked for on 2026-12-25: "sometime the code that prove it is like multiple places [...] either like just snipped of the codes? like maybe a popup will comeout with the the our custom renderer that point to the snippet line of the commits? idk. this is open." Part 4 of #94. **Decided the same day, after the picture: "yeah it look good. since we keep history like every time the wiki will be updated". Built on 2026-12-26 (#220, #221 and #222, see "What became different").** It replaces "A linked sentence, clicked" in `wiki.md`, which knows one place only.

Picture: `docs/design/trials/wiki-proofs/proof-window.png`, drawn by hand in HTML with made-up code. Nothing on it works.

## What a person sees

- Behind the sentence a faint number: how many places prove it.
- A click opens one small window with all of them, in the order in which it happens. Each has a few words that say what this place does ("Stops it", "Tells the person", "Tests it"), its file and project, and the few lines of code, coloured, with their numbers.
- A click on a snippet opens the whole file at that line.
- When the words are gone, that place shows the old line and the new one, with the day and the commit that changed it.
- At most three places are open; more are folded below as "2 more" [choice].

## How it is written

A footnote of Markdown. The sentence stays clean, the AI writes one line for each place, and one footnote can stand behind two sentences.

```
A lost card is refused.[^lost]

[^lost]: A lost card is refused
    1. stops it: [SignIn.java](../Map/library-backend/src/SignIn.java "if (card.isLost()) {")
    2. says it to the person: [login.component.html](../Map/library-ui/src/login.component.html "This card was reported lost")
```

GitHub shows it as a small number behind the sentence and the places below the page: sent through its Markdown service on 2026-12-25, `docs/design/trials/wiki-proofs/page.md`. The words of the code stand in the title of the link, as already decided in `wiki.md`, section 6.

**The code itself is not copied into the page, and no line number is written.** Both would be old after the next change. The page keeps the file, the exact words, and in its head the commit at which they were read. The program finds the lines: the old ones in that commit, the new ones in the main line.

**Together with the history** (`wiki-history.md`): every update of a page is kept, and the words of the proofs and the commit in the head are part of the page. So an old version of a page shows its proofs as they were then, from the commit it names. When the AI corrects a sentence, the old sentence and its old proof stay in the history. As long as the project still has that commit; if not, the window says so.

## The small window can hold anything

Firda, 2026-12-25: "i think sometimes the popup can be anything right. not limit to that. maybe sometime it can be just like more info, or something."

It is the same footnote, and what stands in it decides. The window is drawn like a page, so whatever a page can show, it can show: words, a picture, a table, a board, code, links to other pages.

| In the footnote | Behind the sentence |
|---|---|
| a list of links into the code, each with its words | the number of places: a proof |
| anything else | a small "i": more to know |
| both | the number; the words stand above the code |

```
A pass[^pass] opens the door.

[^pass]: **A pass** is what you get after signing in. More in [Sign in](sign-in.md).
```

Only a proof can change its colour. Words, a picture and a table in a footnote came through GitHub's Markdown service whole (2026-12-25); a board shows there as a broken picture, as on every page [guess].

Rule for the AI: the page must be understood without opening a window. What everybody needs stands in the text.

## Which place colours the number

**Only the first one**, the place that does it. The others show their state in the window.

In one year 3 of 55 chosen proofs were gone (`wiki.md`, "Why a linked sentence gets no mark"). With three places behind a sentence, and any of them counting, that is about 16 % of the sentences in a year instead of 5 % [calculated, as if they changed independently]. And of 11 proofs that were gone, none stood behind a false sentence. More colour would mostly be false alarm. So the window says "These words are gone", never "wrong".

## The options

| Option | Why not |
|---|---|
| one link for each place in the sentence | clutters the text, which is what the icon has to avoid |
| the whole file, large, over the page | shows one place at a time, and hides the sentence |
| a list of files on the left, code on the right | needs a large window, and a click for each place |
| a board with code cards and arrows | shows best how places are connected, but it is much for two or three places. Can come later as "Show as a board" from the same footnote |
| **snippets below each other, in order** | taken. All places at one glance, beside the sentence |

## States of a place

There (once) | gone (old line and new line) | several times in the file (says how often, picks none) | the file is gone | git cannot say (project not on this computer). The page can also be ahead of the main line: then its own commit counts, and the window names the branch.

## The tests that would break it

1. Lines are moved within the file, and nothing else: still "there", with the new line number.
2. The first place is unchanged and the test is renamed: the number keeps its quiet colour, and the window says it at the third place.
3. A sentence with places in two projects, one ahead of its main line and one not.

## Not known

How many places a sentence needs in real pages. To be counted on the first ten pages that the AI writes.

## What became different

Built on 2026-12-26. Pictures of the real program, with a made-up project: `docs/design/pictures/wiki-proof-window.png` (a proof), `wiki-more-window.png` (words and a table), `wiki-proof-file.png` (the whole file), `wiki-proof-gone.png` (words that are gone), `wiki-proof-then.png` (an old version of the page), `wiki-decided-value.png` (a decided value that is another one).

| Planned | Built | Why |
|---|---|---|
| the window draws its places | the window makes one text of its places, and the blocks of every page draw it. A piece of code with numbers is a block of its own, written as [Expressive Code](https://expressive-code.com/key-features/text-markers/) writes it: ```` ```java {2-3} ```` marks, `del={1}` went, `ins={2}` came | no second way of drawing (#211). The chat and a page can use the block too |
| a linked sentence opens the file (`wiki.md`, "A linked sentence, clicked") | a link into the code whose title holds words opens the same small window, with one place. A link without a title still opens the Map | one way for one place and for several |
| a click on a snippet opens the whole file | it fills the middle of the window, with the words marked, "Back" and "Open on the Map". It is the file as the main line has it, which the Map does not show | the words were looked for there, and not in the files on the disk |
| one `git cat-file --batch` for a project (`wiki.md`, section 6) | `git ls-tree` for the numbers of the files, then one `git show` with all of them | what comes back from a program that is written to is text in Blood 0.0.21 (`std.sys.PipeChild.close`), and a file in another encoding would shift all sizes |
| nothing about where a footnote is written | one quiet line with its number and its first words, until the caret is in it | otherwise the raw places stand at the end of every page |
| "Check this sentence" and "Show as a board" in the window | not built | the first belongs to the rules of the AI, which wait; the second was "later" from the beginning |
| the place says who changed it | "These words are gone. Changed on 19 December, 3f2a91c", with those of its lines that went in red, what came in their place in green, and one line around them. The commit is the one of the main line after which the words are gone, found by halving its commits. At most 8 new lines | `git log -S` wants the exact letters, and here spaces, line breaks and backslashes do not count |
| an old version shows its proofs as they were | in the History, "Whole page" shows the page as it was, with its numbers. A click asks the commit that this version names; the numbers have no other colour there | the history showed only what was different, so there was no sentence to click on. Pictures of then are not kept and stay links |
| the number changes its colour with every look | git is asked when the page names other words or a branch of these projects has moved, and otherwise answers without looking | as `wiki.md`, section 6 wants it |

**A decided value that is another one** (`wiki.md`, section 2; #222)

| Planned | Built | Why |
|---|---|---|
| the yellow line stands on the right, below the entry | on the left, where the words of the entry begin | on the right it stood far from the words that it is about |
| a click on it opens the file | it opens the same small window, with the line of the file | one way for every place in the code |
| the key is compared as it is written | `max-hours`, `maxHours`, `max_hours` are one key, nested or with dots | [Spring Boot](https://docs.spring.io/spring-boot/reference/features/external-config.html) reads them as one, so "is not there" would be false |
| nothing about files that cannot be read for sure | it says nothing for a template (`{{`), several documents in one file, a key that is there twice, parts taken over with `<<`, values in a list, a value from outside (`${HOURS}`), and a file that is no YAML. The window says why. `${HOURS:12}` counts as 12 | "When the program cannot be sure, it says nothing" |

The YAML is read by Blood's own `yaml`, which does not say in which line a value stands. The program looks for the line by itself; for `{ a: 1 }` on one line the window shows the value without it.

Measured on the page of 2,000 lines with 200 proved sentences and 40 yellow lines: 7.4 ms for a letter in the editor (p95 9.9) and 0.7 ms (p95 0.8) to see what the page names; the limit is 16. Git is asked behind the window.

**The tests that would break it** are in `pkg/git/quotes_tests.blood` (1 and 3) and `pkg/aside/known_tests.blood` (2). Those of the values are in `pkg/repo/settings_tests.blood`, `pkg/markdown/decided_tests.blood` and `pkg/editor/others_tests.blood`.

**Known limits**
- On Today only the day that is written on is asked for, so only its numbers change their colour. In the chat none does; the window says it there too.
- Words that stand several times in their file do not colour the number, for nobody can say that they are gone.
- A value that a profile sets does not change what is yellow: the page names one file, and that one decides. A click names the other files that set the same key (#492): those in the same folder that are called alike up to a "-", as Spring Boot and Helm keep them, and each part of a file with several. Which of them counts depends on how the program is started, so the window does not say it. A file in another folder (`env/prod/application.yml`), and what a server or the surroundings set, are not seen.
