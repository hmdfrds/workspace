# "Nothing" is only said when everything was read

The program shows many totals and many a "nothing": nothing changed, nothing found, two projects. Each stands on a reading, and a reading can be unfinished, refused or cut short. One false "nothing" costs the trust in all others ([foundation](foundation.md), "From first principles"). Decided by a council on 1 January 2027 ([#1118](https://github.com/hmdfrds/workspace/issues/1118), [the round](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/nothing/round-1.md)) and by [a trial of two forms](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1118-two-forms/README.md).

```mermaid
flowchart LR
  A["what was asked for"] --> L["what was found"]
  A --> O["how many answers are still out"]
  A --> G["the gaps: what is missing, and why"]
  L --> S["reading.say"]
  O --> S
  G --> S
  S --> P["one sentence on the screen"]
```

## The rule

**Whoever reads gives back what it found, how many answers are still out, and the gaps. One function makes the sentence** (`pkg/reading`). It is counted from what was asked for, never from what came back.

| | Nothing found | Something found |
|---|---|---|
| all was read | Nothing changed since Fri | 12 files changed since Fri |
| something is still out | Reading what changed … | Reading what changed … |
| something **failed** | Not read: shop (git gave no answer). In the rest: Nothing changed since Fri | At least 12 files changed since Fri. Not read: shop (git gave no answer) |
| a **rule** of ours left something out | Not read: the oldest changes of shop (only the newest are counted). In the rest: Nothing changed since Fri | At least 12 files changed since Fri |

- It stands in the place of the ordinary line. On an ordinary morning nothing is different. Search gives it as many rows as it needs, up to four (#1129), and Settings as many as it needs (#1128). Below the map it takes two rows when one is too short, and with more it stands above the line, over the edge of the map, or over its upper edge while somebody writes a note below. It takes half of the map at most; what is longer loses its middle, never its end. The map keeps its size while the words change with each box under the mouse (`Foot`, `pkg/map/draw.blood`, #1241).
- Below the map the last answer stays for the first second of a look that the clock begins (rule 14 of the Map).
- What failed is always named. What a rule leaves out is named only beside "nothing", where it could make the sentence false.
- The gap comes first, for it decides what the rest means.
- What the person took out of the settings is no gap. A limit that always holds is none either: it stands in the words ("The reading is incomplete.").

Elasticsearch (`_shards.failed`), the Language Server Protocol (`isIncomplete`) and GitHub (`incomplete_results`) put such a mark beside the list too. What goes wrong there is that nobody reads the mark, so here the sentence comes from it.

**Refused:** a closed value that only one function can make. Six agents wrote twelve readers in both forms, and it stopped nothing that the open list let through.

**What no compiler sees** is held by a test for each page: every question stays out, the answers come in every order, and the line is read after each one. It begins from nothing and from a finished page that is asked again (`pkg/map/far_tests.blood`).

## The Map

The line below the map ([#1127](https://github.com/hmdfrds/workspace/issues/1127)), `State.far` in `pkg/map/marks.blood`:

1. **While Changes asks anything, nothing is final**, but for the second of rule 14. And whoever opens a page while git still answers for another one gets a look of its own at once, when that round does not bring what the page needs. One function knows that for the Map, for Changes and for a visit (`State.comes`, `pkg/changes/guest.blood`).
2. **While the files of a project are asked for, the old ones do not count.**
3. It goes over the projects it is about, not over those that came.
4. A history that could not be read is a gap, also when git gave no answer about one of the two versions of a comparison. **While a comparison still looks which of its rows the older version has, nothing is final** ([arrival.md](arrival.md), [#1124](https://github.com/hmdfrds/workspace/issues/1124)): only the rows of the half that is shown in Changes count on the map, and the line names that half.
5. Every commit that was asked and has no answer is a gap, and nobody waits for it for ever. **A git that said nothing** is asked again at the next look, and then less and less often, at most 21 minutes apart. **What git refused** is asked again when something moved in that project, and at least every ten minutes, when a history is read anew in any case. Where nobody can listen to a project, nobody knows that something moved, and only opening the Map asks again. Whoever opens the Map asks for both at once. It is the rule of the [architecture](architecture.md) ("What is not known takes nothing else with it"), and the line names which of the two it is.
6. A commit that is never asked for is a gap by rule: behind the newest 1,000, behind the 5,000 of Changes, and where a clone is cut off.
7. The files of commits are asked for with every list of projects. A history that came while another page was open is not asked for again, so nothing else would do it. The same when somebody opens the Map while a round still goes on: a history that came before is told to nobody.
8. A visit asks for nothing that is on its way: the answer comes to the page and to the visit. What was lost it asks for itself, once when it opens: a visit does not look again every 20 seconds.
9. A project whose repository is damaged is a gap.
10. Git is asked without the counts of lines, which the map never shows. **One commit that git cannot read takes no other with it** (`read_each`, `pkg/vcs/files.blood`): `git diff-tree` reads one after the other, where `git log` opens all of them first, and it gets no index, for it would give up at a damaged one. What it told before it stopped counts, the one that stopped it is asked once more with exact moves only, for a clone without the contents of its files can answer that, and then git goes on behind it, up to eight times. **The price:** from the first stop on, a file that was moved and edited at once counts as two.
11. When git does not say what is not committed, that is a gap of that project. When its own settings name a program for its files, it is a gap by rule. Both had a note that took the place of the whole line.
12. With one person chosen, what others did for the same issue counts too, in whatever project. So a history that comes can change what counts in another project, and each project whose commits are other ones than it counted is counted again.
13. What is not committed in a worktree is shown in its project. When somebody takes that project out of the settings meanwhile, it is a gap.
14. **When the clock looks again, every 20 seconds, the last answer stays for the first second** (`State.looks_again`, `pkg/map/marks.blood`), and only then the line says "Reading what changed …". Nobody asked for that look, and mostly nothing moved. It holds for the line and for the text of the box under the mouse, whichever stands there. Who opens the map, comes back to the window or to a visit, or chooses another person, time, change or box asks something, and reads "Reading …" at once. An answer that was not whole when the clock came does not stay, and one that stays does so for that look alone: when another look begins within the second, a newer answer may have stood there. Why: without it the line changed in every look, and stood there 0.2 s longer than before ([what was counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1127-the-map-says/README.md)), where 0.1 s was the limit set before the count. **The price:** for at most a second the line says what was true at the last look.

With the mouse on a box its own text takes the place of the line, so its number says itself how far it reaches: "3 changed so far", "at least 3 changed".

**What stays open.** The numbers on the boxes grow while it reads and have no word of their own: the line speaks for them, after the second.

## What nobody catches

- The wrong word: a failure that is called a rule is quiet beside a number.
- A list that was made shorter before anybody counted, or an empty list after a caught error. One such is known: a change of several projects goes to the Map without the parts that a cut clone cannot show, and the line does not say "at least".
- A sentence by hand on a page that has no such test.
- A number that is too high (rule 10).
- Two projects of one name that cannot be read are one gap. The number still says "At least".
- Two clones of one project are asked once for a commit that both have. When the one that was asked is damaged, the other has no answer either, and the line names both.

## The other pages

**Settings** has it: the number of projects in a folder ([changes.md, 3.2](changes.md#32-a-folder-with-many-repositories-added-2026-12-25), [#1128](https://github.com/hmdfrds/workspace/issues/1128)).

Each other one changes in a pull request of its own, and its old way goes with it. Search has it since [#1129](https://github.com/hmdfrds/workspace/issues/1129) ([search.md](search.md), "Empty, reading, and what could not be read"). To come: "Used by" ([#1130](https://github.com/hmdfrds/workspace/issues/1130)), Changes, and then whatever is touched. What they need besides, one word for the AI, is in the round.

**One reader for folders** was to come together with Search. It is `files.Reading`, and [#1158](https://github.com/hmdfrds/workspace/issues/1158) builds it: it lists a folder, reads one file a step and tells what is no text, what could not be read and what could not be listed. Days and wiki pages are read for Search with it in the step of #1158 behind #1129. With that step the reader of days (`today.read_all`) goes, and the test comes that no new place lists a folder by hand. Until then #1129 would have built a second one for a few days. Of the notes of the map only names are looked for and nothing is read, so the map lists its folder itself, and a folder that cannot be listed is a gap.
