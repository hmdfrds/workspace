# Has it arrived there?

One question, asked by many pages: is this change in that line already? Until now seven places answered it, each in its own way, and two pages could say different things about one commit (#1117). Here is the one answer. Compare asks it since #1124, and Today, Tasks, the chat and links since #1125. The other pages follow in #1117.

**Names find it, the code proves it.** A commit has two names: its number, and its plain title. Each is only a hint. Whether the change is really there, its code says.

```mermaid
flowchart TD
  L["one git log of both lines"] --> A{"the line has this commit?"}
  A -- yes --> B{"taken back?"}
  A -- no --> N{"a commit of the line with its number,<br>or the nearest one with its title"}
  N -- "the very same patch, or 85 % of its lines" --> B
  N -- "none, or less" --> C["the files of the line today"]
  B -- no --> T["in 9_x as 1a2b3c4"]
  B -- yes --> C
  C --> R["its lines are there / in part / not there / taken back"]
  C -- "git is silent, nothing to compare,<br>or the reading ends before the change" --> U["not known, and why"]
```

## What it says

| | In words |
|---|---|
| The line has the commit | in develop |
| Another commit brought all of it | in 9_x as 1a2b3c4 |
| All lines stand there, but no commit is known. This finishes no work | its lines are in 9_x, no commit of it is known; or: its lines are in 9_x, but 1a2b3c4, which may have brought it, has more than 500 files |
| A part | 12 of 40 lines are in 9_x; or: in 9_x as 1a2b3c4, with 12 of its 40 lines |
| No | not in 9_x, 8 of 45 lines are there |
| Taken back | taken back in develop; or: taken back in develop, 11 of its 33 lines still stand |
| Nobody could say. Never taken for a no | not known: git gave no answer |

"Not there" always has its numbers: some ports are written anew, and then a person sees that a part may be there.

## The rule

1. **The line has the commit**: there. A merge that took no file over brought nothing, although git calls everything behind it contained.
2. **Names.** The number counts either way round, whichever of the two is the copy. The title counts without what a port puts around it: "[Port 9_x]" in front, "(#12)" or "(backport #12)" behind. Of several with one title the nearest in time is meant, and the nearest that nobody took back, for a change can come again.
3. **The very same patch** (`git patch-id --stable`) is a copy. Else each hint is held against the change line by line: 85 % and more is a copy. One that stands goes before one that was taken back.
4. **Its branch came as one commit**: each row of it is there. Came it commit by commit, each row has its own copy, and only that one says whether it was taken back. Compare asks this for a branch of work, never for a main line or a release.
5. **The files of the line today**, whole files, or what the named commit wrote, whichever is more. From 85 % on it is there, from 25 % in part. Under that a title was chance. **A number never is**: whoever made the copy wrote it down, so it stays "in part", also with few lines. Else somebody brings a security fix twice because it came without its tests.
6. **Taken back**: a revert names it by number, or quotes its title. Then the lines have the last word, and where a change has no lines to compare the message has it (#132). A revert that was itself taken back counts for nothing.

7. **What could not be read is never a no**, and it takes nothing away from what was read.
   - Three things can be missing, and each costs only what hangs on it: the change itself, the commit that may have brought it, or what the line has today. When the second is missing and all lines stand there, they are there. Each of several commits that may have brought it has its own gap: what one of them proved stands, whatever another one hides.
   - Each answer says when the same question can bring more (`repo.Again`): **soon**, when git only took too long; **when something moved**, for contents that a clone never fetched; **never**, for a commit with more than 500 files or where the history that was read ends. The last needs another question, as after `git fetch --unshallow`.
   - **"Not there" needs the whole history of the line since the change was written.** Where the reading ends later than that, in a shallow clone or behind the newest 200,000 commits, a copy could lie behind the end. So it is not known.

**A row with several commits** is asked commit by commit. All there: there, and only as sure as the least sure of them. Else all that it brought is asked as one.

Code: [known.blood](../../pkg/repo/known.blood) (names), [arrival.blood](../../pkg/repo/arrival.blood) (the rule and the words), [vcs/arrival.blood](../../pkg/vcs/arrival.blood) (the one door to git).

## Compare

- Both histories are read whole. In DSpace 733 of 738 copies lie in the history that both versions have, because its releases are merged back. `git log new ^old` cannot see them, and names 1,373 commits; 432 are really not there.
- The rows come at once. Then 50 at a time are looked at, the newest first, by one worker, only while somebody looks at the page, or at the Map, which counts the same rows. A row that is still open is never counted as missing, and until the last one the Map says "Reading what changed …".
- The list shows what the older version lacks. What it has already is one click away, each row with its commit there.
- **Lines without a commit stay with what is missing**, and the line above counts them by themselves ("28 by their lines alone"). They finish no work: 14 of 1,317 commits looked so before they had landed.
- **An answer belongs to a commit and to the place where the older version stood**, never to a place in the list. So whatever comes to the newer version, nobody asks twice. When the older one moves, everything is asked anew.
- **Where git said nothing it is asked again** after a pause: one look at the projects, then two, four and at most 64, as on the Map (`reading.Hush`). When the pause is over, every silent row of the project is asked once, and the next pause begins after the last of them. The project is left alone as long as one of its rows is silent, and that is read from the rows, never kept beside them. What is not on this computer is asked again when something moved in the project. Until then the old answer stays.
- A list that is empty says "every change" or "no change" only when all of it was read ([nothing.md](nothing.md)).
- "Ask" gives the AI both halves with the same words.

## Today, Tasks, the chat and links

They ask for one commit: has the work of this line landed? Until #1125 only the main lines counted, so a fix for a release was "pushed" for ever, and a port took "in develop" away from its line.

```mermaid
flowchart LR
  C["a commit of the line"] --> M["every main line"]
  C --> R["the release that it was made for"]
  M --> W["in develop"]
  R --> X["in release/2026.11"]
  W --> E["all commits of the line are somewhere: it is finished"]
  X --> E
```

- **Which release?** Going down from the commit, the first one that stands on a line says it: a main line first, then the oldest release that has it. When one release was cut from another, both begin with the same commit, and the numbers in their names say which is older (`pkg/repo/releases.blood`). That names the right line for 96 to 100 % of the merges in two projects. Where it errs, work stays "pushed".
- **The first repairs of a release** are cut where it leaves the main line, or the release before it, for it has no commit of its own yet. Then nobody can tell for which of the two they were made, and both are asked. Of 2,672 merges into the releases of two projects 8 began there, and 89 of 1,546 into their main lines ([counted](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1125-fresh-release)). There each release leaves the main line, so how often one leaves another release was not counted. A port to that release can then finish work for the main line; the other way each of those 8 would be "pushed" for ever.
- **Two questions, two words.** Where a commit is kept (here, on the server, on no branch) and what the lines have of it are kept apart (`pkg/repo/made.blood`). What a line has goes first.
- **Its branch came as one commit** is asked before the files of the line, for "its lines are in develop" finishes no work. Is the branch deleted, then each commit that is asked about counts as an end: of two that came as one, the first is found with the second.
- **Did it come more than once**, because it was taken back in between, then each time is looked at, and one that still stands is enough.
- **Where the reading ends before a commit**, behind the newest 200,000, nobody says "on no branch". What was known of it stays, or it says "not known".
- **Git is asked once for the whole history** of a project, and not once for each commit: `git for-each-ref --contains` took 4.3 to 5.2 s for 200 commits in DSpace.
- Nothing is asked while no branch of the project moved.

## What is kept

**Only what nobody can prove later.** A branch is merged as one commit and deleted. Weeks later git throws the old commits away ([git gc](https://git-scm.com/docs/git-gc), "gc.pruneExpire"). Then nothing says any more that they had landed. In the council every design without this failed there.

So `arrived.json` keeps one pair for each such commit: what landed, and the commit that brought it.

```mermaid
flowchart LR
  G["the worker asks git"] -- "proven now, and git can forget it" --> F["the worker of the files writes arrived.json"]
  F --> G
  G --> Q{"does the line still have<br>the commit that brought it?"}
  Q -- yes --> Y["in develop"]
  Q -- "no, or taken back" --> N["the lines have the last word"]
```

- **A pair is no answer.** It counts only while the line has the second commit and nobody took that back.
- Can the file not be read, then nobody knows, and the old words stay. Refuses the disk to write, the next look proves it again.
- **After a start each commit is what it was when git was asked last** (`Made.remember`): its words, the lines that had it, and whether it was taken back. It counts only until git was asked again, and for a project that is no longer on this computer. So one commit that came to a line later does not open the others again. The council wanted "still looking" there. But a list that says so for each line at every start tells less than what was true yesterday. A file from before #1125 has no such words. Then a commit of a project that is gone says "not pushed", for old forms of our files are not read (Firda, 29 December 2026: no backward compatibility).

**In memory only: how far each open branch was followed** (`repo.Followed`). Whether a branch came as one commit is asked of each branch that is still open, whenever its line moves. What a branch brings never changes, and neither does what came on the line up to some commit. So the next look reads only the new commits of the line, in one `git log` for all branches together. Before, each open branch cost six or seven starts of git in each look: 2.4 s for DSpace, and 0.8 s now ([trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1125-one-look); the council's limit is 1.0 s).

- It goes round with the question and its answer, as the stamps of the projects do. Nobody else holds it, and after a start it is found out again.
- It counts only while the line still has the commit up to which it was read, among its newest 200. Else the branch is looked for from the beginning, as after a line was written anew.

## Why no page can go around it

- An answer can only be made in `repo`: its fields are private, and it derives nothing that reads one out of a text. So it is never kept in a file either: `conversations.json` says `null` in its place.
- The border test lists who may ask git freely, who may hold a history, and who may judge. A new one is red.

## Refused

| Way | Why |
|---|---|
| By the number alone (`git branch --contains`) | finds 4 of 812 known ports, and says yes behind a merge that took nothing |
| `git cherry`, `--cherry-mark` | 6 of 812; 463 of 897 in Keycloak |
| PostgreSQL's rule: same author, same words, same day | 23 of 812 |
| To believe a name | 137 of 4,023 copies with the same author, second and title do not carry the whole change |
| Only the files of the line | 711 of 812 today, for later work writes the lines anew |
| Patches in place of whole files | 116 of 812 ports looked half done before they had landed |
| The title only once in a year, by the same author, within sixty days | each of the three hid real copies, for the code proves the name now |
| To look at the lines of every commit that the line has | each one that was written anew later would be "not there" |

With this rule 803 of the 812 ports are there, and 790 were "not there" the day before they landed. In Keycloak, where the rule was not made, 745 of 897 have their commit.

## Known to be wrong

- A merge that kept the other side of a file: git says that the line has the commit, and we believe it.
- Code that somebody took out by hand later, without a revert: still "there".
- Two commits with one title, and the older one is taken back by its title: the younger is meant, so the older one still counts as there.

They stand in the table of [arrival_tests.blood](../../pkg/vcs/arrival_tests.blood), so whoever mends one sees it.

Record, measurements and every other idea: [council, round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/arrived/round-1.md), [trials](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1117-arrived).
