# Where did it land? How the app knows (R11)

Measured 2026-12-24 on two real projects (dspace-angular and DSpace, `main` and the release branches 10_x, 9_x, 8_x), 66 changes on 3 branches each, 198 cases. Compared with GitHub's own port pull requests. Scripts: `evidence/score.mjs` (commits) and `evidence/content.mjs` (lines).

## The question that works

"Are the lines this change added in the branch's files, and the lines it removed gone?"

| Share of lines found in the branch | GitHub: ported | port still open | no port known |
|---|---|---|---|
| 90 to 100 % | 143 | 0 | 1 |
| 60 to 90 % | 4 (all 89.6 to 89.8 %) | 0 | 1 |
| 25 to 60 % | 1 | 0 | 7 |
| 0 to 25 % | **0** | 1 | 40 |

- The "no port known" case with 100 % is a real port that the title comparison missed (backend 13513 on 8_x, 300 of 300 lines).
- Looking only at commits (same commit, `cherry picked from` note, same patch, same author and title) missed 8 of 148 ports. Those ports had been rewritten as new commits.

## Rule

| Share | Shown as |
|---|---|
| 85 % or more | **Landed**, with the numbers |
| 25 to 85 % | **Check**, "19 of 35 lines are there" |
| under 25 % | **Not there** |

The commit evidence is shown as the reason when there is one ("cherry-picked as 1a2b3c4"). It never overrides the lines.

- Lines with fewer than 6 letters or digits are not counted: `}` proves nothing.
- Lines that already existed in the file before the change are not counted.
- "Not there" is a fact about the code, not a task: the fix may not be needed on that branch. Only Firda or the issue says which branches are wanted.

## Known limits

- The limits 85 and 25 were chosen on this same data, not on a fresh set.
- A later edit in the branch lowers the share, so old changes drift towards "Check".
- The app reads the branches this PC has. It must say when they were last fetched.
- Comparing patches of 3,800 commits took 66 s once; reading 1,495 files one process at a time took 46 s. Both can be kept, since a commit never changes, and `git cat-file --batch` avoids starting a process per file.

## Checked again on new cases (2026-12-26)

The limits of 85 and 25 percent were chosen on the first 198 cases. Here they met 570 ports they had never seen, one project of them new (Keycloak). The answer is known without anybody's word: right after a port landed the change is on that branch, right before it is not. Script: `evidence/known-ports.mjs`; bare clones of the public projects, fetched on 2026-12-26.

| | | there (85 % and more) | check | not there (under 25 %) | no lines to compare |
|---|---|---|---|---|---|
| DSpace, 233 ports | before | 2 | 2 | **223** | 6 |
| | after | **220** | 7 | 0 | 6 |
| dspace-angular, 133 ports | before | 2 | 3 | **126** | 2 |
| | after | **123** | 8 | 0 | 2 |
| Keycloak, 204 ports | before | 0 | 3 | **200** | 1 |
| | after | **176** | 18 | 9 | 1 |

```mermaid
flowchart LR
  a["there: right in 519 of 523"] --- b["not there: right in 549 of 558"] --- c["check: 41 of 1,122, a person looks"]
```

- **The limits stay.** "There" was said too early in 4 of 570 cases, two of them for changes of one or two lines.
- **"Not there" was wrong in 9 of 204 cases of Keycloak, and in none of the 366 of DSpace.** Those ports were written anew for the older branch, for example 8 of 45 lines. So the program always shows the numbers with the word, and a commit that says it is the port outweighs the lines.
- Lines that a change took away count only where the branch has the file at all, or where the change deleted the file. Otherwise a branch that never had the file would look half ported.
- Still not measured: projects that merge an older branch forward into a newer one (Spring).

## Old lines that were never there (2026-12-26)

A picture of the program showed half a dot for `7_x` where none of the 211 new lines of a change stands. The change replaced 212 lines, and `7_x` never had 136 of them; the rule counted these as "gone", so 136 of 423 looked like a part.

A release that ended before a change was written cannot have it. That gives cases with a known answer, "not there" (`evidence/ended-releases.mjs`, all changes on `main` after 27 May 2026 against `7_x`):

| | there | check | not there | no lines |
|---|---|---|---|---|
| DSpace, 166 changes, rule until now | 1 | **62** | 101 | 2 |
| with the new rule | 1 | **1** | 162 | 2 |
| dspace-angular, 214 changes, rule until now | 1 | **37** | 176 | 0 |
| with the new rule | 1 | **0** | 213 | 0 |

**New rule:** when fewer than 25 percent of the new lines stand there, only the new lines count. Otherwise new and old lines count together, as before.

```mermaid
flowchart TD
  a[lines the change brought] --> b{25 of 100 there?}
  b -- no --> c["not there, 0 of 211"]
  b -- yes --> d[the lines it took away count too]
  e[a change that only takes lines away] --> d
```

On 523 known ports from 2026 (`evidence/known-ports-rules.mjs`; DSpace 100, dspace-angular 145, Keycloak 278 of 555) right before the port landed 13 more are right, and right after it 2 go from "check" to "not there", both in Keycloak: 4 of 19 new lines, and 0 of 1. Counting only new lines everywhere was worse: 6 more ports would no longer be "there".
