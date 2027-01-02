# A sentence and the code that proves it

Asked for on 2026-12-25: "sometime the code that prove it is like multiple places [...] like maybe a popup will comeout with the the our custom renderer that point to the snippet line". How the program looks, with a made-up project:

![A proof with its places in the small window](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-proof-window.png?raw=true)

## What a person sees

- Behind the sentence a faint number: how many places prove it.
- A click opens one small window (`pkg/aside`) with all of them, in the order in which it happens. Each has a few words that say what this place does ("stops it", "tests it"), its file and project, and the few lines of code, coloured, with their numbers.
- At most three places are open; more are folded below as "2 more" [choice].
- A click on a snippet opens the whole file in the middle of the window, with the words marked, "Back" and "Open on the Map". It is the file as the main line has it, for the words were looked for there.
- When the words are gone: `These words are gone. Changed on 19 December, 3f2a91c`, with the lines that went in red and what came in their place in green, at most 8. The commit is the one of the main line after which the words are gone, found by halving its commits (`pkg/vcs/lost.blood`).
- When the words never stood there: `These words never stood in this file` (#1112). The AI wrote them down wrong, and nobody has to look for a change that took them away.
- A link into the code whose title holds words opens the same window, with one place.

![Words that are gone](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/wiki-proof-gone.png?raw=true)

## How it is written

A footnote of Markdown. The sentence stays clean, the AI writes one line for each place, and one footnote can stand behind two sentences.

```
A lost card is refused.[^lost]

[^lost]: A lost card is refused
    1. stops it: [SignIn.java](../Map/library-backend/src/SignIn.java "if (card.isLost()) {")
    2. says it to the person: [login.component.html](../Map/library-ui/src/login.component.html "This card was reported lost")
```

GitHub shows it as a small number behind the sentence and the places below the page. On our page it is one quiet line, until the caret is in it.

**The code itself is not copied into the page, and no line number is written.** Both would be old after the next change. The page keeps the file, the exact words, and in its head the commit at which they were read. The program finds the lines: the old ones in that commit, the new ones in the main line.

## The small window can hold anything

"i think sometimes the popup can be anything right. not limit to that. maybe sometime it can be just like more info, or something." (Firda, 2026-12-25)

It is the same footnote, and what stands in it decides. The window is drawn like a page, so whatever a page can show, it can show.

| In the footnote | Behind the sentence |
|---|---|
| a list of links into the code, each with its words | the number of places: a proof |
| anything else | a small "i": more to know |
| both | the number; the words stand above the code |

```
A pass[^pass] opens the door.

[^pass]: **A pass** is what you get after signing in. More in [Sign in](sign-in.md).
```

Rule for the AI: the page must be understood without opening a window.

## Which place colours the number

**Only the first one**, the place that does it. The others show their state in the window.

In one year 3 of 55 chosen proofs were gone ([wiki.md](wiki.md), "Why a linked sentence gets no mark"). With three places behind a sentence, and any of them counting, that is about 16 % of the sentences in a year instead of 5 % [calculated, as if they changed independently]. And of 11 proofs that were gone, none stood behind a false sentence. More colour would mostly be false alarm. So the window says "These words are gone", never "wrong".

When git is asked: [wiki.md](wiki.md), section 6. Then `git ls-tree` gives the numbers of the files, and one `git cat-file --batch` all of them.

## A decided value

A link under "Decided" with `key = value` as its title ([wiki.md](wiki.md), sections 2 and 6).

- `max-hours`, `maxHours`, `max_hours` are one key, nested or with dots, as [Spring Boot](https://docs.spring.io/spring-boot/reference/features/external-config.html) reads them.
- **When the program cannot be sure, it says nothing:** a template (`{{`), a key that is there twice, parts taken over with `<<`, values in a list, a value from outside (`${HOURS}`), and a file that is no YAML. The window says why. `${HOURS:12}` counts as 12.
- **Other files that set the same key** are named after the click (#492): those in the same folder that are called alike up to a "-", as Spring Boot and Helm keep them, and each part of a file with several. Which of them counts depends on how the program is started, so the window does not say it, and nothing is yellow for it.

![Also set in](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/492-also-set-in-after.png?raw=true)

## The options

| Option | Why not |
|---|---|
| one link for each place in the sentence | clutters the text, which is what the icon has to avoid |
| the whole file, large, over the page | shows one place at a time, and hides the sentence |
| a list of files on the left, code on the right | needs a large window, and a click for each place |
| a board with code cards and arrows | shows best how places are connected, but it is much for two or three places. Not built |
| **snippets below each other, in order** | taken. All places at one glance, beside the sentence |

## States of a place

There (once) | gone (old line and new line) | never there (no branch has the words, and neither the commit in the head of the page nor any version of the main line had them; said only when all of these could be read, so never in a clone that was made without its old commits) | several times in the file (says how often, picks none) | the file is gone | git cannot say (project not on this computer). For work that is on its way see the seven lines in [wiki.md](wiki.md), section 2.

## The tests that would break it

1. Lines are moved within the file, and nothing else: still "there", with the new line number. (`pkg/vcs/quotes_tests.blood`)
2. The first place is unchanged and the test is renamed: the number keeps its quiet colour, and the window says it at the second place. (`pkg/aside/known_tests.blood`)
3. A sentence with places in two projects, one ahead of its main line and one not. (`pkg/vcs/quotes_tests.blood`)

Those of the values: `pkg/repo/settings_tests.blood`, `pkg/markdown/decided_tests.blood`, `pkg/editor/others_tests.blood`.

On a page of 2,000 lines with 200 proved sentences and 40 yellow lines a letter takes 7.4 ms in the editor (p95 9.9), and 0.7 ms to see what the page names; the limit is 16.

## Known limits

- On Today only the day that is written on is asked for, so only its numbers change their colour. In the chat none does; the window says it there too.
- Words that stand several times in their file do not colour the number, for nobody can say that they are gone.
- A file in another folder (`env/prod/application.yml`), and what a server or the surroundings set, are not seen.
- The YAML is read by Blood's own `yaml`, which does not say in which line a value stands. For `{ a: 1 }` on one line the window shows the value without its line.
- Pictures are not kept with an old version of a page, and stay links there.
