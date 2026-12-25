# A sentence and the code that proves it, in several places

Asked for on 2026-12-25: "sometime the code that prove it is like multiple places [...] either like just snipped of the codes? like maybe a popup will comeout with the the our custom renderer that point to the snippet line of the commits? idk. this is open." Part 4 of #94. **Decided the same day, after the picture: "yeah it look good. since we keep history like every time the wiki will be updated". Not built.** It replaces "A linked sentence, clicked" in `wiki.md`, which knows one place only.

Picture: `../trials/wiki-proofs/proof-window.png`, drawn by hand in HTML with made-up code. Nothing on it works.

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

GitHub shows it as a small number behind the sentence and the places below the page: sent through its Markdown service on 2026-12-25, `../trials/wiki-proofs/page.md`. The words of the code stand in the title of the link, as already decided in `wiki.md`, section 6.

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
